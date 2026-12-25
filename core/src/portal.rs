use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::download::{download_stepped, fetch_bytes, fetch_bytes_mirrored, patiently};
use crate::error::{CoreError, Result};
use crate::{agents, installers, launch, process};
use crate::releases::{COMPILER_CATALOG, STORE_CATALOG, STORE_MIRROR_CATALOG};
use crate::signature::{read_local, trusted_keys, verify};
use crate::policy::{self, Managed};
use crate::prefs::Preferences;
use crate::state::{Install, InstalledVersion, State};
use crate::{plain_name, version_newer, Artifact, ArtifactKind, Availability, Catalog, Channel, Platform, ReleaseAgents};
use serde::Serialize;

pub struct Portal {
    root: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Update {
    pub product: String,
    pub channel: Channel,
    pub from: String,
    pub to: String,
    pub bytes: u64,
    pub notes: String,
    pub open: bool,
    pub automatic: bool,
    pub later: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UpdateOutcome {
    pub product: String,
    pub channel: Channel,
    pub from: String,
    pub to: String,
    pub error: Option<String>,
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

const CATALOG_TURN: &str = "catalog";

fn fetch_catalog(url: &str, keys: &[String]) -> Result<(Vec<u8>, Option<String>)> {
    let (body, from) = if url == STORE_CATALOG || url == STORE_MIRROR_CATALOG {
        fetch_bytes_mirrored(STORE_CATALOG, STORE_MIRROR_CATALOG).or_else(|e| fetch_bytes(COMPILER_CATALOG).map(|b| (b, COMPILER_CATALOG.to_string())).map_err(|_| e))?
    } else {
        (fetch_bytes(url)?, url.to_string())
    };
    let signature = match fetch_bytes(&format!("{from}.sig")) {
        Ok(signature) => String::from_utf8_lossy(&signature).trim().to_string(),
        Err(e) if e.may_pass() => return Err(e),
        Err(_) => return Ok((body, None)),
    };
    verify(&body, &signature, keys)?;
    Ok((body, Some(signature)))
}

pub fn channel_name(channel: Channel) -> &'static str {
    match channel {
        Channel::Stable => "stable",
        Channel::Beta => "beta",
        Channel::Nightly => "nightly",
    }
}

fn link_stays_inside(relative: &Path, target: &str) -> bool {
    use std::path::Component;
    let target = Path::new(target);
    if target.is_absolute() {
        return false;
    }
    let mut depth: usize = 0;
    let parent = relative.parent().map(Path::components).into_iter().flatten();
    for part in parent.chain(target.components()) {
        match part {
            Component::Normal(_) => depth += 1,
            Component::CurDir => {}
            Component::ParentDir if depth > 0 => depth -= 1,
            _ => return false,
        }
    }
    true
}

fn through_a_link(into: &Path, relative: &Path) -> bool {
    let mut path = into.to_path_buf();
    relative.components().any(|part| {
        path.push(part);
        fs::symlink_metadata(&path).map(|m| m.file_type().is_symlink()).unwrap_or(false)
    })
}

fn resolves_inside(into: &Path, relative: &Path) -> bool {
    use std::path::Component;
    fn parts(path: &Path) -> Option<Vec<Option<std::ffi::OsString>>> {
        path.components()
            .filter(|c| *c != Component::CurDir)
            .map(|c| match c {
                Component::Normal(name) => Some(Some(name.to_os_string())),
                Component::ParentDir => Some(None),
                _ => None,
            })
            .rev()
            .collect()
    }
    let Some(mut pending) = parts(relative) else { return false };
    let mut here = into.to_path_buf();
    let mut depth = 0usize;
    let mut hops = 0;
    while let Some(part) = pending.pop() {
        let Some(name) = part else {
            if depth == 0 {
                return false;
            }
            here.pop();
            depth -= 1;
            continue;
        };
        here.push(&name);
        let Ok(target) = fs::read_link(&here) else {
            depth += 1;
            continue;
        };
        here.pop();
        hops += 1;
        match parts(&target) {
            Some(more) if hops <= 40 && !target.is_absolute() => pending.extend(more),
            _ => return false,
        }
    }
    true
}

fn links_stay_inside(into: &Path, links: &[PathBuf]) -> Result<()> {
    for link in links {
        let relative = link.strip_prefix(into).unwrap_or(link);
        if !resolves_inside(into, relative) {
            return Err(CoreError::Archive(format!("a link in it does not resolve inside the folder: {}", relative.display())));
        }
    }
    Ok(())
}

fn unzip(file: &Path, into: &Path) -> Result<()> {
    let mut archive = zip::ZipArchive::new(File::open(file)?).map_err(|e| CoreError::Archive(e.to_string()))?;
    let mut links = Vec::new();
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).map_err(|e| CoreError::Archive(e.to_string()))?;
        let Some(relative) = entry.enclosed_name() else {
            return Err(CoreError::Archive(format!("a path in it leaves the folder: {}", entry.name())));
        };
        if through_a_link(into, &relative) {
            return Err(CoreError::Archive(format!("a path in it goes through a link: {}", entry.name())));
        }
        let out = into.join(&relative);
        if entry.is_dir() {
            fs::create_dir_all(&out)?;
            continue;
        }
        if let Some(parent) = out.parent() {
            fs::create_dir_all(parent)?;
        }
        if entry.is_symlink() {
            let mut target = String::new();
            entry.read_to_string(&mut target)?;
            if !link_stays_inside(&relative, &target) {
                return Err(CoreError::Archive(format!("a link in it points outside the folder: {target}")));
            }
            #[cfg(unix)]
            std::os::unix::fs::symlink(&target, &out)?;
            links.push(out);
            continue;
        }
        let mut writer = File::create(&out)?;
        io::copy(&mut entry, &mut writer)?;
        #[cfg(unix)]
        if let Some(mode) = entry.unix_mode() {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&out, fs::Permissions::from_mode(mode))?;
        }
    }
    #[cfg(unix)]
    links_stay_inside(into, &links)?;
    Ok(())
}

