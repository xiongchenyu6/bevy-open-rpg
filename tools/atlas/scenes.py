"""The landscapes of the atlas, one for every stretch of the journey: lying for the long scroll, standing for the
hanging one. White is no paint.

scenes.py paint <out dir> [name ...]    <out dir>/<name>.webp and <name>_up.webp
scenes.py show <out dir> [name ...]     the same on paper as .jpg, with the places of the atlas marked
"""
import sys
from multiprocessing import Pool

import cv2
import numpy as np

from hills import S, T, Layer, distance, mound, noise, ripples, smooth
from things import *

PAPER = np.array([0.901, 0.863, 0.750], np.float32)
SPARE = 110        # by how much two stretches overlap


class Plan:
    """Where the atlas has its places, as in src/game/roguelike/atlas/plan.rs."""
    def __init__(self, up, first=0, count=5, head=True, tail=False):
        room, step, rows = (236, 148, (0.27, 0.73)) if up else (186, 152, (0.70, 0.28)); across = 386 if up else 502; along = SPARE + (room if head else 0)
        self.up, self.long = up, along + count * step + ((250 if up else 340) if tail else SPARE); at = lambda a, b: (b, a) if up else (self.long - a, b)
        self.size = (across, self.long) if up else (self.long, across); half = (81, 51) if up else (79, 50)
        self.places = [(*at(along + (i + 0.5) * step, rows[(first + i) % 2] * across), *half) for i in range(count)]
        side = lambda x: 1 if up and x < across / 2 else -1
        self.names = [(x + side(x) * (hx + 19), y, 17, 66) for x, y, hx, hy in self.places]
        # what stands beside a place, or above it, or below: the middle of its foot
        self.free = [((308 if x < across / 2 else 78), y + 80) if up else (x, 262) if y > across / 2 else (x - 16, 458) for x, y, *_ in self.places]
        self.head = (82, 306) if up else (self.long - 200, 452); self.end = (across / 2, self.long - 60) if up else (136, 300)
        self.sky = lambda x, y: (66, 156) if up else (x, y)        # where the sky is free; on a hanging scroll above the first piece
        if head: self.names.append((*((270, along - room / 2 - 12) if up else (self.long - SPARE - room / 2, 134)), 40, 118))


