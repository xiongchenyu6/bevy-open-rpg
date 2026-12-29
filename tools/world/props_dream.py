"""Props for the dream locations: bleached ruins, snake pillars, still water, soul lamps, rune circles, bells."""
import math
import random

import bpy
from mathutils import Vector, noise

from kit import EMIT, PALETTE, Build, grass, lamp, lattice, mat, podium, roof, scatter, storey, wobble

PALETTE.update({
    "bleach": ((.37, .345, .29), .9), "bleach_dark": ((.22, .205, .175), .9), "core": ((.36, .26, .16), .95), "ink": ((.045, .038, .035), .9), "crack": ((.05, .05, .052), 1.0), "petal": ((.88, .87, .92), .8), "ripple": ((.42, .55, .64), .9), "amber": ((1.0, .62, .16), .3),
    "marble": ((.62, .63, .62), .55), "jade": ((.20, .34, .30), .4), "jade_deep": ((.055, .115, .10), .6), "jade_pale": ((.34, .46, .40), .5), "bronze": ((.10, .16, .12), .4), "bronze_gold": ((.36, .24, .08), .35),
    "basalt": ((.075, .085, .10), .6), "basalt_pale": ((.15, .165, .185), .7), "scale": ((.045, .12, .10), .3), "red_faded": ((.24, .075, .050), .75),
    "boulder": ((.165, .180, .172), .95), "soil": ((.105, .082, .058), .95), "needle_dark": ((.016, .040, .026), .9), "needle": ((.036, .098, .052), .8), "needle_pale": ((.085, .160, .066), .8),
    "drygrass": ((.30, .26, .13), .95), "grass_pale": ((.50, .43, .24), .95), "tile_pale": ((.17, .18, .18), .8), "foam": ((.75, .82, .85), .6), "rockface": ((.17, .19, .175), .95), "rose": ((.55, .26, .30), .8), "sand": ((.38, .32, .23), .95), "lichen": ((.20, .20, .12), .95),
    "glow_moon": ((.62, .82, 1.0), .5), "glow_pearl": ((.58, .80, 1.0), .5), "glow_gold": ((1.0, .55, .16), .5), "glow_dawn": ((1.0, .15, .25), .5), "glow_rune": ((1.0, .24, .07), .5), "glow_teal": ((.12, .85, .70), .5), "glow_white": ((1.0, .96, .86), .5), "glow_rose": ((1.0, .42, .50), .5), "glow_fire": ((1.0, .20, .02), .5), "glow_flame": ((1.0, .56, .08), .5),
})
EMIT.update({"glow_dawn": 1.5, "glow_moon": 4.0, "glow_pearl": 4.0, "glow_gold": 5.0, "glow_rune": 4.0, "glow_teal": 3.0, "glow_white": 6.0, "glow_rose": 4.0, "amber": .8, "glow_fire": 1.6, "glow_flame": 2.4})
Q = math.pi / 2


_done = Build.done


def done(self, *a, **k):
    """Blender's mesh check drops a face that repeats another one's corners and shifts every later material: drop them first."""
    seen, keep = set(), []
    for i, f in enumerate(self.f):
        key = tuple(sorted(f))
        if key not in seen and len(set(f)) == len(f): seen.add(key); keep.append(i)
    self.f, self.m, self.s = ([l[i] for i in keep] for l in (self.f, self.m, self.s)); return _done(self, *a, **k)


Build.done = done


def S(u, d):
    """World x, y of a point u metres to the right of the picture's middle and d metres away from the viewer."""
    return ((u - d) * .70711, (u + d) * .70711)


def inside(poly, x, y, margin=0.0):
    """Inside the polygon and at least margin away from its edge."""
    hit = False
    for (x0, y0), (x1, y1) in zip(poly, poly[1:] + poly[:1]):
        if (y0 > y) != (y1 > y) and x < (x1 - x0) * (y - y0) / (y1 - y0) + x0: hit = not hit
        dx, dy = x1 - x0, y1 - y0; t = max(0, min(1, ((x - x0) * dx + (y - y0) * dy) / (dx * dx + dy * dy + 1e-9)))
        if math.hypot(x - x0 - dx * t, y - y0 - dy * t) < margin: return False
    return hit


def ngon(x, y, r, n=48, a0=0.0, a1=math.tau, jag=0.0, seed=0):
    k = random.Random(seed); m = n if a1 - a0 > 6.28 else n + 1
    return [(x + math.cos(a0 + (a1 - a0) * i / n) * r * (1 - jag * k.random()), y + math.sin(a0 + (a1 - a0) * i / n) * r * (1 - jag * k.random())) for i in range(m)]


# ---------------------------------------------------------------- water
def still_water(z, colour, mirror=.4, clear=.0, poly=None, size=90, name="water", ripple=.0, rough=.035):
    """Mirror water. clear lets the bed show through; colour is the depth's own colour; rough blurs a reflection the more, the higher the thing it shows."""
    key = f"still{colour}{mirror}{clear}{ripple}{rough}"[-60:]
    if key not in bpy.data.materials:
        m = bpy.data.materials.new(key); m.use_nodes = True; nt = m.node_tree; nt.nodes.clear(); new = nt.nodes.new
        out, a, b, deep, see, gloss = new("ShaderNodeOutputMaterial"), new("ShaderNodeMixShader"), new("ShaderNodeMixShader"), new("ShaderNodeBsdfDiffuse"), new("ShaderNodeBsdfTransparent"), new("ShaderNodeBsdfGlossy")
        deep.inputs[0].default_value = (*colour, 1); see.inputs[0].default_value = (*[.45 + .55 * c / max(colour) for c in colour], 1); gloss.inputs["Roughness"].default_value = rough
        a.inputs[0].default_value, b.inputs[0].default_value = clear, mirror
        for s, t in ((deep.outputs[0], a.inputs[1]), (see.outputs[0], a.inputs[2]), (a.outputs[0], b.inputs[1]), (gloss.outputs[0], b.inputs[2]), (b.outputs[0], out.inputs[0])): nt.links.new(s, t)
        if ripple:
            geo, n, bump = new("ShaderNodeNewGeometry"), new("ShaderNodeTexNoise"), new("ShaderNodeBump"); n.inputs["Scale"].default_value = .9; bump.inputs["Strength"].default_value = ripple
            nt.links.new(geo.outputs["Position"], n.inputs["Vector"]); nt.links.new(n.outputs["Fac"], bump.inputs["Height"]); nt.links.new(bump.outputs[0], gloss.inputs["Normal"])
    PALETTE.setdefault(key, ((0, 0, 0), .1)); b = Build(name)
    if poly: b.prism(poly, z - .01, z, key)
    else: b.add([(-size, -size, z), (size, -size, z), (size, size, z), (-size, size, z)], [(0, 1, 2, 3)], key)
    return b.done(block=False)


def ripples(points, z, seed=0):
    """Broken rings on still water round whatever stands in it. points: (x, y, its radius)."""
    r = random.Random(seed); b = Build("water_ripples")
    for x, y, q in points:
        with b.at(x, y, z + .004):
            for k in range(r.randint(2, 3)):
                R = q + .22 + .40 * k * r.uniform(.9, 1.2); a = r.uniform(0, 6.28)
                for _ in range(3 - k): L = r.uniform(.6, 1.7) / (1 + .4 * k); ring(b, R - .018, R + .018, 0, "ripple", a, a + L, 60); a += L + r.uniform(.4, 1.2)
    return b.done(block=False)


def bed(z, material="stone.flag", size=60):
    """Floor seen under shallow water; nobody walks there."""
    b = Build("bed"); b.add([(-size, -size, z), (size, -size, z), (size, size, z), (-size, size, z)], [(0, 1, 2, 3)], material); return b.done(block=False)


def fall_material(tint, glow, dark=None):
    """Falling water: see-through, dark between bright strands. dark: colour of the depth, else a darker tint."""
    key = f"fall{tint}{glow}{dark or ''}"[:60]
    if key not in bpy.data.materials:
        m = bpy.data.materials.new(key); m.use_nodes = True; nt = m.node_tree; nt.nodes.clear(); new = nt.nodes.new
        out, mix, see, em, geo, sc, n, rng = (new(k) for k in ("ShaderNodeOutputMaterial", "ShaderNodeMixShader", "ShaderNodeBsdfTransparent", "ShaderNodeEmission", "ShaderNodeNewGeometry", "ShaderNodeVectorMath", "ShaderNodeTexNoise", "ShaderNodeMapRange"))
        sc.operation = "MULTIPLY"; sc.inputs[1].default_value = (5, 5, .35); n.inputs["Detail"].default_value = 3; em.inputs[0].default_value = (*tint, 1); em.inputs[1].default_value = glow
        rng.inputs[1].default_value, rng.inputs[2].default_value, rng.inputs[3].default_value, rng.inputs[4].default_value = .35, .65, .22, .92
        for s, t in ((geo.outputs["Position"], sc.inputs[0]), (sc.outputs[0], n.inputs["Vector"]), (n.outputs["Fac"], rng.inputs[0]), (rng.outputs[0], mix.inputs[0]), (see.outputs[0], mix.inputs[1]), (em.outputs[0], mix.inputs[2]), (mix.outputs[0], out.inputs[0])): nt.links.new(s, t)
        blue = new("ShaderNodeMix"); blue.data_type = "RGBA"; blue.inputs[6].default_value = (*(dark or [c * c * .45 for c in tint]), 1); blue.inputs[7].default_value = (*[.35 + .65 * c for c in tint], 1); nt.links.new(rng.outputs[0], blue.inputs[0]); nt.links.new(blue.outputs[2], em.inputs[0])  # dark blue between white strands
    PALETTE.setdefault(key, ((0, 0, 0), .1)); return key


def foam(b, w, y, z, r, spread=.13):
    """Churned white water where a fall w metres wide meets the pool: many small flat bubbles, thickest at the line of impact."""
    for _ in range(int(20 + w * 42)):
        q = r.gauss(0, 1)
        with b.at(r.uniform(-.52, .52) * w, y + q * spread, z + .004): b.blob(max(.018, r.uniform(.035, .10) * (1 - .3 * abs(q))), "foam", .38, .3, 1)


def curtain(x, y, z0, z1, w, rz=0.0, glow=1.0, tint=(.06, .40, .78)):
    """Sheet of falling water between two pillars, with foam at its foot."""
    key = fall_material(tint, glow); b = Build("fall"); n = 24
    with b.at(x, y, 0, rz):
        top = [(-w / 2 + w * i / n, .05 * math.sin(i * 1.3), z1) for i in range(n + 1)]; low = [(-w / 2 + w * i / n, -.10 + .08 * math.sin(i * 1.9), z0) for i in range(n + 1)]
        b.add(low + top, [(i, i + 1, n + 2 + i, n + 1 + i) for i in range(n)], key, True)
        foam(b, w, -.12, z0, random.Random(int(x * 9 + y)))
    return b.done()


# ---------------------------------------------------------------- marks
def egg(b, x, y, z, rx, ry, rz, material, lean=0.0):
    """Smooth ellipsoid; lean tips its top towards +X."""
    c, s = math.cos(lean), math.sin(lean); vs = []
    for i in range(9):
        for j in range(16):
            a, q = math.pi * i / 8, math.tau * j / 16; px, py, pz = math.sin(a) * math.cos(q) * rx, math.sin(a) * math.sin(q) * ry, math.cos(a) * rz; vs.append((x + px * c + pz * s, y + py, z - px * s + pz * c))
    b.add(vs, [(i * 16 + j, (i + 1) * 16 + j, (i + 1) * 16 + (j + 1) % 16, i * 16 + (j + 1) % 16) for i in range(8) for j in range(16)], material, True)


def circle(r, n=24, x=0.0, y=0.0, z=0.0):
    return [(x + r * math.cos(k * math.tau / n), y + r * math.sin(k * math.tau / n), z) for k in range(n + 1)]


def waves(b, x0, x1, y0, rows, material, r, t=.03):
    """Carved water in the local XY plane: rows of overlapping double arcs, each row half a step on."""
    n = max(1, round((x1 - x0) / (2 * r))); r = (x1 - x0) / (2 * n)
    for k in range(rows):
        for i in range(n + k % 2):
            for q in (1.0, .55):
                arc = [(x0 + (2 * i + 1 - k % 2) * r + r * q * math.cos(math.pi * j / 8), y0 + r * (.62 * k + q * math.sin(math.pi * j / 8)), 0) for j in range(9)]; arc = [p for p in arc if x0 - .01 <= p[0] <= x1 + .01]
                if len(arc) > 1: b.tube(arc, t * (.6 + .4 * q), material, 6)


def crest(b, x, z, y, s, material, clouds=True):
    """Sign over a gate, on a face towards -Y: the full moon in its ring, a curling cloud on either hand. s: its height."""
    with b.at(x, y, z, rx=Q):
        b.prism([p[:2] for p in circle(s * .27)[:-1]], 0, s * .08, material); b.tube(circle(s * .43), s * .05, material, 6, False)
        for q in (-1, 1) if clouds else (): b.tube([(q * s * u, s * v, 0) for u, v in ((.66, -.30), (1.10, -.36), (1.62, -.26), (1.90, .04), (1.74, .32), (1.44, .30), (1.36, .06), (1.54, -.02))], [s * w for w in (.02, .05, .075, .08, .075, .065, .05, .03)], material, 6)


def niches(b, x0, x1, z0, z1, front, lean=0.0, seed=0, stone="bleach", gap="bleach_dark"):
    """Rows of small round-headed stones set into a wall that looks towards -Y, all of them worn blank; some have fallen out. front(z): where the face stands."""
    r = random.Random(seed); nx, nz = max(1, round((x1 - x0) / .66)), max(1, round((z1 - z0) / .80)); shape = [(-.22, -.30), (.22, -.30)] + [(.22 * math.cos(math.pi * k / 6), .08 + .22 * math.sin(math.pi * k / 6)) for k in range(7)]
    for k in range(nz):
        for i in range(nx):
            cz = z0 + (k + .5) * (z1 - z0) / nz
            with b.at(x0 + (i + .5) * (x1 - x0) / nx, front(cz), cz, rx=Q - lean):
                b.prism([(u * 1.17, v * 1.12) for u, v in shape], -.03, .015, gap)
                if r.random() > .2: b.prism(shape, 0, .075, stone)


def ring(b, r0, r1, z, material, a0=0.0, a1=math.tau, n=72):
    m = max(2, int(n * (a1 - a0) / math.tau)); vs = [(math.cos(a0 + (a1 - a0) * i / m) * r, math.sin(a0 + (a1 - a0) * i / m) * r, z) for i in range(m + 1) for r in (r0, r1)]
    b.add(vs, [(2 * i, 2 * i + 1, 2 * i + 3, 2 * i + 2) for i in range(m)], material)


def moon(b, x, y, z, r, lit, turn, live, dark):
    """One phase of the moon set into the floor. lit 0..1, negative: waning."""
    k = 1 - 2 * abs(lit); n = 18; arc = [math.pi * (i / n - .5) for i in range(n + 1)]
    with b.at(x, y, z, turn):
        ring(b, 0, r, 0, dark, n=36); ring(b, r, r * 1.22, .003, live, n=36)
        if lit: b.add([(r * math.cos(t) * (1 if lit > 0 else -1), r * math.sin(t), .003) for t in arc] + [(r * k * math.cos(t) * (1 if lit > 0 else -1), r * math.sin(t), .003) for t in arc], [(i, i + 1, n + 2 + i, n + 1 + i)[::1 if lit > 0 else -1] for i in range(n)], live)


def array(x, y, z, R, live="glow_rune", dead="basalt", broken=None, moons=8, name="array"):
    """Inlaid ritual circle: three rings, hour marks between the outer two (on a small one bars from ring to ring with one big dot between them), the moon from new to full and back between the inner two. broken=(a0, a1): the arc whose light has gone out."""
    w = max(.085, R * .019); fine = R > 6; n = 36 if fine else 2 * round(R * 3.2); b = Build(name); off = lambda a: broken and any(broken[0] < a % math.tau + q < broken[1] for q in (0, math.tau))
    with b.at(x, y, z):
        for k, q in ((1.0, 1.5), (.80, 1.0), (.42, 1.0)):
            for i in range(96):
                a = math.tau * i / 96; d = off(a + .03); ring(b, R * k - w * q, R * k, .003 if d else .006, dead if d else live, a, a + math.tau / 96 + .001, 96)
        for i in range(n):
            a = math.tau * (i + .5) / n; m = dead if off(a) else live; c, s = math.cos(a) * R * .885, math.sin(a) * R * .885
            with b.at(c, s, .004, a):
                if i % 3 == 1 if fine else i % 2: b.box(-R * (.052 if fine else .083), -w * .75, 0, R * (.052 if fine else .083), w * .75, .003, m)
                else: ring(b, 0, w * .95 if fine else R * .034, .003, m, n=16)
        for i in range(moons):
            a = math.tau * i / moons + Q / 2; t = 2 * i / moons; moon(b, math.cos(a) * R * .61, math.sin(a) * R * .61, .004, R * .075, t if t <= 1 else t - 2, a, dead if off(a) else live, dead)
    return b.done(walk=False, block=False)


# ---------------------------------------------------------------- broken masonry
def bite(b, start, keep):
    """Drop the faces built since start whose middle fails keep(x, y, z) in world metres: a collapsed roof or wall."""
    f, m, s = b.f[:start], b.m[:start], b.s[:start]
    for face, slot, smooth in zip(b.f[start:], b.m[start:], b.s[start:]):
        c = sum((b.v[i] for i in face), Vector()) / len(face)
        if keep(*c): f.append(face); m.append(slot); s.append(smooth)
    b.f, b.m, b.s = f, m, s


def chunk(b, x, y, z, s, material, r, flat=.6):
    with b.at(x, y, z, r.uniform(0, 6.3), rx=r.uniform(-.35, .35), ry=r.uniform(-.35, .35)):
        w, d, h = s * r.uniform(.7, 1.3), s * r.uniform(.5, .9), s * flat * r.uniform(.6, 1.2); k = lambda: r.uniform(.78, 1.0)
        v = [(sx * w / 2 * k(), sy * d / 2 * k(), sz * h / 2) for sz in (-1, 1) for sx, sy in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
        b.add(v, [(3, 2, 1, 0), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)], material)


def rubble(x, y, n=26, spread=1.6, z=0.0, h=.8, material="bleach", other="bleach_dark", seed=0, size=.45, stretch=(1, 1), rz=0.0):
    """Heap of fallen masonry, highest in the middle, small stones at the rim."""
    r = random.Random(seed + int(x * 7 + y * 3)); b = Build("rubble")
    with b.at(x, y, z, rz):
        R, H = spread * .5, h * .42
        with b.at(0, 0, h * .05): b.blob(R, "core", H / R, .22, 3, seed + 1)
        for i in range(int(n * 1.5)):
            d = math.sqrt(r.random()); a = r.uniform(0, 6.3); s = size * (1.25 - .8 * d) * r.uniform(.7, 1.3)
            chunk(b, math.cos(a) * d * spread * stretch[0], math.sin(a) * d * spread * stretch[1], h * (1 - d) ** 1.1 + s * .15, s, material if r.random() < .7 else other, r)
        for _ in range(int(n * 3.5)):  # broken stone and mortar bury the earth in the middle
            d = math.sqrt(r.random()); a = r.uniform(0, 6.3); s = size * r.uniform(.25, .6); chunk(b, math.cos(a) * d * R * 1.2, math.sin(a) * d * R * 1.2, h * .05 + H * math.sqrt(1 - d * d) + s * .1, s, material if r.random() < .6 else other, r)
    return b.done()


def slabs(points, z=0.0, size=.8, material="bleach", seed=0):
    """Paving slabs lifted and tipped out of their bed."""
    r = random.Random(seed + 9); b = Build("slabs")
    for x, y in points:
        s = size * r.uniform(.6, 1.2)
        with b.at(x, y, z + .03, r.uniform(0, 6.3), rx=r.uniform(-.14, .14), ry=r.uniform(-.14, .14)):
            w, d = s * .5, s * r.uniform(.3, .5); poly = [(-w, -d), (w * r.uniform(.5, 1), -d), (w, -d * r.uniform(-.2, .6)), (w * r.uniform(.6, 1), d), (-w * r.uniform(.5, 1), d)]
            b.prism(poly, -.08, .06, material)
    return b.done(walk=True, block=False)


def soft(poly, rounds=2):
    """The outline with its corners rounded off."""
    for _ in range(rounds): poly = [(a * k + c * (1 - k), b * k + d * (1 - k)) for (a, b), (c, d) in zip(poly, poly[1:] + poly[:1]) for k in (.75, .25)]
    return poly


def crisp(o, angle=34):
    """Smooth shading that still breaks at real edges."""
    o.data.set_sharp_from_angle(angle=math.radians(angle)); return o


def crack(b, x, y, z, r, held, material="crack"):
    """A hairline crack through the paving that forks now and then."""
    def run(px, py, a, n, w):
        pts = [(px, py)]
        for _ in range(n): a += r.gauss(0, .55); q = r.uniform(.14, .34); pts.append((pts[-1][0] + math.cos(a) * q, pts[-1][1] + math.sin(a) * q))
        for i in range(n):
            (ax, ay), (cx, cy) = pts[i], pts[i + 1]; L = math.hypot(cx - ax, cy - ay); nx, ny = (ay - cy) / L, (cx - ax) / L; w0, w1 = w * (1 - i / n) + .004, w * (1 - (i + 1) / n) + .003
            if not held((ax, ay), (cx, cy)): return
            b.add([(ax - nx * w0, ay - ny * w0, z), (cx - nx * w1, cy - ny * w1, z), (cx + nx * w1, cy + ny * w1, z), (ax + nx * w0, ay + ny * w0, z)], [(0, 1, 2, 3)], material)
            if n > 5 and i in (2, 4) and r.random() < .7: run(*pts[i], a + r.choice((-1, 1)) * r.uniform(.6, 1.1), 3, w0 * .7)
    a = r.uniform(0, 6.28); n = r.randint(6, 9); run(x, y, a, n, .022); run(x, y, a + math.pi, n - 1, .022)


