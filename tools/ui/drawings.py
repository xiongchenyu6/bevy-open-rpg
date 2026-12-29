"""Ink drawings that go over both pages of the book, faint below writing and dark where nothing is written yet.

drawings.py [name...]   writes assets/ui/ink/{bamboo,road,swords,boat}.webp: white, the ink is in the alpha.
The left half is seen on the left page, the right half on the right page and alone on a phone; the upper right stays
empty, because lines are written there."""
import os, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFilter

HERE = os.path.dirname(os.path.abspath(__file__)); UI = os.environ.get("ASSETS", os.path.join(HERE, "../../assets")) + "/ui"
W, H = 2048, 1024
rng = np.random.default_rng(0)
Y, X = np.mgrid[0:H, 0:W].astype(np.float32)


def noise(h, w, y, x):
    """Smooth noise from 0 to 1 whose spots are about `y` by `x` texels."""
    small = Image.fromarray(rng.random((int(h / y) + 3, int(w / x) + 3)).astype(np.float32)); oy, ox = int(rng.random() * y), int(rng.random() * x)
    big = np.asarray(small.resize((max(int(small.width * x), w + ox), max(int(small.height * y), h + oy)), Image.BICUBIC)); return big[oy:oy + h, ox:ox + w].clip(0, 1)


def fractal(h, w, y, x, octaves=4, gain=0.5):
    out, total, weight = np.zeros((h, w), np.float32), 0.0, 1.0
    for _ in range(octaves): out += weight * noise(h, w, max(y, 1.01), max(x, 1.01)); total += weight; weight *= gain; y /= 2; x /= 2
    return out / total


def step(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1); return t * t * (3 - 2 * t)


