# 13: AI Book Identification, Multi-Signal Research & Side-by-Side Diff UI

**What to build:** Extract multi-signal local clues (folder name, filenames, exact runtime, stray tags, optional 30-60s local Whisper opening transcript), cross-verify via live search + book APIs against actual audio duration to catch abridged/edition conflicts, and render a side-by-side `Current` vs `AI Proposed` diff card with confidence score, clickable source links, per-field checkboxes, and `Apply Selected`.

**Blocked by:** 05: Metadata Override, Clean-Slate Stripper, Templates & Public Book APIs, 12: BYOK LLM & Search Provider Settings (OS Keychain + Connection Tester)

**Status:** ready-for-agent

- [ ] Multi-signal clue extractor aggregates folder, filenames, exact duration, stray tags, and optional opening transcript before querying providers
- [ ] Cross-verifier compares matched edition runtime against actual audio duration (>10% delta flags `Conflict Found` / lowers confidence)
- [ ] Diff engine returns field-by-field `Current` vs `AI Proposed` entries with confidence scores and source URLs; never mutates metadata silently
- [ ] Metadata & AI Diff UI renders side-by-side diff table with per-field checkboxes, source links, and `Apply Selected`
