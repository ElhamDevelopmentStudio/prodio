---
type: feature
id: "03-metadata-and-covers"
title: "Metadata Override & Template Engine"
description: "External metadata fetchers, reusable templates, 1:1 cover art studio with blur-pad/badges, and clean-slate tag stripper"
status: verified
priority: "P0"
crates: [lofty, reqwest, image, fast_image_resize, resvg]
---

# 03 - Metadata Override & Template Engine

## Goal
Fetch clean bibliographic metadata and covers from public APIs, apply reusable publisher templates and dynamic naming tokens, build square 1:1 audiobook covers with optional badges, and wipe legacy junk tags in one click.

## Requirements
- **Metadata Fetchers:** Query Audnexus, Open Library, Google Books, and Hardcover by title, author, or ISBN/ASIN for clean metadata and high-res covers.
- **Metadata Profiles & Templates:** Reusable presets (Publisher, Copyright, Encoded By, Platform URL, default Genres) and dynamic naming tokens (`{Series} - Book {SeriesIndex}: {Title}`).
- **Custom Cover Art Studio:** Auto-crop/pad covers to 1:1 square (`2400x2400` or `3000x3000`) with blurred background fill for rectangular images, plus optional overlay badges ("Complete Series", "Volume 1", platform corner watermark).
- **Clean Slate / Stripper:** One-click wipe of legacy, junk, or scene metadata, comments, and embedded URLs before applying fresh tags.

## Toolchain & Crates
- `lofty` for instant, lossless tag stripping and writing across MP3/M4B/FLAC/OGG/Opus.
- `reqwest` + `serde` for Audnexus, Open Library, Google Books, and Hardcover API clients.
- `image` + `fast_image_resize` + `resvg`/`tiny-skia` for pure-Rust SIMD square cover rendering, Gaussian blur padding, and crisp SVG badge overlays.
- See [toolchain.md](../_shared/toolchain.md).

## Acceptance Criteria
- [ ] Metadata fetcher queries at least Audnexus, Open Library, and Google Books and maps results into Prodio's canonical metadata model.
- [ ] Templates expand dynamic tokens deterministically and save as reusable presets.
- [ ] Cover Art Studio outputs crisp `2400x2400` / `3000x3000` 1:1 covers with blur-padding and optional badges.
- [ ] Clean Slate wipes all stray comments, URLs, and legacy tags without re-encoding audio.

## Linked Artifacts
- Design / ADR: [01_design](../stages/01_design/CONTEXT.md)
