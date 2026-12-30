"""雷鼓祭台: round tiered altar on a mountain shoulder, open on three sides over the clouds. Stone drums of wind, cloud and oath, the wall of the drum keepers."""
import math

from kit import *
from props_miao import *

SIZE, CENTRE, MOODS = (48, 30), (0, 0, 0), ("altar",)
LIGHTS = {"altar": (((62, 0, -58), 2.9, (1.0, .66, .74)), ((.36, .32, .72), 1.0), .55)}
C = compose(.18, .5, .6)
A = lambda s, t, face=-45, reach=1.2: (*[round(v, 2) for v in st(s, t)], face, reach)
O = (0, 1.5)
polar = lambda deg, r: (O[0] + math.cos(math.radians(deg)) * r, O[1] + math.sin(math.radians(deg)) * r)
BAYS = [("wind", 186, 11.6), ("oath", 281, 11.4), ("cloud", -4, 11.6)]
bay = [polar(d, r) for _, d, r in BAYS]
ANCHORS = {"spawn": A(-17.4, -13.6, 45), "guide": A(-11.6, -9.2), "rest": A(-16.0, -4.6), "elite": A(O[0], O[1] - .6), "story": A(3.2, 9.5, 110),
           "puzzle1": A(bay[0][0], bay[0][1] - 1.9, 135), "puzzle2": A(bay[2][0], bay[2][1] - 1.9, 135), "puzzle3": A(bay[1][0], bay[1][1] - 1.9, 135), "spring": A(-14.6, 7.0, 135), "chest": A(16.6, 8.2), "exit": A(14.4, 17.6, 60)}
MOVED = {"puzzle1": (-5.03, -11.41, 135, 1.2), "elite": (-2.6, 7.5, -45, 1.2)}  # on the map, since the painting is done
IN = [(-30, -24), (-17.4, -13.6), (-11.4, -8.4), (-8.2, -5.6)]
OUT = [(7.6, 9.6), (11.0, 12.8), (14.6, 18), (19, 26), (24, 36)]
REST = [(-14.4, -11), (-16.4, -4.6), (-15.6, 3), (-14.6, 7.4)]
CHEST = [(11.4, 12.2), (15.0, 10.4), (17, 7.6)]


def h(s, t):
    q = 1.5 * nz(s, t, .16, 1) + .5 * nz(s, t, .6, 2); hill = .80 * t - .62 * s - 14.4
    L = max(14.0 - math.hypot(s - O[0], t - O[1]), 4.6 - near(IN, s, t), 4.2 - near(REST, s, t), 4.4 - near(OUT, s, t), 3.0 - near(CHEST, s, t), 6.0 - math.hypot(s + 24.0, t + 7.6), hill + 5)
    z = .14 * nz(s, t, .35, 3) + .05 * nz(s, t, 1.2, 4) + .5 * ease(6, 14, t) * ease(12.5, 15, math.hypot(s - O[0], t - O[1])) - .09 * clamp(-9 - t, 0, 20)
    k = hill + 1.3 * nz(s, t, .3, 5) - 7 * (1 - ease(2.4, 4.4, math.hypot(s + 15.0, t - 8.2))); z += 5.4 * (.55 * ease(0, 1.6, k) + .45 * ease(3.4, 5.2, k)) + .30 * clamp(k - 6, 0, 14) if k > 0 else 0
    return z - cliff(-(L + q * .5), 19, 7.5, s, t)


def mask(s, t):
    r = math.hypot(s - O[0], t - O[1]); return clamp(max(1.3 - .55 * near(IN, s, t), 1.2 - .6 * near(OUT, s, t), 1.05 - .6 * near(REST, s, t), .95 - .6 * near(CHEST, s, t))), clamp(.22 + .7 * nz(s, t, .45, 9)) * ease(12, 15, r) * .9, 0


