---
type: feature
id: "10-llm-packaging-assistant"
title: "Additional LLM Packaging Features"
description: "Smart chapter naming from transcripts, blurb rewriter, genre/tag normalization, intro script generator, and batch AI review queue"
status: verified
priority: "P2"
crates: [whisper-rs, reqwest, serde, tokio]
---

# 10 - Additional LLM Packaging Features

## Goal
Automate repetitive editorial packaging work across single books and batches: naming generic chapters from opening audio, rewriting blurbs to house style, normalizing genres/tags to a controlled vocabulary, drafting intro scripts, and triaging batch AI research.

## Requirements
- **Smart Chapter Naming:** For generic `Chapter 01`/`02` or auto-split chapters, transcribe the first 10s of each chapter via `whisper-rs` and prompt the LLM for clean titles (e.g. `Chapter 1: A Looming Shadow`).
- **Blurb Rewriter & Marketing Copy:** One-click rewrite of scraped publisher blurbs into platform house style (2-3 punchy sentences, strip competitor mentions, generate a 1-sentence tagline).
- **Content Advisory & Tag Normalization:** Map messy scraped genres/tags into the platform's exact controlled vocabulary.
- **Intro Script Generator:** Draft a spoken intro script from verified metadata (Title, Author, Volume #) matching the reusable platform intro template, ready for TTS or recording.
- **Batch Review Queue ("Research All"):** Run **"AI Research Selected"** across multiple untagged books and surface status badges (`Ready to Review`, `Low Confidence - Needs Check`, `Conflict Found`) for rapid confirmation.

## Toolchain & Crates
- `whisper-rs` for fast 10s chapter-opening transcription.
- OpenAI-compatible structured output client & concurrency semaphore from [07-llm-and-search-settings.md](07-llm-and-search-settings.md).
- Diff/review UI patterns from [08-ai-book-identification.md](08-ai-book-identification.md).
- See [toolchain.md](../_shared/toolchain.md).

## Acceptance Criteria
- [ ] Smart Chapter Naming proposes editable chapter titles without mutating timestamps.
- [ ] Blurb Rewriter and Genre Normalizer strictly conform to user-defined house-style and controlled-vocabulary schemas.
- [ ] Batch "AI Research Selected" respects concurrency limits and assigns clear triage badges for every book.

## Linked Artifacts
- Design / ADR: [01_design](../stages/01_design/CONTEXT.md)