def wear(poly, n=20, z=0.0, seed=0, keep=None, holes=True, slab=(1.2, .6), fill="sand", tuft="drygrass", moss="lichen", chip="bleach"):
    """Age a paved floor: slabs gone from their bed with weeds in the gap, hairline cracks, moss, stone chips. No puddles: they read as holes in the floor."""
    far = lambda x, y: inside(poly, x, y, 1.3) and (keep is None or keep(x, y))
    held = lambda *spots: all(bpy.context.scene.ray_cast(bpy.context.evaluated_depsgraph_get(), Vector((px, py, z + .05)), Vector((0, 0, -1)), distance=.12)[0] for px, py in spots)  # paving below every spot
    r = random.Random(seed); pts = scatter(poly, n, seed, far); weeds = []; done = set(); h = Build("gap"); c = Build("chips"); m = Build("moss_patch"); k_ = Build("cracks")
    for i, (x, y) in enumerate(pts):
        kind = i % 5
        if kind in (0, 3) and holes:
            for _ in range(r.randint(1, 4)):
                gx, gy = round(x / (slab[0] / 2)) * slab[0] / 2 + r.randint(-1, 1) * slab[0] / 2, round(y / slab[1]) * slab[1] + r.randint(-1, 1) * slab[1]
                cell = (round(gx * 2 / slab[0]), round(gy / slab[1]))
                if done & {(cell[0] + k, cell[1]) for k in (-1, 0, 1)}: continue
                if not held(*((gx + a, gy + b_) for a in (.02, slab[0] - .02) for b_ in (.02, slab[1] - .02))): continue
                done.add(cell); h.box(gx + .02, gy + .02, z - .01, gx + slab[0] - .02, gy + slab[1] - .02, z + .003, fill); weeds += [(gx + r.uniform(.1, slab[0] - .1), gy + r.uniform(.05, slab[1] - .05)) for _ in range(2)]
        elif kind in (1, 4): crack(k_, x, y, z + .005, r, held)
        elif kind == 2:
            R = r.uniform(.30, .52)
            for _ in range(230):  # many small cushions, dense in the middle and along the joints; a closed blob would read as a spilled liquid or a fallen leaf
                a, q = r.uniform(0, 6.28), abs(r.gauss(0, .55)); px, py = x + math.cos(a) * q * R * 1.5, y + math.sin(a) * q * R; side = r.random()
                if side < .34: py = round(py / slab[1]) * slab[1] + r.gauss(0, .022)
                elif side < .48: px = round(px / slab[1]) * slab[1] + r.gauss(0, .022)
                elif noise.noise(Vector((px * 3.1, py * 3.1, seed))) < -.12 + .5 * q: continue
                if held((px, py)): m.prism(ngon(px, py, r.uniform(.022, .062) * (1.3 - .5 * min(1, q)), 7, jag=.45, seed=r.randint(0, 9999)), z - .01, z + .004 + r.uniform(0, .014), moss)
            for q in range(-1, 3):  # moss creeps along the joints of the paving
                jy = (round(y / slab[1]) + q) * slab[1]; x0, x1 = x - r.uniform(.2, .9), x + r.uniform(.2, .9); cut = [x0 + (x1 - x0) * k / 7 for k in range(8)]; w = [.012 + .05 * r.random() * math.sin(math.pi * k / 7) for k in range(8)]
                if held((x0, jy), (x1, jy)): m.prism([(u, jy - v) for u, v in zip(cut, w)] + [(u, jy + v * r.uniform(.4, 1)) for u, v in zip(cut[::-1], w[::-1])], z - .01, z + .003 + r.uniform(0, .004), moss)
        for _ in range(r.randint(1, 5)):
            px, py, turn, size = x + r.gauss(0, 1), y + r.gauss(0, 1), r.uniform(0, 6), r.uniform(.04, .13)
            if clear_spot(px, py, z, .16, .12):
                with c.at(px, py, z + .015, turn): boulder(c, size, r, chip, .6, 2)
    h.done(walk=True, block=False); c.done(block=False); m.done(walk=True, block=False)
    if k_.f: k_.done(block=False)
    if weeds: grass(weeds, z, .24, tuft)


def columns(points, r=.34, material="bleach", name="column"):
    """points: (x, y, z, height, broken). Round shafts on lotus bases."""
    k = random.Random(5); b = Build(name)
    for x, y, z, h, broken in points: shaft(b, x, y, z, h, r, material, broken, k)
    return b.done()


def shaft(b, x, y, z, h, r, material, broken=True, k=random.Random(3), base="bleach_dark", cap=True):
    with b.at(x, y, z, k.uniform(0, 6)):
        b.box(-r * 1.75, -r * 1.75, -.05, r * 1.75, r * 1.75, .10, base); b.lathe([(r * 1.65, .10), (r * 1.7, .18), (r * 1.35, .34), (r * 1.08, .40)], base, 16)
        for i in range(10):
            a = i * math.tau / 10; b.leaf((math.cos(a) * r * 1.12, math.sin(a) * r * 1.12, .40), (math.cos(a), math.sin(a), -.55), r * .85, r * .95, base, .1)
        n, m, tilt = 14, max(2, int(h / .9)), k.uniform(.5, 1.1); vs = [(math.cos(q * math.tau / n) * r * (1 - .08 * i / m), math.sin(q * math.tau / n) * r * (1 - .08 * i / m), .38 + (h - .38) * i / m + (tilt * math.cos(q * math.tau / n) * r + k.uniform(-.07, .07) if broken and i == m else 0)) for i in range(m + 1) for q in range(n)]
        b.add(vs, [(i * n + q, i * n + (q + 1) % n, (i + 1) * n + (q + 1) % n, (i + 1) * n + q) for i in range(m) for q in range(n)], material, True)
        top = vs[-n:]; b.add(top + [(0, 0, h - (.06 if broken else 0))], [(q, (q + 1) % n, n) for q in range(n)], material)
        for i in range(1, m): b.lathe([(r * 1.005, .38 + (h - .38) * i / m - .02), (r * 1.005, .38 + (h - .38) * i / m + .02)], base, 14)
        if not broken and cap: b.box(-r * 1.5, -r * 1.5, h, r * 1.5, r * 1.5, h + .22, base); b.box(-r * 2.0, -r * .6, h + .2, r * 2.0, r * .6, h + .42, base)


def fallen(x, y, rz, n=4, r=.34, z=0.0, material="bleach", seed=0, sink=0.0, drum=1.05):
    """Toppled column in drums."""
    k = random.Random(seed + int(x * 5 + y)); b = Build("fallen"); px = 0
    with b.at(x, y, z + r - sink, rz):
        for i in range(n):
            L = drum * k.uniform(.8, 1.2); yy = k.uniform(-.12, .12) * (i + 1) * .7
            with b.at(px, yy, k.uniform(-.03, .02), k.uniform(-.10, .10) * i): b.tube([(0, 0, 0), (.04, 0, 0), (L - .04, 0, 0), (L, 0, 0)], [r * .93, r, r, r * .93], material, 14)
            px += L + k.uniform(.02, .30)
    return b.done()


def city_wall(name, x0, x1, y, h, th, top=lambda s: 1.0, merlons=True, rz=0.0, ox=0.0, oy=0.0, material="bleach.block", seed=0, blank=(), scars=4, z=0.0, batter=.07):
    """Thick wall along X with a leaning face, stepped break line, battlements, holes showing rammed earth, blank: fields of worn memorial stones (s0, s1, z0, z1)."""
    r = random.Random(seed); b = Build(name); course = .36
    with b.at(ox, oy, z, rz):
        s = x0
        while s < x1 - .05:
            e = min(x1, s + r.choice((.45, .45, .9))); full = top((s + e) / 2) > .97; hh = max(.36, round((h * top((s + e) / 2) + (0 if full else r.uniform(-.5, .5))) / course) * course); w = th / 2; g = batter * hh
            vs = [(px, y + q * (w + batter * h - (g if zz else 0)), zz) for zz in (0, hh) for px, q in ((s, -1), (e, -1), (e, 1), (s, 1))]
            b.add(vs, [(0, 1, 5, 4), (2, 3, 7, 6)], material); b.add(vs, [(4, 5, 6, 7)], "bleach_dark"); b.add(vs, [(1, 2, 6, 5), (3, 0, 4, 7)], "core")
            if merlons and hh > h * .97:
                b.box(s, y - w - .12, hh - .30, e, y - w + .02, hh - .12, "bleach_dark")
                b.box(s, y - w, hh, e, y - w + .40, hh + .36, material)
                if int((s - x0) / .9) % 2 == 0: b.box(s, y - w, hh + .36, e, y - w + .40, hh + 1.0, material); b.box(s - .04, y - w - .05, hh + 1.0, e + .04, y - w + .45, hh + 1.1, "bleach_dark")
            else:
                for k in range(r.randint(1, 4)): chunk(b, (s + e) / 2, y + r.uniform(-w, w), hh + .08, r.uniform(.25, .6), "bleach" if r.random() < .7 else "bleach_dark", r)
            s = e
        lean = math.atan(batter); front = lambda zz: y - th / 2 - batter * (h - zz)
        for i in range(scars):
            cx, cz = r.uniform(x0 + 1.5, x1 - 1.5), r.uniform(.8, h * .7); rows = r.randint(3, 6)
            if cz + rows * course > h * min(top(cx - 1), top(cx), top(cx + 1)): continue
            for k in range(rows):
                half = (1 - abs(2 * k / rows - .9)) * r.uniform(.8, 1.3) + .25; zz = round(cz / course) * course + k * course; dx = r.uniform(-.25, .25)
                b.add([(cx - half + dx, front(zz) - .012, zz), (cx + half + dx, front(zz) - .012, zz), (cx + half + dx, front(zz + course) - .012, zz + course), (cx - half + dx, front(zz + course) - .012, zz + course)], [(0, 1, 2, 3)], "core")
        for k, field in enumerate(blank): niches(b, *field, front, lean, seed + k)
    return b.done()


def arch_gate(name, x, y, w, d, h, rz=0.0, r=1.7, spring=2.3, material="bleach.block", trim="bleach_dark", z=0.0, sign="bleach"):
    """Masonry block with a vaulted passage through it (along local Y)."""
    b = Build(name); n = 18; arc = [(r * math.cos(math.pi * k / n), spring + r * math.sin(math.pi * k / n)) for k in range(n + 1)]
    with b.at(x, y, z, rz):
        for q in (-1, 1):
            yy = q * d / 2; e = [(w / 2, 0), (r, 0)] + arc + [(-r, 0), (-w / 2, 0), (-w / 2, h), (w / 2, h)]
            for sx in (-1, 1): b.box(min(sx * r, sx * w / 2), yy - .002, 0, max(sx * r, sx * w / 2), yy + .002, h, material)
            for (ax, az), (cx, cz) in zip(arc, arc[1:]): b.add([(ax, yy, az), (cx, yy, cz), (cx, yy, h), (ax, yy, h)], [(0, 1, 2, 3), (3, 2, 1, 0)], material)
            for k in range(n):
                for gap, r0, r1, deep, stone in ((-.004, r - .004, r * 1.28 - .025, .080, "basalt"), (.010, r - .012, r * 1.28, .10, trim if k % 2 else "bleach")):  # mortar, then the stone standing a little out of it
                    p = [(rr * math.cos(a), spring + rr * math.sin(a)) for a, rr in ((math.pi * k / n + gap, r0), (math.pi * k / n + gap, r1), (math.pi * (k + 1) / n - gap, r1), (math.pi * (k + 1) / n - gap, r0))]
                    b.add([(px, yo, pz) for yo in (yy, yy + q * deep) for px, pz in p], [(4, 5, 6, 7), (7, 6, 5, 4)] + [f for i in range(4) for f in ((i, (i + 1) % 4, 4 + (i + 1) % 4, 4 + i), (4 + i, 4 + (i + 1) % 4, (i + 1) % 4, i))], stone)
            for sx in (-1, 1): b.box(sx * r - (0 if sx > 0 else r * .28), min(yy, yy + q * .1), 0, sx * r + (r * .28 if sx > 0 else 0), max(yy, yy + q * .1), spring, trim)
        for sx in (-1, 1):
            b.box(sx * w / 2 - .002, -d / 2, 0, sx * w / 2 + .002, d / 2, h, material); b.box(sx * r - .002, -d / 2, 0, sx * r + .002, d / 2, spring, "bleach_dark.block")
        b.add([(ax, q * d / 2, az) for ax, az in arc for q in (-1, 1)], [(2 * k, 2 * k + 1, 2 * k + 3, 2 * k + 2) for k in range(n)], "bleach_dark")
        b.box(-w / 2, -d / 2, h - .02, w / 2, d / 2, h, trim); b.box(-w / 2 - .12, -d / 2 - .12, h - .34, w / 2 + .12, d / 2 + .12, h - .12, trim)
        if sign: b.box(-1.5, -d / 2 - .16, spring + r + .35, 1.5, -d / 2, spring + r + 1.2, trim); crest(b, 0, spring + r + .78, -d / 2 - .16, .60, sign)
    return b.done()


def ruin_hall(name, x, y, w, d, rz, z, h, rise, keep, bays=4, frame="red_faded", gable=1.2, tile="tile_pale", seed=0, broken=(), eave=1.0):
    """Timber hall that lost part of its roof: columns, beams, rafters and what is left of the tiles. keep(x, y, z) works in world metres."""
    r = random.Random(seed); b = Build(name); c = lambda i: -w / 2 + w * i / bays
    with b.at(x, y, z, rz):
        for i in range(bays + 1):
            for q in (-1, 1):
                gone = (i, q) in broken
                with b.at(c(i), q * d / 2): b.lathe([(.27, 0), (.27, .12), (.18, .18)], "bleach_dark", 12)
                b.tube([(c(i), q * d / 2, .1), (c(i) + (r.uniform(-.1, .1) if gone else 0), q * d / 2, h * (r.uniform(.3, .6) if gone else 1))], .15, frame, 10)
        for q in (-1, 1):
            for i in range(bays):
                if (i, q) in broken or (i + 1, q) in broken: continue
                b.box(c(i), q * d / 2 - .08, h - .30, c(i + 1), q * d / 2 + .08, h - .02, frame); b.box(c(i), q * d / 2 - .05, h - .62, c(i + 1), q * d / 2 + .05, h - .52, frame)
        for i in range(bays + 1):
            if (i, 1) in broken or (i, -1) in broken: continue
            b.beam((c(i), -d / 2, h - .12), (c(i), d / 2, h - .12), .16, .22, frame); b.tube([(c(i), 0, h - .1), (c(i), 0, h + rise * .95)], .09, frame, 7)
            for q in (-1, 1): b.beam((c(i), q * d / 2, h), (c(i), 0, h + rise * .9), .12, .14, frame)
        for k in (0, .5): b.tube([(-w / 2, k * d / 2, h + rise * .9 * (1 - k)), (w / 2, k * d / 2, h + rise * .9 * (1 - k))], .08, frame, 7)
        for k in (.5,): b.tube([(-w / 2, -k * d / 2, h + rise * .9 * (1 - k)), (w / 2, -k * d / 2, h + rise * .9 * (1 - k))], .08, frame, 7)
        start = len(b.f); roof(b, w + eave * 2, d + eave * 2, h, rise, gable=gable, lift=.5, tile=tile); bite(b, start, keep); rafters(b, w + eave * 2, d + eave * 2, h, rise, keep, seed, gable=gable, log=frame, pitch=.5, loss=.5)
    return b.done()


def rafters(b, w, d, z, rise, keep, seed=0, gable=None, skirt=None, rafter="wood", log="wood_red", pitch=.45, loss=.3):
    """Bare timbers where keep() took the tiles of kit.roof(b, w, d, z, rise, ...) away: rafters, some of them snapped, on round purlins."""
    r = random.Random(seed + 5); hw, hd = w / 2, d / 2; g = hd if gable is None else gable; span = skirt or hd; top = b.stack[-1].copy()
    height = lambda s: z + rise * (max(s, 0) / span) ** 1.22 - .17; bare = lambda p: not keep(*(top @ Vector(p)))
    for wide, q in ((True, -1), (True, 1), (False, 1), (False, -1)):
        half, deep, stop = (hw, hd, span) if wide else (hd, hw, min(g, span))
        if stop < .3: continue
        at = lambda c, s: (c, q * (deep - s), height(s)) if wide else (q * (deep - s), c, height(s))
        for i in range(n := max(2, int(2 * half / pitch))):
            c = -half + 2 * half * (i + .5) / n; e = half - abs(c); lim = stop if wide and e >= g else min(stop, e); gone = [s for s in (lim * k / 8 for k in range(9)) if bare(at(c, s))]
            if lim < .3 or not gone or r.random() < loss * .4: continue
            s0, s1 = max(0, gone[0] - .4), min(lim, gone[-1] + .4)
            if r.random() < loss: s0, s1 = (s0, s0 + (s1 - s0) * r.uniform(.3, .8)) if r.random() < .4 else (s1 - (s1 - s0) * r.uniform(.35, .85), s1)
            pts = [at(c, s0 + (s1 - s0) * k / 4) for k in range(5)]; [b.beam(u, v, .08, .11, rafter) for u, v in zip(pts, pts[1:])]
        for s in (span * t for t in ((.03, .5, .97) if skirt else (.03, .34, .67, .985))):
            if s > stop + .01: continue
            reach = half - (min(s, g) if wide else s); runs = []
            for c in (-reach + .3 * k for k in range(int(2 * reach / .3) + 1)):
                if not bare(at(c, s)): continue
                if runs and c - runs[-1][1] < .35: runs[-1][1] = c
                else: runs.append([c, c])
            for c0, c1 in runs:
                if c1 - c0 > .5: b.tube([Vector(at(c, s)) - Vector((0, 0, .15)) for c in (max(-reach, c0 - .5), min(reach, c1 + .5))], .10, log, 8)


def open_ceiling(b, w, d, z, keep):
    """Trade the solid ceiling that kit.storey just put on for boards that end where the roof fell in."""
    del b.f[-6:], b.m[-6:], b.s[-6:]; top = b.stack[-1].copy(); r = random.Random(int(w * 7 + d))
    for i in range(n := int((w - .2) / .34)):
        x0 = -w / 2 + .1 + (w - .2) * i / n; x1 = x0 + (w - .2) / n - .02; ys = [-d / 2 + .1 + (d - .2) * k / 24 for k in range(25)]; run = []
        for yy in ys + [None]:
            if yy is not None and keep(*(top @ Vector(((x0 + x1) / 2, yy, z)))): run.append(yy)
            elif run:
                if run[-1] - run[0] > .4: b.box(x0, run[0] - (run[0] > ys[0]) * r.uniform(0, .5), z - .08, x1, run[-1] + (run[-1] < ys[-1]) * r.uniform(0, .5), z - r.uniform(0, .02), "wood_dark")
                run = []


def dougong(b, x, y, z, s=1.0):
    """Bracket set on a column head."""
    with b.at(x, y, z, 0, s):
        b.box(-.19, -.19, 0, .19, .19, .16, "wood_red")
        for k, L in ((0, .42), (1, .66)): zz = .16 + .20 * k; b.box(-L, -.06, zz, L, .06, zz + .12, "wood"); b.box(-.06, -L, zz + .01, .06, L, zz + .13, "wood"); [b.box(px - .08, py - .08, zz + .12, px + .08, py + .08, zz + .20, "wood_red") for px, py in ((-L + .06, 0), (L - .06, 0), (0, -L + .06), (0, L - .06))]


def fallen_in(b, w, d, h, upper, rise, bays, keep, frame, seed=0):
    """What stands in the fallen corner of a palace hall: upper columns on their sill, tie beams, posts and rafters, and light from the room below."""
    r = random.Random(seed + 2); top = b.stack[-1].copy(); bare = lambda px, py, pz: not keep(*(top @ Vector((px, py, pz)))); W, D, z1 = w - 1.2, d - 1.2, h + .8; z2 = z1 + upper; m = max(2, round(bays * d / w))
    edge = lambda W, D: {(round(-W / 2 + W * i / bays, 3), q * D / 2) for i in range(bays + 1) for q in (-1, 1)} | {(q * W / 2, round(-D / 2 + D * i / m, 3)) for i in range(m + 1) for q in (-1, 1)}
    for px, py in sorted(edge(w, d)):
        if bare(px, py, h + .4): dougong(b, px, py, h)
    for q in (-1, 1): b.box(-W / 2, q * D / 2 - .09, z1 - .20, W / 2, q * D / 2 + .09, z1, frame); b.box(q * W / 2 - .09, -D / 2, z1 - .21, q * W / 2 + .09, D / 2, z1 - .01, frame)
    for px, py in sorted(edge(W, D)):
        if not bare(px, py, z2): continue
        tall = 1 if r.random() < .75 or abs(px) + .1 > W / 2 and abs(py) + .1 > D / 2 else r.uniform(.3, .7); b.tube([(px, py, h - .1), (px, py, z1 + upper * tall)], .125, frame, 10)
        if tall == 1: dougong(b, px, py, z2, .7)
    spots = [(-w / 2 + w * i / 16, -d / 2 + d * k / 12) for i in range(1, 16) for k in range(1, 12)]; hole = [p for p in spots if bare(*p, z2 + .5)] or [(0, 0)]; cx, cy = (sum(p[i] for p in hole) / len(hole) for i in (0, 1))
    for i in range(bays + 1):
        px = -W / 2 + W * i / bays
        for q in (-.22, .22): b.tube([(px, q * d, 0), (px, q * d, h)], .14, frame, 10)
        if any(bare(px, D * t, z2 + .5) for t in (-.35, 0, .35)):
            b.box(px - .10, -D / 2, z2 - .25, px + .10, D / 2, z2 - .03, frame); b.box(px - .11, -d / 2, h - .30, px + .11, d / 2, h - .06, frame)
            for t in (-.5, 0, .5):
                half = (d + 1.2) / 2; side = (w + 1.2) / 2 - abs(px); s = min(half * (1 - abs(t)), side if side < min(d * .24, 2.0) else 99); post = rise * (s / half) ** 1.22 - .3  # up to the roof, which is low near a hipped end
                if post > .3: b.tube([(px, t * half, z2 - .05), (px, t * half, z2 + post)], .09, frame, 8)
    rafters(b, w + 3.0, d + 3.0, h - .05, 1.05, keep, seed, skirt=1.7); rafters(b, w + 1.2, d + 1.2, z2, rise, keep, seed + 1, gable=min(d * .24, 2.0))
    for k in range(34): chunk(b, cx + r.gauss(0, 1.1), cy + r.gauss(0, .8), .12 + .3 * r.random() ** 2, r.uniform(.2, .5), ("tile", "tile_pale", "red_faded")[k % 3], r)
    for k in range(4): b.beam((cx - 1.6 + k * .9, cy - .9 + .3 * k, .1), (cx - .9 + k * .8 + r.uniform(-.6, .6), cy + 1.2, 1.9 - .3 * k), .16, .20, frame)
    lamp(b, cx, cy, 2.0, energy=240)


