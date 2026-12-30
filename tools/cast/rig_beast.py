"""Creatures with a build of their own: mesh, skin, skeleton and moves in one GLB.

blender -b -P rig_beast.py -- prep <raw.glb> <name>   clean mesh + texture + views with a metre grid, to place the joints
blender -b -P rig_beast.py -- rig <name> <outdir>     skin to the joints of beasts/<name>.py and bake its moves

Work files live in $GAMES_ART/rpg/cast/beasts/<name>. Creatures face -Y, metres, Z up.
"""
import json, math, os, random, subprocess, sys
import bmesh, bpy, numpy as np
from mathutils import Matrix, Quaternion, Vector
from mathutils.bvhtree import BVHTree
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import beasts, skin
from beasts import motion
GA = os.environ.get("GAMES_ART", os.path.expanduser("~/.cache/games-art")); PY = GA + "/venv/bin/python"
ENV = {**os.environ, "SSL_CERT_FILE": "/etc/ssl/certs/ca-bundle.crt"}; ENV.pop("PYTHONPATH", None); ENV.pop("PYTHONHOME", None)
av = sys.argv[sys.argv.index("--") + 1:]; mode = av[0]; name = av[2] if mode == "prep" else av[1]; spec = beasts.load(name); work = f"{GA}/rpg/cast/beasts/{name}"; os.makedirs(work, exist_ok=True)


def only(o):
    bpy.ops.object.select_all(action="DESELECT"); o.select_set(True); bpy.context.view_layer.objects.active = o


def coords(me):
    co = np.empty(len(me.vertices) * 3, np.float32); me.vertices.foreach_get("co", co); return co.reshape(-1, 3).astype(np.float64)


def plain(me, build):
    m = bpy.data.materials.new("plain"); m.use_nodes = True; nt = m.node_tree; nt.nodes.clear(); out, em = nt.nodes.new("ShaderNodeOutputMaterial"), nt.nodes.new("ShaderNodeEmission")
    nt.links.new(em.outputs[0], out.inputs[0]); nt.links.new(build(nt), em.inputs[0]); me.materials.clear(); me.materials.append(m); return nt


