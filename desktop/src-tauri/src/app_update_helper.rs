//! Private helper handshake transport. No production entry point yet.
#![allow(dead_code)]
use std::io::{Read,Write};
const MAX:usize=4096;
#[cfg(windows)]
pub(crate) fn fresh_token()->Result<String,String>{
 #[link(name="bcrypt")]
 extern "system"{fn BCryptGenRandom(algorithm:*mut std::ffi::c_void,buffer:*mut u8,length:u32,flags:u32)->i32;}
 let mut bytes=[0u8;32];
 if unsafe{BCryptGenRandom(std::ptr::null_mut(),bytes.as_mut_ptr(),32,2)}!=0{return Err("Unable to generate updater token".into())}
 Ok(bytes.iter().map(|b|format!("{b:02x}")).collect::<Vec<_>>().join(""))
}
// A bounded read avoids hanging the main application on direct invocation
// of a private health-mode flag without a supplying parent pipe.
#[cfg(windows)]
pub(crate) fn read_startup_token()->Result<String,String>{
 let (tx,rx)=std::sync::mpsc::sync_channel(1);
 std::thread::spawn(move||{let _=tx.send(read_frame::<String>(std::io::stdin().lock()));});
 rx.recv_timeout(std::time::Duration::from_secs(5)).map_err(|_|"Startup token unavailable".to_string())?
}
#[derive(serde::Serialize,serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Request{pub schema:u32,pub token:String,pub parent_pid:u32,pub handle:usize}
impl Request{
 pub(crate) fn validate(&self)->Result<(),String>{
  if self.schema!=1||self.parent_pid==0||self.handle==0||self.handle==usize::MAX||self.token.len()!=64||!self.token.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b)){return Err("Invalid helper request".into())}
  Ok(())
 }
}
#[derive(serde::Serialize,serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Ready{pub schema:u32,pub token:String,pub helper_pid:u32}
impl Ready{
 pub(crate) fn matches(&self,request:&Request,pid:u32)->bool{self.schema==1&&self.token==request.token&&self.helper_pid==pid&&pid!=0}
}
#[derive(serde::Serialize,serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Commit{schema:u32,token:String,parent_pid:u32,helper_pid:u32,authorize:bool}
impl Commit{
 fn matches(&self,request:&Request,helper_pid:u32)->bool{
  self.schema==1&&self.authorize&&self.token==request.token&&self.parent_pid==request.parent_pid&&self.helper_pid==helper_pid&&helper_pid!=0
 }
}
pub(crate) fn write_frame<T:serde::Serialize>(mut out:impl Write,value:&T)->Result<(),String>{
 let bytes=serde_json::to_vec(value).map_err(|e|e.to_string())?;
 if bytes.is_empty()||bytes.len()>MAX{return Err("Invalid helper frame size".into())}
 out.write_all(&(bytes.len() as u32).to_le_bytes()).and_then(|_|out.write_all(&bytes)).and_then(|_|out.flush()).map_err(|e|e.to_string())
}
pub(crate) fn read_frame<T:serde::de::DeserializeOwned>(mut input:impl Read)->Result<T,String>{
 let mut header=[0;4];input.read_exact(&mut header).map_err(|e|e.to_string())?;
 let len=u32::from_le_bytes(header) as usize;
 if len==0||len>MAX{return Err("Invalid helper frame size".into())}
 let mut bytes=vec![0;len];input.read_exact(&mut bytes).map_err(|e|e.to_string())?;
 serde_json::from_slice(&bytes).map_err(|e|e.to_string())
}
#[cfg(windows)]
pub(crate) struct PreparedHelper{
 child:std::process::Child,
 input:std::process::ChildStdin,
 output:std::process::ChildStdout,
 request:Request,
}
#[cfg(windows)]
impl PreparedHelper{
 // Only an explicitly confirmed parent action may send this final frame.
 // Dropping without commit closes the pipe, withholding publication.
 pub(crate) fn authorize(mut self)->Result<std::process::Child,String>{
  if self.child.try_wait().map_err(|e|e.to_string())?.is_some(){return Err("Helper exited before authorization".into())}
  let commit=Commit{schema:1,token:self.request.token.clone(),parent_pid:self.request.parent_pid,helper_pid:self.child.id(),authorize:true};
  use std::{sync::mpsc,time::Duration};
  let (tx,rx)=mpsc::sync_channel(1);
  let mut input=self.input;let mut output=self.output;
  std::thread::spawn(move||{
   let result=(||{write_frame(&mut input,&commit)?;drop(input);read_frame::<Ready>(&mut output)})();
   let _=tx.send(result);
  });
  let result=rx.recv_timeout(Duration::from_secs(30)).map_err(|_|"Helper commit acknowledgement timed out".to_string()).and_then(|r|r).and_then(|ack|{
   if !ack.matches(&self.request,self.child.id())||self.child.try_wait().map_err(|e|e.to_string())?.is_some(){return Err("Helper commit acknowledgement rejected".into())}Ok(())
  });
  if let Err(error)=result{let _=self.child.kill();let _=self.child.wait();return Err(error)}
  Ok(self.child)
 }
}
#[cfg(windows)]
fn negotiate(child:&mut std::process::Child,token:String)->Result<(std::process::ChildStdin,std::process::ChildStdout,Request),String>{
 use std::{sync::mpsc,time::Duration};
 let request=Request{schema:1,token,parent_pid:std::process::id(),handle:crate::app_update_process::transfer_to_child(child)?};
 request.validate()?;
 let mut input=child.stdin.take().ok_or("Missing private helper input")?;
 let mut output=child.stdout.take().ok_or("Missing private helper output")?;
 // Both directions run off the calling thread. A stalled pipe cannot
 // indefinitely block the parent. Caller must terminate/reap the helper
 // on error, and must not exit or release staging until success.
 let (tx,rx)=mpsc::sync_channel(1);
 std::thread::spawn(move||{
  let result=(||{write_frame(&mut input,&request)?;let ready:Ready=read_frame(&mut output)?;Ok::<_,String>((request,ready,input,output))})();
  let _=tx.send(result);
 });
 let (request,ready,input,output)=rx.recv_timeout(Duration::from_secs(30)).map_err(|_|"Helper readiness timed out")??;
 if !ready.matches(&request,child.id())||child.try_wait().map_err(|e|e.to_string())?.is_some(){return Err("Helper readiness rejected".into())}
 Ok((input,output,request))
}
// Prepare the helper by copying the currently running image to the owned
// stage, never launching the downloaded image as the replacement helper.
#[cfg(windows)]
pub(crate) fn launch(stage:&std::path::Path,token:String)->Result<PreparedHelper,String>{
 use std::process::{Command,Stdio};
 use std::os::windows::process::CommandExt;
 use crate::app_update_replace as replace;
 let held=crate::destination::HeldDirectory::open(stage)?;
 let original=std::env::current_exe().map_err(|e|e.to_string())?;
 let identity=replace::identity(&original)?;
 let helper=held.path().join("spark-update-helper.exe");
 replace::copy_candidate(&original,&helper,&identity)?;
 held.check()?;
 if replace::identity(&helper)?!=identity{return Err("Helper image changed".into())}
 let mut child=Command::new(&helper).creation_flags(0x08000000).arg("--spark-update-helper")
  .current_dir(held.path()).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null())
  .spawn().map_err(|e|e.to_string())?;
 match negotiate(&mut child,token){
  Ok((input,output,request))=>Ok(PreparedHelper{child,input,output,request}),
  Err(error)=>{
   // Do not kill the original application. Only reap our exact child.
   let cleanup=child.kill().and_then(|_|child.wait());
   Err(match cleanup{Ok(_)=>error,Err(e)=>format!("{error}; helper cleanup unconfirmed: {e}")})
  }
 }
}
// Local data root is the same fixed Tauri identifier used by staging.
// Compare canonical directory paths, not string prefixes.
#[cfg(windows)]
fn validate_stage_scope(stage:&std::path::Path)->Result<(),String>{
 let local=std::env::var_os("LOCALAPPDATA").ok_or("Local application data unavailable")?;
 let base=std::path::PathBuf::from(local).join("io.github.nyxasteria.spark").join("ApplicationUpdates");
 let parent=crate::destination::HeldDirectory::open(&base)?;
 let child=crate::destination::HeldDirectory::open(stage)?;
 let canonical=std::fs::canonicalize(child.path()).map_err(|e|e.to_string())?;
 let expected=std::fs::canonicalize(parent.path()).map_err(|e|e.to_string())?;
 if canonical.parent()!=Some(expected.as_path())||!canonical.file_name().and_then(|n|n.to_str()).is_some_and(|n|n.starts_with("spark-app-update-"))||!parent.same_volume(&child){return Err("Helper stage is outside SPARK application data".into())}
 parent.check()?;child.check()
}
// Receiver uses the copied helper's own directory, never a request path.
// A successful return has prepared a transaction but has not replaced
// anything. The production entrypoint is deliberately not enabled yet.
#[cfg(windows)]
pub(crate) fn receive(mut input:impl Read,mut output:impl Write)->Result<(crate::app_update_process::OriginalProcess,crate::app_update_handoff::PortableTransaction),String>{
 let request:Request=read_frame(&mut input)?;
 request.validate()?;
 if crate::app_update_process::parent_pid()?!=request.parent_pid{return Err("Helper request is not from its OS parent".into())}
 let executable=std::env::current_exe().map_err(|e|e.to_string())?;
 if executable.file_name().and_then(|n|n.to_str())!=Some("spark-update-helper.exe"){return Err("Unexpected helper image name".into())}
 let stage=executable.parent().ok_or("Missing helper stage")?;
 validate_stage_scope(stage)?;
 let handoff=crate::app_update_handoff::ValidatedHandoff::open(stage,&request.token)?;
 // This numeric value is valid only in this process's handle table.
 // The private parent pipe is the intended source of the duplicated handle.
 let original=crate::app_update_process::adopt_process_handle(request.handle,request.parent_pid)?;
 if crate::app_update_replace::identity(&executable)?!=crate::app_update_replace::identity(&original.image_path()?)?{return Err("Helper image differs from original".into())}
 let transaction=crate::app_update_handoff::PortableTransaction::prepare_for_process(handoff,&original)?;
 let helper_pid=std::process::id();
 let authorization=(||{
  write_frame(&mut output,&Ready{schema:1,token:request.token.clone(),helper_pid})?;
  let commit:Commit=read_frame(&mut input)?;
  if !commit.matches(&request,helper_pid){return Err("Publication not authorized".into())}
  write_frame(&mut output,&Ready{schema:1,token:request.token,helper_pid})?;
  Ok::<(),String>(())
 })();
 if let Err(error)=authorization{
  return Err(match transaction.cancel_before_publication(){Ok(())=>error,Err(cleanup)=>format!("{error}; cleanup requires review: {cleanup}")})
 }
 Ok((original,transaction))
}
// Internal helper lifecycle. Deliberately not dispatched from main until
// the parent stage lifetime and native/UI readiness integration are ready.
#[cfg(windows)]
pub(crate) fn run_authorized()->Result<(),String>{
 if crate::app_update::distribution()!=crate::app_update::Distribution::Portable||!crate::app_update_process::private_pipes(){return Err("Private portable helper launch required".into())}
 // Hold the gate through publication, restart, and rollback.
 let _gate=crate::app_update_process::InstanceLease::update_gate()?;
 let (tx,rx)=std::sync::mpsc::sync_channel::<()>(1);
 std::thread::spawn(move||{
  if matches!(rx.recv_timeout(std::time::Duration::from_secs(75)),Err(std::sync::mpsc::RecvTimeoutError::Timeout)){std::process::exit(1);}
 });
 let received=receive(std::io::stdin().lock(),std::io::stdout().lock());
 let _=tx.send(());
 let (original,transaction)=received?;
 if let Err(error)=transaction.wait_and_publish(&original,std::time::Duration::from_secs(60)){
  let _=transaction.record_outcome("publication",false);
  return Err(error)
 }
 let result=transaction.restart_and_supervise();
 let _=transaction.record_outcome("restart",result.is_ok());
 result
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn framed_handshake_rejects_invalid_and_truncated_data(){
  let req=Request{schema:1,token:"a".repeat(64),parent_pid:42,handle:100};
  req.validate().unwrap();let mut bytes=Vec::new();write_frame(&mut bytes,&req).unwrap();
  let decoded:Request=read_frame(bytes.as_slice()).unwrap();assert_eq!(decoded.token,req.token);
  assert!(read_frame::<Request>(&bytes[..bytes.len()-1]).is_err());
  assert!(read_frame::<Request>(4097u32.to_le_bytes().as_slice()).is_err());
  let ready=Ready{schema:1,token:req.token.clone(),helper_pid:43};
  assert!(ready.matches(&req,43));assert!(!ready.matches(&req,44));
  let mut commit=Commit{schema:1,token:req.token.clone(),parent_pid:42,helper_pid:43,authorize:true};
  assert!(commit.matches(&req,43));assert!(!commit.matches(&req,44));
  commit.authorize=false;assert!(!commit.matches(&req,43));
  commit.authorize=true;commit.parent_pid=99;assert!(!commit.matches(&req,43));
  assert!(read_frame::<Commit>(&[][..]).is_err());
  let mut bad=req;bad.handle=0;assert!(bad.validate().is_err());
 }
}
