# 06: Cover Art Studio (1:1 Square Blur-Pad & Vector Badges)

**What to build:** Auto-crop or pad rectangular book covers to `2400x2400` or `3000x3000` 1:1 square with blurred background fill, composite optional crisp SVG overlay badges ("Complete Series", "Volume 1", corner platform watermark), and embed/export covers cleanly.

**Blocked by:** 05: Metadata Override, Clean-Slate Stripper, Templates & Public Book APIs

**Status:** ready-for-agent

- [ ] Pure-Rust image pipeline (`image` + blur pad + badge overlay) outputs exact `2400x2400` or `3000x3000` 1:1 JPEG/PNG covers
- [ ] Optional badges ("Complete Series", "Volume 1", custom label, corner Prodio/platform watermark) composite cleanly
- [ ] Cover recipe persists non-destructively in `.abproj` and embeds into exported audio / standalone `cover.jpg`
- [ ] Inspector `Cover Studio` tab renders live preview, square-padding toggle, badge toggles, and custom image drop slot
