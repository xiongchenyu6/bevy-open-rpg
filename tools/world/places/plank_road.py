"""京畿追缉 城郊栈道: a timber road along the cliff, a rest ledge, a bridge under the waterfall, the river far below."""
import bisect

from kit import *
from props_capital import *

SIZE, CENTRE, MOODS = (48, 30), (0, 0, 0), ("chase",)
LIGHTS = {"chase": (((56, 0, 66), 4.0, (1.0, .74, .44)), ((.42, .47, .60), .8), .25)}
R2 = math.sqrt(.5)
TILT = .14
P = lambda a, b: ((a - b - TILT * a) * R2, (a + b + TILT * a) * R2)  # a runs across the picture, rising to the right; b away from the viewer
ANCHORS = {  # x, y, facing in degrees (0 = +X), reach
    "spawn": (*P(-21.4, -1.4), 45), "guide": (*P(-6.4, -1.7), 0), "market": (*P(-1.6, 1.6), 100), "event": (*P(.2, -2.6), 0), "spring": (*P(11.0, 1.7), 60),
    "chest": (*P(2.7, -9.2), 200), "fight1": (*P(18.2, -.35), 225), "exit": (*P(22.1, .4), 45),
}
BACK = [(-30, 2.6), (-18, 2.4), (-15, 1.3), (-10, 1.4), (-7.6, 5.8), (0, 7.0), (3, 4.4), (5, .7), (8.0, .6), (9.4, 6.0), (12, 9.4), (16.4, 9.4), (17.6, 4.4), (22, 4.4), (30, 5)]
EDGE = [(-30, -4.8), (-17.6, -4.4), (-16.2, .6), (-9.8, .7), (-8.4, -4.2), (-2, -5.0), (2.4, -4.2), (3.6, 0), (9.6, -.2), (10.4, .4), (17.2, .4), (18, -4.8), (30, -5)]


def line(knots, a):
    i = max(1, min(len(knots) - 1, bisect.bisect([k[0] for k in knots], a))); (a0, b0), (a1, b1) = knots[i - 1], knots[i]; return b0 + (b1 - b0) * max(0, min(1, (a - a0) / (a1 - a0)))


def shelf(name, pts, z=0.0, top="earth", amp=.3, seed=1, depth=6):
    poly = wobble([P(*p) for p in pts], amp, .7, seed); ground(name, poly, z, depth, top, "rock"); return poly