def finish(img, me):
    """Brightness of the skin, and its glow."""
    N = img.size[0]; px = np.array(img.pixels[:], np.float32).reshape(N, N, 4); px[..., :3] **= spec.get("tone", 1.0); px[..., :3], px[..., 3] = skin.glow(px[..., :3], skin.Surface(me, N), me, spec.get("glow", []))
    if "paint" in spec: px = spec["paint"](px, me)
    img.pixels = px.ravel()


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
    bm = bmesh.new(); bm.from_mesh(me); bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=2e-5 * spec["height"]); bm.to_mesh(me); bm.free()  # the file splits vertices along texture seams
    if "drop" in spec:
        c, n = np.array([p.center for p in me.polygons]), np.array([p.normal for p in me.polygons]); bm = bmesh.new(); bm.from_mesh(me); bm.faces.ensure_lookup_table(); bmesh.ops.delete(bm, geom=[bm.faces[i] for i in np.nonzero(spec["drop"](c, n))[0]], context="FACES"); bm.to_mesh(me); bm.free()
    painted = next(n.image for n in me.materials[0].node_tree.nodes if n.type == "TEX_IMAGE" and any(l.to_socket.name == "Base Color" for l in n.outputs[0].links))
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
    # close what the hidden faces left open
    bm = bmesh.new(); bm.from_mesh(me); uv = bm.loops.layers.uv.active; new = set(bmesh.ops.holes_fill(bm, edges=[e for e in bm.edges if e.is_boundary], sides=14)["faces"])
    for f in new:
        f.smooth = True
        near = next((k[uv].uv.copy() for l in f.loops for k in l.vert.link_loops if k.face not in new), None)
        for l in f.loops: l[uv].uv = near or (0, 0)
    bmesh.ops.triangulate(bm, faces=list(new)); paint = bm.loops.layers.float_color.new("paint")
    for f in bm.faces:
        for l in f.loops: l[paint] = (0, 0, 0, 0)
    if "add" in spec: spec["add"](bm, paint)
    bm.to_mesh(me); bm.free(); print("FILLED", len(new))
    # unwrap again, so the whole texture goes to visible skin
    wide = me.uv_layers[0].name; me.uv_layers.new(name="fresh"); me.uv_layers["fresh"].active = True; only(body)
    if "unwrap" in spec: spec["unwrap"](body)
    else:
        bpy.ops.object.mode_set(mode="EDIT"); bpy.ops.mesh.select_all(action="SELECT"); bpy.ops.uv.smart_project(angle_limit=math.radians(62), island_margin=.003, area_weight=.2, correct_aspect=True, scale_to_bounds=False)
        bpy.ops.uv.select_all(action="SELECT"); bpy.ops.uv.average_islands_scale(); bpy.ops.uv.pack_islands(margin=.004, rotate=True); bpy.ops.object.mode_set(mode="OBJECT")
    def old(nt):
        u, t = nt.nodes.new("ShaderNodeUVMap"), nt.nodes.new("ShaderNodeTexImage"); u.uv_map = wide; t.image = painted; t.interpolation = "Cubic"; nt.links.new(u.outputs[0], t.inputs[0])
        own, mix = nt.nodes.new("ShaderNodeVertexColor"), nt.nodes.new("ShaderNodeMix"); own.layer_name = "paint"; mix.data_type = "RGBA"; link = nt.links.new; link(own.outputs[1], mix.inputs[0]); link(t.outputs[0], mix.inputs[6]); link(own.outputs[0], mix.inputs[7]); return mix.outputs[2]
    nt = plain(me, old); new = bpy.data.images.new("packed", 2048, 2048, alpha=True); new.alpha_mode = "CHANNEL_PACKED"; node = nt.nodes.new("ShaderNodeTexImage"); node.image = new; nt.nodes.active = node; me.uv_layers["fresh"].active_render = True
    sc.render.engine = "CYCLES"; sc.cycles.device = "CPU"; sc.cycles.samples = 4; bpy.ops.object.bake(type="EMIT", margin=10, use_clear=True); me.uv_layers.remove(me.uv_layers[wide])
    new.scale(1024, 1024); finish(new, me); me.color_attributes.remove(me.color_attributes["paint"]); new.filepath_raw = work + "/skin.png"; new.file_format = "PNG"; new.save()
    def tex(nt): t = nt.nodes.new("ShaderNodeTexImage"); t.image = new; return t.outputs[0]
    plain(me, tex); body.name = "Body"; new.pack(); bpy.ops.wm.save_as_mainfile(filepath=work + "/prep.blend")
    # front, left side (creature's own right to the left) and top, each with the scale it needs
    co = coords(me); lo, hi = co.min(0), co.max(0); c = (lo + hi) / 2; S = float((hi - lo).max() * 1.08); cam = bpy.data.objects.new("c", bpy.data.cameras.new("c")); sc.collection.objects.link(cam); sc.camera = cam; cam.data.type = "ORTHO"; cam.data.ortho_scale = S; sc.render.resolution_x = sc.render.resolution_y = 1000
    sc.world = bpy.data.worlds.new("w"); sc.world.use_nodes = True; sc.world.node_tree.nodes["Background"].inputs[0].default_value = (.5, .5, .5, 1); sc.view_settings.view_transform = "Standard"; sc.cycles.samples = 8
    V = {"front": ((0, -20, 0), (math.pi / 2, 0, 0), 0, 2), "side": ((20, 0, 0), (math.pi / 2, 0, math.pi / 2), 1, 2), "top": ((0, 0, 20), (0, 0, 0), 0, 1)}
    for n, (off, rot, *_) in V.items(): cam.location = Vector(c) + Vector(off); cam.rotation_euler = rot; sc.render.filepath = f"{work}/{n}.png"; bpy.ops.render.render(write_still=True)
    json.dump({"c": c.tolist(), "S": S, "axes": {n: v[2:] for n, v in V.items()}}, open(work + "/views.json", "w"))
    subprocess.run([PY, os.path.join(os.path.dirname(os.path.abspath(__file__)), "beast_views.py"), work], check=True, env=ENV); print("PREP", name, "tris", len(me.polygons), "size", np.round(hi - lo, 2))


