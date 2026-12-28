"""Makes the sirens of New York's ambulances (data/sounds/README.md).

    python tools/sounds/synth_siren.py crates/timefly/assets/sounds/vehicles

An electronic siren is a square-ish wave through a horn loud speaker, whose pitch climbs and falls
as a capacitor charges and drains: slowly for the wail, about 13 times a minute, and some 200 times
for the yelp. Both files go round without a seam. Takes numpy and ffmpeg.
"""
import subprocess
import sys
from pathlib import Path

import numpy as np

RATE = 44_100
LOW, HIGH = 620.0, 1_550.0
# Seconds of one climb and fall, and the part of it that climbs.
WAIL, YELP = (4.6, 0.38), (0.3, 0.5)


def sweep(cycle, climbs, times):
    """The pitch (Hz) through `times` cycles: it nears the top, and then the bottom, ever slower."""
    t = np.arange(round(cycle * RATE)) / RATE / cycle
    ease = lambda u, k: (1 - np.exp(-k * u)) / (1 - np.exp(-k))
    level = np.where(t < climbs, ease(t / climbs, 2.2), 1 - ease((t - climbs) / (1 - climbs), 1.6))
    return np.tile(LOW * (HIGH / LOW) ** level, times)


def sing(pitch):
    """A horn's note at `pitch`, that ends on the wave it began with."""
    turns = np.cumsum(pitch) / RATE
    turns *= np.round(turns[-1]) / turns[-1]
    wave = sum(gain * np.sin(2 * np.pi * n * turns + n * 0.4)
               for n, gain in ((1, 1.0), (2, 0.35), (3, 0.42), (4, 0.12), (5, 0.16), (7, 0.07)))
    # A horn hardly speaks below 500 Hz and is loudest about 1,200 Hz.
    return np.tanh(1.3 * wave) * (0.75 + 0.25 * np.exp(-((pitch - 1_200) / 420) ** 2))


def street(dry):
    """The echo of the fronts across the street, that runs over the seam."""
    wet = dry.copy()
    for seconds, gain in ((0.047, 0.22), (0.083, 0.16), (0.131, 0.11), (0.212, 0.07), (0.34, 0.04)):
        wet += gain * np.roll(dry, round(seconds * RATE))
    return wet


def main(folder):
    for number, parts in ((1, [(WAIL, 3)]), (2, [(WAIL, 2), (YELP, 16)])):
        pitch = np.concatenate([sweep(*kind, times) for kind, times in parts])
        sound = street(sing(pitch))
        sound *= 10 ** (-16 / 20) / np.sqrt(np.mean(sound ** 2))
        assert np.abs(sound).max() < 1
        subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ar", str(RATE), "-ac", "1", "-i", "-",
                        "-c:a", "libvorbis", "-q:a", "3", "-map_metadata", "-1", "-fflags", "+bitexact",
                        str(Path(folder, f"siren_{number}.ogg"))],
                       input=sound.astype("<f4").tobytes(), check=True)


if __name__ == "__main__":
    main(sys.argv[1])
