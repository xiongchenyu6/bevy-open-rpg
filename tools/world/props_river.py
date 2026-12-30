"""Props of the river and plague chapters: canal houses, plank walks, river lanterns, wrecks, mud walls, roots, bells."""
import kit
from kit import *

Q = math.pi / 2
R2 = math.sqrt(0.5)
PALETTE.update({
    "talisman": ((0.60, 0.40, 0.095), 0.8), "splash": ((0.52, 0.64, 0.66), 0.35), "heart_light": ((.25, .066, .012), 1), "heart_red": ((.25, .018, .006), 1), "mud_wet": ((0.150, 0.118, 0.082), 0.5), "cloth_grey": ((0.205, 0.200, 0.185), 0.9), "boat_lantern": ((1.0, 0.20, 0.06), 0.6),
    "persimmon": ((0.52, 0.165, 0.030), 0.45), "jujube": ((0.30, 0.040, 0.022), 0.4), "radish": ((0.56, 0.50, 0.42), 0.6),
    "fungus": ((0.37, 0.33, 0.13), 0.55), "fungus_b": ((0.31, 0.16, 0.075), 0.55), "briar": ((0.040, 0.064, 0.036), 0.8), "briar_b": ((0.105, 0.066, 0.032), 0.9),
    "flame_root": ((.25, .125, .022), 1), "flame_body": ((.25, .072, .004), 1), "flame_tip": ((.25, .028, .001), 1), "green_root": ((.138, .25, .088), 1), "green_body": ((.025, .213, .05), 1), "green_tip": ((.005, .113, .025), 1),
    "sacking": ((0.33, 0.27, 0.18), 0.95), "gold_paper": ((0.44, 0.32, 0.09), 0.9), "damp": ((0.070, 0.052, 0.034), 0.35), "flood": ((0.26, 0.255, 0.20), 0.85), "algae": ((0.055, 0.070, 0.036), 0.5), "char": ((0.030, 0.026, 0.022), 0.95),
    "stone_moss": ((0.140, 0.170, 0.092), 0.9),
    "jade": ((0.13, 0.34, 0.235), 0.28), "jade_dark": ((0.06, 0.17, 0.12), 0.4), "fire_green": ((0.12, 1.0, 0.22), 0.6), "fire_gold": ((1.0, 0.50, 0.10), 0.6), "ember_red": ((0.25, 0.015, 0.006), 0.6), "root_red": ((0.22, 0.030, 0.035), 0.5), "humus": ((0.085, 0.066, 0.042), 0.95),
    "mudwall": ((0.27, 0.19, 0.115), 0.95), "bronze": ((0.17, 0.14, 0.065), 0.4), "deadwood": ((0.12, 0.10, 0.08), 0.9), "ash": ((0.115, 0.108, 0.100), 0.95), "linen": ((0.46, 0.44, 0.38), 0.9),
    "rope": ((0.30, 0.22, 0.12), 0.95), "wood_wet": ((0.075, 0.050, 0.036), 0.45), "wood_grey": ((0.20, 0.165, 0.125), 0.85),
    "petal": ((0.80, 0.36, 0.34), 0.8), "petal_pale": ((0.82, 0.70, 0.52), 0.8), "wick": ((1.0, 0.45, 0.12), 0.6),
    "puddle": ((0.055, 0.060, 0.050), 0.06), "pool": ((0.016, 0.052, 0.056), 0.05), "spring": ((0.035, 0.175, 0.185), 0.05), "void": ((0.002, 0.003, 0.004), 1.0), "rock_wet": ((0.10, 0.115, 0.12), 0.5), "sand": ((0.30, 0.25, 0.17), 0.95), "silt": ((0.115, 0.095, 0.065), 0.6),
})
EMIT.update({"wick": 20.0, "boat_lantern": 6.0, "fire_green": 1.2, "fire_gold": 1.7, "ember_red": 6.0, "heart_light": 3.4, "heart_red": 2.2, "flame_root": 3.5, "flame_body": 3.0, "flame_tip": 2.3, "green_root": 4.4, "green_body": 3.6, "green_tip": 3.2})


def _done(self, walk=False, block=True, collection=None):
    """Build.done with the material of every face set before validate() drops doubled faces, which would shift the rest."""
    me = bpy.data.meshes.new(self.name); me.from_pydata(self.v, [], self.f)
    for name in self.mats: me.materials.append(mat(name))
    me.polygons.foreach_set("material_index", self.m); me.polygons.foreach_set("use_smooth", self.s); me.validate(); me.update()
    o = bpy.data.objects.new(self.name, me); o["walk"], o["block"] = bool(walk), bool(block); (collection or bpy.context.scene.collection).objects.link(o); return o


Build.done = _done


def S(u, w):
    """Ground point from picture directions: u metres to the right, w metres away from the viewer."""
    return (u - w) * R2, (u + w) * R2


def Ss(points):
    return [S(u, w) for u, w in points]


def smooth(points, step=0.6, closed=False):
    """Catmull-Rom curve through the points, resampled about every step metres."""
    p = [Vector(q) for q in points]; n = len(p); out = []
    get = (lambda i: p[i % n]) if closed else (lambda i: p[0] * 2 - p[1] if i < 0 else p[-1] * 2 - p[-2] if i >= n else p[i])
    for i in range(n if closed else n - 1):
        a, b, c, d = get(i - 1), get(i), get(i + 1), get(i + 2); m = max(1, round((c - b).length / step))
        for k in range(m):
            t = k / m; out.append(tuple(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t ** 3)))
    return out if closed else out + [tuple(p[-1])]


def distance(poly):
    """Signed distance to a closed outline, positive inside."""
    import numpy as np
    a = np.array(poly, float); b = np.roll(a, -1, 0); d = b - a; L = (d * d).sum(1)

    def f(x, y):
        q = np.array((x, y)) - a; t = np.clip((q * d).sum(1) / L, 0, 1); near = math.sqrt((((q - d * t[:, None]) ** 2).sum(1)).min())
        cross = (a[:, 1] > y) != (b[:, 1] > y); xs = a[:, 0] + (y - a[:, 1]) * d[:, 0] / np.where(d[:, 1] == 0, 1e-9, d[:, 1])
        return near if (cross & (x < xs)).sum() % 2 else -near
    return f


def island(name, poly, material, top=0.0, bed=-2.2, shore=2.2, rough=0.12, step=0.35, bumps=None, freq=0.5, level=-1.0, ragged=1.0):
    """Land with a soft shore: rises from the river bed to top over shore metres inside the outline. Only what is above level can be walked on.
    Returns its height function."""
    f = distance(poly); xs, ys = [p[0] for p in poly], [p[1] for p in poly]; pad = 1.4; cache = {}

    def h(x, y):
        key = (round(x, 3), round(y, 3))
        if key not in cache:
            d = f(x, y) + (.55 * noise.noise(Vector((x * .55, y * .55, 3.1))) + .22 * noise.noise(Vector((x * 1.7, y * 1.7, 9.2)))) * ragged
            t = max(0.0, min(1.0, (d + 1.0) / shore)); t = 1 - (1 - t) ** 2.2
            z = bed + (top - bed) * t + rough * t * noise.noise(Vector((x * freq, y * freq, 0))); cache[key] = z + (bumps(x, y) * t if bumps else 0)
        return cache[key]
    box = (min(xs) - pad, min(ys) - pad, max(xs) + pad, max(ys) + pad)
    for o in (terrain(name, *box, h, material, step, True, lambda x, y: h(x, y) > level), terrain(name + "_bed", *box, h, material, step, False, lambda x, y: h(x, y) <= level)):  # shaded by the slope of h, so that no seam shows between the two
        o.data.normals_split_custom_set_from_vertices([Vector((h(v.co.x - .12, v.co.y) - h(v.co.x + .12, v.co.y), h(v.co.x, v.co.y - .12) - h(v.co.x, v.co.y + .12), .24)).normalized() for v in o.data.vertices])
    return h


def beds(x, y, rise_=0.9, step=0.17, scale=0.13, seed=0.0):
    """Level rock beds with a low ledge between them, for island(bumps=...)."""
    f = rise_ * (noise.noise(Vector((x * scale, y * scale, seed))) + .25 * noise.noise(Vector((x * scale * 4, y * scale * 4, seed + 3)))) / step; k = math.floor(f); t = min(1, (f - k) / .22); return (k + t) * step


def tide_pool(x, y, h, r=1.5, drop=0.22):
    """Water left in a hollow of h by the last tide: its edge is where the rock rises through it, dark and wet all round."""
    z, cell = h(x, y) + drop, .06; R = r * 1.5; cells = [(i, j) for j in range(int((y - R) / cell) - 1, int((y + R) / cell) + 1) for i in range(int((x - R) / cell) - 1, int((x + R) / cell) + 1)]; b = Build("damp")
    region(b, cells, cell, lambda px, py: min((z + .07 - h(px, py)) * 4, R - .1 - math.dist((px, py), (x, y))), lambda px, py, w: h(px, py) + .006, "rock_wet"); b.done(walk=True, block=False); b = Build("water_pool")
    region(b, cells, cell, lambda px, py: min((z - h(px, py)) * 4, R - .25 - math.dist((px, py), (x, y))), lambda px, py, w: z, "pool"); return b.done(block=False)


def crisp(o, angle=36):
    """Smooth shading that keeps the hard edges: rock with clean faces instead of a mosaic of triangles."""
    o.data.set_sharp_from_angle(angle=math.radians(angle)); return o


def region(b, cells, cell, value, height, material):
    """Adds the part of a grid where value(x, y) > 0, cut along the zero line. cells: (i, j) squares of size cell to look at; height(x, y, value)."""
    vs, fs, ids, known = [], [], {}, {}

    def v(c):
        if c not in known: known[c] = value(c[0] * cell, c[1] * cell)
        return known[c]

    def put(key, x, y, w):
        if key not in ids: ids[key] = len(vs); vs.append((x, y, height(x, y, w)))
        return ids[key]
    for i, j in cells:
        c = ((i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)); q = [v(k) for k in c]; face = []
        if max(q) <= 0: continue
        for t in range(4):
            e, q0, q1 = c[(t + 1) % 4], q[t], q[(t + 1) % 4]
            if q0 > 0: face.append(put(c[t], c[t][0] * cell, c[t][1] * cell, q0))
            if (q0 > 0) != (q1 > 0): u = q0 / (q0 - q1); face.append(put(tuple(sorted((c[t], e))), (c[t][0] + (e[0] - c[t][0]) * u) * cell, (c[t][1] + (e[1] - c[t][1]) * u) * cell, 0))
        if len(face) > 2: fs.append(face)
    b.add(vs, fs, material, True)


def blot(name, spots, h, material, lift=.014, rag=.6, grow=0.0, cell=.07, seed=0, level=None, walk=True):
    """Patches with a natural outline lying on h(x, y): moss, standing rain, ash. spots: (x, y, half length, half width, angle). rag 0 is smooth, 1 tears the
    edge into islands; grow moves the outline out; level: height of still water, which only follows the ground where that is higher."""
    b = Build(name)
    for i, (x, y, rx, ry, a) in enumerate(spots):
        ca, sa, R = math.cos(a), math.sin(a), 1.45 * max(rx, ry); off = Vector((i * 5.3 + seed * 2.7, seed * 1.9, i * 1.1)); f1 = 1.1 / min(rx, ry)

        def value(px, py):
            dx, dy, q = px - x, py - y, Vector((px, py, 0)) + off
            return 1 + grow - math.hypot((dx * ca + dy * sa) / rx, (dy * ca - dx * sa) / ry) + rag * (.9 * noise.noise(q * f1) + .45 * noise.noise(q * 3.2) + .28 * noise.noise(q * 8))
        region(b, [(k, j) for j in range(int((y - R) / cell) - 1, int((y + R) / cell) + 1) for k in range(int((x - R) / cell) - 1, int((x + R) / cell) + 1)], cell, value, lambda px, py, w: h(px, py) + lift if level is None else max(level, h(px, py) + .01), material)
    return b.done(walk=walk, block=False)


def mossy(spots, h, floor="stone_moss.flag", seed=0, blades=26, size=.24):
    """Moss creeping out of the joints: green-stained paving (floor None: the slabs are stained already), thick cushions in the middle, a few tufts."""
    if floor: blot("moss_stain", spots, h, floor, .006, .95, .25, seed=seed)
    blot("moss", spots, h, "moss", .016, 1.0, -.30, seed=seed); r = random.Random(seed + 4); pts = []
    for x, y, rx, ry, a in spots:
        for _ in range(blades): p, q = r.gauss(0, rx * .40), r.gauss(0, ry * .40); pts.append((x + p * math.cos(a) - q * math.sin(a), y + p * math.sin(a) + q * math.cos(a)))
    tufts(pts, h, size, "moss", seed, 7, .07)


def treads(points, h, size=.42, seed=0, kinds=("stone", "stone", "stone_pale", "stone_moss")):
    """Stepping stones: worn flat boulders bedded in the ground."""
    r = random.Random(seed + 5); b = Build("treads"); n = 18
    for x, y in points:
        s, a0, k0, off = size * r.uniform(.78, 1.2), r.uniform(0, 6.3), r.uniform(.66, .95), r.uniform(0, 50); z = sum(h(x + math.cos(t) * s, y + math.sin(t) * s) for t in range(6)) / 6; ring = []
        for j in range(n): c = Vector((math.cos(j * math.tau / n), math.sin(j * math.tau / n), 0)); ring.append(c * s * (1 + .34 * noise.noise(c * 1.1 + Vector((0, 0, off))) + .12 * noise.noise(c * 3 + Vector((0, 0, off)))))
        with b.at(x, y, z, a0): b.add([(p.x * k, p.y * k * k0, up) for k, up in ((1.0, -.15), (1.0, .030), (.92, .062), (.5, .070)) for p in ring] + [(0, 0, .066)], [(i * n + j, i * n + (j + 1) % n, (i + 1) * n + (j + 1) % n, (i + 1) * n + j) for i in range(3) for j in range(n)] + [(3 * n + j, 3 * n + (j + 1) % n, 4 * n) for j in range(n)], r.choice(kinds), True)
    return crisp(b.done(walk=True, block=False), 50)


def skirt(line, z0, z1, material, rag=.14, out=.014, seed=0, step=.16):
    """Stain along the foot of a wall or platform with a ragged upper edge: flood marks, algae at the waterline."""
    if sum(a[0] * c[1] - c[0] * a[1] for a, c in zip(line, [*line[1:], line[0]])) < 0: line = line[::-1]
    b = Build("stain")
    for (x0, y0), (x1, y1) in zip(line, [*line[1:], line[0]]):
        L = math.hypot(x1 - x0, y1 - y0); n = max(1, round(L / step)); nx, ny = (y1 - y0) / L * out, (x0 - x1) / L * out; vs = []
        for i in range(n + 1): x, y = x0 + (x1 - x0) * i / n, y0 + (y1 - y0) * i / n; e = rag * (1.2 * noise.noise(Vector((x * .9, y * .9, seed))) + .8 * noise.noise(Vector((x * 3.5, y * 3.5, seed + 2)))); vs += [(x + nx, y + ny, z0), (x + nx, y + ny, z1 + e)]
        b.add(vs, [(2 * i, 2 * i + 2, 2 * i + 3, 2 * i + 1) for i in range(n)], material, True)
    return b.done(block=False)


def arc_ring(x, y, z, r0, r1, n=18, seed=0, material="stone_pale", missing=()):
    """Ring of wedge-shaped slabs let into a floor, with a sunk band along the middle."""
    r = random.Random(seed + 14); b = Build("ring"); m = 5; material = weathered(material)
    for i in range(n):
        if i in missing: continue
        t, g, vs = z + r.uniform(-.012, .012), .018 / r1, []; prof = ((r0, z - .15), (r0 + .015, t - .012), (r0 + .035, t), (r0 + .13, t), (r0 + .16, t - .028), (r1 - .16, t - .028), (r1 - .13, t), (r1 - .035, t), (r1 - .015, t - .012), (r1, z - .15)); k = len(prof)
        for j in range(m + 1): a = (i * math.tau / n + g) + (math.tau / n - 2 * g) * j / m; vs += [(x + math.cos(a) * q, y + math.sin(a) * q, zz) for q, zz in prof]
        b.add(vs, [(j * k + e, (j + 1) * k + e, (j + 1) * k + e + 1, j * k + e + 1)[::-1] for j in range(m) for e in range(k - 1)] + [tuple(range(k)), tuple(reversed(range(m * k, m * k + k)))], material if r.random() < .8 else sister(material))
    return b.done(walk=True, block=False)


def lamp_line(points, z, gap=3.0, seed=0, h=2.3, foot=-2.2, every=1):
    """Lanterns on a rope along a walk, on poles standing in the water beside it."""
    r = random.Random(seed + 23); b = Build("lamp_line"); tops = []
    for i, (x, y) in enumerate(along(points, gap)):
        t = Vector((x + r.uniform(-.08, .08), y + r.uniform(-.08, .08), z + h + r.uniform(-.12, .12))); b.tube([(x, y, foot), tuple(t)], [.06, .042], "wood_grey" if i % 2 else "wood", 8)
        if tops: p = tops[-1]; b.tube([tuple(p.lerp(t, k / 8) - Vector((0, 0, .30 * math.sin(math.pi * k / 8) + .06))) for k in range(9)], .014, "rope", 5)
        if i % every == 0: b.beam(tuple(t - Vector((0, 0, .10))), tuple(t + Vector((.26, -.26, -.06))), .035, .04, "wood"); lantern(b, t.x + .24, t.y - .24, t.z - .14, .15, .14)
        tops.append(t)
    return b.done()


def torn_sail(corners, seed=0, battens=5, material="cloth_pale"):
    """Battened lug sail lying where it fell, rotten holes and frayed edges. corners: four 3D points in order."""
    a, c, d, e = (Vector(p) for p in corners); n, m = max(12, int((c - a).length / .035)), max(12, int((e - a).length / .035)); b = Build("cloth_sail"); off = seed * 3.7

    def at(u, v): p = a.lerp(c, u).lerp(e.lerp(d, u), v); return p + Vector((0, 0, .10 * noise.noise(Vector((u * 5, v * 7, off))) - .22 * abs(math.sin(math.pi * battens * v)) * (.5 + .5 * u)))
    def whole(u, v): return min(u, 1 - u, v * 1.4, (1 - v) * .8) * 6 + 1.1 * noise.noise(Vector((u * 6, v * 7, off + 9))) + .5 * noise.noise(Vector((u * 24, v * 9, off))) > -.12 and noise.noise(Vector((u * 5.5, v * 6.5, off + 4))) + .35 * noise.noise(Vector((u * 26, v * 26, off))) < .34
    b.add([at(i / n, j / m) for j in range(m + 1) for i in range(n + 1)], [(j * (n + 1) + i, j * (n + 1) + i + 1, (j + 1) * (n + 1) + i + 1, (j + 1) * (n + 1) + i) for j in range(m) for i in range(n) if whole((i + .5) / n, (j + .5) / m)], material, True)
    for k in range(battens + 1): v = k / battens; b.tube([tuple(at(u, v) + Vector((0, 0, .03))) for u in (0, .25, .5, .75, 1)], .030, "wood_pale", 8)
    return b.done()


def footing(x, y, w, d, rz=0.0):
    """Corners of a house's walls."""
    return [(x + px * math.cos(rz) - py * math.sin(rz), y + px * math.sin(rz) + py * math.cos(rz)) for px, py in ((-w / 2, -d / 2), (w / 2, -d / 2), (w / 2, d / 2), (-w / 2, d / 2))]


def flooded(x, y, w, d, rz, base, level, high=1.35, seed=0, gables=(False, False)):
    """High-water marks on a house's walls and slime where it stands in the water; gables: ends of a canal_house with a gable wall."""
    parts = [(x, y, w, d)] + [(x + q * w / 2 * math.cos(rz), y + q * w / 2 * math.sin(rz), .31, d + .02) for q, on in zip((-1, 1), gables) if on]
    for k, (px, py, pw, pd) in enumerate(parts):
        f = footing(px, py, pw, pd, rz); skirt(f, base, level + high, "flood", .20, .012, seed); skirt(f, base, level + high * .52, "silt", .16, .018, seed + 1); skirt(footing(px, py, pw + .11, pd + .11, rz), base, level + .20, "algae", .10, .012, seed + 2)


def polished(name, metallic=0.0, rough=None, coat=0.0, base=None):
    """Lets a flat colour of the palette catch the sky: puddles as mirrors, wet earth under a film of water."""
    m = mat(name); skin = m.node_tree.nodes["Principled BSDF"]
    if base:
        for link in list(skin.inputs["Base Color"].links): m.node_tree.links.remove(link)
        skin.inputs["Base Color"].default_value = (*base, 1)
    skin.inputs["Metallic"].default_value = metallic; skin.inputs["Coat Weight"].default_value = coat; skin.inputs["Coat Roughness"].default_value = .16
    if rough is not None: skin.inputs["Roughness"].default_value = rough
    return name


def by_mood(name, **looks):
    """Another colour and glow for a plain material in some moods: by_mood("boat_lantern", souls=((.2, .19, .17), 0))."""
    m = mat(name); skin = m.node_tree.nodes["Principled BSDF"]; [m.node_tree.links.remove(link) for link in list(skin.inputs["Base Color"].links)]; usual = (PALETTE[name][0], EMIT.get(name, 0))

    def recolour(scene, *_):
        colour, light = looks.get(scene.render.filepath.split("beauty.")[-1].split(".")[0], usual); skin.inputs["Base Color"].default_value = skin.inputs["Emission Color"].default_value = (*colour, 1); skin.inputs["Emission Strength"].default_value = light
    bpy.app.handlers.render_pre.append(recolour)


def haze(near, far, top=3.0, most=.6, colour=(.74, .78, .78)):
    """Ground mist between the rear houses: every material turns pale with the distance (picture direction away, near to far) and close to
    the ground. It takes the light of the mood, and being a colour it leaves the walk grid and the data pass alone. Call it last."""
    for m in [m for m in bpy.data.materials if m.use_nodes and m.name.split(".")[0] not in EMIT]:
        nt = m.node_tree; out = next((n for n in nt.nodes if n.type == "OUTPUT_MATERIAL"), None)
        if not out or not out.inputs["Surface"].links: continue
        new, link = nt.nodes.new, nt.links.new; skin = out.inputs["Surface"].links[0].from_socket; geo, away, split, air = new("ShaderNodeNewGeometry"), new("ShaderNodeVectorMath"), new("ShaderNodeSeparateXYZ"), new("ShaderNodeTexNoise")
        away.operation = "DOT_PRODUCT"; away.inputs[1].default_value = (-R2, R2, 0); air.inputs["Scale"].default_value, air.inputs["Detail"].default_value = .17, 3; [link(geo.outputs["Position"], n.inputs[0]) for n in (away, split, air)]

        def ramp(socket, a, b, lo, hi):
            r = new("ShaderNodeMapRange"); r.interpolation_type = "SMOOTHSTEP"; link(socket, r.inputs["Value"])
            for k, v in (("From Min", a), ("From Max", b), ("To Min", lo), ("To Max", hi)): r.inputs[k].default_value = v
            return r.outputs[0]

        def times(a, b):
            k = new("ShaderNodeMath"); k.operation = "MULTIPLY"; k.use_clamp = True; link(a, k.inputs[0]); link(b, k.inputs[1]); return k.outputs[0]
        share = times(times(ramp(away.outputs["Value"], near, far, 0, most), ramp(split.outputs[2], .1, top, 1, .08)), ramp(air.outputs["Fac"], .34, .62, .45, 1))
        mist, up, mix = new("ShaderNodeBsdfDiffuse"), new("ShaderNodeCombineXYZ"), new("ShaderNodeMixShader"); up.inputs[2].default_value = 1; mist.inputs["Color"].default_value = (*colour, 1); link(up.outputs[0], mist.inputs["Normal"])
        link(share, mix.inputs[0]); link(skin, mix.inputs[1]); link(mist.outputs[0], mix.inputs[2]); link(mix.outputs[0], out.inputs["Surface"])


def burning(name):
    """Fire gives light and takes none: without a surface colour no lamp beside it can wash it out."""
    m = mat(name); skin = m.node_tree.nodes["Principled BSDF"]
    for link in list(skin.inputs["Base Color"].links): m.node_tree.links.remove(link)
    skin.inputs["Base Color"].default_value = (0, 0, 0, 1); skin.inputs["Specular IOR Level"].default_value = 0; return name


def tongues(b, x, y, z, tall=1.2, wide=.13, n=7, seed=0, kind="flame"):
    """Fire: one tall tongue among shorter ones, yellow at the root, orange, red at the tips."""
    r = random.Random(seed + 3); [burning(kind + part) for part in ("_root", "_body", "_tip")]
    for i in range(n):
        a, d, t = i * 2.4 + seed, wide * .85 * math.sqrt(i), tall * (1, .66, .54, .60, .44, .36, .30, .40, .28)[i % 9] * r.uniform(.9, 1.1); px, py, q, w = x + math.cos(a) * d, y + math.sin(a) * d, wide * (.55 + .25 * i / n) * (-1) ** i, wide * (1.25 if i == 0 else .85)
        line = [(px + q * math.sin(k * .52) * (k / 9), py + q * .6 * math.cos(k * .7 + i) * (k / 9), z + t * k / 9) for k in range(10)]; fat = [w * f for f in (.70, .98, 1.0, .88, .70, .52, .36, .22, .11, .015)]
        for lo, hi, m in ((0, 3, kind + "_root"), (3, 6, kind + "_body"), (6, 9, kind + "_tip")): b.tube(line[lo:hi + 1], fat[lo:hi + 1], m, 10)


