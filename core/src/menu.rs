use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::Channel;

pub const EXTRACT_LIMIT: Duration = Duration::from_secs(20);
const SCRATCH: &str = ".formportal-menu";
const ICONS: &str = "usr/share/icons/hicolor/*";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub id: String,
    pub name: String,
    pub comment: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Inside {
    pub wm_class: Option<String>,
    pub categories: Option<String>,
}

fn data_home() -> Option<PathBuf> {
    std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).filter(|p| p.is_absolute()).or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local").join("share")))
}

fn line(text: &str) -> String {
    text.chars().map(|c| if c.is_control() { ' ' } else { c }).collect::<String>().trim().to_string()
}

pub fn entry_from(registry: &str, product: &str, channel: Channel) -> Option<Entry> {
    let data: Value = serde_json::from_str(registry).ok()?;
    let row = data.get("products")?.as_array()?.iter().find(|p| p.get("id").and_then(Value::as_str) == Some(product))?;
    let identifier = row.get("identifier").and_then(Value::as_str).filter(|i| !i.is_empty() && i.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_')))?;
    let name = line(row.get("name").and_then(Value::as_str).unwrap_or(product));
    let comment = line(row.get("summary").and_then(Value::as_str).unwrap_or_default());
    Some(match channel {
        Channel::Stable => Entry { id: identifier.to_string(), name, comment },
        other => {
            let word = crate::portal::channel_name(other);
            let title = format!("{}{}", word[..1].to_uppercase(), &word[1..]);
            Entry { id: format!("{identifier}.{word}"), name: format!("{name} {title}"), comment }
        }
    })
}

pub fn quoted(path: &Path) -> String {
    let text = path.to_string_lossy();
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\"").replace('`', "\\`").replace('$', "\\$"))
}

pub fn contents(entry: &Entry, image: &Path, inside: &Inside) -> String {
    let wm_class = inside.wm_class.clone().unwrap_or_else(|| entry.id.clone());
    let categories = inside.categories.clone().unwrap_or_else(|| "Utility;".to_string());
    format!(
        "[Desktop Entry]\nType=Application\nName={}\nComment={}\nExec={} %U\nTryExec={}\nIcon={}\nCategories={}\nStartupWMClass={}\nTerminal=false\nX-FormAI-AppImage={}\n",
        entry.name,
        entry.comment,
        quoted(image),
        image.to_string_lossy(),
        entry.id,
        categories,
        wm_class,
        image.to_string_lossy()
    )
}

pub fn read_inside(desktop: &str) -> Inside {
    let mut inside = Inside::default();
    let mut exec = None;
    let mut section = false;
    for raw in desktop.lines() {
        let text = raw.trim();
        if text.starts_with('[') {
            section = text == "[Desktop Entry]";
            continue;
        }
        if !section {
            continue;
        }
        let Some((key, value)) = text.split_once('=') else { continue };
        let value = line(value);
        match key.trim() {
            "StartupWMClass" if !value.is_empty() => inside.wm_class = Some(value),
            "Categories" if !value.is_empty() => inside.categories = Some(if value.ends_with(';') { value } else { format!("{value};") }),
            "Exec" => exec = value.split_whitespace().next().map(|w| w.trim_matches('"').rsplit('/').next().unwrap_or_default().to_string()).filter(|w| !w.is_empty()),
            _ => {}
        }
    }
    if inside.wm_class.is_none() {
        inside.wm_class = exec;
    }
    inside
}

fn extract(image: &Path, pattern: &str, into: &Path) {
    let mut command = Command::new(image);
    crate::launch::outside(&mut command);
    let Ok(mut child) = command.arg("--appimage-extract").arg(pattern).current_dir(into).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn() else { return };
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) | Err(_) => return,
            Ok(None) if started.elapsed() > EXTRACT_LIMIT => {
                let _ = child.kill();
                let _ = child.wait();
                return;
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(100)),
        }
    }
}

fn found_desktop(root: &Path) -> Option<String> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(root).ok()?.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "desktop")).collect();
    files.sort();
    files.first().and_then(|p| std::fs::read_to_string(p).ok())
}

fn copy_icons(root: &Path, data: &Path, id: &str) {
    let Ok(sizes) = std::fs::read_dir(root.join("usr").join("share").join("icons").join("hicolor")) else { return };
    for size in sizes.flatten() {
        let Ok(files) = std::fs::read_dir(size.path().join("apps")) else { continue };
        let Some(icon) = files.flatten().map(|f| f.path()).find(|p| p.extension().is_some_and(|e| e == "png") && p.is_file()) else { continue };
        let target = data.join("icons").join("hicolor").join(size.file_name()).join("apps");
        if std::fs::create_dir_all(&target).is_ok() {
            let _ = std::fs::copy(&icon, target.join(format!("{id}.png")));
        }
    }
}

fn refresh(data: &Path) {
    let _ = crate::launch::outside(Command::new("update-desktop-database").arg(data.join("applications")).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null())).spawn();
}

pub fn place(image: &Path, product: &str, channel: Channel) {
    if !cfg!(target_os = "linux") || !image.extension().is_some_and(|e| e.eq_ignore_ascii_case("appimage")) || !image.is_file() {
        return;
    }
    let (Some(entry), Some(data), Some(folder)) = (entry_from(crate::site::REGISTRY, product, channel), data_home(), image.parent()) else { return };
    let scratch = folder.join(SCRATCH);
    let _ = std::fs::remove_dir_all(&scratch);
    if std::fs::create_dir_all(&scratch).is_err() {
        return;
    }
    extract(image, "*.desktop", &scratch);
    extract(image, ICONS, &scratch);
    let root = scratch.join("squashfs-root");
    let inside = found_desktop(&root).map(|text| read_inside(&text)).unwrap_or_default();
    copy_icons(&root, &data, &entry.id);
    let _ = std::fs::remove_dir_all(&scratch);
    let file = data.join("applications").join(format!("{}.desktop", entry.id));
    let want = contents(&entry, image, &inside);
    if std::fs::read_to_string(&file).ok().as_deref() == Some(want.as_str()) {
        return;
    }
    if std::fs::create_dir_all(data.join("applications")).is_ok() && std::fs::write(&file, want).is_ok() {
        refresh(&data);
    }
}

pub fn remove(product: &str, channel: Channel) {
    if !cfg!(target_os = "linux") {
        return;
    }
    let (Some(entry), Some(data)) = (entry_from(crate::site::REGISTRY, product, channel), data_home()) else { return };
    let file = data.join("applications").join(format!("{}.desktop", entry.id));
    let text = std::fs::read_to_string(&file).unwrap_or_default();
    let image = text.lines().find_map(|l| l.strip_prefix("X-FormAI-AppImage=")).map(str::trim).filter(|i| !i.is_empty());
    if image.is_none_or(|i| Path::new(i).exists()) {
        return;
    }
    let _ = std::fs::remove_file(&file);
    if let Ok(sizes) = std::fs::read_dir(data.join("icons").join("hicolor")) {
        for size in sizes.flatten() {
            let _ = std::fs::remove_file(size.path().join("apps").join(format!("{}.png", entry.id)));
        }
    }
    refresh(&data);
}
