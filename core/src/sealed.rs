use std::fs;
use std::path::Path;

use aes_gcm::aead::{Aead, Payload};
use aes_gcm::{Aes256Gcm, KeyInit, Nonce};
use base64::Engine;

pub const MARK: &str = "fps1:";
pub const KEY_FILE: &str = ".store-key";
const ABOUT: &[u8] = b"formportal-secret";
const NONCE: usize = 12;
const KEY: usize = 32;

pub fn is_sealed(text: &str) -> bool {
    text.starts_with(MARK)
}

fn read_key(folder: &Path) -> Option<Vec<u8>> {
    fs::read(folder.join(KEY_FILE)).ok().filter(|k| k.len() == KEY)
}

fn make_key(folder: &Path) -> std::io::Result<Vec<u8>> {
    use std::io::Write;
    let mut key = vec![0u8; KEY];
    getrandom::getrandom(&mut key).map_err(|e| std::io::Error::other(e.to_string()))?;
    fs::create_dir_all(folder)?;
    let mut open = fs::OpenOptions::new();
    open.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        open.mode(0o600);
    }
    match open.open(folder.join(KEY_FILE)) {
        Ok(mut file) => file.write_all(&key).and_then(|()| file.sync_all()).map(|()| key),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => read_key(folder).ok_or(e),
        Err(e) => Err(e),
    }
}

pub fn seal(folder: &Path, value: &str) -> std::io::Result<String> {
    let key = read_key(folder).map_or_else(|| make_key(folder), Ok)?;
    let other = |e: String| std::io::Error::other(e);
    let mut nonce = [0u8; NONCE];
    getrandom::getrandom(&mut nonce).map_err(|e| other(e.to_string()))?;
    let cipher = Aes256Gcm::new_from_slice(&key).map_err(|e| other(e.to_string()))?;
    let body = cipher.encrypt(Nonce::from_slice(&nonce), Payload { msg: value.as_bytes(), aad: ABOUT }).map_err(|e| other(e.to_string()))?;
    Ok(format!("{MARK}{}", base64::engine::general_purpose::STANDARD.encode([nonce.as_slice(), &body].concat())))
}

pub fn open(folder: &Path, text: &str) -> Option<String> {
    let raw = base64::engine::general_purpose::STANDARD.decode(text.strip_prefix(MARK)?).ok().filter(|r| r.len() > NONCE)?;
    let cipher = Aes256Gcm::new_from_slice(&read_key(folder)?).ok()?;
    let plain = cipher.decrypt(Nonce::from_slice(&raw[..NONCE]), Payload { msg: &raw[NONCE..], aad: ABOUT }).ok()?;
    String::from_utf8(plain).ok()
}
