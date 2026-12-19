# brand - Prodio monochrome identity assets

One job: hold the canonical monochromatic SVG logo suite for Prodio (app icon, UI glyph, and wordmarks).

## Assets
- `prodio-mark.svg` - Primary 1:1 app icon mark (`#0A0A0A` badge, `#FAFAFA` waveform-P glyph).
- `prodio-mark-dark.svg` - Inverted 1:1 mark for dark surfaces (`#FAFAFA` badge, `#0A0A0A` glyph).
- `prodio-glyph.svg` - Transparent `currentColor` glyph for macOS tray icons, UI headers, and watermarks.
- `prodio-wordmark.svg` - Horizontal lockup for light surfaces.
- `prodio-wordmark-dark.svg` - Horizontal lockup for dark surfaces.

## Design Rules
- Strict monochrome palette: `#0A0A0A` (ink), `#FAFAFA` (paper), neutral grays for UI chrome. No gradients, drop shadows, or chromatic fills in the logo.
- Minimum clear space around the mark: 20% of badge width.
- Concept: four vertical pill bars on a 28px grid forming a geometric **P** (book spine + audio waveform radiating symmetrically around `y = 50`).

## Check
Open each SVG in a browser or Tauri icon generator (`tauri icon brand/prodio-mark.svg`) and confirm crisp legibility at 16px, 32px, and 512px.
