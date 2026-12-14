//! Validation and resolution of additive metadata. Unknown fields stay inert.
use serde_json::{Map, Value};
use std::collections::HashSet;

type Result<T> = std::result::Result<T, String>;
fn bad(at: &str) -> String { format!("Invalid manifest metadata: {at}") }
fn object<'a>(v: &'a Value, at: &str) -> Result<&'a Map<String, Value>> {
    v.as_object().ok_or_else(|| bad(at))
}
fn list<'a>(v: &'a Value, at: &str) -> Result<&'a [Value]> {
    v.as_array().filter(|a| a.len() <= 256).map(Vec::as_slice).ok_or_else(|| bad(at))
}
fn text<'a>(v: &'a Value, at: &str, max: usize) -> Result<&'a str> {
    v.as_str().filter(|s| !s.trim().is_empty() && s.len() <= max).ok_or_else(|| bad(at))
}
fn required<'a>(o: &'a Map<String, Value>, k: &str) -> Result<&'a Value> {
    o.get(k).ok_or_else(|| bad(k))
}
fn id(v: &Value) -> Result<&str> {
    let s = text(v, "identifier", 128)?;
    if !s.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b)) { return Err(bad("identifier")); }
    Ok(s)
}
fn safe_path(v: &Value) -> Result<()> {
    let p = v.as_str().ok_or_else(|| bad("relative path"))?;
    if p.is_empty() { return Ok(()); }
    if p.len() > 512 { return Err(bad("relative path")); }
    for part in p.split('/') {
        let base = part.split('.').next().unwrap_or("").to_ascii_uppercase();
        let reserved = matches!(base.as_str(), "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$")
            || (base.len() == 4 && (base.starts_with("COM") || base.starts_with("LPT")) && base.as_bytes()[3].is_ascii_digit())
            || ["COM¹","COM²","COM³","LPT¹","LPT²","LPT³"].contains(&base.as_str());
        if part.is_empty() || part == "." || part == ".." || part.ends_with('.') || part.ends_with(' ')
            || reserved || part.chars().any(|c| c.is_control() || "\\:<>\"|?*".contains(c)) { return Err(bad("relative path")); }
    }
    Ok(())
}
fn pattern(v: &Value) -> Result<()> {
    let s = text(v, "filename pattern", 256)?;
    if s.chars().any(|c| c.is_control() || "/\\:<>\"|".contains(c)) { return Err(bad("filename pattern")); }
    Ok(())
}
fn strings(v: &Value, at: &str, max: usize) -> Result<()> {
    for item in list(v, at)? { text(item, at, max)?; }
    Ok(())
}
fn choice(v: &Value, at: &str, choices: &[&str]) -> Result<()> {
    if !v.as_str().is_some_and(|s| choices.contains(&s)) { return Err(bad(at)); }
    Ok(())
}
fn unique<'a>(seen: &mut HashSet<String>, value: &'a Value) -> Result<&'a str> {
    let s = id(value)?;
    if !seen.insert(s.to_ascii_lowercase()) { return Err(bad("duplicate identifier")); }
    Ok(s)
}
fn relations(v: &Value) -> Result<()> {
    for entry in list(v, "relationships")? {
        let rel: crate::relations::Relation = serde_json::from_value(entry.clone()).map_err(|_| bad("relationship"))?;
        if !rel.validate() { return Err(bad("relationship")); }
    }
    Ok(())
}
fn log_categories(v: &Value) -> Result<()> {
    let mut categories = HashSet::new();
    for entry in list(v, "logs")? {
        let o = object(entry, "log category")?;
        unique(&mut categories, required(o,"id")?)?;
        text(required(o,"name")?, "log name", 4096)?;
        let mut files = HashSet::new();
        let rules = list(required(o,"files")?, "log files")?;
        if rules.is_empty() { return Err(bad("empty log category")); }
        for rule in rules {
            let r = object(rule,"log file")?;
            unique(&mut files,required(r,"id")?)?;
            let directory=required(r,"directory")?;
            safe_path(directory)?;
            let directory=directory.as_str().ok_or_else(||bad("log directory"))?;
            let remainder=directory.replace("{session}","").replace("{package}","");
            if directory.matches("{session}").count()+directory.matches("{package}").count()>1||(directory.contains("{package}")&&!directory.split('/').any(|p|p=="{package}"))||remainder.contains('{')||remainder.contains('}') {return Err(bad("log directory session template"));}
            if (directory.contains("{session}")||directory.contains("{package}"))&&r.contains_key("sessionPattern"){return Err(bad("choose directory or filename session template"));}
            pattern(required(r,"pattern")?)?;
            choice(required(r,"type")?,"log type",&["short","detailed","diagnostic","crash","other"])?;
            if let Some(v)=r.get("name"){text(v,"log display name",4096)?;}
            if let Some(v)=r.get("sessionPattern"){
                let t=text(v,"session template",256)?;
                let rest=t.replace("{session}","");
                if t.matches("{session}").count()!=1 || rest.chars().any(|c|c.is_control() || "/\\{}:*?<>|\"".contains(c)){return Err(bad("session template"));}
            }
        }
        if let Some(v)=o.get("severityMappings"){
            let mut prefixes=HashSet::new();
            for (level,values) in object(v,"severity mappings")? {
                if !["status","warning","error"].contains(&level.as_str()){return Err(bad("severity level"));}
                for prefix in list(values,"severity prefixes")? {
                    let p=text(prefix,"severity prefix",128)?;
                    if p.chars().any(char::is_control)||!prefixes.insert(p){return Err(bad("duplicate or invalid severity prefix"));}
                }
            }
        }
        if let Some(v)=o.get("exportGroups"){
            let mut groups=HashSet::new();
            for group in list(v,"export groups")? {
                let g=object(group,"export group")?;
                unique(&mut groups,required(g,"id")?)?;
                text(required(g,"name")?,"export name",4096)?;
                let refs=list(required(g,"files")?,"export file references")?;
                let mut selected=HashSet::new();
                if refs.is_empty(){return Err(bad("empty export group"));}
                for reference in refs {
                    let r=unique(&mut selected,reference)?;
                    // Catalog reference spelling is exact; IDs are unique ignoring case.
                    if !rules.iter().any(|rule|rule.get("id").and_then(Value::as_str)==Some(r)){return Err(bad("unknown export file"));}
                }
            }
        }
    }
    Ok(())
}
const DEFAULT_FIELDS: &[&str] = &["author","license","categories","tags","compatibleFrameworks","requiredEquipment","documentation","support","preferredReleaseChannel","visibility"];
const OVERRIDE_FIELDS: &[&str] = &["compatibleFrameworks","requiredEquipment","requires","conflicts","replaces","optionalDependencies","alternativeDependencies","installationWarnings","setupInstructions","lifecycle"];
fn package_fields(o: &Map<String,Value>) -> Result<()> {
    for (k,v) in o {
        match k.as_str(){
            "license" => {text(v,k,4096)?;},
            "setupInstructions" => {text(v,k,65536)?;},
            "tags"|"requiredEquipment"|"installationWarnings" => strings(v,k,4096)?,
            "excludedReleases" => strings(v,k,256)?,
            "categories" => {for c in list(v,k)?{let s=id(c)?;if !s.as_bytes()[0].is_ascii_lowercase()&&!s.as_bytes()[0].is_ascii_digit()||s.bytes().any(|b|b.is_ascii_uppercase()){return Err(bad(k));}}},
            "preferredReleaseChannel" => choice(v,k,&["stable","prerelease"])?,
            "visibility" => choice(v,k,&["normal","development","hidden"])?,
            "compatibleFrameworks" => {let mut seen=HashSet::new();for c in list(v,k)?{let c=object(c,k)?;unique(&mut seen,required(c,"id")?)?;if let Some(v)=c.get("version"){text(v,"framework version",256)?;}}},
            "documentation"|"support" => {for link in list(v,k)?{let l=object(link,k)?;text(required(l,"label")?,k,4096)?;let url=reqwest::Url::parse(text(required(l,"url")?,k,2048)?).map_err(|_|bad(k))?;if url.scheme()!="https"||url.host_str().is_none()||!url.username().is_empty()||url.password().is_some(){return Err(bad(k));}}},
            "lifecycle" => {let l=object(v,k)?;choice(required(l,"status")?,k,&["active","experimental","maintenance","deprecated","discontinued"])?;if let Some(v)=l.get("explanation"){text(v,k,4096)?;}},
            "optionalDependencies"|"requires"|"conflicts" => relations(v)?,
            "replaces" => {for r in list(v,k)?{id(r)?;}},
            "alternativeDependencies" => {for group in list(v,k)?{let g=object(group,k)?;let any=required(g,"anyOf")?;if list(any,k)?.len()<2{return Err(bad(k));}relations(any)?;if let Some(v)=g.get("reason"){text(v,k,4096)?;}}},
            "recommendedReplacement" => {let r=object(v,k)?;id(required(r,"id")?)?;if let Some(v)=r.get("repository"){crate::sources::key(text(v,k,2048)?)?;}if let Some(v)=r.get("reason"){text(v,k,4096)?;}},
            "logs" => log_categories(v)?,
            "releaseOverrides" => {let mut tags=HashSet::new();for entry in list(v,k)?{let e=object(entry,k)?;if !tags.insert(text(required(e,"tag")?,k,256)?){return Err(bad("duplicate release override"));}let fields=object(required(e,"fields")?,k)?;if fields.is_empty()||fields.keys().any(|key|!OVERRIDE_FIELDS.contains(&key.as_str())){return Err(bad("release override fields"));}package_fields(fields)?;}},
            _ => {}
        }
    }
    Ok(())
}
/// Resolve a copy; raw publisher fields are never overwritten by defaults.
pub(crate) fn resolve_package(defaults: Option<&Value>, package: &Value, tag: Option<&str>) -> Result<Value> {
    let p=object(package,"package")?;
    let mut resolved=Map::new();
    if let Some(d)=defaults {
        for (k,v) in object(d,"defaults")? {if DEFAULT_FIELDS.contains(&k.as_str()){resolved.insert(k.clone(),v.clone());}}
    }
    resolved.extend(p.clone());
    if let Some(tag)=tag {
        if let Some(overrides)=p.get("releaseOverrides") {
            for entry in list(overrides,"release overrides")? {
                let e=object(entry,"release override")?;
                if e.get("tag").and_then(Value::as_str)==Some(tag){
                    let fields=object(required(e,"fields")?,"override fields")?;
                    for (k,v) in fields {if OVERRIDE_FIELDS.contains(&k.as_str()){resolved.insert(k.clone(),v.clone());}}
                }
            }
        }
    }
    Ok(Value::Object(resolved))
}
pub(crate) fn validate(raw: &Value) -> Result<()> {
    let m=object(raw,"manifest")?;
    if let Some(v)=m.get("defaults") {
        let d=object(v,"defaults")?;
        if let Some(v)=d.get("author"){text(v,"default author",4096)?;}
        let known:Map<String,Value>=d.iter().filter(|(k,_)|DEFAULT_FIELDS.contains(&k.as_str())).map(|(k,v)|(k.clone(),v.clone())).collect();
        package_fields(&known)?;
    }
    let packages=list(required(m,"packages")?,"packages")?;
    let mut package_ids=HashSet::new();
    for p in packages {let p=object(p,"package")?;package_ids.insert(id(required(p,"id")?)?);package_fields(p)?;}
    if let Some(v)=m.get("maintainer"){text(v,"maintainer",4096)?;}
    let mut framework_package=None;
    if let Some(v)=m.get("framework"){
        let f=object(v,"framework")?;
        let family=id(required(f,"id")?)?;
        let package=id(required(f,"package")?)?;
        if !package_ids.contains(package){return Err(bad("framework package reference"));}
        framework_package=Some(package);
        if let Some(v)=f.get("inherits"){let mut seen=HashSet::new();for parent in list(v,"framework inheritance")?{if unique(&mut seen,parent)?.eq_ignore_ascii_case(family){return Err(bad("self inheritance"));}}}
        if let Some(v)=f.get("hasUsbInstaller"){if !v.is_boolean(){return Err(bad("installer availability"));}}
        if let Some(v)=f.get("usbLayout"){let layout=object(v,"USB layout")?;safe_path(required(layout,"packageDirectory")?)?;if let Some(v)=layout.get("updateDirectory"){safe_path(v)?;}}
    }
    if let Some(v)=m.get("installers"){
        let mut seen=HashSet::new();
        for entry in list(v,"installers")? {
            if framework_package.is_none(){return Err(bad("installer without framework"));}
            let i=object(entry,"installer")?;
            unique(&mut seen,required(i,"id")?)?;
            text(required(i,"name")?,"installer name",4096)?;
            pattern(required(i,"assetPattern")?)?;
            let mode=i.get("operation").map(|v|text(v,"installer operation",32)).transpose()?.unwrap_or("extract");
            match mode {
                "extract" => {
                    if i.contains_key("copyTo"){return Err(bad("copy destination on extraction installer"));}
                    if let Some(v)=i.get("archiveFormat"){choice(v,"installer archive format",&["zip","7z"])?;}
                    let rules=list(required(i,"extraction")?,"extraction")?;
                    if rules.is_empty(){return Err(bad("empty extraction"));}
                    let mut destinations=HashSet::new();
                    for rule in rules {let r=object(rule,"extraction rule")?;safe_path(required(r,"from")?)?;let to=required(r,"to")?;safe_path(to)?;if !destinations.insert(to.as_str().unwrap_or("").to_ascii_lowercase()){return Err(bad("duplicate extraction destination"));}}
                }
                "copy" => {
                    if i.contains_key("extraction")||i.contains_key("archiveFormat"){return Err(bad("extraction fields on copy installer"));}
                    safe_path(required(i,"copyTo")?)?;
                    text(required(i,"copyTo")?,"copy destination",512)?;
                }
                _ => return Err(bad("installer operation")),
            }
            if let Some(v)=i.get("mediaLayout"){
                let media=object(v,"installer media layout")?;
                if media.keys().any(|k|!["filesystem","partitionTable"].contains(&k.as_str())){return Err(bad("installer media layout field"));}
                if let Some(v)=media.get("filesystem"){choice(v,"installer filesystem",&["exfat"])?;}
                if let Some(v)=media.get("partitionTable"){choice(v,"installer partition table",&["mbr"])?;}
                if media.is_empty(){return Err(bad("empty installer media layout"));}
            }
            if let Some(v)=i.get("minUsbBytes"){if !v.as_u64().is_some_and(|n|n>0&&n<=9_007_199_254_740_991){return Err(bad("minimum USB capacity"));}}
            if let Some(v)=i.get("warnings"){strings(v,"installer warnings",4096)?;}
            if let Some(v)=i.get("instructions"){text(v,"installer instructions",65536)?;}
            if let Some(v)=i.get("releaseTags"){if list(v,"release tags")?.is_empty(){return Err(bad("empty release tags"));}strings(v,"release tags",256)?;}
        }
    }
    if let Some(v)=m.get("frameworkUpdates"){
        for entry in list(v,"framework updates")? {let u=object(entry,"framework update")?;if Some(id(required(u,"package")?)?)!=framework_package{return Err(bad("framework update package"));}pattern(required(u,"assetPattern")?)?;if let Some(v)=u.get("companionAssets"){let mut seen=HashSet::new();for entry in list(v,"companion assets")?{let name=text(entry,"companion asset",256)?;safe_path(entry)?;if name.contains('/')||!seen.insert(name.to_ascii_lowercase()){return Err(bad("companion asset filename"));}}}if let Some(v)=u.get("releaseTags"){if list(v,"release tags")?.is_empty(){return Err(bad("empty release tags"));}strings(v,"release tags",256)?;}}
    }
    if let Some(v)=m.get("artifactChecksums"){
        let mut seen=HashSet::new();
        for entry in list(v,"artifact checksums")?{let c=object(entry,"checksum")?;let tag=text(required(c,"tag")?,"checksum tag",256)?;let asset=required(c,"asset")?;safe_path(asset)?;let asset=text(asset,"checksum asset",256)?;if asset.contains('/')||!seen.insert((tag,asset)){return Err(bad("checksum asset"));}let hash=text(required(c,"sha256")?,"SHA-256",64)?;if hash.len()!=64||!hash.bytes().all(|b|b.is_ascii_hexdigit()){return Err(bad("SHA-256"));}}
    }
    if let Some(v)=m.get("packageDistributions"){
        for entry in list(v,"scoped distribution")?{let d=object(entry,"scoped distribution")?;pattern(required(d,"assetPattern")?)?;choice(required(d,"format")?,"scoped format",&["standalone","wrapper","bundle"])?;let tags=required(d,"releaseTags")?;if list(tags,"release tags")?.is_empty(){return Err(bad("empty release tags"));}strings(tags,"release tags",256)?;let ids=list(required(d,"packages")?,"scoped packages")?;if ids.is_empty(){return Err(bad("empty scoped packages"));}let mut seen=HashSet::new();for p in ids {if !package_ids.contains(unique(&mut seen,p)?){return Err(bad("scoped package reference"));}}if let Some(v)=d.get("members"){for member in list(v,"scoped members")?{let member=object(member,"scoped member")?;if !seen.contains(&id(required(member,"package")?)?.to_ascii_lowercase()){return Err(bad("scoped member package"));}let path=required(member,"path")?;safe_path(path)?;text(path,"member path",512)?;}}}
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test] fn validates_examples(){
        for bytes in [include_bytes!("../../../docs/examples/Spark-Manifest.v2.json").as_slice(),include_bytes!("../../../docs/examples/Spark-Manifest.v2.full.json").as_slice()]{
            validate(&serde_json::from_slice(bytes).unwrap()).unwrap();
        }
        let catalog:Value=serde_json::from_slice(include_bytes!("../../../docs/examples/Spark-Repositories.v2.json")).unwrap();
        for m in catalog["repositories"].as_array().unwrap(){validate(m).unwrap();}
    }
    #[test] fn resolution_preserves_raw_and_clears_arrays(){
        let defaults=json!({"tags":["default"],"license":"MIT","requiredEquipment":["HUD"]});
        let package=json!({"id":"a","name":"A","tags":[],"releaseOverrides":[{"tag":"v2","fields":{"requiredEquipment":[]}}]});
        let resolved=resolve_package(Some(&defaults),&package,Some("v2")).unwrap();
        assert_eq!(resolved["tags"],json!([]));assert_eq!(resolved["requiredEquipment"],json!([]));assert_eq!(resolved["license"],"MIT");
        assert!(package.get("license").is_none());
        assert_eq!(resolve_package(Some(&defaults),&package,Some("v1")).unwrap()["requiredEquipment"],json!(["HUD"]));
    }
    #[test] fn rejects_unsafe_log_paths_and_bad_references(){
        for path in ["../logs","C:/logs","logs/CON.txt","logs/LPT¹","logs/trailing."]{
            let m=json!({"packages":[{"id":"a","name":"A","logs":[{"id":"a","name":"A","files":[{"id":"short","directory":path,"pattern":"*.log","type":"short"}]}]}]});
            assert!(validate(&m).is_err(),"{path}");
        }
        let m=json!({"packages":[{"id":"a","name":"A","logs":[{"id":"a","name":"A","files":[{"id":"short","directory":"A_logs","pattern":"*.log","type":"short"}],"exportGroups":[{"id":"session","name":"Session","files":["missing"]}]}]}]});
        assert!(validate(&m).is_err());
    }
    #[test] fn validates_installer_media_layout(){
        let mut m=json!({"packages":[{"id":"a","name":"A"}],"framework":{"id":"a","package":"a","hasUsbInstaller":true},"installers":[{"id":"usb","name":"USB","assetPattern":"a-*-usb.zip","extraction":[{"from":"","to":""}],"mediaLayout":{"filesystem":"exfat","partitionTable":"mbr"}}]});
        validate(&m).unwrap();
        m["installers"][0]["mediaLayout"]["partitionTable"]=json!("gpt");assert!(validate(&m).is_err());
        m["installers"][0]["mediaLayout"]["partitionTable"]=json!("mbr");
        m["installers"][0]["mediaLayout"]["filesystem"]=json!("unknown");assert!(validate(&m).is_err());
    }
    #[test] fn validates_copy_and_archive_installers(){
        let mut m=json!({"packages":[{"id":"a","name":"A"}],"framework":{"id":"a","package":"a"},"installers":[{"id":"usb","name":"USB","assetPattern":"a.7z","archiveFormat":"7z","extraction":[{"from":"","to":""}]},{"id":"dsp","name":"DSP","assetPattern":"ota.tar","operation":"copy","copyTo":"ota.tar"}],"frameworkUpdates":[{"assetPattern":"a-*.zip","package":"a","companionAssets":["descriptor.data"]}]});
        validate(&m).unwrap();
        m["installers"][1]["copyTo"]=json!("../ota.tar");assert!(validate(&m).is_err());
        m["installers"][1]["copyTo"]=json!("ota.tar");
        m["installers"][1]["extraction"]=json!([{"from":"","to":""}]);assert!(validate(&m).is_err());
        m["installers"][1].as_object_mut().unwrap().remove("extraction");
        m["frameworkUpdates"][0]["companionAssets"]=json!(["dir/descriptor.data"]);assert!(validate(&m).is_err());
    }
    #[test] fn rejects_bad_checksum_and_identity_override(){
        let mut m=json!({"packages":[{"id":"a","name":"A"}],"artifactChecksums":[{"tag":"v1","asset":"a.zip","sha256":"invalid"}]});
        assert!(validate(&m).is_err());m.as_object_mut().unwrap().remove("artifactChecksums");
        m["packages"][0]["releaseOverrides"]=json!([{"tag":"v1","fields":{"id":"b"}}]);assert!(validate(&m).is_err());
    }
}
