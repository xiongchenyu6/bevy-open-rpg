"""Hills, water and distance the way the old blue and green scrolls have them. Everything is measured in units of the
atlas; a layer holds S pixels for each of them. White is no paint."""
import cv2
import numpy as np

S = 2.0    # pixels for a unit
T = 0.40   # how much of its depth the ground shows
INK = np.array([0.13, 0.13, 0.15], np.float32)

# colours of a hill from its foot to its crown
RAMPS = {
    "green": [(0.0, (0.90, 0.82, 0.62)), (0.30, (0.84, 0.76, 0.54)), (0.55, (0.62, 0.74, 0.55)), (0.80, (0.36, 0.62, 0.50)), (1.0, (0.22, 0.50, 0.44))],
    "blue": [(0.0, (0.90, 0.82, 0.62)), (0.25, (0.83, 0.76, 0.56)), (0.45, (0.58, 0.73, 0.60)), (0.68, (0.29, 0.57, 0.60)), (1.0, (0.15, 0.38, 0.58))],
    "teal": [(0.0, (0.86, 0.84, 0.70)), (0.25, (0.70, 0.78, 0.64)), (0.50, (0.42, 0.66, 0.60)), (0.75, (0.20, 0.50, 0.52)), (1.0, (0.10, 0.32, 0.42))],
    "gold": [(0.0, (0.94, 0.86, 0.64)), (0.35, (0.88, 0.76, 0.48)), (0.65, (0.72, 0.68, 0.42)), (0.85, (0.46, 0.56, 0.40)), (1.0, (0.30, 0.44, 0.38))],
    "earth": [(0.0, (0.93, 0.87, 0.72)), (0.40, (0.87, 0.78, 0.58)), (0.75, (0.78, 0.66, 0.47)), (1.0, (0.62, 0.52, 0.40))],
    "ash": [(0.0, (0.90, 0.85, 0.72)), (0.40, (0.78, 0.74, 0.62)), (0.75, (0.58, 0.58, 0.52)), (1.0, (0.40, 0.42, 0.42))],
    "rock": [(0.0, (0.88, 0.87, 0.82)), (0.40, (0.70, 0.75, 0.76)), (0.75, (0.45, 0.55, 0.63)), (1.0, (0.25, 0.34, 0.48))],
    "snow": [(0.0, (0.66, 0.72, 0.76)), (0.35, (0.80, 0.85, 0.86)), (0.70, (0.94, 0.96, 0.96)), (1.0, (0.99, 0.99, 0.98))],
    "night": [(0.0, (0.84, 0.82, 0.86)), (0.35, (0.62, 0.62, 0.76)), (0.70, (0.36, 0.38, 0.60)), (1.0, (0.20, 0.21, 0.42))],
    "plum": [(0.0, (0.88, 0.82, 0.84)), (0.35, (0.72, 0.60, 0.70)), (0.70, (0.48, 0.36, 0.54)), (1.0, (0.29, 0.20, 0.40))],
}


def smooth(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1); return t * t * (3 - 2 * t)


def noise(shape, cell, seed, octaves=4, ridged=False, stretch=1.0):
    """Between 0 and 1, `cell` pixels wide at its largest and `stretch` times as high."""
    rng = np.random.default_rng(seed); out = np.zeros(shape, np.float32); total = 0
    for o in range(octaves):
        c = max(cell / 2 ** o, 1.0); k = 0.5 ** o
        grid = rng.random((int(shape[0] / (c * stretch)) + 5, int(shape[1] / c) + 5), np.float32)
        big = cv2.resize(grid, (int(grid.shape[1] * c), int(grid.shape[0] * c * stretch) + 1), interpolation=cv2.INTER_CUBIC)[:shape[0], :shape[1]]
        out += (1 - np.abs(2 * big - 1) if ridged else big) * k; total += k
    return out / total


class Layer:
    """Paint on nothing."""
    def __init__(self, wide, high):
        shape = (int(high * S), int(wide * S)); self.rgb = np.zeros((*shape, 3), np.float32); self.a = np.zeros(shape, np.float32)

    def cover(self, rgb, a, at=np.s_[:, :]):
        a = a[..., None]; self.rgb[at] = self.rgb[at] * (1 - a) + np.asarray(rgb, np.float32) * a; self.a[at] = self.a[at] * (1 - a[..., 0]) + a[..., 0]

    def lay(self, rgb, a, x, y, line=None):
        """A piece with the middle of its foot at (x, y)."""
        h, w = a.shape; X, Y = int(round(x * S - w / 2)), int(round(y * S - h)); H, W = self.a.shape
        x0, x1, y0, y1 = max(X, 0), min(X + w, W), max(Y, 0), min(Y + h, H)
        if x0 >= x1 or y0 >= y1: return
        cut, at = np.s_[y0 - Y:y1 - Y, x0 - X:x1 - X], np.s_[y0:y1, x0:x1]; self.cover(rgb[cut], a[cut], at)
        if line is not None: self.cover(INK, line[cut], at)

    def on(self, below):
        """This layer over a picture."""
        return below * (1 - self.a[..., None]) + self.rgb


