"""Moss turtle: an old tortoise that carries a garden; the shell is one rock, everything else moves slowly and falls heavily."""
import math
from . import fourlegged
from .fourlegged import Eye, Leg, Posture, Skin, Strand, agree, along, alive, blur, cells, close, curve, dye, ease, fade, flow, limb, linked, noise, np, painting, pieces, ramp, shades, spread, stride, turn, world

HEIGHT = 1.75
TONE = .72
UNWRAP = spread(lambda c: np.where((c[:, 1] < -.52) & (c[:, 2] > .6) & (abs(c[:, 0]) < .24), 1.6, 1.0) * np.where(EYES.near(c) < .055, 1.6, 1.0) * np.where(np.linalg.norm((c - (0, .09, .60)) / (.505, .625, .325), axis=1) < 1, .3, 1.0))  # more for face and neck, most for the eyes, less for the body inside the shell
MOUTH = {"at": (0, -1.0, .886), "hinge": (0, -.86, .886), "chin": .12, "half": .17, "teeth": False, "lining": (.40, .08, .07), "depth": (.60, 0), "tongue": (.62, .25, .24), "gloss": (.92, .60, .55)}
EYES = Eye((.120, -.928, .980), (.83, -.55, .055), (.42, .82, .38), a=.040, b=.026, rise=.012, opens=110)


BONES = [("root", None, (0, 0, 0), (0, 0, .2)), ("shell", "root", (0, .05, .60), (0, .05, 1.2)), ("neck1", "shell", (0, -.42, .74), (0, -.60, .82)), ("neck2", "neck1", (0, -.60, .82), (0, -.76, .88)), ("head", "neck2", (0, -.76, .88), (0, -1.08, .93)), ("jaw", "head", (0, -.86, .875), (0, -1.08, .83)),
         ("tail1", "shell", (0, .58, .49), (0, .82, .47)), ("tail2", "tail1", (0, .82, .47), (0, 1.10, .515)), ("tail3", "tail2", (0, 1.10, .515), (.03, 1.52, .83)), *EYES.bones(),
         ("fern_a", "shell", (-.24, -.10, 1.34), (-.30, -.34, 1.56)), ("fern_b", "shell", (-.22, -.02, 1.36), (-.20, .08, 1.72)), ("pine1", "shell", (.22, .42, 1.24), (.24, .44, 1.46)), ("pine2", "pine1", (.24, .44, 1.46), (.25, .45, 1.74))] + [
         b for s, k in (("l", 1), ("r", -1)) for b in ((f"arm_{s}", "shell", (k * .42, -.36, .66), (k * .47, -.46, .37)), (f"fore_{s}", f"arm_{s}", (k * .47, -.46, .37), (k * .46, -.41, .13)), (f"foot_{s}", f"fore_{s}", (k * .46, -.41, .13), (k * .475, -.68, .04)),
                                                      (f"thigh_{s}", "shell", (k * .33, .36, .60), (k * .345, .36, .34)), (f"shank_{s}", f"thigh_{s}", (k * .345, .36, .34), (k * .34, .46, .13)), (f"heel_{s}", f"shank_{s}", (k * .34, .46, .13), (k * .355, .24, .04)))]


RING = .085
TAIL = ((0, .42, .505, .300, .150), (0, .54, .495, .290, .155), (0, .66, .480, .262, .150), (0, .78, .470, .222, .140), (0, .90, .475, .182, .126), (0, 1.02, .495, .148, .110), (0, 1.14, .530, .118, .094), (.005, 1.25, .580, .092, .078), (.012, 1.35, .645, .068, .060), (.020, 1.43, .715, .044, .040), (.028, 1.49, .785, .020, .018), (.032, 1.525, .835, .001, .001))  # a line with half width and half height


def armour():
    """the tail as rows for `limb`, with the metres from its root: bony rings that flare towards the tip, each lying over the next"""
    q = curve(TAIL, RING / 5); s = np.linspace(0, 1, len(q)) * np.linalg.norm(np.diff(curve(TAIL, .002)[:, :3], axis=0), axis=1).sum(); q[:, 3:] *= np.where(s < 1.5 * RING, 1, .93 + .15 * np.modf(s / RING + .02)[0] ** 1.3)[:, None]; return q, s


def thorns():
    """spikes on the rings of the tail: root, tip and radius of each; one row along the ridge, and pairs beside it near the tip"""
    q, s = armour(); T = np.gradient(q[:, :3], axis=0); T /= np.linalg.norm(T, axis=1)[:, None]; out = []
    for ring, side, h in ((3, 0, .06), (5, 0, .08), (7, 0, .10), (9, 0, .125), (11, 0, .15), (12, 0, .16), (13, 0, .13), *((r, k, h) for r, h in ((8, .07), (10, .09), (12, .10)) for k in (1, -1))):
        i = abs(s - (ring + .85) * RING).argmin(); t = T[i]; up = np.array([side, 0, .35 if side else 1]); up = up - t * (up @ t); up /= np.linalg.norm(up); r = q[i, 3] * abs(up[0]) + q[i, 4] * abs(up[2]); a = q[i, :3] + up * r * .84; out.append((a, a + (.80 * up + .60 * t) * h, .20 * h + .008))
    return out


PLATE = 19  # degrees that one plate of the rim is wide


def brim(step=2.375):
    """the rim of the shell round the back, which the generated model lacks: points by the angle from the middle of the back and along its section, from inside the dome over the lip to its underside"""
    a = np.arange(-66.5, 66.6, step); k = abs(a); half = 1 - (2 * np.modf(a / PLATE + 10.5)[0] - 1) ** 2; by = lambda *v: np.interp(k, (0, 24, 44, 54, 66.5), v); out = by(.835, .805, .745, .715, .600) + .022 * half - .012; low = by(.665, .640, .595, .570, .555) - .010 * half
    r = np.stack([out - .21, out - .13, out - .060, out - .004, out, out - .012, out - .075, out - .24], 1); z = np.stack([low + .215, low + .150 + .008 * half, low + .080 + .010 * half, low + .012, low - .010, low - .026, low - .022, low + .035], 1); a = np.radians(a)[:, None]
    return np.stack([r * np.sin(a), .06 + r * np.cos(a), z], 2)


def made(V, corners):
    """what of the triangles (or edges) ADD has made: 1 the tail, 2 its spikes, 3 the lids, 4 the rim at the back, 5 the body inside the shell"""
    n = linked(corners); C = V[corners].reshape(-1, 3); m = np.repeat(n, corners.shape[1]); most = lambda v: (lambda a: (np.maximum.at(a, m, v), a)[1])(np.full(n.max() + 1, -9.0)); mid = np.stack([np.bincount(m, c) for c in C.T], 1) / np.bincount(m)[:, None]; kind = np.where(most(C[:, 1]) > 1.45, 1, 0)
    kind[np.min([np.linalg.norm(mid - a * .7 - b * .3, axis=1) for a, b, _ in thorns()], 0) < .035] = 2; kind[(most(EYES.near(C)) < .09) & (np.bincount(m, EYES.place(C)[2]) / np.bincount(m) > 70)] = 3
    kind[np.linalg.norm(mid - brim().reshape(-1, 3).mean(0), axis=1) < .05] = 4; kind[np.bincount(m, abs(np.linalg.norm((C - (0, .09, .60)) / (.50, .62, .32), axis=1) - 1)) / np.bincount(m) < .02] = 5; return kind[n]


