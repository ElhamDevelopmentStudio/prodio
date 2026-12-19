---
type: feature
id: "02-chapters-and-volumes"
title: "Chapter Splitting, Merging & Volume Packaging"
description: "Reusable intro/outro manager, volume/box-set builder, silence+Whisper auto-splitter, and visual chapter timeline"
status: verified
priority: "P0"
crates: [symphonia, whisper-rs, ort, lofty]
---

# 02 - Chapter Splitting, Merging & Volume Packaging

## Goal
Package single or multi-book volumes with reusable marketing intros/outros, automatically split clumped chapterless audio files using silence/VAD + optional local Whisper transcription, and refine chapters on a visual waveform timeline.

## Requirements
- **Global Intro/Outro Manager:** Dedicated library tab for reusable platform intros, outros, stingers, and sponsor reads with per-volume prepend/append toggles and configurable silence buffer (e.g. 1.5s) or crossfade.
- **Volume / Box-Set Builder:** Drag-and-drop multiple audiobooks into a single Volume/Collection container; auto-shift chapter numbering (`Book 1: Ch 1-10`, `Book 2: Ch 11-20`) or nest under hierarchical markers (`Part 1: Book Title -> Chapter 1`).
- **Auto-Splitter for Clumped Files:** Detect split points via silence detection (`silencedetect` + optional `silero-vad` via `ort`), with an optional local `whisper-rs` toggle to transcribe the first 5s after each silence to detect spoken cues like *"Chapter Four"* and auto-name chapters.
- **Visual Chapter Timeline Editor:** Lightweight waveform preview where users click to drop, drag, merge, rename, or delete chapter markers before export.

## Toolchain & Crates
- `symphonia` for fast in-process waveform peak generation.
- `ort` (Silero VAD) + `ffmpeg` `silencedetect` for accurate split-point detection.
- `whisper-rs` for hardware-accelerated local transcription of 5s chapter openings.
- `ffmpeg` sidecar for intro/outro concat, silence padding, and crossfading.
- See [toolchain.md](../_shared/toolchain.md).

## Acceptance Criteria
- [ ] Reusable intros/outros can be toggled per volume with configurable silence gap or crossfade.
- [ ] Multi-book volumes accurately shift or nest chapter markers.
- [ ] Auto-splitter proposes chapter boundaries on a single chapterless file and names them when Whisper is enabled.
- [ ] Timeline UI renders waveform peaks smoothly and persists marker edits into `.abproj`.

## Linked Artifacts
- Design / ADR: [01_design](../stages/01_design/CONTEXT.md)
