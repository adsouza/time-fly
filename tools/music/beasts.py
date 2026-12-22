"""The voices of animals nobody has heard, made up for the music of the time before people.

Each is what physics suggests of a very large (or very small) throat, tuned to a note so it can
play in an orchestra; `build_instruments.py` cuts them into the game's instruments.

- `horn`: a crested duckbill's call through the metres of tube in its crest, like a bass horn;
- `roar`: a big predator's roar: a rough throat (every other pulse weak) and a long mouth;
- `boom`: a call made with the mouth shut into a swollen neck, as crocodiles and emus do;
- `chirp`: something small in the ferns.
"""
import numpy as np
from scipy import signal


def hz(key):
    return 440 * 2 ** ((key - 69) / 12)


def ease(n, sr, attack, release):
    """Up over `attack` seconds and down over the last `release`."""
    t = np.arange(n) / sr
    up, down = np.clip(t / attack, 0, 1), np.clip((t[-1] - t) / release, 0, 1)
    return (np.sin(0.5 * np.pi * up) * np.sin(0.5 * np.pi * down)) ** 2


def voiced(f0, sr, top, tilt):
    """A buzzing source at the pitches `f0` (Hz, one a sample): harmonics up to `top` Hz, each
    `tilt` of an octave's power weaker than the last. Also gives the phase, in turns."""
    turns = np.cumsum(f0) / sr
    count = int(top / f0.max())
    return sum(np.sin(2 * np.pi * k * turns + 0.7 * k * k) / k ** tilt
               for k in range(1, count + 1)), turns


def throat(x, sr, formants):
    """`x` through a throat that rings at `formants`: (Hz, bandwidth in Hz, level)."""
    out = 0.12 * x
    for f, width, level in formants:
        b, a = signal.iirpeak(f, f / width, fs=sr)
        out = out + level * signal.lfilter(b, a, x)
    return out


def horn(key, sr):
    rng = np.random.default_rng(1000 + key)
    n = int(5.2 * sr)
    t = np.arange(n) / sr
    f0 = hz(key) * (1 + 0.005 * np.sin(2 * np.pi * 4.3 * t) * np.clip(t - 0.6, 0, 1))
    f0 *= 1 - 0.06 * np.exp(-t / 0.07)  # it scoops up into the note
    tone, turns = voiced(f0, sr, 1800, 1.0)
    breath = signal.lfilter(*signal.butter(2, [120, 1400], "band", fs=sr), rng.standard_normal(n))
    x = tone + 0.5 * breath * (0.6 + 0.4 * np.sin(2 * np.pi * turns))
    x = throat(x, sr, [(150, 90, 0.9), (330, 110, 1.0), (560, 140, 0.7), (900, 200, 0.35)])
    return np.tanh(1.2 * x / np.abs(x).max()) * ease(n, sr, 0.09, 0.3)


def roar(key, sr):
    rng = np.random.default_rng(2000 + key)
    n = int(3.2 * sr)
    t = np.arange(n) / sr
    bend = np.interp(t, [0, 0.25, 0.5, 2.0, 3.2], [0.8, 1.08, 1.0, 1.0, 0.72])
    wander = signal.lfilter(*signal.butter(1, 9, fs=sr), rng.standard_normal(n))
    f0 = hz(key) * bend * (1 + 0.012 * wander / wander.std())
    tone, turns = voiced(f0, sr, 2600, 0.7)
    # Every other pulse weak, and a flutter in the throat: the roughness of a roar.
    rough = 1 + 0.55 * np.sin(np.pi * turns) + 0.35 * np.sin(2 * np.pi * 23 * t + 2 * wander)
    air = signal.lfilter(*signal.butter(2, [150, 2800], "band", fs=sr), rng.standard_normal(n))
    x = tone * rough + 2.4 * air * np.clip(np.sin(2 * np.pi * turns), 0, 1)
    x = throat(x, sr, [(120, 70, 0.8), (290, 120, 1.0), (520, 160, 0.9), (1050, 260, 0.5),
                       (1700, 400, 0.25)])
    return np.tanh(2.5 * x / np.abs(x).max()) * ease(n, sr, 0.22, 1.1)


def boom(key, sr):
    rng = np.random.default_rng(3000 + key)
    n = int(2.2 * sr)
    t = np.arange(n) / sr
    f0 = hz(key) * (1 + 0.05 * np.exp(-t / 0.12) - 0.05 * np.clip(t - 1.2, 0, 1))
    tone, turns = voiced(f0, sr, 420, 1.3)
    air = signal.lfilter(*signal.butter(2, 260, fs=sr), rng.standard_normal(n))
    x = tone * (1 + 0.25 * np.sin(np.pi * turns)) + 0.6 * air
    return x * ease(n, sr, 0.07, 1.5)


def chirp(key, sr):
    n = int(0.42 * sr)
    t = np.arange(n) / sr
    out = np.zeros(n)
    for start, length, level in [(0.0, 0.07, 0.7), (0.1, 0.11, 1.0)]:
        m = int(length * sr)
        rise = np.linspace(0.88, 1.06, m)
        phase = 2 * np.pi * np.cumsum(hz(key) * rise) / sr
        note = np.sin(phase) + 0.35 * np.sin(2 * phase) + 0.12 * np.sin(3 * phase)
        note *= 1 + 0.5 * np.sin(2 * np.pi * 62 * t[:m])
        s = int(start * sr)
        out[s:s + m] += level * note * ease(m, sr, 0.012, 0.05)
    return out


VOICES = {"horn": horn, "roar": roar, "boom": boom, "chirp": chirp}
