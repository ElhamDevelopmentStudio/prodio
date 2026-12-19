use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Instant;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{Chapter, Metadata, ProdioError, Result};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ExportFormat {
    M4b,
    Mp3Single,
    Mp3Split,
    Flac,
    Opus,
    Ogg,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ExportMode {
    LosslessCopy,
    Transcode,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AudioProcessingOptions {
    pub normalize_lufs: Option<f32>,
    pub trim_silence: bool,
    pub voice_preset: Option<String>,
    pub speed_factor: Option<f32>,
}

impl AudioProcessingOptions {
    pub fn has_dsp(&self) -> bool {
        self.normalize_lufs.is_some()
            || self.trim_silence
            || self.voice_preset.is_some()
            || self.speed_factor.is_some_and(|s| (s - 1.0).abs() > 0.001)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ExportRequest {
    pub sources: Vec<PathBuf>,
    pub chapters: Vec<Chapter>,
    pub metadata: Metadata,
    pub format: ExportFormat,
    pub output_path: PathBuf,
    pub audio: AudioProcessingOptions,
    pub bitrate_kbps: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ExportPlan {
    pub mode: ExportMode,
    pub reason: String,
    pub format: ExportFormat,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ExportProgress {
    pub percent: f32,
    pub out_time_ms: u64,
    pub eta_secs: Option<u64>,
    pub stage: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ExportResult {
    pub output_path: PathBuf,
    pub mode: ExportMode,
    pub size_bytes: u64,
}

fn extension_matches_format(path: &Path, format: ExportFormat) -> bool {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase());
    match format {
        ExportFormat::M4b => matches!(ext.as_deref(), Some("m4b" | "m4a")),
        ExportFormat::Mp3Single | ExportFormat::Mp3Split => matches!(ext.as_deref(), Some("mp3")),
        ExportFormat::Flac => matches!(ext.as_deref(), Some("flac")),
        ExportFormat::Opus => matches!(ext.as_deref(), Some("opus")),
        ExportFormat::Ogg => matches!(ext.as_deref(), Some("ogg")),
    }
}

pub fn plan_export(req: &ExportRequest) -> ExportPlan {
    if req.audio.has_dsp() {
        return ExportPlan {
            mode: ExportMode::Transcode,
            reason: "Audio DSP processing enabled (loudness/EQ/trim/speed)".to_string(),
            format: req.format,
        };
    }

    if req.sources.len() == 1 && extension_matches_format(&req.sources[0], req.format) {
        return ExportPlan {
            mode: ExportMode::LosslessCopy,
            reason: "Single matching-codec source with no audio DSP: instant stream copy (-c copy)"
                .to_string(),
            format: req.format,
        };
    }

    ExportPlan {
        mode: ExportMode::Transcode,
        reason: "Transcoding / concatenating sources to target format".to_string(),
        format: req.format,
    }
}

pub fn parse_ffmpeg_progress(
    progress_block: &str,
    total_duration_ms: u64,
    elapsed_secs: f64,
) -> Option<ExportProgress> {
    let mut out_time_us: Option<u64> = None;
    let mut finished = false;

    for line in progress_block.lines() {
        if let Some(val) = line.strip_prefix("out_time_us=") {
            if let Ok(us) = val.trim().parse::<u64>() {
                out_time_us = Some(us);
            }
        } else if line.trim() == "progress=end" {
            finished = true;
        }
    }

    let out_time_ms = out_time_us.map(|us| us / 1000).unwrap_or(0);
    if !finished && out_time_us.is_none() {
        return None;
    }

    let percent = if finished {
        100.0
    } else if total_duration_ms > 0 {
        ((out_time_ms as f64 / total_duration_ms as f64) * 100.0).clamp(0.0, 99.9) as f32
    } else {
        0.0
    };

    let eta_secs = if finished {
        Some(0)
    } else if percent > 0.5 && elapsed_secs > 0.0 {
        let total_est = elapsed_secs / (percent as f64 / 100.0);
        Some((total_est - elapsed_secs).max(0.0).round() as u64)
    } else {
        None
    };

    Some(ExportProgress {
        percent,
        out_time_ms,
        eta_secs,
        stage: if finished {
            "completed".to_string()
        } else {
            "encoding".to_string()
        },
    })
}

fn escape_ffmeta(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('=', "\\=")
        .replace(';', "\\;")
        .replace('#', "\\#")
        .replace('\n', "\\\n")
}

pub fn build_ffmetadata(metadata: &Metadata, chapters: &[Chapter]) -> String {
    let mut out = String::from(";FFMETADATA1\n");
    if let Some(t) = &metadata.title {
        out.push_str(&format!("title={}\n", escape_ffmeta(t)));
    }
    if let Some(a) = &metadata.author {
        out.push_str(&format!("artist={}\n", escape_ffmeta(a)));
    }
    if let Some(n) = &metadata.narrator {
        out.push_str(&format!("composer={}\n", escape_ffmeta(n)));
    }
    if let Some(s) = &metadata.series {
        out.push_str(&format!("album={}\n", escape_ffmeta(s)));
    }
    if let Some(y) = metadata.year {
        out.push_str(&format!("date={y}\n"));
    }
    if let Some(p) = &metadata.publisher {
        out.push_str(&format!("publisher={}\n", escape_ffmeta(p)));
    }
    if let Some(b) = &metadata.blurb {
        out.push_str(&format!("comment={}\n", escape_ffmeta(b)));
    }

    for ch in chapters {
        out.push_str("\n[CHAPTER]\nTIMEBASE=1/1000\n");
        out.push_str(&format!("START={}\n", ch.start_ms));
        out.push_str(&format!("END={}\n", ch.end_ms));
        out.push_str(&format!("title={}\n", escape_ffmeta(&ch.title)));
    }
    out
}

pub fn resolve_ffmpeg_bin() -> String {
    std::env::var("PRODIO_FFMPEG_BIN").unwrap_or_else(|_| "ffmpeg".to_string())
}

pub fn export_m4b<F>(req: &ExportRequest, mut on_progress: F) -> Result<ExportResult>
where
    F: FnMut(ExportProgress),
{
    if req.sources.is_empty() {
        return Err(ProdioError::InvalidProject(
            "Cannot export with zero source files".to_string(),
        ));
    }
    if let Some(parent) = req.output_path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }

    let plan = plan_export(req);
    let tmp_dir = std::env::temp_dir().join(format!("prodio-export-{}", Uuid::new_v4()));
    fs::create_dir_all(&tmp_dir)?;

    let meta_path = tmp_dir.join("ffmetadata.txt");
    fs::write(&meta_path, build_ffmetadata(&req.metadata, &req.chapters))?;

    let total_duration_ms = req.chapters.last().map(|c| c.end_ms).unwrap_or(0);
    let mut cmd = Command::new(resolve_ffmpeg_bin());
    cmd.arg("-y").arg("-v").arg("error");

    if req.sources.len() == 1 {
        cmd.arg("-i").arg(&req.sources[0]);
    } else {
        let concat_path = tmp_dir.join("concat.txt");
        let mut list = String::new();
        for src in &req.sources {
            let escaped = src.to_string_lossy().replace('\'', "'\\''");
            list.push_str(&format!("file '{escaped}'\n"));
        }
        fs::write(&concat_path, list)?;
        cmd.args(["-f", "concat", "-safe", "0", "-i"])
            .arg(&concat_path);
    }

    cmd.arg("-i").arg(&meta_path);
    cmd.args(["-map", "0:a", "-map_metadata", "1", "-map_chapters", "1"]);

    match plan.mode {
        ExportMode::LosslessCopy => {
            cmd.args(["-c:a", "copy"]);
        }
        ExportMode::Transcode => {
            let bitrate = format!("{}k", req.bitrate_kbps.unwrap_or(96));
            cmd.args(["-c:a", "aac", "-b:a", &bitrate]);
        }
    }

    cmd.args([
        "-f",
        "mp4",
        "-movflags",
        "+faststart",
        "-progress",
        "pipe:1",
    ])
    .arg(&req.output_path)
    .stdout(Stdio::piped())
    .stderr(Stdio::piped());

    let started = Instant::now();
    let mut child = cmd
        .spawn()
        .map_err(|e| ProdioError::InvalidProject(format!("Failed to spawn ffmpeg sidecar: {e}")))?;

    if let Some(stdout) = child.stdout.take() {
        let reader = BufReader::new(stdout);
        let mut block = String::new();
        for line in reader.lines().map_while(std::result::Result::ok) {
            block.push_str(&line);
            block.push('\n');
            if line.starts_with("progress=") {
                if let Some(p) = parse_ffmpeg_progress(
                    &block,
                    total_duration_ms,
                    started.elapsed().as_secs_f64(),
                ) {
                    on_progress(p);
                }
                block.clear();
            }
        }
    }

    let output = child.wait_with_output()?;
    let _ = fs::remove_dir_all(&tmp_dir);

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(ProdioError::InvalidProject(format!(
            "ffmpeg export failed: {stderr}"
        )));
    }

    let size_bytes = fs::metadata(&req.output_path)?.len();
    Ok(ExportResult {
        output_path: req.output_path.clone(),
        mode: plan.mode,
        size_bytes,
    })
}
