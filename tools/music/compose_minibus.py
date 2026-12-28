"""Records the songs that Karachi's minibuses play (data/sounds/README.md).

    cargo build --release -p timefly_score --example render
    python tools/music/compose_minibus.py target/release/examples/render \\
        crates/timefly/assets/sounds/vehicles

A W-11's cassettes were of Indian film songs. These two are new, in the manner of the film
orchestras of the 1970s and 80s: a string section that answers the singer in unison, a sitar's
fills, and a dholak under a disco kit. No one sings: an oboe has the singer's line, as the shehnai
often had. They are played by the game's own instruments, then put through the small loud speakers
of a bus, and each goes round without a seam. Takes numpy and ffmpeg.
"""
import subprocess
import sys
import tempfile
import wave
from pathlib import Path

import numpy as np

from compose_ages import CLAP, CRASH, HAT, HIGH_TOM, KICK, LOW_TOM, OPEN_HAT, SNARE, chop
from compose_clouds import (BONGO, FINGER_CYMBAL, LOW_BONGO, QUINTO, TUMBA, Piece, key)

RATE = 44_100


def dholak(p, right, left, strokes, bars, at=0, step=0.5, force=88):
    """A dholak's or tabla's two hands: `D` both, `g` the left alone, `n` and `t` the right's rim
    and flat strokes, `.` nothing. The left hand presses its drum as it rings."""
    strokes = strokes.replace(" ", "")
    for i in range(round(bars * p.bar / step)):
        beat, stroke = at * p.bar + i * step, strokes[i % len(strokes)]
        if stroke in "Dg":
            p.play(left, beat, 1, TUMBA, force if stroke == "D" else force - 16)
            p.slide(left, beat, -140, 70 if stroke == "D" else 20, 0.18)
        if stroke in "Dn":
            p.play(right, beat, 1, BONGO, force - (6 if stroke == "D" else 14))
        if stroke == "t":
            p.play(right, beat, 1, QUINTO, force - 22)


