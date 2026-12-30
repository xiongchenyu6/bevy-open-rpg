"""破庙妖门: a burnt temple on its terrace; the demon gate stands open where the altar was, black prints lead out of it."""
from props_xianling import *

SIZE, CENTRE, MOODS = (48, 30), (0, 0, 0), ("ember",)
LIGHTS = {"ember": (((48, 0, -58), 1.7, (.55, .64, 1.0)), ((.17, .16, .27), 1.0), 1.0)}
ANCHORS = {"spawn": (0.0, -10.2, 90, 1.2), "boss": (0.0, 3.6, 270, 2.0)}
MOVED = {"spawn": (0, -10.2, 120, 1.2)}  # on the map, since the painting is done
W = lambda U, V: ((U - V) * S2, (U + V) * S2)
EAST, SOUTH = 10.6, -12.4   # edges of the terrace


def height(U, V):
    X, Y = W(U, V); n = fbm(X * .13, Y * .13, seed=3); m = fbm(X * .7, Y * .7, seed=4); out = np.maximum(X - EAST, SOUTH - Y); hill = np.maximum(-12.5 - X, Y - 20.5)
    low = -2.3 - .10 * np.maximum(out, 0) + .7 * n + .15 * m; k = smooth(-.25, .05, out); Z = mix(.10 * m * smooth(3, 9, np.maximum(np.abs(X), np.abs(Y + 1))), low, k); Z = Z + smooth(0, 5, hill) * (1.6 + .9 * n) + .16 * np.maximum(hill - 4, 0)
    road = smooth(2.6, 1.4, np.abs(X - .5 * np.sin(Y * .3))) * (Y < SOUTH); return mix(Z, -2.3 - .10 * np.maximum(out, 0) + .05 * m, road)


H = lookup(height)


def colour(U, V, Z, s):
    X, Y = W(U, V); n, m = fbm(U * .33, V * .33, seed=31), vnoise(U * 1.7, V * 1.7, seed=33); C = np.array((.125, .116, .104)) * (1 + .25 * m[..., None]) * np.ones(U.shape + (3,)); C = mix(C, np.array((.072, .122, .074)), smooth(-.25, .25, n + .3 * m) * .9); C = mix(C, np.array((.058, .080, .078)), smooth(.1, .5, -n + .2 * m) * .7)
    burn = smooth(9.5, 2, np.hypot((X) / 1.2, Y - 12) + 2.5 * n); C = mix(C, np.array((.030, .026, .026)), burn * .8); road = smooth(2.3, 1.1, np.abs(X - .5 * np.sin(Y * .3)) + .5 * n) * (Y < SOUTH); return mix(C, np.array((.15, .115, .08)), road)


