#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use formportal_core::extensions::{default_index, ExtensionIndex, InstalledExtension};
use formportal_core::{Availability, Catalog, Channel, Install, Platform, Portal, Preferences, Update, UpdateOutcome};
use std::sync::Mutex;

mod app_icon;
#[cfg(target_os = "linux")]
mod desktop_entry;
mod migrate;
mod reveal;
#[cfg(target_os = "linux")]
mod system_wayland;
mod titlebar;
mod traffic_lights;
mod ui_scale;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_deep_link::DeepLinkExt;
use tauri_plugin_updater::UpdaterExt;

#[derive(Clone, Serialize)]
struct Progress {
    product: String,
    channel: Channel,
    have: u64,
    total: u64,
}

#[derive(Clone, Serialize)]
struct Step {
    product: String,
    channel: Channel,
    step: &'static str,
    detail: String,
}

fn hub() -> Portal {
    Portal::new(Portal::default_root())
}

fn text<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

#[tauri::command]
fn platform() -> Platform {
    Platform::current()
}

const THIRD_PARTY_NOTICES: &str = include_str!("../../THIRD-PARTY-NOTICES.txt");

#[tauri::command]
fn notices() -> &'static str {
    THIRD_PARTY_NOTICES
}

static FETCHED: std::sync::Mutex<Option<(std::time::Instant, String, bool, Catalog)>> = std::sync::Mutex::new(None);
const FETCHED_FRESH: std::time::Duration = std::time::Duration::from_secs(90);

fn fetch_catalog(hub: &Portal, url: &str, allow_unsigned: bool, patient: bool) -> Result<Catalog, String> {
    let catalog = if patient { hub.catalog_patient(url, allow_unsigned) } else { hub.catalog(url, allow_unsigned) }.map_err(text)?;
    if let Ok(mut slot) = FETCHED.lock() {
        *slot = Some((std::time::Instant::now(), url.to_string(), allow_unsigned, catalog.clone()));
    }
    Ok(catalog)
}

fn recent_catalog(hub: &Portal, url: &str, allow_unsigned: bool) -> Result<Catalog, String> {
    let held = FETCHED.lock().ok().and_then(|slot| {
        slot.as_ref().filter(|(at, u, a, _)| at.elapsed() < FETCHED_FRESH && u == url && *a == allow_unsigned).map(|(_, _, _, c)| c.clone())
    });
    match held {
        Some(catalog) => Ok(catalog),
        None => fetch_catalog(hub, url, allow_unsigned, false),
    }
}

#[tauri::command]
async fn catalog(url: String, allow_unsigned: bool) -> Result<Catalog, String> {
    tauri::async_runtime::spawn_blocking(move || fetch_catalog(&hub(), &url, allow_unsigned, true).map_err(text)).await.map_err(text)?
}

#[tauri::command]
async fn catalog_kept(url: String, allow_unsigned: bool) -> Result<Catalog, String> {
    tauri::async_runtime::spawn_blocking(move || hub().catalog_kept(&url, allow_unsigned).map_err(text)).await.map_err(text)?
}

#[tauri::command]
fn installs() -> Result<Vec<Install>, String> {
    hub().state().map(|state| state.installs).map_err(text)
}

#[tauri::command]
async fn install(app: AppHandle, product: String, channel: Channel, url: String, allow_unsigned: bool, version: Option<String>) -> Result<Install, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let hub = hub();
        let catalog = recent_catalog(&hub, &url, allow_unsigned).map_err(text)?;
        let signed = hub.recheck_kept(&url, allow_unsigned).map_err(text)?;
        let _ = app.emit("install-step", Step { product: product.clone(), channel, step: "signature", detail: if signed { "signed" } else { "unsigned" }.to_string() });
        let view = catalog.view(&product, channel, Platform::current());
        let asked = version.is_some();
        let (version, artifact) = match version.as_deref() {
            Some(wanted) => {
                let release = catalog.release_of(&product, channel, wanted).ok_or_else(|| format!("{product} {wanted} is not in the catalogue"))?;
                let artifact = release.artifact_for(Platform::current()).ok_or_else(|| format!("the catalogue offers this computer nothing for {product} {wanted}"))?;
                (release.version.as_str(), artifact)
            }
            None => {
                let (Availability::Available, Some(version), Some(artifact)) = (view.availability, view.version, view.artifact) else {
                    return Err(format!("the catalogue offers this computer nothing for {product}"));
                };
                (version, artifact)
            }
        };
        let _ = app.emit("install-step", Step { product: product.clone(), channel, step: "pick", detail: artifact.file.clone() });
        let mut last = u64::MAX;
        let done = hub.install_from_stepped(&catalog, &product, channel, version, artifact, &mut |have, total| {
            let step = (have * 100).checked_div(total).unwrap_or(0);
            if step != last {
                last = step;
                let _ = app.emit("install-progress", Progress { product: product.clone(), channel, have, total });
            }
        }, &mut |step, detail| {
            let _ = app.emit("install-step", Step { product: product.clone(), channel, step, detail });
        })
        .map_err(text)?;
        if asked {
            hub.hold_if_older(&catalog, &product, channel, &done.current.version).map_err(text)?;
        }
        Ok(done)
    })
    .await
    .map_err(text)?
}

#[tauri::command]
fn policy() -> Result<Option<serde_json::Value>, String> {
    Ok(hub().policy().map_err(text)?.map(|m| {
        serde_json::json!({
            "managed_by": m.policy.managed_by,
            "system": m.system,
            "path": m.path,
            "locked": m.policy.locked(),
            "catalog": m.policy.catalog,
            "apps": m.policy.apps,
            "channels": m.policy.channels,
            "extensions": m.policy.extensions != Some(false),
            "sideload": m.policy.extensions != Some(false) && m.policy.sideload != Some(false),
        })
    }))
}

const REGISTRY: &str = include_str!("../../catalog/products.json");

fn exts() -> std::collections::BTreeMap<String, String> {
    formportal_core::files::extensions_from_registry(REGISTRY)
}

static FILES_LOCK: Mutex<()> = Mutex::new(());
static LISTS_LOCK: Mutex<()> = Mutex::new(());

fn watch_saves(app: AppHandle) {
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_secs(3));
        let kept = {
            let _held = FILES_LOCK.lock();
            hub().keep_saved(&exts(), 2)
        };
        if let Ok(kept) = kept {
            if !kept.is_empty() {
                let _ = app.emit("versions-kept", kept);
            }
        }
    });
}

#[tauri::command]
async fn files_scan(query: Option<String>) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let _held = FILES_LOCK.lock();
        let scan = hub().scan_files(&exts(), query.as_deref()).map_err(text)?;
        Ok(serde_json::json!({ "scan": scan, "suggested": formportal_core::files::suggested_folder(), "opens": exts() }))
    })
    .await
    .map_err(text)?
}

