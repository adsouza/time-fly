"""Makes the recorded-cue files that no CC0 recording fit, by synthesis (sound plan D1).

    uv run --with numpy python tools/sounds/synth_cues.py crates/timefly/assets/sounds

Writes animals/boom_1.ogg (a big flightless bird's low boom: ostriches, emus, terror birds),
animals/llama_hum_1.ogg (a llama's closed-mouth hum) and ambient/wind.ogg (a seamless 16 s loop
of gusting wind, the bed under everything), vehicles/subway_chime.ogg (two falling notes before
a subway car's doors close) and people/dive_splash_1.ogg and _2.ogg (someone going into deep water
off a springboard, head first and in a ball). All are deterministic; ffmpeg encodes them
as the other cues are (mono 44.1 kHz Vorbis q2, data/sounds/README.md). Their ledger entries in
data/sounds/manifest.json point at this script.
"""
import os
import subprocess
import sys

import numpy as np

SR = 44100
rng = np.random.default_rng(7)


def smooth_env(n, attack, release):
    t = np.arange(n) / SR
    up = np.clip(t / attack, 0, 1)
    down = np.clip((t[-1] - t) / release, 0, 1)
    return np.sin(0.5 * np.pi * up) ** 2 * np.sin(0.5 * np.pi * down) ** 2


def tone(f0, n, partials, vibrato=0.0, rate=5.0):
    """A voiced tone whose pitch follows `f0` (an array, Hz) with the given partial levels."""
    t = np.arange(n) / SR
    f = f0 * (1 + vibrato * np.sin(2 * np.pi * rate * t))
    phase = 2 * np.pi * np.cumsum(f) / SR
    return sum(a * np.sin(k * phase) for k, a in enumerate(partials, 1))


def lowpass(x, cutoff):
    a = np.exp(-2 * np.pi * cutoff / SR)
    y = np.empty_like(x)
    acc = 0.0
    for i, v in enumerate(x):
        acc = (1 - a) * v + a * acc
        y[i] = acc
    return y


def boom():
    """Three hoots, the last long, each a low voiced tone with a little breath."""
    out = np.zeros(int(2.4 * SR))
    for start, length, pitch in [(0.0, 0.28, 92.0), (0.42, 0.3, 90.0), (0.9, 1.1, 88.0)]:
        n = int(length * SR)
        f0 = pitch * np.linspace(1.04, 0.94, n)
        voice = tone(f0, n, [1.0, 0.7, 0.45, 0.25, 0.12, 0.06], vibrato=0.01, rate=7.0)
        breath = lowpass(rng.standard_normal(n), 500.0) * 0.6
        s = int(start * SR)
        out[s:s + n] += (voice + breath) * smooth_env(n, 0.06, 0.18)
    return out


def llama_hum():
    """A nasal hum that rises then falls, like a questioning "mm-hm"."""
    n = int(1.3 * SR)
    t = np.linspace(0, 1, n)
    f0 = 210 + 60 * np.sin(np.pi * np.clip(t * 1.3, 0, 1)) - 30 * t
    # Nasal: strong low partials, a dip around 600-900 Hz, some energy near 2 kHz.
    partials = [1.0, 0.55, 0.12, 0.05, 0.03, 0.03, 0.02, 0.05, 0.07, 0.05, 0.03]
    voice = tone(f0, n, partials, vibrato=0.012, rate=5.5)
    breath = lowpass(rng.standard_normal(n), 1500.0) * 0.04
    return (voice + breath) * smooth_env(n, 0.12, 0.3)