def disco():
    """Seven Colours: D minor with its raised seventh, 126 to the minute."""
    p = Piece("minibus-1", "Seven Colours", 126, 4, 16)
    singer, strings, high = p.part("oboe", 112, 62, 52), p.part("violins", 104, 40), p.part("violins", 84, 88)
    sitar, guitar = p.part("strumstick", 106, 84, 36), p.part("clavinet", 74, 92)
    bass, kit = p.part("electric bass", 104), p.part("kit", 92)
    right, left = p.part("drums", 104, 58), p.part("drums", 108, 70)
    brass, bells = p.part("trumpet", 78, 30), p.part("gongs", 60)

    hook = """D5:.5 E5:.5 F5:.5 E5:.5 F5 A5 | G5:.5 F5:.5 E5:.5 F5:.5 ~D5:2
        | Bb5:.5 A5:.5 G5:.5 A5:.5 G5 F5 | E5:.5 F5:.5 G5:.5 E5:.5 ~C#5:2"""
    for who, up, v in ((strings, 0, 96), (high, 12, 78)):
        p.tune(who, 0, hook, v, up=up, legato=0.9)
    p.tune(singer, 4, """~A4:1.5 D5:.5 D5 E5 | ~F5:2 E5:.5 D5:.5 E5 | ~C#5:1.5 E5:.5 G5 F5 | ~E5:2.5 -:1.5
        | ~F5:1.5 E5:.5 D5 F5 | ~Bb5:2 A5:.5 G5:.5 A5 | G5:.5 F5:.5 E5 ^C#5 E5 | ~D5v:2.5 -:1.5""", 100)
    # The strings answer whenever the singer breathes, and the sitar runs on after them.
    p.tune(strings, 7, "-:2 A5:.25 G5:.25 F5:.25 E5:.25 F5:.25 E5:.25 D5:.25 C#5:.25", 88, legato=0.9)
    p.tune(strings, 11, "-:2 D5:.25 E5:.25 F5:.25 G5:.25 A5:.25 Bb5:.25 C#6:.25 D6:.25", 90, legato=0.9)
    p.tune(strings, 4, "A4:4 | D5:4 | C#5:4", 58)
    p.tune(strings, 8, "D5:4 | D5:4 | E5:4", 62)
    p.tune(sitar, 12, """~D5:.75 D5:.25 ~F5:.5 E5:.5 D5:.5 C#5:.5 D5 | ~A4:.75 D5:.25 E5:.5 F5:.5 ~G5:2
        | ~Bb5:.75 A5:.25 G5:.5 F5:.5 E5:.5 F5:.5 G5 | A5:.5 G5:.5 F5:.5 E5:.5 ~C#5 E5""", 104, legato=1.8)
    for who, up, v in ((strings, 0, 88), (high, 12, 70)):
        p.tune(who, 12, "-:4 | -:2 G5:.25 F5:.25 E5:.25 D5:.25 E5 | -:4 | -:2 A4:.25 C#5:.25 E5:.25 G5:.25 A5", v,
               up=up, legato=0.9)
    chords = {"Dm": "D4 F4 A4", "A7": "C#4 G4 A4", "Bb": "D4 F4 Bb4", "Gm": "D4 G4 Bb4"}
    roots = {"Dm": "D2", "A7": "A1", "Bb": "Bb1", "Gm": "G1"}
    names = "Dm Dm Gm A7  Dm Dm A7 A7 Bb Gm A7 Dm  Dm Gm Gm A7".split()
    chop(p, guitar, [chords[n] for n in names], "..x. ..xx ..x. .xx.", 72, 0.25, 0.2)
    for bar, name in enumerate(names):
        low = key(roots[name])
        low += 12 if low < 33 else 0
        for i, up in enumerate((0, 12, 0, 12, 0, 12, 7, 12)):
            p.play(bass, bar * 4 + i / 2, 0.42, low + up, 92 if i % 2 == 0 else 78)
    for bar in (3, 15):
        for i, note in enumerate(("A4+C#5+E5", "A4+C#5+G5")):
            p.tune(brass, bar, f"-:{2 + i} {note}:.5 -:{1.5 - i}", 92)
    p.drum(kit, KICK, "X...X...X...X...", 96, 0.25)
    p.drum(kit, CLAP, "....X.......X...", 74, 0.25)
    p.drum(kit, SNARE, "....x.......x..o", 66, 0.25)
    p.drum(kit, HAT, "x.o.x.o.", 48, 0.25)
    p.drum(kit, OPEN_HAT, "..x...x.", 44, 0.25)
    for bar in (0, 4, 12):
        p.play(kit, bar * 4, 2, CRASH, 64)
        p.play(bells, bar * 4, 2, FINGER_CYMBAL, 60)
    for i, drum in enumerate((HIGH_TOM, HIGH_TOM, LOW_TOM, LOW_TOM)):
        p.play(kit, 15 * 4 + 3 + i / 4, 0.5, drum, 84 + 4 * i)
    dholak(p, right, left, "D.gn .tDn  D.nn g.Dn", 15, step=0.25, force=96)
    dholak(p, right, left, "D.Dn D.Dn DnDn DDDD", 1, at=15, step=0.25, force=98)
    return p


