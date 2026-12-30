"""余杭客栈后院: riverside inn, walled courtyard, kitchen garden, market lane and boat landing."""
import math

from kit import *

SIZE, CENTRE, MOODS = (48, 30), (0, 0, 0), ("night", "dream")
LIGHTS = {"dream": (((63, 0, 62), 3.3, (1.0, .73, .44)), ((.46, .44, .68), .75), .1)}
Q = math.pi / 2
ANCHORS = {  # x, y, facing in degrees (0 = +X), reach
    "spawn": (-8.0, 1.5, 0), "exit": (17.5, 10.6, 0), "story": (-6.6, -2.6, 180), "market": (3.6, 8.7, 90), "event": (-3.4, 8.8, 90),
    "rest": (-3.0, -13.0, 200), "spring": (5.6, -12.0, 45), "dock": (12.4, -3.0, 0),
    "chest": (-11.4, -17.4, 90), "fight1": (6.5, 1.0, 200), "fight2": (7.5, -15.5, 135), "guide": (8.6, 5.2, 200),
}
MOVED = {"chest": (-10.65, -17.4, 90), "guide": (8.85, 4.2, 200), "market": (2.85, 8.45, 90), "spring": (5.35, -12, 45), "fight1": (0.1, 6.5, 200)}  # on the map, since the painting is done


def far_bank(x, y):
    shore = 21.0 + .55 * math.sin(y * .42) + .35 * math.sin(y * 1.13 + 1)
    t = max(0.0, min(1.0, (x - shore) / 1.5)); t = t * t * (3 - 2 * t)
    return -1.5 + 1.5 * t + .10 * math.sin(x * .9 + y * .4) * t


