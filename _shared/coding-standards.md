# Coding Standards

Stable engineering rules for Prodio across Rust (`prodio-core`, `prodio-cli`, `src-tauri`) and TypeScript (`src/`).

## Rust

- **Error handling:** Use `thiserror` for typed domain errors in `prodio-core` and serialize structured error codes/messages to Tauri IPC. Reserve `anyhow` for `prodio-cli` entry points.
- **No panics in library code:** Avoid `.unwrap()` and `.expect()` in `prodio-core` and `src-tauri` outside tests.
- **Bounded concurrency:** Respect the user's `max_cpu_threads` (Rayon pool) and `max_ai_concurrency` (Tokio semaphore) settings everywhere.
- **Deterministic sorting & paths:** Normalize paths with `PathBuf`, handle Unicode filenames cleanly, and never assume case-sensitive filesystems.
- **Serialization:** Use `serde` with explicit `#[serde(rename_all = "camelCase")]` on IPC DTOs so Rust and TypeScript stay aligned.

## Tauri IPC

- One command per clear user action; return `Result<T, ApiError>`.
- Stream progress/logs via Tauri `Channel<ProgressEvent>` rather than polling.
- Never pass API keys over unencrypted logs or persist them in `.abproj` or `localStorage`.

## Frontend (TypeScript)

- Strict TypeScript (`strict: true`); no `any` in IPC bindings or domain models.
- Keep IPC wrappers in a single typed `src/lib/ipc.ts` module.
- Never overwrite user metadata silently: AI proposals must always render through the side-by-side diff confirmation flow.

## Testing

- Unit tests alongside modules in `prodio-core` using tiny generated WAV/MP3/M4B fixtures (no copyrighted audiobooks in git).
- Integration tests for `.abproj` round-trip serialization, natural sorting, chapter shifting, and lossless pass-through planning.
- Run `cargo fmt --check`, `cargo clippy -- -D warnings`, and `cargo test` in stage `04_verify`.
