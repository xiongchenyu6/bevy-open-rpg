"""赤水渡 / 芦苇浅湾: a reed bay with plank walks, a prayer-lantern bank, a rest shed and a boat dragged under."""
from props_river import *

SIZE, CENTRE, MOODS = (48, 30), (0, 0, 0), ("souls", "lanterns")
LIGHTS = {"souls": (((66, 0, 62), 3.0, (1.0, .50, .30)), ((.86, .42, .36), .85), .25), "lanterns": (((46, 0, -28), 1.5, (.46, .62, 1.0)), ((.10, .16, .28), 1.1), .8)}
P = {  # picture directions (right, away), facing, reach
    "spawn": (-20.6, 4.6, 0), "guide": (-16.8, 7.2, 200), "fight1": (-12.2, 5.4, 0), "rest": (-4.6, 9.4, 90), "story": (-15.6, -2.4, 270), "chest": (-21.4, -5.6, 45), "spring": (-13.8, 13.4, 90),
    "puzzle1": (-8.6, .5, 90), "puzzle2": (1.6, 2.8, 90), "puzzle3": (11.4, 8.6, 90), "market": (6.9, -10.2, 90), "elite": (-1.0, -12.4, 45), "event": (14.6, -4.7, 90), "exit": (21.4, -8.2, 0),
}
ANCHORS = {k: (*[round(c, 2) for c in S(u, w)], a) for k, (u, w, a) in P.items()}
WATER = -.62