# ---------------------------------------------------------------- serpents and stone figures
DRAGON = {"jade": ("jade_deep", "jade_pale", "jade_pale"), "scale": ("jade_deep", "jade", "jade"), "bronze": ("basalt", "bronze", "bronze"), "bleach": ("bleach_dark", "bleach", "bleach"), "marble": ("basalt_pale", "marble", "marble")}  # gaps between the scales, belly, crest and mane


def serpent(b, pts, r, material="scale", horn="bronze_gold", head=(1, -1, .1), out=None, jet=None, block=True):
    """A dragon in the frame b is working in. out(p): where its back points, else it stays on top. jet: where the water from its mouth lands."""
    M = b.stack[-1]; turn = M.to_3x3(); back = M.inverted(); f = Vector(head).normalized(); u = f.cross(Vector((0, 0, 1)).cross(f).normalized())
    if jet:  # it rises from a round foot with its belly to the basin
        x, y, z = pts[0]; out = lambda p: (-f.x, -f.y, .8); pts = [(x, y, z - .5), *pts]
        with b.at(x, y, z): b.lathe([(r * 2.1, -.2), (r * 2.1, .12), (r * 1.8, .18), (r * 1.3, .18)], DRAGON[material][0], 16)
    dragon([M @ Vector(p) for p in pts], r, 0, turn @ f, material, *DRAGON[material], horn, "serpent", (lambda p: turn @ Vector(out(back @ p))) if out else None, "ink" if material in ("bleach", "marble") else "amber", block)
    if jet: p = Vector(pts[-1]) + (f * 1.9 - u * .32) * r * .92; q = Vector(jet); b.tube([(p.x + (q.x - p.x) * k, p.y + (q.y - p.y) * k, p.z + (q.z - p.z) * k * k) for k in (0, .25, .5, .75, 1)], [.04, .05, .06, .075, .10], "foam", 7); splash(b, jet[0], jet[1], jet[2] + .05)


def splash(b, x, y, z, q=1.0):
    """Where a rope of water meets a basin: two rings and a little foam."""
    k = random.Random(4)
    with b.at(x, y, z):
        for R in (.17, .31): ring(b, (R - .013) * q, (R + .013) * q, .012, "foam", n=36)
        for i in range(8): a = i * .785 + k.uniform(-.2, .2); d = k.uniform(.07, .14) * q; egg(b, math.cos(a) * d, math.sin(a) * d, .012, .035, .035, .022, "foam")


def lotus_basin(b, r, h, stone="marble", gap="basalt_pale", n=12):
    """Round basin carved as an open lotus: two rows of petals standing out of a darker bowl."""
    m = 40  # open shells: a cap would lie on the water
    for material, profile in ((gap, [(.86, .07), (.70, .13), (.72, .18), (.99, h * .84)]), (stone, [(.99, h * .80), (1.07, h - .06), (1.06, h), (.93, h), (.88, h - .10), (.86, .10)])):
        b.add([(R * r * math.cos(k * math.tau / m), R * r * math.sin(k * math.tau / m), z) for R, z in profile for k in range(m)], [(i * m + k, i * m + (k + 1) % m, (i + 1) * m + (k + 1) % m, (i + 1) * m + k) for i in range(len(profile) - 1) for k in range(m)], material, True)
    b.lathe([(r * .87, .0), (r * .87, .08)], gap, m)
    for row in (1, 0):
        for i in range(n):
            a = (i + .5 * row) * math.tau / n; vs = []
            for k in range(8):
                f = k / 7; wide = math.pi / n * (.80 + .9 * f - 1.70 * f ** 2.2)
                for v in (-1, -.5, 0, .5, 1): q = r * (.74 + .27 * f) + .012 + (.075 - .035 * row) * math.sin(math.pi * (.12 + .80 * f)) * (1 - .75 * v * v) + .05 * f ** 3; vs.append((q * math.cos(a + wide * v), q * math.sin(a + wide * v), .17 + (h * (.86 + .06 * row) - .17) * f))
            b.add(vs, [(5 * k + j, 5 * k + j + 1, 5 * k + j + 6, 5 * k + j + 5) for k in range(7) for j in range(4)], stone, True)


def snake_pillar(x, y, z=0.0, h=5.2, r=.42, turns=2.4, material="basalt_pale", snake="scale", broken=False, seed=0, lit=True):
    k = random.Random(seed); b = Build("snake_pillar"); shaft(b, x, y, z, h, r, material, broken, k, "basalt" if material.startswith("basalt") else "bleach_dark", cap=False)
    with b.at(x, y, z):
        m = 44; a1 = -math.pi / 4; body = [(math.cos(a1 - turns * math.tau * (1 - i / m)) * r * 1.28, math.sin(a1 - turns * math.tau * (1 - i / m)) * r * 1.28, .45 + (h - .8) * i / m) for i in range(m + 1)]
        serpent(b, body + [(math.cos(a1) * r * 2.0, math.sin(a1) * r * 2.0, h - .15)], r * .36, snake, out=lambda p: (p.x, p.y, 0))
        if not broken:
            b.lathe([(r * 1.1, h), (r * 1.6, h + .15), (r * 1.7, h + .26)], "basalt", 12)
            if lit: b.lathe([(r * .7, h + .26), (r * 1.1, h + .5), (r * 1.15, h + .56)], "bronze", 12); flame(b, 0, 0, h + .52, .24, "glow_teal")
    return b.done()


WARM, FIRE, TEAL, WHITE = (1.0, .56, .22), (1.0, .36, .09), (.22, 1.0, .80), (.90, .95, 1.0)


def lamp(b, x, y, z, kind="lantern", energy=14, colour=WARM, up=0.0):
    """Register a lamp for the game and let it light the stones around it in the picture. up: the light stands this much higher, clear of a bowl's rim."""
    import kit
    kit.lamp(b, x, y, z, kind); d = bpy.data.lights.new("lamp", "POINT"); d.color, d.energy, d.shadow_soft_size = colour, energy, .12; o = bpy.data.objects.new("lamp", d); o.location = b.stack[-1] @ Vector((x, y, z + up)); o.visible_glossy = False; bpy.context.scene.collection.objects.link(o)
    for name in EMIT:  # paper and flames let the light inside them out
        nt = mat(name).node_tree
        if "lets_light" in nt.nodes: continue
        out = next(n for n in nt.nodes if n.type == "OUTPUT_MATERIAL"); path, see, mix = nt.nodes.new("ShaderNodeLightPath"), nt.nodes.new("ShaderNodeBsdfTransparent"), nt.nodes.new("ShaderNodeMixShader"); mix.name = "lets_light"; body = out.inputs[0].links[0].from_socket
        for a, c in ((path.outputs["Is Shadow Ray"], mix.inputs[0]), (body, mix.inputs[1]), (see.outputs[0], mix.inputs[2]), (mix.outputs[0], out.inputs[0])): nt.links.new(a, c)


def flame(b, x, y, z, s, material="glow_gold", kind="fire", power=820):
    lamp(b, x, y, z + s, kind, power * s * s, {"glow_teal": TEAL, "glow_white": WHITE, "glow_moon": WHITE}.get(material, WARM), 1.6 * s)
    for rr, zz, dx in ((.62, .5, 0), (.42, 1.15, .06), (.20, 1.8, -.04)):
        with b.at(x + dx * s, y, z + zz * s): b.blob(rr * s, material, 1.5, .3, 2)


PALETTE["hair"] = ((.030, .034, .046), .45)


def nuwa(x, y, z=0.0, h=7.4, rz=0.0, stone="basalt_pale"):
    """Round-headed stele with the relief of Nuwa: a robed woman holding a glowing stone before her, the full moon behind her head, a scaled serpent tail coiling out from under the hem."""
    def carve(name, draw, voxel=0):
        """voxel: grow everything drawn together into one smooth piece."""
        b = Build(name)
        with b.at(x, y, z, rz):
            with b.at(0, -.32, 0, scale=h / 7.4): draw(b)
        o = b.done()
        if voxel: m = o.modifiers.new("melt", "REMESH"); m.mode = "VOXEL"; m.voxel_size = voxel; m.use_smooth_shade = True; m = o.modifiers.new("soft", "SMOOTH"); m.factor = .5; m.iterations = 3

    def slab(b):
        b.box(-1.95, -.80, 0, 1.95, 1.42, .45, "marble"); b.box(-1.65, -.55, .45, 1.65, 1.17, .8, "basalt"); w, n = 1.30, 16
        head = lambda r: [(r * math.cos(math.pi * k / n), 7.4 - w + r * math.sin(math.pi * k / n)) for k in range(n + 1)]
        with b.at(0, .64, 0, rx=Q): b.prism([(-w, .8), (w, .8)] + head(w), 0, .64, stone)
        b.tube([(1.22, 0, .85)] + [(u, 0, v) for u, v in head(1.22)] + [(-1.22, 0, .85)], .075, "marble", 8)
        with b.at(0, 0, 5.86, rx=Q): b.prism([p[:2] for p in circle(.82, 36)[:-1]], 0, .05, "marble"); b.tube(circle(.84, 36, 0, 0, .04), .045, "bronze_gold", 8, False)

    def skin(b):
        egg(b, 0, -.32, 5.80, .25, .22, .34, "marble"); egg(b, 0, -.53, 5.74, .030, .045, .07, "marble"); b.tube([(0, -.22, 5.55), (0, -.18, 5.08)], [.10, .14], "marble", 12); egg(b, 0, -.22, 5.04, .25, .16, .16, "marble")
        for q in (-1, 1): egg(b, q * .12, -.74, 4.50, .08, .07, .12, "marble", q * .3)

    def hair(b):
        egg(b, 0, -.24, 5.92, .34, .25, .37, "hair"); egg(b, 0, -.18, 6.34, .20, .17, .16, "hair")
        for q in (-1, 1):
            b.tube([(q * .27, -.26, 5.95), (q * .33, -.26, 5.55), (q * .37, -.32, 5.15), (q * .43, -.38, 4.72), (q * .39, -.40, 4.25)], [.09, .11, .09, .06, .012], "hair", 10)
            b.tube([(q * .23 + .16 * math.cos(k * math.tau / 14), -.16, 6.46 + .19 * math.sin(k * math.tau / 14)) for k in range(15)], .05, "hair", 8)

    def cloth(b, rows, material="marble", folds=0, m=36):
        """Closed bag of cloth: every row is (x, y, z, half width, half depth, tilt); folds deepen from the first row to the last."""
        vs = []
        for k, (cx, cy, cz, hw, hd, tilt) in enumerate(rows):
            deep = .085 * k / (len(rows) - 1)
            for i in range(m): a = i * math.tau / m; w = 1 + deep * math.cos(folds * a); vs.append((cx + hw * w * math.cos(a), cy + hd * w * math.sin(a), cz + tilt * math.cos(a) + deep * .5 * math.cos(folds * a)))
        b.add(vs, [(k * m + i, k * m + (i + 1) % m, (k + 1) * m + (i + 1) % m, (k + 1) * m + i) for k in range(len(rows) - 1) for i in range(m)] + [tuple(range(m)), tuple((len(rows) - 1) * m + i for i in range(m))], material, True)

    def robe(b):
        for e in ((0, -.18, 4.86, .44, .26, .42), (0, -.18, 4.28, .30, .22, .34)): egg(b, *e, "marble")
        cloth(b, [(0, -.18, 4.42, .27, .20, 0), (0, -.18, 4.10, .33, .23, 0), (0, -.18, 3.75, .43, .26, 0), (0, -.18, 3.35, .50, .28, 0), (.02, -.18, 2.98, .60, .30, 0), (.04, -.18, 2.78, .66, .31, 0)], folds=9)
        for q in (-1, 1):
            egg(b, q * .42, -.18, 5.00, .20, .19, .17, "marble"); b.tube([(q * .46, -.18, 5.0), (q * .74, -.26, 4.62), (q * .64, -.48, 4.34), (q * .36, -.64, 4.36), (q * .17, -.70, 4.44)], [.16, .16, .15, .13, .08], "marble", 12)
            cloth(b, [(q * .46, -.52, 4.42, .27, .11, 0), (q * .58, -.50, 4.12, .27, .11, q * -.03), (q * .72, -.46, 3.72, .25, .10, q * -.08), (q * .84, -.42, 3.36, .22, .09, q * -.12), (q * .91, -.40, 3.12, .18, .08, q * -.15)], folds=7)  # sleeves

    def dress(b):  # face, collar, sash, hems, jewels
        for q in (-1, 1):
            egg(b, q * .10, -.517, 5.83, .055, .02, .016, "ink"); b.tube([(q * .04, -.525, 5.905), (q * .10, -.52, 5.935), (q * .165, -.485, 5.90)], .010, "ink", 5)
            b.tube([(q * .26, -.33, 5.17), (q * .17, -.43, 4.95), (0, -.47, 4.66), (-q * .06, -.43, 4.42)], .050, "jade", 8); b.tube([(q * .04, -.44, 4.24), (q * .08, -.50, 3.75), (q * .11, -.53, 3.20)], [.045, .055, .06], "jade", 8)
            b.tube([(q * (.91 + .19 * math.cos(k * math.tau / 24)), -.40 + .092 * math.sin(k * math.tau / 24), 3.115 - .15 * math.cos(k * math.tau / 24)) for k in range(25)], .032, "jade", 8, False); b.tube([(q * .16, -.30, 6.30), (q * .52, -.28, 6.42)], .018, "bronze_gold", 6); egg(b, q * .52, -.28, 6.35, .035, .035, .055, "bronze_gold"); egg(b, q * .245, -.40, 5.55, .022, .022, .06, "bronze_gold")
        egg(b, 0, -.525, 5.62, .045, .02, .018, "wood_red"); egg(b, 0, -.505, 5.99, .018, .02, .035, "wood_red"); egg(b, 0, -.45, 6.20, .07, .05, .11, "bronze_gold")
        b.tube([(-.33, -.22, 4.30), (-.22, -.38, 4.29), (0, -.44, 4.28), (.22, -.38, 4.29), (.33, -.22, 4.30)], .065, "bronze_gold", 10); b.tube([(.04 + .67 * (1 + .085 * math.cos(9 * a)) * math.cos(a), -.18 + .32 * (1 + .085 * math.cos(9 * a)) * math.sin(a), 2.80 + .042 * math.cos(9 * a)) for a in (math.pi + k * math.pi / 40 for k in range(41))], .036, "jade", 8)
        egg(b, 0, -.82, 4.67, .18, .18, .18, "glow_moon"); lamp(b, 0, -1.3, 4.67, energy=22, colour=(1.0, .90, .82))

    def tail(b):
        c = spine([(u, -.10, v) for u, v in ((1.0, 1.80), (.90, 1.50), (.58, 1.22), (.05, 1.14), (-.52, 1.20), (-.86, 1.46), (-.68, 1.80), (-.15, 1.92), (.40, 1.96), (.68, 2.22), (.52, 2.60), (.16, 2.95), (0, 3.35))], .05); n = len(c)
        girth = lambda f: .02 + .32 * min(1, f / .86) ** .72; rad = [girth(i / (n - 1)) for i in range(n)]; F = Vector((0, -1, 0)); side = [(c[min(n - 1, i + 1)] - c[max(0, i - 1)]).cross(F).normalized() for i in range(n)]; k = random.Random(3)
        def at(i, a, up):
            i = max(0, min(n - 1.001, i)); j = int(i); f = i - j; return c[j].lerp(c[j + 1], f) + (F * math.cos(a) + side[j].lerp(side[j + 1], f) * math.sin(a)) * (rad[j] * (1 - f) + rad[j + 1] * f + up)
        b.tube(c, rad, "jade_deep", 18); i, row = 2.0, 0
        while i < n - 2: i += .62 * scale_row(b, at, i, row, rad[int(i)], .05, 1.5, "jade", "jade_pale", k); row += 1

    carve("stele", slab); carve("stele_skin", skin, .02); carve("stele_hair", hair, .022); carve("stele_robe", robe, .025); carve("stele_dress", dress); carve("stele_tail", tail)


def tablet(x, y, z=0.0, h=2.6, rz=0.0, w=1.1, material="bleach", base="bleach_dark", lean=0.0):
    """Stone on a plinth, whatever was written on it worn away; the moon over the waves is left."""
    b = Build("tablet")
    with b.at(x, y, z, rz, rx=lean):
        b.box(-w * .75, -.45, 0, w * .75, .45, .36, base); b.box(-w / 2, -.15, .36, w / 2, .15, h, material)
        n = 8; cap = [(-w * .56, h - .02), (w * .56, h - .02)] + [(w * .56 * math.cos(math.pi * k / n), h + .10 + .42 * math.sin(math.pi * k / n)) for k in range(n + 1)]
        with b.at(0, .2, 0, rx=Q): b.prism(cap, 0, .40, base)
        with b.at(0, -.15, 0, rx=Q):
            top = h - .16 - w * .28; b.prism([p[:2] for p in circle(w * .17, 20, 0, top)[:-1]], 0, .06, material); b.tube(circle(w * .28, 24, 0, top), .04, material, 6, False)
            waves(b, -w * .42, w * .42, .50, 2, material, w * .21, .045)
    return b.done()


# ---------------------------------------------------------------- lamps
def soul_lamp(x, y, z=0.0, kind=0, rz=math.pi / 4, stone="marble"):
    """Soul lamp on a stand, 1.7 m tall: 0 a ferry on carved waves, 1 an open book, 2 a still mirror of water before a cold pearl."""
    b = Build("soul_lamp")
    with b.at(x, y, z, rz):
        if kind: b.lathe([(.66, 0), (.66, .12), (.54, .16), (.54, .26), (.24, .36), (.17, .60), (.26, .84), (.20, .90)], stone, 8)
        if kind == 0:  # a slim ferry, side on, in its cradle on a square block: high woven hood, sweep oar, a lantern hanging before the bow. No round foot: painted, it melts into a chalice with the boat
            b.box(-.62, -.40, 0, .62, .40, .14, stone); b.box(-.52, -.30, .14, .52, .30, .21, stone); b.box(-.44, -.23, .21, .44, .23, .84, stone); b.box(-.54, -.33, .84, .54, .33, .95, stone)
            with b.at(0, -.23, 0, rx=Q): waves(b, -.40, .40, .36, 2, "jade", .133, .026)
            for q in (-1, 1): b.box(q * .33 - .055, -.21, .95, q * .33 + .055, .21, 1.10, "jade")
            n = 20; end = lambda f: abs(2 * f - 1); half = lambda f: .27 * (1 - end(f) ** 2.6) ** .5 + .035; rim = lambda f: 1.29 + .30 * end(f) ** 2.4; keel = lambda f: 1.04 + .43 * end(f) ** 2.2
            row = lambda f: [(-1.04 + 2.08 * f, half(f) * c, rim(f) + (keel(f) - rim(f)) * d) for c, d in ((-1, 0), (-.86, .55), (-.45, .92), (0, 1), (.45, .92), (.86, .55), (1, 0))]
            hull = [p for i in range(n + 1) for p in row(i / n)]; b.add(hull, [(7 * i + k, 7 * i + k + 1, 7 * i + k + 8, 7 * i + k + 7) for i in range(n) for k in range(6)] + [tuple(range(7)), tuple(7 * n + k for k in range(7))], "wood_dark", True)
            deck = [(-1.04 + 2.08 * i / n, q * half(i / n) * .97, rim(i / n) - .03) for i in range(n + 1) for q in (-1, 1)]; b.add(deck, [(2 * i, 2 * i + 1, 2 * i + 3, 2 * i + 2) for i in range(n)], "wood")
            for q in (0, 6): b.tube([hull[7 * i + q] for i in range(n + 1)], .034, "wood", 6)
            hood = lambda px, R: [(px, (.25 + R) * math.cos(math.pi * k / 14), 1.27 + (.44 + R) * math.sin(math.pi * k / 14) ** .8) for k in range(15)]
            for s0, s1, R in ((-.54, -.08, 0), (-.14, .28, .022)):  # two overlapping hoods
                b.add(hood(s0, R) + hood(s1, R), [(k, k + 1, k + 16, k + 15) for k in range(14)], "straw", True); b.add(hood(s0, R - .03) + hood(s1, R - .03), [(k, k + 1, k + 16, k + 15) for k in range(14)], "wood_dark", True)
                for px in (s0, (s0 + s1) / 2, s1): b.tube(hood(px, R + .006), .018, "wood", 6)
            b.tube([(-.72, .05, 1.50), (-1.05, .15, 1.34), (-1.30, .23, 1.14)], [.020, .024, .036], "wood", 6)
            b.tube([(.47, 0, 1.28), (.48, 0, 1.70), (.55, 0, 1.79), (.68, 0, 1.78)], .022, "wood", 6)
            with b.at(.68, 0, 1.60): b.lathe([(.05, -.13), (.105, -.095), (.13, 0), (.105, .095), (.05, .13)], "glow_gold", 14); b.lathe([(.055, -.16), (.055, -.125)], "wood_red", 10); b.lathe([(.055, .125), (.055, .155), (.012, .185)], "wood_red", 10); lamp(b, 0, -.1, 0, energy=26, colour=WARM)
        elif kind == 1:
            b.box(-.10, -.10, .85, .10, .10, 1.15, stone); b.lathe([(.40, 1.12), (.46, 1.20)], stone, 8)
            for q in (-1, 1):
                with b.at(0, 0, 1.24, rx=.62):
                    pages = [(q * .56 * k / 6, yy, .15 * math.sin(math.pi * min(1, k / 6 * .9 + .1)) + .03 * (k == 0)) for k in range(7) for yy in (-.36, .36)]; b.add(pages, [(2 * k, 2 * k + 1, 2 * k + 3, 2 * k + 2) for k in range(6)], "paper", True); b.box(min(0, q * .60), -.40, -.05, max(0, q * .60), .40, .0, "clay")
                    for k in range(4): b.box(min(q * (.14 + .10 * k), q * (.16 + .10 * k)), -.27, .155 - .012 * k, max(q * (.14 + .10 * k), q * (.17 + .10 * k)), .27, .165 - .012 * k, "ink")
            flame(b, 0, .46, 1.32, .19, "glow_gold", "lantern")
        else:
            b.lathe([(.22, .88), (.58, 1.00), (.62, 1.06), (.56, 1.06)], "basalt_pale", 24); b.lathe([(.55, 1.03), (.55, 1.045)], "glow_pearl", 24)
            b.tube([(math.sin(k * math.tau / 28) * .40, .28, 1.42 - math.cos(k * math.tau / 28) * .40) for k in range(29)], .045, "basalt_pale", 7, False)
            with b.at(0, .28, 1.42): b.blob(.24, "glow_pearl", 1, 0, 3); lamp(b, 0, 0, 0, energy=60, colour=(.55, .78, 1.0))
    return b.done()


