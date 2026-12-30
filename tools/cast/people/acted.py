"""Clips of our own, made from library clips: joints turned further, hands led to places. Degrees and metres as the armature stands: a person looks along -Y, the left hand is at +X.
A clip is (library clip, part(u) for u from 0 to 1 of its length, True if left and right are to change places, how many times as long it takes); part gives {bone: (nod, tip, turn), or for a hand the Vector along which it holds a blade}, {hand or foot: place of the wrist or ankle} and {the same: where its elbow or knee points}."""
import math
from mathutils import Euler, Matrix, Quaternion, Vector

ease = lambda u, a, b: (lambda x: x * x * (3 - 2 * x))(min(max((u - a) / (b - a), 0), 1))
wave = lambda u, n=1, lag=0.0: math.sin(math.tau * (n * u - lag))
WOUND = Vector((.17, -.19, .43))  # before her left knee: the shin of whoever sits there


def bind(u):
    """kneels upright, winds a bandage round a shin, pulls it tight and looks up at the face"""
    wind, pull = 1 - ease(u, .46, .54) + ease(u, .94, 1), ease(u, .52, .62) * (1 - ease(u, .74, .90)); up = ease(u, .60, .70) * (1 - ease(u, .84, .97)); a = math.tau * 3 * min(u / .5, 1)
    right = WOUND + Vector((-.075 - .035 * math.cos(a) * wind - .06 * pull, .03, .045 + .050 * math.sin(a) * wind + .06 * pull)); left = WOUND + Vector((.075 + .06 * pull, .03, .020 + .012 * wave(u, 6) * wind + .07 * pull))
    return {"spine_01": (7, 0, 5), "spine_02": (6, 0, 6), "spine_03": (4 - 3 * pull, 0, 6 + 2 * wave(u, 3) * wind), "neck_01": (-9 - 7 * up, 0, 8), "head": (-13 - 10 * up, -5 + 2 * wave(u, 1), 17)}, {"hand_l": left, "hand_r": right}, {"hand_l": (.9, .5, -.6), "hand_r": (-.9, .5, -.6)}


def wounded(u):
    """sits, leans back on one arm, holds the thigh of the leg that is hurt and fights for breath"""
    gasp = max(0, wave(u, 2)) ** 2
    return {"spine_01": (4, 0, 0), "spine_02": (3 - 3 * gasp, 0, -4), "spine_03": (4 - 5 * gasp, 0, -5), "neck_01": (0 - 5 * gasp, -5, -10), "head": (-2 - 14 * gasp, -7 + 3 * wave(u, 1), -18), "hand_r": (95, 0, 30)}, {"hand_r": Vector((-.175, -.075, .375 + .005 * wave(u, 2))), "foot_l": Vector((.17, -.36, .09))}, {"hand_r": (-.8, .7, .1), "foot_l": (.25, -1, .6)}


LIMB = {"hand": ("upperarm", "lowerarm"), "foot": ("thigh", "calf")}
def lurk(u):
    """waits with the chest open to whoever looks on, the blade low between itself and the other"""
    return {"spine_01": (-5, 0, 0), "spine_02": (-9, 0, 0), "spine_03": (-11 - 2 * wave(u, 1), 0, 0), "neck_01": (-14, 0, 0), "head": (-20 + 2 * wave(u, 1, .2), 4, 0), "hand_r": Vector((-.05, -.62, -.78 + .03 * wave(u, 1, .1)))}, {}, {}


def parry(u):
    """the same behind the blade, which lies across the chest"""
    turns, _, _ = lurk(u); return turns | {"hand_r": Vector((.66, .56, .50 + .03 * wave(u, 1, .1)))}, {"hand_r": Vector((.17, -.27, 1.12 + .012 * wave(u, 1)))}, {"hand_r": (-.5, -.6, -.7)}


