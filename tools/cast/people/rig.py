"""Rig a humanoid GLB (A-pose, facing -Y) on the shared Mesh2Motion skeleton.

blender -b -P rig.py -- in.glb out.glb [--sheet front.png] [--height 1.75] [--faces 20000] [--tex 1024] [--dbg dir]
The skeleton comes from a checkout of Mesh2Motion (CC0) in $GAMES_ART/anim/mesh2motion-app.
Writes out.glb (skinned mesh without material) and out.webp (its texture). With --sheet the front is repainted from the sheet.
The output rests in the library's T-pose with identical bone axes, so every clip of the shared
animation library plays on it unchanged; only bone lengths differ.
"""
import argparse, json, math, os, subprocess, sys
import bpy, numpy as np
from mathutils import Matrix, Vector
from mathutils.bvhtree import BVHTree
HERE = os.path.dirname(os.path.abspath(__file__)); GA = os.environ.get("GAMES_ART", os.path.expanduser("~/.cache/games-art")); SRC = GA + "/anim/mesh2motion-app/static/assets/human/skeleton.glb"
ap = argparse.ArgumentParser(); ap.add_argument("inp"); ap.add_argument("out"); ap.add_argument("--height", type=float, default=1.75)
ap.add_argument("--sheet"); ap.add_argument("--faces", type=int, default=20000); ap.add_argument("--tex", type=int, default=1024); ap.add_argument("--dbg", default="/tmp")
a = ap.parse_args(sys.argv[sys.argv.index("--") + 1:]); os.makedirs(a.dbg, exist_ok=True)
sc = bpy.context.scene

def only(o):
    bpy.ops.object.select_all(action="DESELECT"); o.select_set(True); bpy.context.view_layer.objects.active = o

bpy.ops.wm.read_factory_settings(use_empty=True); sc = bpy.context.scene
bpy.ops.import_scene.gltf(filepath=a.inp)
parts = [o for o in sc.objects if o.type == "MESH"]
for o in parts:
    o.select_set(True)
bpy.context.view_layer.objects.active = parts[0]
if len(parts) > 1: bpy.ops.object.join()
body = bpy.context.view_layer.objects.active; bpy.ops.object.parent_clear(type="CLEAR_KEEP_TRANSFORM"); only(body)
bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
for o in list(sc.objects):
    if o != body: bpy.data.objects.remove(o)
me = body.data
co = np.empty(len(me.vertices) * 3, np.float32); me.vertices.foreach_get("co", co); co = co.reshape(-1, 3)
lo, hi = co.min(0), co.max(0); k = a.height / (hi[2] - lo[2])
co = (co - [(lo[0] + hi[0]) / 2, (lo[1] + hi[1]) / 2, lo[2]]) * k; me.vertices.foreach_set("co", co.ravel()); me.update()
me.shade_smooth()

# ---- front view of the full model: flat colours for the landmarks and for the painter
S = a.height * 1.12; W = 1536
cam = bpy.data.objects.new("c", bpy.data.cameras.new("c")); sc.collection.objects.link(cam); sc.camera = cam
cam.data.type = "ORTHO"; cam.data.ortho_scale = S; cam.location = (0, -10, a.height / 2); cam.rotation_euler = (math.pi / 2, 0, 0)
env = {**os.environ, "SSL_CERT_FILE": "/etc/ssl/certs/ca-bundle.crt"}; env.pop("PYTHONPATH", None); env.pop("PYTHONHOME", None); PY = GA + "/venv/bin/python"
skin = next(n.image for n in me.materials[0].node_tree.nodes if n.type == "TEX_IMAGE" and any(l.to_socket.name == "Base Color" for l in n.outputs[0].links))


def plain(build):
    m = bpy.data.materials.new("plain"); m.use_nodes = True; nt = m.node_tree; nt.nodes.clear(); out, em = nt.nodes.new("ShaderNodeOutputMaterial"), nt.nodes.new("ShaderNodeEmission")
    nt.links.new(em.outputs[0], out.inputs[0]); nt.links.new(build(nt), em.inputs[0]); me.materials.clear(); me.materials.append(m); return nt


def tex(nt, img, uv=None, **k):
    t = nt.nodes.new("ShaderNodeTexImage"); t.image = img
    for n, v in k.items(): setattr(t, n, v)
    if uv: nt.links.new(uv, t.inputs[0])
    return t


