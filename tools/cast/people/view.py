"""blender -b -P view.py -- rigged.glb lib.glb out.png clip[@azimuth] ... [--cols 8] [--size 300]: contact sheet, one clip per row"""
import bpy, sys, math, os, numpy as np
from mathutils import Vector
av = sys.argv[sys.argv.index("--") + 1:]; cols = int(av[av.index("--cols") + 1]) if "--cols" in av else 8; size = int(av[av.index("--size") + 1]) if "--size" in av else 300
pos = [x for i, x in enumerate(av) if not x.startswith("--") and not (i and av[i - 1].startswith("--"))]; glb, lib, out, clips = pos[0], pos[1], pos[2], pos[3:]
bpy.ops.wm.read_factory_settings(use_empty=True); sc = bpy.context.scene
bpy.ops.import_scene.gltf(filepath=lib); acts = {a.name.replace("_Armature", ""): a for a in bpy.data.actions}
for o in list(bpy.data.objects): bpy.data.objects.remove(o)
bpy.ops.import_scene.gltf(filepath=glb); arm = next(o for o in sc.objects if o.type == "ARMATURE"); arm.animation_data_create()
skin = os.path.splitext(glb)[0] + ".webp"
if os.path.exists(skin):
    m = bpy.data.materials.new("skin"); m.use_nodes = True; t = m.node_tree.nodes.new("ShaderNodeTexImage"); t.image = bpy.data.images.load(skin); b = m.node_tree.nodes["Principled BSDF"]; b.inputs["Roughness"].default_value = .8; m.node_tree.links.new(t.outputs[0], b.inputs["Base Color"])
    for o in sc.objects:
        if o.type == "MESH" and o.find_armature(): o.data.materials.clear(); o.data.materials.append(m)
w = bpy.data.worlds.new("w"); sc.world = w; w.use_nodes = True; w.node_tree.nodes["Background"].inputs[0].default_value = (.35, .37, .42, 1)
for rot, e, c in (((50, 0, 35), 3, (1, .95, .88)), ((65, 0, -120), 1.2, (.7, .8, 1))):
    l = bpy.data.lights.new("s", "SUN"); l.energy, l.color = e, c; o = bpy.data.objects.new("s", l); o.rotation_euler = [math.radians(x) for x in rot]; sc.collection.objects.link(o)
bpy.ops.mesh.primitive_plane_add(size=6); g = bpy.context.object; m = bpy.data.materials.new("g"); m.use_nodes = True; m.node_tree.nodes["Principled BSDF"].inputs["Base Color"].default_value = (.25, .26, .28, 1); g.data.materials.append(m)
cam = bpy.data.objects.new("c", bpy.data.cameras.new("c")); sc.collection.objects.link(cam); sc.camera = cam; cam.data.type = "ORTHO"; cam.data.ortho_scale = 2.5
sc.render.engine = "BLENDER_EEVEE"; sc.render.resolution_x = sc.render.resolution_y = size; sheet = np.zeros((len(clips) * size, cols * size, 4), np.float32)
for r, c in enumerate(clips):
    name, _, az = c.partition("@"); az = math.radians(float(az or 35)); el = math.radians(24); d = Vector((math.sin(az) * math.cos(el), -math.cos(az) * math.cos(el), math.sin(el)))
    act = acts.get(name) or next(a for n, a in acts.items() if n.startswith(name)); arm.animation_data.action = act
    if act.slots: arm.animation_data.action_slot = act.slots[0]
    f0, f1 = act.frame_range
    for i in range(cols):
        f = f0 + (f1 - f0) * i / cols; sc.frame_set(int(f), subframe=f % 1)
        p = arm.matrix_world @ arm.pose.bones["pelvis"].head; cam.location = Vector((p.x, p.y, .85)) + d * 8; cam.rotation_euler = (-d).to_track_quat("-Z", "Y").to_euler()
        fn = out + f".{r}.{i}.png"; sc.render.filepath = fn; bpy.ops.render.render(write_still=True); im = bpy.data.images.load(fn); px = np.empty(size * size * 4, np.float32); im.pixels.foreach_get(px)
        y = len(clips) - 1 - r; sheet[y * size:(y + 1) * size, i * size:(i + 1) * size] = px.reshape(size, size, 4); os.remove(fn)
o = bpy.data.images.new("s", cols * size, len(clips) * size); o.pixels.foreach_set(sheet.ravel()); o.filepath_raw = out; o.file_format = "PNG"; o.save(); print("SHEET", out)
