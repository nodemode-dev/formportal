use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::{json, Value};

use crate::{Channel, Portal};

pub const ANSWER_LIMIT: Duration = Duration::from_secs(20);
const PROTOCOL: &str = "2025-06-18";
const TAIL_LINES: usize = 12;
const LINE_CHARS: usize = 300;
const PAGES: usize = 50;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct McpCheck {
    pub product: String,
    pub channel: Channel,
    pub ok: bool,
    pub name: Option<String>,
    pub version: Option<String>,
    pub tools: Option<usize>,
    pub says: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fix: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub last_lines: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Trouble {
    NotStarted(String),
    Stopped(Option<i32>),
    Silent(&'static str),
    Refused(&'static str, String),
}

impl Trouble {
    fn sentence(&self, app: &str) -> String {
        match self {
            Trouble::NotStarted(why) => format!("{app}'s MCP server could not be started: {why}."),
            Trouble::Stopped(Some(code)) => format!("{app}'s MCP server stopped with code {code} before it answered."),
            Trouble::Stopped(None) => format!("{app}'s MCP server stopped before it answered."),
            Trouble::Silent(asked) => format!("{app}'s MCP server started but did not answer {asked} within {} seconds.", ANSWER_LIMIT.as_secs()),
            Trouble::Refused(asked, why) => format!("{app}'s MCP server answered {asked} with an error: {why}."),
        }
    }
}

struct Found {
    name: Option<String>,
    version: Option<String>,
    tools: usize,
}

struct Talk {
    child: Child,
    lines: Receiver<Value>,
    deadline: Instant,
    next: u64,
}

fn lines_of(from: impl Read + Send + 'static, mut each: impl FnMut(String) -> bool + Send + 'static) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        let mut reader = BufReader::new(from);
        let mut raw = Vec::new();
        while reader.read_until(b'\n', &mut raw).is_ok_and(|n| n > 0) {
            if !each(String::from_utf8_lossy(&raw).trim().to_string()) {
                break;
            }
            raw.clear();
        }
    })
}

impl Talk {
    fn send(&mut self, message: &Value) -> bool {
        self.child.stdin.as_mut().is_some_and(|stdin| writeln!(stdin, "{message}").and_then(|()| stdin.flush()).is_ok())
    }

    fn stopped(&mut self) -> Trouble {
        for _ in 0..20 {
            if let Ok(Some(status)) = self.child.try_wait() {
                return Trouble::Stopped(status.code());
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        Trouble::Stopped(None)
    }

    fn ask(&mut self, method: &'static str, params: Value) -> Result<Value, Trouble> {
        self.next += 1;
        let id = self.next;
        if !self.send(&json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params })) {
            return Err(self.stopped());
        }
        loop {
            let message = match self.lines.recv_timeout(self.deadline.saturating_duration_since(Instant::now())) {
                Ok(message) => message,
                Err(RecvTimeoutError::Timeout) => return Err(Trouble::Silent(method)),
                Err(RecvTimeoutError::Disconnected) => return Err(self.stopped()),
            };
            if message.get("method").is_some() || message.get("id").and_then(Value::as_u64) != Some(id) {
                continue;
            }
            if let Some(error) = message.get("error") {
                let why = error.get("message").and_then(Value::as_str).unwrap_or("it gave no reason");
                return Err(Trouble::Refused(method, short(why.trim_end_matches('.'))));
            }
            return Ok(message.get("result").cloned().unwrap_or(Value::Null));
        }
    }

