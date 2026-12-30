"""Water serpent: a river snake with a dragon's head. The head is the generated one; body, crest, tail fin and tongue are built here.
A pose is a line for the body to lie on: coiled on the ground and raised in front, or stretched out in waves. The bones are laid along it from
the head to the tip of the tail, so the body follows its own track: what rises comes out of the coil."""
import math
from .chains import Shape, Texels, adder, along, curve, graph, ink, mix, noise, np, sharer, step, unit, unwrap
from .motion import keys, snap, turn, wave

HEIGHT = 1.55  # of the generated creature
FACES = 7000
LINK, NECKS, COILS = .18, 9, 30  # metres of a bone; bones in the part that is raised, and in the part on the ground
UP, LONG = LINK * NECKS, LINK * (NECKS + COILS)

# ---- as it is built: the neck comes down from the head, bends and lies straight behind it ----
DOWN, BEND, FLAT = .20, .34, .17  # straight down, radius of the bend, height of the line above the ground
TOP = np.array([0, -(UP - DOWN - BEND * math.pi / 2) - BEND, FLAT + BEND + DOWN])  # where the head turns on the neck
STUMP, FACING = np.array([-.205, -.575, 1.06]), math.radians(-18.5)  # that place on the generated creature, and what turns its face ahead
_R = np.array([[math.cos(FACING), -math.sin(FACING), 0], [math.sin(FACING), math.cos(FACING), 0], [0, 0, 1]])
moved = lambda p: (np.asarray(p, float) - STUMP) @ _R.T + TOP
raw = lambda p: (np.asarray(p, float) - TOP) @ _R + STUMP


def built(s):
    """the line at s metres from the head: place, way to the tail, way to the back"""
    s = np.asarray(s, float); q = np.clip((s - DOWN) / BEND, 0, math.pi / 2); o = np.zeros_like(s); far = np.maximum(s - DOWN - BEND * math.pi / 2, 0)
    return TOP + np.stack([o, BEND * (1 - np.cos(q)) + far, -np.minimum(s, DOWN) - BEND * np.sin(q)], -1), np.stack([o, np.sin(q), -np.cos(q)], -1), np.stack([o, np.cos(q), np.sin(q)], -1)


_FORM = np.array([(-.10, .110, .135, .120), (0, .122, .150, .138), (.14, .128, .130, .126), (.42, .150, .108, .112), (.72, .140, .114, .114), (1.10, .134, .128, .122), (1.70, .156, .154, .140), (2.5, .184, .178, .154), (4.1, .180, .172, .150), (5.1, .150, .146, .126), (5.9, .106, .104, .088), (6.5, .064, .066, .052), (6.85, .036, .040, .031), (LONG, .010, .012, .009)])
form = lambda s: np.stack([np.interp(s, _FORM[:, 0], _FORM[:, k]) for k in (1, 2, 3)], -1)  # half its width, height of the back, depth of the belly
SIDES = 20


def hull(s, a):
    """distance of the skin from the line; a: turns round from the back to its left"""
    w, u, d = np.moveaxis(form(s), -1, 0); c, q = np.cos(a), np.sin(a); n = np.where(c > 0, 2.1, 2.7); return (abs(q / w) ** n + abs(c / np.where(c > 0, u, d)) ** n) ** (-1 / n)


# ---- skeleton ----
_J = built(np.arange(NECKS + COILS + 1) * LINK)[0]
NECK, COIL = [f"neck{i}" for i in range(1, NECKS + 1)], [f"coil{i}" for i in range(1, COILS + 1)]
ASIDE = np.array([0, 0, -.45])  # the tongue is built below the head, where the cut that opens the mouth does not meet it
TONGUE = [moved((-.045, -1.03, 1.090)) + ASIDE - (0, .11 * i, 0) for i in range(4)]
BONES = [("root", None, (0, 0, 0), (0, 0, .2))] + [(n, (["root"] + NECK)[i], tuple(_J[NECKS - i]), tuple(_J[NECKS - i - 1])) for i, n in enumerate(NECK)] + [("head", NECK[-1], tuple(TOP), tuple(TOP + (0, -.34, .14)))]
BONES += [("jaw", "head", tuple(moved((-.150, -.78, 1.105))), tuple(moved((-.03, -1.10, 1.06))))] + [(f"frill_{k}", "head", tuple(TOP + (x * .07, .0, .17)), tuple(TOP + (x * .20, .28, .24))) for k, x in (("l", 1), ("r", -1))]
BONES += [(f"tongue{i + 1}", ("head", "tongue1", "tongue2")[i], tuple(TONGUE[i]), tuple(TONGUE[i + 1])) for i in range(3)] + [(n, (["root"] + COIL)[i], tuple(_J[NECKS + i]), tuple(_J[NECKS + i + 1])) for i, n in enumerate(COIL)]
CHAIN = ["head"] + NECK[::-1] + COIL; _MID = (np.arange(len(CHAIN)) - .5) * LINK


