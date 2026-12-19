use std::fs;
use std::path::Path;

use prodio_core::{
    build_audio_filtergraph, export_m4b, AcxChannelTarget, AudioProcessingOptions, Chapter,
    ExportFormat, ExportMode, ExportRequest, Metadata,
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
    for i in 0..num_samples {
        let s: i16 = if (i / 20) % 2 == 0 { 6000 } else { -6000 };
        buf.extend_from_slice(&s.to_le_bytes());
    }
    fs::write(path, buf).expect("write wav");
}

#[test]
fn composes_acx_loudness_silence_trim_voice_eq_and_tempo_into_single_filtergraph() {
    assert_eq!(AcxChannelTarget::Stereo.target_lufs(), -16.0);
    assert_eq!(AcxChannelTarget::Mono.target_lufs(), -19.0);

    let opts = AudioProcessingOptions {
        normalize_lufs: Some(AcxChannelTarget::Mono.target_lufs()),
        trim_silence: true,
        voice_preset: Some("Voice Clarity".into()),
        speed_factor: Some(1.25),
    };

    let fg = build_audio_filtergraph(&opts).expect("filtergraph");
    assert!(fg.contains("highpass=f=80"));
    assert!(fg.contains("silenceremove="));
    assert!(fg.contains("loudnorm=I=-19.0:TP=-1.5"));
    assert!(fg.contains("atempo=1.250"));
}

#[test]
fn exports_m4b_with_real_ffmpeg_audio_dsp_filtergraph() {
    let dir = tempdir().expect("tempdir");
    let wav = dir.path().join("voice.wav");
    write_wav(&wav, 44_100, 800);

    let out_m4b = dir.path().join("enhanced.m4b");
    let req = ExportRequest {
        sources: vec![wav],
        chapters: vec![Chapter {
            id: "1".into(),
            title: "Chapter 1".into(),
            start_ms: 0,
            end_ms: 800,
        }],
        metadata: Metadata::default(),
        format: ExportFormat::M4b,
        output_path: out_m4b.clone(),
        audio: AudioProcessingOptions {
            normalize_lufs: Some(-16.0),
            trim_silence: false,
            voice_preset: Some("Voice Clarity".into()),
            speed_factor: Some(1.25),
        },
        bitrate_kbps: Some(64),
    };

    let res = export_m4b(&req, |_| {}).expect("export enhanced m4b");
    assert!(out_m4b.exists());
    assert!(res.size_bytes > 100);
    assert_eq!(res.mode, ExportMode::Transcode);
}
