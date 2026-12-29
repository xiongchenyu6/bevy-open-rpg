"""Creatures with a build of their own: mesh, skin, skeleton and moves in one GLB.

blender -b -P rig_beast.py -- prep <raw.glb> <name>   clean mesh + texture + views with a metre grid, to place the joints
blender -b -P rig_beast.py -- rig <name> <outdir>     skin to the joints of beasts.py and bake its moves

Work files live in $GAMES_ART/rpg/cast/beasts/<name>. Creatures face -Y, metres, Z up.
"""
import json, math, os, random, subprocess, sys
import bmesh, bpy, numpy as np
from mathutils import Matrix, Quaternion, Vector
from mathutils.bvhtree import BVHTree
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import beasts
GA = os.environ.get("GAMES_ART", os.path.expanduser("~/.cache/games-art")); PY = GA + "/venv/bin/python"
ENV = {**os.environ, "SSL_CERT_FILE": "/etc/ssl/certs/ca-bundle.crt"}; ENV.pop("PYTHONPATH", None); ENV.pop("PYTHONHOME", None)
av = sys.argv[sys.argv.index("--") + 1:]; mode = av[0]; name = av[2] if mode == "prep" else av[1]; spec = beasts.BEASTS[name]; work = f"{GA}/rpg/cast/beasts/{name}"; os.makedirs(work, exist_ok=True)


def only(o):
    bpy.ops.object.select_all(action="DESELECT"); o.select_set(True); bpy.context.view_layer.objects.active = o


def coords(me):
    co = np.empty(len(me.vertices) * 3, np.float32); me.vertices.foreach_get("co", co); return co.reshape(-1, 3).astype(np.float64)


def plain(me, build):
    m = bpy.data.materials.new("plain"); m.use_nodes = True; nt = m.node_tree; nt.nodes.clear(); out, em = nt.nodes.new("ShaderNodeOutputMaterial"), nt.nodes.new("ShaderNodeEmission")
    nt.links.new(em.outputs[0], out.inputs[0]); nt.links.new(build(nt), em.inputs[0]); me.materials.clear(); me.materials.append(m); return nt


