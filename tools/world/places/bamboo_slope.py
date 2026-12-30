"""竹影山路: a muddy old road climbs from the inn through tall bamboo, past a hunter's trap and a falling stream."""
from props_xianling import *

SIZE, CENTRE, MOODS = (48, 30), (0, 0, 0), ("rain",)
LIGHTS = {"rain": (((46, 0, -107), 2.7, (.80, .95, 1.0)), ((.26, .42, .45), .86), 0.55)}  # low light from behind the wood: dark trunks, long shadows, shining mud
ANCHORS = {"spawn": anchor(-17.5, 3.4, 330), "exit": anchor(20.6, 6.6, 20), "guide": anchor(-.6, -8.6, 120), "chest": anchor(-14.6, -13.2, 60), "spring": anchor(2.6, 6.2, 60),
           "event": anchor(-2.6, 3.2, 100), "rest": anchor(15.6, 1.5, 150), "fight1": anchor(-9.0, -3.2, 180, 2.5)}
MOVED = {"spawn": (-16.12, -8.77, 15)}  # on the map, since the painting is done: boulders lie where it was

ROAD = curve([(-31, 14), (-25, 9.6), (-20, 5.2), (-15, 1.0), (-9, -3.2), (-3, -5.8), (3, -5.2), (8, -3.2), (12.5, -1.6), (16.5, 1.8), (20.5, 6.4), (26, 9.6), (32, 11)])
BROOK = curve([(4.2, 15.0, 5.2, 1.5), (4.3, 13.6, 5.1, 1.5), (4.6, 11.9, 1.55, 2.6), (4.9, 9.8, 1.30, 4.8), (5.8, 7.4, 1.18, 3.2), (7.9, 5.4, .95, 1.5), (9.0, 2.6, -.15, 2.3), (8.0, -.4, -.50, 1.5), (7.8, -3.1, -.68, 1.6), (9.3, -6.4, -.85, 2.6), (8.2, -9.2, -2.0, 1.5), (5.4, -12.4, -2.3, 3.0), (5.2, -16, -3.2, 1.7), (2.6, -20, -3.6, 3.2), (2.2, -28, -5.2, 3), (1, -36, -6, 3)])
SIDE = curve([(-9.5, -4.5), (-12, -8.5), (-14.4, -12.4)]); TRAIL = curve([(-3.6, -4.8), (-2.9, -1.6), (-1.6, 1.8), (.6, 4.2), (2.8, 6.0)])  # to the shrine; to trap and pool


def slope(U, V):
    Z = .115 * V + .45 * fbm(U * .11, V * .11, seed=3) + 2.2 * smooth(7, 13, V - .10 * U + 2.2 * vnoise(U * .16, 0, seed=8)) + .20 * np.maximum(V - 12, 0) - .12 * np.maximum(-9 - V, 0)
    return Z + 1.5 * smooth(-19, -25, U) * smooth(-6, 4, V)


LEVEL = lookup(slope)


def terraces(U, V):
    """How much the ground belongs to the paddies right of the stream."""
    return smooth(9.6, 11.2, U + 1.0 * vnoise(V * .3, 0, seed=2) - .15 * np.maximum(-12 - V, 0)) * smooth(-5.0, -7.2, V - .10 * (U - 12) + .7 * vnoise(U * .3, 3, seed=5))


RISE, FIRST = .6, -.62  # from one paddy to the next; the water of paddy 0
YARD = (19.9, -13.2, 5.0, 3.2, -1.62)  # the farmer's platform: middle, half sizes, height


def paddy(U, V):
    """The fall of the paddies in steps: the whole part counts them, the rest tells how far one is into one (0 at its bank, 1 under the next)."""
    return (.16 * (V + 4.9) - .03 * (U - 12) + .30 * vnoise(U * .13, V * .13, seed=21)) / RISE


def yard(U, V):
    """1 on the platform; its front ends sharply behind the wall, its back runs out softly."""
    e = (np.abs(U - YARD[0]) / YARD[2]) ** 4 + (np.abs(V - YARD[1]) / YARD[3]) ** 4; return np.where(V > YARD[1] + 1.4, smooth(1.35, .85, e), smooth(1.0, .82, e))


