use std::collections::HashMap;

use prodio_core::{
    fetch_cover_candidates, rank_cover_candidates, CoverCandidate, HttpTransport, ProdioError,
    Result,
};
use serde_json::{json, Value};

struct MockCoverHttp;

impl HttpTransport for MockCoverHttp {
    fn get_json(&self, url: &str) -> Result<Value> {
        if url.contains("itunes.apple.com") {
            Ok(json!({
                "results": [{
                    "artworkUrl100": "https://is1-ssl.mzstatic.com/image/thumb/100x100bb.jpg"
                }]
            }))
        } else if url.contains("openlibrary.org") {
            Ok(json!({
                "docs": [{"title": "Dune", "cover_i": 999}]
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

#[test]
fn cover_scorer_prefers_clean_square_high_res_and_penalizes_retail_stickers() {
    let ranked = rank_cover_candidates(vec![
        CoverCandidate {
            url: "https://example.com/tall-jacket.jpg".into(),
            source: "OpenLibrary".into(),
            width: 500,
            height: 800,
            has_retail_sticker: None,
            score: 0.0,
            reasons: vec![],
        },
        CoverCandidate {
            url: "https://example.com/sticker-square.jpg".into(),
            source: "Web".into(),
            width: 2400,
            height: 2400,
            has_retail_sticker: Some(true),
            score: 0.0,
            reasons: vec![],
        },
        CoverCandidate {
            url: "https://example.com/clean-square.jpg".into(),
            source: "Audnexus".into(),
            width: 2400,
            height: 2400,
            has_retail_sticker: Some(false),
            score: 0.0,
            reasons: vec![],
        },
        // Duplicate URL should be deduplicated
        CoverCandidate {
            url: "https://example.com/clean-square.jpg".into(),
            source: "Duplicate".into(),
            width: 2400,
            height: 2400,
            has_retail_sticker: Some(false),
            score: 0.0,
            reasons: vec![],
        },
    ]);

    assert_eq!(ranked.len(), 3);
    assert_eq!(ranked[0].url, "https://example.com/clean-square.jpg");
    assert_eq!(ranked[0].score, 100.0);
    assert!(ranked[0].score > ranked[1].score);
}

#[test]
fn cover_finder_upgrades_itunes_artwork_and_ranks_square_first() {
    let candidates = fetch_cover_candidates(&MockCoverHttp, "Dune");
    assert_eq!(candidates.len(), 2);
    assert!(candidates[0].url.contains("1400x1400bb.jpg"));
    assert_eq!(candidates[0].source, "iTunes / Apple Books");
}

struct MockVisionHttp {
    non_vision: bool,
}

impl HttpTransport for MockVisionHttp {
    fn get_json(&self, _url: &str) -> prodio_core::Result<Value> {
        Err(prodio_core::ProdioError::InvalidProject("unused".into()))
    }

    fn post_json(
        &self,
        _url: &str,
        _headers: &HashMap<String, String>,
        body: &Value,
    ) -> prodio_core::Result<Value> {
        if self.non_vision {
            return Err(prodio_core::ProdioError::InvalidProject(
                "HTTP 400: image_url not supported".into(),
            ));
        }
        let serialized = body.to_string();
        let has_sticker = serialized.contains("audible-ribbon");
        Ok(json!({
            "choices": [{
                "message": {
                    "content": format!("{{\"hasSticker\": {has_sticker}}}")
                }
            }]
        }))
    }
}

#[test]
fn vision_cover_check_penalizes_stickers_and_degrades_gracefully_for_non_vision() {
    let cfg = prodio_core::LlmProviderConfig::default();
    let initial = vec![
        CoverCandidate {
            url: "https://example.com/audible-ribbon.jpg".into(),
            source: "Audnexus".into(),
            width: 2400,
            height: 2400,
            has_retail_sticker: None,
            score: 0.0,
            reasons: vec![],
        },
        CoverCandidate {
            url: "https://example.com/clean-cover.jpg".into(),
            source: "iTunes".into(),
            width: 2400,
            height: 2400,
            has_retail_sticker: None,
            score: 0.0,
            reasons: vec![],
        },
    ];

    let ranked = prodio_core::score_covers_with_vision(
        initial.clone(),
        &MockVisionHttp { non_vision: false },
        &cfg,
        Some("sk-vision"),
    );
    assert_eq!(ranked[0].url, "https://example.com/clean-cover.jpg");
    assert_eq!(ranked[0].has_retail_sticker, Some(false));
    assert_eq!(ranked[1].has_retail_sticker, Some(true));
    assert!(ranked[0].score > ranked[1].score);

    // Non-vision models must degrade gracefully without error or false sticker flags
    let degraded = prodio_core::score_covers_with_vision(
        initial,
        &MockVisionHttp { non_vision: true },
        &cfg,
        Some("sk-text-only"),
    );
    assert!(degraded.iter().all(|c| c.has_retail_sticker.is_none()));
}
