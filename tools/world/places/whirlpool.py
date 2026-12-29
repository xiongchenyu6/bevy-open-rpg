"""黑鳞漩口: a broken stone dock and a rock shelf beside a black whirlpool, the medicine ship wrecked on its rim."""
from props_river import *

SIZE, CENTRE, MOODS = (48, 30), (0, 0, 0), ("maw",)
LIGHTS = {"maw": (((54, 0, -46), 2.0, (.70, .84, 1.0)), ((.32, .42, .54), .95), .4)}
P = {"spawn": (-17.6, -10.6, 45), "boss": (-1.6, -2.4, 225)}
ANCHORS = {k: (*[round(c, 2) for c in S(u, w)], a) for k, (u, w, a) in P.items()}
WATER, HOLE = -1.0, S(10.4, 9.6)


def build():
    river((.018, .050, .068), (.062, .118, .124), 1.2, .11, .24, .8, .6, foam=1.0, caps=.35, whirl=(*HOLE, 9.4))
    maelstrom(*HOLE, WATER, 9.4, 4.6)
    rock_skin("rock_wet", None, WATER); bank("shelf_rock", "rock_wet", "stone_dark", WATER, .35, "silt", .54, True)
    # rock shelf, and the old dock laid on it
    laid = distance([S(-12.4, -7.2), S(-10.6, 1.0), S(-7.2, 5.4), S(-2.6, 5.8), S(1.6, 2.4), S(6.2, -1.6), S(7.4, -6.2), S(3.6, -10.6), S(-2.6, -12.6), S(-8.8, -11.2)]); edge = lambda x, y: beds(x, y, .5, .14, .2, 2.0) if laid(x, y) < -.2 else min(.05, beds(x, y, .5, .14, .2, 2.0))
    dam = Ss([(-20.6, -11.0), (-18.4, -10.7), (-14.6, -9.6), (-11.0, -8.0)])
    shape = smooth(Ss([(-15.0, -7.6), (-13.6, 1.6), (-9.6, 8.0), (-4.6, 9.4), (-.8, 7.2), (3.8, 3.2), (8.4, -.8), (10.0, -6.4), (6.2, -12.2), (-1, -14.8), (-9, -13.6)]), .8, True)
    shelf = island("shelf", shape, "shelf_rock", -.16, -2.6, 1.2, .05, .22, cutting(edge, dam, 1.7, -.05), level=WATER + .1)
    west = island("west_rock", smooth(Ss([(-34, -26), (-34, 2), (-25.2, -2.6), (-21.6, -6.2), (-19.6, -11.0), (-21.6, -17.4), (-25, -22)]), .8, True), "shelf_rock", .0, -2.6, 1.4, .06, .25, cutting(edge, dam, 1.7, -.20), level=WATER + .1)
    g = lambda h, u, w: (*S(u, w), h(*S(u, w)))
    dock = shattered("dock", [S(-12.4, -7.2), S(-10.6, 1.0), S(-7.2, 5.4), S(-2.6, 5.8), S(1.6, 2.4), S(6.2, -1.6), S(7.4, -6.2), S(3.6, -10.6), S(-2.6, -12.6), S(-8.8, -11.2)], .16, 3, .9)
    arc_ring(*S(-2.4, -3.2), .215, 2.45, 3.3, 22, 3, missing=(5, 14)); heart = [(S(-2.4, -3.2)[0] + math.cos(k * .1309) * 2.4, S(-2.4, -3.2)[1] + math.sin(k * .1309) * 2.4) for k in range(48)]; paved("dock_heart", heart, .20, .2, 7, (1.0, .7), Q / 2); mossy([(*S(-4.9, -1.6), .7, .4, .4), (*S(.4, -4.9), .8, .35, 1.9)], lambda x, y: .20, None, 5)
    slabs(dam, .06, 2, 2.8, .10, 1.35)

    # wall of rock behind; the river closes in
    back = [(-15.6, 3.4, 1.7, 2.6), (-13.8, 6.6, 2.2, 4.4), (-11.4, 9.6, 2.6, 6.2), (-7.8, 11.6, 2.4, 5.2), (-4.4, 12.2, 1.9, 3.6), (-14.8, 12.8, 3.0, 7.4), (-19.4, 9.4, 2.4, 5.2), (-22.2, 5.0, 2.2, 3.8), (-10.4, 15.8, 2.8, 5.8), (-19.6, 16.4, 3.2, 8.2), (-24.0, 12.4, 3.0, 7.0), (-4.6, 19.6, 2.2, 4.4), (-1.2, 21.6, 2.8, 6.4), (5.4, 23.4, 3.0, 7.2), (11.6, 23.8, 2.6, 5.6), (17.8, 22.4, 3.2, 7.8), (22.6, 18.6, 3.0, 7.4), (24.4, 13.0, 2.4, 5.2), (23.6, 7.4, 1.8, 3.2)]
    crag([(*S(u, w), -1.8, r, hh + 1.2) for u, w, r, hh in back], cap="moss", seed=3)
    low = [(-22.6, -20.6, 2.0, 2.0), (-17.0, -19.6, 1.3, 1.0), (-12.8, -22.0, 1.6, 1.3), (-3.8, -20.6, 1.1, .8), (3.6, -23.6, 2.0, 1.6), (12.4, -20.8, 1.4, 1.0), (19.2, -23.2, 2.4, 2.2), (22.8, -19.4, 1.8, 1.7), (22.4, -8.4, 1.3, 1.4), (-23.4, -5.2, 1.4, 2.0), (-20.0, -3.4, 1.0, 1.2), (14.2, -14.4, .9, .7)]
    crag([(*S(u, w), -1.9, r, hh + 1.1) for u, w, r, hh in low], "skerry", seed=40); r = random.Random(8)
    ring = [(-14.9, -11.9), (-12.6, -12.8), (-9.4, -14.4), (-5.4, -15.2), (-1.4, -15.6), (3.4, -14.2), (7.2, -12.2), (9.6, -9.4), (10.8, -6.2), (10.4, -3.0), (8.8, -.2), (6.6, 2.2), (3.8, 4.6), (1.4, 6.6), (-1.2, 8.4), (-15.4, -5.4), (-14.8, -.8)]
    crag([(*S(u + r.uniform(-.5, .5), w + r.uniform(-.5, .5)), -1.5, r.uniform(.5, 1.1), r.uniform(.7, 1.6)) for u, w in ring], "shore_rock", seed=70)
    rim(shape, shelf, 1.8, 5)
    pine(*S(-11.4, 9.0), 4.2, 4.0, 1.6, 4, 11); pine(*S(-19.4, 15.4), 6.0, 3.8, 1.4, 6); pine(*S(-21.4, -8.4), west(*S(-21.4, -8.4)), 4.4, 1.7, 9, 10); pine(*S(16.8, 21.6), 5.4, 3.6, -1.5, 12)

    # the medicine ship, broken on the rim: stern driven onto the shelf, bow going down the hole
    x, y = S(14.8, -3.4); wreck(x, y, WATER + .55, .55, 15.0, 2.2, .42, -.13, .0, .56); x, y = S(17.6, 1.6); wreck(x, y, WATER - 1.7, .95, 15.0, 2.2, -.45, -.52, .52, 1.0, False)
    b = Build("mast"); b.tube([(*S(8.6, -8.2), .7), (*S(12.8, -10.2), .1), (*S(16.6, -12.2), -.8)], [.17, .15, .11], "wood", 12); b.done()
    torn_sail([(*S(9.7, -8.9), .52), (*S(13.7, -10.9), .02), (*S(13.2, -14.2), WATER + .03), (*S(8.7, -12.0), .02)], 3)
    b = Build("medicine"); q = [(4.8, -7.8), (5.6, -8.6), (6.3, -7.2), (4.2, -9.4)]
    for i, (u, w) in enumerate(q): x, y = S(u, w); crate(b, x, y, .14, .7, i * .7)
    for i, (u, w) in enumerate(((5.4, -6.4), (3.4, -8.8), (6.8, -8.4))): x, y = S(u, w); basket(b, x, y, .12, .32, .4, ("leaf_pale", "cloth_red", "gold")[i])
    for i, (u, w) in enumerate(((3.0, -10.0), (6.0, -5.6))): x, y = S(u, w); jar(b, x, y, .14, .28, .66)
    b.done()
    pts = [(HOLE[0] + math.cos(a) * d, HOLE[1] + math.sin(a) * d) for a, d in ((i * 1.1 + .6, 5.0 + (i * 1.7) % 4.6) for i in range(15))]; drift([p for p in pts if math.dist(p, S(19, 4)) > 4], lambda x, y: WATER + .02 + funnel(x - HOLE[0], y - HOLE[1], 9.4, 4.6), 3, flow=lambda x, y: math.atan2(y - HOLE[1], x - HOLE[0]) - 1.25)
    drift(Ss([(12.6, -13.6), (17.8, -9.4), (19.6, -14.0), (8.6, -16.4), (15.6, -17.2), (20.8, -2.6)]), WATER + .05, 6)

    # great chains run from the dock's bollards into the hole
    for i, (u, w, tx, tw) in enumerate(((-4.2, 4.6, -1.6, .6), (1.2, 1.4, -.6, -.8), (5.0, -2.2, .4, -1.8))):
        x, y = S(u, w); bollard(x, y, .16); e = (HOLE[0] + S(tx, tw)[0], HOLE[1] + S(tx, tw)[1]); out = Vector((e[0] - x, e[1] - y)); chain([(x, y, .95), (x + out.x * .22, y + out.y * .22, .28), (x + out.x * .55, y + out.y * .55, WATER - .1), (*e, WATER - 4.0)], .30, .085, sag=.12)
    chain([(*S(-7.9, -11.3), .24), (*S(-6.6, -10.5), .24), (*S(-5.7, -11.3), .24), (*S(-4.4, -10.9), .24)], .24, .07); bollard(*S(-8.7, -11.1), .16)
    for u, w, hh in ((-9.8, 2.4, 3.3), (-11.6, -4.8, 2.1), (6.4, -4.2, 1.2)): pillar(*S(u, w), .1, hh, seed=int(hh * 10), r=.46)
    x, y = S(-7.8, 5.9); pillar(x, y, .3, 3.0, True, 1.0)
    for u, w in ((-8.0, 1.0), (-12.0, -8.6), (-20.4, -9.4)): x, y = S(u, w); brazier(x, y, .16 if u > -15 else west(x, y))
    outcrop(Ss([(-13.2, -3.0), (-11.6, 3.4), (8.6, -4.6), (2.6, -12.6), (-10.6, -12.6), (-4.6, 8.0), (-22.0, -12.6)]), lambda x, y: max(shelf(x, y), west(x, y)), 5)
    grass_ok = lambda x, y: math.dist((x, y), S(-2.4, -3.2)) > 5.5; tufts([p for p in shore(shelf, (-15, -15, 10, 9), 900, -.4, .5, 4, grass_ok, .05)], lambda x, y: max(shelf(x, y), .15 if grass_ok(x, y) and dock(x, y) > 0 else -9), .34, "straw", 1, 7); tufts(shore(west, (-26, -22, -19, 2), 300, -.4, .5, 5), west, .4, "moss", 2)
