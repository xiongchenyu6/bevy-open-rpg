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


def outline(posts, n=10):
    """A closed smooth line through all of `posts`."""
    p = np.array(posts)
    a, b, c, d = np.roll(p, 1, 0), p, np.roll(p, -1, 0), np.roll(p, -2, 0)
    t = np.linspace(0, 1, n, endpoint=False)[:, None, None]
    line = b * (2 * t**3 - 3 * t**2 + 1) + (c - a) / 2 * (t**3 - 2 * t**2 + t) + c * (3 * t**2 - 2 * t**3) + (d - b) / 2 * (t**3 - t**2)
    return [tuple(q) for q in line.transpose(1, 0, 2).reshape(-1, 2)]


def lock(a, b, c, w0, w1=0.010, wave=0.0, turns=1.0, n=22):
    """Outline of a lock of hair from `a` over `b` to `c`, round at the root, thick to thin, swinging `turns` times."""
    a, b, c = np.array(a), np.array(b), np.array(c)
    t = np.linspace(0, 1, n)[:, None]
    line = (1 - t) ** 2 * a + 2 * t * (1 - t) * b + t * t * c
    ahead = np.gradient(line, axis=0)
    side = np.stack([-ahead[:, 1], ahead[:, 0]], 1) / np.maximum(np.hypot(*ahead.T), 1e-6)[:, None]
    line = line + side * wave * np.sin(t * turns * 2 * np.pi) * t
    wide = (w1 + (w0 - w1) * (1 - t) ** 0.8) / 2 * np.sqrt(np.clip(t * 8 + 0.02, 0, 1))
    return [*map(tuple, line + side * wide)] + [*map(tuple, (line - side * wide)[::-1])]


class Sheet:
    """Shapes laid one over the other, each with its own tone and ink line."""

    def __init__(self):
        self.body, self.tone, self.line = (np.zeros((C, C)) for _ in range(3))

    def lay(self, shape, tone, body=1.0, width=1.5, ink=1.0):
        m = draw([("fill", shape, 0)])
        self.tone += (np.clip(tone, 0, 1) - self.tone) * m
        self.body += (body - self.body) * m
        self.line = np.maximum(self.line * (1 - m), rim(m, width) * ink)
        return m

    def ink(self, *lines):
        """`(a, b, c, width)`: single hairs of ink."""
        m = np.max([draw([("fill", lock(a, b, c, w, 0.004), 0)]) for a, b, c, w in lines], 0) * (self.body > 0)
        self.line = np.maximum(self.line, m)

    def planes(self):
        return self.body, self.tone, np.clip(self.line, 0, 1)


