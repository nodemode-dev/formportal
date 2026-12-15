use serde::Deserialize;
use tauri::AppHandle;
#[cfg(target_os = "macos")]
use tauri::{Emitter, Manager};

#[cfg(target_os = "macos")]
pub const MENU_EVENT: &str = "menu-command";

pub fn desktop_titlebar() -> bool {
    cfg!(target_os = "linux") && crate::hub().preferences().map(|p| p.desktop_titlebar).unwrap_or(false)
}

pub fn mode() -> &'static str {
    if cfg!(target_os = "macos") {
        "mac"
    } else if desktop_titlebar() {
        "desktop"
    } else {
        "own"
    }
}

pub fn decorated() -> bool {
    cfg!(target_os = "macos") || desktop_titlebar()
}

pub fn script(mode: &str) -> String {
    format!("document.documentElement.setAttribute('data-titlebar', {});", serde_json::Value::String(mode.to_string()))
}

#[tauri::command]
pub fn titlebar_set(window: tauri::WebviewWindow, desktop: bool) -> Result<String, String> {
    if !cfg!(target_os = "linux") {
        return Ok(mode().to_string());
    }
    let hub = crate::hub();
    let mut prefs = formportal_core::Preferences::load(hub.root()).map_err(|e| e.to_string())?;
    prefs.desktop_titlebar = desktop;
    prefs.save(hub.root()).map_err(|e| e.to_string())?;
    window.set_decorations(desktop).map_err(|e| e.to_string())?;
    Ok(mode().to_string())
}

#[derive(Debug, Clone, Deserialize)]
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub struct MenuEntry {
    pub id: String,
    pub label: String,
    pub menu: String,
    #[serde(default)]
    pub menu_label: Option<String>,
    #[serde(default)]
    pub accelerator: Option<String>,
    #[serde(default = "on")]
    pub enabled: bool,
    #[serde(default)]
    pub separator: bool,
}

fn on() -> bool {
    true
}

#[cfg(target_os = "macos")]
pub fn forward(app: &AppHandle, id: &str) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.emit(MENU_EVENT, id);
    }
}

#[cfg(target_os = "macos")]
fn native(app: &AppHandle, id: &str) -> tauri::Result<Option<tauri::menu::PredefinedMenuItem<tauri::Wry>>> {
    use tauri::menu::PredefinedMenuItem as P;
    Ok(Some(match id {
        "edit.undo" => P::undo(app, None)?,
        "edit.redo" => P::redo(app, None)?,
        "edit.cut" => P::cut(app, None)?,
        "edit.copy" => P::copy(app, None)?,
        "edit.paste" => P::paste(app, None)?,
        "edit.selectAll" => P::select_all(app, None)?,
        "window.minimize" => P::minimize(app, None)?,
        "window.maximize" => P::maximize(app, None)?,
        _ => return Ok(None),
    }))
}

#[cfg(target_os = "macos")]
fn build(app: &AppHandle, entries: &[MenuEntry]) -> tauri::Result<tauri::menu::Menu<tauri::Wry>> {
    use tauri::menu::{Menu, MenuItem, PredefinedMenuItem as P, Submenu};
    let menu = Menu::new(app)?;
    let top = Submenu::new(app, "FormPortal", true)?;
    top.append(&P::about(app, None, None)?)?;
    top.append(&P::separator(app)?)?;
    for entry in entries.iter().filter(|e| e.id == "file.prefs") {
        top.append(&MenuItem::with_id(app, entry.id.as_str(), &entry.label, entry.enabled, entry.accelerator.as_deref())?)?;
        top.append(&P::separator(app)?)?;
    }
    top.append(&P::services(app, None)?)?;
    top.append(&P::separator(app)?)?;
    top.append(&P::hide(app, None)?)?;
    top.append(&P::hide_others(app, None)?)?;
    top.append(&P::show_all(app, None)?)?;
    top.append(&P::separator(app)?)?;
    top.append(&P::quit(app, None)?)?;
    menu.append(&top)?;
    let mut names: Vec<&str> = Vec::new();
    for entry in entries {
        if !names.contains(&entry.menu.as_str()) {
            names.push(entry.menu.as_str());
        }
    }
    for name in names {
        let title = entries.iter().find(|e| e.menu == name).and_then(|e| e.menu_label.clone()).unwrap_or_else(|| name.to_string());
        let sub = Submenu::new(app, &title, true)?;
        for entry in entries.iter().filter(|e| e.menu == name && e.id != "file.prefs" && e.id != "file.quit") {
            if entry.separator {
                sub.append(&P::separator(app)?)?;
            }
            match native(app, &entry.id)? {
                Some(item) => sub.append(&item)?,
                None => sub.append(&MenuItem::with_id(app, entry.id.as_str(), &entry.label, entry.enabled, entry.accelerator.as_deref())?)?,
            }
        }
        if sub.items()?.is_empty() {
            continue;
        }
        menu.append(&sub)?;
        if name == "Window" {
            let _ = sub.set_as_windows_menu_for_nsapp();
        }
        if name == "Help" {
            let _ = sub.set_as_help_menu_for_nsapp();
        }
    }
    Ok(menu)
}

#[tauri::command]
pub fn menu_set(app: AppHandle, entries: Vec<MenuEntry>) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        let menu = build(&app, &entries).map_err(|e| e.to_string())?;
        app.set_menu(menu).map_err(|e| e.to_string())?;
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (app, entries);
    }
    Ok(())
}
