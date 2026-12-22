"""Writes the music of the web page's loading screen, as a MIDI file and as the MP3 the page plays.

    cargo build --release -p timefly_score --example render
    python tools/music/compose_loading.py crates/timefly_score/data/loading.mid \\
        target/release/examples/render packaging/web/loading-music.mp3

The page needs a recording because the game's own instruments are still in the wasm it is fetching.
The MIDI file is the piece; without the last two arguments only that is written, from the standard
library. The recording also takes numpy, soundfile and ffmpeg.

It is the globe's waltz (compose.py) told three times over (owner, 2026-12-22):

    bars   0-7    animals, before anyone: duckbills call the tune (compose_clouds.py's `beasts`)
           8-19   the first people: a bone flute, a skin drum and stones, then a lyre
          18-19   the orchestra gathers under them
          20-51   the orchestra of today, in D minor and then F minor

The last bar's chord leads back to D minor, so that the orchestra's part goes round until the game
is ready: the page repeats the recording between the two times this script prints, which
packaging/web/loading-music.js holds.
"""
import subprocess
import sys
import tempfile

import compose as waltz
from compose_clouds import BLOCK, FRAME, FRAME_SHUT, SHAKE_DOWN, STICKS, TAIKO, Piece, key

BAR = 3
PEOPLE, GATHER, TODAY, SECOND, AGAIN = 8, 18, 20, 36, 52  # bars
TEMPI = ((0, 100), (4, 104), (7, 108), (8, 116), (12, 126), (16, 138), (18, 146), (19, 156),
         (TODAY, 166), (28, 170), (SECOND, 174), (44, 178), (50, 173), (51, 168), (AGAIN, 166))

# Who has each channel first, before the waltz's own players sit down at `GATHER`: program, level,
# pan and hall. The animals and the first people have the seats of those who come in last.
CALLER, ANSWER, BOOM, ROAR, SMALL, OTHER = (
    waltz.VIOLINS, waltz.VIOLAS, waltz.BASS, waltz.HORN, waltz.HARP, waltz.PIANO)
BONE, LOW_BONE, DRUMS, STONES, LYRE = 2, waltz.CLARINET, 9, waltz.CELLOS, waltz.FLUTE
EARLY = {
    CALLER: ("Duckbill", 58, 93, 42, 74), ANSWER: ("Another duckbill", 58, 75, 92, 74),
    BOOM: ("Something enormous", 116, 96, 62, 50), ROAR: ("Predator", 126, 82, 74, 78),
    SMALL: ("Small beasts", 123, 75, 94, 70), OTHER: ("Small beasts", 123, 68, 22, 70),
    BONE: ("Bone flute", 74, 100, 54, 92), LOW_BONE: ("Low bone flute", 77, 88, 40, 86),
    DRUMS: ("Skin drums", 117, 86, 64, 56), STONES: ("Stones", 117, 94, 90, 76),
    LYRE: ("Lyre", 15, 92, 76, 56),
}


def compose():
    p = Piece("loading", "While the World Loads", 120, BAR, AGAIN * 2 - TODAY, (3, 2, 24, 8))
    p.sections = [(0, "Animals"), (PEOPLE, "First people"), (TODAY, "Today"), (SECOND, "F minor"),
                  (AGAIN, "Today, again")]
    p.tempi = [(bar * BAR, bpm) for bar, bpm in TEMPI]
    p.channels = {**waltz.CHANNELS, **EARLY}
    p.events = {channel: [] for channel in p.channels}
    # The waltz's hands now write into this piece.
    waltz.S, waltz.rng = p, p.rng

    animals(p)
    first_people(p)
    gather(p)
    today(p)
    go_round(p)
    return p


def animals(p):
    p.tune(CALLER, 0, """~A3 D4 F4 | ~E4:3 | F4 E4 C#4 | ~D4:2 A3 | B3 D4 F4 | ~A4:2 G4
        | ~E4:2 C#4 | ~D4v:3""", 92)
    p.tune(ANSWER, 0, "D3:3 | ~A3:2 G3 | A3:3 | F3:2 E3 | ~D3:3 | ~D4:3 | A3:3 | ~A3v:3", 80)
    for bar, name in enumerate("D1 A1 A1 D1 G1 G1 A1 D1 D1 - D1 -".split()):
        if name != "-":
            fade = 1 if bar < PEOPLE else 0.6
            p.play(BOOM, bar * BAR, 3, name, 98 * fade)
            p.play(BOOM, bar * BAR + 2, 1, key(name) + (7 if key(name) < 32 else 0), 60 * fade)
    for beat, name, velocity in ((3.5, "A2", 80), (10, "D2", 94), (15.5, "D3", 74), (21, "D2", 104),
                                 (21.1, "A2", 76), (31, "D2", 52)):
        p.play(ROAR, beat, 3, name, velocity)
    p.drum(SMALL, key("A5"), "x..x.x x....x", 70, 0.5, bars=10)
    p.drum(OTHER, key("E5"), "..x.... .xx...", 62, 0.5, bars=11)
    p.drum(OTHER, key("D5"), "......x...........", 58, 0.5, bars=8)


