//! Portable replacement transaction foundation. No process launch or IPC.
//! Caller must hold exclusive ownership, ensure old process exited, and
//! independently authenticate the payload. Never invoke for installed builds.
#![allow(dead_code)]
use std::{fs,io::{Read,Write},path::Path};
use sha2::{Digest,Sha256};
const MAX:u64=256*1024*1024;
#[derive(Clone,Debug,PartialEq,Eq,serde::Serialize,serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Identity{pub bytes:u64,pub sha256:String}
pub(crate) fn identity(path:&Path)->Result<Identity,String>{
 let meta=fs::symlink_metadata(path).map_err(|e|e.to_string())?;
 if !meta.is_file()||meta.file_type().is_symlink()||meta.len()==0||meta.len()>MAX{return Err("Invalid executable type or size".into())}
 #[cfg(windows)]{
  use std::os::windows::fs::MetadataExt;
  if meta.file_attributes()&0x400!=0{return Err("Executable is a reparse point".into())}
 }
 let mut f=fs::File::open(path).map_err(|e|e.to_string())?;
 let mut hash=Sha256::new();let mut buf=[0u8;65536];let mut bytes=0u64;
 loop{let n=f.read(&mut buf).map_err(|e|e.to_string())?;if n==0{break}bytes+=n as u64;if bytes>meta.len(){return Err("Executable grew during verification".into())}hash.update(&buf[..n]);}
 if bytes!=meta.len(){return Err("Executable length changed".into())}
 Ok(Identity{bytes,sha256:format!("{:x}",hash.finalize())})
}
fn require(path:&Path,expected:&Identity)->Result<(),String>{
 if identity(path)?!=*expected{return Err("Executable identity mismatch".into())}Ok(())
}
pub(crate) fn require_absent(path:&Path)->Result<(),String>{
 match fs::symlink_metadata(path){Err(e) if e.kind()==std::io::ErrorKind::NotFound=>Ok(()),Ok(_)=>Err("Replacement destination already exists; preserve it for review".into()),Err(e)=>Err(e.to_string())}
}
// Create a verified sibling without overwriting any existing file. The
// resulting candidate is on the same filesystem as the current executable.
pub(crate) fn copy_candidate(source:&Path,destination:&Path,expected:&Identity)->Result<(),String>{
 require(source,expected)?;
 let mut input=fs::File::open(source).map_err(|e|e.to_string())?;
 let mut output=fs::OpenOptions::new().write(true).create_new(true).open(destination).map_err(|e|e.to_string())?;
 let result=(||{
  let count=std::io::copy(&mut (&mut input).take(expected.bytes+1),&mut output).map_err(|e|e.to_string())?;
  if count!=expected.bytes{return Err("Candidate copy length mismatch".into())}
  output.flush().and_then(|_|output.sync_all()).map_err(|e|e.to_string())?;
  drop(output);require(destination,expected)
 })();
 // Do not remove a path on error: preserve evidence for explicit review.
 result
}
#[derive(Debug,PartialEq,Eq)]
pub(crate) enum Recovery{OriginalIntact,BackupCreated,AwaitingPublication,PublishedWithCandidate,NewPublished,ReviewRequired}
fn matches(path:&Path,expected:&Identity)->bool{require(path,expected).is_ok()}
pub(crate) fn classify(current:&Path,candidate:&Path,backup:&Path,old:&Identity,new:&Identity)->Recovery{
 if old==new{return Recovery::ReviewRequired}
 let c_old=matches(current,old);let c_new=matches(current,new);
 let n_new=matches(candidate,new);let b_old=matches(backup,old);
 let c_missing=require_absent(current).is_ok();let n_missing=require_absent(candidate).is_ok();let b_missing=require_absent(backup).is_ok();
 if c_old&&b_missing&&(n_new||n_missing){Recovery::OriginalIntact}
 else if c_old&&b_old&&n_new{Recovery::BackupCreated}
 else if c_missing&&b_old&&n_new{Recovery::AwaitingPublication}
 else if c_new&&b_old&&n_new{Recovery::PublishedWithCandidate}
 else if c_new&&b_old&&n_missing{Recovery::NewPublished}
 else{Recovery::ReviewRequired}
}
// This primitive is intentionally not connected to the application yet.
// no-clobber hard links reserve names atomically; on unsupported filesystems
// the operation fails without replacing the original.
pub(crate) fn publish(current:&Path,candidate:&Path,backup:&Path,old:&Identity,new:&Identity)->Result<(),String>{
 if current.parent()!=candidate.parent()||current.parent()!=backup.parent()||current==candidate||current==backup||candidate==backup||old==new{return Err("Invalid sibling replacement layout".into())}
 require(current,old)?;require(candidate,new)?;require_absent(backup)?;
 fs::hard_link(current,backup).map_err(|e|e.to_string())?;
 require(backup,old)?;require(current,old)?;require(candidate,new)?;
 fs::remove_file(current).map_err(|e|e.to_string())?;
 // Never overwrite a newly occupied current name. Restore the old name
 // if publication failed, preserving backup even if restoration also fails.
 if let Err(e)=fs::hard_link(candidate,current){
  let _=fs::hard_link(backup,current);
  return Err(format!("Publication failed: {e}; previous executable preserved at backup"));
 }
 require(current,new)?;
 fs::remove_file(candidate).map_err(|e|e.to_string())?;
 Ok(())
}
pub(crate) fn cancel_unpublished(current:&Path,candidate:&Path,backup:&Path,failed:&Path,old:&Identity,new:&Identity)->Result<(),String>{
 if current.parent()!=candidate.parent()||current.parent()!=backup.parent()||current.parent()!=failed.parent()||current==candidate||current==backup||current==failed||candidate==backup||candidate==failed||backup==failed||old==new{return Err("Invalid cancellation layout".into())}
 require(current,old)?;require_absent(backup)?;require_absent(failed)?;
 if require_absent(candidate).is_ok(){return Ok(())}
 require(candidate,new)?;
 fs::remove_file(candidate).map_err(|e|e.to_string())?;
 require(current,old)
}
pub(crate) fn restore_missing(current:&Path,backup:&Path,old:&Identity)->Result<(),String>{
 if current.parent()!=backup.parent()||current==backup{return Err("Invalid recovery layout".into())}
 require(backup,old)?;require_absent(current)?;
 fs::hard_link(backup,current).map_err(|e|e.to_string())?;require(current,old)
}
// Immutable receipt persisted before any destructive publication step.
// No arbitrary paths are serialized; caller binds the receipt to an
// exclusively owned transaction directory and known executable siblings.
#[derive(Debug,serde::Serialize,serde::Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct Receipt{schema:u32,version:String,old:Identity,new:Identity}
impl Receipt{
 pub(crate) fn new(version:String,old:Identity,new:Identity)->Result<Self,String>{
  let receipt=Self{schema:1,version,old,new};receipt.validate()?;Ok(receipt)
 }
 pub(crate) fn identities(&self)->(&Identity,&Identity){(&self.old,&self.new)}
 pub(crate) fn version(&self)->&str{&self.version}
 fn validate(&self)->Result<(),String>{
  let version=semver::Version::parse(&self.version).map_err(|_|"Invalid receipt version")?;
  if self.schema!=1||!version.build.is_empty()||version.to_string()!=self.version||self.old==self.new{return Err("Invalid replacement receipt".into())}
  for id in [&self.old,&self.new]{
   if id.bytes==0||id.bytes>MAX||id.sha256.len()!=64||!id.sha256.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b)){return Err("Invalid receipt identity".into())}
  }
  Ok(())
 }
 pub(crate) fn save(&self,path:&Path)->Result<(),String>{
  self.validate()?;
  let parent=path.parent().ok_or("Missing receipt directory")?;
  let mut temp=tempfile::NamedTempFile::new_in(parent).map_err(|e|e.to_string())?;
  serde_json::to_writer(&mut temp,self).map_err(|e|e.to_string())?;
  temp.flush().and_then(|_|temp.as_file().sync_all()).map_err(|e|e.to_string())?;
  temp.persist_noclobber(path).map_err(|e|e.to_string())?;
  #[cfg(unix)] fs::File::open(parent).and_then(|f|f.sync_all()).map_err(|e|e.to_string())?;
  Ok(())
 }
 pub(crate) fn load(path:&Path)->Result<Self,String>{
  let meta=fs::symlink_metadata(path).map_err(|e|e.to_string())?;
  if !meta.is_file()||meta.file_type().is_symlink()||meta.len()>4096{return Err("Invalid replacement receipt file".into())}
  #[cfg(windows)]{
   use std::os::windows::fs::MetadataExt;
   if meta.file_attributes()&0x400!=0{return Err("Receipt is a reparse point".into())}
  }
  let mut bytes=Vec::new();
  fs::File::open(path).map_err(|e|e.to_string())?.take(4097).read_to_end(&mut bytes).map_err(|e|e.to_string())?;
  if bytes.len()>4096{return Err("Replacement receipt exceeds limit".into())}
  let receipt:Self=serde_json::from_slice(&bytes).map_err(|e|e.to_string())?;
  receipt.validate()?;Ok(receipt)
 }
 pub(crate) fn classify(&self,current:&Path,candidate:&Path,backup:&Path)->Recovery{
  classify(current,candidate,backup,&self.old,&self.new)
 }
}
// No automatic rollback over an unknown file. Move the known failed new
// image to an exclusive recovery name before restoring the verified old one.
// Requires the new process to have exited and caller-owned exclusive access.
pub(crate) fn rollback_published(current:&Path,backup:&Path,failed:&Path,old:&Identity,new:&Identity)->Result<(),String>{
 if current.parent()!=backup.parent()||current.parent()!=failed.parent()||current==backup||current==failed||backup==failed||old==new{return Err("Invalid rollback layout".into())}
 require(current,new)?;require(backup,old)?;require_absent(failed)?;
 fs::hard_link(current,failed).map_err(|e|e.to_string())?;
 require(failed,new)?;require(current,new)?;require(backup,old)?;
 fs::remove_file(current).map_err(|e|e.to_string())?;
 restore_missing(current,backup,old)?;
 Ok(())
}
pub(crate) fn cleanup_restored(current:&Path,candidate:&Path,backup:&Path,failed:&Path,old:&Identity,new:&Identity)->Result<(),String>{
 if current.parent()!=candidate.parent()||current.parent()!=backup.parent()||current.parent()!=failed.parent()||current==candidate||current==backup||current==failed||candidate==backup||candidate==failed||backup==failed||old==new{return Err("Invalid rollback cleanup layout".into())}
 require(current,old)?;require_absent(candidate)?;
 let backup_present=require_absent(backup).is_err();
 let failed_present=require_absent(failed).is_err();
 if backup_present{require(backup,old)?;}
 if failed_present{require(failed,new)?;}
 if failed_present{fs::remove_file(failed).map_err(|e|e.to_string())?;}
 require(current,old)?;
 if backup_present{require(backup,old)?;fs::remove_file(backup).map_err(|e|e.to_string())?;}
 require(current,old)
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn restored_cleanup_requires_exact_rollback_files(){
  let d=tempfile::tempdir().unwrap();let current=d.path().join("SPARK.exe");let candidate=d.path().join("SPARK.next");let backup=d.path().join("SPARK.previous");let failed=d.path().join("SPARK.failed");
  fs::write(&current,b"old").unwrap();fs::write(&backup,b"old").unwrap();fs::write(&failed,b"new").unwrap();
  let old=identity(&current).unwrap();let new=identity(&failed).unwrap();
  fs::write(&candidate,b"unknown").unwrap();assert!(cleanup_restored(&current,&candidate,&backup,&failed,&old,&new).is_err());assert!(backup.exists()&&failed.exists());
  fs::remove_file(&candidate).unwrap();fs::write(&failed,b"tampered").unwrap();assert!(cleanup_restored(&current,&candidate,&backup,&failed,&old,&new).is_err());assert!(backup.exists());
  fs::write(&failed,b"new").unwrap();cleanup_restored(&current,&candidate,&backup,&failed,&old,&new).unwrap();
  assert_eq!(identity(&current).unwrap(),old);assert!(!backup.exists()&&!failed.exists());
  cleanup_restored(&current,&candidate,&backup,&failed,&old,&new).unwrap();
  fs::write(&backup,b"old").unwrap();cleanup_restored(&current,&candidate,&backup,&failed,&old,&new).unwrap();assert!(!backup.exists());
 }
 #[test]fn publication_preserves_exact_old_bytes(){
  let d=tempfile::tempdir().unwrap();let current=d.path().join("SPARK.exe");let candidate=d.path().join("SPARK.next");let backup=d.path().join("SPARK.previous");
  fs::write(&current,b"old executable").unwrap();fs::write(&candidate,b"new executable").unwrap();
  let old=identity(&current).unwrap();let new=identity(&candidate).unwrap();
  assert_eq!(classify(&current,&candidate,&backup,&old,&new),Recovery::OriginalIntact);
  publish(&current,&candidate,&backup,&old,&new).unwrap();
  assert_eq!(classify(&current,&candidate,&backup,&old,&new),Recovery::NewPublished);
  assert_eq!(fs::read(&backup).unwrap(),b"old executable");
 }
 #[test]fn occupied_backup_and_tampered_candidate_never_replace_original(){
  let d=tempfile::tempdir().unwrap();let current=d.path().join("SPARK.exe");let candidate=d.path().join("SPARK.next");let backup=d.path().join("SPARK.previous");
  fs::write(&current,b"old").unwrap();fs::write(&candidate,b"new").unwrap();let old=identity(&current).unwrap();let new=identity(&candidate).unwrap();
  fs::write(&backup,b"unrelated").unwrap();assert!(publish(&current,&candidate,&backup,&old,&new).is_err());assert_eq!(fs::read(&backup).unwrap(),b"unrelated");
  fs::remove_file(&backup).unwrap();fs::write(&candidate,b"bad").unwrap();assert!(publish(&current,&candidate,&backup,&old,&new).is_err());assert_eq!(fs::read(&current).unwrap(),b"old");
 }
 #[test]fn interrupted_publication_can_restore_missing_original(){
  let d=tempfile::tempdir().unwrap();let current=d.path().join("SPARK.exe");let candidate=d.path().join("SPARK.next");let backup=d.path().join("SPARK.previous");
  fs::write(&backup,b"old").unwrap();fs::write(&candidate,b"new").unwrap();let old=identity(&backup).unwrap();let new=identity(&candidate).unwrap();
  assert_eq!(classify(&current,&candidate,&backup,&old,&new),Recovery::AwaitingPublication);
  restore_missing(&current,&backup,&old).unwrap();assert_eq!(fs::read(&current).unwrap(),b"old");
  assert!(restore_missing(&current,&backup,&old).is_err());
 }
 #[test]fn receipt_survives_and_classifies_intermediate_boundaries(){
  let d=tempfile::tempdir().unwrap();let current=d.path().join("SPARK.exe");let candidate=d.path().join("SPARK.next");let backup=d.path().join("SPARK.previous");let record=d.path().join("receipt.json");
  fs::write(&current,b"old").unwrap();fs::write(&candidate,b"new").unwrap();
  let receipt=Receipt::new("1.0.1".into(),identity(&current).unwrap(),identity(&candidate).unwrap()).unwrap();
  receipt.save(&record).unwrap();assert!(receipt.save(&record).is_err());
  let receipt=Receipt::load(&record).unwrap();
  fs::hard_link(&current,&backup).unwrap();assert_eq!(receipt.classify(&current,&candidate,&backup),Recovery::BackupCreated);
  fs::remove_file(&current).unwrap();assert_eq!(receipt.classify(&current,&candidate,&backup),Recovery::AwaitingPublication);
  fs::hard_link(&candidate,&current).unwrap();assert_eq!(receipt.classify(&current,&candidate,&backup),Recovery::PublishedWithCandidate);
  fs::remove_file(&candidate).unwrap();assert_eq!(receipt.classify(&current,&candidate,&backup),Recovery::NewPublished);
  fs::write(&record,b"invalid").unwrap();assert!(Receipt::load(&record).is_err());
 }
 #[test]fn rollback_preserves_failed_image_and_refuses_unknown_destination(){
  let d=tempfile::tempdir().unwrap();let current=d.path().join("SPARK.exe");let backup=d.path().join("SPARK.previous");let failed=d.path().join("SPARK.failed");
  fs::write(&current,b"new").unwrap();fs::write(&backup,b"old").unwrap();
  let old=identity(&backup).unwrap();let new=identity(&current).unwrap();
  fs::write(&failed,b"unrelated").unwrap();assert!(rollback_published(&current,&backup,&failed,&old,&new).is_err());assert_eq!(fs::read(&current).unwrap(),b"new");
  fs::remove_file(&failed).unwrap();rollback_published(&current,&backup,&failed,&old,&new).unwrap();
  assert_eq!(fs::read(&current).unwrap(),b"old");assert_eq!(fs::read(&backup).unwrap(),b"old");assert_eq!(fs::read(&failed).unwrap(),b"new");
 }
 #[test]fn cancellation_removes_only_verified_unpublished_candidate(){
  let d=tempfile::tempdir().unwrap();let current=d.path().join("SPARK.exe");let candidate=d.path().join("SPARK.next");let backup=d.path().join("SPARK.previous");let failed=d.path().join("SPARK.failed");
  fs::write(&current,b"old").unwrap();fs::write(&candidate,b"new").unwrap();
  let old=identity(&current).unwrap();let new=identity(&candidate).unwrap();
  fs::write(&backup,b"unknown").unwrap();assert!(cancel_unpublished(&current,&candidate,&backup,&failed,&old,&new).is_err());assert!(candidate.exists());
  fs::remove_file(&backup).unwrap();fs::write(&candidate,b"tampered").unwrap();assert!(cancel_unpublished(&current,&candidate,&backup,&failed,&old,&new).is_err());
  fs::write(&candidate,b"new").unwrap();cancel_unpublished(&current,&candidate,&backup,&failed,&old,&new).unwrap();
  assert!(!candidate.exists());assert_eq!(fs::read(&current).unwrap(),b"old");
 }
 #[test]fn copy_never_overwrites(){
  let d=tempfile::tempdir().unwrap();let source=d.path().join("source");let target=d.path().join("target");fs::write(&source,b"verified").unwrap();let id=identity(&source).unwrap();
  copy_candidate(&source,&target,&id).unwrap();assert!(copy_candidate(&source,&target,&id).is_err());assert_eq!(identity(&target).unwrap(),id);
 }
}
