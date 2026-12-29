"""Landscape and props for the Xianling places: sculpted ground, cliffs, boulders, moso bamboo, streams and falls,
crystals, arrays, temple ruins, herb garden, harbour.

These places are laid out in screen terms: u runs right and v runs away from the viewer, both in metres on the
ground, so the picture spans u +-24 and v +-25.5 at z 0 and one metre of height lifts a point like 1.38 m of v.
"""
import math
import random

import bpy
import numpy as np
from mathutils import Matrix, Vector

import kit
from kit import *

S2 = math.sqrt(.5)
PALETTE.update({
    "culm": ((.13, .21, .055), .45), "culm_old": ((.24, .25, .085), .5), "culm_ring": ((.42, .46, .32), .8), "frond": ((.075, .17, .035), .65), "frond_pale": ((.17, .27, .06), .65),
    "fern": ((.06, .15, .04), .8), "litter": ((.22, .15, .06), .95), "rope": ((.33, .25, .14), .95), "bronze": ((.10, .13, .09), .45), "char": ((.012, .011, .012), .95),
    "crystal": ((.10, .40, .58), .12), "crystal_dark": ((.035, .05, .085), .12), "moonglow": ((.22, .70, 1.0), .4), "moonface": ((.55, .86, 1.0), .4), "jade_glow": ((.16, .95, .72), .4), "ember_glow": ((1.0, .16, .03), .5),
    "violet_glow": ((.52, .20, 1.0), .4), "net": ((.20, .17, .12), .95), "fish": ((.38, .40, .40), .35), "wood_grey": ((.17, .15, .13), .85), "tile_moss": ((.075, .09, .05), .85),
    "vermilion": ((.23, .055, .035), .7), "sand": ((.34, .30, .22), .95), "pearl": ((.70, .74, .78), .35), "herb_violet": ((.26, .10, .36), .8), "herb_white": ((.62, .60, .50), .8), "sail": ((.34, .16, .075), .9), "sand_dark": ((.25, .24, .20), .9), "wet_mud": ((.034, .024, .016), .4), "trodden": ((.115, .080, .048), .95), "singed": ((.075, .070, .066), .95),
})
PALETTE.update({"berry": ((.40, .050, .025), .6), "petal_gold": ((.56, .36, .05), .8), "root_slice": ((.52, .43, .28), .9), "herb_dry": ((.19, .24, .09), .9), "bark_cut": ((.42, .31, .18), .9)})
PALETTE.update({"soot": ((.030, .028, .030), .9), "fissure": ((1.0, .15, .02), .6), "scorched": ((.095, .085, .082), .9), "gilt": ((.42, .29, .09), .35), "flame": ((1.0, .30, .045), .5), "lampglow": ((1.0, .50, .16), .6), "net_pale": ((.40, .34, .23), .95)})
EMIT.update({"flame": 3.2, "lampglow": 4.2, "moonglow": 1.15, "moonface": 2.6, "jade_glow": 3.0, "ember_glow": 5.0, "fissure": 1.5, "violet_glow": 5.0, "crystal": .22})


def _done(self, walk=False, block=True, collection=None):
    """Build.done with materials set before validate(): validate drops the back of double-sided faces, and
    the kit assigned materials after it, so everything built after such a face got its neighbour's material."""
    me = bpy.data.meshes.new(self.name); me.from_pydata(self.v, [], self.f)
    for name in self.mats: me.materials.append(mat(name))
    me.polygons.foreach_set("material_index", self.m); me.polygons.foreach_set("use_smooth", self.s); me.validate(); me.update(); o = bpy.data.objects.new(self.name, me); o["walk"], o["block"] = bool(walk), bool(block); (collection or bpy.context.scene.collection).objects.link(o); return o


kit.Build.done = _done


def P(u, v):
    return (u - v) * S2, (u + v) * S2


def A(deg):
    """Facing for ANCHORS from a direction in the picture: 0 right, 90 away, 270 towards the viewer."""
    return (deg + 45) % 360


def T(deg):
    """The same direction in radians, for rz."""
    return math.radians(deg + 45)


def anchor(u, v, deg, reach=1.2):
    x, y = P(u, v)
    return round(x, 2), round(y, 2), A(deg), reach


# ---------------------------------------------------------------- noise on arrays
def _hash(x, y, z, seed):
    n = (x.astype(np.int64) * 374761393 + y.astype(np.int64) * 668265263 + z.astype(np.int64) * 1440662683 + seed * 69069) & 0xffffffff
    n = ((n ^ (n >> 13)) * 1274126177) & 0xffffffff
    n = ((n ^ (n >> 15)) * 2246822519) & 0xffffffff
    return ((n ^ (n >> 16)) & 0xffffff) / 0xffffff


def vnoise(x, y, z=0.0, seed=0):
    """Smooth value noise in -1..1."""
    x, y, z = np.broadcast_arrays(np.asarray(x, float), np.asarray(y, float), np.asarray(z, float))
    i, j, k = np.floor(x), np.floor(y), np.floor(z); a, b, c = x - i, y - j, z - k
    a, b, c = (t * t * t * (t * (t * 6 - 15) + 10) for t in (a, b, c)); out = 0
    for di, wa in ((0, 1 - a), (1, a)):
        for dj, wb in ((0, 1 - b), (1, b)):
            for dk, wc in ((0, 1 - c), (1, c)): out = out + _hash(i + di, j + dj, k + dk, seed) * wa * wb * wc
    return out * 2 - 1


def fbm(x, y, z=0.0, seed=0, octaves=4):
    out, amp, total = 0, 1.0, 0
    for o in range(octaves): out = out + vnoise(np.asarray(x) * 2 ** o, np.asarray(y) * 2 ** o, np.asarray(z) * 2 ** o, seed + o * 17) * amp; total += amp; amp *= .5
    return out / total


def facets(p, size, seed=0, tilt=.5):
    """Broken-rock relief: every cell of space gets its own tilted plane."""
    q = p / size; base = np.floor(q); best = np.full(len(p), 1e9); value = np.zeros(len(p))
    for i in (-1, 0, 1):
        for j in (-1, 0, 1):
            for k in (-1, 0, 1):
                c = base + (i, j, k); r = [_hash(c[:, 0], c[:, 1], c[:, 2], seed + s) for s in range(7)]
                d = q - c - np.stack(r[:3], 1); dist = (d ** 2).sum(1); hit = dist < best
                best[hit] = dist[hit]; value[hit] = (r[3] - .5 + tilt * ((r[4] - .5) * d[:, 0] + (r[5] - .5) * d[:, 1] + (r[6] - .5) * d[:, 2]) * 2)[hit]
    return value


def smooth(a, b, x):
    t = np.clip((np.asarray(x, float) - a) / (b - a), 0, 1); return t * t * (3 - 2 * t)


def mix(a, b, k):
    k = np.asarray(k, float)
    if (np.shape(a)[-1:] == (3,) or np.shape(b)[-1:] == (3,)) and not (k.ndim > 1 and k.shape[-1] in (1, 3)): k = k[..., None]
    return a * (1 - k) + np.asarray(b) * k


def curve(points, n=14):
    """Smooth line through points of any dimension."""
    p = np.array(points, float); p = np.vstack([2 * p[0] - p[1], p, 2 * p[-1] - p[-2]]); out = []
    for i in range(1, len(p) - 2):
        t = np.linspace(0, 1, n, endpoint=False)[:, None]
        out.append(.5 * (2 * p[i] + (p[i + 1] - p[i - 1]) * t + (2 * p[i - 1] - 5 * p[i] + 4 * p[i + 1] - p[i + 2]) * t ** 2 + (3 * p[i] - p[i - 1] - 3 * p[i + 1] + p[i + 2]) * t ** 3))
    return np.vstack(out + [p[-2:-1]])


def near(line, U, V):
    """Distance to a line of (u, v, ...) and its remaining values at the nearest point."""
    line = np.asarray(line, float); best = np.full(np.shape(U), 1e9); extra = np.zeros(np.shape(U) + (line.shape[1] - 2,))
    for a, b in zip(line, line[1:]):
        d = b[:2] - a[:2]; t = np.clip(((U - a[0]) * d[0] + (V - a[1]) * d[1]) / max(d @ d, 1e-9), 0, 1); dist = np.hypot(U - a[0] - d[0] * t, V - a[1] - d[1] * t); hit = dist < best
        best[hit] = dist[hit]
        if extra.shape[-1]: extra[hit] = (a[2:] + (b[2:] - a[2:]) * t[..., None])[hit]
    return best, extra


# ---------------------------------------------------------------- meshes from arrays
def tinted(name="land", rough=.95, bump=.35, glow=0.0, speck=(.74, 1.22)):
    """Material that takes its colour from the mesh and adds grain."""
    m = bpy.data.materials.get(name)
    if m: return m
    m = bpy.data.materials.new(name); m.use_nodes = True; nt = m.node_tree; bsdf = nt.nodes["Principled BSDF"]; bsdf.inputs["Roughness"].default_value = rough
    col, geo, noise_, ramp, mul = (nt.nodes.new("ShaderNode" + n) for n in ("Attribute", "NewGeometry", "TexNoise", "MapRange", "VectorMath"))
    col.attribute_name = "tint"; noise_.inputs["Scale"].default_value, noise_.inputs["Detail"].default_value = 2.6, 8; mul.operation = "SCALE"
    ramp.inputs["From Min"].default_value, ramp.inputs["From Max"].default_value, ramp.inputs["To Min"].default_value, ramp.inputs["To Max"].default_value = .32, .68, *speck
    nt.links.new(geo.outputs["Position"], noise_.inputs["Vector"]); nt.links.new(noise_.outputs["Fac"], ramp.inputs["Value"]); nt.links.new(col.outputs["Color"], mul.inputs[0]); nt.links.new(ramp.outputs["Result"], mul.inputs["Scale"]); nt.links.new(mul.outputs[0], bsdf.inputs["Base Color"])
    if glow > .5: nt.links.remove(bsdf.inputs["Base Color"].links[0]); bsdf.inputs["Base Color"].default_value = (.01, .01, .01, 1)  # a light, not a lit surface
    if glow: nt.links.new(mul.outputs[0], bsdf.inputs["Emission Color"]); bsdf.inputs["Emission Strength"].default_value = glow
    if bump:
        b = nt.nodes.new("ShaderNodeBump"); b.inputs["Strength"].default_value, b.inputs["Distance"].default_value = bump, .12; nt.links.new(noise_.outputs["Fac"], b.inputs["Height"]); nt.links.new(b.outputs[0], bsdf.inputs["Normal"])
    return m


def data(name, verts, faces, material, colour=None, smooth_=True):
    """Mesh datablock from arrays; faces is an (n, 3 or 4) array, colour one row per vertex."""
    verts, faces = np.asarray(verts, np.float32), np.asarray(faces, np.int32); me = bpy.data.meshes.new(name); k = faces.shape[1]
    me.vertices.add(len(verts)); me.vertices.foreach_set("co", verts.ravel()); me.loops.add(faces.size); me.loops.foreach_set("vertex_index", faces.ravel())
    me.polygons.add(len(faces)); me.polygons.foreach_set("loop_start", np.arange(0, faces.size, k, dtype=np.int32)); me.polygons.foreach_set("use_smooth", np.full(len(faces), smooth_))
    if colour is not None:
        c = me.color_attributes.new("tint", "FLOAT_COLOR", "POINT"); c.data.foreach_set("color", np.concatenate([np.clip(colour, 0, 9), np.ones((len(colour), 1))], 1).astype(np.float32).ravel())
    me.materials.append(material if not isinstance(material, str) else mat(material)); me.update(); me.validate(); return me


def place(name, me, matrix=None, walk=False, block=True):
    o = bpy.data.objects.new(name, me); o["walk"], o["block"] = bool(walk), bool(block); o.matrix_world = matrix or Matrix(); bpy.context.scene.collection.objects.link(o); return o


def stand(name, me, u, v, z=0.0, turn=0.0, scale=1.0, block=True, lean=(0, 0), walk=False):
    """Put a shared mesh on the ground at u, v."""
    s = scale if hasattr(scale, "__len__") else (scale,) * 3
    return place(name, me, Matrix.Translation((*P(u, v), z)) @ Matrix.Rotation(lean[0], 4, "X") @ Matrix.Rotation(lean[1], 4, "Y") @ Matrix.Rotation(turn, 4, "Z") @ Matrix.Diagonal((*s, 1)), walk, block)


def stock(build):
    """Turn a finished Build object into a mesh that can be placed many times."""
    me = build.data; bpy.data.objects.remove(build); return me


def grid(nu, nv):
    i, j = np.meshgrid(np.arange(nu - 1), np.arange(nv - 1)); a = (j * nu + i).ravel(); return np.stack([a, a + 1, a + nu + 1, a + nu], 1)


SPAN = (-27.5, 27.5, -33.0, 33.0)


def field(step=.25, span=SPAN):
    us, vs = np.arange(span[0], span[1] + 1e-6, step), np.arange(span[2], span[3] + 1e-6, step); return (*np.meshgrid(us, vs), len(us), len(vs))


def land(height, colour, walk, step=.25, span=SPAN, material=None, name="land"):
    """Sculpted ground. height(U, V), colour(U, V, Z, slope) and walk(U, V, Z) take and return arrays."""
    U, V, nu, nv = field(step, span); Z = height(U, V); gv, gu = np.gradient(Z, step); slope = np.hypot(gu, gv); C = colour(U, V, Z, slope).reshape(-1, 3)
    X, Y = P(U, V); verts = np.stack([X, Y, Z], -1).reshape(-1, 3); faces = grid(nu, nv); open_ = np.asarray(walk(U, V, Z)).ravel()[faces].all(1); m = material or tinted()
    for part, keep in ((name, open_), (name + "_wild", ~open_)):
        if keep.any():
            used, back = np.unique(faces[keep], return_inverse=True); place(part, data(part, verts[used], back.reshape(-1, 4), m, C[used]), walk=part == name, block=False)


def lookup(height):
    """Height of single points."""
    return lambda u, v: float(height(np.array([[u]], float), np.array([[v]], float))[0, 0])


def water_sheet(z, height, deep=(.012, .055, .065), shallow=(.05, .16, .15), foam=(.45, .55, .55), reach=1.6, step=.25, span=SPAN, name="water", keep=None):
    """Still water that pales over the shallows; it exists only where the ground lies below it."""
    U, V, nu, nv = field(step, span); d = z - height(U, V); X, Y = P(U, V); n = fbm(U * .5, V * .5, seed=9)
    C = mix(np.array(shallow), np.array(deep), smooth(0, reach, d + n * .35)[..., None] * np.ones(3)); edge = smooth(.16, .02, d + .05 * n) * smooth(-.35, .25, vnoise(U * 1.3, V * 1.3, seed=4)); C = mix(C, np.array(foam), edge)
    faces = grid(nu, nv); wet = (d.ravel()[faces] > -.12).any(1)
    if keep is not None: wet &= keep(U, V).ravel()[faces].all(1)
    used, back = np.unique(faces[wet], return_inverse=True); verts = np.stack([X, Y, np.full_like(X, z)], -1).reshape(-1, 3)[used]
    return place(name, data(name, verts, back.reshape(-1, 4), tinted("tinted_water", .09, .02, 0, (.92, 1.08)), C.reshape(-1, 3)[used]), block=False)


def stream(line, name="water_stream", colour=(.035, .11, .115), white=(.50, .60, .60), wide=1.12):
    """Running water along (u, v, z, width); white where it drops."""
    L = np.asarray(line, float); d = np.gradient(L[:, :2], axis=0); d /= np.maximum(np.linalg.norm(d, axis=1, keepdims=True), 1e-9); side = np.stack([-d[:, 1], d[:, 0]], 1); m = 11; t = np.linspace(-.5, .5, m)
    uv = L[:, None, :2] + side[:, None] * (t[None, :, None] * L[:, 3, None, None] * wide); fall = np.abs(np.gradient(L[:, 2])) / np.maximum(np.linalg.norm(np.gradient(L[:, :2], axis=0), axis=1), 1e-6)
    s = np.arange(len(L))[:, None] * .22; streak = smooth(-.1, .5, vnoise(t[None] * 9, s * .6, seed=3)); ripple = smooth(.25, .6, vnoise(t[None] * 7 + 9, s * 1.1, seed=13)); k = np.clip(smooth(.12, .6, fall)[:, None] * (.35 + .65 * streak) + .30 * smooth(.40, .5, np.abs(t))[None] * streak + .22 * ripple, 0, 1)
    X, Y = P(uv[..., 0], uv[..., 1]); Z = L[:, 2, None] + .03 * vnoise(t[None] * 5, s, seed=8)
    return place(name, data(name, np.stack([X, Y, Z], -1).reshape(-1, 3), grid(m, len(L))[:, ::-1], tinted("tinted_water", .09, .02, 0, (.92, 1.08)), mix(np.array(colour), np.array(white), k).reshape(-1, 3)), block=False)


def carve(Z, U, V, line, bank=2.2, bed=.45, slope=.7):
    """Press a stream bed and its banks into the ground."""
    d, e = near(line, U, V); out = d - e[..., 1] / 2; k = smooth(bank, .1, out); return mix(Z, e[..., 0] + np.clip(out * slope + .03, -bed, 9), k)


def ribbon(rng, W, t0, t1, c, h, tier, lift, shade, seed, fork=.28):
    """One strand of a fall: tier(t) gives depth and height at t in 0..1; c and h are centre and half width as parts of W."""
    n, m = max(8, int(tier.fall * (t1 - t0) / .13)), 7; s, t = np.meshgrid(np.linspace(-1, 1, m), np.linspace(t0, t1, n)); e = (t - t0) / (t1 - t0); q, z = tier(t)
    side = lambda k: h * W * (1 + .20 * t) * (.80 + .45 * vnoise(t * tier.fall * .9, k, seed=seed) + .22 * t * vnoise(t * tier.fall * 3.1, k + 3, seed=seed + 1)); taper = (smooth(0, .22, e) if t0 > .02 else 1) * (smooth(1, .80, e) if t1 < .98 else 1)
    x = c * W * (1 + fork * t) + .07 * W * t * vnoise(t * tier.fall * .7, c * 9, seed=seed + 2) + np.where(s < 0, side(1.5) * s, side(7.5) * s) * taper; q = q + lift + .05 * (1 - s * s) + .03 * vnoise(x * 7, t * 3, seed=seed)
    streak = vnoise(x * 13, t * tier.fall * .30, seed=seed + 4) * .6 + vnoise(x * 31, t * tier.fall * .55, seed=seed + 5) * .4; k = np.clip(shade + .42 * streak + .30 * smooth(.82, 1, t), 0, 1)
    return x, q, z, mix(np.array((.13, .27, .32)), np.array((.80, .90, .92)), k[..., None]), n, m


def waterfall(u, v, z0, z1, width, out=.9, turn=0.0, ledges=(), seed=None, foot=1.0, glow=.10, rock=None, name="waterfall"):
    """Fall from z1 to z0 in tiers: at every ledge it breaks white on a shelf of wet rock and drops on, wider and more torn. Ends in foam."""
    seed = int(abs(u * 7 + v * 3)) % 89 if seed is None else seed; rng = np.random.default_rng(seed); V, F, C, count, depth, W, drift = [], [], [], 0, 0.0, width, 0.0; heights = [z1, *ledges, z0]; ca, sa = math.cos(turn), math.sin(turn); at = lambda x, q: P(u + (x + drift) * ca + q * sa, v + (x + drift) * sa - q * ca); burst = []
    for k, (a, c_) in enumerate(zip(heights, heights[1:])):
        fall, reach, d0 = a - c_, out * min(1.0, ((a - c_) / 5) ** .5) * (1 if k == 0 else .7), depth
        def tier(t, a=a, fall=fall, reach=reach, d0=d0): return d0 + reach * np.sqrt(np.clip(t, 0, 1)), a - fall * t ** (1.12 if fall > 1 else 1.3)
        tier.fall = fall; strands = [(c + rng.uniform(-.03, .03), h * rng.uniform(.8, 1.15), 0, .22 + .10 * i_ % .2, 0.0, 1.0) for i_, (c, h) in enumerate(((-.37, .13), (-.17, .15), (.06, .15), (.27, .13), (.41, .09)))]
        for i_ in range(int(9 + 5 * min(3, W))):
            t0 = rng.uniform(0, .10 * (k > 0)) if rng.random() < .6 else rng.uniform(.05, .55); t1 = 1.0 if rng.random() < .7 else rng.uniform(max(.5, t0 + .3), 1.0); strands.append((rng.uniform(-.47, .47), rng.uniform(.018, .060), rng.uniform(.05, .17), rng.uniform(.62, .95), t0, t1))
        for i_, (c, h, lift, shade, t0, t1) in enumerate(strands):
            x, q, z, col, n, m = ribbon(rng, W, t0, t1, c, h, tier, lift, shade, seed + 11 * i_ + 131 * k); V.append(np.stack([*at(x, q), z], -1).reshape(-1, 3)); C.append(col.reshape(-1, 3)); F.append(grid(m, n) + count); count += n * m
        depth += reach; W *= rng.uniform(1.10, 1.34); burst.append((c_, depth, W, drift))
        if k < len(ledges):  # wet shelf the water strikes, wider than the fall and joined to the cliff behind
            for x, s_ in ((-.62, .46), (-.12, .52), (.42, .50), (.74, .36)):
                w_ = max(.5, W * s_); uu, vv = u + (x * W + drift) * ca + (depth - .42 * w_) * sa, v + (x * W + drift) * sa - (depth - .42 * w_) * ca; stand("rock_ledge", boulder_mesh(seed + int(x * 50) + 60 + k, rock or WETROCK, .12, .62), uu, vv, c_ - .40 * w_, turn + rng.uniform(-.5, .5), (w_ * 1.15, w_ * .95, w_ * .82), False)
            depth += .10; drift += rng.choice((-1, 1)) * rng.uniform(.14, .26) * W
    o = place(name, data(name, np.concatenate(V), np.concatenate(F), tinted("tinted_fall", .3, .1, glow, (.9, 1.1)), np.concatenate(C)), block=False)
    for k, (z, d, w, x) in enumerate(burst):
        last = k == len(burst) - 1; s = foot * min(1.4, .55 + .16 * (heights[k] - z)) * (1 if last else .6); foam(u + x * ca + d * sa, v + x * sa - d * ca, z + .02, s, seed + k, w * .5, last, turn)
    return o


def foam(u, v, z, r, seed=0, wide=None, pool=True, turn=0.0, name="water_foam"):
    """Where a fall strikes: a torn puff of spray along the impact line, drops above it and, on a pool, flecks of froth drifting out."""
    import bmesh
    rng = np.random.default_rng(seed + 400); wide = r * .8 if wide is None else wide; V, F, C, count = [], [], [], 0; ca, sa = math.cos(turn), math.sin(turn); at = lambda x, q: P(u + x * ca + q * sa, v + x * sa - q * ca); white, blue = np.array((.82, .90, .92)), np.array((.34, .50, .55))
    bm = bmesh.new(); bmesh.ops.create_icosphere(bm, subdivisions=3, radius=1); ball = np.array([q.co for q in bm.verts]); bf = np.array([[q.index for q in f.verts] for f in bm.faces]); bm.free()
    for i in range(int(8 + 9 * wide)):
        q = r * rng.uniform(.13, .30); X, Y = at(rng.uniform(-1, 1) * wide, rng.uniform(-.20, .30) * r); b = ball * (1 + .38 * fbm(*(ball * 1.7 + i * 3).T, seed=seed))[:, None] * q * np.array((1, 1, rng.uniform(.75, 1.15))); V.append(b + np.array((float(X), float(Y), z + q * rng.uniform(.0, .55)))); C.append(mix(blue, white, smooth(-.5, .45, ball[:, 2] + .4 * fbm(*(ball * 3).T, seed=i))[:, None])); F.append(bf + count); count += len(ball)
    octa = np.array(((1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1.4), (0, 0, -1.4))); of = np.array(((0, 2, 4), (2, 1, 4), (1, 3, 4), (3, 0, 4), (2, 0, 5), (1, 2, 5), (3, 1, 5), (0, 3, 5)))
    for i in range(int(26 + 40 * wide * r)):
        X, Y = at(rng.uniform(-1.15, 1.15) * wide, rng.uniform(-.1, .75) * r); V.append(octa * r * rng.uniform(.012, .038) + np.array((float(X), float(Y), z + r * .95 * rng.random() ** 1.7))); C.append(np.tile(white, (6, 1))); F.append(of + count); count += 6
    if pool:
        for i in range(int(330 * r * (wide + r))):
            a, d = rng.uniform(0, math.tau), r * 1.7 * rng.random() ** 1.5; x, q = math.cos(a) * (wide * .8 + d), .25 * r - math.sin(a) * d * .9; s = r * (.035 + .13 * rng.random() ** 2) * (1.2 - d / (2.2 * r)); n = 7; b = np.linspace(0, math.tau, n, False); rad = s * (.65 + .6 * rng.random(n)); lx, ly = np.cos(b) * rad * 1.5, np.sin(b) * rad * .8; tx, ty = -math.sin(a), -math.cos(a); X, Y = at(x + lx * tx - ly * ty, q + lx * ty + ly * tx)
            V.append(np.stack([X, Y, np.full(n, z + .004 + .012 * rng.random())], -1)); C.append(np.tile(mix(white, np.array((.30, .47, .52)), min(1, d / (1.7 * r)) ** .8), (n, 1))); F.append(np.array([(0, k, k + 1) for k in range(1, n - 1)]) + count); count += n
    return place(name, data(name, np.concatenate(V), np.concatenate(F), tinted("tinted_fall", .3, .1, .10, (.9, 1.1)), np.concatenate(C)), block=False)


# ---------------------------------------------------------------- rock
ROCK, MOSS, WETROCK = (.17, .185, .185), (.075, .125, .04), (.085, .10, .105)


def rock_tint(verts, normals, rock=ROCK, moss=MOSS, amount=.5, seed=0):
    """Darker in the lower and overhanging parts, moss on what faces the sky."""
    n = fbm(verts[:, 0] * .7, verts[:, 1] * .7, verts[:, 2] * .7, seed); shade = .82 + .30 * smooth(-.5, .8, normals[:, 2]) + .28 * n
    return mix(np.array(rock) * shade[:, None], np.array(moss), smooth(.62, .92, normals[:, 2] + .38 * n) * smooth(1 - amount - .35, 1 - amount + .2, .5 + .5 * n) * .9)


