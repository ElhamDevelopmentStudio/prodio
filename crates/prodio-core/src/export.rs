use std::fs::{self, File};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Instant;

use serde::{Deserialize, Serialize};
use uuid::Uuid;
use zip::write::SimpleFileOptions;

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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FfmpegResolution {
    pub path: String,
    pub source: String,
}

pub fn resolve_ffmpeg_in_dir(exe_dir: &Path) -> Option<PathBuf> {
    let candidates = [
        exe_dir.join("ffmpeg"),
        exe_dir.join("ffmpeg.exe"),
        exe_dir.join("binaries/ffmpeg"),
        exe_dir.join("../Resources/binaries/ffmpeg"),
    ];
    for c in candidates {
        if c.is_file() {
            return Some(c);
        }
    }
    if let Ok(entries) = fs::read_dir(exe_dir) {
        for entry in entries.flatten() {
            let name = entry.file_name();
            let s = name.to_string_lossy();
            if s.starts_with("ffmpeg-") && entry.path().is_file() {
                return Some(entry.path());
            }
        }
    }
    None
}

pub fn resolve_ffmpeg_details() -> FfmpegResolution {
    if let Ok(env_bin) = std::env::var("PRODIO_FFMPEG_BIN") {
        if !env_bin.trim().is_empty() {
            return FfmpegResolution {
                path: env_bin,
                source: "env".to_string(),
            };
        }
    }

    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            if let Some(sidecar) = resolve_ffmpeg_in_dir(dir) {
                return FfmpegResolution {
                    path: sidecar.to_string_lossy().to_string(),
                    source: "bundledSidecar".to_string(),
                };
            }
        }
    }

    FfmpegResolution {
        path: "ffmpeg".to_string(),
        source: "systemPath".to_string(),
    }
}

