"""The small things in the landscapes of the atlas, drawn line by line with a brush: houses, trees, boats, walls, clouds.
Each is painted on a layer with the middle of its foot at (x, y)."""
from functools import lru_cache

import cv2
import numpy as np

from hills import INK, S, noise, smooth

K = 3  # finer while it is drawn


def bend(points, step=1.6, close=False):
    """A curve through the points."""
    p = np.asarray(points, np.float32)
    if len(p) < 3 and not close: n = max(int(np.linalg.norm(p[-1] - p[0]) / step), 1); return p[0] + (p[-1] - p[0]) * np.linspace(0, 1, n + 1)[:, None]
    q = np.vstack([p[-1:], p, p[:2]]) if close else np.vstack([2 * p[:1] - p[1:2], p, 2 * p[-1:] - p[-2:-1]]); out = []
    for i in range(1, len(q) - 2):
        a, b, c, d = q[i - 1:i + 3]; n = max(int(np.linalg.norm(c - b) / step), 1)
        for t in np.arange(n) / n: out.append(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t ** 3))
    out.append(q[-2]); return np.array(out, np.float32)


class Pen:
    """Draws one thing around the middle of its foot; x goes right and y goes up."""
    def __init__(self, reach, up, down=3, seed=0):
        self.reach, self.up = reach, up; self.k = S * K; self.rng = np.random.default_rng(seed)
        self.rgb = np.zeros((int((up + down) * self.k), int(2 * reach * self.k), 3), np.float32); self.a = np.zeros(self.rgb.shape[:2], np.float32)

    def fill(self, points, colour, alpha=1.0, soft=0.0):
        q = np.asarray(points, np.float32); q = np.stack([(q[:, 0] + self.reach), (self.up - q[:, 1])], 1) * self.k; room = 3 + soft * self.k * 3; H, W = self.a.shape
        (x0, y0), (x1, y1) = np.maximum(np.floor(q.min(0) - room), 0).astype(int), np.minimum(np.ceil(q.max(0) + room), (W, H)).astype(int)
        if x1 <= x0 or y1 <= y0: return
        m = np.zeros((y1 - y0, x1 - x0), np.uint8); cv2.fillPoly(m, [np.round((q - (x0, y0)) * 16).astype(np.int32)], 255, cv2.LINE_AA, 4); m = m.astype(np.float32) / 255
        if soft: m = cv2.GaussianBlur(m, (0, 0), soft * self.k)
        m *= alpha; at = np.s_[y0:y1, x0:x1]; old = self.a[at]; a = old + m * (1 - old)
        self.rgb[at] = (self.rgb[at] * (old * (1 - m))[..., None] + np.asarray(colour, np.float32) * m[..., None]) / np.maximum(a, 1e-6)[..., None]; self.a[at] = a

    def line(self, points, wide=0.7, colour=INK, alpha=0.92, curved=False, taper=0.0, shake=0.18):
        p = np.asarray(points, np.float32); p = bend(p) if curved else np.vstack([bend(p[i:i + 2])[: None if i == len(p) - 2 else -1] for i in range(len(p) - 1)])
        n = len(p); r = self.rng.normal(0, 1, (n + 4, 3)); r = (r[:-4] + r[1:-3] + r[2:-2] + r[3:-1]) / 2
        p = p + r[:, :2] * shake * 0.5; way = np.gradient(p, axis=0); way /= np.linalg.norm(way, axis=1, keepdims=True) + 1e-6; side = np.stack([-way[:, 1], way[:, 0]], 1)
        t = np.linspace(0, 1, n); w = wide * 0.41 * (1 + 0.22 * r[:, 2]) * (1 - taper * t); w = np.maximum(w, 0.08)[:, None]
        self.fill(np.vstack([p + side * w, (p - side * w)[::-1]]), colour, alpha)

    def shape(self, points, colour, wide=0.6, alpha=1.0, curved=False, ink=INK):
        p = bend(points, close=True) if curved else np.asarray(points, np.float32)
        self.fill(p, colour, alpha); self.line(np.vstack([p, p[:1]]), wide, ink)

    def done(self, size=1.0, flip=False):
        """Colour and cover at the size of a layer, and how far it reaches below its foot."""
        w, h = (max(int(round(n / K * size)), 1) for n in self.a.shape[::-1]); a = cv2.resize(self.a, (w, h), interpolation=cv2.INTER_AREA)
        rgb = cv2.resize(self.rgb * self.a[..., None], (w, h), interpolation=cv2.INTER_AREA) / np.maximum(a, 1e-4)[..., None]
        return (rgb[:, ::-1], a[:, ::-1], (self.a.shape[0] / self.k - self.up) * size) if flip else (rgb, a, (self.a.shape[0] / self.k - self.up) * size)

    def put(self, layer, x, y, size=1.0, flip=False): rgb, a, drop = self.done(size, flip); layer.lay(rgb, a, x, y + drop)


