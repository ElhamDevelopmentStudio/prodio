# 01_design - turn a feature into an ADR

One job: produce a concrete Architecture Decision Record (ADR) and IPC contract for one feature record before any code is written.

## Inputs
- Working (this run): `../../features/{NN-slug}.md` (the selected feature record)
- Reference (every run): `../../_shared/prd.md`
- Reference (every run): `../../_shared/architecture.md`
- Reference (every run): `../../_shared/toolchain.md`
- Reference (every run): `../../_templates/adr.md`

Do NOT load: other feature records, frontend UI guidelines, or unrelated stages' outputs.

## Process
1. If the target feature record is missing or already `verified`, stop and confirm with the user.
2. Copy `_templates/adr.md` structure and define exact Rust types, `.abproj` schema additions, hybrid toolchain picks (native Rust crates vs. FFmpeg sidecar), Tauri IPC commands/channels, and edge cases.
3. Update the feature record's frontmatter `status:` to `designing` and link the ADR path.

## Outputs
- `{NN-slug}-adr.md` -> `output/`

## Check
A person reviews `output/{NN-slug}-adr.md` and confirms the crate choices, `.abproj` schema, and IPC signatures before moving to `02_core`. Edit in place; `02_core` reads whatever is here.
