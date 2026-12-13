//! Portable replacement transaction foundation. No process launch or IPC.
//! Caller must hold exclusive ownership, ensure old process exited, and
//! independently authenticate the payload. Never invoke for installed builds.
#![allow(dead_code)]
use std::{fs,io::{Read,Write},path::Path};
use sha2::{Digest,Sha256};
const MAX:u64=256*1024*1024;
#[derive(Clone,Debug,PartialEq,Eq)]
pub(crate) struct Identity{pub bytes:u64,pub sha256:String}
fn identity(path:&Path)->Result<Identity,String>{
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
fn absent(path:&Path)->Result<(),String>{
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
pub(crate) enum Recovery{OriginalIntact,AwaitingPublication,NewPublished,ReviewRequired}
fn matches(path:&Path,expected:&Identity)->bool{require(path,expected).is_ok()}
pub(crate) fn classify(current:&Path,candidate:&Path,backup:&Path,old:&Identity,new:&Identity)->Recovery{
 if old==new{return Recovery::ReviewRequired}
 let c_old=matches(current,old);let c_new=matches(current,new);
 let n_new=matches(candidate,new);let b_old=matches(backup,old);
 let c_missing=absent(current).is_ok();let n_missing=absent(candidate).is_ok();let b_missing=absent(backup).is_ok();
 if c_old&&b_missing&&(n_new||n_missing){Recovery::OriginalIntact}
 else if c_missing&&b_old&&n_new{Recovery::AwaitingPublication}
 else if c_new&&b_old&&n_missing{Recovery::NewPublished}
 else{Recovery::ReviewRequired}
}
// This primitive is intentionally not connected to the application yet.
// no-clobber hard links reserve names atomically; on unsupported filesystems
// the operation fails without replacing the original.
pub(crate) fn publish(current:&Path,candidate:&Path,backup:&Path,old:&Identity,new:&Identity)->Result<(),String>{
 if current.parent()!=candidate.parent()||current.parent()!=backup.parent()||current==candidate||current==backup||candidate==backup||old==new{return Err("Invalid sibling replacement layout".into())}
 require(current,old)?;require(candidate,new)?;absent(backup)?;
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
pub(crate) fn restore_missing(current:&Path,backup:&Path,old:&Identity)->Result<(),String>{
 if current.parent()!=backup.parent()||current==backup{return Err("Invalid recovery layout".into())}
 require(backup,old)?;absent(current)?;
 fs::hard_link(backup,current).map_err(|e|e.to_string())?;require(current,old)
}
#[cfg(test)]
mod tests{
 use super::*;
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
 #[test]fn copy_never_overwrites(){
  let d=tempfile::tempdir().unwrap();let source=d.path().join("source");let target=d.path().join("target");fs::write(&source,b"verified").unwrap();let id=identity(&source).unwrap();
  copy_candidate(&source,&target,&id).unwrap();assert!(copy_candidate(&source,&target,&id).is_err());assert_eq!(identity(&target).unwrap(),id);
 }
}
