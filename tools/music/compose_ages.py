"""Writes the pieces that play over the globe in the last hundred thousand years, as MIDI files: one
for each stretch of years, longer stretches the further back they are.

    python tools/music/compose_ages.py crates/timefly_score/data/ages

Each lasts about half a minute and goes round until the time slider moves on (owner, 2026-12-22).
The tunes are new; what is an age's own is its dances, its harmony and its instruments. Before 1700
they mix several parts of the world; after that they follow the popular music that travelled most
widely. `AGES` in `crates/timefly/src/audio/age_music.rs` says which years each is for.

The tunes are written as in compose_clouds.py. Swung music counts twelve units a bar, so that a pair
of quavers is two units and one.
"""
import os
import sys

from compose_clouds import (BELL_HIGH, BELL_LOW, BLOCK, BONGO, CONGA, DARBUKA_SOFT, DUM,
                            FINGER_CYMBAL, FRAME, FRAME_SHUT, GONG, GREAT_GONG, JINGLE, KA,
                            LOG_HIGH, LOG_LOW, LOW_BONGO, PLAYERS, QUINTO, RATTLE_DOWN, RATTLE_UP,
                            SHAKE_DOWN, SHAKE_UP, SMALL_BELL, SMALL_FRAME, SMALL_SHUT, STICKS, TAIKO,
                            TAMBOURINE, TEK, TUMBA, Piece, key, strum)

PLAYERS.update({
    "piano": (0, 92, 58, 44), "harpsichord": (6, 86, 74, 46), "upright piano": (3, 96, 58, 34),
    "oboe": (68, 90, 50, 62), "trumpet": (56, 92, 46, 56), "muted trumpet": (59, 88, 50, 56),
    "trombone": (57, 90, 82, 56), "tuba": (61, 98, 68, 40), "saxophone": (66, 90, 78, 48),
    "fm piano": (5, 86, 70, 56), "clavinet": (7, 82, 88, 30), "electric bass": (33, 100, 64, 18),
    "guitar": (27, 84, 38, 36), "organ": (16, 74, 84, 48), "pad": (89, 74, 64, 74),
    "lead": (81, 80, 58, 58), "synth bass": (38, 96, 64, 12), "synth pluck": (88, 82, 44, 60),
    "log drum": (115, 104, 64, 26), "kit": (118, 96, 64, 26), "violins": (48, 92, 40, 66),
    "violas": (41, 84, 78, 62), "timpani": (47, 96, 66, 60), "orchestra cymbal": (119, 70, 60, 70),
})
# The drum kit's keys, and the drum machine's (build_instruments.py).
BASS_DRUM, KICK, CROSS_STICK, SNARE, FIELD_SNARE, CLAP = 35, 36, 37, 38, 39, 40
HAT, HAT_FOOT, LOW_TOM, OPEN_HAT, HIGH_TOM, CRASH, RIDE = 42, 44, 45, 46, 48, 49, 51
COWBELL, TRIANGLE = 56, 81
DEEP_KICK, HOUSE_KICK, SNAP, GATED, MACHINE_CLAP, TICK, TISH, RIM = 60, 61, 62, 63, 64, 65, 66, 67

HARD = {"X": 0, "x": -14, "o": -28}

PIECES = []


def piece(write):
    PIECES.append(write)
    return write


def chop(p, channel, chords, pattern, velocity, step=1.0, length=0.8, at=0):
    """Each bar's chord struck whole wherever `pattern` has a stroke; the pattern runs on from bar
    to bar."""
    pattern = pattern.replace(" ", "")
    steps = round(p.bar / step)
    for i, chord in enumerate(chords):
        for j in range(steps):
            if (hit := pattern[(i * steps + j) % len(pattern)]) != ".":
                for n in chord.split():
                    p.play(channel, (at + i) * p.bar + j * step, length, n, velocity + HARD[hit])


def riff(p, channel, roots, shape, velocity, step=1.0, length=0.9, at=0):
    """One figure over each bar's root: its notes in semitones above the root, `-` resting."""
    shape = shape.split()
    for i, root in enumerate(roots):
        for j, s in enumerate(shape):
            if s != "-":
                p.play(channel, (at + i) * p.bar + j * step, length, key(root) + int(s),
                       velocity + (8 if j == 0 else 0))


def hold(p, channel, chords, velocity, bars=1, at=0):
    """Chords held for `bars` bars each."""
    for i, chord in enumerate(chords):
        for n in chord.split():
            p.play(channel, (at + i * bars) * p.bar, bars * p.bar * 0.98, n, velocity)


# --- before 1700, longer and longer ages ----------------------------------------------------------

@piece
def stone():
    """100,000 to 5,000 years ago: a bone flute calls, another answers from across the valley, and
    stones, skins and hollow logs keep the step."""
    p = Piece("stone", "Fires on the Plain", 96, 4, 12, louder=0.0)
    near, far = p.part("recorder", 96, 50, 92), p.part("low recorder", 88, 92, 110)
    drums, stones, logs = p.part("drums", 98, 64, 60), p.part("drums", 108, 92, 78), p.part("drums", 84, 34, 60)
    p.tune(near, 0, """~E5:2 G5 ~A5 | ~B5:3 A5 | G5 E5 G5 ~A5 | ~E5v:3 - | -:4 | -:2 G5 A5
        | ~B5:2 D6 B5 | A5 G5 ~E5:2 | G5 A5 B5 ~D6 | ~B5:2 A5 G5 | A5:.5 G5:.5 ~E5:3
        | ~D5:1.5 ~E5v:2.5""", 88)
    p.tune(far, 3, """-:2 ~E4:2 | G4:1 A4 ~B4:2 | ~A4:2 -:2 | ~E4:4 | ~D4:2 ~E4:2 | ~E4:3 G4
        | ~G4:2 E4:2 | ~E4:4 | ~A3:2 ~B3:2""", 82)
    p.drum(drums, FRAME, "X..x.x.. X..x.xx.", 88, 0.5)
    p.drum(drums, FRAME_SHUT, "......x. ..x...x.", 60, 0.5)
    p.drum(drums, TAIKO, "X.......", 78, 0.5, at=4)
    p.drum(stones, STICKS, "x.x..x.x x.x.xx.x", 50, 0.5)
    p.drum(stones, BLOCK, "...x....", 42, 0.5)
    p.drum(logs, LOG_LOW, "x..x..x.", 62, 0.5, at=4)
    p.drum(logs, LOG_HIGH, "..x..x.x .xx..x.x", 54, 0.5, at=4)
    p.drum(drums, SHAKE_DOWN, "..x...x.", 40, 0.5, at=2)
    return p


@piece
def bronze():
    """3000 to 500 BCE: a palace procession: great lyres going round, a pair of reed pipes, one of
    them a drone, horns from the wall, frame drums and rattles."""
    p = Piece("bronze", "The Lyres of the City", 216, 8, 14, louder=0.5)
    lyre, deep = p.part("harp", 104, 74), p.part("strumstick", 84, 40)
    pipe, drone = p.part("oboe", 88, 50), p.part("oboe", 58, 88)
    horns, drums, small = p.part("horn", 90, 40), p.part("drums", 100), p.part("drums", 78, 90)
    e, d, a, b = "E3 B3 E4 G4 B4", "D3 A3 D4 G4 A4", "A2 E3 A3 C4 E4", "B2 D3 B3 D4 G4"
    chords = [e, e, d, e, e, d, a, e, a, e, d, b, e, e]
    p.pluck(lyre, chords, "0 2 3 1 4 3 2 1", 84, length=2.2)
    p.pluck(deep, ["E3 B3", "E3 B3", "D3 A3", "E3 B3", "E3 B3", "D3 A3", "A3 E3", "E3 B3", "A3 E3",
                   "E3 B3", "D3 A3", "D3 A3", "E3 B3", "E3 B3"], "0 - - 0 1 - 0 -", 72, length=1.8)
    p.tune(pipe, 1, """-:4 B4 C5 D5 E5 | ^F5:2 E5 D5 ^E5:2 D5 C5 | B4:3 C5 ~B4:4
        | E5:2 F5 G5 ^F5:2 E5 D5 | F5:2 E5 D5 C5:2 D5 A4 | C5 B4 A4 C5 ^B4:2 A4 G4 | ~E4:1 G4 B4:6
        | ^A5:3 G5 F5:2 E5:2 | ^G5:3 F5 E5:2 B4:2 | F5 E5 D5 F5 E5 D5 C5 A4 | B4:2 D5:2 C5:2 G4:2
        | ~E4:2 G4 A4 B4 C5 D5 B4 | ~E5v:6 -:2""", 86)
    for bar in range(2, 14, 4):
        p.play(drone, bar * 8, 31, "E4", 64)
    p.tune(horns, 0, "~E3:3 B3 ~B3:4", 88)
    p.tune(horns, 7, "~B3:3 E4 ~E4:4 | ~A3:6 -:2", 80)
    p.tune(horns, 12, "~E3:3 B3 ~E4:4 | B3:4 ~E3v:4", 88)
    p.drum(drums, FRAME, "X..x..x.", 90)
    p.drum(drums, TAIKO, "X....... x...x...", 74)
    p.drum(small, SMALL_FRAME, "..x.x..x", 60)
    p.drum(small, SMALL_SHUT, ".o.o.oo.", 50)
    p.drum(small, JINGLE, "x...x...", 40, at=4)
    return p