def boulder_mesh(seed=0, rock=ROCK, moss=.5, tall=1.0, cuts=17, detail=4):
    """Unit boulder cut by random planes: crisp ledges instead of a lump."""
    import bmesh
    r = np.random.default_rng(seed); bm = bmesh.new(); bmesh.ops.create_icosphere(bm, subdivisions=detail, radius=1); d = np.array([v.co for v in bm.verts]); f = np.array([[v.index for v in q.verts] for q in bm.faces]); bm.free(); d /= np.linalg.norm(d, axis=1, keepdims=True)
    n = r.normal(size=(cuts, 3)); n[: cuts // 3, 2] *= .25; n = np.vstack([n / np.linalg.norm(n, axis=1, keepdims=True), [(.12, .1, 1), (0, 0, -1)]]); n /= np.linalg.norm(n, axis=1, keepdims=True); off = np.append(r.uniform(.62, 1.0, cuts), [.62, .55])
    rad = np.min(np.where(d @ n.T > .05, off / np.maximum(d @ n.T, .05), 9), axis=1); p = d * np.minimum(rad, 1.25)[:, None]; p += d * (facets(p * 1.0, .42, seed, .8) * .11 + fbm(*(p.T * 3), seed) * .035)[:, None]; p[:, 2] *= tall
    a = p[f]; fn = np.cross(a[:, 1] - a[:, 0], a[:, 2] - a[:, 0]); vn = np.zeros_like(p)
    for k in range(3): np.add.at(vn, f[:, k], fn)
    vn /= np.maximum(np.linalg.norm(vn, axis=1, keepdims=True), 1e-9)
    return data("boulder", p, f, tinted(), rock_tint(p * 1.7, vn, rock, MOSS, moss, seed), False)


class Rocks:
    """A handful of boulders reused at different sizes and turns."""

    def __init__(self, rock=ROCK, moss=.5, seed=0):
        self.low = [boulder_mesh(seed + i, rock, moss, .72) for i in range(5)]; self.tall = [boulder_mesh(seed + 20 + i, rock, moss, 1.9) for i in range(4)]; self.r = random.Random(seed)

    def put(self, u, v, z, s, tall=False, block=True, sink=.25, stretch=None):
        me = self.r.choice(self.tall if tall else self.low); k = stretch or (self.r.uniform(.85, 1.25), self.r.uniform(.8, 1.1), self.r.uniform(.85, 1.15))
        return stand("rock", me, u, v, z + s * (.55 - sink) * (1.6 if tall else .72), self.r.uniform(0, 6.3), [s * q for q in k], block and s > .3)

    def group(self, u, v, z, s, n=4, tall=False):
        """One large stone with smaller ones before and beside it (none peeps over its back like an ear). z is a height or a function of u, v."""
        h = z if callable(z) else lambda *_: z; self.put(u, v, h(u, v), s, tall)
        for i in range(n):
            a = i * 2.4 + self.r.uniform(-.4, .4); a = -a if math.sin(a) > .25 else a; d = s * self.r.uniform(.8, 1.35); q = s * self.r.uniform(.22, .5); self.put(u + math.cos(a) * d, v + math.sin(a) * d, h(u + math.cos(a) * d, v + math.sin(a) * d), q)

    def line(self, points, h, lo=.3, hi=.8, gap=.9, jitter=.35):
        """Stones along an edge, sizes mixed, with gaps."""
        for u, v in along(points, gap):
            if self.r.random() < .82:
                uu, vv = u + self.r.uniform(-jitter, jitter), v + self.r.uniform(-jitter, jitter); self.put(uu, vv, h(uu, vv) if callable(h) else h, lo + (hi - lo) * self.r.random() ** 2.2)


def cliff(path, base, top, rock=ROCK, moss=.5, lean=.18, amp=1.0, cap=5.0, seed=0, name="cliff", step=.22, strata=.35, cap_rise=.25, block=True):
    """Rock wall along (u, v) points; its face looks to the right of the walking direction (towards the viewer when it
    runs left to right). top is a height or a function of the distance along the wall."""
    L = np.asarray(path, float); seg = np.append(0, np.cumsum(np.linalg.norm(np.diff(L, axis=0), axis=1))); ns = max(4, int(seg[-1] / step)); s = np.linspace(0, seg[-1], ns)
    c = np.stack([np.interp(s, seg, L[:, 0]), np.interp(s, seg, L[:, 1])], 1); k = np.ones(9) / 9; c = np.stack([np.convolve(np.pad(c[:, i], 4, "edge"), k, "valid") for i in (0, 1)], 1); d = np.gradient(c, axis=0); d /= np.linalg.norm(d, axis=1, keepdims=True); N = np.stack([d[:, 1], -d[:, 0]], 1)
    tops = np.array([top(q) for q in s]) if callable(top) else np.full(ns, float(top)); tops = tops + .9 * amp * facets(np.stack([s, 0 * s, 0 * s], 1), 1.9, seed + 5, .4)
    nz = max(6, int((tops.max() - base) / step)); nc = max(3, int(cap / .4)); rows = []
    for j in range(nz + nc + 1):
        t = min(1, j / nz); back = max(0, j - nz) * .4; z = base + (tops - base) * t + back * cap_rise; q = -lean * (z - base) * np.minimum(1, t * 1.0) - back; rows.append(np.stack([c[:, 0] + N[:, 0] * q, c[:, 1] + N[:, 1] * q, z], 1))
    p = np.stack(rows); flat = p.reshape(-1, 3); w = flat * (1, 1, .55); rel = amp * (facets(w, 2.6, seed, .9) * 1.25 + facets(w, 1.05, seed + 1, .9) * .55 + strata * facets(flat * (.25, .25, 1), .55, seed + 2, .3) * .5 + .12 * fbm(*(flat.T * 1.5), seed))
    j = np.repeat(np.arange(nz + nc + 1), ns); up = smooth(nz - 1, nz + 1, j); nn = np.tile(N, (nz + nc + 1, 1)); flat = flat + np.concatenate([nn * (rel * (1 - up))[:, None], (rel * .5 * up)[:, None]], 1)
    X, Y = P(flat[:, 0], flat[:, 1]); v3 = np.stack([X, Y, flat[:, 2]], 1); f = grid(ns, nz + nc + 1); a = v3[f]; fn = np.cross(a[:, 2] - a[:, 0], a[:, 3] - a[:, 1]); vn = np.zeros_like(v3)
    for q in range(4): np.add.at(vn, f[:, q], fn)
    vn /= np.maximum(np.linalg.norm(vn, axis=1, keepdims=True), 1e-9); C = rock_tint(v3, vn, rock, MOSS, moss, seed); C *= (.72 + .28 * smooth(base, base + 2.5, flat[:, 2]))[:, None]
    return place(name, data(name, v3, f, tinted(), C, False), block=block)


# ---------------------------------------------------------------- plants, as arrays of leaf cards
def cards(pos, direction, length, width, droop=.2, seed=0):
    """Leaf quads: (n, 3) roots and directions, lengths and widths."""
    r = np.random.default_rng(seed); n = len(pos); d = direction / np.maximum(np.linalg.norm(direction, axis=1, keepdims=True), 1e-9); up = np.stack([r.uniform(-.3, .3, n), r.uniform(-.3, .3, n), np.ones(n)], 1); side = np.cross(d, up); side /= np.maximum(np.linalg.norm(side, axis=1, keepdims=True), 1e-9)
    length, width = np.broadcast_to(length, n)[:, None], np.broadcast_to(width, n)[:, None]; mid = pos + d * length * .45; tip = pos + d * length - np.array((0, 0, 1)) * droop * length
    return np.stack([pos, mid + side * width / 2, tip, mid - side * width / 2], 1).reshape(-1, 3), np.arange(n * 4).reshape(-1, 4)


def leafage(name, pos, direction, length, width, colours, droop=.2, seed=0):
    r = np.random.default_rng(seed + 1); v, f = cards(np.asarray(pos, float), np.asarray(direction, float), length, width, droop, seed); pick = np.array(colours)[r.integers(0, len(colours), len(pos))] * r.uniform(.7, 1.3, (len(pos), 1))
    return data(name, v, f, tinted("tinted_leaf", .6, 0, 0, (.9, 1.1)), np.repeat(pick, 4, 0), False)


FROND = ((.055, .13, .03), (.085, .18, .04), (.15, .25, .055))


def join_meshes(name, meshes):
    """One mesh from several, keeping materials and tints."""
    objs = [place(name, m) for m in meshes]
    with bpy.context.temp_override(active_object=objs[0], selected_editable_objects=objs, selected_objects=objs): bpy.ops.object.join()
    me = objs[0].data; bpy.data.objects.remove(objs[0]); return me


def moso_mesh(h=10.5, seed=0, bare=.42, bend=.9, colours=FROND, culm="culm", dense=1.0, thick=.075):
    """Tall bamboo: ringed bare culm below, tiers of drooping sprays above, the tip nodding over."""
    r = random.Random(seed); g = np.random.default_rng(seed); b = Build("bamboo"); n = 26; a0 = r.uniform(0, 6.3)
    at = lambda t: np.array((math.cos(a0) * bend * t ** 3.2 * (h / 9), math.sin(a0) * bend * t ** 3.2 * (h / 9), h * t - .55 * bend * t ** 7)); rad = lambda t: thick * (1 - .78 * t) + .006
    pts = [at(k / n) for k in range(n + 1)]; b.tube(pts, [rad(k / n) for k in range(n + 1)], culm, 8)
    for k in range(1, int(n * .8)): p = pts[k]; b.tube([p - (0, 0, .025), p + (0, 0, .025)], rad(k / n) * 1.22, "culm_ring" if k % 2 and culm != "culm_far" else culm, 8, False)
    stem = stock(b.done()); pos, dirs = [], []
    for k in range(int(n * bare), n + 1):
        t = k / n; p = at(t)
        for q in range(4 if k < n else 5):
            a = r.uniform(0, 6.3); reach = (1.55 - 1.05 * t) * r.uniform(.6, 1.1); m = int(15 * dense)
            s = g.uniform(.15, 1, m); root = p + np.stack([np.cos(a) * reach * s, np.sin(a) * reach * s, .35 * s - .75 * s ** 2.2 * reach], 1) + g.normal(0, .07, (m, 3)); pos.append(root); aa = a + g.normal(0, .8, m); dirs.append(np.stack([np.cos(aa), np.sin(aa), g.uniform(-1.3, -.2, m)], 1))
    return join_meshes("bamboo", [stem, leafage("bamboo", np.concatenate(pos), np.concatenate(dirs), g.uniform(.28, .52, sum(map(len, pos))), .075, colours, .25, seed)])


class Grove:
    def __init__(self, seed=0, colours=FROND, h=10.5, dense=1.0, bare=.30, culms=("culm_old", "culm", "culm"), thick=.075):
        self.kinds = [moso_mesh(h * (.8 + .07 * i), seed + i, bare + .035 * i, .5 + .22 * i, colours, culms[i % 3], dense, thick) for i in range(6)]; self.r = random.Random(seed)

    def plant(self, points, h, lo=.8, hi=1.15, block=True):
        for u, v in points: s = self.r.uniform(lo, hi); stand("bamboo", self.r.choice(self.kinds), u, v, h(u, v) - .1, self.r.uniform(0, 6.3), s, block, (self.r.gauss(0, .035), self.r.gauss(0, .035)))


def fern_mesh(seed=0, s=.8, colours=((.05, .13, .03), (.10, .20, .05))):
    r = np.random.default_rng(seed); pos, dirs, ln = [], [], []
    for k in range(11):
        a = k * 2.4 + r.uniform(-.3, .3); L = s * r.uniform(.7, 1.1); t = np.linspace(.12, 1, 11); c = np.stack([np.cos(a) * L * t, np.sin(a) * L * t, L * (.95 * t - .85 * t ** 2.1) + .03], 1)
        for q in (-1, 1): aa = a + q * 1.15; pos.append(c); dirs.append(np.tile((math.cos(aa), math.sin(aa), .05), (11, 1))); ln.append(L * .34 * np.sin(np.pi * (.16 + .80 * t)))
    return leafage("shrub_fern", np.concatenate(pos), np.concatenate(dirs), np.concatenate(ln), .085 * s, colours, .15, seed)


def tuft(points, h=.35, colours=((.05, .10, .025), (.10, .16, .04)), blades=9, seed=0, name="grass", width=.035, spread=.09, lean=(.15, .8)):
    """Grass at (u, v, z) points, any number of them in one object."""
    p = np.asarray(points, float)
    if not len(p): return
    r = np.random.default_rng(seed); n = len(p) * blades; q = np.repeat(p, blades, 0); X, Y = P(q[:, 0] + r.normal(0, spread, n), q[:, 1] + r.normal(0, spread, n)); a = r.uniform(0, 6.3, n); lean = r.uniform(*lean, n)
    return place(name, leafage(name, np.stack([X, Y, q[:, 2] - .02], 1), np.stack([np.cos(a) * lean, np.sin(a) * lean, np.ones(n)], 1), h * r.uniform(.55, 1.25, n), width, colours, .3, seed), block=False)


def litter(points, seed=0, colours=((.26, .18, .07), (.34, .27, .10), (.13, .12, .04)), size=.22, name="litter"):
    """Fallen leaves lying flat at (u, v, z)."""
    p = np.asarray(points, float); r = np.random.default_rng(seed); X, Y = P(p[:, 0], p[:, 1]); a = r.uniform(0, 6.3, len(p))
    return place(name, leafage(name, np.stack([X, Y, p[:, 2] + .03], 1), np.stack([np.cos(a), np.sin(a), 0 * a], 1), size, size * .28, colours, 0, seed), block=False)


def spots(n, seed, keep, h, span=(-26, 26, -31, 29)):
    """n random (u, v, z) where keep(U, V, Z) holds; keep and h take arrays."""
    r = np.random.default_rng(seed); out = []; have = 0
    for _ in range(60):
        U, V = r.uniform(span[0], span[1], n * 2), r.uniform(span[2], span[3], n * 2); Z = h(U, V); ok = keep(U, V, Z); out.append(np.stack([U, V, Z], 1)[ok]); have += ok.sum()
        if have >= n: break
    return np.concatenate(out)[:n]


def spread(points, gap):
    """Drop points closer than gap to one already kept."""
    out = []
    for p in points:
        if all((p[0] - q[0]) ** 2 + (p[1] - q[1]) ** 2 > gap * gap for q in out): out.append(p)
    return out


def pine_mesh(h=6.0, seed=0, colours=((.03, .085, .04), (.05, .12, .05), (.08, .15, .06)), rim=None):
    """Mountain pine: crooked trunk, flat needle clouds on level boughs; rim colours lie on their tops like moonlight."""
    r = random.Random(seed); g = np.random.default_rng(seed); b = Build("tree"); a0 = r.uniform(0, 6.3); trunk = [np.array((math.cos(a0) * .5 * math.sin(k * .9) * (k / 8) * h * .12 + .10 * h * (k / 8) ** 2, math.sin(a0) * .4 * math.sin(k * 1.1) * h * .06, h * k / 8)) for k in range(9)]
    b.tube(trunk, [.21 * h / 6 * (1 - .085 * k) for k in range(9)], "bark", 9); pos, dirs, tops = [], [], []
    for i in range(11):
        k = 3 + i * 5 / 10; j = min(7, int(k)); p = trunk[j] + (trunk[j + 1] - trunk[j]) * (k - j); a = i * 2.4 + r.uniform(-.4, .4); L = h * (.40 - .026 * i) * r.uniform(.75, 1.15); e = p + (math.cos(a) * L, math.sin(a) * L, r.uniform(-.05, .28)); b.tube([p, (p + e) / 2 + (0, 0, .14), e], [.075, .05, .02], "bark", 6)
        for s in (.5, .78, 1.0):
            c = p + (e - p) * s; m = 190; q = g.normal(0, 1, (m, 3)) * (.40 * h / 6, .40 * h / 6, .07) + c + (0, 0, .12); pos.append(q); dirs.append(np.stack([g.uniform(-1, 1, m), g.uniform(-1, 1, m), g.uniform(.1, 1.1, m)], 1)); tops.append(c + (0, 0, .24))
    parts = [stock(b.done()), leafage("tree", np.concatenate(pos), np.concatenate(dirs), .27, .07, colours, .05, seed)]
    if rim: k = 26; q = np.repeat(np.array(tops), k, 0) + g.normal(0, 1, (len(tops) * k, 3)) * (.36 * h / 6, .36 * h / 6, .035); parts.append(leafage("tree", q, np.stack([g.uniform(-1, 1, len(q)), g.uniform(-1, 1, len(q)), g.uniform(.2, .9, len(q))], 1), .25, .06, rim, .05, seed))
    return join_meshes("tree", parts)


def weeping_willow(u, v, z, h=5.6, seed=0, lean=.6, R=None):
    """Old waterside willow: leaning flared trunk, boughs that carry separate leafy heads, and curtains of whips falling from each head; the curtain is shorter on the viewer's side, so the trunk shows."""
    r = random.Random(seed); g = np.random.default_rng(seed); b = Build("willow"); R = R or .50 * h; a0 = r.uniform(0, 6.3); trunk = [np.array((math.cos(a0) * lean * (k / 7) ** 1.5 + .09 * math.sin(k * 1.9), math.sin(a0) * lean * (k / 7) ** 1.5 + .09 * math.sin(k * 1.3 + 1), h * .50 * k / 7 - .15)) for k in range(8)]
    b.tube(trunk, [.46, .33, .28, .26, .24, .23, .21, .16], "bark", 11); top = trunk[-1]; turn = r.uniform(0, 6.3); view = np.array((S2, -S2))
    for k in range(5): a = k * 1.26 + r.uniform(-.3, .3); b.tube([trunk[0] + (math.cos(a) * .10, math.sin(a) * .10, .36), trunk[0] + (math.cos(a) * .46, math.sin(a) * .46, .12), trunk[0] + (math.cos(a) * .95, math.sin(a) * .95, -.12)], [.17, .10, .05], "bark", 7)
    heads = [(top[0], top[1], h * .99, .46 * R)] + [(top[0] + math.cos(turn + k * math.tau / 7 + q) * R * d, top[1] + math.sin(turn + k * math.tau / 7 + q) * R * d, h * zz, R * s) for k, q, d, zz, s in ((k, r.uniform(-.22, .22), r.uniform(.56, .84), r.uniform(.74, .93), r.uniform(.30, .46)) for k in range(7))]
    sets = {"light": ([], []), "mid": ([], []), "dark": ([], [])}
    for hx, hy, hz, rad in heads:
        e = np.array((hx, hy, hz - .30)); b.tube([top - (0, 0, .25), top + (e - top) * .35 + (0, 0, .09 * h), top + (e - top) * .72 + (0, 0, .07 * h), e], [.13, .095, .06, .025], "bark", 7)
        for k in range(int(74 * (rad / (.42 * R)) ** 2)):
            s, a = math.sqrt(r.random()), r.uniform(0, 6.3); start = np.array((hx + math.cos(a) * rad * s, hy + math.sin(a) * rad * s, hz - .42 * rad * s * s + r.uniform(-.10, .06))); off = start[:2] - top[:2]; d = float(np.hypot(*off)) / R; out = off / max(1e-6, float(np.hypot(*off))); outer = d > .58
            L = (r.uniform(.36, .66) if outer else r.uniform(.12, .26)) * h * (.62 if outer and float(out @ view) > .62 else 1); L = max(.5, min(L, start[2] - r.uniform(.3, 1.1))); m = int(L / .062); t = np.linspace(0, 1, m); push = r.uniform(.12, .34) * (.4 + d); sway = r.uniform(-.09, .09)
            q = start + np.stack([out[0] * push * np.sqrt(t) - out[1] * sway * np.sin(t * 4), out[1] * push * np.sqrt(t) + out[0] * sway * np.sin(t * 4), -L * t ** 1.12], 1) + g.normal(0, .016, (m, 3)); aa = g.uniform(0, 6.3, m); w = np.stack([np.cos(aa) * .40, np.sin(aa) * .40, np.full(m, -1.0)], 1); cut = int(m * .30)
            for name, part in ((("light", slice(0, cut)), ("mid", slice(cut, m))) if outer else (("dark", slice(0, m)),)): sets[name][0].append(q[part]); sets[name][1].append(w[part])
        m = int(560 * (rad / (.42 * R)) ** 2); s, a = np.sqrt(g.random(m)), g.uniform(0, 6.3, m); sets["light"][0].append(np.stack([hx + np.cos(a) * rad * s, hy + np.sin(a) * rad * s, hz - .42 * rad * s * s + g.normal(.02, .05, m)], 1)); aa = a + g.normal(0, .6, m); sets["light"][1].append(np.stack([np.cos(aa), np.sin(aa), g.uniform(-1.2, -.1, m)], 1))
    colours = {"light": ((.20, .29, .07), (.26, .35, .10), (.31, .39, .13)), "mid": ((.12, .19, .045), (.16, .24, .06), (.20, .28, .075)), "dark": ((.045, .085, .022), (.07, .12, .03))}; leaves = [leafage("willow", np.concatenate(p), np.concatenate(d), g.uniform(.17, .30, sum(map(len, p))), .045, colours[k], .06, seed + i) for i, (k, (p, d)) in enumerate(sets.items()) if p]
    return stand("willow", join_meshes("willow", [stock(b.done()), *leaves]), u, v, z)


def vines(points, drop=1.6, seed=0, colours=((.05, .12, .03), (.09, .17, .045))):
    """Creepers hanging from (u, v, z) points."""
    r = np.random.default_rng(seed); pos, dirs = [], []
    for u, v, z in points:
        L = drop * r.uniform(.5, 1.2); m = int(L / .055); t = np.linspace(0, 1, m); a = r.uniform(0, 6.3); X, Y = P(u + .12 * np.sin(t * 4 + a), v - .10 - .1 * t); pos.append(np.stack([X, Y, z - L * t], 1)); aa = r.uniform(0, 6.3, m); dirs.append(np.stack([np.cos(aa), np.sin(aa), -.8 + 0 * aa], 1))
    return place("shrub_vine", leafage("shrub_vine", np.concatenate(pos), np.concatenate(dirs), .17, .12, colours, .2, seed), block=False)


# ---------------------------------------------------------------- road, path and small things
def flagstones(points, h, size=.55, seed=0, material="stone", rise=.05, name="stones", walk=True, lay=False):
    """Irregular flat stones at (u, v) points, laid on the ground h(u, v); with lay they follow its slope, have worn corners and take their stone from several materials."""
    r = random.Random(seed + 5); b = Build(name)
    for u, v in points:
        n, s, a0 = r.randint(6, 8), size * r.uniform(.75, 1.2), r.uniform(0, 6); x, y = P(u, v); z = h(u, v)
        if lay:
            q = .3 * S2; gx, gy = (h(u + q, v - q) - h(u - q, v + q)) / .6, (h(u + q, v + q) - h(u - q, v - q)) / .6; n, w = r.randint(5, 7), r.uniform(.68, .95); s *= 1.08; turn = r.uniform(0, 3)
            c = [(math.cos(a) * s * k, math.sin(a) * s * k * w) for a, k in ((a0 + (i + r.uniform(-.24, .24)) * math.tau / n, r.uniform(.84, 1.14)) for i in range(n))]; c = [(x_ * math.cos(turn) - y_ * math.sin(turn), x_ * math.sin(turn) + y_ * math.cos(turn)) for x_, y_ in c]
            worn = [tuple(c[i][k] + (c[j % n][k] - c[i][k]) * r.uniform(.14, .26) for k in (0, 1)) for i in range(n) for j in (i - 1, i + 1)]; lift = max(0, max(h(u + (dx + dy) * S2, v + (dy - dx) * S2) - z - dx * gx - dy * gy for dx, dy in worn))
            with b.at(x, y, z + lift, 0, 1.0, math.atan(gy), -math.atan(gx)): b.prism(worn, -.25 - lift, rise * r.uniform(.8, 1.4), r.choice(material), "stone_dark")
            continue
        with b.at(x, y, z): b.prism([(math.cos(a0 + k * math.tau / n) * s * r.uniform(.82, 1.1), math.sin(a0 + k * math.tau / n) * s * r.uniform(.75, 1.05)) for k in range(n)], -.25, rise * r.uniform(.7, 1.3), material, "stone_dark")
    return b.done(walk=walk, block=False)


def masonry(b, edge, top, base, seed=0, low=None, course=.36, block=(.62, 1.15), thick=.28, materials=("stone_pale", "stone", "stone"), rough=.012, gap=.008):
    """Coursed blocks along a line of world points, the body to its left. top(s) and low(s) give the wall's height and foot s metres along the line; blocks under the top are cut to it."""
    r = random.Random(seed); E = np.asarray(edge, float); arc = np.append(0, np.cumsum(np.hypot(*np.diff(E, axis=0).T))); end = float(arc[-1]); at = lambda s: np.array([np.interp(s, arc, E[:, 0]), np.interp(s, arc, E[:, 1])])
    z0, high = base, max(top(s) for s in np.linspace(0, end, 90))
    while z0 < high - .05:
        s, h = -r.uniform(0, block[0]), course * r.uniform(.88, 1.12)
        while s < end:
            s1 = s + r.uniform(*block); a, c = max(s, 0.0), min(s1, end); s = s1; z1 = min(z0 + h, min(top(q) for q in np.linspace(a, c, 5))) if c - a > .1 else z0
            if z1 - z0 < .07 or low and z1 < min(low(a), low(c)): continue
            p, q = at(a + gap), at(c - gap); d = (q - p) / max(float(np.linalg.norm(q - p)), 1e-6); n = np.array((-d[1], d[0])); o, o1 = r.uniform(-rough, rough), r.uniform(-rough, rough)
            b.prism([tuple(p + n * o), tuple(q + n * o1), tuple(q + n * thick), tuple(p + n * thick)], z0 + gap * .7, z1 - gap * .7, r.choice(materials))
        z0 += h


def path_steps(line, width, material="stone", seed=0, run=.42, name="steps", depth=.7, curb=True, wall=False):
    """Worn stone steps along (u, v, z): each tread level, edges uneven. With wall the treads are slabs on a coursed stone wall, not blocks down to the ground."""
    r = random.Random(seed); L = np.asarray(line, float); pts = along([tuple(p[:2]) for p in L], run); b = Build(name); sides = {-1: [], 1: []}; heights = []; cap, wild = (.24, .05) if wall else (depth, .12)
    for i in range(len(pts) - 1):
        (u0, v0), (u1, v1) = pts[i], pts[i + 1]; _, e = near(L, np.array([(u0 + u1) / 2]), np.array([(v0 + v1) / 2])); z = float(e[0, 0]); x, y = P((u0 + u1) / 2, (v0 + v1) / 2); a = math.atan2(v1 - v0, u1 - u0) + math.pi / 4; w = width / 2
        with b.at(x, y, 0, a + r.uniform(-.03, .03) * (not wall)):
            cuts = sorted([-w + r.uniform(-wild, wild), w + r.uniform(-wild, wild)] + [r.uniform(-w * .7, w * .7) for _ in range(max(1, int(width / 1.5)))])
            for c0, c1 in zip(cuts, cuts[1:]): b.box(-run * .56, c0 + .012, z - cap, run * .56, c1 - .012, z + r.uniform(-.012, .012), material if r.random() < .75 else "stone")
            b.box(-run * .56, cuts[0] + .012, z - cap, run * .56, cuts[-1] - .012, z - .05, "stone_dark")  # dark joints one can still walk over
            if wall: b.box(-run * .6, -w + .13, z - depth, run * .6, w - .13, z - cap, "stone")
        heights.append(z); [sides[q].append((x - math.sin(a) * q * (w - .09), y + math.cos(a) * q * (w - .09))) for q in (-1, 1)]
    if wall:
        for q in (-1, 1):
            edge, hs = (sides[q], heights) if q < 0 else (sides[q][::-1], heights[::-1]); arc = np.append(0, np.cumsum(np.hypot(*np.diff(np.array(edge), axis=0).T))); here = lambda s: hs[int(np.argmin(np.abs(arc - s)))]
            masonry(b, edge, lambda s: here(s) - cap, min(heights) - depth, seed + q, lambda s: here(s) - depth, .34, (.55, 1.05), .26, (material, "stone", "stone"))
    return b.done(walk=True, block=False)


def on_ground(b, u, v, z, turn=0.0):
    return b.at(*P(u, v), z, turn)


def prints(line, h, stride=.6, seed=0, size=(.36, .17), material="trodden", name="decal_print", toes=0):
    """Footprints along (u, v), left and right; with toes they are a beast's: a broad pad, splayed toes and claw points."""
    walk = along(line, stride); b = Build(name); r = random.Random(seed); L, W = size
    oval = lambda x, y, rx, ry, k=0.0, n=12: [(x + math.cos(q * math.tau / n) * rx * r.uniform(.92, 1.06), y + math.sin(q * math.tau / n) * ry * r.uniform(.92, 1.06) * (1 + k * math.cos(q * math.tau / n)), 0) for q in range(n)]
    for i, (u, v) in enumerate(walk[:-1]):
        a = math.atan2(walk[i + 1][1] - v, walk[i + 1][0] - u); s = W * (.8 if i % 2 else -.8); uu, vv = u - math.sin(a) * s, v + math.cos(a) * s; x, y = P(uu, vv)
        z = float(h(uu, vv)); lie = lambda q: [(lx, ly, float(h(uu + math.cos(a) * lx - math.sin(a) * ly, vv + math.sin(a) * lx + math.cos(a) * ly)) - z) for lx, ly, _ in q]  # each print follows the ground
        with b.at(x, y, z + .045, a + math.pi / 4):
            shapes = [oval(0, 0, L / 2, W / 2, .2)] if not toes else [oval(-.16 * L, 0, .32 * L, .46 * W, .32)]
            for k in range(toes):
                q = (k / (toes - 1) - .5) * 2; tx, ty = (.33 - .10 * q * q) * L, q * .40 * W; shapes += [oval(tx, ty, .13 * L, .125 * W, 0, 9), [(tx + .12 * L, ty * 1.05 - .05 * W, 0), (tx + .28 * L, ty * 1.22, 0), (tx + .12 * L, ty * 1.05 + .05 * W, 0)]]
            for q in shapes: b.add(lie(q), [tuple(range(len(q)))], material)
    return b.done(walk=False, block=False)


def rain_pools(items, seed=0, name="water_puddle", mud=(.070, .055, .040), sky=(.19, .36, .43)):
    """Rain in level hollows of a road, (u, v, z, length, width, direction) each: a film with a soft outline, wet mud showing through at its rim, the pale sky in the middle, crossed by the dark mirror images of trunks."""
    g = np.random.default_rng(seed); m, k, X, F, C = 72, 14, [], [], []; t = np.arange(m) * math.tau / m; s = np.append(0, np.linspace(.08, 1, k)); i, j = np.meshgrid(np.arange(m), np.arange(k - 1)); i, j = i.ravel(), j.ravel(); a, c = 1 + j * m + i, 1 + j * m + (i + 1) % m
    tri = np.concatenate([np.stack([np.zeros(m, int), 1 + np.arange(m), 1 + (np.arange(m) + 1) % m], 1), np.stack([a, a + m, c + m], 1), np.stack([a, c + m, c], 1)])
    for n, (u, v, z, lx, ly, deg) in enumerate(items):
        edge = 1 + sum(w * np.cos(f * t + p) for f, w, p in zip((2, 3, 5, 8), (.07, .09, .06, .03), g.uniform(0, math.tau, 4))); edge *= 1.10 / edge.max(); r = np.append(0, np.outer(s[1:], edge)); q = np.append(0, np.tile(t, k)); x, y, d = r * np.cos(q) * lx / 2, r * np.sin(q) * ly / 2, math.radians(deg)
        U, V = u + x * math.cos(d) - y * math.sin(d), v + x * math.sin(d) + y * math.cos(d); wx, wy = P(U, V); inner = 1 - np.append(0, np.repeat(s[1:], m)); shade = .30 * smooth(.10, .42, vnoise(U * 2.6 + 9 * n, V * .22, seed=seed + 3)) * smooth(.12, .4, inner)
        X.append(np.stack([wx, wy, np.full(len(U), z)], 1)); F.append(tri + n * (1 + m * k)); C.append(mix(np.array(mud), np.array(sky), smooth(.02, .26, inner + .06 * vnoise(U * 2, V * 2, seed=seed + 4))) * (1 - shade)[:, None])
    return place(name, data(name, np.concatenate(X), np.concatenate(F), tinted("tinted_pool", .06, .012, 0, (.96, 1.04)), np.concatenate(C)), block=False)


def cage_trap(u, v, z, turn=0.0):
    """Hunter's bamboo cage with its drop door still up, and the bent pole that carries the snare."""
    b = Build("trap")
    with on_ground(b, u, v, z, turn):
        L, W, H = .95, .48, .85
        for x in (-L, L):
            for y in (-W, W): b.tube([(x, y, 0), (x, y, H + (.75 if x > 0 else .05))], .045, "bamboo", 7)
        for zz in (.06, H * .5, H):
            for y in (-W, W): b.tube([(-L - .1, y, zz), (L + .1, y, zz)], .032, "culm_old", 6)
            b.tube([(-L, -W, zz), (-L, W, zz)], .032, "culm_old", 6)
        for i in range(9):
            x = -L + (i + .5) * 2 * L / 9
            for y in (-W, W): b.tube([(x, y, 0), (x, y, H)], .02, "culm_old", 5)
            b.tube([(x, -W, H), (x, W, H)], .022, "culm_old", 5)
        for i in range(5): y = -W + (i + .5) * 2 * W / 5; b.tube([(-L, y, 0), (-L, y, H)], .02, "culm_old", 5); b.tube([(L, y, H * .78), (L, y, H * 1.75)], .022, "culm_old", 5)
        for zz in (H * .82, H * 1.7): b.tube([(L, -W, zz), (L, W, zz)], .03, "bamboo", 6)
        b.tube([(L, 0, H * 1.7), (L * .4, 0, H * 1.55), (-L * .7, .05, H * 1.02)], .014, "rope", 4)
        arc = [(1.9 - 1.5 * t, 1.1 - 1.1 * t, 2.7 * math.sin(t * 2.2)) for t in (k / 10 for k in range(11))]; b.tube(arc, [.045 - .003 * k for k in range(11)], "bamboo", 7); e = arc[-1]; b.tube([e, (e[0] - .02, e[1], e[2] - .9)], .013, "rope", 4)
        b.tube([(e[0] - .02 + .16 * math.cos(q * .7), e[1], e[2] - 1.06 + .16 * math.sin(q * .7)) for q in range(10)], .013, "rope", 4, False)
        with b.at(-.45, .1, .05): b.blob(.13, "cloth_red", .7, .3, 2)
        for i in range(26): a = RNG.uniform(0, 6.3); b.leaf((RNG.uniform(-.8, .8), RNG.uniform(-.4, .4), .04), (math.cos(a), math.sin(a), .1), .3, .05, "straw", 0)
    return b.done()


def lean_to(u, v, z, turn=0.0, w=3.4, d=2.3):
    """Traveller's shelter: four posts and a sloping straw roof open to its -Y side."""
    b = Build("shelter")
    with on_ground(b, u, v, z, turn):
        for x in (-w / 2, w / 2): b.tube([(x, -d / 2, -.3), (x, -d / 2, 2.3)], .07, "wood", 7); b.tube([(x, d / 2, -.3), (x, d / 2, 1.45)], .07, "wood", 7); b.beam((x, -d / 2 - .35, 2.42), (x, d / 2 + .35, 1.25), .09, .09, "wood")
        for y, h in ((-d / 2, 2.3), (d / 2, 1.42)): b.beam((-w / 2 - .3, y, h), (w / 2 + .3, y, h), .09, .1, "wood")
        th = lambda y: 2.52 - (y + d / 2 + .4) * (1.17 / (d + .7)); y0, y1 = -d / 2 - .45, d / 2 + .5
        b.add([(x, y, th(y) + dz) for dz in (0, .16) for x, y in ((-w / 2 - .4, y0), (w / 2 + .4, y0), (w / 2 + .4, y1), (-w / 2 - .4, y1))], [(3, 2, 1, 0), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)], "straw"); r = random.Random(3)
        for _ in range(620): x, y = r.uniform(-w / 2 - .4, w / 2 + .4), r.uniform(y0, y1 - .1); b.leaf((x, y, th(y) + .17), (r.uniform(-.15, .15), 1, -.38), r.uniform(.35, .6), .05, "straw", .05)
        for i in range(12): x = -w / 2 + (i + .5) * w / 12; b.tube([(x, d / 2, 0), (x, d / 2, 1.35)], .028, "culm_old", 5)
        b.box(-w / 2 + .2, d / 2 - .75, .30, w / 2 - .5, d / 2 - .2, .38, "wood_pale.plank")
        for x in (-w / 2 + .4, w / 2 - .8): b.box(x - .06, d / 2 - .65, 0, x + .06, d / 2 - .3, .30, "wood")
    return b.done()


