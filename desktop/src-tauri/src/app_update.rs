//! Read-only discovery of SPARK's own published releases. No execution authority.
use serde::{Deserialize,Serialize};
use semver::Version;
const RELEASES:&str="https://api.github.com/repos/Nyx-Asteria/Spark-Desktop/releases?per_page=100";
const MAX_RESPONSE:usize=4*1024*1024;
#[derive(Deserialize)]
struct Release{tag_name:String,draft:bool,prerelease:bool,#[serde(default)] assets:Vec<ReleaseAsset>}
#[derive(Deserialize)]
struct ReleaseAsset{name:String,size:u64,browser_download_url:String,#[serde(default)] digest:Option<String>}
#[derive(Debug,Serialize,PartialEq,Eq)]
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
 UpdateInfo{current:current.to_string(),available:best.as_ref().map(|(v,_)|v.to_string()),release_url:best.as_ref().map(|(_,r)|format!("https://github.com/Nyx-Asteria/Spark-Desktop/releases/tag/{}",r.tag_name)),artifacts:best.map(|(_,r)|platform_assets().iter().filter_map(|name|artifact(r,name)).collect()).unwrap_or_default()}
}
fn platform_assets()->&'static [&'static str]{
 if cfg!(all(target_os="windows",target_arch="x86_64")){&["SPARK-windows-x64.exe","SPARK-windows-x64-setup.exe"]}
 else if cfg!(all(target_os="linux",target_arch="x86_64")){&["SPARK-linux-amd64.deb"]}
 else{&[]}
}
#[tauri::command]
pub async fn check_app_update()->Result<UpdateInfo,String>{
 let current=Version::parse(env!("CARGO_PKG_VERSION")).map_err(|e|e.to_string())?;
 let client=reqwest::Client::builder().user_agent(concat!("SPARK-desktop/",env!("CARGO_PKG_VERSION"))).timeout(std::time::Duration::from_secs(15)).redirect(reqwest::redirect::Policy::none()).build().map_err(|e|e.to_string())?;
 let mut response=client.get(RELEASES).header("Accept","application/vnd.github+json").send().await.map_err(|e|e.to_string())?;
 if !response.status().is_success(){return Err(format!("Update check returned HTTP {}",response.status()))}
 if response.content_length().is_some_and(|n|n>MAX_RESPONSE as u64){return Err("Update response exceeds limit".into())}
 let mut bytes=Vec::new();
 while let Some(chunk)=response.chunk().await.map_err(|e|e.to_string())?{
  if chunk.len()>MAX_RESPONSE.saturating_sub(bytes.len()){return Err("Update response exceeds limit".into())}
  bytes.extend_from_slice(&chunk);
 }
 let releases:Vec<Release>=serde_json::from_slice(&bytes).map_err(|e|e.to_string())?;
 Ok(discover(&current,&releases))
}
#[cfg(test)]
mod tests{
 use super::*;
 fn r(tag:&str,pre:bool,draft:bool)->Release{Release{tag_name:tag.into(),draft,prerelease:pre,assets:vec![]}}
 fn check(current:&str,releases:&[Release])->Option<String>{discover(&Version::parse(current).unwrap(),releases).available}
 #[test]fn stable_channel_ignores_prereleases_and_drafts(){
  assert_eq!(check("1.0.0",&[r("v2.0.0-rc.1",true,false),r("v3.0.0",false,true),r("v1.0.1",false,false)]).as_deref(),Some("1.0.1"));
 }
 #[test]fn candidate_can_upgrade_to_stable_or_newer_candidate(){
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
 #[test]fn empty_catalog_is_not_an_update(){assert_eq!(check("1.0.0",&[]),None);}
}
