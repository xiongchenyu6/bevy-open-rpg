"""Numbered notation (jianpu), a performer who phrases it, and the mix.

Notation: scale degree 1-7 or 0 for a rest, `b`/`#` before it, `'` up and `,` down an octave,
`:beats` (kept until changed), `~orn` ornaments (see instruments.sing and Part.PLUCK_ORN), `@vel`.
`( )` slurs, `/` takes a breath, `|` is only for the eye. `1+5+1'` plucks a chord.
"""
import re
from dataclasses import dataclass, field

import numpy as np

import instruments as ins
from dsp import SR, add, compress, db, hp, level, loudness, lp, pan, peak, reverb, rng, shelf, wrap

DEGREE = [0, 2, 4, 5, 7, 9, 11]
TOKEN = re.compile(r"(?P<acc>[b#]?)(?P<deg>[0-7])(?P<oct>[',]*)")


@dataclass
class Note:
    beat: float
    beats: float
    midi: float
    vel: float = 0.7
    orn: str = ""
    slur: bool = False  # tied into the next note by one bow or breath
    end: bool = False  # last note of a phrase


def midi_of(token, key):
    m = TOKEN.fullmatch(token)
    if not m:
        raise ValueError(f"bad note {token!r}")
    if m["deg"] == "0":
        return None
    shift = {"b": -1, "#": 1, "": 0}[m["acc"]]
    return key + DEGREE[int(m["deg"]) - 1] + shift + 12 * (m["oct"].count("'") - m["oct"].count(","))


def read(text, key, at=0.0, vel=0.7):
    """Text to notes. Returns (notes, beats)."""
    notes, beat, dur, slur = [], at, 1.0, False
    for tok in re.sub(r"(?<=\s)/", " / ", text.replace("(", " ( ").replace(")", " ) ")).split():
        if tok == "|":
            continue
        if tok == "(":
            slur = True
            continue
        if tok == ")":
            slur = False
            if notes:
                notes[-1].slur = False
            continue
        if tok == "/":
            if notes:
                notes[-1].end = True
            continue
        body, _, v = tok.partition("@")
        body, _, orn = body.partition("~")
        body, _, d = body.partition(":")
        if d:
            num, _, den = d.partition("/")
            dur = float(num) / float(den or 1)
        for k, part in enumerate(body.split("+")):
            m = midi_of(part, key)
            if m is not None:
                notes.append(Note(beat + (0.0 if len(body.split("+")) == 1 else 0.012 * k), dur, m, float(v or vel), orn, slur))
        beat += dur
    if notes:
        notes[-1].end = True
    return notes, beat - at


def phrase(notes, amount=1.0):
    """Shapes loudness: towards the top of each phrase and away from it, long notes with weight."""
    group = []
    for n in notes:
        group.append(n)
        if n.end:
            hi, lo = max(x.midi for x in group), min(x.midi for x in group)
            a, b = group[0].beat, group[-1].beat + 1e-6
            for x in group:
                height = (x.midi - lo) / max(hi - lo, 5)
                u = (x.beat - a) / (b - a) if b > a else 0
                arch = np.sin(np.pi * (0.15 + 0.75 * u))
                weight = 0.06 * min(x.beats, 2)
                x.vel *= 1 + amount * (0.16 * (height - 0.5) + 0.16 * (arch - 0.7) + weight - 0.05)
            group = []
    return notes


PRE = 1.0  # room before the first beat for grace notes, runs and early fingers


