"""Miao highland kit: hillsides with painted-in paths, rice terraces, cloud sea, stilt houses, drums, festival poles, ferns, banyans.

Places here are composed in their own frame: st(s, t) turns "s metres right, t metres away" into world x, y, and
compose(turn, s0, t0) swings that frame against the screen, so fronts are seen from the corner. A place gives one height
function h(s, t); everything that stands on the ground asks it for its height.
"""
import math
import random

import bpy
from mathutils import Vector, noise

from kit import EMIT, PALETTE, Build, crate, jar, lamp, lantern, lattice, roof, terrain

R2 = math.sqrt(.5)
_add = Build.add


def _single(self, verts, faces, material, smooth=False):
    """Build.add without the back-to-back copies of a face: validate() drops those and every later face then wears its neighbour's material."""
    kept = {}
    for face in faces: kept.setdefault(frozenset(face), face)
    _add(self, verts, list(kept.values()), material, smooth)


Build.add = _single
C = math.pi / 4  # rz that turns a front straight to the camera
PALETTE.update({
    "bark_roof": ((.115, .085, .058), .95), "bronze": ((.115, .105, .060), .42), "patina": ((.085, .210, .165), .6), "silver": ((.62, .66, .70), .28),
    "indigo": ((.028, .045, .135), .85), "talisman": ((.72, .50, .13), .9), "bone": ((.60, .54, .42), .7), "char": ((.018, .016, .017), .9),
    "fern": ((.060, .165, .040), .7), "fern_pale": ((.150, .260, .055), .7), "fir": ((.022, .072, .034), .8), "fir_pale": ((.050, .115, .045), .8),
    "maple": ((.42, .085, .022), .75), "maple_pale": ((.55, .20, .030), .75), "corn": ((.68, .36, .045), .7), "chilli": ((.45, .022, .014), .5),
    "cobble": ((.27, .265, .245), .85), "cobble_dark": ((.115, .120, .125), .85), "rune": ((.06, .62, 1.0), .5), "rune_violet": ((.34, .10, 1.0), .5),
    "ember": ((1.0, .22, .03), .6), "flame": ((1.0, .42, .08), .6), "rice": ((.20, .36, .045), .75), "petal": ((.80, .74, .80), .8), "petal_red": ((.62, .10, .16), .8),
})
EMIT.update({"rune": 2.2, "rune_violet": 2.0, "ember": 4.0, "flame": 3.6})

FRAME = [math.cos(C), math.sin(C), 0.0, 0.0]


def compose(turn=0.0, s0=0.0, t0=0.0):
    """Swing the place's frame counter-clockwise and put its point s0, t0 in the middle of the picture. Returns the angle of a front that faces -t."""
    global C
    C = math.pi / 4 + turn; FRAME[:] = [math.cos(C), math.sin(C), s0, t0]; return C


def st(s, t):
    c, n, s0, t0 = FRAME; s, t = s - s0, t - t0; return s * c - t * n, s * n + t * c


def ts(x, y):
    c, n, s0, t0 = FRAME; return x * c + y * n + s0, y * c - x * n + t0


nz = lambda s, t, f=1.0, k=0.0: noise.noise(Vector((s * f + k * 7.7, t * f - k * 3.1, k * 1.3)))
clamp = lambda v, a=0.0, b=1.0: max(a, min(b, v))


def ease(a, b, v):
    t = clamp((v - a) / (b - a)); return t * t * (3 - 2 * t)


def seen(s, t, z=0.0, edge=2.5):
    x, y = st(s, t); s, t = (x + y) * R2, (y - x) * R2
    return abs(s) < 24 + edge and abs(.588 * t + .809 * z) < 15 + edge


def near(line, s, t):
    """distance from s, t to a polyline"""
    best = 1e9
    for (a, b), (c, d) in zip(line, line[1:]):
        u, v = c - a, d - b; k = clamp(((s - a) * u + (t - b) * v) / (u * u + v * v)); best = min(best, math.hypot(s - a - u * k, t - b - v * k))
    return best


# ---------------------------------------------------------------- materials that follow slope and painted-in masks
def nature(name, flat, flat2, steep, path=(.20, .135, .078), rock=(.21, .215, .205), wet=(.05, .055, .04), slope=(.60, .80), strata=0.0):
    """Ground: two mottled colours where level, rock where steep; the mask attribute mixes in path (R), rock (G) and wet ground (B)."""
    m = bpy.data.materials.get(name)
    if m: return m
    m = bpy.data.materials.new(name); m.use_nodes = True; nt = m.node_tree; L = nt.links.new; bsdf = nt.nodes["Principled BSDF"]; bsdf.inputs["Roughness"].default_value = .95
    geo = nt.nodes.new("ShaderNodeNewGeometry"); att = nt.nodes.new("ShaderNodeAttribute"); att.attribute_name = "mask"

    def noise_(scale, detail=6, stretch=None):
        n = nt.nodes.new("ShaderNodeTexNoise"); n.inputs["Scale"].default_value, n.inputs["Detail"].default_value = scale, detail
        if stretch:
            v = nt.nodes.new("ShaderNodeVectorMath"); v.operation = "MULTIPLY"; v.inputs[1].default_value = stretch; L(geo.outputs["Position"], v.inputs[0]); L(v.outputs[0], n.inputs["Vector"])
        else: L(geo.outputs["Position"], n.inputs["Vector"])
        return n.outputs["Fac"]

    def ramp(v, a, b, c=0.0, d=1.0):
        r = nt.nodes.new("ShaderNodeMapRange"); r.inputs[1].default_value, r.inputs[2].default_value, r.inputs[3].default_value, r.inputs[4].default_value = a, b, c, d; L(v, r.inputs[0]); return r.outputs[0]

    def mix(f, a, b):
        x = nt.nodes.new("ShaderNodeMix"); x.data_type = "RGBA"; L(f, x.inputs[0])
        for sock, v in ((x.inputs[6], a), (x.inputs[7], b)):
            if isinstance(v, tuple): sock.default_value = (*v, 1)
            else: L(v, sock)
        return x.outputs[2]

    def add(a, b, k):
        x = nt.nodes.new("ShaderNodeMath"); x.operation = "MULTIPLY_ADD"; L(b, x.inputs[0]); x.inputs[1].default_value = k; L(a, x.inputs[2]); return x.outputs[0]
    fine, broad = noise_(3.2), noise_(.35, 3)
    c = mix(ramp(add(broad, fine, .35), .50, .82), flat, flat2)
    sep = nt.nodes.new("ShaderNodeSeparateColor"); L(att.outputs["Color"], sep.inputs[0]); rough = noise_(1.6)
    hard = mix(ramp(noise_(1.1, 8, (1, 1, 3.5 if strata else 1)), .36, .66), tuple(v * .55 for v in rock), tuple(v * 1.35 for v in rock))
    scree = mix(ramp(noise_(1.1, 8, (1, 1, 3.5 if strata else 1)), .36, .66), tuple(v * .6 for v in steep), tuple(v * 1.35 for v in steep))
    c = mix(ramp(add(sep.outputs[2], rough, .7), .72, .98), c, wet)
    c = mix(ramp(add(sep.outputs[1], rough, .7), .72, .92), c, hard)
    c = mix(ramp(add(sep.outputs[0], rough, .7), .74, .96), c, mix(ramp(fine, .35, .65), tuple(v * .75 for v in path), tuple(v * 1.2 for v in path)))
    up = nt.nodes.new("ShaderNodeSeparateXYZ"); L(geo.outputs["Normal"], up.inputs[0])
    c = mix(ramp(add(up.outputs[2], rough, .30), slope[0] + .15, slope[1] + .15), scree, c)
    L(c, bsdf.inputs["Base Color"])
    bump = nt.nodes.new("ShaderNodeBump"); bump.inputs["Strength"].default_value, bump.inputs["Distance"].default_value = .5, .12; L(noise_(2.2, 8), bump.inputs["Height"]); L(bump.outputs[0], bsdf.inputs["Normal"])
    return m


def land(name, h, mask=None, material="hill", step=.22, edge=3.5, walk=True, inside=None, dry=None):
    """The place's ground from h(s, t); mask(s, t) gives (path, rock, wet) weights; nobody walks where dry(s, t) is false."""
    if dry: land(name + "_bed", h, mask, material, step, edge, False, lambda s, t: not dry(s, t)); inside = dry
    ok = lambda x, y: (lambda s, t: seen(s, t, h(s, t), edge) and (inside is None or inside(s, t)))(*ts(x, y))
    o = terrain(name, -40, -40, 40, 40, lambda x, y: h(*ts(x, y)) if abs(x + y) < 41 and abs(x - y) < 48 else -40, material, step, walk, ok)
    a = o.data.color_attributes.new("mask", "FLOAT_COLOR", "POINT")
    if mask:
        flat = []
        for v in o.data.vertices:
            s, t = ts(v.co.x, v.co.y); flat += [*(mask(s, t) if seen(s, t, v.co.z, 5) else (0, 0, 0)), 1]
        a.data.foreach_set("color", flat)
    return o


def pool(name, z, h, s0, t0, s1, t1, step=.5):
    """Still water filling whatever lies below z inside the box."""
    pts = [st(s, t) for s in (s0, s1) for t in (t0, t1)]; xs, ys = [p[0] for p in pts], [p[1] for p in pts]
    def ok(x, y): s, t = ts(x, y); return s0 <= s <= s1 and t0 <= t <= t1 and any(h(s + a, t + b) < z + .02 for a in (-.6, 0, .6) for b in (-.6, 0, .6))
    return terrain(name, min(xs), min(ys), max(xs), max(ys), lambda x, y: z, "water", step, False, ok)


def cloud_material(colour):
    m = bpy.data.materials.new("cloud"); m.use_nodes = True; b = m.node_tree.nodes["Principled BSDF"]
    b.inputs["Base Color"].default_value, b.inputs["Roughness"].default_value = (*colour, 1), 1
    nt = m.node_tree; att, mix, clear = (nt.nodes.new(n) for n in ("ShaderNodeAttribute", "ShaderNodeMixShader", "ShaderNodeBsdfTransparent")); att.attribute_name = "thick"
    nt.links.new(att.outputs["Fac"], mix.inputs[0]); nt.links.new(clear.outputs[0], mix.inputs[1]); nt.links.new(b.outputs[0], mix.inputs[2]); nt.links.new(mix.outputs[0], nt.nodes["Material Output"].inputs[0])
    b.inputs["Emission Color"].default_value, b.inputs["Emission Strength"].default_value = (*colour, 1), .06


def cloud_top(z, scale=1.0, seed=0, amp=1.0):
    """height(s, t) of the cloud's surface, for cloudsea and for what must stand clear of it"""
    def puff(s, t, f, k):
        d = noise.voronoi(Vector((s / f + k, t / f * .8, k)))[0][0]; return math.sqrt(max(0, 1 - min(1, d * 1.15) ** 2))
    def top(s, t):
        q, w = nz(s, t, .3, seed) * 1.6, nz(s, t, .3, seed + 5) * 1.6; s, t = s + q, t + w
        return z + amp * (2.6 * nz(s, t, .09, seed) + 3.4 * puff(s, t, 4.6 * scale, seed + .3) + 1.3 * puff(s, t, 2.2 * scale, seed + 3.3) + .28 * puff(s, t, .95 * scale, seed + 6.1))
    return top


def cloudsea(z, h, inside=lambda s, t: True, scale=1.0, seed=0, amp=1.0, step=.32, soft=3.5, colour=(.50, .58, .72)):
    """Billowing cloud tops around height z, thinning out where the ground h comes close below."""
    cloud_material(colour); surface = cloud_top(z, scale, seed, amp); top = lambda x, y: surface(*ts(x, y))
    near_ = lambda s, t: seen(s, t, z, 6) and inside(s, t)
    o = terrain("cloud", -64, -64, 64, 64, top, "cloud", step, False, lambda x, y: near_(*ts(x, y)) and top(x, y) > h(*ts(x, y)) - .4)
    a = o.data.attributes.new("thick", "FLOAT", "POINT"); a.data.foreach_set("value", [ease(0, soft, v.co.z - h(*ts(v.co.x, v.co.y))) if near_(*ts(v.co.x, v.co.y)) else 1 for v in o.data.vertices]); return o


def peak(s, t, z, r, h, seed=0, material="far_hill", firs=6):
    """A mountain top standing out of the cloud."""
    x, y = st(s, t); b = Build("peak"); n, m = 46, 20
    def p(i, k):
        a, q = math.tau * i / n, k / m; w = 1 + .55 * nz(math.cos(a) * 1.5, math.sin(a) * 1.5, 1, seed) + .3 * nz(math.cos(a) * 3, math.sin(a) * 3, 1, seed + q * 1.2)
        return (x + math.cos(a) * r * q ** .75 * w, y + math.sin(a) * r * q ** .75 * w, z + h * (1 - q ** 1.05) + .5 * nz(a * 2, q * 5, 1.2, seed) * h * .16 * min(1, q * 4))
    b.add([p(i, k) for k in range(m + 1) for i in range(n)], [(k * n + (i + 1) % n, k * n + i, (k + 1) * n + i, (k + 1) * n + (i + 1) % n) for k in range(m) for i in range(n)], material, True)
    o = b.done(block=False); r_ = random.Random(seed)
    for _ in range(firs):
        a, q = r_.uniform(0, 6.3), r_.uniform(.02, .5); i = int(a / math.tau * n); fir(*p(i, int(q * m)), r_.uniform(1.3, 2.1), seed + _, .5)
    return o


# ---------------------------------------------------------------- stonework
def flags(name, inside, h, cell=.8, gap=.045, material="cobble", seed=0, lift=.05, box=None):
    """Irregular paving cut from a jittered lattice, following the ground: inside(s, t) says where."""
    r = random.Random(seed); s0, t0, s1, t1 = box or (-24, -26, 24, 26); g = {}
    n, m = int((s1 - s0) / cell) + 1, int((t1 - t0) / cell) + 1
    for i in range(-1, n + 1):
        for j in range(-1, m + 1): g[i, j] = (s0 + (i + .5 + r.uniform(-.36, .36)) * cell, t0 + (j + .5 + r.uniform(-.36, .36)) * cell)
    b = Build(name)
    for (i, j), (cs, ct) in g.items():
        if not (0 <= i < n and 0 <= j < m) or not inside(cs, ct): continue
        poly = [(cs - cell, ct - cell), (cs + cell, ct - cell), (cs + cell, ct + cell), (cs - cell, ct + cell)]
        for a in (-1, 0, 1):
            for c in (-1, 0, 1):
                q = g.get((i + a, j + c))
                if not q or q == (cs, ct): continue
                dx, dy = q[0] - cs, q[1] - ct; L = math.hypot(dx, dy); lim = L / 2 - gap / 2; f = lambda p: ((p[0] - cs) * dx + (p[1] - ct) * dy) / L - lim; new = []
                for u, v in zip(poly, poly[1:] + poly[:1]):
                    fu, fv = f(u), f(v)
                    if fu <= 0: new.append(u)
                    if (fu < 0) != (fv < 0): k = fu / (fu - fv); new.append((u[0] + (v[0] - u[0]) * k, u[1] + (v[1] - u[1]) * k))
                poly = new
        if len(poly) < 3: continue
        mean = sum(h(*p) for p in poly) / len(poly); hump = max(0, h(cs, ct) - mean, *(h((p[0] + cs) / 2, (p[1] + ct) / 2) - (mean + h(*p)) / 2 for p in poly))  # the ground must not come through
        up = lift + min(.12, hump) + r.uniform(-.015, .02); top = [(*st(*p), h(*p) + up) for p in poly]; low = [(x, y, z - .22) for x, y, z in top]; k = len(poly)
        b.add(top, [tuple(range(k))], material if r.random() < .8 else material + "_dark" if material + "_dark" in PALETTE else material)
        b.add(top + low, [(q, k + q, k + (q + 1) % k, (q + 1) % k) for q in range(k)], "stone_dark")
    return b.done(walk=True, block=False)


def ring_paving(name, cs, ct, z, r0, r1, course=.42, size=.55, tones=("cobble", "cobble_dark"), lift=.05, seed=0, skip=None, tone=None):
    """Concentric courses of cobbles, like the rings of a bronze drum."""
    r = random.Random(seed); b = Build(name); n = max(1, round((r1 - r0) / course)); step = (r1 - r0) / n; x0, y0 = st(cs, ct)
    for i in range(n):
        a0, a1 = r0 + step * i + .02, r0 + step * (i + 1) - .02; m = max(5, round(math.tau * (a0 + a1) / 2 / size)); off = r.random()
        for k in range(m):
            p, q = (k + off + .03) / m * math.tau, (k + off + .97) / m * math.tau
            if skip and skip((a0 + a1) / 2, (p + q) / 2): continue
            up = z + lift + r.uniform(-.012, .012); c = tone(i, k, m) if tone else tones[i % len(tones)]
            ring = [(x0 + math.cos(a) * d, y0 + math.sin(a) * d) for d, a in ((a0, p), (a1, p), (a1, (p + q) / 2), (a1, q), (a0, q), (a0, (p + q) / 2))]
            b.add([(*v, up) for v in ring] + [(*v, z - .1) for v in ring], [tuple(range(6))] + [(j, 6 + j, 6 + (j + 1) % 6, (j + 1) % 6) for j in range(6)], c)
    return b.done(walk=True, block=False)


