# 21: Metadata Editor, Live Public Book APIs & Lossless Clean-Slate Stripper UI

**What to build:** Full editable metadata form in the Inspector `Metadata & AI` tab with live search across Audnexus, Open Library, Google Books, and Hardcover, one-click application of saved Metadata Templates (`{Series} - Book {SeriesIndex}: {Title}`), and a confirmation-gated **Clean Slate** tag stripper wired to `lofty`.

**Blocked by:** 16: Book Inspector Shell & Native `.abproj` Open / Save Dialogs, 17: Live HTTP Transport (`reqwest`) & Real Keychain-Backed Connection Tester

**Status:** ready-for-agent

- [ ] `fetch_book_metadata` Tauri command queries Audnexus, Open Library, and Google Books via `ReqwestHttpTransport`
- [ ] Inspector `Metadata & AI` tab renders a clean structured metadata editor (Title, Subtitle, Author, Narrator, Series, Series #, Year, Publisher, ISBN, ASIN, Genres, Blurb)
- [ ] Users can search public APIs, apply any saved Metadata Template, or run confirmation-gated `Clean Slate` tag stripping via `clean_slate_file`
- [ ] Seam tests verify metadata editing, template token expansion, API result application, and Clean Slate confirmation
