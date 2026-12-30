"""苏州渡口: a canal mouth on the great river; whitewashed houses, a high bridge, the ferry gate, lanterns drifting the wrong way."""
from props_river import *

SIZE, CENTRE, MOODS = (48, 30), (0, 0, 0), ("fog",)
LIGHTS = {"fog": (((52, 0, -30), 1.7, (.86, .93, 1.0)), ((.56, .66, .76), 1.0), .5)}
ANCHORS = {
    "spawn": (3.6, -21.5, 90), "guide": (2.6, -17.4, 300), "story": (12.9, -14.2, 180), "spring": (-4.4, -18.6, 135), "chest": (-14.6, -15.6, 0),
    "event": (2.6, 10.9, 180), "market": (5.7, 17.2, 180), "exit": (14.9, 7.4, 0),
}
MOVED = {"guide": (2.6, -17.65, 300)}  # on the map, since the painting is done
RIM, NORTH, SOUTH = 11.0, -1.5, -6.0  # river quay, and the two banks of the side canal


def build():
    river((.030, .060, .072), (.075, .115, .115), 1.3, .10, .10)
    water(-1.05); rock_skin("rock_wet", (.165, .172, .165), -1.45)
    ground("north", [(-60, NORTH), (RIM, NORTH), (RIM, 60), (-60, 60)], 0, 2.6); ground("south", [(-60, -60), (RIM, -60), (RIM, SOUTH), (-60, SOUTH)], 0, 2.6)
    for i, line in enumerate(([(-40, NORTH), (RIM, NORTH), (RIM, 40), (-40, 40)], [(-40, -40), (RIM, -40), (RIM, SOUTH), (-40, SOUTH)])): skirt(line, -1.8, -.62, "stone_dark.block", .12, .012, i); skirt(line, -1.8, -.86, "algae", .10, .02, i + 5)
    for n, box in (("lip", (RIM - .55, NORTH, RIM + .12, 60)), ("lip", (RIM - .55, -60, RIM + .12, SOUTH)), ("lip", (-60, NORTH - .09, RIM + .09, NORTH + .5)), ("lip", (-60, SOUTH - .5, RIM + .09, SOUTH + .09))):
        x0, y0, x1, y1 = box; ground(n, [(x0, y0), (x1, y0), (x1, y1), (x0, y1)], .07 + .012 * (y1 - y0 < 2), .3, "stone_pale.slab")

    # north quarter: shops along the river street, houses along the canal, roofs behind
    canal_house("house_a", -2.4, 5.9, 7.0, 6.0, Q, seed=1); canal_house("house_b", -2.8, 16.8, 7.8, 6.4, Q, 2.9, 2.4, 1.7, seed=2); canal_house("house_c", -2.2, 25.6, 7.4, 6.0, Q, 2.7, 2.2, seed=3)
    canal_house("house_d", -10.6, 5.0, 7.6, 5.6, 0, 2.7, 2.2, seed=4, gables=(True, False)); house("house_e", -18.0, 4.6, 6.2, 5.2, 0, 3.0, 1.5, door=1.0); canal_house("house_f", -26.0, 5.4, 8.0, 6.0, 0, 2.8, 2.3, seed=6)
    canal_house("house_g", -11.6, 14.8, 8.0, 6.2, 0, 2.9, 2.4, 1.7, seed=7); house("house_h", -20.6, 14.0, 7.4, 6.0, 0, 3.1, 1.7); canal_house("house_i", -11.0, 25.0, 9.0, 6.4, 0, 2.9, 2.5, 1.7, seed=9, lit=False); house("house_j", -21, 23.5, 8, 6, 0, 3.2, 1.7)
    house("house_k", -3.2, 35.0, 8, 6, Q, 3.1, 1.7)
    # south quarter
    canal_house("house_l", -3.0, -10.6, 7.2, 5.4, 0, 2.7, 2.2, seed=11, gables=(False, True)); house("house_m", -11.0, -10.6, 7.0, 5.2, 0, 3.0, 1.5, door=-1.0); canal_house("house_n", -19.6, -10.4, 7.6, 5.6, 0, 2.8, 2.2, seed=13)
    plaster_wall([(-17.2, -14.4), (-17.2, -22)], 2.0, name="wall_garden")

    bridge(6.2, (NORTH + SOUTH) / 2, Q, 10.6, 2.9, 2.0)
    # washing steps on the canal
    stairs(-7.2, NORTH, 0, 2.4, 6, .07, .17, .3); stairs(-15.2, NORTH, 0, 2.0, 6, .07, .17, .3)

    # ferry gate and landing
    paifang(RIM - .9, 7.4, Q, 4.6, 4.0); stairs(RIM, 7.4, Q, 4.2, 6, .07, .17, .34)
    ground("landing", [(RIM + 1.9, 3.6), (RIM + 5.2, 3.6), (RIM + 5.2, 11.2), (RIM + 1.9, 11.2)], -.92, 1.4, "stone_pale.slab")
    cargo_boat(17.9, 8.6, -1.0, Q + .04, 9.5); wupeng_boat(13.6, 14.6, -1.0, Q - .1, 5.8); wupeng_boat(13.2, 21.4, -1.0, Q + .08, 6.0)
    for y in (3.9, 7.4, 10.9): moor(RIM + 5.0, y, -.92, .95)
    rope([(16.0, 10.9, -.2), (17.0, 12.6, -.1)]); rope([(16.0, 3.9, -.2), (17.2, 4.6, -.1)])

    # the old boatman's shed on its plank stage
    for k, y in enumerate((-16.8, -14.2, -11.6)): walkway([(RIM - .3, y), (15.6, y)], 2.62, .10, seed=k, worn=.03, posts=2.2)
    shed("shed", 8.4, -14.2, 5.0, 2.8, Q, 0, 2.4, 1.4); nets(14.6, -11.2, .1, .1, 2.6); jars(9.9, -18.6, 2, 2); baskets(14.7, -17.4, .1, 3, ("gold", None, "leaf_pale"))
    b = Build("boatman"); basket(b, 9.6, -11.2, .0, .34, .5, "leaf_pale"); b.beam((14.9, -16.2, .1), (15.4, -12.2, .22), .10, .05, "wood_pale"); b.beam((14.6, -16.4, .13), (15.0, -12.0, .16), .07, .05, "wood")
    b.box(11.6, -16.3, .1, 12.5, -15.7, .50, "wood_pale.plank"); river_lantern(b, 12.05, -16.0, .56, .26, light=True)  # the broken lamp on his work box
    b.tube([(15.3, -17.9, -2), (15.3, -17.9, 2.7)], .07, "wood", 7); b.beam((15.3, -17.9, 2.6), (15.3, -17.2, 2.6), .05, .06, "wood"); lantern(b, 15.3, -17.3, 2.35, .2, .2); b.done()
    wupeng_boat(17.6, -13.0, -1.0, Q + .15, 6.6); wupeng_boat(13.4, -21.8, -1.0, Q - .06, 5.6)
    moor(15.8, -15.4, .1, .7); moor(12.4, -20.0, -1.0, 1.7)

    # river lanterns come in from the open water and climb the canal against its current
    trail = smooth([(30, -13, 0), (24.5, -7.5, 0), (18.6, -5.8, 0), (12.6, -4.3, 0), (6, -3.6, 0), (-4, -4.0, 0), (-14, -3.4, 0), (-32, -3.9, 0)], 1.0)
    lantern_drift([p[:2] for p in trail], -.99, 1.15, .21, .55, 1, 4); lantern_drift([(28, -14), (20, -9.5), (13.4, -7.5)], -.99, 1.3, .19, .8, 2, 4)

    # shoal with a stone lamp tower, reeds in the near corner
    shoal = island("shoal", smooth([(22.2, .6), (24.6, -.6), (27.4, 1.0), (27.0, 4.4), (24.2, 5.4), (22.0, 3.6)], .7, True), "silt", -.55, -2.4, 1.8, .18)
    tower(24.8, 2.4, -.62); lotus(20.4, 5.6, -1.04, 1.5, 14, 3, 1)
    spit = island("far_shoal", smooth(Ss([(12, -31), (15, -26.5), (18.5, -24.2), (22, -24.0), (27, -21), (30, -31)]), .8, True), "silt", -.35, -2.4, 2.4, .3)
    reedbed(shore(spit, (9, -32, 32, -16), 1500, -1.35, -.45, 3), spit, 2.1, 3); tufts(shore(spit, (9, -32, 32, -16), 500, -.75, 0, 4), spit, .34, "moss", 5)
    off = lambda gap: lambda x, y: math.dist((x, y), (24.8, 2.4)) > gap and noise.noise(Vector((x * .6, y * .6, 2))) > -.12
    reedbed(shore(shoal, (13.6, -21.4, 24.6, -10.4), 1500, -1.35, -.70, 5, lambda x, y: off(1.9)(x, y) and ((y - x) * R2 > -15.6 or (x + y) * R2 > 20.6)), shoal, 1.5, 5); blot("shoal_turf", [(24.6, 2.6, 2.1, 1.7, .3)], shoal, "grass", .02, .8, .05, seed=4)
    tufts(shore(shoal, (13.6, -21.4, 24.6, -10.4), 1500, -.95, 0, 6, off(1.25)), shoal, .34, "moss", 6); tufts(shore(shoal, (13.6, -21.4, 24.6, -10.4), 420, -.95, 0, 7, off(1.3)), shoal, .46, "leaf", 7, 7)
    crag([(x, y, -1.5, r, r * 1.2 + .3) for x, y, r in ((21.7, 3.4, .5), (25.4, -.4, .6), (27.6, 2.2, .45), (12.0, -26.5, .5), (11.9, 1.6, .4), (22.6, 5.0, .35), (24.2, -.9, .4), (12.7, 1.1, .3), (23.0, -.2, .35), (26.6, -.1, .5), (27.4, 3.6, .55), (26.6, 5.0, .4), (21.6, 1.9, .4), (24.9, 5.7, .45))], "shore_rock", seed=12)
    for i, (x, y) in enumerate(((16.6, -23.2), (17.3, -24.0), (18.2, -24.4), (19.2, -24.4), (20.1, -23.9))): moor(x, y, -1.0, .7 + .2 * (i % 2), .06)  # fish weir
    lotus(9.0 + 3.6, -8.6, -1.04, 1.1, 12, 2, 2); lotus(-21, -4.9, -1.04, 1.0, 10, 1, 3)

    # long slabs lead from the road over the bridge to the ferry gate; moss where nobody walks
    for lie, (n, line, wd) in enumerate((("way", [(2.4, -34), (3.4, -24), (5.2, -16), (6.2, -8.6)], .8), ("way", [(6.2, 1.4), (6.4, 5), (6.6, 12), (6.4, 40)], .8), ("way", [(6.6, 7.4), (10.6, 7.4)], 1.0), ("way", [(-40, .1), (-8, .1), (2, .2), (6.2, 1.6)], .6))):
        c = smooth([(*p, 0) for p in line], 1.2); side = [Vector((-(b[1] - a[1]), b[0] - a[0])).normalized() * wd for a, b in zip([c[0], *c], [*c[1:], c[-1]] + [c[-1]])][:len(c)]
        side[-1] = side[-2]; patch(n, [(p[0] + q.x, p[1] + q.y) for p, q in zip(c, side)] + [(p[0] - q.x, p[1] - q.y) for p, q in zip(c, side)][::-1], .012 + .006 * lie, "stone_pale.slab")
    mossy([(-3.2, -17.6, 1.7, .8, .1), (-.6, -27, 1.5, 1.1, .4), (.9, 13.6, .6, 1.5, 0), (9.6, 10.2, .7, 1.9, 0), (-8.8, -14.0, 2.8, .45, 0), (9.7, -19.8, .7, 2.0, 0), (.8, 21, .5, 2.2, 0), (-5.8, .9, 1.5, .45, 0), (-2.8, -22.8, 1.1, 1.5, .2), (8.9, 17.6, .8, 1.4, .1), (4.4, -11.6, 1.1, .6, .3), (8.8, -8.2, .9, .8, 0)], lambda x, y: 0, seed=20, blades=18, size=.20)

    # river street
    stall(3.0, 17.2, Q); stall(2.6, 23.4, Q, cloth="cloth_blue"); banner(2.0, 13.2, cloth="cloth_blue", rz=-.4); banner(1.4, 2.0, h=4.6, cloth="cloth_red", rz=-.5)
    cargo(8.2, 12.6); cargo(8.6, 3.4, n=3); jars(1.4, 7.0, 2, 3); baskets(4.4, 20.4, n=4); baskets(8.8, 15.6, n=3, fills=("gold", "leaf_pale")); cart(7.4, 22.0, rz=1.9, load="jars"); table(5.4, 4.2, rz=.15); table(4.2, .9, rz=-.1, benches=1)
    pots([(1.0, 3.2), (.9, 8.9), (.9, 13.3), (.8, 20.3), (-7.2, 1.7), (-13.8, 1.6), (-14.6, 1.5), (-.2, -13.9), (-6.6, -13.9)], seed=3)
    parasol(2.2, 12.2, .0); lantern_post(9.8, -.4); lantern_post(9.8, 19.2); lantern_post(-3.0, -.6); lantern_post(9.6, -7.4); lantern_post(2.4, -16.8); stone_lantern(-12.4, -.4)
    # south square
    well_head(-5.8, -19.4); crops(-15.8, -21.4, -12.4, -17.4, seed=2); fence([(-16.4, -16.6), (-11.8, -16.6), (-11.8, -22.4)], seed=2); drying_rack(-8.4, -14.6, rz=.1); clothesline(-1.6, -15.2, 1.8, -16.0); table(-1.0, -18.8, rz=.3)
    boat_repair(1.6, -25.4, 0, .5); fish_rack(1.0, -21.0, 0, .35); baskets(6.2, -26.4, n=4, fills=("cloth_pale", None, "gold")); jars(3.6, -28.6, 3, 2, stack=False); fish_rack(5.9, -25.0, 0, .5, 2.2); nets(-1.4, -21.6, 0, .3, 2.4); house("house_o", -7.4, -30.2, 8.2, 5.6, 0, 2.9, 1.5); plaster_wall([(-3.2, -27.6), (-3.2, -33)], 1.8, name="wall_front"); jars(-12.6, -14.2, 3, 1, stack=False); cart(-9.4, -18.0, rz=2.5); stone_lantern(-8.8, -21.0); cargo(8.0, -24.4, n=4)
    lawn = wobble([(-11.4, -22.0), (-8.0, -23.4), (-3.6, -23.0), (-3.0, -26.4), (-12, -27.2)], .4, .6, 3); blot("lawn_edge", [(-7.4, -24.6, 4.5, 2.2, .06)], lambda x, y: 0, "earth", .012, .5, .10, seed=3); blot("lawn", [(-7.4, -24.6, 4.5, 2.2, .06)], lambda x, y: 0, "grass", .024, .7, -.04, seed=3); grass(scatter(lawn, 150, 3), .03)
    verge = wobble([(7.2, -30), (7.8, -26.4), (10.2, -25.4), (10.4, -21.2), (10.6, -21), (10.4, -31)], .25, .6, 5, lambda x, y: x > 10.2); blot("verge_edge", [(9.0, -26.6, 1.25, 4.8, 0)], lambda x, y: 0, "earth", .012, .4, .06, seed=5); blot("verge", [(9.0, -26.6, 1.25, 4.8, 0)], lambda x, y: 0, "grass", .024, .6, -.06, seed=5); grass(scatter(verge, 60, 4), .03)
    for i, (x, y) in enumerate(((-9.4, .1), (-1.6, 2.2), (-20, 1.0), (8.2, -11.0), (-15.4, -7.0), (1.4, -7.4), (.7, 10.0), (1.0, 11.9))): shrub(x, y, r_=.38 + .08 * (i % 3), seed=i)
    willow(9.5, 25.2, seed=1, h=6.2); willow(9.2, -22.6, seed=2, h=5.8); willow(9.4, 1.4, seed=6, h=5.2); willow(-22.4, -.6, seed=5); tree(-6.4, -24.6, h=5, seed=11); jars(-1.0, -13.7, 3, 1, stack=False); pots([(-4.2, -23.4), (-3.4, -21.6), (3.0, -14.4), (3.6, -13.6)], seed=8); table(4.6, -14.6, rz=.2); cargo(-3.6, -15.8, n=3)
    tree(-6.8, 10.2, h=6, seed=1); tree(-16.0, 9.4, h=6.5, crown=2.2, seed=2); tree(-16.4, 19.4, h=6.5, seed=3); tree(-6.2, 20.6, h=6.2, seed=4); tree(-25, 11, h=6.8, crown=2.3, seed=5); tree(-6.8, 30.6, h=6.5, seed=6); tree(2.8, 30.4, h=6, seed=7)
    bamboo(-15.2, -9.0, n=12, seed=2); bamboo(-22.6, -15.6, n=14, seed=3); bamboo(-7.0, -8.6, n=9, h=5.2, seed=4, spread=.8); banana(-16.0, -14.6, seed=1); banana(-14.8, 2.4, seed=2)
    grass([p for p in scatter([(-30, NORTH + .1), (RIM - .3, NORTH + .1), (RIM - .3, 30), (-30, 30)], 420, 6) if (p[0] < -6 and p[1] < 1.4) or .4 < p[0] < 1.2 or p[0] > 10.0], 0, .18)
    grass([p for p in scatter([(-20, -24), (RIM - .3, -24), (RIM - .3, SOUTH), (-20, SOUTH)], 160, 7) if p[0] > 9.8 or p[1] > -7 or -14 < p[1] < -13.2], 0, .18)