def build():
    g = random.Random(11); water(-6.5)
    left = shelf("shelf_l", [(-30, -4.8), (-17.4, -4.4), (-16.6, -2), (-16.8, 3.2), (-30, 4)], seed=1); mid = shelf("shelf_m", [(-9.4, -.4), (-8.2, -4.2), (-2, -5), (2.6, -4.2), (3.4, -1.6), (3.4, 5), (0, 8.4), (-8, 7.4), (-9.6, 2.6)], seed=2)
    right = shelf("shelf_r", [(16.9, -2.4), (18, -4.8), (30, -5.2), (30, 6), (16.8, 6), (16.2, 1.4)], seed=3); low = shelf("shelf_low", [(-1.0, -8.0), (1.6, -7.6), (5.4, -8.2), (5.8, -10.8), (2.4, -11.6), (-1.2, -10.6)], -2.2, seed=4, depth=4)
    shelf("pool_w", [(8.2, -.5), (13.0, .2), (12.9, 2.2), (11.9, 3.2), (11.6, 6), (12.4, 10), (8.2, 10)], -.02, seed=5, amp=.15); shelf("pool_e", [(15.4, .1), (18, -.3), (18, 10), (16.4, 10), (16.9, 6), (16.3, 3.2), (15.5, 2.2)], -.02, seed=6, amp=.15)
    for n, pts, m, s in (("ruts", [(-30, -2.6), (-17, -2.4), (-17, .6), (-30, 1.0)], "rock_light", 7), ("tread", [(-9, -2.6), (3.2, -3.0), (3.2, -.2), (-2, .4), (-9, .6)], "rock_light", 8), ("tread2", [(17.4, -2.6), (30, -2.4), (30, 1.2), (17.4, .8)], "rock_light", 9), ("turf", [(-8.6, 3.4), (-3.2, 3.6), (-2.4, 7.0), (-8.6, 6.6)], "grass", 10), ("turf2", [(19, 2.4), (28, 2.6), (28, 5.4), (18.6, 4.6)], "grass", 12), ("turf3", [(-28, -4.6), (-19, -4.2), (-19.4, -3.2), (-28, -3.2)], "grass", 13), ("turf4", [(-.8, -9.8), (1.4, -8.2), (1.6, -10.8), (-.4, -10.6)], "moss", 14)): patch(n, wobble([P(*p) for p in pts], .45, .7, s), -2.17 if n == "turf4" else .03, m)
    cliff_road([P(-18.6, -1.2), P(-15, -.7), P(-11.4, -.6), P(-7.4, -1.3)], 3.3, .06, seed=1); cliff_road([P(2.0, -1.5), P(5, -1.6), P(8.6, -1.7), P(11.4, -1.1), P(14.2, -.7), P(18.2, -1.4)], 3.3, .06, seed=2)
    x, y = P(1.5, -4.22); rock_steps(x, y, math.pi / 4 + TILT + .11, 2.0, 12, 0, .183)

    # the wall above: rows of pillars, higher with every row
    rows = []
    for k in range(9):
        a = -29.0 + .6 * (k % 3)
        while a < 30:
            b_ = line(BACK, a) + .9 + k * 1.75 + g.uniform(-.5, .5); r = (g.uniform(1.0, 1.75) if k == 0 or 10 < a < 18.5 else g.choice((1.1, 1.4, 1.8, 2.3, 3.0)) * g.uniform(.9, 1.1)) * (1 + .05 * k);  # a few great masses among small ones
            top = (3.4, 5.8, 8.0, 9.8, 11.4, 12.8, 14, 15, 16)[k] * g.uniform(.78, 1.16) + 1.6 * math.sin(a * .45 + k * .3)
            if k and 12.2 < a < 16.2: top = min(top, 9.6 - .0 * k) if k > 0 else top
            if not (k == 0 and 11.4 < a < 17.2): rows.append((*P(a, b_), -1.2, max(1.6, top), r))
            a += r * g.uniform(.95, 1.35)
    crags("cliff", rows)
    # the wall below, broken into steps down to the water; the first row hides the cut edge of every shelf
    rows, g = [], random.Random(5)
    for k in range(4):
        a = -29.0 + .5 * k
        while a < 30:
            off = (-.35, .7, 1.9, 3.1)[k]; b_ = line(EDGE, a) - off + g.uniform(-.35, .35); r = g.uniform(.9, 1.6); top = (-.40, -2.0, -4.1, -5.6)[k] + g.uniform(-.45 if k == 0 else -.7, .2)
            on_low = -2.4 < a < 6.8 and -12.4 < b_ < -6.2; steps_ = .2 < a < 3.0 and -8.6 < b_ < -3.6
            if not (13 < a < 15.6 and k < 3): rows.append((*P(a, b_), -8.0, min(top, -2.7) if on_low else min(top, -2.9) if steps_ else min(top, -.22), r))
            a += r * (g.uniform(.75, 1.0) if k == 0 else g.uniform(.95, 1.3))
    rows += [(*P(a, b_), -8, -2.75 + g.uniform(-.7, 0), g.uniform(1.0, 1.5)) for a, b_ in ((-1, -9), (.6, -10.6), (2.4, -9.4), (4.4, -9.4), (5.6, -10), (3.2, -11.2), (1.4, -8.4), (4.6, -8.2))] + [(*P(a, b_), -8, t, r) for a, b_, t, r in ((-2.4, -9.2, -4.4, 1.3), (7.0, -9.2, -4.6, 1.4), (2.0, -12.6, -5.0, 1.3), (5.0, -12.2, -4.8, 1.2), (-.6, -12, -5.2, 1.2), (12.4, -1.0, -3.2, 1.3), (16.4, -1.0, -3.4, 1.4), (14.3, 1.8, -1.6, 1.5))]
    for i, (a, b_) in enumerate(along([(6.0, -8.6), (6.1, -11.0), (2.4, -12.0), (-1.5, -10.9), (-1.4, -8.6)], .95)): rows.append((*P(a, b_), -8, -2.42 - .26 * (i * 2 % 3), .88 + .22 * (i * 3 % 4) / 3))
    crags("cliff_low", rows)
    # near bank and stones in the river
    rows = [(*P(a, b_ + g.uniform(-.6, .6)), -8.2, t + g.uniform(-.8, .8), r * g.uniform(.8, 1.25)) for a, b_, t, r in [(-27 + 2.3 * i, -17.6 - 1.6 * math.sin(i * .9) - (3.2 if 6 < i < 17 else 0), -4.9, 1.9) for i in range(24)] + [(-27 + 2.6 * i, -21 - (2.6 if 5 < i < 15 else 0), -3.4, 2.3) for i in range(21)] + [(-26 + 3 * i, -24.6 - (1.6 if 5 < i < 13 else 0), -2.4, 2.6) for i in range(18)] + [(2 + 3 * i, -28 - .2 * i, -1.6, 2.7) for i in range(9)] + [(8 + 3 * i, -31.5, -1.0, 2.8) for i in range(7)]]
    rows += [(*P(a, b_), -8, t, r) for a, b_, t, r in ((-13.4, -10.6, -5.7, 1.1), (-11.8, -11.8, -6.0, .8), (-4.4, -14.8, -5.8, 1.0), (9.8, -11.6, -5.5, 1.3), (11.4, -12.8, -6.0, .9), (18.4, -13.2, -5.8, 1.0), (-21.4, -12.4, -5.6, 1.2), (14.2, -7.4, -6.0, .8))]
    crags("near_rocks", rows)

    # waterfall, pool, second fall under the bridge
    b = Build("water_pool"); b.add([(*P(a, c), -.35) for a, c in ((13.2, .7), (15.3, .7), (16.4, 2.6), (17.4, 6), (16.8, 13), (11.8, 13), (11, 6), (11.8, 2.8))], [tuple(range(8))], "water"); b.done(block=False); crags("pool_bed", [(*P(14.2, 5), -8, -2.6, 4.4)], block=False)
    fall = lambda t: (*P(14.2 + .2 * math.sin(t * 5), 9.6 - 1.7 * t ** .6), 9.9 - 10.2 * t ** 1.25); falling_water("water_fall", [(*P(14.2, 12), 10.0), (*P(14.2, 10.4), 9.98)] + [fall(k / 12) for k in range(13)], 1.7, 2.5, 1); splash([(*P(14.2, 7.6), 1.3), (*P(13.4, 7.4), .7), (*P(15.2, 7.4), .7)], -.33)
    falling_water("water_fall2", [(*P(14.2, 1.8), -.34), (*P(14.2, .8), -.36), (*P(14.2, .3), -.8)] + [(*P(14.2 + .1 * math.sin(k), .1 - .28 * k), -.8 - 5.7 * (k / 8) ** 1.1) for k in range(1, 9)], 1.7, 2.6, 2); splash([(*P(14.2, -2.6), 1.5), (*P(13.2, -3.2), .8), (*P(15.2, -3.3), .8)] + [(*P(a, c), r) for a, c, r in ((9.0, -12.7, .8), (-13.8, -11.6, .7), (-4.6, -15.8, .6), (18.2, -14.2, .6), (-21.4, -13.6, .7), (14.2, -8.2, .5))], -6.47)
    for i, (a, c, r) in enumerate(((11.6, 3.4, .5), (11.4, 5.6, .7), (12.5, 1.9, .4), (16.4, 3.4, .5), (17.1, 5.4, .7), (15.8, 1.9, .4), (12.2, 8.2, .9), (16.6, 8.2, .9))): b = Build("pool_stone"); hewn_stone(b, *P(a, c), -.8, 2.2 * r, 1.8 * r, .8 + .95 * r, i, i + 30, ("rock_light", "rock", "stone")[i % 3]); b.done(block=r > .45)

    # rest ledge: pavilion, pedlar, the wrecked cart and the volley that stopped it
    pavilion(*P(-5.4, 3.6), 4, 1.9, base=.35, h=2.8, rise=1.9, frame="wood", steps=(0, 1)); booth(*P(-1.2, 4.0), .55, "fruit", 3.0, ("cloth_blue", "cloth_pale"), seed=3); jars(*P(1.0, 3.0), 2, 2); baskets(*P(.8, 1.8), n=3); cart(*P(-3.6, .6), rz=.5, load="jars"); banner(*P(-7.6, .9), h=4.6, cloth="cloth_red", rz=.2)
    wrecked_cart(*P(2.0, -.3), .06, .3); arrows([P(.2 + r * math.cos(k * 2.4), -2.6 + .55 * r * math.sin(k * 2.4)) for k, r in ((k, g.uniform(1.1, 2.2)) for k in range(9))] + [P(5.4 + g.uniform(-1.5, 2.5), -1.8 + g.uniform(-1, 1)) for _ in range(6)], .06); fire(*P(-4.4, -2.55), 0, .95)
    stele(*P(17.9, 3.3), .5, h=2.6); wayside_shrine(*P(1.0, -10.4), -2.2, .4); garden_lantern(*P(20.6, 3.5)); cargo(*P(25.4, 2.4), n=3); road_gate(*P(-19.2, -1.0), math.pi / 4 + TILT); weapon_rack(*P(-21.6, .9), 0, .6); rail([P(-28, -4.0), P(-21.6, -4.2), P(-18.2, -4.0)], seed=3); rail([P(18.6, -4.4), P(23, -4.7), P(28, -4.8)], seed=4); rail([P(-7.6, -3.9), P(-3.2, -4.5), P(.2, -4.4)], seed=5)

    # pines and scrub
    for i, (a, c, z, h, ln, ang) in enumerate(((-24.4, 2.2, 0, 6.4, 1.6, -.9), (-13.4, 3.2, 3.6, 4.6, 2.2, -1.0), (-8.4, 6.6, .0, 6.6, 1.5, -.7), (2.6, 5.4, 0, 6.0, 1.8, -.6), (6.6, 2.6, 4.4, 5.2, 2.6, -.9), (10.0, 6.6, 5.4, 4.6, 1.4, -1.8), (18.4, 6.4, 4.0, 5.0, 2.0, -.4), (22.6, 4.2, 0, 6.6, 1.6, -1.2), (-20, 6, 6.6, 5, 1.6, -1), (-3.4, 10.0, 7.0, 5.0, 1.8, -.8), (5.5, -9.0, -2.3, 3.6, 1.4, .8), (-22.6, -18.4, -4.2, 6.6, 1.4, .6), (-18.2, -20.4, -3.4, 5.6, 1.2, .9), (18.4, -19.2, -3.8, 6.4, 1.4, 2.4), (22.4, -17.6, -4.2, 5.6, 1.2, 2.2), (-8.6, -22.6, -3.4, 4.8, 1, 1), (8.6, -23, -3.2, 5, 1, 2), (27, 5, 5, 5, 1.4, -1), (-27.4, 6.0, 5.6, 5, 1.4, -1))): pine(*P(a, c), z, h, ln, i, ang)
    for i, (a, c, z) in enumerate(((-26, -3.8, 0), (-20.4, -3.9, 0), (-17.6, 2.0, 0), (-8.6, 4.4, 0), (-2.8, 6.4, 0), (3.0, 2.6, 0), (-6.0, -4.2, 0), (18.6, 3.8, 0), (25, -4.4, 0), (23.0, -4.1, 0), (-.6, -9.9, -2.2), (4.9, -9.0, -2.2), (10.2, 4.6, 0), (24.4, 4.2, 0), (-23.6, -16.6, -4.9), (-13, -19, -4.6), (0, -21.6, -4.4), (12, -20.4, -4.6), (24, -16.6, -4.6))): shrub(*P(a, c), z, .5 + .1 * (i % 4), "leaf" if i % 3 else "leaf_pale", i)
    grass([P(a, c) for a, c in scatter([(-28, -4.6), (-17.6, -4.2), (-17.6, 2), (-28, 2.4)], 60, 1) + scatter([(-8.4, -4.2), (2.8, -4.4), (3, 4), (-1, 6.6), (-8.4, 6)], 70, 2) + scatter([(17.8, -4.6), (28, -4.8), (28, 4.8), (17.8, 4.2)], 70, 3) if abs(c + .8) > 1.4], .02, .3); grass([P(16.45 + .25 * math.sin(i * 2.2), .3 + .22 * i) for i in range(12)], 0, .28)