@lru_cache(maxsize=None)
def tiny(kind, seed):
    """A tree of a distant slope, ready to be set down."""
    rng = np.random.default_rng(seed); high = rng.uniform(5.6, 9.4); p = Pen(high * 0.7, high + 3, 2, seed); lean = rng.uniform(-0.8, 0.8); trunk = (0.24, 0.20, 0.18)
    if kind == "pine":
        p.line([(0, 0), (lean * 0.5, high * 0.5), (lean, high)], 0.75, trunk, 0.95, taper=0.5)
        for i in range(6): t = 0.30 + 0.125 * i; w = high * (0.33 - 0.045 * i) * rng.uniform(0.8, 1.2); p.line([(lean * t - w, high * t - 0.5), (lean * t, high * t + 0.7), (lean * t + w, high * t - 0.4)], 1.15, np.array((0.13, 0.27, 0.24)) * rng.uniform(0.8, 1.25), 0.92)
    elif kind == "bare":
        p.line([(0, 0), (lean, high * 0.55)], 0.8, trunk, 0.95)
        for i in range(6): a = rng.uniform(-0.9, 0.9); b = high * rng.uniform(0.3, 0.55); at = np.array((lean * 0.8, high * rng.uniform(0.35, 0.55))); p.line([at, at + np.array((np.sin(a), np.cos(a))) * b], 0.42, trunk, 0.9, taper=0.6)
    else:
        tone = np.array({"round": (0.20, 0.36, 0.28), "spring": (0.34, 0.48, 0.28), "autumn": (0.62, 0.36, 0.22), "blossom": (0.84, 0.56, 0.56), "jungle": (0.16, 0.38, 0.30)}[kind]); p.line([(0, 0), (lean * 0.6, high * 0.6)], 0.7, trunk, 0.95)
        for i in range(15): a, r = rng.uniform(0, 6.28), rng.random() ** 0.6; cx, cy = lean * 0.6 + np.cos(a) * r * high * 0.34, high * 0.70 + np.sin(a) * r * high * 0.27; k = high * 0.085 * rng.uniform(0.8, 1.4); p.fill([(cx + np.cos(t) * k * 1.4, cy + np.sin(t) * k) for t in np.linspace(0, 6.28, 9)[:-1]], np.clip(tone * rng.uniform(0.72, 1.18), 0, 1), 0.92)
    return p.done()


def set_down(s, x, y, kind, seed): rgb, a, drop = tiny(kind, seed % 9); s.lay(rgb, a, x, y + drop)


TILE, WALL, WOOD, RED, GOLD, JADE = (0.37, 0.43, 0.47), (0.97, 0.94, 0.86), (0.60, 0.44, 0.31), (0.74, 0.33, 0.24), (0.86, 0.67, 0.33), (0.35, 0.58, 0.49)
STRAW, STONE, LEAF, PINE = (0.80, 0.68, 0.43), (0.80, 0.79, 0.74), (0.52, 0.64, 0.38), (0.20, 0.37, 0.32)


def roof(p, y, half, high, colour, top=0.58, lift=1.4, lines=True):
    """A roof with raised corners on a line `y`, `half` as wide at its eaves."""
    ridge = half * top; edge = lambda s: bend([(s * ridge, y + high), (s * half * 0.78, y + high * 0.38), (s * half, y + lift * 0.5), (s * (half + 1.0), y + lift)])
    left, right = edge(-1), edge(1); p.fill(np.vstack([left, right[::-1]]), colour)
    if lines:
        for t in np.linspace(-0.86, 0.86, max(int(half / 1.5), 3)): p.line([(t * ridge, y + high), (t * half * 0.97, y + 0.6)], 0.34, alpha=0.55)
    p.line(left, 0.7); p.line(right, 0.7); p.line([(-half, y + lift * 0.4), (0, y - 0.2), (half, y + lift * 0.4)], 0.8, curved=True); p.line([(-ridge - 0.8, y + high + 0.5), (ridge + 0.8, y + high + 0.5)], 1.3)


def house(s, x, y, half=11, seed=0, tile=TILE, wall=WALL, floors=1, post=None, size=1.0):
    p = Pen(half + 6, 14 * floors + 16, seed=seed); base = 0
    for f in range(floors):
        h = half * (1 - 0.18 * f); w = h * 0.80; p.shape([(-w, base), (w, base), (w, base + 7), (-w, base + 7)], wall)
        if post is not None:
            for t in np.linspace(-1, 1, 5): p.line([(t * w * 0.94, base), (t * w * 0.94, base + 7)], 1.0, post)
        p.fill([(-1.6, base), (1.6, base), (1.6, base + 4.6), (-1.6, base + 4.6)], INK, 0.8)
        for t in (-0.62, 0.62): p.fill([(t * w - 1.3, base + 2.2), (t * w + 1.3, base + 2.2), (t * w + 1.3, base + 4.8), (t * w - 1.3, base + 4.8)], INK, 0.55)
        roof(p, base + 6.6, h * 1.10, 7.2 if f == floors - 1 else 4.4, tile); base += 10.6
    p.put(s, x, y, size)


def hut(s, x, y, half=9, seed=0, stilts=False, size=1.0):
    """Clay and straw, or wood on stilts."""
    p = Pen(half + 6, 34, seed=seed); b = 7 if stilts else 0; w = half * 0.74
    if stilts:
        for t in (-1, -0.33, 0.33, 1): p.line([(t * w, 0), (t * w, b)], 0.9, WOOD); p.line([(t * w + 0.3, 0), (t * w + 0.3, b)], 0.4)
        p.line([(-w - 2, b), (w + 2, b)], 1.1); p.line([(w, b), (w + 4.5, 0)], 0.6); p.line([(w - 1.5, b), (w + 3, 0)], 0.6)
    p.shape([(-w, b), (w, b), (w, b + 5.6), (-w, b + 5.6)], WOOD if stilts else (0.88, 0.79, 0.62)); p.fill([(-1.5, b), (1.5, b), (1.5, b + 4), (-1.5, b + 4)], INK, 0.75)
    top = 9.5 if stilts else 8; roofing = (0.50, 0.44, 0.36) if stilts else STRAW
    p.shape([(-half, b + 4.6), (-half * 0.42, b + 5 + top), (half * 0.42, b + 5 + top), (half, b + 4.6), (0, b + 5.4)], roofing, 0.7)
    for t in np.linspace(-0.85, 0.85, 9): p.line([(t * half * 0.42, b + 4.6 + top), (t * half * 0.94, b + 5.4)], 0.3, alpha=0.5)
    p.put(s, x, y, size)


