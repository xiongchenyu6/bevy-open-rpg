"""The name of the game as a brush writes it: the outline of a brush font, the marks of the bristles, and when each point
is written.  lettering.py <dir with the full fonts> <out.webp>

Alpha is the ink; red says when a point is written, from 0 for the first to 1 for the last."""
import sys
import cv2
import numpy as np
from PIL import Image, ImageDraw, ImageFont
from scipy.spatial import cKDTree

rng = np.random.default_rng(11)
LATTICE = rng.random((512, 512)).astype(np.float32)

# the strokes in the order of writing: points with half the width of the brush, in a box of 1000 by 1000
STROKES = {
    "御": [
        [(325, 125, 58), (250, 200, 50), (190, 270, 40), (158, 328, 14)],
        [(322, 295, 48), (270, 370, 46), (200, 460, 40), (130, 535, 30), (74, 598, 8)],
        [(258, 478, 36), (250, 560, 36), (245, 650, 34), (244, 740, 40), (240, 798, 34)],
        [(488, 95, 44), (465, 180, 46), (430, 270, 42), (395, 350, 30), (370, 400, 8)],
        [(490, 236, 40), (560, 232, 40), (622, 236, 38)],
        [(300, 468, 30), (380, 430, 36), (470, 405, 32), (560, 388, 30), (655, 385, 28)],
        [(515, 290, 38), (515, 400, 40), (512, 500, 40), (507, 600, 40), (500, 670, 36)],
        [(540, 508, 32), (622, 494, 22)],
        [(410, 490, 30), (412, 570, 32), (405, 655, 34)],
        [(388, 738, 34), (450, 675, 42), (540, 635, 36), (628, 610, 22)],
        [(676, 352, 28), (770, 338, 24), (860, 345, 38), (890, 390, 48), (872, 480, 44), (845, 570, 46), (798, 660, 46), (742, 605, 30)],
        [(695, 335, 36), (695, 450, 37), (695, 600, 37), (695, 750, 34), (695, 880, 29), (684, 976, 12)],
    ],
    "剑": [
        [(445, 155, 52), (390, 245, 52), (330, 345, 44), (250, 450, 36), (180, 520, 26), (122, 556, 14)],
        [(420, 262, 32), (490, 320, 46), (560, 375, 54), (605, 425, 52)],
        [(305, 478, 24), (390, 455, 30), (490, 446, 34)],
        [(285, 585, 18), (305, 650, 48), (322, 716, 24)],
        [(398, 560, 22), (425, 605, 42), (430, 650, 22)],
        [(590, 535, 42), (530, 610, 40), (460, 690, 30), (400, 750, 32)],
        [(210, 835, 32), (320, 810, 42), (430, 780, 50), (565, 775, 52)],
        [(680, 412, 26), (678, 520, 34), (675, 600, 40), (685, 684, 24)],
        [(812, 135, 44), (812, 300, 39), (812, 500, 39), (812, 700, 41), (815, 830, 48), (790, 930, 47), (720, 890, 32), (612, 848, 6)],
    ],
    "行": [
        [(368, 118, 42), (320, 190, 42), (265, 260, 27), (184, 332, 6)],
        [(348, 318, 40), (290, 410, 40), (210, 505, 34), (130, 590, 27), (60, 642, 10)],
        [(290, 480, 36), (285, 600, 40), (280, 720, 40), (278, 848, 34)],
        [(515, 195, 25), (610, 195, 52), (722, 185, 44)],
        [(400, 442, 36), (500, 410, 34), (620, 375, 34), (760, 360, 34), (860, 355, 44), (935, 360, 40)],
        [(660, 420, 46), (662, 550, 50), (660, 700, 50), (655, 830, 52), (640, 910, 52), (570, 860, 42), (488, 772, 6)],
    ],
}
# the last stroke is drawn out into a long point: letter, stroke, down to where the font's own is kept, and its new path
POINT = ("行", 5, 700, [(660, 420, 46), (662, 550, 49), (661, 700, 48), (659, 840, 45), (657, 980, 41), (654, 1120, 35), (651, 1250, 26), (648, 1370, 14), (646, 1450, 2)])
# letter, where its box begins and how large it is, in thousandths of the usual size
PLACES = [("御", 0, 0, 1000), ("剑", 40, 890, 1060), ("行", -10, 1860, 1000)]
# each letter is written in this part of the time, and begins this much after the one before
LETTER, NEXT = 0.6, 0.2


