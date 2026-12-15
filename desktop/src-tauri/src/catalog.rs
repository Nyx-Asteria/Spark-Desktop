use super::{api_path, body, github_json, key, normalize_artwork};
use reqwest::{Client, Url};
use serde::Deserialize;
use serde_json::{Value,json};
use std::collections::{BTreeSet,HashSet};

const LIMIT:usize=2*1024*1024;
const MAX:usize=256;
fn safe_segment(s:&str)->bool{
    !s.is_empty() && s!="." && s!=".." && s.bytes().all(|b|b.is_ascii_alphanumeric()||b"._-".contains(&b))
}
fn safe_path(s:&str)->bool{
    s.len()<=1024 && s.split('/').all(safe_segment)
}
fn modular(v:&Value)->bool{
    v.get("manifestReferences").is_some()||v.get("manifestIncludes").is_some()
}
fn join(base:&str,path:&str)->Result<String,String>{
    if !safe_path(path){return Err("Unsafe catalog relative path".into())}
    let full=if base.is_empty(){path.to_owned()}else{format!("{base}/{path}")};
    if !safe_path(&full){return Err("Unsafe catalog path".into())}Ok(full)
}
pub(super) fn raw_origin(u:&Url)->Result<(String,String,String),String>{
    if u.scheme()!="https"||u.host_str()!=Some("raw.githubusercontent.com")||u.query().is_some()||u.fragment().is_some()||u.port().is_some()||!u.username().is_empty()||u.password().is_some(){return Err("Modular catalogs require a direct GitHub raw URL without query parameters".into())}
    let p:Vec<_>=u.path().trim_start_matches('/').split('/').collect();
    if p.len()<4||!p.iter().all(|s|safe_segment(s)){return Err("Modular catalog URL requires owner/repository/single-segment-ref/path".into())}
    Ok((format!("{}/{}",p[0],p[1]),p[2].into(),p[3..].join("/")))
}
fn raw_url(repo:&str,sha:&str,path:&str)->Result<Url,String>{
    if !safe_path(path){return Err("Unsafe catalog path".into())}
    Url::parse(&format!("https://raw.githubusercontent.com/{repo}/{sha}/{path}")).map_err(|e|e.to_string())
}
#[derive(Deserialize)]
struct Commit{sha:String,commit:CommitDetails}
#[derive(Deserialize)]
struct CommitDetails{tree:TreeRef}
#[derive(Deserialize)]
struct TreeRef{sha:String}
#[derive(Deserialize)]
struct Tree{truncated:bool,tree:Vec<Entry>}
#[derive(Deserialize)]
struct Entry{path:String,mode:String,#[serde(rename="type")] kind:String}
async fn get(c:&Client,u:Url,budget:&mut usize)->Result<Vec<u8>,String>{
    let r=c.get(u).send().await.map_err(|e|e.to_string())?;
    if !r.status().is_success(){return Err(format!("Catalog request returned HTTP {}",r.status()))}
    let b=body(r).await?;
    *budget=budget.checked_add(b.len()).ok_or("Catalog byte limit")?;
    if *budget>LIMIT{return Err("Catalog exceeds combined 2 MiB manifest limit".into())}
    Ok(b)
}
fn list<'a>(v:&'a Value,k:&str)->Result<&'a [Value],String>{
    match v.get(k){None=>Ok(&[]),Some(a)=>a.as_array().filter(|a|a.len()<=MAX).map(Vec::as_slice).ok_or_else(||format!("Invalid catalog {k}"))}
}
fn expand(v:&Value,base:&str,tree:&[Entry])->Result<BTreeSet<String>,String>{
    let mut out=BTreeSet::new();
    for r in list(v,"manifestReferences")?{
        let o=r.as_object().ok_or("Invalid manifest reference")?;
        if o.contains_key("repository"){continue}
        if o.len()!=1{return Err("Invalid relative manifest reference".into())}
        let p=join(base,r.get("path").and_then(Value::as_str).ok_or("Missing relative reference path")?)?;
        if !out.insert(p){return Err("Duplicate catalog path".into())}
    }
    for i in list(v,"manifestIncludes")?{
        let o=i.as_object().ok_or("Invalid manifest inclusion")?;
        if o.len()!=2||i.get("pattern").and_then(Value::as_str)!=Some("*/*/Spark-Manifest.json"){return Err("Unsupported catalog inclusion pattern".into())}
        let d=join(base,i.get("directory").and_then(Value::as_str).ok_or("Missing inclusion directory")?)?;
        let prefix=format!("{d}/");
        let mut count=0;
        for e in tree{
            let Some(rest)=e.path.strip_prefix(&prefix)else{continue};
            let parts:Vec<_>=rest.split('/').collect();
            if parts.len()!=3||parts[2]!="Spark-Manifest.json"{continue}
            if !safe_path(&e.path)||e.kind!="blob"||e.mode!="100644"&&e.mode!="100755"{return Err("Unsafe included manifest".into())}
            if !out.insert(e.path.clone()){return Err("Duplicate catalog path".into())}
            count+=1;
        }
        if count==0{return Err("Catalog inclusion matched no manifests".into())}
    }
    if out.len()>MAX{return Err("Catalog request limit exceeded".into())}
    for p in &out{
        if !tree.iter().any(|e|e.path==*p&&e.kind=="blob"&&(e.mode=="100644"||e.mode=="100755")){return Err(format!("Catalog child is missing or not a regular file: {p}"))}
    }
    Ok(out)
}
#[derive(Debug,PartialEq,Eq)]
struct PublisherReference{repo:String,path:String,reference:Option<String>}
fn publishers(v:&Value)->Result<Vec<PublisherReference>,String>{
    let mut out=Vec::new();let mut seen=HashSet::new();
    for item in list(v,"manifestReferences")?{
        let o=item.as_object().ok_or("Invalid manifest reference")?;
        if !o.contains_key("repository"){continue}
        if o.keys().any(|k|!["repository","manifestPath","ref"].contains(&k.as_str())){return Err("Invalid publisher reference fields".into())}
        let repo=key(item.get("repository").and_then(Value::as_str).ok_or("Invalid publisher repository")?)?;
        if !seen.insert(repo.clone()){return Err("Duplicate publisher reference".into())}
        let path=match item.get("manifestPath"){None=>"Spark-Manifest.json",Some(v)=>v.as_str().ok_or("Invalid publisher manifest path")?};
        if !safe_path(path){return Err("Unsafe publisher manifest path".into())}
        let reference=match item.get("ref"){None=>None,Some(v)=>{
            let s=v.as_str().ok_or("Invalid publisher ref")?;
            if s.len()>256||!safe_path(s){return Err("Invalid publisher ref".into())}
            Some(s.to_owned())
        }};
        out.push(PublisherReference{repo,path:path.into(),reference});
    }
    Ok(out)
}
#[derive(Deserialize)]
struct PublisherRepo{default_branch:String}
fn publisher_identity(v:&Value,repo:&str)->Result<(),String>{
    let actual=key(v.get("repository").and_then(Value::as_str).ok_or("Missing publisher manifest identity")?)?;
    if actual!=repo{return Err("Publisher manifest repository identity mismatch".into())}
    Ok(())
}
async fn publisher_manifest(c:&Client,p:&PublisherReference,budget:&mut usize,auth:&crate::github_auth::AuthSnapshot,private:bool)->Result<Value,String>{
    let reference=match &p.reference{
        Some(r)=>r.clone(),
        None=>{
            let meta:PublisherRepo=github_json(c,api_path(&p.repo,&[])?,auth).await?;
            meta.default_branch
        }
    };
    if reference.len()>256||!safe_path(&reference){return Err("Invalid publisher default branch".into())}
    let commit:Commit=github_json(c,api_path(&p.repo,&["commits",&reference])?,auth).await?;
    if commit.sha.len()!=40||!commit.sha.bytes().all(|b|b.is_ascii_hexdigit()){return Err("Invalid publisher commit SHA".into())}
    let tree_sha=&commit.commit.tree.sha;
    if tree_sha.len()!=40||!tree_sha.bytes().all(|b|b.is_ascii_hexdigit()){return Err("Invalid publisher tree SHA".into())}
    let mut tree_url=api_path(&p.repo,&["git","trees",tree_sha])?;
    tree_url.query_pairs_mut().append_pair("recursive","1");
    let tree:Tree=github_json(c,tree_url,auth).await?;
    if tree.truncated||!tree.tree.iter().any(|e|e.path==p.path&&e.kind=="blob"&&(e.mode=="100644"||e.mode=="100755")){
        return Err("Publisher manifest is missing or not a regular file".into())
    }
    let bytes=snapshot_file(c,&p.repo,&commit.sha,&p.path,budget,auth,private).await?;
    let mut item:Value=serde_json::from_slice(&bytes).map_err(|_|"Invalid publisher manifest JSON")?;
    publisher_identity(&item,&p.repo)?;
    artwork(&mut item,&p.repo,&commit.sha,&p.path)?;
    Ok(item)
}

