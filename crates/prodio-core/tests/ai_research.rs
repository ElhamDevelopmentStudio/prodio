use std::collections::HashMap;
use std::path::Path;

use prodio_core::{
    apply_selected_diff, extract_book_clues, research_book, Book, HttpTransport, Metadata,
    ProdioError, ResearchTriageStatus, Result, SourceFile, SpeechTranscriber,
};
use serde_json::{json, Value};

struct MockResearchHttp {
    runtime_min: u64,
}

impl HttpTransport for MockResearchHttp {
    fn get_json(&self, url: &str) -> Result<Value> {
        if url.contains("api.audnex.us") {
            Ok(json!({
                "title": "Dune",
                "authors": [{"name": "Frank Herbert"}],
                "narrators": [{"name": "Scott Brick"}],
                "runtimeLengthMin": self.runtime_min,
                "publisherName": "Macmillan Audio",
                "summary": "Desert planet epic."
            }))
        } else if url.contains("openlibrary.org") {
            Ok(json!({
                "docs": [{
                    "title": "Dune",
                    "author_name": ["Frank Herbert"],
                    "first_publish_year": 1965
                }]
            }))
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

struct FakeIntroStt;
impl SpeechTranscriber for FakeIntroStt {
    fn transcribe_window(&self, _p: &Path, _s: u64, _d: u64) -> Result<String> {
        Ok("Macmillan Audio presents Dune by Frank Herbert, narrated by Scott Brick.".into())
    }
}

fn make_book(duration_secs: u64) -> Book {
    Book {
        id: "b1".into(),
        title: "B002V1OF70".into(),
        sources: vec![SourceFile {
            path: "/books/dune/01.mp3".into(),
            size_bytes: 5000,
            duration_ms: duration_secs * 1000,
            sha256: None,
        }],
        chapters: vec![],
        metadata: Metadata {
            title: Some("dune_rip_1965".into()),
            asin: Some("B002V1OF70".into()),
            ..Default::default()
        },
    }
}

#[test]
fn research_cross_verifies_runtime_and_applies_only_selected_diff_fields() {
    let book = make_book(1260 * 60); // 1260 min vs 1262 min Audnexus runtime
    let clues = extract_book_clues(&book, Some(&FakeIntroStt));
    assert!(clues
        .opening_transcript
        .as_deref()
        .is_some_and(|t| t.contains("Scott Brick")));

    let proposal = research_book(&clues, &MockResearchHttp { runtime_min: 1262 });
    assert_eq!(proposal.triage, ResearchTriageStatus::ReadyToReview);
    assert!(proposal.confidence > 0.85);
    assert_eq!(proposal.source_links.len(), 2);

    // User selects only "title" and "narrator" — "publisher" must NOT be overwritten
    let updated = apply_selected_diff(
        &book.metadata,
        &proposal,
        &["title".to_string(), "narrator".to_string()],
    );
    assert_eq!(updated.title.as_deref(), Some("Dune"));
    assert_eq!(updated.narrator.as_deref(), Some("Scott Brick"));
    assert_eq!(updated.publisher, None);
}

#[test]
fn flags_abridged_edition_runtime_mismatch_as_conflict_found() {
    let abridged_book = make_book(300 * 60); // 5h vs 21h unabridged
    let clues = extract_book_clues(&abridged_book, None);
    let proposal = research_book(&clues, &MockResearchHttp { runtime_min: 1262 });
    assert_eq!(proposal.triage, ResearchTriageStatus::ConflictFound);
    assert!(proposal.confidence <= 0.45);
    assert!(proposal.runtime_delta_pct.unwrap_or(0.0) > 50.0);
}
