"use strict";
const assert=require("node:assert/strict"),U=require("../ui/usb-library.js");
const c={id:"dev.lemoyne.comfort",version:"2.0.0",sha256:"abc"};
const s={key:"owner/comfort",packages:[{id:"comfort",internalId:c.id,tile:"tile.png"}]};
assert.equal(U.matchPackage(c,[s]).p.tile,"tile.png");
assert.equal(U.matchPackage(c,[s,{...s,key:"other/comfort"}]),null);
assert.equal(U.matchPackage(c,[s,{...s,key:"other/comfort"}],{repository:s.key}).s.key,s.key);
assert.equal(U.matchPackage({...c,id:"unknown"},[s]),null);
assert.equal(U.internal("HMGAPI/SPARK-TXN-123/file"),true);
console.log("USB Library identity and log classification checks passed");




const compare=require("../ui/versions.js").compare;
assert.equal(U.updateCandidate({version:"2.0.0",sha256:"a"},{tag_name:"v2.1.0"},compare).state,"available");
assert.equal(U.updateCandidate({version:"2.0.0",sha256:"a"},{tag_name:"v1.9.0"},compare).state,"current");
assert.equal(U.updateCandidate({version:"2.0.0",sha256:"a"},{tag_name:"main"},compare).state,"review");
assert.equal(U.updateCandidate({version:"2.0.0",sha256:"a"},{tag_name:"v3.0.0",sha256:"a"},compare).state,"current");
assert.equal(U.updateCandidate({version:"2.0.0",sha256:"a"},{tag_name:"v2.0.0",sha256:"b"},compare).state,"review");
const updates=U.updateGroups([{repository:"a/b",packageId:"x",update:{state:"available",tag:"v2"}},{repository:"a/b",packageId:"x",update:{state:"available",tag:"v2"}}]);assert.equal(updates.length,1);assert.equal(updates[0].rows.length,2);

const deletionRows=[{filename:"one.zip",package:{sha256:"a"},association:{lock_state:"unlocked"}},{filename:"two.zip",package:{sha256:"b"},association:{lock_state:"locked"}},{filename:"three.zip",package:{sha256:"c"},association:{lock_state:"unknown"}}];const deletionSelection=new Set(deletionRows.map(U.deleteKey));assert.deepEqual(U.reconcileDeletion(deletionRows,deletionSelection).map(r=>r.filename),["one.zip"]);assert.equal(U.reconcileDeletion([{...deletionRows[0],package:{sha256:"changed"}}],deletionSelection).length,0);






// Package snapshot is insensitive to logs/metadata, but never incomplete trees.
const tree={entries:[{path:"HMGAPI",directory:true},{path:"HMGAPI/updates",directory:true},{path:"HMGAPI/updates/a.zip",directory:false,bytes:10,modified:123}]};
assert.equal(U.packageSnapshot(tree),U.packageSnapshot({entries:[...tree.entries,{path:"SPARK-Inventory.json",bytes:99,modified:555},{path:"NCPU_logs/session.log",bytes:100,modified:456}]}));
assert.notEqual(U.packageSnapshot(tree),U.packageSnapshot({entries:tree.entries.map(e=>e.directory?e:{...e,modified:124})}));
assert.equal(U.packageSnapshot({...tree,limited:true}),null);
assert.equal(U.packageSnapshot({...tree,unreadable:["HMGAPI/updates"]}),null);
const inv={entries:[{filename:"a.zip",package:c,association:{lock_state:"locked"}}]};
const meta={status:"present",manifest:{builds:[{filename:"A.zip",...c,locked:false}]}};
assert.equal(U.refreshMetadata(inv,{},meta).entries[0].association.lock_state,"unlocked");
assert.equal(U.refreshMetadata(inv,{}, {status:"invalid"}).entries[0].association.lock_state,"unknown");
assert.equal(U.refreshMetadata(inv,{}, {status:"present",manifest:{builds:[{filename:"A.zip",...c,sha256:"changed",locked:false}]}}).entries[0].association.lock_state,"unknown");
console.log("Package snapshot and metadata-only reconciliation checks passed");

