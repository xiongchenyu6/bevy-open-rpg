"""xargs -a clips.txt blender -b -P clips.py -- assets/people/human.glb   merges library clips (clip=name) into one GLB on the shared skeleton, and adds those of acted.py
Only rotations plus hip travel are kept, so the clips fit any character rigged by rig.py."""
import bpy, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import acted
A = os.environ.get("GAMES_ART", os.path.expanduser("~/.cache/games-art")) + "/anim/mesh2motion-app/static/assets/human/"
out, clips = sys.argv[sys.argv.index("--") + 1], sys.argv[sys.argv.index("--") + 2:]
KEEP = {"root", "pelvis", "spine_01", "spine_02", "spine_03", "neck_01", "head"} | {f"{n}_{s}" for s in "lr" for n in ("clavicle", "upperarm", "lowerarm", "hand", "thigh", "calf", "foot", "ball")}
bpy.ops.wm.read_factory_settings(use_empty=True); bpy.context.scene.render.fps = 30
bpy.ops.import_scene.gltf(filepath=A + "skeleton.glb"); arm = next(o for o in bpy.data.objects if o.type == "ARMATURE"); arm.name = "Armature"
for o in [o for o in bpy.data.objects if o != arm]: bpy.data.objects.remove(o)
bpy.context.view_layer.objects.active = arm; arm.select_set(True); bpy.ops.object.mode_set(mode="EDIT")
for b in list(arm.data.edit_bones):
    if b.name not in KEEP: arm.data.edit_bones.remove(b)
bpy.ops.object.mode_set(mode="OBJECT"); arm.animation_data_create()
def curves(act):
    for layer in act.layers:
        for strip in layer.strips:
            for bag in strip.channelbags: yield bag
def track(name, act):
    t = arm.animation_data.nla_tracks.new(); t.name = name; s = t.strips.new(name, int(act.frame_range[0]), act); s.name = name; t.mute = True
    if hasattr(s, "action_slot") and act.slots: s.action_slot = act.slots[0]
    print("CLIP", name, round((act.frame_range[1] - act.frame_range[0]) / 30, 2), "s")
for c in clips:
    f, _, name = c.partition("="); name = name or f; before = set(bpy.data.actions), set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=A + f"animations/{f}.glb"); act = next(iter(set(bpy.data.actions) - before[0]))
    for o in set(bpy.data.objects) - before[1]: bpy.data.objects.remove(o)
    for bag in curves(act):
        for fc in list(bag.fcurves):
            bone = fc.data_path.split('"')[1] if '"' in fc.data_path else ""; ch = fc.data_path.rsplit(".", 1)[-1]
            if bone not in KEEP or ch == "scale" or (ch == "location" and bone not in ("pelvis", "root")): bag.fcurves.remove(fc)
    act.name = name; track(name, act)
for name, (base, part, mirrored) in acted.ACTED.items(): act = acted.act(arm, bpy.data.actions[base], part, mirrored, name); arm.animation_data.action = None; track(name, act)
bpy.ops.export_scene.gltf(filepath=out, export_animation_mode="NLA_TRACKS", export_yup=True, export_optimize_animation_size=True, export_def_bones=False, export_force_sampling=True)
print("LIB", out, os.path.getsize(out))
