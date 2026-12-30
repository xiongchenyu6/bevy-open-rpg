"""blender -b -P weapons.py -- <outdir> : what fighters hold. Local axes are those of the hand bone:
+z out of the thumb side (the blade), y along the knuckles (the edge), x through the palm."""
import bpy, bmesh, sys, math, numpy as np
from mathutils import Vector
OUT = sys.argv[-1]
W, H = 256, 256  # eight strips of paint, light to dark downwards

def paint(name, strips, shine=0):
    """shine: how strongly the first strip, the blade, glows by itself (kept in the alpha as in skin.py)"""
    rng = np.random.default_rng(7); im = np.ones((H, W, 4), np.float32); v = np.linspace(0, 1, H)[:, None]
    for i, (light, dark) in enumerate(strips):
        a, b = np.array(light), np.array(dark); n = rng.normal(0, .035, (H, 32)); n = (n + np.roll(n, 1, 0) + np.roll(n, 2, 0) + np.roll(n, 3, 0)) / 2
        im[:, i * 32:(i + 1) * 32, :3] = np.clip(((1 - v)[..., None] * a + v[..., None] * b) * (1 + n[..., None]), 0, 1)
    im[:, :32, 3] = 1 - .9 * shine
    image = bpy.data.images.new(name, W, H, alpha=True); image.alpha_mode = "CHANNEL_PACKED"; image.pixels = im[::-1].ravel(); image.filepath_raw = f"{OUT}/{name}.png"; image.file_format = "PNG"; image.save()

def P(x, y, z): return Vector((x, -z, y))  # glTF axes to Blender's

class Shape:
    def __init__(s): s.bm = bmesh.new(); s.uv = s.bm.loops.layers.uv.new("UVMap")
    def face(s, pts, strip, shade):
        f = s.bm.faces.new([s.bm.verts.new(p) for p in pts])
        for l, q in zip(f.loops, shade): l[s.uv].uv = ((strip + .5) / 8, 1 - min(max(q, .02), .98))
    def loft(s, rings, strip, shade=None, cap=True):
        """rings: (z, [(x, y)...]); one brush strip along the length"""
        n = len(rings[0][1]); m = len(rings) - 1
        for i in range(m):
            (z0, a), (z1, b) = rings[i], rings[i + 1]
            for k in range(n):
                q = (k + 1) % n; s0 = shade(i / m, k / n) if shade else i / m; s1 = shade((i + 1) / m, k / n) if shade else (i + 1) / m
                s.face([P(*a[k], z0), P(*a[q], z0), P(*b[q], z1), P(*b[k], z1)], strip, (s0, s0, s1, s1))
        if cap:
            for (z, r), flip in ((rings[0], True), (rings[-1], False)):
                if max(abs(c) for p in r for c in p) > 1e-3: pts = [P(*p, z) for p in r]; s.face(pts[::-1] if flip else pts, strip, [.5] * n)
    def save(s, name):
        bmesh.ops.remove_doubles(s.bm, verts=s.bm.verts, dist=1e-5); bmesh.ops.recalc_face_normals(s.bm, faces=s.bm.faces)
        me = bpy.data.meshes.new(name); s.bm.to_mesh(me); ob = bpy.data.objects.new(name, me); bpy.context.collection.objects.link(ob)
        for p in me.polygons: p.use_smooth = True
        me.set_sharp_from_angle(angle=math.radians(38))
        bpy.ops.object.select_all(action="DESELECT"); ob.select_set(True)
        bpy.ops.export_scene.gltf(filepath=f"{OUT}/{name}.glb", export_format="GLB", use_selection=True, export_materials="NONE", export_tangents=False)
        bpy.data.objects.remove(ob)

def round_(r, n=10, sx=1, sy=1, cx=0, cy=0): return [(cx + r * sx * math.cos(t), cy + r * sy * math.sin(t)) for t in (k / n * math.tau for k in range(n))]
def diamond(w, t): return [(t, 0), (0, w), (-t, 0), (0, -w)]