def loom(u):
    """a heavy fighter who draws himself up, so that one sees his face from above"""
    swell = wave(u, 1); return {"spine_01": (-4, 0, 0), "spine_02": (-5 - swell, 0, 0), "spine_03": (-6 - 1.5 * swell, 0, 0), "neck_01": (-8, 0, 0), "head": (-9 + 2 * wave(u, 1, .2), 0, 0)}, {}, {}


def rear(u):
    """the same before a heavy blow: both fists high and wide, the chest bare"""
    swell = wave(u, 1); return {"spine_01": (-4, 0, 0), "spine_02": (-6 - swell, 0, 0), "spine_03": (-8 - 1.5 * swell, 0, 0), "neck_01": (-6, 0, 0), "head": (-8 + 2 * wave(u, 1, .2), 0, 0)}, {"hand_l": Vector((.57, .06, 1.67 + .025 * wave(u, 1, .1))), "hand_r": Vector((-.42, .20, 1.70 + .025 * wave(u, 1, .15)))}, {"hand_l": (.5, .2, -1), "hand_r": (-.7, .5, -.5)}


def bulwark(u):
    """the same behind his forearms, crossed before the chest"""
    turns, _, _ = loom(u); lift = .012 * wave(u, 1); return turns, {"hand_l": Vector((.12, -.385, 1.32 + lift)), "hand_r": Vector((.37, -.325, 1.22 + lift))}, {"hand_l": (.8, .2, -.6), "hand_r": (-.5, -.7, -.6)}


def roar(u):
    """crouches a little, then flings both arms wide, throws back his head and bellows, all of him trembling"""
    draw, out = ease(u, 0, .14) * (1 - ease(u, .20, .36)), ease(u, .20, .42) * (1 - ease(u, .74, .97)); shake = wave(u, 26) * out; way = lambda a, b: Vector(a).lerp(Vector(b), out)
    return {"spine_01": (4 * draw - 6 * out, 0, 0), "spine_02": (6 * draw - 9 * out, 0, 0), "spine_03": (8 * draw - 11 * out + .8 * shake, 0, 0), "neck_01": (4 * draw - 11 * out, 0, 0), "head": (6 * draw - 15 * out + 1.5 * shake, 0, 0)}, {"hand_l": way((.35, -.10, 1.24), (.43, .37, 1.20)), "hand_r": way((-.08, -.27, 1.02), (-.47, -.11, 1.20))}, {"hand_l": (.3, .6, -.6), "hand_r": (-.6, .3, -.6)}


def fireside(u):
    """sits cross-legged, holds both hands to a fire, rubs them once and looks into the flames"""
    rub = ease(u, .50, .60) * (1 - ease(u, .82, .94)); near = lambda side: Vector((side * (.15 - .115 * rub), -.44 + .10 * rub - .012 * side * wave(u, 9) * rub, .43 - .02 * rub + .008 * wave(u, 2, .1 * side)))
    return {"spine_01": (6, 0, 0), "spine_02": (5 + 1.5 * wave(u, 1), 0, 0), "spine_03": (3 + 1.5 * wave(u, 1), 0, 0), "neck_01": (2, 0, 0), "head": (4 - 3 * rub, 3 * wave(u, 1, .3), 5 * wave(u, 1, .1)), "hand_l": (-28 + 20 * rub, 0, 0), "hand_r": (-28 + 20 * rub, 0, 0)}, {"hand_l": near(1), "hand_r": near(-1)}, {"hand_l": (.8, .5, -.7), "hand_r": (-.8, .5, -.7)}


ACTED = {"fireside": ("meditate", fireside, False, 4), "bind": ("pray", bind, False, 1), "wounded": ("sit", wounded, False, 1), "sword_low": ("sword_ready", lurk, True, 1), "parry": ("sword_ready", parry, True, 1), "loom": ("ready", loom, False, 1), "rear": ("ready", rear, False, 1), "bulwark": ("ready", bulwark, False, 1), "roar": ("ready", roar, False, 2)}