class Sheet:
    """A landscape while it is painted: distance, water, and in front everything else, the farthest first."""
    def __init__(self, plan, seed, hues=("green", "blue"), hump=(74, 42), steep=0.4, trees={"pine": 0.4, "round": 0.9}):
        self.plan, self.up, self.rng = plan, plan.up, np.random.default_rng(seed); self.wide, self.high = plan.size; self.seed = seed * 1000
        self.far, self.water, self.front, self.parts = Layer(*plan.size), Layer(*plan.size), Layer(*plan.size), []; self.hues, self.size, self.steep, self.trees = hues, hump, steep, trees

    def later(self, y, paint, *args, **more): self.parts.append((y, len(self.parts), paint, args, more))
    def put(self, thing, x, y, *args, **more): self.later(y, thing, self.front, x, y, *args, **more)

    def over(self, thing, x, y, *args, **more): self.later(y + 90, thing, self.front, x, y, *args, **more)   # on a slope, or before it

    def hump(self, x, y, wide, high, hue, steep=None, trees=None, order=None):
        self.seed += 37; seed = self.seed; steep = self.steep if steep is None else steep; trees = self.trees if trees is None else trees
        def paint():
            rgb, cover, ink, crown = mound(wide, high, seed, steep, hue); foot = y + wide * 0.36 * T; self.front.lay(rgb, cover, x, foot, ink); rng = np.random.default_rng(seed); h, w = cover.shape
            for kind, many in trees.items():
                for i in range(rng.poisson(many * wide / 60)):
                    col = int(np.clip(rng.normal(0.5, 0.17), 0.12, 0.88) * w); lift = rng.random() ** 2.4 * 0.5; row = crown[col] + (h - crown[col]) * lift
                    if crown[col] < h and cover[min(int(row) + 4, h - 1), col] > 0.7: set_down(self.front, x + (col - w / 2) / S, foot - (h - row) / S + 1.0, kind, seed + i)
        self.later(y if order is None else order, paint)

    def pile(self, x, foot, wide, high, hump=None, hues=None, steep=None, trees=None):
        """A mountain as the old painters built it: hump over hump, the farthest at the top."""
        rng = self.rng; hues = hues or self.hues; size = hump or self.size; self.hump(x, foot - 8, wide * 0.86, high, hues[1], steep, trees, foot - high); z = high * 1.02
        while z > size[1] * 0.4:
            z -= size[1] * rng.uniform(0.36, 0.54); half = wide / 2 * max(1 - z / high, 0.02) ** 0.74; n = max(int(round(2 * half / (size[0] * 0.62))), 1)
            for i in range(n):
                k = (i + 0.5 + rng.uniform(-0.38, 0.38)) / n * 2 - 1; w = size[0] * rng.uniform(0.64, 1.28); h = size[1] * rng.uniform(0.66, 1.25) * (1.12 - 0.34 * abs(k)); top = z * (1 - 0.30 * abs(k) ** 1.6) * rng.uniform(0.88, 1.05)
                self.hump(x + k * half, foot - max(top - h, 0) + rng.uniform(-3, 11), w, h, hues[0] if rng.random() < 0.58 else hues[1], steep, trees)

    def hills(self, x, y, half, deep, high=30, hump=None, hues=None, steep=None, trees=None):
        """Lower hills over a stretch of ground, `half` to both sides and `deep` towards the viewer."""
        rng = self.rng; hues = hues or self.hues; size = hump or self.size
        for r in np.arange(0, deep + 1, 13.0):
            reach = half * (1 - 0.35 * r / max(deep, 1)); n = max(int(2 * reach / (size[0] * 0.66)), 1)
            for i in range(n): self.hump(x + ((i + rng.uniform(0.1, 0.9)) / n * 2 - 1) * reach, y + r + rng.uniform(-6, 6), size[0] * rng.uniform(0.6, 1.2), high * rng.uniform(0.6, 1.2), hues[0] if rng.random() < 0.6 else hues[1], steep, trees)

    def ground(self, x, y, wide, high=14, hue=None, water=True, trees={}):
        """Flat land, low humps that houses can stand on, with sand before it where it ends in water."""
        rng = self.rng; hue = hue or self.hues[0]
        if water: self.later(y - 20, sand, self.front, x, y + 5, wide * 1.06, self.seed)
        for k, w in ((-0.27, 0.62), (0.25, 0.66), (0.0, 0.72)): self.hump(x + k * wide, y + rng.uniform(-3, 2) - 8, wide * w, high * rng.uniform(0.8, 1.2), hue, 0.0, trees, y - 12 + abs(k))

    def shore(self, x, y, half=74, high=56, hump=None, **look):
        """Ground for a piece at the water, with a few hills behind it."""
        w, h = hump or self.size; half = min(half, 64) if self.up else half; self.pile(x + self.rng.uniform(-16, 16), y - 22, half * 1.7, high, (w * 0.72, h * 0.66), **look); self.ground(x, y, half * 2.2, hue=look.get("hues", self.hues)[0])

    def finish(self):
        for _, _, paint, args, more in sorted(self.parts, key=lambda p: p[:2]): paint(*args, **more)
        h, w = self.front.a.shape; clear = 1 - smooth(0.02, 0.34, cv2.GaussianBlur(self.front.a, (0, 0), 3.0 * S))   # water keeps a clear margin along the land
        self.water.a *= clear; self.water.rgb *= clear[..., None]; img = self.front.on(self.water.on(self.far.on(np.ones((h, w, 3), np.float32))))
        yy, xx = np.mgrid[0:h, 0:w].astype(np.float32) / S; mist = np.zeros((h, w), np.float32); curl = (noise((h, w), 46 * S, 77, 5) - 0.5) * 0.9   # and mist lies where something will be written
        for boxes, wide, much in ((self.plan.names, 26, 0.72), (self.plan.places, 20, 0.60)):
            for x, y, hx, hy in boxes: gap = (np.abs((xx - x) / (hx + wide)) ** 2.6 + np.abs((yy - y) / (hy + wide)) ** 2.6) ** (1 / 2.6); mist = np.maximum(mist, much * (1 - smooth(0.62, 1.22, gap + curl)))
        return np.clip(1 - (1 - img) * (1 - mist)[..., None], 0, 1)

    def country(self, high, far, water={}, chain=1.0):
        """What every stretch has: distance, the range behind the places, and water before it."""
        blue = [np.array(c) for c in far]; rng = self.rng
        if self.up:
            for i, (x, y) in enumerate(self.plan.free):
                if i % 2 == 0: distance(self.far, y - 40, 120, self.seed + 71 + i, blue[0], 0.40); distance(self.far, y - 6, 78, self.seed + 171 + i, blue[1], 0.44, 150)
            for i, (x, y) in enumerate([self.plan.head] + [f for i, f in enumerate(self.plan.free) if i % 2]): ripples(self.water, y - 52, y + 118, self.seed + 5 + i, gap=7.0, **water)
            return
        for foot, tall, colour, alpha, cell in ((202, 116, blue[0], 0.42, 210), (228, 88, blue[1], 0.46, 210), (250, 58, blue[2], 0.50, 150)): distance(self.far, foot, tall, self.seed + int(foot), colour, alpha, cell)
        ripples(self.water, 288, 540, self.seed + 5, **water); n = int(self.wide / 150) + 1
        for i in range(n): x = (i + 0.5) * self.wide / n + rng.uniform(-22, 22); self.pile(x, 258 + rng.uniform(-8, 8), rng.uniform(150, 210), high * rng.uniform(0.36, 0.60) * chain)
        # hills of the near bank, cut by the edge of the paper
        for i, (px, py, *_) in enumerate(self.plan.places):
            if py > 250: self.hills(px + rng.uniform(-30, 30), 506, rng.uniform(50, 84), 12, rng.uniform(24, 34))
        # the feet of the range come forward between the places
        for i in range(n * 2): x = (i + 0.5) * self.wide / n / 2; near = min(abs(x - px) for px, py, *_ in self.plan.places if py > 250); self.hills(x, 262, 60, 6 + 40 * smooth(70, 130, near), 26)


