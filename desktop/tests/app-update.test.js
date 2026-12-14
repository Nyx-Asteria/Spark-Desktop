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
assert.match(app,/if\(manual\)\$\("app-update-status"\)\.textContent="Update check unavailable/);
assert.match(app,/if\(!appUpdateCanPrompt\(\)\)\{queueAppUpdatePrompt\(\);return;\}/);
console.log("Application update idle gate and startup checks passed");
