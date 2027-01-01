use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};

pub mod access;
pub mod agents;
pub mod appimage;
pub mod assistant;
pub mod benchmarks;
pub mod deploy;
pub mod download;
pub mod error;
pub mod files;
pub mod fonts;
pub mod formportal_paths;
pub mod github;
pub mod graphics;
pub mod host;
pub mod mcp_check;
pub mod media;
pub mod extensions;
pub mod installers;
pub mod keys;
pub mod later;
pub mod launch;
pub mod learn;
pub mod links;
pub mod login;
pub mod menu;
pub mod mirror;
pub mod packages;
pub mod places;
pub mod policy;
pub mod portal;
pub mod prefs;
pub mod process;
pub mod programs;
pub mod providers;
pub mod releases;
pub mod renamed;
pub mod repair;
pub mod sealed;
pub mod selfpackage;
pub mod selfupdate;
pub mod shortcuts;
pub mod share;
pub mod signature;
pub mod site;
pub mod state;
pub mod stock;
pub mod store;
pub mod templates;
pub mod web;

pub use error::CoreError;
pub use portal::{Portal, Update, UpdateOutcome};
pub use prefs::Preferences;

pub fn version_newer(candidate: &str, current: &str) -> bool {
    fn split(v: &str) -> (Vec<u64>, Option<&str>) {
        let v = v.trim().trim_start_matches('v');
        let v = v.split_once('+').map_or(v, |(v, _)| v);
        let (core, pre) = match v.split_once('-') {
            Some((c, p)) => (c, Some(p)),
            None => (v, None),
        };
        (core.split('.').map(|n| n.parse().unwrap_or(0)).collect(), pre)
    }
    let (a, ap) = split(candidate);
    let (b, bp) = split(current);
    let width = a.len().max(b.len());
    for i in 0..width {
        let (x, y) = (a.get(i).copied().unwrap_or(0), b.get(i).copied().unwrap_or(0));
        if x != y {
            return x > y;
        }
    }
    match (ap, bp) {
        (None, Some(_)) => true,
        (Some(x), Some(y)) => prerelease_newer(x, y),
        _ => false,
    }
}

fn prerelease_newer(candidate: &str, current: &str) -> bool {
    use std::cmp::Ordering;
    fn numeric(part: &str) -> bool {
        !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit())
    }
    let mut a = candidate.split('.');
    let mut b = current.split('.');
    loop {
        let order = match (a.next(), b.next()) {
            (None, None) => return false,
            (Some(_), None) => return true,
            (None, Some(_)) => return false,
            (Some(x), Some(y)) => match (numeric(x), numeric(y)) {
                (true, true) => x.trim_start_matches('0').len().cmp(&y.trim_start_matches('0').len()).then_with(|| x.trim_start_matches('0').cmp(y.trim_start_matches('0'))),
                (true, false) => Ordering::Less,
                (false, true) => Ordering::Greater,
                (false, false) => x.cmp(y),
            },
        };
        if order != Ordering::Equal {
            return order == Ordering::Greater;
        }
    }
}

pub fn plain_name(name: &str) -> bool {
    !name.is_empty() && !name.starts_with('.') && name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '+' | '_'))
}
pub use state::{Install, InstalledVersion, State};

pub const CORE_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const CATALOG_FORMAT: &str = "formai-catalog";
pub const CATALOG_FORMAT_VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProductState {
    Prelaunch,
    Public,
    Live,
}

