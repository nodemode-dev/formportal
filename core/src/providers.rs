use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::error::{CoreError, Result};
use crate::keys::{self, Slot};

const KEYCHAIN_SERVICE: &str = "FormPortal model providers";
const ANTHROPIC_VERSION: &str = "2023-06-01";
const MAX_TOKENS: u64 = 2048;

pub struct Preset {
    pub id: &'static str,
    pub name: &'static str,
    pub base_url: &'static str,
    pub local: bool,
}

pub const PRESETS: [Preset; 9] = [
    Preset { id: "opencode-zen", name: "OpenCode", base_url: "https://opencode.ai/inference/openai/v1", local: false },
    Preset { id: "opencode-go", name: "OpenCode Go", base_url: "https://opencode.ai/zen/go/v1", local: false },
    Preset { id: "anthropic", name: "Anthropic", base_url: "https://api.anthropic.com/v1", local: false },
    Preset { id: "openai", name: "OpenAI", base_url: "https://api.openai.com/v1", local: false },
    Preset { id: "xai", name: "xAI", base_url: "https://api.x.ai/v1", local: false },
    Preset { id: "google", name: "Google", base_url: "https://generativelanguage.googleapis.com/v1beta/openai", local: false },
    Preset { id: "openrouter", name: "OpenRouter", base_url: "https://openrouter.ai/api/v1", local: false },
    Preset { id: "ollama", name: "Ollama", base_url: "http://127.0.0.1:11434/v1", local: true },
    Preset { id: "lmstudio", name: "LM Studio", base_url: "http://127.0.0.1:1234/v1", local: true },
];

