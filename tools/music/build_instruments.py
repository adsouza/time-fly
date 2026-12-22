"""Cuts the score's instruments from two public-domain (CC0) sample libraries by Versilian Studios:
VSCO 2 Community Edition and the Versilian Community Sample Library.

    git clone https://github.com/sgossner/VSCO-2-CE vsco
    git clone https://github.com/sgossner/VCSL vcsl
    uv run --with numpy --with scipy --with soundfile python tools/music/build_instruments.py \
        vsco vcsl crates/timefly/assets/sounds/score \
        crates/timefly_score/data/instruments.json data/sounds/manifest.json

For each recording chosen in `INSTRUMENTS` it writes one mono Vorbis file and its row in
instruments.json (its true pitch, the loop, its gain), and rewrites the score's entries in the
sounds' ledger. What it does to a recording:

- finds where the sound starts (for bowed sections, where it has nearly reached full voice) and
  drops what comes before;
- takes out the recording's steady background noise, learnt from its own quietest moment;
- held instruments: evens out the held part, and folds a cross-fade into the end of the loop at the
  spot where the wave best matches its start, so the loop has no seam;
- struck and plucked ones: keeps the ring until it is lost in the noise, or `keep` seconds;
- measures the pitch (the recordings are up to 15 cents off) and evens the loudness between notes.
"""
import json
import os
import subprocess
import sys

import numpy as np
import soundfile as sf
from scipy import signal

SR = 44100
SOURCES = {"vsco": "https://github.com/sgossner/VSCO-2-CE/blob/master/",
           "vcsl": "https://github.com/sgossner/VCSL/blob/master/"}
STR = "Strings/"
CELLO = "Cello Section/spic/spic_"
VIOLA = "Viola Section/spic/Violas_spic_"
PIANO = "Chordophones/Zithers/Grand Piano, Steinway B/Sus/JHPiano_Sus_Close_%s_vl2_rr1.wav"
HARP = "Chordophones/Composite Chordophones/Concert Harp/KSHarp_%s1.wav"
VIBES = "Idiophones/Struck Idiophones/Vibraphone/Soft Mallets/Vibes_soft_%s_v2_rr1_Main.wav"

