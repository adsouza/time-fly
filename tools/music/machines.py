"""Electric and electronic instruments, made up for the music of the last hundred years: the CC0
libraries the score's other instruments come from have none.

Each is built the way the real one makes its sound: a plucked string over a pickup, a tonewheel
organ's drawbars, an analogue synthesiser's detuned waves through a filter, a drum machine's
decaying sine and noise. `build_instruments.py` cuts them into the game's instruments.
"""
import numpy as np
from scipy import signal

from beasts import ease, hz


def clock(sr, seconds):
    return np.arange(int(seconds * sr)) / sr


def band(x, sr, low=None, high=None, order=2):
    if low and high:
        return signal.lfilter(*signal.butter(order, [low, high], "band", fs=sr), x)
    if low:
        return signal.lfilter(*signal.butter(order, low, "high", fs=sr), x)
    return signal.lfilter(*signal.butter(order, high, fs=sr), x)


def noise(n, seed):
    return np.random.default_rng(seed).standard_normal(n)


def partials(f0, sr, top=9000):
    return range(1, max(2, int(min(top, 0.45 * sr) / f0)))


def saw(f0, t, sr, top=9000, turn=0.0):
    """A band-limited sawtooth."""
    return sum(np.sin(2 * np.pi * k * (f0 * t + turn)) / k for k in partials(f0, sr, top))


def string(key, sr, seconds, pluck, pickup, bright, ring):
    """A plucked string heard by a magnetic pickup: `pluck` and `pickup` are where along it they
    are, `bright` how fast the high partials fall off, `ring` how long the lowest lasts (s)."""
    t, f0, out = clock(sr, seconds), hz(key), 0.0
    for k in partials(f0, sr, 6000):
        level = np.sin(np.pi * k * pluck) * np.sin(np.pi * k * pickup) / k * np.exp(-k / bright)
        stiff = k * np.sqrt(1 + 0.00012 * k * k)
        out = out + level * np.sin(2 * np.pi * f0 * stiff * t) * np.exp(-t * (1 + 0.22 * k) / ring)
    return out * np.clip(t / 0.003, 0, 1)


def bass(key, sr):
    x = string(key, sr, 2.4, 0.19, 0.27, 9, 1.5)
    click = band(noise(len(x), key), sr, 700, 2200) * np.exp(-clock(sr, 2.4) / 0.006)
    return np.tanh(1.6 * x / np.abs(x).max()) + 0.05 * click


def guitar(key, sr):
    """Through a valve amplifier: a little overdriven, then a twelve-inch loudspeaker in an open
    box, which has a warm hump below 250 Hz, a little bite at 2 kHz and not much over 3 kHz.
    Straight from the pickup it sounds tinny."""
    x = string(key, sr, 2.8, 0.17, 0.24, 16, 1.6)
    x = np.tanh(2.6 * x / np.abs(x).max())
    warm, bite = band(x, sr, 90, 260, 1), band(x, sr, 1500, 2600, 1)
    return band(x + 0.8 * warm + 0.1 * bite, sr, 70, 3000)


def organ(key, sr):
    """Drawbars, a touch of overdrive, and a speaker turning slowly."""
    t, f0 = clock(sr, 5.0), hz(key)
    turn = np.sin(2 * np.pi * 6.0 * t)
    x = sum(level * np.sin(2 * np.pi * f0 * ratio * t + 0.05 * ratio ** 0.5 * turn + ratio)
            for ratio, level in ((0.5, 0.8), (1, 1.0), (1.5, 0.8), (2, 0.5), (3, 0.25), (4, 0.3))
            if f0 * ratio < 9000)
    return np.tanh(0.5 * x) * (1 + 0.12 * turn) * ease(len(t), sr, 0.008, 0.2)


def pad(key, sr):
    t, f0 = clock(sr, 6.0), hz(key)
    x = sum(saw(f0 * 2 ** (cents / 1200), t, sr, 5000, turn)
            for cents, turn in ((-9, 0.1), (-3, 0.63), (4, 0.37), (10, 0.82)))
    return band(x, sr, high=min(2600, 6 * f0)) * ease(len(t), sr, 0.25, 0.3)


def lead(key, sr):
    t, f0 = clock(sr, 5.0), hz(key)
    phase = f0 * t + 0.0009 * f0 * np.sin(2 * np.pi * 5.2 * t) * np.clip(t - 0.3, 0, 0.4)
    square = sum(np.sin(2 * np.pi * k * phase) / k for k in partials(f0, sr, 7000) if k % 2)
    ramp = sum(np.sin(2 * np.pi * k * 1.003 * phase) / k for k in partials(f0, sr, 7000))
    return band(0.6 * square + 0.6 * ramp, sr, high=5200) * ease(len(t), sr, 0.006, 0.2)


