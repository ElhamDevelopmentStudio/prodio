use std::io::Cursor;

use image::{DynamicImage, ImageFormat, Rgb, RgbImage};
use prodio_core::{render_square_cover, CoverFitMode, CoverRecipe};

fn make_rect_jpeg(w: u32, h: u32) -> Vec<u8> {
    let mut img = RgbImage::new(w, h);
    for (x, y, px) in img.enumerate_pixels_mut() {
        *px = Rgb([(x % 255) as u8, (y % 255) as u8, 128]);
    }
    let mut buf = Cursor::new(Vec::new());
    DynamicImage::ImageRgb8(img)
        .write_to(&mut buf, ImageFormat::Jpeg)
        .expect("encode fixture jpeg");
    buf.into_inner()
}

#[test]
fn cover_studio_pads_rectangular_jacket_to_exact_square_with_badges() {
    let tall_book_jacket = make_rect_jpeg(400, 640);
    let recipe = CoverRecipe {
        target_size: 1024,
        fit_mode: CoverFitMode::BlurPad,
        badge_text: Some("Complete Series".into()),
        corner_watermark: true,
    };

    let out_bytes = render_square_cover(&tall_book_jacket, &recipe).expect("render square cover");
    let decoded = image::load_from_memory(&out_bytes).expect("decode output");
    assert_eq!(decoded.width(), 1024);
    assert_eq!(decoded.height(), 1024);
}

#[test]
fn cover_studio_supports_2400_center_crop() {
    let wide_art = make_rect_jpeg(800, 500);
    let recipe = CoverRecipe {
        target_size: 2400,
        fit_mode: CoverFitMode::CenterCrop,
        badge_text: None,
        corner_watermark: false,
    };

    let out_bytes = render_square_cover(&wide_art, &recipe).expect("render 2400x2400");
    let decoded = image::load_from_memory(&out_bytes).expect("decode 2400x2400");
    assert_eq!(decoded.width(), 2400);
    assert_eq!(decoded.height(), 2400);
}
