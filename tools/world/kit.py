"""Procedural Jiangnan building kit for the painted locations (runs inside Blender).

World units are metres, Z up. The camera is orthographic, azimuth 45 degrees: +X runs to the
lower right of the picture, +Y to the upper right, so buildings show their -Y and +X sides.

Every object carries two flags used by export.py:
  walk   its upward faces are ground the party can stand on
  block  its geometry stops movement when it crosses knee-to-head height
"""
import math
import random

import bpy
from mathutils import Matrix, Vector, noise

RNG = random.Random(7)


# ---------------------------------------------------------------- materials
PALETTE = {
    "tile": ((0.055, 0.062, 0.070), 0.75), "tile_ridge": ((0.085, 0.092, 0.10), 0.7),
    "wood": ((0.115, 0.058, 0.032), 0.65), "wood_dark": ((0.055, 0.030, 0.020), 0.7),
    "wood_red": ((0.30, 0.050, 0.030), 0.55), "wood_pale": ((0.30, 0.19, 0.10), 0.75),
    "plaster": ((0.62, 0.60, 0.54), 0.9), "paper": ((0.95, 0.62, 0.28), 0.9),
    "stone": ((0.23, 0.24, 0.24), 0.85), "stone_dark": ((0.12, 0.13, 0.135), 0.85),
    "stone_pale": ((0.42, 0.42, 0.39), 0.8), "earth": ((0.16, 0.11, 0.065), 0.95),
    "grass": ((0.060, 0.105, 0.030), 0.95), "moss": ((0.070, 0.115, 0.040), 0.95),
    "leaf": ((0.055, 0.130, 0.035), 0.7), "leaf_pale": ((0.12, 0.19, 0.045), 0.7),
    "bamboo": ((0.10, 0.20, 0.05), 0.5), "bark": ((0.075, 0.052, 0.036), 0.9),
    "water": ((0.015, 0.045, 0.055), 0.08), "cloth_red": ((0.42, 0.030, 0.022), 0.8),
    "cloth_blue": ((0.035, 0.085, 0.20), 0.8), "cloth_pale": ((0.50, 0.42, 0.30), 0.9),
    "clay": ((0.105, 0.045, 0.028), 0.45), "iron": ((0.04, 0.04, 0.045), 0.45),
    "gold": ((0.52, 0.31, 0.07), 0.4), "straw": ((0.36, 0.25, 0.10), 0.95),
    "lantern": ((1.0, 0.20, 0.06), 0.6), "blossom": ((0.62, 0.22, 0.28), 0.8),
}
EMIT = {"lantern": 6.0, "paper": 1.6}


def mat(name):
    m = bpy.data.materials.get(name)
    if m:
        return m
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nt = m.node_tree
    bsdf = nt.nodes["Principled BSDF"]
    base = name.split(".")[0]
    colour, rough = PALETTE[base]
    bsdf.inputs["Roughness"].default_value = rough
    if base in EMIT:
        bsdf.inputs["Emission Color"].default_value = (*colour, 1)
        bsdf.inputs["Emission Strength"].default_value = EMIT[base]
    pattern = name.split(".")[1] if "." in name else None
    geo = nt.nodes.new("ShaderNodeNewGeometry")
    speck = nt.nodes.new("ShaderNodeTexNoise")
    speck.inputs["Scale"].default_value = 1.7
    speck.inputs["Detail"].default_value = 6
    nt.links.new(geo.outputs["Position"], speck.inputs["Vector"])
    ramp = nt.nodes.new("ShaderNodeMapRange")
    ramp.inputs["From Min"].default_value, ramp.inputs["From Max"].default_value = 0.3, 0.7
    ramp.inputs["To Min"].default_value, ramp.inputs["To Max"].default_value = 0.72, 1.28
    nt.links.new(speck.outputs["Fac"], ramp.inputs["Value"])
    mul = nt.nodes.new("ShaderNodeVectorMath")
    mul.operation = "SCALE"
    nt.links.new(ramp.outputs["Result"], mul.inputs["Scale"])
    if pattern:
        # paving and block courses: joints are real structure the painter must follow
        width, height, joint = {"flag": (1.1, 0.55, 0.018), "slab": (1.6, 0.8, 0.02), "block": (0.9, 0.36, 0.022),
                                "brick": (0.36, 0.18, 0.012), "plank": (2.4, 0.2, 0.012)}[pattern]
        brick = nt.nodes.new("ShaderNodeTexBrick")
        brick.offset = 0.5
        brick.inputs["Brick Width"].default_value, brick.inputs["Row Height"].default_value = width, height
        brick.inputs["Mortar Size"].default_value, brick.inputs["Scale"].default_value = joint, 1
        brick.inputs["Color1"].default_value = (*[c * 1.18 for c in colour], 1)
        brick.inputs["Color2"].default_value = (*[c * 0.78 for c in colour], 1)
        brick.inputs["Mortar"].default_value = (*[c * 0.28 for c in colour], 1)
        if pattern == "block":  # courses run along the wall, whatever its direction
            sep, comb, add = (nt.nodes.new(n) for n in ("ShaderNodeSeparateXYZ", "ShaderNodeCombineXYZ", "ShaderNodeMath"))
            nt.links.new(geo.outputs["Position"], sep.inputs[0])
            nt.links.new(sep.outputs[0], add.inputs[0]); nt.links.new(sep.outputs[1], add.inputs[1])
            nt.links.new(add.outputs[0], comb.inputs[0]); nt.links.new(sep.outputs[2], comb.inputs[1])
            nt.links.new(comb.outputs[0], brick.inputs["Vector"])
        else:
            nt.links.new(geo.outputs["Position"], brick.inputs["Vector"])
        nt.links.new(brick.outputs["Color"], mul.inputs[0])
    else:
        mul.inputs[0].default_value = colour
    nt.links.new(mul.outputs[0], bsdf.inputs["Base Color"])
    return m


