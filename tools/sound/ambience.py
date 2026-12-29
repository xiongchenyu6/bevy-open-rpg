"""Beds of sound for the places. Everything is written onto a ring, so each loop closes by construction.

Recordings: National Park Service (public domain) and Wikimedia Commons (CC0 or public domain).
"""
import numpy as np

from dsp import SR, add, bp, crossloop, db, decay, fade, hp, hz, level, limit, load, loudness, lp, noise, pan, peak, reverb, rng, secs, shelf, sweep, wander, warp

NPS, COMMONS = "nps/", "commons/"


def ring(n, seed, slope=0.0):
    """Noise of n samples that repeats without a join."""
    f = np.fft.rfft(rng(seed).standard_normal(n))
    k = np.maximum(np.fft.rfftfreq(n, 1 / SR), 20.0) / 1000.0
    f *= k ** (slope / 6.02)
    f[0] = 0
    x = np.fft.irfft(f, n)
    return x / x.std()


def around(fn, x):
    """Runs a filter over the ring twice and keeps the settled round."""
    return fn(np.concatenate([x, x]))[len(x) :]


def drift(n, rate, seed, lo, hi):
    """Slow periodic movement between lo and hi."""
    k = max(3, int(n / SR * rate))
    p = rng(seed).uniform(0, 1, k)
    from scipy.interpolate import CubicSpline

    y = CubicSpline(np.linspace(0, n, k + 1), np.append(p, p[0]), bc_type="periodic")(np.arange(n))
    return lo + (hi - lo) * np.clip(y, 0, 1)


def put(out, x, at, gain=1.0):
    """Adds at a time in seconds, running over the end into the start."""
    n = len(out)
    i = int(at * SR) % n
    for a in range(0, len(x), n):
        part = x[a : a + n]
        k = min(len(part), n - i)
        out[i : i + k] += part[:k] * gain
        if k < len(part):
            out[: len(part) - k] += part[k:] * gain


def space(out, kind, wet, dry=1.0):
    n = len(out)
    y = reverb(np.concatenate([out, out]), kind, wet, dry)
    return y[n : 2 * n]


def wide(n, seed, slope):
    a, b = ring(n, seed, slope), ring(n, seed + 1, slope)
    return np.stack([a, 0.45 * a + 0.9 * b], 1)


def drop(seed, f=None, tau=None):
    """A water drop: a bubble that rings and rises as it closes, after a tiny click."""
    r = rng(seed)
    f = f or r.uniform(900, 2600)
    tau = tau or r.uniform(0.008, 0.03)
    n = int(tau * 9 * SR)
    t = np.arange(n) / SR
    y = np.sin(2 * np.pi * np.cumsum(f * (1 + r.uniform(0.5, 2.5) * t / (tau * 9))) / SR) * np.exp(-t / tau)
    y[: int(0.002 * SR)] += noise(int(0.002 * SR), seed, 0) * 0.15
    return fade(y, 0.0006, 0.004)


def tick(seed, lo, hi):
    """Rain hitting something hard."""
    r = rng(seed)
    n = int(r.uniform(0.006, 0.022) * SR)
    f = np.exp(r.uniform(np.log(lo), np.log(hi)))
    t = np.arange(n) / SR
    y = noise(n, seed, 0) * np.exp(-t / 0.0012) * 0.6 + np.sin(2 * np.pi * f * t) * np.exp(-t / r.uniform(0.002, 0.006))
    return fade(y, 0.0003, 0.002)


def scatter(out, grains, count, seed, loud=(0.05, 1.0), power=2.5, spread=0.9):
    r = rng(seed)
    n = len(out)
    for _ in range(count):
        g = grains[int(r.integers(len(grains)))]
        v = loud[0] + (loud[1] - loud[0]) * r.uniform() ** power
        put(out, pan(g, r.uniform(-spread, spread)), r.uniform(0, n / SR), v)


def recording(path, start, length, over=2.5):
    x = load(path, mono=False, trim=False)
    return crossloop(x[int(start * SR) : int((start + length + over) * SR)], length, over)


