# 18: Tracks & Volumes Inspector Tab + Persistent Global Intro/Outro Audio Library

**What to build:** Let users reorder tracks, assemble multi-book Volumes / Box-Sets (choosing shifted linear chapters vs. hierarchical `Part -> Chapter` markers), and manage real intro/outro audio files in `Intros & Templates` (picked via Finder, with silence buffer and crossfade controls persisted to disk).

**Blocked by:** 16: Book Inspector Shell & Native `.abproj` Open / Save Dialogs

**Status:** ready-for-agent

- [ ] Inspector `Tracks & Volumes` tab renders track ordering controls, per-book Intro/Outro toggles with silence gap & crossfade inputs, and Box-Set chapter style selector (`Shifted Linear` vs `Hierarchical Part`)
- [ ] `Intros & Templates` screen lets users add real audio intros/outros via Finder picker and persists them alongside metadata templates
- [ ] Volume assembly invokes `assemble_volume_cmd` and updates chapter previews cleanly with History rollback
- [ ] Unit & UI seam tests verify track reorder, intro/outro binding, and volume chapter assembly