pub fn preset(id: &str) -> Option<&'static Preset> {
    PRESETS.iter().find(|p| p.id == id)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Provider {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub base_url: String,
    #[serde(default)]
    pub model: String,
    #[serde(default)]
    pub key_ref: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Providers {
    #[serde(default)]
    pub active: String,
    #[serde(default, deserialize_with = "crate::prefs::lenient_list")]
    pub list: Vec<Provider>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Assistant {
    #[serde(default)]
    pub enabled: bool,
}

fn key_ref(id: &str) -> String {
    format!("provider:{id}")
}

impl Default for Providers {
    fn default() -> Self {
        Providers { active: PRESETS[0].id.to_string(), list: PRESETS.iter().map(|p| Provider { id: p.id.into(), kind: "preset".into(), name: p.name.into(), base_url: p.base_url.into(), model: String::new(), key_ref: key_ref(p.id) }).collect() }
    }
}

fn plain_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 48 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

fn address_allowed(base: &str, local: bool) -> bool {
    base.starts_with("https://") || (local && base.starts_with("http://"))
}

fn loopback(base: &str) -> bool {
    ["http://127.0.0.1", "http://localhost", "http://[::1]"].iter().any(|p| base.strip_prefix(p).is_some_and(|rest| rest.is_empty() || rest.starts_with(':') || rest.starts_with('/')))
}

impl Providers {
    pub fn normalised(mut self) -> Self {
        let mut seen: Vec<String> = Vec::new();
        self.list.retain(|p| {
            let keep = plain_id(&p.id) && !seen.contains(&p.id) && (p.kind == "custom" || preset(&p.id).is_some());
            if keep {
                seen.push(p.id.clone());
            }
            keep
        });
        for p in &mut self.list {
            p.key_ref = key_ref(&p.id);
            p.base_url = p.base_url.trim().trim_end_matches('/').to_string();
            p.model = p.model.trim().to_string();
            if let Some(known) = preset(&p.id) {
                p.kind = "preset".into();
                p.name = known.name.into();
                let kept_old = p.id == "opencode-zen" && p.base_url == OPENCODE_OLD;
                if (!known.local && !kept_old) || p.base_url.is_empty() {
                    p.base_url = known.base_url.into();
                }
            }
        }
        for known in PRESETS.iter().filter(|k| !seen.iter().any(|s| s == k.id)) {
            self.list.push(Provider { id: known.id.into(), kind: "preset".into(), name: known.name.into(), base_url: known.base_url.into(), model: String::new(), key_ref: key_ref(known.id) });
        }
        if !self.list.iter().any(|p| p.id == self.active) {
            self.active = PRESETS[0].id.to_string();
        }
        self
    }

    pub fn check(&self) -> Result<()> {
        for p in &self.list {
            let local = p.kind == "custom" || preset(&p.id).is_some_and(|k| k.local);
            if !p.base_url.is_empty() && !address_allowed(&p.base_url, local) {
                return Err(CoreError::Invalid(format!("{}'s address must start with https:// (or http:// for a provider on your own network)", p.name)));
            }
            if p.kind == "custom" && p.name.trim().is_empty() {
                return Err(CoreError::Invalid("a custom provider needs a name".to_string()));
            }
        }
        Ok(())
    }

    pub fn get(&self, id: &str) -> Option<&Provider> {
        self.list.iter().find(|p| p.id == id)
    }

    pub fn current(&self) -> Option<&Provider> {
        self.get(&self.active)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct KeyView {
    pub id: String,
    pub present: bool,
    pub last4: Option<String>,
    pub kept: Option<String>,
}

fn with_slot<T>(id: &str, act: impl FnOnce(Slot<'_>) -> T) -> Result<T> {
    if !plain_id(id) {
        return Err(CoreError::Invalid(format!("{id:?} is not a provider id")));
    }
    let name = key_ref(id);
    Ok(act(Slot { service: KEYCHAIN_SERVICE, account: &name, name: &name }))
}

pub fn key_set(id: &str, key: &str) -> Result<()> {
    let key = keys::clean(key)?;
    with_slot(id, |slot| keys::put(slot, key, None))?.map(|_| ())
}

pub fn key_clear(id: &str) -> Result<()> {
    with_slot(id, keys::forget)
}

fn key_get(id: &str) -> Option<String> {
    with_slot(id, keys::fetch).ok().flatten()
}

pub fn key_views(providers: &Providers) -> Vec<KeyView> {
    providers
        .list
        .iter()
        .map(|p| {
            let (present, last4, kept) = keys::summary(&key_ref(&p.id));
            KeyView { id: p.id.clone(), present, last4, kept }
        })
        .collect()
}

fn agent() -> &'static ureq::Agent {
    static AGENT: OnceLock<ureq::Agent> = OnceLock::new();
    AGENT.get_or_init(|| ureq::AgentBuilder::new().timeout_connect(Duration::from_secs(6)).timeout_read(Duration::from_secs(120)).timeout(Duration::from_secs(180)).redirects(0).user_agent("FormPortal").build())
}

fn anthropic(p: &Provider) -> bool {
    p.id == "anthropic"
}

const OPENCODE_OPENAI: &str = "https://opencode.ai/inference/openai/v1";
const OPENCODE_OLD: &str = "https://opencode.ai/zen/v1";
const OPENCODE_MODELS: &str = "https://opencode.ai/inference/v1/models";
const OPENCODE_MESSAGES: &str = "https://opencode.ai/inference/anthropic/v1/messages";

fn address(p: &Provider, path: &str) -> String {
    if p.id == "opencode-zen" && p.base_url == OPENCODE_OPENAI {
        match path {
            "/models" => return OPENCODE_MODELS.to_string(),
            "/messages" => return OPENCODE_MESSAGES.to_string(),
            _ => {}
        }
    }
    format!("{}{path}", p.base_url)
}

fn request(p: &Provider, method: &str, path: &str) -> Result<ureq::Request> {
    let local = p.kind == "custom" || preset(&p.id).is_some_and(|k| k.local);
    if p.base_url.is_empty() || !address_allowed(&p.base_url, local) {
        return Err(CoreError::Invalid(format!("{} has no usable address; set it in Preferences, Keys", p.name)));
    }
    let key = key_get(&p.id);
    if key.is_some() && !p.base_url.starts_with("https://") && !loopback(&p.base_url) {
        return Err(CoreError::Invalid(format!("FormPortal sends {}'s key only over https or to this computer; change the address to https://", p.name)));
    }
    let mut req = agent().request(method, &address(p, path));
    if anthropic(p) {
        req = req.set("anthropic-version", ANTHROPIC_VERSION);
        if let Some(key) = &key {
            req = req.set("x-api-key", key);
        }
    } else if let Some(key) = &key {
        req = req.set("Authorization", &format!("Bearer {key}"));
    }
    Ok(req)
}

fn said(e: ureq::Error, name: &str) -> CoreError {
    match e {
        ureq::Error::Status(code, response) => {
            let body = response.into_string().unwrap_or_default();
            let message = serde_json::from_str::<Value>(&body).ok().and_then(|v| v.pointer("/error/message").or_else(|| v.get("error")).and_then(Value::as_str).map(str::to_string)).unwrap_or_else(|| body.chars().take(240).collect());
            CoreError::Invalid(format!("{name} answered {code}: {message}"))
        }
        other => CoreError::Invalid(format!("{name} could not be reached: {other}")),
    }
}

fn json_of(response: ureq::Response, name: &str) -> Result<Value> {
    let text = response.into_string().map_err(CoreError::Io)?;
    serde_json::from_str(&text).map_err(|e| CoreError::Invalid(format!("{name} answered with something that is not JSON ({e})")))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Model {
    pub id: String,
    pub messages: bool,
}

fn says_anthropic(entry: &Value) -> bool {
    if entry.get("recommended_api").and_then(Value::as_str) == Some("messages") || entry.pointer("/api/messages").is_some() {
        return true;
    }
    ["owned_by", "provider", "type", "format"].iter().filter_map(|k| entry.get(*k).and_then(Value::as_str)).any(|v| v.to_lowercase().contains("anthropic"))
}

fn model_cache() -> &'static Mutex<BTreeMap<String, Vec<Model>>> {
    static CACHE: OnceLock<Mutex<BTreeMap<String, Vec<Model>>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(BTreeMap::new()))
}

pub fn models(p: &Provider) -> Result<Vec<Model>> {
    let body = json_of(request(p, "GET", "/models")?.call().map_err(|e| said(e, &p.name))?, &p.name)?;
    let list = body.get("data").or_else(|| body.get("models")).and_then(Value::as_array).cloned().unwrap_or_default();
    let mut out: Vec<Model> = list
        .iter()
        .filter_map(|m| {
            let id = m.get("id").or_else(|| m.get("name")).and_then(Value::as_str)?.trim_start_matches("models/").to_string();
            Some(Model { id, messages: anthropic(p) || says_anthropic(m) })
        })
        .collect();
    out.sort_by(|a, b| a.id.cmp(&b.id));
    out.dedup_by(|a, b| a.id == b.id);
    if let Ok(mut cache) = model_cache().lock() {
        cache.insert(p.base_url.clone(), out.clone());
    }
    Ok(out)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Wire {
    ChatCompletions,
    Responses,
    Messages,
}

pub fn wire(p: &Provider, model: &str) -> Wire {
    if anthropic(p) {
        return Wire::Messages;
    }
    if p.id != "opencode-zen" {
        return Wire::ChatCompletions;
    }
    if model.starts_with("gpt-") {
        return Wire::Responses;
    }
    let cached = model_cache().lock().ok().and_then(|c| c.get(&p.base_url).cloned());
    let listed = cached.or_else(|| models(p).ok()).unwrap_or_default();
    if listed.iter().any(|m| m.id == model && m.messages) {
        Wire::Messages
    } else {
        Wire::ChatCompletions
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Tool {
    pub name: String,
    pub description: String,
    pub schema: Value,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Call {
    pub id: String,
    pub name: String,
    pub args: Value,
}

pub enum Turn {
    Text(String),
    Calls(Vec<Call>),
}

pub struct Conversation {
    provider: Provider,
    wire: Wire,
    system: String,
    tools: Value,
    items: Vec<Value>,
}

fn arguments(text: &str) -> Value {
    serde_json::from_str(text).unwrap_or_else(|_| json!({}))
}

impl Conversation {
    pub fn new(p: &Provider, system: &str, question: &str, tools: &[Tool]) -> Result<Self> {
        if p.model.is_empty() {
            return Err(CoreError::Invalid(format!("choose a model for {} in Preferences, Keys", p.name)));
        }
        let wire = wire(p, &p.model);
        let tools = match wire {
            Wire::ChatCompletions => tools.iter().map(|t| json!({ "type": "function", "function": { "name": t.name, "description": t.description, "parameters": t.schema } })).collect(),
            Wire::Responses => tools.iter().map(|t| json!({ "type": "function", "name": t.name, "description": t.description, "parameters": t.schema })).collect(),
            Wire::Messages => tools.iter().map(|t| json!({ "name": t.name, "description": t.description, "input_schema": t.schema })).collect(),
        };
        let mut items = Vec::new();
        if wire == Wire::ChatCompletions {
            items.push(json!({ "role": "system", "content": system }));
        }
        items.push(json!({ "role": "user", "content": question }));
        Ok(Conversation { provider: p.clone(), wire, system: system.to_string(), tools: Value::Array(tools), items })
    }

    pub fn wire(&self) -> Wire {
        self.wire
    }

    pub fn step(&mut self) -> Result<Turn> {
        let p = &self.provider;
        let (path, body) = match self.wire {
            Wire::ChatCompletions => ("/chat/completions", json!({ "model": p.model, "messages": self.items, "tools": self.tools })),
            Wire::Responses => ("/responses", json!({ "model": p.model, "instructions": self.system, "input": self.items, "tools": self.tools })),
            Wire::Messages => ("/messages", json!({ "model": p.model, "max_tokens": MAX_TOKENS, "system": self.system, "messages": self.items, "tools": self.tools })),
        };
        let req = request(p, "POST", path)?.set("Content-Type", "application/json");
        let req = if self.wire == Wire::Messages && !anthropic(p) { req.set("anthropic-version", ANTHROPIC_VERSION) } else { req };
        let sent = req.send_string(&body.to_string()).map_err(|e| said(e, &p.name))?;
        let reply = json_of(sent, &p.name)?;
        match self.wire {
            Wire::ChatCompletions => {
                let message = reply.pointer("/choices/0/message").cloned().ok_or_else(|| CoreError::Invalid(format!("{} gave no answer", p.name)))?;
                let calls: Vec<Call> = message
                    .get("tool_calls")
                    .and_then(Value::as_array)
                    .map(|list| list.iter().filter_map(|c| Some(Call { id: c.get("id")?.as_str()?.to_string(), name: c.pointer("/function/name")?.as_str()?.to_string(), args: arguments(c.pointer("/function/arguments").and_then(Value::as_str).unwrap_or("{}")) })).collect())
                    .unwrap_or_default();
                self.items.push(message.clone());
                if calls.is_empty() {
                    Ok(Turn::Text(message.get("content").and_then(Value::as_str).unwrap_or_default().to_string()))
                } else {
                    Ok(Turn::Calls(calls))
                }
            }
            Wire::Responses => {
                let output = reply.get("output").and_then(Value::as_array).cloned().unwrap_or_default();
                let calls: Vec<Call> = output
                    .iter()
                    .filter(|o| o.get("type").and_then(Value::as_str) == Some("function_call"))
                    .filter_map(|o| Some(Call { id: o.get("call_id")?.as_str()?.to_string(), name: o.get("name")?.as_str()?.to_string(), args: arguments(o.get("arguments").and_then(Value::as_str).unwrap_or("{}")) }))
                    .collect();
                self.items.extend(output.iter().cloned());
                if calls.is_empty() {
                    let text: String = output.iter().filter(|o| o.get("type").and_then(Value::as_str) == Some("message")).flat_map(|o| o.get("content").and_then(Value::as_array).cloned().unwrap_or_default()).filter_map(|c| c.get("text").and_then(Value::as_str).map(str::to_string)).collect::<Vec<_>>().join("\n");
                    Ok(Turn::Text(text))
                } else {
                    Ok(Turn::Calls(calls))
                }
            }
            Wire::Messages => {
                let content = reply.get("content").and_then(Value::as_array).cloned().unwrap_or_default();
                let calls: Vec<Call> = content
                    .iter()
                    .filter(|c| c.get("type").and_then(Value::as_str) == Some("tool_use"))
                    .filter_map(|c| Some(Call { id: c.get("id")?.as_str()?.to_string(), name: c.get("name")?.as_str()?.to_string(), args: c.get("input").cloned().unwrap_or_else(|| json!({})) }))
                    .collect();
                self.items.push(json!({ "role": "assistant", "content": content }));
                if calls.is_empty() {
                    let text: String = content.iter().filter_map(|c| c.get("text").and_then(Value::as_str).map(str::to_string)).collect::<Vec<_>>().join("\n");
                    Ok(Turn::Text(text))
                } else {
                    Ok(Turn::Calls(calls))
                }
            }
        }
    }

    pub fn answer(&mut self, results: Vec<(Call, String)>) {
        match self.wire {
            Wire::ChatCompletions => {
                for (call, text) in results {
                    self.items.push(json!({ "role": "tool", "tool_call_id": call.id, "content": text }));
                }
            }
            Wire::Responses => {
                for (call, text) in results {
                    self.items.push(json!({ "type": "function_call_output", "call_id": call.id, "output": text }));
                }
            }
            Wire::Messages => {
                let blocks: Vec<Value> = results.into_iter().map(|(call, text)| json!({ "type": "tool_result", "tool_use_id": call.id, "content": text })).collect();
                self.items.push(json!({ "role": "user", "content": blocks }));
            }
        }
    }
}

pub fn ollama_answers(p: &Provider) -> bool {
    request(p, "GET", "/models").ok().and_then(|r| r.timeout(Duration::from_secs(2)).call().ok()).is_some()
}
