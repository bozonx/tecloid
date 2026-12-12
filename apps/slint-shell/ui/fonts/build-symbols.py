#!/usr/bin/env python3
"""Build Tecloid Symbols. Requires FontTools and the original Noto fonts."""

import argparse
import json
from pathlib import Path
import re

from fontTools.fontBuilder import FontBuilder
from fontTools.pens.cu2quPen import Cu2QuPen
from fontTools.pens.recordingPen import DecomposingRecordingPen
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib import TTFont


FONT_DIR = Path(__file__).resolve().parent
SHELL_DIR = FONT_DIR.parent.parent


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("noto", type=Path, help="directory with the Noto Sans TTFs")
    parser.add_argument("cjk", type=Path, help="path to NotoSansCJK-Regular.ttc")
    args = parser.parse_args()

    catalog = json.loads((SHELL_DIR / "assets/emoji-catalog.json").read_text(encoding="utf-8"))
    symbols = next(category["items"] for category in catalog if category["id"] == "utf")
    menus = (FONT_DIR.parent / "menus.slint").read_text(encoding="utf-8")
    snippets = re.search(r"kaomoji: \[.*?\];", menus, re.DOTALL)[0]
    kaomoji = [json.loads(token) for token in re.findall(r'"(?:[^"\\]|\\.)*"', snippets)]
    characters = set("".join(symbols + kaomoji) + "⍽")

    files = [
        args.noto / f"NotoSans{suffix}-Regular.ttf"
        for suffix in ("", "Symbols", "Symbols2", "Math", "Kannada", "Mono")
    ] + [args.cjk]
    glyphs = {".notdef": TTGlyphPen(None).glyph()}
    metrics = {".notdef": (600, 0)}
    cmap = {}
    notices = set()
    for path in files:
        with TTFont(path, fontNumber=0) as source:
            assert source["head"].unitsPerEm == 1000, path
            source_cmap = source.getBestCmap()
            outlines = source.getGlyphSet()
            for char in sorted(characters):
                if (original := source_cmap.get(ord(char))) is None:
                    continue
                # Flatten composites and convert CFF outlines to quadratic curves for TrueType.
                drawing = DecomposingRecordingPen(outlines)
                outlines[original].draw(drawing)
                pen = TTGlyphPen(None)
                drawing.replay(Cu2QuPen(pen, max_err=1))
                name = f"uni{ord(char):04X}"
                cmap[ord(char)] = name
                glyphs[name] = pen.glyph()
                metrics[name] = source["hmtx"][original]
                characters.remove(char)
                notices.add(source["name"].getDebugName(0))
    if characters:
        raise SystemExit(f"Missing glyphs: {''.join(sorted(characters))}")

    font = FontBuilder(1000, isTTF=True)
    font.setupGlyphOrder(list(glyphs))
    font.setupCharacterMap(cmap)
    font.setupGlyf(glyphs)
    font.setupHorizontalMetrics(metrics)
    font.setupHorizontalHeader(ascent=1050, descent=-300)
    font.setupNameTable({
        "familyName": "Tecloid Symbols",
        "styleName": "Regular",
        "fullName": "Tecloid Symbols",
        "psName": "TecloidSymbols",
        "copyright": "\n".join(sorted(notices)),
        "licenseDescription": (FONT_DIR / "OFL.txt").read_text(encoding="utf-8"),
        "licenseInfoURL": "https://openfontlicense.org/",
    }, mac=False)
    font.setupOS2(sTypoAscender=1050, sTypoDescender=-300, usWinAscent=1050, usWinDescent=300)
    font.setupPost()
    font.font.recalcTimestamp = False
    font.font["head"].created = font.font["head"].modified = 2082844800
    font.save(FONT_DIR / "TecloidSymbols.ttf")


if __name__ == "__main__":
    main()