def drywall(line, base, top, th=.5, name="drywall", seed=0, course=.30, cap=True, material="cobble"):
    """Dry-stone wall along s, t points; base and top are heights or functions of s, t."""
    r = random.Random(seed + 9); b = Build(name); f = lambda v: v if callable(v) else lambda s, t: v; lo, hi = f(base), f(top)
    for (s0, t0), (s1, t1) in zip(line, line[1:]):
        L = math.hypot(s1 - s0, t1 - t0); a = math.atan2(t1 - t0, s1 - s0) + C; n = 0; z = -99
        zlo = min(lo(s0, t0), lo(s1, t1)) - .15; zs = [f_(*p) for f_, p in ((lo, (s0, t0)), (lo, (s1, t1)), (hi, (s1, t1)), (hi, (s0, t0)))]
        with b.at(*st(s0, t0), 0, a):  # solid core behind the face stones
            q = th / 2 - .07; b.add([(e, y, zz) for y in (-q, q) for e, zz in zip((0, L, L, 0), (zs[0] - .4, zs[1] - .4, zs[2] - .03, zs[3] - .03))], [(0, 1, 2, 3), (7, 6, 5, 4), (3, 2, 6, 7), (0, 3, 7, 4), (1, 5, 6, 2)], "stone")
        while zlo + course * n < max(hi(s0, t0), hi(s1, t1)) - .02:
            u = -r.uniform(0, .4); z = zlo + course * n; n += 1
            while u < L:
                w = r.uniform(.35, .85); mid = clamp((u + w / 2) / L); s, t = s0 + (s1 - s0) * mid, t0 + (t1 - t0) * mid
                if z > lo(s, t) - .5 and z + course * .5 < hi(s, t):
                    with b.at(*st(s, t), z + course / 2, a + r.uniform(-.04, .04)):
                        d = th / 2 + r.uniform(-.05, .06); q = w / 2 - .012; e = course / 2 - .012; c = .05
                        b.add([(-q, -d + c, -e), (q, -d + c, -e), (q - c, -d, 0), (-q + c, -d, 0), (-q, -d + c, e), (q, -d + c, e), (q, d, e), (-q, d, e), (q, d, -e), (-q, d, -e)],
                              [(0, 1, 2, 3), (3, 2, 5, 4), (4, 5, 6, 7), (1, 8, 6, 5), (9, 0, 4, 7), (8, 9, 7, 6), (0, 3, 4), (1, 5, 2)], material if r.random() < .72 else material + "_dark" if material == "cobble" else "stone")
                u += w
        if cap:
            u = 0
            while u < L:
                w = r.uniform(.6, 1.1); mid = clamp((u + w / 2) / L); s, t = s0 + (s1 - s0) * mid, t0 + (t1 - t0) * mid
                with b.at(*st(s, t), hi(s, t), a + r.uniform(-.05, .05)): b.box(-w / 2 + .015, -th / 2 - .08, -.02, w / 2 - .015, th / 2 + .05, .12 + r.uniform(0, .03), "stone_pale" if r.random() < .5 else "stone")
                u += w
    return b.done()


def flight(s, t, turn, width, n, z_top, rise=.17, run=.34, seed=0, name="flight", walls=None, riser=None):
    """Rough stone steps going down from z_top; turn 0 runs straight towards the camera. walls: the ground h, for masonry side walls (turn 0 only). riser: a darker stone set back under every tread, for stairs the light meets head-on."""
    for e in (-1, 1) if walls else ():
        u, t0, t1 = s + e * (width / 2 + .17), t + .06, t - n * run - .20; top = lambda c: z_top + .16 - rise * (t - c) / run; k = max(2, round((t0 - t1) / 1.05)); b = Build("coping")
        drywall([(u, t0 - .05), (u, t1 + .05)], lambda a, c: walls(a, c) - .2, lambda a, c: top(c) - .30, .30, "drywall", seed + e, .26, False)
        for i in range(k): c0, c1 = t0 + (t1 - t0) * i / k - .012, t0 + (t1 - t0) * (i + 1) / k + .012; b.beam((*st(u, c0), top(c0) - .10), (*st(u, c1), top(c1) - .10), .40, .36, "stone_pale" if (i + e) % 3 else "stone")
        b.done()
    r = random.Random(seed); b = Build(name)
    with b.at(*st(s, t), 0, C + turn):
        for i in range(n):
            z = z_top - rise * i; parts = max(2, round(width / 1.0)); cut = [-width / 2] + sorted(-width / 2 + width * (k + r.uniform(-.2, .2)) / parts for k in range(1, parts)) + [width / 2]
            for a, c in zip(cut, cut[1:]): b.box(a + .012, -run * (i + 1) - r.uniform(0, .05), z - (.08 if riser else 1.2), c - .012, -run * i + .05, z + r.uniform(-.012, .012), "stone_pale" if r.random() < .5 else "cobble")
            b.box(-width / 2, -run * (i + 1) + .035, z - 1.2, width / 2, -run * i + .05, z - (.08 if riser else .05), riser or "stone_dark")  # also the bed of the joints: a joint without ground is a hole to the walk grid
    return b.done(walk=True, block=False)


def chunk(b, q, tall, r, material="crag", root=0.0):
    """Angular rock: the hull of a few broken rings, broad at the foot, a tilted break on top. root: metres the foot goes deeper."""
    import bmesh
    bm = bmesh.new(); a0, a1, tip = r.uniform(0, 6.3), r.uniform(0, 6.3), r.uniform(.10, .42)
    for z, w, m in ((-1 - root / (q * tall), 1.14, 6), (-.2, 1.05, 5), (.50, .90, 5), (.90, .60, 4)):
        for i in range(m):
            a, k = a0 + (i + r.uniform(-.40, .40)) * math.tau / m, q * w * r.uniform(.80, 1.08)
            bm.verts.new((math.cos(a) * k, math.sin(a) * k * .85, (z + r.uniform(-.10, .10) + (tip * math.cos(a - a1) if z > .3 else 0)) * q * tall))
    out = bmesh.ops.convex_hull(bm, input=bm.verts); bmesh.ops.delete(bm, geom=[g for g in out["geom_interior"] if isinstance(g, bmesh.types.BMVert)], context="VERTS")
    bmesh.ops.bevel(bm, geom=bm.edges[:], offset=.03 * q, segments=1, affect="EDGES", clamp_overlap=True); bm.verts.index_update()
    b.add([v.co[:] for v in bm.verts], [[v.index for v in f.verts] for f in bm.faces], material); bm.free()


def rooted(h, s, t, q, foot):
    """How much deeper a rock of radius q must go so that its foot is under the ground all around."""
    return clamp(foot - min(h(s + math.cos(a) * q, t + math.sin(a) * q) for a in (0, 1.57, 3.14, 4.71)) + .3, 0, 9)


def boulders(points, h, material="crag", seed=0, sink=.3):
    """points: (s, t, radius). Weathered rock, half in the ground, moss on top."""
    r = random.Random(seed + 3)
    for s, t, q in points:
        b = Build("rock"); a = r.uniform(.6, .95); z = h(s, t) + q * a * (.5 - sink)
        with b.at(*st(s, t), z, r.uniform(0, 6), 1, r.uniform(-.12, .12), r.uniform(-.12, .12)): chunk(b, q, a, r, material, rooted(h, s, t, q, z - q * a))
        b.done()


# ---------------------------------------------------------------- plants
def tufts(points, h, size=.3, tones=("grass_blade", "grass_pale"), name="grass", seed=0, flowers=0.0, petals=("petal", "petal_red", "corn")):
    r = random.Random(seed + 21); b = Build(name)
    for s, t in points:
        x, y = st(s, t); z = h(s, t) - .02; k = r.uniform(.7, 1.35)
        for _ in range(8):
            a = r.uniform(0, 6.3); b.leaf((x + r.gauss(0, .09), y + r.gauss(0, .09), z), (math.cos(a) * .55, math.sin(a) * .55, 1), size * k * r.uniform(.6, 1.2), .042, tones[r.random() < .4], .3)
        if r.random() < flowers:
            c = petals[r.randrange(len(petals))]
            for _ in range(3):
                p = (x + r.gauss(0, .12), y + r.gauss(0, .12), z + size * r.uniform(.7, 1.1))
                for q in range(5): b.leaf(p, (math.cos(q * 1.26), math.sin(q * 1.26), .25), .085, .06, c, 0)
    return b.done(block=False)


PALETTE.update({"grass_blade": ((.070, .150, .032), .8), "grass_pale": ((.155, .235, .050), .8), "grass_gold": ((.34, .29, .09), .85)})


def frond(b, r, p, a, L, rise, width, tones, n=13):
    """One feathered fern leaf from p in direction a."""
    d = Vector((math.cos(a), math.sin(a), 0)); side = Vector((-d.y, d.x, 0)); c = [Vector(p) + d * L * k / n * (1 - .12 * (k / n) ** 2) + Vector((0, 0, rise * math.sin(math.pi * min(1, .82 * k / n + .02)) - .30 * L * (k / n) ** 3)) for k in range(n + 1)]
    b.tube(c, [.012 * (1 + L) * (1 - .8 * k / n) for k in range(n + 1)], tones[0], 4, False)
    for k in range(1, n):
        w = width * math.sin(math.pi * (.16 + .82 * k / n)) ** .8
        for q in (-1, 1): b.leaf(c[k], side * q + d * .45 + Vector((0, 0, -.12)), w, L / n * 1.15, tones[(k + (q > 0)) % 3 == 0], .22)


def ferns(points, h, seed=0, tones=("fern", "fern_pale")):
    """points: (s, t, size)"""
    r = random.Random(seed + 51); b = Build("grass_fern")
    for s, t, q in points:
        n = r.randint(8, 11); a0 = r.uniform(0, 6)
        for i in range(n): frond(b, r, (*st(s, t), h(s, t)), a0 + i * math.tau / n + r.uniform(-.2, .2), q * r.uniform(.8, 1.15), q * r.uniform(.45, .8), q * .30, tones, 10)
    return b.done(block=False)


def treefern(s, t, z, h=3.0, size=2.1, seed=0):
    """Alsophila: scarred black trunk with a parasol of fronds."""
    r = random.Random(seed + 61); b = Build("treefern"); la, lean = r.uniform(0, 6), r.uniform(.1, .5)
    with b.at(*st(s, t), z - .1):
        c = [(math.cos(la) * lean * (k / 8) ** 2, math.sin(la) * lean * (k / 8) ** 2, h * k / 8) for k in range(9)]; b.tube(c, [.21 - .012 * k + .02 * (k % 2) for k in range(9)], "bark", 9)
        for k in range(26):
            q = r.uniform(.15, .97); a = r.uniform(0, 6.3); p = Vector(c[int(q * 8)]); b.leaf(p + Vector((math.cos(a) * .15, math.sin(a) * .15, 0)), (math.cos(a), math.sin(a), -.9), .32, .07, "bark_roof")
        for i in range(17):
            up = i % 3 == 0; frond(b, r, c[8], i * 2.4 + r.uniform(-.15, .15), size * r.uniform(.8, 1.1) * (.72 if up else 1), size * (.55 if up else .26), size * .24, ("fern", "fern_pale"), 15)
        for i in range(4): a = i * 1.6 + .4; b.tube([c[8], (c[8][0] + math.cos(a) * .12, c[8][1] + math.sin(a) * .12, h + .35), (c[8][0] + math.cos(a) * .26, c[8][1] + math.sin(a) * .26, h + .38), (c[8][0] + math.cos(a) * .28, c[8][1] + math.sin(a) * .28, h + .28)], [.035, .03, .025, .03], "fern_pale", 5)
    return b.done()


def fir(x, y, z, h=6.0, seed=0, dense=1.0, tones=("fir", "fir_pale")):
    """China fir: straight trunk, whorls of drooping sprays."""
    r = random.Random(seed + 71); b = Build("tree_fir")
    with b.at(x, y, z - .1, r.uniform(0, 6)):
        b.tube([(0, 0, 0), (.04 * h * r.uniform(-.4, .4), 0, h * .5), (0, 0, h)], [.032 * h, .02 * h, .004 * h], "bark", 7)
        levels = max(7, int(h * 2.0))
        for k in range(levels):
            q = k / levels; zz = h * (.16 + .82 * q); L = h * .27 * (1 - q) ** .85 + .06 * h * (1 - q) + .03 * h; n = max(4, int((9 - 4 * q) * dense + 2))
            for i in range(n):
                a = i * math.tau / n + k * .7 + r.uniform(-.25, .25); l = L * r.uniform(.72, 1.12); d = Vector((math.cos(a), math.sin(a), 0)); side = Vector((-d.y, d.x, 0)); m = max(4, int(l / (.17 + .01 * h)))
                for j in range(m):
                    u = (j + .4) / m; p = d * l * u + Vector((0, 0, zz + .10 * l * math.sin(u * 3) - .32 * l * u * u)); w = (.34 * l * (1 - u * .75) + .05 * h * .4)
                    for s_ in (-1, 1): b.leaf(p, side * s_ + d * .9 + Vector((0, 0, r.uniform(-.25, .1))), w, w * .42, tones[r.random() < .25 + .3 * u], .25)
                b.leaf(d * l * .85 + Vector((0, 0, zz - .20 * l)), d, l * .3, l * .12, tones[1], .3)
    return b.done(block=h > 2.5)


def banyan(s, t, h, z=None, size=1.0, seed=0, crown=1.0, reach=5.0):
    """Many-stemmed trunk, roots running over the ground, hanging air roots, wide crown."""
    r = random.Random(seed + 81); b = Build("banyan"); x, y = st(s, t); z = h(s, t) if z is None else z; g = lambda dx, dy: h(*ts(x + dx, y + dy))
    for i in range(11):  # surface roots
        a = i * math.tau / 11 + r.uniform(-.2, .2); L = reach * size * r.uniform(.5, 1); pts, d = [], a
        px, py = math.cos(a) * .3, math.sin(a) * .3
        for k in range(9):
            q = k / 8; pts.append((x + px, y + py, g(px, py) + (1.0 * size * (1 - q) ** 5 if q < .6 else 0) + .09 * (1 - q) - .03 - .12 * (k == 8))); d += r.uniform(-.38, .38); px += math.cos(d) * L / 8; py += math.sin(d) * L / 8
        b.tube(pts, [size * (.26 * (1 - k / 8) ** 1.3 + .035) for k in range(9)], "banyan_bark", 7)
    top = 3.2 * size
    for i in range(9):  # fused stems
        a = i * math.tau / 9; tw = r.uniform(.5, .9); q0 = r.uniform(.42, .6) * size
        b.tube([(x + math.cos(a + tw * k / 6) * q0 * (1 - .45 * math.sin(math.pi * k / 7)), y + math.sin(a + tw * k / 6) * q0 * (1 - .45 * math.sin(math.pi * k / 7)), z - .2 + top * k / 6) for k in range(7)], [size * v for v in (.34, .27, .23, .21, .20, .19, .17)], "banyan_bark", 8)
    b.done(); b = Build("tree_banyan"); ends = []
    for i in range(10):
        a = i * 2.4 + r.uniform(-.2, .2); L = size * crown * r.uniform(1.9, 4.2); e = Vector((x + math.cos(a) * L, y + math.sin(a) * L, z + top + size * r.uniform(.5, 2.1))); o = Vector((x, y, z + top - .2)); m = o.lerp(e, .5) + Vector((0, 0, .55 * size))
        b.tube([o, o.lerp(m, .5) + Vector((0, 0, .15)), m, e], [.19 * size, .15 * size, .10 * size, .04 * size], "banyan_bark", 7); ends += [e, m.lerp(e, .5) + Vector((r.gauss(0, .6), r.gauss(0, .6), .5))]
        for _ in range(4):  # air roots
            p = m.lerp(e, r.uniform(-.2, .95)); drop = r.uniform(.8, 2.6) * size; b.tube([p, p + Vector((r.uniform(-.1, .1), r.uniform(-.1, .1), -drop * .5)), p + Vector((r.uniform(-.15, .15), r.uniform(-.15, .15), -drop))], [.022, .016, .006], "bark_roof", 4)
    for e in ends:
        for _ in range(int(230 * size)):
            p = e + Vector((r.gauss(0, .85), r.gauss(0, .85), r.gauss(0, .38))) * size; b.leaf(p, (r.uniform(-1, 1), r.uniform(-1, 1), r.uniform(-.5, .4)), .30, .17, "leaf" if r.random() < .68 else "fern_pale" if r.random() < .5 else "leaf_pale")
    return b.done(block=False)


PALETTE["banyan_bark"] = ((.135, .115, .090), .9)


