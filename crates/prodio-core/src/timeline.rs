use std::fs::File;
use std::path::Path;

use serde::{Deserialize, Serialize};
use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::DecoderOptions;
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;
use uuid::Uuid;

use crate::{Chapter, ProdioError, Result};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WaveformPeaks {
    pub duration_ms: u64,
    pub sample_rate: u32,
    pub peaks: Vec<f32>,
}

pub fn extract_waveform_peaks(path: &Path, bucket_count: usize) -> Result<WaveformPeaks> {
    let bucket_count = bucket_count.clamp(8, 4096);
    let file = File::open(path)?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }

    let mut probed = symphonia::default::get_probe()
        .format(
            &hint,
            mss,
            &FormatOptions::default(),
            &MetadataOptions::default(),
        )
        .map_err(|e| ProdioError::InvalidProject(format!("probe waveform failed: {e}")))?;

    let track = probed
        .format
        .default_track()
        .ok_or_else(|| ProdioError::InvalidProject("no audio track found".to_string()))?;
    let track_id = track.id;
    let sample_rate = track.codec_params.sample_rate.unwrap_or(44_100);
    let mut decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .map_err(|e| ProdioError::InvalidProject(format!("decoder init failed: {e}")))?;

    let mut all_samples: Vec<f32> = Vec::new();
    let mut total_frames = 0u64;

    loop {
        let packet = match probed.format.next_packet() {
            Ok(p) => p,
            Err(SymphoniaError::IoError(_)) => break,
            Err(SymphoniaError::ResetRequired) => continue,
            Err(e) => {
                return Err(ProdioError::InvalidProject(format!(
                    "packet decode error: {e}"
                )));
            }
        };
        if packet.track_id() != track_id {
            continue;
        }
        if let Ok(decoded) = decoder.decode(&packet) {
            let spec = *decoded.spec();
            let channels = spec.channels.count().max(1);
            let mut sbuf = SampleBuffer::<f32>::new(decoded.capacity() as u64, spec);
            sbuf.copy_interleaved_ref(decoded);
            let samples = sbuf.samples();
            total_frames += (samples.len() / channels) as u64;
            for frame in samples.chunks(channels) {
                let peak = frame.iter().map(|s| s.abs()).fold(0.0f32, f32::max);
                all_samples.push(peak);
            }
        }
    }

    let duration_ms = if sample_rate > 0 {
        (total_frames * 1000) / sample_rate as u64
    } else {
        0
    };

    let mut peaks = vec![0.0f32; bucket_count];
    if !all_samples.is_empty() {
        let chunk_size = (all_samples.len() as f64 / bucket_count as f64).max(1.0);
        for (i, slot) in peaks.iter_mut().enumerate() {
            let start = (i as f64 * chunk_size) as usize;
            let end = (((i + 1) as f64 * chunk_size) as usize).min(all_samples.len());
            if start < end {
                *slot = all_samples[start..end]
                    .iter()
                    .copied()
                    .fold(0.0f32, f32::max)
                    .clamp(0.0, 1.0);
            }
        }
    }

    Ok(WaveformPeaks {
        duration_ms,
        sample_rate,
        peaks,
    })
}

pub fn split_chapter_at(
    chapters: &[Chapter],
    split_ms: u64,
    new_title: impl Into<String>,
) -> Result<Vec<Chapter>> {
    let mut out = Vec::with_capacity(chapters.len() + 1);
    let mut did_split = false;
    let title = new_title.into();

    for ch in chapters {
        if !did_split && split_ms > ch.start_ms && split_ms < ch.end_ms {
            out.push(Chapter {
                id: ch.id.clone(),
                title: ch.title.clone(),
                start_ms: ch.start_ms,
                end_ms: split_ms,
            });
            out.push(Chapter {
                id: Uuid::new_v4().to_string(),
                title: title.clone(),
                start_ms: split_ms,
                end_ms: ch.end_ms,
            });
            did_split = true;
        } else {
            out.push(ch.clone());
        }
    }

    if !did_split {
        return Err(ProdioError::InvalidProject(format!(
            "split timestamp {split_ms}ms does not fall inside any chapter"
        )));
    }
    Ok(out)
}

pub fn move_chapter_boundary(
    chapters: &[Chapter],
    index: usize,
    new_start_ms: u64,
) -> Result<Vec<Chapter>> {
    if index == 0 || index >= chapters.len() {
        return Err(ProdioError::InvalidProject(
            "cannot move boundary of first or out-of-range chapter".to_string(),
        ));
    }
    let prev = &chapters[index - 1];
    let curr = &chapters[index];
    if new_start_ms <= prev.start_ms || new_start_ms >= curr.end_ms {
        return Err(ProdioError::InvalidProject(
            "new boundary crosses neighboring chapter".to_string(),
        ));
    }
    let mut out = chapters.to_vec();
    out[index - 1].end_ms = new_start_ms;
    out[index].start_ms = new_start_ms;
    Ok(out)
}

pub fn merge_chapters(chapters: &[Chapter], index: usize) -> Result<Vec<Chapter>> {
    if index + 1 >= chapters.len() {
        return Err(ProdioError::InvalidProject(
            "no following chapter to merge with".to_string(),
        ));
    }
    let mut out = chapters.to_vec();
    let next_end = out[index + 1].end_ms;
    out[index].end_ms = next_end;
    out.remove(index + 1);
    Ok(out)
}

pub fn rename_chapter(
    chapters: &[Chapter],
    index: usize,
    title: impl Into<String>,
) -> Result<Vec<Chapter>> {
    if index >= chapters.len() {
        return Err(ProdioError::InvalidProject(
            "chapter index out of range".to_string(),
        ));
    }
    let mut out = chapters.to_vec();
    out[index].title = title.into();
    Ok(out)
}