def pebbles(points, seed=0, colour=(.15, .15, .135), lo=.04, hi=.16, name="pebble"):
    """Many small stones at (u, v, z) in one object."""
    p = np.asarray(points, float)
    if not len(p): return
    r = np.random.default_rng(seed); base = np.array([(1, 0, 0), (.5, .87, 0), (-.5, .87, 0), (-1, 0, 0), (-.5, -.87, 0), (.5, -.87, 0), (.45, .2, .55), (-.3, .4, .6), (-.2, -.45, .5)]); f = np.array([(0, 1, 6), (1, 7, 6), (1, 2, 7), (2, 3, 7), (3, 8, 7), (3, 4, 8), (4, 5, 8), (5, 6, 8), (5, 0, 6), (6, 7, 8)])
    n = len(p); a, s = r.uniform(0, 6.3, n), lo + (hi - lo) * r.random(n) ** 2.5; k = base[None] * (1 + r.uniform(-.25, .25, (n, 9, 1))) * s[:, None, None]; X, Y = P(p[:, 0], p[:, 1]); v = np.stack([k[..., 0] * np.cos(a)[:, None] - k[..., 1] * np.sin(a)[:, None] + X[:, None], k[..., 0] * np.sin(a)[:, None] + k[..., 1] * np.cos(a)[:, None] + Y[:, None], k[..., 2] + p[:, 2, None] - .01], -1)
    c = np.repeat(np.array(colour)[None] * r.uniform(.55, 1.35, (n, 1)), 9, 0); return place(name, data(name, v.reshape(-1, 3), (f[None] + np.arange(n)[:, None, None] * 9).reshape(-1, 3), tinted(), c, False), block=False)


def slab(b, lo, hi, w, th, material):
    """Walkable slab from lo to hi, both (u, v, z) of the top's middle line; the kit's beams have their faces inside out."""
    a, c = Vector((*P(*lo[:2]), lo[2])), Vector((*P(*hi[:2]), hi[2])); d = c - a; side = Vector((-d.y, d.x, 0)).normalized() * w / 2; dn = Vector((0, 0, -th))
    b.add([a - side, c - side, c + side, a + side] + [p + dn for p in (a - side, c - side, c + side, a + side)], [(0, 1, 2, 3), (7, 6, 5, 4), (4, 5, 1, 0), (5, 6, 2, 1), (6, 7, 3, 2), (7, 4, 0, 3)], material)


# ---------------------------------------------------------------- moon shoal, cave and stair
def islands(blobs, bed=-1.1, rough=.22, seed=0, scale=.33):
    """Low ground rising out of water: blobs of (u, v, ru, rv, height)."""
    def height(U, V):
        n = fbm(U * scale, V * scale, seed=seed); Z = np.full(np.shape(U), float(bed))
        for u, v, a, b, h in blobs: Z = np.maximum(Z, bed + (h - bed) * smooth(1.32, .62, np.hypot((U - u) / a, (V - v) / b) + n * rough))
        return Z + .05 * fbm(U * 1.1, V * 1.1, seed=seed + 3)
    return height


def causeway(line, z, rocks, width=1.4, size=.62, gap=1.12, seed=0):
    """Flat-topped rocks to step on through water, with an unseen strip that lets people cross the gaps."""
    r = random.Random(seed); pts = along(line, gap)
    for u, v in pts + [line[-1][:2]]:
        s = size * r.uniform(.8, 1.3); o = stand("stones", r.choice(rocks.low), u + r.uniform(-.2, .2), v + r.uniform(-.2, .2), z - .30 * s, r.uniform(0, 6.3), (s * r.uniform(.95, 1.3), s * r.uniform(.8, 1.05), s * .62), False)
        for _ in range(r.randint(0, 2)): a = r.uniform(0, 6.3); rocks.put(u + math.cos(a) * s * 1.3, v + math.sin(a) * s * 1.2, -.12, r.uniform(.16, .34), block=False)
    g = Build("causeway")
    for (u0, v0), (u1, v1) in zip([p[:2] for p in line], [p[:2] for p in line[1:]]):
        e = 1.1 / math.hypot(u1 - u0, v1 - v0); slab(g, (u0 - (u1 - u0) * e, v0 - (v1 - v0) * e, z), (u1 + (u1 - u0) * e, v1 + (v1 - v0) * e, z), width, .1, "stone")
    o = g.done(walk=True, block=False); o["ghost"] = True; return o


def crystal(b, x, y, z, h, r, material, lean=(0, 0), n=6, turn=0.0):
    """Hexagonal crystal with a cut point."""
    with b.at(x, y, z, turn, 1, *lean):
        ring = lambda q, zz: [(math.cos(k * math.tau / n) * q, math.sin(k * math.tau / n) * q, zz) for k in range(n)]
        v = ring(r * .82, 0) + ring(r, h * .72) + [(r * .15, 0, h)]; b.add(v, [(k, (k + 1) % n, n + (k + 1) % n, n + k) for k in range(n)] + [(n + k, n + (k + 1) % n, 2 * n) for k in range(n)], material)


def crystal_cluster(b, z, h, material, n=9, spread_=.6, seed=0, glow=None):
    r = random.Random(seed)
    for i in range(n):
        a, d = i * 2.4 + r.uniform(-.3, .3), spread_ * math.sqrt((i + .3) / n); k = 1 - .72 * (i / n) ** .7; m = glow if glow and i % 3 == 1 else material
        crystal(b, math.cos(a) * d, math.sin(a) * d, z - .1, h * k * r.uniform(.85, 1.1), .15 * h * (.5 + .5 * k), m, (-.62 * d / spread_ * math.sin(a), .62 * d / spread_ * math.cos(a)), 6, r.uniform(0, 6))


def moon_disc(b, r, phase, lit="moonglow", y=0.0, dark="crystal_dark"):
    """Round stone face in the XZ plane towards -Y whose inlay shows the moon: 0 new, .5 half, 1 full."""
    n = 48; ring = lambda q, yy: [(math.cos(k * math.tau / n) * q, yy, math.sin(k * math.tau / n) * q) for k in range(n)]
    v = ring(r * 1.22, y + .10) + ring(r * 1.22, y - .10) + ring(r * 1.02, y - .13) + ring(r * .98, y - .05); b.add(v, [(j * n + k, j * n + (k + 1) % n, (j + 1) * n + (k + 1) % n, (j + 1) * n + k) for j in range(3) for k in range(n)], "stone_pale"); b.add(ring(r * 1.22, y + .10), [tuple(range(n))], "stone")
    b.add(ring(r * .99, y - .055), [tuple(reversed(range(n)))], dark)
    if phase > 0:
        if phase >= 1: pts = [(x, y - .075, z) for x, _, z in ring(r * .86, 0)]
        else:
            w = 1 - 2 * phase; half = [(math.cos(t) * r * .86, math.sin(t) * r * .86) for t in (-math.pi / 2 + math.pi * k / 24 for k in range(25))]; pts = [(x, y - .075, z) for x, z in half] + [(x * w, y - .075, z) for x, z in reversed(half)][1:-1]
        c = (sum(p[0] for p in pts) / len(pts), y - .075, 0); b.add([c] + pts, [f for k in range(len(pts)) for f in ((0, k + 1, (k + 1) % len(pts) + 1), (0, (k + 1) % len(pts) + 1, k + 1))], lit)
    else: b.tube([(x * .9, y - .07, z * .9) for x, _, z in ring(r, 0)] + [(r * .9, y - .07, 0)], .014, "pearl", 4, False)


def moon_crystal(u, v, z, phase, seed=0, turn=-90):
    """Stone of the three-part lock: a moon face between crystals, darker or brighter with its phase. turn is where it looks."""
    b = Build("moon_crystal"); face = math.radians(turn + 45 + 90)
    with b.at(*P(u, v), z, face):
        kind, glow = (("crystal_dark", None), ("crystal", None), ("crystal", "moonglow"))[0 if phase == 0 else 1 if phase < 1 else 2]
        b.lathe([(1.0, -.4), (.94, .10), (.68, .16), (.60, .34)], "stone", 9)
        with b.at(0, 0, 1.16): moon_disc(b, .68, phase, "moonface", y=-.10)
        with b.at(0, .28, .16): crystal_cluster(b, 0, 2.15 if phase else 1.9, kind, 8, .5, seed, glow)
        for q in (-1, 1):
            with b.at(q * .84, .05, .05): crystal_cluster(b, 0, .85, kind, 5, .26, seed + q + 3, glow)
    return b.done()


def glints(points, material="moonglow", seed=0, lo=.018, hi=.05, name="glint"):
    """Crystal dust: tiny bright splinters at (u, v, z)."""
    r = random.Random(seed); b = Build(name)
    for u, v, z in points:
        s = r.uniform(lo, hi); x, y = P(u, v)
        with b.at(x, y, z + s, r.uniform(0, 6)): b.add([(s, 0, 0), (0, s, 0), (-s, 0, 0), (0, -s, 0), (0, 0, s * 1.8), (0, 0, -s)], [(0, 1, 4), (1, 2, 4), (2, 3, 4), (3, 0, 4), (1, 0, 5), (2, 1, 5), (3, 2, 5), (0, 3, 5)], material)
    return b.done(block=False)


def seams(b, runs, material="moonglow", w=.03):
    """Glowing veins along lists of points in the builder's frame."""
    for run in runs: b.tube(run, w, material, 5)


def cave_gate(u, v, z, turn=0.0, r=1.75, glow="moonglow", ajar=.34, name="cave_gate"):
    """Carved cliff gate: stepped stone surround, round doorway, two moon-carved leaves a hand's breadth open."""
    b = Build(name)
    with b.at(*P(u, v), z, T(turn)):
        n = 56; cz = r * .97; arc = lambda q, y: [(math.cos(k * math.tau / n) * q, y, max(-.05, cz + math.sin(k * math.tau / n) * q)) for k in range(n)]
        W, HH = r * 1.95, r * 2.75; outer = []
        for k in range(n):
            c, s = math.cos(k * math.tau / n), math.sin(k * math.tau / n); t = min(W / max(abs(c), 1e-6), (HH - cz) / s if s > 1e-6 else cz / -s if s < -1e-6 else 1e9); outer.append((c * t, 0, cz + s * t))
        b.add(outer + arc(r * 1.02, 0), [(k, (k + 1) % n, n + (k + 1) % n, n + k) for k in range(n)], "stone"); b.box(-W, .42, -.6, W, 1.2, HH, "stone.block")
        for q, d, m in ((1.34, -.10, "stone_dark"), (1.22, -.22, "stone_pale"), (1.08, -.12, "stone")):
            v0 = arc(r * q, 0) + arc(r * q, d) + arc(r * (q - .12), d) + arc(r * (q - .12), 0); b.add(v0, [(j * n + k, j * n + (k + 1) % n, (j + 1) * n + (k + 1) % n, (j + 1) * n + k) for j in range(3) for k in range(n)], m)
        for k in range(8):  # phases of the moon around the ring
            a = math.radians(-18 + 216 * k / 7)
            with b.at(math.cos(a) * r * 1.21, -.13, cz + math.sin(a) * r * 1.21): moon_disc(b, .15, (0, .25, .5, 1, 1, .5, .25, 0)[k], glow)
        b.box(-r, .30, 0, r, .34, r * 2, glow)
        for q in (-1, 1):  # door leaves
            half = [(q * (ajar / 2 + max(0, math.cos(t) * r - ajar / 2)), cz + math.sin(t) * r) for t in (-math.pi / 2 + math.pi * k / 24 for k in range(25))]; half = [(x, max(0, zz)) for x, zz in half]; m = len(half); fr = [(x, .06, zz) for x, zz in half]; bk = [(x, .24, zz) for x, zz in half]
            b.add(fr + bk, [tuple(range(m))[::q], tuple(range(m, 2 * m))[::-q]] + [(k, (k + 1) % m, m + (k + 1) % m, m + k)[::-q] for k in range(m)], "stone_dark")
            for rr, w in ((.82, .05), (.60, .035), (.34, .05)): pts = [(q * math.cos(t) * r * rr, .04, cz + math.sin(t) * r * rr) for t in (-1.25 + 2.5 * k / 20 for k in range(21))]; b.tube([p for p in pts if abs(p[0]) > ajar / 2 + .05], w, "stone_pale", 6)
            for t in (-.8, -.4, 0, .4, .8): b.beam((q * math.cos(t) * r * .40, .03, cz + math.sin(t) * r * .40), (q * math.cos(t) * r * .78, .03, cz + math.sin(t) * r * .78), .06, .05, "stone_pale")
            b.tube([(q * (ajar / 2 + .12), .0, cz - .16), (q * (ajar / 2 + .12), -.07, cz), (q * (ajar / 2 + .12), .0, cz + .16)], .03, "bronze", 6)
            with b.at(q * W * .88, -.28): b.box(-.36, -.30, -.5, .36, .34, .35, "stone_pale"); b.lathe([(.27, .35), (.23, .6), (.21, HH - .5), (.30, HH - .15), (.34, HH)], "stone_pale", 12)
        b.box(-W - .25, -.50, HH, W + .25, 1.2, HH + .30, "stone_pale")
        for k in range(9):
            with b.at(-W + 2 * W * k / 8, -.42, HH + .30): b.box(-.10, -.16, 0, .10, .3, .16, "stone_dark"); b.box(-.20, -.26, .16, .20, .3, .28, "stone_dark")
        with b.at(0, .35, HH + .52): roof(b, 2 * W + 1.5, 2.3, 0, .85, gable=.35, lift=.42, pitch=.22, tile="stone_dark", ridge="stone")
    return b.done()


def array(u, v, z, r, material="moonglow", stone="stone_pale", turn=0.0, seed=0, name="array", broken=0.0, base=True, trigrams=True):
    """Ritual circle set into the floor: rings, eight trigrams, moon and stars. broken 0..1 leaves gaps."""
    rnd = random.Random(seed); b = Build(name)
    with b.at(*P(u, v), z, turn):
        n = 96
        if base: b.lathe([(r * 1.06, -.5), (r * 1.06, .03), (r * 1.03, .05), (r * .02, .05)], stone, n)
        top = .062
        def band(r0, r1, m, a0=0, a1=math.tau, zz=top):
            k0 = max(2, int(n * (a1 - a0) / math.tau)); pts = [(math.cos(a0 + (a1 - a0) * k / k0) * q, math.sin(a0 + (a1 - a0) * k / k0) * q, zz) for k in range(k0 + 1) for q in (r0, r1)]
            fs = [(2 * k, 2 * k + 1, 2 * k + 3, 2 * k + 2) for k in range(k0) if rnd.random() >= broken * .6]; b.add(pts, fs, m)
        band(.965 * r, 1.02 * r, "stone_dark"); band(.90 * r, .925 * r, material); band(.66 * r, .675 * r, material); band(.64 * r, .655 * r, "stone_dark"); band(.30 * r, .32 * r, material); band(.27 * r, .29 * r, "stone_dark")
        for i, code in enumerate((7, 3, 5, 1, 6, 2, 4, 0)):
            if rnd.random() < broken * .4: continue
            with b.at(rz=i * math.pi / 4):
                for j in range(3 * trigrams):
                    x = r * (.72 + .055 * j)
                    for y0, y1 in (((-.11, .11),) if code >> j & 1 else ((-.11, -.02), (.02, .11))): b.box(x, y0 * r, .04, x + .028 * r, y1 * r, top + .01, material)
            with b.at(rz=(i + .5) * math.pi / 4): b.beam((r * .34, 0, .055), (r * .62, 0, .055), .035 * r ** .5, .02, "stone_dark"); b.box(r * .80, -.012 * r, .04, r * .88, .012 * r, top, material)
        for k in range(8):
            a, c = k * math.tau / 8 + .2, (k + 3) * math.tau / 8 + .2; b.beam((math.cos(a) * r * .645, math.sin(a) * r * .645, .058), (math.cos(c) * r * .645, math.sin(c) * r * .645, .058), .022 * r ** .5, .012, material)
        pts = [(math.cos(t) * r * .22, math.sin(t) * r * .22, top) for t in (math.pi / 2 + math.pi * k / 20 for k in range(21))] + [(math.cos(t) * r * .22 * .45, math.sin(t) * r * .22, top) for t in (3 * math.pi / 2 - math.pi * k / 20 for k in range(21))]; b.add(pts, [(k, k + 1, 40 - k, 41 - k) for k in range(20)], material)
    return b.done(walk=True, block=False)


