# _shared - factory reference catalog

One job: route agents to the exact stable reference doc a stage needs. Never load the whole `_shared/` folder at once.

| File | Load when |
|---|---|
| [prd.md](prd.md) | checking product goals, user stories, testing seams, or scope boundaries |
| [ux-flow.md](ux-flow.md) | checking navigation graph, screen inventory, or empty/loading/error flows |
| [architecture.md](architecture.md) | designing workspace layout, crate boundaries, `.abproj` schema, or IPC |
| [toolchain.md](toolchain.md) | choosing audio, metadata, cover, archive, STT, or AI libraries and sidecars |
| [coding-standards.md](coding-standards.md) | writing Rust crates, Tauri commands, TypeScript, or tests |
| [ui-guidelines.md](ui-guidelines.md) | designing or building frontend screens, controls, or monochrome theme |