def prep(raw):
    bpy.ops.wm.read_factory_settings(use_empty=True); sc = bpy.context.scene; bpy.ops.import_scene.gltf(filepath=raw); parts = [o for o in sc.objects if o.type == "MESH"]
    for o in parts: o.select_set(True)
    bpy.context.view_layer.objects.active = parts[0]
    if len(parts) > 1: bpy.ops.object.join()
    body = bpy.context.view_layer.objects.active; bpy.ops.object.parent_clear(type="CLEAR_KEEP_TRANSFORM"); only(body); bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    for o in list(sc.objects):
        if o != body: bpy.data.objects.remove(o)
    me = body.data; a = math.radians(spec.get("yaw", 0)); co = coords(me) @ np.array([[math.cos(a), math.sin(a), 0], [-math.sin(a), math.cos(a), 0], [0, 0, 1]])
    lo, hi = co.min(0), co.max(0); k = spec["height"] / (hi[2] - lo[2]); co = (co - [(lo[0] + hi[0]) / 2, (lo[1] + hi[1]) / 2, lo[2]]) * k; me.vertices.foreach_set("co", co.astype(np.float32).ravel()); me.update()
    skin = next(n.image for n in me.materials[0].node_tree.nodes if n.type == "TEX_IMAGE" and any(l.to_socket.name == "Base Color" for l in n.outputs[0].links))
    # faces nobody can see
    tree = BVHTree.FromPolygons([v.co for v in me.vertices], [p.vertices for p in me.polygons]); dirs = []
    for i in range(60):
        z = 1 - 2 * (i + .5) / 60; t = i * 2.39996
        if z > -.6: dirs.append(Vector((math.cos(t) * math.sqrt(1 - z * z), math.sin(t) * math.sqrt(1 - z * z), z)))
    hidden = [p.index for p in me.polygons if not any(d.dot(p.normal) > .05 and tree.ray_cast(p.center + p.normal * 1e-4, d)[0] is None for d in dirs)]
    if len(hidden) < .7 * len(me.polygons):
        bm = bmesh.new(); bm.from_mesh(me); bm.faces.ensure_lookup_table(); bmesh.ops.delete(bm, geom=[bm.faces[i] for i in hidden], context="FACES"); bm.to_mesh(me); bm.free()
    faces = spec.get("faces", 20000)
    if len(me.polygons) > faces: m = body.modifiers.new("d", "DECIMATE"); m.ratio = faces / len(me.polygons); bpy.ops.object.modifier_apply(modifier="d")
    me = body.data; me.shade_smooth()
    # unwrap again, so the whole texture goes to visible skin
    wide = me.uv_layers[0].name; me.uv_layers.new(name="fresh"); me.uv_layers["fresh"].active = True; only(body)
    bpy.ops.object.mode_set(mode="EDIT"); bpy.ops.mesh.select_all(action="SELECT"); bpy.ops.uv.smart_project(angle_limit=math.radians(62), island_margin=.003, area_weight=.2, correct_aspect=True, scale_to_bounds=False)
    bpy.ops.uv.select_all(action="SELECT"); bpy.ops.uv.average_islands_scale(); bpy.ops.uv.pack_islands(margin=.004, rotate=True); bpy.ops.object.mode_set(mode="OBJECT")
    def old(nt):
        u, t = nt.nodes.new("ShaderNodeUVMap"), nt.nodes.new("ShaderNodeTexImage"); u.uv_map = wide; t.image = skin; t.interpolation = "Cubic"; nt.links.new(u.outputs[0], t.inputs[0]); return t.outputs[0]
    nt = plain(me, old); new = bpy.data.images.new("packed", 2048, 2048); node = nt.nodes.new("ShaderNodeTexImage"); node.image = new; nt.nodes.active = node; me.uv_layers["fresh"].active_render = True
    sc.render.engine = "CYCLES"; sc.cycles.device = "CPU"; sc.cycles.samples = 4; bpy.ops.object.bake(type="EMIT", margin=10, use_clear=True); me.uv_layers.remove(me.uv_layers[wide])
    new.scale(1024, 1024); new.filepath_raw = work + "/skin.png"; new.file_format = "PNG"; new.save()
    def tex(nt): t = nt.nodes.new("ShaderNodeTexImage"); t.image = new; return t.outputs[0]
    plain(me, tex); body.name = "Body"; new.pack(); bpy.ops.wm.save_as_mainfile(filepath=work + "/prep.blend")
    # front, left side (creature's own right to the left) and top, each with the scale it needs
    co = coords(me); lo, hi = co.min(0), co.max(0); c = (lo + hi) / 2; S = float((hi - lo).max() * 1.08); cam = bpy.data.objects.new("c", bpy.data.cameras.new("c")); sc.collection.objects.link(cam); sc.camera = cam; cam.data.type = "ORTHO"; cam.data.ortho_scale = S; sc.render.resolution_x = sc.render.resolution_y = 1000
    sc.world = bpy.data.worlds.new("w"); sc.world.use_nodes = True; sc.world.node_tree.nodes["Background"].inputs[0].default_value = (.5, .5, .5, 1); sc.view_settings.view_transform = "Standard"; sc.cycles.samples = 8
    V = {"front": ((0, -20, 0), (math.pi / 2, 0, 0), 0, 2), "side": ((20, 0, 0), (math.pi / 2, 0, math.pi / 2), 1, 2), "top": ((0, 0, 20), (0, 0, 0), 0, 1)}
    for n, (off, rot, *_) in V.items(): cam.location = Vector(c) + Vector(off); cam.rotation_euler = rot; sc.render.filepath = f"{work}/{n}.png"; bpy.ops.render.render(write_still=True)
    json.dump({"c": c.tolist(), "S": S, "axes": {n: v[2:] for n, v in V.items()}}, open(work + "/views.json", "w"))
    subprocess.run([PY, os.path.join(os.path.dirname(os.path.abspath(__file__)), "beast_views.py"), work], check=True, env=ENV); print("PREP", name, "tris", len(me.polygons), "size", np.round(hi - lo, 2))


