use std::collections::HashSet;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::{
    fetch_metadata_candidates, Book, HttpTransport, Metadata, MetadataCandidate, SpeechTranscriber,
};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ResearchTriageStatus {
    ReadyToReview,
    LowConfidence,
    ConflictFound,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BookClues {
    pub folder_name: String,
    pub filenames: Vec<String>,
    pub total_duration_secs: u64,
    pub existing_metadata: Metadata,
    pub opening_transcript: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MetadataDiffField {
    pub field: String,
    pub current_value: Option<String>,
    pub proposed_value: Option<String>,
    pub selected: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ResearchProposal {
    pub triage: ResearchTriageStatus,
    pub confidence: f32,
    pub runtime_delta_pct: Option<f32>,
    pub source_links: Vec<String>,
    pub fields: Vec<MetadataDiffField>,
    pub proposed_metadata: Metadata,
}

pub fn extract_book_clues(book: &Book, transcriber: Option<&dyn SpeechTranscriber>) -> BookClues {
    let total_duration_ms: u64 = book.sources.iter().map(|s| s.duration_ms).sum();
    let filenames: Vec<String> = book
        .sources
        .iter()
        .filter_map(|s| {
            Path::new(&s.path)
                .file_name()
                .and_then(|n| n.to_str())
                .map(String::from)
        })
        .collect();

    let opening_transcript = transcriber.and_then(|stt| {
        book.sources.first().and_then(|first| {
            stt.transcribe_window(Path::new(&first.path), 0, 45_000)
                .ok()
        })
    });

    BookClues {
        folder_name: book.title.clone(),
        filenames,
        total_duration_secs: total_duration_ms / 1000,
        existing_metadata: book.metadata.clone(),
        opening_transcript,
    }
}

fn push_diff(
    out: &mut Vec<MetadataDiffField>,
    field: &str,
    current: Option<String>,
    proposed: Option<String>,
    default_select: bool,
) {
    if proposed.is_some() && current != proposed {
        out.push(MetadataDiffField {
            field: field.to_string(),
            current_value: current,
            proposed_value: proposed,
            selected: default_select,
        });
    }
}

fn merge_candidates(candidates: &[MetadataCandidate]) -> Metadata {
    let mut merged = Metadata::default();
    for c in candidates {
        if merged.title.is_none() {
            merged.title = c.metadata.title.clone();
        }
        if merged.subtitle.is_none() {
            merged.subtitle = c.metadata.subtitle.clone();
        }
        if merged.author.is_none() {
            merged.author = c.metadata.author.clone();
        }
        if merged.narrator.is_none() {
            merged.narrator = c.metadata.narrator.clone();
        }
        if merged.series.is_none() {
            merged.series = c.metadata.series.clone();
        }
        if merged.series_index.is_none() {
            merged.series_index = c.metadata.series_index.clone();
        }
        if merged.year.is_none() {
            merged.year = c.metadata.year;
        }
        if merged.publisher.is_none() {
            merged.publisher = c.metadata.publisher.clone();
        }
        if merged.isbn.is_none() {
            merged.isbn = c.metadata.isbn.clone();
        }
        if merged.asin.is_none() {
            merged.asin = c.metadata.asin.clone();
        }
        if merged.blurb.is_none() {
            merged.blurb = c.metadata.blurb.clone();
        }
        for g in &c.metadata.genres {
            if !merged.genres.contains(g) {
                merged.genres.push(g.clone());
            }
        }
    }
    merged
}

pub fn research_book(clues: &BookClues, transport: &dyn HttpTransport) -> ResearchProposal {
    let query = clues
        .existing_metadata
        .asin
        .as_deref()
        .or(clues.existing_metadata.title.as_deref())
        .unwrap_or(&clues.folder_name);

    let candidates = fetch_metadata_candidates(transport, query);
    if candidates.is_empty() {
        return ResearchProposal {
            triage: ResearchTriageStatus::LowConfidence,
            confidence: 0.0,
            runtime_delta_pct: None,
            source_links: Vec::new(),
            fields: Vec::new(),
            proposed_metadata: clues.existing_metadata.clone(),
        };
    }

    let source_links: Vec<String> = candidates.iter().map(|c| c.source_url.clone()).collect();
    let proposed = merge_candidates(&candidates);

    let expected_runtime = candidates.iter().find_map(|c| c.runtime_secs);
    let runtime_delta_pct = expected_runtime.and_then(|expected| {
        if expected == 0 || clues.total_duration_secs == 0 {
            None
        } else {
            let diff = (clues.total_duration_secs as f64 - expected as f64).abs();
            Some(((diff / expected as f64) * 100.0) as f32)
        }
    });

    let (triage, confidence) = match runtime_delta_pct {
        Some(delta) if delta > 10.0 => (ResearchTriageStatus::ConflictFound, 0.40),
        _ if candidates.len() >= 2 => (ResearchTriageStatus::ReadyToReview, 0.92),
        _ => (ResearchTriageStatus::LowConfidence, 0.65),
    };

    let default_select = triage == ResearchTriageStatus::ReadyToReview;
    let cur = &clues.existing_metadata;
    let mut fields = Vec::new();
    push_diff(
        &mut fields,
        "title",
        cur.title.clone(),
        proposed.title.clone(),
        default_select,
    );
    push_diff(
        &mut fields,
        "subtitle",
        cur.subtitle.clone(),
        proposed.subtitle.clone(),
        default_select,
    );
    push_diff(
        &mut fields,
        "author",
        cur.author.clone(),
        proposed.author.clone(),
        default_select,
    );
    push_diff(
        &mut fields,
        "narrator",
        cur.narrator.clone(),
        proposed.narrator.clone(),
        default_select,
    );
    push_diff(
        &mut fields,
        "series",
        cur.series.clone(),
        proposed.series.clone(),
        default_select,
    );
    push_diff(
        &mut fields,
        "seriesIndex",
        cur.series_index.clone(),
        proposed.series_index.clone(),
        default_select,
    );
    push_diff(
        &mut fields,
        "year",
        cur.year.map(|y| y.to_string()),
        proposed.year.map(|y| y.to_string()),
        default_select,
    );
    push_diff(
        &mut fields,
        "publisher",
        cur.publisher.clone(),
        proposed.publisher.clone(),
        default_select,
    );
    push_diff(
        &mut fields,
        "isbn",
        cur.isbn.clone(),
        proposed.isbn.clone(),
        default_select,
    );
    push_diff(
        &mut fields,
        "asin",
        cur.asin.clone(),
        proposed.asin.clone(),
        default_select,
    );
    push_diff(
        &mut fields,
        "blurb",
        cur.blurb.clone(),
        proposed.blurb.clone(),
        default_select,
    );

    ResearchProposal {
        triage,
        confidence,
        runtime_delta_pct,
        source_links,
        fields,
        proposed_metadata: proposed,
    }
}

pub fn apply_selected_diff(
    current: &Metadata,
    proposal: &ResearchProposal,
    selected_fields: &[String],
) -> Metadata {
    let selected: HashSet<&str> = selected_fields.iter().map(String::as_str).collect();
    let mut out = current.clone();
    let p = &proposal.proposed_metadata;

    if selected.contains("title") && p.title.is_some() {
        out.title = p.title.clone();
    }
    if selected.contains("subtitle") && p.subtitle.is_some() {
        out.subtitle = p.subtitle.clone();
    }
    if selected.contains("author") && p.author.is_some() {
        out.author = p.author.clone();
    }
    if selected.contains("narrator") && p.narrator.is_some() {
        out.narrator = p.narrator.clone();
    }
    if selected.contains("series") && p.series.is_some() {
        out.series = p.series.clone();
    }
    if selected.contains("seriesIndex") && p.series_index.is_some() {
        out.series_index = p.series_index.clone();
    }
    if selected.contains("year") && p.year.is_some() {
        out.year = p.year;
    }
    if selected.contains("publisher") && p.publisher.is_some() {
        out.publisher = p.publisher.clone();
    }
    if selected.contains("isbn") && p.isbn.is_some() {
        out.isbn = p.isbn.clone();
    }
    if selected.contains("asin") && p.asin.is_some() {
        out.asin = p.asin.clone();
    }
    if selected.contains("blurb") && p.blurb.is_some() {
        out.blurb = p.blurb.clone();
    }
    out
}
