"""Effects. Each function returns the variations of one sound, dry and mono or stereo, starting at its attack.

What rings (blades, bells, ice) is modal synthesis; bodies, beasts, thunder and stone come from CC0 and
public-domain recordings that are cut, bent and layered.
"""
import numpy as np

import instruments as ins
from ambience import drop
from dsp import SR, add, bp, compress, db, decay, env, fade, hp, hz, limit, load, lp, noise, pan, peak, reverb, rng, shelf, sweep, wander, warp

P1 = "VSCO-2-CE/VSCO 1 Percussion/"
IDIO = "VCSL/Idiophones/Struck Idiophones/"
SUS = IDIO + "Suspended Cymbal 1/"
SLAP = IDIO + "Slapstick/"
SLAPS = ("slapstick_rr1.wav", "slapstick_quiet_rr2.wav", "slapstick_rr3.wav", "slapstick_rr2.wav", "slapstick_quiet_rr1.wav")
NPS = "nps/"


ANVIL = IDIO + "Anvil/Anvil_Hit{}_rr1_Mid.wav"


def blank(seconds):
    return np.zeros(int(seconds * SR))


def part(path, start=0.0, end=None, speed=1.0, trim=True):
    x = load(path, trim=trim)
    x = x[int(start * SR) : int(end * SR) if end else None]
    x = x / (np.abs(x).max() + 1e-9)
    return x if speed == 1.0 else warp(x, speed)


def modes(f, ratios, taus, gains, seconds, seed=0, split=0.0015):
    """Struck metal, glass or stone: decaying partials, each slightly doubled so that it shimmers."""
    r = rng(seed)
    t = np.arange(int(seconds * SR)) / SR
    y = np.zeros(len(t))
    for q, tau, g in zip(ratios, taus, gains):
        w = f * q
        if w > 17000:
            continue
        e = np.exp(-t / tau) * g
        y += e * (np.sin(2 * np.pi * w * t + r.uniform(0, 6)) + 0.6 * np.sin(2 * np.pi * w * (1 + split * r.uniform(0.4, 1.6)) * t + r.uniform(0, 6)))
    return fade(y, 0.0006, seconds * 0.4)


BLADE = (1, 1.94, 2.76, 3.71, 4.38, 5.40, 7.12, 8.93, 10.6, 13.3)  # bending both ways, and twisting
GLASS = (1, 2.32, 4.25, 6.63, 9.38)
BOWL = (1, 2.71, 5.15, 8.43)


def blade(f, seconds, seed, tail=0.5, bright=1.0):
    """A free steel bar. Where the blow lands decides which of its modes speak, so no two strokes ring alike."""
    r = rng(seed + 77)
    q = np.array(BLADE) * r.uniform(0.985, 1.015, len(BLADE))
    where = np.abs(np.sin(np.pi * np.arange(1, len(q) + 1) * r.uniform(0.18, 0.42)))
    low = np.where(q < 1.5, 0.4, 1)  # the hand on the hilt damps the slowest bending
    return modes(f, q, tail / q**0.4 * low**0.6, (0.15 + where) * low * np.where(q < 3, 1, bright) / q**0.2, seconds, seed, 0.006)


def swish(seconds, lo, hi, seed, peak_at=0.55, q=1.3, air=0.35):
    """Something cutting air: the pitch rises to the middle of the stroke and falls behind it."""
    n = int(seconds * SR)
    u = np.linspace(0, 1, n)
    e = np.where(u < peak_at, (u / peak_at) ** 2.2, np.clip((1 - u) / (1 - peak_at), 0, 1) ** 1.7)
    f = lo + (hi - lo) * e
    w = noise(n, seed, -1)
    return (sweep(w, f, q) + air * sweep(w, np.minimum(f * 2.7, 15000), 0.8)) * e


def thump(f, seconds, seed, drop_to=0.5, click=0.2):
    """A low body blow whose pitch falls."""
    n = int(seconds * SR)
    t = np.arange(n) / SR
    p = f * (drop_to + (1 - drop_to) * np.exp(-t / 0.045))
    y = np.sin(2 * np.pi * np.cumsum(p) / SR) * np.exp(-t / (seconds * 0.24))
    y = np.tanh(2.4 * y) * 0.75  # driven, so that small speakers have something to show
    return y * np.clip(t / 0.0015, 0, 1) + lp(noise(n, seed, -1), 1800) * np.exp(-t / 0.008) * click


def crackle(seconds, rate, seed, lo=1200, hi=9000, e=None):
    r = rng(seed)
    out = blank(seconds)
    for _ in range(int(seconds * rate)):
        at = r.uniform(0, seconds)
        v = r.uniform() ** 3 * (1 if e is None else np.interp(at / seconds, np.linspace(0, 1, len(e)), e))
        m = int(r.uniform(0.001, 0.007) * SR)
        g = bp(noise(m + 40, int(r.integers(1e9)), 0), r.uniform(lo, hi * 0.4), hi, 1) * decay(m + 40, m / SR / 3)
        add(out, g, at, v)
    return out


def master(x, top=-3.0, room=None, wet=0.12, squash=True, low=40):
    """Peaks to the same ceiling; `room` lets the sound sit in the scene."""
    x = fade(x, 0, 0.3 * len(x) / SR)
    if room:
        x = reverb(x, room, wet)
    x = shelf(hp(x, low, 1), 140, -5, high=False)
    x = x / (np.abs(x).max() + 1e-9)
    if squash:
        x = compress(x, -14, 2.2, 0.004, 0.09)
        x = x / (np.abs(x).max() + 1e-9)
    e = np.abs(x).max(1) if x.ndim == 2 else np.abs(x)
    last = len(e) - np.argmax(e[::-1] > 0.0035)
    return fade(x[: min(len(x), last + int(0.03 * SR))], 0.0003, 0.05) * db(top)


def takes(n, fn):
    return [fn(i) for i in range(n)]


# --- interface --------------------------------------------------------------------


def ui_move():
    return takes(4, lambda i: master(lp(part(P1 + f"varWood/wood_click_pp_{i % 3 + 1}.wav", 0, 0.12, 1.25 + 0.04 * i), 5200), -13, squash=False))


def ui_confirm():
    def one(i):
        y = blank(0.9)
        add(y, lp(ins.zheng(81, 0.5, 0.5, turn=i), 6500), 0.0, 1.0)
        add(y, lp(ins.zheng(86, 0.6, 0.55, turn=i + 1), 6500), 0.055, 1.1)
        return master(y, -9, "room", 0.10)

    return takes(2, one)


def ui_cancel():
    def one(i):
        y = blank(0.7)
        add(y, ins.zheng(74, 0.25, 0.42, turn=i), 0.0, 1.0)
        add(y, ins.zheng(69, 0.35, 0.40, turn=i), 0.06, 0.9)
        return master(lp(y, 3600), -11, "room", 0.08)

    return takes(2, one)


def grain(n, seed, rate):
    """Irregular clumps between 0 and 1: what makes rustling out of noise."""
    y = np.abs(lp(noise(n, seed, 0), rate))
    return np.minimum(y / np.percentile(y, 98), 1.2)


def paper(seconds, seed, strokes=2):
    """A sheet: many small crackles whose colour follows how fast the hand moves."""
    n = int(seconds * SR)
    e = sum(np.exp(-(((np.linspace(0, 1, n) - c) / 0.13) ** 2)) * g for c, g in ((0.22, 0.7), (0.62, 1.0))[:strokes])
    clumps = grain(n, seed, 90) ** 1.5
    y = sweep(noise(n, seed + 1, 0), 2300 + 3200 * e, 0.7) * e * (0.3 + 1.4 * clumps)
    return y + crackle(seconds, 160, seed + 2, 1800, 9000, e) * 1.2


def page():
    return takes(4, lambda i: master(hp(paper(0.30 + 0.03 * i, 300 + 7 * i), 700), -12, squash=False))


def panel_open():
    def one(i):
        y = blank(0.9)
        add(y, hp(paper(0.5, 340 + i), 500), 0, 1.0)
        add(y, part(P1 + "varWood/log_drum/slitdrum1_ppp_1.wav", 0, 0.4, 1.5), 0.30, 0.45)
        return master(y, -10, "room", 0.1)

    return takes(2, one)


def panel_close():
    def one(i):
        y = blank(0.6)
        add(y, hp(paper(0.32, 360 + i, 1), 500), 0, 0.9)
        add(y, part(P1 + "varWood/log_drum/slitdrum0_ppp_1.wav", 0, 0.4, 1.3), 0.14, 0.7)
        return master(y, -10, "room", 0.1)

    return takes(2, one)


def talk_open():
    """Someone turns to you: one soft guqin tone over cloth."""

    def one(i):
        y = blank(1.6)
        add(y, ins.guqin(57 + (0, 5)[i], 1.0, 0.45, harmonic=True, seed=i), 0.02, 1.0)
        add(y, ins.guqin(76 + (0, 5)[i], 0.8, 0.35, harmonic=True, seed=i + 5), 0.05, 0.45)
        add(y, swish(0.25, 500, 1500, 380 + i, 0.4, 0.7), 0, 0.03)
        return master(y, -11, "room", 0.14)

    return takes(2, one)


def choice():
    def one(i):
        y = blank(1.0)
        add(y, part(P1 + "varWood/wood_click3.wav", 0, 0.25, 0.9), 0, 0.6)
        add(y, ins.zheng(76, 0.8, 0.5, turn=i), 0.012, 0.8)
        return master(lp(y, 6000), -9, "room", 0.12)

    return takes(2, one)


# --- the road -------------------------------------------------------------------------