pub(crate) fn unzip_into(file: &Path, into: &Path) -> Result<()> {
    unzip(file, into)
}

fn place(file: &Path, into: &Path) -> Result<()> {
    let name = file.file_name().ok_or_else(|| CoreError::Archive("the file has no name".to_string()))?;
    let out = into.join(name);
    fs::copy(file, &out)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&out, fs::Permissions::from_mode(0o755))?;
    }
    Ok(())
}

fn has_extension(path: &Path, wanted: &str) -> bool {
    path.extension().map(|e| e.eq_ignore_ascii_case(wanted)).unwrap_or(false)
}

fn executable(path: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::metadata(path).map(|m| m.is_file() && m.permissions().mode() & 0o111 != 0).unwrap_or(false)
    }
    #[cfg(not(unix))]
    {
        path.is_file()
    }
}

fn find_target(dir: &Path, product: &str) -> Result<Option<PathBuf>> {
    let Ok(listing) = fs::read_dir(dir) else { return Ok(None) };
    let mut entries: Vec<PathBuf> = listing.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| !(p.is_file() && p.file_name().is_some_and(|n| n == agents::APP_FILE))).collect();
    entries.sort();
    if entries.len() == 1 && entries[0].is_dir() && !has_extension(&entries[0], "app") {
        return find_target(&entries[0], product);
    }
    if cfg!(target_os = "macos") {
        return Ok(entries.iter().find(|p| has_extension(p, "app")).cloned());
    }
    if cfg!(target_os = "windows") {
        return launch::windows_target(dir, product);
    }
    Ok(entries.iter().find(|p| has_extension(p, "AppImage")).or_else(|| entries.iter().find(|p| executable(p))).cloned())
}

fn deep_find(dir: &Path, product: &str, depth: u32) -> Option<PathBuf> {
    let mut found: Vec<PathBuf> = Vec::new();
    let mut stack = vec![(dir.to_path_buf(), 0u32)];
    while let Some((at, level)) = stack.pop() {
        let Ok(entries) = fs::read_dir(&at) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            if cfg!(target_os = "macos") && has_extension(&path, "app") {
                found.push(path);
                continue;
            }
            if path.is_dir() {
                if level < depth {
                    stack.push((path, level + 1));
                }
                continue;
            }
            let name = path.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
            let runnable = if cfg!(target_os = "windows") { has_extension(&path, "exe") } else { executable(&path) };
            if runnable && !name.contains("uninstall") {
                found.push(path);
            }
        }
    }
    let stem = |p: &PathBuf| p.file_stem().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
    found.sort();
    let file: serde_json::Value = fs::read_to_string(dir.join(agents::APP_FILE)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    let mut names = vec![product.to_lowercase()];
    names.extend(launch::aliases(file.get("app").and_then(|v| v.as_str()), file.get("name").and_then(|v| v.as_str())));
    found.iter().find(|p| names.contains(&stem(p))).or_else(|| found.iter().find(|p| names.iter().any(|n| stem(p).contains(n.as_str())))).or_else(|| found.iter().find(|p| p.parent().map(|d| d.ends_with("bin")).unwrap_or(false))).cloned()
}

#[cfg(unix)]
fn leave_link(at: &Path, to: &Path) -> io::Result<()> {
    std::os::unix::fs::symlink(to, at)
}

#[cfg(not(unix))]
fn leave_link(_at: &Path, _to: &Path) -> io::Result<()> {
    Err(io::Error::new(io::ErrorKind::Unsupported, "no links here"))
}

pub(crate) fn moved_root(old: &Path, new: &Path) -> PathBuf {
    let old_kind = fs::symlink_metadata(old).map(|m| m.file_type()).ok();
    let old_is_folder = old_kind.is_some_and(|k| k.is_dir());
    if old_is_folder && fs::symlink_metadata(new).is_ok_and(|m| m.file_type().is_dir()) {
        let _ = fs::remove_dir(new);
    }
    if fs::symlink_metadata(new).is_ok() {
        return new.to_path_buf();
    }
    if !old_is_folder {
        return if old_kind.is_some_and(|k| k.is_symlink()) && old.is_dir() { old.to_path_buf() } else { new.to_path_buf() };
    }
    if fs::rename(old, new).is_err() {
        return if fs::symlink_metadata(new).is_ok() { new.to_path_buf() } else { old.to_path_buf() };
    }
    let _ = leave_link(old, new);
    new.to_path_buf()
}

fn beside_program(program_dir: &Path) -> Option<PathBuf> {
    if !cfg!(target_os = "windows") || std::env::var_os("FORMPORTAL_ROOT").is_some() {
        return None;
    }
    let here = program_dir.to_string_lossy().to_lowercase();
    for var in ["LOCALAPPDATA", "APPDATA", "ProgramFiles", "ProgramFiles(x86)", "ProgramW6432", "SystemRoot"] {
        let Some(system) = std::env::var_os(var).filter(|v| !v.is_empty()) else { continue };
        if here.starts_with(&PathBuf::from(system).to_string_lossy().to_lowercase()) {
            return None;
        }
    }
    let apps = program_dir.join("Apps");
    fs::create_dir_all(&apps).ok()?;
    let probe = apps.join(".formportal-check");
    fs::write(&probe, b"").ok()?;
    let _ = fs::remove_file(&probe);
    Some(apps)
}

pub(crate) fn real(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}

pub(crate) fn recorded_paths(install: Option<&Install>) -> Vec<PathBuf> {
    install.into_iter().flat_map(|i| std::iter::once(&i.current).chain(i.previous.as_ref())).map(|v| v.path.clone()).collect()
}

fn placed(base: &Path, product: &str, channel: Channel, recorded: &[PathBuf]) -> io::Result<Vec<PathBuf>> {
    if !base.exists() {
        return Ok(Vec::new());
    }
    let recorded: Vec<PathBuf> = recorded.iter().map(|p| real(p)).collect();
    let entries = fs::read_dir(base)?.collect::<io::Result<Vec<_>>>()?;
    Ok(entries.into_iter().map(|e| e.path()).filter(|p| p.is_dir() && (recorded.contains(&real(p)) || agents::placed_by_portal(p, product, channel))).collect())
}

