//! Windows process-handle synchronization for the portable updater.
//! No helper entrypoint or execution IPC. The handle must be obtained
//! through the future authenticated parent/helper handoff.
#![allow(dead_code)]
#[cfg(windows)]
mod windows {
 use std::{ffi::c_void,os::windows::io::{OwnedHandle,AsRawHandle},time::Duration};
 #[link(name="kernel32")]
 extern "system"{
  fn WaitForSingleObject(handle:*mut c_void,milliseconds:u32)->u32;
  fn GetProcessId(handle:*mut c_void)->u32;
 }
 pub(crate) struct OriginalProcess{handle:OwnedHandle,pid:u32}
 impl OriginalProcess{
  // Take ownership of an already duplicated process handle. Do not
  // reopen a process by PID, which could identify a reused process ID.
  pub(crate) fn new(handle:OwnedHandle,expected_pid:u32)->Result<Self,String>{
   let pid=unsafe{GetProcessId(handle.as_raw_handle())};
   if pid==0||pid!=expected_pid||pid==std::process::id(){return Err("Invalid original process handle".into())}
   Ok(Self{handle,pid})
  }
  pub(crate) fn wait(&self,timeout:Duration)->Result<bool,String>{
   let ms=super::bounded_timeout(timeout)?;
   match unsafe{WaitForSingleObject(self.handle.as_raw_handle(),ms)}{
    0=>Ok(true),
    258=>Ok(false),
    _=>Err(std::io::Error::last_os_error().to_string()),
   }
  }
  pub(crate) fn pid(&self)->u32{self.pid}
 }
}
#[cfg(windows)]
pub(crate) use windows::OriginalProcess;
fn bounded_timeout(timeout:std::time::Duration)->Result<u32,String>{
 if timeout.is_zero()||timeout>std::time::Duration::from_secs(300){return Err("Invalid process exit timeout".into())}
 Ok(timeout.as_millis().max(1) as u32)
}
#[cfg(test)]
mod tests{
 use super::*;
 use std::time::Duration;
 #[test]fn process_wait_is_bounded(){
  assert!(bounded_timeout(Duration::ZERO).is_err());
  assert_eq!(bounded_timeout(Duration::from_nanos(1)).unwrap(),1);
  assert_eq!(bounded_timeout(Duration::from_secs(30)).unwrap(),30000);
  assert_eq!(bounded_timeout(Duration::from_secs(300)).unwrap(),300000);
  assert!(bounded_timeout(Duration::from_secs(301)).is_err());
 }
 #[cfg(windows)]
 #[test]fn waits_for_exact_child_handle(){
  use std::os::windows::io::{AsHandle,OwnedHandle};
  let mut child=std::process::Command::new("cmd.exe").args(["/d","/c","exit 0"]).spawn().unwrap();
  let handle:OwnedHandle=child.as_handle().try_clone_to_owned().unwrap();
  let original=OriginalProcess::new(handle,child.id()).unwrap();
  assert!(original.wait(Duration::from_secs(10)).unwrap());
  child.wait().unwrap();
 }
}