def step(kind, i):
    r = rng(400 + i * 13 + len(kind) * 101)
    y = blank(0.42)
    toe = r.uniform(0.060, 0.085)  # heel, then the ball of the foot
    for at, v in ((0.0, 1.0), (toe, r.uniform(0.35, 0.6))):
        s = int(r.integers(1e8))
        if kind == "stone":
            n = int(0.09 * SR)
            add(y, thump(r.uniform(120, 150), 0.10, s, 0.7, 0.1), at, 0.20 * v)
            add(y, bp(noise(n, s, -1), 700, 5200, 1) * decay(n, r.uniform(0.007, 0.011)), at, 0.34 * v)
            add(y, modes(r.uniform(900, 1250), (1, 1.72, 2.9), (0.012, 0.009, 0.006), (1, 0.7, 0.4), 0.06, s), at, 0.09 * v)
            if at:  # sole dragging over grit
                m = int(0.10 * SR)
                add(y, bp(noise(m, s + 1, 0), 2500, 8500, 1) * grain(m, s + 2, 140) * np.sin(np.linspace(0, np.pi, m)), at, 0.12)
        elif kind == "wood":
            k = part(P1 + f"varWood/log_drum/slitdrum0_ppp_{i % 2 + 1}.wav", 0, 0.3, r.uniform(0.62, 0.72))
            add(y, lp(k, 900), at, 0.6 * v)
            add(y, thump(r.uniform(150, 185), 0.12, s, 0.75, 0.25), at, 0.26 * v)
            add(y, bp(noise(1200, s, -1), 700, 5000, 1) * decay(1200, 0.006), at, 0.40 * v)
        elif kind == "grass":
            m = int(r.uniform(0.11, 0.16) * SR)
            e = np.sin(np.pi * np.linspace(0, 1, m) ** 0.55) ** 1.4
            blades = grain(m, s, 220) ** 1.6
            add(y, bp(noise(m, s + 1, -1.5), 900, 8000, 1) * e * blades, at, 0.26 * v)
            add(y, thump(r.uniform(85, 105), 0.10, s, 0.8, 0.05), at, 0.13 * v)
        elif kind == "water":
            m = int(r.uniform(0.16, 0.24) * SR)
            e = np.exp(-np.arange(m) / SR / 0.05) * np.clip(np.arange(m) / 250, 0, 1)
            add(y, sweep(noise(m, s, -2), np.linspace(1500, 480, m), 0.7) * e, at, 0.45 * v)
            for _ in range(int(r.integers(3, 7))):
                add(y, drop(int(r.integers(1e8)), r.uniform(420, 1300), r.uniform(0.010, 0.028)), at + r.uniform(0.02, 0.16), 0.22 * r.uniform(0.3, 1) * v)
    return master(y, -8 + r.uniform(-1.2, 0), squash=False, low=60)


def step_stone():
    return takes(6, lambda i: step("stone", i))


def step_wood():
    return takes(6, lambda i: step("wood", i))


def step_grass():
    return takes(6, lambda i: step("grass", i))


def step_water():
    return takes(6, lambda i: step("water", i))


def coin():
    """Bronze cash on a string."""

    def one(i):
        r = rng(500 + i)
        y = blank(0.9)
        t = 0.0
        for k in range(5 + i):
            y2 = modes(r.uniform(3300, 5200), (1, 1.51, 2.36, 3.1), (0.07, 0.05, 0.035, 0.02), (1, 0.8, 0.6, 0.3), 0.35, 510 + 9 * i + k, 0.006)
            add(y, y2, t, r.uniform(0.4, 1.0) * 0.93**k)
            t += r.uniform(0.028, 0.085)
        return master(y, -9, "room", 0.08, low=600)

    return takes(3, one)


def chest():
    """Iron latch, dry hinges, and what lies inside answers the light."""

    def one(i):
        y = blank(2.6)
        from ambience import creak

        add(y, part(ANVIL.format("1_v1"), 0, 0.2, 1.5), 0, 0.30)
        add(y, part(P1 + "varWood/log_drum/slitdrum0_mp_1.wav", 0, 0.4, 0.7), 0.03, 0.55)
        c = creak(520 + i, 0.55, 330)
        add(y, c / np.abs(c).max(), 0.14, 0.26)
        add(y, lp(part(P1 + "varWood/log_drum/slitdrum0_ff_1.wav", 0, 0.5, 0.5), 900), 0.70, 0.5)
        for k, m in enumerate((74, 76, 81, 83, 88)):
            add(y, modes(float(hz(m)), BOWL, (0.7, 0.35, 0.15, 0.08), (1, 0.35, 0.12, 0.05), 1.6, 530 + k), 0.72 + 0.075 * k, 0.12)
        return master(y, -6, "court", 0.14)

    return takes(2, one)


def gate():
    """The way on opens: stone grinds aside, a low gong."""
    y = blank(3.4)
    x = part(NPS + "nri-RockslideYOSE.mp3", 1.0, 3.2, 0.8, trim=False)
    add(y, bp(x, 60, 2600, 1) * env([(0, 0), (0.25, 1), (1.2, 0.7), (2.0, 0)], len(x)), 0, 0.8)
    add(y, thump(62, 0.8, 541, 0.7), 1.25, 0.9)
    add(y, part(P1 + "varMetal/Gong/gong_hit_p.wav", 0, 2.2, 0.9), 1.27, 0.5)
    return [master(y, -5, "cave", 0.12)]


def alert():
    """A foe has seen you: a wooden rattle tightening, then nothing."""

    def one(i):
        y = blank(1.5)
        t, gap = 0.0, 0.085
        for k in range(9):
            add(y, part(P1 + "varWood/claves_mf.wav", 0, 0.14, 0.52 + 0.010 * k), t, 0.30 + 0.07 * k)
            add(y, part(P1 + "varWood/log_drum/slitdrum1_mp_1.wav", 0, 0.12, 1.7 + 0.03 * k), t, 0.10 + 0.03 * k)
            t += gap
            gap *= 0.86
        add(y, lp(part(P1 + "varMetal/Gong/gong_smack_light1.wav", 0, 1.0, 1.25 + 0.08 * i), 4200, 2), t, 0.55)
        return master(hp(y, 180), -7, "court", 0.14)

    return takes(2, one)


def drink():
    y = blank(1.5)
    r = rng(560)
    for k in range(3):
        for j in range(7):
            add(y, drop(561 + 20 * k + j, 300 + 160 * k + 35 * j, 0.022), 0.08 + 0.21 * k + 0.018 * j, r.uniform(0.4, 0.9))
    add(y, part(P1 + "varWood/wood_click3.wav", 0, 0.2, 1.5), 0, 0.35)
    for k, m in enumerate((81, 83, 88)):
        add(y, modes(float(hz(m)), BOWL, (0.5, 0.25, 0.1, 0.05), (1, 0.3, 0.1, 0), 0.9, 590 + k), 0.72 + 0.06 * k, 0.22)
    return [master(y, -8, "room", 0.12)]


def token():
    """A stone tablet turned in the puzzle."""

    def one(i):
        y = blank(0.7)
        x = bp(noise(int(0.22 * SR), 600 + i, -2), 300, 2600, 1) * grain(int(0.22 * SR), 610 + i, 60) * env([(0, 0), (0.05, 1), (0.22, 0.3)], int(0.22 * SR))
        add(y, x, 0, 0.35)
        add(y, thump(170 + 12 * i, 0.12, 620 + i, 0.8, 0.5), 0.2, 0.6)
        add(y, modes(780 + 60 * i, (1, 1.72, 2.9), (0.05, 0.03, 0.02), (1, 0.6, 0.3), 0.2, 630 + i), 0.2, 0.28)
        return master(y, -8, "room", 0.12)

    return takes(3, one)


def solved():
    """The mechanism gives in: bells climb the scale, the last one stays."""
    y = blank(3.6)
    for k, m in enumerate((62, 69, 71, 74, 76, 81, 86)):
        t = 0.0 + 0.10 * k - 0.004 * k * k
        add(y, modes(float(hz(m)), BOWL, (1.6, 0.8, 0.3, 0.12), (1, 0.4, 0.16, 0.06), 2.8, 640 + k), t, 0.30 + 0.03 * k)
        add(y, ins.zheng(m, 1.6, 0.5, turn=k), t, 0.5)
    return [master(y, -6, "temple", 0.16)]


def failed():
    """The wheel slips back: wood falls, a low string sinks."""
    y = blank(1.8)
    for k, t in enumerate((0, 0.10, 0.17, 0.225)):
        add(y, part(P1 + "varWood/log_drum/slitdrum1_mp_1.wav", 0, 0.3, 0.95 - 0.12 * k), t, 0.7 - 0.1 * k)
    add(y, ins.guqin(45, 0.9, 0.7, bends=[(0, 0), (0.12, 0), (0.55, -5)], seed=3), 0.24, 1.2)
    return [master(y, -7, "room", 0.14)]


def breakthrough():
    """境界突破: breath gathers under the ribs, the bowl opens, everything rings."""
    y = np.zeros((int(5.6 * SR), 2))
    n = int(1.5 * SR)
    u = np.linspace(0, 1, n)
    for s, p in ((0, -0.7), (1, 0.7)):
        add(y, pan(sweep(noise(n, 660 + s, -1), 250 + 3200 * u**2.2, 2.4) * u**2.4, p), 0, 0.12)
    roll = part(SUS + "susCymb1_cresc_7.5s.wav", trim=False)
    c = int(np.argmax(np.convolve(np.abs(roll), np.ones(4000) / 4000, "same")))
    r0 = roll[max(0, c - n) : c]
    add(y, pan(r0 * np.linspace(0, 1, len(r0)) ** 1.5, 0.1), n / SR - len(r0) / SR, 0.30)
    hit = n / SR
    add(y, pan(part(P1 + "varMetal/Gong/gong_hit_mf.wav", 0, 3.8, 0.8), 0), hit, 0.55)
    add(y, pan(thump(58, 1.2, 663, 0.6), 0), hit, 0.8)
    for k, m in enumerate((50, 57, 62, 69, 74, 76, 81, 86)):
        add(y, pan(modes(float(hz(m)), BOWL, (2.4, 1.0, 0.4, 0.15), (1, 0.45, 0.2, 0.08), 3.8, 670 + k), -0.7 + 0.2 * k), hit + 0.045 * k, 0.16)
        add(y, pan(ins.zheng(m, 2.4, 0.6, turn=k), -0.7 + 0.2 * k), hit + 0.045 * k, 0.45)
    return [master(y, -4, "temple", 0.14)]


