"""Writes the short pieces that play in the clouds, as MIDI files: one for each part of the world,
one for the first people and one for the time before them.

    python tools/music/compose_clouds.py crates/timefly_score/data/clouds

Each lasts about fifteen seconds and goes straight round again until the cloud clears. The tunes
are new; what is a region's own is the scale, the rhythm, the instruments and who answers whom.
Where the sample libraries lack an instrument, its nearest relative plays: a Vietnamese zither for
the Chinese, Japanese and Korean ones, a strumstick for the sitar, the veena, the charango and the
long-necked lutes, bongos for the tabla, a plucked psaltery for the qanun, a concert harp for the
kora, a vibraphone's bars for the gamelan's.

How the tunes are written: `D5` is one unit long and `D5:1.5` one and a half; `-` rests; `D4+A4`
sounds together; `~D5` slides up into its note, `D5v` falls away from it, and `^D5` has a quick
note above it first. `|` must fall on a bar line, or the script stops. Drums are drawn a step at a
time: `X` hard, `x` plain, `o` soft, `.` nothing.
"""
import os
import random
import sys

from midi import Score, key

# The players: program, level, pan and hall (CC 7, 10, 91) unless a piece says otherwise.
PLAYERS = {
    "recorder": (74, 92, 58, 66), "low recorder": (77, 96, 52, 74), "ocarina": (79, 88, 56, 66),
    "harmonica": (22, 88, 56, 50), "didgeridoo": (109, 100, 64, 40), "fiddle": (110, 90, 50, 56),
    "strumstick": (105, 90, 74, 40), "zither": (107, 92, 70, 54), "psaltery": (15, 90, 72, 52),
    "balafon": (13, 88, 44, 38), "mbira": (108, 94, 46, 42), "marimba": (12, 88, 48, 42),
    "metallophone": (9, 86, 60, 56), "bowed metal": (92, 84, 48, 90), "glasses": (98, 74, 84, 92),
    "plucked bass": (32, 100, 64, 28), "drums": (117, 96, 66, 36), "gongs": (14, 90, 58, 66),
    "horn beast": (58, 98, 50, 74), "roaring beast": (126, 92, 74, 78),
    "booming beast": (116, 108, 62, 50), "small beast": (123, 60, 94, 70),
    # From the globe's orchestra.
    "harp": (46, 94, 76, 50), "clarinet": (71, 90, 56, 50), "flute": (73, 92, 56, 60),
    "cellos": (42, 88, 78, 54), "horn": (60, 84, 60, 90), "bass": (43, 98, 70, 44), "short strings": (45, 84, 44, 40),
    "tremolo": (44, 74, 40, 80), "vibraphone": (11, 84, 74, 80),
}
# The drums, each on its own key (build_instruments.py).
TAIKO, FRAME, FRAME_SHUT, SMALL_FRAME, SMALL_SHUT = 35, 36, 37, 38, 39
LOG_LOW, LOG_HIGH, SLIT_1, SLIT_2, SLIT_3, SLIT_4 = 40, 41, 42, 43, 44, 45
DUM, TEK, KA, DARBUKA_SOFT = 46, 47, 48, 50
TAMBOURINE, JINGLE, STICKS, BLOCK = 51, 52, 53, 54
SHAKE_DOWN, SHAKE_UP, RATTLE_DOWN, RATTLE_UP = 55, 56, 57, 58
CONGA, QUINTO, TUMBA, BONGO, LOW_BONGO, BELL_LOW, BELL_HIGH = 59, 60, 61, 62, 63, 64, 65
# The gongs, each good for a few keys either way.
GREAT_GONG, GONG, SMALL_BELL, FINGER_CYMBAL, SURF = 36, 48, 60, 72, 84

FORCE = {"X": 1.0, "x": 0.78, "o": 0.55}


class Piece(Score):
    """A short piece of `bars` bars, each of `bar` units, at `pace` units a minute. `louder` (dB)
    brings it level with the others."""

    def __init__(self, name, title, pace, bar, bars, metre=(4, 2, 24, 8), louder=0.0):
        super().__init__(title, {}, [(0, "Start"), (bars, "Again")], bar, metre,
                         random.Random(name))
        self.name, self.pace, self.end = name, pace, bar * bars
        self.tempi = [(0, pace)]
        self.louder = 10 ** (louder / 40)  # a channel's level counts squared

    def part(self, player, level=None, pan=None, hall=None):
        """Seats a player, and gives their channel."""
        channel = len(self.channels)
        assert channel < 16, f"{self.name}: too many players"
        program, *rest = PLAYERS[player]
        level, pan, hall = (r if a is None else a for a, r in zip((level, pan, hall), rest))
        level = min(127, round(level * self.louder))
        self.channels[channel] = (player.capitalize(), program, level, pan, hall)
        self.events[channel] = []
        return channel

    def seconds(self, s):
        """`s` seconds in units."""
        return s * self.pace / 60

    def play(self, channel, beat, length, pitch, velocity, hand=0.007):
        """A note, a few thousandths of a second off as a hand is, and over by the piece's end."""
        if beat >= self.end - 1e-6:
            return
        start = max(0.0, min(self.end - 0.02, beat + self.seconds(self.rng.uniform(-hand, hand))))
        self.note(channel, start, min(length, self.end - 0.01 - start), pitch,
                  velocity + self.rng.uniform(-4, 4))

    def slide(self, channel, beat, start, end, seconds):
        """Bends from `start` to `end` cents over `seconds`."""
        steps = 8
        for i in range(steps + 1):
            t = i / steps
            at = beat + self.seconds(seconds) * t
            self.bend(channel, min(at, self.end - 0.01), start + (end - start) * t * t * (3 - 2 * t))

    def tune(self, channel, at, text, velocity, up=0, legato=1.0, lean=6, swell=0.8):
        """A line of notes from bar `at`."""
        beat = at * self.bar
        rows = []
        for word in text.split():
            if word == "|":
                bars = (beat - at * self.bar) / self.bar
                assert abs(bars - round(bars)) < 1e-6, f"{self.name}: bar {at + bars:.2f} in {text}"
                continue
            what, _, length = word.partition(":")
            length = float(length or 1)
            if what != "-":
                fall, slid, grace = what.endswith("v"), what[0] == "~", what[0] == "^"
                pitches = [key(p) + up for p in what.strip("~^v").split("+")]
                rows.append((beat, length, pitches, slid, grace, fall))
            beat += length
        bars = (beat - at * self.bar) / self.bar
        assert abs(bars - round(bars)) < 1e-6, f"{self.name}: {bars:.2f} bars in {text}"
        middle = sum(max(r[2]) for r in rows) / len(rows)
        for beat, length, pitches, slid, grace, fall in rows:
            v = velocity + (lean if beat % self.bar == 0 else 0) + swell * (max(pitches) - middle)
            if slid:
                self.slide(channel, beat, -180, 0, 0.16)
            if fall:
                self.slide(channel, beat + length * 0.55, 0, -190,
                           min(0.22, 0.4 * length / self.seconds(1)))
                self.bend(channel, min(beat + length, self.end - 0.01), 0)
            if grace:
                short = min(self.seconds(0.07), length / 3)
                self.play(channel, beat, short, pitches[-1] + 2, v - 10, 0.002)
                beat, length = beat + short, length - short
            for p in pitches:
                self.play(channel, beat, length * legato, p, v)

    def drum(self, channel, sound, pattern, velocity, step=1.0, at=0, bars=None, length=1.0):
        """`pattern` over and over from bar `at` for `bars` bars (to the end if not given)."""
        pattern = pattern.replace(" ", "")
        beats = (self.end / self.bar - at if bars is None else bars) * self.bar
        for i in range(round(beats / step)):
            if (hit := pattern[i % len(pattern)]) != ".":
                self.play(channel, at * self.bar + i * step, length, sound,
                          velocity * FORCE[hit], 0.005)

    def pluck(self, channel, chords, shape, velocity, step=1.0, length=1.0, at=0, lean=10):
        """Each bar's chord (its notes, low to high) broken up over `shape`, `-` resting."""
        shape = shape.split()
        for i, chord in enumerate(chords):
            notes = [key(p) for p in chord.split()]
            for j, s in enumerate(shape):
                if s != "-":
                    self.play(channel, (at + i) * self.bar + j * step, length, notes[int(s)],
                              velocity + (lean if j == 0 else 0))

    def tremble(self, channel, at, beats, pitch, start, end, rate=11):
        """One string struck again and again, `rate` times a second, from `start` to `end` loud."""
        n = max(1, round(beats / self.seconds(1 / rate)))
        for i in range(n):
            self.play(channel, at + beats * i / n, beats / n, pitch,
                      start + (end - start) * i / n - (6 if i % 2 else 0), 0.004)

    def sweep(self, channel, at, beats, low, high, scale, velocity):
        """A hand drawn across the strings of `scale`, from `low` to `high`."""
        a, b = key(low), key(high)
        classes = {key(n + "4") % 12 for n in scale.split()}
        keys = [k for k in range(min(a, b), max(a, b) + 1) if k % 12 in classes]
        for i, k in enumerate(keys if a < b else keys[::-1]):
            self.play(channel, at + beats * i / len(keys), self.seconds(1.2), k,
                      velocity + 12 * i / len(keys), 0.003)


PIECES = []


def piece(write):
    PIECES.append(write)
    return write


# --- Africa -------------------------------------------------------------------------------------

