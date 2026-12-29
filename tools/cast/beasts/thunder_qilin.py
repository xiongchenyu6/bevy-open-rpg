"""Thunder qilin: a horse's body with antlers; mane and tail follow late."""
import math
from . import fourlegged
from .fourlegged import Eye, Leg, Lining, Pose, Posture, Skin, Strand, View, agree, along, alive, blur, close, curve, dye, ease, fade, flow, grain, leaf, limb, linked, loosen, mix, noise, np, painting, pieces, ramp, shades, spread, stride, tidy, tiles, tress, turn, world

HEIGHT = 2.35
EYES = Eye((.120, -1.037, 1.740), (.94, -.345, -.02), (0, .92, .36))
NECK = Lining((0, -.387, 1.182), (0, -.86, 1.70))  # under the skin of neck and withers, where the hair is cut off and leaves slits
UNWRAP = spread(lambda c: np.where((c[:, 1] < -.78) & (c[:, 2] > 1.38) & (c[:, 2] < 2.0) & (abs(c[:, 0]) < .2), 2.2, 1.0) * np.where(EYES.near(c) < .075, 1.6, 1.0) * np.where(NECK.inside(c), .5, 1.0))  # more for the face and most for the eyes, less for what lies under the skin
BONES = [("root", None, (0, 0, 0), (0, 0, .2)), ("hips", "root", (0, .42, 1.15), (0, .66, 1.20)), ("spine", "hips", (0, .24, 1.12), (0, -.08, 1.10)), ("chest", "spine", (0, -.08, 1.10), (0, -.52, 1.08)),
         ("neck1", "chest", (0, -.50, 1.20), (0, -.63, 1.40)), ("neck2", "neck1", (0, -.63, 1.40), (0, -.72, 1.58)), ("neck3", "neck2", (0, -.72, 1.58), (0, -.80, 1.74)), ("head", "neck3", (0, -.80, 1.74), (0, -1.24, 1.56)), ("jaw", "head", (0, -.98, 1.58), (0, -1.20, 1.47)),
         ("ear_l", "head", (.110, -.900, 1.790), (.310, -.888, 1.879)), ("ear_r", "head", (-.110, -.900, 1.790), (-.310, -.888, 1.879)), ("forelock", "head", (0, -.83, 1.88), (0, -1.09, 1.80)), *EYES.bones(),
         ("mane_a1", "neck3", (0, -.62, 1.86), (0, -.48, 1.90)), ("mane_a2", "mane_a1", (0, -.48, 1.90), (0, -.33, 1.83)), ("mane_b1", "neck2", (0, -.46, 1.66), (0, -.32, 1.65)), ("mane_b2", "mane_b1", (0, -.32, 1.65), (0, -.16, 1.57)), ("mane_c1", "neck1", (0, -.32, 1.52), (0, -.18, 1.48)), ("mane_c2", "mane_c1", (0, -.18, 1.48), (0, -.04, 1.38))] + [
         (f"lock_{s}{i + 1}", f"lock_{s}{i}" if i else "neck3", (k * a[0], *a[1:]), (k * b[0], *b[1:])) for s, k in (("l", 1), ("r", -1)) for i, (a, b) in enumerate(zip([(.19, -.77, 1.74), (.25, -.75, 1.50), (.29, -.69, 1.24)], [(.25, -.75, 1.50), (.29, -.69, 1.24), (.24, -.82, .88)]))] + [
         ("tail1", "hips", (0, .64, 1.33), (0, .82, 1.40)), ("tail2", "tail1", (0, .82, 1.40), (.02, 1.00, 1.26)), ("tail3", "tail2", (.02, 1.00, 1.26), (.02, .98, 1.00)), ("tail4", "tail3", (.02, .98, 1.00), (.04, .92, .75)), ("tail5", "tail4", (.04, .92, .75), (.14, 1.14, .62))] + [
         b for s, k, d in (("l", 1, 0), ("r", -1, .10)) for b in ((f"blade_{s}", "chest", (k * .11, -.40, 1.26), (k * .18, -.68, 1.00)), (f"arm_{s}", f"blade_{s}", (k * .18, -.68, 1.00), (k * .20, -.48 + d, .76)))] + [
         ("fore_l", "arm_l", (.20, -.48, .76), (.230, -.585, .45)), ("shin_l", "fore_l", (.230, -.585, .45), (.232, -.590, .20)), ("hoof_l", "shin_l", (.232, -.590, .20), (.24, -.80, .06)),
         ("fore_r", "arm_r", (-.20, -.38, .76), (-.245, -.385, .45)), ("shin_r", "fore_r", (-.245, -.385, .45), (-.248, -.350, .20)), ("hoof_r", "shin_r", (-.248, -.350, .20), (-.268, -.56, .06)),
         ("thigh_l", "hips", (.15, .44, 1.13), (.23, .33, .81)), ("shank_l", "thigh_l", (.23, .33, .81), (.225, .675, .56)), ("rear_l", "shank_l", (.225, .675, .56), (.252, .685, .20)), ("heel_l", "rear_l", (.252, .685, .20), (.279, .50, .02)),
         ("thigh_r", "hips", (-.15, .42, 1.13), (-.24, .29, .81)), ("shank_r", "thigh_r", (-.24, .29, .81), (-.240, .570, .54)), ("rear_r", "shank_r", (-.240, .570, .54), (-.291, .480, .21)), ("heel_r", "rear_r", (-.291, .480, .21), (-.30, .30, .06))]
HAIR = [n for n, *_ in BONES if n.startswith(("mane", "lock", "forelock"))]


EARS_BACK = np.array([2.6, -.7, 1.95])  # nod, tip and turn of the left ear for every degree that they are laid back: past the hair and behind the antlers
TUFTS = ((.011, (.105, -.893, 1.802), (.146, -.910, 1.822), (.192, -.916, 1.851), (.237, -.905, 1.878)), (.013, (.104, -.891, 1.793), (.164, -.907, 1.811), (.231, -.908, 1.840), (.290, -.893, 1.883)), (.011, (.115, -.884, 1.789), (.167, -.892, 1.798), (.224, -.890, 1.817), (.273, -.880, 1.849)))  # hair in the hollow of the left ear
POLL = ((-.900, 1.852, .001, .001), (-.885, 1.846, .030, .010), (-.850, 1.838, .070, .028), (-.800, 1.840, .100, .048), (-.740, 1.844, .118, .066), (-.670, 1.850, .126, .078), (-.600, 1.856, .126, .084), (-.530, 1.862, .112, .080), (-.460, 1.866, .060, .048), (-.420, 1.868, .001, .001))  # the round front of the mane, from the forelock up to the crest: a line along the middle with half width and half height
SIDE = ((.028, (.145, -.500, 1.510), (.162, -.430, 1.450), (.182, -.350, 1.392), (.190, -.260, 1.345), (.192, -.170, 1.318), (.185, -.080, 1.318)), (.024, (.135, -.420, 1.480), (.162, -.340, 1.430), (.173, -.250, 1.375), (.169, -.150, 1.338), (.149, -.050, 1.325), (.135, .040, 1.340)), (.024, (.170, -.545, 1.520), (.193, -.505, 1.455), (.216, -.455, 1.395), (.243, -.395, 1.340), (.260, -.325, 1.300), (.267, -.255, 1.288)))  # locks over the lower edge of the mane on the left: half width, then places from the root to the point
TAIL = ((-.034, -.105, 18, .040, .035), (-.016, -.055, -8, .046, .030), (.004, .000, 34, .046, .050), (.022, .050, -14, .046, .030), (.040, .110, 12, .040, .040), (-.010, -.030, 72, .036, .055), (.032, .085, 62, .036, .050), (-.040, -.100, 56, .034, .050))  # locks laid over the tail: across at the root and at the end (m), where they end around its bend (degrees), half width, how far the end stands off
EARS = ((.099, -.888, 1.790), (.167, -.891, 1.821), (.251, -.889, 1.861), (.338, -.888, 1.922))
ANTLERS = (((.070, -.900, 1.810, .036), (.100, -.890, 1.880, .036), (.150, -.850, 1.955, .029), (.222, -.765, 2.045, .0245), (.292, -.680, 2.125, .0215), (.342, -.622, 2.230, .0175), (.358, -.615, 2.350, .0120), (.342, -.655, 2.480, .0010)),
           ((.160, -.838, 1.965, .016), (.200, -.818, 2.050, .0175), (.228, -.808, 2.150, .0140), (.238, -.822, 2.250, .0085), (.230, -.852, 2.335, .0010)), ((.078, -.930, 1.840, .020), (.118, -.982, 1.900, .0215), (.150, -1.030, 1.970, .0170), (.166, -1.052, 2.055, .0105), (.163, -1.042, 2.150, .0010)))  # beam, upper tine and brow tine of the left side, each point with its radius
FORELOCK = ((.022, (-.004, -.815, .006), (-.012, -.870, .030), (-.020, -.945, .036), (-.022, -1.020, .028), (-.008, -1.090, .018), (.020, -1.140, .016)), (.019, (.016, -.820, .006), (.034, -.880, .028), (.046, -.950, .032), (.048, -1.020, .024), (.036, -1.075, .014), (.012, -1.105, .016)), (.018, (-.022, -.820, .006), (-.044, -.880, .026), (-.060, -.945, .030), (-.070, -1.005, .022), (-.070, -1.055, .012), (-.054, -1.095, .012)),
            (.015, (.032, -.828, .005), (.056, -.875, .022), (.072, -.925, .022), (.084, -.970, .014), (.092, -1.015, .009), (.092, -1.055, .010)), (.014, (-.034, -.830, .005), (-.058, -.870, .020), (-.076, -.915, .020), (-.090, -.955, .012), (-.100, -.995, .009), (-.104, -1.030, .010)), (.012, (.006, -.818, .010), (.010, -.875, .046), (.006, -.945, .054), (-.006, -1.010, .044), (-.028, -1.065, .030), (-.054, -1.100, .022)), (.012, (-.008, -.818, .010), (-.004, -.880, .044), (.010, -.950, .050), (.030, -1.010, .038), (.056, -1.050, .024), (.080, -1.075, .018)))  # locks from the poll to between the eyes: half width, then across, back and off the skull
CREST = ((.034, (.000, -.850, .006), (.004, -.780, .016), (.012, -.690, .016), (.024, -.590, .012), (.044, -.490, .012), (.080, -.400, .024)), (.034, (-.024, -.846, .006), (-.042, -.780, .016), (-.058, -.690, .014), (-.074, -.600, .012), (-.100, -.510, .014), (-.140, -.430, .026)), (.033, (.026, -.846, .006), (.046, -.780, .016), (.070, -.690, .014), (.094, -.600, .012), (.126, -.520, .014), (.168, -.450, .026)),
         (.030, (-.046, -.838, .006), (-.076, -.775, .012), (-.098, -.700, .010), (-.116, -.630, .008), (-.130, -.560, .010), (-.140, -.490, .018)), (.028, (.050, -.838, .006), (.082, -.770, .012), (.106, -.700, .010), (.126, -.635, .008), (.142, -.575, .010), (.152, -.515, .018)), (.024, (.010, -.848, .010), (-.002, -.770, .026), (-.012, -.670, .024), (-.026, -.560, .020), (-.034, -.440, .022), (-.024, -.330, .040)))  # and from there back over the mane