@piece
def classical_world():
    """500 BCE to 500 CE: a round dance in seven for the double pipes, a lyre and a silk-strung
    zither from the road's other end, and hand drums."""
    p = Piece("classical_world", "Seven Steps to the Harbour", 252, 7, 16, (7, 3, 36, 8), louder=1.0)
    pipe, second = p.part("oboe", 92, 48), p.part("oboe", 72, 72)
    lyre, zither = p.part("psaltery", 88, 84), p.part("zither", 88, 36)
    bass, drums, bells = p.part("plucked bass", 88), p.part("drums", 96), p.part("gongs", 76, 90)
    a = """A4:3 D5:2 E5:2 | F5:2 E5 D5:2 C5:2 | D5:3 E5:2 C5:2 | ~A4:5 G4:2
        | A4:3 D5:2 E5:2 | F5:2 G5 A5:2 F5:2 | E5:2 D5 C5:2 E5:2 | ~D5:7"""
    b = """A5:3 G5:2 F5:2 | G5:2 F5 E5:2 C5:2 | F5:3 E5:2 D5:2 | ~E5:5 A4:2
        | A5:2 Bb5 A5:2 G5:2 | F5:2 E5 D5:2 F5:2 | E5 D5 C5 E5:2 C5:2 | ~D5:5 -:2"""
    p.tune(pipe, 0, a, 88)
    p.tune(pipe, 8, b, 90)
    p.tune(second, 8, """D5:3 -:4 | C5:3 -:4 | D5:7 | A4:7 | D5:3 -:4 | D5:7 | A4:7 | D5:5 -:2""", 76)
    p.tune(zither, 8, """D4 A4 D5 F5 D5 A4 F4 | C4 G4 C5 E5 C5 G4 E4 | D4 A4 D5 F5 D5 A4 F4
        | A3 E4 A4 C5 A4 E4 C4 | D4 A4 D5 F5 A5 F5 D5 | Bb3 F4 Bb4 D5 F5 D5 Bb4
        | A3 E4 A4 C5 E5 C5 A4 | D4 A4 D5 A4 F4 D4 A3""", 74, legato=2.0)
    p.tune(zither, 0, """D4:3 A4:2 D5:2 | F4:3 C5:2 A4:2 | D4:3 A4:2 C5:2 | A3:3 E4:2 A4:2
        | D4:3 A4:2 D5:2 | Bb3:3 F4:2 Bb4:2 | A3:3 E4:2 C5:2 | D4:3 A4:2 D5:2""", 72, legato=2.0)
    p.pluck(lyre, ["D5 F5 A5", "C5 F5 A5", "D5 F5 A5", "C5 E5 A5", "D5 F5 A5", "D5 F5 Bb5",
                   "C5 E5 A5", "D5 F5 A5", "D5 F5 A5", "C5 E5 G5", "D5 F5 A5", "C5 E5 A5",
                   "D5 F5 A5", "D5 F5 Bb5", "C5 E5 A5", "D5 F5 A5"], "- 1 2 - 1 - 2", 58)
    p.pluck(bass, ["D2 A2", "F2 C3", "D2 A2", "A2 E2", "D2 A2", "Bb2 F2", "A2 E2", "D2 A2",
                   "D2 A2", "C3 G2", "D2 A2", "A2 E2", "D2 A2", "Bb2 F2", "A2 E2", "D2 A2"],
            "0 - - 1 - 0 -", 82, length=1.8)
    p.drum(drums, FRAME, "X..x.x.", 88)
    p.drum(drums, SMALL_FRAME, "..o.x.x", 60)
    p.drum(drums, TAMBOURINE, "x..x.x.", 44, at=8)
    p.drum(drums, RATTLE_DOWN, "x.xx.x.", 36)
    p.drum(bells, FINGER_CYMBAL, "x......", 52)
    return p


@piece
def caravans():
    """500 to 1199: a flute over a plucked lute on the desert road, a zither of the court at its
    end, a fiddle between them, goblet drums and a gong."""
    p = Piece("caravans", "Letters by Camel", 208, 8, 12, louder=0.5)
    flute, zither = p.part("recorder", 94, 50, 88), p.part("zither", 98, 82)
    lute, fiddle, low = p.part("strumstick", 90, 36), p.part("fiddle", 76, 92, 74), p.part("cellos", 72)
    drums, gongs = p.part("drums", 96), p.part("gongs", 78, 70)
    p.tune(flute, 0, """~A4:3 B4 ^C5:2 D5 E5 | ~E5:3 D5 C5 B4 A4:2 | G4:2 A4 B4 ^D5:2 C5 B4 | ~A4:6 -:2
        | -:8 | -:4 ~E5:2 G5 E5 | -:8 | -:4 ~B4:2 D5 E5
        | ~A5:3 G5 ^E5:2 D5 E5 | ^G5:2 E5 D5 ~B4:2 A4 B4 | C5 D5 E5 D5 C5 B4 A4 G4 | ~A4:5 -:3""", 88)
    p.tune(zither, 4, """A4 E5 A5 G5 E5:2 D5 E5 | G5 E5 D5 B4 A4:4 | D5 E5 G5 E5 D5 B4 A4 B4
        | E5 D5 B4 A4 G4:4 | A3 E4 A4 E4 C5 A4 E4 C4 | G3 D4 G4 D4 B4 G4 D4 B3
        | F3 C4 F4 C4 A4 F4 C4 A3 | A3 E4 A4 E4 A4 E4 A3 E3""", 82, legato=2.2)
    p.tune(fiddle, 4, """~E4:8 | ~D4:4 ~E4:4 | ~D4:8 | ~B3:4 ~D4:4 | ~A4:4 C5:4 | ~B4:4 G4:4
        | ~A4:4 F4:4 | ~E4:7 -""", 72)
    p.pluck(lute, ["A3 E4 A4", "A3 E4 A4", "G3 D4 G4", "A3 E4 A4", "A3 E4 A4", "G3 D4 G4",
                   "D3 A3 D4", "G3 D4 G4", "A3 E4 A4", "G3 D4 G4", "F3 C4 F4", "A3 E4 A4"],
            "0 2 1 2 0 1 2 1", 74, length=1.3)
    hold(p, low, ["A2 E3", "G2 D3", "D3 A2", "A2 E3"], 56, 2)
    hold(p, low, ["A2 E3", "G2 D3", "F2 C3", "A2 E3"], 56, at=8)
    p.drum(drums, DUM, "X..X..x.", 92)
    p.drum(drums, TEK, "..x..x.x", 72)
    p.drum(drums, KA, ".o..o... .o..o.oo", 52)
    p.drum(drums, JINGLE, "x...x...", 38)
    p.drum(drums, DARBUKA_SOFT, ".......o", 50)
    p.drum(gongs, GONG, "x" + "." * 31, 66)
    p.drum(gongs, FINGER_CYMBAL, "....x...", 48)
    return p


@piece
def medieval():
    """1200 to 1549: an estampie: each strain twice, with an open ending and a closed one, for
    fiddle, psaltery and recorder over a drone, and a tabor."""
    p = Piece("medieval", "The Market Cross", 392, 6, 32, (6, 3, 36, 8))
    fiddle, pipe = p.part("fiddle", 92, 48), p.part("recorder", 90, 80)
    harp, drone, drums = p.part("psaltery", 88, 90), p.part("fiddle", 62, 34), p.part("drums", 98)
    one = "D5:2 E5 F5:2 D5 | E5:2 C5 D5:2 A4 | D5 E5 F5 G5:2 E5 | "
    two = "A5:2 G5 F5:2 E5 | G5:2 F5 E5:2 C5 | F5 E5 D5 E5:2 C5 | "
    opened, closed = "F5:2 D5 E5:3 | ", "E5:2 C5 D5:3 | "
    strain = one + opened + one + closed + two + opened + two + closed
    p.tune(fiddle, 0, strain.rstrip("| "), 86)
    p.tune(fiddle, 16, strain.rstrip("| "), 90)
    p.tune(pipe, 8, (two + opened + two + closed).rstrip("| "), 80)
    p.tune(pipe, 16, """A5:3 A5:3 | G5:3 F5:3 | A5:3 B5:3 | A5:3 G5:3 | A5:3 A5:3 | G5:3 F5:3
        | A5:3 B5:3 | C6:3 A5:3 | C6:2 B5 A5:2 G5 | B5:2 A5 G5:2 E5 | A5 G5 F5 G5:2 E5 | A5:2 F5 G5:3
        | C6:2 B5 A5:2 G5 | B5:2 A5 G5:2 E5 | A5 G5 F5 G5:2 E5 | G5:2 E5 D5:3""", 78)
    dm, c = "D5 A5 D6", "C5 G5 C6"
    p.pluck(harp, [dm, c, dm, c, dm, c, dm, dm] * 4, "0 - 1 2 - 1", 68, length=1.6)
    for bar in range(0, 32, 4):
        for n in ("D4", "A3"):
            p.play(drone, bar * 6, 23.5, n, 62)
    p.drum(drums, FRAME, "X..x.x", 84)
    p.drum(drums, SMALL_SHUT, "..x..x", 50, at=8)
    p.drum(drums, TAMBOURINE, "x..x..", 44, at=16)
    p.drum(drums, JINGLE, "..x.xx", 34, at=16)
    p.drum(drums, STICKS, "x.xx.x", 32, at=8, bars=8)
    return p


@piece
def renaissance():
    """1550 to 1699: a galliard, five steps and a leap, for a consort of recorders with a lute and
    a drum, in G minor with a bright last chord."""
    p = Piece("renaissance", "Five Steps and a Leap", 206, 6, 16, (6, 2, 24, 8), louder=1.0)
    top, alto = p.part("recorder", 98, 46), p.part("recorder", 76, 82)
    bass, viol = p.part("low recorder", 86, 64), p.part("cellos", 78, 74)
    lute, drums = p.part("harp", 98, 78, 40), p.part("drums", 94)
    a = "G4:1 Bb4 C5 D5:1.5 C5:.5 Bb4 | A4 Bb4 C5 D5:3 | Eb5 D5 C5 Bb4:1.5 A4:.5 G4 | {}"
    b = "D5 D5 D5 F5:1.5 Eb5:.5 D5 | C5 C5 C5 Eb5:1.5 D5:.5 C5 | Bb4 C5 D5 Eb5 D5 C5 | {}"
    p.tune(top, 0, " | ".join([a.format("F#4:2 G4 A4:3"), a.format("F#4:1.5 E4:.5 F#4 G4:3"),
                               b.format("D5:1.5 C5:.5 Bb4 A4:3"), b.format("A4:1.5 G4:.5 F#4 G4:3")]), 86)
    p.tune(alto, 0, """D4:3 F4:3 | F4:3 F4:3 | G4:3 F4:1.5 F4:.5 Eb4 | D4:3 D4:3
        | D4:3 F4:3 | F4:3 F4:3 | G4:3 F4:1.5 F4:.5 Eb4 | D4:3 D4:3
        | Bb4:3 Bb4:3 | A4:3 G4:3 | F4:3 G4:3 | Bb4:2 G4 F#4:3
        | Bb4:3 Bb4:3 | A4:3 G4:3 | F4:3 G4:3 | D4:3 D4:3""", 76)
    chords = ["G3 D4 G4 Bb4", "F3 C4 F4 A4", "Eb3 Bb3 Eb4 G4", "D3 A3 D4 F#4"] * 2
    chords += ["Bb2 F3 Bb3 D4", "F3 C4 F4 A4", "Bb2 F3 Bb3 D4", "D3 A3 D4 F#4",
               "Bb2 F3 Bb3 D4", "F3 C4 F4 A4", "Bb2 F3 G3 Eb4", "D3 A3 D4 F#4"]
    p.pluck(lute, chords, "0 1 2 - 3 2 0 - 1 3 2 1", 74, 0.5, 1.5)
    roots = [c.split()[0] for c in chords]
    for bar, root in enumerate(roots):
        last = bar in (7, 15)
        p.play(bass, bar * 6, 2.8, key(root) + (12 if key(root) < 53 else 0), 78)
        p.play(viol, bar * 6, 2.9, root, 70)
        p.play(bass, bar * 6 + 3, 2.8, key("G3") if last else key(root) + (12 if key(root) < 53 else 0), 72)
        p.play(viol, bar * 6 + 3, 2.9, "G2" if last else root, 68)
    p.drum(drums, SMALL_FRAME, "X.x.x.X..xx.", 74, 0.5)
    p.drum(drums, TAIKO, "x.....x.....", 56, 0.5)
    p.drum(drums, TAMBOURINE, "..x.x....x..", 42, 0.5, at=8)
    return p