# ---------------------------------------------------------------- a hill: a relief, looked at from above at a slant

def view(height, h):
    """For every pixel the row of the ground that is seen there, or -1. The nearest row stands at the bottom."""
    d, w = height.shape; y = h - 1 - np.arange(d, dtype=np.float32)[:, None] * T - height
    upper = np.minimum.accumulate(y, axis=0); rows = np.arange(h, dtype=np.float32); seen = np.full((h, w), -1, np.int32)
    for x in range(w):
        i = np.searchsorted(-upper[:, x], -rows, side="left"); seen[:, x] = np.where(i < d, i, -1)
    return seen


def flow(dx, dy, src, steps):
    """Smears `src` along the direction of the slope."""
    h, w = src.shape; yy, xx = np.mgrid[0:h, 0:w].astype(np.float32); out = src.copy()
    for sign in (1, -1):
        px, py = xx.copy(), yy.copy()
        for _ in range(steps):
            vx = cv2.remap(dx, px, py, cv2.INTER_NEAREST); vy = cv2.remap(dy, px, py, cv2.INTER_NEAREST); px += sign * vx; py += sign * vy
            out += cv2.remap(src, px, py, cv2.INTER_LINEAR, borderMode=cv2.BORDER_REFLECT)
    return out / (2 * steps + 1)


def mound(wide, high, seed, steep=0.4, hue="green"):
    """One hump of `wide` by about `high` units: its colour, how much of it there is, and the ink on it."""
    w, d = max(int(wide * S * 1.24), 8), max(int(wide * S * 0.72), 6); h = int(high * S * 1.30 + d * T); cell = wide * S
    u = (np.arange(w, dtype=np.float32)[None] / w - 0.5) * 2.48; v = (np.arange(d, dtype=np.float32)[:, None] / d - 0.5) * 2.2
    far = np.hypot(u + (noise((d, w), cell * 0.7, seed + 1, 3) - 0.5) * 0.62, v + (noise((d, w), cell * 0.7, seed + 2, 3) - 0.5) * 0.7)
    body = np.clip(1 - far, 0, 1); body = smooth(0, 1, body) ** (1.05 - 0.55 * steep) if steep < 1 else smooth(0, 0.46, body)
    rib = noise((d, w), cell * 0.30, seed + 3, 4, True, 2.2); fine = noise((d, w), cell * 0.10, seed + 4, 3, True, 1.8)
    height = (high * S * body * (0.88 + 0.40 * (rib - 0.5) + 0.13 * (fine - 0.5))).astype(np.float32)
    seen = view(height, h); ok = seen >= 0; row = np.where(ok, seen, 0); cols = np.broadcast_to(np.arange(w), seen.shape)
    soft = cv2.GaussianBlur(height, (0, 0), 1.2 * S); a, b = np.gradient(soft, axis=1)[row, cols], np.gradient(soft, axis=0)[row, cols]
    t = np.where(ok, height[row, cols], 0) / height.max()
    dx, dy = -a, T * b + a * a + b * b + 0.12; n = np.hypot(dx, dy) + 1e-6; dx, dy = (dx / n).astype(np.float32), (dy / n).astype(np.float32)
    light = cv2.GaussianBlur(np.clip(0.52 + 0.42 * a - 0.10 * b, 0, 1).astype(np.float32), (0, 0), 0.8 * S)
    grain = noise((h, w), 13 * S, seed + 9, 5); ramp = RAMPS[hue]; tone = np.clip(t * 1.02 + (grain - 0.5) * 0.26, 0, 1)
    rgb = np.dstack([np.interp(tone, [k for k, _ in ramp], [c[i] for _, c in ramp]) for i in range(3)]).astype(np.float32) * (0.88 + 0.22 * light)[..., None]
    cover = smooth(0.03, 0.42, t + (grain - 0.5) * 0.22) * ok
    # strokes down the slopes, closer together in the shade
    dust = cv2.GaussianBlur((np.random.default_rng(seed + 20).random((h, w)) ** 3).astype(np.float32), (0, 0), 0.42 * S)
    lines = flow(dx, dy, dust, int(7 * S)); lines = (lines - lines.mean()) / (lines.std() + 1e-6)
    hatch = smooth(0.7, 1.9, lines + (0.5 - light) * 2.2) * smooth(0.12, 0.5, t) * ok * (0.20 if hue == "snow" else 0.36)
    rgb = rgb * (1 - hatch[..., None]) + INK * hatch[..., None] * 0.5
    # where one slope hides another, and against the sky, the brush draws a line
    above = np.vstack([seen[:1] * 0 - 1, seen[:-1]]); jump = np.where(ok, np.where(above < 0, 99, above - seen), 0).astype(np.float32)
    edge = smooth(2.5 * S, 11 * S, jump) * smooth(0.05, 0.45, t); press = noise((h, w), 16 * S, seed + 30, 3)
    thin = np.clip(cv2.GaussianBlur(edge, (0, 0), 0.34 * S) * 1.7, 0, 1); thick = np.clip(cv2.GaussianBlur(edge, (0, 0), 0.62 * S) * 2.4, 0, 1)
    crown = np.where(ok.any(0), ok.argmax(0), h)
    return np.clip(rgb, 0, 1), cover, np.clip(thin * (1.15 - press) + thick * press, 0, 1) * 0.86, crown


