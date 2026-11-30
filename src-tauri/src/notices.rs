use std::io::Read;
use std::path::PathBuf;

use tauri::Manager;

const NAME: &str = "THIRD-PARTY-NOTICES.txt";
const CAP: u64 = 16 * 1024 * 1024;

fn located(app: &tauri::AppHandle) -> Option<PathBuf> {
    let bundled = app.path().resource_dir().ok().map(|dir| dir.join(NAME)).filter(|p| p.is_file());
    bundled.or_else(|| {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join(NAME);
        (cfg!(debug_assertions) && repo.is_file()).then_some(repo)
    })
}

#[tauri::command]
pub async fn notices(app: tauri::AppHandle) -> Result<String, String> {
    let path = located(&app).ok_or("The third-party notices are not in this build")?;
    tauri::async_runtime::spawn_blocking(move || {
        let mut text = String::new();
        std::fs::File::open(&path)
            .and_then(|f| f.take(CAP + 1).read_to_string(&mut text))
            .map_err(|e| format!("The third-party notices could not be read: {e}"))?;
        if text.len() as u64 > CAP {
            return Err("The third-party notices file is larger than expected".to_string());
        }
        Ok(text)
    })
    .await
    .map_err(|e| e.to_string())?
}
