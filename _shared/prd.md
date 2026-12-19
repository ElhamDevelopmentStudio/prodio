# Prodio - Product Requirements Document (PRD)

## Problem Statement

Audiobook publishers, narrators, archivers, and platform operators routinely receive raw audio in messy, inconsistent states: nested folder dumps, loose MP3s, `.zip`/`.rar` archives, single clumped chapterless files, mismatched bitrates, corrupted zero-byte tracks, erratic loudness levels, and junk or pirated-scene metadata. Today, turning those raw files into clean, broadcast-ready audiobooks (with consistent ACX loudness, standardized covers, platform intros/outros, verified chapters, and multi-format exports) requires stitching together brittle shell scripts, manual FFmpeg commands, separate tag editors, image editors, and slow manual web lookups. Existing tools either force unnecessary re-encoding, silently overwrite metadata without human verification, lack batch automation, or require users to install and configure external command-line dependencies.

## Solution

Prodio is a cross-platform Tauri desktop application (backed by a headless Rust core and CLI) that unifies audiobook ingestion, chapter/volume packaging, audio enhancement, metadata/cover curation, AI-assisted research, and multi-format batch export into a single non-destructive studio workflow.

Users drop raw folders or archives into Prodio (or an automated Watch Folder), inspect pre-flight integrity checks, organize books or multi-book box sets, edit chapters on a visual waveform timeline, apply reusable marketing intros/outros and metadata templates, optionally run BYOK AI research and cover scoring with explicit side-by-side diff approval, and export into M4B, MP3, FLAC, OPUS, or OGG (plus platform sidecar files) in one concurrent batch pass. By pairing native Rust media/audio/image libraries with a bundled FFmpeg sidecar, Prodio delivers near-instant lossless operations, hardware-accelerated local transcription, and zero external system dependencies.

## User Stories

### Ingestion & Pre-Flight Integrity
1. As an audiobook packager, I want to drag and drop a root folder containing nested subfolders, loose audio files, `.m4b` files, or `.zip`/`.rar` archives into Prodio, so that I can ingest any source layout without manual unpacking.
2. As an audiobook packager, I want Prodio to automatically detect whether a dropped folder represents a single book, a multi-disc set, or a batch of unrelated books, so that I do not have to manually sort large drops.
3. As an audiobook packager, I want chapters sorted using natural numeric order (`Chapter 2` before `Chapter 10`) with fallback to embedded disc/track tags and durations, so that chapters always play in the right sequence.
4. As an audiobook packager, I want Prodio to decode MP3, M4A, M4B, FLAC, OGG, WAV, WMA, and OPUS out of the box without installing external tools, so that setup is zero-friction.
5. As an audiobook packager, I want a pre-flight integrity report flagging zero-byte files, corrupted streams, wildly inconsistent bitrates/sample rates within one book, and duplicate chapter titles, so that I catch broken sources before running a long encode.

### Chapters, Intros/Outros & Volume Packaging
6. As a platform operator, I want a global library of reusable intros, outros, stingers, and sponsor reads, so that I can attach consistent platform branding across books.
7. As a platform operator, I want per-volume checkboxes to prepend an intro and/or append an outro with a configurable silence buffer or crossfade, so that transitions sound natural rather than abrupt.
8. As a series publisher, I want to drag multiple audiobooks into a single Volume or Box-Set container, so that I can publish omnibus collections.
9. As a series publisher, I want Prodio to automatically shift chapter numbers across books in a volume or nest them under hierarchical part markers (`Part 1: Book Title -> Chapter 1`), so that listeners can navigate box sets cleanly.
10. As an archiver, I want to auto-split a single long chapterless audio file using silence and voice-activity detection, so that I do not have to hunt through a 15-hour file manually.
11. As an archiver, I want an optional local speech-to-text pass on the first 5 seconds after each detected silence, so that Prodio recognizes spoken cues like "Chapter Four" and names split chapters automatically.
12. As an editor, I want a lightweight visual waveform timeline where I can click to drop, drag, merge, rename, or delete chapter markers, so that I can verify and fine-tune chapter boundaries before exporting.

