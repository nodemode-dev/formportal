use std::path::{Path, PathBuf};

use crate::Channel;

pub const GROUP: &str = "Form apps";

fn folder() -> Option<PathBuf> {
    let appdata = std::env::var_os("APPDATA").filter(|v| !v.is_empty())?;
    Some(PathBuf::from(appdata).join("Microsoft").join("Windows").join("Start Menu").join("Programs").join(GROUP))
}

fn file_name(name: &str, channel: Channel) -> String {
    let clean: String = name.chars().filter(|c| !matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') && !c.is_control()).collect();
    let suffix = match channel {
        Channel::Stable => "",
        Channel::Beta => " Beta",
        Channel::Nightly => " Nightly",
    };
    format!("{}{suffix}.lnk", clean.trim())
}

fn install_folder(target: &Path) -> Option<PathBuf> {
    let channel_named = |p: &Path| p.parent().and_then(|c| c.file_name()).is_some_and(|n| ["stable", "beta", "nightly"].contains(&n.to_string_lossy().as_ref()));
    target.ancestors().skip(1).find(|a| channel_named(a)).or(target.parent()).map(Path::to_path_buf)
}

pub fn place(target: &Option<PathBuf>, product: &str, channel: Channel) {
    let Some(target) = target else { return };
    if cfg!(target_os = "linux") {
        crate::menu::place(target, product, channel);
        return;
    }
    if !cfg!(target_os = "windows") || target.extension().is_none_or(|e| !e.eq_ignore_ascii_case("exe")) {
        return;
    }
    let Some(dir) = folder() else { return };
    let name = install_folder(target).map(|f| crate::launch::display_name(&f, product)).unwrap_or_else(|| product.to_string());
    remove(product, channel);
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let link = dir.join(file_name(&name, channel));
    let script = "$s = (New-Object -ComObject WScript.Shell).CreateShortcut($env:FP_LINK); $s.TargetPath = $env:FP_TARGET; $s.WorkingDirectory = $env:FP_DIR; $s.IconLocation = $env:FP_TARGET + ',0'; $s.Description = $env:FP_PRODUCT; $s.Save()";
    let work = target.parent().map(Path::to_path_buf).unwrap_or_default();
    run(script, &[("FP_LINK", link.as_os_str()), ("FP_TARGET", target.as_os_str()), ("FP_DIR", work.as_os_str()), ("FP_PRODUCT", std::ffi::OsStr::new(&marker(product, channel)))]);
}

pub fn remove(product: &str, channel: Channel) {
    if cfg!(target_os = "linux") {
        crate::menu::remove(product, channel);
        return;
    }
    if !cfg!(target_os = "windows") {
        return;
    }
    let Some(dir) = folder() else { return };
    if !dir.is_dir() {
        return;
    }
    let script = "$w = New-Object -ComObject WScript.Shell; Get-ChildItem -LiteralPath $env:FP_DIR -Filter *.lnk | Where-Object { $w.CreateShortcut($_.FullName).Description -eq $env:FP_PRODUCT } | Remove-Item -Force";
    run(script, &[("FP_DIR", dir.as_os_str()), ("FP_PRODUCT", std::ffi::OsStr::new(&marker(product, channel)))]);
    let _ = std::fs::remove_dir(&dir);
}

fn marker(product: &str, channel: Channel) -> String {
    format!("FormPortal {product} {}", crate::portal::channel_name(channel))
}

#[cfg(target_os = "windows")]
fn run(script: &str, vars: &[(&str, &std::ffi::OsStr)]) {
    use std::os::windows::process::CommandExt;
    let mut command = std::process::Command::new("powershell");
    command.args(["-NoProfile", "-NonInteractive", "-Command", script]).creation_flags(crate::launch::NO_CONSOLE_WINDOW);
    for (key, value) in vars {
        command.env(key, value);
    }
    let _ = command.output();
}

#[cfg(not(target_os = "windows"))]
fn run(_script: &str, _vars: &[(&str, &std::ffi::OsStr)]) {}