@piece
def baroque():
    """The eighteenth century: a harpsichord that never stops, two violin parts chasing each other
    down a chain of fifths, an oboe above, and a walking bass."""
    p = Piece("baroque", "Clockwork and Candles", 212, 8, 14, louder=2.0)
    keys, left = p.part("harpsichord", 88, 72), p.part("harpsichord", 78, 60)
    first, second = p.part("violins", 94, 36), p.part("violins", 80, 92)
    oboe, bass, pulse = p.part("oboe", 82, 54), p.part("cellos", 94, 74), p.part("short strings", 78, 60)
    dm, gm, c, f, bb, em, a = ("D4 F4 A4 D5", "G4 Bb4 D5 G5", "E4 G4 C5 E5", "F4 A4 C5 F5",
                               "F4 Bb4 D5 F5", "G4 Bb4 E5 G5", "E4 A4 C#5 E5")
    chords = [dm, a, dm, a, dm, gm, c, f, bb, em, a, dm, gm, a]
    for i, chord in enumerate(chords):
        n = [key(k) for k in chord.split()]
        for j, s in enumerate((0, 2, 1, 2, 3, 2, 1, 2) * 2):
            p.play(keys, i * 8 + j * 0.5, 0.5, n[s], 70 + (12 if j % 8 == 0 else 0))
    p.tune(first, 0, """D5 A5 A5 G5:.5 F5:.5 G5 E5 F5 D5 | C#5 E5 E5 D5:.5 C#5:.5 D5 B4 C#5 A4
        | D5 A5 A5 G5:.5 F5:.5 G5 E5 F5 D5 | C#5:1.5 D5:.5 E5 F5:.5 G5:.5 A5:2 A4:2
        | F5:3 G5:.5 A5:.5 F5 E5 D5 C5 | Bb4:3 C5:.5 D5:.5 Bb4 A4 G4 F5 | E5:3 F5:.5 G5:.5 E5 D5 C5 Bb4
        | A4:3 Bb4:.5 C5:.5 A4 G4 F4 Eb5 | D5:3 E5:.5 F5:.5 D5 C5 Bb4 A4 | G4 Bb4 E5 G5 Bb5 A5 G5 F5
        | E5 A5 C#5 E5 A4 G5 F5 E5 | F5 D5 A5 F5 D6 A5 F5 D5 | Bb5 G5 D5 Bb5 G5 E5 C#5 Bb4
        | A4 C#5 E5 G5 F5 E5 D5 C#5""", 88, legato=0.9)
    p.tune(second, 4, """-:4 A5 G5 F5 E5 | D5:3 E5:.5 F5:.5 D5 C5 Bb4 A4 | -:4 G5 F5 E5 D5
        | C5:3 D5:.5 E5:.5 C5 Bb4 A4 G4 | -:4 F5 E5 D5 C5 | Bb4 D5 G4 Bb4 E4 F4 G4 A4
        | C#5 E5 A4 C#5 E4 E5 D5 C#5 | D5 A4 F5 D5 A5 F5 D5 A4 | D5 Bb4 G4 D5 E5 C#5 A4 G4
        | E4 A4 C#5 E5 D5 C#5 B4 A4""", 78, legato=0.9)
    p.tune(oboe, 4, """A5:6 G5:2 | Bb5:6 A5:2 | G5:6 F5:2 | A5:6 G5:2 | F5:6 E5:2 | G5:4 Bb5:4
        | A5:6 G5:2 | F5:4 A5:4 | Bb5:4 G5:4 | A5:7 -""", 78)
    p.tune(bass, 0, """D3 D3 F3 F3 E3 E3 D3 D3 | A2 A2 C#3 C#3 B2 B2 A2 A2 | D3 D3 F3 F3 E3 E3 D3 D3
        | A2 A2 B2 C#3 A2 G2 F2 E2 | D3 F3 A3 F3 D3 E3 F3 F#3 | G3 F3 Eb3 D3 G2 A2 Bb2 B2
        | C3 E3 G3 E3 C3 D3 E3 E3 | F3 Eb3 D3 C3 F2 G2 A2 A2 | Bb2 D3 F3 D3 Bb2 C3 D3 D3
        | E3 D3 C#3 Bb2 G2 A2 Bb2 G2 | A2 C#3 E3 C#3 A2 B2 C#3 A2 | D3 F3 A3 F3 D3 C3 Bb2 A2
        | G2 Bb2 D3 G2 Bb2 A2 G2 E2 | A2 A2 C#3 E3 A3 G3 F3 E3""", 82, legato=0.8)
    chop(p, left, ["D3 A3", "A2 E3", "D3 A3", "A2 E3", "D3 A3", "G2 D3", "C3 G3", "F2 C3", "Bb2 F3",
                   "E3 Bb3", "A2 E3", "D3 A3", "G2 D3", "A2 E3"], "X...x...", 66, length=2.5)
    chop(p, pulse, [" ".join(c.split()[:2]) for c in chords], ".x.x.x.x", 66, length=0.6, at=0)
    return p


# --- 1800 to today ----------------------------------------------------------------------------------

@piece
def storm():
    """1800 to 1829: a string quartet and a piano in C minor, all argument: four hammered notes,
    a hush, and off again."""
    p = Piece("storm", "Argument in C Minor", 296, 8, 18, louder=0.0)
    first, second = p.part("fiddle", 94, 42), p.part("violins", 82, 56)
    viola, cello = p.part("short strings", 92, 80), p.part("cellos", 96, 86)
    piano, low = p.part("piano", 98, 62), p.part("piano", 92, 58)
    cm, g7, fm, ab, eb, bb7, d7 = ("C4 Eb4 G4", "B3 D4 G4", "C4 F4 Ab4", "C4 Eb4 Ab4", "Bb3 Eb4 G4",
                                   "Bb3 D4 Ab4", "C4 F#4 A4")
    chords = [cm, cm, cm, g7, g7, g7, cm, cm, ab, ab, fm, fm, eb, bb7, eb, ab, d7, g7]
    chop(p, viola, chords[:8], "X.xxx.xx", 84, length=0.6)
    chop(p, viola, chords[8:16], ".x.x.x.x", 66, length=0.6, at=8)
    chop(p, viola, chords[16:], "XxXxXxXx", 88, length=0.6, at=16)
    p.tune(first, 0, """-:1 G5 G5 G5 Eb5:3 - | -:1 C5 Eb5 G5 C6:2 B5 C6 | D6:2 C6 B5 C6 G5 Eb5 C5
        | B4:2 D5 F5 Ab5:3 G5 | -:1 F5 F5 F5 D5:3 - | -:1 B4 D5 F5 Ab5:2 G5 F5 | Eb5 F5 G5 Eb5 C5 D5 Eb5 G5
        | C5:3 C6:3 -:2 | Eb5:3 F5 Eb5:2 C5:2 | Ab5:3 G5 F5:2 Eb5:2 | Ab5:3 Bb5 Ab5:2 F5:2
        | C6:3 Bb5 Ab5:2 F5:2 | G5:3 Ab5 G5:2 Bb5:2 | F5:3 G5 Ab5:2 D5:2 | Eb5 G5 Bb5 Eb6:3 D6 C6
        | C6 Bb5 Ab5 G5 F5 Eb5 D5 C5 | A5 F#5 D5 A5 C6 A5 F#5 D5 | G5 B5 D6 G5 F5 D5 B4 G4""", 92)
    p.tune(second, 8, """C5:8 | Eb5:4 C5:4 | F5:8 | Ab5:4 F5:4 | Bb4:8 | D5:4 Bb4:4 | G4:4 Bb4:4
        | Eb5:4 C5:4 | F#5:8 | D5:4 B4:4""", 74)
    p.tune(cello, 0, """C3:1 -:3 C3:1 G2 G2 G2 | C3:4 Eb3:4 | G3:2 F3 D3 Eb3:2 C3:2 | G2:4 B2:4
        | G2:1 -:3 G2:1 D3 D3 D3 | G2:4 B2:4 | C3:2 D3:2 Eb3:2 E3:2 | F3:1 F#3 G3 G2 C3:3 -
        | Ab2:6 G2:2 | F2:4 Ab2:4 | F2:6 G2:2 | Ab2:4 F2:4 | Eb3:6 D3:2 | Bb2:4 D3:4 | Eb3:4 G2:4
        | Ab2:4 F#2:4 | F#2 A2 D3 F#2 A2 D3 C3 A2 | G2 G2 B2 D3 G3 F3 D3 B2""", 86)
    for i, chord in enumerate(chords):
        n = [key(k) + 12 for k in chord.split()]
        if i in (1, 2, 5, 6, 16, 17) or 8 <= i < 16:
            shape = (0, 1, 2, 1) if i < 8 or i > 15 else (2, 1, 0, 1)
            for j in range(16):
                p.play(piano, i * 8 + j * 0.5, 0.6, n[shape[j % 4]] + (12 if j % 8 == 7 else 0),
                       (66 if 8 <= i < 16 else 78) + (10 if j % 8 == 0 else 0))
    p.tune(piano, 0, "-:1 G4+G5 G4+G5 G4+G5 Eb4+Eb5:3 -", 96)
    p.tune(piano, 4, "-:1 F4+F5 F4+F5 F4+F5 D4+D5:3 -", 96)
    p.tune(piano, 7, "-:4 C4+Eb4+G4:1 - C4+Eb4+G4:1 -", 88)
    for i, root in enumerate("C2 C2 C2 G1 G1 G1 C2 C2 Ab1 Ab1 F1 F1 Eb2 Bb1 Eb2 Ab1 F#1 G1".split()):
        p.play(low, i * 8, 2, root, 86)
        p.play(low, i * 8 + 4, 2, key(root) + 12, 74)
    return p


@piece
def drawing_room():
    """1830 to 1859: a waltz for a piano by candlelight, in A flat, that a flute and a cello join
    when the tune comes round."""
    p = Piece("drawing_room", "Gloves and Candlelight", 176, 3, 32, (3, 2, 24, 8), louder=1.5)
    right, left = p.part("piano", 106, 58), p.part("piano", 86, 66)
    flute, cello = p.part("flute", 80, 44), p.part("cellos", 80, 82)
    tune = """Eb5:2 C5 | Ab5:2 G5 | F5:.5 G5:.5 F5 Db5 | Bb4:3 | D5:2 Eb5 | Db5:2 Bb4
        | C5:.5 Db5:.5 C5 Bb4 | {} | {} C5 | Ab5:2 C6 | Bb5:.5 C6:.5 Bb5 Ab5 | F5:3
        | E5:1 F5 Ab5 | G5 F5 Db5 | C5:1.5 Bb4:.5 G4 | Ab4:2 Bb4"""
    p.tune(right, 0, tune.format("Ab4:1 C5 D5", "Eb5:2"), 90, legato=1.1)
    p.tune(right, 16, tune.format("Ab4:1 Bb4 D5", "Eb5:1 Ab5"), 94, legato=1.1)
    p.tune(right, 16, """C6:2 Ab5 | C6:2 Eb6 | Db6:2 Bb5 | G5:3 | Ab5:2 C6 | Bb5:2 G5 | Ab5:2 G5
        | Ab5:3 | C6:2 Ab5 | C6:2 Eb6 | Db6:2 C6 | Db6:3 | Db6:1 C6 Bb5 | Bb5 Ab5 F5 | Eb5:2 Db5
        | C5:2 Db5""", 72)
    p.tune(flute, 16, """-:3 | Ab5 C6 Eb6 | Db6:3 | -:1 Bb5 G5 | Ab5:3 | G5:3 | Ab5:2 Bb5 | C6:2 Bb5
        | C6:3 | Eb6:3 | Db6:3 | -:1 F5 Ab5 | Db6:3 | Bb5:3 | Eb6:2 Db6 | C6:2 Bb5""", 72)
    p.tune(cello, 16, """Ab3:3 | C4:3 | Bb3:3 | G3:3 | Ab3:3 | Db4:3 | Eb3:3 | Ab3:2 G3
        | Ab3:3 | C4:3 | Bb3:3 | Ab3:3 | Db3:3 | Db3:3 | Eb3:3 | Ab3:3""", 72)
    ab, bbm, eb, db, f7 = ("Ab1 Eb3 Ab3 C4", "Bb1 F3 Bb3 Db4", "Eb2 G3 Bb3 Db4", "Db2 F3 Ab3 Db4",
                           "F1 F3 A3 Eb4")
    turn = [ab, ab, bbm, eb, eb, eb, eb, ab, ab, f7, bbm, bbm, db, db, eb, ab]
    for bar, chord in enumerate(turn * 2):
        bass, *rest = chord.split()
        p.play(left, bar * 3, 2.6, bass, 78)
        for beat in (1, 2):
            for n in rest:
                p.play(left, bar * 3 + beat, 0.7, n, 54 if beat == 1 else 50)
    return p


