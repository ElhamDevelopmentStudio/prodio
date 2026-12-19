use std::collections::{HashMap, HashSet};
use std::io::Cursor;

use image::imageops::{self, FilterType};
use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::ai_research::strip_json_fences;
use crate::{fetch_metadata_candidates, HttpTransport, LlmProviderConfig, ProdioError, Result};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum CoverFitMode {
    BlurPad,
    CenterCrop,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CoverRecipe {
    pub target_size: u32,
    pub fit_mode: CoverFitMode,
    pub badge_text: Option<String>,
    pub corner_watermark: bool,
}

impl Default for CoverRecipe {
    fn default() -> Self {
        Self {
            target_size: 2400,
            fit_mode: CoverFitMode::BlurPad,
            badge_text: None,
            corner_watermark: false,
        }
    }
}

fn draw_rect(img: &mut RgbaImage, x0: u32, y0: u32, w: u32, h: u32, color: Rgba<u8>) {
    let max_x = (x0 + w).min(img.width());
    let max_y = (y0 + h).min(img.height());
    for y in y0..max_y {
        for x in x0..max_x {
            img.put_pixel(x, y, color);
        }
    }
}

/// Renders a rectangular or square source cover into an exact 1:1 square JPEG
/// with blurred background padding (or center crop) plus optional monochrome
/// badge bar and corner Prodio waveform-P watermark.
pub fn render_square_cover(source_bytes: &[u8], recipe: &CoverRecipe) -> Result<Vec<u8>> {
    let img = image::load_from_memory(source_bytes)
        .map_err(|e| ProdioError::InvalidProject(format!("invalid cover image: {e}")))?;

    let size = recipe.target_size.clamp(256, 3000);
    let mut canvas: RgbaImage = match recipe.fit_mode {
        CoverFitMode::CenterCrop => img
            .resize_to_fill(size, size, FilterType::Lanczos3)
            .to_rgba8(),
        CoverFitMode::BlurPad => {
            // Fast blur: downscale -> blur -> upscale to target square
            let small_bg = img.resize_to_fill(128, 128, FilterType::Triangle);
            let blurred = small_bg.blur(6.0);
            let mut bg = blurred
                .resize_exact(size, size, FilterType::Triangle)
                .to_rgba8();

            let fg = img.resize(size, size, FilterType::Lanczos3).to_rgba8();
            let offset_x = ((size - fg.width()) / 2) as i64;
            let offset_y = ((size - fg.height()) / 2) as i64;
            imageops::overlay(&mut bg, &fg, offset_x, offset_y);
            bg
        }
    };

    if recipe
        .badge_text
        .as_deref()
        .is_some_and(|s| !s.trim().is_empty())
    {
        let banner_h = (size / 12).max(24);
        draw_rect(&mut canvas, 0, 0, size, banner_h, Rgba([10, 10, 10, 220]));
    }

    if recipe.corner_watermark {
        let mark_size = (size / 14).max(24);
        let pad = (size / 40).max(8);
        let x0 = size.saturating_sub(mark_size + pad);
        let y0 = size.saturating_sub(mark_size + pad);
        draw_rect(
            &mut canvas,
            x0,
            y0,
            mark_size,
            mark_size,
            Rgba([10, 10, 10, 230]),
        );
        // Draw the 4 monochrome Prodio bars inside the corner mark
        let u = (mark_size / 8).max(2);
        let white = Rgba([250, 250, 250, 255]);
        draw_rect(&mut canvas, x0 + u, y0 + u, u, mark_size - 2 * u, white);
        draw_rect(
            &mut canvas,
            x0 + 3 * u,
            y0 + u,
            u,
            (mark_size * 4) / 7,
            white,
        );
        draw_rect(
            &mut canvas,
            x0 + 5 * u,
            y0 + 2 * u,
            u,
            (mark_size * 3) / 7,
            white,
        );
    }

    let mut out = Cursor::new(Vec::new());
    DynamicImage::ImageRgba8(canvas)
        .to_rgb8()
        .write_to(&mut out, ImageFormat::Jpeg)
        .map_err(|e| ProdioError::InvalidProject(format!("encode cover jpeg failed: {e}")))?;
    Ok(out.into_inner())
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CoverCandidate {
    pub url: String,
    pub source: String,
    pub width: u32,
    pub height: u32,
    pub has_retail_sticker: Option<bool>,
    pub score: f32,
    pub reasons: Vec<String>,
}

pub fn score_cover_candidate(candidate: &mut CoverCandidate) {
    let mut score = 50.0f32;
    let mut reasons = Vec::new();

    let min_dim = candidate.width.min(candidate.height);
    if (1400..=3000).contains(&min_dim) {
        score += 30.0;
        reasons.push("Ideal audiobook resolution (1400-3000px)".to_string());
    } else if min_dim >= 800 {
        score += 15.0;
        reasons.push("Good resolution (>=800px)".to_string());
    } else if min_dim > 0 && min_dim < 600 {
        score -= 20.0;
        reasons.push("Low resolution (<600px)".to_string());
    }

    if candidate.width > 0 && candidate.height > 0 {
        let ratio = candidate.width as f32 / candidate.height as f32;
        if (ratio - 1.0).abs() <= 0.05 {
            score += 20.0;
            reasons.push("1:1 square audiobook aspect ratio".to_string());
        } else {
            score -= 12.0;
            reasons.push("Non-square cover (recommend Generate Square Padding)".to_string());
        }
    }

    if candidate.has_retail_sticker == Some(true) {
        score -= 35.0;
        reasons.push("Vision check flagged retail sticker/watermark".to_string());
    }

    candidate.score = score.clamp(0.0, 100.0);
    candidate.reasons = reasons;
}

pub fn rank_cover_candidates(mut candidates: Vec<CoverCandidate>) -> Vec<CoverCandidate> {
    let mut seen = HashSet::new();
    candidates.retain(|c| seen.insert(c.url.clone()));
    for c in &mut candidates {
        score_cover_candidate(c);
    }
    candidates.sort_by(|a, b| {
        b.score
            .partial_cmp(&a.score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| b.width.cmp(&a.width))
    });
    candidates
}

pub fn fetch_cover_candidates(
    transport: &dyn HttpTransport,
    title_or_asin: &str,
) -> Vec<CoverCandidate> {
    let mut raw = Vec::new();
    let encoded = title_or_asin.replace(' ', "+");

    // 1. iTunes / Apple Books audiobook artwork API (native 1:1 square)
    let itunes_url =
        format!("https://itunes.apple.com/search?term={encoded}&media=audiobook&limit=3");
    if let Ok(json) = transport.get_json(&itunes_url) {
        if let Some(results) = json.get("results").and_then(Value::as_array) {
            for item in results {
                if let Some(art) = item.get("artworkUrl100").and_then(Value::as_str) {
                    let hi_res = art.replace("100x100bb", "1400x1400bb");
                    raw.push(CoverCandidate {
                        url: hi_res,
                        source: "iTunes / Apple Books".to_string(),
                        width: 1400,
                        height: 1400,
                        has_retail_sticker: None,
                        score: 0.0,
                        reasons: Vec::new(),
                    });
                }
            }
        }
    }

    // 2. Book metadata sources (Audnexus, Open Library, Google Books)
    for meta in fetch_metadata_candidates(transport, title_or_asin) {
        if let Some(url) = meta.cover_url {
            let (w, h) = match meta.source {
                crate::MetadataSource::Audnexus => (2400, 2400),
                _ => (600, 900),
            };
            raw.push(CoverCandidate {
                url,
                source: format!("{:?}", meta.source),
                width: w,
                height: h,
                has_retail_sticker: None,
                score: 0.0,
                reasons: Vec::new(),
            });
        }
    }

    rank_cover_candidates(raw)
}

/// Calls an OpenAI-compatible Vision model to detect promotional retail stickers or
/// watermarks on a candidate cover URL. Returns `None` gracefully when the model does
/// not support Vision, is offline, or returns invalid JSON.
pub fn vision_check_cover_sticker(
    transport: &dyn HttpTransport,
    config: &LlmProviderConfig,
    api_key: Option<&str>,
    image_url: &str,
) -> Option<bool> {
    let is_local = config.base_url.contains("localhost") || config.base_url.contains("127.0.0.1");
    if api_key.map(str::trim).filter(|k| !k.is_empty()).is_none() && !is_local {
        return None;
    }

    let endpoint = format!("{}/chat/completions", config.base_url.trim_end_matches('/'));
    let mut headers = HashMap::new();
    if let Some(key) = api_key.map(str::trim).filter(|k| !k.is_empty()) {
        headers.insert("Authorization".to_string(), format!("Bearer {key}"));
    }

    let body = json!({
        "model": config.model_name,
        "max_tokens": 60,
        "temperature": 0.0,
        "messages": [
            {
                "role": "user",
                "content": [
                    {
                        "type": "text",
                        "text": "Does this audiobook cover have promotional retail stickers, \"Only from Audible\" ribbons, price badges, or watermarks? Reply ONLY with JSON: {\"hasSticker\": true} or {\"hasSticker\": false}."
                    },
                    {
                        "type": "image_url",
                        "image_url": { "url": image_url }
                    }
                ]
            }
        ]
    });

    let resp = transport.post_json(&endpoint, &headers, &body).ok()?;
    let content = resp
        .get("choices")
        .and_then(Value::as_array)
        .and_then(|arr| arr.first())
        .and_then(|c| c.get("message"))
        .and_then(|m| m.get("content"))
        .and_then(Value::as_str)?;

    let parsed: Value = serde_json::from_str(strip_json_fences(content)).ok()?;
    parsed.get("hasSticker").and_then(Value::as_bool)
}

/// Runs Vision sticker checks on the top candidate covers and re-ranks the gallery.
pub fn score_covers_with_vision(
    mut candidates: Vec<CoverCandidate>,
    transport: &dyn HttpTransport,
    config: &LlmProviderConfig,
    api_key: Option<&str>,
) -> Vec<CoverCandidate> {
    for candidate in candidates.iter_mut().take(4) {
        if let Some(has_sticker) =
            vision_check_cover_sticker(transport, config, api_key, &candidate.url)
        {
            candidate.has_retail_sticker = Some(has_sticker);
        }
    }
    rank_cover_candidates(candidates)
}