def shares(s):
    """a place on the body follows the two bones whose middles it lies between"""
    x = float(np.clip((s - _MID[0]) / LINK, 0, len(CHAIN) - 1)); i = min(int(x), len(CHAIN) - 2); return {n: w for n, w in ((CHAIN[i], 1 - x + i), (CHAIN[i + 1], x - i)) if w > .004}


# ---- shapes ----
SKIN, FIN = .02, .10  # marks that tell the painter what it has before it


def body():
    s = Shape(SKIN); at = np.concatenate([np.arange(-.08, .9, .032), np.arange(.9, 6.2, .046), np.arange(6.2, LONG, .06), [LONG]]); a = np.arange(SIDES) * math.tau / SIDES; rows = []
    for q in at:
        O, T, U = built(q); r = hull(np.full(SIDES, q), a); w = shares(q); rows.append([s.point(O + (U * math.cos(b) + np.array([1.0, 0, 0]) * math.sin(b)) * k, (q / 10, .5 + .5 * math.cos(b), .5 + .5 * math.sin(b), 0), w) for b, k in zip(a, r)])
    ends = [[s.point(np.mean([s.v[i] for i in r], 0), (q / 10, .5, .5, 0), shares(q))] for r, q in ((rows[0], at[0]), (rows[-1], LONG))]; s.skin([ends[0], *rows, ends[1]]); return s


def crest():
    """blades along the back, bent to the tail, no two alike"""
    s = Shape(FIN); at, i = .10, 0
    while at < 6.0:
        h = float(np.interp(at, (0, .3, .9, 1.8, 3.6, 5.3, 6.0), (.120, .135, .110, .080, .075, .060, .035))) * (1, .72, .9, .64)[i % 4]; O, T, U = built(at); r = form(at)[1]; w = shares(at)
        s.tube(curve([O + U * (r - .035) - T * .03, O + U * (r + h * .45) + T * h * .25, O + U * (r + h) + T * h * 1.05], 5), lambda t: h * .46 * (1 - t) ** .8 + .002, lambda t, a: (t, .5 + .5 * math.cos(a), 0, 0), lambda t: w, sides=6, flat=.26, up=T, close=True); at += .05 + h * .75; i += 1
    return s


def tail_fin():
    """a leaf that stands upright on the end of the tail"""
    s = Shape(FIN); a, b = LONG - .85, LONG + .16; O, T, U = built(LONG)
    s.tube([built(q)[0] if q < LONG else O + T * (q - LONG) for q in np.linspace(a, b, 15)], lambda t: .150 * math.sin(math.pi * t ** .72) ** .8 + .003, lambda t, q: (t, .5 + .5 * math.cos(q), 1, 0), lambda t: shares(min(a + (b - a) * t, LONG)), sides=12, flat=.10, up=U, close=True); return s


def tongue():
    s = Shape(); red, dark = ink("#c8283a"), ink("#6e1020"); end = TONGUE[0] - (0, .33, 0); at = lambda y: {TONGUE_BONES[min(int(y / .11), 2)]: 1.0}
    s.tube([TONGUE[0] - (0, y, 0) for y in np.linspace(-.02, .22, 8)], lambda t: .019, lambda t, a: mix(dark, red, t), lambda t: at(.22 * t), sides=6, flat=.45, up=(1, 0, 0), tip=False, close=True)
    for x in (-1, 1): s.tube(curve([TONGUE[0] - (0, .205, 0), TONGUE[0] - (-x * .022, .26, 0), end + (x * .058, 0, .012)], 6), lambda t: .013 * (1 - t) ** .6 + .002, lambda t, a: red, lambda t: {"tongue3": 1.0}, sides=5, flat=.6, up=(1, 0, 0), close=True)
    return s


TONGUE_BONES = ("tongue1", "tongue2", "tongue3"); SHAPES = body(), crest(), tail_fin(), tongue()


# ---- the generated head ----
def DROP(c, n):
    """all but the head"""
    return (c[:, 2] < 1.045) & (c[:, 1] > -.84) | (c[:, 2] < 1.0) | (c[:, 1] > .1)


