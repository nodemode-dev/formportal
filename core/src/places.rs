use std::fs;
use std::path::{Path, PathBuf};
use std::sync::RwLock;

use serde::{Deserialize, Serialize};

use crate::error::{CoreError, Result};
use crate::prefs::Preferences;
use crate::Portal;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Places {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub files: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extensions: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stock: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fonts: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Place {
    Apps,
    Files,
    Extensions,
    Stock,
    Fonts,
}

impl Place {
    pub const ALL: [Place; 5] = [Place::Apps, Place::Files, Place::Extensions, Place::Stock, Place::Fonts];

    pub fn name(self) -> &'static str {
        match self {
            Place::Apps => "apps",
            Place::Files => "files",
            Place::Extensions => "extensions",
            Place::Stock => "stock",
            Place::Fonts => "fonts",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.name() == text.trim().to_lowercase())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlaceView {
    pub place: Place,
    pub path: PathBuf,
    pub default: PathBuf,
    pub custom: bool,
}

static CURRENT: RwLock<Option<Places>> = RwLock::new(None);

impl Places {
    pub fn apply(&self) {
        if let Ok(mut slot) = CURRENT.write() {
            *slot = Some(self.clone());
        }
    }

    pub fn get(&self, place: Place) -> Option<&String> {
        match place {
            Place::Apps => None,
            Place::Files => self.files.as_ref(),
            Place::Extensions => self.extensions.as_ref(),
            Place::Stock => self.stock.as_ref(),
            Place::Fonts => self.fonts.as_ref(),
        }
    }

    fn slot(&mut self, place: Place) -> Option<&mut Option<String>> {
        match place {
            Place::Apps => None,
            Place::Files => Some(&mut self.files),
            Place::Extensions => Some(&mut self.extensions),
            Place::Stock => Some(&mut self.stock),
            Place::Fonts => Some(&mut self.fonts),
        }
    }
}

pub fn chosen(place: Place) -> Option<PathBuf> {
    CURRENT.read().ok().and_then(|slot| slot.as_ref().and_then(|p| p.get(place).cloned())).filter(|p| !p.trim().is_empty()).map(PathBuf::from)
}

fn home() -> PathBuf {
    std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."))
}

fn decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() && bytes[i + 1].is_ascii_hexdigit() && bytes[i + 2].is_ascii_hexdigit() {
            if let Ok(value) = u8::from_str_radix(&text[i + 1..i + 3], 16) {
                out.push(value);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn expand(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find('%') {
        let after = &rest[at + 1..];
        match after.find('%') {
            Some(end) if end > 0 && after[..end].chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '(' || c == ')') => {
                let name = &after[..end];
                match std::env::var(name) {
                    Ok(value) => {
                        out.push_str(&rest[..at]);
                        out.push_str(&value);
                    }
                    Err(_) => out.push_str(&rest[..at + end + 2]),
                }
                rest = &after[end + 1..];
            }
            _ => {
                out.push_str(&rest[..=at]);
                rest = after;
            }
        }
    }
    out.push_str(rest);
    let mut text = out;
    for name in ["HOME", "USERPROFILE", "XDG_DATA_HOME"] {
        for form in [format!("${{{name}}}"), format!("${name}")] {
            if text.starts_with(&form) {
                if let Ok(value) = std::env::var(name) {
                    text = format!("{value}{}", &text[form.len()..]);
                }
            }
        }
    }
    text
}

pub fn windows_shaped(text: &str) -> bool {
    let b = text.as_bytes();
    (b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':') || text.starts_with("\\\\")
}

pub fn parse(text: &str) -> Result<PathBuf> {
    let mut text = text.trim().trim_matches(|c| c == '"' || c == '\'').trim().to_string();
    if text.is_empty() {
        return Err(CoreError::Invalid("give a folder: paste its full path, or choose it with Browse".to_string()));
    }
    if let Some(rest) = text.strip_prefix("file://") {
        let rest = rest.strip_prefix("localhost").unwrap_or(rest);
        let rest = decode(rest);
        text = if rest.len() > 2 && rest.starts_with('/') && windows_shaped(&rest[1..]) { rest[1..].to_string() } else { rest };
    }
    text = expand(&text);
    if text == "~" || text.starts_with("~/") || text.starts_with("~\\") {
        text = format!("{}{}", home().display(), &text[1..]);
    }
    let windows = cfg!(target_os = "windows");
    if windows {
        if text.starts_with('/') && !text.starts_with("//") {
            return Err(CoreError::Invalid(format!("{text} is a macOS or Linux path; on Windows a folder starts with a drive letter, such as D:\\Form apps, or a network share, such as \\\\server\\share")));
        }
        text = text.replace('/', "\\");
        if text.len() == 2 && text.as_bytes()[1] == b':' {
            text.push('\\');
        }
        let b = text.as_bytes();
        if b.len() >= 3 && b[1] == b':' && b[2] != b'\\' {
            return Err(CoreError::Invalid(format!("{text} has no backslash after the drive letter; write {}\\{}", &text[..2], &text[2..])));
        }
    } else if windows_shaped(&text) {
        return Err(CoreError::Invalid(format!("{text} is a Windows path; on this computer a folder starts with /, such as /media/you/Drive/Form apps")));
    }
    let path = PathBuf::from(&text);
    if !path.is_absolute() {
        return Err(CoreError::Invalid(format!("{text} is not a full folder path; it must start at a drive or at /")));
    }
    let trimmed = text.trim_end_matches(['/', '\\']);
    let path = if trimmed.is_empty() || (windows && trimmed.len() == 2) { path } else { PathBuf::from(trimmed) };
    Ok(if path.parent().is_none() { path.join("FormPortal") } else { path })
}

pub fn ready(path: &Path) -> Result<()> {
    fs::create_dir_all(path).map_err(|e| CoreError::Invalid(format!("FormPortal cannot make the folder {} ({e})", path.display())))?;
    let probe = path.join(".formportal-check");
    fs::write(&probe, b"").map_err(|e| CoreError::Invalid(format!("FormPortal cannot write in {} ({e})", path.display())))?;
    let _ = fs::remove_file(&probe);
    Ok(())
}

pub fn check(text: &str) -> Result<PathBuf> {
    let path = parse(text)?;
    ready(&path)?;
    Ok(path)
}

impl Portal {
    pub fn place_default(&self, place: Place) -> PathBuf {
        match place {
            Place::Apps => self.root().join("apps"),
            Place::Files => crate::files::default_folder(),
            Place::Extensions => self.root().join("extensions"),
            Place::Stock => crate::files::suggested_folder().join("Library"),
            Place::Fonts => crate::fonts::default_font_dir(),
        }
    }

    pub fn place_dir(&self, place: Place) -> PathBuf {
        match place {
            Place::Apps => self.apps_dir(),
            Place::Stock => crate::media::library_dir(),
            Place::Fonts => crate::fonts::font_dir(),
            Place::Files => crate::files::suggested_folder(),
            other => chosen(other).unwrap_or_else(|| self.place_default(other)),
        }
    }

    pub fn places(&self) -> Result<Vec<PlaceView>> {
        let prefs = Preferences::load(self.root())?;
        prefs.places.apply();
        Ok(Place::ALL
            .into_iter()
            .map(|place| {
                let custom = match place {
                    Place::Apps => prefs.apps_folder.as_ref().is_some_and(|f| !f.trim().is_empty()),
                    other => prefs.places.get(other).is_some_and(|f| !f.trim().is_empty()),
                };
                PlaceView { place, path: self.place_dir(place), default: self.place_default(place), custom }
            })
            .collect())
    }

    pub fn set_place(&self, place: Place, to: Option<&str>) -> Result<Vec<PlaceView>> {
        let target = to.map(check).transpose()?;
        if place == Place::Apps {
            self.move_apps(target.as_deref())?;
            return self.places();
        }
        let mut prefs = Preferences::load(self.root())?;
        let default = self.place_default(place);
        if let Some(slot) = prefs.places.slot(place) {
            *slot = target.filter(|t| *t != default).map(|t| t.to_string_lossy().into_owned());
        }
        prefs.save(self.root())?;
        prefs.places.apply();
        if place == Place::Fonts {
            crate::fonts::follow_place();
        }
        self.places()
    }
}
