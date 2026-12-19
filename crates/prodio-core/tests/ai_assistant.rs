use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use prodio_core::{
    batch_research_books, generate_intro_script, normalize_genres, rewrite_blurb_house_style,
    smart_name_chapters, Book, Chapter, HttpTransport, Metadata, ProdioError, ResearchTriageStatus,
    Result, SourceFile, SpeechTranscriber,
};
use serde_json::{json, Value};

struct FakeChapterStt;
impl SpeechTranscriber for FakeChapterStt {
    fn transcribe_window(&self, _p: &Path, start_ms: u64, _d: u64) -> Result<String> {
        if start_ms == 0 {
            Ok("Chapter One: A Looming Shadow".into())
        } else {
            Ok("Chapter Two: The Spice Harvest".into())
        }
    }
}

struct MockBatchHttp;
impl HttpTransport for MockBatchHttp {
    fn get_json(&self, url: &str) -> Result<Value> {
        if url.contains("openlibrary.org") {
            Ok(json!({"docs": [{"title": "Dune", "author_name": ["Frank Herbert"]}]}))
        } else if url.contains("googleapis.com") {
            Ok(json!({"items": [{"volumeInfo": {"title": "Dune", "authors": ["Frank Herbert"]}}]}))
        } else {
            Err(ProdioError::InvalidProject("unused".into()))
        }
    }
    fn post_json(
        &self,
        _url: &str,
        _headers: &HashMap<String, String>,
        _body: &Value,
    ) -> Result<Value> {
        Ok(json!({}))
    }
}

#[test]
fn smart_chapter_naming_updates_titles_without_altering_timestamps() {
    let chapters = vec![
        Chapter {
            id: "1".into(),
            title: "Chapter 01".into(),
            start_ms: 0,
            end_ms: 15_000,
        },
        Chapter {
            id: "2".into(),
            title: "Chapter 02".into(),
            start_ms: 15_000,
            end_ms: 30_000,
        },
    ];

    let named = smart_name_chapters(Path::new("/book.m4b"), &chapters, &FakeChapterStt);
    assert_eq!(named[0].title, "Chapter 1: A Looming Shadow");
    assert_eq!(named[0].start_ms, 0);
    assert_eq!(named[0].end_ms, 15_000);
    assert_eq!(named[1].title, "Chapter 2: The Spice Harvest");
    assert_eq!(named[1].start_ms, 15_000);
}

#[test]
fn blurb_rewriter_genre_normalizer_and_intro_script_produce_clean_house_copy() {
    let rewritten = rewrite_blurb_house_style(
        "Exclusive on Audible! Set on Arrakis, a desert world of intrigue. Paul Atreides must survive. Destiny awaits. Extra fourth sentence dropped.",
        &["Exclusive on Audible!"],
    );
    assert!(!rewritten.blurb.contains("Audible"));
    assert_eq!(
        rewritten.tagline,
        "Set on Arrakis, a desert world of intrigue."
    );

    let vocab = vec![
        "Science Fiction".to_string(),
        "Fantasy".to_string(),
        "Non-Fiction".to_string(),
    ];
    let normalized = normalize_genres(&["Sci-Fi".into(), "Epic Fantasy".into()], &vocab);
    assert_eq!(normalized, vec!["Science Fiction", "Fantasy"]);

    let script = generate_intro_script(
        "Prodio Audio",
        &Metadata {
            title: Some("Dune".into()),
            author: Some("Frank Herbert".into()),
            narrator: Some("Scott Brick".into()),
            ..Default::default()
        },
        Some("Volume 1"),
    );
    assert_eq!(
        script,
        "This is Prodio Audio. You are listening to Dune — Volume 1, written by Frank Herbert, narrated by Scott Brick."
    );
}

#[tokio::test]
async fn batch_research_processes_multiple_books_under_concurrency_semaphore() {
    let books = vec![
        Book {
            id: "b1".into(),
            title: "Dune".into(),
            sources: vec![SourceFile {
                path: "/b1.m4b".into(),
                size_bytes: 100,
                duration_ms: 1000,
                sha256: None,
            }],
            chapters: vec![],
            metadata: Metadata::default(),
        },
        Book {
            id: "b2".into(),
            title: "Dune Messiah".into(),
            sources: vec![SourceFile {
                path: "/b2.m4b".into(),
                size_bytes: 100,
                duration_ms: 1000,
                sha256: None,
            }],
            chapters: vec![],
            metadata: Metadata::default(),
        },
    ];

    let results = batch_research_books(books, Arc::new(MockBatchHttp), 2).await;
    assert_eq!(results.len(), 2);
    assert_eq!(
        results[0].proposal.triage,
        ResearchTriageStatus::ReadyToReview
    );
}