def splash_title():
    """Pressing start: the first stroke of the brush, and the big drum far off."""
    y = blank(3.2)
    add(y, swish(0.7, 350, 2300, 680, 0.35, 0.9), 0, 0.10)
    add(y, part("VCSL/Membranophones/Struck Membranophones/Bass Drum 3 - Legacy/bdrum_fff_rr1.wav", 0, 2.4, 0.85), 0.24, 0.9)
    add(y, ins.guqin(45, 1.8, 0.7, seed=9), 0.25, 0.7)
    add(y, ins.guqin(69, 1.8, 0.6, harmonic=True, seed=10), 0.42, 0.7)
    return [master(y, -5, "hall", 0.18)]


# --- steel and flesh ----------------------------------------------------------------------


def draw():
    """Steel leaves the scabbard: a scrape that climbs, then the free blade."""

    def one(i):
        y = blank(1.7)
        n = int((0.30 + 0.03 * i) * SR)
        u = np.linspace(0, 1, n)
        w = noise(n, 700 + i, 0) * (0.6 + 0.4 * np.sign(np.sin(2 * np.pi * np.cumsum(190 + 160 * u) / SR)))
        add(y, (sweep(w, 2100 + 3300 * u**1.4, 5) + 0.6 * sweep(w, 5200 + 4200 * u, 6)) * np.clip(u * 8, 0, 1) * (0.35 + 0.65 * u), 0, 0.28)
        add(y, blade(840 + 50 * i, 1.3, 710 + i, 0.6, 0.8), n / SR - 0.01, 0.07)
        add(y, swish(0.22, 900, 3600, 720 + i, 0.4), n / SR - 0.05, 0.10)
        return master(y, -7, "court", 0.14, low=300)

    return takes(2, one)


def whoosh():
    return takes(5, lambda i: master(swish(0.24 + 0.022 * i, 420 + 40 * i, 2900 - 220 * i, 730 + 3 * i, 0.55), -9, squash=False, low=150))


def flesh(i, weight, seed, crack=1.0):
    """A blow on a padded body: the crack of a whip, the knock of bone, and below them the weight."""
    y = blank(0.5)
    r = rng(seed + i)
    add(y, thump(92 + 9 * (i % 3), 0.24, seed + i, 0.5, 0.2), 0, 0.42 * weight)
    add(y, thump(r.uniform(210, 270), 0.12, seed + 40 + i, 0.7, 0.4), 0, 0.42)
    add(y, bp(part(P1 + f"drums/other/ethnic/giant/hand/{HAND[i % len(HAND)]}", 0, 0.35, 0.95), 170, 3500, 1), 0, 0.7 * weight)
    slap = part(SLAP + SLAPS[i % len(SLAPS)], 0, 0.22, r.uniform(0.62, 0.78))
    add(y, bp(slap, 350, 7500, 1), 0, 0.62 * crack)
    return y


def hit_light():
    def one(i):
        y = blank(0.9)
        add(y, flesh(i, 0.7, 740), 0, 1.0)
        add(y, swish(0.12, 2400, 6800, 750 + i, 0.15, 1.2), 0, 0.16)
        add(y, blade(1150 + 130 * i, 0.5, 760 + i, 0.12, 0.9), 0, 0.05)
        return master(y, -6, "court", 0.08)

    return takes(4, one)


def hit_heavy():
    def one(i):
        y = blank(1.4)
        add(y, flesh(i, 1.0, 770), 0, 1.1)
        add(y, part(P1 + f"drums/other/ethnic/giant/mallet/{MALLET[i % len(MALLET)]}", 0, 0.8, 0.8), 0, 0.7)
        add(y, blade(860 + 90 * i, 0.9, 780 + i, 0.26), 0.004, 0.07)
        add(y, part(ANVIL.format("2_v1"), 0, 0.5, 1.7 + 0.1 * i), 0.002, 0.10)
        add(y, swish(0.20, 1500, 5200, 785 + i, 0.12), 0, 0.14)
        return master(y, -4, "court", 0.10)

    return takes(4, one)


def hit_crit():
    """The clean cut: everything stops, one ring, the drum underneath."""

    def one(i):
        y = blank(2.2)
        add(y, blow(i), 0, 1.2)
        add(y, blade(1330 + 80 * i, 1.5, 790 + i, 0.55, 1.2), 0.0, 0.11)
        add(y, thump(52, 0.9, 795, 0.6, 0.0), 0.0, 0.6)
        add(y, bp(noise(int(0.12 * SR), 797 + i, -1), 500, 2600, 1) * decay(int(0.12 * SR), 0.03), 0.0, 0.5)
        add(y, part(P1 + "varWood/claves_ff.wav", 0, 0.1, 0.9), 0, 0.4)
        return master(y, -3, "hall", 0.12)

    return takes(3, one)


def blow(i):
    y = blank(1.0)
    add(y, flesh(i, 1.0, 770), 0, 1.0)
    add(y, part(P1 + f"drums/other/ethnic/giant/mallet/{MALLET[i % len(MALLET)]}", 0, 0.8, 0.75), 0, 0.8)
    return y


def hurt():
    """The hero takes it: duller, closer, cloth and breath rather than steel."""

    def one(i):
        y = blank(0.7)
        add(y, lp(flesh(i + 1, 0.9, 800, 0.8), 3000, 1), 0, 1.0)
        n = int(0.16 * SR)
        add(y, bp(noise(n, 810 + i, -2), 350, 2600, 1) * env([(0, 0.2), (0.02, 1), (0.16, 0)], n), 0.015, 0.34)
        return master(y, -5, "room", 0.10)

    return takes(4, one)


def rip(seconds, seed, lo=900, hi=7500):
    """Cloth tears thread by thread, faster and faster."""
    n = int(seconds * SR)
    u = np.linspace(0, 1, n)
    thread = np.cumsum(170 + 260 * u + 60 * wander(n, 40, seed)) / SR % 1
    return bp(noise(n, seed + 1, -0.5), lo, hi, 1) * (1 - thread) ** 2.5 * np.clip(u * 9, 0, 1) * (1 - u) ** 0.8


def claws():
    """Four claws through a sleeve, a hair's breadth one after the other."""

    def one(i):
        y = blank(0.7)
        for k, late in enumerate((0.002, 0.008, 0.012, 0.018)):
            add(y, rip(0.10 + 0.012 * k, 1320 + 5 * k + 30 * i, 700 + 260 * k, 5200 + 900 * k), late, 0.55 - 0.07 * k)
        add(y, swish(0.12, 1200, 5200, 1345 + i, 0.3, 1.2), 0, 0.20)
        add(y, lp(flesh(i + 2, 0.6, 1348 + i, 0.6), 2400, 1), 0.034, 0.45)
        add(y, crackle(0.22, 90, 1350 + i, 1200, 5000, (1, 0.4, 0.1)), 0.06, 0.14)
        return master(y, -6, "court", 0.08)

    return takes(3, one)


def bite():
    """Jaws snap to: bone on bone, then what was between them gives."""

    def one(i):
        y = blank(0.6)
        add(y, swish(0.07, 700, 2600, 1360 + i, 0.8, 1.0), 0, 0.16)
        add(y, part(P1 + "varWood/claves_ff.wav", 0, 0.10, 0.52 + 0.07 * i), 0.055, 0.55)
        add(y, part(P1 + f"varWood/log_drum/slitdrum{i % 3}_ff_1.wav", 0, 0.16, 1.5), 0.058, 0.45)
        add(y, thump(140, 0.14, 1364 + i, 0.5, 0.3), 0.055, 0.5)
        add(y, rip(0.12, 1367 + 3 * i, 600, 4200), 0.075, 0.40)
        return master(y, -6, "court", 0.08)

    return takes(3, one)


def souls():
    """Four souls are let go, one after the other, and wail their way across; it ends where they strike."""

    def one(i):
        y = blank(1.2)
        n = int(0.27 * SR)
        near = np.linspace(0.08, 1, n) ** 1.3 * np.clip((n - np.arange(n)) / (0.018 * SR), 0, 1)
        for k, m in enumerate(((69, 74, 66, 72), (71, 65, 76, 69))[i]):
            v = wail(0.5, m, 1380 + 7 * k + 40 * i, 5, 0.9)[:n] + 0.35 * sweep(noise(n, 1384 + 7 * k + 40 * i, -1), np.linspace(700, 2600, n), 4)
            add(y, v / np.abs(v).max() * near, 0.018 * k, 0.4)
        return master(y, -7, "cave", 0.16)

    return takes(2, one)


def parry():
    """Edge on edge: two blades of different length and a spray of sparks."""

    def one(i):
        y = blank(1.7)
        add(y, blade(980 + 60 * i, 1.4, 820 + i, 0.50, 1.1), 0, 0.09)
        add(y, blade(1310 + 40 * i, 1.4, 830 + i, 0.36, 1.0), 0.003, 0.08)
        add(y, part(ANVIL.format(("3_v2", "3_v1", "2_v2")[i]), 0, 0.7, 1.3 + 0.08 * i), 0, 0.55)
        n = int(0.18 * SR)
        add(y, hp(noise(n, 840 + i, 0), 4500) * decay(n, 0.03), 0, 0.10)
        add(y, thump(130, 0.15, 845 + i, 0.6), 0, 0.5)
        return master(y, -5, "court", 0.13)

    return takes(3, one)


def guard():
    """Setting the stance: sleeve, foot, breath held."""
    y = blank(1.0)
    add(y, swish(0.30, 300, 1300, 850, 0.45, 0.8), 0, 0.16)
    add(y, step("stone", 3), 0.16, 0.9)
    add(y, blade(760, 0.7, 852, 0.24, 0.5), 0.20, 0.03)
    return [master(y, -8, "court", 0.10)]


def shield():
    """护体: a bowl of air closes around the body."""
    y = blank(2.2)
    n = int(0.45 * SR)
    add(y, sweep(noise(n, 860, -1), np.linspace(380, 1500, n), 3) * np.linspace(0, 1, n) ** 2, 0, 0.10)
    for k, m in enumerate((50, 57, 62, 69)):
        add(y, modes(float(hz(m)), BOWL, (1.1, 0.5, 0.2, 0.1), (1, 0.4, 0.15, 0.05), 1.7, 861 + k), 0.36 + 0.02 * k, 0.32)
    return [master(y, -7, "temple", 0.14)]


