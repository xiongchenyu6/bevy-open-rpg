"""blender -b -P contacts.py -- lib.glb clip... : length, and when a hand or foot is fastest and farthest forward"""
import bpy, sys, numpy as np
args = sys.argv[sys.argv.index("--") + 1:]
bpy.ops.wm.read_factory_settings(use_empty=True); bpy.ops.import_scene.gltf(filepath=args[0])
arm = next(o for o in bpy.context.scene.objects if o.type == "ARMATURE"); fps = bpy.context.scene.render.fps
tips = [b.name for b in arm.pose.bones if b.name in ("hand_l", "hand_r", "foot_l", "foot_r")]; hip = next(b.name for b in arm.pose.bones if b.name in ("pelvis", "hips"))
for name in args[1:]:
    act = bpy.data.actions.get(name) or next((a for a in bpy.data.actions if a.name.split("_Arm")[0] == name), None)
    if not act: print("CLIP", name, "missing"); continue
    if not arm.animation_data: arm.animation_data_create()
    arm.animation_data.action = act
    if act.slots: arm.animation_data.action_slot = act.slots[0]
    a, b = map(int, act.frame_range); P = {t: [] for t in tips}; H = []
    for f in range(a, b + 1):
        bpy.context.scene.frame_set(f); H.append((arm.matrix_world @ arm.pose.bones[hip].head)[:])
        for t in tips: P[t].append((arm.matrix_world @ arm.pose.bones[t].tail)[:])
    H = np.array(H); out = []
    for t in tips:
        p = np.array(P[t]); v = np.linalg.norm(np.diff(p - H, axis=0), axis=1) * fps; reach = -(p - H)[:, 1]; i = v.argmax(); j = reach.argmax()
        out.append((v[i], f"{t} fast {v[i]:.1f}@{i/fps:.2f} far {reach[j]:.2f}@{j/fps:.2f}"))
    out.sort(reverse=True); print("CLIP", name, f"len {(b-a)/fps:.2f} root {np.ptp(H[:,1]):.2f}", "|", " | ".join(o[1] for o in out[:2]))
