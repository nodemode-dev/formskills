use std::collections::BTreeMap;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use ring::aead::{Aad, LessSafeKey, Nonce, UnboundKey, AES_256_GCM, NONCE_LEN};
use serde::{Deserialize, Serialize};

use crate::places::{data_dir, home};

pub const SERVICE: &str = "ai.nodemode.formskills";
const MAGIC: &[u8] = b"FSS1";
const AAD: &[u8] = b"form-secrets:formskills";
const KEY_BYTES: usize = 32;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Known {
    #[serde(default)]
    pub last4: String,
}

static HELD: Mutex<BTreeMap<String, String>> = Mutex::new(BTreeMap::new());

#[cfg(not(target_os = "android"))]
fn chain_get(name: &str) -> Result<Option<String>, String> {
    match keyring::Entry::new(SERVICE, name).and_then(|e| e.get_password()) {
        Ok(k) => Ok(Some(k).filter(|k| !k.is_empty())),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(e) => Err(format!("the system keychain did not answer: {e}")),
    }
}

#[cfg(not(target_os = "android"))]
fn chain_set(name: &str, value: &str) -> bool {
    keyring::Entry::new(SERVICE, name).and_then(|e| e.set_password(value)).is_ok() && chain_get(name).ok().flatten().as_deref() == Some(value)
}

#[cfg(not(target_os = "android"))]
fn chain_remove(name: &str) -> Result<(), String> {
    match keyring::Entry::new(SERVICE, name).and_then(|e| e.delete_credential()) {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(format!("the system keychain refused: {e}")),
    }
}

#[cfg(target_os = "android")]
fn chain_get(_name: &str) -> Result<Option<String>, String> {
    Err("on Android the app keeps provider keys in its own encrypted store".into())
}

#[cfg(target_os = "android")]
fn chain_set(_name: &str, _value: &str) -> bool {
    false
}

#[cfg(target_os = "android")]
fn chain_remove(_name: &str) -> Result<(), String> {
    Ok(())
}

fn config_dir() -> PathBuf {
    let set = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    if cfg!(target_os = "windows") {
        set("APPDATA").unwrap_or_else(|| home().join("AppData").join("Roaming")).join("formskills-keys")
    } else if cfg!(target_os = "macos") {
        home().join("Library").join("Application Support").join("formskills-keys")
    } else {
        set("XDG_CONFIG_HOME").unwrap_or_else(|| home().join(".config")).join("formskills")
    }
}

fn sealed_path() -> PathBuf {
    data_dir().join("secrets.sealed")
}

fn known_path() -> PathBuf {
    data_dir().join("keys.json")
}

fn key_path() -> PathBuf {
    config_dir().join("secrets.key")
}

#[cfg(unix)]
fn private_dir(dir: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let _ = std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700));
}

#[cfg(not(unix))]
fn private_dir(_dir: &Path) {}

