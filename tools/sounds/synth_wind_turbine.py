"""Makes the sound of a wind turbine's blades (data/sounds/README.md).

    python tools/sounds/synth_wind_turbine.py crates/timefly/assets/sounds/wind/wind_turbine.ogg

Under a turbine the air off each blade hisses, loudest between 300 and 1,000 Hz, and swells as the
blade comes down past the listener: three swishes to a turn, each a little unlike the last. The
recordings to be had are hard to tell from a road far off, and the game has no cars. The file goes
round without a seam. Takes numpy and ffmpeg.
"""

import subprocess
import sys

import numpy as np

RATE = 44_100
# Seconds from one blade to the next, and how many go by.
PASS_S, PASSES = 1.35, 15


def hiss(rng, count, low, high):
    """Noise that goes round, about an octave to either side of `low` to `high` (Hz)."""
    pitch = np.fft.rfftfreq(count, 1 / RATE)
    with np.errstate(divide="ignore"):
        octaves = np.maximum(np.log2(low / pitch), np.log2(pitch / high)).clip(0)
    wave = np.fft.irfft(
        np.exp(-1.1 * octaves**1.4) * np.exp(2j * np.pi * rng.random(len(pitch))), count
    )
    return wave / np.sqrt(np.mean(wave**2))


def swell(rng, count, late):
    """How loud each blade is as it goes by: a quick rise, and a longer fall."""
    at = (np.arange(count) / RATE / PASS_S - late) % PASSES
    blade = at.astype(int) % PASSES
    along = at % 1
    shape = np.sin(np.pi * along**0.7) ** 2.2
    return shape * (1 + 0.18 * rng.standard_normal(PASSES))[blade].clip(0.6, 1.4)


def main(out):
    rng = np.random.default_rng(1991)
    count = round(PASS_S * PASSES * RATE)
    sound = 0.55 * swell(rng, count, 0) * hiss(rng, count, 320, 900)
    # The tip is higher and comes a little later; the wind and the shaft are always there.
    sound += 0.16 * swell(rng, count, 0.12) * hiss(rng, count, 1_400, 3_200)
    sound += 0.07 * hiss(rng, count, 150, 500)
    sound *= 10 ** (-18 / 20) / np.sqrt(np.mean(sound**2))
    sound = 0.89 * np.tanh(sound / 0.89)
    command = [
        "ffmpeg",
        "-v",
        "error",
        "-y",
        "-f",
        "f32le",
        "-ar",
        str(RATE),
        "-ac",
        "1",
        "-i",
        "-",
    ]
    command += [
        "-c:a",
        "libvorbis",
        "-q:a",
        "2",
        "-map_metadata",
        "-1",
        "-fflags",
        "+bitexact",
        out,
    ]
    subprocess.run(command, input=sound.astype("<f4").tobytes(), check=True)


if __name__ == "__main__":
    main(sys.argv[1])