def shoot(path, fmt="PNG", samples=8):
    sc.render.engine = "CYCLES"; sc.cycles.device = "CPU"; sc.cycles.samples = samples; sc.cycles.use_denoising = False; sc.cycles.max_bounces = 0; sc.render.resolution_x = sc.render.resolution_y = W
    sc.view_settings.view_transform = "Standard" if fmt == "PNG" else "Raw"; sc.render.image_settings.file_format = fmt; sc.render.image_settings.color_mode = "RGB"
    if fmt != "PNG": sc.render.image_settings.color_depth = "32"
    sc.render.filepath = path; bpy.ops.render.render(write_still=True)


sc.world = bpy.data.worlds.new("w"); sc.world.use_nodes = True; bgn = sc.world.node_tree.nodes["Background"]; bgn.inputs[0].default_value = (1, 0, 1, 1); bgn.inputs[1].default_value = 1
plain(lambda nt: tex(nt, skin).outputs[0]); front = os.path.join(a.dbg, "front.png"); shoot(front)
if a.sheet:
    sc.cycles.pixel_filter_type = "BOX"; sc.cycles.filter_width = .01
    plain(lambda nt: nt.nodes.new("ShaderNodeNewGeometry").outputs["Position"]); shoot(os.path.join(a.dbg, "front_pos.exr"), "OPEN_EXR", 1); sc.cycles.pixel_filter_type = "BLACKMAN_HARRIS"; sc.cycles.filter_width = 1.5
    subprocess.run([PY, HERE + "/paint.py", front, a.sheet, os.path.join(a.dbg, "aligned.png"), os.path.join(a.dbg, "colour.json")], check=True, env=env)
    M = np.array(json.load(open(os.path.join(a.dbg, "colour.json"))), np.float32); px = np.empty(len(skin.pixels), np.float32); skin.pixels.foreach_get(px); px = px.reshape(-1, 4)
    lin = np.maximum(px[:, :3], 0) ** 2.2; px[:, :3] = np.clip(lin @ M[:3] + M[3], 0, 1) ** (1 / 2.2); skin.pixels.foreach_set(px.ravel()); skin.update()
    painted = bpy.data.images.load(os.path.join(a.dbg, "aligned.png")); painted.alpha_mode = "CHANNEL_PACKED"; pos = bpy.data.images.load(os.path.join(a.dbg, "front_pos.exr")); pos.colorspace_settings.name = "Non-Color"

    def blend(nt):
        N = lambda t, **k: (lambda n: [setattr(n, q, v) for q, v in k.items()] and n or n)(nt.nodes.new(t)); L = nt.links.new
        geo, sep, uv, nsep = N("ShaderNodeNewGeometry"), N("ShaderNodeSeparateXYZ"), N("ShaderNodeCombineXYZ"), N("ShaderNodeSeparateXYZ"); L(geo.outputs["Position"], sep.inputs[0]); L(geo.outputs["Normal"], nsep.inputs[0])
        for i, (axis, mid) in enumerate(((0, 0.0), (2, a.height / 2))):
            r = N("ShaderNodeMapRange", clamp=False); r.inputs["From Min"].default_value, r.inputs["From Max"].default_value = mid - S / 2, mid + S / 2; L(sep.outputs[axis], r.inputs["Value"]); L(r.outputs[0], uv.inputs[i])
        paint, depth, own = tex(nt, painted, uv.outputs[0], interpolation="Cubic"), tex(nt, pos, uv.outputs[0], interpolation="Closest"), tex(nt, skin); dsep = N("ShaderNodeSeparateXYZ"); L(depth.outputs[0], dsep.inputs[0])
        gap = N("ShaderNodeMath", operation="SUBTRACT"); L(sep.outputs[1], gap.inputs[0]); L(dsep.outputs[1], gap.inputs[1])
        seen = N("ShaderNodeMapRange"); seen.inputs["From Min"].default_value, seen.inputs["From Max"].default_value, seen.inputs["To Min"].default_value, seen.inputs["To Max"].default_value = .012 * a.height, .02 * a.height, 1, 0; L(gap.outputs[0], seen.inputs["Value"])
        face = N("ShaderNodeMapRange"); face.inputs["From Min"].default_value, face.inputs["From Max"].default_value = -.30, -.62; L(nsep.outputs[1], face.inputs["Value"])
        m1, m2, mix = N("ShaderNodeMath", operation="MULTIPLY"), N("ShaderNodeMath", operation="MULTIPLY"), N("ShaderNodeMix", data_type="RGBA")
        L(seen.outputs[0], m1.inputs[0]); L(face.outputs[0], m1.inputs[1]); L(m1.outputs[0], m2.inputs[0]); L(paint.outputs[1], m2.inputs[1]); L(m2.outputs[0], mix.inputs[0]); L(own.outputs[0], mix.inputs[6]); L(paint.outputs[0], mix.inputs[7]); return mix.outputs[2]
    nt = plain(blend); baked = bpy.data.images.new("baked", 2048, 2048); node = tex(nt, baked); nt.nodes.active = node; only(body); sc.cycles.samples = 4
    bpy.ops.object.bake(type="EMIT", margin=6, use_clear=True); skin = baked
