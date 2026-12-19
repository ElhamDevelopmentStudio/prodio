# 02: Drag-and-Drop Ingestion, Natural Sorting & Pre-Flight Integrity Audit

**What to build:** Users drag-and-drop nested folders, loose audio files (MP3/M4A/M4B/FLAC/OGG/WAV/WMA/OPUS), or `.zip`/`.rar` archives into Studio; Prodio auto-groups books/multi-disc sets, sorts chapters naturally (`Chapter 2` before `Chapter 10`) with tag/duration fallback, and opens the Pre-Flight Integrity Drawer flagging zero-byte files, corrupt streams, bitrate/sample-rate outliers, and duplicate chapter titles with one-click exclusion.

**Blocked by:** 01: Walking Skeleton — Tauri v2 Monochrome Shell, Headless Core & `.abproj` Persistence

**Status:** ready-for-agent

- [ ] Recursive scanner ingests folders, loose audio files, `.m4b`, and `.zip` archives (with archive abstraction ready for `.rar`) and classifies single book, multi-disc set, or batch
- [ ] Natural numeric sorter places `Chapter 2` before `Chapter 10` and falls back to embedded disc/track tags via `lofty`
- [ ] Pre-flight integrity checker (`symphonia` + `ffprobe` fallback) flags zero-byte files, corrupt headers, bitrate/sample-rate mismatches, and duplicate chapter titles
- [ ] Studio UI supports drop/folder picker, renders grouped Book cards, and shows the Pre-Flight Integrity Drawer with `Exclude Broken` / `Proceed` actions