def sister(material):
    """The darker rock made by rock_skin(), for variety."""
    return material + "_b" if material + "_b" in bpy.data.materials else "stone_dark"


class Shade:
    """Shorthand for building a node material by name."""

    def __init__(self, name, rough=.8):
        self.m = bpy.data.materials.get(name) or bpy.data.materials.new(name); self.m.use_nodes = True; self.nt = self.m.node_tree; self.bsdf = self.nt.nodes["Principled BSDF"]; self.bsdf.inputs["Roughness"].default_value = rough; self.geo = self.node("NewGeometry"); self.at = self.geo.outputs["Position"]

    def node(self, kind, **fields):
        n = self.nt.nodes.new("ShaderNode" + kind); [setattr(n, k, v) for k, v in fields.items()]; return n

    def put(self, socket, v):
        if isinstance(v, bpy.types.NodeSocket): self.nt.links.new(v, socket)
        else: socket.default_value = (*v, 1) if socket.type == "RGBA" and not isinstance(v, (int, float)) else (v, v, v, 1) if socket.type == "RGBA" else v

    def math(self, op, *args):
        n = self.node("Math", operation=op); [self.put(n.inputs[i], a) for i, a in enumerate(args)]; return n.outputs[0]

    def rise(self, v, lo, hi, a=0.0, b=1.0):
        n = self.node("MapRange", interpolation_type="SMOOTHSTEP"); [self.put(n.inputs[k], q) for k, q in zip(("Value", "From Min", "From Max", "To Min", "To Max"), (v, lo, hi, a, b))]; return n.outputs[0]

    def noise(self, scale, detail=4, at=None):
        n = self.node("TexNoise"); self.put(n.inputs["Vector"], at or self.at); n.inputs["Scale"].default_value, n.inputs["Detail"].default_value = scale, detail; return n

    def joints(self, scale, width, at):
        n = self.node("TexVoronoi", feature="DISTANCE_TO_EDGE"); self.put(n.inputs["Vector"], at); n.inputs["Scale"].default_value = scale; return self.rise(n.outputs["Distance"], 0, width)

    def warped(self, amount=.9, stretch=(1, 1, .62)):
        n = self.node("VectorMath", operation="MULTIPLY_ADD"); self.put(n.inputs[0], self.noise(1.1, 4).outputs["Color"]); n.inputs[1].default_value = (amount,) * 3; self.put(n.inputs[2], self.at); m = self.node("Mapping"); m.inputs["Scale"].default_value = stretch; self.put(m.inputs[0], n.outputs[0]); return m.outputs[0]

    def product(self, *values):
        v = values[0]
        for w in values[1:]: v = self.math("MULTIPLY", v, w)
        return v

    def tint(self, colour, value):
        n = self.node("MixRGB", blend_type="MULTIPLY"); n.inputs[0].default_value = 1; self.put(n.inputs[1], colour); self.put(n.inputs[2], value); return n.outputs[0]

    def bump(self, height, distance, strength=.8):
        n = self.node("Bump"); n.inputs["Strength"].default_value, n.inputs["Distance"].default_value = strength, distance; self.put(n.inputs["Height"], height); self.put(self.bsdf.inputs["Normal"], n.outputs[0])


def rock_skin(name="rock_wet", colour=None, level=-99.0, depth=1.0):
    """Weathered rock: joints and finer cracks (depth: how dark), dark clefts, pale dry tops, black and wet at the waterline. Makes a darker sister, name_b, for crag()."""
    for n, k in ((name, 1.0), (name + "_b", .72)):
        c = [v * k for v in (colour or PALETTE[name.split(".")[0]][0])]; s = Shade(n); at = s.warped(); joint, crack, big, mid, fine = s.joints(.62, .050, at), s.joints(1.9, .060, at), s.noise(.5, 5).outputs["Fac"], s.noise(1.9, 5).outputs["Fac"], s.noise(5.5, 8).outputs["Fac"]
        ao = s.node("AmbientOcclusion", samples=8); ao.inputs["Distance"].default_value = .8; sep, nor = s.node("SeparateXYZ"), s.node("SeparateXYZ"); s.put(sep.inputs[0], s.at); s.put(nor.inputs[0], s.geo.outputs["Normal"]); dry = s.rise(s.math("SUBTRACT", sep.outputs[2], s.math("MULTIPLY", mid, .7)), level - .25, level + .45)
        tone = s.product(s.rise(big, .3, .7, .74, 1.24), s.rise(fine, .3, .7, .74, 1.26), s.rise(joint, 0, 1, 1 - .72 * depth, 1), s.rise(crack, 0, 1, 1 - .34 * depth, 1), s.rise(ao.outputs["AO"], .2, .9, .38, 1), s.rise(nor.outputs[2], .3, .95, .92, 1.32), s.rise(dry, 0, 1, .46, 1))
        s.put(s.bsdf.inputs["Base Color"], s.tint(c, tone)); s.put(s.bsdf.inputs["Roughness"], s.rise(dry, 0, 1, .40, .76)); s.bump(s.math("ADD", s.math("ADD", s.math("MULTIPLY", joint, .55 * depth), s.math("MULTIPLY", crack, .22 * depth)), s.math("ADD", s.math("MULTIPLY", fine, .30), s.math("MULTIPLY", mid, .6))), .16)


def shingle(name="shingle", colour=(.225, .222, .198)):
    """Water-worn cobbles and grit, washed together by the river."""
    if name not in bpy.data.materials:
        s = Shade(name, .85); stone, grit, each, grey = s.joints(4.4, .16, s.at), s.joints(12, .12, s.at), s.node("TexVoronoi"), s.node("RGBToBW"); s.put(each.inputs["Vector"], s.at); each.inputs["Scale"].default_value = 4.4; s.put(grey.inputs[0], each.outputs["Color"])
        s.put(s.bsdf.inputs["Base Color"], s.tint(colour, s.product(s.rise(stone, 0, 1, .40, 1), s.rise(grit, 0, 1, .82, 1), s.rise(grey.outputs[0], .2, .8, .62, 1.42), s.rise(s.noise(.7, 3).outputs["Fac"], .3, .7, .84, 1.14)))); s.bump(s.math("ADD", stone, s.math("MULTIPLY", grit, .3)), .05)
    return name


def weathered(material="stone_pale", name="column", colour=(.350, .345, .320)):
    """Cracked, stained stone in place of the plain pale one; any other material is passed on."""
    if material != "stone_pale": return material
    if name not in bpy.data.materials: rock_skin(name, colour, depth=.42)
    return name


def bank(name, low, high, level, soft=0.35, worn=None, patchy=0.55, cracks=False):
    """Ground that changes with height above the waterline: wet low colour, then high colour broken by worn patches; cracks: fissures of bare rock."""
    m = bpy.data.materials.new(name); m.use_nodes = True; nt = m.node_tree; bsdf = nt.nodes["Principled BSDF"]; new = nt.nodes.new; link = nt.links.new
    geo, sep, big, fine, add, ramp = new("ShaderNodeNewGeometry"), new("ShaderNodeSeparateXYZ"), new("ShaderNodeTexNoise"), new("ShaderNodeTexNoise"), new("ShaderNodeMath"), new("ShaderNodeMapRange")
    big.inputs["Scale"].default_value, big.inputs["Detail"].default_value = .55, 5; fine.inputs["Scale"].default_value, fine.inputs["Detail"].default_value = 3.2, 6
    for n in (sep, big, fine): link(geo.outputs["Position"], n.inputs[0])
    add.operation = "MULTIPLY_ADD"; link(fine.outputs["Fac"], add.inputs[0]); add.inputs[1].default_value = soft * 1.4; link(sep.outputs[2], add.inputs[2])
    link(add.outputs[0], ramp.inputs["Value"]); ramp.inputs["From Min"].default_value, ramp.inputs["From Max"].default_value = level + soft * 1.1, level + soft * 2.2
    dry, mix, shade = new("ShaderNodeMixRGB"), new("ShaderNodeMixRGB"), new("ShaderNodeMixRGB"); spot = new("ShaderNodeMapRange"); spot.inputs["From Min"].default_value, spot.inputs["From Max"].default_value = patchy, patchy + .10
    link(big.outputs["Fac"], spot.inputs["Value"]); link(spot.outputs[0], dry.inputs[0]); c = lambda n: (*PALETTE[n][0], 1)
    dry.inputs[1].default_value, dry.inputs[2].default_value = c(high), c(worn or high); mix.inputs[1].default_value = c(low); link(dry.outputs[0], mix.inputs[2]); link(ramp.outputs[0], mix.inputs[0])
    shade.blend_type, shade.inputs[0].default_value = "MULTIPLY", 1; grey = new("ShaderNodeMapRange"); grey.inputs["From Min"].default_value, grey.inputs["From Max"].default_value, grey.inputs["To Min"].default_value, grey.inputs["To Max"].default_value = .3, .7, .68, 1.3
    link(fine.outputs["Fac"], grey.inputs["Value"]); link(mix.outputs[0], shade.inputs[1]); link(grey.outputs[0], shade.inputs[2]); link(shade.outputs[0], bsdf.inputs["Base Color"])
    wet = new("ShaderNodeMapRange"); wet.inputs["To Min"].default_value, wet.inputs["To Max"].default_value = .35, .95; link(ramp.outputs[0], wet.inputs["Value"]); link(wet.outputs[0], bsdf.inputs["Roughness"])
    if cracks: s = Shade(name); at = s.warped(1.1, (1, 1, 1)); joint, crack = s.joints(.42, .035, at), s.joints(1.5, .045, at); s.put(bsdf.inputs["Base Color"], s.tint(shade.outputs[0], s.product(s.rise(joint, 0, 1, .36, 1), s.rise(crack, 0, 1, .70, 1)))); s.bump(s.math("ADD", s.math("ADD", s.math("MULTIPLY", joint, .6), s.math("MULTIPLY", crack, .25)), s.math("MULTIPLY", fine.outputs["Fac"], .6)), .10, .7)
    return m


def trail(line, width, h, material="earth", lift=0.025, seed=0, name="trail"):
    """Worn path that lies on h(x, y): full depth in the middle, frayed where the grass comes in."""
    c = [p[:2] for p in smooth([(*p[:2], 0) for p in line], min(.35, width * .3))]; b = Build(name); cell, off = min(.11, width * .2), Vector((seed * 3.7, seed * 1.3, 0)); near = {}
    for x, y in c:
        R = int(width * .95 / cell)
        for j in range(-R, R + 1):
            for i in range(-R, R + 1): near.setdefault((int(x / cell) + i, int(y / cell) + j), []).append((x, y))

    def value(x, y):
        q = Vector((x, y, 0)) + off; d = min((math.hypot(x - a, y - e) for i in (0, -1) for j in (0, -1) for a, e in near.get((round(x / cell) + i, round(y / cell) + j), ())), default=99); return 1 - d / (width / 2) + .34 * noise.noise(q * .8) + .30 * noise.noise(q * 2.4) + .22 * noise.noise(q * 6.5)
    region(b, near, cell, value, lambda x, y, w: h(x, y) + .004 + (lift - .004) * min(1, w * 3), material); return b.done(walk=True, block=False)


def ruts(line, h, gauge=1.05, seed=0):
    """Cart tracks pressed into a soft road, water standing in the deeper stretches."""
    c = along([p[:2] for p in smooth([(*p[:2], 0) for p in line], .35)], .45); wet = []
    for q in (-1, 1):
        side = []
        for i, (x, y) in enumerate(c):
            p, o = c[min(i + 1, len(c) - 1)], c[max(i - 1, 0)]; a = math.atan2(p[1] - o[1], p[0] - o[0]); side.append((x - math.sin(a) * q * gauge / 2, y + math.cos(a) * q * gauge / 2))
            if noise.noise(Vector((side[-1][0] * .45, side[-1][1] * .45, seed + q))) > .06: wet.append((*side[-1], .34, .085, a))
        trail(side, .36, h, "damp", .036, seed + q + 2, "ruts")
    blot("water_ruts", wet, h, "puddle", .044, .45, seed=seed, cell=.05)


def papers(points, h, seed=0):
    """Spirit paper blown over the ground."""
    r = random.Random(seed + 61); b = Build("spirit_paper")
    for x, y in points:
        with b.at(x, y, h(x, y) + .05, r.uniform(0, 6.3), 1, r.uniform(-.14, .14), r.uniform(-.14, .14)): b.box(-.055, -.13, 0, .055, .13, .006, r.choice(("linen", "cloth_pale", "gold_paper")))
    return b.done(block=False)


def tufts(points, h, size=0.30, material="moss", seed=0, blades=9, spread=.12):
    """Grass that follows uneven ground."""
    r = random.Random(seed + 61); b = Build("grass")
    for x, y in points:
        z = h(x, y)
        for _ in range(blades):
            a = r.uniform(0, 6.3); b.leaf((x + r.uniform(-spread, spread), y + r.uniform(-spread, spread), z - .02), (math.cos(a) * .5, math.sin(a) * .5, 1), size * r.uniform(.6, 1.3), .035, material, .3)
    return b.done(block=False)


def reedbed(points, h, tall=2.0, seed=0, stalk="leaf_pale", dry=0.4, plumes=0.35):
    """Reeds on uneven ground, tallest in the thick of the bed."""
    r = random.Random(seed + 77); b = Build("reeds")
    for x, y in points:
        z, grow = h(x, y) - .05, .75 + .45 * noise.noise(Vector((x * .35, y * .35, 4.0)))
        for _ in range(r.randint(6, 10)):
            a, bend, hh = r.gauss(.8, .7), r.uniform(.12, .55), tall * grow * r.uniform(.65, 1.15); px, py = x + r.gauss(0, .17), y + r.gauss(0, .17); m = "straw" if r.random() < dry else stalk
            line = [(px + math.cos(a) * bend * t * t, py + math.sin(a) * bend * t * t, z + hh * t) for t in (0, .5, 1)]; b.tube(line, [.013, .010, .005], m, 3, False)
            for t in (0, 1, 1): q = r.uniform(0, 6.3); b.leaf(Vector(line[t]) + Vector((0, 0, hh * .2 * r.random())), (math.cos(q), math.sin(q), 1.1), .62, .04, m, .5)
            if r.random() < plumes:
                q = Vector((math.cos(a), math.sin(a), 0))
                for k in range(4): b.leaf(Vector(line[2]) - Vector((0, 0, .06 * k)), q * (.5 + .1 * k) + Vector((r.uniform(-.2, .2), r.uniform(-.2, .2), .8)), .30, .055, "cloth_pale" if k % 2 else "straw", .5)
    return b.done(block=False)


def shore(h, box, n, low, high, seed=0, keep=None, patchy=0.0, scale=0.28):
    """Points where the ground lies between low and high, gathered into drifts. box is in picture directions (u0, w0, u1, w1)."""
    r = random.Random(seed + 101); out = []
    for _ in range(n):
        x, y = S(r.uniform(box[0], box[2]), r.uniform(box[1], box[3])); z = h(x, y)
        if low < z < high and noise.noise(Vector((x * scale, y * scale, seed * 5.0))) > patchy and (keep is None or keep(x, y)): out.append((x, y))
    return out


def in_view(anchors, lines=(), near=4.2, side=1.1):
    """keep() for tall plants: false right in front of an anchor (x, y) or of a walk."""
    spots = [((x + y) * R2, (y - x) * R2) for x, y in [a[:2] for a in anchors] + [p for l in lines for p in along(l, .8)]]

    def ok(x, y):
        u, w = (x + y) * R2, (y - x) * R2; return not any(abs(u - a) < side and c - near < w < c + .8 for a, c in spots)
    return ok


def river(deep, shallow, reach=1.6, rough=0.10, ripple=0.10, scale=1.1, stretch=0.0, foam=0.0, caps=0.0, whirl=None, froth=(.55, .64, .62)):
    """The place's water: dark in the open, paler and thicker where the bed or a wall is near, with small waves."""
    m = bpy.data.materials.new("water"); m.use_nodes = True; nt = m.node_tree; bsdf = nt.nodes["Principled BSDF"]; new = nt.nodes.new
    ao = new("ShaderNodeAmbientOcclusion"); ao.inside = True; ao.samples = 12; ao.inputs["Distance"].default_value = reach
    ramp = new("ShaderNodeValToRGB"); e = ramp.color_ramp.elements
    e[0].position, e[0].color = .30, (*shallow, 1); e[1].position, e[1].color = .97, (*deep, 1)
    nt.links.new(ao.outputs["AO"], ramp.inputs[0]); nt.links.new(ramp.outputs[0], bsdf.inputs["Base Color"])
    geo, wave, bump = new("ShaderNodeNewGeometry"), new("ShaderNodeTexNoise"), new("ShaderNodeBump")
    mapping = new("ShaderNodeMapping"); mapping.inputs["Rotation"].default_value = (0, 0, stretch); mapping.inputs["Scale"].default_value = (1, 2.6, 1)
    wave.inputs["Scale"].default_value, wave.inputs["Detail"].default_value = scale, 4
    nt.links.new(geo.outputs["Position"], mapping.inputs[0]); nt.links.new(mapping.outputs[0], wave.inputs["Vector"]); nt.links.new(wave.outputs["Fac"], bump.inputs["Height"])
    bump.inputs["Strength"].default_value, bump.inputs["Distance"].default_value = ripple, .5; nt.links.new(bump.outputs[0], bsdf.inputs["Normal"])
    bsdf.inputs["Roughness"].default_value = rough
    if foam or caps or whirl:
        def calc(op, a, b=None, c=None):
            n = new("ShaderNodeMath"); n.operation = op
            for i, v in enumerate((a, b, c)):
                if v is None: continue
                if isinstance(v, (int, float)): n.inputs[i].default_value = v
                else: nt.links.new(v, n.inputs[i])
            return n.outputs[0]

        def rise(v, lo, hi): return calc("SMOOTH_MIN", calc("SMOOTH_MAX", calc("DIVIDE", calc("SUBTRACT", v, lo), hi - lo), 0, .05), 1, .05)
        fine = new("ShaderNodeTexNoise"); fine.inputs["Scale"].default_value, fine.inputs["Detail"].default_value = 2.4, 7; nt.links.new(geo.outputs["Position"], fine.inputs[0]); total = calc("MULTIPLY", calc("MULTIPLY", rise(calc("ADD", calc("SUBTRACT", 1, ao.outputs["AO"]), calc("MULTIPLY", fine.outputs["Fac"], .9)), .92, 1.10), rise(ao.outputs["AO"], .16, .30)), foam)
        if caps:  # broken crests along the waves
            crest = new("ShaderNodeTexNoise"); crest.inputs["Scale"].default_value, crest.inputs["Detail"].default_value = scale * .55, 3; far = new("ShaderNodeMapping"); far.inputs["Rotation"].default_value = (0, 0, stretch); far.inputs["Scale"].default_value = (.55, 3.0, 1)
            nt.links.new(geo.outputs["Position"], far.inputs[0]); nt.links.new(far.outputs[0], crest.inputs["Vector"]); total = calc("ADD", total, calc("MULTIPLY", calc("MULTIPLY", rise(crest.outputs["Fac"], .60, .68), rise(fine.outputs["Fac"], .46, .62)), caps))
        dark = 1.0
        if whirl:  # spiral arms winding into the hole
            cx, cy, R = whirl; sep = new("ShaderNodeSeparateXYZ"); nt.links.new(geo.outputs["Position"], sep.inputs[0]); dx, dy = calc("SUBTRACT", sep.outputs[0], cx), calc("SUBTRACT", sep.outputs[1], cy)
            rad = calc("SQRT", calc("ADD", calc("MULTIPLY", dx, dx), calc("MULTIPLY", dy, dy))); turn = calc("ADD", calc("ARCTAN2", dy, dx), calc("MULTIPLY", calc("LOGARITHM", calc("ADD", rad, .6), math.e), 3.2))
            near = calc("SUBTRACT", 1, rise(rad, R * .55, R * 1.45)); turn = calc("ADD", turn, calc("MULTIPLY", calc("SUBTRACT", fine.outputs["Fac"], .5), .3)); arm = calc("SINE", calc("MULTIPLY", turn, 5))
            # threads that run along the spiral: noise wound around the hole, long in the direction of the current
            wound, thread = new("ShaderNodeCombineXYZ"), new("ShaderNodeTexNoise"); thread.inputs["Scale"].default_value, thread.inputs["Detail"].default_value = 1, 4
            for k, v in enumerate((calc("MULTIPLY", calc("COSINE", turn), 4.2), calc("MULTIPLY", calc("SINE", turn), 4.2), calc("MULTIPLY", calc("LOGARITHM", calc("ADD", rad, .6), math.e), 1.6))): nt.links.new(v, wound.inputs[k])
            nt.links.new(wound.outputs[0], thread.inputs["Vector"]); strand = calc("ADD", calc("ADD", thread.outputs["Fac"], calc("MULTIPLY", arm, .15)), calc("MULTIPLY", fine.outputs["Fac"], .22))
            total = calc("ADD", total, calc("MULTIPLY", near, calc("MULTIPLY", rise(strand, .70, .86), .9))); dark = rise(rad, .3, R * .34)
            nt.links.new(calc("ADD", calc("MULTIPLY", wave.outputs["Fac"], calc("SUBTRACT", 1, near)), calc("MULTIPLY", thread.outputs["Fac"], calc("MULTIPLY", near, 1.2))), bump.inputs["Height"])
        mix, deepen = new("ShaderNodeMixRGB"), new("ShaderNodeMixRGB"); deepen.blend_type, deepen.inputs[0].default_value = "MULTIPLY", 1; nt.links.new(ramp.outputs[0], mix.inputs[1]); mix.inputs[2].default_value = (*froth, 1); nt.links.new(calc("MINIMUM", total, .92), mix.inputs[0]); nt.links.new(mix.outputs[0], deepen.inputs[1])
        if whirl: g = new("ShaderNodeCombineXYZ"); [nt.links.new(calc("ADD", calc("MULTIPLY", dark, .92), .08), g.inputs[i]) for i in range(3)]; nt.links.new(g.outputs[0], deepen.inputs[2])
        else: deepen.inputs[2].default_value = (1, 1, 1, 1)
        nt.links.new(deepen.outputs[0], bsdf.inputs["Base Color"]); nt.links.new(calc("ADD", calc("MULTIPLY", total, .6), rough), bsdf.inputs["Roughness"])
    return m


def move(o, x=0, y=0, z=0, rx=0.0, ry=0.0, rz=0.0):
    """Tilts a finished object about its own origin, then sets it down at x, y, z."""
    o.data.transform(Matrix.Translation((x, y, z)) @ Matrix.Rotation(rz, 4, "Z") @ Matrix.Rotation(ry, 4, "Y") @ Matrix.Rotation(rx, 4, "X")); return o


# ---------------------------------------------------------------- canal town
def stepped_gable(b, x, d, h, rise, th=0.30):
    """Horse-head wall: three level steps that hide the roof's end."""
    half = d / 2 + 0.25
    for y0, y1, top in ((-half, -half * .62, h + rise * .30), (-half * .62, half * .62, h + rise * .30 + rise * .42), (half * .62, half, h + rise * .30)):
        b.box(x - th / 2, y0, 0, x + th / 2, y1, top, "plaster")
        with b.at(x, y0, 0, Q):
            coping(b, y1 - y0, top, th)
    b.box(x - th / 2, -half * .30, h + rise * .72, x + th / 2, half * .30, h + rise * 1.12, "plaster")
    with b.at(x, -half * .30, 0, Q):
        coping(b, half * .60, h + rise * 1.12, th)