def rig(outdir):
    bpy.ops.wm.open_mainfile(filepath=work + "/prep.blend"); sc = bpy.context.scene; body = bpy.data.objects["Body"]; me = body.data; me.materials.clear(); co = coords(me); R = beasts.Rig(spec["bones"]); size = float(np.ptp(co, 0).max())
    # weights on a copy welded across the seams of the unwrap
    _, first, back = np.unique(np.round(co / (1e-4 * size)).astype(np.int64), axis=0, return_index=True, return_inverse=True); back = back.ravel(); me.calc_loop_triangles(); tri = np.empty(len(me.loop_triangles) * 3, np.int32); me.loop_triangles.foreach_get("vertices", tri); tri = back[tri.reshape(-1, 3)]; tri = tri[(tri[:, 0] != tri[:, 1]) & (tri[:, 1] != tri[:, 2]) & (tri[:, 0] != tri[:, 2])]
    B = [b for b in R.names if b != "root"]; job = work + "/skin.npz"
    np.savez(job, v=co[first], f=tri, a=np.array([R.H[b] for b in B]), b=np.array([R.T[b] for b in B]), voxel=size * spec.get("voxel", .008), power=spec.get("power", 4.0), smooth=spec.get("smooth", 4), cap=-1, cap_z=0)
    subprocess.run([PY, GA + "/tools/skin_weights.py", job, job + ".out.npz"], check=True, env=ENV); W = np.load(job + ".out.npz")["w"][back]
    if "weights" in spec: W = spec["weights"](co, W, B)
    keep = np.argsort(-W, 1)[:, :4]; Z = np.zeros_like(W); np.put_along_axis(Z, keep, np.take_along_axis(W, keep, 1), 1); W = Z / Z.sum(1, keepdims=True)
    arm = bpy.data.armatures.new("Armature"); ob = bpy.data.objects.new("Armature", arm); sc.collection.objects.link(ob); only(ob); bpy.ops.object.mode_set(mode="EDIT")
    for n in R.names:
        b = arm.edit_bones.new(n); b.head, b.tail = R.H[n], R.T[n]
        if R.P[n]: b.parent = arm.edit_bones[R.P[n]]
    bpy.ops.object.mode_set(mode="OBJECT"); body.vertex_groups.clear()
    for i, n in enumerate(B):
        g = body.vertex_groups.new(name=n)
        for v in np.nonzero(W[:, i] > .004)[0]: g.add([int(v)], float(W[v, i]), "REPLACE")
    body.parent = ob; body.modifiers.new("Armature", "ARMATURE").object = ob; ob.animation_data_create(); sc.render.fps = 30; M = {n: np.array(arm.bones[n].matrix_local.to_3x3()) for n in R.names}
    for pb in ob.pose.bones: pb.rotation_mode = "QUATERNION"
    for clip, (secs, loop, fn) in spec["clips"].items():
        N = max(1, round(secs * 30)); act = bpy.data.actions.new(clip); ob.animation_data.action = act; last = {}
        for f in range(N + 1):
            pose = beasts.Pose(R); fn(pose, f / N * secs, secs); pose.solve()
            for n in R.names:
                pb = ob.pose.bones[n]; q = Matrix(M[n].T @ pose.local[n] @ M[n]).to_quaternion()
                if n in last and last[n].dot(q) < 0: q.negate()
                last[n] = q; pb.rotation_quaternion = q; pb.keyframe_insert("rotation_quaternion", frame=f)
                if n == "root": pb.location = Vector(M[n].T @ pose.move); pb.keyframe_insert("location", frame=f)
                if n in pose.size: pb.scale = Vector(np.abs(M[n].T @ np.array(pose.size[n]))); pb.keyframe_insert("scale", frame=f)
        act.use_fake_user = True; t = ob.animation_data.nla_tracks.new(); t.name = clip; t.strips.new(clip, 0, act); ob.animation_data.action = None
        for pb in ob.pose.bones: pb.scale = (1, 1, 1); pb.location = (0, 0, 0); pb.rotation_quaternion = (1, 0, 0, 0)
    out = f"{outdir}/{name}.glb"; bpy.ops.object.select_all(action="DESELECT"); ob.select_set(True); body.select_set(True)
    bpy.ops.export_scene.gltf(filepath=out, use_selection=True, export_format="GLB", export_materials="NONE", export_animation_mode="NLA_TRACKS", export_force_sampling=True, export_yup=True, export_skins=True)
    subprocess.run([PY, "-c", "import cv2,sys; cv2.imwrite(sys.argv[2], cv2.imread(sys.argv[1]), [cv2.IMWRITE_WEBP_QUALITY, 90])", work + "/skin.png", f"{outdir}/{name}.webp"], check=True, env=ENV); print("RIGGED", out, os.path.getsize(out))


prep(av[1]) if mode == "prep" else rig(av[2])
