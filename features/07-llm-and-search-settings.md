---
type: feature
id: "07-llm-and-search-settings"
title: "LLM & Search Provider Settings (BYOK)"
description: "OpenAI-compatible endpoint config, web search provider toggle, OS keychain secret storage, connection tester, and token/rate guardrails"
status: verified
priority: "P1"
crates: [keyring, reqwest, serde, schemars, tokio]
---

# 07 - LLM & Search Provider Settings (BYOK)

## Goal
Allow users to bring their own OpenAI-compatible LLM and live web search providers with OS-native keychain secret storage, one-click capability/latency testing, and batch token/concurrency guardrails.

## Requirements
- **OpenAI-Compatible Endpoint Preset:** Universal configuration form (`Base URL`, `API Key`, `Model Name`) supporting OpenAI, OpenRouter, Groq, Together, DeepSeek, Ollama, and LM Studio.
- **Search Tool Integration:** Separate toggle for live web search (Tavily, Brave Search, Serper, or built-in Open Library / Google Books / Audnexus fetcher) to prevent hallucinated ISBNs or blurbs.
- **OS Keychain Storage:** Store API keys securely via Rust's `keyring` crate (macOS Keychain, Windows Credential Manager, Linux Secret Service) — never in plaintext JSON.
- **Connection Tester ("Test Connection"):** Sends a lightweight probe (plus optional search ping) and reports latency (ms), **Structured Outputs / JSON mode** support, and **Vision** support (for cover inspection).
- **Cost & Token Guardrails:** Estimated token usage per batch and a "Max concurrent AI requests" slider enforced via Tokio semaphore.

## Toolchain & Crates
- `keyring` for OS keychain secret storage.
- `reqwest` + `serde` + `schemars` for OpenAI-compatible chat/vision/structured-output probes and search APIs.
- `tokio::sync::Semaphore` for concurrent AI request limiting.
- See [toolchain.md](../_shared/toolchain.md).

## Acceptance Criteria
- [ ] API keys are written to and read from the OS keychain and never appear in `.abproj`, settings JSON, or logs.
- [ ] "Test Connection" accurately reports latency, JSON/structured-output capability, and vision capability.
- [ ] Batch AI runs respect the configured max-concurrency limit and surface estimated token counts.

## Linked Artifacts
- Design / ADR: [01_design](../stages/01_design/CONTEXT.md)