me.materials.clear()

# ---- faces nobody can see: inner layers, linings, the inside of the head
import random
tree = BVHTree.FromPolygons([v.co for v in me.vertices], [p.vertices for p in me.polygons]); rng = random.Random(1); dirs = []
for i in range(60):
    z = 1 - 2 * (i + .5) / 60; t = i * 2.39996
    if z > -.45: dirs.append(Vector((math.cos(t) * math.sqrt(1 - z * z), math.sin(t) * math.sqrt(1 - z * z), z)))
hidden = []
for p in me.polygons:
    c = p.center + p.normal * 1e-4
    if not any(d.dot(p.normal) > .05 and tree.ray_cast(c, d)[0] is None for d in dirs): hidden.append(p.index)
if len(hidden) < .7 * len(me.polygons):
    import bmesh
    bm = bmesh.new(); bm.from_mesh(me); bm.faces.ensure_lookup_table(); bmesh.ops.delete(bm, geom=[bm.faces[i] for i in hidden], context="FACES"); bm.to_mesh(me); bm.free()
print("HIDDEN", len(hidden), "left", len(me.polygons))
if len(me.polygons) > a.faces:
    m = body.modifiers.new("d", "DECIMATE"); m.ratio = a.faces / len(me.polygons); bpy.ops.object.modifier_apply(modifier="d")
me = body.data; me.shade_smooth()

# ---- fresh unwrap of what is left, so the whole texture goes to visible skin
wide = me.uv_layers[0].name; me.uv_layers.new(name="fresh"); me.uv_layers["fresh"].active = True; only(body)
bpy.ops.object.mode_set(mode="EDIT"); bpy.ops.mesh.select_all(action="SELECT"); bpy.ops.uv.smart_project(angle_limit=math.radians(62), island_margin=.003, area_weight=.2, correct_aspect=True, scale_to_bounds=False)
bpy.ops.uv.select_all(action="SELECT"); bpy.ops.uv.average_islands_scale(); bpy.ops.uv.pack_islands(margin=.004, rotate=True); bpy.ops.object.mode_set(mode="OBJECT")


def old_layout(nt):
    u = nt.nodes.new("ShaderNodeUVMap"); u.uv_map = wide; return tex(nt, skin, u.outputs[0], interpolation="Cubic").outputs[0]


nt = plain(old_layout); packed = bpy.data.images.new("packed", a.tex * 2, a.tex * 2); node = tex(nt, packed); nt.nodes.active = node; me.uv_layers["fresh"].active_render = True
sc.render.engine = "CYCLES"; sc.cycles.device = "CPU"; sc.cycles.samples = 4; bpy.ops.object.bake(type="EMIT", margin=10, use_clear=True); skin = packed
me.materials.clear(); me.uv_layers.remove(me.uv_layers[wide])
co = np.empty(len(me.vertices) * 3, np.float32); me.vertices.foreach_get("co", co); co = co.reshape(-1, 3).astype(np.float64)