def step(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def noise(x, y):
    """Smooth noise at any point, 0..1."""
    return cv2.remap(LATTICE, np.float32(x % 511), np.float32(y % 511), cv2.INTER_CUBIC, borderMode=cv2.BORDER_WRAP)


class Stroke:
    """How every point of the letter lies to one stroke."""

    def __init__(self, points, flat, shape):
        p = np.array(points, np.float64); at = np.concatenate([[0], np.cumsum(np.hypot(*np.diff(p[:, :2], axis=0).T))])
        s = np.arange(0, at[-1], 3.0); q = np.stack([np.interp(s, at, p[:, i]) for i in range(3)], 1)
        if len(q) > 30:  # a hand does not turn corners
            q[:, :2] = np.stack([cv2.GaussianBlur(q[:, i:i + 1], (1, 0), sigmaX=1, sigmaY=9, borderType=cv2.BORDER_REPLICATE)[:, 0] for i in (0, 1)], 1)
        d = np.gradient(q[:, :2], axis=0); d /= np.maximum(np.linalg.norm(d, axis=1, keepdims=True), 1e-6)
        dist, near = cKDTree(q[:, :2]).query(flat); off = flat - q[near, :2]; as_map = lambda a: a.reshape(shape).astype(np.float32)
        self.length = at[-1]; self.along = as_map(s[near]); self.side = as_map(off[:, 1] * d[near, 0] - off[:, 0] * d[near, 1])
        self.far = as_map(dist / q[near, 2]); self.inside = as_map(q[near, 2] - dist)


def write(letter, font, scale, point=None):
    """Ink and time of one letter."""
    high = 1500 if point else 1060; w, h = round(1060 * scale), round(high * scale)
    sheet = Image.new("L", (1060, high), 0); ImageDraw.Draw(sheet).text((0, 0), letter, font=ImageFont.truetype(font, 1000), fill=255); outline = np.uint8(np.array(sheet) > 127)
    y, x = np.mgrid[0:h, 0:w].astype(np.float32); x, y = (x + 0.5) / scale, (y + 0.5) / scale; flat = np.stack([x.ravel(), y.ravel()], 1)
    strokes = [Stroke(s, flat, (h, w)) for s in STROKES[letter]]
    if point:
        _, index, end, path = point; own = np.uint8(np.argmin([s.far for s in strokes], axis=0) == index)
        outline[(cv2.resize(own, (1060, high), interpolation=cv2.INTER_NEAREST) > 0) & (np.arange(high)[:, None] > end)] = 0; strokes[index] = Stroke(path, flat, (h, w))
    inside = cv2.distanceTransform(outline, cv2.DIST_L2, 5) - cv2.distanceTransform(1 - outline, cv2.DIST_L2, 5); inside = cv2.resize(inside, (w, h), interpolation=cv2.INTER_AREA)
    if point: inside = np.maximum(inside, np.where(y > end - 60, strokes[index].inside, -99))
    closest = np.argmin([s.far for s in strokes], axis=0); ink, edge, when = np.zeros((h, w), np.float32), np.zeros((h, w), np.float32), np.full((h, w), 9, np.float32)
    lift = 90; total = sum(s.length + lift for s in strokes) - lift; begin = 0  # the brush travels in the air between two strokes
    for i, s in enumerate(strokes):
        t = s.along / s.length; seed = i * 57.3
        bristle = 0.45 * noise(s.side * 0.21 + seed, s.along * 0.006 + seed) + 0.37 * noise(s.side * 0.52 + seed * 2, s.along * 0.011) + 0.18 * noise(s.side * 0.30 + 9, s.along * 0.09 + seed)
        dry = step(0.30, 1.0, t) * np.clip(s.length / 620, 0.35, 1.0) * 0.57 + 0.15 * np.clip(s.far, 0, 1.2) ** 3
        on = (s.far < 1.12) | (closest == i)
        ink = np.where(on, np.maximum(ink, step(dry - 0.10, dry + 0.10, bristle)), ink); edge = np.where(closest == i, (bristle - 0.5) * (4 + 26 * step(0.45, 1, t)), edge)
        when = np.where(on, np.minimum(when, (begin + s.along) / total), when); begin += s.length + lift
    ragged = inside + (noise(x * 0.03, y * 0.03) - 0.5) * 7 + (noise(x * 0.11, y * 0.11) - 0.5) * 4 + edge
    return ink * step(-1.8, 1.8, ragged), np.clip(when, 0, 1)


def compose(font, size):
    scale = size / 1000
    parts = [(x, y, *write(letter, font, scale * s / 1000, POINT if POINT[0] == letter else None)) for letter, x, y, s in PLACES]
    left = min(x for x, *_ in parts); w = max(round((x - left) * scale) + a.shape[1] for x, _, a, _ in parts); h = max(round(y * scale) + a.shape[0] for _, y, a, _ in parts)
    ink = np.zeros((h, w), np.float32); when = np.ones((h, w), np.float32)
    for i, (x, y, a, t) in enumerate(parts):
        x, y = round((x - left) * scale), round(y * scale); part = (slice(y, y + a.shape[0]), slice(x, x + a.shape[1]))
        when[part] = np.where(a > ink[part], i * NEXT + t * LETTER, when[part]); ink[part] = np.maximum(ink[part], a)
    ys, xs = np.nonzero(ink > 0.02); box = (slice(ys.min(), ys.max() + 1), slice(xs.min(), xs.max() + 1)); return ink[box], when[box]


if __name__ == "__main__":
    fonts, out = sys.argv[1:]
    ink, when = compose(f"{fonts}/MaShanZheng.ttf", 420)
    # what is transparent keeps the time of the ink beside it, or the edges would come too late
    dry = ink <= 0.02; near = cv2.erode(np.where(dry, 1, when), np.ones((7, 7))); when = np.where(dry, near, when)
    red = np.where(when < 0.0031, when * 12.92, 1.055 * np.maximum(when, 1e-6) ** (1 / 2.4) - 0.055)  # read as a colour, it comes out linear
    img = np.dstack([np.full(ink.shape, 255), np.full(ink.shape, 255), red * 255, ink * 255]).round().astype(np.uint8)
    cv2.imwrite(out, img, [cv2.IMWRITE_WEBP_QUALITY, 101]); print(out, img.shape)
