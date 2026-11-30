# Muninn brand

The Muninn mark is the raven of memory perched on a rune stick, drawn only in straight cuts. The notches in the stick are the decisions it keeps. `brand-book.html` shows all of it; this file says which file to use where.

## Files

- `logo/muninn-symbol.svg`: the master, one ink (`currentColor`). Use it from 32 px up.
- `logo/muninn-symbol-small.svg`: the cut for 16 to 31 px. It drops the wing slit, the throat notches, one leg and the stick's notches.
- `logo/muninn-symbol-color.svg` for light grounds, `-on-dark.svg` for dark grounds, `-black.svg` and `-white.svg` for one-ink printing.
- `logo/muninn-horizontal*.svg` and `logo/muninn-stacked*.svg`: the lockups, with the name already converted to outlines. Same four variants.
- `logo/muninn-wordmark.svg`: the name alone, in outlines.
- `logo/png/`: the symbol at 64, 128, 256, 512 and 1024 px and the horizontal lockup at 800 and 1600 px wide, on transparent backgrounds.
- `web/`: `favicon.svg`, `favicon.ico` (16, 32, 48), app icons, `maskable-512.png`, `og-image.png` (1200×630), `site.webmanifest`, and `head-snippet.html` with the tags to paste into a page.
- `social/github-social-preview.png` (1280×640, Settings → Social preview) and `social/github-avatar.png` (500×500).
- `tokens.json`: colours, fonts and the unit, for code.

## Colours

| Name | HEX | Use |
|---|---|---|
| Red ochre | `#A63A24` | the mark on light grounds, tiles |
| Light ochre | `#D2654C` | the mark on dark grounds |
| Raven ink | `#16171A` | the name, text, dark grounds |
| Bone | `#EEEAE1` | light grounds, the mark on an ochre tile |

Contrast: ochre on bone 5.4:1, ochre on white 6.5:1, bone on ochre 5.4:1, light ochre on ink 4.9:1, ink on bone 14.9:1. Ochre on ink is 2.8:1, so on dark grounds use light ochre or bone.

## Type

Chakra Petch 700 for the name and headings, Inter for text, JetBrains Mono for code. All three are free on Google Fonts.

## Rules

- Clear space is 3u on every side, where u is the thickness of the perch (12 on the 256 grid).
- Below 32 px, use the small cut.
- Don't stretch, rotate or recolour the mark, don't set the name in another font, and don't put red ochre on raven ink.

Identity made with [kothar](https://github.com/illien-dev/kothar).