def ADD(bm, paint):
    """The generated model has a fold in the chest, hair that is one surface with the neck, and blunt antlers and ears: the fold is closed, the hair cut free, the rest made new, and it gets eyes of its own."""
    import bmesh
    from mathutils import Vector
    from mathutils.bvhtree import BVHTree
    agree(bm); slit = [f for f in bm.faces if abs((c := f.calc_center_median()).x) < .024 and c.y < -.68 and .70 < c.z < 1.22]; lip = {v for f in slit for v in f.verts}; bmesh.ops.delete(bm, geom=slit, context="FACES")
    close(bm, paint, list({e for v in lip if v.is_valid for e in v.link_edges if e.is_boundary}), (.05, .42, .43))
    bm.faces.ensure_lookup_table(); bm.edges.index_update(); bm.faces.index_update(); r, g, b = shades(bm).T; at = np.array([f.calc_center_median() for f in bm.faces]); x, y, z = at.T; size = np.array([f.calc_area() for f in bm.faces]); pairs = np.array([[f.index for f in e.link_faces] for e in bm.edges if len(e.link_faces) == 2])
    grey = blur(np.clip((r / np.maximum(g, .02) - .5) / .3, 0, 1) * (r - b < .06), pairs, 3, size=size); gold = (z > 2.07) & (y < -.45) | (z > 1.80) & (abs(x) > .07) & (y < -.45) & (r > 1.2 * b + .02); antler = blur(gold * 1.0, pairs, 2) > .12; hair = (grey > .45) & (y < .3) & (z > .8) & ((y > -.92) | (z > 1.76)) & ~antler
    far, up = along(np.column_stack([abs(x), y, z]), (.10, -.86, 1.80), (.28, -.78, 1.91)); ear = (far < .085) & (up > .10) & (abs(x) > .10) & (z > 1.77) & ~hair & ~antler; off = [bm.faces[i] for i in np.nonzero(ear | antler)[0]]
    loosen(bm, paint, [bm.faces[i] for i in np.nonzero(hair)[0]], (.05, .40, .41), (.72, .74, .76)); bmesh.ops.delete(bm, geom=[f for f in off if f.is_valid], context="FACES")
    trunk = set(max(pieces(bm), key=len)); bmesh.ops.delete(bm, geom=[f for f in bm.faces if f not in trunk and ((c := f.calc_center_median()).y < -.80 and c.z > 1.78 and abs(c.x) < .16 or along(np.array([[abs(c.x), c.y, c.z]]), (.150, -.830, 1.835), (.225, -.800, 1.885))[0][0] < .045)], context="FACES"); rim = {v for f in trunk for v in f.verts if any(e.is_boundary for e in v.link_edges) and v.co.z > 1.7}; close(bm, paint, [e for e in bm.edges if e.is_boundary and e.verts[0] in rim], (.05, .40, .41)); close(bm, paint, list(bm.edges))
    trunk = {f for f in trunk if f.is_valid}; tree = lambda faces: (bm.verts.index_update(), BVHTree.FromPolygons([v.co.copy() for v in bm.verts], [[v.index for v in f.verts] for f in faces]))[1]; skull = tree(trunk)
    for v in {v for f in bm.faces if f not in trunk for v in f.verts if abs(v.co.x) < .15 and v.co.z > 1.7}:  # the mane rises from the poll
        k = float(fade(-v.co.y, .52, .74) * fade(-abs(v.co.x), -.15, -.10)); under = k and skull.ray_cast(Vector((max(min(v.co.x, .09), -.09), v.co.y, 3)), Vector((0, 0, -1)))[0]
        if under and v.co.z > under.z + .02: v.co.z -= k * (v.co.z - under.z - .02) * .92
    flat = [v for v in bm.verts if v in rim or v.co.z > 1.865 and -1.03 < v.co.y < -.95 and any(f in trunk for f in v.link_faces)]  # where hair and antlers were cut off, and the stumps of the old brow tines
    for _ in range(12): bmesh.ops.smooth_vert(bm, verts=flat, factor=.5, use_axis_x=True, use_axis_y=True, use_axis_z=True)
    hangs = lambda v: abs(v.co.x) > .18 and v.co.y < -.57 and v.co.z < 1.56; length = lambda f: max(e.calc_length() for e in f.edges); trunk = set(max(pieces(bm), key=len)); hair = [f for f in bm.faces if f not in trunk]
    bmesh.ops.delete(bm, geom=[f for f in hair if length(f) > .155 and 0 < sum(map(hangs, f.verts)) < 3 or length(f) > .08 and 2 * f.calc_area() / length(f) < .005 and (c := f.calc_center_median()).y < -.70 and abs(c.x) > .15 and 1.0 < c.z < 1.75], context="FACES")  # sheets and threads that tie the hanging locks to the mane or to each other
    while loose := [f for f in bm.faces if f not in trunk and sum(e.is_boundary for e in f.edges) > 1 and 2 * f.calc_area() / length(f) < .006]: bmesh.ops.delete(bm, geom=loose, context="FACES")  # threads that lie loose along a lock
    bmesh.ops.delete(bm, geom=[f for p in pieces(bm) if sum(f.calc_area() for f in p) < .008 for f in p], context="FACES")  # crumbs
    bare = tree(trunk); limb(bm, paint, [(0, *row, (.72, .74, .76)) for row in POLL], (0, 0, 1), 16)
    full = tree(bm.faces); top = lambda x, y, up=0, on=bare: (x, y, on.ray_cast(Vector((x, y, 3)), Vector((0, 0, -1)))[0].z + up); EYES.add(bm, paint); white, teal = (.72, .74, .76), (.05, .40, .41)
    for x, to, end, half, lift in TAIL:  # the top of the tail is one flat band
        u = np.linspace(0, 1, 9); a = 146 + (end - 146) * u; r = np.interp(a, (-15, 0, 15, 30, 45, 60, 75, 90, 105, 120, 135, 146), (.300, .288, .280, .278, .279, .288, .302, .309, .322, .318, .306, .268)) + .004 + lift * u ** 3; x = x + (to - x) * u + .010 * np.sin(5 * u + 40 * x) * u; a = np.radians(a)
        tress(bm, paint, np.stack([x, .86 + r * np.cos(a), 1.12 + r * np.sin(a)], 1), np.stack([4 * x, np.cos(a), np.sin(a)], 1), half, .016, white)
    limb(bm, paint, [(0, .53, 1.300, .050, .046, white), (0, .62, 1.318, .056, .050, white), (0, .70, 1.352, .062, .050, white), (.002, .79, 1.378, .070, .044, white), (.004, .88, 1.372, .074, .036, white), (.006, .97, 1.335, .070, .020, white)], (0, 0, 1), 10)  # the root of the tail, and locks that grow on the croup
    for x, y, to in ((-.052, .555, -.092), (-.026, .505, -.048), (.000, .480, .004), (.026, .510, .054), (.052, .560, .098)): tress(bm, paint, [top(x, y, .002), top(x * 1.1, y + .06, .012), (x * 1.25, .665, 1.392 - 3 * x * x), (.6 * x + .4 * to, .755, 1.434 - 4 * to * to), (to, .860, 1.436 - 6 * to * to), (1.1 * to, .955, 1.402 - 7 * to * to)], [(4 * x, -.2, 1), (4 * x, 0, 1), (5 * x, -.3, 1), (4 * to, -.1, 1), (4 * to, .1, 1), (4 * to, .4, 1)], .030, .015, white, root=0)
    for half, *lock in FORELOCK: tress(bm, paint, [top(*p) for p in lock], [(4 * x, -.4 * i / 5, 1) for i, (x, *_) in enumerate(lock)], half, .009, white, root=0)
    for half, *lock in CREST: tress(bm, paint, [top(*p, full) for p in lock], [(3 * x, -.5 + .2 * i, 1) for i, (x, *_) in enumerate(lock)], half, .013, white, root=0)
    for half, *lock in SIDE: tress(bm, paint, lock, [(1, 0, .35)] * len(lock), half, .012, white, root=0)
    for k in (1, -1):
        for part in ANTLERS: limb(bm, paint, [(k * x, y, z, w, w, (.80, .58, .20)) for x, y, z, w in part], (0, -1, .2), 8, .030)
        leaf(bm, paint, [(k * x, y, z) for x, y, z in EARS], (k * .30, -.97, -.43), .052, teal, (.02, .12, .13))
        for half, *lock in TUFTS: tress(bm, paint, [(k * x, y, z) for x, y, z in lock], [(k * .30, -.97, -.43)] * len(lock), half, .006, white, root=0)
    NECK.add(bm, paint, bare, teal)
    tidy(bm)


MOUTH = {"at": (0, -1.2, 1.49), "hinge": (0, -1.03, 1.56), "forward": (0, -.93, -.36), "up": (0, -.36, .93), "chin": .08, "half": .10, "tooth": .014, "tongue": (.80, .36, .42)}


BODY, MANE, TAIL_, FORELOCK_, ANTLER, EAR, BALL, RIM, LID, CORE = range(10)


def kinds(V, corners):
    """what every triangle (or edge) belongs to: the body, the hair that ADD has cut free, or one of the pieces that it has made"""
    n = linked(corners); C = V[corners].reshape(-1, 3); w = corners.shape[1]; m = np.repeat(n, w); mean = lambda v: np.bincount(m, v) / np.bincount(m); most = lambda v: (lambda a: (np.maximum.at(a, m, v), a)[1])(np.full(n.max() + 1, -9.0)); y, z = mean(C[:, 1]), mean(C[:, 2]); q = np.column_stack([abs(C[:, 0]), C[:, 1:]]); by = lambda lines: np.min([along(q, a[:3], b[:3])[0] for l in lines for a, b in zip(l, l[1:])], 0); u, _, deg = EYES.place(C)
    kind = np.where(y > .45, TAIL_, np.where(z < 1.70, np.where(y < -.85, BODY, MANE), np.where(y < -.89, FORELOCK_, MANE))); kind[most(by(ANTLERS)) < .05] = ANTLER; kind[most(by([EARS])) < .062] = EAR; kind[mean(NECK.off(C)) < .004] = CORE; eye = most(EYES.near(C)) < .09
    kind[eye] = np.where(mean(deg) > 75, LID, np.where(most(abs(u)) < 1, BALL, RIM))[eye]; kind[np.bincount(n).argmax()] = BODY; return kind[n]


def other(at):
    """the place on the left half that looks like one on the right; the right legs stand further back and further forward"""
    x, y, z = at.T; fore, hind = 1 - fade(y, -.25, -.05), fade(y, .10, .25); dy = fore * np.interp(z, (.04, .20, .45, .76, 1.0), (-.24, -.24, -.20, -.10, 0)) + hind * np.interp(z, (.04, .20, .55, .81, 1.13), (.20, .205, .105, .04, 0)); dx = fore * np.interp(z, (.06, .20, .45, .76), (-.028, -.016, -.015, 0)) + hind * np.interp(z, (.06, .21, .54, .81), (-.021, -.039, -.015, 0))
    return np.stack([dx - x, y + dy, z], 1)