def pagoda(s, x, y, floors=7, half=7.5, seed=0, tile=TILE, broken=False, size=1.0):
    p = Pen(half + 6, floors * 8.4 + 16, seed=seed); b = 0; p.shape([(-half, -1), (half, -1), (half, 1.4), (-half, 1.4)], STONE); b = 1.4
    for f in range(floors - (2 if broken else 0)):
        h = half * (1 - 0.62 * f / floors); w = h * 0.72; tall = 5.4 - 0.22 * f
        p.shape([(-w, b), (w, b), (w * 0.96, b + tall), (-w * 0.96, b + tall)], WALL); p.fill([(-0.9, b), (0.9, b), (0.9, b + tall * 0.62), (-0.9, b + tall * 0.62)], INK, 0.75); roof(p, b + tall - 0.3, h * 1.12, 2.5, tile, 0.62, 1.1, False); b += tall + 2.4
    if broken: p.line([(-2.4, b - 0.4), (-1.4, b + 3.4), (0.2, b + 0.8), (1.6, b + 2.6), (2.4, b - 0.4)], 0.8)
    else: p.line([(0, b), (0, b + 6.5)], 0.9); p.line([(-1.1, b + 1.8), (1.1, b + 1.8)], 0.8); p.line([(-0.8, b + 3.6), (0.8, b + 3.6)], 0.8)
    p.put(s, x, y, size)


def wall(s, x0, y0, x1, y1, seed=0, high=8.5, ruined=False, tint=(0.77, 0.75, 0.68)):
    """A city wall with its battlements."""
    reach = abs(x1 - x0) / 2 + 6; rise = (y0 - y1); p = Pen(reach, high + abs(rise) + 8, abs(rise) + 4, seed); n = int(abs(x1 - x0) / 3.2); rng = np.random.default_rng(seed)
    ground = lambda t: (-(x1 - x0) / 2 + (x1 - x0) * t, rise * (t - 0.5)); top = []; gone = noise((1, n * 2 + 4), 9, seed + 3, 3)[0]
    for i in range(n * 2 + 1):
        t = i / (n * 2); gx, gy = ground(t); h = high * (1 - (smooth(0.46, 0.66, gone[i]) * 0.9 if ruined else 0)); step = 1.7 if i % 2 == 0 and not (ruined and h < high * 0.9) else 0
        top += [(gx - (x1 - x0) / (n * 4), gy + h + step), (gx + (x1 - x0) / (n * 4), gy + h + step)]
    a, b = ground(0), ground(1); p.shape(top + [(b[0], b[1]), (a[0], a[1])], tint, 0.6)
    for k in (0.3, 0.58):
        for t in np.arange(0.03, 0.97, 0.05): 
            q = ground(t); 
            if rng.random() < 0.6: p.line([(q[0], q[1] + high * k * (0.6 if ruined else 1)), (q[0] + 3.4, q[1] + high * k * (0.6 if ruined else 1))], 0.3, alpha=0.45)
    p.put(s, (x0 + x1) / 2, (y0 + y1) / 2)


def gate(s, x, y, seed=0, size=1.0, tile=TILE, ruined=False):
    """A tower over the gate of a wall."""
    p = Pen(26, 52, seed=seed); p.shape([(-18, 0), (18, 0), (16.6, 15), (-16.6, 15)], (0.77, 0.75, 0.68), 0.8); arch = bend([(-4.6, 0), (-4.6, 5.6), (0, 10), (4.6, 5.6), (4.6, 0)]); p.shape(arch, (0.22, 0.20, 0.20), 0.7)
    for i in range(9): p.shape([(-17 + i * 4, 15), (-14.8 + i * 4, 15), (-14.8 + i * 4, 17), (-17 + i * 4, 17)], (0.77, 0.75, 0.68), 0.45)
    if not ruined:
        p.shape([(-11, 17), (11, 17), (11, 23.5), (-11, 23.5)], WALL)
        for t in np.linspace(-1, 1, 6): p.line([(t * 10.4, 17), (t * 10.4, 23.5)], 1.1, RED)
        roof(p, 23, 16, 4.6, tile, 0.62, 2.0); p.shape([(-8, 27.4), (8, 27.4), (8, 32), (-8, 32)], WALL)
        for t in np.linspace(-1, 1, 5): p.line([(t * 7.4, 27.4), (t * 7.4, 32)], 0.9, RED)
        roof(p, 31.6, 12.5, 7.4, tile, 0.56, 2.0)
    p.put(s, x, y, size)