#[tauri::command]
async fn folder_pick(app: AppHandle) -> Option<String> {
    use tauri_plugin_dialog::DialogExt;
    let start = formportal_core::files::suggested_folder();
    let (tx, rx) = std::sync::mpsc::channel();
    app.dialog().file().set_title("Choose a folder of Form projects").set_directory(if start.is_dir() { start } else { std::path::PathBuf::from(std::env::var_os("HOME").unwrap_or_default()) }).pick_folder(move |picked| {
        let _ = tx.send(picked.and_then(|p| p.into_path().ok()).map(|p| p.to_string_lossy().to_string()));
    });
    tauri::async_runtime::spawn_blocking(move || rx.recv().ok().flatten()).await.ok().flatten()
}

#[tauri::command]
async fn folder_add(path: String, keep_versions: bool, create: bool) -> Result<formportal_core::files::Folder, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let _held = FILES_LOCK.lock();
        hub().add_folder(std::path::Path::new(&path), keep_versions, create).map_err(text)
    })
    .await
    .map_err(text)?
}

#[tauri::command]
async fn folder_remove(path: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let _held = FILES_LOCK.lock();
        hub().remove_folder(std::path::Path::new(&path)).map_err(text)
    })
    .await
    .map_err(text)?
}

#[tauri::command]
async fn file_open(path: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || hub().open_file(std::path::Path::new(&path), &exts()).map(|(product, _)| product).map_err(text)).await.map_err(text)?
}

#[tauri::command]
async fn file_versions(path: String, action: Option<String>, version: Option<String>) -> Result<Vec<formportal_core::files::Version>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let _held = FILES_LOCK.lock();
        let hub = hub();
        let p = std::path::Path::new(&path);
        match action.as_deref() {
            Some("save") => {
                hub.save_version(p).map_err(text)?;
            }
            Some("revert") => {
                hub.revert_file(p, version.as_deref().unwrap_or_default()).map_err(text)?;
            }
            _ => {}
        }
        hub.file_versions(p).map_err(text)
    })
    .await
    .map_err(text)?
}

fn sibling(url: &str, name: &str) -> String {
    match url.rsplit_once('/') {
        Some((dir, _)) => format!("{dir}/{name}"),
        None => name.to_string(),
    }
}

#[tauri::command]
async fn fonts_view(url: String, allow_unsigned: bool) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let hub = hub();
        let shelf = hub.font_library(&sibling(&url, "fonts.json"), allow_unsigned);
        let updates = hub.font_updates(&shelf.index).map_err(text)?;
        Ok(serde_json::json!({ "index": shelf.index, "index_error": null, "store": shelf.reached, "store_note": shelf.missed, "installed": hub.fonts_installed().map_err(text)?, "updates": updates, "folder": formportal_core::fonts::font_dir() }))
    })
    .await
    .map_err(text)?
}

#[tauri::command]
async fn font_install(id: String, style: Option<String>, url: String, allow_unsigned: bool) -> Result<Vec<formportal_core::fonts::InstalledFont>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let hub = hub();
        let index = hub.font_library(&sibling(&url, "fonts.json"), allow_unsigned).index;
        hub.install_font(&index, &id, style.as_deref(), &mut |_, _| {}).map_err(text)
    })
    .await
    .map_err(text)?
}

#[tauri::command]
async fn font_pick(app: AppHandle) -> Option<String> {
    use tauri_plugin_dialog::DialogExt;
    let (tx, rx) = std::sync::mpsc::channel();
    app.dialog().file().set_title("Choose a font file (TTF or OTF)").add_filter("Fonts", &["ttf", "otf", "ttc"]).pick_file(move |picked| {
        let _ = tx.send(picked.and_then(|p| p.into_path().ok()).map(|p| p.to_string_lossy().to_string()));
    });
    tauri::async_runtime::spawn_blocking(move || rx.recv().ok().flatten()).await.ok().flatten()
}

#[tauri::command]
async fn font_add(path: String, rights_confirmed: bool) -> Result<formportal_core::fonts::InstalledFont, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let _held = LISTS_LOCK.lock();
        hub().add_own_font(std::path::Path::new(&path), rights_confirmed).map_err(text)
    })
    .await
    .map_err(text)?
}

#[tauri::command]
async fn font_remove(family: String, style: Option<String>) -> Result<usize, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let _held = LISTS_LOCK.lock();
        hub().remove_font(&family, style.as_deref()).map(|gone| gone.len()).map_err(text)
    })
    .await
    .map_err(text)?
}

#[tauri::command]
async fn font_web(source: String) -> Result<formportal_core::fonts::WebCatalogue, String> {
    tauri::async_runtime::spawn_blocking(move || formportal_core::fonts::web_catalogue(&source).map_err(text)).await.map_err(text)?
}

#[tauri::command]
async fn font_web_family(source: String, id: String) -> Result<formportal_core::fonts::WebFamilyDetail, String> {
    tauri::async_runtime::spawn_blocking(move || formportal_core::fonts::web_family(&source, &id).map_err(text)).await.map_err(text)?
}

#[tauri::command]
async fn font_web_preview(source: String, id: String, weight: u16, italic: bool) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || formportal_core::fonts::web_preview(&source, &id, weight, italic).map_err(text)).await.map_err(text)?
}

#[tauri::command]
async fn font_web_install(source: String, id: String) -> Result<Vec<formportal_core::fonts::InstalledFont>, String> {
    tauri::async_runtime::spawn_blocking(move || hub().install_web_font(&source, &id).map_err(text)).await.map_err(text)?
}

#[tauri::command]
async fn media_view(url: String, allow_unsigned: bool) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let hub = hub();
        let shelf = hub.media_library(&sibling(&url, "media.json"), allow_unsigned);
        let credits: Vec<String> = shelf.index.items.iter().map(formportal_core::media::credit_line).collect();
        Ok(serde_json::json!({ "index": shelf.index, "credits": credits, "index_error": null, "store": shelf.reached, "store_note": shelf.missed, "saved": hub.saved_media().map_err(text)?, "library": formportal_core::media::library_dir() }))
    })
    .await
    .map_err(text)?
}

#[tauri::command]
async fn media_save(id: String, use_template: bool, url: String, allow_unsigned: bool) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let hub = hub();
        let index = hub.media_library(&sibling(&url, "media.json"), allow_unsigned).index;
        if use_template {
            let path = hub.use_template(&index, &id, None, &mut |_, _| {}).map_err(text)?;
            let opened = hub.open_file(&path, &exts()).ok().map(|(p, _)| p);
            return Ok(serde_json::json!({ "copied_to": path, "opened_with": opened }));
        }
        Ok(serde_json::json!({ "saved": hub.save_media(&index, &id, &mut |_, _| {}).map_err(text)? }))
    })
    .await
    .map_err(text)?
}

#[tauri::command]
async fn media_remove(id: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let _held = LISTS_LOCK.lock();
        hub().remove_media(&id).map(|_| ()).map_err(text)
    })
    .await
    .map_err(text)?
}

