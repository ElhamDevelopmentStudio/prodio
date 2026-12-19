use std::io::Cursor;

use image::imageops::{self, FilterType};
use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};
use serde::{Deserialize, Serialize};

use crate::{ProdioError, Result};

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