# name: (library, path pattern, held?, seconds kept, [(name in the path, MIDI key)...]). The
# libraries name octaves differently, so each note's key is written out.
INSTRUMENTS = {
    "piano": ("vcsl", PIANO, False, 6.0, [
        ("F#1", 30), ("A#1", 34), ("D2", 38), ("F#2", 42), ("A#2", 46), ("D3", 50), ("F#3", 54),
        ("A#3", 58), ("E4", 64), ("G#4", 68), ("C5", 72), ("E5", 76), ("G#5", 80), ("C6", 84),
        ("F#6", 90)]),
    "harp": ("vcsl", HARP, False, 4.5, [
        ("D2_mf", 38), ("F2_mf", 41), ("A2_mf", 45), ("E3_mf", 52), ("G3_mf", 55), ("B3_mf", 59),
        ("D4_mf", 62), ("F4_mf", 65), ("A4_mf", 69), ("C5_mf", 72), ("E5_mf", 76)]),
    "vibraphone": ("vcsl", VIBES, False, 6.0, [
        ("E3", 64), ("G3", 67), ("B3", 71), ("D4", 74), ("F4", 77), ("A4", 81)]),
    "violins": ("vsco", STR + "Violin Section/susVib/VlnEns_susVib_%s_v2.wav", True, 5.5, [
        ("G2", 55), ("B2", 59), ("D3", 62), ("F#3", 66), ("A3", 69), ("C4", 72), ("E4", 76),
        ("G4", 79), ("B4", 83), ("D5", 86)]),
    "violas": ("vsco", STR + "Viola Section/susvib/ViolaEns_susvib_%s_v2_1.wav", True, 5.5, [
        ("G2", 55), ("B2", 59), ("D3", 62), ("F3", 65), ("A3", 69)]),
    "cellos": ("vsco", STR + "Cello Section/susvib/susvib_%s_v3_1.wav", True, 5.5, [
        ("E1", 40), ("G1", 43), ("B1", 47), ("D2", 50), ("F2", 53), ("A2", 57)]),
    "bass": ("vsco", STR + "Solo Contrabass/SusVib/BKCtbss_SusVib_%s_v3_rr1.wav", True, 5.5, [
        ("F#0", 30), ("A#0", 34), ("D1", 38), ("F#1", 42), ("A1", 45)]),
    # Violas right up: their bows bite sooner than the violins'.
    "short_strings": ("vsco", STR + "%s.wav", False, 0.9, [
        (CELLO + "C1_v2_RR1", 36), (CELLO + "E1_v2_RR1", 40), (CELLO + "G1_v2_RR1", 43),
        (CELLO + "B1_v2_RR1", 47), (CELLO + "D2_v2_RR1", 50), (VIOLA + "G2_v2_rr1", 55),
        (VIOLA + "B2_v2_rr1", 59), (VIOLA + "D3_v2_rr1", 62), (VIOLA + "F3_v2_rr1", 65),
        (VIOLA + "A3_v2_rr1", 69), (VIOLA + "C4_v2_rr1", 72), (VIOLA + "E4_v2_rr1", 76),
        (VIOLA + "G4_v2_rr1", 79)]),
    "tremolo": ("vsco", STR + "Violin Section/Trem/VlnEns_Trem_%s_v2.wav", True, 3.8, [
        ("G2", 55), ("D3", 62), ("A3", 69), ("E4", 76), ("B4", 83)]),
    "flute": ("vsco", "Woodwinds/Flute/susvib/LDFlute_susvib_%s_v1_1.wav", True, 4.5, [
        ("C4", 72), ("E4", 76), ("A4", 81), ("C5", 84)]),
    "clarinet": ("vsco", "Woodwinds/Clarinet/susLong/DCClar_susLong_%s_v2_rr1_sum.wav", True, 4.5, [
        ("F3", 65), ("A#3", 70), ("D4", 74), ("F4", 77)]),
    "horn": ("vsco", "Brass/F Horn/sus/MOHorn_sus_%s_1.wav", True, 4.5, [
        ("A2_v3", 57), ("C3_v3", 60), ("D4_v1", 74)]),
    "timpani": ("vsco", "Percussion/Timpani/Timpani%s_Hit_v3_rr1_Sum.wav", False, 2.0, [
        ("1", 41), ("2", 47), ("3", 49), ("4", 52), ("5", 54)]),
    "cymbal": ("vsco", "VSCO 1 Percussion/varMetal/Cymbals/susp/susp_hit_softmall_%s.wav", False,
               9.0, [("roll2_cresc", 60)]),
}
UNPITCHED = {"cymbal"}
ROLLS = {"cymbal"}  # it grows, so its loudness is that of its height
# Instruments with little above 10 kHz are kept at half the sample rate, for half the memory.
HALF_RATE = {"violas", "cellos", "bass", "clarinet", "horn", "timpani"}


def rms_curve(x, window):
    """The loudness round each sample over `window` seconds."""
    n = int(window * SR)
    return np.sqrt(np.maximum(signal.fftconvolve(x * x, np.ones(n) / n, "same"), 1e-16))


def mono(x):
    """Both microphones mixed, or the louder one alone where they would cancel."""
    left, right = x[:, 0], x[:, -1]
    if np.corrcoef(left, right)[0, 1] > 0.3:
        return 0.5 * (left + right)
    return left if (left ** 2).sum() > (right ** 2).sum() else right


def quieten_noise(x):
    """Takes the steady noise, as heard in the recording's quietest quarter second, out of it."""
    f, t, z = signal.stft(x, SR, nperseg=2048, noverlap=1536)
    power = np.abs(z) ** 2
    frames = max(4, int(0.25 * SR / 512))
    level = np.convolve(power.sum(0), np.ones(frames) / frames, "valid")
    start = int(np.argmin(level + 1e-20))
    noise = power[:, start:start + frames].mean(1, keepdims=True)
    gain = np.sqrt(np.clip(1 - 2.5 * noise / np.maximum(power, 1e-20), 0.1 ** 2, 1))
    gain = signal.convolve2d(gain, np.ones((3, 5)) / 15, "same", "symm")
    return signal.istft(z * gain, SR, nperseg=2048, noverlap=1536)[1][:len(x)]


