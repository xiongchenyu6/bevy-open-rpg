"""月回廊下层 / 洞天深门: a broad wet stair under broken moon arches, down to the round court before the gate like an open eye."""
from props_xianling import *

SIZE, CENTRE, MOODS = (48, 30), (0, 0, 0), ("stair", "wraith")
LIGHTS = {"stair": (((44, 0, -40), 2.5, (.66, .80, 1.0)), ((.13, .20, .33), 1.1), 0.90), "wraith": (((50, 0, -52), 1.7, (.70, .42, 1.0)), ((.20, .09, .36), .95), 0.95)}
C = (5.0, -3.4); RC = 8.3   # the round court
ANCHORS = {"spawn": anchor(-20.0, 8.6, 330), "market": anchor(-14.6, 6.0, 80), "story": anchor(-7.4, 2.4, 100), "guide": anchor(-2.1, -1.7, 340), "elite": anchor(-13.6, -9.2, 40, 2.5), "boss": anchor(6.0, 1.4, 260, 2.0), "spring": anchor(-6.6, -5.6, 60), "chest": anchor(-19.4, -13.6, 60), "exit": anchor(19.0, .6, 30)}
STAIR = np.array([(-30, 12.4, 6.6), (-24, 9.6, 5.6), (-20.6, 8.8, 5.0), (-19.0, 8.4, 5.0), (-16.6, 6.6, 4.0), (-12.8, 5.0, 4.0), (-9.6, 2.9, 2.1), (-6.0, 1.3, 2.1), (-2.8, -.7, .30), (-1.4, -1.3, .20)], float)
RIM = [(-34, 15.5), (-26, 14.8), (-21, 13.4), (-16.6, 11.6), (-12.6, 10.2), (-8.6, 7.8), (-5.4, 7.0), (-3.2, 8.2), (-1.6, 11.6), (1.4, 12.6), (9.4, 12.6), (12.0, 11.4), (15.4, 9.6), (18.4, 7.8), (22.2, 5.0), (26, .8), (31, -5), (36, -13)]
rim = lambda U: np.interp(U, *zip(*RIM)); sv = lambda U: np.interp(U, STAIR[:, 0], STAIR[:, 1]); WATER = -.62
BARS = islands([(-14.4, -9.4, 5.6, 4.2, .12), (-19.6, -12.6, 4.4, 3.2, .10), (-7.4, -5.0, 3.2, 2.2, .10), (18.6, .4, 4.4, 3.4, .32), (21.6, 4.0, 3.6, 3.0, .5), (-22, -21.5, 7.0, 4.4, .5), (22.4, -13.6, 4.4, 5.6, .55), (15.6, -23.5, 6.4, 3.0, .15), (-6.4, -22.5, 4.2, 1.6, -.25)], -2.0, .36, 9, .4)


def height(U, V):
    Z = BARS(U, V); q = (Z + .06 * vnoise(U * .9, V * .9, seed=2)) / .32; Z = np.where(Z > -1.1, .32 * (np.floor(q) + smooth(.62, .97, q - np.floor(q))) + .03 * vnoise(U * 2.2, V * 2.2, seed=12), Z)
    Z = np.where(np.hypot(U - C[0], V - C[1]) < RC - .2, -.4, Z); side = V - sv(U); up = smooth(-3.0, -2.5, side) * (U < -1.2); Z = np.where(up > 0, np.maximum(Z, mix(Z, near(STAIR, U, V)[1][..., 0] - .30, up)), Z)
    Z = np.maximum(Z, -2.0 + 2.3 * smooth(-1.6, .2, V - rim(U))); return Z + 11 * smooth(1.6, 2.6, V - rim(U))


H = lookup(height); STEP = lambda u, v: float(near(STAIR, np.array([float(u)]), np.array([float(v)]))[1][0, 0])


