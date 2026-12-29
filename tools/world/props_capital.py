"""Props of the capital: lantern fair, minister's mansion, bronze mirrors, cliff road."""
import math
import random

import bpy
from mathutils import Matrix, Vector, noise

from kit import *
from kit import EMIT, PALETTE

Q = math.pi / 2


def _add(self, verts, faces, material, smooth=False, add=Build.add):
    """Build.done() validates the mesh, which drops doubled faces and shifts every later material: never add them."""
    seen = set(); add(self, verts, [f for f in faces if not (frozenset(f) in seen or seen.add(frozenset(f)))], material, smooth)


Build.add = _add
PALETTE.update({
    "paint_green": ((0.025, 0.20, 0.13), 0.6), "paint_blue": ((0.025, 0.09, 0.30), 0.6), "tile_green": ((0.030, 0.115, 0.080), 0.45),
    "brick_grey": ((0.17, 0.18, 0.19), 0.9), "cloth_gold": ((0.62, 0.36, 0.06), 0.8), "cloth_green": ((0.05, 0.22, 0.13), 0.8), "cloth_plum": ((0.24, 0.05, 0.17), 0.8),
    "porcelain": ((0.62, 0.68, 0.72), 0.25), "bronze": ((0.36, 0.22, 0.08), 0.35), "mirror": ((0.55, 0.62, 0.50), 0.08),
    "lan_gold": ((1.0, 0.40, 0.05), 0.6), "lan_pink": ((1.0, 0.09, 0.12), 0.6), "lan_green": ((0.10, 0.75, 0.32), 0.6), "lan_white": ((1.0, 0.68, 0.36), 0.6),
})
EMIT.update({"lantern": 1.1, "paper": 0.8, "lan_gold": 1.0, "lan_pink": 0.8, "lan_green": 0.6, "lan_white": 0.9, "mirror": 0.25})  # colour survives; glow() does the lighting
LANS = ("lantern", "lan_gold", "lantern", "lan_pink", "lan_gold", "lan_white", "lantern", "lan_green")


def metal():
    """kit materials are all matt; bronze and mirrors reflect"""
    for name, k in (("bronze", 0.8), ("mirror", 0.9), ("gold", 0.6)):
        mat(name).node_tree.nodes["Principled BSDF"].inputs["Metallic"].default_value = k


def glow(x, y, z, watts=60, colour=(1.0, .42, .12), size=0.25, mirrored=True):
    """Fill light where many small flames would be needed. mirrored=False: water and bronze do not show it as a ball of light."""
    light = bpy.data.lights.new("glow", "POINT"); light.energy, light.color, light.shadow_soft_size = watts * 1.7, colour, size
    o = bpy.data.objects.new("glow", light); o.location = (x, y, z); o.visible_glossy = mirrored; bpy.context.scene.collection.objects.link(o)


# ---------------------------------------------------------------- roofs and painted timber
def polyroof(b, n, r, z, rise, lift=0.35, pitch=0.24, stop=1.0, tile="tile", ridge="tile_ridge", finial="gold"):
    """Tented roof over a regular n-gon of apothem r; stop < 1 leaves the top open for the next storey."""
    L = r * math.tan(math.pi / n); k_ = min(1, .25 + r / 2.6); seg = max(3, int(r * stop / .4)); high = lambda s: rise * (s / r) ** 1.35
    up = lambda c, s: lift * min(1, abs(c) / L) ** 5 * max(0, 1 - s / r) ** 5
    for k in range(n):
        with b.at(rz=k * math.tau / n):
            m = max(3, round(2 * L / pitch)); step = 2 * L / m; q = step * .3
            for i in range(m):
                c = -L + step * (i + .5); s1 = min(r * stop, r * (1 - abs(c) / L))
                if s1 < .05: continue
                sec = ((-step / 2, 0), (-q, 0), (0, q * 1.1), (q, 0), (step / 2, 0))
                vs = [(c + dx, -(r - s1 * j / seg), z + high(s1 * j / seg) + dz + up(c, s1 * j / seg)) for j in range(seg + 1) for dx, dz in sec]
                b.add(vs, [(j * 5 + a, j * 5 + a + 1, j * 5 + a + 6, j * 5 + a + 5) for j in range(seg) for a in range(4)], tile, True)
                b.tube([(c, -r - .04, z + up(c, 0)), (c, -r + .06, z + up(c, 0) + .03)], q * 1.2, ridge, 7)
            under = [(c * L * (1 - e / r), -(r - e), z + high(e) - .12 + up(c * L, e)) for e in (r * stop * j / seg for j in range(seg + 1)) for c in (-1, -.8, -.5, 0, .5, .8, 1)]
            b.add(under, [(j * 7 + a, j * 7 + a + 7, j * 7 + a + 8, j * 7 + a + 1) for j in range(seg) for a in range(6)], "wood_red")
            prev = None
            for j in range(8):
                s = r * stop * (1 - j / 7) - (.2 if j == 7 else 0); f = 1 - s / r
                p = (L * f, -r * f, z + high(max(0, s)) + lift * max(0, f) ** 5 + .08 * k_ + (.16 * k_ if j == 7 else 0))
                if prev: b.beam(prev, p, .12 * k_, .16 * k_, ridge)
                prev = p
    if finial and stop == 1.0:
        with b.at(0, 0, z + rise, 0, k_): b.lathe([(.22, -.1), (.26, .08), (.10, .18), (.20, .38), (.22, .5), (.06, .72), (.02, 1.0)], finial, 12)


def painted_beam(b, x0, x1, y, z, h=0.34, th=0.10):
    """Tie beam with blue and green panels between gold bands."""
    b.box(x0, y - th / 2, z, x1, y + th / 2, z + h, "wood_red"); n = max(2, round((x1 - x0) / .62)); w = (x1 - x0) / n
    for i in range(n):
        a = x0 + i * w; b.box(a + .06, y - th / 2 - .012, z + .06, a + w - .06, y - th / 2, z + h - .06, "paint_blue" if i % 2 else "paint_green")
        b.box(a + w / 2 - .07, y - th / 2 - .02, z + h / 2 - .06, a + w / 2 + .07, y - th / 2 - .01, z + h / 2 + .06, "gold")


def signboard(b, x, y, z, w=1.8, h=0.6, frame="gold", ground="wood_dark"):
    """Carved name board: a gold vine runs out to both sides from a round flower. No strokes that could be taken for writing."""
    b.box(x - w / 2, y - .05, z, x + w / 2, y + .03, z + h, frame); b.box(x - w / 2 + .06, y - .07, z + .06, x + w / 2 - .06, y - .04, z + h - .06, ground)
    c, r = z + h / 2, h * .27; far = w / 2 - .18; turns = max(1, round((far - r) / .55))
    for q in (-1, 1): b.tube([(x + q * (r + (far - r) * k / 30), y - .078, c + h * .15 * math.sin(k / 30 * turns * math.tau)) for k in range(31)], .026, "gold", 5)
    with b.at(x, y - .065, c, 0, 1, Q): b.lathe([(r, 0), (r, .02), (r * .8, .04), (r * .5, .02), (r * .3, .05), (.01, .055)], "gold", 14)


# ---------------------------------------------------------------- lanterns
def lan(b, x, y, z, r=0.17, kind=0, colour="lantern", drop=0.2, light=True):
    """Hung lantern with its top at z. kind: 0 round, 1 drum, 2 lotus, 3 hexagonal palace lantern."""
    if light: lamp(b, x, y, z - r)
    b.tube([(x, y, z + drop), (x, y, z)], .012, "iron", 4)
    with b.at(x, y, z - r * 1.2, kind * .4):
        if kind == 0: b.lathe([(r * .45, -r), (r * .92, -r * .6), (r * 1.05, 0), (r * .92, r * .6), (r * .45, r)], colour, 12)
        elif kind == 1: b.lathe([(r * .7, -r * 1.5), (r * .78, -r * 1.2), (r * .78, r * .9), (r * .7, r * 1.1)], colour, 12)
        elif kind == 2:
            b.blob(r * .6, colour, .8, .1, 2)
            for k in range(14): b.leaf((0, 0, -r * .4), (math.cos(k * .45 * 2), math.sin(k * .9), .45 + (k % 2) * .7), r * 1.7, r * .9, colour, -.05)
        else:
            b.lathe([(r * .75, -r * 1.1), (r * .95, r * .8)], colour, 6); b.lathe([(r * 1.35, r * .8), (r * .3, r * 1.3)], "wood_red", 6); b.lathe([(r * .85, -r * 1.25), (r * .85, -r * 1.1)], "wood_red", 6)
        if kind < 2:
            for q in (-1.12, 1.0): b.lathe([(r * .5, r * q), (r * .5, r * q + r * .16)], "gold", 10)
        b.tube([(0, 0, -r * 1.2), (0, 0, -r * 2.4)], .02, "cloth_red", 5)


def lantern_string(p0, p1, n=8, sag=0.9, r=0.17, seed=0, kinds=(0, 0, 1, 3)):
    """Lanterns on a rope between two points."""
    g = random.Random(seed + 9); b = Build("lantern_string"); p0, p1 = Vector(p0), Vector(p1)
    at = lambda t: p0.lerp(p1, t) - Vector((0, 0, sag * 4 * t * (1 - t))); b.tube([at(i / 16) for i in range(17)], .021, "straw", 4)
    for i in range(n):
        p = at((i + .5) / n); lan(b, p.x, p.y, p.z - .05, r * g.uniform(.85, 1.25), g.choice(kinds), LANS[(i + seed) % len(LANS)], .05, i % 2 == 0)
        if i % 3 == 1: glow(p.x, p.y, p.z - .7, 40)
    return b.done(block=False)


def lantern_mast(x, y, z=0.0, h=6.0, tiers=3, rz=0.0, seed=0):
    """Festival pole with cross arms, each carrying a pair of lanterns."""
    b = Build("mast")
    with b.at(x, y, z, rz):
        b.lathe([(.34, 0), (.34, .25), (.16, .35)], "stone_pale", 8); b.tube([(0, 0, .2), (0, 0, h)], [.10, .06], "wood_red", 8); b.lathe([(.12, h), (.16, h + .12), (.02, h + .4)], "gold", 8)
        for i in range(tiers):
            zz, w = h - .35 - i * 1.15, .75 + .22 * i; b.beam((-w, 0, zz), (w, 0, zz), .06, .07, "wood_red")
            for q in (-1, 1): lan(b, q * (w - .08), 0, zz - .15, .2, (i + seed) % 2, LANS[(i * 2 + seed) % 8], .12)
    return b.done()


def lantern_tower(x, y, z=0.0, tiers=5, r0=2.5):
    """The fair's landmark: an octagonal tower of lit panels, every eave hung with lanterns."""
    b = Build("tower_base")
    with b.at(x, y, z, math.pi / 8):
        c = r0 + 1.5; oct_ = lambda a: [(a / math.cos(math.pi / 8) * math.cos(k * math.pi / 4 + math.pi / 8), a / math.cos(math.pi / 8) * math.sin(k * math.pi / 4 + math.pi / 8)) for k in range(8)]
        for a, z0, z1 in ((c, -.1, .28), (c - .5, .2, .56)): b.prism(oct_(a - .05), z0, z1 - .07, "stone_dark"); b.prism(oct_(a), z1 - .07, z1, "stone_pale")
        b.prism(oct_(c - .84), .5, .565, "brick_grey.brick")
    b.done(walk=True, block=False)
    b = Build("tower"); zz = .56
    with b.at(x, y, z, math.pi / 8):
        for i in range(tiers):
            r, h = r0 * (1 - .15 * i), 2.15 - .16 * i; L = r * math.tan(math.pi / 8)
            for k in range(8):
                with b.at(rz=k * math.pi / 4):
                    b.tube([(L, -r, zz), (L, -r, zz + h)], .10, "wood_red", 8); painted_beam(b, -L, L, -r, zz + h - .32, .3)
                    b.box(-L, -r + .02, zz + .25, L, -r + .05, zz + h - .3, ("lan_gold", "paper", "lantern", "paper")[(i + k) % 4] if (i + k) % 2 else "paper")
                    for t in range(1, 4): b.box(-L + 2 * L * t / 4 - .02, -r - .02, zz + .25, -L + 2 * L * t / 4 + .02, -r + .02, zz + h - .3, "wood_red")
                    for t in (.35, .62): b.box(-L, -r - .02, zz + h * t - .02, L, -r + .02, zz + h * t + .02, "wood_red")
                    b.box(-L, -r - .05, zz, L, -r + .05, zz + .26, "wood_red")
                    R = r + .85; lan(b, R * math.tan(math.pi / 8) - .05, -R + .1, zz + h + .16, .19, (i + k) % 2, LANS[(i * 3 + k) % 8], .12, k % 2 == 0)
                    if i < 2: lan(b, 0, -R + .15, zz + h - .06, .17, 3, LANS[(i + k * 3) % 8], .08, False)
            top = i == tiers - 1; polyroof(b, 8, r + .9, zz + h - .02, 1.7 if top else 1.0, .3, .2, 1.0 if top else .55, "tile_green", "gold"); zz += h + .42
        with b.at(0, 0, zz + 2.1): b.blob(.36, "lan_gold", 1, 0, 3)
        lamp(b, 0, 0, zz + 2.1)
    b.done()
    for a in range(0, 360, 45): glow(x + math.cos(math.radians(a)) * (r0 + 1.6), y + math.sin(math.radians(a)) * (r0 + 1.6), z + 2.6, 110)


# ---------------------------------------------------------------- shops and stalls
def goods(b, x0, x1, y, z, kind, seed=0):
    """What a counter carries, in heaps large enough to read from above."""
    g = random.Random(seed + 21); n = max(2, int((x1 - x0) / .46))
    for i in range(n):
        x = x0 + (i + .5) * (x1 - x0) / n
        for row, dy in enumerate((-.22, .14)):
            with b.at(x + g.uniform(-.03, .03), y + dy, z, g.uniform(-.2, .2)):
                if kind == "fruit":
                    b.lathe([(.12, 0), (.20, .07), (.21, .12)], "straw", 10)
                    for k in range(6): 
                        with b.at(math.cos(k * 1.05) * .10, math.sin(k * 1.05) * .10, .14): b.blob(.065, ("cloth_red", "gold", "leaf_pale")[(i + row) % 3], 1, .1, 1)
                    with b.at(0, 0, .2): b.blob(.07, ("cloth_red", "gold", "leaf_pale")[(i + row) % 3], 1, .1, 1)
                elif kind == "china":
                    h = g.uniform(.2, .42); c = ("porcelain", "paint_blue", "porcelain", "paint_green")[(i * 2 + row) % 4]
                    if (i + row) % 3: b.lathe([(.06, 0), (.13, h * .45), (.12, h * .65), (.05, h * .85), (.07, h)], c, 12)
                    else:
                        for k in range(3): b.lathe([(.07, k * .06), (.16, k * .06 + .06)], c, 12)
                elif kind == "cloth":
                    c = ("cloth_red", "cloth_gold", "cloth_blue", "cloth_plum", "cloth_green", "cloth_pale")[(i + row * 2) % 6]
                    for k in range(2 + (i + row) % 2): b.tube([(-.17, 0, .07 + .13 * k), (.17, 0, .07 + .13 * k)], .07, ("cloth_gold", c)[k % 2], 9)
                elif kind == "food" and row == 0:
                    for k in range(2 + i % 3): b.lathe([(.19, k * .13), (.20, k * .13 + .02), (.20, k * .13 + .11), (.18, k * .13 + .12)], "straw" if k % 2 else "wood_pale", 14)
                elif kind == "food":
                    b.lathe([(.10, 0), (.17, .10), (.18, .13)], "porcelain", 12); b.blob(.12, "cloth_pale", .8, .2, 1)
                else:  # small wares: boxes, fans, masks
                    c = ("cloth_red", "gold", "paint_blue", "wood_pale", "cloth_plum")[(i + row * 2) % 5]; s = g.uniform(.10, .17); b.box(-s, -s * .7, 0, s, s * .7, g.uniform(.08, .22), c)


def shop(name, x, y, w, d, rz=0.0, h1=3.2, h2=2.6, bays=3, kind="ware", trim="wood_red", storeys=2, seed=0, awning=None, side="plaster", tile="tile", lift=0.5):
    """City shop: open painted front with counter and shelves, glazed upper storey behind a balcony."""
    podium(name, x, y, w + .5, d + 1.7, .16, rz); b = Build(name); bw = w / bays; f = -d / 2
    with b.at(x, y, .16, rz):
        b.box(-w / 2, d / 2 - .15, 0, w / 2, d / 2, h1, side); b.box(-w / 2, f + 2.2, 0, w / 2, f + 2.25, h1, "wood_pale")
        for q in (-1, 1):
            b.box(q * w / 2 - .1, f + .1, 0, q * w / 2 + .1, d / 2, h1, side); b.box(q * w / 2 - .14, f + .1, 0, q * w / 2 + .14, d / 2, .6, "stone.block")
            for k in range(3): yy = f + .3 + k * (d - .5) / 2; b.box(q * w / 2 - .13, yy - .08, .6, q * w / 2 + .13, yy + .08, h1, "wood")
            b.box(q * w / 2 - .13, f, h1 * .62, q * w / 2 + .13, d / 2, h1 * .62 + .12, "wood")
        b.box(-w / 2, f, h1 - .06, w / 2, d / 2, h1, "wood")
        for i in range(bays + 1): b.tube([(-w / 2 + i * bw, f, 0), (-w / 2 + i * bw, f, h1)], .13, trim, 10)
        painted_beam(b, -w / 2, w / 2, f, h1 - .48, .42, .14)
        for i in range(bays):
            a, c = -w / 2 + i * bw + .16, -w / 2 + (i + 1) * bw - .16; mid = i == bays // 2
            b.box(a, f + 2.12, .5, c, f + 2.2, h1 - .5, "paper")
            for k in range(3): b.box(a, f + 1.75, .8 + k * .62, c, f + 2.15, .84 + k * .62, "wood"); goods(b, a, c, f + 1.98, .84 + k * .62, ("china", "ware", kind)[(k + i) % 3], seed + i * 3 + k)
            if not mid: b.box(a, f + .15, 0, c, f + .75, .85, "wood_pale.plank"); b.box(a - .05, f + .08, .85, c + .05, f + .82, .93, "wood"); goods(b, a + .1, c - .1, f + .45, .93, kind, seed + i)
            lan(b, (a + c) / 2, f - .35, h1 - .5, .2, 3 if mid else 0, LANS[(i + seed) % 8], .35)
        lamp(b, 0, f + 1.2, 2.0); zz = h1
        for s in range(1, storeys):
            roof(b, w + 2.0, d + 2.0, zz - .05, .62, skirt=1.25, lift=.3, tile=tile); zz += .52; k = .35 * s
            storey(b, w - 2 * k, d - 2 * k, zz, h2, bays, frame=trim); painted_beam(b, -w / 2 + k, w / 2 - k, f + k - .09, zz + h2 - .3, .28)
            railing(b, w + .3 - k, d + .3 - k, zz - .02, .7, (0, 1), trim)
            for q in (-1, 1): lan(b, q * (w / 2 - .1), f - .35, zz + h2 - .1, .2, 1, LANS[(seed + s + q) % 8], .2)
            zz += h2
        e = .35 * (storeys - 1); roof(b, w - 2 * e + 1.8, d - 2 * e + 1.8, zz, 1.9 if d > 5 else 1.5, gable=1.2, lift=lift, tile=tile)
        signboard(b, 0, f - .22, h1 + (.55 if storeys > 1 else -.52), min(2.6, w * .4), .72, "gold", "paint_blue" if seed % 2 else "wood_dark")
        for q in (-1, 1):  # hanging shop signs
            b.beam((q * (w / 2 - .5), f, h1 - .55), (q * (w / 2 - .5), f - .95, h1 - .55), .05, .05, "wood")
            b.box(q * (w / 2 - .5) - .03, f - .9, h1 - 1.75, q * (w / 2 - .5) + .03, f - .45, h1 - .6, "wood_dark"); b.box(q * (w / 2 - .5) - .04, f - .82, h1 - 1.65, q * (w / 2 - .5) + .04, f - .53, h1 - .7, "gold" if q > 0 else "cloth_red")
    b.done(); c, s = math.cos(rz), math.sin(rz)
    for q in (-.3, .3): glow(x + c * q * w - s * (f - .7), y + s * q * w + c * (f - .7), 2.3, 110)