def canal_house(name, x, y, w, d, rz=0.0, h1=2.8, h2=2.3, rise=1.6, gables=(True, True), lit=True, shop=True, seed=0, z=0.0):
    """Two-storey whitewashed canal house: board shop front, timber upper floor with a row of windows, stepped gables."""
    r = random.Random(seed + 5); b = Build(name); H = h1 + h2
    with b.at(x, y, z, rz):
        b.box(-w / 2, -d / 2, 0, w / 2, d / 2, H, "plaster"); b.box(-w / 2 - .05, -d / 2 - .05, 0, w / 2 + .05, d / 2 + .05, .42, "stone.block")
        n = max(3, round(w / 1.15)); door = n // 2
        b.box(-w / 2 + .15, -d / 2 - .10, h1 - .35, w / 2 - .15, -d / 2 + .02, h1 - .05, "wood")
        for i in range(n):  # ground floor bays
            x0, x1 = -w / 2 + .25 + (w - .5) * i / n, -w / 2 + .25 + (w - .5) * (i + 1) / n
            b.tube([(x0, -d / 2 - .08, 0), (x0, -d / 2 - .08, h1)], .09, "wood", 8)
            if shop and i == door:
                b.box(x0, -d / 2 - .03, .05, x1, -d / 2 + .02, h1 - .35, "paper" if lit else "wood_dark"); b.box(x0, -d / 2 - .16, .05, x0 + .34, -d / 2 - .10, h1 - .4, "wood_dark")
            elif shop and r.random() < .55:
                for k in range(4):
                    a = x0 + .09 + (x1 - x0 - .12) * k / 4; b.box(a, -d / 2 - .07 - .02 * (k % 2), .35, a + (x1 - x0) / 4 - .05, -d / 2 - .01, h1 - .35, "wood" if k % 2 else "wood_pale")
            else:
                lattice(b, x0 + .1, x1 - .05, .45, h1 - .35, -d / 2 - .06, lit and r.random() < .6, door=True)
        b.tube([(w / 2 - .25, -d / 2 - .08, 0), (w / 2 - .25, -d / 2 - .08, h1)], .09, "wood", 8)
        with b.at(0, -d / 2 + .02, h1 + .02):  # pent roof over the shop front
            roof_half(b, w - .3, 1.15, .52)
        b.box(-w / 2 + .15, -d / 2 - .06, h1 + .62, w / 2 - .15, -d / 2 + .02, H - .1, "wood")
        m = max(4, round(w / .8))
        for i in range(m):
            x0, x1 = -w / 2 + .2 + (w - .4) * i / m, -w / 2 + .2 + (w - .4) * (i + 1) / m; lattice(b, x0 + .03, x1 - .03, h1 + .85, H - .22, -d / 2 - .09, lit and r.random() < .55)
        for q in (-Q, Q):  # small windows in the side walls
            with b.at(rz=q): lattice(b, -.4, .4, h1 + .3, h1 + 1.2, -w / 2 - (.21 if gables[q > 0] else .06), lit)
        roof(b, w + (.1 if all(gables) else .7), d + 1.5, H - .05, rise, gable=0, lift=.05)
        for q, on in zip((-1, 1), gables):
            if on: stepped_gable(b, q * w / 2, d, H - .1, rise)
    return b.done()


def roof_half(b, w, d, rise, pitch=0.25):
    """Pent roof falling d metres towards -Y from the current origin."""
    n = max(3, round(w / pitch)); step = w / n; r = step * .3; section = ((-step / 2, 0), (-r, 0), (-r * .7, r * .8), (0, r * 1.1), (r * .7, r * .8), (r, 0), (step / 2, 0)); m = 4
    for i in range(n):
        c = -w / 2 + step * (i + .5); vs = [(c + dx, -d * k / m, rise * (1 - k / m) ** 1.2 + dz) for k in range(m, -1, -1) for dx, dz in section]
        b.add(vs, [(k * 7 + j, k * 7 + j + 1, k * 7 + j + 8, k * 7 + j + 7) for k in range(m) for j in range(6)], "tile", True)
    b.add([(-w / 2, -d, -.06), (w / 2, -d, -.06), (w / 2, 0, rise - .08), (-w / 2, 0, rise - .08)], [(0, 1, 2, 3), (3, 2, 1, 0)], "wood_dark"); b.beam((-w / 2, -d, -.05), (w / 2, -d, -.05), .06, .10, "wood")
    b.beam((-w / 2, 0, rise + .04), (w / 2, 0, rise + .04), .16, .16, "tile_ridge")
    for q in (-1, 1): b.beam((q * w / 2, -d, .06), (q * w / 2, 0, rise + .06), .12, .14, "tile_ridge")


def fallen_roof(x, y, z, rz=0.0, w=5.0, d=3.0, tilt=.35, roll=.06, seed=0):
    """Piece of a temple roof where it came down: barrel tiles in courses, many gone, rafters bare under the holes. Eaves point to -Y."""
    r = random.Random(seed + 41); b = Build("fallen_roof"); pitch, step = .27, .31; lacquer()
    with b.at(x, y, z, rz, 1, tilt, roll):
        for i in range(int(w / .52) + 1): px = -w / 2 + .52 * i; b.beam((px, .1, -.09), (px + r.uniform(-.06, .06), -d + r.uniform(-.40, .30), -.09), .09, .12, "wood_dark" if i % 3 else "wood")
        for yy in (-.05, -d * .52): b.beam((-w / 2 - .3, yy, -.20), (w / 2 + r.uniform(-.2, .3), yy, -.20), .18, .18, "lacquer")
        for i in range(int(w / pitch)):
            for j in range(int(d / step)):
                px, py = -w / 2 + pitch * (i + .5), -step * (j + .5); q = noise.noise(Vector((px * .55, py * .8, seed * 3.1))) + .35 * noise.noise(Vector((px * 2.3, py * 2.3, seed + 5)))
                if q > .16 or q - .5 * min(1, (w / 2 - abs(px)) / .8, (d + py) / .7) > -.22 and r.random() < .7: continue
                y0, y1, k = py + step / 2 + .03, py - step / 2 - .02, r.uniform(-.008, .012); b.add([(px - pitch / 2, y0, k), (px + pitch / 2, y0, k), (px + pitch / 2, y1, .02 + k), (px - pitch / 2, y1, .02 + k)], [(3, 2, 1, 0)], "tile"); cx = px + pitch / 2; arc = [(math.cos(t * math.pi / 6) * .078, math.sin(t * math.pi / 6) * .078) for t in range(7)]
                b.add([(cx + ax, y0, az + k) for ax, az in arc] + [(cx + ax * 1.08, y1, az * 1.08 + .022 + k) for ax, az in arc], [(t, t + 1, t + 8, t + 7) for t in range(6)], "tile", True); b.add([(cx + ax * 1.08, y1, az * 1.08 + .022 + k) for ax, az in arc], [tuple(range(7))], "tile")
        for i in range(int(w * .62 / .34)): px = -w / 2 + .34 * i; b.box(px, -.13, .04 + r.uniform(-.01, .02), px + .32, .13, .30 + r.uniform(-.02, .02), "tile")
    for _ in range(26):  # what slid off
        a, q = r.uniform(-w * .55, w * .55), r.uniform(d * .8, d * 1.35); px, py = x + a * math.cos(rz) + q * math.sin(rz), y + a * math.sin(rz) - q * math.cos(rz)
        with b.at(px, py, z - .30 + r.uniform(0, .05), r.uniform(0, 6.3), 1, r.uniform(-.3, .3), r.uniform(-.3, .3)): b.tube([(-.16, 0, .02), (.14, 0, .02)], .072, "tile", 8) if r.random() < .5 else b.box(-.16, -.13, 0, .16, .13, .025, "tile")
    return b.done()


def paifang(x, y, rz=0.0, w=4.4, h=3.9, z=0.0, lit=True):
    """Stone landing gate: two pillars with drum stones, beams, a name board and a small tiled roof."""
    b = Build("paifang")
    with b.at(x, y, z, rz):
        for q in (-1, 1):
            b.box(q * w / 2 - .19, -.19, 0, q * w / 2 + .19, .19, h, "stone_pale"); b.box(q * w / 2 - .34, -.62, 0, q * w / 2 + .34, .62, .42, "stone")
            for s in (-1, 1):
                with b.at(q * w / 2, s * .42, .66, 0, 1, 0, Q): b.lathe([(.30, -.12), (.33, 0), (.30, .12)], "stone", 14)
            if lit: lantern(b, q * (w / 2 - .62), -.10, h - .95, .20, .18)
        b.box(-w / 2 - .35, -.15, h - .55, w / 2 + .35, .15, h - .22, "stone_pale"); b.box(-w / 2, -.12, h - 1.25 + .35, w / 2, .12, h - .72, "stone"); b.box(-.75, -.17, h - .98, .75, .17, h - .30, "wood_dark"); b.box(-.66, -.19, h - .90, .66, -.16, h - .38, "gold")
        with b.at(0, 0, h - .05): roof(b, w + 1.5, 1.5, 0, .62, gable=0, lift=.10, pitch=.2)
        for q in (-1, 1): e = q * (w / 2 + .75); b.tube([(e - q * .75, 0, h + .74), (e - q * .28, 0, h + .78), (e + q * .06, 0, h + .92), (e + q * .24, 0, h + 1.18)], [.10, .095, .07, .03], "tile_ridge", 8)
    return b.done()


