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

/// Build a Contents API URL from separately validated repository, ref and path.
/// Never forward a raw URL's query string (which can contain signed credentials).
pub(crate) fn contents_url(repo:&str, reference:&str, path:&str)->Result<Url,String>{
    let identity=crate::sources::key(&format!("https://github.com/{repo}"))?;
    if reference.is_empty()||reference.len()>256||reference.chars().any(char::is_control)||
        path.is_empty()||path.len()>2048||path.contains('\\')||path.contains('%')||
        path.split('/').any(|p|p.is_empty()||p=="."||p==".."||p.chars().any(char::is_control)){
        return Err("Invalid GitHub contents reference".into())
    }
    let mut url=Url::parse("https://api.github.com/repos/").map_err(|_|"Invalid GitHub API URL")?;
    {let mut segments=url.path_segments_mut().map_err(|_|"Invalid GitHub API path")?;
        segments.pop_if_empty();
        for p in identity.split('/'){segments.push(p);}
        segments.push("contents");
        for p in path.split('/'){segments.push(p);}
    }
    url.query_pairs_mut().append_pair("ref",reference);
    Ok(url)
}

/// Fetch repository files without sending credentials to raw/image hosts.
/// Caller supplies a no-redirect client; private bytes are not cached here.
pub(crate) async fn fetch_contents(auth:&AuthSnapshot,repo:&str,reference:&str,path:&str,limit:usize)->Result<Vec<u8>,String>{
    let client=Client::builder().user_agent("SPARK-desktop/1.1")
        .timeout(std::time::Duration::from_secs(25))
        .redirect(reqwest::redirect::Policy::none()).build().map_err(|_|"GitHub file client unavailable")?;
    let mut response=auth.get(&client,contents_url(repo,reference,path)?)?
        .header("Accept","application/vnd.github.raw+json")
        .header("X-GitHub-Api-Version","2022-11-28")
        .send().await.map_err(|_|"GitHub file request failed")?;
    if !response.status().is_success(){return Err(format!("GitHub file HTTP {}",response.status().as_u16()))}
    if response.content_length().is_some_and(|n|n>limit as u64){return Err("GitHub file exceeds size limit".into())}
    let mut bytes=Vec::new();
    while let Some(chunk)=response.chunk().await.map_err(|_|"GitHub file response failed")?{
        if bytes.len().saturating_add(chunk.len())>limit{return Err("GitHub file exceeds size limit".into())}
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn contents_paths_encode_ref_and_reject_unsafe_segments(){
        let u=contents_url("Owner/Repo","release/2.0","artwork/icon 1.png").unwrap();
        assert_eq!(u.host_str(),Some("api.github.com"));
        assert_eq!(u.path(),"/repos/owner/repo/contents/artwork/icon%201.png");
        assert_eq!(u.query_pairs().find(|(k,_)|k=="ref").unwrap().1,"release/2.0");
        for p in ["../x","/x","a//b","a/../b","a\\b","%2e%2e/x",""]{
            assert!(contents_url("a/b","main",p).is_err());
        }
        assert!(contents_url("a/b/extra","main","x").is_err());
    }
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
    #[serde(skip)]
    user_id: Option<u64>,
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
        Ok(AuthSnapshot { generation: s.generation, token: s.token.clone(), user_id: s.account.user_id })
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
    user_id: Option<u64>,
}
#[derive(Deserialize)]
struct RepositoryAccess { id:u64, full_name:String, private:bool }
/// Check current permission to a specific repository without trusting cached
/// metadata. Call before exposing private cached content or opening a transfer.
#[allow(dead_code)]
pub(crate) async fn repository_identity(auth:&AuthSnapshot,repo:&str)->Result<(u64,bool),String>{
    auth.account_key()?;
    let k=crate::sources::key(&format!("https://github.com/{repo}"))?;
    let url=Url::parse(&format!("https://api.github.com/repos/{k}")).map_err(|_|"Invalid repository identity")?;
    let client=Client::builder().user_agent("SPARK-desktop/1.1")
        .timeout(std::time::Duration::from_secs(20))
        .redirect(reqwest::redirect::Policy::none()).build().map_err(|_|"Repository access check unavailable")?;
    let response=auth.get(&client,url)?.header("Accept","application/vnd.github+json")
        .send().await.map_err(|_|"Repository access check failed")?;
    if !response.status().is_success(){return Err("Repository access could not be verified".into())}
    let mut response=response;
    let mut bytes=Vec::new();
    while let Some(chunk)=response.chunk().await.map_err(|_|"Repository access check interrupted")?{
        if bytes.len().saturating_add(chunk.len())>128*1024{return Err("Repository access response too large".into())}
        bytes.extend_from_slice(&chunk);
    }
    let meta:RepositoryAccess=serde_json::from_slice(&bytes).map_err(|_|"Invalid repository access response")?;
    if meta.id==0||!meta.full_name.eq_ignore_ascii_case(&k){return Err("Repository identity changed".into())}
    Ok((meta.id,meta.private))
}
#[allow(dead_code)]
pub(crate) async fn revalidate_repository(auth:&AuthSnapshot,repo:&str,expected_id:u64)->Result<bool,String>{
    let (id,private)=repository_identity(auth,repo).await?;
    if id!=expected_id{return Err("Repository identity changed".into())}
    Ok(private)
}

impl AuthSnapshot {
    pub(crate) fn account_key(&self)->Result<String,String>{
        let id=self.user_id.filter(|id|*id>0).ok_or("GitHub authentication required")?;
        if self.token.is_none(){return Err("GitHub authentication required".into())}
        Ok(format!("github-user-{id}"))
    }
    pub(crate) fn get(&self, client: &Client, url: Url) -> Result<RequestBuilder, String> {
        api_get(client, url, self.token.as_deref())
    }
}

#[derive(Deserialize)]
struct GitHubUser { id: u64, login: String }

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
    if user.id==0{return Err("Invalid GitHub account identity".into())}
    Ok(AccountStatus { user_id:Some(user.id), login: Some(user.login), limit, remaining, reset })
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

// Only fixed, user-requested setup actions are permitted. No caller-supplied
// executable, flags, shell text, URLs or credentials.
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all="snake_case")]
pub(crate) enum GhSetupAction { Install, Login }