def hall(s, x, y, half=20, seed=0, tile=GOLD, size=1.0):
    """A palace on its terrace."""
    p = Pen(half + 8, 40, seed=seed)
    for i, k in enumerate((1.12, 1.0)): p.shape([(-half * k, i * 2.6), (half * k, i * 2.6), (half * k, i * 2.6 + 2.6), (-half * k, i * 2.6 + 2.6)], WALL, 0.5)
    for t in np.linspace(-0.2, 0.2, 3): p.line([(t * 8, 0), (t * 8, 5.2)], 0.4, alpha=0.7)
    w = half * 0.84; p.shape([(-w, 5.2), (w, 5.2), (w, 12.4), (-w, 12.4)], (0.60, 0.30, 0.24))
    for t in np.linspace(-1, 1, 8): p.line([(t * w * 0.97, 5.2), (t * w * 0.97, 12.4)], 1.3, RED); p.line([(t * w * 0.97 + 0.7, 5.2), (t * w * 0.97 + 0.7, 12.4)], 0.3)
    roof(p, 12, half * 1.06, 5, tile, 0.74, 2.2); p.shape([(-half * 0.66, 16.6), (half * 0.66, 16.6), (half * 0.66, 19.4), (-half * 0.66, 19.4)], (0.60, 0.30, 0.24), 0.5); roof(p, 19, half * 0.86, 8, tile, 0.60, 2.4)
    p.put(s, x, y, size)


def bridge(s, x, y, half=17, seed=0, size=1.0):
    p = Pen(half + 5, half * 0.62 + 8, seed=seed); r = half * 0.50; up = bend([(-half, 0), (-half * 0.5, r * 0.72), (0, r), (half * 0.5, r * 0.72), (half, 0)]); under = bend([(half * 0.44, 0), (half * 0.30, r * 0.44), (0, r * 0.66), (-half * 0.30, r * 0.44), (-half * 0.44, 0)])
    p.shape(np.vstack([up, under]), STONE, 0.6); rail = up + np.array([0, 2.6]); p.line(rail, 0.6)
    for q in up[::3]: p.line([q, q + np.array([0, 2.8])], 0.5)
    p.put(s, x, y, size)


def boat(s, x, y, seed=0, size=1.0, sail=False, flip=False):
    p = Pen(20, 34, 4, seed); p.shape(np.vstack([bend([(-14, 3.4), (-6, 0), (5, -0.4), (13, 4.6)]), bend([(13, 4.6), (5, 2.6), (-6, 2.4), (-14, 3.4)])]), WOOD, 0.6)
    p.shape(np.vstack([bend([(-7, 2.4), (-6, 6.6), (-1, 8), (4, 6.6), (5, 2.4)]), [(5, 2.4)]]), STRAW, 0.6)
    for t in (-4, -1, 2): p.line([(t, 2.5), (t + 0.3, 7.4)], 0.3, alpha=0.6)
    if sail: p.line([(8, 3), (8, 29)], 0.7); p.shape(np.vstack([bend([(8, 28), (15, 24), (16, 14), (8.4, 9)]), [(8, 28)]]), (0.90, 0.84, 0.70), 0.5); [p.line([(8, h), (15, h - 1.4)], 0.35, alpha=0.7) for h in (13, 17, 21, 25)]
    else: p.line([(9, 4), (15, 18)], 0.5)
    for i, w in enumerate((15, 10)): p.line([(-w, -1.6 - i * 1.3), (w * 0.8, -1.8 - i * 1.3)], 0.35, (0.35, 0.50, 0.56), 0.6)
    p.put(s, x, y, size, flip)


def pine(s, x, y, high=20, seed=0, flip=False):
    rng = np.random.default_rng(seed); p = Pen(high * 0.75, high + 6, seed=seed); lean = rng.uniform(-0.16, 0.16) * high; p.line([(0, 0), (lean * 0.3, high * 0.4), (lean, high * 0.94)], high * 0.075, (0.34, 0.27, 0.22), 1, True, 0.5)
    for i in range(5):
        t = 0.36 + 0.15 * i; side = 1 if i % 2 else -1; w = high * (0.36 - 0.055 * i); cx, cy = lean * t + side * w * 0.42, high * t; p.line([(lean * t, cy - 1), (cx, cy)], 0.6, (0.34, 0.27, 0.22))
        q = bend([(cx - w * 0.62, cy), (cx - w * 0.2, cy + high * 0.085), (cx + w * 0.3, cy + high * 0.07), (cx + w * 0.62, cy), (cx, cy - high * 0.035)], close=True); p.fill(q, PINE if i % 2 else (0.27, 0.46, 0.38)); p.line(q, 0.35, alpha=0.65)
        for k in np.linspace(-0.5, 0.5, 6): p.line([(cx + k * w, cy + 0.2), (cx + k * w * 1.1, cy + high * 0.075)], 0.3, alpha=0.5)
    p.put(s, x, y, 1, flip)


def tree(s, x, y, high=16, seed=0, colour=LEAF):
    """A crown of many small dabs."""
    rng = np.random.default_rng(seed); p = Pen(high * 0.7, high * 1.2 + 4, seed=seed); p.line([(0, 0), (high * 0.03, high * 0.5)], high * 0.07, (0.36, 0.29, 0.23), 1, taper=0.3); p.line([(0, high * 0.32), (high * 0.18, high * 0.56)], 0.6, (0.36, 0.29, 0.23))
    for i in range(46):
        a, r = rng.uniform(0, 6.28), rng.random() ** 0.6; cx, cy = np.cos(a) * r * high * 0.40, high * 0.72 + np.sin(a) * r * high * 0.32; k = high * 0.055 * rng.uniform(0.8, 1.5); shade = 0.72 + 0.42 * rng.random() - 0.10 * (cy < high * 0.66)
        p.fill([(cx + np.cos(t) * k * 1.5, cy + np.sin(t) * k) for t in np.linspace(0, 6.28, 9)[:-1]], np.clip(np.array(colour) * shade, 0, 1), 0.92)
    for i in range(16): a = rng.uniform(0, 6.28); cx, cy = np.cos(a) * high * 0.42, high * 0.72 + np.sin(a) * high * 0.33; p.line([(cx, cy), (cx + 1.2, cy + 0.4)], 0.5, alpha=0.7)
    p.put(s, x, y)


