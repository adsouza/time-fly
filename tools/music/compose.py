"""Writes "Deep Time", the globe's score, as a MIDI file.

    python tools/music/compose.py crates/timefly_score/data/deep_time.mid

The game plays the MIDI file with its own instruments (`crates/timefly_score`); this script is
where the piece is edited. It needs only the standard library, and the same script always writes
the same bytes. The file is General MIDI, so it opens in any notation or music program too.

The piece is a fast, dizzy waltz (3/4, one beat a bar, 84 bars, about a minute and a half). It
starts at a run and never stops climbing: a sixteen-bar tune over a bass that slides down by
semitones, whose last chord tips it into the key a minor third higher. Four turns of that bring it
round to where it began, an octave up and faster:

    bars   0-3    a rush: the strings' pulse, a harp sweep
           4-19   D minor: the tune on flute and clarinet over a whirling piano
          20-35   F minor: low violins, the horn against them
          36-51   A flat minor: it drops away to the horn over trembling strings, then builds
          52-67   B minor: everyone, violins in octaves
          68-75   D major: the four keys again in a bar each, all major, up to the top
          76-83   it spins away upward and is gone

Two things make the giddiness. The whirl under the tune goes round every eight notes in bars of
six, so it never lands in the same place twice running; and the pulse swaps between two groups of
three and three groups of two from bar to bar.
"""
import random
import struct
import sys

PPQ = 480
BAR = 3  # beats

# Channels (0-based) and their General MIDI programs, level, pan and reverb send (CC 7, 10, 91).
PIANO, HARP, VIBES, VIOLINS, VIOLAS, CELLOS, BASS, FLUTE, CLARINET, HORN, TIMPANI, CYMBAL = (
    0, 1, 2, 3, 4, 5, 6, 7, 8, 10, 11, 12)
SHORT_LOW, SHORT_HIGH, TREMOLO = 13, 14, 15  # strings bouncing the bow, and trembling
CHANNELS = {
    PIANO: ("Piano", 0, 88, 60, 52),
    HARP: ("Harp", 46, 92, 84, 58),
    VIBES: ("Vibraphone", 11, 84, 40, 72),
    VIOLINS: ("Violins", 48, 88, 42, 66),
    VIOLAS: ("Violas", 41, 84, 74, 62),
    CELLOS: ("Cellos", 42, 104, 86, 56),
    BASS: ("Double bass", 43, 114, 72, 44),
    FLUTE: ("Flute", 73, 98, 54, 70),
    CLARINET: ("Clarinet", 71, 94, 70, 66),
    HORN: ("Horn", 60, 78, 44, 78),
    TIMPANI: ("Timpani", 47, 102, 66, 66),
    CYMBAL: ("Cymbal", 119, 70, 56, 72),
    SHORT_LOW: ("Short strings, low", 45, 96, 82, 40),
    SHORT_HIGH: ("Short strings, high", 45, 88, 40, 48),
    TREMOLO: ("Tremolo strings", 44, 84, 50, 66),
}

# Where the piece may be taken up again after an interruption (MIDI markers).
SECTIONS = [(0, "Rush"), (4, "D minor"), (20, "F minor"), (36, "A flat minor"), (52, "B minor"),
            (68, "D major"), (76, "Spinning away")]

NAMES = {"C": 0, "D": 2, "E": 4, "F": 5, "G": 7, "A": 9, "B": 11}
rng = random.Random(4600)


def key(name):
    """A MIDI key from a name such as "F#4" or "Bb3" (C4 is 60)."""
    accidental = name[1:-1]
    return (NAMES[name[0]] + accidental.count("#") - accidental.count("b")
            + 12 * (int(name[-1]) + 1))


