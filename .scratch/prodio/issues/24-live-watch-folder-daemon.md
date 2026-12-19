# 24: Live Watch Folder Background Daemon (`notify` + Debounce) & Rule Persistence

**What to build:** Replace the in-memory Watch Folders placeholder with real persisted Inbox -> Preset -> Outbox rules (picked via Finder), backed by a live `run_watch_rule_once` + background watcher loop in `src-tauri` that automatically packages dropped books and records run history.

**Blocked by:** 21: Metadata Editor, Live Public Book APIs & Lossless Clean-Slate Stripper UI, 23: Audio & Export Inspector Tab + Real Streaming Batch Queue Execution

**Status:** ready-for-agent

- [ ] `run_watch_rule_once` Tauri command executes `process_inbox_once` against real Inbox/Outbox directories and returns `WatchRunRecord` entries
- [ ] Watch Folders UI lets users pick real Inbox and Outbox directories via Finder, bind a saved Metadata Template, toggle active watching, and trigger `Scan Inbox Now`
- [ ] Watch rules persist cleanly across restarts and log every packaged book in Watch Folders History
- [ ] Seam tests verify rule creation, Finder folder binding, manual scan execution, and deletion rollback
