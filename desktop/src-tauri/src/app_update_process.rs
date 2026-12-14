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
  fn CreateToolhelp32Snapshot(flags:u32,pid:u32)->*mut c_void;
  fn Process32FirstW(snapshot:*mut c_void,entry:*mut ProcessEntry)->i32;
  fn Process32NextW(snapshot:*mut c_void,entry:*mut ProcessEntry)->i32;
  fn GetFileType(handle:*mut c_void)->u32;
  fn GetCurrentProcess()->*mut c_void;
  fn CreateMutexW(attributes:*mut c_void,initial_owner:i32,name:*const u16)->*mut c_void;
  fn ReleaseMutex(handle:*mut c_void)->i32;
  fn DuplicateHandle(source_process:*mut c_void,source_handle:*mut c_void,target_process:*mut c_void,target_handle:*mut *mut c_void,access:u32,inherit:i32,options:u32)->i32;
  fn QueryFullProcessImageNameW(process:*mut c_void,flags:u32,name:*mut u16,size:*mut u32)->i32;
 }
 #[repr(C)]
 struct ProcessEntry{size:u32,usage:u32,pid:u32,heap:usize,module:u32,threads:u32,parent:u32,priority:i32,flags:u32,exe:[u16;260]}
 pub(crate) fn parent_pid()->Result<u32,String>{
  use std::os::windows::io::FromRawHandle;
  let raw=unsafe{CreateToolhelp32Snapshot(2,0)};
  if raw.is_null()||raw as usize==usize::MAX{return Err("Unable to inspect helper parent".into())}
  let snapshot=unsafe{OwnedHandle::from_raw_handle(raw)};
  let mut entry:ProcessEntry=unsafe{std::mem::zeroed()};
  entry.size=std::mem::size_of::<ProcessEntry>() as u32;
  let mut ok=unsafe{Process32FirstW(snapshot.as_raw_handle(),&mut entry)};
  while ok!=0{
   if entry.pid==std::process::id()&&entry.parent!=0{return Ok(entry.parent)}
   ok=unsafe{Process32NextW(snapshot.as_raw_handle(),&mut entry)};
  }
  Err("Helper parent unavailable".into())
 }
 // Duplicate only the current process, into the exact child just spawned.
 // The returned number is valid only in that child's handle table.
 pub(crate) fn transfer_to_child(child:&std::process::Child)->Result<usize,String>{
  let current=unsafe{GetCurrentProcess()};
  let mut remote=std::ptr::null_mut();
  // SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION; non-inheritable.
  if unsafe{DuplicateHandle(current,current,child.as_raw_handle(),&mut remote,0x00101000,0,0)}==0||remote.is_null(){
   return Err("Unable to transfer original process handle".into())
  }
  Ok(remote as usize)
 }
 // A process-wide application lease, held by the main thread throughout
 // normal application execution. Windows releases ownership on process exit.
 pub(crate) struct InstanceLease{handle:OwnedHandle}
 impl InstanceLease{
  pub(crate) fn acquire()->Result<Self,String>{Self::named("Local\\SPARK.Desktop.Instance.v1")}
  pub(crate) fn update_gate()->Result<Self,String>{Self::named("Local\\SPARK.Desktop.Update.v1")}
  fn named(name:&str)->Result<Self,String>{
   use std::os::windows::io::FromRawHandle;
   let name:Vec<u16>=name.encode_utf16().chain(std::iter::once(0)).collect();
   let raw=unsafe{CreateMutexW(std::ptr::null_mut(),0,name.as_ptr())};
   if raw.is_null(){return Err("Unable to create SPARK instance mutex".into())}
   let handle=unsafe{OwnedHandle::from_raw_handle(raw)};
   match unsafe{WaitForSingleObject(handle.as_raw_handle(),0)}{
    0|128=>Ok(Self{handle}),
    258=>Err("Another SPARK instance is running".into()),
    _=>Err("Unable to acquire SPARK instance mutex".into())
   }
  }
 }
 impl Drop for InstanceLease{fn drop(&mut self){unsafe{ReleaseMutex(self.handle.as_raw_handle());}}}
 // Check the supplied handle before taking ownership. The private helper
 // accepts only real process handles with the requested identity.
 pub(crate) fn adopt_process_handle(raw:usize,pid:u32)->Result<OriginalProcess,String>{
  use std::os::windows::io::FromRawHandle;
  if raw==0||raw>usize::MAX-16||pid==0||pid==std::process::id()||unsafe{GetProcessId(raw as *mut c_void)}!=pid{return Err("Invalid transferred process handle".into())}
  let current=unsafe{GetCurrentProcess()};
  let mut local=std::ptr::null_mut();
  if unsafe{DuplicateHandle(current,raw as *mut c_void,current,&mut local,0x00101000,0,0)}==0||local.is_null(){return Err("Unable to restrict transferred process handle".into())}
  // The remote original remains in this short-lived helper's handle
  // table. Never close an untrusted raw numeric handle.
  OriginalProcess::new(unsafe{OwnedHandle::from_raw_handle(local)},pid)
 }
 pub(crate) fn private_pipes()->bool{
  // FILE_TYPE_PIPE on both inherited standard streams. Reject console,
  // disk redirection and missing handles before reading protocol bytes.
  use std::os::windows::io::AsRawHandle;
  unsafe{GetFileType(std::io::stdin().as_raw_handle())==3&&GetFileType(std::io::stdout().as_raw_handle())==3}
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
  pub(crate) fn image_path(&self)->Result<std::path::PathBuf,String>{
   use std::os::windows::ffi::OsStringExt;
   let mut buf=vec![0u16;32768];let mut len=buf.len() as u32;
   if unsafe{QueryFullProcessImageNameW(self.handle.as_raw_handle(),0,buf.as_mut_ptr(),&mut len)}==0||len==0||len as usize>buf.len(){
    return Err("Unable to identify original process image".into())
   }
   Ok(std::path::PathBuf::from(std::ffi::OsString::from_wide(&buf[..len as usize])))
  }
 }
}
#[cfg(windows)]
pub(crate) use windows::{OriginalProcess,transfer_to_child,InstanceLease,adopt_process_handle,private_pipes,parent_pid};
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
  // The handle identifies the child, not a process found by name.
  assert_eq!(original.pid(),child.id());
  assert!(original.wait(Duration::from_secs(10)).unwrap());
  child.wait().unwrap();
 }
}
