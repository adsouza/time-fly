"""Makes the sound of a cart behind oxen (data/sounds/README.md).

    python tools/sounds/synth_ox_cart.py crates/timefly/assets/sounds/vehicles

A wooden axle turns in its wooden bearings with little grease: each wheel cries out at the same
places of every turn. Under that the rims rumble over the road, the bed's joints knock, and hooves
fall slowly. Every part is laid round a circle, so the file goes round without a seam. Takes numpy
and ffmpeg.
"""
import subprocess
import sys
from pathlib import Path

import numpy as np

RATE = 44_100
SECONDS = 9.6
SAMPLES = round(SECONDS * RATE)
# Turns of the left and the right wheel in the file: they drift apart, as no two are of one size.
TURNS = (3, 4)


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


def cry(dice, seconds, pitch, rise):
    """An axle's cry: wood that sticks and slips, whose pitch bends up and falls back."""
    t = np.linspace(0, 1, round(seconds * RATE), endpoint=False)
    bend = pitch * (1 + rise * np.sin(np.pi * t ** 0.8))
    shake = 1 + 0.012 * band(dice.standard_normal(len(t)), 5, 28) * 12
    turns = np.cumsum(bend * shake) / RATE
    wave = sum(np.sin(2 * np.pi * n * turns + n) / n ** 1.1 for n in range(1, 8))
    rough = 0.72 + 0.28 * np.sign(np.sin(2 * np.pi * np.cumsum(bend / 9) / RATE))
    return np.tanh(wave * rough) * np.sin(np.pi * t) ** 0.7


def knock(dice, pitch, seconds):
    """Wood on wood, or a hoof on earth where the pitch is low."""
    t = np.arange(round(seconds * RATE)) / RATE
    ring = np.sin(2 * np.pi * pitch * t) + 0.5 * np.sin(2 * np.pi * pitch * 2.63 * t)
    return (ring + 0.5 * dice.standard_normal(len(t))) * np.exp(-t / seconds * 7)


def main(folder):
    dice = np.random.default_rng(1857)
    noise = lambda: dice.standard_normal(SAMPLES)
    level = lambda x: x / np.sqrt(np.mean(x ** 2))
    # The rims on the road, now louder and now softer.
    uneven = 1 + 0.45 * level(band(noise(), 0.6, 5))
    sound = 0.5 * level(band(noise(), 55, 210)) * uneven
    sound += 0.06 * level(band(noise(), 500, 2_600)) * uneven
    cries = np.zeros(SAMPLES)
    for turns, pitch in zip(TURNS, (468.0, 612.0)):
        turn = SECONDS / turns
        for k in range(turns):
            for part, long, higher, gain in ((0.08, 0.3, 1.0, 1.0), (0.55, 0.2, 1.21, 0.62)):
                own = pitch * higher * dice.uniform(0.98, 1.02)
                lay(cries, (k + part) * turn, cry(dice, long * turn, own, 0.16), gain)
    sound += 0.42 * band(cries, 350, 3_400)
    for k in range(13):
        lay(sound, dice.uniform(0, SECONDS), knock(dice, dice.uniform(240, 420), 0.09), dice.uniform(0.3, 0.8))
    # Two oxen, four slow feet each.
    for k in range(32):
        lay(sound, (k + dice.uniform(-0.12, 0.12)) * SECONDS / 32, knock(dice, 74, 0.16), dice.uniform(0.5, 0.9))
    sound = np.tanh(0.5 * sound)
    sound *= 10 ** (-26 / 20) / np.sqrt(np.mean(sound ** 2))
    assert np.abs(sound).max() < 1
    subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ar", str(RATE), "-ac", "1", "-i", "-",
                    "-c:a", "libvorbis", "-q:a", "3", "-map_metadata", "-1", "-fflags", "+bitexact",
                    str(Path(folder, "ox_cart.ogg"))],
                   input=sound.astype("<f4").tobytes(), check=True)


if __name__ == "__main__":
    main(sys.argv[1])
