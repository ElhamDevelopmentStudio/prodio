# 09: Auto-Splitter for Clumped Files (Silence/VAD + Optional Local Whisper)

**What to build:** Detect chapter split points on single clumped chapterless audio files using silence + voice-activity detection, with an optional local speech-to-text toggle that transcribes the 5 seconds after each silence to detect spoken cues ("Chapter Four") and auto-name chapters.

**Blocked by:** 08: Visual Chapter Timeline Editor & Waveform Peaks

**Status:** ready-for-agent

- [ ] Silence/VAD detector analyzes a single long audio file (energy/RMS silence detection + FFmpeg `silencedetect` bridge) and proposes candidate split timestamps
- [ ] Optional local transcriber seam (supporting `whisper.cpp` / `whisper-rs` adapter + mockable test transcriber) transcribes 5s post-silence slices and extracts spoken chapter titles ("Chapter Four" -> `Chapter 4`)
- [ ] Timeline UI exposes `Auto-Split` toolbar with silence threshold/duration controls, optional Whisper naming toggle, and one-click apply to markers
- [ ] Synthetic audio fixture tests verify silence split accuracy and spoken chapter-name extraction