def first_people(p):
    # The same tune on the few notes a bone flute has.
    p.tune(BONE, PEOPLE - 1, """-:1 ~A5:2 | ~A4 D5 F5 | ~G5:3 | F5 D5 C5 | ~D5:2 A4 | C5 D5 F5
        | ~A5:2 G5 | F5:1.5 G5:1.5 | ~D5v:2.5 -:.5 | ~A5:2 C6 | ~G5:2 F5 | G5:1.5 A5:1.5 | ~A5:3""",
           90)
    p.tune(LOW_BONE, PEOPLE + 4, """~A4:3 | ~F4:2 E4 | D4:3 | ~A4:3 | ~F4:3 | ~E4:2 D4
        | D4:1.5 F4:1.5 | ~E4:3""", 78)
    p.drum(DRUMS, FRAME, "X..x.x X.x..x", 92, 0.5, at=PEOPLE, bars=12)
    p.drum(DRUMS, FRAME_SHUT, "..x... ....x.", 62, 0.5, at=PEOPLE, bars=12)
    p.drum(DRUMS, TAIKO, "X..... ......", 84, 0.5, at=PEOPLE + 4, bars=8)
    p.drum(STONES, STICKS, "x.xx.x x.x.xx", 56, 0.5, at=PEOPLE, bars=10)
    p.drum(STONES, BLOCK, "...x..", 46, 0.5, at=PEOPLE, bars=10)
    p.drum(DRUMS, SHAKE_DOWN, ".x.x.x", 42, 0.5, at=PEOPLE + 4, bars=8)
    lyre = ("D4 A4 D5 F5", "D4 A4 D5 F5", "Bb3 F4 Bb4 D5", "D4 A4 D5 F5",
            "F4 A4 C5 F5", "C4 G4 C5 E5", "G3 D4 G4 Bb4", "A3 E4 A4 D5")
    p.pluck(LYRE, lyre, "0 2 1 3 2 1", 74, 0.5, 1.5, at=PEOPLE + 4)


def sit_down(p):
    """The waltz's players take their channels over, just before they are heard."""
    for channel in EARLY.keys() & waltz.CHANNELS.keys():
        _, program, level, pan, hall = waltz.CHANNELS[channel]
        # The flute, clarinet and cellos have nothing to play until the first people have done.
        bar = TODAY if channel in (LYRE, LOW_BONE) else GATHER
        tick = round((bar * BAR - 0.1) * 480)
        p.events[channel] += [(tick, 1, bytes([0xC0 | channel, program]))] + [
            (tick, 1, bytes([0xB0 | channel, n, v])) for n, v in ((7, level), (10, pan), (91, hall))]
        p.bend(channel, bar * BAR - 0.1, 0)


def gather(p):
    sit_down(p)
    chords = [waltz.tones(3, 0), [key(n) for n in "A2 E3 G3 C#4 E4 A4".split()]]
    waltz.pulse(GATHER, chords, 40, 78)
    waltz.held(waltz.TREMOLO, GATHER, chords, (3, 4), 70)
    waltz.bass(GATHER, chords, 64, 80)
    waltz.roll(TODAY - 1, 1, "A2", 26, 82)
    waltz.sweep((TODAY - 1) * BAR, 3, 45, 88, {2, 4, 5, 7, 9, 1}, 58)