def soul():
    """A wailing ghost in three-quarter view, looking along +x: sunken eyes that still glow, a mouth torn open,
    hair and shroud streaming back. The shroud wears away first."""
    hair = level(noise(C, C, 170, 6, 0.4))
    n = soft(50, 6)
    s = Sheet()
    cloth = lambda lit: np.clip(lit * step(-1.05, 0.25, P) + 0.10 + 0.42 * (hair - 0.5), 0, 1)
    thin = np.clip(0.10 + 0.55 * step(-1.0, 0.2, P) * (0.45 + 0.55 * hair), 0, 1)
    for a, b, c, w, wave, lit in (((0.30, -0.42), (-0.10, -0.62), (-0.66, -0.93), 0.20, 0.10, 0.34), ((0.30, 0.52), (-0.10, 0.96), (-0.74, 0.88), 0.22, -0.09, 0.40),
                                  ((0.22, -0.16), (-0.25, -0.30), (-0.97, -0.56), 0.34, 0.12, 0.44), ((0.22, 0.42), (-0.25, 0.80), (-0.98, 0.52), 0.34, 0.13, 0.52),
                                  ((0.20, 0.06), (-0.30, -0.06), (-0.99, -0.18), 0.40, -0.12, 0.56), ((0.20, 0.26), (-0.25, 0.42), (-0.90, 0.17), 0.36, -0.10, 0.62)):
        s.lay(lock(a, b, c, w, 0.012, wave, 1.3), cloth(lit), thin, 1.4)
    face = s.lay(outline([(0.28, 0.63), (0.50, 0.66), (0.69, 0.53), (0.79, 0.32), (0.76, 0.18), (0.81, 0.07), (0.77, -0.07), (0.70, -0.20), (0.73, -0.38), (0.67, -0.61), (0.54, -0.74),
                          (0.40, -0.64), (0.31, -0.42), (0.15, -0.18), (0.07, 0.10), (0.09, 0.38), (0.16, 0.55)]),
                 0.97 - 0.34 * step(0.36, 0.02, P) - 0.20 * step(-0.25, -0.75, Q) + 0.16 * (n - 0.5), 0.62 + 0.38 * n, 1.8)
    spot = lambda x, y, a, b, turn: step(-0.12, 0.12, 1 - np.hypot(((P - x) * np.cos(turn) + (Q - y) * np.sin(turn)) / a, (-(P - x) * np.sin(turn) + (Q - y) * np.cos(turn)) / b))
    torn = 1 + 0.06 * np.sin(np.arctan2(Q + 0.40, (P - 0.545) * 2) * 5 + 1) + 0.05 * np.sin(np.arctan2(Q + 0.40, (P - 0.545) * 2) * 11)
    eyes = np.maximum(spot(0.35, 0.13, 0.125, 0.150, 0.55), spot(0.67, 0.13, 0.085, 0.130, -0.55))
    holes = np.maximum(np.maximum(eyes, spot(0.545, -0.40, 0.108 * torn, 0.225 * torn, 0.10)), spot(0.585, -0.06, 0.018, 0.040, 0.3))
    s.tone -= 0.55 * blur(holes, 7.0) * face * (1 - holes)
    s.line = np.maximum(s.line, holes * face)
    s.ink(((0.12, 0.29), (0.32, 0.44), (0.49, 0.37), 0.055), ((0.83, 0.28), (0.70, 0.42), (0.60, 0.36), 0.045), ((0.30, 0.00), (0.27, -0.16), (0.33, -0.46), 0.045), ((0.40, -0.01), (0.39, -0.10), (0.41, -0.24), 0.030),
          ((0.68, 0.01), (0.71, -0.10), (0.68, -0.26), 0.030))
    glow = np.maximum(spot(0.37, 0.10, 0.032, 0.038, 0), spot(0.675, 0.10, 0.026, 0.034, 0))
    s.line *= 1 - glow
    s.tone = np.maximum(np.clip(s.tone, 0, 1), glow)
    # two locks blow across the brow
    for a, b, c, w, wave, lit in (((0.44, 0.67), (0.10, 0.62), (-0.42, 0.72), 0.13, 0.06, 0.50), ((0.26, 0.60), (0.02, 0.30), (-0.50, 0.30), 0.15, -0.08, 0.44)):
        s.lay(lock(a, b, c, w, 0.010, wave, 1.2), cloth(lit), thin, 1.4)
    return s.planes()


