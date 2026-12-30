"""水月洞天外汀: moonlit sandbars below a cliff; three moon crystals, a fall, and the carved gate of the cave."""
from props_xianling import *

SIZE, CENTRE, MOODS = (48, 30), (0, 0, 0), ("moon",)
LIGHTS = {"moon": (((44, 0, -34), 2.7, (.60, .77, 1.0)), ((.10, .18, .32), 1.15), 0.85)}
ANCHORS = {"spawn": anchor(-19.2, -8.6, 30), "guide": anchor(-14.6, -5.2, 220), "story": anchor(13.4, -7.4, 330), "fight1": anchor(.6, -3.0, 200, 2.5), "event": anchor(-6.6, -13.6, 90), "spring": anchor(-10.8, 8.9, 110),
           "puzzle1": anchor(-9.2, -.2, 90), "puzzle2": anchor(5.4, 3.4, 90), "puzzle3": anchor(15.6, 2.0, 90), "chest": anchor(-3.6, 7.0, 100), "exit": anchor(10.2, 8.8, 90)}
MOVED = {"guide": (-7.4, -13.75, 265, 1.2)}  # on the map, since the painting is done

RIM = [(-34, 9.5), (-26, 11.5), (-20, 13.0), (-16.4, 13.6), (-14.6, 15.6), (-10.2, 15.7), (-8.4, 13.4), (-5.5, 12.4), (0, 12.6), (4.6, 13.2), (10.2, 13.6), (15.6, 12.8), (20, 10.6), (25, 8.0), (34, 4)]
BARS = islands([(-20.5, -8.5, 5.4, 4.2, .75), (-15.0, -4.4, 4.2, 2.3, .60), (-17.6, -12.0, 3.6, 1.6, .35), (-9.2, .5, 2.7, 2.1, .62), (.4, -3.0, 5.6, 3.6, .55), (3.6, -5.6, 4.6, 1.7, .35), (-3.6, -1.6, 3.6, 1.6, .4), (-3.8, 7.6, 4.6, 3.2, .80), (-11.2, 9.2, 3.8, 2.6, .75), (5.4, 4.0, 3.0, 2.2, .62), (2.4, 5.6, 2.2, 1.0, .2),
                (10.2, 9.6, 5.2, 4.0, 1.25), (9.8, 4.7, 3.2, 1.7, .36), (15.8, 2.8, 3.6, 2.5, .70), (19.0, .8, 3.4, 1.4, .4), (13.8, -6.8, 5.2, 3.0, .60), (9.4, -8.6, 3.0, 1.2, .3), (22.5, -2.0, 4.0, 6.5, .9), (-6.6, -13.6, 3.8, 1.9, .50), (-2.8, -15.4, 3.2, .9, .2), (-25, 2, 3.4, 9, 1.1), (19.5, -17.5, 6.4, 2.2, .55), (-19, -21.5, 7.4, 2.2, .5), (3.5, -23.5, 5.0, 1.4, .3)], -.95, .62, 4, .30)
rim = lambda U: np.interp(U, *zip(*RIM))
POOL = (-12.4, 11.6)
ripple = lambda U, V: np.sin(7.4 * (V + .22 * U) + 6.0 * vnoise(U * .30, V * .30, seed=41)) * smooth(.12, .5, vnoise(U * .22, V * .22, seed=44) + .45)  # what the tide drew in the sand


def height(U, V):
    Z = np.maximum(BARS(U, V), -1.1 + 2.0 * smooth(-1.6, .4, V - rim(U) + .5 * fbm(U * .4, V * .4, seed=9))); Z = np.where(Z < 0, Z + .30 * fbm(U * .22, V * .22, seed=71) * smooth(0, -.5, Z), Z); Z = Z + 8.4 * smooth(1.8, 2.8, V - rim(U)); Z = Z + .036 * ripple(U, V) * smooth(.14, .26, Z) * smooth(.66, .52, Z); k = smooth(1.15, .85, np.maximum(np.abs(U - 10.2) / 3.9, np.abs(V - 10.2) / 2.9)); Z = np.where(V < rim(U) + 1, mix(Z, 1.14, k), Z); return mix(Z, -.75, smooth(1.35, .6, np.hypot((U - POOL[0]) / 2.6, (V - POOL[1]) / 2.0)) * (V < rim(U) + 1.2))


H = lookup(height)