def closing(f0, sr, seconds, top, rest, speed):
    """A sawtooth whose filter opens to `top` partials and closes to `rest`."""
    t = clock(sr, seconds)
    reach = rest + (top - rest) * np.exp(-t / speed)
    x = sum(np.sin(2 * np.pi * k * f0 * t) / k / (1 + (k / reach) ** 4)
            for k in partials(f0, sr, 8000))
    return x, t


def synth_bass(key, sr):
    x, t = closing(hz(key), sr, 1.6, 16, 2.5, 0.12)
    x = x + 0.7 * np.sin(2 * np.pi * hz(key) * t)
    return np.tanh(1.3 * x) * np.exp(-t / 0.9) * ease(len(t), sr, 0.003, 0.3)


def synth_pluck(key, sr):
    x, t = closing(hz(key), sr, 1.4, 14, 1.2, 0.09)
    y, _ = closing(hz(key) * 1.006, sr, 1.4, 14, 1.2, 0.09)
    return (x + y) * np.exp(-t / 0.32) * ease(len(t), sr, 0.002, 0.3)


def log_drum(key, sr):
    """The hollow, sliding bass of amapiano."""
    t, f0 = clock(sr, 1.5), hz(key)
    turns = np.cumsum(f0 * (1 + 0.5 * np.exp(-t / 0.018))) / sr
    x = np.sin(2 * np.pi * turns + 1.6 * np.exp(-t / 0.07) * np.sin(4 * np.pi * turns))
    knock = band(noise(len(t), key), sr, 500, 1500) * np.exp(-t / 0.008)
    return np.tanh(1.7 * x) * np.exp(-t / 0.42) * np.clip(t / 0.002, 0, 1) + 0.25 * knock


# --- a drum machine ---

def kick(sr, seconds, low, high, drop, ring, click):
    t = clock(sr, seconds)
    turns = np.cumsum(low + (high - low) * np.exp(-t / drop)) / sr
    return np.sin(2 * np.pi * turns) * np.exp(-t / ring) + click * noise(len(t), 1) * np.exp(-t / 0.002)


def snare(sr, seconds, tone, ring, level):
    t = clock(sr, seconds)
    body = np.sin(2 * np.pi * tone * t) + 0.6 * np.sin(2 * np.pi * 1.78 * tone * t)
    hiss = band(noise(len(t), 2), sr, 900, 9000)
    return body * np.exp(-t / 0.055) + level * hiss * np.exp(-t / ring)


def gated(sr):
    """The great snare of the eighties: a hall cut off short."""
    t = clock(sr, 0.5)
    x = snare(sr, 0.5, 185, 0.6, 1.1)
    return x * np.where(t < 0.24, 1.0, np.exp(-(t - 0.24) / 0.018))


def clap(sr):
    t = clock(sr, 0.45)
    hands = sum(np.exp(-np.clip(t - s, 0, None) / d) * (t >= s)
                for s, d in ((0.0, 0.005), (0.011, 0.005), (0.022, 0.005), (0.031, 0.075)))
    return hands * band(noise(len(t), 3), sr, 800, 3200)


def hat(sr, ring, seconds):
    t = clock(sr, seconds)
    metal = sum(signal.square(2 * np.pi * f * t) for f in (2050, 3040, 3690, 5230, 5410, 8210))
    return band(metal + 2 * noise(len(t), 4), sr, low=7000, order=4) * np.exp(-t / ring)


def rim(sr):
    t = clock(sr, 0.2)
    return (np.sin(2 * np.pi * 1670 * t) + np.sin(2 * np.pi * 455 * t)) * np.exp(-t / 0.012)


DRUMS = {
    "deep_kick": lambda sr: kick(sr, 1.2, 47, 160, 0.03, 0.4, 0.05),
    "house_kick": lambda sr: np.tanh(2.2 * kick(sr, 0.5, 50, 260, 0.022, 0.14, 0.2)),
    "kit_kick": lambda sr: np.tanh(1.5 * kick(sr, 0.4, 62, 170, 0.014, 0.085, 0.25)),
    "machine_snare": lambda sr: snare(sr, 0.4, 190, 0.09, 0.8),
    "gated_snare": gated,
    "machine_clap": clap,
    "closed_hat": lambda sr: hat(sr, 0.022, 0.15),
    "open_hat": lambda sr: hat(sr, 0.16, 0.6),
    "machine_rim": rim,
}


def drum(name):
    return lambda key, sr: DRUMS[name](sr)


VOICES = {"bass": bass, "guitar": guitar, "organ": organ, "pad": pad, "lead": lead,
          "synth_bass": synth_bass, "synth_pluck": synth_pluck, "log_drum": log_drum,
          **{name: drum(name) for name in DRUMS}}
