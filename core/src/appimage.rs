use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

pub const MOUNT_WAIT: Duration = Duration::from_secs(15);
const KEEPER: &str = r#""$1" --appimage-mount & held=$!
exec >/dev/null
read -r dir
read -r end
while [ -n "$dir" ] && ls -l /proc/[0-9]*/exe 2>/dev/null | grep -qF -- "-> $dir/"; do sleep 2; done
kill "$held" 2>/dev/null
wait "$held" 2>/dev/null"#;

pub struct Mount {
    pub folder: PathBuf,
    keeper: Child,
    line: Option<ChildStdin>,
}

pub fn is_one(path: &Path) -> bool {
    path.extension().is_some_and(|x| x.eq_ignore_ascii_case("appimage"))
}

impl Mount {
    pub fn open(image: &Path) -> Option<Mount> {
        if !cfg!(target_os = "linux") {
            return None;
        }
        let mut command = Command::new("sh");
        crate::launch::outside(&mut command);
        command.args(["-c", KEEPER, "formportal-appimage"]).arg(image).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            command.process_group(0);
        }
        let mut keeper = command.spawn().ok()?;
        let line = keeper.stdin.take();
        let out = keeper.stdout.take()?;
        let (send, first) = mpsc::channel();
        std::thread::spawn(move || {
            let mut text = String::new();
            let read = BufReader::new(out).read_line(&mut text).is_ok_and(|n| n > 0);
            let _ = send.send(read.then_some(text));
        });
        let folder = first.recv_timeout(MOUNT_WAIT).ok().flatten().map(|text| PathBuf::from(text.trim())).filter(|dir| dir.is_absolute() && dir.is_dir());
        let mut mount = Mount { folder: folder.clone().unwrap_or_default(), keeper, line };
        let folder = folder?;
        let told = mount.line.as_mut().is_some_and(|line| writeln!(line, "{}", folder.display()).and_then(|()| line.flush()).is_ok());
        told.then_some(mount)
    }
}

impl Drop for Mount {
    fn drop(&mut self) {
        drop(self.line.take());
        for _ in 0..20 {
            if !matches!(self.keeper.try_wait(), Ok(None)) {
                return;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}
