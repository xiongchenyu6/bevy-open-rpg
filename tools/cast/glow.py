"""Lets eyes and embers of a human-shaped model shine: adds "glow" of cast.json to its skin (see skin.py) and shows head and chest.

blender -b -P glow.py -- <name> <dir with name.glb/.webp> <picture.png>
"""
import json, math, os, subprocess, sys
import bpy, numpy as np
from mathutils import Vector
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import skin
name, where, out = sys.argv[sys.argv.index("--") + 1:][:3]; PY = os.environ["GAMES_ART"] + "/venv/bin/python"; ENV = {k: v for k, v in os.environ.items() if not k.startswith("PYTHON")}
spots = json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "cast.json")))["cast"][name].get("glow", [])
bpy.ops.wm.read_factory_settings(use_empty=True); bpy.ops.import_scene.gltf(filepath=f"{where}/{name}.glb"); sc = bpy.context.scene; arm = next(o for o in sc.objects if o.type == "ARMATURE"); arm.data.pose_position = "REST"; body = next(o for o in sc.objects if o.type == "MESH" and o.find_armature())
tmp = out + ".npy"; webp = f"{where}/{name}.webp"
subprocess.run([PY, "-c", "import cv2, numpy as np, sys; np.save(sys.argv[2], cv2.imread(sys.argv[1], 1)[::-1, :, ::-1])", webp, tmp], check=True, env=ENV); rgb = np.load(tmp).astype(np.float32) / 255
me = body.data.copy(); me.transform(body.matrix_world); rgb, a = skin.glow(rgb, me, spots)
np.save(tmp, (np.dstack([rgb[..., ::-1], a])[::-1] * 255 + .5).astype(np.uint8))
subprocess.run([PY, "-c", "import cv2, numpy as np, sys; cv2.imwrite(sys.argv[1], np.load(sys.argv[2]), [cv2.IMWRITE_WEBP_QUALITY, 90])", webp, tmp], check=True, env=ENV); os.remove(tmp)
N = rgb.shape[0]; m = bpy.data.materials.new("m"); m.use_nodes = True; nt = m.node_tree; b = nt.nodes["Principled BSDF"]; b.inputs["Roughness"].default_value = .8
def tex(n, c, space): im = bpy.data.images.new(n, N, N); im.colorspace_settings.name = space; im.pixels = np.dstack([c, np.ones((N, N), np.float32)]).ravel(); t = nt.nodes.new("ShaderNodeTexImage"); t.image = im; return t
t, g = tex("skin", rgb, "sRGB"), tex("glow", np.repeat((1 - a[..., None]) / .9 * .7, 3, 2), "Non-Color"); k = nt.nodes.new("ShaderNodeMath"); k.operation = "MULTIPLY"; k.inputs[1].default_value = 2.4; link = nt.links.new
link(t.outputs[0], b.inputs["Base Color"]); link(t.outputs[0], b.inputs["Emission Color"]); link(g.outputs[0], k.inputs[0]); link(k.outputs[0], b.inputs["Emission Strength"]); body.data.materials.clear(); body.data.materials.append(m)
w = bpy.data.worlds.new("w"); sc.world = w; w.use_nodes = True; w.node_tree.nodes["Background"].inputs[0].default_value = (.35, .37, .42, 1); l = bpy.data.objects.new("s", bpy.data.lights.new("s", "SUN")); l.data.energy = 2.5; l.rotation_euler = (.9, 0, .5); sc.collection.objects.link(l)
top = max((body.matrix_world @ Vector(c)).z for c in body.bound_box); cam = bpy.data.objects.new("c", bpy.data.cameras.new("c")); sc.collection.objects.link(cam); sc.camera = cam; cam.data.type = "ORTHO"; sc.render.engine = "BLENDER_EEVEE"; sc.view_settings.view_transform = "Standard"; sc.render.resolution_x = sc.render.resolution_y = 700; print("TOP %.2f" % top)
head = next((arm.matrix_world @ b.head_local for b in arm.data.bones if b.name.lower().startswith("head")), Vector((0, 0, top - .25)))
for i, (c, s) in enumerate(((head + Vector((0, 0, .10)), .55), (Vector((0, 0, head.z - .35)), 1.1))):
    cam.data.ortho_scale = s; cam.location = (c.x, -8, c.z); cam.rotation_euler = (math.pi / 2, 0, 0); sc.render.filepath = f"{out}.{i}.png"; bpy.ops.render.render(write_still=True); print("VIEW", i, "centre x %.2f z %.2f, %.2f m across" % (c.x, c.z, s))