def stele(u, v, z, turn=0.0, h=1.9, tilt=0.0, material="stone", mark="moon"):
    """Standing stone on a plinth: a carved crescent in a ring on its face, a red ribbon tied round it, or a plain worn face."""
    b = Build("stele")
    with b.at(*P(u, v), z, T(turn), 1, tilt * .4, tilt):
        b.box(-.62, -.36, -.3, .62, .36, .26, "stone_dark"); b.prism([(-.46, -.13), (.46, -.13), (.46, .13), (-.46, .13)], .26, h * .86, material); n = 10
        b.add([(math.cos(math.pi * k / n) * .46, y, h * .86 + math.sin(math.pi * k / n) * .30) for y in (-.13, .13) for k in range(n + 1)], [tuple(range(n + 1))[::-1], tuple(range(n + 1, 2 * n + 2))] + [(k, k + 1, n + 2 + k, n + 1 + k) for k in range(n)], material)
        c, m = h * .66, 32; ring = lambda k, q, y: (math.sin(k * math.tau / m) * q, y, c + math.cos(k * math.tau / m) * q)
        if mark == "moon":
            b.add([ring(k, q, -.142) for k in range(m) for q in (.285, .33)], [(2 * k, 2 * k + 1, 2 * ((k + 1) % m) + 1, 2 * ((k + 1) % m)) for k in range(m)], "stone_dark"); arc = [math.radians(200 * k / 16 - 10) for k in range(17)]; lean = .45
            face = [(-math.sin(t) * .22, math.cos(t) * .22) for t in arc] + [(-math.sin(t) * .22 * .42, math.cos(t) * .22) for t in arc]
            b.add([(x * math.cos(lean) - q * math.sin(lean), -.144, c + x * math.sin(lean) + q * math.cos(lean)) for x, q in face], [(k, k + 1, k + 18, k + 17) for k in range(16)], "stone_dark")
        elif mark == "ribbon":
            b.box(-.485, -.155, c - .07, .485, .155, c + .07, "cloth_red"); b.box(-.09, -.20, c - .09, .09, -.15, c + .09, "cloth_red"); [b.beam((q * .05, -.17, c - .06), (q * .16, -.18, c - .48), .10, .015, "cloth_red") for q in (-1, 1)]
    for _ in range(28): RNG.random()  # the kit's dice stay where they were, so the props after this one do too
    return b.done()


def shell_boat(u, v, z, turn=0.0, length=4.4, roll=.35):
    """Rowing boat drawn up on the shore, broken planks showing its ribs."""
    b = Build("boat")
    with b.at(*P(u, v), z, T(turn), 1, roll):
        n = 16; w = lambda t: .72 * max(.04, math.sin(math.pi * min(1, .06 + .94 * t)) ** .6); s = lambda t: .50 + .35 * abs(2 * t - 1) ** 2.5; rows = [[(length * (i / n - .5), y * w(i / n), zz) for y, zz in ((-1, s(i / n)), (-.86, .22), (-.45, .02), (0, -.04), (.45, .02), (.86, .22), (1, s(i / n)))] for i in range(n + 1)]; vs = [p for q in rows for p in q]; fs = [(7 * i + k, 7 * i + 7 + k, 7 * i + 8 + k, 7 * i + 1 + k) for i in range(n) for k in range(6) if not (k in (0, 1) and i in (9, 10, 11) or k == 4 and i == 4)]
        b.add(vs, fs, "wood_grey", False); b.add(vs, [f[::-1] for f in fs], "wood", False)
        for i in range(1, n, 2): b.tube([(p[0], p[1] * .97, p[2] + .02) for p in rows[i]], .03, "wood_dark", 5)
        for q in (0, 6): b.tube([r_[q] for r_ in rows], .045, "wood", 6)
        for t in (.3, .62): b.box(length * (t - .5) - .12, -w(t) * .92, .36, length * (t - .5) + .12, w(t) * .92, .41, "wood_pale")
    return b.done()


def paving(poly, h, z, cell=.9, seed=0, material="stone_pale", skip=.08, name="paving", fit=P, burnt=()):
    """Large worn slabs filling a (u, v) outline at height z; some are sunk or gone, those within a burnt (u, v, radius) are sooted black."""
    r = random.Random(seed); us, vs = [p[0] for p in poly], [p[1] for p in poly]; b = Build(name); v = min(vs); row = 0
    inside = lambda u, v: sum((v0 > v) != (v1 > v) and u < (u1 - u0) * (v - v0) / (v1 - v0) + u0 for (u0, v0), (u1, v1) in zip(poly, poly[1:] + poly[:1])) % 2
    while v < max(vs):
        u = min(us) - r.uniform(0, cell); d = cell * r.uniform(.72, .95)
        while u < max(us):
            w = cell * r.uniform(.8, 1.7)
            if inside(u + w / 2, v + d / 2) and r.random() > skip:
                q = z + r.uniform(-.02, .02); e = .02; c = [(u + e + r.uniform(0, .03), v + e), (u + w - e, v + e + r.uniform(0, .03)), (u + w - e - r.uniform(0, .03), v + d - e), (u + e, v + d - e - r.uniform(0, .03))]; heat = max((1 - math.hypot(u + w / 2 - x, v + d / 2 - y) / q_ for x, y, q_ in burnt), default=-1) + r.uniform(-.22, .22); b.prism([fit(*p) for p in c], q - .35, q, "soot" if heat > .42 else "scorched" if heat > .08 else material if r.random() < .7 else "stone")
            u += w
        v += d; row += 1
    return b.done(walk=True, block=False)


def driftwood(items, h, seed=0):
    """Bleached branches on the ground: (u, v, direction, length)."""
    r = random.Random(seed); b = Build("driftwood")
    for u, v, deg, L in items:
        a = math.radians(deg); pts = [(u + math.cos(a) * L * (t - .5) - math.sin(a) * .2 * math.sin(t * 4), v + math.sin(a) * L * (t - .5) + math.cos(a) * .2 * math.sin(t * 4)) for t in (k / 7 for k in range(8))]; line = [Vector((*P(*p), h(*p) + .10 + .16 * math.sin(k * .9))) for k, p in enumerate(pts)]; b.tube(line, [.12 - .012 * k for k in range(8)], "wood_grey", 7)
        for k in (2, 4, 5): e = line[k] + Vector((r.uniform(-.5, .5), r.uniform(-.5, .5), r.uniform(.15, .5))); b.tube([line[k], e], [.05, .015], "wood_grey", 5)
    return b.done(block=False)


# ---------------------------------------------------------------- caves
CAVE_ROCK = (.105, .125, .155)


def stalagmite_mesh(seed=0, h=3.0, r=.42, rock=(.17, .185, .20), hang=False, pale=(.34, .35, .33)):
    """Dripstone: stacked bulges with flutes, pale where the water runs."""
    n, m = 22, 46; a, t = np.meshgrid(np.arange(n) * math.tau / n, np.linspace(0, 1, m)); prof = (1 - t) ** .72 * (1 + .9 * smooth(.16, 0, t)); bulge = .16 * np.abs(np.sin(t * (9 + seed % 4) + seed)) + .10 * vnoise(t * 7, 0, seed=seed)
    rad = r * (prof * (1 + bulge) + .015) * (1 + .13 * np.sin(a * 5 + seed + 2.5 * t) * (1 - t) + .16 * vnoise(np.cos(a) * 1.6, np.sin(a) * 1.6, t * 5 * h / 3, seed)); z = h * t * (-1 if hang else 1); wob = .10 * h * vnoise(t * 1.5, 0, seed=seed + 9) * t
    v = np.stack([rad * np.cos(a) + wob, rad * np.sin(a), z], -1).reshape(-1, 3); i, j = np.meshgrid(np.arange(n), np.arange(m - 1)); f = np.stack([j * n + i, j * n + (i + 1) % n, (j + 1) * n + (i + 1) % n, (j + 1) * n + i], -1).reshape(-1, 4)
    k = smooth(-.2, .5, vnoise(np.cos(a) * 3, np.sin(a) * 3, t * 2, seed + 4)); C = mix(np.array(rock) * (1 + .3 * bulge[..., None] * 4), np.array(pale), k * .7 * (.3 + .7 * t)); return data("stalagmite", v, f[:, ::-1] if hang else f, tinted("tinted_wetrock", .38, .25), C.reshape(-1, 3), True)


class Drips:
    def __init__(self, seed=0):
        self.up = [stalagmite_mesh(seed + i, 1.0, .19 + .035 * (i % 3)) for i in range(6)]; self.down = [stalagmite_mesh(seed + 30 + i, 1.0, .10 + .025 * (i % 3), hang=True) for i in range(5)]; self.r = random.Random(seed)

    def group(self, u, v, h, s, n=6):
        """A tall one with shorter ones round its foot."""
        z = h if callable(h) else lambda *_: h
        for i in range(n):
            a, d = i * 2.4 + self.r.uniform(-.3, .3), (0 if i == 0 else s * self.r.uniform(.22, .55)); k = s if i == 0 else s * self.r.uniform(.22, .66); uu, vv = u + math.cos(a) * d, v + math.sin(a) * d; stand("stalagmite", self.r.choice(self.up), uu, vv, z(uu, vv) - .12, self.r.uniform(0, 6), (k * self.r.uniform(.8, 1.2), k * self.r.uniform(.8, 1.2), k), k > .6)

    def hang(self, u, v, z, s, n=5, width=1.4):
        for i in range(n): k = s * self.r.uniform(.35, 1); stand("stalactite", self.r.choice(self.down), u + self.r.uniform(-width, width), v + self.r.uniform(-.4, .4), z, self.r.uniform(0, 6), (k, k, k), False)


def moonbeam(u, v, z, reach, power, colour=(.72, .86, 1.0), up=14.0, tilt=(-3.0, 2.5)):
    """Light falling through a hole in the roof: a soft-edged bright pool on the ground."""
    l = bpy.data.lights.new("beam", "SPOT"); l.energy, l.color, l.spot_size, l.spot_blend, l.shadow_soft_size = power, colour, 2 * math.atan2(reach, up), .35, .25; o = bpy.data.objects.new("beam", l); src = Vector((*P(u + tilt[0], v + tilt[1]), z + up)); o.location = src
    o.rotation_euler = (Vector((*P(u, v), z)) - src).to_track_quat("-Z", "Y").to_euler(); bpy.context.scene.collection.objects.link(o)


def glow_light(u, v, z, power, colour, size=.6):
    """Coloured light around a glowing thing."""
    l = bpy.data.lights.new("glow", "POINT"); l.energy, l.color, l.shadow_soft_size = power, colour, size; o = bpy.data.objects.new("glow", l); o.location = (*P(u, v), z); bpy.context.scene.collection.objects.link(o)


def pavilion(name, u, v, z, w=4.0, d=4.0, h=2.9, rz=0.0, base=.55, tile="tile_moss", frame="vermilion", steps=(0,), rise=1.9):
    """Open four-post pavilion on a stone base, low seats between the posts."""
    o = podium(name, 0, 0, w + 1.5, d + 1.5, base, rz, steps=steps, step_w=1.7); o.matrix_world = Matrix.Translation((*P(u, v), z)); o.data.update(); b = Build(name)
    with b.at(*P(u, v), z + base, rz):
        for x in (-w / 2, w / 2):
            for y in (-d / 2, d / 2): b.tube([(x, y, 0), (x, y, h)], .13, frame, 10); b.box(x - .22, y - .22, 0, x + .22, y + .22, .14, "stone_pale")
        for q in (-1, 1):
            b.box(-w / 2, q * d / 2 - .07, h - .42, w / 2, q * d / 2 + .07, h - .16, frame); b.box(q * w / 2 - .07, -d / 2, h - .42, q * w / 2 + .07, d / 2, h - .16, frame)
            for k in range(1, 8): x = -w / 2 + w * k / 8; b.box(x - .02, q * d / 2 - .02, h - .72, x + .02, q * d / 2 + .02, h - .42, frame); b.box(q * w / 2 - .02, x * d / w - .02, h - .72, q * w / 2 + .02, x * d / w + .02, h - .42, frame)
        for side in range(4):
            if side in steps: continue
            L, off = (w, d / 2) if side % 2 == 0 else (d, w / 2)
            with b.at(rz=side * math.pi / 2): b.box(-L / 2, -off - .16, .36, L / 2, -off + .16, .43, "wood"); [b.box(x - .03, -off - .02, 0, x + .03, -off + .02, .36, frame) for x in np.linspace(-L / 2 + .3, L / 2 - .3, 7)]
        beam = b.beam; b.beam = lambda p, q, *a: None if p[1] == q[1] == 0 else beam(p, q, *a)  # a pointed roof has no ridge to fold over itself
        roof(b, w + 1.7, d + 1.7, h - .1, rise, gable=None, lift=.62, tile=tile); b.beam = beam; b.lathe([(.34, h + rise - .22), (.34, h + rise - .02), (.22, h + rise + .10), (.10, h + rise + .28), (.17, h + rise + .46), (.02, h + rise + .82)], "tile_ridge", 10)
    return b.done()


def altar(u, v, z, rz=0.0, phase=1, glow="moonglow"):
    """Stone table with a moon disc, burner and candles."""
    b = Build("altar")
    with b.at(*P(u, v), z, rz):
        b.box(-.85, -.38, 0, .85, .38, .14, "stone_dark"); b.box(-.72, -.28, .14, .72, .28, .62, "stone"); b.box(-.92, -.42, .62, .92, .42, .76, "stone_pale")
        with b.at(0, .16, 1.36): moon_disc(b, .46, phase, glow)
        b.lathe([(.10, .76), (.17, .86), (.17, .96), (.13, .98)], "bronze", 12)
        for q in (-1, 1): b.tube([(q * .62, -.05, .76), (q * .62, -.05, 1.0)], .035, "cloth_red", 7); lamp(b, q * .62, -.05, 1.06, "fire")
        for q in (-1, 1):
            with b.at(q * .62, -.05, 1.0): b.lathe([(.012, 0), (.032, .05), (.004, .14)], "lantern", 7)
    return b.done()


def dais(u, v, z, radii, name="dais", material="stone", rise=.14):
    """Round steps: outer ring lowest."""
    b = Build(name)
    with b.at(*P(u, v)):
        for i, r in enumerate(radii): b.lathe([(r, z - .8), (r, z + rise * (i + 1) - .02), (r - .03, z + rise * (i + 1)), (.02, z + rise * (i + 1))], material if i % 2 == 0 else "stone_pale", 72)
    return b.done(walk=True, block=False)


# ---------------------------------------------------------------- ruins
def decay(b, first, holes=(), amount=.18, size=1.1, seed=0):
    """Tear holes into the faces a Build gained since face number first: around (x, y, r) and where noise says so."""
    F = b.f[first:]; c = np.array([np.mean([b.v[i] for i in f], axis=0) for f in F]); n = fbm(c[:, 0] / size, c[:, 1] / size, c[:, 2] / size, seed); gone = n > .55 - amount * 1.6
    for x, y, q in holes: gone |= np.hypot(c[:, 0] - x, c[:, 1] - y) + .9 * n * q < q
    keep = [i for i, g in enumerate(gone) if not g]; b.f[first:] = [F[i] for i in keep]; b.m[first:] = [b.m[first + i] for i in keep]; b.s[first:] = [b.s[first + i] for i in keep]


def rafters(b, w, d, z, rise, gap=.55, seed=0, material="char", miss=.25):
    """Bare roof timbers under a w x d roof with its ridge along X."""
    r = random.Random(seed); n = int(w / gap)
    for i in range(n + 1):
        x = -w / 2 + w * i / n
        for q in (-1, 1):
            if r.random() > miss: L = r.uniform(.45, 1) if r.random() < .3 else 1; b.beam((x, 0, z + rise - .12), (x, q * d / 2 * L, z + rise * (1 - L) ** 1.22 - .12), .09, .11, material)
    b.beam((-w / 2, 0, z + rise - .2), (w / 2, 0, z + rise - .2), .18, .22, material)
    for q in (-1, 1): b.beam((-w / 2, q * d * .27, z + rise * .37), (w / 2, q * d * .27, z + rise * .37), .14, .16, material)


def broken_wall(p0, p1, h, z=0.0, th=.4, seed=0, low=.25, name="ruin_wall", holes=(), top="stone_dark"):
    """Plastered brick wall between two world points, its top bitten off; brick shows where the plaster fell."""
    r = random.Random(seed); (x0, y0), (x1, y1) = p0, p1; L = math.hypot(x1 - x0, y1 - y0); n = max(4, int(L / .28)); b = Build(name); H = [h * min(1, max(low, .72 + .75 * float(vnoise(i * .16, 0, seed=seed)) + .10 * r.uniform(-1, 1))) for i in range(n + 1)]
    with b.at(x0, y0, z, math.atan2(y1 - y0, x1 - x0)):
        for i in range(n):
            a, c = L * i / n, L * (i + 1) / n
            if any(q0 < (a + c) / 2 < q1 for q0, q1 in holes): continue
            m = max(2, int(H[i] / .3))
            for k in range(m):
                z0, z1 = H[i] * k / m, H[i] * (k + 1) / m; bare = float(fbm(a * .5, z0 * .7, seed=seed + 3)) + .5 * (z1 / H[i]) ** 4 > .22; o = .03 if bare else 0; b.box(a, -th / 2 + o, z0, c, th / 2 - o, z1, "stone_dark.brick" if bare else "plaster")
            b.box(a, -th / 2 + .03, H[i] - .01, c, th / 2 - .03, H[i] + r.uniform(0, .08), top)
        if not holes: b.box(-.05, -th / 2 - .06, -.3, L + .05, th / 2 + .06, .32, "stone.block")
    return b.done()


def rubble(points, h, seed=0, size=1.0, kinds=("tile", "tile", "stone_dark", "plaster", "wood_dark"), name="rubble", block=False):
    """Heaps of broken tile, brick and splinters: (u, v, radius, amount)."""
    r = random.Random(seed); b = Build(name)
    for u, v, rad, n in points:
        for _ in range(int(n)):
            d = rad * abs(r.gauss(0, .5)); a = r.uniform(0, 6.3); uu, vv = u + math.cos(a) * d, v + math.sin(a) * d; z = h(uu, vv) + max(0, .32 * rad * (1 - d / rad)) * r.random() ** .5; k = r.choice(kinds); x, y = P(uu, vv)
            with b.at(x, y, z, r.uniform(0, 6.3), size, r.uniform(-.5, .5), r.uniform(-.5, .5)):
                if k == "tile": m = 5; b.add([(l, math.sin(-1 + 2 * j / m) * .13, math.cos(-1 + 2 * j / m) * .13 - .06) for l in (-.17, .17) for j in range(m + 1)], [f for j in range(m) for f in ((j, j + 1, m + 2 + j, m + 1 + j), (m + 1 + j, m + 2 + j, j + 1, j))], "tile", True)
                elif k == "wood_dark": L = r.uniform(.25, .8); b.box(-L, -.04, -.03, L, .04, .04, r.choice(("wood_dark", "char", "wood_grey")))
                else: s = r.uniform(.07, .2); b.box(-s, -s * .6, -s * .4, s, s * .6, s * .4, k)
    return b.done(block=block)


def flames(b, x, y, z, s=1.0, seed=0, core="flame"):
    """Fire of leaning tongues."""
    r = random.Random(seed)
    for i in range(9):
        a, d = i * 2.4, .20 * s * math.sqrt(i / 9); hh = s * r.uniform(.55, 1.1) * (1 - .4 * i / 9); w = .13 * s; pts = [(x + math.cos(a) * d * (1 - t) + .10 * s * math.sin(t * 5 + i) * t, y + math.sin(a) * d * (1 - t), z + hh * t) for t in (k / 7 for k in range(8))]; b.tube(pts, [w * (.55 + 1.1 * t) * (1 - t) ** .7 + .004 for t in (k / 7 for k in range(8))], core, 7)
    lamp(b, x, y, z + .4 * s, "fire")


def solid(b, verts, faces, material):
    """Add a closed shape with its faces turned outwards, whatever order they were written in."""
    p = [Vector(q) for q in verts]; vol = sum(p[f[0]].dot(p[f[i]].cross(p[f[i + 1]])) for f in faces for i in range(1, len(f) - 1)); b.add(verts, faces if vol > 0 else [f[::-1] for f in faces], material)


def slope_stone(b, x0, x1, profile, material):
    """Prism between x0 and x1 with the (y, z) outline."""
    m = len(profile); solid(b, [(x, y, z) for x in (x0, x1) for y, z in profile], [tuple(range(m)), tuple(range(2 * m - 1, m - 1, -1))] + [(j, m + j, m + (j + 1) % m, (j + 1) % m) for j in range(m)], material)


def broken_column(b, r, z0, z1, seed=0, drum=.92, material="stone_pale", n=20):
    """What is left standing of a column: drums that have shifted a little on each other, and a slanting, splintered top."""
    q = random.Random(seed); a0, lean = q.uniform(0, math.tau), q.uniform(.5, .85); ring = lambda rr, z, dx=0, dy=0: [(dx + rr * math.cos(k * math.tau / n), dy + rr * math.sin(k * math.tau / n), z(k) if callable(z) else z) for k in range(n)]
    tear = [q.uniform(-.25, .25) * r for _ in range(n)]; top = lambda k: z1 + lean * r * math.cos(k * math.tau / n - a0) + tear[k]
    zs = [z1 - drum * .75 - i * drum for i in range(int((z1 - z0) / drum))]; zs = [z for z in zs if z > z0 + .1]; rows = []; dx = dy = 0.0
    rows += [ring(r * .45, lambda k: top(k) * .5 + z1 * .5 - .05), ring(r * .93, lambda k: top(k) + .02), ring(r, lambda k: top(k) - .05)]
    for z in zs: rows += [ring(r, z + .03, dx, dy), ring(r * .92, z + .006, dx, dy)]; dx, dy = dx + q.uniform(-.05, .05), dy + q.uniform(-.05, .05); rows += [ring(r * .92, z - .006, dx, dy), ring(r, z - .03, dx, dy)]
    rows.append(ring(r, z0, dx, dy)); solid(b, [p for row in rows for p in row], [tuple(range(n))] + [(i * n + k, i * n + (k + 1) % n, (i + 1) * n + (k + 1) % n, (i + 1) * n + k) for i in range(len(rows) - 1) for k in range(n)] + [tuple(reversed(range((len(rows) - 1) * n, len(rows) * n)))], material)


def fallen_column(b, r, n=3, seed=0, drum=.92, material="stone_pale"):
    """The drums of a column that fell along +X, rolled a little apart; the last one is splintered."""
    q = random.Random(seed); x = -n * drum / 2
    for i in range(n):
        with b.at(x + drum / 2, q.uniform(-.12, .12) * (i + 1), 0, q.uniform(-.10, .10) * (i + .5)):
            m = 16; end = [drum / 2 - .02 if i < n - 1 else drum / 2 + q.uniform(-.22, .05) for _ in range(m)]; row = lambda rr, xx: [(xx if not isinstance(xx, list) else xx[k], rr * math.cos(k * math.tau / m), rr * math.sin(k * math.tau / m)) for k in range(m)]
            rows = [row(r * .22, -drum / 2 + .12), row(r * .22, -drum / 2), row(r * .94, -drum / 2), row(r, -drum / 2 + .04), row(r, [e - .04 for e in end]), row(r * .92, end)]; solid(b, [p for s in rows for p in s], [tuple(range(m))] + [(j * m + k, j * m + (k + 1) % m, (j + 1) * m + (k + 1) % m, (j + 1) * m + k) for j in range(5) for k in range(m)] + [tuple(reversed(range(5 * m, 6 * m)))], material)
        x += drum + q.uniform(.03, .22)


def fissures(lines, h, seed=0, width=.10, glow="fissure", crust="soot", name="fissures"):
    """Cracks in the paving with fire under them: (x, y, direction in degrees, length) in world metres; jagged, forking, thinning out. h gives the floor's height."""
    q = random.Random(seed); b = Build(name)

    def run(x, y, a0, L, w, forks):
        n = max(3, int(L / .36)); p = [(x, y)]; a = a0
        for i in range(n):
            a = a0 + .45 * (a - a0) + q.uniform(-.62, .62); d = L / n * q.uniform(.6, 1.4); x, y = x + math.cos(a) * d, y + math.sin(a) * d; p.append((x, y))
            if forks and 0 < i < n - 2 and q.random() < .34: run(x, y, a0 + q.choice((-1, 1)) * q.uniform(.5, 1.1), L * q.uniform(.18, .38), w * (1 - i / n) * .62, forks - 1)
        side = []
        for i in range(n + 1):
            (x0, y0), (x1, y1) = p[max(i - 1, 0)], p[min(i + 1, n)]; k = math.hypot(x1 - x0, y1 - y0) or 1; side.append((-(y1 - y0) / k, (x1 - x0) / k, .5 * w * (1 - i / (n + .3)) ** .7 * q.uniform(.6, 1.35)))
        for grow, up, mat in ((3.4, .0, crust), (1.0, .012, glow)):
            rows = [(px + s * nx * hw * grow, py + s * ny * hw * grow, h(px, py) + up) for (px, py), (nx, ny, hw) in zip(p, side) for s in (-1, 1)]; b.add(rows, [(2 * i, 2 * i + 2, 2 * i + 3, 2 * i + 1) for i in range(n)], mat)
    for x, y, deg, L in lines: run(x, y, math.radians(deg), L, width, 2)
    return b.done(walk=False, block=False)


def grand_stair(x, y, rz, width, n, z_top, rise=.25, run=.52, cheek=.6, seed=0, name="grand_stair"):
    """Temple flight going down along -Y: steps of thick squared blocks between sloping side stones, a drum stone at each foot."""
    r = random.Random(seed); b = Build(name); w = width / 2; L, foot = run * n, z_top - rise * n; k = max(2, round(width / 1.2))
    with b.at(x, y, 0, rz):
        for i in range(n):
            z = z_top - rise * (i + 1); b.box(-w, -run * (i + 1), z - 1.4, w, -run * i, z - .05, "stone_dark"); cuts = [-w] + [w * (2 * (j + .5 * (i % 2)) / k - 1) + r.uniform(-.14, .14) for j in range(1 - i % 2, k)] + [w]
            for c0, c1 in zip(cuts, cuts[1:]): q = r.uniform(-.02, .012); b.box(c0 + .014, -run * (i + 1) - .02 + r.uniform(-.015, .015), z - rise - .04, c1 - .014, -run * i + .01, z + q, "stone_pale" if r.random() < .85 else "stone")
    b.done(walk=True, block=False); b = Build(name + "_sides")
    with b.at(x, y, 0, rz):
        for q in (-1, 1):
            x0, x1 = sorted((q * w, q * (w + cheek))); slope_stone(b, x0 + .05, x1 - .05, [(.2, z_top + .02), (-.15, z_top + .02), (-L - .05, foot + .10), (-L - .05, foot - 1.4), (.2, foot - 1.4)], "stone.block"); slope_stone(b, x0, x1, [(.25, z_top + .16), (-.18, z_top + .16), (-L - .35, foot + .20), (-L - .35, foot - .2), (-L - .15, foot + .04), (-.15, z_top), (.25, z_top)], "stone_pale")
            with b.at((x0 + x1) / 2 - .16, -L - .62, foot + .46, 0, 1, 0, math.pi / 2): b.lathe([(.05, -.02), (.40, 0), (.46, .06), (.46, .26), (.40, .32), (.05, .34)], "stone_pale", 20)
            b.box(x0 - .02, -L - 1.05, foot - .4, x1 + .02, -L - .2, foot + .10, "stone")
    return b.done()


CUBE = ((3, 2, 1, 0), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7))


