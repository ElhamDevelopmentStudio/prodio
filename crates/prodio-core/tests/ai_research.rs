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

struct MockSearchAndLlmHttp {
    fail_llm: bool,
}

impl HttpTransport for MockSearchAndLlmHttp {
    fn get_json(&self, url: &str) -> prodio_core::Result<Value> {
        if url.contains("api.search.brave.com") {
            return Ok(json!({
                "web": {
                    "results": [
                        {
                            "title": "Dune Audiobook — Brave",
                            "url": "https://brave.example/dune",
                            "description": "Frank Herbert's epic sci-fi audiobook."
                        }
                    ]
                }
            }));
        }
        Err(prodio_core::ProdioError::InvalidProject("not found".into()))
    }

    fn post_json(
        &self,
        url: &str,
        _headers: &HashMap<String, String>,
        _body: &Value,
    ) -> prodio_core::Result<Value> {
        if url.contains("api.tavily.com") {
            return Ok(json!({
                "results": [
                    {
                        "title": "Dune — Tavily",
                        "url": "https://tavily.example/dune",
                        "content": "Unabridged audiobook narrated by Scott Brick."
                    }
                ]
            }));
        }
        if url.contains("google.serper.dev") {
            return Ok(json!({
                "organic": [
                    {
                        "title": "Dune — Serper",
                        "link": "https://serper.example/dune",
                        "snippet": "Published by Macmillan Audio in 1965."
                    }
                ]
            }));
        }
        if url.contains("/chat/completions") {
            if self.fail_llm {
                return Err(prodio_core::ProdioError::InvalidProject("offline".into()));
            }
            return Ok(json!({
                "choices": [{
                    "message": {
                        "content": "{\"blurb\":\"A sweeping desert epic of power and destiny.\",\"tagline\":\"He who controls the spice controls the universe.\"}"
                    }
                }]
            }));
        }
        Err(prodio_core::ProdioError::InvalidProject(
            "unexpected".into(),
        ))
    }
}

#[test]
fn search_web_snippets_parses_tavily_brave_and_serper() {
    let http = MockSearchAndLlmHttp { fail_llm: false };
    let tavily = prodio_core::search_web_snippets(
        &http,
        prodio_core::SearchProviderKind::Tavily,
        Some("tvly-key"),
        "Dune",
    );
    assert_eq!(tavily.len(), 1);
    assert_eq!(tavily[0].url, "https://tavily.example/dune");

    let brave = prodio_core::search_web_snippets(
        &http,
        prodio_core::SearchProviderKind::BraveSearch,
        Some("brave-key"),
        "Dune",
    );
    assert_eq!(brave.len(), 1);
    assert_eq!(brave[0].url, "https://brave.example/dune");

    let serper = prodio_core::search_web_snippets(
        &http,
        prodio_core::SearchProviderKind::Serper,
        Some("serper-key"),
        "Dune",
    );
    assert_eq!(serper.len(), 1);
    assert_eq!(serper[0].url, "https://serper.example/dune");
}

#[test]
fn llm_rewrite_blurb_parses_json_and_falls_back_gracefully_when_offline() {
    let cfg = prodio_core::LlmProviderConfig::default();

    let live = prodio_core::llm_rewrite_blurb(
        &MockSearchAndLlmHttp { fail_llm: false },
        &cfg,
        Some("sk-test"),
        "Exclusive on Audible! Raw messy blurb.",
        &["Exclusive on Audible!"],
    );
    assert_eq!(live.blurb, "A sweeping desert epic of power and destiny.");
    assert_eq!(
        live.tagline,
        "He who controls the spice controls the universe."
    );

    let fallback = prodio_core::llm_rewrite_blurb(
        &MockSearchAndLlmHttp { fail_llm: true },
        &cfg,
        Some("sk-test"),
        "Exclusive on Audible! Raw messy blurb.",
        &["Exclusive on Audible!"],
    );
    assert_eq!(fallback.blurb, "Raw messy blurb.");
}
