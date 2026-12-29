"""blender -b -P speeds.py -- lib.glb : metres per second each looping clip covers, from the planted foot"""
import bpy, sys, numpy as np
bpy.ops.wm.read_factory_settings(use_empty=True); bpy.ops.import_scene.gltf(filepath=sys.argv[-1])
arm = next(o for o in bpy.context.scene.objects if o.type == "ARMATURE"); feet = [b.name for b in arm.pose.bones if b.name in ("foot_l", "foot_r", "ball_l", "ball_r")]; fps = bpy.context.scene.render.fps
for name in ("walk", "stroll", "walk_light", "limp", "sneak", "jog", "run", "run_light", "sprint", "shamble", "lurch", "carry"):
    act = bpy.data.actions.get(name) or next((a for a in bpy.data.actions if a.name.split("_Arm")[0] == name), None)
    if not act: print("SPEED", name, "missing"); continue
    if not arm.animation_data: arm.animation_data_create()
    arm.animation_data.action = act
    if hasattr(act, "slots") and act.slots: arm.animation_data.action_slot = act.slots[0]
    a, b = map(int, act.frame_range); P = {f: [] for f in feet}
    for f in range(a, b + 1):
        bpy.context.scene.frame_set(f)
        for n in feet: P[n].append((arm.matrix_world @ arm.pose.bones[n].head)[:])
    v = []
    for n in feet:
        p = np.array(P[n]); low = p[:, 2] < p[:, 2].min() + .03; d = np.diff(p[:, 1]) * fps; v += list(d[low[1:] & low[:-1]])
    print("SPEED", name, "%.2f m/s" % np.median(v), "length %.2f s" % ((b - a) / fps))
