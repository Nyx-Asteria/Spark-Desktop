//! Process supervision foundation for a future portable updater helper.
//! No executable launch, IPC or command-line entry point in this module.
#![allow(dead_code)]
use std::{process::{Child,ExitStatus},time::{Duration,Instant}};
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub(crate) enum Observation{Running,Exited,Unavailable}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub(crate) enum Decision{Wait,Accept,RollbackAfterExit,ReviewRequired}
// The helper must observe the exact child handle it launched, not a PID
// found by name. An acknowledgement alone does not establish liveness.
pub(crate) fn decide(observation:Observation,acknowledged:bool,elapsed:Duration,deadline:Duration)->Decision{
 match observation{
  Observation::Unavailable=>Decision::ReviewRequired,
  Observation::Exited=>Decision::RollbackAfterExit,
  Observation::Running if acknowledged&&elapsed<deadline=>Decision::Accept,
  Observation::Running if elapsed>=deadline=>Decision::ReviewRequired,
  Observation::Running=>Decision::Wait,
 }
}
pub(crate) struct Supervision{child:Child,start:Instant,deadline:Duration}
impl Supervision{
 pub(crate) fn new(child:Child,deadline:Duration)->Result<Self,String>{
  if deadline.is_zero()||deadline>Duration::from_secs(300){return Err("Invalid startup deadline".into())}
  Ok(Self{child,start:Instant::now(),deadline})
 }
 pub(crate) fn observe(&mut self,acknowledged:bool)->Decision{
  let state=match self.child.try_wait(){Ok(Some(_))=>Observation::Exited,Ok(None)=>Observation::Running,Err(_)=>Observation::Unavailable};
  decide(state,acknowledged,self.start.elapsed(),self.deadline)
 }
 pub(crate) fn exited(&mut self)->Result<Option<ExitStatus>,String>{self.child.try_wait().map_err(|e|e.to_string())}
}
// Supervise the exact child through the same framed pipe exchange for
// successful update and rollback. The caller decides what to do next.
#[cfg(any(windows,test))]
pub(crate) fn supervise_startup(mut child:Child,token:String,version:&str,sha256:&str,deadline:Duration)->Result<Decision,String>{
 use std::sync::mpsc;
 let pid=child.id();
 let mut input=child.stdin.take().ok_or("Missing startup input")?;
 let output=child.stdout.take().ok_or("Missing startup output")?;
 let expected=token.clone();
 let (tx,rx)=mpsc::sync_channel(1);
 std::thread::spawn(move||{
  let result=(||{crate::app_update_helper::write_frame(&mut input,&token)?;drop(input);crate::app_update_helper::read_frame::<Acknowledgement>(output)})();
  let _=tx.send(result);
 });
 let mut supervisor=Supervision::new(child,deadline)?;
 let mut acknowledged=false;
 loop{
  if let Ok(Ok(ack))=rx.try_recv(){acknowledged=ack.matches(&expected,version,sha256,pid);}
  match supervisor.observe(acknowledged){
   Decision::Wait=>std::thread::sleep(Duration::from_millis(20)),
   decision=>return Ok(decision),
  }
 }
}
// An acknowledgement is scoped to one launch, version and exact executable
// identity. Future launch code must supply an unpredictable per-launch token
// through a private channel, and write the ack only after native and UI init.
#[derive(Debug,serde::Serialize,serde::Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct Acknowledgement{schema:u32,token:String,version:String,sha256:String,pid:u32}
impl Acknowledgement{
 pub(crate) fn current(token:String)->Result<Self,String>{
  let path=std::env::current_exe().map_err(|e|e.to_string())?;
  let identity=crate::app_update_replace::identity(&path)?;
  Ok(Self{schema:1,token,version:env!("CARGO_PKG_VERSION").into(),sha256:identity.sha256,pid:std::process::id()})
 }
 pub(crate) fn matches(&self,token:&str,version:&str,sha256:&str,pid:u32)->bool{
  self.schema==1&&token.len()==64&&token.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b))&&self.token==token&&self.version==version&&self.sha256==sha256&&self.pid==pid&&pid!=0
 }
}
// Only the health-mode launch reads a token. Normal application launches
// never read stdin, and the frontend cannot supply a token or identity.
#[derive(Default)]
pub(crate) struct StartupHealth(std::sync::Mutex<Option<String>>);
impl StartupHealth{
 #[cfg(windows)]
 pub(crate) fn matches_reservation(&self)->bool{
  use std::io::Read;
  let Ok(pending)=self.0.lock()else{return false};
  let Some(token)=pending.as_ref()else{return false};
  let Ok(exe)=std::env::current_exe()else{return false};
  let Some(parent)=exe.parent()else{return false};
  let marker=parent.join("SPARK.update-reservation");
  let Ok(meta)=std::fs::symlink_metadata(&marker)else{return false};
  use std::os::windows::fs::MetadataExt;
  if !meta.is_file()||meta.file_attributes()&0x400!=0||meta.len()!=64{return false}
  let Ok(file)=std::fs::File::open(marker)else{return false};
  let mut bytes=Vec::new();
  file.take(65).read_to_end(&mut bytes).is_ok()&&bytes==token.as_bytes()
 }
 pub(crate) fn from_launch()->Self{
  #[cfg(windows)]
  {
   let args:Vec<_>=std::env::args_os().skip(1).collect();
   if args.len()==1&&args[0]=="--spark-update-health"&&crate::app_update_process::private_pipes(){
    let token=crate::app_update_helper::read_startup_token();
    if let Ok(token)=token{
     if token.len()==64&&token.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b)){
      return Self(std::sync::Mutex::new(Some(token)))
     }
    }
   }
  }
  Self::default()
 }
}
#[tauri::command]
pub(crate) fn acknowledge_app_startup(state:tauri::State<'_,StartupHealth>)->Result<(),String>{
 let mut pending=state.0.lock().map_err(|_|"Startup health state unavailable")?;
 if let Some(token)=pending.as_ref(){
  let ack=Acknowledgement::current(token.clone())?;
  crate::app_update_helper::write_frame(std::io::stdout().lock(),&ack)?;
  *pending=None;
 }
 Ok(())
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn no_rollback_while_new_process_is_running(){
  let deadline=Duration::from_secs(30);
  assert_eq!(decide(Observation::Running,false,Duration::ZERO,deadline),Decision::Wait);
  assert_eq!(decide(Observation::Running,true,Duration::from_secs(1),deadline),Decision::Accept);
  assert_eq!(decide(Observation::Running,false,deadline,deadline),Decision::ReviewRequired);
  assert_eq!(decide(Observation::Running,true,deadline,deadline),Decision::ReviewRequired);
  assert_eq!(decide(Observation::Exited,true,Duration::ZERO,deadline),Decision::RollbackAfterExit);
  assert_eq!(decide(Observation::Unavailable,false,deadline,deadline),Decision::ReviewRequired);
 }
 // Real child test fixture: libtest captures output by default, so use
 // --nocapture and a direct stdout pipe fixture outside the harness.
 // A separate child process with no acknowledgement must be observed
 // exited; an unrelated acknowledgement cannot substitute for liveness.
 #[test]fn real_child_exit_requests_rollback(){
  use std::process::{Command,Stdio};
  #[cfg(windows)]
  let mut command={let mut c=Command::new("cmd.exe");c.args(["/d","/c","exit 0"]);c};
  #[cfg(not(windows))]
  let mut command={let mut c=Command::new("sh");c.args(["-c","exit 0"]);c};
  let child=command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap();
  assert_eq!(supervise_startup(child,"a".repeat(64),"1.0.1",&"b".repeat(64),Duration::from_secs(10)).unwrap(),Decision::RollbackAfterExit);
 }
 // Compile a standalone fixture so libtest's own stdout cannot contaminate
 // the binary protocol. This exercises the production supervisor and real
 // child pipes without touching an installed or running SPARK executable.
 #[test]fn real_child_acknowledgement_and_mismatch(){
  use std::process::{Command,Stdio};
  let dir=tempfile::tempdir().unwrap();
  let source=dir.path().join("health_fixture.rs");
  let exe=dir.path().join(if cfg!(windows){"health_fixture.exe"}else{"health_fixture"});
  std::fs::write(&source,r##"
use std::io::{Read,Write};
fn main(){
 let mut size=[0u8;4];
 std::io::stdin().read_exact(&mut size).unwrap();
 let mut token=vec![0;u32::from_le_bytes(size) as usize];
 std::io::stdin().read_exact(&mut token).unwrap();
 let token=String::from_utf8(token).unwrap();
 let pid=std::process::id();
 let hash=if std::env::args().nth(1).as_deref()==Some("wrong"){"c".repeat(64)}else{"b".repeat(64)};
 let ack=format!(r#"{{"schema":1,"token":{},"version":"1.0.1","sha256":"{}","pid":{}}}"#,token,hash,pid);
 let mut output=std::io::stdout().lock();
 output.write_all(&(ack.len() as u32).to_le_bytes()).unwrap();
 output.write_all(ack.as_bytes()).unwrap();
 output.flush().unwrap();
 std::thread::sleep(std::time::Duration::from_secs(2));
}
"##).unwrap();
  let status=Command::new("rustc").arg(&source).arg("-o").arg(&exe).status().unwrap();
  assert!(status.success());
  for (mode,expected) in [("correct",Decision::Accept),("wrong",Decision::RollbackAfterExit)]{
   let child=Command::new(&exe).arg(mode).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap();
   assert_eq!(supervise_startup(child,"a".repeat(64),"1.0.1",&"b".repeat(64),Duration::from_secs(10)).unwrap(),expected);
  }
 }
 #[test]fn acknowledgement_is_bound_to_one_launch(){
  let token="a".repeat(64);let hash="b".repeat(64);
  let ack=Acknowledgement{schema:1,token:token.clone(),version:"1.0.1".into(),sha256:hash.clone(),pid:42};
  assert!(ack.matches(&token,"1.0.1",&hash,42));
  assert!(!ack.matches(&"c".repeat(64),"1.0.1",&hash,42));
  assert!(!ack.matches(&token,"1.0.2",&hash,42));
  assert!(!ack.matches(&token,"1.0.1",&"d".repeat(64),42));
  assert!(!ack.matches(&token,"1.0.1",&hash,43));
 }
}
