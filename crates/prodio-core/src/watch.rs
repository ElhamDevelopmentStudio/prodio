use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    apply_metadata_profile, exclude_broken, export_multi, scan_paths, AudioProcessingOptions,
    Chapter, Metadata, MetadataProfile, MultiExportProfile, MultiExportRequest, Result,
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