def palace_lamp(b, x, y, z, s=1.0, glow="paper", lit=True):
    """Hexagonal hanging palace lamp, its top at z."""
    glow = glow if lit else "cloth_pale"
    if lit: lamp(b, x, y, z - .45 * s, energy=115 * s * s)
    with b.at(x, y, z, 0, s):
        b.tube([(0, 0, 0), (0, 0, -.16)], .012, "iron", 4); b.lathe([(.30, -.24), (.26, -.18), (.06, -.12)], "wood_red", 6); b.lathe([(.16, -.70), (.24, -.60), (.24, -.30), (.20, -.24)], glow, 6); b.lathe([(.10, -.78), (.19, -.72), (.19, -.68)], "wood_red", 6)
        for i in range(6):
            a = i * math.tau / 6; b.tube([(math.cos(a) * .245, math.sin(a) * .245, -.62), (math.cos(a) * .245, math.sin(a) * .245, -.26)], .014, "wood_red", 4); b.beam((math.cos(a) * .26, math.sin(a) * .26, -.21), (math.cos(a) * .37, math.sin(a) * .37, -.15), .025, .025, "gold")
        b.tube([(0, 0, -.78), (0, 0, -1.05)], .03, "cloth_red", 5)


def lamp_stand(x, y, z=0.0, h=2.5, rz=0.0, lit=True, arms=1, glow="paper", lean=0.0):
    b = Build("lamp_stand")
    with b.at(x, y, z, rz, rx=lean):
        b.lathe([(.32, 0), (.32, .12), (.22, .20), (.14, .34)], "stone_pale", 8); b.tube([(0, 0, .2), (0, 0, h)], .05, "wood_red", 8)
        for q in ((-1, 1) if arms == 2 else (1,)):
            b.tube([(0, 0, h - .12), (q * .28, 0, h + .14), (q * .52, 0, h + .06), (q * .58, 0, h - .06)], [.04, .035, .03, .02], "wood_red", 6); palace_lamp(b, q * .55, 0, h, .9, glow, lit)
    return b.done()


def clear_spot(x, y, z, reach, floor=0.0):
    """Nothing solid within reach of a small thing set down here; floor > 0: the ground must also be no deeper than that below it."""
    scene, graph = bpy.context.scene, bpy.context.evaluated_depsgraph_get(); hit = lambda o, d, far: scene.ray_cast(graph, Vector(o), Vector(d), distance=far)[0]
    if hit((x, y, z + .8), (0, 0, -1), .74) or any(hit((x, y, z + .12), (math.cos(k * .785), math.sin(k * .785), 0), reach) for k in range(8)): return False
    return not floor or hit((x, y, z + .06), (0, 0, -1), .06 + floor)


def float_lamps(points, z, glow="glow_gold", s=.20, seed=0):
    """Paper lotus lamps drifting on the water."""
    r = random.Random(seed); b = Build("float_lamp"); points = [p for p in points if clear_spot(*p, z, 1.5 * s)]
    for i, (x, y) in enumerate(points):
        k = s * r.uniform(.8, 1.2)
        with b.at(x, y, z + .02, r.uniform(0, 6), k):
            if i % 3 == 0: lamp(b, 0, 0, .6, energy=9, colour={"glow_teal": TEAL}.get(glow, WARM))
            b.lathe([(.9, 0), (1.0, .08), (.9, .12)], "wood_pale", 10)
            for t, (up, L) in enumerate(((.35, 1.1), (1.0, 1.0))):
                for q in range(8): a = (q + t * .5) * .785; b.leaf((math.cos(a) * .35, math.sin(a) * .35, .1), (math.cos(a), math.sin(a), up), L, .62, "rose" if (i + t) % 2 else "cloth_pale", -.1)
            with b.at(0, 0, .55): b.blob(.36, glow, 1.35, .15, 2)
    return b.done(block=False)


def small_lamps(points, z=0.0, glow="glow_gold", seed=0, every=5):
    """Clay oil lamps and stub candles on the ground. points: (x, y) or (x, y, z)."""
    r = random.Random(seed); b = Build("small_lamp"); points = [p for p in points if clear_spot(p[0], p[1], p[2] if len(p) > 2 else z, .12, .15)]
    for i, p in enumerate(points):
        k = r.uniform(.8, 1.3)
        with b.at(p[0], p[1], p[2] if len(p) > 2 else z, r.uniform(0, 6), k):
            if i % every == 0: lamp(b, 0, 0, .25, energy=8 + 2 * every)
            if i % 3: b.lathe([(.07, 0), (.13, .05), (.15, .09), (.12, .08)], "clay", 9); dz = .10
            else: b.lathe([(.055, 0), (.05, .18)], "cloth_pale", 8); dz = .18
            with b.at(0, 0, dz + .07): b.blob(.055, glow, 1.7, .1, 1)
    return b.done(block=False)


def close_gables(b, w, d, rise, g):
    """Boards behind the gables of a small roof(b, w, d, 0, rise, gable=g), which stand open to the sky otherwise."""
    for q in (-1, 1): b.add([(q * (w / 2 - g + k), yy, zz) for k in (-.30, .04) for yy, zz in ((-d / 2 + g * .84, rise * (g * 2 / d) ** 1.22 * .66), (d / 2 - g * .84, rise * (g * 2 / d) ** 1.22 * .66), (0, rise + .01))], [(0, 1, 2), (3, 4, 5), (0, 1, 4, 3), (1, 2, 5, 4), (2, 0, 3, 5)], "wood_red")


def bell(x, y, z=0.0, h=2.2, rz=0.0, frame="wood_red", post=4.0, serpents=True):
    """Great bronze bell in a timber frame, a log striker beside it. h is the bell's height."""
    b = Build("bell"); r = h * .38; w = r * 2 + 1.3
    with b.at(x, y, z, rz):
        for q in (-1, 1):
            b.box(q * w / 2 - .45, -.75, 0, q * w / 2 + .45, .75, .30, "marble"); b.tube([(q * w / 2, 0, .3), (q * w / 2, 0, post)], .19, frame, 12)
            for s in (-1, 1): b.beam((q * w / 2, s * .62, .3), (q * w / 2, s * .06, 1.5), .10, .12, frame)
        b.box(-w / 2 - .55, -.16, post - .55, w / 2 + .55, .16, post - .15, frame); b.box(-w / 2 - .3, -.10, post - 1.0, w / 2 + .3, .10, post - .85, frame)
        with b.at(0, 0, post):
            roof(b, w + 1.7, 1.9, 0, .75, gable=.45, lift=.28, pitch=.2)
            close_gables(b, w + 1.7, 1.9, .75, .45)
        top = post - 1.0
        with b.at(0, 0, top - h):
            b.lathe([(r * .92, 0), (r * 1.06, .02), (r * 1.02, h * .10), (r * .90, h * .28), (r * .82, h * .55), (r * .76, h * .78), (r * .58, h * .93), (r * .2, h)], "bronze", 24)
            for zz, rr in ((.13, 1.02), (.36, .885), (.60, .82), (.80, .755)): b.lathe([(r * rr + .02, h * zz - .025), (r * rr + .02, h * zz + .025)], "bronze_gold", 24)
            for i in range(24): a = i * math.tau / 24; b.box(math.cos(a) * r * .80 - .035, math.sin(a) * r * .80 - .035, h * (.66 + .07 * (i % 2)), math.cos(a) * r * .80 + .035, math.sin(a) * r * .80 + .035, h * (.69 + .07 * (i % 2)), "bronze_gold")
            for i in range(8):
                a = i * math.tau / 8
                with b.at(math.cos(a) * r * .905, math.sin(a) * r * .905, h * .22, a + Q, rx=Q): b.lathe([(h * .06, -.03), (h * .06, .02), (h * .02, .05)], "bronze_gold", 12)
            b.tube([(-.16, 0, h), (-.14, 0, h + .22), (.14, 0, h + .22), (.16, 0, h)], .05, "bronze_gold", 6)
    return b.done()


# ---------------------------------------------------------------- galleries and doors
def gallery(name, x, y, rz, length, w=2.6, base=.3, h=2.7, rise=1.0, bays=None, frame="wood_red", keep=None, lamps=1, lit=True, rail=(1,), tile="tile", glow="paper", depth=2.0, skip=()):
    """Open covered corridor along X with a walkable stone floor. keep trims the roof; rail: sides with a bench (-1 near, 1 far)."""
    f = Build(name + "_floor")
    with f.at(x, y, 0, rz): f.prism([(-length / 2, -w / 2 - .35), (length / 2, -w / 2 - .35), (length / 2, w / 2 + .35), (-length / 2, w / 2 + .35)], base - depth, base, "stone_pale.slab", "stone.block")
    f.done(walk=True, block=False); b = Build(name); n = bays or max(2, round(length / 2.6)); c = lambda i: -length / 2 + .3 + (length - .6) * i / n
    with b.at(x, y, base, rz):
        for i in range(n + 1):
            for q in (-1, 1):
                if (i, q) in skip: b.tube([(c(i), q * w / 2, 0), (c(i), q * w / 2, .7)], .12, frame, 10); continue
                b.tube([(c(i), q * w / 2, 0), (c(i), q * w / 2, h)], .11, frame, 10)
                with b.at(c(i), q * w / 2): b.lathe([(.20, 0), (.20, .10), (.13, .15)], "stone_pale", 10)
            b.beam((c(i), -w / 2, h - .1), (c(i), w / 2, h - .1), .10, .16, frame)
        for q in (-1, 1):
            b.box(c(0), q * w / 2 - .05, h - .16, c(n), q * w / 2 + .05, h, frame); b.box(c(0), q * w / 2 - .03, h - .52, c(n), q * w / 2 + .03, h - .46, frame)
            for i in range(int((length - .6) / .3)): b.box(c(0) + i * .3, q * w / 2 - .012, h - .5, c(0) + i * .3 + .025, q * w / 2 + .012, h - .14, frame)
        for q in rail: b.box(c(0), q * w / 2 - .18, .42, c(n), q * w / 2 + .18, .49, "wood"); [b.box(c(0) + i * .34, q * w / 2 - .02, .05, c(0) + i * .34 + .04, q * w / 2 + .02, .42, frame) for i in range(int((length - .6) / .34))]
        start = len(b.f); roof(b, length + .7, w + 1.5, h - .02, rise, gable=.35, lift=.22, tile=tile)
        if keep: bite(b, start, keep); rafters(b, length + .7, w + 1.5, h - .02, rise, keep, int(x), gable=.35, log=frame, loss=.4)
        if lamps:
            for i in range(0, n, lamps):
                p = b.stack[-1] @ Vector(((c(i) + c(i + 1)) / 2, -w / 2 - .32, h - .1))
                if keep is None or keep(*p): b.beam(((c(i) + c(i + 1)) / 2, -w / 2, h - .12), ((c(i) + c(i + 1)) / 2, -w / 2 - .36, h - .12), .05, .05, frame); palace_lamp(b, (c(i) + c(i + 1)) / 2, -w / 2 - .32, h - .12, .85, glow, lit)
    return b.done()


def dream_door(x, y, z=0.0, rz=0.0, w=2.2, h=3.2, open_=.0, frame="wood_red", glow=None):
    """A door standing free: posts, lintel, small tiled roof, two leaves, a sign board."""
    b = Build("dream_door")
    with b.at(x, y, z, rz):
        for q in (-1, 1):
            b.tube([(q * w / 2, 0, 0), (q * w / 2, 0, h)], .14, frame, 12); b.box(q * w / 2 - .32, -.42, 0, q * w / 2 + .32, .42, .28, "stone_pale")
            with b.at(q * (w / 2 - .12), 0, 0, -q * open_):
                b.box(min(0, -q * (w / 2 - .14)), -.04, .14, max(0, -q * (w / 2 - .14)), .04, h - .45, "wood_red")
                for i in range(5):
                    for k in range(4): b.box(-q * (.16 + .19 * k) - .03, -.07, .5 + i * .42, -q * (.16 + .19 * k) + .03, -.04, .56 + i * .42, "gold")
        b.box(-w / 2 - .35, -.12, h - .42, w / 2 + .35, .12, h - .12, frame); b.box(-w / 2, -.2, 0, w / 2, .2, .14, "stone_pale")
        if glow: b.box(-w / 2 + .15, .10, .15, w / 2 - .15, .13, h - .45, glow); lamp(b, 0, -.6, h * .42, energy=190 if glow == "glow_dawn" else 130, colour=(1.0, .24, .36) if glow == "glow_dawn" else WHITE)
        b.box(-.42, -.22, h - .55, .42, -.14, h + .15, "wood_dark"); crest(b, 0, h - .2, -.22, .62, "gold", False)
        with b.at(0, 0, h): roof(b, w + 1.5, 1.5, 0, .6, gable=.4, lift=.25, pitch=.2); close_gables(b, w + 1.5, 1.5, .6, .4)
    return b.done()


def round_steps(x, y, z, r0, tiers, rise=.17, run=.42, material="marble", a0=0.0, a1=math.tau, name="terrace_step"):
    """Concentric steps going down from radius r0 at height z."""
    b = Build(name)
    for i in range(tiers): b.prism(ngon(x, y, r0 + run * (i + 1), 64), z - rise * (i + 1) - 1.6, z - rise * (i + 1), material, material)
    return b.done(walk=True, block=False)


def balustrade(points, z=0.0, h=.85, material="marble", gap=1.5, broken=(), name="balustrade", closed=False):
    """Stone rail with lotus-bud posts along a line; broken: indices of panels that fell."""
    pts = list(points) + ([points[0]] if closed else []); b = Build(name); k = 0
    for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
        L, a = math.hypot(x1 - x0, y1 - y0), math.atan2(y1 - y0, x1 - x0); n = max(1, round(L / gap))
        with b.at(x0, y0, z, a):
            for i in range(n + 1):
                p = L * i / n; hh = h if k % 7 != 5 or not broken else h * .6; e = .10 + .012 * ((k * 7 + i * 3 + int(x0 * 5 + y0 * 3)) % 11) / 11; b.box(p - e, -e, -.02, p + e, e, hh + .11 + e * .1, material)
                if hh == h:
                    with b.at(p, 0, h + .12): b.lathe([(.06, 0), (.12, .06), (.11, .16), (.02, .28)], material, 8)
                if i < n:
                    if k not in broken:
                        q = L * (i + 1) / n; b.box(p + .1, -.06, h * .82, q - .1, .06, h, material); b.box(p + .1, -.045, .05, q - .1, .045, h * .55, material); b.box((p + q) / 2 - .07, -.05, h * .5, (p + q) / 2 + .07, .05, h * .85, material)
                    k += 1
    return b.done()


# ---------------------------------------------------------------- plants
def bare_tree(x, y, z=0.0, h=5.0, seed=0, material="bark", blossoms=None, lean=.5, spread=1.0, dense=9):
    """Old leafless tree with a twisted trunk; blossoms: material of sparse flowers on the twigs."""
    r = random.Random(seed + int(x * 3 + y)); b = Build("tree")
    def branch(p, d, L, rad, depth):
        pts = [p]; k = 5
        for i in range(k): d = (d + Vector((r.uniform(-.35, .35), r.uniform(-.35, .35), r.uniform(-.12, .22)))).normalized(); pts.append(pts[-1] + d * L / k)
        b.tube(pts, [rad * (1 - .55 * i / k) for i in range(k + 1)], material, 8 if depth > 2 else 5)
        if depth:
            for i in range(r.randint(2, 3) + (depth > 2)):
                a = r.uniform(0, 6.3); s = pts[r.randint(2, k)]; branch(s, (d * .5 + Vector((math.cos(a) * spread, math.sin(a) * spread, r.uniform(.05, .6)))).normalized(), L * r.uniform(.5, .72), rad * .48, depth - 1)
        if blossoms and depth < 2:
            for q in pts[1:]:
                for _ in range(dense): b.leaf(q + Vector((r.gauss(0, .22), r.gauss(0, .22), r.gauss(0, .16))), (r.uniform(-1, 1), r.uniform(-1, 1), r.uniform(-.4, .6)), .19, .15, blossoms, .1)
    with b.at(x, y, z): branch(Vector((0, 0, -.1)), Vector((lean * math.cos(seed), lean * math.sin(seed), 1)).normalized(), h * .5, .05 * h + .04, 3)
    return b.done()


def vines(lines, material="leaf", seed=0, pale="leaf_pale"):
    """Creepers hanging down a wall. lines: (x, y, z top, length)."""
    r = random.Random(seed); b = Build("shrub_vine")
    for x, y, z, L in lines:
        for _ in range(3):
            px, py = x + r.uniform(-.35, .35), y; n = int(L * r.uniform(.6, 1) / .13)
            for i in range(n):
                px += r.uniform(-.05, .05); b.leaf((px, py - .05, z - i * .13), (r.uniform(-1, 1), -.6, -.7), .24, .15, material if r.random() < .6 else pale, .2)
    return b.done(block=False)


# ---------------------------------------------------------------- palace pieces
def palace(name, x, y, w, d, rz=0.0, base=1.0, h=3.6, bays=5, frame="wood_red", lit=True, open_bay=None, keep=None, tile="tile", rise=3.0, lamps=True, steps=(0,), step_w=3.4, upper=1.3, glow="paper"):
    """Great hall under a double roof. keep(x, y, z) cuts both roofs where they fell in."""
    podium(name, x, y, w + 3.6, d + 3.4, base, rz, steps=steps, step_w=step_w); b = Build(name)
    with b.at(x, y, base, rz):
        storey(b, w, d, 0, h, bays, open_bay=open_bay, lit=lit, frame=frame); keep and open_ceiling(b, w, d, h, keep)
        if open_bay is not None: x0, L = -w / 2 + w * open_bay / bays + .13, w / bays - .26; [lattice(b, x0 + L * k / 3, x0 + L * (k + 1) / 3, 0, h - .26, -d / 2 + 1.14, True, frame) for k in range(3)]
        start = len(b.f); eave = lambda px: keep is None or keep(*(b.stack[-1] @ Vector((px, -d / 2 - .75, h))))
        roof(b, w + 3.0, d + 3.0, h - .05, 1.05, skirt=1.7, lift=.5, tile=tile); storey(b, w - 1.2, d - 1.2, h + .8, upper, bays, lit=False, frame=frame); keep and open_ceiling(b, w - 1.2, d - 1.2, h + .8 + upper, keep); roof(b, w + 1.2, d + 1.2, h + .8 + upper, rise, gable=min(d * .24, 2.0), lift=.7, tile=tile)
        if keep: bite(b, start, keep); fallen_in(b, w, d, h, upper, rise, bays, keep, frame, int(x + y))
        if lamps:
            for i in (i for i in range(bays) if eave(-w / 2 + w * (i + .5) / bays)): palace_lamp(b, -w / 2 + w * (i + .5) / bays, -d / 2 - .75, h - .35, 1.1, glow, lit)
    return b.done()


def causeway(name, x0, y0, x1, y1, w=2.8, z=0.012, depth=2.4, top="marble.slab", side="basalt_pale.block", rails=(-1, 1), broken=(), rail="marble", lip=True):
    """Straight stone walkway with kerbs and rails. rails: -1 right hand of the direction, 1 left hand."""
    L, a = math.hypot(x1 - x0, y1 - y0), math.atan2(y1 - y0, x1 - x0); b = Build(name)
    with b.at(x0, y0, 0, a): b.prism([(0, -w / 2), (L, -w / 2), (L, w / 2), (0, w / 2)], z - depth, z, top, side)
    b.done(walk=True, block=False); nx, ny = -math.sin(a), math.cos(a)
    if lip:
        k = Build(name + "_lip")
        with k.at(x0, y0, 0, a): [k.box(0, q * w / 2 - .22, z - .16, L, q * w / 2 + .10 * q + .12, z + .06, rail) for q in (-1, 1)]
        k.done(walk=True, block=False)
    for q in rails: balustrade([(x0 + nx * q * w / 2, y0 + ny * q * w / 2), (x1 + nx * q * w / 2, y1 + ny * q * w / 2)], z + .05, .8, rail, 1.6, broken)


def moon_ring(x, y, z=0.0, R=2.6, rz=math.pi / 4, metal="bronze", glow="glow_moon"):
    """Upright ritual ring holding a crescent, two serpents rising along its foot."""
    b = Build("moon_ring"); c = R + .75
    with b.at(x, y, z, rz):
        b.box(-R * .95, -.7, 0, R * .95, .7, .35, "marble"); b.box(-R * .7, -.5, .35, R * .7, .5, .75, "basalt_pale")
        b.tube([(math.sin(k * math.tau / 48) * R, 0, c - math.cos(k * math.tau / 48) * R) for k in range(49)], .22, metal, 10, False)
        for rr in (.86, 1.0): b.tube([(math.sin(k * math.tau / 48) * R * rr, -.2 if rr == 1 else 0, c - math.cos(k * math.tau / 48) * R * rr) for k in range(49)], .045, "bronze_gold", 6, False)
        for k in range(16):
            a = k * math.tau / 16
            with b.at(math.sin(a) * R, -.23, c - math.cos(a) * R, rx=Q): b.lathe([(.09, -.04), (.09, .06)], "bronze_gold", 8)
        n, r0 = 28, R * .66; out = [(math.cos(a) * r0, math.sin(a) * r0) for a in (math.pi * (.98 + 1.04 * i / n) for i in range(n + 1))]; inn = [(px * .92, pz * .62 + r0 * .16) for px, pz in out]
        with b.at(0, 0, c - R * .08, ry=.42):
            vs = [(px, yy, pz) for yy in (-.09, .09) for (o, i_) in zip(out, inn) for px, pz in (o, i_)]; m = 2 * (n + 1)
            for k in range(n): b.add([vs[2 * k], vs[2 * k + 1], vs[2 * k + 3], vs[2 * k + 2]], [(0, 1, 2, 3), (3, 2, 1, 0)], glow); b.add([vs[m + 2 * k], vs[m + 2 * k + 1], vs[m + 2 * k + 3], vs[m + 2 * k + 2]], [(0, 1, 2, 3), (3, 2, 1, 0)], glow)
        for px in (-R * .3, R * .3): b.tube([(px, 0, c - R * .95), (px * .9, 0, c - R * .60)], .05, metal, 6)
        lamp(b, 0, -.7, c, energy=70, colour=(.66, .84, 1.0))
        for q in (-1, 1): serpent(b, [(q * (R * .2 + .5 * i * .5), .55 + .12 * math.sin(i * 1.4), .5 + .06 * i) for i in range(5)] + [(q * (R * 1.02 + .22 * math.sin(i * .9)), .1 * math.cos(i), .7 + i * .34) for i in range(8)], .24, "scale", head=(q * .5, -1, .05), out=lambda p: (p.x, -.3, 0))
    return b.done()