# open places: middle and radius. Everything farther off, away from road, side path and brook, is undergrowth
CLEAR = ((-9.0, -3.2, 5.6), (-2.6, 3.2, 3.5), (2.8, 6.0, 2.5), (15.0, 1.4, 3.7), (-14.2, -12.6, 2.9), (.8, -3.4, 1.7), (-.4, -8.2, 2.8), (20.2, 6.2, 2.7), (-17.5, 3.4, 2.5), (-19.4, 6.8, 2.5), (-6.4, -10.6, 3.0))


def brush(U, V):
    """Metres into the undergrowth; below 0 where one walks."""
    d = np.minimum(np.minimum(near(ROAD, U, V)[0] - 2.2, near(SIDE, U, V)[0] - 1.3), near(TRAIL, U, V)[0] - 1.2)
    for u, v, r in CLEAR: d = np.minimum(d, np.hypot(U - u, V - v) - r)
    b, w = near(BROOK, U, V); d = np.minimum(d, b - w[..., 1] / 2 - .9) + .7 * vnoise(U * .38, V * .38, seed=51); return np.where((terraces(U, V) > .02) | (np.hypot(U + 19.2, V - 12.6) < 5.6), -1.0, d)


# rain pools on road and clearings: middle, length, width, direction. The ground under each is level
POOLS = ((-14.6, .8, 4.0, 2.2, -38), (-5.2, -5.4, 4.4, 2.2, -18), (1.1, -5.7, 4.0, 2.0, 6), (14.4, -.5, 3.4, 2.0, 36), (18.6, 3.9, 3.4, 1.9, 45), (-18.7, 4.2, 2.8, 1.8, -40), (-10.2, -2.2, 3.4, 2.3, -20), (-11.8, -5.0, 2.0, 1.3, 12), (-4.6, -11.9, 2.4, 1.5, -10))


def pool(U, V, p):
    """How far U, V lie from the middle of a pool; 1 is its edge."""
    a = math.radians(p[4]); x, y = U - p[0], V - p[1]; return np.hypot((x * math.cos(a) + y * math.sin(a)) / p[2] * 2, (y * math.cos(a) - x * math.sin(a)) / p[3] * 2)


def height(U, V, pools=True):
    Z = slope(U, V); d, _ = near(ROAD, U, V)
    for (u, v, r) in ((-9, -3.2, 5.2), (-2.6, 3.4, 2.6), (14.8, 1.4, 3.6), (-14.4, -13.0, 2.6), (-17.5, 3.4, 2.4), (20, 6, 2.6), (3.6, -5.1, 2.0), (12.1, -1.3, 2.4)):  # level places to stand and fight
        k = smooth(r + 2.5, r * .6, np.hypot(U - u, V - v)); Z = mix(Z, LEVEL(u, v) + .03 * (V - v), k)
    w = 1.55 + .3 * vnoise(U * .4, V * .4, seed=6); Z = Z - .16 * smooth(w + .7, w - .5, d) - .07 * smooth(.32, .12, np.abs(d - .62)) + .05 * fbm(U * .9, V * .9, seed=12) * smooth(.6, 2.2, d)
    t, q = terraces(U, V), paddy(U, V); mud = np.floor(q - .032) * RISE + FIRST - .10; crest = q * RISE + FIRST + .24 - 3.0 * np.maximum(np.abs(t - .62) - .10, 0)
    G = carve(Z, U, V, BROOK)
    for u, v, r, z in ((4.1, -4.9, 1.2, -.69), (11.6, -1.5, 1.3, -.31)): G = mix(G, z, smooth(r + 1.5, r * .6, np.hypot(U - u, V - v)))  # built-up ends of the bridge
    for p, z in zip(POOLS, POOL_BED if pools else ()): G = mix(G, z, smooth(1.65, 1.15, pool(U, V, p)))
    Z = mix(G, mud, t); Z = np.where((t > .05) & (t < .98), np.maximum(Z, crest), Z); return mix(Z, YARD[4], yard(U, V))  # a dyke with a footpath closes the paddies towards stream and road


POOL_BED = [float(height(np.array([[p[0]]]), np.array([[p[1]]]), False)[0, 0]) - .04 for p in POOLS]; H = lookup(height)