pub(crate) fn drop_records(base: &Path, product: &str, channel: Channel) {
    let Ok(entries) = fs::read_dir(base) else { return };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if let Some(version) = name.strip_suffix(".files.json") {
            if !base.join(version).is_dir() && agents::recorded_by_portal(base, version, product, channel) {
                let _ = fs::remove_file(entry.path());
            }
        }
        if name.starts_with(|c: char| c.is_ascii_digit()) && name.ends_with(".mount") {
            let _ = fs::remove_dir(entry.path());
        }
    }
}

fn drop_if_empty(dir: &Path) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    let left: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    if let [only] = left.as_slice() {
        if only.file_name().is_some_and(|n| n == ".DS_Store") {
            let _ = fs::remove_file(only);
        }
    }
    let _ = fs::remove_dir(dir);
}

fn move_tree(from: &Path, to: &Path) -> Result<()> {
    if let Some(parent) = to.parent() {
        fs::create_dir_all(parent)?;
    }
    if to.is_dir() {
        let _ = fs::remove_dir(to);
    }
    if fs::rename(from, to).is_ok() {
        return Ok(());
    }
    if let Err(e) = copy_tree(from, to) {
        let _ = fs::remove_dir_all(to);
        return Err(CoreError::Io(e));
    }
    let leaving = from.with_extension("moved.tmp");
    let _ = fs::remove_dir_all(&leaving);
    if let Err(e) = fs::rename(from, &leaving) {
        let _ = fs::remove_dir_all(to);
        return Err(CoreError::Invalid(format!("{} could not be moved ({e}), so it stays where it is; close anything that uses that folder, then try again", from.display())));
    }
    let _ = fs::remove_dir_all(&leaving);
    Ok(())
}

fn overtaken(product: &str, version: &str, now: Option<&Install>) -> CoreError {
    let what = match now {
        Some(now) => format!("{product} was changed to {}", now.current.version),
        None => format!("{product} was removed"),
    };
    CoreError::Refused(format!("{what} while version {version} was being downloaded"))
}

fn set_aside(target: &Path) -> PathBuf {
    target.with_file_name(format!("{}.replaced.tmp", target.file_name().unwrap_or_default().to_string_lossy()))
}

pub(crate) fn settle_swap(target: &Path, recorded: bool) -> io::Result<()> {
    let aside = set_aside(target);
    if !aside.exists() {
        return Ok(());
    }
    if recorded && !target.exists() {
        return fs::rename(&aside, target);
    }
    if fs::remove_dir_all(&aside).is_ok() || !target.exists() {
        return Ok(());
    }
    let free = (1u32..).map(|n| aside.with_extension(format!("{n}.tmp"))).find(|p| !p.exists());
    fs::rename(&aside, free.unwrap_or_else(|| aside.clone()))
}

pub(crate) fn swap_in(staging: &Path, target: &Path) -> io::Result<()> {
    if !target.exists() {
        return fs::rename(staging, target);
    }
    let aside = set_aside(target);
    fs::rename(target, &aside)?;
    fs::rename(staging, target).inspect_err(|_| {
        let _ = fs::rename(&aside, target);
    })
}

fn copy_tree(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        let dest = to.join(entry.file_name());
        if kind.is_dir() {
            copy_tree(&entry.path(), &dest)?;
        } else if kind.is_symlink() {
            copy_link(&entry.path(), &dest)?;
        } else {
            fs::copy(entry.path(), &dest)?;
        }
    }
    Ok(())
}

#[cfg(unix)]
fn copy_link(from: &Path, to: &Path) -> io::Result<()> {
    std::os::unix::fs::symlink(fs::read_link(from)?, to)
}

#[cfg(not(unix))]
fn copy_link(from: &Path, to: &Path) -> io::Result<()> {
    fs::copy(from, to).map(|_| ())
}

impl Portal {
    pub fn default_root() -> PathBuf {
        crate::formportal_paths::portal_root()
    }