# ---------------------------------------------------------------- mesh builder
class Build:
    """Collects primitives under a transform stack and emits one object."""

    def __init__(self, name):
        self.name, self.v, self.f, self.m, self.s, self.mats, self.stack = name, [], [], [], [], [], [Matrix()]

    def at(self, x=0, y=0, z=0, rz=0.0, scale=1.0, rx=0.0, ry=0.0):
        self.stack.append(self.stack[-1] @ Matrix.Translation((x, y, z)) @ Matrix.Rotation(rz, 4, "Z")
                          @ Matrix.Rotation(ry, 4, "Y") @ Matrix.Rotation(rx, 4, "X") @ Matrix.Diagonal((scale,) * 3 + (1,)))
        return self

    def __enter__(self):
        return self

    def __exit__(self, *_):
        self.stack.pop()

    def add(self, verts, faces, material, smooth=False):
        base, top = len(self.v), self.stack[-1]
        self.v += [top @ Vector(p) for p in verts]
        if material not in self.mats:
            self.mats.append(material)
        slot = self.mats.index(material)
        for face in faces:
            self.f.append([base + i for i in face]); self.m.append(slot); self.s.append(smooth)

    def box(self, x0, y0, z0, x1, y1, z1, material):
        v = [(x, y, z) for z in (z0, z1) for x, y in ((x0, y0), (x1, y0), (x1, y1), (x0, y1))]
        self.add(v, [(3, 2, 1, 0), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)], material)

    def beam(self, a, b, w, h, material):
        a, b = Vector(a), Vector(b)
        d = (b - a).normalized()
        side = d.cross(Vector((0, 0, 1)))
        side = side.normalized() if side.length > 1e-4 else Vector((1, 0, 0))
        up = side.cross(d).normalized()
        ring = [side * w / 2 * i + up * h / 2 * j for i, j in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
        self.add([a + r for r in ring] + [b + r for r in ring],
                 [(3, 2, 1, 0), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)], material)

    def tube(self, points, radii, material, n=8, caps=True):
        points = [Vector(p) for p in points]
        if not hasattr(radii, "__len__"):
            radii = [radii] * len(points)
        verts, faces = [], []
        ref = Vector((0, 0, 1)) if abs((points[-1] - points[0]).normalized().z) < 0.95 else Vector((1, 0, 0))
        for i, (p, r) in enumerate(zip(points, radii)):
            d = (points[min(i + 1, len(points) - 1)] - points[max(i - 1, 0)]).normalized()
            a = d.cross(ref).normalized(); b = a.cross(d)
            verts += [p + (a * math.cos(k * math.tau / n) + b * math.sin(k * math.tau / n)) * r for k in range(n)]
        for i in range(len(points) - 1):
            faces += [(i * n + k, i * n + (k + 1) % n, (i + 1) * n + (k + 1) % n, (i + 1) * n + k) for k in range(n)]
        if caps:
            faces += [tuple(reversed(range(n))), tuple(range((len(points) - 1) * n, len(points) * n))]
        self.add(verts, faces, material, True)

    def lathe(self, profile, material, n=16):
        """profile: (radius, z) from bottom to top"""
        verts = [(r * math.cos(k * math.tau / n), r * math.sin(k * math.tau / n), z) for r, z in profile for k in range(n)]
        faces = [(i * n + k, i * n + (k + 1) % n, (i + 1) * n + (k + 1) % n, (i + 1) * n + k)
                 for i in range(len(profile) - 1) for k in range(n)]
        faces += [tuple(reversed(range(n))), tuple(range((len(profile) - 1) * n, len(profile) * n))]
        self.add(verts, faces, material, True)

    def prism(self, poly, z0, z1, top, side=None):
        n = len(poly)
        if sum(poly[i][0] * poly[(i + 1) % n][1] - poly[(i + 1) % n][0] * poly[i][1] for i in range(n)) < 0:
            poly = poly[::-1]
        from mathutils.geometry import tessellate_polygon
        self.add([(x, y, z1) for x, y in poly], [t if _up(poly, t) else t[::-1] for t in tessellate_polygon([[Vector((x, y, 0)) for x, y in poly]])], top)
        self.add([(x, y, z0) for x, y in poly] + [(x, y, z1) for x, y in poly],
                 [(i, (i + 1) % n, n + (i + 1) % n, n + i) for i in range(n)], side or top)

    def blob(self, r, material, squash=1.0, rough=0.25, detail=2, seed=None):
        import bmesh
        bm = bmesh.new(); bmesh.ops.create_icosphere(bm, subdivisions=detail, radius=1)
        off = Vector((RNG.random() * 50, RNG.random() * 50, 0)) if seed is None else Vector((seed * 7.3, seed * 3.1, 0))
        verts = []
        for v in bm.verts:
            k = 1 + rough * noise.noise(v.co * 1.6 + off) * 1.8
            verts.append((v.co.x * r * k, v.co.y * r * k, v.co.z * r * k * squash))
        self.add(verts, [[v.index for v in f.verts] for f in bm.faces], material, detail > 2); bm.free()

    def leaf(self, p, direction, length, width, material, droop=0.2):
        p, d = Vector(p), Vector(direction).normalized()
        side = d.cross(Vector((RNG.uniform(-.3, .3), RNG.uniform(-.3, .3), 1))).normalized() * width / 2
        mid, tip = p + d * length * 0.5, p + d * length + Vector((0, 0, -droop * length))
        self.add([p, mid + side, tip, mid - side], [(0, 1, 2, 3)], material)

    def done(self, walk=False, block=True, collection=None):
        me = bpy.data.meshes.new(self.name)
        me.from_pydata(self.v, [], self.f); me.validate()
        for name in self.mats:
            me.materials.append(mat(name))
        me.polygons.foreach_set("material_index", self.m); me.polygons.foreach_set("use_smooth", self.s)
        me.update()
        o = bpy.data.objects.new(self.name, me)
        o["walk"], o["block"] = bool(walk), bool(block)
        (collection or bpy.context.scene.collection).objects.link(o)
        return o


def _up(poly, t):
    a, b, c = (poly[i] for i in t)
    return (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]) > 0


