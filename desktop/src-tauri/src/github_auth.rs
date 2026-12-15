use reqwest::{Client, RequestBuilder, Url};
use reqwest::header::{HeaderValue, AUTHORIZATION};

/// Only GitHub's API origin may receive a credential. No default auth header:
/// the same client may fetch public raw artwork or follow a signed download.
fn api_origin(url: &Url) -> bool {
    url.scheme() == "https" && url.host_str() == Some("api.github.com")
        && url.port().is_none() && url.username().is_empty() && url.password().is_none()
}

pub(crate) fn api_get(client: &Client, url: Url, token: Option<&str>) -> Result<RequestBuilder, String> {
    let allowed = api_origin(&url);
    let mut request = client.get(url);
    if let Some(token) = token {
        if !allowed { return Err("Refusing credentials outside GitHub API".into()); }
        if token.is_empty() || token.len() > 1024 || token.bytes().any(|b| !b.is_ascii_graphic()) {
            return Err("Invalid GitHub credential".into());
        }
        let mut header = HeaderValue::from_str(&format!("Bearer {token}"))
            .map_err(|_| "Invalid GitHub credential")?;
        header.set_sensitive(true);
        request = request.header(AUTHORIZATION, header);
    }
    Ok(request)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn authorization_is_origin_bound_and_sensitive() {
        let c = Client::new();
        let r = api_get(&c, Url::parse("https://api.github.com/user").unwrap(), Some("test-token"))
            .unwrap().build().unwrap();
        assert!(r.headers()[AUTHORIZATION].is_sensitive());
        assert_eq!(r.headers()[AUTHORIZATION], "Bearer test-token");
        for url in ["http://api.github.com/user", "https://api.github.com.evil/user",
            "https://raw.githubusercontent.com/a/b/main/file", "https://api.github.com:8443/user",
            "https://user@api.github.com/user", "https://github.com/a/b/releases"] {
            assert!(api_get(&c, Url::parse(url).unwrap(), Some("test-token")).is_err());
        }
        let anonymous = api_get(&c, Url::parse("https://api.github.com/user").unwrap(), None)
            .unwrap().build().unwrap();
        assert!(!anonymous.headers().contains_key(AUTHORIZATION));
        assert!(api_get(&c, Url::parse("https://api.github.com/user").unwrap(), Some("bad\nheader")).is_err());
    }
}

// Tokens live exclusively in native memory until a platform credential store
// is implemented. Never serialize this state or return a token through IPC.
use serde::{Deserialize, Serialize};
use std::sync::Mutex;

#[derive(Clone, Debug, Default, Serialize, PartialEq, Eq)]
pub(crate) struct AccountStatus {
    login: Option<String>,
    limit: Option<u64>,
    remaining: Option<u64>,
    reset: Option<u64>,
}

#[derive(Default)]
struct Session {
    generation: u64,
    token: Option<String>,
    account: AccountStatus,
}

#[derive(Default)]
pub(crate) struct GitHubSession(Mutex<Session>);

impl GitHubSession {
    pub(crate) fn snapshot(&self) -> Result<AuthSnapshot, String> {
        let s = self.0.lock().map_err(|_| "GitHub session unavailable")?;
        Ok(AuthSnapshot { generation: s.generation, token: s.token.clone() })
    }
    // Hold this guard across the synchronous cache commit. Disconnect and
    // reconnect cannot race with publication of authenticated metadata.
    pub(crate) fn while_current<T>(&self, snapshot: &AuthSnapshot, publish: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
        let s = self.0.lock().map_err(|_| "GitHub session unavailable")?;
        if s.generation != snapshot.generation { return Err("GitHub account changed; retry repository operation".into()); }
        publish()
    }
    fn begin(&self) -> Result<u64, String> {
        let mut session = self.0.lock().map_err(|_| "GitHub session unavailable")?;
        session.generation = session.generation.checked_add(1).ok_or("GitHub session limit")?;
        Ok(session.generation)
    }
    fn publish(&self, generation: u64, token: String, account: AccountStatus) -> Result<AccountStatus, String> {
        let mut session = self.0.lock().map_err(|_| "GitHub session unavailable")?;
        if session.generation != generation { return Err("GitHub connection superseded".into()); }
        session.token = Some(token);
        session.account = account.clone();
        Ok(account)
    }
    fn status(&self) -> Result<AccountStatus, String> {
        self.0.lock().map(|s| s.account.clone()).map_err(|_| "GitHub session unavailable".into())
    }
    fn disconnect(&self) -> Result<AccountStatus, String> {
        let mut session = self.0.lock().map_err(|_| "GitHub session unavailable")?;
        session.generation = session.generation.checked_add(1).ok_or("GitHub session limit")?;
        session.token = None;
        session.account = AccountStatus::default();
        Ok(session.account.clone())
    }
}

