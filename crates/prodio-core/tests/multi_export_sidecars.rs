use std::fs;
use std::path::Path;

use prodio_core::{
    export_multi, AudioProcessingOptions, Chapter, ExportFormat, Metadata, MultiExportProfile,
    MultiExportRequest, SidecarOptions,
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
fn simultaneous_multi_export_produces_all_formats_and_sidecars() {
    let dir = tempdir().expect("tempdir");
    let ch1 = dir.path().join("ch1.wav");
    let ch2 = dir.path().join("ch2.wav");
    write_wav(&ch1, 44_100, 400);
    write_wav(&ch2, 44_100, 400);

    let out_dir = dir.path().join("out");
    let req = MultiExportRequest {
        base_name: "Dune".to_string(),
        sources: vec![ch1, ch2],
        chapters: vec![
            Chapter {
                id: "1".into(),
                title: "Prologue".into(),
                start_ms: 0,
                end_ms: 400,
            },
            Chapter {
                id: "2".into(),
                title: "Arrakis".into(),
                start_ms: 400,
                end_ms: 800,
            },
        ],
        metadata: Metadata {
            title: Some("Dune".into()),
            author: Some("Frank Herbert".into()),
            ..Default::default()
        },
        audio: AudioProcessingOptions::default(),
        cover_bytes: Some(vec![0xFF, 0xD8, 0xFF, 0xD9]),
        output_dir: out_dir.clone(),
        profile: MultiExportProfile {
            name: "Archival + Web".into(),
            formats: vec![
                ExportFormat::M4b,
                ExportFormat::Mp3Single,
                ExportFormat::Mp3Split,
                ExportFormat::Flac,
                ExportFormat::Opus,
                ExportFormat::Ogg,
            ],
            zip_split_mp3: true,
            bitrate_kbps: Some(64),
            sidecars: SidecarOptions {
                chapters_txt: true,
                cue_sheet: true,
                metadata_json: true,
                cover_jpg: true,
            },
        },
    };

    let report = export_multi(&req).expect("multi export");
    assert!(out_dir.join("Dune.m4b").exists());
    assert!(out_dir.join("Dune.mp3").exists());
    assert!(out_dir.join("Dune.flac").exists());
    assert!(out_dir.join("Dune.opus").exists());
    assert!(out_dir.join("Dune.ogg").exists());
    assert!(out_dir.join("chapters/001 - Prologue.mp3").exists());
    assert!(out_dir.join("chapters/002 - Arrakis.mp3").exists());
    assert!(out_dir.join("Dune-mp3-chapters.zip").exists());
    assert!(out_dir.join("chapters.txt").exists());
    assert!(out_dir.join("Dune.cue").exists());
    assert!(out_dir.join("metadata.json").exists());
    assert!(out_dir.join("cover.jpg").exists());
    assert!(report.artifacts.len() >= 10);
}