assert(U.internal(".SPARK/Transactions/SPARK-TXN-example/anything.log"));
assert(U.internal(".spark/Inventory.json"));
assert(!U.internal("SPARK-notes/session.log"));

{
 const entries=[{path:"a",directory:true},{path:"a/x",directory:true},{path:"a/x/file.log"},{path:"b",directory:true},{path:"b/file.txt"},{path:".SPARK",directory:true},{path:".SPARK/Inventory.json"},{path:"orphan/file"},{path:"../unsafe"}];
 const expanded=new Set(["a","a/x","b",".SPARK","gone"]);
 assert.deepEqual(U.visibleTreeRows(entries,expanded).map(r=>[r.entry.path,r.depth]),[["a",0],["a/x",1],["a/x/file.log",2],["b",0],["b/file.txt",1]]);
 assert(U.visibleTreeRows(entries,expanded,true).some(r=>r.entry.path===".SPARK/Inventory.json"));
 expanded.delete("a");assert(!U.visibleTreeRows(entries,expanded).some(r=>r.entry.path==="a/x/file.log"));assert(expanded.has("a/x"));
 U.reconcileTreeExpansion(expanded,{entries,limited:true});assert(expanded.has("gone"));
 U.reconcileTreeExpansion(expanded,{entries});assert(!expanded.has("gone"));assert(expanded.has("a/x"));
 assert.equal(U.visibleTreeRows(Array.from({length:9000},(_,i)=>({path:"f"+i})),new Set()).length,8192);
 console.log("Nested USB tree expansion, internal filtering, bounds and pruning passed");
}


{
 const content="[Status] synthetic line\r\n".repeat(390000)+"x".repeat(200000)+"😀"+"\n[Error] final";
 const ranges=U.logPageRanges(content);assert(ranges.length>1);assert.equal(ranges[0][0],0);assert.equal(ranges.at(-1)[1],content.length);
 for(let i=0;i<ranges.length;i++){const [a,b]=ranges[i];assert(b>a&&b-a<=524288);assert(content.slice(a,b).split("\n").length<=2001);if(i)assert.equal(a,ranges[i-1][1]);}
 assert.equal(ranges.map(([a,b])=>content.slice(a,b)).join(""),content);
 const unicode="x".repeat(524287)+"😀";assert.deepEqual(U.logPageRanges(unicode),[[0,524287],[524287,524289]]);assert.deepEqual(U.logPageRanges(""),[[0,0]]);
 console.log("Bounded multi-megabyte log pages preserve complete text and Unicode boundaries");
}

assert.deepEqual(U.logPageRanges("short\n".repeat(2000)),[[0,12000]]);
assert.deepEqual(U.logPageRanges("short\n".repeat(2001)),[[0,12000],[12000,12006]]);
assert.deepEqual(U.logPageRanges("x".repeat(524289)),[[0,524288],[524288,524289]]);

