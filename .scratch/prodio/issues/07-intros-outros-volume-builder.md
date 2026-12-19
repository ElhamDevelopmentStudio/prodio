# 07: Global Intro/Outro Library & Multi-Book Volume / Box-Set Builder

**What to build:** Manage reusable platform intros, outros, stingers, and sponsor reads in `Intros & Templates`, toggle them per volume with configurable silence buffers or crossfades, and combine multiple audiobooks into a single Volume/Box-Set container with auto-shifted chapter numbers or hierarchical `Part -> Chapter` markers.

**Blocked by:** 03: Bundled FFmpeg Sidecar, Lossless Fast-Path & First M4B Export with Batch Queue

**Status:** ready-for-agent

- [ ] Global Intro/Outro asset library stores reusable audio clips with per-volume prepend/append toggles, silence gap (e.g. 1.5s), and crossfade options
- [ ] Volume/Box-Set builder merges multiple books with either shifted linear chapter numbering (`Ch 1-10`, `Ch 11-20`) or hierarchical `Part 1: Book Title -> Chapter 1` markers
- [ ] Export pipeline concatenates intros/outros and multi-book tracks seamlessly with exact adjusted chapter timestamps
- [ ] UI supports Intro/Outro library management and drag-and-drop Volume/Box-Set assembly in `Tracks & Volumes`
