use std::collections::HashMap;
use std::path::Path;
use std::time::Duration;

use lofty::file::TaggedFileExt;
use lofty::probe::Probe;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{Metadata, ProdioError, Result};

pub trait HttpTransport: Send + Sync {
    fn get_json(&self, url: &str) -> Result<Value>;
    fn get_json_with_headers(&self, url: &str, headers: &HashMap<String, String>) -> Result<Value> {
        let _ = headers;
        self.get_json(url)
    }
    fn post_json(
        &self,
        url: &str,
        headers: &HashMap<String, String>,
        body: &Value,
    ) -> Result<Value>;
}

pub struct ReqwestHttpTransport {
    client: reqwest::blocking::Client,
}

impl ReqwestHttpTransport {
    pub fn new() -> Result<Self> {
        let client = reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(15))
            .user_agent("Prodio/0.1 (Desktop Audiobook Studio)")
            .build()
            .map_err(|e| ProdioError::InvalidProject(format!("http client init failed: {e}")))?;
        Ok(Self { client })
    }
}

impl HttpTransport for ReqwestHttpTransport {
    fn get_json(&self, url: &str) -> Result<Value> {
        let resp = self
            .client
            .get(url)
            .send()
            .map_err(|e| ProdioError::InvalidProject(format!("HTTP GET failed: {e}")))?;
        let status = resp.status();
        if !status.is_success() {
            return Err(ProdioError::InvalidProject(format!(
                "HTTP GET {url} returned status {status}"
            )));
        }
        resp.json::<Value>()
            .map_err(|e| ProdioError::InvalidProject(format!("Invalid JSON response: {e}")))
    }

    fn get_json_with_headers(&self, url: &str, headers: &HashMap<String, String>) -> Result<Value> {
        let mut req = self.client.get(url);
        for (k, v) in headers {
            req = req.header(k, v);
        }
        let resp = req
            .send()
            .map_err(|e| ProdioError::InvalidProject(format!("HTTP GET failed: {e}")))?;
        let status = resp.status();
        if !status.is_success() {
            return Err(ProdioError::InvalidProject(format!(
                "HTTP GET {url} returned status {status}"
            )));
        }
        resp.json::<Value>()
            .map_err(|e| ProdioError::InvalidProject(format!("Invalid JSON response: {e}")))
    }