def ADD(bm, paint):
    """The generated model has two tails, one to each side: it gets one in the middle, with rings and spikes. Its lips stand open over a cavity: they are closed and brought to one height, for cut_mouth to open. Loose skin leads from the shell to the tail, and a body fills the shell behind the holes."""
    import bmesh
    from mathutils import Matrix
    agree(bm); hide = (.17, .15, .09); r, g, _ = shades(bm).T; x, y, z = np.array([f.calc_center_median() for f in bm.faces]).T; up = np.array([f.normal.z for f in bm.faces]); x = abs(x)
    drool = (x > .125) & (x < .18) & (y > -.90) & (y < -.83) & (z > .72) & (z < .825) & (r > 1.33 * g); inner = (y < -.93) & (x < .125) & ((up < -.6) & (z > .874) & (z < .915) | (up > .8) & (z > .868) & (z < .892) & (y > -1.075))
    bmesh.ops.delete(bm, geom=[f for f, bad in zip(list(bm.faces), drool | inner) if bad], context="FACES"); at = lambda e: np.array(e.verts[0].co) * .5 + np.array(e.verts[1].co) * .5
    close(bm, paint, [e for e in bm.edges if e.is_boundary and (m := at(e))[1] < -.90 and .855 < m[2] < .905])
    for v in bm.verts:
        if v.co.y < -.93 and abs(v.co.x) < .2: v.co.z += float((.0105 * fade(-v.co.y, 1.04, 1.08) + .004 * fade(abs(v.co.x), .06, .10)) * (1 - fade(abs(v.co.z - .88), .03, .09)))
    n = np.array([.66, .75, 0]); old = lambda f, s: (c := np.array(f.calc_center_median()) * [s, 1, 1])[1] > .5 and .26 < c[2] < .80 and c[0] > .1 and (c - [.31, .72, 0]) @ n > -.02
    bmesh.ops.delete(bm, geom=[f for f in bm.faces if old(f, -1) or old(f, 1)], context="FACES")
    x, y, z = np.array([f.calc_center_median() for f in bm.faces]).T; x = abs(x); long = np.array([max(e.calc_length() for e in f.edges) for f in bm.faces]); rag = (y > .64) & (x < .42) & (z < .705) | (y > .58) & (x < .46) & (z > .57) & (z < .87) & (shades(bm).max(1) < .24) | (y > .50) & (x < .50) & (z > .27) & (z < .72) & (y + z < 1.42) & ((long > .095) | (x > .18) & (z > .40) & (y > .60)) | (y > .56) & (y < .84) & (x < .34) & (z > .27) & (z < .37) | (y > .60) & (x > .34) & (z > .44) & (z < .64)  # splinters around the root of the tail
    bmesh.ops.delete(bm, geom=[f for f, bad in zip(list(bm.faces), rag) if bad], context="FACES"); bmesh.ops.delete(bm, geom=[f for p in pieces(bm) if sum(f.calc_area() for f in p) < (.010 if min(f.calc_center_median().y for f in p) > .15 and max(f.calc_center_median().z for f in p) < .80 else .0012) for f in p], context="FACES")
    close(bm, paint, [e for e in bm.edges if e.is_boundary and max(v.co.z for v in e.verts) < .8 and max(v.co.y for v in e.verts) < .5], hide); close(bm, paint, list(bm.edges), most=16)
    q, _ = armour(); limb(bm, paint, [(*r, (0, 1, 1)) for r in q], (0, 0, 1), 16, RING / 5)
    for a, b, r in thorns(): limb(bm, paint, [(*(a + (b - a) * u + np.array([0, 0, .10 * u * u * np.linalg.norm(b - a)])), r * w, r * w, (1, 0, 1)) for u, w in ((-.2, 1.05), (.25, .82), (.65, .42), (1, .02))], (1, 0, .2), 6, .035)
    EYES.add(bm, paint, lids=True); row = [[bm.verts.new(p) for p in q] for q in brim()]
    for p, q in zip(row, row[1:]):
        for i in range(len(p)): j = (i + 1) % len(p); [dye(bm, paint, bm.faces.new(t), (0, 1, 0)) for t in ((p[i], q[i], q[j]), (p[i], q[j], p[j]))]
    for p in (row[0], row[-1][::-1]): [dye(bm, paint, bm.faces.new((p[0], p[i], p[i + 1])), (0, 1, 0)) for i in range(1, len(p) - 1)]
    ball = bmesh.ops.create_icosphere(bm, subdivisions=3, radius=1, matrix=Matrix.Translation((0, .09, .60)) @ Matrix.Diagonal((.50, .62, .32, 1)))["verts"]
    for f in {f for v in ball for f in v.link_faces}:
        dye(bm, paint, f, hide)


def crust(at, way, A=40, E=14):
    """metres that points stand off the bare shell: leaves above 0, the grooves between the plates below. In every direction from its middle most of the skin is bare shell."""
    q = (at - (0, .06, .60)) / (.62, .74, .80); r = np.linalg.norm(q, axis=1); d = q / r[:, None]; a, e = (np.arctan2(d[:, 0], -d[:, 1]) / np.pi + 1) / 2 * A, np.arcsin(np.clip(d[:, 2], 0, 1)) / (np.pi / 2) * (E - 1e-3); some = (at[:, 2] > .5) & ((way * d).sum(1) > .35) & (r > .6) & (r < 1.6)
    n = (np.minimum(a.astype(int), A - 1) * E + e.astype(int))[some]; o = np.lexsort((r[some], n)); k = np.bincount(n, minlength=A * E); first = np.searchsorted(n[o], np.arange(A * E)); w = (k > 20) * 1.0; v = np.where(k > 20, r[some][o][np.minimum(first + (k * .22).astype(int), len(o) - 1)], 0).reshape(A, E); w = w.reshape(A, E)

    def even(m): m = np.roll(m, 1, 0) * .25 + m * .5 + np.roll(m, -1, 0) * .25; m = np.pad(m, ((0, 0), (1, 1)), "edge"); return m[:, :-2] * .25 + m[:, 1:-1] * .5 + m[:, 2:] * .25
    v = even(v) / np.maximum(even(w), 1e-6); a, e = a - .5, np.clip(e - .5, 0, E - 1.001); i, j = np.floor(a).astype(int), e.astype(int); u, t = a - i, e - j; g = lambda x, y: v[x % A, y]; return .7 * (r - (g(i, j) * (1 - t) + g(i, j + 1) * t) * (1 - u) - (g(i + 1, j) * (1 - t) + g(i + 1, j + 1) * t) * u)