def spine(pts, step):
    """Smooth curve through pts, cut into equal steps."""
    p = [Vector(q) for q in pts]; p = [p[0] * 2 - p[1]] + p + [p[-1] * 2 - p[-2]]; fine = []
    for i in range(1, len(p) - 2):
        a, b, c, d = p[i - 1:i + 3]
        for k in range(40): t = k / 40; fine.append(.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t ** 3))
    fine.append(p[-2]); out, rest = [fine[0]], 0.0
    for a, b in zip(fine, fine[1:]):
        L = (b - a).length
        while rest + L >= step and L > 0: a = a.lerp(b, (step - rest) / L); L = (b - a).length; rest = 0.0; out.append(a)
        rest += L
    return out


SCALE = [(.30, 0, .012), (.22, .62, .010), (-.20, 1.0, .03), (-.62, .74, .09), (-.98, 0, .15), (-.62, -.74, .09), (-.20, -1.0, .03), (.22, -.62, .010)]


def scale_row(b, at, i, row, q, step, reach, body, crest, k):
    """One row of scales on a body of radius q, as far as the angle reach on either side; at(i, angle, height) is a point on the skin. Returns the length of a scale in steps."""
    size = max(.10, .40 * q); g = size / step; count = max(5, round(2 * reach * q / (size * .92))); half = reach / count
    for w in range(count + row % 2):
        a = -reach + half * (2 * w + (0 if row % 2 else 1)); b.add([at(i + u * g, a + v * half * 1.06, h * size) for u, v, h in SCALE] + [at(i - .30 * g, a, .155 * size)], [(8, j, (j + 1) % 8) for j in range(8)], body if k.random() < .8 else crest)
    return g


def dragon(pts, r, z=0.0, look=(1, -1, -.2), body="jade", other="jade_deep", belly="marble", crest="jade_pale", horn="marble", name="dragon", out=None, eyes="amber", block=True):
    """Carved stone dragon along pts (tail first, heights above z): one tapering body under overlapping scales, belly plates, a ridge of fins, a mane, antlers, whiskers. look: where the head points. out(p): the way its back points at p, else the back stays on top."""
    step = .07; c = spine(pts, step); n = len(c); L = n * step; ease = lambda a, b_, t: (lambda q: q * q * (3 - 2 * q))(max(0, min(1, (t - a) / (b_ - a)))); up = Vector((0, 0, 1)); k = random.Random(5)
    rad = [r * (.07 + .93 * ease(-.02, .38, i / n)) * (1 - .28 * ease(.72, .96, i / n)) for i in range(n)]; T = [(c[min(n - 1, i + 1)] - c[max(0, i - 1)]).normalized() for i in range(n)]; D = []; d = up
    for i, t in enumerate(T):  # the back stays on top as far as the curve allows
        if out: d = out(c[i]); D.append((d - t * d.dot(t)).normalized()); continue
        d = d - t * d.dot(t); d.normalize(); flat = up - t * t.z
        if flat.length > .3: d = (d + flat.normalized() * .10 * (1 - abs(t.z))).normalized(); d = (d - t * d.dot(t)).normalized()
        D.append(d.copy())
    def at(i, a, h=0.0):
        """Point on the skin at step i (float), angle a from the back, h above it."""
        i = max(0, min(n - 1.001, i)); j = int(i); f = i - j; t, e, q = T[j].lerp(T[j + 1], f), D[j].lerp(D[j + 1], f), rad[j] * (1 - f) + rad[j + 1] * f; return c[j].lerp(c[j + 1], f) + (e * math.cos(a) * 1.05 + t.cross(e) * math.sin(a) * .97) * (q + h)
    m = 28; belt = [abs(a - m / 2) <= m * .17 for a in range(m)]; b = Build(name); s0 = 0.0; saw = []
    for i in range(n): s0 += step / max(.10, rad[i] * .42); saw.append(1 - s0 % 1)
    vs = [at(i, j * math.tau / m, rad[i] * (.075 * saw[i] if abs(j - m / 2) <= m * .17 else -.02)) for i in range(n) for j in range(m)]; quad = lambda i, j: (i * m + j, i * m + (j + 1) % m, (i + 1) * m + (j + 1) % m, (i + 1) * m + j); on = lambda j: belt[j] and belt[(j + 1) % m]
    with b.at(0, 0, z):
        b.add(vs, [quad(i, j) for i in range(n - 1) for j in range(m) if on(j)], belly, True); b.add(vs, [quad(i, j) for i in range(n - 1) for j in range(m) if not on(j)], other, True)
        i = 2.0; row = 0
        while i < n - 2:  # scales, each lying over the one behind it
            i += .62 * scale_row(b, at, i, row, rad[int(i)], step, 2.10, body, crest, k); row += 1
        i = 6.0; big = 0
        while i < n - 5:  # ridge
            q = rad[int(i)]; h = q * (.95 if big % 2 == 0 else .62); side = T[int(i)].cross(D[int(i)]); g = q / step; th = side * q * .10
            line = [(.42, .0, 1), (.10, .42, .7), (-.42, .80, .4), (-.98, 1.0, 0), (-.50, .46, .7), (-.38, .0, 1)]; ps = [at(i + u * g * .8, 0, h * v - .02) for u, v, _ in line]; b.add([p + th * t for p, (_, _, t) in zip(ps, line)] + [p - th * t for p, (_, _, t) in zip(ps, line)], [(0, 1, 2, 3, 4, 5), (11, 10, 9, 8, 7, 6)] + [(j + 6, j + 7, j + 1, j) for j in range(5)], crest)
            i += .74 * g; big += 1
        # neck mane: loose locks of uneven length, and a tuft at the end of the tail
        q = rad[-1]; g = q / step
        for w in range(46):
            a = k.uniform(-2.2, 2.2); i = n - 3 - k.uniform(0, 1.7) * g; long = k.uniform(1.3, 2.7); wave = math.copysign(k.uniform(.06, .20), a); lift = k.uniform(.16, .40)
            b.tube([at(i, a, -.12 * q), at(i - .30 * long * g, a + wave, lift * q), at(i - .62 * long * g, a - wave * .7, (lift + .05) * q), at(i - .86 * long * g, a + wave * .5, lift * q), at(i - long * g, a + wave * 1.6, (lift + .22) * q)], [.12 * q, .19 * q, .16 * q, .09 * q, .010], crest, 6)
        for w in range(9): a = w * math.tau / 9; o = -T[0]; side = (D[0] * math.cos(a) + T[0].cross(D[0]) * math.sin(a)); b.tube([c[2], c[0] + o * r * .30 + side * r * .22, c[0] + o * r * .75 + side * r * .20, c[0] + o * r * (1.25 + .3 * (w % 2)) + side * r * .42], [.05 * r, .11 * r, .08 * r, .008], crest, 6)
    b.done(block=block); dragon_head(c[-1] + up * z, look, r * .92, body, belly, crest, horn, name + "_head", eyes, block)


def dragon_head(p, look, q, body, belly, crest, horn, name, eyes="amber", block=True):
    """Skull, brows, cheeks and open jaws melted into one carved piece; teeth, antlers, whiskers and beard set on it. q: half the height of the skull."""
    f = Vector(look).normalized(); l = Vector((0, 0, 1)).cross(f).normalized(); u = f.cross(l); w = lambda x, y, z: p + (f * x + l * y + u * z) * q; b = Build(name)
    def ball(x, y, z, rx, ry, rz, pitch=0.0, yaw=0.0, mat_=body, to=b):
        vs = []
        for i in range(9):
            for j in range(16):
                a, t = math.pi * i / 8, math.tau * j / 16; v = Vector((math.cos(a) * rx, math.sin(a) * math.cos(t) * ry, math.sin(a) * math.sin(t) * rz)); cx, sx = math.cos(pitch), math.sin(pitch); v = Vector((v.x * cx - v.z * sx, v.y, v.x * sx + v.z * cx)); cx, sx = math.cos(yaw), math.sin(yaw); vs.append(w(x + v.x * cx - v.y * sx, y + v.x * sx + v.y * cx, z + v.z))
        to.add(vs, [(i * 16 + j, i * 16 + (j + 1) % 16, (i + 1) * 16 + (j + 1) % 16, (i + 1) * 16 + j) for i in range(8) for j in range(16)], mat_, True)
    for part in ((-.15, 0, .22, 1.0, .82, .74), (1.05, 0, .10, 1.10, .54, .38), (1.98, 0, .24, .40, .46, .33), (.95, 0, -.66, 1.20, .42, .21, -.20), (1.90, 0, -.88, .32, .32, .22), (0, 0, -.42, .75, .64, .44), (-.95, 0, -.05, .95, .80, .80), (1.0, 0, .36, .85, .20, .26)): ball(*part)
    for s in (-1, 1):
        for part in ((2.18, .27 * s, .40, .22, .18, .18), (1.20, .38 * s, -.08, 1.0, .20, .20), (.55, .48 * s, .70, .56, .20, .19, .28, .25 * s), (-.05, .66 * s, -.10, .64, .30, .50), (.35, .60 * s, .28, .40, .22, .22)): ball(*part)
    o = b.done(block=block); m = o.modifiers.new("melt", "REMESH"); m.mode = "VOXEL"; m.voxel_size = .05 * q; m.use_smooth_shade = True; m = o.modifiers.new("soft", "SMOOTH"); m.factor = .5; m.iterations = 5
    b = Build(name + "_parts"); line = lambda ps, rs, mat_, n=8: b.tube([w(*e) for e in ps], [e * q for e in rs], mat_, n)
    for s in (-1, 1):
        ball(.76, .60 * s, .44, .14, .14, .12, mat_=eyes, to=b); ball(.86, .67 * s, .44, .06, .05, .09, mat_="ink", to=b)
        line([(-.20, .42 * s, .80), (-.70, .64 * s, 1.40), (-1.35, .82 * s, 1.75), (-2.10, .92 * s, 2.30)], [.17, .15, .11, .015], horn); line([(-.66, .62 * s, 1.36), (-.50, .82 * s, 1.80), (-.62, .92 * s, 2.25)], [.12, .09, .012], horn); line([(-1.30, .81 * s, 1.72), (-1.30, 1.08 * s, 2.10), (-1.52, 1.22 * s, 2.45)], [.10, .07, .012], horn)
        line([(-.40, .74 * s, .42), (-.85, 1.12 * s, .58), (-1.35, 1.36 * s, .50)], [.12, .22, .015], body); line([(2.05, .42 * s, .10), (2.45, .95 * s, .28), (2.20, 1.65 * s, .05), (1.50, 2.10 * s, -.45), (.85, 2.35 * s, -.35), (.30, 2.85 * s, -.70)], [.085, .075, .065, .05, .035, .01], crest)
        line([(1.86, .33 * s, -.14), (1.90, .35 * s, -.38), (1.84, .35 * s, -.58)], [.10, .07, .008], horn); line([(1.66, .30 * s, -.72), (1.68, .33 * s, -.50), (1.62, .34 * s, -.30)], [.085, .06, .008], horn)
        for i in range(6): line([(1.60 - i * .22, .40 * s, -.20), (1.60 - i * .22, .40 * s, -.36)], [.06, .008], horn, 6); line([(1.42 - i * .20, .36 * s, -.58 - .02 * i), (1.42 - i * .20, .37 * s, -.44 - .02 * i)], [.05, .008], horn, 6)
        for i in range(6):  # cheek locks
            zz = .62 - .26 * i; line([(-.20, .80 * s, zz * .9), (-.80, 1.16 * s, zz * 1.1), (-1.45, 1.22 * s, zz * 1.2 + .10), (-2.10, 1.42 * s, zz * 1.35 - .06)], [.12, .19, .13, .012], crest, 6)
    for i in range(7): y = (i - 3) * .12; line([(1.72 - .06 * abs(i - 3), y, -1.02), (1.50, y * 1.5, -1.42), (1.20, y * 1.9, -1.72), (.92 - .1 * (i % 2), y * 2.2, -2.15)], [.08, .10, .07, .01], crest, 6)
    for i in range(5): line([(-.35, (i - 2) * .22, .92), (-.95, (i - 2) * .28, 1.22), (-1.60, (i - 2) * .32, 1.12), (-2.30, (i - 2) * .40, 1.30)], [.12, .18, .13, .012], crest, 6)
    b.done(block=block)


# ---------------------------------------------------------------- waterways
def turf_edge(base, moss):
    """Bank material on which the moss thins out towards the water line; still_water levels are set by islet()."""
    key = f"{base}_{moss}_turf"
    if key in PALETTE: return key
    PALETTE[key] = PALETTE[base]; nt = mat(key).node_tree; new = nt.nodes.new; tint = next(n for n in nt.nodes if n.type == "MAP_RANGE")
    at, n, add, rng, tone, mix = (new("ShaderNode" + k) for k in ("Attribute", "TexNoise", "Math", "MapRange", "VectorMath", "Mix")); at.attribute_name = "shore"; mix.data_type = "RGBA"; add.operation, tone.operation = "MULTIPLY_ADD", "SCALE"
    n.inputs["Scale"].default_value = 3.4; n.inputs["Detail"].default_value = 7; add.inputs[1].default_value = .7; rng.interpolation_type = "SMOOTHSTEP"; rng.inputs[1].default_value, rng.inputs[2].default_value = .46, .66; tone.inputs[0].default_value = PALETTE[moss][0]
    base = nt.nodes["Principled BSDF"].inputs["Base Color"]; under = base.links[0].from_socket; geo = new("ShaderNodeNewGeometry")
    for a, c in ((geo.outputs["Position"], n.inputs["Vector"]), (n.outputs["Fac"], add.inputs[0]), (at.outputs["Fac"], add.inputs[2]), (add.outputs[0], rng.inputs[0]), (tint.outputs[0], tone.inputs["Scale"]), (rng.outputs[0], mix.inputs[0]), (under, mix.inputs[6]), (tone.outputs[0], mix.inputs[7]), (mix.outputs[2], base)): nt.links.new(a, c)
    return key


