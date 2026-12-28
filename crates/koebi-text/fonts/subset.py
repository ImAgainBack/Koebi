"""Makes the embedded Noto Sans JP fonts from the full ones: see README.md.

    pip install fonttools
    python subset.py <folder of the full fonts>

Keeps the kana, the 2 965 common kanji and the symbols of JIS X 0208 level 1, and every
character the sources and the translations hold.
"""

import sys
from pathlib import Path

from fontTools import subset

fonts = Path(__file__).resolve().parent
root = fonts.parents[2]

# Kana and CJK punctuation, circled numbers, full-width and half-width forms.
kept = {*range(0x3000, 0x3100), *range(0x2460, 0x2474), *range(0xFF00, 0xFFF0)}
# JIS X 0208: symbols and letters in rows 1 to 8, level 1 kanji in rows 16 to 47.
for row in (*range(1, 9), *range(16, 48)):
    for cell in range(1, 95):
        kept.update(map(ord, bytes([0xA0 + row, 0xA0 + cell]).decode("euc_jp", "ignore")))
for folder, pattern in (("apps", "*.rs"), ("crates", "*.rs"), ("crates", "*.po")):
    for file in (root / folder).rglob(pattern):
        kept.update(map(ord, file.read_text(encoding="utf-8")))

for name in ("NotoSansJP-Regular.ttf", "NotoSansJP-Medium.ttf"):
    options = subset.Options(
        layout_features=["*"], name_IDs=["*"], notdef_outline=True, recalc_timestamp=False
    )
    font = subset.load_font(Path(sys.argv[1]) / name, options)
    subsetter = subset.Subsetter(options)
    subsetter.populate(unicodes=kept)
    subsetter.subset(font)
    subset.save_font(font, fonts / name, options)