class Score:
    def __init__(self):
        self.events = {c: [] for c in CHANNELS}  # channel: (tick, order, bytes)
        self.tempi = []  # (beat, beats a minute)

    def note(self, channel, beat, length, pitch, velocity, jitter=0.0):
        """One note. `jitter` (beats) is how far a hand might place it from the beat."""
        start = max(0.0, beat + rng.uniform(-jitter, jitter))
        on, off = round(start * PPQ), round((start + length) * PPQ)
        k = key(pitch) if isinstance(pitch, str) else pitch
        velocity = max(1, min(127, round(velocity)))
        self.events[channel].append((on, 2, bytes([0x90 | channel, k, velocity])))
        self.events[channel].append((max(off, on + 1), 0, bytes([0x80 | channel, k, 0])))

    def control(self, channel, beat, number, value):
        value = max(0, min(127, round(value)))
        self.events[channel].append((round(beat * PPQ), 1, bytes([0xB0 | channel, number, value])))

    def swell(self, channel, points):
        """Expression (CC 11) gliding through `points`, (bar, level) pairs."""
        last = None
        for (b0, v0), (b1, v1) in zip(points, points[1:]):
            steps = max(1, round((b1 - b0) * BAR * 2))
            for i in range(steps):
                t = i / steps
                t = t * t * (3 - 2 * t)
                v = round(v0 + (v1 - v0) * t)
                if v != last:
                    self.control(channel, (b0 + (b1 - b0) * i / steps) * BAR, 11, v)
                    last = v
        self.control(channel, points[-1][0] * BAR, 11, points[-1][1])

    def write(self, path):
        def vlq(n):
            out = [n & 0x7F]
            while n := n >> 7:
                out.append(0x80 | n & 0x7F)
            return bytes(reversed(out))

        def track(events):
            data, now = b"", 0
            for tick, _, message in sorted(events, key=lambda e: (e[0], e[1], e[2])):
                data += vlq(tick - now) + message
                now = tick
            data += vlq(0) + b"\xff\x2f\x00"
            return b"MTrk" + struct.pack(">I", len(data)) + data

        def meta(kind, data):
            return bytes([0xFF, kind]) + vlq(len(data)) + data

        first = [(0, 0, meta(3, b"Deep Time")), (0, 0, meta(2, b"Time Fly, CC0-1.0")),
                 (0, 0, meta(0x58, bytes([3, 2, 24, 8]))), (0, 0, meta(0x59, bytes([2, 0])))]
        first += [(round(b * PPQ), 1, meta(0x51, round(60e6 / bpm).to_bytes(3, "big")))
                  for b, bpm in self.tempi]
        first += [(b * BAR * PPQ, 0, meta(6, name.encode())) for b, name in SECTIONS]
        tracks = [track(first)]
        for c, (name, program, level, pan, send) in CHANNELS.items():
            head = [(0, 0, meta(3, name.encode())), (0, 0, bytes([0xC0 | c, program]))]
            head += [(0, 0, bytes([0xB0 | c, n, v])) for n, v in ((7, level), (10, pan), (91, send))]
            tracks.append(track(head + self.events[c]))
        with open(path, "wb") as f:
            f.write(b"MThd" + struct.pack(">IHHH", 6, 1, len(tracks), PPQ) + b"".join(tracks))


S = Score()


def line(channel, bar, bars, velocity, shift=0, legato=0.04, jitter=0.012, accent=6):
    """A melody: each bar a list of (pitch or None, beats). The first note of a bar leans a
    little, and the line rises and falls in loudness with its pitch, as a player would."""
    pitches = [key(p) for b in bars for p, _ in b if p]
    middle = sum(pitches) / len(pitches)
    for i, notes in enumerate(bars):
        beat = (bar + i) * BAR
        for j, (pitch, length) in enumerate(notes):
            if pitch:
                k = key(pitch) + shift
                v = velocity + (accent if j == 0 else 0) + 1.1 * (key(pitch) - middle)
                S.note(channel, beat, length + legato, k, v + rng.uniform(-3, 3), jitter)
            beat += length


def notes(text):
    return text.split()


# --- the material -------------------------------------------------------------------------------