def colour(U, V, Z, s):
    n, m = fbm(U * .35, V * .35, seed=31), vnoise(U * 1.6, V * 1.6, seed=33); d, _ = near(ROAD, U, V); e, _ = near(SIDE, U, V); b, w = near(BROOK, U, V); deep = smooth(-.5, 2.2, brush(U, V))
    C = mix(mix(np.array((.150, .205, .078)), np.array((.225, .240, .110)), smooth(-.25, .45, n + .3 * m)), mix(np.array((.044, .070, .032)), np.array((.140, .088, .042)), smooth(-.30, .30, .35 * m - n)), deep) * (1 + .10 * m[..., None])
    mud = np.maximum(smooth(2.5, 1.3, d + .55 * n + .3 * m), .85 * smooth(1.3, .5, np.minimum(e, near(TRAIL, U, V)[0]) + .5 * n + .3 * m))
    for u, v, r, k in ((-9.0, -3.2, 4.9, .85), (-6.6, -10.4, 2.6, .7), (14.6, 1.2, 3.2, .6), (-19.4, 6.8, 2.4, .8), (-13.6, -12.6, 2.2, .6)): mud = np.maximum(mud, k * smooth(r, r * .55, np.hypot(U - u, (V - v) * 1.1) + 1.3 * n + .4 * m))
    C = mix(C, np.array((.240, .180, .126)) * (1 + .20 * m[..., None]), mud); C = mix(C, np.array((.125, .088, .060)), mud * smooth(.42, .16, np.abs(d - .62) + .12 * m) * .7)
    for p in POOLS: C = mix(C, np.array((.098, .072, .050)) * (1 + .15 * m[..., None]), .85 * smooth(1.75, 1.10, pool(U, V, p) + .22 * m))
    out = b - w[..., 1] / 2; C = mix(C, np.array((.135, .142, .130)), smooth(1.1, .1, out + .4 * m)); C = mix(C, np.array((.10, .085, .055)), smooth(.75, 1.3, s) * (1 - terraces(U, V)) * .7)
    t = terraces(U, V); field_ = mix(np.array((.080, .056, .034)), np.array((.088, .128, .036)) * (1 + .2 * m[..., None]), smooth(.93, .78, t)); field_ = mix(field_, np.array((.165, .115, .068)), .9 * smooth(.78, .70, t) * smooth(.52, .58, t))
    trod = mix(np.array((.095, .125, .038)), np.array((.170, .118, .070)) * (1 + .2 * m[..., None]), smooth(.75, .35, ((U - 18.6) / 4.2) ** 2 + ((V + 13.9) / 2.3) ** 2 + .5 * n)); return mix(C, mix(field_, trod, yard(U, V)), smooth(.05, .4, t))


def wood(U, V, Z=None, margin=2.6):
    """Where the bamboo stands: away from road, clearings, stream, terraces and out of the way of the view."""
    d, _ = near(ROAD, U, V); b, w = near(BROOK, U, V); ok = (d > margin) & (b > w[..., 1] / 2 + 1.1) & (terraces(U, V) < .02)
    for u, v, r in ((-9, -3, 5.6), (-2.6, 3.4, 3.4), (4, 8, 4.2), (14.8, 1.6, 4.6), (-14.4, -12.8, 3.4), (-19.2, 12.6, 5.6), (20, 6, 3.4), (-17.5, 3.4, 3.6)): ok &= np.hypot(U - u, V - v) > r
    return ok & ~((U > .4) & (U < 8.5) & (V < 8) & (V > -3))