### Metadata Overrides, Templates & Cover Art Studio
13. As a catalog manager, I want to fetch baseline metadata and covers from Audnexus, Open Library, Google Books, and Hardcover by title, author, or ISBN/ASIN, so that I start from accurate bibliographic data.
14. As a platform operator, I want reusable metadata profiles and templates (Publisher, Copyright, Encoded By, Platform URL, default Genres) with dynamic naming tokens like `{Series} - Book {SeriesIndex}: {Title}`, so that every release matches house conventions.
15. As a catalog manager, I want a Cover Art Studio that auto-crops or pads covers to 1:1 square (`2400x2400` or `3000x3000`) with a blurred background fill for tall book jackets, so that every cover fits audiobook players without distortion.
16. As a platform operator, I want optional overlay badges (such as "Complete Series", "Volume 1", or a corner platform watermark) composited crisply onto covers, so that collections are visually distinct.
17. As an archiver, I want a one-click Clean Slate stripper that wipes legacy, junk, or pirated-scene metadata, comments, and embedded URLs before applying fresh tags, so that outputs are completely clean.

### Audio Processing & Enhancement
18. As an audio producer, I want batch loudness normalization to ACX/Audible standards (`-16 LUFS` stereo / `-19 LUFS` mono) with True Peak limiting, so that every book plays at a consistent volume.
19. As an audio producer, I want optional silence trimming that tightens long pauses (e.g., >2.5s down to 1.0s), so that poorly paced recordings flow smoothly.
20. As an audio producer, I want one-click voice enhancement presets ("Voice Clarity", "Reduce Background Hiss", "De-Ess"), so that noisy recordings sound clean without manually tuning DSP filters.
21. As an archiver, I want Prodio to detect when only metadata, chapters, or cover art changed and use lossless stream copying or native tag writing, so that re-packaging finishes in seconds with zero generation loss.
22. As a listener or publisher, I want optional pitch-preserved speed scaling (e.g., 1.25x or 1.5x), so that I can pre-bake tempo-adjusted exports when needed.

### Universal Multi-Format Export & Concurrent Queue
23. As a publisher, I want format presets for chapterized M4B (AAC), single-file MP3 with ID3v2.3/v2.4 `CHAP` tags, split-chapter MP3s (`001 - Chapter 1.mp3`), and archival/streaming FLAC, OPUS, and OGG, so that I can target Apple Books, Audiobookshelf, Plex, and legacy players.
24. As a publisher, I want simultaneous multi-export profiles (e.g., archival `.m4b` plus web-ready `.mp3` zip in one pass), so that I do not have to run separate jobs per format.
25. As a platform operator, I want optional sidecar file generation (`chapters.txt`, `.cue`, `metadata.json`/`info.json`, and standalone `cover.jpg`), so that outputs import directly into Audiobookshelf and web platforms.
26. As a power user, I want a concurrent background batch queue with per-book progress bars, ETA, pause/resume, cancellation, and a "Max CPU threads" slider, so that Prodio processes large libraries without freezing my machine.

### Desktop Automation, CLI & Non-Destructive Projects
27. As an operator, I want Watch Folders where dropping books into an Inbox automatically ingests, applies a chosen preset, and exports to an Outbox, so that routine packaging runs hands-free.
28. As a server/automation user, I want a standalone headless CLI sharing the exact same Rust core, so that I can run identical packaging pipelines from terminal scripts or CI/servers.
29. As an editor, I want work-in-progress setups saved as lightweight non-destructive `.abproj` JSON files, so that I can tweak a cover, intro, or chapter later without re-importing or mutating original audio.

### BYOK LLM & Search Settings
30. As a privacy-conscious user, I want an OpenAI-compatible BYOK provider form (`Base URL`, `API Key`, `Model Name`) supporting cloud APIs (OpenAI, OpenRouter, Groq, Together, DeepSeek) and local servers (Ollama, LM Studio), so that I control cost and data privacy.
31. As a researcher, I want a separate toggle for live web search providers (Tavily, Brave Search, Serper, or built-in book API fetchers), so that the LLM verifies facts live instead of hallucinating ISBNs or blurbs.
32. As a security-conscious user, I want API keys stored in my OS keychain rather than plaintext config files, so that secrets are never leaked in backups or `.abproj` files.
33. As a user configuring AI, I want a "Test Connection" button reporting latency, Structured Outputs / JSON mode support, and Vision support, so that I know immediately which AI features my chosen model can power.
34. As a batch operator, I want estimated token usage and a "Max concurrent AI requests" slider, so that batch research stays within API rate limits and budget.