fn artwork(v:&mut Value,repo:&str,sha:&str,path:&str)->Result<(),String>{
    let base=path.rsplit_once('/').map(|(d,_)|d).unwrap_or("");
    normalize_artwork(v);
    fn resolve_fields(o:&mut serde_json::Map<String,Value>,repo:&str,sha:&str,base:&str)->Result<(),String>{
        for field in ["icon","tile","preview_0","preview_1","preview_2","preview_3","preview_4","preview_5","preview_6","preview_7","preview_8","preview_9"]{
            if let Some(s)=o.get(field).and_then(Value::as_str){
                if !s.is_empty()&&!s.starts_with("https://"){
                    let url=raw_url(repo,sha,&join(base,s)?)?;
                    o.insert(field.into(),Value::String(url.to_string()));
                }
            }
        }Ok(())
    }
    if let Some(ps)=v.get_mut("packages").and_then(Value::as_array_mut){
        for p in ps{if let Some(o)=p.as_object_mut(){resolve_fields(o,repo,sha,base)?;}}
    }
    if let Some(ins)=v.get_mut("installers").and_then(Value::as_array_mut){
        for i in ins{if let Some(o)=i.get_mut("artwork").and_then(Value::as_object_mut){resolve_fields(o,repo,sha,base)?;}}
    }
    Ok(())
}
fn append(v:Value,out:&mut Vec<Value>,seen:&mut HashSet<String>)->Result<(),String>{
    if modular(&v)||v.get("kind").is_some()||v.get("repositories").is_some()||v.get("schemaVersion").and_then(Value::as_u64)!=Some(1){return Err("Expected individual schema-1 manifest, not nested catalog".into())}
    let k=key(v.get("repository").and_then(Value::as_str).ok_or("Missing child repository identity")?)?;
    if !seen.insert(k){return Err("Duplicate repository in modular catalog".into())}
    if out.len()>=MAX{return Err("Catalog repository limit exceeded".into())}
    out.push(v);Ok(())
}
pub(super) async fn resolve(c:&Client,u:&Url,b:Vec<u8>,auth:&crate::github_auth::AuthSnapshot)->Result<Vec<u8>,String>{
    resolve_snapshot(c,u,b,auth,false).await
}

