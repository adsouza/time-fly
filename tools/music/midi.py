"""Writes MIDI files, for the scripts that hold the game's music. Standard library only."""
import struct

NAMES = {"C": 0, "D": 2, "E": 4, "F": 5, "G": 7, "A": 9, "B": 11}
PPQ = 480


def key(name):
    """A MIDI key from a name such as "F#4" or "Bb3" (C4 is 60)."""
    accidental = name[1:-1]
    return (NAMES[name[0]] + accidental.count("#") - accidental.count("b")
            + 12 * (int(name[-1]) + 1))


class Score:
    """A piece as it is written. `channels` gives each channel's name, General MIDI program, level,
    pan and reverb send; `sections` its markers, as (bar, name); `bar` a bar's beats; `metre` the
    time signature's four bytes; `rng` the players' unevenness."""

    def __init__(self, title, channels, sections, bar, metre, rng):
        self.title, self.channels, self.sections = title, channels, sections
        self.bar, self.metre, self.rng = bar, metre, rng
        self.events = {c: [] for c in channels}  # channel: (tick, order, bytes)
        self.tempi = []  # (beat, beats a minute)

    def note(self, channel, beat, length, pitch, velocity, jitter=0.0):
        """One note. `jitter` (beats) is how far a hand might place it from the beat."""
        start = max(0.0, beat + self.rng.uniform(-jitter, jitter))
        on, off = round(start * PPQ), round((start + length) * PPQ)
        k = key(pitch) if isinstance(pitch, str) else pitch
        velocity = max(1, min(127, round(velocity)))
        self.events[channel].append((on, 2, bytes([0x90 | channel, k, velocity])))
        self.events[channel].append((max(off, on + 1), 0, bytes([0x80 | channel, k, 0])))

    def control(self, channel, beat, number, value):
        value = max(0, min(127, round(value)))
        self.events[channel].append((round(beat * PPQ), 1, bytes([0xB0 | channel, number, value])))

    def bend(self, channel, beat, cents):
        """Bends the channel's notes by `cents`, up to 200 either way."""
        value = max(0, min(16383, 8192 + round(cents / 200 * 8192)))
        self.events[channel].append((round(beat * PPQ), 1,
                                     bytes([0xE0 | channel, value & 0x7F, value >> 7])))

    def swell(self, channel, points):
        """Expression (CC 11) gliding through `points`, (bar, level) pairs."""
        last = None
        for (b0, v0), (b1, v1) in zip(points, points[1:]):
            steps = max(1, round((b1 - b0) * self.bar * 2))
            for i in range(steps):
                t = i / steps
                t = t * t * (3 - 2 * t)
                v = round(v0 + (v1 - v0) * t)
                if v != last:
                    self.control(channel, (b0 + (b1 - b0) * i / steps) * self.bar, 11, v)
                    last = v
        self.control(channel, points[-1][0] * self.bar, 11, points[-1][1])

    def write(self, path):
        def vlq(n):
            out = [n & 0x7F]
            while n := n >> 7:
                out.append(0x80 | n & 0x7F)
            return bytes(reversed(out))

        def track(events):
            data, now = b"", 0
            # Bends at one moment stay in the order they were written: the last one counts.
            def order(event):
                tick, rank, message = event
                return tick, rank, b"" if message[0] & 0xF0 == 0xE0 else message
            for tick, _, message in sorted(events, key=order):
                data += vlq(tick - now) + message
                now = tick
            data += vlq(0) + b"\xff\x2f\x00"
            return b"MTrk" + struct.pack(">I", len(data)) + data

        def meta(kind, data):
            return bytes([0xFF, kind]) + vlq(len(data)) + data

        first = [(0, 0, meta(3, self.title.encode())), (0, 0, meta(2, b"Time Fly, CC0-1.0")),
                 (0, 0, meta(0x58, bytes(self.metre))), (0, 0, meta(0x59, bytes([2, 0])))]
        first += [(round(b * PPQ), 1, meta(0x51, round(60e6 / bpm).to_bytes(3, "big")))
                  for b, bpm in self.tempi]
        first += [(b * self.bar * PPQ, 0, meta(6, name.encode())) for b, name in self.sections]
        tracks = [track(first)]
        for c, (name, program, level, pan, send) in self.channels.items():
            head = [(0, 0, meta(3, name.encode())), (0, 0, bytes([0xC0 | c, program]))]
            head += [(0, 0, bytes([0xB0 | c, n, v])) for n, v in ((7, level), (10, pan), (91, send))]
            tracks.append(track(head + self.events[c]))
        with open(path, "wb") as f:
            f.write(b"MThd" + struct.pack(">IHHH", 6, 1, len(tracks), PPQ) + b"".join(tracks))