def skin(px, S):
    """The design picture laid over the model from both sides. Where it does not reach, the generated skin in the colours of the picture, with what a painter would add: grooves, scales, wrinkles, ribs of leaves, needles, bark."""
    on = S.on; at, way, own = S.at[on], S.way[on], px[on][:, :3].astype(float); x, y, z = at.T; one = lambda a: a[:, None]; lay = lambda c, new, k: c * (1 - one(k)) + new * one(k); lit = way @ (np.array([-.35, -.45, .82]))
    sheet = painting("moss_turtle", "sheet"); a, ka = sheet.paint(S, at, way); b, kb = sheet.paint(S, at * (-1, 1, 1), way * (-1, 1, 1), near=.05); known = np.maximum(ka, kb); pic = (a * one(ka ** 4) + b * one(kb ** 4)) / np.maximum(one(ka ** 4 + kb ** 4), 1e-9); fine, broad, tiny = noise(at, .035, 1), noise(at, .12, 2), noise(at, .013, 3)
    # what is what
    rim = np.interp(y, (-.62, -.40, -.20, 0, .30, .60), (.80, .67, .56, .50, .47, .50)); h = crust(at, way); part, long, wide = S.leaves(); mean = lambda v: (np.bincount(part, v) / np.maximum(np.bincount(part), 1))[part]; small = np.bincount(part)[part] < 420
    green = fade(own[:, 1] - own[:, 0], .005, .035); blade = np.maximum(fade(mean(h), .04, .06), small * 1.0); kind = made(S.V, S.F)[S.face[on]]; stump = np.isin(kind, (1, 2)); core = kind == 5; stump |= kind == 4; shell = fade(z - rim, -.03, .02) * (1 - fade(-y, .56, .62) * (abs(x) < .3)) * ~stump * ~core; dome = shell * fade(z - rim - np.interp(y, (-.5, -.4, -.2, 0, .3), (.32, .26, .18, .14, .12)), 0, .03)
    pine = (np.hypot(x - .24, y - .44) < .05 + .9 * np.maximum(z - 1.30, 0)) & (z > 1.24) & (h > .02); wood = pine & (own[:, 0] > own[:, 1]) | (np.hypot(x - .24, y - .42) < .10) & (z > 1.12) & (z < 1.34) & (own[:, 0] > 1.12 * own[:, 1]); pine |= wood; leaf = np.maximum(dome * fade(h, .028, .040), (small & (mean(green) > .3)) * shell) * ~pine
    tail, neck = stump * 1.0, fade(-y, .48, .56) * (abs(x) < .3) * (1 - shell); leg = (1 - shell) * (1 - tail) * (1 - neck) * fade(np.maximum(abs(x) - .22, .24 - z), .0, .04); belly = (1 - shell) * (1 - tail) * (1 - neck) * (1 - leg); known = known * (1 - leaf) * ~pine * (1 - .85 * leg * fade(z, .10, .16))
    # the generated skin in the colours of the picture
    c = own + one(.9 - .5 * neck) * (own - S.soft(own, 5))
    for k in (shell * (1 - green), shell * green, neck, tail):
        w = (k > .7) & (known > .7)
        if w.sum() > 400: m, d = c[w].mean(0), c[w].std(0); q, e = pic[w].mean(0), pic[w].std(0); c = lay(c, q + (c - m) * np.minimum(e / d, 1.7), k)
    c = c * one(1 + .10 * broad + .10 * fine) * one(1 - .85 * dome * fade(S.soft(h, 9)[:, 0] - h, .003, .009) * (1 - green))
    # scales on the legs, folds on the belly and around the tail
    edge, off, who = cells(at * (1, 1, .85), .072, 4); t = .30 + .30 * who + 5 * (off @ (-.25, -.35, .75)) + .10 * fine + .12 * lit; hide = ramp(t, (0, (.09, .07, .05)), (.3, (.24, .20, .15)), (.55, (.40, .36, .29)), (.8, (.60, .57, .50)), (1, (.80, .78, .72))) * one(.12 + .88 * fade(edge, .002, .009)); c = lay(c, hide, leg)
    # the tail: bony rings in the tone of the legs, dark where one comes out from under the other, bright along their edges; moss on top of the first ones, black horn at the tip
    q, far = armour(); i = np.zeros(len(z), int); some = np.isin(kind, (1, 2)); i[some] = np.concatenate([np.linalg.norm(p[:, None] - q[None, :, :3], axis=2).argmin(1) for p in np.array_split(at[some], 40)]); T = np.gradient(q[:, :3], axis=0); T /= np.linalg.norm(T, axis=1)[:, None]; s = far[i] + ((at - q[i, :3]) * T[i]).sum(1); f = np.modf(np.maximum(s, 0) / RING + .02)[0]; edge, off, who = cells(at * (1, 1, 1), .060, 13)
    ring = ramp(.27 + .20 * f + .24 * who + 4 * (off @ (-.2, -.2, .8)) + .10 * fine + .08 * broad + .20 * lit - .20 * fade(s, .85, 1.15), (0, (.07, .055, .04)), (.3, (.22, .185, .14)), (.55, (.40, .36, .29)), (.8, (.60, .57, .50)), (1, (.82, .80, .74))) * one(.22 + .78 * fade(edge, .001, .007)) * one(.16 + .84 * fade(f + .03 * fine, .02, .20)); ring = lay(ring, ring * 1.35 + .05, fade(f, .78, .90) * (1 - fade(f, .96, 1)))
    ring = lay(ring, ramp(.46 + .30 * noise(at, .014, 9) + .22 * lit + .12 * broad, (0, (.04, .06, .02)), (.4, (.17, .23, .06)), (.8, (.42, .50, .15)), (1, (.64, .72, .28))), fade(noise(at, .075, 14) + .35 * fine + .5 * way[:, 2] - 1.1 * s, -.42, -.12) * fade(way[:, 2], .0, .45)); c = lay(c, ring, (kind == 1) * 1.0)
    out = np.linalg.norm(at - q[i, :3], axis=1) / np.maximum(q[i, 3:].mean(1), 1e-3); horn = ramp(.10 + .42 * fade(out, .9, 2.4) + .24 * lit + .10 * noise(at, .008, 12, (1, 1, 5)), (0, (.06, .045, .035)), (.35, (.27, .22, .17)), (.65, (.58, .52, .42)), (1, (.92, .87, .74))); c = lay(c, horn, (kind == 2) * 1.0); c = lay(c, ramp(.45 + .25 * broad + .15 * fine + .2 * np.sin(z * 90 + 3 * broad), (0, (.05, .035, .025)), (.4, (.20, .13, .08)), (.7, (.36, .25, .15)), (1, (.50, .38, .24))), belly * (kind == 0)); c = lay(c, pic, known * (1 - tail) * ~core)
    # inside the shell: loose skin in folds round legs and tail, in its shadow
    fold = abs(np.sin(26 * np.hypot(abs(x) - .30, z - .42) + 1.6 * broad + .5 * fine)); c = lay(c, ramp(.20 + .34 * fold + .10 * fine + .12 * lit, (0, (.05, .04, .03)), (.35, (.17, .14, .10)), (.7, (.34, .29, .21)), (1, (.50, .45, .35))) * one(.55 + .45 * fade(-way[:, 2], -.5, .5)), core * 1.0)
    # the plates of the rim at the back: weathered stone with rings of growth, dark joints, a worn bright edge, moss from above
    a = np.degrees(np.arctan2(x, y - .06)); f = np.modf(a / PLATE + 10.5)[0]; joint = np.minimum(f, 1 - f) * math.radians(PLATE) * .75; far = np.hypot(x, y - .06); lip = np.interp(abs(a), (0, 24, 44, 54, 66.5), (.835, .805, .745, .715, .600)); deep = lip - far; wave = np.sin((np.maximum(abs(2 * f - 1) * .11, .10 - deep) + .010 * fine) * math.tau / .030); stone = ramp(.42 + .07 * wave + .12 * fine + .14 * broad + .18 * lit, (0, (.10, .085, .07)), (.3, (.30, .27, .22)), (.55, (.52, .48, .41)), (.8, (.74, .71, .64)), (1, (.90, .89, .84)))
    stone = lay(stone, stone * 1.2 + .03, fade(-deep, -.022, -.006)) * one(.14 + .86 * fade(joint + .003 * tiny, .003, .013)) * one(1 - .55 * fade(deep, .10, .16)) * one(1 - .6 * fade(-way[:, 2], .1, .6)); c = lay(c, lay(stone, ramp(.44 + .30 * noise(at, .014, 17) + .22 * lit, (0, (.04, .06, .02)), (.4, (.17, .23, .06)), (.8, (.42, .50, .15)), (1, (.64, .72, .28))), fade(noise(at, .085, 18) + .4 * fine + 6 * (deep - .06), .02, .28) * fade(way[:, 2], -.1, .3)), (kind == 4) * 1.0)
    edge, off, who = cells(at, .062, 11); plate = ramp(.34 + .26 * who + 5 * (off @ (-.2, -.5, .7)) + .10 * fine + .10 * tiny, (0, (.10, .09, .09)), (.3, (.25, .25, .26)), (.55, (.42, .41, .39)), (.8, (.62, .60, .55)), (1, (.80, .78, .72))) * one(.15 + .85 * fade(edge, .001, .008)); c = lay(c, plate, neck * fade(z, .99, 1.03) * fade(way[:, 2], .3, .6) * (1 - known) * (y < -.70))  # the top of the head
    # the top of the neck, where the picture does not reach: the wrinkles of its sides go on over it, and the moss
    side = neck * known > .7; tone = pic[side & (y > -.80)].mean(0); u = -y + .014 * noise(at, .06, 15) + .16 * abs(x); f = np.modf(u / .026 + 10)[0]; g = np.modf(u / .061 + 10)[0]; fold = tone * one((.62 + .42 * np.sin(math.pi * f) + .16 * np.sin(math.pi * g) + .14 * fine + .16 * broad + .18 * lit) * (.55 + .45 * fade(np.minimum(f, 1 - f) * .026 + .002 * tiny, .0, .006)) * (.62 + .38 * fade(np.minimum(g, 1 - g) * .061 + .002 * fine, .001, .010))); moss = ramp(.45 + .30 * noise(at, .012, 9) + .25 * lit, (0, (.05, .07, .02)), (.4, (.19, .25, .07)), (.8, (.42, .50, .16)), (1, (.62, .70, .28)))
    c = lay(c, lay(fold, moss, fade(noise(at, .06, 16) + .4 * fine, .12, .42)), neck * (1 - fade(known, .25, .75)) * fade(way[:, 2], .05, .35) * (y > -.80) * (kind == 0)); c = lay(c, ramp(.42 + .22 * lit + .10 * np.sin(EYES.place(at)[2] * .35), (0, (.08, .07, .06)), (.5, (.33, .30, .26)), (1, (.60, .57, .50))), (kind == 3) * 1.0)
    # leaves: ribs on both sides of a midrib, bright at the tips
    rib = np.sin((long - .8 * abs(wide)) * math.tau / .028 + 40 * mean(tiny)); t = .24 + (.4 + .7 * blade) * np.clip(h, 0, .42) + .15 * rib * blade + .08 * fine + .14 * (1 - blade) * (tiny + broad) + .5 * mean(noise(at, .5, 5)) * (h > .1) + .10 * lit; fern = ramp(t, (0, (.02, .06, .02)), (.22, (.06, .16, .04)), (.45, (.17, .35, .07)), (.70, (.38, .58, .13)), (1, (.70, .82, .32))); fern = lay(ramp(t + .12, (0, (.05, .06, .02)), (.3, (.17, .22, .07)), (.6, (.40, .45, .14)), (1, (.68, .72, .30))), fern, blade); c = lay(c, lay(fern, np.array([.66, .78, .32]), (abs(wide) < .005) * .5 * blade * (mean(h) > .05)), leaf)
    # the pine: needles in tufts, bark
    edge, off, who = cells(at, .05, 7); tuft = ramp(.30 + .34 * lit + 6 * (off @ (-.2, -.3, .8)) + .16 * tiny + .10 * who, (0, (.015, .045, .025)), (.25, (.04, .12, .05)), (.5, (.10, .26, .08)), (.75, (.26, .45, .14)), (1, (.55, .70, .28))) * one(.35 + .65 * fade(edge, .0, .008)); bark = ramp(.45 + .3 * noise(at, .02, 8, (1, 1, 5)) + .2 * lit, (0, (.07, .04, .025)), (.4, (.26, .16, .09)), (.75, (.52, .36, .22)), (1, (.72, .56, .38))); c = lay(c, np.where(one(wood), bark, tuft), pine * 1.0)
    beard = neck * fade(y, -.80, -.84) * fade(.80 - z, 0, .03) * fade(own[:, 0] - own[:, 1], .01, .05); c = lay(c, ramp(.42 + .3 * noise(at, .014, 9, (1, 1, 5)) + .2 * fine, (0, (.05, .06, .02)), (.4, (.20, .24, .08)), (.8, (.44, .48, .17)), (1, (.62, .66, .28))), beard)
    c = lay(c, c[:, 1:2] * (1.2, 1, .75), fade(c[:, 0] / np.maximum(c[:, 1], .02), 1.7, 2.1) * (y > .2) * (z < .62) * (kind == 0))  # petals of the picture that fell on the skin under the rim
    # the eyes shine
    glow = fade(.05 - np.linalg.norm(np.stack([abs(x) - .126, y + .93, z - .99], 1), axis=1), 0, .012) * fade(c[:, 0] - c[:, 2], .22, .40) * fade(c[:, 0], .5, .7); c = lay(c, c * (1.1, 1.05, .8), glow)
    out = np.dstack([px[..., :3], np.ones(px.shape[:2])]).astype(float); out[on] = np.column_stack([np.clip(c, .012, 1), 1 - .6 * glow])
    print("PAINTED %.0f %% from the picture, %d pixels shine" % (100 * float((known > .5).mean()), (glow > .5).sum())); return S.bleed(out).astype(np.float32)


