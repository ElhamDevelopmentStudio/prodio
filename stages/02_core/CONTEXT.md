# 02_core - implement Rust core and IPC

One job: implement the approved ADR in `prodio-core`, expose CLI subcommands where applicable, and wire thin Tauri IPC commands in `src-tauri`.

## Inputs
- Working (this run): `../01_design/output/{NN-slug}-adr.md`
- Reference (every run): `../../_shared/architecture.md`
- Reference (every run): `../../_shared/toolchain.md`
- Reference (every run): `../../_shared/coding-standards.md`

Do NOT load: `ui-guidelines.md`, `brand/`, or other features' ADRs.

## Process
1. If `../01_design/output/{NN-slug}-adr.md` is missing or unapproved, stop and say so.
2. Implement domain logic in `crates/prodio-core` with unit tests and synthetic fixtures (no Tauri dependency in `prodio-core`).
3. Expose matching commands in `crates/prodio-cli` (if headless-relevant) and thin wrappers in `src-tauri`.
4. Update the feature record's `status:` to `in-progress` and record a concise implementation summary in `output/`.

## Outputs
- `{NN-slug}-core.md` -> `output/` (summary of modules, IPC commands, and test results)
- Code in `crates/prodio-core/`, `crates/prodio-cli/`, and `src-tauri/`

## Check
Run `cargo test` and `cargo clippy -- -D warnings` from the workspace root, then write `output/check.md` with first line `pass` or `fail: <why>`.
