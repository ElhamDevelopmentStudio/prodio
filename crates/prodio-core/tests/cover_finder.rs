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
