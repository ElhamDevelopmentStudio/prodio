---
type: feature
id: "01-smart-ingestion"
title: "Smart Ingestion & Normalization Engine"
description: "Recursive folder/archive scanner, auto-grouper, natural track sorting, format-agnostic decoding, and integrity audit"
status: verified
priority: "P0"
crates: [symphonia, lofty, zip, compress-tools, natord, rayon]
---

# 01 - Smart Ingestion & Normalization Engine

## Goal
Ingest arbitrary folders, loose audio files, `.m4b` files, or `.zip`/`.rar` archives via drag-and-drop, automatically group them into books or multi-disc sets, sort tracks naturally, and flag corrupted or inconsistent files before processing begins.

## Requirements
- **Recursive Folder Scanner & Auto-Grouper:** Drag-and-drop a root folder with nested subfolders, loose MP3s, `.m4b` files, or `.zip`/`.rar` archives; classify single books, multi-disc sets, or batches of unrelated files.
- **Smart Track Sorting:** Natural/numeric sorting (`Chapter 1`, `Chapter 2`, ..., `Chapter 10`) with fallback to embedded disc/track tags (`lofty`) and duration heuristics.
- **Format-Agnostic Decoding:** Support MP3, M4A, M4B, FLAC, OGG, WAV, WMA, and OPUS with zero external user-installed dependencies.
- **Duplicate & Corruption Checker:** Flag missing/zero-byte files, wildly inconsistent bitrates or sample rates within the same book, and duplicate chapter titles prior to processing.

## Toolchain & Crates
- `symphonia` (fast pure-Rust probing & integrity checks) + bundled `ffmpeg`/`ffprobe` sidecar fallback for WMA/exotic streams.
- `lofty` for instant embedded tag & track-number extraction.
- `zip` + `compress-tools` (`libarchive`) for `.zip`/`.rar` extraction.
- `natord` for natural numeric sorting; `rayon` for parallel scanning.
- See [toolchain.md](../_shared/toolchain.md).

## Acceptance Criteria
- [ ] Dropping a nested folder with mixed MP3/M4B/ZIP inputs groups books accurately without mutating source files.
- [ ] Natural sorting places `Chapter 2` before `Chapter 10` and respects multi-disc numbers.
- [ ] Zero-byte files, corrupt headers, bitrate/sample-rate outliers, and duplicate chapter names are flagged in a pre-flight report.
- [ ] All supported formats decode without system-installed FFmpeg.

## Linked Artifacts
- Design / ADR: [01_design](../stages/01_design/CONTEXT.md)