def paddies():
    """Standing water that mirrors the sky, steep earthen banks with grass on them, rice in rows that follow the banks, a farmer's hut on a dry-stone platform."""
    U, V, nu, nv = field(.1, (8, 27.5, -33, -3)); q = paddy(U, V); k = np.floor(q); f = q - k; wet = (terraces(U, V) > .74) & (f > .02) & (f < .98) & (yard(U, V) < .5); z = k * RISE + FIRST; F = grid(nu, nv); ok = (z.ravel()[F].max(1) == z.ravel()[F].min(1)) & wet.ravel()[F].all(1); X, Y = P(U, V)
    sky = np.array((.165, .235, .230)) * (1 + .32 * fbm(U * .16, V * .42, seed=17))[..., None]; open_ = F[ok][:, 0]; open_ = open_[(f.ravel()[open_] > .16) & (f.ravel()[open_] < .84)]; place("water_paddy", data("water_paddy", np.stack([X, Y, z], -1).reshape(-1, 3), F[ok], tinted("tinted_water", .09, .02, 0, (.92, 1.08)), sky.reshape(-1, 3)), block=False)
    us, vs = np.arange(9.0, 28, .15), np.arange(-34, -4, .05); Q = paddy(us[:, None], vs[None]); r = np.random.default_rng(3); fringe, rice = [], []; across = lambda level, u: np.array([np.interp(level, paddy(np.full(len(vs), a), vs), vs) for a in u])
    for k in range(int(np.floor(Q.min())) + 1, 0):
        v = across(k, us); keep = (terraces(us, v) > .56) & (yard(us, v) < .5); zk = k * RISE + FIRST
        for run in np.split(np.arange(len(us)), np.where(np.diff(keep.astype(int)))[0] + 1):
            if not keep[run[0]] or len(run) < 5: continue
            u, w = us[run], v[run]; wide = 1 + .28 * vnoise(u * .7, k * 5.3, seed=9); dv, dz = np.array((-.38, -.27, -.11, 0, .20, .36))[:, None] * wide, np.array((-RISE - .12, -.28, .05, .16, .15, -.14))[:, None] + .035 * vnoise(u * 1.3, np.arange(6)[:, None] * 3.1, seed=10)
            c = np.array(((.050, .034, .021), (.074, .050, .030), (.085, .082, .034), (.098, .140, .038), (.105, .150, .042), (.060, .048, .028)))[:, None] * (1 + .22 * vnoise(u * 2.1, np.arange(6)[:, None] * 2.3, seed=11))[..., None]
            X, Y = P(np.broadcast_to(u, dv.shape), w + dv); place("paddy_bank", data("paddy_bank", np.stack([X, Y, zk + dz], -1).reshape(-1, 3), grid(len(u), 6), tinted(), c.reshape(-1, 3)), block=False)
            n = len(u) * 3; a = r.integers(0, len(u), n); fringe.append(np.stack([u[a] + r.uniform(-.08, .08, n), w[a] + r.uniform(-.16, .20, n), np.full(n, zk + .10)], 1))
        a = np.arange(9.6, 27.4, .33)
        for part in (.19, .38, .57, .76):
            w = across(k + part, a); ok = (terraces(a, w) > .94) & (yard(a, w - .3) + yard(a, w + .3) < .1) & (vnoise(a * .20, w * .20, seed=40) > -.30); rice.append(np.stack([a + r.normal(0, .025, len(a)), w + r.normal(0, .025, len(a)), np.full(len(a), zk - .02)], 1)[ok])
    tuft(np.concatenate(fringe), .20, ((.09, .15, .035), (.14, .20, .055)), 6, 5, "grass_bank", .03); tuft(np.concatenate(rice), .46, ((.13, .27, .045), (.21, .37, .075)), 11, 9, "rice", .030, .04, (.05, .42)); rain_rings([(U.ravel()[i], V.ravel()[i], z.ravel()[i], r.uniform(.08, .19)) for i in r.choice(open_, 80)])
    # the platform: a dry-stone wall towards the valley, the hut, straw and baskets
    a = np.radians(np.arange(168, 374, 4.0)); edge = np.stack([YARD[0] + YARD[2] * np.sign(np.cos(a)) * np.abs(np.cos(a)) ** .5, YARD[1] + YARD[3] * np.sign(np.sin(a)) * np.abs(np.sin(a)) ** .5], 1); foot = np.floor(paddy(edge[:, 0], edge[:, 1]) - .032) * RISE + FIRST - .3; arc = np.append(0, np.cumsum(np.hypot(*np.diff(edge, axis=0).T)))
    b = Build("yard_wall"); masonry(b, np.stack(P(edge[:, 0], edge[:, 1]), 1), lambda s: YARD[4] + .13 + .05 * float(vnoise(s * 1.1, 0, seed=4)), float(foot.min()), 5, lambda s: float(np.interp(s, arc, foot)), .27, (.34, .82), .34, ("stone", "stone", "stone_dark"), .03, .012); b.done(block=False)
    z = YARD[4]; hut("hut", *P(20.9, -12.5), 4.0, 3.2, 0, z=z); haystack(*P(16.7, -12.2), z, .8); baskets(*P(17.5, -14.5), z, 3); jars(*P(23.3, -14.2), 2, 1, z); glow_light(19.0, -14.6, z + 1.4, 60, (1.0, .54, .20), .2)


def slabs(line, gap, off, seed, keep):
    """Points for two staggered rows of flagstones along a line, gaps where keep(u, v) says how likely one is still there."""
    r = random.Random(seed); pts = along([tuple(p[:2]) for p in line], gap); out = []
    for i, (p, q) in enumerate(zip(pts, pts[1:])):
        d = max(math.hypot(q[0] - p[0], q[1] - p[1]), 1e-6); o = (off if i % 2 else -off) + r.uniform(-.12, .12); u, v = p[0] - (q[1] - p[1]) / d * o, p[1] + (q[0] - p[0]) / d * o
        if r.random() < keep(u, v): out.append((u, v))
    return out