def hide(at):
    """the body unrolled like a hide: metres backwards and metres down from the middle of the back, true also where back, breast and rump turn away from the side"""
    x, y, z = at.T; w = abs(x); low = np.maximum(fade(-y, .30, .55), fade(w, .08, .16) * fade(1.02 - z, 0, .20)); down = .305 * np.arctan2(w / .27, (z - 1.08) / .33) * (1 - low) + (1.56 - z) * low; return y + (w - .25) * (fade(-y, .42, .62) - fade(y, .50, .70)), down


def drawn(*parts):
    """a drawing of lines as pairs of neighbouring points, and how thick each is at both ends: round pieces (across, up, radius, from, to in degrees, radius at the end), and lists of points that run out thin"""
    out, thick = [], []
    for p in parts:
        if np.ndim(p[0]) == 0: a = np.linspace(p[3], p[4], 2 + int(abs(p[4] - p[3]) / 15)); r = np.linspace(p[2], p[5], len(a)); q = np.stack([p[0] + r * np.cos(np.radians(a)), p[1] + r * np.sin(np.radians(a))], 1); w = np.interp(np.linspace(0, 1, len(q)), (0, .7, 1), (1, 1, .8))
        else: q = curve([(*k, 0) for k in p], .012)[:, :2]; w = np.interp(np.linspace(0, 1, len(q)), (0, .35, 1), (1, .95, .15))
        out += list(zip(q, q[1:])); thick += list(zip(w, w[1:]))
    return np.array(out), np.array(thick)


def inked(q, lines, wide):
    """metres that points lie inside the lines of a drawing (above 0) or beside them; `wide`: half their width at both ends of every piece"""
    a, b = lines[:, 0], lines[:, 1]; best = np.full(len(q), -1.0); w = np.broadcast_to(wide, (len(a), 2))
    for i in range(len(a)): d = b[i] - a[i]; t = np.clip((q - a[i]) @ d / max(d @ d, 1e-12), 0, 1); best = np.maximum(best, w[i, 0] * (1 - t) + w[i, 1] * t - np.linalg.norm(q - a[i] - t[:, None] * d, axis=1))
    return best


CLOUD = drawn((-.072, 0, .062, 95, 500, .016), (.064, -.004, .056, 85, -320, .015), (-.004, .072, .064, 192, -16, .060), ((-.080, -.061), (-.030, -.050), (.020, -.050), (.066, -.060), (.115, -.066), (.165, -.046), (.225, -.056)), ((.112, -.022), (.150, -.010), (.200, -.020)), ((-.080, -.061), (-.125, -.066), (-.180, -.046)))  # two volutes under a round head, its ends drawn out by the wind; 40 cm long
WISP = drawn((0, 0, .056, 60, 520, .015), ((0, -.056), (.055, -.062), (.110, -.038), (.170, -.052)), ((.054, -.006), (.090, .006), (.135, -.008)))
THROAT = drawn(((.022, 1.590), (.036, 1.450), (.042, 1.330), (.032, 1.210), (.012, 1.110), (0, 1.030), (0, .930)), ((.048, 1.600), (.062, 1.470), (.094, 1.345), (.142, 1.235), (.180, 1.165)), ((.074, 1.520), (.100, 1.420), (.136, 1.340)))  # half of throat and breast from the front: folds that meet in the furrow of the breast or run out to the shoulder
BOLTS = [(((.10, 1.37), (-.022, 1.195), (.052, 1.175), (-.098, .965), (-.030, .955), (-.215, .775)), (0, .019, .021, .017, .013, 0)), (((-.022, 1.195), (-.085, 1.135), (-.075, 1.095), (-.140, 1.045)), (.009, .007, .006, 0)), (((-.030, .955), (.030, .905), (.022, .875), (.085, .830)), (.009, .007, .006, 0)), (((-.262, 1.225), (-.330, 1.130), (-.292, 1.115), (-.372, 1.005)), (0, .012, .010, 0))]


def skin(px, S):
    """The colours of the design picture: scales like roof tiles, white hair in strands with ink between them, golden antlers with black points. Face and lower legs are the picture itself, laid over the model from both sides. Only the eyes and the lightning on the flanks shine; the clouds are drawn in white."""
    on = S.on; at, way, own = S.at[on], S.way[on], px[on][:, :3].astype(float); x, y, z = at.T; r, g, b = own.T; one = lambda a: a[:, None]; lay = lambda c, new, k: c * (1 - one(k)) + new * one(k); lit = way @ (np.array([-.35, -.45, .82])); fine, broad, tiny = noise(at, .03, 1), noise(at, .12, 2), noise(at, .012, 3); clean = lambda m: S.soft(m.astype(float), 2)[:, 0] > .5
    # what is what
    kind = kinds(S.V, S.F)[S.face[on]]; is_ = lambda *k: np.isin(kind, k); trunk = is_(BODY, CORE); part = S.leaves()[0]; dark = own.sum(1) < .35; grey = np.clip((r / np.maximum(g, .02) - .5) / .3, 0, 1) * (r - b < .10) > .5; pale = grey & trunk & (y > .60) & (z > .35); share = (np.bincount(part, pale & ~dark) / np.maximum(np.bincount(part, ~dark), 1))[part]
    hair = is_(MANE, TAIL_, FORELOCK_) | trunk & ((share > .6) | (S.soft((pale & ~dark) * 1.0, 3)[:, 0] > .5 * S.soft(~dark * 1.0, 3)[:, 0] + 1e-3)) & (y > .60) & (z > .35); hoof = trunk & clean((z < .11) & (g < 1.35 * r + .05)); body = trunk & ~hair & ~hoof
    # the picture from both sides; its own lightning, clouds and eyes stay out
    sheet = painting("thunder_qilin", "sheet"); R, L = other(at), way * (-1, 1, 1); steep = (.28, .50); a, ka = sheet.paint(S, at, way, steep=steep); b, kb = sheet.paint(S, R, L, near=.06, steep=steep); ka, kb = ka * ((x > -.02) | (z > .9) & (y < -.7)), kb * (x < .02); face = .35 * (z - 1.6) - y - .84
    known = np.maximum(ka, kb) * np.maximum(fade(face, -.03, .04), 1 - fade(z, .60, .72)); pic = (a * one(ka ** 4) + b * one(kb ** 4)) / np.maximum(one(ka ** 4 + kb ** 4), 1e-9)
    # scales; they end below knee and hock, towards the head and under the belly
    back, down = hide(at); u, v = .62 * back + .78 * down + .008 * noise(at, .16, 4), .78 * back - .62 * down + .008 * noise(at, .16, 5); edge, up, _, who = tiles(u, v, .062); inside = fade(-way[:, 0] * np.sign(x), .1, .6) * (z < .95); shade = .50 + .17 * lit - .22 * inside - .16 * fade(-way[:, 2], .1, .8) + .05 * broad; teal = ((0, (.008, .06, .07)), (.25, (.02, .20, .20)), (.5, (.06, .40, .37)), (.75, (.19, .61, .54)), (1, (.55, .88, .80)))
    scale = ramp(shade + .22 * (who - .5) + .30 * (up - .75) + .16 * fade(edge, .010, .006) * (up > .7) + .03 * tiny, *teal) * one(.05 + .95 * fade(edge, .0016, .0052)); plain = ramp(shade - .02 + .08 * fine + .05 * noise(at, .02, 6, (1, 1, 4)), *teal); w = abs(x); wide = np.interp(z, (.78, .95, 1.20, 1.40, 1.62), (.17, .19, .165, .115, .085)); front = fade(wide - w + .022 * broad, -.030, .030) * fade(-.9 * way[:, 1] - .3 * way[:, 2], .15, .45) * (y < -.48) * fade(z, .70, .80)  # throat and breast are bare
    some = fade(z + .06 * broad, .42, .56) * fade(-face, .02, .16) * (1 - .8 * inside) * (1 - fade(-way[:, 2], .55, .85)) * (1 - front); fold = inked(np.stack([w, z], 1), THROAT[0], THROAT[1] * .0060); low = fade(z, 1.20, 1.04)
    muscle = ramp(shade - .10 + .05 * fine + .10 * fade(w, .05, .13) * low - .10 * fade(w, .08, .0) * low + .08 * fade(w, .06, .01) * (1 - low) - .12 * fade(fold, -.030, .0), *teal) * one(1 - .85 * fade(fold, -.0065, .0025)); c = lay(lay(plain, muscle, front), scale, some); c = lay(c, pic, known * (1 - some))
    # hair in strands; every lock has a tone of its own and is dark where it comes from under others
    top = lambda y: np.interp(y, (-1.14, -1.02, -.94, -.82, -.70, -.50, -.30), (1.74, 1.845, 1.875, 1.88, 1.90, 1.90, 1.84)); lines = [((p[0], p[1], top(p[1]) + p[2]), (q[0], q[1], top(q[1]) + q[2])) for lock in FORELOCK + CREST for p, q in zip(lock[1:], lock[2:])]; tone = np.modf(np.sin(linked(S.F)[S.face[on]] * 12.9898) * 43758.5453)[0]
    white = ((0, (.10, .10, .14)), (.25, (.30, .31, .37)), (.45, (.55, .55, .59)), (.65, (.82, .81, .80)), (1, (.98, .97, .93)))
    n, k = np.zeros((2, len(z))); n[hair], k[hair] = grain(at[hair], S.normal[S.face[on]][hair], [(a, b) for m, _, a, b in BONES if m in HAIR and m != "forelock" or m.startswith("tail")] + lines, (.013, .034), reach=.32); strand = ramp(.63 + .05 * tone + .13 * k + .10 * n + .15 * lit - .14 * fade(-way[:, 2], 0, .8), *white) * one(.48 + .52 * fade(n + .6 * k, -2.8, -1.3)); c = np.where(one(hair), strand, c)
    # antlers: gold, furrowed along their length, black towards the points
    q = np.column_stack([abs(x), y, z]); far, tip, turned = np.full(len(z), 9.0), np.zeros(len(z)), np.zeros(len(z))
    for l in ANTLERS:
        s = np.linalg.norm(np.diff([p[:3] for p in l], axis=0), axis=1); s = np.concatenate([[0], s.cumsum()])
        for i, (p, o) in enumerate(zip(l, l[1:])): d, t = along(q, p[:3], o[:3]); near = d < far; far = np.where(near, d, far); tip = np.where(near, (s[-1] - s[i] - t * (s[i + 1] - s[i])) / .11, tip); e = np.subtract(o[:3], p[:3]); e = e / np.linalg.norm(e); u = np.cross(e, (0, 1, 0)); u /= np.linalg.norm(u); turned = np.where(near, np.arctan2((q - p[:3]) @ np.cross(e, u), (q - p[:3]) @ u), turned)
    horn = is_(ANTLER); furrow = fade(abs(np.sin(2 * turned + .7 * np.sin(4 * tip) + .8 * fine)), .08, .42); gold = ramp(.36 + .36 * lit + .16 * furrow + .05 * fine + .10 * broad - .12 * fade(tip, 3.2, 4.6), (0, (.10, .05, .02)), (.25, (.34, .19, .05)), (.5, (.70, .46, .12)), (.75, (.95, .76, .30)), (1, (1, .96, .72))) * one(.72 + .28 * furrow); c = np.where(one(horn), lay(gold, ramp(.35 + .45 * lit, (0, (.01, .01, .015)), (.6, (.05, .05, .07)), (1, (.30, .31, .36))), 1 - fade(tip + .12 * furrow, .75, 1.35)), c)
    c = np.where(one(hoof), ramp(.34 + .34 * lit + .16 * noise(at, .010, 10, (1, 1, 6)), (0, (.02, .02, .025)), (.4, (.09, .09, .11)), (.8, (.30, .31, .35)), (1, (.55, .57, .62))), c)
    # ears: dark hollows with white hair in them
    ear = is_(EAR); hollow = fade(g, .30, .18); _, out = along(q, EARS[0], EARS[-1]); c = np.where(one(ear), lay(ramp(.42 + .20 * lit + .06 * fine - .20 * fade(out, .6, 1), *teal), ramp(.16 + .22 * fade(noise(at, .006, 11, (6, 1, 3)), .1, .8) * fade(out, .9, .3), (0, (.01, .07, .08)), (.4, (.08, .26, .27)), (1, (.34, .56, .55))), hollow), c); c = np.where(one(ear & (r > .4)), ramp(.42 + .22 * lit + .10 * tone + .28 * fade(out, .0, .4), *white), c)
    # eyes: a lit almond between black rims, under a hard brow
    along_, high, _ = EYES.place(at); far = EYES.near(at); ball, rim, lid = is_(BALL), is_(RIM), is_(LID); c = lay(c, c * one(np.full(len(z), .42)) + np.array([0, .02, .03]), (1 - fade(far, .040, .085)) * body); core_ = np.hypot(along_ * .9, high * .8)
    c = np.where(one(ball), ramp(1 - core_, (0, (.10, .46, .66)), (.30, (.32, .80, .94)), (.60, (.72, .97, 1)), (1, (.95, 1, 1))), c); c = np.where(one(rim), ramp(.3 + .5 * lit, (0, (.004, .02, .025)), (1, (.03, .11, .12))), c); c = np.where(one(lid), ramp(.36 + .16 * lit, *teal), c)
    # clouds and lightning on the flanks
    q = np.where(one(x > 0), at, R)[:, 1:]; side = body & (way[:, 0] * np.sign(x) > .12); cloud = np.maximum(inked(q - (.480, 1.075), CLOUD[0], CLOUD[1] * .0085), np.where(abs(x) > .225, inked((q - (-.530, .790)) / .80, WISP[0], WISP[1] * .0100) * .80, -1)); ink = fade(cloud, -.012, -.002) * side; white = fade(cloud, -.0040, .0024) * side; c = lay(lay(c, np.array([.01, .10, .11]), .70 * ink), np.array([.86, .94, .93]), white)
    bolt = np.max([inked(q, np.array(list(zip(l, l[1:]))), np.array(list(zip(w, w[1:])))) for l, w in BOLTS], 0); fire = fade(bolt, -.0035, .0035) * side * (y < .36) * (z > .70); halo = fade(bolt, -.045, -.002) ** 2 * side * (y < .36); c = lay(c, np.array([.10, .66, .86]), .62 * halo); c = lay(c, np.array([.62, .93, 1]), fire); c = lay(c, np.array([.93, 1, 1]), fade(bolt, .004, .011) * side)
    glow = np.maximum(S.soft(np.maximum(fire, .28 * halo), 1.6)[:, 0], ball * (.55 + .45 * fade(1 - core_, 0, .5)))
    out = np.dstack([px[..., :3], np.ones(px.shape[:2])]).astype(float); out[on] = np.column_stack([np.clip(c, .012, 1), 1 - .9 * glow]); print("PAINTED %.0f %% from the picture, %d pixels shine, %d on the eyes" % (100 * float((known > .5).mean()), (glow > .5).sum(), ball.sum())); return S.bleed(out).astype(np.float32)


