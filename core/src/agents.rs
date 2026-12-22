use std::path::PathBuf;
use std::time::Duration;

use serde::Serialize;

use crate::providers;

pub struct Known {
    pub id: &'static str,
    pub label: &'static str,
    pub programs: &'static [&'static str],
    pub hint: &'static str,
}

pub const KNOWN: [Known; 7] = [
    Known { id: "claude-code", label: "Claude Code", programs: &["claude"], hint: "Install Claude Code (npm install -g @anthropic-ai/claude-code), then reopen this menu." },
    Known { id: "codex", label: "Codex", programs: &["codex"], hint: "Install Codex (npm install -g @openai/codex), then reopen this menu." },
    Known { id: "opencode", label: "OpenCode", programs: &["opencode"], hint: "Install OpenCode (npm install -g opencode-ai, or the installer on opencode.ai), then reopen this menu." },
    Known { id: "grok-build", label: "Grok Build", programs: &["grok"], hint: "Install xAI's Grok Build so its grok command is on your PATH, then reopen this menu." },
    Known { id: "cursor", label: "Cursor", programs: &["cursor", "cursor-agent"], hint: "Install Cursor from cursor.com and its cursor or cursor-agent command, then reopen this menu." },
    Known { id: "antigravity", label: "Antigravity", programs: &["antigravity"], hint: "Install Google Antigravity so its antigravity command is on your PATH, then reopen this menu." },
    Known { id: "ollama", label: "Ollama", programs: &["ollama"], hint: "Install Ollama from ollama.com, or set the Ollama provider's address in Preferences to a server that runs it." },
];

#[derive(Debug, Clone, Serialize)]
pub struct Agent {
    pub id: &'static str,
    pub label: &'static str,
    pub found: bool,
    pub program: Option<String>,
    pub how: &'static str,
    pub hint: &'static str,
}

pub fn on_path(program: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    let endings: Vec<String> = if cfg!(target_os = "windows") {
        std::env::var("PATHEXT").unwrap_or_else(|_| ".COM;.EXE;.BAT;.CMD".into()).split(';').map(|e| e.to_ascii_lowercase()).chain([String::new()]).collect()
    } else {
        vec![String::new()]
    };
    for dir in std::env::split_paths(&path) {
        for ending in &endings {
            let candidate = dir.join(format!("{program}{ending}"));
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

pub fn ollama_answers() -> bool {
    let Ok(provider) = providers::find("ollama") else { return false };
    let base = provider.base_url.trim_end_matches('/').trim_end_matches("/v1").to_string();
    ureq::AgentBuilder::new().timeout(Duration::from_millis(800)).build().get(&format!("{base}/api/tags")).call().is_ok()
}

pub fn detect() -> Vec<Agent> {
    KNOWN
        .iter()
        .map(|k| {
            let program = k.programs.iter().find_map(|p| on_path(p));
            let (found, how) = match (&program, k.id) {
                (Some(_), _) => (true, "path"),
                (None, "ollama") if ollama_answers() => (true, "server"),
                _ => (false, ""),
            };
            Agent { id: k.id, label: k.label, found, program: program.map(|p| p.display().to_string()), how, hint: k.hint }
        })
        .collect()
}