def arch_bridge(u, v, deg, L, W, z0, z1, rise, water, a=1.3, thick=.24, seed=0, name="arch_bridge"):
    """Small humpbacked stone bridge along deg in the picture: slabs laid across it, a ring of wedge stones over the stream, low parapets with round-headed posts and drum stones at the ends.
    z0, z1: the road at its two ends; water: the stream below; a: half the width of the opening."""
    r = random.Random(seed); w = W / 2; zt = lambda x: z0 + (z1 - z0) * (x / L + .5) + rise * math.cos(math.pi * max(-.5, min(.5, x / L))) ** 2; c = zt(0) - thick - .06 - water; low = min(z0, z1, water) - .9
    piece = lambda b, x0, x1, y0, y1, lo, hi, m: solid(b, [(x, y, zt(x) + d) for d in (lo, hi) for x, y in ((x0, y0), (x1, y0), (x1, y1), (x0, y1))], CUBE, m)
    b = Build(name)
    with b.at(*P(u, v), 0, T(deg)):
        n = round(L / .46); xs = [-L / 2 + L * i / n for i in range(n + 1)]
        for x0, x1 in zip(xs, xs[1:]):
            cuts = [-w] + sorted(r.uniform(-w * .7, w * .7) for _ in range(r.choice((1, 1, 2)))) + [w]
            for y0, y1 in zip(cuts, cuts[1:]): q = r.uniform(-.012, .012); piece(b, x0 + .014, x1 - .014, y0 + .014, y1 - .014, -thick, q, "stone_pale" if r.random() < .6 else "stone")
        for x0, x1 in zip(xs, xs[1:]): b.add([(x0, -w, zt(x0) - .05), (x1, -w, zt(x1) - .05), (x1, w, zt(x1) - .05), (x0, w, zt(x0) - .05)], [(0, 1, 2, 3)], "stone_dark")  # dark joints one can still walk over
    b.done(walk=True, block=False); b = Build(name + "_arch"); ends = sorted({-L / 2 - .15, L / 2 + .15} | {-L / 2 + L * i / 30 for i in range(31)} | {a * math.cos(math.pi * i / 16) for i in range(17)}); foot = lambda x: water + c * math.sqrt(max(0, 1 - (x / a) ** 2)) if abs(x) < a - 1e-6 else low
    with b.at(*P(u, v), 0, T(deg)):
        for x0, x1 in zip(ends, ends[1:]):
            inside = abs(x0 + x1) / 2 < a; f0, f1 = (water + c * math.sqrt(max(0, 1 - (x / a) ** 2)) for x in (x0, x1)) if inside else (low, low); t0, t1 = zt(x0) - .06, zt(x1) - .06
            b.add([(x0, -w, f0), (x1, -w, f1), (x1, -w, t1), (x0, -w, t0)], [(0, 1, 2, 3)], "stone.block"); b.add([(x0, w, f0), (x1, w, f1), (x1, w, t1), (x0, w, t0)], [(3, 2, 1, 0)], "stone.block")
            if inside: b.add([(x0, -w, f0), (x0, w, f0), (x1, w, f1), (x1, -w, f1)], [(0, 1, 2, 3)], "stone_dark")
            for q in (-1, 1): y0, y1 = sorted((q * (w - .03), q * (w + .09))); piece(b, x0, x1, y0, y1, -.22, .0, "stone_pale")
        for k in range(13):  # the ring of wedge stones
            s0, s1 = math.pi * k / 13 + .022, math.pi * (k + 1) / 13 - .022; e = .34 if k == 6 else .27; ring = [(q * math.cos(s), water + h * math.sin(s)) for s, q, h in ((s0, a, c), (s0, a + e, c + e - .06), (s1, a + e, c + e - .06), (s1, a, c))]
            solid(b, [(x, y, z) for y in (-w - .07, -w + .1) for x, z in ring], CUBE, "stone_pale" if k % 2 == 0 else "stone")
    b.done(block=False); b = Build(name + "_rail"); posts = [-L / 2 + .3 + (L - .6) * i / 5 for i in range(6)]
    with b.at(*P(u, v), 0, T(deg)):
        for q in (-1, 1):
            y = q * (w - .11)
            for x0, x1 in zip(posts, posts[1:]):
                for i in range(3): p0, p1 = x0 + (x1 - x0) * i / 3, x0 + (x1 - x0) * (i + 1) / 3; piece(b, p0, p1, y - .07, y + .07, -.03, .34, "stone"); piece(b, p0, p1, y - .11, y + .11, .34, .42, "stone_pale")
            for x in posts:
                with b.at(x, y, zt(x) - .05): b.box(-.12, -.12, 0, .12, .12, .58, "stone_pale"); b.lathe([(.09, .58), (.14, .62), (.15, .70), (.11, .78), (.03, .82)], "stone_pale", 12)
            for e in (-1, 1):
                with b.at(e * (L / 2 + .06), y, zt(e * L / 2) + .22, 0, 1, math.pi / 2): b.lathe([(.02, -.10), (.27, -.10), (.31, -.06), (.31, .06), (.27, .10), (.02, .10)], "stone_pale", 22)
    s, d = math.radians(deg), w + .02; vines([(u + math.cos(s) * x + math.sin(s) * d, v + math.sin(s) * x - math.cos(s) * d, zt(x) + r.uniform(.05, .3)) for x in (-.42 * L, -.37 * L, -.31 * L, .27 * L, .33 * L, .40 * L)], .9, seed)
    return b.done()


def stone_bench(u, v, z, turn=0.0, L=1.5):
    """A slab on two blocks beside the road."""
    b = Build("stone_bench")
    with b.at(*P(u, v), z, T(turn)): b.box(-L / 2 + .12, -.17, -.2, -L / 2 + .42, .17, .34, "stone"); b.box(L / 2 - .42, -.17, -.2, L / 2 - .12, .17, .34, "stone"); b.box(-L / 2, -.25, .34, L / 2, .25, .47, "stone_pale")
    return b.done()


def bronze_ring(u, v, z, r=.75, turn=0.0, lean=.5, name="bronze_ring"):
    """Great door ring of the moon cave, broken: two thirds of it lean on a stone, the rest lies beside, a moon boss where they met."""
    b = Build(name)
    with b.at(*P(u, v), z, T(turn)):
        with b.at(0, 0, .06, 0, 1, math.pi / 2 - lean): b.tube([(math.cos(a) * r, math.sin(a) * r + r, .03 * math.sin(a * 9)) for a in (math.radians(-50 + 265 * k / 36) for k in range(37))], .085, "gilt", 10); [b.tube([(math.cos(a) * r * .985, math.sin(a) * r * .985 + r, -.10), (math.cos(a) * r * .985, math.sin(a) * r * .985 + r, .10)], .11, "bronze", 10) for a in (math.radians(q) for q in (-40, 30, 90, 150, 205))]
        b.tube([(r * 1.35 + math.cos(a) * r, -.5 + math.sin(a) * r, .09) for a in (math.radians(60 + 75 * k / 12) for k in range(13))], .085, "gilt", 10)
        with b.at(-.15, .62, .22): b.blob(.36, "stone", .8, .16, 2)
        with b.at(r * .3, -.62, .10, .3, 1, -.25): b.lathe([(.02, .10), (.20, .09), (.27, .04), (.28, -.04)], "bronze", 20); b.lathe([(.15, .10), (.15, .115), (.01, .12)], "pearl", 18)
    return b.done()


def brazier(u, v, z, s=1.0, turn=0.0, lit=True, tilt=0.0):
    """Three-legged bronze temple burner with upright handles."""
    b = Build("brazier")
    with b.at(*P(u, v), z, turn, s, tilt):
        b.lathe([(.30, .52), (.62, .60), (.78, .85), (.76, 1.12), (.84, 1.18), (.84, 1.27), (.72, 1.27), (.66, 1.06), (.10, 1.02)], "bronze", 24)
        for k in range(3):
            with b.at(rz=k * math.tau / 3): b.tube([(.50, 0, .74), (.66, 0, .45), (.60, 0, .16), (.68, 0, 0)], [.15, .12, .09, .12], "bronze", 8)
        for q in (-1, 1): b.tube([(q * .80, -.20, 1.2), (q * .86, -.20, 1.62), (q * .86, .20, 1.62), (q * .80, .20, 1.2)], .055, "bronze", 7)
        for k in range(12):
            with b.at(math.cos(k * math.tau / 12) * .78, math.sin(k * math.tau / 12) * .78, .98): b.blob(.055, "bronze", 1, 0, 1)
        if lit: flames(b, 0, 0, 1.08, 1.15, 3)
    return b.done()


def fallen_bell(u, v, z, turn=0.0, s=1.0, tilt=1.76):
    """Great bronze bell lying on its side, resting on rim and shoulder, the dark mouth facing turn + 90 degrees."""
    b = Build("bell")
    with b.at(*P(u, v), z, turn, s, tilt):
        n = [(.80, 0), (.84, .06), (.78, .16), (.70, .55), (.66, 1.0), (.60, 1.25), (.40, 1.42), (.10, 1.48)]; b.lathe(n, "bronze", 28); b.lathe([(.715, -.016), (.02, -.010)], "char", 28); b.tube([(math.cos(k * math.tau / 28) * .765, math.sin(k * math.tau / 28) * .765, -.01) for k in range(29)], .055, "bronze", 6, False)
        for zz in (.22, 1.08): b.tube([(math.cos(k * math.tau / 28) * (.80 - .15 * zz), math.sin(k * math.tau / 28) * (.80 - .15 * zz), zz) for k in range(29)], .028, "bronze", 5, False)
        b.tube([(-.24, 0, 1.42), (-.25, 0, 1.68), (-.12, 0, 1.86), (.12, 0, 1.86), (.25, 0, 1.68), (.24, 0, 1.42)], .085, "bronze", 8)
    return b.done()


def stone_pagoda(u, v, z, turn=0.0, tiers=4, s=1.0, tilt=0.0):
    """Small stepped stone pagoda beside the hall."""
    b = Build("pagoda")
    with b.at(*P(u, v), z, turn, s, tilt):
        b.box(-.62, -.62, -.2, .62, .62, .28, "stone_dark"); zz = .28
        for k in range(tiers):
            w = .46 - .065 * k; h = .52 - .05 * k; b.box(-w, -w, zz, w, w, zz + h, "stone_pale"); b.box(-w * .45, -w - .015, zz + h * .2, w * .45, -w + .01, zz + h * .8, "stone_dark"); b.box(w - .01, -w * .45, zz + h * .2, w + .015, w * .45, zz + h * .8, "stone_dark"); zz += h; e = w + .22
            b.add([(q * e, p * e, zz + .06) for q, p in ((-1, -1), (1, -1), (1, 1), (-1, 1))] + [(q * w * .8, p * w * .8, zz + .20) for q, p in ((-1, -1), (1, -1), (1, 1), (-1, 1))] + [(q * e * .92, p * e * .92, zz) for q, p in ((-1, -1), (1, -1), (1, 1), (-1, 1))], [(0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7), (4, 5, 6, 7), (8, 9, 1, 0), (9, 10, 2, 1), (10, 11, 3, 2), (11, 8, 0, 3), (11, 10, 9, 8)], "stone"); zz += .18
        b.lathe([(.12, zz), (.16, zz + .10), (.06, zz + .2), (.10, zz + .32), (.01, zz + .55)], "stone", 10)
    return b.done()


def portal(u, v, z, r, turn=0.0, hot=(1.0, .42, .10), deep=(.42, .015, .02), black=(.02, .002, .008), frame="char", seed=0, arms=3, glow=1.15, wide=1.0, name="portal", shards=30):
    """Gate torn in the air: a whirl of light held by a ring of splintered black stone. It faces the viewer at turn 0."""
    n, m = 120, 40; a, q = np.meshgrid(np.arange(n + 1) * math.tau / n, np.linspace(0, 1, m)); w = a * arms + 7.5 * np.log(q + .16) + 1.3 * fbm(np.cos(a) * q * 3, np.sin(a) * q * 3, seed=seed); k = .5 + .5 * np.sin(w); k = k * (.55 + .45 * vnoise(np.cos(a) * q * 7, np.sin(a) * q * 7, seed=seed + 2)); heat = smooth(.35, .95, k) * smooth(0, .35, q) * .8 + smooth(.80, .98, q) * .75
    C = mix(mix(np.array(black), np.array(deep), smooth(.08, .55, k + .5 * q)), np.array(hot), np.clip(heat, 0, 1)); dy = -.9 * r * (1 - q) ** 1.5 * -.5; X, Z = np.cos(a) * q * r * wide, np.sin(a) * q * r; M = Matrix.Translation((*P(u, v), z)) @ Matrix.Rotation(T(turn), 4, "Z"); V_ = np.stack([X, dy, Z], -1).reshape(-1, 3)
    place(name + "_light", data(name, V_, grid(n + 1, m), tinted("tinted_portal_" + name, .6, 0, glow, (.95, 1.05)), C.reshape(-1, 3)), M, block=False); rnd = random.Random(seed); b = Build(name)
    with b.at(*P(u, v), z, T(turn)):
        for i in range(shards):
            t = i * math.tau / shards + rnd.uniform(-.06, .06); R = r * rnd.uniform(1.0, 1.08); L = r * rnd.uniform(.22, .52) * (1.25 if i % 4 == 0 else 1); wd = r * rnd.uniform(.10, .19); tang = Vector((-math.sin(t) * wide, 0, math.cos(t))).normalized(); out = Vector((math.cos(t) * wide, 0, math.sin(t))).normalized(); base = Vector((math.cos(t) * R * wide, 0, math.sin(t) * R)); tip = base + out * L + tang * L * rnd.uniform(.05, .55); y0 = rnd.uniform(-.22, -.10)
            q0, q1, q2, q3 = base - tang * wd - out * .16 * r, base + tang * wd - out * .10 * r, base + Vector((0, y0 - .18, 0)), base + Vector((0, .35, 0)); b.add([q0, q1, q2, q3, tip], [(0, 2, 4), (2, 1, 4), (1, 3, 4), (3, 0, 4), (0, 1, 2), (1, 0, 3)], frame); 
    return b.done()


def dead_tree_mesh(h=6.0, seed=0, material="char"):
    """Burnt or winter-bare tree, forked again and again."""
    r = random.Random(seed); b = Build("dead_tree")
    def grow(p, d, L, w, k):
        pts = [p]
        for _ in range(4): d = (d + Vector((r.gauss(0, .22), r.gauss(0, .22), r.gauss(.05, .12)))).normalized(); pts.append(pts[-1] + d * L / 4)
        b.tube(pts, [w * (1 - .11 * i) for i in range(5)], material, max(4, 9 - k))
        if k < 4:
            for _ in range(3 if k else 4): a = r.uniform(0, 6.3); grow(pts[r.choice((2, 3, 4, 4))], (d + Vector((math.cos(a), math.sin(a), r.uniform(-.1, .5))) * .95).normalized(), L * r.uniform(.52, .74), w * .52, k + 1)
    grow(Vector((0, 0, -.2)), Vector((0, 0, 1)), h * .42, h * .045, 0); return stock(b.done())


def hall_ruin(x, y, w, d, base, h=4.0, rise=2.6, rz=0.0, keep=(-1, -.1), bays=5, rows=3, seed=0, name="ruin_hall"):
    """Burnt great hall: columns, tie beams, back wall and only the part of the roof between keep (fractions of w/2)."""
    podium(name, x, y, w + 2.6, d + 2.6, base, rz); e = d / 2 + 1.3; m = max(2, round(base / .17)); grand_stair(x + math.sin(rz) * e, y - math.cos(rz) * e, rz, 4.4, m - 1, base, base / m, .36, .5, seed, name + "_stair"); r = random.Random(seed); b = Build(name); X = [-w / 2 + w * i / bays for i in range(bays + 1)]; Yy = [-d / 2 + d * j / (rows - 1) for j in range(rows)]; up = {}
    with b.at(x, y, base, rz):
        for i, cx in enumerate(X):
            for j, cy in enumerate(Yy):
                under = keep[0] * w / 2 - .3 <= cx <= keep[1] * w / 2 + .3; q = h if under or r.random() < .42 else r.uniform(.5, 3.0); up[i, j] = q; b.tube([(cx, cy, 0), (cx, cy, q)], .17, "vermilion" if q == h else "char", 12); b.box(cx - .28, cy - .28, 0, cx + .28, cy + .28, .16, "stone_pale")
                if q < h: b.tube([(cx, cy, q - .5), (cx + .03, cy, q + .02), (cx + .06, cy, q + .3)], [.176, .15, .03], "char", 8)
        for (i, j), q in up.items():
            for o in ((i + 1, j), (i, j + 1)):
                if up.get(o, 0) == h == q: b.box(X[i] - .09, Yy[j] - .09, h - .5, X[o[0]] + .09, Yy[o[1]] + .09, h - .14, "vermilion")
                elif up.get(o, 0) > 0 and q == h and r.random() < .5: b.beam((X[i], Yy[j], h - .3), (X[o[0]], Yy[o[1]], .15), .18, .28, "char")
        rx0, rx1 = keep[0] * w / 2 - 1.3, keep[1] * w / 2 + .7; L = rx1 - rx0
        with b.at((rx0 + rx1) / 2, 0, h - .1):
            first = len(b.f); roof(b, L, d + 2.6, 0, rise, gable=1.3, lift=.5, tile="tile", ridge="tile_ridge"); decay(b, first, [], .20, 1.5, seed + 4); rafters(b, L - .5, d + 1.6, 0, rise - .1, .5, seed)
        with b.at((keep[1] + 1) * w / 4, 0, h - .1): rafters(b, (1 - keep[1]) * w / 2 - 1.2, d * .8, -.2, rise * .7, .7, seed + 1, "char", .62)
    return b.done()


def roof_wreck(x, y, z, w, d, rz, rx=.25, ry=.12, rise=1.1, seed=0, sink=.3):
    """A piece of roof lying where it fell."""
    b = Build("roof_wreck")
    with b.at(x, y, z - sink, rz, 1, rx, ry): first = len(b.f); roof(b, w, d, 0, rise, gable=0, lift=0, tile="tile", ridge="tile_ridge"); decay(b, first, [], .26, 1.1, seed); rafters(b, w - .3, d - .2, 0, rise - .05, .5, seed, "wood_dark", .1)
    return b.done()


# ---------------------------------------------------------------- herb garden
def herb_mesh(kind, seed=0):
    """One plant: rosette, spike (violet flowers), umbel (white heads), sorrel (red leaves), ginger (tall blades), creeper."""
    g = np.random.default_rng(seed); green = ((.07, .17, .04), (.11, .22, .055)); parts = []
    def ring(n, L, w, up, z0=.03, col=green, sd=0): a = np.arange(n) * 2.4 + g.uniform(0, 6); parts.append(leafage("herb", np.stack([0 * a, 0 * a, 0 * a + z0], 1), np.stack([np.cos(a), np.sin(a), up + .10 * np.arange(n)], 1), L * g.uniform(.75, 1.2, n), w, col, .3, seed + sd))
    def heads(n, h, spread_, m, size, col, tall=0.0):
        for k in range(n):
            a = k * 2.4 + g.uniform(-.4, .4); c = np.array((math.cos(a) * spread_ * g.uniform(.3, 1), math.sin(a) * spread_ * g.uniform(.3, 1), h * g.uniform(.8, 1.15))); s = np.linspace(.1, 1, 5)[:, None]; parts.append(leafage("herb", c * s * (1, 1, 1) - (0, 0, .05), np.tile((c[0], c[1], .6), (5, 1)), .16, .045, green, .1, seed + k)); d = g.normal(size=(m, 3)); d /= np.linalg.norm(d, axis=1, keepdims=True); d[:, 2] = np.abs(d[:, 2]) * .6 + .2; parts.append(leafage("herb", c + np.stack([g.normal(0, .035, m), g.normal(0, .035, m), g.uniform(-tall, .02, m)], 1), d, size, size * .55, col, 0, seed + 50 + k))
    if kind == "rosette": ring(15, .30, .13, .25)
    elif kind == "spike": ring(12, .26, .08, .35); heads(5, .62, .20, 26, .075, ((.30, .11, .42), (.42, .20, .55)), .30)
    elif kind == "umbel": ring(12, .30, .07, .5); heads(5, .66, .24, 24, .085, ((.62, .60, .50), (.70, .70, .62)))
    elif kind == "sorrel": ring(16, .32, .13, .45, col=((.26, .05, .04), (.16, .10, .04), (.34, .08, .05)))
    elif kind == "ginger": ring(16, .62, .085, 1.0, col=((.09, .20, .05), (.15, .27, .07)))
    else: ring(20, .26, .12, .08, col=((.05, .13, .045), (.08, .18, .05))); heads(3, .22, .24, 10, .07, ((.55, .38, .06), (.62, .45, .10)))
    return join_meshes("herb", parts)


class Herbs:
    def __init__(self): self.kinds = {k: [herb_mesh(k, i * 7) for i in range(3)] for k in ("rosette", "spike", "umbel", "sorrel", "ginger", "creeper")}; self.r = random.Random(5)

    def bed(self, u, v, L, W, deg, kind, h, gap=.42, trampled=None, edge=True, rise=.16):
        """Raised bed with a woven rim. trampled(u, v) is true where the plants are crushed."""
        a = math.radians(deg); c, s = math.cos(a), math.sin(a); at = lambda x, y: (u + c * x - s * y, v + s * x + c * y); nx, ny = max(4, int(L / .2)), max(4, int(W / .2)); X, Y = np.meshgrid(np.linspace(-L / 2, L / 2, nx), np.linspace(-W / 2, W / 2, ny)); U, V = u + c * X - s * Y, v + s * X + c * Y; rim_ = np.minimum(L / 2 - np.abs(X), W / 2 - np.abs(Y))
        Z = np.array([[h(uu, vv) for uu, vv in zip(ru, rv)] for ru, rv in zip(U, V)]) + rise * smooth(-.02, .22, rim_) * (.75 + .25 * np.cos(Y / gap * math.tau)) + .03 * vnoise(U * 3, V * 3, seed=1) - .04; wx, wy = P(U, V); n = vnoise(U * 2.4, V * 2.4, seed=5); C = np.array((.085, .055, .034)) * (1 + .35 * n[..., None]); place("bed", data("bed", np.stack([wx, wy, Z], -1).reshape(-1, 3), grid(nx, ny), tinted(), C.reshape(-1, 3)), block=False)
        for iy in range(max(1, int(W / gap))):
            for ix in range(int(L / (gap * .9))):
                x, y = -L / 2 + gap * .9 * (ix + .5) + self.r.uniform(-.05, .05), -W / 2 + W * (iy + .5) / max(1, int(W / gap)) + self.r.uniform(-.05, .05); uu, vv = at(x, y); z = h(uu, vv) + rise * .8; down = trampled and trampled(uu, vv)
                if self.r.random() < .06 or down and self.r.random() < .45: continue
                stand("shrub_herb", self.r.choice(self.kinds[kind]), uu, vv, z, self.r.uniform(0, 6), self.r.uniform(.75, 1.2) * (.8 if down else 1), False, (self.r.uniform(-1.3, 1.3), self.r.uniform(-1.3, 1.3)) if down else (0, 0))
        if edge:
            b = Build("bed_rim"); ring = [at(x, y) for x, y in ((-L / 2, -W / 2), (L / 2, -W / 2), (L / 2, W / 2), (-L / 2, W / 2), (-L / 2, -W / 2))]
            for i, (uu, vv) in enumerate(along(ring, .42)): z = h(uu, vv); b.tube([(*P(uu, vv), z - .1), (*P(uu, vv), z + self.r.uniform(.24, .34))], .026, "culm_old", 5)
            for p, q in zip(ring, ring[1:]):
                m = max(1, int(math.hypot(q[0] - p[0], q[1] - p[1]) / .8)); pts = [(p[0] + (q[0] - p[0]) * k / m, p[1] + (q[1] - p[1]) * k / m) for k in range(m + 1)]
                for dz in (.10, .20): b.tube([(*P(*o), h(*o) + dz) for o in pts], .022, "culm_old", 5)
            b.done()
            core = bpy.data.meshes.new("bed_core"); core.from_pydata([(*P(*at(x, y)), h(*at(x, y)) + .5) for x, y in ((-L / 2, -W / 2), (L / 2, -W / 2), (L / 2, W / 2), (-L / 2, W / 2))], [], [(0, 1, 2, 3)])
            place("bed_core", core, block=True)["ghost"] = True  # nobody walks through a bed: rails below the knee do not stop the walk grid


def hedge_fence(line, h, high=1.05, seed=0, gaps=(), name="fence"):
    """Crossed-bamboo garden fence that follows the ground; it stays open or lies broken around gaps (u, v, r)."""
    r = random.Random(seed + 3); b = Build(name); pts = along(line, .30); ok = lambda p: not any(math.hypot(p[0] - g[0], p[1] - g[1]) < g[2] for g in gaps)
    top = lambda p, z: (*P(*p), h(*p) + z)
    for i, p in enumerate(pts):
        if not ok(p):
            if r.random() < .5: a = r.uniform(0, 6.3); b.tube([top(p, .05), (*P(p[0] + math.cos(a) * .8, p[1] + math.sin(a) * .8), h(p[0] + math.cos(a) * .8, p[1] + math.sin(a) * .8) + r.uniform(.03, .3))], .022, "culm_old", 5)
            continue
        if i % 5 == 0: b.tube([top(p, -.15), top(p, high * r.uniform(1.05, 1.18))], .045, "culm_old", 7)
        for d in (-2, 2):
            if 0 <= i + d < len(pts) and ok(pts[i + d]): b.tube([top(p, .02), top(pts[i + d], high * r.uniform(.92, 1.04))], .017, "culm" if r.random() < .3 else "culm_old", 5)
        if i + 1 < len(pts) and ok(pts[i + 1]):
            for z in (.22, .78): b.tube([top(p, high * z), top(pts[i + 1], high * z)], .026, "culm_old", 5)
    return b.done()


def garden_gate(u, v, h, turn=0.0, w=2.2, sign=False):
    """Two posts and a small straw roof over a garden entrance."""
    b = Build("garden_gate"); z = h(u, v)
    with b.at(*P(u, v), z, T(turn)):
        for q in (-1, 1): b.tube([(q * w / 2, 0, -.3), (q * w / 2, 0, 2.5)], .10, "wood", 9)
        b.beam((-w / 2 - .3, 0, 2.3), (w / 2 + .3, 0, 2.3), .12, .16, "wood")
        with b.at(0, 0, 0): thatch(b, w + 1.3, 1.5, 2.42, .62, .16)
        if sign: b.box(-.42, -.12, 1.86, .42, -.05, 2.2, "wood_pale")
    return b.done()


