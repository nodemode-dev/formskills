use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::Value;

use crate::places::home;

pub const CHANNELS: [&str; 3] = ["stable", "beta", "nightly"];

pub fn portal_root() -> PathBuf {
    if let Some(root) = std::env::var("FORMPORTAL_ROOT").ok().filter(|r| !r.trim().is_empty()) {
        return PathBuf::from(root.trim());
    }
    let home = home();
    if cfg!(target_os = "macos") {
        let support = home.join("Library").join("Application Support");
        let (new, old) = (support.join("studio.formai.portal"), support.join("dev.formai.portal"));
        if old.is_dir() && !new.exists() { old } else { new }
    } else if cfg!(target_os = "windows") {
        std::env::var_os("LOCALAPPDATA").filter(|b| !b.is_empty()).map(PathBuf::from).unwrap_or_else(|| home.join("AppData").join("Local")).join("FormPortal")
    } else {
        std::env::var_os("XDG_DATA_HOME").filter(|b| !b.is_empty()).map(PathBuf::from).unwrap_or_else(|| home.join(".local").join("share")).join("formportal")
    }
}

fn read_json(path: &Path) -> Option<Value> {
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}

fn chosen(value: Option<&Value>) -> Option<PathBuf> {
    value.and_then(Value::as_str).filter(|f| !f.trim().is_empty()).map(PathBuf::from)
}

pub fn apps_folder_in(root: &Path, product: &str) -> PathBuf {
    let prefs = read_json(&root.join("preferences.json"));
    let prefs = prefs.as_ref();
    chosen(prefs.and_then(|p| p.get("app_folders")).and_then(|f| f.get(product)))
        .or_else(|| chosen(prefs.and_then(|p| p.get("apps_folder"))))
        .unwrap_or_else(|| root.join("apps"))
}

pub fn apps_folder(product: &str) -> PathBuf {
    apps_folder_in(&portal_root(), product)
}

pub fn install_path_in(root: &Path, product: &str, channel: &str) -> Option<PathBuf> {
    let state = read_json(&root.join("installed.json"))?;
    state.get("installs")?.as_array()?.iter().find(|i| i.get("product").and_then(Value::as_str) == Some(product) && i.get("channel").and_then(Value::as_str) == Some(channel)).and_then(|i| chosen(i.get("current").and_then(|c| c.get("path"))))
}

pub fn install_path(product: &str, channel: &str) -> Option<PathBuf> {
    install_path_in(&portal_root(), product, channel)
}

pub fn is_portal_install_in(root: &Path, product: &str, path: &Path) -> bool {
    let folder = apps_folder_in(root, product).join(product);
    match (path.canonicalize(), folder.canonicalize()) {
        (Ok(found), Ok(owned)) => found.starts_with(owned),
        _ => path.starts_with(&folder),
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Installed {
    pub channel: &'static str,
    pub path: String,
    pub exists: bool,
    pub in_apps_folder: bool,
}

pub fn installs(product: &str) -> Vec<Installed> {
    let root = portal_root();
    CHANNELS
        .iter()
        .filter_map(|channel| {
            let path = install_path_in(&root, product, channel)?;
            Some(Installed { channel, exists: path.exists(), in_apps_folder: is_portal_install_in(&root, product, &path), path: path.display().to_string() })
        })
        .collect()
}
