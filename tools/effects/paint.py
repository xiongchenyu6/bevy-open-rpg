"""Draws the two textures every battle effect is painted with.

    python tools/effects/paint.py            (needs numpy and pillow)

assets/effects/brush.webp  512x256, repeats both ways. u runs along a stroke, v across it.
    r  bristles: long streaks a few pixels wide
    g  paint load: broken streaks; every value is equally common, so a threshold t removes the share t
    b  paper: soft blotches, equally common values as well
assets/effects/marks.webp  1280x1024, 5x4 cells of 256.
    r  body: 0 outside, rising inwards; a rising threshold eats the mark away
    g  tone: dark to light
    b  ink line
"""

from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

OUT = Path(__file__).resolve().parents[2] / "assets/effects"
C = 256
rng = np.random.default_rng(7)


def noise(h, w, along, across, power=1.0):
    """Tiling noise whose features are about `along` x `across` pixels."""
    fy = np.fft.fftfreq(h)[:, None] * across
    fx = np.fft.fftfreq(w)[None, :] * along
    r = np.sqrt(fx * fx + fy * fy)
    spec = np.exp(-(r**2) * 2.2) / (0.25 + r) ** power
    out = np.fft.ifft2(np.fft.fft2(rng.normal(size=(h, w))) * spec).real
    return (out - out.mean()) / out.std()


def level(a):
    """Same picture with every value equally common."""
    order = np.argsort(a, axis=None)
    out = np.empty(a.size)
    out[order] = np.linspace(0, 1, a.size)
    return out.reshape(a.shape)


