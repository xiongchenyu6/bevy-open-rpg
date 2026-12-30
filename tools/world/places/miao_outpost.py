"""南疆前哨: mountain post on the Miao road. Stilt houses over a stone shelf, watchtower, rice terraces, war drum, edge of the thunder pool."""
import math

from kit import *
from props_miao import *

SIZE, CENTRE, MOODS = (48, 30), (0, 0, 0), ("highland",)
LIGHTS = {"highland": (((46, 0, 62), 4.0, (1.0, .93, .78)), ((.48, .68, .95), .85), .1)}
C = compose(.56, 1.5, -2.5)
A = lambda s, t, face=-45, reach=1.2: (*[round(v, 2) for v in st(s, t)], face, reach)
ANCHORS = {"spawn": A(-20.6, -11.6, 45), "rest": A(-7.4, -3.4), "fight1": A(.6, -2.4), "guide": A(5.6, 1.6), "market": A(12.4, 2.2), "spring": A(16.4, 3.3, 135),
           "chest": A(.3, -12.7, 0), "exit": A(22.6, 2.2, 45)}
MOVED = {"rest": (-0.77, -9.65, -45, 1.2)}  # on the map, since the painting is done
ROAD = [(-27, -16), (-19, -10.6), (-13, -6.2), (-6, -2.6), (2, -1.6), (9, .6), (14, 1.2), (19, 1.6), (24, 2.6), (30, 5), (44, 12)]
DOWN = [(1.6, -3), (2.0, -7), (.8, -10.4), (-.2, -14.6)]
OUTLET = [(13.0, -15), (14.2, -18), (14.8, -20.6)]
STREAM = [(20.6, 26), (19.4, 14), (19.4, 7), (18.8, 1.6), (17.6, -5), (13.5, -11)]


def paddy(s, t):
    """terrace number and how far into it, or None"""
    if s < 6.6 + .5 * math.sin(t) or t < 7.2 or near(STREAM, s, t) < 1.5: return None
    f = (t - 7.4 + 1.1 * math.sin(s * .33 + 1) + .5 * math.sin(s * .8) + .8 * nz(s, t, .2)) / 2.5
    return (min(int(f), 5), f % 1 if f < 6 else .5) if f > 0 else None


stream_z = lambda t: -.55 + (.40 * (t - 7) if t > 7 else 0) + (t - 1) * .10 * (t < 1)
tea = lambda s, t: (-6.9 - t + .6 * math.sin(s * .5)) / 2.6


def h(s, t):
    z = .10 * nz(s, t, .35) + .04 * nz(s, t, 1.3, 2)
    z += 2.6 * ease(8.0, 8.5, t + .3 * nz(s, 0, .5)) * (1 - ease(.2, 1.2, s)) + .34 * clamp(t - 14, 0, 9) * (1 - ease(2, 7, s))        # house shelf, wooded hill
    z += ease(3.6, 5.8, t) * (1.0 + .22 * max(0, t - 9)) * ease(-.2, .8, s) * (1 - ease(5.2, 7, s))                          # tower knoll
    q = paddy(s, t)
    if q: z = .68 + .75 * q[0] + .30 * (1 - ease(.20, .30, q[1]))
    elif t > 7.2 and s > 6.6: z = max(z, stream_z(t) + .8)
    if s < 2.6:                                                                                                              # tea terraces step down to the valley
        k = tea(s, t)
        if k > 0: z -= (min(int(k), 6) + ease(.0, .16, k % 1)) * .8 * ease(.6, -1.2, s) * ease(-17, -13.5, s)
        z -= .26 * max(0, -t - 9.5) * (1 - ease(-17, -13.5, s))
    z -= 1.3 * ease(-7.5, -11, t) * ease(-1.2, .6, s)
    r = math.hypot((s - 10.6) / 8.6, (t + 13.6) / 5.2) + .14 * nz(s, t, .3, 4)
    z -= 1.7 * (1 - ease(.82, 1.06, r))
    if .9 < r < 1.35: z = max(z, -1.42 + .25 * nz(s, t, .9, 5))
    z -= cliff(-19.8 - t - .5 * math.sin(s * .3), 17, 7.5, s, t)
    d = near(OUTLET, s, t)
    if d < 1.5 and t > -21: z = min(z, -2.0 + 1.2 * ease(.75, 1.4, d))
    d = near(STREAM, s, t)
    if d < 2.2: k = 1 - ease(.75, 1.5 + .2 * nz(s, t, 1), d); z = z * (1 - k) + (stream_z(t) - .5) * k
    return z