def broken():
    """破绽: the enemy's stance shatters. Timber, stone, and a gong turned inside out."""
    y = blank(2.6)
    for k, t in enumerate((0, 0.035, 0.08, 0.15)):
        add(y, part(P1 + f"varWood/log_drum/slitdrum{k % 3}_ff_1.wav", 0, 0.5, 0.62 - 0.07 * k), t, 0.7 - 0.12 * k)
    x = rock(4.0, 1.15, 1.2)
    add(y, x * env([(0, 1), (0.3, 0.5), (1.1, 0)], len(x)), 0.02, 0.45)
    add(y, thump(74, 0.8, 871, 0.45, 0.5), 0, 0.6)
    add(y, part(P1 + "varMetal/Gong/gong_smack_low_1.wav", 0, 1.8, 1.2), 0.01, 0.5)
    add(y, crackle(0.5, 220, 872, 900, 7000, np.linspace(1, 0, 10)), 0.01, 1.0)
    return [master(y, -3, "court", 0.13)]


def ultimate():
    """合击/绝招: time holds its breath, then the drum."""
    y = np.zeros((int(2.5 * SR), 2))
    at = 0.30
    n = int(at * SR)
    u = np.linspace(0, 1, n)
    rev = part(P1 + "varMetal/Gong/gong_hit_mf.wav", 0, at)[::-1]
    add(y, pan(rev * np.linspace(0, 1, len(rev)) ** 1.6, 0), 0, 0.6)
    for s, p in ((0, -0.8), (1, 0.8)):
        add(y, pan(sweep(noise(n, 880 + s, -1), 300 + 5200 * u**2.2, 1.8) * u**2, p), 0, 0.17)
    add(y, pan(thump(56, 1.1, 883, 0.55, 0.3), 0), at, 1.0)
    add(y, pan(part(P1 + f"drums/other/ethnic/giant/mallet/{MALLET[0]}", 0, 1.4, 0.7), 0), at, 0.8)
    add(y, pan(blade(900, 1.8, 884, 0.9), 0.2), at, 0.06)
    return [master(y, -3, "hall", 0.14)]


def fall():
    """A body hits the ground: hips, then shoulders and head, then a limb; cloth flops and grit settles."""

    def one(i):
        y = blank(1.3)
        r = rng(885 + i)
        for k, (at, loud) in enumerate(((0.04, 1.0), (0.04 + r.uniform(0.075, 0.10), 0.62), (0.04 + r.uniform(0.21, 0.27), 0.24))):
            add(y, thump(r.uniform(76, 92) + 14 * k, 0.36, 890 + 7 * i + k, 0.55, 0.3), at, 0.75 * loud)
            add(y, lp(flesh(i + k, 0.8, 895 + i, 0.3), 1600, 1), at, 0.55 * loud)
            n = int(0.16 * SR)
            add(y, bp(noise(n, 899 + 7 * i + k, -2), 160, 2600, 1) * decay(n, 0.030), at, 0.42 * loud)
        n = int(0.45 * SR)
        add(y, bp(noise(n, 880 + i, -1), 500, 4200, 1) * grain(n, 881 + i, 60) * np.exp(-np.arange(n) / SR / 0.11), 0.05, 0.16)
        add(y, crackle(0.7, 55, 882 + i, 1500, 6500, (1, 0.5, 0.2, 0.05)), 0.10, 0.10)
        return master(y, -6, "court", 0.10)

    return takes(3, one)


def vanish():
    """A gust takes what is left of the beaten foe, and its shape comes apart in glass."""

    def one(i):
        y = blank(2.0)
        n = int(0.95 * SR)
        u = np.linspace(0, 1, n)
        add(y, sweep(noise(n, 892 + i, -1), 600 + 3600 * u**0.8, 1.4) * np.sin(np.pi * u**0.6) ** 1.4, 0, 0.16)
        add(y, sweep(noise(n, 894 + i, -1), 260 + 700 * u, 1.2) * np.sin(np.pi * u**0.5) ** 1.6, 0, 0.12)
        for k, step_up in enumerate(((0, 2, 7, 9, 12, 14, 19, 21), (0, 7, 2, 12, 9, 19, 14, 24))[i]):
            tone = modes(float(hz(74 + step_up)), GLASS, (0.34, 0.14, 0.06, 0.02, 0.01), (1, 0.3, 0.1, 0, 0), 0.8, 900 + k + 20 * i)
            add(y, tone, 0.10 + 0.065 * k, 0.055 * (1 - 0.06 * k))
        return master(y, -9, "court", 0.20)

    return takes(2, one)


def beaten():
    """The hero goes down: the breath leaves, the knees give, the body meets the stones and the sword rings out beside it."""
    y = blank(2.6)
    down = 0.40
    n = int(0.50 * SR)
    u = np.linspace(0, 1, n)
    add(y, sweep(noise(n, 990, -2), 1500 - 900 * u, 1.2) * np.sin(np.pi * u**0.7) ** 2, 0, 0.16)
    add(y, lp(flesh(2, 0.8, 985, 0.2), 1300, 1), down - 0.17, 0.40)
    for k, (at, loud) in enumerate(((0.0, 1.0), (0.09, 0.55))):
        add(y, thump(80 + 16 * k, 0.40, 986 + k, 0.55, 0.3), down + at, 0.95 * loud)
        add(y, lp(flesh(k + 3, 0.9, 988, 0.3), 1700, 1), down + at, 0.6 * loud)
    for k, (at, loud) in enumerate(((0.05, 1.0), (0.21, 0.5), (0.31, 0.26), (0.37, 0.14))):
        add(y, blade(690 + 35 * k, 1.3, 980 + k, 0.42, 0.7), down + at, 0.085 * loud)
        add(y, step("stone", k + 1), down + at, 0.45 * loud)
    return [master(y, -7, "court", 0.14)]


def flee():
    y = blank(1.2)
    for k in range(5):
        add(y, step("grass", k), 0.02 + 0.15 * k, 0.9 - 0.16 * k)
    add(y, swish(0.45, 350, 2100, 911, 0.3), 0, 0.10)
    return [master(y, -8, "court", 0.10)]


def heal():
    """Warm water and small bells, upwards."""

    def one(i):
        y = blank(2.6)
        for k, m in enumerate((62, 69, 71, 74, 76, 81)):
            add(y, modes(float(hz(m + 12)), BOWL, (0.9, 0.4, 0.15, 0.06), (1, 0.25, 0.06, 0.02), 1.8, 920 + k + 10 * i), 0.075 * k, 0.24)
            add(y, ins.harp(m, 1.5, 0.5, turn=k + i), 0.075 * k, 0.6)
        n = int(1.4 * SR)
        u = np.linspace(0, 1, n)
        add(y, sweep(noise(n, 935 + i, -1), 1800 + 3500 * u, 2) * np.sin(np.pi * u) ** 2, 0.1, 0.03)
        return master(y, -7, "temple", 0.16)

    return takes(2, one)


def sleeve_bell():
    """The small copper bell in the witch's sleeve: a flick of the wrist."""

    def one(i):
        y = blank(1.8)
        for k, (at, loud) in enumerate(((0.0, 0.35), (0.16, 0.5))[i % 2 :]):
            add(y, lp(ins.strike("bell", loud, k + i, 1, 1.6), 5000, 1), at)
        return master(y, -9, "court", 0.14)

    return takes(3, one)


def bless():
    """Strength given: two strings, a drum of the heart."""
    y = blank(2.0)
    for k, m in enumerate((50, 57, 62, 69, 74)):
        add(y, ins.zheng(m, 1.4, 0.65, turn=k), 0.05 * k, 0.8)
    add(y, thump(66, 0.5, 941, 0.8), 0.0, 0.8)
    add(y, thump(66, 0.5, 942, 0.8), 0.26, 0.6)
    return [master(y, -7, "court", 0.14)]


def curse():
    """Weakness, sleep, silence: strings sagging, breath from below."""
    y = blank(2.0)
    for k, m in enumerate((69, 68, 62)):
        add(y, ins.zheng(m, 1.3, 0.5, bends=[(0, 0), (0.15, 0), (0.9, -2.5)], turn=k), 0.09 * k, 0.8)
    n = int(1.4 * SR)
    u = np.linspace(0, 1, n)
    add(y, sweep(noise(n, 951, -2), 900 - 620 * u, 3.5) * np.sin(np.pi * u) ** 1.4, 0, 0.20)
    return [master(y, -8, "temple", 0.16)]


def poison():
    def one(i):
        y = blank(1.0)
        r = rng(960 + i)
        for k in range(11):
            add(y, drop(961 + k + 30 * i, r.uniform(180, 520), r.uniform(0.02, 0.045)), r.uniform(0, 0.55), r.uniform(0.3, 0.9))
        n = int(0.7 * SR)
        add(y, hp(noise(n, 975 + i, 0), 3800) * grain(n, 976 + i, 40) * env([(0, 0), (0.1, 1), (0.7, 0)], n), 0, 0.10)
        return master(y, -9, "room", 0.12)

    return takes(2, one)


def haze():
    """A throat full of roots breathes out: wet air, spores in it, and a groan from far below."""

    def one(i):
        y = blank(2.2)
        r = rng(1020 + i)
        n = int(1.7 * SR)
        u = np.linspace(0, 1, n)
        rattle = 0.65 + 0.35 * grain(n, 1021 + i, 24)
        breath = sweep(noise(n, 1023 + i, -1), 1700 - 1200 * u**0.7, 1.0) + 0.7 * sweep(noise(n, 1025 + i, -2), 460 - 200 * u, 3)
        add(y, breath * np.sin(np.pi * u**0.5) ** 1.5 * rattle, 0, 0.5)
        add(y, voice(BISON, (26.1, 6.2)[i], (27.6, 7.7)[i], 0.7, -3, 40, 700, 3), 0.08, 0.32)
        for k in range(14):
            add(y, drop(1030 + k + 30 * i, r.uniform(140, 420), r.uniform(0.03, 0.06)), r.uniform(0.15, 1.3), r.uniform(0.15, 0.5))
        return master(y, -8, "cave", 0.10)

    return takes(2, one)


