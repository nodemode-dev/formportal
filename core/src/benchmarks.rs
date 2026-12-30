use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{CoreError, Result};
use crate::site::{ask_site, now, Asked};
use crate::{version_newer, Portal};

pub const SCORES_PATH: &str = "/benchmarks/data/scores.json";
pub const SCORES_FORMAT: &str = "formai-scores";
pub const SCORES_PAGE: &str = "https://formai.tools/benchmarks/";
pub const KEPT_FILE: &str = "scores.json";
const KEPT_FORMAT: &str = "formportal-scores";
const FRESH: u64 = 6 * 60 * 60;
const RETRY: u64 = 60;
const MOST_APPS: usize = 200;
const MOST_EARLIER: usize = 2;
const MOST_RIVALS: usize = 40;
const MOST_ROWS: u32 = 10_000;
const BUNDLED: &str = include_str!("../data/scores.json");
const ALIAS: [(&str, &str); 2] = [("formportal", "formai"), ("formskill", "formskills")];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Axis {
    pub pct: Option<f64>,
    pub full: u32,
    pub partial: u32,
    pub none: u32,
    #[serde(default)]
    pub untested: u32,
    pub total: u32,
    #[serde(default)]
    pub starred: u32,
    pub rank: Option<u32>,
    pub of: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Grade {
    pub version: String,
    pub date: String,
    pub release: String,
    pub methodology: String,
    pub comparable: bool,
    pub parity: Option<Axis>,
    pub beyond: Option<Axis>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Place {
    pub pct: Option<f64>,
    pub rank: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rival {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub version: Option<String>,
    pub parity: Option<Place>,
    pub beyond: Option<Place>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AppScores {
    pub id: String,
    pub name: String,
    pub against: Option<String>,
    pub page: String,
    pub current: Grade,
    #[serde(default)]
    pub history: Vec<Grade>,
    #[serde(default)]
    pub rivals: Vec<Rival>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Scores {
    pub format: String,
    pub format_version: u32,
    pub release: String,
    pub methodology: String,
    pub built: String,
    pub apps: Vec<AppScores>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Kept {
    #[serde(default)]
    format: String,
    #[serde(default)]
    checked: u64,
    #[serde(default)]
    tried: u64,
    #[serde(default)]
    failed: Option<State>,
    #[serde(default)]
    scores: Option<Scores>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Kept,
    Current,
    Unreachable,
    Unreadable,
    Off,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Origin {
    Bundled,
    Site,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BenchmarksView {
    pub scores: Scores,
    pub source: Origin,
    pub state: State,
    pub checked: u64,
}

fn refuse<T>(why: impl std::fmt::Display) -> Result<T> {
    Err(CoreError::Invalid(format!("the benchmark scores are not valid: {why}")))
}

fn id_ok(id: &str) -> bool {
    id.starts_with(|c: char| c.is_ascii_alphanumeric()) && id.len() <= 64 && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b'.' | b'_'))
}

fn words_ok(text: &str, most: usize) -> bool {
    !text.trim().is_empty() && text.chars().count() <= most && !text.chars().any(char::is_control)
}

fn numbers_ok(text: &str) -> bool {
    !text.is_empty() && text.len() <= 24 && text.split('.').all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
}

fn day_ok(text: &str) -> bool {
    let b = text.as_bytes();
    let digits = |from: usize, to: usize| text.get(from..to).filter(|t| t.bytes().all(|b| b.is_ascii_digit())).and_then(|t| t.parse::<u32>().ok());
    b.len() == 10 && b[4] == b'-' && b[7] == b'-' && digits(0, 4).is_some() && digits(5, 7).is_some_and(|m| (1..=12).contains(&m)) && digits(8, 10).is_some_and(|d| (1..=31).contains(&d))
}

fn pct_ok(pct: Option<f64>) -> bool {
    pct.is_none_or(|p| p.is_finite() && (0.0..=100.0).contains(&p))
}

fn page_ok(page: &str) -> bool {
    page.strip_prefix(SCORES_PAGE).and_then(|rest| rest.strip_suffix('/')).is_some_and(id_ok)
}

fn axis_ok(axis: &Axis) -> bool {
    let counted = [axis.full, axis.partial, axis.none, axis.untested];
    pct_ok(axis.pct)
        && axis.total <= MOST_ROWS
        && counted.iter().all(|n| *n <= MOST_ROWS)
        && counted.iter().sum::<u32>() <= axis.total
        && axis.starred <= axis.total
        && axis.of <= MOST_ROWS
        && axis.rank.is_none_or(|r| r >= 1 && r <= axis.of)
}

fn grade_ok(grade: &Grade) -> bool {
    words_ok(&grade.version, 40) && day_ok(&grade.date) && numbers_ok(&grade.release) && numbers_ok(&grade.methodology) && grade.parity.iter().chain(&grade.beyond).all(axis_ok)
}

fn place_ok(place: &Place) -> bool {
    pct_ok(place.pct) && place.rank.is_none_or(|r| (1..=MOST_ROWS).contains(&r))
}

fn rival_ok(rival: &Rival) -> bool {
    id_ok(&rival.id) && words_ok(&rival.name, 80) && rival.version.as_deref().is_none_or(|v| v.is_empty() || words_ok(v, 60)) && rival.parity.iter().chain(&rival.beyond).all(place_ok)
}

pub fn parse(body: &Value) -> Result<Scores> {
    let format = body.get("format").and_then(Value::as_str).unwrap_or_default();
    if format != SCORES_FORMAT {
        return refuse(format_args!("their format is {format:?}"));
    }
    let version = body.get("format_version").and_then(Value::as_u64).unwrap_or_default();
    if version != 1 {
        return refuse(format_args!("they are format version {version}, which this FormPortal does not read yet"));
    }
    let mut scores = Scores::deserialize(body).or_else(refuse)?;
    if !numbers_ok(&scores.release) || !numbers_ok(&scores.methodology) || !scores.built.get(..10).is_some_and(day_ok) || scores.built.len() > 40 {
        return refuse("their release or date cannot be read");
    }
    if scores.apps.is_empty() || scores.apps.len() > MOST_APPS {
        return refuse(format_args!("they hold {} apps", scores.apps.len()));
    }
    let mut seen = HashSet::new();
    for app in &mut scores.apps {
        if let Some((_, ours)) = ALIAS.iter().find(|(theirs, _)| *theirs == app.id) {
            app.id = (*ours).to_string();
        }
        let good = id_ok(&app.id)
            && words_ok(&app.name, 80)
            && app.against.as_deref().is_none_or(|a| words_ok(a, 120))
            && page_ok(&app.page)
            && grade_ok(&app.current)
            && app.history.iter().all(grade_ok)
            && app.rivals.len() <= MOST_RIVALS
            && app.rivals.iter().all(rival_ok);
        if !good || !seen.insert(app.id.clone()) {
            return refuse(format_args!("the entry for {:?} cannot be read", app.id.chars().take(64).collect::<String>()));
        }
        app.history.truncate(MOST_EARLIER);
    }
    Ok(scores)
}

pub fn bundled() -> &'static Scores {
    static READ: OnceLock<Scores> = OnceLock::new();
    READ.get_or_init(|| parse(&serde_json::from_str(BUNDLED).unwrap_or(Value::Null)).expect("core/data/scores.json is checked by core/tests/benchmarks.rs"))
}

fn kept_path(root: &Path) -> PathBuf {
    root.join("catalog").join(KEPT_FILE)
}

fn load(root: &Path) -> Kept {
    let Some(body) = fs::read(kept_path(root)).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()) else { return Kept::default() };
    let Ok(mut kept) = serde_json::from_value::<Kept>(body.clone()) else { return Kept::default() };
    if kept.format != KEPT_FORMAT {
        return Kept::default();
    }
    kept.scores = body.get("scores").and_then(|s| parse(s).ok());
    if kept.scores.is_none() {
        kept.checked = 0;
    }
    kept
}

fn save(root: &Path, kept: &Kept) {
    static LOCK: Mutex<()> = Mutex::new(());
    let _held = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let path = kept_path(root);
    if let (Some(dir), Ok(body)) = (path.parent(), serde_json::to_vec(kept)) {
        let _ = fs::create_dir_all(dir);
        let part = path.with_extension("json.part");
        if fs::write(&part, body).is_ok() {
            let _ = fs::rename(&part, &path);
        }
    }
}

fn older(kept: &Scores, own: &Scores) -> bool {
    version_newer(&own.release, &kept.release) || (own.release == kept.release && own.built > kept.built)
}

fn view(kept: Kept, state: State) -> BenchmarksView {
    let own = bundled();
    match kept.scores {
        Some(scores) if !older(&scores, own) => BenchmarksView { scores, source: Origin::Site, state, checked: kept.checked },
        _ => BenchmarksView { scores: own.clone(), source: Origin::Bundled, state, checked: kept.checked },
    }
}

pub fn benchmarks(root: &Path, ask: bool, again: bool) -> BenchmarksView {
    let at = now();
    let mut kept = load(root);
    if !ask {
        return view(kept, State::Kept);
    }
    if !again && kept.checked > 0 && kept.failed.is_none() && at < kept.checked + FRESH {
        return view(kept, State::Current);
    }
    if let Some(failed) = kept.failed.filter(|_| !again && at < kept.tried + RETRY) {
        return view(kept, failed);
    }
    let failed = match ask_site(SCORES_PATH, None) {
        None => return view(kept, State::Off),
        Some(Asked::Unreached) => State::Unreachable,
        Some(Asked::Failed) => State::Unreadable,
        Some(Asked::Answer(body)) => match parse(&body) {
            Ok(scores) => {
                let fresh = Kept { format: KEPT_FORMAT.to_string(), checked: at, tried: at, failed: None, scores: Some(scores) };
                save(root, &fresh);
                return view(fresh, State::Current);
            }
            Err(_) => State::Unreadable,
        },
    };
    kept.format = KEPT_FORMAT.to_string();
    kept.tried = at;
    kept.failed = Some(failed);
    save(root, &kept);
    view(kept, failed)
}

impl Portal {
    pub fn benchmarks(&self, ask: bool, again: bool) -> BenchmarksView {
        benchmarks(self.root(), ask, again)
    }
}
