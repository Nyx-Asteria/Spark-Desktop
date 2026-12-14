"use strict";
const assert=require("node:assert/strict"),fs=require("node:fs"),path=require("node:path"),vm=require("node:vm");
const app=fs.readFileSync(path.join(__dirname,"../ui/app.js"),"utf8");
const start=app.indexOf("function readRefreshQueue("),end=app.indexOf('$("refresh-all").onclick=',start);
assert(start>=0&&end>start);
const keys=["a/one","b/two","c/three"];
const storage=new Map();
function fixture(){
 const calls=[],choices=[],failures=new Set(),status={textContent:""};
 const sources=keys.map(key=>({key,name:key,enabled:true}));
 const ctx=vm.createContext({refreshQueueStorageKey:"spark.repository-refresh.v1",localStorage:{getItem:k=>storage.get(k),setItem:(k,v)=>storage.set(k,v),removeItem:k=>storage.delete(k)},sources,sourceBusy:false,selectionBusy:false,sourceReady:true,refreshingSource:null,sourceProgress(){},drawSources(){},clearSourceProgress(){},$:()=>status,syncLibrary:async()=>{},rateLimited:()=>false,refreshRepository:async(key,options)=>{calls.push({key,options});if(failures.has(key))throw Error("offline");},importInterruption:async(...args)=>{assert.equal(args[5],"Refresh");const choice=choices.shift();assert(choice,"unexpected interruption");if(choice==="retry")failures.delete(args[0].key);return choice;}});
 vm.runInContext(app.slice(start,end)+"\nlet refreshQueue=readRefreshQueue();this.run=refreshBatch;this.queue=()=>refreshQueue;",ctx);
 return {ctx,calls,choices,failures,status,sources};
}
(async()=>{
 const a=fixture();a.failures.add(keys[1]);a.choices.push("finish");
 await a.ctx.run(a.sources);
 assert.deepEqual(a.calls.map(x=>x.key),keys.slice(0,2));assert.equal(a.ctx.queue().index,1);assert.match(a.status.textContent,/Refresh paused/);
 const b=fixture();await b.ctx.run([]);assert.deepEqual(b.calls.map(x=>x.key),keys.slice(1));assert.equal(b.ctx.queue(),null);assert.equal(storage.size,0);
 const c=fixture();c.failures.add(keys[0]);c.choices.push("retry");c.failures.add(keys[1]);c.choices.push("skip");await c.ctx.run(c.sources);assert.deepEqual(c.calls.map(x=>x.key),[keys[0],...keys]);assert.match(c.status.textContent,/2 refreshed · 1 skipped/);
 const d=fixture();d.failures.add(keys[0]);d.choices.push("finish");await d.ctx.run(d.sources);
 const e=fixture();await e.ctx.run(e.sources,{metadataOnly:true,refreshManifest:false});assert.equal(e.ctx.queue().index,0);assert(e.calls.every(x=>x.options.metadataOnly));e.calls.length=0;e.sources[0].enabled=false;e.sources.splice(1,1);await e.ctx.run([]);assert.deepEqual(e.calls.map(x=>x.key),[keys[2]]);assert.equal(storage.size,0);
 console.log("Refresh retry, skip, persisted resume, removed/disabled sources and metadata-only isolation passed");
})().catch(e=>{console.error(e);process.exitCode=1;});
