"""竹篱药圃: a healer's garden at first light; herb beds, a spring basin with an array under its water, one trampled corner."""
from props_xianling import *

SIZE, CENTRE, MOODS = (48, 30), (0, 0, 0), ("dawn",)
LIGHTS = {"dawn": (((56, 0, -62), 4.0, (1.0, .82, .60)), ((.54, .66, .78), 1.05), 0.30)}
ANCHORS = {"spawn": anchor(-16.5, -3.1, 10), "guide": anchor(-10.4, -2.2, 200), "rest": anchor(-7.4, 3.6, 130), "spring": anchor(-1.6, 6.0, 80), "story": anchor(8.0, 1.0, 40), "fight1": anchor(.6, -7.2, 200, 2.5), "chest": anchor(-14.6, -12.6, 60), "exit": anchor(19.4, -8.6, 340)}
PATH = curve([(-31, -5), (-24, -4.0), (-19.4, -3.4), (-14, -2.4), (-9, -1.4), (-4, .6), (1, 1.0), (5, -1.6), (9, -4.4), (14, -7.0), (19.4, -8.6), (25, -9.4), (32, -10)]); HOUSE = curve([(-9, -1.4), (-8.6, 1.6), (-8.4, 5.0)]); TO_SPRING = curve([(-3, .8), (-1.8, 3.6), (-1.6, 6.4)]); TO_CHEST = curve([(-13.2, -2.6), (-15.6, -6.4), (-14.8, -11.6)]); TO_BASIN = curve([(4.2, -.8), (7, .4), (9.4, 2.2)])
RILL = curve([(13.6, 1.0, -.10, .9), (15.4, -1.2, -.28, .8), (15.8, -3.6, -.55, .9), (14.8, -6.0, -.85, 1.0), (14.6, -8.4, -1.05, 1.1), (16.2, -11.2, -1.5, 1.4), (15.7, -13.3, -2.4, 1.5), (16.2, -15.2, -3.3, 1.9), (16.6, -16.9, -3.45, 2.6)])


def river(U): return -16.0 + .26 * (U - 14) + 1.1 * np.sin(U * .24) - 9 * smooth(13.5, 6.5, U)


def height(U, V):
    n = fbm(U * .10, V * .10, seed=3); Z = .045 * V + .5 * n + .10 * fbm(U * .5, V * .5, seed=5) + .9 * smooth(8, 16, V) + .22 * np.maximum(V - 14, 0) - .11 * np.maximum(-11 - V, 0)
    for u, v, r_, z in ((-7.6, 9.6, 6.0, .75), (6.6, 11.6, 4.6, .85), (11.4, 3.4, 4.4, .25), (.6, -7.2, 4.4, -.35), (-14.6, -12.4, 2.4, -.7)): Z = mix(Z, z, smooth(r_ + 2.2, r_ * .8, np.hypot(U - u, V - v)))
    lines = np.min([near(l, U, V)[0] - w for l, w in ((PATH, 1.15), (HOUSE, .9), (TO_SPRING, .7), (TO_CHEST, .6), (TO_BASIN, .8))], axis=0); Z = Z - .07 * smooth(.3, -.4, lines); Z = carve(Z, U, V, RILL, 1.3, .3, .5); return mix(Z, -3.9, smooth(1.6, -1.2, V - river(U)))


H = lookup(height)


def colour(U, V, Z, s):
    n, m = fbm(U * .3, V * .3, seed=31), vnoise(U * 1.8, V * 1.8, seed=33); C = np.array((.085, .150, .035)) * (1 + .2 * m[..., None]); C = mix(C, np.array((.15, .20, .055)), smooth(-.05, .45, n + .2 * m) * .8); C = mix(C, np.array((.055, .105, .035)), smooth(.1, .5, -n) * .7); lines = np.min([near(l, U, V)[0] - w for l, w in ((PATH, 1.15), (HOUSE, .9), (TO_SPRING, .7), (TO_CHEST, .6), (TO_BASIN, .8))], axis=0)
    yard = np.minimum(np.hypot((U + 8.2) / 1.5, V - 5.2) - 3.0, np.hypot((U + 1.4) / 1.2, V - 7) - 1.3); C = mix(C, np.array((.235, .180, .115)) * (1 + .18 * m[..., None]), smooth(.45, -.35, np.minimum(lines, yard) + .45 * n + .3 * m)); bad = np.hypot((U - .8) / 1.15, V + 7.4) + 1.6 * n + .4 * m; C = mix(C, np.array((.215, .155, .098)) * (1 + .12 * m[..., None]), smooth(4.3, 2.6, bad) * .92); C = mix(C, np.array((.030, .026, .034)), smooth(1.6, .5, np.abs(bad - 1.5) + .4 * m) * .14)
    tea = TEA(U, V); C = mix(C, np.array((.15, .105, .06)), tea * .8); return mix(C, np.array((.14, .12, .085)), smooth(-2.9, -3.3, Z))


