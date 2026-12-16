use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::agents::{quote, which};
use crate::error::{CoreError, Result};

pub const ASK_LIMIT: Duration = Duration::from_secs(240);
const PROMPT_LIMIT: usize = 4000;
const GUIDE: &str = "You are answering inside FormPortal, the Form family's app portal. Use the formportal tools to answer about the person's Form apps, installs, updates, disk use, fonts, stock, extensions and tutorials. From here you can only read: if the person wants something installed, updated, rolled back or removed, tell them which button in FormPortal does it. Answer in a few plain sentences.";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentCli {
    pub client: String,
    pub label: String,
    pub path: Option<PathBuf>,
    #[serde(default)]
    pub hint: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Server {
    pub command: PathBuf,
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
    pub tools: Vec<String>,
}

pub fn assistant_agents() -> Vec<AgentCli> {
    let os = crate::Platform::current().os;
    AGENTS
        .iter()
        .map(|(client, label, program)| {
            let path = which(program);
            let hint = path.is_none().then(|| crate::programs::install_line(client, os).map(|line| format!("Install it with: {line}"))).flatten();
            AgentCli { client: client.to_string(), label: label.to_string(), path, hint }
        })
        .chain(std::iter::once({
            let path = which("ollama");
            let hint = path.is_none().then(|| crate::programs::install_line("ollama", os).map(|line| format!("Install it with: {line}"))).flatten();
            AgentCli { client: "ollama".to_string(), label: "Ollama".to_string(), path, hint }
        }))
        .collect()
}

pub const AGENTS: &[(&str, &str, &str)] = &[("claude", "Claude Code", "claude"), ("codex", "Codex", "codex"), ("opencode", "OpenCode", "opencode"), ("grok", "Grok Build", "grok"), ("cursor", "Cursor", "cursor-agent"), ("antigravity", "Antigravity", "agy")];
pub const NONE_FOUND: &str = "FormPortal did not find Claude Code, Codex, OpenCode, Grok Build, Cursor's agent or Antigravity on this computer. It looked on your PATH, in the PATH your shell reports and in the usual install folders.";

fn server_entry(server: &Server) -> serde_json::Value {
    serde_json::json!({ "mcpServers": { "formportal": {
        "command": server.command.to_string_lossy(),
        "args": server.args,
        "env": server.env.iter().map(|(k, v)| (k.clone(), serde_json::Value::String(v.clone()))).collect::<serde_json::Map<String, serde_json::Value>>(),
    } } })
}

fn private(path: &Path, text: &str) -> Result<()> {
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(fs::Permissions::from_mode(0o600))?;
    }
    std::io::Write::write_all(&mut file, text.as_bytes())?;
    Ok(())
}

fn grok_plan(prompt: &str, server: &Server, workdir: &Path) -> Result<Plan> {
    private(&workdir.join(".mcp.json"), &entry_text(server)?)?;
    let question = workdir.join("grok-question.txt");
    private(&question, &format!("{GUIDE}\n\n{prompt}"))?;
    let mut args: Vec<String> = ["--no-auto-update", "--trust", "--output-format", "plain", "--permission-mode", "dontAsk", "--prompt-file"].map(String::from).to_vec();
    args.push(question.to_string_lossy().into_owned());
    for tool in &server.tools {
        args.push("--allow".to_string());
        args.push(format!("MCPTool(formportal__{tool})"));
    }
    Ok(Plan { args, stdin: None, otherwise: None })
}

pub struct Plan {
    pub args: Vec<String>,
    pub stdin: Option<String>,
    pub otherwise: Option<(Vec<String>, String)>,
}

fn entry_text(server: &Server) -> Result<String> {
    serde_json::to_string_pretty(&server_entry(server)).map_err(|e| CoreError::State(e.to_string()))
}

fn antigravity_plan(prompt: &str, server: &Server, workdir: &Path) -> Result<Plan> {
    fs::create_dir_all(workdir.join(".agents"))?;
    private(&workdir.join(".agents").join("mcp_config.json"), &entry_text(server)?)?;
    let question = format!("{GUIDE}\n\n{prompt}");
    let rest = vec!["--output-format".to_string(), "text".to_string()];
    let args = ["-p".to_string(), question.clone()].into_iter().chain(rest.iter().cloned()).collect();
    let quiet = std::iter::once("-p".to_string()).chain(rest).collect();
    Ok(Plan { args, stdin: None, otherwise: Some((quiet, question)) })
}

