# 20: Auto-Splitter Toolbar & Local Whisper Adapter Integration

**What to build:** Add the `Auto-Split` toolbar to `Chapters & Timeline` (silence amplitude/duration controls + optional local Whisper transcription adapter for 5s post-silence spoken cues like *"Chapter Four"*), letting users preview proposed split points and apply or roll them back in one click.

**Blocked by:** 19: Interactive Waveform Canvas & Visual Chapter Timeline Editor

**Status:** ready-for-agent

- [ ] `prodio-core` provides a `WhisperCliTranscriber` adapter (invoking local `whisper-cli` / `whisper` binary with FFmpeg 5s slice extraction) behind the `SpeechTranscriber` trait
- [ ] `auto_split_file` Tauri command supports optional Whisper naming toggle alongside silence threshold & minimum silence duration
- [ ] `Chapters & Timeline` exposes the `Auto-Split` toolbar with preview count, Whisper toggle, and confirmation-gated `Apply Chapters` with History rollback
- [ ] Rust & frontend seam tests verify auto-split preview, Whisper adapter graceful fallback when binary is absent, and applying chapters