def cents_off(x, key):
    """How far (cents) the pitch of `x` is from `key`: where the sound best repeats itself after
    about one, two... eight periods of that key."""
    f0 = 440 * 2 ** ((key - 69) / 12)
    x = x[:2 * SR] * np.hanning(min(len(x), 2 * SR))
    spectrum = np.abs(np.fft.rfft(x, 2 * len(x))) ** 2
    fine = 8  # samples of the correlation per sample of the sound
    repeat = np.fft.irfft(spectrum, 2 * len(x) * fine)
    total = weight = 0.0
    for periods in range(1, 9):
        lag = periods * SR / f0 * fine
        lo, hi = (int(lag * 2 ** (c / 1200)) for c in (-45, 46))
        peak = lo + int(np.argmax(repeat[lo:hi]))
        w = periods * max(repeat[peak], 0) + 1e-20
        total += w * 1200 * np.log2(lag / peak)
        weight += w
    return total / weight


def loop(x, seconds):
    """`x` cut to `seconds` with a seamless loop, and the loop's first and last sample. The end
    is chosen where the wave (its vibrato and all) best matches the start."""
    fade, first = int(0.35 * SR), int(1.3 * SR) // 2 * 2
    # Even out the held part's slow drift in loudness, so the loop doesn't pulse.
    level = rms_curve(x, 0.6)
    held = np.median(level[first:int(seconds * SR)])
    even = np.clip(held / level, 0.4, 2.5)
    ramp = np.clip((np.arange(len(x)) - 0.4 * SR) / (0.6 * SR), 0, 1)
    x = x * (1 + ramp * (even - 1))
    head = x[first - fade:first]
    lo, hi = int((seconds - 1.6) * SR), int(seconds * SR)
    span = x[lo - fade:hi]
    match = signal.fftconvolve(span, head[::-1], "valid")
    energy = np.sqrt(np.maximum(signal.fftconvolve(span ** 2, np.ones(fade), "valid"), 1e-12))
    best = int(np.argmax(match / energy))
    likeness = match[best] / energy[best] / np.sqrt((head ** 2).sum())
    end = (lo + best) // 2 * 2
    t = np.arange(fade) / fade
    # Alike waves add in step (a straight fade); unlike ones add as noise does (equal power).
    power = 1 - 0.5 * np.clip(likeness, 0, 1)
    out = x[:end + 64].copy()
    out[end - fade:end] = x[end - fade:end] * (1 - t) ** power + head * t ** power
    out[end:] = out[first:first + 64]
    return out, first, end, likeness


