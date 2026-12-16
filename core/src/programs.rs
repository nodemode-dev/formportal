use std::ffi::OsString;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::time::Duration;

use crate::{version_newer, Os, Platform};

pub const SHELL_LIMIT: Duration = Duration::from_secs(3);
pub const NO_SHELL: &str = "FORMPORTAL_NO_SHELL_PATH";
pub const NO_SYSTEM: &str = "FORMPORTAL_NO_SYSTEM_DIRS";
const OPEN: &str = "__FORMPORTAL_PATH_OPEN__";
const CLOSE: &str = "__FORMPORTAL_PATH_CLOSE__";
const SHELLS: &[&str] = &["zsh", "bash", "fish", "ksh", "sh", "dash"];

const HOME_DIRS: &[&str] = &[
    ".local/bin",
    ".claude/local",
    ".grok/bin",
    ".npm-global/bin",
    ".npm-packages/bin",
    ".volta/bin",
    ".asdf/shims",
    ".local/share/mise/shims",
    ".nodenv/shims",
    ".bun/bin",
    ".yarn/bin",
    ".cargo/bin",
    ".nix-profile/bin",
    "bin",
];
const MACOS_HOME_DIRS: &[&str] = &["Library/pnpm", "Library/Application Support/fnm/aliases/default/bin"];
const LINUX_HOME_DIRS: &[&str] = &[".local/share/pnpm", ".local/share/fnm/aliases/default/bin", ".linuxbrew/bin"];
const MACOS_DIRS: &[&str] = &["/opt/homebrew/bin", "/usr/local/bin", "/opt/local/bin"];
const LINUX_DIRS: &[&str] = &["/usr/local/bin", "/home/linuxbrew/.linuxbrew/bin", "/snap/bin"];
const WINDOWS_HOME_DIRS: &[&str] = &[".local\\bin", ".claude\\local", ".grok\\bin", ".bun\\bin", ".volta\\bin", ".cargo\\bin", "scoop\\shims"];
const WINDOWS_VAR_DIRS: &[(&str, &str)] = &[
    ("APPDATA", "npm"),
    ("LOCALAPPDATA", "pnpm"),
    ("LOCALAPPDATA", "Volta\\bin"),
    ("LOCALAPPDATA", "Microsoft\\WinGet\\Links"),
    ("LOCALAPPDATA", "Programs\\grok"),
    ("ProgramFiles", "nodejs"),
    ("NVM_SYMLINK", ""),
];

fn nvm_dirs(home: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(home.join(".nvm").join("versions").join("node")) else { return Vec::new() };
    let mut versions: Vec<String> = entries.flatten().filter_map(|e| e.file_name().to_str().map(str::to_string)).collect();
    versions.sort_by(|a, b| if version_newer(a, b) { std::cmp::Ordering::Less } else if version_newer(b, a) { std::cmp::Ordering::Greater } else { a.cmp(b) });
    versions.into_iter().map(|v| home.join(".nvm").join("versions").join("node").join(v).join("bin")).collect()
}

pub fn known_dirs(os: Os, home: &Path, var: &dyn Fn(&str) -> Option<PathBuf>) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if os == Os::Windows {
        out.extend(WINDOWS_HOME_DIRS.iter().map(|d| home.join(d)));
        for (name, rest) in WINDOWS_VAR_DIRS {
            if let Some(base) = var(name) {
                out.push(if rest.is_empty() { base } else { base.join(rest) });
            }
        }
        return out;
    }
    if let Some(prefix) = var("NPM_CONFIG_PREFIX") {
        out.push(prefix.join("bin"));
    }
    out.extend(HOME_DIRS.iter().map(|d| home.join(d)));
    out.extend(nvm_dirs(home));
    let (own, shared) = if os == Os::Macos { (MACOS_HOME_DIRS, MACOS_DIRS) } else { (LINUX_HOME_DIRS, LINUX_DIRS) };
    out.extend(own.iter().map(|d| home.join(d)));
    out.extend(shared.iter().map(PathBuf::from));
    out
}

