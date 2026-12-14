//! Discovery and private temporary staging of SPARK releases. No execution authority.
use serde::{Deserialize,Serialize};
use semver::Version;
const RELEASES:&str="https://api.github.com/repos/Nyx-Asteria/Spark-Desktop/releases?per_page=100";
const MAX_RESPONSE:usize=4*1024*1024;
#[derive(Deserialize)]
struct Release{tag_name:String,draft:bool,prerelease:bool,#[serde(default)] assets:Vec<ReleaseAsset>}
#[derive(Deserialize)]
struct ReleaseAsset{name:String,size:u64,browser_download_url:String,#[serde(default)] digest:Option<String>}
#[derive(Clone,Debug,Serialize,PartialEq,Eq)]
struct UpdateArtifact{name:String,size:u64,sha256:String,url:String}
const MAX_ARTIFACT:u64=256*1024*1024;
// GitHub digest checks establish transport integrity, not publisher signatures.
fn artifact(release:&Release,name:&str)->Option<UpdateArtifact>{
 let mut candidates=release.assets.iter().filter(|a|a.name==name);
 let a=candidates.next()?;if candidates.next().is_some(){return None}
 let expected=format!("https://github.com/Nyx-Asteria/Spark-Desktop/releases/download/{}/{}",release.tag_name,name);
 if a.browser_download_url!=expected||a.size==0||a.size>MAX_ARTIFACT{return None}
 let hash=a.digest.as_deref()?.strip_prefix("sha256:")?;
 if hash.len()!=64||!hash.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b)){return None}
 Some(UpdateArtifact{name:name.into(),size:a.size,sha256:hash.into(),url:expected})
}
// Sidecar must belong to the exact same published release and artifact.
fn sidecar(release:&Release,asset:&UpdateArtifact)->Option<UpdateArtifact>{
 let name=format!("{}.sig",asset.name);
 let candidate=artifact(release,&name)?;
 if !matches!(candidate.size,88|89){return None}
 Some(candidate)
}
#[derive(Debug,Serialize,PartialEq,Eq)]
pub(crate) struct UpdateInfo{current:String,available:Option<String>,release_url:Option<String>,artifacts:Vec<UpdateArtifact>}
fn parse_tag(tag:&str)->Option<Version>{
 let v=Version::parse(tag.strip_prefix('v').unwrap_or(tag)).ok()?;
 // Build metadata does not identify an upgrade. Accept only canonical tags.
 if !v.build.is_empty(){return None}Some(v)
}
fn discover(current:&Version,releases:&[Release])->UpdateInfo{
 let best=releases.iter().filter_map(|r|{
  if r.draft{return None}
  let v=parse_tag(&r.tag_name)?;
  if r.prerelease!=!v.pre.is_empty()||(!r.prerelease&&v.pre.is_empty()&&v<=*current){return None}
  if current.pre.is_empty()&&r.prerelease{return None}
  if v<=*current{return None}
  Some((v,r))
 }).max_by(|a,b|a.0.cmp(&b.0));
 UpdateInfo{current:current.to_string(),available:best.as_ref().map(|(v,_)|v.to_string()),release_url:best.as_ref().map(|(_,r)|format!("https://github.com/Nyx-Asteria/Spark-Desktop/releases/tag/{}",r.tag_name)),artifacts:best.map(|(_,r)|platform_assets().iter().filter_map(|name|artifact(r,name).filter(|a|sidecar(r,a).is_some())).collect()).unwrap_or_default()}
}
fn platform_assets()->&'static [&'static str]{
 if cfg!(all(target_os="windows",target_arch="x86_64")){&["SPARK-windows-x64.exe","SPARK-windows-x64-setup.exe"]}
 else if cfg!(all(target_os="linux",target_arch="x86_64")){&["SPARK-linux-amd64.deb"]}
 else{&[]}
}
async fn fetch_releases()->Result<Vec<Release>,String>{
 let client=reqwest::Client::builder().user_agent(concat!("SPARK-desktop/",env!("CARGO_PKG_VERSION"))).timeout(std::time::Duration::from_secs(15)).redirect(reqwest::redirect::Policy::none()).build().map_err(|e|e.to_string())?;
 let mut response=client.get(RELEASES).header("Accept","application/vnd.github+json").send().await.map_err(|e|e.to_string())?;
 if !response.status().is_success(){return Err(format!("Update check returned HTTP {}",response.status()))}
 if response.content_length().is_some_and(|n|n>MAX_RESPONSE as u64){return Err("Update response exceeds limit".into())}
 let mut bytes=Vec::new();
 while let Some(chunk)=response.chunk().await.map_err(|e|e.to_string())?{
  if chunk.len()>MAX_RESPONSE.saturating_sub(bytes.len()){return Err("Update response exceeds limit".into())}
  bytes.extend_from_slice(&chunk);
 }
 serde_json::from_slice(&bytes).map_err(|e|e.to_string())
}
#[tauri::command]
pub async fn check_app_update()->Result<UpdateInfo,String>{
 let current=Version::parse(env!("CARGO_PKG_VERSION")).map_err(|e|e.to_string())?;
 Ok(discover(&current,&fetch_releases().await?))
}
// A fresh native release lookup binds approval to the displayed version and
// an exact platform artifact. Never accept a caller-supplied URL or digest.
fn reviewed_assets(current:&Version,releases:&[Release],version:&str,name:&str)->Result<(UpdateArtifact,UpdateArtifact),String>{
 let info=discover(current,releases);
 if info.available.as_deref()!=Some(version)||!platform_assets().contains(&name){return Err("Update selection changed or is unsupported; check again".into())}
 let url=info.release_url.ok_or("Missing release URL")?;
 let mut matching=releases.iter().filter(|r|!r.draft&&format!("https://github.com/Nyx-Asteria/Spark-Desktop/releases/tag/{}",r.tag_name)==url);
 let release=matching.next().ok_or("Missing reviewed release")?;
 if matching.next().is_some(){return Err("Ambiguous release identity".into())}
 let asset=artifact(release,name).ok_or("Missing or invalid update artifact")?;
 let sig=sidecar(release,&asset).ok_or("Missing or invalid publisher signature asset")?;
 Ok((asset,sig))
}
// Shared redirect policy for official release downloads. No arbitrary origins.
fn asset_client()->Result<reqwest::Client,String>{
 reqwest::Client::builder().user_agent(concat!("SPARK-desktop/",env!("CARGO_PKG_VERSION")))
  .timeout(std::time::Duration::from_secs(180)).redirect(reqwest::redirect::Policy::custom(|a|{
   let u=a.url();
   if a.previous().len()<4&&u.scheme()=="https"&&matches!(u.host_str(),Some("release-assets.githubusercontent.com"|"objects.githubusercontent.com"))&&u.port().is_none()&&u.username().is_empty()&&u.password().is_none(){a.follow()}else{a.stop()}
  })).build().map_err(|e|e.to_string())
}
#[allow(dead_code)]
async fn fetch_signature(asset:&UpdateArtifact)->Result<String,String>{
 use sha2::{Digest,Sha256};
 if !matches!(asset.size,88|89){return Err("Invalid signature asset size".into())}
 let mut response=asset_client()?.get(&asset.url).timeout(std::time::Duration::from_secs(20)).send().await.map_err(|e|e.to_string())?;
 if !response.status().is_success(){return Err(format!("Signature HTTP {}",response.status()))}
 if response.content_length().is_some_and(|n|n!=asset.size){return Err("Signature content length mismatch".into())}
 let mut bytes=Vec::new();
 while let Some(chunk)=response.chunk().await.map_err(|e|e.to_string())?{
  if chunk.len() as u64>asset.size.saturating_sub(bytes.len() as u64){return Err("Signature exceeds declared size".into())}
  bytes.extend_from_slice(&chunk);
 }
 if bytes.len() as u64!=asset.size||format!("{:x}",Sha256::digest(&bytes))!=asset.sha256{return Err("Signature asset integrity mismatch".into())}
 String::from_utf8(bytes).map_err(|_|"Signature is not UTF-8".into())
}
// The signed stage owns both reviewed identity and the private payload.
// No execution method exists yet; all callers must reverify at handoff.
#[allow(dead_code)]
struct AuthorizedUpdate{version:String,asset:UpdateArtifact,signature:String,staged:download::StagedUpdate}
#[allow(dead_code)]
impl AuthorizedUpdate{
 fn verify(&self)->Result<(),String>{
  signature::verify_publisher(&self.version,&self.asset,&self.signature)?;
  self.staged.verify()
 }
}
#[allow(dead_code)]
async fn prepare_authorized_update(base:&std::path::Path,version:&str,name:&str,progress:impl FnMut(u64,u64)+Send)->Result<AuthorizedUpdate,String>{
 let current=Version::parse(env!("CARGO_PKG_VERSION")).map_err(|e|e.to_string())?;
 let (asset,sig)=reviewed_assets(&current,&fetch_releases().await?,version,name)?;
 let encoded=fetch_signature(&sig).await?;
 signature::verify_publisher(version,&asset,&encoded)?;
 let staged=download::stage(base,asset.clone(),progress).await?;
 let authorized=AuthorizedUpdate{version:version.into(),asset,signature:encoded,staged};
 authorized.verify()?;Ok(authorized)
}
// One owned preparation at a time. The state contains no execution command.
#[derive(Default)]
pub(crate) struct UpdateState{
 inner:std::sync::Mutex<Preparation>,
}
#[derive(Default)]
enum Preparation{#[default] Idle,Preparing,Ready(AuthorizedUpdate)}
#[derive(Serialize)]
pub(crate) struct PreparationStatus{phase:&'static str,version:Option<String>}
impl UpdateState{
 fn begin(&self)->Result<PreparationLease<'_>,String>{
  let mut state=self.inner.lock().map_err(|_|"Update state unavailable")?;
  if !matches!(*state,Preparation::Idle){return Err("An update is already being prepared or staged".into())}
  *state=Preparation::Preparing;Ok(PreparationLease{state:self,finished:false})
 }
 fn status(&self)->Result<PreparationStatus,String>{
  let state=self.inner.lock().map_err(|_|"Update state unavailable")?;
  Ok(match &*state{
   Preparation::Idle=>PreparationStatus{phase:"idle",version:None},
   Preparation::Preparing=>PreparationStatus{phase:"preparing",version:None},
   Preparation::Ready(update)=>PreparationStatus{phase:"ready",version:Some(update.version.clone())},
  })
 }
 fn discard(&self)->Result<(),String>{
  let mut state=self.inner.lock().map_err(|_|"Update state unavailable")?;
  if matches!(*state,Preparation::Preparing){return Err("Update preparation is still running".into())}
  *state=Preparation::Idle;Ok(())
 }
}
struct PreparationLease<'a>{state:&'a UpdateState,finished:bool}
impl PreparationLease<'_>{
 fn finish(mut self,update:AuthorizedUpdate)->Result<(),String>{
  let mut state=self.state.inner.lock().map_err(|_|"Update state unavailable")?;
  *state=Preparation::Ready(update);self.finished=true;Ok(())
 }
}
impl Drop for PreparationLease<'_>{
 fn drop(&mut self){if !self.finished{if let Ok(mut state)=self.state.inner.lock(){if matches!(*state,Preparation::Preparing){*state=Preparation::Idle;}}}}
}
// Distribution is a compile-time packaging contract, not inferred from a
// writable marker, filename, or frontend selection. Unmarked builds use
// manual updates until release packaging explicitly sets the mode.
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize)]
#[serde(rename_all="snake_case")]
pub(crate) enum Distribution{Portable,Installed,Debian,Unknown}
fn distribution_for(platform:&str,marker:Option<&str>)->Distribution{
 match (platform,marker){
  ("windows",Some("portable"))=>Distribution::Portable,
  ("windows",Some("installed"))=>Distribution::Installed,
  ("linux",Some("debian"))=>Distribution::Debian,
  _=>Distribution::Unknown,
 }
}
pub(crate) fn distribution()->Distribution{
 distribution_for(std::env::consts::OS,option_env!("SPARK_DISTRIBUTION"))
}
#[tauri::command]
pub(crate) fn app_update_distribution()->Distribution{distribution()}
const UPDATE_SIBLINGS:[&str;4]=["SPARK.update-reservation","SPARK.next","SPARK.previous","SPARK.failed"];
#[derive(Serialize)]
pub(crate) struct RecoveryStatus{needs_review:bool,files:Vec<String>}
fn recovery_status_at(parent:&std::path::Path)->RecoveryStatus{
 let files:Vec<String>=UPDATE_SIBLINGS.iter().filter(|name|crate::app_update_replace::require_absent(&parent.join(name)).is_err()).map(|name|(*name).to_owned()).collect();
 RecoveryStatus{needs_review:!files.is_empty(),files}
}
#[tauri::command]
pub(crate) fn app_update_recovery_status()->Result<RecoveryStatus,String>{
 if distribution()!=Distribution::Portable{return Ok(RecoveryStatus{needs_review:false,files:vec![]})}
 let exe=std::env::current_exe().map_err(|e|e.to_string())?;
 Ok(recovery_status_at(exe.parent().ok_or("Missing executable directory")?))
}
#[tauri::command]
pub(crate) async fn repair_app_update(app:tauri::AppHandle,confirmed:bool)->Result<RecoveryStatus,String>{
 if !confirmed{return Err("Explicit recovery confirmation required".into())}
 #[cfg(windows)]{
  use tauri::Manager;
  if distribution()!=Distribution::Portable{return Err("Portable recovery unavailable".into())}
  let base=app.path().app_local_data_dir().map_err(|e|e.to_string())?.join("ApplicationUpdates");
  tauri::async_runtime::spawn_blocking(move||{
   let _gate=crate::app_update_process::InstanceLease::update_gate()?;
   let current=std::env::current_exe().map_err(|e|e.to_string())?;
   crate::app_update_handoff::repair_running(&base,&current)?;
   app_update_recovery_status()
  }).await.map_err(|e|e.to_string())?
 }
 #[cfg(not(windows))]{let _=app;Err("Portable recovery unavailable".into())}
}
// Eligibility is deliberately explicit. Other distributions remain manual
// until their installer/package-manager flows are connected.
#[tauri::command]
pub(crate) fn app_update_can_install()->bool{
 if distribution()!=Distribution::Portable{return false}
 let Ok(exe)=std::env::current_exe()else{return false};
 let Some(parent)=exe.parent()else{return false};
 if !exe.file_name().and_then(|n|n.to_str()).is_some_and(|n|n.eq_ignore_ascii_case("SPARK.exe")||n.eq_ignore_ascii_case("SPARK-windows-x64.exe")){return false}
 !recovery_status_at(parent).needs_review
}
// Internal activation consumes the reviewed stage. Preserve it before any
// helper spawn, including ambiguous failures; never let TempDir remove a
// transaction that another process may still own.
#[cfg(windows)]
pub(crate) fn activate_portable(state:&UpdateState,session:&crate::media::InstallSession,version:&str)->Result<(),String>{
 use crate::app_update_replace as replace;
 if !app_update_can_install(){return Err("Automatic portable replacement unavailable; check distribution and pending recovery files".into())}
 let mut guard=state.inner.lock().map_err(|_|"Update state unavailable")?;
 let Preparation::Ready(update)=&*guard else{return Err("No verified update staged".into())};
 if update.version!=version||update.asset.name!="SPARK-windows-x64.exe"{return Err("Selected update is not the staged portable image".into())}
 update.verify()?;
 let original=std::env::current_exe().map_err(|e|e.to_string())?;
 let old=replace::identity(&original)?;
 let new=replace::Identity{bytes:update.asset.size,sha256:update.asset.sha256.clone()};
 let token=crate::app_update_helper::fresh_token()?;
 session.reserve_update_shutdown()?;
 let result=(||{
  let Preparation::Ready(update)=std::mem::replace(&mut *guard,Preparation::Preparing) else{return Err("Staged update changed".into())};
  let stage=update.staged.preserve();
  crate::app_update_handoff::write_handoff(&stage,token.clone(),update.version,old,new,update.signature)?;
  let helper=crate::app_update_helper::launch(&stage,token)?;
  let _child=helper.authorize()?;
  Ok(())
 })();
 if result.is_err(){*guard=Preparation::Idle;session.release_shutdown();}
 result
}
#[tauri::command]
pub(crate) async fn install_app_update(app:tauri::AppHandle,version:String,confirmed:bool)->Result<(),String>{
 if !confirmed{return Err("Explicit application update confirmation required".into())}
 #[cfg(windows)]
 {
  use tauri::Manager;
  let worker=app.clone();
  tauri::async_runtime::spawn_blocking(move||{
   let state=worker.state::<UpdateState>();
   let session=worker.state::<std::sync::Arc<crate::media::InstallSession>>();
   activate_portable(&state,&session,&version)
  }).await.map_err(|e|e.to_string())??;
  // The exact helper has acknowledged authorization and is waiting on
  // this process. Exit only now, with USB writes reserved against entry.
  app.exit(0);
  Ok(())
 }
 #[cfg(not(windows))]
 {let _=(app,version);Err("Use the native package manager to update this distribution".into())}
}
#[derive(Clone,Serialize)]
pub(crate) struct UpdateProgress{received:u64,total:u64}
#[tauri::command]
pub async fn prepare_app_update(app:tauri::AppHandle,state:tauri::State<'_,UpdateState>,version:String,name:String,progress:tauri::ipc::Channel<UpdateProgress>)->Result<PreparationStatus,String>{
 use tauri::Manager;
 let lease=state.begin()?;
 let base=app.path().app_local_data_dir().map_err(|e|e.to_string())?.join("ApplicationUpdates");
 let mut last=std::time::Instant::now();
 let update=prepare_authorized_update(&base,&version,&name,move |received,total|{
  if received==0||received==total||last.elapsed()>=std::time::Duration::from_millis(100){
   let _=progress.send(UpdateProgress{received,total});last=std::time::Instant::now();
  }
 }).await?;
 lease.finish(update)?;state.status()
}
// Export only the verified Debian artifact. No privilege escalation, shell
// execution, or modification of package-manager-owned files.
#[tauri::command]
pub(crate) async fn export_debian_update(app:tauri::AppHandle,version:String)->Result<bool,String>{
 if distribution()!=Distribution::Debian{return Err("Debian package export unavailable for this distribution".into())}
 use tauri::Manager;
 tauri::async_runtime::spawn_blocking(move||{
  let state=app.state::<UpdateState>();
  let guard=state.inner.lock().map_err(|_|"Update state unavailable")?;
  let Preparation::Ready(update)=&*guard else{return Err("No verified update staged".into())};
  if update.version!=version||update.asset.name!="SPARK-linux-amd64.deb"{return Err("Selected update is not the staged Debian package".into())}
  update.verify()?;
  let Some(folder)=rfd::FileDialog::new().set_title("Save verified Debian package to folder").pick_folder()else{return Ok(false)};
  update.staged.export_debian(&folder)?;
  Ok(true)
 }).await.map_err(|e|e.to_string())?
}
#[tauri::command]
pub fn app_update_status(state:tauri::State<'_,UpdateState>)->Result<PreparationStatus,String>{state.status()}
#[tauri::command]
pub fn discard_app_update(state:tauri::State<'_,UpdateState>)->Result<(),String>{state.discard()}
// Narrow verifier shared with a future helper. No caller-controlled URL,
// key, or distribution type; the signed identity must be a portable image.
#[allow(dead_code)]
pub(crate) fn verify_portable_signature(version:&str,identity:&crate::app_update_replace::Identity,encoded:&str)->Result<(),String>{
 let asset=UpdateArtifact{name:"SPARK-windows-x64.exe".into(),size:identity.bytes,sha256:identity.sha256.clone(),url:String::new()};
 signature::verify_publisher(version,&asset,encoded)
}
#[cfg(all(test,windows))]
pub(crate) fn fixture_portable_signature(version:&str,id:&crate::app_update_replace::Identity)->String{
 signature::fixture_sign(version,id)
}
#[cfg(all(test,windows))]
pub(crate) fn verify_fixture_portable_signature(version:&str,id:&crate::app_update_replace::Identity,encoded:&str)->Result<(),String>{
 signature::fixture_verify(version,id,encoded)
}
// Publisher authorization binds the exact release version, platform artifact,
// byte count and SHA-256, independently of GitHub's metadata. Production
// trust is anchored to the owner-provisioned public key.
#[allow(dead_code)]
mod signature {
 use super::{UpdateArtifact,MAX_ARTIFACT,parse_tag};
 use ed25519_dalek::{Signature,VerifyingKey};
 use base64::{Engine as _,engine::general_purpose::STANDARD};
 const TRUSTED_PUBLIC_KEY:&str=include_str!("../../update-public-key.txt");
 fn trusted_key()->Result<[u8;32],String>{
  let bytes=STANDARD.decode(TRUSTED_PUBLIC_KEY.trim()).map_err(|_|"Invalid embedded update key")?;
  bytes.try_into().map_err(|_|"Invalid embedded update key length".into())
 }
 fn message(version:&str,asset:&UpdateArtifact)->Result<Vec<u8>,String>{
  let v=parse_tag(version).ok_or("Invalid signed update version")?;
  if v.to_string()!=version||!["SPARK-windows-x64.exe","SPARK-windows-x64-setup.exe","SPARK-linux-amd64.deb"].contains(&asset.name.as_str())||asset.size==0||asset.size>MAX_ARTIFACT||asset.sha256.len()!=64||!asset.sha256.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b)){return Err("Invalid signed update identity".into())}
  Ok(format!("SPARK application update v1\nrepository=Nyx-Asteria/Spark-Desktop\nversion={version}\nasset={}\nsize={}\nsha256={}\n",asset.name,asset.size,asset.sha256).into_bytes())
 }
 fn verify_with_key(key:&[u8;32],version:&str,asset:&UpdateArtifact,encoded:&str)->Result<(),String>{
  // Canonical padded base64, no whitespace except a single optional final LF.
  let encoded=encoded.strip_suffix('\n').unwrap_or(encoded);
  if encoded.len()!=88{return Err("Invalid update signature encoding".into())}
  let raw=STANDARD.decode(encoded).map_err(|_|"Invalid update signature encoding")?;
  if STANDARD.encode(&raw)!=encoded{return Err("Noncanonical update signature".into())}
  let sig=Signature::from_slice(&raw).map_err(|_|"Invalid update signature length")?;
  let key=VerifyingKey::from_bytes(key).map_err(|_|"Invalid trusted update key")?;
  key.verify_strict(&message(version,asset)?,&sig).map_err(|_|"Publisher signature verification failed".into())
 }
 pub(super) fn verify_publisher(version:&str,asset:&UpdateArtifact,encoded:&str)->Result<(),String>{
  let key=trusted_key()?;
  verify_with_key(&key,version,asset,encoded)
 }
 #[cfg(all(test,windows))]
 fn fixture_asset(id:&crate::app_update_replace::Identity)->UpdateArtifact{
  UpdateArtifact{name:"SPARK-windows-x64.exe".into(),size:id.bytes,sha256:id.sha256.clone(),url:String::new()}
 }
 #[cfg(all(test,windows))]
 pub(super) fn fixture_sign(version:&str,id:&crate::app_update_replace::Identity)->String{
  use ed25519_dalek::{SigningKey,Signer};
  STANDARD.encode(SigningKey::from_bytes(&[7;32]).sign(&message(version,&fixture_asset(id)).unwrap()).to_bytes())
 }
 #[cfg(all(test,windows))]
 pub(super) fn fixture_verify(version:&str,id:&crate::app_update_replace::Identity,encoded:&str)->Result<(),String>{
  let public=ed25519_dalek::SigningKey::from_bytes(&[7;32]).verifying_key().to_bytes();
  verify_with_key(&public,version,&fixture_asset(id),encoded)
 }
 #[cfg(test)]
 mod tests{
  use super::*;
  use ed25519_dalek::{SigningKey,Signer};
  fn asset()->UpdateArtifact{UpdateArtifact{name:"SPARK-windows-x64.exe".into(),size:123,sha256:"a".repeat(64),url:String::new()}}
  #[test]fn exact_identity_and_signature_required(){
   // Deterministic fixture keys only; never trusted by production.
   let key=SigningKey::from_bytes(&[7;32]);let public=key.verifying_key().to_bytes();
   let a=asset();let sig=STANDARD.encode(key.sign(&message("1.0.1",&a).unwrap()).to_bytes());
   assert!(verify_with_key(&public,"1.0.1",&a,&sig).is_ok());
   assert!(verify_with_key(&public,"1.0.2",&a,&sig).is_err());
   let mut other=a.clone();other.name="SPARK-windows-x64-setup.exe".into();assert!(verify_with_key(&public,"1.0.1",&other,&sig).is_err());
   other=a.clone();other.size+=1;assert!(verify_with_key(&public,"1.0.1",&other,&sig).is_err());
   other=a.clone();other.sha256="b".repeat(64);assert!(verify_with_key(&public,"1.0.1",&other,&sig).is_err());
   assert!(verify_with_key(&SigningKey::from_bytes(&[8;32]).verifying_key().to_bytes(),"1.0.1",&a,&sig).is_err());
   assert!(verify_with_key(&public,"1.0.1",&a,"invalid").is_err());
   assert!(verify_publisher("1.0.1",&a,&sig).is_err());
   assert!(VerifyingKey::from_bytes(&trusted_key().unwrap()).is_ok());
  }
 }
}
// Private staging is deliberately not exposed over IPC until signing and
// installation policy are ready. Dropping the owner removes temporary bytes.
mod download {
 use super::{UpdateArtifact,MAX_ARTIFACT};
 use sha2::{Digest,Sha256};
 use std::io::{Read,Write};
 use std::path::Path;
 struct ExactWriter<W:Write>{writer:W,expected:u64,total:u64,hash:Sha256}
 impl<W:Write> ExactWriter<W>{
  fn new(writer:W,expected:u64)->Result<Self,String>{
   if expected==0||expected>MAX_ARTIFACT{return Err("Update size outside limit".into())}
   Ok(Self{writer,expected,total:0,hash:Sha256::new()})
  }
  fn push(&mut self,chunk:&[u8])->Result<u64,String>{
   let n=self.total.checked_add(chunk.len() as u64).ok_or("Update size overflow")?;
   if n>self.expected{return Err("Update exceeds declared size".into())}
   self.writer.write_all(chunk).map_err(|e|e.to_string())?;
   self.hash.update(chunk);self.total=n;Ok(n)
  }
  fn finish(mut self,expected_hash:&str)->Result<W,String>{
   if self.total!=self.expected||format!("{:x}",self.hash.finalize())!=expected_hash{return Err("Update size or SHA-256 mismatch".into())}
   self.writer.flush().map_err(|e|e.to_string())?;Ok(self.writer)
  }
 }
 fn local_stage(base:&Path)->Result<tempfile::TempDir,String>{
  // Base comes only from Tauri's app-local data directory, not frontend,
  // TEMP environment selection, executable location or USB destination.
  std::fs::create_dir_all(base).map_err(|e|e.to_string())?;
  let parent=crate::destination::HeldDirectory::open(base)?;
  let dir=tempfile::Builder::new().prefix("spark-app-update-").tempdir_in(parent.path()).map_err(|e|e.to_string())?;
  let child=crate::destination::HeldDirectory::open(dir.path())?;
  if !parent.same_volume(&child){return Err("Update stage crosses filesystem boundary".into())}
  parent.check()?;child.check()?;Ok(dir)
 }
 fn verify(path:&Path,asset:&UpdateArtifact)->Result<(),String>{
  let meta=std::fs::symlink_metadata(path).map_err(|e|e.to_string())?;
  if !meta.is_file()||meta.file_type().is_symlink()||meta.len()!=asset.size{return Err("Staged update file type or size mismatch".into())}
  let mut file=std::fs::File::open(path).map_err(|e|e.to_string())?;
  let mut writer=ExactWriter::new(std::io::sink(),asset.size)?;
  let mut buf=[0u8;65536];
  loop{let n=file.read(&mut buf).map_err(|e|e.to_string())?;if n==0{break}writer.push(&buf[..n])?;}
  writer.finish(&asset.sha256)?;Ok(())
 }
 #[allow(dead_code)]
 pub(super) struct StagedUpdate{directory:tempfile::TempDir,asset:UpdateArtifact}
 #[allow(dead_code)]
 impl StagedUpdate{
  pub(super) fn verify(&self)->Result<(),String>{verify(&self.directory.path().join("payload.part"),&self.asset)}
  pub(super) fn export_debian(&self,folder:&Path)->Result<(),String>{
   if self.asset.name!="SPARK-linux-amd64.deb"{return Err("Not a Debian package".into())}
   let held=crate::destination::HeldDirectory::open(folder)?;
   let target=held.path().join("SPARK-linux-amd64.deb");
   let mut source=std::fs::File::open(self.directory.path().join("payload.part")).map_err(|e|e.to_string())?;
   let mut temp=tempfile::NamedTempFile::new_in(held.path()).map_err(|e|e.to_string())?;
   {
    let mut writer=ExactWriter::new(temp.as_file_mut(),self.asset.size)?;
    let mut buf=[0u8;65536];
    loop{let n=source.read(&mut buf).map_err(|e|e.to_string())?;if n==0{break}writer.push(&buf[..n])?;}
    writer.finish(&self.asset.sha256)?.sync_all().map_err(|e|e.to_string())?;
   }
   verify(temp.path(),&self.asset)?;
   held.check()?;
   temp.persist_noclobber(&target).map_err(|e|format!("Could not save package (existing files are preserved): {}",e.error))?;
   held.check()?;
   verify(&target,&self.asset)?;
   #[cfg(unix)]held.file().sync_all().map_err(|e|e.to_string())?;
   Ok(())
  }
  #[cfg(windows)]
  pub(super) fn preserve(self)->std::path::PathBuf{self.directory.keep()}
 }
 // Only called with an asset obtained from native official release discovery.
 // No user-provided URLs, destinations or executable filenames are accepted.
 #[allow(dead_code)]
 pub(super) async fn stage(base:&Path,asset:UpdateArtifact,mut progress:impl FnMut(u64,u64)+Send)->Result<StagedUpdate,String>{
  let dir=local_stage(base)?;
  let held=crate::destination::HeldDirectory::open(dir.path())?;
  let client=super::asset_client()?;
  let mut response=client.get(&asset.url).send().await.map_err(|e|e.to_string())?;
  if !response.status().is_success(){return Err(format!("Update asset HTTP {}",response.status()))}
  if response.content_length().is_some_and(|n|n!=asset.size){return Err("Update content length mismatch".into())}
  let path=dir.path().join("payload.part");
  let file=std::fs::OpenOptions::new().write(true).create_new(true).open(&path).map_err(|e|e.to_string())?;
  let mut writer=ExactWriter::new(file,asset.size)?;
  progress(0,asset.size);
  while let Some(chunk)=response.chunk().await.map_err(|e|e.to_string())?{
   held.check()?;let done=writer.push(&chunk)?;progress(done,asset.size);
  }
  let file=writer.finish(&asset.sha256)?;file.sync_all().map_err(|e|e.to_string())?;drop(file);
  held.check()?;drop(held);let staged=StagedUpdate{directory:dir,asset};staged.verify()?;Ok(staged)
 }
 #[cfg(test)]
 mod tests{
  use super::*;
  fn hash(bytes:&[u8])->String{format!("{:x}",Sha256::digest(bytes))}
  #[test]fn exact_stream_and_short_or_corrupt_response(){
   let mut w=ExactWriter::new(Vec::new(),5).unwrap();assert_eq!(w.push(b"he").unwrap(),2);assert_eq!(w.push(b"llo").unwrap(),5);assert_eq!(w.finish(&hash(b"hello")).unwrap(),b"hello");
   let mut w=ExactWriter::new(Vec::new(),5).unwrap();w.push(b"hell").unwrap();assert!(w.finish(&hash(b"hello")).is_err());
   let mut w=ExactWriter::new(Vec::new(),5).unwrap();w.push(b"wrong").unwrap();assert!(w.finish(&hash(b"hello")).is_err());
  }
  #[test]fn oversize_rejected_before_write(){
   assert!(ExactWriter::new(Vec::new(),0).is_err());assert!(ExactWriter::new(Vec::new(),MAX_ARTIFACT+1).is_err());
   let mut w=ExactWriter::new(Vec::new(),3).unwrap();w.push(b"ab").unwrap();assert!(w.push(b"cd").is_err());assert_eq!(w.writer,b"ab");
  }
  #[test]fn local_stage_is_unique_and_scoped(){
   let root=tempfile::tempdir().unwrap();let base=root.path().join("app-data");
   let a=local_stage(&base).unwrap();let b=local_stage(&base).unwrap();
   assert_eq!(a.path().parent(),Some(base.as_path()));assert_ne!(a.path(),b.path());
   let path=a.path().to_owned();drop(a);assert!(!path.exists());assert!(b.path().exists());
   let file=root.path().join("not-directory");std::fs::write(&file,b"keep").unwrap();
   assert!(local_stage(&file).is_err());assert_eq!(std::fs::read(file).unwrap(),b"keep");
  }
  #[test]fn debian_export_preserves_existing_files_and_rejects_tampering(){
   let dir=tempfile::tempdir().unwrap();
   let destination=tempfile::tempdir().unwrap();
   let path=dir.path().join("payload.part");
   let target=destination.path().join("SPARK-linux-amd64.deb");
   std::fs::write(&path,b"hello").unwrap();
   let staged=StagedUpdate{directory:dir,asset:UpdateArtifact{name:"SPARK-linux-amd64.deb".into(),size:5,sha256:hash(b"hello"),url:String::new()}};
   staged.export_debian(destination.path()).unwrap();
   assert_eq!(std::fs::read(&target).unwrap(),b"hello");
   assert_eq!(std::fs::read(&path).unwrap(),b"hello");
   std::fs::write(&target,b"keep existing").unwrap();
   assert!(staged.export_debian(destination.path()).is_err());
   assert_eq!(std::fs::read(&target).unwrap(),b"keep existing");
   assert_eq!(std::fs::read_dir(destination.path()).unwrap().count(),1);
   std::fs::remove_file(&target).unwrap();
   std::fs::write(&path,b"wrong").unwrap();
   assert!(staged.export_debian(destination.path()).is_err());
   assert!(!target.exists());
   assert_eq!(std::fs::read_dir(destination.path()).unwrap().count(),0);
  }
  #[test]fn non_debian_asset_cannot_be_exported_as_debian(){
   let dir=tempfile::tempdir().unwrap();
   let destination=tempfile::tempdir().unwrap();
   std::fs::write(dir.path().join("payload.part"),b"hello").unwrap();
   let staged=StagedUpdate{directory:dir,asset:UpdateArtifact{name:"SPARK-windows-x64.exe".into(),size:5,sha256:hash(b"hello"),url:String::new()}};
   assert!(staged.export_debian(destination.path()).is_err());
   assert_eq!(std::fs::read_dir(destination.path()).unwrap().count(),0);
  }
  #[test]fn readback_detects_tampering_and_drop_cleans_stage(){
   let dir=tempfile::tempdir().unwrap();let path=dir.path().join("payload.part");std::fs::write(&path,b"hello").unwrap();
   let staged=StagedUpdate{directory:dir,asset:UpdateArtifact{name:"test".into(),size:5,sha256:hash(b"hello"),url:String::new()}};
   staged.verify().unwrap();std::fs::write(&path,b"wrong").unwrap();assert!(staged.verify().is_err());drop(staged);assert!(!path.exists());
  }
 }
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn recovery_status_detects_only_fixed_transaction_siblings(){
  let dir=tempfile::tempdir().unwrap();
  std::fs::write(dir.path().join("unrelated.txt"),b"keep").unwrap();
  assert!(!recovery_status_at(dir.path()).needs_review);
  std::fs::write(dir.path().join("SPARK.next"),b"candidate").unwrap();
  std::fs::create_dir(dir.path().join("SPARK.previous")).unwrap();
  let status=recovery_status_at(dir.path());
  assert!(status.needs_review);
  assert_eq!(status.files,vec!["SPARK.next".to_owned(),"SPARK.previous".to_owned()]);
  assert!(dir.path().join("SPARK.next").exists());
 }
 #[test]fn distribution_matches_compile_time_marker(){
  let expected=match (std::env::consts::OS,std::env::var("SPARK_DISTRIBUTION").ok().as_deref()){
   ("windows",Some("portable"))=>Distribution::Portable,
   ("windows",Some("installed"))=>Distribution::Installed,
   ("linux",Some("debian"))=>Distribution::Debian,
   _=>Distribution::Unknown,
  };
  assert_eq!(distribution(),expected);
 }
 #[test]fn distribution_is_explicit_and_platform_specific(){
  assert_eq!(distribution_for("windows",Some("portable")),Distribution::Portable);
  assert_eq!(distribution_for("windows",Some("installed")),Distribution::Installed);
  assert_eq!(distribution_for("linux",Some("debian")),Distribution::Debian);
  assert_eq!(distribution_for("windows",None),Distribution::Unknown);
  assert_eq!(distribution_for("linux",Some("portable")),Distribution::Unknown);
  assert_eq!(distribution_for("windows",Some("unknown")),Distribution::Unknown);
 }
 fn r(tag:&str,pre:bool,draft:bool)->Release{Release{tag_name:tag.into(),draft,prerelease:pre,assets:vec![]}}
 fn check(current:&str,releases:&[Release])->Option<String>{discover(&Version::parse(current).unwrap(),releases).available}
 #[test]fn stable_channel_ignores_prereleases_and_drafts(){
  assert_eq!(check("1.0.0",&[r("v2.0.0-rc.1",true,false),r("v3.0.0",false,true),r("v1.0.1",false,false)]).as_deref(),Some("1.0.1"));
 }
 #[test]fn candidate_can_upgrade_to_stable_or_newer_candidate(){
  assert_eq!(check("1.0.0-rc.1",&[r("v1.0.0-rc.1",true,false),r("v1.0.0",false,false)]).as_deref(),Some("1.0.0"));
  assert_eq!(check("1.0.0-rc.1",&[r("v1.0.0",false,true)]),None);
  assert_eq!(check("1.0.0-rc.2",&[r("v1.0.0-rc.10",true,false)]).as_deref(),Some("1.0.0-rc.10"));
  assert_eq!(check("1.0.0-rc.2",&[r("v1.0.0-rc.10",true,false),r("v1.0.0",false,false)]).as_deref(),Some("1.0.0"));
 }
 #[test]fn rejects_old_equal_invalid_and_inconsistent_tags(){
  assert_eq!(check("1.0.0",&[r("v0.9.0",false,false),r("v1.0.0",false,false),r("latest",false,false),r("v2.0.0-rc.1",false,false),r("v2.0.0+build",false,false)]),None);
 }
 #[test]fn artifact_requires_exact_release_url_digest_size_and_unique_name(){
  let mut release=r("v1.0.1",false,false);let name="SPARK-windows-x64.exe";let url=format!("https://github.com/Nyx-Asteria/Spark-Desktop/releases/download/v1.0.1/{name}");
  let make=||ReleaseAsset{name:name.into(),size:100,browser_download_url:url.clone(),digest:Some(format!("sha256:{}","a".repeat(64)))};
  release.assets.push(make());assert_eq!(artifact(&release,name).unwrap().size,100);
  release.assets[0].browser_download_url="https://example.com/update.exe".into();assert!(artifact(&release,name).is_none());
  release.assets[0]=make();release.assets[0].digest=None;assert!(artifact(&release,name).is_none());
  release.assets[0]=make();release.assets[0].size=MAX_ARTIFACT+1;assert!(artifact(&release,name).is_none());
  release.assets[0]=make();release.assets.push(make());assert!(artifact(&release,name).is_none());
 }
 #[test]fn sidecar_and_review_are_bound_to_exact_release(){
  let Some(name)=platform_assets().first().copied()else{return};
  let mut release=r("v1.0.1",false,false);
  let make=|name:&str,size:u64|ReleaseAsset{name:name.into(),size,browser_download_url:format!("https://github.com/Nyx-Asteria/Spark-Desktop/releases/download/v1.0.1/{name}"),digest:Some(format!("sha256:{}","a".repeat(64)))};
  release.assets.push(make(name,100));
  let current=Version::parse("1.0.0").unwrap();
  assert!(reviewed_assets(&current,std::slice::from_ref(&release),"1.0.1",name).is_err());
  let sig=format!("{name}.sig");release.assets.push(make(&sig,89));
  assert!(reviewed_assets(&current,std::slice::from_ref(&release),"1.0.1",name).is_ok());
  assert!(reviewed_assets(&current,std::slice::from_ref(&release),"1.0.2",name).is_err());
  assert!(reviewed_assets(&current,std::slice::from_ref(&release),"1.0.1","arbitrary.exe").is_err());
  release.assets[1].size=90;assert!(reviewed_assets(&current,std::slice::from_ref(&release),"1.0.1",name).is_err());
  release.assets[1]=make(&sig,89);release.assets.push(make(&sig,89));
  assert!(reviewed_assets(&current,std::slice::from_ref(&release),"1.0.1",name).is_err());
 }
 #[test]fn preparation_lease_resets_after_failure_and_excludes_overlap(){
  let state=UpdateState::default();
  assert_eq!(state.status().unwrap().phase,"idle");
  let lease=state.begin().unwrap();assert_eq!(state.status().unwrap().phase,"preparing");
  assert!(state.begin().is_err());assert!(state.discard().is_err());
  drop(lease);assert_eq!(state.status().unwrap().phase,"idle");
  assert!(state.begin().is_ok());assert!(state.discard().is_ok());
 }
 #[test]fn empty_catalog_is_not_an_update(){assert_eq!(check("1.0.0",&[]),None);}
}
