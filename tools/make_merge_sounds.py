"""Makes the merge sounds: another instrument for each number, richer for bigger ones.
Everything is calculated.

Usage: python3 tools/make_merge_sounds.py [all.wav] (needs numpy)
Writes merge1.wav (making a 2) to merge11.wav (making a 2048) to android/res/raw/.
With a file name, it also writes all of them in a row to that file, to compare them.
"""
import sys
import wave
from pathlib import Path

import numpy as np

RATE = 32000
OUT = Path(__file__).resolve().parent.parent / "android/res/raw"
rng = np.random.default_rng(2048)


def times(seconds):
    return np.arange(int(seconds * RATE)) / RATE


def hz(note):
    """Frequency of a MIDI note; 60 is middle C."""
    return 440 * 2 ** ((note - 69) / 12)


def lowpass(x, cut):
    """Weakens everything above `cut` hertz."""
    f = np.fft.rfftfreq(len(x), 1 / RATE)
    return np.fft.irfft(np.fft.rfft(x) / (1 + (f / cut) ** 4), len(x))


def highpass(x, cut):
    return x - lowpass(x, cut)


def glide(f):
    """A tone whose frequency follows the array f."""
    return np.sin(2 * np.pi * np.cumsum(f) / RATE)


def mix(seconds, *layers):
    """Puts layers of (start in seconds, volume, sound) on top of each other."""
    out = np.zeros(int(seconds * RATE))
    for start, volume, x in layers:
        at = int(start * RATE)
        x = x[: len(out) - at]
        out[at : at + len(x)] += volume * x
    return out


def echo(x, delay, amount, times_=3):
    out = x.copy()
    for i in range(1, times_ + 1):
        n = int(delay * i * RATE)
        out[n:] += amount**i * x[: len(x) - n]
    return out


# ---- Instruments ----


def drop(f, seconds=0.2):
    """Water drop: the tone slides up quickly."""
    t = times(seconds)
    return glide(f * (1 + 1.6 * np.minimum(1, t / 0.07))) * np.minimum(1, t / 0.003) * np.exp(-t * 22)


def wood(f):
    """Wood block: very short and dry."""
    t = times(0.2)
    body = np.sin(2 * np.pi * f * t) + 0.6 * np.sin(2 * np.pi * f * 2.57 * t)
    return body * np.exp(-t * 45) + 0.5 * rng.normal(size=len(t)) * np.exp(-t * 400)


def pluck(f, seconds=0.9, bright=0.5):
    """Plucked string (guitar, harp): a bit of noise runs back and forth on a string and gets softer."""
    n = int(RATE / f)
    line = rng.uniform(-1, 1, n)
    out = np.empty(int(seconds * RATE))
    for i in range(0, len(out), n):
        part = out[i : i + n]
        part[:] = line[: len(part)]
        line = 0.996 * (bright * line + (1 - bright) * np.roll(line, 1))
    return out


def glass(f, seconds=1.0):
    """Glass or a bell: overtones that do not fit together, which sounds clear and bright."""
    t = times(seconds)
    parts = [(1, 1, 5), (2.76, 0.6, 8), (5.4, 0.4, 12), (8.93, 0.25, 18)]
    return sum(a * np.sin(2 * np.pi * f * r * t) * np.exp(-t * d) for r, a, d in parts)


def chip(f, seconds):
    """The square wave of old game consoles."""
    t = times(seconds)
    return np.where((f * t) % 1 < 0.25, 1.0, -1.0) * 0.5 * np.clip((seconds - t) / 0.03, 0, 1)


def saw(f, seconds, voices=1, spread=0.0):
    t = times(seconds)
    tune = np.linspace(-spread, spread, voices) if voices > 1 else [0.0]
    return sum(2 * ((f * (1 + d) * t + 0.37 * i) % 1) - 1 for i, d in enumerate(tune)) / len(tune)


