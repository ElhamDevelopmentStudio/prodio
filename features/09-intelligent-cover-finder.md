---
type: feature
id: "09-intelligent-cover-finder"
title: "Intelligent Cover Art Finder & Scorer"
description: "Multi-source cover fetching, automated resolution/aspect/watermark scoring (with optional vision check), and picker gallery"
status: verified
priority: "P1"
crates: [reqwest, image, fast_image_resize]
---

# 09 - Intelligent Cover Art Finder & Scorer

## Goal
Automatically discover high-resolution audiobook cover candidates from multiple sources, rank them by resolution, 1:1 aspect ratio, and visual cleanliness (optionally using a vision LLM), and let the user pick or square-pad a cover in one click.

## Requirements
- **Multi-Source Image Fetching:** Pull candidate covers from Open Library, Google Books, iTunes/Apple Books artwork API, Audnexus, and configured web image search.
- **Automated Quality Ranking:** Score candidates on:
  - Resolution (prefer `1400x1400` to `3000x3000`)
  - Aspect ratio (prefer 1:1 square audiobook art over tall print jackets)
  - Absence of retail stickers/watermarks (optional vision-model check when provider supports Vision)
- **Picker Gallery:** Highlight #1 recommendation at top, horizontal runner-up strip, drag-and-drop custom image slot, and a **"Generate Square Padding"** toggle (blurred background fill via Cover Art Studio).

## Toolchain & Crates
- `reqwest` for concurrent candidate fetching and header/image downloads.
- `image` + `fast_image_resize` for dimension/aspect inspection and blurred square padding (shared with [03-metadata-and-covers.md](03-metadata-and-covers.md)).
- Vision capability from [07-llm-and-search-settings.md](07-llm-and-search-settings.md) for optional badge/watermark flagging.
- See [toolchain.md](../_shared/toolchain.md).

## Acceptance Criteria
- [ ] Candidate fetcher deduplicates and ranks images deterministically by resolution and aspect ratio even when Vision is disabled.
- [ ] When a Vision-capable model is enabled, promotional stickers/watermarks penalize the candidate score with a visible reason.
- [ ] Picker gallery supports selecting any candidate, dropping a local image, and toggling blurred 1:1 square padding.

## Linked Artifacts
- Design / ADR: [01_design](../stages/01_design/CONTEXT.md)