def spring_basin(u, v, z, r=2.4, water_z=-.22, material="jade_glow", seed=0):
    """Octagonal spring basin: carved rim, clear shallow water over a glowing array."""
    b = Build("basin"); n = 8
    with b.at(*P(u, v), z, math.pi / 8):
        o = lambda q, zz: [(math.cos(k * math.tau / n) * q, math.sin(k * math.tau / n) * q, zz) for k in range(n)]; L = [(r * 1.34, -.5), (r * 1.34, .10), (r * 1.18, .12), (r * 1.18, .46), (r * 1.21, .48), (r * 1.21, .58), (r * 1.02, .58), (r * 1.02, -.7)]; vs = [p for q, zz in L for p in o(q, zz)]; b.add(vs, [(j * n + k, j * n + (k + 1) % n, (j + 1) * n + (k + 1) % n, (j + 1) * n + k) for j in range(len(L) - 1) for k in range(n)], "stone_pale")
        for k in range(n):
            a = k * math.tau / n
            with b.at(math.cos(a) * r * 1.12, math.sin(a) * r * 1.12, .58, a): b.box(-.17, -.17, 0, .17, .17, .22, "stone"); b.lathe([(.14, .22), (.17, .32), (.05, .44)], "stone_pale", 8)
    b.done(); m, rings = 64, 14; verts, cols = [(*P(u, v), z + water_z)], [(.10, .34, .30)]
    for j in range(1, rings + 1):
        for k in range(m): a = k * math.tau / m; q = r * 1.03 * j / rings; verts.append((*P(u + math.cos(a) * q, v + math.sin(a) * q), z + water_z)); cols.append(mix(np.array((.09, .32, .29)), np.array((.03, .16, .16)), .5 + .5 * float(vnoise(math.cos(a) * q * 1.2, math.sin(a) * q * 1.2, seed=2))) * (1.1 - .3 * j / rings))
    tri = [(0, k + 1, (k + 1) % m + 1, (k + 1) % m + 1) for k in range(m)]; quad = [(1 + (j - 1) * m + k, 1 + j * m + k, 1 + j * m + (k + 1) % m, 1 + (j - 1) * m + (k + 1) % m) for j in range(1, rings) for k in range(m)]; f = np.array(quad); place("water_basin", data("water_basin", verts, f, tinted("tinted_water", .09, .02, 0, (.92, 1.08)), np.array(cols)), block=False); t = np.array([(0, k + 1, (k + 1) % m + 1) for k in range(m)]); place("water_basin", data("water_basin", verts, t, tinted("tinted_water", .09, .02, 0, (.92, 1.08)), np.array(cols)), block=False)
    o = array(u, v, z + water_z - .045, r * .93, material, "stone", .2, seed, "water_array", base=False, trigrams=False); o["walk"] = False; return o


def bamboo_spout(u, v, h, turn=0.0, runs=((-3.4, 1.9), (-1.5, 1.25), (0, .95))):
    """Split-bamboo pipe on forked sticks pouring into a stone trough."""
    b = Build("spout"); z = h(u, v)
    with b.at(*P(u, v), z, T(turn)):
        for (y0, z0), (y1, z1) in zip(runs, runs[1:]): b.tube([(0, -y0, z0), (0, -y1 - .15, z1)], .075, "bamboo", 9)
        for y, zz in runs: b.tube([(-.22, -y, -.2), (.03, -y, zz + .06)], .035, "culm_old", 6); b.tube([(.22, -y, -.2), (-.03, -y, zz + .06)], .035, "culm_old", 6)
        with b.at(0, -.55): b.box(-.85, -.42, -.1, .85, -.28, .52, "stone"); b.box(-.85, .28, -.1, .85, .42, .52, "stone"); b.box(-.85, -.3, -.1, -.70, .3, .52, "stone"); b.box(.70, -.3, -.1, .85, .3, .52, "stone"); b.box(-.7, -.3, -.1, .7, .3, .1, "stone_dark")
        with b.at(.25, -.55, .53, .5): b.lathe([(.05, 0), (.13, .08), (.14, .12)], "culm_old", 10); b.tube([(.12, 0, .08), (.62, 0, .16)], .02, "culm_old", 5)
    b.done(); w = Build("water_trough")
    with w.at(*P(u, v), z, T(turn)): w.box(-.70, -.85, .2, .70, -.25, .43, "water"); w.tube([(0, -.10, .93), (0, -.34, .86), (0, -.46, .44)], [.028, .03, .045], "pearl", 6)
    return w.done(block=False)


def tea_rows(area, h, gap=1.6, seed=0, wide=.52, high=.72):
    """Clipped tea hedges following the slope inside area(U, V)."""
    r = np.random.default_rng(seed); pos, d = [], []
    for row in np.arange(-36, 36, gap):
        t = np.arange(-30, 30, .035); u, v = t, row + 1.0 * np.sin(t * .16 + .5) + .4 * np.sin(t * .43); n = len(t)
        for _ in range(13):
            a = r.uniform(0, math.pi, n); uu, vv = u + r.normal(0, .03, n), v + np.cos(a) * wide * r.uniform(.7, 1.05, n); k = area(uu, vv); uu, vv, a = uu[k], vv[k], a[k]
            if len(uu): X, Y = P(uu, vv); pos.append(np.stack([X, Y, h(uu, vv) + np.sin(a) * high * r.uniform(.75, 1.05, len(uu))], 1)); d.append(np.stack([r.uniform(-1, 1, len(uu)), r.uniform(-1, 1, len(uu)), r.uniform(.2, 1.2, len(uu))], 1))
    pos, d = np.concatenate(pos), np.concatenate(d); return place("shrub_tea", leafage("shrub_tea", pos, d, .20, .11, ((.045, .11, .03), (.07, .155, .04), (.12, .21, .055)), .1, seed), block=False)


def trellis(u, v, h, turn=0.0, L=4.0, W=2.0, seed=0):
    """Gourd arbour: poles, a lattice roof thick with vine, gourds hanging under it."""
    r = random.Random(seed); g = np.random.default_rng(seed); z = h(u, v); b = Build("trellis")
    with b.at(*P(u, v), z, T(turn)):
        for x in np.linspace(-L / 2, L / 2, 3):
            for y in (-W / 2, W / 2): b.tube([(x, y, -.2), (x, y, 2.05)], .05, "culm_old", 7)
        for y in np.linspace(-W / 2, W / 2, 5): b.tube([(-L / 2 - .2, y, 2.05), (L / 2 + .2, y, 2.05)], .03, "culm_old", 5)
        for x in np.linspace(-L / 2, L / 2, 9): b.tube([(x, -W / 2 - .2, 2.09), (x, W / 2 + .2, 2.09)], .026, "culm_old", 5)
        for _ in range(9):
            x, y, dr = r.uniform(-L / 2, L / 2), r.choice((-W / 2 - .05, r.uniform(-W / 2, W / 2))), r.uniform(.35, .75); b.tube([(x, y, 2.05), (x, y, 2.05 - dr)], .012, "leaf", 4)
            with b.at(x, y, 2.05 - dr): b.lathe([(.02, .02), (.07, -.04), (.055, -.12), (.12, -.24), (.09, -.36), (.01, -.39)], ("gold", "leaf_pale")[r.random() < .4], 10)
    b.done(); n = 900; x, y = g.uniform(-L / 2 - .3, L / 2 + .3, n), g.uniform(-W / 2 - .3, W / 2 + .3, n); hang = g.random(n) ** 5 * .8; ang = T(turn); X0, Y0 = P(u, v); pos = np.stack([X0 + x * math.cos(ang) - y * math.sin(ang), Y0 + x * math.sin(ang) + y * math.cos(ang), z + 2.12 + g.uniform(0, .16, n) - hang], 1); a = g.uniform(0, 6.3, n)
    return place("shrub_vine", leafage("shrub_vine", pos, np.stack([np.cos(a), np.sin(a), g.uniform(-.2, .5, n)], 1), .26, .21, ((.06, .15, .035), (.10, .21, .05), (.17, .26, .07)), .2, seed), block=False)


def earth_shrine(u, v, z, turn=0.0, s=1.0):
    """Knee-high house of the earth god at a wayside: open niche with a tablet, red cloth, incense bowl and two candles."""
    b = Build("shrine")
    with b.at(*P(u, v), z, T(turn), s):
        b.box(-.95, -.95, -.4, .95, .62, .20, "stone.block"); b.box(-.78, -.55, .20, .78, .50, .34, "stone_pale")
        for q in (-1, 1): x0, x1 = sorted((q * .46, q * .62)); b.box(x0, -.12, .34, x1, .42, 1.22, "plaster")
        b.box(-.62, .30, .34, .62, .42, 1.22, "plaster"); b.box(-.46, .22, .34, .46, .30, 1.10, "wood_dark"); b.box(-.62, -.14, 1.10, .62, -.02, 1.24, "wood_red"); b.box(-.17, .08, .34, .17, .16, .84, "wood_red"); b.box(-.10, .065, .42, .10, .08, .78, "gilt")
        b.box(-.44, -.10, .92, .44, -.07, 1.10, "cloth_red")
        with b.at(0, .14, 1.22, 0, .40): roof(b, 4.4, 3.0, 0, 1.25, .45, None, .34, .26)
        b.lathe([(.07, .34), (.15, .40), (.17, .50), (.13, .50), (.02, .46)], "bronze", 12); [b.tube([(x, -.02 + y, .46), (x * 1.3, -.02 + y, .72)], .010, "cloth_red", 4) for x, y in ((-.04, 0), (0, .03), (.04, 0))]
        for q in (-1, 1): b.tube([(q * .34, -.36, .34), (q * .34, -.36, .53)], .032, "cloth_red", 7); b.tube([(q * .34, -.36, .53), (q * .34, -.36, .62)], .028, "flame", 6)
        for x, y in ((-.17, -.70), (0, -.77), (.15, -.71)):
            with b.at(x, y, .20): b.lathe([(.02, 0), (.075, .04), (.08, .08), (.045, .13), (.01, .145)], "clay" if x else "cloth_red", 9)
    o = b.done(); a = math.radians(turn - 90); glow_light(u + math.cos(a) * .5 * s, v + math.sin(a) * .5 * s, z + .8 * s, 9, (1.0, .52, .18), .08); return o


def tray_rack(u, v, h, turn=0.0, seed=0, wide=3, tiers=2, heaps=("berry", "petal_gold", "herb_dry", "root_slice", "herb_violet", "leaf")):
    """Round woven trays of things drying, tilted to the light on a bamboo frame; every heap has its own colour and there is air between the trays."""
    b = Build("drying_rack"); r = random.Random(seed); heaps = heaps[seed % 3:] + heaps[:seed % 3]; tilt, half = .42, .52 * wide
    with b.at(*P(u, v), h(u, v), T(turn)):
        for px in (-half, half): b.tube([(px, -.62, -.1), (px, .74, 1.86)], .036, "bamboo", 7); b.tube([(px, .86, -.1), (px, .52, 1.62)], .034, "bamboo", 7)
        for k in range(tiers):
            y, z = -.20 + .60 * k, .50 + .84 * k
            for q in (-.30, .30): b.tube([(-half - .16, y + q * math.cos(tilt), z + q * math.sin(tilt) - .03), (half + .16, y + q * math.cos(tilt), z + q * math.sin(tilt) - .03)], .024, "bamboo", 6)
            for i in range(wide):
                m = heaps[(i + wide * k) % len(heaps)]
                with b.at(1.02 * (i - (wide - 1) / 2), y, z, r.uniform(-.2, .2), 1.0, tilt):
                    b.lathe([(.38, 0), (.43, .01), (.455, .085), (.425, .09), (.405, .035)], "straw", 22); b.lathe([(.37, .03), (.31, .062), (.17, .088), (.02, .098)], m, 16)
                    for _ in range(54):
                        a, d = r.uniform(0, math.tau), .36 * math.sqrt(r.random()); q = r.uniform(.022, .040)
                        with b.at(math.cos(a) * d, math.sin(a) * d, .095 - .055 * (d / .36) ** 2, r.uniform(0, 3)): b.box(-q, -q * .7, -.01, q, q * .7, q * .9, m)
    return b.done()


def rope_coil(b, r=.36, thick=.034, turns=5, tail=(.9, -.5), seed=0):
    """A mooring line laid down in a flat spiral, a few turns on top, its end trailing away."""
    q = random.Random(seed); n = turns * 14; flat = [(math.cos(i * math.tau / 14) * (r - (r - .09) * i / n), math.sin(i * math.tau / 14) * (r - (r - .09) * i / n), thick) for i in range(n + 1)]
    top = [(math.cos(i * math.tau / 14 + .4) * (r * .84 + .02 * math.sin(i * 1.7)), math.sin(i * math.tau / 14 + .4) * (r * .84 + .02 * math.cos(i * 1.3)), thick * 2.9) for i in range(27)]
    b.tube(flat, thick, "rope", 6); b.tube(top, thick, "rope", 6); x, y = r, 0.0; b.tube([(x, y, thick)] + [(x + tail[0] * k / 6, y + tail[1] * k / 6 + .10 * math.sin(k * 1.4), thick) for k in range(1, 7)], thick * .95, "rope", 6)


def draw_well(u, v, z, turn=0.0, s=1.0):
    """Village well: a round stone curb on a paved apron, windlass on two posts, bucket on its rope."""
    b = Build("well"); r = random.Random(5)
    with b.at(*P(u, v), z, T(turn), s):
        for k in range(8):
            a = [math.radians(45 * k + q) for q in (1.5, 43.5)]; ro = [1.62 + r.uniform(-.06, .08) for _ in a]; b.prism([(math.cos(a[0]) * .5, math.sin(a[0]) * .5), (math.cos(a[0]) * ro[0], math.sin(a[0]) * ro[0]), (math.cos(a[1]) * ro[1], math.sin(a[1]) * ro[1]), (math.cos(a[1]) * .5, math.sin(a[1]) * .5)], -.4, .09 + r.uniform(-.015, .02), "stone_pale" if k % 3 else "stone")
        b.lathe([(.92, .02), (.92, .14), (.84, .18), (.82, .60), (.90, .64), (.90, .76), (.86, .80), (.62, .80), (.58, .76), (.57, .36)], "stone_pale", 30)  # one ring of stone, worn round by the ropes
        for k in range(10): a = math.tau * (k + .5) / 10; b.tube([(math.cos(a) * .825, math.sin(a) * .825, .19), (math.cos(a) * .815, math.sin(a) * .815, .60)], .035, "stone", 6)
        b.lathe([(.565, .36), (.565, .38)], "char", 26); b.lathe([(.30, .385), (.30, .388)], "water", 18)
        for q in (-1, 1): b.tube([(q * 1.02, 0, -.3), (q * 1.02, 0, 1.52)], .075, "wood", 8); [b.tube([(q * 1.02, 0, 1.48), (q * 1.02, y, 1.78)], .045, "wood", 7) for y in (-.13, .13)]
        b.tube([(-1.24, 0, 1.58), (1.30, 0, 1.58)], .045, "wood_pale", 8); b.tube([(-.36, 0, 1.58), (.36, 0, 1.58)], .15, "wood_pale", 12); b.tube([(1.30, 0, 1.60), (1.30, .02, 1.26), (1.52, .02, 1.26)], .035, "wood", 7)
        for k in range(6): x = -.16 + k * .06; b.tube([(x, math.cos(a) * .165, 1.58 + math.sin(a) * .165) for a in (i * math.tau / 12 for i in range(13))], .022, "rope", 5)
        b.tube([(.16, -.165, 1.58), (.16, -.165, 1.16)], .018, "rope", 5)
        for x, y, zz in ((.16, -.165, .80), (-1.18, -.86, .09)):
            with b.at(x, y, zz): b.lathe([(.12, 0), (.165, .24), (.14, .24), (.11, .06)], "wood_pale", 12); b.lathe([(.150, .15), (.166, .15), (.170, .19), (.155, .19)], "rope", 12); b.tube([(-.155, 0, .23), (-.09, 0, .36), (.09, 0, .36), (.155, 0, .23)], .012, "rope", 5)
    return b.done()


def camp(u, v, z, logs=True, power=70):
    """The kit's campfire with taller flames and its own light, so the painter keeps it."""
    x, y = P(u, v); campfire(x, y, z, logs); b = Build("campfire_flames"); n = len(kit.LAMPS); flames(b, x, y, z + .12, 1.25, 5); del kit.LAMPS[n:]; b.done(block=False); glow_light(u, v - .2, z + 1.1, power, (1.0, .46, .14), .3)


# ---------------------------------------------------------------- a wood in the rain
PALETTE.update({"stone_wet": ((.205, .220, .222), .24), "stone_wet_dark": ((.150, .160, .160), .26), "stone_wet_warm": ((.225, .215, .195), .28), "print": ((.036, .026, .018), .85), "culm_far": ((.022, .036, .022), .7), "shoot": ((.21, .125, .068), .6), "shoot_tip": ((.16, .24, .065), .6), "bark_old": ((.105, .085, .068), .85), "sack": ((.31, .205, .105), .92), "grain": ((.55, .42, .20), .95)})


def mist(start, full, ground, most=.7, colour=(.50, .64, .65), power=.55, banks=.5, left=None, clear=(), seed=0):
    """Haze worked into every material made so far: none before v = start, the most beyond v = full, and low banks of it drifting along the ground, whose height is given as (v, z) points; thinner left of left = (u0, u1, part) and round every clear = (u, v, r0, r1, part). Height, ids and walk grid never see it."""
    g = bpy.data.node_groups.new("mist", "ShaderNodeTree"); g.interface.new_socket("Fac", in_out="OUTPUT", socket_type="NodeSocketFloat")
    def node(kind, *values, **props):
        n = g.nodes.new("ShaderNode" + kind)
        for k, x in props.items(): setattr(n, k, x)
        for i, x in enumerate(values):
            if isinstance(x, bpy.types.NodeSocket): g.links.new(x, n.inputs[i])
            else: n.inputs[i].default_value = x
        return n.outputs
    calc = lambda op, a, b=0.0: node("Math", a, b, operation=op)[0]; ramp = lambda x, a, b, lo=0.0, hi=1.0, how="SMOOTHSTEP": node("MapRange", x, a, b, lo, hi, interpolation_type=how)[0]
    spot = node("NewGeometry")["Position"]; along_ = lambda d: node("VectorMath", spot, d, operation="DOT_PRODUCT")["Value"]; u, v, z = along_((S2, S2, 0)), along_((-S2, S2, 0)), along_((0, 0, 1))
    def cloud(scale, stretch, k):
        n = g.nodes.new("ShaderNodeTexNoise"); n.inputs["Scale"].default_value, n.inputs["Detail"].default_value = scale, 3; g.links.new(node("CombineXYZ", calc("MULTIPLY", u, stretch), v, calc("ADD", z, k))[0], n.inputs["Vector"]); return n.outputs[0]
    far = ramp(calc("ADD", v, calc("MULTIPLY", calc("SUBTRACT", cloud(.16, .6, float(seed)), .5), 9.0)), start, full, 0.0, most); level = calc("ADD", ground[0][1], 0.0)
    for (v0, z0), (v1, z1) in zip(ground, ground[1:]): level = calc("ADD", level, ramp(v, v0, v1, 0.0, z1 - z0, "LINEAR"))
    low = calc("MULTIPLY", ramp(calc("SUBTRACT", z, level), .2, 3.2, banks, 0.0), calc("MULTIPLY", ramp(cloud(.22, .45, seed + 40.0), .46, .64), ramp(v, start - 6.0, start)))
    fac = calc("SUBTRACT", 1.0, calc("MULTIPLY", calc("SUBTRACT", 1.0, far), calc("SUBTRACT", 1.0, low)))
    if left: fac = calc("MULTIPLY", fac, ramp(u, left[0], left[1], left[2], 1.0))
    for cu, cv, r0, r1, part in clear: du, dv = calc("SUBTRACT", u, cu), calc("SUBTRACT", v, cv); fac = calc("MULTIPLY", fac, ramp(calc("SQRT", calc("ADD", calc("MULTIPLY", du, du), calc("MULTIPLY", dv, dv))), r0, r1, part, 1.0))
    g.links.new(fac, g.nodes.new("NodeGroupOutput").inputs[0])
    for m in list(bpy.data.materials):
        nt = m.node_tree; out = next((n for n in nt.nodes if n.type == "OUTPUT_MATERIAL"), None) if nt else None
        if not out or not out.inputs[0].links: continue
        lit = any(n.type == "EMISSION" or n.type == "BSDF_PRINCIPLED" and n.inputs["Emission Strength"].default_value > 0 for n in nt.nodes); src = out.inputs[0].links[0].from_socket; f, e, x = (nt.nodes.new("ShaderNode" + k) for k in ("Group", "Emission", "MixShader")); f.node_tree = g; e.inputs[0].default_value, e.inputs[1].default_value = (*colour, 1), power
        nt.links.new(f.outputs[0], x.inputs[0]); nt.links.new(src, x.inputs[1]); nt.links.new(e.outputs[0], x.inputs[2]); nt.links.new(x.outputs[0], out.inputs[0])
        if not lit: m.cycles.emission_sampling = "NONE"  # pale, but no lamp


def soak(mask, dry=.95, wet=.22, name="land"):
    """Let the ground shine where mask(U, V) is 1: trodden mud in the rain."""
    for o in bpy.context.scene.objects:
        if o.name.split(".")[0] not in (name, name + "_wild"): continue
        me = o.data; co = np.empty(len(me.vertices) * 3, np.float32); me.vertices.foreach_get("co", co); x, y = co[::3].astype(float), co[1::3].astype(float); a = me.attributes.new("wet", "FLOAT", "POINT"); a.data.foreach_set("value", np.clip(mask((x + y) * S2, (y - x) * S2), 0, 1).astype(np.float32))
    nt = bpy.data.materials[name].node_tree; a, r = nt.nodes.new("ShaderNodeAttribute"), nt.nodes.new("ShaderNodeMapRange"); a.attribute_name = "wet"; r.inputs[3].default_value, r.inputs[4].default_value = dry, wet; nt.links.new(a.outputs["Fac"], r.inputs[0]); nt.links.new(r.outputs[0], next(n for n in nt.nodes if n.type == "BSDF_PRINCIPLED").inputs["Roughness"])


def rain_rings(items, name="water_rings", colour=(.46, .60, .63)):
    """Rings of single drops on still water, (u, v, z, radius) each, all in one object."""
    vs, fs, cs, n = [], [], [], 22
    for i, (u, v, z, r) in enumerate(items):
        for k, w in ((1.0, .034), (.45, .030))[:1 + i % 2]:
            o = len(vs); [vs.append((*P(u + math.cos(j * math.tau / n) * (r * k + s * w / 2), v + math.sin(j * math.tau / n) * (r * k + s * w / 2)), z + .012)) for j in range(n) for s in (-1, 1)]; cs += [np.array(colour) * (.75 + .25 * k)] * (2 * n)
            fs += [(o + 2 * j, o + 2 * j + 1, o + 2 * ((j + 1) % n) + 1, o + 2 * ((j + 1) % n)) for j in range(n)]
    return place(name, data(name, vs, fs, tinted("tinted_fall", .3, .1, .12, (.9, 1.1)), np.array(cs)), block=False)


def sasa_mesh(seed=0, s=.62, colours=((.045, .110, .038), (.075, .160, .048), (.120, .215, .065))):
    """Knee-high bamboo of the undergrowth: fans of long broad leaves on thin stems."""
    r = np.random.default_rng(seed); pos, dirs, ln = [], [], []
    for k in range(10):
        a, d = k * 2.4 + r.uniform(-.4, .4), .34 * s * math.sqrt((k + .5) / 10); top = np.array((math.cos(a) * d * 1.9, math.sin(a) * d * 1.9, s * r.uniform(.55, 1.05)))
        for q in range(7): aa = a + r.uniform(-1.9, 1.9); pos.append(top + r.normal(0, .035, 3) - (0, 0, .10 * q * s)); dirs.append((math.cos(aa), math.sin(aa), r.uniform(-.25, .55))); ln.append(s * r.uniform(.55, .95))
    ln = np.array(ln); return leafage("shrub_sasa", np.array(pos), np.array(dirs), ln, ln * .24, colours, .38, seed)


def shoot_mesh(seed=0, h=.75):
    """Bamboo shoot: a brown cone in overlapping sheaths, green at the tips."""
    b = Build("shoot"); r = random.Random(seed); w = h * .19; rad = lambda t: w * (1 - t ** 1.7) + .008
    b.lathe([(rad(k / 7) * (1.06 if k % 2 else .96), h * k / 7 - .05 * (k == 0)) for k in range(8)], "shoot", 10)
    for k in range(9):
        a, t = k * 2.4 + r.uniform(-.2, .2), .05 + .085 * k; q = rad(t) + .008; p = lambda da, tt, out: (math.cos(a + da) * (rad(tt) + out), math.sin(a + da) * (rad(tt) + out), h * tt)
        vs = [p(-.9, t, .006), p(.9, t, .006), p(.55, t + .17, .012), p(0, min(1.02, t + .36), .030 + .02 * r.random()), p(-.55, t + .17, .012)]; b.add(vs, [(0, 1, 2, 4), (4, 2, 3), (4, 2, 1, 0), (3, 2, 4)], "shoot" if k % 3 else "shoot_tip")
    return stock(b.done())


def lily_mesh(seed=0, n=5, h=.50):
    """Red spider lilies: bare stems, each with a wheel of thin curled petals."""
    r = np.random.default_rng(seed); b = Build("lily"); pos, dirs = [], []
    for k in range(n):
        x, y, z = *r.normal(0, .17, 2), h * r.uniform(.72, 1.15); b.tube([(x * .7, y * .7, -.03), (x, y, z)], .014, "frond", 4)
        for q in range(16): a = q * math.tau / 16 + r.uniform(-.15, .15); pos.append((x, y, z)); dirs.append((math.cos(a), math.sin(a), 1.1 if q % 2 else .5))
    return join_meshes("lily", [stock(b.done()), leafage("lily", np.array(pos), np.array(dirs), .21, .042, ((.62, .018, .030), (.80, .055, .045), (.46, .010, .045)), .75, seed)])


def streamer(b, x, y, z, L, w=.07, material="cloth_red", turn=0.0, seed=0):
    """A strip of cloth hanging from a point, a little curled."""
    n = 5; c, s = math.cos(turn), math.sin(turn); vs = []
    for k in range(n + 1): t = k / n; o = .07 * math.sin(t * 4 + seed) * t; ww = w * (1 - .25 * t); vs += [(x + c * q * ww / 2 - s * o, y + s * q * ww / 2 + c * o, z - L * t) for q in (-1, 1)]
    fs = [(2 * k, 2 * k + 1, 2 * k + 3, 2 * k + 2) for k in range(n)]; b.add(vs, fs + [f[::-1] for f in fs], material, True)


