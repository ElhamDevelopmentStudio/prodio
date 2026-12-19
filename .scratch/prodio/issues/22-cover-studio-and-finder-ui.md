# 22: Cover Art Studio UI & Intelligent Multi-Source Cover Finder Gallery

**What to build:** Live `Cover Studio` tab that fetches and ranks covers from iTunes/Apple Books (1400×1400), Audnexus, Open Library, and Google Books, displays the `#1 Recommendation` + runner-up strip, accepts custom Finder/dropped images, and live-previews `2400x2400` / `3000x3000` blurred 1:1 square padding, badges, and corner watermarks.

**Blocked by:** 16: Book Inspector Shell & Native `.abproj` Open / Save Dialogs, 17: Live HTTP Transport (`reqwest`) & Real Keychain-Backed Connection Tester

**Status:** done

- [x] `find_cover_candidates` Tauri command fetches and ranks cover art via `ReqwestHttpTransport`
- [x] Inspector `Cover Studio` tab displays the `#1 AI Recommendation` hero, runner-up gallery strip, custom image Finder picker, `Blur Pad` vs `Center Crop` toggle, `2400x2400`/`3000x3000` resolution picker, badge text, and corner watermark toggle
- [x] Live cover rendering invokes `render_cover_preview` and stores the cover recipe non-destructively on the book
- [x] Seam tests verify candidate selection, square-padding toggle, and badge recipe updates
