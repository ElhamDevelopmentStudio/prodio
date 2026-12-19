# 10: ACX Loudness Normalization, Silence Trimming, Voice EQ & Speed Scaling

**What to build:** Batch-normalize volumes to ACX/Audible standards (`-16 LUFS` stereo / `-19 LUFS` mono with True Peak limiting), tighten long pauses (>2.5s -> 1.0s), apply one-click voice presets ("Voice Clarity", "Reduce Background Hiss", "De-Ess"), and support pitch-preserved tempo scaling (1.25x / 1.5x), clearly surfacing lossless pass-through vs. re-encode status.

**Blocked by:** 03: Bundled FFmpeg Sidecar, Lossless Fast-Path & First M4B Export with Batch Queue

**Status:** ready-for-agent

- [ ] Loudness analyzer measures integrated LUFS & True Peak and drives two-pass linear `loudnorm` to `-16 LUFS` (stereo) / `-19 LUFS` (mono)
- [ ] Filtergraph builder composes silence trimming, voice presets (`Voice Clarity`, `Reduce Background Hiss`, `De-Ess`), loudness norm, and pitch-preserved `atempo` cleanly in one pass
- [ ] Export planner flips automatically from `Lossless Pass-Through` to `Re-Encode` when any DSP option is enabled
- [ ] Audio & Export UI exposes all controls and displays the live Lossless vs Re-Encode banner