const source={key:"example/navigation",packages:[{id:"nav",name:"Navigation",logs:[
 {id:"session",name:"Navigation sessions",files:[{id:"short",directory:"Nav_logs",pattern:"Nav_*_Short.log",type:"short",sessionPattern:"Nav_{session}_Short.log"},{id:"long",directory:"Nav_logs",pattern:"Nav_*_Long.log",type:"detailed",sessionPattern:"Nav_{session}_Long.log"}]},
 {id:"waze",name:"Waze diagnostics",severityMappings:{warning:["WARN:"]},files:[{id:"waze",directory:"Nav_logs",pattern:"Nav_*_Waze.log",type:"diagnostic",name:"Maneuver data",sessionPattern:"Nav_{session}_Waze.log"}]}
]}]};
const entries=["Nav_logs/Nav_1_Short.log","Nav_logs/Nav_1_Long.log","Nav_logs/Nav_1_Waze.log","Nav_logs/unmapped.log","Other/Nav_1_Waze.log","HMGAPI/CarReports/report.json",".SPARK/receipt.log","photos/a.png"].map(path=>({path}));
const index=U.logIndex(entries,[source]);
assert.equal(index.categories.length,4);
const session=index.categories.find(c=>c.name==="Navigation sessions"),waze=index.categories.find(c=>c.name==="Waze diagnostics");
assert.equal(session.files.length,2);assert.equal(waze.files.length,1);
const duplicate=U.newestLogGroups([{path:"Nav_logs/Nav_1_Short.log",session:"1",kind:"short",label:"Short"},{path:"Nav_logs/Nav_1_Short.txt",session:"1",kind:"short",label:"Short"}],session.key);
assert.equal(duplicate[0].files.length,2);assert.equal(new Set(duplicate[0].files.map(f=>f.label)).size,2);
assert.equal(U.newestLogGroups(session.files,session.key)[0].files.length,2);
assert.equal(U.newestLogGroups(waze.files,waze.key)[0].name,"Session 1");
assert.equal(U.severity("WARN: example",waze.files[0].severityMappings),"warning");
assert.equal(U.severity("[Status] ready"),"status");
assert.equal(U.matchLogArtwork(waze.key,[source])[0].p.id,"nav");
assert.equal(U.logCategory("Nav_logs/Nav_1_Waze.log"),"Unknown");
assert.equal(U.logCategory("Nav_logs/Nav_1_Waze.log",[source]),waze.key);
assert.equal(U.logCategory("Nav_logs/Nav_1_Waze.log",[source,{...source,key:"other/navigation"}]),"Unknown");
assert.equal(U.logCategory("HMGAPI/CarReports/report.json"),"Car Report");
assert.equal(U.logCategory(".SPARK/receipt.log",[source]),null);
assert.equal(U.logCategory("photos/a.png",[source]),null);
assert.deepEqual(U.diagnosticPaths([waze.files[0],waze.files[0],{path:".SPARK/receipt.log"}]),[waze.files[0].path]);
console.log("Manifest-driven category, session, artwork and severity tests passed");

{
 const collectionSource={key:"example/core",packages:[{id:"core",logs:[{id:"diagnostics",name:"Diagnostics",files:[
  {id:"main",directory:"Exports/Export-{session}",pattern:"core.log*",type:"diagnostic"},
  {id:"config",directory:"Exports/Export-{session}/config",pattern:"settings.json",type:"diagnostic"}
 ],exportGroups:[{id:"core",name:"Core logs",files:["main"]},{id:"complete",name:"Complete collection",files:["main","config"]}]}]}]};
 const paths=["Exports/Export-20261214-101000/core.log","Exports/Export-20261214-101000/core.log.1","Exports/Export-20261214-101000/config/settings.json","Exports/Export-20261213-101000/core.log","Exports/Export-20261214-101000/random.log"];
 const result=U.logIndex(paths.map(path=>({path})),[collectionSource]),category=result.categories.find(c=>c.name==="Diagnostics");
 const groups=U.newestLogGroups(category.files,category.key);
 assert.equal(groups.length,2);assert.equal(groups[0].collection,true);assert.equal(groups[0].files.length,3);
 const bundles=U.declaredExports(groups[0],category.definition);
 assert.deepEqual(bundles.map(g=>g.files.length),[2,3]);assert.equal(U.logGroupSummary(groups),"2 collections");
 assert(!bundles[1].files.some(f=>f.path.includes("random.log")||f.path.includes("20261213")));
}

{
 const src={key:"example/framework",packages:[{id:"core",logs:[{id:"core",name:"Core",files:[{id:"tmp",directory:"Exports",pattern:"core.log.tmp",type:"diagnostic"}]},{id:"services",name:"Services",files:[{id:"service",directory:"Exports/{package}",pattern:"*.log",type:"diagnostic"}]}]}]};
 const index=U.logIndex(["Exports/core.log.tmp","Exports/projection.wifi/service.log","Exports/other/deep/service.log"].map(path=>({path})),[src]);
 assert.equal(index.categories.find(c=>c.name==="Core").files.length,1);
 const service=index.categories.find(c=>c.name==="Services");assert.equal(service.files.length,1);assert.equal(service.files[0].session,"projection.wifi");
 assert.equal(U.newestLogGroups(service.files,service.key)[0].name,"Collection projection.wifi");
}