def around(p):
    """how far below the joint, and how many turns round the neck a place of the head is, and how far out"""
    d = p - TOP; return -d[:, 2], np.arctan2(d[:, 0], d[:, 1]), np.hypot(d[:, 0], d[:, 1])


def ADD(bm, paint):
    """brings the head to its place, lays the stump of its neck down on the new one until it ends under that, and adds the rest"""
    P = moved([v.co for v in bm.verts]); s, a, r = around(P); d = P - TOP; k = step(s, -.13, .0) * (1 - step(-d[:, 1], .17, .27)); h = hull(np.maximum(s, 0), a); to = r + (h + .010 - .032 * step(s, -.06, .012) - r) * k
    P[:, :2] = TOP[:2] + d[:, :2] * (to / np.maximum(r, 1e-6))[:, None]
    for v, q in zip(bm.verts, P): v.co = q
    adder(*SHAPES)(bm, paint)


def skull(co, W, B, faces, place):
    """the stump goes with the neck, the jaw keeps what the cut gave it, the long scales behind the cheeks spread"""
    jaw = W[:, B.index("jaw")] * (1 - step(raw(co)[:, 2], 1.125, 1.16)); s, a, r = around(co); d = co - TOP; x = np.clip((s - _MID[0]) / LINK, 0, 1) * (1 - step(-d[:, 1], .14, .24)); back = step(d[:, 1], .02, .22) * step(-s, .06, .14); W = np.zeros_like(W)
    W[:, B.index(NECK[-1])] = x; W[:, B.index("frill_l")], W[:, B.index("frill_r")] = (back * (1 - x) * step(k * d[:, 0], -.03, .06) for k in (1, -1)); W[:, B.index("jaw")] = jaw * (1 - x); W[:, B.index("head")] = np.maximum(1 - W.sum(1), 0); return W


WEIGHTS = sharer(*SHAPES, body=skull)
MOUTH = dict(at=tuple(moved((-.10, -1.0, 1.098))), hinge=tuple(moved((-.145, -.80, 1.10))), forward=(0, -1, 0), chin=.075, half=.17, tooth=.030, fade=.07)
GLOW = [dict(at=tuple(moved(e)), radius=.14, colour=(.35, .92, .92), near=.42) for e in ((-.22, -.80, 1.17 + .08), (-.02, -.76, 1.17 + .08))]


def UNWRAP(ob):
    """head, crest and fins as unwrap() lays them out; the body as lengths of hide, back and belly, on which the scales lie straight"""
    import bpy
    unwrap(lambda c: np.where((c[:, 1] < TOP[1] + .3) & (c[:, 2] > TOP[2] - .03), 1.35, 1.0))(ob); me = ob.data; n = len(me.loops); me.calc_loop_triangles(); read = lambda items, key, k, t: (items.foreach_get(key, x := np.empty(len(items) * k, t)), x.reshape(-1, k))[1]
    own, uv, at = read(me.color_attributes["paint"].data, "color", 4, np.float32).astype(float), read(me.uv_layers.active.data, "uv", 2, np.float32).astype(float), read(me.loops, "vertex_index", 1, np.int32)[:, 0]; X = read(me.vertices, "co", 3, np.float32).astype(float)[at]; T = np.array([t.loops[:] for t in me.loop_triangles]); hide = abs(own[:, 3] - SKIN) < .01
    def area(Q): a, b = Q[T[:, 1]] - Q[T[:, 0]], Q[T[:, 2]] - Q[T[:, 0]]; return abs(a[:, 0] * b[:, 1] - a[:, 1] * b[:, 0]) / 2 if Q.shape[1] == 2 else np.linalg.norm(np.cross(a, b), axis=1) / 2
    head = ~hide[T[:, 0]] & (X[T[:, 0], 2] > TOP[2]); k = math.sqrt(area(uv)[head].sum() / area(X)[head].sum()) / 1.35; s, a = own[:, 0] * 10, np.arctan2(own[:, 2] * 2 - 1, own[:, 1] * 2 - 1)
    for f in me.polygons:
        i = np.arange(f.loop_start, f.loop_start + f.loop_total)
        if not hide[i[0]]: continue
        w = np.angle(np.exp(1j * a[i]).mean()); q = w + np.angle(np.exp(1j * (a[i] - w))); under = abs(w) > math.pi / 2; q = q - math.pi * np.sign(w) if under else q; piece = int(s[i].mean() / LONG * 9 - 1e-6) + 9 * under; uv[i] = np.stack([s[i] - LONG / 9 * (piece % 9), q * form(s[i]).mean(1)], 1) * k * (.8 if under else 1.0) + (piece * 3.0 + 3, 3)
    me.uv_layers.active.data.foreach_set("uv", uv.astype(np.float32).ravel()); me.update(); bpy.ops.object.mode_set(mode="EDIT"); bpy.ops.mesh.select_all(action="SELECT"); bpy.ops.uv.select_all(action="SELECT"); bpy.ops.uv.pack_islands(rotate=True, margin_method="FRACTION", margin=.004, shape_method="CONCAVE"); bpy.ops.object.mode_set(mode="OBJECT")
    uv = read(me.uv_layers.active.data, "uv", 2, np.float32).astype(float); used, of = area(uv), area(X); h = hide[T[:, 0]]; print("PREP texture used %.0f %%, body %.1f mm a texel, head %.1f" % (used.sum() * 100, *(1000 * math.sqrt(of[m].sum() / used[m].sum()) / 1024 for m in (h, head))))


