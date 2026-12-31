"""Makes the background music: a music box melody over soft chords. Everything is calculated.
The end fits the beginning, so it can loop forever.

Usage: python3 tools/make_music.py (needs numpy and ffmpeg). Writes android/res/raw/music.ogg.
"""
import subprocess
from pathlib import Path

import numpy as np

RATE = 32000
BEAT = 60 / 76  # 76 beats per minute, calm
BARS = 16
OUT = Path(__file__).resolve().parent.parent / "android/res/raw/music.ogg"

total = int(BARS * 4 * BEAT * RATE)
mix = np.zeros(total)


def hz(note):
    """Frequency of a MIDI note; 60 is middle C."""
    return 440 * 2 ** ((note - 69) / 12)


def add(beat, wave):
    """Adds a note. What sounds beyond the end goes to the beginning, so the loop has no gap."""
    at = (int(beat * BEAT * RATE) + np.arange(len(wave))) % total
    np.add.at(mix, at, wave)


def bell(note, volume):
    """Music box: starts at once and fades slowly."""
    t = np.arange(int(2.2 * RATE)) / RATE
    f = 2 * np.pi * hz(note) * t
    wave = np.sin(f) * np.exp(-t * 2.6) + 0.28 * np.sin(3.0 * f) * np.exp(-t * 7)
    return volume * wave * np.minimum(1, t / 0.004) * np.clip((2.2 - t) / 0.2, 0, 1)


def pad(note, beats, volume):
    """Soft long note for the chords. Two slightly different pitches together sound warmer."""
    length = beats * BEAT + 0.8
    t = np.arange(int(length * RATE)) / RATE
    f = 2 * np.pi * hz(note)
    wave = np.sin(f * 1.002 * t) + np.sin(f * 0.998 * t) + 0.25 * np.sin(2 * f * t)
    return volume * wave * np.minimum(1, t / 0.7) * np.clip((length - t) / 0.8, 0, 1)


# One chord per bar: (bass, notes). Cmaj7, Am7, Fmaj7 and G6; later also Em7 and Dm7.
C, A = (48, [60, 64, 67, 71]), (45, [60, 64, 67, 69])
F, G = (53, [60, 65, 69, 72]), (43, [59, 62, 67, 69])
E, D = (52, [59, 64, 67, 71]), (50, [60, 62, 65, 69])
chords = [C, A, F, G, C, A, D, G, F, G, E, A, D, G, C, G]

# Melody: (beat, note), in phrases of 4 bars. Long notes belong to the chord of their bar.
phrases = [
    [(0, 76), (1, 79), (2, 84), (3.5, 81), (4, 79), (6, 76), (8, 81), (9, 79), (10, 76), (12, 74), (14, 79)],
    [(0, 84), (1.5, 81), (2, 79), (4, 76), (5, 79), (6, 81), (8, 77), (9, 76), (10, 74), (12, 79), (13, 76), (14, 74)],
    [(0, 81), (1, 84), (2, 86), (4, 83), (5, 79), (6, 86), (8, 88), (9.5, 86), (10, 83), (12, 84), (14, 81)],
    [(0, 77), (1, 81), (2, 84), (4, 83), (5, 79), (6, 74), (8, 76), (9, 79), (10, 84), (14, 79)],
]

for bar, (bass, notes) in enumerate(chords):
    start = bar * 4
    add(start, pad(bass, 4, 0.10))
    for note in notes:
        add(start, pad(note, 4, 0.035))
    # The notes of the chord, softly one after another.
    for i, step in enumerate([0, 2, 1, 3, 2, 1, 3, 2]):
        add(start + i * 0.5, bell(notes[step] + 12, 0.045))
for i, phrase in enumerate(phrases):
    for beat, note in phrase:
        add(i * 16 + beat, bell(note, 0.20))

# A little echo, which also continues at the beginning.
for delay, volume in [(0.31, 0.22), (0.62, 0.10)]:
    mix = mix + volume * np.roll(mix, int(delay * RATE))

mix *= 0.8 / np.abs(mix).max()
raw = (mix * 32767).astype("<i2").tobytes()
subprocess.run(
    ["ffmpeg", "-y", "-loglevel", "error", "-f", "s16le", "-ar", str(RATE), "-ac", "1", "-i", "-"]
    + ["-c:a", "libvorbis", "-q:a", "3", "-map_metadata", "-1", str(OUT)],
    input=raw,
    check=True,
)
print(f"{total / RATE:.1f} seconds, {OUT.stat().st_size // 1024} KB")