    fn post_json(
        &self,
        url: &str,
        headers: &HashMap<String, String>,
        body: &Value,
    ) -> Result<Value> {
        let mut req = self.client.post(url).json(body);
        for (k, v) in headers {
            req = req.header(k, v);
        }
        let resp = req
            .send()
            .map_err(|e| ProdioError::InvalidProject(format!("HTTP POST failed: {e}")))?;
        let status = resp.status();
        if !status.is_success() {
            let err_body = resp.text().unwrap_or_default();
            return Err(ProdioError::InvalidProject(format!(
                "HTTP {status}: {}",
                err_body.chars().take(180).collect::<String>()
            )));
        }
        resp.json::<Value>()
            .map_err(|e| ProdioError::InvalidProject(format!("Invalid JSON response: {e}")))
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum MetadataSource {
    Audnexus,
    OpenLibrary,
    GoogleBooks,
    Hardcover,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MetadataCandidate {
    pub source: MetadataSource,
    pub source_url: String,
    pub metadata: Metadata,
    pub cover_url: Option<String>,
    pub runtime_secs: Option<u64>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MetadataProfile {
    pub id: String,
    pub name: String,
    pub publisher: Option<String>,
    pub copyright: Option<String>,
    pub encoded_by: Option<String>,
    pub platform_url: Option<String>,
    pub default_genres: Vec<String>,
    pub title_template: Option<String>,
}

pub fn expand_tokens(template: &str, meta: &Metadata) -> String {
    let mut out = template.to_string();
    let pairs = [
        ("{Title}", meta.title.as_deref().unwrap_or("")),
        ("{Subtitle}", meta.subtitle.as_deref().unwrap_or("")),
        ("{Author}", meta.author.as_deref().unwrap_or("")),
        ("{Narrator}", meta.narrator.as_deref().unwrap_or("")),
        ("{Series}", meta.series.as_deref().unwrap_or("")),
        ("{SeriesIndex}", meta.series_index.as_deref().unwrap_or("")),
        ("{Publisher}", meta.publisher.as_deref().unwrap_or("")),
    ];
    for (token, val) in pairs {
        out = out.replace(token, val);
    }
    if let Some(y) = meta.year {
        out = out.replace("{Year}", &y.to_string());
    } else {
        out = out.replace("{Year}", "");
    }
    out.trim().to_string()
}

pub fn apply_metadata_profile(meta: &Metadata, profile: &MetadataProfile) -> Metadata {
    let mut out = meta.clone();
    if let Some(pub_name) = &profile.publisher {
        if !pub_name.is_empty() {
            out.publisher = Some(pub_name.clone());
        }
    }
    for g in &profile.default_genres {
        if !out
            .genres
            .iter()
            .any(|existing| existing.eq_ignore_ascii_case(g))
        {
            out.genres.push(g.clone());
        }
    }
    if let Some(tmpl) = &profile.title_template {
        if !tmpl.trim().is_empty() {
            out.title = Some(expand_tokens(tmpl, &out));
        }
    }
    out
}

pub fn clean_slate_strip_tags(path: &Path) -> Result<usize> {
    let tagged = Probe::open(path)
        .map_err(|e| ProdioError::InvalidProject(format!("open audio failed: {e}")))?
        .read()
        .map_err(|e| ProdioError::InvalidProject(format!("read tags failed: {e}")))?;

    let tag_types: Vec<_> = tagged.tags().iter().map(|t| t.tag_type()).collect();
    let mut removed = 0usize;
    for tt in tag_types {
        tt.remove_from_path(path)
            .map_err(|e| ProdioError::InvalidProject(format!("strip tag failed: {e}")))?;
        removed += 1;
    }
    Ok(removed)
}

pub fn fetch_metadata_candidates(
    transport: &dyn HttpTransport,
    title_or_id: &str,
) -> Vec<MetadataCandidate> {
    let mut out = Vec::new();
    let encoded = title_or_id.replace(' ', "+");

    // 1. Audnexus (by ASIN if 10-char alphanumeric)
    if title_or_id.len() == 10 && title_or_id.chars().all(|c| c.is_ascii_alphanumeric()) {
        let url = format!("https://api.audnex.us/books/{title_or_id}");
        if let Ok(json) = transport.get_json(&url) {
            if let Some(title) = json.get("title").and_then(Value::as_str) {
                let author = json
                    .get("authors")
                    .and_then(Value::as_array)
                    .and_then(|a| a.first())
                    .and_then(|v| v.get("name"))
                    .and_then(Value::as_str)
                    .map(String::from);
                let narrator = json
                    .get("narrators")
                    .and_then(Value::as_array)
                    .and_then(|a| a.first())
                    .and_then(|v| v.get("name"))
                    .and_then(Value::as_str)
                    .map(String::from);
                let runtime_secs = json
                    .get("runtimeLengthMin")
                    .and_then(Value::as_u64)
                    .map(|m| m * 60);
                out.push(MetadataCandidate {
                    source: MetadataSource::Audnexus,
                    source_url: url,
                    cover_url: json.get("image").and_then(Value::as_str).map(String::from),
                    runtime_secs,
                    metadata: Metadata {
                        title: Some(title.to_string()),
                        subtitle: json
                            .get("subtitle")
                            .and_then(Value::as_str)
                            .map(String::from),
                        author,
                        narrator,
                        publisher: json
                            .get("publisherName")
                            .and_then(Value::as_str)
                            .map(String::from),
                        asin: Some(title_or_id.to_string()),
                        blurb: json
                            .get("summary")
                            .and_then(Value::as_str)
                            .map(String::from),
                        ..Default::default()
                    },
                });
            }
        }
    }

    // 2. Open Library
    let ol_url = format!("https://openlibrary.org/search.json?q={encoded}&limit=3");
    if let Ok(json) = transport.get_json(&ol_url) {
        if let Some(docs) = json.get("docs").and_then(Value::as_array) {
            if let Some(doc) = docs.first() {
                if let Some(title) = doc.get("title").and_then(Value::as_str) {
                    let cover_url = doc
                        .get("cover_i")
                        .and_then(Value::as_u64)
                        .map(|id| format!("https://covers.openlibrary.org/b/id/{id}-L.jpg"));
                    out.push(MetadataCandidate {
                        source: MetadataSource::OpenLibrary,
                        source_url: ol_url,
                        cover_url,
                        runtime_secs: None,
                        metadata: Metadata {
                            title: Some(title.to_string()),
                            author: doc
                                .get("author_name")
                                .and_then(Value::as_array)
                                .and_then(|a| a.first())
                                .and_then(Value::as_str)
                                .map(String::from),
                            year: doc
                                .get("first_publish_year")
                                .and_then(Value::as_u64)
                                .map(|y| y as u16),
                            isbn: doc
                                .get("isbn")
                                .and_then(Value::as_array)
                                .and_then(|a| a.first())
                                .and_then(Value::as_str)
                                .map(String::from),
                            ..Default::default()
                        },
                    });
                }
            }
        }
    }

    // 3. Google Books
    let gb_url = format!("https://www.googleapis.com/books/v1/volumes?q={encoded}&maxResults=3");
    if let Ok(json) = transport.get_json(&gb_url) {
        if let Some(items) = json.get("items").and_then(Value::as_array) {
            if let Some(vol) = items.first().and_then(|i| i.get("volumeInfo")) {
                if let Some(title) = vol.get("title").and_then(Value::as_str) {
                    out.push(MetadataCandidate {
                        source: MetadataSource::GoogleBooks,
                        source_url: gb_url,
                        cover_url: vol
                            .get("imageLinks")
                            .and_then(|l| l.get("thumbnail"))
                            .and_then(Value::as_str)
                            .map(String::from),
                        runtime_secs: None,
                        metadata: Metadata {
                            title: Some(title.to_string()),
                            subtitle: vol
                                .get("subtitle")
                                .and_then(Value::as_str)
                                .map(String::from),
                            author: vol
                                .get("authors")
                                .and_then(Value::as_array)
                                .and_then(|a| a.first())
                                .and_then(Value::as_str)
                                .map(String::from),
                            publisher: vol
                                .get("publisher")
                                .and_then(Value::as_str)
                                .map(String::from),
                            blurb: vol
                                .get("description")
                                .and_then(Value::as_str)
                                .map(String::from),
                            ..Default::default()
                        },
                    });
                }
            }
        }
    }

    out
}