@piece
def west_africa():
    """A kora's running lines over two balafons that lock together, in the Mande scale with the
    raised fourth, on the twelve-beat bell."""
    p = Piece("west_africa", "Above the Niger", 342, 12, 8, (12, 3, 36, 8), louder=0.5)
    low, high = p.part("balafon", 92, 40), p.part("balafon", 76, 92)
    kora, bass, drums = p.part("harp", 104, 66, 46), p.part("plucked bass", 88), p.part("drums", 84)
    f, g, d = "F3 C4 F4 A4 C5 F5", "G3 D4 G4 B4 D5 G5", "D3 A3 D4 F4 A4 D5"
    chords = [f, f, g, f, d, f, g, f]
    p.pluck(low, chords, "0 - 2 1 - 3 0 - 2 1 3 -", 78)
    p.pluck(high, chords, "- 5 - 4 3 - 5 - 4 - 3 4", 60)
    p.pluck(bass, ["F2 C3", "F2 C3", "G2 D3", "F2 C3", "D2 A2", "F2 C3", "G2 D3", "F2 C3"],
            "0 - - 0 - 1 - - 0 - 1 -", 84, length=1.6)
    p.tune(kora, 0, """C5:2 A4 C5:2 D5 E5:3 C5:3 | -:2 F5 E5 D5 C5 D5:2 C5 A4:3
        | B4:2 D5 G5:2 F5 E5 D5 B4 D5:3 | C5 A4 G4 A4 F4 A4 C5:6
        | F5:2 E5 D5:2 F5 D5 C5 A4 D5:3 | A5 G5 F5 E5 D5 C5 B4 A4 G4 F4:3
        | G4 B4 D5 G5:3 F5 E5 D5 B4:3 | C5:2 A4 G4:2 A4 F4:3 A4 B4 G4""", 92, legato=2.0)
    p.tune(kora, 0, """F3:6 C4:6 | F3:6 C4:6 | G3:6 D4:6 | F3:6 C4:6
        | D3:6 A3:6 | F3:6 C4:6 | G3:6 D4:6 | F3:6 C4:6""", 76)
    p.drum(drums, BELL_LOW, "x.x.xx.x.x.x", 50)
    p.drum(drums, RATTLE_DOWN, "X.ox.oX.ox.o", 46)
    p.drum(drums, TUMBA, "X.....X.....", 84)
    p.drum(drums, QUINTO, "..xx...ox.xx", 70)
    p.drum(drums, CONGA, "....x.....o.", 66)
    return p


@piece
def southern_africa():
    """Two mbiras a beat apart and a bass that is a third, over the rattles, with a marimba joining
    for the second time round: the falling chords of the Shona tunes."""
    p = Piece("southern_africa", "Two Mbiras", 366, 12, 8, (12, 3, 36, 8), louder=1.0)
    first, second = p.part("mbira", 104, 36), p.part("mbira", 84, 92)
    timbila, bass, drums = p.part("marimba", 78, 60), p.part("plucked bass", 90), p.part("drums", 84)
    tones = {"G": "G3 D4 G4 B4 D5", "Bm": "B3 F#4 B4 D5 F#5", "D": "D4 A4 D5 F#5 A5",
             "Em": "E3 B3 E4 G4 B4", "C": "C4 G4 C5 E5 G5", "Am": "A3 E4 A4 C5 E5"}
    turn = ["G Bm D", "G Bm Em", "G C Em", "Am C Em"]
    for bar in range(8):
        for i, name in enumerate(turn[bar % 4].split()):
            at = bar * 12 + i * 4
            low, fifth, octave, third, top = [key(n) for n in tones[name].split()]
            for j, k in enumerate((low, third, octave, top)):
                p.play(first, at + j, 3, k, (88, 66, 74, 70)[j])
            for j, k in enumerate((low + 12, fifth, octave, third)):
                p.play(second, at + j + 1, 3, k, (70, 58, 66, 62)[j])
            root = low - 12 if low > 50 else low
            p.play(bass, at, 2.4, root if root < 50 else root - 12, 84)
            if bar >= 4:
                for j in (1, 2):
                    p.play(timbila, at + j + 0.5 * (j == 2), 1, (octave, third)[j - 1], 66)
                    p.play(timbila, at + j + 0.5 * (j == 2), 1, (third, top)[j - 1], 60)
    p.tune(first, 4, """D5:4 -:4 A4:4 | B4:4 D5:4 B4:4 | D5:4 C5:4 B4:4 | A4:4 G4:4 E4:4""", 88)
    p.drum(drums, RATTLE_DOWN, "X.ox.o", 60)
    p.drum(drums, SHAKE_DOWN, "x.....", 40)
    p.drum(drums, FRAME, "X.....o.....", 56)
    p.drum(drums, STICKS, "x..x..x.x..x", 34, at=4)
    return p


@piece
def middle_east():
    """A qanun's tune in Hijaz, with its wide step from E flat to F sharp, over the maqsum rhythm;
    a ney takes it from there."""
    p = Piece("middle_east", "Swifts at Evening", 224, 8, 8, louder=-0.5)
    qanun, ney = p.part("psaltery", 100, 78), p.part("recorder", 94, 50, 84)
    lute, drone = p.part("strumstick", 86, 38), p.part("cellos", 74, 64)
    drums, bells = p.part("drums", 88), p.part("gongs", 84, 90)
    p.tune(qanun, 0, """D5:1.5 Eb5:.5 D5 C5 Bb4 A4 Bb4:2 | A4:1.5 Bb4:.5 A4 G4 F#4 G4 A4:2
        | G4 A4 Bb4 A4 G4 F#4 Eb4 F#4 | D4:3 -:1 D4:.5 Eb4:.5 F#4:.5 G4:.5 A4:.5 Bb4:.5 C5:.5 Eb5:.5
        | D5 A4:.5 A4:.5 D5 A4 G4:.5 A4:.5 Bb4 A4:2 | C5 G4:.5 G4:.5 Bb4 A4 G4:2 F#4 G4
        | A4 D4:.5 D4:.5 F#4 G4 A4:.5 G4:.5 F#4 Eb4 F#4 | D4:2 D5:.5 C5:.5 Bb4:.5 A4:.5
          G4:.5 F#4:.5 Eb4:.5 F#4:.5 D4:2""", 88, legato=1.8)
    p.tune(ney, 4, """~D5:4 C5 Bb4 A4 ^Bb4 | ~C5:3 D5:.5 C5:.5 Bb4 A4 G4:2
        | ~A4:2 Bb4 A4 ^G4 F#4 Eb4 F#4 | ~D4:5 D4v:1 -:2""", 88)
    p.tune(ney, 2, "-:8 | -:2 ~A4:4 Bb4:.5 A4:.5 G4:1", 70)
    p.pluck(lute, ["D3 A3 D4"] * 8, "0 2 1 2 0 - 1 2", 66, length=1.4)
    for bars, root in ((0, "D2"), (4, "D2")):
        p.play(drone, bars * 8, 31, key(root) + 12, 60)
        p.play(drone, bars * 8, 31, key(root) + 24, 48)
    p.drum(drums, DUM, "X...X...", 96)
    p.drum(drums, TEK, ".x.x..x.", 78)
    p.drum(drums, KA, "..o..o.o ..o..ooo", 56)
    p.drum(drums, FRAME, "x...o...", 50)
    p.drum(drums, JINGLE, "..x...x.", 34)
    p.drum(bells, FINGER_CYMBAL, "x...........x...", 60)
    return p


# --- Asia ---------------------------------------------------------------------------------------

@piece
def steppe():
    """A horse-head fiddle's long line over a lute that gallops on its open strings."""
    p = Piece("steppe", "Grass Without End", 268, 8, 8, louder=1.0)
    fiddle, lute = p.part("fiddle", 96, 52, 60), p.part("strumstick", 96, 80)
    drone, drums, low = p.part("cellos", 80, 40), p.part("drums", 92), p.part("bass", 84)
    p.tune(fiddle, 0, """D4:3 F4 G4:2 A4:2 | ~C5:2 A4 G4 A4:4 | ~C5:3 D5 C5:2 A4:2 | G4 A4 F4:2 D4:4
        | A4:3 C5 D5:2 ~F5:2 | D5:2 C5 A4 ~C5:4 | A4 C5 A4 G4 F4:2 G4:2 | ~D4:7 -""", 88)
    roots = ["D", "D", "F", "D", "D", "F", "C", "D"]
    gallop = "x.xxx.xx x.xxxxxx"
    for bar, root in enumerate(roots):
        k = {"D": 50, "F": 53, "C": 48}[root]
        for i, hit in enumerate(gallop.replace(" ", "")):
            if hit == "x":
                v = 88 if i % 8 == 0 else 74 if i % 4 == 0 else 58
                p.play(lute, bar * 8 + i / 2, 0.8, k + (7 if i % 4 else 0), v)
                p.play(lute, bar * 8 + i / 2, 0.8, k + 12 - (0 if i % 8 else 5), v - 8)
        p.play(low, bar * 8, 7.6, k - 12, 72)
        p.play(drone, bar * 8, 7.8, k, 60)
        p.play(drone, bar * 8, 7.8, k + 7, 52)
    p.drum(drums, FRAME, "X..xX.x.", 80)
    p.drum(drums, BLOCK, "x.xxx.xxx.xxx.xx", 34, 0.5)
    p.drum(drums, SMALL_SHUT, "..x...xx", 50)
    return p