// Private catalog resolution is native-only until account-scoped import storage
// is connected. Never pass its output to the public manifest import command.
#[allow(dead_code)]
pub(super) async fn resolve_private(c:&Client,u:&Url,auth:&crate::github_auth::AuthSnapshot)->Result<(Vec<u8>,BTreeSet<String>),String>{
    let (repo,reference,path)=raw_origin(u)?;
    let b=crate::github_auth::fetch_contents(auth,&repo,&reference,&path,LIMIT).await?;
    let mut provenance=BTreeSet::new();
    provenance.insert(key(&format!("https://github.com/{repo}"))?);
    let bytes=resolve_snapshot_with_origins(c,u,b,auth,true,&mut provenance).await?;
    Ok((bytes,provenance))
}

async fn snapshot_file(c:&Client,repo:&str,sha:&str,path:&str,budget:&mut usize,auth:&crate::github_auth::AuthSnapshot,private:bool)->Result<Vec<u8>,String>{
    if !private{return get(c,raw_url(repo,sha,path)?,budget).await}
    let remaining=LIMIT.checked_sub(*budget).ok_or("Catalog byte limit")?;
    let b=crate::github_auth::fetch_contents(auth,repo,sha,path,remaining).await?;
    *budget=budget.checked_add(b.len()).ok_or("Catalog byte limit")?;
    if *budget>LIMIT{return Err("Catalog exceeds combined 2 MiB manifest limit".into())}
    Ok(b)
}