def distance(layer, foot, high, seed, colour, alpha=0.5, cell=210, sharp=1.0):
    """A distant range: its outline, and a wash that runs out below."""
    h, w = layer.a.shape; n = noise((8, w), cell * S, seed, 6, True)[4]; m = noise((8, w), cell * 2.4 * S, seed + 1, 2)[4]
    top = (foot - high * (0.18 + 1.05 * n ** sharp * (0.35 + m))) * S; deep = (np.arange(h, dtype=np.float32)[:, None] - top[None]) / (high * S); grain = noise((h, w), 26 * S, seed + 2, 5)
    a = smooth(0, 0.8 / high, deep) * (1 - smooth(0.12, 1.0, deep + (grain - 0.5) * 0.5)) * alpha
    layer.cover(np.clip(np.array(colour, np.float32) * (0.94 + 0.12 * grain)[..., None], 0, 1), a)


def ripples(layer, top, foot, seed, colour=(0.33, 0.50, 0.56), wash=(0.50, 0.70, 0.74), deep=0.26, ink=0.52, gap=6.4, left=-60, right=None):
    """Water between two heights of the picture: a wash, and row over row of long scalloped lines."""
    h, w = layer.a.shape; k = 2; rng = np.random.default_rng(seed); wander = (noise((h, w), 120 * S, seed + 1, 4, stretch=0.4) - 0.5) * 34; right = right or w / S + 60
    yy, xx = np.arange(h, dtype=np.float32)[:, None] / S + wander, np.arange(w, dtype=np.float32)[None] / S + wander * 1.6; lines = np.zeros((h * k, w * k), np.uint8); y = top - 12.0
    there = smooth(top, top + 22, yy) * (1 - smooth(foot - 26, foot, yy)) * smooth(left, left + 50, xx) * (1 - smooth(right - 50, right, xx))
    while y < foot + 12:
        near = np.clip((y - top) / max(foot - top, 1), 0, 1); x = left + rng.uniform(-30, 0)
        while x < right:
            long = rng.uniform(26, 120); q = np.arange(x, x + long, 0.8); wave = 7.0 + 5.0 * near
            lift = np.abs(np.sin(q * np.pi / wave + rng.uniform(0, 3.1))) * (0.8 + 0.8 * near); line = y + lift + np.sin(q * 0.021 + y * 0.3) * 2.0
            cv2.polylines(lines, [np.round(np.stack([q, line], 1) * S * k * 16).astype(np.int32)], False, 255, 1, cv2.LINE_AA, 4); x += long + rng.uniform(3, 34) * (0.5 + rng.random())
        y += gap * (0.62 + 0.62 * near)
    lines = cv2.resize(lines, (w, h), interpolation=cv2.INTER_AREA).astype(np.float32) / 255; broken = smooth(0.30, 0.56, noise((h, w), 46 * S, seed + 2, 4, stretch=0.35))
    layer.cover(np.array(wash, np.float32), there * deep * (0.55 + 0.9 * noise((h, w), 150 * S, seed + 3, 3, stretch=0.25))); layer.cover(np.array(colour, np.float32), np.clip(lines * 1.9, 0, 1) * there * ink * (0.25 + 0.75 * broken))