PAINT = lambda px, me: skin(px, Skin.of(me, len(px)))


def WEIGHTS(co, W, B):
    """Scales never follow the mane, and every lock keeps to the part of the neck that it grows on. Trunk and neck bend in broad smooth zones, the legs own nothing of breast and belly, the skull is hard."""
    colour, edges = fourlegged.painted(); r, g, b = colour.T; x, y, z = co.T; at = {n: i for i, n in enumerate(B)}; seg = {n: (h, t) for n, _, h, t in BONES}; W0, W = W / np.maximum(W[:, [i for i, n in enumerate(B) if n.startswith("tail")]].sum(1, keepdims=True), 1e-9), W.copy(); near = lambda *names: np.min([along(co, *seg[n])[0] for n in names], 0)
    kind = np.zeros(len(co), int); k = kinds(co, edges); kind[edges[:, 0]] = kind[edges[:, 1]] = k; is_ = lambda *k: np.isin(kind, k); grey = blur(np.clip((r / np.maximum(g, .02) - .5) / .3, 0, 1) * (r - b < .06), edges, 2)
    hair, tail = is_(MANE), is_(TAIL_) | is_(BODY) & ((y > np.where(z > 1.15, .60, .735)) & (z > .35) & (grey > .4) | (y > .84)); jaw = W[:, at["jaw"]].copy() if "jaw" in at else np.zeros(len(co))
    # legs up to shoulder and haunch
    for s, k in (("l", 1), ("r", -1)):
        fore, hind = fade(x * k, .05, .13) * (1 - fade(near(f"arm_{s}", f"fore_{s}"), .13, .22)), fade(x * k, .03, .11) * (1 - fade(near(f"thigh_{s}", f"shank_{s}"), .17, .29))
        for n in (f"arm_{s}", f"fore_{s}", f"shin_{s}", f"hoof_{s}"): W[:, at[n]] *= np.where(z < .62, 1, fore)
        for n in (f"thigh_{s}", f"shank_{s}", f"rear_{s}", f"heel_{s}"): W[:, at[n]] *= np.where(z < .56, 1, hind)
        W[:, at[f"blade_{s}"]] *= .7 * fade(x * k, .06, .14) * (1 - fade(near(f"blade_{s}"), .12, .24))
    # trunk and neck: along the back, then along the neck
    stem, hips, chest, s = ["hips", "spine", "chest", "neck1", "neck2", "neck3"], fade(y, .08, .44), 1 - fade(y, -.44, -.02), (co - (0, -.61, 1.27)) @ np.array([0, -.506, .863]); steps = [fade(s, -.13, .11), fade(s, .03, .22), fade(s, .23, .42)]
    share = np.stack([hips, 1 - hips - chest, chest * (1 - steps[0]), chest * (steps[0] - steps[1]), chest * (steps[1] - steps[2]), chest * steps[2]], 1); limbs = [at[n] for n in B if n.startswith(("blade", "arm", "fore_", "shin", "hoof", "thigh", "shank", "rear", "heel"))]; W[tail] = 0; own = W[:, limbs].sum(1); trunk = W[:, [at[n] for n in stem]].sum(1); full = np.maximum(own + trunk + 1e-9, .35 * (z > .75))
    Z = np.zeros_like(W); Z[:, limbs] = W[:, limbs] / full[:, None]; Z[:, [at[n] for n in stem]] = share * (1 - own / full)[:, None]; T = [at[n] for n in B if n.startswith("tail")]; root = (1 - fade(y, .58, .78)) * fade(z, 1.02, 1.16); Z[tail] = 0; Z[np.ix_(tail, T)] = W0[np.ix_(tail, T)] * (1 - root[tail])[:, None]; Z[tail, at["hips"]] = root[tail]; W = Z
    # skull and jaw; then what is made of one piece
    skull = np.maximum(fade(.35 * (z - 1.6) - y - .84, -.03, .07) * (z > 1.40), (z > 1.80) & (y < -.80)) * is_(BODY); W *= 1 - skull[:, None]; W[:, at["head"]] += skull * (1 - jaw)
    if "jaw" in at: W[:, at["jaw"]] = jaw * is_(BODY)

    def give(where, name, much=1.0, rest="head"): k = np.broadcast_to(much, len(co))[where]; W[where] = 0; W[where, at[name]] = k; W[where, at[rest]] += 1 - k
    give(is_(ANTLER, BALL, RIM), "head"); give(is_(FORELOCK_), "forelock", fade(along(co, *seg["forelock"])[1], .08, .75))
    for n, k in (("l", 1), ("r", -1)): give(is_(LID) & (x * k > 0), "lid_" + n); give(is_(EAR) & (x * k > 0), "ear_" + n, fade(along(co, *seg["ear_" + n])[1], .06, .36))
    # the mane: what lies on the neck goes with the vertebrae under its roots, what stands off with the nearest strand
    P = co[hair]; lock = (abs(P[:, 0]) > .13) & (P[:, 1] < -.55) & (P[:, 2] < 1.72); skin_ = co[is_(BODY) & (y < .3) & (z > 1.0)]; off = np.concatenate([np.sqrt(((p[:, None] - skin_[None]) ** 2).sum(2).min(1)) for p in np.array_split(P, 40)]); names = [n for n in HAIR if n != "forelock"]
    D = np.stack([along(P, *seg[n])[0] + .12 * (n.startswith("lock") != lock) for n in names], 1); close_ = 1 / np.maximum(D, .02) ** 4; free = np.where(lock, fade(1.76 - P[:, 2], .02, .40), fade(off, .04, .20))[:, None]
    grown = 1 / np.maximum(np.stack([np.min([along(P, a, b)[0] for a, b in zip(l, l[1:])], 0) for l in GROWTH], 1), .03) ** 3; grown /= grown.sum(1, keepdims=True); grown = np.column_stack([np.zeros((len(P), 3)), grown[:, ::-1]]); base = share[hair] * .35 + grown * .65; poll = fade(-P[:, 1], .70, .84) * fade(P[:, 2], 1.72, 1.80) * ~lock
    H = np.zeros((len(P), len(B))); H[:, [at[n] for n in names]] = close_ / close_.sum(1, keepdims=True) * free; H[:, [at[n] for n in stem]] = base * (1 - free); H *= 1 - poll[:, None]; H[:, at["head"]] += poll; W[hair] = H
    W = blur(W, edges, 20, is_(BODY) & ~tail & (z > .60) & (z < 1.30), co=co); W = blur(W, edges, 12, tail & (y > .60), co=co); W = blur(W, edges, 14, hair, co=co)
    under, over = np.nonzero(is_(CORE))[0], np.nonzero(is_(BODY) & ~tail & (z > .6) & (y < .3))[0]  # the lining moves with the skin over it
    for i in np.array_split(under, 20): W[i] = np.take(W[over], np.argsort(((co[i][:, None] - co[over][None]) ** 2).sum(2), 1)[:, :8], 0).mean(1)
    return blur(W, edges, 4, is_(CORE), co=co)


