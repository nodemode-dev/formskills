use std::io::Read;
use std::path::PathBuf;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

use crate::places::data_dir;

pub const SERVICE: &str = "ai.nodemode.formskills";
const FILE: &str = "settings.json";
const ANSWER_LIMIT: u64 = 8 * 1024 * 1024;
const MAX_TOKENS: u64 = 4096;

pub const PRESETS: [(&str, &str, &str); 9] = [
    ("opencode-zen", "OpenCode", "https://opencode.ai/inference/openai/v1"),
    ("opencode-go", "OpenCode Go", "https://opencode.ai/zen/go/v1"),
    ("anthropic", "Anthropic", "https://api.anthropic.com/v1"),
    ("openai", "OpenAI", "https://api.openai.com/v1"),
    ("xai", "xAI", "https://api.x.ai/v1"),
    ("google", "Google", "https://generativelanguage.googleapis.com/v1beta/openai"),
    ("openrouter", "OpenRouter", "https://openrouter.ai/api/v1"),
    ("ollama", "Ollama", "http://127.0.0.1:11434/v1"),
    ("lmstudio", "LM Studio", "http://127.0.0.1:1234/v1"),
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Provider {
    pub id: String,
    pub kind: String,
    pub name: String,
    pub base_url: String,
    #[serde(default)]
    pub model: String,
    pub key_ref: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Providers {
    pub active: String,
    pub list: Vec<Provider>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Assistant {
    #[serde(default)]
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct Shown {
    pub providers: Providers,
    pub assistant: Assistant,
    pub keys: Map<String, Value>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Model {
    pub id: String,
    pub endpoint: &'static str,
}

fn preset(id: &str, name: &str, base_url: &str) -> Provider {
    Provider { id: id.into(), kind: "preset".into(), name: name.into(), base_url: base_url.into(), model: String::new(), key_ref: format!("provider:{id}") }
}

impl Default for Providers {
    fn default() -> Self {
        Providers { active: PRESETS[0].0.to_string(), list: PRESETS.iter().map(|(id, name, url)| preset(id, name, url)).collect() }
    }
}

fn file() -> PathBuf {
    data_dir().join(FILE)
}

pub fn read_settings() -> Map<String, Value> {
    std::fs::read(file()).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()).and_then(|v| v.as_object().cloned()).unwrap_or_default()
}

pub fn write_settings(settings: &Map<String, Value>) -> Result<(), String> {
    let path = file();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let part = path.with_extension(format!("part-{}", std::process::id()));
    let body = serde_json::to_vec_pretty(&Value::Object(settings.clone())).map_err(|e| e.to_string())?;
    crate::durable::replace_file(&part, &path, &body).map_err(|e| format!("{}: {e}", path.display()))
}

fn plain_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

fn merged(stored: Option<Providers>) -> Providers {
    let mut out = Providers::default();
    let Some(stored) = stored else { return out };
    for p in &mut out.list {
        if let Some(kept) = stored.list.iter().find(|s| s.id == p.id) {
            p.model = kept.model.clone();
            if p.id == "ollama" && !kept.base_url.trim().is_empty() {
                p.base_url = kept.base_url.clone();
            }
        }
    }
    out.list.extend(stored.list.into_iter().filter(|s| s.kind == "custom" && plain_id(&s.id)).map(|mut s| {
        s.key_ref = format!("provider:{}", s.id);
        s
    }));
    if out.list.iter().any(|p| p.id == stored.active) {
        out.active = stored.active;
    }
    out
}

pub fn load() -> (Providers, Assistant) {
    let settings = read_settings();
    let providers = merged(settings.get("providers").and_then(|v| serde_json::from_value(v.clone()).ok()));
    let assistant = settings.get("assistant").and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default();
    (providers, assistant)
}

pub fn shown() -> Shown {
    let (providers, assistant) = load();
    let keys = providers.list.iter().map(|p| (p.id.clone(), Value::Bool(key_get(&p.key_ref).is_some()))).collect();
    Shown { providers, assistant, keys }
}

pub fn save(providers: Providers, assistant: Assistant) -> Result<Shown, String> {
    for p in &providers.list {
        if !plain_id(&p.id) {
            return Err(format!("{:?} is not a provider id formskills keeps", p.id));
        }
        if p.kind == "custom" && !(p.base_url.starts_with("https://") || p.base_url.starts_with("http://")) {
            return Err(format!("{}: the base URL must start with https:// or http://", p.name));
        }
    }
    let providers = merged(Some(providers));
    let mut settings = read_settings();
    settings.insert("providers".into(), serde_json::to_value(&providers).map_err(|e| e.to_string())?);
    settings.insert("assistant".into(), serde_json::to_value(&assistant).map_err(|e| e.to_string())?);
    write_settings(&settings)?;
    Ok(shown())
}

pub fn desktop_titlebar() -> bool {
    read_settings().get("window").and_then(|w| w.get("desktop_titlebar")).and_then(Value::as_bool).unwrap_or(false)
}

pub fn set_desktop_titlebar(on: bool) -> Result<bool, String> {
    let mut settings = read_settings();
    let window = settings.entry("window").or_insert_with(|| json!({}));
    if !window.is_object() {
        *window = json!({});
    }
    window["desktop_titlebar"] = Value::Bool(on);
    write_settings(&settings)?;
    Ok(on)
}

#[cfg(not(target_os = "android"))]
fn entry(key_ref: &str) -> Option<keyring::Entry> {
    keyring::Entry::new(SERVICE, key_ref).ok()
}

pub fn key_get(key_ref: &str) -> Option<String> {
    if let Ok(passed) = std::env::var("FORMSKILLS_PROVIDER_KEY") {
        let wanted = std::env::var("FORMSKILLS_PROVIDER_KEY_REF").unwrap_or_default();
        if !passed.is_empty() && (wanted.is_empty() || wanted == key_ref) {
            return Some(passed);
        }
    }
    #[cfg(not(target_os = "android"))]
    {
        entry(key_ref)?.get_password().ok().filter(|k| !k.is_empty())
    }
    #[cfg(target_os = "android")]
    {
        None
    }
}

pub fn key_set(key_ref: &str, secret: &str) -> Result<(), String> {
    #[cfg(not(target_os = "android"))]
    {
        let found = entry(key_ref).ok_or("the system keychain could not be opened")?;
        if secret.is_empty() {
            return match found.delete_credential() {
                Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
                Err(e) => Err(format!("the system keychain refused: {e}")),
            };
        }
        found.set_password(secret).map_err(|e| format!("the system keychain refused: {e}"))
    }
    #[cfg(target_os = "android")]
    {
        let _ = (key_ref, secret);
        Err("on Android the app keeps provider keys in its own encrypted store".into())
    }
}

pub fn find(id: &str) -> Result<Provider, String> {
    let (providers, _) = load();
    let wanted = if id.is_empty() { providers.active.clone() } else { id.to_string() };
    providers.list.into_iter().find(|p| p.id == wanted).ok_or_else(|| format!("there is no provider {wanted:?}"))
}

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new().timeout(Duration::from_secs(120)).build()
}

fn url(provider: &Provider, path: &str) -> String {
    let base = provider.base_url.trim_end_matches('/');
    if provider.id == "opencode-zen" {
        if let Some(root) = base.strip_suffix("/openai/v1") {
            match path {
                "/models" => return format!("{root}/v1/models"),
                "/messages" => return format!("{root}/anthropic/v1/messages"),
                _ => {}
            }
        }
    }
    format!("{base}{path}")
}

fn request(provider: &Provider, method: &str, path: &str) -> ureq::Request {
    let mut req = agent().request(method, &url(provider, path));
    let key = key_get(&provider.key_ref);
    if provider.id == "anthropic" || path == "/messages" {
        req = req.set("anthropic-version", "2023-06-01");
        if let Some(k) = &key {
            req = req.set("x-api-key", k);
        }
    } else if let Some(k) = &key {
        req = req.set("Authorization", &format!("Bearer {k}"));
    }
    req
}

fn answer(result: Result<ureq::Response, ureq::Error>, provider: &Provider) -> Result<Value, String> {
    let response = match result {
        Ok(r) => r,
        Err(ureq::Error::Status(code, r)) => {
            let mut text = String::new();
            let _ = r.into_reader().take(4096).read_to_string(&mut text);
            let said = serde_json::from_str::<Value>(&text).ok().and_then(|v| v.pointer("/error/message").and_then(Value::as_str).map(str::to_string)).unwrap_or(text);
            return Err(format!("{} answered {code}: {}", provider.name, said.trim()));
        }
        Err(e) => return Err(format!("{} could not be reached: {e}", provider.name)),
    };
    let mut body = Vec::new();
    response.into_reader().take(ANSWER_LIMIT).read_to_end(&mut body).map_err(|e| e.to_string())?;
    serde_json::from_slice(&body).map_err(|e| format!("{} sent an answer that is not JSON ({e})", provider.name))
}

fn says_anthropic(entry: &Value) -> bool {
    entry.as_object().is_some_and(|o| o.iter().any(|(k, v)| k != "id" && v.as_str().is_some_and(|s| s.to_ascii_lowercase().contains("anthropic"))))
}

fn endpoint_for(provider: &Provider, model: &str, anthropic: bool) -> &'static str {
    if provider.id == "anthropic" {
        "messages"
    } else if provider.id == "opencode-zen" && model.starts_with("gpt-") {
        "responses"
    } else if provider.id == "opencode-zen" && anthropic {
        "messages"
    } else {
        "chat"
    }
}

pub fn models(id: &str) -> Result<Vec<Model>, String> {
    let provider = find(id)?;
    let listed = answer(request(&provider, "GET", "/models").call(), &provider)?;
    let entries = listed.get("data").or_else(|| listed.get("models")).and_then(Value::as_array).cloned().unwrap_or_default();
    let mut found: Vec<Model> = entries
        .iter()
        .filter_map(|e| {
            let id = e.get("id").and_then(Value::as_str)?.to_string();
            Some(Model { endpoint: endpoint_for(&provider, &id, says_anthropic(e)), id })
        })
        .collect();
    found.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(found)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Call {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub arguments: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub role: String,
    #[serde(default)]
    pub content: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tool_calls: Vec<Call>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tool {
    pub name: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Reply {
    pub provider: String,
    pub model: String,
    pub endpoint: &'static str,
    pub message: Message,
}

fn empty_object() -> Value {
    json!({"type": "object", "properties": {}})
}

fn chat_body(model: &str, system: &str, messages: &[Message], tools: &[Tool]) -> Value {
    let mut out = vec![json!({"role": "system", "content": system})];
    for m in messages {
        match m.role.as_str() {
            "tool" => out.push(json!({"role": "tool", "tool_call_id": m.tool_call_id.clone().unwrap_or_default(), "content": m.content})),
            "assistant" if !m.tool_calls.is_empty() => out.push(json!({
                "role": "assistant",
                "content": m.content,
                "tool_calls": m.tool_calls.iter().map(|c| json!({"id": c.id, "type": "function", "function": {"name": c.name, "arguments": if c.arguments.is_empty() { "{}" } else { &c.arguments }}})).collect::<Vec<_>>(),
            })),
            role => out.push(json!({"role": role, "content": m.content})),
        }
    }
    let mut body = json!({"model": model, "messages": out});
    if !tools.is_empty() {
        body["tools"] = tools.iter().map(|t| json!({"type": "function", "function": {"name": t.name, "description": t.description, "parameters": empty_object()}})).collect();
    }
    body
}

fn chat_reply(answer: &Value) -> Message {
    let m = answer.pointer("/choices/0/message").cloned().unwrap_or_default();
    let calls = m.get("tool_calls").and_then(Value::as_array).cloned().unwrap_or_default();
    Message {
        role: "assistant".into(),
        content: m.get("content").and_then(Value::as_str).unwrap_or_default().to_string(),
        tool_calls: calls.iter().map(|c| Call { id: c.get("id").and_then(Value::as_str).unwrap_or_default().into(), name: c.pointer("/function/name").and_then(Value::as_str).unwrap_or_default().into(), arguments: c.pointer("/function/arguments").and_then(Value::as_str).unwrap_or("{}").into() }).collect(),
        tool_call_id: None,
    }
}

fn messages_body(model: &str, system: &str, messages: &[Message], tools: &[Tool]) -> Value {
    let mut out: Vec<Value> = Vec::new();
    for m in messages {
        let block = match m.role.as_str() {
            "tool" => json!({"role": "user", "content": [{"type": "tool_result", "tool_use_id": m.tool_call_id.clone().unwrap_or_default(), "content": m.content}]}),
            "assistant" if !m.tool_calls.is_empty() => {
                let mut content: Vec<Value> = Vec::new();
                if !m.content.is_empty() {
                    content.push(json!({"type": "text", "text": m.content}));
                }
                content.extend(m.tool_calls.iter().map(|c| json!({"type": "tool_use", "id": c.id, "name": c.name, "input": serde_json::from_str::<Value>(&c.arguments).unwrap_or_else(|_| json!({}))})));
                json!({"role": "assistant", "content": content})
            }
            role => json!({"role": role, "content": m.content}),
        };
        let same_user = block["role"] == "user" && out.last().is_some_and(|l| l["role"] == "user" && l["content"].is_array() && block["content"].is_array());
        if same_user {
            let extra = block["content"].as_array().cloned().unwrap_or_default();
            if let Some(list) = out.last_mut().and_then(|l| l["content"].as_array_mut()) {
                list.extend(extra);
            }
        } else {
            out.push(block);
        }
    }
    let mut body = json!({"model": model, "max_tokens": MAX_TOKENS, "system": system, "messages": out});
    if !tools.is_empty() {
        body["tools"] = tools.iter().map(|t| json!({"name": t.name, "description": t.description, "input_schema": empty_object()})).collect();
    }
    body
}

fn messages_reply(answer: &Value) -> Message {
    let blocks = answer.get("content").and_then(Value::as_array).cloned().unwrap_or_default();
    Message {
        role: "assistant".into(),
        content: blocks.iter().filter(|b| b["type"] == "text").filter_map(|b| b["text"].as_str()).collect::<Vec<_>>().join("\n"),
        tool_calls: blocks.iter().filter(|b| b["type"] == "tool_use").map(|b| Call { id: b["id"].as_str().unwrap_or_default().into(), name: b["name"].as_str().unwrap_or_default().into(), arguments: b.get("input").map(Value::to_string).unwrap_or_else(|| "{}".into()) }).collect(),
        tool_call_id: None,
    }
}

fn responses_body(model: &str, system: &str, messages: &[Message], tools: &[Tool]) -> Value {
    let mut input: Vec<Value> = Vec::new();
    for m in messages {
        match m.role.as_str() {
            "tool" => input.push(json!({"type": "function_call_output", "call_id": m.tool_call_id.clone().unwrap_or_default(), "output": m.content})),
            "assistant" => {
                if !m.content.is_empty() {
                    input.push(json!({"role": "assistant", "content": m.content}));
                }
                input.extend(m.tool_calls.iter().map(|c| json!({"type": "function_call", "call_id": c.id, "name": c.name, "arguments": if c.arguments.is_empty() { "{}" } else { &c.arguments }})));
            }
            role => input.push(json!({"role": role, "content": m.content})),
        }
    }
    let mut body = json!({"model": model, "instructions": system, "input": input});
    if !tools.is_empty() {
        body["tools"] = tools.iter().map(|t| json!({"type": "function", "name": t.name, "description": t.description, "parameters": empty_object()})).collect();
    }
    body
}

fn responses_reply(answer: &Value) -> Message {
    let items = answer.get("output").and_then(Value::as_array).cloned().unwrap_or_default();
    let text: Vec<String> = items.iter().filter(|i| i["type"] == "message").flat_map(|i| i["content"].as_array().cloned().unwrap_or_default()).filter_map(|c| c["text"].as_str().map(str::to_string)).collect();
    Message {
        role: "assistant".into(),
        content: text.join("\n"),
        tool_calls: items.iter().filter(|i| i["type"] == "function_call").map(|i| Call { id: i["call_id"].as_str().unwrap_or_default().into(), name: i["name"].as_str().unwrap_or_default().into(), arguments: i["arguments"].as_str().unwrap_or("{}").into() }).collect(),
        tool_call_id: None,
    }
}

pub fn send(id: &str, system: &str, messages: &[Message], tools: &[Tool]) -> Result<Reply, String> {
    let provider = find(id)?;
    let model = provider.model.trim().to_string();
    if model.is_empty() {
        return Err(format!("choose a model for {} in Settings first", provider.name));
    }
    let anthropic = provider.id == "opencode-zen" && models(&provider.id).ok().is_some_and(|all| all.iter().any(|m| m.id == model && m.endpoint == "messages"));
    let endpoint = endpoint_for(&provider, &model, anthropic);
    let post = |path: &str, body: Value| answer(request(&provider, "POST", path).set("Content-Type", "application/json").send_string(&body.to_string()), &provider);
    let message = match endpoint {
        "messages" => messages_reply(&post("/messages", messages_body(&model, system, messages, tools))?),
        "responses" => responses_reply(&post("/responses", responses_body(&model, system, messages, tools))?),
        _ => chat_reply(&post("/chat/completions", chat_body(&model, system, messages, tools))?),
    };
    Ok(Reply { provider: provider.id, model, endpoint, message })
}