const INSTALL_LINES: &[(&str, &str, &str)] = &[
    ("claude", "curl -fsSL https://claude.ai/install.sh | bash", "irm https://claude.ai/install.ps1 | iex"),
    ("codex", "npm install -g @openai/codex", "npm install -g @openai/codex"),
    ("cursor", "curl https://cursor.com/install -fsS | bash", "irm 'https://cursor.com/install?win32=true' | iex"),
    ("antigravity", "curl -fsSL https://antigravity.google/cli/install.sh | bash", "irm https://antigravity.google/cli/install.ps1 | iex"),
    ("grok", "curl -fsSL https://x.ai/cli/install.sh | bash", "irm https://x.ai/cli/install.ps1 | iex"),
    ("opencode", "curl -fsSL https://opencode.ai/install | bash", "npm install -g opencode-ai"),
    ("ollama", "curl -fsSL https://ollama.com/install.sh | sh", "irm https://ollama.com/install.ps1 | iex"),
];

pub fn install_line(client: &str, os: Os) -> Option<&'static str> {
    INSTALL_LINES.iter().find(|(key, _, _)| *key == client).map(|(_, unix, windows)| if os == Os::Windows { *windows } else { *unix })
}

pub fn install_argv(client: &str, os: Os) -> Vec<String> {
    let Some(line) = install_line(client, os) else { return Vec::new() };
    if os == Os::Windows {
        return ["powershell.exe", "-NoLogo", "-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", line].map(String::from).to_vec();
    }
    let fallback = if os == Os::Macos { "/bin/zsh" } else { "/bin/bash" };
    let shell = std::env::var("SHELL").ok().filter(|s| Path::new(s).is_absolute()).unwrap_or_else(|| fallback.to_string());
    vec![shell, "-l".to_string(), "-c".to_string(), line.to_string()]
}

pub fn shell_dirs(shell: &Path, limit: Duration) -> Option<Vec<PathBuf>> {
    let name = shell.file_name()?.to_str()?;
    if !SHELLS.contains(&name) {
        return None;
    }
    let script = format!("printf '%s%s%s' {OPEN} \"$PATH\" {CLOSE}");
    let mut child = crate::launch::outside(Command::new(shell).args(["-l", "-i", "-c", &script]).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null())).spawn().ok()?;
    let mut out = child.stdout.take()?;
    let (send, receive) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut seen = Vec::new();
        let mut chunk = [0u8; 4096];
        loop {
            match out.read(&mut chunk) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    seen.extend_from_slice(&chunk[..n]);
                    if String::from_utf8_lossy(&seen).contains(CLOSE) {
                        break;
                    }
                }
            }
        }
        let _ = send.send(seen);
    });
    let got = receive.recv_timeout(limit);
    let _ = child.kill();
    let _ = child.wait();
    let text = String::from_utf8_lossy(&got.ok()?).to_string();
    let inner = text.split(OPEN).nth(1)?.split(CLOSE).next()?.to_string();
    let dirs: Vec<PathBuf> = std::env::split_paths(&inner).filter(|d| d.is_absolute()).collect();
    (!dirs.is_empty()).then_some(dirs)
}

fn session_shell() -> &'static [PathBuf] {
    static ASKED: OnceLock<Vec<PathBuf>> = OnceLock::new();
    ASKED.get_or_init(|| {
        if cfg!(windows) || std::env::var_os(NO_SHELL).is_some() {
            return Vec::new();
        }
        let fallback = if cfg!(target_os = "macos") { "/bin/zsh" } else { "/bin/bash" };
        let shell = std::env::var_os("SHELL").map(PathBuf::from).filter(|s| s.is_file()).unwrap_or_else(|| PathBuf::from(fallback));
        shell_dirs(&shell, SHELL_LIMIT).unwrap_or_default()
    })
}

pub fn warm() {
    let _ = session_shell();
}

