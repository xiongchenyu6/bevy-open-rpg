"""水月洞天: cavern of still pools; a stair from the outer gate, the vow array on its dais, a moon shrine on an island."""
from props_xianling import *

SIZE, CENTRE, MOODS = (48, 30), (0, 0, 0), ("vow", "tide")
LIGHTS = {"vow": (((36, 0, -40), 1.35, (.62, .74, 1.0)), ((.13, .17, .29), 1.0), 0.95), "tide": (((30, 0, -20), 1.35, (.60, 1.0, .92)), ((.07, .25, .27), 1.05), 0.95)}
ANCHORS = {"spawn": anchor(-14.6, 5.4, 300), "guide": anchor(-10.2, .6, 20), "spring": anchor(-4.6, 7.0, 90), "elite": anchor(1.2, -1.6, 230, 2.5), "story": anchor(4.4, 1.6, 225), "rest": anchor(-15.4, -7.6, 150), "fight1": anchor(-5.0, -10.4, 40, 2.5),
           "event": anchor(14.6, -6.4, 40), "exit": anchor(20.4, 1.2, 30), "chest": anchor(7.1, -12.6, 200),
           "sleep1": anchor(2.5, 2.4, 156), "sleep2": anchor(.7, 2.7, 358), "sleep3": anchor(-.8, 2.0, 191), "sleep4": anchor(-2.2, 1.0, 62), "sleep5": anchor(-2.9, -.7, 272),  # five boatmen asleep inside the sunken ring, feet towards the angle
           "puzzle1": anchor(-8.7, -.9, 90), "puzzle2": anchor(9.9, -4.6, 90), "puzzle3": anchor(2.0, -11.0, 90), "puzzle4": anchor(-4.1, -9.4, 90)}
RIM = [(-34, -10), (-27, -2), (-22.5, 4.5), (-19.0, 10.5), (-14, 13.6), (-9.6, 14.4), (-6.4, 13.6), (-4.8, 15.2), (-2.4, 15.2), (-.6, 13.4), (6, 14.2), (13, 14.4), (17.6, 12.0), (21.2, 7.2), (24.6, 2.4), (29, -4), (35, -12)]
FLOOR = islands([(1.2, -1.6, 6.6, 6.2, .85), (-9.8, .4, 5.0, 3.6, .80), (-14.6, 4.6, 4.2, 3.6, .85), (-16.0, -7.8, 5.6, 4.0, .85), (-10.6, -8.6, 4.0, 2.4, .75), (-4.8, -10.6, 6.0, 4.0, .80), (-4.4, 7.2, 3.6, 2.4, .80), (-1.6, 3.8, 3.4, 2.2, .8), (9.0, 4.0, 2.6, 2.0, .85), (10.3, 6.0, 2.7, 2.1, .90), (12.4, 8.6, 4.8, 4.0, .95),
                 (14.8, -6.4, 5.2, 3.8, .85), (8.6, -4.4, 3.6, 2.4, .75), (19.8, .6, 4.0, 4.0, .95), (22.0, 4.2, 3.2, 2.6, 1.0), (-13.2, -13.4, 4.0, 1.8, .45), (14.0, -13.6, 4.4, 1.6, .4), (17.6, -3.0, 3.6, 2.4, .8), (7.4, -12.4, 3.8, 2.4, .7), (2.0, -11.6, 3.0, 1.7, .7), (-22, -14, 4.0, 5.0, 1.2), (23, -13.5, 4.2, 4.6, 1.2)], -1.3, .34, 7, .42)
rim = lambda U: np.interp(U, *zip(*RIM)); FALLS = ((-9.6, 1.5), (3.8, 1.7), (13.2, 1.9)); LIP = lambda U: -18.0 + 1.2 * vnoise(U * .17, 0, seed=5) + .5 * vnoise(U * .6, 0, seed=6)


def height(U, V):
    Z = FLOOR(U, V); q = (Z + .06 * vnoise(U * .9, V * .9, seed=2)) / .34; Z = np.where(Z > -.7, .34 * (np.floor(q) + smooth(.62, .97, q - np.floor(q))) + .10 + .03 * vnoise(U * 2.2, V * 2.2, seed=12), Z); lip = LIP(U); low = V < lip
    front = islands([(-10, -26.5, 6.5, 2.6, -1.2), (-21, -26, 6, 5.5, .1), (7, -27.5, 6.5, 2.4, -1.3), (15.5, -25, 5, 2.4, -1.1), (23.5, -27, 5, 6, .2)], -4.2, .4, 17, .4)(U, V)
    spill = np.max([smooth(w * .75, w * .5, np.abs(U - c)) for c, w in FALLS], axis=0) * smooth(3.4, 2.2, V - lip); Z = mix(Z, np.minimum(Z, -.8), spill); Z = mix(front, np.maximum(Z, -1.3), smooth(-.5, .1, V - lip)); Z = np.where(V - rim(U) > -1.5, np.maximum(Z, -1.3 + 1.9 * smooth(-1.4, .2, V - rim(U))), Z); return Z + 9 * smooth(1.6, 2.6, V - rim(U))