# ---- paint: colours as they are seen, 0 to 1 ----
RIVER = np.array([(.022, .078, .110), (.045, .190, .240), (.085, .345, .395), (.200, .570, .580), (.540, .850, .780)])  # from the shadows of its scales to their wet edges
BELLY = np.array([(.170, .220, .190), (.520, .580, .470), (.800, .840, .690), (.930, .945, .840)])
HORN = np.array([(.16, .12, .10), (.46, .38, .29), (.72, .65, .50), (.90, .85, .70)]); COLS = 15; _S = np.linspace(-.2, LONG, 1500); _W = form(_S); ROWS = np.append(0, np.cumsum(np.diff(_S) / (.80 * math.tau * _W.mean(1)[1:] / COLS)))
ramp = lambda k, table: np.stack([np.interp(np.clip(k, 0, 1) * (len(table) - 1), np.arange(len(table)), table[:, c]) for c in range(3)], -1)


def hide(p, s, a):
    """lapped scales with wet edges over dark saddles on the back, broad pale plates under the belly"""
    v, x = np.interp(s, _S, ROWS), a / math.tau * COLS; row = np.floor(v); low = 180 - abs(np.degrees(a)); wide, fine = noise(p * 6.0, 3), noise(p * (45, 45, 45), 5)

    def edge(k): u = x - .5 * (k % 2); j = np.round(u); return k + 1 + .62 * np.sqrt(np.maximum(1 - (2 * (u - j)) ** 2 * .96, 0)), j
    e0, j0 = edge(row - 1); e1, j1 = edge(row); top = v < e0; tip, under = np.where(top, e0 - v, e1 - v), np.where(top, 9.0, v - e0); j, n = np.where(top, j0, j1), np.where(top, row - 1, row); luck = np.modf(np.abs(np.sin(j % COLS * 127.1 + n * 311.7) * 43758.5))[0]
    saddle = step(np.cos(math.tau * s / .62 + 1.6 * np.cos(a * 2)), -.05, .45) * step(low, 62, 100); height = .30 + .30 * step(low, 50, 170) * (1 - saddle) + .16 * (luck - .5) + .10 * wide + .05 * fine
    c = ramp(height + .16 * (1 - saddle) * np.clip(tip, 0, .8) - .20 * saddle, RIVER); c = c * (1 - .62 * np.exp(-(under / .22) ** 2))[:, None]; rim = np.exp(-(tip / .17) ** 2) * (.70 + .3 * wide) * (.40 + .60 * step(low, 40, 120)); c = c + (RIVER[4] - c) * np.clip(rim, 0, .85)[:, None]
    gold = np.exp(-((np.cos(math.tau * s / .62 + 1.6 * np.cos(a * 2)) + .12) / .14) ** 2) * step(low, 62, 100); c = c + (np.array([.78, .80, .50]) - c) * (.42 * gold * step(tip, .05, .3))[:, None]
    q = s / .085; u = q - np.floor(q); plate = ramp(.40 + .42 * step(u, .0, .55) - .10 * step(low, 10, 52) + .08 * wide + .05 * fine, BELLY); plate = plate * (1 - .60 * np.exp(-((1 - u) / .10) ** 2))[:, None]; k = 1 - step(low, 40, 50); return mix(c, plate, k[:, None])