def build():
    def walk(U, V, Z): X, Y = W(U, V); return (X > -10.4) & (X < EAST - .5) & (Y < 9.4) & (Y > -19) & ((Y > SOUTH + .3) | (np.abs(X) < 2.2))
    land(height, colour, walk, .16); wall = lambda name, a, b_, z0, z1: ground(name, [a, (b_[0], a[1]), b_, (a[0], b_[1])], z1, z1 - z0, "stone_pale.slab")
    ground("terrace_e", [(EAST - .5, SOUTH + .3), (EAST + .15, SOUTH + .3), (EAST + .15, 24), (EAST - .5, 24)], .10, 3.2, "stone_pale.slab"); ground("terrace_s", [(-14.5, SOUTH - .15), (-2.7, SOUTH - .15), (-2.7, SOUTH + .5), (-14.5, SOUTH + .5)], .11, 3.2, "stone_pale.slab"); ground("terrace_s2", [(2.7, SOUTH - .15), (EAST + .18, SOUTH - .15), (EAST + .18, SOUTH + .5), (2.7, SOUTH + .5)], .115, 3.2, "stone_pale.slab")
    grand_stair(0, SOUTH + .3, 0, 4.3, 9, .10, .257, .52, .5, 2); xy = lambda x, y: (x, y); court = [(-10.2, SOUTH + .5), (EAST - .5, SOUTH + .5), (EAST - .5, 9.8), (-10.2, 9.8)]
    centre = lambda x, y: math.hypot(x, y + .5) < 7.6
    paving(court, None, .05, 1.05, 4, "stone", .13, fit=xy, burnt=((2.4, 8.6, 2.6), (-3.8, 6.0, 1.9), (4.8, 3.2, 1.7), (-5.6, -2.6, 2.0), (3.4, -6.0, 1.7), (0, 10.2, 2.2), (-.6, -10.6, 1.6))); dais(*((0 - .5) * S2, (-.5 - 0) * S2), -.02, (3.3,), "moon_plate", "stone_pale", .10); b = Build("moon_plate_inlay")
    with b.at(0, -.5, .085):
        for q in (3.0, 2.86, 1.9): b.tube([(math.cos(k * math.tau / 72) * q, math.sin(k * math.tau / 72) * q, 0) for k in range(73)], .035, "stone_dark", 5, False)
        for k in range(16): a = k * math.tau / 16; b.tube([(math.cos(a) * 1.95, math.sin(a) * 1.95, 0), (math.cos(a) * 2.8, math.sin(a) * 2.8, 0)], .03, "stone_dark", 5)
    b.done(walk=False, block=False)
    # the hall, the gate of fire in its open middle
    hall_ruin(0, 15.4, 15.0, 7.2, 1.15, 4.3, 2.9, 0, (-1, -.22), 6, 3, 5); broken_wall((-8.0, 19.4), (8.0, 19.4), 4.2, 1.15, .45, 7, .3); broken_wall((-8.0, 12.0), (-8.0, 19.4), 3.9, 1.15, .45, 8, .5); broken_wall((8.0, 14.6), (8.0, 19.4), 2.0, 1.15, .45, 9, .2)
    u, v = (1.6 + 15.4) * S2, (15.4 - 1.6) * S2; portal(u, v, 1.15 + 2.75, 2.75, -28, seed=4, frame="char", name="demon_gate"); dem = Build("demon_roots"); r = random.Random(4)
    for i in range(17):  # scorched roots crawl out of it over floor and steps
        a = math.radians(-160 + 140 * i / 16 + r.uniform(-6, 6)) ; L = r.uniform(1.8, 4.2); p = [Vector((1.6 + math.cos(a) * L * t, 14.9 + math.sin(a) * L * t * .75 - .3, 1.2 + .22 * math.sin(t * 7 + i) * (1 - t))) for t in (k / 7 for k in range(8))]; dem.tube([(q.x + .25 * math.sin(k * 1.4 + i), q.y, max(q.z, 1.19)) for k, q in enumerate(p)], [.16 * (1 - k / 8) + .02 for k in range(8)], "char", 6)
        if i % 3 == 0: dem.tube([(q.x + .25 * math.sin(k * 1.4 + i), q.y - .02, max(q.z, 1.19) + .15 * (1 - k / 8)) for k, q in enumerate(p[:6])], .022, "ember_glow", 4)
    dem.done(block=False); glow_light(u - .5, v - 2.4, 3.6, 760, (1.0, .22, .06), 1.2); glow_light(-2, 0, 5.0, 160, (1.0, .30, .12), 2.0)
    fissures(((.6, 13.5, 250, 2.4), (2.4, 13.4, 272, 2.2), (4.0, 13.5, 300, 2.5)), lambda x, y: 1.175, 3, .12)  # the floor cracks open before the gate, and on below in the court
    fissures(((-3.3, 10.2, 252, 6.4), (2.4, 10.2, 268, 6.8), (2.3, 5.4, 322, 4.4), (-4.6, 6.0, 215, 3.0)), lambda x, y: .105, 6, .13)
    # court: burner, bell, fallen roofs, stelae
    f = lambda x, y: ((x + y) * S2, (y - x) * S2); brazier(*f(-6.4, 7.2), .06, 1.5); glow_light(*f(-6.4, 7.0), 3.2, 260, (1.0, .48, .16), .5); brazier(*f(7.4, 7.4), .62, 1.25, 2.5, False, 1.42); bronze_ring(*f(4.4, 6.4), .07, .8, 12)
    fallen_bell(*f(-8.4, 2.4), .86, -1.48, 1.05); stone_pagoda(*f(-9.2, -5.6), 0, 0, 4, 1.25, .05); stele(*f(8.7, -2.6), .02, 38, 2.2, -.08, mark="plain"); stele(*f(8.6, -6.2), .02, 40, 1.9, .16, mark="plain"); stone_lantern(-4.6, -11.2, .1, 1.2); stone_lantern(4.6, -11.2, .1, 1.2)
    # temple gate: two piers, the leaf hanging, its roof on the ground
    b = Build("shanmen")
    for q, hh in ((-1, 3.9), (1, 2.5)):
        x = q * 3.4; b.box(x - .55, SOUTH + .25, .05, x + .55, SOUTH + 1.05, hh, "plaster"); b.box(x - .65, SOUTH + .15, .05, x + .65, SOUTH + 1.15, .6, "stone.block"); b.box(x - .5, SOUTH + .3, hh, x + .5, SOUTH + 1.0, hh + .12, "stone_dark.brick")
        b.tube([(q * 2.6, SOUTH + .65, .05), (q * 2.6, SOUTH + .65, 3.4 if q < 0 else 1.5)], .16, "vermilion", 10)
    b.beam((-3.6, SOUTH + .65, 3.3), (1.0, SOUTH + .5, 2.3), .2, .3, "char"); b.box(-2.4, SOUTH + .55, .1, -1.55, SOUTH + .68, 2.6, "vermilion")
    with b.at(-3.4, SOUTH + .65, 3.95): first = len(b.f); roof(b, 2.0, 1.7, 0, .75, gable=.2, lift=.3); decay(b, first, [], .12, .8, 2)
    with b.at(1.4, SOUTH + 1.6, .12, .5, 1, 1.45): b.box(-.55, -.05, 0, .55, .05, 2.4, "vermilion")
    b.done(); broken_wall((-14.4, SOUTH + .65), (-4.0, SOUTH + .65), 2.6, .08, .36, 11, .3); broken_wall((4.0, SOUTH + .65), (7.6, SOUTH + .65), 1.3, .08, .36, 12, .2)
    roof_wreck(5.6, -9.4, .1, 3.6, 2.6, .5, .12, .10, .7, 3, .15)
    # west gallery, half down
    broken_wall((-13.6, -6.5), (-13.6, 9.6), 3.3, 0, .4, 14, .35); b = Build("gallery")
    for i in range(7):
        y = -6.0 + i * 2.5; q = (3.1, 3.1, 1.3, .7, 3.1, 3.1, 3.1)[i]; b.tube([(-11.0, y, 0), (-11.0, y, q)], .13, "vermilion" if q > 3 else "char", 10); b.box(-11.22, y - .22, 0, -10.78, y + .22, .14, "stone_pale")
    b.box(-11.08, 4.0, 2.75, -10.92, 9.2, 3.0, "vermilion"); b.beam((-11, -3.5, 2.9), (-11, -.6, .2), .16, .24, "char")
    with b.at(-12.3, 6.6, 3.0, math.pi / 2): first = len(b.f); roof(b, 6.4, 3.9, 0, 1.0, gable=0, lift=.1); decay(b, first, [], .20, 1.2, 6); rafters(b, 6.0, 3.4, 0, .95, .5, 3)
    with b.at(-12.3, -5.0, 3.0, math.pi / 2): first = len(b.f); roof(b, 3.2, 3.9, 0, 1.0, gable=0, lift=.1); decay(b, first, [], .26, 1.0, 8); rafters(b, 2.8, 3.4, 0, .95, .5, 5)
    b.done(); roof_wreck(-11.6, .8, .1, 4.4, 3.2, math.pi / 2 + .12, .30, -.10, .9, 9, .1)
    # what burned and what walked out
    line = [(1.2, 11.0), (.5, 7.0), (-1.4, 3.0), (-.8, -2.0), (.6, -6.0), (.2, -10.4), (.1, -11.6)]; prints([f(*p) for p in line], lambda *_: .085, 1.25, 3, (.98, .66), "soot", toes=3)
    G = lambda u, v: max(H(u, v), .06 if -10.2 < (u - v) * S2 < EAST and SOUTH < (u + v) * S2 < 9.8 else -9); G2 = lambda u, v: max(G(u, v), 1.15 if abs((u - v) * S2) < 8.6 and 10.6 < (u + v) * S2 < 20 else -9)
    rubble([(*f(-10.6, 1.0), 2.4, 260), (*f(5.8, -9.2), 2.0, 170), (*f(5.8, 16.6), 2.4, 320), (*f(4.6, 12.6), 1.6, 130), (*f(-2.6, 12.4), 1.2, 60), (*f(-12.2, -3.0), 1.6, 120), (*f(-8.6, 8.6), 1.3, 80), (*f(3.6, -11.2), 1.0, 60), (*f(8.6, 12.0), 1.6, 120)], G2, 5); rubble([(*f(8.6, 5.0), 1.4, 90)], G2, 6, block=True); b = Build("fallen_beams")
    for x0, y0, a, L, z in ((-9.0, -.6, .4, 3.6, .2), (6.4, 9.0, 2.2, 3.0, .2), (4.6, 17.0, .3, 4.2, 1.6), (6.6, 14.2, 1.1, 3.6, 1.5), (-9.4, 5.6, 1.9, 2.4, .2), (7.4, -8.2, 2.7, 2.8, .4)):
        with b.at(x0, y0, z, a, 1, 0, .06): b.tube([(-L / 2, 0, 0), (L / 2, 0, 0)], .17, "char" if L > 3 else "vermilion", 10)
    b.done()
    # lower slope: moon corridor stump, pines, burnt trees
    zg = -2.3; o = moon_gate(0, 0, 0, 4.0, 3.0, 1.15); o.matrix_world = Matrix.Translation((.2, -20.2, zg)); broken_wall((2.2, -20.2), (8.6, -20.2), 2.7, zg, .36, 21, .2); broken_wall((-9.4, -20.2), (-1.8, -20.2), 2.9, zg, .36, 22, .35)
    rocks = Rocks((.12, .125, .14), .4, 8); r = random.Random(9)
    for x, y, s in ((13.0, -9.0, 1.2), (12.6, -1.0, .9), (13.2, 5.4, 1.3), (16.5, -5.0, 1.5), (4.6, -15.2, .9), (-5.4, -15.4, 1.1), (-10.6, -15.6, .8), (18.6, 2.0, 1.2), (9.8, -17.2, 1.2), (14.0, 12.4, 1.1), (-15.8, 12.6, 1.4), (-16.6, 2.0, 1.2), (-16.4, -4.4, .9), (20.0, -10.0, 1.4), (5.0, -23.0, 1.0)): rocks.group(*f(x, y), H, s, 4)
    pines = [pine_mesh(6.4, i, ((.030, .070, .052), (.046, .096, .070), (.068, .122, .092)), ((.12, .20, .30), (.19, .29, .41))) for i in range(3)]
    for x, y, k in ((17.6, -5.0, 300), (18.0, 5.0, 300), (18.0, 15.0, 340), (9.0, -19.5, 260), (-7.0, -24.0, 260), (-18.5, -4.0, 300), (-19.0, 7.0, 340), (-17.5, 17.5, 380), (-5.0, 26.5, 340), (8.5, 27.0, 340)): glow_light(*f(x, y), 8.4, k, (.34, .55, 1.0), 2.6)  # moon on the wood: the ruin lies in it like an island
    bare = [dead_tree_mesh(6.5, i) for i in range(4)]
    for i, (x, y, s) in enumerate(((15.4, 1.6, .95), (17.2, 8.8, 1.1), (16.4, -9.6, .7), (12.6, 17.0, 1.1), (18.0, 15.6, 1.0), (-17.4, 7.0, 1.1), (-18.2, -1.2, 1.0), (-15.8, 17.6, 1.2), (-9.6, 23.4, 1.2), (-2.0, 24.4, 1.1), (6.0, 24.6, 1.2), (12.4, 23.0, 1.1), (-20.5, 12.5, 1.2), (-20.8, 4.0, 1.0), (22.0, 4.0, .9), (-12.4, -21.4, .75), (-15.6, 23.2, 1.2), (14.4, -13.0, .8), (20.6, -6.4, .85), (20.8, 10.6, 1.1), (15.4, 11.6, .9), (22.6, 14.0, 1.0), (-22.4, 8.4, 1.1), (-19.0, 16.6, 1.2), (-13.0, 21.0, 1.1), (-23.0, -1.6, .8), (-17.4, -12.6, .8), (3.0, 27.4, 1.2), (9.4, 27.0, 1.1), (17.6, 20.4, 1.1), (8.0, -26.6, .7), (13.6, -21.4, .62))): stand("tree", pines[i % 3], *f(x, y), H(*f(x, y)) - .15, i * 1.7, s)
    for i, (x, y, s) in enumerate(((-15.6, -8.2, .9), (12.8, -5.0, .62), (13.6, 9.0, .8), (-12.6, 11.6, .95), (9.8, 21.6, 1.0), (-7.0, -17.0, .7), (17.6, -14.2, .6))): stand("tree_dead", bare[i % 4], *f(x, y), H(*f(x, y)) - .1, i * 2.1, s)
    wild = lambda U, V, Z: (lambda X, Y: ((X > EAST + .4) | (Y < SOUTH - .4) | (X < -10.6) | (Y > 20.4)) & ~((np.abs(X) < 2.6) & (Y < SOUTH)))(*W(U, V)); tuft(spots(6500, 13, wild, height), .42, ((.05, .075, .028), (.11, .11, .045), (.16, .13, .06)), 9, 3); joints = spots(420, 14, lambda U, V, Z: (lambda X, Y: (np.abs(X) < 10) & (Y > SOUTH + .6) & (Y < 9.6) & (np.hypot(X, Y + .5) > 5.5))(*W(U, V)), lambda U, V: 0 * U + .05); tuft(joints, .26, ((.06, .09, .03), (.12, .12, .05)), 7, 4)
    ferns = [fern_mesh(i, .9, ((.045, .085, .03), (.08, .12, .045))) for i in range(3)]; litter(spots(2400, 15, lambda U, V, Z: wild(U, V, Z) | (np.random.default_rng(1).random(U.shape) < .3), lambda U, V: np.maximum(height(U, V), np.where(np.abs(W(U, V)[0]) < 10.2, .06, -9) * 1.0 + np.where((W(U, V)[1] > SOUTH) & (W(U, V)[1] < 9.8), 0, -99))), 2)
    for i, (u, v, z) in enumerate(spread(spots(700, 11, wild, height), .9)[:300]): stand("shrub_fern", ferns[i % 3], u, v, z, i * 1.3, .5 + .7 * ((i * 37) % 10) / 10, False)
    for i, (u, v, z) in enumerate(spread(spots(260, 21, lambda U, V, Z: wild(U, V, Z) & (fbm(U * .3, V * .3, seed=44) > .05), height), 1.7)[:46]): shrub(*P(u, v), z - .1, .5 + .1 * (i % 5), seed=i)
    b = Build("fallen_trunk")
    for x, y, a, L in ((14.8, -7.4, .5, 5.0), (17.4, 5.4, 2.1, 4.4), (-14.8, -12.4, .3, 4.0), (4.6, -18.4, .2, 3.6)): b.tube([Vector((x + math.cos(a) * L * t, y + math.sin(a) * L * t, H(*f(x + math.cos(a) * L * t, y + math.sin(a) * L * t)) + .18)) for t in (0, .33, .66, 1)], [.26, .23, .2, .15], "bark", 10)
    b.done(); vines([(*f(EAST + .1, y), .12) for y in (-9.4, -8.8, -3.6, -3.0, -2.6, 2.2, 6.6, 7.2)] + [(*f(x, SOUTH - .15), .12) for x in (-9.6, -9.0, -5.4, 5.0, 8.4, 9.0)], 1.7, 5)
    blocker(0, 14.6, 17.4, 10.0, 0, 4, 0)
