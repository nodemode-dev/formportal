use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const UNSEALED_BLOCKED: &str = "{\n  \"format\": \"formportal-agent-access\",\n  \"format_version\": 1,\n  \"outside_agents\": \"blocked\"\n}\n";

fn scratch(tag: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("formportal-cli-test-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    root
}

fn cli(root: &Path) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_formportal-cli"));
    cmd.env("FORMPORTAL_ROOT", root).env("HOME", root).env_remove("FORMPORTAL_POLICY").env_remove("FORMPORTAL_SEAL_STAND_IN");
    cmd
}

fn mcp(root: &Path, lines: &[serde_json::Value]) -> Vec<serde_json::Value> {
    let mut child = cli(root).arg("mcp").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    {
        let mut stdin = child.stdin.take().unwrap();
        for line in lines {
            writeln!(stdin, "{line}").unwrap();
        }
    }
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).lines().map(|l| serde_json::from_str(l).unwrap()).collect()
}

fn call(id: u64, name: &str) -> serde_json::Value {
    serde_json::json!({ "jsonrpc": "2.0", "id": id, "method": "tools/call", "params": { "name": name, "arguments": { "product": "formvis" } } })
}

fn refused(out: &Output) -> String {
    assert!(!out.status.success(), "{}", String::from_utf8_lossy(&out.stdout));
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn the_four_changing_tools_are_refused_until_the_window_allows_them() {
    let root = scratch("access-ask");
    let replies = mcp(&root, &[call(1, "install"), call(2, "update"), call(3, "rollback"), call(4, "remove"), call(5, "status")]);
    assert_eq!(replies.len(), 5);
    for (reply, action) in replies.iter().zip(["install", "update", "rollback", "remove"]) {
        let result = &reply["result"];
        assert_eq!(result["isError"], serde_json::json!(true), "{reply}");
        let text = result["content"][0]["text"].as_str().unwrap();
        assert!(text.starts_with(&format!("{action} was refused")), "{text}");
        assert!(text.contains("only its window can answer"), "{text}");
    }
    assert_eq!(replies[4]["result"]["structuredContent"]["outside_agents"]["outside_agents"], serde_json::json!("ask"));
    for args in [&["remove", "formvis"][..], &["install", "formvis"], &["update", "formvis"], &["rollback", "formvis"]] {
        let text = refused(&cli(&root).args(args).output().unwrap());
        assert!(text.contains("only its window can answer"), "{args:?}: {text}");
    }
    assert!(!root.join("agent-access.json").exists(), "the command line wrote a choice");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn the_command_line_never_changes_the_saved_choice() {
    let root = scratch("access-blocked");
    let file = root.join("agent-access.json");
    std::fs::write(&file, UNSEALED_BLOCKED).unwrap();
    let replies = mcp(&root, &[call(1, "install"), call(2, "remove"), call(3, "status")]);
    for reply in &replies[..2] {
        assert_eq!(reply["result"]["isError"], serde_json::json!(true), "{reply}");
    }
    assert_eq!(replies[2]["result"]["structuredContent"]["outside_agents"]["stored"], serde_json::json!("blocked"));
    refused(&cli(&root).args(["remove", "formvis"]).output().unwrap());
    refused(&cli(&root).args(["later", "formvis"]).output().unwrap());
    assert_eq!(std::fs::read_to_string(&file).unwrap(), UNSEALED_BLOCKED);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_package_file_from_the_command_line_follows_the_choice() {
    let root = scratch("ext-path");
    let package = root.join("demo-look-1.0.0.formpkg");
    let ask = refused(&cli(&root).args(["extension-install", "--path"]).arg(&package).output().unwrap());
    assert!(ask.starts_with("extension-install was refused"), "{ask}");
    assert!(ask.contains("only its window can answer"), "{ask}");
    std::fs::write(root.join("agent-access.json"), UNSEALED_BLOCKED).unwrap();
    let blocked = refused(&cli(&root).args(["extension-install", "--path"]).arg(&package).output().unwrap());
    assert!(blocked.contains("outside agents are blocked"), "{blocked}");
    assert!(!root.join("extensions").exists(), "a refused package was placed");
    let _ = std::fs::remove_dir_all(&root);
}

fn call_with(id: u64, name: &str, arguments: serde_json::Value) -> serde_json::Value {
    serde_json::json!({ "jsonrpc": "2.0", "id": id, "method": "tools/call", "params": { "name": name, "arguments": arguments } })
}

#[test]
fn sharing_publishing_and_adding_a_folder_follow_the_choice() {
    let root = scratch("send-ask");
    let folder = root.join("projects");
    std::fs::create_dir_all(&folder).unwrap();
    let file = folder.join("cut.txt");
    let (f, p) = (folder.to_string_lossy().into_owned(), file.to_string_lossy().into_owned());
    let replies = mcp(&root, &[
        call_with(1, "publish", serde_json::json!({ "file": p })),
        call_with(2, "share", serde_json::json!({ "folder": f, "invite": ["someone"] })),
        call_with(3, "folders", serde_json::json!({ "action": "add", "path": f })),
        call_with(4, "folders", serde_json::json!({})),
    ]);
    assert_eq!(replies.len(), 4);
    for (reply, action) in replies.iter().zip(["publish", "share", "folders"]) {
        let text = reply["result"]["content"][0]["text"].as_str().unwrap();
        assert_eq!(reply["result"]["isError"], serde_json::json!(true), "{reply}");
        assert!(text.starts_with(&format!("{action} was refused")), "{text}");
        assert!(text.contains("shares or publishes files or adds a folder"), "{text}");
    }
    assert_eq!(replies[3]["result"]["structuredContent"]["folders"], serde_json::json!([]), "{}", replies[3]);
    for args in [vec!["publish".to_string(), p.clone()], vec!["publish".to_string(), p.clone(), "--unpublish".to_string()], vec!["share".to_string(), f.clone()], vec!["share-send".to_string(), f.clone()], vec!["folder-add".to_string(), f.clone()], vec!["folders".to_string(), "--action".to_string(), "add".to_string(), "--path".to_string(), f.clone()]] {
        let text = refused(&cli(&root).args(&args).output().unwrap());
        assert!(text.contains("only its window can answer"), "{args:?}: {text}");
    }
    std::fs::write(root.join("agent-access.json"), UNSEALED_BLOCKED).unwrap();
    let blocked = refused(&cli(&root).args(["folder-add"]).arg(&folder).output().unwrap());
    assert!(blocked.contains("outside agents are blocked from sharing or publishing files and adding folders"), "{blocked}");
    assert!(!root.join("files.json").exists() || !std::fs::read_to_string(root.join("files.json")).unwrap().contains("projects"), "a refused folder was added");
    let _ = std::fs::remove_dir_all(&root);
}

#[cfg(feature = "seal-stand-in")]
static STAND_IN: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[cfg(feature = "seal-stand-in")]
#[test]
fn an_allowed_choice_lets_a_package_file_through() {
    let _turn = STAND_IN.lock().unwrap_or_else(|held| held.into_inner());
    let root = scratch("ext-path-allowed");
    let key = root.join("stand-in.key");
    std::env::set_var("FORMPORTAL_SEAL_STAND_IN", &key);
    formportal_core::access::set(&root, formportal_core::access::Choice::Allowed).unwrap();
    let out = cli(&root).env("FORMPORTAL_SEAL_STAND_IN", &key).args(["extension-install", "--path"]).arg(root.join("missing-1.0.0.formpkg")).output().unwrap();
    let text = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(!out.status.success(), "{text}");
    assert!(!text.contains("was refused"), "{text}");
    let _ = std::fs::remove_dir_all(&root);
}

#[cfg(feature = "seal-stand-in")]
#[test]
fn a_choice_the_window_allowed_lets_the_agent_through() {
    let _turn = STAND_IN.lock().unwrap_or_else(|held| held.into_inner());
    let root = scratch("access-allowed");
    let key = root.join("stand-in.key");
    std::env::set_var("FORMPORTAL_SEAL_STAND_IN", &key);
    let view = formportal_core::access::set(&root, formportal_core::access::Choice::Allowed).unwrap();
    assert_eq!(view.seal, "sealed");
    let saved = std::fs::read_to_string(root.join("agent-access.json")).unwrap();
    let out = cli(&root).env("FORMPORTAL_SEAL_STAND_IN", &key).args(["remove", "formvis"]).output().unwrap();
    let text = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(!text.contains("was refused"), "{text}");
    assert!(text.contains("not installed"), "{text}");
    let blocked = cli(&root).args(["remove", "formvis"]).output().unwrap();
    assert!(String::from_utf8_lossy(&blocked.stderr).contains("only its window can answer"));
    assert_eq!(std::fs::read_to_string(root.join("agent-access.json")).unwrap(), saved);
    let _ = std::fs::remove_dir_all(&root);
}

fn installed_extension(root: &Path) -> PathBuf {
    let dir = root.join("extensions/formvis/demo-look/1.0.0");
    std::fs::create_dir_all(&dir).unwrap();
    let record = serde_json::json!({ "extensions": [{
        "id": "demo-look", "name": "Demo look", "product": "formvis", "kind": "look", "version": "1.0.0", "sha256": "0".repeat(64),
        "source": "catalogue", "signed_by": "demo", "native": false, "permissions": [], "enabled": true, "path": dir
    }] });
    std::fs::write(root.join("extensions/installed.json"), record.to_string()).unwrap();
    dir
}

#[test]
fn extensions_from_the_index_follow_the_choice_like_a_package_file() {
    let root = scratch("ext-index");
    let dir = installed_extension(&root);
    let record = std::fs::read_to_string(root.join("extensions/installed.json")).unwrap();
    let index = root.join("no-index.json").to_string_lossy().into_owned();
    let mcp_calls = [
        call_with(1, "extension_install", serde_json::json!({ "id": "demo-look", "extensions_source": index })),
        call_with(2, "extension_enable", serde_json::json!({ "product": "formvis", "id": "demo-look", "enabled": false })),
        call_with(3, "extension_remove", serde_json::json!({ "product": "formvis", "id": "demo-look" })),
    ];
    let cli_calls: [&[&str]; 3] = [
        &["extension-install", "--id", "demo-look", "--extensions-source", &index],
        &["extension-enable", "--product", "formvis", "--id", "demo-look", "--enabled", "false"],
        &["extension-remove", "--product", "formvis", "--id", "demo-look"],
    ];
    for (choice, wording) in [(None, "asks before an outside agent installs, turns on or off or removes an extension"), (Some(UNSEALED_BLOCKED), "outside agents are blocked from installing, turning on or off and removing extensions")] {
        if let Some(text) = choice {
            std::fs::write(root.join("agent-access.json"), text).unwrap();
        }
        let replies = mcp(&root, &mcp_calls);
        assert_eq!(replies.len(), 3);
        for (reply, action) in replies.iter().zip(["extension_install", "extension_enable", "extension_remove"]) {
            let text = reply["result"]["content"][0]["text"].as_str().unwrap();
            assert_eq!(reply["result"]["isError"], serde_json::json!(true), "{reply}");
            assert!(text.starts_with(&format!("{action} was refused")), "{text}");
            assert!(text.contains(wording), "{text}");
        }
        for args in cli_calls {
            let text = refused(&cli(&root).args(args).output().unwrap());
            assert!(text.starts_with(&format!("{} was refused", args[0])), "{args:?}: {text}");
            assert!(text.contains(wording), "{args:?}: {text}");
        }
        assert!(dir.is_dir(), "a refused remove took the extension away");
        assert_eq!(std::fs::read_to_string(root.join("extensions/installed.json")).unwrap(), record, "a refused change touched the record");
    }
    let _ = std::fs::remove_dir_all(&root);
}

#[cfg(feature = "seal-stand-in")]
#[test]
fn an_allowed_choice_lets_extension_changes_through() {
    let _turn = STAND_IN.lock().unwrap_or_else(|held| held.into_inner());
    let root = scratch("ext-index-allowed");
    let key = root.join("stand-in.key");
    std::env::set_var("FORMPORTAL_SEAL_STAND_IN", &key);
    formportal_core::access::set(&root, formportal_core::access::Choice::Allowed).unwrap();
    installed_extension(&root);
    let out = cli(&root).env("FORMPORTAL_SEAL_STAND_IN", &key).args(["extension-enable", "--product", "formvis", "--id", "demo-look", "--enabled", "false"]).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let record = std::fs::read_to_string(root.join("extensions/installed.json")).unwrap();
    assert!(record.contains("\"enabled\": false"), "{record}");
    let _ = std::fs::remove_dir_all(&root);
}