def cracks():
    """Paving struck in one place: plates that grow outwards, a few long breaks between them, crumbs in the
    middle. The break is the light tone, the lip on its lower right side the dark one."""
    seeds = []
    for r, count in ((0.0, 1), (0.13, 5), (0.30, 7), (0.52, 10), (0.80, 13), (1.10, 16)):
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
    wide = (0.016 * (1 - r) + 0.004) * step(0.0, 0.30, lasting)
    m = (1 - step(wide - 0.006, wide + 0.003, gap)) * (wide > 0.001)
    m = np.maximum(m, (r < 0.09) * step(0.55, 0.62, level(noise(C, C, 7, 7, 0.6))))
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
    """Head of a water dragon in profile, looking along +x: antlers, flaming brow, barbels, a mane that covers
    where the neck begins."""
    n = soft(50, 6)
    hair = level(noise(C, C, 150, 6, 0.4))
    s = Sheet()
    skin = lambda lit: lit + 0.46 * step(-0.30, 0.42, Q) + 0.24 * (n - 0.5)
    water = lambda lit: lit + 0.55 * (hair - 0.5) + 0.16 * step(-0.6, 0.6, Q)
    # far antler, then the mane from the outside in
    s.lay(lock((0.06, 0.40), (-0.10, 0.72), (-0.52, 0.93), 0.080, 0.012, 0.03), 0.34)
    for a, b, c, w, wave, lit in (((-0.10, -0.34), (-0.30, -0.66), (-0.72, -0.95), 0.20, 0.07, 0.30), ((-0.26, 0.38), (-0.62, 0.74), (-0.98, 0.70), 0.22, -0.06, 0.52),
                                  ((-0.20, -0.30), (-0.52, -0.56), (-0.97, -0.66), 0.26, -0.08, 0.36), ((-0.30, 0.30), (-0.66, 0.50), (-0.99, 0.40), 0.28, 0.07, 0.60),
                                  ((-0.26, -0.20), (-0.62, -0.30), (-0.99, -0.36), 0.30, 0.09, 0.44), ((-0.30, 0.16), (-0.66, 0.24), (-0.99, 0.10), 0.32, -0.08, 0.64),
                                  ((-0.26, -0.02), (-0.60, -0.02), (-0.97, -0.12), 0.32, 0.08, 0.54)):
        s.lay(lock(a, b, c, w, 0.014, wave, 1.2), water(lit), 0.30 + 0.60 * step(-1.0, -0.2, P))
    # beard
    for a, b, c, w, wave in (((0.62, -0.36), (0.56, -0.62), (0.26, -0.86), 0.085, 0.04), ((0.46, -0.40), (0.36, -0.62), (0.04, -0.80), 0.095, -0.04), ((0.28, -0.38), (0.14, -0.58), (-0.20, -0.72), 0.095, 0.04)):
        s.lay(lock(a, b, c, w, 0.010, wave, 1.1), water(0.46), 0.7)
    # the mouth, black inside, with its tongue
    s.lay(outline([(0.02, -0.12), (0.30, 0.02), (0.62, 0.08), (0.80, 0.02), (0.72, -0.24), (0.44, -0.30), (0.16, -0.24)]), 0.0, width=0.5)
    s.lay(lock((0.10, -0.20), (0.46, -0.24), (0.86, -0.02), 0.12, 0.020, 0.03), 0.62, width=1.1)
    # lower jaw with its fangs
    fang = lambda x, y, high, wide, lean: s.lay([(x - wide, y), (x + wide, y), (x + lean, y + high)], 1.0, width=0.8, ink=0.8)
    for x, y, high in ((0.68, -0.21, 0.17), (0.56, -0.24, 0.09), (0.45, -0.25, 0.08), (0.34, -0.24, 0.07)):
        fang(x, y, high, 0.026, -0.014)
    s.lay(outline([(0.06, -0.15), (0.24, -0.22), (0.42, -0.265), (0.58, -0.265), (0.70, -0.21), (0.77, -0.26), (0.71, -0.37), (0.52, -0.43), (0.24, -0.41), (-0.02, -0.38), (-0.26, -0.33), (-0.38, -0.20), (-0.18, -0.12)]), skin(0.42), 0.95)
    for x, y, high in ((0.78, 0.07, -0.19), (0.63, 0.09, -0.10), (0.52, 0.07, -0.10), (0.41, 0.04, -0.09), (0.31, 0.00, -0.07)):
        fang(x, y, high, 0.028, -0.016)
    # skull and muzzle
    s.lay(outline([(-0.44, 0.20), (-0.36, 0.38), (-0.14, 0.45), (0.06, 0.40), (0.18, 0.37), (0.28, 0.27), (0.45, 0.20), (0.60, 0.22), (0.72, 0.33), (0.85, 0.31), (0.93, 0.18), (0.88, 0.05), (0.76, 0.05),
                   (0.60, 0.09), (0.42, 0.04), (0.24, -0.05), (0.08, -0.13), (-0.08, -0.24), (-0.30, -0.20), (-0.44, -0.02)]), skin(0.52), 1.0, 1.8)
    # near antler, ear
    s.lay(lock((-0.04, 0.42), (-0.34, 0.70), (-0.90, 0.80), 0.115, 0.014, 0.03), 0.94 - 0.25 * step(0.75, 0.45, Q))
    s.lay(lock((-0.32, 0.60), (-0.44, 0.78), (-0.50, 0.97), 0.070, 0.012), 0.86)
    s.lay(lock((-0.54, 0.71), (-0.70, 0.84), (-0.82, 0.96), 0.050, 0.010), 0.86)
    s.lay(lock((-0.12, 0.26), (-0.34, 0.44), (-0.62, 0.38), 0.13, 0.010), 0.60)
    # eye under a brow like a flame
    s.lay(outline([(-0.03, 0.235), (0.06, 0.275), (0.16, 0.245), (0.245, 0.145), (0.11, 0.160)]), 1.0, width=1.3)
    s.line = np.maximum(s.line, draw([("fill", outline([(0.110, 0.27), (0.150, 0.26), (0.158, 0.17), (0.118, 0.17)]), 0)]))
    for a, b, c, w in (((0.31, 0.165), (0.19, 0.31), (-0.08, 0.385), 0.110), ((0.24, 0.29), (0.08, 0.43), (-0.20, 0.48), 0.090), ((0.12, 0.36), (0.02, 0.50), (-0.16, 0.58), 0.065)):
        s.lay(lock(a, b, c, w, 0.010, 0.02), 1.0 - 0.10 * (hair < 0.4), width=1.3)
    # nostril, wrinkles of the muzzle, the fold of the cheek
    s.ink(((0.76, 0.23), (0.82, 0.27), (0.86, 0.19), 0.060), ((0.42, 0.19), (0.46, 0.14), (0.42, 0.08), 0.030), ((0.51, 0.19), (0.55, 0.15), (0.52, 0.10), 0.028), ((0.60, 0.20), (0.64, 0.16), (0.62, 0.11), 0.026),
          ((0.06, 0.06), (-0.10, 0.12), (-0.14, -0.10), 0.040), ((-0.02, 0.02), (-0.12, 0.00), (-0.08, -0.14), 0.028), ((0.22, -0.02), (0.08, 0.04), (0.02, -0.04), 0.030))
    # barbels stream back from the nose and the lip
    for a, b, c, wave in (((0.88, 0.20), (0.98, 0.74), (0.34, 0.80), 0.05), ((0.72, -0.30), (0.98, -0.62), (0.60, -0.92), 0.04)):
        s.lay(lock(a, b, c, 0.050, 0.010, wave, 1.0), 0.80, 0.9, 1.0)
    body, tone, line = s.planes()
    return body * (0.62 + 0.38 * n), tone, line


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
    """A humpback from above, swimming along +x: broad round head with knobs, long pale fins, notched flukes."""
    bend = lambda pts: [(x, y + 0.055 * np.sin(2.9 * x + 0.5)) for x, y in pts]
    both = lambda half: bend(outline(half + [(x, -y) for x, y in half[::-1] if y > 0]))
    trunk = both([(0.95, 0.0), (0.93, 0.085), (0.85, 0.165), (0.70, 0.215), (0.50, 0.245), (0.28, 0.245), (0.06, 0.205), (-0.18, 0.145), (-0.42, 0.085), (-0.62, 0.050), (-0.76, 0.040), (-0.80, 0.0)])
    knobs = lambda t: 0.014 * np.sin(t * 34.0) * (t > 0.12)
    front = [(0.40, 0.19), (0.37, 0.36), (0.28, 0.54), (0.13, 0.72), (-0.04, 0.86), (-0.17, 0.93)]
    behind = [(-0.15, 0.83), (-0.03, 0.66), (0.08, 0.50), (0.15, 0.35), (0.16, 0.18)]
    wing = outline(front + behind)
    # the front edge is knobbly: it is the first part of the outline
    edge = len(front) * 10
    wing = [(x + (knobs(i / edge) if i < edge else 0.0), y) for i, (x, y) in enumerate(wing)]
    fluke = outline([(-0.70, 0.0), (-0.74, 0.07), (-0.79, 0.20), (-0.86, 0.35), (-0.97, 0.50), (-0.955, 0.34), (-0.925, 0.20), (-0.935, 0.09), (-0.88, 0.0)])
    wings = [bend([(x, k * y) for x, y in wing]) for k in (-1, 1)]
    tail = [bend([(x, k * y) for x, y in fluke]) for k in (-1, 1)]
    b = draw([("fill", trunk, 0)])
    f = draw([("fill", w, 0) for w in wings])
    m = draw([("fill", q, 0) for q in (trunk, *wings, *tail)])
    n, fine = soft(40, 5), level(noise(C, C, 5, 5, 0.7))
    off = Q - 0.055 * np.sin(2.9 * P + 0.5)  # from the middle line of the bent body
    # the back is round and dark, light lies along its upper side; the fins are pale, mottled at the root
    back = 0.30 + 0.46 * np.exp(-(((off - 0.075) / 0.055) ** 2)) * step(-0.8, 0.1, P) - 0.20 * step(0.02, -0.20, off)
    pale = 0.52 + 0.46 * step(0.24, 0.62, np.abs(off) + 0.22 * (fine - 0.5))
    tone = np.where(f * (1 - b) > 0.5, pale, back) + 0.26 * (n - 0.5) + 0.16 * (fine - 0.5) * (1 - f)
    # knobs in three rows on the head
    dots = [("line", bend([(x, y), (x + 0.001, y)]), 0.026) for x, y in [(0.86 - 0.075 * i, 0.0) for i in range(5)] + [(0.83 - 0.08 * i, k * (0.115 + 0.012 * i)) for i in range(6) for k in (-1, 1)]]
    dot = draw(dots)
    tone = np.clip(tone + 0.55 * dot * b, 0, 1)
    jaw = [("line", bend([(0.90, k * 0.045), (0.78, k * 0.130), (0.62, k * 0.172), (0.44, k * 0.190)]), 0.010) for k in (-1, 1)]
    blow = [("line", bend([(0.47, k * 0.016), (0.40, k * 0.042)]), 0.020) for k in (-1, 1)]
    fin = [("line", bend([(-0.22, 0.0), (-0.36, 0.0)]), 0.024)]
    line = np.maximum(rim(m, 1.6), np.maximum(rim(b, 1.4) * step(0.02, 0.2, f), draw(jaw + blow + fin) * b * 0.9))
    return m * (0.40 + 0.60 * n), tone * m, np.clip(line, 0, 1)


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


CELLS = [
    lambda: splat(11, 0.30, 0.90, 26), lambda: splat(17, 0.24, 0.94, 40), lambda: splat(13, 0.33, 0.86, 30), lambda: splat(23, 0.16, 0.95, 46), moon,
    lambda: puff(0.86), lambda: puff(0.70), lambda: puff(0.94), lambda: puff(0.60), dabs,
    sword, petal, leaf, soul, whale,
    cracks, burst, lantern, dragon, peak,
]


def marks():
    global rng
    cells = []
    for i, paint in enumerate(CELLS):
        # chance starts anew for each, so that a change to one mark leaves the others as they are
        rng = np.random.default_rng((4, i))
        cells.append(paint())
    save("marks", [np.vstack([np.hstack([c[k] for c in cells[r * 5 : r * 5 + 5]]) for r in range(4)]) for k in range(3)], (30, 40, 16))


if __name__ == "__main__":
    brush()
    marks()
