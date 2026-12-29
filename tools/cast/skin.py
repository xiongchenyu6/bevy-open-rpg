"""What is done to a skin once a model is rigged, all of it asked for in cast.json. Textures are numpy arrays, rows from the bottom.

"dye" gives a cloth another colour and keeps its brush strokes: {"bones": what moves it, by the beginning of the name, "hue": [from, to] in
turns, across 1 if from > to, "least": saturation below which nothing is touched, "to": colours from its darkest to its lightest place}.

"glow" is kept in the alpha: 1 is none, .1 shines fully (0 would lose the colour in WebP). A spot is {"at": (x, y or None, z), "radius": metres, "colour": rgb, "near": how far a colour may be off (.35)}: what has about
this colour inside the ball shines. With y None the ball sits on the skin seen from the front. "paint": rgb lights an ember of
that colour there instead, whatever the skin was.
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


def dye(rgb, body, dyes):
    """the texture `rgb` of the rigged `body` with other colours on its cloth"""
    N = rgb.shape[0]; rgb = rgb.copy(); me = body.data; me.calc_loop_triangles(); uvs = np.array([u.uv[:] for u in me.uv_layers.active.data]) * N; names = [g.name for g in body.vertex_groups]
    for d in dyes:
        mine = {i for i, n in enumerate(names) if n.startswith(tuple(d["bones"]))}; led = np.array([sum(g.weight for g in v.groups if g.group in mine) for v in me.vertices]); cloth = np.zeros((N, N), bool)
        for t in me.loop_triangles:
            if led[list(t.vertices)].mean() < .5: continue
            p = uvs[list(t.loops)]; a, b = np.maximum(np.floor(p.min(0)).astype(int) - 3, 0), np.minimum(np.ceil(p.max(0)).astype(int) + 4, N); y, x = np.mgrid[a[1]:b[1], a[0]:b[0]] + .5; far = np.full(x.shape, -9.0); way = np.sign((p[1][0] - p[0][0]) * (p[2][1] - p[0][1]) - (p[1][1] - p[0][1]) * (p[2][0] - p[0][0]))
            for q, r in ((p[0], p[1]), (p[1], p[2]), (p[2], p[0])): far = np.maximum(far, -way * ((r[0] - q[0]) * (y - q[1]) - (r[1] - q[1]) * (x - q[0])) / max(np.hypot(*(r - q)), 1e-6))
            cloth[a[1]:b[1], a[0]:b[0]] |= far < 2.5
        top, low = rgb.max(2), rgb.min(2); c = np.maximum(top - low, 1e-6); R, G, B = np.moveaxis(rgb, 2, 0); hue = np.where(top == R, (G - B) / c, np.where(top == G, 2 + (B - R) / c, 4 + (R - G) / c)) / 6 % 1
        a, b = d["hue"]; off = np.minimum((a - hue) % 1, (hue - b) % 1) * (((hue - a) % 1) > ((b - a) % 1)); k = np.clip(1 - off / .02, 0, 1) * np.clip((c / np.maximum(top, 1e-6) - d["least"]) / .08, 0, 1) * cloth
        of = top[k > .5]; dark, light = np.percentile(of, (4, 97)); u = np.clip((top - dark) / (light - dark), 0, 1); to = np.array(d["to"], np.float32); at = np.linspace(0, 1, len(to)); new = np.stack([np.interp(u, at, to[:, i]) for i in range(3)], 2)
        rgb += (new - rgb) * k[..., None]; print("DYED %.2f %% of the skin, value %.2f to %.2f" % (100 * float((k > .5).mean()), dark, light))
    return rgb.astype(np.float32)


def glow(rgb, me, spots):
    """(rgb, alpha) for the texture `rgb` (rows from the bottom) of mesh `me`"""
    N = rgb.shape[0]; rgb = rgb.copy(); g = np.zeros((N, N), np.float32); uvs = np.array([u.uv[:] for u in me.uv_layers.active.data]) * N; co = np.array([v.co for v in me.vertices]); faces = [(np.array(p.vertices), list(p.loop_indices), np.array(p.center)) for p in me.polygons if len(p.vertices) == 3]
    tree = BVHTree.FromPolygons([v.co for v in me.vertices], [p.vertices for p in me.polygons]) if any(s["at"][1] is None for s in spots) else None
    for spot in spots:
        at, r = spot["at"], spot["radius"]
        if at[1] is None:
            at = tree.ray_cast(Vector((at[0], -9, at[2])), Vector((0, 1, 0)))[0]
            if at is None: print("GLOW: nothing at", spot["at"]); continue
        at = np.array(at); far = np.full((N, N), 9.0, np.float32)  # distance of every texel's place on the body, in radii
        for v, l, c in faces:
            if np.linalg.norm(co[v] - at, axis=1).min() > r + .06: continue
            t = uvs[l]; a, b = np.maximum(np.floor(t.min(0)).astype(int) - 2, 0), np.minimum(np.ceil(t.max(0)).astype(int) + 3, N); y, x = np.mgrid[a[1]:b[1], a[0]:b[0]] + .5; area = (t[1][0] - t[0][0]) * (t[2][1] - t[0][1]) - (t[1][1] - t[0][1]) * (t[2][0] - t[0][0])
            if abs(area) < 1e-6 or not x.size: continue
            w = np.stack([(t[j][0] - t[i][0]) * (y - t[i][1]) - (t[j][1] - t[i][1]) * (x - t[i][0]) for i, j in ((1, 2), (2, 0), (0, 1))], -1) / area; size = np.sqrt(abs(area)); inside = (w * size > -1.6).all(-1); d = np.linalg.norm(w @ co[v] - at, axis=-1) / r; box = far[a[1]:b[1], a[0]:b[0]]; box[inside] = np.minimum(box, d)[inside]
        ball = np.clip(4 - 4 * far, 0, 1)
        if "paint" in spot: k = np.clip(1.6 - 1.6 * far, 0, 1)[..., None]; core = np.clip(2 - 4 * far, 0, 1)[..., None]; rgb = rgb * (1 - k) + (np.array(spot["paint"]) * (1 - .6 * core) + .6 * core) * k; g = np.maximum(g, k[..., 0])
        else: g = np.maximum(g, ball * np.clip(2 - 2 * np.linalg.norm(rgb - np.array(spot["colour"]), axis=2) / spot.get("near", .35), 0, 1))
    print("GLOW %.2f %%" % (100 * float((g > .5).mean()))); return rgb.astype(np.float32), 1 - .9 * g