#[derive(Default)]
pub(crate) struct GhSetupState(Mutex<bool>);
struct SetupLease<'a>(&'a GhSetupState);
impl Drop for SetupLease<'_> {
    fn drop(&mut self) { if let Ok(mut running)=self.0.0.lock(){*running=false;} }
}

fn setup_command(action: GhSetupAction) -> Result<std::process::Command,String> {
    use std::process::Command;
    #[cfg(windows)]
    {
        let mut c=match action {
            GhSetupAction::Install=>{
                let mut c=Command::new("winget");
                c.args(["install","--id","GitHub.cli","--exact","--source","winget"]);
                c
            },
            GhSetupAction::Login=>{
                let mut c=Command::new("gh");
                c.args(["auth","login","--hostname","github.com"]);
                c
            }
        };
        use std::os::windows::process::CommandExt;
        // A real visible console for the package manager or GH's interactive prompts.
        c.creation_flags(0x00000010);
        c.env_remove("GH_PROMPT_DISABLED").env_remove("GH_DEBUG");
        Ok(c)
    }
    #[cfg(target_os="linux")]
    {
        // Debian's terminal alternative handles the installed desktop emulator.
        // sudo and GH own any prompts; SPARK never reads passwords or device codes.
        let mut c=Command::new("x-terminal-emulator");
        match action{
            GhSetupAction::Install=>{c.args(["-e","sudo","apt-get","install","gh"]);},
            GhSetupAction::Login=>{c.args(["-e","gh","auth","login","--hostname","github.com"]);},
        }
        c.env_remove("GH_PROMPT_DISABLED").env_remove("GH_DEBUG");
        Ok(c)
    }
    #[cfg(not(any(windows,target_os="linux")))]
    {let _=action;Err("Automatic GH setup is unavailable on this platform".into())}
}