def seen(arm, mirrored):
    """how every bone is turned and moved against its parent; mirrored: as in a looking-glass, whatever the axes of the bones"""
    if not mirrored: return {p.name: (p.rotation_quaternion.copy(), p.location.copy()) for p in arm.pose.bones}
    glass = Matrix.Diagonal((-1, 1, 1, 1)); other = lambda n: n[:-1] + {"l": "r", "r": "l"}[n[-1]] if n[-2:] in ("_l", "_r") else n; bones = arm.data.bones; now = {}
    for b in bones: twin = bones[other(b.name)]; now[b.name] = glass @ arm.pose.bones[twin.name].matrix @ twin.matrix_local.inverted() @ glass @ b.matrix_local
    return {b.name: (m.to_quaternion(), m.to_translation()) for b in bones for m in [((now[b.parent.name] @ b.parent.matrix_local.inverted() if b.parent else Matrix()) @ b.matrix_local).inverted() @ now[b.name]]}


def act(arm, base, part, mirrored, slow, name):
    """keys the clip `name` on the armature, frame by frame over the action `base`"""
    import bpy
    sc = bpy.context.scene; bones = arm.data.bones; order = [b for b in arm.pose.bones]; rel = {b.name: (b.parent.matrix_local.inverted() @ b.matrix_local if b.parent else b.matrix_local.copy()) for b in bones}; arm.animation_data.action = base; arm.animation_data.action_slot = base.slots[0]; a, b = (int(x) for x in base.frame_range); frames = []
    for i in range((b - a) * slow + 1): sc.frame_set(a + i // slow, subframe=i % slow / slow); frames.append(seen(arm, mirrored))
    new = bpy.data.actions.new(name); arm.animation_data.action = new; last = {}
    for i, was in enumerate(frames):
        turns, hands, poles = part(i / (len(frames) - 1)); q = {n: r.copy() for n, (r, _) in was.items()}
        def place(n): p = bones[n].parent; m = rel[n] @ Matrix.LocRotScale(was[n][1], q[n], None); return place(p.name) @ m if p else m
        def twist(n, r): m = place(n); h = m.to_translation(); q[n] = ((place(bones[n].parent.name) @ rel[n]).inverted() @ (Matrix.Translation(h) @ r.to_matrix().to_4x4() @ Matrix.Translation(-h) @ m)).to_quaternion()
        def bend(ends):
            for n, angles in turns.items():
                if (n in hands or n.startswith("hand")) != ends: continue
                twist(n, place(n).to_3x3().col[2].rotation_difference(angles) if isinstance(angles, Vector) else Euler([math.radians(k) for k in angles]).to_quaternion())
        bend(False)
        for hand, goal in hands.items():
            upper, lower = (LIMB[hand[:4]][k] + hand[4:] for k in (0, 1)); s, e, w = (place(n).to_translation() for n in (upper, lower, hand)); A, B = (e - s).length, (w - e).length; d = goal - s; L = min(d.length, .998 * (A + B)); d.normalize(); k = (A * A - B * B + L * L) / (2 * L); pole = Vector(poles[hand]); pole = (pole - d * pole.dot(d)).normalized()
            elbow = s + d * k + pole * math.sqrt(max(A * A - k * k, 0)); twist(upper, (e - s).rotation_difference(elbow - s)); e, w = (place(n).to_translation() for n in (lower, hand)); twist(lower, (w - e).rotation_difference(s + d * L - e))
        bend(True)
        for p in order:
            r = q[p.name]
            if p.name in last and last[p.name].dot(r) < 0: r.negate()
            last[p.name] = r; p.rotation_mode = "QUATERNION"; p.rotation_quaternion = r; p.keyframe_insert("rotation_quaternion", frame=i)
            if p.name in ("root", "pelvis"): p.location = was[p.name][1]; p.keyframe_insert("location", frame=i)
    return new
