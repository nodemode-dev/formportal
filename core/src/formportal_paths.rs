use std::path::{Path, PathBuf};

use crate::portal::channel_name;
use crate::prefs::Preferences;
use crate::state::State;
use crate::Channel;

fn home() -> PathBuf {
    std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."))
}

pub fn portal_root() -> PathBuf {
    if let Some(root) = std::env::var_os("FORMPORTAL_ROOT") {
        return PathBuf::from(root);
    }
    if cfg!(target_os = "macos") {
        let support = home().join("Library").join("Application Support");
        crate::portal::moved_root(&support.join("dev.formai.portal"), &support.join("studio.formai.portal"))
    } else if cfg!(target_os = "windows") {
        std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(|| home().join("AppData").join("Local")).join("FormPortal")
    } else {
        std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).unwrap_or_else(|| home().join(".local").join("share")).join("formportal")
    }
}

fn chosen(text: Option<String>) -> Option<PathBuf> {
    text.filter(|f| !f.trim().is_empty()).map(PathBuf::from)
}

pub fn default_apps_folder_in(root: &Path) -> PathBuf {
    chosen(Preferences::load(root).ok().and_then(|p| p.apps_folder)).unwrap_or_else(|| root.join("apps"))
}

pub fn apps_folder_in(root: &Path, product: &str) -> PathBuf {
    chosen(Preferences::load(root).ok().and_then(|p| p.app_folders.get(product).cloned())).unwrap_or_else(|| default_apps_folder_in(root))
}

pub fn preferences_error_in(root: &Path) -> Option<String> {
    let file = root.join(crate::prefs::PREFS_FILE);
    match Preferences::load(root) {
        Err(e) if file.exists() => Some(format!("{} cannot be read ({e}), so the apps folder chosen there is not known", file.display())),
        _ => None,
    }
}

pub fn apps_folder_checked_in(root: &Path, product: &str) -> crate::error::Result<PathBuf> {
    match preferences_error_in(root) {
        Some(why) => Err(crate::error::CoreError::State(why)),
        None => Ok(apps_folder_in(root, product)),
    }
}

pub fn apps_folder(product: &str) -> crate::error::Result<PathBuf> {
    apps_folder_checked_in(&portal_root(), product)
}

pub fn install_path_in(root: &Path, product: &str, channel: Channel) -> Option<PathBuf> {
    State::load(root).ok()?.get(product, channel).map(|install| install.current.path.clone())
}

pub fn install_path(product: &str, channel: Channel) -> Option<PathBuf> {
    install_path_in(&portal_root(), product, channel)
}

pub fn channel_folder_in(root: &Path, product: &str, channel: Channel) -> PathBuf {
    apps_folder_in(root, product).join(product).join(channel_name(channel))
}

pub fn is_portal_install_in(root: &Path, product: &str, path: &Path) -> bool {
    let folder = apps_folder_in(root, product).join(product);
    match (path.canonicalize(), folder.canonicalize()) {
        (Ok(found), Ok(owned)) => found.starts_with(owned),
        _ => path.starts_with(&folder),
    }
}
