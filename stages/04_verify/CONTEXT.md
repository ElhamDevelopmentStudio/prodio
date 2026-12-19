# 04_verify - verify end-to-end and close feature

One job: run the full verification suite, validate ICM workspace integrity, and mark the feature record `verified`.

## Inputs
- Working (this run): `../02_core/output/{NN-slug}-core.md`
- Working (this run): `../03_ui/output/{NN-slug}-ui.md`
- Working (this run): `../../features/{NN-slug}.md`
- Reference (every run): `../../_shared/coding-standards.md`

Do NOT load: unrelated features or raw `_shared/` design docs.

## Process
1. Confirm every acceptance criterion in `../../features/{NN-slug}.md` is satisfied and checked off.
2. Run Rust verification: `cargo fmt --check && cargo clippy -- -D warnings && cargo test`.
3. Run workspace integrity scripts:
   - `python3 -I _tools/links.py`
   - `python3 -I _tools/index.py features`
4. Update the feature record's frontmatter `status:` to `verified` and rerun `python3 -I _tools/index.py features`.

## Outputs
- `{NN-slug}-verify.md` -> `output/` (test counts, acceptance checklist results)

## Check
Script + person check: all commands exit 0, `output/check.md` first line is `pass`, and the feature record shows `status: verified` in `features/_index.md`.