def split_tree(s, t, z, h=6.0, seed=0, glow="rune_violet"):
    """Old tree torn in two by lightning: charred heart, bare crooked limbs."""
    r = random.Random(seed + 91); b = Build("split_tree")
    with b.at(*st(s, t), z - .2, C):
        for i in range(8): a = i * .785 + .2; b.tube([(math.cos(a) * .35, math.sin(a) * .35, .75), (math.cos(a) * .8, math.sin(a) * .8, .28), (math.cos(a + .2) * 1.7, math.sin(a + .2) * 1.7, .12), (math.cos(a + .1) * 2.3, math.sin(a + .1) * 2.3, -.1)], [.24, .18, .10, .03], "bark", 7)
        for q in (-1, 1):
            hh = h * (1 if q < 0 else .72); n = 9; c = [Vector((q * (.22 + 1.5 * (k / n) ** 1.9), .1 * math.sin(k * 1.3), hh * .72 * k / n)) for k in range(n + 1)]
            for k in range(3): b.tube([p + Vector((q * .10 * math.sin(k * 2), .24 * (k - 1), 0)) for p in c], [.33 - .022 * i for i in range(n + 1)], "bark", 8)
            b.tube([p + Vector((-q * .20, 0, .02)) for p in c[1:]], [.26 - .021 * i for i in range(n)], "char", 7)
            b.tube([p + Vector((-q * .43, -.12 + .05 * math.sin(i * 2.4), 0)) for i, p in enumerate(c[2:8])], [.018, .03, .022, .03, .02, .008], glow, 5)
            for k in range(6): p = c[-1] + Vector((r.uniform(-.25, .25), r.uniform(-.25, .25), -.3)); b.tube([p, p + Vector((q * r.uniform(0, .3), r.uniform(-.1, .1), r.uniform(.7, 1.3)))], [.10, .008], "wood_pale" if k % 2 else "char", 5)
            for k in range(7):
                p, a = c[r.randint(5, n)], r.uniform(-1.1, 1.1) + (math.pi if q < 0 else 0); line = [p]
                for j in range(6): a += r.uniform(-.6, .6); line.append(line[-1] + Vector((math.cos(a), math.sin(a), r.uniform(.1, 1.0))) * h * .10)
                b.tube(line, [.12, .09, .065, .045, .03, .02, .006], "bark", 6)
                for j in (2, 3, 4): e = line[j] + Vector((r.uniform(-1, 1), r.uniform(-1, 1), r.uniform(0, .9))) * .75; b.tube([line[j], line[j].lerp(e, .5) + Vector((0, 0, .1)), e], [.035, .02, .004], "bark", 4)
    return b.done()


# ---------------------------------------------------------------- timber buildings
def planks(b, x0, x1, z0, z1, y, material="wood", w=.24, seed=0):
    """Upright boards facing -Y."""
    r = random.Random(seed + int(x0 * 10 + z0 * 7)); n = max(1, round((x1 - x0) / w)); s = (x1 - x0) / n
    for i in range(n): b.box(x0 + s * i + .012, y + r.uniform(-.015, .015), z0, x0 + s * (i + 1) - .012, y + .06, z1, material if r.random() < .8 else "wood_dark" if material == "wood" else "wood")


def bark_roof(b, w, d, z, rise, seed=0, stones=True):
    """Fir-bark slabs in rough courses, held down by poles and stones; ridge along X."""
    r = random.Random(seed + 101); hd = d / 2; n = max(3, round(math.hypot(hd, rise) / .62))
    for q in (-1, 1):
        for k in range(n):
            f0, f1 = k / n, min(1, (k + 1.35) / n); u = -w / 2 - r.uniform(0, .3)
            while u < w / 2:
                L = r.uniform(.45, .95); a, c = max(u, -w / 2 - .12), min(u + L - .02, w / 2 + .12); e = r.uniform(-.09, .06) if k == 0 else r.uniform(-.05, .03); u += L
                y0, y1 = q * (hd * (1 - f0) - e), q * hd * (1 - f1); z0, z1 = z + rise * f0 + .09 + r.uniform(0, .035), z + rise * f1 + .05
                v = [(a, y0, z0), (c, y0, z0 + r.uniform(-.02, .02)), (c, y1, z1), (a, y1, z1), (a, y0, z0 - .06), (c, y0, z0 - .06)]
                b.add(v, [(0, 1, 2, 3), (3, 2, 1, 0), (4, 5, 1, 0), (0, 1, 5, 4)], "bark_roof" if r.random() < .55 else "bark_old" if r.random() < .75 else "moss_bark")
        for f in (.28, .72): b.tube([(-w / 2 - .25, q * hd * (1 - f), z + rise * f + .17), (w / 2 + .25, q * hd * (1 - f), z + rise * f + .17)], .04, "wood_pale", 5)
        if stones:
            for f in (.26, .70):
                for i in range(int(w / 1.1)):
                    with b.at(-w / 2 + .5 + i * 1.1 + r.uniform(-.25, .25), q * (hd * (1 - f) + .1), z + rise * f + .22): b.blob(r.uniform(.11, .17), "stone", .7, .3, 1)
        b.add([(-w / 2, q * hd, z), (w / 2, q * hd, z), (w / 2, 0, z + rise), (-w / 2, 0, z + rise)], [(0, 1, 2, 3), (3, 2, 1, 0)], "wood_dark")
    b.tube([(-w / 2 - .2, 0, z + rise + .13), (w / 2 + .2, 0, z + rise + .13)], .12, "bark_roof", 7)


PALETTE.update({"moss_bark": ((.095, .100, .050), .95), "bark_old": ((.080, .060, .045), .95)})


def horns(b, x, y, z, s=1.0, material="bone"):
    """Water-buffalo skull with sweeping horns, facing -Y."""
    with b.at(x, y, z, 0, s):
        b.add([(-.13, 0, .10), (.13, 0, .10), (.15, -.06, -.05), (.07, -.07, -.38), (-.07, -.07, -.38), (-.15, -.06, -.05), (0, -.14, 0)], [(0, 6, 1), (1, 6, 2), (2, 6, 3), (3, 6, 4), (4, 6, 5), (5, 6, 0), (0, 1, 2, 3, 4, 5)], material)
        for q in (-1, 1):
            b.tube([(q * .10, -.02, .07), (q * .38, -.03, .06), (q * .68, -.04, .22), (q * .80, -.05, .52), (q * .68, -.06, .84)], [.075, .07, .055, .035, .006], material, 7)
            with b.at(q * .075, -.10, -.03): b.blob(.03, "char", 1, 0, 1)


def leaning_rail(b, x0, x1, y, z, frame="wood"):
    """Bench rail that curves outward over the drop, facing -Y."""
    n = max(2, round((x1 - x0) / 1.4))
    for i in range(n + 1): x = x0 + (x1 - x0) * i / n; b.box(x - .05, y - .05, z, x + .05, y + .05, z + 1.0, frame)
    b.box(x0, y - .02, z + .36, x1, y + .30, z + .42, frame)
    for i in range(int((x1 - x0) / .17)): x = x0 + .09 + i * .17; b.tube([(x, y, z + .42), (x, y - .17, z + .62), (x, y - .16, z + .86), (x, y - .26, z + 1.02)], .016, frame, 4, False)
    b.beam((x0, y - .27, z + 1.03), (x1, y - .27, z + 1.03), .08, .06, frame)


def strings(b, x, y, z, material="corn", L=.8):
    """Corn or chillies tied in a hanging bunch."""
    b.tube([(x, y, z), (x, y, z - .12)], .01, "straw", 3)
    for k in range(int(L / .075)):
        for i in range(4): a = i * 1.57 + k * .8; b.leaf((x, y, z - .1 - k * .075), (math.cos(a), math.sin(a), -.9), .17, .06, material, .1)