def old_tree(u, v, z, h=5.4, crown=2.4, seed=0, low=((.024, .066, .032), (.042, .100, .042)), high=((.095, .190, .062), (.150, .255, .080)), ribbons=True):
    """The old camphor of a wayside shrine: thick twisted trunk on spread roots, broad crown, red wish ribbons round it and from its boughs."""
    b = Build("tree"); r = random.Random(seed); g = np.random.default_rng(seed); x0, y0 = P(u, v); leaves = [[], []]
    with b.at(x0, y0, z):
        spine = [(0, 0, -.25), (.06, .02, .45), (.20, .06, 1.0), (.10, .18, 1.75), (.30, .14, 2.5), (.22, .20, .52 * h)]; b.tube(spine, [.70, .52, .44, .41, .36, .30], "bark_old", 16)
        for k in range(8): a, L = k * .785 + r.uniform(-.2, .2), r.uniform(.9, 1.6); b.tube([(math.cos(a) * .28, math.sin(a) * .28, .52), (math.cos(a) * .60, math.sin(a) * .60, .17), (math.cos(a + .2) * L, math.sin(a + .2) * L, -.10)], [.20, .13, .05], "bark_old", 8)
        for k in range(10):
            a, q = k * 2.4 + r.uniform(-.3, .3), r.uniform(.5, 1.0); e = Vector((math.cos(a) * crown * q, math.sin(a) * crown * q, h * r.uniform(.68, .88))); s = Vector(spine[-1 if k % 3 else -2]); m = s.lerp(e, .5) + Vector((r.uniform(-.2, .2), r.uniform(-.2, .2), .22 if k % 2 else -.12)); b.tube([s, m, e], [.19, .11, .045], "bark_old", 8)
            for j in range(3):
                c = np.array(m.lerp(e, .62 + .30 * j)) + g.normal(0, (.30, .30, .10)) + (0, 0, .15 * j); p = c + g.normal(0, (.36, .36, .105), (150, 3)); up = p[:, 2] > c[2] + .03; leaves[0].append(p[~up]); leaves[1].append(p[up])
            if ribbons and k % 2 == 0:
                for j in range(3): p = m.lerp(e, .15 + .32 * j); streamer(b, p.x, p.y, p.z - .05, r.uniform(.55, .95), .085, "cloth_red", r.uniform(0, 3), k + j)
        if ribbons:
            with b.at(.17, .10): b.lathe([(.445, 1.12), (.450, 1.30)], "cloth_red", 18); [streamer(b, math.cos(a) * .46, math.sin(a) * .46, 1.18, r.uniform(.35, .7), .08, "cloth_red", a + math.pi / 2, i) for i, a in enumerate(np.arange(-2.7, 1.4, .42))]
    b.done()
    for part, colours in zip(leaves, (low, high)):
        p = np.concatenate(part) + (x0, y0, z); d = g.normal(0, 1, p.shape); d[:, 2] = g.uniform(-.7, .4, len(p)); place("tree_leaves", leafage("tree_leaves", p, d, g.uniform(.20, .32, len(p)), .15, colours, .2, seed), block=False)


def stall_cloth(x, y, rz=0.0, z=0.0, material="cloth_blue", seed=0):
    """A heavy cotton sheet thrown over the kit's stall: it sags between the posts, falls in folds and hangs over the front in a wavy hem."""
    b = Build("stall_cloth"); n, m = 56, 34
    def at(i, j):
        s, t = i / n, j / m; px = -2.16 + 4.32 * s; fold = .045 * math.sin(s * 34 + 1.7 * math.sin(t * 3 + seed)) + .03 * math.sin(s * 71 + t * 2)
        if t < .22:  # the part that hangs down in front
            k = 1 - t / .22; return (px, -1.20 - .05 * math.sin(k * 2.2) - fold * k * 1.3, 2.22 - .20 * math.sin(math.pi * s) - k * (.46 + .06 * math.sin(s * 34 + 1.7 * math.sin(seed))) + .02)
        w = (t - .22) / .78; belly = math.sin(math.pi * s) * (.26 * math.sin(math.pi * min(1, w * 1.05)) + .20 * (1 - w) + .10); return (px + .02 * math.sin(w * 9), -1.20 + 2.80 * w, 2.24 + .64 * w - belly + fold * (.35 + .65 * math.sin(math.pi * w)) + .07)
    vs = [at(i, j) for j in range(m + 1) for i in range(n + 1)]; fs = [(j * (n + 1) + i, j * (n + 1) + i + 1, (j + 1) * (n + 1) + i + 1, (j + 1) * (n + 1) + i) for j in range(m) for i in range(n)]
    with b.at(x, y, z, rz):
        b.add(vs, fs + [f[::-1] for f in fs], material, True)
        for i, j in ((3, 9), (n - 3, 9), (3, m - 2), (n - 3, m - 2)): p = vs[j * (n + 1) + i]; b.tube([(p[0], p[1], p[2] + .03), (p[0] + .02, p[1] - .02, p[2] - .20)], .045, "rope", 6)
        b.tube([(vs[i][0], vs[i][1], vs[i][2]) for i in range(0, n + 1, 2)], .022, "cloth_pale", 5)
    return b.done()


def sack(b, a=.40, c=.27, h=.19, material="sack"):
    """Full hemp sack lying on its side, tied at one end; the origin is the middle of its underside."""
    n, m = 20, 11; p = lambda x, e: math.copysign(abs(x) ** e, x); v = []
    for j in range(m):
        f = -math.pi / 2 + math.pi * j / (m - 1)
        for i in range(n): t = math.tau * i / n; x = a * p(math.cos(f), .62) * p(math.cos(t), .72); k = 1 - .30 * smooth(.45, 1.0, x / a); v.append((x, c * p(math.cos(f), .62) * p(math.sin(t), .72) * k * (1 + (.04 + .10 * smooth(.35, .95, x / a)) * math.sin(9 * t + f)), h + (h * p(math.sin(f), .72) - .03 * math.cos(2.2 * x / a)) * k))
    b.add(v, [(j * n + i, j * n + (i + 1) % n, (j + 1) * n + (i + 1) % n, (j + 1) * n + i) for j in range(m - 1) for i in range(n)], material, True)
    b.tube([(a * .90, 0, h), (a * 1.05, 0, h), (a * 1.30, 0, h + .04)], [.11, .045, .125], material, 9); b.tube([(a * 1.00, 0, h), (a * 1.09, 0, h)], .062, "rope", 9)


def freight(x, y, z=0.0, turn=0.0):
    """Crates and two tied sacks waiting to be loaded."""
    b = Build("cargo")
    with b.at(x, y, z, turn):
        for u, v, e, s, a in ((0, 0, 0, .74, .10), (.86, .05, 0, .66, -.18), (.04, .86, 0, .70, .22), (.42, .40, .58, .56, .42)): crate(b, u, v, e, s, a)
        with b.at(1.75, .08, 0, .5): sack(b, .48, .32, .22)
        with b.at(1.66, .92, 0, -.35): sack(b, .46, .31, .21)
    return b.done()


def sack_cart(x, y, z=0.0, turn=0.0):
    """Two-wheeled hand cart with full hemp sacks."""
    b = Build("cart")
    with b.at(x, y, z, turn):
        for s in (-1, 1): wheel(b, 0, s * .62, .5); b.beam((-1.0, s * .42, .62), (2.0, s * .42, .52), .07, .09, "wood"); b.box(-1.0, s * .5 - .03, .66, 1.0, s * .5 + .03, .92, "wood_pale.plank")
        b.box(-1.0, -.5, .62, 1.0, .5, .68, "wood_pale.plank"); b.box(-1.03, -.5, .66, -.97, .5, .92, "wood_pale"); b.tube([(1.7, .42, .55), (1.7, .42, 0)], .035, "wood", 5)
        for u, v, e, a in ((-.66, 0, .68, -1.52), (-.06, .02, .68, -1.66), (.56, 0, .68, -1.50), (-.36, .02, 1.02, -1.42), (.26, -.02, 1.02, -1.72)):
            with b.at(u, v, e, a): sack(b, .43, .29, .19)
    return b.done()


def broken_cart(u, v, z, turn=0.0, seed=0):
    """A porter's cart that lost a wheel: the bed lies tipped on its axle, sacks and jars have slid into the mud."""
    b = Build("cart"); r = random.Random(seed)
    with on_ground(b, u, v, z, T(turn)):
        with b.at(0, 0, -.217, 0, 1.0, .357):
            wheel(b, -.1, .64, .52); b.tube([(-.1, -.80, .52), (-.1, .74, .52)], .05, "wood_dark", 8); b.beam((-1.15, .42, .64), (2.0, .42, .50), .08, .10, "wood"); b.beam((-1.15, -.42, .64), (1.05, -.42, .56), .08, .10, "wood")
            for k in range(6):
                if k != 1: y = -.47 + k * .188; b.box(-1.1 + r.uniform(0, .06), y - .085, .69, 1.0 - r.uniform(0, .12), y + .085, .73, "wood_pale")
            b.box(-1.1, .49, .72, 1.0, .53, 1.06, "wood_pale.plank"); b.box(-1.14, -.50, .72, -1.09, .53, 1.06, "wood_pale"); b.box(-1.1, -.53, .72, -.35, -.49, 1.02, "wood_pale.plank")
            for x, y, q in ((-.62, .12, .34), (.02, .18, .33), (.55, .20, .30)):
                with b.at(x, y - .02, .73, -math.pi / 2 + r.uniform(-.15, .15)): sack(b, q * 1.12, q * .80, q * .56)
        b.beam((1.25, -.72, .06), (2.35, -.50, .08), .08, .10, "wood")
        with b.at(1.55, -1.45, .10, .3, 1.0, -math.pi / 2 + .14): wheel(b, 0, 0, 0, .52)
        for x, y, q, a in ((-.62, -1.10, .36, -.5), (.24, -1.24, .35, .45)):
            with b.at(x, y, 0, a): sack(b, q * 1.15, q * .80, q * .52)
        with b.at(.80, -1.05): b.lathe([(.52, .0), (.36, .06), (.14, .13), (.02, .15)], "grain", 14)
        jar(b, -1.45, -.75, 0, .27, .62)
        with b.at(-1.15, -1.45, .24, 2.2, 1.0, 1.5): jar(b, 0, 0, -.3, .24, .56, False)
    return b.done()


