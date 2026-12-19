use std::fs;
use std::path::Path;
use std::process::Command;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{extract_waveform_peaks, resolve_ffmpeg_bin, Chapter, ProdioError, Result};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SilenceSplitConfig {
    /// Amplitude threshold below which a window is treated as silence (0.0..1.0)
    pub silence_amplitude: f32,
    /// Minimum contiguous silence length in milliseconds to trigger a split
    pub min_silence_ms: u64,
    /// Minimum chapter length in milliseconds
    pub min_chapter_ms: u64,
}

impl Default for SilenceSplitConfig {
    fn default() -> Self {
        Self {
            silence_amplitude: 0.02,
            min_silence_ms: 1_500,
            min_chapter_ms: 5_000,
        }
    }
}

pub trait SpeechTranscriber: Send + Sync {
    fn transcribe_window(
        &self,
        audio_path: &Path,
        start_ms: u64,
        duration_ms: u64,
    ) -> Result<String>;
}

/// Local whisper.cpp CLI adapter (`whisper-cli`) that extracts a short 16kHz mono
/// WAV slice with FFmpeg and transcribes only the target window.
pub struct WhisperCliTranscriber {
    pub binary: String,
    pub model_path: Option<String>,
}

impl Default for WhisperCliTranscriber {
    fn default() -> Self {
        Self {
            binary: std::env::var("PRODIO_WHISPER_BIN")
                .unwrap_or_else(|_| "whisper-cli".to_string()),
            model_path: std::env::var("PRODIO_WHISPER_MODEL").ok(),
        }
    }
}

impl SpeechTranscriber for WhisperCliTranscriber {
    fn transcribe_window(
        &self,
        audio_path: &Path,
        start_ms: u64,
        duration_ms: u64,
    ) -> Result<String> {
        let model = self.model_path.as_deref().ok_or_else(|| {
            ProdioError::InvalidProject(
                "PRODIO_WHISPER_MODEL not configured; falling back to silence-only naming"
                    .to_string(),
            )
        })?;

        let tmp_wav = std::env::temp_dir().join(format!("prodio-stt-{}.wav", Uuid::new_v4()));
        let start_s = format!("{:.3}", start_ms as f64 / 1000.0);
        let dur_s = format!("{:.3}", duration_ms.max(1000) as f64 / 1000.0);

        let slice = Command::new(resolve_ffmpeg_bin())
            .args(["-y", "-v", "error", "-ss", &start_s, "-t", &dur_s, "-i"])
            .arg(audio_path)
            .args(["-ar", "16000", "-ac", "1", "-c:a", "pcm_s16le"])
            .arg(&tmp_wav)
            .output()?;
        if !slice.status.success() {
            let _ = fs::remove_file(&tmp_wav);
            return Err(ProdioError::InvalidProject(
                "ffmpeg slice extraction failed for Whisper".to_string(),
            ));
        }

        let out = Command::new(&self.binary)
            .args(["-m", model, "-f"])
            .arg(&tmp_wav)
            .args(["--no-timestamps"])
            .output();
        let _ = fs::remove_file(&tmp_wav);

        let out = out.map_err(|e| {
            ProdioError::InvalidProject(format!(
                "whisper binary '{}' unavailable: {e}",
                self.binary
            ))
        })?;
        if !out.status.success() {
            return Err(ProdioError::InvalidProject(format!(
                "whisper transcription failed: {}",
                String::from_utf8_lossy(&out.stderr)
            )));
        }
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    }
}

fn word_to_number(word: &str) -> Option<&'static str> {
    match word.to_ascii_lowercase().as_str() {
        "one" => Some("1"),
        "two" => Some("2"),
        "three" => Some("3"),
        "four" => Some("4"),
        "five" => Some("5"),
        "six" => Some("6"),
        "seven" => Some("7"),
        "eight" => Some("8"),
        "nine" => Some("9"),
        "ten" => Some("10"),
        "eleven" => Some("11"),
        "twelve" => Some("12"),
        _ => None,
    }
}

