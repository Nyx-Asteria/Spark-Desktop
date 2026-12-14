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
 const api={ids,matches};
 if(typeof module!=="undefined"&&module.exports)module.exports=api;
 else root.SparkFramework=api;
})(globalThis);