pub fn order(process: Vec<PathBuf>, shell: &[PathBuf], known: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    for dir in process.into_iter().chain(shell.iter().cloned()).chain(known) {
        if !dir.as_os_str().is_empty() && !out.contains(&dir) {
            out.push(dir);
        }
    }
    out
}

fn home() -> PathBuf {
    std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."))
}

pub fn search_dirs() -> Vec<PathBuf> {
    let process = std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect()).unwrap_or_default();
    let known = known_dirs(Platform::current().os, &home(), &|name| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from));
    let known = if std::env::var_os(NO_SYSTEM).is_some() { under(known, &home()) } else { known };
    order(process, session_shell(), known)
}

pub fn under(dirs: Vec<PathBuf>, home: &Path) -> Vec<PathBuf> {
    dirs.into_iter().filter(|dir| dir.starts_with(home)).collect()
}

fn runnable(path: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        path.metadata().map(|m| m.is_file() && m.permissions().mode() & 0o111 != 0).unwrap_or(false)
    }
    #[cfg(not(unix))]
    {
        path.is_file()
    }
}

pub fn find_in(dirs: &[PathBuf], program: &str) -> Option<PathBuf> {
    let names = if cfg!(windows) { vec![format!("{program}.exe"), format!("{program}.cmd")] } else { vec![program.to_string()] };
    dirs.iter().flat_map(|dir| names.iter().map(move |name| dir.join(name))).find(|candidate| runnable(candidate))
}

pub fn find(program: &str) -> Option<PathBuf> {
    find_in(&search_dirs(), program).or_else(|| searched(program))
}

const WINDOWS_SEARCH: &[(&str, &[&str])] = &[("agy", &["antigravity", "agy"])];
const ENV_NOTE: &str = "use -[v]S to pass options";

pub fn find_under(root: &Path, fragments: &[&str], file: &str) -> Option<PathBuf> {
    let named = |dir: &Path| dir.file_name().map(|n| n.to_string_lossy().to_lowercase()).is_some_and(|n| fragments.iter().any(|f| n.contains(f)));
    let folders = |dir: &Path| -> Vec<PathBuf> {
        let mut out: Vec<PathBuf> = std::fs::read_dir(dir).map(|entries| entries.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect()).unwrap_or_default();
        out.sort();
        out
    };
    let mut places = Vec::new();
    for one in folders(root) {
        if named(&one) {
            places.push(one.clone());
        }
        places.extend(folders(&one).into_iter().filter(|two| named(&one) || named(two)));
    }
    places.into_iter().map(|dir| dir.join(file)).find(|candidate| runnable(candidate))
}

fn searched(program: &str) -> Option<PathBuf> {
    if !cfg!(windows) {
        return None;
    }
    let fragments = WINDOWS_SEARCH.iter().find(|(name, _)| *name == program)?.1;
    let root = std::env::var_os("LOCALAPPDATA").filter(|v| !v.is_empty()).map(PathBuf::from).unwrap_or_else(|| home().join("AppData").join("Local"));
    find_under(&root, fragments, &format!("{program}.exe"))
}

pub fn last_line(text: &str) -> Option<&str> {
    text.lines().rev().map(str::trim).find(|line| !line.is_empty() && !line.contains(ENV_NOTE))
}

pub fn child_path(exe: &Path, dirs: &[PathBuf]) -> OsString {
    let mut first: Vec<PathBuf> = Vec::new();
    if let Some(dir) = exe.parent() {
        first.push(dir.to_path_buf());
    }
    if let Some(dir) = exe.canonicalize().ok().and_then(|real| real.parent().map(Path::to_path_buf)) {
        first.push(dir);
    }
    let all = order(first, dirs, Vec::new());
    std::env::join_paths(all.iter().filter(|d| !d.to_string_lossy().contains(if cfg!(windows) { ';' } else { ':' }))).unwrap_or_default()
}

pub fn command(exe: &Path) -> Command {
    let mut command = Command::new(exe);
    crate::launch::outside(&mut command);
    command.env("PATH", child_path(exe, &search_dirs()));
    command
}