def brass(f, seconds):
    """Brass: starts dark and quickly gets bright."""
    t = times(seconds)
    x = saw(f, seconds, 3, 0.003)
    open_ = np.minimum(1, t / 0.06)
    tone = lowpass(x, 700) * (1 - open_) + lowpass(x, 2600) * open_
    return tone * np.minimum(1, t / 0.02) * np.clip((seconds - t) / 0.12, 0, 1) * np.exp(-t * 1.2)


def synth(notes, seconds):
    """Synthesizer: many saw waves slightly out of tune sound wide; a filter opens up."""
    t = times(seconds)
    x = sum(saw(hz(n), seconds, 7, 0.009) for n in notes) / len(notes)
    k = np.minimum(1, t / 0.35)
    pump = 0.55 + 0.45 * np.abs(np.sin(np.pi * t / 0.125))  # the rhythm
    return (lowpass(x, 500) * (1 - k) + lowpass(x, 9000) * k) * pump * np.exp(-t * 2.2) * np.minimum(1, t / 0.01)


def choir(notes, seconds):
    """Choir singing "ah": trembling voices, of which only the frequencies of an "ah" are kept."""
    t = times(seconds)
    x = np.zeros(len(t))
    for i, n in enumerate(notes):
        for d in (0.994, 1.0, 1.006):
            sway = 1 + 0.006 * np.sin(2 * np.pi * (5.2 + 0.3 * i) * t + i + 40 * d)
            phase = np.cumsum(hz(n) * d * sway) / RATE
            x += 2 * (phase % 1) - 1
    f = np.fft.rfftfreq(len(x), 1 / RATE)
    formants = [(800, 90, 1.0), (1180, 110, 0.65), (2900, 170, 0.25), (3900, 220, 0.12)]
    shape = sum(a * np.exp(-(((f - c) / (2 * w)) ** 2)) for c, w, a in formants) + 0.03
    x = np.fft.irfft(np.fft.rfft(x) * shape, len(x))
    return x / np.abs(x).max() * np.minimum(1, t / 0.09) * np.clip((seconds - t) / 0.5, 0, 1)


def drum(f, seconds=0.6):
    """Drum: the tone falls quickly. Some middle frequencies keep it audible on phone speakers."""
    t = times(seconds)
    return glide(f * (1 + 2.5 * np.exp(-t / 0.03))) * np.exp(-t * 7) + 0.4 * lowpass(
        rng.normal(size=len(t)), 1500
    ) * np.exp(-t * 35)


def cymbal(seconds):
    """Cymbal: high noise that fades slowly."""
    t = times(seconds)
    return highpass(rng.normal(size=len(t)), 4500) * np.exp(-t * 3.2) * np.minimum(1, t / 0.003) * 0.5


def sparkle(count, start, end, seconds):
    """A handful of random little bells."""
    notes = [84, 86, 88, 91, 93, 96, 98, 100]
    return mix(seconds, *((rng.uniform(start, end), rng.uniform(0.4, 1), glass(hz(rng.choice(notes)), 0.5)) for _ in range(count)))


# ---- The 11 numbers ----