def circular_band(n, low, high, tilt):
    """Noise of exactly `n` samples that loops seamlessly: shaped in the frequency domain, so the
    end runs into the start. Energy between `low` and `high` Hz, falling `tilt` dB per octave."""
    spectrum = rng.standard_normal(n // 2 + 1) + 1j * rng.standard_normal(n // 2 + 1)
    f = np.fft.rfftfreq(n, 1 / SR)
    f[0] = 1.0
    shape = (f / low) ** (tilt / 6.02) / np.sqrt(1 + (low / f) ** 4) / np.sqrt(1 + (f / high) ** 4)
    x = np.fft.irfft(spectrum * shape, n)
    return x / np.sqrt((x * x).mean())


def periodic_gusts(n, cycles, depth):
    """A slow swell made of whole cycles over the loop, so it loops too."""
    t = np.arange(n) / n
    g = sum(np.sin(2 * np.pi * c * t + rng.uniform(0, 2 * np.pi)) / (i + 1)
            for i, c in enumerate(cycles))
    g = (g - g.min()) / (g.max() - g.min())
    return 1 - depth + depth * g


def wind():
    """Gusting wind: a broad low rush that swells, and a thinner whistle that rises with the gusts."""
    n = 16 * SR
    rush = circular_band(n, 60.0, 700.0, -3.0) * periodic_gusts(n, [1, 2, 3, 5], 0.6)
    whistle = circular_band(n, 500.0, 2200.0, -6.0) * periodic_gusts(n, [2, 3, 7], 0.8) ** 2
    return rush + 0.35 * whistle


def subway_chime():
    """Two struck notes a major third apart, the lower second."""
    out = np.zeros(int(1.5 * SR))
    for start, pitch in [(0.0, 740.0), (0.42, 587.3)]:
        n = len(out) - int(start * SR)
        t = np.arange(n) / SR
        note = tone(np.full(n, pitch), n, [1.0, 0.18, 0.1, 0.03])
        out[-n:] += note * np.exp(-t / 0.33) * smooth_env(n, 0.006, 0.2)
    return out


def dive_splash(heavy, seed):
    """Someone goes in: a slap, the hollow plunge of the air they take down, the spray, and its
    drops as they fall back. `heavy` is how much water is thrown up, 1 for a clean dive."""
    own = np.random.default_rng(seed)
    n = int(1.5 * SR)
    t = np.arange(n) / SR
    noise = own.standard_normal(n)
    slap = (noise - lowpass(noise, 300.0)) * np.exp(-t / (0.022 * heavy))
    # The hole behind them closes with a gulp that rises as it shrinks.
    late = 0.09 * heavy
    gone = np.clip(t - late, 0, None)
    pitch = 95.0 / heavy + 130.0 * (1 - np.exp(-gone / 0.09))
    gulp = np.sin(2 * np.pi * np.cumsum(pitch) / SR)
    gulp *= (1 - np.exp(-gone / 0.012)) * np.exp(-gone / (0.06 * heavy))
    hiss = lowpass(noise, 3800.0) - lowpass(noise, 650.0)
    rush = hiss * (1 - np.exp(-t / 0.03)) * np.exp(-t / (0.17 * heavy))
    drops = np.zeros(n)
    for _ in range(int(70 * heavy)):
        long = own.uniform(0.006, 0.022)
        m = int(6 * long * SR)
        at = int(np.clip(own.normal(0.55 * heavy, 0.2), 0.08, 1.38) * SR)
        m = min(m, n - at)
        s = np.arange(m) / SR
        f = own.uniform(700, 2600) * (1 + 6 * s)
        blip = np.sin(2 * np.pi * np.cumsum(f) / SR) * np.exp(-s / long) * (1 - np.exp(-s / 0.0008))
        drops[at:at + m] += own.uniform(0.02, 0.1) * blip
    out = 0.35 * slap + 0.55 * gulp + 1.5 * rush + drops
    return out * smooth_env(n, 0.002, 0.25)


def volleyball_hit(pitch_scale, seed):
    """A hollow inflated leather ball struck by a hand or forearm: a brief slap and a warm thump."""
    own = np.random.default_rng(seed)
    n = int(0.24 * SR)
    t = np.arange(n) / SR
    noise = own.standard_normal(n)
    slap = (lowpass(noise, 2800.0) - lowpass(noise, 500.0)) * np.exp(-t / 0.012)
    f0 = 148.0 * pitch_scale * (0.82 + 0.18 * np.exp(-t / 0.025))
    phase = 2 * np.pi * np.cumsum(f0) / SR
    body = (
        np.sin(phase) * np.exp(-t / 0.055)
        + 0.45 * np.sin(1.92 * phase) * np.exp(-t / 0.032)
        + 0.2 * np.sin(2.85 * phase) * np.exp(-t / 0.02)
    ) * (1 - np.exp(-t / 0.0015))
    out = 0.45 * slap + 0.9 * body
    return out * smooth_env(n, 0.0015, 0.04)


_HAS_LIBVORBIS = None


def has_libvorbis():
    global _HAS_LIBVORBIS
    if _HAS_LIBVORBIS is None:
        out = subprocess.run(
            ["ffmpeg", "-hide_banner", "-encoders"],
            capture_output=True,
            text=True,
            check=False,
        ).stdout
        _HAS_LIBVORBIS = "libvorbis" in out
    return _HAS_LIBVORBIS


def write(x, path):
    x = x / np.abs(x).max() * 10 ** (-1 / 20)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    cmd = [
        "ffmpeg", "-v", "quiet", "-y", "-f", "f32le", "-ar", str(SR), "-ac", "1", "-i", "-",
    ]
    if has_libvorbis():
        cmd += ["-c:a", "libvorbis", "-q:a", "2", path]
    else:
        cmd += ["-ac", "2", "-c:a", "vorbis", "-strict", "-2", "-q:a", "2", path]
    subprocess.run(cmd, input=x.astype(np.float32).tobytes(), check=True)
    print(path, os.path.getsize(path))


def main():
    root = sys.argv[1]
    write(boom(), os.path.join(root, "animals/boom_1.ogg"))
    write(subway_chime(), os.path.join(root, "vehicles/subway_chime.ogg"))
    write(llama_hum(), os.path.join(root, "animals/llama_hum_1.ogg"))
    write(wind(), os.path.join(root, "ambient/wind.ogg"))
    write(dive_splash(1.0, 21), os.path.join(root, "people/dive_splash_1.ogg"))
    write(dive_splash(1.35, 22), os.path.join(root, "people/dive_splash_2.ogg"))
    write(volleyball_hit(1.0, 31), os.path.join(root, "people/volleyball_hit_1.ogg"))
    write(volleyball_hit(0.94, 32), os.path.join(root, "people/volleyball_hit_2.ogg"))
    write(volleyball_hit(1.07, 33), os.path.join(root, "people/volleyball_hit_3.ogg"))


main()