GROWTH = (((0, -.80, 1.84), (0, -.62, 1.86), (0, -.48, 1.90), (0, -.33, 1.83)), ((0, -.60, 1.62), (0, -.46, 1.66), (0, -.32, 1.65), (0, -.16, 1.57)), ((0, -.48, 1.42), (0, -.32, 1.52), (0, -.18, 1.48), (0, -.04, 1.38)))  # how the mane flows from the third, second and first part of the neck


LEGS = {"fl": Leg(("arm_l", "fore_l", "shin_l", "hoof_l"), ((.24, -.835, .04), (.236, -.64, .04)), blade="blade_l"), "fr": Leg(("arm_r", "fore_r", "shin_r", "hoof_r"), ((-.268, -.60, .04), (-.266, -.41, .04)), blade="blade_r"),
        "hl": Leg(("thigh_l", "shank_l", "rear_l", "heel_l"), ((.279, .466, 0), (.275, .665, 0)), hind=True), "hr": Leg(("thigh_r", "shank_r", "rear_r", "heel_r"), ((-.30, .264, .04), (-.30, .46, .04)), hind=True)}
HOME = {"fl": (.22, -.74, 0), "fr": (-.22, -.50, 0), "hl": (.25, .60, 0), "hr": (-.25, .40, 0)}
PATH = {"fl": (.20, -.60, 0), "fr": (-.20, -.60, 0), "hl": (.20, .52, 0), "hr": (-.20, .52, 0)}
KNEE = {"kl": (.23, -.60, .45), "kr": (-.23, -.40, .45)}
P = Posture("x y z pitch roll yaw arch bend twist n1 n2 n3 ns nt h hs ht jaw ear lid tail tails tailr curl flow loose onl onr upl upr outl outr", [*LEGS, *KNEE])
SPEED = {"walk": 1.5, "run": 6.0}
MISSED = {}


def pose(p, v, home=HOME):
    """pitch: front up; arch: back rounded; bend: spine to the left; n1-n3, h: neck and head as seen from outside, down; ns nt hs ht: their turn and tilt; lid: eyes shut (1); tail: up; tailr: rolled; curl: its root up and its end down; flow: it streams behind.
    The five numbers of a leg are the place, tip and fold of its hoof; those of kl and kr place, cannon and tip of a knee, and onl and onr say how far the knee leads instead of the hoof. up: the shoulder blade slides up, out: the elbow stands off the ribs"""
    c, legs = P.read(v); held = lambda n: world(p, p.rig.P[n])[1].T; b = c["bend"]
    p.shift(c["x"], c["y"], c["z"]); p.turn("hips", -c["pitch"] - c["arch"], c["roll"], c["yaw"] - b * .5); p.turn("spine", c["arch"], c["twist"] * .4, b * .5); p.turn("chest", c["arch"] * .6, c["twist"] * .6, b * .5)
    for n, a, k in (("neck1", "n1", .30), ("neck2", "n2", .62), ("neck3", "n3", .88)): p.local[n] = held(n) @ turn(c[a], c["roll"] * (1 - k) + c["nt"] * k, c["yaw"] + b * .5 + c["ns"] * k)
    p.local["head"] = held("head") @ turn(c["h"], c["nt"] + c["ht"], c["yaw"] + b * .5 + c["ns"] + c["hs"]); p.turn("jaw", c["jaw"]); [p.turn(n, *np.array([1, k, k]) * EARS_BACK * c["ear"]) for n, k in (("ear_l", 1), ("ear_r", -1))]
    for n, up, s, f, u in (("tail1", 1, 1, 0, .8), ("tail2", .4, .5, 33, .5), ("tail3", .1, .3, 44, -.6), ("tail4", 0, .2, 10, -1), ("tail5", 0, 0, -58, -.8)): p.turn(n, c["tail"] * up + c["flow"] * f + c["curl"] * u, c["tailr"] * (n == "tail1"), c["tails"] * s)
    EYES.shut(p, c["lid"])
    for n, leg in LEGS.items():
        x, y, z, tip, fold = legs[n]; s = n[1]; fore = n[0] == "f"; MISSED[n] = leg.put(p, np.array(home[n]) + (x, y, z), tip, fold, loose=c["loose"], lift=c["up" + s] if fore else 0)
        if fore and c["on" + s] > 0: x, y, z, cannon, tip = legs["k" + s]; MISSED[n] = leg.kneel(p, np.array(KNEE["k" + s]) + (x, y, z), cannon, tip, c["out" + s], c["up" + s], min(c["on" + s], 1))


def about_face(deg, spread=0.0, mid=(0, -.10)):
    """turns the whole animal on the spot: hips and feet around the middle of the body"""
    M = turn(z=deg)[:2, :2]; go = lambda at: M @ (np.array(at[:2]) - mid) + mid - at[:2]; k = 1 + spread
    return P(x=go((0, .42))[0], y=go((0, .42))[1], yaw=deg, **{n: (*(go((h[0] * k, h[1])) + (h[0] * spread, 0)), 0, 0, 0) for n, h in HOME.items()})


PROUD = P(z=-.05, pitch=3, n1=-11, n2=2, n3=21, h=33, tail=10)
LOW = P(z=-.16, y=.02, pitch=3.5, arch=2, n1=12, n2=27, n3=42, h=55, ear=20, tail=26, curl=6, fl=(.02, -.13, 0, 0, 0), fr=(-.02, .04, 0, 0, 0), hl=(.03, .02, 0, 0, 0), hr=(-.03, .10, 0, 0, 0))


def ready(t, T=1.6):
    """crouched to spring, the antlers tipped at the opponent: the weight rocks from one side to the other, the free forehoof scrapes, the tail lashes"""
    f = t / T; a = math.tau * f; s, c = math.sin(a), math.cos(a); scrape = flow(f, (0, P()), (.26, P()), (.36, P(fr=(0, -.09, .07, 30, 34))), (.47, P(fr=(0, -.20, 0, 0, 0)), 1.6), (.70, P(fr=(0, 0, 0, 14, 0))), (.78, P()), (1, P()), loop=True)
    return LOW + P(x=-.038 * c, y=.022 * s, z=.012 * math.cos(2 * a - .4), pitch=1.4 * math.sin(a + .3), roll=2.0 * c, twist=-2.4 * math.cos(a - .5), bend=-3.6 * math.cos(a - .4), arch=1.5 * math.sin(a - .4), n1=2.6 * math.sin(a - .5), n2=3.2 * math.sin(a - .9), n3=3.4 * math.sin(a - 1.3), ns=6 * math.cos(a - .8), h=4.5 * math.sin(a - 1.7), ht=-4 * math.cos(a - 1.2), jaw=2 + 2 * math.sin(a - 2), ear=5 * math.sin(2 * a), tails=26 * math.sin(a - .4), curl=8 * math.sin(a - 1.4), tail=4 * c) + scrape


R0 = ready(0)
LAGS = {"n2": .015, "n3": .03, "h ht hs": .045, "ear": .05, "tail tails curl": .04}


def walk(t, T, duty=.62):
    """four beats: left hind, left fore, right hind, right fore. The withers sink over the foreleg that carries them, neck and head nod down with every one, the croup swings against the shoulders."""
    f = t / T; w = lambda k, at: math.cos(math.tau * k * (f - at)); way = duty * T * SPEED["walk"]; mid = duty / 2; legs = {}
    for n, at in (("hl", 0), ("fl", .25), ("hr", .5), ("fr", .75)): hind = n[0] == "h"; y, z, tip, fold = stride(f - at, duty, way, .10 if hind else .13, (30, 58, -8) if hind else (32, 66, -12), 0 if hind else 58); legs[n] = (-.02 * (1 if n[1] == "l" else -1) * (z > 0), y, z, tip, fold)
    load = .25 + mid; nod = lambda late: w(2, load + late)
    return P(PROUD, z=-.062 - .006 * nod(0), pitch=.4 - 1.0 * nod(.02), x=.022 * w(1, mid + .08), roll=-2.4 * w(1, mid), yaw=-2.6 * w(1, 0), bend=5.0 * w(1, -.03), twist=4.4 * w(1, mid + .02) + 2.2 * w(1, load), arch=1.2 * nod(.1), n1=3 + 4.5 * nod(.02), n2=9 + 6.0 * nod(.04), n3=14 + 6.0 * nod(.06), h=16 + 5.5 * nod(.10), ns=2.6 * w(1, .1), ht=2.4 * w(1, .3), ear=4 * nod(.12), tails=13 * w(1, .2), curl=4 * w(2, .3), tail=10, **legs)


def run(t, T, duty=.27):
    """gallop on the right lead: left hind, right hind, left fore, right fore, then all four are off the ground, gathered under the belly"""
    f = t / T; w = lambda k, at: math.cos(math.tau * k * (f - at)); way = duty * T * SPEED["run"]; legs = {}
    for n, at in (("hl", .02), ("hr", .14), ("fl", .42), ("fr", .56)): hind = n[0] == "h"; y, z, tip, fold = stride(f - at, duty, way, .30 if hind else .34, (45, 95, -10) if hind else (40, 100, -14), 0 if hind else 95, carry=.55); legs[n] = (0, y + (-.05 if hind else -.06), z, tip, fold)
    return P(PROUD, z=-.03 + .06 * w(1, .93), y=0, pitch=-1 + 7 * w(1, .20), arch=2 + 9 * w(1, .97), n1=24 - 5 * w(1, .22), n2=33 - 6 * w(1, .26), n3=29 - 5 * w(1, .30), h=20 - 6 * w(1, .34), roll=1.5 * w(1, .1), ear=24, tail=20 + 9 * w(1, .12), curl=30 + 14 * w(1, .36), tails=7 * w(1, .3), flow=.62, **legs)


def strike(t, T):
    """sits back on its hocks with the antlers cocked over its left shoulder, drives off both hind legs, rams them into the opponent and hooks them up to the right"""
    body = [(0, R0), (.20, P(R0, x=-.01, y=.16, z=-.27, pitch=10, yaw=8, bend=9, twist=6, roll=3, n1=-12, n2=14, n3=46, h=78, ns=20, nt=8, ht=-12, ear=34, tail=4, curl=-6)), (.40, P(R0, x=0, y=-.27, z=-.175, pitch=-6, yaw=-3, bend=-8, twist=-5, arch=6, n1=32, n2=25, n3=49, h=84, ns=-4, ht=3, ear=36, tail=46, curl=16, jaw=5)),
            (.50, P(R0, x=.01, y=-.34, z=-.15, pitch=-2, yaw=-10, bend=-13, twist=-13, roll=-3, n1=8, n2=14, n3=34, h=54, ns=-26, nt=-10, ht=22, ear=36, tail=40, curl=20, jaw=9)), (.63, P(R0, y=-.29, z=-.16, pitch=1, yaw=-6, bend=-6, twist=-5, n1=4, n2=17, n3=31, h=42, ns=-16, nt=-5, ht=12, ear=26, tail=22)), (.80, P(R0, y=-.10, z=-.19, pitch=4, yaw=-2, bend=-2, n1=9, n2=24, n3=39, h=52, ns=-4)), (T, R0)]
    feet = [(0, P()), (.13, P()), (.25, P(fr=(0, -.30, .19, 34, 58))), (.37, P(fr=(0, -.76, 0, 0, 0)), 1.6), (.60, P(fr=(0, -.76, 0, 0, 0))), (.73, P(fr=(0, -.36, .12, 30, 44))), (.86, P(), 1.5), (T, P())]
    return P.late(t, T, body, {"pitch yaw roll y z": .012, "n2": .008, "n3": .016, "h ht": .02, "ear": .04, "tail tails curl": .05}) + flow(t, *feet)