#[tauri::command]
async fn media_thumb(url: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || hub().thumbnail_data_url(&url).map_err(text))
    .await
    .map_err(text)?
}

#[tauri::command]
fn templates_kept() -> Result<Option<formportal_core::templates::TemplatesView>, String> {
    hub().templates_kept().map_err(text)
}

#[tauri::command]
async fn templates_fetch() -> Result<formportal_core::templates::TemplatesView, String> {
    tauri::async_runtime::spawn_blocking(move || hub().templates_fetch().map_err(text))
    .await
    .map_err(text)?
}

#[tauri::command]
async fn templates_download(id: String) -> Result<formportal_core::templates::TemplateDownload, String> {
    tauri::async_runtime::spawn_blocking(move || hub().templates_download(&id, &mut |_, _| {}).map_err(text))
    .await
    .map_err(text)?
}

#[tauri::command]
async fn templates_preview(path: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || hub().templates_preview(&path).map_err(text))
    .await
    .map_err(text)?
}

#[tauri::command]
async fn templates_reveal(path: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || hub().templates_reveal(std::path::Path::new(&path)).map_err(text)).await.map_err(text)?
}

fn ctx(url: String, allow_unsigned: bool) -> formportal_cli::ops::Ctx {
    formportal_cli::ops::Ctx { portal: hub(), source: url, allow_unsigned }
}

#[tauri::command]
async fn learn_view(url: String, allow_unsigned: bool) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || formportal_cli::ops::learn(&ctx(url, allow_unsigned), &serde_json::json!({})).map_err(text)).await.map_err(text)?
}

#[tauri::command]
async fn learn_mark(id: String, step: Option<u64>, done: bool, reset: bool, url: String, allow_unsigned: bool) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let args = serde_json::json!({ "id": id, "step": step, "done": done, "reset": reset });
        formportal_cli::ops::learn_progress(&ctx(url, allow_unsigned), &args).map_err(text)
    })
    .await
    .map_err(text)?
}

#[tauri::command]
async fn assistant_agents() -> Result<Vec<formportal_core::assistant::AgentCli>, String> {
    tauri::async_runtime::spawn_blocking(formportal_core::assistant::assistant_agents).await.map_err(text)
}

#[tauri::command]
async fn assistant_ask(client: String, question: String, url: String, allow_unsigned: bool) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let exe = std::env::current_exe().map_err(text)?;
        let args = serde_json::json!({ "client": client, "question": question });
        formportal_cli::ops::ask(&ctx(url, allow_unsigned), &args, exe, vec!["mcp".to_string(), "--read-only".to_string()], formportal_cli::mcp::read_only_tools()).map_err(text)
    })
    .await
    .map_err(text)?
}

fn providers_view() -> Result<serde_json::Value, String> {
    let prefs = hub().preferences().map_err(text)?;
    let providers = prefs.providers.clone().normalised();
    Ok(serde_json::json!({ "providers": providers, "assistant": prefs.assistant, "keys": formportal_core::providers::key_views(&providers) }))
}

#[tauri::command]
async fn model_providers() -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(providers_view).await.map_err(text)?
}

#[tauri::command]
async fn model_providers_set(providers: formportal_core::providers::Providers, assistant: formportal_core::providers::Assistant) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let providers = providers.normalised();
        providers.check().map_err(text)?;
        let hub = hub();
        let mut own = Preferences::load(hub.root()).map_err(text)?;
        own.providers = providers;
        own.assistant = assistant;
        own.save(hub.root()).map_err(text)?;
        providers_view()
    })
    .await
    .map_err(text)?
}

#[tauri::command]
async fn model_key_set(id: String, key: String) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        formportal_core::providers::key_set(&id, &key).map_err(text)?;
        providers_view()
    })
    .await
    .map_err(text)?
}

#[tauri::command]
async fn model_key_clear(id: String) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        formportal_core::providers::key_clear(&id).map_err(text)?;
        providers_view()
    })
    .await
    .map_err(text)?
}

#[tauri::command]
async fn model_list(id: String) -> Result<Vec<formportal_core::providers::Model>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let providers = hub().preferences().map_err(text)?.providers.normalised();
        let provider = providers.get(&id).cloned().ok_or_else(|| format!("there is no provider {id:?}"))?;
        formportal_core::providers::models(&provider).map_err(text)
    })
    .await
    .map_err(text)?
}

#[tauri::command]
async fn model_ask(question: String, provider: Option<String>, url: String, allow_unsigned: bool) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let args = serde_json::json!({ "question": question, "provider": provider });
        formportal_cli::ops::ask_provider(&ctx(url, allow_unsigned), &args).map_err(text)
    })
    .await
    .map_err(text)?
}

#[tauri::command]
async fn ollama_found() -> Result<bool, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let on_path = formportal_core::programs::find("ollama").is_some();
        let providers = hub().preferences().map(|p| p.providers.normalised()).unwrap_or_default();
        Ok(on_path || providers.get("ollama").is_some_and(formportal_core::providers::ollama_answers))
    })
    .await
    .map_err(text)?
}

#[tauri::command]
async fn storage() -> Result<formportal_core::files::Storage, String> {
    tauri::async_runtime::spawn_blocking(|| hub().storage().map_err(text)).await.map_err(text)?
}

#[tauri::command]
async fn app_agents(product: String, channel: Channel) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let hub = hub();
        let surface = hub.agent_surface(&product, channel).map_err(text)?;
        let declared = surface.is_some() || matches!(hub.agent_manifest(&product, channel), Ok(Some(m)) if m.mcp);
        Ok(serde_json::json!({
            "surface": surface.is_some(),
            "declared": declared,
            "server_name": formportal_core::agents::server_name(&product, channel),
            "clients": if surface.is_some() { serde_json::to_value(hub.agent_clients(&product, channel)).unwrap_or_default() } else { serde_json::json!([]) },
        }))
    })
    .await
    .map_err(text)?
}

#[tauri::command]
async fn connect_agents(product: String, channel: Channel, disconnect: bool) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let launcher = formportal_core::agents::Launcher::current().map_err(text)?;
        let clients = hub().connect_agents(&product, channel, &formportal_core::agents::CLIENTS, &launcher, !disconnect).map_err(text)?;
        Ok(serde_json::json!({ "clients": clients }))
    })
    .await
    .map_err(text)?
}

#[tauri::command]
async fn app_mcp_check(product: String, channel: Channel) -> Result<formportal_core::mcp_check::McpCheck, String> {
    tauri::async_runtime::spawn_blocking(move || hub().check_app_mcp(&product, channel)).await.map_err(text)
}

#[tauri::command]
async fn own_agents()-> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let launcher = formportal_core::agents::Launcher::installed().map_err(text)?;
        let clients = if cfg!(debug_assertions) { formportal_core::agents::own_clients(&launcher) } else { formportal_core::agents::repoint_own(&launcher) };
        Ok(serde_json::json!({ "clients": clients }))
    })
    .await
    .map_err(text)?
}

