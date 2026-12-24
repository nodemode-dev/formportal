use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::error::{CoreError, Result, Unserved};
use crate::Artifact;

const CHUNK: usize = 64 * 1024;
pub const RETRIES: u32 = 3;
pub const RETRY_PAUSE: std::time::Duration = std::time::Duration::from_secs(3);
const LOOPBACK: [&str; 4] = ["http://127.0.0.1:", "http://127.0.0.1/", "http://localhost:", "http://localhost/"];

pub fn check_url(url: &str) -> Result<()> {
    if url.starts_with("https://") || LOOPBACK.iter().any(|prefix| url.starts_with(prefix)) {
        return Ok(());
    }
    Err(CoreError::Url(url.to_string()))
}

pub fn patiently<T>(again: impl Fn(&CoreError) -> bool, mut work: impl FnMut() -> Result<T>) -> Result<T> {
    for _ in 0..RETRIES {
        match work() {
            Err(e) if again(&e) => std::thread::sleep(RETRY_PAUSE),
            settled => return settled,
        }
    }
    work()
}

fn failed(e: ureq::Error) -> CoreError {
    match &e {
        ureq::Error::Status(code, _) if *code < 500 && !matches!(code, 408 | 425 | 429) => CoreError::Http(e.to_string()),
        _ => CoreError::Unreached(e.to_string()),
    }
}

fn cut_off(e: std::io::Error) -> CoreError {
    CoreError::Unreached(e.to_string())
}

pub fn agent() -> &'static ureq::Agent {
    static AGENT: std::sync::OnceLock<ureq::Agent> = std::sync::OnceLock::new();
    AGENT.get_or_init(|| {
        ureq::AgentBuilder::new()
            .timeout_connect(std::time::Duration::from_secs(4))
            .timeout_read(std::time::Duration::from_secs(10))
            .timeout(std::time::Duration::from_secs(20))
            .max_idle_connections_per_host(8)
            .user_agent("FormPortal")
            .build()
    })
}

pub fn fetch_text(url: &str) -> Result<String> {
    check_url(url)?;
    let response = agent().get(url).call().map_err(failed)?;
    response.into_string().map_err(cut_off)
}

pub fn fetch_bytes(url: &str) -> Result<Vec<u8>> {
    check_url(url)?;
    let response = agent().get(url).call().map_err(failed)?;
    let mut body = Vec::new();
    response.into_reader().take(16 * 1024 * 1024).read_to_end(&mut body).map_err(cut_off)?;
    Ok(body)
}

fn direct() -> &'static ureq::Agent {
    static AGENT: std::sync::OnceLock<ureq::Agent> = std::sync::OnceLock::new();
    AGENT.get_or_init(|| {
        ureq::AgentBuilder::new()
            .timeout_connect(std::time::Duration::from_secs(4))
            .timeout_read(std::time::Duration::from_secs(10))
            .timeout(std::time::Duration::from_secs(20))
            .redirects(0)
            .user_agent("FormPortal")
            .build()
    })
}

pub fn fetch_bytes_mirrored(first: &str, mirror: &str) -> Result<(Vec<u8>, String)> {
    check_url(first)?;
    let response = match direct().get(first).call() {
        Ok(response) => (response, first),
        Err(ureq::Error::Status(500..=599, _)) | Err(ureq::Error::Transport(_)) => {
            check_url(mirror)?;
            (direct().get(mirror).call().map_err(failed)?, mirror)
        }
        Err(e) => return Err(failed(e)),
    };
    if response.0.status() != 200 {
        return Err(CoreError::Http(format!("{} answered {} and redirects are refused", response.1, response.0.status())));
    }
    let mut body = Vec::new();
    response.0.into_reader().take(16 * 1024 * 1024).read_to_end(&mut body).map_err(cut_off)?;
    Ok((body, response.1.to_string()))
}

pub fn sha256_file(path: &Path) -> Result<String> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; CHUNK];
    loop {
        let n = file.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        hasher.update(&buffer[..n]);
    }
    Ok(hasher.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

fn fetcher() -> &'static ureq::Agent {
    static AGENT: std::sync::OnceLock<ureq::Agent> = std::sync::OnceLock::new();
    AGENT.get_or_init(|| {
        ureq::AgentBuilder::new()
            .timeout_connect(std::time::Duration::from_secs(10))
            .timeout_read(std::time::Duration::from_secs(30))
            .redirects(0)
            .build()
    })
}

fn hop(from: &str, location: &str) -> Option<String> {
    if location.contains("://") {
        return Some(location.to_string());
    }
    let path = location.strip_prefix('/')?;
    let start = from.find("://")? + 3;
    let end = from[start..].find('/').map_or(from.len(), |i| start + i);
    Some(format!("{}/{path}", &from[..end]))
}

