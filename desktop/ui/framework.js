"use strict";
(function(root){
 function ids(source,pkg,tag=null){
  const meta=source.manifest_extra||{};
  if(meta.framework?.package===pkg.id&&typeof meta.framework.id==="string")return [meta.framework.id.toLowerCase()];
  const override=tag&&pkg.releaseOverrides?.find(x=>x.tag===tag)?.fields;
  const declared=override?.compatibleFrameworks??pkg.compatibleFrameworks??meta.defaults?.compatibleFrameworks;
  return Array.isArray(declared)?declared.filter(x=>typeof x?.id==="string").map(x=>x.id.toLowerCase()):[];
 }
 function matches(source,pkg,filter,tag=null,frameworks=[]){
  if(!filter||filter==="both")return true;
  const families=ids(source,pkg,tag);
  if(!families.length||families.includes(filter))return true;
  const seen=new Set(),pending=[filter];
  while(pending.length){const id=pending.pop();if(seen.has(id))continue;seen.add(id);
   if(families.includes(id))return true;
   const declared=frameworks.filter(f=>f?.id?.toLowerCase()===id);
   if(declared.length===1&&Array.isArray(declared[0].inherits))pending.push(...declared[0].inherits.filter(x=>typeof x==="string").map(x=>x.toLowerCase()));
  }
  return false;
 }
 // Shared artwork + distinct single framework editions identify a badge group.
 function badge(source,pkg,kind){
  if(!["icon","tile"].includes(kind)||!pkg?.[kind])return null;
  const family=ids(source,pkg);
  if(family.length!==1||!["hmgapi","nemesis"].includes(family[0]))return null;
  // The native framework's own art is already its identity.
  if(source.manifest_extra?.framework?.package===pkg.id)return null;
  const shared=(source.packages||[]).some(other=>other.id!==pkg.id&&other[kind]===pkg[kind]&&ids(source,other).length===1&&ids(source,other)[0]!==family[0]);
  return shared?family[0]:null;
 }
 const api={ids,matches,badge};
 if(typeof module!=="undefined"&&module.exports)module.exports=api;
 else root.SparkFramework=api;
})(globalThis);