async fn resolve_snapshot(c:&Client,u:&Url,b:Vec<u8>,auth:&crate::github_auth::AuthSnapshot,private:bool)->Result<Vec<u8>,String>{
    let mut provenance=BTreeSet::new();
    resolve_snapshot_with_origins(c,u,b,auth,private,&mut provenance).await
}
async fn resolve_snapshot_with_origins(c:&Client,u:&Url,b:Vec<u8>,auth:&crate::github_auth::AuthSnapshot,private:bool,provenance:&mut BTreeSet<String>)->Result<Vec<u8>,String>{
    let initial:Value=serde_json::from_slice(&b).map_err(|e|e.to_string())?;
    if !modular(&initial){return Ok(b)}
    let (repo,reference,index)=raw_origin(u)?;
    let commit:Commit=github_json(c,api_path(&repo,&["commits",&reference])?,auth).await?;
    if commit.sha.len()!=40||!commit.sha.bytes().all(|b|b.is_ascii_hexdigit()){return Err("Invalid GitHub commit SHA".into())}
    let sha=&commit.sha;
    let mut budget=b.len();
    let pinned=snapshot_file(c,&repo,sha,&index,&mut budget,auth,private).await?;
    let v:Value=serde_json::from_slice(&pinned).map_err(|e|e.to_string())?;
    if v.get("schemaVersion").and_then(Value::as_u64)!=Some(1)||v.get("kind").and_then(Value::as_str)!=Some("spark-repositories")||!modular(&v){return Err("Catalog changed or has unsupported schema; retry".into())}
    let tree_sha=&commit.commit.tree.sha;
    if tree_sha.len()!=40||!tree_sha.bytes().all(|b|b.is_ascii_hexdigit()){return Err("Invalid GitHub tree SHA".into())}
    let mut tree_url=api_path(&repo,&["git","trees",tree_sha])?;
    tree_url.query_pairs_mut().append_pair("recursive","1");
    let tree:Tree=github_json(c,tree_url,auth).await?;
    if tree.truncated{return Err("GitHub catalog tree truncated".into())}
    let base=index.rsplit_once('/').map(|(d,_)|d).unwrap_or("");
    let paths=expand(&v,base,&tree.tree)?;
    let mut out=Vec::new();let mut seen=HashSet::new();
    for inline in list(&v,"repositories")?{
        let mut item=inline.clone();artwork(&mut item,&repo,sha,&index)?;append(item,&mut out,&mut seen)?;
    }
    let external=publishers(&v)?;
    if out.len()+paths.len()+external.len()>MAX{return Err("Catalog repository limit exceeded".into())}
    for path in paths{
        let bytes=snapshot_file(c,&repo,sha,&path,&mut budget,auth,private).await.map_err(|e|format!("{path}: {e}"))?;
        let mut item:Value=serde_json::from_slice(&bytes).map_err(|e|format!("{path}: {e}"))?;
        artwork(&mut item,&repo,sha,&path)?;
        append(item,&mut out,&mut seen)?;
    }
    for p in external{
        provenance.insert(p.repo.clone());
        if seen.contains(&p.repo){return Err("Duplicate repository in modular catalog".into())}
        let item=publisher_manifest(c,&p,&mut budget,auth,private).await.map_err(|e|format!("Publisher {}: {e}",p.repo))?;
        append(item,&mut out,&mut seen)?;
    }
    if out.is_empty(){return Err("Empty modular catalog".into())}
    let bytes=serde_json::to_vec(&json!({"schemaVersion":1,"kind":"spark-repositories","repositories":out})).map_err(|e|e.to_string())?;
    if bytes.len()>LIMIT{return Err("Resolved catalog exceeds size limit".into())}
    Ok(bytes)
}
#[cfg(test)]
mod tests{
    use super::*;
    fn entry(path:&str)->Entry{Entry{path:path.into(),mode:"100644".into(),kind:"blob".into()}}
    #[test]fn raw_catalog_origin_rejects_unsafe_urls(){
        assert!(raw_origin(&Url::parse("https://raw.githubusercontent.com/a/b/main/Spark-Catalog.json").unwrap()).is_ok());
        for u in ["http://raw.githubusercontent.com/a/b/main/x","https://raw.githubusercontent.com.evil/a/b/main/x","https://raw.githubusercontent.com/a/b/main/x?token=secret","https://user@raw.githubusercontent.com/a/b/main/x","https://raw.githubusercontent.com/a/b/main/x#fragment"]{assert!(raw_origin(&Url::parse(u).unwrap()).is_err());}
    }
    #[test]fn sorted_fixed_depth(){
        let v=json!({"manifestIncludes":[{"directory":"Repositories","pattern":"*/*/Spark-Manifest.json"}]});
        let t=[entry("Repositories/Z/B/Spark-Manifest.json"),entry("Repositories/A/B/Spark-Manifest.json"),entry("Repositories/A/B/C/Spark-Manifest.json")];
        let got:Vec<_>=expand(&v,"",&t).unwrap().into_iter().collect();
        assert_eq!(got,vec!["Repositories/A/B/Spark-Manifest.json","Repositories/Z/B/Spark-Manifest.json"]);
    }
    #[test]fn reject_bad_paths_and_external(){
        for r in [json!({"path":"../x"}),json!({"path":"https://evil/x"}),json!({"path":"%2e%2e/x"})]{
            assert!(expand(&json!({"manifestReferences":[r]}),"",&[]).is_err());
        }
    }
    #[test]fn publisher_references_validate_identity_and_shape(){
        let v=json!({"manifestReferences":[{"repository":"https://github.com/A/B"},{"path":"local.json"},{"repository":"https://github.com/C/D","manifestPath":"docs/Spark-Manifest.json","ref":"release/2.0"}]});
        let refs=publishers(&v).unwrap();
        assert_eq!(refs[0],PublisherReference{repo:"a/b".into(),path:"Spark-Manifest.json".into(),reference:None});
        assert_eq!(refs[1].reference.as_deref(),Some("release/2.0"));
        assert_eq!(expand(&v,"",&[entry("local.json")]).unwrap().len(),1);
        for r in [json!({"repository":"https://evil/a/b"}),json!({"repository":"https://github.com/a/b","path":"local.json"}),json!({"repository":"https://github.com/a/b","manifestPath":"../x"}),json!({"repository":"https://github.com/a/b","ref":null})]{
            assert!(publishers(&json!({"manifestReferences":[r]})).is_err());
        }
        assert!(publishers(&json!({"manifestReferences":[{"repository":"https://github.com/a/b"},{"repository":"https://github.com/A/B"}]})).is_err());
        assert!(publisher_identity(&json!({"repository":"https://github.com/a/b"}),"a/b").is_ok());
        assert!(publisher_identity(&json!({"repository":"https://github.com/c/d"}),"a/b").is_err());
    }
    #[test]fn missing_duplicate_symlink(){
        let v=json!({"manifestReferences":[{"path":"a.json"}]});
        assert!(expand(&v,"",&[]).is_err());
        let mut e=entry("a.json");e.mode="120000".into();assert!(expand(&v,"",&[e]).is_err());
        assert!(expand(&json!({"manifestReferences":[{"path":"a.json"},{"path":"a.json"}]}),"",&[entry("a.json")]).is_err());
    }
    #[test]fn child_identity_and_artwork(){
        let mut v=json!({"schemaVersion":1,"repository":"https://github.com/A/B","packages":[{"id":"a","name":"A","artwork":{"icon":"artwork/icon.png"}}]});
        artwork(&mut v,"C/D","0123456789012345678901234567890123456789","Repositories/A/B/Spark-Manifest.json").unwrap();
        assert_eq!(v["packages"][0]["icon"],"https://raw.githubusercontent.com/C/D/0123456789012345678901234567890123456789/Repositories/A/B/artwork/icon.png");
        let mut out=vec![];let mut seen=HashSet::new();append(v.clone(),&mut out,&mut seen).unwrap();assert!(append(v,&mut out,&mut seen).is_err());
        assert!(append(json!({"schemaVersion":1,"manifestReferences":[]}),&mut out,&mut seen).is_err());
    }
}
