"""Cuts the font down to the characters the game shows, which makes it 100 times smaller.
Run it after adding new text to the game, or the new characters will be missing.

Usage: python3 tools/make_font.py ZCOOLKuaiLe-Regular.ttf (needs fonttools). Writes assets/font.ttf.
The full font: https://github.com/google/fonts/tree/main/ofl/zcoolkuaile
"""
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

source = "".join(p.read_text(encoding="utf-8") for p in (ROOT / "src").rglob("*.rs"))
text = "".join(sorted({c for c in source if c.isprintable()} | set("0123456789")))
subprocess.run(
    [sys.executable, "-m", "fontTools.subset", sys.argv[1], f"--text={text}", f"--output-file={ROOT / 'assets/font.ttf'}"],
    check=True,
)
print(f"{len(text)} characters")