def village(s, x, y, seed, count=4, wide=150, trees=("spring", "round"), **look):
    """Houses and trees on flat land."""
    rng = np.random.default_rng(seed)
    for i in range(count): k = (i + 0.5) / count * 2 - 1 + rng.uniform(-0.10, 0.10); s.put(house, x + k * wide * 0.34, y - 4 - rng.uniform(0, 5), 10 + 3 * (i % 2), seed + i, floors=2 if i == count // 2 else 1, **look)
    for i in range(count * 3): k = rng.uniform(-0.44, 0.44); s.put(set_down, x + k * wide, y - 3 + rng.uniform(-7, 4), trees[i % len(trees)], seed + i)


# ---------------------------------------------------------------- the journey: six pieces for every stretch, the first
# below the name of the chapter, then by turns one among the hills and one at the water

def yuhang(s):
    s.country(150, ((0.70, 0.80, 0.84), (0.56, 0.72, 0.76), (0.50, 0.70, 0.66))); (x, y), f = s.plan.head, s.plan.free
    s.shore(x, y, 84); s.put(house, x - 30, y - 7, 12, 42); s.put(house, x + 4, y - 10, 10, 48); s.put(willow, x + 34, y - 6, 26, 43); s.put(tree, x + 58, y - 7, 19, 44); s.put(bamboo, x - 62, y - 7, 34, 30, 45); s.put(boat, x + 30, y + 24, 46, flip=True); s.put(reeds, x - 74, y + 16, 44, 13, 47)
    x, y = f[0]; s.pile(x, y, 220, 150); s.ground(x, y + 24, 130, 10, water=False); s.put(bamboo, x - 40, y + 24, 40, 28, 11); s.put(hut, x + 4, y + 22, 9, 12); s.put(bamboo, x + 44, y + 25, 36, 26, 13)
    x, y = f[1]; s.shore(x, y); village(s, x, y, 21, 4, 160); s.put(bamboo, x - 74, y - 6, 30, 30, 22); s.put(bridge, x + 92, y + 6, 18, 24); s.put(willow, x + 62, y - 4, 24, 25); s.put(boat, x - 40, y + 28, 26)
    x, y = f[2]; s.pile(x, y, 240, 176); s.put(fall, x + 18, y - 24, 62, 27, 6)
    x, y = f[3]; s.shore(x, y); s.put(fields, x - 6, y - 4, 104, 5, 32); s.put(hut, x - 66, y - 5, 9, 33); s.put(hut, x + 60, y - 5, 10, 34); s.put(willow, x + 80, y - 3, 22, 35)
    x, y = f[4]; s.pile(x, y, 220, 142); s.ground(x + 14, y + 22, 100, 9, water=False); s.put(house, x + 14, y + 20, 12, 37, wall=(0.86, 0.80, 0.70)); s.put(pine, x - 14, y + 22, 22, 38); s.put(pine, x + 38, y + 24, 19, 39)
    birds(s.far, *((250, 60) if s.up else (610, 58)), 7, 3)


def moon(s):
    (x, y), f = s.plan.head, s.plan.free; disc(s.far, *s.plan.sky(f[0][0] - 44, f[0][1] - 180), 20, seed=63)
    s.country(160, ((0.72, 0.80, 0.87), (0.58, 0.71, 0.81), (0.47, 0.64, 0.74)), dict(colour=(0.22, 0.40, 0.54), wash=(0.42, 0.62, 0.74), deep=0.34))
    s.shore(x, y, 78); [s.put(hut, x + dx, y + dy, 10, 50 + i, stilts=True) for i, (dx, dy) in enumerate([(-54, 4), (-24, 0), (10, 5), (40, 0)])]; s.put(boat, x + 78, y + 14, 55, sail=True); s.put(boat, x - 20, y + 28, 56); s.put(reeds, x + 90, y + 28, 36, 13, 58)
    x, y = f[0]; s.pile(x, y, 200, 158); s.pile(x + 84, y + 4, 90, 92); s.over(haze, x - 20, y - 20, 130, 30, 59)
    x, y = f[1]; s.pile(x - 34, y - 14, 92, 92); s.pile(x + 44, y - 4, 76, 60); s.put(sand, x - 34, y - 2, 104, 61); s.put(sand, x + 44, y + 6, 84, 62); s.put(boat, x + 6, y + 20, 47); s.put(lotus, x - 72, y + 24, 52, 48)
    x, y = f[2]; s.pile(x, y, 230, 184); s.put(fall, x - 34, y - 6, 88, 42, 7); s.over(moongate, x + 22, y + 4, 15, 43); s.over(haze, x - 10, y + 8, 180, 22, 44)
    x, y = f[3]; s.pile(x - 40, y - 12, 86, 70); s.put(sand, x - 40, y, 96, 64); s.pile(x + 52, y - 6, 60, 36); s.put(sand, x + 52, y + 5, 70, 66); s.put(bridge, x + 8, y + 5, 22, 67); s.put(hall, x + 54, y + 2, 13, 68, tile=JADE); s.put(lotus, x + 4, y + 28, 70, 69)
    x, y = f[4]; s.pile(x, y, 210, 150); s.pile(x - 80, y + 6, 90, 84); s.over(haze, x + 26, y - 40, 120, 30, 70); s.over(haze, x - 50, y - 10, 110, 26, 71)


def suzhou(s):
    s.country(104, ((0.76, 0.83, 0.84), (0.66, 0.77, 0.76), (0.58, 0.73, 0.68)), dict(deep=0.22), 0.9); (x, y), f = s.plan.head, s.plan.free
    s.shore(x, y, 88, 40); s.put(house, x - 34, y - 6, 13, 82, floors=2); s.put(house, x + 6, y - 5, 11, 83); s.put(willow, x + 36, y - 3, 28, 84); s.put(willow, x - 66, y - 3, 26, 85, True); s.put(willow, x + 66, y - 1, 24, 86); s.put(boat, x + 10, y + 26, 87, 1.1)
    x, y = f[0]; s.pile(x, y, 230, 104); s.put(pagoda, x + 6, y - 66, 7, 7.5, 106); s.ground(x - 10, y + 22, 110, 9, water=False); s.put(house, x - 24, y + 20, 12, 107); s.put(willow, x + 18, y + 22, 24, 108)
    x, y = f[1]; s.ground(x, y - 12, 190); s.ground(x, y + 14, 150); [s.put(house, x + dx, y + dy, 10 + i % 3 * 2, 88 + i, floors=1 + i % 2) for i, (dx, dy) in enumerate([(-74, -18), (-46, -22), (-18, -16), (16, -22), (46, -18), (74, -21)])]; s.put(bridge, x + 4, y + 8, 26, 92, 1.1); s.put(willow, x - 42, y + 6, 26, 90); s.put(willow, x + 60, y + 6, 26, 91, True); s.put(house, x - 66, y + 8, 11, 95); s.put(boat, x + 40, y + 30, 94, flip=True)
    x, y = f[2]; s.pile(x, y, 240, 116); s.over(haze, x - 30, y - 34, 170, 26, 115); s.over(haze, x + 60, y - 10, 140, 24, 116)
    x, y = f[3]; s.put(boat, x - 40, y - 34, 96, 1.1, True); s.put(boat, x + 34, y - 10, 97, 1.25, True, True); s.put(boat, x - 20, y + 24, 98, 1.2); s.put(sand, x - 84, y + 12, 70, 101); s.put(reeds, x - 84, y + 14, 54, 17, 99); s.put(reeds, x + 80, y + 30, 50, 16, 100)
    x, y = f[4]; s.pile(x, y, 220, 100); s.ground(x + 6, y + 22, 130, 9, water=False); s.put(wall, x - 44, y + 24, x + 58, y + 24, 102, 7, tint=(0.90, 0.76, 0.44)); s.put(hall, x + 10, y + 12, 15, 103, tile=TILE); s.put(tree, x - 34, y + 14, 20, 104); s.put(tree, x + 48, y + 14, 18, 105)
    birds(s.far, *((250, 60) if s.up else (330, 52)), 9, 4)


def baihe(s):
    s.country(132, ((0.82, 0.79, 0.72), (0.74, 0.71, 0.63), (0.68, 0.65, 0.56)), dict(colour=(0.34, 0.36, 0.34), wash=(0.60, 0.60, 0.50), deep=0.34)); (x, y), f = s.plan.head, s.plan.free
    s.shore(x, y, 86, 44); [s.put(hut, x + dx, y + dy, 11, 131 + i) for i, (dx, dy) in enumerate([(-56, -8), (-22, -12), (18, -7), (50, -12)])]; s.put(wall, x - 92, y + 6, x + 70, y + 6, 136, 7, True, (0.84, 0.74, 0.56)); s.put(bare, x - 82, y - 2, 30, 137); s.put(bare, x + 78, y - 2, 32, 138, True)
    x, y = f[0]; s.pile(x, y, 224, 150); s.later(y + 80, stairs, s.front, [(x - 40, y + 20), (x - 12, y - 2), (x - 26, y - 26), (x + 2, y - 52)], 122, 10); s.over(hall, x + 6, y - 50, 17, 123, tile=TILE); s.over(pagoda, x + 56, y + 2, 7, 7.5, 124, broken=True); s.put(bare, x - 70, y + 20, 26, 125); s.put(bare, x + 24, y + 22, 24, 126)
    x, y = f[1]; s.ground(x - 40, y - 14, 100); s.put(house, x - 54, y - 18, 13, 140, wall=(0.80, 0.76, 0.66)); s.put(house, x - 14, y - 8, 12, 141, wall=(0.78, 0.74, 0.64)); s.put(columns, x + 36, y + 6, 142, 4, 11); s.put(sand, x + 78, y + 2, 44, 144); s.put(bare, x + 78, y + 4, 34, 143); s.put(boat, x + 10, y + 26, 145); s.put(bare, x - 86, y - 6, 28, 146, True)
    x, y = f[2]; s.pile(x, y, 236, 136); s.ground(x, y + 24, 120, 9, water=False); s.put(house, x + 12, y + 22, 14, 152, tile=STRAW, wall=(0.88, 0.80, 0.66)); s.put(hut, x - 26, y + 22, 10, 153); s.put(bare, x + 44, y + 24, 30, 154); s.put(wall, x - 58, y + 32, x + 30, y + 32, 155, 5, True, (0.84, 0.74, 0.56))
    x, y = f[3]; s.put(bridge, x, y - 14, 34, 156); s.ground(x - 70, y - 8, 70); s.ground(x + 70, y - 4, 66); s.put(bare, x - 66, y - 10, 32, 157); s.put(bare, x + 74, y - 6, 28, 158, True); s.put(reeds, x + 40, y + 24, 60, 13, 159); s.put(boat, x - 30, y + 26, 160)
    x, y = f[4]; s.pile(x, y, 214, 158); s.over(haze, x - 20, y - 30, 190, 44, 161, (0.66, 0.76, 0.52), 0.72); s.over(haze, x + 30, y + 6, 180, 34, 162, (0.58, 0.70, 0.48), 0.6); s.put(bare, x - 60, y + 22, 26, 163)


def capital(s):
    (x, y), f = s.plan.head, s.plan.free; disc(s.far, *s.plan.sky(f[2][0] - 66, f[2][1] - 196), 15, (0.82, 0.32, 0.20), (0.96, 0.78, 0.58), 164)
    s.country(142, ((0.86, 0.80, 0.72), (0.78, 0.76, 0.68), (0.70, 0.74, 0.64)), dict(deep=0.20))
    s.pile(x, y - 40, 190, 60); s.ground(x, y - 4, 210); [s.put(house, x + dx, y + dy, 11, 165 + i) for i, (dx, dy) in enumerate([(-78, -22), (-52, -28), (54, -26), (82, -20)])]; s.put(pagoda, x - 30, y - 22, 7, 7.5, 170, JADE); s.put(hall, x + 6, y - 20, 22, 171); s.put(wall, x - 112, y + 8, x - 14, y + 8, 172, 11); s.put(wall, x + 14, y + 8, x + 112, y + 8, 173, 11); s.put(gate, x, y + 8, 174, 1.1)
    x, y = f[0]; s.pile(x, y, 230, 146); s.over(hall, x + 2, y - 40, 24, 175); s.over(hall, x - 44, y - 2, 18, 176, JADE); s.over(hall, x + 50, y + 2, 18, 177, JADE); s.over(cloud, x - 62, y - 42, 70, 178); s.over(cloud, x + 66, y - 40, 60, 179); s.over(cloud, x + 4, y + 16, 120, 180)
    x, y = f[1]; s.ground(x, y - 14, 200); [s.put(house, x + dx, y + dy, 12, 181 + i, floors=2, post=RED) for i, (dx, dy) in enumerate([(-70, -20), (-36, -25), (0, -20), (36, -25)])]; s.put(bridge, x + 74, y + 2, 24, 186); s.put(willow, x + 46, y - 6, 26, 187); s.put(boat, x - 30, y + 18, 188); s.put(tree, x - 92, y - 14, 20, 189)
    x, y = f[2]; s.pile(x, y, 226, 184, steep=0.9); s.later(y + 80, planks, s.front, [(x - 84, y - 14), (x - 40, y - 32), (x, y - 20), (x + 40, y - 38), (x + 84, y - 24)], 190); s.over(cloud, x - 40, y + 10, 100, 191); s.over(haze, x + 40, y - 80, 110, 26, 192)
    x, y = f[3]; s.ground(x, y - 6, 190); s.put(hall, x - 34, y - 16, 20, 193, JADE); s.put(hall, x + 30, y - 21, 22, 194); s.put(wall, x - 84, y + 8, x + 84, y + 8, 195, 8, tint=(0.80, 0.42, 0.32)); s.put(pine, x - 76, y - 6, 24, 196); s.put(pine, x + 74, y - 6, 26, 197, True); s.put(pine, x, y - 4, 20, 198)
    x, y = f[4]; s.pile(x, y, 230, 150); s.over(pagoda, x + 30, y + 2, 9, 9.5, 199, JADE); s.over(cloud, x - 40, y - 26, 96, 200); s.over(cloud, x + 72, y - 4, 74, 201); s.over(hall, x - 34, y + 16, 18, 202)


def south(s):
    storm = (0.40, 0.38, 0.54); (x, y), f = s.plan.head, s.plan.free; x2, y2 = f[2]
    s.country(166, ((0.74, 0.80, 0.82), (0.60, 0.74, 0.76), (0.48, 0.68, 0.66)), dict(colour=(0.22, 0.44, 0.42), wash=(0.46, 0.70, 0.64)))
    sx, sy = (104, 176) if s.up else (x2, y2 - 168)
    haze(s.far, sx - 30, sy - 8, 190, 56, 231, storm, 0.62); haze(s.far, sx + 40, sy - 28, 180, 46, 232, storm, 0.5); bolt(s.far, sx - 52, sy - 2, 58, 235); bolt(s.far, sx + 46, sy, 64, 236)
    s.shore(x, y, 86, 74); s.put(fields, x + 32, y - 3, 104, 6, 242); [s.put(hut, x + dx, y + dy, 12, 243 + i, stilts=True) for i, (dx, dy) in enumerate([(-74, -8), (-42, -14), (-14, -4)])]; s.put(tree, x - 58, y - 2, 24, 249, (0.30, 0.52, 0.36)); s.put(tree, x + 90, y - 6, 26, 250, (0.30, 0.52, 0.36)); s.put(boat, x - 20, y + 26, 251)
    for i, high in ((0, 176), (2, 176), (4, 168)):
        x, y = f[i]; s.pile(x - 8, y, 120, high); s.pile(x + 66, y + 4, 90, high * 0.66); s.pile(x - 70, y + 6, 84, high * 0.54)
    x, y = f[0]; s.over(haze, x + 30, y - 50, 150, 34, 220); s.over(haze, x - 50, y - 14, 140, 28, 221)
    x, y = f[1]; s.shore(x, y, 74, 64); [s.put(hut, x + dx, y + dy, 12, 223 + i, stilts=True) for i, (dx, dy) in enumerate([(-58, -6), (-24, -12), (12, -6), (46, -10)])]; s.put(tree, x - 42, y, 22, 228, (0.30, 0.52, 0.36)); s.put(tree, x + 72, y - 4, 26, 229, (0.30, 0.52, 0.36)); s.put(boat, x + 30, y + 24, 230)
    s.over(haze, x2, y2 - 34, 210, 40, 233, storm, 0.42); s.over(haze, x2 + 20, y2 + 4, 190, 26, 237)
    x, y = f[3]; s.shore(x, y, 80, 60); s.put(drum, x, y - 2, 30, 252); s.put(tree, x - 66, y - 4, 26, 253, (0.30, 0.52, 0.36)); s.put(tree, x + 64, y - 4, 24, 254, (0.30, 0.52, 0.36))
    x, y = f[4]; s.over(fall, x + 26, y - 2, 84, 256, 8); s.over(haze, x - 40, y - 34, 150, 34, 257); s.over(haze, x + 26, y + 6, 120, 20, 258)


def ruins(s):
    s.country(150, ((0.78, 0.82, 0.86), (0.66, 0.74, 0.80), (0.56, 0.66, 0.74)), dict(colour=(0.32, 0.42, 0.52), wash=(0.58, 0.68, 0.76), deep=0.32)); (x, y), f = s.plan.head, s.plan.free
    s.shore(x, y, 90, 66, hues=("rock", "rock")); s.put(wall, x - 104, y + 6, x + 96, y + 6, 272, 15, True, (0.74, 0.76, 0.74)); s.put(gate, x - 6, y + 8, 273, 1.0, ruined=True); s.put(bare, x + 74, y + 2, 28, 274); s.put(bare, x - 60, y + 2, 24, 275)
    x, y = f[0]; s.pile(x, y, 220, 156); s.over(pagoda, x + 40, y + 8, 8, 8, 276, broken=True); s.ground(x - 36, y + 24, 70, 8, "rock", False); s.put(columns, x - 36, y + 24, 277, 5)
    x, y = f[1]; s.put(columns, x - 46, y - 10, 278, 5, 11); s.put(hall, x + 36, y - 2, 26, 279, JADE); s.put(columns, x + 14, y + 26, 280, 3, 12); s.put(lotus, x - 62, y + 16, 66, 281); s.put(lotus, x + 74, y + 24, 50, 282)
    x, y = f[2]; s.pile(x, y, 236, 184); s.over(haze, x + 40, y - 34, 150, 32, 283); s.over(haze, x - 50, y - 6, 140, 26, 284)
    x, y = f[3]; s.shore(x + 22, y - 8, 56, 40, hues=("rock", "rock")); s.put(hall, x + 26, y - 12, 22, 285, JADE); s.put(bridge, x - 50, y + 2, 28, 286); s.put(lotus, x - 60, y + 26, 60, 287); s.put(willow, x + 72, y - 6, 28, 288)
    x, y = f[4]; s.pile(x, y, 220, 160); s.ground(x - 18, y + 22, 90, 8, "rock", False); s.put(hut, x - 20, y + 20, 10, 289); s.put(pine, x + 6, y + 22, 24, 290); s.put(pine, x - 44, y + 22, 20, 291)


def abyss(s):
    f, (ex, ey) = s.plan.free, s.plan.end
    if not s.up: ey += 34; disc(s.far, ex, ey - 226, 34, halo=(0.62, 0.54, 0.80), seed=314)
    s.country(150, ((0.82, 0.80, 0.88), (0.72, 0.70, 0.82), (0.62, 0.60, 0.76)), dict(colour=(0.32, 0.32, 0.54), wash=(0.62, 0.62, 0.78), deep=0.34))
    if not s.up: s.later(470, scales, s.front, s.wide / 2, 508, s.wide + 60, 62, 320)
    for i, dx, high in ((0, -34, 74), (2, 30, 96), (4, -8, 84)):
        x, y = f[i]; s.pile(x + dx, y - 14, 80, high, (40, 40)); s.put(rock, x + dx + 52, y - 4, 32, 22, 330 + i, (0.44, 0.44, 0.60)); s.put(rock, x + dx - 48, y, 24, 14, 340 + i, (0.44, 0.44, 0.60))
        if s.up: s.put(scales, x, y + 26, 230, 40, 320 + i)
    x, y = f[1]; s.pile(x, y, 216, 164); s.ground(x - 30, y + 22, 80, 8, water=False); s.put(columns, x - 30, y + 22, 332, 5, 10); s.over(haze, x + 40, y - 30, 160, 34, 333)
    x, y = f[3]; s.pile(x, y, 226, 178); s.over(haze, x - 44, y - 44, 160, 34, 334); s.over(haze, x + 40, y + 2, 170, 26, 335)
    x, y = f[5]; s.pile(x + 10, y, 190, 140); s.over(hall, x + 8, y + 16, 18, 336, TILE)
    x, y = ex, ey; s.pile(x, y, 246, 176); s.later(y + 80, stairs, s.front, [(x - 30, y + 20), (x + 4, y - 8), (x - 18, y - 42), (x + 8, y - 76), (x, y - 108)], 340, 12); s.over(moongate, x, y - 110, 17, 341, (1.0, 0.98, 0.92), (0.74, 0.74, 0.84)); s.over(haze, x - 70, y - 46, 130, 34, 342); s.over(haze, x + 70, y - 14, 140, 30, 343)
    if s.up: s.put(scales, x, y + 60, 420, 46, 344)


def beyond(s):
    """What nobody can know yet: ridges in the mist."""
    grey = (0.42, 0.46, 0.48)
    for i, (foot, tall, much, cell) in enumerate([(y + dy, high, much, cell) for _, y in s.plan.free for dy, high, much, cell in ((-60, 110, 0.55, 210), (-14, 76, 0.75, 150))] if s.up
        else [(204, 124, 0.50, 230), (238, 96, 0.62, 180), (272, 66, 0.80, 130), (470, 40, 0.42, 190), (512, 46, 0.66, 140)]): distance(s.far, foot, tall, s.seed + i * 7, grey, much, cell)


SCENES = dict(
    yuhang=(yuhang, {}, {}),
    moon=(moon, {}, dict(hues=("blue", "teal"), hump=(56, 50), steep=0.8, trees={"pine": 0.9, "round": 0.4})),
    suzhou=(suzhou, {}, dict(hues=("green", "green"), hump=(92, 32), steep=0.15, trees={"spring": 0.6, "round": 0.9})),
    baihe=(baihe, {}, dict(hues=("earth", "ash"), hump=(70, 40), steep=0.5, trees={"bare": 0.9})),
    capital=(capital, {}, dict(hues=("gold", "green"), hump=(72, 42), steep=0.5, trees={"pine": 0.8, "autumn": 0.4})),
    south=(south, {}, dict(hues=("green", "teal"), hump=(44, 58), steep=1.0, trees={"jungle": 1.1, "round": 0.4})),
    ruins=(ruins, {}, dict(hues=("rock", "snow"), hump=(62, 50), steep=0.7, trees={"bare": 0.4, "pine": 0.3})),
    abyss=(abyss, dict(first=1, count=6, head=False, tail=True), dict(hues=("night", "plum"), hump=(58, 54), steep=0.85, trees={})),
    beyond=(beyond, {}, {}),
)


def scene(name, up=False): paint, shape, look = SCENES[name]; s = Sheet(Plan(up, **shape), list(SCENES).index(name) + 1, **look); paint(s); return s


def show(name, up):
    """On paper, with the places of the atlas marked."""
    s = scene(name, up); img = s.finish() * PAPER
    for x, y, hx, hy in s.plan.places: cv2.rectangle(img, (int((x - hx) * S), int((y - hy) * S)), (int((x + hx) * S), int((y + hy) * S)), (0.4, 0.3, 0.3), 1)
    return (img[..., ::-1] * 255).astype(np.uint8)


def look(job): out, name, up = job; cv2.imwrite(f"{out}/{name}{'_up' if up else ''}.jpg", show(name, up), [cv2.IMWRITE_JPEG_QUALITY, 92])


def paint(job): out, name, up = job; cv2.imwrite(f"{out}/{name}{'_up' if up else ''}.webp", cv2.resize((scene(name, up).finish()[..., ::-1] * 255).astype(np.uint8), None, fx=0.75, fy=0.75, interpolation=cv2.INTER_AREA), [cv2.IMWRITE_WEBP_QUALITY, 88])


if __name__ == "__main__":
    kind, out, names = sys.argv[1], sys.argv[2], sys.argv[3:] or SCENES
    with Pool(8) as pool: pool.map({"paint": paint, "show": look}[kind], [(out, name, up) for name in names for up in (False, True)], 1)
