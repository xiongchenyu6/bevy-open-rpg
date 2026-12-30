"""锁妖镜廊 镜阵偏院: a zigzag gallery round a pond court; three standing mirrors ask which candle is true."""
from kit import *
from props_capital import *

SIZE, CENTRE, MOODS = (48, 30), (0, 0, 0), ("reflections",)
LIGHTS = {"reflections": (((50, 0, 28), 1.5, (1.0, .84, .40)), ((.09, .17, .15), .85), 0.8)}
ANCHORS = {  # x, y, facing in degrees (0 = +X), reach
    "spawn": (-9.0, -17.2, 90), "guide": (-5.4, -13.0, 180), "elite": (-8.6, -7.4, 0), "puzzle1": (-7.6, .4, 110), "puzzle2": (-1.0, 2.4, 110), "puzzle3": (6.0, 3.0, 110),
    "spring": (14.6, -2.2, 180), "story": (15.4, 5.0, 90), "event": (18.4, -3.6, 180), "chest": (24.0, -7.4, 180), "exit": (22.6, 4.6, 90),
}
MOVED = {"puzzle1": (-7.85, 0.15, 110), "spawn": (-9, -15.2, 175)}  # on the map, since the painting is done
POND = [(-3, -2), (1, -1.4), (6, -2.2), (10.8, -1.5), (13.6, -1.5), (13.8, -4.2), (12.0, -6.4), (10.8, -8.6), (12.2, -12.6), (8, -15.8), (2.6, -15), (-2.2, -14.2), (-3.6, -10), (-2.2, -6)]