@piece
def north_india():
    """A sitar's tune in Yaman, the evening scale with its raised fourth, over a tanpura and the
    sixteen beats of tintal; its last phrase, said three times, lands on the first beat."""
    p = Piece("north_india", "Lamps on the Ganges", 134, 16, 2)
    sitar, tanpura = p.part("strumstick", 108, 54, 50), p.part("strumstick", 84, 96, 78)
    flute, reeds = p.part("low recorder", 84, 34, 88), p.part("harmonica", 80, 72, 84)
    tabla, bayan = p.part("drums", 92, 70), p.part("drums", 98, 60)
    p.tune(sitar, 0, """~D4 C#4:.5 E4:.5 ~F#4:2 G#4 A4 G#4 F#4
          E4 F#4:.5 G#4:.5 F#4:.5 E4:.5 D4 C#4 E4 ~D4:2
        | ~A4 B4:.5 C#5:.5 ~D5:2 C#5 B4 ~A4:2
          G#4:.5 F#4:.5 E4:.5 C#4:.5 ~D4 G#4:.5 F#4:.5 E4:.5 C#4:.5 ~D4 G#4:.5 F#4:.5 E4:.5 C#4:.5""",
           92, legato=2.0)
    p.tune(flute, 0, "-:8 ~A4:3 G#4 ~F#4:4 | ~E4:2 F#4 G#4 ~A4:3 -:9", 78)
    for beat in range(0, 32, 4):
        for i, n in enumerate(("A3", "D4", "D4", "D3")):
            p.play(tanpura, beat + i, 5, n, 72)
    p.play(reeds, 0, 31.9, "D4", 60)
    p.play(reeds, 0, 31.9, "A4", 52)
    # The left hand's drum is pressed as it rings, so its note climbs.
    for beat in range(32):
        stroke = "D n n D D n n D D t t T T n n D".split()[beat % 16]
        if stroke in "Dn":
            p.play(bayan, beat, 1, TUMBA, 90 if stroke == "D" else 72)
            p.slide(bayan, beat, -120, 60 if stroke == "D" else 0, 0.22)
        p.play(tabla, beat, 1, BONGO if stroke in "DT" else LOW_BONGO, 66 if beat % 4 else 80)
        if beat % 4 == 3 or 24 <= beat:
            p.play(tabla, beat + 0.5, 1, BONGO, 46)
    return p


@piece
def bengal():
    """A boatman's song, called from the high notes down, on a flute over a lute, a one-stringed
    drone and a drum whose skin is pulled as it is struck."""
    p = Piece("bengal", "Across the Delta", 268, 8, 8, louder=1.0)
    flute, fiddle = p.part("recorder", 96, 46, 80), p.part("fiddle", 70, 84, 66)
    lute, string = p.part("strumstick", 88, 38), p.part("plucked bass", 92, 64)
    khamak, drums, bells = p.part("drums", 94, 76), p.part("drums", 98, 56), p.part("gongs", 84, 96)
    p.tune(flute, 0, """~D5:5 ^E5 D5 B4 | C5:2 B4 A4 ~G4:4 | B4:2 C5 ~D5:3 E5:2 | ~D5:6 -:2
        | ~G5:4 F5 E5 D5:2 | ^E5:2 F5 E5 D5 C5 B4:2 | A4:2 B4 C5 D5 C5 B4 A4 | ~G4:6 -:2""", 88)
    p.tune(fiddle, 3, """-:4 ~B4:2 A4 B4 | ~G4:4 -:4 | ~C5:4 ~B4:4 | ~F4:4 ~D4:4 | ~G4:7 -""", 76)
    g, c = "G3 D4 G4", "G3 C4 E4"
    p.pluck(lute, [g, c, g, g, g, c, g, g], "0 - 1 2 - 1 2 1", 74, length=1.5)
    p.drum(string, key("G2"), "X..x..x.", 86, length=2.5)
    for bar in range(8):
        for at, v, to in ((0, 88, 80), (3, 66, 180), (6, 76, -60)):
            p.play(khamak, bar * 8 + at, 1, TUMBA, v)
            p.slide(khamak, bar * 8 + at, -100, to, 0.18)
    p.drum(drums, LOW_BONGO, "..x...x.", 66)
    p.drum(drums, BONGO, ".o.ox..x", 54)
    p.drum(bells, FINGER_CYMBAL, "x...x...", 52)
    return p


@piece
def south_india():
    """A veena and a violin in Hamsadhwani, the five bright notes that open a concert, over the
    eight beats of adi tala, with a barrel drum and a clay pot."""
    p = Piece("south_india", "Temple Steps", 128, 8, 4)
    veena, violin = p.part("strumstick", 106, 50, 44), p.part("fiddle", 94, 82, 60)
    tambura, cymbals = p.part("strumstick", 84, 100, 74), p.part("gongs", 74, 40)
    drum, right, pot = p.part("drums", 98, 62), p.part("drums", 90, 70), p.part("drums", 92, 40)
    last = "C#5:.25 A4:.25 F#4:.25 E4:.25"
    p.tune(veena, 0, f"""~A4 F#4:.5 A4:.5 ~C#5 A4:.5 C#5:.5 ~D5 C#5:.5 A4:.5 F#4:.5 A4:.5 C#5
        | ~D5 E5:.5 F#5:.5 ~E5 D5:.5 C#5:.5 A4:.5 C#5:.5 A4:.5 F#4:.5 ~E4:.5 F#4:.5 D4
        | F#4:.25 A4:.25 F#4:.25 E4:.25 D4:.5 E4:.5 ~F#4 A4
          A4:.25 C#5:.25 A4:.25 F#4:.25 E4:.5 F#4:.5 ~A4 C#5
        | D5:.5 C#5:.5 D5:.5 E5:.5 ~F#5 E5:.5 D5:.5 {last} D4:.5 {last} D4:.5 {last}""", 90, legato=1.7)
    p.tune(violin, 0, f"""~F#4:3 E4 ~D4:4 | ~A4:3 F#4 ~E4:2 D4:2 | ~D4:2 F#4:2 ~E4:2 A4:2
        | ~A4:2 ~F#4:2 {last} D4:.5 {last} D4:.5 {last}""", 80)
    for beat in range(0, 32, 4):
        for i, n in enumerate(("A3", "D4", "D4", "D3")):
            p.play(tambura, beat + i, 5, n, 70)
    p.drum(drum, TUMBA, "X.....x.X...x...", 88, 0.25, bars=3)
    p.drum(right, BONGO, "..xxo.x...xxo.xo", 68, 0.25, bars=3)
    p.drum(right, LOW_BONGO, "x...x..xx...x..x", 60, 0.25, bars=3)
    # The last bar, and the drums' own three times over with the tune.
    p.drum(drum, TUMBA, "X...x...X...x...X...o.X...o.X...", 90, 0.25, at=3)
    p.drum(right, BONGO, "x.xxx.xxx.xxx.xxxxxxX.xxxxX.xxxx", 66, 0.25, at=3)
    p.drum(pot, LOG_HIGH, "o.xoo.xo", 50, 0.25)
    p.drum(cymbals, FINGER_CYMBAL, "X...x.x.", 58)
    return p


@piece
def himalaya():
    """A fiddle's song from the hills on five notes, with a flute to answer across the valley, a
    strummed lute, a two-headed drum in six and a singing bowl."""
    p = Piece("himalaya", "Prayer Flags", 296, 6, 12, (6, 3, 36, 8), louder=1.0)
    fiddle, flute = p.part("fiddle", 96, 52, 70), p.part("recorder", 84, 84, 96)
    lute, drums = p.part("strumstick", 88, 38), p.part("drums", 94, 68)
    bowl, bells = p.part("bowed metal", 76, 64), p.part("gongs", 72, 92)
    p.tune(fiddle, 0, """~A4:3 B4:2 A4 | F#4:3 E4:2 D4 | E4:2 F#4 A4:2 B4 | ~A4:6
        | ~D5:3 B4:2 A4 | B4:2 D5 ^E5:3 | D5:2 B4 A4:2 F#4 | ~E4:6
        | F#4:2 A4 B4:2 D5 | ~B4:2 A4 F#4:3 | E4:2 F#4 E4:2 B3 | ~D4:6""", 90)
    p.tune(flute, 3, "D5 E5 F#5 ^A5:3 | -:6 | -:6 | -:6 | E5 F#5 A5 ^B5:3 | ~A5:3 F#5:3", 82)
    p.tune(flute, 11, "A5 F#5 E5 ^D5:3", 80)
    d, a, b = "D3 A3 D4", "E3 A3 E4", "F#3 B3 F#4"
    p.pluck(lute, [d, d, a, d, d, b, d, a, b, d, a, d], "0 2 1 2 0 1", 72, length=1.4)
    p.drum(drums, TUMBA, "X..x..", 90)
    p.drum(drums, LOW_BONGO, "..x.xx", 64)
    p.drum(drums, BONGO, ".o.o.o", 44)
    p.drum(bells, FINGER_CYMBAL, "x.....", 50)
    for bar in (0, 6):
        p.play(bowl, bar * 6, 34, "D4", 62)
        p.play(bowl, bar * 6, 34, "A4", 50)
    p.play(bells, 0, 6, SMALL_BELL, 54)
    return p