    fn all(&mut self) -> Result<Found, Trouble> {
        let hello = self.ask("initialize", json!({ "protocolVersion": PROTOCOL, "capabilities": {}, "clientInfo": { "name": "formportal", "title": "FormPortal", "version": crate::CORE_VERSION } }))?;
        self.send(&json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }));
        let said = |key: &str| hello.pointer(&format!("/serverInfo/{key}")).and_then(Value::as_str).map(short).filter(|t| !t.is_empty());
        let (name, version) = (said("title").or_else(|| said("name")), said("version"));
        let mut tools = 0;
        let mut params = json!({});
        for _ in 0..PAGES {
            let page = self.ask("tools/list", params)?;
            tools += page.get("tools").and_then(Value::as_array).map_or(0, Vec::len);
            match page.get("nextCursor").and_then(Value::as_str) {
                Some(cursor) => params = json!({ "cursor": cursor }),
                None => break,
            }
        }
        Ok(Found { name, version, tools })
    }

    fn end(&mut self) {
        drop(self.child.stdin.take());
        for round in 0..60 {
            if !matches!(self.child.try_wait(), Ok(None)) {
                return;
            }
            if round == 30 {
                crate::process::stop(self.child.id());
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn short(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).take(LINE_CHARS).collect()
}

fn ask_server(command: &mut Command, limit: Duration) -> (Result<Found, Trouble>, Vec<String>) {
    command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(crate::launch::NO_CONSOLE_WINDOW);
    }
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(e) => return (Err(Trouble::NotStarted(e.to_string())), Vec::new()),
    };
    let tail: Arc<Mutex<VecDeque<String>>> = Arc::default();
    let keep = |tail: &Arc<Mutex<VecDeque<String>>>, line: String| {
        if let Some(mut held) = tail.lock().ok().filter(|_| !line.is_empty()) {
            if held.len() == TAIL_LINES {
                held.pop_front();
            }
            held.push_back(short(&line));
        }
    };
    let (send, lines) = mpsc::channel();
    if let Some(out) = child.stdout.take() {
        let tail = tail.clone();
        lines_of(out, move |line| match serde_json::from_str::<Value>(&line) {
            Ok(value) if value.is_object() => send.send(value).is_ok(),
            _ => {
                keep(&tail, line);
                true
            }
        });
    }
    let errors = child.stderr.take().map(|err| {
        let tail = tail.clone();
        lines_of(err, move |line| {
            keep(&tail, line);
            true
        })
    });
    let mut talk = Talk { child, lines, deadline: Instant::now() + limit, next: 0 };
    let found = talk.all();
    talk.end();
    if let Some(errors) = errors {
        for _ in 0..20 {
            if errors.is_finished() {
                break;
            }
            std::thread::sleep(Duration::from_millis(25));
        }
    }
    let last = tail.lock().map(|held| held.iter().cloned().collect()).unwrap_or_default();
    (found, last)
}

impl Portal {
    pub fn check_app_mcp(&self, product: &str, channel: Channel) -> McpCheck {
        let blank = McpCheck { product: product.to_string(), channel, ok: false, name: None, version: None, tools: None, says: String::new(), fix: None, last_lines: Vec::new() };
        let (mut command, _mount) = match self.mcp_command(product, channel) {
            Ok(ready) => ready,
            Err(e) => return McpCheck { says: format!("{e}."), ..blank },
        };
        let app = self.kept_product(product).map(|p| p.name).unwrap_or_else(|| product.to_string());
        let (found, last_lines) = ask_server(&mut command, ANSWER_LIMIT);
        let newer = self.newer_release(product, channel);
        let update = newer.map(|(have, latest)| format!("Update {app} from {have} to {latest} in FormPortal, then check again."));
        match found {
            Ok(found) => {
                let title = found.name.clone().unwrap_or_else(|| app.clone());
                let version = found.version.as_deref().map(|v| format!(" {v}")).unwrap_or_default();
                let ok = found.tools > 0;
                let says = match found.tools {
                    0 => format!("{title}{version} answered, but it lists no tools, so an AI tool has nothing to use."),
                    1 => format!("{title}{version} answered and offers 1 tool. It is ready for your AI tools."),
                    n => format!("{title}{version} answered and offers {n} tools. It is ready for your AI tools."),
                };
                McpCheck { ok, name: found.name, version: found.version, tools: Some(found.tools), says, fix: if ok { None } else { update.or_else(|| Some(report(&app))) }, ..blank }
            }
            Err(trouble) => McpCheck { says: trouble.sentence(&app), fix: update.or_else(|| Some(report(&app))), last_lines, ..blank },
        }
    }
}

fn report(app: &str) -> String {
    format!("Open {app} once and check again. If it says the same, remove {app} and install it again in FormPortal, or use Report a problem on its page.")
}