# One turn, in D minor. The last chord is the next key's dominant.
TUNE = [
    [("A4", 1), ("D5", 1), ("F5", 1)], [("E5", 3)],
    [("F5", 1), ("E5", 1), ("C#5", 1)], [("D5", 2), ("A4", 1)],
    [("B4", 1), ("D5", 1), ("F5", 1)], [("A5", 2), ("G5", 1)],
    [("Bb4", 1), ("D5", 1), ("A5", 1)], [("C6", 2), ("Bb5", 1)],
    [("A5", 2), ("C6", 1)], [("G5", 2), ("E5", 1)],
    [("G5", 1.5), ("A5", 1.5)], [("Bb5", 1.5), ("A5", 1.5)],
    [("F5", 1), ("Bb5", 1), ("C6", 1)], [("C6", 2), ("Bb5", 1)],
    [("Db6", 1), ("C6", 1), ("Bb5", 1)], [("G5", 1), ("E5", 1), ("Db5", 1)],
]
# Each bar's chord, from its bass up.
CHORDS = [
    "D3 A3 D4 F4 A4 D5", "D3 A3 C4 E4 A4 E5", "C#3 A3 D4 F4 A4 C#5", "C3 A3 D4 F4 A4 C5",
    "B2 G3 B3 D4 F4 B4", "B2 G3 B3 D4 G4 A4", "Bb2 F3 Bb3 D4 F4 C5", "Bb2 F3 Bb3 D4 F4 C5",
    "A2 F3 A3 C4 F4 A4", "A2 E3 G3 C4 E4 G4", "G2 Eb3 G3 D4 G4 D5", "Eb3 G3 D4 F4 G4 D5",
    "C3 G3 Bb3 F4 G4 C5", "C3 G3 Bb3 F4 Bb4 C5", "C3 G3 Bb3 E4 G4 Db5", "E3 Bb3 Db4 E4 G4 Bb4",
]
# A slow line against the tune.
AGAINST = [
    [("A4", 3)], [("A4", 2), ("G4", 1)], [("A4", 3)], [("F4", 2), ("E4", 1)],
    [("D4", 3)], [("D4", 2), ("E4", 1)], [("F4", 3)], [("D4", 3)],
    [("C4", 2), ("F4", 1)], [("G4", 3)], [("D4", 3)], [("G4", 3)],
    [("F4", 3)], [("G4", 2), ("F4", 1)], [("E4", 3)], [("E4", 1), ("G4", 1), ("Bb4", 1)],
]
WHIRL = [1, 2, 3, 4, 5, 4, 3, 2]
SPIRAL = [0, 1, 2, 3, 4, 5, 4, 3, 2, 1]


def tones(bar, shift):
    return [key(p) + shift for p in notes(CHORDS[bar])]


def fold(k, low):
    """`k` in the octave from `low` up."""
    return low + (k - low) % 12


def grow(i, bars, a, b):
    return a + (b - a) * i / max(1, bars - 1)


def whirl(channel, bar, chords, start, end, step=0.5, shape=WHIRL, length=1.0, octave=0):
    """The chords broken up without a stop, round and round `shape` whatever the bar."""
    n = 0
    for i, chord in enumerate(chords):
        velocity = grow(i, len(chords), start, end)
        for j in range(round(BAR / step)):
            s = shape[n % len(shape)]
            lean = 10 if n % len(shape) == 0 else 5 if j == 0 else 0
            left = BAR - j * step
            S.note(channel, (bar + i) * BAR + j * step, min(length, left + 0.05),
                   chord[s] + octave, velocity + lean + 1.5 * s + rng.uniform(-4, 4), 0.01)
            n += 1


def pulse(bar, chords, start, end, high=True):
    """The strings' bouncing quavers: 3 + 3 in one bar, 2 + 2 + 2 in the next."""
    for i, chord in enumerate(chords):
        velocity = grow(i, len(chords), start, end)
        accents = (0, 3) if i % 2 == 0 else (0, 2, 4)
        low, fifth = fold(chord[0], 40), fold(chord[1], 45)
        for j in range(6):
            beat = (bar + i) * BAR + j * 0.5
            strong = j in accents
            v = velocity + (22 if j == 0 else 14 if strong else -8) + rng.uniform(-4, 4)
            S.note(SHORT_LOW, beat, 0.4, low if strong else fifth, v, 0.006)
            if high and not (j == 0):
                for s in ((3, 4) if strong else (2, 3)):
                    S.note(SHORT_HIGH, beat, 0.4, chord[s], v - 10, 0.008)


