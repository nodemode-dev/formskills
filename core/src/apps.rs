use serde::{Deserialize, Serialize};

const BUNDLED: &str = include_str!("../data/apps.json");
pub const APPS_FORMAT: &str = "formskills-apps";
const RENAMED: &[(&str, &str)] = &[("formslide", "formdeck")];

pub fn current_id(id: &str) -> &str {
    RENAMED.iter().find(|(was, _)| *was == id).map_or(id, |(_, now)| *now)
}

pub fn former_id(id: &str) -> Option<&'static str> {
    RENAMED.iter().find(|(_, now)| *now == id).map(|(was, _)| *was)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct App {
    pub id: String,
    pub app: String,
    pub name: String,
    pub kind: String,
    pub topic: String,
    pub licence: String,
    pub summary: String,
    pub repository: String,
    pub skills: String,
    pub state: String,
    pub released: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Source {
    pub repository: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Apps {
    pub format: String,
    pub format_version: u32,
    pub source: Source,
    pub topics: Vec<String>,
    pub apps: Vec<App>,
}

impl Apps {
    pub fn bundled() -> Result<Apps, String> {
        let apps: Apps = serde_json::from_str(BUNDLED).map_err(|e| format!("the bundled app list is not valid ({e}); regenerate it with setup/apps.py"))?;
        if apps.format != APPS_FORMAT {
            return Err(format!("the bundled app list has format {:?}, not {APPS_FORMAT:?}", apps.format));
        }
        Ok(apps)
    }

    pub fn get(&self, name: &str) -> Option<&App> {
        let name = name.trim().to_lowercase();
        let wanted = current_id(&name);
        self.apps.iter().find(|a| a.id == wanted || a.app.to_lowercase() == wanted || a.name.to_lowercase() == wanted)
    }

    pub fn describe_source(&self) -> String {
        format!("bundled list from {}", self.source.repository)
    }
}
