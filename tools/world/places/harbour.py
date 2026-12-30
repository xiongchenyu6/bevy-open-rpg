"""余杭小港: a small fishing harbour at blue dusk; timber piers, boats ready to leave, nets, wind lamps leaning to the water."""
from props_xianling import *

SIZE, CENTRE, MOODS = (48, 30), (0, 0, 0), ("windlamp",)
LIGHTS = {"windlamp": (((58, 0, 72), 1.9, (.72, .66, .95)), ((.15, .24, .42), 1.15), 0.80)}
ANCHORS = {"spawn": anchor(-19.2, 3.4, 340), "guide": anchor(-12.6, 1.4, 320), "event": anchor(-4.8, 5.6, 120), "elite": anchor(5.8, -5.6, 200, 2.0), "fight1": anchor(-9.4, -5.6, 330, 2.5), "spring": anchor(-15.8, -9.6, 220), "chest": anchor(-10.9, -18.6, 60), "exit": anchor(12.8, -12.8, 330)}
MOVED = {"spawn": (-15.98, -10.92, -20, 1.2), "spring": (-4.88, -18.21, 265, 1.2)}  # on the map, since the painting is done
SEA = -1.25
SHORE = [(-34, -13), (-24, -14.6), (-18.6, -14.4), (-13.0, -12.2), (-8.2, -10.6), (-4.2, -8.0), (-1.4, -4.4), (0.4, -.4), (3.0, 3.4), (6.6, 6.2), (10.6, 8.2), (15.2, 9.2), (20, 10.4), (27, 12.4), (36, 14)]
shore = lambda U: np.interp(U, *zip(*SHORE)) + .7 * vnoise(U * .28, 0, seed=4) + .25 * vnoise(U * .9, 0, seed=5)
LANE = curve([(-32, 7.0), (-25, 5.2), (-19.2, 3.4), (-13, .6), (-9.4, -2.6), (-8.4, -6.0)]); LANE2 = curve([(-12, .6), (-7.6, 3.0), (-3.6, 5.6), (1.4, 7.4), (7, 9.6), (13.6, 11.2), (20, 13)])


def height(U, V):
    d = V - shore(U); n = fbm(U * .12, V * .12, seed=3); Z = SEA - 1.9 + 1.95 * smooth(-4.0, .2, d) + 1.25 * smooth(-.4, 1.5, d) + .25 * n + .06 * fbm(U * .8, V * .8, seed=6) + .055 * np.maximum(d - 3, 0); Z = Z + 1.8 * smooth(10, 17, d) + .22 * np.maximum(d - 15, 0)
    lanes = np.minimum(near(LANE, U, V)[0], near(LANE2, U, V)[0]) - 1.2; Z = Z - .06 * smooth(.4, -.3, lanes)
    for u, v, r_, z in ((-9.4, -5.4, 4.2, .25), (-4.8, 6.0, 2.8, .45), (-15.0, 9.4, 5.0, .95), (-3.4, 12.0, 4.6, 1.1), (-16.2, -9.8, 2.4, .12)): Z = mix(Z, z, smooth(r_ + 2, r_ * .8, np.hypot(U - u, V - v)))
    return Z


H = lookup(height)


def colour(U, V, Z, s):
    n, m = fbm(U * .3, V * .3, seed=31), vnoise(U * 1.8, V * 1.8, seed=33); C = np.array((.075, .105, .045)) * (1 + .2 * m[..., None]) * np.ones(U.shape + (3,)); C = mix(C, np.array((.125, .135, .06)), smooth(-.05, .4, n) * .8); lanes = np.minimum(near(LANE, U, V)[0], near(LANE2, U, V)[0]) - 1.2; yard = np.minimum(np.hypot((U + 9.4) / 1.3, V + 5.0) - 3.8, np.hypot((U + 4.8) / 1.3, V - 5.6) - 2.2)
    C = mix(C, np.array((.215, .175, .125)) * (1 + .2 * m[..., None]), smooth(.55, -.35, np.minimum(lanes, yard) + .5 * n + .3 * m)); beach = smooth(.35, -.10, Z + .25 * n + .06 * m); C = mix(C, np.array((.29, .255, .195)) * (1 + .15 * m[..., None]), beach); wet = smooth(SEA + .55, SEA + .15, Z + .1 * m); C = mix(C, np.array((.12, .11, .095)), wet * .9); return mix(C, np.array((.05, .10, .10)), smooth(SEA - .1, SEA - .8, Z))