def willow(s, x, y, high=20, seed=0, flip=False):
    rng = np.random.default_rng(seed); p = Pen(high * 0.8, high + 6, seed=seed); p.line([(0, 0), (-high * 0.05, high * 0.36), (high * 0.10, high * 0.72)], high * 0.085, (0.36, 0.29, 0.23), 1, True, 0.4)
    for i in range(30):
        a = rng.uniform(-1.05, 1.05); hx, hy = high * 0.10 + np.sin(a) * high * 0.36, high * 0.66 + np.cos(a) * high * 0.27; drop = high * rng.uniform(0.26, 0.55); p.line([(hx * 0.8, hy), (hx * 1.12, hy - drop * 0.4), (hx * 1.16 + rng.uniform(-1, 1), hy - drop)], 0.55, np.clip(np.array((0.50, 0.63, 0.34)) * rng.uniform(0.75, 1.12), 0, 1), 0.9, True, 0.4)
    p.put(s, x, y, 1, flip)


def bamboo(s, x, y, wide=26, high=26, seed=0):
    rng = np.random.default_rng(seed); p = Pen(wide / 2 + 10, high + 8, seed=seed)
    for i in range(int(wide / 2.0)):
        bx = rng.uniform(-wide / 2, wide / 2); h = high * rng.uniform(0.62, 1.0); lean = rng.uniform(-0.12, 0.16) * h; green = np.clip(np.array((0.42, 0.58, 0.36)) * rng.uniform(0.72, 1.12), 0, 1); p.line([(bx, 0), (bx + lean * 0.3, h * 0.55), (bx + lean, h)], 0.62, green, 1, True, 0.5)
        for j in range(9): t = rng.uniform(0.42, 1.0); lx, ly = bx + lean * t * t, h * t; d = rng.choice([-1, 1]); p.line([(lx, ly), (lx + d * rng.uniform(2.4, 4.4), ly - rng.uniform(0.6, 2.2))], 0.9, green * 0.86, 0.95, taper=0.9)
    p.put(s, x, y)


def bare(s, x, y, high=20, seed=0, flip=False):
    """A tree without leaves."""
    rng = np.random.default_rng(seed); p = Pen(high * 0.7, high * 1.2, seed=seed)
    def grow(at, angle, long, wide, n):
        to = at + np.array([np.sin(angle), np.cos(angle)]) * long; p.line([at, (at + to) / 2 + rng.normal(0, long * 0.06, 2), to], wide, (0.27, 0.22, 0.20), 0.95, True, 0.35)
        if n:
            for _ in range(2 + (rng.random() < 0.4)): grow(to, angle + rng.uniform(-0.75, 0.75), long * rng.uniform(0.60, 0.78), wide * 0.62, n - 1)
    grow(np.array([0.0, 0.0]), rng.uniform(-0.12, 0.12), high * 0.34, high * 0.085, 4); p.put(s, x, y, 1, flip)


def reeds(s, x, y, wide=30, high=12, seed=0):
    rng = np.random.default_rng(seed); p = Pen(wide / 2 + 8, high + 6, seed=seed)
    for i in range(int(wide * 1.1)):
        bx = rng.normal(0, wide * 0.24); h = high * rng.uniform(0.5, 1.0); lean = rng.uniform(0.0, 0.42) * h; p.line([(bx, 0), (bx + lean * 0.3, h * 0.6), (bx + lean, h)], 0.42, np.clip(np.array((0.56, 0.58, 0.36)) * rng.uniform(0.7, 1.1), 0, 1), 0.95, True, 0.5)
        if rng.random() < 0.35: p.line([(bx + lean, h), (bx + lean * 1.3 + 0.6, h + 1.8)], 1.1, (0.70, 0.58, 0.42), 0.95, taper=0.5)
    p.put(s, x, y)


def lotus(s, x, y, wide=40, seed=0):
    rng = np.random.default_rng(seed); p = Pen(wide / 2 + 6, 12, 8, seed)
    for i in range(int(wide / 3.2)):
        cx, cy = rng.uniform(-wide / 2, wide / 2), rng.uniform(-5, 4); r = rng.uniform(1.8, 3.4); p.shape([(cx + np.cos(t) * r * 1.6, cy + np.sin(t) * r * 0.62) for t in np.linspace(0.4, 5.9, 12)] + [(cx, cy)], np.clip(np.array((0.44, 0.60, 0.46)) * rng.uniform(0.8, 1.1), 0, 1), 0.35)
        if rng.random() < 0.22: p.line([(cx, cy), (cx + 0.4, cy + 4.4)], 0.4); p.fill(bend([(cx - 1, cy + 5), (cx + 0.4, cy + 7.4), (cx + 1.8, cy + 5), (cx + 0.4, cy + 4.2)], close=True), (0.88, 0.60, 0.60))
    p.put(s, x, y)


