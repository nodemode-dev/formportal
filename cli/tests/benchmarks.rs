use std::process::Command;

use serde_json::Value;

fn run(tag: &str, args: &[&str]) -> (bool, Value, String) {
    let root = std::env::temp_dir().join(format!("formportal-cli-test-{}-benchmarks-{tag}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_formportal-cli"))
        .arg("benchmarks")
        .args(args)
        .env("FORMPORTAL_ROOT", &root)
        .env("FORMPORTAL_SITE", "http://127.0.0.1:9")
        .env_remove("FORMPORTAL_POLICY")
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(&root);
    (out.status.success(), serde_json::from_slice(&out.stdout).unwrap_or(Value::Null), String::from_utf8_lossy(&out.stderr).to_string())
}

#[test]
fn the_site_is_asked_only_with_ask_site() {
    assert_eq!(run("quiet", &[]).1["state"], "kept");
    assert_eq!(run("asks", &["--ask-site"]).1["state"], "unreachable");
    assert_eq!(run("view", &["--view"]).1["state"], "kept");
    assert_eq!(run("again", &["--view", "--again"]).1["state"], "unreachable");
}

#[test]
fn one_app_has_its_rivals_and_all_apps_do_not() {
    let (_, all, _) = run("all", &[]);
    let apps = all["apps"].as_array().unwrap();
    assert!(apps.len() >= 40 && apps.iter().all(|a| a["rivals"].is_null() && a["parity"].is_object()));
    let (_, one, _) = run("one", &["formportal"]);
    assert_eq!(one["apps"][0]["id"], "formai");
    assert!(one["apps"][0]["rivals"].as_array().is_some_and(|r| !r.is_empty()));
    let (good, _, why) = run("none", &["formnothing"]);
    assert!(!good && why.contains("formnothing has no FormBench scores"), "{why}");
}
