"""What is done to a skin once a model is rigged, all of it asked for in cast.json. Textures are numpy arrays, rows from the bottom.

"dye" gives a cloth, a hide or stone another colour and keeps its brush strokes. It takes what is moved by "bones" (by the beginning of the
name, all of the body without) and has a "hue": [from, to] in turns (across 1 if from > to), a saturation from "least" to "most" and is no lighter than "light". Without "least"
greys belong to it whatever their hue. "to": colours from its darkest to its lightest place.

"edges" lightens what stands out, as a brush does: {"bones": ..., "to": rgb, "much": 0 to 1}.

"water" turns cloth into the surface of a still pool: chosen as in "dye", {"below": [height where it is all water, height where it begins],
"rings": [[degrees from the front, height, metres], ...] where something has touched it, "to": colours from the depth to the sheen}. The light
on it shines a little. It comes first: "dye" sees the water too.

"glow" is kept in the alpha: 1 is none, .1 shines fully (0 would lose the colour in WebP). A spot is {"at": (x, y or None, z), "radius": metres,
"colour": rgb, "near": how far a colour may be off (.35), "much": how strongly (1)}: what has about this colour inside the ball shines. With y
None the ball sits on the skin seen from the front. "paint": rgb lights an ember of that colour there instead, whatever the skin was; with
"colour" as well only what has that colour burns, as fire in the cracks of a stone.
"""
import os, subprocess
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree
PY, ENV = os.environ["GAMES_ART"] + "/venv/bin/python", {k: v for k, v in os.environ.items() if not k.startswith("PYTHON")}


def load(webp):
    """the colours of a skin, 0 to 1"""
    tmp = webp + ".npy"; subprocess.run([PY, "-c", "import cv2, numpy as np, sys; np.save(sys.argv[2], cv2.imread(sys.argv[1], 1)[::-1, :, ::-1])", webp, tmp], check=True, env=ENV); rgb = np.load(tmp).astype(np.float32) / 255; os.remove(tmp); return rgb


def save(webp, rgb, a=None):
    tmp = webp + ".npy"; np.save(tmp, (np.dstack([rgb[..., ::-1]] + ([] if a is None else [a]))[::-1] * 255 + .5).astype(np.uint8))
    subprocess.run([PY, "-c", "import cv2, numpy as np, sys; cv2.imwrite(sys.argv[1], np.load(sys.argv[2]), [cv2.IMWRITE_WEBP_QUALITY, 90])", webp, tmp], check=True, env=ENV); os.remove(tmp)


