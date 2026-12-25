use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use serde::Deserialize;
use serde_json::{json, Value};
use tauri::{AppHandle, Emitter, Manager, Runtime, Window};

use formskills_core::agents::{self, KNOWN};
use formskills_core::places::home;
use formskills_core::providers;

pub const MENU_EVENT: &str = "formskills:menu-command";
const CLOSING_EVENT: &str = "formskills:closing";
const CLOSE_WAIT: Duration = Duration::from_secs(3);
const QUIT: &str = "shell:quit";
static CLOSE_ASK: AtomicUsize = AtomicUsize::new(0);

pub fn os() -> &'static str {
    if cfg!(target_os = "macos") {
        "macos"
    } else if cfg!(target_os = "windows") {
        "windows"
    } else {
        "linux"
    }
}

pub fn own_titlebar() -> bool {
    match os() {
        "windows" => true,
        "linux" => !providers::desktop_titlebar(),
        _ => false,
    }
}

pub fn apply<R: Runtime>(app: &AppHandle<R>) {
    if os() == "macos" {
        return;
    }
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.set_decorations(!own_titlebar());
    }
}

#[tauri::command]
pub fn window_chrome() -> Value {
    json!({ "os": os(), "own_titlebar": own_titlebar(), "desktop_titlebar": providers::desktop_titlebar(), "setting": os() == "linux" })
}

#[tauri::command]
pub fn window_titlebar_set(on: bool) -> Result<Value, String> {
    if os() != "linux" {
        return Err("only Linux offers the desktop's titlebar".into());
    }
    providers::set_desktop_titlebar(on)?;
    Ok(window_chrome())
}

#[derive(Debug, Clone, Deserialize)]
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub struct Item {
    pub menu: String,
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub accelerator: Option<String>,
    #[serde(default = "yes")]
    pub enabled: bool,
    #[serde(default)]
    pub separator: bool,
    #[serde(default)]
    pub native: Option<String>,
}

fn yes() -> bool {
    true
}

#[cfg(target_os = "macos")]
#[tauri::command]
pub fn menu_set<R: Runtime>(app: AppHandle<R>, menus: Vec<String>, items: Vec<Item>) -> Result<(), String> {
    use tauri::menu::{AboutMetadata, Menu, MenuItem, PredefinedMenuItem, Submenu};
    let e = |e: tauri::Error| e.to_string();
    let menu = Menu::new(&app).map_err(e)?;
    let name = app.package_info().name.clone();
    let about = AboutMetadata { name: Some(name.clone()), version: Some(app.package_info().version.to_string()), ..Default::default() };
    let first = Submenu::with_items(&app, &name, true, &[
        &PredefinedMenuItem::about(&app, None, Some(about)).map_err(e)?,
        &PredefinedMenuItem::separator(&app).map_err(e)?,
        &PredefinedMenuItem::services(&app, None).map_err(e)?,
        &PredefinedMenuItem::separator(&app).map_err(e)?,
        &PredefinedMenuItem::hide(&app, None).map_err(e)?,
        &PredefinedMenuItem::hide_others(&app, None).map_err(e)?,
        &PredefinedMenuItem::show_all(&app, None).map_err(e)?,
        &PredefinedMenuItem::separator(&app).map_err(e)?,
        &MenuItem::with_id(&app, QUIT, format!("Quit {name}"), true, Some("CmdOrCtrl+Q")).map_err(e)?,
    ]).map_err(e)?;
    menu.append(&first).map_err(e)?;
    for title in &menus {
        let sub = Submenu::new(&app, title, true).map_err(e)?;
        for item in items.iter().filter(|i| &i.menu == title) {
            if item.separator {
                sub.append(&PredefinedMenuItem::separator(&app).map_err(e)?).map_err(e)?;
                continue;
            }
            match item.native.as_deref() {
                Some("undo") => sub.append(&PredefinedMenuItem::undo(&app, None).map_err(e)?).map_err(e)?,
                Some("cut") => sub.append(&PredefinedMenuItem::cut(&app, None).map_err(e)?).map_err(e)?,
                Some("copy") => sub.append(&PredefinedMenuItem::copy(&app, None).map_err(e)?).map_err(e)?,
                Some("paste") => sub.append(&PredefinedMenuItem::paste(&app, None).map_err(e)?).map_err(e)?,
                Some("select-all") => sub.append(&PredefinedMenuItem::select_all(&app, None).map_err(e)?).map_err(e)?,
                Some("minimize") => sub.append(&PredefinedMenuItem::minimize(&app, None).map_err(e)?).map_err(e)?,
                Some("zoom") => sub.append(&PredefinedMenuItem::maximize(&app, None).map_err(e)?).map_err(e)?,
                Some("close") => sub.append(&PredefinedMenuItem::close_window(&app, None).map_err(e)?).map_err(e)?,
                Some("fullscreen") => sub.append(&PredefinedMenuItem::fullscreen(&app, None).map_err(e)?).map_err(e)?,
                _ => sub.append(&MenuItem::with_id(&app, &item.id, &item.label, item.enabled, item.accelerator.as_deref()).map_err(e)?).map_err(e)?,
            }
        }
        menu.append(&sub).map_err(e)?;
    }
    app.set_menu(menu).map_err(e)?;
    Ok(())
}

#[cfg(not(target_os = "macos"))]
#[tauri::command]
pub fn menu_set(menus: Vec<String>, items: Vec<Item>) {
    let _ = (menus, items);
}

