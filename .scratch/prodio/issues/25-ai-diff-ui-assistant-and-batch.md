# 25: AI Book Identification (Side-by-Side Diff UI), Packaging Assistant & Batch "Research All"

**What to build:** Wire the active OS-Keychain LLM + live search provider into the side-by-side `Current` vs `AI Proposed` diff table (confidence score, runtime-mismatch conflict badge, clickable source links, per-field checkboxes, `Apply Selected`), plus one-click Smart Chapter Naming, Blurb Rewriter, Genre Normalizer, Intro Script Generator, and Studio's multi-select Batch `AI Research Selected` triage queue.

**Blocked by:** 20: Auto-Splitter Toolbar & Local Whisper Adapter Integration, 21: Metadata Editor, Live Public Book APIs & Lossless Clean-Slate Stripper UI

**Status:** ready-for-agent

- [ ] `research_book_cmd`, `rewrite_blurb_cmd`, `normalize_genres_cmd`, and `generate_intro_script_cmd` Tauri commands wire `prodio-core` AI engines to the desktop frontend
- [ ] Inspector `Metadata & AI` tab renders the side-by-side `Current` vs `AI Proposed` diff table with confidence score, runtime-conflict warning, clickable source links, per-field checkboxes, and `Apply Selected` (never silent overwrite)
- [ ] One-click Blurb Rewriter, Genre Normalizer, and Intro Script Generator render editable results inside the Inspector
- [ ] Studio supports multi-select `AI Research Selected` with triage status badges (`Ready to Review`, `Low Confidence`, `Conflict Found`)
