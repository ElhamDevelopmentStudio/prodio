# 23: Audio & Export Inspector Tab + Real Streaming Batch Queue Execution

**What to build:** Wire the Inspector `Audio & Export` tab (live `Lossless Pass-Through` vs `Re-Encode` banner, ACX `-16/-19 LUFS`, silence trimming, voice EQ presets, 1.25x/1.5x speed, multi-format checkboxes `M4B` / `MP3 Single` / `MP3 Split + Zip` / `FLAC` / `OPUS` / `OGG`, and sidecars) into a real background Tokio queue runner executing `export_multi` and updating live Queue job status.

**Blocked by:** 16: Book Inspector Shell & Native `.abproj` Open / Save Dialogs, 18: Tracks & Volumes Inspector Tab + Persistent Global Intro/Outro Audio Library

**Status:** ready-for-agent

- [ ] Inspector `Audio & Export` tab displays live `Lossless Pass-Through` vs `Re-Encode Required` banner driven by `plan_export_cmd`
- [ ] Users configure ACX loudness, silence trim, voice EQ preset, speed factor, target formats, sidecars, and output folder (via Finder picker)
- [ ] `enqueue_export_job` Tauri command spawns a real background Tokio task executing `export_multi` and updating `BatchQueue` progress/completion/error state
- [ ] Queue UI polls/reflects real job states (`queued`, `running`, `completed`, `failed`, `cancelled`) with error recovery and retry
