mod browser_menu;
mod chrome;
#[cfg(target_os = "linux")]
mod desktop_entry;
mod extensions;
mod notices;
mod reveal;
mod ui_scale;

use std::process::ExitCode;
use std::sync::{Arc, Mutex};

use tauri::Manager;

use formskills_core::check::{self, Report};
use formskills_core::edits::{self, Edit};
use formskills_core::search::{self, Hit};
use formskills_core::skills::Skill;
use formskills_core::{install, own, pins};
use formskills_core::library::{self, AppSkills, FileText, Library};
use formskills_core::pack::{self, Saved};
use formskills_core::Apps;

#[derive(Default, Clone)]
struct Shown(Arc<Mutex<Option<Library>>>);

fn read(refresh: bool, shown: Shown) -> Result<Library, String> {
    let apps = Apps::bundled()?;
    let found = library::load(&apps, None, refresh);
    if let Ok(mut slot) = shown.0.lock() {
        *slot = Some(found.clone());
    }
    Ok(found)
}

fn entry(shown: &Shown, app: &str) -> Result<AppSkills, String> {
    let slot = shown.0.lock().map_err(|_| "the library is busy".to_string())?;
    let found = slot.as_ref().ok_or("the skills have not been read yet")?;
    found.apps.iter().find(|a| a.id == app).cloned().ok_or_else(|| format!("{app} is not in the library"))
}