fn create(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

fn replace(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let said = |e: std::io::Error| format!("{}: {e}", path.display());
    std::fs::create_dir_all(data_dir()).map_err(said)?;
    let part = path.with_extension(format!("part-{}", std::process::id()));
    let _ = std::fs::remove_file(&part);
    create(&part, bytes).and_then(|()| std::fs::rename(&part, path)).map_err(|e| {
        let _ = std::fs::remove_file(&part);
        said(e)
    })
}

fn random<const N: usize>() -> Result<[u8; N], String> {
    let mut out = [0u8; N];
    getrandom::getrandom(&mut out).map_err(|e| format!("the system gave no random bytes: {e}"))?;
    Ok(out)
}

fn sealing_key(make: bool) -> Result<LessSafeKey, String> {
    let path = key_path();
    if make && !path.exists() {
        if sealed_path().exists() {
            return Err(format!("the key file {} is missing, so {} cannot be opened; restore it, or remove that file to start over", path.display(), sealed_path().display()));
        }
        let same = |a: &Path, b: &Path| a.canonicalize().unwrap_or_else(|_| a.to_path_buf()) == b.canonicalize().unwrap_or_else(|_| b.to_path_buf());
        if same(&config_dir(), &data_dir()) {
            return Err(format!("{} is both the data folder and the key's folder; the sealing key must be kept apart", config_dir().display()));
        }
        std::fs::create_dir_all(config_dir()).map_err(|e| format!("{}: {e}", config_dir().display()))?;
        private_dir(&config_dir());
        match create(&path, &random::<KEY_BYTES>()?) {
            Err(e) if e.kind() != ErrorKind::AlreadyExists => return Err(format!("{}: {e}", path.display())),
            _ => {}
        }
    }
    let raw = std::fs::read(&path).map_err(|e| format!("the key file {} cannot be read: {e}", path.display()))?;
    UnboundKey::new(&AES_256_GCM, &raw).map(LessSafeKey::new).map_err(|_| format!("the key file {} is not a {KEY_BYTES}-byte key; it was left as it is", path.display()))
}

fn sealed_read() -> Result<BTreeMap<String, String>, String> {
    let blob = match std::fs::read(sealed_path()) {
        Ok(blob) => blob,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(BTreeMap::new()),
        Err(e) => return Err(format!("{}: {e}", sealed_path().display())),
    };
    let shut = || format!("{} does not open with its key; nothing was changed", sealed_path().display());
    let body = blob.strip_prefix(MAGIC).filter(|b| b.len() > NONCE_LEN).ok_or_else(shut)?;
    let (nonce, sealed) = body.split_at(NONCE_LEN);
    let nonce = Nonce::try_assume_unique_for_key(nonce).map_err(|_| shut())?;
    let mut sealed = sealed.to_vec();
    let plain = sealing_key(false)?.open_in_place(nonce, Aad::from(AAD), &mut sealed).map_err(|_| shut())?;
    serde_json::from_slice(plain).map_err(|_| shut())
}

fn sealed_change(name: &str, value: Option<&str>) -> Result<(), String> {
    let mut all = sealed_read()?;
    match value {
        Some(v) => {
            all.insert(name.into(), v.into());
        }
        None if all.remove(name).is_none() => return Ok(()),
        None => {}
    }
    if all.is_empty() {
        std::fs::remove_file(sealed_path()).map_err(|e| format!("{}: {e}", sealed_path().display()))?;
        if std::fs::remove_file(key_path()).is_ok() {
            let _ = std::fs::remove_dir(config_dir());
        }
        return Ok(());
    }
    let key = sealing_key(true)?;
    let nonce = random::<NONCE_LEN>()?;
    let mut sealed = serde_json::to_vec(&all).map_err(|e| e.to_string())?;
    key.seal_in_place_append_tag(Nonce::assume_unique_for_key(nonce), Aad::from(AAD), &mut sealed).map_err(|_| "the key could not be sealed".to_string())?;
    replace(&sealed_path(), &[MAGIC, &nonce, &sealed].concat())
}

fn known_read() -> Option<BTreeMap<String, Known>> {
    serde_json::from_slice(&std::fs::read(known_path()).ok()?).ok()
}

fn known_write(known: &BTreeMap<String, Known>) -> Result<(), String> {
    replace(&known_path(), &serde_json::to_vec(known).map_err(|e| e.to_string())?)
}

fn last4(value: &str) -> String {
    let count = value.chars().count();
    if count < 8 {
        return String::new();
    }
    value.chars().skip(count - 4).collect()
}

fn note(name: &str, value: Option<&str>) {
    let mut held = HELD.lock().unwrap_or_else(|e| e.into_inner());
    match value {
        Some(v) => held.insert(name.into(), v.into()),
        None => held.remove(name),
    };
    let Some(mut known) = known_read() else { return };
    let next = value.map(|v| Known { last4: last4(v) });
    if known.get(name) == next.as_ref() {
        return;
    }
    match next {
        Some(k) => known.insert(name.into(), k),
        None => known.remove(name),
    };
    let _ = known_write(&known);
}

fn read(name: &str) -> Result<Option<String>, String> {
    let chain = chain_get(name);
    if let Ok(Some(value)) = chain {
        return Ok(Some(value));
    }
    let kept = sealed_read()?.remove(name);
    match (kept, chain) {
        (Some(value), Ok(_)) => {
            if chain_set(name, &value) {
                let _ = sealed_change(name, None);
            }
            Ok(Some(value))
        }
        (Some(value), Err(_)) => Ok(Some(value)),
        (None, Ok(_)) => Ok(None),
        (None, Err(e)) => Err(e),
    }
}

/// Which of these keys are saved, from keys.json. FormSkills before 0.17.0 kept no list, so the first call reads each name once; while the keychain does not answer, no list is written and the next call asks again.
pub fn known(names: &[String]) -> BTreeMap<String, Known> {
    if let Some(known) = known_read() {
        return known;
    }
    let mut found: BTreeMap<String, String> = sealed_read().unwrap_or_default();
    let mut answered = true;
    for name in names {
        match chain_get(name) {
            Ok(Some(value)) => {
                found.insert(name.clone(), value);
            }
            Ok(None) => {}
            Err(_) => {
                answered = false;
                break;
            }
        }
    }
    let known: BTreeMap<String, Known> = found.iter().map(|(name, value)| (name.clone(), Known { last4: last4(value) })).collect();
    if answered {
        let _ = known_write(&known);
    }
    HELD.lock().unwrap_or_else(|e| e.into_inner()).extend(found);
    known
}

pub fn get(name: &str) -> Option<String> {
    let held = HELD.lock().unwrap_or_else(|e| e.into_inner()).get(name).cloned();
    if let Some(value) = held {
        if known_read().is_none_or(|k| k.get(name).is_some_and(|k| k.last4 == last4(&value))) {
            return Some(value);
        }
    }
    match read(name) {
        Ok(value) => {
            note(name, value.as_deref());
            value
        }
        Err(_) => None,
    }
}

pub fn set(name: &str, value: &str) -> Result<(), String> {
    if cfg!(target_os = "android") {
        return Err("on Android the app keeps provider keys in its own encrypted store".into());
    }
    if value.is_empty() {
        let sealed = sealed_read()?.contains_key(name);
        let gone = chain_remove(name);
        if sealed {
            sealed_change(name, None)?;
        } else {
            gone?;
        }
        note(name, None);
        return Ok(());
    }
    if chain_set(name, value) {
        let _ = sealed_change(name, None);
    } else {
        sealed_change(name, Some(value))?;
        if sealed_read()?.get(name).map(String::as_str) != Some(value) {
            return Err(format!("{} did not keep the key", sealed_path().display()));
        }
    }
    note(name, Some(value));
    Ok(())
}

pub fn in_file() -> bool {
    sealed_path().exists()
}