PAINT = lambda px, me: skin(px, Skin.of(me, len(px)))


def WEIGHTS(co, W, B):
    """The shell is one rock, belly included. Neck, legs and tail only own what lies close around them and under the rim, the plants what stands out of the shell."""
    x, y, z = co.T; at = {n: i for i, n in enumerate(B)}; seg = {n: (np.array(h, float), np.array(t, float)) for n, _, h, t in BONES}; near = lambda *names: np.min([along(co, *seg[n])[0] for n in names], 0); G = W * 1.0; W = np.zeros_like(W); jaw = G[:, at["jaw"]].copy() if "jaw" in at else np.zeros(len(co))
    rim = np.interp(y, (-.62, -.40, -.20, 0, .30, .60), (.80, .67, .56, .50, .47, .50)); under = 1 - fade(z - rim, -.05, .03)

    def give(names, mask, shares=None):
        i = [at[n] for n in names]; S = G[:, i] if shares is None else np.stack(shares, 1); W[:] = W * (1 - mask[:, None]); W[:, i] += mask[:, None] * S / np.maximum(S.sum(1, keepdims=True), 1e-9)
    give(["shell"], np.ones(len(co)))
    for s, k in (("l", 1), ("r", -1)):
        for names in ((f"arm_{s}", f"fore_{s}", f"foot_{s}"), (f"thigh_{s}", f"shank_{s}", f"heel_{s}")):
            sole = 1 - fade(z, .09, .20); up = G[:, [at[n] for n in names[:2]]]; up = up / np.maximum(up.sum(1, keepdims=True), 1e-9); fore = names[0].startswith("arm"); give(names, np.maximum(1 - fade(near(*names), .17, .33), 1 - fade(z, .15, .24)) * under * (x * k > .1) * (y < 0 if fore else y > 0) * (fade(rim - z, -.02, .12)), (up[:, 0] * (1 - sole), up[:, 1] * (1 - sole), sole))
    u = -y; e = np.hypot(x / .165, (z - np.interp(u, (.42, .50, .58, .66, .75), (.72, .755, .78, .815, .875))) / .185); tube = (1 - fade(e, 1.08, 1.18)) * fade(u, .43, .57)  # the neck is a tube of its own under the rim
    give(("neck1", "neck2", "head"), np.maximum(tube, fade(u, .65, .69) * (abs(x) < .28) * (z > .6)), (1 - fade(u, .54, .70), fade(u, .54, .70) * (1 - fade(u, .70, .82)), fade(u, .70, .82)))
    if "jaw" in at: W *= 1 - jaw[:, None]; W[:, at["jaw"]] = jaw
    edges = fourlegged.painted()[1]; kind, back = np.zeros(len(co), int), y.copy(); k, n = made(co, edges), linked(edges); kind[edges[:, 0]] = kind[edges[:, 1]] = k; part = np.zeros(len(co), int); part[edges[:, 0]] = part[edges[:, 1]] = n; low = np.full(n.max() + 1, 9.0); np.minimum.at(low, part, y); back = np.where(kind == 2, low[part], y)  # a spike goes with the ring that it stands on
    give(("tail1", "tail2", "tail3"), np.isin(kind, (1, 2)) * fade(back, .56, .72), (1 - fade(back, .74, .90), fade(back, .74, .90) * (1 - fade(back, 1.0, 1.20)), fade(back, 1.0, 1.20)))
    for n, k in (("l", 1), ("r", -1)): give(("lid_" + n,), ((kind == 3) & (x * k > 0)) * 1.0, (np.ones(len(co)),))
    give(("shell",), np.isin(kind, (4, 5)) * 1.0, (np.ones(len(co)),))
    h = z - .60 - .80 * np.sqrt(np.maximum(1 - (x / .62) ** 2 - ((y - .06) / .74) ** 2, 0)); rear = fade(y, -.18, .04)
    give(("fern_a", "fern_b"), fade(h, .02, .24) * ((z > 1.24) & (x < .06) & (y < .32)), (1 - rear, rear)); top = fade(z, 1.44, 1.56); give(("pine1", "pine2"), fade(h, .0, .10) * (z > 1.24) * (1 - fade(np.hypot(x - .24, y - .44) - .9 * np.maximum(z - 1.30, 0), .08, .14)), (1 - top, top)); return blur(W, edges, 8, (z > .16) & (z < rim - .01) & (y > -.52) & (kind == 0))  # soft skin between the legs, the belly and the rim