def bass(bar, chords, start, end, drum=None):
    """The bass's downbeats, and the drum's with them."""
    for i, chord in enumerate(chords):
        velocity = grow(i, len(chords), start, end)
        S.note(BASS, (bar + i) * BAR, 2.6, fold(chord[0], 30), velocity, 0.01)
        if drum and i % drum == 0:
            S.note(TIMPANI, (bar + i) * BAR, 2.5, fold(chord[0], 41), velocity - 4)


def held(channel, bar, chords, picks, velocity):
    """Some of each chord's notes held, one voice a pick; a voice that keeps its note ties it."""
    for pick in picks:
        spans = []
        for i, chord in enumerate(chords):
            if spans and spans[-1][0] == chord[pick]:
                spans[-1][2] += 1
            else:
                spans.append([chord[pick], bar + i, 1])
        for pitch, at, bars in spans:
            S.note(channel, at * BAR, bars * BAR, pitch, velocity + rng.uniform(-4, 4), 0.02)


def roll(bar, bars, pitch, start, end, step=0.25):
    """A drum roll, growing."""
    n = round(bars * BAR / step)
    for i in range(n):
        S.note(TIMPANI, bar * BAR + i * step, step, pitch, grow(i, n, start, end), 0.01)


def sweep(beat, beats, low, high, scale, velocity):
    """The harp drawn across its strings, up (or down) in `beats`, over the notes of `scale`."""
    pitches = [k for k in range(min(low, high), max(low, high) + 1) if k % 12 in scale]
    if high < low:
        pitches.reverse()
    for i, k in enumerate(pitches):
        S.note(HARP, beat + beats * i / len(pitches), 0.6, k, velocity + 14 * i / len(pitches), 0.004)


def scale_of(chord):
    return {k % 12 for k in chord}


def crash(bar, velocity):
    """The cymbal's roll takes 3.35 s to reach its height, which is to fall on `bar`."""
    bpm = next(t for b, t in reversed(TEMPI) if b <= bar)
    S.note(CYMBAL, bar * BAR - 3.35 * bpm / 60, 14, "C4", velocity)


TEMPI = ((0, 164), (4, 166), (12, 170), (19, 166), (20, 172), (28, 175), (34, 170), (36, 166),
         (44, 172), (48, 178), (51, 172), (52, 184), (60, 188), (66, 184), (67, 170), (68, 182),
         (72, 176), (75, 160), (76, 172), (80, 164), (82, 146), (83, 126))

# --- 0: a rush ----------------------------------------------------------------------------------

RUSH = [tones(i, 0) for i in (0, 0, 2, 3)]
pulse(0, RUSH, 48, 74)
bass(0, RUSH, 62, 76, drum=2)
held(TREMOLO, 0, [tones(0, 0)] * 4, (2, 4), 66)
sweep(0, 3, 38, 86, {2, 4, 5, 9, 0}, 52)
whirl(PIANO, 2, RUSH[2:], 40, 56)
sweep(3 * BAR, 3, 50, 88, {2, 4, 5, 7, 9, 0}, 54)

# --- 4: D minor, the tune on the winds ----------------------------------------------------------

ONE = [tones(i, 0) for i in range(16)]
line(FLUTE, 4, TUNE, 90, legato=0.03)
line(CLARINET, 4, TUNE, 80, shift=-12, legato=0.03)
whirl(PIANO, 4, ONE, 50, 62)
pulse(4, ONE, 44, 58, high=False)
pulse(12, ONE[8:], 46, 58)
bass(4, ONE, 60, 72, drum=4)
held(CELLOS, 4, ONE, (1,), 56)
held(VIOLAS, 8, ONE[4:], (2,), 56)
for i in range(0, 16, 2):
    S.note(VIBES, (4 + i) * BAR, 5, ONE[i][4], 48)