### AI Book Identification, Cover Scoring & Packaging Assistant
35. As a catalog manager, I want Prodio to gather multi-signal local clues (folder name, filenames, exact runtime, stray tags, and optional local 30-60s opening transcription) before searching, so that even badly named files are identified accurately.
36. As a catalog manager, I want AI research to cross-check author, narrator, year, series order, and total runtime against the actual audio duration, so that abridged or mismatched editions are flagged rather than silently applied.
37. As a catalog manager, I want a side-by-side `Current` vs `AI Proposed` diff UI with confidence scores, clickable source links, and per-field checkboxes, so that nothing is overwritten without my explicit approval.
38. As a catalog manager, I want an intelligent Cover Art Finder that fetches candidates from Open Library, Google Books, iTunes/Apple Books, Audnexus, and web image search, ranks them by resolution, 1:1 aspect ratio, and absence of retail stickers (via optional Vision check), and presents a picker gallery with a "Generate Square Padding" toggle, so that I always get clean high-res covers.
39. As an editor, I want Smart Chapter Naming that feeds the first 10s transcript of generic chapters to the LLM to propose clean chapter titles, so that chapter lists are human-readable.
40. As a platform operator, I want one-click Blurb Rewriting (house style + 1-sentence tagline), controlled-vocabulary Genre/Tag Normalization, and an Intro Script Generator from verified metadata, so that editorial copy is consistent across the catalog.
41. As a batch operator, I want a "Research All" batch queue that triages multiple untagged books into `Ready to Review`, `Low Confidence - Needs Check`, and `Conflict Found` badges, so that I can rapidly confirm dozens of books.

## Implementation Decisions

- **Headless Core + Thin Shell Architecture:** All domain logic lives in a pure Rust core crate with zero Tauri dependency. Both the headless CLI and the Tauri desktop app call the exact same core APIs, guaranteeing parity between interactive and automated runs.
- **Hybrid Media, Audio & Image Toolchain (Beyond FFmpeg Alone):**
  - Native Rust tagging (`lofty`) handles instant lossless metadata reading, clean-slate stripping, and ID3v2.3/v2.4 `CHAP` / MP4 atom writing without spawning external processes.
  - Pure-Rust decoding (`symphonia`) handles fast parallel audio probing, integrity/corruption scanning, and downsampled waveform peak extraction.
  - Native loudness measurement (`ebur128`) runs ITU-R BS.1770 LUFS / True Peak analysis in-process to feed exact linear gain parameters into FFmpeg's two-pass `loudnorm`.
  - Voice activity detection (Silero VAD via ONNX Runtime) complements FFmpeg `silencedetect` for speech-aware chapter boundary detection.
  - Hardware-accelerated local STT (`whisper-rs`) transcribes only targeted 5-60s slices (book openings and post-silence chapter starts) rather than entire books.
  - Pure-Rust SIMD image processing (`image`, `fast_image_resize`, `resvg`/`tiny-skia`) renders 2400/3000px square blur-padded covers and vector overlay badges.
  - Native archive readers (`zip`, `compress-tools`) extract `.zip`/`.rar` inputs without external CLI tools.
  - Bundled `ffmpeg` (and `ffprobe` fallback for WMA/exotic streams) sidecar handles transcoding (preferring platform-native `aac_at` on macOS), filtergraphs (EQ, denoise, de-ess, silence trim, pitch-preserved tempo), multi-format muxing, and `-c copy` lossless stream pass-through.
