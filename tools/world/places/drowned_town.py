"""黑水镇外湾: a street under black water; shut houses, plank walks, roofs to walk on, and the plague root coming in."""
from props_river import *

SIZE, CENTRE, MOODS = (48, 30), (0, 0, 0), ("blackwater",)
LIGHTS = {"blackwater": (((52, 0, -40), 2.1, (.72, .84, .92)), ((.36, .45, .48), 1.0), .5)}
ANCHORS = {
    "spawn": (-12.6, -17.0, 45), "guide": (-10.8, -13.0, 270), "fight1": (-.6, -7.4, 45), "rest": (-10.9, -1.1, 90), "elite": (14.0, -5.4, 45), "spring": (-16.4, -11.8, 90), "chest": (.8, -21.6, 135), "exit": (20.6, 9.0, 90),
}
WATER = -.35


def build():
    river((.020, .044, .041), (.066, .084, .058), .9, .08, .13, .9, .7, foam=.16, caps=.22, froth=(.17, .20, .14))
    water(WATER); PALETTE.update({"straw": ((.24, .19, .11), .95), "plaster": ((.46, .46, .40), .9), "grass": ((.062, .082, .036), .95), "bronze": ((.085, .150, .105), .45)})
    bank("mound", "silt", "grass", WATER, .3, "earth", .50)
    mound = island("mound", [S(*p[:2]) for p in smooth([(-34, -16, 0), (-34, 10, 0), (-24, 9.0, 0), (-19.4, 8.6, 0), (-15.4, 6.2, 0), (-13.4, 1.6, 0), (-14.0, -2.6, 0), (-17.6, -5.2, 0), (-22.0, -7.0, 0), (-26, -9, 0)], .8, True)], "mound", .25, -2.0, 2.2, .18, level=WATER + .03); g = lambda x, y: (x, y, mound(x, y))
    trail([(-22, -24), (-14, -18.2), (-11.6, -14.4), (-9.6, -11.4)], 1.9, mound, "earth", seed=1); trail([(-12, -15), (-16, -12.8)], 1.3, mound, "earth", seed=2)

    # north side of the street: two storeys, every door shut from inside
    row = ((-22.6, 5.2, 7.6, 5.8, 0, 2), (-13.6, 5.4, 7.8, 6.0, 0, 3), (-4.4, 5.2, 7.8, 5.8, 0, 4), (4.4, 5.4, 6.8, 6.0, 0, 5))
    for i, (x, y, w, d, a, s) in enumerate(row):
        if i == 1: house(f"shut_{i}", x, y, w, d, a, 3.3, 1.6, door=0.0, lit=False)
        else: canal_house(f"shut_{i}", x, y, w, d, a, 2.6, 2.2, 1.6, (i != 2, i != 3), False, True, s, -.85)
        b = Build("boards")
        with b.at(x, y, -.3 if i != 1 else 0, a): boarded(b, w, d, 2.6, -.2, i)
        b.done(); flooded(x, y, w, d, a, -.9, WATER, 1.30, i, (i not in (1, 2), i not in (1, 3)))
    for i, (x, y, w, d, a) in enumerate(((-17.6, 15.6, 8, 6, 0), (-7.6, 15.2, 8.4, 6.2, .06), (2.6, 16.0, 7.4, 6, 0), (-27.6, 14, 7, 6, 0), (-12.4, 25, 8, 6, 0), (-2.0, 26, 8, 6, 0), (8.2, 25.6, 7, 6, 0))): canal_house(f"back_{i}", x, y, w, d, a, 2.6, 2.2, 1.6, (i % 2 == 0, i % 3 > 0), False, False, i + 20, -.9); flooded(x, y, w, d, a, -.9, WATER, 1.30, i + 9, (i % 2 == 0, i % 3 > 0))
    canal_house("corner", 14.6, 9.4, 7.4, 6.4, 0, 2.7, 2.3, 1.7, (True, True), False, True, 9, -.85); b = Build("boards")
    with b.at(14.6, 9.4, -.3): boarded(b, 7.4, 6.4, 2.6, -.2, 9)
    b.done(); flooded(14.6, 9.4, 7.4, 6.4, 0, -.9, WATER, 1.3, 30, (True, True)); flooded(14.0, 19.0, 7.6, 6, .05, -1, WATER, 1.3, 31, (True, False)); canal_house("far_e", 14.0, 19.0, 7.6, 6, .05, 2.7, 2.2, 1.6, (True, False), False, False, 31, -1.0); sunk_house("sunk_e", 27.0, 4.0, 7, 5.4, Q, .4, 1.6, WATER, .05)
    for i, (u, w, a) in enumerate(((-21.4, 13.4, .1), (-22.6, 21.2, Q), (-14.6, 22.6, .15))): sunk_house(f"sunk_n{i}", *S(u, w), 6.6 - .4 * i, 5.0, a, .15 + .1 * i, 1.5, WATER, .05 - .06 * i, .04)
    wupeng_boat(*S(-16.0, 14.4), WATER + .02, .9, 5.6); bare_tree(*S(-18.4, 17.6), WATER - .4, 5, 30, .6, rags=4)
    paifang(*S(-20.8, -19.6), Q / 2 - .10, 5.0, 4.5, WATER - 2.1, False)
    # one attic still has light: someone is waiting there
    b = Build("attic"); lattice(b, 5.0, 6.2, 2.72, 3.62, 2.19, True, "wood"); lantern(b, 6.9, 2.0, 3.25, .17, .2); strips(b, (4.8, 2.0, 2.6), (7.2, 2.0, 2.6), .1, 5, .9, 4); b.done()

    # foreground houses drowned to the eaves; planks run over their ridges
    sunk_house("sunk_a", 7.0, -9.6, 5.2, 5.4, Q, .30, 1.35, WATER, .03, -.03); sunk_house("sunk_b", -4.6, -17.6, 7.4, 5.0, .12, .35, 1.5, WATER, -.05, .04); sunk_house("sunk_c", 17.6, -15.6, 6.4, 5.0, Q + .15, .15, 1.5, WATER, .10, -.06); sunk_house("sunk_d", 6.6, -28.0, 6.4, 5, .3, .1, 1.5, WATER, .06, .08); sunk_house("sunk_f", 25.6, -8.6, 6, 5, .2, .05, 1.4, WATER, -.1, .1)

    # stone places that stayed above water
    square, terrace, isle = wobble([(-5.6, -11.6), (4.0, -11.6), (4.0, -3.4), (-5.6, -3.4)], .22, .9, 3), wobble([(10.0, -9.4), (18.4, -9.4), (18.4, -1.6), (10.0, -1.6)], .15, .9, 5), wobble([(-1.6, -23.4), (3.6, -23.4), (3.6, -19.2), (-1.6, -19.2)], .3, .8, 9)
    moss = [(-4.6, -9.0, .8, 1.3, .1), (3.1, -6.6, .6, 1.4, 0), (1.4, -3.9, 1.3, .4, .1), (-.4, -11.2, 1.5, .35, 0), (12.0, -8.6, 1.6, .5, 0), (17.6, -4.4, .6, 1.5, 0), (11.0, -2.2, .9, .5, .4)]; damp = [(-1.6, -9.6, 1.6, 1.2, 0), (13.2, -7.2, 1.6, 1.2, 0), (-3.4, -5.8, 1.1, .8, 0)]
    paved("market_square", square, .12, 2.4, 1, (1.35, .85), 0, [(moss, "flag_moss"), (damp, "flag_b")]); paved("bell_terrace", terrace, .22, 2.4, 2, (1.35, .85), 0, [(moss, "flag_moss"), (damp, "flag_b")]); edge = [(9.7, -9.8), (18.8, -9.8), (18.8, -9.1), (9.7, -9.1)]; ground("terrace_edge", edge, .27, 2.2, "stone_pale.slab"); [skirt(line, -1.2, WATER + .22, "algae", .12, .02, i) for i, line in enumerate((square, terrace, isle, edge))]
    for p in (((-11.4, -12.6), (-9.4, -11.4), (-7.6, -10.2), (-5.0, -8.8)), ((-4.3, -4.6), (-5.0, -1.8), (-8.0, -.5), (-13.8, -.4)), ((2.7, -4.6), (3.0, -1.4), (6.0, .3), (9.4, -.2), (12.0, -2.6))): gallery(p, .40, 1.75, int(-p[0][0] * 3), (1,) if p[0][0] == 2.7 else ())
    over = lambda t: .38 + 1.30 * ease_(.06, .30, t) * (1 - ease_(.70, .94, t)); walkway([(3.2, -8.2), (5.0, -8.4), (7.0, -8.6), (9.0, -8.4), (10.9, -7.8)], 1.5, over, (), 21)
    walkway([(.6, -10.8), (.9, -13.6), (1.1, -16.4), (1.0, -19.9)], 1.4, lambda t: .38, (), 22); paved("chest_steps", isle, .10, 2.4, 6, (1.2, .8)); gallery(((17.4, -3.0), (19.8, -1.2), (20.6, 3.0), (20.6, 7.0), (21.6, 13.0), (25, 17)), .42, 1.8, 31, (-1,))
    lamp_line([(-10.6, -10.9), (-8.4, -9.2), (-6.2, -8.0)], .4, 2.5, 1); lamp_line([(-6.2, -4.0), (-6.4, -2.0), (-8.6, .9)], .4, 2.4, 2); lamp_line([(4.4, -.2), (6.2, 1.6), (9.4, 1.2), (11.0, .4)], .4, 2.5, 3); lamp_line([(1.95, -12.2), (2.15, -14.8), (2.1, -17.6)], .4, 2.6, 4); lamp_line([(19.4, -2.8), (21.4, .4), (22.0, 4.0), (22.0, 7.4)], .42, 3.2, 5)
    ground("rest_stage", [(-15.0, -2.6), (-8.0, -2.6), (-8.0, 1.6), (-15.0, 1.6)], .34, .16, "wood_pale.plank", "wood"); b = Build("stage_posts"); [b.tube([(x, y, -2.6), (x, y, .3)], .10, "wood", 7) for x in (-14.8, -11.5, -8.2) for y in (-2.45, 1.4)]; b.done()

    # what is on them
    shed("rest_shed", -13.0, .2, 3.4, 2.2, 0, .34, 2.2, 1.1); brazier(-9.7, .3, .34, .9); jars(-8.9, .5, 1, 2, .34, False); b = Build("camp"); sick_mat(b, -10.9, .85, .34, .05); basket(b, -14.4, -2.0, .34, .26, .34, "leaf_pale"); b.done()
    stall(-1.0, -4.6, .03, .12, "cloth_pale"); table(1.7, -9.7, .12, .35, 1); cargo(-4.8, -10.8, .12, 4); baskets(-5.0, -8.0, .12, 3, (None, "gold", None)); jars(1.7, -6.6, 3, 1, .12, False); lantern_post(-2.1, -11.1, .12)
    bell_house(14.6, -3.4, .22); stone_lantern(10.8, -2.4, .22, 1.1); stone_lantern(17.8, -8.8, .22, 1.1); pillar(10.8, -8.8, .22, 1.6, seed=3, r=.32); brazier(10.8, -5.6, .22)
    x, y = -16.6, -10.0; spring_pool(x, y, mound(x, y)); wayside_shrine(-12.2, -9.9, mound(-12.2, -9.9), .2); lantern_post(-9.0, -12.6, mound(-9, -12.6)); cart(-15.0, -18.6, mound(-15, -18.6), .8, "jars"); banner(-13.6, -10.4, mound(-13.6, -10.4), 4.2, "linen"); signal_roof(-6.0, -17.2, .9); signal_roof(4.2, 6.0, 5.4)
    stone_lantern(-1.0, -22.8, .10, 1.0); pillar(3.0, -20.0, .10, 1.8, seed=5, r=.34); pillar(2.8, -22.8, .10, .9, seed=6, r=.34)
    wupeng_boat(-9.0, -5.4, WATER + .05, .3, 5.6); wreck(7.6, -16.6, WATER - .2, -.4, 6.4, .95, .5, .14, cabin=False); wupeng_boat(21.8, -13.0, WATER + .02, Q - .5, 5.6); rope([(-8.4, -2.4, .5), (-8.6, -4.4, .3)])
    drift([(-6.6, -14.2), (3.0, -13.4), (6.4, -4.6), (5.6, -1.9), (9.2, -12.6), (13.0, -12.4), (12.8, 1.6), (-16.8, -4.4), (-19.6, -2.0), (-11.8, -8.6), (17.4, 2.6), (11.4, -19.4), (4.6, -24.6), (15.4, -21.0), (23.4, -4.0), (-2.6, -1.4), (22.8, 7.4), (9.8, 4.6)], WATER + .05, 8)

    # the root: up from the deep on the right, over the corner house, feelers down the street
    root([(33, -9, -1.2), (29.5, -5.2, .35), (27.2, -2.4, 1.0), (25.6, .6, 1.9), (24.2, 3.6, 1.7), (23.4, 6.6, .2), (23, 8.6, -1.4)], .85, .5, 1, 12, 4, strands=4); root([(27, 13, -1.6), (22.6, 14.2, 2.4), (18.0, 12.8, 5.6), (14.0, 9.6, 7.5), (11.0, 6.0, 5.6), (10.2, 4.2, 1.6), (9.4, 2.0, -.8)], 1.05, .36, 2, 14, 5, strands=5, forks=3)
    root([(19.5, 13.3, 4.8), (15.6, 13.6, 6.4), (11.4, 11.6, 6.2), (8, 9.6, 6.0), (4.6, 6.6, 6.3), (1.2, 3.4, 5), (.2, 1.7, 2.6), (.4, 1, -.7)], .70, .24, 3, 12, 4, strands=4, forks=3)
    root([(19.2, -12.2, -1.4), (15.2, -11.4, .2), (12.0, -11.8, .35), (8.4, -12.8, -.2), (5.4, -13.4, -.9)], .42, .16, 4, 8, 1); root([(4.6, 6.6, 6.2), (1, 8.4, 6.4), (-1.6, 9, 6.2), (-6.4, 7.2, 6.2), (-9, 3.6, 4.6), (-9.2, 2.3, 2.4), (-9.4, 1.9, -.6)], .38, .15, 5, 8, 2); root([(23.0, -18, -1.2), (19.6, -17.6, 1.4), (16.4, -15.0, 1.7), (14.2, -13.0, -.9)], .45, .2, 6, 7, 1); root([(12.6, 1.6, -1.0), (13.4, .4, .3), (16.0, -.2, .3), (18.0, .8, -1.0)], .30, .16, 7, 6, 1)
    blister(); bubbles([(22.6, 2.4), (24.8, -4.4), (20.4, -11.4), (11.2, 3.2), (9.6, -13.8), (16.4, 3.4), (24.0, 9.6), (12.4, -21.2)], WATER, 1, (.10, .28))
    for i, (x, y, k) in enumerate(((-8.4, 10.6, 5.6), (9.6, 13.4, 5.6), (-22.4, 10.4, 6), (24.4, 19.6, 6), (12.4, -25.4, 4.6), (29, -14, 5))): bare_tree(x, y, WATER - .3, k, i + 9, .5, rags=4)
    willow(-18.4, -14.6, mound(-18.4, -14.6), 5.4, seed=2); pine(-19.8, -7.8, mound(-19.8, -7.8), 5.0, 1.2, 4)
    for i, (x, y) in enumerate(((-10.8, -10.6), (-14.6, -14.2), (-19.4, -11.4), (-10.6, -18.8), (-18.0, -18.0))): shrub(x, y, mound(x, y) - .05, .45 + .1 * (i % 3), "moss" if i % 2 else "leaf", i)
    tufts(shore(mound, (-25, -12, -14, 6), 900, -.1, .8, 2, None, -.1), mound, .34, "moss", 1); reedbed(shore(mound, (-25, -13, -13, 7), 700, -1.1, .02, 3, in_view(ANCHORS.values(), (((-9.4, -11.4), (-5.0, -8.8)),)), .0), mound, 1.7, 3, dry=.7)
    r = random.Random(6); lotus(-12.8, -6.6, WATER + .01, 1.1, 10, 0, 3); tufts([(r.uniform(-5.4, 3.8), r.uniform(-11.4, -3.6)) for _ in range(36)] + [(r.uniform(10.2, 18.2), r.uniform(-9.2, -1.8)) for _ in range(30)], lambda x, y: .12 if x < 6 else .22, .22, "moss", 9, 6, .06)
    low, high = (lambda x, y: .12), (lambda x, y: .22); mossy(moss[:4], low, None, 3); mossy(moss[4:], high, None, 4)
    lanterns_in_water(WATER)