@piece
def china():
    """A bamboo flute and a zither share a tune on five notes; a two-stringed fiddle joins below."""
    p = Piece("china", "River in Mist", 94, 4, 6, louder=0.5)
    flute, zither = p.part("recorder", 92, 46, 70), p.part("zither", 104, 78, 58)
    fiddle, wood, gong = p.part("fiddle", 80, 36, 76), p.part("drums", 70), p.part("gongs", 66)
    p.tune(flute, 0, """^A5:1.5 B5:.5 A5:.5 F#5:.5 ^E5 | ~F#5:3 E5:.5 F#5:.5
        | D5 E5:.5 F#5:.5 ^A5 B5:.5 A5:.5 | ~E5:3.5 -:.5
        | B5:.5 A5:.5 F#5:.5 A5:.5 ^E5 D5:.5 E5:.5 | ~B4 A4:.5 B4:.5 ^D5:2""", 88)
    p.tune(fiddle, 2, "-:2 ~F#4:2 | ~A4:4 | ~B4:2 A4:2 | ~F#4 E4 ~D4:2", 82)
    chords = ["D3 A3 D4 F#4 A4", "B2 F#3 B3 D4 F#4", "D3 A3 D4 F#4 A4", "A2 E3 A3 B3 E4",
              "B2 F#3 B3 E4 F#4", "E3 B3 E4 A4 B4"]
    p.pluck(zither, chords, "0 1 2 3 4 3 2 1", 72, 0.5, 2.0)
    p.tune(zither, 0, "D5:.5 F#5:.5 -:3 | -:2 B4:.5 D5:.5 E5:.5 F#5:.5 | -:4 | -:4 | F#5 -:3 | -:4",
           80, legato=2.0)
    p.sweep(zither, 7, 0.9, "B5", "D4", "D E F# A B", 62)
    p.sweep(zither, 14.2, 1.7, "A3", "B5", "D E F# A B", 58)
    p.tremble(zither, 12, 2, "E5", 50, 72)
    p.drum(wood, BLOCK, "x...x.x.", 46, 0.5)
    p.play(gong, 0, 6, GONG + 2, 58)
    p.play(gong, 16, 6, SMALL_BELL, 50)
    return p


@piece
def japan_korea():
    """The five notes that Japanese and Korean country songs share: a bamboo flute that leans into
    its notes, a plucked zither, and an hourglass drum's long swinging pattern."""
    p = Piece("japan_korea", "Pine and Wind", 208, 12, 4, (12, 3, 36, 8), louder=-2.5)
    flute, zither = p.part("low recorder", 104, 46, 88), p.part("zither", 104, 78, 62)
    drums, bell = p.part("drums", 96, 64, 56), p.part("gongs", 50)
    p.tune(zither, 0, """D4:2 A4 ^D5:3 ~C5:2 A4 ~G4:3 | A4:3 F4:2 G4 ~A4:6
        | D5:2 F5 ~G5:3 F5:2 D5 ~C5:3 | A4 C5 D5 ^A4:2 G4 F4 G4 ~D4:4""", 90, legato=2.4)
    p.tune(zither, 0, "D3+A3:6 G3:6 | F3+C4:6 A3:6 | D3+A3:6 C3+G3:6 | A3:6 D3+A3:6", 72, legato=1.6)
    p.tune(flute, 0, """-:5 ~A4:7 | ~G4:2 F4 ~D4:6 F4 G4 A4 | ~D5:6 C5v:2 ^A4:4
        | ~G4:4 F4:2 ~D4:5 -""", 92)
    p.drum(drums, FRAME, "X.....x...x.", 82)
    p.drum(drums, SMALL_SHUT, "X..x.xx..x.x", 66)
    p.drum(drums, TAIKO, "X...........", 104)
    p.drum(drums, TAIKO, "......x..xxx", 74, at=3)
    p.drum(drums, BLOCK, "...........x x.....x..x.. x....x...x.x x..x..x.x.xx", 42)
    p.play(bell, 0, 8, SMALL_BELL - 2, 46)
    return p


@piece
def southeast_asia():
    """A xylophone in running octaves, a circle of gongs picking out its last beats and the small
    cymbals that count for everyone."""
    p = Piece("southeast_asia", "Monsoon Street", 252, 8, 8)
    ranat, gongs = p.part("marimba", 102, 46, 40), p.part("metallophone", 98, 88)
    zither, cymbals = p.part("zither", 88, 70), p.part("gongs", 84, 64)
    drums, low = p.part("drums", 84), p.part("plucked bass", 80)
    lines = """C5 D5 E5 G5 E5 D5 C5 D5 / E5 G5 A5 G5 E5 G5 E5 D5 / C5 A4 C5 D5 E5 D5 C5 A4
        / G4 A4 C5 A4 G4 E4 G4 A4 / A4 C5 D5 C5 D5 E5 G5 E5 / D5 E5 G5 A5 G5 E5 D5 E5
        / G5 E5 D5 C5 D5 C5 A4 C5 / D5 C5 A4 G4 A4 C5 D5 C5""".split("/")
    for bar, row in enumerate(lines):
        for i, name in enumerate(row.split()):
            v = 66 + 2.6 * i  # each bar leans on its end
            p.play(ranat, bar * 8 + i, 0.5, key(name) - 12, v)
            p.play(ranat, bar * 8 + i + 0.5, 0.5, name, v + 4)
            if i % 2:
                p.play(gongs, bar * 8 + i, 1.8, key(name) - (12 if key(name) > 76 else 0),
                       50 + 3.4 * i)
        root = {0: "C3", 1: "D3", 2: "A2", 3: "A2", 4: "E3", 5: "E3", 6: "C3", 7: "C3"}[bar]
        p.play(low, bar * 8 + 3, 3, root, 66)
        p.play(low, bar * 8 + 7, 1.6, root, 84)
    p.tune(zither, 0, """-:8 | ~E5:3 G5 ^E5:3 D5 | ~C5:4 E5 D5 C5 A4 | ^G4:4 -:4
        | ~A4:3 C5 ~D5:4 | E5 G5 ^A5:2 G5 E5 ~D5:2 | ~G5:4 D5 C5 A4 C5 | ^D5:2 C5 A4 ~C5:4""", 80,
           legato=1.8)
    p.drum(cymbals, FINGER_CYMBAL, "...x....", 70)
    p.drum(drums, JINGLE, ".......x", 60)
    p.drum(drums, LOW_BONGO, "x..x.x.. ..xx.x.x", 62)
    p.drum(drums, TUMBA, "...x...X", 80)
    p.play(cymbals, 0, 8, GONG, 46)
    return p


@piece
def island_southeast_asia():
    """A gamelan: a slow tune in the middle, twice as fast above it, faster still in two parts that
    interlock, and gongs to mark the long measure."""
    p = Piece("island_southeast_asia", "Shadow Gongs", 132, 8, 4, louder=3.0)
    body, doubled = p.part("metallophone", 92, 56), p.part("metallophone", 74, 84)
    one, two = p.part("metallophone", 64, 26), p.part("metallophone", 64, 102)
    gongs, drums = p.part("gongs", 84, 64, 74), p.part("drums", 72, 60)
    scale = [key(n) for n in "B3 C4 E4 F4 G4 B4 C5 E5 F5 G5 B5 C6".split()]
    slow = "E4 G4 F4 G4 B4 C5 B4 G4 E4 F4 G4 B4 C5 B4 G4 F4".split()
    for i, name in enumerate(slow):
        at, k = 2 * i, key(name)
        after = key(slow[(i + 1) % 16])
        p.play(body, at, 1.9, k, 88 if i % 4 == 0 else 78)
        p.play(body, at, 1.9, k - 12, 60)
        for j, n in enumerate((k, k, after, after)):  # it looks ahead to the next note
            p.play(doubled, at + j * 0.5, 0.45, n + 12, 64 if j % 2 else 72)
        base = scale.index(k)
        for j, (a, b) in enumerate(((0, None), (None, 1), (0, 2), (1, None), (None, 2), (0, 2),
                                    (1, None), (None, 2))):
            for part, n in ((one, a), (two, b)):
                if n is not None:
                    p.play(part, at + j * 0.25, 0.3, scale[(base + n) % 12], 62 if j else 72)
    p.play(gongs, 0, 20, GREAT_GONG + 3, 92)
    for at, k, v in ((8, GONG + 1, 58), (16, GREAT_GONG + 5, 60), (24, GONG + 1, 58),
                     (28, GONG - 2, 54)):
        p.play(gongs, at, 8, k, v)
    p.drum(drums, TUMBA, "X...x.x. x..xx.x.", 72, 0.5)
    p.drum(drums, QUINTO, "..x..x.x .xx..x.x", 60, 0.5)
    p.drum(drums, BELL_LOW, "..x...x.", 28)
    return p


# --- Europe -------------------------------------------------------------------------------------

@piece
def northern_europe():
    """A jig: fiddle and whistle over a harp and a frame drum."""
    p = Piece("northern_europe", "Over the Skerries", 354, 6, 16, (6, 3, 36, 8), louder=2.0)
    fiddle, whistle = p.part("fiddle", 92, 46, 52), p.part("recorder", 82, 78)
    harp, drum, low = p.part("harp", 96, 88), p.part("drums", 88), p.part("plucked bass", 84)
    first = """B4:2 E5 D5 B4 A4 | G4 A4 B4 E4:2 F#4 | G4:2 B4 A4 G4 F#4 | D4 F#4 A4 D5:2 A4
        | B4:2 E5 D5 E5 F#5 | G5 F#5 E5 D5 B4 A4 | G4 B4 A4 G4 F#4 D4 | E4:3 E4 G4 A4 | """
    second = """E5:2 F#5 G5:2 F#5 | E5 F#5 E5 D5 B4 D5 | ^G5:2 F#5 E5 D5 B4 | A4 B4 D5 ^F#5:2 D5
        | E5:2 F#5 G5 A5 G5 | F#5 D5 B4 A4 F#4 A4 | G4 B4 E5 D5 F#4 A4 | ^E4:3 F#4 G4 A4"""
    p.tune(fiddle, 0, first + second, 88, legato=0.92, lean=12)
    p.tune(whistle, 8, second, 78, legato=0.85)
    p.tune(whistle, 4, """~B4:6 | G4:3 E4:3 | G4:3 F#4:3 | E4:6""", 62)
    e, g, d, b = "E3 B3 E4 G4", "G3 B3 D4 G4", "D3 A3 D4 F#4", "B2 F#3 B3 D4"
    chords = [e, e, g, d, e, g, d, e, e, b, g, d, e, d, g, e]
    p.pluck(harp, chords, "0 2 3 1 3 2", 72, length=2.2)
    p.pluck(low, [" ".join((c.split()[0][:-1] + "2", c.split()[1])) for c in chords],
            "0 - - 1 - -", 78, length=2.4)
    p.drum(drum, FRAME, "X..x..", 74)
    p.drum(drum, FRAME_SHUT, ".ox.ox .oxoox", 58)
    p.drum(drum, BLOCK, "..x..x", 26, at=8)
    return p


