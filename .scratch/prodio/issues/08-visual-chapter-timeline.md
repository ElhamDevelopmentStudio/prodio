# 08: Visual Chapter Timeline Editor & Waveform Peaks

**What to build:** Render a fast, pure-Rust generated monochrome waveform preview in `Chapters & Timeline` where users zoom, pan, scrub, and click to drop, drag, merge, rename, or delete chapter markers persisted in `.abproj`.

**Blocked by:** 02: Drag-and-Drop Ingestion, Natural Sorting & Pre-Flight Integrity Audit

**Status:** ready-for-agent

- [ ] Pure-Rust waveform peak extractor (`symphonia`) computes downsampled min/max peak arrays quickly without temporary PCM files
- [ ] Chapter editing operations (drop, drag/move, merge, rename, delete) validate ordering/bounds and persist to `.abproj`
- [ ] Inspector `Chapters & Timeline` renders interactive monochrome waveform canvas with marker handles, zoom/pan, and editable chapter table
- [ ] Unit and UI seam tests verify waveform extraction and chapter mutation invariants