LEGS = {}
for s, k in (("l", 1), ("r", -1)): LEGS["f" + s] = Leg((f"arm_{s}", f"fore_{s}", f"foot_{s}"), ((k * .475, -.70, 0), (k * .46, -.30, 0))); LEGS["h" + s] = Leg((f"thigh_{s}", f"shank_{s}", f"heel_{s}"), ((k * .355, .23, 0), (k * .34, .62, 0)), hind=True)
HOME = {"fl": (.47, -.50, 0), "fr": (-.47, -.50, 0), "hl": (.35, .425, 0), "hr": (-.35, .425, 0)}
P = Posture("x y z pitch roll yaw n1 n2 h ns nt hs ht out jaw lid tail tails tuck loose door laid down", list(LEGS))
SPEED = {"walk": .8, "run": 1.8}
DOOR = {"fl": ((.42, -.60, .20), (.19, -.68, .20), (-.11, -.71, .225)), "fr": ((-.40, -.62, .28), (-.17, -.78, .31), (.13, -.84, .325)), "hl": ((.30, .24, .20), (.26, .44, .24), (.30, .16, .20)), "hr": ((-.30, .24, .20), (-.26, .44, .24), (-.30, .16, .20))}  # knee, ankle and toe while the shell lies on its front rim: the forearms cross before the opening, one on the other, the hind legs are gone
TIP = -13, -.235  # how far it leans forward then, in degrees, and how far down it is
LAID = {"fl": ((.58, -.50, .20), (.60, -.71, .155), (.50, -.97, .125)), "fr": ((-.60, -.40, .20), (-.68, -.60, .150), (-.69, -.87, .125)), "hl": ((.50, .22, .24), (.56, .42, .165), (.66, .20, .130)), "hr": ((-.48, .28, .24), (-.58, .47, .165), (-.71, .28, .130))}  # where they come to lie on the ground when the shell has dropped
MISSED = {}


def pose(p, v):
    """pitch: front up; n1, n2, h: neck and head as seen from outside, down; ns nt hs ht: their turn and tilt; out: metres that the neck reaches out of the shell; lid: eyes shut (1); tuck: shoulders and hips drawn into it; loose: the feet hang from the legs; door, laid: how far the legs are folded in front of the head, or lie as they fell; down: this for the left foreleg alone; the last number of a leg turns the toes inward"""
    c, legs = P.read(v); held = lambda n: world(p, p.rig.P[n])[1].T; p.shift(c["x"], c["y"], c["z"]); p.turn("shell", -c["pitch"], c["roll"], c["yaw"])
    for n, k in (("neck1", .25), ("neck2", .40), ("head", .35)): p.slide(n, y=-.93 * k * c["out"], z=.30 * k * c["out"])
    for n, a, k in (("neck1", "n1", .35), ("neck2", "n2", .75)): p.local[n] = held(n) @ turn(c[a], c["roll"] * (1 - k) + c["nt"] * k, c["yaw"] + c["ns"] * k)
    p.local["head"] = held("head") @ turn(c["h"], c["nt"] + c["ht"], c["yaw"] + c["ns"] + c["hs"]); p.turn("jaw", c["jaw"]); EYES.shut(p, c["lid"])
    for n, k in (("tail1", .5), ("tail2", .8), ("tail3", .9)): p.turn(n, c["tail"] * k, 0, c["tails"] * k)
    for s, k in (("l", 1), ("r", -1)): p.slide(f"arm_{s}", -.08 * k * c["tuck"], .05 * c["tuck"], .17 * c["tuck"]); p.slide(f"thigh_{s}", -.05 * k * c["tuck"], -.04 * c["tuck"], .16 * c["tuck"])
    at, G = world(p, "shell")
    for n, leg in LEGS.items():
        x, y, z, tip, turned = legs[n]; top, spot = leg.bones[0], np.array(HOME[n]) + (x, y, z); off = G.T @ (spot - at) - (np.array(HOME[n]) - p.rig.H["shell"]); give = np.array([.10 * off[0], .16 * off[1], 0]); p.slide(top, *(give * min(1, .04 / max(np.linalg.norm(give), 1e-9))))  # shoulder and hip give way a little inside the shell, towards the foot
        MISSED[n] = leg.put(p, spot, tip, yaw=turned * (-1 if n[1] == "l" else 1), loose=c["loose"])
        if c["door"] > 0: Q = G @ turn(-TIP[0]).T; leg.lay(p, [at + Q @ (np.array(q) - p.rig.H["shell"] - (0, 0, TIP[1])) for q in DOOR[n]], Q @ ((0, .9, -.45) if n[0] == "f" else (0, 0, -1.)), min(c["door"], 1))
        if (lies := max(c["laid"], c["down"] * (n == "fl"))) > 0: leg.lay(p, [np.array(q) + (at[0], at[1] - p.rig.H["shell"][1], 0) for q in LAID[n]], share=min(lies, 1))


STAND = P(z=-.03, pitch=0, n1=-9, n2=-9, h=7, out=-.02, tail=-4)
LOW = P(z=-.085, y=.03, pitch=-6, n1=22, n2=-6, h=6, out=-.30, jaw=6, tail=6, fl=(.075, -.07, 0, 0, -14), fr=(-.075, .01, 0, 0, -14), hl=(.05, -.02, 0, 0, -8), hr=(-.05, .05, 0, 0, -8))
LAGS = {"n1": .015, "n2": .03, "h ht hs": .05, "tail tails": .06}


def ready(t, T=1.6):
    """lies in wait: the front of the shell lowered, the head half under the rim, claws dug in; the weight rocks from foot to foot, the tail swings"""
    a = math.tau * t / T; s, c = math.sin(a), math.cos(a)
    return LOW + P(x=.024 * s, z=.010 * math.cos(2 * a - .5), y=.012 * c, pitch=1.2 * math.cos(a - .3), roll=2.4 * s, yaw=1.4 * math.sin(a - .3), n1=3 * math.cos(a - .8), n2=3.4 * math.cos(a - 1.2), h=3.6 * math.cos(a - 1.7), ns=-6 * math.sin(a - .8), nt=1.5 * math.sin(a - 1.2), out=.035 * math.cos(a - .9), jaw=3 * math.cos(a - 2), tails=24 * math.sin(a - .7), tail=4 * math.cos(2 * a), fr=(0, 0, 0, 11 * ease(2 * s - .6), 0), fl=(0, 0, 0, 11 * ease(-2 * s - .6), 0))


R0 = ready(0)


