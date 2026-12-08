use std::path::Path;
use std::process::Command;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

pub const ENV: &str = "FORMAI_GRAPHICS";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Graphics {
    Standard,
    Compatibility,
    Software,
    #[default]
    #[serde(other)]
    Auto,
}

impl Graphics {
    pub const ALL: [Graphics; 4] = [Graphics::Auto, Graphics::Standard, Graphics::Compatibility, Graphics::Software];

    pub fn name(self) -> &'static str {
        match self {
            Graphics::Auto => "auto",
            Graphics::Standard => "standard",
            Graphics::Compatibility => "compatibility",
            Graphics::Software => "software",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|g| g.name() == text.trim().to_lowercase())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Detected {
    pub mode: Graphics,
    pub adapters: Vec<String>,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GraphicsView {
    pub chosen: Graphics,
    pub used: Graphics,
    pub detected: Detected,
    pub env: Vec<(String, String)>,
}

const LINUX_OLDER: [&str; 2] = ["radeon", "nouveau"];
const LINUX_VIRTUAL: [&str; 7] = ["virtio-pci", "virtio_gpu", "qxl", "bochs-drm", "cirrus", "vboxvideo", "vmwgfx"];
const LINUX_NONE: [&str; 3] = ["simpledrm", "efifb", "simple-framebuffer"];

fn number_after(name: &str, prefix: &str) -> Option<u32> {
    let at = name.find(prefix)? + prefix.len();
    let digits: String = name[at..].chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse().ok().map(|n| if digits.len() == 3 || digits.len() == 4 { n } else { 0 })
}

pub fn older_card(name: &str) -> Option<&'static str> {
    let name = name.to_lowercase();
    if name.contains("microsoft basic display") || name.contains("microsoft basic render") || name.contains("llvmpipe") || name.contains("softpipe") {
        return Some("software");
    }
    if name.contains("ati radeon") || name.contains("radeon x") {
        return Some("older");
    }
    if let Some(n) = number_after(&name, "radeon hd ") {
        if (2000..7700).contains(&n) || (8000..8600).contains(&n) {
            return Some("older");
        }
    }
    if let Some(n) = number_after(&name, "radeon r5 ") {
        if (200..300).contains(&n) {
            return Some("older");
        }
    }
    for prefix in ["geforce gt ", "geforce gts "] {
        if let Some(n) = number_after(&name, prefix) {
            if (100..800).contains(&n) {
                return Some("older");
            }
        }
    }
    if let Some(n) = number_after(&name, "geforce gtx ") {
        if (200..600).contains(&n) {
            return Some("older");
        }
    }
    if let Some(n) = number_after(&name, "geforce ") {
        if (6000..10000).contains(&n) || (100..500).contains(&n) {
            return Some("older");
        }
    }
    if name.contains("graphics media accelerator") || name.contains("intel(r) g4") || name.contains("intel(r) q4") || name.trim_end().ends_with("intel(r) hd graphics") {
        return Some("older");
    }
    if let Some(n) = number_after(&name, "hd graphics ") {
        if [2000, 2500, 3000, 4000].contains(&n) {
            return Some("older");
        }
    }
    None
}

fn linux_drivers(drm: &Path) -> Vec<String> {
    let mut found = Vec::new();
    let Ok(entries) = std::fs::read_dir(drm) else { return found };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !name.starts_with("card") || name.contains('-') {
            continue;
        }
        if let Ok(target) = std::fs::read_link(entry.path().join("device").join("driver")) {
            if let Some(driver) = target.file_name() {
                found.push(driver.to_string_lossy().into_owned());
            }
        }
    }
    found.sort();
    found.dedup();
    found
}

pub fn judge_linux(drivers: &[String]) -> Detected {
    let adapters = drivers.to_vec();
    if drivers.is_empty() {
        return Detected { mode: Graphics::Standard, adapters, reason: "no graphics card was found to judge, so FormPortal leaves graphics as they are".to_string() };
    }
    if drivers.iter().all(|d| LINUX_NONE.contains(&d.as_str())) {
        return Detected { mode: Graphics::Software, adapters, reason: "no graphics driver is loaded, so drawing happens on the processor".to_string() };
    }
    let modern = drivers.iter().any(|d| !LINUX_OLDER.contains(&d.as_str()) && !LINUX_VIRTUAL.contains(&d.as_str()) && !LINUX_NONE.contains(&d.as_str()));
    if modern {
        return Detected { mode: Graphics::Standard, adapters, reason: "the graphics card has a current driver".to_string() };
    }
    if drivers.iter().any(|d| LINUX_VIRTUAL.contains(&d.as_str())) {
        return Detected { mode: Graphics::Compatibility, adapters, reason: "this is a virtual machine's graphics adapter, which has no Vulkan and an older OpenGL".to_string() };
    }
    Detected { mode: Graphics::Compatibility, adapters, reason: "the graphics card uses an older driver (radeon or nouveau), which has no Vulkan and an older OpenGL".to_string() }
}

