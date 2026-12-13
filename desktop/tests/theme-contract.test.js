"use strict";
const assert=require("node:assert/strict"),fs=require("node:fs"),path=require("node:path");
const read=p=>fs.readFileSync(path.join(__dirname,p),"utf8");
const css=read("../ui/theme.css"),html=read("../ui/index.html"),rust=read("../src-tauri/src/main.rs"),app=read("../ui/app.js");
const themes=["kia","hyundai_light","hyundai_dark","genesis"];
const base={},overrides={};
for(const match of css.matchAll(/:root(?:\[data-theme=([a-z_]+)\])?\s*\{([^}]+)\}/g)){
 const vars=match[1]?(overrides[match[1]]??={}):base;
 for(const prop of match[2].matchAll(/(--[\w-]+|color-scheme)\s*:\s*([^;]+)/g))vars[prop[1]]=prop[2].trim();
}
const lum=hex=>{
 assert.match(hex,/^#(?:[0-9a-f]{3}|[0-9a-f]{6})$/i);
 if(hex.length===4)hex="#"+[...hex.slice(1)].map(c=>c+c).join("");
 const channels=hex.slice(1).match(/../g).map(c=>parseInt(c,16)/255).map(v=>v<=0.04045?v/12.92:((v+0.055)/1.055)**2.4);
 return channels[0]*0.2126+channels[1]*0.7152+channels[2]*0.0722;
};
const contrast=(a,b)=>{const x=lum(a),y=lum(b);return (Math.max(x,y)+0.05)/(Math.min(x,y)+0.05);};
const picker=html.match(/<select id="theme">([\s\S]*?)<\/select>/)[1];
assert.deepEqual([...picker.matchAll(/value="([^"]+)"/g)].map(x=>x[1]),themes);
assert.match(rust,/\["kia","hyundai_light","hyundai_dark","genesis"\]/);
assert.match(app,/document\.documentElement\.dataset\.theme=state\.theme/);
for(const theme of themes){
 const p={...base,...overrides[theme]};
 assert.equal(p["color-scheme"],theme==="hyundai_light"?"light":"dark");
 for(const key of ["bg","end","panel","text","muted","line","accent","selected","accent-ink","trash-ink","trash-fill","locked-ink","checkbox-border"])assert.match(p["--"+key],/^#(?:[0-9a-f]{3}|[0-9a-f]{6})$/i,theme+" "+key);
 for(const bg of ["bg","end","panel","selected"])assert(contrast(p["--text"],p["--"+bg])>=4.5,theme+" text on "+bg);
 assert(contrast(p["--accent"],p["--accent-ink"])>=4.5,theme+" primary action");
}
console.log("Four theme palettes, native settings contract and primary text contrast passed");
