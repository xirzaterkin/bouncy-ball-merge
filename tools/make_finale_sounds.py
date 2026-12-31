"""Makes the two sounds of the big blast: charging up and blowing up. Everything is calculated.

Usage: python3 tools/make_finale_sounds.py. Writes charge.wav and blast.wav to android/res/raw/.
"""
import math
import random
import struct
import wave
from pathlib import Path

RATE = 22050
OUT = Path(__file__).resolve().parent.parent / "android/res/raw"


def noise(cut, seed):
    """Noise. A smaller `cut` sounds duller."""
    rng, value = random.Random(seed), 0.0
    while True:
        value += (rng.uniform(-1, 1) - value) * cut
        yield value


def sweep(start, end, fall):
    """A tone that quickly slides from `start` to `end` hertz."""
    phase, t = 0.0, 0.0
    while True:
        phase += 2 * math.pi * (end + (start - end) * math.exp(-t / fall)) / RATE
        t += 1 / RATE
        yield math.sin(phase)


def save(name, seconds, sample):
    data = [sample(i / RATE) for i in range(int(seconds * RATE))]
    peak = max(map(abs, data))
    fade = int(0.01 * RATE)  # end softly, without a click
    for i in range(fade):
        data[-1 - i] *= i / fade
    with wave.open(str(OUT / f"{name}.wav"), "wb") as f:
        f.setparams((1, 2, RATE, 0, "NONE", ""))
        f.writeframes(b"".join(struct.pack("<h", int(v / peak * 29000)) for v in data))


# Charging up: the tone rises and trembles faster and faster. It must be as long as the
# longest FINALE_CHARGE in src/config.rs (2 seconds).
def charge_sound():
    phase, shake = 0.0, 0.0

    def sample(t):
        nonlocal phase, shake
        k = t / 2.0
        phase += 2 * math.pi * 140 * 2 ** (2.6 * k * k) / RATE
        shake += 2 * math.pi * (5 + 17 * k) / RATE
        body = math.sin(phase) + 0.4 * math.sin(2 * phase) + 0.2 * math.sin(3 * phase)
        return body * (0.6 + 0.4 * math.sin(shake)) * (0.15 + 0.85 * k * k)

    return sample


save("charge", 2.0, charge_sound())

# Blowing up: a big boom, then popping jelly drops and a row of rising bells.
tone, puff, rumble = sweep(420, 60, 0.09), noise(0.4, 5), noise(0.06, 6)
rng = random.Random(7)
drops = [(0.15 + 2.0 * rng.random() ** 1.4, rng.uniform(350, 1100)) for _ in range(45)]
bells = [(0.12 + i * 0.09, 523.25 * 2 ** (n / 12)) for i, n in enumerate([0, 4, 7, 12, 16, 19, 24, 28])]


def blast_sound(t):
    v = 1.4 * math.tanh(
        1.6 * next(tone) * math.exp(-t * 4)
        + 2.4 * next(puff) * math.exp(-t * 8)
        + 7.0 * next(rumble) * math.exp(-t * 3)
    )
    for start, f in drops:
        s = t - start
        if 0 < s < 0.12:  # the tone slides up quickly, like a bubble
            v += 0.3 * math.sin(2 * math.pi * f * (s + 4 * s * s)) * math.exp(-s * 38)
    for start, f in bells:
        s = t - start
        if s > 0:
            v += 0.32 * math.sin(2 * math.pi * f * s) * math.exp(-s * 4.5) * min(1, s / 0.003)
    return v


save("blast", 2.8, blast_sound)
