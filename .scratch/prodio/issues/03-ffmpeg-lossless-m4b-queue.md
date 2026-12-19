# 03: Bundled FFmpeg Sidecar, Lossless Fast-Path & First M4B Export with Batch Queue

**What to build:** Package an ingested book into a chapterized `.m4b` (using FFmpeg with native AAC preference or instant `-c copy` / `lofty` lossless pass-through when audio is untouched), driven by a concurrent background batch queue with per-book progress bars, ETA, pause/resume, cancel, Max CPU threads slider, and `prodio-cli pack`.

**Blocked by:** 02: Drag-and-Drop Ingestion, Natural Sorting & Pre-Flight Integrity Audit

**Status:** ready-for-agent

- [ ] Export planner automatically detects lossless pass-through vs. transcode required
- [ ] FFmpeg runner parses `-progress pipe:1` for accurate percent and ETA, supporting M4B (AAC) with embedded chapter markers
- [ ] Concurrent job queue (`tokio` + `rayon`) enforces `max_cpu_threads` and supports pause, resume, and cancellation
- [ ] `prodio-cli pack` and the Tauri Queue screen / bottom drawer execute and display live progress end-to-end