@piece
def gaslight():
    """1860 to 1889: a galop for the opera's last act: violins flying, brass on the beat, a field
    drum, a triangle and a cymbal."""
    p = Piece("gaslight", "Last Omnibus Galop", 316, 4, 40, (2, 2, 24, 8), louder=-1.0)
    violins, flute = p.part("violins", 92, 40), p.part("flute", 90, 58)
    trumpet, horns = p.part("trumpet", 78, 50), p.part("horn", 100, 34)
    trombone, tuba = p.part("trombone", 82, 84), p.part("tuba", 92, 74)
    short, kit = p.part("short strings", 90, 72), p.part("kit", 100, 60, 50)
    a = """D5:.5 E5:.5 F#5 A5 A5 | B5:.5 A5:.5 F#5 D5:2 | E5:.5 F#5:.5 G5 B5 B5 | A5:.5 G5:.5 E5 C#5:2
        | D5:.5 E5:.5 F#5 A5 D6 | C#6:.5 B5:.5 A5 G5 E5 | {}"""
    first = a.format("F#5 A5 G5 E5 | D5:.5 C#5:.5 D5 A4:2")
    last = a.format("F#5 D5 E5 C#5 | D5 D5 D5 -")
    p.tune(violins, 0, first + " | " + last, 92, legato=0.8)
    p.tune(flute, 0, first + " | " + last, 82, up=0, legato=0.8)
    p.tune(trumpet, 16, """B4:1.5 B4:.5 B4 D5 | F#5:2 D5:2 | E5:1.5 E5:.5 G5 E5 | D5:2 B4:2
        | C#5:1.5 C#5:.5 C#5 E5 | A5:2 F#5:2 | E5 G5 F#5 E5 | A4 B4 C#5 E5""", 92, legato=0.8)
    p.tune(trombone, 16, """B3:2 F#3:2 | B3:2 D4:2 | E3:2 B3:2 | E3:2 G3:2 | A3:2 E3:2 | D3:2 F#3:2
        | G3 E3 D3 C#3 | A3:2 G3:2""", 88, legato=0.8)
    p.tune(violins, 24, first + " | " + last, 96, legato=0.8)
    p.tune(violins, 24, first + " | " + last, 82, up=-12, legato=0.8)
    p.tune(flute, 24, first + " | " + last, 84, legato=0.8)
    p.tune(trumpet, 24, """A4:1 A4 A4 A4 | B4:2 A4:2 | B4:1 B4 B4 B4 | A4:2 G4:2 | A4:1 A4 A4 F#5
        | E5:2 G5:2 | F#5:2 E5:2 | F#5:2 E5:2 | D5:1 A4 D5 F#5 | F#5:2 D5:2 | D5:1 B4 D5 G5
        | E5:2 C#5:2 | D5:1 A4 D5 F#5 | A5:2 G5:2 | F#5:1 D5 E5 C#5 | D5 D5 D5 -""", 84, legato=0.8)
    d, g, a7, bm, em = "A3 D4 F#4", "B3 D4 G4", "A3 C#4 G4", "B3 D4 F#4", "B3 E4 G4"
    part = [d, d, g, a7, d, a7, d, a7, d, d, g, a7, d, a7, a7, d]
    chords = part + [bm, bm, em, em, a7, d, a7, a7] + part
    roots = {d: "D2 A1", g: "G1 D2", a7: "A1 E2", bm: "B1 F#2", em: "E2 B1"}
    chop(p, short, chords, ".x.x", 80, length=0.5)
    chop(p, horns, chords, ".x.x", 60, length=0.5)
    p.pluck(tuba, [roots[c] for c in chords], "0 - 1 -", 88, length=0.9)
    p.drum(kit, BASS_DRUM, "X.x.", 62)
    p.drum(kit, FIELD_SNARE, "x.xx x.xx xxxx x.x.", 44, 0.5)
    p.drum(kit, TRIANGLE, ".x.x", 34, at=0, bars=16)
    p.drum(kit, CRASH, "x" + "." * 15, 56, at=16)
    p.drum(kit, CRASH, "x...", 48, at=36, bars=3)
    return p


@piece
def ragtime():
    """1890 to 1913: a rag on a saloon's upright piano, its right hand always a little ahead of its
    left, and a street band's clarinet and tuba joining at the second strain."""
    p = Piece("ragtime", "Nickel Theatre Rag", 392, 8, 24, (2, 2, 24, 8), louder=1.0)
    right, left = p.part("upright piano", 104, 66), p.part("upright piano", 90, 50)
    reed, tuba, kit = p.part("clarinet", 80, 88), p.part("tuba", 86, 40), p.part("kit", 96, 76)
    a = """- E5 C5 E5:2 G5 E5:2 | - D5 B4 D5:2 F5 D5:2 | - C5+E5 G4 C5+E5:2 A5 G5 E5
        | D5 E5 D5 B4:2 G4:3"""
    p.tune(right, 0, f"""{a} | - E5 C5 E5:2 G5 E5:2 | - F5 D5 F5:2 A5 F5:2
        | G5 E5 C5 A5:2 F#5 D5 C5 | B4 D5 G5 F5:2 D5:3 | {a}
        | C5 E5 G5 Bb5:2 G5 E5 C5 | A5 F5 C5 A5:2 Ab5 F5 D5 | G5 E5 C5 D5:2 B4 D5:2
        | C5:2 G5+E5:2 C5+C6:2 -:2""", 90, legato=0.9)
    p.tune(right, 16, """C5+C6 A5 F5 C5+C6:2 A5 F5:2 | C5+C6 G5 E5 C5+C6:2 G5 E5:2
        | Bb4+Bb5 G5 E5 Bb4+Bb5:2 G5 E5:2 | A4+A5 F5 C5 A4+A5:2 F5:3
        | C5+C6 A5 F5 C5+C6:2 D6 C6 A5 | B5 G5 D5 B5:2 A5 G5 F5 | E5 G5 C6 A5:2 F#5 A5 C6
        | B5 G5 F5 D5:2 B4 G4 B4""", 90, legato=0.9)
    p.tune(reed, 16, """A5:4 F5 G5 A5:2 | G5:4 E5 F5 G5:2 | E5:4 C5 D5 E5:2 | F5:2 A5:2 C6:4
        | A5:4 F5 G5 A5:2 | D5:4 G5 F5 D5:2 | C5:2 E5:2 D5:2 F#5:2 | G5:4 F5:2 D5:2""", 74)
    c, g7, d7, f, c7, fm = ("E3 G3 C4", "F3 G3 B3", "F#3 A3 C4", "F3 A3 C4", "E3 Bb3 C4", "F3 Ab3 C4")
    low = {c: "C2 G2", g7: "G2 D2", d7: "D2 A2", f: "F2 C2", c7: "C2 E2", fm: "F2 Ab2"}
    bars = [(c, c), (g7, g7), (c, c), (g7, g7), (c, c), (f, f), (c, d7), (g7, g7),
            (c, c), (g7, g7), (c, c), (g7, g7), (c7, c7), (f, fm), (c, g7), (c, c),
            (f, f), (c, c), (c7, c7), (f, f), (f, f), (g7, g7), (c, d7), (g7, g7)]
    for i, pair in enumerate(bars):
        for h, chord in enumerate(pair):
            at, bass = i * 8 + h * 4, low[chord].split()[h if pair[0] == pair[1] else 0]
            p.play(left, at, 1.6, bass, 80)
            p.play(left, at, 1.6, key(bass) + 12, 66)
            for n in chord.split():
                p.play(left, at + 2, 1.2, n, 64)
            if i >= 16:
                p.play(tuba, at, 1.8, key(bass) if key(bass) > 33 else key(bass) + 12, 80)
    p.drum(kit, FIELD_SNARE, "..x...xo", 40, at=16)
    p.drum(kit, BASS_DRUM, "x...x...", 50, at=16)
    p.drum(kit, HAT_FOOT, "..x...x.", 30, at=16)
    return p