def scales(s, x, y, wide, high, seed=0, r=9.0, colour=(0.30, 0.34, 0.56)):
    """A sea of waves like the scales of a serpent, right across the picture."""
    p = Pen(wide / 2 + r * 2, high + r * 3, 4, seed); rng = np.random.default_rng(seed); step = r * 0.52; swell = noise((1, int(wide / r) + 8), 7, seed + 1, 3)[0]
    for j in range(int(high / step) + 3, -1, -1):
        for i in range(int(-wide / r / 2), int(wide / r / 2) + 1):
            cx, yy = i * r * 2 + (r if j % 2 else 0) + rng.normal(0, 0.3), j * step; top = high * (0.45 + 0.9 * swell[int(np.clip(cx / r / 2 + wide / r / 4, 0, len(swell) - 1))]); fade = 1 - smooth(top * 0.55, top, yy)
            if abs(cx) > wide / 2 or fade < 0.05: continue
            for k, w in ((1.0, 0.66), (0.70, 0.42), (0.42, 0.36)):
                arc = [(cx + np.cos(t) * r * k, yy + np.sin(t) * r * k * 0.86) for t in np.linspace(0.0, 3.1416, 14)]
                if k == 1.0: p.fill(arc, np.array((0.78, 0.80, 0.89)) - 0.12 * rng.random(), 0.92 * fade)
                p.line(arc, w, colour, 0.85 * fade, shake=0.1)
    p.put(s, x, y)


def cloud(s, x, y, wide, seed=0, colour=(1.0, 0.995, 0.98), ink=(0.40, 0.46, 0.50)):
    """A drifting band of cloud with a few curls at its head, as on old silk."""
    rng = np.random.default_rng(seed); p = Pen(wide * 0.68, wide * 0.22 + 8, 9, seed); r = wide * 0.062 + 1.6
    def band(cx, cy, half, thick):
        up = bend([(cx - half, cy), (cx - half * 0.62, cy + thick * 0.9), (cx, cy + thick), (cx + half * 0.60, cy + thick * 0.8), (cx + half, cy)]); low = bend([(cx - half, cy), (cx - half * 0.5, cy - thick * 0.55), (cx + half * 0.4, cy - thick * 0.6), (cx + half, cy)])
        p.fill(np.vstack([up, low[::-1]]), colour, 0.95, 0.4); n = len(low); p.line(low[int(n * 0.06):int(n * 0.94)], 0.5, ink, 0.75, taper=0.5); p.line(up[:int(len(up) * 0.26)], 0.44, ink, 0.6)
    def curl(cx, cy, r, side):
        ring = [(cx + side * np.cos(t) * r, cy + np.sin(t) * r) for t in np.linspace(0, 6.283, 22)]; p.fill(ring, colour, 0.97); q = np.linspace(-0.7, 7.6, 40); k = np.interp(q, [-0.7, 2.6, 7.6], [1.0, 0.98, 0.26]); p.line([(cx + side * np.cos(t) * r * j, cy + np.sin(t) * r * j) for t, j in zip(q, k)], 0.52, ink, 0.85)
    band(rng.uniform(-0.1, 0.1) * wide, r * 1.5, wide * 0.34, r * 0.8)
    for k, lift, size in ((-0.20, 1.55, 0.86), (0.02, 1.95, 1.12), (0.21, 1.45, 0.78)): curl(k * wide + rng.uniform(-2, 2), r * lift, r * size, 1 if k > 0 else -1)
    band(0, 0, wide * 0.62, r * 1.05); band(rng.choice([-1, 1]) * wide * 0.20, -r * 0.95, wide * 0.36, r * 0.5)
    for k in (-0.40, 0.42): curl(k * wide, r * 0.62, r * 0.66, 1 if k > 0 else -1)
    p.put(s, x, y)


def haze(s, x, y, wide, high, seed=0, colour=(1.0, 1.0, 1.0), much=0.9):
    """Mist, smoke or a storm cloud: a wash without an edge, `high` around the height y."""
    h, w = int(high * 1.6 * S), int(wide * 1.3 * S); u, v = np.linspace(-1.3, 1.3, w, dtype=np.float32)[None], np.linspace(-1.6, 1.6, h, dtype=np.float32)[:, None]; puff = noise((h, w), high * 0.9 * S, seed, 5, stretch=0.6)
    s.lay(np.broadcast_to(np.float32(colour), (h, w, 3)), smooth(0.36, 0.72, puff + 0.34 - 0.46 * (u * u + v * v)) * much * np.clip(1.25 - np.hypot(u / 1.3, v / 1.6), 0, 1) ** 0.5, x, y + high * 0.8)


def fall(s, x, y, high, seed=0, wide=5.0):
    """A waterfall down to (x, y)."""
    p = Pen(wide + 8, high + 4, 8, seed); rng = np.random.default_rng(seed); mid = bend([(0.6, high), (-0.8, high * 0.62), (0.8, high * 0.3), (0, 0)]); w = np.linspace(0.42, 1.0, len(mid)) * wide * 0.5; band = np.vstack([mid + np.stack([w, w * 0], 1), (mid - np.stack([w, w * 0], 1))[::-1]]); p.fill(band, (0.97, 0.98, 0.97)); 
    for t in (-0.98, -0.45, 0.1, 0.5, 0.98): p.line(mid + np.stack([w * t, w * 0], 1), 0.5 if abs(t) > 0.9 else 0.34, (0.28, 0.46, 0.55), 0.85)
    for i in range(7): c = rng.uniform(-wide, wide); p.fill([(c + np.cos(t) * 3.2, np.sin(t) * 1.7 - 0.5) for t in np.linspace(0, 6.28, 10)], (0.97, 0.97, 0.94), 0.75, 0.5)
    p.put(s, x, y)


