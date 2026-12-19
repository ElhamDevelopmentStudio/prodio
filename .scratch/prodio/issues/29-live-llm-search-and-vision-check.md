# 29: Live Keychain LLM Synthesis, Web Search Providers & Vision Cover Check

**What to build:** Wire the active OS-Keychain LLM provider into live OpenAI-compatible completions for **AI Book Research** (combining Tavily / Brave Search / Serper / built-in book APIs), **Rewrite Blurb**, and **Vision Cover Sticker/Watermark Check** (flagging retail stickers when the active model supports Vision and degrading gracefully otherwise).

**Blocked by:** None

**Status:** ready-for-agent

- [ ] `search_web_snippets` supports Tavily, Brave Search, and Serper behind `HttpTransport` (using OS Keychain search API key when configured)
- [ ] `llm_rewrite_blurb` and `vision_check_cover_sticker` call the active OpenAI-compatible provider (reading its API key from `OsKeyringStore` in `src-tauri`) with structured JSON parsing and graceful deterministic fallback
- [ ] `CoverStudioTab` and `AiResearchPanel` pass the active provider config from Settings into live Tauri commands so Vision cover scoring and LLM blurb rewriting run live
- [ ] Seam tests verify Tavily/Brave/Serper response parsing, LLM blurb JSON parsing, Vision sticker penalty, and graceful fallback when offline or non-Vision
