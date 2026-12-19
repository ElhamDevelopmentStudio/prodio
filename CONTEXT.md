# Prodio - delivery pipeline and feature library

The flow in one line: pick a feature record, design its contracts, implement the Rust core + IPC, wire the Tauri UI, and verify before shipping.

## Pipeline (`stages/`)

| Stage | Job |
|---|---|
| [01_design](stages/01_design/CONTEXT.md) | turn a feature record into an ADR and IPC contract |
| [02_core](stages/02_core/CONTEXT.md) | implement headless Rust crate logic and Tauri commands |
| [03_ui](stages/03_ui/CONTEXT.md) | build UI views and wire Tauri commands |
| [04_verify](stages/04_verify/CONTEXT.md) | run tests, lints, link checks, and update record status |

## Feature library (`features/`)

Each of Prodio's 10 feature domains lives as a record in [features/](features/CONTEXT.md) with a `status:` line (`planned -> designing -> in-progress -> verified`). Rebuild [features/_index.md](features/_index.md) with `python3 -I _tools/index.py features`.

## Factory vs. product

- **Factory (stable, every run):** `_shared/` (`architecture.md`, `toolchain.md`, `coding-standards.md`, `ui-guidelines.md`), `brand/`, `_templates/`
- **Product (per feature/run):** `features/*/`, `stages/*/output/`, and the future Cargo/Tauri source tree (`crates/`, `src-tauri/`, `src/`)

Status is whatever exists on disk: a stage is complete when its `output/` holds the named artifact and any `check.md` there begins with `pass`.
