"""百越灵道: a spirit road of broken slabs through the thunder marsh. Ring of bronze pillars where the qilin was chained, wish banyan, talisman poles, tree ferns."""
import math

from kit import *
from props_miao import *

SIZE, CENTRE, MOODS = (48, 30), (0, 0, 0), ("marsh",)
LIGHTS = {"marsh": (((44, 0, -30), 3.0, (.84, 1.0, .86)), ((.30, .56, .56), 1.0), .5)}
C = compose(0)
A = lambda s, t, face=-45, reach=1.2: (*[round(v, 2) for v in st(s, t)], face, reach)
ANCHORS = {"spawn": A(17.4, -17.2, 180), "guide": A(9.2, -11.4), "fight1": A(3.0, -9.4), "elite": A(-10.6, -.6), "story": A(-.2, 5.2, 135), "spring": A(-15.6, -6.8, 180),
           "chest": A(11.2, -3.0), "exit": A(16.2, 14.2, 90), "event": (-8.7, -2.0, 60, 1.2)}
ROAD = [(27, -23), (17.4, -17.2), (10, -12.4), (3, -9.4), (-4.5, -7.2), (-9.6, -3.4), (-10.4, 1.4), (-6.4, 6.2), (0, 7.4), (6.4, 9.6), (11, 11.4), (16.4, 15.2), (24, 24)]
SIDE = [(-10.6, -3.4), (-15.8, -7.0)]
RING = (0, 7.4, 5.3)
LEVEL = -.5
ISLES = [(3.0, -9.2, 5.2, 4.6), (-10.8, -.8, 4.9, 5.2), (*RING[:2], 6.5, 6.7), (12.6, .4, 4.8, 5.2), (-17.2, -8.6, 4.0, 3.8), (14.5, 14.8, 5.6, 5.0), (17, -17, 6.4, 5.2), (-20, -20.5, 3.4, 2.4), (-5.5, -17.5, 2.0, 1.6), (-9.6, -15.5, 2.8, 2.0)]
GAPS = [(-4.4, -7.2, 1.9), (7.6, 10.1, 1.5)]


def h(s, t):
    q = .9 * nz(s, t, .28, 1) + .35 * nz(s, t, .9, 2); land_ = -1
    for a, b, ra, rb in ISLES: land_ = max(land_, (1 - math.hypot((s - a) / ra, (t - b) / rb)) * min(ra, rb))
    land_ = max(land_, 2.0 - near(ROAD, s, t), 1.5 - near(SIDE, s, t))
    bank = max((t - 17.5 - .22 * s) if s < 9 else (t - 20), (-19.5 - s) * .9 + (t - 4) * .4, (s - 21) * .9 + abs(t - 1) * -.02, (-23.5 - t) + (s - 3) * .25)      # jungle shore round the marsh
    for a, b, r in GAPS: land_ = min(land_, math.hypot(s - a, t - b) - r) if near(ROAD, s, t) < 3 else land_
    d = max(land_, bank) + q * .8
    z = LEVEL - .75 + 1.15 * ease(-1.1, 1.0, d) + .10 * nz(s, t, .8, 3) + .28 * clamp(bank - .5, 0, 14) + .7 * ease(.8, 3.5, bank) * abs(nz(s, t, .25, 6))
    r = math.hypot(s - RING[0], t - RING[1])
    if r < 6.4: z = z * ease(5.3, 6.4, r) + .22 * (1 - ease(5.3, 6.4, r))
    return z


def mask(s, t):
    z = h(s, t); w = clamp(1.25 - (z - LEVEL) * 2.2)
    return clamp(1.15 - .5 * near(ROAD, s, t)) * .95, 0, w