# --- the five elements and the other five ------------------------------------------------------


# Seconds from a command to the loudest moment of what leads up to the blow. The spells of src/game/vfx/skills.rs
# land after 0.24 to 0.48 s, except for two that have their own sound, `swords` and `stars`.
GATHER = 0.36


def gathering(seconds=GATHER + 0.07, power=1.8):
    """Swells until the hand is thrown forward."""
    n = int(seconds * SR)
    t = np.arange(n) / SR
    return np.clip(t / GATHER, 0, 1) ** power * np.clip((seconds - t) / (seconds - GATHER), 0, 1) ** 1.2


def cast_sword():
    """The edge wakes, is drawn back and flies."""

    def one(i):
        y = blank(1.1)
        for k in range(3):
            add(y, blade(880 * (1 + 0.19 * k), 0.8, 1000 + k + 7 * i, 0.30, 0.8), 0.06 * k, 0.035)
        add(y, swish(GATHER + 0.05, 600, 4600, 1010 + i, GATHER / (GATHER + 0.05)), 0, 0.26)
        return master(y, -8, "court", 0.12, low=200)

    return takes(2, one)


def swords():
    """万剑: twelve swords wake in a fan, go out one after the other and stand in the stone; then the great one."""
    y = blank(2.0)
    r = rng(1015)
    for n in range(12):
        add(y, blade(1250 + 70 * n, 0.6, 1700 + n, 0.16, 0.8), 0.03 + 0.014 * n, 0.012 + 0.0008 * n)
        go = 0.36 + 0.032 * n
        add(y, swish(0.17, 900, 4200 + 160 * n, 1720 + n, 0.86), go, 0.024 + 0.002 * n)
        land = go + 0.17 + r.uniform(-0.004, 0.004)
        m = int(0.03 * SR)
        add(y, blade(1050 * r.uniform(0.85, 1.4), 0.5, 1740 + n, 0.10), land, 0.050 + 0.004 * n)
        add(y, bp(noise(m, 1760 + n, 0), 1500, 8000, 1) * decay(m, 0.004), land, 0.30)
        add(y, thump(r.uniform(110, 340), 0.05, 1770 + n, 0.7, 0.3), land, 0.10)
    add(y, blade(415, 1.2, 1780, 0.5, 0.6) * env([(0, 0), (0.2, 1), (1.2, 0.6)], int(1.2 * SR)), 0.44, 0.05)
    add(y, swish(0.24, 260, 3000, 1782, 0.92, 1.0), 0.66, 0.24)
    return [master(y, -7, "hall", 0.12, low=70)]


def hit_sword():
    def one(i):
        r = rng(1020 + i)
        y = blank(1.6)
        for k in range(5):
            t = 0.0 if k == 0 else 0.045 * k + r.uniform(-0.01, 0.01)
            add(y, swish(0.10, 2500, 7500, 1030 + k + 9 * i, 0.2, 1.4), t, 0.15 - 0.018 * k)
            add(y, blade(1000 * r.uniform(0.9, 1.35), 0.9, 1040 + k + 9 * i, 0.25), t, 0.07 - 0.01 * k)
        add(y, part(ANVIL.format(("2_v2", "1_v2", "3_v1")[i]), 0, 0.5, 1.9), 0.0, 0.16)
        add(y, flesh(i, 0.9, 1050), 0, 0.9)
        return master(y, -4, "court", 0.12)

    return takes(3, one)


def flame(seconds, seed, e):
    n = int(seconds * SR)
    flick = 0.55 + 0.8 * grain(n, seed, 11)
    return (sweep(noise(n, seed + 1, -3), 320 + 900 * e, 0.6) * 0.5 + bp(noise(n, seed + 2, -3), 90, 420, 1) * 0.5 + hp(noise(n, seed + 3, -1), 2500, 1) * 0.10) * e * flick


def cast_fire():
    def one(i):
        e = gathering(GATHER + 0.12, 1.5)
        y = flame(GATHER + 0.12, 1060 + 5 * i, e)[: len(e)] * 0.5
        y += crackle(GATHER + 0.12, 120, 1066 + i, 1500, 9000, e[::480])[: len(e)] * 0.7
        return master(np.concatenate([y, blank(0.4)]), -8, "court", 0.08)

    return takes(2, one)


def hit_fire():
    def one(i):
        n = int(1.8 * SR)
        e = np.exp(-np.arange(n) / SR / 0.36) * np.clip(np.arange(n) / (0.006 * SR), 0, 1)
        y = np.tanh(flame(1.8, 1070 + 5 * i, e) * 1.6)
        add(y, thump(68, 0.7, 1080 + i, 0.45, 0.6), 0, 1.1)
        add(y, crackle(1.5, 90, 1084 + i, 1100, 9000, np.linspace(1, 0.1, 12)), 0.05, 0.9)
        return master(y, -4, "court", 0.10)

    return takes(3, one)


def shards(seconds, count, seed, lo, hi, tau=0.09):
    r = rng(seed)
    y = blank(seconds + 0.6)
    for k in range(count):
        t = seconds * r.uniform() ** 2.2
        f = np.exp(r.uniform(np.log(lo), np.log(hi)))
        add(y, modes(f, GLASS, (tau, tau * 0.6, tau * 0.35, tau * 0.2, 0.01), (1, 0.6, 0.35, 0.15, 0.05), 0.4, seed + k, 0.003), t, r.uniform(0.15, 1) * (1 - 0.6 * t / seconds))
    return y


def cast_ice():
    def one(i):
        y = blank(1.1)
        r = rng(1100 + i)
        for k in range(18):  # frost creeping: quicker, higher
            u = k / 17
            f = 1500 * 2 ** (1.7 * u) * r.uniform(0.94, 1.06)
            add(y, modes(f, GLASS, (0.09, 0.05, 0.03, 0.02, 0.01), (1, 0.5, 0.3, 0.1, 0), 0.4, 1110 + k + 40 * i), GATHER * u**0.8, 0.05 + 0.12 * u**2)
        e = gathering()
        add(y, hp(noise(len(e), 1190 + i, 0), 5200) * e * grain(len(e), 1191, 90), 0, 0.14)
        return master(y, -9, "cave", 0.08, low=500)

    return takes(2, one)


def hit_ice():
    def one(i):
        y = shards(0.7, 34, 1200 + 50 * i, 1300, 6500)[: int(1.3 * SR)] * 0.35
        n = int(0.10 * SR)
        add(y, bp(noise(n, 1390 + i, 0), 1600, 11000, 1) * decay(n, 0.018), 0, 0.6)
        add(y, crackle(0.25, 260, 1394 + i, 1500, 11000, np.linspace(1, 0.2, 8)), 0, 1.0)
        add(y, thump(118, 0.25, 1396 + i, 0.6, 0.6), 0, 0.8)
        return master(y, -5, "cave", 0.10)

    return takes(3, one)


def arc(seconds, seed, density=60):
    """Current looking for a way: bursts of clipped noise at the edge of a buzz."""
    n = int(seconds * SR)
    r = rng(seed)
    gate = np.zeros(n)
    t = 0.0
    while t < seconds:
        m = int(r.uniform(0.002, 0.03) * SR)
        i = int(t * SR)
        gate[i : i + m] = r.uniform(0.3, 1)
        t += r.exponential(1 / density) + m / SR * 0.5
    buzz = np.sign(np.sin(2 * np.pi * np.cumsum(100 + 60 * wander(n, 30, seed + 1)) / SR)) * 0.4
    y = np.tanh((noise(n, seed + 2, 0) + buzz) * 2) * lp(gate, 900, 1)
    return bp(y, 900, 12000, 1)


def cast_thunder():
    def one(i):
        e = gathering(power=1.3)
        n = len(e)
        y = arc(n / SR + 0.01, 1400 + 5 * i, 90)[:n] * (0.12 + 0.88 * e) * 0.4
        y += bp(np.sign(np.sin(2 * np.pi * np.cumsum(np.linspace(55, 110, n)) / SR)), 80, 1400, 1) * e * 0.10
        return master(np.concatenate([y, blank(0.3)]), -9, "court", 0.10)

    return takes(2, one)


def hit_thunder():
    def one(i):
        y = blank(3.0)
        n = int(0.5 * SR)
        r = rng(1420 + i)
        tear = np.tanh(noise(n, 1421 + i, 0) * 2.5) * np.exp(-np.arange(n) / SR / 0.05)
        for _ in range(5):  # the main stroke and its branches
            add(tear, np.tanh(noise(1800, int(r.integers(1e8)), 0) * 2) * decay(1800, 0.011), r.uniform(0.01, 0.14), r.uniform(0.3, 0.8))
        add(y, bp(tear, 250, 13000, 1), 0, 0.7)
        start = (3.8, 12.4, 14.9)[i]
        roll = part(NPS + "nri-Thunder.mp3", start, start + 2.8, 1.0, trim=False)
        add(y, lp(roll, 1500) * env([(0, 0), (0.03, 1), (0.8, 0.8), (2.8, 0)], len(roll)), 0.02, 0.8)
        add(y, thump(60, 0.8, 1430 + i, 0.5, 0.4), 0, 1.0)
        return master(y, -3, "hall", 0.08)

    return takes(3, one)


def cast_wind():
    def one(i):
        e = gathering(GATHER + 0.10, 1.2)
        n = len(e)
        u = np.linspace(0, 1, n)
        spin = 0.5 + 0.5 * np.sin(2 * np.pi * (1.1 * u + 1.7 * u * u))
        y = sweep(noise(n, 1440 + i, -2), 380 + 1600 * u + 700 * spin, 3.0) * e * (0.55 + 0.45 * spin)
        y += sweep(noise(n, 1445 + i, -1), 900 + 1500 * u + 900 * spin, 18) * e * 0.35
        return master(np.concatenate([y, blank(0.4)]), -8, "court", 0.10)

    return takes(2, one)


