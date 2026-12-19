use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Instant;

use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

use crate::{HttpTransport, ProdioError, Result};

const KEYRING_SERVICE: &str = "app.prodio.desktop";

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum SearchProviderKind {
    BuiltInBookApis,
    Tavily,
    BraveSearch,
    Serper,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LlmProviderConfig {
    pub preset_name: String,
    pub base_url: String,
    pub model_name: String,
    pub search_provider: SearchProviderKind,
    pub max_concurrent_requests: usize,
}

impl Default for LlmProviderConfig {
    fn default() -> Self {
        Self {
            preset_name: "OpenAI".to_string(),
            base_url: "https://api.openai.com/v1".to_string(),
            model_name: "gpt-4o-mini".to_string(),
            search_provider: SearchProviderKind::BuiltInBookApis,
            max_concurrent_requests: 3,
        }
    }
}

pub trait SecretStore: Send + Sync {
    fn set_secret(&self, key: &str, secret: &str) -> Result<()>;
    fn get_secret(&self, key: &str) -> Result<Option<String>>;
    fn delete_secret(&self, key: &str) -> Result<()>;
}

pub struct OsKeyringStore;

impl SecretStore for OsKeyringStore {
    fn set_secret(&self, key: &str, secret: &str) -> Result<()> {
        let entry = keyring::Entry::new(KEYRING_SERVICE, key)
            .map_err(|e| ProdioError::InvalidProject(format!("keyring init failed: {e}")))?;
        entry
            .set_password(secret)
            .map_err(|e| ProdioError::InvalidProject(format!("keyring set failed: {e}")))?;
        Ok(())
    }

    fn get_secret(&self, key: &str) -> Result<Option<String>> {
        let entry = keyring::Entry::new(KEYRING_SERVICE, key)
            .map_err(|e| ProdioError::InvalidProject(format!("keyring init failed: {e}")))?;
        match entry.get_password() {
            Ok(pw) => Ok(Some(pw)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(ProdioError::InvalidProject(format!(
                "keyring get failed: {e}"
            ))),
        }
    }

    fn delete_secret(&self, key: &str) -> Result<()> {
        let entry = keyring::Entry::new(KEYRING_SERVICE, key)
            .map_err(|e| ProdioError::InvalidProject(format!("keyring init failed: {e}")))?;
        match entry.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(ProdioError::InvalidProject(format!(
                "keyring delete failed: {e}"
            ))),
        }
    }
}

#[derive(Default)]
pub struct InMemorySecretStore {
    inner: Mutex<HashMap<String, String>>,
}

impl SecretStore for InMemorySecretStore {
    fn set_secret(&self, key: &str, secret: &str) -> Result<()> {
        if let Ok(mut map) = self.inner.lock() {
            map.insert(key.to_string(), secret.to_string());
        }
        Ok(())
    }

    fn get_secret(&self, key: &str) -> Result<Option<String>> {
        Ok(self.inner.lock().ok().and_then(|map| map.get(key).cloned()))
    }

    fn delete_secret(&self, key: &str) -> Result<()> {
        if let Ok(mut map) = self.inner.lock() {
            map.remove(key);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ConnectionTestReport {
    pub reachable: bool,
    pub latency_ms: u64,
    pub supports_structured_outputs: bool,
    pub supports_vision: bool,
    pub error: Option<String>,
}

pub fn estimate_batch_tokens(book_count: usize, include_chapter_naming: bool) -> u64 {
    let per_book = if include_chapter_naming { 4_500 } else { 1_800 };
    (book_count as u64) * per_book
}

pub fn test_llm_connection(
    config: &LlmProviderConfig,
    api_key: Option<&str>,
    transport: &dyn HttpTransport,
) -> ConnectionTestReport {
    let url = format!("{}/chat/completions", config.base_url.trim_end_matches('/'));
    let mut headers = HashMap::new();
    if let Some(key) = api_key {
        if !key.trim().is_empty() {
            headers.insert("Authorization".to_string(), format!("Bearer {key}"));
        }
    }

    let started = Instant::now();
    let json_probe = json!({
        "model": config.model_name,
        "messages": [{"role": "user", "content": "Return {\"ok\":true}"}],
        "response_format": {"type": "json_object"},
        "max_tokens": 16
    });

    let structured_res = transport.post_json(&url, &headers, &json_probe);
    let latency_ms = started.elapsed().as_millis() as u64;

    let (reachable, supports_structured_outputs, err_msg) = match structured_res {
        Ok(_) => (true, true, None),
        Err(e) => {
            // Fall back to plain chat ping to distinguish unreachable vs no JSON mode
            let plain_probe = json!({
                "model": config.model_name,
                "messages": [{"role": "user", "content": "ping"}],
                "max_tokens": 8
            });
            match transport.post_json(&url, &headers, &plain_probe) {
                Ok(_) => (true, false, None),
                Err(_) => (false, false, Some(e.to_string())),
            }
        }
    };

    if !reachable {
        return ConnectionTestReport {
            reachable: false,
            latency_ms,
            supports_structured_outputs: false,
            supports_vision: false,
            error: err_msg,
        };
    }

    // 1x1 transparent PNG data URI vision probe
    let vision_probe = json!({
        "model": config.model_name,
        "messages": [{
            "role": "user",
            "content": [
                {"type": "text", "text": "ok?"},
                {"type": "image_url", "image_url": {"url": "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNkYAAAAAYAAjCB0C8AAAAASUVORK5CYII="}}
            ]
        }],
        "max_tokens": 8
    });
    let supports_vision = transport.post_json(&url, &headers, &vision_probe).is_ok();

    ConnectionTestReport {
        reachable: true,
        latency_ms,
        supports_structured_outputs,
        supports_vision,
        error: None,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct NamedLlmProvider {
    pub id: String,
    pub name: String,
    pub preset_name: String,
    pub base_url: String,
    pub model_name: String,
    pub has_api_key: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LlmProviderRegistry {
    pub providers: Vec<NamedLlmProvider>,
    pub active_provider_id: Option<String>,
    pub search_provider: Option<SearchProviderKind>,
    pub max_concurrent_requests: usize,
}

impl LlmProviderRegistry {
    pub fn new() -> Self {
        Self {
            providers: Vec::new(),
            active_provider_id: None,
            search_provider: Some(SearchProviderKind::BuiltInBookApis),
            max_concurrent_requests: 3,
        }
    }

    pub fn add_provider(
        &mut self,
        name: impl Into<String>,
        preset_name: impl Into<String>,
        base_url: impl Into<String>,
        model_name: impl Into<String>,
        has_api_key: bool,
    ) -> NamedLlmProvider {
        let provider = NamedLlmProvider {
            id: Uuid::new_v4().to_string(),
            name: name.into(),
            preset_name: preset_name.into(),
            base_url: base_url.into(),
            model_name: model_name.into(),
            has_api_key,
        };
        if self.active_provider_id.is_none() {
            self.active_provider_id = Some(provider.id.clone());
        }
        self.providers.push(provider.clone());
        provider
    }

    pub fn set_active(&mut self, id: &str) -> Result<()> {
        if !self.providers.iter().any(|p| p.id == id) {
            return Err(ProdioError::InvalidProject(format!(
                "LLM provider '{id}' not found"
            )));
        }
        self.active_provider_id = Some(id.to_string());
        Ok(())
    }

    pub fn active_provider(&self) -> Option<&NamedLlmProvider> {
        let active_id = self.active_provider_id.as_deref()?;
        self.providers.iter().find(|p| p.id == active_id)
    }

    pub fn remove_provider(&mut self, id: &str) -> Option<NamedLlmProvider> {
        let pos = self.providers.iter().position(|p| p.id == id)?;
        let removed = self.providers.remove(pos);
        if self.active_provider_id.as_deref() == Some(id) {
            self.active_provider_id = self.providers.first().map(|p| p.id.clone());
        }
        Some(removed)
    }
}