def build():
    ready(); nature("bog", (.030, .098, .040), (.070, .150, .048), (.085, .095, .080), path=(.105, .090, .060), wet=(.026, .036, .026)); r = random.Random(11)
    land("bog_ground", h, mask, "bog", dry=lambda s, t: h(s, t) > LEVEL - .10 and (near(ROAD, s, t) < 4.6 or near(SIDE, s, t) < 3.6 or math.hypot(s - 12.6, t - .4) < 6)); water(LEVEL, 60)
    dry = lambda s, t, k=.25: h(s, t) > LEVEL + k; clear = lambda s, t, k=2.0: near(ROAD, s, t) > k and near(SIDE, s, t) > k - .6 and math.hypot(s - RING[0], t - RING[1]) > 6.2
    on = lambda s, t: (*st(s, t), h(s, t))

    # the road: slabs with some missing, plank crossings where it has sunk
    road = lambda s, t: near(ROAD, s, t) < 1.35 + .25 * nz(s, t, .6) and nz(s, t, .75, 4) > -.34 and dry(s, t, .12) and math.hypot(s - RING[0], t - RING[1]) > 5.6
    flags("road", road, h, .92, .06, seed=3, lift=.07); flags("road", lambda s, t: near(SIDE, s, t) < .8 and nz(s, t, .7, 5) > -.2 and dry(s, t, .1), h, .75, .09, seed=4)
    for (s, t, L), a in zip(GAPS, (math.atan2(2.2, -7.5) + math.pi, math.atan2(2.2, 6.4))): plank_bridge(*st(s, t), C + a, L * 2 + 1.9, 2.3, .06, rails=s < 0); deck(s, t, .05, a, L * 2 + 2.3, 2.2)
    stones([st(s, t) for s, t in ((6.7, -6.6), (7.5, -5.9), (8.3, -5.2), (9.2, -4.6))], LEVEL + .14, .58, "cobble", 2); stones([st(5.8, -5.6)], LEVEL + .16, .62, "cobble", 5); deck(8.0, -5.4, LEVEL + .2, .62, 5.6, 1.35)

    # ring of the chained qilin
    ring_paving("ring", *RING[:2], .24, .9, RING[2], .55, .85, tones=("cobble", "cobble_dark", "cobble"), seed=2, skip=lambda d, a: noise.noise(Vector((math.cos(a) * d, math.sin(a) * d, 3)) * .8) < -.34)
    b = Build("shackle"); x, y = st(*RING[:2])
    with b.at(x, y, .28):
        b.lathe([(1.55, 0), (1.55, .08), (1.46, .12)], "bronze", 36)
        b.at(0, 0, .13); emblem(b, "star", 1.15, "gold", .05); b.stack.pop()
        for k in range(24): a = k * math.tau / 24; b.tube([(math.cos(a) * 1.28, math.sin(a) * 1.28, .11), (math.cos(a) * 1.28, math.sin(a) * 1.28, .2)], .05, "patina", 6)
    P = {}
    for i, (deg, hh, broke) in enumerate(((52, 5.6, 0), (128, 5.6, 0), (206, 4.6, 0), (-22, 5.2, 1))):
        a = math.radians(deg); s, t = RING[0] + math.cos(a) * 4.9, RING[1] + math.sin(a) * 4.9; bronze_pillar(s, t, .24, hh, .42, i, bool(broke), turn=0); P[i] = (*st(s, t), .24 + hh * (.42 if broke else .55))
    V = lambda s, t, z: (*st(s, t), z)
    chain(b, [P[0], V(2.0, 9.7, 1.3), V(1.5, 9.0, .40), V(.9, 8.6, .36), V(.5, 8.3, .4)], .15); chain(b, [P[1], V(-2.3, 10.0, 1.2), V(-1.9, 9.2, .38), V(-1.0, 9.4, .36), V(-.6, 10.1, .36)], .15)
    chain(b, [P[2], V(-4.2, 4.9, 1.0), V(-3.6, 4.7, .38), V(-2.6, 5.3, .36), V(-1.9, 5.0, .36), V(-1.4, 5.7, .36)], .15); chain(b, [P[3], V(3.9, 5.4, .9), V(3.4, 5.2, .38), V(2.5, 5.7, .36), V(1.8, 6.15, .38), V(1.36, 6.58, .50)], .15); b.done(block=False)
    b = Build("thunder_crack"); q = random.Random(12)  # thunder of the lock, still in the cracks of the last slab before the platform
    for (s0, t0), (s1, t1), n, w in (((-7.02, 4.70), (-5.98, 5.12), 11, .017), ((-6.62, 4.86), (-6.24, 4.52), 5, .012), ((-6.36, 5.0), (-6.42, 5.34), 4, .010)):
        line = [(s0 + (s1 - s0) * k / n + q.uniform(-.045, .045) * (0 < k < n), t0 + (t1 - t0) * k / n + q.uniform(-.06, .06) * (0 < k < n)) for k in range(n + 1)]
        b.tube([V(u, v, h(u, v) + .085) for u, v in line], [w * (1 - .75 * abs(2 * k / n - 1) ** 3) for k in range(n + 1)], "rune", 4)
    b.done(block=False)
    b = Build("paper_slip"); d, o = Vector((-.86, .51)), Vector((.51, .86)); vs = []  # a pale slip under the end of that chain, on the rim of the plate
    for k in range(5): p = Vector((1.62, 6.42)) + d * .17 * k; vs += [V(*(p - o * .13), .425 + .02 * (k % 2) + .012 * k), V(*(p + o * .13), .435 + .03 * (k == 4) + .012 * k)]
    b.add(vs, [(2 * k, 2 * k + 1, 2 * k + 3, 2 * k + 2) for k in range(4)], "cloth_pale"); b.done(block=False)
    for s, t, k in ((-6.0, 14.2, 2.0), (5.4, 12.8, 1.9)): bolt_stone(s, t, LEVEL - .12, k, int(k * 9), stone="stone_pale")
    b = Build("bronze_fallen")  # a pillar that went down in the marsh, its drum beside it
    with b.at(*st(-4.7, -15.7), LEVEL + .38, C + .35, 1, 0, math.pi / 2 + .09): pillar_shaft(b, .42, 4.7, random.Random(9), True, None); b.lathe([(0, .70), (.52, .70)], "slate", 20)
    with b.at(*st(-1.3, -16.7), LEVEL - .22, C + .3, 1, .72, .22): drum_body(b, .66)
    chain(b, [V(-4.0, -15.2, LEVEL + .5), V(-4.6, -16.0, -.1), V(-5.6, -16.9, .05), V(-6.2, -17.8, -.2)], .15); b.done()

    # talisman poles, ropes, lamps
    poles = [(20.6, -16.6, 0), (13.4, -11.6, 0), (8.0, -8.2, 1), (-1.4, -4.4, 1), (-9.15, 4.75, 0), (-13.6, 3.2, 1), (-8.2, 9.4, 0), (4.6, 13.6, 1), (9.2, 13.6, 0), (10.8, 17.4, 1), (19.8, 14.8, 0), (13.4, -16.8, 1), (-14.2, -3.0, 0)]
    for i, (s, t, c) in enumerate(poles): talisman_pole(s, t, h(s, t), 3.5 + .9 * abs(nz(i, 3, .7)) + .4 * c, i, .25 * nz(i, 1, .9))
    top = lambda i, d=-.45: (*poles[i][:2], h(*poles[i][:2]) + 3.4 + d)
    for i, j in ((1, 2), (6, 7), (7, 8), (8, 9), (4, 5)): talisman_rope(top(i), top(j), i, .55, .9)
    for i, (s, t) in enumerate(((14.6, -12.6), (5.8, -5.6), (-7.0, -1.2), (-12.2, 4.6), (11.2, 13.3))): z = max(h(s, t), LEVEL + .16); stone_lantern(*st(s, t), z, 1.05); light(s, t - .3, z + 1.3, (1, .62, .26), 60, .2)
    log_gate(18.0, 17.0, h(18, 17), .63, 3.8, 3.8, 2); lusheng_pole(13.0, 16.4, h(13.0, 16.4), 4.8, 2, .1, "rune")

    # spring: an old drum as its basin
    drum_spring(-17.6, -6.9, h(-17.6, -6.9) - .06)
    boulders([(-19.4, -5.6, .9), (-19.8, -8.4, .8), (-18.6, -4.2, .6)], h, seed=2)

    # wish banyan with paper slips, and older ones on the shore
    banyan(13.6, 1.0, h, size=1.18, seed=2, reach=5.4); b = Build("banner_wishes")
    for i in range(46): a, d = r.uniform(0, 6.3), r.uniform(1.6, 4.6); s, t = 13.6 + math.cos(a) * d, 1.0 + math.sin(a) * d; z = h(13.6, 1) + 3.7 + r.uniform(-.7, .6); b.tube([V(s, t, z + .6), V(s, t, z)], .008, "straw", 3); strips(b, *V(s, t, z), r.uniform(.5, .95), "talisman" if i % 3 else "cloth_red", .14, r, r.uniform(-.8, .8) + C)
    q = random.Random(77)
    for i in range(24): a, d = q.uniform(-2.85, -.3), q.uniform(4.1, 5.2); s, t = 13.6 + math.cos(a) * d, 1.0 + math.sin(a) * d; z = h(13.6, 1) + 4.1 + q.uniform(-.35, .35); b.tube([V(s, t, z + .8), V(s, t, z)], .012, "straw", 3); strips(b, *V(s, t, z), q.uniform(.7, 1.1), "talisman" if i % 4 else "cloth_red", .20, q, q.uniform(-.7, .7) + C)  # on the outer branches
    b.done(block=False)
    banyan(-17.0, 17.5, h, size=1.5, seed=5, reach=6.5); banyan(-4, 24.5, h, size=1.35, seed=6); banyan(23.6, 6.6, h, size=1.05, seed=8, crown=.8)
    for i, (s, t, k, q) in enumerate(((-21.4, 5.6, 4.2, 2.8), (-16.2, 9.6, 3.2, 2.3), (-11.6, 14.2, 3.8, 2.6), (4.4, 19.0, 3.4, 2.5), (9.0, 21.6, 4.2, 2.7), (22.6, -2.6, 3.4, 2.6), (22.0, -9.4, 2.4, 2.4), (21.6, 19.6, 3.6, 2.6), (-21.8, -3.0, 3.0, 2.4), (-22.0, -19.6, 2.6, 2.4), (18.6, 9.0, 2.6, 2.2), (-20.6, 12.6, 4.6, 2.9), (21.6, -22.0, 1.4, 2.0), (-13.4, 20.5, 4, 2.7), (15, 23.5, 4, 2.7))): treefern(s, t, h(s, t), k, q, i)
    split_tree(-9.6, -15.4, h(-9.6, -15.4) + .15, 5.4, 3, "rune"); b = Build("log")
    for s, t, a, L, q, tilt in ((7.6, -15.8, .5, 3.8, .28, -.05), (-15.6, -14.0, -.4, 4.6, .32, -.04), (-14.3, -13.9, .55, 2.6, .17, -.10), (5.6, .4, .9, 3.4, .25, -.06)):
        with b.at(*st(s, t), LEVEL + .06, C + a, 1, 0, tilt): log(b, L, q, r, 3, True, 4)
    b.done()
    # rocks, ferns, reeds, pads, grass
    boulders([(s, t, r.uniform(.3, .95)) for s, t in spread(46, 7, lambda s, t: abs(h(s, t) - LEVEL) < .22 and clear(s, t, 2.4) and seen(s, t, 0, 0) and near([(6.7, -6.6), (9.4, -4.4)], s, t) > 1.2)], h, seed=5)
    ferns([(s, t, r.uniform(.55, 1.35)) for s, t in spread(225, 8, lambda s, t: dry(s, t, .2) and clear(s, t, 2.1) and seen(s, t, h(s, t), 1) and math.hypot(s - 3, t + 9.2) > 3.6 and math.hypot(s + 10.8, t + .8) > 3.4 and math.hypot(s - 11.4, t + 3.2) > 1.5 and math.hypot(s + 16.6, t + 7) > 2 and math.hypot(s - 13.0, t - 15.8) > 1.7, (-24, -30, 24, 26))], h, 2)
    edge = spread(240, 9, lambda s, t: -.42 < h(s, t) - LEVEL < -.02 and nz(s, t, .22, 9) > -.02 and clear(s, t, 2.6)); reeds([st(*p) for p in edge], LEVEL - .1, 1.7, seed=3)
    for i, (s, t) in enumerate(((9.6, -20.4), (2.6, -17.4), (-12.8, -18.6), (-4.4, -.6), (2.4, -1.4), (6.6, 4.6), (-17.0, 2.0), (19, 2.4), (-6.8, -11.6), (17.4, -6.0), (-1, 15.6), (-19.4, -14.2))): lotus(*st(s, t), LEVEL + .01, 1.3 + .3 * (i % 3), 12 + 3 * (i % 4), i % 4, i)
    open_ = lambda s, t: dry(s, t, .1) and near(ROAD, s, t) > .9 and math.hypot(s - RING[0], t - RING[1]) > 5.7 and seen(s, t, h(s, t), 1)
    tufts(spread(2200, 12, open_, (-24, -30, 24, 26)), h, .34, ("grass_blade", "fern_pale"), flowers=.05, petals=("petal", "rune_pale", "petal")); tufts(spread(150, 13, lambda s, t: near(ROAD, s, t) < 1.5 and dry(s, t, .1)), h, .2, ("grass_blade", "moss"))


PALETTE["rune_pale"] = ((.35, .62, .80), .7)
