"""blender -b -P chest.py -- <outdir> : the lacquered travelling chest, with the clips idle, open and opened"""
import bpy, bmesh, sys, math, numpy as np
from mathutils import Matrix, Vector
OUT = sys.argv[-1]; W, D, H, LID = .92, .56, .40, .20
bpy.ops.wm.read_factory_settings(use_empty=True); rng = np.random.default_rng(3)

# ---- paint: four quarters of one square picture: lacquered wood, iron, brass, dark inside with coins
N = 512; im = np.ones((N, N, 4), np.float32); y, x = np.mgrid[0:256, 0:256] / 256
def noise(sx, sy, n=5):
    out = np.zeros((256, 256))
    for o in range(n):
        g = rng.random((max(2, int(sy * 2 ** o)) + 1, max(2, int(sx * 2 ** o)) + 1)); v, u = y * (g.shape[0] - 1), x * (g.shape[1] - 1); i, j = v.astype(int), u.astype(int); a, b = v - i, u - j; a, b = a * a * (3 - 2 * a), b * b * (3 - 2 * b)
        out += (g[i, j] * (1 - a) * (1 - b) + g[i + 1, j] * a * (1 - b) + g[i, j + 1] * (1 - a) * b + g[i + 1, j + 1] * a * b) / 2 ** o
    return (out - out.min()) / np.ptp(out)
def mix(a, b, t): return np.array(a) * (1 - t[..., None]) + np.array(b) * t[..., None]
grain = noise(3, 40); wear = noise(4, 5); wood = mix((.27, .055, .04), (.56, .16, .09), grain * .75 + .1); wood = np.where((wear > .72)[..., None], mix((.34, .19, .11), (.55, .35, .20), grain), wood)
iron = mix((.10, .11, .13), (.36, .38, .41), noise(6, 6) ** 1.6); brass = mix((.34, .20, .07), (.86, .64, .28), noise(5, 5) ** 1.2)
inside = mix((.05, .025, .02), (.14, .07, .05), noise(3, 12))
for (r, c), p in {(0, 0): wood, (0, 1): iron, (1, 0): brass, (1, 1): inside}.items(): im[r * 256:(r + 1) * 256, c * 256:(c + 1) * 256, :3] = np.clip(p, 0, 1)
pic = bpy.data.images.new("chest", N, N); pic.pixels = im[::-1].ravel(); pic.filepath_raw = f"{OUT}/chest.png"; pic.file_format = "PNG"; pic.save()
Q = {"wood": (0, 0), "iron": (0, 1), "brass": (1, 0), "inside": (1, 1)}

bm = bmesh.new(); uv = bm.loops.layers.uv.new("UVMap"); lid_layer = bm.verts.layers.int.new("lid")
def skin(faces, paint):
    r, c = Q[paint]
    for f in faces:
        n = f.normal if f.normal.length else Vector((0, 0, 1)); ax = max(range(3), key=lambda i: abs(n[i])); o = rng.random(2) * .4
        for l in f.loops:
            p = l.vert.co; u, v = {0: (p.y, p.z), 1: (p.x, p.z), 2: (p.x, p.y)}[ax]
            u, v = (u * .62 + .3 + o[0]) % 1.0 if False else min(max(u * .5 + .5, .03), .97), min(max(v * .5 + .25 + o[1], .03), .97); l[uv].uv = ((c + u) / 2, 1 - (r + 1 - v) / 2)
def box(cx, cy, cz, sx, sy, sz, paint, lid=0, bevel=.006, m=None):
    r = bmesh.ops.create_cube(bm, size=1, matrix=(m or Matrix()) @ Matrix.Translation((cx, cy, cz)) @ Matrix.Diagonal((sx, sy, sz, 1))); vs = r["verts"]; es = {e for v in vs for e in v.link_edges}
    if bevel: vs = list({v for f in bmesh.ops.bevel(bm, geom=list(es), offset=bevel, segments=1, affect="EDGES")["faces"] for v in f.verts} | {v for v in vs if v.is_valid})
    fs = {f for v in vs for f in v.link_faces}
    for f in fs: f.normal_update()
    skin(fs, paint)
    for v in vs: v[lid_layer] = lid
B = .06  # feet
for i in range(4):  # planks, front and back
    z = B + (i + .5) * H / 4
    for s in (-1, 1): box(0, s * (D / 2 - .015), z, W, .03, H / 4 - .004, "wood")
    for s in (-1, 1): box(s * (W / 2 - .015), 0, z, .03, D - .06, H / 4 - .004, "wood")
box(0, 0, B + .02, W - .06, D - .06, .03, "inside", bevel=0)
for s in (-1, 1):
    for t in (-1, 1): box(s * (W / 2 - .05), t * (D / 2 - .05), B / 2, .10, .10, B, "iron")
    for px in (W / 2 - .05,): box(s * px, -D / 2 - .004, B + H / 2, .07, .02, H + .01, "iron"); box(s * px, D / 2 + .004, B + H / 2, .07, .02, H + .01, "iron")
    box(s * (W / 2 + .004), -D / 2 + .035, B + H / 2, .02, .07, H + .01, "iron"); box(s * (W / 2 + .004), D / 2 - .035, B + H / 2, .02, .07, H + .01, "iron")
    # ring handles
    for k in range(10):
        a = math.pi * k / 9; box(s * (W / 2 + .03), .09 * math.cos(a), B + H * .62 - .06 * math.sin(a), .018, .03, .02, "brass", bevel=.003)
