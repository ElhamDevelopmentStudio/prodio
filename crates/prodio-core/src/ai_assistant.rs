use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio::sync::Semaphore;

use crate::ai_research::strip_json_fences;
use crate::{
    extract_book_clues, extract_spoken_chapter_title, research_book, Book, Chapter, HttpTransport,
    LlmProviderConfig, Metadata, ResearchProposal, SpeechTranscriber,
};

pub fn smart_name_chapters(
    audio_path: &Path,
    chapters: &[Chapter],
    transcriber: &dyn SpeechTranscriber,
) -> Vec<Chapter> {
    chapters
        .iter()
        .map(|ch| {
            let mut updated = ch.clone();
            if let Ok(transcript) = transcriber.transcribe_window(audio_path, ch.start_ms, 10_000) {
                if let Some(clean_title) = extract_spoken_chapter_title(&transcript) {
                    updated.title = clean_title;
                }
            }
            // Timestamps are strictly preserved
            updated.start_ms = ch.start_ms;
            updated.end_ms = ch.end_ms;
            updated
        })
        .collect()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BlurbRewrite {
    pub blurb: String,
    pub tagline: String,
}

pub fn rewrite_blurb_house_style(raw_blurb: &str, competitor_terms: &[&str]) -> BlurbRewrite {
    let mut cleaned = raw_blurb.to_string();
    for term in competitor_terms {
        if !term.is_empty() {
            cleaned = cleaned.replace(term, "");
        }
    }
    let sentences: Vec<String> = cleaned
        .split(['.', '!', '?'])
        .map(|s| s.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|s| !s.is_empty())
        .collect();

    let kept: Vec<String> = sentences.iter().take(3).map(|s| format!("{s}.")).collect();
    let blurb = kept.join(" ");
    let tagline = sentences
        .first()
        .map(|s| format!("{s}."))
        .unwrap_or_default();

    BlurbRewrite { blurb, tagline }
}

/// Calls the active OpenAI-compatible LLM provider to rewrite a publisher blurb into
/// punchy 2-3 sentence house style + 1-sentence tagline. Falls back deterministically
/// to `rewrite_blurb_house_style` when offline, unconfigured, or on invalid JSON.
pub fn llm_rewrite_blurb(
    transport: &dyn HttpTransport,
    config: &LlmProviderConfig,
    api_key: Option<&str>,
    raw_blurb: &str,
    competitor_terms: &[&str],
) -> BlurbRewrite {
    let fallback = || rewrite_blurb_house_style(raw_blurb, competitor_terms);
    let is_local = config.base_url.contains("localhost") || config.base_url.contains("127.0.0.1");
    if api_key.map(str::trim).filter(|k| !k.is_empty()).is_none() && !is_local {
        return fallback();
    }

    let endpoint = format!("{}/chat/completions", config.base_url.trim_end_matches('/'));
    let mut headers = HashMap::new();
    if let Some(key) = api_key.map(str::trim).filter(|k| !k.is_empty()) {
        headers.insert("Authorization".to_string(), format!("Bearer {key}"));
    }

    let body = json!({
        "model": config.model_name,
        "temperature": 0.3,
        "response_format": { "type": "json_object" },
        "messages": [
            {
                "role": "system",
                "content": "Rewrite audiobook blurbs into crisp house style (2-3 punchy sentences, no retailer/competitor mentions) and a 1-sentence tagline. Respond ONLY with JSON: {\"blurb\":\"...\",\"tagline\":\"...\"}."
            },
            { "role": "user", "content": raw_blurb }
        ]
    });

    let Ok(resp) = transport.post_json(&endpoint, &headers, &body) else {
        return fallback();
    };
    let Some(content) = resp
        .get("choices")
        .and_then(Value::as_array)
        .and_then(|arr| arr.first())
        .and_then(|c| c.get("message"))
        .and_then(|m| m.get("content"))
        .and_then(Value::as_str)
    else {
        return fallback();
    };

    match serde_json::from_str::<BlurbRewrite>(strip_json_fences(content)) {
        Ok(rewritten) if !rewritten.blurb.trim().is_empty() => rewritten,
        _ => fallback(),
    }
}

pub fn normalize_genres(raw_genres: &[String], controlled_vocab: &[String]) -> Vec<String> {
    let mut matched = Vec::new();
    for raw in raw_genres {
        let lower = raw.to_ascii_lowercase();
        for canonical in controlled_vocab {
            let canon_lower = canonical.to_ascii_lowercase();
            let is_match = lower == canon_lower
                || lower.contains(&canon_lower)
                || (canon_lower == "science fiction"
                    && (lower.contains("sci-fi") || lower.contains("scifi")))
                || (canon_lower == "non-fiction" && lower.contains("nonfiction"));
            if is_match && !matched.contains(canonical) {
                matched.push(canonical.clone());
            }
        }
    }
    matched
}

pub fn generate_intro_script(
    platform_name: &str,
    metadata: &Metadata,
    volume_label: Option<&str>,
) -> String {
    let title = metadata.title.as_deref().unwrap_or("this audiobook");
    let author = metadata.author.as_deref().unwrap_or("an acclaimed author");
    let narrator_clause = metadata
        .narrator
        .as_deref()
        .map(|n| format!(", narrated by {n}"))
        .unwrap_or_default();
    let vol_clause = volume_label
        .filter(|v| !v.trim().is_empty())
        .map(|v| format!(" — {v}"))
        .unwrap_or_default();

    format!("This is {platform_name}. You are listening to {title}{vol_clause}, written by {author}{narrator_clause}.")
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BatchResearchItem {
    pub book_id: String,
    pub proposal: ResearchProposal,
}

pub async fn batch_research_books(
    books: Vec<Book>,
    transport: Arc<dyn HttpTransport>,
    max_concurrency: usize,
) -> Vec<BatchResearchItem> {
    let sem = Arc::new(Semaphore::new(max_concurrency.max(1)));
    let mut handles = Vec::with_capacity(books.len());

    for book in books {
        let permit = Arc::clone(&sem).acquire_owned().await;
        let http = Arc::clone(&transport);
        handles.push(tokio::spawn(async move {
            let _permit = permit;
            let clues = extract_book_clues(&book, None);
            let proposal = research_book(&clues, http.as_ref());
            BatchResearchItem {
                book_id: book.id,
                proposal,
            }
        }));
    }

    let mut results = Vec::with_capacity(handles.len());
    for h in handles {
        if let Ok(item) = h.await {
            results.push(item);
        }
    }
    results
}