@piece
def hot_jazz():
    """1914 to 1929: a small band on a riverboat: the cornet's tune, a clarinet running rings round
    it, a trombone sliding underneath, banjo, tuba and wood blocks, all for the Charleston."""
    p = Piece("hot_jazz", "Raccoon Coat Strut", 624, 12, 24, louder=-1.5)
    horn, reed, slide = p.part("trumpet", 84, 56), p.part("clarinet", 112, 34), p.part("trombone", 88, 92)
    banjo, piano = p.part("strumstick", 90, 82), p.part("upright piano", 96, 44)
    tuba, kit, wood = p.part("tuba", 96, 66), p.part("kit", 100, 60), p.part("drums", 100, 90)
    p.tune(horn, 0, """-:3 F4:2 G4 Bb4:3 D5:3 | ~D5:5 C5 Bb4:3 G4:3 | -:3 E4:2 G4 Bb4:3 ~E5:3 | ~E5:5 D5 C5:6
        | -:3 F4:2 A4 C5:3 Eb5:3 | ~Eb5:5 D5 C5:3 A4:3 | Bb4:2 C5 D5:3 F5:3 D5:3 | ~Bb4:6 -:6
        | -:3 F4:2 G4 Bb4:3 D5:3 | ~F5:5 D5 Bb4:3 D5:3 | ~Eb5:3 Eb5:2 D5 C5:3 G4:3 | ~Eb5:5 D5 C5:3 G5:3
        | ~G5:5 Gb5 F5:3 D5:3 | Bb4:2 D5 G5:3 F5:3 D5:3 | C5:2 D5 C5:3 A4:2 C5 F5:3 | ~Bb4:6 -:6
        | F5:3 -:2 F5:4 -:3 | F5:3 -:2 F5:4 -:3 | G5:3 -:2 G5:4 -:3 | E5:3 -:2 E5:4 -:3
        | F5:3 -:2 F5:4 -:3 | A5:3 -:2 F5:4 -:3 | Bb5:3 F5:2 D5 ~Bb4:6 | -:3 C5:2 D5 Eb5:3 F5:3""", 92,
           legato=0.95)
    p.tune(reed, 0, """-:12 | -:6 F5:2 G5 Bb5:2 D6 | -:12 | -:6 G5:2 Bb5 C6:2 E6 | -:12
        | -:6 F5:2 A5 C6:2 Eb6 | D6:2 C6 Bb5:2 F5 D5:2 F5 Bb5:2 D6 | C6:2 Bb5 F5:2 D5 Bb4:6
        | Bb5:2 F5 D5:2 F5 Bb5:2 D6 C6:2 Bb5 | D6:2 Bb5 F5:2 Bb5 D6:2 F6 D6:2 Bb5
        | C6:2 G5 Eb5:2 G5 C6:2 Eb6 D6:2 C6 | C6:2 B5 C6:2 G5 Eb5:2 G5 C6:2 Eb6
        | E6:2 Bb5 G5:2 Bb5 E6:2 Bb5 G5:2 Bb5 | D6:2 Bb5 F5:2 Bb5 D6:2 B5 G5:2 B5
        | C6:2 A5 F5:2 A5 C6:2 Eb6 C6:2 A5 | D6:2 Bb5 F5:2 D5 Bb4:6
        | -:6 D6:2 Bb5 F5:2 D5 | -:6 Bb5:2 F5 D5:2 F5 | -:6 E6:2 Bb5 G5:2 Bb5 | -:6 Bb5:2 G5 E5:2 G5
        | -:6 C6:2 A5 F5:2 A5 | -:6 Eb6:2 C6 A5:2 C6 | D6:2 F6 D6:2 Bb5 F5:2 D5 F5:2 Bb5
        | A5:2 C6 Eb6:2 C6 A5:2 F5 Eb5:2 C5""", 76, legato=0.9)
    p.tune(slide, 0, """~Bb3:6 F3:3 Gb3:3 | ~G3:6 F3:6 | ~C4:6 Bb3:6 | ~G3:6 C3:6 | ~F3:6 A3:3 Bb3:3
        | ~C4:6 F3:6 | ~Bb3:6 G3:6 | ~F3:3 ~Gb3:3 ~F3:6 | ~Bb3:6 D4:6 | ~D4:6 ~Ab3:6 | ~G3:6 C4:6
        | ~Eb4:6 C4:6 | ~Bb3:6 ~G3:6 | ~D4:6 ~G3:6 | ~C4:6 F3:6 | ~Bb3:3 F3:3 Bb3:6
        | D4:3 -:2 D4:4 -:3 | D4:3 -:2 D4:4 -:3 | E4:3 -:2 E4:4 -:3 | Bb3:3 -:2 Bb3:4 -:3
        | A3:3 -:2 A3:4 -:3 | C4:3 -:2 A3:4 -:3 | ~D4:6 ~Bb3:6 | ~A3:6 ~F3:6""", 82, legato=0.95)
    bb, c7, f7, eb, g7, cm = ("D4 F4 Bb4", "E4 G4 Bb4", "Eb4 A4 C5", "Eb4 G4 Bb4", "D4 F4 B4", "Eb4 G4 C5")
    chords = [bb, bb, c7, c7, f7, f7, bb, bb, bb, bb, cm, cm, c7, g7, f7, bb,
              bb, bb, c7, c7, f7, f7, bb, f7]
    low = {bb: "Bb1 F2", c7: "C2 G1", f7: "F2 C2", eb: "Eb2 Bb1", g7: "G1 D2", cm: "C2 G1"}
    chop(p, banjo, chords, "X..x..X..x..", 76, length=1.6)
    chop(p, piano, chords, "...x.....x..", 64, length=1.4)
    p.pluck(tuba, [" ".join(f"{n[:-1]}{int(n[-1]) + (key(n) < 34)}" for n in low[c].split())
                   for c in chords], "0 - - - - - 1 - - - - -", 90, length=3)
    p.drum(kit, HAT_FOOT, "...x.....x..", 44)
    p.drum(kit, BASS_DRUM, "x.....x.....", 48)
    p.drum(wood, BLOCK, "x..x.xx..x.x", 50)
    p.drum(kit, CRASH, "x....x......", 44, at=16, bars=6)
    p.drum(kit, FIELD_SNARE, "...x.x...x.x", 38, at=8)
    return p


@piece
def swing():
    """1930 to 1945: a big band's riff: saxophones in a block, brass shouting back, a muted trumpet
    alone in the middle, and a bass that walks all night."""
    p = Piece("swing", "Seven Floors Up", 534, 12, 24, louder=0.0)
    saxes, brass = p.part("saxophone", 88, 38), p.part("trumpet", 78, 92)
    bones, mute = p.part("trombone", 78, 80), p.part("muted trumpet", 98, 58)
    piano, bass = p.part("piano", 104, 30), p.part("plucked bass", 112)
    kit = p.part("kit", 108, 66)
    riff_1 = """-:3 E4+G4+C5:2 G4+C5+E5 G4+C5+E5:3 E4+G4+C5:2 E4+A4+C5 | -:2 E4+G4+C5:4 -:6
        | -:3 E4+G4+C5:2 G4+C5+E5 A4+C5+F5:3 G4+C5+E5:2 E4+A4+C5 | -:2 E4+G4+C5:4 -:6"""
    riff_2 = """-:3 F4+A4+C5:2 A4+C5+E5 A4+C5+F5:3 F4+A4+C5:2 F4+A4+D5 | -:2 F4+A4+C5:4 -:6
        | F4+B4+D5:2 D4+F4+B4 F4+B4+D5:2 G4+B4+F5 F4+B4+D5:3 D4+F4+A4:3 | E4+G4+C5:3 -:2 E4+G4+C5:4 -:3"""
    p.tune(saxes, 0, riff_1 + " | " + riff_2, 88, legato=0.85)
    p.tune(saxes, 16, riff_1 + " | " + riff_2, 94, legato=0.85)
    p.tune(saxes, 8, """C4+E4+A4:11 - | C4+E4+A4:11 - | C4+F#4+A4:11 - | C4+F#4+A4:11 -
        | D4+F4+A4:11 - | C4+F4+A4:11 - | B3+F4+A4:11 - | B3+F4+G4:11 -""", 62)
    p.tune(mute, 8, """-:3 E5:2 G5 A5:3 G5:2 E5 | C5:2 D5 E5:4 -:2 E5:2 G5 | A5:3 F#5:2 A5 C6:3 A5:2 F#5
        | ~D5:8 -:4 | -:3 F5:2 A5 C6:3 A5:2 F5 | D5:2 E5 F5:4 -:2 D5:2 F5 | ~Ab5:3 G5:2 F5 D5:3 B4:2 D5
        | F5:2 E5 Eb5:2 D5 B4:3 G4:3""", 88)
    shout = """-:12 | -:6 -:2 G4+C5+E5:1 -:2 G4+C5+E5 | -:12 | -:6 -:2 A4+C5+F5:1 G4+C5+E5:2 E4+G4+C5
        | -:12 | -:6 -:2 A4+C5+F5:1 -:2 A4+C5+F5 | -:12 | -:6 -:2 {}"""
    p.tune(brass, 0, shout.format("G4+B4+E5:1 -:3"), 84, legato=0.8)
    p.tune(brass, 16, shout.format("G4+B4+E5:1 G4+B4+D5:2 G4+B4+F5"), 92, legato=0.8)
    p.tune(bones, 16, """C4:11 - | A3:11 - | C4:11 - | A3:6 Bb3:6 | A3:11 - | C4:11 - | G3:11 -
        | ~C4:5 - ~B3:5 -""", 78)
    walk = """C3 E3 G3 A3 | Bb2 A2 G2 E2 | C2 E2 G2 A2 | C3 Bb2 G2 E2 | F2 A2 C3 D3 | Eb3 D3 C3 A2
        | D3 C3 B2 G2 | C3 G2 A2 B2""", """A2 C3 E3 C3 | A2 G2 F2 E2 | D2 F#2 A2 C3 | D3 C3 A2 F#2
        | D2 F2 A2 C3 | D3 C3 A2 Ab2 | G2 B2 D3 F3 | G3 F3 D3 B2"""
    for at, line in ((0, walk[0]), (8, walk[1]), (16, walk[0])):
        p.tune(bass, at, " ".join(n if n == "|" else n + ":3" for n in line.split()), 88, legato=0.95)
    c6, f6, g9, am, d9, dm = ("E4 A4 D5", "F4 A4 D5", "F4 A4 B4", "E4 G4 C5", "F#4 C5 E5", "F4 A4 C5")
    chords = [c6, c6, c6, c6, f6, f6, g9, c6]
    chop(p, piano, chords + [am, am, d9, d9, dm, dm, g9, g9] + chords, "...x.x...... ..x.....x...", 62)
    p.drum(kit, RIDE, "x..x.xx..x.x", 46)
    p.drum(kit, HAT_FOOT, "...x.....x..", 50)
    p.drum(kit, KICK, "x..x..x..x..", 40)
    p.drum(kit, SNARE, "...........o .....o...... ...........o .....o..o.xx", 50)
    p.drum(kit, CRASH, "x" + "." * 95, 48, at=16)
    return p


