"""Makes the sound of a tuk-tuk's engine (data/sounds/README.md).

    python tools/sounds/synth_tuk_tuk.py crates/timefly/assets/sounds/vehicles

One small cylinder without much of a silencer: each stroke that fires is a knock of its own down a
short exhaust pipe, no two quite alike, with now and then a weak one. Over that go the cooling
fan's whirr, the chain and the rattle of thin steel. Every part is laid round a circle, so the
file goes round without a seam. Takes numpy and ffmpeg.
"""
import subprocess
import sys
from pathlib import Path

import numpy as np

RATE = 44_100
SECONDS = 6.0
SAMPLES = round(SECONDS * RATE)
# Strokes that fire in the file: some 23 a second, as it putters along.
STROKES = 138
# The exhaust pipe's own tones (Hz), how loud each is and how fast (s) it dies away.
PIPE = ((92, 1.0, 0.022), (187, 0.8, 0.016), (318, 0.5, 0.011), (655, 0.3, 0.006), (1_240, 0.16, 0.004))


def band(sound, low, high):
    """What of `sound` lies between two pitches (Hz), with soft edges."""
    tones = np.fft.rfft(sound)
    pitch = np.maximum(np.fft.rfftfreq(len(sound), 1 / RATE), 1e-3)
    gain = 1 / np.sqrt((1 + (low / pitch) ** 6) * (1 + (pitch / high) ** 6))
    return np.fft.irfft(tones * gain, len(sound))


def lay(track, at, sound, gain):
    """Adds `sound` from `at` seconds on, round the seam."""
    where = (round(at * RATE) + np.arange(len(sound))) % SAMPLES
    track[where] += gain * sound


def stroke(dice):
    """One firing: a knock, and what the pipe makes of it."""
    t = np.arange(round(0.09 * RATE)) / RATE
    tones = sum(
        loud * np.sin(2 * np.pi * pitch * dice.uniform(0.985, 1.015) * t) * np.exp(-t / dies)
        for pitch, loud, dies in PIPE
    )
    puff = band(dice.standard_normal(len(t)), 250, 3_200) * np.exp(-t / 0.007)
    return tones + 0.7 * puff


def main(folder):
    dice = np.random.default_rng(1959)
    level = lambda x: x / np.sqrt(np.mean(x ** 2))
    sound = np.zeros(SAMPLES)
    beat = SECONDS / STROKES
    for k in range(STROKES):
        weak = 0.45 if dice.random() < 0.06 else 1.0
        at = (k + dice.uniform(-0.05, 0.05)) * beat
        lay(sound, at % SECONDS, stroke(dice), weak * dice.uniform(0.85, 1.1))
    sound = level(sound)
    t = np.arange(SAMPLES) / RATE
    # Thin steel that shakes with each stroke, the fan, and the chain.
    shaken = 0.35 + 0.65 * np.cos(np.pi * STROKES / SECONDS * t) ** 8
    sound += 0.12 * level(band(dice.standard_normal(SAMPLES), 1_800, 5_200)) * shaken
    sound += 0.1 * level(band(dice.standard_normal(SAMPLES), 380, 900))
    whirr = sum(np.sin(2 * np.pi * round(p * SECONDS) / SECONDS * t) / n for n, p in ((1, 552), (2, 1_104), (4, 1_656)))
    sound += 0.05 * level(whirr)
    sound = np.tanh(0.55 * sound)
    sound *= 10 ** (-24 / 20) / np.sqrt(np.mean(sound ** 2))
    assert np.abs(sound).max() < 1
    subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ar", str(RATE), "-ac", "1", "-i", "-",
                    "-c:a", "libvorbis", "-q:a", "3", "-map_metadata", "-1", "-fflags", "+bitexact",
                    str(Path(folder, "tuk_tuk.ogg"))],
                   input=sound.astype("<f4").tobytes(), check=True)


if __name__ == "__main__":
    main(sys.argv[1])
