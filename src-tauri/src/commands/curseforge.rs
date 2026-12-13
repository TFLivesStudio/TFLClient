//! CurseForge mod discovery and explicitly selected compatible downloads.
//! API keys are session-only or provided through the process environment.
//! Do not log secrets, bypass distribution restrictions, or overwrite mods.
use crate::services::{content, instance_manager};
use content::types::{ContentFile, ContentKind};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;

static SESSION_KEY: Mutex<Option<String>> = Mutex::new(None);
fn api_key() -> Result<String,String> {
    SESSION_KEY.lock().map_err(|_| "Credential store unavailable")?.clone()
        .or_else(|| std::env::var("TFL_CURSEFORGE_API_KEY").ok())
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| "CURSEFORGE_KEY_REQUIRED".into())
}
#[tauri::command]
pub fn set_curseforge_session_key(key: String) -> Result<(),String> {
    let key = key.trim();
    if key.len() > 512 || !key.bytes().all(|b| b.is_ascii_graphic()) {return Err("Invalid CurseForge API key".into());}
    *SESSION_KEY.lock().map_err(|_| "Credential store unavailable")? = if key.is_empty() {None} else {Some(key.to_string())};
    Ok(())
}
fn loader_id(loader:&str)->Result<u8,String>{
    match loader {"forge"=>Ok(1),"fabric"=>Ok(4),"quilt"=>Ok(5),"neoforge"=>Ok(6),_=>Err("Unsupported CurseForge loader".into())}
}
async fn api(path:&str, params:&[(&str,String)], key:&str)->Result<serde_json::Value,String>{
    let client=reqwest::Client::builder().timeout(std::time::Duration::from_secs(25)).redirect(reqwest::redirect::Policy::none()).build().map_err(|_|"CurseForge HTTP client unavailable")?;
    let mut endpoint = url::Url::parse(&format!("https://api.curseforge.com/v1/{path}")).map_err(|_| "Invalid CurseForge endpoint")?;
    if !params.is_empty() {
        endpoint.query_pairs_mut().extend_pairs(params.iter().map(|(name, value)| (*name, value.as_str())));
    }
    let res=client.get(endpoint).header("x-api-key",key).send().await.map_err(|_|"CurseForge network error")?;
    let status=res.status();
    if !status.is_success(){return Err(match status.as_u16(){401|403=>"CurseForge rejected the API key or access".into(),429=>"CurseForge rate limit".into(),_=>format!("CurseForge HTTP {status}")});}
    res.json().await.map_err(|_|"Invalid CurseForge response".into())
}
#[derive(Serialize)]
pub struct CurseHit {id:u64,title:String,description:String,icon_url:Option<String>,downloads:u64,slug:String}
#[derive(Serialize)]
pub struct CursePage {hits:Vec<CurseHit>,total:u64}
#[tauri::command]
pub async fn search_curseforge_mods(query:String,mc_version:String,loader:String,offset:u32,category_id:Option<u64>)->Result<CursePage,String>{
    let key=api_key()?;
    let mut params=vec![("gameId","432".into()),("classId","6".into()),("gameVersion",mc_version),("modLoaderType",loader_id(&loader)?.to_string()),("searchFilter",query.chars().take(200).collect()),("index",offset.min(9950).to_string()),("pageSize","20".into()),("sortField","6".into()),("sortOrder","desc".into())];
    if let Some(id)=category_id{params.push(("categoryId",id.to_string()));}
    let data=api("mods/search",&params,&key).await?;
    let hits=data["data"].as_array().ok_or("Invalid CurseForge search response")?.iter().filter_map(|v|Some(CurseHit{id:v["id"].as_u64()?,title:v["name"].as_str()?.into(),description:v["summary"].as_str().unwrap_or("").into(),icon_url:v["logo"]["thumbnailUrl"].as_str().filter(|s|s.starts_with("https://")).map(str::to_string),downloads:v["downloadCount"].as_u64().unwrap_or(0),slug:v["slug"].as_str().filter(|s|s.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'-'||b==b'_'))?.into()})).collect();
    Ok(CursePage{hits,total:data["pagination"]["totalCount"].as_u64().unwrap_or(0)})
}
#[derive(Deserialize)]
#[serde(rename_all="camelCase")]
struct RawFile {id:u64,mod_id:u64,display_name:String,file_name:String,download_url:Option<String>,file_length:u64,hashes:Vec<FileHash>,dependencies:Vec<Dependency>,game_versions:Vec<String>}
#[derive(Deserialize)]
struct FileHash {value:String,algo:u8}
#[derive(Deserialize)]
#[serde(rename_all="camelCase")]
struct Dependency {relation_type:u8}
#[derive(Serialize)]
pub struct CurseFile {id:u64,name:String,filename:String,direct:bool,manual:bool,reason:Option<String>}
fn restriction(file:&RawFile)->Option<String>{
    if let Some(reason)=manual_restriction(file){return Some(reason);}
    if file.download_url.is_none(){return Some("Distribution restricted by author".into());}
    None
}
fn manual_restriction(file:&RawFile)->Option<String>{
    if file.dependencies.iter().any(|d| matches!(d.relation_type,3|5)){return Some("Required or incompatible dependencies must be reviewed manually".into());}
    if !file.hashes.iter().any(|h|h.algo==1&&h.value.len()==40&&h.value.bytes().all(|b|b.is_ascii_hexdigit())){return Some("No verifiable SHA-1".into());}
    if file.file_length>512*1024*1024 || !safe_mod_filename(&file.file_name){return Some("Invalid or oversized mod file".into());}
    None
}
fn safe_mod_filename(name:&str)->bool{
    !content::filesystem::is_unsafe_filename(name)&&name.to_ascii_lowercase().ends_with(".jar")&&!name.contains(':')&&!content::filesystem::is_auxiliary_jar(name)
}
async fn files(project_id:u64,mc_version:&str,loader:&str,key:&str)->Result<Vec<RawFile>,String>{
    let raw=api(&format!("mods/{project_id}/files"),&[("gameVersion",mc_version.into()),("modLoaderType",loader_id(loader)?.to_string()),("pageSize","50".into())],key).await?;
    let all:Vec<RawFile>=serde_json::from_value(raw["data"].clone()).map_err(|_|"Invalid CurseForge files response")?;
    Ok(all.into_iter().filter(|f|f.mod_id==project_id&&f.game_versions.iter().any(|v|v==mc_version)&&f.game_versions.iter().any(|v|v.eq_ignore_ascii_case(loader))).collect())
}
#[tauri::command]
pub async fn get_curseforge_mod_files(project_id:u64,mc_version:String,loader:String)->Result<Vec<CurseFile>,String>{
    let key=api_key()?;
    Ok(files(project_id,&mc_version,&loader,&key).await?.into_iter().map(|f|{let reason=restriction(&f);let manual=f.download_url.is_none()&&manual_restriction(&f).is_none();CurseFile{id:f.id,name:f.display_name,filename:f.file_name,direct:reason.is_none(),manual,reason}}).collect())
}
#[tauri::command]
pub async fn install_curseforge_mod(instance_name:String,project_id:u64,file_id:u64)->Result<(),String>{
    let _maintenance=crate::services::maintenance::operation()?;
    let _mutation=content::mutation_lock(&instance_name).await;
    content::ensure_mutable(&instance_name,ContentKind::Mod).await?;
    let instance=instance_manager::get_instance(&instance_name).await?;
    let key=api_key()?;
    let f=files(project_id,&instance.mc_version,instance.loader.as_str(),&key).await?.into_iter().find(|v|v.id==file_id).ok_or("No compatible CurseForge file")?;
    if let Some(reason)=restriction(&f){return Err(reason);}
    if content::filesystem::is_unsafe_filename(&f.file_name)||!f.file_name.to_ascii_lowercase().ends_with(".jar")||f.file_name.contains(':')||content::filesystem::is_auxiliary_jar(&f.file_name){return Err("Unsafe mod filename".into());}
    let dir=instance.dir().join("mods");
    tokio::fs::create_dir_all(&dir).await.map_err(|_|"Cannot create mods folder")?;
    // Never overwrite or re-enable files automatically. Installed mod identities
    // across providers are not reliably equivalent yet.
    if dir.join(&f.file_name).exists()||dir.join(format!("{}.disabled",f.file_name)).exists(){return Err("A file with this name already exists".into());}
    let hash=f.hashes.iter().find(|h|h.algo==1).map(|h|h.value.to_ascii_lowercase());
    let file=ContentFile{url:f.download_url.ok_or("Download not permitted")?,filename:f.file_name,primary:true,sha1:hash,sha512:None,size:Some(f.file_length)};
    content::download::download_curseforge_file(&dir,&file,&key).await
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test] fn loader_mapping(){assert_eq!(loader_id("fabric").unwrap(),4);assert_eq!(loader_id("neoforge").unwrap(),6);assert!(loader_id("vanilla").is_err());}
}

