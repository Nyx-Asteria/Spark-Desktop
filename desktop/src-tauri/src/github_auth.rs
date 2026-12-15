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

// GitHub CLI is the sole credential provider. SPARK keeps only a native
// session copy; never serialize it or return credentials through IPC.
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

// Separate non-secret preference file avoids coupling GH opt-in to other settings.
pub(crate) struct GitHubPreference(pub Mutex<std::path::PathBuf>);
impl GitHubPreference {
    fn read(&self) -> Result<bool,String> {
        let path=self.0.lock().map_err(|_| "GitHub preference unavailable")?;
        match std::fs::read(&*path) {
            Ok(bytes)=>serde_json::from_slice::<bool>(&bytes).map_err(|_| "Invalid GitHub preference".into()),
            Err(e) if e.kind()==std::io::ErrorKind::NotFound=>Ok(false),
            Err(_)=>Err("GitHub preference unavailable".into()),
        }
    }
    fn write(&self, enabled:bool)->Result<(),String>{
        use std::io::Write;
        let path=self.0.lock().map_err(|_| "GitHub preference unavailable")?;
        let parent=path.parent().ok_or("Missing GitHub preference directory")?;
        std::fs::create_dir_all(parent).map_err(|_| "Cannot create GitHub preference directory")?;
        let mut f=tempfile::NamedTempFile::new_in(parent).map_err(|_| "Cannot save GitHub preference")?;
        f.write_all(if enabled{b"true"}else{b"false"}).and_then(|_|f.as_file().sync_all()).map_err(|_| "Cannot save GitHub preference")?;
        f.persist(&*path).map_err(|_| "Cannot save GitHub preference")?;
        Ok(())
    }
}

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
        session.token = None;
        session.account = AccountStatus::default();
        Ok(session.generation)
    }
    fn publish(&self, generation: u64, token: String, account: AccountStatus) -> Result<AccountStatus, String> {
        let mut session = self.0.lock().map_err(|_| "GitHub session unavailable")?;
        if session.generation != generation { return Err("GitHub connection superseded".into()); }
        session.generation = session.generation.checked_add(1).ok_or("GitHub session limit")?;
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

// Non-interactive GH queries only. Never invoke a shell or log subprocess output.
// GH owns authentication and its persistent credential store.
fn gh_output(args: &[&str]) -> Result<Vec<u8>, String> {
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};
    let mut command = Command::new("gh");
    command.args(args).env("GH_PROMPT_DISABLED", "1")
        .env("GH_NO_UPDATE_NOTIFIER", "1").env("GH_NO_EXTENSION_UPDATE_NOTIFIER", "1")
        .env_remove("GH_DEBUG").stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    let mut child = command.spawn().map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound { "GitHub CLI is not installed or not on PATH" }
        else { "GitHub CLI could not be started" }
    })?;
    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => {
                let output = child.wait_with_output().map_err(|_| "GitHub CLI output unavailable")?;
                if output.stdout.len() > 4096 { return Err("Unexpected GitHub CLI output".into()); }
                return Ok(output.stdout);
            }
            Ok(Some(_)) => return Err("GitHub CLI command failed; check your GH setup".into()),
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(50)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("GitHub CLI did not respond".into());
            }
        }
    }
}

fn parse_gh_token(bytes: Vec<u8>) -> Result<String, String> {
    let token = String::from_utf8(bytes).map_err(|_| "Invalid GitHub CLI credential")?;
    let token = token.trim();
    if token.is_empty() || token.len() > 1024 || !token.bytes().all(|b| b.is_ascii_graphic()) {
        return Err("Invalid GitHub CLI credential".into());
    }
    Ok(token.to_owned())
}

#[derive(Serialize)]
pub(crate) struct GhStatus {
    installed: bool,
    authenticated: bool,
    message: String,
}

#[tauri::command]
pub(crate) async fn github_cli_status() -> Result<GhStatus, String> {
    tauri::async_runtime::spawn_blocking(|| {
        if let Err(message) = gh_output(&["--version"]) {
            return GhStatus { installed: false, authenticated: false, message };
        }
        let authenticated = gh_output(&["auth", "status", "--hostname", "github.com"]).is_ok();
        GhStatus {
            installed: true, authenticated,
            message: if authenticated { "GitHub CLI authentication available" } else { "Run gh auth login --hostname github.com to authenticate" }.into(),
        }
    }).await.map_err(|_| "GitHub CLI detection failed".into())
}

async fn connect(session: &GitHubSession) -> Result<AccountStatus, String> {
    let generation = session.begin()?;
    let token = tauri::async_runtime::spawn_blocking(|| {
        parse_gh_token(gh_output(&["auth", "token", "--hostname", "github.com"])?)
    }).await.map_err(|_| "GitHub CLI credential unavailable")??;
    let account = validate_account(&token).await?;
    session.publish(generation, token, account)
}

#[tauri::command]
pub(crate) async fn github_connect(session: tauri::State<'_, GitHubSession>, preference:tauri::State<'_, GitHubPreference>) -> Result<AccountStatus,String>{
    preference.write(true)?;
    connect(&session).await
}

#[tauri::command]
pub(crate) fn github_auth_enabled(preference:tauri::State<'_,GitHubPreference>)->Result<bool,String>{preference.read()}

#[tauri::command]
pub(crate) async fn github_restore(session:tauri::State<'_,GitHubSession>,preference:tauri::State<'_,GitHubPreference>)->Result<AccountStatus,String>{
    if preference.read()? {connect(&session).await} else {session.status()}
}

#[tauri::command]
pub(crate) fn github_account_status(session: tauri::State<'_, GitHubSession>) -> Result<AccountStatus, String> {
    session.status()
}

#[tauri::command]
pub(crate) fn github_disconnect(session: tauri::State<'_, GitHubSession>,preference:tauri::State<'_,GitHubPreference>) -> Result<AccountStatus, String> {
    preference.write(false)?;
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
    fn preference_persists_only_boolean() {
        let dir=tempfile::tempdir().unwrap();let path=dir.path().join("github-auth.json");
        let pref=GitHubPreference(Mutex::new(path.clone()));assert!(!pref.read().unwrap());
        pref.write(true).unwrap();assert_eq!(std::fs::read_to_string(&path).unwrap(),"true");
        assert!(GitHubPreference(Mutex::new(path.clone())).read().unwrap());
        pref.write(false).unwrap();assert!(!pref.read().unwrap());
    }
    #[test]
    fn gh_token_parser_rejects_invalid_output() {
        assert_eq!(parse_gh_token(b"test-token\r\n".to_vec()).unwrap(), "test-token");
        for bytes in [b"".as_slice(), b"one\ntwo".as_slice(), b"invalid token".as_slice()] {
            assert!(parse_gh_token(bytes.to_vec()).is_err());
        }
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
