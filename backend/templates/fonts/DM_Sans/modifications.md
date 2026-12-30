The DM Sans fonts in this directory and in `frontend/src/assets/font/DM_Sans` were modified to include all glyphs of the
Teletex set.

Source: DM Sans 4.004 from https://github.com/googlefonts/dm-fonts, commit `4412393b7d2de9fe7a92064c2dce9b5af5d7fd26` (3
July 2024). The repository was archived on 19 April 2026, so there are no newer versions.

`add_teletex_glyphs.py` adds these characters to every file:

- the 14 missing Teletex characters: Ĉ ĉ Ĝ ĝ Ĥ ĥ Ĵ ĵ Ŝ ŝ ĸ ŉ Ŧ ŧ
- the replacement character (U+FFFD), which `filter_input.rs` substitutes for unsupported characters
- the soft hyphen (U+00AD), as an empty glyph

Letters with a circumflex are kerned like a similar existing letter, for example ĉ like č.

To regenerate the fonts, install [uv](https://docs.astral.sh/uv/) and run this from the root of the Abacus repository:

```bash
git clone https://github.com/googlefonts/dm-fonts /tmp/dm-fonts
git -C /tmp/dm-fonts checkout 4412393b7d2de9fe7a92064c2dce9b5af5d7fd26

fonts=backend/templates/fonts/DM_Sans
for style in Regular Italic Bold BoldItalic ExtraBold ExtraBoldItalic; do
  uv run $fonts/add_teletex_glyphs.py "/tmp/dm-fonts/Sans/fonts/ttf/DMSans-$style.ttf" "$fonts/DMSans-$style.ttf"
done

webfont="DMSans[opsz,wght].woff2"
uv run $fonts/add_teletex_glyphs.py "/tmp/dm-fonts/Sans/fonts/webfonts/$webfont" "frontend/src/assets/font/DM_Sans/$webfont"
```