class Surface:
    """What of the mesh lies under every texel of its skin, a little beyond the seams as well."""

    def __init__(self, me, N, beyond=2.5):
        me.calc_loop_triangles(); uvs = np.array([u.uv[:] for u in me.uv_layers.active.data]) * N; self.co = np.array([v.co[:] for v in me.vertices]); self.normal = np.array([v.normal[:] for v in me.vertices])
        self.edges = np.array([e.vertices[:] for e in me.edges]); self.corners = np.zeros((N, N, 3), int); self.share = np.zeros((N, N, 3), np.float32); out = np.full((N, N), 1e9, np.float32)
        for t in me.loop_triangles:
            p = uvs[list(t.loops)]; area = (p[1][0] - p[0][0]) * (p[2][1] - p[0][1]) - (p[1][1] - p[0][1]) * (p[2][0] - p[0][0])
            if abs(area) < 1e-6: continue
            (l, b), (r, h) = np.maximum(np.floor(p.min(0)).astype(int) - 3, 0), np.minimum(np.ceil(p.max(0)).astype(int) + 4, N); y, x = np.mgrid[b:h, l:r] + .5; opposite = [(p[1], p[2]), (p[2], p[0]), (p[0], p[1])]
            w = np.stack([(d[0] - c[0]) * (y - c[1]) - (d[1] - c[1]) * (x - c[0]) for c, d in opposite], -1) / area; past = (-w * [abs(area) / max(np.hypot(*(d - c)), 1e-6) for c, d in opposite]).max(-1)
            mine = (past < beyond) & (np.maximum(past, 0) < out[b:h, l:r]); out[b:h, l:r][mine] = np.maximum(past, 0)[mine]; self.corners[b:h, l:r][mine] = t.vertices[:]; self.share[b:h, l:r][mine] = w[mine]
        self.on = out < 1e9

    def of(self, values):
        """a number or vector of every vertex, spread over the skin"""
        values = np.asarray(values, np.float32); return np.einsum("ijk,ijk...->ij...", self.share, values[self.corners])

    def led(self, body, bones):
        """where these bones move the body more than all others"""
        mine = {g.index for g in body.vertex_groups if g.name.startswith(tuple(bones))}; return self.on & (self.of([sum(g.weight for g in v.groups if g.group in mine) for v in body.data.vertices]) > .5)

    def ridges(self):
        """for every vertex how much it stands out from its neighbours, -1 to 1"""
        a, b = self.edges.T; way = self.co[b] - self.co[a]; way /= np.maximum(np.linalg.norm(way, axis=1), 1e-6)[:, None]; total, count = np.zeros(len(self.co)), np.zeros(len(self.co))
        for i, d in ((a, -way), (b, way)): np.add.at(total, i, (self.normal[i] * d).sum(1)); np.add.at(count, i, 1)
        out = total / np.maximum(count, 1); soft, count = out.copy(), np.ones(len(out)); np.add.at(soft, a, out[b]); np.add.at(soft, b, out[a]); np.add.at(count, a, 1); np.add.at(count, b, 1); return soft / count


def ramp(u, colours):
    """the colour at u (0 to 1) of a row of colours"""
    to = np.array(colours, np.float32); return np.stack([np.interp(u, np.linspace(0, 1, len(to)), to[:, i]) for i in range(3)], -1)


def chosen(rgb, on, body, want):
    """how much every texel is meant (0 to 1) and how light it is among those that are"""
    top, low = rgb.max(2), rgb.min(2); c = np.maximum(top - low, 1e-6); s = c / np.maximum(top, 1e-6); R, G, B = np.moveaxis(rgb, 2, 0); hue = np.where(top == R, (G - B) / c, np.where(top == G, 2 + (B - R) / c, 4 + (R - G) / c)) / 6 % 1
    a, b = want.get("hue", (0, .9999)); off = np.minimum((a - hue) % 1, (hue - b) % 1) * (((hue - a) % 1) > ((b - a) % 1)); k = np.clip(1 - off / .02, 0, 1); k = k if "least" in want else np.maximum(k, np.clip((.2 - s) / .06, 0, 1)); k *= np.clip((s - want.get("least", -1)) / .08, 0, 1) * np.clip((want.get("most", 2) - s) / .08, 0, 1) * np.clip((want.get("light", 2) - top) / .08, 0, 1)
    k *= on.led(body, want["bones"]) if "bones" in want else on.on; dark, light = np.percentile(top[k > .5], (4, 97)); return k, np.clip((top - dark) / (light - dark), 0, 1)


def dye(rgb, on, body, dyes):
    """the skin with other colours on its cloth"""
    for d in dyes: k, u = chosen(rgb, on, body, d); rgb = rgb + (ramp(u, d["to"]) - rgb) * k[..., None]; print("DYED %.2f %%" % (100 * float((k > .5).mean())))
    return rgb


def edges(rgb, on, body, asked):
    """the skin with lighter edges"""
    out = on.of(on.ridges())
    for e in asked:
        here = on.led(body, e["bones"]) if "bones" in e else on.on; a, b = np.percentile(out[here], (72, 97)); k = np.clip((out - a) / (b - a), 0, 1) ** 1.3 * here * e["much"]; rgb = rgb + (np.array(e["to"], np.float32) - rgb) * k[..., None]
    return rgb


