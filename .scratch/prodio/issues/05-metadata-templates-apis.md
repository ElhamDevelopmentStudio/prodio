# 05: Metadata Override, Clean-Slate Stripper, Templates & Public Book APIs

**What to build:** Fetch baseline metadata from Audnexus, Open Library, Google Books, and Hardcover; apply reusable metadata profiles with dynamic naming tokens (`{Series} - Book {SeriesIndex}: {Title}`); and run one-click Clean Slate stripping of legacy/scene tags, comments, and URLs via `lofty` without re-encoding.

**Blocked by:** 02: Drag-and-Drop Ingestion, Natural Sorting & Pre-Flight Integrity Audit

**Status:** ready-for-agent

- [ ] Public metadata fetchers (Audnexus, Open Library, Google Books, Hardcover) run behind the mockable HTTP transport seam and map into Prodio's canonical metadata model
- [ ] Reusable metadata profiles expand dynamic tokens deterministically and persist in app config / `.abproj`
- [ ] Clean Slate stripper wipes stray comments, URLs, and legacy tags losslessly via `lofty`
- [ ] Inspector `Metadata` tab and `Intros & Templates` screen support fetching, template application, and Clean Slate