def build():
    land(height, colour, lambda U, V, Z: (Z > SEA + .25) & (V < 13.5), .14); water_sheet(SEA, height, (.010, .040, .070), (.06, .13, .15), (.42, .52, .56), 1.0, .14); f = lambda u, v: P(u, v)
    # the piers: a long one out to the fishing boats, a branch, and a landing where the road ends in a ferry stage
    main = [f(-6.6, -7.0), f(-1.2, -8.6), f(5.4, -7.2), f(11.4, -9.6), f(13.4, -14.2)]; pier(main, .28, 2.7, 1, SEA, under=lambda u, v: 2.6 < u < 9.4 and -8.0 < v < -3.0); stage = [f(3.0, -5.6), f(8.6, -5.6)]
    ground("elite_deck", [f(2.4, -8.2), f(9.6, -8.2), f(9.6, -2.8), f(2.4, -2.8)], .27, .16, "wood_grey", "wood_dark"); d = Build("deck_planks"); r = random.Random(3)
    for i in range(26):
        v = -8.2 + 5.4 * (i + .5) / 26; u = 2.3
        while u < 9.6: L = min(9.7 - u, r.uniform(1.6, 3.4)); q = r.uniform(-.012, .012); slab(d, (u + .01, v, .31 + q), (u + L - .02, v, .31 + q), .198, .06, "wood_grey" if r.random() < .7 else "wood_pale"); u += L
    d.done(walk=True, block=False); b = Build("deck_piles")
    for u in (2.4, 4.8, 7.2, 9.6):
        for v in (-8.2, -2.8): top = .32 + (r.uniform(.35, .75) if (u, v) != (4.8, -8.2) else 0); b.tube([(*f(u, v), SEA - 2), (*f(u, v), top)], .15, "wood_grey", 9); b.tube([(*f(u, v), SEA - .4), (*f(u, v), SEA + .25)], .165, "moss", 9, False)
    b.done(); pier([f(-13.4, -9.6), f(-12.6, -14.4), f(-11.6, -16.8)], .02, 1.7, 5, SEA); pier([f(-12.8, -18.4), f(-9.2, -18.4)], .02, 3.2, 6, SEA, name='landing'); pier([f(13.5, 11.0), f(13.8, 7.2), f(17.2, 3.4)], .28, 1.8, 7, SEA)
    # boats
    q = T; fishing_boat(*f(9.4, -.2), SEA + .28, T(12), 8.0, 5.2, seed=1); fishing_boat(*f(5.6, -11.6), SEA + .28, T(188), 7.4, 4.8, seed=2); heel(fishing_boat(*f(18.4, -10.6), SEA + .28, T(64), 7.8, 5.4, seed=3), (*f(18.4, -10.6), SEA), 5, 64); wupeng_boat(*f(-7.8, -15.4), SEA + .06, T(36), 5.8); wupeng_boat(*f(-16.8, -22.8), SEA + .06, T(-8), 5.4); wupeng_boat(*f(19.6, .6), SEA + .06, T(100), 5.4); fishing_boat(*f(.2, -22.6), SEA + .28, T(172), 8.4, 5.6, seed=4); wupeng_boat(*f(22.4, -20.4), SEA + .06, T(20), 5.6)
    shell_boat(-2.8, -4.6, H(-2.8, -4.6) + .25, 52, 4.2, .5); shell_boat(-19.8, -11.6, H(-19.8, -11.6) + .25, -10, 4.0, -.35)
    for p, e in (((6.2, -1.0), (4.8, -2.8)), ((12.6, .6), (9.6, -2.8)), ((8.8, -11.2), (9.6, -8.2)), ((17.0, -13.6), (13.6, -14.0)), ((-10.0, -16.8), (-11.0, -18.2)), ((-14.3, -23.0), (-12.8, -20.0)), ((18.8, 3.0), (17.0, 3.6))): mooring((*f(*p), SEA + (.42 if p[0] < -9 else 1.0)), (*f(*e), .75 if e[1] > -12 else .3), .55)
    # stilt houses round the bay, whitewashed fishermen's houses behind
    stilt_house("stilt_a", *f(9.6, 11.6), 5.6, 4.0, 0, .75, SEA); stilt_house("stilt_b", *f(18.0, 9.2), 5.0, 3.8, -.10, .75, SEA, roof_kind="tile"); stilt_house("stilt_c", *f(23.6, 4.6), 4.6, 3.6, .1, .7, SEA, lit=False); hut("net_store", *f(-3.6, 11.6), 5.2, 3.8, 0, 2.3, 1.6, H(-3.6, 9.8), wall="wood_pale", door=-.4)
    for nm, u, v, w, dd, dr in (("house_a", -14.8, 10.6, 7.0, 4.8, 1.0), ("house_b", -21.4, 14.6, 6.4, 4.8, -.8), ("house_c", 3.2, 17.4, 6.4, 4.8, .6), ("house_d", -7.8, 18.6, 7.0, 5.0, -1.0), ("house_e", 13.8, 18.6, 6.6, 5.0, .8), ("house_f", -23.6, 6.8, 5.0, 4.4, 0)): o = house(nm, 0, 0, w, dd, 0, 2.7, 1.5, door=dr); o.matrix_world = Matrix.Translation((*f(u, v), H(u, v - 2) - .1))
    # nets, racks and gear
    net_rack(*f(-6.8, 1.0), H(-6.8, 1.0), T(18)); net_rack(*f(-13.6, -5.8), H(-13.6, -5.8), T(62), 3.2); fish_rack(*f(-7.8, 7.8), H(-7.8, 7.8), T(8)); fish_rack(*f(-1.4, 8.2), H(-1.4, 8.2), T(-12)); fish_rack(*f(-10.6, 6.0), H(-10.6, 6.0), T(24), 2.4); fish_rack(*f(8.6, -3.5), .31, T(4), 2.2, 1); lift_net(*f(.4, 1.9), H(.4, 1.9), T(-8), .85); lift_net(*f(-17.6, -13.4), H(-17.6, -13.4), T(-76), .9); freight(*f(3.3, -3.9), .31); jars(*f(8.0, -4.7), 3, 1, .31, False); baskets(*f(-3.0, 7.2), H(-3, 7.2), 4, ("fish", "fish", "net")); baskets(*f(-10.6, -8.4), H(-10.6, -8.4), 3, ("fish", "net", "leaf_pale")); cart(*f(-16.6, 5.0), H(-16.6, 5), T(-18), "jars"); tray_rack(-18.0, 8.0, H, 6, 0, heaps=("berry", "root_slice", "fish", "herb_dry", "petal_gold", "berry")); clothesline(*f(-11.4, 11.6), *f(-8.4, 12.4), H(-10, 12), 2.1); table(*f(-5.6, 7.4), H(-5.6, 7.4), .3)
    b = Build("anchor_stone"); 
    with on_ground(b, -12.0, -3.2, H(-12, -3.2), T(30)): b.tube([(0, 0, .12), (1.5, 0, .2)], .07, "iron", 8); b.tube([(-.05 + .5 * abs(math.sin(a)) * .5, math.sin(a) * .6, .12 + .04 * math.cos(a)) for a in (-1.4 + 2.8 * k / 10 for k in range(11))], .06, "iron", 7); b.tube([(1.45, -.4, .2), (1.45, .4, .2)], .05, "wood", 7)
    b.done(); b = Build("rope_coils")
    for u, v, z in ((-5.4, -7.3, .30), (5.0, -7.5, .33), (12.6, -12.4, .30), (-12.6, -17.4, .04)):
        with b.at(*f(u, v), z):
            rope_coil(b, .38, .036, 5, (.8, -.55) if u > 0 else (-.7, -.6))
    b.done()
    herbs = Herbs()
    for u, v, L, k in ((-11.8, 18.0, 5.4, "rosette"), (-11.6, 16.0, 5.0, "ginger")): herbs.bed(u, v, L, 1.4, 4, k, H)
    # lamps lean to the water
    for u, v, z, a, kind in ((-6.4, -8.4, .28, -70, "post"), (1.6, -9.3, .28, -90, "post"), (10.9, -7.7, .28, 40, "post"), (11.7, -14.4, .28, 200, "post"), (-13.9, -12.6, .02, 190, "post"), (16.9, 5.0, .28, -40, "post"), (-3.4, -1.4, None, -38, "pole"), (-16.4, .2, None, -60, "post"), (-9.6, 2.2, None, -60, "post"), (2.4, 6.0, None, -50, "pole"), (-9.0, -19.9, .02, -30, "post")):
        z = H(u, v) if z is None else z; reach, up = (.95, 1.5) if kind == "post" else (2.15, 2.0); wind_lamp(*f(u, v), z, T(a), kind); glow_light(u + reach * math.cos(math.radians(a)), v + reach * math.sin(math.radians(a)), z + up, 95, (1.0, .55, .20), .15)
    # fresh water runs from a rock into a stone trough above the beach
    bamboo_spout(-16.6, -7.7, H, 50, ((-3.0, 1.75), (-1.4, 1.22), (0, .95))); earth_shrine(-21.0, -8.6, H(-21.0, -8.6), -14, 1.15); rocks = Rocks((.16, .165, .165), .4, 5); rocks.group(-19.6, -4.7, H, 1.3, 5)
    for u, v, s in ((-22.0, -16.4, 1.1), (-6.2, -11.8, .7), (-1.2, -6.6, .5), (1.6, 1.6, .7), (5.0, 4.4, .8), (11.4, 7.0, .6), (15.6, 7.2, .8), (21.0, 8.0, .9), (-23.0, -8.6, 1.1), (-21.0, -15.0, .8), (23.4, 15.2, 1.2), (7.8, 16.0, 1.0), (13.2, 14.2, .8)): rocks.group(u, v, H, s, 4)
    for u, v, s in ((16.6, -21.6, 1.7), (18.4, -20.6, 1.0), (15.0, -22.8, .9), (-22.4, -20.8, 1.2), (-21.2, -20.0, .6), (12.6, 1.6, .6), (23.0, -5.2, 1.1)): rocks.put(u, v, SEA - .5, s * 1.5)
    fish_weir([tuple(p) for p in curve([(-5.6, -19.4), (-3.4, -17.0), (-.2, -15.8), (3.2, -15.9), (6.2, -17.0), (7.9, -18.9), (7.3, -20.8), (5.6, -20.6)], 6)], SEA, .85, 8)
    pulled_rope((12.0, -14.9), .55, (9.9, -17.4), SEA, 1); pulled_rope((-9.1, -20.0), .30, (-6.7, -21.9), SEA, 2); pulled_rope((17.9, 2.5), .55, (15.3, .4), SEA, 3)  # something below draws on the lines
    b = Build("floats")
    for i, (u, v) in enumerate(along([tuple(p) for p in curve([(12.4, -21.4), (13.4, -19.0), (16.0, -17.8), (19.4, -16.4), (22.4, -13.6)], 6)], .62)):
        with b.at(*f(u, v), SEA + .03): b.blob(.13, "straw" if i % 4 else "cloth_red", .8, .1, 1)
    b.done(block=False)
    tree(*f(-18.6, 11.6), H(-18.6, 11.6), 5.6, 2.1, seed=1); tree(*f(-1.0, 15.0), H(-1, 15), 5.2, 2.0, seed=2); tree(*f(19.6, 16.4), H(19.6, 16.4), 5.8, 2.3, seed=3); weeping_willow(-21.8, -.8, H(-21.8, -.8), 5.8, 12); weeping_willow(4.6, 9.6, H(4.6, 9.6), 5.4, 7); tree(*f(-13.4, 17.6), H(-13.4, 17.6), 6.0, 2.3, seed=7); banana(*f(-19.8, 9.6), H(-19.8, 9.6), seed=1); banana(*f(-.6, 12.6), H(-.6, 12.6), 2.7, seed=2)
    grove = Grove(8, ((.05, .11, .035), (.08, .15, .04), (.12, .19, .05)), 9.0); grove.plant([p[:2] for p in spread(spots(260, 5, lambda U, V, Z: (V > 21.5 - .1 * np.abs(U)) & (V < 31), height), 1.3)], H, .8, 1.1)
    green = lambda U, V, Z: (np.minimum(near(LANE, U, V)[0], near(LANE2, U, V)[0]) > 1.4) & (Z > .15) & (np.hypot((U + 9.4) / 1.3, V + 5.0) > 4.0) & (np.hypot((U + 4.8) / 1.3, V - 5.6) > 2.6); tuft(spots(3400, 13, green, height), .34, ((.06, .10, .035), (.12, .14, .05)), 9, 3); tuft(spots(520, 14, lambda U, V, Z: (Z > SEA + .5) & (Z < .2), height), .5, ((.12, .15, .06), (.20, .19, .09)), 8, 5); pebbles(spots(2600, 16, lambda U, V, Z: (Z > SEA - .1) & (Z < SEA + .9), height), 3, (.24, .22, .19), .03, .13)
    for i, (u, v, z) in enumerate(spread(spots(120, 21, lambda U, V, Z: green(U, V, Z) & ((V > 13) | (U < -19)), height), 1.8)[:24]): shrub(*P(u, v), z - .05, .5 + .1 * (i % 4), seed=i)
    reeds([P(u, v) for u, v, z in spots(170, 22, lambda U, V, Z: (np.abs(Z - SEA) < .22) & (vnoise(U * .3, V * .3, seed=8) > .15) & (np.hypot(U - 2.6, V - 1.4) > 2.6) & (np.hypot(U + 17.2, V + 15.0) > 2.4), height)], SEA - .1, 1.6, seed=3); driftwood([(-7.4, -9.6, 20, 2.0), (3.2, 1.2, 40, 1.6)], H, 2); prints([(-12.4, -7.6), (-10.4, -6.0), (-8.0, -6.4)], H, .62, 3, material="sand_dark")
