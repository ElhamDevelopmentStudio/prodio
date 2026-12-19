---
type: adr
feature: "{NN}-{slug}"
status: draft
---

# ADR: {Feature Title}

## Context
{Link to the feature record and summarize the problem.}

## Architecture & Data Model
{Rust structs, `.abproj` fields, and module boundaries in `prodio-core`.}

## Toolchain Choices
{Exact crates / FFmpeg filters / sidecars selected and why.}

## Tauri IPC Contract
- Commands: `{command_name(args) -> Result<T, ApiError>}`
- Events / Channels: `{event payload}`

## Edge Cases & Failure Modes
- {Edge case -> handling}

## Verification Plan
- {Unit tests, fixture tests, and manual UI checks}