    pub fn new(root: impl Into<PathBuf>) -> Self {
        let root = root.into();
        Preferences::load(&root).map(|p| p.places).unwrap_or_default().apply();
        let portal = Portal { root };
        portal.migrate_renamed();
        portal
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn apps_dir(&self) -> PathBuf {
        crate::formportal_paths::default_apps_folder_in(&self.root)
    }

    pub fn app_base(&self, product: &str, channel: Channel) -> PathBuf {
        let recorded = self.state().ok().and_then(|s| s.get(product, channel).and_then(|i| i.current.path.parent().map(Path::to_path_buf)));
        recorded.unwrap_or_else(|| crate::formportal_paths::channel_folder_in(&self.root, product, channel))
    }

    pub fn app_dir(&self, product: &str) -> PathBuf {
        crate::formportal_paths::apps_folder_in(&self.root, product)
    }

    pub fn downloads_dir(&self, product: &str) -> PathBuf {
        let apps = self.app_dir(product);
        if apps == self.root.join("apps") {
            self.root.join("downloads")
        } else {
            apps.join(".downloads")
        }
    }

    pub fn move_app(&self, product: &str, to: Option<&Path>) -> Result<PathBuf> {
        if !plain_name(product) {
            return Err(CoreError::Invalid(format!("{product:?} is not a plain product name")));
        }
        let target = match to {
            Some(t) => t.to_path_buf(),
            None => self.apps_dir(),
        };
        crate::places::ready(&target)?;
        let _held = crate::state::hold(&self.root)?;
        let mut state = self.state()?;
        let mine: Vec<usize> = (0..state.installs.len()).filter(|i| state.installs[*i].product == product).collect();
        for index in &mine {
            let install = &state.installs[*index];
            let open = process::under(&self.app_base(&install.product, install.channel));
            if !open.is_empty() {
                return Err(CoreError::Running { what: install.product.clone(), pids: open.iter().map(|r| r.pid).collect() });
            }
        }
        for index in mine {
            let install = &mut state.installs[index];
            let Some(old) = install.current.path.parent().map(Path::to_path_buf) else { continue };
            let new = target.join(product).join(channel_name(install.channel));
            if old == new {
                continue;
            }
            if new.starts_with(&old) {
                return Err(CoreError::Invalid(format!("{} is inside the folder it would move out of", target.display())));
            }
            if new.exists() && fs::read_dir(&new).map(|mut d| d.next().is_some()).unwrap_or(false) {
                return Err(CoreError::Invalid(format!("{} already has files in it; choose an empty folder", new.display())));
            }
            if old.exists() {
                move_tree(&old, &new)?;
                if let Some(product_dir) = old.parent() {
                    let _ = fs::remove_dir(product_dir);
                }
            }
            for kept in std::iter::once(&mut install.current).chain(install.previous.as_mut()) {
                if let Ok(rest) = kept.path.strip_prefix(&old) {
                    kept.path = new.join(rest);
                }
                if let Some(record) = kept.files.as_mut() {
                    if let Ok(rest) = record.strip_prefix(&old) {
                        *record = new.join(rest);
                    }
                }
            }
            state.save(&self.root)?;
        }
        let mut prefs = Preferences::load(&self.root)?;
        match to {
            Some(t) if t != self.apps_dir() => {
                prefs.app_folders.insert(product.to_string(), t.to_string_lossy().into_owned());
            }
            _ => {
                prefs.app_folders.remove(product);
            }
        }
        prefs.save(&self.root)?;
        for install in state.installs.iter().filter(|i| i.product == product) {
            crate::shortcuts::place(&self.launch_target(&install.product, install.channel).ok(), &install.product, install.channel);
        }
        Ok(target)
    }

    pub fn settle_apps_folder(&self, program_dir: &Path) -> Result<Option<PathBuf>> {
        let mut prefs = Preferences::load(&self.root)?;
        if prefs.apps_folder.is_some() || !self.state()?.installs.is_empty() {
            return Ok(None);
        }
        let Some(apps) = beside_program(program_dir) else { return Ok(None) };
        prefs.apps_folder = Some(apps.to_string_lossy().into_owned());
        prefs.save(&self.root)?;
        Ok(Some(apps))
    }

    pub fn move_apps(&self, to: Option<&Path>) -> Result<PathBuf> {
        let target = to.map(Path::to_path_buf).unwrap_or_else(|| self.root.join("apps"));
        if !target.is_absolute() {
            return Err(CoreError::Invalid(format!("{} is not a full folder path", target.display())));
        }
        let _held = crate::state::hold(&self.root)?;
        let mut state = self.state()?;
        for install in &state.installs {
            let open = process::under(&self.app_base(&install.product, install.channel));
            if !open.is_empty() {
                return Err(CoreError::Running { what: install.product.clone(), pids: open.iter().map(|r| r.pid).collect() });
            }
        }
        fs::create_dir_all(&target)?;
        let probe = target.join(".formportal-check");
        fs::write(&probe, b"").map_err(|e| CoreError::Invalid(format!("FormPortal cannot write in {} ({e})", target.display())))?;
        let _ = fs::remove_file(&probe);
        let own_folder = Preferences::load(&self.root)?.app_folders;
        for index in 0..state.installs.len() {
            let install = &mut state.installs[index];
            if own_folder.contains_key(&install.product) {
                continue;
            }
            let Some(old) = install.current.path.parent().map(Path::to_path_buf) else { continue };
            let new = target.join(&install.product).join(channel_name(install.channel));
            if old == new {
                continue;
            }
            if new.starts_with(&old) {
                return Err(CoreError::Invalid(format!("{} is inside the folder it would move out of", target.display())));
            }
            if new.exists() && fs::read_dir(&new).map(|mut d| d.next().is_some()).unwrap_or(false) {
                return Err(CoreError::Invalid(format!("{} already has files in it; choose an empty folder", new.display())));
            }
            if old.exists() {
                move_tree(&old, &new)?;
                if let Some(product_dir) = old.parent() {
                    let _ = fs::remove_dir(product_dir);
                }
            }
            for kept in std::iter::once(&mut install.current).chain(install.previous.as_mut()) {
                if let Ok(rest) = kept.path.strip_prefix(&old) {
                    kept.path = new.join(rest);
                }
                if let Some(record) = kept.files.as_mut() {
                    if let Ok(rest) = record.strip_prefix(&old) {
                        *record = new.join(rest);
                    }
                }
            }
            state.save(&self.root)?;
        }
        let mut prefs = Preferences::load(&self.root)?;
        prefs.apps_folder = to.map(|t| t.to_string_lossy().into_owned());
        prefs.save(&self.root)?;
        for install in &state.installs {
            crate::shortcuts::place(&self.launch_target(&install.product, install.channel).ok(), &install.product, install.channel);
        }
        Ok(target)
    }

    pub fn state(&self) -> Result<State> {
        State::load(&self.root)
    }

    pub fn policy(&self) -> Result<Option<Managed>> {
        policy::load()
    }

    pub fn source(&self, url: &str, allow_unsigned: bool) -> Result<(String, bool, Vec<String>)> {
        let mut keys = trusted_keys();
        match self.policy()? {
            Some(managed) => {
                keys.extend(managed.policy.catalog_keys.iter().cloned());
                Ok((managed.policy.catalog_url(url), managed.policy.unsigned(allow_unsigned), keys))
            }
            None => Ok((url.to_string(), allow_unsigned, keys)),
        }
    }

    pub fn recheck_kept(&self, url: &str, allow_unsigned: bool) -> Result<bool> {
        let (url, allow_unsigned, keys) = self.source(url, allow_unsigned)?;
        let (body, signature) = if url.starts_with("http://") || url.starts_with("https://") {
            let dir = self.root.join("catalog");
            let _turn = crate::state::turn(&self.root, CATALOG_TURN).ok();
            (fs::read(dir.join("apps.json"))?, fs::read_to_string(dir.join("apps.json.sig")).ok())
        } else {
            (fs::read(&url)?, fs::read_to_string(format!("{url}.sig")).ok())
        };
        match signature {
            Some(signature) => verify(&body, signature.trim(), &keys).map(|_| true),
            None if allow_unsigned => Ok(false),
            None => Err(CoreError::Signature("it is not signed".to_string())),
        }
    }

    pub fn catalog_kept(&self, url: &str, allow_unsigned: bool) -> Result<Catalog> {
        let (url, allow_unsigned, keys) = self.source(url, allow_unsigned)?;
        if !(url.starts_with("http://") || url.starts_with("https://")) {
            return self.catalog(&url, allow_unsigned);
        }
        let dir = self.root.join("catalog");
        let turn = crate::state::turn(&self.root, CATALOG_TURN).ok();
        let body = fs::read(dir.join("apps.json"))?;
        let signature = fs::read_to_string(dir.join("apps.json.sig")).ok();
        drop(turn);
        match &signature {
            Some(signature) => verify(&body, signature.trim(), &keys)?,
            None if allow_unsigned => {}
            None => return Err(CoreError::Signature("it is not signed".to_string())),
        }
        let text = String::from_utf8(body).map_err(|_| CoreError::Signature("it is not text".to_string()))?;
        let mut catalog = Catalog::from_json(&text)?;
        if self.reads_releases()? {
            crate::releases::apply_kept(&self.root, &mut catalog, &keys, signature.is_some());
        }
        crate::site::seen_launch(&self.root, &catalog);
        Ok(catalog)
    }

    pub fn catalog(&self, url: &str, allow_unsigned: bool) -> Result<Catalog> {
        self.read_catalog(url, allow_unsigned, false)
    }

    pub fn catalog_patient(&self, url: &str, allow_unsigned: bool) -> Result<Catalog> {
        self.read_catalog(url, allow_unsigned, true)
    }

    fn read_catalog(&self, url: &str, allow_unsigned: bool, patient: bool) -> Result<Catalog> {
        let (url, allow_unsigned, keys) = self.source(url, allow_unsigned)?;
        if !(url.starts_with("http://") || url.starts_with("https://")) {
            let body = read_local(&url, &keys, allow_unsigned)?;
            let text = String::from_utf8(body).map_err(|_| CoreError::Signature("it is not text".to_string()))?;
            let catalog = Catalog::from_json(&text)?;
            crate::site::seen_launch(&self.root, &catalog);
            return Ok(catalog);
        }
        let dir = self.root.join("catalog");
        let kept = dir.join("apps.json");
        let kept_signature = dir.join("apps.json.sig");
        let again = |e: &CoreError| e.may_pass() && (patient || matches!(e, CoreError::Signature(_)) || !kept.is_file());
        let (body, signature, fresh) = match patiently(again, || fetch_catalog(&url, &keys)) {
            Ok((body, signature)) => (body, signature, true),
            Err(e @ CoreError::Signature(_)) => return Err(e),
            Err(e) => {
                let _turn = crate::state::turn(&self.root, CATALOG_TURN).ok();
                match fs::read(&kept) {
                    Ok(body) => (body, fs::read_to_string(&kept_signature).ok(), false),
                    Err(_) => return Err(e),
                }
            }
        };
        match &signature {
            Some(signature) => verify(&body, signature, &keys)?,
            None if allow_unsigned => {}
            None => return Err(CoreError::Signature("it is not signed".to_string())),
        }
        let text = String::from_utf8(body.clone()).map_err(|_| CoreError::Signature("it is not text".to_string()))?;
        let mut catalog = Catalog::from_json(&text)?;
        if fresh {
            let _turn = crate::state::turn(&self.root, CATALOG_TURN).ok();
            fs::create_dir_all(&dir)?;
            fs::write(&kept, &body)?;
            match &signature {
                Some(signature) => fs::write(&kept_signature, signature)?,
                None => {
                    let _ = fs::remove_file(&kept_signature);
                }
            }
        }
        if self.reads_releases()? {
            crate::releases::discover(&self.root, &mut catalog, &keys, signature.is_some());
        }
        crate::site::seen_launch(&self.root, &catalog);
        Ok(catalog)
    }

    pub fn install(&self, product: &str, channel: Channel, version: &str, artifact: &Artifact, progress: &mut dyn FnMut(u64, u64)) -> Result<Install> {
        self.install_with(product, channel, version, artifact, None, progress)
    }

    pub fn install_from(&self, catalog: &Catalog, product: &str, channel: Channel, version: &str, artifact: &Artifact, progress: &mut dyn FnMut(u64, u64)) -> Result<Install> {
        let agents = catalog.release_of(product, channel, version).and_then(|r| r.agents.clone());
        self.install_with(product, channel, version, artifact, agents.as_ref(), progress)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn install_from_stepped(&self, catalog: &Catalog, product: &str, channel: Channel, version: &str, artifact: &Artifact, progress: &mut dyn FnMut(u64, u64), step: &mut dyn FnMut(&'static str, String)) -> Result<Install> {
        let agents = catalog.release_of(product, channel, version).and_then(|r| r.agents.clone());
        self.install_with_stepped(product, channel, version, artifact, agents.as_ref(), progress, step)
    }

    pub fn install_with(&self, product: &str, channel: Channel, version: &str, artifact: &Artifact, agents: Option<&ReleaseAgents>, progress: &mut dyn FnMut(u64, u64)) -> Result<Install> {
        self.install_with_stepped(product, channel, version, artifact, agents, progress, &mut |_, _| {})
    }

    #[allow(clippy::too_many_arguments)]
    pub fn install_with_stepped(&self, product: &str, channel: Channel, version: &str, artifact: &Artifact, agents: Option<&ReleaseAgents>, progress: &mut dyn FnMut(u64, u64), step: &mut dyn FnMut(&'static str, String)) -> Result<Install> {
        if let Some(managed) = self.policy()? {
            managed.policy.allows(product, channel)?;
        }
        if !plain_name(product) || !plain_name(version) {
            return Err(CoreError::Invalid(format!("{product:?} {version:?} is not a plain product and version name")));
        }
        let before = self.state()?.get(product, channel).map(|i| i.current.clone());
        let _turn = crate::state::turn(&self.root, &format!("app-{product}"))?;
        let started = self.state()?.get(product, channel).cloned();
        let is_this = |i: &Install| i.current.version == version && i.current.sha256 == artifact.sha256 && i.current.path.exists();
        if let Some(meanwhile) = started.as_ref().filter(|i| before.as_ref() != Some(&i.current)) {
            if is_this(meanwhile) {
                return Ok(meanwhile.clone());
            }
        }
        if before.is_some_and(|was| started.as_ref().is_none_or(|now| version_newer(&was.version, &now.current.version))) {
            return Err(overtaken(product, version, started.as_ref()));
        }
        self.setup_may_run(product, artifact)?;
        let file = download_stepped(artifact, &self.downloads_dir(product), progress, step)?;
        let _held = crate::state::hold(&self.root)?;
        let landed = self.state()?.get(product, channel).cloned();
        if started.is_some_and(|was| landed.as_ref().is_none_or(|now| (&now.current.version, &now.current.sha256) != (&was.current.version, &was.current.sha256))) {
            let _ = fs::remove_file(&file);
            return match landed {
                Some(now) if is_this(&now) => Ok(now),
                now => Err(overtaken(product, version, now.as_ref())),
            };
        }
        self.setup_may_run(product, artifact)?;
        let base = self.app_base(product, channel);
        let target = base.join(version);
        let recorded = recorded_paths(self.state()?.get(product, channel));
        settle_swap(&target, recorded.contains(&target))?;
        if target.exists() && !placed(&base, product, channel, &recorded)?.contains(&target) && fs::read_dir(&target).map(|mut d| d.next().is_some()).unwrap_or(true) {
            return Err(CoreError::Invalid(format!("{} already holds files that FormPortal did not put there; move them somewhere else, then try again", target.display())));
        }
        let staging = base.join(format!("{version}.tmp"));
        if staging.exists() {
            fs::remove_dir_all(&staging)?;
        }
        fs::create_dir_all(&staging)?;
        let unpacked = match artifact.kind {
            ArtifactKind::Zip => unzip(&file, &staging),
            ArtifactKind::Appimage => place(&file, &staging),
            ArtifactKind::Deb => installers::deb(&file, &staging),
            ArtifactKind::Rpm => installers::rpm(&file, &staging),
            ArtifactKind::Dmg => installers::dmg(&file, &staging),
            ArtifactKind::Msi => installers::msi(&file, &staging),
            ArtifactKind::Nsis => installers::nsis(&file, &staging),
            ArtifactKind::Flatpak => installers::flatpak(&file, &staging, product),
            other => Err(CoreError::Unsupported(format!("{other:?}").to_lowercase())),
        };
        if let Err(e) = unpacked {
            let _ = fs::remove_dir_all(&staging);
            return Err(e);
        }
        if let Some(asset) = agents.and_then(|a| a.manifest.as_ref()) {
            if agents::search(&staging, 4).is_none() {
                match patiently(CoreError::may_pass, || agents::fetch_app_file(asset, product, version)) {
                    Ok(body) => fs::write(staging.join(agents::APP_FILE), body)?,
                    Err(e) => {
                        let _ = fs::remove_dir_all(&staging);
                        return Err(e);
                    }
                }
            }
        }
        step("unpack", staging.to_string_lossy().into_owned());
        if target.exists() {
            let open = process::under(&target);
            if !open.is_empty() {
                let _ = fs::remove_dir_all(&staging);
                return Err(CoreError::Running { what: format!("{product} {version}"), pids: open.iter().map(|r| r.pid).collect() });
            }
        }
        let record = agents::files_record_path(&base, version);
        let earlier_record = fs::read(&record).ok();
        if let Err(e) = agents::write_files_record(&staging, &record, product, channel, version) {
            let _ = fs::remove_dir_all(&staging);
            return Err(CoreError::Invalid(format!("the record of {product} {version}'s files could not be written ({e}), so it was not installed")));
        }
        if let Err(e) = swap_in(&staging, &target) {
            let _ = fs::remove_dir_all(&staging);
            let _ = match earlier_record {
                Some(text) => fs::write(&record, text),
                None => fs::remove_file(&record),
            };
            return Err(CoreError::Invalid(format!("{product} {version} could not take its place in {} ({e}), so it was not installed; close anything that uses that folder, then try again", target.display())));
        }
        let files = Some(record);
        let fresh = InstalledVersion { version: version.to_string(), path: target, sha256: artifact.sha256.clone(), installed_at: now(), files };
        let mut state = self.state()?;
        let replaced = recorded_paths(state.get(product, channel));
        let install = match state.position(product, channel) {
            Some(index) => {
                let existing = state.installs[index].clone();
                let previous = if existing.current.version == fresh.version {
                    existing.previous
                } else if self.preferences()?.keep_previous {
                    Some(existing.current)
                } else {
                    None
                };
                let updated = Install { product: product.to_string(), channel, current: fresh, previous };
                state.installs[index] = updated.clone();
                updated
            }
            None => {
                let created = Install { product: product.to_string(), channel, current: fresh, previous: None };
                state.installs.push(created.clone());
                created
            }
        };
        state.save(&self.root)?;
        step("place", install.previous.as_ref().map(|p| p.version.clone()).unwrap_or_default());
        let _ = fs::remove_file(&file);
        self.sweep(&base, &install, &replaced);
        crate::shortcuts::place(&self.launch_target(product, channel).ok(), product, channel);
        if self.is_later(product, channel) {
            let _ = self.set_later(product, channel, false);
        }
        Ok(install)
    }

    fn sweep(&self, base: &Path, install: &Install, replaced: &[PathBuf]) {
        let keep: Vec<PathBuf> = std::iter::once(&install.current).chain(install.previous.as_ref()).flat_map(|v| [real(&v.path), real(&base.join(&v.version))]).collect();
        for path in placed(base, &install.product, install.channel, replaced).unwrap_or_default() {
            if !keep.contains(&real(&path)) && process::under(&path).is_empty() {
                let _ = fs::remove_dir_all(&path);
            }
        }
        drop_records(base, &install.product, install.channel);
    }

    pub fn running(&self, product: &str, channel: Channel) -> Vec<process::Running> {
        process::under(&self.app_base(product, channel))
    }

    pub fn setup_would_end(&self, product: &str, artifact: &Artifact) -> Result<Vec<process::Running>> {
        if !cfg!(target_os = "windows") || !matches!(artifact.kind, ArtifactKind::Nsis | ArtifactKind::Msi) {
            return Ok(Vec::new());
        }
        let running = process::everything();
        if running.is_empty() {
            return Err(CoreError::Invalid(format!("FormPortal could not see which programs are open, and installing {product} would close it if it were. Nothing was installed. Restart the computer and try again")));
        }
        let installs: Vec<Install> = self.state()?.installs.into_iter().filter(|i| i.product == product).collect();
        let window = installs.iter().find_map(|i| launch::windows_target(&i.current.path, product).ok().flatten()).and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_string()));
        let mut folders = vec![self.app_dir(product).join(product)];
        folders.extend(installs.iter().filter_map(|i| i.current.path.parent().map(Path::to_path_buf)));
        let name = if product == crate::selfupdate::PRODUCT { "formportal" } else { product };
        Ok(launch::ended_by_setup(&running, name, window.as_deref(), &folders))
    }

    fn setup_may_run(&self, product: &str, artifact: &Artifact) -> Result<()> {
        match launch::held_open(product, &self.setup_would_end(product, artifact)?) {
            Some(open) => Err(open),
            None => Ok(()),
        }
    }

    pub fn hold_if_older(&self, catalog: &Catalog, product: &str, channel: Channel, installed: &str) -> Result<bool> {
        let newest = catalog.product(product).and_then(|p| p.channels.get(&channel)).map(|r| r.version.as_str());
        if !newest.map(|n| version_newer(n, installed)).unwrap_or(false) {
            return Ok(false);
        }
        self.hold(product, channel)
    }

    fn hold(&self, product: &str, channel: Channel) -> Result<bool> {
        let forced = self.policy()?.map(|m| m.policy.auto_update.is_some()).unwrap_or(false);
        if forced || !self.preferences()?.automatic(product, channel) {
            return Ok(false);
        }
        let mut prefs = Preferences::load(&self.root)?;
        prefs.per_app.insert(product.to_string(), false);
        prefs.save(&self.root)?;
        Ok(true)
    }

    pub fn preferences(&self) -> Result<Preferences> {
        let own = Preferences::load(&self.root)?;
        let prefs = match self.policy()? {
            Some(managed) => managed.policy.apply(own),
            None => own,
        };
        prefs.linux_package.prefer();
        prefs.places.apply();
        Ok(prefs)
    }

    pub fn set_preferences(&self, prefs: &Preferences) -> Result<()> {
        prefs.linux_package.prefer();
        let own = Preferences::load(&self.root)?;
        let mut next = prefs.clone();
        next.apps_folder = own.apps_folder.clone();
        next.app_folders = own.app_folders.clone();
        next.places = own.places.clone();
        next.providers = own.providers.clone();
        next.assistant = own.assistant.clone();
        next.desktop_titlebar = own.desktop_titlebar;
        let Some(managed) = self.policy()? else { return next.save(&self.root) };
        let locked = managed.policy.locked();
        if locked.contains(&"auto_update") {
            next.auto_update = own.auto_update;
            next.per_app = own.per_app;
        }
        if locked.contains(&"auto_update_beta") {
            next.auto_update_beta = own.auto_update_beta;
        }
        if locked.contains(&"only_when_closed") {
            next.only_when_closed = own.only_when_closed;
        }
        if locked.contains(&"keep_previous") {
            next.keep_previous = own.keep_previous;
        }
        next.save(&self.root)
    }

    pub fn updates(&self, catalog: &Catalog, platform: Platform) -> Result<Vec<Update>> {
        let prefs = self.preferences()?;
        let mut out = Vec::new();
        for install in self.state()?.installs {
            let view = catalog.view(&install.product, install.channel, platform);
            let (Availability::Available, Some(version), Some(artifact)) = (view.availability, view.version, view.artifact) else { continue };
            if !version_newer(version, &install.current.version) {
                continue;
            }
            let open = !self.running(&install.product, install.channel).is_empty();
            out.push(Update {
                automatic: prefs.automatic(&install.product, install.channel),
                product: install.product.clone(),
                channel: install.channel,
                from: install.current.version.clone(),
                to: version.to_string(),
                bytes: artifact.bytes,
                notes: catalog.product(&install.product).and_then(|p| p.channels.get(&install.channel)).map(|r| r.notes.clone()).unwrap_or_default(),
                open,
                later: self.is_later(&install.product, install.channel),
            });
        }
        Ok(out)
    }

    pub fn apply_updates(&self, catalog: &Catalog, platform: Platform, automatic_only: bool, progress: &mut dyn FnMut(&str, Channel, u64, u64)) -> Result<Vec<UpdateOutcome>> {
        let prefs = self.preferences()?;
        let mut done = Vec::new();
        for update in self.updates(catalog, platform)? {
            if automatic_only && (!(update.automatic || update.later) || ((prefs.only_when_closed || update.later) && update.open)) {
                continue;
            }
            if !self.state()?.get(&update.product, update.channel).is_some_and(|i| version_newer(&update.to, &i.current.version)) {
                continue;
            }
            let view = catalog.view(&update.product, update.channel, platform);
            let Some(artifact) = view.artifact else { continue };
            let product = update.product.clone();
            let channel = update.channel;
            if automatic_only && self.setup_may_run(&product, artifact).is_err() {
                if let Err(e) = self.set_later(&product, channel, true) {
                    done.push(UpdateOutcome { product, channel, from: update.from, to: update.to, error: Some(e.to_string()) });
                }
                continue;
            }
            let result = self.install_from(catalog, &product, channel, &update.to, artifact, &mut |have, total| progress(&product, channel, have, total));
            if result.is_ok() && update.later {
                let _ = self.set_later(&product, channel, false);
            }
            done.push(UpdateOutcome { product, channel, from: update.from, to: update.to, error: result.err().map(|e| e.to_string()) });
        }
        Ok(done)
    }

    pub fn rollback(&self, product: &str, channel: Channel) -> Result<Install> {
        self.rollback_stepped(product, channel, &mut |_, _| {})
    }

    pub fn rollback_stepped(&self, product: &str, channel: Channel, step: &mut dyn FnMut(&'static str, String)) -> Result<Install> {
        let held = crate::state::hold(&self.root)?;
        let mut state = self.state()?;
        let index = state.position(product, channel).ok_or_else(|| CoreError::NotInstalled(product.to_string()))?;
        let existing = state.installs[index].clone();
        let previous = existing.previous.ok_or_else(|| CoreError::NotInstalled(format!("an earlier version of {product}")))?;
        if !previous.path.exists() {
            return Err(CoreError::NotInstalled(format!("{product} {}", previous.version)));
        }
        step("find", previous.path.to_string_lossy().into_owned());
        if installers::flatpak_id(&previous.path).is_some() {
            if let Some(bundle) = installers::flatpak_bundle(&previous.path) {
                installers::flatpak_install(&bundle, true)?;
            }
        }
        let older = version_newer(&existing.current.version, &previous.version);
        let swapped = Install { product: existing.product, channel, current: previous, previous: Some(existing.current) };
        state.installs[index] = swapped.clone();
        state.save(&self.root)?;
        drop(held);
        step("swap", swapped.previous.as_ref().map(|p| p.version.clone()).unwrap_or_default());
        crate::shortcuts::place(&self.launch_target(product, channel).ok(), product, channel);
        if older {
            self.hold(product, channel)?;
            self.set_later(product, channel, false)?;
            step("hold", String::new());
        }
        Ok(swapped)
    }

    pub fn uninstall(&self, product: &str, channel: Channel) -> Result<()> {
        let held = crate::state::hold(&self.root)?;
        let mut state = self.state()?;
        let index = state.position(product, channel).ok_or_else(|| CoreError::NotInstalled(product.to_string()))?;
        let base = self.app_base(product, channel);
        let open = process::under(&base);
        if !open.is_empty() {
            return Err(CoreError::Running { what: product.to_string(), pids: open.iter().map(|r| r.pid).collect() });
        }
        if let Some(id) = installers::flatpak_id(&state.installs[index].current.path) {
            installers::flatpak_remove(&id)?;
        }
        for path in placed(&base, product, channel, &recorded_paths(state.get(product, channel)))? {
            fs::remove_dir_all(&path)?;
        }
        drop_records(&base, product, channel);
        drop_if_empty(&base);
        state.installs.remove(index);
        state.save(&self.root)?;
        crate::shortcuts::remove(product, channel);
        drop(held);
        let _ = self.set_later(product, channel, false);
        Ok(())
    }

    pub fn launch_target(&self, product: &str, channel: Channel) -> Result<PathBuf> {
        let state = self.state()?;
        let install = state.get(product, channel).ok_or_else(|| CoreError::NotInstalled(product.to_string()))?;
        if let Some(guide) = launch::guide(&install.current.path, product) {
            return Ok(guide);
        }
        if let Some(target) = find_target(&install.current.path, product)? {
            return Ok(target);
        }
        let target = deep_find(&install.current.path, product, 5).ok_or_else(|| CoreError::NotInstalled(format!("anything to open in {}", install.current.path.display())))?;
        if cfg!(target_os = "windows") {
            launch::window_only(&install.current.path, product, &target)?;
        }
        Ok(target)
    }

    pub fn start(&self, product: &str, channel: Channel) -> Result<launch::Started> {
        self.start_with(product, channel, None)
    }

    pub fn start_with(&self, product: &str, channel: Channel, file: Option<&Path>) -> Result<launch::Started> {
        let target = self.launch_target(product, channel)?;
        let folder = self.state()?.get(product, channel).map(|i| i.current.path.clone()).ok_or_else(|| CoreError::NotInstalled(product.to_string()))?;
        let guided = launch::guide(&folder, product).is_some_and(|g| g == target);
        let file = file.filter(|_| !guided);
        let mut quiet_zero = true;
        let mut cleared: Vec<u32> = Vec::new();
        if cfg!(target_os = "windows") && !guided {
            let running = process::under(&folder);
            quiet_zero = launch::app_open(&running, &folder);
            cleared = launch::strays(&running, &folder).into_iter().filter(|pid| process::stop(*pid)).collect();
            if !cleared.is_empty() {
                std::thread::sleep(std::time::Duration::from_millis(500));
            }
        }
        let child = if cfg!(target_os = "macos") {
            match file {
                Some(file) => Command::new("open").arg("-a").arg(&target).arg(file).spawn()?,
                None => Command::new("open").arg(&target).spawn()?,
            }
        } else {
            let drawing = crate::graphics::env(self.preferences().map(|p| p.graphics).unwrap_or_default());
            let mut command = if guided && cfg!(target_os = "linux") { launch::in_terminal(&target)? } else { crate::host::command_in(&target, None, &drawing) };
            launch::outside(&mut command);
            for (name, value) in &drawing {
                command.env(name, value);
            }
            if let Some(file) = file {
                command.arg(file);
            }
            if let Some(parent) = target.parent() {
                command.current_dir(parent);
            }
            #[cfg(target_os = "windows")]
            {
                use std::os::windows::process::CommandExt;
                command.creation_flags(if guided { launch::NEW_CONSOLE_WINDOW } else { launch::NO_CONSOLE_WINDOW });
            }
            command.spawn()?
        };
        Ok(launch::Started { pid: child.id(), name: launch::display_name(&folder, product), target, quiet_zero, cleared, child })
    }

    pub fn launch(&self, product: &str, channel: Channel) -> Result<u32> {
        Ok(self.start(product, channel)?.pid)
    }
}
