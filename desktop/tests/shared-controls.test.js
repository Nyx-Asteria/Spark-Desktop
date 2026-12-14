// Shared control contract; actual WebView rendering remains physical acceptance.
const assert=require("node:assert/strict");
const fs=require("node:fs"),path=require("node:path");
const css=fs.readFileSync(path.join(__dirname,"../ui/theme.css"),"utf8");
assert.match(css,/--checkbox-size:22px/);
assert.match(css,/input\[type=checkbox\]\{[^}]*width:var\(--checkbox-size\)[^}]*height:var\(--checkbox-size\)/s);
assert.match(css,/input\[type=checkbox\]:checked,input\[type=checkbox\]:indeterminate\{background:var\(--accent\)/);
assert.match(css,/input\[type=checkbox\]:focus-visible\{outline:2px solid var\(--accent\)/);
assert.match(css,/input\[type=checkbox\]:disabled\{opacity:\.45;cursor:not-allowed/);
assert.match(css,/@media\(forced-colors:active\)\{input\[type=checkbox\]\{appearance:auto/);
assert.match(css,/\.manifest-dialog input:not\(\[type=checkbox\]\)/);
assert.match(css,/\.trash-action::before\{[^}]*clip-path 400ms cubic-bezier\(\.22,1,\.36,1\)/);
assert.match(css,/\.trash-lid\{[^}]*transform 320ms cubic-bezier\(\.22,1,\.36,1\)/);
console.log("Shared checkbox and approved trash animation contract passed");

assert.match(css,/--locked-ink:#ffcf57/);
assert.match(css,/\.lock-action\[data-lock-state="locked"\] \.lock-body\{fill:currentColor\}/);
assert.match(css,/\.lock-action\[data-pending="true"\] \.lock-body\{fill:none\}/);
assert.match(css,/\.lock-action:not\(\[data-lock-state="unknown"\]\) \.lock-unknown\{display:none\}/);
const app=fs.readFileSync(path.join(__dirname,"../ui/app.js"),"utf8");
assert.match(app,/lock\.dataset\.pending=String\(pending\)/);
assert.match(app,/lock\.setAttribute\("aria-busy",String\(pending\)\)/);
assert.match(app,/lock\.title=label\+\(pending\?" · Saving…":""\)/);

assert.match(css,/\.edit-action::before\{[^}]*bottom:0;height:0%;background:var\(--accent\)[^}]*transition:height 350ms/);
assert.doesNotMatch(css,/\.edit-action::before\{[^}]*clip-path/);
assert.match(app,/ink\.getPointAtLength\(length\*draw\)/);
assert.match(app,/ink\.style\.strokeDashoffset=String\(length\*\(1-draw\)\)/);
assert.match(app,/progress=goal>progress\?Math\.min\(goal,progress\+step\):Math\.max\(goal,progress-step\)/);
assert.match(app,/packageActionIcon\("edit","Edit collection"\)/);
assert.match(app,/packageActionIcon\("edit","Edit repository "\+s\.key\)/);

assert.match(css,/\.edit-action\[data-edit-active="true"\]:not\(:disabled\)::before\{height:100%\}/);
assert.match(app,/translate\(8\.4 15\.6\) scale\(0\.6\)/);
assert.match(app,/pen\.setAttribute\("transform","translate\("\+x\+" "\+y\+"\) scale\(0\.6\)"\)/);
assert.match(app,/button\.dataset\.editActive=String\(goal===1\)/);

assert.match(app,/packageActionIcon\("trash","Delete collection "\+group\.name\)/);
assert.match(app,/packageActionIcon\("trash","Remove "\+\(p\?\.name\|\|m\.packageId\)\+" from collection"\)/);
assert.match(app,/packageActionIcon\("trash","Remove repository "\+s\.key\)/);
assert.match(app,/packageActionIcon\("trash","Remove package from manifest"\)/);
assert.match(app,/packageActionIcon\("trash","Remove package from selection"\)/);
assert.doesNotMatch(app,/confirmAction\("(Delete collection|Remove repository)"/);

// RC1 detail, repository and contents refinements.
assert.match(app,/collect=el\("button","\+"\)/);
assert.match(app,/collect\.setAttribute\("aria-label","Add to collection"\)/);
assert.match(app,/collect\.title=collectionReason\|\|"Add to collection"/);
assert.match(css,/\.store-action-pair\{[^}]*grid-template-columns:minmax\(0,1fr\) 38px/);
assert.match(css,/\.source-card:is\(:hover,:focus-within\)\{background:var\(--selected\);border-color:var\(--accent\)/);
assert.match(app,/isLog\)\{name\.type="button";[^}]*name\.onclick=\(\)=>openUSBLog\(v,e\)/);
assert.doesNotMatch(app,/el\("button","Open log"\)/);
assert.match(app,/No matching imports\. Use Add to import missing repositories\./);

// Native modal selection policy: do not apply to full detail pages.
assert.match(css,/dialog\s*\{\s*-webkit-user-select:none;user-select:none;/);
assert.match(css,/dialog :is\(input,textarea,\[contenteditable="true"\],\[contenteditable="plaintext-only"\],pre,code,\.copyable-text\)\s*\{\s*-webkit-user-select:text;user-select:text;/);
assert.match(app,/function copyableText\(value\)\{[^}]*classList\.add\("copyable-text"\)/);
assert.match(app,/copyableText\(String\(error\)\)/);
assert.match(app,/details\.map\(copyableText\)/);
assert.match(app,/note\.classList\.add\("copyable-text"\)/);
console.log("Native modal selection and diagnostic copy contract passed");
