use std::ffi::OsStr;
use std::path::Path;
use std::process::Command;

pub const SANDBOX_MARK: &str = "/.flatpak-info";

pub fn sandboxed() -> bool {
    cfg!(target_os = "linux") && Path::new(SANDBOX_MARK).is_file()
}

pub fn command(program: impl AsRef<OsStr>) -> Command {
    command_in(program, None, &[])
}

pub fn command_in(program: impl AsRef<OsStr>, dir: Option<&Path>, env: &[(&str, &str)]) -> Command {
    if sandboxed() {
        let mut outer = Command::new("flatpak-spawn");
        outer.arg("--host");
        if let Some(dir) = dir {
            outer.arg(format!("--directory={}", dir.display()));
        }
        for (name, value) in env {
            outer.arg(format!("--env={name}={value}"));
        }
        outer.arg(program);
        return outer;
    }
    let mut inner = Command::new(program);
    if let Some(dir) = dir {
        inner.current_dir(dir);
    }
    for (name, value) in env {
        inner.env(name, value);
    }
    inner
}