def colour(U, V, Z, s):
    n, m = fbm(U * .4, V * .4, seed=31), vnoise(U * 1.7, V * 1.7, seed=33); C = np.array((.30, .285, .235)) * (1 + .12 * m[..., None]) * np.ones(U.shape + (3,)); C = mix(C, np.array((.19, .195, .18)), smooth(.05, .4, n)); C = C * (1 + .30 * (ripple(U, V) * smooth(.14, .26, Z) * smooth(.70, .55, Z))[..., None])
    for u, v, q in ((-3.4, 8.8, 3.4), (5.4, 4.6, 1.9), (15.6, 3.2, 2.6)): C = mix(C, np.array((.20, .50, .58)), smooth(q, .3, np.hypot(U - u, V - v) + .9 * n) * .65)
    C = mix(C, np.array((.075, .115, .055)), smooth(.42, .75, Z + .35 * n + .1 * m) * .85); C = mix(C, np.array((.135, .135, .115)), smooth(.22, .08, Z) * .9); return mix(C, np.array((.05, .11, .115)), smooth(-.05, -.7, Z))


def build():
    land(height, colour, lambda U, V, Z: (Z > .03) & (V < rim(U) - .6), .14)
    cut = lambda V: 1.0 * vnoise(V * 2.1, 0, seed=50) * smooth(-9, -18, V) + .25 * vnoise(V * 5, 0, seed=49); disc = lambda U, V: np.hypot((U - 7.6 + cut(V)) / 2.0, (V + 14.4) / 3.4)
    trail = lambda U, V: np.maximum(smooth(1.0, .93, disc(U, V)) * (1 - .75 * smooth(.25, .5, vnoise(U * .25, V * 2.7, seed=53)) * smooth(-13, -16, V)), smooth(2.6, 1.1, disc(U, V)) * smooth(.22, .5, vnoise(U * .35, V * 3.1, seed=52)) * .55)
    o = water_sheet(0, height, (.010, .040, .062), (.075, .17, .175), (.50, .62, .66), .95, .14)
    c = o.data.color_attributes["tint"]; k = np.empty(len(c.data) * 4, np.float32); c.data.foreach_get("color", k); k = k.reshape(-1, 4); p = np.empty(len(k) * 3, np.float32); o.data.vertices.foreach_get("co", p); p = p.reshape(-1, 3); g = trail((p[:, 0] + p[:, 1]) * S2, (p[:, 1] - p[:, 0]) * S2)[:, None]; k[:, :3] = k[:, :3] * (1 - .85 * g) + np.array((.62, .74, .80)) * .85 * g; c.data.foreach_set("color", k.ravel())

    wetrock = (.135, .155, .175); cliff(RIM, -1.0, lambda s: 8.0 + 1.1 * math.sin(s * .21 + 1), wetrock, .6, .14, .95, seed=3)
    waterfall(-12.4, 15.2, 0, 7.9, 2.3, 1.2, ledges=(3.3,))
    rocks = Rocks(wetrock, .5, 11)
    for u, v, s, z in ((-14.9, 12.3, 1.3, .3), (-9.6, 12.6, 1.2, .3), (-14.6, 10.6, .7, .1), (-10.0, 11.0, .6, .1)): rocks.put(u, v, z, s)
    foot = [(u, v - .9) for u, v in RIM if u < -15 or u > -9]
    for u, v in along([(x, rim(x) - .9) for x in np.arange(-26, 26, 1.0)], 1.1):
        if not (-15.4 < u < -9.2 or 6.0 < u < 14.4): rocks.put(u + rocks.r.uniform(-.4, .4), v + rocks.r.uniform(-.5, .3), H(u, v), .35 + 1.0 * rocks.r.random() ** 2)
    # the gate, its forecourt and steps
    cave_gate(10.2, 12.2, 1.15, 0); up = lambda u, v: H(u, v)
    path_steps([(10.2, 5.2, .30), (10.2, 6.4, .80), (10.2, 7.3, 1.17), (10.2, 8.0, 1.17)], 3.6, "stone_pale", 2, .46); paving([(6.9, 7.3), (13.6, 7.3), (13.8, 12.6), (6.6, 12.6)], H, 1.21, .95, 3); stone_lantern(*P(7.3, 8.7), 1.2, 1.2); stone_lantern(*P(13.1, 8.7), 1.2, 1.2); stele(14.6, 9.6, H(14.6, 9.6), -20, 2.2, .06)
    # the lock: dark, half and full moon, each on its own bar
    for (u, v), ph, sd in (((-9.2, 1.5), 0, 1), ((5.4, 5.1), .5, 2), ((15.6, 3.7), 1, 3)):
        moon_crystal(u, v, H(u, v) + .02, ph, sd); near_ = lambda U, V, Z: (np.hypot(U - u, V - v) < 2.6) & (Z > .05); glints(spots((4, 16, 40)[sd - 1], sd, near_, height, (u - 3, u + 3, v - 3, v + 3)), seed=sd)
    # story: where the dust comes from, a split in the cliff full of crystal
    b = Build("crystal_seam"); x, y = P(-3.4, 10.4)
    with b.at(x, y, H(-3.4, 10.4), T(0)):
        crystal_cluster(b, 0, 2.6, "crystal", 11, .9, 5, "moonglow")
        for i, (dx, dy, hh) in enumerate(((-1.7, .4, 1.3), (1.5, .2, 1.5), (2.4, .7, .8), (-2.6, .7, .7), (.6, -.9, .7))):
            with b.at(dx, dy): crystal_cluster(b, 0, hh, "crystal", 6, .4, 20 + i, "moonglow" if i % 2 else None)
    b.done(); glints(spots(60, 6, lambda U, V, Z: (np.hypot((U + 3.4) / 3.6, (V - 8.4) / 2.6) < 1) & (Z > .05), height, (-8, 1, 4, 12)), seed=6)
    drift = curve([(-3.4, 8.2), (-1, 4.6), (1.6, .8), (4.2, 1.8), (7.6, 4.4), (9.8, 8.0), (10.2, 11.2)]); glints([(u + RNG.gauss(0, .35), v + RNG.gauss(0, .35), max(.04, H(u, v))) for u, v in drift for _ in range(1)], seed=8)
    moonflowers([(-10.6, 1.1, 7, .6), (3.7, 4.0, 5, .5), (7.1, 4.6, 4, .4), (13.7, 2.4, 6, .6), (17.4, 1.7, 6, .7), (-6.6, 6.4, 7, .9), (-.7, 6.2, 7, .8), (-12.9, 8.6, 5, .6), (-20.8, -5.4, 7, .9), (-14.0, -6.2, 5, .6), (21.6, -2.2, 8, 1.0), (12.4, -8.6, 5, .6), (-20.4, -20.6, 6, .8), (18.6, -17.4, 6, .8), (-5.4, -14.4, 5, .5), (-22.6, 5.4, 6, .8)], H, 5)  # night flowers open where the dust settles
    # stepping stones
    for i, line in enumerate(([(-17.6, -6.2), (-16.2, -5.2)], [(-12.6, -3.4), (-10.6, -1.0)], [(-7.4, -.4), (-3.6, -1.8)], [(-7.9, 2.4), (-6.0, 5.4)], [(-1.2, .2), (-2.4, 4.4)], [(3.2, .4), (4.6, 2.4)], [(7.2, 5.2), (8.4, 6.4)], [(5.4, -4.4), (9.8, -6.0)], [(13.6, -4.8), (14.9, .4)], [(12.9, 7.2), (14.4, 4.8)], [(-1.8, -6.2), (-3.8, -9.4), (-5.4, -12.0)], [(-7.0, 8.0), (-9.4, 8.8)])): causeway(line, .26, rocks, seed=i)
    # event: a wrecked boat with its lamp still hanging; small things on the bars
    shell_boat(16.4, -5.0, H(16.4, -5.4) + .15, 14); wind_lamp(*P(10.6, -4.9), H(10.6, -4.9), T(-24), "pole", s=1.15); glow_light(12.6, -5.8, H(12, -5.6) + 1.9, 90, (1.0, .55, .20), .15); cargo(*P(17.2, -7.6), H(17.2, -7.6), 2); wind_lamp(*P(-17.6, -7.2), H(-17.6, -7.2), T(-24), "pole", s=1.15); glow_light(-15.6, -8.1, H(-16, -8) + 1.9, 90, (1.0, .55, .20), .15); stele(-7.8, -12.2, H(-7.8, -12.2), -16, 1.5, .16)
    wupeng_boat(*P(-22.4, -14.6), .06, T(20), 5.6)
    for u, v, s in ((-23.6, -5.4, 1.2), (-17.2, -11.8, .8), (-12.2, -4.0, .5), (3.9, -5.7, .6), (-4.0, -4.8, .5), (-6.4, 10.9, .8), (19.4, -9.0, .9), (18.6, 2.6, .9), (22.0, -8.0, 1.3), (-8.9, -14.6, .6), (-4.2, -14.4, .7), (-12.6, 6.6, .5), (20.6, -16.8, 1.0), (-20.4, -21.0, 1.1), (7.4, 9.8, .7)): rocks.group(u, v, H, s, 4)
    for u, v, s, n in ((-12.6, -11.6, .75, 3), (3.4, -20.6, 1.0, 5), (12.6, -11.4, .8, 4), (20.4, 5.0, 1.2, 4), (-14.8, 3.6, 1.15, 6), (-18.8, 6.4, .9, 3), (.9, 8.6, .8, 3), (10.0, .4, .85, 5), (-1.0, -19.2, .55, 3), (-5.8, 3.2, .4, 2), (14.6, -15.0, .5, 3)):
        rocks.put(u, v, -.45, s * 1.35, stretch=(1.3, .9, 1.15))
        for k in range(n):
            a = k * 2.1 + u; q = s * rocks.r.uniform(.9, 2.2); x, y = u + math.cos(a) * q * 1.3, v + math.sin(a) * q * .8
            if 7.0 < x < 8.7 and -1.4 < y < .6: x, y = 8.95, -.15  # alone on the water this one looks like something afloat
            rocks.put(x, y, -.32, s * rocks.r.uniform(.22, .7))
    driftwood([(-2.6, -4.9, 20, 2.2), (4.6, -1.2, -30, 1.6), (12.0, -9.2, 10, 2.0), (-17.2, -11.4, 15, 2.4), (18.0, -16.6, -12, 2.2)], H, 2); prints([(-3.4, -1.7), (0, -2.2), (2.2, -.8), (3.4, .6)], H, .6, 3, material="sand_dark")
    pines = [pine_mesh(5.6, i) for i in range(3)]
    for i, (u, v, z, s) in enumerate(((-18.4, 15.0, 8.4, .9), (-6.6, 14.4, 7.0, .85), (2.2, 14.6, 7.6, .8), (16.8, 14.2, 7.6, .95), (21.0, 12.4, 7.4, .9), (23.4, .6, None, 1.05), (-24.4, 3.2, None, 1.1), (-24.6, 7.8, None, .9), (21.4, -19.0, None, .8))): stand("tree", pines[i % 3], u, v, (H(u, v) if z is None else z) - .15, i * 1.7, s)
    vines([(u, rim(u) - .75, 7.6 + .5 * math.sin(u)) for u in (-19.4, -17.8, -17.4, -7.6, -7.2, -2.8, -2.4, -1.9, 3.4, 5.0, 15.6, 16.2, 18.4, 21.2, 21.8)], 2.6, 3)
    shore = lambda U, V, Z: (Z > .12) & (Z < 2) & (V < rim(U) - .3) & (np.hypot(U - .6, V + 3) > 3.4)
    tuft(spots(1500, 13, lambda U, V, Z: shore(U, V, Z) & (fbm(U * .4, V * .4, seed=31) + .35 > .0 + .9 - Z), height), .42, ((.06, .12, .05), (.12, .17, .08)), 9, 3)
    pebbles(spots(3400, 16, lambda U, V, Z: (Z > -.12) & (Z < .32), height), 3, (.27, .28, .27), .04, .15); ferns = [fern_mesh(i, .8, ((.04, .11, .05), (.08, .17, .07))) for i in range(3)]
    for i, (u, v, z) in enumerate(spread(spots(120, 11, lambda U, V, Z: shore(U, V, Z) & (Z > .6), height), 1.2)[:46]): stand("shrub_fern", ferns[i % 3], u, v, z, i * 1.3, .5 + .6 * ((i * 37) % 10) / 10, False)
    edge = [(x, y) for x, y in ((P(u, v)) for u, v, z in spots(260, 21, lambda U, V, Z: (np.abs(Z + .12) < .10) & (vnoise(U * .3, V * .3, seed=60) > .05) & ((V < -9) | (np.abs(U) > 17)), height))]; reeds(edge, -.15, 1.7, seed=4)
    for i, (u, v) in enumerate(((-11.6, -15.8), (-14.2, -17.6), (17.4, -13.2), (15.0, -15.4), (-1.6, -16.6), (8.6, -9.4))): lotus(*P(u, v), .03, 1.5, 15, 3, i)