def hit_wind():
    def one(i):
        y = blank(1.4)
        r = rng(1450 + i)
        for k in range(5):
            add(y, swish(r.uniform(0.13, 0.22), 700, r.uniform(3200, 6500), 1460 + k + 10 * i, 0.25, 1.6), 0.055 * k if k else 0, 0.34 - 0.045 * k)
        n = int(0.9 * SR)
        add(y, sweep(noise(n, 1490 + i, -2), np.linspace(1600, 260, n), 1.4) * np.exp(-np.linspace(0, 4, n)), 0, 0.30)
        add(y, thump(105, 0.25, 1495 + i, 0.6, 0.2), 0, 0.7)
        return master(y, -5, "court", 0.10)

    return takes(3, one)


def rock(start, seconds, speed):
    x = part(NPS + "nri-RockslideYOSE.mp3", start, start + seconds * speed, speed, trim=False)
    return hp(x, 70)


def cast_earth():
    def one(i):
        e = gathering(power=1.3)
        x = rock(0.6 + 2.2 * i, len(e) / SR + 0.05, 0.7)[: len(e)]
        y = lp(x, 900) * e + bp(noise(len(e), 1500 + i, -4), 40, 170, 1) * e * 0.35
        for k in range(4):
            add(y, step("stone", k), 0.06 + 0.085 * k, 0.12 + 0.07 * k)
        return master(np.concatenate([y, blank(0.3)]), -7, "court", 0.08)

    return takes(2, one)


def hit_earth():
    def one(i):
        y = blank(2.0)
        add(y, thump(58, 0.9, 1510 + i, 0.45, 0.8), 0, 0.75)
        x = rock((3.6, 5.1, 6.4)[i], 1.5, 0.8)
        add(y, x * np.exp(-np.arange(len(x)) / SR / 0.42), 0, 1.0)
        add(y, bp(part(SLAP + SLAPS[i], 0, 0.3, 0.5), 300, 5000, 1), 0, 0.5)
        add(y, crackle(0.45, 160, 1516 + i, 900, 6000, np.linspace(1, 0.1, 9)), 0.01, 0.9)
        r = rng(1520 + i)
        for k in range(9):  # debris
            f = r.uniform(320, 1300)
            add(y, modes(f, (1, 1.72, 2.9), (0.03, 0.02, 0.01), (1, 0.7, 0.4), 0.12, 1530 + k + 20 * i), 0.18 + 0.9 * r.uniform() ** 1.4, 0.16 * r.uniform(0.3, 1))
        return master(y, -3, "court", 0.10)

    return takes(3, one)


def cast_water():
    def one(i):
        y = blank(1.0)
        r = rng(1550 + i)
        for k in range(18):
            u = k / 17
            add(y, drop(1560 + k + 40 * i, 240 + 700 * u * r.uniform(0.7, 1.3), r.uniform(0.018, 0.04)), (GATHER - 0.03) * u**0.85, 0.10 + 0.24 * u)
        e = gathering()
        add(y, sweep(noise(len(e), 1640 + i, -2), 350 + 1100 * np.linspace(0, 1, len(e)), 1.4) * e, 0, 0.26)
        return master(y, -8, "court", 0.10)

    return takes(2, one)


def hit_water():
    def one(i):
        y = blank(1.7)
        n = int(1.4 * SR)
        t = np.arange(n) / SR
        e = np.exp(-t / 0.20) * np.clip(t / 0.004, 0, 1) + 0.35 * np.exp(-(((t - 0.36) / 0.16) ** 2))  # up, and down again
        add(y, sweep(noise(n, 1650 + i, -1.5), 2600 * np.exp(-t / 0.35) + 480, 0.6) * e, 0, 0.6)
        r = rng(1660 + i)
        for k in range(30):
            add(y, drop(1670 + k + 40 * i, r.uniform(300, 1700), r.uniform(0.01, 0.035)), 0.05 + 1.0 * r.uniform() ** 1.5, 0.22 * r.uniform(0.2, 1))
        add(y, thump(88, 0.35, 1790 + i, 0.55, 0.3), 0, 0.9)
        return master(y, -4, "court", 0.10)

    return takes(3, one)


def cast_wood():
    from ambience import creak

    def one(i):
        e = gathering(power=1.0)
        y = np.concatenate([bp(noise(len(e), 1802 + i, -1), 1700, 8500, 1) * grain(len(e), 1800 + i, 40) * e * 0.35, blank(0.4)])
        c = creak(1804 + i, GATHER + 0.02, 360)
        add(y, c / np.abs(c).max(), 0, 0.32)
        return master(y, -8, "court", 0.10)

    return takes(2, one)


def hit_wood():
    def one(i):
        y = blank(1.3)
        add(y, part(P1 + f"varWood/log_drum/slitdrum{i}_ff_1.wav", 0, 0.7, 0.72), 0, 0.8)
        add(y, crackle(0.35, 120, 1810 + i, 700, 6000, np.linspace(1, 0, 8)), 0, 1.3)
        n = int(0.8 * SR)
        add(y, bp(noise(n, 1815 + i, -1), 1500, 8000, 1) * grain(n, 1816 + i, 40) * np.exp(-np.linspace(0, 4.5, n)), 0.02, 1.0)
        add(y, thump(100, 0.3, 1820 + i, 0.6, 0.4), 0, 0.8)
        return master(y, -5, "court", 0.10)

    return takes(3, one)


def cast_radiance():
    def one(i):
        y = blank(1.5)
        for k, m in enumerate((74, 76, 81, 86, 88, 93)):
            add(y, modes(float(hz(m)), BOWL, (0.7, 0.3, 0.12, 0.05), (1, 0.4, 0.15, 0.05), 1.2, 1830 + k + 10 * i), GATHER / 5 * k, 0.08 + 0.035 * k)
        add(y, part(P1 + "varMetal/various/bell_tree_woodscrape1.wav", 0, 0.9, 1.6), 0, 0.10)
        return master(y, -9, "temple", 0.14, low=250)

    return takes(2, one)


def stars():
    """星落: stars come down round the foe, faster and faster, each with its own bell; the last one is large."""
    y = blank(2.4)
    n = int(0.75 * SR)
    add(y, hp(noise(n, 1840, 0), 5000) * grain(n, 1841, 14) ** 2 * np.sin(np.pi * np.linspace(0, 1, n)), 0, 0.05)
    for k, m in enumerate((81, 86, 83, 88, 86, 93, 88, 95, 93, 98, 95, 100, 98, 93, 105)):
        land = 0.40 + 0.60 * (k / 15) ** 0.75
        f = int(0.17 * SR)
        add(y, sweep(noise(f, 1842 + k, -1), np.linspace(5200, 1500, f), 9) * np.linspace(0, 1, f) ** 2, land - 0.17, 0.05 + 0.004 * k)
        add(y, modes(float(hz(m)), GLASS, (0.17, 0.09, 0.05, 0.02, 0.01), (1, 0.6, 0.35, 0.15, 0.05), 0.8, 1860 + k), land, 0.08 + 0.004 * k)
    n = int(0.40 * SR)
    u = np.linspace(0, 1, n)
    add(y, sweep(noise(n, 1880, -1), 6500 * (0.09 ** u), 1.6) * u**2.4, 0.62, 0.60)
    return [master(y, -7, "temple", 0.12, low=120)]


def hit_radiance():
    def one(i):
        y = blank(2.6)
        for k, m in enumerate((62, 69, 74, 81, 86, 88, 93)):
            add(y, modes(float(hz(m)), BOWL, (1.3, 0.6, 0.25, 0.1), (1, 0.6, 0.3, 0.12), 2.2, 1850 + k + 10 * i), 0.006 * k, 0.26 - 0.02 * k)
        n = int(0.5 * SR)
        add(y, hp(noise(n, 1880 + i, 0), 3500) * decay(n, 0.07), 0, 0.16)
        add(y, thump(82, 0.4, 1884 + i, 0.6, 0.2), 0, 0.8)
        return master(y, -5, "temple", 0.13)

    return takes(2, one)


def cast_dark():
    def one(i):
        e = gathering()
        n = len(e)
        u = np.linspace(0, 1, n)
        y = sweep(noise(n, 1890 + i, -3), 160 + 420 * u, 2.4) * e * 0.8
        for k in range(3):  # voices below words
            y += sweep(noise(n, 1893 + k + 9 * i, 0), wander(n, 12, 1896 + k, 500, 2400), 9) * wander(n, 9, 1899 + k) ** 2 * e * 0.2
        rev = part(P1 + "varMetal/Gong/gong_scrape_1.wav", 0, n / SR)[::-1]
        y = np.concatenate([y, blank(0.9)])
        add(y, rev * np.linspace(0, 1, len(rev)), 0, 0.22)
        return master(y, -8, "cave", 0.10)

    return takes(2, one)


def hit_dark():
    def one(i):
        y = blank(2.2)
        n = int(1.4 * SR)
        t = np.arange(n) / SR
        add(y, np.tanh(5 * np.sin(2 * np.pi * np.cumsum(42 + 105 * np.exp(-t / 0.16)) / SR)) * np.exp(-t / 0.35), 0, 0.42)
        add(y, part(P1 + "varMetal/Gong/gong_smack_low_1.wav", 0, 1.6, 0.8 + 0.06 * i), 0, 0.7)
        add(y, sweep(noise(n, 1910 + i, -1), 2600 * np.exp(-t / 0.22) + 260, 2.2) * np.exp(-t / 0.35), 0, 0.9)
        add(y, wail(1.2, 43 + 2 * i, 1915 + i, -9, 0.4), 0.02, 0.40)
        return master(y, -4, "cave", 0.11)

    return takes(3, one)


# --- beasts ------------------------------------------------------------------------------------
# Each has a roar for meeting it, and two short cries that are over when its blow lands.

