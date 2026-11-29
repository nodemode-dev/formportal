mod support;

use ed25519_dalek::SigningKey;
use formportal_core::{Catalog, Channel, Portal};
use support::*;

const WEB_ENV: &str = "FORMPORTAL_GITHUB_WEB";
const RAW_ENV: &str = "FORMPORTAL_GITHUB_RAW";
const RELEASES_ENV: &str = "FORMPORTAL_RELEASES";
const APP_FILE: &str = "FormDemo-1.1.0-macos-arm64.zip";

fn catalogue(publisher_keys: &[String]) -> Vec<u8> {
    let keys = serde_json::to_string(publisher_keys).unwrap();
    let artifact = format!(r#"{{"platform":"macos","arch":"arm64","kind":"zip","file":"FormDemo-1.0.0-macos-arm64.zip","url":"https://example.invalid/FormDemo-1.0.0-macos-arm64.zip","bytes":3,"sha256":"{}","minimum_os":"13"}}"#, "a".repeat(64));
    let product = format!(
        r#"{{"id":"formdemo","name":"FormDemo","kind":"app","summary":"A test app.","identifier":"studio.formai.demo","repository":"https://github.com/test/formdemo","licence":"Apache-2.0","state":"live","publisher_keys":{keys},"channels":{{"stable":{{"version":"1.0.0","published":"2026-11-01T00:00:00Z","notes":"https://github.com/test/formdemo/releases/tag/v1.0.0","artifacts":[{artifact}]}}}}}}"#
    );
    format!(r#"{{"format":"formai-catalog","format_version":1,"generated":"2026-11-01T00:00:00Z","origin":"https://github.com/test/catalogue","products":[{product}]}}"#).into_bytes()
}

struct Setup {
    server: Server,
    catalogue_key: SigningKey,
    url: String,
    sums: Vec<u8>,
}

fn setup(publisher_keys: &[String], catalogue_signed: bool) -> Setup {
    let catalogue_key = signing_key(41);
    std::env::set_var(KEY_ENV, public_key(&catalogue_key));
    std::env::remove_var(POLICY_ENV);
    std::env::remove_var(RELEASES_ENV);
    let server = Server::start();
    std::env::set_var(WEB_ENV, &server.base);
    std::env::set_var(RAW_ENV, &server.base);
    server.put("/test/catalogue/main/yanked.json", r#"{"yanked":[]}"#);
    let body = catalogue(publisher_keys);
    let url = server.put("/apps.json", body.clone());
    if catalogue_signed {
        server.put("/apps.json.sig", sign(&catalogue_key, &body));
    }
    let manifest = br#"{"format":"form-app","format_version":2,"repository":"test/formdemo","version":"1.1.0"}"#.to_vec();
    let app = b"app".to_vec();
    let sums = format!("{}  form-app.json\n{}  {APP_FILE}\n", sha256(&manifest), sha256(&app)).into_bytes();
    server.put("/test/formdemo/releases/latest/download/form-app.json", manifest);
    server.put("/test/formdemo/releases/download/v1.1.0/SHA256SUMS.txt", sums.clone());
    server.put(&format!("/test/formdemo/releases/download/v1.1.0/{APP_FILE}"), app);
    Setup { server, catalogue_key, url, sums }
}

fn sign_sums(setup: &Setup, key: &SigningKey) {
    setup.server.put("/test/formdemo/releases/download/v1.1.0/SHA256SUMS.txt.sig", sign(key, &setup.sums));
}

fn stable(catalog: &Catalog) -> String {
    catalog.product("formdemo").unwrap().channels.get(&Channel::Stable).unwrap().version.clone()
}

fn clear_env() {
    for name in [KEY_ENV, WEB_ENV, RAW_ENV] {
        std::env::remove_var(name);
    }
}

#[test]
fn a_github_release_with_only_its_own_checksums_is_held_back_with_the_reason() {
    let _env = env_lock();
    let setup = setup(&[], true);
    let root = Scratch::new("release-unsigned");
    let portal = Portal::new(root.path());
    let catalog = portal.catalog(&setup.url, false).unwrap();
    assert_eq!(stable(&catalog), "1.0.0");
    let held = catalog.product("formdemo").unwrap().held_back.clone().expect("the newer release is named with its reason");
    assert_eq!((held.version.as_str(), held.signature.as_str()), ("1.1.0", "missing"));
    assert!(held.why.contains("SHA256SUMS.txt"), "{}", held.why);
    assert!(setup.server.hits_of("/test/formdemo/releases/download/v1.1.0/SHA256SUMS.txt.sig") > 0);
    let kept = portal.catalog_kept(&setup.url, false).unwrap();
    assert_eq!(stable(&kept), "1.0.0");
    assert_eq!(kept.product("formdemo").unwrap().held_back.as_ref().map(|h| h.version.as_str()), Some("1.1.0"));
    clear_env();
}

#[test]
fn a_github_release_signed_with_the_catalogue_key_is_offered() {
    let _env = env_lock();
    let setup = setup(&[], true);
    sign_sums(&setup, &setup.catalogue_key);
    let root = Scratch::new("release-catalogue-key");
    let portal = Portal::new(root.path());
    let catalog = portal.catalog(&setup.url, false).unwrap();
    assert_eq!(stable(&catalog), "1.1.0");
    assert!(catalog.product("formdemo").unwrap().held_back.is_none());
    assert_eq!(stable(&portal.catalog_kept(&setup.url, false).unwrap()), "1.1.0");
    clear_env();
}

#[test]
fn a_signature_by_a_key_nobody_lists_is_held_back() {
    let _env = env_lock();
    let setup = setup(&[], true);
    sign_sums(&setup, &signing_key(42));
    let root = Scratch::new("release-stranger");
    let catalog = Portal::new(root.path()).catalog(&setup.url, false).unwrap();
    assert_eq!(stable(&catalog), "1.0.0");
    assert_eq!(catalog.product("formdemo").unwrap().held_back.as_ref().map(|h| h.signature.as_str()), Some("untrusted"));
    clear_env();
}

#[test]
fn a_publisher_key_counts_only_when_a_signed_catalogue_lists_it() {
    let _env = env_lock();
    let publisher = signing_key(43);
    let listed = [public_key(&publisher)];
    let setup = setup(&listed, true);
    sign_sums(&setup, &publisher);
    let root = Scratch::new("release-publisher");
    assert_eq!(stable(&Portal::new(root.path()).catalog(&setup.url, false).unwrap()), "1.1.0");
    drop(setup);

    let setup = self::setup(&listed, false);
    sign_sums(&setup, &publisher);
    let unsigned = Scratch::new("release-publisher-unsigned");
    let catalog = Portal::new(unsigned.path()).catalog(&setup.url, true).unwrap();
    assert_eq!(stable(&catalog), "1.0.0", "an unsigned catalogue cannot vouch for a publisher key");
    assert_eq!(catalog.product("formdemo").unwrap().held_back.as_ref().map(|h| h.signature.as_str()), Some("untrusted"));
    clear_env();
}

#[test]
fn a_kept_github_release_without_a_signature_is_not_applied() {
    let _env = env_lock();
    let setup = setup(&[], true);
    let root = Scratch::new("release-kept");
    let dir = root.path().join("catalog");
    std::fs::create_dir_all(&dir).unwrap();
    let body = catalogue(&[]);
    std::fs::write(dir.join("apps.json"), &body).unwrap();
    std::fs::write(dir.join("apps.json.sig"), sign(&setup.catalogue_key, &body)).unwrap();
    let file_url = format!("{}/test/formdemo/releases/download/v1.1.0/{APP_FILE}", setup.server.base);
    let kept = serde_json::json!({
        "format": "formportal-releases",
        "repos": { "test/formdemo": {
            "checked": 0,
            "tag": "v1.1.0",
            "names": ["formdemo"],
            "release": {
                "version": "1.1.0", "published": "", "notes": "", "origin": "github",
                "artifacts": [{ "platform": "macos", "arch": "arm64", "kind": "zip", "file": APP_FILE, "url": file_url, "bytes": 3, "sha256": sha256(b"app"), "minimum_os": "" }]
            }
        } },
        "yanks_checked": 1,
        "yanks": []
    });
    std::fs::write(dir.join("releases.json"), serde_json::to_vec(&kept).unwrap()).unwrap();
    let catalog = Portal::new(root.path()).catalog_kept(&setup.url, false).unwrap();
    assert_eq!(stable(&catalog), "1.0.0");
    clear_env();
}

#[test]
fn a_catalogue_cannot_name_a_held_back_release_itself() {
    let text = String::from_utf8(catalogue(&[])).unwrap().replace(r#""publisher_keys":[]"#, r#""held_back":{"version":"9.9.9","signature":"missing","why":"x"}"#);
    let catalog = Catalog::from_json(&text).unwrap();
    assert!(catalog.product("formdemo").unwrap().held_back.is_none());
}

#[test]
fn a_listed_publisher_key_of_small_order_does_not_vouch_for_a_release() {
    use base64::Engine;
    let _env = env_lock();
    let mut point = [0u8; 32];
    point[0] = 1;
    let listed = [base64::engine::general_purpose::STANDARD.encode(point)];
    let setup = setup(&listed, true);
    let mut signature = [0u8; 64];
    signature[0] = 1;
    setup.server.put("/test/formdemo/releases/download/v1.1.0/SHA256SUMS.txt.sig", base64::engine::general_purpose::STANDARD.encode(signature));
    let root = Scratch::new("release-small-order");
    let catalog = Portal::new(root.path()).catalog(&setup.url, false).unwrap();
    assert_eq!(stable(&catalog), "1.0.0");
    assert_eq!(catalog.product("formdemo").unwrap().held_back.as_ref().map(|h| h.signature.as_str()), Some("untrusted"));
    clear_env();
}