def depth_in(poly, x, y):
    """Distance to the outline, positive inside."""
    best = 1e9
    for (ax, ay), (cx, cy) in zip(poly, poly[1:] + poly[:1]):
        dx, dy = cx - ax, cy - ay; t = max(0, min(1, ((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy + 1e-9))); best = min(best, math.hypot(x - ax - dx * t, y - ay - dy * t))
    return best if inside(poly, x, y) else -best


def islet(name, poly, z=.25, water=-.6, material="moss", bank="soil", slope=1.5, step=.17, bumps=.08, stones=0, paths=()):
    """Natural island: level inside, falling into the water at its edge. Only the dry part in sight can be walked on: behind the crest feet would stand against the water. stones: groups of boulders on the shore. paths: outlines where feet have worn the turf down to the soil."""
    xs, ys = [p[0] for p in poly], [p[1] for p in poly]; x0, y0, x1, y1 = min(xs) - 2, min(ys) - 2, max(xs) + 2, max(ys) + 2
    def height(x, y):
        t = max(0, min(1, (depth_in(poly, x, y) + slope * .45) / slope)); t = t * t * (3 - 2 * t); return water - .7 + (z - water + .7) * t + bumps * math.sin(x * 1.3 + y * .7) * math.sin(y * 1.1) * t + .05 * noise.noise(Vector((x * 1.9, y * 1.9, 0))) * t
    nx, ny = round((x1 - x0) / step), round((y1 - y0) / step); p = lambda i, j: (x0 + (x1 - x0) * i / nx, y0 + (y1 - y0) * j / ny); verts = [(*p(i, j), height(*p(i, j))) for j in range(ny + 1) for i in range(nx + 1)]
    dry, wet = [], []
    for j in range(ny):
        for i in range(nx):
            f = (j * (nx + 1) + i, j * (nx + 1) + i + 1, (j + 1) * (nx + 1) + i + 1, (j + 1) * (nx + 1) + i); low = min(verts[k][2] for k in f); fall = (verts[f[3]][2] - verts[f[1]][2]) / (step * 1.414)  # along the line of sight
            if low > water + .12 and fall > -.6: dry.append(f)
            elif max(verts[k][2] for k in f) > water - .65: wet.append(f)
    turf = turf_edge(bank, material)  # both parts share it, so no seam shows where the walkable part ends
    for part, faces in ((name, dry), (name + "_bank", wet)):
        b = Build(part); b.add(verts, faces, turf, True); o = b.done(walk=part == name, block=False); a = o.data.attributes.new("shore", "FLOAT", "POINT"); a.data.foreach_set("value", [max(0, min([v.co.z - water] + [.16 - .5 * depth_in(q, v.co.x, v.co.y) for q in paths])) for v in o.data.vertices])
    k = random.Random(stones + int(x0 * 7 + y0 * 3)); n = len(poly)
    for _ in range(stones):
        i = k.randrange(n)
        for q in range(k.randint(2, 4)): px, py = poly[(i + q) % n]; rock(px + k.uniform(-.22, .22), py + k.uniform(-.22, .22), water - .06, k.uniform(.30, .50) if q == 0 else k.uniform(.12, .27), .66)


def kiosk(name, x, y, w=3.4, z=0.0, rz=0.0, h=2.7, rise=1.7, frame="wood_red", tile="tile", keep=None, floor=.18, lit=True, rail=(1, 3)):
    """Open square rain shelter under a pointed roof."""
    f = Build(name + "_floor")
    with f.at(x, y, z, rz): f.box(-w / 2 - .3, -w / 2 - .3, -1.2, w / 2 + .3, w / 2 + .3, floor, "stone_pale.slab")
    f.done(walk=True, block=False); b = Build(name)
    with b.at(x, y, z + floor, rz):
        for sx in (-1, 1):
            for sy in (-1, 1):
                b.tube([(sx * w / 2, sy * w / 2, 0), (sx * w / 2, sy * w / 2, h)], .12, frame, 10)
                with b.at(sx * w / 2, sy * w / 2): b.lathe([(.22, 0), (.22, .1), (.14, .16)], "stone_pale", 10)
        for side in range(4):
            with b.at(rz=side * Q):
                b.box(-w / 2, -w / 2 - .05, h - .18, w / 2, -w / 2 + .05, h, frame); b.box(-w / 2, -w / 2 - .03, h - .52, w / 2, -w / 2 + .03, h - .46, frame); [b.box(-w / 2 + i * .3, -w / 2 - .012, h - .5, -w / 2 + i * .3 + .025, -w / 2 + .012, h - .15, frame) for i in range(int(w / .3))]
                if side in rail: b.box(-w / 2, -w / 2 - .16, .42, w / 2, -w / 2 + .16, .49, "wood"); [b.box(-w / 2 + i * .34, -w / 2 - .02, .02, -w / 2 + i * .34 + .04, -w / 2 + .02, .42, frame) for i in range(int(w / .34))]
        start = len(b.f); roof(b, w + 1.7, w + 1.7, h - .02, rise, gable=None, lift=.45, tile=tile); peak = (b.stack[-1] @ Vector((0, 0, h + rise))).z; bite(b, start, lambda px, py, pz: pz < peak - .02)
        if keep: bite(b, start, keep); rafters(b, w + 1.7, w + 1.7, h - .02, rise, keep, int(x), log=frame, pitch=.4)
        b.lathe([(.16, h + rise), (.20, h + rise + .16), (.10, h + rise + .30), (.17, h + rise + .46), (.02, h + rise + .75)], "tile_ridge", 10)
        if lit: palace_lamp(b, w / 2 + .45, -w / 2 - .45, h - .1, .95)
    return b.done()


def qin(x, y, z=0.0, rz=0.0):
    """Seven-string zither on a low table, two strings broken and curling."""
    b = Build("qin")
    with b.at(x, y, z, rz):
        b.box(-.85, -.26, .42, .85, .26, .48, "wood"); [b.box(px - .05, -.22, 0, px + .05, .22, .42, "wood_dark") for px in (-.65, .65)]
        poly = [(-.78, -.09), (-.35, -.10), (-.28, -.075), (.45, -.10), (.55, -.08), (.75, -.12), (.78, .12), (.55, .08), (.45, .10), (-.28, .075), (-.35, .10), (-.78, .09)]
        b.prism(poly, .52, .58, "clay"); [b.box(-.72, -.06 + .024 * k, .585, .70, -.054 + .024 * k, .59, "cloth_pale") for k in range(5)]; [b.box(-.6 + .1 * k, .085, .58, -.585 + .1 * k, .10, .592, "gold") for k in range(12)]
        for q in (0, 1): b.tube([(.68, .07 + .02 * q, .59), (.4, .16 + .05 * q, .72), (.15, .26 + .1 * q, .60), (.22, .34 + .1 * q, .48)], .008, "cloth_pale", 4)
        b.box(-.35, -.95, 0, .35, -.45, .10, "straw")
    return b.done()


def fall_frame(x, y, z=-.6, rz=0.0, w=3.0, h=4.2, tint=(.06, .40, .78), glow=.9, stone="stone_pale"):
    """Two carved pillars standing in the water with a sheet of water falling from their beam."""
    b = Build("fall_frame")
    with b.at(x, y, z, rz):
        for q in (-1, 1): b.box(q * w / 2 - .34, -.34, -1, q * w / 2 + .34, .34, .35, stone); b.tube([(q * w / 2, 0, .3), (q * w / 2, 0, h)], .22, stone, 12)
        b.box(-w / 2 - .6, -.26, h - .15, w / 2 + .6, .26, h + .22, stone); b.box(-w / 2 - .85, -.36, h + .22, w / 2 + .85, .36, h + .38, "tile")
        with b.at(0, 0, h + .38): roof(b, w + 1.9, 1.1, 0, .42, gable=.3, lift=.2, pitch=.2); close_gables(b, w + 1.9, 1.1, .42, .3)
    b.done(); curtain(x, y, z, z + h - .1, w - .5, rz, glow, tint)


# ---------------------------------------------------------------- colours that change with the mood
_MOODS = {}


def by_mood(name, **looks):
    """Give a material another colour (and glow strength) in some moods: by_mood("glow_moon", lifeline=((1, .3, .1), 5))."""
    mat(name); _MOODS[name] = looks
    if _recolour not in bpy.app.handlers.render_pre: bpy.app.handlers.render_pre.append(_recolour)


def mood_light(mood, x, y, z, energy, colour, radius=.4):
    """A point light that burns in one mood only."""
    d = bpy.data.lights.new("mood_light", "POINT"); d.color = colour; d.shadow_soft_size = radius; d.energy = 0; d["mood"], d["glow"] = mood, float(energy)
    o = bpy.data.objects.new("mood_light", d); o.location = (x, y, z); bpy.context.scene.collection.objects.link(o)
    if _recolour not in bpy.app.handlers.render_pre: bpy.app.handlers.render_pre.append(_recolour)


_SKY = {}


def sky_card(**moods):
    """Clouds and stars that only the water sees, so that still water is never one flat colour. mood=(dark, light, star brightness)."""
    _SKY.update(moods); m = bpy.data.materials.new("sky_card"); m.use_nodes = True; nt = m.node_tree; nt.nodes.clear(); new = nt.nodes.new
    out, em, geo, sc, n, rng, mix, vor, dot, star = (new(k) for k in ("ShaderNodeOutputMaterial", "ShaderNodeEmission", "ShaderNodeTexCoord", "ShaderNodeVectorMath", "ShaderNodeTexNoise", "ShaderNodeMapRange", "ShaderNodeMix", "ShaderNodeTexVoronoi", "ShaderNodeMapRange", "ShaderNodeMix"))
    mix.data_type = star.data_type = "RGBA"; mix.name, star.name = "sky_mix", "sky_star"; sc.operation = "MULTIPLY"; sc.inputs[1].default_value = (.055, .10, 1); n.inputs["Scale"].default_value = 1.0; n.inputs["Detail"].default_value = 7; n.inputs["Distortion"].default_value = .7
    rng.inputs[1].default_value, rng.inputs[2].default_value = .36, .66; vor.inputs["Scale"].default_value = .75; dot.inputs[1].default_value, dot.inputs[2].default_value, dot.inputs[3].default_value, dot.inputs[4].default_value = .05, .10, 1, 0
    for a, b in ((geo.outputs["Object"], sc.inputs[0]), (sc.outputs[0], n.inputs["Vector"]), (n.outputs["Fac"], rng.inputs[0]), (rng.outputs[0], mix.inputs[0]), (geo.outputs["Object"], vor.inputs["Vector"]), (vor.outputs["Distance"], dot.inputs[0]), (dot.outputs[0], star.inputs[0]), (mix.outputs[2], star.inputs[6]), (star.outputs[2], em.inputs[0]), (em.outputs[0], out.inputs[0])): nt.links.new(a, b)
    PALETTE.setdefault("sky_card", ((0, 0, 0), 1)); e = math.radians(36); ray = Vector((-math.cos(e) * .70711, math.cos(e) * .70711, math.sin(e))); b = Build("sky_card"); b.add([(-60, -45, 0), (60, -45, 0), (60, 45, 0), (-60, 45, 0)], [(0, 1, 2, 3)], "sky_card"); o = b.done(block=False)
    o.location = ray * 160; o.rotation_euler = ray.to_track_quat("Z", "Y").to_euler(); o.visible_camera = o.visible_diffuse = o.visible_shadow = o.visible_transmission = False
    if _recolour not in bpy.app.handlers.render_pre: bpy.app.handlers.render_pre.append(_recolour)


def _recolour(scene, *_):
    mood = scene.render.filepath.split("beauty.")[-1].split(".")[0]
    if mood in _SKY:
        dark, light, glint = _SKY[mood]; nodes = bpy.data.materials["sky_card"].node_tree.nodes; nodes["sky_mix"].inputs[6].default_value = (*dark, 1); nodes["sky_mix"].inputs[7].default_value = (*light, 1); nodes["sky_star"].inputs[7].default_value = (*[max(c, glint) for c in light], 1)
    for d in bpy.data.lights:
        if "mood" in d: d.energy = d["glow"] if d["mood"] == mood else 0
    for m in bpy.data.materials:
        if m.node_tree and "mood_amount" in m.node_tree.nodes: n = m.node_tree.nodes["mood_amount"]; n.outputs[0].default_value = float(n.label == mood)
    for name, looks in _MOODS.items():
        if mood not in looks: continue
        colour, glow = looks[mood]
        for n in bpy.data.materials[name].node_tree.nodes:
            if n.type == "VECT_MATH": n.inputs[0].default_value = colour
            if n.type == "BSDF_DIFFUSE": n.inputs[0].default_value = (*colour, 1)
            if n.type == "BSDF_PRINCIPLED" and glow: n.inputs["Emission Color"].default_value = (*colour, 1); n.inputs["Emission Strength"].default_value = glow
            if n.type == "EMISSION": n.inputs[0].default_value = (*colour, 1); n.inputs[1].default_value = glow


# ---------------------------------------------------------------- terraces, peaks, gates
def annulus(name, x, y, r0, r1, z, depth=2.0, top="marble.slab", side="basalt_pale.block", n=72):
    """Ring-shaped floor. r1 may be a function of the angle: a broken rim."""
    out = r1 if callable(r1) else (lambda a: r1); b = Build(name)
    for i in range(n):
        a, c = math.tau * i / n, math.tau * (i + 1) / n; p = lambda t, r, zz: (x + math.cos(t) * r, y + math.sin(t) * r, zz); ra, rc = max(r0 + .01, out(a)), max(r0 + .01, out(c))
        b.add([p(a, r0, z), p(a, ra, z), p(c, rc, z), p(c, r0, z)], [(0, 1, 2, 3)], top); b.add([p(a, ra, z - depth), p(c, rc, z - depth), p(c, rc, z), p(a, ra, z)], [(0, 1, 2, 3)], side); b.add([p(a, r0, z - depth), p(a, r0, z), p(c, r0, z), p(c, r0, z - depth)], [(0, 1, 2, 3)], side)
    return b.done(walk=True, block=False)


def mossy(name, moss="moss", start=.34, full=.72):
    """Let moss creep over a material wherever its surface lies flat enough to hold soil."""
    m = mat(name); nt = m.node_tree; new = nt.nodes.new
    if "moss_mix" in nt.nodes: return
    geo, sep, n, add, rng, tone, mix = (new(k) for k in ("ShaderNodeNewGeometry", "ShaderNodeSeparateXYZ", "ShaderNodeTexNoise", "ShaderNodeMath", "ShaderNodeMapRange", "ShaderNodeMix", "ShaderNodeMix")); mix.name = "moss_mix"; mix.data_type = tone.data_type = "RGBA"; add.operation = "MULTIPLY_ADD"
    colour = PALETTE[moss][0]; n.inputs["Scale"].default_value = 1.9; n.inputs["Detail"].default_value = 8; n.inputs["Roughness"].default_value = .65; add.inputs[1].default_value = 1.1; rng.interpolation_type = "SMOOTHSTEP"; rng.inputs[1].default_value, rng.inputs[2].default_value = start + .55, full + .55
    tone.inputs[6].default_value = (*[c * .6 for c in colour], 1); tone.inputs[7].default_value = (*[c * 1.35 for c in colour], 1); base = nt.nodes["Principled BSDF"].inputs["Base Color"]; under = base.links[0].from_socket
    for a, c in ((geo.outputs["Position"], n.inputs["Vector"]), (geo.outputs["Normal"], sep.inputs[0]), (n.outputs["Fac"], add.inputs[0]), (sep.outputs[2], add.inputs[2]), (add.outputs[0], rng.inputs[0]), (n.outputs["Fac"], tone.inputs[0]), (rng.outputs[0], mix.inputs[0]), (under, mix.inputs[6]), (tone.outputs[2], mix.inputs[7]), (mix.outputs[2], base)): nt.links.new(a, c)


def rock_spring(x, y, z0, z1, rz=0.0, w=.55, material="rockface", tint=(.06, .40, .78), glow=1.0):
    """Water coming out of a cliff: it runs over a rock lip at height z1 and arcs down to z0. Outward is local -Y; it lands about .6 m out."""
    r = random.Random(int(x * 7 + y * 3)); b = Build("spring_rock")
    with b.at(x, y, 0, rz):
        for px, py, pz, q, sq, k in ((0, .72, z1 - .52, .86, .66, 1), (-.74, .62, z1 - .16, .52, .9, 2), (.80, .74, z1 - .05, .60, .95, 3), (.1, 1.35, z1 + .62, .80, .7, 4), (-.62, .55, z1 - 1.25, .60, 1.2, 5), (.66, .70, z1 - 1.5, .66, 1.3, 6), (-.1, .95, z1 - 1.9, .85, 1.2, 7)):
            with b.at(px, py, pz): b.blob(q, material, sq, .32, 3, k)
    b.done(); fall = max(.05, z1 - z0); T = math.sqrt(2 * fall / 9.8); path = [(1.1, z1 + .13, .7), (.6, z1 + .08, .8), (.12, z1 + .05, .9)] + [(-.78 * T * k / 9, z1 + .04 - 4.9 * (T * k / 9) ** 2, .9 + .55 * k / 9) for k in range(10)]; f = Build("fall"); n = 14; key = fall_material(tint, glow)
    with f.at(x, y, 0, rz):
        for sheet, (wide, out) in enumerate(((1.0, 0), (.62, -.06))):
            jag = [r.uniform(-.03, .03) for _ in range(n + 1)]; vs = [((-.5 + i / n) * w * wide * q + .02 * math.sin(i * 2.1 + j), py + out * min(1, j / 3) + jag[i], pz + .02 * sheet - .05 * abs(i / n - .5) * (j < 3)) for j, (py, pz, q) in enumerate(path) for i in range(n + 1)]
            f.add(vs, [(j * (n + 1) + i, j * (n + 1) + i + 1, (j + 1) * (n + 1) + i + 1, (j + 1) * (n + 1) + i) for j in range(len(path) - 1) for i in range(n)], key, True)
        foam(f, w * 1.5, -.78 * T, z0, r, .10)
    return f.done(block=False)


def boulder(b, r, k, material="boulder", squash=.7, detail=4):
    """Add a stone broken along a few planes, its edges worn."""
    import bmesh
    off = Vector((k.uniform(0, 90), k.uniform(0, 90), 0)); wide = k.uniform(.95, 1.35); cuts = [(Vector((k.gauss(0, 1), k.gauss(0, 1), k.gauss(.15, .8))).normalized(), k.uniform(.48, .84)) for _ in range(13)]; bm = bmesh.new(); bmesh.ops.create_icosphere(bm, subdivisions=detail, radius=1); verts = []
    for v in bm.verts:
        p = v.co * (1 + .5 * noise.noise(v.co * 1.1 + off))
        for n, o in cuts: p = p - n * max(0, p.dot(n) - o) * .94
        p = p * (1 + .07 * noise.noise(p * 3.7 + off) + .045 * noise.noise(p * 9 + off)); verts.append((p.x * r * wide, p.y * r, p.z * r * squash))
    b.add(verts, [[v.index for v in f.verts] for f in bm.faces], material, detail > 2); bm.free()


def rock(x, y, z=0.0, r=.8, squash=.75, material="boulder", seed=None):
    """A boulder; moss only where soil holds."""
    k = random.Random(round(x * 31 + y * 17, 2) if seed is None else seed); b = Build("rock")
    if material == "boulder": mossy(material, start=.80, full=1.12)
    with b.at(x, y, z + r * squash * .3, k.uniform(0, 6)): boulder(b, r, k, material, squash)
    return crisp(b.done(), 26)


def peak(x, y, z=-1.0, h=9.0, r=3.2, seed=0, green=True, material="rockface", lean=.12):
    """Sheer limestone pillar: columns split by deep joints and broken into blocks, shrubs on the ledges, pines on top and leaning from the face."""
    k = random.Random(seed); b = Build("peak"); n, m, N = 150, 100, k.randint(13, 17); off = Vector((seed * 5.7, seed * 2.3, 0)); col, cap, row = ([k.uniform(-1, 1) for _ in range(N)], [k.random() for _ in range(N)], [k.uniform(-1, 1) for _ in range(211)]); verts, rad = [], []
    for j in range(m + 1):
        t = j / m; body = (1 - .50 * t ** 1.2) * math.sqrt(max(0, 1 - max(0, (t - .90) / .10) ** 2)) + .02; high = min(t, .9) + .3 * max(0, t - .9); q = min(1, max(0, (t - .895) / .085)); w = 1 - q * q * (3 - 2 * q)  # the joints end where the turf of the plateau begins
        for i in range(n):
            a = i * math.tau / n; c = Vector((math.cos(a), math.sin(a), 0)); up = lambda s: Vector((0, 0, t * s)); u = (i * N / n + .55 * noise.noise(c * 1.7 + off + up(2.1))) % N; iu = int(u) % N; du = min(u % 1, 1 - u % 1)
            v = t * h * .62 + 3.1 * cap[iu] + .35 * noise.noise(c * 2.3 + off + up(3)); dv = min(v % 1, 1 - v % 1)
            f = 1 + .36 * noise.noise(c * 1.2 + off + up(1.5)) + w * (.11 * col[iu] + .08 * row[(iu * 17 + int(v) * 5) % 211] - .14 * max(0, 1 - du / .17) ** 1.5 - .045 * max(0, 1 - dv / .12)) + .05 * noise.noise(c * 6 + off + up(h * 1.1)) + .035 * noise.noise(c * 15 + off + up(h * 2.6))
            rr = r * body * f; rad.append(rr); verts.append((c.x * rr + lean * h * t * t * math.cos(seed), c.y * rr + lean * h * t * t * math.sin(seed), h * high * (1 - .15 * cap[iu] * w * max(0, (t - .55) / .45)) + .03 * h * (1 - w) * noise.noise(c * 2 * body + off)))
    if green: mossy(material)
    with b.at(x, y, z): b.add(verts, [(j * n + i, j * n + (i + 1) % n, (j + 1) * n + (i + 1) % n, (j + 1) * n + i) for j in range(m) for i in range(n)] + [tuple(range(m * n, (m + 1) * n))], material, True)
    crisp(b.done(), 27); ledge = [verts[j * n + i] for j in range(12, m - 14) for i in range(n) if rad[j * n + i] - rad[(j + 2) * n + i] > .17]; k.shuffle(ledge); kept = []
    if green:
        for q in ledge:
            if len(kept) < 11 and all(math.dist(q, w) > 1.1 for w in kept): kept.append(q)
        for i, (px, py, pz) in enumerate(kept): shrub(x + px * .97, y + py * .97, z + pz - .05, k.uniform(.3, .7), seed=i)
        face = [q for q in kept if q[0] - q[1] > r * .5 and .3 * h < q[2] < .75 * h]  # the side the picture shows
        for i, (px, py, pz) in enumerate(face[:2]): pine(x + px * .92, y + py * .92, z + pz - .1, k.uniform(1.7, 2.3), seed + 20 + i, .95, math.atan2(py, px))
        pine(x + verts[-1][0], y + verts[-1][1], z + verts[-1][2] - .1, k.uniform(2.8, 3.8), seed); a = k.uniform(0, 6); pine(x + verts[-1][0] + r * .28 * math.cos(a), y + verts[-1][1] + r * .28 * math.sin(a), z + verts[-1][2] - .5, k.uniform(1.8, 2.4), seed + 3)
        for q in range(5): a = q * 1.25 + seed; shrub(x + verts[-1][0] + r * .27 * math.cos(a), y + verts[-1][1] + r * .27 * math.sin(a), z + verts[-1][2] - .35, k.uniform(.35, .65), seed=q)
        g = Build("grass")
        for _ in range(int(9 * r * r)):
            px, py, pz = verts[round(m * (.9 + .1 * math.sqrt(1 - k.random()))) * n + k.randrange(n)]
            for _ in range(8): a = k.uniform(0, 6.3); g.leaf((x + px + k.uniform(-.13, .13), y + py + k.uniform(-.13, .13), z + pz - .03), (math.cos(a) * .55, math.sin(a) * .55, 1), k.uniform(.13, .27), .034, "leaf_pale" if k.random() < .3 else "moss", .3)
        g.done(block=False)


def shrub(x, y, z=0.0, r_=.6, seed=0, leaf="leaf"):
    import kit
    return kit.shrub(x, y, z, r_, leaf, seed)


def pine(x, y, z=0.0, h=4.5, seed=0, lean=.45, toward=None):
    """Old mountain pine: a leaning, kinked trunk and level boughs that carry flat clouds of needles."""
    r = random.Random(seed + 91); b = Build("tree"); a0 = r.uniform(0, 6.3) if toward is None else toward; n = 9
    def pad(c, R):
        """One cloud of needles: a dark body with lighter tufts standing on it."""
        turn = r.uniform(0, 6.3)
        with b.at(*c): b.blob(R * .78, "needle_dark", .20, .5, 3)
        for _ in range(int(60 + 190 * R)):
            a, q = r.uniform(0, math.tau), math.sqrt(r.random()); d = R * (1 + .20 * math.sin(3 * a + turn) + .12 * math.sin(5 * a - turn)) * q; p = (c[0] + math.cos(a) * d, c[1] + math.sin(a) * d, c[2] + .22 * R * (1 - q * q) + r.uniform(-.02, .05))
            for _ in range(3): b.leaf(p, (math.cos(a) * q + r.uniform(-.6, .6), math.sin(a) * q + r.uniform(-.6, .6), r.uniform(.25, 1)), .05 + h * .04, .036, "needle" if r.random() < .68 else "needle_pale", .05)
    with b.at(x, y, z):
        p = Vector((0, 0, -.25)); t = [p]
        for i in range(n): a, s = a0 + 1.1 * math.sin(i * 1.9 + seed), h / n; p = p + Vector((math.cos(a) * s * lean * (.5 + .9 * (i % 3 == 1)), math.sin(a) * s * lean * (.5 + .9 * (i % 3 == 1)), s * r.uniform(.85, 1.05))); t.append(p)
        b.tube(t, [h * .040 * (1 - .085 * i) * (1.4 if i == 0 else 1) for i in range(n + 1)], "bark", 10)
        for i, (f, reach) in enumerate(((.38, .44), (.50, .40), (.61, .37), (.71, .30), (.81, .24), (.90, .17))):
            q = f * n; s0 = t[int(q)].lerp(t[min(n, int(q) + 1)], q % 1); a = a0 + math.pi * (i % 2) + .6 * math.sin(i * 2.6 + seed); L = h * reach * r.uniform(.85, 1.15); out = Vector((math.cos(a), math.sin(a), 0)); side = Vector((-out.y, out.x, 0))
            e = s0 + out * L + Vector((0, 0, h * r.uniform(-.02, .03))); b.tube([s0, s0.lerp(e, .5) + side * L * .1 + Vector((0, 0, -.03 * h)), e], [h * .014, h * .010, h * .005], "bark", 6)
            for w, R, sd in ((1, .40, 0), (.66, .34, .24), (.58, .29, -.28)): pad(s0.lerp(e, w) + side * L * sd + Vector((0, 0, .03 * h + r.uniform(-.03, .03))), L * R)
        pad(t[-1] + Vector((0, 0, -.02 * h)), h * .14); pad(t[-1] + Vector((h * .08, -h * .05, -.07 * h)), h * .10)
    return b.done()


def paifang(name, x, y, z=0.0, w=4.6, h=5.0, rz=0.0, stone="marble", trim="basalt_pale", glow=None, wings=True):
    """Stone memorial gate: tall middle bay, two lower wings, cloud-tipped beams, small tiled caps."""
    b = Build(name)
    with b.at(x, y, z, rz):
        posts = [(-w / 2, h), (w / 2, h)] + ([(-w / 2 - w * .55, h * .74), (w / 2 + w * .55, h * .74)] if wings else [])
        for px, hh in posts:
            b.box(px - .42, -.62, 0, px + .42, .62, .55, trim); b.box(px - .22, -.22, .5, px + .22, .22, hh, stone)
            for q in (-1, 1): b.tube([(px, q * .52, .55), (px, q * .36, 1.0), (px, q * .22, 1.5)], [.20, .17, .06], stone, 8)
        spans = [(-w / 2, w / 2, h)] + ([(-w / 2 - w * .55, -w / 2, h * .74), (w / 2, w / 2 + w * .55, h * .74)] if wings else [])
        for x0, x1, hh in spans:
            b.box(x0, -.16, hh - .42, x1, .16, hh - .08, stone); b.box(x0, -.13, hh - 1.25, x1, .13, hh - .98, stone); b.box(x0 + .3, -.09, hh - .98, x1 - .3, .09, hh - .42, trim)
            with b.at((x0 + x1) / 2, 0, hh): roof(b, x1 - x0 + 1.0, 1.35, 0, .55, gable=.4, lift=.28, pitch=.2); close_gables(b, x1 - x0 + 1.0, 1.35, .55, .4)
        crest(b, 0, h - .70, -.09, .50, "bronze_gold")
        if glow: b.box(-w / 2 + .25, .02, .05, w / 2 - .25, .05, h - 1.3, glow); lamp(b, 0, -.3, h * .4)
    return b.done()


# ---------------------------------------------------------------- old palace
PALETTE["glass"] = ((.55, .62, .66), .06)


def palace_wall(name, x0, y0, x1, y1, h=3.0, th=.5, breaks=(), colour="red_faded", z=0.0):
    """Red palace wall with a tiled coping. breaks: (from, to) in metres along it, fallen down to a ragged stump."""
    L, a = math.hypot(x1 - x0, y1 - y0), math.atan2(y1 - y0, x1 - x0); b = Build(name); r = random.Random(int(L * 7)); cuts = sorted(breaks); s = 0
    def stretch(p, q):
        b.box(p, -th / 2, 0, q, th / 2, h, colour); b.box(p - .02, -th / 2 - .08, 0, q + .02, th / 2 + .08, .55, "basalt_pale.block")
        with b.at((p + q) / 2, 0, h): roof(b, q - p + .05, th + .8, 0, .36, gable=0, lift=0, pitch=.2)
    with b.at(x0, y0, z, a):
        for p, q in cuts + [(L, L)]:
            if p - s > .4: stretch(s, p)
            while p < q - .05:
                e = min(q, p + r.uniform(.35, .6)); hh = h * r.uniform(.12, .42); b.box(p, -th / 2, 0, e, th / 2, hh, colour); b.box(p, -th / 2 + .04, hh, e, th / 2 - .04, hh + r.uniform(.05, .3), "bleach_dark"); p = e
            s = q
    b.done()
    for p, q in cuts:
        k = (p + q) / 2 / L; rubble(x0 + (x1 - x0) * k + math.sin(a) * .9, y0 + (y1 - y0) * k - math.cos(a) * .9, int(9 * (q - p)), (q - p) * .5, z, .5, "red_faded", "tile_pale", int(p), .3)


def branch_lamp(x, y, z=0.0, h=3.9, lit=1.0, seed=1):
    """Tall bronze temple lamp: a stepped drum with gilded bands, a turned shaft, and three hoops of dishes one above the other, each dish with its flame."""
    r = random.Random(seed); b = Build("branch_lamp"); flames = []
    with b.at(x, y, z):
        b.lathe([(.92, 0), (.92, .12), (.84, .15), (.84, .30), (.70, .33), (.66, .36), (.66, .50), (.56, .53), (.30, .58), (.20, .70), (.15, .86)], "bronze", 36)
        for q, zz in ((.93, .06), (.85, .225), (.67, .43)): b.lathe([(q - .01, zz - .035), (q + .022, zz - .02), (q + .022, zz + .02), (q - .01, zz + .035)], "bronze_gold", 36)
        b.tube([(0, 0, .8), (0, 0, h - .1)], [.095, .065], "bronze", 12)
        for k, (zz, reach, n) in enumerate(((h * .34, 1.22, 10), (h * .60, .88, 8), (h * .83, .54, 6))):
            b.lathe([(.08, zz - .16), (.17, zz - .10), (.20, zz - .03), (.17, zz + .04), (.08, zz + .10)], "bronze_gold", 16)
            b.tube([(math.cos(i * math.tau / 40) * reach, math.sin(i * math.tau / 40) * reach, zz + .12) for i in range(41)], .035, "bronze", 7, False)
            for i in range(n):
                a = i * math.tau / n + k * .3; c, q = math.cos(a), math.sin(a); dish = zz + .15
                if i % 2 == 0: b.tube([(c * .1, q * .1, zz - .03), (c * reach * .45, q * reach * .45, zz - .10), (c * reach * .85, q * reach * .85, zz + .02), (c * reach, q * reach, zz + .12)], [.045, .042, .036, .032], "bronze", 7)
                with b.at(c * reach, q * reach, dish): b.lathe([(.04, 0), (.13, .03), (.165, .09), (.12, .09)], "bronze_gold", 14)
                if r.random() < lit: flames.append((c * reach, q * reach, dish + .07, .13))
        with b.at(0, 0, h - .1): b.lathe([(.06, 0), (.10, .05), (.22, .12), (.27, .22), (.20, .22)], "bronze_gold", 18)
        for f in flames + [(0, 0, h + .10, .24)]: flame(b, *f)
    return b.done()


def broken_mirror(x, y, z=0.0, R=1.5, rz=math.pi / 4):
    """Standing bronze mirror whose face has split into shards; some lie before it."""
    r = random.Random(4); b = Build("mirror"); c = R + .75
    with b.at(x, y, z, rz, rx=-.10):
        b.box(-R * .9, -.42, 0, R * .9, .42, .22, "wood_red"); b.box(-R * .55, -.25, .22, R * .55, .25, .55, "bronze")
        for q in (-1, 1): b.tube([(q * R * .5, 0, .4), (q * R * 1.0, 0, .8), (q * R * 1.16, 0, c), (q * R * 1.05, 0, c + R * .5)], [.10, .11, .09, .05], "bronze", 8)
        b.tube([(math.sin(k * math.tau / 40) * R, 0, c - math.cos(k * math.tau / 40) * R) for k in range(41)], .13, "bronze_gold", 8, False)
        with b.at(0, .05, c, rx=Q): ring(b, 0, R, -.03, "ink", n=36)
        hub = Vector((-.42 * R, .38 * R)); rim, a0 = [], .2
        while a0 < math.tau + .1: rim.append(Vector((math.cos(a0), math.sin(a0))) * R * .96); a0 += r.uniform(.28, .75)
        rim[-1] = rim[0]; mids = [hub.lerp(p, r.uniform(.35, .7)) for p in rim[:-1]]; mids.append(mids[0]); shards = []
        for i in range(len(rim) - 1): shards += [[hub, mids[i], mids[i + 1]], [mids[i], rim[i], rim[i].lerp(rim[i + 1], .5).normalized() * R * .96, rim[i + 1], mids[i + 1]]]
        for i, poly in enumerate(shards):
            if i in (9, 11, 12): continue
            c0 = sum(poly, Vector((0, 0))) / len(poly); tx, ty = r.uniform(-.09, .09), r.uniform(-.09, .09)
            with b.at(0, -.03, c, rx=Q): b.add([(*(p * .95 + c0 * .05), .03 + (p.x - c0.x) * tx + (p.y - c0.y) * ty) for p in poly], [tuple(range(len(poly)))], "glass")
    with b.at(x, y, z, rz):
        for i in range(13):
            s = r.uniform(.12, .5)
            with b.at(r.uniform(-1.3, 1.3), r.uniform(-1.9, -.6), .03 + .03 * r.random(), r.uniform(0, 6), rx=r.uniform(-.12, .12), ry=r.uniform(-.12, .12)): b.add([(-s, -s * .3, 0), (s * .7, -s * .5, 0), (s * .2, s * .6, 0)], [(0, 1, 2)], "glass")
    return b.done()


def stone_door(x, y, z=0.0, w=3.4, h=4.6, sink=.9, rz=0.0, tilt=.05, glow="glow_white"):
    """Massive stone door going down into the ground, one leaf ajar with light behind it, the paving broken round it."""
    b = Build("stone_door")
    with b.at(x, y, z - sink, rz, ry=tilt):
        for q in (-1, 1): b.box(q * (w / 2 + .35) - .38, -.5, 0, q * (w / 2 + .35) + .38, .5, h, "basalt_pale.block"); serpent(b, [(q * (w / 2 + .35) + .30 * math.sin(k * .8), -.58, 1.0 + k * .32) for k in range(int((h - 1.6) / .32))], .13, "jade", head=(-q * .6, -1, 0), out=lambda p: (0, -1, 0))
        b.box(-w / 2 - 1.05, -.62, h, w / 2 + 1.05, .62, h + .62, "basalt_pale"); b.box(-w / 2 - 1.25, -.75, h + .62, w / 2 + 1.25, .75, h + .82, "basalt"); crest(b, 0, h + .31, -.62, .50, "bronze_gold")
        with b.at(-w / 2, -.1, 0, .0): leaf_door(b, 0, w / 2, h)
        with b.at(w / 2, -.1, 0, -.55): leaf_door(b, -w / 2, 0, h)
        b.box(-.1, .32, 0, w / 2, .36, h, glow); lamp(b, w * .2, -.3, h * .5, energy=210, colour=WHITE)
    b.done(); r = random.Random(2)
    slabs([(x + r.uniform(-w * .9, w * .9), y - r.uniform(.5, 1.7)) for _ in range(12)], z, .8, "basalt_pale", 7); rubble(x - w * .85, y - .6, 16, .8, z, .45, "basalt_pale", "basalt", 5, .3); rubble(x + w * .9, y - .5, 14, .7, z, .4, "basalt_pale", "basalt", 6, .3)


def leaf_door(b, x0, x1, h):
    b.box(x0 + .03, -.12, 0, x1 - .03, .12, h - .02, "basalt_pale"); m = (x0 + x1) / 2; w = x1 - x0
    for z0, z1 in ((1.0, 2.2), (2.5, h - .5)): b.box(x0 + .18, -.17, z0, x1 - .18, -.12, z1, "basalt")
    b.tube([(m + math.cos(k * .5236) * w * .16, -.22, 2.35 + math.sin(k * .5236) * w * .16) for k in range(13)], .04, "bronze_gold", 6, False)
    for i in range(4): b.box(x0 + .25 + i * (w - .5) / 3 - .05, -.2, 2.66, x0 + .25 + i * (w - .5) / 3 + .05, -.16, 2.76, "bronze_gold")


# ---------------------------------------------------------------- the last stair
def spirit_ramp(x, y, z_top, n, rise, run, w=2.6, stone="marble", snake="jade"):
    """Carved slope in the middle of a flight (going down along -Y): a sky serpent among clouds."""
    b = Build("spirit_ramp"); L, D = run * n, rise * n; tilt = math.atan2(D, L); long = math.hypot(L, D)
    with b.at(x, y - L, z_top - D, 0, rx=tilt):
        b.box(-w / 2, .1, -.3, w / 2, long + .1, .12, stone); b.box(-w / 2 - .16, .1, -.3, -w / 2, long + .1, .24, "basalt_pale"); b.box(w / 2, .1, -.3, w / 2 + .16, long + .1, .24, "basalt_pale")
        m = 48; serpent(b, [(w * .27 * math.sin(k / m * math.pi * 3.4), .5 + (long - 1.4) * k / m, .15) for k in range(m + 1)], .16, snake, head=(.3, 1, .15), block=False)
        r = random.Random(int(y * 3))
        for _ in range(11):
            cx, cy = r.choice((-1, 1)) * r.uniform(.30, .44) * w, r.uniform(.4, long - .3)
            for k in range(3):
                with b.at(cx + .16 * (k - 1), cy + .05 * (k % 2), .12): b.blob(.13, "stone_pale", .5, .1, 1)
    return b.done(block=False)


def overflow(x, y, rz, w, z1, z0, reach=.35, inside=.5, tint=(.06, .40, .78), glow=1.0, widen=0.0, seed=0):
    """Water running over an edge at height z1 and falling to z0, reach metres out along local -Y, with foam where it lands."""
    r = random.Random(int(x * 11 + y * 5) + seed); f = Build("fall"); n = max(5, round(w * 9)); key = fall_material(tint, glow); path = [(inside, z1 + .03, 0), (.05, z1 + .03, 0)] + [(-reach * k / 10, z1 + .02 - (z1 - z0) * (k / 10) ** 2, k / 10) for k in range(11)]; jag = [r.uniform(-.04, .04) * min(1, w) for _ in range(n + 1)]; hem = [r.uniform(0, .12) for _ in range(n + 1)]
    with f.at(x, y, 0, rz):
        f.add([((-.5 + i / n) * w * (1 + widen * t), py + jag[i] * min(1, t * 4), max(z0, pz + hem[i] * (j == len(path) - 1))) for j, (py, pz, t) in enumerate(path) for i in range(n + 1)], [(j * (n + 1) + i, j * (n + 1) + i + 1, (j + 1) * (n + 1) + i + 1, (j + 1) * (n + 1) + i) for j in range(len(path) - 1) for i in range(n)], key, True)
        foam(f, w * (1 + widen), -reach, z0, r)
    return f.done(block=False)


def serpent_spouts(points, rz, z, z0, stone="marble", tint=(.10, .44, .80)):
    """Marble serpent heads under the edge of a terrace, each letting a rope of water fall into the lake. rz turns local -Y outwards."""
    b = Build("spouts")
    for i, (x, y) in enumerate(points):
        with b.at(x, y, 0, rz): b.box(-.26, -.10, z - .62, .26, .1, z - .10, "basalt_pale"); serpent(b, [(0, .3, z - .48), (0, 0, z - .42), (0, -.34, z - .34), (0, -.62, z - .32)], .15, stone, "basalt_pale", (0, -1, -.12), block=False)
        c, q = math.cos(rz), math.sin(rz); overflow(x + q * .98, y - c * .98, rz, .16, z - .42, z0, .62, .06, tint, 1.1, 1.3, i)
    return b.done(block=False)


def water_colonnade(x, y, rz, spans, z, h, r=.66, bay=6.4, tint=(.06, .36, .74), glow=.85):
    """Colossal columns carrying a stone channel; the water runs over its lip and hangs between them.
    Runs along local X from (x, y); the falls face local -Y."""
    b, k = Build("colonnade"), random.Random(11); top, end = z + h, spans * bay; c, q = math.cos(rz), math.sin(rz); at = lambda u, v: (x + u * c - v * q, y + u * q + v * c)
    with b.at(x, y, 0, rz):
        for i in range(spans + 1): shaft(b, i * bay, 0, z, h, r, "marble", False, k); serpent(b, [(i * bay + (r + .13) * math.sin(t * .42), -(r + .13) * math.cos(t * .42), z + 1.0 + t * (h - 2.6) / 44) for t in range(45)], .17, "jade", head=(.5, -1, .0), out=lambda p, i=i: (p.x - i * bay, p.y, 0))
        b.box(-.95, -.62, top, end + .95, .62, top + .62, "marble"); b.box(-1.0, -.74, top + .62, end + 1.0, .74, top + .80, "basalt_pale"); b.box(-.95, -.70, top + .80, end + .95, -.46, top + 1.0, "marble"); b.box(-.95, .46, top + .80, end + .95, .70, top + 1.02, "marble")
        for i in range(spans * 6):
            with b.at((i + .5) * bay / 6, -.62, top + .31, rx=Q): b.lathe([(.15, -.02), (.15, .03), (.05, .05)], "bronze_gold", 14)
        for i in range(1, spans * 2): b.box(i * bay / 2 - .012, -.632, top + .02, i * bay / 2 + .012, -.6, top + .61, "ink")  # joints between the beams
    b.done(); still_water(top + .93, (.04, .14, .24), .4, 0, [at(-.9, -.45), at(end + .9, -.45), at(end + .9, .45), at(-.9, .45)])
    for i in range(spans): px, py = at((i + .5) * bay, -.72); overflow(px, py, rz, bay - 2 * r - .5, top + 1.0, z + .5, .30, .3, tint, glow, 0, i)


def que_tower(name, x, y, z, w=4.0, h=5.0, material="basalt_pale.block"):
    """Gate tower: battered masonry body, bracketed eaves, a small tiled roof."""
    b = Build(name)
    with b.at(x, y, z):
        t = w * .42; vs = [(sx * (w / 2 if zz == 0 else t), sy * (w / 2 if zz == 0 else t), zz) for zz in (0, h) for sx, sy in ((-1, -1), (1, -1), (1, 1), (-1, 1))]; b.add(vs, [(4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)], material)
        for k in range(3): b.box(-t - .18 * (k + 1), -t - .18 * (k + 1), h + .16 * k, t + .18 * (k + 1), t + .18 * (k + 1), h + .16 * (k + 1), "wood_red" if k % 2 == 0 else "bronze_gold")
        b.box(-t, -t, h + .4, t, t, h + 1.5, "wood_red"); lattice(b, -t + .1, t - .1, h + .55, h + 1.4, -t - .04)
        with b.at(rz=Q): lattice(b, -t + .1, t - .1, h + .55, h + 1.4, -t - .04)
        roof(b, w + 2.2, w + 1.6, h + 1.45, 1.9, gable=.9, lift=.5)
    return b.done()


# ---------------------------------------------------------------- the pool of fate
def arch(b, cx, z0, w, h, y, deep=.20, stones=9):
    """Round-arched opening in a wall facing -Y at y: a dark reveal behind jambs and arch stones."""
    r, zc = w / 2, z0 + h - w / 2
    with b.at(0, y, 0, rx=Q):
        b.prism([(cx - r, z0), (cx + r, z0)] + [(cx + r * math.cos(math.pi * k / 12), zc + r * math.sin(math.pi * k / 12)) for k in range(13)], 0, .03, "ink")
        for k in range(stones): a0, a1 = math.pi * k / stones + .025, math.pi * (k + 1) / stones - .025; b.prism([(cx + q * math.cos(a), zc + q * math.sin(a)) for q, a in ((r, a0), (r + .24, a0), (r + .24, a1), (r, a1))], 0, deep, "bleach")
    for q in (-1, 1):
        for k in range(max(1, round((zc - z0) / .42))): n = max(1, round((zc - z0) / .42)); b.box(cx + q * (r + .12) - .13, y - deep, z0 + (zc - z0) * k / n + .012, cx + q * (r + .12) + .13, y, z0 + (zc - z0) * (k + 1) / n - .012, "bleach")


def bare_brick(b, cx, cz, s, y, w, z0, z1, seed):
    """Brick laid bare where the plaster broke off a wall facing -Y at y: a ragged outline with a dirty broken rim, kept within +-w and z0..z1."""
    k = random.Random(seed); n = 30; q = [k.uniform(.5, 1.05) for _ in range(9)]
    def edge(grow, dx=0, dz=0):
        out = []
        for i in range(n):
            a = math.tau * i / n; u = 9 * i / n; f = q[int(u) % 9] * (1 - u % 1) + q[int(u + 1) % 9] * (u % 1) + jag[i] + grow; out.append((max(-w, min(w, cx + dx + math.cos(a) * s * f * 1.25)), max(z0, min(z1, cz + dz + math.sin(a) * s * f))))
        return out
    jag = [k.uniform(-.09, .09) for _ in range(n)]
    with b.at(0, y, 0, rx=Q): b.prism(edge(.10, .02, .03), 0, .008, "bleach_dark"); b.prism(edge(0), 0, .016, "core.block")


def brick_storeys(b, z, w, levels, r):
    """Upper storeys of a Dali brick pagoda from height z, w = half the width: many close corbelled eaves, small arched windows, plaster dropped off the brick."""
    for i in range(levels):
        for side in (0, 1):
            with b.at(rz=side * Q): [b.box(-w - .02 + k * .30, -w - .13, z - .10, -w + .13 + k * .30, -w, z, "bleach") for k in range(int((2 * w + .1) / .30) + 1)]
        for k in range(4):
            e = w + .11 * (k + 1); b.box(-e + .1, -e + .1, z + .085 * k, e - .1, e - .1, z + .085 * (k + 1), "bleach")
            for side in range(4):
                with b.at(rz=side * Q): [b.box(-e + d * q / 7, -e, z + .085 * k, -e + d * (q + 1) / 7, -e + .3, z + .085 * (k + 1), "bleach" if k < 3 else "bleach_dark") for d in (2 * e - .3,) for q in range(7) if k < 2 or r.random() > .13]
        e = w + .42; w *= .985 if i < 4 else .95; b.add([(sx * e, sy * e, z + .34) for sx, sy in ((-1, -1), (1, -1), (1, 1), (-1, 1))] + [(sx * w, sy * w, z + .52) for sx, sy in ((-1, -1), (1, -1), (1, 1), (-1, 1))], [(k, (k + 1) % 4, 4 + (k + 1) % 4, 4 + k) for k in range(4)], "bleach_dark")
        b.box(-w, -w, z + .33, w, w, z + 1.05, "marble")
        for side in (0, 1):
            with b.at(rz=side * Q):
                if (i + side) % 2 == 0: arch(b, 0, z + .50, .34, .46, -w, .07, 5)
                elif r.random() < .7:
                    bare_brick(b, r.uniform(-1, 1), z + .78, .6, -w, w - .04, z + .5, z + 1.0, i)
        z += 1.05
    return z


def water_gate(x, y, z=0.0, R=4.4, rz=math.pi / 4, stone="marble", glow=1.5, tint=(1.0, .62, .46)):
    """The last gate: a great stone ring filled by a disc of shining water; two dragons climb its rim towards the pearl on top. The marks on the ring are those of the inlaid circles: a bar, two dots."""
    b = Build("water_gate"); c = R + .5; n = 44; r = random.Random(6)
    with b.at(x, y, z, rz):
        for k in range(n):
            a0, a1 = k * math.tau / n + .008, (k + 1) * math.tau / n - .008; o = R * (1.20 + .02 * r.random()); d = .62 + .06 * r.random(); v = [(math.sin(a) * q, yy, c - math.cos(a) * q) for yy in (-d, d) for a, q in ((a0, R), (a1, R), (a1, o), (a0, o))]
            b.add(v, [(3, 2, 1, 0), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)], stone if k % 3 else "stone_pale")
            if k % 2 == 0:
                with b.at(math.sin((a0 + a1) / 2) * R * 1.10, -d - .01, c - math.cos((a0 + a1) / 2) * R * 1.10, 0, ry=-(a0 + a1) / 2 + math.pi, rx=0):
                    with b.at(rx=Q): b.prism([(-.085, -.27), (.085, -.27), (.085, .27), (-.085, .27)] if k % 6 == 0 else ngon(0, 0, .15, 20), 0, .05, "bronze_gold")
        for q in (R * 1.0, R * 1.22): b.tube([(math.sin(k * math.tau / 60) * q, -.62, c - math.cos(k * math.tau / 60) * q) for k in range(61)], .09, "bronze_gold", 6, False)
        for q in (-1, 1):
            b.box(q * R * .95 - 1.2, -1.1, -1.2, q * R * .95 + 1.2, 1.1, 1.0, "basalt_pale.block"); b.box(q * R * .95 - 1.3, -1.2, 1.0, q * R * .95 + 1.3, 1.2, 1.2, stone)
        with b.at(0, -.1, c + R * 1.22): b.lathe([(.30, 0), (.46, .10), (.52, .22), (.44, .20), (.30, .14)], "bronze_gold", 24)
        with b.at(0, -.1, c + R * 1.22 + .50): b.blob(.38, "glow_white", 1, 0, 3)
        lamp(b, 0, -1.4, c, energy=260, colour=(1.0, .72, .55))
    b.done(); cs, sn = math.cos(rz), math.sin(rz); turn = lambda px, py, pz: (px * cs - py * sn, px * sn + py * cs, pz)
    for q in (-1, 1):  # each leaves the pool beside the ring, sways along its rim and lifts its head off the stone
        pts = []
        for k in range(27): f = k / 26; a = .42 + 1.90 * f; s = math.sin(f * math.tau * 2.4 + 1.2); o = R * 1.2 + .40 + .32 * s; pts.append((q * math.sin(a) * o, -.62 + .50 * s, c - math.cos(a) * o))
        px, py, pz = pts[-1]; pts += [(px * .97, py - .35, pz + .62), (px * .86, py - .85, pz + 1.02), (px * .72, py - 1.35, pz + 1.02)]; pts = [turn(*p) for p in pts]; dragon([(x + px, y + py, z + pz) for px, py, pz in pts], .46, 0, turn(-q * .55, -1, -.18), "jade", "jade_deep", "jade_pale", "jade_pale", "bronze_gold", "gate_dragon", lambda p: (p - Vector((x, y, z + c))).normalized() + Vector((.35, -.35, .1)))
    key = fall_material(tint, glow, (.20, .075, .34)); d = Build("gate_water")
    with d.at(x, y, z + c, rz, rx=Q): ring(d, 0, R * .99, .0, key, n=48); [ring(d, q, q + .05 + .02 * q, .05, 'glow_gold', a0=q * 1.7, a1=q * 1.7 + 5.2) for q in (.7, 1.35, 2.1, 2.9)]; ring(d, 0, .32, .05, 'glow_white')
    d.done(); return b


