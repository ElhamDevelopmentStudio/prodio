use serde::{Deserialize, Serialize};

use crate::AudioProcessingOptions;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum AcxChannelTarget {
    Stereo,
    Mono,
}

impl AcxChannelTarget {
    pub fn target_lufs(self) -> f32 {
        match self {
            AcxChannelTarget::Stereo => -16.0,
            AcxChannelTarget::Mono => -19.0,
        }
    }
}

fn atempo_chain(factor: f32) -> Vec<String> {
    let mut filters = Vec::new();
    let mut remaining = factor.clamp(0.25, 4.0);
    while remaining > 2.0 {
        filters.push("atempo=2.0".to_string());
        remaining /= 2.0;
    }
    while remaining < 0.5 {
        filters.push("atempo=0.5".to_string());
        remaining /= 0.5;
    }
    filters.push(format!("atempo={remaining:.3}"));
    filters
}

pub fn build_audio_filtergraph(opts: &AudioProcessingOptions) -> Option<String> {
    let mut chain: Vec<String> = Vec::new();

    if let Some(preset) = opts.voice_preset.as_deref() {
        match preset.to_ascii_lowercase().as_str() {
            "voice_clarity" | "voice clarity" => {
                chain.push("highpass=f=80".to_string());
                chain.push("equalizer=f=3000:t=q:w=1.2:g=2.5".to_string());
            }
            "reduce_background_hiss" | "reduce background hiss" => {
                chain.push("highpass=f=70".to_string());
                chain.push("afftdn=nf=-25".to_string());
            }
            "de_ess" | "de-ess" => {
                chain.push("deesser=i=0.4:m=0.5".to_string());
            }
            _ => {}
        }
    }

    if opts.trim_silence {
        chain.push(
            "silenceremove=stop_periods=-1:stop_duration=1.0:stop_threshold=-45dB".to_string(),
        );
    }

    if let Some(lufs) = opts.normalize_lufs {
        chain.push(format!("loudnorm=I={lufs:.1}:TP=-1.5:LRA=11"));
    }

    if let Some(speed) = opts.speed_factor {
        if (speed - 1.0).abs() > 0.001 {
            chain.extend(atempo_chain(speed));
        }
    }

    if chain.is_empty() {
        None
    } else {
        Some(chain.join(","))
    }
}
