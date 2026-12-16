use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::{CoreError, Result};
use crate::graphics::Graphics;
use crate::places::Places;
use crate::providers::{Assistant, Providers};
use crate::{Channel, LinuxPackage};

pub const PREFS_FILE: &str = "preferences.json";

fn yes() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Preferences {
    #[serde(default = "yes")]
    pub auto_update: bool,
    #[serde(default)]
    pub auto_update_beta: bool,
    #[serde(default = "yes")]
    pub only_when_closed: bool,
    #[serde(default = "yes")]
    pub notices: bool,
    #[serde(default)]
    pub per_app: BTreeMap<String, bool>,
    #[serde(default = "yes")]
    pub keep_previous: bool,
    #[serde(default)]
    pub quiet: Vec<String>,
    #[serde(default)]
    pub language: Option<String>,
    #[serde(default)]
    pub open_at_login: bool,
    #[serde(default)]
    pub supporter_code: Option<String>,
    #[serde(default)]
    pub ask_site: bool,
    #[serde(default)]
    pub linux_package: LinuxPackage,
    #[serde(default)]
    pub apps_folder: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub app_folders: BTreeMap<String, String>,
    #[serde(default)]
    pub places: Places,
    #[serde(default)]
    pub location_asked: bool,
    #[serde(default)]
    pub graphics: Graphics,
    #[serde(default, deserialize_with = "lenient")]
    pub providers: Providers,
    #[serde(default, deserialize_with = "lenient")]
    pub assistant: Assistant,
    #[serde(default)]
    pub desktop_titlebar: bool,
}

pub(crate) fn lenient<'de, D, T>(from: D) -> std::result::Result<T, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::de::DeserializeOwned + Default,
{
    let value = serde_json::Value::deserialize(from)?;
    Ok(serde_json::from_value(value).unwrap_or_default())
}

pub(crate) fn lenient_list<'de, D, T>(from: D) -> std::result::Result<Vec<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::de::DeserializeOwned,
{
    let value = serde_json::Value::deserialize(from)?;
    Ok(value.as_array().map(|items| items.iter().filter_map(|item| serde_json::from_value(item.clone()).ok()).collect()).unwrap_or_default())
}

pub const LANGUAGES: [&str; 2] = ["en", "es"];

impl Preferences {
    pub fn page(&self) -> &'static str {
        match self.language.as_deref() {
            Some("es") => "es/index.html",
            _ => "index.html",
        }
    }
}

impl Default for Preferences {
    fn default() -> Self {
        Preferences { auto_update: true, auto_update_beta: false, only_when_closed: true, notices: true, per_app: BTreeMap::new(), keep_previous: true, quiet: Vec::new(), language: None, open_at_login: false, supporter_code: None, ask_site: false, linux_package: LinuxPackage::Auto, apps_folder: None, app_folders: BTreeMap::new(), places: Places::default(), location_asked: false, graphics: Graphics::Auto, providers: Providers::default(), assistant: Assistant::default(), desktop_titlebar: false }
    }
}

impl Preferences {
    pub fn load(root: &Path) -> Result<Self> {
        match fs::read_to_string(root.join(PREFS_FILE)) {
            Ok(text) => serde_json::from_str(&text).map_err(|e| CoreError::State(e.to_string())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Preferences::default()),
            Err(e) => Err(CoreError::Io(e)),
        }
    }

    pub fn save(&self, root: &Path) -> Result<()> {
        fs::create_dir_all(root)?;
        let text = serde_json::to_string_pretty(self).map_err(|e| CoreError::State(e.to_string()))?;
        let staging = root.join(format!("{PREFS_FILE}.tmp"));
        fs::write(&staging, text)?;
        fs::rename(staging, root.join(PREFS_FILE))?;
        Ok(())
    }

    pub fn automatic(&self, product: &str, channel: Channel) -> bool {
        let base = match channel {
            Channel::Stable => self.auto_update,
            Channel::Beta | Channel::Nightly => self.auto_update && self.auto_update_beta,
        };
        self.per_app.get(product).copied().map(|on| on && (channel == Channel::Stable || self.auto_update_beta)).unwrap_or(base)
    }
}