def PAINT(skin, me):
    T = Texels(me, len(skin)); on = T.on; own, p = T.own[on].astype(float), T.at[on].astype(float); mark = own[:, 3]; rgb, g = skin[..., :3].astype(float).copy(), (1 - skin[..., 3]) / .9; c, glow = rgb[on], g[on]; is_ = lambda m: abs(mark - m) < .02
    k = mark < .005; o = c[k]; light = o @ (.25, .50, .25); warm = o[:, 0] - o[:, 2]; at = raw(p[k]); horn = at[:, 2] > 1.385; pale = step(warm, -.10, .02) * (at[:, 2] < 1.2); new = ramp(1.30 * light ** .90, RIVER); new = mix(new, ramp(.10 + 1.05 * light, BELLY), pale[:, None]); bone = step(warm, .03, .10) * horn; new = mix(new, ramp(.15 + 2.6 * light, HORN), bone[:, None])
    s, a, r = around(p[k]); stump = step(s, -.10, -.03) * (1 - step(TOP[1] - p[k][:, 1], .15, .22)); new = mix(new, hide(p[k], s, a), stump[:, None]); c[k] = mix(new, o, np.clip(glow[k] * 1.4, 0, 1)[:, None])
    k = is_(SKIN); c[k] = hide(p[k], own[k][:, 0] * 10, np.arctan2(own[k][:, 2] * 2 - 1, own[k][:, 1] * 2 - 1))
    k = is_(FIN); u, w, leaf = own[k][:, 0], own[k][:, 1], own[k][:, 2]; ray = .5 + .5 * np.sin(np.where(leaf > .5, u * 74 + 5 * abs(w - .5), w * 11)); c[k] = ramp(.22 + .50 * np.where(leaf > .5, 2 * abs(w - .5), u) + .16 * ray + .08 * noise(p[k] * 40, 9), RIVER)
    k = mark > .5; q = np.clip(own[k][:, :3], 0, 1); c[k] = np.where(q < .0031308, q * 12.92, 1.055 * np.maximum(q, 1e-9) ** (1 / 2.4) - .055); glow[~(mark < .005)] = 0
    rgb[on], g[on] = np.clip(c, 0, 1), glow; rgb, g = T.bleed(rgb, g); return np.dstack([rgb, 1 - .9 * g]).astype(np.float32)


# ---- the line a pose lies on ----
# a pose is a row of numbers, so poses can be mixed:
# rise  how steeply the raised part climbs at seven places from the ground to the head: 0 ahead, 90 up, over 90 leaning back; lean: how far each goes to its left
# nod, face, tip   the head against the world; jaw: degrees open; out: the tongue, 0 to 1; frill: degrees spread
# feed  metres that have come out of the coil; at: the coil's middle; slump: how flat it lies; roll: degrees the raised part turns its belly out
def pose(rise, lean=0, nod=0, face=0, tip=0, jaw=0, out=0, frill=0, feed=0, at=(0, 0, 0), slump=0, roll=0): return np.array([*rise, *(np.zeros(7) + lean), nod, face, tip, jaw, out, frill, feed, *at, slump, roll], float)


_t = np.linspace(-.6, 6.2, 1400); _rho = np.interp(_t, (-.6, 0, .9, 1.8, 2.8, 3.8, 5.2, 6.2), (.30, .32, .34, .45, .60, .68, .75, .84)); _th = math.pi - np.cumsum(np.gradient(_t) / _rho); _th += math.pi - np.interp(0, _t, _th)
_XY = np.stack([_rho * np.cos(_th), _rho * np.sin(_th)], 1); _B = np.append(0, np.cumsum(np.linalg.norm(np.diff(_XY, axis=0), axis=1))); _B -= np.interp(0, _t, _B)


def nest(b, t=0.0, T=1.0, wag=.05, slump=0.0):
    """the coil: places b metres behind the point where the neck leaves it. The inner turn lies half on the outer one; the tip of the tail plays"""
    P = np.stack([np.interp(b, _B, _XY[:, k]) for k in (0, 1)], 1); out = P / np.linalg.norm(P, axis=1)[:, None]; P = P + out * (wag * np.sin(math.tau * (t / T - b * .8)) * step(b, 3.9, 5.2))[:, None] + out * (.07 * slump * (1 - step(b, 0, 3)))[:, None]
    return np.column_stack([P, .17 * (1 - .8 * slump) * (1 - step(b, .1, 2.2))])


def swim(t, T, length, wide, start=-.10):
    """the ground behind it when it travels: waves that stand still on the ground while it moves on by their length in T"""
    y = np.linspace(-.5, 8, 1200); x = wide * step(y, -.7, 1.6) * np.sin(math.tau * (y / length - t / T)); d = np.append(0, np.cumsum(np.hypot(np.diff(x), np.diff(y)))); d -= np.interp(start, y, d)
    return lambda b: np.column_stack([np.interp(b, d, x), np.interp(b, d, y), 0 * b])