pub(crate) struct AuthSnapshot {
    generation: u64,
    token: Option<String>,
}
impl AuthSnapshot {
    pub(crate) fn get(&self, client: &Client, url: Url) -> Result<RequestBuilder, String> {
        api_get(client, url, self.token.as_deref())
    }
}

#[derive(Deserialize)]
struct GitHubUser { login: String }

fn header_number(headers: &reqwest::header::HeaderMap, name: &str) -> Option<u64> {
    headers.get(name)?.to_str().ok()?.parse().ok()
}

async fn validate_account(token: &str) -> Result<AccountStatus, String> {
    let client = Client::builder()
        .user_agent("SPARK-desktop/1.1")
        .timeout(std::time::Duration::from_secs(20))
        .redirect(reqwest::redirect::Policy::none())
        .build().map_err(|_| "GitHub connection unavailable")?;
    let url = Url::parse("https://api.github.com/user").map_err(|_| "Invalid GitHub endpoint")?;
    let mut response = api_get(&client, url, Some(token))?
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .send().await.map_err(|_| "GitHub connection failed")?;
    match response.status().as_u16() {
        200 => (),
        401 => return Err("GitHub rejected the credential".into()),
        403 | 429 => return Err("GitHub access denied or rate limited".into()),
        _ => return Err("GitHub account validation unavailable".into()),
    }
    let limit = header_number(response.headers(), "x-ratelimit-limit");
    let remaining = header_number(response.headers(), "x-ratelimit-remaining");
    let reset = header_number(response.headers(), "x-ratelimit-reset");
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| "GitHub account response unavailable")? {
        if bytes.len().saturating_add(chunk.len()) > 128 * 1024 { return Err("GitHub account response too large".into()); }
        bytes.extend_from_slice(&chunk);
    }
    let user: GitHubUser = serde_json::from_slice(&bytes).map_err(|_| "Invalid GitHub account response")?;
    if user.login.is_empty() || user.login.len() > 100 || !user.login.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'[' || b == b']') {
        return Err("Invalid GitHub account identity".into());
    }
    Ok(AccountStatus { login: Some(user.login), limit, remaining, reset })
}

#[tauri::command]
pub(crate) async fn github_connect(session: tauri::State<'_, GitHubSession>, token: String) -> Result<AccountStatus, String> {
    let generation = session.begin()?;
    let account = validate_account(&token).await?;
    session.publish(generation, token, account)
}

#[tauri::command]
pub(crate) fn github_account_status(session: tauri::State<'_, GitHubSession>) -> Result<AccountStatus, String> {
    session.status()
}

#[tauri::command]
pub(crate) fn github_disconnect(session: tauri::State<'_, GitHubSession>) -> Result<AccountStatus, String> {
    session.disconnect()
}

#[cfg(test)]
mod session_tests {
    use super::*;
    #[test]
    fn disconnect_invalidates_inflight_connection_and_hides_token() {
        let state = GitHubSession::default();
        let generation = state.begin().unwrap();
        state.disconnect().unwrap();
        assert!(state.publish(generation, "secret".into(), AccountStatus::default()).is_err());
        let next = state.begin().unwrap();
        let account = AccountStatus { login: Some("example".into()), limit: Some(5000), remaining: Some(4999), reset: None };
        state.publish(next, "secret".into(), account.clone()).unwrap();
        assert_eq!(state.status().unwrap(), account);
        assert!(!serde_json::to_string(&state.status().unwrap()).unwrap().contains("secret"));
        state.disconnect().unwrap();
        assert!(state.0.lock().unwrap().token.is_none());
    }
    #[test]
    fn newer_connection_supersedes_older_one() {
        let state = GitHubSession::default();
        let first = state.begin().unwrap();
        let second = state.begin().unwrap();
        assert!(state.publish(first, "old".into(), AccountStatus::default()).is_err());
        assert!(state.publish(second, "new".into(), AccountStatus::default()).is_ok());
    }
}
