use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::error::{CoreError, Result};

fn run(command: &mut Command, what: &str, tool: &str) -> Result<()> {
    let output = crate::launch::outside(command).stdin(Stdio::null()).output().map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            CoreError::Archive(format!("unpacking a {what} needs {tool}, which this computer does not have"))
        } else {
            CoreError::Io(e)
        }
    })?;
    if output.status.success() {
        return Ok(());
    }
    let said = String::from_utf8_lossy(&output.stderr).trim().lines().last().unwrap_or("").to_string();
    Err(CoreError::Archive(format!("{tool} could not unpack the {what}{}", if said.is_empty() { String::new() } else { format!(": {said}") })))
}

fn absolute(path: &Path) -> Result<PathBuf> {
    Ok(if path.is_absolute() { path.to_path_buf() } else { std::env::current_dir()?.join(path) })
}

pub fn deb(file: &Path, into: &Path) -> Result<()> {
    let (file, into) = (absolute(file)?, absolute(into)?);
    let tried = run(crate::host::command("dpkg-deb").arg("-x").arg(&file).arg(&into), "deb package", "dpkg-deb");
    if tried.is_ok() {
        return tried;
    }
    let script = "bsdtar -xOf \"$1\" 'data.tar*' | bsdtar -xf - -C \"$2\"";
    if run(crate::host::command("sh").arg("-c").arg(script).arg("sh").arg(&file).arg(&into), "deb package", "bsdtar").is_ok() {
        return Ok(());
    }
    tried
}

const DETACH_ATTEMPTS: u32 = 4;
pub const FLATPAK_ID: &str = "flatpak.id";

pub fn flatpak_id(dir: &Path) -> Option<String> {
    fs::read_to_string(dir.join(FLATPAK_ID)).ok().map(|t| t.trim().to_string()).filter(|t| !t.is_empty())
}

pub fn flatpak_bundle(dir: &Path) -> Option<PathBuf> {
    fs::read_dir(dir).ok()?.flatten().map(|e| e.path()).find(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("flatpak")))
}

pub fn flatpak_install(bundle: &Path, reinstall: bool) -> Result<()> {
    let mut command = crate::host::command("flatpak");
    command.args(["install", "--user", "--noninteractive", "-y", if reinstall { "--reinstall" } else { "--or-update" }, "--bundle"]).arg(absolute(bundle)?);
    run(&mut command, "Flatpak bundle", "flatpak")
}

pub fn flatpak_remove(id: &str) -> Result<()> {
    let output = crate::host::command("flatpak").args(["uninstall", "--user", "--noninteractive", "-y", id]).stdin(Stdio::null()).output();
    match output {
        Ok(done) if done.status.success() => Ok(()),
        Ok(done) => {
            let said = String::from_utf8_lossy(&done.stderr).to_string();
            if said.contains("not installed") || said.contains("No installed refs") {
                Ok(())
            } else {
                Err(CoreError::Archive(format!("flatpak could not remove {id}: {}", said.trim().lines().last().unwrap_or(""))))
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(CoreError::Io(e)),
    }
}

pub fn flatpak(file: &Path, into: &Path, product: &str) -> Result<()> {
    use std::io::Read;
    let name = file.file_name().ok_or_else(|| CoreError::Archive("the Flatpak bundle has no name".to_string()))?;
    let bundle = into.join(name);
    fs::copy(file, &bundle)?;
    let mut head = Vec::new();
    fs::File::open(&bundle)?.take(1024 * 1024).read_to_end(&mut head)?;
    let id = crate::packages::flatpak_app_id(&head).ok_or_else(|| CoreError::Archive("the Flatpak bundle does not name its app".to_string()))?;
    flatpak_install(&bundle, false)?;
    fs::write(into.join(FLATPAK_ID), &id)?;
    let launcher = into.join(product);
    fs::write(&launcher, format!("#!/bin/sh\nexec flatpak run {id} \"$@\"\n"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&launcher, fs::Permissions::from_mode(0o755))?;
    }
    Ok(())
}

pub fn rpm(file: &Path, into: &Path) -> Result<()> {
    let file = absolute(file)?;
    if run(Command::new("bsdtar").arg("-xf").arg(&file).arg("-C").arg(into), "rpm package", "bsdtar").is_ok() {
        return Ok(());
    }
    let script = "rpm2cpio \"$1\" | cpio -idm --quiet";
    run(Command::new("sh").arg("-c").arg(script).arg("sh").arg(&file).current_dir(into), "rpm package", "rpm2cpio and cpio")
}

fn attach(file: &Path, mount: &Path) -> Result<()> {
    use std::io::Write;
    let mut child = Command::new("hdiutil")
        .args(["attach", "-nobrowse", "-readonly", "-noautoopen", "-noverify", "-mountpoint"])
        .arg(mount)
        .arg(file)
        .env("PAGER", "cat")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                CoreError::Archive("unpacking a disk image needs hdiutil, which this computer does not have".to_string())
            } else {
                CoreError::Io(e)
            }
        })?;
    if let Some(mut answer) = child.stdin.take() {
        let _ = answer.write_all(&b"Y\n".repeat(8));
    }
    let output = child.wait_with_output()?;
    if output.status.success() {
        return Ok(());
    }
    let said = String::from_utf8_lossy(&output.stderr).trim().lines().last().unwrap_or("").to_string();
    Err(CoreError::Archive(format!("hdiutil could not open the disk image{}", if said.is_empty() { String::new() } else { format!(": {said}") })))
}

