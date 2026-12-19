# 16: Book Inspector Shell & Native `.abproj` Open / Save Dialogs

**What to build:** Clicking any book in Studio opens a clean 5-tab **Book Inspector** (`Tracks & Volumes`, `Chapters & Timeline`, `Metadata & AI`, `Cover Studio`, `Audio & Export`) with back navigation to Studio, plus native macOS Finder `Open .abproj` and `Save .abproj` dialogs with unsaved-changes confirmation.

**Blocked by:** None (builds on completed 01-15)

**Status:** ready-for-agent

- [ ] Clicking any scanned or project book in Studio opens the 5-tab Book Inspector (`Tracks & Volumes`, `Chapters & Timeline`, `Metadata & AI`, `Cover Studio`, `Audio & Export`) with a clean `<- Studio` back button
- [ ] Native Finder `Open .abproj` and `Save .abproj` dialogs load and persist non-destructive project state cleanly
- [ ] Studio books sync into the active `.abproj` project without mutating source audio files
- [ ] Frontend & Rust seam tests verify opening the inspector, switching tabs, and saving/reopening `.abproj`
