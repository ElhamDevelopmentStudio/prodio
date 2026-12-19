# 15: AI Packaging Assistant & Batch "Research All" Triage Queue

**What to build:** Add 10s-transcript Smart Chapter Naming, one-click house-style Blurb Rewriter + tagline, controlled-vocabulary Genre/Tag Normalization, verified-metadata Intro Script Generator, and multi-book Batch `AI Research Selected` triage (`Ready to Review`, `Low Confidence - Needs Check`, `Conflict Found`) honoring the max-concurrency semaphore.

**Blocked by:** 09: Auto-Splitter for Clumped Files (Silence/VAD + Optional Local Whisper), 13: AI Book Identification, Multi-Signal Research & Side-by-Side Diff UI

**Status:** ready-for-agent

- [ ] Smart Chapter Naming proposes clean chapter titles from 10s opening transcripts without altering chapter timestamps
- [ ] Blurb Rewriter, controlled-vocabulary Genre/Tag Normalizer, and Intro Script Generator produce structured, editable outputs
- [ ] Batch `AI Research Selected` processes multiple books under `max_ai_concurrency` semaphore and assigns triage badges (`Ready to Review`, `Low Confidence - Needs Check`, `Conflict Found`)
- [ ] Studio Batch Action Bar and Inspector UI expose all assistant actions and triage filters cleanly
