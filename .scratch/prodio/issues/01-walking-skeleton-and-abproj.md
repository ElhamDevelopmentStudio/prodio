# 01: Walking Skeleton — Tauri v2 Monochrome Shell, Headless Core & `.abproj` Persistence

**What to build:** Launch the monochromatic Prodio desktop app (5-item sidebar rail, Prodio logo, Studio home drop zone) and the headless `prodio-cli` binary sharing `prodio-core`, with versioned non-destructive `.abproj` project creation, saving, and reopening verified end-to-end.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Cargo workspace compiles with `prodio-core` (zero Tauri dependency), `prodio-cli`, and `src-tauri`
- [ ] `.abproj` v1 JSON schema creates, saves, and loads losslessly without mutating source paths
- [ ] Monochrome Tauri v2 frontend renders the 5-item sidebar (`Studio`, `Intros & Templates`, `Watch Folders`, `Queue`, `Settings`) with the Prodio SVG mark and typed IPC bridge (`src/lib/ipc.ts`)
- [ ] Core seam tests, CLI smoke test, and frontend typecheck + build all pass