H = lookup(height)


def colour(U, V, Z, s):
    n, m = fbm(U * .35, V * .35, seed=31), vnoise(U * 1.9, V * 1.9, seed=33); C = np.array((.150, .165, .185)) * (1 + .22 * m[..., None]); C = mix(C, np.array((.26, .27, .25)), smooth(.05, .5, n) * .7); C = mix(C, np.array((.075, .085, .105)), smooth(.1, .5, -n) * .6)
    C = mix(C, np.array((.055, .13, .085)), smooth(.12, .5, vnoise(U * .5, V * .5, seed=36) + .3 * m) * .55); C = mix(C, np.array((.10, .15, .16)), smooth(.55, .15, Z)); C = mix(C, np.array((.07, .08, .10)), smooth(.9, 1.6, s) * .6); return mix(C, np.array((.04, .15, .15)), smooth(.02, -.8, Z))


def build():
    land(height, colour, lambda U, V, Z: (Z > .28) & (V < rim(U) - 1.0) & (V > LIP(U) + .8), .14)
    water_sheet(0, height, (.008, .070, .085), (.05, .24, .23), (.42, .62, .60), 1.3, .14, keep=lambda U, V: V > LIP(U) + .15 - .75 * np.any([np.abs(U - c) < w * .5 for c, w in FALLS], axis=0)); water_sheet(-1.9, height, (.008, .050, .070), (.04, .18, .19), (.40, .58, .58), 1.2, .14, name="water_low", keep=lambda U, V: V < LIP(U) + .9)
    cliff(RIM, -1.6, lambda s: 10.5, CAVE_ROCK, .12, .10, 1.25, 3.0, 5)
    b = Build("dark_beyond"); b.add([(*P(u, 21), z) for u, z in ((-60, 9), (60, 9), (60, 60), (-60, 60))], [(0, 1, 2, 3), (3, 2, 1, 0)], "stone_dark"); b.done(block=False)  # what still water mirrors above the picture
    rocks = Rocks((.125, .145, .17), .22, 6); drips = Drips(4)
    # the low pool's ledge and its small falls
    lip = [(u, float(LIP(u)) - .95) for u in np.arange(-29, 29.1, 1.0)]; us = np.interp(np.arange(0, 80, .25), np.append(0, np.cumsum(np.hypot(*np.diff(np.array(lip), axis=0).T))), [p[0] for p in lip])
    edge = cliff(lip, -4.4, lambda s: min([.55 + .35 * float(vnoise(s * .35, 0, seed=3))] + [-.45 for c, w in FALLS if abs(us[min(319, int(s / .25))] - c) < w * .62]), (.125, .145, .17), .25, .12, .62, .8, 9, "ledge")
    co = np.empty(len(edge.data.vertices) * 3, np.float32); edge.data.vertices.foreach_get("co", co); co = co.reshape(-1, 3); over = np.any([np.abs((co[:, 0] + co[:, 1]) * .70711 - c) < w * .57 for c, w in FALLS], axis=0) & (co[:, 2] > -.12); co[over, 2] = -.12; edge.data.vertices.foreach_set("co", co.ravel()); edge.data.update()  # nothing of the ledge stands in the spillways
    shoulder = Rocks((.125, .145, .17), .22, 9)
    for u, w in FALLS:
        v = float(LIP(u)) - .5; waterfall(u, v, -1.92, .01, w, .75)
        for side, s in ((-1, .36), (1, .42)): shoulder.put(u + side * (w * .5 + .16), v + .10, -.16, s); shoulder.put(u + side * (w * .5 + .50), v + .38, -.10, s * .8)
    for u, v, s in ((-26, -18.4, 1.2), (-17.0, -18.8, .8), (-6.6, -18.6, .7), (-1.2, -18.9, 1.0), (7.4, -18.8, .9), (17.6, -18.4, 1.1), (25.0, -18.0, 1.3)): rocks.group(u, float(LIP(u)) - 1.4, -2.0, s, 3)
    # way in: worn stairs down from the outer gate
    path_steps([(-19.4, 13.4, 5.2), (-17.6, 10.4, 3.5), (-16.0, 7.6, 1.5), (-15.2, 6.0, .92)], 3.2, "stone", 3, .40, depth=5.0)
    flagstones(along([(-14.6, 4.6), (-12.9, 2.6)], 1.0) + along([(17.8, -1.0), (19.4, .6), (20.2, 1.8)], .95) + along([(-13.2, -5.4), (-10.8, -7.6)], 1.05), H, .56, 4, "stone"); stone_lantern(*P(-13.0, 7.4), H(-13.0, 7.4), 1.15); stone_lantern(*P(-17.4, 4.0), H(-17.4, 4.0), 1.15)
    for u, v, z, s in ((-20.6, 11.0, 2.4, 1.6), (-19.6, 8.6, 1.4, 1.4), (-18.3, 6.4, .9, 1.1), (-15.6, 11.2, 2.2, 1.5), (-13.8, 9.2, 1.0, 1.2)): rocks.put(u, v, z - .7, s, True)
    # the great round court the pools have drowned: what is left of its floor on the islands, with moons let into it
    sunken_court(1.2, -1.6, 7.0, 12.8, H, 4, 4, .55, .55, (8.25, 11.1))
    for deg, phase, q in ((176, .25, 9.9), (236, 1, 9.4), (275, .75, 9.4), (341, .5, 9.2)): a = math.radians(deg); moon_inlay(1.2 + q * math.cos(a), -1.6 + q * math.sin(a), H, .66, phase)
    # the array
    dais(1.2, -1.6, .82, (5.6, 5.1)); array(1.2, -1.6, 1.10, 4.55, "moonglow", "stone", .3, 3, broken=.32); glow_light(1.2, -1.6, 2.6, 130, (.35, .75, 1.0), 1.5)
    for i in range(6):  # moon pillars around it, two of them down
        a = math.radians(22 + 60 * i); u, v = 1.2 + 5.3 * math.cos(a), -1.6 + 5.3 * math.sin(a); 
        if i in (3, 4, 5): b = Build("pillar"); q = (.9, .55, .75)[i - 3]; f = 1
        else: b = Build("pillar"); q = 2.5; f = 0
        with on_ground(b, u, v, .95): b.lathe([(.38, -.4), (.38, .16), (.27, .22), (.25, q), (.30, q + .06), (.34, q + .16)] if not f else [(.38, -.4), (.38, .16), (.27, .22)], "stone_pale", 12); f and broken_column(b, .25, .2, q + .1, i, .5)
        if not f:
            with on_ground(b, u, v, .95 + q + .55, T(0)): moon_disc(b, .30, (.5, 1, .5)[i], "moonglow")
        b.done()
    b = Build("fallen_pillar")
    for (u, v, a, L) in ((-4.4, -4.6, 25, 1.9), (2.4, -8.0, 160, 1.5)):
        with on_ground(b, u, v, H(u, v) + .22, T(a)): fallen_column(b, .25, round(L / .5), round(L), .5)
    b.done()
    # shrine island
    pavilion("shrine_hall", 13.0, 9.0, H(12.4, 8.0) - .05, 3.6, 3.6, 2.8, 0, .5); altar(13.2, 9.4, H(12.4, 8.0) + .45, 0); u0, v0, u1, v1 = 4.6, 1.8, 8.0, 3.6
    b = Build("slab_bridge")
    for q in (-.62, 0, .62): slab(b, (6.0 + q * .5, 1.0 - q, .92), (8.6 + q * .5, 3.6 - q, .92 + .02 * q), .64, .28, "stone_pale")
    b.done(walk=True, block=False); stone_lantern(*P(8.2, 6.2), H(8.2, 6.2), 1.0); stone_lantern(*P(16.4, 5.4), H(16.4, 5.4), 1.0)
    # crossings
    for i, line in enumerate(([(-13.6, 3.4), (-11.8, 2.0)], [(-6.4, .4), (-4.4, -.4)], [(-4.6, 5.2), (-3.4, 4.4)], [(-12.0, -2.2), (-13.0, -5.0)], [(-8.0, -7.4), (-7.0, -8.6)], [(-1.8, -7.0), (-2.6, -8.4)], [(6.6, -3.6), (7.6, -4.0)], [(11.0, -5.0), (12.0, -5.4)], [(16.2, -3.6), (17.6, -1.4)], [(8.4, -6.0), (8.0, -10.6)], [(.2, -11.2), (4.4, -12.0)], [(15.2, 5.8), (17.4, 3.2)])): causeway(line, .62, rocks, 1.7, .66, 1.1, i)
    # the spring: water out of the split wall into the pool
    waterfall(-3.6, 14.6, 0, 9.6, 1.35, .9, ledges=(5.4, 2.2)); crys = Build("crystal_spring")
    for u, v, s, k in ((-6.4, 10.4, 1.3, 1), (-1.4, 11.4, 1.6, 2), (-7.6, 11.4, .9, 3)):
        with on_ground(crys, u, v, -.2): crystal_cluster(crys, 0, s, "crystal", 7, .5, k, "moonglow")
    crys.done(); glow_light(-3.4, 10.6, 1.4, 45, (.3, .85, 1.0)); lotus(*P(-1.4, 8.8), .03, 1.1, 11, 3, 2); lotus(*P(4.4, 7.0), .03, 1.8, 18, 4, 5); lotus(*P(-20.4, -1.8), .03, 1.3, 11, 2, 7); lotus(*P(11.4, -.2), .03, 1.6, 15, 3, 8)
    rimstone([(-6.3, 8.3, .62, .22), (-5.1, 9.0, .80, .42), (-3.6, 8.9, .72, .30), (-2.5, 8.1, .55, .16)], H, 3)  # where people have always filled their gourds
    rimstone([(-14.0, -12.9, .85, .50), (-12.3, -13.4, .80, .32), (-15.3, -13.5, .62, .24), (-13.6, -14.2, .66, .14), (-11.0, -13.6, .50, .12)], H, 5); rimstone([(14.2, -13.1, .80, .40), (15.7, -13.5, .60, .22), (12.8, -13.7, .66, .20), (14.6, -14.3, .50, .10)], H, 8)
    moonflowers([(-12.8, -.9, 7, .8), (-6.4, -12.6, 8, .9), (-1.0, -13.0, 6, .7), (-6.9, 7.4, 6, .6), (16.6, -8.2, 8, .9), (5.0, -13.2, 6, .7), (9.9, 2.3, 5, .6), (-18.2, -9.6, 7, .8), (15.8, -12.9, 5, .7), (-.6, 4.4, 5, .6), (7.4, -5.6, 5, .6), (-16.2, 2.6, 5, .6), (18.0, 2.4, 5, .6), (-10.6, -14.0, 5, .6)], H, 3)
    # rest: a dry shelf with an old camp; event: a drowned stele among crystals
    camp(-16.8, -6.8, H(-16.8, -6.8), False); b = Build("logs")
    with on_ground(b, -16.9, -8.1, H(-16.9, -8.1), T(-38)): b.tube([(-.85, 0, .15), (.85, 0, .15)], .17, "bark", 10)
    b.done(); flagstones([(13.0, -5.6), (14.1, -5.3), (15.3, -5.5), (13.4, -6.7), (14.6, -6.5), (15.8, -6.6), (14.0, -7.7), (15.2, -7.7)], H, .60, 9, "stone_pale"); baskets(*P(-18.8, -7.4), H(-18.8, -7.4), 3); jars(*P(-19.4, -5.4), 2, 2, H(-19.4, -5.4)); stele(16.2, -4.4, H(16.2, -4.4), -18, 2.3, .08); b = Build("crystal_event")
    for u, v, s, k in ((18.4, -5.0, 1.7, 4), (13.4, -3.4, 1.0, 5), (19.4, -6.6, 1.1, 6)):
        with on_ground(b, u, v, H(u, v)): crystal_cluster(b, 0, s, "crystal", 8, .5, k, "moonglow")
    b.done(); glow_light(18.0, -5.8, 2.2, 40, (.3, .8, 1.0))
    # way on: a low arch in the right wall
    b = Build("exit_arch"); x, y = P(21.9, 5.0)
    with b.at(x, y, H(20.4, 1.6), T(-48)):
        for q in (-1, 1): b.box(q * 1.15 - .3, -.45, -.4, q * 1.15 + .3, .7, 2.1, "stone.block")
        for k in range(9): a0, a1 = math.pi * k / 9, math.pi * (k + 1) / 9; b.add([(math.cos(a) * r, y_, 2.1 + math.sin(a) * r) for y_ in (-.5, .7) for a, r in ((a0, .85), (a1 - .03, .85), (a1 - .03, 1.5), (a0, 1.5))], [(0, 1, 2, 3)[::-1], (4, 5, 6, 7), (0, 4, 5, 1), (3, 2, 6, 7)], "stone_pale" if k % 2 else "stone")
        b.box(-.9, .5, -.3, .9, .6, 2.95, "crystal_dark")
        with b.at(0, -.55, 3.75): moon_disc(b, .3, .5)
    b.done(); path_steps([(19.8, 1.6, .98), (21.4, 3.9, 1.15)], 2.4, "stone", 5, .5)
    # dripstone, boulders, roof teeth
    for u, v, s, n in ((-22.4, .6, 3.8, 7), (-20.2, -3.6, 2.6, 6), (-9.6, 10.6, 3.2, 7), (.8, 11.4, 2.8, 6), (6.0, 11.0, 3.8, 8), (17.2, 9.0, 3.4, 7), (22.6, -3.0, 3.4, 7), (21.6, -8.0, 2.6, 6), (10.6, -9.4, 1.8, 5), (9.8, -13.4, 2.4, 6), (-22.0, -11.0, 3.6, 8), (-12.8, -12.4, 1.9, 5), (-21.6, -15.6, 3.4, 8), (22.6, -15.2, 3.8, 8), (-11.4, -25.4, 2.0, 6), (16.6, -24.4, 2.2, 6), (-2.4, -15.0, 1.3, 4), (-23.4, -24.0, 4.2, 9), (23.4, -25.0, 3.6, 9), (18.6, -10.4, 1.8, 5)): drips.group(u, v, H, s, n)
    for u, z, s in ((-23, 8.6, 3), (-16.5, 10.4, 3.4), (-11, 10.6, 4.2), (-6.6, 10.8, 3), (1.4, 10.4, 4), (7.6, 10.6, 3.2), (15.2, 10.8, 3.4), (20.6, 11.4, 4.2)): v = float(rim(u)) - 2.4; drips.hang(u, v, (15.9 - .588 * v) / .809 + .3, s + 1.2, 7)
    for u, v, s in ((-23.6, -6.4, 1.4), (-7.0, 3.6, .6), (3.6, 5.8, .8), (10.4, 11.6, 1.1), (6.8, -7.4, .6), (12.4, -9.4, .7), (-9.6, -12.6, .7), (.6, -13.4, .6), (22.6, -5.6, 1.1), (-18.6, -11.0, .8), (-14.8, -20.6, 1.2), (12.8, -22.4, 1.0), (-1.4, -21.0, .8)): rocks.group(u, v, H, s, 4)
    b = Build("sunken_ruin")  # an older court lies under the low pool
    for u, v, q in ((-5.4, -23.0, 1.5), (-1.6, -21.8, 2.5), (2.4, -22.6, .8), (10.4, -22.2, 1.9)):
        with on_ground(b, u, v, 0): broken_column(b, .42, -4, q - 1.8, int(q * 10))
    for u, v, deg, n in ((-3.4, -24.4, 12, 3), (3.9, -23.8, -40, 2), (12.3, -23.2, 24, 2)):
        with on_ground(b, u, v, -1.86, T(deg)): fallen_column(b, .40, n, n + int(v))
    b.done(); lotus(*P(-15.6, -22.4), -1.87, 1.9, 18, 4, 11); lotus(*P(6.6, -22.0), -1.87, 1.7, 15, 3, 12); lotus(*P(19.6, -21.6), -1.87, 1.5, 13, 3, 13); lotus(*P(18.0, -9.0), .03, 1.4, 12, 2, 14)
    pebbles(spots(2600, 16, lambda U, V, Z: (Z > -.1) & (Z < .55), height), 3, (.20, .22, .24), .04, .16); ferns = [fern_mesh(i, .7, ((.04, .13, .08), (.07, .20, .11))) for i in range(3)]
    for i, (u, v, z) in enumerate(spread(spots(160, 11, lambda U, V, Z: (Z > .45) & (Z < 1.4) & (vnoise(U * .5, V * .5, seed=36) > .05) & (np.hypot(U - 1.2, V + 1.6) > 6.2) & (np.hypot(U + 5, V + 10.4) > 3), height), 1.0)[:60]): stand("shrub_fern", ferns[i % 3], u, v, z, i * 1.3, .45 + .5 * ((i * 37) % 10) / 10, False)
    glints(spots(150, 6, lambda U, V, Z: (Z > .05) & (Z < 1.2), height), seed=6)
    moonbeam(1.2, -1.6, 1, 5.4, 9000); moonbeam(13.0, 7.6, 1, 4.6, 7000); moonbeam(-15.0, 5.8, 1, 3.4, 3600); moonbeam(-4.6, 9.0, 0, 3.4, 3800); moonbeam(14.8, -6.6, 1, 3.4, 3000); moonbeam(-5.0, -10.6, 1, 4.0, 3400)