class Piece:
    def __init__(self, name, bpm, beats, key, room="hall", bar=4, rubato=()):
        self.name, self.bpm, self.beats, self.key, self.room, self.bar = name, bpm, beats, key, room, bar
        # tempo: `rubato` are (beat, factor) points; below 1 the music holds back
        grid = np.arange(0, beats + 32, 1 / 16)
        pts = sorted([(0, 1.0)] + list(rubato) + [(beats, 1.0)]) if rubato else [(0, 1.0)]
        b, f = np.array(pts, float).T
        step = 60 / bpm / np.interp(grid, b, f) / 16
        self.grid, self.time = grid, np.concatenate([[0], np.cumsum(step)[:-1]])
        self.length = float(np.interp(beats, grid, self.time))
        # a loop has to be a whole number of samples at 44.1 and 48 kHz
        k = round(self.length * 100) / 100 / self.length
        self.time *= k
        self.length *= k
        self.buses, self.notes, self.count = {}, {}, 0
        self.entrances = ()  # beats at which a fight may begin

    def sec(self, beat):
        return float(np.interp(beat, self.grid, self.time)) + PRE

    def bus(self, name, layer=0):
        n = int((PRE + self.length + 14) * SR)
        return self.buses.setdefault((name, layer), np.zeros((n, 2)))

    def log(self, part, layer, notes):
        self.notes.setdefault((part, layer), []).extend(notes)

    def play(self, part, text, at=0.0, vel=0.7, gain=1.0, place=0.0, octave=0, key=None, layer=0, wet=0.25,
             voice=None, shape=1.0, tight=0.008, late=0.0, ring=None, **opts):  # fmt: skip
        """Performs a line of notation (or a list of Note) with an instrument."""
        if isinstance(text, str):
            notes, used = read(text, (self.key if key is None else key) + 12 * octave, at, vel)
        else:
            notes = [Note(**{**n.__dict__, "beat": n.beat + at, "midi": n.midi + 12 * octave}) for n in text]
            used = max(n.beat + n.beats for n in notes) - at
        phrase(notes, shape)
        self.log(part, layer, notes)
        self.count += 1
        r = rng(self.count * 101 + len(notes))
        out = self.bus(f"{part}|{place}|{wet}", layer)
        name = voice or part
        if name in ins.VOICES:
            self._sing(name, notes, out, gain, place, r, tight, late)
        else:
            self._pluck(name, notes, out, gain, place, r, tight, late, ring, opts)
        return used

    def _sing(self, name, notes, out, gain, place, r, tight, late):
        group = []
        for n in notes:
            group.append(n)
            if n.slur:
                continue
            a = self.sec(group[0].beat) + r.normal(0, tight) + late
            line = []
            for k, g in enumerate(group):
                s = self.sec(g.beat) + (0 if k == 0 else r.normal(0, tight * 0.7)) + late - a
                e = self.sec(g.beat + g.beats * (0.985 if g.slur else 0.93)) + late - a
                line.append([max(s, 0.0), e, g.midi, min(g.vel, 0.98), g.orn])
            for k in range(len(line) - 1):
                line[k][1] = line[k + 1][0]
            y = ins.sing(name, [tuple(x) for x in line], seed=self.count * 13 + int(group[0].beat * 7))
            add(out, pan(y, place), a, gain)
            group = []

    # s slide up into the note, d slide down into it, u slide up after it, f slide down after it,
    # v vibrato, r roll, h harmonic, g upper grace, z quick run of strings up to it, l let ring
    def _pluck(self, name, notes, out, gain, place, r, tight, late, ring, opts):
        for k, n in enumerate(notes):
            a = self.sec(n.beat) + r.normal(0, tight) + late
            dur = self.sec(n.beat + n.beats) + late - a
            vel = float(np.clip(n.vel * r.normal(1, 0.045), 0.05, 0.99))
            hold = max(dur, 0.05) if ring is None else max(dur, ring)
            if "l" in n.orn:
                hold = max(hold, 3.5)
            bends = []
            if "s" in n.orn:
                bends = [(0.0, -2.0), (0.05, -2.0), (0.17, 0.0)]
            if "d" in n.orn:
                bends = [(0.0, 2.0), (0.06, 2.0), (0.18, 0.0)]
            if "u" in n.orn:
                bends = [(0.0, 0.0), (dur * 0.45, 0.0), (dur * 0.45 + 0.16, 2.0)]
            if "f" in n.orn:
                bends = [(0.0, 0.0), (dur * 0.5, 0.0), (dur * 0.5 + 0.2, -2.0)]
            o = dict(opts, bends=bends, turn=k)
            if name == "guqin":
                o["seed"] = self.count * 31 + k
            if "v" in n.orn:
                o["vib"] = {"zheng": 0.55, "guqin": 0.22}.get(name, 0.0)
            if "h" in n.orn:
                o["harmonic"] = True
            if "r" in n.orn and name == "pipa":
                o["roll"], hold = True, dur
            if "g" in n.orn:
                y = getattr(ins, name)(n.midi + 2, 0.10, vel * 0.6, turn=k)
                add(out, pan(y, place), a - 0.075, gain)
            if "z" in n.orn:  # sweep over the pentatonic strings below
                run = [m for m in range(int(n.midi) - 24, int(n.midi)) if (m - self.key) % 12 in (0, 2, 4, 7, 9)][-9:]
                for q, m in enumerate(run):
                    y = getattr(ins, name)(m, 1.6, vel * (0.25 + 0.05 * q), turn=q)
                    add(out, pan(y, place), a - (len(run) - q) * 0.042 - 0.01, gain)
            y = getattr(ins, name)(n.midi, hold, vel, **o)
            spread = np.clip((n.midi - 66) / 60, -0.25, 0.25) if name in ("zheng", "harp") else 0
            add(out, pan(y, float(np.clip(place + spread, -1, 1))), a, gain)

    def hit(self, name, pattern, at=0.0, step=0.5, vel=0.7, gain=1.0, place=0.0, layer=0, wet=0.2, times=1, speed=1.0, length=None, tight=0.005):
        """Percussion from a line of characters: `X` accent, `x` normal, `o` soft, `.` rest."""
        out = self.bus(f"{name}|{place}|{wet}", layer)
        self.count += 1
        r = rng(self.count * 7 + 1)
        line = pattern.replace(" ", "").replace("|", "")
        k = 0
        log = []
        for rep in range(times):
            for i, c in enumerate(line):
                if c == ".":
                    continue
                v = {"X": 1.0, "x": 0.72, "o": 0.42, "g": 0.25}[c] * vel
                v = float(np.clip(v * r.normal(1, 0.06), 0.05, 0.99))
                b = at + (rep * len(line) + i) * step
                y = ins.strike(name, v, k + int(r.integers(0, 2)), speed, length)
                add(out, pan(y, place), max(0, self.sec(b) + r.normal(0, tight)), gain)
                log.append(Note(b, step, 36, v))
                k += 1
        self.log(name, layer, log)

    def faders(self, layer=0, **moves):
        """The mix: moves parts by so many dB. `check.py balance` shows where each of them stands."""
        for part, move in moves.items():
            buses = [b for (name, on), b in self.buses.items() if on == layer and name.split("|")[0] == part]
            assert buses, f"nobody plays {part} in {self.name}"
            for b in buses:
                b *= db(move)

    def mix(self, layer=0, send=1.0):
        n = int((PRE + self.length + 14) * SR)
        dry, wet = np.zeros((n, 2)), np.zeros((n, 2))
        for (name, l), b in self.buses.items():
            if l != layer:
                continue
            w = float(name.rsplit("|", 1)[1])
            dry += b * (1 - 0.35 * w)
            wet += b * w
        tail = reverb(hp(wet, 160, 1), self.room, 1.0 * send, 0.0)[:n]
        return dry + tail

    def loop(self, layer=0, lufs=-20.0, send=1.0, master=True):
        x = np.roll(wrap(self.mix(layer, send), self.length), -int(PRE * SR), axis=0)
        return finish(x, lufs, circular=True) if master else x

    def once(self, lufs=-18.0, tail=3.0, send=1.0):
        x = self.mix(0, send)[int((PRE - 0.03) * SR) :][: int((self.length + tail) * SR)]
        k = int(min(tail, 2.5) * SR)
        x[-k:] *= np.linspace(1, 0, k)[:, None] ** 1.5
        return finish(x, lufs)


