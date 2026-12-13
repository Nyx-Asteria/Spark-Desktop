"use strict";
const assert=require("node:assert/strict"),fs=require("node:fs"),path=require("node:path"),vm=require("node:vm");
const app=fs.readFileSync(path.join(__dirname,"../ui/app.js"),"utf8");
const from=app.indexOf("function appUpdateCanPrompt("),to=app.indexOf("function queueAppUpdatePrompt(",from);
const ctx=vm.createContext({ready:true,busy:false,sourceBusy:false,collectionBusy:false,selectionBusy:false,usbBusy:false,usbLockTask:null,usbRefreshRunning:false,usbPolling:false,document:{querySelector:()=>null,visibilityState:"visible",hasFocus:()=>true}});
vm.runInContext(app.slice(from,to)+"\nthis.canPrompt=appUpdateCanPrompt;",ctx);
assert.equal(ctx.canPrompt(),true);
for(const key of ["busy","sourceBusy","collectionBusy","selectionBusy","usbBusy","usbLockTask","usbRefreshRunning","usbPolling"]){const old=ctx[key];ctx[key]=true;assert.equal(ctx.canPrompt(),false,key);ctx[key]=old;}
ctx.ready=false;assert.equal(ctx.canPrompt(),false);ctx.ready=true;
ctx.document.querySelector=()=>({});assert.equal(ctx.canPrompt(),false);ctx.document.querySelector=()=>null;
ctx.document.visibilityState="hidden";assert.equal(ctx.canPrompt(),false);ctx.document.visibilityState="visible";
ctx.document.hasFocus=()=>false;assert.equal(ctx.canPrompt(),false);
assert.match(app,/void checkAppUpdate\(\)/);
assert.match(app,/if\(manual&&!recovery\?\.needs_review\)\$\("app-update-status"\)\.textContent="Update check unavailable/);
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
 await sandbox.check(true);
 assert.deepEqual(calls,["app_update_recovery_status","check_app_update"]);
 assert.match(status.textContent,/recovery needs review/);
 assert.match(status.textContent,/SPARK.previous/);
 assert.equal(button.disabled,false);
 recovery={needs_review:false,files:[]};
 await sandbox.check(true);
 assert.match(status.textContent,/Update check unavailable/);
 console.log("Recovery warning survives offline release check");
})().catch(e=>{console.error(e);process.exitCode=1;});