@piece
def mambo():
    """1946 to 1954: a ballroom's mambo: a piano that never leaves its figure, saxophones and
    trumpets laid over it a layer at a time, congas, timbales and a bell."""
    p = Piece("mambo", "Palms on the Marquee", 408, 16, 14, louder=-0.5)
    piano, bass = p.part("upright piano", 90, 44), p.part("plucked bass", 108)
    saxes, trumpets = p.part("saxophone", 90, 34), p.part("trumpet", 86, 88)
    bones, kit = p.part("trombone", 80, 74), p.part("kit", 100, 56)
    drums, hands = p.part("drums", 108, 82), p.part("drums", 92, 60)
    for bar in range(14):
        p.tune(piano, bar, "- G4+G5:1 C5 Eb5 G4+G5 - C5+C6 Eb5 - Ab4+Ab5 C5 D5 Ab4+Ab5 - C5+C6 D5"
               if bar % 2 == 0 else
               "- G4+G5 B4 D5 G4+G5 - B4+B5 D5 - G4+G5 C5 Eb5 G4+G5 - C5+C6 Eb5", 76, legato=0.9)
        p.tune(bass, bar, "-:3 G2:3 C3:2 -:3 C3:3 D3:2" if bar % 2 == 0 else
               "-:3 D3:3 G2:2 -:3 G2:3 C3:2", 90)
    low = """C4 Eb4 G4 - C4 Eb4 - G4 F4 Ab4 C5 - F4 Ab4 - C5 | B3 D4 G4 - B3 D4 - G4 C4 Eb4 G4 - Eb4 D4 C4:2"""
    p.tune(saxes, 2, " | ".join([low] * 2), 82, legato=0.8)
    p.tune(saxes, 10, " | ".join([low] * 2), 88, legato=0.8)
    p.tune(trumpets, 4, """G5:1 - G5 - ~G5:4 -:2 F5 Eb5 F5:2 D5:2 | ~Eb5:1 - D5 - ~B4:4 -:2 C5 D5 Eb5:2 G5:2
        | G5:1 - G5 - ~C6:4 -:2 Bb5 Ab5 F5:2 D5:2 | F5:1 - D5 - ~B4:4 ~C5v:4 -:4""", 88, legato=0.85)
    p.tune(saxes, 8, """~Eb5:6 D5 C5 ~F5:6 Eb5 D5 | ~D5:4 B4 G4 B4 D5 ~C5:6 -:2""", 86)
    p.tune(trumpets, 10, """C5+Eb5+G5:1 - C5+Eb5+G5 -:5 C5+F5+Ab5:1 - C5+F5+Ab5 -:5
        | B4+D5+G5:1 - B4+D5+G5 -:5 -:2 C5+Eb5+G5:2 D5+F5+Ab5:2 Eb5+G5+C6:2
        | C5+Eb5+G5:1 - C5+Eb5+G5 -:2 C5 D5 Eb5 C5+F5+Ab5:1 - C5+F5+Ab5 -:5
        | B4+D5+G5:2 B4+D5+F5:2 G4+B4+D5:2 G4+B4+F5:2 G4+C5+Eb5:1 - G4+C5+Eb5:1 -:5""", 90, legato=0.8)
    p.tune(bones, 10, """~C4:6 -:2 ~Ab3:6 -:2 | ~G3:6 -:2 ~C4:6 -:2 | ~C4:6 -:2 ~Ab3:6 -:2
        | ~G3:6 -:2 ~C4:4 -:4""", 82)
    p.drum(drums, STICKS, "..x.x...x..x..x.", 54)
    p.drum(kit, COWBELL, "x.xxx.xxx.xxx.xx", 40)
    p.drum(hands, QUINTO, "..X.....", 74)
    p.drum(hands, CONGA, "......xx", 78)
    p.drum(hands, TUMBA, "...........xx...", 74)
    p.drum(drums, BONGO, "xoxoxo.o", 42)
    p.drum(drums, LOW_BONGO, "......x.", 54)
    p.drum(kit, HIGH_TOM, "." * 28 + "xxxx" + "." * 32, 60)
    p.drum(kit, CRASH, "x" + "." * 63, 44, at=2)
    p.drum(drums, RATTLE_DOWN, "x.xxx.xx", 34)
    return p


@piece
def rock_and_roll():
    """1955 to 1963: twelve bars of blues in A, twice: a guitar's boogie, a piano hammering triplets,
    a tenor saxophone that honks, and a snare drum on two and four."""
    p = Piece("rock_and_roll", "Chrome and Neon", 522, 12, 24, louder=-0.5)
    guitar, lead = p.part("guitar", 92, 40), p.part("guitar", 100, 76)
    piano, sax = p.part("upright piano", 92, 90), p.part("saxophone", 96, 54)
    bass, kit = p.part("plucked bass", 114), p.part("kit", 100)
    roots = "A A A A D D A A E D A E".split() * 2
    low = {"A": "A2", "D": "D3", "E": "E3"}
    for bar, r in enumerate(roots):
        root = key(low[r])
        for beat in range(4):
            top = (7, 9, 10, 9)[beat] if bar % 12 not in (11,) else (7, 9, 7, 9)[beat]
            for off, v in ((0, 84), (2, 66)):
                p.play(guitar, bar * 12 + beat * 3 + off, 1.8 if off == 0 else 0.9, root, v)
                p.play(guitar, bar * 12 + beat * 3 + off, 1.8 if off == 0 else 0.9, root + top, v)
        below = root if r == "A" and root < 46 else root - 12
        for beat, s in enumerate((0, 4, 7, 9) if bar % 2 == 0 else (12, 9, 7, 4)):
            p.play(bass, bar * 12 + beat * 3, 2.7, below + s, 92)
            if beat == 3:
                p.play(bass, bar * 12 + 11, 0.8, below + s, 60)
    chords = {"A": "A3 C#4 E4 A4", "D": "A3 D4 F#4 A4", "E": "G#3 D4 E4 B4"}
    chop(p, piano, [chords[r] for r in roots], "xoo", 74, length=0.8)
    for bar, r in enumerate(roots):
        # The piano's left hand, in octaves with the bass.
        for beat in (0, 2):
            for up in (0, 12):
                p.play(piano, bar * 12 + beat * 3, 2.6, key(low[r]) - 12 + up, 78)
    p.tune(lead, 0, """A4:2 C5 C#5:2 E5 F#5:2 E5 C#5:2 A4 | -:6 A5:2 G5 E5:3 | A4:2 C5 C#5:2 E5 G5:2 F#5 E5:2 C#5
        | -:3 A4+E5:3 A4+E5:2 A4+E5 -:3 | D4:2 F4 F#4:2 A4 B4:2 A4 F#4:2 D4 | -:6 C5:2 B4 A4:3
        | A4:2 C5 C#5:2 E5 F#5:2 E5 C#5:2 A4 | -:3 ~E5:3 ~E5:2 C5 A4:3 | ~E4:2 E4 G#4:2 B4 D5:2 B4 G#4:2 E4
        | ~D4:2 F#4 A4:2 C5 B4:2 A4 F#4:2 D4 | A5:2 G5 E5:2 D5 C5:2 C#5 A4:3 | E4:3 G4:2 G#4 B4:3 D5:3""",
           88, legato=0.9)
    p.tune(sax, 12, """~A4:5 ~A4:4 G4:3 | ~A4:5 E4 C#5:2 B4 A4:3 | ~A4:5 ~A4:4 C5:3 | ~C#5:2 A4 G4:2 E4 A4:6
        | ~D5:5 ~D5:4 C5:3 | ~D5:5 A4 F#4:2 A4 D5:3 | ~A4:5 ~A4:4 G4:3 | E4:2 G4 A4:2 C5 ~C#5:6
        | ~E5:3 D5:2 B4 G#4:3 E4:3 | ~D5:3 C5:2 A4 F#4:3 D4:3 | A4:2 C5 C#5:2 A4 G4:2 E4 A4:3
        | ~B4:3 G#4:3 E4:3 -:3""", 92, up=-12, legato=0.95)
    p.tune(lead, 12, " | ".join(["-:9 A4+E5:2 A4+E5 | -:12"] * 2 + ["-:9 A4+F#5:2 A4+F#5 | -:12"]
                                + ["-:9 A4+E5:2 A4+E5 | -:12"] * 3), 74, legato=0.8)
    p.drum(kit, KICK, "X.....x.x... X....xx.....", 84)
    p.drum(kit, SNARE, "...X.....X..", 82)
    p.drum(kit, RIDE, "x.xx.xx.xx.x", 40, at=12)
    p.drum(kit, HAT, "x.xx.xx.xx.x", 48, bars=12)
    p.drum(kit, SNARE, "......xxxxxx", 64, at=11, bars=1)
    p.drum(kit, CRASH, "x" + "." * 143, 54, at=12)
    return p


@piece
def beat_and_soul():
    """1964 to 1969: a ringing guitar over a bass that sings, tambourine on every beat, an organ,
    and horns that punch the ends of the lines."""
    p = Piece("beat_and_soul", "Transistor Summer", 268, 8, 16, louder=-0.5)
    ring, chank = p.part("guitar", 94, 36), p.part("guitar", 94, 92)
    organ, bass = p.part("organ", 74, 80), p.part("electric bass", 104)
    horns, sax = p.part("trumpet", 80, 48), p.part("saxophone", 84, 76)
    strings, kit, drums = p.part("violins", 70, 50), p.part("kit", 96), p.part("drums", 116, 86)
    e, a, c, b, g, f = ("E4 G#4 B4 E5", "E4 A4 C#5 E5", "F#4 A4 C#5 F#5", "F#4 B4 D#5 F#5",
                        "G#4 B4 D#5 G#5", "E4 G#4 C#5 E5")
    verse = [e, f, a, b] * 2
    chorus = [a, b, g, f, a, b, e, b]
    p.pluck(ring, verse, "0 2 3 1 2 3 1 2", 80, length=2.2)
    p.pluck(ring, chorus, "3 2 1 2 3 2 1 2", 78, length=2.2, at=8)
    chop(p, chank, verse + chorus, "..X...X.", 74, length=0.4)
    hold(p, organ, verse + chorus, 62)
    p.tune(sax, 0, """-:2 B4 G#4:2 E4 F#4 G#4 | C#5:3 B4:3 G#4:2 | -:2 A4 C#5:2 E5 C#5 A4 | ~F#4:6 -:2
        | -:2 B4 G#4:2 E4 F#4 G#4 | C#5:3 E5:3 C#5:2 | -:2 A4 C#5:2 E5 F#5 E5 | ~D#5:3 B4:5""", 88)
    p.tune(horns, 8, """E5:3 C#5:3 A4:2 | D#5:3 F#5:5 | G#5:3 F#5:3 D#5:2 | ~E5:3 C#5:5
        | E5:3 C#5:3 A4:2 | F#5:3 A5:5 | ~G#5:2 F#5 E5:2 -:3 | B4 B4 - B4 -:4""", 88)
    p.tune(sax, 8, """C#5:3 A4:3 E4:2 | B4:3 D#5:5 | D#5:3 B4:3 G#4:2 | ~C#5:3 G#4:5
        | C#5:3 A4:3 E4:2 | D#5:3 F#5:5 | ~E5:2 D#5 B4:2 -:3 | F#4 F#4 - F#4 -:4""", 82)
    p.tune(strings, 8, """A5:8 | B5:8 | G#5:8 | E5:4 G#5:4 | A5:8 | B5:8 | B5:4 G#5:4 | F#5:8""", 70)
    p.tune(bass, 0, " | ".join(["E2:1.5 E2:.5 G#2 B2 E3 B2 G#2 E2 | C#3:1.5 C#3:.5 G#2 C#3 E3 C#3 B2 G#2"
                                " | A2:1.5 A2:.5 C#3 E3 A2 C#3 E3 C#3 | B2:1.5 B2:.5 D#3 F#3 B2 A2 G#2 F#2"] * 2
                               + ["A2:1.5 A2:.5 E3 A2 C#3 A2 G#2 A2 | B2:1.5 B2:.5 F#3 B2 D#3 B2 A2 B2"
                                  " | G#2:1.5 G#2:.5 D#3 G#2 B2 G#2 F#2 G#2 | C#3:1.5 C#3:.5 G#2 C#3 E3 C#3 B2 G#2"
                                  " | A2:1.5 A2:.5 E3 A2 C#3 A2 G#2 A2 | B2:1.5 B2:.5 F#3 B2 D#3 B2 A2 B2"
                                  " | E2:1.5 E2:.5 G#2 B2 E3 B2 G#2 E2 | B2 B2 - B2 B2 A2 G#2 F#2"]), 90, legato=0.9)
    p.drum(kit, KICK, "X..xX...", 86)
    p.drum(kit, SNARE, "..X...X. ..X...Xo", 84)
    p.drum(kit, HAT, "xoxoxoxo", 46, bars=8)
    p.drum(kit, RIDE, "x.x.x.x.", 42, at=8)
    p.drum(drums, TAMBOURINE, "..x...x.", 56)
    p.drum(drums, JINGLE, "xoxoxoxo", 36, at=8)
    p.drum(kit, LOW_TOM, "....xx..", 70, at=7, bars=1)
    p.drum(kit, CRASH, "x" + "." * 63, 54, at=8)
    return p