- **Lossless Pass-Through Planner:** Every export job runs through an execution planner before touching audio. If no audio DSP, format conversion, concat, or speed change is requested, the planner routes to native tagging or FFmpeg `-c copy`.
- **Non-Destructive `.abproj` Schema:** Source files are read-only. Project state (file manifest, hashes, natural-sorted tracks, volumes, chapter markers, intro/outro bindings, metadata overrides, cover recipe, export profiles) persists as versioned JSON.
- **Security & Concurrency Contracts:** API keys live strictly in the OS keychain (`keyring`). CPU-bound work runs on a bounded `rayon` thread pool honoring `max_cpu_threads`; network/AI/watch-folder work runs on `tokio` with an explicit `Semaphore` honoring `max_ai_concurrency` and a `CancellationToken` for pause/cancel.
- **Streaming IPC:** Long-running operations (scanning, waveform generation, AI research, export queue) stream typed progress snapshots over Tauri Channels rather than polling.
- **Never-Silent AI Policy:** All AI metadata, chapter naming, blurb rewriting, and cover selection proposals emit structured diff payloads with confidence scores and source URLs; mutations occur only after explicit user confirmation (`Apply Selected`).

## Testing Decisions

### Core Testing Philosophy
Tests verify **external behavior and invariants** through high-level public seams rather than internal helper functions or mock-heavy internals. Use tiny synthetic audio fixtures (generated WAV/MP3/M4B clips with known duration, tone/silence patterns, and tags) so tests run deterministically in milliseconds with zero copyrighted media in the repository.

### Primary Testing Seams (Highest-Level Boundaries)
1. **Core Pipeline Seam (`prodio-core` public service API):** The primary seam for 90% of tests. Exercises ingestion -> integrity report -> volume/chapter editing -> lossless/transcode planning -> multi-format export -> `.abproj` round-trip end-to-end against temporary directories and synthetic fixtures.
2. **External Provider Seam (HTTP / LLM / Search trait boundary):** A single mockable HTTP/transport boundary for testing Audnexus, Open Library, Google Books, Hardcover, iTunes, web search, and OpenAI-compatible LLM responses (including structured output parsing, duration-mismatch conflict detection, cover scoring, and concurrency throttling) without hitting live networks.
3. **CLI & Watch Folder Seam (`prodio-cli` + Watch Runner):** End-to-end process/directory tests dropping synthetic books into a temp Inbox and asserting expected outputs + sidecars appear in Outbox after debounce.
4. **Frontend IPC Seam (`src/lib/ipc.ts`):** Typed contract tests and UI interaction tests for critical human-in-the-loop flows (AI side-by-side diff selection, timeline marker editing, queue pause/resume) against mocked Tauri invoke/channel responses.

### Modules Covered
- Ingestion, archive extraction, natural sorting, and pre-flight corruption/mismatch detection
- Chapter shifting, hierarchical box-set nesting, and silence/VAD split proposal logic
- Metadata template token expansion, clean-slate stripping, and cover studio 1:1 blur-pad/badge output dimensions
- Lossless pass-through planner decision matrix and ACX loudness target verification
- Multi-format export outputs + sidecar generation (`chapters.txt`, `.cue`, `metadata.json`, `cover.jpg`)
- `.abproj` serialization/deserialization backwards compatibility
- AI clue aggregation, duration-conflict flagging, cover quality ranking, and rate-limit semaphore enforcement

## Out of Scope

- DRM removal or circumvention (e.g., Audible `.aax` decryption).
- Cloud hosting, multi-user SaaS accounts, or built-in audiobook streaming server (Prodio exports ready-to-import packages for Audiobookshelf, Plex, Apple Books, and web platforms).
- Built-in TTS voice synthesis engine (Prodio generates intro scripts ready for external TTS or voice recording, but does not bundle a neural TTS synthesizer in v1).
- Destructive in-place editing of user source libraries.
- Mobile (iOS/Android) builds in v1 (desktop macOS, Windows, Linux + headless CLI only).

## Further Notes

- Feature-level requirements and acceptance criteria are tracked individually as stamped records in the feature record library (`features/_index.md`), moving through the four-stage ICM delivery pipeline (`01_design -> 02_core -> 03_ui -> 04_verify`).
- Visual identity follows a strict monochromatic Swiss studio aesthetic (`#0A0A0A` / `#FAFAFA`), anchored by the Prodio waveform-P geometric logo suite in `brand/`.
