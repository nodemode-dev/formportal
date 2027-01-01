use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::error::{CoreError, Result};

const TOOL_FOLDERS: [&str; 4] = ["/usr/bin", "/bin", "/usr/sbin", "/sbin"];
const PROMPT_CLOSED: i32 = 126;
const NOT_ALLOWED: i32 = 127;
const LOCK_SECONDS: u32 = 120;
const SPOKEN: [&str; 3] = ["E: ", "Error executing command as another user: ", "error: "];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Package {
    Deb,
    Rpm,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Installed {
    Package(Package),
    AppImage,
    Unknown,
}

enum Stopped {
    Closed,
    Failed(String),
}

impl Package {
    pub fn extension(self) -> &'static str {
        match self {
            Package::Deb => "deb",
            Package::Rpm => "rpm",
        }
    }

    fn starts(self) -> &'static [u8] {
        match self {
            Package::Deb => b"!<arch>\ndebian-binary",
            Package::Rpm => &[0xed, 0xab, 0xee, 0xdb],
        }
    }
}

impl Installed {
    pub fn takes(self, address: &str) -> bool {
        let wanted = match self {
            Installed::Package(package) => package.extension(),
            Installed::AppImage => "appimage",
            Installed::Unknown => return false,
        };
        let name = address.split(['?', '#']).next().unwrap_or_default();
        name.rsplit_once('.').is_some_and(|(_, end)| end.eq_ignore_ascii_case(wanted))
    }
}

fn tool(name: &str) -> Option<PathBuf> {
    TOOL_FOLDERS.iter().map(|folder| Path::new(folder).join(name)).find(|path| path.is_file())
}

fn line(package: Package, file: &Path) -> Option<Vec<OsString>> {
    let mut line: Vec<OsString> = match package {
        Package::Deb => match tool("apt-get") {
            Some(apt) => vec![apt.into(), "install".into(), "--yes".into(), "--no-remove".into(), "-o".into(), format!("DPkg::Lock::Timeout={LOCK_SECONDS}").into()],
            None => vec![tool("dpkg")?.into(), "--install".into()],
        },
        Package::Rpm => vec![tool("rpm")?.into(), "--upgrade".into()],
    };
    line.push(file.into());
    Some(line)
}

pub fn by_hand(package: Package, file: &Path) -> String {
    let path = file.display().to_string();
    let plain = path.chars().all(|c| c.is_alphanumeric() || "/._-+".contains(c));
    let file = if plain { path } else { format!("'{}'", path.replace('\'', r"'\''")) };
    match package {
        Package::Deb => format!("sudo apt install {file}"),
        Package::Rpm => format!("sudo rpm --upgrade {file}"),
    }
}

fn reason(stderr: &[u8]) -> String {
    let said = String::from_utf8_lossy(stderr);
    let lines: Vec<&str> = said.lines().map(str::trim).filter(|line| !line.is_empty()).collect();
    let told = SPOKEN.iter().find_map(|start| lines.iter().enumerate().find_map(|(at, line)| line.strip_prefix(start).map(|rest| (at, rest))));
    let said = match told {
        Some((at, rest)) if rest.ends_with(':') => format!("{rest} {}", lines.get(at + 1).unwrap_or(&"")),
        Some((_, rest)) => rest.to_string(),
        None => lines.last().unwrap_or(&"no reason given").to_string(),
    };
    said.trim_end_matches(['.', ' ', ':']).to_string()
}

fn as_administrator(package: Package, file: &Path) -> std::result::Result<(), Stopped> {
    const NO_WINDOW: &str = "this computer has no way to ask for your password in a window";
    let (Some(ask), Some(line)) = (tool("pkexec"), line(package, file)) else { return Err(Stopped::Failed(NO_WINDOW.to_string())) };
    let mut command = Command::new(ask);
    command.arg("--disable-internal-agent").args(line).stdin(Stdio::null());
    let output = crate::launch::outside(&mut command).output().map_err(|e| Stopped::Failed(format!("{NO_WINDOW} ({e})")))?;
    match output.status.code() {
        Some(0) => Ok(()),
        Some(PROMPT_CLOSED) => Err(Stopped::Closed),
        Some(NOT_ALLOWED) => Err(Stopped::Failed(format!("this computer did not allow it ({})", reason(&output.stderr)))),
        _ => Err(Stopped::Failed(format!("the system's package installer stopped ({})", reason(&output.stderr)))),
    }
}

pub fn install(package: Package, bytes: &[u8], version: &str, folder: &Path) -> Result<()> {
    if !bytes.starts_with(package.starts()) {
        return Err(CoreError::Invalid(format!("the update that arrived is not a .{} package, which is how this FormPortal was installed. Nothing was changed", package.extension())));
    }
    fs::create_dir_all(folder)?;
    let file = folder.join(format!("formportal-{version}.{}", package.extension()));
    fs::write(&file, bytes)?;
    match as_administrator(package, &file) {
        Ok(()) => {
            let _ = fs::remove_file(&file);
            Ok(())
        }
        Err(Stopped::Closed) => {
            let _ = fs::remove_file(&file);
            Err(CoreError::Invalid("the password window was closed, so nothing was changed".to_string()))
        }
        Err(Stopped::Failed(why)) => Err(CoreError::Invalid(format!(
            "version {version} is downloaded and checked, but {why}. To install it yourself, run this in a terminal and start FormPortal again: {}",
            by_hand(package, &file)
        ))),
    }
}