def stairs(s, points, seed=0, wide=7.0):
    """A long flight of steps through the points, the lowest first."""
    q = np.asarray(points, np.float32); mid = q.mean(0); r = np.abs(q - mid).max(0) + 10; p = Pen(r[0], r[1], r[1], seed); way = bend([(a - mid[0], mid[1] - b) for a, b in q], 2.1); n = len(way); w = np.linspace(1.0, 0.45, n) * wide * 0.5
    p.fill(np.vstack([way + np.stack([w, w * 0], 1), (way - np.stack([w, w * 0], 1))[::-1]]), (0.90, 0.88, 0.82))
    for (cx, cy), k in zip(way, w): p.line([(cx - k, cy), (cx + k, cy)], 0.42, alpha=0.75)
    for side in (-1, 1): p.line(way + np.stack([w * side, w * 0], 1), 0.6)
    p.put(s, mid[0], mid[1])


def moongate(s, x, y, r=11, seed=0, glow=(0.98, 0.94, 0.80), stone=STONE):
    """A round gate of stone with light in it."""
    p = Pen(r * 2.2, r * 2.7, seed=seed); ring = lambda k: [(np.cos(t) * r * k, r * 1.02 + np.sin(t) * r * k) for t in np.linspace(0, 6.283, 40)[:-1]]
    p.shape([(-r * 1.7, 0), (r * 1.7, 0), (r * 1.5, 2.6), (-r * 1.5, 2.6)], stone); p.shape(ring(1.24), stone, 0.8); p.shape(ring(0.92), glow, 0.7)
    for t in np.linspace(0, 6.283, 17)[:-1]: p.line([(np.cos(t) * r * 0.94, r * 1.02 + np.sin(t) * r * 0.94), (np.cos(t) * r * 1.22, r * 1.02 + np.sin(t) * r * 1.22)], 0.4, alpha=0.7)
    p.put(s, x, y)


def drum(s, x, y, r=17, seed=0):
    """A round platform with standing stones and a great drum."""
    p = Pen(r + 9, 30, r * 0.5 + 4, seed); disc = lambda k, h: [(np.cos(t) * r * k, h + np.sin(t) * r * k * 0.36) for t in np.linspace(0, 6.283, 40)[:-1]]
    p.shape(disc(1.0, 0), (0.66, 0.66, 0.64), 0.7); p.shape(disc(1.0, 3), STONE, 0.7); p.shape(disc(0.66, 3), (0.70, 0.76, 0.74), 0.4); p.shape(disc(0.34, 3), (0.84, 0.72, 0.50), 0.4)
    for t in (0.35, 1.05, 2.1, 2.8): cx, cy = np.cos(t) * r * 0.9, 3 + np.sin(t) * r * 0.32; p.shape([(cx - 1.3, cy), (cx + 1.3, cy), (cx + 0.9, cy + 11), (cx - 0.9, cy + 11)], (0.62, 0.64, 0.64), 0.5)
    p.shape([(np.cos(t) * 5, 11 + np.sin(t) * 5) for t in np.linspace(0, 6.283, 24)[:-1]], RED, 0.7); p.shape([(np.cos(t) * 3.8, 11 + np.sin(t) * 3.8) for t in np.linspace(0, 6.283, 24)[:-1]], (0.93, 0.87, 0.74), 0.5); p.line([(-3.6, 6.6), (-5, 3)], 0.9); p.line([(3.6, 6.6), (5, 3)], 0.9)
    p.put(s, x, y)


def columns(s, x, y, seed=0, count=5, gap=9.0):
    """What is left of a hall: columns, whole and broken."""
    rng = np.random.default_rng(seed); p = Pen(count * gap / 2 + 8, 32, 6, seed)
    for i in range(count):
        cx = (i - (count - 1) / 2) * gap + rng.uniform(-1.4, 1.4); h = rng.uniform(7, 24); lean = rng.uniform(-0.07, 0.07) * h; p.shape([(cx - 1.6, -1), (cx + 1.6, -1), (cx + 1.4 + lean, h), (cx + lean, h + rng.uniform(-1.4, 1.6)), (cx - 1.4 + lean, h - 0.6)], (0.84, 0.82, 0.76), 0.6); p.line([(cx + 0.5, 0), (cx + 0.5 + lean, h * 0.9)], 0.35, alpha=0.5); p.shape([(cx - 2.6, -2), (cx + 2.6, -2), (cx + 2.6, 0), (cx - 2.6, 0)], (0.78, 0.76, 0.70), 0.45)
    p.put(s, x, y)


def disc(s, x, y, r, colour=(1.0, 1.0, 1.0), halo=(0.55, 0.68, 0.78), seed=0):
    """Moon or sun, left white by the wash around it."""
    p = Pen(r * 2.6, r * 2.6, r * 2.6, seed); ring = lambda k: [(np.cos(t) * r * k, np.sin(t) * r * k) for t in np.linspace(0, 6.283, 50)[:-1]]; p.fill(ring(1.6), halo, 0.50, r * 0.34); p.fill(ring(1.0), colour); p.line(ring(1.0) + ring(1.0)[:1], 0.5, (0.45, 0.52, 0.58), 0.7); p.put(s, x, y + r * 2.6 - r * 2.6)