# ---------------------------------------------------------------- roofs
def roof(b, w, d, z, rise, gable=None, skirt=None, lift=0.38, pitch=0.25, tile="tile", ridge="tile_ridge"):
    """Tiled roof over a w x d eave rectangle centred on the origin, ridge along X.

    gable=0 plain gable, 0<gable<d/2 hip-and-gable, None full hip; skirt=s stops the slopes s metres in
    (the pent roof between storeys)."""
    hw, hd = w / 2, d / 2
    g = hd if gable is None else gable
    span = skirt or hd
    height = lambda s: rise * (s / span) ** 1.22
    up = lambda x, y: lift * (min(1, abs(x) / hw) ** 6) * (min(1, abs(y) / hd) ** 6)
    seg = max(3, int(span / 0.55))

    def rows(length, limit, place):
        n = max(3, round(length / pitch)); step = length / n; r = step * 0.30
        section = ((-step / 2, 0), (-r, 0.0), (-r * 0.7, r * 0.8), (0, r * 1.1), (r * 0.7, r * 0.8), (r, 0.0), (step / 2, 0))
        for i in range(n):
            c = -length / 2 + step * (i + 0.5); s1 = limit(c)
            if s1 < 0.06:
                continue
            verts = [place(c + dx, s1 * k / seg, dz) for k in range(seg + 1) for dx, dz in section]
            q = len(section)
            b.add(verts, [(k * q + j, k * q + j + 1, (k + 1) * q + j + 1, (k + 1) * q + j) for k in range(seg) for j in range(q - 1)], tile, True)
            x, y, zz = place(c, 0, 0)  # round drip tile and rafter end under every row
            nx, ny, _ = place(c, -0.05, 0)
            b.tube([(x, y, zz + r * 0.2), (nx, ny, zz + r * 0.1)], r * 1.25, ridge, 8)
            ix, iy, _ = place(c, 0.9, 0)
            b.beam((ix, iy, zz + 0.02), (x, y, zz - 0.07), 0.07, 0.07, "wood")

    hip = lambda x: hw - abs(x)
    for sgn in (-1, 1):
        rows(w, lambda c: min(span, hip(c)) if hip(c) < g else span,
             lambda c, s, dz, q=sgn: (c * -q, q * (hd - s), z + height(max(s, 0)) + dz + up(c, hd - s)))
        if g > 0:
            rows(d, lambda c: min(g, span, hd - abs(c)),
                 lambda c, s, dz, q=sgn: (q * (hw - s), c * q, z + height(max(s, 0)) + dz + up(hw - s, c)))
    under = 0.10  # boarded underside
    ring = [(-hw, -hd), (hw, -hd), (hw, hd), (-hw, hd)]
    if not skirt:
        b.add([(x, y, z - under + lift * 0.4) for x, y in ring] + [(-hw + g, 0, z + rise - 0.2), (hw - g, 0, z + rise - 0.2)],
              [(1, 0, 4, 5), (3, 2, 5, 4), (0, 3, 4), (2, 1, 5)], "wood_dark")
        xr = hw - g
        tail = 0.45 + rise * 0.09
        spine = [(-xr - 0.30, tail), (-xr - 0.12, tail * 0.62), (-xr + 0.25, 0.22), (-xr + 0.9, 0.05), (0, 0), (xr - 0.9, 0.05), (xr - 0.25, 0.22), (xr + 0.12, tail * 0.62), (xr + 0.30, tail)]
        for (x0, h0), (x1, h1) in zip(spine, spine[1:]):
            b.beam((x0, 0, z + rise + 0.12 + h0), (x1, 0, z + rise + 0.12 + h1), 0.20, 0.34, ridge)
        if 0 <= g < hd:  # gable triangle, set back under the slope
            for q in (-1, 1):
                x = q * (xr - 0.18); hg = height(g)
                y = hd - g
                b.add([(x, -y, z + hg), (x, y, z + hg), (x, 0, z + rise)], [(0, 1, 2), (2, 1, 0)], "plaster" if g == 0 else "wood")
                for sy in (-1, 1):
                    prev = None
                    for k in range(7):
                        s = g + (hd - g) * k / 6; p = (q * xr, sy * (hd - s), z + height(s) + 0.12)
                        if prev:
                            b.beam(prev, p, 0.17, 0.22, ridge)
                        prev = p
    reach = min(g, span)
    if reach > 0.05:
        for qx in (-1, 1):
            for qy in (-1, 1):
                prev = None
                for k in range(8):
                    s = reach * (1 - k / 7) - (0.28 if k == 7 else 0)
                    x, y = qx * (hw - s), qy * (hd - s)
                    p = (x, y, z + height(max(s, 0)) + up(x, y) + 0.10 + (0.22 if k == 7 else 0))
                    if prev:
                        b.beam(prev, p, 0.15, 0.20, ridge)
                    prev = p


# ---------------------------------------------------------------- architecture
def lattice(b, x0, x1, z0, z1, y, lit=True, frame="wood", door=False):
    """Paper-backed lattice panel in the XZ plane at y, facing -Y."""
    b.box(x0, y, z0, x1, y + 0.03, z1, "paper" if lit else "wood_dark")
    for x in (x0, x1):
        b.box(x - 0.04, y - 0.05, z0, x + 0.04, y + 0.04, z1, frame)
    sill = z0 + (z1 - z0) * (0.38 if door else 0.12)
    b.box(x0, y - 0.05, z0, x1, y + 0.04, sill, frame)
    b.box(x0, y - 0.05, z1 - 0.07, x1, y + 0.04, z1, frame)
    nx, nz = max(2, round((x1 - x0) / 0.17)), max(2, round((z1 - sill) / 0.24))
    for i in range(1, nx):
        x = x0 + (x1 - x0) * i / nx
        b.box(x - 0.012, y - 0.03, sill, x + 0.012, y, z1, frame)
    for i in range(1, nz):
        zz = sill + (z1 - sill) * i / nz
        b.box(x0, y - 0.03, zz - 0.012, x1, y, zz + 0.012, frame)


def storey(b, w, d, z, h, bays, open_bay=None, lit=True, frame="wood"):
    """One timber storey: columns, tie beams and lattice panels on all four sides."""
    for side, length, off in ((0, w, d / 2), (1, d, w / 2), (2, w, d / 2), (3, d, w / 2)):
        n = bays if side % 2 == 0 else max(2, round(bays * d / w))
        with b.at(rz=side * math.pi / 2):
            for i in range(n + 1):
                x = -length / 2 + length * i / n
                b.tube([(x, -off, z), (x, -off, z + h)], 0.13, frame, 10)
            b.box(-length / 2, -off - 0.07, z + h - 0.26, length / 2, -off + 0.07, z + h - 0.02, frame)
            for i in range(n):
                x0, x1 = -length / 2 + length * i / n + 0.13, -length / 2 + length * (i + 1) / n - 0.13
                if side == 0 and i == open_bay:
                    b.box(x0, -off + 1.2, z, x1, -off + 1.25, z + h - 0.26, "paper")
                    b.box(x0, -off, z + h - 0.62, x1, -off + 0.05, z + h - 0.26, frame)
                    continue
                panels = max(1, round((x1 - x0) / 0.75))
                for k in range(panels):
                    a, c = x0 + (x1 - x0) * k / panels, x0 + (x1 - x0) * (k + 1) / panels
                    lattice(b, a, c, z, z + h - 0.26, -off, lit and (side + i + k) % 3 != 1, frame, door=side == 0)
    b.box(-w / 2 + 0.1, -d / 2 + 0.1, z + h - 0.08, w / 2 - 0.1, d / 2 - 0.1, z + h, "wood_dark")


def railing(b, w, d, z, h=0.75, sides=(0, 1, 2, 3), frame="wood_red"):
    for side in sides:
        length, off = (w, d / 2) if side % 2 == 0 else (d, w / 2)
        with b.at(rz=side * math.pi / 2):
            n = max(2, round(length / 1.3))
            for i in range(n + 1):
                x = -length / 2 + length * i / n
                b.box(x - 0.05, -off - 0.05, z, x + 0.05, -off + 0.05, z + h + 0.12, frame)
            for zz in (0.12, h * 0.55, h):
                b.box(-length / 2, -off - 0.03, z + zz - 0.03, length / 2, -off + 0.03, z + zz + 0.03, frame)
            for i in range(int(length / 0.22)):
                x = -length / 2 + 0.11 + i * 0.22
                b.box(x - 0.012, -off - 0.012, z + 0.12, x + 0.012, -off + 0.012, z + h * 0.55, frame)


