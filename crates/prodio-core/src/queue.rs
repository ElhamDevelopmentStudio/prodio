use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

use crate::export::ExportProgress;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum JobState {
    Queued,
    Running,
    Paused,
    Completed,
    Cancelled,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct JobStatus {
    pub id: String,
    pub label: String,
    pub state: JobState,
    pub progress: ExportProgress,
    pub output_dir: Option<String>,
    pub error: Option<String>,
}

struct JobEntry {
    status: JobStatus,
    cancel_token: CancellationToken,
}

pub struct BatchQueue {
    max_threads: AtomicUsize,
    paused: AtomicBool,
    jobs: Arc<Mutex<Vec<JobEntry>>>,
    index: Arc<Mutex<HashMap<String, usize>>>,
}

impl BatchQueue {
    pub fn new(max_threads: usize) -> Self {
        Self {
            max_threads: AtomicUsize::new(max_threads.max(1)),
            paused: AtomicBool::new(false),
            jobs: Arc::new(Mutex::new(Vec::new())),
            index: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn max_threads(&self) -> usize {
        self.max_threads.load(Ordering::Relaxed)
    }

    pub fn set_max_threads(&self, threads: usize) {
        self.max_threads.store(threads.max(1), Ordering::Relaxed);
    }

    pub fn pause(&self) {
        self.paused.store(true, Ordering::SeqCst);
        if let Ok(mut jobs) = self.jobs.lock() {
            for entry in jobs.iter_mut() {
                if entry.status.state == JobState::Running {
                    entry.status.state = JobState::Paused;
                }
            }
        }
    }

    pub fn resume(&self) {
        self.paused.store(false, Ordering::SeqCst);
        if let Ok(mut jobs) = self.jobs.lock() {
            for entry in jobs.iter_mut() {
                if entry.status.state == JobState::Paused {
                    entry.status.state = JobState::Running;
                }
            }
        }
    }

    pub fn is_paused(&self) -> bool {
        self.paused.load(Ordering::SeqCst)
    }

    pub fn enqueue(&self, label: impl Into<String>) -> String {
        let id = Uuid::new_v4().to_string();
        let entry = JobEntry {
            status: JobStatus {
                id: id.clone(),
                label: label.into(),
                state: JobState::Queued,
                progress: ExportProgress {
                    percent: 0.0,
                    out_time_ms: 0,
                    eta_secs: None,
                    stage: "queued".to_string(),
                },
                output_dir: None,
                error: None,
            },
            cancel_token: CancellationToken::new(),
        };

        if let (Ok(mut jobs), Ok(mut idx)) = (self.jobs.lock(), self.index.lock()) {
            let pos = jobs.len();
            jobs.push(entry);
            idx.insert(id.clone(), pos);
        }
        id
    }

    pub fn set_output_dir(&self, job_id: &str, output_dir: String) {
        if let (Ok(mut jobs), Ok(idx)) = (self.jobs.lock(), self.index.lock()) {
            if let Some(&pos) = idx.get(job_id) {
                if let Some(entry) = jobs.get_mut(pos) {
                    entry.status.output_dir = Some(output_dir);
                }
            }
        }
    }

    pub fn update_job(
        &self,
        job_id: &str,
        state: JobState,
        progress: ExportProgress,
        error: Option<String>,
    ) {
        if let (Ok(mut jobs), Ok(idx)) = (self.jobs.lock(), self.index.lock()) {
            if let Some(&pos) = idx.get(job_id) {
                if let Some(entry) = jobs.get_mut(pos) {
                    entry.status.state = state;
                    entry.status.progress = progress;
                    entry.status.error = error;
                }
            }
        }
    }

    pub fn cancel(&self, job_id: &str) -> bool {
        if let (Ok(mut jobs), Ok(idx)) = (self.jobs.lock(), self.index.lock()) {
            if let Some(&pos) = idx.get(job_id) {
                if let Some(entry) = jobs.get_mut(pos) {
                    entry.cancel_token.cancel();
                    entry.status.state = JobState::Cancelled;
                    entry.status.progress.stage = "cancelled".to_string();
                    return true;
                }
            }
        }
        false
    }

    pub fn list_jobs(&self) -> Vec<JobStatus> {
        self.jobs
            .lock()
            .map(|jobs| jobs.iter().map(|e| e.status.clone()).collect())
            .unwrap_or_default()
    }
}