def cut(library, path, held, seconds, key, name):
    x, rate = sf.read(os.path.join(library, path), always_2d=True)
    assert rate == SR, path
    x = mono(x)
    x = signal.sosfiltfilt(signal.butter(2, 25, "high", fs=SR, output="sos"), x)
    x = quieten_noise(x)
    level = rms_curve(x, 0.01)
    if held:
        # Bowed sections take up to half a second to speak; start them close to full voice, so a
        # tune stays on the beat. The game's own attack softens the start.
        voice = 0.6 if path.startswith(STR) else 0.2
        level = rms_curve(x, 0.03)
        begin = int(np.argmax(level > voice * np.median(level[SR:4 * SR])))
    else:
        begin = int(np.argmax(level > level.max() * 0.02))
    x = x[max(0, begin - int(0.004 * SR)):]
    row, how = {}, ""
    if held:
        assert len(x) > (seconds + 0.3) * SR, f"{path}: only {len(x) / SR:.1f} s"
        x, first, end, likeness = loop(x, seconds)
        row["loop"] = [first, end]
        how = f"held part evened and looped ({first / SR:.2f}-{end / SR:.2f} s)"
        steady = x[first:end]
        print(f"  loop {(end - first) / SR:.2f} s, likeness {likeness:.2f}", end="")
    else:
        level = rms_curve(x, 0.1)
        ring = np.nonzero(level > level.max() * 0.004)[0][-1]
        x = x[:min(ring, int(seconds * SR))]
        fade = min(len(x) // 3, int(1.5 * SR))
        x[-fade:] *= np.cos(np.linspace(0, np.pi / 2, fade)) ** 2
        steady = x[int(0.08 * SR):]
        how = f"cut to {len(x) / SR:.1f} s with a fade"
    x[:88] *= np.linspace(0, 1, 88)
    if name in UNPITCHED:
        off = 0.0
    elif name == "timpani":
        # A drum's overtones aren't multiples of its note: take its strongest tone near the key.
        spectrum = np.abs(np.fft.rfft(x * np.hanning(len(x)), 8 * len(x)))
        low, high = (int(440 * 2 ** ((key + d - 69) / 12) * 8 * len(x) / SR) for d in (-0.6, 1.2))
        tone = low + np.argmax(spectrum[low:high])
        off = 100 * (69 + 12 * np.log2(tone * SR / (8 * len(x)) / 440) - key)
    else:
        off = cents_off(steady, key)
    row["key"] = round(key + off / 100, 3)
    # Loudness: the held part, or the first half second of a struck note.
    loudest = int(np.argmax(rms_curve(x, 0.3))) if name in ROLLS else int(0.25 * SR)
    loud = steady if held else x[max(0, loudest - int(0.25 * SR)):loudest + int(0.25 * SR)]
    if name in ROLLS:
        print(f"  loudest at {loudest / SR:.2f} s", end="")
    loudness = np.sqrt((loud ** 2).mean())
    peak = np.abs(x).max()
    # The file is as loud as fits; the row's gain brings every note to the same loudness.
    scale = 0.7 / peak
    row["gain"] = round(float(0.1 / (loudness * scale)), 4)
    return x * scale, row, off, how


def main():
    vsco, vcsl, assets, table_path, ledger_path = sys.argv[1:]
    folders = {"vsco": vsco, "vcsl": vcsl}
    os.makedirs(assets, exist_ok=True)
    table, entries, size, memory, length = {}, [], 0, 0, 0.0
    for name, (library, pattern, held, seconds, zones) in INSTRUMENTS.items():
        rows = []
        for label, key in zones:
            path = pattern % label
            print(f"{name} {key}", end="")
            x, row, off, how = cut(folders[library], path, held, seconds, key, name)
            file = f"{name}_{key}.ogg"
            out = os.path.join(assets, file)
            rate = SR
            if name in HALF_RATE:
                x, rate = signal.resample_poly(x, 1, 2), SR // 2
                row["loop"] = [n // 2 for n in row["loop"]] if held else None
                row = {k: v for k, v in row.items() if v is not None}
            subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ar", str(rate), "-ac",
                            "1", "-i", "-", "-c:a", "libvorbis", "-q:a", "1", "-fflags", "+bitexact",
                            "-flags:a", "+bitexact", out],
                           input=x.astype(np.float32).tobytes(), check=True)
            print(f"  {len(x) / rate:.2f} s, {off:+.0f} cents, gain {row['gain']}")
            size += os.path.getsize(out)
            length += len(x) / rate
            memory += 2 * len(x)
            rows.append({"file": file, **row})
            entries.append({
                "file": f"score/{file}",
                "title": os.path.basename(path),
                "author": "Versilian Studios",
                "source": (SOURCES[library] + path).replace(" ", "%20").replace("#", "%23"),
                "licence": "CC0-1.0",
                "edits": f"tools/music/build_instruments.py: mono {rate / 1000:g} kHz, noise reduced, {how}",
            })
        table[name] = rows
    with open(table_path, "w") as f:
        lines = [f'  "{n}": [\n' + ",\n".join("    " + json.dumps(r) for r in rows) + "\n  ]"
                 for n, rows in table.items()]
        f.write("{\n" + ",\n".join(lines) + "\n}\n")
    with open(ledger_path) as f:
        ledger = json.load(f)
    kept = [e for e in ledger["sounds"] if not e["file"].startswith("score/")]
    ledger["sounds"] = sorted(kept + entries, key=lambda e: e["file"])
    with open(ledger_path, "w") as f:
        json.dump(ledger, f, indent=2, ensure_ascii=False)
        f.write("\n")
    print(f"{len(entries)} files, {length:.0f} s, {size / 1e6:.2f} MB, {memory / 1e6:.1f} MB in memory")


main()