def build():
    river((.022, .046, .055), (.085, .085, .062), 1.0, .09, .10, 1.0)
    water(WATER)
    rock_skin("rock_wet", (.150, .150, .140), WATER - .35); bank("shoreland", "silt", "grass", WATER, .30, "earth", .56)
    main = island("mainland", smooth(Ss([(-36, 34), (-36, -14), (-24, -9.5), (-19, -6.2), (-14, -5.2), (-10.4, -1.6), (-6.0, .2), (-1.8, .6), (2.2, 2.2), (5.4, 1.6), (8.4, 5.0), (11.0, 7.8), (15.2, 9.0), (18.4, 13.2), (24, 14.4), (36, 13), (36, 40)]), .9, True), "shoreland", 0, -2.0, 2.6, .22, level=WATER + .02)
    islet = island("islet", smooth(Ss([(-6.4, -12.6), (-4.6, -9.0), (-.6, -8.0), (3.0, -9.0), (4.2, -12.0), (2.2, -15.6), (-1.6, -16.8), (-5.2, -15.6)]), .7, True), "shoreland", -.02, -2.0, 2.2, .18, level=WATER + .02)
    east = island("east", smooth(Ss([(11.4, -5.6), (12.6, -2.2), (16.0, -.4), (19.6, -1.6), (20.6, -5.0), (18.6, -8.0), (14.8, -8.6)]), .7, True), "shoreland", 0, -2.0, 2.2, .18, level=WATER + .02)
    near = island("near", smooth(Ss([(-34, -34), (-30, -17), (-23, -17.6), (-19, -21), (-14, -22.4), (-10, -26), (-10, -34)]), .9, True), "shoreland", -.25, -2.0, 2.8, .2, level=WATER)
    far = island("spit", smooth(Ss([(13, -34), (14, -25.4), (18, -22.4), (21, -18.4), (26, -17), (34, -20), (34, -34)]), .9, True), "shoreland", -.25, -2.0, 2.8, .2, level=WATER)
    g = lambda h, u, w: (*S(u, w), h(*S(u, w)))

    # paths and plank walks: one loop from the road over the bay and back
    trail(Ss([(-30, 2), (-21, 4.4), (-14, 4.6), (-8, 3.9), (-2, 4.2), (3.0, 5.7), (8.0, 9.2), (11.8, 11.6), (15.0, 12.0)]), 1.8, main, seed=1); trail(Ss([(-14.6, 4.0), (-15.4, .6), (-15.8, -3)]), 1.4, main, seed=2); trail(Ss([(-7, 3.8), (-5, 7.6), (-4.4, 11)]), 1.4, main, seed=3); trail(Ss([(-13, 5.4), (-13.8, 10), (-13.6, 14)]), 1.1, main, seed=4)
    w1, w2, w3 = Ss([(-6.0, 2.6), (-5.4, 1.4), (-4.0, -2.2), (-4.6, -5.6), (-2.6, -9.2), (-2.0, -10.6)]), Ss([(1.0, -11.2), (2.6, -11.0), (6.0, -11.0), (9.4, -9.4), (13.2, -6.0), (14.4, -5.4)]), Ss([(17.6, -3.0), (16.4, -.6), (15.6, 2.0), (16.6, 5.4), (15.6, 10.2), (14.6, 11.6)])
    walkway(w1, 1.8, .12, (-1,), 1); walkway(w2, 2.4, .12, (), 2); walkway(w3, 1.7, .12, (1,), 3); pier = Ss([(17.4, -4.8), (18.6, -5.4), (20.8, -7.0), (24.6, -9.6)]); walkway(pier, 2.4, .12, (), 4)
    keep = in_view(ANCHORS.values(), (w1, w2, w3, pier), 3.6, 1.0)

    # landing: gate posts with a lamp, the ferry, and the market boat beside the walk
    for q, (u, w) in enumerate(((20.1, -5.0), (18.9, -7.4))): b = Build("landing_post"); x, y, z = g(east, u, w); b.tube([(x, y, -1.5), (x, y, 2.9)], .11, "wood", 8); b.beam((x, y, 2.75), (x + .5, y - .1, 2.75), .06, .08, "wood"); lantern(b, x + .45, y - .1, 2.5, .2, .2); b.done()
    wupeng_boat(*S(22.8, -5.8), WATER + .04, .32, 6.4); x, y = S(7.4, -7.7); goods_boat(x, y, WATER + .04, Q / 2 + .14); by_mood("boat_lantern", souls=((.20, .19, .17), 0)); moor(*S(4.2, -9.4), 0, .8); moor(*S(10.2, -7.8), 0, .8)
    wupeng_boat(*S(-9.6, -7.4), WATER + .03, 1.5, 5.4); moor(*S(-12.6, -8.5), -.2, .8, .11); rope([(*S(-12.6, -8.5), .38), (*S(-11.45, -9.0), .2)], .03, .12); moor(*S(-6.9, -4.8), -.2, .8, .11); rope([(*S(-6.9, -4.8), .38), (*S(-7.7, -5.75), .2)], .03, .1)

    # the boat dragged under, still roped to the bank
    x, y = S(-11.6, -14.6); wreck(x, y, WATER - .25, 1.75, 9.6, 1.45, .50, .20); moor(*S(-6.6, -11.2), -.2, .9, .12); rope([(*S(-6.6, -11.2), .47), (*S(-8.4, -12.15), .42)], .035, .24)
    for u, w, a in ((-7.6, -16.6, .4), (-8.8, -18.4, 2.1), (-14.6, -10.4, 1.2)): b = Build("flotsam"); fx, fy = S(u, w); b.beam((fx, fy, WATER), (fx + math.cos(a) * 1.7, fy + math.sin(a) * 1.7, WATER + .05), .26, .06, "wood_grey"); b.done(block=False)

    # prayer bank: lanterns along the water, folding mat and paper
    prayer_bank(Ss([(-19.6, -4.4), (-18.8, -5.0), (-18.0, -4.5), (-17.6, -5.3), (-17.0, -4.6), (-16.4, -5.0), (-15.8, -4.4), (-14.9, -4.9), (-14.2, -4.2), (-13.4, -4.4), (-13.2, -3.4), (-12.6, -3.7), (-19.9, -3.6), (-18.6, -3.8), (-12.3, -2.8), (-11.6, -2.6), (-17.9, -1.0), (-13.6, -1.4)]), main, 1)
    x, y, z = g(main, -17.4, -2.4); b = Build("folding_mat"); b.box(x - .8, y - .5, z, x + .8, y + .5, z + .05, "straw"); basket(b, x + .5, y + .75, z, .26, .32, "petal_pale"); basket(b, x - .9, y + .55, z, .22, .28, "petal"); river_lantern(b, x + .2, y + .1, z + .08, .16); river_lantern(b, x - .3, y - .1, z + .08, .16, "petal_pale"); b.done(block=False)
    wayside_shrine(*S(-18.6, .9), main(*S(-18.6, .9)), .5)
    # the three lanterns the party turns, upstream to downstream
    for i, (u, w) in enumerate(((-8.6, 1.5), (1.6, 3.8), (11.4, 9.6))): x, y, z = g(main, u, w); lantern_stand(x, y, z, 1.05, .46, i * .7, lean=(-.50, .62, -.50)[i])
    flows = [[(-26, -12.5), (-19, -9.6), (-8, -4.6), (3.5, -3.8), (9, .6), (13.6, 4.2), (22, 7.6), (28, 9)], [(5, -5.6), (8, -3.2), (11, 1.4)], [(6, -14), (12, -13), (19, -13.6), (28, -13)], [(-8, -21), (0, -20.6), (8, -18.8), (15, -17)]]
    for i, f in enumerate(flows): lantern_drift([p[:2] for p in smooth([(*S(*p), 0) for p in f], 1)], WATER + .05, 1.7, .22, .7, i + 3, 4 if i < 2 else 6)

    # rest shed
    x, y, z = g(main, -4.6, 12.2); shed("shed", x, y, 5.0, 3.0, .35, z, 2.4, 1.5); x, y, z = g(main, -2.4, 9.0); campfire(x, y, z); x, y, z = g(main, -8.4, 11.0); jars(x, y, 3, 1, z, False); x, y, z = g(main, -7.4, 8.8); cargo(x, y, z, 3)
    x, y, z = g(main, .6, 11.4); nets(x, y, z, .6, 3.2); x, y, z = g(main, 1.2, 8.4); fish_rack(x, y, z, .5)
    # the player's rock under a willow
    x, y, z = g(east, 14.2, -3.2); qin(x, y, z + .06, .2); b = Build("rock"); b.stack.append(Matrix.Translation((x, y, z - .18))); b.blob(1.35, "stone_dark", .18, .3, 3, 4); b.stack.pop(); b.done(block=False)
    # spring: clear pool in a ring of stones
    x, y, z = g(main, -13.8, 15.2); spring_pool(x, y, z)

    stilt_hut(*S(9.2, 16.8), .1, .35); stilt_hut(*S(23.6, 3.2), WATER + .3, .2, 3.8, 3.0); x, y, z = g(main, -22.2, 13.6); hut("hut_w", x, y, 5.2, 4.0, .3, z=z); x, y, z = g(main, -1.4, 19.6); hut("hut_n", x, y, 5.0, 3.8, .1, z=z, lit=False)
    x, y, z = g(main, 4.4, 12.6); boat_repair(x, y, z, .9, 5.0); x, y, z = g(main, -18.2, 10.6); haystack(x, y, z, .9); fence([S(-24, 8.8), S(-19.6, 9.0), S(-17.4, 12.6)], main(*S(-19.6, 9.0)) - .05, seed=2)

    # reeds everywhere the water is thin
    for i, (h, box, n) in enumerate(((main, (-25, -10, 25, 22), 5200), (islet, (-8, -19, 6, -6), 1000), (east, (9, -11, 22, 1), 1000), (near, (-26, -30, -8, -14), 1500), (far, (12, -30, 26, -15), 1500))):
        pts = shore(h, box, n, -1.15, WATER + (.30 if h is not near and h is not far else .5), i + 1, keep, -.12); reedbed(pts, h, 2.0 if h in (near, far) else 2.2, i)
    inner = shore(main, (-26, 11, 26, 28), 3400, -.6, .4, 21, lambda x, y: keep(x, y) and (y - x) * R2 > 15.5 and all(math.dist((x, y), S(*c)) > 4.2 for c in ((9.2, 16.8), (-13.8, 15.2), (-22.2, 13.6), (-1.4, 19.6))), -.12, .16); reedbed(inner, main, 2.3, 9); reedbed(shore(main, (11.8, 15.6, 25, 25), 1300, -.6, .5, 23, lambda x, y: keep(x, y) and math.dist((x, y), S(9.2, 16.8)) > 4.0, -.45, .5), main, 2.4, 10)
    clear = lambda x, y: main(x, y) > WATER + .35
    tufts([p for p in shore(main, (-25, -9, 25, 24), 2600, -.35, .6, 31, clear, -.05)], main, .30, seed=1); tufts(shore(islet, (-7, -18, 5, -7), 420, -.35, .5, 32), islet, .28, seed=2); tufts(shore(east, (10, -10, 22, 1), 420, -.35, .5, 33), east, .28, seed=3)
    crag([(*S(u, w), -1.0, r, r * 1.1 + .25) for u, w, r in ((-5.6, -14.8, .7), (3.2, -14.2, .8), (-3.4, -16.6, .5), (12.4, -7.2, .7), (19.8, -3.0, .6), (-1.6, 1.0, .5), (6.6, 2.2, .7), (7.4, 3.2, .4), (-21.8, -8.6, .8), (13.2, 7.4, .5), (4.4, -11.8, .4), (-4.6, -15.6, .35), (12.0, -6.2, .4), (-22.4, -7.6, .45), (7.6, 2.2, .35))], "shore_rock", seed=70)
    for i, (u, w) in enumerate(((-9.4, 12.8), (13.4, -2.0), (-18.8, 15.6), (12.8, 14.4), (3.4, 17.4), (-23.6, .8), (20.6, 16.8), (-2.6, -10.0))): h = main if i not in (1, 7) else east if i == 1 else islet; x, y, z = g(h, u, w); willow(x, y, z - .05, seed=i + 20, h=4.4 + .5 * (i % 4), lean=.5 + .4 * (i % 3))
    for i, (u, w) in enumerate(((-11.0, 9.0), (-20.0, 7.4), (7.6, 11.4), (-6.0, 5.4), (-9.6, -.2), (18.8, -6.6), (-5.0, -11.6), (1.6, -14.6), (-16.2, 12.0), (-12.0, 16.6), (.6, 15.4))): h = main if i not in (5, 6, 7) else east if i == 5 else islet; x, y, z = g(h, u, w); shrub(x, y, z - .05, .38 + .1 * (i % 3), seed=i)
    for u, w, s, k in ((-6, -3.6, 1.2, 1), (9.4, 3.2, 1.6, 2), (18.6, 7.8, 1.6, 3), (-15.8, -8.6, 1.3, 4), (10.6, -12.6, 1.4, 5), (3, -19, 1.8, 6), (21.6, -14.4, 1.5, 7)): lotus(*S(u, w), WATER + .01, s, int(12 * s), int(2 * s), k)
    ANCHORS["event_seat"] = (12.17, 8.43, 281)  # the zither player kneels on the cushion behind the instrument; nobody else can walk there; named after building, because the planting keeps the view to every anchor open