BEAR, BISON, GATOR = NPS + "yell-YELLGrizzlyBearVocalizations20160520Android1.mp3", NPS + "yell-YELLMM8K2005918Bison.mp3", NPS + "nri-AlligatorEVER1.mp3"
FOX, ELK, WOLF, RAVEN = NPS + "yell-YELLMJ23200837redfox.mp3", NPS + "yell-ElkBugle1.mp3", NPS + "yell-YELLWolves20160111T20ms2.mp3", NPS + "yell-RavenBlackSandBasin.mp3"
STEAM = NPS + "yell-NorrisPorcelainBasinFumerole.mp3"


def voice(path, start, end, speed=1.0, bend=0.0, lo=60, hi=9000, drive=1.0):
    """A stretch of an animal's voice, slowed to the size of the beast; bend moves the pitch along the cry."""
    x = load(path, trim=False)[int(start * SR) : int(end * SR)]
    x = x / np.abs(x).max()
    n = int(len(x) / speed)
    curve = speed * 2 ** (bend * np.sin(np.pi * np.linspace(0, 1, n)) / 12)
    y = bp(warp(x, curve), lo, hi, 1)
    y = np.tanh(y / np.abs(y).max() * drive) if drive > 1 else y / np.abs(y).max()
    return fade(y, 0.02, 0.3 * len(y) / SR)


def layers(seconds, *items, top=-4, room="court", wet=0.12):
    y = blank(seconds)
    for x, at, g in items:
        add(y, x.mean(1) if x.ndim == 2 else x, at, g)
    return [master(y, top, room, wet)]


def cry(seconds, *items, top=-5):
    """Bursts out, holds for the swing and is cut off by the blow."""
    y = blank(seconds + 0.15)
    for x, g in items:
        x = x.mean(1) if x.ndim == 2 else x
        add(y, x / np.abs(x).max(), 0, g)
    return master(y * env([(0, 0), (0.025, 1), (0.30, 0.9), (seconds, 0)], len(y), 1.4), top, "room", 0.10)


def hiss(seconds, seed, lo=2400, hi=9000):
    n = int(seconds * SR)
    u = np.linspace(0, 1, n)
    return bp(noise(n, seed, 0), lo, hi, 1) * np.sin(np.pi * u**0.6) ** 1.3 * (0.7 + 0.3 * np.sin(2 * np.pi * 27 * u * seconds)) * 0.3


def roar_serpent():
    """Water serpent: a throat full of water and a long hiss."""
    return layers(2.0, (voice(GATOR, 8.8, 10.8, 1.25, 3, 70, 3000, 2), 0, 0.8), (hiss(1.3, 2000), 0.1, 0.9), (hit_water()[0] * 0.5, 0.05, 0.4))


def cry_serpent():
    return takes(2, lambda i: cry(0.85, (hiss(0.7, 2002 + i, 2800, 10000), 0.8), (voice(GATOR, (9.0, 23.0)[i], (10.2, 24.2)[i], 1.6 + 0.1 * i, 4, 90, 3000, 2), 0.7)))


def grind(start, seconds, speed, rise):
    x = rock(start, seconds, speed)
    return x * env([(0, 0), (rise, 1), (seconds, 0)], len(x))


def roar_stone():
    """A guardian of stone: joints grinding, a voice that is mostly weight."""
    return layers(2.4, (grind(0.9, 1.9, 0.55, 0.2), 0, 0.9), (voice(BISON, 26.1, 28.0, 0.62, -2, 35, 900, 3), 0.1, 0.8))


def cry_stone():
    return takes(2, lambda i: cry(0.9, (grind((5.2, 3.6)[i], 0.9, 0.7, 0.03), 0.9), (voice(BISON, (6.2, 26.4)[i], (7.3, 27.4)[i], 0.75, -2, 45, 1200, 3), 0.7), (bp(part(SLAP + SLAPS[i], 0, 0.3, 0.45), 200, 4000, 1), 0.35)))


def squeak(seconds, f, seed, wobble=0.25):
    n = int(seconds * SR)
    u = np.linspace(0, 1, n)
    p = f * (1 + wobble * np.sin(np.pi * u * 1.4) - 0.18 * u) * (1 + 0.03 * (wander(n, 60, seed) - 0.5))
    ph = 2 * np.pi * np.cumsum(p) / SR
    return (np.sin(ph) + 0.5 * np.sin(2 * ph) + 0.25 * np.sin(3 * ph)) * np.sin(np.pi * u) ** 0.8 * (0.8 + 0.2 * noise(n, seed + 1, 0) / 3)


def bat(seconds, squeaks, seed):
    y = blank(seconds)
    r = rng(seed)
    for k in range(squeaks):
        add(y, squeak(r.uniform(0.05, 0.12), r.uniform(4200, 7000), seed + 10 + k), 0.085 * k + r.uniform(0, 0.03), r.uniform(0.2, 0.5))
    add(y, voice(FOX, 0.65, 1.15, 1.9 + r.uniform(-0.15, 0.15), 2, 900, 9000), 0.02, 0.45)
    for k in range(5):  # wings
        add(y, lp(swish(0.09, 250, 1100, seed + 30 + k, 0.35, 0.7), 2200), 0.12 * k, 0.5)
    return y


def roar_bat():
    """Cave bat: leather and needles."""
    return [master(bat(1.1, 7, 2010), -7, "cave", 0.12)]


def cry_bat():
    return takes(2, lambda i: cry(0.7, (bat(0.8, 4, 2030 + 60 * i), 1.0), top=-7))


def wisp(seconds, seed, laughs, rate):
    n = int(seconds * SR)
    u = np.linspace(0, 1, n)
    flutter = 0.5 + 0.5 * np.sin(2 * np.pi * rate * u * seconds)
    y = flame(seconds, seed, np.sin(np.pi * u**0.7) ** 1.2 * (0.35 + 0.65 * flutter)) * 0.8
    for k in range(laughs):
        add(y, squeak(0.09, 1500 + 190 * ((k * 2 + seed) % 5), seed + 10 + k, -0.2), 0.05 + 0.11 * k, 0.10)
    return y


def roar_wisp():
    """Fire wisp: flame that laughs."""
    return [master(wisp(1.2, 2050, 5, 9), -7, "court", 0.14)]


def cry_wisp():
    return takes(2, lambda i: cry(0.75, (wisp(0.8, 2060 + 5 * i, 3, 13 + 3 * i), 1.0), top=-7))


def roar_roc():
    """Thunder roc: an eagle the size of a roof."""
    wing = lp(swish(0.5, 160, 800, 2071, 0.4, 0.6), 1500)
    return layers(2.2, (voice(ELK, 3.2, 5.6, 1.15, 2, 300, 9000, 2), 0, 0.7), (voice(RAVEN, *CROAK, 0.7, 2, 200, 7000, 2), 0.05, 0.5), (arc(0.8, 2070, 45), 0.2, 0.12), (wing, 0.0, 0.7))


def cry_roc():
    return takes(2, lambda i: cry(0.85, (voice(ELK, 3.6 + 0.5 * i, 5.0, 1.5 - 0.15 * i, 3, 400, 9500, 2), 0.6), (voice(RAVEN, *CROAK, 0.9 + 0.12 * i, 2, 200, 7000, 2), 0.7)))


def plates(seconds, ticks, gap, seed):
    y = blank(seconds)
    r = rng(seed)
    t = 0.0
    for k in range(ticks):
        m = int(0.012 * SR)
        add(y, bp(noise(m, seed + 1 + k, 0), 1700, 6500, 1) * decay(m, 0.003), t, r.uniform(0.5, 1))
        t += gap * r.uniform(0.7, 1.2)
        gap *= 0.955
    add(y, blade(1500, 0.6, seed + 32, 0.17, 1), t, 0.06)
    add(y, blade(1790, 0.6, seed + 34, 0.15, 1), t + 0.05, 0.05)
    return y


def roar_mantis():
    """Blood mantis: plates rubbing, scythes opening."""
    y = plates(1.3, 20, 0.045, 2080)
    add(y, hiss(0.6, 2110, 3500, 11000), 0.15, 0.6)
    return [master(y, -7, "court", 0.12)]


def cry_mantis():
    def one(i):
        y = plates(0.8, 8 + i, 0.022, 2085 + 50 * i)
        add(y, hiss(0.5, 2111 + i, 3500, 11000), 0, 0.5)
        return cry(0.75, (y, 1.0), top=-7)

    return takes(2, one)


def wail(seconds, f, seed, fall=-4, breath=0.3):
    """A ghost's vowel sliding between notes."""
    n = int(seconds * SR)
    u = np.linspace(0, 1, n)
    p = hz(f + 3 * np.sin(np.pi * u**0.7) + fall * u**2 + 0.35 * np.sin(2 * np.pi * 5.1 * u * seconds) * u + 0.4 * (wander(n, 6, seed) - 0.5))
    ph = np.cumsum(p) / SR
    src = sum(np.sin(2 * np.pi * ph * k) / k**1.2 for k in range(1, 14)) + noise(n, seed + 1, -1) * breath
    y = sweep(src, 480 + 420 * np.sin(np.pi * u), 7) + 0.6 * sweep(src, 1300 + 500 * np.sin(2.2 * np.pi * u), 9)
    return y / np.abs(y).max() * np.sin(np.pi * u**0.8) ** 1.1


def roar_ghost():
    """Shadow swordsman, moon wraith: a wail heard through a wall, with its echo in front."""
    w = wail(1.7, 62, 2120)
    return layers(2.4, (w[::-1] * 0.6, 0, 0.4), (w, 0.12, 0.8), (wail(1.5, 63.4, 2125), 0.2, 0.45), top=-6, room="temple", wet=0.2)


def cry_ghost():
    return takes(2, lambda i: cry(0.95, (wail(0.9, 66 + 3 * i, 2121 + 9 * i, -6, 0.7), 0.8), (wail(0.8, 67.4 + 3 * i, 2126 + 9 * i, -6, 0.7), 0.45), (swish(0.4, 500, 2600, 2128 + i, 0.4), 0.3), top=-6))