def stilt_house(name, s, t, z, turn=0.0, w=8.0, d=4.6, drop=2.6, bays=4, roofing="tile", rise=1.9, lit=False, seed=0, upper=True, corn=True, back=0.0):
    """吊脚楼: main floor at height z, front posts standing drop metres lower, gallery with leaning rail, loft, hipped-gable or bark roof."""
    r = random.Random(seed + 111); b = Build(name); f = -d / 2; g = f - 1.15; h1, h2 = 2.45, 1.75
    with b.at(*st(s, t), z, C + turn):
        xs = [-w / 2 + w * i / bays for i in range(bays + 1)]; top = h1 + (h2 if upper else .1)
        for x in xs:
            for y in (g, f, 0, d / 2):
                low = -drop if y < 0 else -max(back, .3)
                with b.at(x, y, low): b.lathe([(.24, -.1), (.24, .1), (.17, .18)], "stone", 8)
                up = h1 + (h2 if y >= f and upper else 0) if roofing == "tile" or y > g else top - .2 + (rise + .25) * (1 - abs(g + .35) / (d / 2 + 1.45)); b.tube([(x, y, low + .1), (x, y, up)], .12, "wood", 8)
            b.beam((x, g - .35, -.16), (x, d / 2, -.16), .13, .18, "wood_dark")
            with b.at(x, g, h1 - .35): b.lathe([(.05, -.22), (.12, -.10), (.13, .02), (.09, .12)], "wood_pale", 8)
        b.beam((-w / 2 - .2, g, -.32), (w / 2 + .2, g, -.32), .10, .16, "wood"); b.beam((-w / 2 - .2, f, -.32), (w / 2 + .2, f, -.32), .10, .16, "wood")
        for i in range(bays):  # cross ties between the stilts
            if drop > 1.6: b.beam((xs[i], f, -drop + .5), (xs[i + 1], f, -.5), .07, .09, "wood_dark")
        b.box(-w / 2 - .15, g - .2, -.08, w / 2 + .15, d / 2 + .1, 0, "wood")
        if drop > 1.6:  # store under the floor
            planks(b, -w / 2, w / 2, -drop, -.3, -.02, "wood_dark", .3, seed)
            for i in range(26): b.tube([(-w / 2 + .35 + (i % 9) * .19, f + .5, -drop + .12 + (i // 9) * .18), (-w / 2 + .35 + (i % 9) * .19, f + 1.5, -drop + .12 + (i // 9) * .18)], .085, "wood_pale" if i % 3 else "bark", 6)
            for i in range(3): jar(b, w / 2 - .6 - i * .75, f + .8 + .2 * (i % 2), -drop, .3, .75)
        for i in range(bays):
            x0, x1 = xs[i] + .1, xs[i + 1] - .1; m = (x0 + x1) / 2
            if i == bays // 2: b.box(x0, f, 0, x1, f + .06, h1 - .2, "wood_dark"); planks(b, m - .62, m + .62, .05, 2.05, f - .05, "wood_pale", .31); b.box(m - .72, f - .1, 2.05, m + .72, f + .02, 2.2, "wood_dark"); horns(b, m, f - .12, 2.28, .42)
            else: planks(b, x0, x1, 0, h1 - .2, f, seed=seed + i); lattice(b, m - .48, m + .48, .85, 1.85, f - .08, lit, "wood_pale")
            if upper:
                planks(b, x0, x1, h1 + .15, h1 + h2, f, seed=seed + i + 9)
                if i % 2 == 0: lattice(b, m - .42, m + .42, h1 + .55, h1 + 1.25, f - .08, lit and i == 0, "wood_pale")
        b.box(-w / 2 - .1, f - .06, h1 - .2, w / 2 + .1, f + .08, h1 + .15, "wood_dark")
        for q in (1, 3):
            with b.at(rz=q * math.pi / 2):
                planks(b, f, d / 2, 0, h1 + (h2 if upper else 0), -w / 2, seed=seed + q); lattice(b, -.5, .5, .9, 1.8, -w / 2 - .08, lit, "wood_pale")
                for zz in (h1, .02): b.box(f, -w / 2 - .05, zz - .1, d / 2, -w / 2, zz + .08, "wood_dark")
        leaning_rail(b, -w / 2, w / 2, g, 0)
        for q in (-1, 1):
            b.beam((q * w / 2, g, .95), (q * w / 2, f, .95), .06, .06, "wood"); b.beam((q * w / 2, g, .5), (q * w / 2, f, .5), .05, .05, "wood")
        if roofing == "tile":
            if upper:  # little pent roof over the gallery
                with b.at(0, (g + f) / 2 - .3, h1 - .1):
                    n = round((w + .9) / .25)
                    for i in range(n):
                        x = -(w + .9) / 2 + (i + .5) * (w + .9) / n; b.tube([(x, -.75, -.12), (x, 0, .16), (x, .88, .62)], .075, "tile", 6)
                    b.add([(-(w + .9) / 2, -.75, -.14), ((w + .9) / 2, -.75, -.14), ((w + .9) / 2, .9, .60), (-(w + .9) / 2, .9, .60)], [(0, 1, 2, 3), (3, 2, 1, 0)], "tile")
            with b.at(0, -.25): roof(b, w + 1.9, d + 2.3, top, rise, gable=1.15, lift=.42)
            rz_, rx = top + rise, (w + 1.9) / 2 - 1.15
        else:
            with b.at(0, -.35): bark_roof(b, w + 1.5, d + 2.9, top - .15, rise + .25, seed)
            for q in (-1, 1):
                b.add([(q * (w / 2 + .1), f - .5, top - .1), (q * (w / 2 + .1), d / 2 + .3, top - .1), (q * (w / 2 + .1), -.35, top + rise)], [(0, 1, 2), (2, 1, 0)], "wood")
            rz_, rx = top + rise + .1, w / 2 + .7
        for q in (-1, 1): b.tube([(q * (rx - .25), -.25, rz_ + .15), (q * rx, -.25, rz_ + .5), (q * (rx + .35), -.25, rz_ + .75), (q * (rx + .75), -.25, rz_ + .82)], [.10, .09, .06, .012], "bone" if roofing != "tile" else "tile_ridge", 6)
        if corn:
            for i in range(int(w / .55)):
                if i % bays != 1: strings(b, -w / 2 + .4 + i * .55, g + .12, h1 - .15, "corn" if (i + seed) % 5 else "chilli", r.uniform(.5, .95))
    return b.done()


def watchtower(s, t, z, turn=0.0, h=5.6, w=2.3, seed=0):
    """Splayed log tower with a railed lookout, signal drum and a steep bark roof."""
    b = Build("watchtower"); k = w / 2; foot = k + .75
    with b.at(*st(s, t), z, C + turn):
        P = lambda i, j, q: (i * (foot + (k - foot) * q), j * (foot + (k - foot) * q), h * q)
        for i in (-1, 1):
            for j in (-1, 1):
                b.tube([P(i, j, -.03), P(i, j, .5), (i * k, j * k, h + 2.3)], [.17, .14, .11], "wood", 8)
                with b.at(*P(i, j, 0)): b.lathe([(.34, -.2), (.34, .12), (.22, .22)], "stone", 8)
        for a, c in ((.05, .36), (.36, .67), (.67, .97)):
            for i, j, u, v in ((-1, -1, 1, -1), (1, -1, 1, 1), (1, 1, -1, 1), (-1, 1, -1, -1)):
                b.beam(P(i, j, a), P(u, v, c), .08, .10, "wood_dark"); b.beam(P(u, v, a), P(i, j, c), .08, .10, "wood_dark"); b.beam(P(i, j, c), P(u, v, c), .11, .13, "wood")
        q = k + .65; n = 14
        for i in range(n): x = -q + 2 * q * i / n; b.box(x + .01, -q, h - .02, x + 2 * q / n - .01, q, h + .06, "wood_pale" if i % 3 else "wood")
        for i in (-1, 0, 1): b.beam((i * k, -q - .15, h - .12), (i * k, q + .15, h - .12), .13, .16, "wood")
        for side in range(4):
            with b.at(rz=side * math.pi / 2):
                planks(b, -q, q, h + .06, h + .82, -q, "wood", .2, side); b.beam((-q - .1, -q, h + .88), (q + .1, -q, h + .88), .11, .09, "wood_dark")
                for i in (-1, 1): b.beam((i * k, -k, h + 1.7), (i * k * .3, -k, h + 2.25), .07, .09, "wood")
        for i in range(17): zz = h * (i + .5) / 17; e = -foot + (foot - k) * zz / h - .35 + .1 * zz / h; b.beam((-.3 + 1.0, e, zz), (.3 + 1.0, e, zz), .05, .05, "wood_pale")
        for i in (.68, 1.32): b.beam((i, -foot - .4, -.1), (i, -k - .5, h + .9), .07, .07, "wood")
        with b.at(0, 0, h + 2.2):
            for side in range(4):  # pyramid of bark courses
                with b.at(rz=side * math.pi / 2):
                    e, up, m = q + .55, 1.9, 5
                    for c in range(m):
                        f0, f1 = c / m, min(1, (c + 1.3) / m); x0, x1 = e * (1 - f0), e * (1 - f1); parts = max(2, round(2 * x0 / .5))
                        for i in range(parts):
                            a0, a1 = -1 + 2 * i / parts, -1 + 2 * (i + 1) / parts - .02; dz = .05 * ((i * 7 + c * 3) % 4) / 4
                            b.add([(a0 * x0, -x0 - .02, up * f0 + .04 + dz), (a1 * x0, -x0 - .02, up * f0 + .04 + dz), (a1 * x1, -x1, up * f1), (a0 * x1, -x1, up * f1), (a0 * x0, -x0 - .02, up * f0 - .04), (a1 * x0, -x0 - .02, up * f0 - .04)], [(0, 1, 2, 3), (3, 2, 1, 0), (4, 5, 1, 0), (0, 1, 5, 4)], ("bark_roof", "bark_old", "bark_roof", "moss_bark", "bark_old")[(i * 7 + c * 3 + side) % 5])
                    b.beam((-e, -e, .05), (0, 0, up + .05), .12, .12, "bark_roof")
            b.tube([(0, 0, 1.8), (0, 0, 2.5)], [.10, .05], "wood", 6)
            with b.at(0, 0, 2.55): horns(b, 0, 0, 0, .8)
        with b.at(.35, -k + .3, h + .5, 0, 1, math.pi / 2): b.lathe([(.34, -.32), (.42, 0), (.34, .32)], "cloth_red", 14); b.lathe([(.33, .32), (.33, .34)], "cloth_pale", 14)
        b.tube([(k, -k, h + 2.2), (k + .02, -k - .02, h + 1.5)], .01, "straw", 3)
    b.done()
    b = Build("banner_tower")
    with b.at(*st(s, t), z, C + turn):
        n = 8
        vs = [(-.45 + .9 * i, -q - .06 - .06 * math.sin(kk * .9) * kk / n, h + .8 - 2.1 * kk / n - (.25 if kk == n and i == 0 else 0)) for kk in range(n + 1) for i in (0, 1)]
        fs = [(2 * kk, 2 * kk + 1, 2 * kk + 3, 2 * kk + 2) for kk in range(n)]; b.add(vs, fs + [f_[::-1] for f_ in fs], "cloth_red", True)
    b.done(block=False)
    return b


def palisade(line, h, tall=2.6, seed=0, name="palisade", gaps=()):
    """Pointed logs lashed to rails along s, t points."""
    r = random.Random(seed + 121); b = Build(name)
    for (s0, t0), (s1, t1) in zip(line, line[1:]):
        L = math.hypot(s1 - s0, t1 - t0); n = int(L / .27)
        for i in range(n):
            q = i / n; s, t = s0 + (s1 - s0) * q, t0 + (t1 - t0) * q; z = h(s, t); k = tall * r.uniform(.88, 1.10); w = r.uniform(.11, .145); x, y = st(s, t); lx, ly = r.uniform(-.06, .06), r.uniform(-.06, .06)
            b.tube([(x, y, z - .3), (x + lx, y + ly, z + k - .3), (x + lx, y + ly, z + k)], [w, w * .92, .012], "wood" if r.random() < .6 else "bark" if r.random() < .5 else "wood_dark", 7)
        for up in (.35, .75):
            pts = [(s0 + (s1 - s0) * k / 6, t0 + (t1 - t0) * k / 6) for k in range(7)]; dx, dy = (t1 - t0) / L * .15, -(s1 - s0) / L * .15
            b.tube([(*st(s + dx, t + dy), h(s, t) + tall * up) for s, t in pts], .06, "wood_pale", 6)
    return b.done()


# ---------------------------------------------------------------- drums, poles, ritual things
def spiral(r0, r1, turns, a0=0.0, n=26, flip=1):
    return [((r0 + (r1 - r0) * k / n) * math.cos(a0 + flip * turns * math.tau * k / n), (r0 + (r1 - r0) * k / n) * math.sin(a0 + flip * turns * math.tau * k / n), 0) for k in range(n + 1)]


def emblem(b, kind, r, material="gold", w=.035):
    """Raised sign in the XY plane, up is +Y: wind, cloud, oath or star."""
    if kind == "wind":
        for i in range(3):
            a = i * math.tau / 3 + .5; c = Vector((math.cos(a), math.sin(a), 0)) * r * .46
            sp = [c + Vector(p) for p in spiral(r * .04, r * .30, 1.6, a, 26)]; tail = [sp[-1].lerp(Vector((math.cos(a + .9 + .25 * k), math.sin(a + .9 + .25 * k), 0)) * r * (.84 + .03 * k), .55 + .15 * k) for k in range(1, 4)]
            b.tube(sp + tail, [w] * 27 + [w * .8, w * .55, w * .2], material, 5)
    elif kind == "cloud":
        arc = lambda x, y, q, a, c: [(r * (x + q * math.cos(math.radians(a + (c - a) * k / 12))), r * (y - .30 + q * math.sin(math.radians(a + (c - a) * k / 12))), 0) for k in range(13)]
        b.tube(arc(-.50, .14, .28, 270, 75) + arc(0, .34, .42, 165, 15) + arc(.50, .14, .28, 105, -90), w, material, 6, False); b.tube([(-r * .50, -r * .44, 0), (r * .50, -r * .44, 0)], w, material, 6)
        b.tube([(r * p[0], r * p[1], 0) for p in spiral(.22, .06, 1.1, -1.6, 22)], w * .7, material, 5)
    elif kind == "oath":  # an open hand inside a ring
        b.tube([(math.cos(k * math.tau / 36) * r * .92, math.sin(k * math.tau / 36) * r * .92, 0) for k in range(37)], w * .9, material, 5, False)
        palm = [(math.cos(a) * r * .27, math.sin(a) * r * .30 - r * .22) for a in (k * math.tau / 16 for k in range(16))]; b.prism(palm, -.02, w * .9, material)
        for x, y, a, L in ((-.21, .04, .22, .40), (-.075, .08, .07, .52), (.07, .08, -.07, .49), (.20, .02, -.24, .38), (.27, -.26, -.95, .36)): b.tube([(r * x, r * y, .3 * w), (r * (x - math.sin(a) * L * .5), r * (y + math.cos(a) * L * .5), .3 * w), (r * (x - math.sin(a) * L), r * (y + math.cos(a) * L), .3 * w)], [r * .068, r * .066, r * .05], material, 7)
    elif kind == "rings":
        for q in (-1, 1): b.tube([(q * r * .22 + math.cos(k * math.tau / 28) * r * .40, math.sin(k * math.tau / 28) * r * .40, .015 * q * math.sin(k * math.tau / 14)) for k in range(29)], w * 1.25, material, 6, False)
        for i in range(16): a = i * math.tau / 16; b.tube([(math.cos(a) * r * .72, math.sin(a) * r * .72, 0), (math.cos(a) * r * .88, math.sin(a) * r * .88, 0)], [w * 1.1, w * .2], material, 5)
        with b.at(0, 0, 0): b.blob(r * .09, material, .6, 0, 2)
    else:
        n = 12; v = [((r * .55 if k % 2 == 0 else r * .2) * math.cos(k * math.pi / n), (r * .55 if k % 2 == 0 else r * .2) * math.sin(k * math.pi / n), 0) for k in range(2 * n)]; b.add([(0, 0, .05)] + v, [(0, 1 + k, 1 + (k + 1) % (2 * n)) for k in range(2 * n)], material)
        b.tube([(math.cos(k * math.tau / 32) * r * .72, math.sin(k * math.tau / 32) * r * .72, 0) for k in range(33)], w * .7, material, 5, False)


def plinth(b, steps, n=8, material="stone_pale", side="stone"):
    """Stacked flat-sided stone courses: (radius, bottom, top)."""
    for r, z0, z1 in steps: b.prism([(r * math.cos((k + .5) * math.tau / n), r * math.sin((k + .5) * math.tau / n)) for k in range(n)], z0, z1, material, side)


def drum_body(b, r, kind="star", inlay="gold", body="bronze", trim="patina"):
    """Bronze kettle drum standing on its foot, face up at z = 1.25 r: swelling shoulder, waist, flared foot, frogs and strap handles."""
    H = 1.25 * r; b.lathe([(r * .98, 0), (r * .96, H * .05), (r * .80, H * .22), (r * .76, H * .45), (r * .80, H * .60), (r * .97, H * .70), (r * 1.02, H * .82), (r * .95, H * .95), (r * 1.03, H * .97), (r * 1.03, H)], body, 32)
    for z, q in ((.10, .955), (.24, .815), (.42, .785), (.58, .815), (.72, 1.0), (.84, 1.03)):
        b.tube([(math.cos(k * math.tau / 32) * r * q, math.sin(k * math.tau / 32) * r * q, H * z) for k in range(33)], r * .018, trim, 5, False)
    for i in range(4):
        a = i * math.pi / 2 + .5
        for e in (-.12, .12): b.tube([(math.cos(a + e) * r * 1.0, math.sin(a + e) * r * 1.0, H * .72), (math.cos(a + e) * r * 1.13, math.sin(a + e) * r * 1.13, H * .60), (math.cos(a + e) * r * .80, math.sin(a + e) * r * .80, H * .42)], r * .035, trim, 5)
    for q in (.93, .80, .77): b.tube([(math.cos(k * math.tau / 40) * r * q, math.sin(k * math.tau / 40) * r * q, H + .005) for k in range(41)], r * .014, trim, 5, False)
    with b.at(0, 0, H + .012): emblem(b, kind, r * .78, inlay, .042 * r)
    for i in range(4):  # frogs on the rim
        with b.at(math.cos(i * 1.571 + .79) * r * .95, math.sin(i * 1.571 + .79) * r * .95, H + .05 * r, i * 1.571 + .79 + 1.571): b.blob(.085 * r, trim, .8, .1, 1); b.beam((-.09 * r, 0, -.03 * r), (.11 * r, 0, .05 * r), .10 * r, .06 * r, trim)


def bronze_drum(s, t, z, r=.8, kind="star", tilt=.62, turn=0.0, base=.55, inlay="gold", name="bronze_drum"):
    """Kettle drum in a timber cradle on a round plinth, face tipped to the viewer."""
    b = Build(name)
    with b.at(*st(s, t), z, C + turn):
        plinth(b, ((r * 1.8, -.3, base * .45), (r * 1.6, base * .4, base)), 10)
        for q in (-1, 1):  # cradle
            for y0, y1 in ((-.75, .10), (.85, .10)): b.beam((q * r * 1.18, y0 * r, base), (q * r * 1.18, y1 * r, base + r * 1.25), .13 * r + .03, .15 * r + .03, "wood_red")
            b.beam((q * r * 1.18, -r * .95, base + .14), (q * r * 1.18, r * 1.05, base + .14), .14, .16, "wood"); b.beam((q * r * 1.18, .10 * r, base + r * 1.2), (q * r * 1.18, .10 * r, base + r * 1.5), .16, .16, "gold")
        b.beam((-r * 1.18, r * .55, base + .3), (r * 1.18, r * .55, base + .3), .12, .14, "wood")
        with b.at(0, r * .25, base + r * .75, 0, 1, tilt):
            with b.at(0, 0, -r * .55): drum_body(b, r, kind, inlay)
    return b.done()


def skin_drum(b, r, L, y=0.0, z=0.0):
    """Barrel drum lying along local Y, hide ends."""
    with b.at(0, y, z, 0, 1, math.pi / 2):
        b.lathe([(r * .86, -L / 2), (r * .97, -L / 4), (r, 0), (r * .97, L / 4), (r * .86, L / 2)], "cloth_red", 22); b.lathe([(r * .80, L / 2), (r * .80, L / 2 + .02)], "cloth_pale", 22); b.lathe([(r * .80, -L / 2 - .02), (r * .80, -L / 2)], "cloth_pale", 22)
        for q in (-1, 1):
            b.tube([(math.cos(k * math.tau / 26) * r * .88, math.sin(k * math.tau / 26) * r * .88, q * L * .46) for k in range(27)], .035, "gold", 5, False)
            for k in range(20): a = k * math.tau / 20; b.tube([(math.cos(a) * r * .91, math.sin(a) * r * .91, q * L * .40), (math.cos(a) * r * .95, math.sin(a) * r * .95, q * L * .40)], .028, "iron", 5)


def drum_shed(s, t, z, turn=0.0, seed=0):
    """The old war drum under its own small tiled roof."""
    b = Build("drum_shed")
    with b.at(*st(s, t), z, C + turn):
        b.prism([(-2.1, -1.7), (2.1, -1.7), (2.1, 1.7), (-2.1, 1.7)], -.4, .32, "stone_dark", "stone.block")
        for i in (-1, 1):
            for j in (-1, 1): b.tube([(i * 1.6, j * 1.2, .3), (i * 1.6, j * 1.2, 3.1)], .13, "wood_red", 9)
            b.beam((i * 1.6, -1.5, 2.85), (i * 1.6, 1.5, 2.85), .13, .2, "wood"); b.beam((i * 1.0, -1.35, .32), (i * .6, -.6, 1.3), .13, .13, "wood"); b.beam((i * 1.0, .15, .32), (i * .6, -.6, 1.3), .13, .13, "wood")
        b.beam((-1.9, -1.2, 2.95), (1.9, -1.2, 2.95), .13, .22, "wood"); b.beam((-1.9, 1.2, 2.95), (1.9, 1.2, 2.95), .13, .22, "wood")
        with b.at(0, -.6, 1.5): skin_drum(b, 1.05, 1.6)
        roof(b, 5.0, 4.2, 3.05, 1.35, gable=.85, lift=.45); horns(b, 0, -1.45, 2.75, .9)
        for q in (-1, 1): bell(b, q * 2.15, -1.8, 2.95, .8)
    return b.done()


def bell(b, x, y, z, s=1.0):
    """Small bronze wind bell with a tongue, hanging from z."""
    b.tube([(x, y, z), (x, y, z - .10 * s)], .01, "iron", 4)
    with b.at(x, y, z - .10 * s, 0, s): b.lathe([(.13, -.30), (.105, -.24), (.085, -.10), (.05, -.02), (.02, 0)], "gold", 10); b.tube([(0, 0, -.25), (0, 0, -.42)], .008, "iron", 4); b.box(-.05, -.006, -.56, .05, .006, -.42, "cloth_red")


PALETTE.update({"fir_trunk": ((.080, .054, .037), .75), "ochre": ((.44, .245, .060), .7), "ochre_dark": ((.21, .100, .030), .75), "relief": ((.135, .135, .150), .9)})


def carved_bird(b, z, k=1.0, turn=.0):
    """Golden pheasant carved in wood on the pole's top, wings spread, long tail behind; turn 0 faces -Y."""
    def feather(p, d, L, w, tone, droop=.0):
        p, d = Vector(p), Vector(d).normalized(); o = d.cross(Vector((0, 0, 1))).normalized() * w / 2; q = lambda u: p + d * L * u - Vector((0, 0, droop * L * u * u))
        b.add([q(0) - o * .7, q(0) + o * .7, q(.5) + o, q(.85) + o * .8, q(1), q(.85) - o * .8, q(.5) - o], [(0, 1, 2, 6), (6, 2, 3, 5), (5, 3, 4)], tone)
    with b.at(0, 0, z, turn, k):
        b.tube([(0, .36, .20), (0, .20, .17), (0, .02, .17), (0, -.16, .23), (0, -.27, .37), (0, -.31, .52), (0, -.36, .60), (0, -.44, .60)], [.03, .11, .155, .150, .095, .066, .082, .060], "ochre", 10); b.tube([(0, -.47, .595), (0, -.60, .55)], [.042, .005], "ochre_dark", 6)
        for e in (-1, 1): b.at(e * .062, -.42, .625); b.blob(.018, "char", 1, 0, 1); b.stack.pop(); b.tube([(e * .05, .02, .02), (e * .05, -.02, .12)], .03, "ochre_dark", 5)
        for i in range(3): b.tube([(0, -.36 + .05 * i, .66), (0, -.25 + .07 * i, .80 - .05 * i), (0, -.14 + .08 * i, .80 - .08 * i)], [.022, .018, .004], "ochre_dark", 4)
        for e in (-1, 1):
            arm = lambda u: Vector((e * (.10 + .62 * u), -.10 - .07 * math.sin(u * math.pi), .27 + .30 * u + .05 * math.sin(u * math.pi))); b.tube([arm(j / 5) for j in range(6)], [.075, .066, .056, .046, .036, .022], "ochre", 7)
            for j in range(11): u = j / 10; v = u ** 1.6; feather(arm(u) + Vector((0, .02, -.012 * (j % 2))), (e * (.10 + 1.0 * v), 1.0 - .72 * v, -.10 + .34 * v), .36 + .16 * u, .115, "ochre_dark" if j % 2 else "ochre", .06)
            for j in range(6): u = j / 6; feather(arm(u) + Vector((0, .0, .045)), (e * (.10 + .4 * u), 1, -.12), .17, .13, "ochre")
        for x, L in ((-.09, .62), (.09, .62), (0, .92)): feather((x, .26, .20), (x * 1.6, 1, .42), L, .11, "ochre" if x else "ochre_dark", .30)


def dragon_head(b, eye="gold"):
    """Carved head on the end of a neck at the origin, facing -Y: long snout, open jaw, swept horns, mane, whiskers."""
    b.tube([(0, .06, -.05), (0, -.05, .03), (0, -.15, .09), (0, -.25, .07), (0, -.36, .035), (0, -.44, .035)], [.085, .092, .100, .080, .062, .050], "ochre", 9); b.tube([(0, -.10, -.02), (0, -.24, -.075), (0, -.36, -.085)], [.060, .042, .018], "ochre_dark", 7); b.tube([(0, -.16, .0), (0, -.40, -.035)], [.03, .010], "cloth_red", 5)
    for e in (-1, 1):
        b.at(e * .034, -.44, .075); b.blob(.026, "ochre", 1, 0, 1); b.stack.pop(); b.at(e * .072, -.21, .135); b.blob(.030, eye, 1, 0, 1); b.stack.pop(); b.tube([(e * .02, -.27, .155), (e * .09, -.20, .185), (e * .13, -.11, .16)], [.016, .026, .006], "ochre_dark", 5)
        b.tube([(e * .05, -.10, .16), (e * .14, -.02, .22), (e * .20, .09, .27), (e * .19, .20, .34)], [.036, .034, .022, .004], "ochre", 6)
        for j in range(4): b.tube([(e * .075, -.05, .10 - .05 * j), (e * (.21 - .02 * j), .08 + .02 * j, .13 - .075 * j)], [.042, .004], "ochre_dark", 5)
        b.tube([(e * .045, -.42, .03), (e * .17, -.52, -.03), (e * .28, -.46, -.18)], [.014, .010, .003], "ochre", 4)


def lusheng_pole(s, t, z, h=5.2, seed=0, turn=0.0, glow=None, broken=False, r=.19):
    """Pole of a Miao drum ground: dark fir trunk on a round stone with the sun of a drum face, a carved dragon winding up it, buffalo horns across the middle, indigo wraps, silver plates, a bird with spread wings on top.
    broken: snapped above the dragon's lower coils, the horns slid down to its foot. glow: light running along the dragon."""
    rn = random.Random(seed + 131); b = Build("lusheng_pole"); top = h * .5 if broken else h; R = lambda zz: r * (1.06 - .36 * zz / h); k = clamp(h / 5, .8, 1.1); zh = h * .70; ring = lambda q, zz, n=20: [(math.cos(i * math.tau / n) * q, math.sin(i * math.tau / n) * q, zz) for i in range(n + 1)]
    def wrap(z0, z1, tails=0):
        b.lathe([(R(z0) + .02, z0), (R(z0) + .045, z0 + .03), (R(z1) + .045, z1 - .03), (R(z1) + .02, z1)], "indigo", 14)
        for zz in (z0 + .02, z1 - .02): b.tube(ring(R(zz) + .05, zz), .022, "ochre", 5, False)
        for e in (-1, 1) if tails else ():  # loose ends of the cloth
            p = [Vector((e * (R(z0) * .75 + .16 * u * u), -R(z0) * .75 - .10 * math.sin(u * 2.4), z0 - tails * u)) for u in (0, .25, .5, .75, .9, 1)]
            for i, tone in enumerate(("indigo",) * 4 + ("ochre",)): b.add([p[i] - Vector((.075, 0, 0)), p[i] + Vector((.075, 0, 0)), p[i + 1] + Vector((.085, 0, 0)), p[i + 1] - Vector((.085, 0, 0))], [(0, 1, 2, 3)], tone)
    def crescent():
        with b.at(0, 0, 0, 0, 1, math.pi / 2):  # drawn flat, up is +Y
            for e in (-1, 1): b.tube([(e * x, y, 0) for x, y in ((.06, .01), (.26, -.03), (.48, -.01), (.68, .08), (.84, .23), (.92, .42), (.92, .62), (.84, .80), (.70, .95))], [.092, .092, .086, .078, .068, .056, .042, .026, .004], "bone", 10); b.tube([(e * .16, -.012, 0), (e * .27, -.026, 0)], .102, "silver", 10)
            b.lathe([(.20, .06), (.20, .10), (.16, .13)], "silver", 20); b.at(0, 0, .135); emblem(b, "star", .17, "ochre_dark", .016); b.stack.pop()
    with b.at(*st(s, t), z, C + turn, 1, rn.uniform(-.02, .02), rn.uniform(-.02, .02)):
        b.lathe([(.78, -1.3), (.78, -.06)], "slate", 18); b.lathe([(.88, -.07), (.97, -.05), (.97, .16), (.92, .22)], "stone", 30); b.lathe([(.50, .2), (.50, .38), (.45, .43)], "stone_pale", 26); b.tube(ring(.86, .225, 30), .016, "stone_dark", 4, False)
        for row in range(4):  # courses of blocks, seen where the ground falls away
            for i in range(9): a = (i + .5 * (row % 2)) * math.tau / 9; q = .90 + rn.uniform(-.025, .025); arc = [a + .03 + (math.tau / 9 - .06) * j / 3 for j in range(4)]; tone = ("stone", "stone_dark", "stone", "stone_pale")[rn.randrange(4)]; b.prism([(math.cos(x) * q, math.sin(x) * q) for x in arc] + [(math.cos(x) * .7, math.sin(x) * .7) for x in arc[::-1]], -.34 - .29 * row, -.075 - .29 * row, tone, tone)
        b.tube(ring(.62, .225, 24), .012, "stone_dark", 4, False)
        b.tube([(0, 0, .3), (0, 0, top)], [R(0), R(top)], "fir_trunk", 14); wrap(.56, .84)
        # the dragon: tail low, head out to the front under the horns
        turns = 1.3 if broken else 2.3; z0 = 1.12 if broken else .98; z1 = top - .10 if broken else h * .52; n = round(turns * 22); at = lambda u, q=.0: Vector((math.cos(-math.pi / 2 - (1 - u) * turns * math.tau), math.sin(-math.pi / 2 - (1 - u) * turns * math.tau), 0)) * (R(z0 + (z1 - z0) * u) + .08 + q) + Vector((0, 0, z0 + (z1 - z0) * u + .05 * math.sin(u * 17)))
        thick = lambda u: .022 + .088 * min(1, u * 3.2) ** .8; b.tube([at(i / n) for i in range(n + 1)], [thick(i / n) for i in range(n + 1)], "ochre", 9)
        for i in range(2, n - 1): u = i / n; p = Vector((0, 0, thick(u) * .5)); b.add([at(u - .5 / n, thick(u) * .7) + p, at(u + .5 / n, thick(u) * .7) + p, at(u + .1 / n, thick(u) + .085) + p * 1.6], [(0, 1, 2)], "ochre_dark")
        for u in [1 - a / (turns * math.tau) for a in (.75, 5.5, 7.0, 11.8)]:  # legs, gripping the trunk
            if u > .15: p, o = at(u, -.03), at(u + .03, -.03) - at(u - .03, -.03); o.z = 0; o.normalize(); b.tube([p, p + o * .10 - Vector((0, 0, .14)), p + o * .04 - Vector((0, 0, .27))], [.05, .035, .025], "ochre", 6); [b.tube([p + o * .04 - Vector((0, 0, .26)), p + o * (.04 + .07 * e) - Vector((0, 0, .36))], [.016, .004], "bone", 4) for e in (-1, 0, 1)]
        if glow: b.tube([at(i / n, thick(i / n) * .75) + Vector((0, 0, thick(i / n) * .75)) for i in range(4, n + 1)], .020, glow, 5); lamp(b, 0, -.5, z1, "rune")
        if broken:
            for i in range(9): a = i * .7; b.tube([(math.cos(a) * r * .55, math.sin(a) * r * .55, top - .15), (math.cos(a) * r * .62, math.sin(a) * r * .62, top + rn.uniform(.08, .5))], [r * .38, .006], "char" if i % 3 == 1 else "wood_pale", 5)
            with b.at(.10, -.40, .56, .15, .82, -.18, .30): crescent()
        else:
            p = at(1); b.tube([p, p + Vector((.02, -.08, .05)), p + Vector((.04, -.16, .14))], [.11, .115, .12], "ochre", 9)
            with b.at(p.x + .04, p.y - .14, p.z + .16, .30, 1.35): dragon_head(b, glow or "gold")
            with b.at(0, -R(zh) - .03, zh, 0, k): crescent()
            wrap(zh - .40, zh - .14, .8 * k)
            for i in range(12): a = i * math.tau / 12; o = Vector((-math.sin(a), math.cos(a), 0)) * .032; p = Vector((math.cos(a), math.sin(a), 0)) * (R(zh) + .10); b.add([p - o * .5 + Vector((0, 0, zh - .16)), p + o * .5 + Vector((0, 0, zh - .16)), p + o * 1.3 + Vector((0, 0, zh - .33)), p + Vector((0, 0, zh - .38)), p - o * 1.3 + Vector((0, 0, zh - .33))], [(0, 1, 2, 3, 4)], "silver")
            b.tube(ring(R(zh) + .07, zh - .15), .026, "silver", 5, False); wrap(h * .86, h * .86 + .22); b.lathe([(R(top) + .02, top - .10), (.20, top - .03), (.20, top + .02), (.12, top + .06)], "ochre", 16); carved_bird(b, top + .04, .86 * k, .55 * (-1) ** seed)
    return b.done()


BOLT = ((-.10, 1), (-.46, -.10), (-.05, -.10), (-.26, -1), (.48, .24), (.07, .24), (.36, 1))  # lightning sign, a filled outline


def bolt_stone(s, t, z, h=1.6, seed=0, glow="rune", turn=0.0, stone="crag"):
    """Standing stone with a lightning mark burning in it."""
    r = random.Random(seed + 141); b = Build("bolt_stone")
    with b.at(*st(s, t), z - .25, C + turn + r.uniform(-.2, .2), 1, r.uniform(-.08, .08), r.uniform(-.08, .08)):
        w, d = h * .30, h * .17; prof = [(1.05, 0), (1.0, .25), (.95, .5), (.82, .75), (.55, .93), (.22, 1.0)]; vs = []
        for q, up in prof: vs += [(-w * q + r.uniform(-.04, .04), -d * (.6 + .4 * q), h * 1.1 * up), (w * q + r.uniform(-.04, .04), -d * (.6 + .4 * q), h * 1.1 * up + r.uniform(-.06, .06)), (w * q, d, h * 1.1 * up), (-w * q, d, h * 1.1 * up)]
        b.add(vs, [(4 * k + i, 4 * k + (i + 1) % 4, 4 * k + 4 + (i + 1) % 4, 4 * k + 4 + i) for k in range(5) for i in range(4)] + [(20, 21, 22, 23)], stone)
        for q, m, y in ((1.22, "char", -d - .025), (1, glow, -d - .04)): b.add([(u * h * .27 * q, y, h * (.60 + v * .29 * q)) for u, v in BOLT], [tuple(range(7))], m)
        lamp(b, 0, -.5, h * .6, "rune")
    return b.done()


def strips(b, x, y, z, L=1.1, material="talisman", w=.15, r=random, a=0.0):
    """Paper slip hanging from z, blank, with a red hem."""
    n = 5; d = Vector((math.cos(a), math.sin(a), 0)); o = Vector((-d.y, d.x, 0)); k = r.uniform(.4, 1.4); vs = []
    for i in range(n + 1): q = i / n; c = Vector((x, y, z - L * q)) + o * .10 * math.sin(q * 3 * k) * q * L; vs += [c - d * w / 2, c + d * w / 2]
    fs = [(2 * i, 2 * i + 1, 2 * i + 3, 2 * i + 2) for i in range(n)]
    for part, tone in ((fs[:-1], material), (fs[-1:], "cloth_red")): b.add(vs, part + [f[::-1] for f in part], tone)


def talisman_pole(s, t, z, h=4.0, seed=0, turn=0.0, n=5):
    """Leaning pole, cross-arm with paper slips, straw knot, cloth streamer."""
    r = random.Random(seed + 151); p = Build("talisman_pole"); lx, ly = r.uniform(-.25, .25), r.uniform(-.1, .1); x, y = st(s, t)
    with p.at(x, y, z, C + turn, 1, ly * .3, lx * .3):
        p.tube([(0, 0, -.3), (0, 0, h)], [.085, .055], "wood", 7); p.beam((-.85, 0, h - .35), (.85, 0, h - .35 + lx * .3), .07, .08, "wood_dark"); p.tube([(-.1, 0, h - .35), (.1, 0, h - .35)], .12, "straw", 7)
        for i in range(5):
            with p.at(r.uniform(-.35, .35), r.uniform(-.35, .35), .02): p.blob(r.uniform(.14, .22), "crag", .7, .4, 1)
        bell(p, .82, 0, h - .4, .7)
    p.done(); b = Build("banner_talisman")
    with b.at(x, y, z, C + turn, 1, ly * .3, lx * .3):
        for i in range(n): strips(b, -.7 + 1.3 * i / max(1, n - 1), -.02, h - .4, r.uniform(.8, 1.5), "talisman" if i % 3 != 2 else "cloth_pale", .17, r)
        strips(b, 0, -.09, h - .1, 2.0, "cloth_red", .2, r)
    return b.done(block=False)


def talisman_rope(p0, p1, seed=0, gap=.5, sag=.7, material="talisman"):
    """Straw rope between two points (s, t, z) with slips."""
    r = random.Random(seed + 161); b = Build("banner_rope"); a, c = Vector((*st(*p0[:2]), p0[2])), Vector((*st(*p1[:2]), p1[2])); L = (c - a).length; f = lambda q: a.lerp(c, q) - Vector((0, 0, sag * 4 * q * (1 - q)))
    b.tube([f(k / 16) for k in range(17)], .028, "straw", 5); ang = math.atan2(c.y - a.y, c.x - a.x)
    for i in range(1, int(L / gap)): q = i * gap / L; p = f(q); strips(b, p.x, p.y, p.z, r.uniform(.45, .85), material if i % 4 else "cloth_red", .14, r, ang)
    return b.done(block=False)


def torn_rope(b, pts, seed=0, q=.045):
    """Limp straw rope of two twisted strands along world points, paper slips on it as long as it hangs, frayed at its end."""
    r = random.Random(seed + 171); p = [Vector(x) for x in pts]
    for _ in range(2): p = [p[0]] + [v for a, c in zip(p, p[1:]) for v in (a.lerp(c, .25), a.lerp(c, .75))] + [p[-1]]
    fine = [a.lerp(c, k / 3) for a, c in zip(p, p[1:]) for k in range(3)] + [p[-1]]; way = 0; strand = ([], [])
    for a, c in zip(fine, fine[1:] + [fine[-1] * 2 - fine[-2]]):
        d = (c - a); way += d.length; u = d.normalized(); v = u.cross(Vector((.3, .5, .8))).normalized(); w = u.cross(v)
        for e, line in zip((0, math.pi), strand): line.append(a + (v * math.cos(way * 9 + e) + w * math.sin(way * 9 + e)) * q * .7)
    for line, tone in zip(strand, ("straw", "ochre")): b.tube(line, q, tone, 6)
    for k in range(7): b.tube([p[-1], p[-1] + (p[-1] - p[-2]).normalized() * r.uniform(.15, .35) + Vector((r.uniform(-.14, .14), r.uniform(-.14, .14), .02))], [.018, .004], "straw", 4)
    side = Vector((math.cos(C), math.sin(C), 0)); low = p[-1].z; e = 1; next_z = p[0].z - .25
    for x in fine:
        if x.z < next_z and x.z > low + .7: y = x + side * .17 * e; b.tube([x, y + Vector((0, 0, .02))], .015, "straw", 3); strips(b, *y, .62, "talisman", .24, r, C); next_z -= .42; e = -e


def chain(b, pts, size=.13, material="iron"):
    """Links along a line of world points."""
    pts = [Vector(p) for p in pts]; seg = [(q - p).length for p, q in zip(pts, pts[1:])]; total = sum(seg); n = int(total / (size * 1.55))
    for i in range(n):
        d = (i + .5) * total / n; k = 0
        while k < len(seg) - 1 and d > seg[k]: d -= seg[k]; k += 1
        c = pts[k].lerp(pts[k + 1], d / seg[k]); u = (pts[k + 1] - pts[k]).normalized(); v = u.cross(Vector((0, 0, 1))); v = v.normalized() if v.length > .1 else Vector((1, 0, 0)); w = u.cross(v); v = v if i % 2 else w
        b.tube([c + u * math.cos(j * math.tau / 10) * size + v * math.sin(j * math.tau / 10) * size * .62 for j in range(11)], size * .24, material, 5, False)


def pillar_shaft(b, r, top, rn, broken=False, glow="rune"):
    """The casting itself, standing on z = .68: flared foot, rows of studs between bands, a lightning groove down the front, iron collars for the chains."""
    b.lathe([(r * 1.25, .68), (r * 1.2, .9), (r, 1.0), (r * .94, top - (.55 if broken else .4))] + ([(r * 1.25, top - .2), (r * 1.4, top - .1), (r * 1.4, top)] if not broken else []), "bronze", 20); k = 1.35
    while k < top - .6:
        for e in (-.12, .12): b.tube([(math.cos(a * math.tau / 24) * r * 1.03, math.sin(a * math.tau / 24) * r * 1.03, k + e) for a in range(25)], .03, "patina", 5, False)
        for row, up in enumerate((.36, .62)):  # two rows of round studs between the bands
            for a in range(12): q = Vector((math.cos((a + .5 * row) * math.tau / 12), math.sin((a + .5 * row) * math.tau / 12), 0)); b.tube([q * r * .97 + Vector((0, 0, k + up)), q * (r + .04) + Vector((0, 0, k + up))], [.055, .035], "patina", 7)
        k += .98
    if broken:
        n = 24; a0 = rn.uniform(0, 6); torn = [top + r * (.85 * math.sin(i * math.tau / n + a0) + .45 * abs(math.sin(i * .92 + a0)) + rn.uniform(-.25, .25) - .2) for i in range(n)]  # a casting is hollow: torn off aslant, fresh along the break, dark inside
        rows = [[(math.cos(i * math.tau / n) * q, math.sin(i * math.tau / n) * q, z(i)) for i in range(n)] for q, z in ((r * .94, lambda i: top - .55), (r * .95, lambda i: torn[i]), (r * .86, lambda i: torn[i] - .02), (r * .84, lambda i: top - 1.1))]
        for low, high, tone in zip(rows, rows[1:], ("bronze", "ochre_dark", "slate")): b.add(low + high, [(i, (i + 1) % n, n + (i + 1) % n, n + i) for i in range(n)], tone)
        b.lathe([(r * .84, top - 1.12), (r * .84, top - 1.1)], "slate", n)
    b.tube([(math.cos(-1.57 + .3 * (-1) ** j) * r * 1.05, math.sin(-1.57 + .3 * (-1) ** j) * r * 1.05, 1.1 + (top - 1.8) * j / 7) for j in range(8)], .028, glow or "slate", 4, False)
    for up in ((.55, .8) if not broken else (.7,)):
        b.lathe([(r * 1.22, top * up - .1), (r * 1.22, top * up + .1)], "iron", 16)
        b.tube([(math.cos(-.9 + j * math.tau / 12) * .17, -r * 1.38, top * up - .05 + math.sin(j * math.tau / 12) * .17) for j in range(13)], .04, "iron", 6, False)


def bronze_pillar(s, t, z, h=5.0, r=.42, seed=0, broken=False, turn=0.0):
    """Cast pillar on a stepped plinth with a small bronze drum on top."""
    rn = random.Random(seed + 171); b = Build("bronze_pillar"); top = h * (.6 if broken else 1)
    with b.at(*st(s, t), z, C + turn, 1, rn.uniform(-.03, .05), rn.uniform(-.05, .05)):
        plinth(b, ((r * 2.4, -.5, .28), (r * 1.95, .26, .56), (r * 1.55, .55, .70))); pillar_shaft(b, r, top, rn, broken); lamp(b, 0, -.6, top * .55, "rune")
        if not broken: b.at(0, 0, top); drum_body(b, r * 1.55); b.stack.pop()
    return b.done()


def bonfire(s, t, z, size=1.0, seed=0):
    """Festival pyre: leaning logs, tall flames, ember bed, stone ring."""
    r = random.Random(seed + 181); b = Build("bonfire")
    with b.at(*st(s, t), z, 0, size):
        for i in range(17):
            a = i * math.tau / 17
            with b.at(math.cos(a) * 1.75, math.sin(a) * 1.75, .10, a): b.blob(.29, "stone_dark" if i % 3 else "stone", .75, .35, 2)
        b.lathe([(1.5, .02), (1.2, .12), (.4, .30)], "char", 18)
        for i in range(30): a, d = r.uniform(0, 6.3), 1.35 * math.sqrt(r.random()); b.at(math.cos(a) * d, math.sin(a) * d, .14 + .16 * (1 - d / 1.35)); b.blob(r.uniform(.06, .13), "ember", .7, .4, 1); b.stack.pop()
        for i in range(15): a = i * 2.4; e = r.uniform(.95, 1.3); b.tube([(math.cos(a) * e, math.sin(a) * e, .02), (math.cos(a + .25) * .12, math.sin(a + .25) * .12, r.uniform(1.7, 2.3))], [.12, .08], "bark" if i % 3 else "char", 7)
        for i in range(24):  # tongues of flame
            a, d = i * 2.4, .85 * math.sqrt((i + .5) / 24); hh = (3.4 - 2.2 * d) * r.uniform(.75, 1.1); w = r.uniform(.17, .30); ph = r.uniform(0, 6)
            b.tube([(math.cos(a) * d * (1 - .55 * k / 7) + .13 * math.sin(ph + k * 1.1) * k / 7, math.sin(a) * d * (1 - .55 * k / 7) + .13 * math.cos(ph + k * 1.3) * k / 7, .25 + hh * k / 7) for k in range(8)], [w * v for v in (.6, 1, 1.05, .9, .68, .45, .22, .02)], "flame" if i % 3 else "ember", 7)
        lamp(b, 0, 0, 1.4, "fire")
    o = b.done(); light(s, t, z + 1.9 * size, (1, .46, .14), 1500 * size, 1.0); return o


def log(b, L, q, r, limbs=0, torn=False, moss=0):
    """Trunk lying along local x, radius q: bark ridges, a sawn butt with its rings, stumps of limbs, a torn far end, moss on its back."""
    n = 8; c = [Vector(((k / n - .5) * L, q * .4 * math.sin(k * .8 + L), 0)) for k in range(n + 1)]; w = [q * (1.12 - .34 * k / n) * (1 + .06 * math.sin(k * 2.3)) for k in range(n + 1)]; b.tube(c, w, "bark", 10)
    for i in range(10): a = i * .628 + r.uniform(-.2, .2); b.tube([p + Vector((0, math.cos(a + .1 * k), math.sin(a + .1 * k))) * u * .95 for k, (p, u) in enumerate(zip(c, w))], q * .13, "bark_roof", 4)
    for e, u in ((0, w[0]),) if torn else ((0, w[0]), (-1, w[-1])):
        for k, tone in enumerate(("wood_pale", "wood", "wood_pale")): x = (.02 + .012 * k) * (1 if e else -1); b.tube([c[e], c[e] + Vector((x, 0, 0))], u * (.9 - .3 * k), tone, 10)
    for k in range(8 if torn else 0): a = k * .8; p = c[-1] + Vector((-.05, math.cos(a) * q * .45, math.sin(a) * q * .45)); b.tube([p, p + Vector((q * r.uniform(.8, 2.4), 0, 0))], [q * .28, .01], "wood_pale" if k % 3 else "char", 4)
    for k in range(limbs):
        j, a = 2 + (3 * k) % 5, r.uniform(.5, 1.1) if k % 2 else r.uniform(2.0, 2.7); d = Vector((r.uniform(.2, .7), math.cos(a), math.sin(a))) * q; e = c[j] + d * r.uniform(2.6, 4.2); b.tube([c[j], c[j] + d * 1.6, e], [q * .46, q * .34, q * .24], "bark", 7); b.tube([e, e + d * .5], [q * .2, .01], "wood_pale", 4)
    for k in range(moss):
        j = 1 + (2 * k) % (n - 1)
        with b.at(c[j].x + r.uniform(-.1, .1), c[j].y + r.uniform(-.4, .4) * q, w[j] * .78, r.uniform(0, 3)): b.blob(q * r.uniform(.7, 1.1), "moss", .32, .45, 2, k + 1)


def log_seats(h, *seats):
    """Logs to sit on around a fire: (s, t, angle)."""
    b = Build("logs"); r = random.Random(5)
    for s, t, a in seats:
        with b.at(*st(s, t), h(s, t) + .18, C + a): log(b, 1.6, .18, r)
    b.done()


def light(s, t, z, colour, power, radius=.5):
    """Extra glow in the scene, for fires and burning runes."""
    L = bpy.data.lights.new("glow", "POINT"); L.energy, L.color, L.shadow_soft_size = power, colour, radius; o = bpy.data.objects.new("glow", L); o.location = (*st(s, t), z); bpy.context.scene.collection.objects.link(o)


def log_gate(s, t, z, turn=0.0, w=3.4, h=3.6, seed=0):
    """Stockade gate: two carved posts, crossed beams under a little bark roof, buffalo skull, eave bells."""
    b = Build("log_gate")
    with b.at(*st(s, t), z, C + turn):
        for q in (-1, 1):
            b.tube([(q * w / 2, 0, -.4), (q * w / 2, 0, h + .5)], [.24, .19], "wood", 10); b.tube([(q * w / 2, .9, -.3), (q * w / 2, 0, h * .7)], .10, "wood_dark", 7)
            for zz, e, c, k in ((1.0, .42, "indigo", .25), (.95, .06, "ochre", .27), (1.41, .06, "ochre", .27)): b.tube([(q * w / 2, 0, zz), (q * w / 2, 0, zz + e)], k, c, 12)
        b.beam((-w / 2 - .7, 0, h - .35), (w / 2 + .7, 0, h - .35), .22, .28, "wood"); b.beam((-w / 2 - .4, 0, h - .95), (w / 2 + .4, 0, h - .95), .14, .18, "wood_dark")
        for k in range(5): x = -w / 2 + w * (k + .5) / 5; b.beam((x, 0, h - .9), (x, 0, h - .45), .08, .08, "wood")
        bark_roof(b, w + 1.9, 2.1, h + .05, .75, seed, False); horns(b, 0, -.22, h - .5, 1.3)
        for i in (-2, -1, 1, 2): bell(b, i * (w + 1.4) / 4, -.92, h + .02, .95)
    return b.done()


def falls_material():
    """Water that is teal where the attribute white is 0 and broken white where it is 1."""
    m = bpy.data.materials.new("falls"); m.use_nodes = True; nt, L = m.node_tree, m.node_tree.links.new; b = nt.nodes["Principled BSDF"]; att, ramp = nt.nodes.new("ShaderNodeAttribute"), nt.nodes.new("ShaderNodeValToRGB")
    att.attribute_name = "white"; e = ramp.color_ramp.elements; e[0].color, e[1].color = (*PALETTE["water"][0], 1), (.84, .92, .95, 1); q = e.new(.40); q.color = (.13, .33, .41, 1)
    L(att.outputs["Fac"], ramp.inputs[0]); L(ramp.outputs[0], b.inputs["Base Color"]); L(ramp.outputs[0], b.inputs["Emission Color"]); b.inputs["Emission Strength"].default_value = .08; rough = nt.nodes.new("ShaderNodeMapRange"); rough.inputs[3].default_value, rough.inputs[4].default_value = PALETTE["water"][1], .5
    L(att.outputs["Fac"], rough.inputs[0]); L(rough.outputs[0], b.inputs["Roughness"])


def waterfall(line, h, level, lip, foot, w=2.0, grow=.05, seed=0):
    """Water leaving a pool over its lip: a teal tongue that turns white as it drops, strikes the ledges of the ground h on its way, tears open and thins out down to height foot.
    line: s, t points of its course, from the pool outwards; level: the pool's surface; lip: metres along the line to where the pool ends."""
    falls_material(); r = random.Random(seed + 211); length = sum(math.dist(p, q) for p, q in zip(line, line[1:]))
    def at(u):
        for p, q in zip(line, line[1:]):
            d = math.dist(p, q)
            if u <= d: break
            u -= d
        k = min(1, u / d); return p[0] + (q[0] - p[0]) * k, p[1] + (q[1] - p[1]) * k, (q[0] - p[0]) / d, (q[1] - p[1]) / d
    u, z, v, arc, path, hits, du = 0, level, 0, -lip, [], [], .02
    while z > foot and u < length:  # free fall at 1.3 m/s outwards, checked by the rock below
        s, t, ds, dt = at(u); path.append((arc, s, t, z, ds, dt)); u += du; z0 = z
        if u > lip:
            v += 9.8 * du / 1.3; z -= v * du / 1.3; floor = h(*at(u)[:2]) + .16
            if z < floor:
                if v > 3.5 and (not hits or arc - hits[-1][0] > 1.5): hits.append((arc, s, t, floor))
                z, v = min(floor, z0), 0
        arc += math.hypot(du, z - z0)
    rows = [path[0]]
    for p in path:
        if p[0] - rows[-1][0] > .06: rows.append(p)
    half = lambda a: w / 2 * (1 - .28 * ease(-.2, 2.2, a) + grow * max(0, a - 2)); burst = lambda a: max([math.exp(-((a - b[0]) / (.25 if a < b[0] else .8)) ** 2) for b in hits] or [0])
    def on(p, x, out=0.0, up=0.0):
        a, s, t, z, ds, dt = p; q = half(a) * x * (1 + .26 * ease(0, 2, a) * nz(a * .8, 7 * (x > 0) + 2, 1, seed)); s, t = s - dt * q + ds * out, t + ds * q + dt * out
        return (*st(s, t), max(z + up, h(s, t) + .04))
    cols, verts, white, faces = 60, [], [], []
    for p in rows:
        a = p[0]; k = ease(0, 1.5, a)
        for i in range(cols + 1):
            x = 2 * i / cols - 1; streak = nz(x * 4.4 + .7 * nz(a * .3, 2), a * .26, 1, seed + 3) + .6 * nz(x * 12, a * .55, 1, seed + 5)
            verts.append(on(p, x, k * (.12 * nz(x * 3.1, a * .3, 1, seed + 6) + .05 * nz(x * 9, a * .7, 1, seed + 7)), .09 * (1 - x * x) * (.3 + .7 * k))); white.append(clamp((.10 + .3 * streak) * ease(-lip, 0, a) + .62 * k + .75 * k * streak + .5 * burst(a)))
            torn = burst(a) < .35 and (streak < -.95 + .5 * ease(1.5, 4, a) or abs(x) > 1 - .3 * k * (.5 + nz(a * 1.1, 3 * (x > 0) + x, 1, seed + 8)))
            if i < cols and p is not rows[-1] and not torn: j = len(verts) - 1; faces.append((j, j + 1, j + cols + 2, j + cols + 1))
    b = Build("water_fall"); b.add(verts, faces, "falls", True); o = b.done(block=False); o.visible_shadow = False; o.data.attributes.new("white", "FLOAT", "POINT").data.foreach_set("value", white)
    b = Build("water_spray"); fall = [p for p in rows if p[0] > .6]
    for i in range(12):  # thicker threads in front of the sheet
        x = r.uniform(-.8, .8); k = r.randint(0, len(fall) // 2); run = fall[k:k + r.randint(24, 80)][::4]; q = r.uniform(.016, .036)
        if len(run) > 2: b.tube([on(p, x + .07 * math.sin(p[0] * 1.9 + i), .07, .02) for p in run], [q * math.sin(math.pi * (.06 + .88 * j / (len(run) - 1))) for j in range(len(run))], "foam", 6)
    for a, s, t, z in hits:
        n = half(a) * 1.15
        for i in range(int(16 * w)): b.at(*st(s + r.uniform(-n, n), t + r.uniform(-.35, .15)), z + r.uniform(-.06, .16)); b.blob(r.uniform(.07, .20), "foam", r.uniform(.6, .9), .5, 2); b.stack.pop()
        for i in range(int(34 * w)): b.at(*st(s + r.uniform(-1.1, 1.1) * n, t + r.uniform(-.5, .1)), z + .6 * r.random() ** 1.8); b.blob(r.uniform(.015, .035), "foam", 1, .3, 1); b.stack.pop()
    b.done(block=False).visible_shadow = False; b = Build("rock_ledge")
    for a, s, t, z in hits:  # wet stones the water parts on
        for x, q in ((-1.12, .62), (.30, .34), (1.16, .56)): b.at(*st(s + x * half(a), t - .10), z - q * .45, r.uniform(0, 6)); chunk(b, q, r.uniform(.9, 1.2), r, "wet_rock", .8); b.stack.pop()
    b.done(); return hits


PALETTE["slate"] = ((.045, .042, .060), .7); PALETTE["wet_rock"] = ((.075, .082, .088), .35)
PALETTE.update({"foam": ((.80, .88, .92), .5), "foam_blue": ((.36, .58, .68), .3)})


def cliff(d, depth, width, s, t):
    """How far the ground has dropped d metres beyond an edge: broken ledges, not a ramp."""
    q = clamp((d + .9 * nz(s, t, .32, 7) + .35 * nz(s, t, 1.1, 8)) / width) * 4; k = min(int(q), 3); return depth * (k + ease(.25, .95, q - k)) / 4


STONES = []  # s, t, radius of every rock crags has set


def crags(name, h, ok, n=60, seed=0, size=(.8, 1.7), box=(-24, -40, 24, 30), keep=lambda s, t, top: True):
    """Buttresses of split rock standing out of a cliff face wherever ok(s, t), smaller ones leaning on the big ones, rubble banked against their downhill flanks. keep(s, t, top) leaves out rocks that would only graze the cloud."""
    r, r2 = random.Random(seed + 221), random.Random(seed + 77); b, void = Build("rock_" + name), Build("void")
    for s, t in spread(n, seed, ok, box):
        q = r.uniform(*size) * r.uniform(.7, 1)
        for k in range(r.choice((1, 2, 2, 3))):
            u, v, p, tall = (s, t, q, r.uniform(1.0, 1.9)) if not k else (s + r.gauss(0, .9) * q, t + r.gauss(0, .7) * q, q * r.uniform(.4, .7), r.uniform(.8, 1.7)); z = h(u, v) - p * .35
            with b.at(*st(u, v), z, r.uniform(0, 6), 1, r.uniform(-.1, .1), r.uniform(-.1, .1)): chunk(b if keep(u, v, z + p * tall) else void, p, tall, r, root=rooted(h, u, v, p, z - p * tall))
            STONES.append((u, v, p))
        down = math.atan2(h(s, t - .4) - h(s, t + .4), h(s - .4, t) - h(s + .4, t))
        for a in (-1.25, -.75, .1, .7, 1.2):
            p, d = q * r2.uniform(.22, .46), q * r2.uniform(.95, 1.2); u, v = s + math.cos(down + a) * d, t + math.sin(down + a) * d; tall = r2.uniform(.6, 1.0); z = h(u, v) + p * .1; root = rooted(h, u, v, p, z - p * tall)
            if root > .4: continue  # too steep to hold a loose stone
            with b.at(*st(u, v), z, r2.uniform(0, 6), 1, r2.uniform(-.2, .2), r2.uniform(-.2, .2)): chunk(b if keep(u, v, z + p * tall) else void, p, tall, r2, root=root)
    return b.done()


def bare_faces(name, h, ok, seed=0, size=(.55, 1.9), n=3500, box=(-34, -40, 40, 40), slope=1.2):
    """Rock on every steep stretch facing the camera that crags has left open: above smooth steep ground a rock seems to hang like a tooth."""
    r = random.Random(seed + 31); b = Build("rock_" + name)
    def steep(s, t):
        x, y = st(s, t); z = h(s, t); return h(*ts(x - .25, y + .25)) > z - .05 and math.hypot(h(s + .3, t) - h(s - .3, t), h(s, t + .3) - h(s, t - .3)) > .6 * slope
    for s, t in spread(n, seed + 9, lambda s, t: ok(s, t) and steep(s, t), box):
        if any(math.hypot(s - u, t - v) < .66 * q for u, v, q in STONES): continue
        p, tall = size[0] + (size[1] - size[0]) * r.random() ** 2, r.uniform(1.0, 1.7); z = h(s, t) - p * .35; STONES.append((s, t, p))
        with b.at(*st(s, t), z, r.uniform(0, 6), 1, r.uniform(-.1, .1), r.uniform(-.1, .1)): chunk(b, p, tall, r, root=rooted(h, s, t, p, z - p * tall))
    return b.done()


def deck(s, t, z, turn, length, width):
    """Unseen walking surface: the gaps between a kit bridge's planks count as holes."""
    b = Build("deck")
    with b.at(*st(s, t), z, C + turn): b.box(-length / 2, -width / 2, -.05, length / 2, width / 2, 0, "wood")
    o = b.done(walk=True, block=False); o["ghost"] = True; return o


def spout(s, t, z, turn=0.0, L=2.4):
    """Hill spring led through a bamboo pipe into a stone trough."""
    b = Build("spout")
    with b.at(*st(s, t), z, C + turn):
        for x0, y0, x1, y1 in ((-.9, -.45, .9, -.33), (-.9, .33, .9, .45), (-.9, -.33, -.76, .33), (.76, -.33, .9, .33)): b.box(x0, y0, -.2, x1, y1, .55, "stone")
        b.tube([(0, L, 1.6), (0, 0, 1.05)], .07, "bamboo", 8)
        b.beam((-.35, .7, 0), (.1, .7, 1.25), .06, .06, "wood"); b.beam((.35, .7, 0), (-.1, .7, 1.25), .06, .06, "wood")
    w = Build("water_spring")  # the game moves what is called water
    with w.at(*st(s, t), z, C + turn): w.box(-.76, -.33, .3, .76, .33, .42, "water"); w.tube([(0, .02, 1.02), (0, -.12, .8), (0, -.16, .42)], [.04, .045, .06], "foam", 6)
    w.done(block=False); return b.done()


def spring_stone(s, t, z, turn=0.0, level=.43, hh=2.3, w=.86):
    """Spring led out of the rock through a carved ox head: old arched slab, pale head over a stone lip, one clear jet. The basin in front is the caller's, its water at z + level."""
    b = Build("spring_stone"); arch = lambda k: [(-w * k, 0), (w * k, 0), *((w * k * math.cos(a * math.pi / 12), hh - w + w * k * math.sin(a * math.pi / 12)) for a in range(13))]
    with b.at(*st(s, t), z, C + turn):
        b.box(-w - .2, -.14, -.6, w + .2, .5, level + .14, "stone")
        with b.at(0, .38, 0, 0, 1, math.pi / 2): b.prism(arch(1), 0, .38, "stone_pale", "stone"); b.prism(arch(.80), .38, .42, "slate", "stone_dark")
        with b.at(0, -.06, hh - w + .12): horns(b, 0, 0, 0, .86, "stone_pale")
        for q in (-1, 1): b.tube([(q * .11, -.02, 1.02), (q * .11, -.50, .94)], .045, "stone_pale", 6)
        b.box(-.11, -.50, .90, .11, 0, .95, "stone_pale")
        for x, y, zz, q in ((-.62, .15, hh - .28, .26), (.35, .2, hh - .03, .22), (-.9, .1, level + .16, .24), (.92, .0, level + .15, .2)):
            with b.at(x, y, zz): b.blob(q, "moss", .4, .4, 2)
    j = Build("water_spring")
    with j.at(*st(s, t), z, C + turn):
        fall = [(0, -.10, 1.0), (0, -.50, .98), (0, -.66, .86), (0, -.77, .66), (0, -.83, level)]
        for x, q, tone in ((0, .05, "foam"), (-.04, .032, "foam_blue"), (.045, .03, "foam")): j.tube([(x * (1 + .5 * k), y, zz) for k, (_, y, zz) in enumerate(fall)], [q, q, q * 1.05, q * 1.2, q * 1.6], tone, 7)
        for k in range(7):
            with j.at(math.cos(k * .9) * .13, -.83 + math.sin(k * .9) * .11, level + .02): j.blob(.07 + .02 * (k % 3), "foam", .6, .3, 2)
        for q in (.30, .54): j.tube([(math.cos(a * math.tau / 28) * q, -.83 + math.sin(a * math.tau / 28) * q * .92, level + .015) for a in range(29)], .009, "foam", 4, False)
    j.done(block=False); return b.done()


def drum_spring(s, t, z, r=1.05, turn=0.0):
    """Old bronze kettle drum set mouth up as a spring basin: a stone lip in the rock behind feeds it, it runs over at the front."""
    b = Build("drum_spring"); H = .95 * r; ring = lambda q, zz, n=32: [(math.cos(k * math.tau / n) * r * q, math.sin(k * math.tau / n) * r * q, zz) for k in range(n + 1)]
    with b.at(*st(s, t), z, C + turn):
        b.lathe([(r * .98, -.3), (r * .96, H * .05), (r * .84, H * .20), (r * .80, H * .42), (r * .84, H * .58), (r * .99, H * .70), (r * 1.04, H * .84), (r * 1.04, H), (r * .94, H), (r * .92, H * .7)], "bronze", 32)
        for zz, q in ((.09, .97), (.23, .86), (.42, .82), (.60, .88), (.75, 1.02), (.93, 1.05)): b.tube(ring(q, H * zz), r * .02, "patina", 5, False)
        for a in (-2.5, -1.95, -1.2, -.65):
            for e in (-.10, .10): b.tube([(math.cos(a + e) * r * 1.02, math.sin(a + e) * r * 1.02, H * .74), (math.cos(a + e) * r * 1.15, math.sin(a + e) * r * 1.15, H * .60), (math.cos(a + e) * r * .84, math.sin(a + e) * r * .84, H * .40)], r * .035, "patina", 5)
        for a in (.6, 2.5, -2.3, -.85):  # frogs on the rim
            with b.at(math.cos(a) * r, math.sin(a) * r, H + .05 * r, a + 1.57): b.blob(.10 * r, "patina", .8, .1, 2); b.beam((-.12 * r, 0, -.03 * r), (.13 * r, 0, .06 * r), .12 * r, .07 * r, "patina")
        rr = random.Random(4)
        for x, y, q, k in ((.1, r + .95, .95, 1.75), (-1.25, r + .45, .6, 1.2), (1.3, r + .5, .55, 1.0), (-1.5, -.2, .34, .8), (1.45, -.35, .30, .8), (-1.0, -1.1, .26, .7), (.95, -1.15, .24, .7)): b.at(x, y, q * k * .45, x); chunk(b, q, k, rr); b.stack.pop()
        for e in (-.15, .15): b.beam((e, r + .5, 1.74), (e, r * .52, 1.60), .07, .15, "stone_pale")
        b.beam((0, r + .5, 1.68), (0, r * .52, 1.54), .30, .07, "stone_pale")
    j = Build("water_spring"); L = H * .88
    with j.at(*st(s, t), z, C + turn):
        j.lathe([(r * .93, L), (r * .93, L + .01)], "water", 28)
        for x, q, tone in ((0, .05, "foam"), (-.05, .03, "foam_blue"), (.05, .03, "foam")): j.tube([(x, r * .9, 1.68), (x, r * .54, 1.62), (x * 1.3, r * .42, 1.48), (x * 1.5, r * .34, 1.24), (x * 1.8, r * .30, L)], [q, q, q, q * 1.2, q * 1.6], tone, 7)
        for k in range(6): j.at(math.cos(k * 1.05) * .12, r * .30 + math.sin(k * 1.05) * .10, L + .02); j.blob(.07 + .02 * (k % 3), "foam", .6, .3, 2); j.stack.pop()
        for q in (.28, .48): j.tube([(math.cos(a * math.tau / 28) * q, r * .28 + math.sin(a * math.tau / 28) * q * .8, L + .015) for a in range(29)], .009, "foam", 4, False)
        for x, q in ((-.05, .035), (.03, .045), (.09, .025)): j.tube([(x, -r * .93, L + .01), (x, -r * 1.0, H + .015), (x * 1.2, -r * 1.07, H * .93), (x * 1.4, -r * 1.09, .02)], [q, q, q, q * 1.3], "foam", 6)  # over the rim
    j.done(block=False); return b.done()


def drum_tower(s, t, z, turn=0.0, w=5.0, tiers=5, lit=True):
    """鼓楼: open timber hall with the village drum, tiers of tiled eaves drawing in to a pointed roof."""
    b = Build("drum_tower"); h0 = 3.6
    with b.at(*st(s, t), z, C + turn):
        b.prism([(-w / 2 - .9, -w / 2 - .9), (w / 2 + .9, -w / 2 - .9), (w / 2 + .9, w / 2 + .9), (-w / 2 - .9, w / 2 + .9)], -.6, .34, "stone_pale", "stone.block"); b.box(-1.3, -w / 2 - 1.25, -.3, 1.3, -w / 2 - .9, .17, "stone_pale")
        for i in range(4):
            for j in range(4):
                if i in (0, 3) or j in (0, 3): x, y = -w / 2 + w * i / 3, -w / 2 + w * j / 3; b.tube([(x, y, .34), (x, y, h0 + .5)], .15, "wood_red", 10)
        for i in (-1, 1):
            for j in (-1, 1): b.tube([(i * .95, j * .95, .34), (i * .8, j * .8, h0 + tiers * 1.0)], .17, "wood", 10)
        for q in range(4):
            with b.at(rz=q * math.pi / 2):
                b.beam((-w / 2, -w / 2, h0 - .15), (w / 2, -w / 2, h0 - .15), .14, .30, "wood"); b.beam((-w / 2, -w / 2, .9), (-w / 6, -w / 2, .9), .07, .09, "wood"); b.beam((w / 6, -w / 2, .9), (w / 2, -w / 2, .9), .07, .09, "wood")
                for k in range(12): x = -w / 2 + w * (k + .5) / 12; b.box(x - .02, -w / 2 - .02, h0 - .62, x + .02, -w / 2 + .02, h0 - .3, "wood")
                for x in (-w / 2, w / 2): bell(b, x * 1.32, -w / 2 * 1.30, h0 + .30, .8)
        with b.at(0, -.9, 1.75): skin_drum(b, 1.02, 1.7)
        for x in (-.75, .75): b.beam((x, -1.5, .34), (x * .7, -.9, 1.2), .12, .12, "wood"); b.beam((x, -.3, .34), (x * .7, -.9, 1.2), .12, .12, "wood")
        e, zz = w + 2.2, h0 + .1
        for i in range(tiers):
            roof(b, e, e, zz, .62, skirt=1.05, lift=.34, pitch=.27); i_ = e / 2 - 1.05
            for q in range(4):
                with b.at(rz=q * math.pi / 2):
                    b.box(-i_, -i_, zz + .30, i_, -i_ + .08, zz + 1.02, "wood_dark")
                    for k in range(3): c = i_ * (-.62 + .62 * k); lattice(b, c - i_ * .22, c + i_ * .22, zz + .62, zz + .98, -i_ - .05, lit and (k + i + q) % 2 == 0, "wood_red")
            e -= .95; zz += .98
        roof(b, e + .5, e + .5, zz, 1.9, lift=.5, pitch=.25); top = zz + 1.9
        with b.at(0, 0, top): b.lathe([(.22, -.15), (.26, .1), (.12, .25), (.22, .45), (.12, .65), (.16, .8), (.06, 1.0), (.015, 1.7)], "gold", 12)
        for q in (-1, 1): lantern(b, q * w * .33, -w / 2 - .55, h0 - .35, .22)
    light(s, t, z + 2.6, (1, .55, .25), 160, .3); return b.done()


def lusheng(s, t, z, turn=0.0, seed=0):
    """Reed-pipe stand: fans of tall bamboo pipes with red tassels."""
    r = random.Random(seed + 231); b = Build("lusheng")
    with b.at(*st(s, t), z, C + turn):
        b.beam((-1.1, 0, .9), (1.1, 0, .9), .07, .09, "wood")
        for q in (-1, 1): b.beam((q * 1.0, -.4, 0), (q * 1.0, .05, .95), .07, .07, "wood"); b.beam((q * 1.0, .45, 0), (q * 1.0, -.05, .95), .07, .07, "wood")
        for i in range(3):
            x = -.72 + .72 * i; b.tube([(x, -.45, .55), (x, 0, .5), (x, .25, .48)], [.03, .10, .03], "wood_pale", 7)
            for k in range(6): L = (1.7, 2.3, 2.9, 2.6, 2.0, 1.5)[k] * r.uniform(.92, 1.05); a = (k - 2.5) * .075; b.tube([(x + (k - 2.5) * .045, 0, .30), (x + (k - 2.5) * .045 + math.sin(a) * L, .06, .3 + L)], .028, "bamboo" if k % 2 else "straw", 6)
            for up in (.9, 1.5): b.tube([(x - .22 - up * .06, -.01, .3 + up), (x + .22 + up * .06, -.01, .3 + up)], .02, "silver", 4)
            b.tube([(x + .1, -.02, 2.2), (x + .14, -.05, 1.7)], .035, "cloth_red", 5)
    return b.done()


def disc(name, s, t, r, z0, z1, top="stone_pale", n=48):
    """Round stone terrace."""
    x, y = st(s, t); b = Build(name); b.prism([(x + math.cos(k * math.tau / n) * r, y + math.sin(k * math.tau / n) * r) for k in range(n)], z0, z1, top, "stone.block"); return b.done(walk=True, block=False)


def inlay(lines, material="rune_violet", w=.055, bed="stone_dark", name="inlay"):
    """Burning grooves: each line is a list of (s, t, z), drawn as a flat bright strip in a darker channel."""
    b = Build(name)
    for line in lines:
        p = [Vector((*st(q[0], q[1]), q[2])) for q in line]
        for k, m, up in ((2.6, bed, .004), (1.0, material, .010)):
            vs = []
            for i, v in enumerate(p): d = p[min(i + 1, len(p) - 1)] - p[max(i - 1, 0)]; o = Vector((-d.y, d.x, 0)).normalized() * w * k; vs += [v - o + Vector((0, 0, up)), v + o + Vector((0, 0, up))]
            b.add(vs, [(2 * i, 2 * i + 1, 2 * i + 3, 2 * i + 2) for i in range(len(p) - 1)], m)
    return b.done(block=False)


def circle(s, t, z, r, a0=0, a1=360, n=72):
    return [(s + math.cos(math.radians(a0 + (a1 - a0) * k / n)) * r, t + math.sin(math.radians(a0 + (a1 - a0) * k / n)) * r, z) for k in range(n + 1)]


def keeper(b, pose):
    """Low relief in the XY plane, up is +Y, feet on y = 0: a keeper of the drum in pleated skirt, broad collar and the tall silver crescent crown.
    pose 0 beats a standing drum, 1 plays the reed pipes, 2 carries a drum before the belly, 3 is hacked away down to the skirt, only the skirt and the drum are left."""
    M = "stone_pale"; x = -.20 if pose in (0, 3) else 0; disk = lambda u, v, q, n=24: [(u + math.cos(i * math.tau / n) * q, v + math.sin(i * math.tau / n) * q) for i in range(n)]
    def drum(u, v, q, z=0.0, sun=M):
        with b.at(u, v, z): b.prism(disk(0, 0, q), 0, .10, "stone"); b.tube([(*p, .10) for p in disk(0, 0, q) + [(q, 0)]], .024, M, 6, False); b.at(0, 0, .105); emblem(b, "star", q * 1.15, sun, .016); b.stack.pop()
    arm = lambda *p: b.tube([(x + u, v, .10) for u, v in p], [.055, .048, .040], M, 7)
    for e_ in (-1, 1): b.box(x + e_ * .10 - .06, 0, 0, x + e_ * .10 + .06, .16, .05, M)
    b.prism([(x - .34, .12), (x + .34, .12), (x + .22, .40), (x + .13, .66), (x - .13, .66), (x - .22, .40)], 0, .07, M)
    for i in range(7): u = i / 6 - .5; b.tube([(x + u * .22, .60, .07), (x + u * .62, .13, .078)], [.010, .018], "stone", 4)
    if pose in (0, 3): drum(.34, .72, .26) if pose == 0 else drum(.56, .80, .34, 0, "rune_violet"); [b.beam(((.34 if pose == 0 else .56) + e_ * .10, .46, .04), ((.34 if pose == 0 else .56) + e_ * .24, 0, .04), .05, .06, M) for e_ in (-1, 1)]
    if pose == 3: return
    b.prism([(x - .13, .62), (x + .13, .62), (x + .21, 1.02), (x + .10, 1.10), (x - .10, 1.10), (x - .21, 1.02)], 0, .10, M); b.beam((x - .14, .66, .10), (x + .14, .66, .10), .07, .04, "stone")
    for q in (.11, .16): b.tube([(x + math.cos(t) * q, 1.07 + math.sin(t) * q * .9, .115) for t in (math.pi + math.pi * k / 10 for k in range(11))], .016, "stone", 5)  # collar
    b.prism([(x + u * .105, 1.21 + v * .125) for u, v in disk(0, 0, 1, 14)], 0, .13, M); b.beam((x - .12, 1.29, .13), (x + .12, 1.29, .13), .05, .05, "stone")
    for e_ in (-1, 1):  # crown: a broad crescent, tips high
        p = [(.02, 1.33, .070), (.14, 1.36, .070), (.24, 1.45, .056), (.285, 1.58, .040), (.27, 1.72, .022), (.22, 1.83, .004)]; b.add([(x + e_ * u - e_ * w * (.3 if k < 2 else 1) , v + w * (1 if k < 2 else .1), .10) for k, (u, v, w) in enumerate(p)] + [(x + e_ * u + e_ * w * (.3 if k < 2 else 1), v - w * (1 if k < 2 else .1), .10) for k, (u, v, w) in enumerate(p)], [(k, k + 1, k + 7, k + 6) for k in range(5)], M)
        b.tube([(x + e_ * u, v, .10) for u, v, w in p], [.030, .034, .028, .020, .012, .003], M, 6)
    for i in (-1, 0, 1): b.tube([(x + i * .035, 1.38, .11), (x + i * .075, 1.52 - .03 * abs(i), .11)], [.014, .022], M, 5)
    if pose == 0: arm((-.18, 1.0), (-.36, 1.14), (-.30, 1.40)); b.tube([(x - .32, 1.38, .11), (x - .02, 1.62, .15)], [.020, .030], M, 5); arm((.18, 1.0), (.30, .86), (.36, 1.02)); b.tube([(x + .35, .98, .12), (x + .52, .86, .13)], [.018, .028], M, 5)
    elif pose == 1: arm((-.18, 1.0), (-.27, .78), (-.04, .84)); arm((.18, 1.0), (.27, .82), (.06, .92)); [b.tube([(.03, .80, .15), (.26 + .075 * i, 1.60 - .085 * i, .13)], .022, M, 5) for i in range(5)]; b.tube([(0, 1.12, .16), (.05, .74, .16)], [.022, .05], M, 6)
    else: drum(0, .74, .25, .08); arm((-.18, 1.0), (-.36, .86), (-.24, .72)); arm((.18, 1.0), (.36, .86), (.24, .72))


def keepers_wall(s, t, z, r, a0, a1, h=3.2, seed=0, last=2.3):
    """Curved wall of framed slabs with the keepers of the drum in relief above the waves. The last one, on a wide slab, has been hacked off down to the skirt; the sun of that drum still burns."""
    rn = random.Random(seed + 241); b = Build("keepers_wall"); arc = math.radians(abs(a1 - a0)) * r; n = round((arc - last) / 1.5); wide = [(arc - last) / n] * n + [last]; at = 0
    for i, w in enumerate(wide):
        a = math.radians(a0) - (at + w / 2) / r; at += w; end = i == n; hh = h * (1 - .10 * abs(2 * i / n - 1)) + rn.uniform(-.06, .06) if not end else h
        with b.at(*st(s + math.cos(a) * r, t + math.sin(a) * r), z, C + a - math.pi / 2):
            b.box(-w / 2 - .02, -.46 - .012 * (i % 2), -.3, w / 2 + .02, .42, .40 + .014 * (i % 2), "stone_dark"); b.box(-w / 2 - .02, -.22, .40, w / 2 + .02, .26, hh, "relief"); b.box(-w / 2 - .02, -.40, hh, w / 2 + .02, .38, hh + .20, "stone"); b.box(-w / 2 + .1, -.28, hh + .2, w / 2 - .1, .28, hh + .36, "stone_dark")
            for x0, x1, z0, z1 in ((-w / 2 - .03, -w / 2 + .09, .40, hh), (w / 2 - .09, w / 2 + .03, .40, hh), (-w / 2 + .09, w / 2 - .09, .40, .50), (-w / 2 + .09, w / 2 - .09, hh - .10, hh)): b.box(x0, -.32, z0, x1, -.2, z1, "stone")
            with b.at(0, -.22, .52, 0, 1, math.pi / 2):  # the picture field, up is +Y
                m = w / 2 - .11
                for k in range(3): b.tube([(-m + 2 * m * j / 24, .07 + .12 * k + .035 * math.sin(j * math.pi / 3 + k * 2.1), .02) for j in range(25)], .024, "stone_pale" if k % 2 == 0 else "stone", 5, False)
                with b.at(0, .42, 0, 0, 1.12 if end else 1):
                    keeper(b, 3 if end else (0, 1, 2, 1)[i % 4])
                    if end:  # a dark pit with freshly broken edges where the figure stood, long blows of a blade across it
                        pit = [(-.62, .74), (-.40, .60), (-.12, .66), (.10, .84), (.04, 1.14), (.16, 1.42), (.02, 1.78), (-.22, 1.70), (-.44, 1.86), (-.66, 1.62), (-.58, 1.26), (-.74, 1.02)]; c = (-.28, 1.22); out = [(c[0] + (u - c[0]) * k, c[1] + (v - c[1]) * k) for (u, v), k in zip(pit, (1.20, 1.12, 1.28, 1.16, 1.42, 1.18, 1.14, 1.30, 1.12, 1.26, 1.44, 1.16))]
                        b.add([(*p, .012) for p in pit], [tuple(range(12))], "char")
                        for k in range(12): q = (k + 1) % 12; b.add([(*pit[k], .015), (*pit[q], .015), (*out[q], .05), (*out[k], .05 + .05 * (k % 2))], [(0, 1, 2, 3)], "stone_pale" if k % 3 else "stone")
                        for k, (u, v, L) in enumerate(((-.98, .96, 1.10), (-.96, 1.26, 1.34), (-.86, 1.52, 1.20))):
                            d = Vector((.86, .51, 0)); o = Vector((-.51, .86, 0)); p = Vector((u, v, .10)); b.add([p, p + d * L * .3 - o * .045, p + d * L, p + d * L * .45 + o * .045], [(0, 1, 2, 3)], "char" if k != 1 else "rune_violet")
                if not end:
                    for e in (-1, 1): b.tube([(e * (.42 + p[0]), hh - .76 + p[1], .03) for p in spiral(.02, .12, 1.4, 0, 18)] + [(e * .24, hh - .71, .03)], .020, "stone_pale", 5)
            if i in (0, n):
                q = -1 if i else 1; x = -q * (w / 2 + .30); b.box(x - .32, -.44, -.3, x + .32, .44, hh + .5, "stone"); b.box(x - .42, -.54, hh + .5, x + .42, .54, hh + .68, "stone_dark")
                with b.at(x, 0, hh + .68): b.lathe([(.26, 0), (.32, .18), (.20, .42), (.05, .66)], "bronze", 12)
    return b.done()


def bolts(places, material="rune_violet", bed="char", name="bolts"):
    """Lightning signs cut flat into the floor. places: (s, t, z, size)."""
    b = Build(name)
    for s, t, z, k in places:
        for q, m, up in ((1.25, bed, .004), (1, material, .010)): b.add([(*st(s + u * k * q, t + v * k * q), z + up) for u, v in BOLT], [tuple(range(7))], m)
    return b.done(block=False)


def silver_rack(s, t, z, turn=0.0, seed=0):
    """Festival silver on an indigo-draped stand: horned crowns, neck rings, chest plates."""
    b = Build("silver_rack")
    with b.at(*st(s, t), z, C + turn):
        for q in (-1.35, 1.35): b.beam((q, -.4, 0), (q, .1, 2.0), .09, .09, "wood_red"); b.beam((q, .55, 0), (q, .1, 2.0), .09, .09, "wood_red")
        b.beam((-1.6, .1, 2.0), (1.6, .1, 2.0), .10, .12, "wood_red"); b.beam((-1.45, -.16, 1.0), (1.45, -.16, 1.0), .07, .08, "wood_red")
        n = 10; vs = [(-1.25 + 2.5 * i / n, .02 - .42 * k + .04 * math.sin(i * 1.7), 1.92 - 1.5 * k) for k in (0, .5, 1) for i in range(n + 1)]; fs = [(k * (n + 1) + i, k * (n + 1) + i + 1, (k + 1) * (n + 1) + i + 1, (k + 1) * (n + 1) + i) for k in range(2) for i in range(n)]; b.add(vs, fs + [f[::-1] for f in fs], "indigo", True)
        for i, x in enumerate((-.85, 0, .85)):
            for q, thick in ((.36, .085), (.20, .045)):  # crescent collars, open at the neck
                arc = [math.radians(130 + 280 * k / 18) for k in range(19)]; b.tube([(x + math.cos(a) * q, -.32 + .10 * math.sin(a), 1.22 + math.sin(a) * q) for a in arc], [.012 + thick * math.sin(math.pi * k / 18) ** 1.5 for k in range(19)], "silver", 7)
            with b.at(x, .1, 2.10):
                b.lathe([(.18, 0), (.19, .12), (.12, .22), (.02, .26)], "silver", 14)
                for e in (-1, 1): b.tube([(e * .10, 0, .16), (e * .34, 0, .28), (e * .46, 0, .58), (e * .36, 0, .92)], [.035, .05, .04, .006], "silver", 6)
                for k in range(5): b.tube([(-.12 + .06 * k, -.12, .16), (-.16 + .08 * k, -.14, .36 + .04 * (k % 2))], [.012, .02], "silver", 4)
    return b.done()


def stone_drum(s, t, z, r=.85, kind="wind", glow="rune_violet", turn=0.0, name="stone_drum"):
    """Carved stone drum on a stepped stone base, struck face up, its sign burning in the dark head."""
    b = Build(name)
    with b.at(*st(s, t), z, C + turn):
        plinth(b, ((r * 1.62, -.3, .18), (r * 1.36, .16, .40)), 10); H = .4
        with b.at(0, 0, H + r * .18, 0, 1, .34):
            b.lathe([(r * .82, 0), (r * .96, r * .30), (r, r * .55), (r * .96, r * .80), (r * .86, r * 1.06)], "stone_pale", 28); b.prism([(math.cos(k * math.tau / 36) * r * .93, math.sin(k * math.tau / 36) * r * .93) for k in range(36)], r * 1.02, r * 1.10, "slate", "stone_pale")
            for q in (.10, .98):
                b.tube([(math.cos(k * math.tau / 30) * r * .90, math.sin(k * math.tau / 30) * r * .90, r * q) for k in range(31)], r * .035, "stone", 5, False)
                for k in range(16): a = k * math.tau / 16; b.tube([(math.cos(a) * r * .90, math.sin(a) * r * .90, r * (q + (.10 if q < .5 else -.10))), (math.cos(a) * r * .97, math.sin(a) * r * .97, r * (q + (.10 if q < .5 else -.10)))], r * .045, "stone", 5)
            with b.at(0, 0, r * 1.115): emblem(b, kind, r * .80, glow, .052 * r + .012)
        lamp(b, 0, 0, 1.5, "rune")
    return b.done()


def crates(s, t, z, seed=0):
    r = random.Random(seed); b = Build("crates")
    with b.at(*st(s, t), z, r.uniform(0, 1.5)):
        crate(b, 0, 0, 0, .75, .1); crate(b, .85, .1, 0, .65, -.2); crate(b, .35, .05, .6, .55, .5); jar(b, -.7, .3, 0, .27, .62); jar(b, -.65, -.4, 0, .24, .5)
    return b.done()


def batik_line(s, t, z, turn=0.0, L=4.0, n=4, seed=0):
    """Long indigo cloths with wax-white bands drying on a high bamboo frame."""
    r = random.Random(seed + 191); p = Build("batik_frame"); x, y = st(s, t)
    with p.at(x, y, z, C + turn):
        for q in (-L / 2, L / 2): p.tube([(q, 0, -.1), (q, 0, 2.9)], .06, "bamboo", 7); p.tube([(q, -.7, 0), (q, 0, 1.9)], .04, "bamboo", 6)
        p.tube([(-L / 2 - .3, 0, 2.8), (L / 2 + .3, 0, 2.8)], .05, "bamboo", 7)
    p.done(); b = Build("cloth_batik")
    with b.at(x, y, z, C + turn):
        w = L / n
        for i in range(n):
            x0 = -L / 2 + w * i + .1; m, k = 9, 6; drop = r.uniform(1.9, 2.4); f = lambda u, v: (x0 + (w - .2) * u, .05 * math.sin(u * 7 + i) * (.3 + v) - .10 * v * v, 2.84 - drop * v)
            for a in range(m):
                v0, v1 = a / m, (a + 1) / m; c = "cloth_pale" if a in (1, 7) else "indigo" if a not in (4,) else "cloth_blue"; vs = [f(u / k, v) for v in (v0, v1) for u in range(k + 1)]; fs = [(u, u + 1, k + 2 + u, k + 1 + u) for u in range(k)]; b.add(vs, fs + [q[::-1] for q in fs], c, True)
            on = lambda q, a: Vector(f(.5 + math.cos(a) * q / (w - .2), .46 + math.sin(a) * q / drop)) - Vector((0, .025, 0)); g = min(.30, w * .34)
            for q in (1, .80): b.tube([on(g * q, a * math.tau / 24) for a in range(25)], .017, "cloth_pale", 4, False)
            for a in range(8): b.add([on(g * .16, a * .7854 - .5), on(g * .68, a * .7854), on(g * .16, a * .7854 + .5)], [(0, 1, 2)], "cloth_pale")
            for v, e in ((.235, 1), (.755, -1)):
                for a in range(6): b.add([Vector(f(a / 6, v)) - Vector((0, .02, 0)), Vector(f((a + 1) / 6, v)) - Vector((0, .02, 0)), Vector(f((a + .5) / 6, v + e * .055)) - Vector((0, .02, 0))], [(0, 1, 2)], "cloth_pale")
    return b.done(block=False)


def market_stall(s, t, z, turn=0.0):
    """Highland stall: counter hung with batik, baskets and cloth bales on it, indigo awning with wax-white bands, lanterns out on arms where the awning does not cut them."""
    b = Build("stall")
    with b.at(*st(s, t), z, C + turn):
        b.box(-1.7, -.55, 0, 1.7, .35, .88, "wood_pale.plank"); b.box(-1.8, -.65, .88, 1.8, .45, .96, "wood"); n, m = 14, 8
        for x in (-1.75, 1.75):
            b.tube([(x, -.75, 0), (x, -.75, 2.3)], .06, "wood", 7); b.tube([(x, 1.25, 0), (x, 1.25, 2.95)], .06, "wood", 7); e = 1 if x > 0 else -1
            b.tube([(x, -.75, 1.95), (x + e * .5, -1.1, 2.12)], .03, "wood", 5); lantern(b, x + e * .5, -1.1, 1.92, .16, .2)
        P = [Vector((-2.0 + 4.0 * i / n, -.95 + 2.5 * j / m, 2.28 + .72 * j / m - .14 * math.sin(math.pi * i / n) - .05 * math.sin(math.pi * j / m) + .02 * math.sin(i * 1.9))) for j in range(m + 1) for i in range(n + 1)]
        for j in range(m):
            fs = [(i, i + 1, n + 2 + i, n + 1 + i) for i in range(n)]; b.add(P[j * (n + 1):(j + 2) * (n + 1)], fs + [q[::-1] for q in fs], "cloth_pale" if j in (1, m - 2) else "indigo", True)
        for i in range(n): a, c = P[i], P[i + 1]; b.add([a, c, (a + c) / 2 - Vector((0, .02, .22))], [(0, 1, 2), (2, 1, 0)], "cloth_pale" if i % 2 else "indigo")
        for i, tone in enumerate(("chilli", "corn", "leaf_pale", "clay")):
            with b.at(-1.42 + .5 * i, -.22 + .12 * (i % 2), .96): b.lathe([(.13, 0), (.22, .10), (.23, .15)], "straw", 10); b.at(0, 0, .15); b.blob(.19, tone, .55, .3, 2); b.stack.pop()
        for i, tone in enumerate(("cloth_red", "indigo", "cloth_pale", "patina")): x = .68 + .29 * i; b.tube([(x, -.58, 1.09), (x, .22, 1.09)], .13, tone, 9); b.tube([(x, -.60, 1.09), (x, -.585, 1.09)], .05, "straw", 7)
        for z0, z1, tone in ((.90, .74, "indigo"), (.74, .64, "cloth_pale"), (.64, .34, "indigo"), (.34, .24, "cloth_pale"), (.24, .14, "indigo")): b.box(-1.0, -.69, z1, 1.0, -.66, z0, tone)
    return b.done()


def ready():
    """Ground materials. Call first in build()."""
    nature("hill", (.052, .125, .026), (.115, .185, .034), (.125, .118, .100))
    nature("crag", (.075, .120, .040), (.150, .158, .140), (.165, .165, .158), slope=(.72, .98), strata=1)
    nature("far_hill", (.060, .130, .065), (.095, .165, .085), (.170, .190, .205), slope=(.35, .70), strata=1)


def spread(n, seed, ok, box=(-24, -26, 24, 26)):
    """n random s, t points where ok(s, t)"""
    r = random.Random(seed); out = []; tries = 0
    while len(out) < n and tries < n * 60:
        tries += 1; s, t = r.uniform(box[0], box[2]), r.uniform(box[1], box[3])
        if ok(s, t): out.append((s, t))
    return out