def blur(a, r):
    return np.asarray(Image.fromarray((a.clip(0, 1) * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(r))).astype(np.float32) / 255


def curve(p, m):
    """`m` points on a smooth line through all of `p`, and how far along they are."""
    p = np.asarray(p, np.float32)
    if len(p) == 2: p = np.array([p[0], p.mean(0), p[1]], np.float32)
    n = len(p); d = np.r_[0, np.cumsum(np.hypot(*np.diff(p, axis=0).T))]; u = np.linspace(0, 1, m)
    t = np.interp(u * d[-1], d, np.arange(n)); i = np.clip(t.astype(int), 0, n - 2); f = (t - i)[:, None]
    q = np.vstack([2 * p[0] - p[1], p, 2 * p[-1] - p[-2]]); a, b, c, e = q[i], q[i + 1], q[i + 2], q[i + 3]
    return 0.5 * (2 * b + (c - a) * f + (2 * a - 5 * b + 4 * c - e) * f ** 2 + (3 * b - a - 3 * c + e) * f ** 3), u


class Sheet:
    """The ink that is on the paper so far."""

    def __init__(self): self.ink = np.zeros((H, W), np.float32)

    def lay(self, a, x0=0, y0=0):
        """Ink over ink gets darker, but never black at once."""
        h, w = a.shape; xa, ya, xb, yb = max(x0, 0), max(y0, 0), min(x0 + w, W), min(y0 + h, H)
        if xa >= xb or ya >= yb: return
        part = self.ink[ya:yb, xa:xb]; part[:] = 1 - (1 - part) * (1 - a[ya - y0:yb - y0, xa - x0:xb - x0].clip(0, 1))

    def lift(self, a, x0=0, y0=0):
        """Paper that was left free for what is painted next."""
        h, w = a.shape; xa, ya, xb, yb = max(x0, 0), max(y0, 0), min(x0 + w, W), min(y0 + h, H)
        if xa < xb and ya < yb: self.ink[ya:yb, xa:xb] *= 1 - a[ya - y0:yb - y0, xa - x0:xb - x0].clip(0, 1)

    def stroke(self, points, width, ink, dry=(0, .3), taper=(.1, .4), pressure=None, shake=0, streak=100, hides=False):
        """One pull of the brush. `dry`: share of its hairs without ink at the start and at the end; `taper`: how soon it
        comes down and how early it is lifted; `pressure`: along the way; `hides`: stands before what is there."""
        length = np.hypot(*np.diff(np.asarray(points, np.float32), axis=0).T).sum(); m, k = max(8, int(length / .55)), max(3, int(width / .55))
        at, u = curve(points, m)
        if shake: at = at + (noise(2, m, 1.01, 26).T - .5) * shake * 2 + (noise(2, m, 1.01, 7).T - .5) * shake * .6
        way = np.gradient(at, axis=0); way /= np.hypot(*way.T)[:, None] + 1e-6; v = np.linspace(-1, 1, k)[:, None]
        wide = width / 2 * step(0, max(taper[0], 1e-3), u + .02) ** .7 * step(0, max(taper[1], 1e-3), 1.01 - u) ** .8 * (1 + .16 * (noise(1, m, 1.01, 40)[0] - .5))
        if pressure is not None: wide = wide * np.interp(u, np.linspace(0, 1, len(pressure)), pressure)
        hairs = .6 * noise(k, m, max(1.6, k / 26), streak) + .4 * noise(k, m, 1.4, streak * .35); lack = (dry[0] + (dry[1] - dry[0]) * u ** 1.6)[None] * (.75 + .5 * np.abs(v))
        body = (step(lack - .10, lack + .12, hairs) if max(dry) > 0 else 1) * ink * (.84 + .22 * noise(k, m, k / 3 + 1.1, 60)) * step(0, .10, 1 - np.abs(v))
        px, py = at[:, 0] - way[:, 1] * v * wide, at[:, 1] + way[:, 0] * v * wide; x0, y0 = int(px.min()) - 3, int(py.min()) - 3
        part = np.zeros((int(py.max()) - y0 + 5, int(px.max()) - x0 + 5), np.float32); px, py, body = (px - x0).ravel(), (py - y0).ravel(), body.ravel()
        for dx in (0, 1):
            for dy in (0, 1):
                ix, iy = px.astype(int) + dx, py.astype(int) + dy; near = (1 - np.abs(px - ix)).clip(0, 1) * (1 - np.abs(py - iy)).clip(0, 1)
                np.maximum.at(part, (iy, ix), body * np.minimum(1, near * 2.2))
        if hides: self.lift(step(0, .25, blur(step(.02, .10, part), 2)), x0, y0)
        self.lay(part, x0, y0)

    def fill(self, points, ink, soft=1.2, grain=.3, rim=.15, round=False):
        """A shape with the darker rim of a wet brush."""
        p = np.asarray(points, np.float32); p = curve(np.vstack([p, p[:2]]), 60)[0] if round else p; x0, y0 = np.floor(p.min(0)).astype(int) - 6; x1, y1 = np.ceil(p.max(0)).astype(int) + 6
        img = Image.new("L", ((x1 - x0) * 2, (y1 - y0) * 2)); ImageDraw.Draw(img).polygon([tuple(q) for q in (p - (x0, y0)) * 2], fill=255)
        a = np.asarray(img.resize((x1 - x0, y1 - y0), Image.LANCZOS)).astype(np.float32) / 255; self.lift(a, x0, y0)
        self.lay(blur(a, soft) * ink * (1 - grain + 2 * grain * fractal(*a.shape, 26, 40) + rim * (1 - blur(a, 5)) * 2), x0, y0)

    def dab(self, x, y, r, ink):
        """The tip of the brush, set down once."""
        n = int(r * 2.2) + 3; yy, xx = np.mgrid[-n:n + 1, -n:n + 1].astype(np.float32); turn = rng.random() * 3; u, v = xx * np.cos(turn) + yy * np.sin(turn), yy * np.cos(turn) - xx * np.sin(turn)
        self.lay(step(-1.2, 1.2, r * (1 + .3 * np.sin(np.arctan2(v, u) * 3 + turn)) - np.hypot(u, v * 1.45)) * ink, int(x) - n, int(y) - n)

    def save(self, name, above=.05):
        """The drawing ends softly on all sides; `above` is the share of its height that it takes at the top."""
        u, v = X / W, Y / H; ink = self.ink * step(0, .035, u) * step(0, .035, 1 - u) * step(0, above, v) * step(0, .05, 1 - v)
        a = (ink.clip(0, 1) * 255).round().astype(np.uint8); img = Image.fromarray(np.dstack([np.full_like(a, 255)] * 3 + [a]), "RGBA").convert("RGBa").resize((1536, 768), Image.LANCZOS).convert("RGBA")
        path = f"{UI}/ink/{name}.webp"; img.save(path, quality=90, method=6, exact=True); print(name, *img.size, os.path.getsize(path))


def around(x, y, size=1.0):
    """Points given from a place, in its size."""
    return lambda *p: [(x + a * size, y + b * size) for a, b in p]


# ---- land and sky

def ridge(peaks, base):
    """The upper edge of a range. Peaks: where, how high, how wide, and which side is steeper."""
    x = X[0]; up = np.zeros(W, np.float32)
    for cx, high, wide, lean in peaks:
        t = (x - cx) / wide; t = t * np.where(t > 0, 1 + lean, 1 - lean); up = np.maximum(up, high * np.exp(-np.abs(t) ** 1.35 * 1.5))
    return base - up * (1 + .68 * (fractal(1, W, 1.01, 150, 7, .62)[0] - .5)) - 3 * (noise(1, W, 1.01, 9)[0] - .5) * (up > 4)


def mountains(s, peaks, base, tone, fade, wrinkles, across=((0, W), (1, 1))):
    """A range in one wash that dissolves into mist, with the wrinkles of rock on the side away from the light."""
    top = ridge(peaks, base); d = Y - top[None]; below = np.maximum(d, 0); inside = step(-1.2, 2.2, d) * np.interp(X[0], *across)[None]
    slope = np.gradient(np.convolve(np.pad(top, 20, "edge"), np.ones(41) / 41, "valid"))[None]
    body = (.72 * np.exp(-below / fade) + .28 * np.exp(-below / (fade * .18))) * (.66 + .68 * fractal(H, W, 70, 60, 6, .6))
    row, col = np.clip(d / 3.2, 0, H - 1).astype(int), ((X - d * np.clip(slope * .9, -1.2, 1.2)) % W).astype(int)
    lines = .55 * noise(H, W, 80, 7)[row, col] + .45 * noise(H, W, 50, 15)[row, col]
    body += wrinkles * step(.50, .74, lines) * step(2, 14, d) * np.exp(-below / (fade * .85)) * (.35 + .9 * step(-.25, .7, slope))
    s.ink *= 1 - .92 * inside * np.exp(-np.maximum(d - fade * .5, 0) / (fade * .8)); s.lay(body * inside * tone)


def moon(s, x, y, r):
    """Left white; only the night around it is painted."""
    d = np.hypot(X - x, (Y - y) * 1.06); s.lay(step(r - 1.2, r + 1.2, d) * np.exp(-np.maximum(d - r, 0) / (r * 1.43)) * .24 * (.35 + 1.3 * fractal(H, W, 70, 190, 5)))


def birds(s, *flock):
    for x, y, size in flock:
        for way in (-1, 1): s.stroke([(x, y), (x + way * size * .45, y - size * .42), (x + way * size, y - size * .12)], size * .20 + 1.2, .7, (0, 0), (.05, .6))


def clouds(s, line, small, large, apart, tone, glow):
    """A bank of white clouds: the air behind it is painted, its rounds in one thin line that turns in at the end, as on
    old screens. It hides what is below."""
    puffs, x, flat = [], -60.0, .86
    while x < W + 80:
        r = small + (large - small) * rng.random() ** 1.3; puffs.append((x, float(np.interp(x, np.linspace(0, W, len(line)), line)) + (rng.random() - .5) * r * .7, r)); x += r * apart * (.8 + .5 * rng.random())
    shape = (Y > np.interp(X[0], [p[0] for p in puffs], [p[1] + p[2] * .35 for p in puffs])[None]).astype(np.float32)
    for cx, cy, r in puffs: shape = np.maximum(shape, np.hypot((X - cx) * flat, Y - cy) < r)
    shape = step(.42, .58, blur(shape, 6) + .20 * (fractal(H, W, 34, 44) - .5)); s.ink *= 1 - shape * .97
    s.lay((1 - shape) * (blur(shape, glow) * .75 + blur(shape, glow * 2.6) * .55) * tone * (.45 + 1.1 * fractal(H, W, 60, 150, 5)))
    for i, (cx, cy, r) in enumerate(puffs):
        way = 1 if rng.random() < .5 else -1; a = np.linspace(1.12, -.12, 60)[::way] * np.pi; px, py = cx + np.cos(a) * r * .97 / flat, cy - np.sin(a) * r * .97
        free = np.all([np.hypot((px - ox) * flat, py - oy) > q * .99 for j, (ox, oy, q) in enumerate(puffs) if j != i], 0)
        runs = [part for part in np.split(np.arange(60), np.flatnonzero(np.diff(free.astype(int))) + 1) if free[part[0]] and len(part) > 9]
        if not runs: continue
        run = max(runs, key=len); ink = .30 + .30 * rng.random(); s.stroke(np.c_[px, py][run][::4], 6.5, ink, (.02, .5), (.25, .5), shake=2)
        if r > 44 and len(run) > 24 and rng.random() < .75:
            t = np.linspace(0, 1, 26); b = a[run[-1]] - way * t * 2.05 * np.pi; g = r * (.60 * (1 - t) ** .8 + .10); ox, oy = px[run[-1]] - np.cos(b[0]) * g[0] / flat, py[run[-1]] + np.sin(b[0]) * g[0]
            s.stroke(np.c_[ox + np.cos(b) * g / flat, oy - np.sin(b) * g][::2], 5.2, ink * .9, (.05, .5), (.05, .5))


def rock(s, x, y, wide, high, ink):
    """A boulder: an angular outline in several pulls, broad dry cuts on its dark side, moss in its corners."""
    a = np.linspace(-.5, .5, 8); up = (1 - np.abs(2 * a) ** 2.8) * high * (.74 + .40 * rng.random(8)); top = np.c_[x + (a + (rng.random(8) - .5) * .07) * wide, y - up]; head = lambda px: np.interp(px, top[:, 0], top[:, 1])
    d = Y - np.interp(X[0], top[:, 0], top[:, 1], left=9e9, right=9e9)[None]; inside = step(-1, 3, d); s.ink *= 1 - inside
    s.lay(inside * np.exp(-np.maximum(d, 0) / (high * .5)) * ink * .22 * (.4 + 1.2 * fractal(H, W, 40, 60)))
    for q in np.sort(rng.random(int(wide / 17))):  # the dark side of every edge
        px = top[0, 0] + (top[-1, 0] - top[0, 0]) * q; low = high * (.04 + .55 * rng.random()); steep = .75 + .5 * rng.random(); l = high * (.26 + .22 * rng.random())
        s.stroke([(px, head(px) + low), (px + l * .34 * steep, head(px) + low + l * .55), (px + l * .52, head(px) + low + l)], 15 + 15 * rng.random(), ink * (.20 + .26 * rng.random()), (.30, .95), (.04, .7), [1, .8, .4], streak=34)
    for i in range(1, 7):  # and the edge itself, from its corner down into the stone
        px, py = top[i]; l = high * (.30 + .45 * rng.random()); bend = (rng.random() - .3) * 40
        if rng.random() < .8: s.stroke([(px, py + 2), (px + bend * .3, py + l * .4), (px + bend, py + l * .7), (px + bend * .8, py + l)], 7, ink * (.55 + .35 * rng.random()), (.05, .75), (.04, .6), [1, .7, .5, .3], 3, 50)
    for b, e in ((0, 3), (2, 5), (4, 6), (5, 8)): s.stroke(top[b:e + (e < 8)], 9, ink * (.75 + .3 * rng.random()), (0, .62), (.05, .4), [1.1, .7, .9, .45], 3, 60)
    for i in rng.permutation(np.arange(1, 7))[:4]:
        for _ in range(5 + int(rng.random() * 6)): px = top[i, 0] + (rng.random() + rng.random() - 1) * 34; s.dab(px, head(px) + rng.random() * 9 - 5, 2.4 + 2.8 * rng.random(), ink * (.7 + .35 * rng.random()))


# ---- what grows

def tuft(s, x, y, size, ink):
    for a in np.linspace(-.8, .8, 7) + (rng.random(7) - .5) * .3:
        g = size * (.6 + .6 * rng.random()); s.stroke([(x + a * size * .2, y), (x + a * g * .45, y - g * .6), (x + a * g, y - g * .9)], 3.4, ink, (0, .3), (.02, .7))


def needles(s, cx, cy, r, ink):
    """A fan of pine needles on a pale touch of wash."""
    n, m, k = int(r * 1.5) * 2, int(r) * 2, int(15 + r * .30); yy, xx = np.mgrid[0:m, 0:n].astype(np.float32)
    s.lay(np.exp(-(((xx - n / 2) / (r * .95)) ** 2 + ((yy - m * .62 + r * .16) / (r * .34)) ** 2) * 1.3) * ink * .34, int(cx - n / 2), int(cy - m * .62))
    for a in np.linspace(-1.42, 1.42, k) + (rng.random(k) - .5) * .20:
        g = r * (.70 + .55 * rng.random()); bx = cx + a * r * .30; dx, dy = np.sin(a) * g, -np.cos(a) * g * .72
        s.stroke([(bx, cy), (bx + dx * .55, cy + dy * .62), (bx + dx, cy + dy)], 3 + r * .012, ink * (.75 + .3 * rng.random()), (0, .25), (.02, .7))


def pine(s, x, y, high, lean, boughs, ink):
    """An old pine. Boughs: at which height, and how long to which side."""
    t = np.array([0, .22, .45, .66, .84, 1]); tx, ty = x + lean * t ** 1.4 + np.array([0, -.05, .07, .03, .10, .06]) * np.sign(lean) * high, y - high * t; wide = high * .078; thin = np.array([1.25, 1, .85, .7, .5, .3])
    s.stroke(np.c_[tx, ty], wide, ink * .42, (0, .22), (.004, .3), thin * 1.08, 2.5, 70, hides=True)
    for away in (-1.5, -.7, .5, 1.3):  # its roots hold on to the stone
        s.stroke([(x + np.sign(away) * wide * .34, y - wide * 1.1), (x + away * wide * .62, y - wide * .22), (x + away * wide * 1.15, y + wide * .20)], wide * .34, ink * .80, (.05, .6), (.45, .6), [.5, 1, .5], 2, 40)
    for side, k, dry in ((-.44, .70, (.25, .85)), (.40, .98, (0, .42))): s.stroke(np.c_[tx + side * wide * thin, ty], wide * .24, ink * k, dry, (.004, .3), shake=3, streak=60)
    for q, off in rng.random((int(high / 9), 2)):  # bark, denser on the dark side
        q, off = q * .84, .62 * off ** .55 - .26; r = wide * (.09 + .07 * rng.random()) * (1 - .5 * q); bx, by = np.interp(q, t, tx) + off * wide * (1 - .55 * q), y - high * q
        s.stroke([(bx - r, by - r * .5), (bx - r * .1, by + r * .6), (bx + r, by - r * .6)], 2.7, ink * (.45 + .4 * rng.random()), (0, .5), (.1, .4))
    fans = [(tx[-1] + g * high * .10, ty[-1] + abs(g) * 9, high * .085) for g in (-.8, 0, .75)]
    for q, l in boughs:
        way, l = np.sign(l), abs(l) * high; bx, by = np.interp(q, t, tx), y - high * q; path = np.array([(bx, by + 6), (bx + way * l * .30, by - l * .10), (bx + way * l * .66, by - l * .03), (bx + way * l, by + l * (.10 + .10 * rng.random()))])
        s.stroke(path, high * .026, ink, (0, .4), (.01, .45), [1, .8, .55, .35], 3, 50)
        fans += [(np.interp(g, [0, .3, .66, 1], path[:, 0]), np.interp(g, [0, .3, .66, 1], path[:, 1]) - 3, high * (.085 + .030 * rng.random())) for g in np.arange(.36, 1.02, .21)]
    for cx, cy, r in sorted(fans, key=lambda fan: fan[1]): needles(s, cx, cy, r, ink * (.55 + .40 * rng.random()))


def culm(s, x, low, high, wide, lean, ink):
    """A stem of bamboo, one pull of the brush from joint to joint."""
    y, joints, at = low, [], lambda y: x + lean * (max(low - y, 0) / 1000) ** 1.3
    while y > high:
        l = wide * (4.6 + 2.6 * rng.random()) * (1 + .35 * (low - y) / (low - high)); xa, xb, top = at(y), at(y - l), y - l
        s.stroke([(xa, y), ((xa + xb) / 2, y - l / 2), (xb, top + wide * .22)], wide, ink * (.85 + .25 * rng.random()), (.02, .42), (.02, .03), [1.12, .92, .90, .94, 1.14], streak=wide * 9)
        s.stroke([(xb - wide * .62, top + wide * .02), (xb, top + wide * .16), (xb + wide * .62, top + wide * .02)], wide * .17 + 1.5, ink * 1.1, (0, .3), (.2, .3)); joints.append((xb, top)); y = top
    return joints


def spray(s, x, y, dx, dy, size, ink, groups):
    """A twig whose leaves hang in groups, like the strokes of a letter."""
    path = np.array([(x, y), (x + dx * .5, y + dy * .62), (x + dx, y + dy)]); s.stroke(path, 4.6, ink, (0, .3), (.02, .4), shake=2)
    for t in np.linspace(.38, 1, groups):
        px, py = np.interp(t, [0, .5, 1], path[:, 0]) + rng.random() * 8 - 4, np.interp(t, [0, .5, 1], path[:, 1]); n = 3 + int(rng.random() * 3); long, dark = size * (.8 + .4 * rng.random()), ink * (.55 + .5 * rng.random())
        for a in np.linspace(-.85, .95, n) + (rng.random(n) - .5) * .28:
            g = long * (.72 + .5 * rng.random()); lx, ly = np.sin(a * .95 + np.sign(dx) * .22) * g, np.cos(a * .95) * g * (.80 + .25 * rng.random())
            s.stroke([(px, py), (px + lx * .32, py + ly * .24), (px + lx * .68, py + ly * .62), (px + lx, py + ly)], long * .135, dark * (.75 + .35 * rng.random()), (0, .35), (.05, .75), [.35, 1, .95, .6, .3], streak=90)


def reeds(s, left, right, n):
    for i in range(n):
        x = left + (right - left) * (i + rng.random()) / n; mid = left + (right - left) * .43; l = 150 + 330 * np.exp(-((x - mid) / ((right - left) * .375)) ** 2) * (.7 + .4 * rng.random()); lean, ink = (.20 + .16 * rng.random()) * l, .36 + .50 * rng.random()
        at = lambda t: (x + lean * t ** 2.1, 1034 - l * t); s.stroke([at(t) for t in (0, .3, .6, .85, 1)], 5.2, ink, (0, .3), (.01, .4))
        for _ in range(2 + (rng.random() < .5)):
            px, py = at(.30 + rng.random() * .50); g, up, way = 80 + rng.random() * 120, .30 + .40 * rng.random(), 1 if rng.random() < .80 else -.7
            s.stroke([(px, py), (px + way * g * .36, py - g * up), (px + way * g * .78, py - g * up * 1.02), (px + way * g * 1.12, py - g * up * .42)], 10.5, ink * .95, (0, .45), (.12, .7), [.5, 1, .8, .4])
        if l > 270 and rng.random() < .72:  # its plume
            for j in range(16): px, py = at(.88 + .016 * j); r = (1 - abs(j - 6) / 14) * 22; s.stroke([(px, py), (px + r * .8, py - r * .15), (px + r * 1.5, py + r * .35)], 5.5, ink * .42, (.05, .6), (.05, .6))


# ---- people

def traveller(s, x, y, k):
    """From behind, a bundle on a stick over his shoulder."""
    at = around(x, y, k); s.stroke(at((-1, 0), (0, -30), (3, -62)), 30 * k, .84, (0, .15), (.01, .2), [1.25, 1, .72], hides=True)
    s.stroke(at((-7, 1), (-11, 16)), 9 * k, .85, (0, .1)); s.stroke(at((7, 0), (15, 13)), 9 * k, .85, (0, .1)); s.fill(at((-24, -64), (3, -86), (7, -86), (32, -62), (4, -68)), .92, .8)
    s.stroke(at((26, -40), (-6, -54), (-46, -72)), 4.6 * k, .9, (0, .2), (.05, .1)); s.fill(at((-62, -66), (-56, -80), (-44, -82), (-34, -72), (-34, -56), (-46, -48), (-60, -54)), .72, 1, .4, round=True); s.stroke(at((-52, -84), (-46, -76), (-38, -86)), 4 * k, .8, (0, .2))
    s.stroke(at((27, -46), (31, 14)), 4.2 * k, .85, (0, .3), (.05, .1)); s.stroke(at((10, -50), (27, -40)), 8 * k, .8, (0, .2))


def rider(s, x, y, k, ink):
    """On a flying sword, robe and hair behind him."""
    at = lambda *p: [(x + (a + b * .1) * k, y + (b - a * .1) * k) for a, b in p]
    s.fill(at((-58, 1), (-40, -3), (52, -3.4), (74, 0), (52, 3.4), (-40, 3.2)), ink, .7, .1); s.stroke(at((-44, -9), (-43, 9)), 5 * k, ink, (0, 0)); s.stroke(at((-80, 2), (-58, 1)), 5 * k, ink, (0, .2))
    s.stroke(at((4, -3), (3, -24), (8, -46)), 17 * k, ink, (0, .1), (.01, .25), [1.1, 1, .8]); s.stroke(at((4, -40), (-16, -30), (-40, -26), (-62, -31)), 11 * k, ink * .8, (0, .5), (.05, .7)); s.stroke(at((2, -10), (-16, -8), (-34, -12)), 9 * k, ink * .75, (0, .5), (.05, .7))
    s.fill(at((3, -48), (4, -57), (10, -60), (16, -56), (15, -48), (9, -45)), ink, .7, round=True); s.stroke(at((5, -57), (-8, -60), (-26, -56)), 5 * k, ink, (0, .4), (.05, .7)); s.stroke(at((9, -40), (22, -34), (32, -38)), 6 * k, ink, (0, .2))
    for i in range(4): s.stroke(at((-92 - 16 * i, 5 * i - 4), (-150 - 30 * i, 5 * i - 2), (-215 - 34 * i, 5 * i + 1)), 5 * k, ink * .28, (.2, .8), (.1, .7))


def swordsman(s, x, y):
    """Looks up from a cliff; all he has is a sword."""
    at = around(x, y); s.stroke(at((2, 0), (3, -34), (0, -70)), 27, .88, (0, .12), (.01, .2), [1.25, 1, .72], hides=True)
    s.stroke(at((4, -58), (24, -48), (46, -52)), 9, .7, (0, .5), (.05, .7)); s.stroke(at((6, -14), (24, -8), (40, -12)), 10, .7, (0, .5), (.05, .7)); s.fill(at((-9, -76), (-8, -87), (0, -92), (8, -86), (8, -75), (0, -70)), .92, .8, round=True)
    s.stroke(at((2, -90), (12, -97)), 8, .9, (0, 0)); s.stroke(at((6, -84), (22, -80), (38, -84)), 5, .85, (0, .4), (.05, .7)); s.stroke(at((-6, -56), (-20, -40), (-26, -30)), 8, .85, (0, .2))
    s.stroke(at((-22, -40), (-46, 2)), 5, .9, (0, .1), (.02, .5)); s.stroke(at((-28, -38), (-20, -28)), 4, .9, (0, 0))


def ferry(s, x, y):
    """A boat with a mat roof, its boatman leaning on the pole."""
    at = around(x, y); u = np.linspace(-1, 1, 40); rim = np.c_[u * 178, -40 * np.abs(u) ** 2.4 - 6 * (u > 0) * u ** 2]; keel = np.c_[u[::-1] * 158, 26 - 44 * np.abs(u[::-1]) ** 3.2]
    s.fill(np.vstack([rim, keel]) + (x, y), .80, grain=.35); s.stroke(np.c_[u * 182, rim[:, 1] - 3][::3] + (x, y), 9, .9, (0, .3), (.15, .15))
    a = np.linspace(np.pi, 0, 24); roof = np.c_[np.cos(a) * 66 - 14, -np.sin(a) * 58 - 2]; s.fill(np.vstack([roof, [[52, 2], [-80, 2]]]) + (x, y), .34, rim=.1); s.stroke(roof[::3] + (x, y), 8, .86, (0, .3), (.1, .2))
    for k in (-44, -26, -6, 14, 32): s.stroke(at((k - 8, -2), (k, -30 + abs(k + 14) * .25), (k + 5, -56 + abs(k + 14) * .55)), 4, .55, (0, .4))
    s.stroke(at((112, -20), (116, -60), (113, -94)), 30, .82, (0, .2), (.02, .25), [1.1, 1, .7]); s.stroke(at((104, -18), (100, -44)), 13, .7); s.stroke(at((112, -80), (134, -74), (152, -86)), 9, .8)
    s.fill(at((80, -96), (112, -122), (116, -122), (148, -94), (114, -101)), .9); s.stroke(at((104, -178), (152, -84), (206, 34)), 4.6, .85, (0, .35), (.05, .3), shake=1.5)
    for i, (dx, l, k) in enumerate([(-6, 280, .42), (20, 230, .34), (-20, 190, .27), (30, 130, .20), (4, 90, .15)]): s.stroke(at((dx - l / 2, 40 + i * 13), (dx, 42 + i * 13 + rng.random() * 4 - 2), (dx + l / 2, 40 + i * 13)), 8, k, (.2, .7), (.3, .4), streak=60)
    s.stroke(at((190, 38), (222, 40), (262, 37)), 6, .35, (.1, .6), (.3, .4))


# ---- the four drawings

def bamboo(s):
    for x, wide, lean, ink in [(330, 15, 40, .26), (1690, 14, -30, .24), (470, 11, 60, .18), (1560, 10, -60, .16)]: culm(s, x, H + 40, -40, wide, lean, ink)
    for twig in [(360, 420, 150, -60, 84, .22), (1660, 380, -150, -40, 80, .22), (500, 640, 110, -50, 70, .18)]: spray(s, *twig, 4)
    left, right, near = culm(s, 150, H + 60, -80, 30, 70, .66), culm(s, 1900, H + 60, -60, 33, -80, .70), culm(s, 246, H + 60, 330, 22, 90, .50)
    for joint, *twig in [(left[1], 190, -70, 128, .72, 4), (left[3], 230, -40, 120, .66, 5), (near[-1], 150, -30, 110, .60, 4), (right[1], -210, -80, 132, .76, 5), (right[2], -150, 20, 118, .62, 4), (right[4], -230, -20, 118, .62, 4)]: spray(s, *joint, *twig)
    s.save("bamboo", .30)


def road(s):
    far = ((0, 820, 1000, W), (0, 0, 1, 1)); near = ((0, 860, 1080, W), (0, 0, 1, 1))
    mountains(s, [(1150, 330, 170, .15), (1300, 440, 150, -.15), (1430, 300, 170, .3), (1020, 170, 190, 0), (1620, 160, 260, .1), (1880, 190, 240, -.1)], 640, .30, 150, .14, far)
    mountains(s, [(1090, 150, 200, 0), (1370, 220, 170, .2), (1600, 110, 220, 0), (1830, 140, 200, .1), (2030, 200, 170, 0)], 690, .50, 90, .30, near)
    t = np.linspace(0, 1, 60); y = 1050 - 330 * t ** .86; x = 1010 + 520 * t + 190 * np.sin(t * 7.6 + .3) * (1 - t * .62); wide = 128 * (1 - t) ** 1.55 + 9
    for side in (-1, 1):
        edge = np.c_[x + side * wide, y + side * wide * .10]
        for a, b in ((0, 22), (24, 40), (41, 59)): s.stroke(edge[a:b:3], 7 - 4 * t[a], .62 - .25 * t[a], (.1, .6), (.2, .4), shake=3, streak=80)
        for q in rng.random(46) ** 1.1:
            px, py = edge[int(q * 59)] + (side * (8 + rng.random() * 60) * (1 - .75 * q), 4); s.stroke([(px, py), (px + side * (30 + 50 * rng.random()) * (1 - .7 * q), py + 6 * rng.random() - 2)], 8 * (1 - .6 * q), .16 + .22 * rng.random(), (.2, .8), (.2, .6))
        for q in rng.random(13): px, py = edge[int(q * 56)]; tuft(s, px + side * (6 + 26 * rng.random()) * (1 - .6 * q), py + 3, (15 + 22 * rng.random()) * (1 - .68 * q), .45 + .35 * rng.random())
    traveller(s, x[21] + 6, y[21] + 2, 1.12); rock(s, 330, 1010, 520, 120, .75); rock(s, 560, 1016, 260, 78, .62); rock(s, 130, 1020, 230, 96, .6)
    pine(s, 300, 912, 640, 110, [(.36, .24), (.47, -.40), (.60, .40), (.72, -.34), (.80, .30), (.90, -.22)], .88); pine(s, 505, 950, 330, -46, [(.42, .34), (.58, -.36), (.74, .32), (.88, -.22)], .66)
    birds(s, (640, 250, 24), (700, 216, 19), (745, 240, 16), (792, 206, 13)); s.save("road")


def swords(s):
    moon(s, 620, 330, 104)
    mountains(s, [(1180, 250, 120, .1), (1290, 340, 100, -.1), (930, 170, 130, 0), (1420, 190, 150, .2), (330, 150, 150, 0)], 740, .34, 170, .16); clouds(s, (730, 750, 710, 700, 730), 36, 84, 1.25, .24, 30)
    mountains(s, [(760, 230, 110, .1), (870, 150, 120, .2), (1530, 150, 150, 0), (130, 190, 130, -.1)], 820, .56, 120, .34); clouds(s, (830, 830, 830, 800, 840), 44, 104, 1.3, .30, 34)
    clouds(s, (950, 940, 950, 980, 1000), 60, 124, 1.35, .24, 36); rider(s, 640, 330, 1.05, .85); rider(s, 846, 452, .74, .7); rider(s, 1150, 214, .86, .78)
    rock(s, 1830, 1030, 620, 150, .8); rock(s, 1600, 1034, 300, 104, .75); swordsman(s, 1604, 932); s.save("swords")


def boat(s):
    moon(s, 690, 236, 78); far = ((0, 900, 1150, W), (0, 0, 1, 1)); near = ((0, 860, 1180, W), (0, 0, 1, 1))
    mountains(s, [(1290, 150, 190, .2), (1500, 262, 170, -.2), (1650, 190, 190, .25), (1880, 330, 200, -.1), (2060, 230, 200, 0), (1090, 80, 190, 0)], 560, .34, 120, .14, far)
    mountains(s, [(1210, 60, 230, .1), (1460, 96, 170, .1), (1760, 150, 230, -.2), (2040, 190, 190, 0)], 588, .58, 60, .35, near)
    for x, y, l, wide, ink in [(1420, 606, 760, 8, .34), (900, 640, 420, 6, .20), (1720, 672, 420, 7, .26), (800, 716, 360, 6, .20), (1700, 806, 420, 8, .24), (690, 812, 420, 7, .20), (1130, 892, 480, 8, .22), (1760, 906, 330, 7, .18)]:
        s.stroke(np.c_[np.linspace(x - l / 2, x + l / 2, 7), y + (rng.random(7) - .5) * 5], wide, ink, (.15, .72), (.25, .5), streak=160)
    ferry(s, 1270, 752); reeds(s, 60, 620, 24); birds(s, (820, 330, 22), (868, 306, 18), (906, 322, 15), (948, 292, 13), (770, 366, 16)); s.save("boat")


if __name__ == "__main__":
    for draw, seed in ((bamboo, 9), (road, 23), (swords, 5), (boat, 11)):
        if not sys.argv[1:] or draw.__name__ in sys.argv[1:]: rng = np.random.default_rng(seed); draw(Sheet())