def soaked(U, V):
    """Where the mud holds a film of water."""
    d, n = near(ROAD, U, V)[0], vnoise(U * .8, V * .8, seed=61); k = smooth(2.0, 1.1, d + .4 * n) * smooth(-.55, .25, n)
    for u, v, r in ((-9.0, -3.2, 4.4), (-6.6, -10.4, 2.4), (14.6, 1.0, 2.8), (-19.4, 6.8, 2.2), (-13.6, -12.6, 2.0)): k = np.maximum(k, smooth(r, r * .6, np.hypot(U - u, V - v)) * smooth(-.20, .45, n))
    for p in POOLS: k = np.maximum(k, smooth(1.8, 1.1, pool(U, V, p)))
    b, w = near(BROOK, U, V); return np.maximum(k, .8 * smooth(.9, .2, b - w[..., 1] / 2))


def build():
    walk = lambda U, V, Z: (near(BROOK, U, V)[0] > near(BROOK, U, V)[1][..., 1] / 2 + .15) & (terraces(U, V) < .05) & (V < 9.5 + .1 * U) & (V > -17) & ~((U > 9) & (V < -6))
    land(height, colour, walk, .14); soak(soaked, wet=.36); top = BROOK[(BROOK[:, 2] >= 4.95)]; low = BROOK[BROOK[:, 2] <= 1.6]; light = dict(colour=(.10, .30, .32), white=(.86, .96, .97)); stream(np.vstack([top, [(4.3, 12.95, 5.12, 1.5)]]), **light); stream(np.vstack([[(4.5, 12.6, 1.56, 2.4)], low]), **light)
    waterfall(4.3, 13.2, 1.55, 5.15, 1.5, .8, ledges=(3.5,)); rocks = Rocks(moss=.62, seed=4); h = H; warm = (1.0, .54, .20); wet = ("stone_wet", "stone_wet", "stone_wet_dark", "stone_wet_warm")
    # the fall's rock step, stream stones, mossy boulders where the slope breaks
    for u, v, s, tall in ((2.0, 13.0, 1.7, 1), (6.7, 13.0, 1.8, 1), (.2, 12.2, 1.3, 1), (8.6, 12.4, 1.4, 0), (3.0, 13.9, 1.2, 1), (5.7, 13.8, 1.1, 1), (-2.0, 11.0, 1.2, 0), (10.6, 10.8, 1.2, 0), (1.9, 10.6, .7, 0), (7.6, 10.2, .8, 0)): rocks.put(u, v, h(u, v) - (.2 if tall else 0), s, bool(tall))
    left = [(p[0] - p[3] / 2 - .35, p[1]) for p in BROOK[30:]]; right = [(p[0] + p[3] / 2 + .35, p[1]) for p in BROOK[30:]]
    for i, side in enumerate((left, right)):  # stones gather at the bends and drops, leaving mud banks between
        for u, v in along(side, .55):
            if abs(v + 3.2) > 1.9 and vnoise(v * .33, i * 7.3, seed=77) > -.12: rocks.put(u + rocks.r.uniform(-.35, .35), v, h(u, v), .16 + .75 * rocks.r.random() ** 3)
    for p in BROOK[34::5]: rocks.put(p[0] + rocks.r.uniform(-.5, .5), p[1], p[2] - .15, rocks.r.uniform(.2, .38), block=False)
    for u, v, s in ((-6.4, 7.0, .9), (-13.0, 3.4, .8), (-2.9, -12.6, .8), (-21.4, -1.6, 1.1), (10.9, 6.6, 1.0), (18.0, 9.9, .9), (-18.4, -12.6, .9), (-10.2, -14.8, .7), (17.8, -2.9, .7), (-6.2, -16.2, 1.0), (.4, -13.8, .8), (-9.8, -19.4, 1.2), (.8, -17.8, .9), (-17.6, -18.4, 1.0), (-22.6, -14.8, 1.2)): rocks.group(u, v, h, s, 5)
    # the old paved road: wet flagstones sunk into the mud, a humpbacked bridge over the stream, a few steps of it up to the inn and down to the shrine
    flagstones(slabs(ROAD, .60, .50, 3, lambda u, v: 0 if 3.7 < u < 12.0 or min(float(pool(u, v, p)) for p in POOLS) < 1.08 else .5 if math.hypot(u + 9, v + 3.2) < 4 else .9), h, .53, 6, wet, lay=True); flagstones(slabs(SIDE[4:], .86, .16, 5, lambda u, v: .92) + [(-19.7, 8.0), (-19.2, 7.0), (-19.6, 6.0), (-13.9, -12.4), (-12.6, -13.2), (-14.9, -11.6), (-13.4, -13.7)], h, .46, 7, wet, lay=True)
    flagstones(slabs(TRAIL[3:-6], 1.05, .20, 9, lambda u, v: .95), h, .42, 8, wet, lay=True); arch_bridge(7.85, -3.2, 24, 7.4, 3.0, -.66, -.28, 1.05, -.69, 1.3, seed=2)

    # the inn they came from, its lamps still lit between the trees, its flag at the roadside
    x, y = P(-19.2, 12.6); base = h(-19.2, 11.0) - .2; s = len(kit.LAMPS); inn(0, 0, 8.0, 6.0, 0)
    for o in [o for o in bpy.context.scene.objects if o.name.startswith("inn")]: o.matrix_world = Matrix.Translation((x, y, base)) @ Matrix.Diagonal((.72, .72, .72, 1)); o["walk"] = False
    for l in kit.LAMPS[s:]: l[0], l[1], l[2] = round(l[0] * .72 + x, 2), round(l[1] * .72 + y, 2), round(l[2] * .72 + base, 2)
    lantern_post(*P(-22.0, 8.2), h(-22.0, 8.2)); wine_flag(-16.3, 5.7, h(-16.3, 5.7), 4.2, 10); glow_light(-18.4, 7.6, base + 1.7, 330, warm, .4); glow_light(-22.0, 7.4, h(-22, 7.4) + 2.0, 150, warm, .2); glow_light(-14.7, 10.6, base + 1.6, 150, warm, .4)

    # event: the trap; rest: a dry corner; chest: the earth god's shrine under its old tree; guide: milestone, seat and a lamp before the bridge
    cage_trap(-2.9, 5.1, h(-2.9, 5.0), T(-14)); camp(13.6, 1.7, h(13.6, 1.7), power=260); lean_to(13.6, 4.5, h(13.6, 4.2), T(-10)); baskets(*P(11.4, 3.2), h(11.4, 3.2), 3)
    old_tree(-18.4, -9.4, h(-18.4, -9.4), 6.4, 2.3, 3); earth_shrine(-13.4, -10.6, h(-13.4, -10.6), -8, 1.15); offerings(-12.7, -12.3, h, -8); stone_lantern(*P(-11.2, -11.2), h(-11.2, -11.2), .8); glow_light(-11.2, -11.7, h(-11.2, -11.2) + .9, 34, warm, .1); glow_light(-13.6, -12.6, h(-13.6, -12.6) + 1.5, 60, warm, .3)
    stele(-2.3, -8.1, h(-2.3, -8.1), 10, 1.7, .07, mark="ribbon"); stone_bench(.9, -7.5, h(.9, -7.5), 6); wind_lamp(*P(.9, -3.3), h(.9, -3.3), T(-24), "pole", s=1.1); glow_light(2.8, -4.4, h(2.8, -4.4) + 1.9, 170, warm, .15); stone_lantern(*P(17.4, 6.5), h(17.4, 6.5), 1.1); glow_light(17.6, 6.0, h(17.4, 6.5) + 1.2, 70, warm, .1)
    # what waits in this wood smashed a porter's cart and went on to the bait
    broken_cart(-6.6, -10.4, h(-6.6, -10.4), -12, 2); prints([(-14.4, -6.2), (-11.2, -7.4), (-8.9, -7.4), (-8.4, -4.8), (-8.0, -2.0), (-6.4, .6), (-4.4, 3.2)], h, 1.3, 4, (.78, .55), "print", toes=3)
    beds = dict(zip(POOLS, POOL_BED)); rain_pools([(u, v, z + .012, *p) for (u, v, *p), z in beds.items()], 5); r = random.Random(12); drops = []
    for (u, v, lx, ly, deg), z in beds.items():
        for i in range(4): a, f, k = math.radians(deg), (i + r.uniform(0, .8)) * math.pi / 2, r.uniform(.2, .62) / 2; p, q = k * lx * math.cos(f), k * ly * math.sin(f); x, y = u + p * math.cos(a) - q * math.sin(a), v + p * math.sin(a) + q * math.cos(a); drops.append((x, y, z + .014, r.uniform(.07, .16)))
    for u, v, w, z in ((4.8, 9.6, 1.7, 1.30), (5.5, 7.9, 1.2, 1.20), (9.0, 2.6, .8, -.15), (9.1, -6.2, .9, -.85), (5.5, -12.3, 1.1, -2.3), (3.0, -19.2, 1.1, -3.5)):
        for _ in range(5): drops.append((u + r.uniform(-w, w) * .8, v + r.uniform(-.8, .8), z + .06, r.uniform(.08, .18)))
    rain_rings(drops)
    for u, v, z, k in ((5.0, 9.2, 4.4, 170), (9.2, 2.4, 2.8, 120), (8.8, -7.0, 2.2, 170), (5.6, -12.6, .8, 190), (3.0, -19.0, -.6, 170), (4.3, 10.4, 5.2, 110), (-18.6, -10.8, 7.6, 190), (-2.6, 1.4, 6.0, 300), (-9.0, -3.8, 5.8, 360), (-.6, -7.4, 5.4, 240), (-15.4, .6, 6.0, 200), (17.4, 3.0, 6.4, 240), (-6.4, -11.6, 4.4, 150)): glow_light(u, v, z, k, (.72, .93, 1.0), 1.8)  # the wood is open above water, road and clearings

    # bamboo: dark single trunks along the edge, behind them row after row that fades into the mist; tops along the front edge
    free = lambda U, V: ((np.abs(U - 4.3) > 3.7) | (V < 9) | (V > 15.5)) & (np.hypot(U + 19.2, V - 12.6) > 6.0) & (np.hypot(U - 13.6, V - 4.5) > 3.4); row = lambda lo, hi, n, seed, gap, thin: [p[:2] for p in spread(spots(n, seed, lambda U, V, Z: (brush(U, V) > .7) & (V > lo + .05 * U) & (V < hi + .05 * U) & (vnoise(U * .34, V * .10, seed=seed) > thin) & free(U, V), height), gap)]
    dark = ((.026, .066, .026), (.040, .092, .034), (.070, .130, .044)); edge, grove = Grove(2, dark, bare=.46), Grove(2, bare=.40, culms=("culm_far",) * 3, thick=.10); edge.plant(row(5.4, 10.4, 60, 5, 1.3, -.12), h, .78, 1.02); grove.plant(row(10.4, 16.0, 210, 6, 1.15, -.55), h, .85, 1.1); grove.plant(row(16.0, 27.0, 360, 7, 1.0, -1), h)
    edge.plant([p[:2] for p in spread(spots(26, 8, lambda U, V, Z: (U < -21.6) & (V < -3.6) & (V > -14), height), 1.2)], h, .7, .95); edge.plant([p[:2] for p in spread(spots(60, 9, lambda U, V, Z: (brush(U, V) > .7) & (V < -27.5) & (V > -31.5) & (U < 0), height), 1.1)], h, .6, .85)
    edge.plant([(u + RNG.gauss(0, .8), v + RNG.gauss(0, .7)) for u, v, n in ((-9.4, -23.5, 6), (-3.2, -25, 5), (-20.5, -23, 8), (12.8, -26.5, 5), (22.6, -4.4, 5), (-.6, -21.5, 3)) for _ in range(n)], h, .62, .86)
    b = Build("fallen_culms")
    for u, v, a, L in ((-11.6, -16.4, 12, 5.5), (-11.0, -17.2, 24, 4.6), (-4.6, -17.6, -20, 5.0), (-19.0, -15.4, 8, 4.4), (-10.6, 5.0, 14, 4.6)): b.tube([(*P(u + math.cos(math.radians(a)) * L * k / 8, v + math.sin(math.radians(a)) * L * k / 8), h(u + math.cos(math.radians(a)) * L * k / 8, v + math.sin(math.radians(a)) * L * k / 8) + .12) for k in range(9)], [.07 - .005 * k for k in range(9)], "culm_old", 8)
    b.done()
    for u, v, a in ((-12.6, 5.6, -50), (-6.9, 4.2, -65)):  # bent over and snapped by whatever passed
        stand("bamboo", edge.kinds[1], u, v, h(u, v) - .1, 0, .62, True, (math.radians(-a) * .5, math.radians(44)))
    # undergrowth: ferns along every edge, broad-leaved bamboo behind them, shoots where the old culms stand
    sasa, ferns, shoots = [sasa_mesh(i, .62 + .05 * i) for i in range(5)], [fern_mesh(i, .9, ((.050, .125, .036), (.085, .185, .052))) for i in range(4)], [shoot_mesh(i, .62 + .10 * i) for i in range(4)]; here = lambda lo, hi: (lambda U, V, Z: (brush(U, V) > lo) & (brush(U, V) < hi) & (V < 12.5) & (V > -25) & free(U, V))
    thick = lambda U, V, Z: here(.45, 99)(U, V, Z) & (vnoise(U * .42, V * .42, seed=66) > -.18)  # leaving glades of brown leaves between
    for i, (u, v, z) in enumerate(spread(spots(760, 21, thick, height), .82)): stand("shrub_sasa", sasa[i % 5], u, v, z - .03, i * 1.7, .75 + .6 * ((i * 29) % 10) / 10, brush(np.array([u]), np.array([v]))[0] > .9)
    for i, (u, v, z) in enumerate(spread(spots(520, 11, lambda U, V, Z: here(-.15, 1.3)(U, V, Z) | here(1.0, 99)(U, V, Z) & (vnoise(U * .42, V * .42, seed=66) < -.10), height), .84)): stand("shrub_fern", ferns[i % 4], u, v, z, i * 1.3, .65 + .8 * ((i * 37) % 10) / 10, False)
    for i, (u, v, z) in enumerate(spread(spots(120, 23, lambda U, V, Z: here(-.2, 1.4)(U, V, Z) & (vnoise(U * .55, V * .55, seed=64) > .22), height), .55)): stand("shoot", shoots[i % 4], u, v, z - .04, i * 2.1, .7 + .6 * ((i * 13) % 10) / 10, False, (r.uniform(-.12, .12), r.uniform(-.12, .12)))
    lilies = [lily_mesh(i, 4 + i) for i in range(4)]; near_shrine = lambda U, V, Z: (brush(U, V) > -.55) & (brush(U, V) < .5) & ((np.hypot(U + 14.0, V + 11.0) < 5.4) | (near(SIDE, U, V)[0] < 2.4) | (np.hypot(U + 4.0, V + 9.6) < 3.2))
    for i, (u, v, z) in enumerate(spread(spots(70, 25, near_shrine, height), .75)): stand("lily", lilies[i % 4], u, v, z, i * 2.3, .85 + .4 * ((i * 7) % 5) / 5, False)
    for i, (u, v, q) in enumerate(((-13.2, 8.6, 2.9), (10.2, 5.4, 2.5), (24.0, -9.6, 2.7), (1.6, -11.4, 2.3), (-22.6, 3.2, 2.6), (13.0, -5.0, 2.0))): banana(*P(u, v), h(u, v) - .05, q, i)
    green = lambda U, V, Z: (near(ROAD, U, V)[0] > 1.9) & (near(BROOK, U, V)[0] > near(BROOK, U, V)[1][..., 1] / 2 + .3) & (terraces(U, V) < .1) & (np.hypot(U + 9, V + 3.2) > 3.6)
    tuft(spots(2600, 13, green, height), .30, ((.075, .135, .035), (.125, .185, .052)), seed=3); tuft(spots(700, 14, lambda U, V, Z: green(U, V, Z) & (near(ROAD, U, V)[0] < 3.2), height), .46, ((.11, .17, .045), (.17, .22, .07)), 8, 5)
    litter(spots(5200, 15, lambda U, V, Z: green(U, V, Z) | (np.random.default_rng(1).random(U.shape) < .30) & (terraces(U, V) < .1), height), 2, ((.36, .25, .085), (.44, .35, .12), (.17, .14, .05)))
    pebbles(spots(500, 16, lambda U, V, Z: (terraces(U, V) < .1) & (near(ROAD, U, V)[0] < 2.6), height), 3); pebbles(spots(900, 17, lambda U, V, Z: np.abs(near(BROOK, U, V)[0] - near(BROOK, U, V)[1][..., 1] / 2 - .2) < .5, height), 4)
    paddies(); mist(9.5, 19.0, [(4.0, .46), (7.0, .8), (8.5, 1.32), (10.0, 2.25), (11.5, 3.18), (13.0, 3.9), (20.0, 6.1), (27.0, 8.3)], .60, left=(-15.0, -9.5, .22), clear=((4.3, 12.6, 2.6, 6.0, .22),), colour=(.40, .57, .66), power=.34)
