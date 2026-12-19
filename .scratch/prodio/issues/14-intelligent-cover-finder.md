# 14: Intelligent Cover Art Finder, Quality Scorer & Picker Gallery

**What to build:** Fetch candidate covers from Open Library, Google Books, iTunes/Apple Books artwork API, Audnexus, and web image search; rank candidates by resolution (1400-3000px), 1:1 aspect ratio, and absence of retail stickers/watermarks (via optional Vision check); and present the `#1 Recommendation` + runner-up picker gallery with custom drop and `Generate Square Padding`.

**Blocked by:** 06: Cover Art Studio (1:1 Square Blur-Pad & Vector Badges), 12: BYOK LLM & Search Provider Settings (OS Keychain + Connection Tester)

**Status:** ready-for-agent

- [ ] Multi-source cover fetcher pulls and deduplicates candidate images from Open Library, Google Books, iTunes/Apple Books, Audnexus, and web search
- [ ] Quality scorer ranks candidates deterministically by resolution and 1:1 aspect ratio, plus optional Vision-model penalty for promotional stickers/watermarks
- [ ] Cover Studio UI displays the `#1 AI Recommendation` hero, horizontal runner-up strip, custom drop slot, and `Generate Square Padding` toggle
- [ ] Seam tests verify ranking order, deduplication, graceful Vision fallback, and cover selection persistence