def strike_b(t, T):
    """sinks on its haunches, throws itself forward and up and strikes out with the left foreleg, then stamps it down"""
    body = [(0, R0), (.17, P(R0, x=-.03, y=.14, z=-.27, pitch=2, yaw=4, bend=7, arch=6, n1=14, n2=28, n3=44, h=60, ear=30, tail=6, curl=-8)), (.31, P(R0, x=-.03, y=-.02, z=-.17, pitch=27, yaw=0, bend=2, arch=-3, n1=-20, n2=-4, n3=14, h=32, ear=34, tail=22, curl=4, jaw=10)), (.40, P(R0, x=-.02, y=-.25, z=-.15, pitch=25, yaw=-7, bend=-12, twist=-9, arch=-6, n1=-16, n2=0, n3=18, h=36, ns=6, ear=36, tail=44, curl=16, jaw=20)),
            (.47, P(R0, x=-.02, y=-.33, z=-.17, pitch=17, yaw=-9, bend=-11, twist=-9, arch=-2, n1=-4, n2=12, n3=29, h=46, ns=7, ear=36, tail=40, curl=20, jaw=14)), (.61, P(R0, y=-.34, z=-.24, pitch=-7, yaw=-4, bend=-4, arch=5, n1=25, n2=39, n3=53, h=66, ear=30, tail=16, jaw=3), 1.4), (.73, P(R0, y=-.28, z=-.17, pitch=-1, yaw=-2, n1=14, n2=28, n3=42, h=54, ear=22, tail=20)), (.87, P(R0, y=-.09, z=-.18, pitch=4, n1=10, n2=25, n3=40, h=53)), (T, R0)]
    feet = [(0, P()), (.09, P()), (.24, P(fl=(0, .02, .16, 40, 40), fr=(0, -.02, .05, 30, 20), onl=1, kl=(0, -.36, .27, 62, 74))), (.32, P(fl=(-.05, -.34, .86, 0, 60), fr=(.02, -.10, .24, 50, 62), onl=.6, kl=(-.02, -.56, .63, 34, 26), onr=.8, kr=(.02, -.48, .25, 66, 80))), (.40, P(fl=(-.10, -.68, 1.06, -58, 4), fr=(.03, -.20, .34, 54, 70), onr=1, kr=(.02, -.66, .31, 62, 80))), (.46, P(fl=(-.10, -.76, .94, -44, 0), fr=(.03, -.22, .26, 48, 60), onr=.8, kr=(.02, -.7, .25, 50, 64))),
            (.60, P(fl=(-.03, -.46, 0, 0, 0), fr=(.01, -.34, 0, 0, 0)), 2), (.74, P(fl=(-.03, -.46, 0, 0, 0), fr=(.01, -.34, 0, 0, 0))), (.83, P(fl=(-.03, -.46, 0, 0, 0), fr=(0, -.14, .08, 30, 42))), (.90, P(fl=(-.02, -.22, .08, 30, 40)), 1), (.97, P(), 1.5), (T, P())]
    return P.late(t, T, body, {"pitch yaw roll y z": .010, "n2": .01, "n3": .02, "h ht hs": .025, "ear": .05, "tail tails curl": .03}) + flow(t, *feet)


def heavy(t, T):
    """gathers itself, rears high, hangs there, then throws its whole weight forward: both hooves strike out at full length through the opponent, land on straight legs, and the body sinks into them"""
    body = [(0, R0), (.16, P(R0, y=.17, z=-.30, pitch=-5, arch=9, n1=25, n2=40, n3=54, h=68, ear=30, tail=14, curl=-10, upl=.04, upr=.07)), (.45, P(R0, y=.10, z=-.15, pitch=54, arch=-2, n1=-38, n2=-22, n3=-6, h=10, ear=34, tail=40, curl=10, jaw=20)), (.57, P(R0, y=.02, z=-.10, pitch=59, arch=-6, n1=-42, n2=-22, n3=0, h=22, ear=34, tail=48, curl=16, jaw=26)),
            (.70, P(R0, y=-.24, z=-.12, pitch=27, arch=0, bend=-3, n1=-9, n2=10, n3=29, h=47, ear=36, tail=48, curl=20, jaw=20)), (.80, P(R0, y=-.34, z=-.11, pitch=2, arch=3, n1=20, n2=37, n3=54, h=70, ear=34, tail=36, curl=14, jaw=10)), (.89, P(R0, y=-.39, z=-.27, pitch=-9, arch=7, n1=31, n2=47, n3=63, h=79, ear=34, tail=26, curl=10, jaw=4, upl=.05, upr=.05, outl=8, outr=8)),
            (1.00, P(R0, y=-.36, z=-.18, pitch=-4, arch=4, n1=22, n2=37, n3=52, h=66, ear=30, tail=14, upl=.02, upr=.02)), (1.12, P(R0, y=-.33, z=-.22, pitch=-6, arch=5, n1=24, n2=39, n3=54, h=68, ear=28, tail=10)), (1.40, P(R0, y=-.10, z=-.18, pitch=3, n1=9, n2=24, n3=39, h=52)), (T, R0)]
    back = dict(hl=(0, -.18, 0, 0, 0)); land = dict(fl=(-.02, -.58, 0, 0, 0), fr=(.02, -.82, 0, 0, 0))
    feet = [(0, P()), (.02, P()), (.09, P(hl=(0, -.09, .07, 25, 0))), (.16, P(**back), 1.5), (.25, P(**back, fl=(0, -.01, 0, 38, 6), fr=(0, -.01, 0, 38, 6), kl=(0, -.12, .17, -10, 34), kr=(0, -.14, .20, -6, 34))), (.35, P(**back, fl=(-.02, -.12, .60, 60, 40), fr=(.02, -.26, .60, 60, 44), onl=1, onr=1, kl=(0, -.29, .66, 42, 62), kr=(0, -.43, .60, 46, 68))),
            (.45, P(**back, fl=(-.04, -.10, 1.20, 60, 70), fr=(.04, -.30, 1.26, 50, 58), onl=1, onr=1, kl=(-.02, -.12, 1.09, 68, 82), kr=(.02, -.34, 1.00, 74, 90))), (.57, P(**back, fl=(-.05, -.32, 1.52, 20, 50), fr=(.05, -.56, 1.60, 6, 36), onl=1, onr=1, kl=(-.03, -.14, 1.21, 44, 50), kr=(.03, -.38, 1.13, 52, 60))),
            (.64, P(**back, fl=(-.05, -.66, 1.48, -18, 14), fr=(.05, -.94, 1.40, -20, 12), onl=.3, onr=.3, kl=(-.03, -.46, 1.10, 10, 14), kr=(.03, -.66, 1.02, 16, 20))), (.70, P(**back, fl=(-.04, -.90, .96, -40, 0), fr=(.04, -1.20, .88, -36, 0))),
            (.80, P(**back, **land), 1.6), (1.08, P(**back, **land)), (1.18, P(hl=(0, -.09, .08, 24, 0), fl=land["fl"], fr=(.01, -.42, .10, 32, 50))), (1.28, P(fl=land["fl"]), 1.5), (1.38, P(fl=(0, -.28, .10, 30, 46))), (1.48, P(), 1.5), (T, P())]
    return P.late(t, T, body, {**LAGS, "h ht hs": .03, "arch": -.03}) + flow(t, *feet)


def cast(t, T):
    """bows deep, comes up on its haunches, then throws head and antlers back and stamps: the sky answers"""
    body = [(0, R0), (.30, P(R0, y=.05, z=-.20, pitch=-3, arch=7, n1=24, n2=41, n3=57, h=74, ear=26, tail=2, curl=-10)), (.60, P(R0, x=-.03, y=.10, z=-.24, pitch=13, arch=-2, n1=-12, n2=-2, n3=10, h=22, ear=30, tail=42, curl=10, jaw=6)), (.80, P(R0, x=-.02, y=.07, z=-.235, pitch=16, arch=-6, n1=-21, n2=-38, n3=-44, h=-56, ear=36, tail=62, curl=26, jaw=28)), (.87, P(R0, x=-.02, y=.07, z=-.255, pitch=14, arch=-5, n1=-24, n2=-43, n3=-50, h=-64, ear=36, tail=66, curl=28, jaw=30)), (1.14, P(R0, x=-.02, y=.07, z=-.235, pitch=15, arch=-5, n1=-19, n2=-35, n3=-41, h=-52, ear=36, tail=58, curl=22, jaw=26)), (1.38, P(R0, y=.03, z=-.17, n1=8, n2=20, n3=33, h=46, ear=22, tail=32)), (T, R0)]
    feet = [(0, P()), (.24, P()), (.40, P(fl=(-.02, .02, .20, 40, 50), onl=.6, kl=(0, -.2, .21, 50, 60))), (.58, P(fl=(-.02, -.02, .50, 60, 90), onl=1, kl=(-.01, -.52, .49, 70, 84))), (.69, P(fl=(-.02, -.10, .54, 50, 80), onl=1, kl=(-.01, -.54, .51, 62, 74))), (.79, P(fl=(-.02, .09, 0, 0, 0)), 2.2), (1.20, P(fl=(-.02, .09, 0, 0, 0))), (1.30, P(fl=(-.01, -.03, .05, 20, 24))), (1.38, P()), (T, P())]
    shake = float(flow(t, (.80, 0), (.88, 1), (1.08, .7), (1.25, 0))); return P.late(t, T, body, {**LAGS, "h ht hs": .03, "tail tails curl": -.10}) + flow(t, *feet) + shake * P(h=2.2 * math.sin(t * 74), ns=1.8 * math.sin(t * 61), roll=.5 * math.sin(t * 88), z=.004 * math.sin(t * 92))