def walk(t, T, duty=.74):
    """the tortoise's walk: left hind, left fore, right hind, right fore; the shell leans over the foreleg that carries it and swings with every step"""
    f = t / T; w = lambda k, at: math.cos(math.tau * k * (f - at)); way = duty * T * SPEED["walk"]; legs = {}
    for n, at in (("hl", 0), ("fl", .38), ("hr", .5), ("fr", .88)): hind = n[0] == "h"; y, z, tip, _ = stride(f - at, duty, way, .09 if hind else .13, (20, 30, -12), late=.84, carry=.55); legs[n] = ((.35 if hind else .45) * z * (1 if n[1] == "l" else -1), y + (-.01 if hind else .01), z, tip, 0)
    return P(STAND, x=-.030 * w(1, .28), y=.012 * w(2, .1), z=-.04 + .014 * w(2, .14), pitch=-1 + 2.0 * w(2, .06), roll=-4.0 * w(1, .30), yaw=-3.2 * w(1, .40), n1=5 + 3 * w(2, .20), n2=5 + 3 * w(2, .26), h=10 + 3.5 * w(2, .34), ns=3 * w(1, .46), ht=1.5 * w(1, .4), out=.02 + .045 * w(2, .32), jaw=2, tails=12 * w(1, .55), tail=-3 + 2 * w(2, .3), **legs)


def run(t, T, duty=.46):
    """trundles at the opponent, horns first: the diagonal legs land almost together and the whole rock drops on them"""
    f = t / T; w = lambda k, at: math.cos(math.tau * k * (f - at)); way = duty * T * SPEED["run"]; legs = {}
    for n, at in (("hl", 0), ("fr", .06), ("hr", .5), ("fl", .56)): hind = n[0] == "h"; y, z, tip, _ = stride(f - at, duty, way, .13 if hind else .17, (26, 42, -14), late=.76, carry=.55); legs[n] = ((.3 if hind else .4) * z * (1 if n[1] == "l" else -1), y + (-.02 if hind else -.04), z, tip, 0)
    return P(STAND, x=-.022 * w(1, .78), z=-.05 + .026 * w(2, .40), pitch=-5 + 3.4 * w(2, .33), roll=-5.5 * w(1, .76), yaw=-4.5 * w(1, .56), n1=16 + 3 * w(2, .46), n2=12 + 3.5 * w(2, .50), h=24 + 4 * w(2, .56), ns=3.5 * w(1, .62), ht=2.5 * w(1, .6), out=.06 + .03 * w(2, .5), jaw=9 + 4 * w(2, .55), tails=14 * w(1, .7), tail=6 + 5 * w(2, .55), **legs)


def strike(t, T):
    """the shell is the anchor: the neck coils back under the rim, shoots out with the beak wide open, bites at .40 and wrenches"""
    body = [(0, R0), (.23, P(R0, y=.085, z=-.105, pitch=-2.5, n1=30, n2=-20, h=2, out=-.47, jaw=9, tail=10)), (.31, P(R0, y=.065, z=-.10, pitch=-4, n1=14, n2=-14, h=-10, out=-.26, jaw=40, tail=6)), (.40, P(R0, y=-.055, z=-.080, pitch=-8, n1=-5, n2=-3, h=5, out=.13, jaw=1, tail=-4), 1.9),
            (.47, P(R0, y=-.065, z=-.085, pitch=-7, n1=-3, n2=0, h=10, ns=8, ht=16, out=.095, jaw=0, tail=8)), (.57, P(R0, y=-.05, z=-.08, pitch=-6, n1=-2, n2=0, h=7, ns=-9, hs=-5, ht=-17, out=.04, jaw=0, tail=14)), (.70, P(R0, y=-.01, pitch=-5, n1=12, n2=0, h=7, ns=2, ht=4, out=-.17, jaw=3)), (T, R0)]
    return P.late(t, T, body, {"n2": .006, "tail tails": .05})


def strike_b(t, T):
    """leans over its left foreleg until the right one hangs free, heaves the shell up and brings shell and paw down together"""
    body = [(0, R0), (.22, P(R0, x=.075, y=.05, z=-.085, pitch=11, roll=8, yaw=-9, n1=6, n2=-12, h=-2, ns=-6, out=-.34, jaw=10, tail=-6, tails=-22)), (.31, P(R0, x=.075, y=.00, z=-.060, pitch=16, roll=10, yaw=-3, n1=0, n2=-14, h=-4, ns=-10, out=-.34, jaw=22, tail=0, tails=-10)), (.40, P(R0, x=.05, y=-.07, z=-.075, pitch=9, roll=4, yaw=8, n1=8, n2=-2, h=6, ns=-14, out=-.32, jaw=26, tail=14, tails=16), 1.3),
            (.53, P(R0, x=.01, y=-.09, z=-.165, pitch=-9, roll=-6, yaw=7, n1=24, n2=8, h=18, ns=-10, out=-.32, jaw=5, tail=-10, tails=12), 1.7), (.62, P(R0, x=.01, y=-.08, z=-.10, pitch=-4.5, roll=-1.5, yaw=6, n1=18, n2=-2, h=8, ns=-8, out=-.31, jaw=4, tail=12)), (.71, P(R0, x=.01, y=-.06, z=-.115, pitch=-6.5, roll=-3, yaw=4, n1=22, n2=0, h=10, ns=-5, out=-.30)), (T, R0)]
    feet = [(0, P()), (.05, P()), (.21, P(fr=(.02, .00, .36, 52, 0))), (.31, P(fr=(.08, -.22, .78, 10, 0))), (.40, P(fr=(.24, -.50, .74, -32, 0))), (.53, P(fr=(.20, -.36, 0, 0, 0)), 1.7), (.74, P(fr=(.20, -.36, 0, 0, 0))), (.84, P(fr=(.10, -.18, .08, 18, 0))), (.94, P(), 1.5), (T, P())]
    return P.late(t, T, body, {"n1": .01, "n2": .02, "h ht hs": .03, "tail tails": .05}) + flow(t, *feet)


def heavy(t, T):
    """heaves its whole weight up on the hind legs, lets it fall on the opponent with both forelegs and hits the ground like a rock"""
    body = [(0, R0), (.18, P(R0, y=.13, z=-.15, pitch=-8, n1=20, n2=16, h=22, out=-.32, tail=10)), (.44, P(R0, y=.17, z=.07, pitch=34, n1=-22, n2=-18, h=-6, out=-.02, jaw=24, tail=22)), (.57, P(R0, y=.14, z=.11, pitch=40, n1=-24, n2=-18, h=0, out=.04, jaw=32, tail=26)),
            (.70, P(R0, y=.02, z=.00, pitch=16, n1=-8, n2=-4, h=8, out=-.22, jaw=22, tail=0)), (.80, P(R0, y=-.04, z=-.18, pitch=-11, n1=14, n2=16, h=26, out=-.26, jaw=5, tail=-14), 1.6), (.92, P(R0, y=-.03, z=-.06, pitch=-3, n1=4, n2=6, h=14, out=-.26, jaw=6, tail=12)), (1.05, P(R0, y=-.03, z=-.12, pitch=-6, n1=9, n2=10, h=18, out=-.24, jaw=4)), (1.32, P(R0, y=0, z=-.05, pitch=-2, n1=0, n2=0, h=9, out=-.12)), (T, R0)]
    feet = [(0, P()), (.19, P()), (.45, P(fl=(-.03, -.02, .66, 46, 0), fr=(.03, -.10, .60, 40, 0))), (.57, P(fl=(-.02, -.22, .92, 4, 0), fr=(.02, -.28, .90, 0, 0))), (.70, P(fl=(-.06, -.52, .74, -26, 0), fr=(.06, -.54, .72, -26, 0))), (.80, P(fl=(-.02, -.30, 0, 0, 0), fr=(.02, -.30, 0, 0, 0)), 1.6),
            (1.10, P(fl=(-.02, -.30, 0, 0, 0), fr=(.02, -.30, 0, 0, 0))), (1.20, P(fl=(-.01, -.15, .07, 16, 0), fr=(.02, -.30, 0, 0, 0))), (1.30, P(fr=(.02, -.30, 0, 0, 0)), 1.5), (1.40, P(fr=(.01, -.15, .07, 16, 0))), (1.50, P(), 1.5), (T, P())]
    return P.late(t, T, body, LAGS) + flow(t, *feet)


