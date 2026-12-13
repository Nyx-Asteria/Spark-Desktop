//! Private helper handshake transport. No production entry point yet.
#![allow(dead_code)]
use std::io::{Read,Write};
const MAX:usize=4096;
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
pub(crate) fn negotiate(child:&mut std::process::Child,token:String)->Result<(),String>{
 use std::{sync::mpsc,time::Duration};
 let request=Request{schema:1,token,parent_pid:std::process::id(),handle:crate::app_update_process::transfer_to_child(child)?};
 request.validate()?;
 let mut input=child.stdin.take().ok_or("Missing private helper input")?;
 let output=child.stdout.take().ok_or("Missing private helper output")?;
 // Both directions run off the calling thread. A stalled pipe cannot
 // indefinitely block the parent. Caller must terminate/reap the helper
 // on error, and must not exit or release staging until success.
 let (tx,rx)=mpsc::sync_channel(1);
 std::thread::spawn(move||{
  let result=(||{write_frame(&mut input,&request)?;drop(input);let ready:Ready=read_frame(output)?;Ok::<_,String>((request,ready))})();
  let _=tx.send(result);
 });
 let (request,ready)=rx.recv_timeout(Duration::from_secs(30)).map_err(|_|"Helper readiness timed out")??;
 if !ready.matches(&request,child.id())||child.try_wait().map_err(|e|e.to_string())?.is_some(){return Err("Helper readiness rejected".into())}
 Ok(())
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
  let mut bad=req;bad.handle=0;assert!(bad.validate().is_err());
 }
}