def sword(name, length, width, ragged=False):
    s = Shape()
    s.loft([(z, round_(.0155 + .0025 * math.sin(i * 2.6), 10, .8, 1)) for i, z in enumerate(np.linspace(-.11, .085, 14))], 2, lambda t, k: .2 + .6 * (int(t * 14) % 2))
    s.loft([(z, round_(r, 10, .75, 1)) for z, r in ((-.150, .004), (-.146, .020), (-.128, .024), (-.112, .018), (-.108, .014))], 1)
    # guard: a winged cloud, wide across the edge
    s.loft([(z, round_(1, 14, a, b)) for z, a, b in ((.082, .014, .02), (.088, .020, .050), (.099, .022, .066), (.112, .017, .050), (.122, .010, .024))], 1)
    ts = np.linspace(0, 1, 15); rings = []
    for i, t in enumerate(ts):
        w = width * (1 - .22 * t) * (1 if t < .86 else max(0, 1 - ((t - .86) / .14) ** 1.6)); 
        if ragged and 1 < i < 13: w *= .82 + .36 * (i % 2)
        rings.append((.115 + t * length, diamond(max(w, .0004), .0062 * (1 - .5 * t) if t < .99 else .0004)))
    s.loft(rings, 0, lambda t, k: (.08 if k in (0, .25) else .62) + .2 * t)
    # tassel, hanging back over the wrist
    s.loft([(-.150 - .03 * i, round_(r, 6, 1, 1, -.004 * i * i * .35, .004 * i)) for i, r in enumerate((.004, .0045, .012, .013, .012, .010, .002))], 3)
    s.save(name)

def staff(name):
    s = Shape(); zs = np.linspace(-.72, .78, 26)
    wob = lambda z: (.012 * math.sin(z * 9) + .006 * math.sin(z * 23), .012 * math.cos(z * 7.3))
    s.loft([(z, round_(.0165 + .003 * math.sin(i * 1.9) + (.008 if i in (6, 15, 21) else 0), 9, 1, 1, *wob(z))) for i, z in enumerate(zs)], 2)
    for z in (-.70, .60, .70): s.loft([(z + d, round_(r, 10, 1, 1, *wob(z))) for d, r in ((-.02, .020), (-.012, .027), (.012, .027), (.02, .020))], 1)
    # crook closing round the stone
    a = [(.78 + .13 * (1 - math.cos(t)) , .115 * math.sin(t)) for t in np.linspace(0, 1.62 * math.pi, 18)]
    ox, oy = wob(.78); rings = []
    for i, (z, y) in enumerate(a):
        j = min(i, len(a) - 2); d = Vector((0, a[j + 1][1] - a[j][1], a[j + 1][0] - a[j][0])).normalized(); u = Vector((1, 0, 0)); v = d.cross(u); r = .019 * (1 - .75 * i / 17)
        rings.append([P(ox + u.x * r * math.cos(t) + v.x * r * math.sin(t), oy + y + v.y * r * math.sin(t), z + v.z * r * math.sin(t)) for t in (k / 8 * math.tau for k in range(8))])
    for i in range(17):
        for k in range(8): q = (k + 1) % 8; s.face([rings[i][k], rings[i][q], rings[i + 1][q], rings[i + 1][k]], 2, [i / 17] * 4)
    c = (ox, oy + .0, .915)
    s.loft([(c[2] - .058 * math.cos(t), round_(max(.046 * math.sin(t), .0003), 7, 1, 1, c[0], c[1])) for t in np.linspace(0, math.pi, 6)], 4)
    # bells and ribbon
    for y in (-.05, .06): s.loft([(.70 - .16 + d, round_(r, 8, 1, 1, ox + .03, oy + y)) for d, r in ((-.03, .016), (-.02, .019), (.0, .015), (.012, .004))], 1)
    s.loft([(.58 - .035 * i, [(ox + .02 + .006 * i, oy - .02), (ox + .024 + .006 * i, oy + .012 * math.sin(i)), (ox + .02 + .006 * i, oy + .02), (ox + .016 + .006 * i, oy)]) for i in range(9)], 3)
    s.save(name)

bpy.ops.wm.read_factory_settings(use_empty=True)
gold = ((.86, .66, .30), (.42, .26, .09)); steel = ((.93, .96, .98), (.45, .54, .62))
sword("sword_hero", .80, .021); paint("sword_hero", [steel, gold, ((.42, .13, .10), (.20, .05, .05)), ((.86, .16, .12), (.45, .05, .06))])
sword("sword_moon", .76, .018); paint("sword_moon", [((.97, .93, .96), (.62, .46, .56)), ((.93, .80, .50), (.55, .34, .16)), ((.90, .86, .80), (.55, .48, .44)), ((.78, .10, .14), (.36, .03, .07))])
sword("sword_blood", .94, .026, True); paint("sword_blood", [((.98, .60, .50), (.55, .06, .08)), ((.46, .47, .53), (.16, .15, .19)), ((.24, .20, .23), (.07, .06, .08)), ((.62, .08, .08), (.22, .02, .04))], .35)
staff("staff_witch"); paint("staff_witch", [steel, ((.88, .88, .84), (.40, .42, .44)), ((.46, .30, .18), (.19, .11, .07)), ((.12, .50, .50), (.04, .20, .26)), ((.62, 1, .78), (.08, .52, .38))])
