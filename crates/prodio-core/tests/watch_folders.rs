use std::collections::HashSet;
use std::fs;
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use prodio_core::{
    process_inbox_once, AudioProcessingOptions, ExportFormat, MetadataProfile, MultiExportProfile,
    SidecarOptions, WatchDaemon, WatchRule,
};
use tempfile::tempdir;

fn write_wav(path: &Path, sample_rate: u32, duration_ms: u32) {
    let num_samples = (sample_rate as u64 * duration_ms as u64 / 1000) as usize;
    let data_len = (num_samples * 2) as u32;
    let mut buf = Vec::with_capacity(44 + data_len as usize);
    buf.extend_from_slice(b"RIFF");
    buf.extend_from_slice(&(36 + data_len).to_le_bytes());
    buf.extend_from_slice(b"WAVE");
    buf.extend_from_slice(b"fmt ");
    buf.extend_from_slice(&16u32.to_le_bytes());
    buf.extend_from_slice(&1u16.to_le_bytes());
    buf.extend_from_slice(&1u16.to_le_bytes());
    buf.extend_from_slice(&sample_rate.to_le_bytes());
    buf.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    buf.extend_from_slice(&2u16.to_le_bytes());
    buf.extend_from_slice(&16u16.to_le_bytes());
    buf.extend_from_slice(b"data");
    buf.extend_from_slice(&data_len.to_le_bytes());
    buf.resize(44 + data_len as usize, 0);
    if let Some(p) = path.parent() {
        fs::create_dir_all(p).expect("create dir");
    }
    fs::write(path, buf).expect("write wav");
}

#[test]
fn watch_folder_processes_inbox_to_outbox_once_and_skips_reprocessing() {
    let dir = tempdir().expect("tempdir");
    let inbox = dir.path().join("inbox");
    let outbox = dir.path().join("outbox");
    fs::create_dir_all(&inbox).expect("inbox");

    write_wav(&inbox.join("Hyperion/Chapter 1.wav"), 44_100, 400);

    let rule = WatchRule {
        id: "rule-1".into(),
        name: "Default Auto-Pack".into(),
        inbox_dir: inbox,
        outbox_dir: outbox.clone(),
        enabled: true,
        settle_delay_ms: 0,
        metadata_profile: Some(MetadataProfile {
            id: "p1".into(),
            name: "House".into(),
            publisher: Some("Prodio Press".into()),
            ..Default::default()
        }),
        export_profile: MultiExportProfile {
            name: "M4B + JSON".into(),
            formats: vec![ExportFormat::M4b],
            zip_split_mp3: false,
            bitrate_kbps: Some(64),
            sidecars: SidecarOptions {
                chapters_txt: false,
                cue_sheet: false,
                metadata_json: true,
                cover_jpg: false,
            },
        },
        audio: AudioProcessingOptions::default(),
    };

    let mut processed = HashSet::new();
    let first = process_inbox_once(&rule, &mut processed).expect("first pass");
    assert_eq!(first.len(), 1);
    assert!(outbox.join("Hyperion/Hyperion.m4b").exists());
    assert!(outbox.join("Hyperion/metadata.json").exists());

    // Second pass must be idempotent
    let second = process_inbox_once(&rule, &mut processed).expect("second pass");
    assert!(second.is_empty());
}

#[test]
fn watch_daemon_auto_exports_dropped_book_without_manual_polling() {
    let dir = tempdir().expect("tempdir");
    let inbox = dir.path().join("inbox");
    let outbox = dir.path().join("outbox");
    fs::create_dir_all(&inbox).expect("inbox");

    let rule = WatchRule {
        id: "rule-daemon".into(),
        name: "Daemon Auto-Pack".into(),
        inbox_dir: inbox.clone(),
        outbox_dir: outbox.clone(),
        enabled: true,
        settle_delay_ms: 50,
        metadata_profile: None,
        export_profile: MultiExportProfile {
            name: "M4B Only".into(),
            formats: vec![ExportFormat::M4b],
            zip_split_mp3: false,
            bitrate_kbps: Some(64),
            sidecars: SidecarOptions::default(),
        },
        audio: AudioProcessingOptions::default(),
    };

    let daemon = WatchDaemon::start(vec![rule]).expect("start watch daemon");
    assert!(daemon.status().active);
    assert_eq!(daemon.status().watched_rules, 1);

    // Drop a new audiobook folder into Inbox while daemon is running
    write_wav(&inbox.join("Neuromancer/Chapter 1.wav"), 44_100, 400);

    let expected_m4b = outbox.join("Neuromancer/Neuromancer.m4b");
    let deadline = Instant::now() + Duration::from_secs(6);
    while Instant::now() < deadline {
        if expected_m4b.exists() && !daemon.status().recent_runs.is_empty() {
            break;
        }
        thread::sleep(Duration::from_millis(100));
    }

    assert!(
        expected_m4b.exists(),
        "expected WatchDaemon to auto-export {}",
        expected_m4b.display()
    );
    assert_eq!(daemon.status().recent_runs.len(), 1);
    drop(daemon);
}