sweep(19 * BAR, 3, 52, 85, scale_of(ONE[15]), 50)

# --- 20: F minor, low violins -------------------------------------------------------------------

TWO = [tones(i, 3) for i in range(16)]
line(VIOLINS, 20, TUNE, 112, shift=-9, legato=0.1)
line(CELLOS, 20, TUNE, 84, shift=-21, legato=0.1)
line(HORN, 20, AGAINST, 70, shift=3)
whirl(PIANO, 20, TWO, 56, 66)
whirl(HARP, 20, TWO, 44, 54, step=0.25, shape=SPIRAL, length=0.5)
pulse(20, TWO, 54, 66)
bass(20, TWO, 72, 82, drum=2)
# The flute answers in the tune's long notes.
for bar, run in ((21, "E5 F5 G5 A5 C6 A5"), (25, "G5 A5 B5 A5 G5 F5"), (27, "D5 F5 G5 A5 Bb5 D6"),
                 (29, "C6 B5 G5 E5 G5 B5")):
    for j, pitch in enumerate(notes(run)):
        S.note(FLUTE, bar * BAR + j * 0.5, 0.55, key(pitch) + 3 - (12 if key(pitch) > 81 else 0),
               58 + 2 * j, 0.01)

# --- 36: A flat minor, dropping away and building -----------------------------------------------

THREE = [tones(i, -6) for i in range(16)]
line(HORN, 36, TUNE, 108, shift=-18, legato=0.06)
held(TREMOLO, 36, [[k + 12 for k in c] for c in THREE], (2, 3, 4), 70)
whirl(VIBES, 36, THREE[:8], 40, 46, octave=12, length=1.4)
whirl(PIANO, 36, THREE, 36, 66, octave=12)
bass(36, THREE, 56, 86)
pulse(40, THREE[4:8], 28, 46, high=False)
pulse(44, THREE[8:], 46, 76)
line(CLARINET, 44, TUNE[8:], 78, shift=-6, legato=0.03)
line(VIOLINS, 44, TUNE[8:], 84, shift=-6, legato=0.1)
held(VIOLAS, 44, THREE[8:], (2, 3), 64)
held(CELLOS, 44, THREE[8:], (1,), 64)
whirl(HARP, 44, THREE[8:], 42, 58, step=0.25, shape=SPIRAL, length=0.5, octave=12)
roll(50, 2, fold(key("Gb2"), 41), 24, 78)
sweep(51 * BAR, 3, 46, 90, scale_of(THREE[15]), 58)

# --- 52: B minor, everyone ----------------------------------------------------------------------

FOUR = [tones(i, -3) for i in range(16)]
line(VIOLINS, 52, TUNE, 104, shift=-3, legato=0.1)
line(VIOLINS, 52, TUNE, 84, shift=-15, legato=0.1)
line(FLUTE, 52, TUNE, 84, shift=-3, legato=0.03)
line(HORN, 52, AGAINST, 90, shift=-3)
line(CELLOS, 52, AGAINST, 76, shift=-15, legato=0.1)
held(TREMOLO, 52, FOUR, (3, 4), 72)
held(VIOLAS, 52, FOUR, (2, 3), 72)
whirl(PIANO, 52, FOUR, 66, 78, octave=12)
whirl(HARP, 52, FOUR, 50, 60, step=0.25, shape=SPIRAL, length=0.5, octave=12)
pulse(52, FOUR, 68, 82)
bass(52, FOUR, 88, 98, drum=1)
for i in range(1, 16, 2):  # the drum's cross-beats
    for beat in (1, 2):
        S.note(TIMPANI, (52 + i) * BAR + beat, 0.9, fold(FOUR[i][1], 41), 58)