def cast(t, T):
    """plants one foreleg after the other, draws breath into the shell and bellows: the neck shoots past its place, swings back and trembles, the shell sinks under the recoil"""
    body = [(0, R0), (.22, P(R0, x=-.03, y=.04, z=-.07, roll=-4, pitch=0, n1=14, n2=2, h=12, out=-.30)), (.32, P(R0, z=-.11, y=.05, roll=2, pitch=-4, n1=20, n2=6, h=18, out=-.34)), (.44, P(R0, x=.03, y=.06, z=-.08, roll=4, pitch=0, n1=24, n2=8, h=22, out=-.38, tail=6)), (.60, P(R0, y=.07, z=-.14, pitch=-4, n1=30, n2=6, h=28, out=-.45, tail=0)),
            (.80, P(R0, y=-.06, z=-.045, pitch=7, n1=-12, n2=-18, h=-20, out=.24, jaw=38, tail=22), 1.5), (.87, P(R0, y=-.07, z=-.05, pitch=8, n1=-15, n2=-22, h=-26, out=.31, jaw=42, tail=30)), (.97, P(R0, y=-.055, z=-.085, pitch=4.5, n1=-7, n2=-13, h=-15, out=.19, jaw=36, tail=16)), (1.06, P(R0, y=-.06, z=-.07, pitch=5.5, n1=-10, n2=-16, h=-18, out=.23, jaw=38, tail=20)), (1.16, P(R0, y=-.055, z=-.07, pitch=5, n1=-8, n2=-14, h=-16, out=.21, jaw=34, tail=18)), (1.36, P(R0, y=.01, z=-.075, n1=12, n2=2, h=10, out=-.16, jaw=8)), (T, R0)]
    feet = [(0, P()), (.10, P()), (.21, P(fl=(.03, -.03, .16, 16, 0))), (.31, P(fl=(.05, -.05, 0, 0, 0)), 1.9), (.35, P(fl=(.05, -.05, 0, 0, 0))), (.45, P(fl=(.05, -.05, 0, 0, 0), fr=(-.03, -.03, .16, 16, 0))), (.55, P(fl=(.05, -.05, 0, 0, 0), fr=(-.05, -.05, 0, 0, 0)), 1.9), (1.18, P(fl=(.05, -.05, 0, 0, 0), fr=(-.05, -.05, 0, 0, 0))), (1.26, P(fl=(.02, -.02, .05, 10, 0), fr=(-.05, -.05, 0, 0, 0))), (1.34, P(fr=(-.05, -.05, 0, 0, 0))), (1.42, P(fr=(-.02, -.02, .05, 10, 0))), (1.50, P()), (T, P())]
    roar = float(flow(t, (.78, 0), (.90, 1), (1.12, .8), (1.26, 0))); return P.late(t, T, body, {"h ht hs": .02, "tail tails": .04}) + flow(t, *feet) + roar * P(h=2.4 * math.sin(t * 73), n2=1.2 * math.sin(t * 73 + .8), ns=1.8 * math.sin(t * 58), out=.010 * math.sin(t * 66), roll=.6 * math.sin(t * 86), z=.004 * math.sin(t * 91), jaw=3 * math.sin(t * 66))


def charge(t, T):
    """sits on its haunches with the front heaved up and the neck reared above the shell, horns down at the opponent; forelegs and tail beat the ground in turn until the garden on its back shakes"""
    f = t / T; stamp = lambda f: flow(f, (0, 0), (.04, 0), (.27, 1), (.33, 1), (.42, 0, 2.2), (1, 0), loop=True); l, r = float(stamp(f)), float(stamp((f + .5) % 1)); jolt = lambda f: math.exp(-f * 14) * math.sin(f * 40) if f < .5 else 0.0; k = jolt((f - .42) % 1) + jolt((f - .92) % 1); a = math.tau * f; beat = lambda f: float(flow(f, (0, 0), (.30, 1), (.42, 0, 2.2), (.50, .10), (1, 0), loop=True)); b = beat(f) + beat((f + .5) % 1)
    return P(R0, x=.05 * (r - l), y=.06 + .015 * math.cos(2 * a), z=-.150 + .012 * (l + r) - .014 * k, pitch=20 + 2.5 * (l + r) - 3 * k, roll=6 * (r - l), yaw=4 * (r - l), n1=-34 + 4 * k, n2=-40 + 6 * k, h=34 + 8 * k, ns=-7 * (r - l), nt=3 * (r - l), out=.10 + .03 * math.cos(2 * a - 1), jaw=20 + 8 * math.cos(2 * a - 1.5), tail=-6 + 40 * b, tails=46 * math.cos(a - .9), fl=(.05, -.13 * l, .33 * l, 26 * l, -6), fr=(-.05, .04 - .15 * r, .33 * r, 26 * r, -6), hl=(.08, .02, 0, 0, -8), hr=(-.08, .02, 0, 0, -8))


def guard(t, T):
    """the rock on the ground, tipped forward onto its rim: the forearms are folded across the opening, behind them the eyes shine in the dark"""
    a = math.tau * t / T
    return P(z=TIP[1] + .005 * math.cos(a), pitch=TIP[0] + .7 * math.cos(a - .4), roll=.7 * math.sin(a), n1=16 + math.cos(a - .8), n2=6 + 1.5 * math.cos(a - 1.2), h=6 + 1.5 * math.cos(a - 1.6), ns=2.5 * math.sin(a - .5), out=-.525 + .012 * math.cos(a - .6), tail=-6, tails=52 + 4 * math.sin(a - .8), door=1)


def hit(t, T):
    """the shell takes the blow and rocks, the head is under the rim before it does"""
    body = [(0, R0), (.07, P(R0, x=-.03, y=.09, z=-.075, pitch=2, roll=-5, yaw=3, n1=20, n2=0, h=2, ht=8, out=-.46, jaw=14, lid=.9, tail=14)), (.17, P(R0, x=-.03, y=.10, z=-.13, pitch=-4, roll=-1.5, yaw=2, n1=28, n2=2, h=12, ht=3, out=-.50, jaw=3, lid=.5, tail=-6)), (.34, P(R0, x=-.01, y=.06, z=-.09, pitch=-7, roll=1.5, n1=25, n2=-3, h=8, out=-.38)), (T, R0)]
    return P.late(t, T, body, {"tail tails": .03})


def stagger(t, T):
    """its left foreleg has given way and lies under the edge of the shell, which hangs over it: it heaves itself up, trembles, and drops back; the head hangs out to the ground and swings after"""
    f = t / T; heave = lambda late: float(flow((f - late) % 1, (0, 0), (.42, 1), (.52, .92), (.61, -.22, 1.6), (.69, .10), (.79, 0), (1, 0), loop=True)); up, neck, head = heave(0), heave(.045), heave(.085); drop = lambda late: float(flow((f - late) % 1, (0, 0), (.54, 0), (.62, 1), (.76, .15), (1, 0), loop=True)); swing = lambda late: math.sin(math.tau * (f - late)); shiver = max(up, 0) * math.sin(t * 52)
    return P(R0, x=.03, y=.03, z=-.196 + .080 * up, pitch=-11.5 + 6 * up + .25 * shiver, roll=14 - 8 * up + .35 * shiver, yaw=3.5 - 2 * up, n1=34 - 7 * neck, n2=40 - 8 * neck + 5 * drop(.03), h=24 - 12 * head + 9 * drop(.06), ns=10 + 9 * swing(.18), hs=5 * swing(.26), nt=4 * swing(.2), ht=9 * swing(.28), out=.11 - .03 * neck, jaw=13 + 5 * up + 12 * drop(.03), lid=.45 + .20 * swing(.3) + .25 * drop(.02), tail=-46, tails=9 * swing(.3),
             down=1, fr=(-.15, -.10, 0, 0, -14), hl=(.07, .06, 0, 0, 0), hr=(-.12, -.06, 0, 0, 0))


