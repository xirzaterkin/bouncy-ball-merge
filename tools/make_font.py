"""Cuts the fonts down to the characters the game shows, which makes them 100 times smaller.
Run it after adding new text to the game, or the new characters will be missing.

Usage: python3 tools/make_font.py FOLDER (needs fonttools). Writes assets/font-*.ttf.
FOLDER must hold the three full fonts listed below. Download them from
https://github.com/google/fonts/tree/main/ofl (folders zcoolkuaile, mplusrounded1c and jua).
"""
import re
import subprocess
import sys
from pathlib import Path

from fontTools.ttLib import TTFont

ROOT = Path(__file__).resolve().parent.parent
# Typeface in src/text/mod.rs, and the full font
FONTS = {
    "Chinese": "ZCOOLKuaiLe-Regular.ttf",
    "Rounded": "MPLUSRounded1c-Bold.ttf",
    "Korean": "Jua-Regular.ttf",
}

# Numbers are put together while the game runs, and "H" is used to center text.
characters = {typeface: set("0123456789 x+Hv.") for typeface in FONTS}
for path in (ROOT / "src/text").glob("*.rs"):
    source = path.read_text(encoding="utf-8")
    if typeface := re.search(r"typeface: Typeface::(\w+)", source):
        characters[typeface[1]] |= {c for c in source if c.isprintable()}

for typeface, file in FONTS.items():
    full = Path(sys.argv[1]) / file
    text = "".join(sorted(characters[typeface]))
    if missing := set(text) - {chr(c) for c in TTFont(full).getBestCmap()}:
        sys.exit(f"{file} does not have: {' '.join(sorted(missing))}")
    output = ROOT / f"assets/font-{typeface.lower()}.ttf"
    subprocess.run(
        [sys.executable, "-m", "fontTools.subset", str(full), f"--text={text}", f"--output-file={output}"],
        check=True,
    )
    print(f"{output.name}: {len(text)} characters, {output.stat().st_size} bytes")
