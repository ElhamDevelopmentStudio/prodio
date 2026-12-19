<div align="center">
  <img src="brand/prodio-mark.svg" alt="Prodio" width="72" height="72" />

  <h1>Prodio</h1>
  <p><em>Production-grade audio, packaged.</em></p>

  <p>
    <strong>Prodio</strong> is a cross-platform desktop application and headless CLI for audiobook ingestion, chapter editing, audio processing, AI-assisted metadata research, and multi-format packaging. Built with <strong>Tauri v2</strong>, <strong>Rust</strong>, <strong>React</strong>, and <strong>TypeScript</strong>.
  </p>

  <p>
    <a href="docs/prodio-promo.mp4">
      <img src="docs/prodio-promo.gif" alt="Prodio 19-second product demo" width="820" />
    </a>
    <br />
    <sub><a href="docs/prodio-promo.mp4">▶ Watch full 1080p demo with audio (MP4)</a></sub>
  </p>
</div>

---

## Core Capabilities

- **Smart Ingestion & Pre-Flight Audit** — Drag-and-drop or pick folders, loose audio (`MP3`, `M4A`, `M4B`, `FLAC`, `OGG`, `WAV`, `WMA`, `OPUS`), or `.zip` archives. Automatically groups single books, multi-disc sets, and batches; applies natural numeric sorting; and flags zero-byte files, corrupt streams, sample-rate/bitrate mismatches, and duplicate titles before export.
- **Chapters, Auto-Splitter & Volumes** — Visual waveform timeline for splitting, merging, moving, and renaming chapters. Includes FFmpeg `silencedetect` auto-splitting with optional local Whisper transcription, a reusable Intro/Outro marketing asset library with silence gaps/crossfades, and a Volume/Box-Set builder (linear shifted or hierarchical part chapters).
- **Metadata Engine & Cover Studio** — Fetches candidates from Audnexus, Open Library, Google Books, and iTunes/Apple Books; applies reusable metadata templates (`{Series}`, `{SeriesIndex}`, `{Title}`); strips legacy tags losslessly ("Clean Slate"); and renders 1:1 square covers (`2400×2400` or `3000×3000`) with blur-padding or center-crop, badges, and optional corner watermarks.
- **Audio Processing (DSP)** — ACX/Audible loudness normalization (`-16 LUFS` stereo / `-19 LUFS` mono with true-peak limiting), silence trimming, voice EQ/de-ess/denoise presets, pitch-preserved tempo scaling, and automatic lossless stream-copy (`-c copy`) detection when audio is untouched.
- **Multi-Format Export & Live Queue** — Exports chapterized `M4B`, single or split `MP3` (with optional ZIP), `FLAC`, `OPUS`, and `OGG` alongside `chapters.txt`, `.cue`, `metadata.json`, and `cover.jpg` sidecars. Background queue streams live FFmpeg progress and ETA, supports pause/resume/cancel and CPU thread limits, and reveals finished folders in Finder/Explorer.
- **Watch Folders & `.abproj` Projects** — Non-destructive `.abproj` JSON project files, per-feature action history with rollback, confirmation modals for destructive actions, and a background `notify` Watch Folder daemon that auto-packages dropped Inbox books into Outbox with settle-delay debouncing.
- **BYOK AI Research & Vision Cover Scoring** — Supports multiple named OpenAI-compatible providers (OpenAI, OpenRouter, Groq, DeepSeek, Ollama, LM Studio) with strictly one active at a time. Combines built-in book APIs with optional Tavily, Brave Search, or Serper snippets for side-by-side diff review, house-style blurb rewriting, intro script generation, and Vision-based retail sticker detection on cover candidates.

---

## Architecture

Prodio separates domain logic from the desktop shell so both the GUI and CLI share one pipeline:

| Path | Role |
|---|---|
| `crates/prodio-core` | Pure Rust library (`symphonia`, `lofty`, `image`, `keyring`, `notify`, `reqwest`, `tokio`) — zero Tauri dependency |
| `crates/prodio-cli` | Headless CLI wrapping `prodio-core` for terminal and server automation |
| `src-tauri` | Thin Tauri v2 desktop backend exposing typed IPC commands and native dialogs |
| `src/` | React 19 + TypeScript + Vite frontend (Studio, 5-tab Book Inspector, Templates, Watch Folders, Queue, Settings) |
| `brand/` | Monochromatic SVG/PNG logo suite and identity rules |
| `_shared/` & `features/` | Product spec, UX flows, architecture, and feature records |

---

## Prerequisites

- **Rust** (stable toolchain with `cargo`)
- **Node.js** `20+` and `npm`
- **FFmpeg** on `PATH` (or staged as a Tauri sidecar; see below)
- **Optional:** `whisper-cli` on `PATH` for local speech-to-text chapter naming

---

## Quick Start

### 1. Install Dependencies

```bash
npm install
```

### 2. Run the Desktop App

```bash
npm run tauri dev
```

To build a release bundle with a bundled FFmpeg sidecar (so end users do not need FFmpeg installed):

```bash
./_tools/fetch-ffmpeg-sidecar.sh
npm run tauri build
```

### 3. Run the Headless CLI

```bash
# Initialize a new non-destructive project
cargo run -p prodio-cli -- init --name "Dune" --out ./dune.abproj

# Scan a folder or .zip archive and print pre-flight JSON
cargo run -p prodio-cli -- scan /path/to/audiobook

# Inspect a saved .abproj file
cargo run -p prodio-cli -- inspect ./dune.abproj

# Pack a project's first book into a chapterized M4B
cargo run -p prodio-cli -- pack ./dune.abproj --out ./Dune.m4b

# Run a single Inbox -> Outbox watch pass
cargo run -p prodio-cli -- watch --inbox ./Inbox --outbox ./Outbox
```

---

## AI Providers & Security

- **OS Keychain Storage:** API keys are stored via Rust's `keyring` crate (macOS Keychain, Windows Credential Manager, Linux Secret Service) and can be updated or removed from **Settings → AI Providers**. Keys are never written to `localStorage`, JSON configs, or `.abproj` files.
- **Connection Tester:** Verifies reachability, latency, Structured Outputs (JSON mode), and Vision support before use.
- **Graceful Fallback:** AI research, blurb rewriting, and Vision cover checks degrade cleanly to deterministic local/API behavior when offline or when a non-Vision model is active.

---

## Testing & Verification

Run the full verification suite across Rust, TypeScript, and workspace docs:

```bash
# Rust tests, clippy, and formatting
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --check

# Frontend typecheck, Vitest suite, and production build
npm run typecheck
npm test
npm run build

# Workspace link integrity check
python3 -I _tools/links.py
```

---

## License

[MIT](LICENSE)