def lantern(b, x, y, z, r=0.17, drop=0.25):
    b.tube([(x, y, z + drop), (x, y, z)], 0.012, "iron", 4)
    with b.at(x, y, z - r * 1.25):
        b.lathe([(r * 0.45, -r * 1.15), (r * 0.9, -r * 0.7), (r, 0), (r * 0.9, r * 0.7), (r * 0.45, r * 1.15)], "lantern", 12)
        b.lathe([(r * 0.5, r * 1.1), (r * 0.5, r * 1.28)], "gold", 10); b.lathe([(r * 0.5, -r * 1.28), (r * 0.5, -r * 1.1)], "gold", 10)
        b.tube([(0, 0, -r * 1.3), (0, 0, -r * 2.2)], 0.022, "cloth_red", 5)


def podium(name, x, y, w, d, h, rz=0.0, steps=(), step_w=2.6, top="stone_pale.slab"):
    """Stone base with stairs. steps: sides 0..3 = -Y,+X,+Y,-X, or (side, offset)."""
    b = Build(name + "_base")
    with b.at(x, y, 0, rz):
        b.prism([(-w / 2, -d / 2), (w / 2, -d / 2), (w / 2, d / 2), (-w / 2, d / 2)], 0, h, top, "stone.block")
        n = max(1, round(h / 0.16))
        for item in steps:
            side, off = item if isinstance(item, tuple) else (item, 0)
            reach = d / 2 if side % 2 == 0 else w / 2
            with b.at(rz=side * math.pi / 2):
                for i in range(n):
                    top_z = h * (n - i - 0.0) / (n + 1) if n > 1 else h / 2
                    b.box(off - step_w / 2, -reach - 0.30 * (i + 1), 0, off + step_w / 2, -reach - 0.30 * i, top_z, "stone_pale")
                for q in (-1, 1):
                    e = off + q * (step_w / 2 + 0.14)
                    b.add([(e - .14, -reach, 0), (e + .14, -reach, 0), (e + .14, -reach - .3 * n - .1, 0), (e - .14, -reach - .3 * n - .1, 0),
                           (e - .14, -reach, h), (e + .14, -reach, h), (e + .14, -reach - .3 * n - .1, .12), (e - .14, -reach - .3 * n - .1, .12)],
                          [(4, 7, 6, 5), (0, 4, 5, 1), (1, 5, 6, 2), (2, 6, 7, 3), (3, 7, 4, 0)], "stone")
    return b.done(walk=True, block=False)