def waltz():
    """Rain on the Sea Road: a love song in G with a flattened seventh (Khamaj), six to the bar."""
    p = Piece("minibus-2", "Rain on the Sea Road", 408, 6, 16, (6, 3, 36, 8))
    singer, flute = p.part("oboe", 108, 60, 56), p.part("flute", 104, 40, 70)
    strings, harmonium = p.part("violins", 102, 44), p.part("harmonica", 70, 80)
    mandolin, bass = p.part("strumstick", 94, 86, 40), p.part("electric bass", 100)
    right, left, shaker = p.part("drums", 100, 56), p.part("drums", 108, 70), p.part("kit", 74)
    vibes, kit = p.part("vibraphone", 80, 34), p.part("kit", 90)

    p.tune(flute, 0, """~D6:3 B5 A5 G5 | ~A5:3 G5:3 | ~E5:2 G5 A5 B5 C6 | ~B5:6""", 92)
    p.tune(singer, 4, """~G4:2 B4 ~D5:3 | E5:2 D5 ~B4:3 | ~C5:2 E5 G5 F5 E5 | ~D5:5 -
        | ~G5:2 F5 ~E5:3 | D5:2 E5 ~C5:3 | B4:2 D5 C5 B4 A4 | ~G4v:5 -""", 102)
    p.tune(strings, 7, "-:2 D5 E5 F5 G5", 86, legato=0.95)
    p.tune(strings, 11, "-:2 D5 G5 A5 B5", 88, legato=0.95)
    p.tune(strings, 12, """~D6:2 C6 B5:2 A5 | ~C6:2 B5 A5:2 G5 | F5 G5 A5 C6 B5 A5 | ~G5:3 A5 B5 C6""", 94,
           legato=0.95)
    p.tune(flute, 12, "-:6 | -:3 E6 D6 C6 | -:6 | -:6", 80)
    p.tune(strings, 4, "B4:6 | B4:6 | C5:6", 56)
    p.tune(strings, 8, "D5:6 | C5:6 | D5:3 C5:3", 58)
    chords = {"G": "G3 B3 D4 G4", "C": "G3 C4 E4 G4", "D": "F#3 A3 D4 F#4", "F": "F3 A3 C4 F4"}
    names = "G D C G  G G C D  F C D G  G C F D".split()
    p.pluck(mandolin, [chords[n] for n in names], "0 2 3 1 3 2", 78, 1.0, 1.4)
    roots = {"G": ("G2", "D2"), "C": ("C2", "G2"), "D": ("D2", "A2"), "F": ("F2", "C2")}
    for bar, name in enumerate(names):
        for i, note in enumerate(roots[name]):
            low = key(note)
            p.play(bass, bar * 6 + 3 * i, 2.5, low, 92 - 8 * i)
        for note in chords[name].split()[:3]:
            p.play(harmonium, bar * 6, 5.8, key(note) + 12, 56)
        p.play(vibes, bar * 6 + 5, 1, chords[name].split()[3], 58)
    dholak(p, right, left, "Dnn gtn", 15, step=1.0, force=98)
    dholak(p, right, left, "DnD DnDDDDDn", 1, at=15, step=0.5, force=98)
    p.drum(shaker, HAT, "x.ox.o", 48)
    p.drum(shaker, SNARE, "...x..", 52)
    # The beat of a dance, two to the bar.
    p.drum(kit, KICK, "x.....", 92)
    p.drum(kit, CLAP, "...x..", 74)
    p.drum(kit, OPEN_HAT, "..x..x", 44)
    p.play(right, 0, 1, LOW_BONGO, 40)
    return p


def through_the_speakers(sound):
    """What small speakers turned up too far leave of `sound`: little under 150 Hz or over 6 kHz, a
    honk about 1.3 kHz, and the peaks squashed."""
    spectrum = np.fft.rfft(sound)
    hz = np.maximum(np.fft.rfftfreq(len(sound), 1 / RATE), 1.0)
    gain = 1 / np.sqrt(1 + (150 / hz) ** 6) / np.sqrt(1 + (hz / 6000) ** 6)
    gain *= 1 + 0.9 * np.exp(-(np.log2(hz / 1300) / 0.7) ** 2)
    # The transform goes round as the song does, so its ends still meet.
    sound = np.fft.irfft(spectrum * gain, len(sound))
    sound = np.tanh(1.8 * sound / np.percentile(np.abs(sound), 99))
    return sound * 10 ** (-16 / 20) / np.sqrt(np.mean(sound ** 2))


def record(piece, render, path):
    with tempfile.TemporaryDirectory() as folder:
        midi, wav = Path(folder, "song.mid"), Path(folder, "song.wav")
        piece.write(midi)
        subprocess.run([render, wav, midi], check=True)
        with wave.open(str(wav)) as file:
            sound = np.frombuffer(file.readframes(file.getnframes()), np.int16).reshape(-1, 2)
        # The renderer plays it twice. The second time round has the first one's echo in it.
        length = round(piece.end * 60 / piece.pace * RATE)
        sound = through_the_speakers(sound[length:2 * length].mean(axis=1) / 32768)
        with wave.open(str(wav), "wb") as file:
            file.setparams((1, 2, RATE, 0, "NONE", ""))
            file.writeframes((np.clip(sound, -0.98, 0.98) * 32767).astype("<i2").tobytes())
        subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-i", wav, "-c:a", "libvorbis",
                        "-q:a", "2", path], check=True)
    print(f"{path}: {length / RATE:.1f} s")


if __name__ == "__main__":
    for number, song in enumerate((disco, waltz), 1):
        record(song(), sys.argv[1], Path(sys.argv[2], f"minibus_song_{number}.ogg"))