def awning(b, w, y0, y1, z0, z1, cloths, sag=.15):
    """Striped cloth sloping from the back (y1, z1) to the front (y0, z0)."""
    n, m = 12, 5; p = lambda i, j: (-w / 2 + w * i / n, y0 + (y1 - y0) * j / m, z0 + (z1 - z0) * j / m - sag * math.sin(math.pi * i / n) * .6 - sag * .5 * math.sin(math.pi * j / m))
    for i in range(n):
        vs = [p(i + k, j) for j in range(m + 1) for k in (0, 1)]; fs = [(2 * j, 2 * j + 1, 2 * j + 3, 2 * j + 2) for j in range(m)]; c = cloths[(i // 2) % len(cloths)]
        b.add(vs, fs + [f[::-1] for f in fs], c, True)
        a, e = p(i, 0), p(i + 1, 0); b.add([a, e, (e[0], e[1] - .02, e[2] - .2), ((a[0] + e[0]) / 2, a[1] - .02, a[2] - .3), (a[0], a[1] - .02, a[2] - .2)], [(0, 1, 2, 3, 4), (4, 3, 2, 1, 0)], cloths[(i // 2 + 1) % len(cloths)])


def booth(x, y, rz=0.0, kind="fruit", w=3.4, cloths=("cloth_red", "cloth_pale"), top="slope", seed=0, z=0.0):
    """Fair stall facing -Y. top: slope, gable or frame (a rack of lanterns for sale)."""
    b = Build("booth"); g = random.Random(seed + 3)
    with b.at(x, y, z, rz):
        b.box(-w / 2, -.5, 0, w / 2, .4, .82, "wood_pale.plank"); b.box(-w / 2 - .08, -.6, .82, w / 2 + .08, .48, .9, "wood")
        b.box(-w / 2 + .02, -.53, .12, w / 2 - .02, -.505, .74, cloths[0])
        n = round(w / .42); edge = lambda k: -w / 2 + .02 + (w - .04) * k / n
        for k in range(n): b.add([(edge(k), -.54, .74), (edge(k + 1), -.54, .74), (edge(k + .5), -.54, .40)], [(0, 2, 1)], cloths[1])  # a row of pennants
        for px in (-w / 2, w / 2):
            for py, h in ((-.7, 2.2), (1.2, 2.55 if top == "slope" else 2.2)): b.tube([(px, py, 0), (px, py, h)], .05, "wood_red" if top == "frame" else "bamboo", 7)
        if top == "slope": awning(b, w + .8, -1.25, 1.6, 2.2, 2.85, cloths)
        elif top == "gable":
            for q in (0, 1):
                with b.at(0, .25, 0, q * math.pi): awning(b, w + .7, -1.5, 0, 2.2, 3.1, cloths, .08)
            b.beam((-w / 2 - .4, .25, 3.1), (w / 2 + .4, .25, 3.1), .06, .06, "wood")
        else:
            for zz in (1.55, 2.0, 2.45, 2.9)[:4]:
                yy = .45 + (zz - 1.55) * .35; b.beam((-w / 2 - .1, yy, zz + .12), (w / 2 + .1, yy, zz + .12), .04, .04, "wood_red")
                for i in range(int(w / .5)): lan(b, -w / 2 + .28 + i * .5, yy - .06, zz + .05, g.uniform(.14, .19), g.randrange(4), LANS[g.randrange(8)], .05, i % 3 == 0)
            for px in (-w / 2, w / 2): b.beam((px, .3, 1.2), (px, 1.05, 3.2), .06, .06, "wood_red")
        if kind == "cloth":
            for i in range(5):
                a = -w / 2 + .15 + i * (w - .3) / 5; c = ("cloth_red", "cloth_gold", "cloth_blue", "cloth_plum", "cloth_green")[(i + seed) % 5]
                vs = [(a + (w - .6) / 5 * k / 4, 1.1 + .05 * math.sin(k * 2 + j), 2.3 - 1.4 * j / 5) for j in range(6) for k in range(5)]; fs = [(j * 5 + k, j * 5 + k + 1, j * 5 + k + 6, j * 5 + k + 5) for j in range(5) for k in range(4)]
                b.add(vs, fs + [f[::-1] for f in fs], c, True)
        goods(b, -w / 2 + .1, w / 2 - .1, -.05, .9, kind, seed)
        for q in (-1, 1): lan(b, q * (w / 2 - .15), -.95, 2.1, .16, seed % 2, LANS[(seed + q) % 8], .12)
    b.done(); c, s = math.cos(rz), math.sin(rz); glow(x + s * 1.0, y - c * 1.0, z + 1.8, 55)


def parasol(x, y, z=0.0, r=1.35, h=2.5, cloth="cloth_red", trim="cloth_gold", kind=None, seed=0):
    """Oil-paper umbrella over a small round table or a pedlar's box."""
    b = Build("parasol"); n = 16
    with b.at(x, y, z, seed):
        b.tube([(0, 0, 0), (0, 0, h + .15)], .035, "bamboo", 7); rings = ((.06, h), (r * .5, h - .22), (r * .86, h - .47), (r, h - .6)); p = lambda k, q, dz=0: (rings[q][0] * math.cos(k * math.tau / n), rings[q][0] * math.sin(k * math.tau / n), rings[q][1] + dz)
        for q in range(3):
            fs = [(k, (k + 1) % n, n + (k + 1) % n, n + k) for k in range(n)]; b.add([p(k, q) for k in range(n)] + [p(k, q + 1) for k in range(n)], fs + [f[::-1] for f in fs], trim if q == 1 else cloth)
        for k in range(n): b.beam(p(k, 0, .02), p(k, 3, .02), .032, .02, "wood_dark")
        b.lathe([(.05, h - .02), (.085, h + .06), (.055, h + .13), (.015, h + .27)], "wood_dark", 9)
        if kind:
            b.box(-.6, -.42, .5, .6, .42, .62, "wood"); [b.box(i * .5 - .04, j * .34 - .04, 0, i * .5 + .04, j * .34 + .04, .5, "wood_dark") for i in (-1, 1) for j in (-1, 1)]; goods(b, -.55, .55, 0, .62, kind, seed)
    return b.done()


def noodle_stove(x, y, z=0.0, rz=0.0):
    """Brick stove with a wok, a steamer tower and fire in the mouth."""
    b = Build("stove")
    with b.at(x, y, z, rz):
        b.box(-.95, -.45, 0, .95, .45, .8, "brick_grey.block"); b.box(-1.0, -.5, .8, 1.0, .5, .88, "stone_pale")
        b.box(-.7, -.47, .12, -.25, -.44, .5, "lan_gold"); b.box(.25, -.47, .12, .7, -.44, .5, "lan_gold")
        with b.at(-.48, 0, .88): b.lathe([(.38, 0), (.42, .08), (.36, .08), (.2, .02)], "iron", 16); b.lathe([(.33, .05), (.33, .06)], "cloth_pale", 14)
        with b.at(.48, 0, .88):
            for k in range(5): b.lathe([(.32, k * .17), (.33, k * .17 + .02), (.33, k * .17 + .14), (.30, k * .17 + .16)], "straw" if k % 2 else "wood_pale", 16)
        lamp(b, 0, -.6, .5, "fire")
    return b.done()


def notice_board(x, y, rz=0.0, z=0.0, w=2.8):
    """Roofed board with one large sealed sheet and a few loose bills, all without writing."""
    b = Build("notice"); g = random.Random(4)
    with b.at(x, y, z, rz):
        for q in (-1, 1):
            b.lathe([(.01, 0), (.01, .01)], "stone", 4); b.box(q * w / 2 - .2, -.2, 0, q * w / 2 + .2, .2, .3, "stone_pale"); b.tube([(q * w / 2, 0, .2), (q * w / 2, 0, 2.75)], .09, "wood_red", 8)
        b.box(-w / 2, -.04, .85, w / 2, .04, 2.4, "wood"); b.box(-w / 2 + .1, -.06, .95, w / 2 - .1, -.04, 2.3, "wood_dark")
        b.box(-.68, -.085, 1.0, .68, -.06, 2.27, "cloth_pale"); b.box(.34, -.1, 1.12, .55, -.085, 1.33, "cloth_red")
        for cx, cz, turn, paper in ((-1.0, 1.80, .10, "cloth_gold"), (-1.02, 1.26, -.08, "cloth_pale"), (1.0, 1.84, -.09, "cloth_pale"), (1.03, 1.28, .11, "cloth_gold")):
            with b.at(cx, -.075, cz, 0, 1, 0, turn): b.box(-.20, -.012, -.23, .20, 0, .23, paper)
        with b.at(0, 0, 2.7): roof(b, w + .9, 1.1, 0, .45, gable=0, lift=.12, pitch=.18)
        for q in (-1, 1): lan(b, q * (w / 2 + .28), -.2, 2.5, .17, 3, "lan_gold", .1)
    b.done(); glow(x + math.sin(rz) * 1.0, y - math.cos(rz) * 1.0, z + 2.1, 40)


def paifang(x, y, rz=0.0, w=(3.0, 5.0, 3.0), h=5.0, tile="tile_green", stone=False, name="paifang", z=0.0):
    """Memorial gateway across a road: four posts, three passages, a roof over each. Runs along X before rotation."""
    b = Build(name); xs = [-w[1] / 2 - w[0], -w[1] / 2, w[1] / 2, w[1] / 2 + w[2]]; post = "stone_pale" if stone else "wood_red"
    with b.at(x, y, z, rz):
        for i, px in enumerate(xs):
            hh = h if i in (1, 2) else h - 1.0; b.tube([(px, 0, 0), (px, 0, hh)], .2, post, 12)
            b.box(px - .28, -.75, 0, px + .28, .75, .55, "stone_pale"); [b.lathe([(.01, 0), (.01, .01)], "stone", 4)]
            for q in (-1, 1):
                with b.at(px, q * .5, .55, 0, 1, math.pi / 2): b.lathe([(.01, -.1), (.36, -.1), (.36, .1), (.01, .1)], "stone_pale", 14)
        for i in range(3):
            a, c = xs[i] + .18, xs[i + 1] - .18; hh = h if i == 1 else h - 1.0
            for k, dz in enumerate((-.45, -1.5)): (painted_beam(b, a, c, 0, hh + dz, .4, .26) if not stone else b.box(a, -.16, hh + dz, c, .16, hh + dz + .4, "stone"))
            with b.at(rz=math.pi): (painted_beam(b, -c, -a, 0, hh - .45, .4, .28) if not stone else None)
            b.box(a, -.06, hh - 1.1, c, .06, hh - .45, "paint_green" if not stone else "stone_pale")
            if i == 1: signboard(b, 0, -.14, hh - 1.12, 2.3, .7, "gold", "paint_blue"); 
            n = max(3, round((c - a) / .55))
            for k in range(n):  # bracket sets
                px = a + (k + .5) * (c - a) / n
                for s in range(3): b.box(px - .10 - .05 * s, -.18 - .13 * s, hh - .03 + s * .14, px + .10 + .05 * s, .18 + .13 * s, hh + .07 + s * .14, ("paint_blue", "paint_green")[(k + s) % 2])
            with b.at((a + c) / 2, 0, hh + .4): roof(b, c - a + (1.5 if i == 1 else .7), 1.7, 0, .72, gable=.35, lift=.3, pitch=.2, tile=tile)
    return b.done()


# ---------------------------------------------------------------- mirrors and small lights
def disc(b, x, y, z, r, rz=0.0, face="mirror", tilt=0.0):
    """Round bronze mirror standing upright, face towards -Y."""
    with b.at(x, y, z, rz, 1, math.pi / 2 + tilt):
        b.lathe([(r * .97, -.035), (r, -.02), (r, .05), (r * .9, .06)], "bronze", 32); b.lathe([(r * .86, .05), (r * .86, .075)], face, 32)
        for k in range(16): b.tube([(math.cos(k * math.tau / 16) * r * .95, math.sin(k * math.tau / 16) * r * .95, .05), (math.cos(k * math.tau / 16) * r * .95, math.sin(k * math.tau / 16) * r * .95, .075)], r * .035, "gold", 6)


def alley_mirrors(x, y0, y1, n):
    """Small mirrors hung at odd heights on a wall that faces +X; they catch the light of the fair."""
    g = random.Random(5); b = Build("alley_mirror")
    for i in range(n):
        y, z, r = y0 + (y1 - y0) * (i + .5) / n + g.uniform(-.2, .2), g.uniform(1.75, 3.0), g.uniform(.34, .56)
        disc(b, x + .06, y, z, r, Q + g.uniform(-.2, .2), "mirror_cold", -.12); b.tube([(x + .03, y, z + r), (x, y, z + r + .3)], .012, "cloth_red", 4)
        
    return b.done(block=False)


def river_lanterns(points, z):
    """Lotus lamps adrift on round leaves; the leaf keeps the flower apart from its own reflection."""
    b = Build("lotus_lamp")
    for x, y, i in points:
        with b.at(x, y, z, i):
            c = LANS[(i * 3) % 7]; b.lathe([(.46, .0), (.50, .04), (.0, .05)], "leaf", 14); b.lathe([(.07, .05), (.11, .26)], c, 8); lamp(b, 0, 0, .15)
            for k in range(12): b.leaf((0, 0, .05), (math.cos(k * .52), math.sin(k * .52), .25 + .5 * (k % 2)), .33, .19, "blossom" if k % 2 else c, -.1)
        glow(x, y, z + .45, 5, mirrored=False)
    return b.done(block=False)


def lantern_gate(x, y, rz=0.0, w=6.4, h=4.2, z=0.0):
    """Festival gateway over a road: painted beams and a stepped crown of framed lantern rows with a moon lamp on top."""
    b = Build("lantern_gate"); f = -.35
    with b.at(x, y, z, rz):
        for q in (-1, 1):
            for dy in (f, -f): b.tube([(q * w / 2, dy, 0), (q * w / 2, dy, h)], .09, "wood_red", 8)
            b.box(q * w / 2 - .3, -.6, 0, q * w / 2 + .3, .6, .4, "stone_pale"); [b.beam((q * w / 2, f, zz), (q * w / 2, -f, zz), .06, .06, "wood_red") for zz in (1.2, 2.2, 3.2)]
        painted_beam(b, -w / 2 - .3, w / 2 + .3, f, h - .3, .4, .14); painted_beam(b, -w / 2, w / 2, f, h - 1.15, .3, .12)
        for i in range(7): lan(b, -w / 2 + .7 + i * (w - 1.4) / 6, f - .05, h - 1.2, .20, 3 if i % 2 else 0, LANS[i % 8], .08, i % 2 == 0)
        zz = h + .1
        for row, (part, n) in enumerate(((1.0, 7), (.62, 4), (.27, 1))):  # each tier is a frame with its own posts, beam and tiled edge
            half = w / 2 * part; tall = (1.0, .95, 1.15)[row]
            for q in (-1, 1): b.box(q * half - .06, f - .06, zz, q * half + .06, f + .06, zz + tall, "wood_red")
            b.box(-half - .22, f - .24, zz + tall, half + .22, f + .24, zz + tall + .10, "gold"); b.box(-half - .14, f - .16, zz + tall + .10, half + .14, f + .16, zz + tall + .2, "tile_green")
            for i in range(n if row < 2 else 0): lan(b, -half + (i + .5) * 2 * half / n, f - .02, zz + tall - .04, .25, (0, 1)[(i + row) % 2], ("lantern", "lan_gold")[(i + row) % 2], .10, i % 2 == 0)
            if row == 2:
                with b.at(0, f - .02, zz + tall / 2, 0, 1, math.pi / 2): b.lathe([(.46, -.10), (.50, -.04), (.50, .04), (.46, .10)], "gold", 28); b.lathe([(.43, .105), (.42, .12)], "lan_gold", 28)
            zz += tall + .2
        with b.at(0, f, zz): b.lathe([(.12, 0), (.18, .12), (.08, .26), (.02, .5)], "gold", 10)
    b.done()
    for q in (-1, 1): glow(x + math.cos(rz) * q * 1.6 + math.sin(rz) * .9, y + math.sin(rz) * q * 1.6 - math.cos(rz) * .9, z + 3.0, 60)


def mat_wares(x, y, rz=0.0, kind="china", cloth="cloth_blue", seed=0, w=2.4):
    """Pedlar's wares laid out on a cloth on the ground, with a small lamp."""
    b = Build("wares")
    with b.at(x, y, 0, rz):
        b.box(-w / 2, -.7, 0, w / 2, .7, .04, cloth); b.box(-w / 2 + .08, -.62, .03, w / 2 - .08, .62, .05, "cloth_pale")
        if kind == "china":  # few and large: tall vases behind, open bowls in front
            for i in range(4):
                h, r = (.66, .50, .60, .46)[(i + seed) % 4], .20
                with b.at(-w / 2 + .42 + i * (w - .84) / 3, .28, .05): b.lathe([(r * .5, 0), (r * .92, h * .3), (r, h * .48), (r * .5, h * .78), (r * .4, h * .88), (r * .66, h), (.0, h * .97)], ("porcelain", "paint_blue", "porcelain", "paint_green")[i], 16); b.lathe([(r * 1.0, h * .38), (r * 1.03, h * .48), (r * .95, h * .57)], ("paint_blue", "porcelain", "paint_blue", "porcelain")[i], 16)
            for i in range(4):
                with b.at(-w / 2 + .38 + i * (w - .76) / 3, -.28, .05): b.lathe([(.09, 0), (.10, .04), (.22, .15), (.23, .17), (.19, .15), (.0, .05)], ("paint_green", "porcelain", "paint_blue", "porcelain")[(i + seed) % 4], 16)
        else: goods(b, -w / 2 + .15, w / 2 - .15, -.25, .05, kind, seed); goods(b, -w / 2 + .15, w / 2 - .15, .3, .05, kind, seed + 1)
        b.box(w / 2 + .15, .1, 0, w / 2 + .55, .5, .4, "wood"); b.tube([(-w / 2 - .1, .7, 0), (-w / 2 - .1, .7, 1.7)], .03, "bamboo", 6); b.beam((-w / 2 - .1, .7, 1.65), (-w / 2 + .3, .5, 1.65), .03, .03, "bamboo"); lan(b, -w / 2 + .28, .5, 1.55, .15, 1, "lan_gold", .08)
    b.done(); glow(x, y - .2, 1.5, 22)


def bridge(x, y, rz, span, width, rise, z=0.0):
    """The kit's arch bridge with a string course that closes the gap between deck and side wall."""
    arch_bridge(x, y, rz, span, width, rise, z); b = Build("bridge_trim"); top = lambda t: z + rise * math.sin(math.pi * t) ** .85
    with b.at(x, y, 0, rz):
        for q in (-1, 1):
            for i in range(24): b.beam((-span / 2 + span * i / 24, q * (width / 2 + .03), top(i / 24) - .22), (-span / 2 + span * (i + 1) / 24, q * (width / 2 + .03), top((i + 1) / 24) - .22), .12, .5, "stone_pale")
    return b.done()


def pinwheels(x, y, z=0.0, seed=0, rz=Q / 2):
    """Fair rack with three rows of big four-bladed paper pinwheels, turned to the viewer."""
    b = Build("pinwheels"); g = random.Random(seed); w, r = 2.3, .38; hues = ("cloth_red", "cloth_gold", "cloth_blue", "cloth_green", "cloth_red", "cloth_plum", "cloth_gold", "cloth_red")
    with b.at(x, y, z, rz):
        for q in (-1, 1): b.beam((q * w / 2, -.35, 0), (q * w / 2, 0, 2.3), .07, .07, "wood"); b.beam((q * w / 2, .4, 0), (q * w / 2, 0, 2.1), .06, .06, "wood")
        i = 0
        for zz, n in ((.62, 3), (1.36, 2), (2.10, 3)):
            dy = -.35 * (1 - zz / 2.3); b.beam((-w / 2 - .1, dy, zz), (w / 2 + .1, dy, zz), .05, .05, "wood")
            for k in range(n):
                cx, f, turn = (k - (n - 1) / 2) * .80, dy - .10, g.uniform(0, Q); hue = hues[i % 8]; i += 1; pt = lambda q, a, d: (cx + q * math.cos(a), f - d, zz + q * math.sin(a))
                for m in range(4):  # a square of paper cut at the corners: the coloured blade bulges forward, its pale underside shows behind it
                    a = turn + m * Q; b.add([pt(.01, a, .02), pt(r * .74, a - .10, .03), pt(r, a + .52, .05), pt(r * .62, a + .80, .12)], [(0, 1, 2, 3)], hue); b.add([pt(.01, a, .01), pt(r * .62, a + .80, .11), pt(r * .70, a + 1.30, .0)], [(0, 1, 2)], "cloth_pale")
                with b.at(cx, f - .10, zz): b.blob(.055, "gold", 1, 0, 1)
    return b.done()


# ---------------------------------------------------------------- the minister's mansion
PALETTE.update({"moon_gold": ((1.0, .78, .40), .5), "moon_violet": ((.62, .42, 1.0), .5), "needle": ((.022, .062, .036), .8), "needle_pale": ((.045, .100, .050), .8), "carved": ((.30, .31, .30), .8)})
EMIT.update({"moon_gold": 2.2, "moon_violet": 2.2})


def tall_wall(points, h=4.4, th=.6, name="wall", face="brick_grey.block"):
    """High grey brick wall: stone plinth, a carved band under the eaves, tiled coping that ends in a pier wherever the wall turns."""
    b = Build(name); last = len(points) - 2
    for i, ((x0, y0), (x1, y1)) in enumerate(zip(points, points[1:])):
        L = math.hypot(x1 - x0, y1 - y0); e0, e1 = -.25 if i else .45, -.25 if i < last else .45
        if i: wall_pier(x0, y0, h + 1)
        with b.at(x0, y0, 0, math.atan2(y1 - y0, x1 - x0)):
            b.box(-th / 2, -th / 2, 0, L + th / 2, th / 2, h, face); b.box(-th / 2 - .1, -th / 2 - .1, 0, L + th / 2 + .1, th / 2 + .1, .7, "stone_pale.block")
            for k, (z0, z1) in enumerate(((h - .62, h - .5), (h - .3, h - .18), (h - .18, h))): e = .05 + .05 * k; b.box(-th / 2 - e, -th / 2 - e, z0, L + th / 2 + e, th / 2 + e, z1, "carved")
            with b.at((L + e1 - e0) / 2, 0, h): roof(b, L + e0 + e1, th + 1.1, 0, .5, gable=0, lift=0, pitch=.24)
    return b.done()


def wall_pier(x, y, h, w=1.3):
    """Square brick pier under a small tiled tent roof, for the place where tall_wall turns: it stands above the wall and swallows the open ends of the coping."""
    b = Build("wall_pier"); e = w / 2
    with b.at(x, y, 0):
        b.box(-e, -e, 0, e, e, h + .3, "brick_grey.block"); b.box(-e - .1, -e - .1, 0, e + .1, e + .1, .76, "stone_pale.block"); b.box(-e - .08, -e - .08, h + .14, e + .08, e + .08, h + .36, "carved")
        polyroof(b, 4, e + .45, h + .42, .80, .10, .2, finial="tile_ridge")
    return b.done()


def stone_lion(x, y, rz=0.0, z=0.0, s=1.0, eye="moon_gold", cub=False):
    """Seated guardian lion on a carved pedestal, facing -Y before rotation."""
    b = Build("lion"); body = "stone_pale"
    ball = lambda px, py, pz, r, sq=1.0, rough=.08, m=body: (b.at(px, py, pz), b.blob(r, m, sq, rough, 3, 3), b.stack.pop())
    with b.at(x, y, z, rz, s):
        b.box(-.75, -1.0, 0, .75, 1.0, .22, "stone.block"); b.box(-.62, -.86, .22, .62, .86, .95, "carved"); b.box(-.72, -.97, .95, .72, .97, 1.12, "stone_pale")
        for q in (-1, 1): b.box(-.45, q * .87 - .02, .36, .45, q * .87 + .02, .82, "stone_pale"); b.box(q * .63 - .02, -.62, .36, q * .63 + .02, .62, .82, "stone_pale")
        with b.at(0, 0, 1.12):
            ball(0, .42, .42, .50, .95); ball(0, .12, .72, .44, 1.15); ball(0, -.12, .98, .42, 1.1)
            for q in (-1, 1):
                ball(q * .34, .40, .30, .32, 1.0); b.tube([(q * .27, -.36, 1.0), (q * .29, -.50, .5), (q * .29, -.54, .10)], [.20, .15, .15], body, 10); ball(q * .29, -.62, .10, .19, .6); ball(q * .42, .02, .12, .2, .6)
            # head: broad muzzle over an open mouth, heavy brows, small ears; a collar with a bell
            ball(0, -.30, 1.54, .43, .95, .03); ball(0, -.74, 1.55, .14, .8, 0); b.box(-.27, -.86, 1.14, .27, -.40, 1.36, "stone_dark"); ball(0, -.70, 1.08, .25, .42, .02)
            for q in (-1, 1):
                ball(q * .16, -.70, 1.42, .19, .68, .02); ball(q * .29, -.50, 1.33, .18, 1.0, .02); ball(q * .10, -.84, 1.52, .070, .8, 0); b.box(q * .20 - .035, -.90, 1.18, q * .20 + .035, -.83, 1.30, body)
                ball(q * .18, -.69, 1.68, .092, 1, 0, eye); ball(q * .17, -.68, 1.82, .13, .55, .03); ball(q * .31, -.58, 1.77, .11, .6, .03); ball(q * .44, -.22, 1.84, .13, .85, .03)
            b.tube([(.47 * math.cos(a), -.12 + .49 * math.sin(a), 1.06 + .12 * math.sin(a)) for a in (math.pi * (1 + k / 12) for k in range(13))], .055, "stone", 8); ball(0, -.68, .86, .12, 1.05, 0, "stone"); b.box(-.10, -.79, .83, .10, -.70, .86, "stone_dark")
            for ring, (rr, zz, n) in enumerate(((.44, 1.62, 9), (.50, 1.36, 10), (.46, 1.10, 9), (.34, 1.86, 7))):  # curls of the mane
                for k in range(n):
                    a = math.pi * (-.12 + 1.24 * k / (n - 1)); ball(math.cos(a) * rr, -.14 + math.sin(a) * rr * .85, zz, .13, 1, .05)
            b.tube([(0, .85, .3), (0, 1.0, .7), (0, .86, 1.05)], [.10, .15, .05], body, 8); ball(0, .5, .95, .16, 1.1); ball(0, .38, 1.25, .13, 1)
            if cub: ball(-.29, -.68, .24, .17, .8); ball(-.29, -.80, .36, .11, 1, .05)
            else: ball(.29, -.70, .22, .20, 1, .02, "carved")
    b.done()


def spirit_screen(x, y, rz=0.0, w=9.0, h=4.2, z=0.0):
    """Free-standing screen wall: stone base, framed face with a carved roundel, tiled roof, lower wings."""
    b = Build("spirit_screen")
    with b.at(x, y, z, rz):
        for cx, ww, hh in ((0, w * .62, h), (-w * .415, w * .19, h - .7), (w * .415, w * .19, h - .7)):
            th = .62 if cx else .84
            with b.at(cx):
                b.box(-ww / 2 - .16, -th / 2 - .22, 0, ww / 2 + .16, th / 2 + .22, .3, "stone_pale"); b.box(-ww / 2 - .06, -th / 2 - .10, .3, ww / 2 + .06, th / 2 + .10, .85, "carved"); b.box(-ww / 2 - .14, -th / 2 - .18, .85, ww / 2 + .14, th / 2 + .18, 1.0, "stone_pale")
                b.box(-ww / 2, -th / 2, 1.0, ww / 2, th / 2, hh, "brick_grey.block")
                for s in (-1, 1):
                    with b.at(rz=0 if s < 0 else math.pi):
                        b.box(-ww / 2 + .22, -th / 2 - .05, 1.2, ww / 2 - .22, -th / 2, hh - .42, "plaster" if cx else "wood_red")
                        for q in (-1, 1): b.box(q * (ww / 2 - .16) - .1, -th / 2 - .1, 1.0, q * (ww / 2 - .16) + .1, -th / 2, hh, "stone_pale")
                        b.box(-ww / 2, -th / 2 - .1, hh - .42, ww / 2, -th / 2, hh - .24, "carved")
                        if not cx:
                            c = (1.2 + hh - .42) / 2
                            with b.at(0, -th / 2 - .05, c, 0, 1, math.pi / 2):
                                b.lathe([(.98, 0), (1.0, .10), (.86, .12), (.84, .07), (.1, .06)], "tile_green", 32); b.lathe([(.80, .05), (.76, .09), (.1, .08)], "gold", 28)
                                for k in range(8): 
                                    with b.at(math.cos(k * .785) * .48, math.sin(k * .785) * .48, .10): b.blob(.17, "tile_green" if k % 2 else "gold", .5, .3, 2)
                                with b.at(0, 0, .12): b.blob(.24, "gold", .5, .2, 2)
                            for qx in (-1, 1):
                                for z0, zd in ((1.2, 1), (hh - .42, -1)): b.add([(qx * (ww / 2 - .22), -th / 2 - .09, z0), (qx * (ww / 2 - 1.2), -th / 2 - .09, z0), (qx * (ww / 2 - .22), -th / 2 - .09, z0 + zd * .8)], [(0, 1, 2)], "tile_green")
                with b.at(0, 0, hh): roof(b, ww + (.9 if not cx else .5), th + 1.3, 0, .62, gable=.3, lift=.22, pitch=.2)
    return b.done()


def great_gate(x, y, w=13.0, d=7.0, base=1.0, h=5.0):
    """Five-bay mansion gate: open porch, three red studded doors, painted beams, plaque, lanterns. Faces -Y."""
    podium("gate", x, y, w + 2.2, d + 2.6, base); flight("gate_stairs", x, y - d / 2 - 1.3, 0, 7.4, 4, base, base / 5, .45, 0, [(0, base), (-.1, base), (-1.8, base / 5 + .03), (-2.1, .08)]).done(); b = Build("great_gate"); bw = w / 5; f, m = -d / 2, -d / 2 + 1.25
    with b.at(x, y, base):
        for q in (-1, 1): b.box(q * w / 2 - .22, m, 0, q * w / 2 + .22, d / 2, h, "brick_grey.block"); b.box(q * w / 2 - .22, f, 0, q * w / 2 + .22, m, h, "brick_grey.block")
        b.box(-w / 2, d / 2 - .2, 0, w / 2, d / 2, h, "brick_grey.block")
        for i in range(6):
            px = -w / 2 + i * bw
            for yy in (f, m): b.tube([(px, yy, 0), (px, yy, h)], .19, "wood_red", 14); b.lathe([(.01, 0), (.01, .01)], "stone", 4)
            with b.at(px, f, 0): b.lathe([(.34, 0), (.30, .16), (.22, .2)], "stone_pale", 12)
        for i in range(5):
            a, c = -w / 2 + i * bw + .19, -w / 2 + (i + 1) * bw - .19
            for yy in (f, m): painted_beam(b, a, c, yy, h - .5, .46, .2)
            painted_beam(b, a, c, f, h - .92, .26, .12); b.box(a, m - .05, h - 1.35, c, m + .05, h - .5, "wood_red")
            if 1 <= i <= 3:  # pair of leaves with gold studs and ring handles
                b.box(a, m - .14, 0, c, m + .1, .26, "stone_pale")
                for q in (0, 1):
                    l, r_ = a + q * (c - a) / 2 + .03, a + (q + 1) * (c - a) / 2 - .03; b.box(l, m - .08, .26, r_, m + .02, h - 1.35, "door_red")
                    for u in range(4):
                        for v in range(7):
                            with b.at(l + (u + .5) * (r_ - l) / 4, m - .08, .55 + v * (h - 2.0) / 7): b.blob(.055, "gold", 1, 0, 1)
                    hx = r_ - .16 if q == 0 else l + .16
                    with b.at(hx, m - .13, 1.35, 0, 1, math.pi / 2): b.lathe([(.12, 0), (.10, .06)], "gold", 12)
                    b.tube([(hx + .1 * math.sin(k), m - .2, 1.22 + .1 * math.cos(k)) for k in (j * .7 for j in range(10))], .018, "gold", 5, False)
                for q in (.3, .7): 
                    with b.at(a + (c - a) * q, m - .1, h - 1.12, 0, 1, math.pi / 2): b.lathe([(.13, 0), (.13, .12), (.05, .14)], "gold", 6)
            else: b.box(a, m - .06, 0, c, m + .06, h - 1.35, "door_red"); b.box(a + .25, m - .1, .9, c - .25, m - .05, h - 1.7, "plaster"); b.box(a, m - .1, 0, c, m, .7, "stone.block")
            lan(b, (a + c) / 2, f - .25, h - .8, .36 if i == 2 else .3, 0, "lantern", .5)
            for k in range(4):  # bracket sets under the eaves
                px = -w / 2 + (i + (k + .5) / 4) * bw
                for s in range(3): b.box(px - .12 - .06 * s, f - .12 - .16 * s, h - .02 + .15 * s, px + .12 + .06 * s, f + .3, h + .1 + .15 * s, ("paint_blue", "paint_green")[(k + s) % 2])
        b.box(-w / 2, f, h - .05, w / 2, d / 2, h, "wood_red"); signboard(b, 0, f - .12, h - .5, 3.0, 1.0, "gold", "paint_blue")
        with b.at(0, 0, .42): roof(b, w + 2.6, d + 2.4, h, 3.2, gable=2.1, lift=.75, pitch=.28)
    b.done()
    for i in range(5): glow(x - w / 2 + (i + .5) * bw, y - d / 2 - .4, base + 2.6, 55)


PALETTE["door_red"] = ((.36, .035, .022), .45)


def side_door(x, y, rz=0.0):
    """Servants' door in a deep recess of the high wall, one leaf ajar and a thin pale light behind it. Faces -Y."""
    b = Build("side_door")
    with b.at(x, y, 0, rz):
        for q in (-1, 1): b.box(q * 1.05 - .25, -.75, 0, q * 1.05 + .25, .3, 2.75, "brick_grey.block"); b.box(q * 1.05 - .3, -.8, 0, q * 1.05 + .3, .3, .4, "stone_pale")
        b.box(-1.3, -.75, 2.45, 1.3, .3, 2.85, "carved"); b.box(-.8, -.34, 0, .8, -.3, 2.45, "mirror_light"); b.box(-.8, -.6, 0, .8, .1, .14, "stone_pale")
        b.box(-.8, -.44, .14, -.02, -.36, 2.45, "wood_dark")
        with b.at(.8, -.42, 0, -.95): b.box(-.78, -.04, .14, 0, .04, 2.45, "wood_dark"); b.box(-.7, -.06, 1.1, -.62, .06, 1.25, "bronze")
        with b.at(0, -.35, 2.85): roof(b, 3.4, 1.9, 0, .62, gable=.4, lift=.25, pitch=.2)
    b.done(); glow(x + math.sin(rz) * .9, y - math.cos(rz) * .9, 1.2, 22, (.45, 1.0, .72), .15)


PALETTE["mirror_light"] = ((.35, .9, .62), .5); EMIT["mirror_light"] = 1.0


def cypress(x, y, z=0.0, h=7.0, r=1.3, seed=0):
    """Old cypress: dense dark flame of upswept sprays on a fluted trunk."""
    g = random.Random(seed + int(x * 5 + y * 9)); b = Build("tree_cypress")
    with b.at(x, y, z, g.uniform(0, 6)):
        lean = g.uniform(-.25, .25); b.tube([(lean * t * t, 0, h * .92 * t) for t in (0, .2, .45, .7, 1)], [.30, .24, .17, .1, .03], "bark", 9)
        for i in range(int(h * 15)):
            t = .07 + .93 * (i + g.random()) / (h * 15); a = i * 2.4; w = r * (min(1, (t + .02) * 5) ** .5) * (1 - t) ** .62 * g.uniform(.7, 1.25) + .06; c = Vector((lean * t * t, 0, h * t)); d = Vector((math.cos(a), math.sin(a), .75))
            tip = c + Vector((math.cos(a) * w, math.sin(a) * w, w * .75 + .1)); b.tube([c, tip], [.03, .008], "bark", 4)
            for k in range(26):
                p = c.lerp(tip, g.uniform(.45, 1.02)) + Vector((g.gauss(0, .12), g.gauss(0, .12), g.gauss(0, .12))); b.leaf(p, d + Vector((g.uniform(-.6, .6), g.uniform(-.6, .6), g.uniform(0, 1.0))), .32, .10, "needle" if g.random() < .68 else "needle_pale", 0)
    return b.done()


def water_vat(x, y, z=0.0, moon="moon_gold", crescent=False):
    """Bronze fire vat brimful of water with a moon lying in it."""
    b = Build("vat")
    with b.at(x, y, z):
        b.lathe([(.5, 0), (.5, .12), (.42, .16)], "stone_pale", 16); b.lathe([(.40, .14), (.62, .4), (.72, .75), (.66, .98), (.74, 1.04), (.74, 1.1), (.62, 1.1), (.6, .98)], "bronze", 24); b.lathe([(.61, 1.0), (.61, 1.02)], "water", 24)
        for q in (-1, 1): b.tube([(q * .74, 0, .8), (q * .86, 0, .7), (q * .74, 0, .58)], .03, "gold", 6)
        n = 20; arc = [(math.cos(k * math.tau / n) * .26, math.sin(k * math.tau / n) * .26) for k in range(n)]
        if crescent: arc = [(math.cos(t) * .28, math.sin(t) * .28) for t in (-1.9 + 3.8 * k / 14 for k in range(15))] + [(math.cos(t) * .26 - .13 + .0, math.sin(t) * .265) for t in (1.75 - 3.5 * k / 12 for k in range(13))]
        b.prism([(px + .06, py) for px, py in arc], 1.02, 1.035, moon)
    return b.done()


def sedan_chair(x, y, z=0.0, rz=0.0):
    """Official's closed sedan chair, set down with its poles on the ground."""
    b = Build("sedan")
    with b.at(x, y, z, rz):
        b.box(-.62, -.6, .1, .62, .6, .3, "wood_dark"); b.box(-.58, -.56, .3, .58, .56, 1.75, "cloth_green")
        for i in (-1, 1):
            for j in (-1, 1): b.box(i * .58 - .05, j * .56 - .05, .1, i * .58 + .05, j * .56 + .05, 1.8, "wood_red")
        b.box(-.42, -.6, .3, .42, -.555, 1.65, "cloth_red"); b.box(-.45, -.62, 1.55, .45, -.56, 1.75, "gold"); b.box(.575, -.3, .95, .6, .3, 1.45, "gold"); b.box(.59, -.25, 1.0, .61, .25, 1.4, "wood_dark")
        for q in (-1, 1): b.beam((q * .70, -2.1, .62), (q * .70, 2.1, .62), .07, .07, "wood_red"); b.box(-.05, q * 1.95 - .05, .56, .05, q * 1.95 + .05, .66, "wood")
        for q in (-1, 1): b.beam((-.8, q * 1.95, .62), (.8, q * 1.95, .62), .06, .06, "wood_red")
        polyroof(b, 4, .82, 1.8, .55, .16, .16, finial="gold", tile="cloth_green", ridge="gold")
    return b.done()


def beast_head(b, metal_="bronze"):
    """Bronze beast's head on a round boss, facing -y, mouth open for a spout; about .9 m across."""
    def ball(px, py, pz, r, sq=1.0, m=metal_):
        with b.at(px, py, pz): b.blob(r, m, sq, .03, 3, 3)
    with b.at(0, 0, 0, 0, 1, Q): b.lathe([(.46, -.02), (.46, .04), (.41, .07), (.39, .04), (.02, .04)], metal_, 28)
    for k in range(12): a = k * math.tau / 12; ball(.34 * math.cos(a), -.10, .02 + .34 * math.sin(a), .088)  # mane
    ball(0, -.16, .02, .27); ball(0, -.38, -.03, .155, .75); ball(0, -.33, -.24, .115, .6)
    for q in (-1, 1): ball(q * .125, -.355, .15, .085, .7); ball(q * .12, -.41, .085, .042, 1, "gold"); ball(q * .055, -.525, -.005, .045); b.tube([(q * .20, -.14, .22), (q * .30, -.16, .42)], [.085, .015], metal_, 8)


def spout_basin(x, y, rz=0.0, z=0.0):
    """Wall spring: a carved spout pours into a stone basin that brims with clear water. The wall is at +Y."""
    b = Build("spout")
    with b.at(x, y, z, rz):
        b.box(-1.5, .15, 0, 1.5, .55, 2.0, "carved"); b.box(-1.65, .1, 2.0, 1.65, .6, 2.2, "stone_pale"); [b.box(q * 1.4 - .16, .02, 0, q * 1.4 + .16, .6, 2.05, "stone_pale") for q in (-1, 1)]
        with b.at(0, .12, 1.38, 0, 1.12): beast_head(b)
        for x0, y0, x1, y1 in ((-1.5, -1.3, 1.5, -1.08), (-1.49, -1.07, -1.28, .15), (1.28, -1.07, 1.49, .15)): b.box(x0, y0, 0, x1, y1, .62, "stone_pale")
        b.box(-1.56, -1.36, .62, 1.56, -1.03, .72, "stone_pale"); [b.box(min(q * 1.24, q * 1.55), -1.02, .62, max(q * 1.24, q * 1.55), .15, .715, "stone_pale") for q in (-1, 1)]
    b.done()
    w = Build("water_basin")
    with w.at(x, y, z, rz): w.add([(-1.3, -1.1, .58), (1.3, -1.1, .58), (1.3, .2, .58), (-1.3, .2, .58)], [(0, 1, 2, 3)], "well_water")
    w.done(block=False); j = Build("water_jet")
    with j.at(x, y, z, rz):
        j.tube([(0, -.42, 1.17), (0, -.56, 1.12), (0, -.66, .92), (0, -.71, .56)], [.05, .05, .055, .10], "foam", 8)
        for r in (.17, .33): j.tube([(1.25 * r * math.cos(k * math.pi / 14), -.71 + r * math.sin(k * math.pi / 14), .584) for k in range(29)], .011, "foam", 4)  # rings where it lands
    j.done(block=False)


PALETTE["foam"] = ((.36, .52, .58), .3)


def hitching_posts(points, z=0.0):
    b = Build("posts")
    for i, (x, y) in enumerate(points):
        with b.at(x, y, z): b.lathe([(.15, 0), (.13, 1.0), (.17, 1.05), (.17, 1.12), (.10, 1.18)], "stone_pale", 8); b.at(0, 0, 1.3); b.blob(.16, "stone_pale", 1, .3, 2, i + 1); b.stack.pop(); b.tube([(.13, 0, .8), (.2, 0, .74), (.13, 0, .68)], .02, "iron", 5)
    return b.done()


def second_moon(rot, energy, colour):
    """A second key light: every post throws two shadows."""
    light = bpy.data.lights.new("moon2", "SUN"); light.energy, light.color, light.angle = energy, colour, .05
    o = bpy.data.objects.new("moon2", light); o.rotation_euler = [math.radians(a) for a in rot]; bpy.context.scene.collection.objects.link(o)


def dome(b, rx, ry, h, material, m=28, n=7):
    """Upper half of an ellipsoid at the builder's current frame."""
    rings = [[(rx * math.cos(f) * math.cos(k * math.tau / m), ry * math.cos(f) * math.sin(k * math.tau / m), h * math.sin(f)) for k in range(m)] for f in (i * Q / n for i in range(n))]
    b.add([p for r in rings for p in r] + [(0, 0, h)], [(i * m + k, i * m + (k + 1) % m, (i + 1) * m + (k + 1) % m, (i + 1) * m + k) for i in range(n - 1) for k in range(m)] + [((n - 1) * m + k, (n - 1) * m + (k + 1) % m, n * m) for k in range(m)], material, True)


def tortoise(b):
    """Stone tortoise that carries a tablet: shell with plates, raised head, four feet. Looks to -y, 2.6 m long, back at z .80."""
    shell = lambda u, v: (u * .80, v * 1.06, .22 + .56 * math.sqrt(max(0, 1 - u * u - v * v)) + .008)
    b.box(-1.0, -1.35, 0, 1.0, 1.25, .12, "stone.block")
    with b.at(0, 0, .22): dome(b, .80, 1.06, .56, "stone_pale")
    b.tube([(.84 * math.cos(k * math.tau / 36), 1.10 * math.sin(k * math.tau / 36), .24) for k in range(37)], .075, "stone_pale", 8)
    for f in (.58, .86): b.tube([shell(f * math.cos(k * math.tau / 40), f * math.sin(k * math.tau / 40)) for k in range(41)], .016, "stone", 5)
    for k in range(14):
        a = k * math.tau / 14 + .11; b.tube([shell(f * math.cos(a), f * math.sin(a)) for f in ((.58, .72, .86) if k % 2 else (.30, .45, .58))], .016, "stone", 5)
    b.tube([(0, -.86, .36), (0, -1.10, .46), (0, -1.28, .66), (0, -1.36, .82)], [.24, .22, .19, .17], "stone_pale", 12)
    with b.at(0, -1.46, .88): dome(b, .19, .30, .17, "stone_pale", 16, 5)
    with b.at(0, -1.46, .88, 0, 1, math.pi): dome(b, .18, .28, .12, "carved", 16, 5)
    for q in (-1, 1):
        with b.at(q * .11, -1.55, .98): b.blob(.045, "stone_dark", 1, 0, 2)
        b.tube([(q * .10, -1.36, 1.02), (q * .16, -1.22, 1.10), (q * .17, -1.10, 1.08)], [.035, .028, .01], "stone_pale", 6)
        for v, t in ((-.80, .35), (.82, -.35)):
            with b.at(q * .72, v, .12, q * t): dome(b, .22, .34, .24, "stone_pale", 14, 4); [b.box(c - .035, -.40, 0, c + .035, -.26, .07, "carved") for c in (-.11, 0, .11)]
    b.tube([(0, 1.02, .30), (.10, 1.18, .24), (.24, 1.22, .20)], [.09, .06, .015], "stone_pale", 7)


def stele(x, y, rz=0.0, z=0.0, h=3.2, carried=False):
    """Stone tablet with a round top and a carved crown, a moon over waves cut into its face, on a stepped plinth or (carried) on the back of a stone tortoise."""
    b = Build("stele"); g = random.Random(int(h * 10)); w, foot = .60, .98 if carried else .58; mid = h - w
    arch = lambda r, z0: [(-r, z0), (r, z0)] + [(r * math.cos(t), mid + r * math.sin(t)) for t in (k * math.pi / 20 for k in range(21))]
    with b.at(x, y, z, rz):
        if carried: tortoise(b); b.box(-.72, -.30, .60, .72, .30, foot, "carved")
        else: b.box(-1.0, -.7, 0, 1.0, .7, .28, "stone.block"); b.box(-.78, -.40, .28, .78, .40, foot, "carved")
        with b.at(0, 0, 0, 0, 1, Q): b.prism(arch(w, foot - .02), -.16, .16, "stone_pale"); b.prism(arch(w - .07, foot + .10), .15, .172, "carved")
        b.box(-w + .03, -.19, mid - .16, w - .03, -.165, mid - .10, "stone_pale"); b.box(-.17, -.20, mid - .02, .17, -.165, mid + .42, "stone_pale")
        for q in (-1, 1): b.tube([(q * (.34 + .011 * k * math.cos(k * .55)), -.178, mid + .16 + .011 * k * math.sin(k * .55)) for k in range(3, 15)], .022, "stone_pale", 5)
        with b.at(0, -.168, mid - .46, 0, 1, Q): b.lathe([(.23, 0), (.23, .025), (.01, .035)], "stone_pale", 24)
        for k in range(3): b.tube([(-.42 + .042 * i, -.178, foot + .28 + .17 * k + .05 * math.sin(i * .9 + k * 1.6)) for i in range(21)], .024, "stone_pale", 5)
    return b.done()


def pavilion(x, y, n=4, r=2.2, z=0.0, base=.4, h=2.9, rise=1.9, tile="tile", frame="wood_red", rz=0.0, seat=True, steps=(0,)):
    """Open garden or roadside pavilion with a tented roof, benches between the posts."""
    c = r + .7; cs = math.cos(math.pi / n); ring = lambda a: [(a / cs * math.sin(k * math.tau / n + math.pi / n), -a / cs * math.cos(k * math.tau / n + math.pi / n)) for k in range(n)]; b = Build("pavilion_base")
    with b.at(x, y, z, rz):
        b.prism(ring(c), -.3, base, "stone_pale.slab", "stone.block")
        for k in steps:
            with b.at(rz=k * math.tau / n): b.box(-.9, -c - .35, 0, .9, -c, base / 2, "stone_pale")
    b.done(walk=True, block=False); b = Build("pavilion"); L = r * math.tan(math.pi / n)
    with b.at(x, y, z + base, rz):
        for k in range(n):
            with b.at(rz=k * math.tau / n):
                b.tube([(L, -r, 0), (L, -r, h)], .13, frame, 10); painted_beam(b, -L, L, -r, h - .4, .32, .12)
                with b.at(L, -r): b.lathe([(.22, 0), (.2, .12)], "stone_pale", 10)
                if seat and k not in steps: b.box(-L, -r - .16, .38, L, -r + .2, .45, "wood"); b.box(-L, -r - .2, .8, L, -r - .13, .87, frame); [b.beam((-L + (j + .5) * 2 * L / 8, -r + .0, .45), (-L + (j + .5) * 2 * L / 8, -r - .16, .82), .035, .035, frame) for j in range(8)]; [b.box(q * L * .6 - .05, -r - .05, 0, q * L * .6 + .05, -r + .1, .38, "wood") for q in (-1, 1)]
        polyroof(b, n, r + 1.0, h - .02, rise, .45, .22, tile=tile)
    b.done()


def weapon_rack(x, y, z=0.0, rz=0.0):
    """Guards' rack of halberds and spears with two round shields leaning on it."""
    b = Build("weapon_rack")
    with b.at(x, y, z, rz):
        for q in (-1, 1): b.beam((q * 1.1, -.35, .08), (q * 1.1, .35, .08), .12, .14, "wood_red"); b.tube([(q * 1.1, 0, .1), (q * 1.1, 0, 1.35)], .06, "wood_red", 8)
        for zz in (.35, 1.2): b.beam((-1.25, 0, zz), (1.25, 0, zz), .09, .09, "wood_red")
        for i in range(6):
            px = -.9 + i * .36; h = 2.3 + .12 * (i % 3); b.tube([(px, -.09, .08), (px, -.05, h)], .022, "wood_dark", 6); b.add([(px - .05, -.05, h), (px + .05, -.05, h), (px, -.05, h + .34), (px, -.02, h + .1)], [(0, 1, 2), (0, 2, 3), (3, 2, 1)], "porcelain")
            if i % 2: b.add([(px + .03, -.05, h - .05), (px + .24, -.05, h + .08), (px + .20, -.05, h - .12), (px + .03, -.05, h - .18)], [(0, 1, 2, 3)], "porcelain")
            with b.at(px, -.05, h - .05): b.blob(.05, "cloth_red", 1.6, .3, 1)
        for q in (-1, 1):
            with b.at(q * .55, -.2, .82, 0, 1, math.pi / 2 - .12): b.lathe([(.34, 0), (.36, .05), (.10, .09)], "cloth_red", 20); b.lathe([(.12, .08), (.03, .14)], "gold", 12)
    return b.done()


# ---------------------------------------------------------------- the mirror gallery
PALETTE.update({"mirror_cold": ((.42, .60, .66), .1), "flame_cold": ((.40, .75, 1.0), .5), "silk": ((.56, .52, .38), .85), "silver": ((.40, .44, .48), .35), "wax": ((.70, .60, .42), .6)})
EMIT.update({"mirror_cold": .12, "flame_cold": 2.2})


def basin_ground(name, outer, holes, z=0.0, depth=1.8, top="stone.flag", side="stone.block"):
    """Ground with openings for ponds; every opening gets its own side walls."""
    from mathutils.geometry import tessellate_polygon
    loops = [outer, *holes]; flat = [p for l in loops for p in l]; b = Build(name)
    tri = tessellate_polygon([[Vector((x, y, 0)) for x, y in l] for l in loops]); area = lambda t: (flat[t[1]][0] - flat[t[0]][0]) * (flat[t[2]][1] - flat[t[0]][1]) - (flat[t[1]][1] - flat[t[0]][1]) * (flat[t[2]][0] - flat[t[0]][0])
    b.add([(x, y, z) for x, y in flat], [t if area(t) > 0 else t[::-1] for t in tri], top)
    for l in loops: n = len(l); b.add([(x, y, z - depth) for x, y in l] + [(x, y, z) for x, y in l], [(i, (i + 1) % n, n + (i + 1) % n, n + i) for i in range(n)], side)
    return b.done(walk=True, block=False)


def pond_rim(poly, z=0.0, seed=0, gaps=(), step=.75, size=(.32, .62)):
    """Yellowstone boulders laid along a pond edge, some with their feet in the water. gaps: (x, y, radius) left open."""
    g = random.Random(seed + 4); pts = along(poly + poly[:1], step)
    for i, (x, y) in enumerate(pts):
        if any(math.hypot(x - a, y - c) < d for a, c, d in gaps): continue
        b = Build("rim"); s = g.uniform(*size) * (1.35 if g.random() < .15 else 1)
        with b.at(x + g.uniform(-.14, .14), y + g.uniform(-.14, .14), z - .10, g.uniform(0, 6)): hewn_stone(b, 0, 0, -.12, s * g.uniform(1.9, 2.5), s * g.uniform(1.5, 1.9), s * g.uniform(.95, 1.35), 0, i + seed, ("stone_pale", "stone", "carved")[g.randrange(3)])
        b.done(block=s > .5)


def gallery(points, w=2.3, h=2.75, base=.3, gates=(), frame="wood_red", wall=True, z=0.0):
    """Covered corridor along an orthogonal line. The outer (left) side is a white wall with tracery windows, the right side is open."""
    for i, ((x0, y0), (x1, y1)) in enumerate(zip(points, points[1:])):
        L, a = math.hypot(x1 - x0, y1 - y0), math.atan2(y1 - y0, x1 - x0); lift = .02 * (i % 2); f = Build("gallery_floor"); last, first = i == len(points) - 2, i == 0
        e = .2 - .012 * (i % 2)
        with f.at(x0, y0, z, a): f.box(-w / 2 - e, -w / 2 - e, -.4, L + w / 2 + e, w / 2 + e, base - lift * .5, "stone_pale.slab")
        f.done(walk=True, block=False); b = Build("gallery"); n = max(1, round((L - w) / 2.5)); s0, s1 = (0 if first else w / 2), (L if last else L - w / 2)
        with b.at(x0, y0, z + base, a):
            for k in range(n + 1):
                px = s0 + (s1 - s0) * k / n
                for q in (-1, 1): b.tube([(px, q * w / 2, 0), (px, q * w / 2, h)], .095, frame, 9); b.lathe([(.01, 0), (.01, .01)], "stone", 4)
            for k in range(n):
                p, r_ = s0 + (s1 - s0) * k / n + .1, s0 + (s1 - s0) * (k + 1) / n - .1; m = (p + r_) / 2; wx, wy = x0 + math.cos(a) * m + math.sin(a) * w / 2, y0 + math.sin(a) * m - math.cos(a) * w / 2
                painted_beam(b, p, r_, -w / 2, h - .3, .26, .1)
                for j in range(int((r_ - p) / .16)): b.box(p + .08 + j * .16 - .012, -w / 2 - .02, h - .62 + (.12 if j % 4 in (1, 2) else 0), p + .08 + j * .16 + .012, -w / 2 + .02, h - .3, frame)
                b.box(p, -w / 2 - .02, h - .5, r_, -w / 2 + .02, h - .47, frame)
                if not any(math.hypot(wx - gx, wy - gy) < 1.5 for gx, gy in gates):
                    b.box(p, -w / 2 - .14, .40, r_, -w / 2 + .16, .46, "wood"); b.box(p, -w / 2 - .22, .80, r_, -w / 2 - .15, .86, frame)
                    for j in range(int((r_ - p) / .2)): b.beam((p + .1 + j * .2, -w / 2, .44), (p + .1 + j * .2, -w / 2 - .19, .82), .03, .03, frame)
                    for j in range(int((r_ - p) / .24)): b.box(p + .1 + j * .24, -w / 2 - .02, .05, p + .13 + j * .24, -w / 2 + .02, .40, frame)
                if wall:
                    b.box(p - .1, w / 2 - .08, 0, r_ + .1, w / 2 + .1, h, "plaster"); b.box(p - .1, w / 2 - .12, 0, r_ + .1, w / 2 + .14, .3, "stone.block")
                    if k % 2 == i % 2:  # tracery window
                        b.box(m - .55, w / 2 - .13, .95, m + .55, w / 2 - .09, 1.95, "carved"); b.box(m - .47, w / 2 - .15, 1.03, m + .47, w / 2 - .12, 1.87, "iron")
                        for j in range(1, 5): b.beam((m - .47 + j * .188, w / 2 - .17, 1.03), (m - .47 + (4.99 - j) * .188, w / 2 - .17, 1.87), .035, .03, "carved"); b.box(m - .47, w / 2 - .18, 1.03 + j * .168 - .015, m + .47, w / 2 - .15, 1.03 + j * .168 + .015, "carved")
            e0, e1 = (-.7 if first else -w / 2 - .62), (L + .7 if last else L + w / 2 + .62)
            with b.at((e0 + e1) / 2, 0, h - .02 + lift): roof(b, e1 - e0, w + 1.25, 0, 1.05, gable=0, lift=.05, pitch=.23)
        b.done()


def standing_mirror(x, y, rz=0.0, z=0.0, h=1.95, false=False, name="mirror"):
    """Bronze mirror on a carved stand, face towards -Y. The false one: eight-lobed silver frame and a cold face."""
    b = Build(name); r = h * .37; c = h - r - .04; metal_, face = ("silver", "mirror_cold") if false else ("bronze", "mirror")
    with b.at(x, y, z, rz):
        b.box(-r * .95, -.34, 0, r * .95, .34, .1, "carved"); b.box(-r * .85, -.26, .1, r * .85, .26, .2, "wood_dark")
        for q in (-1, 1):
            b.tube([(q * r * .62, 0, .15), (q * r * 1.0, 0, .42), (q * r * 1.16, 0, c * .8), (q * r * 1.13, 0, c + .1)], [.07, .06, .05, .045], "wood_red", 8)
            with b.at(q * r * 1.13, 0, c + .16): b.blob(.08, "gold", 1.1, 0, 2)
            b.beam((q * r * .62, -.3, .14), (q * r * .62, .3, .14), .09, .1, "wood_red")
        b.beam((-r * .9, 0, .36), (r * .9, 0, .36), .06, .09, "wood_red")
        with b.at(0, 0, c, 0, 1, math.pi / 2):
            if false: b.prism([(r * (1 + .07 * abs(math.cos(4 * t))) * math.cos(t), r * (1 + .07 * abs(math.cos(4 * t))) * math.sin(t)) for t in (k * math.tau / 64 for k in range(64))], -.05, .05, metal_)
            else: b.lathe([(r * .97, -.05), (r * 1.02, -.02), (r * 1.02, .03), (r * .96, .06)], metal_, 40)
            b.lathe([(r * .86, .05), (r * .86, .075)], face, 40); b.lathe([(r * .92, .055), (r * .90, .072), (r * .87, .06)], "gold" if not false else "silver", 40)
            for k in range(8):
                with b.at(math.cos(k * .785 + .39) * r * .955, math.sin(k * .785 + .39) * r * .955, .06): b.blob(.05, "gold" if not false else "porcelain", .7, 0, 1)
        with b.at(0, 0, c + r + .02): b.blob(.11, metal_, 1.3, .2, 2)
    return b.done()


def candle_stand(x, y, z=0.0, h=.95, cold=False):
    b = Build("candle"); m = "silver" if cold else "bronze"
    with b.at(x, y, z):
        b.lathe([(.2, 0), (.2, .05), (.05, .12), (.035, .4), (.07, .45), (.035, .5), (.035, h - .1), (.13, h - .02), (.14, h)], m, 14); b.lathe([(.05, h), (.048, h + .22)], "wax", 10)
        with b.at(0, 0, h + .31): b.blob(.05, "flame_cold" if cold else "lan_gold", 2.0, .05, 2)
        lamp(b, 0, 0, h + .3, "lantern" if cold else "fire")
    b.done(); glow(x, y, z + h + .55, 14, (.35, .7, 1.0) if cold else (1.0, .55, .18), .06)


def light_patch(p, q, watts=300, angle=16, colour=(1.0, .64, .18)):
    """A round patch of light thrown by a mirror from p to q."""
    light = bpy.data.lights.new("patch", "SPOT"); light.energy, light.color, light.spot_size, light.spot_blend, light.shadow_soft_size = watts, colour, math.radians(angle), .5, .05
    o = bpy.data.objects.new("patch", light); o.location = p; o.rotation_euler = (Vector(q) - Vector(p)).to_track_quat("-Z", "Y").to_euler(); bpy.context.scene.collection.objects.link(o)


def folding_screen(x, y, rz=0.0, z=0.0, panels=4, w=.8, h=1.95, seed=0):
    """Lacquer screen, its silk painted with green hills."""
    b = Build("screen"); g = random.Random(seed + 6)
    with b.at(x, y, z, rz):
        px, py = -panels * w * .45, 0
        for i in range(panels):
            a = .42 if i % 2 else -.42
            with b.at(px, py, 0, a):
                b.box(0, -.025, .12, w, .025, h, "silk")
                for u0, u1, v0, v1 in ((0, w, .08, .16), (0, w, h - .08, h), (0, w, .5, .56), (0, .06, 0, h), (w - .06, w, 0, h)): b.box(u0, -.045, v0, u1, .045, v1, "wood_red")
                b.box(.06, -.035, .16, w - .06, .035, .5, "paint_green"); base = .62 + .1 * g.random()
                for k, m in enumerate(("paint_blue", "paint_green")): hs = [base + (.55 - .25 * k) * (.5 + .5 * math.sin(j * 1.3 + i * 2 + k * 2)) for j in range(7)]; e = .03 + .004 * k; b.add([(.06 + (w - .12) * j / 6, -e, .57) for j in range(7)] + [(.06 + (w - .12) * j / 6, -e, hs[j]) for j in range(7)], [(j, j + 1, j + 8, j + 7) for j in range(6)], m)
                with b.at(w * (.3 + .4 * g.random()), -.03, h - .35, 0, 1, math.pi / 2): b.lathe([(.09, 0), (.09, .008)], "gold", 14)
            px += w * math.cos(a); py += w * math.sin(a)
    return b.done()


def beside(points, d):
    """The line moved d to its left, with mitred corners."""
    out = []
    for i, (x, y) in enumerate(points):
        n = [(-(b[1] - a[1]) / math.dist(a, b), (b[0] - a[0]) / math.dist(a, b)) for a, b in (points[j:j + 2] for j in (i - 1, i) if 0 <= j < len(points) - 1)]
        k = d / (1 + n[0][0] * n[-1][0] + n[0][1] * n[-1][1]); out.append((x + k * (n[0][0] + n[-1][0]), y + k * (n[0][1] + n[-1][1])))
    return out


def zigzag_bridge(points, w=1.5, z=.06):
    """Low stone bridge with sharp turns, stone posts and a low rail. The deck is one outline and every post stands once: where faces of two boxes coincide, Cycles renders black."""
    d = Build("zigzag_deck"); d.prism(beside(points, w / 2) + beside(points, -w / 2)[::-1], z - .2, z, "stone_pale.slab"); d.done(walk=True, block=False)
    b = Build("zigzag_rail")
    for q in (-1, 1):
        for i, ((x0, y0), (x1, y1)) in enumerate(zip(line := beside(points, q * (w / 2 - .07)), line[1:])):
            L = math.dist((x0, y0), (x1, y1)); n = max(1, round(L / 1.5))
            with b.at(x0, y0, z, math.atan2(y1 - y0, x1 - x0)):
                b.box(0, -.035, .28, L, .035, .38, "stone_pale")
                for k in range(min(i, 1), n + 1): b.box(L * k / n - .07, -.07, 0, L * k / n + .07, .07, .49, "stone_pale"); b.box(L * k / n - .09, -.09, .49, L * k / n + .09, .09, .57, "carved")
    for x, y in along(points, 2.0):
        for q in (-.4, .4): b.box(x + q - .1, y - .1, -1.8, x + q + .1, y + .1, z - .2, "stone")
    return b.done()


def hewn_stone(b, x, y, z, w, d, h, rz=0.0, seed=0, material="rock_light"):
    """Angular yellowstone block standing on z: the hull of points thrown on a rounded box, so every face is flat."""
    import bmesh
    g = random.Random(seed); bm = bmesh.new()
    for _ in range(26):
        q = Vector((g.uniform(-1, 1), g.uniform(-1, 1), g.uniform(-1, 1))); q /= max(abs(c) for c in q); q *= min(1.0, 1.32 / q.length) * g.uniform(.90, 1.0); bm.verts.new((q.x * w / 2, q.y * d / 2, (q.z + 1) * h / 2))
    r = bmesh.ops.convex_hull(bm, input=bm.verts[:]); bmesh.ops.delete(bm, geom=list({v for v in r["geom_interior"] + r["geom_unused"] if isinstance(v, bmesh.types.BMVert)}), context="VERTS")
    bmesh.ops.dissolve_limit(bm, angle_limit=.20, verts=bm.verts[:], edges=bm.edges[:]); bm.verts.index_update()
    with b.at(x, y, z, rz): b.add([v.co[:] for v in bm.verts], [[v.index for v in f.verts] for f in bm.faces], material)
    bm.free()


def boulders(x, y, z=0.0, s=.6, seed=0):
    """Garden boulder, sunk into the ground, with two small ones at its foot."""
    b, g = Build("boulders"), random.Random(seed); hewn_stone(b, x, y, z - .14 * s, 2.1 * s, 1.6 * s, 1.35 * s, g.uniform(0, 3), seed, "stone")
    for k, a in enumerate((g.uniform(-.9, -.2), g.uniform(-2.6, -1.8))): hewn_stone(b, x + 1.15 * s * math.cos(a), y + 1.05 * s * math.sin(a), z - .1 * s, s * g.uniform(.7, 1.0), s * g.uniform(.6, .8), s * g.uniform(.45, .7), g.uniform(0, 3), seed + 31 + k, "stone_pale" if k else "stone")
    return b.done()


def rock_spring(x, y, z=0.0, rz=0.0, pool=-.5):
    """Yellowstone mound of stacked blocks: a spring runs over the lip stone and falls in front (-Y) into the pond."""
    b = Build("spring_rock"); c, s_ = math.cos(rz), math.sin(rz); at = lambda u, v, h: (x + u * c - v * s_, y + u * s_ + v * c, z + h); g = random.Random(5)
    for i, (u, v, h, w, d, t) in enumerate((
            (-1.55, -.15, -.7, 1.3, 1.2, 1.35), (1.5, -.1, -.7, 1.25, 1.2, 1.2), (0, .5, -.6, 1.7, 1.3, 1.65), (-2.35, .55, -.4, 1.0, 1.1, .85), (2.3, .6, -.4, 1.1, 1.1, .75), (-1.1, 1.35, -.4, 1.7, 1.3, 1.6), (.95, 1.4, -.4, 1.7, 1.3, 1.45),
            (-1.25, .35, .60, 1.35, 1.1, .95), (1.2, .40, .45, 1.25, 1.1, .85), (0, 1.25, .95, 1.5, 1.0, .95), (-.95, 1.0, 1.35, 1.15, 1.0, .85), (.95, 1.0, 1.15, 1.1, .95, .65), (-.45, 1.45, 1.9, 1.0, .8, .75),
            (-.98, -.95, -.75, .75, .6, 1.0), (1.0, -.95, -.75, .7, .6, .9), (-1.9, -1.0, -.7, .6, .55, .8))): hewn_stone(b, *at(u, v, h), w, d, t, rz + g.uniform(-.22, .22), 60 + i, ("rock_light", "rock", "stone_pale", "rock_light")[i % 4])
    hewn_stone(b, *at(0, -.15, 1.12), 1.05, 1.15, .26, rz, 3, "stone_pale")
    for u, v, h, r_ in ((-1.0, 1.0, 2.14, .42), (.95, 1.0, 1.74, .40), (1.35, .30, 1.24, .34), (-1.45, .25, 1.50, .32), (-2.35, .5, .42, .34), (2.3, .6, .32, .34)):
        with b.at(*at(u, v, h)): b.blob(r_, "moss", .30, .5, 2, int(u * 9) + 40)
    b.done()
    falling_water("water_fall", [at(0, v, h) for v, h in ((.40, 1.44), (-.30, 1.43), (-.66, 1.41), (-.84, 1.24), (-.94, .95), (-1.02, .62), (-1.08, .28), (-1.14, -.08), (-1.18, pool))], .56, .86, 3); splash([(*at(0, -1.35, 0)[:2], .7)], z + pool + .02)
    for u, v, h, k in ((-1.75, -.55, .62, 1), (1.75, .1, .85, 2), (-.2, 1.5, 2.55, 3)): shrub(*at(u, v, h), .34, seed=k)


def scholar_rock(x, y, z=0.0, s=1.0, seed=1):
    """Taihu garden stone, broadside to the viewer: narrow foot, wide head, limbs that part and meet again round holes, wrinkles running down."""
    g = random.Random(seed); b = Build("taihu_parts"); rows = []
    for t, half, n in ((0, .36, 2), (.19, .10, 1), (.40, .46, 2), (.61, .69, 3), (.81, .48, 2), (1.0, .06, 1)):
        rows.append([Vector((((2 * i / (n - 1) - 1) * half if n > 1 else g.choice((-1, 1)) * half) + g.uniform(-.13, .13), g.uniform(-.14, .14), 2.6 * t + g.uniform(-.10, .10))) for i in range(n)])
    for k, (low, high) in enumerate(zip(rows, rows[1:])):
        for p in low:
            for q in high:
                if abs(p.x - q.x) > .80 or (k == 3 and g.random() < .2): continue
                r = (.29, .29, .205, .185, .215)[k]; bow = Vector((g.uniform(-.10, .10), g.uniform(-.10, .10), 0)); b.tube([p.lerp(q, u) + bow * math.sin(math.pi * u) for u in (0, .25, .5, .75, 1)], [r * g.uniform(.85, 1.25) for _ in range(5)], "stone_pale", 10)
        for q in high:
            with b.at(q.x, q.y, q.z): b.lathe([(.02, -.28), (.19, -.19), (.27, 0), (.19, .19), (.02, .28)], "stone_pale", 10)
    o = b.done(); fuse = o.modifiers.new("fuse", "REMESH"); fuse.mode, fuse.voxel_size = "VOXEL", .042; soft = o.modifiers.new("soft", "SMOOTH"); soft.iterations = 4
    me = bpy.data.meshes.new_from_object(o.evaluated_get(bpy.context.evaluated_depsgraph_get())); bpy.data.objects.remove(o); off = Vector((seed * 7.3, seed * 3.1, seed * 1.7)); crease = []; moved = []
    for v in me.vertices:
        q = v.co; w = noise.noise(Vector((q.x * 3.4, q.y * 3.4, q.z * .75)) + off); c = max(0.0, 1 - abs(w) * 8); pit = max(0.0, .32 - noise.voronoi(q * 1.9 + off)[0][0]); crease.append(c + pit * 3)
        moved.append(q + v.normal * (.17 * noise.noise(q * 1.7 + off) - .055 * c - .40 * pit))
    for v, q in zip(me.vertices, moved): v.co = q
    me.transform(Matrix.Translation((x, y, z - .06)) @ Matrix.Rotation(Q / 2 + g.uniform(-.25, .25), 4, "Z") @ Matrix.Scale(s, 4)); me.materials.clear(); me.materials.append(mat("stone_pale")); me.materials.append(mat("stone"))
    me.polygons.foreach_set("material_index", [int(sum(crease[i] for i in f.vertices) / len(f.vertices) > .62) for f in me.polygons]); me.polygons.foreach_set("use_smooth", [True] * len(me.polygons)); me.update()
    o = bpy.data.objects.new("taihu", me); o["walk"], o["block"] = False, True; bpy.context.scene.collection.objects.link(o); b = Build("footstones")
    for i in range(6): a = i * 1.05 + g.uniform(-.3, .3); d, w = s * g.uniform(.52, .74), s * g.uniform(.34, .62); hewn_stone(b, x + math.cos(a) * d, y + math.sin(a) * d, z - .08, w, w * .8, w * g.uniform(.5, .8), a, seed * 10 + i, g.choice(("stone_pale", "stone")))
    b.done(); return o


def leaning_mirrors(x, y, rz=0.0, n=5, seed=0):
    """Old mirrors stacked against a wall behind (+Y)."""
    g = random.Random(seed); b = Build("mirror_stack")
    with b.at(x, y, 0, rz):
        for i in range(n): r_ = g.uniform(.32, .6); disc(b, (i - n / 2) * .55, -.12 * (i % 3), r_ * .97, r_, g.uniform(-.2, .2), ("mirror", "bronze", "mirror_cold")[i % 3], -.22)
    return b.done()


def shattered_mirror(x, y, z=0.0, r=1.05):
    """A great mirror fallen on its back: the face burst into separate splinters, two of them thrown out on the paving."""
    b = Build("shattered"); g = random.Random(3)
    with b.at(x, y, z, .4):
        b.lathe([(r, 0), (r * 1.05, .07), (r, .15), (r * .87, .15), (r * .86, .06)], "bronze", 36); b.lathe([(r * .86, .05), (r * .02, .052)], "obsidian", 36)
        hit = Vector((r * .24, -r * .16, .085)); cuts = [k * math.tau / 10 + g.uniform(-.16, .16) for k in range(10)]; cuts.append(cuts[0] + math.tau)
        for k in range(10):
            if k in (3, 7): continue
            a0, a1 = cuts[k] + .05, cuts[k + 1] - .05; rim = lambda a, h: Vector((math.cos(a) * r * .81, math.sin(a) * r * .81, h)); f0, f1, tilt = g.uniform(.10, .3), g.uniform(.10, .3), g.uniform(0, .11)
            b.add([hit.lerp(rim(a0, .085), f0), rim(a0, .085 + tilt), rim((a0 + a1) / 2, .085 + tilt), rim(a1, .085 + tilt * .3), hit.lerp(rim(a1, .085), f1)], [(0, 1, 2, 3, 4)], ("mirror", "mirror_cold")[k % 3 == 1])
        for k in range(20):  # on the ground: a few long blades, then crumbs
            a, d, q = g.uniform(0, 6.3), g.uniform(1.25, 2.0), g.uniform(.26, .46) if k < 7 else g.uniform(.06, .14); t = g.uniform(0, 6.3); v = Vector((math.cos(a) * d, math.sin(a) * d, .03)); e = Vector((math.cos(t), math.sin(t), .10)); n = Vector((-e.y, e.x, .02)); b.add([v, v + e * q, v + e * q * .45 + n * q * .42], [(0, 1, 2)], "mirror" if k % 3 else "mirror_cold")
    return b.done()


def lit_sign(x, y, z, w=1.6):
    """Name board with a lantern on each side, for a door in a plain wall facing -Y."""
    b = Build("door_sign")
    with b.at(x, y, z): signboard(b, 0, 0, 0, w, .5); [lan(b, q * (w / 2 + .35), -.25, .1, .17, 0, "lan_gold", .15) for q in (-1, 1)]
    b.done(); glow(x, y - .8, z - .5, 34)


def plinth(x, y, h=.3, r=1.05, n=8):
    """Low carved stone drum for a mirror or a statue."""
    b = Build("plinth"); ring = lambda a: [(x + a * math.cos((k + .5) * math.tau / n), y + a * math.sin((k + .5) * math.tau / n)) for k in range(n)]
    b.prism(ring(r + .12), -.1, h * .4, "stone_pale", "carved"); b.prism(ring(r), 0, h, "stone_pale", "carved"); return b.done()


# ---------------------------------------------------------------- the cliff road
PALETTE.update({"rock": ((.25, .215, .17), .95), "rock_dark": ((.125, .12, .11), .95), "rock_light": ((.36, .30, .21), .95), "timber": ((.20, .125, .070), .8), "timber_grey": ((.24, .195, .15), .85)})


def crag(b, x, y, z0, z1, r, seed=0, cap="moss", lean=.10):
    """One weathered rock pillar: flat joint faces, bedding ledges, a broken crown with moss on its level parts."""
    g = random.Random(seed); n = g.randint(5, 8); m = 3 * n; a0 = g.uniform(0, 6.3); off = Vector((seed * 3.7 % 50, seed * 1.3 % 50, 0)); lx, ly = g.uniform(-lean, lean), g.uniform(-lean, lean)
    corner = [(math.cos(a0 + (j + g.uniform(-.25, .25)) * math.tau / n) * r * g.uniform(.78, 1.18), math.sin(a0 + (j + g.uniform(-.25, .25)) * math.tau / n) * r * g.uniform(.78, 1.18)) for j in range(n)]
    rim = [(corner[j // 3][0] * (1 - j % 3 / 3) + corner[(j // 3 + 1) % n][0] * (j % 3) / 3, corner[j // 3][1] * (1 - j % 3 / 3) + corner[(j // 3 + 1) % n][1] * (j % 3) / 3) for j in range(m)]
    levels = max(4, int((z1 - z0) / .75)); w, rows = 1.0, []; share = g.choice((.06, .16, .34)); notch = [g.random() < share for _ in range(m)]
    for i in range(levels + 1):
        t = i / levels; z = z0 + (z1 - z0) * t; w *= g.uniform(.90, .97) if g.random() < .28 else g.uniform(.985, 1.02); k = w * (.93 if i % 3 == 1 else 1) * (.86 if i == levels else 1); row = []
        for j, (px, py) in enumerate(rim):
            q = Vector((x + px, y + py, z)); d = 1 + .16 * noise.noise(q * 1.1 + off) + .10 * noise.noise(q * 2.7 + off) - (.10 if notch[j] else 0); row.append((x + lx * (z - z0) + px * k * d, y + ly * (z - z0) + py * k * d, z + (.30 * noise.noise(q * .9 + off) if 0 < i else 0)))
        rows.append(row)
    face = ("rock", "rock_light", "rock", "rock", "rock_light")
    for i in range(levels):
        for j in range(m): h = (j + 1) % m; b.add([rows[i][j], rows[i][h], rows[i + 1][h], rows[i + 1][j]], [(0, 1, 2, 3)], "rock_dark" if notch[j] else face[(seed + j // 3 * (1 + seed % 3)) % 5])
    cx, cy = sum(p[0] for p in rows[-1]) / m, sum(p[1] for p in rows[-1]) / m; dome, green = [], not cap.startswith("rock"); fs = (1.0, .86, .82, .62, .38, .16); up = r * (.27 if green else .17)
    for k, f in enumerate(fs):
        for px, py, pz in rows[-1]: q = Vector((px, py, 7)); f_ = f + (.13 * noise.noise(q * 1.6 + off) if k in (1, 2) else 0); q *= f_; rise = 0 if k == 0 else .05 if k == 1 else up * math.sqrt(max(0, 1.0 - f_ * f_)) + (.12 * noise.noise(q * 2.3 + off) if green else .22 * noise.noise(q * 1.1 + off)); dome.append(((px - cx) * f_ + cx, (py - cy) * f_ + cy, pz * f_ + (1 - f_) * z1 + rise))
    ring = lambda k: [(k * m + j, k * m + (j + 1) % m, (k + 1) * m + (j + 1) % m, (k + 1) * m + j) for j in range(m)]
    b.add(dome, ring(0), "rock_light"); b.add(dome, [q for k in range(1, 5) for q in ring(k)] + [tuple(5 * m + j for j in range(m))], cap, green)


def crags(name, items, cap="moss", block=True):
    """items: (x, y, z0, z1, radius)"""
    b = Build(name)
    for i, (x, y, z0, z1, r) in enumerate(items): crag(b, x, y, z0, z1, r, i * 7 + len(items), cap if noise.noise(Vector((x * .17, y * .17, 4.4))) + .22 * math.sin(i * 2.4) > -.02 else "rock_light")
    return b.done(block=block)


def pine(x, y, z=0.0, h=6.0, lean=1.2, seed=0, a=None):
    """Cliff pine: bent red-brown trunk, level branches, flat pads of needles."""
    g = random.Random(seed + 40); b = Build("tree_pine"); a = g.uniform(0, 6.3) if a is None else a; d = Vector((math.cos(a), math.sin(a), 0)); s = Vector((-d.y, d.x, 0))
    with b.at(x, y, z):
        at = lambda t: d * (lean * t ** 1.3 + .22 * math.sin(t * 5.5)) + s * .28 * math.sin(t * 4 + seed) + Vector((0, 0, h * t)); b.tube([at(k / 9) - Vector((0, 0, .3 if k == 0 else 0)) for k in range(10)], [.27 * (1 - .75 * k / 9) for k in range(10)], "bark", 9)
        pads = [(at(1) + Vector((0, 0, .1)), 1.0)]
        for i in range(8):
            t = .42 + .55 * i / 8; q = i * 2.4 + g.uniform(-.3, .3); L = (1.05 - .6 * t) * h * .42 * g.uniform(.8, 1.2) + .35; p = at(t); e = p + Vector((math.cos(q) * L, math.sin(q) * L, .12 * L)); m = p.lerp(e, .5) - Vector((0, 0, .1 * L)); b.tube([p, m, e], [.085, .06, .03], "bark", 6); pads.append((e, .75 + .5 * (1 - t))); pads.append((m + s * g.uniform(-.4, .4) + Vector((0, 0, .15)), .6))
        for c, r in pads:
            r *= h / 6 * 1.05
            for _ in range(int(170 * r)):
                u, v = g.uniform(0, 6.3), math.sqrt(g.random()); p = c + Vector((math.cos(u) * r * v, math.sin(u) * r * v * .9, .22 * r * (1 - v * v) + g.uniform(-.05, .08))); w = g.uniform(0, 6.3)
                b.leaf(p, (math.cos(u) * .6 * v + math.cos(w) * .5, math.sin(u) * .6 * v + math.sin(w) * .5, g.uniform(.25, .9)), .30, .055, "needle" if g.random() < .55 else ("needle_pale" if g.random() < .7 else "leaf"), 0)
    return b.done(block=True)


def smooth(points, step=.5):
    """Catmull-Rom curve through the points, resampled evenly."""
    p = [Vector((x, y, 0)) for x, y in points]; p = [p[0] * 2 - p[1], *p, p[-1] * 2 - p[-2]]; out = []
    for i in range(1, len(p) - 2):
        for k in range(12): t = k / 12; out.append(.5 * (2 * p[i] + (p[i + 1] - p[i - 1]) * t + (2 * p[i - 1] - 5 * p[i] + 4 * p[i + 1] - p[i + 2]) * t * t + (3 * p[i] - p[i - 1] - 3 * p[i + 1] + p[i + 2]) * t ** 3))
    out.append(p[-2]); return along([(q.x, q.y) for q in out], step)


def cliff_road(points, w=3.2, z=0.0, foot=-7.5, seed=0, inner=True):
    """Timber gallery road along a cliff on its left: planks on cross beams let into the rock, slanting struts, long posts, outer rail."""
    pts = smooth(points, .24); g = random.Random(seed + 8); d = Build("road_deck"); b = Build("road_frame"); n = len(pts); frame = []
    for i in range(n):
        (x0, y0), (x1, y1) = pts[max(0, i - 1)], pts[min(n - 1, i + 1)]; a = math.atan2(y1 - y0, x1 - x0); frame.append((*pts[i], a, -math.sin(a), math.cos(a)))
    for i, (x, y, a, nx, ny) in enumerate(frame):
        with d.at(x, y, z, a + g.uniform(-.015, .015)): e = g.uniform(-.10, .10); d.box(-.125, -w / 2 + e, -.08, .117, w / 2 + g.uniform(-.1, .1), g.uniform(-.012, .012), "timber_grey" if g.random() < .7 else "timber")
    edge = [[(x + q * nx * (w / 2 - .05), y + q * ny * (w / 2 - .05), z - .09) for x, y, a, nx, ny in frame] for q in (-1, 1)]; d.add([p for pair in zip(*edge) for p in pair], [(2 * i, 2 * i + 2, 2 * i + 3, 2 * i + 1) for i in range(n - 1)], "timber")
    d.done(walk=True, block=False)
    for q in (-.42, 0, .42):
        line = [(x + nx * w * q, y + ny * w * q, z - .2) for x, y, a, nx, ny in frame[::4]]; [b.beam(p, r_, .16, .2, "timber") for p, r_ in zip(line, line[1:])]
    posts = frame[2::9]
    for k, (x, y, a, nx, ny) in enumerate(posts):
        o, i_ = w / 2 + .12, w / 2 + 1.1; b.beam((x - nx * (o + .25), y - ny * (o + .25), z - .36), (x + nx * i_, y + ny * i_, z - .36), .24, .26, "timber")
        b.beam((x - nx * o * .8, y - ny * o * .8, z - .45), (x + nx * (w / 2 + .8), y + ny * (w / 2 + .8), z - 2.9), .2, .2, "timber")
        px, py = x - nx * o, y - ny * o; b.tube([(px + g.uniform(-.1, .1), py, foot), (px, py, z - .3)], [.17, .14], "timber", 8); b.tube([(px, py, z - .3), (px, py, z + 1.05)], .075, "timber", 8)
        with b.at(px, py, z + 1.1): b.blob(.10, "timber", .8, .1, 2, 1)
        if k: 
            (x2, y2, _, mx, my) = posts[k - 1]; p2 = (x2 - mx * o, y2 - my * o); [b.beam((*p2, z + hh), (px, py, z + hh + g.uniform(-.03, .03)), .07, .08, "timber") for hh in (.45, .92)]
            b.beam((*p2, z - 1.3 - 1.8 * (k % 2)), (px, py, z - 3.1 + 1.8 * (k % 2)), .11, .11, "timber"); b.beam((*p2, z - 3.6), (px, py, z - 3.6), .13, .13, "timber")
    return b.done()


def falling_water(name, path, w0, w1, seed=0):
    """Falling stream: a clear sheet with many white strands of uneven length laid over it."""
    g = random.Random(seed + 2); b = Build(name); path = [Vector(p) for p in path]; rows = len(path); u, f = Vector((.707, .707, 0)), Vector((.707, -.707, 0)); wide = lambda i: w0 + (w1 - w0) * i / (rows - 1); n = 12
    b.add([p + u * wide(i) * (j / n - .5) * (1 + .06 * math.sin(i * .8)) + f * .10 * math.cos(j * 1.7) for i, p in enumerate(path) for j in range(n + 1)], [(i * (n + 1) + j, i * (n + 1) + j + 1, (i + 1) * (n + 1) + j + 1, (i + 1) * (n + 1) + j) for i in range(rows - 1) for j in range(n)], "foam", True)
    for k in range(46):
        t = g.uniform(-.5, .5); i0 = g.randrange(0, max(1, rows - 4)) if k > 14 else 0; i1 = min(rows - 1, i0 + g.randint(3, rows)); w = g.uniform(.025, .085)
        vs = [path[i] + u * (wide(i) * t + q * w * math.sin(math.pi * (.12 + .82 * (i - i0) / (i1 - i0)))) + f * (.17 + .05 * (k % 3)) for i in range(i0, i1 + 1) for q in (-1, 1)]; b.add(vs, [(2 * i, 2 * i + 1, 2 * i + 3, 2 * i + 2) for i in range(i1 - i0)], "white_water", True)
    return b.done(block=False)


PALETTE["white_water"] = ((.80, .86, .86), .5)


def splash(points, z):
    """White water where a stream lands or breaks round a stone."""
    g = random.Random(5); b = Build("water_splash")
    for x, y, r in points:
        for k in range(int(46 * r)):
            a, d = g.uniform(0, 6.3), r * g.random() ** .8
            with b.at(x + math.cos(a) * d, y + math.sin(a) * d, z + .01, g.uniform(0, 6)): b.blob(g.uniform(.05, .16) * (1.5 - d / r), "white_water", .22, .5, 1)
    return b.done(block=False)


def arrow(b, p, d):
    """Slim shaft with three long, low feathers and a red binding."""
    p, d = Vector(p), Vector(d).normalized(); side = d.cross(Vector((0, 0, 1))).normalized(); up = side.cross(d); b.tube([p, p + d * .74], .018, "wood_dark", 5); b.tube([p + d * .43, p + d * .47], .025, "cloth_red", 6)
    for k in range(3): u = side * math.cos(k * 2.1 + .5) + up * math.sin(k * 2.1 + .5); b.add([p + d * .47, p + d * .69, p + d * .71 + u * .058, p + d * .52 + u * .050], [(0, 1, 2, 3)], "porcelain")


def arrows(points, z=0.0):
    """Arrows shot into the ground, a crossbow volley from behind."""
    g = random.Random(3); b = Build("arrows")
    for x, y in points: arrow(b, (x, y, z), (g.uniform(-.75, -.45), g.uniform(-.2, .3), .8))
    return b.done(block=False)


def wrecked_cart(x, y, z=0.0, rz=0.0):
    """Tipped cart, one wheel off, its load of bundles and scrolls spilled."""
    b = Build("wreck"); g = random.Random(2)
    with b.at(x, y, z, rz):
        with b.at(0, 0, .42, 0, 1, .62):
            b.box(-1.1, -.55, 0, 1.1, .55, .07, "wood_pale.plank"); b.box(-1.1, -.58, .05, 1.1, -.52, .4, "wood_pale"); b.box(-1.1, .52, .05, 1.1, .58, .4, "wood_pale"); b.box(-1.13, -.55, .05, -1.07, .55, .4, "wood_pale")
            for q in (-1, 1): b.beam((-1.0, q * .42, -.04), (2.3, q * .42, -.04), .07, .09, "wood")
            wheel(b, 0, .68, 0)
            for u, v in ((-.7, -.2), (-.25, .25), (.2, -.3), (.65, .1)): arrow(b, (u, v, .06), (-.35, -.3, .9))
        with b.at(.5, -1.5, .07, 0, 1, math.pi / 2): wheel(b, 0, 0, 0)
        for k in range(5):
            with b.at(-.6 + k * .5, -1.0 - .35 * (k % 2), .16, g.uniform(0, 3)): b.blob(.26, ("cloth_pale", "cloth_blue", "clay")[k % 3], .65, .25, 2)
        for k in range(9): a = g.uniform(0, 3.1); px, py = g.uniform(-1.4, 2.0), g.uniform(-2.2, -.7); b.tube([(px, py, .05), (px + math.cos(a) * .38, py + math.sin(a) * .38, .05)], .045, "cloth_pale", 7)
        crate(b, 1.9, -.6, 0, .6, .5)
    return b.done()


def road_gate(x, y, rz=0.0, z=0.0, w=4.4, h=3.6):
    """Timber toll gate astride the road (the road runs along X before rotation): two frames and a small tiled roof."""
    b = Build("road_gate")
    with b.at(x, y, z, rz):
        for q in (-1, 1):
            for dx in (-.9, .9): b.tube([(dx, q * w / 2, 0), (dx, q * w / 2, h)], .15, "wood", 9); b.box(dx - .26, q * w / 2 - .26, 0, dx + .26, q * w / 2 + .26, .3, "stone_pale")
            b.beam((-1.1, q * w / 2, h - .15), (1.1, q * w / 2, h - .15), .16, .2, "wood"); b.beam((-.9, q * w / 2, 1.1), (.9, q * w / 2, 1.1), .1, .12, "wood")
        for dx in (-.9, .9): b.beam((dx, -w / 2 - .4, h - .4), (dx, w / 2 + .4, h - .4), .18, .28, "wood"); b.beam((dx, -w / 2, h - .95), (dx, w / 2, h - .95), .12, .16, "wood")
        with b.at(.98, 0, h - .98, Q): signboard(b, 0, 0, 0, 1.7, .55)
        with b.at(0, 0, h, Q): roof(b, w + 1.7, 3.2, 0, 1.15, gable=.5, lift=.32, pitch=.23)
    return b.done()


def rail(points, z=0.0, h=.95, seed=0):
    """Rough timber rail at a drop, posts a little crooked."""
    g = random.Random(seed); b = Build("rail"); pts = along(points, 1.7) + [points[-1]]; tops = []
    for x, y in pts: dx, dy = g.uniform(-.06, .06), g.uniform(-.06, .06); b.tube([(x, y, z - .3), (x + dx, y + dy, z + h + g.uniform(-.05, .1))], .075, "timber", 7); tops.append((x + dx, y + dy))
    for p, q in zip(tops, tops[1:]): [b.beam((*p, z + hh + g.uniform(-.04, .04)), (*q, z + hh + g.uniform(-.04, .04)), .07, .09, "timber_grey") for hh in (h * .5, h * .92)]
    return b.done()


# ---------------------------------------------------------------- the minister's court
PALETTE.update({"jade": ((.045, .20, .13), .35), "jade_pale": ((.20, .40, .29), .4), "obsidian": ((.030, .038, .040), .25), "flame_green": ((.16, 1.0, .46), .5), "flame_deep": ((.015, .60, .24), .5), "patina": ((.075, .20, .155), .55), "marble": ((.50, .52, .48), .5)})
EMIT.update({"flame_green": 1.0, "flame_deep": .9})
PALETTE.update({"court_stone": ((.115, .125, .118), .7), "ash": ((.17, .165, .155), .95)})


def mosaic(x, y, r=8.2, z=.05):
    """Round floor of inlaid stone: bronze lines, jade and marble rings, a double lotus, the eight trigrams, a black mirror at the heart."""
    d = Build("mosaic_base"); circle = lambda q, n=72: [(x + q * math.cos(k * math.tau / n), y + q * math.sin(k * math.tau / n)) for k in range(n)]
    d.prism(circle(r + .55), -.1, .02, "marble", "carved"); d.prism(circle(r), -.1, .035, "bronze"); d.done(walk=True, block=False); b = Build("mosaic"); g = random.Random(1)

    def cell(r0, r1, a0, a1, m, e=.035, dz=0.0):
        n = max(1, int((a1 - a0) * r1 / .5)); ea = lambda q: e / q; lo = [(r0 + e, a0 + ea(r0 + .01) + (a1 - a0 - 2 * ea(r0 + .01)) * k / n) for k in range(n + 1)]; hi = [(r1 - e, a0 + ea(r1) + (a1 - a0 - 2 * ea(r1)) * k / n) for k in range(n + 1)]
        vs = [(x + q * math.cos(t), y + q * math.sin(t), z + dz) for q, t in lo + hi]; b.add(vs, [(k, n + 1 + k, n + 2 + k, k + 1) for k in range(n)], m)
    for r0, r1, n, cols, shift in ((r * .90, r, 48, ("marble", "stone", "marble", "jade_pale"), 0), (r * .83, r * .90, 96, ("jade", "obsidian"), 0), (r * .64, r * .83, 24, ("stone_pale", "stone", "marble"), .5), (r * .60, r * .64, 72, ("obsidian", "jade"), 0), (r * .22, r * .26, 32, ("jade", "marble"), 0)):
        for k in range(n): cell(r0, r1, (k + shift) * math.tau / n, (k + 1 + shift) * math.tau / n, cols[k % len(cols)])
    def petal(a, r0, r1, half, m, dz):  # broad shoulder, drawn-out tip
        n = 14; vs = []
        for i in range(n + 1): t = i / n; q = r0 + (r1 - r0) * t; h = half * 1.7 * (t + .25) ** .55 * (1 - t) ** .75; vs += [(x + q * math.cos(a) - e * math.sin(a), y + q * math.sin(a) + e * math.cos(a), z + dz) for e in (-h, h)]
        b.add(vs, [(2 * i, 2 * i + 2, 2 * i + 3, 2 * i + 1) for i in range(n)], m)
    for k in range(8):
        a = k * math.pi / 4; cell(r * .26, r * .60, a, a + math.pi / 4, "obsidian", 0); p = lambda q, t, dz: (x + q * math.cos(t), y + q * math.sin(t), z + dz)
        for c, r1, half, dz, fill, heart in ((a + math.pi / 8, .592, .128, .010, "patina", "jade_pale"), (a, .575, .150, .034, "marble", "jade")): petal(c, r * .262, r * r1, r * half, "bronze", dz); petal(c, r * .268, r * (r1 - .018), r * (half - .014), fill, dz + .008); petal(c, r * .285, r * (r1 - .10), r * half * .46, heart, dz + .016)
        for j, whole in enumerate(((1, 0, 1), (1, 0, 0), (0, 0, 0), (0, 0, 1), (0, 1, 0), (0, 1, 1), (1, 1, 1), (1, 1, 0))[k]):  # trigrams from the inside out, one to a stone, in the Earlier Heaven order of mirrors against evil: heaven south, earth north
            q = r * (.678 + .045 * j); t = a; w = .085
            for s0, s1 in (((-w, w),) if whole else ((-w, -w * .24), (w * .24, w))): b.add([p(q, t + s0, .014), p(q + .2, t + s0, .014), p(q + .2, t + s1, .014), p(q, t + s1, .014)], [(0, 1, 2, 3)], "obsidian")
    b.add([(px, py, z) for px, py in circle(r * .22 - .05, 48)], [tuple(range(48))], "obsidian"); b.add([(px, py, z + .008) for px, py in circle(r * .15, 48)], [tuple(range(48))], "mirror_dark"); return b.done(walk=True, block=False)


PALETTE["mirror_dark"] = ((.10, .20, .16), .06)


def great_mirror(x, y, rz=0.0, h=3.7, z=0.0):
    """Tall ritual mirror facing -Y: octagonal stone foot, bronze horns that carry the disc, a cast back with rings and bosses."""
    plinth(x, y, .42 + z, h * .34); b = Build("great_mirror"); r = h * .36; c = h - r
    with b.at(x, y, z + .42, rz):
        b.lathe([(r * .75, 0), (r * .7, .12), (r * .4, .24), (r * .32, .42)], "bronze", 20)
        for q in (-1, 1):
            arc = [(q * (r + .10) * math.sin(t), 0, c - (r + .10) * math.cos(t)) for t in (k * 2.2 / 12 for k in range(13))]; b.tube(arc, [.17 - .008 * k for k in range(13)], "bronze", 9)
            e = arc[-1]; b.tube([e, (e[0] + q * .16, 0, e[2] + .18), (e[0] + q * .34, 0, e[2] + .14), (e[0] + q * .32, 0, e[2] - .04)], [.08, .07, .055, .03], "gold", 8)
            for t in (.6, 1.2, 1.8):
                with b.at(q * (r + .10) * math.sin(t), -.15, c - (r + .10) * math.cos(t)): b.blob(.09, "gold", 1, 0, 2)
        with b.at(0, 0, c + r + .1): b.lathe([(.16, -.1), (.22, .05), (.10, .22), (.02, .5)], "gold", 10)
        with b.at(0, 0, c, 0, 1, math.pi / 2):
            b.lathe([(r * .96, -.09), (r, -.05), (r, .06), (r * .95, .09)], "bronze", 48); b.lathe([(r * .88, .08), (r * .88, .105)], "mirror", 48); b.lathe([(r * .935, .085), (r * .92, .11), (r * .895, .085)], "gold", 48)
            for k in range(24):
                with b.at(math.cos(k * math.tau / 24) * r * .955, math.sin(k * math.tau / 24) * r * .955, .09): b.blob(.035, "gold", .7, 0, 1)
            for r0, r1, m in ((.80, .74, "gold"), (.52, .47, "gold"), (.90, .86, "patina")): b.lathe([(r * r0, -.09), (r * (r0 + r1) / 2, -.13), (r * r1, -.09)], m, 40)
            for k in range(8):
                with b.at(math.cos(k * .785) * r * .63, math.sin(k * .785) * r * .63, -.10): b.blob(.12, "patina" if k % 2 else "gold", .6, .15, 2)
            with b.at(0, 0, -.1): b.blob(.2, "gold", .8, 0, 2)
    return b.done()


def flames(b, x, y, z, s=1.0, outer="lan_flame", inner="lan_gold"):
    """Fire: five leaning tongues round three taller, brighter ones."""
    g = random.Random(4)
    for k in range(8):
        core = k > 4; a, w = k * 2.4, g.uniform(0, math.tau); d, r, h = ((.05, .085, g.uniform(.72, 1.0)) if core else (.15, .13, g.uniform(.45, .78)))
        b.tube([(x + s * (math.cos(a) * d * (1 - .6 * t) + .11 * t * math.sin(4 * t + w)), y + s * (math.sin(a) * d * (1 - .6 * t) + .11 * t * math.cos(3.4 * t + w)), z + s * h * t) for t in (0, .12, .28, .45, .62, .8, 1)], [s * r * f for f in (.6, .95, 1.0, .74, .46, .22, .02)], inner if core else outer, 8)


def fire_bowl(x, y, z=0.0, h=1.15, flame="flame_green"):
    """Bronze tripod with a tall still flame. Its light comes from beside the bowl, so no dark disc lies under it."""
    b = Build("fire_bowl"); green = flame == "flame_green"
    with b.at(x, y, z):
        for k in range(3): a = k * math.tau / 3 + .5; b.tube([(math.cos(a) * .36, math.sin(a) * .36, 0), (math.cos(a) * .22, math.sin(a) * .22, h * .5), (math.cos(a) * .34, math.sin(a) * .34, h * .82)], [.05, .04, .05], "patina", 7)
        b.lathe([(.10, h * .62), (.34, h * .74), (.44, h * .95), (.47, h), (.38, h), (.3, h * .92)], "bronze", 20); flames(b, 0, 0, h * .92, 1.0, *(("flame_deep", "flame_green") if green else ("lan_flame", "lan_gold")))
        lamp(b, 0, 0, h + .4, "fire")
    b.done(); glow(x + .5, y - .5, z + h + .5, 60, (.18, 1.0, .50) if green else (1, .5, .16), .2, mirrored=False)


def tripod_cauldron(x, y, z=0.0, s=1.0):
    """Rectangular bronze cauldron on four legs, with upright handles and incense."""
    b = Build("cauldron")
    with b.at(x, y, z, 0, s):
        for i in (-1, 1):
            for j in (-1, 1): b.tube([(i * .5, j * .34, 0), (i * .46, j * .3, .6)], [.09, .12], "patina", 8)
        b.box(-.68, -.48, .55, .68, .48, 1.2, "patina"); b.box(-.64, -.44, 1.2, .64, .44, 1.215, "ash"); [b.box(x0, y0, 1.19, x1, y1, 1.42, "bronze") for x0, y0, x1, y1 in ((-.78, -.58, .78, -.44), (-.78, .44, .78, .58), (-.78, -.44, -.64, .44), (.64, -.44, .78, .44))]; b.at(0, 0, 1.17); b.blob(.52, "ash", .22, .2, 2); b.stack.pop()
        for i in range(-2, 3): b.box(i * .26 - .035, -.53, .6, i * .26 + .035, -.47, 1.16, "gold")
        for j in (-1, 0, 1): b.box(.67, j * .3 - .035, .6, .73, j * .3 + .035, 1.16, "gold")
        for q in (-1, 1): b.tube([(q * .71, -.3, 1.4), (q * .74, -.3, 1.86), (q * .74, .3, 1.86), (q * .71, .3, 1.4)], .065, "bronze", 7)
        for k in range(5): b.tube([(-.3 + k * .15, .08 * (k % 2), 1.25), (-.3 + k * .15, .08 * (k % 2), 1.86)], .016, "cloth_red", 4); b.at(-.3 + k * .15, .08 * (k % 2), 1.88); b.blob(.03, "lan_gold", 1, 0, 1); b.stack.pop()
    return b.done()


def balustrade(points, z=0.0, h=.85, gap=1.5):
    """White stone railing: posts with bud caps, panels with a cloud opening."""
    b = Build("balustrade")
    for (x0, y0), (x1, y1) in zip(points, points[1:]):
        L, a = math.hypot(x1 - x0, y1 - y0), math.atan2(y1 - y0, x1 - x0); n = max(1, round(L / gap)); s = L / n
        with b.at(x0, y0, z, a):
            for k in range(n + 1):
                b.box(k * s - .1, -.1, 0, k * s + .1, .1, h + .1, "marble"); b.at(k * s, 0, h + .1); b.lathe([(.09, 0), (.13, .08), (.12, .2), (.03, .32)], "marble", 10); b.stack.pop()
                if k < n: b.box(k * s + .1, -.06, 0, (k + 1) * s - .1, .06, h * .55, "marble"); b.box(k * s + .1, -.08, h * .78, (k + 1) * s - .1, .08, h * .92, "marble"); b.box((k + .5) * s - .07, -.05, h * .55, (k + .5) * s + .07, .05, h * .78, "marble"); b.box(k * s + .25, -.075, h * .12, (k + 1) * s - .25, .075, h * .42, "carved")
    return b.done()


def palace(x, y, w=18.0, d=8.0, base=2.2, stair=6.4, h=4.4, bays=7):
    """Audience hall facing -Y: marble terrace with grand stairs, red columns, open middle door, two tiers of green tiles."""
    tw, td = w + 4.4, d + 4.6; podium("palace", x, y, tw, td, base, 0, steps=(0,), step_w=stair); f = y - td / 2 + .15; q0 = stair / 2 + .35
    for a, c in (((x - tw / 2 + .15, f), (x - q0, f)), ((x + q0, f), (x + tw / 2 - .15, f)), ((x + tw / 2 - .15, f), (x + tw / 2 - .15, y + td / 2 - .15))): balustrade([a, c], base)
    b, n = Build("palace_risers"), round(base / .16)  # dark risers under pale treads, or the flight is read as a ramp
    for i in range(n): b.box(x - stair / 2 + .02, y - td / 2 - .3 * (i + 1) - .012, base * (n - i - 1) / (n + 1), x + stair / 2 - .02, y - td / 2 - .3 * (i + 1) + .01, base * (n - i) / (n + 1) - .055, "stone_dark")
    b.done(block=False); b = Build("palace"); m = bays // 2; bw = w / bays
    with b.at(x, y, base):
        storey(b, w, d, 0, h, bays, open_bay=m, frame="wood_red"); front = -d / 2 - 1.5
        for i in range(bays + 1):
            px = -w / 2 + i * bw; b.tube([(px, front, 0), (px, front, h - .2)], .2, "wood_red", 14); b.lathe([(.01, 0), (.01, .01)], "stone", 4); b.beam((px, front, h - .45), (px, -d / 2, h - .3), .14, .2, "wood_red")
            with b.at(px, front): b.lathe([(.36, 0), (.32, .16), (.22, .22)], "marble", 14)
            if i < bays: painted_beam(b, px + .2, px + bw - .2, front, h - .72, .5, .22); lan(b, px + bw / 2, front, h - .85, .26, 3, "lan_green" if i % 2 else "lan_gold", .2)
        with b.at(0, -.75): roof(b, w + 2.8, d + 4.1, h - .1, 1.45, skirt=3.45, lift=.6, pitch=.28, tile="tile_green", ridge="patina")
        zz = h + 1.0; storey(b, w - 1.6, d - 1.4, zz, 1.5, bays, frame="wood_red"); [painted_beam(b, -w / 2 + .8 + i * (w - 1.6) / bays, -w / 2 + .8 + (i + 1) * (w - 1.6) / bays, -d / 2 + .62, zz + 1.1, .4, .14) for i in range(bays)]
        signboard(b, 0, -d / 2 + .35, zz + .1, 3.0, 1.15, "gold", "obsidian"); roof(b, w + 1.2, d + 1.4, zz + 1.5, 3.3, gable=2.0, lift=.8, pitch=.28, tile="tile_green", ridge="patina")
        disc(b, 0, -d / 2 + 1.1, 2.0, 1.25, 0, "mirror")
    b.done()
    for i in range(bays): glow(x - w / 2 + (i + .5) * bw, y - d / 2 - 1.0, base + 2.5, 90 if i != m else 160, (1, .55, .16))


def mirror_rack(x, y, rz=0.0, z=0.0, cols=5, rows=3, s=.72):
    """Lacquered frame hung with rows of small round mirrors."""
    b = Build("mirror_rack"); w = cols * s + .3; g = random.Random(cols)
    with b.at(x, y, z, rz):
        for q in (-1, 1): b.box(q * w / 2 - .09, -.09, 0, q * w / 2 + .09, .09, rows * s + .75, "wood_red"); b.box(q * w / 2 - .14, -.45, 0, q * w / 2 + .14, .45, .16, "wood_dark")
        for k in range(rows + 1): b.box(-w / 2 - (.2 if k == rows else 0), -.05, .42 + k * s, w / 2 + (.2 if k == rows else 0), .05, .5 + k * s, "wood_red")
        for i in range(cols):
            for k in range(rows): disc(b, -w / 2 + .15 + (i + .5) * s, -.05, .46 + (k + .5) * s, s * .38, g.uniform(-.2, .2), "mirror" if (i + k) % 4 else "mirror_cold")
    return b.done()


def map_table(x, y, z=0.0, rz=0.0):
    """Long table with the secret water map unrolled under two bronze weights."""
    b = Build("map_table")
    with b.at(x, y, z, rz):
        b.box(-1.2, -.5, .74, 1.2, .5, .84, "wood_red"); [b.box(i * 1.05 - .07, j * .38 - .07, 0, i * 1.05 + .07, j * .38 + .07, .74, "wood_dark") for i in (-1, 1) for j in (-1, 1)]
        b.box(-.95, -.38, .84, .95, .38, .855, "cloth_pale"); [b.tube([(q * .97, -.42, .88), (q * .97, .42, .88)], .045, "wood_pale", 8) for q in (-1, 1)]
        for line in (((-.82, .24), (-.45, .10), (-.12, -.06), (.10, -.33)), ((.02, .32), (-.04, .12), (-.12, -.06)), ((.80, .20), (.52, .02), (.34, -.16), (.10, -.33)), ((.50, .32), (.52, .02))):  # all the waters run together under a red seal
            for (u0, v0), (u1, v1) in zip(line, line[1:]): b.beam((u0, v0, .862), (u1, v1, .862), .05, .01, "paint_blue")
        b.box(.02, -.37, .858, .18, -.23, .874, "cloth_red")
        for q in (-1, 1): b.at(q * .8, .3, .9); b.blob(.08, "gold", .8, .2, 2); b.stack.pop()
    return b.done()


def spirit_ramp(x, y, h, n, w=2.0):
    """Carved marble slab laid over the middle of a flight of n steps that starts at y and goes down along -Y from height h: clouds, waves and a flaming pearl in relief."""
    b = Build("spirit_ramp"); L = .3 * n + .1; run = lambda t: (y - L * t, h + .07 - (h - .06) * t); q = lambda u, t, e=0.0: (x + u, run(t)[0] - e * .5, run(t)[1] + e)
    b.add([q(-w / 2, 0), q(w / 2, 0), q(w / 2, 1), q(-w / 2, 1), (x - w / 2, y, 0), (x + w / 2, y, 0), (x + w / 2, y - L, 0), (x - w / 2, y - L, 0)], [(0, 3, 2, 1), (1, 2, 6, 5), (3, 0, 4, 7), (2, 3, 7, 6)], "carved")
    for u in (-w / 2 + .09, w / 2 - .09): b.tube([q(u, k / 6, .03) for k in range(7)], .085, "marble", 6)
    for t in (.012, .99): b.tube([q(-w / 2 + .09, t, .03), q(w / 2 - .09, t, .03)], .08, "marble", 6)
    for k, (u, t, s, turn) in enumerate(((-.50, .09, .26, 1), (.06, .11, .30, -1), (.56, .12, .24, -1), (-.28, .22, .24, -1), (.34, .24, .27, 1), (-.56, .34, .28, 1), (.02, .37, .22, 1), (.58, .38, .26, -1), (-.44, .52, .26, -1), (.46, .53, .26, 1), (-.10, .66, .28, 1), (.56, .68, .25, -1), (-.56, .69, .24, 1), (.24, .79, .25, -1), (-.34, .80, .26, 1))):  # cloud scrolls
        b.tube([q(u + turn * s * (1 - j / 15) * math.cos(j * .62), t + s * (1 - j / 15) * math.sin(j * .62) / L, .035) for j in range(14)], .042, "marble", 5)
    for k in range(3): b.tube([q(-w / 2 + .2 + (w - .4) * j / 24, .885 + .032 * k + .012 * math.sin(j * 1.05 + k * 2), .03) for j in range(25)], .035, "marble", 5)
    with b.at(*q(0, .52, .06)): b.blob(.17, "gold", .7, 0, 3)
    return b.done(walk=True, block=False)


def gutter(points, z=0.0):
    """Stone-lined drain let into the paving: two kerbs, a dark slot, grate bars."""
    b = Build("gutter")
    for (x0, y0), (x1, y1) in zip(points, points[1:]):
        L = math.hypot(x1 - x0, y1 - y0)
        with b.at(x0, y0, z, math.atan2(y1 - y0, x1 - x0)):
            quad = lambda u0, v0, u1, v1, e, m: b.add([(u0, v0, e), (u1, v0, e), (u1, v1, e), (u0, v1, e)], [(0, 1, 2, 3)], m); n = int(L / .9)
            quad(-.2, -.11, L + .2, .11, .012, "stone_dark")
            for q in (-1, 1):
                for k in range(n): quad(k * L / n + .012, q * .20 - .09, (k + 1) * L / n - .012, q * .20 + .09, .028 + .006 * ((k * 7 + q) % 3), "stone_pale")
            for k in range(int(L / .3)): quad(k * .3 + .1, -.11, k * .3 + .17, .11, .024, "stone")
    return b.done(walk=True, block=False)


def moon_inlay(x, y, r=2.1, z=0.0):
    """Round inlay in the paving: a full moon and a thin one in the same dark sky, inside a ring of cut stones."""
    b = Build("moon_inlay"); ring = lambda q, n=56: [(x + q * math.cos(k * math.tau / n), y + q * math.sin(k * math.tau / n)) for k in range(n)]; flat = lambda pts, e, m: b.add([(px, py, z + e) for px, py in pts], [tuple(range(len(pts)))], m)
    flat(ring(r), .010, "stone_dark")
    for k in range(20):
        a0, a1 = (k + .06) * math.tau / 20, (k + .94) * math.tau / 20; b.add([(x + q * math.cos(a), y + q * math.sin(a), z + .022 + .004 * (k % 3)) for q, a in ((r * .80, a0), (r * .98, a0), (r * .98, (a0 + a1) / 2), (r * .98, a1), (r * .80, a1), (r * .80, (a0 + a1) / 2))], [(0, 1, 2, 5), (5, 2, 3, 4)], ("stone_pale", "stone", "stone_pale", "carved")[k % 4])
    flat(ring(r * .76), .020, "slate_blue"); R = r * .27; full = lambda cx, cy, q: [(cx + q * math.cos(k * math.tau / 40), cy + q * math.sin(k * math.tau / 40)) for k in range(40)]
    flat(full(x - r * .30, y + r * .20, R), .030, "moon_stone"); cx, cy = x + r * .32, y - r * .22; n = 18  # crescent: outer arc and a shifted inner one
    out = [(cx + R * math.cos(t), cy + R * math.sin(t)) for t in (.9 + k * (math.tau - 1.8) / n for k in range(n + 1))]; inn = [(px + (R * .42) * (1 - ((k / n - .5) * 2) ** 2) + 0, py) for k, (px, py) in enumerate(out)]
    b.add([(px, py, z + .030) for px, py in out + inn], [(k, k + 1, n + 2 + k, n + 1 + k) for k in range(n)], "porcelain")
    for u, v in ((-.62, -.14), (-.40, -.50), (-.08, -.30), (.02, .58), (.30, .40), (.52, .18), (.10, .10), (-.12, -.62), (.66, -.16)): px, py = x + r * u, y + r * v; flat([(px + .055 * math.cos(t), py + .055 * math.sin(t)) for t in (j * math.tau / 8 for j in range(8))], .034, "stone_pale")
    return b.done(walk=True, block=False)


PALETTE.update({"slate_blue": ((.050, .064, .088), .6), "moon_stone": ((.62, .50, .26), .5)})


def fire(x, y, z=0.0, s=1.0):
    """Wayfarers' fire that stays orange in daylight: soot, a ring of stones, crossed logs, flames under a black kettle hanging from three poles."""
    b = Build("campfire"); g = random.Random(5); ring = lambda k, n, r, t=0.0: (r * math.cos(k * math.tau / n + t), r * math.sin(k * math.tau / n + t))
    with b.at(x, y, z, 0, s):
        b.lathe([(.88, 0), (.86, .02), (.01, .025)], "soot", 24)
        for k in range(9): hewn_stone(b, *ring(k, 9, .60), -.04, g.uniform(.26, .36), g.uniform(.20, .28), g.uniform(.20, .28), k * .7, k + 1, "stone" if k % 2 else "stone_dark")
        for k in range(5): b.tube([(*ring(k, 5, .44, .3), .08), (*ring(k, 5, -.10, .3), .36)], [.065, .05], "bark", 7)
        b.at(0, 0, .08); b.blob(.28, "day_flame", .35, .4, 2); b.stack.pop(); flames(b, 0, 0, .14, 1.0, "day_flame", "day_core")
        for k in range(3): b.tube([(*ring(k, 3, .98, .55), 0), (*ring(k, 3, -.09, .55), 2.05)], .04, "wood_dark", 7)
        b.tube([(0, 0, 1.86), (0, 0, 1.50)], .015, "obsidian", 5); b.tube([(-.22, 0, 1.32), (-.12, 0, 1.46), (0, 0, 1.50), (.12, 0, 1.46), (.22, 0, 1.32)], .016, "obsidian", 5)
        b.at(0, 0, .98); b.lathe([(.02, 0), (.18, .02), (.27, .13), (.28, .25), (.21, .35), (.23, .38), (.02, .39)], "obsidian", 18); b.stack.pop(); lamp(b, 0, 0, .6, "fire")
    b.done(); glow(x, y, z + .8 * s, 45, (1, .45, .12), .2)


PALETTE.update({"soot": ((.030, .027, .025), .95), "day_flame": ((1.0, .17, .006), .6), "day_core": ((1.0, .46, .03), .6)}); EMIT.update({"day_flame": .55, "day_core": .95})
PALETTE["lan_flame"] = ((1.0, .24, .02), .6); EMIT["lan_flame"] = 1.2


PALETTE.update({"pebble_dark": ((.105, .115, .110), .85), "pebble_pale": ((.40, .39, .34), .8), "pebble_red": ((.27, .115, .07), .8)})


def garden_path(p0, p1, w=1.5, z=.0):
    """Garden paving of pebbles between tiles set on edge: a row of four-petal begonias in square cells, stone kerbs on both sides."""
    b = Build("garden_path"); (x0, y0), (x1, y1) = p0, p1; L = math.hypot(x1 - x0, y1 - y0); n = max(1, round(L / w)); a = L / n; g = random.Random(4)
    with b.at(x0, y0, z, math.atan2(y1 - y0, x1 - x0)):
        flat = lambda pts, e, m: b.add([(u, v, e) for u, v in pts], [tuple(range(len(pts)))], m); quad = lambda u0, v0, u1, v1, e, m: flat([(u0, v0), (u1, v0), (u1, v1), (u0, v1)], e, m)

        def begonia(cx, r, e, m, turn=0.0):  # outline of four overlapping discs
            pts = []
            for k in range(48): t = k * math.tau / 48; f = (t + math.pi / 4) % Q - math.pi / 4; q = r * .5 * (math.cos(f) + math.sqrt(max(0, 1 - math.sin(f) ** 2))); pts.append((cx + q * math.cos(t + turn), q * math.sin(t + turn)))
            flat(pts, e, m)
        quad(0, -w / 2, L, w / 2, .030, "pebble_dark")
        for k in range(n + 1): quad(k * a - .022, -w / 2, k * a + .022, w / 2, .043, "tile_ridge")
        for k in range(n):
            c = (k + .5) * a; begonia(c, a * .47, .043, "tile_ridge"); begonia(c, a * .43, .056, "pebble_pale"); begonia(c, a * .20, .069, "tile_ridge", Q / 2); begonia(c, a * .165, .082, "pebble_red", Q / 2)
            for q in (-1, 1):
                for h in (-1, 1): u, v, d = c + q * a * .37, h * w * .37, a * .075; flat([(u - d, v), (u, v - d), (u + d, v), (u, v + d)], .043, "pebble_red")
        for h in (-1, 1):
            u = 0.0
            while u < L - .05: v = min(L, u + g.uniform(.7, 1.15)); quad(u + .012, h * (w / 2 + .11) - .10, v - .012, h * (w / 2 + .11) + .10, .062 + g.uniform(0, .012), "stone_pale"); u = v
            quad(0, h * (w / 2 + .11) - .13, L, h * (w / 2 + .11) + .13, .046, "stone_dark")
    return b.done(walk=True, block=False)


# ---------------------------------------------------------------- lamps with an outline that survives painting
def garden_lantern(x, y, z=0.0, s=.9, watts=24):
    """Stone garden lantern: stepped foot, slim post, lotus table, tall lit fire box between corner posts, small hipped roof."""
    b = Build("stone_lantern"); ring = [(math.cos(k * math.tau / 6), math.sin(k * math.tau / 6)) for k in range(6)]
    with b.at(x, y, z, -.262, s):  # one lit face straight to the viewer
        b.lathe([(.42, 0), (.42, .10), (.32, .13), (.32, .22), (.17, .30)], "stone", 6); b.lathe([(.125, .28), (.115, .55), (.17, .60), (.115, .65), (.125, .96)], "stone", 6)
        b.lathe([(.14, .92), (.42, 1.05), (.44, 1.14), (.0, 1.15)], "stone_pale", 6); b.lathe([(.27, 1.15), (.27, 1.76)], "lan_gold", 6)
        for k, (c, d) in enumerate(ring):
            e, f = ring[(k + 1) % 6]; b.beam((c * .32, d * .32, 1.14), (c * .32, d * .32, 1.78), .07, .07, "stone_dark"); b.beam((c * .31, d * .31, 1.24), (e * .31, f * .31, 1.24), .05, .08, "stone_dark")
            b.tube([(c * .10, d * .10, 2.14), (c * .30, d * .30, 1.99), (c * .52, d * .52, 1.87), (c * .62, d * .62, 1.92)], [.03, .035, .04, .025], "stone_pale", 5)
        b.lathe([(.0, 1.74), (.54, 1.76), (.54, 1.82), (.30, 1.95), (.11, 2.10)], "stone_dark", 6); b.lathe([(.09, 2.08), (.13, 2.17), (.09, 2.26), (.01, 2.40)], "stone_pale", 8); lamp(b, 0, 0, 1.45)
    b.done(); glow(x + .55 * s, y - .55 * s, z + 1.2 * s, watts, (1, .52, .18), mirrored=False)


def lamp_post(x, y, z=0.0, h=2.9, rz=Q / 2, colour="lan_gold", watts=40):
    """Street lamp: stone drum, red post with a curved arm, one large palace lantern hung well clear of it."""
    b = Build("lamp_post")
    with b.at(x, y, z, rz):
        b.lathe([(.30, 0), (.33, .10), (.27, .27), (.14, .33)], "stone_pale", 10); b.tube([(0, 0, .2), (0, 0, h)], .065, "wood_red", 8); b.lathe([(.10, h), (.11, h + .07), (.02, h + .24)], "gold", 8)
        b.tube([(0, 0, h - .55), (.26, 0, h - .22), (.60, 0, h - .10), (.84, 0, h + .06)], [.05, .05, .042, .022], "wood_red", 6); lan(b, .62, 0, h - .22, .28, 3, colour, .10)
    b.done(); glow(x + math.cos(rz) * .62 + .4, y + math.sin(rz) * .62 - .4, z + h - .9, watts, mirrored=False)


def planter(x, y, w, d, h=.30, rz=0.0):
    """Planting bed with a stone kerb, soil under moss and grass."""
    b = Build("planter")
    with b.at(x, y, 0, rz):
        for q in (-1, 1): b.box(-w / 2, q * d / 2 - .12, 0, w / 2, q * d / 2 + .12, h, "stone_pale"); b.box(q * w / 2 - .115, -d / 2 + .12, 0, q * w / 2 + .115, d / 2 - .12, h - .012, "stone_pale")
        b.box(-w / 2 + .1, -d / 2 + .1, 0, w / 2 - .1, d / 2 - .1, h - .08, "moss")
    b.done(); c, s_ = math.cos(rz), math.sin(rz); g = random.Random(int(x * 7 + y * 3)); grass([(x + u * c - v * s_, y + u * s_ + v * c) for u, v in ((g.uniform(-.44, .44) * w, g.uniform(-.44, .44) * d) for _ in range(int(9 * w * d)))], h - .08, .26, "leaf")


def covered_boat(x, y, z, rz=0.0, length=6.4):
    """The kit's awning boat with its floor boards cut to the hull (at bow and stern they stick out through it)."""
    o = wupeng_boat(x, y, z, rz, length); c, s = math.cos(rz), math.sin(rz)
    for v in o.data.vertices:
        u, w, h = (v.co.x - x) * c + (v.co.y - y) * s, (v.co.y - y) * c - (v.co.x - x) * s, v.co.z - z
        if .25 < h < .31:
            t = min(1, abs(2 * u / length)); low, high = -.18 + .4 * t ** 4, .42 + .55 * t ** 3
            m = max(.02, .78 * max(.05, math.cos(t * Q)) ** .55 * (.62 + .38 * (.26 - low) / (high - low)) - .05); w = max(-m, min(m, w)); v.co.x, v.co.y = x + u * c - w * s, y + u * s + w * c
    return o


PALETTE["well_water"] = ((.028, .105, .135), .12)
EMIT["well_water"] = .15  # a small black pool would be painted as a hole, a bright one as neon


def bucket(b, x, y, z, water=True):
    """Staved wooden bucket with two iron hoops and a rope handle, added to b."""
    with b.at(x, y, z):
        b.lathe([(.13, 0), (.175, .28), (.155, .28), (.15, .20)], "wood_pale", 12)
        for h in (.04, .165): b.lathe([(.138 + h * .16, h), (.138 + h * .16, h + .03)], "iron", 12)
        if water: b.lathe([(.152, .215), (.152, .22)], "well_water", 12)
        b.tube([(.165 * math.cos(k * math.pi / 8), 0, .27 + .21 * math.sin(k * math.pi / 8)) for k in range(9)], .014, "straw", 5)


def windlass_well(x, y, z=0.0, trough=True):
    """Stone well filled almost to the rim, with a windlass, buckets and a water trough on its left. Come to it from +x -y."""
    f = Build("well_floor")
    with f.at(x, y, z, Q / 4): f.lathe([(1.52, -.1), (1.52, .07), (1.46, .10)], "stone_pale.slab", 8)
    f.done(walk=True, block=False); b = Build("well")
    with b.at(x, y, z + .10, Q / 2):
        with b.at(0, 0, 0, Q / 4): b.lathe([(.84, 0), (.84, .10), (.74, .14), (.70, .54), (.82, .60), (.82, .76), (.77, .80), (.58, .80), (.55, .3)], "stone_pale", 8); b.lathe([(.572, .655), (.572, .66)], "well_water", 24)
        for s in (-1, 1):
            b.box(s * 1.04 - .16, -.26, 0, s * 1.04 + .16, .26, .13, "stone"); b.box(s * 1.04 - .065, -.065, .1, s * 1.04 + .065, .065, 1.62, "wood"); b.box(s * 1.04 - .08, -.08, 1.62, s * 1.04 + .08, .08, 1.68, "wood_dark")
            for q in (-1, 1): b.tube([(s * 1.04, q * .22, .12), (s * 1.04, q * .05, .72)], .035, "wood_dark", 6)
        b.tube([(-1.16, 0, 1.44), (1.18, 0, 1.44)], .065, "wood_pale", 10); b.tube([(1.18, 0, 1.44), (1.24, 0, 1.44), (1.24, -.27, 1.27), (1.44, -.27, 1.27)], .026, "wood_dark", 6)
        for k in range(8): b.tube([(-.24 + k * .06, 0, 1.44), (-.19 + k * .06, 0, 1.44)], .10, "straw", 10)
        for r in (.17, .36): b.tube([(-.10 + r * math.cos(k * math.pi / 10), -.08 + r * math.sin(k * math.pi / 10), .664) for k in range(21)], .010, "porcelain", 4)  # ripples
        bucket(b, .10, -.06, .97)
        bucket(b, .98, -.72, 0)
        if trough:
            with b.at(-2.05, -.05, -.10):
                b.box(-.66, -.27, 0, .66, .27, .30, "stone"); b.box(-.58, -.19, .29, .58, .19, .35, "well_water")
                for a in ((-.68, -.29, .68, -.19), (-.68, .19, .68, .29), (-.68, -.19, -.58, .19), (.58, -.19, .68, .19)): b.box(a[0], a[1], .26, a[2], a[3], .42, "stone_pale")
    return b.done()


def wayside_shrine(x, y, z=0.0, rz=0.0):
    """Earth-god shrine by the road: white walls round a dark niche with a tablet, a small tiled gable roof whose ridge curls up, censer and candles."""
    b = Build("shrine")
    with b.at(x, y, z, rz):
        b.box(-.86, -.80, 0, .86, .55, .20, "stone.block"); b.box(-.66, -.46, .20, .66, .46, .30, "stone_pale")
        for q in (-1, 1): b.box(min(q * .30, q * .54), -.36, .30, max(q * .30, q * .54), .38, 1.12, "plaster"); b.box(min(q * .37, q * .47), -.376, .42, max(q * .37, q * .47), -.355, .98, "cloth_red")
        b.box(-.30, .10, .30, .30, .38, 1.12, "stone_dark"); b.box(-.30, -.36, .94, .30, .10, 1.12, "plaster"); b.box(-.24, -.375, .98, .24, -.355, 1.09, "wood_red"); b.box(-.28, -.34, .30, .28, -.10, .46, "cloth_red"); b.box(-.10, -.02, .46, .10, .04, .84, "wood_red"); b.box(-.06, -.035, .52, .06, -.02, .78, "gold")
        for q in (-1, 1): b.add([(q * .54, -.36, 1.12), (q * .54, .38, 1.12), (q * .54, .01, 1.46)], [(0, 1, 2) if q > 0 else (0, 2, 1)], "plaster")
        curve = lambda q, t: (q * .64 * t + .01, 1.52 - .50 * t ** .82 + .05 * t ** 4)
        for q in (-1, 1):
            side = [curve(q, k / 5) for k in range(6)]; b.add([(u, yy, zz) for yy, zz in side for u in (-.72, .72)], [(2 * k, 2 * k + 1, 2 * k + 3, 2 * k + 2) if q > 0 else (2 * k + 1, 2 * k, 2 * k + 2, 2 * k + 3) for k in range(5)], "tile", True)
            for k in range(13): b.tube([(-.72 + k * .12, yy, zz + .012) for yy, zz in side], .030, "tile", 6)
        b.tube([(-.86, .01, 1.74), (-.70, .01, 1.62), (-.40, .01, 1.565), (0, .01, 1.55), (.40, .01, 1.565), (.70, .01, 1.62), (.86, .01, 1.74)], [.022, .048, .058, .060, .058, .048, .022], "tile_ridge", 8)
        with b.at(0, -.62, 0): b.lathe([(.07, .20), (.13, .26), (.14, .36), (.10, .36), (.09, .31)], "iron", 12); [b.tube([(u, 0, .32), (u * 1.3, .01, .58)], .010, "cloth_red", 4) for u in (-.04, 0, .04)]
        for q in (-1, 1):
            with b.at(q * .42, -.62, .20): b.lathe([(.045, 0), (.045, .20), (.02, .215)], "cloth_red", 8); b.tube([(0, 0, .21), (0, 0, .27), (0, 0, .31)], [.018, .022, .003], "lan_gold", 6)
        lamp(b, 0, -.62, .55)
    return b.done()


def rock_steps(x, y, rz, w, n, z_top, rise=.18, run=.32, seed=1):
    """Mountain stairs going down along -y: uneven slabs that overhang dark risers, boulders at both sides."""
    b, side, g = Build("rock_steps"), Build("step_stones"), random.Random(seed)
    with b.at(x, y, 0, rz):
        for i in range(n):
            zz = z_top - rise * (i + 1); a, c = -w / 2 + g.uniform(-.10, .06), w / 2 + g.uniform(-.06, .10); cut = g.uniform(-.45, .45)
            b.box(-w / 2 + .05, -run * (i + 1) + .05, zz - 1.6, w / 2 - .05, -run * i + .05, zz - .085, "stone_dark")
            for u, v in ((a, cut - .015), (cut + .015, c)): b.box(u, -run * (i + 1) - .045, zz - .09, v, -run * i, zz - g.uniform(0, .012), g.choice(("rock_light", "rock", "rock_light", "stone_pale") if i > 2 else ("rock_light",) * 4))
    b.done(walk=True, block=False)
    with side.at(x, y, 0, rz):
        for q in (-1, 1):
            for i in range(0, n, 2): s = g.uniform(.45, .80); hewn_stone(side, q * (w / 2 + .12 + s * .42), -run * (i + .9) + g.uniform(-.1, .1), z_top - rise * (i + 2) - .55, s, s * 1.1, .62 + s * .45, g.uniform(-.4, .4), seed * 40 + i + (q > 0), g.choice(("rock_light", "rock")))
    return side.done()


def flight(name, x, y, rz, w, n, z_top, rise, run, foot, rail, last="stone_pale"):
    """Broad steps going down along -y: pale slabs that overhang dark risers, between two sloping side walls whose top line is rail [(y, z), ...]. Returns the builder of the side walls, still open."""
    b, side, g = Build(name), Build(name + "_sides"), random.Random(n)
    with b.at(x, y, 0, rz):
        for i in range(n):
            zz, y0, y1, m = z_top - rise * (i + 1), -run * (i + 1), -run * i, max(2, round(w / 1.3)) + i % 2; b.box(-w / 2, y0 + .06, foot, w / 2, y1 + .05, zz - .08, "stone_dark")
            cuts = [-w / 2] + [-w / 2 + w * k / m + g.uniform(-.15, .15) for k in range(1, m)] + [w / 2]
            for u, v in zip(cuts, cuts[1:]): b.box(u + .012, y0, zz - .08, v - .012, y1 + .05, zz, last if i == n - 1 else "stone_pale")
    b.done(walk=True, block=False); prof = rail + [(rail[-1][0], foot), (rail[0][0], foot)]; m = len(prof)
    with side.at(x, y, 0, rz):
        for q in (-1, 1):
            u0, u1 = sorted((q * w / 2, q * (w / 2 + .34))); um = (u0 + u1) / 2
            side.add([(u, *p) for u in (u0, u1) for p in prof], [tuple(range(m)), tuple(range(2 * m - 1, m - 1, -1))] + [(k, k + m, (k + 1) % m + m, (k + 1) % m) for k in range(m)], "stone.block")
            for p, r in zip(rail, rail[1:]): side.beam((um, p[0], p[1] + .03), (um, r[0], r[1] + .03), .42, .09, "stone_pale")
    return side


def landing(x, y, rz=0.0, w=2.6, n=4, z_top=.07, water=-1.05, rise=.25, run=.52):
    """Boat landing going down along -y from a quay, a mooring post at each lower end."""
    end, low = -run * n, z_top - rise * n; side = flight("landing", x, y, rz, w, n, z_top, rise, run, water - .8, [(.05, z_top + .10), (-.30, z_top + .10), (end + .05, low + .22), (end - .36, low + .22)], "stone")
    with side.at(x, y, 0, rz):
        for um in (-w / 2 - .17, w / 2 + .17):
            side.tube([(um, end - .17, low + .2), (um, end - .17, low + 1.02)], .10, "wood_dark", 10); side.tube([(um, end - .17, low + 1.02), (um, end - .17, low + 1.08)], .12, "wood_dark", 10)
            for k in range(3): side.tube([(um, end - .17, low + .62 + k * .06), (um, end - .17, low + .67 + k * .06)], .125, "straw", 10)
    return side.done()
