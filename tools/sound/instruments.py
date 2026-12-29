"""Playable instruments.

Recordings (VCSL and VSCO 2 CE, both CC0) are read at a pitch that may move all the time, so slides,
vibrato and grace notes are one continuous gesture. The guqin is a modal string model.
"""
import functools
import re

import numpy as np
from scipy.ndimage import uniform_filter1d

from dsp import SR, SRC, add, bp, db, decay, fade, hp, hz, load, lp, noise, peak, rng, shelf, sweep, wander, warp

NAMES = {"C": 0, "C#": 1, "D": 2, "D#": 3, "E": 4, "F": 5, "F#": 6, "G": 7, "G#": 8, "A": 9, "A#": 10, "B": 11}


def smooth(x, sigma, mode="nearest"):
    """Close to a Gaussian blur, at a cost that does not grow with its width."""
    for _ in range(3):
        x = uniform_filter1d(x, max(1, int(2 * sigma)), mode=mode)
    return x


def pitch_of(x, expected):
    """Measured pitch near the expected one, from the autocorrelation after the attack."""
    a = min(int(0.2 * SR), len(x) // 4)
    w = x[a : a + int(0.35 * SR)]
    w = w - w.mean()
    f = np.fft.rfft(w * np.hanning(len(w)), 4 * len(w))
    r = np.fft.irfft(np.abs(f) ** 2)
    lo, hi = int(SR / hz(expected + 1)), int(SR / hz(expected - 1)) + 2
    # several periods away the same error in lag means a smaller error in pitch
    k = max(1, min(8, int(0.06 * SR / hi)))
    lags = np.arange(lo * k, hi * k)
    i = lags[np.argmax(r[lags])]
    a, b, c = r[i - 1], r[i], r[i + 1]
    lag = i + 0.5 * (a - c) / (a - 2 * b + c - 1e-12)
    found = 69 + 12 * np.log2(SR * k / lag / 440)
    return found if abs(found - expected) < 1 else expected


class Zones:
    """Recordings of one instrument by pitch and loudness layer."""

    def __init__(self, folder, pattern, octave, layers=("",), flat=False):
        self.items, self.flat, self.layers = [], flat, layers
        for p in sorted((SRC / folder).glob("*.wav")):
            m = re.search(pattern, p.name)
            if not m:
                continue
            layer = m.groupdict().get("layer") or ""
            if layer in layers:
                name = 12 * (int(m["oct"]) + octave) + NAMES[m["note"].upper()]
                self.items.append((name, layers.index(layer), str(p.relative_to(SRC))))
        assert self.items, f"no recordings in {folder}"

    @functools.lru_cache(maxsize=None)
    def ready(self, path, name):
        x = load(path)
        tuned = pitch_of(x, name)
        if self.flat:  # even out the player's own swell; the score decides loudness
            e = np.sqrt(uniform_filter1d(x**2, int(0.25 * SR)) + 1e-12)
            top = np.percentile(e, 80)
            x = x / np.maximum(e, top * 0.12) * (1 - np.exp(-np.arange(len(x)) / (0.03 * SR)))
            x = x * 0.14
        else:
            x = x / np.abs(x[: int(0.4 * SR)]).max() * 0.5
        return x, tuned

    def pick(self, midi, vel, turn=0, reach=0):
        """A recording for this pitch. Those of pitches up to `reach` semitones further away take turns with it."""
        want = min(int(vel * len(self.layers)), len(self.layers) - 1)
        best = sorted(self.items, key=lambda z: (abs(z[0] - midi) + 1.5 * abs(z[1] - want), z[2]))
        near = [z for z in best if z[1] == best[0][1] and (z[0] == best[0][0] or abs(z[0] - midi) <= reach)]
        z = near[turn % len(near)]
        return self.ready(z[2], z[0])


@functools.lru_cache(maxsize=None)
def zones(name):
    z = "VCSL/Chordophones/Zithers/"
    c = "VCSL/Chordophones/Composite Chordophones/"
    w = "VCSL/Aerophones/Edge-blown Aerophones/"
    v = "VSCO-2-CE/"
    note = r"(?P<note>[A-Ga-g]#?)(?P<oct>\d)"
    return {
        "zheng": lambda: Zones(z + "Dan Tranh/Normal", note + r"_(?P<layer>mf|f|ff)_", 2, ("mf", "f", "ff")),
        "zheng_vib": lambda: Zones(z + "Dan Tranh/Vibrato", note + r"_vib_(?P<layer>mf|ff)_", 2, ("mf", "ff")),
        "zheng_roll": lambda: Zones(z + "Dan Tranh/Tremolo", note + r"_Trem", 2, flat=True),
        "pipa": lambda: Zones(c + "Strumstick/Finger", note + r"_(?P<layer>vl\d)", 2, ("vl1", "vl2", "vl3")),
        "harp": lambda: Zones(c + "Concert Harp", note + r"_(?P<layer>p|mp|mf|f)\d", 1, ("mf", "f")),
        "psaltery": lambda: Zones(z + "Psaltery, Bowed and Plucked/LongBow", note, 2, flat=True),
        "violin": lambda: Zones(v + "Strings/Solo Violin/Arco Vib", note + r"_(?P<layer>[pf])\.", 1, ("p", "f"), True),
        "violin_trem": lambda: Zones(v + "Strings/Solo Violin/Trem", note, 2, flat=True),
        "cello": lambda: Zones(v + "Strings/Cello Section/susvib", note + r"_(?P<layer>v\d)", 2, ("v1", "v3"), True),
        "cello_short": lambda: Zones(v + "Strings/Cello Section/spic", note + r"_(?P<layer>v\d)", 2, ("v1", "v2", "v3")),
        "cello_trem": lambda: Zones(v + "Strings/Cello Section/trem", note + r"_(?P<layer>v\d)", 2, ("v1", "v3"), True),
        "viola": lambda: Zones(v + "Strings/Viola Section/susvib", note + r"_(?P<layer>v\d)", 2, ("v1", "v3"), True),
        "violins": lambda: Zones(v + "Strings/Violin Section/susVib", note + r"_(?P<layer>v\d)", 2, ("v1", "v2", "v3"), True),
        "bass": lambda: Zones(v + "Strings/Solo Contrabass/SusVib", note + r"_(?P<layer>v\d)", 2, ("v1", "v3"), True),
        "bass_pizz": lambda: Zones(v + "Strings/Solo Contrabass/Pizz", note + r"_(?P<layer>v\d)", 2, ("v1", "v2", "v3")),
        "flute": lambda: Zones(v + "Woodwinds/Flute/susNV", note + r"_(?P<layer>v[23])", 2, ("v2", "v3"), True),
        "piccolo": lambda: Zones(v + "Woodwinds/Piccolo/Sus", note, 2, flat=True),
        "recorder": lambda: Zones(w + "Baroque Tenor Recorder/Sustain", note, 2, flat=True),
        "bass_recorder": lambda: Zones(w + "Baroque Bass Recorder/Sustain", note, 2, flat=True),
        "horn": lambda: Zones(v + "Brass/F Horn/sus", note + r"_(?P<layer>v\d)", 2, ("v1", "v2", "v3"), True),
        "trombone": lambda: Zones(v + "Brass/Tenor Trombone/sus", note + r"_(?P<layer>v\d)", 2, ("v1", "v3"), True),
        "glass": lambda: Zones("VCSL/Idiophones/Friction Idiophones/Wine Glasses/Sustains/Slow", note, 2, flat=True),
        "vibes": lambda: Zones("VCSL/Idiophones/Struck Idiophones/Vibraphone/Bowed", note, 2, flat=True),
        "chimes": lambda: Zones("VCSL/Idiophones/Struck Idiophones/Hand Chimes", note, 2),
    }[name]()


# --- plucked -----------------------------------------------------------------


def bend_curve(n, midi, bends):
    """Pitch in semitones at every sample; bends are (seconds, semitones from midi) points."""
    p = np.full(n, float(midi))
    if bends:
        t, v = np.array([(0, bends[0][1])] + list(bends), float).T
        s = np.interp(np.arange(n) / SR, t, v)
        p += smooth(s, 0.018 * SR, mode="nearest")
    return p


def touch(y, midi, turn):
    """No two strokes meet a string or a skin in quite the same spot: other overtones come out each time."""
    r = rng(turn * 101 + int(midi * 10))
    for low, high in ((2, 4), (5, 11)):
        y = peak(y, min(hz(midi) * r.uniform(low, high), 9000), r.uniform(-3.5, 2.5), 1.1)
    return y


def pluck(name, midi, dur, vel=0.6, bends=(), turn=0, bright=0.0, damp=0.18):
    """A recorded string. It rings for `dur` seconds and is then stopped by the hand."""
    x, tuned = zones(name).pick(midi, vel, turn, 2.5)
    n = int((dur + damp) * SR)
    y = touch(warp(x, 2 ** ((bend_curve(n, midi, bends) - tuned) / 12)), midi, turn)
    y = lp(y, 2600 + 13000 * min(1, vel + bright) ** 1.4, 1)
    return fade(y, 0.0005, damp) * vel**1.35 * 1.6


def zheng(midi, dur, vel=0.6, bends=(), vib=0.0, turn=0, **_):
    """Guzheng: a long steel string, pressed behind the bridge for bends and vibrato."""
    n = int((dur + 0.3) * SR)
    x, tuned = zones("zheng").pick(midi, vel, turn, 2.5)
    p = bend_curve(n, midi, bends)
    if vib:
        t = np.arange(n) / SR
        p += vib * np.clip((t - 0.16) / 0.25, 0, 1) * (0.5 + 0.5 * np.sin(2 * np.pi * (5.3 * t + 0.12 * np.sin(1.7 * t)) - 1.5)) * np.exp(-t / 2.2)
    y = touch(warp(x, 2 ** ((p - tuned) / 12)), midi, turn)
    y = peak(peak(y, 230, 2.5, 0.8), 2800, -2.0, 0.9)  # the big paulownia box, less bridge glare
    y = lp(y, 3000 + 12000 * vel**1.3, 1)
    return fade(y, 0.0005, 0.3) * vel**1.35 * 1.7


def pipa(midi, dur, vel=0.6, bends=(), roll=False, turn=0, **_):
    """Pipa: short bright string; `roll` is lunzhi, the five-finger tremolo."""

    def one(d, v, k):
        y = pluck("pipa", midi, min(d, 1.6), v, bends, k, 0.25, 0.05)
        y = y * (0.25 + 0.75 * np.exp(-np.arange(len(y)) / SR / 0.42))
        click = bp(noise(int(0.006 * SR), 400 + k, 0), 2200, 7500) * decay(int(0.006 * SR), 0.0015) * 0.05 * v
        y[: len(click)] += click
        return peak(peak(y, 520, 3, 1.1), 3300, 3.5, 1.0)

    if not roll:
        return one(dur, vel, turn)
    r = rng(int(midi * 10 + dur * 100))
    out, t, k = np.zeros(int((dur + 0.5) * SR)), 0.0, 0
    while t < dur - 0.03:
        u = t / dur
        swell = 0.55 + 0.45 * np.sin(np.pi * min(1, 0.15 + u * 0.9))
        finger = [1.0, 0.78, 0.84, 0.74, 0.9][k % 5]
        add(out, one(0.16, vel * swell * finger * r.uniform(0.92, 1.05), k), t + r.normal(0, 0.003))
        t += (0.074 - 0.012 * np.sin(np.pi * u)) * r.uniform(0.95, 1.05)
        k += 1
    return out


def harp(midi, dur, vel=0.5, turn=0, **_):
    return pluck("harp", midi, dur, vel, turn=turn, damp=0.5) * 0.9


def bass_pluck(midi, dur, vel=0.6, turn=0, **_):
    return lp(pluck("bass_pizz", midi, dur, vel, turn=turn, damp=0.12), 1800, 1) * 1.2


def spic(midi, dur, vel=0.6, turn=0, **_):
    """Low strings with the bow thrown at them."""
    x, tuned = zones("cello_short").pick(midi, vel, turn, 2.5)
    y = touch(warp(x, 2 ** ((midi - tuned) / 12)), midi, turn)
    return fade(lp(y, 1800 + 9000 * vel, 1), 0.001, 0.05) * vel**1.2 * 1.1


def guqin(midi, dur, vel=0.6, bends=(), harmonic=False, vib=0.0, seed=0, **_):
    """Guqin: silk-wrapped string on lacquered wood, stopped by a finger that slides audibly."""
    dur = max(dur, 1.2) + (2.5 if harmonic else 0.9)
    n = int(dur * SR)
    t = np.arange(n) / SR
    r = rng(int(midi * 7) + seed)
    p = bend_curve(n, midi, bends)
    if vib:
        p += vib * np.clip((t - 0.25) / 0.3, 0, 1) * np.sin(2 * np.pi * 4.6 * t + 0.5 * np.sin(2.3 * t)) * np.exp(-t / 1.8)
    f0 = float(hz(midi))
    phase = 2 * np.pi * np.cumsum(hz(p)) / SR
    y = np.zeros(n)
    where = 0.13 + r.uniform(-0.01, 0.01)
    count = min(int(9000 / f0), 34)
    for k in range(1, count + 1):
        stretch = np.sqrt(1 + 7e-5 * k * k)
        a = abs(np.sin(np.pi * k * where)) / k**0.72 * np.exp(-k * f0 / (2400 + 5600 * vel))
        if harmonic:
            a = np.exp(-0.95 * (k - 1)) * (1 if k < 5 else 0.3)
        tau = (3.4 if harmonic else 2.6) * (110 / f0) ** 0.35 / (1 + 0.15 * k + (k * f0 / 2900) ** 2)
        e = 0.62 * np.exp(-t / (tau * 0.30)) + 0.38 * np.exp(-t / tau)
        beat = 1 + 0.10 * np.sin(2 * np.pi * r.uniform(0.3, 1.1) * t + r.uniform(0, 6))
        y += a * e * beat * np.sin(phase * k * stretch + r.uniform(0, 6))
    y *= 1 - np.exp(-t / (0.0025 if not harmonic else 0.004))
    thump = sum(np.sin(2 * np.pi * f * t) * np.exp(-t / d) * g for f, d, g in ((92, 0.05, 0.5), (188, 0.035, 0.4), (310, 0.02, 0.25)))
    y = y * 0.5 + thump * vel * (0.08 if harmonic else 0.22)
    snap = bp(noise(n, int(midi) + seed, 0), 900, 3800, 1) * np.exp(-t / 0.006) * 0.05 * vel
    slide = np.abs(np.gradient(smooth(p, 0.01 * SR))) * SR
    rub = bp(noise(n, 77 + seed, -3), 700, 3600, 1) * smooth(np.minimum(slide / 24, 1), 0.01 * SR) * 0.022 * vel
    y = y + snap + rub
    y = peak(peak(peak(y, 110, -3, 0.8), 210, 2, 1.2), 480, 2.5, 1.4)
    return fade(lp(y, 6500, 1), 0.0005, 0.35) * vel**1.2 * 0.62


# --- sustained ---------------------------------------------------------------


class Voice:
    """How a bowed or blown instrument sounds and moves. `swell` is how far a note opens and closes;
    `pure` takes the overtones away from that multiple of the played pitch on."""

    def __init__(self, zone, glide=0.07, vib=(5.5, 0.12), delay=0.25, shape=None, air=0.0, attack=0.06, release=0.10, lag=0.0, inner=0.35, swell=0.35, pure=None):
        self.zone, self.glide, self.vib, self.delay, self.swell, self.pure = zone, glide, vib, delay, swell, pure
        self.shape, self.air, self.attack, self.release, self.lag, self.inner = shape, air, attack, release, lag, inner


def erhu_body(y):
    """A violin string heard through a small snakeskin-covered tube: nasal, no low body, little above 2 kHz."""
    y = hp(y, 260, 2)
    y = peak(peak(y, 470, 5.0, 1.6), 1450, 6.0, 1.4)
    y = np.tanh(y * 1.5) / 1.5
    return shelf(lp(y, 7200, 2), 2300, -12)


def xiao_body(y):
    return peak(lp(y, 5200, 1), 700, 1.5, 0.8)


def dizi_body(y):
    """The paper membrane over the dizi's extra hole buzzes with the upper harmonics."""
    e = np.sqrt(uniform_filter1d(y**2, 1200) + 1e-9)
    u = y / (e * 2.2)
    buzz = hp(np.tanh(4.0 * u + 1.2 * u * u), 2400, 2) * e
    return peak(y, 1700, 3, 1.0) + peak(bp(buzz, 2600, 9000, 1), 6300, 7, 0.9) * 2.4


VOICES = {
    "erhu": Voice("violin", 0.085, (5.4, 0.26), 0.22, erhu_body, 0.05, 0.07, 0.11, 0.012, 0.5, swell=1.0),
    "xiao": Voice("flute", 0.055, (4.6, 0.16), 0.40, xiao_body, 0.30, 0.09, 0.14, 0.015, 0.5, swell=1.2),
    "dizi": Voice("flute", 0.035, (5.4, 0.18), 0.28, dizi_body, 0.14, 0.035, 0.07, 0.0, 0.5, swell=1.2),
    "xun": Voice("bass_recorder", 0.07, (3.6, 0.16), 0.4, lambda y: lp(y, 1500, 1), 0.16, 0.11, 0.16, 0.02, 0.5, swell=1.0, pure=1.3),
    "tribal": Voice("recorder", 0.04, (6.2, 0.30), 0.12, lambda y: np.tanh(1.8 * peak(y, 1200, 4, 1)) / 1.5, 0.35, 0.04, 0.08, 0.0, 0.5, swell=0.7),
    "cellos": Voice("cello", 0.05, (5.0, 0.03), 0.4, None, 0.0, 0.16, 0.30),
    "violas": Voice("viola", 0.05, (5.0, 0.03), 0.4, None, 0.0, 0.18, 0.32),
    "violins": Voice("violins", 0.05, (5.2, 0.03), 0.4, None, 0.0, 0.16, 0.30),
    "basses": Voice("bass", 0.04, (4.6, 0.02), 0.4, lambda y: lp(y, 2500, 1), 0.0, 0.14, 0.28),
    "horns": Voice("horn", 0.03, (4.5, 0.01), 0.5, None, 0.0, 0.07, 0.20),
    "trombones": Voice("trombone", 0.03, (4.5, 0.01), 0.5, None, 0.0, 0.05, 0.15),
    "cellos_trem": Voice("cello_trem", 0.03, (5, 0.0), 0.5, None, 0.0, 0.12, 0.25),
    "glass": Voice("glass", 0.03, (3.0, 0.02), 0.6, lambda y: lp(y, 7000, 1), 0.0, 0.7, 1.4),
    "vibes": Voice("vibes", 0.03, (3.0, 0.0), 0.6, None, 0.0, 0.5, 1.2),
    "psaltery": Voice("psaltery", 0.04, (5.0, 0.06), 0.5, None, 0.0, 0.12, 0.3),
}


def sing(name, notes, seed=0):
    """One breath or bow: `notes` is [(start, end, midi, vel, ornaments)] in seconds from the phrase start.

    Ornaments: s slide in from below, d slide in from above, g upper grace, k lower grace, t trill,
    v deep vibrato, n no vibrato, f fall off at the end, w swell, m mordent.
    """
    v = VOICES[name]
    total = notes[-1][1] + v.release + 0.05
    n = int(total * SR)
    t = np.arange(n) / SR
    r = rng(seed + int(notes[0][2] * 3) + len(notes))
    pitch, depth, level = np.empty(n), np.zeros(n), np.zeros(n)
    last = None
    pts_t, pts_l = [0.0], [0.0]
    notes = [(0.0, *notes[0][1:]), *notes[1:]]
    for k, (a, b, m, vel, orn) in enumerate(notes):
        i, j = int(a * SR), n if k == len(notes) - 1 else int(notes[k + 1][0] * SR)
        seg, d = np.full(j - i, float(m)), b - a
        s = np.arange(j - i) / SR
        if last is not None and last != m:  # carry the finger from the note before
            g = min(v.glide * (1 + 0.10 * abs(m - last)), d * 0.45)
            seg += (last - m) * 0.5 * (1 + np.cos(np.pi * np.clip(s / g, 0, 1)))
        if "s" in orn:
            g = min(0.22, d * 0.5)
            seg -= 2.0 * (1 - np.clip(s / g, 0, 1)) ** 1.6
        if "d" in orn:
            g = min(0.2, d * 0.5)
            seg += 2.0 * (1 - np.clip(s / g, 0, 1)) ** 1.6
        if "g" in orn:
            seg += np.where(s < min(0.075, d * 0.3), 3.0 if m % 12 in (4, 9, 11) else 2.0, 0)
        if "k" in orn:
            seg -= np.where(s < min(0.075, d * 0.3), 2.0, 0)
        if "m" in orn:
            seg += np.where((s > 0.07) & (s < 0.14), 2.0, 0)
        if "t" in orn:
            rate = 6.2 + 1.5 * np.clip(s / max(d, 0.1), 0, 1)
            on = np.sin(2 * np.pi * np.cumsum(rate) / SR) > 0
            seg += np.where(on & (s > 0.10) & (s < d - 0.06), 2.0, 0)
        if "f" in orn:
            seg -= 3.0 * np.clip((s - (d - 0.16)) / 0.22, 0, 1) ** 1.5
        pitch[i:j] = seg
        long = np.clip((d - 0.3) / 0.6, 0, 1)
        w = 0 if "n" in orn or "t" in orn else (1.7 if "v" in orn else 1.0) * long
        depth[i:j] = w * np.clip((s - v.delay * (0.6 if "v" in orn else 1)) / 0.35, 0, 1)
        # every note breathes, the more the longer it is: some bloom early and die away, some grow into the next,
        # and what is held long is taken up once more
        s = v.swell * np.clip((d - 0.2) / 0.9, 0.2, 1)
        first, final = k == 0, k == len(notes) - 1
        top = 0.68 if "w" in orn else r.uniform(0.08, 0.72) if final else r.uniform(0.2, 0.85)
        opens = 0.6 if "w" in orn else (0.45 if first else 0.2) * r.uniform(0.3, 1.25) * np.clip(top / 0.3, 0.2, 1)
        closes = (0.5 if final else 0.22) * r.uniform(0.0, 1.35)
        pts_t += [a + min(0.05, d * 0.3), a + d * max(top, min(0.09 / d, 0.3))]
        pts_l += [vel * (1 - opens * s), vel * (1 + (0.2 if "w" in orn else r.uniform(0.0, 0.2)) * s)]
        if d > 1.2 and top < 0.6:
            again = r.uniform(top + 0.2, 0.86)
            pts_t += [a + d * (top + again) / 2, a + d * again]
            pts_l += [vel * (1 - r.uniform(0.1, 0.45) * s), vel * (1 + r.uniform(-0.25, 0.2) * s)]
        pts_t.append(a + d * 0.94)
        pts_l.append(vel * (1 - closes * s))
        last = m
    pitch = smooth(pitch, 0.008 * SR, mode="nearest")
    rate = v.vib[0] * (1 + 0.06 * (wander(n, 1.5, seed + 1) - 0.5) * 2)
    vib = np.sin(2 * np.pi * np.cumsum(rate) / SR + r.uniform(0, 6)) * v.vib[1] * smooth(depth, 0.03 * SR) * (0.6 + 0.8 * wander(n, 1.8, seed + 3))
    drift = (wander(n, 2.2, seed + 2) - 0.5) * 0.07
    pitch = pitch + vib + drift
    level = smooth(np.interp(t, pts_t + [total], pts_l + [pts_l[-1] * 0.7]), 0.022 * SR)
    level = 0.7 * (level / 0.7) ** (1 + 0.5 * v.swell) * (1 + 0.2 * v.swell)
    level *= 1 + 0.3 * v.swell * (wander(n, 4, seed + 4) - 0.5)  # no arm and no lung is quite steady
    if v.air > 0.1:
        level *= 1 + 0.5 * vib  # a flute's vibrato is made with the breath
    y = np.zeros(n)
    x_fade = 0.06
    for k, (a, b, m, vel, orn) in enumerate(notes):
        x, tuned = zones(v.zone).pick(m, min(vel, 0.99), k)
        first, final = k == 0, k == len(notes) - 1
        i = max(0, int((a - (0 if first else x_fade / 2)) * SR))
        j = n if final else min(n, int((notes[k + 1][0] + x_fade / 2) * SR))
        rate = 2 ** ((pitch[i:j] - tuned) / 12)
        start = 0.02 if first else v.inner + r.uniform(0, 0.25)
        room_left = len(x) / SR - start - 0.3
        if rate.sum() / SR > room_left:  # a note longer than the recording: stay in its middle
            x = np.concatenate([x[: int(len(x) * 0.8)], x[int(len(x) * 0.3) : int(len(x) * 0.8)][::-1], x[int(len(x) * 0.3) :]])
        s = warp(x, rate, start=start)
        k0 = int(x_fade * SR)
        if not first and len(s) > k0:
            s[:k0] *= np.sin(np.linspace(0, np.pi / 2, k0))
        if not final and len(s) > k0:
            s[-k0:] *= np.cos(np.linspace(0, np.pi / 2, k0))
        y[i:j] += s
    gate = np.clip(t / (v.attack * r.uniform(0.6, 1.8)), 0, 1) ** 0.8 * np.clip((total - 0.02 - t) / (v.release * r.uniform(0.7, 2.2)), 0, 1) ** 1.3
    # nothing below the played note belongs to it: room and mechanics of the recording
    y = sweep(sweep(y, hz(pitch) * 0.62, 0.7, "high"), hz(pitch) * 0.62, 0.7, "high")
    if v.pure:
        y = sweep(sweep(y, hz(pitch) * v.pure, 0.7, "low"), hz(pitch) * v.pure, 0.7, "low")
    # louder is brighter
    soft = lp(y, 1500, 1)
    y = soft + (y - soft) * np.clip(0.35 + 0.95 * level, 0, 1.15)
    if v.air:
        f = hz(pitch)
        w = noise(n, seed + 9, -2)
        breath = sweep(w, np.minimum(f * 2, 9000), 1.6) * 0.5 + sweep(w, np.minimum(f * 4.1, 12000), 1.2) * 0.4 + bp(w, 1800, 7000, 1) * 0.35
        onset = sum(np.exp(-np.maximum(t - a, 0) / 0.05) * (t >= a) for a, *_ in notes[:1])
        y = y + breath * v.air * 0.055 * (1 + 2.2 * onset)
    if v.shape:
        y = v.shape(y)
    return y * level * gate * 2.0


# --- struck ------------------------------------------------------------------

P1, P2 = "VSCO-2-CE/VSCO 1 Percussion/", "VCSL/Membranophones/Struck Membranophones/"
I2 = "VCSL/Idiophones/Struck Idiophones/"


@functools.lru_cache(maxsize=None)
def takes(folder, pattern):
    fs = sorted(str(p.relative_to(SRC)) for p in (SRC / folder).glob("*.wav") if re.search(pattern, p.name))
    assert fs, f"no takes for {pattern} in {folder}"
    return fs


KIT = {
    # name: layers from soft to loud (folder, pattern), playback speed, shaping
    "tanggu": ([(P1 + "drums/other/ethnic/giant/mallet", "_pp_"), (P1 + "drums/other/ethnic/giant/mallet", "_mf_"), (P1 + "drums/other/ethnic/giant/mallet", "_ff?_")], 0.92, lambda y: peak(y, 95, 3, 1)),
    "tanggu_edge": ([(P1 + "drums/other/ethnic/giant/sticks", "_(p|mp)_"), (P1 + "drums/other/ethnic/giant/sticks", "_(mf|f|fff)_")], 1.05, None),
    "tanggu_rim": ([(P1 + "drums/other/ethnic/giant", "rimshot")], 1.1, None),
    "hand": ([(P1 + "drums/other/ethnic/giant/hand", "_pp_"), (P1 + "drums/other/ethnic/giant/hand", "_mp_"), (P1 + "drums/other/ethnic/giant/hand", "_ff?_")], 1.12, None),
    "frame": ([(P2 + "Frame Drum", ".")], 0.9, None),
    "log": ([(P1 + "varWood/log_drum", r"\d_ppp_"), (P1 + "varWood/log_drum", r"\d_mp_"), (P1 + "varWood/log_drum", r"\d_ff_")], 0.8, None),
    "block": ([(P1 + "varWood", "^wood_click.*pp"), (P1 + "varWood", "^wood_click(2_mp|3|_mp|_f)")], 0.85, lambda y: hp(y, 350)),
    "clapper": ([(P1 + "varWood", "^claves_(pp|mp|mf)"), (P1 + "varWood", "^claves_(mf|ff)")], 0.72, lambda y: hp(y, 500)),
    "gong": ([(P1 + "varMetal/Gong", "hit_(ppp|pp|p)\\."), (P1 + "varMetal/Gong", "hit_(mp|mf)"), (P1 + "varMetal/Gong", "hit_(ff|fff)\\.")], 0.95, None),
    "smallgong": ([(P1 + "varMetal/Gong", "smack_light"), (P1 + "varMetal/Gong", "smack_[123]")], 2.3, lambda y: hp(y, 250)),
    "cymbal": ([(I2 + "Clash Cymbals 1", ".")], 1.0, None),
    "bell": ([("VSCO-2-CE/Miscellania Raw/Misc 2/NepaleseBells", "fx3_short_r0[24]")], 1.0216, lambda y: hp(y, 900)),  # a B exactly
    "fingerbell": ([(P1 + "varMetal/various", "Fing_Cymb")], 1.0, lambda y: hp(y, 1500, 3)),  # a G
    "shaker": ([(P1 + "varWood", r"^maraca\d")], 1.0, lambda y: hp(y, 1200)),
    "dagu": ([(P2 + "Bass Drum 3 - Legacy", r"^bdrum.*_(ppp|pp|p)_"), (P2 + "Bass Drum 3 - Legacy", r"^bdrum.*_(mp|mf|f)_"), (P2 + "Bass Drum 3 - Legacy", r"^bdrum.*_(ff|fff)_")], 0.9, lambda y: peak(np.tanh(1.6 * y) / 0.92, 600, 5, 0.6)),  # the stroke has to reach a phone's speaker too
}  # fmt: skip


def strike(name, vel=0.7, turn=0, speed=1.0, length=None):
    layers, base, shape = KIT[name]
    k = min(int(vel * len(layers)), len(layers) - 1)
    fs = takes(*layers[k])
    x = load(fs[turn % len(fs)])
    x = x / (np.abs(x).max() + 1e-9)
    y = warp(x, base * speed * (1 if "bell" in name else 1 + 0.02 * np.sin(turn * 2.4)))
    if "bell" not in name:
        y = touch(y, 50, turn)
    if shape:
        y = shape(y)
    y = lp(y, 2500 + 15000 * vel, 1)
    if length:
        y = fade(y[: int(length * SR)], 0, length * 0.5)
    return y * vel**1.4 * 0.8