roll(66, 2, fold(key("A2"), 41), 34, 92)
sweep(67 * BAR, 3, 49, 91, scale_of(FOUR[15]), 60)

# --- 68: D major, the four keys in a bar each, and the top --------------------------------------

BLAZE = [[key(p) for p in notes(c)] for c in (
    "D3 A3 D4 F#4 A4 D5", "F3 C4 F4 A4 C5 F5", "Ab2 Eb3 Ab3 C4 Eb4 Ab4", "B2 F#3 B3 D#4 F#4 B4",
    "D3 A3 D4 F#4 A4 D5", "D3 A3 D4 F#4 A4 D5", "D3 B3 E4 G#4 B4 E5", "D3 A3 D4 F#4 A4 D5")]
TOP = [[("A4", 1.5), ("D5", 1.5)], [("C5", 1.5), ("F5", 1.5)], [("Eb5", 1.5), ("Ab5", 1.5)],
       [("F#5", 1.5), ("B5", 1.5)], [("A5", 3)], [("D6", 3)], [("B5", 1.5), ("G#5", 1.5)],
       [("A5", 3)]]
line(VIOLINS, 68, TOP, 106, legato=0.12)
line(VIOLINS, 68, TOP, 90, shift=-12, legato=0.12)
line(FLUTE, 68, TOP, 88, legato=0.03)
line(HORN, 68, [[("A4", 3)], [("C5", 3)], [("Ab4", 3)], [("B4", 3)], [("A4", 3)],
                [("F#4", 1.5), ("A4", 1.5)], [("B4", 3)], [("A4", 3)]], 94)
held(VIOLAS, 68, BLAZE, (2, 3), 80)
held(CELLOS, 68, BLAZE, (0, 1), 84)
held(TREMOLO, 68, BLAZE, (3, 4), 76)
whirl(PIANO, 68, BLAZE, 78, 72, octave=12)
whirl(HARP, 68, BLAZE, 60, 58, step=0.25, shape=SPIRAL, length=0.5, octave=12)
pulse(68, BLAZE, 82, 78)
bass(68, BLAZE, 98, 92, drum=1)

# --- 76: spinning away --------------------------------------------------------------------------

LAST = [BLAZE[4], BLAZE[6]] * 3 + [BLAZE[4], BLAZE[4]]
whirl(PIANO, 76, LAST[:7], 62, 26, octave=12)
whirl(VIBES, 76, LAST[:6], 54, 38, octave=12, length=2)
whirl(HARP, 76, LAST[:4], 50, 32, step=0.25, shape=SPIRAL, length=0.5, octave=12)
pulse(76, LAST[:4], 50, 16)
held(TREMOLO, 76, LAST[:7], (4,), 64)
held(CELLOS, 76, LAST[:6], (0,), 64)
line(FLUTE, 77, [[("D5", 1.5), ("G#5", 1.5)], [("A5", 3)], [("B5", 1.5), ("G#5", 1.5)],
                 [("A5", 3)]], 66)
S.note(BASS, 76 * BAR, 17, "D2", 78)
S.note(TIMPANI, 76 * BAR, 3, "D3", 80)
sweep(82 * BAR, 4, 57, 93, {2, 4, 6, 9}, 30)

# --- loudness and time --------------------------------------------------------------------------

for channel in (VIOLINS, VIOLAS, CELLOS, BASS, TREMOLO, HORN, FLUTE, CLARINET):
    S.swell(channel, [
        (0, 70), (3, 96), (4, 84), (8, 96), (11, 104), (14, 98), (18, 112), (20, 92), (24, 102),
        (27, 112), (30, 102), (34, 120), (36, 66), (40, 82), (43, 78), (48, 104), (52, 112),
        (59, 122), (62, 112), (67, 127), (70, 118), (73, 127), (76, 92), (80, 62), (83, 16)])
crash(20, 50)
crash(52, 88)
crash(68, 100)

for bar, bpm in TEMPI:
    S.tempi.append((bar * BAR, bpm))

if __name__ == "__main__":
    S.write(sys.argv[1])
