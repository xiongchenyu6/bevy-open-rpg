"""Finishes the skin of a rigged human-shaped model as cast.json asks ("water", "dye", "edges", "glow", see skin.py); shows head and chest.

blender -b -P finish.py -- <name> <dir with name.glb/.webp> <picture.png>
"""
import json, math, os, sys
import bpy, numpy as np
from mathutils import Vector
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import skin
name, where, out = sys.argv[sys.argv.index("--") + 1:][:3]; webp = f"{where}/{name}.webp"
asked = json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "cast.json")))["cast"][name]
bpy.ops.wm.read_factory_settings(use_empty=True); bpy.ops.import_scene.gltf(filepath=f"{where}/{name}.glb"); sc = bpy.context.scene; arm = next(o for o in sc.objects if o.type == "ARMATURE"); arm.data.pose_position = "REST"; body = next(o for o in sc.objects if o.type == "MESH" and o.find_armature())
rgb, a = skin.load(webp), None; me = body.data.copy(); me.transform(body.matrix_world); on = skin.Surface(me, len(rgb))
rgb, shine = skin.water(rgb, on, body, asked.get("water", [])); rgb = skin.edges(skin.dye(rgb, on, body, asked.get("dye", [])), on, body, asked.get("edges", []))
if "glow" in asked: rgb, a = skin.glow(rgb, on, me, asked["glow"], shine)
skin.save(webp, rgb, a); a = np.ones(rgb.shape[:2], np.float32) if a is None else a
N = rgb.shape[0]; m = bpy.data.materials.new("m"); m.use_nodes = True; nt = m.node_tree; b = nt.nodes["Principled BSDF"]; b.inputs["Roughness"].default_value = .8
def tex(n, c, space): im = bpy.data.images.new(n, N, N); im.colorspace_settings.name = space; im.pixels = np.dstack([c, np.ones((N, N), np.float32)]).ravel(); t = nt.nodes.new("ShaderNodeTexImage"); t.image = im; return t
t, g = tex("skin", rgb, "sRGB"), tex("glow", np.repeat((1 - a[..., None]) / .9 * .7, 3, 2), "Non-Color"); k = nt.nodes.new("ShaderNodeMath"); k.operation = "MULTIPLY"; k.inputs[1].default_value = 2.4; link = nt.links.new
link(t.outputs[0], b.inputs["Base Color"]); link(t.outputs[0], b.inputs["Emission Color"]); link(g.outputs[0], k.inputs[0]); link(k.outputs[0], b.inputs["Emission Strength"]); body.data.materials.clear(); body.data.materials.append(m)
w = bpy.data.worlds.new("w"); sc.world = w; w.use_nodes = True; w.node_tree.nodes["Background"].inputs[0].default_value = (.35, .37, .42, 1); l = bpy.data.objects.new("s", bpy.data.lights.new("s", "SUN")); l.data.energy = 2.5; l.rotation_euler = (.9, 0, .5); sc.collection.objects.link(l)
top = max((body.matrix_world @ Vector(c)).z for c in body.bound_box); cam = bpy.data.objects.new("c", bpy.data.cameras.new("c")); sc.collection.objects.link(cam); sc.camera = cam; cam.data.type = "ORTHO"; sc.render.engine = "BLENDER_EEVEE"; sc.view_settings.view_transform = "Standard"; sc.render.resolution_x = sc.render.resolution_y = 700; print("TOP %.2f" % top)
head = next((arm.matrix_world @ b.head_local for b in arm.data.bones if b.name.lower().startswith("head")), Vector((0, 0, top - .25)))
for i, (c, s) in enumerate(((head + Vector((0, 0, .10)), .55), (Vector((0, 0, head.z - .35)), 1.1))):
    cam.data.ortho_scale = s; cam.location = (c.x, -8, c.z); cam.rotation_euler = (math.pi / 2, 0, 0); sc.render.filepath = f"{out}.{i}.png"; bpy.ops.render.render(write_still=True); print("VIEW", i, "centre x %.2f z %.2f, %.2f m across" % (c.x, c.z, s))
