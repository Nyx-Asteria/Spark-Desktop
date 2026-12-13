//! Portable update handoff validation. This module cannot launch a process,
//! publish a replacement, or accept a path from a frontend command.
#![allow(dead_code)]
use std::{fs,io::{Read,Write},path::{Path,PathBuf}};
use crate::{app_update_replace::{self as replace,Identity,Receipt},destination::HeldDirectory};
const MAX_RECORD:u64=4096;
#[derive(Debug,serde::Serialize,serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct HandoffRecord{schema:u32,token:String,version:String,old:Identity,new:Identity,signature:String}
impl HandoffRecord{
 fn validate(&self,expected_token:&str)->Result<(),String>{
  if self.schema!=1||expected_token.len()!=64||!expected_token.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b))||self.token!=expected_token{return Err("Invalid update handoff token or schema".into())}
  Receipt::new(self.version.clone(),self.old.clone(),self.new.clone())?;
  if !matches!(self.signature.len(),88|89){return Err("Invalid handoff signature size".into())}
  Ok(())
 }
 fn load(path:&Path)->Result<Self,String>{
  let meta=fs::symlink_metadata(path).map_err(|e|e.to_string())?;
  if !meta.is_file()||meta.file_type().is_symlink()||meta.len()>MAX_RECORD{return Err("Invalid handoff record".into())}
  #[cfg(windows)]{
   use std::os::windows::fs::MetadataExt;
   if meta.file_attributes()&0x400!=0{return Err("Handoff record is a reparse point".into())}
  }
  let mut bytes=Vec::new();fs::File::open(path).map_err(|e|e.to_string())?.take(MAX_RECORD+1).read_to_end(&mut bytes).map_err(|e|e.to_string())?;
  if bytes.len() as u64>MAX_RECORD{return Err("Handoff record exceeds limit".into())}
  serde_json::from_slice(&bytes).map_err(|e|e.to_string())
 }
 fn save(&self,path:&Path)->Result<(),String>{
  self.validate(&self.token)?;
  let bytes=serde_json::to_vec(self).map_err(|e|e.to_string())?;
  if bytes.len() as u64>MAX_RECORD{return Err("Handoff record exceeds limit".into())}
  let mut tmp=tempfile::NamedTempFile::new_in(path.parent().ok_or("Missing handoff parent")?).map_err(|e|e.to_string())?;
  tmp.write_all(&bytes).and_then(|_|tmp.as_file().sync_all()).map_err(|e|e.to_string())?;
  tmp.persist_noclobber(path).map_err(|e|e.to_string())?;Ok(())
 }
}
// Fixed filenames in a directory owned by the caller. No path is taken from
// the receipt; the old executable location is provided separately by a
// future authenticated native process handoff.
pub(crate) struct ValidatedHandoff{directory:HeldDirectory,record:HandoffRecord}
impl ValidatedHandoff{
 pub(crate) fn open(directory:&Path,token:&str)->Result<Self,String>{
  let held=HeldDirectory::open(directory)?;
  let record=HandoffRecord::load(&held.path().join("handoff.json"))?;
  record.validate(token)?;
  crate::app_update::verify_portable_signature(&record.version,&record.new,&record.signature)?;
  if replace::identity(&held.path().join("payload.part"))?!=record.new{return Err("Handoff payload changed".into())}
  held.check()?;
  Ok(Self{directory:held,record})
 }
 pub(crate) fn payload(&self)->Result<PathBuf,String>{
  self.directory.check()?;
  let path=self.directory.path().join("payload.part");
  if replace::identity(&path)?!=self.record.new{return Err("Handoff payload changed".into())}
  crate::app_update::verify_portable_signature(&self.record.version,&self.record.new,&self.record.signature)?;
  Ok(path)
 }
 pub(crate) fn receipt(&self)->Result<Receipt,String>{
  Receipt::new(self.record.version.clone(),self.record.old.clone(),self.record.new.clone())
 }
}
// The native caller must already own a verified portable download and
// supply a cryptographically generated token. This does not create a token,
// establish interprocess ownership, or establish process exit.
pub(crate) fn write_handoff(directory:&Path,token:String,version:String,old:Identity,new:Identity,signature:String)->Result<(),String>{
 let held=HeldDirectory::open(directory)?;
 let record=HandoffRecord{schema:1,token,version,old,new,signature};
 record.validate(&record.token)?;
 crate::app_update::verify_portable_signature(&record.version,&record.new,&record.signature)?;
 if replace::identity(&held.path().join("payload.part"))?!=record.new{return Err("Handoff payload changed".into())}
 held.check()?;record.save(&held.path().join("handoff.json"))
}
#[cfg(test)]
mod tests{
 use super::*;
 fn record()->HandoffRecord{
  HandoffRecord{schema:1,token:"a".repeat(64),version:"1.0.1".into(),old:Identity{bytes:3,sha256:"b".repeat(64)},new:Identity{bytes:3,sha256:"c".repeat(64)},signature:"A".repeat(88)}
 }
 #[test]fn record_rejects_wrong_token_and_unrecognized_fields(){
  let r=record();assert!(r.validate(&r.token).is_ok());assert!(r.validate(&"d".repeat(64)).is_err());
  let mut v=serde_json::to_value(&r).unwrap();v["path"]=serde_json::json!("arbitrary.exe");
  assert!(serde_json::from_value::<HandoffRecord>(v).is_err());
 }
 #[test]fn record_is_bounded_and_never_overwritten(){
  let dir=tempfile::tempdir().unwrap();let path=dir.path().join("handoff.json");let r=record();
  r.save(&path).unwrap();assert!(r.save(&path).is_err());assert_eq!(HandoffRecord::load(&path).unwrap().token,r.token);
  fs::write(&path,vec![b'x';4097]).unwrap();assert!(HandoffRecord::load(&path).is_err());
 }
 #[test]fn unsigned_handoff_never_authorizes_payload(){
  let dir=tempfile::tempdir().unwrap();let path=dir.path().join("payload.part");fs::write(&path,b"new").unwrap();
  let mut r=record();r.new=replace::identity(&path).unwrap();r.save(&dir.path().join("handoff.json")).unwrap();
  assert!(ValidatedHandoff::open(dir.path(),&r.token).is_err());
  assert!(write_handoff(dir.path(),r.token,r.version,r.old,r.new,r.signature).is_err());
 }
}