# ---- landmarks
subprocess.run([PY, HERE + "/landmarks.py", front, os.path.join(a.dbg, "kp.json")], check=True, env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
d = json.load(open(os.path.join(a.dbg, "kp.json"))); KP = np.array(d["kp"]); SCORE = np.array(d["score"])
xz = lambda i: np.array([(KP[i][0] / W - 0.5) * S, a.height / 2 - (KP[i][1] / W - 0.5) * S])
u = a.height / 1.75
tree = BVHTree.FromPolygons([Vector(v) for v in co], [p.vertices for p in me.polygons])

def joint(p, thick):
    """depth = middle of the body at that point of the front view, ignoring hair or cloth hanging behind"""
    x, z = float(p[0]), float(p[1]); ys = []
    for dx, dz in ((0, 0), (.015, 0), (-.015, 0), (0, .015), (0, -.015)):
        f = tree.ray_cast(Vector((x + dx * u, -5, z + dz * u)), Vector((0, 1, 0)))[0]; b = tree.ray_cast(Vector((x + dx * u, 5, z + dz * u)), Vector((0, -1, 0)))[0]
        if f and b: ys.append(f.y + min(b.y - f.y, thick * u) / 2)
    return np.array([x, float(np.median(ys)) if ys else 0.0, z])

# ---- library skeleton
bpy.ops.import_scene.gltf(filepath=SRC); src = next(o for o in sc.objects if o.type == "ARMATURE")
for o in [o for o in sc.objects if o.type == "MESH" and o != body]: bpy.data.objects.remove(o)
RH = {b.name: np.array((src.matrix_world @ b.head_local)) for b in src.data.bones}
BONES = ["pelvis", "spine_01", "spine_02", "spine_03", "neck_01", "head"] + [f"{n}_{s}" for s in "lr" for n in ("clavicle", "upperarm", "lowerarm", "hand", "thigh", "calf", "foot", "ball")]
PARENT = {b.name: b.parent.name for b in src.data.bones if b.parent and b.name in BONES}
J = {}
for s, sh, el, wr, hp, kn, an, toe, heel, mid in (("l", 5, 7, 9, 11, 13, 15, 17, 19, 91 + 9), ("r", 6, 8, 10, 12, 14, 16, 20, 22, 112 + 9)):
    J["upperarm_" + s] = joint(xz(sh), .16); J["lowerarm_" + s] = joint(xz(el), .14); J["hand_" + s] = joint(xz(wr), .10); J["knuckle_" + s] = joint(xz(mid), .06)
    J["thigh_" + s] = joint(xz(hp), .22); J["calf_" + s] = joint(xz(kn), .16)
    ank = joint(xz(an), .14); J["foot_" + s] = ank
    fy = tree.ray_cast(Vector((float(xz(toe)[0]), -5, .035 * u)), Vector((0, 1, 0)))[0]; ty = fy.y if fy else ank[1] - .16 * u
    J["ball_" + s] = np.array([ank[0] + (xz(toe)[0] - ank[0]) * .6, ank[1] + (ty - ank[1]) * .62, .02 * u]); J["tip_" + s] = np.array([xz(toe)[0], ty, .02 * u])
mid = lambda x: (J[x + "_l"] + J[x + "_r"]) / 2
for x in ("thigh", "calf", "foot", "upperarm"):  # left/right depth differences are detector noise
    y = mid(x)[1]; J[x + "_l"][1] = J[x + "_r"][1] = y
hips, shoulders = mid("thigh"), mid("upperarm"); hips[0] = shoulders[0] = 0
J["pelvis"] = hips + [0, 0.03 * u, -0.015 * u]
neck = np.array([0, 0, shoulders[2] + .01 * u]); base = J["pelvis"]; run = neck[2] - base[2]; srun = RH["neck_01"][2] - RH["pelvis"][2]
for n in ("spine_01", "spine_02", "spine_03", "neck_01"):
    f = (RH[n][2] - RH["pelvis"][2]) / srun; J[n] = np.array([0, base[1] + (RH[n][1] - RH["pelvis"][1]) * u, base[2] + run * f])
chin = xz(23 + 8); J["head"] = np.array([0, J["neck_01"][1] - .045 * u, max(chin[1] + .015 * u, J["neck_01"][2] + .04 * u)]); J["crown"] = np.array([0, J["head"][1], a.height])
for s, q in (("l", 1), ("r", -1)):
    J["clavicle_" + s] = np.array([q * .02 * u, J["upperarm_" + s][1] - .02 * u, J["upperarm_" + s][2] - .01 * u])
AIM = {"pelvis": "spine_01", "spine_01": "spine_02", "spine_02": "spine_03", "spine_03": "neck_01", "neck_01": "head", "head": "crown"}
for s in "lr":
    AIM |= {"clavicle_" + s: "upperarm_" + s, "upperarm_" + s: "lowerarm_" + s, "lowerarm_" + s: "hand_" + s, "hand_" + s: "knuckle_" + s, "thigh_" + s: "calf_" + s, "calf_" + s: "foot_" + s, "foot_" + s: "ball_" + s, "ball_" + s: "tip_" + s}
print("JOINTS", {n: tuple(np.round(J[n], 3).tolist()) for n in BONES})

# ---- weights in the modelled pose, solved on a copy welded across UV seams
_, first, back = np.unique(np.round(co / (2e-4 * u)).astype(np.int64), axis=0, return_index=True, return_inverse=True); back = back.ravel()
me.calc_loop_triangles(); tri = np.empty(len(me.loop_triangles) * 3, np.int32); me.loop_triangles.foreach_get("vertices", tri); tri = back[tri.reshape(-1, 3)]
tri = tri[(tri[:, 0] != tri[:, 1]) & (tri[:, 1] != tri[:, 2]) & (tri[:, 0] != tri[:, 2])]
job = os.path.join(a.dbg, "skin.npz")
np.savez(job, v=co[first], f=tri, a=np.array([J[n] for n in BONES]), b=np.array([J[AIM[n]] for n in BONES]), voxel=.011 * u, power=4.0, smooth=3, cap=BONES.index("head"), cap_z=J["head"][2])
subprocess.run([PY, HERE + "/weights.py", job, job + ".out.npz"], check=True, env=env)
WT = np.load(job + ".out.npz")["w"][back]
keep = np.argsort(-WT, 1)[:, :4]; Z = np.zeros_like(WT); np.put_along_axis(Z, keep, np.take_along_axis(WT, keep, 1), 1); WT = Z / Z.sum(1, keepdims=True)

# ---- move into the library T-pose
arc = lambda p, q: np.array(Vector(p).normalized().rotation_difference(Vector(q).normalized()).to_matrix())
SRCDIR = {n: RH[AIM[n]] - RH[n] for n in BONES if AIM[n] in RH}
SRCDIR |= {"head": np.array([0, 0, 1.0])}
for s, q in (("l", 1), ("r", -1)): SRCDIR["hand_" + s] = np.array([q, 0, 0.0]); SRCDIR["ball_" + s] = np.array([0, -1, 0.0])
ROT, T = {}, {"pelvis": J["pelvis"].copy()}
for n in BONES:
    fixed = n in ("pelvis", "spine_01", "spine_02", "spine_03", "neck_01", "head", "clavicle_l", "clavicle_r")
    ROT[n] = np.eye(3) if fixed else arc(J[AIM[n]] - J[n], SRCDIR[n])
    if n != "pelvis":
        p = PARENT[n]; T[n] = T[p] + ROT[p] @ (J[n] - J[p])
tv = np.zeros_like(co)
for i, n in enumerate(BONES): tv += WT[:, i:i+1] * ((co - J[n]) @ ROT[n].T + T[n])
drop = tv[:, 2].min(); tv[:, 2] -= drop; T = {n: p - [0, 0, drop] for n, p in T.items()}
scale = RH["pelvis"][2] / T["pelvis"][2]; tv *= scale; T = {n: p * scale for n, p in T.items()}  # same hip height for everyone: strides fit
me.vertices.foreach_set("co", tv.astype(np.float32).ravel()); me.update()

# ---- final armature: library bones, own lengths
bpy.data.objects.remove(cam)
only(src); src.name = "Armature"; bpy.ops.object.transform_apply(location=True, rotation=True, scale=True); bpy.ops.object.mode_set(mode="EDIT"); eb = src.data.edit_bones
for b in list(eb):
    if b.name not in BONES + ["root"]: eb.remove(b)
for n in ["root"] + BONES:
    b = eb[n]; b.use_connect = False
for n in BONES:
    b = eb[n]; m = b.matrix.copy(); m.translation = Vector(T[n]); L = b.length; b.matrix = m; b.length = L
bpy.ops.object.mode_set(mode="OBJECT")
body.vertex_groups.clear()
for i, n in enumerate(BONES):
    g = body.vertex_groups.new(name=n)
    for v in np.nonzero(WT[:, i] > .004)[0]: g.add([int(v)], float(WT[v, i]), "REPLACE")
body.name = "Body"; body.parent = src; mod = body.modifiers.new("Armature", "ARMATURE"); mod.object = src
skin.scale(a.tex, a.tex); png = os.path.join(a.dbg, "skin.png"); skin.filepath_raw = png; skin.file_format = "PNG"; skin.save()
subprocess.run([PY, "-c", "import cv2,sys; cv2.imwrite(sys.argv[2], cv2.imread(sys.argv[1]), [cv2.IMWRITE_WEBP_QUALITY, 90])", png, os.path.splitext(a.out)[0] + ".webp"], check=True, env=env)
bpy.ops.object.select_all(action="DESELECT"); src.select_set(True); body.select_set(True)
bpy.ops.export_scene.gltf(filepath=a.out, use_selection=True, export_animations=False, export_materials="NONE", export_yup=True, export_skins=True, export_def_bones=False)
print("RIGGED", a.out, "tris", len(me.polygons), "scale", round(scale, 3), "size", os.path.getsize(a.out))