pub type ProductKind = String;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Channel {
    Stable,
    Beta,
    Nightly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Os {
    Macos,
    Windows,
    Linux,
    Android,
    Ios,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Arch {
    #[serde(rename = "arm64")]
    Arm64,
    #[serde(rename = "x86_64")]
    X86_64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ArtifactKind {
    Zip,
    Dmg,
    Appimage,
    Msi,
    Nsis,
    Deb,
    Rpm,
    Apk,
    Ipa,
    Flatpak,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LinuxPackage {
    Appimage,
    Deb,
    Rpm,
    Flatpak,
    #[default]
    #[serde(other)]
    Auto,
}

static LINUX_PACKAGE: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

impl LinuxPackage {
    pub const ALL: [LinuxPackage; 5] = [LinuxPackage::Auto, LinuxPackage::Appimage, LinuxPackage::Deb, LinuxPackage::Rpm, LinuxPackage::Flatpak];
    pub const ORDER: [ArtifactKind; 4] = [ArtifactKind::Appimage, ArtifactKind::Deb, ArtifactKind::Rpm, ArtifactKind::Flatpak];

    pub fn name(self) -> &'static str {
        match self {
            LinuxPackage::Auto => "auto",
            LinuxPackage::Appimage => "appimage",
            LinuxPackage::Deb => "deb",
            LinuxPackage::Rpm => "rpm",
            LinuxPackage::Flatpak => "flatpak",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.name() == text.trim().to_lowercase())
    }

    pub fn kind(self) -> Option<ArtifactKind> {
        match self {
            LinuxPackage::Auto => None,
            LinuxPackage::Appimage => Some(ArtifactKind::Appimage),
            LinuxPackage::Deb => Some(ArtifactKind::Deb),
            LinuxPackage::Rpm => Some(ArtifactKind::Rpm),
            LinuxPackage::Flatpak => Some(ArtifactKind::Flatpak),
        }
    }

    pub fn rank(self, kind: ArtifactKind) -> usize {
        if self.kind() == Some(kind) {
            return 0;
        }
        1 + Self::ORDER.iter().position(|k| *k == kind).unwrap_or(Self::ORDER.len())
    }

    pub fn prefer(self) {
        LINUX_PACKAGE.store(Self::ALL.iter().position(|p| *p == self).unwrap_or(0) as u8, std::sync::atomic::Ordering::Relaxed);
    }

    pub fn preferred() -> Self {
        Self::ALL.get(LINUX_PACKAGE.load(std::sync::atomic::Ordering::Relaxed) as usize).copied().unwrap_or_default()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Artifact {
    pub platform: Os,
    pub arch: Arch,
    pub kind: ArtifactKind,
    pub file: String,
    pub url: String,
    pub bytes: u64,
    pub sha256: String,
    pub minimum_os: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signature: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Release {
    pub version: String,
    pub published: String,
    pub notes: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit: Option<String>,
    pub artifacts: Vec<Artifact>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub history: Vec<Release>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agents: Option<ReleaseAgents>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentAsset {
    pub file: String,
    pub url: String,
    pub bytes: u64,
    pub sha256: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReleaseAgents {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub manifest: Option<AgentAsset>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skills: Option<AgentAsset>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProductAgents {
    #[serde(default)]
    pub mcp: bool,
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "launch_line")]
    pub mcp_launch: Option<McpLaunch>,
    #[serde(default)]
    pub skills: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpLaunch {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub binary: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub command: String,
    #[serde(default)]
    pub args: Vec<String>,
}

fn launch_line<'de, D: serde::Deserializer<'de>>(from: D) -> Result<Option<McpLaunch>, D::Error> {
    let raw = serde_json::Value::deserialize(from)?;
    Ok(serde_json::from_value(raw).ok())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct VersionView<'a> {
    pub version: &'a str,
    pub published: &'a str,
    pub notes: &'a str,
    pub latest: bool,
    pub artifact: Option<&'a Artifact>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Product {
    pub id: String,
    pub name: String,
    pub kind: ProductKind,
    pub summary: String,
    pub identifier: String,
    pub repository: String,
    pub licence: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub project_extensions: Vec<String>,
    pub state: ProductState,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agents: Option<ProductAgents>,
    pub channels: BTreeMap<Channel, Release>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub publisher_keys: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub held_back: Option<HeldBack>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeldBack {
    pub version: String,
    pub signature: String,
    pub why: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Catalog {
    pub format: String,
    pub format_version: u32,
    pub generated: String,
    pub origin: String,
    #[serde(default)]
    pub fixture: bool,
    pub products: Vec<Product>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Platform {
    pub os: Os,
    pub arch: Arch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Availability {
    Unreleased,
    NoRelease,
    Available,
    OtherPlatform,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ChannelView<'a> {
    pub product: &'a str,
    pub channel: Channel,
    pub availability: Availability,
    pub version: Option<&'a str>,
    pub artifact: Option<&'a Artifact>,
}

#[derive(Debug)]
pub enum CatalogError {
    Parse(serde_json::Error),
    Format(String),
    FormatVersion(u32),
}

impl fmt::Display for CatalogError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CatalogError::Parse(e) => write!(f, "the catalogue is not valid: {e}"),
            CatalogError::Format(found) => write!(f, "this is not a formai catalogue (format is {found:?})"),
            CatalogError::FormatVersion(found) => {
                write!(f, "catalogue format {found} is newer than this build reads ({CATALOG_FORMAT_VERSION})")
            }
        }
    }
}

impl std::error::Error for CatalogError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            CatalogError::Parse(e) => Some(e),
            _ => None,
        }
    }
}

fn sysctl(key: &str) -> Option<String> {
    let out = std::process::Command::new("/usr/sbin/sysctl").args(["-n", key]).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

impl Platform {
    pub fn current() -> Self {
        static CURRENT: std::sync::OnceLock<Platform> = std::sync::OnceLock::new();
        *CURRENT.get_or_init(|| {
            let os = if cfg!(target_os = "macos") {
                Os::Macos
            } else if cfg!(target_os = "windows") {
                Os::Windows
            } else if cfg!(target_os = "android") {
                Os::Android
            } else if cfg!(target_os = "linux") {
                Os::Linux
            } else {
                Os::Other
            };
            let built = if cfg!(target_arch = "aarch64") { Arch::Arm64 } else { Arch::X86_64 };
            Platform::detect(os, built, &sysctl)
        })
    }

    pub fn detect(os: Os, built: Arch, sysctl: &dyn Fn(&str) -> Option<String>) -> Self {
        let set = |key: &str| sysctl(key).is_some_and(|v| v.trim() == "1");
        let arch = if os == Os::Macos && built == Arch::X86_64 && (set("hw.optional.arm64") || set("sysctl.proc_translated")) { Arch::Arm64 } else { built };
        Platform { os, arch }
    }

    pub fn fallback(&self) -> Option<Arch> {
        (self.arch == Arch::Arm64 && matches!(self.os, Os::Macos | Os::Windows)).then_some(Arch::X86_64)
    }

    pub fn translated(&self, artifact: &Artifact) -> bool {
        artifact.arch != self.arch
    }
}

impl Release {
    pub fn artifact_for(&self, platform: Platform) -> Option<&Artifact> {
        self.artifact_as(platform, LinuxPackage::preferred())
    }

    pub fn artifact_as(&self, platform: Platform, package: LinuxPackage) -> Option<&Artifact> {
        let built_for = |arch: Arch| {
            let mut fits = self.artifacts.iter().filter(|a| a.platform == platform.os && a.arch == arch && a.kind != ArtifactKind::Unknown);
            if platform.os == Os::Linux {
                fits.min_by_key(|a| package.rank(a.kind))
            } else {
                fits.next()
            }
        };
        built_for(platform.arch).or_else(|| platform.fallback().and_then(built_for))
    }

    pub fn artifact_installed(&self, platform: Platform, sha256: &str) -> Option<&Artifact> {
        self.artifacts.iter().find(|a| a.platform == platform.os && a.sha256 == sha256)
    }
}

impl Catalog {
    pub fn from_json(text: &str) -> Result<Self, CatalogError> {
        let mut raw: serde_json::Value = serde_json::from_str(text).map_err(CatalogError::Parse)?;
        packages::fold(&mut raw);
        renamed::catalogue(&mut raw);
        let mut catalog: Catalog = serde_json::from_value(raw).map_err(CatalogError::Parse)?;
        if catalog.format != CATALOG_FORMAT {
            return Err(CatalogError::Format(catalog.format));
        }
        if catalog.format_version != CATALOG_FORMAT_VERSION {
            return Err(CatalogError::FormatVersion(catalog.format_version));
        }
        for product in &mut catalog.products {
            product.held_back = None;
        }
        Ok(catalog)
    }

    pub fn product(&self, id: &str) -> Option<&Product> {
        self.products.iter().find(|p| p.id == id)
    }

    pub fn versions(&self, id: &str, channel: Channel, platform: Platform) -> Vec<VersionView<'_>> {
        let Some(product) = self.product(id).filter(|p| p.state != ProductState::Prelaunch || !p.channels.is_empty()) else { return Vec::new() };
        let Some(latest) = product.channels.get(&channel) else { return Vec::new() };
        std::iter::once((latest, true))
            .chain(latest.history.iter().map(|r| (r, false)))
            .map(|(r, newest)| VersionView { version: &r.version, published: &r.published, notes: &r.notes, latest: newest, artifact: r.artifact_for(platform) })
            .collect()
    }

    pub fn release_of(&self, id: &str, channel: Channel, version: &str) -> Option<&Release> {
        let latest = self.product(id)?.channels.get(&channel)?;
        std::iter::once(latest).chain(latest.history.iter()).find(|r| r.version == version)
    }

    pub fn view<'a>(&'a self, id: &'a str, channel: Channel, platform: Platform) -> ChannelView<'a> {
        let unreleased = ChannelView { product: id, channel, availability: Availability::Unreleased, version: None, artifact: None };
        let Some(product) = self.product(id) else {
            return unreleased;
        };
        if product.state == ProductState::Prelaunch && product.channels.is_empty() {
            return unreleased;
        }
        let Some(release) = product.channels.get(&channel) else {
            return ChannelView { availability: Availability::NoRelease, ..unreleased };
        };
        let artifact = release.artifact_for(platform);
        ChannelView {
            product: id,
            channel,
            availability: if artifact.is_some() { Availability::Available } else { Availability::OtherPlatform },
            version: Some(&release.version),
            artifact,
        }
    }
}
