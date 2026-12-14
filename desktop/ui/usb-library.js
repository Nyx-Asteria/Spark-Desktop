"use strict";
(function(root){
 function matchPackage(candidate,sources,provenance){
  if(!candidate?.id)return null;
  const matches=sources.flatMap(s=>(s.packages||[]).filter(p=>(p.internalId||p.id)===candidate.id).map(p=>({s,p})));
  const exact=matches.filter(({s,p})=>Object.values(s.inspections||{}).some(cache=>(cache.result?.assets||[]).some(a=>(a.candidates||[]).some(c=>c.id===candidate.id&&c.sha256===candidate.sha256&&c.version===candidate.version))));
  if(exact.length===1)return exact[0];
  if(exact.length>1)return null;
  // Recorded origin is a presentation hint only, not proof of authenticity.
  const origin=String(provenance?.repository||"").replace(/^https:\/\/github\.com\//i,"").replace(/\/$/,"").toLowerCase();
  const scoped=matches.filter(({s})=>s.key===origin);
  if(scoped.length===1)return scoped[0];
  return matches.length===1?matches[0]:null;
 }
 // Only Car Report and Unknown are built-in categories.
 function internal(path){return path.split("/").some(x=>/^\.SPARK$/i.test(x)||/^SPARK-(?:Inventory\.json|TXN-|EDIT-)/i.test(x));}
 function safeLogPath(path){
  return typeof path==="string"&&path.length<=4096&&!internal(path)&&path.split("/").every(x=>x&&x!=="."&&x!==".."&&!/[:\\\x00-\x1f]/.test(x));
 }
 function supportedLog(name){return /\.(log|txt|json)$/i.test(name)||/\.log\.(?:\d{1,6}|tmp)$/i.test(name)||/_(short|long)$/i.test(name);}
 function glob(pattern,name){
  if(typeof pattern!=="string"||pattern.length>256||name.length>1024)return false;
  let row=new Uint8Array(name.length+1);row[0]=1;
  for(const c of pattern.toLowerCase()){const next=new Uint8Array(name.length+1);if(c==="*")next[0]=row[0];for(let i=1;i<=name.length;i++)next[i]=c==="*"?(row[i]||next[i-1]):row[i-1]&&(c==="?"||c===name[i-1].toLowerCase());row=next;}
  return !!row[name.length];
 }
 function sessionId(template,name){
  if(typeof template!=="string"||template.split("{session}").length!==2)return null;
  const [prefix,suffix]=template.split("{session}"),n=name.toLowerCase();
  if(!n.startsWith(prefix.toLowerCase())||!n.endsWith(suffix.toLowerCase())||name.length<=prefix.length+suffix.length)return null;
  const value=name.slice(prefix.length,name.length-suffix.length);
  return /^[A-Za-z0-9_-]{1,128}$/.test(value)?value:null;
 }
 // A directory can capture a collection ID in one segment. No recursive matching.
 function directoryMatch(template,parent){
  const expected=template.split("/"),actual=parent.split("/");
  if(expected.length!==actual.length)return null;
  let session=null,sessionRoot=null;
  for(let i=0;i<expected.length;i++){
   if(expected[i].includes("{session}")){
    const value=sessionId(expected[i],actual[i]);if(!value||session!==null)return null;
    session=value;sessionRoot=actual.slice(0,i+1).join("/");
   }else if(expected[i]==="{package}"){if(session!==null||!/^[A-Za-z0-9_-][A-Za-z0-9._-]{0,127}$/.test(actual[i])||actual[i].endsWith("."))return null;session=actual[i];sessionRoot=actual.slice(0,i+1).join("/");}else if(expected[i].toLowerCase()!==actual[i].toLowerCase())return null;
  }
  return {session,sessionRoot};
 }
 function logDefinitions(sources){
  const result=[];
  for(const s of sources||[]){if(!s.key)continue;for(const p of s.packages||[]){for(const c of Array.isArray(p.logs)?p.logs:[]){
   if(!c?.id||!c.name||!Array.isArray(c.files))continue;
   result.push({key:JSON.stringify([s.key,p.id,c.id]),s,p,c});
  }}}
  return result;
 }
 function logIndex(entries,sources=[]){
  const definitions=logDefinitions(sources),categories=new Map(),files=new Map(),byDirectory=new Map(),dynamicDirectories=new Map();
  for(const def of definitions)for(const rule of def.c.files){
   if(typeof rule.directory!=="string"||typeof rule.pattern!=="string")continue;
   const key=rule.directory.toLowerCase(),target=(key.includes("{session}")||key.includes("{package}"))?dynamicDirectories:byDirectory;
   if(!target.has(key))target.set(key,[]);target.get(key).push({def,rule});
  }
  const directoryCache=new Map();
  function candidates(parent){
   const key=parent.toLowerCase();if(directoryCache.has(key))return directoryCache.get(key);
   const found=(byDirectory.get(key)||[]).map(match=>({...match,directorySession:null,sessionRoot:null}));
   for(const [template,rules] of dynamicDirectories){
    const matched=directoryMatch(template,parent);if(matched)for(const rule of rules)found.push({...rule,directorySession:matched.session,sessionRoot:matched.sessionRoot});
   }
   directoryCache.set(key,found);return found;
  }
  for(const entry of entries||[]){
   const path=entry.path;if(entry.directory||!safeLogPath(path)||files.has(path))continue;
   const parts=path.split("/"),name=parts.pop(),parent=parts.join("/"),folders=parts.map(x=>x.toLowerCase());
   if(!supportedLog(name))continue;
   const report=/^car[_ -]?report(?:[_ -].*)?\.(txt|json|log)$/i.test(name);
   const isReport=folders.some(x=>/^car[_ -]?reports?$/.test(x))||report&&folders.includes("reports");
   const matches=candidates(parent).filter(({rule})=>glob(rule.pattern,name));
   let category=null,match=null;
   if(isReport)category="Car Report";
   else if(matches.length===1){match=matches[0];category=match.def.key;}
   else if(matches.length>1||/\.log(?:\.\d{1,6})?$/i.test(name)||/_(short|long)(?:\.(txt|log))?$/i.test(name)||folders.some(x=>/^(logs|.+_logs)$/.test(x))&&/\.(log|txt)$/i.test(name)||/^(log|crash|session)(?:[_ -]|\.)/i.test(name))category="Unknown";
   if(!category)continue;
   const def=match?.def,rule=match?.rule;
   if(!categories.has(category))categories.set(category,{key:category,name:def?.c.name||category,definition:def,files:[]});
   const file={...entry,category,ruleId:rule?.id,kind:rule?.type==="detailed"?"long":rule?.type==="short"?"short":"log",label:rule?.name||(rule?.type==="detailed"?"Long":rule?.type==="short"?"Short":name),session:sessionId(rule?.sessionPattern,name)||match?.directorySession||null,sessionRoot:match?.sessionRoot,collection:!!match?.directorySession,severityMappings:def?.c.severityMappings};
   files.set(path,file);categories.get(category).files.push(file);
  }
  const ordered=[...categories.values()].sort((a,b)=>Number(!a.definition)-Number(!b.definition)||a.name.localeCompare(b.name)||a.key.localeCompare(b.key));
  return {categories:ordered,files,signature:JSON.stringify(definitions.map(({key,c})=>[key,c]))};
 }
 function logCategory(path,sources=[]){return logIndex([{path}],sources).files.get(path)?.category||null;}
 function visibleCategories(entries,sources=[]){return logIndex(entries,sources).categories.map(c=>c.key);}
 function newestLogGroups(entries,category){
  const groups=new Map();
  for(const e of entries){
   const name=e.path.split("/").at(-1),parent=e.path.slice(0,Math.max(0,e.path.lastIndexOf("/")));
   const key=e.session?JSON.stringify([e.sessionRoot||parent,e.session]):e.path;
   if(!groups.has(key))groups.set(key,{name:e.session?(e.collection?"Collection ":"Session ")+e.session:name,session:!!e.session&&!e.collection,collection:!!e.collection,files:[]});
   groups.get(key).files.push({...e,label:e.label||name,kind:e.kind||"log"});
  }
  return [...groups.values()].map(g=>{
   const counts=new Map();for(const f of g.files)counts.set(f.label,(counts.get(f.label)||0)+1);
   return {...g,files:g.files.sort((a,b)=>Number(b.kind==="short")-Number(a.kind==="short")||a.path.localeCompare(b.path)).map(f=>({...f,label:counts.get(f.label)>1?f.path.split("/").at(-1):f.label}))};
  }).sort((a,b)=>Math.max(...b.files.map(f=>f.modified||0))-Math.max(...a.files.map(f=>f.modified||0))||b.name.localeCompare(a.name,undefined,{numeric:true}));
 }
 function groupLogs(entries){return newestLogGroups(entries);}
 // Export only files in the current detected group, never arbitrary manifest paths.
 function declaredExports(group,definition){
  return (definition?.c.exportGroups||[]).map(g=>({id:g.id,name:g.name,files:group.files.filter(f=>g.files.includes(f.ruleId))})).filter(g=>g.files.length);
 }
 function diagnosticPaths(entries){return [...new Set(entries.filter(e=>!e.directory&&safeLogPath(e.path)&&supportedLog(e.path.split("/").at(-1))).map(e=>e.path))].sort();}
 function severity(line,mappings){
  const value=String(line).trimStart(),m=value.match(/^\[(status|warning|error)\]/i);if(m)return m[1].toLowerCase();
  const found=[];for(const level of ["status","warning","error"])for(const prefix of mappings?.[level]||[])if(typeof prefix==="string"&&prefix&&value.startsWith(prefix))found.push({level,length:prefix.length});
  found.sort((a,b)=>b.length-a.length);return found.length&&(!found[1]||found[0].length!==found[1].length||found[0].level===found[1].level)?found[0].level:null;
 }
 const labels={"Car Report":"Car Report",Unknown:"Unknown"};
 function matchLogArtwork(category,sources){return logDefinitions(sources).filter(d=>d.key===category).map(({s,p})=>({s,p}));}
 function logGroupSummary(groups){
  const sessions=groups.filter(g=>g.session).length,collections=groups.filter(g=>g.collection).length,files=groups.length-sessions-collections;
  return [collections?collections+" collection"+(collections===1?"":"s"):"",sessions?sessions+" session"+(sessions===1?"":"s"):"",files?files+" standalone file"+(files===1?"":"s"):""].filter(Boolean).join(" · ")||"0 files";
 }
 function updateCandidate(installed,preferred,compare){
  if(!installed||!preferred?.tag_name)return {state:"unavailable"};
  const version=preferred.inspectedVersion||preferred.tag_name;
  if(preferred.sha256===installed.sha256)return {state:"current"};
  const order=compare(version,installed.version);
  if(order===null)return {state:"review",tag:preferred.tag_name};
  if(order<=0)return {state:order===0&&preferred.sha256&&preferred.sha256!==installed.sha256?"review":"current"};
  return {state:"available",tag:preferred.tag_name,version,verified:!!preferred.sha256};
 }
 function updateGroups(rows){
  const groups=new Map();
  for(const r of rows){if(r.update?.state!=="available"||!r.repository||!r.packageId)continue;
   const key=JSON.stringify([r.repository,r.packageId]);
   if(!groups.has(key))groups.set(key,{repository:r.repository,packageId:r.packageId,tag:r.update.tag,rows:[]});
   groups.get(key).rows.push(r);
  }
  return [...groups.values()].filter(g=>g.rows.every(r=>r.update.tag===g.tag));
 }
 // A bounded tree comparison is a cache hint, not proof of archive identity.
 // Ignore unrelated logs and internal receipts; compare only the package directory.
 function packageSnapshot(tree){
  if(!tree||tree.limited||tree.unreadable?.length||!Array.isArray(tree.entries))return null;
  const rows=[];
  for(const e of tree.entries){
   const p=e.path.toLowerCase();
   if(p==="hmgapi"||p==="hmgapi/updates"){rows.push([e.path,e.directory]);continue;}
   if(!p.startsWith("hmgapi/updates/"))continue;
   if(!e.directory&&(!Number.isFinite(e.modified)||!Number.isFinite(e.bytes)))return null;
   rows.push([e.path,e.directory,e.bytes,e.modified]);
  }
  return JSON.stringify(rows.sort((a,b)=>a[0].localeCompare(b[0])));
 }
 function refreshMetadata(inventory,volume,metadata){
  const builds=new Map((metadata.manifest?.builds||[]).map(b=>[b.filename.toLowerCase(),b]));
  const entries=inventory.entries.map(row=>{
   const c=row.package,b=builds.get(row.filename.toLowerCase());
   const exact=metadata.status==="present"&&c&&b&&b.id===c.id&&b.version===c.version&&b.sha256===c.sha256;
   return {...row,association:exact?{lock_state:b.locked?"locked":"unlocked",provenance:b.provenance||null,warning:null}:{lock_state:"unknown",provenance:null,warning:c&&metadata.status==="present"?(b?"Inventory identity or hash mismatch; preserve file":"No matching inventory record"):null}};
  });
  return {...inventory,volume,metadata,entries};
 }
 function deleteKey(row){return JSON.stringify([row.filename,row.package?.sha256]);}
 function deletable(row){return !!row.package&&row.association?.lock_state==="unlocked";}
 function reconcileDeletion(rows,selected){return rows.filter(r=>deletable(r)&&selected.has(deleteKey(r)));}
 function visibleTreeRows(entries,expanded,showInternal=false){
  const byParent=new Map(),seen=new Set();
  for(const e of entries.slice(0,8192)){
   if(typeof e.path!=="string"||seen.has(e.path)||(!showInternal&&internal(e.path)))continue;
   const parts=e.path.split("/");if(parts.length>25||parts.some(p=>!p||p==="."||p===".."||p.includes("\\")))continue;
   seen.add(e.path);const parent=parts.slice(0,-1).join("/");if(!byParent.has(parent))byParent.set(parent,[]);byParent.get(parent).push(e);
  }
  for(const children of byParent.values())children.sort((a,b)=>Number(b.directory)-Number(a.directory)||a.path.localeCompare(b.path));
  const rows=[];function walk(parent,depth){for(const e of byParent.get(parent)||[]){rows.push({entry:e,depth});if(e.directory&&expanded.has(e.path))walk(e.path,depth+1);}}walk("",0);return rows;
 }
 function reconcileTreeExpansion(expanded,tree){if(!tree||tree.limited||tree.unreadable?.length)return;const dirs=new Set(tree.entries.filter(e=>e.directory).map(e=>e.path));for(const p of expanded)if(!dirs.has(p))expanded.delete(p);}
 // Bound each displayed page by characters and lines, including pathological single-line logs.
 function logPageRanges(content){
  const ranges=[];let start=0;
  while(start<content.length){let end=start,lines=0;const limit=Math.min(content.length,start+524288);
   while(end<limit&&lines<2000){const newline=content.indexOf("\n",end);if(newline<0||newline>=limit){end=limit;break;}end=newline+1;lines++;}
   if(end<content.length&&end>start&&/[\uD800-\uDBFF]/.test(content[end-1])&&/[\uDC00-\uDFFF]/.test(content[end]))end--;
   ranges.push([start,end]);start=end;
  }return ranges.length?ranges:[[0,0]];
 }
 const api={declaredExports,logIndex,logDefinitions,logPageRanges,visibleTreeRows,reconcileTreeExpansion,matchPackage,matchLogArtwork,logGroupSummary,logCategory,internal,groupLogs,newestLogGroups,labels,visibleCategories,diagnosticPaths,severity,updateCandidate,updateGroups,deleteKey,deletable,reconcileDeletion,packageSnapshot,refreshMetadata};
 if(typeof module!=="undefined")module.exports=api;else root.SparkUsbLibrary=api;
})(typeof globalThis!=="undefined"?globalThis:this);
