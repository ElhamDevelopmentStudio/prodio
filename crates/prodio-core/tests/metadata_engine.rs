use std::collections::HashMap;
use std::process::Command;

use lofty::file::TaggedFileExt;
use prodio_core::{
    apply_metadata_profile, clean_slate_strip_tags, expand_tokens, fetch_metadata_candidates,
    HttpTransport, Metadata, MetadataProfile, MetadataSource, ProdioError, Result,
};
use serde_json::{json, Value};
use tempfile::tempdir;

struct FakeHttp {
    responses: HashMap<String, Value>,
}

impl HttpTransport for FakeHttp {
    fn get_json(&self, url: &str) -> Result<Value> {
        for (needle, val) in &self.responses {
            if url.contains(needle) {
                return Ok(val.clone());
            }
        }
        Err(ProdioError::InvalidProject(format!("no mock for {url}")))
    }

    fn post_json(
        &self,
        url: &str,
        _headers: &HashMap<String, String>,
        _body: &Value,
    ) -> Result<Value> {
        self.get_json(url)
    }
}

#[test]
fn fetches_and_maps_candidates_from_audnexus_openlibrary_and_google_books() {
    let mut responses = HashMap::new();
    responses.insert(
        "api.audnex.us".to_string(),
        json!({
            "title": "Dune",
            "authors": [{"name": "Frank Herbert"}],
            "narrators": [{"name": "Scott Brick"}],
            "runtimeLengthMin": 1262,
            "publisherName": "Macmillan Audio",
            "image": "https://cdn.example/dune.jpg"
        }),
    );
    responses.insert(
        "openlibrary.org".to_string(),
        json!({
            "docs": [{
                "title": "Dune",
                "author_name": ["Frank Herbert"],
                "first_publish_year": 1965,
                "cover_i": 12345
            }]
        }),
    );
    responses.insert(
        "googleapis.com".to_string(),
        json!({
            "items": [{
                "volumeInfo": {
                    "title": "Dune",
                    "authors": ["Frank Herbert"],
                    "publisher": "Ace",
                    "description": "Set on the desert planet Arrakis."
                }
            }]
        }),
    );

    let http = FakeHttp { responses };
    let candidates = fetch_metadata_candidates(&http, "B002V1OF70");
    assert_eq!(candidates.len(), 3);
    assert_eq!(candidates[0].source, MetadataSource::Audnexus);
    assert_eq!(candidates[0].runtime_secs, Some(1262 * 60));
    assert_eq!(
        candidates[0].metadata.narrator.as_deref(),
        Some("Scott Brick")
    );
    assert_eq!(candidates[1].source, MetadataSource::OpenLibrary);
    assert_eq!(candidates[1].metadata.year, Some(1965));
    assert_eq!(candidates[2].source, MetadataSource::GoogleBooks);
}

#[test]
fn applies_metadata_profile_and_expands_dynamic_tokens() {
    let base = Metadata {
        title: Some("Dune".into()),
        series: Some("Dune Chronicles".into()),
        series_index: Some("1".into()),
        author: Some("Frank Herbert".into()),
        ..Default::default()
    };
    let profile = MetadataProfile {
        id: "house".into(),
        name: "Prodio House".into(),
        publisher: Some("Prodio Press".into()),
        default_genres: vec!["Audiobook".into(), "Sci-Fi".into()],
        title_template: Some("{Series} - Book {SeriesIndex}: {Title}".into()),
        ..Default::default()
    };

    assert_eq!(
        expand_tokens("{Series} - Book {SeriesIndex}: {Title}", &base),
        "Dune Chronicles - Book 1: Dune"
    );
    let applied = apply_metadata_profile(&base, &profile);
    assert_eq!(
        applied.title.as_deref(),
        Some("Dune Chronicles - Book 1: Dune")
    );
    assert_eq!(applied.publisher.as_deref(), Some("Prodio Press"));
    assert_eq!(applied.genres, vec!["Audiobook", "Sci-Fi"]);
}

#[test]
fn clean_slate_strips_legacy_tags_losslessly() {
    let dir = tempdir().expect("tempdir");
    let mp3 = dir.path().join("tagged.mp3");

    let status = Command::new("ffmpeg")
        .args([
            "-y",
            "-v",
            "error",
            "-f",
            "lavfi",
            "-i",
            "anullsrc=r=44100:cl=mono",
            "-t",
            "0.4",
            "-c:a",
            "libmp3lame",
            "-metadata",
            "title=Pirated Scene Release",
            "-metadata",
            "comment=http://junk-tracker.invalid",
        ])
        .arg(&mp3)
        .status()
        .expect("run ffmpeg");
    assert!(status.success());

    let before = lofty::read_from_path(&mp3).expect("read before");
    assert!(before.primary_tag().is_some());

    let stripped = clean_slate_strip_tags(&mp3).expect("strip tags");
    assert!(stripped >= 1);

    let after = lofty::read_from_path(&mp3).expect("read after");
    assert!(after.primary_tag().is_none());
}