@piece
def disco():
    """The 1970s: four on the floor, a bass in octaves, a guitar's scratch, a clavinet, strings that
    swoop and horns that answer them."""
    p = Piece("disco", "Mirrors", 472, 16, 16, louder=0.5)
    bass, scratch = p.part("electric bass", 108), p.part("guitar", 104, 32)
    clav, keys = p.part("clavinet", 110, 96), p.part("fm piano", 74, 76)
    strings, high = p.part("violins", 88, 42), p.part("tremolo", 58, 80)
    horns, sax = p.part("trumpet", 76, 58), p.part("saxophone", 72, 72)
    kit, hands = p.part("kit", 100), p.part("drums", 84, 84)
    am, d, g, c, f, e = ("G4 C5 E5", "F#4 C5 E5", "F#4 B4 D5", "E4 B4 D5", "E4 A4 C5", "D4 G#4 B4")
    chords = [am, d, g, c, f, d, e, e] * 2
    roots = "A2 D3 G2 C3 F2 D3 E2 E2".split() * 2
    riff(p, bass, roots, "0 - 12 - 0 - 12 0 - 0 12 - 0 - 12 10", 88, length=0.9)
    chop(p, scratch, chords, "..xo..X. .ox...Xo", 70, length=0.4)
    chop(p, clav, ["A3 E4 G4", "A3 D4 F#4", "G3 D4 F#4", "G3 C4 E4", "F3 C4 E4", "F#3 A3 D4", "E3 G#3 D4",
                   "E3 G#3 D4"] * 2, "x..x..x. ..x.x...", 62, length=0.5)
    hold(p, keys, chords, 60)
    p.tune(strings, 0, """E5:6 C5:2 D5 E5:3 G5:4 | F#5:6 E5:2 D5:8 | D5:6 B4:2 C5 D5:3 F#5:4 | E5:8 -:4 G5 A5 B5 C6
        | A5:6 G5:2 F5 E5:3 C5:4 | D5:6 E5:2 F#5:8 | G#5:4 B5:4 E5:4 G#5:4 | B5:2 A5 G#5 F5 E5 D5 B4 E5:8
        | A5:6 E5:2 G5 A5:3 C6:4 | A5:6 G5:2 F#5:8 | B5:6 F#5:2 G5 A5:3 D5:4 | G5:8 -:4 G5 A5 B5 C6
        | C6:6 A5:2 G5 A5:3 E5:4 | F#5:6 A5:2 C6:8 | B5:4 G#5:4 D6:4 B5:4 | E5:2 G#5:2 B5:2 D6:2 E6:4 -:4""",
           86, legato=1.0)
    p.tune(high, 8, "A5:16 | A5:16 | B5:16 | G5:16 | A5:16 | A5:16 | B5:16 | B5:16", 66)
    stabs = """-:6 A4+C5+E5:2 -:2 A4+C5+E5 -:5 | -:16 | -:6 G4+B4+D5:2 -:2 G4+B4+D5 -:5 | -:16
        | -:6 A4+C5+F5:2 -:2 A4+C5+F5 -:5 | -:16 | G#4+B4+E5 - G#4+B4+E5:2 -:12
        | -:8 G#4+B4+E5 - G#4+B4+E5 - B4+D5+G#5:4"""
    p.tune(horns, 8, stabs, 86, legato=0.8)
    p.tune(sax, 8, """-:6 A4:2 -:2 A4 -:5 | -:8 C5:2 A4:2 F#4:4 | -:6 G4:2 -:2 G4 -:5 | -:8 E5:2 D5:2 B4:4
        | -:6 F4:2 -:2 F4 -:5 | -:8 F#4:2 A4:2 C5:4 | E4:1 - E4:2 -:12 | -:8 E4 - E4 - G#4:4""", 82, legato=0.85)
    p.drum(kit, KICK, "X...", 88)
    p.drum(kit, SNARE, "....X.......X...", 78)
    p.drum(kit, HAT, "xo.oxo.o", 40)
    p.drum(kit, OPEN_HAT, "..x.", 38, length=0.8)
    p.drum(kit, CLAP, "....x.......x...", 50, at=8)
    p.drum(hands, CONGA, "..x..x.x..x..xx.", 54)
    p.drum(hands, TUMBA, "x.......x..x....", 50)
    p.drum(hands, TAMBOURINE, "x.x.x.x.", 34, at=8)
    p.drum(kit, LOW_TOM, "........x.x.xxxx", 66, at=7, bars=1)
    p.drum(kit, CRASH, "x" + "." * 127, 54)
    return p


@piece
def synth_pop():
    """The 1980s: a machine's arpeggio, a bass in quavers, a snare as big as a hangar, glassy
    electric piano and a tune anyone could play with one finger."""
    p = Piece("synth_pop", "Neon Weather", 468, 16, 16, louder=-0.5)
    arp, bass = p.part("synth pluck", 88, 40), p.part("synth bass", 100)
    pad, bells, lead = p.part("pad", 80), p.part("fm piano", 84, 88), p.part("lead", 116, 56)
    kit = p.part("kit", 98)
    dm, bb, f, c, gm, a = ("D4 A4 D5 F5", "D4 Bb4 D5 F5", "C4 A4 C5 F5", "C4 G4 C5 E5",
                           "D4 G4 Bb4 D5", "C#4 A4 C#5 E5")
    chords = [dm, bb, f, c, dm, bb, gm, a, bb, c, dm, f, bb, c, gm, a]
    roots = "D2 Bb1 F1 C2 D2 Bb1 G1 A1 Bb1 C2 D2 F1 Bb1 C2 G1 A1".split()
    p.pluck(arp, chords, "0 2 3 1 2 3 1 2 0 2 3 1 3 2 1 2", 72, length=1.4)
    riff(p, bass, roots, "0 - 0 - 0 - 0 - 0 - 0 - 0 - 12 -", 88, length=1.4)
    hold(p, pad, chords, 66)
    p.tune(lead, 0, """A4:4 D5:4 F5:6 E5:2 | D5:8 -:4 F5:2 G5:2 | A5:6 G5:2 F5:4 C5:4 | E5:12 -:4
        | A4:4 D5:4 F5:6 G5:2 | A5:6 F5:2 D5:8 | Bb5:6 A5:2 G5:4 D5:4 | E5:8 C#5:4 E5:4
        | F5:3 F5:3 F5:2 G5:4 F5:4 | E5:3 E5:3 E5:2 G5:4 C5:4 | F5:3 E5:3 D5:2 A5:8 | C6:6 A5:2 F5:8
        | D5:3 F5:3 Bb5:2 A5:4 F5:4 | G5:3 G5:3 E5:2 C5:4 G5:4 | Bb5:3 A5:3 G5:2 D5:8
        | E5:4 G5:4 A5:4 C#5:4""", 84)
    p.tune(bells, 8, """-:4 F5+Bb5:2 D5:2 F5+Bb5:4 -:4 | -:4 E5+G5:2 C5:2 E5+G5:4 -:4
        | -:4 F5+A5:2 D5:2 F5+A5:4 -:4 | -:4 A5+C6:2 F5:2 A5+C6:4 -:4 | -:4 F5+Bb5:2 D5:2 F5+Bb5:4 -:4
        | -:4 E5+G5:2 C5:2 E5+G5:4 -:4 | -:4 G5+Bb5:2 D5:2 G5+Bb5:4 -:4 | -:4 E5+A5:2 C#5:2 E5+A5:4 -:4""", 78)
    chop(p, bells, chords[:8], "x" + "." * 15, 66, length=10)
    p.drum(kit, HOUSE_KICK, "X.......X.x.....", 86)
    p.drum(kit, GATED, "....X.......X...", 82)
    p.drum(kit, TICK, "x.xxx.xx", 42)
    p.drum(kit, TISH, "......x.", 32, at=8, length=1)
    p.drum(kit, HIGH_TOM, "........xx.x....", 72, at=7, bars=1)
    p.drum(kit, LOW_TOM, "...........xx.xx", 74, at=7, bars=1)
    p.drum(kit, MACHINE_CLAP, "............x...", 44, at=8)
    p.drum(kit, CRASH, "x" + "." * 127, 54)
    return p


@piece
def house():
    """The 1990s: a warehouse at four in the morning: a kick, offbeat hats, an organ for a bass and a
    piano that arrives like the sun."""
    p = Piece("house", "Warehouse Sunrise", 496, 16, 16, louder=-0.5)
    piano, bass = p.part("piano", 100, 56), p.part("organ", 127, 64, 10)
    pad, strings = p.part("pad", 78), p.part("violins", 72, 40)
    kit, drums = p.part("kit", 100), p.part("drums", 110, 86)
    fm, ab, eb, db, cm = ("C5 F5 Ab5", "C5 Eb5 Ab5", "Bb4 Eb5 G5", "Db5 F5 Ab5", "C5 Eb5 G5")
    chords = [fm, ab, eb, db, fm, ab, eb, cm] * 2
    roots = "F2 Ab2 Eb2 Db3 F2 Ab2 Eb2 C3".split() * 2
    lows = "F3 Ab3 Eb3 Db3 F3 Ab3 Eb3 C3".split() * 2
    chop(p, piano, chords, "X..x..x. .x..x.x.", 86, length=1.2)
    chop(p, piano, lows, "X..x..x. .x..x.x.", 70, length=1.2)
    for i, root in enumerate(roots):
        k = key(root) + (12 if key(root) < 43 else 0)
        for j, s, v in ((2, 0, 92), (3, 0, 70), (6, 0, 88), (9, 12, 74), (10, 0, 90), (13, 7, 74), (14, 0, 88)):
            p.play(bass, i * 16 + j, 0.9, k + s, v)
    hold(p, pad, ["F4 Ab4 C5", "Eb4 Ab4 C5", "Eb4 G4 Bb4", "Db4 F4 Ab4", "F4 Ab4 C5", "Eb4 Ab4 C5",
                  "Eb4 G4 Bb4", "Eb4 G4 C5"] * 2, 64)
    p.tune(strings, 8, """C6:12 Ab5:4 | Eb6:8 C6:8 | Bb5:12 G5:4 | Ab5:16 | C6:12 F5:4 | Eb6:8 Ab5:8
        | G5:8 Bb5:8 | C6:12 -:4""", 76)
    p.drum(kit, HOUSE_KICK, "X...", 92)
    p.drum(kit, MACHINE_CLAP, "....x...", 66)
    p.drum(kit, TISH, "..x.", 48, length=1)
    p.drum(kit, TICK, "xo.oxo.x", 34)
    p.drum(kit, RIM, "...x..x....x....", 40, at=4)
    p.drum(drums, SHAKE_DOWN, "xoxo", 34, at=8)
    p.drum(drums, TAMBOURINE, "..x.", 36, at=8)
    p.drum(kit, SNAP, "........x.x.xxxx", 58, at=15, bars=1)
    p.drum(kit, CRASH, "x" + "." * 127, 50)
    return p


