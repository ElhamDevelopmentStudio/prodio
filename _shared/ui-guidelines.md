# UI & Brand Guidelines

Monochromatic studio aesthetic for Prodio's desktop interface.

## Visual Identity

- **Brand assets:** Use the SVGs in [brand/CONTEXT.md](../brand/CONTEXT.md). Never recolor the logo outside monochrome (`#0A0A0A`, `#FAFAFA`, or `currentColor`).
- **Palette:** High-contrast Swiss monochrome studio:
  - Light surface: `#FAFAFA` canvas, `#FFFFFF` cards, `#E5E5E5` hairline borders, `#0A0A0A` primary text/actions, `#525252` secondary text.
  - Dark surface: `#0A0A0A` canvas, `#141414` cards, `#262626` hairline borders, `#FAFAFA` primary text/actions, `#A3A3A3` secondary text.
  - Semantic status badges (subtle, restrained): only for pass/warn/conflict/error indicators in queue & AI diff review; keep chrome strictly neutral.
- **Typography:** Clean geometric sans (`Inter` / system UI) for interface chrome; tabular monospace (`JetBrains Mono` / `SF Mono`) for timestamps (`00:14:32.500`), LUFS values (`-16.0 LUFS`), bitrates, and chapter numbers.

## Ergonomics

- **Drag-and-drop first:** Root window accepts folders, audio files, archives, and custom cover images with clear drop-zone affordances.
- **Timeline & waveform:** Smooth zoom/pan, keyboard shortcuts for dropping/merging/deleting chapter markers, instant scrub preview.
- **AI Diff Review:** Side-by-side `Current` vs `AI Proposed` table with per-field checkboxes, confidence badges, and clickable source links.
- **Batch Queue:** Persistent bottom drawer or dedicated tab showing per-book progress bars, ETA, pause/resume, and thread slider.
