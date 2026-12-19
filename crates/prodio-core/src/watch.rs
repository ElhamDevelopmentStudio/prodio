use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, SystemTime};

use notify::{RecommendedWatcher, RecursiveMode, Watcher};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    apply_metadata_profile, exclude_broken, export_multi, scan_paths, AudioProcessingOptions,
    Chapter, Metadata, MetadataProfile, MultiExportProfile, MultiExportRequest, ProdioError,
    Result,
};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WatchRule {
    pub id: String,
    pub name: String,
    pub inbox_dir: PathBuf,
    pub outbox_dir: PathBuf,
    pub enabled: bool,
    pub settle_delay_ms: u64,
    pub metadata_profile: Option<MetadataProfile>,
    pub export_profile: MultiExportProfile,
    pub audio: AudioProcessingOptions,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WatchRunRecord {
    pub rule_id: String,
    pub source_name: String,
    pub artifacts: Vec<PathBuf>,
}

fn is_settled(path: &PathBuf, settle_delay_ms: u64) -> bool {
    if settle_delay_ms == 0 {
        return true;
    }
    let Ok(meta) = fs::metadata(path) else {
        return false;
    };
    let Ok(modified) = meta.modified() else {
        return true;
    };
    let Ok(elapsed) = SystemTime::now().duration_since(modified) else {
        return true;
    };
    elapsed >= Duration::from_millis(settle_delay_ms)
}

/// Scans a WatchRule's inbox once, skipping unsettled or already-processed entries,
/// and exports every newly discovered audiobook into outbox_dir using the rule's presets.
pub fn process_inbox_once(
    rule: &WatchRule,
    processed: &mut HashSet<PathBuf>,
) -> Result<Vec<WatchRunRecord>> {
    if !rule.enabled || !rule.inbox_dir.exists() {
        return Ok(Vec::new());
    }
    fs::create_dir_all(&rule.outbox_dir)?;

    let mut records = Vec::new();
    for entry in fs::read_dir(&rule.inbox_dir)? {
        let entry = entry?;
        let path = entry.path();
        if processed.contains(&path) || !is_settled(&path, rule.settle_delay_ms) {
            continue;
        }

        let report = exclude_broken(&scan_paths(std::slice::from_ref(&path))?);
        if report.books.is_empty() {
            continue;
        }

        for book in &report.books {
            if book.tracks.is_empty() {
                continue;
            }
            let mut cursor_ms = 0u64;
            let mut chapters = Vec::new();
            let mut sources = Vec::new();
            for track in &book.tracks {
                let dur = track.duration_ms.max(100);
                chapters.push(Chapter {
                    id: Uuid::new_v4().to_string(),
                    title: track.title.clone(),
                    start_ms: cursor_ms,
                    end_ms: cursor_ms + dur,
                });
                cursor_ms += dur;
                sources.push(PathBuf::from(&track.path));
            }

            let base_meta = Metadata {
                title: Some(book.title.clone()),
                ..Default::default()
            };
            let metadata = match &rule.metadata_profile {
                Some(prof) => apply_metadata_profile(&base_meta, prof),
                None => base_meta,
            };

            let book_out = rule.outbox_dir.join(&book.title);
            let export_req = MultiExportRequest {
                base_name: book.title.clone(),
                sources,
                chapters,
                metadata,
                audio: rule.audio.clone(),
                cover_bytes: None,
                output_dir: book_out,
                profile: rule.export_profile.clone(),
            };
            let exported = export_multi(&export_req)?;
            records.push(WatchRunRecord {
                rule_id: rule.id.clone(),
                source_name: book.title.clone(),
                artifacts: exported.artifacts,
            });
        }
        processed.insert(path);
    }

    Ok(records)
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WatchDaemonStatus {
    pub active: bool,
    pub watched_rules: usize,
    pub watched_paths: Vec<PathBuf>,
    pub recent_runs: Vec<WatchRunRecord>,
}

/// Cross-platform background `notify` filesystem watcher for enabled WatchRules.
/// Automatically debounces filesystem events and runs `process_inbox_once`.
pub struct WatchDaemon {
    _watcher: Option<RecommendedWatcher>,
    stop_flag: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
    watched_rules: usize,
    watched_paths: Vec<PathBuf>,
    recent_runs: Arc<Mutex<Vec<WatchRunRecord>>>,
}

impl WatchDaemon {
    pub fn start(rules: Vec<WatchRule>) -> Result<Self> {
        let active_rules: Vec<WatchRule> = rules
            .into_iter()
            .filter(|r| r.enabled && r.inbox_dir.exists())
            .collect();

        let recent_runs = Arc::new(Mutex::new(Vec::new()));
        if active_rules.is_empty() {
            return Ok(Self {
                _watcher: None,
                stop_flag: Arc::new(AtomicBool::new(false)),
                worker: None,
                watched_rules: 0,
                watched_paths: Vec::new(),
                recent_runs,
            });
        }

        let (tx, rx) = mpsc::channel::<()>();
        let mut watcher = notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
            if res.is_ok() {
                let _ = tx.send(());
            }
        })
        .map_err(|e| ProdioError::InvalidProject(format!("failed to create watcher: {e}")))?;

        let mut watched_paths = Vec::new();
        for rule in &active_rules {
            watcher
                .watch(&rule.inbox_dir, RecursiveMode::Recursive)
                .map_err(|e| {
                    ProdioError::InvalidProject(format!(
                        "failed to watch {}: {e}",
                        rule.inbox_dir.display()
                    ))
                })?;
            watched_paths.push(rule.inbox_dir.clone());
        }

        let stop_flag = Arc::new(AtomicBool::new(false));
        let stop_clone = Arc::clone(&stop_flag);
        let runs_clone = Arc::clone(&recent_runs);
        let watched_rules = active_rules.len();

        let worker = thread::spawn(move || {
            let mut processed: HashSet<PathBuf> = HashSet::new();
            let mut pending_settle = false;

            while !stop_clone.load(Ordering::Relaxed) {
                let triggered = match rx.recv_timeout(Duration::from_millis(200)) {
                    Ok(()) => {
                        while rx.try_recv().is_ok() {}
                        true
                    }
                    Err(mpsc::RecvTimeoutError::Timeout) => pending_settle,
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                };

                if !triggered || stop_clone.load(Ordering::Relaxed) {
                    continue;
                }

                // Short debounce to allow multi-file drops to settle before scanning.
                let debounce_ms = active_rules
                    .iter()
                    .map(|r| r.settle_delay_ms)
                    .min()
                    .unwrap_or(50)
                    .clamp(30, 300);
                thread::sleep(Duration::from_millis(debounce_ms));
                while rx.try_recv().is_ok() {}

                let mut any_unsettled = false;
                for rule in &active_rules {
                    if let Ok(records) = process_inbox_once(rule, &mut processed) {
                        if !records.is_empty() {
                            if let Ok(mut guard) = runs_clone.lock() {
                                guard.extend(records);
                            }
                        }
                    }
                    if let Ok(entries) = fs::read_dir(&rule.inbox_dir) {
                        for entry in entries.flatten() {
                            if !processed.contains(&entry.path()) {
                                any_unsettled = true;
                                break;
                            }
                        }
                    }
                }
                pending_settle = any_unsettled;
            }
        });

        Ok(Self {
            _watcher: Some(watcher),
            stop_flag,
            worker: Some(worker),
            watched_rules,
            watched_paths,
            recent_runs,
        })
    }

    pub fn status(&self) -> WatchDaemonStatus {
        let recent_runs = self
            .recent_runs
            .lock()
            .map(|r| r.clone())
            .unwrap_or_default();
        WatchDaemonStatus {
            active: self._watcher.is_some(),
            watched_rules: self.watched_rules,
            watched_paths: self.watched_paths.clone(),
            recent_runs,
        }
    }
}

impl Drop for WatchDaemon {
    fn drop(&mut self) {
        self.stop_flag.store(true, Ordering::Relaxed);
        self._watcher.take();
        if let Some(handle) = self.worker.take() {
            let _ = handle.join();
        }
    }
}