#[tauri::command]
pub(crate) async fn github_setup(action:GhSetupAction,state:tauri::State<'_,GhSetupState>)->Result<String,String>{
    {
        let mut running=state.0.lock().map_err(|_|"GitHub setup unavailable")?;
        if *running{return Err("GitHub setup is already running".into())}
        *running=true;
    }
    let _lease=SetupLease(&state);
    tauri::async_runtime::spawn_blocking(move||{
        let mut command=setup_command(action)?;
        let status=command.status().map_err(|_|"Unable to launch GitHub CLI setup. Use the system terminal instead.")?;
        if !status.success(){return Err("GitHub CLI setup did not complete. Check the terminal or use manual instructions.".into())}
        // Some desktop terminals return before their child exits. This is
        // intentionally not treated as proof of installation/authentication.
        Ok("Setup command returned. Check GitHub CLI after the terminal finishes.".into())
    }).await.map_err(|_|"GitHub CLI setup unavailable")?
}

#[cfg(test)]
mod setup_tests {
    use super::*;
    #[test]
    fn setup_actions_have_fixed_arguments(){
        let install=setup_command(GhSetupAction::Install);
        let login=setup_command(GhSetupAction::Login);
        #[cfg(windows)]{
            let i=install.unwrap();assert_eq!(i.get_program(),"winget");
            assert_eq!(i.get_args().map(|x|x.to_str().unwrap()).collect::<Vec<_>>(),["install","--id","GitHub.cli","--exact","--source","winget"]);
            let l=login.unwrap();assert_eq!(l.get_program(),"gh");
            assert_eq!(l.get_args().map(|x|x.to_str().unwrap()).collect::<Vec<_>>(),["auth","login","--hostname","github.com"]);
        }
        #[cfg(target_os="linux")]{
            let i=install.unwrap();assert_eq!(i.get_program(),"x-terminal-emulator");
            assert_eq!(i.get_args().map(|x|x.to_str().unwrap()).collect::<Vec<_>>(),["-e","sudo","apt-get","install","gh"]);
            let l=login.unwrap();assert_eq!(l.get_program(),"x-terminal-emulator");
            assert_eq!(l.get_args().map(|x|x.to_str().unwrap()).collect::<Vec<_>>(),["-e","gh","auth","login","--hostname","github.com"]);
        }
    }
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
        let account = AccountStatus { user_id:Some(42), login: Some("example".into()), limit: Some(5000), remaining: Some(4999), reset: None };
        state.publish(next, "secret".into(), account.clone()).unwrap();
        assert_eq!(state.status().unwrap(), account);
        assert!(!serde_json::to_string(&state.status().unwrap()).unwrap().contains("secret"));
        state.disconnect().unwrap();
        assert!(state.0.lock().unwrap().token.is_none());
    }
    #[test]
    fn account_scope_is_stable_and_requires_authentication(){
        let state=GitHubSession::default();
        assert!(state.snapshot().unwrap().account_key().is_err());
        let login=|id:u64,name:&str|AccountStatus{user_id:Some(id),login:Some(name.into()),..Default::default()};
        let gen=state.begin().unwrap();state.publish(gen,"token-a".into(),login(42,"Example")).unwrap();
        let first=state.snapshot().unwrap();let key=first.account_key().unwrap();
        let gen=state.begin().unwrap();state.publish(gen,"token-b".into(),login(42,"renamed")).unwrap();
        assert_eq!(state.snapshot().unwrap().account_key().unwrap(),key);
        assert!(state.while_current(&first,||Ok(())).is_err());
        let gen=state.begin().unwrap();state.publish(gen,"token-c".into(),login(99,"Example")).unwrap();
        assert_ne!(state.snapshot().unwrap().account_key().unwrap(),key);
        state.disconnect().unwrap();assert!(state.snapshot().unwrap().account_key().is_err());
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