#[tauri::command]
async fn connect_own(client: formportal_core::agents::Client, disconnect: bool) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let launcher = formportal_core::agents::Launcher::installed().map_err(text)?;
        let clients = formportal_core::agents::connect_own(&[client], &launcher, !disconnect).map_err(text)?;
        Ok(serde_json::json!({ "clients": clients }))
    })
    .await
    .map_err(text)?
}

fn app_mcp_from_args() -> Option<i32> {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) != Some("app-mcp") {
        return None;
    }
    let product = args.get(2).cloned().unwrap_or_default();
    let channel = match (args.get(3).map(String::as_str), args.get(4)) {
        (Some("--channel"), Some(name)) => match serde_json::from_value::<Channel>(serde_json::json!(name)) {
            Ok(channel) => channel,
            Err(_) => {
                eprintln!("FormPortal app-mcp: there is no channel {name:?}");
                return Some(2);
            }
        },
        _ => Channel::Stable,
    };
    Some(match hub().run_app_mcp(&product, channel) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("FormPortal app-mcp: {e}");
            1
        }
    })
}

#[tauri::command]
async fn still_open(product: String, channel: Channel) -> Result<Vec<u32>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let hub = hub();
        let current = hub.state().ok().and_then(|s| s.installs.into_iter().find(|i| i.product == product && i.channel == channel)).map(|i| i.current.path);
        hub.running(&product, channel).into_iter().filter(|r| current.as_ref().map(|c| !r.path.starts_with(c)).unwrap_or(true)).map(|r| r.pid).collect()
    })
    .await
    .map_err(text)
}

#[tauri::command]
fn open_web(url: String) -> Result<(), String> {
    if !formportal_core::links::may_open(&url) {
        return Err("FormPortal opens only the formai.tools download page, GitHub sign-in, the Form family's repositories and your shared libraries".to_string());
    }
    #[cfg(target_os = "macos")]
    let mut command = std::process::Command::new("open");
    #[cfg(target_os = "windows")]
    let mut command = std::process::Command::new("explorer");
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let mut command = std::process::Command::new("xdg-open");
    formportal_core::launch::outside(&mut command);
    command.arg(&url).spawn().map(|_| ()).map_err(|e| format!("the browser could not be opened: {e}"))
}

#[tauri::command]
async fn open(product: String, channel: Channel) -> Result<u32, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut started = hub().start(&product, channel).map_err(text)?;
        match started.left_early(formportal_core::launch::SETTLE) {
            Some(message) => Err(message),
            None => Ok(started.pid),
        }
    })
    .await
    .map_err(text)?
}

#[tauri::command]
async fn rollback(app: AppHandle, product: String, channel: Channel) -> Result<Install, String> {
    tauri::async_runtime::spawn_blocking(move || {
        hub().rollback_stepped(&product, channel, &mut |step, detail| {
            let _ = app.emit("install-step", Step { product: product.clone(), channel, step, detail });
        })
        .map_err(text)
    })
    .await
    .map_err(text)?
}

#[tauri::command]
async fn remove(product: String, channel: Channel) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || hub().uninstall(&product, channel).map_err(text)).await.map_err(text)?
}

#[tauri::command]
async fn updates(url: String, allow_unsigned: bool) -> Result<Vec<Update>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let hub = hub();
        let catalog = recent_catalog(&hub, &url, allow_unsigned).map_err(text)?;
        hub.updates(&catalog, Platform::current()).map_err(text)
    })
    .await
    .map_err(text)?
}

#[tauri::command]
async fn auto_update(app: AppHandle, url: String, allow_unsigned: bool) -> Result<Vec<UpdateOutcome>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let hub = hub();
        let catalog = recent_catalog(&hub, &url, allow_unsigned).map_err(text)?;
        let mut last = u64::MAX;
        hub.apply_updates(&catalog, Platform::current(), true, &mut |product, channel, have, total| {
            let step = (have * 100).checked_div(total).unwrap_or(0);
            if step != last {
                last = step;
                let _ = app.emit("install-progress", Progress { product: product.to_string(), channel, have, total });
            }
        })
        .map_err(text)
    })
    .await
    .map_err(text)?
}

#[tauri::command]
async fn repair(url: String, allow_unsigned: bool, fix: bool) -> Result<formportal_core::repair::Report, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let hub = hub();
        let catalog = recent_catalog(&hub, &url, allow_unsigned).ok();
        hub.repair(catalog.as_ref(), Platform::current(), fix, &mut |_, _, _, _| {}).map_err(text)
    })
    .await
    .map_err(text)?
}

#[tauri::command]
async fn file_preview(path: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || hub().preview_data_url(std::path::Path::new(&path)).map_err(text)).await.map_err(text)?
}

#[tauri::command]
async fn file_text(path: String) -> Result<Option<formportal_core::files::TextFacts>, String> {
    tauri::async_runtime::spawn_blocking(move || hub().file_text(std::path::Path::new(&path), &exts()).map_err(text)).await.map_err(text)?
}

#[tauri::command]
async fn file_hash(path: String) -> Result<formportal_core::files::FileHash, String> {
    tauri::async_runtime::spawn_blocking(move || hub().file_hash(std::path::Path::new(&path), &exts()).map_err(text)).await.map_err(text)?
}

#[tauri::command]
async fn file_download(path: String) -> Result<formportal_core::files::Downloaded, String> {
    tauri::async_runtime::spawn_blocking(move || hub().file_download(std::path::Path::new(&path), &exts()).map_err(text)).await.map_err(text)?
}

#[tauri::command]
async fn file_download_reveal(path: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || formportal_core::files::show_download(std::path::Path::new(&path)).map_err(text)).await.map_err(text)?
}

#[tauri::command]
fn later_list() -> Result<Vec<String>, String> {
    hub().later().map(|l| l.into_iter().collect()).map_err(text)
}

#[tauri::command]
fn update_later(product: String, channel: Channel, on: bool) -> Result<Vec<String>, String> {
    hub().set_later(&product, channel, on).map(|l| l.into_iter().collect()).map_err(text)
}

#[tauri::command]
async fn closes_first(product: String, channel: Channel, url: String, allow_unsigned: bool) -> Result<Vec<u32>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let hub = hub();
        let catalog = recent_catalog(&hub, &url, allow_unsigned).map_err(text)?;
        let Some(artifact) = catalog.view(&product, channel, Platform::current()).artifact else { return Ok(Vec::new()) };
        Ok(hub.setup_would_end(&product, artifact).map_err(text)?.into_iter().map(|r| r.pid).collect())
    })
    .await
    .map_err(text)?
}

#[tauri::command]
fn web_plan(url: String) -> Result<formportal_core::web::WebPlan, String> {
    hub().web_plan(&url, &exts()).map_err(text)
}

