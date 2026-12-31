"""Makes the soft sounds of hits: ball against ball, and ball against wall. Everything is calculated.

Usage: python3 tools/make_bump_sounds.py (needs numpy). Writes ball_*.wav and wall_*.wav to
android/res/raw/, each in a light and a heavy version.
"""
import wave
from pathlib import Path

import numpy as np

RATE = 32000
OUT = Path(__file__).resolve().parent.parent / "android/res/raw"


def random_from(position):
    """Random numbers, starting at a fixed position. Another position gives slightly different
    sounds; these positions give exactly the ones chosen for the game."""
    return np.random.Generator(np.random.PCG64(9).advance(position))


def keep_band(x, low, high):
    """Weakens everything below `low` and above `high` hertz."""
    f = np.fft.rfftfreq(len(x), 1 / RATE)
    return np.fft.irfft(np.fft.rfft(x) / (1 + (f / high) ** 4) * (1 - 1 / (1 + (f / low) ** 4)), len(x))


def thud(rng, seconds, low, high, rise, fall):
    """A short dull noise. `rise` is the time until it is loudest, a bigger `fall` makes it end sooner."""
    t = np.arange(int(seconds * RATE)) / RATE
    x = keep_band(rng.normal(size=len(t)), low, high) * np.minimum(1, t / rise) * np.exp(-t * fall)
    return x / np.abs(x).max()


def ball(rng, heavy):
    """Like two balls of cotton. `heavy` is 0 or 1."""
    return thud(rng, 0.07 + 0.03 * heavy, 250, 750, 0.007, 60 - 15 * heavy)


def wall(rng, heavy):
    """Like a soft rubber mat: a small slap and a dull thud."""
    seconds = 0.08 + 0.02 * heavy
    slap = thud(rng, seconds, 700, 2600 - 400 * heavy, 0.001, 105 - 20 * heavy)
    return slap + 0.7 * thud(rng, seconds, 200, 500, 0.003, 50)


def write(name, x):
    x = x / np.abs(x).max() * 0.9
    fade = int(0.006 * RATE)  # end softly, without a click
    x[-fade:] *= np.linspace(1, 0, fade)
    with wave.open(str(OUT / f"{name}.wav"), "wb") as f:
        f.setparams((1, 2, RATE, 0, "NONE", ""))
        f.writeframes((x * 32767).astype("<i2").tobytes())


for name, make, position in [("ball", ball, 58583), ("wall", wall, 126023)]:
    rng = random_from(position)
    for heavy, kind in enumerate(["light", "heavy"]):
        write(f"{name}_{kind}", make(rng, heavy))