pub const REFUSAL: &str = "Windows starts this program through the command interpreter (cmd.exe), which would change or act on the text, so it was not started. Install the program's own .exe (or point your PATH at it) so it starts without the command interpreter";
const SHIM_OWN_VARS: [&str; 4] = ["dp0", "_prog", "pathext", "node_path"];
const DP0: &str = r#""%(?:~dp0|dp0%)\\?([^"%\r\n]+?\.EXT)""#;
const RUNNER: &str = r#"(?:"%_prog%"|(node|bun)(?:\.exe)?|"%(?:~dp0|dp0%)\\?(node|bun)\.exe")"#;

struct ShimWords {
    script: regex::Regex,
    exe: regex::Regex,
    sets: regex::Regex,
    prog: regex::Regex,
    prog_value: regex::Regex,
    stream: regex::Regex,
}

fn shim_words() -> &'static ShimWords {
    static WORDS: OnceLock<ShimWords> = OnceLock::new();
    WORDS.get_or_init(|| {
        let line = |middle: String| regex::Regex::new(&format!(r"(?im)(?:^|&)[ \t]*@?{middle}[ \t]+%\*[ \t\r]*$")).expect("shim pattern");
        ShimWords {
            script: line(format!(r"{RUNNER}[ \t]+{}", DP0.replace("EXT", "(?:js|cjs|mjs)"))),
            exe: line(DP0.replace("EXT", "exe")),
            sets: regex::Regex::new(r#"(?i)\bset[ \t]+"?([A-Za-z_]\w*)="#).expect("set pattern"),
            prog: regex::Regex::new(r#"(?i)\bset[ \t]+"?_prog=([^"\r\n]*)"#).expect("prog pattern"),
            prog_value: regex::Regex::new(r"(?i)^(?:%(?:~dp0|dp0%)\\?)?(node|bun)(?:\.exe)?$").expect("runner pattern"),
            stream: regex::Regex::new(r"(?i)(?:::\$data)?[ .]*$").expect("stream pattern"),
        }
    })
}

pub fn plain_name(path: &Path) -> String {
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    shim_words().stream.replace(&name, "").to_lowercase()
}

pub fn batch_file(path: &Path) -> bool {
    let name = plain_name(path);
    name.ends_with(".cmd") || name.ends_with(".bat")
}

fn beside(folder: &Path, rel: &str) -> PathBuf {
    rel.replace('\\', "/").split('/').filter(|part| !part.is_empty()).fold(folder.to_path_buf(), |path, part| path.join(part))
}

pub fn shim_target(shim: &Path) -> Option<Vec<PathBuf>> {
    let words = shim_words();
    let folder = shim.parent()?;
    let bytes = std::fs::read(shim).ok()?;
    let text = String::from_utf8_lossy(&bytes[..bytes.len().min(65536)]).into_owned();
    if words.sets.captures_iter(&text).any(|c| !SHIM_OWN_VARS.contains(&c[1].to_lowercase().as_str())) {
        return None;
    }
    let lines: Vec<regex::Captures> = words.script.captures_iter(&text).collect();
    let scripts: Vec<PathBuf> = lines.iter().map(|c| beside(folder, &c[3])).collect();
    let exes: Vec<PathBuf> = words.exe.captures_iter(&text).map(|c| beside(folder, &c[1])).collect();
    let one = |list: &[PathBuf]| list.iter().all(|p| *p == list[0]);
    if !scripts.is_empty() && exes.is_empty() && one(&scripts) && scripts[0].is_file() {
        let named: Vec<String> = lines.iter().map(|c| c.get(1).or_else(|| c.get(2)).map(|m| m.as_str().to_lowercase()).unwrap_or_default()).collect();
        let mut stems: Vec<String> = named.iter().filter(|n| !n.is_empty()).cloned().collect();
        if named.iter().any(String::is_empty) {
            for value in words.prog.captures_iter(&text) {
                stems.push(words.prog_value.captures(value[1].trim())?[1].to_lowercase());
            }
        }
        stems.sort();
        stems.dedup();
        let [runner] = stems.as_slice() else { return None };
        let near = folder.join(format!("{runner}.exe"));
        let found = if near.is_file() { Some(near) } else { find_in(&search_dirs(), runner) };
        return found.map(|exe| vec![exe, scripts[0].clone()]);
    }
    if !exes.is_empty() && scripts.is_empty() && one(&exes) && !["node.exe", "bun.exe"].contains(&plain_name(&exes[0]).as_str()) && exes[0].is_file() {
        return Some(vec![exes[0].clone()]);
    }
    None
}

fn needs_quotes(word: &str) -> bool {
    word.contains([' ', '\t'])
}

pub fn cmd_safe(words: &[String]) -> std::result::Result<(), String> {
    for (index, word) in words.iter().enumerate() {
        if word.chars().any(|c| "&|<>^()!%\"".contains(c) || c.is_control()) {
            let what = if index == 0 { "The path of this program" } else { "A word for this program" };
            return Err(format!("{what} has one of & | < > ^ ( ) ! % \" or a control character. {REFUSAL}"));
        }
    }
    let (first, rest) = words.split_first().ok_or("there is no program to start")?;
    if needs_quotes(first) && (first.contains('@') || rest.iter().any(|w| w.is_empty() || needs_quotes(w))) {
        return Err(format!("The path of this program has a space, and the command interpreter would drop its quotes when an @ is in it or another word has a space or is empty. {REFUSAL}"));
    }
    Ok(())
}

#[cfg(windows)]
pub fn short_name(path: &str) -> String {
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    #[link(name = "kernel32")]
    extern "system" {
        fn GetShortPathNameW(long: *const u16, short: *mut u16, size: u32) -> u32;
    }
    if !Path::new(path).exists() {
        return path.to_string();
    }
    let wide: Vec<u16> = std::ffi::OsStr::new(path).encode_wide().chain(Some(0)).collect();
    let size = unsafe { GetShortPathNameW(wide.as_ptr(), std::ptr::null_mut(), 0) };
    if size == 0 {
        return path.to_string();
    }
    let mut buffer = vec![0u16; size as usize];
    let written = unsafe { GetShortPathNameW(wide.as_ptr(), buffer.as_mut_ptr(), size) } as usize;
    if written == 0 || written >= buffer.len() {
        return path.to_string();
    }
    let short = OsString::from_wide(&buffer[..written]).to_string_lossy().into_owned();
    if short.is_empty() || needs_quotes(&short) {
        path.to_string()
    } else {
        short
    }
}

#[cfg(not(windows))]
pub fn short_name(path: &str) -> String {
    path.to_string()
}

pub fn start_words(exe: &Path, args: &[String], windows: bool) -> std::result::Result<Vec<String>, String> {
    let words: Vec<String> = std::iter::once(exe.to_string_lossy().into_owned()).chain(args.iter().cloned()).collect();
    if !windows || !batch_file(exe) {
        return Ok(words);
    }
    if let Some(direct) = shim_target(exe).filter(|d| !batch_file(&d[0])) {
        return Ok(direct.iter().map(|p| p.to_string_lossy().into_owned()).chain(args.iter().cloned()).collect());
    }
    if let Err(refused) = cmd_safe(&words) {
        let shorter: Vec<String> = words.iter().map(|w| if needs_quotes(w) { short_name(w) } else { w.clone() }).collect();
        if shorter == words {
            return Err(refused);
        }
        cmd_safe(&shorter)?;
        return Ok(shorter);
    }
    Ok(words)
}

pub fn start(exe: &Path, args: &[String]) -> std::result::Result<Command, String> {
    let words = start_words(exe, args, cfg!(windows))?;
    let mut started = command(Path::new(&words[0]));
    started.args(&words[1..]);
    Ok(started)
}
