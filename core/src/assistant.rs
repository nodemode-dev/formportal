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
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Server {
    pub command: PathBuf,
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
    pub tools: Vec<String>,
}

pub fn assistant_agents() -> Vec<AgentCli> {
    AGENTS.iter().map(|(client, label, program)| AgentCli { client: client.to_string(), label: label.to_string(), path: which(program) }).collect()
}

pub const AGENTS: &[(&str, &str, &str)] = &[("claude", "Claude Code", "claude"), ("codex", "Codex", "codex"), ("cursor", "Cursor", "cursor-agent"), ("antigravity", "Antigravity", "agy"), ("grok", "Grok", "grok")];
pub const NONE_FOUND: &str = "FormPortal did not find Claude Code, Codex, Cursor's agent, Antigravity or Grok on this computer. It looked on your PATH, in the PATH your shell reports and in the usual install folders.";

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

fn grok_args(prompt: &str, server: &Server, workdir: &Path) -> Result<Vec<String>> {
    private(&workdir.join(".mcp.json"), &serde_json::to_string_pretty(&server_entry(server)).map_err(|e| CoreError::State(e.to_string()))?)?;
    let question = workdir.join("grok-question.txt");
    private(&question, &format!("{GUIDE}\n\n{prompt}"))?;
    let mut args: Vec<String> = ["--no-auto-update", "--trust", "--output-format", "plain", "--permission-mode", "dontAsk", "--prompt-file"].map(String::from).to_vec();
    args.push(question.to_string_lossy().into_owned());
    for tool in &server.tools {
        args.push("--allow".to_string());
        args.push(format!("MCPTool(formportal__{tool})"));
    }
    Ok(args)
}

fn antigravity_args(prompt: &str, server: &Server, workdir: &Path) -> Result<Vec<String>> {
    let entry = serde_json::json!({ "mcpServers": { "formportal": {
        "command": server.command.to_string_lossy(),
        "args": server.args,
        "env": server.env.iter().map(|(k, v)| (k.clone(), serde_json::Value::String(v.clone()))).collect::<serde_json::Map<String, serde_json::Value>>(),
    } } });
    fs::create_dir_all(workdir.join(".agents"))?;
    fs::write(workdir.join(".agents").join("mcp_config.json"), serde_json::to_string_pretty(&entry).map_err(|e| CoreError::State(e.to_string()))?)?;
    Ok(vec!["-p".to_string(), format!("{GUIDE}\n\n{prompt}"), "--output-format".to_string(), "text".to_string()])
}

fn cursor_args(prompt: &str, server: &Server, workdir: &Path) -> Result<Vec<String>> {
    let entry = serde_json::json!({ "mcpServers": { "formportal": {
        "command": server.command.to_string_lossy(),
        "args": server.args,
        "env": server.env.iter().map(|(k, v)| (k.clone(), serde_json::Value::String(v.clone()))).collect::<serde_json::Map<String, serde_json::Value>>(),
    } } });
    fs::create_dir_all(workdir.join(".cursor"))?;
    fs::write(workdir.join(".cursor").join("mcp.json"), serde_json::to_string_pretty(&entry).map_err(|e| CoreError::State(e.to_string()))?)?;
    Ok(vec!["-p".to_string(), "--output-format".to_string(), "text".to_string(), "--approve-mcps".to_string(), format!("{GUIDE}\n\n{prompt}")])
}

fn claude_args(prompt: &str, server: &Server) -> Vec<String> {
    let entry = serde_json::json!({ "mcpServers": { "formportal": {
        "command": server.command.to_string_lossy(),
        "args": server.args,
        "env": server.env.iter().map(|(k, v)| (k.clone(), serde_json::Value::String(v.clone()))).collect::<serde_json::Map<String, serde_json::Value>>(),
    } } });
    let mut args = vec!["-p".to_string(), prompt.to_string(), "--mcp-config".to_string(), entry.to_string(), "--strict-mcp-config".to_string(), "--append-system-prompt".to_string(), GUIDE.to_string(), "--output-format".to_string(), "text".to_string(), "--allowedTools".to_string()];
    args.extend(server.tools.iter().map(|t| format!("mcp__formportal__{t}")));
    args
}

fn codex_args(prompt: &str, server: &Server) -> Vec<String> {
    let mut args = vec!["exec".to_string(), "--sandbox".to_string(), "read-only".to_string(), "--skip-git-repo-check".to_string()];
    args.push("-c".to_string());
    args.push(format!("mcp_servers.formportal.command={}", quote(&server.command.to_string_lossy())));
    args.push("-c".to_string());
    args.push(format!("mcp_servers.formportal.args=[{}]", server.args.iter().map(|a| quote(a)).collect::<Vec<_>>().join(",")));
    if !server.env.is_empty() {
        args.push("-c".to_string());
        args.push(format!("mcp_servers.formportal.env={{{}}}", server.env.iter().map(|(k, v)| format!("{k}={}", quote(v))).collect::<Vec<_>>().join(",")));
    }
    args.push(format!("{GUIDE}\n\n{prompt}"));
    args
}

pub fn ask_agent(client: &str, prompt: &str, server: &Server, workdir: &Path) -> Result<String> {
    let prompt = prompt.trim();
    if prompt.is_empty() {
        return Err(CoreError::Invalid("there is no question to ask".to_string()));
    }
    if prompt.len() > PROMPT_LIMIT {
        return Err(CoreError::Invalid(format!("the question is longer than {PROMPT_LIMIT} characters")));
    }
    let agent = assistant_agents().into_iter().find(|a| a.client == client).ok_or_else(|| CoreError::Invalid(format!("{client} is not an agent FormPortal can ask")))?;
    let exe = agent.path.ok_or_else(|| CoreError::Invalid(format!("FormPortal did not find {} on this computer: it looked on your PATH, in the PATH your shell reports and in the usual install folders", agent.label)))?;
    fs::create_dir_all(workdir)?;
    let args = match client {
        "claude" => claude_args(prompt, server),
        "codex" => codex_args(prompt, server),
        "antigravity" => antigravity_args(prompt, server, workdir)?,
        "grok" => grok_args(prompt, server, workdir)?,
        _ => cursor_args(prompt, server, workdir)?,
    };
    let mut child = crate::programs::command(&exe)
        .args(&args)
        .current_dir(workdir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| CoreError::Invalid(format!("{} at {} could not be started: {e}", agent.label, exe.display())))?;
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
            return Err(CoreError::Invalid(format!("{} did not answer within {} seconds; it was stopped", agent.label, ASK_LIMIT.as_secs())));
        }
        std::thread::sleep(Duration::from_millis(150));
    };
    let text = reader.join().unwrap_or_default();
    let errors = errs.join().unwrap_or_default();
    if !status.success() {
        let why = crate::programs::last_line(&errors).unwrap_or("it stopped without saying why").to_string();
        return Err(CoreError::Invalid(format!("{} could not answer: {why}", agent.label)));
    }
    if (client == "antigravity" || client == "grok") && text.trim().is_empty() {
        return Err(CoreError::Invalid(format!("{} finished without writing an answer to its output; FormPortal has nothing to show", agent.label)));
    }
    Ok(text.trim().to_string())
}
