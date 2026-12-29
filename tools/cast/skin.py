"""Glow of a skin, kept in its alpha: 1 is none, .1 shines fully (0 would lose the colour in WebP).

A spot is {"at": (x, y or None, z), "radius": metres, "colour": rgb, "near": how far a colour may be off (.35)}: what has about
this colour inside the ball shines. With y None the ball sits on the skin seen from the front. "paint": rgb lights an ember of
that colour there instead, whatever the skin was.
"""
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree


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