def smooth(v, r):
    """through seven numbers without corners"""
    x = np.asarray(r) * (len(v) - 1); i = np.clip(x.astype(int), 0, len(v) - 2); f = x - i; m = np.gradient(v); return v[i] * (1 + 2 * f) * (1 - f) ** 2 + m[i] * f * (1 - f) ** 2 + v[i + 1] * f * f * (3 - 2 * f) + m[i + 1] * f * f * (f - 1)


def lay(p, v, ground):
    """lays the bones along the line of the pose v over the ground"""
    rise, lean = v[:7], v[7:14]; nod, face, tip, jaw, out, frill, feed, *at = v[14:24]; slump, roll = v[24:]; at = np.array(at); L = UP + feed; r = np.linspace(0, 1, 73); a, x = np.radians(smooth(rise, r)), smooth(lean, r); d = np.stack([x, -np.cos(a), np.sin(a)], 1); u = np.stack([0 * a, np.sin(a), np.cos(a)], 1)
    b = np.arange(0, LONG - L + .3, .03); G = ground(b); g = form(b + L)[:, 2]; G[:, 2] += g; first = (G[0] - G[1]) / np.linalg.norm(G[0] - G[1]); k = 1 - step(r, 0, .22); d = d / np.linalg.norm(d, axis=1)[:, None]; d = d * (1 - k)[:, None] + first * k[:, None]; d /= np.linalg.norm(d, axis=1)[:, None]
    P = G[0] + np.vstack([np.zeros(3), np.cumsum((d[1:] + d[:-1]) / 2, 0) * L / 72]); P[:, 2] = np.maximum(P[:, 2], form(L * (1 - r))[:, 2] * .92)
    c, q = (f(np.radians(roll) * step(r, 0, .7)) for f in (np.cos, np.sin)); u = u - d * (u * d).sum(1)[:, None]; u /= np.linalg.norm(u, axis=1)[:, None]; u = u * c[:, None] + np.cross(d, u) * q[:, None]
    line, back, s = np.vstack([P[::-1], G[1:]]) + at, np.vstack([u[::-1], np.tile((0, 0, 1.0), (len(b) - 1, 1))]), np.concatenate([L * (1 - r[::-1]), L + b[1:]])
    J, M = (np.stack([np.interp(q, s, X[:, i]) for i in range(3)], 1) for q, X in ((np.arange(NECKS + COILS + 1) * LINK, line), ((np.arange(NECKS + COILS) + .5) * LINK, back)))
    base = J[NECKS] - _J[NECKS]; p.slide("neck1", *base); p.slide("coil1", *base); last = np.eye(3)
    for i in range(NECKS - 1, -1, -1): now = _frame(J[i] - J[i + 1], M[i]) @ _REST[i][0]; p.local[CHAIN[i + 1]] = last.T @ now; last = now
    p.local["head"] = last.T @ turn(nod, tip, face); last = np.eye(3)
    for i in range(NECKS, NECKS + COILS): now = _frame(J[i + 1] - J[i], M[i]) @ _REST[i][1]; p.local[CHAIN[i + 1]] = last.T @ now; last = now
    p.turn("jaw", jaw); p.turn("frill_l", 0, -.4 * frill, frill); p.turn("frill_r", 0, .4 * frill, -frill); p.turn("tongue1", .55 * jaw); p.slide("tongue1", *(np.array([0, .27 * (1 - out), 0]) - ASIDE))


def _frame(d, u): d = unit(d); u = unit(u - d * (u @ d)); return np.stack([d, u, np.cross(d, u)], 1)


_REST = [(_frame(_J[i] - _J[i + 1], built((i + .5) * LINK)[2]).T, _frame(_J[i + 1] - _J[i], built((i + .5) * LINK)[2]).T) for i in range(NECKS + COILS)]


# ---- moves ----
def flick(t, *at):
    """the tongue: out, up and down twice, and in again, at these seconds"""
    return sum(float(np.interp(t - a, (0, .10, .34, .44), (0, 1, 1, 0))) for a in at), sum(22 * math.sin((t - a) * 34) * (0 < t - a < .44) for a in at)