def float_isle(x, y, z, r=1.8, seed=0, top="moss", h=None):
    """A piece of the past torn loose and hanging over the water: turf with a ragged lip on top, below it a root of split rock whose pillars end at different depths."""
    k = random.Random(seed); n = 132; h = h or r * 1.45; s = r * .23; off = Vector((seed * 3.3, seed, 0)); mossy("rockface")
    ring = [Vector((math.cos(i * math.tau / n), math.sin(i * math.tau / n), 0)) for i in range(n)]; rim = [1 + .35 * noise.noise(c * 1.6 + off) + .05 * noise.noise(c * 6 + off) for c in ring]
    edge = lambda px, py: r * rim[int(math.atan2(py, px) / math.tau * n) % n]
    b = Build("float_isle"); turf = []
    for q in range(11):
        w = 1.03 if q < 2 else 1.03 - (q - 1) / 9 * 1.0
        for i, c in enumerate(ring): turf.append((c.x * r * rim[i] * w, c.y * r * rim[i] * w, -.10 - .16 * abs(noise.noise(c * 8 + off)) if q == 0 else .05 * r * (1 - max(0, w) ** 4) + .05 * noise.noise(Vector((c.x * w * 3, c.y * w * 3, seed)))))
    with b.at(x, y, z):
        b.add(turf, [((j + 1) * n + (i + 1) % n, (j + 1) * n + i, j * n + i, j * n + (i + 1) % n)[::-1] for j in range(10) for i in range(n)][::1], top, True)
        for q in range(-7, 8):
            for p in range(-9, 10):  # pillars on a crooked honeycomb; neighbours share their corners, so the rock is closed
                cx, cy = s * 1.5 * q, s * 3 ** .5 * (p + q / 2); d = math.hypot(cx, cy) / edge(cx, cy)
                if d > .93: continue
                L = h * (1 - d ** 1.9) * k.uniform(.74, 1.12) + h * k.uniform(.10, .26); lean = Vector((k.gauss(0, .05), k.gauss(0, .05), 0)) * L; tilt = k.uniform(0, 6.28); rows = []
                for f, w in ((0, 1.0), (.38, .985), (.74, .90), (.93, .70), (1.0, .34)):
                    row = []
                    for e in range(6):
                        a = math.radians(60 * e); X, Y = cx + s * math.cos(a), cy + s * math.sin(a); j = noise.noise_vector(Vector((round(X * 50) / 50 * 2.9, round(Y * 50) / 50 * 2.9, seed * 1.7))) * s * .62; X, Y = X + j.x, Y + j.y
                        row.append((cx + (X - cx) * w + lean.x * f * f, cy + (Y - cy) * w + lean.y * f * f, -.03 - L * f * (1 + (.12 * math.cos(a - tilt) if f > .5 else 0))))
                    rows += row
                m = len(rows) // 6; b.add(rows, [(6 * g + e, 6 * g + (e + 1) % 6, 6 * g + 6 + (e + 1) % 6, 6 * g + 6 + e)[::-1] for g in range(m - 1) for e in range(6)] + [tuple(range(6 * m - 6, 6 * m))[::-1]], "rockface")
        for i in range(7):  # torn roots hang over the lip on the near side
            a = math.radians(-45 + 170 * (i / 6 - .5) + k.uniform(-9, 9)); c = Vector((math.cos(a), math.sin(a), 0)); e = edge(c.x, c.y) * .97; L = k.uniform(.35, .95) * r * .55; pts = [(c.x * e, c.y * e, .0), (c.x * e * 1.05, c.y * e * 1.05, -.10)] + [(c.x * e * (1.05 - .05 * g) + k.gauss(0, .05), c.y * e * (1.05 - .05 * g) + k.gauss(0, .05), -.10 - L * g / 4) for g in range(1, 5)]; b.tube(pts, [.035, .035, .03, .024, .016, .006], "bark", 5)
        for _ in range(8):
            with b.at(r * k.uniform(-1.1, 1.1), r * k.uniform(-1.1, 1.1), -h * k.uniform(.75, 1.35), k.uniform(0, 6)): boulder(b, k.uniform(.06, .19), k, "rockface", .8, 3)
    o = crisp(b.done()); grass([(x + c.x * r * rim[i] * q, y + c.y * r * rim[i] * q) for i, c in enumerate(ring) if i % 3 == 0 for q in (.95, k.uniform(.4, .85)) if k.random() < .75], z + .02, .26); return o


