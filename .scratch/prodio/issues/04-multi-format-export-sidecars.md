# 04: Universal Multi-Format Export & Platform Sidecar Profiles

**What to build:** Add single-file MP3 (ID3v2.3/v2.4 `CHAP`), split-chapter MP3s (`001 - Chapter 1.mp3`), FLAC, OPUS, and OGG export presets, simultaneous multi-export profiles (e.g., archival `.m4b` + web `.mp3` zip in one pass), and optional sidecar generation (`chapters.txt`, `.cue`, `metadata.json`/`info.json`, `cover.jpg`).

**Blocked by:** 03: Bundled FFmpeg Sidecar, Lossless Fast-Path & First M4B Export with Batch Queue

**Status:** ready-for-agent

- [ ] Format presets generate valid M4B, single-file MP3 with ID3 `CHAP` tags, split-chapter MP3s, FLAC, OPUS, and OGG
- [ ] Simultaneous multi-export profile produces multiple targets (including zip bundle option) in a single queued job
- [ ] Optional sidecars (`chapters.txt`, `.cue`, `metadata.json`/`info.json`, `cover.jpg`) are generated accurately alongside exports
- [ ] Audio & Export UI tab exposes format checkboxes, multi-export profiles, and sidecar toggles
