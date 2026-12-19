# 27: Live Streaming Queue Progress, Real FFmpeg ETA & Reveal in Finder

**What to build:** Stream real per-job progress (`percent`, `stage`, `etaSecs`, `outputDir`) from the background FFmpeg export runner into `BatchQueue`, auto-refresh the Queue screen live every second while jobs are active, render visual progress bars + ETA, and add a **Reveal in Finder** button on completed exports.

**Blocked by:** None

**Status:** ready-for-agent

- [ ] `JobStatus` tracks `output_dir: Option<String>` and `export_multi_with_progress` forwards real FFmpeg `-progress` updates into `BatchQueue`
- [ ] `reveal_in_finder` Tauri command opens the completed export folder in macOS Finder (`open`), Windows Explorer (`explorer`), or Linux (`xdg-open`)
- [ ] Queue UI auto-polls `get_queue_snapshot` while jobs are `queued`/`running`, renders smooth monochrome progress bars + ETA, and displays `Reveal in Finder` on completed jobs
- [ ] Rust & Vitest seam tests verify progress updates, output_dir tracking, and Queue live UI rendering
