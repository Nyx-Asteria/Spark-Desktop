"use strict";
const assert=require("node:assert/strict");
const {matches}=require("../ui/framework.js");
const s={manifest_extra:{defaults:{compatibleFrameworks:[{id:"hmgapi"}]}}};
const h={id:"h",compatibleFrameworks:[{id:"hmgapi"}]},n={id:"n",compatibleFrameworks:[{id:"nemesis"}]};
assert(matches(s,h,"hmgapi"));assert(!matches(s,h,"nemesis"));
assert(matches(s,n,"nemesis"));assert(!matches(s,n,"hmgapi"));
assert(matches(s,h,"both"));assert(matches(s,n,"both"));
assert(matches(s,{id:"legacy"},"hmgapi"));assert(!matches(s,{id:"legacy"},"nemesis"));
assert(matches({}, {id:"legacy"},"nemesis"));
assert(matches(s,{id:"empty",compatibleFrameworks:[]},"nemesis"));
const framework={manifest_extra:{framework:{id:"nemesis",package:"core"}}};
assert(matches(framework,{id:"core"},"nemesis"));assert(!matches(framework,{id:"core"},"hmgapi"));
console.log("Framework filter tests passed");

const {badge}=require("../ui/framework.js");
const sharedH={...h,icon:"same",tile:"same"},sharedN={...n,icon:"same",tile:"same"};
const editions={packages:[sharedH,sharedN]};
assert.equal(badge(editions,sharedH,"icon"),"hmgapi");assert.equal(badge(editions,sharedN,"tile"),"nemesis");
assert.equal(badge({packages:[sharedH]},sharedH,"icon"),null);
assert.equal(badge(editions,sharedH,"preview"),null);
assert.equal(badge({...editions,manifest_extra:{framework:{id:"hmgapi",package:"h"}}},sharedH,"icon"),null);
assert.equal(badge({packages:[sharedH,{...sharedN,icon:"different"}]},sharedH,"icon"),null);

const overridden={...h,releaseOverrides:[{tag:"v2",fields:{compatibleFrameworks:[{id:"nemesis"}]}}]};
assert(matches(s,overridden,"hmgapi","v1"));assert(!matches(s,overridden,"hmgapi","v2"));assert(matches(s,overridden,"nemesis","v2"));
assert(matches(s,h,"derived",null,[{id:"derived",inherits:["hmgapi"]}]));
assert(!matches(s,h,"derived",null,[{id:"derived",inherits:["other"]},{id:"other",inherits:["derived"]}]));
assert(!matches(s,h,"derived",null,[{id:"derived",inherits:["hmgapi"]},{id:"derived",inherits:[]} ]));
