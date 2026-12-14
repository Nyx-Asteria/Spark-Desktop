"use strict";
const assert=require("node:assert/strict"),fs=require("node:fs"),path=require("node:path"),vm=require("node:vm");
const app=fs.readFileSync(path.join(__dirname,"../ui/app.js"),"utf8");
const from=app.indexOf("function appUpdateCanPrompt("),to=app.indexOf("function queueAppUpdatePrompt(",from);
const ctx=vm.createContext({ready:true,busy:false,sourceBusy:false,collectionBusy:false,selectionBusy:false,usbBusy:false,usbLockTask:null,usbRefreshRunning:false,usbPolling:false,document:{querySelector:()=>null,visibilityState:"visible",hasFocus:()=>true}});
vm.runInContext(app.slice(from,to)+"\nthis.canPrompt=appUpdateCanPrompt;",ctx);
assert.equal(ctx.canPrompt(),true);
for(const key of ["busy","sourceBusy","collectionBusy","selectionBusy","usbBusy","usbLockTask"]){const old=ctx[key];ctx[key]=true;assert.equal(ctx.canPrompt(),false,key);ctx[key]=old;}
ctx.usbPolling=true;ctx.usbRefreshRunning=true;assert.equal(ctx.canPrompt(),true,"passive inventory scan");ctx.usbBusy=true;assert.equal(ctx.canPrompt(),false,"explicit refresh");ctx.usbBusy=false;ctx.usbPolling=false;ctx.usbRefreshRunning=false;
ctx.ready=false;assert.equal(ctx.canPrompt(),false);ctx.ready=true;
ctx.document.querySelector=()=>({});assert.equal(ctx.canPrompt(),false);ctx.document.querySelector=()=>null;
ctx.document.visibilityState="hidden";assert.equal(ctx.canPrompt(),false);ctx.document.visibilityState="visible";
ctx.document.hasFocus=()=>false;assert.equal(ctx.canPrompt(),false);
assert.match(app,/void checkAppUpdate\(\)/);
assert.match(app,/if\(!recovery\?\.needs_review\)\$\("app-update-status"\)\.textContent="Update check unavailable/);
assert.match(app,/if\(!appUpdateCanPrompt\(\)\)\{queueAppUpdatePrompt\(\);return;\}/);
console.log("Application update idle gate and startup checks passed");

const pfrom=app.indexOf("function appUpdateProgress("),pto=app.indexOf("function presentAppUpdate(",pfrom);
vm.runInContext(app.slice(pfrom,pto)+"\nthis.progress=appUpdateProgress;",ctx);
assert.equal(ctx.progress({received:1,total:3}).percent,33);
assert.equal(ctx.progress({received:3,total:3}).percent,100);
for(const event of [null,{}, {received:-1,total:3},{received:4,total:3},{received:0,total:0},{received:1.5,total:3}])assert.equal(ctx.progress(event),null);
assert.match(app,/invoke\("prepare_app_update",\{version:info.available,name:picker.value,progress:channel\}\)/);
assert.match(app,/invoke\("discard_app_update"\)/);
assert.match(app,/if\(working\|\|staged\)\{event.preventDefault\(\)/);
console.log("Update progress bounds and preparation dialog contract passed");

// Run the actual recovery/check functions against fake IPC, not only source regexes.
(async()=>{
 const start=app.indexOf("async function appUpdateRecovery("),end=app.indexOf('$("check-app-update").onclick=',start);
 const status={textContent:""},button={disabled:false},version={textContent:""};
 let recovery={needs_review:true,files:["SPARK.previous"]};
 const calls=[];
 const sandbox=vm.createContext({appUpdateChecking:false,appUpdatePromptOpen:false,appUpdatePending:null,$:id=>({"app-update-status":status,"check-app-update":button,"app-version":version})[id],queueAppUpdatePrompt:()=>{},invoke:async name=>{calls.push(name);if(name==="app_update_recovery_status")return recovery;throw Error("offline");}});
 vm.runInContext(app.slice(start,end)+"\nthis.check=checkAppUpdate;",sandbox);
 const first=sandbox.check(true);assert.equal(button.disabled,true);assert.match(status.textContent,/Checking for updates/);await sandbox.check(true);await first;
 assert.deepEqual(calls,["app_update_recovery_status","check_app_update"]);
 assert.match(status.textContent,/recovery needs review/);
 assert.match(status.textContent,/SPARK.previous/);
 assert.equal(button.disabled,false);
 recovery={needs_review:false,files:[]};
 await sandbox.check(true);
 assert.match(status.textContent,/Update check unavailable/);
 console.log("Recovery warning survives offline release check");
})().catch(e=>{console.error(e);process.exitCode=1;});

 // Exercise the actual update dialog with a minimal DOM and mocked native IPC.
(async()=>{
 const start=app.indexOf("function presentAppUpdate("),end=app.indexOf("async function appUpdateRecovery(",start);
 assert(start>=0&&end>start);
 function fixture(distribution,canInstall,needsReview=false){
  const nodes=[],calls=[],reports=[];
  let saveResult=false,saveError=false;
  function el(tag,text=""){
   const n={tag,textContent:text,children:[],options:[],value:"",hidden:false,disabled:false,isConnected:true,
    classList:{add(){}},setAttribute(){},removeAttribute(){},focus(){},showModal(){},remove(){this.isConnected=false;},
    append(...children){this.children.push(...children);if(tag==="select"){this.options.push(...children);if(!this.value)this.value=children[0]?.value||"";}},
    addEventListener(name,fn){this[name+"Listener"]=fn;},close(reason){this.reason=reason;this.closeListener?.();}};
   nodes.push(n);return n;
  }
  const sandbox=vm.createContext({el,appUpdatePending:{current:"1.0.0-rc.1",available:"1.0.0-rc.2",distribution,canInstall,recovery:{needs_review:needsReview},artifacts:[{name:"SPARK-linux-amd64.deb"},{name:"SPARK-windows-x64.exe"}]},appUpdatePromptOpen:false,appUpdateCanPrompt:()=>true,queueAppUpdatePrompt(){},window:{__TAURI__:{core:{Channel:class{}}}},document:{body:{append(){}}},busy:false,sourceBusy:false,collectionBusy:false,selectionBusy:false,usbBusy:false,usbLockTask:null,usbRefreshRunning:true,usbPolling:true,report:x=>reports.push(x),invoke:async(name,args)=>{calls.push({name,args});if(name==="prepare_app_update")return {phase:"ready",version:"1.0.0-rc.2"};if(name==="export_debian_update"){if(saveError)throw Error("destination unavailable");return saveResult;}return null;}});
  vm.runInContext(app.slice(start,end)+"\nthis.present=presentAppUpdate;",sandbox);
  sandbox.present();
  return {nodes,calls,reports,button:label=>nodes.find(n=>n.tag==="button"&&n.textContent===label),setSave:v=>{saveResult=v;},setError:v=>{saveError=v;}};
 }
 const deb=fixture("debian",false);
 assert.equal(deb.button("Download").hidden,false);
 assert.equal(deb.button("Save package").hidden,true);
 await deb.button("Download").onclick();
 assert.equal(deb.calls[0].args.name,"SPARK-linux-amd64.deb");
 assert.equal(deb.button("Save package").hidden,false);
 await deb.button("Save package").onclick();
 assert.equal(deb.calls.at(-1).name,"export_debian_update");
 assert.equal(deb.button("Save package").hidden,false);
 deb.setError(true);await deb.button("Save package").onclick();
 assert.equal(deb.button("Save package").hidden,false);
 deb.setError(false);deb.setSave(true);await deb.button("Save package").onclick();
 assert.equal(deb.calls.at(-1).name,"discard_app_update");
 assert.equal(deb.reports.length,1);
 assert(!deb.calls.some(c=>c.name==="install_app_update"));
 assert.equal(deb.nodes.find(n=>n.tag==="dialog").reason,"saved");
 const win=fixture("portable",true);
 await win.button("Download").onclick();
 assert.equal(win.calls[0].args.name,"SPARK-windows-x64.exe");
 assert.equal(win.button("Update and restart").hidden,false);
 await win.button("Update and restart").onclick();
 assert.equal(win.calls.at(-1).name,"install_app_update");
 for(const mode of [fixture("unknown",false),fixture("debian",false,true)]){
  assert.equal(mode.button("Download").hidden,true);
  assert.equal(mode.calls.length,0);
 }
 console.log("Platform update dialog, Debian save cancellation/retry and Windows activation passed");
})().catch(e=>{console.error(e);process.exitCode=1;});

const helper=fs.readFileSync(path.join(__dirname,"../src-tauri/src/app_update_helper.rs"),"utf8");
const handoff=fs.readFileSync(path.join(__dirname,"../src-tauri/src/app_update_handoff.rs"),"utf8");
assert.match(helper,/Command::new\(&helper\)\.creation_flags\(0x08000000\)/);
assert.equal([...handoff.matchAll(/Command::new\(&self\.current\)\.creation_flags\(0x08000000\)/g)].length,2);