def roar_turtle():
    """Moss turtle: old, slow, annoyed."""
    return layers(2.6, (voice(GATOR, 0.6, 3.2, 0.95, -2, 45, 1600, 2.5), 0, 1.0), (voice(BISON, 23, 25, 0.75, 0, 45, 1200, 2), 0.2, 0.4))


def cry_turtle():
    return takes(2, lambda i: cry(0.95, (voice(GATOR, (22.8, 1.2)[i], (24.0, 2.4)[i], 1.1, -2, 60, 2200, 3), 1.0)))


def petals(seconds, notes, seed):
    y = blank(seconds)
    for k, m in enumerate(notes):
        add(y, modes(float(hz(m)), GLASS, (0.5, 0.2, 0.1, 0.05, 0.02), (1, 0.3, 0.1, 0.05, 0), min(1.2, seconds), seed + k), 0.07 * k, 0.2)
    return y


def roar_spirit():
    """Lotus spirit: petals of glass, and a voice that could be kind."""
    return layers(2.0, (petals(2.0, (81, 80, 86, 85), 2140), 0, 1.0), (wail(1.1, 74, 2150, 2, 0.6), 0.05, 0.35), top=-8, room="temple", wet=0.2)


def cry_spirit():
    return takes(2, lambda i: cry(0.9, (petals(1.0, ((86, 85), (88, 81))[i], 2144 + 3 * i), 0.5), (wail(0.8, 76 + 2 * i, 2151 + 9 * i, -3, 0.9), 0.6), top=-8))


def roar_fiend():
    """Mountain fiend, river demon: bear and bison, a third deeper than either."""
    return layers(2.8, (voice(BEAR, 66.2, 68.8, 0.74, 3, 40, 6000, 3), 0, 0.9), (voice(BISON, 26.1, 28.1, 0.66, 2, 35, 1500, 3), 0.05, 0.8), (thump(48, 0.9, 2160, 0.8, 0), 0.05, 0.4), top=-3, wet=0.16)


def cry_fiend():
    return takes(2, lambda i: cry(0.95, (voice(BEAR, (69.4, 66.6)[i], (70.6, 67.8)[i], 0.95, 3, 60, 7000, 3), 0.9), (voice(BISON, (9.7, 26.4)[i], (10.8, 27.5)[i], 0.85, 2, 45, 2000, 3), 0.6)))


def roar_miasma():
    """The root under the pool: steam, slime, something that was a tree."""
    from ambience import creak

    c = creak(2170, 1.6, 150)
    s = part(STEAM, 6, 7.8, 0.6, trim=False)
    return layers(2.8, (c / np.abs(c).max(), 0, 0.6), (bp(s, 200, 4000, 1) * np.sin(np.linspace(0, np.pi, len(s))), 0, 0.5), (voice(GATOR, 0.6, 3.0, 0.8, -3, 40, 1300, 3), 0.1, 0.8), (poison()[0], 0.4, 0.7), room="cave")


def cry_miasma():
    from ambience import creak

    return takes(2, lambda i: cry(1.0, (creak(2172 + i, 0.8, 190 + 30 * i), 0.7), (voice(GATOR, (8.8, 23.1)[i], (10.0, 24.2)[i], 1.0, -3, 60, 1800, 3), 0.8), (poison()[i], 0.6)))


def roar_mirror():
    """The minister behind the glass: a human voice returned in pieces."""
    w = wail(1.3, 50, 2180, -5, 0.15)
    pieces = [(warp(w, 1 + 0.06 * k), t, 0.7 * 0.7**k) for k, t in enumerate((0, 0.13, 0.22, 0.29))]
    return layers(2.4, *pieces, (shards(0.8, 14, 2190, 1800, 6000, 0.14), 0.25, 0.14), top=-5, room="temple", wet=0.2)


def cry_mirror():
    def one(i):
        w = wail(0.8, 55 + 3 * i, 2181 + 7 * i, -7, 0.3)
        y = blank(1.0)
        for k, t in enumerate((0, 0.07, 0.13)):
            add(y, warp(w, 1 + 0.07 * k), t, 0.7**k)
        return cry(0.95, (y, 0.8), (shards(0.5, 12, 2230 + 40 * i, 1800, 6500, 0.10), 0.5))

    return takes(2, one)


def roar_qilin():
    """Thunder qilin: elk's horn over a bear's chest, with the storm for a mane."""
    return layers(3.0, (voice(ELK, 2.7, 5.7, 0.62, 2, 120, 7000, 2.5), 0, 0.8), (voice(BEAR, 66.2, 68.6, 0.7, 2, 40, 4000, 3), 0.1, 0.7), (arc(1.4, 2200, 45), 0.3, 0.14), (hit_thunder()[1] * 0.8, 0.5, 0.5), top=-3, room="hall")


def cry_qilin():
    return takes(2, lambda i: cry(1.0, (voice(ELK, 3.4 + 0.6 * i, 5.0, 1.0, 2, 200, 8000, 2.5), 0.6), (voice(BEAR, (69.4, 66.6)[i], (70.6, 67.8)[i], 0.9, 2, 60, 5000, 3), 0.8), (arc(0.6, 2205 + i, 50), 0.25)))


def roar_eclipse():
    """Dream eclipse: the wolves of a place that no longer exists, and the hole where the moon was."""
    return layers(4.0, (voice(WOLF, 64.2, 67.2, 0.55, 1, 90, 5000, 1.5), 0, 0.8), (wail(2.6, 45, 2210, -7), 0.2, 0.6), (hit_dark()[0], 0.05, 0.6), top=-3, room="dream", wet=0.16)


def cry_eclipse():
    return takes(2, lambda i: cry(1.1, (voice(WOLF, (75.6, 64.9)[i], (77.0, 66.2)[i], 1.0, 1, 120, 6000, 2), 0.7), (wail(1.0, 50 + 2 * i, 2212 + 7 * i, -9, 0.5), 0.7), (hit_dark()[i], 0.4)))


def thunder_far():
    """Weather, not magic: three rolls, none of them close."""

    def one(i):
        start, end = ((12.0, 19.0), (3.0, 10.0), (15.0, 21.5))[i]
        x = part(NPS + "nri-Thunder.mp3", start, end, 0.95, trim=False)
        u = np.linspace(0, 1, len(x))
        y = lp(x, 900 - 200 * i, 1) * np.clip(u * 6, 0, 1) * np.clip((1 - u) * 2.2, 0, 1) ** 1.3
        return master(y, -6, "hall", 0.12, low=30)

    return takes(3, one)


HAND = MALLET = ()
CROAK = (0.0, 1.0)


def scan():
    global HAND, MALLET, CROAK
    from dsp import SRC

    root = SRC / P1 / "drums/other/ethnic/giant"
    HAND = sorted(p.name for p in (root / "hand").glob("*_ff*.wav"))[:4]
    MALLET = sorted(p.name for p in (root / "mallet").glob("*_ff*.wav"))[:4]
    x = np.abs(load(RAVEN, trim=False))
    e = np.convolve(x, np.ones(3000) / 3000, "same")
    c = np.argmax(e) / SR
    CROAK = (max(0, c - 0.25), c + 0.45)


scan()

# Written with nothing but D, E, A and B. The player moves them to the key of the music and leaves out the small
# changes of pitch that keep the other sounds from repeating.
TUNED = (ui_confirm, ui_cancel, talk_open, choice, splash_title, chest, drink, solved, failed, breakthrough, shield, vanish, heal, sleeve_bell, bless, curse, cast_radiance, stars, hit_radiance)
TUNED_NOTES = (2, 4, 9, 11)

# The music gives way to these for a moment.
HEAVY = (hit_heavy, hit_crit, broken, ultimate, hit_sword, hit_fire, hit_ice, hit_thunder, hit_wind, hit_earth, hit_water, hit_wood, hit_radiance, hit_dark)

# What is loaded together (`ui` with the first touch, the rest with the first road and the first fight), and how
# loud each sound is mixed: LUFS of its loudest tenth of a second, under music at -20.
SPRITES = {
    "ui": {
        ui_move: -29, ui_confirm: -26, ui_cancel: -23, page: -27, panel_open: -25, panel_close: -26, talk_open: -25, choice: -24, coin: -25, splash_title: -19,
    },
    "road": {
        step_stone: -33, step_wood: -32, step_grass: -34, step_water: -31, chest: -22, gate: -21, alert: -19, drink: -24, token: -24, solved: -20, failed: -22,
        breakthrough: -16, thunder_far: -25,
    },
    "fight": {
        draw: -22, whoosh: -24, hit_light: -18, hit_heavy: -16, hit_crit: -14, hurt: -17, claws: -19, bite: -18, souls: -19, parry: -17, guard: -22, shield: -19, broken: -14, ultimate: -14, fall: -19, vanish: -23,
        beaten: -18, flee: -23, heal: -18, sleeve_bell: -27, bless: -19, curse: -19, poison: -21, haze: -19,
    },
    "magic": {
        cast_sword: -22, swords: -18, hit_sword: -16, cast_fire: -21, hit_fire: -15, cast_ice: -23, hit_ice: -17, cast_thunder: -22, hit_thunder: -13, cast_wind: -20, hit_wind: -16,
        cast_earth: -20, hit_earth: -14, cast_water: -20, hit_water: -16, cast_wood: -22, hit_wood: -16, cast_radiance: -20, stars: -18, hit_radiance: -16, cast_dark: -20, hit_dark: -14,
    },
    "beasts": {
        roar_serpent: -17, roar_stone: -16, roar_bat: -19, roar_wisp: -20, roar_roc: -17, roar_mantis: -20, roar_ghost: -17, roar_turtle: -17, roar_spirit: -18, roar_fiend: -15,
        roar_miasma: -16, roar_mirror: -18, roar_qilin: -15, roar_eclipse: -15,
        cry_serpent: -21, cry_stone: -20, cry_bat: -22, cry_wisp: -22, cry_roc: -20, cry_mantis: -23, cry_ghost: -21, cry_turtle: -20, cry_spirit: -20, cry_fiend: -19,
        cry_miasma: -20, cry_mirror: -21, cry_qilin: -19, cry_eclipse: -18,
    },
}  # fmt: skip
