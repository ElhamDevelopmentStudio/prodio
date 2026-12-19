use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{Book, Chapter};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum MarketingAssetKind {
    Intro,
    Outro,
    Stinger,
    SponsorRead,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MarketingAsset {
    pub id: String,
    pub name: String,
    pub kind: MarketingAssetKind,
    pub path: String,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct IntroOutroBinding {
    pub intro: Option<MarketingAsset>,
    pub outro: Option<MarketingAsset>,
    pub silence_gap_ms: u64,
    pub crossfade_ms: u64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum VolumeChapterStyle {
    ShiftedLinear,
    HierarchicalPart,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct VolumeAssembly {
    pub title: String,
    pub source_paths: Vec<String>,
    pub chapters: Vec<Chapter>,
    pub total_duration_ms: u64,
}

pub fn assemble_volume(
    title: impl Into<String>,
    books: &[Book],
    style: VolumeChapterStyle,
    binding: &IntroOutroBinding,
) -> VolumeAssembly {
    let mut source_paths = Vec::new();
    let mut chapters = Vec::new();
    let mut cursor_ms = 0u64;

    if let Some(intro) = &binding.intro {
        source_paths.push(intro.path.clone());
        let intro_end = intro.duration_ms;
        chapters.push(Chapter {
            id: Uuid::new_v4().to_string(),
            title: intro.name.clone(),
            start_ms: 0,
            end_ms: intro_end,
        });
        cursor_ms = intro_end
            .saturating_add(binding.silence_gap_ms)
            .saturating_sub(binding.crossfade_ms.min(intro_end));
    }

    let mut global_chapter_num = 1usize;
    for (book_idx, book) in books.iter().enumerate() {
        for src in &book.sources {
            source_paths.push(src.path.clone());
        }

        let book_duration: u64 = if let Some(last) = book.chapters.last() {
            last.end_ms
        } else {
            book.sources.iter().map(|s| s.duration_ms).sum()
        };

        for ch in &book.chapters {
            let start_ms = cursor_ms + ch.start_ms;
            let end_ms = cursor_ms + ch.end_ms;
            let title = match style {
                VolumeChapterStyle::ShiftedLinear => {
                    let t = format!("Chapter {global_chapter_num}");
                    global_chapter_num += 1;
                    t
                }
                VolumeChapterStyle::HierarchicalPart => {
                    format!("Part {}: {} -> {}", book_idx + 1, book.title, ch.title)
                }
            };
            chapters.push(Chapter {
                id: Uuid::new_v4().to_string(),
                title,
                start_ms,
                end_ms,
            });
        }
        cursor_ms += book_duration;
    }

    if let Some(outro) = &binding.outro {
        let outro_start = cursor_ms
            .saturating_add(binding.silence_gap_ms)
            .saturating_sub(binding.crossfade_ms.min(cursor_ms));
        source_paths.push(outro.path.clone());
        chapters.push(Chapter {
            id: Uuid::new_v4().to_string(),
            title: outro.name.clone(),
            start_ms: outro_start,
            end_ms: outro_start + outro.duration_ms,
        });
        cursor_ms = outro_start + outro.duration_ms;
    }

    VolumeAssembly {
        title: title.into(),
        source_paths,
        chapters,
        total_duration_ms: cursor_ms,
    }
}