pub fn forward_menu<R: Runtime>(app: &AppHandle<R>, id: &str) {
    if id == QUIT {
        match app.get_webview_window("main") {
            Some(main) => {
                let _ = main.close();
            }
            None => app.exit(0),
        }
        return;
    }
    let _ = app.emit(MENU_EVENT, id.to_string());
}

pub fn hold_close<R: Runtime>(window: &Window<R>) {
    let asked = CLOSE_ASK.fetch_add(1, Ordering::SeqCst) + 1;
    let _ = window.emit(CLOSING_EVENT, ());
    let window = window.clone();
    std::thread::spawn(move || {
        std::thread::sleep(CLOSE_WAIT);
        if CLOSE_ASK.load(Ordering::SeqCst) == asked {
            let _ = window.destroy();
        }
    });
}

#[tauri::command]
pub fn close_held() {
    CLOSE_ASK.fetch_add(1, Ordering::SeqCst);
}

#[tauri::command]
pub fn close_ready<R: Runtime>(window: Window<R>) {
    let _ = window.destroy();
}

#[tauri::command]
pub async fn agents_detect() -> Result<Vec<agents::Agent>, String> {
    tauri::async_runtime::spawn_blocking(agents::detect).await.map_err(|e| e.to_string())
}

fn folder(given: Option<String>) -> Result<PathBuf, String> {
    let dir = given.map(|g| g.trim().to_string()).filter(|g| !g.is_empty()).map(PathBuf::from).unwrap_or_else(home);
    if dir.is_dir() { Ok(dir) } else { Err(format!("{} is not a folder", dir.display())) }
}

fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}

#[cfg(target_os = "macos")]
fn in_terminal(program: &str, dir: &PathBuf) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    let script = formskills_core::places::data_dir().join("start-agent.command");
    if let Some(parent) = script.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::write(&script, format!("#!/bin/sh\ncd {} || exit 1\nexec {}\n", quoted(&dir.display().to_string()), quoted(program))).map_err(|e| e.to_string())?;
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).map_err(|e| e.to_string())?;
    std::process::Command::new("open").args(["-a", "Terminal"]).arg(&script).spawn().map(|_| ()).map_err(|e| format!("Terminal could not be opened: {e}"))
}

#[cfg(target_os = "windows")]
fn in_terminal(program: &str, dir: &PathBuf) -> Result<(), String> {
    let _ = quoted;
    std::process::Command::new("cmd").args(["/c", "start", "", "/D"]).arg(dir).args(["cmd", "/k"]).arg(program).spawn().map(|_| ()).map_err(|e| format!("a command window could not be opened: {e}"))
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn in_terminal(program: &str, dir: &PathBuf) -> Result<(), String> {
    let _ = quoted;
    const TERMINALS: [(&str, &[&str]); 8] = [
        ("x-terminal-emulator", &["-e"]),
        ("gnome-terminal", &["--"]),
        ("konsole", &["-e"]),
        ("xfce4-terminal", &["-x"]),
        ("kitty", &[]),
        ("alacritty", &["-e"]),
        ("foot", &[]),
        ("xterm", &["-e"]),
    ];
    for (terminal, lead) in TERMINALS {
        if let Some(found) = agents::on_path(terminal) {
            return std::process::Command::new(found).args(lead).arg(program).current_dir(dir).spawn().map(|_| ()).map_err(|e| format!("{terminal} could not be started: {e}"));
        }
    }
    Err("no terminal program was found (x-terminal-emulator, gnome-terminal, konsole, xfce4-terminal, kitty, alacritty, foot or xterm)".into())
}

#[tauri::command]
pub async fn agent_start(id: String, folder_path: Option<String>) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let known = KNOWN.iter().find(|k| k.id == id).ok_or_else(|| format!("there is no agent {id:?}"))?;
        let dir = folder(folder_path)?;
        let program = known.programs.iter().find_map(|p| agents::on_path(p).map(|path| (*p, path))).ok_or_else(|| known.hint.to_string())?;
        match program.0 {
            "cursor" | "antigravity" => std::process::Command::new(&program.1).arg(&dir).spawn().map(|_| ()).map_err(|e| format!("{} could not be started: {e}", known.label))?,
            _ => in_terminal(&program.1.display().to_string(), &dir)?,
        }
        Ok(format!("Started {} in {}.", known.label, dir.display()))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn providers_get() -> providers::Shown {
    providers::shown()
}

#[tauri::command]
pub fn providers_set(providers_value: Value, assistant: Value) -> Result<providers::Shown, String> {
    let list = serde_json::from_value(providers_value).map_err(|e| format!("providers: {e}"))?;
    let assistant = serde_json::from_value(assistant).map_err(|e| format!("assistant: {e}"))?;
    providers::save(list, assistant)
}

#[tauri::command]
pub async fn provider_key_set(id: String, key: String) -> Result<providers::Shown, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let found = providers::find(&id)?;
        providers::key_set(&found.key_ref, key.trim())?;
        Ok(providers::shown())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn provider_models(id: String) -> Result<Vec<providers::Model>, String> {
    tauri::async_runtime::spawn_blocking(move || providers::models(&id)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn assistant_send(provider: String, system: String, messages: Vec<providers::Message>, tools: Vec<providers::Tool>) -> Result<providers::Reply, String> {
    tauri::async_runtime::spawn_blocking(move || providers::send(&provider, &system, &messages, &tools)).await.map_err(|e| e.to_string())?
}