def wine_flag(u, v, z, h=4.2, turn=0.0, seed=0):
    """Tall pole with the cloth that tells travellers there is an inn."""
    b = Build("wine_flag")
    with on_ground(b, u, v, z, T(turn)):
        b.tube([(0, 0, -.2), (0, 0, h)], .055, "wood", 8); b.tube([(-.12, 0, h - .22), (1.0, 0, h - .22)], .032, "wood", 6); b.lathe([(.02, h), (.08, h + .07), (.02, h + .16)], "gilt", 8); n, m = 7, 10
        vs = [(.14 + .76 * i / n, .09 * math.sin(i * 1.0 + j * .5 + seed) * (.25 + j / m), h - .26 - 1.75 * j / m - (.20 * abs(i / n - .5) * 2 if j == m else 0)) for j in range(m + 1) for i in range(n + 1)]; fs = [(j * (n + 1) + i, j * (n + 1) + i + 1, (j + 1) * (n + 1) + i + 1, (j + 1) * (n + 1) + i) for j in range(m) for i in range(n)]
        for band, material in ((lambda j: 1 <= j < m - 1, "cloth_red"), (lambda j: not 1 <= j < m - 1, "cloth_pale")): part = [f for f in fs if band(f[0] // (n + 1))]; b.add(vs, part + [f[::-1] for f in part], material, True)
    return b.done()


def offerings(u, v, h, turn=0.0):
    """What travellers leave before a shrine: a stone slab with a sand bowl of burning joss sticks, candles, fruit and wine."""
    b = Build("offerings"); z = h(u, v)
    with on_ground(b, u, v, z, T(turn)):
        b.box(-.80, -.30, -.1, .80, .30, .30, "stone.block"); b.box(-.86, -.35, .30, .86, .35, .38, "stone_pale"); b.lathe([(.10, .38), (.20, .43), (.23, .56), (.19, .56), (.02, .52)], "bronze", 14)
        for k in range(7): a = k * .9; x, y = math.cos(a) * .09, math.sin(a) * .09; b.tube([(x, y, .52), (x * 1.7, y * 1.7, .90)], .010, "wood_dark", 4); b.tube([(x * 1.7, y * 1.7, .88), (x * 1.75, y * 1.75, .93)], .018, "ember_glow", 5)
        for x in (-.70, -.54, .54, .70): b.tube([(x, -.18, .38), (x, -.18, .55)], .035, "cloth_red", 7); b.tube([(x, -.18, .55), (x, -.18, .66)], .030, "flame", 6)
        for q, m in ((-.42, "petal_gold"), (.42, "berry")):
            with b.at(q, .06, .38): b.lathe([(.08, 0), (.19, .05), (.20, .07)], "clay", 14)
            for i in range(5):
                with b.at(q + .10 * math.cos(i * 1.57) * (i < 4), .06 + .10 * math.sin(i * 1.57) * (i < 4), .45 + .09 * (i == 4)): b.blob(.075, m, .9, .1, 1)
    o = b.done(); glow_light(u, v - .5, z + .9, 26, (1.0, .50, .17), .10); return o


# ---------------------------------------------------------------- harbour
def pier(line, z=0.0, width=2.2, seed=0, sea=-1.2, rails=0, name="pier", bed=2.2, under=lambda u, v: False):
    """Plank pier along world points: cross planks of uneven length, stringers, driven piles with ropes; piles end below the planks where under(u, v), a deck lies over them."""
    r = random.Random(seed); d = Build(name + "_deck"); b = Build(name)
    for (x0, y0), (x1, y1) in zip(line, line[1:]):
        L, a = math.hypot(x1 - x0, y1 - y0), math.atan2(y1 - y0, x1 - x0); n = int(L / .27)
        with d.at(x0, y0, 0, a):
            for i in range(n + 1): px = L * i / n; q = r.uniform(-.018, .018); d.box(px - .125, -width / 2 - r.uniform(-.06, .12), z - .07 + q, px + .125, width / 2 + r.uniform(-.06, .12), z + q, "wood_grey" if r.random() < .72 else "wood_pale")
            d.box(0, -width / 2 + .1, z - .22, L, width / 2 - .1, z - .075, "wood_dark")
        with b.at(x0, y0, 0, a):
            m = max(1, round(L / 2.3))
            for i in range(m + 1):
                for q in (-1, 1):
                    px, py = L * i / m, q * (width / 2 + .06); top = z + (r.uniform(.25, .75) if r.random() < .6 else .02); wx, wy = x0 + px * math.cos(a) - py * math.sin(a), y0 + px * math.sin(a) + py * math.cos(a); top = z - .10 if under((wx + wy) * S2, (wy - wx) * S2) else top; b.tube([(px + r.uniform(-.05, .05), py + q * .10, sea - bed), (px, py, top)], .115, "wood_grey", 9); b.tube([(px, py, sea - .5), (px, py + q * .02, sea + .22)], .128, "moss", 9, False)
                    if top > z + .3 and r.random() < .55: b.tube([(px + .14 * math.cos(k * .8), py + .14 * math.sin(k * .8), z + .20 + .012 * k) for k in range(18)], .024, "rope", 4, False)
                b.beam((L * i / m, -width / 2 - .1, z - .3), (L * i / m, width / 2 + .1, z - .3), .12, .16, "wood_dark")
    d.done(walk=True, block=False); return b.done(block=False)


def stilt_house(name, x, y, w, d, rz, floor=.45, sea=-1.2, h=2.4, rise=1.7, deck=1.5, lit=True, roof_kind="thatch", walk=False):
    """Fisher's house on piles over the water, plank walls, a deck with a rail along its front."""
    r = random.Random(int(x * 7 + y)); b = Build(name); f = Build(name + "_deck")
    with f.at(x, y, 0, rz):
        n = int((w + .6) / .28); [f.box(-w / 2 - .3 + i * .28, -d / 2 - deck, floor - .07 + r.uniform(-.012, .012), -w / 2 - .3 + (i + .94) * .28, -d / 2 + .05, floor + r.uniform(-.012, .012), "wood_grey") for i in range(n)]
    f.done(walk=walk, block=False)
    with b.at(x, y, 0, rz):
        b.box(-w / 2, -d / 2, floor - .16, w / 2, d / 2, floor, "wood_dark")
        for px in np.linspace(-w / 2, w / 2, max(3, round(w / 2) + 1)):
            for py in (-d / 2 - deck + .1, -d / 2, 0, d / 2): b.tube([(px, py, sea - 2), (px, py, floor - .05)], .12, "wood_grey", 8); b.tube([(px, py, sea - .5), (px, py, sea + .25)], .134, "moss", 8, False)
        for py in (-d / 2 - deck + .1, -d / 2, d / 2): b.beam((-w / 2 - .2, py, floor - .26), (w / 2 + .2, py, floor - .26), .12, .18, "wood_dark")
        b.box(-w / 2, -d / 2, floor, w / 2, d / 2, floor + h, "wood.plank")
        for px in np.linspace(-w / 2, w / 2, max(3, round(w / 1.6) + 1)):
            for py in (-d / 2 - .03, d / 2 + .03): b.box(px - .06, py - .05, floor, px + .06, py + .05, floor + h, "wood_dark")
        for py in np.linspace(-d / 2, d / 2, 4): b.box(w / 2 - .02, py - .06, floor, w / 2 + .06, py + .06, floor + h, "wood_dark")
        with b.at(-w * .12, -d / 2 - .04, floor): b.box(-.55, -.06, 0, .55, .04, 1.95, "wood_dark"); b.box(-.46, -.09, .04, .46, -.05, 1.88, "wood_pale.plank")
        lattice(b, w * .16, w * .16 + 1.0, floor + .85, floor + 1.65, -d / 2 - .08, lit)
        with b.at(rz=math.pi / 2): lattice(b, -.5, .5, floor + .85, floor + 1.65, -w / 2 - .08, lit)
        for px in np.linspace(-w / 2 - .2, w / 2 + .2, 5):
            if abs(px + w * .12) > .7: b.tube([(px, -d / 2 - deck + .08, floor), (px, -d / 2 - deck + .08, floor + .8)], .045, "wood_grey", 6)
        for zz in (.42, .76): b.beam((-w / 2 - .2, -d / 2 - deck + .08, floor + zz), (-w * .12 - .75, -d / 2 - deck + .08, floor + zz), .05, .06, "wood_grey"); b.beam((-w * .12 + .75, -d / 2 - deck + .08, floor + zz), (w / 2 + .2, -d / 2 - deck + .08, floor + zz), .05, .06, "wood_grey")
        if roof_kind == "thatch": thatch(b, w + 1.3, d + 1.5, floor + h - .05, rise)
        else: roof(b, w + 1.0, d + 1.5, floor + h - .08, rise * .85, gable=0, lift=.12)
        lantern(b, -w * .12 + .85, -d / 2 - .45, floor + 1.95, .15, .25)
    return b.done()


def net_sheet(b, corners, sag=.35, n=14, cell=.03, material="net", weights=False, bag=False):
    """Fishing net hung between four corners: crossing cords, sagging towards the free lower edge, or into a bag held at all four corners."""
    a, c, d, e = (Vector(p) for p in corners); at = lambda s, t: a.lerp(c, s).lerp(e.lerp(d, s), t) - Vector((0, 0, sag * math.sin(math.pi * s) * (math.sin(math.pi * t) if bag else .35 + .65 * t)))
    for i in range(n + 1): b.tube([at(i / n, k / 10) for k in range(11)], cell * .42, material, 3, False); b.tube([at(k / 10, i / n) for k in range(11)], cell * .42, material, 3, False)
    b.tube([at(k / 12, 0) for k in range(13)], .022, "rope", 5, False)
    if weights:
        for k in range(9): p = at(k / 8, 1); b.tube([p, p - Vector((0, 0, .10))], .035, "clay", 6)


def net_rack(x, y, z=0.0, rz=0.0, L=3.6, h=2.2):
    b = Build("net_rack")
    with b.at(x, y, z, rz):
        for px in (-L / 2, 0, L / 2): b.tube([(px, -.55, -.2), (px, .02, h)], .05, "wood_grey", 7); b.tube([(px, .55, -.2), (px, -.02, h)], .05, "wood_grey", 7)
        b.tube([(-L / 2 - .3, 0, h - .06), (L / 2 + .3, 0, h - .06)], .055, "culm_old", 8); net_sheet(b, ((-L / 2, -.06, h), (L / 2, -.06, h), (L / 2 * .9, -.75, .35), (-L / 2 * .95, -.75, .30)), .18, 18, weights=True)
        for k in range(5): 
            with b.at(-L / 2 + .4 + k * .75, -.10, h - .10): b.blob(.085, "cloth_red" if k % 2 else "gold", .8, .1, 1)
    return b.done()


def fish_rack(x, y, z=0.0, rz=0.0, L=2.8, tiers=2):
    """Split fish drying on lines."""
    r = random.Random(int(x * 9 + y)); b = Build("fish_rack")
    with b.at(x, y, z, rz):
        for px in (-L / 2, L / 2): b.tube([(px, -.4, -.1), (px, 0, 1.95)], .045, "wood_grey", 6); b.tube([(px, .4, -.1), (px, 0, 1.95)], .045, "wood_grey", 6)
        for t in range(tiers):
            hh = 1.85 - t * .78; oy = 0 if t == 0 else .22
            for q in ((-1, 1) if t else (0,)):
                y0 = q * oy; b.tube([(-L / 2 - .15, y0, hh), (L / 2 + .15, y0, hh)], .03, "culm_old", 6)
                for i in range(int(L / .2)):
                    px = -L / 2 + .15 + i * .2; k = r.uniform(.42, .58); w = .068; tilt = r.uniform(-.08, .08); pts = [(0, 0), (w * .8, -.05), (w, -k * .4), (w * .35, -k * .78), (w * 1.0, -k), (0, -k * .9), (-w * 1.0, -k), (-w * .35, -k * .78), (-w, -k * .4), (-w * .8, -.05)]; vs = [(px + a + tilt * c, y0 + dy, hh - .03 + c) for dy in (-.02, .02) for a, c in pts]; b.add(vs, [tuple(range(10)), tuple(reversed(range(10, 20)))] + [(j, 10 + j, 10 + (j + 1) % 10, (j + 1) % 10) for j in range(10)], "fish" if r.random() < .7 else "straw")
    return b.done()


def fishing_boat(x, y, z, rz=0.0, L=7.6, mast=5.2, lamp_=True, sail=True, seed=0):
    """Broad wooden fishing boat: raised bow and stern, painted eye, mast with a lowered batten sail, wind lamp."""
    b = Build("boat"); n = 24; hw = L * .155
    with b.at(x, y, z, rz):
        prof = lambda t: hw * max(.16 if t < .5 else .10, math.sin(math.pi * min(1, .10 + .84 * t)) ** .5); sheer = lambda t: .62 + (.62 * (1 - t / .3) ** 2 if t < .3 else 0) + (1.0 * ((t - .6) / .4) ** 2 if t > .6 else 0); keel = lambda t: -.35 + (.55 * ((t - .75) / .25) ** 2 if t > .75 else 0) + (.35 * (1 - t / .15) ** 2 if t < .15 else 0)
        sec = ((-1, 1.0, 1), (-1, .92, .55), (-1, .55, .12), (0, 0, 0), (1, .55, .12), (1, .92, .55), (1, 1.0, 1)); rows = [[(L * (i / n - .5), s * k * prof(i / n), keel(i / n) + (sheer(i / n) - keel(i / n)) * q) for s, k, q in sec] for i in range(n + 1)]; vs = [p for q in rows for p in q]; m = len(sec); fs = [(m * i + k, m * i + k + 1, m * (i + 1) + k + 1, m * (i + 1) + k) for i in range(n) for k in range(m - 1)]
        for k in range(m - 1): b.add(vs, [f for j, f in enumerate(fs) if j % (m - 1) == k], "wood_red" if k in (0, 5) else "wood_dark", True)
        b.add(vs, [f[::-1] for f in fs], "wood", True); b.add([p for q in (rows[0], rows[n]) for p in q], [tuple(range(m)), tuple(reversed(range(m, 2 * m)))], "wood_red"); b.add([p for q in (rows[0], rows[n]) for p in q], [tuple(reversed(range(m))), tuple(range(m, 2 * m))], "wood")
        for i in range(2, n - 1):
            t = (i + .5) / n; px = L * (t - .5); b.box(px - L / n * .47, -prof(t) * .93, .30, px + L / n * .47, prof(t) * .93, .35, "wood_pale" if i % 4 else "wood_grey")
        for q in (0, m - 1): b.tube([r_[q] for r_ in rows], .06, "wood_grey", 7)
        for q in (-1, 1):  # eye
            with b.at(L * .36, q * prof(.86) * .985, .86, .30 * -q, 1, math.pi / 2 * q): b.lathe([(.17, -.02), (.17, .03)], "plaster", 14); b.lathe([(.08, .03), (.08, .05)], "char", 12)
        a0 = -L * .20; w = prof(.3) * .92; arc = [(math.cos(math.pi * j / 12) * w, .55 + math.sin(math.pi * j / 12) * 1.0) for j in range(13)]
        for x0, x1, k in ((a0 - 1.0, a0 + .1, 1.0), (a0 - .05, a0 + 1.0, .95)): v = [(px, yy * k, zz * k) for px in (x0, x1) for yy, zz in arc]; f = [(j, j + 1, 14 + j, 13 + j) for j in range(12)]; b.add(v, f + [g[::-1] for g in f], "straw", True); [b.tube([(px, yy * k * 1.01, zz * k + .01) for yy, zz in arc], .025, "culm_old", 5) for px in (x0, x1)]
        mx = L * .10; b.tube([(mx, 0, .3), (mx, 0, mast)], [.085, .05], "wood", 8)
        if sail:
            for k in range(7): zz = 1.05 + k * .085; b.tube([(mx - 1.6, .10, zz), (mx + .9, .10, zz)], .03, "culm_old", 5)
            b.box(mx - 1.55, .02, 1.02, mx + .85, .20, 1.62, "sail"); b.tube([(mx - 1.5, .1, 1.6), (mx, 0, mast - .1)], .012, "rope", 4); b.tube([(mx + .8, .1, 1.6), (mx, 0, mast - .1)], .012, "rope", 4)
        b.tube([(mx, 0, mast - .15), (L * .49, 0, 1.55)], .012, "rope", 4); b.tube([(mx, 0, mast - .15), (-L * .49, 0, 1.2)], .012, "rope", 4); b.tube([(-L * .40, .2, 1.0), (-L * .66, .9, -.5)], [.05, .035], "wood_pale", 7)
        with b.at(L * .24, .1, .36): basket(b, 0, 0, 0, .32, .4, "fish"); basket(b, .1, -.55, 0, .28, .36, "net")
        if lamp_: b.beam((L * .44, 0, 1.4), (L * .44, 0, 2.5), .05, .05, "wood"); lantern(b, L * .44 + .16, 0, 2.2, .17, .2)
    return b.done()


def paper_lamp(b, x, y, z, s=1.0, cord=.35):
    """Square wind lamp hanging from the point (x, y, z): glowing paper in a dark wooden frame under a small cap."""
    w, h = .17 * s, .50 * s
    with b.at(x, y, z - cord - h - .14 * s):
        b.tube([(0, 0, h + .12 * s), (0, 0, h + .14 * s + cord)], .016, "rope", 5); b.box(-w, -w, .03, w, w, h - .02, "lampglow"); lamp(b, 0, 0, h / 2)
        for i, j in ((-1, -1), (1, -1), (1, 1), (-1, 1)): b.box(i * w - .022 * s, j * w - .022 * s, 0, i * w + .022 * s, j * w + .022 * s, h, "wood_dark")
        for z0, z1, k in ((-.02, .045, 1.14), (h * .60, h * .60 + .03, 1.04), (h - .045, h, 1.14)): b.box(-w * k, -w * k, z0 * s, w * k, w * k, z1 * s if z1 < .1 else z1, "wood_dark")
        with b.at(rz=math.pi / 4): b.lathe([(w * 1.95, h), (w * 1.75, h + .03 * s), (w * .5, h + .11 * s), (.02, h + .14 * s)], "wood", 4)
        b.tube([(0, 0, -.02), (0, 0, -.20 * s)], .022, "cloth_red", 5)


def wind_lamp(x, y, z=0.0, rz=0.0, kind="post", h=2.9, lean=5.0, s=1.0):
    """Harbour lamp that leans over the water (+X). post: timber with a braced crossbar; pole: a bamboo cane propped on a forked stick."""
    b = Build("lantern_post")
    with b.at(x, y, z, rz, 1, 0, math.radians(lean if kind == "post" else 0)):
        if kind == "post":
            b.box(-.085, -.085, -.6, .085, .085, h, "wood_grey"); b.box(-.11, -.11, h, .11, .11, h + .06, "wood_dark"); b.box(-.34, -.05, h - .34, 1.02, .05, h - .22, "wood_grey"); b.tube([(.06, 0, h - .95), (.62, 0, h - .30)], .042, "wood_grey", 6); paper_lamp(b, .84, 0, h - .32, s, .14)
            for k in range(4): b.lathe([(.135, .42 + .05 * k), (.15, .445 + .05 * k), (.135, .47 + .05 * k)], "rope", 10)
        else:
            tip = Vector((2.2, 0, 3.3)); b.tube([(-.55, 0, -.25), (.75, 0, 1.45), tip], [.062, .055, .036], "bamboo", 9); [b.tube([(.95, q * .42, -.2), (.80, -q * .05, 1.66)], .038, "culm_old", 7) for q in (-1, 1)]; paper_lamp(b, tip.x - .06, 0, tip.z - .02, s, .30); r = random.Random(int(x * 5 + y)); stones = [(-.5, .22), (-.32, -.24), (-.75, -.05)]
            for i, j in stones:
                with b.at(i, j, .06, r.uniform(0, 3)): b.blob(.20, "stone", .75, .18, 1)
    return b.done()


def lift_net(x, y, z=0.0, rz=0.0, s=1.0, reach=4.4, water=-1.25):
    """Four-armed dip net (zeng): two stout legs lean out from the bank, crossed bows hang from their tip and spread the net."""
    b = Build("lift_net"); r = random.Random(int(x * 3 + y))
    with b.at(x, y, z, rz, s):
        tip = Vector((reach, 0, 3.3)); [b.tube([(0, q * 1.25, -.7), tip + Vector((.12, -q * .05, .1))], [.105, .07], "culm_old", 9) for q in (-1, 1)]; [b.tube([(reach * k, -1.25 * (1 - k) - .12, 4.0 * k - .7), (reach * k, 1.25 * (1 - k) + .12, 4.0 * k - .7)], .05, "culm_old", 7) for k in (.30, .58)]
        b.tube([tip, tip * .5 + Vector((-1.2, 0, -.15)), (-2.6, 0, .25)], .026, "rope", 5); b.tube([(-2.6, 0, -.5), (-2.75, 0, .55)], .085, "wood_grey", 8); c = tip - Vector((0, 0, .42)); b.tube([tip, c], .03, "rope", 5); low = (water - z) / s + 1.75; ends = [Vector((reach + i * 2.0, j * 2.0, low)) for i, j in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
        for i in (0, 1): a, e = ends[i], ends[i + 2]; b.tube([a.lerp(e, k / 14) * 1 + Vector((0, 0, (c.z - low) * math.sin(math.pi * k / 14) ** .75)) for k in range(15)], .05, "culm_old", 7)
        net_sheet(b, ends, .85, 24, .036, "net_pale", bag=True); [b.tube([p, q], .034, "rope", 5) for p, q in zip(ends, ends[1:] + ends[:1])]
        for _ in range(7):  # the catch
            with b.at(reach + r.uniform(-.45, .45), r.uniform(-.45, .45), low - .80, r.uniform(0, 6), .8): b.blob(.13, "fish", .35, .05, 1)
    return b.done(block=False)


def fish_weir(line, water, high=.85, seed=0, name="fish_weir"):
    """Bamboo screen standing in the shallows along (u, v): stout stakes, close-set slats, two rails."""
    r = random.Random(seed); b = Build(name); at = lambda p, z: (*P(*p), water + z)
    for p in along(line, 1.15): b.tube([at(p, -1.6), at((p[0] + r.uniform(-.04, .04), p[1]), high * r.uniform(1.25, 1.55))], .075, "wood_grey", 8)
    for p in along(line, .095): b.tube([at(p, -.9), at((p[0] + r.uniform(-.02, .02), p[1]), high * r.uniform(.82, 1.02))], .036, "culm_old" if r.random() < .75 else "culm", 4)
    pts = along(line, .4)
    for z in (.22, high * .68): b.tube([at((p[0], p[1] - .06), z) for p in pts], .034, "wood_grey", 6)
    return b.done(block=False)


def rings(u, v, z, r=1.1, name="water_rings", colour=(.17, .28, .36)):
    """Broken ripples spreading from something that pulls at the surface."""
    n = 48; vs, fs, cs = [], [], []
    for i, k in enumerate((.30, .62, 1.0)):
        o = len(vs); w = .055 * (1.2 - k * .5)
        for j in range(n): a = j * math.tau / n; q = 1 + .06 * math.sin(a * 3 + i); [vs.append((*P(u + math.cos(a) * r * k * q * m, v + math.sin(a) * r * k * q * m), z + .012)) for m in (1 - w / k, 1 + w / k)]; cs += [np.array(colour) * (1.1 - .55 * k)] * 2
        fs += [(o + 2 * j, o + 2 * j + 1, o + 2 * ((j + 1) % n) + 1, o + 2 * ((j + 1) % n)) for j in range(n) if math.sin(j * math.tau / n * 2 + i * 2.1) + .5 * math.sin(j * math.tau / n * 5 + i) > -.35 - .3 * (i == 0)]
    return place(name, data(name, vs, fs, tinted("tinted_fall", .3, .1, .12, (.9, 1.1)), np.array(cs)), block=False)


def pulled_rope(p, z0, q, water, seed=0):
    """A mooring line gone taut: from a pile at p (u, v) down into the water at q, where something draws on it."""
    b = Build("pulled_rope"); a, e = Vector((*P(*p), z0)), Vector((*P(*q), water)); b.tube([a, a.lerp(e, .5) - Vector((0, 0, .03)), e + (e - a) * .12], .042, "rope", 7)
    for k in range(3): b.tube([(a.x + .17 * math.cos(t), a.y + .17 * math.sin(t), z0 - .05 + .055 * k) for t in (j * math.tau / 12 for j in range(13))], .034, "rope", 5, False)
    b.done(block=False); foam(*q, water + .01, .42, seed); return rings(*q, water, 1.25)


def heel(o, centre, deg, course):
    """Lean a finished boat to one side about its waterline; course is its direction in the picture."""
    c = Matrix.Translation(centre); o.matrix_world = c @ Matrix.Rotation(math.radians(deg), 4, Vector((math.cos(T(course)), math.sin(T(course)), 0))) @ c.inverted() @ o.matrix_world; return o


def mooring(p, q, sag=.5, name="mooring"):
    """Rope from a boat to a pile, world points."""
    b = Build(name); p, q = Vector(p), Vector(q); b.tube([p.lerp(q, k / 10) - Vector((0, 0, sag * math.sin(math.pi * k / 10))) for k in range(11)], .028, "rope", 5); return b.done(block=False)


# ---------------------------------------------------------------- moon stair
def moon_on_water(sheet, u, v, ru=2.0, rv=3.4, colour=(.62, .74, .80), shift=1.0):
    """The moon lying in still water: a disc cut into drifting slices, with a broken glitter around it."""
    c = sheet.data.color_attributes["tint"]; k = np.empty(len(c.data) * 4, np.float32); c.data.foreach_get("color", k); k = k.reshape(-1, 4); p = np.empty(len(k) * 3, np.float32); sheet.data.vertices.foreach_get("co", p); p = p.reshape(-1, 3); U, V = (p[:, 0] + p[:, 1]) * S2, (p[:, 1] - p[:, 0]) * S2; low = smooth(v + rv * 1.4, v - rv, V)
    d = np.hypot((U - u + shift * (1.0 * vnoise(V * 2.1, 0, seed=50) * low + .25 * vnoise(V * 5, 0, seed=49))) / ru, (V - v) / rv); g = np.maximum(smooth(1.0, .93, d) * (1 - .75 * smooth(.25, .5, vnoise(U * .25, V * 2.7, seed=53)) * smooth(v + rv * .4, v - rv * .5, V)), smooth(2.6, 1.1, d) * smooth(.22, .5, vnoise(U * .35, V * 3.1, seed=52)) * .55)[:, None]
    k[:, :3] = k[:, :3] * (1 - .85 * g) + np.array(colour) * .85 * g; c.data.foreach_set("color", k.ravel())


def moon_arch(u, v, z, turn=0.0, r=2.15, th=.5, broken=None, glow="moonglow", name="moon_arch", seed=0, foot=1.6):
    """Free-standing round arch of the moon corridor. broken=(from, to) in degrees leaves that part of the ring out."""
    b = Build(name); rnd = random.Random(seed); n = 28; cz = r * .93
    with b.at(*P(u, v), z, T(turn)):
        for k in range(n):
            a0, a1 = -math.pi / 2 + math.tau * k / n, -math.pi / 2 + math.tau * (k + 1) / n - .018; mid = math.degrees((a0 + a1) / 2) % 360
            if cz + math.sin((a0 + a1) / 2) * r < -.05 or broken and broken[0] < mid < broken[1]: continue
            o = rnd.uniform(.40, .47) if broken and (abs(mid - broken[0]) < 20 or abs(mid - broken[1]) < 20) else .46; pts = [(math.cos(a) * q, y, max(-.3, cz + math.sin(a) * q)) for y in (-th / 2, th / 2) for a, q in ((a0, r), (a1, r), (a1, r + o), (a0, r + o))]; b.add(pts, [(3, 2, 1, 0), (4, 5, 6, 7), (0, 1, 5, 4), (2, 3, 7, 6), (1, 2, 6, 5), (3, 0, 4, 7)], "stone_pale" if k % 2 else "stone")
        for y in (-th / 2 - .012, th / 2 + .012):
            run = []
            for k in range(73):
                a = -math.pi / 2 + math.tau * k / 72; deg = math.degrees(a) % 360; zz = cz + math.sin(a) * (r + .22); ok = zz > .3 and not (broken and broken[0] - 4 < deg < broken[1] + 4)
                if ok: run.append((math.cos(a) * (r + .22), y, zz))
                if (not ok or k == 72) and len(run) > 2: b.tube(run, .030, glow, 5)
                if not ok: run = []
        for q in (-1, 1): x = q * r * .62; b.box(x - foot / 2 * .6, -th / 2 - .18, -.6, x + foot / 2 * .6, th / 2 + .18, .16, "stone_dark"); b.box(q * (r + .1) - .42, -th / 2 - .12, -.6, q * (r + .1) + .42, th / 2 + .12, .62, "stone")
    return b.done()


def round_paving(u, v, z, r0, r1, rings=4, seed=0, skip=.04, name="paving"):
    """Wedge-shaped slabs in rings round a centre."""
    r = random.Random(seed); b = Build(name)
    with b.at(*P(u, v), 0):
        for i in range(rings):
            q0, q1 = r0 + (r1 - r0) * i / rings, r0 + (r1 - r0) * (i + 1) / rings; n = max(8, int(math.tau * q1 / 1.35)); off = r.random()
            for k in range(n):
                if r.random() < skip: continue
                a0, a1 = (k + off) * math.tau / n + .02 / q0, (k + 1 + off) * math.tau / n - .02 / q0; h = z + r.uniform(-.015, .015); m = 4; arc = [(q0 + .015, a0 + (a1 - a0) * j / m) for j in range(m + 1)] + [(q1 - .015, a1 - (a1 - a0) * j / m) for j in range(m + 1)]; b.prism([(math.cos(a) * q, math.sin(a) * q) for q, a in arc], h - .3, h, "stone_pale" if r.random() < .55 else "stone")
    return b.done(walk=True, block=False)


def sunken_court(u, v, r0, r1, h, seed=0, rings=4, level=.5, whole=.2, light=(), free=(), name="paving"):
    """What is left of a great round floor about (u, v): wedge slabs in rings, only where the ground h still stands above level; corners broken, some tilted, patches gone.
    light: radii of thin rings of light let into the stone. free: (u, v, r) kept bare."""
    r = random.Random(seed); b = Build(name); lit = Build("court_light"); at = lambda q, a: (u + math.cos(a) * q, v + math.sin(a) * q)
    for i in range(rings):
        q0, q1 = r0 + (r1 - r0) * i / rings, r0 + (r1 - r0) * (i + 1) / rings; n = max(8, int(math.tau * q1 / 1.5)); off = r.random()
        for k in range(n):
            a0, a1 = (k + off) * math.tau / n + .022 / q0, (k + 1 + off) * math.tau / n - .022 / q0; cu, cv = at((q0 + q1) / 2, (a0 + a1) / 2); zs = [float(h(*at(q, a))) for q in (q0, q1) for a in (a0, a1)] + [float(h(cu, cv))]; tilt = (r.uniform(-.022, .022), r.uniform(-.022, .022)); chip, gone = r.random(), r.random()
            if min(zs) < level or max(zs) - min(zs) > .19 or float(vnoise(cu * .42, cv * .42, seed=seed + 1)) < -whole or gone < .07 or any(math.hypot(cu - x, cv - y) < q for x, y, q in free): continue
            d = (a1 - a0) * r.uniform(.2, .45); e = (q1 - q0) * r.uniform(.25, .5); outer = [(q1 - .02, a0 + (a1 - a0) * j / 4) for j in range(5)]; inner = [(q0 + .02, a1 - (a1 - a0) * j / 4) for j in range(5)]  # chipped at one outer or inner corner
            if chip < .16: outer = [(q1 - e, a0), (q1 - e * .45, a0 + d * .4)] + [(q, a) for q, a in outer if a > a0 + d]
            elif chip < .32: outer = [(q, a) for q, a in outer if a < a1 - d] + [(q1 - e * .5, a1 - d * .5), (q1 - e, a1)]
            elif chip < .42: inner = [(q0 + e, a1), (q0 + e * .5, a1 - d * .4)] + [(q, a) for q, a in inner if a < a1 - d]
            top = max(zs) + r.uniform(.035, .06); lay = lambda q, a, up=0: (lambda x, y: (*P(x, y), top + up + tilt[0] * (x - cu) + tilt[1] * (y - cv)))(*at(q, a)); ring = [lay(q, a) for q, a in outer + inner]; m = len(ring); face = "stone_pale" if r.random() < .5 else "stone"
            b.add(ring, [tuple(range(m))], face); b.add(ring + [(x, y, z - .3) for x, y, z in ring], [(m + j, m + (j + 1) % m, (j + 1) % m, j) for j in range(m)], "stone_dark")
            for q in light:
                if q0 + .1 < q < q1 - .1 and r.random() > .22: s = [a0 + (a1 - a0) * (.03 + .94 * j / 5) for j in range(6)]; lit.add([lay(q + w, a, .007) for a in s for w in (-.035, .035)], [(2 * j, 2 * j + 1, 2 * j + 3, 2 * j + 2) for j in range(5)], "moonglow")
    lit.done(block=False); return b.done(walk=True, block=False)


def moon_inlay(u, v, h, r, phase, name="moon_inlay"):
    """A moon in one of its phases let flush into the floor: stone ring, dark field, the lit part of light."""
    b = Build(name); n = 40; z = max(float(h(u + math.cos(k * .785) * q, v + math.sin(k * .785) * q)) for k in range(8) for q in (0, r * .5, r * .9)) + .095; at = lambda x, y, up: (*P(u + x, v + y), z + up); ring = lambda q, up: [at(math.cos(k * math.tau / n) * q, math.sin(k * math.tau / n) * q, up) for k in range(n)]; w = 1 - 2 * phase
    b.add(ring(r * 1.26, -.3) + ring(r * 1.26, .020) + ring(r * 1.22, .032) + ring(r * 1.04, .032) + ring(r, .010), [(j * n + k, j * n + (k + 1) % n, (j + 1) * n + (k + 1) % n, (j + 1) * n + k) for j in range(4) for k in range(n)], "stone_pale"); b.add(ring(r, .010), [tuple(range(n))], "crystal_dark")
    s = [-math.pi / 2 + math.pi * k / 24 for k in range(25)]; b.add([at(x * math.cos(a) * r * .88, math.sin(a) * r * .88, .018) for a in s for x in (w, 1)], [(2 * k, 2 * k + 1, 2 * k + 3, 2 * k + 2) for k in range(24)], "moonglow")
    return b.done(walk=True, block=False)


def rimstone(pans, h, seed=0, deep=(.02, .15, .18), shallow=(.14, .44, .42), name="rimstone"):
    """Lime basins as caves grow them: still pans behind wavy pale rims with rippled aprons. pans: (u, v, radius, rim height above the ground)."""
    m = 97; a = np.linspace(0, math.tau, m); ca, sa = np.cos(a), np.sin(a)
    for i, (u, v, R, up) in enumerate(pans):
        q = R * (1 + .17 * vnoise(ca * 1.4 + i * 7, sa * 1.4, seed=seed) + .05 * vnoise(ca * 5 + i * 3, sa * 5, seed=seed + 1)); z = float(h(u, v)) + up; wide = .16 + .42 * up; crest = .025 * vnoise(ca * 7 + i, sa * 7, seed=seed + 2)
        prof = [(-.34, -.20, .30), (-.14, -.12, .55), (-.055, -.012, 1.0), (0, .03, 1.15), (.045, .018, 1.1)] + [(.05 + wide * t ** .75 + .018 * math.cos(t * 19), -(up + .16) * t, .92 - .50 * t + .12 * math.cos(t * 19)) for t in np.linspace(.08, 1, 13)]
        V = np.concatenate([np.stack([*P(u + ca * (q + d), v + sa * (q + d)), np.full(m, z + dz) + crest * (d > -.1)], 1) for d, dz, _ in prof]); C = np.concatenate([np.array((.40, .41, .37)) * k * (1 + .14 * vnoise(ca * 9 + j * .6, sa * 9, seed=seed + 3))[:, None] for j, (_, _, k) in enumerate(prof)]); place(name, data(name, V, grid(m, len(prof))[:, ::-1], tinted(), C))
        ks = np.linspace(0, 1, 7); W = np.concatenate([np.stack([*P(u + ca * (q - .03) * k, v + sa * (q - .03) * k), np.full(m, z - .010)], 1) for k in ks]); D = np.concatenate([np.repeat(mix(np.array(deep), np.array(shallow), k ** 1.6)[None], m, 0) for k in ks]) * (1 + .18 * vnoise(W[:, 0] * 2.2, W[:, 1] * 2.2, seed=4))[:, None]; place("water_pan", data("water_pan", W, grid(m, len(ks))[:, ::-1], tinted("tinted_water", .09, .02, 0, (.92, 1.08)), D), block=False)


def moonflower_mesh(seed=0, n=6, h=.46):
    """Night flowers: narrow leaves, thin stems and open pale blossoms that give a little light."""
    g = np.random.default_rng(seed); k = 16; a = np.arange(k) * 2.4 + g.uniform(0, 6); parts = [leafage("herb", np.zeros((k, 3)) + (0, 0, .02), np.stack([np.cos(a), np.sin(a), .35 + .06 * np.arange(k)], 1), .36 * g.uniform(.7, 1.2, k), .06, ((.035, .12, .085), (.06, .18, .12), (.10, .24, .15)), .4, seed)]
    for j in range(n):
        t = j * 2.4 + g.uniform(-.5, .5); c = np.array((math.cos(t) * .26 * g.uniform(.35, 1), math.sin(t) * .26 * g.uniform(.35, 1), h * g.uniform(.65, 1.15))); s = np.linspace(.05, .95, 6)[:, None]; parts.append(leafage("herb", c * s, np.tile((c[0] * .6, c[1] * .6, .8), (6, 1)), .14, .022, ((.05, .15, .10), (.08, .20, .13)), .05, seed + j))
        e = np.arange(6) * math.tau / 6 + g.uniform(0, 1); face = np.array((S2, -S2, 0)) * .35; pick = np.array(((.60, .80, 1.0), (.78, .90, 1.0), (.52, .72, .98)))[g.integers(0, 3, 6)]; x, f = cards(np.tile(c, (6, 1)), np.stack([np.cos(e), np.sin(e), np.full(6, .28)], 1) + face, g.uniform(.10, .145), .075, .1, seed + j); parts.append(data("herb", x, f, tinted("moon_petal", .5, 0, .42, (.95, 1.05)), np.repeat(pick, 4, 0), False))
    return join_meshes("herb", parts)


def moonflowers(groups, h, seed=0, low=.2):
    """Clumps of night flowers on ground above low: (u, v, how many, spread)."""
    r = random.Random(seed); kinds = [moonflower_mesh(seed + i * 11) for i in range(4)]
    for u, v, n, s in groups:
        for i in range(n): a, d = i * 2.4 + r.uniform(-.4, .4), s * math.sqrt((i + .3) / n); x, y = u + math.cos(a) * d * 1.3, v + math.sin(a) * d * .8; z = float(h(x, y)); z > low and stand("shrub_moonflower", kinds[i % 4], x, y, z, r.uniform(0, 6), r.uniform(.75, 1.25), False)


def eye_gate(u, v, z, W=4.5, H=2.35, turn=0.0, hot=(.66, .30, 1.0), deep=(.20, .03, .50), seed=0, name="eye_gate"):
    """Deep gate cut like an open eye: carved lids around a whirling iris and a slit of darkness."""
    b = Build(name); n = 40; cz = H * 1.12
    def almond(k, y, lift=1.0): return [(W * k * math.cos(t), y, cz + (H * k * lift if t < math.pi else H * k * .86) * math.copysign(abs(math.sin(t)) ** 1.35, math.sin(t))) for t in (i * math.tau / n for i in range(n))]
    almond_at = lambda t: (W * math.cos(t), H * abs(math.sin(t)) ** 1.35)
    with b.at(*P(u, v), z, T(turn)):
        L = [(1.0, .75), (1.0, -.05), (1.06, -.32), (1.16, -.34), (1.20, -.12), (1.28, -.10), (1.32, -.46), (1.46, -.44), (1.50, .0), (1.62, .1), (1.66, 1.4)]; vs = [p for k, y in L for p in almond(k, y)]
        for j in range(len(L) - 1): b.add(vs[j * n:(j + 2) * n], [(k, (k + 1) % n, n + (k + 1) % n, n + k) for k in range(n)], ("stone_dark", "stone_pale", "stone_pale", "stone", "violet_glow", "stone", "stone_pale", "stone", "stone_dark", "stone_dark")[j])
        b.box(-W * 1.42, -1.0, -3.2, W * 1.42, 1.3, -.08, "stone"); b.box(-W * 1.46, -1.12, -.34, W * 1.46, 1.3, -.14, "stone_pale")
        for i in range(19):  # crown of carved blocks set into the rock over the upper lid
            q0, q1 = (almond_at(t) for t in (math.pi * (1.4 + i * .85) / 19 , math.pi * (1.4 + (i + .9) * .85) / 19)); k = 1.80 if i % 2 else 1.92; y = -.30 if i % 2 else -.44
            b.add([(p[0] * s, yy, cz + p[1] * s) for yy in (y, 1.2) for p, s in ((q0, 1.60), (q1, 1.60), (q1, k), (q0, k))], [(0, 1, 2, 3)[::-1], (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7), (0, 1, 2, 3)], "stone_pale" if i % 2 else "stone")
        for q in (-1, 1):
            with b.at(q * W * 1.5, -.6, -.2): b.lathe([(.55, 0), (.50, .4), (.34, .5), (.30, 1.9), (.44, 2.05), (.44, 2.2)], "stone", 12)
            with b.at(q * W * 1.5, -.6, 2.62): moon_disc(b, .42, .5 if q < 0 else 1, "violet_glow")
        with b.at(0, .40, cz): ring = [(H * .17 * math.cos(a), 0, H * .74 * math.sin(a)) for a in (k * math.tau / 32 for k in range(32))]; b.add(ring + [(0, -.22, 0)], [(k, (k + 1) % 32, 32) for k in range(32)] + [((k + 1) % 32, k, 32) for k in range(32)], "char")
    o = b.done(); a = T(turn); M = Vector((-math.sin(a), math.cos(a))) * .50; uu, vv = ((M.x + M.y) * S2, (M.y - M.x) * S2); portal(u + uu, v + vv, z + cz, H * .96, turn, hot, deep, (.015, .004, .04), "char", seed, 5, 1.1, 1.0, name + "_iris", 0); portal(u + uu * 1.3, v + vv * 1.3, z + cz, H * 1.1, turn, tuple(c * .30 for c in hot), tuple(c * .35 for c in deep), (.006, .002, .02), "char", seed + 1, 3, .7, W / H * .98, name + "_white", 0); return o


def parapet(line, h, gap=1.7, high=.62, seed=0, miss=.12, rail=True, name="parapet", glow=None):
    """Low stone posts with a sagging rail between them along (u, v)."""
    r = random.Random(seed); b = Build(name); pts = along(line, gap); there = [r.random() > miss for _ in pts]
    for (u, v), ok in zip(pts, there):
        with b.at(*P(u, v), h(u, v), math.pi / 4):
            k = high if ok else high * r.uniform(.25, .6); b.box(-.13, -.13, -.4, .13, .13, k, "stone_pale")
            if ok: b.lathe([(.10, k), (.17, k + .10), (.13, k + .22), (.02, k + .28)], glow or "stone", 10)
    if rail:
        for (p, o0), (q, o1) in zip(zip(pts, there), zip(pts[1:], there[1:])):
            if o0 and o1: b.tube([(*P(p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t), h(*p) * (1 - t) + h(*q) * t + high * .74 - .10 * math.sin(math.pi * t)) for t in (0, .25, .5, .75, 1)], .055, "stone", 6)
    return b.done()