def campfire(x, y, z=0.0, logs=True):
    """Fire in a ring of stones: crossed logs, separate leaning tongues, orange outside and yellow within, so that it reads as burning in a bright picture too."""
    r = random.Random(4); b = Build("campfire")
    with b.at(x, y, z):
        for i in range(10):
            with b.at(math.cos(i * .628) * .60, math.sin(i * .628) * .60, .07, i): boulder(b, r.uniform(.15, .20), r, "stone_dark", .7, 3)
        for i in range(6): a = i * 1.05 + .3; b.tube([(math.cos(a) * .50, math.sin(a) * .50, .05), (-math.cos(a) * .10, -math.sin(a) * .10, .50)], [.065, .05], "bark", 7)
        lamp(b, 0, 0, .8, "fire", 260, FIRE)
        def tongue(px, py, h, w, lean, turn, colour):
            c, q = math.cos(turn), math.sin(turn); bend = [(0, 0), (.10, .16), (.02, .38), (-.14, .62), (-.06, .82), (.10, 1)]
            b.tube([(px + c * (k * h + lean * t), py + q * (k * h + lean * t), .12 + h * t) for k, t in bend], [w * .55, w, w * .82, w * .5, w * .24, .004], colour, 8)
        for i, (h, w) in enumerate(((.98, .13), (.62, .11), (.80, .12), (.54, .10), (1.12, .13), (.60, .11), (.74, .11))): a = i * .9; tongue(math.cos(a) * .24, math.sin(a) * .24, h, w, .10, a + .9, "glow_fire")
        for i, (h, w) in enumerate(((.62, .10), (.44, .09), (.52, .09))): a = i * .8 - 1.5; tongue(math.cos(a) * .20 + .10, math.sin(a) * .20 - .10, h, w, .05, a + 2, "glow_flame")
        for i in range(7):  # sparks
            with b.at(r.gauss(0, .22), r.gauss(0, .22), r.uniform(1.3, 2.3)): b.blob(.022, "glow_flame", 1, 0, 1)
    b.done()
    if logs:
        k = Build("logs")
        for a in (.6, 2.5):
            with k.at(x + math.cos(a) * 1.5, y + math.sin(a) * 1.5, z + .17, a + Q): k.tube([(-.8, 0, 0), (.8, 0, 0)], .17, "bark", 10)
        k.done()


def arch_bridge(x, y, rz, span, width=2.6, rise=1.7, z=0.0, name="bridge"):
    """The kit's bridge with its deck drawn in behind the faces (they share a plane there and render black) and a ring of arch stones."""
    import kit
    old = set(bpy.data.objects); kit.arch_bridge(x, y, rz, span, width, rise, z, name); n = Vector((-math.sin(rz), math.cos(rz), 0)); c = Vector((x, y, 0))
    for deck in [o for o in bpy.data.objects if o not in old and "_deck" in o.name]:
        for v in deck.data.vertices: v.co -= n * math.copysign(.05, (v.co - c).dot(n))
    b = Build(name + "_arch"); inner, tall = span * .30, rise + 1.05
    with b.at(x, y, z - 1.6, rz):
        for q in (-1, 1):
            for k in range(15):
                key = .06 * (k == 7); a0, a1 = math.pi * k / 15 + .012, math.pi * (k + 1) / 15 - .012; p = [(math.cos(a) * (inner + o), math.sin(a) * (tall + o)) for a, o in ((a0, -.03), (a1, -.03), (a1, .28 + key), (a0, .28 + key))]
                v = [(px, yy, pz) for yy in sorted((q * (width / 2 - .12), q * (width / 2 + .05 + key / 2))) for px, pz in p]; b.add(v, [(3, 2, 1, 0), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)], "stone_pale" if k % 2 else "marble")
    return b.done()


def meadow(poly, n, z=0.0, h=.36, seed=0, tones=("grass_pale", "straw", "lichen"), keep=None, bare=-.12):
    """Wild grass in drifts: thick clumps that share a wind direction and change tone slowly across the field, with bare ground between."""
    r = random.Random(seed); field = lambda x, y, k: noise.noise(Vector((x * k + seed * 3.7, y * k, seed)))
    for i, tone in enumerate(tones):
        b = Build("grass")
        for x, y in scatter(poly, n // len(tones), seed * 5 + i, lambda x, y: field(x, y, .33) > bare + .16 * i and (keep is None or keep(x, y))):
            tall = h * (.7 + .9 * max(0, field(x, y, .33) + .2)) * r.uniform(.7, 1.25)
            for _ in range(11): a = r.uniform(0, 6.3); b.leaf((x + r.gauss(0, .10), y + r.gauss(0, .10), z), (math.cos(a) * .42 + .22, math.sin(a) * .42 - .12, 1), tall * r.uniform(.6, 1.2), .045, tone, .3)
        b.done(block=False)


def footing(x, y, w, d, rz=0.0, z=0.0, seed=0, bays=4, material="bleach", base="bleach_dark", gaps=.28):
    """All that is left of a building: a kerb of worn sill blocks with gaps, column bases, a few floor slabs."""
    b, r = Build("footing"), random.Random(seed + 9)
    with b.at(x, y, z, rz):
        for along_, L, off in ((True, w, -d / 2), (True, w, d / 2), (False, d, -w / 2), (False, d, w / 2)):
            c = -L / 2
            while c < L / 2 - .3:
                t = min(r.uniform(.6, 1.15), L / 2 - c); hh = r.choice((.14, .22, .22, .36))
                if r.random() > gaps:
                    with b.at(*((c + t / 2, off) if along_ else (off, c + t / 2)), 0, r.gauss(0, .035), rx=r.gauss(0, .02)): b.box(*((-t / 2 + .015, -.24) if along_ else (-.24, -t / 2 + .015)), -.2, *((t / 2 - .015, .24) if along_ else (.24, t / 2 - .015)), hh, material)
                c += t
        for i in range(bays + 1):
            for q in (-1, 1):
                with b.at(-w / 2 + w * i / bays, q * d / 2): b.box(-.36, -.36, -.1, .36, .36, .26, base); b.lathe([(.32, .26), (.30, .36), (.22, .40)], base, 14)
        for _ in range(int(w * d / 5)): sx, sy = r.uniform(-w / 2 + .9, w / 2 - .9), r.uniform(-d / 2 + .7, d / 2 - .7); b.box(sx - .58, sy - .29, -.05, sx + .58, sy + .29, .03 + .012 * r.random(), material)
    return b.done()


def fringe(poly, seed=0, step=.24, h=.2, tones=("grass_pale", "lichen"), chip="bleach_dark"):
    """Break the outline of a grass or sand patch: low tufts and grit straggling over its edge."""
    from kit import along
    r = random.Random(seed); line = along(list(poly) + [poly[0]], step); c = Build("grit")
    for i, tone in enumerate(tones): grass([(x + r.gauss(0, .16), y + r.gauss(0, .16)) for x, y in line[i::len(tones)] if r.random() < .8], 0, h * r.uniform(.8, 1.2), tone)
    for x, y in line[::3]: chunk(c, x + r.gauss(0, .3), y + r.gauss(0, .3), .03, r.uniform(.05, .13), chip, r)
    c.done(block=False)


def scale_ripples(mood, paths, material, width=2.6, size=.74, half=36.0, pixels=3584):
    """In one mood the water of this material carries winding bands of ripples that overlap like a snake's scales, with green and gold glints.
    paths: lines through the picture, (metres right of the middle, metres above the middle) on the water."""
    import numpy as np
    coarse = 704; g = (np.arange(coarse) + .5) / coarse * 2 * half - half; gx, gy = np.meshgrid(g, g); near = np.full(gx.shape, 1e9); S_, T_, A_ = (np.zeros(gx.shape) for _ in range(3)); start = 0.0
    for path in paths:
        c = [path[0]] + list(path) + [path[-1]]; pts = []
        for i in range(1, len(c) - 2):  # smooth curve through the points
            for k in range(24):
                t = k / 24; f = lambda q: .5 * (2 * c[i][q] + (c[i + 1][q] - c[i - 1][q]) * t + (2 * c[i - 1][q] - 5 * c[i][q] + 4 * c[i + 1][q] - c[i + 2][q]) * t * t + (3 * c[i][q] - c[i - 1][q] - 3 * c[i + 1][q] + c[i + 2][q]) * t ** 3); pts.append(S(f(0), f(1) / .588))
        P = np.array(pts); step = np.diff(P, axis=0, append=P[-1:] * 2 - P[-2:-1]); L = np.hypot(*step.T); tan = step / L[:, None]; run = start + np.concatenate([[0], np.cumsum(L)[:-1]]); start = run[-1] + 7.3
        for row in range(coarse):
            dx, dy = gx[row][:, None] - P[:, 0], gy[row][:, None] - P[:, 1]; q = (dx * dx + dy * dy).argmin(1); o = np.arange(coarse); ex, ey = dx[o, q], dy[o, q]; dist = np.hypot(ex, ey); better = dist < near[row]
            s_, t_ = run[q] + ex * tan[q, 0] + ey * tan[q, 1], tan[q, 0] * ey - tan[q, 1] * ex; w = width * (.8 + .25 * np.sin(s_ * .31)); a = np.clip((w - np.abs(t_)) / (w * .55), 0, 1)
            near[row] = np.where(better, dist, near[row]); S_[row] = np.where(better, s_, S_[row]); T_[row] = np.where(better, t_, T_[row]); A_[row] = np.where(better, a * a * (3 - 2 * a), A_[row])
    f = np.clip((np.arange(pixels) + .5) / pixels * coarse - .5, 0, coarse - 1.001); i0 = f.astype(int); fr = f - i0
    def up(m): r = m[i0] * (1 - fr)[:, None] + m[i0 + 1] * fr[:, None]; return r[:, i0] * (1 - fr) + r[:, i0 + 1] * fr
    s_, t_, a_ = up(S_), up(T_), up(A_); wave = .10 * np.sin(t_ * 1.7 + s_ * .8); r = (s_ + wave) / (size * .52); col = t_ / size; high, rim, tone = np.zeros_like(s_), np.zeros_like(s_), np.zeros_like(s_); free = np.ones(s_.shape, bool)
    for k in (2, 1, 0):  # the scale nearer the head lies on top of the next one
        j = np.floor(r) - k; c = col + .5 * (j % 2); n = np.floor(c); a = c - n - .5; b = r - j; tip = 2.0 * np.sqrt(np.clip(1 - 3.4 * a * a, .02, 1)); hit = free & (b < tip); q = b / tip; luck = np.modf(np.abs(np.sin(j * 12.99 + n * 78.23) * 43758.5))[0]
        high = np.where(hit, .25 + .75 * q, high); rim = np.where(hit, np.clip((q - .78) / .16, 0, 1) * (1 - np.clip((q - .97) / .03, 0, 1)), rim); tone = np.where(hit, luck, tone); free &= ~hit
    img = bpy.data.images.new("scale_map", pixels, pixels, alpha=True, float_buffer=True, is_data=True); img.pixels.foreach_set(np.stack([high, rim, tone, a_], -1).astype(np.float32).ravel()); img.pack()
    m = bpy.data.materials[material]; nt = m.node_tree; new = nt.nodes.new; out = next(n for n in nt.nodes if n.type == "OUTPUT_MATERIAL"); gloss = next(n for n in nt.nodes if n.type == "BSDF_GLOSSY"); deep = next(n for n in nt.nodes if n.type == "BSDF_DIFFUSE")
    geo, uv, tex, sep, amount, on, lift, bump, tint, gold, spark, thin, em, add = (new(k) for k in ("ShaderNodeNewGeometry", "ShaderNodeMapping", "ShaderNodeTexImage", "ShaderNodeSeparateColor", "ShaderNodeValue", "ShaderNodeMath", "ShaderNodeMath", "ShaderNodeBump", "ShaderNodeMix", "ShaderNodeMix", "ShaderNodeMath", "ShaderNodeMath", "ShaderNodeEmission", "ShaderNodeAddShader"))
    uv.inputs["Location"].default_value = (.5, .5, 0); uv.inputs["Scale"].default_value = (.5 / half, .5 / half, 1); tex.image = img; tex.extension = "CLIP"; amount.name = "mood_amount"; amount.label = mood; on.operation = lift.operation = spark.operation = thin.operation = "MULTIPLY"
    bump.inputs["Distance"].default_value = .10; tint.data_type = gold.data_type = "RGBA"; tint.inputs[6].default_value = deep.inputs[0].default_value; tint.inputs[7].default_value = (.010, .060, .042, 1); gold.inputs[6].default_value = (.10, .95, .55, 1); gold.inputs[7].default_value = (1.0, .66, .18, 1)
    pick = new("ShaderNodeMapRange"); pick.inputs[1].default_value, pick.inputs[2].default_value = .80, .86; shine = new("ShaderNodeMapRange"); shine.inputs[1].default_value, shine.inputs[2].default_value, shine.inputs[3].default_value, shine.inputs[4].default_value = .52, 1.0, .015, .80
    for a, b in ((geo.outputs["Position"], uv.inputs["Vector"]), (uv.outputs[0], tex.inputs["Vector"]), (tex.outputs["Color"], sep.inputs[0]), (tex.outputs["Alpha"], on.inputs[0]), (amount.outputs[0], on.inputs[1]), (sep.outputs[0], lift.inputs[0]), (on.outputs[0], lift.inputs[1]), (lift.outputs[0], bump.inputs["Height"]), (on.outputs[0], tint.inputs[0]), (tint.outputs[2], deep.inputs[0]),
                 (sep.outputs[2], pick.inputs[0]), (pick.outputs[0], gold.inputs[0]), (gold.outputs[2], em.inputs[0]), (sep.outputs[1], spark.inputs[0]), (on.outputs[0], spark.inputs[1]), (sep.outputs[2], shine.inputs[0]), (spark.outputs[0], thin.inputs[0]), (shine.outputs[0], thin.inputs[1]), (thin.outputs[0], em.inputs[1])): nt.links.new(a, b)
    if gloss.inputs["Normal"].links: nt.links.new(gloss.inputs["Normal"].links[0].from_socket, bump.inputs["Normal"])
    cloud, fall_, light = new("ShaderNodeTexNoise"), new("ShaderNodeMapRange"), new("ShaderNodeMath"); cloud.inputs["Scale"].default_value = .17; cloud.inputs["Detail"].default_value = 3; fall_.interpolation_type = "SMOOTHSTEP"; fall_.inputs[1].default_value, fall_.inputs[2].default_value, fall_.inputs[3].default_value = .42, .62, .10; light.operation = "MULTIPLY"
    for a, b in ((geo.outputs["Position"], cloud.inputs["Vector"]), (cloud.outputs["Fac"], fall_.inputs[0]), (thin.outputs[0], light.inputs[0]), (fall_.outputs[0], light.inputs[1]), (light.outputs[0], em.inputs[1])): nt.links.new(a, b)  # glints gather where the moon reaches the water
    nt.links.new(bump.outputs[0], gloss.inputs["Normal"]); last = out.inputs[0].links[0].from_socket; nt.links.new(last, add.inputs[0]); nt.links.new(em.outputs[0], add.inputs[1]); nt.links.new(add.outputs[0], out.inputs[0])


def nosings(b, x0, x1, treads, line="basalt", lip="marble"):
    """A pale worn lip on every step and a dark joint at its foot, so that stairs read as stairs under any light. treads: (front y, top z), upper first."""
    for (y, z), (_, below) in zip(treads, treads[1:]): b.box(x0 + .01, y - .03, z - .045, x1 - .01, y + .06, z + .006, lip); b.box(x0 + .02, y - .08, below - .01, x1 - .02, y + .002, below + .008, line)


def stairs(x, y, rz, width, n, z_top, rise=0.17, run=0.32, name="stairs", material="stone_pale"):
    """The kit's flight with nosings."""
    import kit
    o = kit.stairs(x, y, rz, width, n, z_top, rise, run, name, material); b = Build(name + "_nosing")
    with b.at(x, y, 0, rz): nosings(b, -width / 2, width / 2, [(-run * i, z_top - rise * i) for i in range(n + 1)])
    b.done(block=False); return o


def podium(name, x, y, w, d, h, rz=0.0, steps=(), step_w=2.6, top="stone_pale.slab"):
    """The kit's stone base with nosings on its stairs."""
    import kit
    o = kit.podium(name, x, y, w, d, h, rz, steps, step_w, top); n = max(1, round(h / .16)); b = Build(name + "_nosing")
    for item in steps:
        side, off = item if isinstance(item, tuple) else (item, 0); reach = d / 2 if side % 2 == 0 else w / 2
        with b.at(x, y, 0, rz):
            with b.at(rz=side * Q): nosings(b, off - step_w / 2, off + step_w / 2, [(-reach, h)] + [(-reach - .30 * (i + 1), h * (n - i) / (n + 1)) for i in range(n)] + [(0, 0)])
    if b.f: b.done(block=False)
    return o