// The browser download is initiated by the user on the official project page.
// Only the chosen compatible file, with matching size and SHA-1, is imported.
#[tauri::command]
pub async fn import_curseforge_mod(instance_name:String,project_id:u64,file_id:u64,path:String)->Result<(),String>{
    let _maintenance=crate::services::maintenance::operation()?;
    let _mutation=content::mutation_lock(&instance_name).await;
    content::ensure_mutable(&instance_name,ContentKind::Mod).await?;
    let instance=instance_manager::get_instance(&instance_name).await?;
    let key=api_key()?;
    let f=files(project_id,&instance.mc_version,instance.loader.as_str(),&key).await?.into_iter().find(|v|v.id==file_id).ok_or("No compatible CurseForge file")?;
    if let Some(reason)=manual_restriction(&f){return Err(reason);}
    let expected=f.hashes.iter().find(|h|h.algo==1).ok_or("Missing SHA-1")?.value.to_ascii_lowercase();
    let dir=instance.dir().join("mods");
    tokio::fs::create_dir_all(&dir).await.map_err(|_|"Cannot create mods folder")?;
    import_verified(&std::path::PathBuf::from(path),&dir,&f.file_name,f.file_length,&expected).await
}
async fn import_verified(source:&std::path::Path,dir:&std::path::Path,filename:&str,size:u64,expected:&str)->Result<(),String>{
    use sha1::{Digest,Sha1};
    use tokio::io::{AsyncReadExt,AsyncWriteExt};
    if !safe_mod_filename(filename)||size>512*1024*1024{return Err("Invalid mod filename or size".into());}
    let meta=tokio::fs::metadata(source).await.map_err(|_|"Cannot read selected file")?;
    if !meta.is_file()||meta.len()!=size{return Err("Selected file size does not match CurseForge".into());}
    let dest=dir.join(filename);
    if dest.exists()||dir.join(format!("{filename}.disabled")).exists(){return Err("A file with this name already exists".into());}
    let tmp=dir.join(format!(".tfl-import-{}",uuid::Uuid::new_v4()));
    let result=async{
        let mut input=tokio::fs::File::open(source).await.map_err(|_|"Cannot open selected file")?;
        let mut output=tokio::fs::OpenOptions::new().write(true).create_new(true).open(&tmp).await.map_err(|_|"Cannot create staging file")?;
        let mut hash=Sha1::new();let mut count=0u64;let mut buf=[0u8;65536];
        loop{let n=input.read(&mut buf).await.map_err(|_|"Cannot read selected file")?;if n==0{break;}count+=n as u64;if count>size{return Err("Selected file size changed".to_string());}hash.update(&buf[..n]);output.write_all(&buf[..n]).await.map_err(|_|"Cannot write staging file")?;}
        if count!=size||hex::encode(hash.finalize())!=expected{return Err("Selected file does not match CurseForge SHA-1".into());}
        output.flush().await.map_err(|_|"Cannot flush staging file")?;drop(output);
        // A hard link fails if the destination exists: never replace a mod.
        tokio::fs::hard_link(&tmp,&dest).await.map_err(|_|"Cannot publish verified file without overwriting")?;
        Ok(())
    }.await;
    let _=tokio::fs::remove_file(&tmp).await;
    result
}

#[tauri::command]
pub async fn get_curseforge_categories()->Result<Vec<serde_json::Value>,String>{
    let key=api_key()?;
    let response=api("categories",&[("gameId","432".into()),("classId","6".into())],&key).await?;
    let mut rows:Vec<_>=response["data"].as_array().ok_or("Invalid CurseForge categories")?.iter().filter(|v|v["isClass"].as_bool()!=Some(true)&&v["id"].is_u64()&&v["name"].is_string()).cloned().collect();
    rows.sort_by(|a,b|a["displayIndex"].as_i64().unwrap_or(i64::MAX).cmp(&b["displayIndex"].as_i64().unwrap_or(i64::MAX)).then_with(||a["name"].as_str().cmp(&b["name"].as_str())));
    Ok(rows.into_iter().map(|v|serde_json::json!({"id":v["id"],"name":v["name"]})).collect())
}
