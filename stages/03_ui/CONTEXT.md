# 03_ui - build monochrome UI and wire IPC

One job: build the frontend views and interactions for the feature and wire them to the typed Tauri IPC commands from `02_core`.

## Inputs
- Working (this run): `../01_design/output/{NN-slug}-adr.md`
- Working (this run): `../02_core/output/{NN-slug}-core.md`
- Reference (every run): `../../_shared/ux-flow.md`
- Reference (every run): `../../_shared/ui-guidelines.md`
- Reference (every run): `../../_shared/coding-standards.md`
- Reference (every run): `../../brand/CONTEXT.md`

Do NOT load: `_shared/toolchain.md` or Rust implementation details outside the IPC contract.

## Process
1. If `../02_core/output/check.md` does not start with `pass`, stop and return to `02_core`.
2. Add typed wrappers in `src/lib/ipc.ts` matching the ADR's IPC contract.
3. Build the UI components in `src/` following Prodio's monochrome studio design rules, drag-and-drop ergonomics, and explicit confirmation flows (no silent overwrites).
4. Record screens/components built and manual interaction notes in `output/`.

## Outputs
- `{NN-slug}-ui.md` -> `output/`
- Code in `src/`

## Check
Run frontend typecheck and build (`npm run typecheck && npm run build`) and verify the UI in `tauri dev`; write `output/check.md` with first line `pass` or `fail: <why>`.
