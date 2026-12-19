---
type: feature
id: "05-multi-format-export-and-queue"
title: "Universal Multi-Format Export & Queue System"
description: "M4B/MP3/FLAC/OPUS/OGG presets, simultaneous multi-export, sidecar files, and concurrent batch queue with pause/resume"
status: verified
priority: "P0"
crates: [tokio, rayon, lofty]
---

# 05 - Universal Multi-Format Export & Queue System

## Goal
Export packaged audiobooks into single or multiple target formats in one pass with optional platform sidecar files, driven by a resumable concurrent background job queue with CPU thread throttling.

## Requirements
- **Format Presets:**
  - **M4B (AAC):** Chapterized audiobook format for Apple Books, Audiobookshelf, and Plex.
  - **MP3 (ID3v2.3/v2.4):** Single file with embedded `CHAP` tags or split chapter files (`001 - Chapter 1.mp3`).
  - **FLAC / OPUS / OGG:** Archival lossless or low-bandwidth web streaming formats.
- **Simultaneous Multi-Export:** Export profiles producing multiple formats in one pass (e.g. archival `.m4b` + web-ready `.mp3` zip package).
- **Sidecar File Generation:** Optional `chapters.txt` / `.cue` sheets, `metadata.json` / `info.json` (Audiobookshelf/web ready), and standalone `cover.jpg`.
- **Batch Job Queue with Concurrency Control:** Background worker queue (`tokio` + `rayon`) with per-book progress bars, ETA, pause/resume, cancellation, and a "Max CPU threads" slider.

## Toolchain & Crates
- Bundled `ffmpeg` sidecar (preferring platform-native `aac_at` on macOS, `libopus`, `libmp3lame`, `flac`) with `-progress pipe:1` parsing.
- `lofty` for writing ID3v2.3/v2.4 `CHAP` tags and finalizing metadata atoms.
- `tokio` + `rayon` + `tokio_util::sync::CancellationToken` for bounded concurrency and pause/resume.
- See [toolchain.md](../_shared/toolchain.md).

## Acceptance Criteria
- [ ] M4B, single/split MP3, FLAC, OPUS, and OGG presets all produce valid, playable outputs with intact chapters and embedded covers.
- [ ] Multi-export profile emits multiple targets and requested sidecars (`chapters.txt`, `.cue`, `metadata.json`, `cover.jpg`) in one job.
- [ ] Queue supports pause, resume, cancel, accurate ETA, and respects the Max CPU threads setting.

## Linked Artifacts
- Design / ADR: [01_design](../stages/01_design/CONTEXT.md)