sounds = [
    # 2: water drop
    mix(0.3, (0, 1, drop(420)), (0.09, 0.6, drop(640, 0.16))),
    # 4: wood block, two knocks
    mix(0.3, (0, 1, wood(620)), (0.09, 0.9, wood(930))),
    # 8: guitar
    mix(0.7, (0, 1, pluck(hz(60), 0.7)), (0.07, 0.9, pluck(hz(67), 0.6))),
    # 16: glass bells
    mix(0.8, (0, 1, glass(hz(88), 0.8)), (0.1, 0.8, glass(hz(95), 0.7))),
    # 32: game console, two quick notes
    mix(0.55, (0, 1, chip(hz(83), 0.09)), (0.09, 1, chip(hz(88), 0.42) * np.exp(-times(0.42) * 6))),
    # 64: trumpet, three notes
    mix(0.95, (0, 0.8, brass(hz(67), 0.13)), (0.12, 0.8, brass(hz(72), 0.13)), (0.24, 1, brass(hz(76), 0.68)),
        (0.24, 0.6, brass(hz(72), 0.68)), (0.24, 0.5, drum(90))),
    # 128: harp, from low to high
    echo(mix(1.4,
             *((0.045 * i, 0.75, pluck(hz(n), 1.0, 0.7)) for i, n in enumerate([48, 52, 55, 60, 64, 67, 72, 76, 79, 84, 88]))),
         0.16, 0.3),
    # 256: synthesizer, a pulsing chord that rises
    mix(1.4, (0, 0.35, drum(70)), (0, 4, highpass(synth([60, 67, 72, 76, 84], 1.4), 350)), (0.25, 0.25, drum(70)), (0.5, 0.25, drum(70)),
        (0.02, 0.25, glide(np.linspace(300, 2400, int(0.35 * RATE))) * np.linspace(0, 1, int(0.35 * RATE)))),
    # 512: choir with bells
    echo(mix(1.8, (0.02, 1.0, choir([60, 64, 67, 72, 76], 1.6)), (0.15, 0.12, sparkle(12, 0, 0.9, 1.6))),
         0.21, 0.3),
    # 1024: full orchestra with drums, cymbal, brass and strings
    echo(mix(1.9, (0, 0.25, brass(hz(55), 0.12)), (0.11, 0.25, brass(hz(55), 0.12)), (0, 0.6, drum(75)), (0.11, 0.6, drum(75)),
             (0.23, 1.2, drum(55, 1.2)), (0.23, 0.9, cymbal(1.6)),
             *((0.23, 0.42, brass(hz(n), 1.4)) for n in [43, 55, 60, 64, 67, 72, 79]),
             (0.23, 0.4, lowpass(sum(saw(hz(n), 1.5, 5, 0.006) for n in [67, 72, 76, 84]), 3500) / 2 * np.exp(-times(1.5) * 1.5))),
         0.18, 0.25),
    # 2048: everything together: trumpets, choir, harp and a sky full of bells
    echo(mix(2.6, (0, 1, drum(60)), *((0.12 * i, 0.55, brass(hz(n), 0.16)) for i, n in enumerate([60, 64, 67, 72])),
             *((0.12 * i, 0.5, drum(80)) for i in range(4)),
             (0.48, 1.3, drum(50, 1.4)), (0.48, 0.9, cymbal(2.0)),
             *((0.48, 0.4, brass(hz(n), 1.7)) for n in [48, 60, 67, 72, 76, 79]),
             (0.48, 0.9, choir([60, 67, 72, 76, 84], 1.9)),
             *((0.5 + 0.04 * i, 0.5, pluck(hz(n), 1.0, 0.7)) for i, n in enumerate([60, 64, 67, 72, 76, 79, 84, 88, 91, 96])),
             (0.6, 0.3, sparkle(26, 0, 1.4, 2.0))),
         0.2, 0.3),
]


def write(path, data):
    with wave.open(str(path), "wb") as f:
        f.setparams((1, 2, RATE, 0, "NONE", ""))
        f.writeframes((data * 32767).astype("<i2").tobytes())


finished = []
for i, x in enumerate(sounds):
    # Press the peaks down for a fuller sound.
    x = np.tanh(1.6 * x / np.abs(x).max())
    # Make all sounds about equally loud, bigger numbers a little louder.
    # Short sounds are limited by their peak.
    loud = np.sqrt(np.mean(np.sort(x**2)[-int(0.25 * RATE):]))
    x = x * min(0.9 / np.abs(x).max(), (0.24 + 0.012 * i) / loud)
    fade = int(0.03 * RATE)
    x[-fade:] *= np.linspace(1, 0, fade)
    write(OUT / f"merge{i + 1}.wav", x)
    finished.append(x)
if len(sys.argv) > 1:
    gap = np.zeros(int(0.5 * RATE))
    write(sys.argv[1], np.concatenate([part for x in finished for part in (x, gap)]))