def cut_mouth(me, m):
    """Opens the closed lips along a plane: the skin is cut from the hinge forward, both sides get a dark lining and teeth, and the jaw a tongue if `tongue` names its colour (`gloss`: its colour where it is wet).
    `depth`: how light the lining is at the lips and at the back. Returns each vertex's share of the jaw."""
    P, H = np.array(m["at"], float), np.array(m["hinge"], float); up = np.array(m.get("up", (0, 0, 1)), float); up /= np.linalg.norm(up); fwd = np.array(m.get("forward", (0, -1, 0)), float); fwd = fwd - up * (fwd @ up); fwd /= np.linalg.norm(fwd); side = np.cross(up, fwd); half, deep = m.get("half", .3), m["chin"]
    inside = lambda p, slack=0.0: (p - H) @ fwd > -slack and abs((p - H) @ side) < half and -deep < (p - P) @ up < deep
    # two free spots of the atlas for lining and teeth
    N = 1024; used = np.zeros((N, N), bool); uvs = me.uv_layers[0].data; xy = np.array([u.uv[:] for u in uvs]); 
    for p in me.polygons:
        t = xy[list(p.loop_indices)] * N; a, b = np.floor(t.min(0)).astype(int) - 2, np.ceil(t.max(0)).astype(int) + 3; used[max(a[1], 0):b[1], max(a[0], 0):b[0]] = True
    c = np.pad(used.cumsum(0).cumsum(1), ((1, 0), (1, 0))); w = next(w for w in (48, 36, 26, 18, 12) if (c[w:, w:] - c[:-w, w:] - c[w:, :-w] + c[:-w, :-w] == 0).any()); free = np.argwhere(c[w:, w:] - c[:-w, w:] - c[w:, :-w] + c[:-w, :-w] == 0); r, q = free[0]
    img = bpy.data.images.load(work + "/skin.png"); img.alpha_mode = "CHANNEL_PACKED"; px = np.array(img.pixels[:], np.float32).reshape(N, N, 4); g = np.linspace(0, 1, w)[None, :, None]; paint = {"lining": ((.05, .02, .03), m.get("lining", (.42, .07, .09))), "teeth": ((.55, .47, .36), (.96, .93, .82)), **({"tongue": (np.array(m["tongue"]) * .3, m["tongue"])} if "tongue" in m else {})}; kinds = list(paint)
    for i, (dark, light) in enumerate(paint.values()): px[r + i * w // len(kinds):r + (i + 1) * w // len(kinds), q:q + w, :3] = np.array(dark) * (1 - g) + np.array(light) * g
    if "gloss" in m: i = kinds.index("tongue"); wet = px[r + i * w // len(kinds):r + (i + 1) * w // len(kinds), q:q + w, :3]; wet += (np.array(m["gloss"]) - wet) * np.clip((g - .74) / .14, 0, 1)
    out = bpy.data.images.new("mouth", N, N, alpha=True); out.alpha_mode = "CHANNEL_PACKED"; out.pixels = px.ravel(); out.filepath_raw = work + "/skin_mouth.png"; out.file_format = "PNG"; out.save(); spot = lambda kind, t: ((q + 2 + t * (w - 4)) / N, (r + (kinds.index(kind) + .5) / len(kinds) * w) / N)
    bm = bmesh.new(); bm.from_mesh(me); uv = bm.loops.layers.uv.active; tag = bm.verts.layers.float.new("jaw"); V = lambda v: np.array(v.co); mid_of = lambda f: np.array(f.calc_center_median())
    faces = [f for f in bm.faces if inside(mid_of(f), .03)]; geom = list({*faces, *(e for f in faces for e in f.edges), *(v for f in faces for v in f.verts)})
    cut = {e for e in bmesh.ops.bisect_plane(bm, geom=geom, plane_co=Vector(P), plane_no=Vector(up), dist=1e-6)["geom_cut"] if isinstance(e, bmesh.types.BMEdge)}

    def runs(edges):
        """edges as connected runs: (edges, the two ends)"""
        left, out = set(edges), []
        while left:
            e = left.pop(); run, ends = [e], list(e.verts)
            for i in (0, 1):
                while nx := next((k for k in ends[i].link_edges if k in left), None): left.discard(nx); run.append(nx); ends[i] = nx.other_vert(ends[i])
            out.append((run, ends))
        return out
    width = lambda run: max(np.ptp([V(v) @ side for e in run for v in e.verts]), np.ptp([V(v) @ fwd for e in run for v in e.verts]))

    def groups(edges):
        left, out = set(edges), []
        while left:
            todo = [left.pop()]; g = list(todo)
            while todo:
                for v in todo.pop().verts:
                    for k in v.link_edges:
                        if k in left: left.discard(k); g.append(k); todo.append(k)
            out.append(g)
        return out
    lips = groups(cut); most = max(map(width, lips)); print("LIPS", sorted((round(float(width(g)), 3), len(g)) for g in lips)[::-1][:8]); lip = [e for g in lips if width(g) > .45 * most for e in g]; at_lip = {tuple(np.round(V(v), 6)) for e in lip for v in e.verts}; bmesh.ops.split_edges(bm, edges=lip)  # whiskers and fangs that cross the plane stay whole
    rims = {1: [], -1: []}
    for e in bm.edges:
        if e.is_boundary and all(tuple(np.round(V(v), 6)) in at_lip for v in e.verts): rims[1 if (mid_of(e.link_faces[0]) - P) @ up > 0 else -1].append(e)
    # everything that hangs on the lower lip in front of the hinge moves with the jaw, and whole whiskers even where they reach back past it
    bm.normal_update(); tree = BVHTree.FromBMesh(bm); thin = lambda f: (tree.ray_cast(f.calc_center_median() - f.normal * 1e-4, -f.normal)[3] or 9) < m.get("whisker", .02)
    todo = [e.link_faces[0] for e in rims[-1]]; low = set(todo)
    while todo:
        for e in todo.pop().edges:
            for f in e.link_faces:
                if f not in low and (thin(f) or (mid_of(f) - P) @ up < 0 < (mid_of(f) - H) @ fwd and abs((mid_of(f) - H) @ side) < half * 2): low.add(f); todo.append(f)
    for v in {v for f in low for v in f.verts}: t = min(max(((V(v) - H) @ fwd) / m.get("fade", .08), 0), 1); v[tag] = 1 if all(thin(f) for f in v.link_faces) else t * t * (3 - 2 * t)
    teeth = []
    for s, rim in rims.items():
        for run, ends in runs(rim):
            pts = list({v for k in run for v in k.verts}); C = np.mean([V(v) for v in pts], 0); span = width(run)
            if len(run) < 3: continue
            C = H * .35 + C * .65 if ends[0] is not ends[1] else C; C = C + up * ((P - C) @ up); mid = bm.verts.new(C + up * s * min(.22 * span, deep * .55)); mid[tag] = float(s < 0)
            for k in run + ([None] if ends[0] is not ends[1] else []):
                a, b = k.verts if k else ends; f = bm.faces.new((a, b, mid)); n = np.cross(V(b) - V(a), V(mid) - V(a)); f.smooth = True
                if n @ up * s > 0: f.normal_flip()
                for l in f.loops: l[uv].uv = spot("lining", m.get("depth", (.1, .9))[l.vert is mid])
            if m.get("teeth", True): teeth.append((s, pts, C))
            if s < 0 and "tongue" in m:  # rests on the lower jaw, broad and hollow along the middle, its tip a little raised
                f, x = (np.array([V(v) for v in pts]) - H).dot(np.stack([fwd, side], 1)).T; reach, rows = f.max(), []
                for u in np.linspace(0, 1, 9):
                    ahead = reach * (.05 + .77 * u); half_t = .56 * abs(x[abs(f - ahead) < .2 * reach]).max() * (1 - u ** 4 * .8) ** .5; top = (P - H) @ up - span * (.05 * (1 - u) ** 1.5 + .008); rows.append([(bm.verts.new(H + fwd * (ahead - .10 * reach * u * c * c) + side * half_t * c + up * (top - .07 * span * (1 - h) - .025 * span * h * math.exp(-(c / .3) ** 2))), .12 + .8 * h * (.35 + .65 * u)) for c, h in ((math.cos(a), math.sin(a) ** .7) for a in np.linspace(0, math.pi, 9))])
                    for v, _ in rows[-1]: t = min(max(ahead / m.get("fade", .08), 0), 1); v[tag] = t * t * (3 - 2 * t)
                for a, b in zip(rows, rows[1:]):
                    for quad in zip(a, a[1:], b[1:], b):
                        fc = bm.faces.new([v for v, _ in quad]); fc.smooth = True; fc.normal_update()
                        if np.array(fc.normal) @ up < 0: fc.normal_flip()
                        for l in fc.loops: l[uv].uv = spot("tongue", dict(quad)[l.vert])
    for s, pts, C in teeth:
        P2 = np.array([V(v) for v in pts]); f, x = (P2 - H) @ fwd, (P2 - H) @ side; reach = f.max(); n = m.get("teeth_n", 5)
        for sg in (-1, 1):
            for k in range(n):
                want = reach * (.97 - .62 * k / max(n - 1, 1)); near = np.nonzero((x * sg > 0) & (abs(f - want) < reach * .08))[0]
                if not len(near): continue
                root = P2[near[np.argmax(x[near] * sg)]]; root = C + (root - C) * .90 + up * 0; big = 1.9 if k == (1 if s > 0 else 0) else 1.0; h, r0 = m.get("tooth", .05) * big, m.get("tooth", .05) * .26 * big ** .5; tip = root - up * s * h - (root - C) * .06; rng = []
                for j in range(6): a = math.tau * j / 6; rng.append(bm.verts.new(root + up * s * r0 * .6 + (fwd * math.cos(a) + side * math.sin(a)) * r0))
                t = bm.verts.new(tip)
                for j in range(6):
                    a, b = rng[j], rng[(j + 1) % 6]; fc = bm.faces.new((a, b, t)); nn = np.cross(V(b) - V(a), tip - V(a))
                    if nn @ (V(a) - root) < 0: fc.normal_flip()
                    for l in fc.loops: l[uv].uv = spot("teeth", .95 if l.vert is t else .15)
                    fc.smooth = True
                if s < 0:
                    for v in rng + [t]: v[tag] = 1
    bm.normal_update()
    jaw = np.array([v[tag] for v in bm.verts]); bm.verts.layers.float.remove(tag); bm.to_mesh(me); bm.free(); print("MOUTH", len(teeth), "rims", int((jaw > .5).sum()), "jaw verts"); return jaw


def backs(ob, body):
    """The game draws a skin from outside only. Where a move shows more than 2 cm2 of a face from inside, as when feathers part, the face gets a second one on the same corners that looks the other way."""
    sc, me = bpy.context.scene, body.data; me.calc_loop_triangles(); tri = [t.vertices[:] for t in me.loop_triangles]; F, of = np.array(tri), [t.polygon_index for t in me.loop_triangles]; may = spec["backs"](coords(me)[F].mean(1)); pick = set()
    eyes = [np.array((math.sin(math.radians(a)) * math.cos(e), -math.cos(math.radians(a)) * math.cos(e), math.sin(e))) for a, e in ((0, .6), (40, .6), (-40, .6), (90, .35), (-90, .35), (140, .5), (-140, .5))]
    for t in ob.animation_data.nla_tracks:
        t.is_solo = True
        for i in range(9):
            sc.frame_set(round(t.strips[0].frame_end * i / 8)); now = body.evaluated_get(bpy.context.evaluated_depsgraph_get()); P = coords(now.to_mesh()); now.to_mesh_clear(); T = P[F]; n = np.cross(T[:, 1] - T[:, 0], T[:, 2] - T[:, 0]) * 5e3; mid = T.mean(1); tree = BVHTree.FromPolygons(P.tolist(), tri)
            for d in eyes:
                for f in np.nonzero(may & (n @ d < -2))[0]:
                    if tree.ray_cast(Vector(mid[f] + d * 1e-3), Vector(d))[0] is None: may[f] = False; pick.add(of[f])
        t.is_solo = False
    bm = bmesh.new(); bm.from_mesh(me); bm.faces.ensure_lookup_table(); new = bmesh.ops.duplicate(bm, geom=[bm.faces[i] for i in sorted(pick)])["geom"]; bmesh.ops.reverse_faces(bm, faces=[f for f in new if isinstance(f, bmesh.types.BMFace)]); bm.to_mesh(me); bm.free(); print("RIGGED backs for", len(pick), "faces, now", len(me.polygons))


def rig(outdir):
    bpy.ops.wm.open_mainfile(filepath=work + "/prep.blend"); sc = bpy.context.scene; body = bpy.data.objects["Body"]; me = body.data; me.materials.clear(); R = motion.Rig(spec["bones"]); jaw = cut_mouth(me, spec["mouth"]) if "mouth" in spec else None; co = coords(me); size = float(np.ptp(co, 0).max())
    # weights on a copy welded across the seams of the unwrap
    _, first, back = np.unique(np.round(co / (1e-4 * size)).astype(np.int64), axis=0, return_index=True, return_inverse=True); back = back.ravel(); me.calc_loop_triangles(); tri = np.empty(len(me.loop_triangles) * 3, np.int32); me.loop_triangles.foreach_get("vertices", tri); tri = back[tri.reshape(-1, 3)]; tri = tri[(tri[:, 0] != tri[:, 1]) & (tri[:, 1] != tri[:, 2]) & (tri[:, 0] != tri[:, 2])]
    B = [b for b in R.names if b not in ("root", "jaw")]; job = work + "/skin.npz"
    np.savez(job, v=co[first], f=tri, a=np.array([R.H[b] for b in B]), b=np.array([R.T[b] for b in B]), voxel=size * spec.get("voxel", .008), power=spec.get("power", 4.0), smooth=spec.get("smooth", 4), cap=-1, cap_z=0)
    subprocess.run([PY, os.path.join(os.path.dirname(os.path.abspath(__file__)), "people", "weights.py"), job, job + ".out.npz"], check=True, env=ENV); W = np.load(job + ".out.npz")["w"][back]
    if jaw is not None: B.append("jaw"); W = np.hstack([W * (1 - jaw[:, None]), jaw[:, None]])
    if "weights" in spec: W = spec["weights"](co, W, B, *([tri, back] if spec["weights"].__code__.co_argcount == 5 else []))  # a fourth and fifth parameter get the faces of the welded skin and each vertex's place in it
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
        N = max(1, round(secs * 30)); act = bpy.data.actions.new(clip); ob.animation_data.action = act; last, slid = {}, set()
        for f in range(N + 1): pose = motion.Pose(R); fn(pose, f / N * secs, secs); slid |= set(pose.slid)
        for f in range(N + 1):
            pose = motion.Pose(R); fn(pose, f / N * secs, secs); pose.solve()
            for n in R.names:
                pb = ob.pose.bones[n]; q = Matrix(M[n].T @ pose.local[n] @ M[n]).to_quaternion()
                if n in last and last[n].dot(q) < 0: q.negate()
                last[n] = q; pb.rotation_quaternion = q; pb.keyframe_insert("rotation_quaternion", frame=f)
                if n == "root" or n in slid: pb.location = Vector(M[n].T @ (pose.move if n == "root" else pose.slid.get(n, np.zeros(3)))); pb.keyframe_insert("location", frame=f)
                if n in pose.size: pb.scale = Vector(np.abs(M[n].T @ np.array(pose.size[n]))); pb.keyframe_insert("scale", frame=f)
        act.use_fake_user = True; t = ob.animation_data.nla_tracks.new(); t.name = clip; t.strips.new(clip, 0, act); ob.animation_data.action = None
        for pb in ob.pose.bones: pb.scale = (1, 1, 1); pb.location = (0, 0, 0); pb.rotation_quaternion = (1, 0, 0, 0)
    if "backs" in spec: backs(ob, body)
    out = f"{outdir}/{name}.glb"; bpy.ops.object.select_all(action="DESELECT"); ob.select_set(True); body.select_set(True)
    bpy.ops.export_scene.gltf(filepath=out, use_selection=True, export_format="GLB", export_materials="NONE", export_animation_mode="NLA_TRACKS", export_force_sampling=True, export_yup=True, export_skins=True)
    subprocess.run([PY, "-c", "import cv2,sys; cv2.imwrite(sys.argv[2], cv2.imread(sys.argv[1], cv2.IMREAD_UNCHANGED), [cv2.IMWRITE_WEBP_QUALITY, 90])", work + ("/skin_mouth.png" if jaw is not None else "/skin.png"), f"{outdir}/{name}.webp"], check=True, env=ENV); print("RIGGED", out, os.path.getsize(out))


prep(av[1]) if mode == "prep" else rig(av[2])