#[tauri::command]
async fn web_fetch(url: String) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let hub = hub();
        let plan = hub.web_plan(&url, &exts()).map_err(text)?;
        let path = hub.fetch_web_file(&plan, &mut |_, _| {}).map_err(text)?;
        let opened = hub.open_file(&path, &exts()).ok().map(|(p, _)| p);
        Ok(serde_json::json!({ "saved": path, "product": plan.product, "opened_with": opened }))
    })
    .await
    .map_err(text)?
}

#[derive(Serialize)]
struct ExtensionsView {
    index: Option<ExtensionIndex>,
    index_error: Option<String>,
    store: Option<String>,
    store_note: Option<String>,
    installed: Vec<InstalledExtension>,
}

#[tauri::command]
async fn extensions(allow_unsigned: bool) -> Result<ExtensionsView, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let hub = hub();
        let shelf = hub.extension_library(&default_index(), allow_unsigned);
        Ok(ExtensionsView { index: shelf.index, index_error: shelf.missed, store: shelf.reached, store_note: None, installed: hub.extensions_installed().map_err(text)? })
    })
    .await
    .map_err(text)?
}

#[tauri::command]
async fn extension_install(id: Option<String>, path: Option<String>, allow_unsigned: bool) -> Result<InstalledExtension, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let hub = hub();
        let shelf = hub.extension_library(&default_index(), allow_unsigned);
        let index = shelf.index.ok_or_else(|| format!("the extension index could not be read: {}", shelf.missed.unwrap_or_default()));
        match (id, path) {
            (_, Some(path)) => hub.install_extension_file(std::path::Path::new(&path), index.as_ref().ok(), allow_unsigned).map_err(text),
            (Some(id), None) => hub.install_extension(&index.map_err(text)?, &id, allow_unsigned, &mut |_, _| {}).map_err(text),
            (None, None) => Err("give an extension id or a package file".to_string()),
        }
    })
    .await
    .map_err(text)?
}

#[tauri::command]
async fn extension_remove(product: String, id: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let _held = LISTS_LOCK.lock();
        hub().remove_extension(&product, &id).map_err(text)
    })
    .await
    .map_err(text)?
}

#[tauri::command]
async fn extension_enable(product: String, id: String, enabled: bool) -> Result<InstalledExtension, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let _held = LISTS_LOCK.lock();
        hub().enable_extension(&product, &id, enabled).map_err(text)
    })
    .await
    .map_err(text)?
}

#[derive(Serialize)]
struct SelfUpdate {
    configured: bool,
    current: String,
    available: Option<String>,
    notes: Option<String>,
    action: formportal_core::selfupdate::Action,
    page: String,
    asks_password: bool,
}

#[derive(Clone, Serialize)]
struct SelfStage {
    version: String,
    step: &'static str,
    have: u64,
    total: u64,
}

fn installed_as() -> formportal_core::selfpackage::Installed {
    use formportal_core::selfpackage::{Installed, Package};
    use tauri::utils::{config::BundleType, platform::bundle_type};
    match bundle_type() {
        Some(BundleType::Deb) => Installed::Package(Package::Deb),
        Some(BundleType::Rpm) => Installed::Package(Package::Rpm),
        Some(BundleType::AppImage) if std::env::var_os("APPIMAGE").is_some() => Installed::AppImage,
        _ => Installed::Unknown,
    }
}

fn fits(update: &tauri_plugin_updater::Update) -> bool {
    !cfg!(target_os = "linux") || installed_as().takes(update.download_url.as_str())
}

fn updater_configured(app: &AppHandle) -> bool {
    app.config().plugins.0.get("updater").and_then(|u| u.get("pubkey")).and_then(|k| k.as_str()).map(|k| !k.trim().is_empty()).unwrap_or(false)
}

async fn in_place(app: &AppHandle) -> Option<(String, Option<String>)> {
    if !updater_configured(app) || formportal_core::host::sandboxed() {
        return None;
    }
    let update = app.updater().ok()?.check().await.ok()??;
    if !fits(&update) {
        return None;
    }
    Some((update.version.clone(), update.body.clone()))
}

#[tauri::command]
async fn self_update_check(app: AppHandle, url: String, allow_unsigned: bool) -> Result<SelfUpdate, String> {
    let current = app.package_info().version.to_string();
    let running = current.clone();
    let newer = tauri::async_runtime::spawn_blocking(move || recent_catalog(&hub(), &url, allow_unsigned).map(|catalog| formportal_core::selfupdate::newer(&catalog, Platform::current(), &running)))
        .await
        .map_err(text)??;
    let configured = updater_configured(&app);
    let feed = if newer.is_some() { in_place(&app).await } else { None };
    let action = formportal_core::selfupdate::action(newer.as_ref(), feed.as_ref().map(|(version, _)| version.as_str()));
    let page = newer.as_ref().map(|n| n.page.clone()).unwrap_or_else(|| formportal_core::selfupdate::DOWNLOAD_PAGE.to_string());
    let asks_password = action == formportal_core::selfupdate::Action::Install && matches!(installed_as(), formportal_core::selfpackage::Installed::Package(_));
    Ok(SelfUpdate { configured, current, available: newer.map(|n| n.version), notes: feed.and_then(|(_, notes)| notes), action, page, asks_password })
}

#[tauri::command]
async fn self_update_install(app: AppHandle) -> Result<(), String> {
    if !updater_configured(&app) {
        return Err("FormPortal's own updates are not set up in this build yet".to_string());
    }
    let Some(update) = app.updater().map_err(text)?.check().await.map_err(text)? else {
        return Err("FormPortal's update feed offers no newer version to install in place; get it from formai.tools/download".to_string());
    };
    if !fits(&update) {
        return Err("FormPortal's update feed has no file for the way this copy was installed; get it from formai.tools/download".to_string());
    }
    let version = update.version.clone();
    let (mut have, mut shown) = (0u64, u64::MAX);
    let bytes = update
        .download(
            |chunk, total| {
                have += chunk as u64;
                let total = total.unwrap_or(0);
                let percent = (have * 100).checked_div(total).unwrap_or(0);
                if percent != shown {
                    shown = percent;
                    let _ = app.emit("self-update", SelfStage { version: version.clone(), step: "download", have, total });
                }
            },
            || {},
        )
        .await
        .map_err(|e| format!("FormPortal {version} could not be downloaded: {e}"))?;
    let _ = app.emit("self-update", SelfStage { version: version.clone(), step: "install", have, total: have });
    match installed_as() {
        formportal_core::selfpackage::Installed::Package(package) => {
            let folder = hub().root().join("downloads");
            tauri::async_runtime::spawn_blocking(move || formportal_core::selfpackage::install(package, &bytes, &version, &folder)).await.map_err(text)?.map_err(text)?;
        }
        _ => update.install(bytes).map_err(|e| format!("FormPortal {version} could not be installed in place: {e}"))?,
    }
    app.restart()
}

struct PendingPackage(Mutex<Option<String>>);