def fall(t, T):
    """one leg after the other gives way with a lurch; then the shell drops free onto one edge, bounces and rocks until it lies still. Neck, jaw and tail whip down after it, and the eyes close"""
    down = dict(x=.0, y=.02, z=-.240, pitch=-6, roll=3, n1=58, n2=61, h=2, ns=-5, ht=13, hs=6, out=.12, jaw=10, tail=-20, tails=14); lies = lambda **more: P(R0, **{**down, **more})
    body = [(0, R0), (.08, P(R0, y=.06, z=-.055, pitch=3, n1=0, n2=-16, h=-18, out=-.14, jaw=26, lid=.4)), (.21, P(R0, x=-.05, y=.04, z=-.13, pitch=-9, roll=9, yaw=-3, n1=8, n2=-4, h=-4, ns=8, out=-.12, jaw=18), 1.6), (.29, P(R0, x=-.045, y=.03, z=-.115, pitch=-7.5, roll=7, yaw=-3, n1=6, n2=-6, h=-8, ns=6, out=-.10, jaw=16)), (.40, P(R0, x=.02, y=.00, z=-.165, pitch=-13, roll=-4, yaw=0, n1=14, n2=2, h=2, ns=-6, out=-.06, jaw=18), 1.6), (.46, P(R0, x=.02, y=.00, z=-.155, pitch=-12, roll=-3, n1=12, n2=0, h=-2, ns=-5, out=-.04, jaw=15)),
            (.55, P(R0, x=.02, y=.02, z=-.115, pitch=-4, roll=-6, n1=6, n2=-4, h=-6, out=.0, jaw=17, tail=10)), (.68, P(R0, x=.03, y=.02, z=-.205, pitch=-3, roll=-8, n1=6, n2=-10, h=-16, out=.04, jaw=26, tail=26), 1.8), (.76, lies(z=-.205, pitch=-2, roll=2, n1=36, n2=30, h=0, ns=0, ht=0, hs=0, jaw=32, tail=6)), (.84, lies(z=-.222, pitch=-4, roll=9, n1=59, n2=64, h=4, ht=4, hs=2, jaw=5), 1.7), (.92, lies(z=-.232, pitch=-6.5, roll=3, n1=50, n2=52, h=-3, ht=7, hs=3, jaw=17, tail=-10)),
            (1.00, lies(z=-.232, pitch=-6.5, roll=-1.5, n1=57, n2=61, jaw=8)), (1.15, lies(z=-.238, roll=6, lid=.5)), (1.30, lies(roll=1.8, lid=1)), (1.43, lies(roll=3.4, lid=1)), (T, lies(lid=1))]
    fr, fl, hr, hl = (-.10, .12, 0, 0, -10), (.13, .04, 0, 0, -12), (-.10, .10, 0, 0, -10), (.12, .02, 0, 0, -10)
    feet = [(0, P()), (.10, P()), (.21, P(fr=fr), 1.4), (.30, P(fr=fr)), (.40, P(fr=fr, fl=fl), 1.4), (.47, P(fr=fr, fl=fl)), (.55, P(fr=fr, fl=fl, hr=hr, laid=.16), 1.4), (.66, P(fr=fr, fl=fl, hr=hr, hl=hl, laid=.55), 1), (.78, P(laid=1.0, fr=fr, fl=fl, hr=hr, hl=hl)), (T, P(laid=1.0, fr=fr, fl=fl, hr=hr, hl=hl))]
    return P.late(t, T, body, {"tail tails": .06, "n2 h": .015}) + flow(t, *feet)


def idle(t, T):
    a = math.tau * t / T; look = float(flow(t / T, (0, 0), (.14, 0), (.32, 1), (.58, 1), (.80, 0), (1, 0), loop=True)); chew = float(flow(t / T, (0, 0), (.36, 0), (.40, 1), (.44, .2), (.48, .9), (.53, 0), (1, 0))); blink = float(flow(t / T, (0, 0), (.20, 0), (.225, 1), (.25, 1), (.30, 0), (.86, 0), (.885, 1), (.93, 0), (1, 0)))
    return P(z=-.012 + .007 * math.cos(2 * a), x=.014 * math.sin(a), roll=1.2 * math.sin(a), pitch=.5 * math.cos(2 * a - .4), n1=3 + 1.6 * math.cos(2 * a - .8) - 4 * look, n2=3 + 1.6 * math.cos(2 * a - 1.2) - 5 * look, h=8 + 2 * math.cos(2 * a - 1.7) - 6 * look, ns=20 * look - 4 * math.sin(a), ht=5 * look, out=.02 * math.cos(2 * a - 1) + .05 * look, jaw=9 * chew, lid=blink, tail=-3 + 2 * math.cos(a), tails=12 * math.sin(a - .7))


def roar(t, T):
    """heaves its front up, stretches the neck and roars, then drops on its feet"""
    body = [(0, R0), (.26, P(R0, y=.05, z=-.12, pitch=-5, n1=22, n2=18, h=26, out=-.28, tail=6)), (.60, P(R0, y=.04, z=-.020, pitch=10.5, n1=-26, n2=-30, h=-32, out=.22, jaw=40, tail=24)), (1.02, P(R0, y=.03, z=-.022, pitch=11, n1=-24, n2=-28, h=-32, out=.24, jaw=40, tail=24)), (1.22, P(R0, y=-.08, z=-.12, pitch=-7, n1=10, n2=14, h=20, out=.04, jaw=12, tail=-8), 1.8), (1.34, P(R0, y=-.08, z=-.05, pitch=-2, n1=6, n2=8, h=12, out=-.04, jaw=5, tail=6)), (1.50, P(R0, y=-.05, z=-.06, pitch=-3, n1=6, n2=6, h=10)), (T, R0)]
    feet = [(0, P()), (.30, P()), (.58, P(fl=(.01, -.06, .24, 26, 0), fr=(0, 0, 0, 13, 0))), (.80, P(fl=(.02, -.14, .30, 10, 0), fr=(0, 0, 0, 13, 0))), (1.04, P(fl=(.02, -.10, .28, 16, 0), fr=(0, 0, 0, 15, 0))), (1.21, P(fl=(.03, -.12, 0, 0, 0), fr=(0, 0, 0, 0, 0)), 2), (1.48, P(fl=(.03, -.12, 0, 0, 0))), (1.58, P(fl=(.01, -.06, .05, 12, 0))), (1.68, P()), (T, P())]
    cry = float(flow(t, (.50, 0), (.64, 1), (.98, .8), (1.12, 0))); return P.late(t, T, body, LAGS) + flow(t, *feet) + cry * P(ns=5 * math.sin(t * 19), ht=3 * math.sin(t * 19 - .9), h=2.0 * math.sin(t * 68), jaw=2.5 * math.sin(t * 60), roll=.8 * math.sin(t * 80))


CLIPS = {n: (T, n in ("ready", "walk", "run", "charge", "guard", "stagger", "idle"), (lambda f: lambda p, t, T: pose(p, f(t, T)))(f)) for n, (T, f) in {
    "idle": (4.0, idle), "ready": (50 / 30, ready), "strike": (1.0, strike), "strike_b": (1.0, strike_b), "heavy": (1.6, heavy), "cast": (1.6, cast), "charge": (1.2, charge), "guard": (50 / 30, guard), "hit": (17 / 30, hit), "stagger": (1.7, stagger), "fall": (1.6, fall), "walk": (32 / 30, walk), "run": (20 / 30, run), "roar": (1.8, roar)}.items()}
CLIPS = alive(BONES, CLIPS, [Strand(("tail1", "tail2", "tail3"), (3.4, 2.6), .5, .4, 0, floor=.145, limp={"fall": (.28, .48, .135)}), Strand(("fern_a",), (2.8, 2.8), .16, .12, .5, most=24), Strand(("fern_b",), (2.4, 2.4), .16, .12, .5, most=24), Strand(("pine1", "pine2"), (4.5, 3.6), .22, .05, .2, most=9)], SPEED)
