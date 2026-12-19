# Prodio - UX Flow & Navigation Architecture

Monochromatic desktop studio flow map designed with Progressive Disclosure, Miller's Law (5 primary sections), Hick's Law (one primary decision per screen), and a strict 3-click ceiling to any key action.

> Note on `ux-flow` boundaries: Prodio is a fresh Tauri desktop project (not a StyleSeed repo; `DESIGN-LANGUAGE.md` and `components/patterns/` are absent). This document establishes the complete navigation graph, screen inventory, composition hierarchy, and edge-case recovery states aligned with [ui-guidelines.md](ui-guidelines.md) and [brand/CONTEXT.md](../brand/CONTEXT.md).

## 1. Navigation Pattern

Prodio combines three proven patterns tuned for desktop audiobook production:
- **Primary Rail (Left Sidebar — 5 top-level destinations, Miller's Law):**
  1. `Studio` (Workspace / Active Books & Volumes — default home)
  2. `Intros & Templates` (Reusable Marketing Assets & Metadata Presets)
  3. `Watch Folders` (Inbox -> Preset -> Outbox Automation)
  4. `Queue` (Concurrent Batch Export & AI Research Jobs)
  5. `Settings` (BYOK LLM, Search Providers, Audio/CPU Defaults)
- **Hub & Spoke (Inside Studio):** Book/Volume Library Grid -> Book Inspector Workspace (with 5 focused sub-tabs: `Tracks & Integrity`, `Chapters & Timeline`, `Metadata & AI Diff`, `Cover Studio`, `Audio & Export`) -> back to Studio.
- **Persistent Queue Drawer (Bottom Status Bar):** Always visible when jobs are running (1 click to expand/pause/resume without losing current editing context).

## 2. Master User Flow Diagram (ASCII)

```text
                         +----------------------------------+
                         |        APP LAUNCH / HOME         |
                         |  [Studio: Library & Drop Zone]   |
                         +----------------+-----------------+
                                          |
          +---------------+---------------+---------------+---------------+
          |               |               |               |               |
          v               v               v               v               v
  [Drag & Drop /     [Open Book /    [Select Multiple] [Global Rail]   [Global Rail]
   Open .abproj]      Volume Card]         |            Intros &        Watch Folders
          |               |                |            Templates       & Settings
          v               |                v                |               |
  +---------------+       |      +-------------------+      v               v
  | Auto-Scan &   |       |      | Batch Action Bar  |  [Asset/Preset   [Inbox->Outbox
  | Pre-Flight    |       |      | - AI Research All |   CRUD Library]   Rules & BYOK
  | Integrity     |       |      | - Build Box-Set   |                   Test Conn.]
  | Drawer        |       |      | - Batch Export    |
  +-------+-------+       |      +---------+---------+
          |               |                |
     [Issues?]            |                v
     /       \            |      +-------------------+
   Yes        No          |      | Batch AI Triage   |
    |          |          |      | (Ready / Low Conf |
    v          |          |      |  / Conflict)      |
[Fix / Skip    |          |      +---------+---------+
 Corrupt Files]|          |                |
    \          /          |                | (Click any book -> opens AI Diff)
     v        v           v                v
  +----------------------------------------------------------+
  |                BOOK / VOLUME INSPECTOR                   |
  |  TopBar: [<- Studio] [Book Title] [Save .abproj] [Export]|
  +-----+-------------+--------------+------------+----------+
        |             |              |            |
        v             v              v            v
  [1. Tracks &   [2. Chapters &  [3. Metadata  [4. Cover    [5. Audio &
   Volumes]       Timeline]       & AI Diff]    Studio]      Export]
   - Natural      - Waveform      - Fetch APIs  - AI Scorer  - ACX LUFS
     sort           editor        - Templates   - Gallery    - Silence trim
   - Box-set      - Silence/VAD   - Clean Slate - Blur Pad   - Voice EQ
     grouping       auto-split    - AI Research - Badges     - Speed 1.25x
   - Intro/Outro  - Whisper 5s      -> Diff     - Custom     - Lossless
     toggles        chapter ID      Confirm       Drop         indicator
                                    (Checkboxes)             - Multi-Format
                                                               & Sidecars
                                                                   |
                                                                   v
                                                        +--------------------+
                                                        |   ENQUEUE EXPORT   |
                                                        | (Bottom Drawer /   |
                                                        |  Queue Screen)     |
                                                        +---------+----------+
                                                                  |
                                                   +--------------+--------------+
                                                   |                             |
                                                   v                             v
                                          [Pause / Resume /            [Complete: Reveal in
                                           Thread Slider]               Finder / Open Folder]
```

## 3. Core Linear Sub-Flows (Entry -> Exit)

### Flow A: Raw Folder to Packaged M4B (Happy Path, <= 3 clicks from drop)
```text
Drop Folder -> Pre-Flight Clean (auto-grouped) -> Click Book -> [Optional: AI Research -> Apply Selected] -> Export -> Reveal Output
```

### Flow B: Clumped Single File -> Auto-Split & Named Chapters
```text
Book Inspector -> Chapters & Timeline -> [Auto-Split (Silence/VAD)] -> Toggle [Whisper 5s Naming] -> Review/Drag Markers on Waveform -> Save .abproj
```

### Flow C: Batch AI Metadata & Cover Curation ("Research All")
```text
Studio (Multi-select books) -> [AI Research Selected] -> Queue streams progress -> Triage Badges (Ready / Low Conf / Conflict) -> Click Book -> Side-by-Side Diff (Current vs AI Proposed + Source Links) -> Check Fields -> [Apply Selected] -> Cover Picker (#1 Pick / Square Pad) -> Batch Export
```

### Flow D: First-Time BYOK AI & Search Setup
```text
Settings -> AI & Search -> Enter Base URL, Model, API Key (saved to OS Keychain) -> Select Search Provider -> [Test Connection] -> Inline Badge (Latency ms | JSON Mode ✓ | Vision ✓) -> Save
```

## 4. Screen Inventory

| Screen | Primary Question Answered | Key Components (Information Pyramid) | Max Clicks from Home |
|---|---|---|---|
| **Studio (Home)** | *What audiobooks am I working on right now?* | Full-canvas drag-and-drop zone, KPI summary strip (Books Ready / Needs Review / Active Jobs), Book & Volume Card Grid with status pills, Multi-select Batch Action Bar. | 0 |
| **Pre-Flight Integrity Drawer** | *Are these source files healthy before I spend time on them?* | Summary counts (Valid / Warnings / Errors), grouped file list flagging zero-byte files, bitrate/sample-rate mismatches, and duplicate titles, one-click `Exclude Broken` or `Proceed Anyway`. | 1 (auto on drop) |
| **Inspector: Tracks & Volumes** | *Are my tracks and multi-book volumes in the right order?* | Natural-sort toggle, drag-reorder track list, Box-Set/Volume container tree (shift vs nested chapters), Per-volume Intro/Outro selector + silence/crossfade controls. | 1 |
| **Inspector: Chapters & Timeline** | *Where do chapters start and what are they called?* | Interactive monochrome waveform canvas (zoom/pan/scrub), chapter marker handles, `Auto-Split (VAD/Silence)` + `Whisper Naming` toolbar, editable chapter table. | 2 |
| **Inspector: Metadata & AI Diff** | *Is this book's metadata accurate and compliant with house style?* | Action bar (`Fetch APIs`, `Apply Template`, `Clean Slate`, `AI Research`, `Rewrite Blurb`, `Draft Intro Script`), side-by-side `Current` vs `AI Proposed` diff table with confidence score, source links, and per-field checkboxes (`Apply Selected`). | 2 |
| **Inspector: Cover Studio** | *Does this book have a crisp 1:1 square cover?* | Hero `#1 AI Recommendation` preview (`2400x2400` / `3000x3000`), `Generate Square Padding (Blur)` toggle, badge/watermark overlay toggles, horizontal runner-up gallery strip, custom drag-and-drop slot. | 2 |
| **Inspector: Audio & Export** | *How will this book sound and what formats will be emitted?* | Lossless Pass-Through status banner (`Instant Stream Copy` vs `Re-Encode Required`), ACX Loudness toggle (`-16/-19 LUFS`), Silence Trim, Voice EQ presets, Speed selector, Multi-Format preset checkboxes (M4B, MP3 single/split, FLAC/OPUS/OGG) + Sidecar toggles, primary `Add to Queue` CTA. | 2 |
| **Intros & Templates** | *What reusable branding and metadata presets do I have?* | Split view: Marketing Audio Library (intros/outros with quick play preview) + Metadata/Export Template editor with live token preview (`{Series} - Book {SeriesIndex}: {Title}`). | 1 |
| **Watch Folders** | *What folders are being packaged automatically?* | List of Inbox -> Preset -> Outbox rules, live watcher status pill, settle-delay setting, recent auto-processed log. | 1 |
| **Queue** | *What is processing right now and how fast?* | Global controls (`Pause All`, `Resume`, `Max CPU Threads` slider), per-book progress cards with stage label, percentage, ETA, cancel/retry, and `Reveal in Finder` on completion. | 1 |
| **Settings** | *How are my AI providers, search tools, and defaults configured?* | OpenAI-compatible BYOK form (Keychain-backed), Search Provider toggle, `Test Connection` capability matrix (Latency / JSON / Vision), AI concurrency & token guardrails, default output paths. | 1 |

## 5. Edge Cases, Empty States & Recovery Paths

| Screen | Empty State | Loading State (Skeleton, No Card Spinners) | Error State & Recovery Path |
|---|---|---|---|
| **Studio (Home)** | Centered monochrome drop zone with Prodio glyph, "Drop audiobook folders, `.m4b`, or `.zip`/`.rar` here", plus secondary `Open .abproj` and `Configure Watch Folder` actions. | Shimmering skeleton cards matching Book Card geometry while `.abproj` or folder scan initializes. | Unreadable archive or unsupported path -> Non-blocking error banner with `Inspect Log`, `Skip File`, or `Retry`. |
| **Pre-Flight Integrity** | All files valid -> collapses automatically into a subtle green/monochrome `Verified` pill (progressive disclosure). | Progressive streaming rows with skeleton duration/bitrate cells as `symphonia` scans in parallel. | Corrupt/zero-byte files found -> Highlighted inline with `Exclude File`, `Replace File`, or `Continue Without`. |
| **Chapters & Timeline** | Single unchaptered track -> Prominent inline prompt: `No chapters detected — Run Auto-Split (Silence + VAD)`. | Waveform skeleton bar filling left-to-right as peak buckets stream from Rust; Whisper slice progress bar per candidate split. | Whisper model missing -> Inline recovery card with `Download Model` or `Use Silence-Only Split`. |
| **Metadata & AI Diff** | No AI run yet -> Standard editable metadata form with `Fetch from APIs` and `AI Research` actions. | Shimmering skeleton rows in the `AI Proposed` column with step status (`Extracting clues -> Searching -> Cross-checking runtime`). | LLM/Search failure or rate-limit -> Inline error with `Retry`, `Switch to Free Book APIs`, or `Check Settings`; duration mismatch -> `Conflict Found` badge prompting manual edition selection. |
| **Cover Studio** | No embedded cover -> Square placeholder with `Find Covers Automatically` and `Drop Custom Image`. | Skeleton hero square + 5 skeleton thumbnail tiles in the runner-up strip. | Image fetch timeout or Vision unavailable -> Gracefully degrades to resolution + aspect-ratio ranking with a subtle notice (`Vision check skipped`) and `Retry`. |
| **Queue** | "Queue is idle" with shortcut to `Return to Studio` or `Configure Watch Folder`. | Skeleton job row until FFmpeg `-progress` emits first frame/timestamp. | Encode failure (e.g. disk full, permission denied) -> Job marked `Failed` with exact human-readable cause, `Retry Job`, `Change Output Folder`, and `Copy Diagnostics`. |
| **Settings (BYOK)** | Default local-friendly hint (Ollama / OpenRouter / OpenAI presets) with `Test Connection` disabled until required fields are filled. | Skeleton capability pills (`Latency`, `JSON Mode`, `Vision`) while probe request runs. | Auth 401 / unreachable host -> Inline error detailing status code with `Re-enter Key`, `Verify Base URL`, and `Retry Test`. |
