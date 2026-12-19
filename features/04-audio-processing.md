---
type: feature
id: "04-audio-processing"
title: "Audio Processing & Enhancement"
description: "ACX loudness normalization (-16/-19 LUFS), silence trimming, voice EQ/denoise presets, lossless pass-through, and speed scaling"
status: verified
priority: "P1"
crates: [ebur128, symphonia]
---

# 04 - Audio Processing & Enhancement

## Goal
Deliver broadcast-consistent audiobook audio with ACX/Audible loudness normalization, optional silence tightening, one-click voice cleanup presets, pitch-preserved speed scaling, and automatic lossless pass-through when audio is untouched.

## Requirements
- **Loudness Normalization (ACX / Audible Standard):** Batch-normalize volumes to `-16 LUFS` (stereo) or `-19 LUFS` (mono) with True Peak limiting.
- **Silence Trimming / Pacing:** Shorten excessively long pauses (e.g. silences > 2.5s tightened down to 1.0s).
- **Noise Reduction / Voice EQ:** One-click presets ("Voice Clarity", "Reduce Background Hiss", "De-Ess") powered by audio filters.
- **Lossless Pass-Through Detection:** When only metadata, chapters, or covers change, automatically bypass re-encoding via `lofty` or FFmpeg stream copy (`-c copy`) for near-instant output.
- **Speed Adjustment:** Pitch-preserved tempo scaling (e.g. 1.25x or 1.5x pre-baked exports).

## Toolchain & Crates
- `ebur128` (Rust) for fast in-process integrated LUFS & True Peak measurement (pass 1).
- Bundled `ffmpeg` sidecar for two-pass linear `loudnorm`, `silenceremove`, voice presets (`afftdn`, `highpass`, `deesser`, parametric EQ), `atempo`/`rubberband`, and `-c copy` remuxing.
- See [toolchain.md](../_shared/toolchain.md).

## Acceptance Criteria
- [ ] Normalized outputs measure within +/- 0.5 LU of target (`-16 LUFS` stereo / `-19 LUFS` mono) and respect True Peak ceiling.
- [ ] Metadata/cover/chapter-only edits trigger the lossless pass-through planner and complete without re-encoding.
- [ ] Silence trimming, voice EQ presets, and tempo scaling compose cleanly into a single FFmpeg filtergraph.

## Linked Artifacts
- Design / ADR: [01_design](../stages/01_design/CONTEXT.md)