def build():
    metal(); pond = wobble(POND, .4, .8, 3)
    basin_ground("court", [(-60, -60), (60, -60), (60, 60), (-60, 60)], [pond], 0, 1.8); water(-.5)
    patch("terrace", wobble([(-10.4, -1.4), (-3.4, -.9), (2, .2), (9.6, -.2), (10.2, 4.6), (-1.6, 4.6), (-1.8, 4.4), (-10.4, 4.4)], .12, .8, 4), .025, "stone_pale.slab"); patch("walk_s", [(-10.2, -40), (-7.6, -40), (-7.6, -15.4), (2.3, -15.4), (2.3, -17.6), (-7.6, -17.6), (-10.2, -17.6)], .02, "stone_pale.slab")
    garden_path((-8.5, -15.4), (-8.5, -1.5), 1.55); garden_path((10.3, 2.9), (23.35, 2.9)); garden_path((22.6, 3.9), (22.6, 6.4))  # from the way in to the mirrors and on to the far moon gate
    gallery([(-16.6, -16.4), (-16.6, -5.0), (-12.6, -5.0), (-12.6, 6.2), (-3.4, 6.2), (-3.4, 9.8), (11.0, 9.8)], gates=[(-15.4, -12.4), (-15.4, -9.4), (-11.4, .6), (-7.8, 5.0), (3.6, 8.6), (-13.8, -6.2)])
    zigzag_bridge([(1.4, -16.7), (1.4, -12.2), (5.2, -12.2), (5.2, -8.2), (1.8, -8.2), (1.8, -4.8), (4.4, -4.8), (4.4, -.1)])
    pond_rim(pond, 0, 2, gaps=[(1.4, -15.2, 1.4), (4.4, -1.6, 1.3), (12.3, -2.1, 1.3), (13.8, -2.9, 1.15), (13.9, -1.8, 1.0)]); b = Build("kneeling_stone"); hewn_stone(b, 13.75, -2.9, -.55, 1.05, 1.7, .63, .12, 5, "stone_pale"); b.done(block=False)  # to drink from

    # the three mirrors, each with its candle; the middle one is false
    for (x, y), (cx, cy), cold in (((-8.2, 2.0), (-7.2, 1.5), False), ((-1.25, 4.35), (-.06, 4.01), True), ((5.4, 4.6), (6.4, 4.1), False)): standing_mirror(x, y, .42, h=2.0, false=cold); candle_stand(cx + .15, cy - .25, cold=cold)
    # the watching mirrors in the gallery and the hall behind
    for x, y, a in ((-14.4, -14.0, 1.2), (-14.5, -7.6, .9), (-10.7, -2.7, .8), (-10.2, 3.6, .7), (3.2, 7.6, .3), (9.2, 7.4, .5), (24.4, -4.6, .9)): plinth(x, y, .3); standing_mirror(x, y, a, .3, 2.4, name="mirror_tall")
    for x, y, a in ((-16.8, -10.6, Q), (-6.0, 6.6, 0), (6.0, 10.2, 0)): standing_mirror(x, y, a, .3, 2.2, name="mirror_tall")
    hall("mirror_hall", 1.4, 18.6, 14, 7.4, 0, .9, 3.8, 5, 3.0, 1.8, frame="wood_red"); hall("side_hall", -20.6, 12, 8.4, 6, 0, .5, 3.2, 3, 2.2, 1.2, frame="wood"); house("far_f", 1.6, 30, 10, 6.4, 0, 3.4, 1.9); tree(-4.6, 27, h=6, seed=12); house("far_a", -29.5, -2, 9, 6.4, Q, 3.2, 1.8); house("far_b", -12, 25, 8, 6.4, 0, 3.4, 1.9); house("far_c", 14, 21, 8, 6.4, 0, 3.2, 1.8, lit=False)

    # storeroom and its yard
    house("storeroom", 16.0, 10.8, 8.4, 5.2, 0, 3.2, 1.7, door=-.4); leaning_mirrors(18.0, 7.8, 0, 3, 2); leaning_mirrors(13.2, 7.7, 0, 3, 5); cargo(18.2, 5.8, n=3); jars(11.9, 6.2, 2, 2); baskets(13.0, 5.0, n=2, fills=("cloth_pale", None)); lamp_post(11.6, 4.2)
    lit_sign(15.6, 8.0, 2.35); plaster_wall([(20.4, 6.6), (20.7, 6.6)], 2.5, name="wall_n"); moon_gate(22.6, 6.6, 0, 3.8, 3.1, 1.12); plaster_wall([(24.6, 6.6), (27.4, 6.6), (27.4, -10.6), (60, -10.6)], 2.5, name="wall_e"); house("far_d", 27.4, 14, 8, 6, 0, 3.2, 1.8)
    # painted screens and a fallen mirror on the east side
    folding_screen(18.6, -1.4, .2, panels=5, seed=1); folding_screen(22.4, .4, .75, panels=4, seed=2); shattered_mirror(17.0, -5.4); candle_stand(20.4, -2.8)
    rock_spring(12.0, -.9, rz=.25); pavilion(18.4, -12.4, 6, 2.1, base=.35, rz=.2, steps=(4, 2))
    scholar_rock(9.4, -17.0, 0, .9, 7); scholar_rock(13.8, -9.6, 0, .8, 15); scholar_rock(-5.0, -3.2, 0, .95, 4)
    patch("gate_bed", wobble([(25.0, 6.3), (27.1, 6.3), (27.1, 2.6), (26.3, 3.2), (25.5, 4.9)], .10, .5, 9), .04, "moss", False); bamboo(26.9, 5.8, n=8, h=3.6, spread=.6, seed=41); boulders(25.8, 5.6, 0, .32, 4); shrub(26.6, 4.2, .04, .42, seed=42)

    stones(along([(15.8, -8.0), (17.6, -9.4)], .75) + along([(15.4, -14.0), (11.4, -17.6), (9.6, -20.6), (6.0, -24.6), (5.4, -30)], .8), .03); table(14.4, -18.6, .03, .4); boulders(21.6, -15.0, 0, .75, 5); boulders(10.0, -24.0, 0, .62, 6); crops(4.8, -22.0, 7.8, -18.6, .04, seed=3); house("far_e", 35, -3.6, 7, 5.6, 0, 2.8, 1.5)
    # garden: lawns, bamboo behind the white walls, water plants
    for n, poly, s in (("lawn_e", [(12.6, -9.0), (16.0, -8.6), (27, -8.8), (27, -24), (11, -40), (4, -40), (4, -17.8), (9, -17), (12.6, -13.6)], 3), ("lawn_w", [(-15.2, -3.6), (-13.8, -3.6), (-13.8, 7.4), (-21, 7.4), (-26, 0), (-24, -14), (-18, -16.4), (-18, -3.6)], 5), ("lawn_nw", [(-13.6, 7.6), (-4.8, 7.6), (-4.8, 14), (-16, 14)], 6), ("lawn_sw", [(-14.8, -18.8), (-10.4, -18.8), (-10.4, -40), (-30, -40), (-30, -18.8)], 7)): patch(n, wobble(poly, .3, .8, s), .03, "grass"); grass(scatter(poly, 90, s), .03)
    for i, (x, y) in enumerate(((-19.4, -12.0), (-19.6, -7.4), (-15.6, -1.0), (-16.0, 3.6), (-10.2, 9.2), (-7.0, 9.4), (-22.6, -3.0), (29.6, -5.0), (30.6, -8.0), (24.2, 9.4), (-6.0, 12.2))): bamboo(x, y, n=13, seed=i)
    willow(12.6, -15.6, seed=2, h=5.2); tree(-17.8, 7.4, h=6, seed=3); tree(12.6, -22.6, h=5.4, seed=4, leaf="blossom"); tree(31.0, 1.0, h=5.6, seed=8); tree(6.6, -22.4, h=4.8, seed=5); tree(-22.8, 6.4, h=6, seed=6); banana(-14.6, -3.0, seed=1); banana(-19.0, -1.0, seed=3)
    lotus(8.6, -5.2, -.49, 1.9, 24, 5, 1); lotus(-.8, -10.6, -.49, 1.6, 18, 3, 2); lotus(8.8, -12.6, -.49, 1.8, 20, 3, 3); reeds([(11.2 + .2 * math.sin(i * 2), -7 - .45 * i) for i in range(6)] + [(-2.0 + .3 * math.sin(i), -5.4 - .5 * i) for i in range(4)], -.55, 1.5, seed=1)
    # south side: garden wall with the way in
    plaster_wall([(-60, -19.4), (-11.0, -19.4)], 2.2, name="wall_s"); moon_gate(-8.9, -19.4, 0, 3.8, 3.0); plaster_wall([(-6.8, -19.4), (3.6, -19.4), (3.6, -40)], 3.0, name="wall_s2"); house("near_a", -2.2, -27.4, 7.6, 5.4, 0, 2.7, 1.5); bamboo(-14.4, -21.8, n=12, h=5, seed=20); shrub(-5.6, -20.8, seed=9)
    for i, (x, y) in enumerate(((-10.6, -1.8), (-5.6, -17.9), (0, -18.2), (14.8, -7.4), (21.6, -9.6), (9.0, 7.0), (20.0, -16.0), (-13.8, -15.4))): shrub(x, y, r_=.42 + .08 * (i % 3), seed=i)
    garden_lantern(-4.6, -8.4); garden_lantern(8.3, .3); garden_lantern(-11.8, -12.8); garden_lantern(15.6, -14.8); pots([(-9.4, 4.3), (.2, 6.9), (6.4, 7.6), (20.0, 5.4), (24.8, 5.4)], seed=2); table(-13.0, -10.6, rz=.1)
    # patches of light thrown by the mirrors
    for p, q, w, a in (((-8.0, 1.6, 2.4), (-6.8, -4.4, 0), 260, 20), ((5.6, 4.2, 2.6), (10.4, 1.4, 0), 200, 20), ((-16.0, -8, 3), (-10.6, -9.6, 0), 260, 20), ((-12, -2, 3), (-9.4, -12.6, 0), 420, 13), ((8, 9, 3), (13.6, 2.2, 0), 300, 16), ((20.8, -2.6, 3), (16.2, -7.6, 0), 200, 20)): light_patch(p, q, w * 4, a)
    for x, y in ((-14, -11), (-11, 1), (-5.6, 4.8), (3.6, 8.2), (8.4, 8.2)): glow(x, y, 2.3, 60, (1, .72, .26))