def finish(x, lufs, circular=False):
    """Bus treatment. A loop is processed with its own surroundings, so its ends still meet."""
    n, k = len(x), int(2.5 * SR)
    if circular:
        x = np.concatenate([x[-k:], x, x[:k]])
    x = hp(x, 32, 2)
    x = peak(x, 320, -1.2, 0.8)
    x = shelf(x, 9000, 1.5)
    x = x * db(-20 - loudness(x))
    x = compress(x, -20, 1.8, 0.02, 0.25)
    x = level(x, lufs)
    return x[k : k + n] if circular else x


# --- accompaniment helpers -----------------------------------------------------


def arp(chords, pattern, step=0.5, vel=0.5, accent=0.12):
    """Broken chords. `chords` is [("1, 5, 1 3", beats)], `pattern` indexes the chord's tones."""
    text = []
    for tones, beats in chords:
        tones = tones.split()
        n = int(round(beats / step))
        for i in range(n):
            p = pattern[i % len(pattern)]
            v = vel * (1 + accent if i % len(pattern) == 0 else 1.0)
            text.append("0:%g" % step if p is None else f"{tones[p % len(tones)]}:{step}@{v:.2f}")
        text.append("/")
    return " ".join(text)


def hold(chords, vel=0.5):
    """One voice of long notes: [("6,", 4), ...]."""
    return " ".join(f"{t}:{b}@{vel}" for t, b in chords)