# coins heaped inside
for i in range(70):
    a, r = rng.random() * math.tau, rng.random() ** .5; m = Matrix.Translation((r * .36 * math.cos(a), r * .19 * math.sin(a), B + H * (.72 - .22 * r * r) + rng.random() * .02)) @ Matrix.Rotation(rng.random() * .9, 4, Vector((rng.random() - .5, rng.random() - .5, 0)).normalized())
    vs = bmesh.ops.create_cone(bm, cap_ends=True, segments=10, radius1=.042, radius2=.042, depth=.009, matrix=m)["verts"]; skin({f for v in vs for f in v.link_faces}, "brass")
box(0, 0, B + H * .45, W - .1, D - .1, .04, "inside", bevel=0)
# lid: staves on an arch, hinged at the back
top = B + H; n = 9
for k in range(n):
    a = math.pi * (k + .5) / n; ry, rz = D / 2 * math.cos(a), LID * math.sin(a); t = math.atan2(LID * math.cos(a), -D / 2 * math.sin(a)); w = 1.08 * math.hypot(D / 2 * math.sin(a), LID * math.cos(a)) * math.pi / n
    m = Matrix.Translation((0, ry, top + rz)) @ Matrix.Rotation(t, 4, "X"); box(0, 0, 0, W, w, .028, "wood", 1, .004, m)
    for s in (-1, 0, 1): box(s * (W / 2 - .05), 0, -.006 if s else -.004, .07, w * 1.03, .046, "iron" if s else "iron", 1, .003, m)
for s in (-1, 1):  # end walls of the lid
    ring = [bm.verts.new((s * (W / 2 - .012), D / 2 * math.cos(a) * .97, top + LID * math.sin(a) * .97)) for a in np.linspace(0, math.pi, 13)]
    f = bm.faces.new(ring if s < 0 else ring[::-1]); f.normal_update(); skin([f], "wood"); g = bmesh.ops.extrude_face_region(bm, geom=[f])["geom"]; ev = [v for v in g if isinstance(v, bmesh.types.BMVert)]
    for v in ev: v.co.x -= s * .025
    for v in set(ring) | set(ev): v[lid_layer] = 1
    skin({f for v in ev for f in v.link_faces}, "wood")
box(0, -D / 2 - .012, top - .01, .15, .024, .15, "brass", 1); box(0, -D / 2 - .028, top - .045, .06, .02, .06, "iron", 1); box(0, -D / 2 - .008, top - .1, .17, .02, .1, "brass")
bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
me = bpy.data.meshes.new("chest"); lids = [v[lid_layer] for v in bm.verts]; bm.to_mesh(me); ob = bpy.data.objects.new("chest", me); bpy.context.collection.objects.link(ob); me.set_sharp_from_angle(angle=.6)
arm = bpy.data.armatures.new("Armature"); rig = bpy.data.objects.new("Armature", arm); bpy.context.collection.objects.link(rig); bpy.context.view_layer.objects.active = rig; bpy.ops.object.mode_set(mode="EDIT")
b = arm.edit_bones.new("root"); b.head, b.tail = (0, 0, 0), (0, 0, .2); l = arm.edit_bones.new("lid"); l.head, l.tail, l.parent = (0, D / 2, top), (0, D / 2 - .3, top), b; bpy.ops.object.mode_set(mode="OBJECT")
for name, flag in (("root", 0), ("lid", 1)): ob.vertex_groups.new(name=name).add([i for i, v in enumerate(lids) if v == flag], 1, "REPLACE")
ob.parent = rig; ob.modifiers.new("a", "ARMATURE").object = rig; rig.animation_data_create(); pl = rig.pose.bones["lid"]; pr = rig.pose.bones["root"]; pl.rotation_mode = pr.rotation_mode = "XYZ"
bpy.context.scene.render.fps = 30
def clip(name, keys):
    act = bpy.data.actions.new(name); rig.animation_data.action = act
    for f, lid, squash in keys:
        pl.rotation_euler.x = -math.radians(lid); pl.keyframe_insert("rotation_euler", frame=f); pr.scale = (1 + squash * .5, 1 - squash, 1 + squash * .5); pr.keyframe_insert("scale", frame=f)
    act.use_fake_user = True; t = rig.animation_data.nla_tracks.new(); t.name = name; t.strips.new(name, 0, act); rig.animation_data.action = None
clip("idle", [(0, 0, 0), (30, 0, 0)]); clip("open", [(0, 0, 0), (4, 0, .05), (8, 12, -.05), (17, 112, .02), (22, 98, 0), (27, 104, 0), (32, 102, 0)]); clip("opened", [(0, 102, 0), (30, 102, 0)])
bpy.ops.object.select_all(action="SELECT"); bpy.ops.export_scene.gltf(filepath=f"{OUT}/chest.glb", export_format="GLB", export_materials="NONE", export_animation_mode="NLA_TRACKS", export_force_sampling=True, export_yup=True)