def charge(t, T):
    """loaded on its haunches, neck bowed and antlers level at the opponent; the right forehoof strikes the ground ahead and tears it up"""
    f = t / T; wave = lambda late, k=1: math.sin(math.tau * k * (f - late)); hit = dict(fr=(-.02, -.62, 0, 0, 0)); away = lambda **k: P(onr=1, **k)
    paw = flow(f, (0, P(**hit)), (.21, P(fr=(0, -.02, 0, 26, 0))), (.30, P(fr=(0, .06, .13, 70, 52), onr=.5, kr=(.01, -.18, -.03, 64, 100))), (.46, away(fr=(0, -.16, .30, 50, 80), kr=(0, -.58, .13, 82, 104), upr=.03, outr=6)), (.64, away(fr=(0, -.40, .40, 20, 60), kr=(-.02, -.72, .25, 62, 66), upr=.04, outr=8)), (.82, P(fr=(-.02, -.66, .24, -18, 14), onr=.3, kr=(-.02, -.72, .15, 12, 0), upr=.02)), (1, P(**hit), 1.8), loop=True)
    jerk = float(flow(f, (0, 0), (.06, 1), (.24, .35), (.55, -.25), (.88, -.1), (1, 0), loop=True)); a = math.tau * f
    return P(R0, x=.034 + .034 * wave(.30), y=.20 + .035 * jerk, z=-.21 - .012 * jerk, pitch=5.5 - 2.6 * jerk, roll=-2.4 * wave(.30), arch=5 + 2 * jerk, bend=4 * wave(.36), twist=-3 * wave(.40) - 2 * jerk, yaw=2 * wave(.32), n1=22 + 4 * jerk + 2 * wave(.42, 2), n2=45 + 3 * jerk + 3 * wave(.47, 2), n3=68 + 4 * wave(.52, 2), h=92 + 6 * wave(.57, 2), ns=8 * wave(.44), nt=4 * wave(.48), ht=11 * wave(.58), hs=5 * wave(.60), jaw=5 + 5 * max(0, wave(.1)), ear=34, tail=50 + 6 * wave(.2, 2), curl=14 + 12 * wave(.3), tails=34 * wave(.15), fl=(.03, -.10, 0, 0, 0), hl=(.05, -.02, 0, 0, 0), hr=(-.05, .06, 0, 0, 0)) + paw


GUARD = about_face(34, .26)


def guard(t, T):
    """shows its shoulder, braced on wide legs, neck stretched low behind a hedge of antlers; one eye stays on the opponent"""
    a = math.tau * t / T; w = lambda late: math.cos(a - late)
    return GUARD + P(x=.06, y=.14, z=-.21, pitch=3, roll=-3, arch=6, bend=-10, twist=-4, n1=44, n2=42, n3=56, h=80, ns=-46, nt=-4, hs=26, ht=-6, ear=34, tail=26, tails=-30, curl=8) + P(z=.012 * w(0), pitch=1.0 * w(.4), bend=2 * w(.3), n1=1.8 * w(.6), n2=2.2 * w(.9), n3=2.0 * w(1.2), h=3.0 * w(1.5), ns=4 * math.sin(a - .5), ht=5 * math.sin(a - 1.1), tails=7 * math.sin(a - .8), x=.016 * math.sin(a))


def hit(t, T):
    """the blow drives the breast back and round, the hips follow and catch it, the head whips after"""
    body = [(0, R0), (.07, P(R0, y=.08, z=-.17, x=-.03, pitch=9, roll=3, bend=11, twist=13, yaw=3, n1=-14, n2=-11, n3=-7, h=-4, ns=16, ht=16, jaw=20, ear=36, tail=0, curl=-14, lid=.9)), (.17, P(R0, y=.17, z=-.25, x=-.05, pitch=3, roll=4, bend=5, twist=4, yaw=4, n1=11, n2=26, n3=41, h=56, ns=8, ht=-6, jaw=8, ear=34, tail=26, curl=10, lid=.5)), (.33, P(R0, y=.08, z=-.18, pitch=3, bend=-2, n1=9, n2=22, n3=36, h=50, ns=-2, ear=26, tail=30)), (T, R0)]
    feet = [(0, P()), (.05, P()), (.12, P(hr=(0, .07, .05, 20, 0))), (.19, P(hr=(-.03, .14, 0, 0, 0)), 1.6), (.36, P(hr=(-.03, .14, 0, 0, 0))), (.46, P(hr=(-.01, .06, .04, 16, 0))), (.53, P()), (T, P())]
    return P.late(t, T, body, {"y z pitch yaw": .02, "h ht": .012, "ear": .02, "tail tails curl": .05}) + flow(t, *feet)


def stagger(t, T):
    """down on its right knee, the left foreleg trembling under the weight, rump low, tail limp: it heaves, sinks back, and one hind hoof slips away under it; the head swings just above the ground"""
    f = t / T; a = math.tau * f; w = lambda late, k=1: math.sin(math.tau * k * (f - late)); heave = float(flow(f, (0, 0), (.30, 1), (.40, .9), (.56, -.25, 1.5), (.70, .1), (1, 0), loop=True)); slip = float(flow(f, (0, 0), (.42, 0), (.54, 1), (.66, .92), (.84, 0), (1, 0), loop=True)); lift = float(flow(f, (0, 0), (.66, 0), (.75, 1), (.84, 0), (1, 0), loop=True)); shiver = heave * math.sin(t * 58)
    return P(R0, x=.035 * w(.05) - .035, y=-.02, z=-.33 + .035 * heave - .03 * slip, pitch=-6.5 + 3.5 * heave + 1.5 * slip, roll=-6 + 3 * w(.05) + 5 * slip, twist=-6 + 5 * w(.12) + .5 * shiver, bend=7 * w(.10), arch=6 - 4 * heave, n1=32 - 5 * heave, n2=52 - 8 * heave + 3 * w(.16), n3=62 - 9 * heave + 5 * w(.22), h=56 - 10 * heave + 8 * w(.28), ns=22 * w(.16), nt=10 * w(.20), ht=14 * w(.28), jaw=13 + 5 * w(.1, 2), ear=-16, lid=.45 + .25 * w(.3), tail=-22, tails=13 * w(.22), curl=-2,
             fl=(.10 + .004 * shiver, -.24, 0, 0, 46 - 6 * heave), outl=0, onr=1, kr=(-.03, -.26, -.408, 92, 132), upr=.05, outr=10, hl=(.10 + .10 * slip, -.02 + .12 * slip, .04 * lift, 14 * lift, 0), hr=(-.10, .06, 0, 0, 0))


def idle(t, T):
    """stands proud and calm, looks round, flicks an ear"""
    a = math.tau * t / T; look = float(flow(t / T, (0, 0), (.18, 0), (.34, 1), (.62, 1), (.80, 0), (1, 0), loop=True)); flick = float(flow(t / T, (0, 0), (.40, 0), (.43, 1), (.47, 0), (.50, .8), (.55, 0), (1, 0))); blink = float(flow(t / T, (0, 0), (.285, 0), (.305, 1), (.345, 0), (.845, 0), (.865, 1), (.90, 0), (1, 0)))
    return P(z=-.02 + .006 * math.cos(2 * a), x=.016 * math.sin(a), roll=-1.2 * math.sin(a), pitch=.5 * math.cos(2 * a - .5), bend=2 * math.sin(a), n1=2 + 1.2 * math.cos(2 * a - .7) + 3 * look, n2=2 + 1.4 * math.cos(2 * a - 1) + 3 * look, n3=6 + 1.2 * math.cos(2 * a - 1.3), h=8 + 1.8 * math.cos(2 * a - 1.7) - 3 * look, ns=14 * look - 4 * math.sin(a), ht=3 * look, ear=16 * flick - 4 * look, lid=blink, tail=10 + 2 * math.sin(a), tails=13 * math.sin(a - .6))


def roar(t, T):
    """half rears and neighs"""
    body = [(0, R0), (.24, P(R0, y=.08, z=-.24, pitch=-4, arch=7, n1=22, n2=36, n3=50, h=64, ear=22, tail=16, curl=-8, upl=.04, upr=.06)), (.58, P(R0, y=.08, z=-.14, pitch=32, arch=-4, n1=-32, n2=-30, n3=-26, h=-22, ear=34, tail=62, curl=10, jaw=26)), (.95, P(R0, y=.06, z=-.13, pitch=34, arch=-4, n1=-31, n2=-29, n3=-26, h=-24, ear=34, tail=50, curl=20, jaw=30)), (1.14, P(R0, y=-.02, z=-.14, pitch=20, n1=-14, n2=-5, n3=4, h=12, ear=30, tail=40, curl=16, jaw=16)), (1.32, P(R0, y=-.08, z=-.23, pitch=-6, arch=6, n1=24, n2=38, n3=51, h=64, ear=28, tail=26), 1.4), (1.54, P(R0, y=-.03, z=-.16, n1=10, n2=22, n3=35, h=48)), (T, R0)]
    feet = [(0, P()), (.25, P()), (.365, P(fl=(0, -.01, 0, 38, 6), fr=(0, -.01, 0, 38, 6), kl=(0, -.12, .17, -10, 34), kr=(0, -.14, .20, -6, 34))), (.47, P(fl=(-.03, -.06, .50, 60, 40), fr=(.03, -.18, .44, 60, 44), onl=1, onr=1, kl=(-.02, -.36, .50, 44, 62), kr=(.02, -.53, .46, 48, 68))), (.60, P(fl=(-.03, .02, .78, 70, 84), fr=(.03, -.20, .60, 58, 74), onl=1, onr=1, kl=(-.03, -.43, .81, 60, 66), kr=(.03, -.56, .65, 76, 92))), (.76, P(fl=(-.03, -.14, .94, 44, 66), fr=(.03, -.20, .68, 64, 84), onl=1, onr=1, kl=(-.03, -.47, .91, 40, 44), kr=(.03, -.58, .71, 78, 96))), (.96, P(fl=(-.03, .02, .82, 68, 84), fr=(.03, -.36, .86, 40, 62), onl=1, onr=1, kl=(-.03, -.43, .79, 66, 80), kr=(.03, -.64, .81, 46, 52))),
            (1.16, P(fl=(-.03, -.26, .42, 0, 20), fr=(.03, -.36, .44, 0, 20), onl=.4, onr=.4, kl=(-.03, -.4, .39, 24, 20), kr=(.03, -.6, .41, 22, 16))), (1.30, P(fl=(-.01, -.10, 0, 0, 0), fr=(.01, -.16, 0, 0, 0)), 2), (1.48, P(fl=(-.01, -.10, 0, 0, 0), fr=(.01, -.16, 0, 0, 0))), (1.56, P(fl=(-.01, -.10, 0, 0, 0), fr=(0, -.08, .05, 20, 24))), (1.64, P(fl=(-.01, -.10, 0, 0, 0)), 1.5), (1.72, P(fl=(0, -.05, .05, 20, 24))), (1.80, P(), 1.5), (T, P())]
    cry = float(flow(t, (.50, 0), (.64, 1), (1.0, .8), (1.15, 0))); return P.late(t, T, body, LAGS) + flow(t, *feet) + cry * P(ns=7 * math.sin(t * 21), ht=5 * math.sin(t * 21 - .9), h=2.5 * math.sin(t * 42), jaw=3 * math.sin(t * 50))


