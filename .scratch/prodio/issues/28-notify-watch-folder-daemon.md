# 28: Background `notify` Watch Folder Daemon (Auto-Ingest on Drop with Debounce)

**What to build:** Run a real cross-platform `notify` filesystem watcher in `src-tauri` for all enabled Watch Folder rules with settle-delay debouncing — dropping an audiobook folder or `.zip` into a watched Inbox automatically packages it into Outbox in the background without clicking **Scan Inbox Now**.

**Blocked by:** 27: Live Streaming Queue Progress, Real FFmpeg ETA & Reveal in Finder

**Status:** ready-for-agent

- [ ] `WatchDaemon` in `prodio-core` uses `notify` + settle debounce to watch multiple `WatchRule` inbox folders and trigger `process_inbox_once` automatically on new drops
- [ ] `sync_watch_daemon` Tauri command starts/reloads the background daemon whenever Watch Rules are added, toggled, or removed in the UI
- [ ] Watch Folders UI shows live daemon status (`Daemon Active` vs `Idle`) and syncs rules to Rust automatically
- [ ] Integration test verifies dropping a synthetic audiobook folder into a watched temp Inbox auto-produces an `.m4b` in Outbox without manual polling