def mask(s, t):
    road = 1.25 - .55 * near(ROAD, s, t); plaza = 1.15 - math.hypot((s - 1) / 11, (t + .4) / 4.6) ** 3
    r = math.hypot((s - 10.6) / 8.6, (t + 13.6) / 5.2)
    return (clamp(max(road, plaza, 1.1 - .7 * near(DOWN, s, t)) * (t > -7 or near(DOWN, s, t) < 2 or near(ROAD, s, t) < 3)), clamp(1.3 - 5 * abs(r - 1.0)), clamp(1.2 - .9 * (near(STREAM, s, t) - .9)) * .8 if paddy(s, t) is None else 1)


def build():
    ready(); on = lambda s, t: (*st(s, t), h(s, t))
    land("hillside", h, mask, dry=lambda s, t: not (near(STREAM, s, t) < 1.05 or near(OUTLET, s, t) < 1.1 or (h(s, t) < -1.62 and math.hypot((s - 10.6) / 8.6, (t + 13.6) / 5.2) < 1.15) or (paddy(s, t) and paddy(s, t)[1] > .24)))
    pool("water_pool", -2.3 + .75, lambda s, t: h(s, t) if math.hypot((s - 10.6) / 8.6, (t + 13.6) / 5.2) < 1.12 or near(OUTLET, s, t) < 1.1 else 9, 0, -20.3, 22, -6)
    terrain("water_stream", -20, -20, 40, 40, lambda x, y: stream_z(ts(x, y)[1]), "water", .4, False, lambda x, y: near(STREAM, *ts(x, y)) < 1.7 and ts(x, y)[1] > -9)
    for n in range(6):
        level = lambda x, y: (lambda q: q and (q[0] == n and q[1] > .19 or q[0] == n + 1 and q[1] < .14))(paddy(*ts(x, y)))
        terrain("water_paddy", -45, -10, 45, 50, lambda x, y: .8 + .75 * n, "water", .3, False, lambda x, y: level(x, y) and seen(*ts(x, y), 2, 5))
    rice = Build("grass_rice"); r = random.Random(5)
    for i in range(-10, 90):
        for j in range(40):
            s, t = 6 + i * .36 + r.uniform(-.05, .05), 7.4 + j * .42 + r.uniform(-.05, .05); q = paddy(s, t)
            if q and .3 < q[1] < .95 and seen(s, t, 3, 0) and nz(s, t, .13, 8) < .22:
                for k in range(6): a = k * 1.05 + r.random(); rice.leaf((*st(s, t), .8 + .75 * q[0]), (math.cos(a) * .4, math.sin(a) * .4, 1), r.uniform(.30, .46), .05, "rice" if k % 3 else "grass_pale", .25)
    rice.done(block=False)

    # shelf wall, stairs, houses
    drywall([(-26, 8.0), (-9.6, 8.0)], -.1, 2.5, seed=1); drywall([(-7.7, 8.0), (.4, 8.1)], -.1, 2.5, seed=2); drywall([(-9.6, 8.0), (-9.6, 9.0)], -.1, 2.5, seed=3)
    flight(-8.65, 8.6, 0, 1.6, 13, 2.62, .2, .34, seed=1, walls=h, riser="stone_dark")
    stilt_house("house_a", -15.2, 9.0, 2.62, .06, 9.0, 4.8, 2.6, 5, "tile", seed=1); stilt_house("house_b", -3.6, 9.3, 2.62, -.05, 6.6, 4.4, 2.6, 4, "bark", 2.0, seed=2)
    stilt_house("house_c", -10.6, 17.2, 4.2, .15, 7.6, 4.6, 1.2, 4, "bark", seed=3, corn=False); stilt_house("house_d", -21.5, 17.5, 4.4, -.2, 7.0, 4.6, 1.2, 4, "tile", seed=4, corn=False)
    stilt_house("house_e", 13.2, 19.8, 4.9, -.12, 7.0, 4.4, .9, 4, "tile", seed=5)
    watchtower(3.0, 7.4, h(3, 7.4) - .05, .12, 4.6)
    for k in range(3): boulders([(1.4 + 1.3 * k, 4.5 + .3 * (k % 2), .5 + .1 * k)], h, seed=k)

    # square: drum, market, camp
    flags("flags", lambda s, t: math.hypot((s - 6.5) / 8.2, (t - 1.6) / 3.0) + .3 * nz(s, t, .5, 3) < .95 and h(s, t) > -.4, h, .85, seed=2, box=(-3, -4, 16, 6))
    drum_shed(7.4, 4.9, h(7.4, 4.9) - .05, -.1); market_stall(12.6, 4.7, h(12.6, 4.7), -.08); baskets(*st(15.0, 4.4), h(15, 4.4), 4, ("chilli", "corn", "leaf_pale", "clay")); batik_line(-21.0, 3.4, h(-20.8, 3.2), .35, 4.2, 4)
    bonfire(-9.6, -5.0, h(-9.6, -5.0) + .02, .46, 3); log_seats(h, (-9.15, -3.6, -.65), (-10.8, -5.6, 1.55)); crates(-14.4, 3.6, h(-14, 3.6), 3); table(*st(-13.0, .6), h(-13, .6), .5); jars(*st(-4.8, 4.0), 3, 2, h(-4, 4.2)); cart(*st(-2.6, 3.2), h(-2.6, 3.2), 2.2)
    drying_rack(*st(-17.4, 2.6), h(-17, 2.6), C + .1)
    lusheng_pole(-9.2, -.4, h(-9.2, -.4), 4.9, 0, -.35); lusheng_pole(16.3, 6.0, h(16.3, 6) - .05, 4.4, 1, -.45)
    plank_bridge(*st(19.0, 1.7), C + .08, 4.0, 2.4, .12); deck(19.0, 1.7, .10, .08, 4.2, 2.3); spout(17.2, 5.0, h(17.2, 5.0), -.3)

    # thunder pool: burnt tree, marked stones, chained bronze pillars
    for i, (s, t, k) in enumerate(((4.0, -8.0, 1.3), (7.6, -7.0, 1.7), (11.8, -7.2, 1.35), (20.0, -9.6, 1.9), (20.6, -14.6, 1.5))): bolt_stone(s, t, h(s, t), k, i)
    split_tree(20.6, -6.2, h(20.6, -6.2), 4.6, 2, "rune"); V = lambda s, t, z: (*st(s, t), z); b = Build("pool_chain")
    for i, (s, t, k) in enumerate(((7.4, -12.6, 4.9), (10.2, -14.4, 5.9), (13.4, -12.4, 5.2))): bronze_pillar(s, t, -3.3, k, .21, i + 4, i == 1)
    for (s0, t0, z0), (s1, t1, z1) in (((7.4, -12.6, -.45), (10.2, -14.4, -.82)), ((10.2, -14.4, -.82), (13.4, -12.4, -.3))): chain(b, [V(s0 + (s1 - s0) * q, t0 + (t1 - t0) * q, z0 + (z1 - z0) * q - 2.4 * q * (1 - q)) for q in (0, .12, .25, .38, .5, .62, .75, .88, 1)], .12)
    b.done(block=False)
    r = random.Random(3); ring = [(10.6 + math.cos(a) * 8.9 * k, -13.6 + math.sin(a) * 5.5 * k) for a, k in ((i * .24, r.uniform(.94, 1.06) - (.13 if .2 < i * .24 < 2.9 else 0)) for i in range(26))]  # under the high bank they stand in the water
    boulders([(s, t, r.uniform(.35, .95)) for s, t in ring if near(DOWN, s, t) > 1.5 and near(OUTLET, s, t) > 1.3], h, seed=4); boulders([(20.8, 4.6, .6), (17.0, -2.4, .5), (20.6, -1.8, .7), (17.4, 8.4, .5), (17.4, -8.2, .9), (19.0, -11.0, .75), (21.0, 7.5, .55), (20.9, 9.9, .65), (21.2, 8.6, .8), (-20.2, -4.4, .9), (-22.4, -6.0, .7), (-21.8, -2.8, .5)], h, seed=6)

    tree(*on(25.2, -9.0), 5.0, 2.0, "maple", 7); tree(*on(27.6, .2), 5.4, 2.0, "leaf", 9)
    flags("cobbles", lambda s, t: near(ROAD, s, t) < 1.15 and nz(s, t, .55, 6) > -.05 and not (-3 < s < 17 and t > -2) and abs(s - 19) > 2.6, h, .55, .09, seed=4, lift=.03); flags("cobbles", lambda s, t: near(DOWN, s, t) < .75 and nz(s, t, .6, 2) > -.15, h, .6, .10, seed=5, lift=.03)
    for i, (s, t) in enumerate(spread(46, 12, lambda s, t: near(ROAD, s, t) > 2.6 and near(DOWN, s, t) > 1.8 and paddy(s, t) is None and near(STREAM, s, t) > 1.8 and -18 < t < 6 and math.hypot((s - 10.6) / 8.6, (t + 13.6) / 5.2) > 1.15 and not (-15 < s < 1 and t < -6) and not (-19 < s < 17 and t > -3) and seen(s, t, h(s, t), 0))): shrub(*on(s, t), .3 + .1 * (i % 5), "fern" if i % 3 else "leaf_pale", i)

    # tea on the lower terraces
    for k in range(0, 5):
        line = [(s * .5, -6.9 - (k + .55) * 2.6 + .6 * math.sin(s * .25)) for s in range(-32, 4)]
        for i, (s, t) in enumerate(along(line, .95)):
            if seen(s, t, h(s, t), 1) and near(DOWN, s, t) > 1.6 and near(ROAD, s, t) > 2.4 and -15 < s < -1.4: shrub(*on(s, t), .55 + .08 * (i % 3), "fir_pale" if i % 4 else "leaf", i)
    for k in range(5): drywall([(s, -6.9 - k * 2.6 - .28 + .6 * math.sin(s * .5)) for s in (-13.6, -12.2, -10.6, -9, -7.4, -5.8, -4.2, -2.6, -1.4)], lambda s, t, k=k: -.8 * (k + 1) - .1, -.8 * k - .02, .4, seed=20 + k, cap=False)

    # frontier gate and palisade across the road, the gorge below
    log_gate(-16.0, -8.3, h(-16, -8.3) - .05, .6508, 3.6); palisade([(-17.3, -5.9), (-18.6, -2.2), (-19.6, 1.6)], h, 2.0, 1); palisade([(-14.7, -10.9), (-14.2, -13.2)], h, 1.7, 2)
    cloudsea(-9.6, h, lambda s, t: t < -20.5, .34, 2, .5, .24, colour=(.22, .31, .44)); peak(13, -44, -17, 3.6, 8.5, 3); peak(25, -38, -17, 2.8, 6.5, 5); waterfall([(14.4, -18.9), (14.8, -20.6), (15.2, -22.2), (15.6, -24.4), (15.9, -27)], h, -1.54, 1.55, -12.6)
    crags('cliff', h, lambda s, t: -16 < h(s, t) < -2.1 and t < -20.4 and seen(s, t, h(s, t), 2) and abs(s - 15) > 1.7, 150, 3, keep=lambda s, t, top: h(s, t) > -11.3)
    bare_faces("faces", h, lambda s, t: (s > -2.4 and t < -13.5 or t < -19.9) and math.hypot((s - 10.6) / 8.6, (t + 13.6) / 5.2) > 1.18 and near(OUTLET, s, t) > 1.25 and abs(s - 15) > 1.3 and near(DOWN, s, t) > 1.2 and h(s, t) > -11.3 and seen(s, t, h(s, t), 1), 3, (.45, 1.5))
    boulders([(-12 + i * 1.55, -19.7 - .5 * math.sin((-12 + i * 1.55) * .3) + .5 * nz(i, 2, 1), .45 + .4 * abs(nz(i, 5, .9))) for i in range(24) if abs(i * 1.55 - 26.6) > 1.5], h, seed=8)

    # woods
    clear = lambda s, t: near(ROAD, s, t) > 2.2 and near(DOWN, s, t) > 1.6
    for i, (s, t, k) in enumerate(((-24, 13.2, 7.5), (-16.4, 21, 7), (-5.2, 19.6, 8), (-1.4, 16.6, 7.0), (2.4, 19.4, 7.5), (5.6, 21.6, 7), (-6.6, 23, 7), (.4, 23.4, 8), (-24.6, 21, 8), (-23.6, 5.0, 7.5), (22.8, 22, 7), (24.6, 10.6, 7), (8.4, 24, 7), (-24.2, -1.0, 6.5), (-22.0, -5.6, 6.0), (-25.0, -8.0, 7), (-20.4, -16.6, 4.4), (-17.2, -17.8, 5.0), (27.6, -7.6, 6.5), (30.0, -3.0, 7), (23.6, -17.6, 5.5), (26.4, -13.6, 6.5), (33, 2, 7), (-4.6, 29, 8), (-12, 24, 7.5), (-16, 27, 8), (-9, 31, 8), (4, 28, 7.5), (-28, 6, 7), (-27, 11, 8), (-29, -2, 6.5), (-3, 34, 8))): fir(*on(s, t), k, i)
    tree(*on(-6.4, 14.6), 5.4, 2.0, "maple", 3); tree(*on(23.6, 6.4), 5.2, 1.9, "leaf", 5); banana(*on(-10.8, 6.6), 2.5, 2); banana(*on(.4, 6.8), 2.3, 4); bamboo(*on(-21.6, 7.0), 12, 5.6, 1.0, 3)
    treefern(24.6, -12.0, h(24.6, -12), 2.8, 2.0, 1); treefern(5.2, -18.6, h(5.2, -18.6), 2.0, 1.9, 2); treefern(18.2, -20.6, h(18.2, -20.6), 2.4, 2.1, 3)
    ferns([(s, t, .5 + .5 * abs(nz(s, t, 1))) for s, t in spread(100, 9, lambda s, t: s < -15 and t < -6 and clear(s, t) and seen(s, t, h(s, t), 1), (-38, -32, -14, -2)) + spread(150, 4, lambda s, t: clear(s, t) and seen(s, t, h(s, t), 1) and ((t < -8 and (s < -14 or s > 3.6) and h(s, t) > -1.5) or (t > 13 and s < 5)))], h)
    free = lambda s, t: clear(s, t) and paddy(s, t) is None and mask(s, t)[0] < .75 and h(s, t) > -8 and near(STREAM, s, t) > 1.4 and not (1 < s < 20 and -20 < t < -7.5 and h(s, t) < -1.6)
    tufts(spread(2900, 6, lambda s, t: free(s, t) and seen(s, t, h(s, t), 1), (-38, -32, 34, 32)), h, .30, flowers=.12)
    tufts(spread(160, 8, lambda s, t: abs(mask(s, t)[0] - .8) < .15 and t > -7), h, .18)