fn opencode_plan(prompt: &str, server: &Server, workdir: &Path) -> Result<Plan> {
    let mut command = vec![server.command.to_string_lossy().into_owned()];
    command.extend(server.args.iter().cloned());
    let environment: serde_json::Map<String, serde_json::Value> = server.env.iter().map(|(k, v)| (k.clone(), serde_json::Value::String(v.clone()))).collect();
    let config = serde_json::json!({
        "$schema": "https://opencode.ai/config.json",
        "mcp": { "formportal": { "type": "local", "command": command, "enabled": true, "environment": environment } },
        "permission": { "edit": "deny", "bash": "deny", "webfetch": "deny" },
        "tools": { "write": false, "edit": false, "bash": false, "webfetch": false, "patch": false }
    });
    private(&workdir.join("opencode.json"), &serde_json::to_string_pretty(&config).map_err(|e| CoreError::State(e.to_string()))?)?;
    Ok(Plan { args: vec!["run".to_string(), format!("{GUIDE}\n\n{prompt}")], stdin: None, otherwise: None })
}

fn cursor_plan(prompt: &str, server: &Server, workdir: &Path) -> Result<Plan> {
    fs::create_dir_all(workdir.join(".cursor"))?;
    private(&workdir.join(".cursor").join("mcp.json"), &entry_text(server)?)?;
    let question = format!("{GUIDE}\n\n{prompt}");
    let quiet: Vec<String> = ["-p", "--output-format", "text", "--approve-mcps"].map(String::from).to_vec();
    let args = quiet.iter().cloned().chain(std::iter::once(question.clone())).collect();
    Ok(Plan { args, stdin: None, otherwise: Some((quiet, question)) })
}

fn claude_plan(prompt: &str, server: &Server, workdir: &Path) -> Result<Plan> {
    let config = workdir.join("claude-mcp.json");
    private(&config, &entry_text(server)?)?;
    let guide = workdir.join("guide.txt");
    private(&guide, GUIDE)?;
    let mut args: Vec<String> = vec!["-p".to_string(), "--mcp-config".to_string(), config.to_string_lossy().into_owned(), "--strict-mcp-config".to_string(), "--append-system-prompt-file".to_string(), guide.to_string_lossy().into_owned(), "--output-format".to_string(), "text".to_string(), "--allowedTools".to_string()];
    args.extend(server.tools.iter().map(|t| format!("mcp__formportal__{t}")));
    Ok(Plan { args, stdin: Some(prompt.to_string()), otherwise: None })
}

fn toml_word(text: &str) -> String {
    if text.contains(['\'', '\n', '\r']) {
        quote(text)
    } else {
        format!("'{text}'")
    }
}

fn codex_plan(prompt: &str, server: &Server) -> Plan {
    let mut args = vec!["exec".to_string(), "--sandbox".to_string(), "read-only".to_string(), "--skip-git-repo-check".to_string()];
    args.push("-c".to_string());
    args.push(format!("mcp_servers.formportal.command={}", toml_word(&server.command.to_string_lossy())));
    args.push("-c".to_string());
    args.push(format!("mcp_servers.formportal.args=[{}]", server.args.iter().map(|a| toml_word(a)).collect::<Vec<_>>().join(",")));
    if !server.env.is_empty() {
        args.push("-c".to_string());
        args.push(format!("mcp_servers.formportal.env={{{}}}", server.env.iter().map(|(k, v)| format!("{k}={}", toml_word(v))).collect::<Vec<_>>().join(",")));
    }
    args.push("-".to_string());
    Plan { args, stdin: Some(format!("{GUIDE}\n\n{prompt}")), otherwise: None }
}

pub fn plan_words(exe: &Path, plan: Plan, windows: bool) -> std::result::Result<(Vec<String>, Option<String>), String> {
    match crate::programs::start_words(exe, &plan.args, windows) {
        Ok(words) => Ok((words, plan.stdin)),
        Err(refused) => match plan.otherwise {
            Some((args, stdin)) => crate::programs::start_words(exe, &args, windows).map(|words| (words, Some(stdin))).map_err(|_| refused),
            None => Err(refused),
        },
    }
}

