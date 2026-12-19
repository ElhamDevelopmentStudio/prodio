# 12: BYOK LLM & Search Provider Settings (OS Keychain + Connection Tester)

**What to build:** Universal OpenAI-compatible BYOK provider form (`Base URL`, `API Key`, `Model Name`), separate web search provider toggle (Tavily, Brave Search, Serper, or built-in book APIs), OS keychain secret storage via `keyring`, token/concurrency guardrails, and a `Test Connection` button reporting latency (ms), Structured Outputs/JSON mode support, and Vision support.

**Blocked by:** 01: Walking Skeleton — Tauri v2 Monochrome Shell, Headless Core & `.abproj` Persistence

**Status:** ready-for-agent

- [ ] OpenAI-compatible client and search provider config support cloud endpoints (OpenAI, OpenRouter, Groq, Together, DeepSeek) and local servers (Ollama, LM Studio)
- [ ] API keys are stored strictly in OS Keychain (`keyring` with mockable secret store seam for tests) and never written to plaintext JSON or `.abproj`
- [ ] `Test Connection` probes latency, JSON/Structured Outputs capability, and Vision capability behind the mockable HTTP seam
- [ ] Settings UI exposes provider presets, search toggle, `Test Connection` capability badges, and token/max-concurrency guardrails
