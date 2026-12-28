# 0040. The embedded Japanese fonts leave rare kanji out

- Status: Proposed
- Date: 2026-12-28
- Deciders: @Kolosta
- Changes the size of the fonts embedded by [0022](0022-text-on-the-gpu.md)

## Context

ADR 0022 embeds Noto Sans JP Regular and Medium whole: 11.5 MB, about half of the stripped
application on every platform. Each font holds 16 732 characters. The Japanese translation uses
about 590 Japanese ones.

## Decision

The embedded fonts keep 3 826 characters: kana, symbols, the 2 965 common kanji of JIS X 0208
level 1, and every character the sources and translations hold.
`crates/koebi-text/fonts/subset.py` makes them from the full fonts, and a test checks that they
draw every translation.

## Consequences

- The two fonts take 2.8 MB instead of 11.5 MB. The characters kept have the same outlines and
  widths.
- A rare kanji a person types, or one in a file name, comes from the system's Chinese fonts on a
  desktop that has them, in their Chinese form. Without one, and on Android and iOS, it shows
  the missing-glyph box.
- A translation that needs another kanji fails the test until the fonts are made again.

## Alternatives considered

- **The translation's characters alone**: 1.9 MB less, but common words people type would show
  boxes on phones.
- **The full fonts, compressed in the binary**: no character lost, but 6.6 MB, and unpacking at
  start-up.