def fields(s, x, y, wide=70, rows=6, seed=0, colour=(0.62, 0.70, 0.42)):
    """Terraces, one above the other."""
    p = Pen(wide / 2 + 6, rows * 5 + 6, 6, seed); rng = np.random.default_rng(seed)
    for i in range(rows - 1, -1, -1):
        w = wide / 2 * (1 - 0.09 * i); h = i * 4.2; top = bend([(-w, h), (-w * 0.4, h + 3.4), (w * 0.3, h + 2.8), (w, h + 0.4)]); p.fill(np.vstack([top, [(w * 0.92, h - 4), (0, h - 3.2), (-w * 0.92, h - 4)]]), np.clip(np.array(colour if i % 2 else (0.80, 0.74, 0.48)) * rng.uniform(0.92, 1.08), 0, 1), 0.94); p.line(top, 0.6)
        for t in np.linspace(-0.85, 0.85, int(wide / 4)): p.line([(t * w, h + 1.6 - 1.4 * abs(t)), (t * w + 0.3, h + 0.2 - 1.4 * abs(t))], 0.35, (0.36, 0.46, 0.28), 0.8)
    p.put(s, x, y)


def planks(s, points, seed=0):
    """A road of planks hung on a cliff."""
    q = np.asarray(points, np.float32); mid = q.mean(0); r = np.abs(q - mid).max(0) + 12; p = Pen(r[0], r[1], r[1], seed); way = bend([(a - mid[0], mid[1] - b) for a, b in q], 3.0); p.fill(np.vstack([way, (way - np.array([0, 2.0]))[::-1]]), WOOD); p.line(way, 0.7); p.line(way - np.array([0, 2.0]), 0.6); p.line(way + np.array([0, 4.2]), 0.5)
    for i, c in enumerate(way): p.line([c, c + np.array([0, 4.4])], 0.5); (p.line([c - np.array([0, 2]), c - np.array([1.6, 8])], 0.6) if i % 2 else None)
    p.put(s, mid[0], mid[1])


def bolt(s, x, y, high=60, seed=0):
    rng = np.random.default_rng(seed); p = Pen(high * 0.5, high + 4, seed=seed); at = [(0, high)]
    for i in range(1, 8): at.append((at[-1][0] + rng.uniform(-6, 7), high * (1 - i / 7)))
    a = np.array(at[3]); fork = [a, a + (7, -8), a + (6, -15), a + (12, -24)]
    for way, k in ((at, 1.0), (fork, 0.6)): p.line(way, 5.0 * k, (0.60, 0.52, 0.78), 0.45, taper=0.6); p.line(way, 2.4 * k, (1.0, 1.0, 1.0), 1.0, taper=0.7)
    p.put(s, x, y)


def sand(s, x, y, wide, seed=0, colour=(0.93, 0.85, 0.66)):
    """The edge of flat land in the water: a pale tongue of sand, and broken lines along it."""
    rng = np.random.default_rng(seed); high = wide * 0.034 + 3; p = Pen(wide / 2 + 10, high + 6, high + 8, seed); q = np.linspace(-1, 1, 13); low = lambda k, m: np.stack([q * wide / 2 * m, -high * k * np.maximum(1 - np.abs(q) ** 2.2, 0) ** 0.75 * (1 + rng.normal(0, 0.20, len(q)))], 1)
    p.fill(np.vstack([bend(low(-1.1, 0.94)), bend(low(0.72, 1.0))[::-1]]), colour, 0.72, 2.0)
    for k, m, wide_, alpha, many in ((0.80, 1.0, 0.66, 0.74, 7), (1.25, 1.03, 0.42, 0.40, 4), (1.75, 0.94, 0.36, 0.24, 3)):
        b = bend(low(k, m)); n = len(b)
        for i in range(many): i0 = int((i + rng.uniform(0, 0.4)) / many * n); p.line(b[i0:min(i0 + int(n / many * rng.uniform(0.6, 1.1)) + 3, n)], wide_, INK, alpha)
    p.put(s, x, y)


def rock(s, x, y, wide=26, high=16, seed=0, colour=(0.58, 0.62, 0.64)):
    """A boulder at the water's edge."""
    rng = np.random.default_rng(seed); p = Pen(wide * 0.6, high + 4, 4, seed); n = 9; line = [(np.cos(t) * wide / 2 * rng.uniform(0.86, 1.08), max(np.sin(t), -0.06) * high * rng.uniform(0.84, 1.08)) for t in np.linspace(0, np.pi, n)]
    p.fill(line, colour); p.fill([(a * 0.9 - wide * 0.05, b * 0.55) for a, b in line], np.array(colour) * 0.72, 0.55, 1.2); p.line(line, 0.75)
    for i in range(3): k = rng.integers(2, n - 2); a, b = line[k]; p.line([(a, b), (a * 0.7 + rng.uniform(-2, 2), b * 0.55), (a * 0.62, b * 0.2)], 0.45, alpha=0.75, taper=0.6)
    p.put(s, x, y)


def birds(s, x, y, count=7, seed=0, colour=INK):
    """Wild geese on their way."""
    rng = np.random.default_rng(seed); p = Pen(count * 6 + 8, 40, 20, seed)
    for i in range(count): k = i - count // 2; cx, cy, w = k * 7.0 + rng.uniform(-1.6, 1.6), 10 - abs(k) * 3.4 + rng.uniform(-1.6, 1.6), rng.uniform(2.6, 3.6); p.line([(cx - w, cy + 1.5), (cx - w * 0.4, cy + 1.9), (cx, cy)], 0.55, colour, 0.8, True); p.line([(cx, cy), (cx + w * 0.4, cy + 1.7), (cx + w, cy + 1.1)], 0.55, colour, 0.8, True)
    p.put(s, x, y)