def colour(U, V, Z, s):
    n, m = fbm(U * .35, V * .35, seed=31), vnoise(U * 1.9, V * 1.9, seed=33); c = np.array((.130, .150, .175)) * (1 + .22 * m[..., None]); c = mix(c, np.array((.215, .225, .225)), smooth(.05, .5, n) * .6); c = mix(c, np.array((.065, .078, .10)), smooth(.1, .5, -n) * .6); c = mix(c, np.array((.05, .115, .08)), smooth(.12, .5, vnoise(U * .5, V * .5, seed=36) + .3 * m) * .5); return mix(c, np.array((.035, .10, .12)), smooth(WATER + .05, WATER - .8, Z))


def build():
    def walk(U, V, Z): side = V - sv(U); return ((Z > WATER + .3) & (Z < 1.2) & (V < rim(U) - 1.0) & ((side < -3.2) | (U > -1))) | ((side > -2.2) & (side < 3.4) & (V < rim(U) - 1.3) & (U < -1))
    land(height, colour, walk, .14); sea = water_sheet(WATER, height, (.008, .035, .062), (.05, .15, .18), (.42, .54, .60), 1.1, .14); moon_on_water(sea, 6.0, -19.2, 2.0, 3.4)
    cliff(RIM, -2.2, lambda s: 12.5, CAVE_ROCK, .3, .07, 1.2, 3.0, 14); b = Build("dark_beyond"); b.add([(*P(u, 21), z) for u, z in ((-60, 12), (60, 12), (60, 60), (-60, 60))], [(0, 1, 2, 3)], "stone_dark"); b.done(block=False)
    rocks = Rocks((.12, .14, .165), .3, 16); drips = Drips(14)
    # stair: masonry flank towards the viewer, worn treads, landings
    flank = [(u, float(sv(np.array(u))) - 2.55) for u in np.arange(-29, -2.4, .8)]; arcs = np.append(0, np.cumsum(np.hypot(*np.diff(np.array(flank), axis=0).T))); us = lambda s: float(np.interp(s, arcs, [p[0] for p in flank])); cliff(flank, -2.2, lambda s: STEP(us(s), sv(us(s)) - 2.5) - .95, (.15, .165, .185), .45, .12, .95, .9, 23, "flank")
    path_steps(STAIR[1:], 5.3, "stone_pale", 3, .46, depth=1.9, wall=True)
    for pts, z in (([(-21.4, 6.6), (-18.6, 6.0), (-18.2, 10.6), (-21.6, 11.4)], 5.02), ([(-17.0, 4.6), (-12.6, 2.9), (-11.8, 7.6), (-16.2, 9.4)], 4.02), ([(-9.8, .8), (-5.6, -.9), (-4.9, 4.4), (-8.6, 5.8)], 2.12)): paving(pts, None, z, .85, int(z * 10), "stone_pale", .02)
    parapet([(p[0], p[1] + .32) for p in flank[8:-1]], lambda u, v: STEP(u, v) + .05, 1.55, .6, 5, .2); wet = lambda u, v: STEP(u, v) + .02; prints([tuple(p) for p in STAIR[2:, :2]], wet, .62, 4, (.34, .17), "sand_dark")
    for u, dz, br, sd in ((-21.8, 0, None, 1), (-17.9, 0, (35, 100), 2), (-11.4, 0, None, 3), (-4.6, 0, (20, 128), 4)): d = 1.0; a = math.degrees(math.atan2(float(sv(np.array(u + d)) - sv(np.array(u - d))), 2 * d)); moon_arch(u, float(sv(np.array(u))), STEP(u + .3, sv(u + .3)) - .05, a + 90, 2.25, .5, br, seed=sd)
    b = Build("arch_pieces")
    for u, v, z, a in ((-6.4, -13.6, WATER, .3), (-1.4, -8.8, WATER, 1.2), (-5.2, -4.2, .1, 2.2)):
        with on_ground(b, u, v, z, a):
            k0 = RNG.uniform(.2, 1.2); pts = [(math.cos(k0 + t) * 2.4 - 2.4 * math.cos(k0 + .5), math.sin(k0 + t) * 2.4 - 2.4 * math.sin(k0 + .5), .18) for t in (0, .25, .5, .75, 1.0)]
            for p, q in zip(pts, pts[1:]): b.beam(p, q, .46, .5, "stone_pale")
    b.done()
    # the court
    dais(*C, -.02, (RC,), "court", "stone", .10); round_paving(*C, .16, 5.2, RC - .15, 3, 5, .03); array(*C, .11, 5.0, "moonglow", "stone_pale", .4, 6, broken=.12); glow_light(C[0], C[1], 3.0, 60, (.55, .62, 1.0), 2.0)
    ring = [(C[0] + (RC - .22) * math.cos(math.radians(a)), C[1] + (RC - .22) * math.sin(math.radians(a))) for a in range(-150, 151, 5)]; ring = [p for p in ring]
    for a0, a1, sd in ((209, 248, 1), (254, 341, 2), (40, 62, 3), (118, 142, 4)): parapet([(C[0] + (RC - .24) * math.cos(math.radians(a)), C[1] + (RC - .24) * math.sin(math.radians(a))) for a in range(a0, a1 + 1, 4)], lambda *_: .12, 1.5, .5, sd, .22)
    for a in (28, 72, 110, 152):  # moon pillars on the far side
        u, v = C[0] + 7.3 * math.cos(math.radians(a)), C[1] + 7.3 * math.sin(math.radians(a)); b = Build("moon_pillar")
        with on_ground(b, u, v, .12): b.lathe([(.46, 0), (.46, .22), (.32, .30), (.27, 2.7), (.40, 2.86), (.42, 3.02)], "stone_pale", 14)
        with on_ground(b, u, v, 3.62, T(0)): moon_disc(b, .46, {28: 0, 72: .5, 110: 1, 152: .5}[a], "moonglow")
        b.done()
    path_steps([(C[0] + .2, 4.5, .20), (C[0] + .2, 5.4, .42), (C[0] + .2, 6.6, .95), (C[0] + .2, 7.4, .98)], 6.4, "stone_pale", 8, .42, depth=1.4); eye_gate(C[0] + .2, 8.7, .85, 4.3, 2.3, seed=3); glow_light(C[0] + .2, 5.6, 3.6, 420, (.62, .34, 1.0), 1.0)
    # ways off the court
    b = Build("slab_bridge")
    for k in (-.72, 0, .72): slab(b, (-6.0, -6.3 + k, .10), (-2.0, -5.6 + k, .14), .75, .3, "stone_pale"); slab(b, (12.6, -2.2 + k, .16), (16.6, -.7 + k, .36), .75, .3, "stone_pale")
    b.done(walk=True, block=False)
    for i, line in enumerate(([(-9.2, -6.2), (-10.8, -7.4)], [(-17.0, -11.4), (-18.0, -12.2)])): causeway(line, .02, rocks, 1.8, .66, 1.1, i)
    # market: a night pedlar under the wall; story: shrine niche; elite: the second stair they must close
    stall(*P(-14.2, 8.3), T(-22), 4.0, "cloth_blue"); stall_cloth(*P(-14.2, 8.3), T(-22), 4.0); glow_light(-14.6, 6.8, 5.7, 120, (1.0, .56, .22), .3); lantern_post(*P(-17.0, 7.8), 4.02); jars(*P(-16.4, 9.0), 2, 1, 4.02, False); baskets(*P(-11.9, 7.0), 4.02, 3); altar(-6.8, 5.1, 2.1, T(-20)); stele(-8.9, 5.2, 2.1, -20, 2.0, .05)
    path_steps([(-14.8, -7.0, .10), (-15.6, -5.6, .10), (-16.8, -3.6, 1.1), (-18.2, -1.4, 2.4)], 3.0, "stone", 7, .46, depth=2.6, wall=True); b = Build("barrier")  # collapsed second way up
    for i, (u, v, z, a, L) in enumerate(((-17.0, -3.2, 1.2, .5, 3.6), (-16.6, -3.8, 1.5, -.4, 3.2), (-16.9, -3.4, 2.1, .1, 3.4))):
        with on_ground(b, u, v, z, T(math.degrees(a) + 40)): b.tube([(-L / 2, 0, -.2), (L / 2, 0, .25)], .13, "wood_dark", 9)
    b.done()
    for u, v, z, s in ((-18.6, -1.0, 1.0, 1.5), (-16.8, -1.8, .9, 1.2), (-20.0, -2.6, .3, 1.5), (-15.2, -2.6, .1, .9)): rocks.put(u, v, z, s)
    stone_lantern(*P(-12.0, -5.9), H(-12.0, -5.9), 1.15); stone_lantern(*P(-17.4, -9.2), H(-17.4, -9.2), 1.15); stele(-10.6, -11.6, H(-10.6, -11.6), 20, 1.8, -.1)
    # spring falls beside the stair; a second fall right of the gate
    waterfall(-6.8, -1.2, WATER, 1.75, 1.2, .55); waterfall(14.0, 7.6, WATER, 16, 1.7, 1.0, ledges=(8.6, 3.4)); b = Build("crystal_edge")
    for u, v, s, k in ((-9.0, -2.4, 1.0, 1), (16.2, 5.6, 1.5, 2), (11.4, 6.4, 1.0, 3), (-21.4, -9.4, 1.5, 4), (21.4, -9.6, 1.4, 5), (14.0, -13.6, .9, 6)):
        with on_ground(b, u, v, max(H(u, v), WATER - .2)): crystal_cluster(b, 0, s, "crystal", 7, .45, k, "moonglow")
    b.done()
    b = Build("exit_arch"); x, y = P(21.0, 3.4)
    with b.at(x, y, H(20.0, 1.9), T(-40)):
        for q in (-1, 1): b.box(q * 1.3 - .32, -.45, -.4, q * 1.3 + .32, .7, 1.9, "stone.block")
        for k in range(9): a0, a1 = math.pi * k / 9, math.pi * (k + 1) / 9; b.add([(math.cos(a) * r, y_, 1.9 + math.sin(a) * r) for y_ in (-.5, .7) for a, r in ((a0, .98), (a1 - .03, .98), (a1 - .03, 1.66), (a0, 1.66))], [(3, 2, 1, 0), (4, 5, 6, 7), (0, 4, 5, 1), (3, 2, 6, 7)], "stone_pale" if k % 2 else "stone")
        b.box(-1.0, .5, -.3, 1.0, .6, 2.9, "crystal_dark")
        with b.at(0, -.55, 3.7): moon_disc(b, .34, .5)
    b.done(); flagstones(along([(17.2, -.4), (19.0, .8), (20.4, 2.4)], .95) + along([(-7.0, -5.8), (-8.6, -6.0)], .9) + along([(-11.4, -7.8), (-13.4, -8.8), (-16.0, -10.8)], 1.05), H, .56, 4, "stone")
    # dripstone, boulders, front rock
    for u, v, s, n in ((-22.8, -5.0, 3.4, 8), (-20.8, -8.0, 2.2, 6), (-10.4, -13.6, 1.8, 5), (17.4, 4.8, 2.4, 6), (22.8, -3.8, 3.4, 8), (22.6, -10.6, 3.0, 7), (19.6, -15.8, 2.2, 6), (-22.8, -18.0, 3.8, 9), (-16.6, -21.0, 2.0, 6), (23.0, -21.0, 3.6, 8), (12.6, -22.4, 1.6, 5), (17.6, -21.6, 1.9, 6), (-1.8, 6.4, 2.0, 6)): drips.group(u, v, H, s, n)
    for u, s in ((-15, 3.6), (-9, 3.8), (-3.4, 3.4), (.4, 2.6), (10.4, 2.8), (17.6, 3.8), (22.4, 4.4)): v = float(rim(u)) - 1.9; drips.hang(u, v, (15.9 - .588 * v) / .809 + .3, s, 6)
    for u, v, s in ((-18.8, -8.6, .8), (-9.4, -4.0, .6), (15.0, 3.2, .8), (16.4, -2.8, .7), (21.8, -1.4, .9), (-20.6, -15.6, .9), (-12.4, -17.6, .9), (-6.2, -22.2, .9), (14.8, -23.2, 1.0), (20.8, -13.0, .9), (-2.8, 4.8, .9), (-.4, 6.2, 1.0), (10.8, 6.0, .8)): rocks.group(u, v, H, s, 4)
    for u, v, s in ((-3.0, -15.4, 1.0), (-1.6, -14.8, .5), (12.8, -16.6, .9), (17.4, -10.4, .8), (-8.8, -16.6, .6), (.8, -23.2, .8)): rocks.put(u, v, WATER - .5, s * 1.4)
    for i, (u, v) in enumerate(((-5.0, -11.8), (-3.0, -9.6), (15.6, -8.0), (-12.2, -20.0), (17.4, -18.2), (.6, -17.8), (10.4, -24.0))): lotus(*P(u, v), WATER + .03, 1.5, 14, 3, i)
    b = Build("sunken_ruin")
    for u, v, q in ((-1.0, -20.8, 1.2), (3.2, -24.0, .7), (13.4, -19.6, 1.7)):
        with on_ground(b, u, v, 0): broken_column(b, .40, -2.6, q - .55, int(q * 10))
    for u, v, deg, n in ((.9, -22.2, 35, 3), (15.2, -20.4, -28, 2)):
        with on_ground(b, u, v, WATER + .04, T(deg)): fallen_column(b, .38, n, n)
    b.done(); ferns = [fern_mesh(i, .7, ((.04, .12, .08), (.07, .18, .11))) for i in range(3)]; low = lambda U, V, Z: (Z > WATER + .4) & (Z < .9) & (V < rim(U) - .6) & (np.hypot(U - C[0], V - C[1]) > RC + .4) & (V - sv(U) < -3.4) & (np.hypot(U + 13.6, V + 9.2) > 2.6)
    for i, (u, v, z) in enumerate(spread(spots(150, 11, low, height), 1.0)[:56]): stand("shrub_fern", ferns[i % 3], u, v, z, i * 1.3, .45 + .5 * ((i * 37) % 10) / 10, False)
    pebbles(spots(1800, 16, lambda U, V, Z: (Z > WATER - .1) & (Z < WATER + .6), height), 3, (.20, .22, .24), .04, .15); glints(spots(120, 6, low, height), seed=6); vines([(u, rim(u) - .7, z) for u, z in ((-19.4, 9.6), (-18.8, 9.2), (-11.0, 8.4), (-10.4, 8.0), (-2.0, 7.4), (-1.4, 7.0), (11.6, 7.4), (15.8, 7.2), (17.0, 7.6), (20.4, 7.0), (22.0, 6.4))], 2.6, 3)
    moonflowers([(-21.5, -12.2, 6, .7), (-17.6, -14.4, 6, .7), (-10.8, -10.6, 5, .6), (-16.8, -7.3, 5, .6), (-8.7, -5.3, 5, .5), (18.2, -.5, 5, .6), (21.0, -1.4, 5, .6), (-22.6, -19.6, 7, .9), (-17.7, -21.5, 6, .7), (21.4, -13.2, 7, .8), (22.7, -16.3, 6, .8), (14.0, -24.1, 6, .6), (20.3, -22.5, 5, .5)], H, 9, WATER + .35)
    rimstone([(-20.4, -21.6, .95, .42), (-18.9, -22.6, .75, .25), (-21.9, -22.5, .70, .22), (-20.2, -23.5, .70, .10)], H, 6); rimstone([(17.7, -22.7, .85, .38), (19.3, -23.4, .62, .20), (16.4, -24.0, .60, .18), (17.9, -24.5, .60, .08)], H, 9)
    moonbeam(5, -3.4, 0, 8.4, 5000); moonbeam(-14.4, 6.2, 4, 3.6, 2600); moonbeam(-13.8, -9.2, 0, 3.8, 3000)