def rain():
    """An inn courtyard: rain on roof tiles, the eaves dripping onto flagstones."""
    n = 24 * SR
    out = wide(n, 1, -2.0) * 0.040
    out = around(lambda x: bp(x, 350, 9000, 1), out) * drift(n, 0.3, 4, 0.85, 1.1)[:, None]
    scatter(out, [tick(i, 1400, 6500) for i in range(60)], 9000, 5, (0.01, 0.16), 3)
    scatter(out, [tick(100 + i, 700, 1900) for i in range(40)], 1700, 6, (0.02, 0.22), 3)
    r = rng(7)
    # five spouts under the eaves, each with its own rhythm and note
    for k, (gap, f, p) in enumerate(((0.43, 1250, -0.7), (0.71, 980, -0.3), (0.56, 1620, 0.25), (1.17, 820, 0.6), (0.35, 1900, 0.85))):
        count = int(round(24 / gap))
        for i in range(count):
            put(out, pan(drop(1000 * k + i, f * r.uniform(0.92, 1.1)), p), (i + r.uniform(-0.12, 0.12)) * 24 / count, r.uniform(0.05, 0.16))
    return space(out, "court", 0.16), -29


def storm():
    """Rain driven sideways, gusts over a ridge."""
    n = 26 * SR
    gust = drift(n, 0.35, 12, 0.35, 1.0)
    w = np.stack([around(lambda x, s=s: sweep(x, np.tile(260 + 620 * gust, 2), 1.1), ring(n, 20 + s, -2)) for s in (0, 5)], 1) * (gust**1.5)[:, None] * 0.26
    howl = around(lambda x: sweep(x, np.tile(430 + 330 * gust, 2), 14), ring(n, 31, -1)) * gust**2.2 * 0.15
    out = w + pan(howl, 0.25)
    sheet = around(lambda x: bp(x, 500, 11000, 1), wide(n, 40, -1.5)) * 0.075 * (0.6 + 0.6 * np.roll(gust, SR // 2))[:, None]
    out += sheet
    scatter(out, [tick(i, 900, 6000) for i in range(60)], 9000, 45, (0.01, 0.2), 3)
    return out, -26


def cave():
    """Air standing in a cave, drops falling into a pool a long way in."""
    n = 26 * SR
    air = around(lambda x: lp(x, 260, 2), wide(n, 50, -5)) * 0.018 * drift(n, 0.15, 51, 0.7, 1.1)[:, None]
    wet = np.zeros((n, 2))
    r = rng(52)
    for i in range(30):
        t = r.uniform(0, 26)
        f, p, v = hz(r.choice((74, 76, 81, 83, 86, 88, 93))), r.uniform(-0.8, 0.8), r.uniform(0.15, 0.8) ** 1.5  # a cave has its notes: those of the piece played there
        put(wet, pan(drop(i, f, r.uniform(0.015, 0.05)), p), t, v)
        if r.uniform() < 0.5:  # the splash throws up a second, smaller one
            put(wet, pan(drop(i + 500, f * 1.4, 0.012), p), t + r.uniform(0.09, 0.2), v * 0.35)
    return air + space(wet, "cave", 0.42, 0.5) * 0.5, -34


def river():
    """Water against a hull and the river moving past it."""
    n = 26
    flow = recording(COMMONS + "433589_jackthemurray_stream-river-water-up-close.wav", 8, n)
    flow = around(lambda x: lp(hp(x, 240, 8), 3200, 1), flow)  # wind on the microphone lies below
    flow *= db(-36 - loudness(flow))
    out = flow
    r = rng(60)
    t = 0.0
    k = 0
    while t < n - 0.6:  # small waves slapping, never in time
        m = int(r.uniform(0.35, 0.8) * SR)
        e = np.sin(np.pi * np.linspace(0, 1, m) ** 0.6) ** 2
        slap = sweep(noise(m, 61 + k, -2), np.linspace(700, 260, m) * r.uniform(0.8, 1.3), 1.4) * e
        p, v = r.uniform(-0.7, 0.7), r.uniform(0.02, 0.06)
        put(out, pan(slap, p), t, v)
        for _ in range(int(r.integers(1, 5))):
            put(out, pan(drop(int(r.integers(1e6)), r.uniform(320, 900), r.uniform(0.012, 0.03)), p), t + r.uniform(0.1, 0.5), v * 1.2)
        t += r.uniform(0.7, 2.1)
        k += 1
    return out, -31


def creak(seed, dur, f):
    """Rope and timber: stick-slip pulses through a wooden body."""
    r = rng(seed)
    n = int(dur * SR)
    rate = np.interp(np.linspace(0, 1, n), [0, 0.35, 0.7, 1], np.array([26, 58, 40, 22]) * r.uniform(0.8, 1.25))
    phase = np.cumsum(rate * (1 + 0.12 * (wander(n, 30, seed) - 0.5))) / SR
    pulse = np.diff(np.floor(phase), prepend=0) * r.uniform(0.5, 1, n)
    body = sum(sweep(pulse, f * m, q) * g for m, q, g in ((1, 22, 1.0), (1.63, 26, 0.7), (2.7, 24, 0.5), (4.3, 18, 0.25)))
    return fade(body, 0.02, 0.05) * np.sin(np.pi * np.linspace(0, 1, n)) ** 0.7


def harbour():
    """The river bed with moored boats: hulls knock, ropes creak."""
    out, _ = river()
    n = len(out)
    out = around(lambda x: lp(x, 2600, 1), out) * 1.1
    r = rng(70)
    for i in range(9):
        y = creak(700 + i, r.uniform(0.5, 1.3), r.uniform(210, 420))
        put(out, pan(y / np.abs(y).max(), r.uniform(-0.8, 0.8)), r.uniform(0, n / SR), r.uniform(0.012, 0.035))
    for i in range(6):
        k = load(f"VSCO-2-CE/VSCO 1 Percussion/varWood/log_drum/slitdrum0_ppp_{i % 3 + 1}.wav")[: int(0.5 * SR)]
        put(out, pan(fade(lp(warp(k / np.abs(k).max(), 0.55), 700), 0, 0.2), r.uniform(-0.7, 0.7)), r.uniform(0, n / SR), r.uniform(0.02, 0.05))
    return space(out, "court", 0.08), -30


def cricket(seed, f, pulses, rate, length, gap, n):
    """One insect: groups of wing strokes, always a little uneven."""
    r = rng(seed)
    out = np.zeros(n)
    count = max(1, int(n / SR / gap))
    m = int(length * SR)
    t = np.arange(m) / SR
    for i in range(count):
        if r.uniform() < 0.12:
            continue
        g = f * r.uniform(0.995, 1.005)
        for p in range(pulses):
            y = np.sin(2 * np.pi * g * (t - 0.4 * t * t)) * np.sin(np.pi * np.linspace(0, 1, m)) ** 1.4 * (0.55 + 0.45 * p / max(1, pulses - 1))
            put(out, y, (i + r.uniform(-0.06, 0.06)) * n / SR / count + p / rate, r.uniform(0.8, 1))
    return out


def crickets():
    """A warm night: near crickets, a far chorus, hardly any wind."""
    n = 24 * SR
    out = around(lambda x: lp(hp(x, 90, 1), 500, 1), wide(n, 80, -5)) * 0.006
    for k, (f, pulses, rate, length, gap, p, v) in enumerate(
        ((4550, 3, 28, 0.017, 0.62, -0.6, 0.030), (4210, 3, 25, 0.019, 0.71, 0.55, 0.022), (4900, 4, 34, 0.013, 1.05, 0.9, 0.013), (3650, 2, 21, 0.024, 1.6, -0.95, 0.012), (5300, 7, 46, 0.010, 2.3, 0.15, 0.007))
    ):  # fmt: skip
        out += pan(cricket(81 + k, f, pulses, rate, length, gap, n), p) * v * 1.5
    far = around(lambda x: bp(x, 3900, 5200, 3), wide(n, 90, 0)) * (0.5 + 0.5 * around(lambda x: lp(x, 20, 1), np.abs(ring(n, 93))) / 0.8)[:, None]
    return space(out + far * 0.006, "court", 0.10), -35


def wind():
    """Bamboo on a slope: gusts pass from left to right, leaves hiss, stems knock."""
    n = 26 * SR
    gust = drift(n, 0.3, 100, 0.3, 1.0)
    late = np.roll(gust, int(0.7 * SR))
    out = np.zeros((n, 2))
    for ch, g in enumerate((gust, late)):
        body = around(lambda x: sweep(x, np.tile(220 + 380 * g, 2), 0.8), ring(n, 101 + ch, -3)) * g**1.6 * 0.10
        flutter = 0.65 + 0.35 * around(lambda x: lp(x, 14, 1), np.abs(ring(n, 107 + ch))) / 0.8
        leaves = around(lambda x: bp(x, 2300, 9500, 1), ring(n, 103 + ch, -1.5)) * g**2.4 * flutter * 0.075
        out[:, ch] = body + leaves
    r = rng(110)
    at = np.argsort(-gust[:: SR // 4])[:60] / 4
    for i in range(11):
        k = load(f"VSCO-2-CE/VSCO 1 Percussion/varWood/log_drum/slitdrum{i % 3}_ppp_{i % 2 + 1}.wav")[: int(0.4 * SR)]
        y = fade(warp(k / np.abs(k).max(), r.uniform(0.9, 1.7)), 0, 0.15)
        put(out, pan(y, r.uniform(-0.8, 0.8)), at[int(r.integers(len(at)))] + r.uniform(0, 0.4), r.uniform(0.012, 0.04))
    return space(out, "court", 0.12), -32


def babble(seed, dur, pitch):
    """Speech without words: a voice source, moving vowels, pauses for breath."""
    r = rng(seed)
    n = int(dur * SR)
    t = np.arange(n) / SR
    syll = r.uniform(3.6, 5.2)
    tone = pitch * 2 ** ((wander(n, 2.2, seed) - 0.5) * 0.7 + (wander(n, syll, seed + 1) - 0.5) * 0.35)
    ph = np.cumsum(tone) / SR
    src = np.sum([np.sin(2 * np.pi * ph * k) / k**1.1 for k in range(1, 22)], 0) + noise(n, seed + 2, 0) * 0.15
    f1, f2 = wander(n, syll, seed + 3, 300, 820), wander(n, syll, seed + 4, 850, 2200)
    y = sweep(src, f1, 6) + 0.6 * sweep(src, f2, 8)
    beat = 0.5 - 0.5 * np.cos(2 * np.pi * np.cumsum(syll * (0.8 + 0.4 * wander(n, 3, seed + 5))) / SR)
    talk = np.clip((wander(n, 0.55, seed + 6) - 0.33) * 5, 0, 1)
    return y * beat**0.7 * talk


def laugh(seed, pitch, count):
    """Ha, ha, ha: each breath a little lower and weaker than the last."""
    r = rng(seed)
    y = np.zeros(int((count * 0.19 + 0.4) * SR))
    for k in range(count):
        n = int(r.uniform(0.10, 0.14) * SR)
        ph = np.cumsum(pitch * (1.25 - 0.05 * k) * np.linspace(1.08, 0.86, n)) / SR
        src = np.sum([np.sin(2 * np.pi * ph * h) / h for h in range(1, 20)], 0) + noise(n, seed + k, 0) * 0.5
        add(y, (sweep(src, 780, 5) + 0.6 * sweep(src, 1350, 7)) * np.sin(np.pi * np.linspace(0, 1, n) ** 0.6), k * 0.18 + r.uniform(0, 0.02), 1 - 0.08 * k)
    return y


def pedlar(seed, notes, seconds):
    """Someone sings out what he sells: held notes, a vowel that opens, a fall at the end."""
    n = int(seconds * SR)
    u = np.linspace(0, 1, n)
    midi = np.interp(u, [0, 0.05, 0.34, 0.40, 0.80, 1], notes) + 0.25 * np.sin(2 * np.pi * 5.2 * u * seconds) * np.clip(u * 3 - 0.6, 0, 1)
    ph = np.cumsum(440 * 2 ** ((midi - 69) / 12)) / SR
    src = np.sum([np.sin(2 * np.pi * ph * h) / h**0.9 for h in range(1, 16)], 0) + noise(n, seed, -1) * 0.2
    y = sweep(src, np.interp(u, [0, 0.3, 0.45, 1], [420, 760, 700, 470]), 6) + 0.7 * sweep(src, np.interp(u, [0, 0.3, 0.45, 1], [1900, 1250, 1150, 850]), 8)
    return fade(y * (0.7 + 0.3 * np.sin(np.pi * u)), 0.05, 0.25)


def crowd():
    """A night market a street away: talk, a laugh, crockery, and two pedlars who sing against each other."""
    n = 26 * SR
    out, near = np.zeros((n, 2)), np.zeros((n, 2))
    r = rng(120)
    for i in range(18):
        y = fade(babble(1200 + i * 11, 26, r.choice([105, 125, 140, 200, 225, 250]) * r.uniform(0.93, 1.07)), 0.4, 0.4)
        put(out, pan(lp(y, r.uniform(700, 1500), 2), r.uniform(-0.95, 0.95)), r.uniform(0, 26), 0.011)
    for i, (pitch, p) in enumerate(((118, -0.65), (218, 0.3), (136, 0.75), (242, -0.2))):  # those who pass closer by
        put(near, pan(lp(fade(babble(1500 + i * 17, 26, pitch), 0.4, 0.4), 2800, 1), p), r.uniform(0, 26), 0.010)
    for i, (at, pitch, p) in enumerate(((4.6, 205, 0.55), (13.9, 128, -0.5), (21.3, 232, 0.05))):
        put(near, pan(lp(laugh(1700 + 9 * i, pitch, 5 + i), 2600, 1), p), at, 0.040)
    for at, notes, seconds, p in ((8.2, (55, 60, 60.2, 62, 62.3, 55), 2.4, -0.8), (17.4, (57, 65, 65, 62, 62.2, 57), 1.9, 0.85)):
        put(near, pan(lp(pedlar(int(at * 10), notes, seconds), 1900, 1), p), at, 0.044)
    out += around(lambda x: bp(x, 200, 900, 1), wide(n, 130, -4)) * 0.006
    for i in range(9):  # crockery, a pedlar's clapper
        k = load(f"VSCO-2-CE/VSCO 1 Percussion/varWood/wood_click_pp_{i % 3 + 1}.wav")[: int(0.3 * SR)]
        put(near, pan(lp(k / np.abs(k).max(), 3200), r.uniform(-0.9, 0.9)), r.uniform(0, 26), r.uniform(0.020, 0.056))
    return space(out, "court", 0.25, 0.9) + space(near, "court", 0.5, 0.6), -31


def fire():
    """Braziers and burning wood."""
    x = recording(NPS + "yell-YELLPealeCabinWoodstove20160914T15ms.mp3", 2, 24)
    crackle = around(lambda y: hp(y, 700, 2), x)
    n = len(x)
    breath = around(lambda y: bp(y, 60, 420, 1), wide(n, 140, -4)) * drift(n, 1.8, 141, 0.45, 1.0)[:, None]
    crackle *= db(-36 - loudness(crackle))
    out = limit(crackle, -12) * 1.5 + breath * 0.022
    return space(out, "room", 0.12), -33


def marsh():
    """The southern marsh at dusk: chorus frogs, one deep one, insects over warm water."""
    n = 26
    frogs = around(lambda y: bp(y, 900, 6500, 1), recording(NPS + "yell-ChorusFrogs.mp3", 6, n))
    out = frogs * db(-41 - loudness(frogs))
    big = load(NPS + "nri-GreenTreeFrogEvergladesNP.mp3", trim=False)
    pig = load(NPS + "nri-PigFrogEvergladesNP.mp3")
    r = rng(150)
    for i in range(6):
        put(out, pan(fade(bp(pig, 90, 2200, 1), 0.02, 0.1), r.uniform(-0.9, 0.9)), r.uniform(0, n), r.uniform(0.02, 0.05) / np.abs(pig).max())
    call = fade(bp(big[: 3 * SR], 500, 5000, 1), 0.3, 0.5)
    put(out, pan(call, 0.7), 11, 0.018 / np.abs(call).max())
    hum = around(lambda x: bp(x, 5200, 7800, 2), wide(n * SR, 151, 0)) * drift(n * SR, 0.5, 152, 0.3, 1.0)[:, None]
    out += hum * 0.004 + around(lambda x: lp(x, 300, 1), wide(n * SR, 155, -5)) * 0.012
    return space(out, "court", 0.12), -34


def desolate():
    """A village with its doors open: thin wind, a loose shutter, a crow."""
    n = 26 * SR
    gust = drift(n, 0.25, 160, 0.1, 1.0)
    out = np.stack([around(lambda x: sweep(x, np.tile(300 + 420 * np.roll(gust, s * 9000), 2), 2.6), ring(n, 161 + s, -3)) for s in (0, 1)], 1) * (gust**1.4)[:, None] * 0.085
    for k, f in enumerate((610, 915)):  # wind across an open jar
        out += pan(around(lambda x: sweep(x, np.tile(f * (0.94 + 0.1 * gust), 2), 32), ring(n, 165 + k, -1)) * gust**3 * 0.05, -0.4 + 0.8 * k)
    crow = load(NPS + "yell-RavenBlackSandBasin.mp3", trim=False)
    e = np.convolve(np.abs(crow), np.ones(2000) / 2000, "same")
    c = int(np.argmax(e))
    crow = fade(bp(crow[max(0, c - SR) : c + int(1.2 * SR)], 500, 4000, 2), 0.15, 0.3)
    wet = np.zeros((n, 2))
    put(wet, pan(crow / np.abs(crow).max(), -0.6), 9.5, 0.10)
    r = rng(168)
    for t in (3.1, 3.35, 17.2, 24.6, 24.95):
        k = load("VSCO-2-CE/VSCO 1 Percussion/varWood/wood_click_pp_2.wav")[: int(0.3 * SR)]
        put(wet, pan(lp(warp(k / np.abs(k).max(), 0.5), 900), 0.65), t, r.uniform(0.04, 0.10))
        y = creak(int(t * 10), 0.4, 520)
        put(wet, pan(y / np.abs(y).max(), 0.65), t - 0.4, 0.024)
    return out + space(wet, "hall", 0.3, 0.6), -33


def dream():
    """The far side of the water: breaths that never become words, drops running backwards, dust of glass. No notes: four pieces are played over it."""
    n = 26 * SR
    out = np.zeros((n, 2))
    r = rng(170)
    for k in range(5):
        mouth = 330 * 1.62**k * 2 ** drift(n, 0.45, 180 + k, -0.45, 0.45)
        y = around(lambda x: sweep(x, np.concatenate([mouth, mouth]), 3.2), ring(n, 171 + k, -1)) * drift(n, 0.42, 190 + k, 0.0, 1.0) ** 2.4
        out += pan(y / y.std(), (-0.6, 0.7, -0.1, 0.4, -0.8)[k]) * 0.009 / (1 + 0.35 * k)
    wet = np.zeros((n, 2))
    for i in range(12):
        y = reverb(drop(1700 + i, r.uniform(420, 1500), r.uniform(0.02, 0.05)), "dream", 1.0, 0.25)[: int(2.4 * SR)][::-1]
        put(out, fade(y / np.abs(y).max(), 0.4, 0.004) * [min(1, 1 + p) for p in (r.uniform(-0.8, 0.0), r.uniform(-0.8, 0.0))], r.uniform(0, 26), r.uniform(0.006, 0.020))
    for i in range(26):
        m = int(0.5 * SR)
        t = np.arange(m) / SR
        put(wet, pan(fade(np.sin(2 * np.pi * r.uniform(4800, 9500) * t) * np.exp(-t / r.uniform(0.05, 0.16)), 0.001, 0.1), r.uniform(-0.9, 0.9)), r.uniform(0, 26), r.uniform(0.0008, 0.003))
    return space(out, "dream", 0.25) + space(wet, "dream", 0.6), -35


def hall():
    """Great dark rooms: standing air, a water clock that has outlived its owner, wood that settles, a glass that answers."""
    n = 26 * SR
    out = around(lambda x: lp(hp(x, 60, 2), 330, 1), wide(n, 200, -4)) * 0.0045 * drift(n, 0.2, 201, 0.5, 1.1)[:, None]
    wet = np.zeros((n, 2))
    r = rng(202)
    ring_of = lambda f, taus, gains, seconds: fade(sum(np.sin(2 * np.pi * f * q * secs(seconds)) * np.exp(-secs(seconds) / tau) * g for q, tau, g in zip((1, 2.32, 4.25), taus, gains)), 0.002, 0.1)
    for i in range(8):  # every drop falls into bronze
        t, v = 3.25 * i + 0.4 + r.uniform(-0.05, 0.05), r.uniform(0.7, 1.0)
        put(wet, pan(drop(910 + i, 1050, 0.018), 0.35), t, 0.020 * v)
        put(wet, pan(ring_of(hz(81 if i % 4 else 74), (0.5, 0.25, 0.1), (1, 0.35, 0.1), 1.6), 0.35), t + 0.012, 0.0045 * v)
    for i in range(6):
        put(wet, pan(ring_of(hz(r.choice((93, 98, 105))), (0.35, 0.15, 0.08), (1, 0.4, 0.15), 1.4), r.uniform(-0.9, 0.9)), r.uniform(0, 26), r.uniform(0.003, 0.009))
    for i in range(4):
        y = creak(900 + i, r.uniform(0.7, 1.4), r.uniform(150, 260))
        put(wet, pan(y / np.abs(y).max(), r.uniform(-0.8, 0.8)), r.uniform(0, 26), 0.022)
    return out + space(wet, "temple", 0.45, 0.5), -36


BEDS = [rain, storm, cave, river, harbour, crickets, wind, crowd, fire, marsh, desolate, dream, hall]
