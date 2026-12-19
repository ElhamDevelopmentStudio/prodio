# Hybrid Media, Audio & AI Toolchain

Prodio does **not** shell out to `ffmpeg` when a native Rust library is faster, safer, or more accurate. Use the right tool per job.

## Decision Matrix

| Task | Primary Tool / Crate | Fallback / Companion | Why |
|---|---|---|---|
| Metadata read / write / strip (MP3 ID3v2.3/2.4 `CHAP`, M4B/MP4 atoms, FLAC, OGG, Opus) | `lofty` (Rust) | `mp4ameta` / `ffmpeg` | In-process, millisecond speed, lossless clean-slate stripping without spawning processes. |
| Fast audio probing, codec/bitrate audit & corruption scan | `symphonia` (Rust) | `ffprobe` sidecar (WMA / exotic) | Pure-Rust packet/header inspection; flags zero-byte files and bitrate mismatches in parallel via `rayon`. |
| Visual timeline waveform peak generation | `symphonia` (Rust) | `ffmpeg` PCM pipe | Computes downsampled min/max peak arrays directly in Rust without massive temp files. |
| Loudness analysis (ACX -16 / -19 LUFS, True Peak) | `ebur128` (Rust) | `ffmpeg` `loudnorm` pass 1 | Fast in-process ITU-R BS.1770 measurement; feeds exact linear gain into FFmpeg pass 2. |
| Silence & speech-boundary detection | `silero-vad` via `ort` (ONNX) + `ffmpeg` `silencedetect` | `silencedetect` only | VAD distinguishes spoken chapter starts from intro music or room noise. |
| Local speech-to-text (intro ID & chapter naming) | `whisper-rs` (`whisper.cpp` bindings) | Optional sidecar binary | Hardware-accelerated (Metal/CoreML on macOS, CUDA/Vulkan on Win/Linux); transcribes 5-60s slices only. |
| Cover art studio (2400/3000px square, blurred pad, badges) | `image` + `fast_image_resize` + `resvg` / `tiny-skia` | — | Pure Rust SIMD resizing, crisp SVG watermark/badge compositing, zero external binaries. |
| Archive ingestion (`.zip`, `.rar`, `.7z`) | `zip` + `compress-tools` (`libarchive`) | `unrar` crate | Direct streaming extraction without requiring system `unzip`/`unrar`. |
| Transcoding, EQ/denoise/de-ess, tempo, multi-format muxing | Bundled `ffmpeg` sidecar (`tauri-plugin-shell`) | — | Unmatched codec/filter coverage: `loudnorm`, `afftdn`, `deesser`, `atempo`/`rubberband`, `-c copy`, M4B/MP3/OPUS/FLAC muxing. |
| AAC encoding quality | Platform native (`aac_at` on macOS) | `libfdk_aac` / built-in `aac` | Higher speech transparency at 64-128 kbps than stock FFmpeg AAC. |
| Natural track sorting | `natord` / `alphanumeric-sort` | Embedded track/disc tags | Sorts `Chapter 2` before `Chapter 10` reliably. |
| Concurrency & scheduling | `tokio` + `rayon` | — | Async I/O for network/AI/watch folders; bounded `rayon` pool for CPU-bound DSP/scanning. |
| Watch folders | `notify` + `notify-debouncer-mini` | — | Cross-platform FS events with settle-delay so partial copies are never ingested early. |
| Secure key storage | `keyring` | — | Native macOS Keychain, Windows Credential Manager, Linux Secret Service. |
| HTTP / LLM / Search / Metadata APIs | `reqwest` + `serde` + `schemars` | — | Typed JSON schemas for OpenAI-compatible structured outputs and vision checks. |

## Sidecar Rules

- Bundle static `ffmpeg` (and `ffprobe` if needed) via Tauri's `externalBin` per target triple.
- Never assume system `PATH` binaries exist.
- Always parse FFmpeg `-progress pipe:1` machine-readable output for accurate progress bars and ETA.