def step(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def brush():
    h, w = 256, 512
    hair = noise(h, w, 500, 3.0, 0.4) + 0.8 * noise(h, w, 300, 9, 0.6) + 0.5 * noise(h, w, 160, 2.2, 0.3)
    load = noise(h, w, 260, 5, 0.6) + 0.9 * noise(h, w, 520, 20, 0.8) + 0.35 * noise(h, w, 30, 3, 0.4)
    paper = noise(h, w, 90, 90, 1.3) + 0.35 * noise(h, w, 14, 14, 0.6)
    save("brush", [level(hair), level(load), level(paper)], (48, 48, 48))


def save(name, planes, shades):
    # lossy files blur one plane into the next; few shades keep a lossless one small
    rgb = np.dstack([np.round(np.clip(p, 0, 1) * (n - 1)) * 255 / (n - 1) for p, n in zip(planes, shades)]).astype(np.uint8)
    Image.fromarray(rgb).save(OUT / f"{name}.webp", lossless=True, quality=100, method=6)


Y, X = np.mgrid[0:C, 0:C]
P = (X + 0.5) / C * 2 - 1
Q = 1 - (Y + 0.5) / C * 2


def soft(seed_scale=60, fine=8):
    return level(noise(C, C, seed_scale, seed_scale, 1.2) + 0.4 * noise(C, C, fine, fine, 0.6))


def wobble(by, size):
    return (globals()["P"] + by * noise(C, C, size, size, 1.0) + by * 0.25 * noise(C, C, 14, 14, 0.6),
            globals()["Q"] + by * noise(C, C, size, size, 1.0) + by * 0.25 * noise(C, C, 14, 14, 0.6))


def splat(rays, core, reach, drops):
    """A thrown blot: a heavy middle, tongues of different length, drops beyond them."""
    P, Q = wobble(0.075, 70)
    d = core - np.hypot(P, Q * 1.05)
    turn = rng.uniform(0, 6.28)
    for i in range(rays):
        a = turn + (i + rng.uniform(-0.38, 0.38)) * 6.283 / rays
        long = core + (reach - core) * rng.uniform(0.15, 1) ** 1.5
        ux, uy = np.cos(a), np.sin(a)
        s = P * ux + Q * uy
        t = np.abs(-P * uy + Q * ux)
        k = np.clip(s / long, 0, 1)
        wide = rng.uniform(0.14, 0.42) * core * (1 - k) ** 1.6 + rng.uniform(0.010, 0.022)
        d = np.maximum(d, np.where((s > 0) & (s < long), wide - t, -1))
        bead = rng.uniform(0.016, 0.045)
        d = np.maximum(d, bead - np.hypot((P - ux * long) * 1, Q - uy * long))
    for _ in range(drops):
        a, r = rng.uniform(0, 6.28), rng.uniform(core * 1.2, 0.93)
        size = rng.uniform(0.008, 0.032) * (1.25 - r)*1.6
        x, y = np.cos(a) * r, np.sin(a) * r
        s = (P - x) * np.cos(a) + (Q - y) * np.sin(a)
        t = -(P - x) * np.sin(a) + (Q - y) * np.cos(a)
        d = np.maximum(d, size - np.hypot(s * 0.45, t))
    edge = 1.5 * 2 / C
    n = soft(70, 7)
    inside = step(0, edge, d)
    deep = np.clip(d / 0.22, 0, 1)
    body = inside * (0.12 + 0.88 * (0.55 * deep + 0.45 * n))
    line = inside * (1 - step(0.008, 0.040, d))
    return body, inside * (0.25 + 0.55 * n + 0.2 * deep), line


def puff(flat):
    """A cloud laid in with a wet brush: billows lit from above that tear into wisps as they thin."""
    P, Q = wobble(0.05, 70)
    billow = sum(k * (1 - np.abs(noise(C, C, size, size * 0.85, 1.1)) / 1.6) for size, k in ((92, 0.52), (44, 0.30), (20, 0.18)))
    billow = level(billow)
    round_ = np.clip(1 - (P / 0.86) ** 2 - (Q / (0.86 * flat)) ** 2, 0, 1)
    height = round_**0.7 * 0.80 + 0.62 * (billow - 0.5) * np.clip(round_ * 3, 0, 1)
    body = np.clip(height, 0, 1)
    gy, gx = np.gradient(blur(np.clip(height, 0, 1), 4.0))
    lit = 0.50 + 0.34 * Q / flat + 7.0 * (gy * 0.8 + gx * 0.35) + 0.22 * (billow - 0.5)
    crest = step(0.10, 0.20, body) * (1 - step(0.20, 0.34, body)) * step(0.0, 0.5, 0.35 - Q / flat)
    return body, blur(np.clip(lit, 0, 1), 1.2), blur(crest * step(0.35, 0.8, billow), 0.8) * 0.8


def draw(shapes, size=C, up=4):
    """Polygons and lines in -1..1 to a mask with smooth edges."""
    im = Image.new("L", (size * up, size * up))
    pen = ImageDraw.Draw(im)
    to = lambda p: ((p[0] + 1) / 2 * size * up, (1 - p[1]) / 2 * size * up)
    for kind, pts, width in shapes:
        pts = [to(p) for p in pts]
        if kind == "fill":
            pen.polygon(pts, fill=255)
        else:
            pen.line(pts, fill=255, width=max(1, int(width * size * up / 2)), joint="curve")
            r = width * size * up / 4
            for x, y in (pts[0], pts[-1]):
                pen.ellipse((x - r, y - r, x + r, y + r), fill=255)
    return np.asarray(im.resize((size, size), Image.LANCZOS)) / 255.0


def blur(a, r):
    return np.asarray(Image.fromarray((np.clip(a, 0, 1) * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(r))) / 255.0


def rim(mask, width=2.2):
    """Ink along the inside of a silhouette."""
    return np.clip(mask * (1 - step(0.55, 0.98, blur(mask, width))) * 1.6, 0, 1)


def bow(length, fat, belly=0.45, tip=1.0, n=40):
    """Outline of a leaf-like shape along +x from -length to +length."""
    u = np.linspace(0, 1, n)
    w = fat * np.sin(np.pi * u ** (np.log(0.5) / np.log(belly))) ** tip
    x = -length + 2 * length * u
    return [*zip(x, w)] + [*zip(x[::-1], -w[::-1])]


def sword():
    blade = [(-0.44, 0.075), (0.72, 0.055), (0.95, 0.0), (0.72, -0.055), (-0.44, -0.075)]
    guard = [(-0.44, 0.0), (-0.40, 0.17), (-0.47, 0.20), (-0.54, 0.05), (-0.54, -0.05), (-0.47, -0.20), (-0.40, -0.17)]
    grip = [(-0.54, 0.045), (-0.82, 0.04), (-0.82, -0.04), (-0.54, -0.045)]
    pommel = [(-0.82, 0.07), (-0.90, 0.05), (-0.93, 0.0), (-0.90, -0.05), (-0.82, -0.07)]
    m = draw([("fill", s, 0) for s in (blade, guard, grip, pommel)])
    b = draw([("fill", blade, 0)])
    ridge = draw([("line", [(-0.42, 0), (0.9, 0)], 0.012)])
    tone = np.where(Q > 0, 0.95, 0.52) * b + (m - b).clip(0) * 0.30
    n = soft(40, 5)
    line = np.maximum(rim(m, 1.6), np.maximum(ridge * 0.6, rim((m - b).clip(0), 1.6)))
    return m * (0.35 + 0.65 * n), np.clip(tone + 0.12 * (n - 0.5), 0, 1) * m, line


def petal():
    m = draw([("fill", bow(0.88, 0.40, 0.60, 0.8), 0)])
    veins = [("line", [(-0.85 + 1.62 * t, k * 0.33 * np.sin(np.pi * t ** 1.35) ** 0.8) for t in np.linspace(0, 1, 30)], 0.008) for k in (-0.75, -0.45, -0.15, 0.15, 0.45, 0.75)]
    v = draw(veins)
    n = soft(50, 6)
    tone = np.clip(0.95 - 0.75 * step(-0.6, 0.85, P) + 0.25 * (n - 0.5), 0, 1)
    return m * (0.3 + 0.7 * n), tone * m, np.maximum(rim(m), v * 0.45 * m)


def leaf():
    m = draw([("fill", bow(0.92, 0.17, 0.36, 0.9), 0)])
    v = draw([("line", [(-0.95, 0), (0.85, 0)], 0.012)])
    n = soft(40, 5)
    return m * (0.3 + 0.7 * n), np.clip(np.where(Q > 0, 0.85, 0.42) + 0.3 * (n - 0.5), 0, 1) * m, np.maximum(rim(m, 1.6), v * 0.7 * m)


def rock():
    a = np.sort(rng.uniform(0, 6.283, 9) * 0.25 + np.arange(9) / 9 * 6.283 * 0.95)
    r = rng.uniform(0.62, 0.92, 9)
    pts = [*zip(np.cos(a) * r, np.sin(a) * r * 0.86)]
    m = draw([("fill", pts, 0)])
    hub = (-0.08, 0.16)
    tone = np.zeros((C, C))
    seams = []
    for i in range(9):
        p, q = pts[i], pts[(i + 1) % 9]
        mid = np.arctan2(p[1] + q[1], p[0] + q[0])
        light = 0.50 + 0.45 * np.sin(mid + 0.6)
        tone = np.maximum(tone, draw([("fill", [hub, p, q], 0)]) * light)
        if i % 2 == 0:
            seams.append(("line", [hub, p], 0.014))
    n = soft(30, 4)
    return m * (0.35 + 0.65 * n), np.clip(tone + 0.4 * (n - 0.5), 0, 1) * m, np.maximum(rim(m), draw(seams) * m * 0.8)


def cracks():
    """Paving struck in one place: plates that grow outwards, a few long breaks between them, crumbs in the
    middle. The break is the light tone, the lip on its lower right side the dark one."""
    seeds = []
    for r, count in ((0.0, 1), (0.10, 6), (0.22, 8), (0.38, 10), (0.58, 12), (0.82, 14), (1.10, 16)):
        a = (np.arange(count) + rng.uniform(-0.32, 0.32, count) + rng.uniform()) / count * 6.283
        k = r * rng.uniform(0.78, 1.22, count)
        seeds += [*zip(k * np.cos(a), k * np.sin(a))]
    far = np.stack([np.hypot(P - x, Q - y) for x, y in seeds])
    order = np.argsort(far, axis=0)
    first, second = np.take_along_axis(far, order[:1], 0)[0], np.take_along_axis(far, order[1:2], 0)[0]
    seeds = np.array(seeds)
    apart = np.hypot(*(seeds[order[0]] - seeds[order[1]]).transpose(2, 0, 1))
    # distance to the border between the two nearest plates
    gap = (second**2 - first**2) / (2 * np.maximum(apart, 1e-3))
    r = np.hypot(P, Q)
    # borders that run outwards are breaks and stay longest; those across them soon end
    between = (seeds[order[0]] + seeds[order[1]]).transpose(2, 0, 1) / 2
    along = seeds[order[0]] - seeds[order[1]]
    across = np.abs(along[..., 0] * between[0] + along[..., 1] * between[1]) / np.maximum(apart * np.hypot(*between), 1e-3)
    pair = np.sin(np.minimum(order[0], order[1]) * 12.9898 + np.maximum(order[0], order[1]) * 78.233) * 43758.5
    luck = pair - np.floor(pair)
    lasting = 1.10 - r - 0.62 * across * step(0.12, 0.40, r) + 0.62 * (luck - 0.5) + 0.12 * (soft(30, 5) - 0.5)
    wide = (0.013 * (1 - r) + 0.003) * step(0.0, 0.30, lasting)
    m = (1 - step(wide - 0.006, wide + 0.003, gap)) * (wide > 0.001)
    m = np.maximum(m, (r < 0.12) * step(0.52, 0.60, level(noise(C, C, 7, 7, 0.6))))
    lip = np.clip(np.roll(m, (1, 1), (0, 1)) - m, 0, 1)
    body = np.maximum(m, lip * 0.8) * np.clip(0.14 + 0.86 * lasting, 0, 1)
    return body, 1 - lip, np.zeros((C, C))


def burst():
    """Flicks of a dry brush thrown outwards, a few heavy, most thin. The inner ends wear away first."""
    body, tone = np.zeros((C, C)), np.zeros((C, C))
    streaks = level(noise(C, C, 220, 5, 0.4))
    a = 0.0
    while a < 6.283 - 0.12:
        heavy = rng.uniform() < 0.32
        long = rng.uniform(0.74, 0.97) if heavy else rng.uniform(0.36, 0.72)
        start = rng.uniform(0.07, 0.20) + (0.0 if heavy else 0.10)
        fat = rng.uniform(0.050, 0.088) if heavy else rng.uniform(0.014, 0.036)
        bend = rng.uniform(-0.10, 0.10)
        s = P * np.cos(a) + Q * np.sin(a)
        t = -P * np.sin(a) + Q * np.cos(a) + bend * s * s
        k = np.clip((s - start) / (long - start), 0, 1)
        wide = fat * step(0, 0.30, k) * (1 - k) ** 0.65
        row = np.clip((t / fat * 26 + rng.uniform(40, 210)).astype(int), 0, C - 1)
        hair = streaks[row, (np.clip(s, 0, 1) * (C - 1)).astype(int)]
        on = (s > start) & (s < long)
        inside = step(0, 0.012, wide - np.abs(t)) * step(0.45 * k**1.5, 0.45 * k**1.5 + 0.12, hair + 0.02) * on
        body = np.maximum(body, inside * (0.16 + 0.84 * k**0.7))
        tone = np.maximum(tone, inside * np.clip(0.95 - 0.35 * k + 0.5 * t / fat + 0.3 * (hair - 0.5), 0, 1))
        a += rng.uniform(0.20, 0.52) + (0.12 if heavy else 0)
    line = (body > 0.05) * (1 - step(0.30, 0.62, tone))
    return body, tone, line


def lantern():
    m_body = draw([("fill", [(0.46 * np.sign(np.cos(t)) * abs(np.cos(t)) ** 0.8, 0.52 * np.sin(t)) for t in np.linspace(0, 6.283, 60)], 0)])
    caps = draw([("fill", [(-0.24, 0.48), (0.24, 0.48), (0.19, 0.60), (-0.19, 0.60)], 0), ("fill", [(-0.24, -0.48), (0.24, -0.48), (0.19, -0.58), (-0.19, -0.58)], 0),
                 ("line", [(0, 0.6), (0, 0.80), (0.10, 0.88), (0.20, 0.82)], 0.03)])
    tassel = draw([("line", [(x * 0.4, -0.58), (x, -0.95)], 0.014) for x in (-0.10, -0.05, 0, 0.05, 0.10)])
    ribs = draw([("line", [(k * 0.46 * np.cos(t), 0.52 * np.sin(t)) for t in np.linspace(-1.5, 1.5, 24)], 0.013) for k in (-0.72, -0.36, 0, 0.36, 0.72)])
    n = soft(40, 6)
    m = np.maximum(m_body, np.maximum(caps, tassel))
    glow = np.exp(-(P**2 * 7 + (Q + 0.1) ** 2 * 5))
    tone = np.where(m_body > caps, 0.30 + 0.70 * glow + 0.2 * (n - 0.5), 0.08)
    return m * (0.4 + 0.6 * n), np.clip(tone, 0, 1) * m, np.clip(np.maximum(rim(m), np.maximum(ribs * 0.55 * m_body, caps)), 0, 1)


def dragon():
    """Head of a water dragon in profile, looking along +x."""
    skull = [(-0.95, 0.16), (-0.62, 0.30), (-0.34, 0.42), (-0.10, 0.38), (0.06, 0.26), (0.26, 0.20), (0.52, 0.22), (0.66, 0.30), (0.80, 0.24), (0.88, 0.10),
             (0.80, 0.02), (0.60, 0.03), (0.34, -0.02), (0.10, -0.05), (0.02, -0.10), (0.24, -0.20), (0.48, -0.24), (0.62, -0.20), (0.70, -0.26), (0.58, -0.36),
             (0.30, -0.40), (0.02, -0.36), (-0.22, -0.40), (-0.50, -0.34), (-0.95, -0.30)]
    teeth = [[(x, y), (x + 0.045, y), (x + 0.03, y - d)] for x, y, d in ((0.70, 0.03, 0.13), (0.56, 0.03, 0.08), (0.42, 0.005, 0.07), (0.28, -0.03, 0.06))]
    teeth += [[(x, y), (x + 0.045, y), (x + 0.03, y + d)] for x, y, d in ((0.56, -0.22, 0.12), (0.42, -0.24, 0.07), (0.30, -0.22, 0.06))]
    curve = lambda a, b, c, w0, w1: [("line", [tuple((1 - t) ** 2 * np.array(a) + 2 * t * (1 - t) * np.array(b) + t * t * np.array(c)), tuple((1 - t - 0.05) ** 2 * np.array(a) + 2 * (t + 0.05) * (0.95 - t) * np.array(b) + (t + 0.05) ** 2 * np.array(c))], w0 + (w1 - w0) * t) for t in np.arange(0, 0.95, 0.05)]
    horn = curve((-0.22, 0.38), (-0.45, 0.62), (-0.85, 0.66), 0.085, 0.015) + curve((-0.44, 0.53), (-0.52, 0.72), (-0.66, 0.86), 0.05, 0.012)
    mane = []
    for y0, x1, y1 in ((0.28, -0.98, 0.44), (0.12, -0.99, 0.04), (-0.08, -0.98, -0.12), (-0.22, -0.98, -0.50), (-0.34, -0.80, -0.70), (-0.36, -0.50, -0.74)):
        mane += curve((-0.42, y0), ((-0.42 + x1) / 2, y0 * 1.5), (x1, y1), 0.12, 0.012)
    beard = curve((0.36, -0.36), (0.34, -0.60), (0.10, -0.72), 0.05, 0.01) + curve((0.18, -0.38), (0.10, -0.58), (-0.12, -0.66), 0.05, 0.01)
    whisker = curve((0.76, 0.20), (0.98, 0.52), (0.56, 0.72), 0.030, 0.008) + curve((0.74, -0.24), (0.95, -0.42), (0.80, -0.70), 0.026, 0.008)
    head = draw([("fill", skull, 0)])
    bone = draw([("fill", t, 0) for t in teeth])
    hairs = draw(horn + mane + beard + whisker)
    m = np.maximum(np.maximum(head, bone), hairs)
    eye = draw([("fill", [(0.02, 0.22), (0.10, 0.27), (0.20, 0.20), (0.10, 0.17)], 0)])
    pupil = draw([("fill", [(0.09, 0.245), (0.13, 0.245), (0.13, 0.18), (0.09, 0.18)], 0)])
    brow = draw([("line", [(-0.12, 0.26), (0.04, 0.32), (0.24, 0.24)], 0.045)])
    scale = draw([("line", [(x + 0.07 * np.cos(t), y + 0.07 * np.sin(t)) for t in np.linspace(-1.4, 1.4, 9)], 0.010) for x in np.arange(-0.60, -0.02, 0.11) for y in np.arange(-0.28, 0.32, 0.12)])
    nose = draw([("line", [(0.70, 0.16), (0.76, 0.20), (0.80, 0.15)], 0.022), ("line", [(0.02, -0.10), (0.26, -0.05), (0.60, 0.0)], 0.018)])
    n = soft(50, 6)
    tone = np.clip(0.42 + 0.55 * step(-0.35, 0.45, Q) + 0.25 * (n - 0.5), 0, 1)
    tone = np.maximum(tone * m, np.maximum(bone, eye))
    line = np.maximum(rim(m, 1.6), np.maximum(rim(head, 1.8), np.maximum(scale * head * 0.45, np.maximum(brow, np.maximum(nose, pupil)))))
    return m * (0.35 + 0.65 * n), tone, np.clip(line - bone * 0.5, 0, 1)


def moon():
    """A full moon laid in with one wet brush: seas, a brighter side, a rim that is not quite round."""
    a = np.arctan2(Q, P)
    edge = 0.87 + 0.006 * np.sin(3 * a + 1) + 0.004 * np.sin(7 * a + 2) + 0.004 * noise(C, C, 20, 20, 0.8)
    r = np.hypot(P, Q)
    m = 1 - step(-0.012, 0.014, r - edge)
    seas = step(0.52, 0.86, level(noise(C, C, 88, 70, 1.3) + 0.35 * noise(C, C, 18, 18, 0.7)))
    n = soft(60, 6)
    tone = 0.92 - 0.50 * seas * (1 - step(0.55, 0.86, r)) + 0.16 * (n - 0.5) - 0.22 * step(0.1, 1.5, P - Q)
    side = step(-0.1, 1.0, (P * 0.7 - Q * 0.7) / 0.86)
    line = m * step(-0.045, 0.0, (r - edge) / np.maximum(side, 0.05)) * side
    return m * (0.30 + 0.70 * n), np.clip(tone, 0, 1) * m, line


def dabs():
    """Foliage the way ink painters dot it: a dark wash, small flat dabs over it, the lightest last.
    A dab that wears away goes whole."""
    n = soft(46, 9)
    r = np.hypot(P / 0.88, Q / 0.74) + 0.13 * np.sin(5 * np.arctan2(Q, P) + 1.7) + 0.30 * (n - 0.5)
    body = 0.30 * (1 - step(0.62, 0.84, r))
    tone = np.full((C, C), 0.10)
    for coat, (count, low, high) in enumerate(((190, 0.10, 0.36), (170, 0.34, 0.64), (90, 0.66, 1.0))):
        placed = 0
        while placed < count:
            x, y = rng.uniform(-0.93, 0.93, 2)
            r = np.hypot(x / 0.92, y / 0.80) + 0.16 * np.sin(5 * np.arctan2(y, x) + 1.7)
            # light falls on the upper left of every bunch
            if r > 1.0 or (coat == 2 and rng.uniform() > 0.45 + 0.6 * y - 0.35 * x):
                continue
            placed += 1
            a = rng.normal(0.9 if x < 0 else -0.9, 0.55)
            long, fat = rng.uniform(0.034, 0.066), rng.uniform(0.012, 0.022)
            s = (P - x) * np.cos(a) + (Q - y) * np.sin(a)
            t = -(P - x) * np.sin(a) + (Q - y) * np.cos(a)
            on = step(0, 0.22, 1 - np.hypot(s / long, t / (fat * np.clip(1 - 0.6 * s / long, 0.25, 1.6))))
            keep = rng.uniform(0.34, 1.0) * (1.0 - 0.35 * np.hypot(x, y))
            body = body + (keep - body) * on * (on > 0.35)
            tone = tone + (rng.uniform(low, high) - tone) * on
    return body, tone, np.zeros((C, C))


def whale():
    """A humpback from above, swimming along +x: broad head, long fins, flukes."""
    u = np.linspace(0, 1, 60)
    spine = lambda t: -0.72 + 1.62 * t
    wide = 0.030 + 0.215 * np.sin(np.pi * np.clip(u, 0, 1) ** 1.55) ** 0.85 * (0.35 + 0.65 * u) ** 0.4
    sway = 0.05 * np.sin(u * 4.2)
    x = spine(u)
    trunk = [*zip(x, sway + wide)] + [*zip(x[::-1], (sway - wide)[::-1])]
    fins = []
    for k in (-1, 1):
        fins.append([(0.30, k * 0.15), (0.18, k * 0.42), (-0.02, k * 0.70), (-0.26, k * 0.90), (-0.20, k * 0.72), (-0.08, k * 0.48), (-0.02, k * 0.18)])
        fins.append([(-0.66, k * 0.02), (-0.76, k * 0.16), (-0.90, k * 0.40), (-0.98, k * 0.50), (-0.95, k * 0.28), (-0.86, k * 0.10), (-0.84, 0.0)])
    m = draw([("fill", s, 0) for s in [trunk, *fins]])
    m = step(0.30, 0.70, blur(m, 2.2))
    b = draw([("fill", trunk, 0)])
    n = soft(40, 5)
    ridge = np.exp(-(((Q - np.interp(P, x, sway)) / 0.05) ** 2)) * b
    spots = step(0.80, 0.92, level(noise(C, C, 9, 9, 0.5))) * b * step(0.0, 0.7, P)
    pleats = draw([("line", [(0.36 + 0.02 * i, k * (0.02 + 0.032 * i)), (0.84 - 0.02 * i, k * (0.012 + 0.022 * i))], 0.008) for i in range(1, 6) for k in (-1, 1)])
    tone = np.clip(0.36 + 0.42 * ridge + 0.40 * spots + 0.35 * (n - 0.5) + 0.22 * rim(m, 4.0), 0, 1)
    return m * (0.35 + 0.65 * n), tone * m, np.maximum(rim(m, 1.5), pleats * 0.5 * b)


def peak():
    """A mountain of a scroll: a hard ridge, spurs falling from it, scraped shadows, a foot lost in mist."""
    xs = np.array([-1, -0.86, -0.70, -0.60, -0.46, -0.37, -0.27, -0.17, -0.08, 0.0, 0.07, 0.15, 0.22, 0.33, 0.44, 0.52, 0.66, 0.80, 1])
    ys = np.array([-1, -0.62, -0.40, -0.10, 0.02, 0.28, 0.24, 0.62, 0.70, 0.92, 0.72, 0.66, 0.38, 0.30, 0.02, 0.10, -0.24, -0.62, -1])
    ridge = lambda x: np.interp(x, xs, ys)
    wander = noise(C, C, 40, 40, 1.0)
    below = ridge(P + 0.012 * wander) - Q
    m = step(-0.006, 0.010, below)
    gap = np.full((C, C), 9.0)
    for x in (-0.60, -0.46, -0.34, -0.17, -0.05, 0.03, 0.15, 0.26, 0.38, 0.52, 0.68):
        deep = ridge(x) - Q
        # straight pieces, as a brush sets them, stepping outwards
        knots = np.cumsum(np.append(0, rng.uniform(0.07, 0.24, 14)))
        steps = np.append(0, np.cumsum(rng.uniform(-0.035, 0.035, 14)))
        run = x + deep * (0.55 * x + 0.05 * np.sin(9 * x)) + np.interp(deep, knots, steps) + 0.006 * wander
        dx = P - run
        gap = np.where((deep > 0) & (dx > -0.004) & (dx < gap), dx, gap)
    grain = level(noise(C, C, 4, 70, 0.6))
    scrape = grain[np.clip((below * 105).astype(int), 0, C - 1), ((P - P * below * 0.4) * 128 + 128).astype(int) % C]
    n = soft(56, 9)
    lit = 0.16 + 0.62 * step(0.0, 0.17, gap - 0.10 * (scrape - 0.4)) + 0.34 * (scrape - 0.5) + 0.14 * (n - 0.5) - 0.12 * step(-0.2, 0.7, P)
    mist = step(-0.95, 0.10, Q + 0.40 * (n - 0.5))
    fade = 1 - step(0.45, 1.25, below)
    line = m * np.maximum(1 - step(0.012, 0.036, below), (1 - step(0.006, 0.026, gap)) * fade * step(0.15, 0.45, scrape + 0.2))
    return m * mist * (0.40 + 0.60 * n), np.clip(lit, 0, 1) * m, np.clip(line * mist, 0, 1)


def marks():
    cells = [splat(11, 0.30, 0.90, 26), splat(17, 0.24, 0.94, 40), splat(8, 0.36, 0.80, 18), splat(23, 0.16, 0.95, 46), moon(),
             puff(0.86), puff(0.70), puff(0.94), puff(0.60), dabs(),
             sword(), petal(), leaf(), rock(), whale(),
             cracks(), burst(), lantern(), dragon(), peak()]
    save("marks", [np.vstack([np.hstack([c[k] for c in cells[r * 5 : r * 5 + 5]]) for r in range(4)]) for k in range(3)], (30, 40, 16))


if __name__ == "__main__":
    brush()
    marks()
