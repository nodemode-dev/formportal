use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use serde::Serialize;

use crate::error::Result;
use crate::portal::{channel_name, drop_records, real, recorded_paths, settle_swap};
use crate::{process, Catalog, Channel, CoreError, Platform, Portal};

const FRESH: Duration = Duration::from_secs(600);

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Finding {
    pub kind: String,
    pub product: Option<String>,
    pub channel: Option<Channel>,
    pub path: PathBuf,
    pub bytes: u64,
    pub problem: String,
    pub fix: String,
    pub fixed: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Report {
    pub checked: usize,
    pub findings: Vec<Finding>,
    pub fixed: usize,
    pub freed: u64,
}

fn size(path: &Path) -> u64 {
    let Ok(meta) = fs::symlink_metadata(path) else { return 0 };
    if meta.is_dir() {
        fs::read_dir(path).map(|it| it.filter_map(|e| e.ok()).map(|e| size(&e.path())).sum()).unwrap_or(0)
    } else {
        meta.len()
    }
}

fn old_enough(path: &Path) -> bool {
    fs::metadata(path).and_then(|m| m.modified()).ok().and_then(|t| SystemTime::now().duration_since(t).ok()).map(|age| age > FRESH).unwrap_or(true)
}

fn finding(kind: &str, product: Option<&str>, channel: Option<Channel>, path: &Path, problem: String, fix: String) -> Finding {
    Finding { kind: kind.to_string(), product: product.map(str::to_string), channel, path: path.to_path_buf(), bytes: size(path), problem, fix, fixed: false, error: None }
}

impl Portal {
    pub fn repair(&self, catalog: Option<&Catalog>, platform: Platform, fix: bool, progress: &mut dyn FnMut(&str, Channel, u64, u64)) -> Result<Report> {
        let state = self.state()?;
        let mut findings = Vec::new();
        let mut known: BTreeSet<PathBuf> = BTreeSet::new();

        for install in &state.installs {
            let base = install.current.path.parent().map(Path::to_path_buf).unwrap_or_else(|| self.apps_dir().join(&install.product).join(channel_name(install.channel)));
            known.insert(real(&install.current.path));
            known.insert(real(&base.join(&install.current.version)));
            let name = format!("{} {}{}", install.product, install.current.version, if install.channel == Channel::Stable { String::new() } else { format!(" ({})", channel_name(install.channel)) });
            let release = catalog.and_then(|c| c.release_of(&install.product, install.channel, &install.current.version));
            let artifact = release.and_then(|r| r.artifact_installed(platform, &install.current.sha256));
            let fix_text = if artifact.is_some() { "install the same version again from the catalogue, checking its SHA-256".to_string() } else { "forget the record; the catalogue no longer offers this exact file, so install the app again from Apps".to_string() };
            if !install.current.path.exists() {
                findings.push(finding("missing", Some(&install.product), Some(install.channel), &install.current.path, format!("{name} is recorded as installed but its folder is gone"), fix_text));
            } else if self.launch_target(&install.product, install.channel).is_err() {
                findings.push(finding("broken", Some(&install.product), Some(install.channel), &install.current.path, format!("{name} has nothing FormPortal can open in its folder"), fix_text));
            }
            if let Some(previous) = &install.previous {
                known.insert(real(&previous.path));
                known.insert(real(&base.join(&previous.version)));
                if !previous.path.exists() {
                    findings.push(finding("previous", Some(&install.product), Some(install.channel), &previous.path, format!("the kept earlier version of {} ({}) is gone", install.product, previous.version), "forget it, so Go back is not offered for a version that is not there".to_string()));
                }
            }
        }

        let apps = self.apps_dir();
        for product_dir in fs::read_dir(&apps).map(|it| it.filter_map(|e| e.ok()).map(|e| e.path()).collect::<Vec<_>>()).unwrap_or_default() {
            let product = product_dir.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            let an_app = state.installs.iter().any(|i| i.product == product) || catalog.is_some_and(|c| c.product(&product).is_some());
            for channel in [Channel::Stable, Channel::Beta, Channel::Nightly] {
                for version_dir in fs::read_dir(product_dir.join(channel_name(channel))).map(|it| it.filter_map(|e| e.ok()).map(|e| e.path()).collect::<Vec<_>>()).unwrap_or_default() {
                    let label = version_dir.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                    let unfinished = label.ends_with(".tmp");
                    if !version_dir.is_dir() || (unfinished && !an_app) || !crate::agents::placed_by_portal(&version_dir, &product, channel) {
                        continue;
                    }
                    if known.contains(&real(&version_dir)) || !old_enough(&version_dir) || !process::under(&version_dir).is_empty() {
                        continue;
                    }
                    let (kind, problem) = if unfinished {
                        ("staging", format!("an install of {product} that did not finish left {label} behind"))
                    } else {
                        ("leftover", format!("{product} {label} is on disk but no install record points to it"))
                    };
                    findings.push(finding(kind, Some(&product), Some(channel), &version_dir, problem, "delete the folder".to_string()));
                }
            }
        }

        let downloads = self.root().join("downloads");
        for file in fs::read_dir(&downloads).map(|it| it.filter_map(|e| e.ok()).map(|e| e.path()).collect::<Vec<_>>()).unwrap_or_default() {
            if old_enough(&file) {
                let label = file.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                findings.push(finding("download", None, None, &file, format!("{label} is a download that was not cleaned up"), "delete it".to_string()));
            }
        }

        let checked = state.installs.len();
        if !fix {
            return Ok(Report { checked, freed: 0, fixed: 0, findings });
        }

        let mut freed = 0;
        for f in findings.iter_mut() {
            let outcome: Result<()> = match f.kind.as_str() {
                "missing" | "broken" => {
                    let (product, channel) = (f.product.clone().unwrap_or_default(), f.channel.unwrap_or(Channel::Stable));
                    let record = self.state()?.get(&product, channel).cloned();
                    match record {
                        Some(record) => {
                            let artifact = catalog
                                .and_then(|c| c.release_of(&product, channel, &record.current.version))
                                .and_then(|r| r.artifact_installed(platform, &record.current.sha256))
                                .cloned();
                            let put_back = !record.current.path.exists() && {
                                let _held = crate::state::hold(self.root())?;
                                settle_swap(&record.current.path, true).is_ok() && self.launch_target(&product, channel).is_ok()
                            };
                            match artifact {
                                _ if put_back => Ok(()),
                                Some(artifact) => {
                                    let agents = catalog.and_then(|c| c.release_of(&product, channel, &record.current.version)).and_then(|r| r.agents.clone());
                                    self.install_with(&product, channel, &record.current.version, &artifact, agents.as_ref(), &mut |have, total| progress(&product, channel, have, total)).map(|_| ())
                                }
                                None => {
                                    let _turn = crate::state::turn(self.root(), &format!("app-{product}"))?;
                                    let _held = crate::state::hold(self.root())?;
                                    let mut s = self.state()?;
                                    if let Some(i) = s.position(&product, channel).filter(|_| self.launch_target(&product, channel).is_err()) {
                                        s.installs.remove(i);
                                    }
                                    s.save(self.root())
                                }
                            }
                        }
                        None => Ok(()),
                    }
                }
                "previous" => {
                    let _held = crate::state::hold(self.root())?;
                    let mut s = self.state()?;
                    let (product, channel) = (f.product.clone().unwrap_or_default(), f.channel.unwrap_or(Channel::Stable));
                    if let Some(i) = s.position(&product, channel).filter(|i| s.installs[*i].previous.as_ref().is_some_and(|p| !p.path.exists())) {
                        s.installs[i].previous = None;
                    }
                    s.save(self.root())
                }
                "leftover" | "staging" => {
                    let _held = crate::state::hold(self.root())?;
                    let claimed = self.state()?.installs.iter().flat_map(|i| recorded_paths(Some(i))).any(|p| real(&p) == real(&f.path));
                    let open = process::under(&f.path);
                    if claimed || !f.path.exists() {
                        Ok(())
                    } else if !open.is_empty() {
                        Err(CoreError::Running { what: f.path.display().to_string(), pids: open.iter().map(|r| r.pid).collect() })
                    } else {
                        fs::remove_dir_all(&f.path)
                            .map(|()| {
                                freed += f.bytes;
                                if let (Some(base), Some(product), Some(channel)) = (f.path.parent(), &f.product, f.channel) {
                                    drop_records(base, product, channel);
                                }
                            })
                            .map_err(Into::into)
                    }
                }
                _ => {
                    let gone = if !f.path.exists() { Ok(()) } else if f.path.is_dir() { fs::remove_dir_all(&f.path) } else { fs::remove_file(&f.path) };
                    if gone.is_ok() {
                        freed += f.bytes;
                    }
                    gone.map_err(Into::into)
                }
            };
            match outcome {
                Ok(()) => f.fixed = true,
                Err(e) => f.error = Some(e.to_string()),
            }
        }
        let fixed = findings.iter().filter(|f| f.fixed).count();
        Ok(Report { checked, findings, fixed, freed })
    }
}
