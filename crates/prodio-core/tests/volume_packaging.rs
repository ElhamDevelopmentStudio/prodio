use prodio_core::{
    assemble_volume, Book, Chapter, IntroOutroBinding, MarketingAsset, MarketingAssetKind,
    Metadata, SourceFile, VolumeChapterStyle,
};

fn sample_book(id: &str, title: &str, ch_count: usize) -> Book {
    let mut chapters = Vec::new();
    for i in 0..ch_count {
        chapters.push(Chapter {
            id: format!("{id}-ch-{}", i + 1),
            title: format!("Chapter {}", i + 1),
            start_ms: (i as u64) * 10_000,
            end_ms: ((i + 1) as u64) * 10_000,
        });
    }
    Book {
        id: id.into(),
        title: title.into(),
        sources: vec![SourceFile {
            path: format!("/books/{id}.m4b"),
            size_bytes: 1000,
            duration_ms: (ch_count as u64) * 10_000,
            sha256: None,
        }],
        chapters,
        metadata: Metadata::default(),
    }
}

#[test]
fn volume_builder_shifts_chapter_numbers_and_applies_intro_outro_silence_gap() {
    let b1 = sample_book("b1", "Dune", 2);
    let b2 = sample_book("b2", "Dune Messiah", 2);
    let binding = IntroOutroBinding {
        intro: Some(MarketingAsset {
            id: "intro-1".into(),
            name: "Platform Intro".into(),
            kind: MarketingAssetKind::Intro,
            path: "/assets/intro.wav".into(),
            duration_ms: 5_000,
        }),
        outro: Some(MarketingAsset {
            id: "outro-1".into(),
            name: "Platform Outro".into(),
            kind: MarketingAssetKind::Outro,
            path: "/assets/outro.wav".into(),
            duration_ms: 4_000,
        }),
        silence_gap_ms: 1_500,
        crossfade_ms: 0,
    };

    let assembled = assemble_volume(
        "Dune Omnibus",
        &[b1, b2],
        VolumeChapterStyle::ShiftedLinear,
        &binding,
    );

    assert_eq!(assembled.source_paths.len(), 4);
    assert_eq!(assembled.chapters.len(), 6);
    assert_eq!(assembled.chapters[0].title, "Platform Intro");
    assert_eq!(assembled.chapters[1].title, "Chapter 1");
    assert_eq!(assembled.chapters[1].start_ms, 6_500); // 5000 + 1500 gap
    assert_eq!(assembled.chapters[4].title, "Chapter 4");
    assert_eq!(assembled.chapters[5].title, "Platform Outro");
    assert_eq!(assembled.total_duration_ms, 6_500 + 40_000 + 1_500 + 4_000);
}

#[test]
fn volume_builder_supports_hierarchical_part_markers() {
    let b1 = sample_book("b1", "Dune", 1);
    let b2 = sample_book("b2", "Dune Messiah", 1);
    let assembled = assemble_volume(
        "Dune Box Set",
        &[b1, b2],
        VolumeChapterStyle::HierarchicalPart,
        &IntroOutroBinding::default(),
    );

    assert_eq!(assembled.chapters[0].title, "Part 1: Dune -> Chapter 1");
    assert_eq!(
        assembled.chapters[1].title,
        "Part 2: Dune Messiah -> Chapter 1"
    );
}