fn visible(path: &Path) -> bool {
    let hidden = path.file_name().map(|n| n.to_string_lossy().starts_with('.')).unwrap_or(true);
    let link = fs::symlink_metadata(path).map(|m| m.file_type().is_symlink()).unwrap_or(true);
    !hidden && !link
}

fn detach(mount: &Path) {
    for attempt in 1..=DETACH_ATTEMPTS {
        let mut command = Command::new("hdiutil");
        command.args(["detach", "-quiet"]).arg(mount);
        if attempt == DETACH_ATTEMPTS {
            command.arg("-force");
        }
        if command.status().is_ok_and(|s| s.success()) {
            break;
        }
        if attempt < DETACH_ATTEMPTS {
            std::thread::sleep(std::time::Duration::from_secs(1));
        }
    }
    let _ = fs::remove_dir(mount);
}

fn mount_point() -> Result<PathBuf> {
    let made = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let mount = std::env::temp_dir().join(format!("formportal-mount-{}-{made}", std::process::id()));
    fs::create_dir(&mount)?;
    Ok(mount.canonicalize().unwrap_or(mount))
}

pub fn dmg(file: &Path, into: &Path) -> Result<()> {
    let older = into.with_extension("mount");
    if older.exists() && fs::remove_dir(&older).is_err() {
        detach(&older);
    }
    let mount = mount_point()?;
    if let Err(e) = attach(file, &mount) {
        let _ = fs::remove_dir(&mount);
        return Err(e);
    }
    let copied = (|| -> Result<()> {
        let shown: Vec<PathBuf> = fs::read_dir(&mount)?.flatten().map(|e| e.path()).filter(|p| visible(p)).collect();
        let apps: Vec<PathBuf> = shown.iter().filter(|p| p.extension().map(|x| x == "app").unwrap_or(false)).cloned().collect();
        let wanted = if apps.is_empty() { shown } else { apps };
        if wanted.is_empty() {
            return Err(CoreError::Archive("the disk image holds nothing to install".to_string()));
        }
        for item in wanted {
            let name = item.file_name().map(|n| n.to_os_string()).unwrap_or_default();
            run(Command::new("ditto").arg(&item).arg(into.join(name)), "disk image", "ditto")?;
        }
        Ok(())
    })();
    detach(&mount);
    copied
}

pub fn msi(file: &Path, into: &Path) -> Result<()> {
    let target = absolute(into)?;
    let mut command = Command::new("msiexec");
    command.arg("/a").arg(absolute(file)?).arg("/qn");
    #[cfg(windows)]
    std::os::windows::process::CommandExt::raw_arg(&mut command, format!("TARGETDIR=\"{}\"", target.display()));
    #[cfg(not(windows))]
    command.arg(format!("TARGETDIR={}", target.display()));
    run(&mut command, "msi package", "msiexec")
}

pub fn nsis(file: &Path, into: &Path) -> Result<()> {
    let target = absolute(into)?;
    let mut command = Command::new(absolute(file)?);
    command.args(["/S", "/NS"]);
    #[cfg(windows)]
    std::os::windows::process::CommandExt::raw_arg(&mut command, format!("/D={}", target.display()));
    #[cfg(not(windows))]
    command.arg(format!("/D={}", target.display()));
    run(&mut command, "installer", "the installer itself")
}