fn answer(artifact: &Artifact, name: &str, have: u64) -> Result<ureq::Response> {
    let unserved = |why| CoreError::NotServed { file: name.to_string(), answer: why };
    let mut url = artifact.url.clone();
    for _ in 0..6 {
        check_url(&url)?;
        let mut request = fetcher().get(&url);
        if have > 0 {
            request = request.set("Range", &format!("bytes={have}-"));
        }
        let response = match request.call() {
            Ok(response) => response,
            Err(ureq::Error::Status(404 | 410, _)) => return Err(unserved(Unserved::Missing)),
            Err(e) => return Err(failed(e)),
        };
        let status = response.status();
        if (300..400).contains(&status) {
            match response.header("Location").and_then(|location| hop(&url, location)) {
                Some(next) => {
                    url = next;
                    continue;
                }
                None => return Err(unserved(Unserved::Other)),
            }
        }
        if status != 200 && status != 206 {
            return Err(unserved(Unserved::Other));
        }
        let kind = response.header("Content-Type").unwrap_or("").split(';').next().unwrap_or("").trim().to_ascii_lowercase();
        if kind == "text/html" || kind == "application/xhtml+xml" {
            return Err(unserved(Unserved::Page));
        }
        let expected = if status == 206 { artifact.bytes.saturating_sub(have) } else { artifact.bytes };
        let sent = response.header("Content-Length").and_then(|v| v.trim().parse::<u64>().ok());
        if artifact.bytes > 0 && sent.is_some_and(|n| n.abs_diff(expected) > expected / 2) {
            return Err(unserved(Unserved::Other));
        }
        return Ok(response);
    }
    Err(unserved(Unserved::Other))
}

pub fn download(artifact: &Artifact, dir: &Path, progress: &mut dyn FnMut(u64, u64)) -> Result<PathBuf> {
    download_stepped(artifact, dir, progress, &mut |_, _| {})
}

pub fn download_stepped(artifact: &Artifact, dir: &Path, progress: &mut dyn FnMut(u64, u64), step: &mut dyn FnMut(&'static str, String)) -> Result<PathBuf> {
    if crate::store::is_bundled(&artifact.url) {
        step("address", artifact.url.clone());
        let bytes = crate::store::read(&artifact.url).ok_or_else(|| CoreError::Unavailable(format!("{} is not in this build's starter library", artifact.file)))?;
        fs::create_dir_all(dir)?;
        let name = Path::new(&artifact.file).file_name().ok_or_else(|| CoreError::Url(artifact.file.clone()))?.to_string_lossy().to_string();
        let done = dir.join(&name);
        fs::write(&done, &bytes)?;
        step("download", bytes.len().to_string());
        let found = sha256_file(&done)?;
        if found != artifact.sha256 {
            let _ = fs::remove_file(&done);
            return Err(CoreError::Hash { file: name, expected: artifact.sha256.clone(), found });
        }
        step("sha256", found);
        progress(bytes.len() as u64, bytes.len() as u64);
        return Ok(done);
    }
    check_url(&artifact.url)?;
    step("address", artifact.url.clone());
    patiently(CoreError::may_pass, || fetch_checked(artifact, dir, progress, step))
}

fn fetch_checked(artifact: &Artifact, dir: &Path, progress: &mut dyn FnMut(u64, u64), step: &mut dyn FnMut(&'static str, String)) -> Result<PathBuf> {
    fs::create_dir_all(dir)?;
    let name = Path::new(&artifact.file).file_name().ok_or_else(|| CoreError::Url(artifact.file.clone()))?.to_string_lossy().to_string();
    let done = dir.join(&name);
    let part = dir.join(format!("{name}.part"));
    if done.is_file() {
        let kept = sha256_file(&done)?;
        if kept == artifact.sha256 {
            step("download", fs::metadata(&done).map(|m| m.len()).unwrap_or(artifact.bytes).to_string());
            step("sha256", kept);
            progress(artifact.bytes, artifact.bytes);
            return Ok(done);
        }
    }
    let mut have = fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
    if have > artifact.bytes {
        fs::remove_file(&part)?;
        have = 0;
    }
    if artifact.bytes == 0 || have < artifact.bytes {
        let response = answer(artifact, &name, have)?;
        if response.status() != 206 {
            have = 0;
        }
        let mut options = OpenOptions::new();
        options.create(true);
        if have > 0 {
            options.append(true);
        } else {
            options.write(true).truncate(true);
        }
        let mut out = options.open(&part)?;
        let mut reader = response.into_reader();
        let mut buffer = vec![0u8; CHUNK];
        loop {
            let n = match reader.read(&mut buffer) {
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                read => read.map_err(cut_off)?,
            };
            if n == 0 {
                break;
            }
            out.write_all(&buffer[..n])?;
            have += n as u64;
            progress(have, artifact.bytes);
        }
        out.flush()?;
    }
    step("download", fs::metadata(&part).map(|m| m.len()).unwrap_or(have).to_string());
    let found = sha256_file(&part)?;
    if found != artifact.sha256 {
        fs::remove_file(&part)?;
        return Err(CoreError::Hash { file: artifact.file.clone(), expected: artifact.sha256.clone(), found });
    }
    step("sha256", found);
    fs::rename(&part, &done)?;
    Ok(done)
}