@piece
def electro():
    """2000 to 2009: a blunt hook on a buzzing lead, chords that duck out of the kick's way, and a
    bass that growls between."""
    p = Piece("electro", "Ringtone", 512, 16, 16, louder=-0.5)
    lead, bass = p.part("lead", 120, 60), p.part("synth bass", 104)
    pump, arp = p.part("pad", 90), p.part("synth pluck", 80, 92)
    kit, drums = p.part("kit", 106), p.part("drums", 100, 84)
    gm, eb, bb, f, d = ("G4 Bb4 D5 G5", "G4 Bb4 Eb5 G5", "F4 Bb4 D5 F5", "F4 A4 C5 F5", "F#4 A4 D5 F#5")
    chords = [gm, gm, eb, eb, bb, bb, f, d] * 2
    roots = "G1 G1 Eb2 Eb2 Bb1 Bb1 F1 D2".split() * 2
    riff(p, bass, roots, "- - 0 0 - - 0 12 - - 0 0 - 12 0 10", 92, length=0.9)
    chop(p, pump, chords, "..Xx..Xx", 82, length=1.1)
    hook = """G5:1 - G5 Bb5:2 G5 -:2 F5:1 - D5 F5:2 D5 -:2 | G5:1 - G5 Bb5:2 C6 -:2 Bb5:2 A5:2 G5:2 D5:2
        | G5:1 - G5 Bb5:2 G5 -:2 F5:1 - Eb5 F5:2 Eb5 -:2 | {}"""
    p.tune(lead, 0, hook.format("Eb5:2 G5:2 Bb5:4 -:8"), 86, legato=0.85)
    p.tune(lead, 4, """F5:1 - F5 Bb5:2 F5 -:2 D5:1 - F5 D5:2 Bb4 -:2 | F5:1 - F5 Bb5:2 D6 -:2 C6:2 Bb5:2 F5:2 D5:2
        | A5:1 - A5 C6:2 A5 -:2 G5:1 - F5 G5:2 A5 -:2 | F#5:2 A5:2 D6:4 -:8""", 86, legato=0.85)
    p.tune(lead, 8, """D6:6 C6:2 Bb5:4 G5:4 | Bb5:6 A5:2 G5:8 | Bb5:6 C6:2 D6:4 Bb5:4 | G5:12 -:4
        | F5:6 G5:2 Bb5:4 D6:4 | C6:6 Bb5:2 F5:8 | A5:6 C6:2 F6:4 C6:4 | D6:4 C6:4 A5:4 F#5:4""", 88)
    p.pluck(arp, chords, "0 1 2 3 2 1 2 3 0 1 2 3 2 3 2 1", 62, length=1.2)
    p.drum(kit, HOUSE_KICK, "X...", 96)
    p.drum(kit, MACHINE_CLAP, "....x...", 72)
    p.drum(kit, SNAP, "....x.......x..o", 52)
    p.drum(kit, TICK, "xxox", 36)
    p.drum(kit, TISH, "..x.", 44, at=8, length=1)
    p.drum(kit, SNAP, "x...x...x.x.xxxx", 60, at=7, bars=1)
    p.drum(kit, CRASH, "x" + "." * 127, 52)
    p.drum(drums, SHAKE_UP, ".x.x", 34, at=8)
    return p


@piece
def afrobeats():
    """2010 to 2019: a drum that limps on purpose, shakers, a bright plucked figure, a marimba's
    answer, a saxophone, and a deep bass under it all."""
    p = Piece("afrobeats", "Rooftop in the Rainy Season", 424, 16, 14, louder=0.0)
    pluck, wood = p.part("synth pluck", 90, 40), p.part("marimba", 96, 88)
    keys, sax, bass = p.part("fm piano", 78, 74), p.part("saxophone", 84, 54), p.part("synth bass", 98)
    guitar, kit = p.part("guitar", 82, 30), p.part("kit", 104)
    drums, hands = p.part("drums", 88, 80), p.part("drums", 82, 48)
    bm, g, d, a = "D4 F#4 A4 B4", "D4 F#4 B4 D5", "D4 F#4 A4 E5", "C#4 E4 A4 B4"
    chords = [bm, g, d, a] * 3 + [bm, a]
    roots = "B1 G1 D2 A1".split() * 3 + ["B1", "A1"]
    p.pluck(pluck, ["F#4 B4 D5 F#5", "G4 B4 D5 F#5", "F#4 A4 D5 F#5", "E4 A4 C#5 E5"] * 3
            + ["F#4 B4 D5 F#5", "E4 A4 C#5 E5"], "3 - - 2 - - 1 - 2 - 3 - 1 - 0 -", 80, length=1.8)
    chop(p, keys, chords, "x..x..x.........", 66, length=2.4)
    riff(p, bass, roots, "0 - - 0 - - 0 - - - 0 - 7 - 12 -", 92, length=1.7)
    p.tune(guitar, 2, " | ".join(["-:2 F#5 D5 - F#5 E5 D5 -:2 B4 D5 - B4 D5 E5 | -:2 D5 B4 - D5 F#5 D5 -:2 B4 D5 - G5 F#5 D5"
                                  " | -:2 F#5 D5 - A5 F#5 D5 -:2 A4 D5 - F#5 E5 D5 | -:2 E5 C#5 - E5 F#5 E5 -:2 C#5 A4 - C#5 E5 C#5"]
                                 * 3), 68, legato=0.9)
    p.tune(wood, 4, " | ".join(["-:8 B4 D5 F#5 - E5 D5 B4 - | -:8 G4 B4 D5 - B4 D5 G5 - | -:8 A4 D5 F#5 - A5 F#5 D5 -"
                                " | -:8 A4 C#5 E5 - F#5 E5 C#5 -"] * 2) + " | -:8 B4 D5 F#5 - E5 D5 B4 - | -:8 A4 C#5 E5 - C#5 A4 E4 -", 78)
    p.tune(sax, 4, """~F#5:6 E5:2 D5:2 E5:2 B4:4 | ~D5:6 B4:2 A4:2 B4:6 | ~F#5:6 A5:2 F#5:2 E5:2 D5:4
        | ~E5:6 C#5:2 A4:8 | ~F#5:3 F#5:3 E5:2 D5:2 E5:2 F#5:4 | ~G5:6 F#5:2 D5:2 B4:6
        | ~A5:3 F#5:3 D5:2 F#5:8 | ~E5:3 F#5:3 E5:2 C#5:2 A4:6 | ~B4:6 D5:2 F#5:4 B5:4 | ~A5:6 E5:2 C#5:6 -:2""", 82)
    p.drum(kit, DEEP_KICK, "X.....x...x.....", 88)
    p.drum(kit, RIM, "...x..x....x....", 66)
    p.drum(kit, SNAP, "......x.....x...", 58, at=4)
    p.drum(drums, SHAKE_DOWN, "X.oxX.ox", 48)
    p.drum(drums, SHAKE_UP, ".o......", 36)
    p.drum(hands, CONGA, "..x....x..x..x..", 56)
    p.drum(hands, TUMBA, "........x.....x.", 54)
    p.drum(kit, TICK, "..x...x.", 34, at=4)
    p.drum(drums, STICKS, "x..x..x...x.x...", 34, at=8)
    return p


@piece
def amapiano():
    """2020 to last year (the present has "Deep Time"): a log drum that slides about below
    everything, shakers without end, soft jazz chords, a flute thinking aloud."""
    p = Piece("amapiano", "Sunday, Late", 452, 16, 16, louder=0.5)
    log, keys, pad = p.part("log drum", 112), p.part("fm piano", 96, 74), p.part("pad", 72)
    pluck, flute, bass = p.part("synth pluck", 76, 34), p.part("flute", 92, 48, 88), p.part("synth bass", 74)
    kit, drums = p.part("kit", 98), p.part("drums", 92, 78)
    fm, db, bbm, c = "Eb4 Ab4 C5 G5", "F4 Ab4 C5 Eb5", "Db4 F4 Ab4 C5", "Bb3 E4 Ab4 C5"
    chords = [fm, db, bbm, c] * 4
    chop(p, keys, chords, "X.....x..x...... x.....x.....x...", 74, length=3.4)
    hold(p, pad, ["Ab4 C5", "Ab4 C5", "F4 Ab4", "E4 Bb4"] * 4, 60)
    roots = "F2 Db2 Bb1 C2".split() * 4
    for i, root in enumerate(roots):
        k = key(root)
        shape = ((0, 0, 96), (3, 0, 70), (6, 12, 84), (7, 12, 66), (10, 7, 88), (13, 0, 90), (14, 12, 74))
        if i % 4 == 3:
            shape = ((0, 0, 96), (4, 12, 82), (6, 12, 74), (8, 10, 86), (10, 7, 80), (12, 4, 88), (14, 0, 84))
        if i >= 2:
            for at, s, v in shape:
                p.play(log, i * 16 + at, 1.8, k + s, v)
        p.play(bass, i * 16, 14, k if k > 26 else k + 12, 66)
    p.tune(flute, 4, """-:4 ~C5:2 Eb5:2 G5:6 F5:2 | ~Eb5:6 C5:2 Ab4:8 | -:4 ~Bb4:2 C5:2 Eb5:4 F5:4
        | ~G5:3 E5:3 Db5:2 C5:8 | -:4 ~C5:2 Eb5:2 G5:4 Bb5:4 | ~Ab5:6 G5:2 Eb5:4 C5:4
        | ~F5:3 Eb5:3 C5:2 Eb5:8 | ~E5:4 G5:4 ~Bb4:8""", 80)
    p.tune(flute, 12, """~C6:6 Ab5:2 G5:8 | ~Ab5:6 F5:2 Eb5:8 | ~F5:4 Ab5:4 C6:4 Ab5:4 | ~G5:6 E5:2 C5:8""", 82)
    p.pluck(pluck, ["C5 Eb5 G5", "C5 Eb5 Ab5", "Bb4 Db5 F5", "Bb4 E5 G5"] * 2,
            "- - 2 - - 1 - - 0 - 1 - - 2 - -", 70, length=1.6, at=8)
    p.drum(kit, DEEP_KICK, "X...", 66)
    p.drum(kit, RIM, "...x..x...x..x..", 54)
    p.drum(kit, MACHINE_CLAP, "....x.......x...", 40, at=8)
    p.drum(drums, SHAKE_DOWN, "XoxoXoxx", 50)
    p.drum(drums, SHAKE_UP, "..o...o.", 38)
    p.drum(kit, TISH, "..x.", 30, at=4, length=1)
    p.drum(drums, CONGA, "...x..x....x.x..", 46, at=8)
    p.drum(drums, LOG_HIGH, "......x.......x.", 40)
    return p


def main():
    folder = sys.argv[1]
    os.makedirs(folder, exist_ok=True)
    for write in PIECES:
        p = write()
        assert p.name == write.__name__
        p.write(os.path.join(folder, f"{p.name}.mid"))
        print(f"{p.name}: {p.end * 60 / p.pace:.1f} s, {len(p.channels)} players")


if __name__ == "__main__":
    main()