fn package_arg<I: IntoIterator<Item = String>>(args: I) -> Option<String> {
    args.into_iter().skip(1).find(|a| a.to_lowercase().ends_with(".formpkg"))
}

#[tauri::command]
fn launch_package(pending: State<'_, PendingPackage>) -> Option<String> {
    pending.0.lock().ok().and_then(|mut slot| slot.take())
}

#[tauri::command]
fn preferences() -> Result<Preferences, String> {
    hub().preferences().map_err(text)
}

#[tauri::command]
fn apps_folder() -> serde_json::Value {
    let hub = hub();
    let custom = hub.preferences().ok().and_then(|p| p.apps_folder).is_some();
    serde_json::json!({ "path": hub.apps_dir(), "default": hub.root().join("apps"), "custom": custom })
}

#[tauri::command]
async fn apps_folder_pick(app: AppHandle) -> Option<String> {
    use tauri_plugin_dialog::DialogExt;
    let start = hub().apps_dir();
    let (tx, rx) = std::sync::mpsc::channel();
    let mut dialog = app.dialog().file().set_title("Choose where FormPortal puts apps");
    if let Some(existing) = start.ancestors().find(|p| p.is_dir()) {
        dialog = dialog.set_directory(existing);
    }
    dialog.pick_folder(move |picked| {
        let _ = tx.send(picked.and_then(|p| p.into_path().ok()).map(|p| p.to_string_lossy().to_string()));
    });
    tauri::async_runtime::spawn_blocking(move || rx.recv().ok().flatten()).await.ok().flatten()
}

#[tauri::command]
async fn apps_folder_move(path: Option<String>) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || hub().move_apps(path.as_deref().map(std::path::Path::new)).map_err(text)).await.map_err(text)??;
    Ok(apps_folder())
}

fn place_of(place: &str) -> Result<formportal_core::places::Place, String> {
    formportal_core::places::Place::parse(place).ok_or_else(|| format!("{place:?} is not apps, files, extensions, stock or fonts"))
}

#[tauri::command]
fn places() -> Result<Vec<formportal_core::places::PlaceView>, String> {
    hub().places().map_err(text)
}

#[tauri::command]
fn place_check(path: String) -> Result<String, String> {
    formportal_core::places::parse(&path).map(|p| p.to_string_lossy().into_owned()).map_err(text)
}

#[tauri::command]
async fn place_set(place: String, path: Option<String>) -> Result<Vec<formportal_core::places::PlaceView>, String> {
    let place = place_of(&place)?;
    tauri::async_runtime::spawn_blocking(move || hub().set_place(place, path.as_deref()).map_err(text)).await.map_err(text)?
}

#[tauri::command]
async fn place_pick(app: AppHandle, place: String, product: Option<String>) -> Result<Option<String>, String> {
    use tauri_plugin_dialog::DialogExt;
    let which = place_of(&place)?;
    let hub = hub();
    let start = match &product {
        Some(id) => hub.app_dir(id),
        None => hub.place_dir(which),
    };
    let title = match (which, &product) {
        (_, Some(_)) => "Choose where this app goes",
        (formportal_core::places::Place::Apps, None) => "Choose where FormPortal keeps your Form apps",
        (formportal_core::places::Place::Files, None) => "Choose where your Form projects go",
        (formportal_core::places::Place::Extensions, None) => "Choose where extensions and plugins go",
        (formportal_core::places::Place::Stock, None) => "Choose where stock media goes",
        (formportal_core::places::Place::Fonts, None) => "Choose where fonts go",
    };
    let (tx, rx) = std::sync::mpsc::channel();
    let mut dialog = app.dialog().file().set_title(title);
    if let Some(existing) = start.ancestors().find(|p| p.is_dir()) {
        dialog = dialog.set_directory(existing);
    }
    dialog.pick_folder(move |picked| {
        let _ = tx.send(picked.and_then(|p| p.into_path().ok()).map(|p| p.to_string_lossy().to_string()));
    });
    Ok(tauri::async_runtime::spawn_blocking(move || rx.recv().ok().flatten()).await.ok().flatten())
}

#[tauri::command]
fn app_folder(product: String) -> serde_json::Value {
    let hub = hub();
    let custom = hub.preferences().ok().is_some_and(|p| p.app_folders.contains_key(&product));
    let installed = hub.state().ok().and_then(|s| s.installs.into_iter().find(|i| i.product == product).and_then(|i| i.current.path.parent().and_then(|c| c.parent()).map(std::path::Path::to_path_buf)));
    serde_json::json!({ "product": product, "path": installed.unwrap_or_else(|| hub.app_dir(&product).join(&product)), "folder": hub.app_dir(&product), "default": hub.apps_dir(), "custom": custom })
}

#[tauri::command]
async fn app_folder_move(product: String, path: Option<String>) -> Result<serde_json::Value, String> {
    let id = product.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let target = path.as_deref().map(formportal_core::places::check).transpose().map_err(text)?;
        hub().move_app(&id, target.as_deref()).map_err(text)
    })
    .await
    .map_err(text)??;
    Ok(app_folder(product))
}

#[tauri::command]
fn graphics() -> Result<formportal_core::graphics::GraphicsView, String> {
    Ok(formportal_core::graphics::view(hub().preferences().map_err(text)?.graphics))
}

#[tauri::command]
fn agent_access() -> formportal_core::access::Access {
    formportal_core::access::read(hub().root())
}

#[tauri::command]
fn set_agent_access(choice: String) -> Result<formportal_core::access::Access, String> {
    let choice = formportal_core::access::Choice::parse(&choice).ok_or_else(|| format!("{choice:?} is not ask, allowed or blocked"))?;
    formportal_core::access::set(hub().root(), choice).map_err(text)
}

#[tauri::command]
fn set_preferences(preferences: Preferences) -> Result<(), String> {
    hub().set_preferences(&preferences).map_err(text)?;
    sync_login()
}

#[tauri::command]
async fn github_status() -> Result<formportal_core::github::Status, String> {
    tauri::async_runtime::spawn_blocking(|| formportal_core::github::status().map_err(text)).await.map_err(text)?
}

#[tauri::command]
async fn github_start(share: bool) -> Result<formportal_core::github::DeviceCode, String> {
    use formportal_core::github::{start, SHARE_SCOPE, SIGN_IN_SCOPE};
    let scope = if share { format!("{SIGN_IN_SCOPE} {SHARE_SCOPE}") } else { SIGN_IN_SCOPE.to_string() };
    tauri::async_runtime::spawn_blocking(move || start(&scope).map_err(text)).await.map_err(text)?
}

#[tauri::command]
async fn github_poll(device_code: String, interval: u64) -> Result<formportal_core::github::Poll, String> {
    tauri::async_runtime::spawn_blocking(move || formportal_core::github::poll(&device_code, interval).map_err(text)).await.map_err(text)?
}

#[tauri::command]
async fn github_sign_out() -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(|| formportal_core::github::sign_out().map_err(text)).await.map_err(text)?
}