def coiled(p, v, t, T, sway=1.0, breath=1.0, tongue=(), wag=.05):
    """a pose over the coil, alive: it breathes, its S sways, and the head stays where it looks"""
    v = v.copy(); r = np.linspace(0, 1, 7); v[:7] += breath * 3.0 * math.sin(math.tau * t / T) * np.array([0, .4, 1, .6, -.6, -1, -.4]); v[7:14] += sway * np.array([.05 * math.sin(math.tau * (t / T - .22 * q)) * math.sin(math.pi * q) ** .5 * (1 if q < .6 else -1) for q in r]); v[15] += sway * 3 * math.sin(math.tau * (t / T - .3)); v[16] += sway * 2 * math.sin(math.tau * (t / T - .1)); out, beat = flick(t, *tongue); v[18] = max(v[18], out)
    lay(p, v, lambda b: nest(b, t, T, wag, v[24])); p.turn("tongue2", beat); p.turn("tongue3", beat * 1.2)


IDLE = pose((8, 58, 118, 150, 112, 34, 46), (0, .26, .10, -.05, .16, .10, 0), nod=6, frill=0)
READY = pose((8, 50, 116, 158, 122, 28, 30), (0, .26, .10, -.05, .16, .12, 0), nod=10, jaw=4, frill=5)
DRAWN = pose((8, 62, 138, 172, 128, 20, 14), (0, .24, .08, -.08, .12, .10, 0), nod=16, jaw=12, frill=12)
BITE = pose((14, 52, 52, 30, 6, -20, 10), (0, .10, .10, .06, .04, 0, 0), nod=8, jaw=34, feed=1.36, frill=-3, at=(0, -.10, 0))
SHUT = pose((14, 48, 46, 26, 2, -24, 8), (0, .10, .10, .06, .04, 0, 0), nod=16, jaw=3, feed=1.44, frill=-3, at=(0, -.12, 0))


def bite(p, t, T, wind=.24, hit=.40, drawn=DRAWN, open_=BITE, shut=SHUT, hold=.10, sway=.3):
    """draws the S together, throws it forward out of the coil, and takes it back slowly"""
    v = keys(t, (0, READY), (wind, drawn)) if t < wind else snap(t, (wind, drawn), (hit - .015, open_), (hit + .035, shut)) if t < hit + .035 else keys(t, (hit + .035, shut), (hit + .035 + hold, shut + pose(np.zeros(7), nod=5, feed=.02)), (T, READY)); coiled(p, v, t, T, sway * step(abs(t - hit), .05, .3), .2)


side = lambda v, k, turn_=0.0, tip=0.0: v + pose(np.zeros(7), np.array([0, .6, 1, 1, .8, .5, .2]) * k, face=turn_, tip=tip)
TOWER = pose((14, 66, 104, 122, 100, 58, 50), (0, .24, .08, 0, .08, .06, 0), nod=-12, jaw=20, frill=15, feed=.46)
LOW = pose((14, 56, 40, 4, -26, -28, 12), (0, .10, .10, .06, .04, 0, 0), nod=26, jaw=36, feed=1.40, frill=-4, at=(0, -.12, 0))
HIDE = pose((8, 34, 74, 128, 140, 84, 30), (0, .9, 1.5, .1, -1.5, -.9, 0), nod=14, frill=15)
LIMP = pose((8, 60, 104, 92, 24, -36, -38), (0, .26, .12, .04, .06, .10, 0), nod=40, jaw=14, out=.8, slump=.3)
FALLEN = pose((4, 8, -18, -34, -14, 0, 0), (0, .05, .1, .5, 1.6, 3, 2.4), nod=4, face=62, tip=58, jaw=20, out=1, slump=1, roll=70)