def fall(t, T):
    """The forelegs give way: one knee hits the ground, then the other, the breast drops on them. Only then the haunches go, the body rolls on its left side from the shoulders back, and last the neck lays the head down."""
    side = dict(x=.36, y=-.10, roll=84, loose=1, ear=30, lid=1, tail=4, tailr=-78, flow=1)
    body = [(0, R0), (.09, P(R0, y=.05, z=-.14, pitch=7, n1=-18, n2=-6, n3=12, h=6, jaw=20, ear=34, lid=.3)), (.42, P(R0, x=-.01, y=-.02, z=-.12, pitch=-21, arch=2, n1=20, n2=24, n3=28, h=30, jaw=14, ear=20, roll=2, twist=3, tail=20, lid=.2), 1.7), (.48, P(R0, x=.00, y=-.05, z=-.14, pitch=-25, arch=1, n1=25, n2=28, n3=31, h=34, jaw=12, ear=16, roll=2, twist=0, tail=18, lid=.2)),
            (.57, P(R0, x=.01, y=-.08, z=-.17, pitch=-33, arch=0, n1=36, n2=40, n3=44, h=46, jaw=16, ear=10, roll=3, twist=4, tail=12, lid=.4), 1.8), (.63, P(R0, x=.02, y=-.08, z=-.19, pitch=-30.5, arch=2, n1=42, n2=52, n3=60, h=66, jaw=9, ear=4, roll=6, twist=9, tail=8, lid=.4)), (.72, P(R0, x=.06, y=-.09, z=-.28, pitch=-25, arch=5, n1=36, n2=44, n3=50, h=54, nt=6, jaw=12, roll=15, twist=17, tail=0, lid=.5)), (.84, P(R0, x=.19, y=-.09, z=-.53, pitch=-13, arch=5, n1=30, n2=34, n3=38, h=40, nt=22, ns=4, jaw=13, roll=47, twist=16, ear=20, tail=2, tailr=-40, flow=.6, lid=.6, loose=.5)),
            (.98, P(R0, **{**side, "z": -.79, "pitch": -3, "n1": 24, "n2": 22, "n3": 20, "h": 18, "nt": 52, "ht": -10, "ns": 10, "jaw": 14, "twist": 5, "lid": .7}), 1.7), (1.06, P(R0, **{**side, "z": -.765, "pitch": -2, "roll": 82, "n1": 26, "n2": 24, "n3": 22, "h": 20, "nt": 74, "ht": -18, "ns": 12, "jaw": 12, "lid": .8})), (1.16, P(R0, **{**side, "z": -.785, "pitch": -1, "n1": 28, "n2": 28, "n3": 24, "h": 30, "nt": 112, "ht": -56, "ns": 14, "jaw": 12}), 1.6), (1.25, P(R0, **{**side, "z": -.785, "pitch": -1, "n1": 27, "n2": 26, "n3": 23, "h": 28, "nt": 108, "ht": -53, "ns": 14, "jaw": 16})), (1.36, P(R0, **{**side, "z": -.785, "pitch": -1, "n1": 28, "n2": 28, "n3": 24, "h": 30, "nt": 112, "ht": -56, "ns": 14, "jaw": 13}), 1.4), (T, P(R0, **{**side, "z": -.785, "pitch": -1, "n1": 28, "n2": 28, "n3": 24, "h": 30, "nt": 112, "ht": -56, "ns": 14, "jaw": 13}))]
    rest = dict(fl=(-.80, .10, .13, 0, 40), fr=(-.62, -.10, .28, 0, 34), hl=(-.86, -.10, .14, 0, 0), hr=(-.52, .20, .30, 0, 0)); down = dict(kl=(.02, -.08, -.359, 86, 138), kr=(-.02, -.24, -.375, 86, 138)); on = dict(onl=1, onr=1, upl=.05, upr=.05, outl=10, outr=10)
    feet = [(0, P()), (.08, P(kl=(0, -.02, -.01, 10, 2), kr=(0, -.02, -.01, 8, 2))), (.17, P(onl=1, onr=1, fl=(0, .04, .05, 20, 22), fr=(0, .02, .05, 16, 18), kl=(.01, -.10, -.06, 42, 20), kr=(-.01, -.11, -.02, 30, 18))), (.23, P(onl=1, onr=1, fl=(0, .07, .08, 30, 34), fr=(0, .03, .08, 22, 26), kl=(.02, -.13, -.10, 80, 38), kr=(-.02, -.17, -.05, 46, 22))), (.29, P(onl=1, onr=1, fl=(0, .10, .10, 40, 46), fr=(0, .05, .12, 30, 36), kl=(.02, -.13, -.17, 90, 84), kr=(-.02, -.24, -.08, 82, 40))), (.35, P(onl=1, onr=1, fl=(0, .18, .08, 48, 52), fr=(0, .10, .10, 42, 46), kl=(.02, -.11, -.26, 90, 116), kr=(-.02, -.28, -.16, 90, 86))), (.42, P(**{**on, "upl": .02, "upr": .02}, kl=down["kl"], kr=(-.02, -.29, -.28, 86, 116), fl=(0, .30, .06, 60, 60), fr=(0, .20, .06, 60, 60)), 1.7), (.48, P(**{**on, "upl": .03, "upr": .03}, **down, fl=(0, .30, .06, 60, 60), fr=(0, .20, .06, 60, 60)), 1.8), (.57, P(**{**on, "outl": 20, "outr": 20}, **down, fl=(0, .30, .06, 60, 60), fr=(0, .20, .06, 60, 60))), (.70, P(**on, **{**down, "kl": (-.06, -.12, -.369, 86, 130), "kr": (-.10, -.28, -.35, 80, 120)}, fl=(-.20, .24, .08, 50, 60), fr=(-.14, .14, .10, 50, 60))),
            (.90, P(onl=.0, onr=.0, kl=(-.5, -.1, -.29, 60, 60), kr=(-.46, -.36, -.11, 40, 50), fl=(-.62, .16, .21, 16, 46), fr=(-.50, -.04, .34, 14, 40), hl=(-.62, -.07, .17, 0, 0), hr=(-.37, .14, .30, 0, 0))), (1.02, P(**{**rest, "fl": (-.80, .10, .18, 0, 40), "fr": (-.62, -.10, .36, 0, 34), "hr": (-.52, .20, .38, 0, 0)})), (1.14, P(**rest), 1.5), (T, P(**rest))]
    return P.late(t, T, body, {"n3": .01, "h": .02, "jaw": .03, "roll": .02}) + flow(t, *feet)


def tumble(p, t, T):
    """the fall. The body rolls over the forelegs that it has dropped on and rides on them; their cannons stay level, give way a little to the breast and open when it lies on its side"""
    v, u, w = fall(t, T) + AWAY, float(fade(t, .80, 1.08)), float(fade(t, .63, .66) * (1 - fade(t, 1.06, 1.16))); a, b = Pose(p.rig), Pose(p.rig); pose(a, fall(.63, T) + AWAY); pose(b, fall(T, T) + AWAY)

    def lie(q, v):
        pose(q, v); level = turn(P.read(v)[0]["pitch"] - P.read(fall(.63, T))[0]["pitch"] - 13 * float(flow(t, (.64, 0), (.76, 1), (.84, 1), (.94, 0))))
        for leg in (LEGS["fl"], LEGS["fr"]) if w else ():
            for n in (leg.blade, *leg.bones): fold = level @ a.local[n] if n == leg.bones[2] else a.local[n]; q.local[n] = mix(q.local[n], mix(fold, b.local[n], u), w); q.slid[n] = q.slid.get(n, 0) * (1 - w) + w * (a.slid.get(n, 0) * (1 - u) + b.slid.get(n, np.zeros(3)) * u)
        return max(LEGS[leg].deep(q, (.10, .065, .045), .08) for leg in ("fl", "fr"))
    for _ in range(6): v = v + P(pitch=55 * max(lie(Pose(p.rig), v), 0) * float(fade(t, .60, .66)))
    lie(p, v)


GAITS = {"walk": (31 / 30, walk), "run": (16 / 30, run)}
AWAY = P(y=.28, **{n: (0, .28, 0, 0, 0) for n in (*LEGS, *KNEE)})  # in a fight it stands further back, so that the lowered head does not touch the opponent before it strikes
CLIPS = {n: (T, n in ("ready", "walk", "run", "charge", "guard", "stagger", "idle"), (lambda f, home, off: lambda p, t, T: pose(p, f(t, T) + off, home))(f, PATH if n in GAITS else HOME, 0 if n in GAITS or n == "idle" else AWAY)) for n, (T, f) in {
    "idle": (3.2, idle), "ready": (50 / 30, ready), "strike": (1.0, strike), "strike_b": (1.0, strike_b), "heavy": (1.6, heavy), "cast": (1.6, cast), "charge": (1.2, charge), "guard": (50 / 30, guard), "hit": (17 / 30, hit), "stagger": (1.7, stagger), "fall": (1.6, fall), **GAITS, "roar": (1.9, roar)}.items()}
CLIPS["fall"] = (1.6, False, tumble)
HOCKS = [("hips", (0, .46, .98), .24), ("hips", (0, .42, .82), .22), *(ball for s, thigh, shank, rear in (("l", ((.27, .40, 1.08), (.24, .44, .94)), ((.22, .46, .78), (.23, .56, .66)), ((.22, .67, .52), (.25, .69, .36))), ("r", ((-.28, .38, 1.08), (-.25, .38, .94)), ((-.23, .42, .78), (-.24, .50, .66)), ((-.25, .55, .51), (-.28, .51, .35)))) for ball in (*((f"thigh_{s}", c, .16) for c in thigh), (f"shank_{s}", shank[0], .17), (f"shank_{s}", shank[1], .17), *((f"rear_{s}", c, .15) for c in rear)))]  # haunches, what is between them, and hocks, for the tail to go round
BARREL = lambda k: [("chest", (0, -.52, 1.08), .325), ("chest", (0, -.40, 1.12), .315), ("chest", (0, -.26, 1.06), .325), ("chest", (k * .11, -.54, 1.03), .265), ("chest", (k * .15, -.62, 1.04), .19), ("neck1", (0, -.62, 1.28), .23), ("neck1", (0, -.40, 1.42), .12), ("neck2", (0, -.64, 1.40), .205), ("neck2", (0, -.58, 1.46), .17), ("neck2", (0, -.70, 1.56), .155)]  # breast, shoulder and neck, for the locks to lie on
MUZZLE = [("head", (0, -.90, 1.74), .125), ("head", (0, -.95, 1.66), .125), ("head", (0, -1.03, 1.65), .115), ("head", (0, -1.12, 1.60), .085), ("head", (0, -1.21, 1.54), .06), ("jaw", (0, -1.04, 1.55), .09), ("jaw", (0, -1.14, 1.48), .065)]  # the head, for the locks to slide along
CLIPS = alive(BONES, CLIPS, [
    Strand(("tail1", "tail2", "tail3", "tail4", "tail5"), (3.2, 2.1), .70, .7, 1.6, floor=.20, most=34, round=HOCKS, gap=.15, limp={"fall": (.50, .85, .192)}), Strand(("mane_a1", "mane_a2"), (5, 3), .3, .3, 1.5), Strand(("mane_b1", "mane_b2"), (5, 3), .3, .3, 1.5), Strand(("mane_c1", "mane_c2"), (5, 3.5), .35, .3, 1.2),
    Strand(("lock_l1", "lock_l2", "lock_l3"), (4, 3), .6, .8, 13, most=70, floor=.13, round=BARREL(1) + MUZZLE, hang=.85), Strand(("lock_r1", "lock_r2", "lock_r3"), (4, 3), .6, .8, 13, most=70, floor=.13, round=BARREL(-1) + MUZZLE, hang=.85), Strand(("forelock",), (6, 6), .3, .3, 1), Strand(("ear_l",), (7, 7), .3, .2, .5), Strand(("ear_r",), (7, 7), .3, .2, .5)], SPEED)