#[tauri::command]
async fn provider_keys() -> Vec<formportal_core::keys::KeyState> {
    tauri::async_runtime::spawn_blocking(formportal_core::keys::list).await.unwrap_or_default()
}

#[tauri::command]
async fn provider_key_set(provider: String, key: String) -> Result<Vec<formportal_core::keys::KeyState>, String> {
    tauri::async_runtime::spawn_blocking(move || formportal_core::keys::set(&provider, &key).map(|()| formportal_core::keys::list()).map_err(text)).await.map_err(text)?
}

#[tauri::command]
async fn provider_key_clear(provider: String) -> Result<Vec<formportal_core::keys::KeyState>, String> {
    tauri::async_runtime::spawn_blocking(move || formportal_core::keys::clear(&provider).map(|()| formportal_core::keys::list()).map_err(text)).await.map_err(text)?
}

#[tauri::command]
async fn github_start_fork() -> Result<formportal_core::github::DeviceCode, String> {
    use formportal_core::github::{start, FORK_SCOPE, SIGN_IN_SCOPE};
    let scope = format!("{SIGN_IN_SCOPE} {FORK_SCOPE}");
    tauri::async_runtime::spawn_blocking(move || start(&scope).map_err(text)).await.map_err(text)?
}

#[tauri::command]
async fn github_fork() -> Result<formportal_core::github::Fork, String> {
    tauri::async_runtime::spawn_blocking(|| formportal_core::github::fork_registry().map_err(text)).await.map_err(text)?
}

#[tauri::command]
async fn stock_sources() -> Vec<formportal_core::stock::SourceInfo> {
    tauri::async_runtime::spawn_blocking(formportal_core::stock::sources).await.unwrap_or_default()
}

#[tauri::command]
async fn stock_search(source: String, kind: String, query: String, page: u32) -> Result<formportal_core::stock::StockPage, String> {
    tauri::async_runtime::spawn_blocking(move || formportal_core::stock::search(&source, &kind, &query, page).map_err(text)).await.map_err(text)?
}

#[tauri::command]
async fn stock_preview(id: String, which: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || formportal_core::stock::preview_data_url(&id, &which).map_err(text)).await.map_err(text)?
}

#[tauri::command]
async fn stock_save(app: AppHandle, id: String) -> Result<formportal_core::media::Saved, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut last = u64::MAX;
        formportal_core::stock::save(&id, &mut |have, total| {
            let step = (have * 100).checked_div(total).unwrap_or(0);
            if step != last {
                last = step;
                let _ = app.emit("stock-progress", serde_json::json!({ "id": id, "have": have, "total": total }));
            }
        })
        .map_err(text)
    })
    .await
    .map_err(text)?
}

#[tauri::command]
async fn stock_reveal(path: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || formportal_core::stock::show_in_folder(std::path::Path::new(&path)).map_err(text)).await.map_err(text)?
}

#[tauri::command]
async fn shares_view() -> Result<formportal_core::share::SharesView, String> {
    tauri::async_runtime::spawn_blocking(|| hub().shares().map_err(text)).await.map_err(text)?
}

#[tauri::command]
async fn share_folder(folder: String, invite: Vec<String>) -> Result<formportal_core::share::SyncReport, String> {
    tauri::async_runtime::spawn_blocking(move || hub().share_folder(std::path::Path::new(&folder), &invite).map_err(text)).await.map_err(text)?
}

#[tauri::command]
async fn share_send(folder: String) -> Result<formportal_core::share::SyncReport, String> {
    tauri::async_runtime::spawn_blocking(move || hub().share_send(std::path::Path::new(&folder)).map_err(text)).await.map_err(text)?
}

#[tauri::command]
async fn share_accept(id: u64) -> Result<formportal_core::share::SyncReport, String> {
    tauri::async_runtime::spawn_blocking(move || hub().share_accept(id).map_err(text)).await.map_err(text)?
}

#[tauri::command]
async fn share_pull(repo: String) -> Result<formportal_core::share::SyncReport, String> {
    tauri::async_runtime::spawn_blocking(move || hub().share_pull(&repo).map_err(text)).await.map_err(text)?
}

#[tauri::command]
async fn publish_file(file: String, remove: bool) -> Result<formportal_core::share::Published, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let path = std::path::Path::new(&file);
        if remove { hub().unpublish(path) } else { hub().publish(path) }.map_err(text)
    })
    .await
    .map_err(text)?
}

#[tauri::command]
async fn site_upcoming(ask: Option<bool>) -> Result<formportal_core::site::UpcomingView, String> {
    tauri::async_runtime::spawn_blocking(move || hub().upcoming(ask.unwrap_or(false))).await.map_err(text)
}

#[tauri::command]
async fn benchmarks(ask: Option<bool>, again: Option<bool>) -> Result<formportal_core::benchmarks::BenchmarksView, String> {
    tauri::async_runtime::spawn_blocking(move || hub().benchmarks(ask.unwrap_or(false), again.unwrap_or(false))).await.map_err(text)
}

#[tauri::command]
async fn supporter_check(code: Option<String>, ask: Option<bool>) -> Result<formportal_core::site::SupporterView, String> {
    tauri::async_runtime::spawn_blocking(move || hub().supporter(code, ask.unwrap_or(false)).map_err(text)).await.map_err(text)?
}

fn sync_login() -> Result<(), String> {
    let on = hub().preferences().map_err(text)?.open_at_login;
    let program = std::env::var_os("APPIMAGE").map(std::path::PathBuf::from).or_else(|| std::env::current_exe().ok()).ok_or("no program path")?;
    formportal_core::login::sync(on, &program).map_err(text)
}

const SCHEME: &str = "formai://";

struct Pending(Mutex<Option<String>>);

fn target(url: &str) -> Option<String> {
    url.strip_prefix(SCHEME).map(|rest| rest.trim_matches('/').to_string()).filter(|rest| !rest.is_empty())
}

fn route(app: &AppHandle, urls: impl IntoIterator<Item = String>) {
    for url in urls {
        if let Some(link) = target(&url) {
            let _ = app.emit("deep-link", link);
        }
    }
}

#[tauri::command]
fn launch_link(pending: State<'_, Pending>) -> Option<String> {
    pending.0.lock().ok().and_then(|mut slot| slot.take())
}

#[cfg(target_os = "linux")]
const DESKTOP: desktop_entry::Spec = desktop_entry::Spec {
    id: "studio.formai.portal",
    name: "FormPortal",
    comment: "One place to install, open and update every FormAI app.",
    categories: "Utility;PackageManager;",
};

#[cfg(target_os = "linux")]
#[tauri::command]
fn desktop_entry_status(app: AppHandle, state: State<'_, desktop_entry::DesktopEntry>) -> serde_json::Value {
    serde_json::to_value(desktop_entry::status(&app, &state, &DESKTOP)).unwrap_or_default()
}

