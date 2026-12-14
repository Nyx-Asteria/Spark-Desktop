//! Portable update handoff validation and transaction coordination.
//! No process launch, frontend command or production helper entry point.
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
pub(crate) struct ValidatedHandoff{directory:HeldDirectory,record:HandoffRecord,#[cfg(all(test,windows))] fixture:bool}
impl ValidatedHandoff{
 pub(crate) fn open(directory:&Path,token:&str)->Result<Self,String>{
  let held=HeldDirectory::open(directory)?;
  let record=HandoffRecord::load(&held.path().join("handoff.json"))?;
  record.validate(token)?;
  crate::app_update::verify_portable_signature(&record.version,&record.new,&record.signature)?;
  if replace::identity(&held.path().join("payload.part"))?!=record.new{return Err("Handoff payload changed".into())}
  held.check()?;
  Ok(Self{directory:held,record,#[cfg(all(test,windows))] fixture:false})
 }
 pub(crate) fn payload(&self)->Result<PathBuf,String>{
  self.directory.check()?;
  let path=self.directory.path().join("payload.part");
  if replace::identity(&path)?!=self.record.new{return Err("Handoff payload changed".into())}
  #[cfg(all(test,windows))]
  if self.fixture{
   crate::app_update::verify_fixture_portable_signature(&self.record.version,&self.record.new,&self.record.signature)?;
   return Ok(path)
  }
  crate::app_update::verify_portable_signature(&self.record.version,&self.record.new,&self.record.signature)?;
  Ok(path)
 }
 pub(crate) fn receipt(&self)->Result<Receipt,String>{
  Receipt::new(self.record.version.clone(),self.record.old.clone(),self.record.new.clone())
 }
}
// A transaction is constructed only from a publisher-validated handoff.
// The future helper must hold the original process handle and exclusive
// destination ownership before calling publication. This type does not
// itself establish process exit or interprocess exclusivity.
pub(crate) struct PortableTransaction{
 handoff:ValidatedHandoff,
 destination:HeldDirectory,
 current:PathBuf,
 candidate:PathBuf,
 backup:PathBuf,
 failed:PathBuf,
 receipt:Receipt,
 _reservation:fs::File,
}
impl PortableTransaction{
 #[cfg(windows)]
 pub(crate) fn prepare_for_process(handoff:ValidatedHandoff,process:&crate::app_update_process::OriginalProcess)->Result<Self,String>{
  if crate::app_update::distribution()!=crate::app_update::Distribution::Portable{return Err("Helper is not a portable distribution".into())}
  let target=semver::Version::parse(&handoff.record.version).map_err(|e|e.to_string())?;
  let current=semver::Version::parse(env!("CARGO_PKG_VERSION")).map_err(|e|e.to_string())?;
  if target<=current||current.pre.is_empty()&&!target.pre.is_empty(){return Err("Portable helper refuses version outside the current release channel".into())}
  // Destination comes from the OS process handle, never a launch argument.
  Self::prepare(handoff,&process.image_path()?)
 }
 fn prepare(handoff:ValidatedHandoff,current:&Path)->Result<Self,String>{
  if !current.is_absolute()||!current.file_name().and_then(|n|n.to_str()).is_some_and(|n|n.eq_ignore_ascii_case("SPARK.exe")||n.eq_ignore_ascii_case("SPARK-windows-x64.exe")){
   return Err("Expected absolute portable SPARK executable location".into())
  }
  let destination=HeldDirectory::open(current.parent().ok_or("Missing executable parent")?)?;
  let current=destination.path().join(current.file_name().ok_or("Missing executable name")?);
  let candidate=destination.path().join("SPARK.next");
  let backup=destination.path().join("SPARK.previous");
  let failed=destination.path().join("SPARK.failed");
  let receipt=handoff.receipt()?;
  let (old,new)=receipt.identities();
  if replace::identity(&current)?!=*old{return Err("Original executable changed".into())}
  for path in [&candidate,&backup,&failed]{replace::require_absent(path)?;}
  let record=handoff.directory.path().join("replacement.json");
  let payload=handoff.payload()?;
  receipt.save(&record)?;
  destination.check()?;
  let mut reservation=fs::OpenOptions::new().write(true).create_new(true).open(destination.path().join("SPARK.update-reservation")).map_err(|e|format!("Destination reservation unavailable: {e}"))?;
  reservation.write_all(handoff.record.token.as_bytes()).and_then(|_|reservation.sync_all()).map_err(|e|e.to_string())?;
  replace::copy_candidate(&payload,&candidate,new)?;
  destination.check()?;
  Ok(Self{handoff,destination,current,candidate,backup,failed,receipt,_reservation:reservation})
 }
 fn check(&self)->Result<(),String>{
  self.destination.check()?;
  let marker=self.destination.path().join("SPARK.update-reservation");
  let meta=fs::symlink_metadata(&marker).map_err(|e|e.to_string())?;
  if !meta.is_file()||meta.file_type().is_symlink()||meta.len()!=64{return Err("Destination reservation changed".into())}
  #[cfg(windows)]{
   use std::os::windows::fs::MetadataExt;
   if meta.file_attributes()&0x400!=0{return Err("Destination reservation is a reparse point".into())}
  }
  let mut token=Vec::new();fs::File::open(marker).map_err(|e|e.to_string())?.take(65).read_to_end(&mut token).map_err(|e|e.to_string())?;
  if token!=self.handoff.record.token.as_bytes(){return Err("Destination reservation changed".into())}
  self.handoff.payload()?;
  let stored=Receipt::load(&self.handoff.directory.path().join("replacement.json"))?;
  if stored!=self.receipt{return Err("Replacement receipt changed".into())}
  Ok(())
 }
 // Call only after the exact old process is observed exited, with exclusive
 // ownership of the destination. No caller-controlled boolean is exposed.
 #[cfg(windows)]
 pub(crate) fn wait_and_publish(&self,process:&crate::app_update_process::OriginalProcess,timeout:std::time::Duration)->Result<(),String>{
  if !process.wait(timeout)?{
   self.cancel_before_publication()?;
   return Err("Original SPARK process did not exit; replacement cancelled".into())
  }
  let _instance=crate::app_update_process::InstanceLease::acquire()?;
  self.publish_after_exit()
 }
 fn publish_after_exit(&self)->Result<(),String>{
  self.check()?;
  let (old,new)=self.receipt.identities();
  if self.receipt.classify(&self.current,&self.candidate,&self.backup)!=replace::Recovery::OriginalIntact{return Err("Unexpected replacement state".into())}
  replace::publish(&self.current,&self.candidate,&self.backup,old,new)?;
  self.destination.check()?;
  Ok(())
 }
 pub(crate) fn rollback_after_exit(&self)->Result<(),String>{
  self.check()?;
  let (old,new)=self.receipt.identities();
  replace::rollback_published(&self.current,&self.backup,&self.failed,old,new)?;
  self.destination.check()
 }
 // Restart only the verified published image, never a path from IPC.
 #[cfg(windows)]
 pub(crate) fn restart_and_supervise(&self)->Result<(),String>{
  use crate::app_update_health::{supervise_startup,Decision};
  use std::{process::{Command,Stdio},time::Duration};
  use std::os::windows::process::CommandExt;
  self.check()?;
  let (old,new)=self.receipt.identities();
  if self.recovery_state()?!=replace::Recovery::NewPublished{return Err("Replacement is not fully published".into())}
  let token=self.handoff.record.token.clone();
  let child=match Command::new(&self.current).creation_flags(0x08000000).arg("--spark-update-health")
   .current_dir(self.destination.path()).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn(){
    Ok(child)=>child,
    Err(error)=>{
     let _instance=crate::app_update_process::InstanceLease::acquire()?;
     self.rollback_after_exit()?;
     if replace::identity(&self.current)?!=*old{return Err("Restored image changed".into())}
     drop(_instance);
     self.restart_previous()?;
     return Err(format!("Updated executable failed to launch; previous version restarted: {error}"))
    }
   };
  match supervise_startup(child,token,self.receipt.version(),&new.sha256,Duration::from_secs(60))?{
   Decision::Accept=>self.finalize_accepted(),
   Decision::RollbackAfterExit=>{
    let _instance=crate::app_update_process::InstanceLease::acquire()?;
    self.rollback_after_exit()?;
    if replace::identity(&self.current)?!=*old{return Err("Restored image changed".into())}
    drop(_instance);
    self.restart_previous()?;
    Err("Updated SPARK exited before startup confirmation; previous version restarted".into())
   }
   _=>Err("Startup not confirmed; previous executable retained for recovery".into()),
  }
 }
 #[cfg(windows)]
 fn restart_previous(&self)->Result<(),String>{
  use std::process::{Command,Stdio};
  use std::os::windows::process::CommandExt;
  let child=Command::new(&self.current).creation_flags(0x08000000).arg("--spark-update-health").current_dir(self.destination.path()).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|e|format!("Previous version restored but restart failed: {e}"))?;
  use crate::app_update_health::{supervise_startup,Decision};
  match supervise_startup(child,self.handoff.record.token.clone(),env!("CARGO_PKG_VERSION"),&self.handoff.record.old.sha256,std::time::Duration::from_secs(60))?{
   Decision::Accept=>self.finalize_rollback(),
   _=>Err("Previous executable restored but restart not confirmed; recovery files retained".into()),
  }
 }
 #[cfg(windows)]
 fn finalize_rollback(&self)->Result<(),String>{
  self.check()?;
  let (old,new)=self.receipt.identities();
  self.receipt.save(&self.handoff.directory.path().join("rolled-back.json"))?;
  replace::cleanup_restored(&self.current,&self.candidate,&self.backup,&self.failed,old,new)?;
  self.check()?;
  fs::remove_file(self.destination.path().join("SPARK.update-reservation")).map_err(|e|e.to_string())
 }
 // Called only after the exact restarted child acknowledged readiness.
 // Leave the signed stage and acceptance record for subsequent recovery
 // inspection; remove only verified transaction siblings.
 #[cfg(windows)]
 fn finalize_accepted(&self)->Result<(),String>{
  self.check()?;
  let (old,new)=self.receipt.identities();
  if self.recovery_state()?!=replace::Recovery::NewPublished||replace::identity(&self.current)?!=*new||replace::identity(&self.backup)?!=*old{return Err("Accepted update requires cleanup review".into())}
  replace::require_absent(&self.failed)?;
  let path=self.handoff.directory.path().join("accepted.json");
  self.receipt.save(&path)?;
  self.check()?;
  if replace::identity(&self.backup)?!=*old{return Err("Backup changed before cleanup".into())}
  fs::remove_file(&self.backup).map_err(|e|format!("Update accepted; backup cleanup pending: {e}"))?;
  self.destination.check()?;
  // The reservation was created by this transaction and checked above.
  // Recheck its contents immediately before removing it.
  self.check()?;
  fs::remove_file(self.destination.path().join("SPARK.update-reservation")).map_err(|e|format!("Update accepted; reservation cleanup pending: {e}"))?;
  Ok(())
 }
 pub(crate) fn cancel_before_publication(&self)->Result<(),String>{
  self.check()?;
  let (old,new)=self.receipt.identities();
  replace::cancel_unpublished(&self.current,&self.candidate,&self.backup,&self.failed,old,new)?;
  self.check()?;
  fs::remove_file(self.destination.path().join("SPARK.update-reservation")).map_err(|e|e.to_string())
 }
 // Persist a bounded, non-secret terminal outcome in the validated stage.
 // Never serialize tokens, arbitrary paths or raw OS error strings.
 pub(crate) fn record_outcome(&self,phase:&str,success:bool)->Result<(),String>{
  self.handoff.directory.check()?;
  let path=self.handoff.directory.path().join("outcome.json");
  let mut file=fs::OpenOptions::new().write(true).create_new(true).open(path).map_err(|e|e.to_string())?;
  serde_json::to_writer(&mut file,&serde_json::json!({"schema":1,"version":self.receipt.version(),"phase":phase,"success":success})).map_err(|e|e.to_string())?;
  file.flush().and_then(|_|file.sync_all()).map_err(|e|e.to_string())
 }
 pub(crate) fn recovery_state(&self)->Result<replace::Recovery,String>{
  self.check()?;Ok(self.receipt.classify(&self.current,&self.candidate,&self.backup))
 }
}
// Recover only a transaction uniquely tied to the current directory marker.
 // The running executable is never replaced by this path. Caller holds the
 // Windows update gate and normal GUI instance lease.
 #[cfg(windows)]
 pub(crate) fn repair_running(base:&Path,current:&Path)->Result<(),String>{
  let destination=HeldDirectory::open(current.parent().ok_or("Missing executable directory")?)?;
  let marker=destination.path().join("SPARK.update-reservation");
  let meta=fs::symlink_metadata(&marker).map_err(|e|e.to_string())?;
  use std::os::windows::fs::MetadataExt;
  if !meta.is_file()||meta.file_attributes()&0x400!=0||meta.len()!=64{return Err("Invalid recovery reservation".into())}
  let mut token=String::new();
  fs::File::open(&marker).map_err(|e|e.to_string())?.take(65).read_to_string(&mut token).map_err(|e|e.to_string())?;
  if token.len()!=64||!token.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b)){return Err("Invalid recovery token".into())}
  let root=HeldDirectory::open(base)?;
  let mut found=None;
  for (index,entry) in fs::read_dir(root.path()).map_err(|e|e.to_string())?.enumerate(){
   if index>=1024{return Err("Too many retained update entries; manual review required".into())}
   let entry=entry.map_err(|e|e.to_string())?;
   if !entry.file_name().to_string_lossy().starts_with("spark-app-update-"){continue}
   let Ok(held)=HeldDirectory::open(&entry.path())else{continue};
   let Ok(record)=HandoffRecord::load(&held.path().join("handoff.json"))else{continue};
   if record.token!=token{continue}
   if found.is_some(){return Err("Ambiguous recovery transaction".into())}
   found=Some(ValidatedHandoff::open(held.path(),&token)?);
  }
  root.check()?;
  let handoff=found.ok_or("No matching signed update stage; preserve recovery files")?;
  let receipt=handoff.receipt()?;
  let reservation=fs::File::open(&marker).map_err(|e|e.to_string())?;
  let transaction=PortableTransaction{handoff,destination,current:current.to_owned(),
   candidate:current.with_file_name("SPARK.next"),backup:current.with_file_name("SPARK.previous"),failed:current.with_file_name("SPARK.failed"),receipt,_reservation:reservation};
  transaction.check()?;
  let (old,new)=transaction.receipt.identities();
  let actual=replace::identity(current)?;
  let stage=transaction.handoff.directory.path();
  let accepted=stage.join("accepted.json");
  let rolled=stage.join("rolled-back.json");
  let accepted_exists=replace::require_absent(&accepted).is_err();
  let rolled_exists=replace::require_absent(&rolled).is_err();
  if accepted_exists&&rolled_exists{return Err("Conflicting recovery receipts".into())}
  if accepted_exists{
   if Receipt::load(&accepted)?!=transaction.receipt||actual!=*new{return Err("Acceptance receipt or running image mismatch".into())}
   replace::require_absent(&transaction.candidate)?;replace::require_absent(&transaction.failed)?;
   if replace::require_absent(&transaction.backup).is_err(){
    if replace::identity(&transaction.backup)?!=*old{return Err("Backup identity mismatch".into())}
    fs::remove_file(&transaction.backup).map_err(|e|e.to_string())?;
   }
  }else if rolled_exists{
   if Receipt::load(&rolled)?!=transaction.receipt||actual!=*old{return Err("Rollback receipt or running image mismatch".into())}
   replace::cleanup_restored(current,&transaction.candidate,&transaction.backup,&transaction.failed,old,new)?;
  }else{
   // Without a terminal receipt, cancel only an intact original with
   // no backup or failed image. Never infer acceptance from mere launch.
   return transaction.cancel_before_publication()
  }
  transaction.check()?;
  fs::remove_file(marker).map_err(|e|e.to_string())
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
 #[cfg(windows)]
 #[test]fn signed_fixture_replaces_real_executable_and_accepts_or_rolls_back(){
  use std::process::{Command,Stdio};
  use std::time::Duration;
  use crate::app_update_health::{supervise_startup,Decision};
  let root=tempfile::tempdir().unwrap();
  let source=root.path().join("fixture.rs");
  let original=root.path().join("original.exe");
  let updated=root.path().join("updated.exe");
  fs::write(&source,r##"
use std::io::{Read,Write};
fn main(){
 if std::env::args().nth(1).as_deref()!=Some("health"){return}
 let mut size=[0u8;4];
 std::io::stdin().read_exact(&mut size).unwrap();
 let mut token=vec![0;u32::from_le_bytes(size) as usize];
 std::io::stdin().read_exact(&mut token).unwrap();
 let token=String::from_utf8(token).unwrap();
 if std::env::args().nth(2).as_deref()==Some("fail"){return}
 let hash=std::fs::read_to_string("fixture-hash.txt").unwrap();
 let version=if cfg!(updated){"1.0.1"}else{"1.0.0"};
 let ack=format!(r#"{{"schema":1,"token":{},"version":"{}","sha256":"{}","pid":{}}}"#,token,version,hash,std::process::id());
 let mut output=std::io::stdout().lock();
 output.write_all(&(ack.len() as u32).to_le_bytes()).unwrap();
 output.write_all(ack.as_bytes()).unwrap();
 output.flush().unwrap();
 std::thread::sleep(std::time::Duration::from_secs(2));
}
"##).unwrap();
  assert!(Command::new("rustc").arg(&source).arg("-o").arg(&original).status().unwrap().success());
  assert!(Command::new("rustc").arg(&source).args(["--cfg","updated"]).arg("-o").arg(&updated).status().unwrap().success());
  for fail in [false,true]{
   let dir=tempfile::tempdir().unwrap();
   let stage=dir.path().join("stage");
   fs::create_dir(&stage).unwrap();
   let current=dir.path().join("SPARK.exe");
   fs::copy(&original,&current).unwrap();fs::copy(&updated,stage.join("payload.part")).unwrap();
   let old=replace::identity(&current).unwrap();let new=replace::identity(&stage.join("payload.part")).unwrap();
   let token="a".repeat(64);
   let signature=crate::app_update::fixture_portable_signature("1.0.1",&new);
   assert!(crate::app_update::verify_portable_signature("1.0.1",&new,&signature).is_err());
   let record=HandoffRecord{schema:1,token:token.clone(),version:"1.0.1".into(),old:old.clone(),new:new.clone(),signature};
   record.save(&stage.join("handoff.json")).unwrap();
   assert!(ValidatedHandoff::open(&stage,&token).is_err());
   let handoff=ValidatedHandoff{directory:HeldDirectory::open(&stage).unwrap(),record,fixture:true};
   let mut original_process=Command::new(&current).spawn().unwrap();
   let transaction=PortableTransaction::prepare(handoff,&current).unwrap();
   assert!(original_process.wait().unwrap().success());
   transaction.publish_after_exit().unwrap();
   assert_eq!(replace::identity(&current).unwrap(),new);
   fs::write(dir.path().join("fixture-hash.txt"),&new.sha256).unwrap();
   let mut command=Command::new(&current);
   command.arg("health");if fail{command.arg("fail");}
   let child=command.current_dir(dir.path()).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap();
   let decision=supervise_startup(child,token.clone(),"1.0.1",&new.sha256,Duration::from_secs(10)).unwrap();
   if fail{
    assert_eq!(decision,Decision::RollbackAfterExit);
    transaction.rollback_after_exit().unwrap();
    assert_eq!(replace::identity(&current).unwrap(),old);
    fs::write(dir.path().join("fixture-hash.txt"),&old.sha256).unwrap();
    let child=Command::new(&current).arg("health").current_dir(dir.path()).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap();
    assert_eq!(supervise_startup(child,token,"1.0.0",&old.sha256,Duration::from_secs(10)).unwrap(),Decision::Accept);
    transaction.finalize_rollback().unwrap();
    assert!(stage.join("rolled-back.json").is_file());
   }else{
    assert_eq!(decision,Decision::Accept);
    transaction.finalize_accepted().unwrap();
    assert!(stage.join("accepted.json").is_file());
   }
   for name in ["SPARK.next","SPARK.previous","SPARK.failed","SPARK.update-reservation"]{assert!(!dir.path().join(name).exists(),"{name}");}
   // Fixture exits after its acknowledgement; do not race tempdir cleanup.
   std::thread::sleep(Duration::from_secs(3));
   drop(transaction);
  }
 }
 #[test]fn unsigned_handoff_never_authorizes_payload(){
  let dir=tempfile::tempdir().unwrap();let path=dir.path().join("payload.part");fs::write(&path,b"new").unwrap();
  let mut r=record();r.new=replace::identity(&path).unwrap();r.save(&dir.path().join("handoff.json")).unwrap();
  assert!(ValidatedHandoff::open(dir.path(),&r.token).is_err());
  assert!(write_handoff(dir.path(),r.token,r.version,r.old,r.new,r.signature).is_err());
 }
}
