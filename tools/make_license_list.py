"""Collects the licenses of all libraries that end up in the game.

Usage: python3 tools/make_license_list.py. Writes THIRD_PARTY_LICENSES.txt.
Run it again after changing the dependencies in Cargo.toml.
"""
import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TARGETS = ["aarch64-linux-android", "armv7-linux-androideabi", "x86_64-pc-windows-msvc"]


def cargo(*args):
    return subprocess.run(["cargo", *args], cwd=ROOT, check=True, capture_output=True, text=True).stdout


used = set()
for target in TARGETS:
    tree = cargo("tree", "--locked", "--target", target, "-e", "normal", "--prefix", "none", "--format", "{p}")
    used |= {tuple(line.split()[:2]) for line in tree.splitlines()}

parts = ["The game contains the libraries below. The fonts have their own license in assets/font-OFL.txt.\n"]
for package in sorted(json.loads(cargo("metadata", "--locked", "--format-version", "1"))["packages"], key=lambda p: p["name"]):
    if package["source"] is None or (package["name"], "v" + package["version"]) not in used:
        continue
    folder = Path(package["manifest_path"]).parent
    texts = [f for f in sorted(folder.iterdir()) if f.is_file() and f.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "NOTICE"))]
    print(package["name"], package["version"], package["license"], [f.name for f in texts])
    parts.append(f"{'=' * 80}\n{package['name']} {package['version']}\nLicense: {package['license']}\n{package['repository']}\n")
    parts += [f"---- {f.name} ----\n\n{f.read_text(encoding='utf-8').strip()}\n" for f in texts]
(ROOT / "THIRD_PARTY_LICENSES.txt").write_text("\n".join(parts), encoding="utf-8")