@piece
def mediterranean():
    """A whirling dance in six: mandolin-like strings, a clarinet, guitar chords from the harp and
    a tambourine."""
    p = Piece("mediterranean", "White Harbour", 414, 6, 16, (6, 3, 36, 8), louder=1.5)
    lute, reed = p.part("strumstick", 98, 46), p.part("clarinet", 84, 78)
    guitar, bass, drums = p.part("harp", 90, 88, 36), p.part("plucked bass", 92), p.part("drums", 80)
    first = """A4 C5 E5 E5 D5 C5 | B4 C5 D5 C5:3 | D5 F5 A5 A5 G5 F5 | E5 F5 D5 E5:3
        | F5 E5 D5 F5:2 D5 | G5 F5 D5 B4:3 | E5 D5 C5 E5:2 C5 | B4 G#4 B4 E4:3 | """
    p.tune(lute, 0, first, 88, legato=1.3, lean=10)
    p.tune(reed, 8, """~E5:3 D5 C5 B4 | A4:3 E4:3 | ~F5:3 E5 D5 C5 | B4 C5 D5 ~E5:3
        | F5:2 E5 D5 C5 B4 | C5:2 B4 A4 G#4 F4 | E4 G#4 B4 D5 C5 B4 | ~A4:4 A4 B4""", 86)
    p.tune(lute, 8, """A4 C5 E5 A4 C5 E5 | A4 C5 E5 A4 C5 E5 | A4 D5 F5 A4 D5 F5 | A4 C5 E5 A4 C5 E5
        | D5:2 C5 A4:2 F4 | A4:2 G4 F4 E4 D4 | E4 G#4 B4 E5 D5 B4 | A4:2 E4 A4:3""", 68, legato=1.2)
    a, d, g = "A2 E3 A3 C4 E4", "D3 A3 D4 F4 A4", "G2 D3 G3 B3 D4"
    c, e, f = "C3 G3 C4 E4 G4", "E2 B2 E3 G#3 B3", "F2 C3 F3 A3 C4"
    chords = [a, a, d, a, d, g, c, e, a, a, d, a, d, f, e, a]
    for bar, chord in enumerate(chords):
        notes = [key(n) for n in chord.split()]
        p.play(bass, bar * 6, 2.6, notes[0], 90)
        p.play(bass, bar * 6 + 3, 2.6, notes[1], 76)
        for j in (0, 2, 3, 5):  # strummed: the strings one after another
            for i, k in enumerate(notes[1:]):
                p.play(guitar, bar * 6 + j + i * p.seconds(0.012), 1.2, k, (70, 50, 62, 54)[j // 2 + (j == 5)], 0.002)
    p.drum(drums, TAMBOURINE, "X..x..", 62)
    p.drum(drums, JINGLE, ".ox.ox", 46)
    p.drum(drums, STICKS, "x.xx.x", 26, at=8)
    return p


@piece
def eastern_europe():
    """A quick two-step in the scale with the sharpened fourth, clarinet and fiddle, with the bass
    on the beat and the strings off it."""
    p = Piece("eastern_europe", "Wedding in the Valley", 276, 4, 16, (2, 2, 24, 8), louder=2.0)
    reed, fiddle = p.part("clarinet", 92, 52), p.part("fiddle", 82, 78)
    lute, strings = p.part("strumstick", 82, 34), p.part("short strings", 88, 86)
    bass, drums = p.part("plucked bass", 100), p.part("drums", 80)
    p.tune(reed, 0, """D5 F5:.5 E5:.5 D5 A4 | D5:.5 E5:.5 F5:.5 G#5:.5 ~A5:2
        | ~A5 G#5:.5 F5:.5 E5 F5:.5 E5:.5 | C#5:.5 E5:.5 A5 ~E5:2 | ^G5 Bb5:.5 A5:.5 G5 F5
        | F5:.5 A5:.5 D5 ~F5:2 | E5:.5 F5:.5 E5:.5 C#5:.5 A4 C#5 | ^D5:3 C5 | A5:1.5 G5:.5 F5 A5
        | G5:.5 A5:.5 G5:.5 E5:.5 C5:2 | F5 A5:.5 G5:.5 F5:.5 E5:.5 C5 | ~F5:4
        | G5:.5 A5:.5 Bb5:.5 A5:.5 G5 D5 | F5:.5 G5:.5 A5:.5 G5:.5 F5 D5
        | E5:.5 C#5:.5 A4:.5 C#5:.5 E5:.5 G5:.5 F5:.5 E5:.5 | ~D5 A4 D5:2""", 88, legato=0.9)
    p.tune(fiddle, 8, """F5:1.5 E5:.5 C5 F5 | E5:2 G4:2 | A4 C5 A4:2 | A4:.5 C5:.5 F5 C5 A4
        | Bb4:2 G4:2 | A4:2 F4:2 | G4:2 A4:2 | F4 E4 D4:2""", 80)
    d, a, g = "D3 A3 D4 F4", "A2 E3 G3 C#4", "G2 D3 Bb3 D4"
    f, c = "F2 C3 A3 C4", "C3 G3 C4 E4"
    for bar, chord in enumerate([d, d, d, a, g, d, a, d, f, c, f, f, g, d, a, d]):
        notes = [key(n) for n in chord.split()]
        p.play(bass, bar * 4, 1.6, notes[0], 92)
        p.play(bass, bar * 4 + 2, 1.6, notes[1] - (12 if notes[1] > 55 else 0), 78)
        for at in (1, 3):
            for k in notes[2:]:
                p.play(strings, bar * 4 + at, 0.4, k, 74)
                p.play(lute, bar * 4 + at, 0.7, k + 12, 58)
                p.play(lute, bar * 4 + at + 0.5, 0.5, k + 12, 44)
    p.drum(drums, FRAME, "X.x.", 74)
    p.drum(drums, TAMBOURINE, ".x.x", 50)
    p.drum(drums, SMALL_SHUT, "...x..xx", 46)
    return p


# --- the Americas -------------------------------------------------------------------------------

@piece
def inuit():
    """A drum dance: the wide frame drum struck on its rim, the dancer's song on four notes, handed
    to a bowed zither, and under it a throat game's quick give and take between two low voices,
    each filling the other's gaps until one gives up."""
    p = Piece("inuit", "Drum Dance", 196, 8, 6, louder=-1.5)
    song, fiddle = p.part("low recorder", 100, 56, 70), p.part("fiddle", 88, 82, 66)
    one, two = p.part("short strings", 127, 34, 30), p.part("bass", 127, 92, 30)
    drums, wind = p.part("drums", 96, 64, 56), p.part("bowed metal", 60, 40)
    line = """~A4:1.5 A4:.5 A4 G4 E4:2 -:2 | G4 G4 A4 G4 E4 D4 ~E4:2
        | ~A4:1.5 A4:.5 C5 A4 G4:2 E4:2 | G4 E4 D4 E4 ~D4:3 -"""
    p.tune(song, 0, line, 90)
    p.tune(fiddle, 2, line, 76)
    p.tune(song, 4, "~C5:1.5 C5:.5 A4 G4 A4:2 -:2 | G4 E4 D4 E4 ~D4v:3 -", 90)
    # The throat game: the second voice always half a step behind the first.
    for bar in range(6):
        for i, (a, b) in enumerate((("D3", "A2"), ("D3", "A2"), ("E3", "A2"), ("D3", "G2")) * 2):
            v = 112 if i % 4 == 0 else 96
            p.play(one, bar * 8 + i, 0.3, a, v)
            p.play(one, bar * 8 + i + 0.25, 0.2, a, v - 18)
            p.play(two, bar * 8 + i + 0.5, 0.3, b, v - 4)
    p.drum(drums, FRAME, "X.x.X.x. X.x.X.xx", 96)
    p.drum(drums, FRAME_SHUT, ".....o.. .....o.o", 52)
    p.play(wind, 0, 47, "D4", 44)
    p.play(wind, 0, 47, "A4", 36)
    return p


@piece
def north_america_first():
    """A wooden flute alone, heard back from the far side of the valley, over a steady hand drum."""
    p = Piece("north_america_first", "Far Mesa", 68, 4, 4)
    flute, echo = p.part("low recorder", 108, 56, 76), p.part("low recorder", 62, 98, 127)
    drums, low = p.part("drums", 88, 64, 60), p.part("cellos", 62, 40)
    line = """~A4:1.5 C5:.5 ~D5:2 | E5:.5 D5:.5 ^C5:.5 A4:.5 ~G4:2
        | ~E4 G4:.5 A4:.5 ^C5:1.5 A4:.5 | G4:.5 E4:.5 ~A4v:2.5 -:.5"""
    p.tune(flute, 0, line, 92)
    p.tune(echo, 0, "-:3 ~D5 | -:3 ~G4 | -:3 ^C5 | -:2.5 ~A4:1.5", 74)
    p.play(low, 0, 7.8, "A2", 52)
    p.play(low, 8, 7.8, "A2", 52)
    p.drum(drums, FRAME, "xo", 62, 0.5)
    p.drum(drums, SHAKE_DOWN, "o.x.", 34, 0.5)
    return p


@piece
def north_america():
    """Mountain music: a banjo's rolls, a mouth organ's tune and a fiddle under it."""
    p = Piece("north_america", "Blue Ridge Morning", 240, 8, 8, louder=3.5)
    reeds, banjo = p.part("harmonica", 90, 50), p.part("strumstick", 90, 84)
    fiddle, bass, drums = p.part("fiddle", 80, 34), p.part("plucked bass", 100), p.part("drums", 70)
    p.tune(reeds, 0, """D5:3 B4 A4 G4:2 B4 | D5:2 E5 ~D5:2 B4 G4:2 | C5:3 E5 ~G5:2 E5 C5
        | ~B4:4 D5:2 B4:2 | D5:3 E5 ~G5:3 E5 | E5:2 D5 B4 G4:4 | A4:2 B4 C5:2 ~E5 D5 B4
        | ~G4:6 -:2""", 86)
    g, c, d, e = "G3 B3 D4 G4 B4", "C4 E4 G4 C5 E5", "D4 F#4 A4 D5 F#5", "E3 B3 E4 G4 B4"
    chords = [g, g, c, g, g, e, d, g]
    p.pluck(banjo, chords, "0 2 4 1 3 4 2 3 0 3 4 1 2 4 3 4", 70, 0.5, 1.1)
    p.pluck(bass, ["G2 D3", "G2 D3", "C3 G2", "G2 D3", "G2 D3", "E2 B2", "D3 A2", "G2 D3"],
            "0 - - - 1 - - -", 88, length=2.6)
    p.tune(fiddle, 4, """~B4:3 C5 ~D5:4 | G4:2 G4 D4 E4:4 | F#4:2 G4 A4:2 ~C5:2 A4 | ~B4:4 D4 E4 G4 A4""",
           78)
    p.drum(drums, SMALL_SHUT, "..x...x.", 56)
    p.drum(drums, RATTLE_DOWN, "o.xoo.xo", 38)
    return p


@piece
def mesoamerica_first():
    """Clay ocarinas in pairs a fourth apart over slit drums and a tall skin drum, with a conch
    blown from the steps."""
    p = Piece("mesoamerica_first", "The Ball Court", 282, 8, 8)
    first, second = p.part("ocarina", 100, 44), p.part("ocarina", 86, 86)
    conch, drums = p.part("horn", 70, 60, 100), p.part("drums", 98)
    slits = p.part("drums", 92, 48)
    p.tune(conch, 0, "~E4:6 -:2 | ~B4v:5 -:3 | -:8 | -:8 | ~E4:7 - | -:8 | -:8 | ~B4v:4 ~E4:4", 80)
    line = """E5:2 G5 E5 D5:2 B4:2 | D5 E5 D5 B4 A4:3 - | E5:2 G5 A5 ^G5:2 E5:2 | D5 B4 D5 ~E5:4 -
        | ^A5:3 G5 E5:2 D5:2 | B4 D5 E5 D5 ~B4:3 -"""
    p.tune(first, 2, line, 88)
    p.tune(second, 2, line, 70, up=-5)
    for sound, hits, v in ((SLIT_1, "X..x....", 92), (SLIT_2, "......x.", 80),
                           (SLIT_3, "..x..x..", 78), (SLIT_4, ".......x ....x..x", 74)):
        p.drum(slits, sound, hits, v)
    p.drum(drums, TAIKO, "X...x... X...x.x.", 84)
    p.drum(drums, FRAME, "..x...xx", 70)
    p.drum(drums, LOG_HIGH, "x.x.xx.x", 38)
    p.drum(drums, RATTLE_DOWN, "x.oxo.xo", 50)
    return p


@piece
def andes_first():
    """Panpipes in pairs, each player holding every other note, over slit drums and shells."""
    p = Piece("andes_first", "Terraces", 200, 8, 6)
    left, right = p.part("ocarina", 92, 24), p.part("ocarina", 92, 104)
    low, high = p.part("low recorder", 92, 44), p.part("low recorder", 92, 84)
    drums = p.part("drums", 98)
    line = """E5 G5:.5 A5:.5 G5 E5 D5 E5:.5 D5:.5 C5 A4 / C5 D5:.5 E5:.5 D5 C5 A4:3 -
        / E5 G5:.5 A5:.5 C6 A5 G5 A5:.5 G5:.5 E5 D5 / E5 D5:.5 C5:.5 D5 C5 A4:3 -
        / A5:2 G5 E5 G5:2 E5 D5 / C5 D5:.5 E5:.5 D5 C5 A4:2 A4 -"""
    n = beat = 0
    for word in line.replace("/", " ").split():
        name, _, length = word.partition(":")
        length = float(length or 1)
        if name != "-":
            v = 84 if beat % 2 == 0 else 74
            p.play((left, right)[n % 2], beat, length * 1.15, name, v)
            p.play((low, high)[n % 2], beat, length * 1.15, key(name) - 12, v)
            p.play((low, high)[n % 2], beat, length * 1.15, key(name) - 17, v - 16)
            n += 1
        beat += length
    assert beat == p.end, beat
    p.drum(drums, FRAME, "X..xX.x.", 96)
    p.drum(drums, LOG_LOW, "x.xx.x.x", 60)
    p.drum(drums, LOG_HIGH, ".x..x.x.", 58)
    p.drum(drums, SHAKE_DOWN, "x.oox.oo", 52)
    p.drum(drums, SHAKE_UP, "..x...x.", 40)
    return p


@piece
def lowlands_first():
    """Two long flutes that make one tune between them, each with notes the other lacks, over
    stamping feet, ankle rattles and a hollow log; a bird calls from the trees."""
    p = Piece("lowlands_first", "Flooded Forest", 168, 8, 5, louder=1.5)
    left, right = p.part("low recorder", 100, 28), p.part("low recorder", 100, 100)
    pipe, bird = p.part("didgeridoo", 74, 64, 70), p.part("ocarina", 62, 104, 110)
    drums = p.part("drums", 96)
    p.tune(left, 0, """D4 - A4 - D4 - A4 - | D4 - A4 - D5 - A4 - | D5 - A4 - D5 A4 D4 -
        | D4 - A4 - D5 - D4 - | A4 - D4 - ~D4:3 -""", 88)
    p.tune(right, 0, """- G4 - C5 - G4 - E4 | - G4 - C5 - C5 - G4 | - C5 - G4 -:3 E4
        | - G4 - C5 - C5 - E4 | - G4 - E4 -:4""", 84)
    for bar in range(5):
        p.play(pipe, bar * 8, 3.4, "D2", 78)
        p.play(pipe, bar * 8 + 4, 3.0, "D2", 64)
    p.tune(bird, 0, "-:5 ^C6:.5 ^C6:.5 -:2 | -:8 | -:6 ~A5 ^C6v | -:8 | -:4 ^C6:.5 ^C6:.5 ~A5:1 -:2", 74)
    p.drum(drums, TAIKO, "X.x.", 80)
    p.drum(drums, RATTLE_DOWN, "x.x.", 60)
    p.drum(drums, RATTLE_UP, ".o.o", 40)
    p.drum(drums, LOG_LOW, ".o.xo.x. .o.xoxx.", 62)
    return p


def strum(p, channel, at, chord, velocity, length=0.8, up=False):
    """A chord struck across the strings of a small guitar."""
    notes = [key(n) for n in chord.split()]
    for i, k in enumerate(reversed(notes) if up else notes):
        p.play(channel, at + i * p.seconds(0.01), length, k, velocity, 0.002)


@piece
def central_america():
    """A marimba that three share: the tune in thirds in a lilting six, the middle's chords and a
    bass in three."""
    p = Piece("central_america", "Volcano Market", 384, 6, 16, (6, 3, 36, 8))
    tune, middle = p.part("marimba", 98, 52), p.part("marimba", 92, 84)
    bass, guitar, drums = p.part("plucked bass", 98), p.part("strumstick", 86, 32), p.part("drums", 92)
    p.tune(tune, 0, """B4+D5 D5+G5 D5+G5 B4+D5:2 G4+B4 | A4+C5:2 B4+D5 G4+B4:3
        | B4+D5 D5+G5 D5+G5 E5+A5:2 D5+G5 | C5+E5:2 B4+D5 A4+C5:3
        | A4+C5 D5+F#5 D5+F#5 A4+C5:2 F#4+A4 | G4+B4:2 A4+C5 F#4+A4:3
        | A4+C5 C5+E5 D5+F#5 C5+E5:2 A4+C5 | G4+B4:5 -
        | C5+E5:2 C5+E5:2 E5+G5:2 | B4+D5:2 B4+D5:2 D5+G5:2 | A4+C5:2 A4+C5:2 D5+F#5:2
        | B4+D5:4 D5+G5:2 | C5+E5:2 C5+E5:2 E5+G5:2 | D5+G5:2 B4+D5:2 G4+B4:2
        | A4+C5 B4+D5 C5+E5 A4+C5 F#4+A4 A4+C5 | G4+B4:4 -:2""", 86)
    g, c, d = "G2 D3 G3 B3 D4", "C3 G2 E3 G3 C4", "D3 A2 F#3 A3 C4"
    chords = [g, g, g, d, d, d, d, g, c, g, d, g, c, g, d, g]
    p.pluck(middle, chords, "- 2 3 - 2 4", 64, at=0)
    p.pluck(bass, chords, "0 - 1 - 1 -", 88, length=1.8)
    small = {g: "D4 G4 B4 D5", c: "E4 G4 C5 E5", d: "D4 F#4 A4 C5"}
    for bar, chord in enumerate(chords):
        for j, v in ((0, 62), (2, 48), (3, 58), (5, 46)):
            strum(p, guitar, bar * 6 + j, small[chord], v, up=j in (2, 5))
    p.drum(drums, RATTLE_DOWN, "X.xx.x", 48)
    p.drum(drums, TUMBA, "X..x..", 58)
    p.drum(drums, LOG_HIGH, "..x.xx", 34)
    return p


@piece
def caribbean():
    """A son: the claves' two and three, a small guitar going round, a bass that comes in ahead of
    the beat, congas and bongos, a clarinet to lead and a flute to answer."""
    p = Piece("caribbean", "Sugar Harbour", 396, 16, 6)
    reed, flute = p.part("clarinet", 96, 50), p.part("flute", 92, 84)
    tres, bass = p.part("strumstick", 88, 34), p.part("plucked bass", 104)
    drums, hands = p.part("drums", 88, 76), p.part("drums", 82, 52)
    p.tune(reed, 0, """-:2 G4 C5 ~E5:3 D5 D5:2 B4 G4 A4 B4:3 | E5:3 C5 A4:2 C5 B4 D5:3 B4 ~G4:4
        | -:2 E5 F5 ~G5:3 F5 D5:2 F5 D5 B4 G4:3 | E5 C5:2 A4:2 F4 A4 C5 B4:2 D5 B4 ~G4:4""", 86)
    p.tune(flute, 4, """G5:2 E5 C5 A5:2 F5 C5 D5 G5:2 F5:2 D5 B4:2
        | G5:2 E5:2 A5 F5:2 A5 ~G5:4 -:4""", 88)
    p.tune(reed, 4, """-:8 -:4 G4 B4 D5 G4 | E4:2 G4 C5:2 A4:3 B4:2 D5 B4 G4:4""", 70)
    for bar in range(6):
        p.tune(tres, bar, "G4 C5 E5 - C5 A4 - B4 D5 - B4 G4 - B4 D5 -", 74, legato=1.2)
        p.tune(tres, bar, "- C4 - - F4 - - G4 - - G4 - - G4 - -", 58, legato=1.2)
        p.tune(bass, bar, "C3:3 F2:3 F2 G2:4 D3:3 G2:2", 90)
    p.drum(drums, STICKS, "..X.X...X..X..X.", 66)
    p.drum(drums, SHAKE_DOWN, "x.xxx.xx", 40)
    p.drum(hands, QUINTO, "..X.....", 70)
    p.drum(hands, CONGA, "......xx", 72)
    p.drum(hands, TUMBA, "........ ...X....", 74)
    p.drum(hands, BONGO, "xoxoxo.o", 46)
    p.drum(hands, LOW_BONGO, "......x.", 58)
    p.drum(drums, BELL_LOW, "x.xox.xo", 36, at=4)
    return p


@piece
def andes():
    """A huayno's short-long step: a cane flute and panpipes, a tiny guitar strummed fast and a
    great drum."""
    p = Piece("andes", "Between the Peaks", 404, 8, 12, (2, 2, 24, 8))
    quena, pipes = p.part("recorder", 98, 50, 84), p.part("low recorder", 82, 88, 84)
    clay = p.part("ocarina", 64, 100, 84)
    small, bass, drums = p.part("strumstick", 84, 34), p.part("plucked bass", 92), p.part("drums", 98)
    second = """^G5:4 E5 D5 C5:2 | D5:2 E5 D5 C5 A4 G4:2 | ~A4:6 -:2"""
    p.tune(quena, 0, f"""A4:2 C5 D5 E5:2 D5 C5 | D5:2 C5 A4 ~G4:4 | A4:2 C5 D5 E5:2 G5 E5
        | ~D5:4 ~E5:4 | G5:2 A5 G5 E5:2 D5 C5 | D5:2 E5 D5 C5:2 A4 G4 | A4:2 C5 D5 C5:2 A4 G4
        | ~A4:6 -:2 | ^E5:4 D5 C5 ~A4:2 | {second}""", 88)
    p.tune(pipes, 4, """E5:2 E5 D5 C5:2 A4 G4 | A4:2 C5 A4 G4:2 E4 D4 | E4:2 G4 A4 G4:2 E4 D4
        | ~E4:6 -:2 | C5:4 A4 G4 E4:2 | E5:4 C5 A4 G4:2 | A4:2 C5 A4 G4 E4 D4:2 | ~E4:6 -:2""", 80)
    p.tune(clay, 9, second, 72)
    a, c, g, e = "E4 A4 C5 E5", "E4 G4 C5 E5", "D4 G4 B4 D5", "E4 G4 B4 E5"
    roots = {a: "A2 E3", c: "C3 G2", g: "G2 D3", e: "E2 B2"}
    chords = [a, c, c, g, c, g, a, a, a, c, e, a]
    for bar, chord in enumerate(chords):
        for j, v in ((0, 74), (2, 56), (3, 60), (4, 70), (6, 56), (7, 60)):
            strum(p, small, bar * 8 + j, chord, v, up=j % 2 == 1)
    p.pluck(bass, [roots[c] for c in chords], "0 - - - 1 - 0 -", 86, length=1.9)
    p.drum(drums, TAIKO, "X...x.x.", 88)
    p.drum(drums, FRAME_SHUT, "..xx..xx", 48)
    p.drum(drums, SHAKE_DOWN, "o.xxo.xx", 42)
    return p


@piece
def brazil():
    """A samba choro: a flute that never quite lands on the beat, a little guitar's offbeat chords,
    a wandering bass, tambourine and the big drum's second beat."""
    p = Piece("brazil", "Bay of January", 388, 16, 6, (2, 2, 24, 8))
    flute, small = p.part("flute", 104, 52), p.part("strumstick", 86, 88)
    bass, drums = p.part("plucked bass", 100, 58), p.part("drums", 118)
    bells, low = p.part("drums", 104, 34), p.part("drums", 96)
    p.tune(flute, 0, """- B4:2 D5:2 G5:2 F#5 E5:2 D5 B4 G#4:2 B4 D5
        | C5:3 E5:2 A5:3 G5 F#5:2 E5 D5 C5 A4 F#4
        | - B4:2 D5:2 B5:2 A5 G#5:2 F5 E5 D5:2 B4 G#4
        | A4 C5 E5 G5:2 E5 C5:2 B4 C5 D5 F#5:2 A5 C6:2
        | B5:2 G5 E5 C5:2 E5 G5 Bb5:2 G5 E5 C#5:2 E5 G5
        | D5:2 G5 B5:2 G5 D5 B4 A4 C5:2 F#5:2 E5 D5:2""", 86, legato=0.92)
    g, e, a, d = "D4 G4 B4 E5", "D4 G#4 B4 E5", "E4 G4 C5 E5", "D4 F#4 C5 E5"
    c, dim = "E4 G4 C5 E5", "E4 G4 Bb4 C#5"
    roots = ["G2 D3", "E2 B2", "A2 E3", "D3 A2", "G2 D3", "E2 B2", "A2 E3", "D3 A2",
             "C3 G2", "C#3 G2", "D3 G2", "D3 A2"]
    for i, chord in enumerate([g, e, a, d, g, e, a, d, c, dim, g, d]):
        at = i * 8
        for j, v in ((0, 58), (2, 66), (3, 54), (5, 70), (7, 62)):
            strum(p, small, at + j, chord, v, 0.6, up=j % 2 == 1)
        root, fifth = (key(n) for n in roots[i].split())
        coming = key(roots[(i + 1) % 12].split()[0])
        p.play(bass, at, 2.6, root, 84)
        p.play(bass, at + 3, 0.9, fifth, 66)
        p.play(bass, at + 4, 2.6, fifth, 90)
        p.play(bass, at + 7, 0.9, coming - 1 if coming > 40 else coming + 1, 72)
    p.drum(low, TAIKO, "o...X...", 92)
    p.drum(low, TUMBA, "x..x....", 54)
    p.drum(drums, TAMBOURINE, "x..x....", 50)
    p.drum(drums, JINGLE, ".xo.xoxo", 48)
    p.drum(drums, SHAKE_DOWN, "xoxo", 30)
    p.drum(bells, STICKS, "x.x.xx.x.x.x.xx.", 48)
    p.drum(bells, BELL_HIGH, "x..x......x.....", 40)
    p.drum(bells, BELL_LOW, "......x.x....x..", 42)
    return p


@piece
def plains():
    """A harp of the cattle plains in three against two, with maracas, a small guitar's strum and a
    marimba."""
    p = Piece("plains", "Long River Harp", 380, 6, 16, (3, 2, 24, 8))
    harp, marimba = p.part("harp", 112, 52, 40), p.part("marimba", 84, 90)
    lute, bass, drums = p.part("strumstick", 78, 30), p.part("plucked bass", 100), p.part("drums", 84)
    p.tune(harp, 0, """E5:2 C5:2 A4 C5 | D5:2 F5:2 A5 F5 | E5 D5 B4 G#4 B4 D5 | C5:2 A4:4
        | A5:2 E5:2 C5 E5 | F5 E5 D5 F5 A5:2 | G#5:2 E5:2 D5 B4 | A4:6
        | B4 D5 G5:2 F5 D5 | E5:2 G5:2 E5 C5 | F5 D5 A4 D5 F5 A5 | E5:4 C5:2
        | D5 F5 A5 F5 D5 A4 | C5 E5 A5 E5 C5 A4 | B4 E5 G#5 E5 D5 B4 | A4 C5 E5 A5:3""", 92,
           legato=1.8)
    a, d, e = "A2 E3 A3 C4 E4", "D3 A3 D4 F4 A4", "E2 B2 G#3 D4 E4"
    g, c = "G2 D3 G3 B3 F4", "C3 G3 C4 E4 G4"
    chords = [a, d, e, a, a, d, e, a, g, c, d, a, d, a, e, a]
    p.pluck(harp, chords, "0 - 2 3 2 -", 68, length=2.0)
    p.pluck(marimba, chords, "- 3 4 - 3 4", 60, at=0)
    p.pluck(bass, chords, "0 - - - 1 -", 90, length=1.8)
    for bar, chord in enumerate(chords):
        for j, v in ((0, 52), (2, 66), (3, 48), (5, 60)):
            for i, n in enumerate(chord.split()[2:]):
                p.play(lute, bar * 6 + j + i * p.seconds(0.01), 0.7, key(n) + 12, v, 0.002)
    p.drum(drums, RATTLE_DOWN, "X.xX.x", 62)
    p.drum(drums, RATTLE_UP, ".x..x.", 50)
    p.drum(drums, CONGA, "..x..x", 54)
    p.drum(drums, TUMBA, "X...x.", 60)
    return p


# --- Oceania ------------------------------------------------------------------------------------

@piece
def australia():
    """A didgeridoo's breathing pulse and clapsticks, heat standing over the plain, and a bird."""
    p = Piece("australia", "Red Country", 104, 4, 6, louder=3.5)
    pipe, sticks = p.part("didgeridoo", 108, 60, 36), p.part("drums", 88, 76, 52)
    haze, bird = p.part("bowed metal", 84, 40), p.part("ocarina", 66, 100, 104)
    sky = p.part("glasses", 58, 30)
    for bar in range(6):
        for at, length, v in ((0, 1.45, 104), (1.5, 0.45, 80), (2, 0.7, 98), (2.75, 0.2, 74),
                              (3, 0.95, 90)):
            p.play(pipe, bar * 4 + at, length, 37, v)
            # The cheeks push at the end of each breath.
            p.control(pipe, bar * 4 + at, 11, 88)
            p.control(pipe, bar * 4 + at + length * 0.6, 11, 122)
        if bar % 2:
            p.slide(pipe, bar * 4 + 3, 0, 120, 0.2)
            p.bend(pipe, min(bar * 4 + 3.96, p.end - 0.01), 0)
    p.drum(sticks, STICKS, "X.x.x.x.", 74, 0.5)
    p.drum(sticks, STICKS, "...............x", 60, 0.5)
    for at, names in ((0, "C#4 G#4"), (8, "B3 F#4"), (16, "C#4 G#4")):
        for n in names.split():
            p.play(haze, at, 7.6, n, 66)
    p.play(sky, 4, 7, "D#5", 60)
    p.play(sky, 14, 8, "G#5", 56)
    p.tune(bird, 1, """-:2 G#5:.25 B5:.25 ~F#5:.75 -:.75 | -:4 | -:1 C#5:.25 E5:.25 G#5:.5 B5:.25 G#5:.25 ~D#5:1.5
        | -:4 | -:.5 B5:.25 G#5:.25 ~C#5:1 -:2""", 80)
    return p


@piece
def pacific():
    """Slit drums that talk across each other, the surf, and two flutes blown from the nose."""
    p = Piece("pacific", "Outrigger", 472, 16, 8, louder=-1.5)
    flute, second = p.part("recorder", 90, 50, 80), p.part("low recorder", 84, 80, 80)
    drums, more = p.part("drums", 100, 40), p.part("drums", 96, 92)
    surf, low = p.part("gongs", 118, 64, 30), p.part("bass", 76)
    p.tune(flute, 0, """-:16 | ~D5:12 B4:4 | B4:8 A4:4 G4:4 | ~A4:16 | B4:4 D5:4 ~E5:8
        | D5:4 B4:4 ~A4:8 | B4:8 A4:4 G4:4 | ~G4:14 -:2""", 86)
    p.tune(second, 0, """-:16 | ~B4:12 G4:4 | G4:8 E4:4 D4:4 | ~D4:16 | G4:4 B4:4 ~C5:8
        | B4:4 G4:4 ~D4:8 | G4:8 E4:4 D4:4 | ~D4:14 -:2""", 80)
    for bar, root in enumerate("G2 G2 E2 D2 C2 G2 D2 G2".split()):
        p.play(low, bar * 16, 15, root, 64)
    p.drum(drums, SLIT_1, "x.xxx.xxx.xxx.x.", 58)
    p.drum(more, SLIT_3, "x..x..x.x..x..xx", 60)
    p.drum(more, SLIT_2, "..xx.xx...xx.xx.", 56)
    p.drum(drums, SLIT_4, "X.....x.X..x....", 88)
    p.drum(drums, LOG_LOW, "X.......x..x..x.", 86)
    p.drum(more, LOG_HIGH, "....x..x....x...", 76)
    p.drum(drums, TAIKO, "X...............", 84)
    p.play(surf, 0, 60, SURF, 60)
    p.play(surf, 64, 60, SURF, 60)
    return p


# --- everywhere else ----------------------------------------------------------------------------

@piece
def ice():
    """Bowed metal and rubbed glass, with a few struck notes falling between."""
    p = Piece("ice", "Shelf Light", 62, 4, 4, louder=3.0)
    bowed, glass = p.part("bowed metal", 96, 44), p.part("glasses", 80, 88)
    struck, strings = p.part("vibraphone", 90, 74), p.part("tremolo", 60, 36)
    low, surf = p.part("bass", 84), p.part("gongs", 84, 64, 60)
    for bar, (names, g, root, s) in enumerate((("B3 F#4 C#5", "F#5", "B1", "F#5"),
                                               ("G3 D4 B4", "D5", "G1", "F#5"),
                                               ("D4 A4 E5", "A5", "D2", "E5"),
                                               ("A3 E4 B4", "E5", "A1", "E5"))):
        for n in names.split():
            p.play(bowed, bar * 4, 3.9, n, 72)
        p.play(glass, bar * 4 + 1, 2.9, key(g) + 12 * (key(g) < 74), 66)
        p.play(low, bar * 4, 3.9, key(root), 62)
        p.play(strings, bar * 4, 3.9, s, 56)
    p.tune(struck, 0, """-:.5 F#5:.5 C#6:1.5 B5:.5 F#5 | -:.5 D5:.5 F#5 ~A5:2 | -:.5 E5:.5 A5 B5:.5 E5:1.5
        | -:.5 B5:.5 G#5 E5:2""", 70, legato=3.0)
    p.play(surf, 0, 9, SURF, 56)
    return p


@piece
def first_people():
    """Four notes on a bone flute, two stones and a skin drum: what there was before cities."""
    p = Piece("first_people", "Bone Flute", 100, 4, 6, louder=2.5)
    flute, drums, stones = p.part("recorder", 94, 54, 96), p.part("drums", 98, 64, 60), p.part("drums", 78, 90, 80)
    p.tune(flute, 0, """~E5:2 G5 ~E5 | ~A5:3 G5 | E5 G5 A5 ~B5 | A5:.5 G5:.5 ~E5v:2.5 -:.5
        | ~B5:2 A5 G5 | A5:.5 G5:.5 ~E5v:2.5 -:.5""", 86)
    p.drum(drums, FRAME, "X..x.x..", 88, 0.5)
    p.drum(drums, FRAME_SHUT, "......x.", 60, 0.5)
    p.drum(stones, STICKS, "x.x..x.x x.x.xx.x", 52, 0.5)
    p.drum(stones, BLOCK, "...x....", 44, 0.5)
    p.drum(drums, SHAKE_DOWN, "..x...x.", 40, 0.5, at=2)
    return p


@piece
def beasts():
    """The globe's waltz as animals would have it: crested duckbills call the tune, something
    enormous booms the bass, a predator answers, and small things chirp the time."""
    p = Piece("beasts", "Before Anyone", 96, 3, 8, (3, 2, 24, 8), louder=-2.0)
    one, two = p.part("horn beast", 104, 42), p.part("horn beast", 84, 92)
    boom, roar = p.part("booming beast"), p.part("roaring beast")
    small, other = p.part("small beast", 84), p.part("small beast", 76, 22)
    p.tune(one, 0, """~A3 D4 F4 | ~E4:3 | F4 E4 C#4 | ~D4:2 A3 | B3 D4 F4 | ~A4:2 G4
        | ~E4:2 C#4 | ~D4v:3""", 92)
    p.tune(two, 0, """D3:3 | ~A3:2 G3 | A3:3 | F3:2 E3 | ~D3:3 | ~D4:3 | A3:3 | ~A3v:3""", 80)
    for bar, name in enumerate("D1 A1 A1 D1 G1 G1 A1 D1".split()):
        p.play(boom, bar * 3, 3, name, 96)
        p.play(boom, bar * 3 + 2, 1, key(name) + (7 if key(name) < 32 else 0), 58)
    p.play(roar, 3.5, 3, "A2", 76)
    p.play(roar, 10, 3, "D2", 92)
    p.play(roar, 15.5, 3, "D3", 70)
    p.play(roar, 21, 3, "D2", 100)
    p.play(roar, 21.1, 3, "A2", 72)
    p.drum(small, key("A5"), "x..x.x x....x", 70, 0.5)
    p.drum(other, key("E5"), "..x.... .xx...", 62, 0.5)
    p.drum(other, key("D6") - 12, "......x...........", 58, 0.5)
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