pub fn resolve_ffmpeg_bin() -> String {
    resolve_ffmpeg_details().path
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
            if let Some(fg) = crate::build_audio_filtergraph(&req.audio) {
                cmd.args(["-af", &fg]);
            }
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

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SidecarOptions {
    pub chapters_txt: bool,
    pub cue_sheet: bool,
    pub metadata_json: bool,
    pub cover_jpg: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MultiExportProfile {
    pub name: String,
    pub formats: Vec<ExportFormat>,
    pub zip_split_mp3: bool,
    pub bitrate_kbps: Option<u32>,
    pub sidecars: SidecarOptions,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MultiExportRequest {
    pub base_name: String,
    pub sources: Vec<PathBuf>,
    pub chapters: Vec<Chapter>,
    pub metadata: Metadata,
    pub audio: AudioProcessingOptions,
    pub cover_bytes: Option<Vec<u8>>,
    pub output_dir: PathBuf,
    pub profile: MultiExportProfile,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MultiExportReport {
    pub output_dir: PathBuf,
    pub artifacts: Vec<PathBuf>,
}

fn sanitize_filename(name: &str) -> String {
    name.chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            _ => c,
        })
        .collect::<String>()
        .trim()
        .to_string()
}

fn format_hms_ms(ms: u64) -> String {
    let total_secs = ms / 1000;
    let rem_ms = ms % 1000;
    let h = total_secs / 3600;
    let m = (total_secs % 3600) / 60;
    let s = total_secs % 60;
    format!("{h:02}:{m:02}:{s:02}.{rem_ms:03}")
}

fn format_cue_time(ms: u64) -> String {
    let total_secs = ms / 1000;
    let mins = total_secs / 60;
    let secs = total_secs % 60;
    let frames = ((ms % 1000) * 75) / 1000;
    format!("{mins:02}:{secs:02}:{frames:02}")
}

fn run_ffmpeg_encode(
    sources: &[PathBuf],
    meta_path: &Path,
    output_path: &Path,
    codec_args: &[&str],
) -> Result<()> {
    let tmp_dir = std::env::temp_dir().join(format!("prodio-enc-{}", Uuid::new_v4()));
    fs::create_dir_all(&tmp_dir)?;

    let mut cmd = Command::new(resolve_ffmpeg_bin());
    cmd.arg("-y").arg("-v").arg("error");
    if sources.len() == 1 {
        cmd.arg("-i").arg(&sources[0]);
    } else {
        let concat_path = tmp_dir.join("concat.txt");
        let mut list = String::new();
        for src in sources {
            let escaped = src.to_string_lossy().replace('\'', "'\\''");
            list.push_str(&format!("file '{escaped}'\n"));
        }
        fs::write(&concat_path, list)?;
        cmd.args(["-f", "concat", "-safe", "0", "-i"])
            .arg(&concat_path);
    }

    cmd.arg("-i")
        .arg(meta_path)
        .args(["-map", "0:a", "-map_metadata", "1", "-map_chapters", "1"])
        .args(codec_args)
        .arg(output_path);

    let out = cmd.output()?;
    let _ = fs::remove_dir_all(&tmp_dir);
    if !out.status.success() {
        return Err(ProdioError::InvalidProject(format!(
            "ffmpeg encode failed for {}: {}",
            output_path.display(),
            String::from_utf8_lossy(&out.stderr)
        )));
    }
    Ok(())
}

pub fn export_multi(req: &MultiExportRequest) -> Result<MultiExportReport> {
    export_multi_with_progress(req, |_| {})
}

pub fn export_multi_with_progress<F>(
    req: &MultiExportRequest,
    mut on_progress: F,
) -> Result<MultiExportReport>
where
    F: FnMut(ExportProgress),
{
    if req.sources.is_empty() {
        return Err(ProdioError::InvalidProject(
            "Cannot multi-export with zero source files".to_string(),
        ));
    }
    fs::create_dir_all(&req.output_dir)?;

    let tmp_dir = std::env::temp_dir().join(format!("prodio-multi-{}", Uuid::new_v4()));
    fs::create_dir_all(&tmp_dir)?;
    let meta_path = tmp_dir.join("ffmetadata.txt");
    fs::write(&meta_path, build_ffmetadata(&req.metadata, &req.chapters))?;

    let base = sanitize_filename(&req.base_name);
    let bitrate = format!("{}k", req.profile.bitrate_kbps.unwrap_or(96));
    let mut artifacts = Vec::new();
    let total_steps = req.profile.formats.len().max(1) as f32;

    for (step_idx, &fmt) in req.profile.formats.iter().enumerate() {
        let step_base = (step_idx as f32 / total_steps) * 95.0;
        let step_span = 95.0 / total_steps;
        on_progress(ExportProgress {
            percent: step_base,
            out_time_ms: 0,
            eta_secs: None,
            stage: format!("encoding {:?}", fmt),
        });
        match fmt {
            ExportFormat::M4b => {
                let out = req.output_dir.join(format!("{base}.m4b"));
                let single = ExportRequest {
                    sources: req.sources.clone(),
                    chapters: req.chapters.clone(),
                    metadata: req.metadata.clone(),
                    format: ExportFormat::M4b,
                    output_path: out.clone(),
                    audio: req.audio.clone(),
                    bitrate_kbps: req.profile.bitrate_kbps,
                };
                export_m4b(&single, |p| {
                    on_progress(ExportProgress {
                        percent: (step_base + (p.percent / 100.0) * step_span).min(99.0),
                        out_time_ms: p.out_time_ms,
                        eta_secs: p.eta_secs,
                        stage: p.stage,
                    });
                })?;
                artifacts.push(out);
            }
            ExportFormat::Mp3Single => {
                let out = req.output_dir.join(format!("{base}.mp3"));
                run_ffmpeg_encode(
                    &req.sources,
                    &meta_path,
                    &out,
                    &[
                        "-c:a",
                        "libmp3lame",
                        "-b:a",
                        &bitrate,
                        "-id3v2_version",
                        "3",
                    ],
                )?;
                artifacts.push(out);
            }
            ExportFormat::Mp3Split => {
                let master_mp3 = tmp_dir.join("master.mp3");
                run_ffmpeg_encode(
                    &req.sources,
                    &meta_path,
                    &master_mp3,
                    &[
                        "-c:a",
                        "libmp3lame",
                        "-b:a",
                        &bitrate,
                        "-id3v2_version",
                        "3",
                    ],
                )?;
                let chapters_dir = req.output_dir.join("chapters");
                fs::create_dir_all(&chapters_dir)?;
                let mut split_files = Vec::new();
                for (idx, ch) in req.chapters.iter().enumerate() {
                    let filename = format!("{:03} - {}.mp3", idx + 1, sanitize_filename(&ch.title));
                    let ch_path = chapters_dir.join(&filename);
                    let start = format!("{:.3}", ch.start_ms as f64 / 1000.0);
                    let duration = format!(
                        "{:.3}",
                        ch.end_ms.saturating_sub(ch.start_ms).max(100) as f64 / 1000.0
                    );
                    let out = Command::new(resolve_ffmpeg_bin())
                        .args(["-y", "-v", "error", "-ss", &start, "-t", &duration, "-i"])
                        .arg(&master_mp3)
                        .args(["-c:a", "copy", "-metadata", &format!("title={}", ch.title)])
                        .arg(&ch_path)
                        .output()?;
                    if !out.status.success() {
                        return Err(ProdioError::InvalidProject(format!(
                            "mp3 split failed: {}",
                            String::from_utf8_lossy(&out.stderr)
                        )));
                    }
                    split_files.push((filename, ch_path.clone()));
                    artifacts.push(ch_path);
                }

                if req.profile.zip_split_mp3 && !split_files.is_empty() {
                    let zip_path = req.output_dir.join(format!("{base}-mp3-chapters.zip"));
                    let zip_file = File::create(&zip_path)?;
                    let mut zw = zip::ZipWriter::new(zip_file);
                    for (name, path) in &split_files {
                        zw.start_file(name, SimpleFileOptions::default())
                            .map_err(|e| {
                                ProdioError::InvalidProject(format!("zip write error: {e}"))
                            })?;
                        let bytes = fs::read(path)?;
                        zw.write_all(&bytes)?;
                    }
                    zw.finish().map_err(|e| {
                        ProdioError::InvalidProject(format!("zip finish error: {e}"))
                    })?;
                    artifacts.push(zip_path);
                }
            }
            ExportFormat::Flac => {
                let out = req.output_dir.join(format!("{base}.flac"));
                run_ffmpeg_encode(&req.sources, &meta_path, &out, &["-c:a", "flac"])?;
                artifacts.push(out);
            }
            ExportFormat::Opus => {
                let out = req.output_dir.join(format!("{base}.opus"));
                run_ffmpeg_encode(
                    &req.sources,
                    &meta_path,
                    &out,
                    &["-c:a", "libopus", "-b:a", &bitrate],
                )?;
                artifacts.push(out);
            }
            ExportFormat::Ogg => {
                let out = req.output_dir.join(format!("{base}.ogg"));
                run_ffmpeg_encode(
                    &req.sources,
                    &meta_path,
                    &out,
                    &["-c:a", "libopus", "-b:a", &bitrate],
                )?;
                artifacts.push(out);
            }
        }
    }

    // Sidecars
    if req.profile.sidecars.chapters_txt {
        let p = req.output_dir.join("chapters.txt");
        let mut txt = String::new();
        for ch in &req.chapters {
            txt.push_str(&format!("{} {}\n", format_hms_ms(ch.start_ms), ch.title));
        }
        fs::write(&p, txt)?;
        artifacts.push(p);
    }

    if req.profile.sidecars.cue_sheet {
        let p = req.output_dir.join(format!("{base}.cue"));
        let title = req.metadata.title.as_deref().unwrap_or(&req.base_name);
        let performer = req.metadata.author.as_deref().unwrap_or("Unknown");
        let mut cue =
            format!("PERFORMER \"{performer}\"\nTITLE \"{title}\"\nFILE \"{base}.m4b\" MP4\n");
        for (i, ch) in req.chapters.iter().enumerate() {
            cue.push_str(&format!(
                "  TRACK {:02} AUDIO\n    TITLE \"{}\"\n    INDEX 01 {}\n",
                i + 1,
                ch.title,
                format_cue_time(ch.start_ms)
            ));
        }
        fs::write(&p, cue)?;
        artifacts.push(p);
    }

    if req.profile.sidecars.metadata_json {
        let p = req.output_dir.join("metadata.json");
        let payload = serde_json::json!({
            "metadata": req.metadata,
            "chapters": req.chapters,
        });
        fs::write(&p, serde_json::to_string_pretty(&payload)?)?;
        artifacts.push(p);
    }

    if req.profile.sidecars.cover_jpg {
        if let Some(bytes) = &req.cover_bytes {
            let p = req.output_dir.join("cover.jpg");
            fs::write(&p, bytes)?;
            artifacts.push(p);
        }
    }

    let _ = fs::remove_dir_all(&tmp_dir);
    on_progress(ExportProgress {
        percent: 100.0,
        out_time_ms: req.chapters.last().map(|c| c.end_ms).unwrap_or(0),
        eta_secs: Some(0),
        stage: "completed".to_string(),
    });
    Ok(MultiExportReport {
        output_dir: req.output_dir.clone(),
        artifacts,
    })
}