def water(rgb, on, body, pools):
    """(the skin with still water on it, how much each place shines)"""
    x, y, z = np.moveaxis(on.of(on.co), 2, 0); shine = np.zeros(rgb.shape[:2], np.float32); around, away = np.arctan2(x, -y), np.maximum(np.hypot(x, y), .12); chance = lambda *n: np.sin(sum(k * f for k, f in zip(n, (12.99, 78.23, 37.72)))) * 43758.5 % 1
    for p in pools:
        full, begins = p["below"]; k, u = chosen(rgb, on, body, p); brim = begins + .018 * np.sin(5 * around + 1) + .010 * np.sin(11 * around); wet = np.clip((brim - z) / (begins - full), 0, 1); deep = np.clip((begins - z) / begins, 0, 1)
        # glints: short level strokes, many far off (high on the cloth), few and wide apart near the ground
        row = 26 * deep ** .75; n = np.floor(row); place = around / (.55 + .5 * chance(n, 3)) + chance(n, 1); m = np.floor(place); there = chance(n, m, 2) < .62 - .5 * deep; high = np.clip(1.6 - np.abs(row - n - .5) / .16, 0, 1); wide = np.clip(1.5 - np.abs(place - m - .3 - .4 * chance(n, m, 5)) / (.10 + .16 * chance(n, m, 7)), 0, 1); glint = there * high * wide * (.4 + .6 * chance(n, m, 9)) * (1 - .5 * deep)
        ring = np.zeros_like(z)
        for side, height, r in p["rings"]: far = np.hypot(((around - np.radians(side) + np.pi) % (2 * np.pi) - np.pi) * away, (z - height) * 2.6) / r; ring = np.maximum(ring, np.clip(1.5 - np.abs((far * 3.5) % 1 - .5) / .16, 0, 1) * np.clip(1.15 - far, 0, 1) * (far > .1))
        edge = np.exp(-((brim - z - .010) / .009) ** 2); lit = np.clip(.75 * glint + .6 * ring + .55 * edge, 0, 1); light = np.clip(.36 * (1 - deep) ** 1.5 + .22 * u + lit, 0, 1); w = k * np.clip(wet * 8, 0, 1)
        rgb = rgb + (ramp(light, p["to"]) - rgb) * w[..., None]; shine = np.maximum(shine, .4 * w * lit); print("WATER %.2f %%" % (100 * float((w > .5).mean())))
    return rgb, shine


def glow(rgb, on, me, spots, shine=0):
    """(the skin, its alpha)"""
    g = np.zeros(rgb.shape[:2], np.float32) + shine; place = on.of(on.co); tree = BVHTree.FromPolygons([v.co for v in me.vertices], [p.vertices for p in me.polygons])
    for spot in spots:
        at = spot["at"]
        if at[1] is None:
            at = tree.ray_cast(Vector((at[0], -9, at[2])), Vector((0, 1, 0)))[0]
            if at is None: print("GLOW: nothing at", spot["at"]); continue
        far = np.where(on.on, np.linalg.norm(place - np.array(at), axis=2) / spot["radius"], 9); k = np.clip(4 - 4 * far, 0, 1)
        if "colour" in spot: k *= np.clip(2 - 2 * np.linalg.norm(rgb - np.array(spot["colour"]), axis=2) / spot.get("near", .35), 0, 1)
        elif "paint" in spot: k = np.clip(1.6 - 1.6 * far, 0, 1)
        if "paint" in spot: core = np.zeros_like(k) if "colour" in spot else np.clip(2 - 4 * far, 0, 1); rgb = rgb + (np.array(spot["paint"]) * (1 - .6 * core[..., None]) + .6 * core[..., None] - rgb) * k[..., None]
        g = np.maximum(g, k * spot.get("much", 1))
    print("GLOW %.2f %%" % (100 * float((g > .5).mean()))); return rgb.astype(np.float32), 1 - .9 * g
