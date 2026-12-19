# 19: Interactive Waveform Canvas & Visual Chapter Timeline Editor

**What to build:** Render real `symphonia` waveform peaks on a smooth monochrome HTML5 `<canvas>` inside `Chapters & Timeline` with zoom, pan, click-to-drop markers, boundary editing, merge, rename, and delete — all saved non-destructively to `.abproj` with History rollback.

**Blocked by:** 16: Book Inspector Shell & Native `.abproj` Open / Save Dialogs

**Status:** ready-for-agent

- [ ] `Chapters & Timeline` loads waveform peaks via `get_waveform_peaks` with skeleton loading state and renders an interactive monochrome waveform canvas
- [ ] Users can split a chapter at a timestamp, adjust boundaries, rename inline, merge with next chapter, or delete (with confirmation) while maintaining contiguous timestamps
- [ ] All chapter mutations persist to the active book and record rollback snapshots in Studio History
- [ ] Frontend tests verify waveform rendering and chapter split/rename/merge flows
