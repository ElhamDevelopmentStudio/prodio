# Prodio

Tauri audiobook packaging, audio processing, and AI metadata tooling workspace (ICM Pipeline + Feature Record Library).

## Where things live

| Folder | What it holds |
|---|---|
| `CONTEXT.md` | pipeline overview and factory/product split |
| `stages/` | feature delivery pipeline (`01_design` -> `04_verify`) |
| `features/` | record library of the 10 feature domains (indexed in `features/_index.md`) |
| `_shared/` | factory: architecture, hybrid toolchain, coding standards, product spec |
| `_templates/` | blank starters for new features and ADRs |
| `brand/` | monochromatic SVG logo suite and identity rules |
| `_tools/` | workspace scripts (`links.py`, `index.py`, `viz.py`) |

## Route by what you are doing

| If | Go to | Then stop at |
|---|---|---|
| picking or checking feature status | [features/_index.md](features/_index.md) | choose a `planned` record |
| designing a feature or ADR | [01_design](stages/01_design/CONTEXT.md) | stage check |
| building Rust core / Tauri IPC | [02_core](stages/02_core/CONTEXT.md) | stage check |
| building frontend UI / wiring | [03_ui](stages/03_ui/CONTEXT.md) | stage check |
| verifying tests, clips, and links | [04_verify](stages/04_verify/CONTEXT.md) | stage check |
| checking product spec or UX flows | [prd](_shared/prd.md) · [ux-flow](_shared/ux-flow.md) | follow scope and flows |
| checking architecture or toolchain | [architecture](_shared/architecture.md) · [toolchain](_shared/toolchain.md) | follow constraints |
| using brand assets | [brand](brand/CONTEXT.md) | monochrome rules |

## The one rule

Nothing moves to the next stage until the current stage's check passes (`check.md` first line `pass` or person sign-off).
