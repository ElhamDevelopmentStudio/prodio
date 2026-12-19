# 26: Bundled FFmpeg Sidecar (`externalBin`) & Standalone Bundle Config

**What to build:** Resolve a bundled Tauri `ffmpeg` sidecar binary (per target triple, with automatic fallback to `PRODIO_FFMPEG_BIN` / system `ffmpeg` in dev), add a helper script (`_tools/fetch-ffmpeg-sidecar.sh`) to stage the static binary into `src-tauri/binaries/`, and configure standalone bundling in `tauri.conf.json`.

**Blocked by:** None

**Status:** ready-for-agent

- [ ] `resolve_ffmpeg_bin()` checks `PRODIO_FFMPEG_BIN`, then bundled sidecar adjacent to the running executable (`ffmpeg` / `ffmpeg-<target-triple>`), then falls back cleanly to system `ffmpeg`
- [ ] `_tools/fetch-ffmpeg-sidecar.sh` stages the local or downloaded static `ffmpeg` binary for the current host target triple into `src-tauri/binaries/`
- [ ] `src-tauri` exposes `check_ffmpeg_status` IPC command reporting resolved path and whether it is bundled vs system
- [ ] Rust seam tests verify env override, adjacent sidecar resolution, and system fallback
