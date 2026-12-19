use std::collections::{HashMap, HashSet};
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::{
    fetch_metadata_candidates, Book, HttpTransport, LlmProviderConfig, Metadata, MetadataCandidate,
    SearchProviderKind, SpeechTranscriber,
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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WebSearchSnippet {
    pub title: String,
    pub url: String,
    pub snippet: String,
}

fn url_encode_query(query: &str) -> String {
    query.split_whitespace().collect::<Vec<_>>().join("+")
}

/// Queries Tavily, Brave Search, or Serper behind `HttpTransport`.
/// Returns an empty list gracefully when key is absent or network fails.
pub fn search_web_snippets(
    transport: &dyn HttpTransport,
    provider: SearchProviderKind,
    api_key: Option<&str>,
    query: &str,
) -> Vec<WebSearchSnippet> {
    let key = match api_key.map(str::trim).filter(|k| !k.is_empty()) {
        Some(k) => k,
        None => return Vec::new(),
    };
    let mut out = Vec::new();
    match provider {
        SearchProviderKind::BuiltInBookApis => {}
        SearchProviderKind::Tavily => {
            let body = json!({
                "api_key": key,
                "query": query,
                "max_results": 5,
            });
            let headers = HashMap::new();
            if let Ok(json) = transport.post_json("https://api.tavily.com/search", &headers, &body)
            {
                if let Some(results) = json.get("results").and_then(Value::as_array) {
                    for item in results {
                        let url = item
                            .get("url")
                            .and_then(Value::as_str)
                            .unwrap_or_default()
                            .to_string();
                        if url.is_empty() {
                            continue;
                        }
                        out.push(WebSearchSnippet {
                            title: item
                                .get("title")
                                .and_then(Value::as_str)
                                .unwrap_or_default()
                                .to_string(),
                            url,
                            snippet: item
                                .get("content")
                                .and_then(Value::as_str)
                                .unwrap_or_default()
                                .to_string(),
                        });
                    }
                }
            }
        }
        SearchProviderKind::BraveSearch => {
            let encoded = url_encode_query(query);
            let url = format!("https://api.search.brave.com/res/v1/web/search?q={encoded}&count=5");
            let mut headers = HashMap::new();
            headers.insert("X-Subscription-Token".to_string(), key.to_string());
            headers.insert("Accept".to_string(), "application/json".to_string());
            if let Ok(json) = transport.get_json_with_headers(&url, &headers) {
                if let Some(results) = json
                    .get("web")
                    .and_then(|w| w.get("results"))
                    .and_then(Value::as_array)
                {
                    for item in results {
                        let link = item
                            .get("url")
                            .and_then(Value::as_str)
                            .unwrap_or_default()
                            .to_string();
                        if link.is_empty() {
                            continue;
                        }
                        out.push(WebSearchSnippet {
                            title: item
                                .get("title")
                                .and_then(Value::as_str)
                                .unwrap_or_default()
                                .to_string(),
                            url: link,
                            snippet: item
                                .get("description")
                                .and_then(Value::as_str)
                                .unwrap_or_default()
                                .to_string(),
                        });
                    }
                }
            }
        }
        SearchProviderKind::Serper => {
            let mut headers = HashMap::new();
            headers.insert("X-API-KEY".to_string(), key.to_string());
            let body = json!({
                "q": query,
                "num": 5,
            });
            if let Ok(json) =
                transport.post_json("https://google.serper.dev/search", &headers, &body)
            {
                if let Some(results) = json.get("organic").and_then(Value::as_array) {
                    for item in results {
                        let link = item
                            .get("link")
                            .and_then(Value::as_str)
                            .unwrap_or_default()
                            .to_string();
                        if link.is_empty() {
                            continue;
                        }
                        out.push(WebSearchSnippet {
                            title: item
                                .get("title")
                                .and_then(Value::as_str)
                                .unwrap_or_default()
                                .to_string(),
                            url: link,
                            snippet: item
                                .get("snippet")
                                .and_then(Value::as_str)
                                .unwrap_or_default()
                                .to_string(),
                        });
                    }
                }
            }
        }
    }
    out
}

pub(crate) fn strip_json_fences(raw: &str) -> &str {
    let trimmed = raw.trim();
    if let Some(rest) = trimmed.strip_prefix("```json") {
        rest.trim().strip_suffix("```").unwrap_or(rest).trim()
    } else if let Some(rest) = trimmed.strip_prefix("```") {
        rest.trim().strip_suffix("```").unwrap_or(rest).trim()
    } else {
        trimmed
    }
}

/// Runs book research combining built-in book APIs, optional live web search snippets
/// (Tavily / Brave / Serper), and optional OpenAI-compatible LLM metadata synthesis.
/// Gracefully degrades to the deterministic baseline if offline or unconfigured.
pub fn research_book_with_provider(
    clues: &BookClues,
    transport: &dyn HttpTransport,
    provider: Option<&LlmProviderConfig>,
    llm_api_key: Option<&str>,
    search_api_key: Option<&str>,
) -> ResearchProposal {
    let mut proposal = research_book(clues, transport);
    let Some(cfg) = provider else {
        return proposal;
    };

    let query = clues
        .existing_metadata
        .title
        .clone()
        .unwrap_or_else(|| clues.folder_name.clone());

    let snippets = if cfg.search_provider != SearchProviderKind::BuiltInBookApis {
        let found = search_web_snippets(
            transport,
            cfg.search_provider,
            search_api_key.or(llm_api_key),
            &format!("{query} audiobook"),
        );
        for s in &found {
            if !proposal.source_links.contains(&s.url) {
                proposal.source_links.push(s.url.clone());
            }
        }
        found
    } else {
        Vec::new()
    };

    let is_local = cfg.base_url.contains("localhost") || cfg.base_url.contains("127.0.0.1");
    if llm_api_key
        .map(str::trim)
        .filter(|k| !k.is_empty())
        .is_none()
        && !is_local
    {
        return proposal;
    }

    let endpoint = format!("{}/chat/completions", cfg.base_url.trim_end_matches('/'));
    let mut headers = HashMap::new();
    if let Some(key) = llm_api_key.map(str::trim).filter(|k| !k.is_empty()) {
        headers.insert("Authorization".to_string(), format!("Bearer {key}"));
    }

    let snippet_text: String = snippets
        .iter()
        .take(4)
        .map(|s| format!("- {} ({}): {}", s.title, s.url, s.snippet))
        .collect::<Vec<_>>()
        .join("\n");

    let prompt = format!(
        "Return ONLY valid JSON with optional string fields: title, author, narrator, series, seriesIndex, publisher, blurb, and optional integer field year.\nFolder/Title clue: {}\nExisting metadata: {}\nWeb snippets:\n{}",
        query,
        serde_json::to_string(&proposal.proposed_metadata).unwrap_or_default(),
        snippet_text
    );

    let body = json!({
        "model": cfg.model_name,
        "temperature": 0.1,
        "response_format": { "type": "json_object" },
        "messages": [
            { "role": "system", "content": "You are an audiobook metadata researcher. Output strict JSON only." },
            { "role": "user", "content": prompt }
        ]
    });

    let Ok(resp) = transport.post_json(&endpoint, &headers, &body) else {
        return proposal;
    };
    let Some(content) = resp
        .get("choices")
        .and_then(Value::as_array)
        .and_then(|arr| arr.first())
        .and_then(|c| c.get("message"))
        .and_then(|m| m.get("content"))
        .and_then(Value::as_str)
    else {
        return proposal;
    };

    let Ok(parsed) = serde_json::from_str::<Value>(strip_json_fences(content)) else {
        return proposal;
    };

    let mut updated = proposal.proposed_metadata.clone();
    let str_field = |k: &str| {
        parsed
            .get(k)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(String::from)
    };
    if updated.title.is_none() {
        updated.title = str_field("title");
    }
    if updated.author.is_none() {
        updated.author = str_field("author");
    }
    if updated.narrator.is_none() {
        updated.narrator = str_field("narrator");
    }
    if updated.series.is_none() {
        updated.series = str_field("series");
    }
    if updated.series_index.is_none() {
        updated.series_index = str_field("seriesIndex");
    }
    if updated.publisher.is_none() {
        updated.publisher = str_field("publisher");
    }
    if updated.blurb.is_none() {
        updated.blurb = str_field("blurb");
    }
    if updated.year.is_none() {
        updated.year = parsed
            .get("year")
            .and_then(Value::as_u64)
            .and_then(|y| u16::try_from(y).ok());
    }

    let default_select = proposal.triage != ResearchTriageStatus::ConflictFound;
    let mut fields = Vec::new();
    let cur = &clues.existing_metadata;
    push_diff(
        &mut fields,
        "title",
        cur.title.clone(),
        updated.title.clone(),
        default_select,
    );
    push_diff(
        &mut fields,
        "subtitle",
        cur.subtitle.clone(),
        updated.subtitle.clone(),
        default_select,
    );
    push_diff(
        &mut fields,
        "author",
        cur.author.clone(),
        updated.author.clone(),
        default_select,
    );
    push_diff(
        &mut fields,
        "narrator",
        cur.narrator.clone(),
        updated.narrator.clone(),
        default_select,
    );
    push_diff(
        &mut fields,
        "series",
        cur.series.clone(),
        updated.series.clone(),
        default_select,
    );
    push_diff(
        &mut fields,
        "seriesIndex",
        cur.series_index.clone(),
        updated.series_index.clone(),
        default_select,
    );
    push_diff(
        &mut fields,
        "year",
        cur.year.map(|y| y.to_string()),
        updated.year.map(|y| y.to_string()),
        default_select,
    );
    push_diff(
        &mut fields,
        "publisher",
        cur.publisher.clone(),
        updated.publisher.clone(),
        default_select,
    );
    push_diff(
        &mut fields,
        "isbn",
        cur.isbn.clone(),
        updated.isbn.clone(),
        default_select,
    );
    push_diff(
        &mut fields,
        "asin",
        cur.asin.clone(),
        updated.asin.clone(),
        default_select,
    );
    push_diff(
        &mut fields,
        "blurb",
        cur.blurb.clone(),
        updated.blurb.clone(),
        default_select,
    );

    proposal.proposed_metadata = updated;
    proposal.fields = fields;
    if !proposal.fields.is_empty() && proposal.confidence < 0.75 {
        proposal.confidence = 0.82;
        if proposal.triage == ResearchTriageStatus::LowConfidence {
            proposal.triage = ResearchTriageStatus::ReadyToReview;
        }
    }
    proposal
}