pub fn extract_spoken_chapter_title(transcript: &str) -> Option<String> {
    let cleaned = transcript.trim();
    if cleaned.is_empty() {
        return None;
    }
    let lower = cleaned.to_ascii_lowercase();
    for keyword in ["prologue", "epilogue", "introduction"] {
        if lower.starts_with(keyword) {
            let mut chars = keyword.chars();
            if let Some(first) = chars.next() {
                return Some(format!("{}{}", first.to_ascii_uppercase(), chars.as_str()));
            }
        }
    }

    for prefix in ["chapter ", "part "] {
        if let Some(idx) = lower.find(prefix) {
            let rest = cleaned[idx + prefix.len()..].trim();
            let mut tokens = rest.splitn(2, |c: char| c.is_whitespace() || c == ':' || c == '.');
            if let Some(num_tok) = tokens.next() {
                let normalized_num = word_to_number(num_tok).unwrap_or(num_tok);
                let label = if prefix.starts_with("chapter") {
                    "Chapter"
                } else {
                    "Part"
                };
                let remainder = rest[num_tok.len()..]
                    .trim_start_matches([':', '.', '-', ' '])
                    .trim();
                if remainder.is_empty() {
                    return Some(format!("{label} {normalized_num}"));
                } else {
                    return Some(format!("{label} {normalized_num}: {remainder}"));
                }
            }
        }
    }
    None
}

pub fn detect_silence_splits(path: &Path, config: &SilenceSplitConfig) -> Result<(u64, Vec<u64>)> {
    let wf = extract_waveform_peaks(path, 500)?;
    let duration_ms = wf.duration_ms;
    if duration_ms == 0 || wf.peaks.is_empty() {
        return Ok((0, Vec::new()));
    }

    let bucket_ms = (duration_ms as f64 / wf.peaks.len() as f64).max(1.0);
    let mut splits = Vec::new();
    let mut silence_start_idx: Option<usize> = None;
    let mut last_split_ms = 0u64;

    for (idx, &peak) in wf.peaks.iter().enumerate() {
        if peak <= config.silence_amplitude {
            if silence_start_idx.is_none() {
                silence_start_idx = Some(idx);
            }
        } else if let Some(start_idx) = silence_start_idx.take() {
            let silence_len_ms = ((idx - start_idx) as f64 * bucket_ms) as u64;
            let split_ms = (idx as f64 * bucket_ms) as u64;
            if silence_len_ms >= config.min_silence_ms
                && split_ms >= last_split_ms + config.min_chapter_ms
                && duration_ms.saturating_sub(split_ms) >= config.min_chapter_ms
            {
                splits.push(split_ms);
                last_split_ms = split_ms;
            }
        }
    }

    Ok((duration_ms, splits))
}

pub fn auto_split_chapters(
    path: &Path,
    config: &SilenceSplitConfig,
    transcriber: Option<&dyn SpeechTranscriber>,
) -> Result<Vec<Chapter>> {
    let (duration_ms, split_points) = detect_silence_splits(path, config)?;
    let mut boundaries = Vec::with_capacity(split_points.len() + 2);
    boundaries.push(0);
    boundaries.extend(split_points);
    boundaries.push(duration_ms);

    let mut chapters = Vec::new();
    for (idx, win) in boundaries.windows(2).enumerate() {
        let start_ms = win[0];
        let end_ms = win[1];
        let mut title = format!("Chapter {}", idx + 1);
        if let Some(stt) = transcriber {
            if let Ok(transcript) = stt.transcribe_window(path, start_ms, 5_000) {
                if let Some(spoken) = extract_spoken_chapter_title(&transcript) {
                    title = spoken;
                }
            }
        }
        chapters.push(Chapter {
            id: Uuid::new_v4().to_string(),
            title,
            start_ms,
            end_ms,
        });
    }
    Ok(chapters)
}