def today(p):
    w, one = waltz, [waltz.tones(i, 0) for i in range(16)]
    w.line(w.FLUTE, TODAY, w.TUNE, 106, legato=0.03)
    w.line(w.CLARINET, TODAY, w.TUNE, 92, shift=-12, legato=0.03)
    w.line(w.VIOLINS, TODAY, w.TUNE, 100, shift=-12, legato=0.1)
    w.line(w.HORN, TODAY + 4, w.AGAINST[4:], 78)
    w.whirl(w.PIANO, TODAY, one, 68, 72)
    w.pulse(TODAY, one, 64, 70)
    w.bass(TODAY, one, 86, 88, drum=2)
    w.held(w.CELLOS, TODAY, one, (1,), 74)
    w.held(w.VIOLAS, TODAY, one, (2, 3), 70)
    w.whirl(w.HARP, TODAY + 4, one[4:], 46, 56, step=0.25, shape=w.SPIRAL, length=0.5)
    w.sweep((SECOND - 1) * BAR, 3, 52, 88, w.scale_of(one[15]), 54)

    # F minor, everyone. Its last chord is the way back to D minor, under the same tune.
    two = [w.tones(i, 3) for i in range(16)]
    two[15] = [key(n) for n in "A2 E3 G3 C#4 G4 Bb4".split()]
    w.line(w.VIOLINS, SECOND, w.TUNE, 104, shift=3, legato=0.1)
    w.line(w.VIOLINS, SECOND, w.TUNE, 88, shift=-9, legato=0.1)
    w.line(w.FLUTE, SECOND, w.TUNE, 80, shift=3, legato=0.03)
    w.line(w.HORN, SECOND, w.AGAINST, 88, shift=3)
    w.line(w.CELLOS, SECOND, w.AGAINST, 76, shift=-9, legato=0.1)
    w.held(w.TREMOLO, SECOND, two, (3, 4), 70)
    w.held(w.VIOLAS, SECOND, two, (2, 3), 70)
    w.whirl(w.PIANO, SECOND, two, 64, 74)
    w.whirl(w.HARP, SECOND, two, 48, 58, step=0.25, shape=w.SPIRAL, length=0.5)
    w.pulse(SECOND, two, 64, 76)
    w.bass(SECOND, two, 84, 92, drum=1)
    w.roll(AGAIN - 2, 2, w.fold(key("A2"), 41), 30, 82)
    w.sweep((AGAIN - 1) * BAR, 3, 49, 88, w.scale_of(two[15]), 56)

    for channel in (w.VIOLINS, w.VIOLAS, w.CELLOS, w.BASS, w.TREMOLO, w.HORN, w.FLUTE, w.CLARINET):
        p.swell(channel, [
            (TODAY - 0.03, 106), (24, 102), (28, 108), (34, 114), (SECOND, 104), (42, 114), (47, 108),
            (50, 124), (AGAIN - 0.1, 106)])
    for channel in (w.TREMOLO, w.BASS):
        p.swell(channel, [(GATHER, 60), (TODAY - 0.05, 106)])
    waltz.TEMPI = TEMPI
    w.crash(TODAY, 72)
    w.crash(SECOND, 84)


def go_round(p):
    """Writes the orchestra's part out again, so that the recording runs over its own repeat."""
    start, end = (bar * BAR * 480 - 24 for bar in (TODAY, AGAIN))
    for events in p.events.values():
        events += [(tick + end - start, order, message) for tick, order, message in events
                   if start <= tick < end]


def seconds_at(bar):
    """When `bar` comes."""
    s, turns = 0.0, [*TEMPI, (1e9, 0)]
    for (b0, bpm), (b1, _) in zip(turns, turns[1:]):
        s += max(0.0, min(bar, b1) - b0) * BAR * 60 / bpm
    return s


def record(midi, render, path):
    """Plays the piece into an MP3, whose orchestra's part ends as it began."""
    import numpy as np
    import soundfile as sf
    with tempfile.TemporaryDirectory() as folder:
        wav = f"{folder}/loading.wav"
        subprocess.run([render, wav, midi], check=True)
        sound, rate = sf.read(wav)
        # The repeat is joined a few seconds in, when the bars before it have died away. The last
        # second runs into the first time round, and a little is left over: some browsers keep the
        # silence an MP3 begins with, which puts both times out by the same few hundredths.
        lead, blend, spare = 3.0, rate, rate // 4
        start, end = (seconds_at(bar) + lead for bar in (TODAY, AGAIN))
        a, b = round(start * rate), round(end * rate)
        sound = sound[:b + spare]
        fade = np.minimum(1, np.arange(blend + spare) / blend)[:, None]
        first = sound[a - blend:a + spare]
        sound[b - blend:] = sound[b - blend:] * (1 - fade) + first * fade
        sf.write(wav, sound, rate, subtype="PCM_16")
        subprocess.run(["ffmpeg", "-v", "error", "-y", "-i", wav, "-map_metadata", "-1", "-c:a",
                        "libmp3lame", "-b:a", "80k", path], check=True)
    print(f"goes round from {a / rate:.4f} s to {b / rate:.4f} s")


if __name__ == "__main__":
    compose().write(sys.argv[1])
    if len(sys.argv) > 2:
        record(*sys.argv[1:4])
