use std::fs;
use std::path::Path;

use prodio_core::{
    extract_waveform_peaks, merge_chapters, move_chapter_boundary, rename_chapter,
    split_chapter_at, Chapter,
};
use tempfile::tempdir;

fn write_tone_wav(path: &Path, sample_rate: u32, duration_ms: u32) {
    let channels: u16 = 1;
    let bits_per_sample: u16 = 16;
    let num_samples = (sample_rate as u64 * duration_ms as u64 / 1000) as usize;
    let data_len = (num_samples * 2) as u32;
    let byte_rate = sample_rate * 2;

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
    buf.extend_from_slice(&2u16.to_le_bytes());
    buf.extend_from_slice(&bits_per_sample.to_le_bytes());
    buf.extend_from_slice(b"data");
    buf.extend_from_slice(&data_len.to_le_bytes());

    for i in 0..num_samples {
        let val: i16 = if i < num_samples / 2 { 16000 } else { 0 };
        buf.extend_from_slice(&val.to_le_bytes());
    }
    fs::write(path, buf).expect("write tone wav");
}

#[test]
fn extracts_waveform_peaks_showing_loud_first_half_and_silent_second_half() {
    let dir = tempdir().expect("tempdir");
    let wav = dir.path().join("half_tone.wav");
    write_tone_wav(&wav, 16_000, 1_000);

    let wf = extract_waveform_peaks(&wav, 20).expect("extract peaks");
    assert_eq!(wf.peaks.len(), 20);
    assert!(wf.duration_ms >= 950);
    assert!(wf.peaks[2] > 0.4, "first half should have strong peak");
    assert!(wf.peaks[18] < 0.05, "second half should be near silent");
}

#[test]
fn chapter_timeline_split_move_rename_and_merge_preserve_contiguity() {
    let initial = vec![Chapter {
        id: "c1".into(),
        title: "Full Book".into(),
        start_ms: 0,
        end_ms: 60_000,
    }];

    let split = split_chapter_at(&initial, 20_000, "Chapter 2").expect("split");
    assert_eq!(split.len(), 2);
    assert_eq!(split[0].end_ms, 20_000);
    assert_eq!(split[1].start_ms, 20_000);

    let moved = move_chapter_boundary(&split, 1, 25_000).expect("move");
    assert_eq!(moved[0].end_ms, 25_000);
    assert_eq!(moved[1].start_ms, 25_000);

    let renamed = rename_chapter(&moved, 1, "Chapter 2: Arrakis").expect("rename");
    assert_eq!(renamed[1].title, "Chapter 2: Arrakis");

    let merged = merge_chapters(&renamed, 0).expect("merge");
    assert_eq!(merged.len(), 1);
    assert_eq!(merged[0].end_ms, 60_000);
}