pub fn ask_agent(client: &str, prompt: &str, server: &Server, workdir: &Path) -> Result<String> {
    let prompt = prompt.trim();
    if prompt.is_empty() {
        return Err(CoreError::Invalid("there is no question to ask".to_string()));
    }
    if prompt.len() > PROMPT_LIMIT {
        return Err(CoreError::Invalid(format!("the question is longer than {PROMPT_LIMIT} characters")));
    }
    if client == "ollama" {
        return Err(CoreError::Invalid("Ollama answers through FormPortal's assistant: turn it on in Preferences, Keys, Language model, with Ollama as the provider".to_string()));
    }
    let agent = assistant_agents().into_iter().find(|a| a.client == client).ok_or_else(|| CoreError::Invalid(format!("{client} is not an agent FormPortal can ask")))?;
    let exe = agent.path.ok_or_else(|| CoreError::Invalid(format!("FormPortal did not find {} on this computer: it looked on your PATH, in the PATH your shell reports and in the usual install folders", agent.label)))?;
    fs::create_dir_all(workdir)?;
    let plan = match client {
        "claude" => claude_plan(prompt, server, workdir)?,
        "codex" => codex_plan(prompt, server),
        "antigravity" => antigravity_plan(prompt, server, workdir)?,
        "grok" => grok_plan(prompt, server, workdir)?,
        "opencode" => opencode_plan(prompt, server, workdir)?,
        _ => cursor_plan(prompt, server, workdir)?,
    };
    let asked = ask_with(&agent.label, &exe, plan, workdir);
    let _ = fs::remove_file(workdir.join("grok-question.txt"));
    let _ = fs::remove_file(workdir.join("opencode.json"));
    let text = asked?;
    if (client == "antigravity" || client == "grok") && text.trim().is_empty() {
        return Err(CoreError::Invalid(format!("{} finished without writing an answer to its output; FormPortal has nothing to show", agent.label)));
    }
    Ok(text.trim().to_string())
}

fn ask_with(label: &str, exe: &Path, plan: Plan, workdir: &Path) -> Result<String> {
    let (words, stdin) = plan_words(exe, plan, cfg!(windows)).map_err(|refused| CoreError::Invalid(format!("{label} at {} was not started: {refused}", exe.display())))?;
    let mut child = crate::programs::command(Path::new(&words[0]))
        .args(&words[1..])
        .current_dir(workdir)
        .stdin(if stdin.is_some() { Stdio::piped() } else { Stdio::null() })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| CoreError::Invalid(format!("{label} at {} could not be started: {e}", exe.display())))?;
    if let (Some(text), Some(mut pipe)) = (stdin, child.stdin.take()) {
        std::thread::spawn(move || {
            let _ = std::io::Write::write_all(&mut pipe, text.as_bytes());
        });
    }
    let mut out = child.stdout.take().ok_or_else(|| CoreError::State("no output from the agent".to_string()))?;
    let mut err = child.stderr.take().ok_or_else(|| CoreError::State("no output from the agent".to_string()))?;
    let reader = std::thread::spawn(move || {
        let mut text = String::new();
        let _ = out.read_to_string(&mut text);
        text
    });
    let errs = std::thread::spawn(move || {
        let mut text = String::new();
        let _ = err.read_to_string(&mut text);
        text
    });
    let started = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if started.elapsed() > ASK_LIMIT {
            let _ = child.kill();
            let _ = child.wait();
            return Err(CoreError::Invalid(format!("{label} did not answer within {} seconds; it was stopped", ASK_LIMIT.as_secs())));
        }
        std::thread::sleep(Duration::from_millis(150));
    };
    let text = reader.join().unwrap_or_default();
    let errors = errs.join().unwrap_or_default();
    if !status.success() {
        let why = crate::programs::last_line(&errors).unwrap_or("it stopped without saying why").to_string();
        return Err(CoreError::Invalid(format!("{label} could not answer: {why}")));
    }
    Ok(text)
}
