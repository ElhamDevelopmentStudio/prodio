---
type: feature
id: "08-ai-book-identification"
title: "AI Book Identification & Metadata Research"
description: "Multi-signal clue extraction (tags, runtime, Whisper intro), live search cross-verification, and side-by-side diff confirmation UI"
status: verified
priority: "P1"
crates: [lofty, whisper-rs, reqwest, serde]
---

# 08 - AI Book Identification & Metadata Research

## Goal
Identify messy or untagged audiobooks using multi-signal local clues plus live web/book-API cross-verification, and present every proposed metadata change in a transparent side-by-side diff UI with source links and per-field approval.

## Requirements
- **Multi-Signal Identification:** Extract folder name, filenames, total duration, stray ID3/MP4 tags, and optionally transcribe the first 30-60s locally via `whisper-rs` to capture spoken titles/authors/narrators.
- **Web Search + Cross-Verification:** LLM queries configured search providers plus Audnexus/Google Books/Open Library APIs, cross-checking author, narrator, release year, series order, and **total runtime** against actual audio duration to avoid abridged or mismatched editions.
- **Side-by-Side Diff & Confirm UI:** Never overwrite silently. Display `Current` vs `AI Proposed` for every field (Title, Subtitle, Author, Narrator, Series, Series #, Year, Publisher, ISBN/ASIN, Genres, Blurb) with confidence score, clickable source links, per-field checkboxes, and **Apply Selected**.

## Toolchain & Crates
- `lofty` + `symphonia` for local clue and exact runtime extraction.
- `whisper-rs` for optional local 30-60s opening transcript.
- `reqwest` + OpenAI-compatible structured output client + search provider from [07-llm-and-search-settings.md](07-llm-and-search-settings.md).
- See [toolchain.md](../_shared/toolchain.md).

## Acceptance Criteria
- [ ] Local clue extractor gathers folder, filenames, tags, runtime, and optional Whisper intro transcript before calling any external API.
- [ ] Duration mismatch (>10% delta from matched edition runtime) lowers confidence and flags a potential abridged/edition conflict.
- [ ] UI renders `Current` vs `AI Proposed` with per-field checkboxes and source URLs; only checked fields are applied.

## Linked Artifacts
- Design / ADR: [01_design](../stages/01_design/CONTEXT.md)
