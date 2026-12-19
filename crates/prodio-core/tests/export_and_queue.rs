use std::fs;
use std::path::{Path, PathBuf};

use prodio_core::{
    build_ffmetadata, export_m4b, export_multi_with_progress, parse_ffmpeg_progress, plan_export,
    resolve_ffmpeg_in_dir, AudioProcessingOptions, BatchQueue, Chapter, ExportFormat, ExportMode,
    ExportRequest, JobState, Metadata, MultiExportProfile, MultiExportRequest, SidecarOptions,
};
use tempfile::tempdir;

fn write_wav(path: &Path, sample_rate: u32, duration_ms: u32) {
    let channels: u16 = 1;
    let bits_per_sample: u16 = 16;
    let num_samples = (sample_rate as u64 * duration_ms as u64 / 1000) as usize;
    let data_len = (num_samples * (bits_per_sample as usize / 8)) as u32;
    let byte_rate = sample_rate * channels as u32 * (bits_per_sample as u32 / 8);
    let block_align = channels * (bits_per_sample / 8);

    let mut buf = Vec::with_capacity(44 + data_len as usize);
    buf.extend_from_slice(b"RIFF");
    buf.extend_from_slice(&(36 + data_len).to_le_bytes());
    buf.extend_from_slice(b"WAVE");
    buf.extend_from_slice(b"fmt ");
    buf.extend_from_slice(&16u32.to_le_bytes());
    buf.extend_from_slice(&1u16.to_le_bytes());
    buf.extend_from_slice(&channels.to_le_bytes());
    buf.extend_from_slice(&sample_rate.to_le_bytes());
    buf.extend_from_slice(&byte_rate.to_le_bytes());
    buf.extend_from_slice(&block_align.to_le_bytes());
    buf.extend_from_slice(&bits_per_sample.to_le_bytes());
    buf.extend_from_slice(b"data");
    buf.extend_from_slice(&data_len.to_le_bytes());
    buf.resize(44 + data_len as usize, 0);
    fs::write(path, buf).expect("write wav");
}

#[test]
fn export_planner_detects_lossless_copy_vs_transcode() {
    let lossless_req = ExportRequest {
        sources: vec![PathBuf::from("/books/dune.m4b")],
        chapters: vec![],
        metadata: Metadata::default(),
        format: ExportFormat::M4b,
        output_path: PathBuf::from("/out/dune.m4b"),
        audio: AudioProcessingOptions::default(),
        bitrate_kbps: None,
    };
    assert_eq!(plan_export(&lossless_req).mode, ExportMode::LosslessCopy);

    let dsp_req = ExportRequest {
        audio: AudioProcessingOptions {
            normalize_lufs: Some(-16.0),
            ..Default::default()
        },
        ..lossless_req
    };
    assert_eq!(plan_export(&dsp_req).mode, ExportMode::Transcode);
}

#[test]
fn parses_ffmpeg_progress_block_into_percent_and_eta() {
    let block = "out_time_us=5000000\nprogress=continue\n";
    let p = parse_ffmpeg_progress(block, 10_000, 2.0).expect("progress");
    assert!((p.percent - 50.0).abs() < 0.1);
    assert_eq!(p.out_time_ms, 5_000);
    assert_eq!(p.eta_secs, Some(2));
}

#[test]
fn exports_real_chapterized_m4b_from_synthetic_wavs() {
    let dir = tempdir().expect("tempdir");
    let ch1 = dir.path().join("ch1.wav");
    let ch2 = dir.path().join("ch2.wav");
    write_wav(&ch1, 44_100, 500);
    write_wav(&ch2, 44_100, 500);

    let out_m4b = dir.path().join("book.m4b");
    let req = ExportRequest {
        sources: vec![ch1, ch2],
        chapters: vec![
            Chapter {
                id: "1".into(),
                title: "Chapter 1".into(),
                start_ms: 0,
                end_ms: 500,
            },
            Chapter {
                id: "2".into(),
                title: "Chapter 2".into(),
                start_ms: 500,
                end_ms: 1000,
            },
        ],
        metadata: Metadata {
            title: Some("Test Book".into()),
            author: Some("Prodio Author".into()),
            ..Default::default()
        },
        format: ExportFormat::M4b,
        output_path: out_m4b.clone(),
        audio: AudioProcessingOptions::default(),
        bitrate_kbps: Some(64),
    };

    let ffmeta = build_ffmetadata(&req.metadata, &req.chapters);
    assert!(ffmeta.contains("[CHAPTER]"));
    assert!(ffmeta.contains("title=Chapter 2"));

    let mut progress_updates = Vec::new();
    let result = export_m4b(&req, |p| progress_updates.push(p)).expect("export m4b");
    assert!(out_m4b.exists());
    assert!(result.size_bytes > 100);
    assert_eq!(result.mode, ExportMode::Transcode);
}

#[test]
fn batch_queue_tracks_threads_pause_resume_and_cancel() {
    let queue = BatchQueue::new(4);
    assert_eq!(queue.max_threads(), 4);
    queue.set_max_threads(2);
    assert_eq!(queue.max_threads(), 2);

    let id = queue.enqueue("Dune -> M4B");
    queue.pause();
    assert!(queue.is_paused());
    queue.resume();
    assert!(!queue.is_paused());

    assert!(queue.cancel(&id));
    let jobs = queue.list_jobs();
    assert_eq!(jobs[0].state, JobState::Cancelled);
}

#[test]
fn resolves_bundled_ffmpeg_sidecar_adjacent_to_executable() {
    let dir = tempdir().expect("tempdir");
    let sidecar = dir.path().join("ffmpeg-aarch64-apple-darwin");
    fs::write(&sidecar, b"stub").expect("write sidecar");

    let found = resolve_ffmpeg_in_dir(dir.path()).expect("should find triple sidecar");
    assert_eq!(found, sidecar);
}

#[test]
fn export_multi_with_progress_streams_updates_and_queue_tracks_output_dir() {
    let dir = tempdir().unwrap();
    let wav = dir.path().join("ch1.wav");
    write_wav(&wav, 22_050, 1200);
    let out_dir = dir.path().join("out");

    let queue = BatchQueue::new(2);
    let job_id = queue.enqueue("Progress Test");
    queue.set_output_dir(&job_id, out_dir.display().to_string());

    let mut progress_events = Vec::new();
    let req = MultiExportRequest {
        base_name: "progress_test".into(),
        sources: vec![wav],
        chapters: vec![Chapter {
            id: "ch1".into(),
            title: "Chapter 1".into(),
            start_ms: 0,
            end_ms: 1200,
        }],
        metadata: Metadata {
            title: Some("Progress Test".into()),
            ..Metadata::default()
        },
        audio: AudioProcessingOptions::default(),
        cover_bytes: None,
        output_dir: out_dir.clone(),
        profile: MultiExportProfile {
            name: "M4B Only".into(),
            formats: vec![ExportFormat::M4b],
            zip_split_mp3: false,
            bitrate_kbps: None,
            sidecars: SidecarOptions::default(),
        },
    };

    let result = export_multi_with_progress(&req, |progress| {
        queue.update_job(&job_id, JobState::Running, progress.clone(), None);
        progress_events.push(progress);
    })
    .expect("export with progress");

    assert!(!result.artifacts.is_empty());
    assert!(
        progress_events.iter().any(|p| p.percent >= 100.0),
        "expected progress callback to reach 100%: {:?}",
        progress_events
    );
    let jobs = queue.list_jobs();
    assert_eq!(
        jobs[0].output_dir.as_deref(),
        Some(out_dir.to_string_lossy().as_ref())
    );
}
