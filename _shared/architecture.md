# Prodio Architecture

Stable system boundaries for the Prodio Tauri desktop app and headless CLI.

## Cargo & Repository Layout

```text
prodio/
├─ crates/
│  ├─ prodio-core/       # Pure Rust domain engine (no Tauri dependency)
│  │  ├─ ingest/         # Scanner, archive unpacker, natural sort, integrity checker
│  │  ├─ audio/          # Probing, waveform peaks, loudness, silence/VAD, FFmpeg runner
│  │  ├─ metadata/       # Tag read/write/strip (lofty), templates, external fetchers
│  │  ├─ cover/          # Cover studio (square pad, blur, badges), fetcher & scorer
│  │  ├─ packaging/      # Volumes, intros/outros, chapter editor, multi-format export
│  │  ├─ ai/             # OpenAI-compatible client, search providers, Whisper STT, diff engine
│  │  ├─ queue/          # Tokio + Rayon job scheduler with pause/resume & thread cap
│  │  ├─ project/        # Non-destructive .abproj JSON model & persistence
│  │  └─ watch/          # Inbox -> preset -> Outbox filesystem watcher
│  └─ prodio-cli/        # Headless CLI binary wrapping prodio-core
├─ src-tauri/            # Thin Tauri v2 shell: IPC commands, events, sidecar resolution, keyring
└─ src/                  # Frontend SPA (TypeScript + Vite + React/Tailwind, monochrome studio UI)
```

## Architectural Rules

1. **Core is headless:** `prodio-core` must compile and run without Tauri. Every processing operation is callable from both `prodio-cli` and `src-tauri`.
2. **Thin IPC layer:** `src-tauri` translates frontend commands to `prodio-core` calls and forwards structured progress/log events via Tauri Channels/Events. No business logic in `src-tauri`.
3. **Non-destructive `.abproj` projects:** Source audio is never mutated in place. A `.abproj` JSON file stores source file references (plus hashes), track ordering, chapter markers, intro/outro bindings, metadata overrides, cover recipe, and export presets.
4. **Secrets in OS Keychain:** LLM and search API keys live exclusively in the OS keychain via `keyring`. Project files and app settings store only provider IDs, base URLs, model names, and non-secret flags.
5. **Streaming progress & cancellation:** Every long-running job accepts a cancellation token (`tokio_util::sync::CancellationToken`) and emits typed progress snapshots (`percent`, `stage`, `eta_secs`, `current_item`).
6. **Lossless fast-path first:** Before invoking FFmpeg transcoding, the planner checks whether audio streams are untouched (metadata/chapters/cover only) and routes through native taggers (`lofty`) or FFmpeg `-c copy`.
