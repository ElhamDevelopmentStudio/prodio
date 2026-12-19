# 11: Automated Watch Folders (Inbox -> Preset -> Outbox)

**What to build:** Configure Watch Folder rules in `Watch Folders` (and via `prodio-cli watch`); dropping raw audiobooks into an Inbox waits for filesystem writes to settle, auto-ingests with the chosen metadata/intro/export preset, and writes finished packages to Outbox.

**Blocked by:** 04: Universal Multi-Format Export & Platform Sidecar Profiles, 05: Metadata Override, Clean-Slate Stripper, Templates & Public Book APIs, 07: Global Intro/Outro Library & Multi-Book Volume / Box-Set Builder

**Status:** ready-for-agent

- [ ] Cross-platform filesystem watcher (`notify` + settle debounce) detects newly dropped folders/files without firing on partial copies
- [ ] Watch runner links Inbox -> Preset (metadata template + intro/outro + audio/export profile) -> Outbox and logs processed runs
- [ ] `prodio-cli watch` runs watch rules headlessly using the exact same `prodio-core` watcher
- [ ] Watch Folders UI allows creating, toggling, and monitoring rules with recent auto-processed history
