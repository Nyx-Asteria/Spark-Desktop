"use strict";
(function(root){
 function ids(source,pkg){
  const meta=source.manifest_extra||{};
  if(meta.framework?.package===pkg.id&&typeof meta.framework.id==="string")return [meta.framework.id.toLowerCase()];
  const declared=pkg.compatibleFrameworks??meta.defaults?.compatibleFrameworks;
  return Array.isArray(declared)?declared.filter(x=>typeof x?.id==="string").map(x=>x.id.toLowerCase()):[];
 }
 function matches(source,pkg,filter){
  if(!filter||filter==="both")return true;
  const families=ids(source,pkg);
  return !families.length||families.includes(filter);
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
