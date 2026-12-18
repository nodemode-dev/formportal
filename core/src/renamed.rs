use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::prefs::Preferences;
use crate::state::{State, LOCK_FILE};
use crate::{process, Portal};

pub const RENAMED: [(&str, &str); 1] = [("formslide", "formdeck")];

const LATER: &str = "later.json";

pub fn current(id: &str) -> &str {
    RENAMED.iter().find(|(old, _)| *old == id).map(|(_, new)| *new).unwrap_or(id)
}

pub fn catalogue(catalog: &mut Value) {
    let Some(products) = catalog.get_mut("products").and_then(Value::as_array_mut) else { return };
    let id = |p: &Value| p.get("id").and_then(Value::as_str).map(str::to_string);
    for (old, new) in RENAMED {
        if products.iter().any(|p| id(p).as_deref() == Some(new)) {
            products.retain(|p| id(p).as_deref() != Some(old));
            continue;
        }
        for product in products.iter_mut().filter(|p| id(p).as_deref() == Some(old)) {
            product["id"] = Value::from(new);
        }
    }
}

fn later_key(key: &str) -> String {
    match key.split_once(':') {
        Some((product, channel)) => format!("{}:{channel}", current(product)),
        None => key.to_string(),
    }
}

fn read_later(root: &Path) -> BTreeSet<String> {
    fs::read_to_string(root.join(LATER)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

fn pending(root: &Path) -> bool {
    let old = |id: &str| RENAMED.iter().any(|(o, _)| *o == id);
    let state = State::load(root).map(|s| s.installs.iter().any(|i| old(&i.product) || old_folder(&i.current.path).is_some())).unwrap_or(false);
    let prefs = Preferences::load(root).map(|p| p.per_app.keys().chain(p.app_folders.keys()).chain(p.quiet.iter()).any(|k| old(k))).unwrap_or(false);
    let later = read_later(root).iter().any(|k| later_key(k) != *k);
    state || prefs || later
}

fn old_folder(install: &Path) -> Option<(PathBuf, &'static str)> {
    let product_dir = install.parent().and_then(Path::parent)?;
    let name = product_dir.file_name()?.to_str()?;
    RENAMED.iter().find(|(old, _)| *old == name).map(|(_, new)| (product_dir.to_path_buf(), *new))
}

fn moved(path: &Path, from: &Path, to: &Path) -> PathBuf {
    path.strip_prefix(from).map(|rest| to.join(rest)).unwrap_or_else(|_| path.to_path_buf())
}

fn move_folder(product_dir: &Path, new: &str) -> Option<PathBuf> {
    let target = product_dir.with_file_name(new);
    if fs::symlink_metadata(&target).is_ok() || !process::under(product_dir).is_empty() {
        return None;
    }
    fs::rename(product_dir, &target).ok()?;
    Some(target)
}

fn relabel_records(folder: &Path, new: &str) {
    let Ok(entries) = fs::read_dir(folder) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.to_string_lossy().ends_with(".files.json") {
            continue;
        }
        let Some(mut record) = fs::read_to_string(&path).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) else { continue };
        record["product"] = Value::from(new);
        if let Ok(text) = serde_json::to_string_pretty(&record) {
            let _ = fs::write(&path, text + "\n");
        }
    }
}

impl Portal {
    pub fn migrate_renamed(&self) {
        let root = self.root();
        if !pending(root) {
            return;
        }
        let Ok(lock) = fs::OpenOptions::new().create(true).truncate(false).write(true).open(root.join(LOCK_FILE)) else { return };
        if lock.try_lock().is_err() {
            return;
        }
        let mut moved_shortcuts: Vec<(String, String, crate::Channel)> = Vec::new();
        if let Ok(mut state) = State::load(root) {
            let mut changed = false;
            for (old, new) in RENAMED {
                let taken: Vec<crate::Channel> = state.installs.iter().filter(|i| i.product == new).map(|i| i.channel).collect();
                state.installs.retain(|i| i.product != old || !taken.contains(&i.channel));
                for install in state.installs.iter_mut().filter(|i| i.product == old || i.product == new) {
                    if install.product == old {
                        install.product = new.to_string();
                        changed = true;
                        moved_shortcuts.push((old.to_string(), new.to_string(), install.channel));
                    }
                    let Some(product_dir) = old_folder(&install.current.path).filter(|(_, to)| *to == new).map(|(dir, _)| dir) else { continue };
                    let target = match move_folder(&product_dir, new) {
                        Some(target) => target,
                        None if product_dir.with_file_name(new).is_dir() && !product_dir.exists() => product_dir.with_file_name(new),
                        None => continue,
                    };
                    changed = true;
                    if !moved_shortcuts.iter().any(|(_, _, c)| *c == install.channel) {
                        moved_shortcuts.push((old.to_string(), new.to_string(), install.channel));
                    }
                    install.current.path = moved(&install.current.path, &product_dir, &target);
                    install.current.files = install.current.files.as_deref().map(|f| moved(f, &product_dir, &target));
                    if let Some(previous) = install.previous.as_mut() {
                        previous.path = moved(&previous.path, &product_dir, &target);
                        previous.files = previous.files.as_deref().map(|f| moved(f, &product_dir, &target));
                    }
                    if let Some(channel_dir) = install.current.path.parent() {
                        relabel_records(channel_dir, new);
                    }
                }
            }
            if changed && state.save(root).is_err() {
                return;
            }
        }
        if let Ok(mut prefs) = Preferences::load(root) {
            let mut changed = false;
            for (old, new) in RENAMED {
                if let Some(on) = prefs.per_app.remove(old) {
                    prefs.per_app.entry(new.to_string()).or_insert(on);
                    changed = true;
                }
                if let Some(folder) = prefs.app_folders.remove(old) {
                    prefs.app_folders.entry(new.to_string()).or_insert(folder);
                    changed = true;
                }
                if prefs.quiet.iter().any(|q| q == old) {
                    prefs.quiet.retain(|q| q != old);
                    if !prefs.quiet.iter().any(|q| q == new) {
                        prefs.quiet.push(new.to_string());
                    }
                    changed = true;
                }
            }
            if changed {
                let _ = prefs.save(root);
            }
        }
        let later = read_later(root);
        let renamed: BTreeSet<String> = later.iter().map(|k| later_key(k)).collect();
        if renamed != later {
            if let Ok(text) = serde_json::to_string_pretty(&renamed) {
                let tmp = root.join(format!("{LATER}.tmp"));
                if fs::write(&tmp, text).is_ok() {
                    let _ = fs::rename(&tmp, root.join(LATER));
                }
            }
        }
        drop(lock);
        for (old, new, channel) in moved_shortcuts {
            crate::shortcuts::remove(&old, channel);
            crate::shortcuts::place(&self.launch_target(&new, channel).ok(), &new, channel);
        }
    }
}
