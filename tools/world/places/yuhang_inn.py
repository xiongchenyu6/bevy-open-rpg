"""余杭客栈后院: riverside inn, walled courtyard, kitchen garden, market lane and boat landing."""
import math

from kit import *

SIZE, CENTRE, MOOD = (48, 30), (0, 0, 0), "night"
Q = math.pi / 2
ANCHORS = {  # x, y, facing in degrees (0 = +X), reach
    "spawn": (-8.2, 1.5, 0), "exit": (17.5, 10.6, 0), "story": (-6.6, -2.6, 180), "market": (3.6, 8.7, 90), "market2": (-3.4, 8.8, 90),
    "rest": (-3.0, -13.0, 200), "well": (5.6, -12.0, 45), "dock": (12.4, -3.0, 0), "gate": (0.0, -6.7, -90),
    "chest": (-16.0, -15.6, 90), "fight1": (6.5, 1.0, 200), "fight2": (7.5, -15.5, 135), "guide": (8.6, 5.2, 200),
}


def build():
    rim = 11.0
    ground("town", [(-60, -20), (rim, -20), (rim, 60), (-60, 60)], 0, 2.6, "stone.flag")
    ground("quay_lip", [(rim - 0.55, -20), (rim + 0.12, -20), (rim + 0.12, 60), (rim - 0.55, 60)], 0.07, 0.3, "stone_pale.slab")
    ground("south_lip", [(-60, -20.12), (rim + .12, -20.12), (rim + .12, -19.5), (-60, -19.5)], 0.07, 0.3, "stone_pale.slab")
    ground("far_bank", [(21, -12), (60, -12), (60, 60), (21, 60)], 0, 2.6, "earth")
    patch("far_lawn", [(21.4, -11.6), (60, -11.6), (60, 60), (21.4, 60)], 0.02, "grass")
    water(-1.05)

    inn(-15, 0, 10.0, 7.2, Q)
    lawn = [(-19, -19), (-2.2, -19), (-1.6, -14.5), (-2.4, -8.6), (-19, -8.6)]
    patch("garden", lawn, 0.03, "grass")
    patch("garden2", [(2.2, -8.6), (1.8, -13.5), (3.0, -19), (10, -19), (10, -8.6)], 0.03, "grass")
    patch("yard_moss", [(-9, -7.8), (-6, -7.8), (-7.5, -6.6), (-9.4, -5.9)], 0.02, "moss")
    plaster_wall([(-20.5, -8), (-1.8, -8)], name="wall_w"); plaster_wall([(1.8, -8), (10.2, -8)], name="wall_e"); moon_gate(0, -8)
    plaster_wall([(-20.5, -8), (-20.5, -19.2)], 2.1, name="wall_far")
    plaster_wall([(-20.5, 5.5), (-20.5, 12.6)], name="wall_n"); plaster_wall([(-11.3, 5.6), (-11.3, 9.2)], 2.1, name="wall_side")

    house("house_a", -7.0, 16.5, 7.6, 5.6, 0, door=1.2); house("house_b", 2.4, 16.8, 8.2, 6.0, 0, 3.1, 1.7, door=-1.5)
    house("house_c", -16.5, 17.2, 7.4, 6.4, 0, 3.0, 1.6); house("house_d", -27, 3, 9, 6.5, Q, 3.2, 1.8, lit=False); house("house_e", -27.5, 13, 8, 6.5, Q, 3.0, 1.7)
    hall("townhall", -2, 27.5, 12, 7, 0, 0.5, 3.4, 5, 2.8, 1.6, frame="wood"); house("house_f", -15.5, 27, 9, 7, 0, 3.2, 1.8, lit=False)
    house("house_g", -26, 25, 8, 6, 0, 3, 1.6); house("far_a", 27, 21, 7, 9, Q, 3, 1.7); house("far_b", 27.5, 9, 6.5, 8, Q, 2.9, 1.6, lit=False)

    stall(3.6, 11.6); stall(-3.4, 11.8, cloth="cloth_blue"); banner(8.0, 11.9, cloth="cloth_red"); banner(-10.4, 4.6, h=4.8, cloth="cloth_blue", rz=-0.3)
    arch_bridge(16.0, 10.6, 0, 11.0, 2.9, 1.75)
    stairs(rim, -3.0, Q, 3.4, 6, 0.07, 0.17, 0.32)
    ground("landing", [(rim + 1.7, -5.4), (rim + 4.0, -5.4), (rim + 4.0, -0.6), (rim + 1.7, -0.6)], -0.92, 1.2, "stone_pale.slab")
    wupeng_boat(16.4, -4.2, -1.0, Q + .06); wupeng_boat(18.2, 3.6, -1.0, Q - .25, 5.8); wupeng_boat(4, -23.2, -1.0, 0.12, 6.0)
    for px in (-4.8, -1.2):
        b = Build("mooring"); b.tube([(rim + 4.2, px, -2.4), (rim + 4.2, px, 0.1)], 0.09, "wood", 8); b.done()

    jars(-9.6, -7.0, 4, 2); jars(-10.6, 6.6, 3, 2); cargo(8.2, -5.8); cargo(8.7, 13.2, n=3)
    table(-7.6, 5.6, rz=.1); table(-5.0, 6.4, rz=-.15); table(-15.6, -11.0, 0, .2)
    well(5.6, -13.6); rockery(-11.0, -17.2, s=1.1); rockery(-18.4, -10.4, s=.8)
    lantern_post(9.9, -7.0); lantern_post(9.9, 4.2); lantern_post(2.9, -7.2); stone_lantern(-3.0, -15.4); stone_lantern(3.4, -10.2)
    b = Build("campfire")
    with b.at(-4.6, -13.6):
        for i in range(8):
            with b.at(math.cos(i * .785) * .5, math.sin(i * .785) * .5, .08):
                b.blob(.16, "stone_dark", .8, .3, 1)
        for i in range(4):
            a = i * 1.6; b.tube([(math.cos(a) * .4, math.sin(a) * .4, .05), (-math.cos(a) * .1, -math.sin(a) * .1, .5)], .05, "bark", 6)
        with b.at(0, 0, .25):
            b.blob(.2, "lantern", 1.5, .5, 1)
    b.done()
    b = Build("logs")
    for lx, ly, a in ((-5.8, -12.6, .7), (-4.0, -15.0, 2.9)):
        with b.at(lx, ly, .18, a):
            b.tube([(-.8, 0, 0), (.8, 0, 0)], .18, "bark", 9)
    b.done()

    willow(9.4, -10.6, seed=1); willow(9.3, 7.6, seed=2, h=6.0); willow(-5.8, -18.4, seed=3); willow(22.8, 4.4, seed=4); willow(22.5, -6, seed=9, h=6.4)
    for i, (x, y) in enumerate(((-18.6, -17.4), (-16.8, -18.2), (-19.2, -15.0), (-22.6, -4), (-22.8, -1), (-22.6, 8.4), (-13.4, 11.8), (-22.4, -11))):
        bamboo(x, y, n=13, seed=i)
    tree(-11.6, 13.2, seed=1); tree(7.8, 22, h=6, crown=2.3, seed=2); tree(-21, 21, h=6, seed=3); tree(-32, -6, h=6.5, crown=2.6, seed=4); tree(-9, 22, h=5.6, seed=5); tree(24.5, 15.6, h=5.8, seed=6); tree(-33, 9, h=6, seed=8); tree(7, 31, h=6, seed=7)
    banana(-9.8, -9.6, seed=1); banana(8.6, -18.0, seed=2); banana(-12.2, 7.8, seed=3)
    for i, (x, y) in enumerate(((-13, -9.3), (-7, -9.2), (-3.4, -9.2), (4.4, -9.1), (7.2, -9.2), (-9.8, 8.8), (-2.2, 13.3), (6.6, 14.2), (-19.4, -13), (10.2, 14.8), (-14.6, -18.6), (4.2, -18.4), (22, 0), (22.2, 8), (23, 12))):
        shrub(x, y, r_=.45 + .1 * (i % 4), seed=i)
    keep = lambda x, y: not (-3 < x < 3 and y > -18)
    grass(scatter(lawn, 150, 3, keep) + scatter([(3, -19), (10, -19), (10, -8.8), (2.4, -8.8)], 80, 4), .03)
    grass([(x, y) for x, y in scatter([(-20, -7.6), (rim - 1, -7.6), (rim - 1, 12), (-20, 12)], 60, 5) if y < -7.0 or x < -10.2 or y > 11.4], 0, .2)