#[tauri::command]
async fn library(shown: tauri::State<'_, Shown>) -> Result<Library, String> {
    let shown = shown.inner().clone();
    tauri::async_runtime::spawn_blocking(move || read(false, shown)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn refresh(shown: tauri::State<'_, Shown>) -> Result<Library, String> {
    let shown = shown.inner().clone();
    tauri::async_runtime::spawn_blocking(move || read(true, shown)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn read_file(app: String, path: String, shown: tauri::State<'_, Shown>) -> Result<FileText, String> {
    let found = entry(shown.inner(), &app)?;
    let root = found.root.ok_or("this app has no skills here")?;
    tauri::async_runtime::spawn_blocking(move || library::read_text(&root, &path)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn download(app: String, skill: Option<String>, shown: tauri::State<'_, Shown>) -> Result<Saved, String> {
    let found = entry(shown.inner(), &app)?;
    let apps = Apps::bundled()?;
    let name = apps.get(&app).map(|a| a.app.clone()).unwrap_or(app);
    tauri::async_runtime::spawn_blocking(move || pack::archive(&found, &name, skill.as_deref(), None)).await.map_err(|e| e.to_string())?
}

fn original(shown: &Shown, app: &str) -> Option<AppSkills> {
    entry(shown, app).ok()
}

fn library_apps(shown: &Shown) -> Option<Vec<AppSkills>> {
    shown.0.lock().ok()?.as_ref().map(|l| l.apps.clone())
}

#[tauri::command]
async fn edits(shown: tauri::State<'_, Shown>) -> Result<Vec<Edit>, String> {
    let apps = library_apps(shown.inner());
    tauri::async_runtime::spawn_blocking(move || edits::list(apps.as_deref())).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn edit_start(app: String, skill: String, shown: tauri::State<'_, Shown>) -> Result<Edit, String> {
    let found = entry(shown.inner(), &app)?;
    tauri::async_runtime::spawn_blocking(move || edits::start(&found, &skill)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn edit_read(app: String, skill: String, path: String) -> Result<FileText, String> {
    tauri::async_runtime::spawn_blocking(move || edits::read(&app, &skill, &path)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn edit_write(app: String, skill: String, path: String, text: String, shown: tauri::State<'_, Shown>) -> Result<Edit, String> {
    let found = original(shown.inner(), &app);
    tauri::async_runtime::spawn_blocking(move || edits::write(&app, &skill, &path, &text, found.as_ref())).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn edit_seen(app: String, skill: String, shown: tauri::State<'_, Shown>) -> Result<Edit, String> {
    let found = entry(shown.inner(), &app)?;
    tauri::async_runtime::spawn_blocking(move || edits::acknowledge(&app, &skill, &found)).await.map_err(|e| e.to_string())?
}

fn read_one(app: String, refresh: bool, shown: Shown) -> Result<Library, String> {
    let apps = Apps::bundled()?;
    let one = library::load(&apps, Some(&app), refresh).apps.into_iter().next().ok_or_else(|| format!("{app} ships no skills"))?;
    let mut slot = shown.0.lock().map_err(|_| "the library is busy".to_string())?;
    let found = slot.as_mut().ok_or("the skills have not been read yet")?;
    match found.apps.iter_mut().find(|a| a.id == one.id) {
        Some(place) => *place = one,
        None => found.apps.push(one),
    }
    Ok(found.clone())
}

#[tauri::command]
async fn refresh_app(app: String, shown: tauri::State<'_, Shown>) -> Result<Library, String> {
    let shown = shown.inner().clone();
    tauri::async_runtime::spawn_blocking(move || read_one(app, true, shown)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn pin(app: String, version: Option<String>, shown: tauri::State<'_, Shown>) -> Result<Library, String> {
    let current = entry(shown.inner(), &app)?;
    if let Some(v) = &version {
        if !current.releases.iter().any(|r| r == v) {
            return Err(format!("the catalogue lists no release {v} with skills for this app"));
        }
    }
    pins::set(&app, version.as_deref())?;
    let shown = shown.inner().clone();
    tauri::async_runtime::spawn_blocking(move || read_one(app, false, shown)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn install_skills(app: String, skill: Option<String>, copy: bool, agents: Vec<String>, project: Option<String>, force: bool, shown: tauri::State<'_, Shown>) -> Result<Vec<install::Outcome>, String> {
    let apps = library_apps(shown.inner()).unwrap_or_default();
    tauri::async_runtime::spawn_blocking(move || install::install_many(&apps, &app, skill.as_deref(), copy, &agents, project.as_deref(), force)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
fn installed(shown: tauri::State<'_, Shown>) -> Vec<install::State> {
    let apps = library_apps(shown.inner());
    install::list(apps.as_deref())
}

#[tauri::command]
async fn install_update(agent: String, project: Option<String>, skill: String, shown: tauri::State<'_, Shown>) -> Result<install::State, String> {
    let apps = library_apps(shown.inner()).unwrap_or_default();
    tauri::async_runtime::spawn_blocking(move || install::update(&apps, &install::Target::new(&agent, project.as_deref())?, &skill)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn install_remove(agent: String, project: Option<String>, skill: String, force: bool) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || install::uninstall(&install::Target::recorded(&agent, project.as_deref())?, &skill, force)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
fn own_list() -> Vec<Skill> {
    own::list()
}

#[tauri::command]
fn own_new(name: String, description: String) -> Result<Edit, String> {
    own::create(name.trim(), &description)
}

#[tauri::command]
async fn search(query: String, shown: tauri::State<'_, Shown>) -> Result<Vec<Hit>, String> {
    let apps = library_apps(shown.inner()).ok_or("the skills have not been read yet")?;
    tauri::async_runtime::spawn_blocking(move || search::search(&apps, &query)).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn check_skill(app: String, skill: String, shown: tauri::State<'_, Shown>) -> Result<Report, String> {
    let found = entry(shown.inner(), &app)?;
    let root = found.root.ok_or("this app has no skills here")?;
    if !found.skills.iter().any(|s| s.folder == skill) {
        return Err(format!("{app} has no skill {skill:?}"));
    }
    tauri::async_runtime::spawn_blocking(move || check::validate(&root.join(&skill), &skill)).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn edit_check(app: String, skill: String) -> Result<Report, String> {
    tauri::async_runtime::spawn_blocking(move || edits::validate(&app, &skill)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn edit_discard(app: String, skill: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || edits::discard(&app, &skill)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn edit_download(app: String, skill: String) -> Result<Saved, String> {
    tauri::async_runtime::spawn_blocking(move || edits::download(&app, &skill, None)).await.map_err(|e| e.to_string())?
}

#[cfg(target_os = "linux")]
const DESKTOP: desktop_entry::Spec = desktop_entry::Spec {
    id: "ai.nodemode.formskills",
    name: "FormSkills",
    comment: "The FormAI apps' released skills: read them, download them, keep your own edits",
    categories: "Development;Utility;",
};

#[cfg(target_os = "linux")]
#[tauri::command]
fn desktop_entry_status(app: tauri::AppHandle, state: tauri::State<'_, desktop_entry::DesktopEntry>) -> serde_json::Value {
    serde_json::json!(desktop_entry::status(&app, &state, &DESKTOP))
}

#[cfg(target_os = "linux")]
#[tauri::command]
fn desktop_entry_set(app: tauri::AppHandle, state: tauri::State<'_, desktop_entry::DesktopEntry>, on: bool) -> Result<serde_json::Value, String> {
    desktop_entry::set_enabled(&app, &DESKTOP, on)?;
    Ok(serde_json::json!(desktop_entry::status(&app, &state, &DESKTOP)))
}

#[cfg(not(target_os = "linux"))]
#[tauri::command]
fn desktop_entry_status() -> serde_json::Value {
    serde_json::json!({ "outcome": "none", "appimage": false, "enabled": false, "path": "" })
}

#[cfg(not(target_os = "linux"))]
#[tauri::command]
fn desktop_entry_set(on: bool) -> serde_json::Value {
    let _ = on;
    desktop_entry_status()
}

pub fn run() -> ExitCode {
    reveal::mark_launch();
    if let Err(e) = Apps::bundled() {
        eprintln!("formskills: {e}");
        return ExitCode::FAILURE;
    }
    let builder = tauri::Builder::default().register_asynchronous_uri_scheme_protocol(extensions::SCHEME, |_ctx, request, responder| {
        std::thread::spawn(move || responder.respond(extensions::serve(request)));
    });
    let builder = builder.on_page_load(|webview, _| {
        if webview.label() != "splash" {
            ui_scale::apply(webview);
        }
    });
    let builder = builder.plugin(tauri::plugin::Builder::<_, ()>::new("browser-menu").js_init_script_on_all_frames(browser_menu::FRAMES).build());
    let builder = builder.on_window_event(|window, event| {
        if window.label() == "main" {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                chrome::hold_close(window);
            }
        }
    });
    match builder.manage(Shown::default()).setup(|app| {
        let handle = app.handle().clone();
        #[cfg(target_os = "linux")]
        {
            app.manage(desktop_entry::DesktopEntry::default());
            desktop_entry::sync(&handle, &DESKTOP);
        }
        reveal::round_splash(&handle);
        chrome::apply(&handle);
        if let Some(main) = handle.get_webview_window("main") {
            if reveal::BUILD_VISIBLE {
                let _ = main.show();
            }
            reveal::conceal(&main);
        }
        Ok(())
    }).on_menu_event(|app, event| chrome::forward_menu(app, event.id().as_ref())).invoke_handler(tauri::generate_handler![chrome::window_chrome, chrome::window_titlebar_set, chrome::menu_set, chrome::agents_detect, chrome::agent_start, chrome::providers_get, chrome::providers_set, chrome::provider_key_set, chrome::provider_models, chrome::assistant_send, chrome::close_ready, chrome::close_held, reveal::app_ready, library, refresh, read_file, download, edits, edit_start, edit_read, edit_write, edit_seen, edit_discard, edit_download, search, check_skill, edit_check, refresh_app, pin, own_list, own_new, install_skills, installed, install_update, install_remove, extensions::extensions_list, extensions::extensions_stamp, extensions::extension_requests, extensions::extension_answer, extensions::extension_save, extensions::open_portal, notices::notices, ui_scale::ui_scale_get, ui_scale::ui_scale_set, desktop_entry_status, desktop_entry_set]).run(tauri::generate_context!()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("formskills: the window could not start: {e}");
            ExitCode::FAILURE
        }
    }
}