CLIPS = {
    "idle": (2.6, 1, lambda p, t, T: coiled(p, IDLE, t, T, 1.0, 1.0, (.30, 1.55))),
    "ready": (1.6, 1, lambda p, t, T: coiled(p, READY, t, T, 1.3, 1.1, (.5,), .09)),
    "strike": (.95, 0, bite),
    "strike_b": (1.0, 0, lambda p, t, T: bite(p, t, T, .25, .40, side(DRAWN, .34, -26, 16), side(BITE, -.10, 14, -34), side(SHUT, -.22, 24, -30))),
    "heavy": (1.45, 0, lambda p, t, T: bite(p, t, T, .52, .70, TOWER, LOW, LOW + pose(np.zeros(7), nod=6, jaw=-30), .16)),
    "cast": (1.5, 0, lambda p, t, T: coiled(p, keys(t, (0, READY), (.45, DRAWN + pose((0, 0, -20, -20, 0, 20, 20), nod=-24, jaw=6, feed=.2, frill=5)), (.68, DRAWN + pose((0, 0, -20, -20, 0, 20, 22), nod=-28, jaw=8, feed=.2, frill=7))) if t < .68 else keys(t, (.68, DRAWN + pose((0, 0, -20, -20, 0, 20, 22), nod=-28, jaw=8, feed=.2, frill=7)), (.80, pose((10, 60, 92, 84, 52, 14, 34), (0, .22, .12, 0, .06, .04, 0), nod=0, jaw=40, out=.6, feed=.24, frill=17)), (1.12, pose((10, 60, 94, 88, 56, 16, 34), (0, .22, .12, 0, .06, .04, 0), nod=2, jaw=38, out=.6, feed=.24, frill=16)), (T, READY)) + pose(np.zeros(7), tip=4 * math.sin(t * 60) * (.8 < t < 1.12)), t, T, .3, .2)),
    "charge": (1.2, 1, lambda p, t, T: coiled(p, DRAWN + pose(np.zeros(7), jaw=8 + 3 * wave(t, T / 3), tip=1.4 * wave(t, T / 12)), t, T, .5, 1.0, (.4,), .12)),
    "guard": (1.6, 1, lambda p, t, T: coiled(p, HIDE, t, T, .5, .7)),
    "hit": (.60, 0, lambda p, t, T: coiled(p, snap(t, (0, READY), (.09, side(pose((8, 70, 142, 176, 150, 96, 74), (0, .26, .10, -.05, .16, .12, 0), nod=-34, jaw=26, frill=-5), -.30, 24, 22)), (.6, READY)) if t < .09 else keys(t, (.09, side(pose((8, 70, 142, 176, 150, 96, 74), (0, .26, .10, -.05, .16, .12, 0), nod=-34, jaw=26, frill=-5), -.30, 24, 22)), (.24, side(pose((8, 60, 128, 170, 140, 40, 20), (0, .26, .10, -.05, .16, .12, 0), nod=22, jaw=8, frill=8), .16, -8, -8)), (T, READY)), t, T, .2, .2)),
    "stagger": (1.7, 1, lambda p, t, T: coiled(p, side(LIMP, .16 * wave(t, T, .25), 16 * wave(t, T, .4), 12 * wave(t, T, .15)) + pose(5 * np.array([0, .4, 1, 1, .4, -.4, -1]) * wave(t, T / 2)), t, T, .3, .4)),
    "fall": (1.5, 0, lambda p, t, T: coiled(p, keys(t, (0, READY), (.26, side(TOWER + pose(np.zeros(7), nod=-20, jaw=16, feed=-.3), .10, 10, 10)), (.52, side(TOWER + pose((0, -4, -10, -14, -22, -40, -40), nod=16, jaw=8, feed=-.2, roll=20), .22, 16, 26)), (.93, FALLEN + pose((0, 0, 0, 0, 0, 0, 0), jaw=8)), (1.03, FALLEN + pose((0, 5, 4, 0, -3, -4, 0), jaw=-6)), (1.18, FALLEN), (T, FALLEN)), t, T, .3 * max(0, 1 - t / .8), .3 * max(0, 1 - t / .8), wag=.05 * max(0, 1 - t / 1.2))),
    "walk": (1.5, 1, lambda p, t, T: lay(p, pose((0, 16, 48, 80, 92, 74, 60), .05 * math.sin(math.tau * t / T), nod=8, face=4 * wave(t, T, .1), feed=-.62, out=flick(t, .7)[0]), swim(t, T, 1.38, .34))),
    "run": (.5, 1, lambda p, t, T: lay(p, pose((0, 12, 34, 56, 58, 40, 40), .05 * math.sin(math.tau * t / T), nod=6, face=4 * wave(t, T, .1), jaw=8, frill=-3, feed=-.72), swim(t, T, 2.2, .40))),
    "creep": (.6, 1, lambda p, t, T: coiled(p, READY + pose((0, -6, -10, -8, 0, 0, 0), feed=.1), t, T, 1.0, .5, wag=.10)),
    "roar": (1.9, 0, lambda p, t, T: coiled(p, keys(t, (0, IDLE), (.42, DRAWN), (.72, TOWER + pose((0, 0, 0, 0, -10, -30, -20), nod=10, jaw=20, out=.8, frill=5, feed=-.36)), (1.45, TOWER + pose((0, 0, 0, 0, -10, -30, -20), nod=12, jaw=18, out=.8, frill=5, feed=-.36)), (T, IDLE)) + pose(np.zeros(7), face=9 * math.sin(t * 14), tip=5 * math.sin(t * 34)) * float(keys(t, (.6, 0), (.8, 1), (1.4, 1), (1.6, 0))), t, T, .3, .3)),
}