def inn(x, y, w=9.5, d=7.0, rz=0.0, base=0.55, bays=5, sign=True):
    """Two-storey timber inn: podium, open middle bay, pent roof, balcony, hip-and-gable roof, lanterns."""
    podium("inn", x, y, w + 2.2, d + 2.2, base, rz, steps=(0,), step_w=3.0)
    b = Build("inn")
    h1, h2 = 3.0, 2.5
    with b.at(x, y, base, rz):
        storey(b, w, d, 0, h1, bays, open_bay=bays // 2)
        roof(b, w + 2.9, d + 2.9, h1 - 0.05, 0.95, skirt=1.55, lift=0.42)
        storey(b, w - 0.9, d - 0.9, h1 + 0.75, h2, bays, lit=True)
        railing(b, w + 0.35, d + 0.35, h1 + 0.72)
        roof(b, w + 1.9, d + 1.9, h1 + 0.75 + h2, 2.6, gable=1.7, lift=0.62)
        for i in range(bays + 1):
            lantern(b, -w / 2 + w * i / bays, -d / 2 - 0.75, h1 - 0.42)
        for q in (-1, 1):
            lantern(b, q * (w / 2 + 0.6), -d / 2 - 0.5, h1 + 2.6, 0.2)
        if sign:
            b.box(-1.1, -d / 2 - 0.28, h1 - 0.95, 1.1, -d / 2 - 0.2, h1 - 0.42, "wood_dark")
            b.box(-1.0, -d / 2 - 0.30, h1 - 0.88, 1.0, -d / 2 - 0.27, h1 - 0.49, "gold")
    return b.done()


def hall(name, x, y, w, d, rz=0.0, base=0.6, h=3.2, bays=3, rise=2.4, gable=1.4, frame="wood_red", steps=(0,), lit=True, eave=1.1, open_bay=None):
    podium(name, x, y, w + 2.4, d + 2.4, base, rz, steps=steps)
    b = Build(name)
    with b.at(x, y, base, rz):
        storey(b, w, d, 0, h, bays, open_bay=open_bay, lit=lit, frame=frame)
        roof(b, w + eave * 2, d + eave * 2, h, rise, gable=gable, lift=0.55)
    return b.done()


def house(name, x, y, w, d, rz=0.0, h=2.9, rise=1.5, door=0, windows=True, lit=True):
    """White-walled gable cottage with a plank door."""
    b = Build(name)
    with b.at(x, y, 0, rz):
        b.box(-w / 2, -d / 2, 0, w / 2, d / 2, h, "plaster"); b.box(-w / 2 - .04, -d / 2 - .04, 0, w / 2 + .04, d / 2 + .04, 0.45, "stone.block")
        with b.at(door, -d / 2 - 0.02):
            b.box(-0.62, -0.10, 0, 0.62, 0.05, 2.15, "wood_dark"); b.box(-0.52, -0.13, 0.05, -0.02, -0.08, 2.05, "wood"); b.box(0.02, -0.13, 0.05, 0.52, -0.08, 2.05, "wood")
        if windows:
            for wx in (door - 1.9, door + 1.9):
                if abs(wx) < w / 2 - 0.6:
                    lattice(b, wx - 0.5, wx + 0.5, 1.05, 2.0, -d / 2 - 0.06, lit)
            with b.at(rz=math.pi / 2):
                lattice(b, -0.5, 0.5, 1.15, 2.05, -w / 2 - 0.06, lit)
        roof(b, w + 0.7, d + 1.3, h - 0.05, rise, gable=0, lift=0.10)
    return b.done()


def plaster_wall(points, h=2.4, th=0.34, name="wall", closed=False):
    """White garden wall with stone foot and tiled coping along a polyline."""
    b = Build(name)
    pts = list(points) + ([points[0]] if closed else [])
    for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
        length = math.hypot(x1 - x0, y1 - y0)
        with b.at(x0, y0, 0, math.atan2(y1 - y0, x1 - x0)):
            b.box(-th / 2, -th / 2, 0, length + th / 2, th / 2, h, "plaster"); b.box(-th / 2 - .05, -th / 2 - .05, 0, length + th / 2 + .05, th / 2 + .05, 0.35, "stone.block")
            coping(b, length, h, th)
    return b.done()


def coping(b, length, h, th):
    with b.at(length / 2, 0, h):
        roof(b, length + th + 0.1, th + 0.62, 0, 0.30, gable=0, lift=0, pitch=0.2)


def moon_gate(x, y, rz=0.0, w=3.6, h=3.0, r=1.05, th=0.36, name="moon_gate"):
    """Wall section with a round opening, wide enough to walk through."""
    b = Build(name)
    n, cz = 32, r * 0.92
    circle = [(r * math.cos(a), cz + r * math.sin(a)) for a in (math.tau * k / n - math.pi / 2 for k in range(n))]
    circle = [(cx, max(z, 0.0)) for cx, z in circle]
    outer = []
    for cx, z in circle:
        dx, dz = cx, z - cz
        t = min((w / 2) / abs(dx) if abs(dx) > 1e-6 else 1e9, ((h - cz) / dz if dz > 1e-6 else (cz / -dz if dz < -1e-6 else 1e9)))
        outer.append((dx * t, cz + dz * t))
    with b.at(x, y, 0, rz):
        for q in (-1, 1):
            verts = [(cx, q * th / 2, z) for cx, z in circle] + [(ox, q * th / 2, z) for ox, z in outer]
            faces = [(k, (k + 1) % n, n + (k + 1) % n, n + k) for k in range(n)]
            b.add(verts, faces if q > 0 else [f[::-1] for f in faces], "plaster")
        rim = [(cx * 1.0, z) for cx, z in circle]
        for (ax, az), (bx, bz) in zip(rim, rim[1:] + rim[:1]):
            if az > 0.02 or bz > 0.02:
                b.beam((ax, 0, az), (bx, 0, bz), 0.16, th + 0.16, "stone_pale") if False else b.add(
                    [(ax, -th / 2 - .06, az), (bx, -th / 2 - .06, bz), (bx, th / 2 + .06, bz), (ax, th / 2 + .06, az),
                     (ax * 1.13, -th / 2 - .06, cz + (az - cz) * 1.13), (bx * 1.13, -th / 2 - .06, cz + (bz - cz) * 1.13),
                     (bx * 1.13, th / 2 + .06, cz + (bz - cz) * 1.13), (ax * 1.13, th / 2 + .06, cz + (az - cz) * 1.13)],
                    [(0, 1, 2, 3), (3, 2, 1, 0), (0, 4, 5, 1), (1, 5, 4, 0), (3, 2, 6, 7), (7, 6, 2, 3)], "stone_pale")
        b.box(-w / 2, -th / 2, h - 0.02, w / 2, th / 2, h + 0.1, "plaster")
        with b.at(-w / 2):
            coping(b, w, h + 0.1, th)
    return b.done()


def arch_bridge(x, y, rz, span, width=2.6, rise=1.7, z=0.0, name="bridge"):
    """Stone arch bridge along X, stepped deck, parapets. Deck is walkable."""
    n = 22
    top = lambda t: z + rise * math.sin(math.pi * t) ** 0.85
    deck = Build(name + "_deck")
    with deck.at(x, y, 0, rz):
        for i in range(n):
            t0, t1 = i / n, (i + 1) / n
            zz = top((t0 + t1) / 2)
            deck.box(-span / 2 + span * t0, -width / 2, zz - 0.35, -span / 2 + span * t1, width / 2, zz, "stone_pale")
    deck.done(walk=True, block=False)
    b = Build(name)
    with b.at(x, y, 0, rz):
        inner = span * 0.30
        for q in (-1, 1):
            yy = q * width / 2
            verts, faces, m = [], [], 26
            for i in range(m + 1):
                t = i / m; px = -span / 2 + span * t
                low = z - 1.6 if abs(px) > inner else z - 1.6 + math.sqrt(max(0, 1 - (px / inner) ** 2)) * (rise + 1.05)
                verts += [(px, yy, low), (px, yy, max(top(t), low + 0.05) - 0.02)]
            faces = [(2 * i, 2 * i + 2, 2 * i + 3, 2 * i + 1) for i in range(m)]
            b.add(verts, faces + [f[::-1] for f in faces], "stone.block")
            for i in range(9):
                t = i / 8; px = -span / 2 + span * t; pz = top(t)
                b.box(px - 0.10, yy - 0.10, pz - 0.05, px + 0.10, yy + 0.10, pz + 0.78, "stone_pale")
                b.box(px - 0.13, yy - 0.13, pz + 0.78, px + 0.13, yy + 0.13, pz + 0.90, "stone")
                if i < 8:
                    t2 = (i + 1) / 8
                    b.beam((px, yy, pz + 0.36), (-span / 2 + span * t2, yy, top(t2) + 0.36), 0.12, 0.42, "stone_pale")
        arch = [(inner * math.cos(math.pi * k / 16), z - 1.6 + math.sin(math.pi * k / 16) * (rise + 1.05)) for k in range(17)]
        b.add([(ax, q * width / 2, az) for ax, az in arch for q in (-1, 1)], [(2 * k, 2 * k + 1, 2 * k + 3, 2 * k + 2) for k in range(16)], "stone_dark")
    return b.done()


def plank_bridge(x, y, rz, span, width=1.8, z=0.05, rails=True, name="plank_bridge"):
    d = Build(name + "_deck")
    with d.at(x, y, 0, rz):
        n = int(span / 0.3)
        for i in range(n):
            px = -span / 2 + span * i / n
            d.box(px + 0.01, -width / 2 + RNG.uniform(-.05, .05), z - 0.07, px + span / n - 0.01, width / 2 + RNG.uniform(-.05, .05), z + RNG.uniform(-.01, .01), "wood_pale")
    d.done(walk=True, block=False)
    b = Build(name)
    with b.at(x, y, 0, rz):
        for q in (-1, 1):
            for i in range(int(span / 1.6) + 1):
                px = -span / 2 + min(span, i * 1.6)
                b.tube([(px, q * width / 2, z - 1.8), (px, q * width / 2, z + (0.85 if rails else 0.1))], 0.07, "wood", 7)
            if rails:
                b.beam((-span / 2, q * width / 2, z + 0.78), (span / 2, q * width / 2, z + 0.78), 0.08, 0.08, "wood")
                b.beam((-span / 2, q * width / 2, z + 0.4), (span / 2, q * width / 2, z + 0.4), 0.05, 0.05, "wood")
    return b.done()


def stairs(x, y, rz, width, n, z_top, rise=0.17, run=0.32, name="stairs", material="stone_pale"):
    """Flight going down along -Y (before rotation) from z_top."""
    b = Build(name)
    with b.at(x, y, 0, rz):
        for i in range(n):
            zz = z_top - rise * (i + 1)
            b.box(-width / 2, -run * (i + 1), zz - 1.6, width / 2, -run * i, zz, material)
    return b.done(walk=True, block=False)


def ground(name, poly, z=0.0, depth=1.8, top="stone.flag", side="stone.block"):
    b = Build(name)
    b.prism(poly, z - depth, z, top, side)
    return b.done(walk=True, block=False)


def patch(name, poly, z, material, walk=True):
    """Thin surface layer (lawn, dirt path) a hair above the ground."""
    b = Build(name)
    b.prism(poly, z - 0.02, z, material)
    return b.done(walk=walk, block=False)


def water(z, size=90, name="water"):
    b = Build(name)
    b.add([(-size, -size, z), (size, -size, z), (size, size, z), (-size, size, z)], [(0, 1, 2, 3)], "water")
    return b.done(block=False)


# ---------------------------------------------------------------- props
def well(x, y, z=0.0):
    b = Build("well")
    with b.at(x, y, z):
        b.lathe([(0.95, 0), (0.95, 0.12), (0.72, 0.12), (0.66, 0.72), (0.74, 0.78), (0.74, 0.90), (0.50, 0.90), (0.48, 0.2)], "stone_pale", 8)
        b.lathe([(0.45, 0.30), (0.45, 0.31)], "water", 12)
        b.tube([(0.55, 0.62, 0.9), (0.55, 0.62, 1.05)], 0.05, "wood", 6)
    return b.done()


def jar(b, x, y, z=0.0, r=0.34, h=0.8, cloth=True):
    with b.at(x, y, z):
        b.lathe([(r * 0.62, 0), (r * 0.9, h * 0.25), (r, h * 0.55), (r * 0.86, h * 0.82), (r * 0.55, h * 0.92), (r * 0.60, h)], "clay", 14)
        if cloth:
            b.lathe([(r * 0.68, h * 0.9), (r * 0.62, h * 1.02), (r * 0.2, h * 1.1)], "cloth_red", 12)


def jars(x, y, cols=3, rows=2, z=0.0, stack=True):
    b = Build("jars")
    with b.at(x, y, z, RNG.uniform(-.2, .2)):
        for i in range(cols):
            for j in range(rows):
                jar(b, i * 0.72 + RNG.uniform(-.05, .05), j * 0.72 + RNG.uniform(-.05, .05), 0, RNG.uniform(.30, .36), RNG.uniform(.72, .88))
        if stack:
            for i in range(cols - 1):
                jar(b, 0.36 + i * 0.72, 0.36, 0.84, 0.28, 0.62)
    return b.done()


def crate(b, x, y, z, s, rz=0.0):
    with b.at(x, y, z, rz):
        b.box(-s / 2, -s / 2, 0, s / 2, s / 2, s * 0.8, "wood_pale.plank")
        for i in (-1, 1):
            for j in (-1, 1):
                b.box(i * s / 2 - .035, j * s / 2 - .035, 0, i * s / 2 + .035, j * s / 2 + .035, s * .82, "wood")


def cargo(x, y, z=0.0, n=4):
    b = Build("cargo")
    with b.at(x, y, z):
        for i in range(n):
            crate(b, (i % 2) * 0.85 + RNG.uniform(-.08, .08), (i // 2) * 0.85, 0, RNG.uniform(.62, .78), RNG.uniform(-.25, .25))
        crate(b, 0.4, 0.4, 0.62, 0.55, 0.4)
        with b.at(1.7, 0.2, 0.0):
            b.blob(0.42, "cloth_pale", 0.7, 0.3, 2)
        with b.at(1.8, 0.85, 0.0):
            b.blob(0.38, "cloth_pale", 0.75, 0.3, 2)
    return b.done()


def table(x, y, z=0.0, rz=0.0, benches=2, food=True):
    b = Build("table")
    with b.at(x, y, z, rz):
        b.box(-0.55, -0.55, 0.72, 0.55, 0.55, 0.79, "wood")
        for i in (-1, 1):
            for j in (-1, 1):
                b.box(i * .46 - .04, j * .46 - .04, 0, i * .46 + .04, j * .46 + .04, 0.72, "wood_dark")
        for q in ((-1, 1) if benches == 2 else (1,)):
            b.box(-0.55, q * 0.86 - 0.15, 0.40, 0.55, q * 0.86 + 0.15, 0.46, "wood")
            for i in (-1, 1):
                b.box(i * .45 - .03, q * .86 - .10, 0, i * .45 + .03, q * .86 + .10, 0.40, "wood_dark")
        if food:
            jar(b, 0.2, 0.15, 0.79, 0.09, 0.22, False)
            for px, py in ((-.2, .1), (.05, -.25), (-.3, -.3)):
                with b.at(px, py, 0.79):
                    b.lathe([(0.04, 0), (0.09, 0.05)], "stone_pale", 10)
    return b.done()


def stall(x, y, rz=0.0, z=0.0, cloth="cloth_pale"):
    """Market stall: counter with goods, posts, sagging awning."""
    b = Build("stall")
    with b.at(x, y, z, rz):
        b.box(-1.7, -0.55, 0, 1.7, 0.35, 0.88, "wood_pale.plank"); b.box(-1.8, -0.65, 0.88, 1.8, 0.45, 0.96, "wood")
        for px in (-1.75, 1.75):
            b.tube([(px, -0.75, 0), (px, -0.75, 2.25)], 0.055, "wood", 7); b.tube([(px, 1.25, 0), (px, 1.25, 2.75)], 0.055, "wood", 7)
        n, m = 14, 6
        verts = [(-2.05 + 4.1 * i / n, -1.15 + 2.7 * j / m, 2.18 + 0.62 * j / m - 0.16 * math.sin(math.pi * i / n) - 0.05 * math.sin(math.pi * j / m) + 0.03 * math.sin(i * 1.9)) for j in range(m + 1) for i in range(n + 1)]
        faces = [(j * (n + 1) + i, j * (n + 1) + i + 1, (j + 1) * (n + 1) + i + 1, (j + 1) * (n + 1) + i) for j in range(m) for i in range(n)]
        b.add(verts, faces + [f[::-1] for f in faces], cloth, True)
        for i in range(n):  # valance
            a, c = verts[i], verts[i + 1]
            b.add([a, c, ((a[0] + c[0]) / 2, a[1], a[2] - 0.26)], [(0, 1, 2), (2, 1, 0)], "cloth_blue" if i % 2 else cloth)
        for i in range(7):
            with b.at(-1.4 + i * 0.46, -0.15 + (i % 2) * 0.2, 0.96):
                b.lathe([(0.10, 0), (0.20, 0.06), (0.22, 0.12)], "straw", 10); b.blob(0.15, ("cloth_red", "leaf_pale", "gold", "clay")[i % 4], 0.6, 0.2, 1)
        lantern(b, -1.45, -0.8, 2.0, 0.15, 0.15); lantern(b, 1.45, -0.8, 2.0, 0.15, 0.15)
    return b.done()


def wupeng_boat(x, y, z, rz=0.0, length=6.4):
    """Black-awning boat: pointed hull, arched bamboo-mat awning, stern oar."""
    b = Build("boat")
    with b.at(x, y, z, rz):
        n = 18; hw = 0.78
        prof = lambda t: hw * max(0.05, math.sin(math.pi * min(1, max(0, t))) ** 0.55)
        sheer = lambda t: 0.42 + 0.55 * abs(2 * t - 1) ** 3
        rings = [[(-length / 2 + length * i / n, s * prof(i / n) * k, sheer(i / n) if k == 1 else (-0.18 + 0.4 * abs(2 * i / n - 1) ** 4)) for s, k in ((-1, 1), (-1, .62), (1, .62), (1, 1))] for i in range(n + 1)]
        verts = [p for r in rings for p in r]
        b.add(verts, [f for i in range(n) for k in range(3) for f in ((i * 4 + k, (i + 1) * 4 + k, (i + 1) * 4 + k + 1, i * 4 + k + 1),)], "wood_dark", True)
        b.add(verts, [f for i in range(n) for k in range(3) for f in ((i * 4 + k + 1, (i + 1) * 4 + k + 1, (i + 1) * 4 + k, i * 4 + k),)], "wood", True)
        for i in range(1, n):
            if not 0.30 < i / n < 0.72:
                px = -length / 2 + length * i / n
                b.box(px - 0.15, -prof(i / n) * 0.9, 0.26, px + 0.15, prof(i / n) * 0.9, 0.30, "wood_pale")
        for s in (-1, 1):
            b.tube([(-length / 2 + length * i / n, s * prof(i / n), sheer(i / n)) for i in range(n + 1)], 0.045, "wood", 6)
        for seg, (t0, t1, k) in enumerate(((0.30, 0.45, 1.0), (0.43, 0.60, 1.08), (0.58, 0.73, 1.0))):
            m = 12
            arc = [(math.cos(math.pi * j / m) * 0.80 * k, 0.42 + math.sin(math.pi * j / m) * 0.92 * k) for j in range(m + 1)]
            x0, x1 = -length / 2 + length * t0, -length / 2 + length * t1
            vs = [(px, yy, zz) for px in (x0, x1) for yy, zz in arc]
            fs = [(j, j + 1, m + 2 + j, m + 1 + j) for j in range(m)]
            b.add(vs, fs + [f[::-1] for f in fs], "iron", True)
            for px in (x0, (x0 + x1) / 2, x1):
                b.tube([(px, yy * 1.015, zz + 0.01) for yy, zz in arc], 0.022, "straw", 5)
        b.tube([(length * 0.40, 0.25, 0.75), (length * 0.66, 0.95, -0.25)], 0.035, "wood_pale", 6)
        lantern(b, -length * 0.21, 0.0, 1.28, 0.11, 0.05)
    return b.done()


def lantern_post(x, y, z=0.0, h=2.3):
    b = Build("lantern_post")
    with b.at(x, y, z):
        b.lathe([(0.24, 0), (0.24, 0.16), (0.12, 0.2)], "stone", 8); b.tube([(0, 0, 0.1), (0, 0, h)], 0.055, "wood", 8)
        b.beam((0, 0, h - 0.05), (0.42, 0, h - 0.05), 0.05, 0.06, "wood"); lantern(b, 0.36, 0, h - 0.18, 0.16, 0.1)
    return b.done()


def stone_lantern(x, y, z=0.0, s=1.0):
    b = Build("stone_lantern")
    with b.at(x, y, z, 0, s):
        b.lathe([(0.36, 0), (0.36, .14), (.16, .22), (.13, .85), (.30, .95), (.30, 1.05)], "stone", 6); b.lathe([(.19, 1.05), (.19, 1.38)], "paper", 6)
        b.lathe([(.46, 1.36), (.40, 1.46), (.12, 1.66), (.07, 1.70), (.10, 1.80), (.02, 1.92)], "stone", 6)
    return b.done()


def banner(x, y, z=0.0, h=4.4, cloth="cloth_blue", rz=0.0):
    b = Build("banner")
    with b.at(x, y, z, rz):
        b.tube([(0, 0, 0), (0, 0, h)], 0.06, "wood", 7); b.beam((-0.05, 0, h - 0.2), (0.95, 0, h - 0.2), 0.05, 0.05, "wood")
        n = 9
        vs = [(0.12 + 0.72 * i, 0.10 * math.sin(k * 0.8) * (k / n), h - 0.25 - 2.3 * k / n) for k in range(n + 1) for i in (0, 1)]
        fs = [(2 * k, 2 * k + 1, 2 * k + 3, 2 * k + 2) for k in range(n)]
        b.add(vs, fs + [f[::-1] for f in fs], cloth, True)
    return b.done()


def rock(x, y, z=0.0, r=0.8, squash=0.7, material="stone"):
    b = Build("rock")
    with b.at(x, y, z + r * squash * 0.35, RNG.uniform(0, 6)):
        b.blob(r, material, squash, 0.55, 2)
    return b.done()


def rockery(x, y, z=0.0, s=1.0):
    """Taihu garden stone group."""
    b = Build("rockery")
    with b.at(x, y, z, 0, s):
        for i in range(7):
            a, r = i * 2.4, 0.25 + 0.17 * i
            hgt = (2.3, 1.7, 1.2, 1.4, 0.8, 0.6, 0.9)[i]
            with b.at(math.cos(a) * r, math.sin(a) * r, hgt * 0.42, a):
                b.blob(hgt * 0.42, "stone_pale", 1.35, 0.85, 3)
    return b.done()


# ---------------------------------------------------------------- plants
def willow(x, y, z=0.0, h=5.6, lean=0.5, seed=0):
    r = random.Random(seed + int(x * 13 + y * 7))
    b = Build("willow")
    with b.at(x, y, z, r.uniform(0, 6)):
        trunk = [(lean * (k / 6) ** 1.4 + 0.10 * math.sin(k * 1.7), 0.12 * math.sin(k), h * 0.52 * k / 6) for k in range(7)]
        b.tube(trunk, [0.34 - 0.03 * k for k in range(7)], "bark", 9)
        top = Vector(trunk[-1])
        for i in range(13):
            a = i * 2.4 + r.uniform(-.3, .3); reach = r.uniform(1.2, 2.5); rise = r.uniform(0.9, 2.2)
            arc = [top + Vector((math.cos(a) * reach * t, math.sin(a) * reach * t, rise * math.sin(t * math.pi * 0.62))) for t in (0, .25, .5, .75, 1)]
            b.tube(arc, [0.11, .08, .055, .035, .02], "bark", 6)
            for k in range(12):
                t = r.uniform(0.3, 1.0); j = min(3, int(t * 4)); p = arc[j].lerp(arc[j + 1], t * 4 - j)
                p = p + Vector((r.uniform(-.25, .25), r.uniform(-.25, .25), 0)); fall = r.uniform(1.4, 3.1) * (0.6 + 0.4 * t)
                out = Vector((math.cos(a), math.sin(a), 0)) * r.uniform(.05, .35)
                m = int(fall / 0.17)
                b.tube([p, p + out * .5 + Vector((0, 0, -fall * .5)), p + out + Vector((0, 0, -fall))], 0.008, "leaf_pale", 3, False)
                for q in range(m):
                    tq = q / m; c = p + out * tq + Vector((0, 0, -fall * tq))
                    b.leaf(c, (r.uniform(-1, 1), r.uniform(-1, 1), -1.3), 0.26, 0.055, "leaf_pale" if q % 3 else "leaf")
    return b.done()


def bamboo(x, y, z=0.0, n=14, h=6.0, spread=1.2, seed=0):
    r = random.Random(seed + int(x * 11 + y * 5))
    b = Build("bamboo")
    with b.at(x, y, z):
        for i in range(n):
            a, d = r.uniform(0, 6.3), spread * math.sqrt(r.random()); bx, by = math.cos(a) * d, math.sin(a) * d
            hh = h * r.uniform(0.7, 1.05); la, lean = r.uniform(0, 6.3), r.uniform(.2, .9)
            pts = [(bx + math.cos(la) * lean * (k / 9) ** 2.2, by + math.sin(la) * lean * (k / 9) ** 2.2, hh * k / 9) for k in range(10)]
            b.tube(pts, [0.055 * (1 - 0.6 * k / 9) for k in range(10)], "bamboo", 7)
            for k in range(3, 10):
                px, py, pz = pts[k]
                for _ in range(6 if k > 4 else 3):
                    aa = r.uniform(0, 6.3); tip = Vector((px + math.cos(aa) * .45, py + math.sin(aa) * .45, pz + .12))
                    for q in range(5):
                        b.leaf(Vector((px, py, pz)).lerp(tip, q / 5), (math.cos(aa + r.uniform(-.8, .8)), math.sin(aa + r.uniform(-.8, .8)), -.5), .40, .065, "leaf" if q % 2 else "bamboo", .35)
    return b.done()


def tree(x, y, z=0.0, h=5.0, crown=1.9, leaf="leaf", seed=0, lean=0.3):
    """Broadleaf tree: forked trunk with leaf-card clusters."""
    r = random.Random(seed + int(x * 17 + y * 3))
    b = Build("tree")
    with b.at(x, y, z, r.uniform(0, 6)):
        trunk = [(lean * (k / 5) ** 1.5, 0.08 * math.sin(k * 2), h * 0.55 * k / 5) for k in range(6)]
        b.tube(trunk, [0.26 - .03 * k for k in range(6)], "bark", 9); top = Vector(trunk[-1])
        for i in range(9):
            a = i * 2.4; end = top + Vector((math.cos(a) * crown * r.uniform(.45, 1), math.sin(a) * crown * r.uniform(.45, 1), h * r.uniform(.12, .45)))
            b.tube([top, top.lerp(end, .5) + Vector((0, 0, .2)), end], [.10, .06, .025], "bark", 6)
            for _ in range(150):
                p = end + Vector((r.gauss(0, .55), r.gauss(0, .55), r.gauss(0, .36)))
                b.leaf(p, (r.uniform(-1, 1), r.uniform(-1, 1), r.uniform(-.5, .4)), .24, .15, leaf if r.random() < .7 else "leaf_pale" if leaf == "leaf" else leaf)
    return b.done()


def shrub(x, y, z=0.0, r_=0.6, leaf="leaf", seed=0):
    r = random.Random(seed + int(x * 19 + y * 23))
    b = Build("shrub")
    with b.at(x, y, z):
        for _ in range(int(260 * r_)):
            a, d, e = r.uniform(0, 6.3), r_ * math.sqrt(r.random()), r.random()
            b.leaf((math.cos(a) * d, math.sin(a) * d, e * r_ * 1.1 * math.sqrt(max(0, 1 - (d / r_) ** 2 * .8))), (math.cos(a), math.sin(a), r.uniform(.1, 1)), .24, .10, leaf if r.random() < .75 else "leaf_pale")
    return b.done(block=r_ > 0.5)


def banana(x, y, z=0.0, h=2.6, seed=0):
    r = random.Random(seed + int(x * 29 + y))
    b = Build("banana")
    with b.at(x, y, z):
        b.tube([(0, 0, 0), (0.05, 0, h * .5)], [.12, .08], "bamboo", 8)
        for i in range(9):
            a = i * 2.4 + r.uniform(-.2, .2); L = r.uniform(1.2, 1.9); n = 8
            c = [Vector((math.cos(a) * L * t, math.sin(a) * L * t, h * .5 + 1.15 * math.sin(t * 2.2) * (1.1 - .03 * i) - .4 * t * t)) for t in (k / n for k in range(n + 1))]
            side = Vector((-math.sin(a), math.cos(a), 0))
            wd = lambda t: .30 * math.sin(math.pi * min(1, t * .92 + .08)) ** .7
            vs = [q for k, p in enumerate(c) for q in (p - side * wd(k / n) - Vector((0, 0, .08)), p, p + side * wd(k / n) - Vector((0, 0, .08)))]
            fs = [f for k in range(n) for f in ((3 * k, 3 * k + 1, 3 * k + 4, 3 * k + 3), (3 * k + 1, 3 * k + 2, 3 * k + 5, 3 * k + 4))]
            b.add(vs, fs + [f[::-1] for f in fs], "leaf_pale" if i % 2 else "leaf", True)
    return b.done()


def grass(points, z=0.0, h=0.28, material="moss"):
    """Loose tufts at points; decoration only."""
    b = Build("grass")
    for x, y in points:
        for _ in range(9):
            a = RNG.uniform(0, 6.3)
            b.leaf((x + RNG.uniform(-.12, .12), y + RNG.uniform(-.12, .12), z), (math.cos(a) * .5, math.sin(a) * .5, 1), h * RNG.uniform(.6, 1.2), .035, material, .3)
    return b.done(block=False)


def scatter(poly, n, seed=1, keep=None):
    """n random points inside a polygon."""
    r = random.Random(seed); xs, ys = [p[0] for p in poly], [p[1] for p in poly]; out = []
    while len(out) < n:
        x, y = r.uniform(min(xs), max(xs)), r.uniform(min(ys), max(ys)); inside = False
        for (x0, y0), (x1, y1) in zip(poly, poly[1:] + poly[:1]):
            if (y0 > y) != (y1 > y) and x < (x1 - x0) * (y - y0) / (y1 - y0) + x0:
                inside = not inside
        if inside and (keep is None or keep(x, y)):
            out.append((x, y))
    return out