def TEA(U, V): return (smooth(-12.6, -14.0, V + .10 * (U + 10) + .6 * vnoise(U * .3, 0, seed=4)) * smooth(9.0, 7.0, U + .6 * vnoise(V * .4, 1, seed=6)) * (np.hypot(U + 14.6, V + 12.4) > 4.0)).astype(float)


def build():
    land(height, colour, lambda U, V, Z: (V > -15.0) & (V < 11.5) & (Z > -2.6) & (TEA(U, V) < .3), .14); water_sheet(-3.35, height, (.05, .15, .16), (.14, .24, .20), (.50, .56, .52), .55, .14, keep=lambda U, V: U > 1); stream(RILL, colour=(.05, .16, .15))
    hut("healer_house", *P(-9.4, 11.6), 7.6, 5.0, 0, 2.5, 2.1, H(-9.4, 9.6), door=.4); hut("drying_house", *P(6.6, 13.6), 5.0, 3.8, 0, 2.2, 1.6, H(6.6, 12), lit=False, wall="wood_pale", door=-.6); b = Build("porch"); z = H(-11.6, 7.2)
    with b.at(*P(-9.4, 11.6), H(-9.4, 9.6)):
        for x in (-3.4, -1.0, 1.8, 3.6): b.tube([(x, -3.9, -.3), (x, -3.9, 2.1)], .09, "wood", 8)
        b.beam((-3.7, -3.9, 2.05), (3.9, -3.9, 2.05), .1, .12, "wood"); r = random.Random(2); y0, y1 = -4.4, -2.7; th = lambda y: 1.98 + (y - y0) * .36
        b.add([(x, y, th(y) + dz) for dz in (0, .15) for x, y in ((-4.0, y0), (4.2, y0), (4.2, y1), (-4.0, y1))], [(3, 2, 1, 0), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (3, 0, 4, 7)], "straw")
        for _ in range(900): x, y = r.uniform(-4.0, 4.2), r.uniform(y0 + .3, y1); b.leaf((x, y, th(y) + .16), (r.uniform(-.15, .15), -1, -.32), r.uniform(.35, .6), .05, "straw", .05)
        b.box(-3.6, -3.7, 0, 3.8, -2.5, .12, "wood_pale.plank"); lantern(b, 1.8, -4.1, 1.75, .15, .1)
        for i, m in enumerate(("leaf", "herb_violet", "gold", "leaf_pale", "clay", "herb_white", "leaf")):  # bunches drying under the eave
            x = -3.0 + i * .92; b.tube([(x, -4.0, 2.0), (x, -4.0, 1.78)], .012, "rope", 4); [b.leaf((x, -4.0, 1.8), (r.uniform(-.35, .35), r.uniform(-.35, .35), -1), r.uniform(.3, .5), .05, m) for _ in range(22)]
    b.done(); table(*P(-11.4, 5.6), H(-11.4, 5.6), .3); camp(-6.0, 4.9, H(-6.0, 4.9), False); b = Build("kettle")
    with on_ground(b, -6.0, 4.9, H(-6.0, 4.9)):
        for k in range(3): a = k * 2.09 + .4; b.tube([(math.cos(a) * .8, math.sin(a) * .8, 0), (0, 0, 1.55)], .035, "wood", 6)
        b.tube([(0, 0, 1.5), (0, 0, 1.0)], .012, "iron", 4); b.lathe([(.08, .72), (.20, .80), (.22, .92), (.12, 1.02)], "iron", 14); b.tube([(-.95, -.7, .2), (.35, -1.15, .2)], .16, "bark", 9)
    b.done(); tray_rack(-14.0, 7.9, H, -30, 0); tray_rack(2.6, 10.0, H, -6, 1); tray_rack(10.9, 11.2, H, -35, 2, 2); jars(*P(-14.6, 9.6), 3, 2, H(-14.6, 9.6)); baskets(*P(-4.7, 8.6), H(-4.7, 8.6), 4, ("leaf_pale", "herb_violet", "gold")); baskets(*P(5.5, 9.2), H(5.5, 9.2), 3, ("clay", "leaf_pale", "herb_white")); bamboo_spout(-1.4, 7.9, H, 50, ((-3.0, 1.75), (-1.4, 1.22), (0, .95)))
    sack_cart(*P(-12.4, 1.0), H(-12.4, 1.0), T(20)); clothesline(*P(-18.6, 4.9), *P(-15.8, 6.0), H(-17.2, 5.5), 2.0); trellis(-15.8, 2.6, H, 6, 4.2, 2.0, 3)
    # story: the basin; its overflow becomes the rill
    paving([(7.4, -.2), (15.2, -.2), (15.6, 7.4), (7.6, 7.4)], None, .27, .95, 6, "stone", .22); spring_basin(11.4, 3.6, .30, 2.3, .26); glow_light(11.4, 3.4, 1.6, 26, (.25, 1.0, .75), 1.2); rockery(*P(13.8, 6.8), .2, .9); stele(7.7, 6.2, .28, 14, 1.7, .05); stone_lantern(*P(15.0, 2.6), .25, 1.0)
    # beds
    herbs = Herbs(); bad = lambda u, v: math.hypot((u - .8) / 1.15, v + 7.4) < 4.4
    for u, v, L, W, d, k in ((-14.6, -5.2, 0, 0, 0, ""), (-10.6, -5.6, 5.2, 1.7, 8, "spike"), (-10.0, -8.4, 5.6, 1.7, 5, "rosette"), (-9.4, -11.0, 5.4, 1.6, 2, "umbel"), (-3.6, -4.2, 4.6, 1.6, 22, "ginger"), (-4.0, -10.4, 3.8, 1.6, -2, "sorrel"), (3.6, -11.6, 5.0, 1.6, -8, "creeper"), (5.6, -6.0, 3.4, 1.7, -38, "spike"), (9.0, -8.8, 4.6, 1.6, -30, "umbel"), (8.4, -12.6, 4.6, 1.6, -14, "sorrel"), (4.0, 4.6, 3.8, 1.6, 6, "umbel"), (3.6, 7.2, 3.4, 1.4, 2, "rosette"), (-15.6, -.2, 0, 0, 0, ""), (19.6, -3.6, 4.6, 1.7, -12, "ginger"), (20.0, -.8, 4.6, 1.6, -6, "spike"), (19.8, 2.0, 5.0, 1.6, 2, "rosette")):
        if L: herbs.bed(u, v, L, W, d, k, H, trampled=bad)
    r = random.Random(6)
    for i in range(46): a, d = r.uniform(0, 6.3), 3.6 * math.sqrt(r.random()); u, v = .8 + math.cos(a) * d * 1.15, -7.4 + math.sin(a) * d; stand("shrub_herb", r.choice(herbs.kinds[r.choice(("spike", "rosette", "umbel"))]), u, v, H(u, v) + .03, r.uniform(0, 6), .8, False, (r.choice((-1.35, 1.35)), r.uniform(-.8, .8)))
    prints([(5.4, -13.4), (3.2, -10.2), (.8, -7.6), (-1.4, -4.6), (-3.8, -1.2)], H, 1.05, 4, (.74, .52), "wet_mud", toes=3)  # it walked straight through the beds
    # fences: whole round the garden, burst where the thing came through
    F = lambda pts, **k: hedge_fence([tuple(p) for p in curve(pts, 8)], H, **k); F([(-19.8, -4.8), (-20.8, -6.9), (-24.2, -8.3), (-29, -9.2)], seed=1); F([(-11.8, -13.2), (-6, -13.0), (0, -13.6), (6, -14.4), (12.6, -13.6)], seed=2, gaps=((5.0, -14.2, 1.9),)); F([(-18.1, -2.0), (-18.7, .8), (-20.8, 3.2), (-24.4, 4.6), (-29, 5.0)], seed=3); F([(18.5, -7.1), (19.8, -5.7), (22.8, -5.5), (28, -5.2)], seed=4); F([(16.9, -9.7), (18.8, -11.0), (22.0, -11.3), (28, -11.5)], seed=5); F([(17.2, 4.4), (22, 4.6), (28, 5.4)], seed=6)
    garden_gate(-18.9, -3.4, H, 56, 2.7); garden_gate(17.4, -8.3, H, 48, 2.7, sign=True); b = Build("plank_bridge")
    for q in (-.5, 0, .5): slab(b, (13.4, -6.9 + q, H(13.2, -6.8) + .10), (16.2, -7.7 + q, H(16.4, -7.7) + .10), .54, .10, "wood_pale.plank")
    b.done(walk=True, block=False)
    # trees, tea, bamboo behind, reeds in front
    tree(*P(-3.2, 13.6), H(-3.2, 13.6), 5.6, 2.1, seed=1); tree(*P(15.6, 10.4), H(15.6, 10.4), 5.4, 2.0, "blossom", 2); tree(*P(-21.4, .6), H(-21.4, .6), 5.2, 1.9, "blossom", 5); tree(*P(22.4, 9.6), H(22.4, 9.6), 5.8, 2.2, seed=3); tree(*P(-21.6, -11.6), H(-21.6, -11.6), 5.0, 2.0, seed=6); weeping_willow(10.4, -17.2, H(10.4, -17.2), 5.4, 12); weeping_willow(23.2, -12.7, H(23.2, -12.7), 5.4, 6); banana(*P(-4.6, 11.0), H(-4.6, 11.0), seed=1); banana(*P(-15.8, 11.8), H(-15.8, 11.8), 2.8, seed=2)
    grove = Grove(6, ((.075, .15, .035), (.12, .21, .05), (.19, .28, .07)), 9.5); back = spread(spots(420, 5, lambda U, V, Z: (V > 16.0 + 1.5 * np.sin(U * .4)) & (V < 28), height), 1.15); grove.plant([p[:2] for p in back], H, .8, 1.1); grove.plant([(-22.4, 9.6), (-21.6, 11.4), (-23.4, 12.2), (-20.8, 13.0), (-22.8, 14.4), (20.4, 13.2), (22.0, 12.4), (23.4, 14.0), (18.4, 14.2)], H, .75, 1.0)
    tea_rows(lambda U, V: TEA(U, V) > .55, height, seed=3); rocks = Rocks((.19, .195, .185), .5, 3)
    for u, v, s in ((13.0, -3.4, .5), (16.9, -2.0, .45), (13.4, -10.4, .7), (18.2, -12.6, .8), (14.0, -15.4, .7), (-20.8, -6.6, .8), (-17.0, -13.4, .8), (-12.2, -14.0, .6), (17.8, 7.6, .9), (12.3, -18.5, .5), (20.4, -16.4, .6), (-19.6, 8.6, .7), (1.0, 13.4, .7), (12.4, 14.4, .9)): rocks.group(u, v, H, s, 4)
    draw_well(-16.7, -10.2, H(-16.7, -10.2), -24, 1.1)
    lines_ = lambda U, V: np.min([near(l, U, V)[0] - w for l, w in ((PATH, 1.0), (HOUSE, .8), (TO_SPRING, .6), (TO_CHEST, .5), (TO_BASIN, .7))], axis=0); green = lambda U, V, Z: (lines_(U, V) > .1) & (TEA(U, V) < .2) & (Z > -3.1) & (np.hypot((U + 8.2) / 1.5, V - 5.2) > 3.2) & (np.hypot((U - .8) / 1.15, V + 7.4) > 2.6) & (np.hypot(U - 11.4, V - 3.6) > 3.6)
    tuft(spots(5200, 13, green, height), .30, ((.08, .16, .035), (.13, .21, .05)), 9, 3); tuft(spots(700, 14, green, height), .45, ((.18, .24, .07), (.24, .25, .09)), 8, 5); petals = spots(700, 15, green, height); litter(petals, 4, ((.62, .55, .40), (.60, .36, .40), (.55, .45, .12)), .09, "grass_flowers"); pebbles(spots(700, 16, lambda U, V, Z: np.abs(lines_(U, V)) < .3, height), 3, (.26, .25, .22), .03, .10)
    for u, v in ((15.3, 9.6), (-21.0, -.2)):  # petals under the two blossoming trees, thinner away from the trunk
        litter(spots(420, 17, lambda U, V, Z: np.random.default_rng(2).random(U.shape) < np.exp(-((U - u) / 2.2) ** 2 - ((V - v) / 1.8) ** 2), height, (u - 5, u + 5, v - 4, v + 4)), 6, ((.70, .34, .42), (.78, .50, .55), (.60, .24, .34)), .17, "litter_petals")
    for i, (u, v, z) in enumerate(spread(spots(140, 21, lambda U, V, Z: green(U, V, Z) & ((V > 11) | (np.abs(U) > 16) | (V < -13)), height), 1.8)[:30]): shrub(*P(u, v), z - .05, .45 + .1 * (i % 4), seed=i)
    reeds([P(u, v) for u, v, z in spots(150, 22, lambda U, V, Z: (np.abs(Z + 3.35) < .22) & (vnoise(U * .4, 3, seed=8) > -.2), height)], -3.45, 1.6, seed=3); lotus(*P(20.2, -18.2), -3.32, 1.8, 17, 3, 2); lotus(*P(13.0, -19.0), -3.32, 1.5, 13, 2, 3)
