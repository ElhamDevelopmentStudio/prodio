use std::fs;
use std::path::Path;

use prodio_core::{
    auto_split_chapters, extract_spoken_chapter_title, Result, SilenceSplitConfig,
    SpeechTranscriber,
};
use tempfile::tempdir;

fn write_segmented_wav(path: &Path, sample_rate: u32, segments: &[(u32, bool)]) {
    let total_ms: u32 = segments.iter().map(|(ms, _)| *ms).sum();
    let num_samples = (sample_rate as u64 * total_ms as u64 / 1000) as usize;
    let data_len = (num_samples * 2) as u32;
    let byte_rate = sample_rate * 2;

    let mut buf = Vec::with_capacity(44 + data_len as usize);
    buf.extend_from_slice(b"RIFF");
    buf.extend_from_slice(&(36 + data_len).to_le_bytes());
    buf.extend_from_slice(b"WAVE");
    buf.extend_from_slice(b"fmt ");
    buf.extend_from_slice(&16u32.to_le_bytes());
    buf.extend_from_slice(&1u16.to_le_bytes());
    buf.extend_from_slice(&1u16.to_le_bytes());
    buf.extend_from_slice(&sample_rate.to_le_bytes());
    buf.extend_from_slice(&byte_rate.to_le_bytes());
    buf.extend_from_slice(&2u16.to_le_bytes());
    buf.extend_from_slice(&16u16.to_le_bytes());
    buf.extend_from_slice(b"data");
    buf.extend_from_slice(&data_len.to_le_bytes());

    for &(ms, loud) in segments {
        let count = (sample_rate as u64 * ms as u64 / 1000) as usize;
        let sample: i16 = if loud { 14_000 } else { 0 };
        for _ in 0..count {
            buf.extend_from_slice(&sample.to_le_bytes());
        }
    }
    fs::write(path, buf).expect("write segmented wav");
}

struct FakeWhisper;

impl SpeechTranscriber for FakeWhisper {
    fn transcribe_window(
        &self,
        _audio_path: &Path,
        start_ms: u64,
        _duration_ms: u64,
    ) -> Result<String> {
        if start_ms == 0 {
            Ok("Prologue".to_string())
        } else {
            Ok("Chapter Four: A Looming Shadow".to_string())
        }
    }
}

#[test]
fn auto_splitter_detects_silence_and_names_chapters_via_whisper_seam() {
    let dir = tempdir().expect("tempdir");
    let wav = dir.path().join("clumped.wav");
    // 600ms speech -> 500ms silence -> 600ms speech
    write_segmented_wav(&wav, 8_000, &[(600, true), (500, false), (600, true)]);

    let cfg = SilenceSplitConfig {
        silence_amplitude: 0.05,
        min_silence_ms: 300,
        min_chapter_ms: 400,
    };

    let chapters = auto_split_chapters(&wav, &cfg, Some(&FakeWhisper)).expect("auto split");
    assert_eq!(chapters.len(), 2);
    assert_eq!(chapters[0].title, "Prologue");
    assert_eq!(chapters[1].title, "Chapter 4: A Looming Shadow");
    assert!(chapters[1].start_ms >= 900 && chapters[1].start_ms <= 1250);
}

#[test]
fn normalizes_spoken_chapter_numbers() {
    assert_eq!(
        extract_spoken_chapter_title("Chapter Four").as_deref(),
        Some("Chapter 4")
    );
    assert_eq!(
        extract_spoken_chapter_title("Part Two: Arrakis").as_deref(),
        Some("Part 2: Arrakis")
    );
}