def build():
    rim = 11.0
    ground("town", [(-60, -20), (rim, -20), (rim, 60), (-60, 60)], 0, 2.6, "stone.flag")
    ground("quay_lip", [(rim - 0.55, -19.5), (rim + 0.12, -19.5), (rim + 0.12, 60), (rim - 0.55, 60)], 0.07, 0.3, "stone_pale.slab")
    ground("south_lip", [(-60, -20.12), (rim + .12, -20.12), (rim + .12, -19.5), (-60, -19.5)], 0.07, 0.3, "stone_pale.slab")
    water(-1.05)

    # far side: a grassy bank running down into the water, a dirt road, the first fields
    terrain("far_lawn", 20, -14, 60, 60, far_bank, "grass")
    ground("abutment", [(21.0, 9.0), (22.9, 9.0), (22.9, 12.2), (21.0, 12.2)], 0.05, 2.2, "stone_pale.slab")
    patch("road", wobble([(22.6, 9.4), (24.0, 8.2), (25.2, 3.0), (27.4, -3.0), (32, -9), (40, -15), (42, -13), (34, -7), (29.4, -1.6), (27.0, 4.0), (26.2, 9.6), (22.6, 11.9)], .35, .8, 4), .12, "earth")

    inn(-15, 0, 10.0, 7.2, Q)
    edge = lambda x, y: y > -8.8 or y < -18.9 or abs(x) > 18.9
    lawn = wobble([(-19, -19), (-3.0, -19), (-2.0, -15.5), (-2.9, -12), (-1.9, -8.6), (-19, -8.6)], .45, .7, 2, edge)
    lawn_e = wobble([(1.9, -8.6), (2.8, -11.5), (1.7, -14.5), (2.9, -19), (10, -19), (10, -8.6)], .45, .7, 6, lambda x, y: y > -8.8 or y < -18.9 or x > 9.9)
    patch("garden", lawn, 0.03, "grass"); patch("garden2", lawn_e, 0.03, "grass")
    patch("yard_moss", wobble([(-9, -7.8), (-6, -7.8), (-7.5, -6.6), (-9.4, -5.9)], .25, .5, 3), 0.02, "moss")
    patch("yard_moss", wobble([(7.4, -7.8), (10, -7.8), (10, -6.4), (8.6, -6.9)], .25, .5, 5), 0.02, "moss")
    plaster_wall([(-20.5, -8), (-1.8, -8)], name="wall_w"); plaster_wall([(1.8, -8), (10.2, -8)], name="wall_e"); moon_gate(0, -8)
    plaster_wall([(-20.5, -8), (-20.5, -19.2)], 2.1, name="wall_far")
    plaster_wall([(-20.5, 5.5), (-20.5, 12.6)], name="wall_n"); plaster_wall([(-11.3, 5.6), (-11.3, 9.2)], 2.1, name="wall_side")

    house("house_a", -7.0, 16.5, 7.6, 5.6, 0, door=1.2); house("house_b", 2.4, 16.8, 8.2, 6.0, 0, 3.1, 1.7, door=-1.5)
    house("house_c", -16.5, 17.2, 7.4, 6.4, 0, 3.0, 1.6); house("house_d", -27, 3, 9, 6.5, Q, 3.2, 1.8, lit=False); house("house_e", -27.5, 13, 8, 6.5, Q, 3.0, 1.7)
    hall("townhall", -2, 27.5, 12, 7, 0, 0.5, 3.4, 5, 2.8, 1.6, frame="wood"); house("house_f", -15.5, 27, 9, 7, 0, 3.2, 1.8, lit=False)
    house("house_g", -26, 25, 8, 6, 0, 3, 1.6); house("far_a", 28.5, 21, 7, 9, Q, 3, 1.7)

    # market lane
    stall(3.6, 11.6); stall(-3.4, 11.8, cloth="cloth_blue"); banner(8.0, 11.9, cloth="cloth_red"); banner(-10.4, 4.6, h=4.8, cloth="cloth_blue", rz=-0.3)
    baskets(5.9, 11.0, n=4); baskets(-5.9, 11.3, n=3, fills=("gold", "leaf_pale")); pots([(-10.4, 13.2), (-9.7, 13.4), (-3.6, 13.3), (6.9, 13.4), (7.6, 13.1)], seed=2)
    cart(5.6, 5.6, rz=2.6); clothesline(-1.6, 13.0, 0.3, 13.0, h=2.3, cloths=("cloth_blue", "cloth_pale"))

    # water front
    arch_bridge(16.0, 10.6, 0, 11.0, 2.9, 1.75)
    stairs(rim, -3.0, Q, 3.4, 6, 0.07, 0.17, 0.32)
    ground("landing", [(rim + 1.7, -5.4), (rim + 4.0, -5.4), (rim + 4.0, -0.6), (rim + 1.7, -0.6)], -0.92, 1.2, "stone_pale.slab")
    wupeng_boat(16.4, -4.2, -1.0, Q + .06); wupeng_boat(18.2, 3.6, -1.0, Q - .25, 5.8); wupeng_boat(4, -23.4, -1.0, 0.12, 6.0)
    for px in (-4.8, -1.2):
        b = Build("mooring"); b.tube([(rim + 4.2, px, -2.4), (rim + 4.2, px, 0.1)], 0.09, "wood", 8); b.done()
    lotus(-8, -21.6, -1.04, 2.2, 26, 5, 1); lotus(-13.5, -22.4, -1.04, 1.8, 18, 3, 2); lotus(-3.6, -21.2, -1.04, 1.2, 10, 1, 3); lotus(13.2, 5.4, -1.04, 1.4, 14, 2, 4)
    reeds([(-18 + .42 * i, -20.7 - .3 * (i % 3)) for i in range(9)], -1.15, 1.9, seed=1)
    reeds([(20.7 + .55 * math.sin(y * .42) + .3 * ((i * 7) % 5) / 5, y) for i, y in enumerate(-13 + .36 * k for k in range(104)) if not 7.4 < y < 13.6 and math.sin(y * .7) + .5 * math.sin(y * 1.9) > -.2], -1.2, 1.9, seed=2)

    # courtyard
    jars(-9.6, -7.0, 4, 2); jars(-10.6, 6.6, 3, 2); cargo(8.2, -5.8); cargo(8.7, 13.2, n=3)
    table(-7.6, 5.6, rz=.1); table(-5.0, 6.4, rz=-.15); drying_rack(-8.4, 9.4, rz=Q); drying_rack(9.0, 1.4, rz=Q, tiers=2); baskets(-7.4, 8.2, n=3, fills=("clay", "leaf_pale"))
    pots([(-9.2, -3.9), (-9.3, 3.7), (-9.2, 4.4)], seed=5)
    footprints([(10.6, -3.0), (6.4, -1.0), (1.0, -1.7), (-4.0, -1.9), (-8.6, -2.9)], .012)
    lantern_post(9.9, -7.0); lantern_post(9.9, 4.2); lantern_post(2.9, -7.2); blocker(-13.4, 0, 6.0, 7.0)

    # kitchen garden
    well(5.6, -13.6); rockery(-7.2, -10.4, s=.9); rockery(-18.4, -10.4, s=.8); stone_lantern(-3.2, -16.8); stone_lantern(3.4, -10.2); table(-15.0, -10.4, 0, .2)
    crops(-18.4, -18.0, -15.8, -13.2, seed=1); crops(-15.0, -18.0, -12.4, -13.2, seed=2, kind="moss")
    fence([(-11.7, -18.6), (-11.7, -12.3), (-17.2, -12.3)], seed=1); clothesline(4.2, -17.4, 8.2, -16.6); drying_rack(8.6, -10.0, rz=.2, tiers=2)
    stones(along([(-1.6, -13.6), (-3.4, -13.9)], .75) + along([(1.8, -12.8), (4.4, -12.4)], .75) + along([(-5.6, -13.6), (-10.6, -14.8), (-11.0, -16.8)], .75), .03)
    campfire(-4.8, -13.6); baskets(-10.6, -12.6, .03, n=2)

    willow(9.4, -10.6, seed=1); willow(9.4, 6.6, seed=2, h=6.0); willow(-5.6, -18.2, seed=3); willow(23.4, 4.0, .05, seed=4); willow(23.2, -6, .05, seed=9, h=6.4)
    for i, (x, y) in enumerate(((-19.4, -11.8), (-22.6, -16.4), (-22.6, -4), (-22.8, -1), (-22.6, 8.4), (-13.4, 11.8), (-22.4, -11), (-12.2, 13.6))):
        bamboo(x, y, n=13, seed=i)
    tree(-11.6, 13.2, seed=1); tree(7.8, 22, h=6, crown=2.3, seed=2); tree(-21, 21, h=6, seed=3); tree(-32, -6, h=6.5, crown=2.6, seed=4); tree(-9, 22, h=5.6, seed=5); tree(26.0, 15.6, h=5.8, seed=6); tree(-33, 9, h=6, seed=8); tree(7, 31, h=6, seed=7)
    banana(-9.8, -9.6, seed=1); banana(8.6, -18.0, seed=2); banana(-12.2, 7.8, seed=3)
    for i, (x, y) in enumerate(((-13, -9.3), (-3.4, -9.2), (6.2, -9.2), (-9.8, 8.8), (-2.2, 13.3), (10.2, 14.8), (-10.4, -18.7), (3.4, -18.4), (24.4, 0), (24.2, 13.4), (26, -3), (27.4, 3.4), (24.6, -9))):
        shrub(x, y, r_=.45 + .1 * (i % 4), seed=i)
    hut("hut", 30.4, 2.4, 4.6, 3.6, -.5, z=.05); haystack(31.4, -4.2, .05, .95); shrine(23.9, 5.6, .06, Q); fence([(27.2, 1.4), (29.6, -2.6), (33.6, -7.6)], .08, seed=4); crops(24.4, -10.6, 26.8, -4.6, .06, seed=6); baskets(28.0, 3.8, .08, n=2)
    for i, (x, y, r) in enumerate(((21.8, 7.8, .6), (22.4, 13.4, .5), (21.9, -2.4, .7), (22.5, -11.2, .8), (22.0, 1.4, .45))): rock(x, y, -.15, r)

    clear = lambda x, y: not (-12 < x < -11.4) and not (x < -12 and y < -12.8)
    grass(scatter(lawn, 190, 3, clear) + scatter(lawn_e, 110, 4), .03)
    grass(scatter([(22.6, -13), (40, -13), (40, 8), (22.6, 8)], 240, 7) + scatter([(23, 12.6), (36, 12.6), (36, 30), (23, 30)], 120, 8), .06, .34)
    grass([(x, y) for x, y in scatter([(-20, -7.6), (rim - 1, -7.6), (rim - 1, 12), (-20, 12)], 60, 5) if y < -7.0 or x < -10.2 or y > 11.4], 0, .2)