def build():
    ready(); nature("alpine", (.070, .105, .050), (.140, .150, .062), (.150, .140, .150), path=(.185, .150, .125), rock=(.125, .120, .138)); r = random.Random(31); on = lambda s, t: (*st(s, t), h(s, t)); V = lambda s, t, z: (*st(s, t), z)
    land("shoulder", h, mask, "alpine", dry=lambda s, t: h(s, t) > -1.2)

    # three round terraces and the three bays
    T = ((10.6, .52), (7.4, 1.02), (4.4, 1.52))
    for i, (q, z) in enumerate(T): disc("terrace", *O, q, -2.6 if i == 0 else 0, z)
    for (s, t), (kind, deg, _) in zip(bay, BAYS):
        disc("bay", s, t, 3.0, -4.6, .51, n=28); ring_paving("bay_paving", s, t, .50, .3, 2.85, .42, .6, seed=deg); stone_drum(s, t + .35, .52, 1.16, kind, "altar_line", -.02 if kind == "oath" else (.12 if deg > 90 else -.12), "stone_drum_" + kind)
        for a in range(0, 360, 24):  # low kerb posts on the open side
            u, v = s + math.cos(math.radians(a)) * 2.85, t + math.sin(math.radians(a)) * 2.85
            if math.hypot(u - O[0], v - O[1]) > 11.0:
                b = Build("kerb")
                with b.at(*V(u, v, .5)): plinth(b, ((.20, 0, .50), (.25, .50, .60)), 6)
                b.done()
    for (q0, q1, z), tone in zip(((7.5, 10.5, .52), (4.5, 7.3, 1.02), (1.75, 4.3, 1.52)), (("cobble", "cobble", "cobble_dark"), ("cobble", "cobble_dark"), ("cobble", "cobble", "cobble_dark"))):
        ring_paving("terrace_paving", *O, z, q0, q1, .52, .8, tones=tone, seed=int(q0 * 3), skip=lambda d, a: noise.noise(Vector((math.cos(a) * d, math.sin(a) * d, 5)) * .45) < -.44)
    for deg in (227, 330, 47, 281):
        for q, z in (T if deg != 281 else T[1:]): s, t = polar(deg, q - .06); flight(s, t, math.radians(deg - 270), 2.6 if q > 5 else 2.2, 3, z + .06, .17, .36, seed=int(q + deg))
    b = Build("star")
    with b.at(*V(*O, 1.52)): b.lathe([(1.70, 0), (1.70, .06), (1.62, .09)], "bronze", 36); b.at(0, 0, .10); emblem(b, "star", 1.6, "gold", .05); b.stack.pop()
    for q in (1.36, 1.54): b.tube([V(O[0] + math.cos(k * math.tau / 40) * q, O[1] + math.sin(k * math.tau / 40) * q, 1.615) for k in range(41)], .022, "patina", 5, False)
    b.done(walk=True, block=False)
    ways = [circle(*O, 1.60, 4.05), circle(*O, 1.10, 7.05), circle(*O, 1.60, 1.95)]
    for (s, t), (_, deg, dist) in zip(bay, BAYS): ways += [[(*polar(deg, q0), z), (*polar(deg, q1), z)] for q0, q1, z in ((2.0, 4.05, 1.60), (4.5, 7.05, 1.10), (7.5, dist - 1.9, .60))] + [circle(s, t, .59, 2.1)]
    inlay(ways, "altar_line", .042, "line_halo")
    for (s, t), q, z, power, step in ((O, 4.05, 1.60, 34, 30), (O, 7.05, 1.10, 34, 18), *((p, 2.1, .59, 14, 45) for p in bay)):  # the lines throw their light on the stones beside them
        for a in range(0, 360, step): light(s + math.cos(math.radians(a)) * q, t + math.sin(math.radians(a)) * q, z + .40, (.40, .14, 1), power, .12)
    for s, t in bay: light(s, t + .2, 2.95, (.45, .18, 1), 40, .15)
    light(*O, 2.6, (.6, .4, 1), 120, .6)

    # the keepers' wall, old hide drum before its left end, poles
    keepers_wall(*O, .5, 9.9, 138, 62, 3.3, 2); b = Build("old_drum")
    with b.at(*V(*polar(148, 8.9), .56), C + .5):
        for x in (-.62, .62): b.beam((x, -.8, 0), (x, 0, 1.35), .13, .13, "wood_red"); b.beam((x, .8, 0), (x, 0, 1.35), .13, .13, "wood_red"); b.beam((x, 0, 0), (x, 0, 2.3), .14, .14, "wood_red")
        b.beam((-.95, 0, 2.3), (.95, 0, 2.3), .16, .16, "wood")
        with b.at(0, 0, 1.4): skin_drum(b, .56, 1.0)
        bell(b, -.8, 0, 2.22, .8); bell(b, .8, 0, 2.22, .8)
    b.done()
    for i, (deg, q, hh, brk) in enumerate(((152, 12.6, 5.0, 0), (56, 12.8, 5.0, 0), (24, 13.0, 4.6, 0), (214, 12.9, 3.8, 0), (245, 12.6, 4.4, 1), (312, 12.4, 4.4, 1), (167, 13.6, 4.6, 1))): s, t = polar(deg, q); lusheng_pole(s, t, h(s, t), hh, i, .12 * (-1) ** i, "rune_violet" if i % 3 != 2 else None, bool(brk), .20)
    for i, (s, t) in enumerate(((-9.9, -10.2), (-13.6, -7.0), (9.0, 13.2), (15.2, 12.6), (-20.6, -12.2))): talisman_pole(s, t, h(s, t), 3.6 + .3 * (i % 2), i + 20, .3)
    talisman_rope((-9.9, -10.2, h(-9.9, -10.2) + 3.0), (-13.6, -7.0, h(-13.6, -7) + 3.1), 3, .5, .7)
    for s, t in ((-9.6, -5.6), (-7.2, -8.0), (-9.8, 7.4), (9.4, 8.2)): stone_lantern(*on(s, t) if math.hypot(s - O[0], t - O[1]) > 10.6 else V(s, t, .5), 1.05); light(s, t - .3, 1.8, (1, .6, .25), 70, .2)

    # camp under the rock, spring stone over its basin, ledge
    bonfire(-17.8, -5.4, h(-17.8, -5.4) + .02, .38, 3); b = Build("lean_to")
    with b.at(*on(-19.4, -2.4), C + .75):
        for x in (-1.5, 1.5): b.tube([(x, -1.1, -.2), (x, -1.1, 1.9)], .07, "wood", 7); b.tube([(x, 1.3, -.2), (x, 1.3, 1.0)], .07, "wood", 7)
        for k in range(5):
            for i in range(6): x = -1.75 + i * .6; f0, f1 = k / 5, (k + 1.3) / 5; y = lambda f: -1.4 + 3.0 * f; zz = lambda f: 2.02 - 1.0 * f; e = .03 * ((i * 5 + k * 3) % 4); b.add([(x, y(f0), zz(f0) + .05 - .03 * k + e), (x + .57, y(f0), zz(f0) + .05 - .03 * k + e), (x + .57, y(f1), zz(f1) - .03 * k), (x, y(f1), zz(f1) - .03 * k), (x, y(f0), zz(f0) - .03 * k - .03), (x + .57, y(f0), zz(f0) - .03 * k - .03)], [(0, 1, 2, 3), (4, 5, 1, 0)], ("bark_roof", "bark_old", "moss_bark")[(i + k * 2) % 3])
        b.box(-1.3, -.7, 0, 1.3, .9, .12, "straw"); b.box(-1.1, .1, .12, -.2, .8, .26, "cloth_blue")
    b.done(); log_seats(h, (-17.3, -7.4, .12), (-19.3, -6.7, -.75)); crates(-20.6, -5.2, h(-20.6, -5.2), 4)
    s, t = -15.2, 9.6; b = Build("basin")
    with b.at(*V(s, t, h(-15, 8.6) - .15), C - .2):
        plinth(b, ((1.5, -.6, .42),), 9)
        for k in range(11): a = k * math.tau / 11; b.at(math.cos(a) * 1.42, math.sin(a) * 1.42, .42, a); chunk(b, r.uniform(.2, .34), .7, r); b.stack.pop()
    b.done(); b = Build("water_spring")
    with b.at(*V(s, t, h(-15, 8.6) - .15), C - .2): b.lathe([(1.22, .43), (1.22, .44)], "water", 24)
    b.done(block=False); z0 = h(-15, 8.6); spring_stone(-14.9, 11.1, z0 - .15, -.2); b = Build("spring_rock")
    for u, v, q, k, z in ((-17.2, 12.0, 1.0, 2.6, 1.4), (-13.0, 12.2, .95, 2.4, 1.25), (-17.7, 10.2, .8, 1.3, .55), (-12.6, 10.9, .75, 1.3, .55), (-16.4, 12.2, 1.05, 2.0, 3.3), (-14.9, 12.15, 1.05, 2.0, 2.7), (-13.8, 11.95, .8, 2.1, 1.7), (-11.4, 10.7, .75, 2.2, .8)): b.at(*V(u, v, z0 + z), u); chunk(b, q, k, r); b.stack.pop()
    b.done()
    flags("way", lambda s, t: (near(IN, s, t) < 1.25 or near(OUT, s, t) < 1.15 or near(REST, s, t) < .7 or near(CHEST, s, t) < .7) and math.hypot(s - O[0], t - O[1]) > 11.7 and nz(s, t, .7, 3) > -.22, h, .82, .07, seed=2)

    # rock, clouds, far tops
    crags("shoulder", h, lambda s, t: -18 < h(s, t) < -1.4 and seen(s, t, h(s, t), 2), 420, 4, (.8, 1.9), (-34, -40, 40, 40), lambda s, t, top: h(s, t) > -10.8); crags("hill", h, lambda s, t: .80 * t - .62 * s - 14.4 > -.2 and h(s, t) > .8 and abs(h(s + .5, t - .5) - h(s, t)) > .5 and near(REST, s, t) > 2.6, 80, 6, (.7, 1.5), (-34, 0, 10, 40))
    bare_faces("faces", h, lambda s, t: (-10.8 < h(s, t) < -.6 or h(s, t) > .7 and near(REST, s, t) > 2.6 and math.hypot(s + 15.0, t - 9.8) > 3.6) and seen(s, t, h(s, t), 1), 4)
    cloudsea(-10.0, h, seed=7)
    for i, (s, t, q, k) in enumerate(((22, -13, 3.0, 8.5), (12.5, -27, 3.4, 8), (27, 3, 2.6, 9.5), (-6, -30, 3, 7.5), (31, 16, 3.2, 10))): peak(s, t, -16, q, k, i + 3, firs=5)
    boulders([(*polar(d, q), k) for d, q, k in ((262, 13.0, .7), (300, 13.2, .9), (334, 12.8, .6), (345, 13.4, .8), (208, 13.6, .6), (38, 13.2, .7), (80, 12.6, .8), (120, 12.8, .7))] + [(-20.4, -9.6, .9), (-13.4, -14.2, .8), (-16.0, -16.6, .9), (18.8, 9.2, .8), (15.4, 5.6, .9), (17.4, 16.0, .9), (10.8, 16.4, .8), (12.4, 20.4, 1.0)], h, seed=6)
    for i, (s, t, k) in enumerate(((-21, 7.4, 6.5), (-17.0, 17.0, 6.5), (-9.0, 20.0, 7), (-3.4, 19.6, 6.4), (-24.6, 1.0, 6), (-12.6, 22.4, 7), (-22, 14.0, 7), (2.4, 21.6, 6.2), (7.4, 21.0, 6.0), (-6, 26, 7), (-26, -9, 5.6), (-23.4, -17.4, 5.0), (19.8, 20.4, 5.4), (-17, 26, 7), (9.6, 26, 6))): fir(*on(s, t), k, i)
    tree(*on(-21.5, .3), 4.6, 1.8, "maple", 3); tree(*on(6.0, 15.6), 4.8, 1.9, "maple", 5)
    free = lambda s, t: math.hypot(s - O[0], t - O[1]) > 10.9 and min(near(IN, s, t), near(OUT, s, t)) > 1.3 and all(math.hypot(s - a, t - b) > 3.1 for a, b in bay) and h(s, t) > -3 and seen(s, t, h(s, t), 1)
    tufts(spread(1300, 7, free, (-32, -30, 30, 36)), h, .32, ("grass_blade", "grass_gold"), flowers=.10, petals=("petal", "rune_flower", "petal_red")); ferns([(s, t, r.uniform(.4, .85)) for s, t in spread(90, 8, lambda s, t: free(s, t) and near(REST, s, t) > 1.6 and near(CHEST, s, t) > 1.6, (-32, -30, 30, 36))], h, 1)
    tufts(spread(110, 9, lambda s, t: 4.6 < math.hypot(s - O[0], t - O[1]) < 10.4, (-11, -9, 11, 12)), lambda s, t: 1.05 if math.hypot(s - O[0], t - O[1]) < 7.3 else .55, .17, ("grass_gold", "moss"))


PALETTE["rune_flower"] = ((.42, .30, .72), .8)


EMIT.update({"altar_line": 7, "line_halo": .45})
PALETTE.update({"altar_line": ((.34, .10, 1.0), .5), "line_halo": ((.14, .05, .34), .8)})
