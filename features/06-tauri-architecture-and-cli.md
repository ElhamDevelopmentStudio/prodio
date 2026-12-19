---
type: feature
id: "06-tauri-architecture-and-cli"
title: "Tauri Architecture, Watch Folders & Headless CLI"
description: "Watch folder Inbox->Outbox automation, standalone prodio-cli binary, and non-destructive .abproj JSON project files"
status: verified
priority: "P0"
crates: [notify, notify-debouncer-mini, clap, serde_json]
---

# 06 - Tauri Architecture, Watch Folders & Headless CLI

## Goal
Separate all audiobook processing into a headless Rust core (`prodio-core`) shared by the Tauri desktop app and a standalone CLI (`prodio-cli`), backed by non-destructive `.abproj` project files and automated Watch Folders.

## Requirements
- **Watch Folders (Automation):** Designate an "Inbox" folder where dropped audiobooks are auto-ingested (after filesystem settle debounce), queued with a chosen metadata/intro/export preset, and written to an "Outbox" folder.
- **CLI / Headless Mode:** Standalone `prodio-cli` binary inside the Cargo workspace running the exact same pipeline from terminal or server scripts (including headless `.abproj` execution).
- **Non-Destructive Project Files:** Save work-in-progress setups as lightweight `.abproj` JSON files so users can tweak covers, intros, chapters, or metadata later without re-importing audio.

## Toolchain & Crates
- `notify` + `notify-debouncer-mini` for cross-platform watch folder monitoring.
- `clap` for `prodio-cli` subcommands (`scan`, `pack`, `watch`, `export`).
- `serde` + `serde_json` + schema versioning for `.abproj` persistence.
- See [architecture.md](../_shared/architecture.md) and [toolchain.md](../_shared/toolchain.md).

## Acceptance Criteria
- [ ] `prodio-core` compiles and passes tests with zero Tauri dependencies.
- [ ] `.abproj` files round-trip losslessly and never mutate source audio files.
- [ ] Dropping a book into a configured Inbox folder automatically triggers ingestion and export to Outbox once file writes settle.
- [ ] `prodio-cli pack <project.abproj>` produces identical outputs to the Tauri GUI.

## Linked Artifacts
- Design / ADR: [01_design](../stages/01_design/CONTEXT.md)
