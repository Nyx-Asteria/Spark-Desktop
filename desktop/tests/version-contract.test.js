"use strict";
const assert=require("node:assert/strict"),fs=require("node:fs"),path=require("node:path"),vm=require("node:vm");
const read=p=>fs.readFileSync(path.join(__dirname,p),"utf8");
const cargo=read("../src-tauri/Cargo.toml").match(/^version = "([^"]+)"$/m)[1];
const config=JSON.parse(read("../src-tauri/tauri.conf.json"));
assert.equal(config.version,cargo);
const lock=read("../src-tauri/Cargo.lock");
const lockVersion=text=>text.match(/name = "spark-desktop"\r?\nversion = "([^"]+)"/)?.[1];
assert.equal(lockVersion(lock),cargo);
assert.equal(lockVersion(lock.replace(/\r?\n/g,"\n")),cargo);
assert.equal(lockVersion(lock.replace(/\r?\n/g,"\r\n")),cargo);
const app=read("../ui/app.js"),html=read("../ui/index.html"),rust=read("../src-tauri/src/main.rs");
assert.match(html,/id="window-version"/);
assert.match(rust,/fn local_app_version\(\).*env!\("CARGO_PKG_VERSION"\)/);
const start=app.indexOf("async function loadLocalAppVersion("),end=app.indexOf("void loadLocalAppVersion();",start);
assert(start>=0&&end>start);
(async()=>{
 for(const [version,label] of [["1.0.0-rc.1","Release candidate · 1.0.0-rc.1"],["0.1.0","Development preview · 0.1.0"],["1.0.0","1.0.0"],[null,"SPARK Desktop"]]){
  const nodes={"app-version":{textContent:"—"},"window-version":{textContent:"SPARK Desktop"}};
  const ctx=vm.createContext({$:id=>nodes[id],invoke:async command=>{assert.equal(command,"local_app_version");if(version===null)throw Error("unavailable");return version;}});
  vm.runInContext(app.slice(start,end)+"\nthis.load=loadLocalAppVersion;",ctx);
  await ctx.load();
  assert.equal(nodes["window-version"].textContent,label);
  assert.equal(nodes["app-version"].textContent,version??"—");
 }
 console.log("Version metadata consistency and offline chrome regression passed");
})().catch(e=>{console.error(e);process.exitCode=1;});