#[cfg(target_os = "linux")]
#[tauri::command]
fn desktop_entry_set(app: AppHandle, on: bool) -> Result<serde_json::Value, String> {
    desktop_entry::set_enabled(&app, &DESKTOP, on).map(|outcome| serde_json::to_value(outcome).unwrap_or_default())
}

#[cfg(not(target_os = "linux"))]
#[tauri::command]
fn desktop_entry_status() -> serde_json::Value {
    serde_json::json!({ "outcome": "none", "appimage": false, "enabled": false, "path": "" })
}

#[cfg(not(target_os = "linux"))]
#[tauri::command]
fn desktop_entry_set(on: bool) -> Result<serde_json::Value, String> {
    let _ = on;
    Ok(serde_json::json!("none"))
}

fn main() {
    reveal::mark_launch();
    if let Some(code) = app_mcp_from_args() {
        std::process::exit(code);
    }
    let argv: Vec<String> = std::env::args().collect();
    if let Some(code) = formportal_cli::mcp::run_from(&argv[1.min(argv.len())..]) {
        std::process::exit(code);
    }
    #[cfg(target_os = "linux")]
    system_wayland::use_system_wayland();
    migrate::webview_data();
    formportal_core::graphics::for_self(hub().preferences().map(|p| p.graphics).unwrap_or_default());
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
            if let Some(path) = package_arg(argv) {
                let _ = app.emit("package-open", path);
            }
        }))
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .manage(Pending(Mutex::new(None)))
        .manage(PendingPackage(Mutex::new(package_arg(std::env::args()))))
        .setup(|app| {
            #[cfg(target_os = "linux")]
            {
                app.manage(desktop_entry::DesktopEntry::default());
                desktop_entry::sync(app.handle(), &DESKTOP);
            }
            reveal::round_splash(app.handle());
            if let Some(program_dir) = std::env::current_exe().ok().and_then(|exe| exe.parent().map(std::path::Path::to_path_buf)) {
                let _ = hub().settle_apps_folder(&program_dir);
            }
            #[cfg(any(target_os = "linux", all(debug_assertions, windows)))]
            {
                let _ = app.deep_link().register_all();
            }
            let started_with = app.deep_link().get_current().ok().flatten().unwrap_or_default();
            if let Some(link) = started_with.iter().find_map(|url| target(url.as_str())) {
                if let Ok(mut slot) = app.state::<Pending>().0.lock() {
                    *slot = Some(link);
                }
            }
            let assets = app.asset_resolver();
            formportal_core::store::set_reader(move |path| assets.get(path.to_string()).map(|asset| asset.bytes));
            let page = hub().preferences().map(|p| p.page()).unwrap_or("index.html");
            if let Some(config) = app.config().app.windows.iter().find(|w| w.label == "main") {
                let mut config = config.clone();
                config.url = tauri::WebviewUrl::App(page.into());
                let builder = tauri::WebviewWindowBuilder::from_config(app.handle(), &config)?
                    .visible(reveal::BUILD_VISIBLE)
                    .background_color(reveal::BACKGROUND)
                    .decorations(titlebar::decorated())
                    .initialization_script(titlebar::script(titlebar::mode()));
                #[cfg(target_os = "macos")]
                let builder = builder.title_bar_style(tauri::TitleBarStyle::Overlay).hidden_title(true);
                let builder = builder.on_page_load(|window, payload| {
                    ui_scale::apply(window.as_ref());
                    if matches!(payload.event(), tauri::webview::PageLoadEvent::Finished) {
                        traffic_lights::place(&window.as_ref().window());
                    }
                });
                match builder.build() {
                    Ok(window) => {
                        reveal::conceal(&window);
                        traffic_lights::place(&window.as_ref().window());
                    }
                    Err(error) => {
                        if let Some(splash) = app.get_webview_window("splash") {
                            let _ = splash.close();
                        }
                        return Err(error.into());
                    }
                }
            }
            #[cfg(target_os = "macos")]
            {
                app.set_menu(tauri::menu::Menu::default(app.handle())?)?;
                app.on_menu_event(|handle, event| {
                    if let Some(window) = handle.get_webview_window("main") {
                        let _ = window.unminimize();
                        let _ = window.set_focus();
                    }
                    titlebar::forward(handle, event.id().0.as_str());
                });
            }
            std::thread::spawn(formportal_core::programs::warm);
            watch_saves(app.handle().clone());
            let _ = sync_login();
            let handle = app.handle().clone();
            app.deep_link().on_open_url(move |event| route(&handle, event.urls().iter().map(|url| url.to_string())));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            platform, notices, catalog, catalog_kept, installs, install, open, rollback, remove, launch_link, updates, auto_update, preferences, set_preferences, agent_access, set_agent_access,
            extensions, extension_install, extension_remove, extension_enable, launch_package, self_update_check, self_update_install, still_open, open_web, policy, app_agents, app_mcp_check, connect_agents, own_agents, connect_own, files_scan, folder_pick, folder_add, apps_folder, apps_folder_pick, apps_folder_move, places, place_check, place_set, place_pick, app_folder, app_folder_move, graphics,folder_remove, file_open, file_versions, storage, fonts_view, font_install, font_pick, font_add, font_remove, media_view, media_save, media_remove, media_thumb, learn_view, learn_mark, assistant_agents, assistant_ask, repair, later_list, update_later, web_plan, web_fetch, file_preview, github_status, github_start, github_poll, github_sign_out, shares_view, share_folder, share_send, share_accept, share_pull, publish_file, site_upcoming, supporter_check,
            benchmarks,
            closes_first,
            model_providers,
            model_providers_set,
            model_key_set,
            model_key_clear,
            model_list,
            model_ask,
            ollama_found,
            provider_keys,
            provider_key_set,
            provider_key_clear,
            github_start_fork,
            github_fork,
            font_web,
            font_web_family,
            font_web_preview,
            font_web_install,
            templates_kept,
            templates_fetch,
            templates_download,
            templates_preview,
            templates_reveal,
            stock_sources,
            stock_search,
            stock_preview,
            stock_save,
            stock_reveal,
            file_text,
            file_hash,
            file_download,
            file_download_reveal,
            traffic_lights::set_window_title, reveal::app_ready, app_icon::set_app_icon,
            titlebar::titlebar_set,
            titlebar::menu_set,
            desktop_entry_status,
            desktop_entry_set,
            ui_scale::ui_scale_get,
            ui_scale::ui_scale_set
        ])
        .build(tauri::generate_context!())
        .expect("FormPortal could not start")
        .run(|_app, _event| {
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Opened { urls } = &_event {
                for url in urls {
                    if let Ok(path) = url.to_file_path() {
                        let path = path.to_string_lossy().to_string();
                        if path.to_lowercase().ends_with(".formpkg") {
                            if let Ok(mut slot) = _app.state::<PendingPackage>().0.lock() {
                                *slot = Some(path.clone());
                            }
                            let _ = _app.emit("package-open", path);
                        }
                    }
                }
            }
        });
}