pub fn judge_names(names: &[String]) -> Detected {
    let adapters = names.to_vec();
    if names.is_empty() {
        return Detected { mode: Graphics::Standard, adapters, reason: "no graphics card was named, so FormPortal leaves graphics as they are".to_string() };
    }
    let verdicts: Vec<Option<&str>> = names.iter().map(|n| older_card(n)).collect();
    if verdicts.iter().any(Option::is_none) {
        return Detected { mode: Graphics::Standard, adapters, reason: "the graphics card is recent enough for the apps' renderers".to_string() };
    }
    if verdicts.iter().all(|v| *v == Some("software")) {
        return Detected { mode: Graphics::Software, adapters, reason: "only Windows' basic display driver is in use, so drawing happens on the processor".to_string() };
    }
    Detected { mode: Graphics::Compatibility, adapters, reason: "the graphics card is an older model whose driver has no Vulkan and an older OpenGL".to_string() }
}

fn windows_names() -> Vec<String> {
    let key = r"HKLM\SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}";
    let mut command = Command::new("reg");
    command.args(["query", key, "/s", "/v", "DriverDesc"]);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    let Ok(output) = command.output() else { return Vec::new() };
    let mut names: Vec<String> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| line.trim().strip_prefix("DriverDesc").map(|rest| rest.trim().trim_start_matches("REG_SZ").trim().to_string()))
        .filter(|n| !n.is_empty())
        .collect();
    names.sort();
    names.dedup();
    names
}

pub fn detect() -> &'static Detected {
    static FOUND: OnceLock<Detected> = OnceLock::new();
    FOUND.get_or_init(|| {
        if cfg!(target_os = "linux") {
            judge_linux(&linux_drivers(Path::new("/sys/class/drm")))
        } else if cfg!(target_os = "windows") {
            judge_names(&windows_names())
        } else {
            Detected { mode: Graphics::Standard, adapters: Vec::new(), reason: "macOS draws with Metal on every Mac these apps run on".to_string() }
        }
    })
}

pub fn used(chosen: Graphics) -> Graphics {
    match chosen {
        Graphics::Auto => detect().mode,
        other => other,
    }
}

pub fn env_for(mode: Graphics, os: &str) -> Vec<(&'static str, &'static str)> {
    let name = match mode {
        Graphics::Auto | Graphics::Standard => return vec![(ENV, "standard")],
        Graphics::Compatibility => "compatibility",
        Graphics::Software => "software",
    };
    let mut env = vec![(ENV, name)];
    match (mode, os) {
        (Graphics::Compatibility, "linux") => env.extend([("WEBKIT_DISABLE_DMABUF_RENDERER", "1"), ("WEBKIT_DISABLE_COMPOSITING_MODE", "1"), ("GSK_RENDERER", "gl"), ("WGPU_BACKEND", "gl")]),
        (Graphics::Software, "linux") => env.extend([
            ("WEBKIT_DISABLE_DMABUF_RENDERER", "1"),
            ("WEBKIT_DISABLE_COMPOSITING_MODE", "1"),
            ("WEBKIT_SKIA_ENABLE_CPU_RENDERING", "1"),
            ("LIBGL_ALWAYS_SOFTWARE", "1"),
            ("GALLIUM_DRIVER", "llvmpipe"),
            ("GSK_RENDERER", "cairo"),
            ("WGPU_BACKEND", "gl"),
            ("QT_QUICK_BACKEND", "software"),
        ]),
        (Graphics::Compatibility, "windows") => env.extend([
            ("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS", "--use-angle=d3d11 --disable-features=Vulkan --disable-gpu-rasterization --disable-zero-copy"),
            ("WGPU_BACKEND", "gl"),
            ("QT_OPENGL", "angle"),
            ("GSK_RENDERER", "gl"),
        ]),
        (Graphics::Software, "windows") => env.extend([
            ("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS", "--disable-gpu --disable-gpu-compositing"),
            ("QT_OPENGL", "software"),
            ("QT_QUICK_BACKEND", "software"),
            ("GSK_RENDERER", "cairo"),
        ]),
        _ => {}
    }
    env
}

fn os_name() -> &'static str {
    if cfg!(target_os = "linux") {
        "linux"
    } else if cfg!(target_os = "windows") {
        "windows"
    } else {
        "macos"
    }
}

pub fn env(chosen: Graphics) -> Vec<(&'static str, &'static str)> {
    env_for(used(chosen), os_name()).into_iter().filter(|(name, _)| *name == ENV || std::env::var_os(name).is_none()).collect()
}

pub fn apply(command: &mut Command, chosen: Graphics) {
    for (name, value) in env(chosen) {
        command.env(name, value);
    }
}

pub fn for_self(chosen: Graphics) {
    for (name, value) in env(chosen) {
        if name != ENV {
            std::env::set_var(name, value);
        }
    }
}

pub fn view(chosen: Graphics) -> GraphicsView {
    GraphicsView { chosen, used: used(chosen), detected: detect().clone(), env: env(chosen).into_iter().map(|(k, v)| (k.to_string(), v.to_string())).collect() }
}