def walkway(points, width=1.7, z=0.05, rails=(), seed=0, bed=-2.4, tag="walkway", worn=0.06, posts=1.7, material="wood_pale", step=0.3):
    """Plank walk along a line: every board its own length, posts down into the water. rails: subset of (-1, 1). z may be a function of 0..1."""
    r = random.Random(seed + 19); line = smooth([(p[0], p[1], 0) for p in points], step); d, b = Build(tag + "_deck"), Build(tag); n = len(line); height = z if callable(z) else lambda t: z; last = None; run = 0.0
    for i, (x, y, _) in enumerate(line):
        a, c = line[max(0, i - 1)], line[min(n - 1, i + 1)]; ang = math.atan2(c[1] - a[1], c[0] - a[0]); zz = height(i / (n - 1))
        with d.at(x, y, zz, ang + r.uniform(-.03, .03)):
            e0, e1 = -width / 2 + r.uniform(-worn, worn) * 1.6, width / 2 + r.uniform(-worn, worn) * 1.6; d.box(-step / 2 + .012, e0, -.07, step / 2 - .008, e1, r.uniform(-.012, .012), material if r.random() < .8 else "wood_grey")
        run += math.dist(a[:2], (x, y)) if i else 0
        if i == 0 or i == n - 1 or run >= posts:
            run = 0; side = Vector((-math.sin(ang), math.cos(ang), 0)); now = []
            b.beam(Vector((x, y, zz - .14)) - side * width * .52, Vector((x, y, zz - .14)) + side * width * .52, .13, .13, "wood")
            for q in (-1, 1):
                p = Vector((x, y, 0)) + side * q * width * .5; up = .9 if q in rails else r.choice((.06, .12, .3)); b.tube([(p.x, p.y, bed), (p.x + r.uniform(-.04, .04), p.y, zz + up)], .075, "wood", 7); now.append(p + Vector((0, 0, zz)))
                if last and q in rails:
                    for k in (.42, .80): b.beam(last[(q + 1) // 2] + Vector((0, 0, k)), now[-1] + Vector((0, 0, k)), .06, .07, "wood")
            last = now
    under = Build(tag + "_floor"); vs = []  # unseen floor without gaps: the walk grid would read each gap between boards as a drop
    for i, (x, y, _) in enumerate(line):
        a, c = line[max(0, i - 1)], line[min(n - 1, i + 1)]; q = Vector((a[1] - c[1], c[0] - a[0])).normalized() * width * .48; zz = height(i / (n - 1)); vs += [(x - q.x, y - q.y, zz), (x + q.x, y + q.y, zz)]
    under.add(vs, [(2 * i, 2 * i + 2, 2 * i + 3, 2 * i + 1) for i in range(n - 1)], material); under.done(walk=True, block=False)["ghost"] = True
    d.done(walk=True, block=False); return b.done()


def plank_bridge(x, y, rz, span, width=1.8, z=0.05, rails=True, name="plank_bridge"):
    """The kit's bridge with an unseen floor: the gaps between its planks read as drops, and nobody could cross it."""
    c, s = math.cos(rz), math.sin(rz); under = Build("under_" + name); under.add([(x + c * a - s * e, y + s * a + c * e, z - .01) for a, e in ((-span / 2 - .25, -width / 2), (span / 2 + .25, -width / 2), (span / 2 + .25, width / 2), (-span / 2 - .25, width / 2))], [(0, 1, 2, 3)], "wood_pale")
    under.done(walk=True, block=False)["ghost"] = True; return kit.plank_bridge(x, y, rz, span, width, z, rails, name)


def ashore(points, low, *lands, lift=.07, step=.3):
    """Height for walkway(points, z=...): level over the water at low, and over the highest ground in reach where it comes ashore."""
    c = [p[:2] for p in smooth([(p[0], p[1], 0) for p in points], step)]; g = [max([low] + [h(x + dx, y + dy) + lift for h in lands for dx, dy in ((0, 0), (.6, 0), (-.6, 0), (0, .6), (0, -.6))]) for x, y in c]; n = len(g); g = [max(g[max(0, i - 2):i + 3]) for i in range(n)]; g = [sum(g[max(0, i - 3):i + 4]) / len(g[max(0, i - 3):i + 4]) for i in range(n)]; return lambda t: g[round(t * (n - 1))]


def bridge(x, y, rz, span, width=2.6, rise=1.7, z=0.0):
    """The kit's arch bridge with the deck a finger narrower than its walls, so the two never share a plane."""
    o = arch_bridge(x, y, rz, span, width, rise, z); deck = [d for d in bpy.data.objects if d.name.startswith("bridge_deck")][-1]
    turn = Matrix.Translation((x, y, 0)) @ Matrix.Rotation(rz, 4, "Z"); deck.data.transform(turn @ Matrix.Diagonal((1, .97, 1, 1)) @ turn.inverted()); return o


def boat_repair(x, y, z=0.0, rz=0.0, length=5.6):
    """Hull turned keel-up on trestles for caulking, with tar pot and planks."""
    b = Build("boat_repair"); t = Matrix.Translation((x, y, z)) @ Matrix.Rotation(rz, 4, "Z")
    b.stack.append(t @ Matrix.Translation((0, 0, 1.12)) @ Matrix.Rotation(math.pi, 4, "X")); hull(b, length, .82, .62, 18, "wood_grey", "wood"); b.stack.pop(); b.stack.append(t)
    for px in (-length * .27, length * .27):
        b.beam((px, -.95, .52), (px, .95, .52), .13, .12, "wood_pale")
        for q in (-1, 1): b.beam((px - .25, q * .8, 0), (px, q * .72, .5), .08, .08, "wood"); b.beam((px + .25, q * .8, 0), (px, q * .72, .5), .08, .08, "wood")
    for i in range(5): b.box(-1.4 + .06 * i, 1.7 + i * .17, 0, 1.3 + .1 * (i % 3), 1.85 + i * .17, .07 + .02 * (i % 2), "wood_pale")
    jar(b, -length * .5, -1.0, 0, .26, .42, False); b.beam((.3, -1.2, .02), (1.5, -1.5, .06), .08, .05, "wood"); b.stack.pop(); return b.done()


def fish_rack(x, y, z=0.0, rz=0.0, w=2.6):
    """Split fish drying on a pole frame."""
    b = Build("fish_rack")
    with b.at(x, y, z, rz):
        for px in (-w / 2, w / 2):
            for q in (-1, 1): b.tube([(px, q * .45, 0), (px, -q * .06, 1.75)], .035, "bamboo", 6)
        for hh, yy in ((1.6, 0), (1.05, -.2), (1.05, .2)):
            b.tube([(-w / 2 - .15, yy, hh), (w / 2 + .15, yy, hh)], .025, "bamboo", 6)
            for i in range(int(w / .24)):
                px = -w / 2 + .15 + i * .24; b.add([(px, yy, hh), (px - .07, yy - .02, hh - .16), (px - .02, yy, hh - .40), (px - .07, yy, hh - .50), (px + .07, yy, hh - .50), (px + .02, yy, hh - .40), (px + .07, yy + .02, hh - .16)], [(0, 1, 2, 5, 6), (2, 3, 4, 5)], "cloth_pale" if i % 3 else "petal_pale")
    return b.done()


def river_lantern(b, x, y, z, s=0.2, petal="petal", light=False, wick=True):
    """Lotus-shaped paper lantern on a wooden float; s is its radius."""
    with b.at(x, y, z, RNG.uniform(0, 6), s):
        b.lathe([(.95, -.12), (1.0, 0), (.95, .06)], "wood_pale", 10)
        for ring, (n, tilt, L) in enumerate(((8, .55, .95), (8, 1.5, .85))):
            for k in range(n):
                a = (k + ring * .5) * math.tau / n; c, sn = math.cos(a), math.sin(a); p = Vector((c * .5, sn * .5, .05)); d = Vector((c, sn, tilt)).normalized(); side = Vector((-sn, c, 0)) * .30
                vs = [p - side * .7, p + side * .7, p + d * L * .6 + side, p + d * L, p + d * L * .6 - side]; b.add(vs, [(0, 1, 2, 3, 4), (4, 3, 2, 1, 0)], petal if ring == 0 else "petal_pale")
        if wick: b.lathe([(.30, .05), (.34, .5), (.16, .95)], "wick", 8)
        if light: lamp(b, 0, 0, .6)


def lantern_drift(points, z, gap=1.0, s=0.2, spread=0.35, seed=0, every=3):
    """A trail of floating lanterns; every nth one lights its surroundings."""
    r = random.Random(seed + 9); b = Build("river_lanterns")
    for i, (x, y) in enumerate(along(points, gap)):
        river_lantern(b, x + r.uniform(-spread, spread), y + r.uniform(-spread, spread), z, s * r.uniform(.8, 1.15), "petal" if r.random() < .6 else "petal_pale", i % every == 0)
    return b.done(block=False)


def lantern_stand(x, y, z=0.0, h=1.0, s=0.42, rz=0.0, lit=True, lean=0.0):
    """A large lotus lantern on a carved post with a plank tray: the ones the party can turn."""
    b = Build("lantern_stand")
    with b.at(x, y, z, rz):
        for i in range(9):  # worn stones laid round the foot
            a0, a1 = i * math.tau / 9 + .03, (i + 1) * math.tau / 9 - .03; r1 = .88 + .05 * (i * 7 % 3); b.prism([(math.cos(a) * d, math.sin(a) * d) for d, line in ((r1, (a0, (a0 + a1) / 2, a1)), (.36, (a1, a0))) for a in line], -.12, .05 + .012 * (i * 5 % 4), "stone_pale" if i % 4 else "stone")
        b.lathe([(.34, -.02), (.34, .18), (.20, .27)], "stone", 8); b.tube([(0, 0, .1), (0, 0, h - .06)], [.12, .10], "wood", 8); b.lathe([(.50, h - .08), (.56, h - .02), (.56, h + .03)], "wood_red", 12)
        for k in range(4):
            a = k * Q + .78; b.beam((math.cos(a) * .10, math.sin(a) * .10, h - .45), (math.cos(a) * .46, math.sin(a) * .46, h - .07), .05, .06, "wood")
        river_lantern(b, 0, 0, h + .08, s, "petal_pale", light=lit, wick=False)
        q = Vector((-R2, -R2, 0)) * lean; b.stack.append(Matrix.Translation(b.stack[-1].to_translation())); [burning("flame" + part) for part in ("_root", "_body", "_tip")]  # flame; lean > 0 blows upstream, to the left
        for tall, wide, dx, dy in ((1.05, .150, 0, 0), (.62, .105, .10, -.10), (.55, .095, -.10, .06)):
            line = [(dx + q.x * (k / 9) ** 1.7, dy + q.y * (k / 9) ** 1.7, h + .30 + tall * (k / 9) * (1 - .22 * abs(lean) * k / 9)) for k in range(10)]; fat = [wide * f for f in (.70, .98, 1.0, .90, .74, .57, .41, .26, .13, .015)]; [b.tube(line[lo:hi + 1], fat[lo:hi + 1], "flame" + part, 10) for lo, hi, part in ((0, 3, "_root"), (3, 6, "_body"), (6, 9, "_tip"))]
        glow(*(b.stack[-1] @ Vector((0, 0, h + .75))), (1.0, .50, .18), 14, .12); b.stack.pop()
        for k in range(3): b.leaf((math.cos(k * 2.1 + 1) * .5, math.sin(k * 2.1 + 1) * .5, h), (.05, .05, -1), .55, .09, "cloth_red", 0)
    return b.done()


def moor(x, y, z=0.0, h=1.0, r=0.10, bed=-2.4):
    b = Build("mooring"); b.tube([(x, y, bed), (x, y, z + h)], [r, r * .92], "wood", 8)
    for k in range(3): b.tube([(x + math.cos(a) * r * 1.25, y + math.sin(a) * r * 1.25, z + h - .28 + k * .05) for a in (j * math.tau / 10 for j in range(11))], .028, "rope", 5, False)
    return b.done()


def rope(points, r=0.025, sag=0.3, material="rope", name="rope"):
    """Slack line through the points."""
    b = Build(name)
    for p, q in zip(points, points[1:]):
        p, q = Vector(p), Vector(q); b.tube([p.lerp(q, t / 8) - Vector((0, 0, sag * 4 * (t / 8) * (1 - t / 8))) for t in range(9)], r, material, 5, False)
    return b.done(block=False)


def cargo_boat(x, y, z, rz=0.0, length=10.5, sail=True, name="boat"):
    """River freighter: broad hull with thwarts and planking, mat cabin, folded sail on a short mast, cargo."""
    b = Build(name)
    with b.at(x, y, z, rz):
        hull(b, length, 1.35, .85); m = 14
        b.box(-length * .36, -1.05, .42, length * .36, 1.05, .48, "wood_pale.plank")
        for t0, t1 in ((-.30, -.17), (-.19, -.05), (-.07, .08)):
            arc = [(math.cos(math.pi * j / m) * 1.12, .5 + math.sin(math.pi * j / m) * 1.45) for j in range(m + 1)]; vs = [(length * t, yy, zz) for t in (t0, t1) for yy, zz in arc]; fs = [(j, j + 1, m + 2 + j, m + 1 + j) for j in range(m)]
            b.add(vs, fs + [f[::-1] for f in fs], "straw", True)
            for t in (t0, t1): b.tube([(length * t, yy * 1.01, zz) for yy, zz in arc], .035, "bamboo", 5)
        if sail:
            b.tube([(length * .16, 0, .3), (length * .16, 0, 5.6)], [.12, .07], "wood", 8)
            for k in range(7): b.tube([(length * .16 - 1.5, .10, 1.55 + .16 * k), (length * .16 + 2.1, .10, 1.75 + .16 * k)], .035, "bamboo", 5); b.beam((length * .16 - 1.5, .1, 1.62 + .16 * k), (length * .16 + 2.1, .1, 1.82 + .16 * k), .16, .11, "cloth_pale")
        for i, (cx, cy) in enumerate(((.21, -.55), (.21, .35), (.28, -.1))): crate(b, length * cx, cy, .48, .62, .2 * i)
        for i in range(3): jar(b, length * .33 + .1 * i, -.5 + i * .5, .48, .24, .55)
        lantern(b, -length * .32, 0, 1.75, .16, .1); b.tube([(-length * .38, .4, 1.0), (-length * .60, 1.1, -.3)], .05, "wood_pale", 6)
    return b.done()


def hull(b, length, half, deep, n=22, outside="wood_dark", inside="wood", t0=0.0, t1=1.0, ribs=False, torn=0.0):
    """Clinker hull shell between t0 and t1 of its length, open on top."""
    prof = lambda t: half * max(.10, math.sin(math.pi * t) ** .45); sheer = lambda t: deep * (.62 + .75 * abs(2 * t - 1) ** 2.6); keel = lambda t: -.35 + .75 * abs(2 * t - 1) ** 3.5
    ks = ((1, 1), (.93, .55), (.74, .16), (0, 0), (-.74, .16), (-.93, .55), (-1, 1)); at = lambda t: [(-length / 2 + length * t, k * prof(t), keel(t) + (sheer(t) - keel(t)) * e) for k, e in ks]
    ts = [t0 + (t1 - t0) * i / n for i in range(n + 1)]; q = len(ks); vs = [p for t in ts for p in at(t)]; ends = [(i, n) for i in range(q)] if t1 < 1 else [(i, 0) for i in range(q)] if t0 > 0 else []
    for i, row in ends: x_, y_, z_ = vs[row * q + i]; vs[row * q + i] = (x_ + (1 if row else -1) * torn * (-1) ** i * (.5 + .5 * ((i * 7) % 3)), y_, z_)
    fs = [(i * q + k, i * q + k + 1, (i + 1) * q + k + 1, (i + 1) * q + k) for i in range(n) for k in range(q - 1)]
    b.add(vs, fs, outside, True); b.add([(x, y * .97, zz + .02) for x, y, zz in vs], [f[::-1] for f in fs], inside, True)
    for e in (0, 6): b.tube([at(t)[e] for t in ts], .07, inside, 6)
    for e in (1, 5): b.tube([at(t)[e] for t in ts], .035, inside, 5)
    if ribs:
        for i in range(1, n, 2): b.tube([Vector(p) * .985 + Vector((0, 0, .03)) for p in at(ts[i])], .06, inside, 5)


def nets(x, y, z=0.0, rz=0.0, w=3.0, h=1.9):
    """Fishing nets hung to dry on poles, with floats along the edge."""
    b = Build("cloth_net")
    with b.at(x, y, z, rz):
        for px in (-w / 2, w / 2): b.tube([(px, 0, 0), (px, 0, h + .15)], .045, "bamboo", 6)
        b.tube([(-w / 2 - .2, 0, h), (w / 2 + .2, 0, h)], .03, "bamboo", 6); n, m = 20, 10
        p = lambda i, j: (-w / 2 + w * i / n, .30 * math.sin(j / m * 2.4) * (1 + .3 * math.sin(i * .9)), h - (h - .25) * j / m * (1 - .16 * abs(math.sin(i / n * math.pi * 2.5))))
        for i in range(n + 1): b.tube([p(i, j) for j in range(m + 1)], .008, "rope", 3, False)
        for j in range(m + 1): b.tube([p(i, j) for i in range(n + 1)], .008, "rope", 3, False)
        for i in range(0, n + 1, 2):
            with b.at(*p(i, m)): b.blob(.05, "wood_pale", 1, .1, 1)
    return b.done()


def shed(name, x, y, w, d, rz=0.0, z=0.0, h=2.3, rise=1.3, back=True, lamps=True):
    """Open timber shed under a straw roof: posts, a low back wall of boards, a bench."""
    b = Build(name)
    with b.at(x, y, z, rz):
        for px in (-w / 2, 0, w / 2) if w > 3.6 else (-w / 2, w / 2):
            for py in (-d / 2, d / 2): b.tube([(px, py, -.3), (px, py, h + .05)], .085, "wood", 8)
        for py in (-d / 2, d / 2): b.beam((-w / 2 - .2, py, h), (w / 2 + .2, py, h), .11, .14, "wood")
        for px in (-w / 2, w / 2): b.beam((px, -d / 2 - .2, h - .02), (px, d / 2 + .2, h - .02), .11, .14, "wood")
        if back:
            for i in range(int(w / .22)): b.box(-w / 2 + i * .22 + .01, d / 2 - .03, .05, -w / 2 + i * .22 + .21, d / 2 + .02, h - .35 + .06 * math.sin(i * 2.1), "wood_grey" if i % 3 else "wood")
        b.box(-w / 2 + .3, d / 2 - .65, .40, w / 2 - .3, d / 2 - .2, .46, "wood_pale")
        for px in (-w / 2 + .4, w / 2 - .4): b.box(px - .04, d / 2 - .6, 0, px + .04, d / 2 - .25, .40, "wood")
        thatch(b, w + 1.3, d + 1.3, h + .05, rise)
        if lamps: lantern(b, w / 2 - .35, -d / 2 - .25, h - .35, .16, .22)
    return b.done()


def tower(x, y, z=0.0, h=4.2):
    """Stone lamp tower that guides boats: stepped base, fluted shaft, lit chamber, tiled cap."""
    b = Build("tower")
    with b.at(x, y, z):
        b.lathe([(1.25, -.6), (1.25, .30)], "stone.block", 6); b.lathe([(.95, .30), (.95, .60), (.62, .72)], "stone", 6); b.lathe([(.46, .7), (.36, 1.4), (.36, h - 1.3), (.62, h - 1.1), (.70, h - .95)], "stone_pale", 6)
        b.lathe([(.44, h - .95), (.44, h - .25)], "paper", 6)
        for k in range(6): a = k * math.tau / 6; b.tube([(math.cos(a) * .50, math.sin(a) * .50, h - .97), (math.cos(a) * .50, math.sin(a) * .50, h - .2)], .06, "stone", 6)
        b.lathe([(1.0, h - .28), (.92, h - .16), (.45, h + .18), (.14, h + .42), (.10, h + .50), (.17, h + .64), (.02, h + .86)], "tile_ridge", 6); lamp(b, 0, 0, h - .6)
    return b.done()


def parasol(x, y, z=0.0, cloth="cloth_red", r=0.62):
    """Oil-paper umbrella left leaning open on the ground."""
    b = Build("parasol")
    with b.at(x, y, z + .42, .6, 1, 1.05):
        n = 16; rim = [(r * math.cos(k * math.tau / n), r * math.sin(k * math.tau / n), 0) for k in range(n)]; fs = [(k, (k + 1) % n, n) for k in range(n)]; b.add(rim + [(0, 0, .26)], fs + [f[::-1] for f in fs], cloth)
        for k in range(n): b.tube([(0, 0, .27), (*rim[k][:2], .01)], .010, "wood_pale", 4)
        b.tube([(0, 0, .34), (0, 0, -.62)], .018, "bamboo", 6)
    return b.done(block=False)


def stilt_hut(x, y, z=0.0, rz=0.0, w=4.2, d=3.2, deck=0.35, lit=True):
    """Fisher's hut over the water on posts, with a small stage in front."""
    b = Build("stilt_hut")
    with b.at(x, y, z, rz):
        for i in range(int((w + 1.6) / .24)): px = -w / 2 - .8 + i * .24; b.box(px + .01, -d / 2 - 1.7, deck - .08, px + .23, d / 2 + .3, deck, "wood_pale" if i % 3 else "wood_grey")
        for px in (-w / 2 - .6, 0, w / 2 + .6):
            for py in (-d / 2 - 1.5, -d / 2, d / 2 + .1): b.tube([(px, py, -2.6), (px, py, deck + (.7 if py < -d / 2 - 1 else 0))], .085, "wood", 7)
        b.beam((-w / 2 - .6, -d / 2 - 1.5, deck + .62), (0, -d / 2 - 1.5, deck + .62), .06, .07, "wood")
    b.done(); hut("hut", x, y, w, d, rz, 2.0, 1.4, z + deck, lit, "wood_grey", .5)


def wreck(x, y, z, rz=0.0, length=9.0, half=1.35, roll=0.45, pitch=0.12, t0=0.0, t1=1.0, cabin=True, name="wreck"):
    """Freighter lying on its side, part under water, planking gone in places so the ribs show."""
    b = Build(name); b.stack.append(Matrix.Translation((x, y, z)) @ Matrix.Rotation(rz, 4, "Z") @ Matrix.Rotation(pitch, 4, "Y") @ Matrix.Rotation(roll, 4, "X"))
    hull(b, length, half, 1.05, 24, "wood_wet", "wood", t0, t1, ribs=True, torn=.55); r = random.Random(int(x * 7 + y * 3))
    for i in range(int((t1 - t0) * length / .42) - (t1 < 1)):
        px = -length / 2 + length * t0 + .3 + i * .42; wd = half * max(.1, math.sin(math.pi * min(1, max(0, (px + length / 2) / length))) ** .45) * .9
        if r.random() < .62: b.box(px, -wd, .38, px + .34, wd * r.uniform(-.1, 1), .43, "wood_grey" if i % 2 else "wood_pale")
    if cabin:
        for k in range(6): px = -length * .22 + k * .55; b.tube([(px, math.cos(math.pi * j / 10) * half * .82, .5 + math.sin(math.pi * j / 10) * 1.35) for j in range(11 if k != 4 else 6)], .05, "bamboo", 6)
        m = 10; arc = [(math.cos(math.pi * j / m) * half * .84, .5 + math.sin(math.pi * j / m) * 1.38) for j in range(m - 2)]; vs = [(px, yy, zz) for px in (-length * .22, -length * .22 + 1.5) for yy, zz in arc]
        b.add(vs, [f for j in range(m - 3) for f in ((j, j + 1, m - 1 + j, m - 2 + j), (m - 2 + j, m - 1 + j, j + 1, j))], "straw", True)
    if t0 < .45 and t1 > .6: b.tube([(length * .12, 0, 0), (length * .12, .1, 2.6)], [.15, .12], "wood", 8); b.tube([(length * .12, .1, 2.6), (length * .12 + .9, -1.5, 1.2), (length * .12 + 1.8, -3.0, .2)], [.12, .10, .06], "wood", 8)
    b.stack.pop(); return b.done()


def qin(x, y, z=0.0, rz=0.0):
    """Seven-string zither, long, narrow and dark, on two low stands; straw mat, cushion, small incense bowl."""
    b = Build("qin")
    with b.at(x, y, z, rz):
        b.box(-1.05, -.34, -.02, 1.05, 1.16, .035, "straw")
        for px in (-.52, .52): b.box(px - .045, -.20, 0, px + .045, .20, .30, "wood_pale")
        b.prism([(-.86, -.13), (-.36, -.14), (-.28, -.11), (.46, -.17), (.62, -.13), (.70, -.17), (.86, -.14), (.86, .14), (.70, .17), (.62, .13), (.46, .17), (-.28, .11), (-.36, .14), (-.86, .13)], .30, .39, "bark", "wood_dark")
        for k in range(5): b.tube([(-.80, -.08 + k * .04, .402), (.76, -.08 + k * .04, .402)], .008, "linen", 4, False)
        b.box(.72, -.14, .39, .76, .14, .425, "wood_pale")
        with b.at(.05, .70, .03): b.lathe([(.32, 0), (.36, .05), (.34, .14), (.05, .16)], "cloth_grey", 16)
        with b.at(1.34, .10, 0): b.lathe([(.12, 0), (.20, .12), (.15, .20)], "bronze", 12); [b.tube([(.03 * k, 0, .18), (.04 * k, 0, .52)], .010, "cloth_red", 4) for k in (-1, 0, 1)]
    return b.done()


def prayer_bank(points, h, seed=0, tall=0.55, petal="petal", every=3):
    """Lanterns on sticks and in the mud where people pray to the river."""
    r = random.Random(seed + 23); b = Build("prayer_lanterns")
    for i, (x, y) in enumerate(points):
        z, up = h(x, y), r.choice((0.04, 0.04, tall * .7, tall, tall * 1.3))
        if up > .1: b.tube([(x, y, z - .1), (x + r.uniform(-.05, .05), y, z + up)], .022, "bamboo", 5)
        river_lantern(b, x, y, z + up + .03, r.uniform(.15, .22), petal if r.random() < .55 else "petal_pale", i % every == 0)
    return b.done(block=False)


def goods_boat(x, y, z, rz=0.0):
    """The peddler's floating shop: open boat, awning on poles, jars, cloth and baskets on show."""
    b = Build("goods_boat")
    with b.at(x, y, z, rz):
        hull(b, 7.6, 1.15, .72); b.box(-2.7, -.9, .34, 2.7, .9, .40, "wood_pale.plank"); b.box(-1.9, -1.0, .40, 1.9, -.45, .86, "wood_pale.plank"); b.box(-2.0, -1.05, .86, 2.0, -.40, .92, "wood")
        for px in (-2.0, 2.0):
            for py in (-.95, .85): b.tube([(px, py, .3), (px, py, 2.35 + .25 * (py > 0))], .05, "bamboo", 6)
        n, m = 14, 5; vs = [(-2.3 + 4.6 * i / n, -1.35 + 2.6 * j / m, 2.30 + .32 * j / m - .16 * math.sin(math.pi * i / n) + .03 * math.sin(i * 1.7)) for j in range(m + 1) for i in range(n + 1)]
        fs = [(j * (n + 1) + i, j * (n + 1) + i + 1, (j + 1) * (n + 1) + i + 1, (j + 1) * (n + 1) + i) for j in range(m) for i in range(n)]; [b.add(vs, [g for f in fs[k::n] for g in (f, f[::-1])], "linen" if k % 5 == 2 else "cloth_grey", True) for k in range(n)]
        for i in range(9):
            with b.at(-1.7 + i * .42, -.72, .92): b.lathe([(.10, 0), (.17, .06), (.18, .11)], "straw", 10); b.blob(.13, ("linen", "leaf_pale", "sacking", "clay")[i % 4], .6, .2, 1)
        for i in range(4): jar(b, 2.45 + .1 * (i % 2), -.55 + .36 * i, .4, .17, .42, False)
        for i in range(3): crate(b, -2.5 + .1 * i, -.5 + .55 * i, .4, .5, .2 * i)
        for px in (-1.8, 1.8):
            with b.at(px, -1.15, 1.85): b.lathe([(.07, -.18), (.15, -.11), (.165, 0), (.15, .11), (.07, .18)], "boat_lantern", 12); b.tube([(0, 0, .18), (0, 0, .42)], .012, "iron", 4)
        b.tube([(3.2, .5, .8), (5.0, 1.1, -.2)], .04, "wood_pale", 6)
    return b.done()


def spring_pool(x, y, z=0.0, r=1.15):
    """Clear water welling up among mossy stones."""
    b = Build("water_spring"); n = 24
    with b.at(x, y, z): b.add([(r * math.cos(k * math.tau / n), r * math.sin(k * math.tau / n), .17) for k in range(n)], [tuple(range(n))], "spring")
    b.done(block=False); b = Build("spring_stones"); q = random.Random(int(x * 5 + y))
    for k in range(17):
        a = k * math.tau / 17; s = q.uniform(.24, .44)
        with b.at(x + math.cos(a) * (r + .14), y + math.sin(a) * (r + .14), z + .05, q.uniform(0, 6)): boulder(b, s, ("stone", "stone_pale", "stone", "stone_moss")[k % 4], .66, k + 20, 4, .5)
    u = Vector((-R2, R2, 0))
    for k, (o, up, s) in enumerate(((0, .45, .85), (.75, .3, .6), (-.8, .25, .65))):
        with b.at(x + u.x * (r + .55) + o * R2, y + u.y * (r + .55) + o * R2, z + up, k): boulder(b, s * 1.05, "stone", 1.0, k + 3, 5, .55, .2)
    at = lambda u_, w_, h: (x + (u_ - w_) * R2, y + (u_ + w_) * R2, z + h); pipe = [Vector(at(-1.15, 1.15, 1.04)), Vector(at(-.26, .42, .82))]
    b.tube([tuple(p) for p in pipe], .075, "bamboo", 10); [b.tube([tuple(pipe[0].lerp(pipe[1], k - .02)), tuple(pipe[0].lerp(pipe[1], k + .02))], .092, "bamboo", 10) for k in (.2, .58, .97)]; b.tube([at(-.74, .82, -.05), at(-.70, .80, .90)], .035, "wood", 6); b.beam(at(-.86, .84, .82), at(-.54, .74, .90), .05, .05, "wood")
    b.tube([at(-.28, .43, .82), at(-.17, .34, .79), at(-.09, .27, .62), at(-.05, .23, .40), at(-.04, .22, .17)], [.034, .036, .042, .055, .075], "splash", 8)
    for k in range(11):  # drops
        a = k * 2.4; r_ = .08 + .013 * k
        with b.at(*at(-.04 + math.cos(a) * r_, .22 + math.sin(a) * r_, .19 + .012 * (k * 3 % 5))): b.blob(.026, "splash", .9, .1, 1, k)
    for r_ in (.30, .46, .64): b.tube([at(-.04 + math.cos(a * math.tau / 28) * r_, .22 + math.sin(a * math.tau / 28) * r_, .176) for a in range(29)], .010, "splash", 4)
    return crisp(b.done())


def wayside_shrine(x, y, z=0.0, rz=0.0):
    """Knee-high stone house of the river god: slab walls, slab roof, incense and two small cups."""
    b = Build("shrine")
    with b.at(x, y, z, rz):
        b.box(-.75, -.75, -.2, .75, .6, .22, "stone.block"); b.box(-.52, -.30, .22, .52, .45, 1.02, "stone_pale"); b.box(-.30, -.33, .30, .30, -.28, .86, "wood_dark"); b.box(-.10, -.36, .32, .10, -.30, .66, "wood_red")
        for q in (-1, 1): b.add([(q * .82, -.62, .92), (q * .82, .66, .92), (0, .66, 1.42), (0, -.62, 1.42), (q * .82, -.62, 1.03), (q * .82, .66, 1.03), (0, .66, 1.54), (0, -.62, 1.54)], [(0, 1, 2, 3), (4, 5, 6, 7), (0, 1, 5, 4), (0, 3, 7, 4), (1, 2, 6, 5)], "stone")
        b.box(-.09, -.66, 1.46, .09, .70, 1.62, "stone_pale")
        with b.at(0, -.55, .22): b.lathe([(.10, 0), (.15, .10), (.13, .16)], "iron", 10); b.tube([(0, 0, .1), (.02, 0, .40)], .012, "cloth_red", 4); b.tube([(.04, 0, .1), (.07, .02, .36)], .012, "cloth_red", 4)
        for q in (-.4, .4):
            with b.at(q, -.55, .22): b.lathe([(.05, 0), (.08, .07)], "stone_pale", 10)
        lamp(b, 0, -.5, .5)
    return b.done()


def funnel(dx, dy, R, depth):
    """Height of the maelstrom's surface at an offset from its middle: level far out, a hole within, five low ridges winding down."""
    r = math.hypot(dx, dy); return .16 * min(1, r / 2) * max(0, 1 - r / (R * 1.5)) * math.sin(5 * (math.atan2(dy, dx) + 3.2 * math.log(r + .6))) - depth * math.exp(-((r / (R * .50)) ** 1.35))


def maelstrom(x, y, z, R, depth, size=95):
    """The whole river with a hole of radius R in it."""
    b = Build("water"); n, rings = 120, [.25] + [R * 1.5 * (k / 46) for k in range(1, 47)] + [R * 2, R * 3, size]; vs = []
    for r in rings:
        for k in range(n): a = k * math.tau / n; dx, dy = r * math.cos(a), r * math.sin(a); vs.append((x + dx, y + dy, z + funnel(dx, dy, R, depth)))
    b.add(vs, [(i * n + k, (i + 1) * n + k, (i + 1) * n + (k + 1) % n, i * n + (k + 1) % n) for i in range(len(rings) - 1) for k in range(n)] + [tuple(range(n))], "water", True); return b.done(block=False)


def boulder(b, r, material="rock_wet", squash=1.0, seed=0, detail=4, rough=0.5, strata=0.0, tall=1.0):
    """Rock split along flat faces: the common part of random half-spaces, with beds and chips cut in."""
    import bmesh
    q = random.Random(seed * 13 + 7); bm = bmesh.new(); bmesh.ops.create_icosphere(bm, subdivisions=detail, radius=1); off = Vector((seed * 7.31, seed * 3.17, seed * 1.9)); vs = []; planes = [(Vector((0, 0, 1)), q.uniform(.72, .9))]
    for i in range(15): a, t = i * 2.4 + q.uniform(-.4, .4), q.uniform(-.35, .75); planes.append((Vector((math.cos(a), math.sin(a), t)).normalized(), q.uniform(.98 - rough * .55, 1.0)))
    q0, q1 = q.uniform(-.35, .35), q.uniform(-.35, .35)
    for v in bm.verts:
        c = v.co; k = min([1.25] + [d / c.dot(n) for n, d in planes if c.dot(n) > .05]); p = c * k * (1 + rough * .10 * noise.noise(c * 2.6 + off) + rough * .07 * noise.noise(c * 6.5 + off))
        if strata: t = (p.z + p.x * q0 + p.y * q1) * (2.2 + seed % 3 * .7) + noise.noise(c * 1.7 + off) * 1.1; cut = 1 - strata * .42 * max(0, 1 - (t % 1) / .30) * max(0, min(1, .5 + 2 * noise.noise(c * 1.2 - off))); p = Vector((p.x * cut, p.y * cut, p.z))
        vs.append((p.x * r, p.y * r, p.z * r * squash))
    b.add(vs, [[v.index for v in f.verts] for f in bm.faces], material, True); bm.free()


def crag(items, name="crag", material="rock_wet", cap=None, seed=0):
    """Rock mass from boulders. items: (x, y, z of the foot, radius, height)."""
    b = Build(name); q = random.Random(seed + 77); more = []
    for x, y, z, r, hh in items:  # lower shoulders tie tall rocks together
        if hh > 3.4:
            for _ in range(3): a = q.uniform(0, 6.3); k = q.uniform(.45, .75); more.append((x + math.cos(a) * r * .85, y + math.sin(a) * r * .85, z, r * k, hh * k * q.uniform(.7, 1.15)))
    for i, (x, y, z, r, hh) in enumerate([*items, *more]):
        with b.at(x, y, z + hh * .42, i * 1.9 + seed): boulder(b, r, material if i % 4 else sister(material), hh / r * .60, seed + i, 5 if r > .9 else 4 if r > .4 else 3, .6, .22)
    o = crisp(b.done())
    if cap:  # grass and creepers only where the tops are level enough
        q = random.Random(seed + 2); g = Build("grass"); me = o.data
        for f in me.polygons:
            if f.normal.z > .62 and f.center.z > 1.0 and noise.noise(f.center * .8) > -.15:
                for _ in range(max(1, int(f.area * 16))): v = [me.vertices[k].co for k in f.vertices[:3]]; s, t = sorted((q.random(), q.random())); p = v[0] * s + v[1] * (t - s) + v[2] * (1 - t); a = q.uniform(0, 6.3); g.leaf(p, (math.cos(a) * .8, math.sin(a) * .8, .8), q.uniform(.18, .42), .06, cap if q.random() < .7 else "leaf_pale", .5)
        g.done(block=False)
    return o


def chain(points, r=0.16, thick=0.045, name="chain", sag=0.0, material="iron"):
    """Anchor chain along a line; r is half a link's length."""
    path = []
    for p, q in zip(points, points[1:]):
        p, q = Vector(p), Vector(q); n = max(2, int((q - p).length / .3)); path += [p.lerp(q, t / n) - Vector((0, 0, sag * 4 * (t / n) * (1 - t / n))) for t in range(n)]
    path.append(Vector(points[-1])); b = Build(name); gap = r * 1.45; left = 0.0; k = 0
    for p, q in zip(path, path[1:]):
        L = (q - p).length; d = (q - p).normalized(); side = d.cross(Vector((0, 0, 1))); side = side.normalized() if side.length > .01 else Vector((1, 0, 0)); up = side.cross(d)
        while left < L:
            c = p + d * left; w = (side + up * .25 if k % 2 else up + side * .25).normalized(); b.tube([c + d * r * math.cos(a) + w * r * .62 * math.sin(a) for a in (j * math.tau / 12 for j in range(13))], thick, material, 6, False); left += gap; k += 1
        left -= L
    return b.done(block=False)


def cutting(bumps, line, half, most):
    """bumps for island(), held down to most within half of a line: the bed for stones that are laid there."""
    pts = along([p[:2] for p in smooth([(*q[:2], 0) for q in line], .4)], .4); return lambda x, y: min(bumps(x, y), most + 1.5 * max(0, min(math.dist((x, y), p) for p in pts) - half))


def slabs(line, z, seed=0, width=1.5, gap=.10, size=1.15, material="slab_rock", sink=.05):
    """Causeway of rough quarried blocks with chipped, worn edges, each settled its own way; walkable through and through."""
    if material == "slab_rock": rock_skin(material, (.265, .270, .255), z - .62, .7)
    r = random.Random(seed + 3); pts = along([p[:2] for p in smooth([(*q[:2], 0) for q in line], .3)], size); b = Build("causeway")
    for i, (x, y) in enumerate(pts):
        q = pts[min(i + 1, len(pts) - 1)]; o = pts[max(i - 1, 0)]; a = math.atan2(q[1] - o[1], q[0] - o[0]); half, wide = (size - gap) / 2, [width / 2 * r.uniform(.84, 1.12) for _ in range(4)]; ring = []
        corners = [(-half, -wide[0]), (half, -wide[1]), (half, wide[2]), (-half, wide[3])]
        for k, (cx, cy) in enumerate(corners):  # a chip off every corner, edges that wander
            (px, py), (nx, ny) = corners[k - 1], corners[(k + 1) % 4]; c = r.uniform(.05, .12) if r.random() < .65 else r.uniform(.18, .36); L0, L1 = math.hypot(px - cx, py - cy), math.hypot(nx - cx, ny - cy)
            ring += [(cx + (px - cx) * c / L0, cy + (py - cy) * c / L0), (cx + (nx - cx) * c / L1, cy + (ny - cy) * c / L1)]
            for t in (.36, .68): ring.append((cx + (nx - cx) * t + r.uniform(-.045, .045), cy + (ny - cy) * t + r.uniform(-.045, .045)))
        n = len(ring)
        with b.at(x, y, z - r.uniform(0, sink), a + r.uniform(-.09, .09), 1, r.uniform(-.03, .03), r.uniform(-.03, .03)):
            b.add([(px * k, py * k, up) for k, up in ((1.05, -1.7), (1.02, -.5), (1.0, -.06), (.985, -.015)) for px, py in ring] + [(px - .05 * (1 if px > 0 else -1), py - .05 * (1 if py > 0 else -1), 0) for px, py in ring], [(e * n + k, e * n + (k + 1) % n, e * n + n + (k + 1) % n, e * n + n + k) for e in range(4) for k in range(n)] + [tuple(range(4 * n, 5 * n))], material if r.random() < .7 else sister(material))
    crisp(b.done(walk=True, block=False), 24); f = Build("causeway_floor"); vs = []
    for i, (x, y) in enumerate(pts):
        q, o = pts[min(i + 1, len(pts) - 1)], pts[max(i - 1, 0)]; d = Vector((o[1] - q[1], q[0] - o[0])).normalized() * width * .42; vs += [(x - d.x, y - d.y, z - .03), (x + d.x, y + d.y, z - .03)]
    f.add(vs, [(2 * i, 2 * i + 2, 2 * i + 3, 2 * i + 1) for i in range(len(pts) - 1)], "stone"); f.done(walk=True, block=False)["ghost"] = True


def charm_ring(x, y, h, r=1.6, n=6, seed=0):
    """Stakes roped together and hung with plain slips of yellow paper."""
    q = random.Random(seed + 8); b = Build("cloth_charms"); tops = []
    for k in range(n):
        a = k * math.tau / n + .3; px, py = x + math.cos(a) * r, y + math.sin(a) * r; z = h(px, py); hh = q.uniform(1.25, 1.6); lean = Vector((q.uniform(-.12, .12), q.uniform(-.12, .12), hh)); b.tube([(px, py, z - .4), Vector((px, py, z)) + lean], .06, "wood", 7); tops.append(Vector((px, py, z)) + lean * .94)
    for k in range(n - 1):
        p, e = tops[k], tops[k + 1]; line = [p.lerp(e, t / 8) - Vector((0, 0, .7 * (t / 8) * (1 - t / 8))) for t in range(9)]; b.tube(line, .022, "rope", 5, False)
        for t in (2, 4, 6):
            c, d = line[t], (e - p).normalized() * .085; fall = Vector((q.uniform(-.10, .10), q.uniform(-.10, .10), -q.uniform(.30, .62))); b.add([c - d, c + d, c + d * .9 + fall * .5 + d, c - d * .9 + fall * .5 + d, c + d * .7 + fall, c - d * .7 + fall], [(0, 1, 2, 3), (3, 2, 1, 0), (3, 2, 4, 5), (5, 4, 2, 3)], "talisman")
    return b.done()


def drift(points, z, seed=0, kinds=("plank", "jar", "basket", "crate"), flow=None):
    """Wreckage afloat. z: the water's level, or a function of x, y where it is not flat; flow: angle of the current at x, y, planks lie along it."""
    r = random.Random(seed + 4); b = Build("flotsam"); level = z if callable(z) else lambda x, y: z
    for x, y in points:
        k = r.choice(kinds); a = r.uniform(0, 6.3) if flow is None else flow(x, y) + r.uniform(-.3, .3); h = level(x, y)
        if k == "plank": L = r.uniform(.6, 1.2); p, q = (x - math.cos(a) * L, y - math.sin(a) * L), (x + math.cos(a) * L, y + math.sin(a) * L); b.beam((*p, level(*p)), (*q, level(*q) + r.uniform(0, .1)), r.uniform(.16, .30), .06, "wood_grey" if r.random() < .6 else "wood_pale")
        elif k == "crate":
            with b.at(x, y, h - .22, a, 1, .25, .2): crate(b, 0, 0, 0, .6)
        elif k == "jar":
            with b.at(x, y, h - .05, a, 1, 1.35): jar(b, 0, 0, -.3, .22, .55)
        else:
            with b.at(x, y, h - .15, a, 1, .3): basket(b, 0, 0, 0, .3, .36, r.choice(("leaf_pale", "cloth_red", None)))
    return b.done(block=False)


def boat_hulk():
    """Small broken skiff about the origin."""
    b = Build("wreck"); hull(b, 4.6, .75, .6, 18, "wood_grey", "wood", 0, .86, ribs=True); b.box(-1.0, -.62, .22, -.7, .62, .27, "wood_pale"); b.box(.5, -.62, .22, .8, .3, .27, "wood_pale"); return b.done()


def cave_mouth(x, y, z, facing, w, h, water_in=True):
    """Black opening in a rock face with jagged teeth. facing: rotation that turns local -Y to the viewer (45 degrees)."""
    b = Build("cave")
    with b.at(x, y, z, facing):
        n = 18; arch = [(math.cos(math.pi * k / n) * w * (1 + .10 * math.sin(k * 2.3)), math.sin(math.pi * k / n) * h * (1 + .08 * math.sin(k * 3.1))) for k in range(n + 1)]
        b.add([(px, .9, pz) for px, pz in arch], [tuple(range(n + 1)), tuple(range(n, -1, -1))], "void"); b.add([(px, yy, pz) for yy in (-.6, .9) for px, pz in arch], [f for k in range(n) for f in ((k, k + 1, n + 2 + k, n + 1 + k), (n + 1 + k, n + 2 + k, k + 1, k))], "rock_wet")
        for k in range(1, n):
            px, pz = arch[k]; L = (.5, 1.3, .8, 1.7, .6)[k % 5] * h / 5
            if pz > h * .45: b.tube([(px, -.35, pz + .3), (px * .97, -.45, pz - L * .5), (px * .95, -.4, pz - L)], [.30, .17, .02], "rock_wet", 6)
        for k in range(n + 1):
            px, pz = arch[k]
            with b.at(px * 1.10, -.45, pz * 1.08 + .1, k): boulder(b, .85 + .25 * (k % 3), "rock_wet", 1.0, 40 + k, 4, .6, .2)
    return b.done()


def watch_hut(x, y, z, rz=0.0, up=1.8):
    """Lookout hut on stilts with a ladder, a signal lamp and a drum-shaped water butt."""
    b = Build("watch_hut")
    with b.at(x, y, z, rz):
        for px in (-1.7, 1.7):
            for py in (-1.5, 1.3): b.tube([(px * 1.12, py * 1.12, -.8), (px, py, up + 2.1)], .10, "wood", 8)
        for q in (-1, 1): b.beam((-1.85, q * 1.4, .1), (1.75, q * 1.4, up - .1), .08, .08, "wood"); b.beam((q * 1.8, -1.5, up - .1), (q * 1.85, 1.3, .1), .08, .08, "wood")
        for i in range(17): b.box(-2.05 + i * .24 + .01, -2.3, up - .08, -2.05 + i * .24 + .23, 1.6, up, "wood_pale" if i % 3 else "wood_grey")
        for i in range(14): b.box(-1.6 + i * .23, 1.22, up, -1.6 + i * .23 + .21, 1.27, up + 1.9, "wood_grey" if i % 3 else "wood"); b.box(1.60, -1.4 + i * .19, up, 1.65, -1.4 + i * .19 + .17, up + (1.9 if i > 6 else .9), "wood_grey" if i % 2 else "wood"); b.box(-1.65, -1.4 + i * .19, up, -1.60, -1.4 + i * .19 + .17, up + 1.9, "wood")
        b.beam((-1.9, -2.2, up + .75), (.7, -2.2, up + .75), .06, .07, "wood"); [b.beam((px, -2.2, up), (px, -2.2, up + .8), .07, .07, "wood") for px in (-1.9, -.6, .7)]
        for px in (1.15, 1.65): b.beam((px, -3.2, -.1), (px, -2.25, up + .5), .07, .08, "wood")
        for k in range(6): b.beam((1.1, -3.15 + .15 * k, .15 + k * .29), (1.7, -3.15 + .15 * k, .15 + k * .29), .06, .06, "wood")
        b.box(-1.55, -1.3, up, -.2, 1.2, up + .32, "straw"); lantern(b, -1.75, -2.35, up + 1.75, .22, .3); b.beam((-1.7, -1.6, up + 2.05), (-1.75, -2.5, up + 2.05), .06, .07, "wood")
        with b.at(0, 0, up): thatch(b, 4.7, 4.2, 2.05, 1.45)
    return b.done()


def pine(x, y, z=0.0, h=4.6, lean=1.4, seed=0, pads=9):
    """Wind-bent pine: crooked trunk, needles gathered in flat pads."""
    r = random.Random(seed + 17); b = Build("tree_pine")
    with b.at(x, y, z, r.uniform(-.6, .6)):
        trunk = [Vector((lean * (k / 8) ** 1.3 + .22 * math.sin(k * 1.5), .20 * math.sin(k * 1.1 + 1), h * .86 * (k / 8))) for k in range(9)]; b.tube(trunk, [.24 - .022 * k for k in range(9)], "bark", 8)
        for i in range(pads):
            k = 3 + i % 6; a = i * 2.4 + r.uniform(-.4, .4); L = r.uniform(.7, 1.7) * (1.15 - k * .06); p = trunk[min(8, k)]; end = p + Vector((math.cos(a) * L, math.sin(a) * L, r.uniform(.05, .4))); b.tube([p, p.lerp(end, .5) + Vector((0, 0, -.08)), end], [.08, .05, .03], "bark", 5); w = r.uniform(.55, .95)
            for _ in range(int(330 * w)):
                q, d = r.uniform(0, 6.3), w * math.sqrt(r.random()); c = end + Vector((math.cos(q) * d, math.sin(q) * d, .20 * (1 - (d / w) ** 2) + r.uniform(-.04, .06))); b.leaf(c, (math.cos(q) * .7 + r.uniform(-.5, .5), math.sin(q) * .7 + r.uniform(-.5, .5), r.uniform(.3, 1.2)), .24, .035, "leaf" if r.random() < .75 else "moss", 0)
    return b.done()


def rim(line, h, gap=1.5, seed=0, size=(.9, 1.7), material="rock_wet", lift=.02, inset=.2):
    """Rock heads flush with the ground along a shore, so land ends in broken stone instead of a smooth slope."""
    if sum(a[0] * c[1] - c[0] * a[1] for a, c in zip(line, [*line[1:], line[0]])) < 0: line = line[::-1]
    r = random.Random(seed + 15); b = Build("rim_rock"); pts = along([*line, line[0]], gap)
    for i, (x, y) in enumerate(pts):
        s = r.uniform(*size); a, c = pts[i - 1], pts[(i + 1) % len(pts)]; n = Vector((c[1] - a[1], a[0] - c[0])).normalized(); d = r.uniform(-.5, .4) - inset; x, y = x + n.x * d, y + n.y * d; z = h(x - n.x * 1.2, y - n.y * 1.2) + lift + r.uniform(-.25, .16); squash = r.uniform(.8, 1.1)
        with b.at(x, y, z - s * squash * .80, r.uniform(0, 6)): boulder(b, s, material if i % 3 else sister(material), squash, seed + i * 5, 4, .65, .25)
    return crisp(b.done())


def outcrop(points, h, seed=0, size=(.7, 1.5), squash=.35, material="rock_wet"):
    """Flat rock heads breaking the ground."""
    r = random.Random(seed + 6); b = Build("outcrop")
    for i, (x, y) in enumerate(points):
        s = r.uniform(*size)
        with b.at(x, y, h(x, y) - s * squash * .25, r.uniform(0, 6)): boulder(b, s, material if i % 3 else sister(material), squash, seed + i * 3, 4, .7, .3)
    return crisp(b.done())


def clip(poly, x0, y0, x1, y1):
    """The part of an outline inside an upright rectangle."""
    for axis, sign, edge in ((0, 1, x0), (0, -1, x1), (1, 1, y0), (1, -1, y1)):
        out = []
        for p, q in zip(poly, poly[1:] + poly[:1]):
            a, b = sign * (p[axis] - edge), sign * (q[axis] - edge)
            if a >= 0: out.append(p)
            if (a >= 0) != (b >= 0): k = a / (a - b); out.append((p[0] + (q[0] - p[0]) * k, p[1] + (q[1] - p[1]) * k))
        poly = out
    return poly if len(poly) > 2 else []


def flagstones(outline, z, seed=0, size=(1.5, .95), rz=0.0, stains=()):
    """Floor of separately cut slabs in staggered rows over a dark bed: uneven lengths, worn edges, no two of one tone. rz: direction of the rows;
    stains: (spots, material) with spots as in blot(), slabs lying there are of that stone."""
    for name, colour in (("flag", (.215, .222, .218)), ("flag_dull", (.185, .191, .187)), ("flag_moss", (.150, .178, .108)), ("flag_soot", (.088, .086, .085))):
        if name not in bpy.data.materials: rock_skin(name, colour, depth=.34)
    r = random.Random(seed + 19); b = Build("flagstones"); c, s = math.cos(rz), math.sin(rz); poly = [(x * c + y * s, y * c - x * s) for x, y in (p[:2] for p in outline)]; (x0, x1), (y0, y1) = ((min(p[k] for p in poly), max(p[k] for p in poly)) for k in (0, 1)); y = y0
    while y < y1:
        d = size[1] * r.uniform(.86, 1.16); x = x0 - r.uniform(0, size[0])
        while x < x1:
            w = size[0] * r.uniform(.72, 1.30); piece = clip(poly, x + .022, y + .022, x + w - .022, y + d - .022); x += w
            if not piece or abs(sum(p[0] * q[1] - q[0] * p[1] for p, q in zip(piece, piece[1:] + piece[:1]))) / 2 < .12 * w * d: continue
            if len(piece) == 4:  # a whole slab: corners knocked off
                ring = []
                for k, p in enumerate(piece):
                    for q in (piece[k - 1], piece[(k + 1) % 4]): e = (r.uniform(.01, .05) if r.random() < .8 else r.uniform(.08, .24)) / math.dist(p, q); ring.append((p[0] + (q[0] - p[0]) * e, p[1] + (q[1] - p[1]) * e))
                piece = ring
            n = len(piece); mx, my = sum(p[0] for p in piece) / n, sum(p[1] for p in piece) / n; piece = [(px - mx, py - my) for px, py in piece]; px, py = mx * c - my * s, mx * s + my * c
            stone = r.choice(("flag", "flag", "flag_dull", "flag_dull", "flag_b"))
            for spots, m in stains:
                if any(math.hypot(((px - a) * math.cos(e) + (py - f) * math.sin(e)) / rx, ((py - f) * math.cos(e) - (px - a) * math.sin(e)) / ry) < r.uniform(.8, 1.35) for a, f, rx, ry, e in spots): stone = m
            with b.at(px, py, z + r.uniform(-.014, .010), rz, 1, r.uniform(-.009, .009), r.uniform(-.009, .009)):
                b.add([(px, py, -.14) for px, py in piece] + [(px, py, -.020) for px, py in piece] + [(px * .974, py * .960, 0) for px, py in piece], [(k + n * e, (k + 1) % n + n * e, (k + 1) % n + n * e + n, k + n * e + n) for e in (0, 1) for k in range(n)] + [tuple(range(2 * n, 3 * n))], stone)
        y += d
    return b.done(walk=True, block=False)


def paved(name, outline, z, depth=2.4, seed=0, size=(1.5, .95), rz=0.0, stains=()):
    """Platform of flagstones() over block courses; its top lies a finger below z, so that stains and grass at z stay on it."""
    ground(name, outline, z - .06, depth - .06, "stone_dark", "stone.block"); return flagstones(outline, z - .008, seed, size, rz, stains)


def shattered(name, poly, z, seed=0, bite=.8, size=(1.5, .95), tiles=26, stains=()):
    """Paved platform with a broken rim: the edge bitten back, loose slabs tilting out of it. size: of its slabs. Returns the distance to its edge."""
    r = random.Random(seed + 12); line = wobble(poly, bite, .8, seed + 1); paved(name, line, z, 1.8, seed, size, 0, stains); f = distance(line); b = Build(name + "_loose")
    for i in range(tiles):
        x, y = line[int(i * len(line) / tiles)]; a = r.uniform(0, 6.3); s = r.uniform(.4, .75)
        with b.at(x + r.uniform(-.5, .5), y + r.uniform(-.5, .5), z - r.uniform(.02, .30), a, 1, r.uniform(-.24, .24), r.uniform(-.24, .24)):
            m = weathered() + "_b" * bool(i % 3); ring = [(math.cos(k * .785 + .39) * s * r.uniform(.82, 1.12), math.sin(k * .785 + .39) * s * .72 * r.uniform(.82, 1.12)) for k in range(8)]; b.prism(ring, -.26, -.03, m, m); b.add([(px, py, -.03) for px, py in ring] + [(px * .93, py * .92, 0) for px, py in ring], [(k, (k + 1) % 8, 8 + (k + 1) % 8, 8 + k) for k in range(8)] + [tuple(range(8, 16))], m)
    b.done(block=False); c = Build(name + "_cracks"); cx, cy = (sum(p[k] for p in poly) / len(poly) for k in (0, 1))
    for i in range(6):  # cracks run in from the rim
        x, y = line[int((i + .4) * len(line) / 6)]; p = Vector((x, y)); pts = [p]; aim = (Vector((cx, cy)) - p).normalized()
        for _ in range(r.randint(5, 9)): aim = (aim + Vector((r.uniform(-.7, .7), r.uniform(-.7, .7)))).normalized(); pts.append(pts[-1] + aim * r.uniform(.4, .8))
        for k, (p, q) in enumerate(zip(pts, pts[1:])):
            n = Vector((p.y - q.y, q.x - p.x)).normalized(); w0, w1 = .07 * (1 - k / len(pts)), .07 * (1 - (k + 1) / len(pts)); c.add([(*(p - n * w0), z + .024), (*(q - n * w1), z + .024), (*(q + n * w1), z + .024), (*(p + n * w0), z + .024)], [(0, 1, 2, 3)], "void")
    c.done(block=False); return f


def bollard(x, y, z=0.0, r=.34, h=.95):
    b = Build("bollard")
    with b.at(x, y, z): b.lathe([(r * 1.5, -.2), (r * 1.5, .14), (r, .22), (r * .92, h * .8), (r * 1.3, h * .88), (r * 1.3, h - .03), (r * 1.24, h + .02), (r * .7, h + .08), (0, h + .10)], weathered() + "_b", 24); [b.tube([(math.cos(a) * r * 1.12, math.sin(a) * r * 1.12, .36 + k * .13) for a in (j * math.tau / 12 for j in range(13))], .06, "iron", 6, False) for k in range(3)]
    return b.done()


def pillar(x, y, z=0.0, h=3.0, fallen=False, rz=0.0, r=.42, seed=0, material="stone_pale", ornament="stone"):
    """Broken column on a lotus base; fallen: drums lying in a row. Stone breaks along slanted faces, lacquered timber in splinters."""
    q = random.Random(seed + 9); b = Build("pillar"); n = 28; wood = material == "lacquer"; lacquer(); material = weathered(material); ornament = weathered() + "_b" if ornament == "stone" else ornament
    with b.at(x, y, z, rz):
        b.box(-r * 1.6, -r * 1.6, -.2, r * 1.6, r * 1.6, .18, ornament); b.lathe([(r * 1.45, .18), (r * 1.55, .32), (r * 1.15, .46), (r, .52)], ornament, n)
        if fallen:
            for k in range(3):
                L = h * (.42, .33, .25)[k]; x0 = 1.0 + k * h * .46
                with b.at(x0 + L / 2, q.uniform(-.25, .25), r * .92, q.uniform(-.25, .25), 1, 0, Q): b.lathe([(r * .90, -L / 2), (r, -L / 2 + .07), (r, L / 2 - .07), (r * .92, L / 2)], material, n)
        else:
            tilt, turn, chip = q.uniform(.12, .34), q.uniform(0, 6.3), q.uniform(0, 6.3); vs = []
            crest = lambda a, k: h + tilt * k * math.cos(a - turn) + (q.uniform(-.34, .10) if wood else q.uniform(-.025, .025) - (.26 if math.cos(a - chip) > .45 else 0))
            rows = [(.5, 1)] + [(zz + dz, k) for zz in (.5 + 1.05 * i for i in range(1, 9)) if zz < h - .7 for dz, k in ((-.02, .99), (0, .95), (.02, .99))] * (not wood) + [(h * .8, .97)] * wood
            vs = [(r * k * math.cos(j * math.tau / n), r * k * math.sin(j * math.tau / n), zz) for zz, k in rows for j in range(n)]; top = [(r * .96 * math.cos(j * math.tau / n), r * .96 * math.sin(j * math.tau / n), crest(j * math.tau / n, 1)) for j in range(n)]; m = len(rows)
            b.add(vs + top, [(i * n + j, i * n + (j + 1) % n, (i + 1) * n + (j + 1) % n, (i + 1) * n + j) for i in range(m) for j in range(n)], material, True)
            core = [(r * .55 * math.cos(j * math.tau / n), r * .55 * math.sin(j * math.tau / n), crest(j * math.tau / n, .55) - (.16 if wood else 0)) for j in range(n)]
            b.add(top + core + [(0, 0, h - (.22 if wood else .02))], [(j, (j + 1) % n, n + (j + 1) % n, n + j) for j in range(n)] + [(n + j, n + (j + 1) % n, 2 * n) for j in range(n)], "wood_pale" if wood else ornament, True)
    return b.done()


def lacquer():
    """Temple red that has flaked off grey timber."""
    m = bpy.data.materials.get("lacquer")
    if m: return m
    m = bpy.data.materials.new("lacquer"); m.use_nodes = True; nt = m.node_tree; new, link = nt.nodes.new, nt.links.new; geo, mapping, big, fine, spot, mix, shade, grey = (new(f"ShaderNode{k}") for k in ("NewGeometry", "Mapping", "TexNoise", "TexNoise", "MapRange", "MixRGB", "MixRGB", "MapRange"))
    mapping.inputs["Scale"].default_value = (1, 1, .32); link(geo.outputs["Position"], mapping.inputs[0]); big.inputs["Scale"].default_value, big.inputs["Detail"].default_value = 2.6, 9; fine.inputs["Scale"].default_value, fine.inputs["Detail"].default_value = 9, 5
    for t in (big, fine): link(mapping.outputs[0], t.inputs[0])
    spot.inputs["From Min"].default_value, spot.inputs["From Max"].default_value = .50, .55; link(big.outputs["Fac"], spot.inputs["Value"]); link(spot.outputs[0], mix.inputs[0]); mix.inputs[1].default_value, mix.inputs[2].default_value = (.20, .032, .020, 1), (.150, .118, .088, 1)
    grey.inputs["From Min"].default_value, grey.inputs["From Max"].default_value, grey.inputs["To Min"].default_value, grey.inputs["To Max"].default_value = .3, .7, .55, 1.35; link(fine.outputs["Fac"], grey.inputs["Value"]); shade.blend_type, shade.inputs[0].default_value = "MULTIPLY", 1
    link(mix.outputs[0], shade.inputs[1]); link(grey.outputs[0], shade.inputs[2]); link(shade.outputs[0], nt.nodes["Principled BSDF"].inputs["Base Color"]); nt.nodes["Principled BSDF"].inputs["Roughness"].default_value = .6; return m


def brazier(x, y, z=0.0, h=1.05, watts=110):
    """Iron fire bowl on three legs, burning."""
    b = Build("brazier")
    with b.at(x, y, z):
        for k in range(3): a = k * 2.094 + .5; b.tube([(math.cos(a) * .42, math.sin(a) * .42, 0), (math.cos(a) * .24, math.sin(a) * .24, h * .6), (math.cos(a) * .36, math.sin(a) * .36, h * .95)], .035, "iron", 6)
        b.lathe([(.12, h * .62), (.34, h * .76), (.44, h), (.40, h), (.28, h * .86)], "iron", 20); tongues(b, 0, 0, h * .86, .95, .13, 7, int(x * 3 + y)); lamp(b, 0, 0, h + .35, "fire")
    glow(x + .15, y - .15, z + h + .7, (1.0, .45, .14), watts, .4); return b.done()


# ---------------------------------------------------------------- plague country
def field(name, box, h, material, step=.45):
    """Open country over a box in picture directions."""
    c = [S(u, w) for u in (box[0], box[2]) for w in (box[1], box[3])]; ok = lambda x, y: box[0] < (x + y) * R2 < box[2] and box[1] < (y - x) * R2 < box[3]
    return terrain(name, min(p[0] for p in c), min(p[1] for p in c), max(p[0] for p in c), max(p[1] for p in c), h, material, step, True, ok)


def mud_wall(points, h=2.1, th=.46, z=0.0, seed=0, cap=.6, gaps=()):
    """Rammed-earth village wall in courses, worn at the top, tile or straw left on parts of it. gaps: indices of fallen lengths."""
    r = random.Random(seed + 33); b = Build("mud_wall"); k = 0
    for (x0, y0), (x1, y1) in zip(points, points[1:]):
        L = math.hypot(x1 - x0, y1 - y0); n = max(1, round(L / 1.25)); step = L / n
        with b.at(x0, y0, z, math.atan2(y1 - y0, x1 - x0)):
            for i in range(n):
                k += 1; low = k in gaps; top = h * (r.uniform(.25, .5) if low else r.uniform(.90, 1.04)); a, c = i * step - .03, (i + 1) * step + .03; courses = max(1, round(top / .42))
                e = th / 2 + .09 + (.012 if k % 2 else -.012); b.box(a - .02, -e, -.3, c + .02, e, .26 + (.01 if k % 2 else -.01), "stone_dark")  # never level with its neighbour
                for q in range(courses):
                    e = th / 2 - .035 * q * th + r.uniform(-.018, .018); b.box(a, -e, .2 + (top - .2) * q / courses, c, e, .2 + (top - .2) * (q + 1) / courses - .012, "mudwall")
                if low:
                    for _ in range(5):
                        with b.at(r.uniform(a, c), r.choice((-1, 1)) * r.uniform(.35, .8), 0, r.uniform(0, 6)): b.blob(r.uniform(.12, .26), "mudwall", .7, .4, 1)
                elif r.random() < cap:
                    m = 6
                    for s in (-1, 1):
                        for j in range(m): px = a + (c - a) * (j + .5) / m; b.tube([(px, s * .02, top + .20), (px + r.uniform(-.02, .02), s * (th / 2 + .20), top + .02)], .10, "tile", 6)
                    b.beam((a, 0, top + .24), (c, 0, top + .24), .16, .12, "tile_ridge")
                else: b.tube([(a, 0, top), (c, 0, top + r.uniform(-.05, .05))], th * .42, "straw" if r.random() < .5 else "mudwall", 7)
    return b.done()


def gatehouse(x, y, z=0.0, rz=0.0, w=3.2, h=2.9):
    """Village gate: earth piers, timber frame, doors standing open, tiled roof, rope of white cloth strips."""
    b = Build("gatehouse")
    with b.at(x, y, z, rz):
        for q in (-1, 1):
            b.box(q * (w / 2 + .75) - .75, -.65, -.3, q * (w / 2 + .75) + .75, .65, h - .25, "mudwall"); b.box(q * (w / 2 + .75) - .8, -.7, -.3, q * (w / 2 + .75) + .8, .7, .45, "stone.block")
            for py in (-.8, .8): b.tube([(q * w / 2, py, -.2), (q * w / 2, py, h)], .13, "wood", 9)
            p = Vector((q * (w / 2 - .12), .55, 0)); d = Vector((math.cos(Q + q * .30), math.sin(Q + q * .30), 0)) * 1.35; b.beam(p + Vector((0, 0, 1.2)), p + d + Vector((0, 0, 1.2)), .09, 2.2, "wood_dark"); b.beam(p + Vector((0, 0, .7)), p + d + Vector((0, 0, .7)), .13, .12, "wood"); b.beam(p + Vector((0, 0, 1.8)), p + d + Vector((0, 0, 1.8)), .13, .12, "wood")
        for py in (-.8, .8): b.beam((-w / 2 - .5, py, h - .08), (w / 2 + .5, py, h - .08), .16, .22, "wood")
        b.box(-.95, -.92, h - .85, .95, -.84, h - .28, "wood_dark"); b.box(-.85, -.95, h - .78, .85, -.91, h - .35, "wood_pale")
        with b.at(0, 0, h + .05): roof(b, w + 4.2, 3.0, 0, 1.15, gable=0, lift=.16)
        lantern(b, w / 2 + .1, -1.25, h - .55, .19, .25)
    b.done(); c = Build("cloth_strips")
    with c.at(x, y, z, rz): strips(c, (-w / 2, -.95, h - .5), (w / 2, -.95, h - .5), .30, 9)
    c.done()


def strips(b, p, q, sag=.3, n=8, long=.55, seed=0, cloth="linen"):
    """Rope with rags of cloth."""
    r = random.Random(seed + 71); p, q = Vector(p), Vector(q); line = [p.lerp(q, t / 12) - Vector((0, 0, sag * 4 * (t / 12) * (1 - t / 12))) for t in range(13)]; b.tube(line, .02, "rope", 5, False); d = (q - p).normalized() * .06
    for i in range(n):
        t = (i + .5) / n * 12; k = int(t); c = line[k].lerp(line[k + 1], t - k); L = long * r.uniform(.6, 1.25); o = Vector((r.uniform(-.12, .12), r.uniform(-.12, .12), 0)); vs = [c - d, c + d, c + d + o * .5 - Vector((0, 0, L * .5)), c + d * .7 + o - Vector((0, 0, L)), c - d * 1.1 + o - Vector((0, 0, L * .92)), c - d + o * .5 - Vector((0, 0, L * .5))]
        b.add(vs, [(0, 1, 2, 5), (5, 2, 3, 4), (5, 2, 1, 0), (4, 3, 2, 5)], cloth if r.random() < .75 else "cloth_red")


def bell(b, x, y, z, r=.30):
    """Bronze bell hanging from z."""
    with b.at(x, y, z):
        b.tube([(math.cos(a) * .07, 0, .02 + math.sin(a) * .07) for a in (k * math.pi / 6 for k in range(13))], .022, "bronze", 6, False); h = r * 2.1
        b.lathe([(r * 1.08, -h), (r * 1.0, -h * .92), (r * .86, -h * .62), (r * .78, -h * .30), (r * .60, -h * .10), (r * .22, 0)], "bronze", 20)
        for zz in (-.86, -.55, -.22): b.lathe([(r * (1.03 + zz * -.02) * (.80 + .22 * -zz), h * zz - .012), (r * (1.03 + zz * -.02) * (.80 + .22 * -zz), h * zz + .012)], "gold", 20)
        for k in range(8): b.box(r * .84 * math.cos(k * .785) - .02, r * .84 * math.sin(k * .785) - .02, -h * .48, r * .84 * math.cos(k * .785) + .02, r * .84 * math.sin(k * .785) + .02, -h * .42, "gold")


def bell_stand(x, y, z=0.0, rz=Q / 2, w=1.25, h=1.75, r=.31, roofed=True, cloth=True):
    """The bell the party can ring: posts, beam, bronze bell at chest height, clapper rope with a rag."""
    b = Build("bell_stand")
    with b.at(x, y, z, rz):
        for q in (-1, 1):
            b.tube([(q * w / 2, 0, -.3), (q * w / 2, 0, h)], .075, "wood_red", 8); b.beam((q * w / 2, -.42, .06), (q * w / 2, .42, .06), .14, .14, "wood"); b.beam((q * w / 2, -.36, .1), (q * w / 2, 0, .62), .06, .06, "wood"); b.beam((q * w / 2, .36, .1), (q * w / 2, 0, .62), .06, .06, "wood")
        b.beam((-w / 2 - .2, 0, h - .06), (w / 2 + .2, 0, h - .06), .12, .15, "wood_red"); bell(b, 0, 0, h - .20, r); b.tube([(0, 0, h - .5), (0, -.02, h - .24 - r * 2.5)], .018, "rope", 5); b.box(-.05, -.03, h - .62 - r * 2.5, .05, 0, h - .2 - r * 2.5, "cloth_red")
        if roofed:
            with b.at(0, 0, h + .06): roof(b, w + .9, .95, 0, .32, gable=0, lift=.05, pitch=.17)
        if cloth: strips(b, (-w / 2, -.05, h - .25), (w / 2, -.05, h - .25), .12, 5, .30)
    return b.done()


def well_head(x, y, z=0.0, rz=Q / 2):
    """Town well: worn round curb on a square of big slabs, water within reach, a windlass over it with rope and bucket."""
    b = Build("well"); q = random.Random(4)
    with b.at(x, y, z, rz):
        for i in range(3):
            for k in range(3): x0, y0 = -1.5 + i, -1.35 + k * .9; b.prism([(x0 + .012, y0 + .012), (x0 + .988, y0 + .012), (x0 + .988, y0 + .888), (x0 + .012, y0 + .888)], -.1, .10 + q.uniform(-.012, .012), "stone_pale" if (i + k) % 2 else "stone")
        b.lathe([(.68, .06), (.70, .30), (.66, .58), (.62, .68), (.56, .71), (.47, .70), (.44, .64), (.44, .34)], "stone_pale", 32); b.lathe([(.435, .35), (.435, .37)], "spring", 32)
        for a in (.4, .9, 2.6): b.tube([(math.cos(a) * .40, math.sin(a) * .40, .60), (math.cos(a) * .52, math.sin(a) * .52, .725), (math.cos(a) * .70, math.sin(a) * .70, .60)], .016, "rope", 6)
        for s in (-1, 1): b.tube([(s * 1.02, .06, .05), (s * 1.0, .06, 1.92)], [.085, .07], "wood", 9); b.beam((s * 1.02, .62, .1), (s * 1.0, .10, 1.05), .07, .08, "wood"); b.box(s * 1.02 - .14, -.12, .08, s * 1.02 + .14, .24, .22, "stone_dark")
        b.beam((-1.26, .06, 1.90), (1.26, .06, 1.90), .11, .13, "wood"); b.tube([(-1.14, .06, 1.42), (1.30, .06, 1.42)], .05, "wood_pale", 9); b.tube([(-.30, .06, 1.42), (.30, .06, 1.42)], .10, "rope", 12)
        b.beam((1.30, .06, 1.42), (1.30, -.20, 1.22), .05, .06, "wood_pale"); b.tube([(1.28, -.20, 1.22), (1.52, -.20, 1.22)], .028, "wood_pale", 7)
        b.tube([(.05, -.02, 1.38), (.05, -.02, 1.16)], .018, "rope", 6)
        with b.at(.05, -.02, .74): b.lathe([(.15, 0), (.19, .26), (.20, .28), (.17, .28), (.14, .06)], "wood", 18); b.lathe([(.186, .06), (.19, .08), (.186, .10)], "iron", 18); b.lathe([(.203, .20), (.206, .22), (.203, .24)], "iron", 18); b.tube([(-.19, 0, .26), (-.14, 0, .38), (0, 0, .44), (.14, 0, .38), (.19, 0, .26)], .013, "iron", 6)
        with b.at(-1.12, -.86, .10): b.lathe([(.17, 0), (.20, .30), (.21, .32), (.18, .32), (.16, .06)], "wood", 18); b.lathe([(.206, .07), (.21, .09), (.206, .11)], "iron", 18); b.tube([(-.20, 0, .30), (-.17, 0, .50), (0, 0, .58), (.17, 0, .50), (.20, 0, .30)], .014, "rope", 6)
    return b.done()


def old_well(x, y, z=0.0, dry=False):
    """Village well: worn octagonal kerb, windlass under a small roof, rope going down into black water."""
    b = Build("old_well"); n = 8
    with b.at(x, y, z, .39):
        b.lathe([(1.5, -.2), (1.5, .10)], "stone", n); b.lathe([(.92, .10), (.86, .74), (.94, .80), (.94, .92), (.66, .92), (.64, .1)], "stone_pale", n); b.lathe([(.63, .34), (.63, .35)], "void", 16)
    with b.at(x, y, z, Q / 2):
        for q in (-1, 1): b.tube([(q * 1.12, 0, 0), (q * 1.12, 0, 2.15)], .085, "wood", 8); b.beam((q * 1.12, -.5, .12), (q * 1.12, 0, 1.0), .07, .07, "wood")
        b.tube([(-1.3, 0, 1.45), (1.45, 0, 1.45)], .07, "wood_pale", 8); b.tube([(-.35, 0, 1.45), (.35, 0, 1.45)], .13, "rope", 10); b.tube([(0, -.12, 1.45), (0, -.10, .3)], .025, "rope", 5); b.beam((1.45, 0, 1.45), (1.45, -.3, 1.2), .05, .06, "wood"); b.tube([(1.45, -.3, 1.2), (1.75, -.3, 1.2)], .03, "wood", 6)
        with b.at(0, 0, 2.15): roof(b, 3.2, 1.9, 0, .7, gable=0, lift=.08, pitch=.2)
    with b.at(x - .2, y - 1.55, z, .4): b.lathe([(.18, 0), (.23, .34)], "wood_pale", 12); b.tube([(-.22, 0, .34), (0, 0, .58), (.22, 0, .34)], .015, "iron", 5)
    return b.done()


def medicine_stove(x, y, z=0.0, rz=0.0, pots_=3):
    """Long clay stove with pots on the boil, firewood, bowls and a herb chopping board."""
    b = Build("medicine_stove")
    with b.at(x, y, z, rz):
        L = pots_ * .85 + .3; b.box(-L / 2, -.45, -.1, L / 2, .45, .72, "mudwall"); b.box(-L / 2 - .05, -.5, .72, L / 2 + .05, .5, .80, "clay")
        for i in range(pots_):
            px = -L / 2 + .58 + i * .85; b.box(px - .27, -.47, .05, px + .27, -.40, .56, "void"); b.box(px - .32, -.52, .56, px + .32, -.42, .63, "stone_dark"); b.box(px - .30, -.62, -.05, px + .30, -.44, .05, "stone_dark")
            with b.at(px, 0, .80): b.lathe([(.20, 0), (.31, .14), (.29, .30), (.22, .36)], "clay", 14); b.lathe([(.24, .36), (.10, .44), (.04, .50)], "clay", 14) if i % 2 else b.lathe([(.20, .33), (.20, .34)], "moss", 12); b.tube([(.28, 0, .2), (.52, 0, .28)], .035, "clay", 6)
            b.box(px - .24, -.56, .05, px + .24, -.46, .14, "ember_red"); tongues(b, px, -.52, .10, .44, .105, 5, i + 1); lamp(b, px, -.5, .3, "fire"); glow(*(b.stack[-1] @ Vector((px, -.90, .50))), (1.0, .42, .12), 15, .15)  # fire fills the mouth
        for i in range(7): b.tube([(L / 2 + .35 + (i % 4) * .14, -.35, .07 + (i // 4) * .13), (L / 2 + .35 + (i % 4) * .14, .5, .07 + (i // 4) * .13)], .065, "bark", 6)
        basket(b, -L / 2 - .45, .15, 0, .28, .4, "leaf_pale"); basket(b, -L / 2 - .5, -.5, 0, .22, .3, "gold")
    return b.done()


def sick_mat(b, x, y, z=0.0, rz=0.0, blanket="linen"):
    """Straw pallet with a thrown-back blanket, a neck rest and a bowl; nobody on it."""
    with b.at(x, y, z, rz):
        b.box(-.95, -.42, 0, .95, .42, .07, "straw"); n = 7; vs = [(-.9 + 1.25 * i / n, -.40 + .82 * j, .10 + .07 * abs(math.sin(i * 1.7 + j))) for i in range(n + 1) for j in (0, .5, 1)]; b.add(vs, [f for i in range(n) for j in (0, 1) for f in ((3 * i + j, 3 * i + 3 + j, 3 * i + 4 + j, 3 * i + 1 + j),)], blanket, True); b.box(.62, -.22, .07, .84, .22, .19, "wood_pale")
        with b.at(.7, -.62, 0): b.lathe([(.06, 0), (.11, .07)], "clay", 10)


def bare_tree(x, y, z=0.0, h=5.0, seed=0, lean=.5, material="deadwood", rags=0):
    """Dead tree: forks all the way to twigs."""
    r = random.Random(seed + 51); b = Build("tree_bare"); tips = []

    def grow(p, d, L, w, level):
        q = p + d * L; m = p.lerp(q, .5) + Vector((r.uniform(-.1, .1), r.uniform(-.1, .1), 0)) * L; b.tube([p, m, q], [w, w * .82, w * .62], material, 8 if level < 2 else 5, False)
        if level == 5: return
        if level > 2: tips.append(q)
        for k in range(2 if level else 3):
            a = r.uniform(0, 6.3); n = (d + Vector((math.cos(a), math.sin(a), r.uniform(-.25, .45))) * r.uniform(.45, .85)).normalized(); grow(q if k else m.lerp(q, .7), n, L * r.uniform(.62, .84), w * .58, level + 1)
    grow(Vector((x, y, z - .1)), Vector((lean * .4, -lean * .2, 1)).normalized(), h * .34, .045 * h, 0)
    for t in tips[:rags]: b.leaf(t, (r.uniform(-.2, .2), r.uniform(-.2, .2), -1), .7, .12, "linen", 0)
    return b.done()


def firewood(x, y, z=0.0, rz=0.0, length=1.3, rows=4, seed=0):
    """Split logs piled between two stakes."""
    b = Build("firewood"); q = random.Random(seed + 5)
    with b.at(x, y, z, rz):
        for s in (-1, 1): b.tube([(0, s * (rows * .13 + .10), -.1), (0, s * (rows * .13 + .12), .26 * rows * .62 + .22)], .04, "wood", 6)
        for k in range(rows):
            for i in range(rows * 2 - k):
                o = (i - (rows * 2 - k - 1) / 2) * .125; r = q.uniform(.052, .066); d = q.uniform(-.09, .09); h = .06 + k * .108; b.tube([(-length / 2 + d, o, h), (length / 2 + d, o + q.uniform(-.02, .02), h)], r, ("bark", "deadwood", "wood")[(i * 3 + k) % 3], 7)
    return b.done()


def scarecrow(x, y, z=0.0, rz=0.0):
    b = Build("cloth_scarecrow")
    with b.at(x, y, z, rz):
        b.tube([(0, 0, -.2), (0, 0, 1.75)], .035, "wood_pale", 6); b.tube([(-.7, 0, 1.3), (.7, 0, 1.36)], .03, "wood_pale", 6); vs = [(-.62, -.03, 1.36), (.62, -.03, 1.42), (.34, -.08, .72), (.40, -.04, .40), (0, -.1, .5), (-.36, -.04, .38), (-.30, -.08, .74)]; b.add(vs, [(0, 1, 2, 6), (6, 2, 3, 4), (6, 4, 5), (6, 2, 1, 0), (4, 3, 2, 6), (5, 4, 6)], "linen")
        with b.at(0, 0, 1.68): b.blob(.17, "straw", 1.1, .2, 2); b.lathe([(.42, .04), (.04, .26)], "straw", 14)
    return b.done()


def puddle(x, y, h, r=1.3, seed=0, wet="damp"):
    """Rain standing in a hollow, with a dark wet margin. wet: "damp" on soil, None where the paving is dark already."""
    q = random.Random(seed + 91); spot = [(x, y, r * q.uniform(.9, 1.2), r * q.uniform(.5, .75), q.uniform(0, 3.1))]; zs = sorted(h(x + math.cos(k) * r * .6, y + math.sin(k) * r * .5) for k in range(7))
    if wet: blot("damp", spot, h, wet, .007, .5, .24, seed=seed)
    return blot("water_puddle", spot, h, "puddle", 0, .5, 0, seed=seed, level=zs[2] + .012)


def bound_stone(x, y, z=0.0, rz=Q / 2, h=1.9, seed=0, material="stone"):
    """Rough old standing stone, narrower and broken off at the top, mossy at the foot, bound twice with thick straw rope; on its face hangs a strip of yellow paper with a red spot, one corner curling away."""
    b = Build("bound_stone"); n, m = 40, 22; pw = lambda v: math.copysign(abs(v) ** .66, v); lump = lambda a, t, f, s: noise.noise(Vector((math.cos(a) * f, math.sin(a) * f, t * f * 1.7 + s)))

    def p(a, t, out=0.0):
        k = (1.16 - .42 * t) * (1 + .26 * lump(a, t, 1.5, seed * 3.7) + .12 * lump(a, t, 4.5, seed)) * math.sqrt(max(0.0, 1 - max(0.0, (t - .90) / .10) ** 2 * .6)); u = pw(math.cos(a)); return ((.52 * k + out) * u + .05 * t, (.30 * k + out) * pw(math.sin(a)), -.3 + t * (h + .3) + (.17 * u + .07 * lump(a, 0, 2.2, 1.7)) * max(0, t - .45) * 2)
    with b.at(x, y, z, rz):
        b.add([p(j * math.tau / n, i / m) for i in range(m + 1) for j in range(n)], [(i * n + j, i * n + (j + 1) % n, (i + 1) * n + (j + 1) % n, (i + 1) * n + j) for i in range(m) for j in range(n)] + [tuple(m * n + j for j in range(n))], material)
        for t, k in ((.40, 0), (.445, 2)): b.tube([p(a * math.tau / 30 + k, t + .010 * math.sin(a * 1.3 + k), .045) for a in range(31)], .055, "rope", 7)
        face = lambda px, pz: p(-Q + px / .50, (pz + .3) / (h + .3), .03)[1]; rows = (1.52, 1.30, 1.08, .86, .70); vs = [(s * .165 + .03, min(face(s * .165, pz), face(0, pz)) - (.15 if s > 0 and k == 4 else .012 * k), pz + (.06 if s > 0 and k == 4 else 0)) for k, pz in enumerate(rows) for s in (-1, 1)]
        b.add(vs, [f for k in range(4) for f in ((2 * k, 2 * k + 1, 2 * k + 3, 2 * k + 2), (2 * k + 2, 2 * k + 3, 2 * k + 1, 2 * k))], "talisman"); at = lambda v: min(vs[2][1], vs[3][1]) - .02 + (min(vs[0][1], vs[1][1]) - min(vs[2][1], vs[3][1])) * (v - 1.30) / .22
        b.add([(.03 + .085 * math.cos(a), at(1.34 + .085 * math.sin(a)), 1.34 + .085 * math.sin(a)) for a in (k * math.tau / 16 for k in range(16))], [tuple(range(16)), tuple(range(15, -1, -1))], "cloth_red")
        for k in range(9): a = k * math.tau / 9 + .3; q = p(a, .13, .05); b.stack.append(b.stack[-1] @ Matrix.Translation((q[0], q[1], .02))); b.blob(.13 + .03 * (k % 3), "moss", .45, .3, 1, k); b.stack.pop()
    return b.done()


def fungi(points, h, seed=0, size=.30, kinds=("fungus", "fungus_b")):
    """Clusters of poisonous toadstools, one large cap among small ones."""
    r, b = random.Random(seed + 91), Build("fungi")
    for x, y in points:
        m = r.choice(kinds)
        for k in range(r.randint(4, 8)):
            s = size * (r.uniform(.35, 1.0) if k else 1.7); px, py = x + r.gauss(0, size * 1.1) * bool(k), y + r.gauss(0, size * 1.1) * bool(k)
            if h(px, py) < h(x, y) - .4: continue  # over the edge of the bank
            with b.at(px, py, h(px, py) - .05, r.uniform(0, 6.3), s, r.uniform(-.24, .24), r.uniform(-.24, .24)):
                b.lathe([(.17, 0), (.12, .25), (.09, .75), (.10, .98)], "linen", 9); b.lathe([(.10, .90), (.40, .84), (.60, .76), (.66, .78), (.62, .92), (.46, 1.12), (.24, 1.25), (.02, 1.29)], m, 18)
                for _ in range(8 if s > .2 else 0):
                    a, q = r.uniform(0, 6.3), r.uniform(.05, .52)
                    with b.at(math.cos(a) * q, math.sin(a) * q, 1.28 - .95 * q * q): b.blob(r.uniform(.035, .07), "linen", .5, .1, 1)
    return b.done(block=False)


def thicket(spots, h, seed=0, dry=.25):
    """Brambles: arching canes with small leaves, dense at the heart. spots: (x, y, radius)."""
    r, b = random.Random(seed + 97), Build("shrub_briar")
    for x, y, R in spots:
        for _ in range(int(20 * R)):
            a, q = r.uniform(0, 6.3), R * .5 * math.sqrt(r.random()); px, py = x + math.cos(a) * q, y + math.sin(a) * q; a += r.gauss(0, .5); out, up = R * r.uniform(.4, 1.0), R * r.uniform(.35, .85); line = []
            for k in range(9): t = k / 8; cx, cy = px + math.cos(a) * out * t, py + math.sin(a) * out * t; line.append(Vector((cx, cy, h(cx, cy) - .03 + up * 4 * t * (1 - t) * (1.2 - .4 * t))))
            b.tube(line, [.018 - .0013 * k for k in range(9)], "root", 5, False)
            for p in line[1:]:
                for _ in range(3): c = r.uniform(0, 6.3); b.leaf(p, (math.cos(c), math.sin(c), r.uniform(-.1, .7)), r.uniform(.13, .24), r.uniform(.07, .12), "briar_b" if r.random() < dry else "briar", .3)
    bark(); return b.done(block=False)


def grave(x, y, z=0.0, rz=0.0, s=1.0, seed=0):
    """Low turfed mound, a small blank stone and a bowl of incense before it, burnt paper round it."""
    r = random.Random(seed + 14); b = Build("grave")
    with b.at(x, y, z, rz, s):
        n = 16; vs = [(1.25 * k * math.cos(a) * (1 + .07 * math.sin(3 * a + seed)), .92 * k * math.sin(a) * (1 + .05 * math.sin(2 * a + seed)), .50 * (1 - k ** 1.9) - .05) for k in (1, .8, .55, .3) for a in (j * math.tau / n for j in range(n))] + [(0, 0, .46)]
        b.add(vs, [(i * n + j, i * n + (j + 1) % n, (i + 1) * n + (j + 1) % n, (i + 1) * n + j) for i in range(3) for j in range(n)] + [(3 * n + j, 3 * n + (j + 1) % n, 4 * n) for j in range(n)], "moss", True)
        b.box(-1.62, -.24, -.1, -1.42, .24, .10, "stone_dark"); b.beam((-1.52, 0, .05), (-1.58 - .05 * (seed % 3), .03 * (seed % 2), .74), .36, .12, "stone")
        with b.at(-1.92, .02, 0): b.lathe([(.09, 0), (.14, .09), (.11, .12)], "clay", 10); [b.tube([(.03 * k, 0, .1), (.035 * k, .01 * k, .40)], .008, "cloth_red", 4) for k in (-1, 0, 1)]
        for _ in range(26):  # turf
            a, k = r.uniform(0, 6.3), math.sqrt(r.uniform(0, .95)); c = Vector((1.25 * k * math.cos(a), .92 * k * math.sin(a), .50 * (1 - k ** 1.9) - .05)); [b.leaf(c + Vector((r.gauss(0, .05), r.gauss(0, .05), 0)), (math.cos(e), math.sin(e), 1.6), r.uniform(.14, .26), .022, "grass" if r.random() < .7 else "straw", .5) for e in (r.uniform(0, 6.3) for _ in range(4))]
        for _ in range(9): a, d = r.uniform(0, 6.3), r.uniform(1.0, 1.7); c = Vector((math.cos(a) * d, math.sin(a) * d * .8, .03)); b.add([c, c + Vector((.12, .03, .01)), c + Vector((.10, .14, .02)), c + Vector((-.02, .11, 0))], [(0, 1, 2, 3)], "linen" if r.random() < .6 else "ash")
    return b.done()


# ---------------------------------------------------------------- temple ruins
def sculpt(name, build, voxel=.05, smooth_=6, x=0, y=0, z=0, rz=0.0, scale=1.0, material="jade"):
    """Fuses overlapping primitives into one carved surface."""
    b = Build(name + "_parts"); build(b); o = b.done(); m = o.modifiers.new("fuse", "REMESH"); m.mode, m.voxel_size, m.use_smooth_shade = "VOXEL", voxel, True; k = o.modifiers.new("soft", "SMOOTH"); k.factor, k.iterations = .5, smooth_
    dg = bpy.context.evaluated_depsgraph_get(); me = bpy.data.meshes.new_from_object(o.evaluated_get(dg)); bpy.data.objects.remove(o); me.materials.clear(); me.materials.append(mat(material)); me.transform(Matrix.Translation((x, y, z)) @ Matrix.Rotation(rz, 4, "Z") @ Matrix.Diagonal((scale, scale, scale, 1)))
    me.polygons.foreach_set("material_index", [0] * len(me.polygons)); n = bpy.data.objects.new(name, me); n["walk"], n["block"] = False, True; bpy.context.scene.collection.objects.link(n); return n


def ball(b, c, r, seg=3, tilt=0.0):
    """Ellipsoid with radii r at c."""
    import bmesh
    bm = bmesh.new(); bmesh.ops.create_icosphere(bm, subdivisions=seg, radius=1); t = Matrix.Rotation(tilt, 3, "X"); vs = [tuple(Vector(c) + t @ Vector((v.co.x * r[0], v.co.y * r[1], v.co.z * r[2]))) for v in bm.verts]; b.add(vs, [[v.index for v in f.verts] for f in bm.faces], "jade", True); bm.free()


def limb(b, pts, radii, n=14):
    b.tube(pts, radii, "jade", n)
    for p, r in zip(pts, radii if hasattr(radii, "__len__") else [radii] * len(pts)): ball(b, p, (r, r, r), 2)


def buddha(x, y, z=0.0, rz=0.0, s=1.0, plinth=(0, 0)):
    """Seated jade Buddha, 4.7 m tall at s=1, right hand raised, left in the lap; cracked flame halo behind, lotus throne below, on a plinth whose
    middle may lie elsewhere."""
    def body(b):
        ball(b, (0, .10, .42), (1.72, 1.05, .46)); limb(b, [(-.55, .35, .55), (-1.62, -.25, .42), (-.35, -.95, .36), (.55, -.92, .40)], [.50, .46, .34, .24]); limb(b, [(.55, .35, .55), (1.62, -.25, .42), (.35, -1.05, .52), (-.60, -.88, .56)], [.50, .46, .32, .20])
        ball(b, (0, .12, 1.25), (.86, .62, .80)); ball(b, (0, .06, 1.95), (1.02, .60, .72)); ball(b, (0, .10, 2.42), (1.12, .50, .34)); ball(b, (-.40, -.32, 2.05), (.42, .22, .30)); ball(b, (.40, -.32, 2.05), (.42, .22, .30))
        limb(b, [(1.05, .06, 2.36), (1.42, -.02, 1.50), (.86, -.66, 1.02), (.16, -.92, .98)], [.36, .31, .24, .17]); ball(b, (.05, -.95, .98), (.36, .22, .11))
        limb(b, [(-1.05, .06, 2.36), (-1.44, -.10, 1.55), (-1.18, -.80, 1.72), (-1.06, -.98, 2.12)], [.36, .31, .23, .15]); ball(b, (-1.04, -1.02, 2.36), (.20, .10, .24))
        for k in range(4): limb(b, [(-1.17 + .085 * k, -1.03, 2.50), (-1.18 + .09 * k, -1.05, 2.82 - .03 * abs(k - 1.4))], [.052, .042], 8)
        limb(b, [(-.88, -1.03, 2.34), (-.80, -1.08, 2.58)], [.06, .045], 8); limb(b, [(0, .05, 2.55), (0, .02, 3.05)], [.34, .30])
        ball(b, (0, -.02, 3.42), (.52, .54, .64)); ball(b, (0, -.16, 3.16), (.40, .40, .34)); ball(b, (0, .06, 3.60), (.565, .57, .55)); ball(b, (0, .08, 4.14), (.27, .27, .24))
        for q in (-1, 1): ball(b, (q * .55, .04, 3.32), (.085, .15, .30)); ball(b, (q * .55, .02, 3.05), (.07, .10, .12)); limb(b, [(q * .36, -.40, 3.50), (q * .20, -.53, 3.545), (q * .07, -.56, 3.50)], .035, 6); ball(b, (q * .20, -.49, 3.42), (.13, .07, .055))
        limb(b, [(0, -.55, 3.50), (0, -.63, 3.28)], [.045, .085], 8); ball(b, (0, -.545, 3.09), (.16, .06, .042)); ball(b, (0, -.50, 2.96), (.13, .08, .07)); ball(b, (0, -.56, 3.62), (.05, .04, .05))
        for i in range(7):  # robe folds from the left shoulder, and over the legs
            t = i / 6; limb(b, [(.80 - .25 * t, -.30, 2.52 - .20 * t), (.10 - .25 * t, -.62 - .02 * i, 1.98 - .30 * t), (-.74 + .02 * i, -.42, 1.52 - .16 * i)], .055, 6)
        for q in (-1, 1):
            for i in range(4): limb(b, [(q * (.35 + .32 * i), -.95 + .08 * i, .74 - .07 * i), (q * (.55 + .34 * i), -1.06 + .12 * i, .42), (q * (.50 + .36 * i), -1.02 + .12 * i, .12)], .06, 6)
            for i in range(4): limb(b, [(q * (1.22 + .06 * i), .10 - .1 * i, 2.1 - .22 * i), (q * (1.50 + .02 * i), -.18 - .05 * i, 1.75 - .16 * i)], .05, 6)
    sculpt("buddha", body, .040, 4, x, y, z + 1.25 * s, rz, s)
    b = Build("buddha_throne")
    with b.at(x + plinth[0], y + plinth[1], z, 0, s): b.prism([(-2.5, -2.3), (2.5, -2.3), (2.5, 2.3), (-2.5, 2.3)], -.3, .34, "stone_pale", "stone.block")
    with b.at(x, y, z, rz, s):
        b.lathe([(2.0, .34), (2.05, .50), (1.62, .60), (1.55, .74), (1.9, .86), (2.05, 1.22), (1.9, 1.27)], "jade_dark", 32)
        for ring, (n, r0, zz, up) in enumerate(((22, 1.72, .84, .42), (22, 1.62, .62, -.28))):
            for k in range(n):
                a = (k + .5 * ring) * math.tau / n; c = Vector((math.cos(a), math.sin(a), 0)); t = Vector((-c.y, c.x, 0)) * .27; p = c * r0 + Vector((0, 0, zz)); vs = [p - t * .8, p + c * .22 + Vector((0, 0, up * .5)) - t, p + c * .30 + Vector((0, 0, up)), p + c * .22 + Vector((0, 0, up * .5)) + t, p + t * .8, p + c * .36 + Vector((0, 0, up * .45))]; b.add(vs, [(0, 1, 5), (1, 2, 5), (2, 3, 5), (3, 4, 5), (4, 0, 5)], "jade")
        n = 40; edge = lambda a, k: ((1.95 * k) * math.cos(a) * (1 - .12 * max(0, math.sin(a))), 1.05 + 2.4 + (2.35 * k) * math.sin(a) + (.42 * k if abs(a - math.pi / 2) < .09 else 0))  # flame halo, a piece broken off the upper right
        ring = [(a, 1.0 + (.07 if j % 2 else 0)) for j, a in enumerate(-.55 + (math.pi + 1.1) * j / n for j in range(n + 1)) if not .72 < a < 1.12]; pts = [edge(a, k) for a, k in ring]; pts = [(px, pz) for px, pz in pts]
        front, back = [(px, 1.05, pz) for px, pz in pts], [(px, 1.36, pz) for px, pz in pts]; m = len(pts); centre = [(0, 1.05, 3.4), (0, 1.36, 3.4)]
        b.add(front + back + centre, [(i, i + 1, 2 * m) for i in range(m - 1)] + [(m + i + 1, m + i, 2 * m + 1) for i in range(m - 1)] + [(i, m + i, m + i + 1, i + 1) for i in range(m - 1)] + [(m - 1, 0, 2 * m), (0, m - 1, 2 * m)], "jade_dark")
        for k in (.90, .66): b.tube([(px, 1.0, pz) for px, pz in (edge(a, k) for a in (-.45 + (math.pi + .9) * j / 36 for j in range(37)))], .055, "jade", 6)
        for j in range(15): a = -.3 + (math.pi + .6) * j / 14; p, q = edge(a, .70), edge(a + .07, .87); b.tube([(p[0], 1.02, p[1]), (q[0], 1.0, q[1])], [.07, .02], "jade", 6)
    return b.done()


def fire_basin(x, y, z=0.0, flame="fire_gold", tall=1.7, seed=0, s=1.0):
    """Stone lotus basin with a great fire in it."""
    r = random.Random(seed + 2); b = Build("fire_basin")
    with b.at(x, y, z, 0, s):
        b.lathe([(.62, -.1), (.62, .12), (.34, .24), (.30, .50), (.52, .66), (.86, .86), (.92, 1.02), (.80, 1.02), (.62, .90)], "stone", 14); b.lathe([(.7, .90), (.5, .98)], "void", 12)
        tongues(b, 0, 0, .92, tall, .25, 13, seed, "green" if flame == "fire_green" else "flame")
        for i in range(6): a = i * 1.05; b.tube([(math.cos(a) * .6, math.sin(a) * .6, .98), (-math.cos(a) * .1, -math.sin(a) * .1, 1.2)], .05, "bark", 6)
        lamp(b, 0, 0, 1.6, "fire")
    return b.done()


def seal(x, y, z, r=2.3, crack="fire_green"):
    """Carved sealing disc in the floor: a lotus of two rows of petals between plain rings, split by glowing cracks."""
    b = Build("seal"); n = 48; petal = lambda lo, hi, w: [(s * w * k, -(lo + (hi - lo) * t)) for s, ks in ((1, 1), (-1, -1)) for t, k in ((0, .40), (.2, .80), (.42, 1.0), (.62, .86), (.82, .46), (1, 0))[::ks]]
    with b.at(x, y, z):
        b.lathe([(r, -.2), (r, .05)], "stone_dark", n); b.lathe([(r * .97, .05), (r * .97, .062), (r * .88, .062)], "stone_pale", n); b.lathe([(r * .86, .058), (r * .86, .066)], "stone", n); b.lathe([(r * .46, .066), (r * .46, .078)], "stone_pale", n); b.lathe([(r * .40, .078), (r * .40, .084)], "jade_dark", n)
        for k in range(24):
            with b.at(0, 0, 0, k * math.tau / 24):
                if k % 2: b.prism(petal(r * .56, r * .845, r * .085), .066, .076, "stone_dark", "stone_dark")
                else: b.prism(petal(r * .48, r * .84, r * .108), .066, .086, "stone_pale", "stone_dark"); b.prism(petal(r * .52, r * .76, r * .060), .086, .092, "stone")
        q = random.Random(5)
        for k in range(4):
            a = k * 1.7 + .5; p = Vector((0, 0)); aim = Vector((math.cos(a), math.sin(a))); path = [p]
            while path[-1].length < r * 1.15: aim = (aim + Vector((q.uniform(-.5, .5), q.uniform(-.5, .5)))).normalized(); path.append(path[-1] + aim * .34)
            for i, (p0, p1) in enumerate(zip(path, path[1:])): nrm = Vector((p0.y - p1.y, p1.x - p0.x)).normalized(); w0, w1 = .085 * (1 - i / len(path)) + .015, .085 * (1 - (i + 1) / len(path)) + .015; [b.add([(*(p0 - nrm * w0 * f), hh), (*(p1 - nrm * w1 * f), hh), (*(p1 + nrm * w1 * f), hh), (*(p0 + nrm * w0 * f), hh)], [(0, 1, 2, 3)], m) for f, hh, m in ((1.7, .096, "void"), (.75, .100, crack))]
    return b.done(walk=True, block=False)


def stupa(x, y, z=0.0, tiers=3, s=1.0, rz=0.0, broken=False):
    """Small monk's pagoda: square base, tiers with stone eaves, bulb finial."""
    b = Build("stupa")
    with b.at(x, y, z, rz, s):
        b.box(-.85, -.85, -.4, .85, .85, .28, "stone.block"); b.box(-.68, -.68, .28, .68, .68, .46, "stone_pale"); zz, w = .46, .50
        for k in range(tiers - (1 if broken else 0)):
            hh = .72 - .12 * k; b.box(-w, -w, zz, w, w, zz + hh, "stone"); b.stack.append(b.stack[-1] @ Matrix.Translation((0, 0, zz)) @ Matrix.Rotation(Q, 4, "X")); [b.prism([(-w * .36, .10), (w * .36, .10)] + [(w * .36 * math.cos(a * math.pi / 8), hh - .13 - w * .36 + w * .36 * math.sin(a * math.pi / 8)) for a in range(9)], w - .03, w + .012, "void") for _ in range(1) if k == 0]; b.stack.pop(); zz += hh; e = w + .26; b.add([(-e, -e, zz + .06), (e, -e, zz + .06), (e, e, zz + .06), (-e, e, zz + .06), (-w * .8, -w * .8, zz + .26), (w * .8, -w * .8, zz + .26), (w * .8, w * .8, zz + .26), (-w * .8, w * .8, zz + .26), (-w, -w, zz - .04), (w, -w, zz - .04), (w, w, zz - .04), (-w, w, zz - .04)], [(0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7), (4, 5, 6, 7), (0, 8, 9, 1), (1, 9, 10, 2), (2, 10, 11, 3), (3, 11, 8, 0)], "stone_pale"); zz += .24; w *= .80
        if not broken:
            with b.at(0, 0, zz): b.lathe([(.26, 0), (.30, .10), (.16, .18), (.24, .34), (.20, .48), (.08, .60), (.10, .68), (.01, .92)], "stone_pale", 14)
        else:
            with b.at(1.1, -.5, .1, .6, 1, .5, 1.2): b.lathe([(.26, 0), (.30, .10), (.16, .18), (.24, .34), (.20, .48), (.01, .82)], "stone_pale", 14)
    return b.done()


def stone_flight(x, y, z0, z1, width, rise=.165, run=.36, rz=0.0, seed=0, cheeks=True):
    """Broad old stair climbing towards +Y from (x, y, z0) to z1: cracked, shifted treads and heavy side walls. Returns its length."""
    r = random.Random(seed + 44); n = round((z1 - z0) / rise); rise = (z1 - z0) / n; b = Build("stair")
    with b.at(x, y, 0, rz):
        for i in range(n):
            zz = z0 + rise * (i + 1); px = -width / 2
            while px < width / 2 - .05:
                L = min(r.uniform(.9, 1.7), width / 2 - px); L = width / 2 - px if width / 2 - px - L < .4 else L; y0, top = run * i + r.uniform(-.02, .02), zz + r.uniform(-.018, .010); m = "stone_moss" if r.random() < .02 + .55 * (abs(px + L / 2) / width * 2) ** 5 else "stone_pale" if r.random() < .74 else "stone"
                b.box(px + .006, y0 + .055, z0 - .6, px + L - .006, run * (i + 1) + .06, top - .055, "stone_dark"); b.box(px + .010, y0, top - .055, px + L - .010, run * (i + 1) + .05, top, m); px += L
    b.done(walk=True, block=False); L = n * run
    if cheeks:
        c = Build("stair_wall")
        with c.at(x, y, 0, rz):
            for q in (-1, 1):
                a, e = q * (width / 2 + .30) - .30, q * (width / 2 + .30) + .30; vs = [(px, py, pz) for px in (a, e) for py, pz in ((-.5, z0 - .5), (L + .1, z0 - .5), (L + .1, z1 + .34), (L - .3, z1 + .34), (-.1, z0 + .42), (-.5, z0 + .42))]; c.add(vs, [(0, 1, 2, 3, 4, 5)[::-1], (6, 7, 8, 9, 10, 11), (5, 4, 10, 11), (4, 3, 9, 10), (3, 2, 8, 9), (0, 5, 11, 6), (1, 7, 8, 2)], "stone"); c.box(a - .12, -1.0, z0 - .5, e + .12, -.3, z0 + .72, "stone_pale"); c.box(a - .12, L - .3, z1 - .5, e + .12, L + .36, z1 + .72, "stone_pale")
        c.done()
    return L


def ivy(spots, z, fall=2.4, face=(0, -1), seed=0):
    """Creepers hanging down a wall that faces the given direction."""
    r = random.Random(seed + 37); b = Build("shrub_ivy"); out = Vector((*face, 0)); side = Vector((-out.y, out.x, 0))
    for x, y in spots:
        for _ in range(9):
            p = Vector((x, y, z)) + side * r.gauss(0, .75) + out * .05; L = fall * r.uniform(.3, 1); path = [p + out * .06 * k + side * .10 * math.sin(k * 1.3 + x) - Vector((0, 0, L * k / 7)) for k in range(8)]; b.tube(path, .014, "bark", 4, False)
            for q in path:
                for _ in range(6): a = r.uniform(0, 6.3); b.leaf(q + side * r.uniform(-.12, .12) + Vector((0, 0, r.uniform(-.15, .15))), out * .8 + Vector((math.cos(a) * .7, math.sin(a) * .7, -.5)), .19, .13, "leaf" if r.random() < .7 else "leaf_pale", .3)
    return b.done(block=False)


def glow(x, y, z, colour, watts=300, size=.4):
    """Real light for a painted fire: the flame itself stays dark enough to keep its colour. Unseen in reflections, where it would look like a second fire."""
    l = bpy.data.lights.new("glow", "POINT"); l.energy, l.color, l.shadow_soft_size = watts, colour, size; o = bpy.data.objects.new("glow", l); o.location = (x, y, z); o.visible_glossy = False; bpy.context.scene.collection.objects.link(o)


# ---------------------------------------------------------------- plague roots and black water
def bark():
    """Root skin: worn light ridges over near-black furrows (point attribute "crest"), moss where it faces the sky."""
    if bpy.data.materials.get("root"): return
    m = bpy.data.materials.new("root"); m.use_nodes = True; nt = m.node_tree; new, link = nt.nodes.new, nt.links.new; bsdf = nt.nodes["Principled BSDF"]
    crest, geo, sep, fine, big, ramp, green, mix, shade, grey, up = (new(f"ShaderNode{k}") for k in ("Attribute", "NewGeometry", "SeparateXYZ", "TexNoise", "TexNoise", "ValToRGB", "MapRange", "MixRGB", "MixRGB", "MapRange", "Math"))
    crest.attribute_name = "crest"; e = ramp.color_ramp.elements; e[0].position, e[0].color, e[1].position, e[1].color = .22, (.012, .006, .007, 1), .92, (.150, .098, .078, 1); k = ramp.color_ramp.elements.new(.55); k.color = (.062, .036, .032, 1); link(crest.outputs["Fac"], ramp.inputs[0])
    fine.inputs["Scale"].default_value, fine.inputs["Detail"].default_value, big.inputs["Scale"].default_value, big.inputs["Detail"].default_value = 7, 6, .8, 6
    for t in (fine, big): link(geo.outputs["Position"], t.inputs[0])
    link(geo.outputs["Normal"], sep.inputs[0]); up.operation = "MULTIPLY"; link(sep.outputs[2], up.inputs[0]); link(big.outputs["Fac"], up.inputs[1]); green.inputs["From Min"].default_value, green.inputs["From Max"].default_value, green.inputs["To Max"].default_value = .46, .56, .8; link(up.outputs[0], green.inputs["Value"]); link(green.outputs[0], mix.inputs[0]); link(ramp.outputs[0], mix.inputs[1]); mix.inputs[2].default_value = (.045, .062, .030, 1)
    grey.inputs["From Min"].default_value, grey.inputs["From Max"].default_value, grey.inputs["To Min"].default_value, grey.inputs["To Max"].default_value = .3, .7, .6, 1.4; link(fine.outputs["Fac"], grey.inputs["Value"]); shade.blend_type, shade.inputs[0].default_value = "MULTIPLY", 1; link(mix.outputs[0], shade.inputs[1]); link(grey.outputs[0], shade.inputs[2]); link(shade.outputs[0], bsdf.inputs["Base Color"]); bsdf.inputs["Roughness"].default_value = .62


def root(points, r0, r1, seed=0, hairs=8, veins=3, name="plague_root", block=True, strands=3, forks=2, step=.16):
    """Great old root along a curve: fibrous ridges and furrows that twist along it, thinner roots wound round it, forks, hanging rootlets, red sap in some furrows."""
    bark(); r = random.Random(seed + 88); b = Build(name); crest = []; look = Vector((.572, -.572, .588))

    def frame(line, r0, r1, tips=(1.6, 3.4)):
        c = [Vector(p) for p in smooth(line, step)]; m = len(c); out = []; k0 = r.uniform(0, 40)
        for i, p in enumerate(c):
            d = (c[min(i + 1, m - 1)] - c[max(i - 1, 0)]).normalized(); a = d.cross(Vector((0, 0, 1))); a = a.normalized() if a.length > .05 else Vector((1, 0, 0)); t = i / (m - 1); rad = r0 + (r1 - r0) * t ** .8
            rad *= 1 + .22 * noise.noise(Vector((i * step * .5, k0, 3))) + 1.3 * max(0, noise.noise(Vector((i * step * .8, k0, 0)))) ** 2
            for far, reach in ((i, tips[0]), (m - 1 - i, tips[1])): f = min(1, far * step / (reach * rad + .01)); rad *= max(.05, math.sqrt(1 - (1 - f) ** 2))
            out.append((p, a, a.cross(d), rad))
        return out, k0

    def skin(fr, k0, amp=.34):
        big = max(f[3] for f in fr); n = 96 if big > .9 else 68 if big > .4 else 40 if big > .16 else 18; K = 7 if big > .4 else 5; vs = []; mean = sum(f[3] for f in fr) / len(fr); phase = lambda s: 1.6 * noise.noise(Vector((s * .30, k0, 1)))
        for i, (p, a, u, rad) in enumerate(fr):
            s = i * step / mean
            for j in range(n):
                q = j * math.tau / n; w = q + .22 * s; g = .60 * abs(math.sin(.5 * K * w + phase(s))) ** .55 + (.27 * abs(math.sin(8.5 * w + 2 * noise.noise(Vector((s * .7, k0, 5))))) ** .7 + .13 * abs(math.sin(19 * w + 3 * noise.noise(Vector((s * 1.1, k0, 9))))) if n > 40 else .2)
                lump = noise.noise(Vector((math.cos(q) * 1.2, math.sin(q) * 1.2, s * .5 + k0))); vs.append(p + (a * math.cos(q) + u * math.sin(q)) * rad * (1 + amp * (g - .62) + .24 * lump)); crest.append(g)
        M = len(fr); b.add(vs, [(i * n + j, i * n + (j + 1) % n, (i + 1) * n + (j + 1) % n, (i + 1) * n + j) for i in range(M - 1) for j in range(n)] + [tuple(reversed(range(n))), tuple(range((M - 1) * n, M * n))], "root", True); return vs, n, K, phase, mean

    def wander(p, d, L, rad, sag, level=0):
        line = [p]; m = max(5, int(L / .16))
        for k in range(m): d = (d + Vector((r.uniform(-.3, .3), r.uniform(-.3, .3), r.uniform(-.2, .2) - sag))).normalized(); line.append(line[-1] + d * L / m)
        b.tube(line, [rad * (1 - k / (m + 1)) + .006 for k in range(m + 1)], "root", 7 if rad > .05 else 5); crest.extend([.6] * (len(b.v) - len(crest)))
        if level < 2 and L > .5:
            for _ in range(r.randint(1, 2)): k = r.randrange(m // 4, m - 1); wander(line[k], (d + Vector((r.uniform(-1, 1), r.uniform(-1, 1), -.2))).normalized(), L * r.uniform(.35, .6), rad * (1 - k / (m + 1)) * .7, sag, level + 1)
    main, k0 = frame(points, r0, r1); m = len(main); vs, n, K, phase, mean = skin(main, k0)
    for w in range(strands):  # thinner roots come out of the bark, wind round it and sink in again
        q0, tw = r.uniform(0, 6.3), r.uniform(.16, .40) * r.choice((-1, 1)); lo = r.randrange(0, max(1, m // 2)); hi = min(m, lo + r.randint(m // 4, m // 2 + 1)); line = []
        for i in range(lo, hi, 3): p, a, u, rad = main[i]; t = (i - lo) / max(1, hi - lo); q = q0 + tw * (i - lo) * step / max(mean, .2); line.append(p + (a * math.cos(q) + u * math.sin(q)) * rad * (.70 + .36 * math.sin(math.pi * t)))
        if len(line) > 3: rw = mean * r.uniform(.16, .30); skin(*frame(line, rw, rw * .7, (3, 5)))
    for w in range(forks):
        i = r.randrange(m // 6, max(m // 6 + 1, m * 5 // 6)); p, a, u, rad = main[i]; s = 1 if w % 2 else -1; go = (main[min(i + 4, m - 1)][0] - p).normalized(); d = (a * s + go * r.uniform(.5, 1.4)).normalized(); L = rad * r.uniform(5, 8) + 1.0; drop = min(p.z + .7, .40 * L) if p.z > .4 else .5; line = [p + d * L * t + Vector((0, 0, rad * .8 * math.sin(math.pi * t) - drop * t ** 2)) + a * (r.uniform(-.35, .35) * rad if 0 < t < 1 else 0) for t in (0, .15, .3, .45, .6, .8, 1)]
        skin(*frame(line, rad * r.uniform(.34, .48), rad * .05 + .015, (.5, 3))); crest.extend([.6] * (len(b.v) - len(crest))); end = (line[-1] - line[-2]).normalized(); [wander(line[-1 - k % 2], (end + Vector((r.uniform(-.7, .7), r.uniform(-.7, .7), r.uniform(-.4, .2)))).normalized(), L * r.uniform(.2, .4), rad * .05 + .012, .1, 1) for k in range(4)]
    crest.extend([.6] * (len(b.v) - len(crest)))
    for v in range(veins):  # sap glows in the deep furrows on the side we see
        L = r.randint(12, 34); lo = r.randrange(0, max(1, m - L)); path = []; mid = main[min(m - 1, lo + L // 2)]; want = math.atan2(mid[2].dot(look), mid[1].dot(look)) + r.uniform(-.8, .8); s = (lo + L // 2) * step / mean; j = round((.5 * K * (want + .22 * s) + phase(s)) / math.pi)
        for i in range(lo, min(m, lo + L)): s = i * step / mean; q = (2 * (math.pi * j - phase(s)) / K - .22 * s) % math.tau; x = q / math.tau * n; e = int(x); path.append(vs[i * n + e % n].lerp(vs[i * n + (e + 1) % n], x - e))
        w = .030 * (r0 + r1) ** .5; b.tube(path, [w * (.15 + .85 * max(0, math.sin(math.pi * k / (len(path) - 1))) ** .6) for k in range(len(path))], "ember_red" if v % 3 < 2 else "root_red", 6)
    crest.extend([.6] * (len(b.v) - len(crest)))
    for _ in range(hairs): i = r.randrange(m // 12, m - 1); p, a, u, rad = main[i]; s = r.choice((-1, 1)); wander(p + (a * s * .8 - u * .3) * rad * .8, (a * s + (main[min(i + 2, m - 1)][0] - p).normalized() * r.uniform(-.2, 1.2) - u * .2).normalized(), rad * r.uniform(2.5, 5) + .7, rad * .10 + .018, .16)
    o = b.done(block=block); o.data.attributes.new("crest", "FLOAT", "POINT").data.foreach_set("value", crest); return o


def creepers(starts, h, seed=0, long=4.0, r0=.085, keep=None):
    """Thin roots creeping over the ground, half sunk in it. starts: (x, y, heading); keep(x, y) stops them."""
    bark(); r = random.Random(seed + 61); b = Build("creepers")

    def go(x, y, a, L, rad, level):
        line = []; n = max(4, int(L / .22)); bend = r.uniform(-.1, .1)
        for k in range(n):
            if keep and not keep(x, y): break
            line.append((x, y, h(x, y) + rad * (1 - k / n) * .45 + .01)); a += bend + r.uniform(-.28, .28); x, y = x + math.cos(a) * .22, y + math.sin(a) * .22
            if level < 2 and k > 2 and r.random() < .11: go(x, y, a + r.choice((-1, 1)) * r.uniform(.5, 1.1), L * r.uniform(.3, .55), rad * (1 - k / n) * .7, level + 1)
        if len(line) > 3: b.tube(line, [rad * (1 - k / len(line)) + .008 for k in range(len(line))], "root", 7)
    for x, y, a in starts: go(x, y, a, long * r.uniform(.6, 1.3), r0 * r.uniform(.6, 1.4), 0)
    o = b.done(block=False); o.data.attributes.new("crest", "FLOAT", "POINT").data.foreach_set("value", [.68] * len(o.data.vertices)); return o


def broken_light(x, y, z, r=1.6, seed=0, colours=("heart_red", "heart_light"), tall=1.6):
    """A light above the water, mirrored and torn by the ripples: long uneven flecks, dense in the middle, each with a deeper rim."""
    b = Build("water_light"); s = r / 1.35; cell = .05 * s; [burning(c) for c in colours]; up, side = 1.6 * r * tall, 2.6 * r; n, m = int(side / cell), int(up * 1.25 / cell); cells = [(i, j) for i in range(-n, n) for j in range(-m, m)]

    def value(a, c, least):
        t = c / (r * tall); reach = .95 * math.exp(-(t / .70) ** 2) + .42 * math.exp(-((t + 1.15) / .60) ** 2); q = noise.noise(Vector((a * .75 + c * .25, c * 4.2, seed * 3.1 * s)) / s) * 1.25 + noise.noise(Vector((a * 2.1, c * 9.0, (seed * 5.7 + 4) * s)) / s) * .55; return reach - .52 * abs(a) / r - .22 * (a / r) ** 2 + q - least
    for layer, (colour, least) in enumerate(zip(colours, (.42, .74))): region(b, cells, cell, lambda a, c, k=least: value(a, c, k), lambda a, c, w, k=layer: .010 + .006 * k, colour)
    b.v = [Vector((x + (p.x - p.y) * R2, y + (p.x + p.y) * R2, z + p.z)) for p in b.v]; return b.done(block=False)


def lanterns_in_water(level, r=.27, tall=2.3, colours=("flame_tip", "flame_root")):
    """Mirrors every lantern whose image is seen on open water by hand, as long torn flecks; the true reflections, a scribble of dots, go. Call it last."""
    m = mat("lantern"); skin = m.node_tree.nodes["Principled BSDF"].inputs["Emission Strength"]; path, off, dim = (m.node_tree.nodes.new(k) for k in ("ShaderNodeLightPath", "ShaderNodeMath", "ShaderNodeMath")); off.operation, dim.operation = "SUBTRACT", "MULTIPLY"
    off.inputs[0].default_value, dim.inputs[0].default_value = 1, skin.default_value; [m.node_tree.links.new(a, c) for a, c in ((path.outputs["Is Glossy Ray"], off.inputs[1]), (off.outputs[0], dim.inputs[1]), (dim.outputs[0], skin))]
    bpy.context.view_layer.update(); scene, eyes = bpy.context.scene, bpy.context.evaluated_depsgraph_get(); out = Vector((.809 * R2, -.809 * R2, .588)); spots = []
    for x, y, z, kind in LAMPS:
        d = 1.376 * (z - level) * R2; p = Vector((x + d, y - d, level))
        if kind == "lantern" and z > level + .5: hit, at, *_ = scene.ray_cast(eyes, p + out * 90, -out); spots += [p] if hit and abs(at.z - level) < .2 else []
    for i, p in enumerate(spots): broken_light(p.x, p.y, level, r, i, colours, tall)


def sunk_paving(cells, h, seed=0, size=(1.25, .82), rz=0.0, keep=None):
    """What is left of a paved court in mud: a grid of slabs, some gone, the rest tipped a little and half under. cells: x0, y0, x1, y1 in the court's own frame."""
    r = random.Random(seed + 71); b = Build("paving"); x0, y0, x1, y1 = cells; w, d = size
    for j in range(int((y1 - y0) / d)):
        for i in range(int((x1 - x0) / w)):
            px, py = x0 + w * (i + .5 + .5 * (j % 2)), y0 + d * (j + .5); x, y = px * math.cos(rz) - py * math.sin(rz), px * math.sin(rz) + py * math.cos(rz); gone = noise.noise(Vector((px * .20, py * .20, seed))) + .4 * noise.noise(Vector((px * .8, py * .8, seed + 3)))
            if gone > .10 or keep and not keep(x, y): continue
            deep = max(0, gone + .12) * .5; a, c = w / 2 - .022, d / 2 - .022; cut = [r.uniform(.0, .10) if r.random() < .6 else r.uniform(.14, .32) for _ in range(4)]
            ring = [(-a + cut[0], -c), (a - cut[1], -c), (a, -c + cut[1] * .8), (a, c - cut[2] * .8), (a - cut[2], c), (-a + cut[3], c), (-a, c - cut[3] * .8), (-a, -c + cut[0] * .8)]
            with b.at(x, y, h(x, y) + .055 - deep + r.uniform(-.02, .02), rz + r.uniform(-.03, .03), 1, r.uniform(-.045, .045), r.uniform(-.045, .045)):
                m = weathered() + "_b" * (r.random() > .25); b.add([(p, q, -.2) for p, q in ring] + [(p, q, -.02) for p, q in ring] + [(p * .97, q * .955, 0) for p, q in ring], [(k + 8 * e, (k + 1) % 8 + 8 * e, (k + 1) % 8 + 8 * e + 8, k + 8 * e + 8) for e in (0, 1) for k in range(8)] + [tuple(range(16, 24))], m)
    return b.done(walk=True, block=False)


def balustrade(x, y, z=0.0, rz=0.0, bays=2, tilt=0.0, sink=0.0, seed=0):
    """Carved stone railing of a palace terrace, leaning and half buried."""
    r = random.Random(seed + 33); b = Build("balustrade"); L = 1.5
    with b.at(x, y, z - sink, rz, 1, tilt):
        for i in range(bays + 1):
            if i and i == bays and seed % 2: continue
            px = i * L; b.box(px - .13, -.13, 0, px + .13, .13, 1.02, "stone_pale")
            with b.at(px, 0, 1.02): b.lathe([(.13, 0), (.09, .05), (.15, .14), (.16, .26), (.09, .38), (.01, .44)], "stone_pale", 14)
        for i in range(bays):
            a, e = i * L + .13, (i + 1) * L - .13; b.box(a, -.06, .06, e, .06, .46, "stone"); b.box(a + .10, -.075, .14, e - .10, .075, .38, "stone_pale"); b.box(a, -.07, .70, e, .07, .84, "stone_pale"); b.box((a + e) / 2 - .10, -.05, .46, (a + e) / 2 + .10, .05, .70, "stone")
        b.box(-.3, -.22, -.3, bays * L + .3, .22, .06, "stone")
    return b.done()


def censer(x, y, z=0.0, rz=0.0, tip=0.0, s=1.0):
    """Bronze three-legged incense burner of a temple hall; tip lays it over."""
    b = Build("censer")
    with b.at(x, y, z, rz, s, tip):
        for k in range(3): a = k * 2.094 + .3; b.tube([(math.cos(a) * .52, math.sin(a) * .52, 0), (math.cos(a) * .46, math.sin(a) * .46, .30), (math.cos(a) * .50, math.sin(a) * .50, .62)], [.10, .085, .15], "bronze", 10)
        b.lathe([(.20, .50), (.62, .60), (.80, .86), (.82, 1.12), (.74, 1.26), (.90, 1.36), (.90, 1.44), (.76, 1.44), (.66, 1.22)], "bronze", 28); b.lathe([(.825, .98), (.835, 1.02), (.825, 1.06)], "gold", 28); b.lathe([(.64, 1.20), (.64, 1.21)], "void", 20)
        for q in (-1, 1): b.tube([(q * .84, 0, 1.36), (q * 1.02, 0, 1.52), (q * 1.02, 0, 1.86), (q * .80, 0, 1.94), (q * .72, 0, 1.70), (q * .78, 0, 1.42)], .055, "bronze", 8)
    return b.done()


def bubbles(points, z, seed=0, size=(.14, .5)):
    """Red blisters of miasma swelling out of the water."""
    r = random.Random(seed + 27); b = Build("miasma_bubbles")
    for x, y in points:
        for k in range(r.randint(1, 4)):
            s = r.uniform(*size) * (1 if k == 0 else .5); px, py = x + (r.uniform(-.6, .6) if k else 0), y + (r.uniform(-.6, .6) if k else 0); ball_(b, (px, py, z + s * .25), s, "blister"); b.tube([(px + math.cos(a) * s * 1.12, py + math.sin(a) * s * 1.12, z + .015) for a in (j * math.tau / 14 for j in range(15))], .025, "root_red", 4, False)
    return b.done(block=False)


def ball_(b, c, r, material, seg=3):
    import bmesh
    bm = bmesh.new(); bmesh.ops.create_icosphere(bm, subdivisions=seg, radius=r); b.add([tuple(Vector(c) + v.co) for v in bm.verts], [[v.index for v in f.verts] for f in bm.faces], material, True); bm.free()


def blister():
    """Glassy red skin lit from inside; call once per scene."""
    m = bpy.data.materials.new("blister"); m.use_nodes = True; nt = m.node_tree; p = nt.nodes["Principled BSDF"]; w = nt.nodes.new("ShaderNodeLayerWeight"); w.inputs[0].default_value = .35; ramp = nt.nodes.new("ShaderNodeValToRGB"); e = ramp.color_ramp.elements; e[0].color, e[1].color = (.20, .006, .008, 1), (.85, .10, .05, 1); nt.links.new(w.outputs["Facing"], ramp.inputs[0]); nt.links.new(ramp.outputs[0], p.inputs["Base Color"]); nt.links.new(ramp.outputs[0], p.inputs["Emission Color"]); p.inputs["Emission Strength"].default_value, p.inputs["Roughness"].default_value = .55, .08


def boarded(b, w, d, h, z=0.0, seed=0):
    """Planks nailed over a house's front door from inside and out; frame of the house: centre, front at -Y."""
    r = random.Random(seed + 66)
    for i in range(4): zz = z + .5 + i * .5; b.beam((-.95 + r.uniform(-.1, .1), -d / 2 - .20, zz + r.uniform(-.14, .14)), (.95 + r.uniform(-.1, .1), -d / 2 - .20, zz + r.uniform(-.14, .14)), .05, .17, "wood_grey" if i % 2 else "wood_pale")
    b.add([(-.16, -d / 2 - .25, z + 1.5), (.16, -d / 2 - .25, z + 1.5), (.16, -d / 2 - .25, z + 2.05), (-.16, -d / 2 - .25, z + 2.05)], [(0, 1, 2, 3)], "gold"); b.add([(-.04, -d / 2 - .255, z + 1.58), (.04, -d / 2 - .255, z + 1.58), (.04, -d / 2 - .255, z + 1.97), (-.04, -d / 2 - .255, z + 1.97)], [(0, 1, 2, 3)], "cloth_red")


def sunk_house(name, x, y, w, d, rz=0.0, eave=.35, rise=1.6, water=-.3, roll=0.0, pitch=0.0):
    """House under water to its eaves: only the tiled roof and the tops of the walls show."""
    b = Build(name); b.stack.append(Matrix.Translation((x, y, water + eave)) @ Matrix.Rotation(rz, 4, "Z") @ Matrix.Rotation(pitch, 4, "Y") @ Matrix.Rotation(roll, 4, "X")); b.box(-w / 2, -d / 2, -2.5, w / 2, d / 2, .05, "plaster"); roof(b, w + .8, d + 1.4, 0, rise, gable=0, lift=.08)
    b.stack.pop(); return b.done()


def gallery(points, z=.4, width=1.7, seed=0, rails=(), bed=-2.5):
    """Flood walk: planks on trestles tied up from what was at hand."""
    walkway(points, width, z, rails, seed, bed, worn=.10, posts=1.5); r = random.Random(seed); b = Build("trestle")
    for x, y in along(points, 2.6): h = z if not callable(z) else .3; b.beam((x - .7, y - .7, bed), (x + .7, y + .7, h - .15), .07, .08, "wood"); b.beam((x + .7, y - .7, bed), (x - .7, y + .7, h - .15), .07, .08, "wood_grey")
    return b.done()


def signal_roof(x, y, z):
    """Where people waited for help: mat, water jar, a white cloth on a pole."""
    b = Build("cloth_signal"); b.tube([(x, y, z), (x + .1, y, z + 2.6)], .04, "bamboo", 6); vs = [(x + .1 + .16 * i, y + .08 * math.sin(i * 1.3 + j), z + 2.5 - .85 * j - .05 * i) for j in (0, 1) for i in range(7)]; b.add(vs, [f for i in range(6) for f in ((i, i + 1, i + 8, i + 7), (i + 7, i + 8, i + 1, i))], "linen", True); return b.done()


def ease_(a, b, v):
    t = max(0.0, min(1.0, (v - a) / (b - a))); return t * t * (3 - 2 * t)


def bell_house(x, y, z=0.0):
    """Flood bell on the high terrace: tall open frame, small tiled roof, a great bronze bell hung low with its striking log."""
    b = Build("bell_house")
    with b.at(x, y, z):
        b.box(-1.75, -1.55, -.1, 1.75, 1.55, .24, "stone_pale.slab")
        for px in (-1.4, 1.4):
            for py in (-1.2, 1.2): b.box(px - .22, py - .22, .24, px + .22, py + .22, .36, "stone"); b.tube([(px, py, .36), (px * .90, py * .90, 4.1)], .12, "lacquer", 12)
        for q in (-1, 1): b.beam((-1.62, q * 1.09, 3.86), (1.62, q * 1.09, 3.86), .14, .20, "lacquer"); b.beam((q * 1.27, -1.42, 3.72), (q * 1.27, 1.42, 3.72), .14, .20, "lacquer"); b.beam((-1.34, q * 1.12, .95), (1.34, q * 1.12, .95), .07, .10, "lacquer") if q > 0 else None
        b.beam((0, -1.2, 3.78), (0, 1.2, 3.78), .20, .24, "wood"); b.tube([(0, 0, 2.46), (0, 0, 3.7)], .045, "iron", 8); bell(b, 0, 0, 2.46, .74); b.tube([(-2.05, -.1, 1.45), (-.82, -.05, 1.45)], .10, "wood_pale", 12); b.tube([(-1.8, -.1, 1.5), (-1.27, -.1, 3.7)], .02, "rope", 5); b.tube([(-1.02, -.05, 1.5), (-1.27, -.05, 3.7)], .02, "rope", 5)
        with b.at(0, 0, 4.02): roof(b, 4.0, 3.6, 0, 1.3, gable=.8, lift=.30, pitch=.22)
    lacquer(); return b.done()


def campfire(x, y, z=0.0, logs=True):
    """Logs burning in a ring of stones."""
    b = Build("campfire"); q = random.Random(int(x * 7 + y))
    for i in range(11):
        with b.at(x + math.cos(i * .571) * .56, y + math.sin(i * .571) * .56, z + .05, q.uniform(0, 6)): boulder(b, q.uniform(.13, .19), "stone_dark" if i % 3 else "stone", .8, i, 3, .4)
    for i in range(6): a = i * 1.047; b.tube([(x + math.cos(a) * .46, y + math.sin(a) * .46, z + .06), (x + math.cos(a) * .22, y + math.sin(a) * .22, z + .24), (x - math.cos(a) * .08, y - math.sin(a) * .08, z + .44)], [.06, .055, .04], "char" if i % 2 else "bark", 9)
    with b.at(x, y, z): b.lathe([(.42, .02), (.30, .09), (.05, .13)], burning("ember_red"), 18)
    lamp(b, x, y, z + .5, "fire"); crisp(b.done()); b = Build("campfire_flames"); tongues(b, x, y, z + .10, 1.15, .14, 9, int(x + y)); b.done(block=False)
    if logs:
        b = Build("campfire_seats")
        for a in (.6, 2.5):
            c = Vector((x + math.cos(a) * 1.35, y + math.sin(a) * 1.35, z + .15)); d = Vector((-math.sin(a), math.cos(a), 0)) * .7; b.tube([tuple(c - d), tuple(c + d)], [.17, .15], "bark", 12)
        b.done()
    glow(x + .2, y - .2, z + 1.1, (1.0, .45, .14), 260, .5)


def basket(b, x, y, z=0.0, r=0.28, h=0.42, fill="leaf_pale"):
    """Woven basket, heaped with fruit, greens or folded paper flowers."""
    q = random.Random(int(abs(x * 97 + y * 31)) % 9973); fill = {"gold": "persimmon", "cloth_red": "jujube", "cloth_pale": "radish"}.get(fill, fill)
    with b.at(x, y, z, q.uniform(0, 6)):
        prof = [(r * .5, 0)] + [(r * (.70 + .38 * (k / 13) ** .7) * (1.035 if k % 2 else .975), h * k / 13) for k in range(14)]; b.lathe(prof + [(r * 1.13, h), (r * 1.13, h + .035), (r * 1.01, h + .035), (r * .98, h * .72), (.01, h * .74)], "straw", 20)
        if fill and ("leaf" in fill or "petal" in fill):
            for k in range(46): a, d = q.uniform(0, 6.3), r * .75 * math.sqrt(q.random()); b.leaf((math.cos(a) * d, math.sin(a) * d, h * .84), (math.cos(a) * d / r, math.sin(a) * d / r, q.uniform(.35, .9)), r * q.uniform(.75, 1.15), r * .42, "leaf" if "leaf" in fill and k % 3 == 0 else fill, .35)
        elif fill:
            for n, d, up in ((12, .80, .96), (8, .52, 1.12), (4, .24, 1.22), (1, 0, 1.30)):
                for k in range(n):
                    a = k * math.tau / n + d * 7 + q.uniform(-.1, .1)
                    with b.at(math.cos(a) * d * r, math.sin(a) * d * r, h * .96 + (up - .96) * r * 1.7): b.blob(r * q.uniform(.21, .26), fill, .92, .05, 2)


kit.basket = basket  # stalls and baskets() of the kit use it too


def cart(x, y, z=0.0, rz=0.0, load="straw"):
    """Two-wheeled cart; the straw is one bound load with loose ends hanging out."""
    if load != "straw": return kit.cart(x, y, z, rz, load)
    b = Build("cart"); q = random.Random(int(abs(x * 13 + y * 7))); n, m = 30, 10
    with b.at(x, y, z, rz):
        for s in (-1, 1): wheel(b, 0, s * .62, .5); b.beam((-1.0, s * .42, .62), (2.0, s * .42, .52), .07, .09, "wood"); b.box(-1.0, s * .5 - .03, .66, 1.0, s * .5 + .03, 1.0, "wood_pale.plank")
        b.box(-1.0, -.5, .62, 1.0, .5, .68, "wood_pale.plank"); b.box(-1.03, -.5, .66, -.97, .5, 1.0, "wood_pale"); b.tube([(1.7, .42, .55), (1.7, .42, 0)], .035, "wood", 5)
        on = lambda a, t: Vector((math.cos(a), math.sin(a), 0)) * (1 + .10 * noise.noise(Vector((math.cos(a) * 1.6, math.sin(a) * 1.6, t * 2 + x)))) * math.cos(t * Q) ** .55; at = lambda a, t: (on(a, t).x * 1.14, on(a, t).y * (.50 + .16 * math.sin(min(1, t * 2.2) * math.pi)), .72 + .92 * math.sin(t * Q))
        b.add([at(j * math.tau / n, k / m) for k in range(m) for j in range(n)] + [(0, 0, 1.65)], [(k * n + j, k * n + (j + 1) % n, (k + 1) * n + (j + 1) % n, (k + 1) * n + j) for k in range(m - 1) for j in range(n)] + [((m - 1) * n + j, (m - 1) * n + (j + 1) % n, m * n) for j in range(n)], "straw", True)
        for _ in range(420): a, t = q.uniform(0, 6.3), q.random() ** 1.3; b.leaf(at(a, t), (math.cos(a) + q.uniform(-.7, .7), math.sin(a) + q.uniform(-.7, .7), q.uniform(-.7, .25)), q.uniform(.20, .42), .032, "straw" if q.random() < .75 else "leaf_pale", .5)
        for px in (-.42, .42): b.tube([(px, w_ * .70, .70 + .98 * math.sin(k * math.pi / 8) ** .7) for k, w_ in ((k, -math.cos(k * math.pi / 8)) for k in range(9))], .022, "rope", 6)
    return b.done()


def cargo(x, y, z=0.0, n=4):
    """Crates and tied rice sacks."""
    q = random.Random(int(x * 11 + y * 3)); b = Build("cargo")
    with b.at(x, y, z):
        for i in range(n): crate(b, (i % 2) * .85 + q.uniform(-.08, .08), (i // 2) * .85, 0, q.uniform(.62, .78), q.uniform(-.25, .25))
        crate(b, .4, .4, .70, .55, .4)
        for px, py, a, s in ((1.75, .15, .4, 1.0), (1.85, .95, 2.0, .9)):
            with b.at(px, py, 0, a, s, q.uniform(-.12, .12), q.uniform(-.12, .12)):
                n_, vs = 20, []; prof = ((.24, 0), (.37, .05), (.42, .20), (.40, .38), (.32, .52), (.17, .62), (.085, .67), (.10, .72), (.17, .80), (.13, .82))
                for k, (rad, zz) in enumerate(prof): vs += [(rad * f * math.cos(j * math.tau / n_) * 1.12, rad * f * math.sin(j * math.tau / n_) * .9, zz) for j in range(n_) for f in (1 + .10 * math.sin(j * math.tau / n_ * 5 + k) * (k > 3) + .12 * noise.noise(Vector((math.cos(j * math.tau / n_), math.sin(j * math.tau / n_), k * .4 + px))),)]
                b.add(vs, [(k * n_ + j, k * n_ + (j + 1) % n_, (k + 1) * n_ + (j + 1) % n_, (k + 1) * n_ + j) for k in range(len(prof) - 1) for j in range(n_)] + [tuple(reversed(range(n_))), tuple(range((len(prof) - 1) * n_, len(prof) * n_))], "sacking", True); b.lathe([(.095, .645), (.115, .67), (.095, .695)], "rope", 12)
    return b.done()
