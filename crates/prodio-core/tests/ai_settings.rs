use std::collections::HashMap;

use prodio_core::{
    estimate_batch_tokens, test_llm_connection, HttpTransport, InMemorySecretStore,
    LlmProviderConfig, LlmProviderRegistry, ProdioError, Result, SearchProviderKind, SecretStore,
};
use serde_json::{json, Value};

struct MockLlmHttp {
    allow_json_mode: bool,
    allow_vision: bool,
}

impl HttpTransport for MockLlmHttp {
    fn get_json(&self, _url: &str) -> Result<Value> {
        Ok(json!({}))
    }

    fn post_json(
        &self,
        _url: &str,
        _headers: &HashMap<String, String>,
        body: &Value,
    ) -> Result<Value> {
        let s = body.to_string();
        if s.contains("json_object") && !self.allow_json_mode {
            return Err(ProdioError::InvalidProject("json mode unsupported".into()));
        }
        if s.contains("image_url") && !self.allow_vision {
            return Err(ProdioError::InvalidProject("vision unsupported".into()));
        }
        Ok(json!({"choices": [{"message": {"content": "{\"ok\":true}"}}]}))
    }
}

#[test]
fn secrets_live_in_secret_store_and_never_serialize_into_config_json() {
    let store = InMemorySecretStore::default();
    store
        .set_secret("llm_api_key", "sk-super-secret-123")
        .expect("set secret");
    assert_eq!(
        store.get_secret("llm_api_key").expect("get").as_deref(),
        Some("sk-super-secret-123")
    );

    let cfg = LlmProviderConfig {
        preset_name: "OpenRouter".into(),
        base_url: "https://openrouter.ai/api/v1".into(),
        model_name: "anthropic/claude-3.5-sonnet".into(),
        search_provider: SearchProviderKind::Tavily,
        max_concurrent_requests: 4,
    };
    let serialized = serde_json::to_string(&cfg).expect("serialize");
    assert!(!serialized.contains("sk-super-secret-123"));
    assert_eq!(estimate_batch_tokens(10, false), 18_000);
}

#[test]
fn connection_tester_reports_structured_outputs_and_vision_capabilities() {
    let cfg = LlmProviderConfig::default();
    let full = test_llm_connection(
        &cfg,
        Some("sk-test"),
        &MockLlmHttp {
            allow_json_mode: true,
            allow_vision: true,
        },
    );
    assert!(full.reachable);
    assert!(full.supports_structured_outputs);
    assert!(full.supports_vision);

    let text_only = test_llm_connection(
        &cfg,
        Some("sk-test"),
        &MockLlmHttp {
            allow_json_mode: true,
            allow_vision: false,
        },
    );
    assert!(text_only.reachable);
    assert!(text_only.supports_structured_outputs);
    assert!(!text_only.supports_vision);
}

#[test]
fn provider_registry_supports_multiple_named_providers_with_strictly_one_active() {
    let mut reg = LlmProviderRegistry::new();
    let p1 = reg.add_provider(
        "Work OpenAI",
        "OpenAI",
        "https://api.openai.com/v1",
        "gpt-4o-mini",
        true,
    );
    let p2 = reg.add_provider(
        "Local Ollama",
        "Ollama",
        "http://localhost:11434/v1",
        "qwen2.5:14b",
        false,
    );

    assert_eq!(reg.providers.len(), 2);
    assert_eq!(
        reg.active_provider().map(|p| p.id.as_str()),
        Some(p1.id.as_str())
    );

    reg.set_active(&p2.id).expect("switch active");
    assert_eq!(
        reg.active_provider().map(|p| p.name.as_str()),
        Some("Local Ollama")
    );

    reg.remove_provider(&p2.id);
    assert_eq!(
        reg.active_provider().map(|p| p.id.as_str()),
        Some(p1.id.as_str())
    );
}
