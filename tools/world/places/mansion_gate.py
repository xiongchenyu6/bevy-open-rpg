"""尚书府影 京城府门: under the memorial arch into the forecourt, past the spirit screen and the lions, to a side door in the gate's shadow."""
from kit import *
from props_capital import *

SIZE, CENTRE, MOODS = (48, 30), (0, 0, 0), ("twomoons",)
LIGHTS = {"twomoons": (((46, 0, 62), 2.3, (.60, .74, 1.0)), ((.10, .14, .24), 1.0), 0.75)}
ANCHORS = {  # x, y, facing in degrees (0 = +X), reach
    "spawn": (13.0, -20.6, 90), "guide": (19.2, -8.6, 200), "fight1": (6.0, -3.6, 200), "event": (-8.6, -8.0, 60), "elite": (-11.4, 1.0, 0),
    "chest": (-25.4, -1.6, 0), "spring": (11.6, 5.6, 90), "exit": (-19.4, 7.6, 90),
}
MOVED = {"event": (-12.7, -11.3, 60), "chest": (-25.9, -1.35, 0), "elite": (-12.9, 1, 0), "spring": (11.35, 5.6, 90)}  # on the map, since the painting is done


def build():
    metal(); second_moon((52, 0, -40), .26, (.52, .44, 1.0)); wy = 9.6
    ground("street", [(-60, -60), (60, -60), (60, wy + 1), (-60, wy + 1)], 0, 1, "stone.flag"); ground("courts", [(-60, wy + 1), (60, wy + 1), (60, 60), (-60, 60)], .02, 1, "stone.slab")
    # processional paving on the gate's axis and the way in from the arch
    patch("axis", [(-6.4, -10.6), (2.4, -10.6), (2.4, 3.2), (-6.4, 3.2)], .03, "stone_pale.slab"); patch("entry", [(10.6, -40), (15.4, -40), (15.4, -6.4), (2.4, -6.4), (2.4, -9.4), (10.6, -9.4)], .025, "stone_pale.slab")
    patch("lane", [(-20.2, -.6), (-6.4, -.6), (-6.4, 1.0), (-18.6, 1.0), (-18.6, 9.0), (-20.2, 9.0)], .028, "stone_pale.slab"); moon_inlay(-2, -4.4, 2.2, .03)
    for q in (-6.9, 2.9): gutter([(q, -10.4), (q, -2.3)], .0)
    great_gate(-2, 8.6)
    tall_wall([(-60, wy), (-21.2, wy)], name="wall_w0"); tall_wall([(-17.6, wy), (-9.2, wy)], name="wall_w"); tall_wall([(5.2, wy), (19.4, wy), (19.4, 6.4), (60, 6.4)], name="wall_e")
    tall_wall([(-21.2, wy + .3), (-17.6, wy + .3)], 3.6, .5, "wall_door"); side_door(-19.4, wy - .1)
    # the neighbour's wall closes the yard on the west
    tall_wall([(-29.6, wy), (-29.6, -40)], 3.6, .5, "wall_nb", "plaster"); hall("neighbour", -36.0, 1.0, 11, 7, Q, .5, 3.4, 4, 2.6, 1.5, frame="wood"); tree(-31.6, 7.4, h=6.8, crown=2.3, seed=31); bamboo(-31.2, -3.4, n=16, h=6.4, seed=32)
    for i, (x, y) in enumerate(((-28.7, 7.6), (-28.8, -1.0), (-28.6, -4.6))): shrub(x, y, r_=.45 + .1 * i, seed=i + 40)
    # inside the walls: courts, halls and old trees
    hall("main_hall", -3, 26, 15, 8, 0, 1.0, 4.0, 5, 3.4, 2.0); hall("west_wing", -17.5, 20, 9, 6, 0, .5, 3.2, 3, 2.2, 1.2, frame="wood"); hall("east_wing", 12.6, 19.4, 9, 6, 0, .5, 3.2, 3, 2.2, 1.2, frame="wood", lit=False)
    house("wing_a", -28.4, 16, 8, 6, 0, 3.2, 1.8); house("wing_b", 24, 13, 9, 5.4, 0, 3.2, 1.8); house("wing_c", -31, 5 + 9, 5, 5, 0, 3); hall("back", -16, 32, 9, 6, 0, .5, 3.4, 3)
    tree(4.6, 15.6, h=7.6, crown=2.8, seed=3); tree(-9.4, 15.0, h=7.2, crown=2.6, seed=5); cypress(9.0, 13.2, h=8, seed=1); cypress(-13.0, 13.4, h=8.4, seed=2); cypress(-23.6, 12.6, h=7.6, seed=3); cypress(19.8, 10.6, h=7.8, seed=4); bamboo(-21.6, 14.4, seed=5); bamboo(1.6, 18, seed=6); scholar_rock(-6, 15.6, 0, 1.0, 13); tree(30, 9.6, h=6, seed=7)
    # forecourt
    stone_lion(-7.6, -.5, .55, s=1.2, eye="moon_gold"); stone_lion(3.6, -.5, .35, s=1.2, eye="moon_violet", cub=True); water_vat(-9.7, 3.6, moon="moon_gold"); water_vat(5.8, 3.6, moon="moon_violet", crescent=True)
    spirit_screen(-2, -13.2, 0, 10.4, 4.0)
    paifang(13.0, -13.6, 0, (2.4, 4.6, 2.4), 5.4, tile="tile", stone=True)
    sedan_chair(-11.0, -9.6, 0, .5); hitching_posts([(15.6, 3.2), (17.4, 3.3), (19.2, 3.1), (21.0, 3.3)]); cart(17.6, 1.2, rz=-2.8, load="jars")
    spout_basin(11.6, 8.7)
    banner(-10.6, 6.6, h=5.4, cloth="cloth_plum", rz=-.3); banner(6.2, 7.6, h=5.4, cloth="cloth_plum", rz=-.3)
    weapon_rack(23.4, -9.2, 0, .5); weapon_rack(7.6, 7.6, 0, 0); lamp_post(17.0, -11.4, watts=60); lamp_post(-10.8, 7.6)
    # planting beds with cypress rows
    for name, poly, s in (("bed_w", [(-17.6, -6.6), (-13.4, -6.6), (-13.4, -1.6), (-17.6, -1.6)], 1), ("bed_e", [(12.4, -5.2), (21.0, -5.2), (21.0, -1.6), (12.4, -1.6)], 2)):
        ground(name, poly, .22, .5, "stone_pale", "stone_pale"); x0, y0, x1, y1 = poly[0][0] + .3, poly[0][1] + .3, poly[2][0] - .3, poly[2][1] - .3; patch(name + "_soil", [(x0, y0), (x1, y0), (x1, y1), (x0, y1)], .26, "moss", False)
    for i, (x, y, h) in enumerate(((-15.7, -5.0, 5.6), (-14.8, -2.8, 7.0), (14.0, -3.4, 7.2), (16.8, -3.0, 6.4), (19.6, -3.6, 7.6), (-23.5, 6.2, 7.0), (-25.6, 6.3, 6.4), (26.8, 3.4, 6.8))): cypress(x, y, .2, h, seed=i + 10)
    shrub(-16.6, -2.6, .24, seed=1); shrub(18.2, -4.4, .24, .5, seed=2); shrub(15.4, -4.4, .24, .45, seed=3); boulders(-14.2, -5.6, .2, .5, 3); grass(scatter([(-17, -6), (-14, -6), (-14, -2), (-17, -2)], 26, 3) + scatter([(12.8, -4.8), (20.6, -4.8), (20.6, -2), (12.8, -2)], 44, 4), .25)
    # guard lodge on the east, stone lanterns, near side of the street
    house("lodge", 30.6, -1.4, 5.4, 5.6, 0, 2.7, 1.4); jars(26.4, -4.8, 2, 2); table(21.2, -8.8, rz=.2)
    for x, y in ((-9.6, -3.4), (7.4, -9.6)): garden_lantern(x, y, s=1.1, watts=28)
    # the bearers left their fire and their tea when the side door opened
    fire_bowl(-14.6, -9.4, h=.8, flame="lan_gold"); table(-16.8, -8.6, rz=.35, benches=1)
    plaster_wall([(-60, -19.0), (8.6, -19.0)], 2.2, name="near_wall"); plaster_wall([(8.6, -19.0), (8.6, -40)], 2.2, name="near_wall2"); plaster_wall([(17.4, -40), (17.4, -13.0), (60, -13.0)], 2.2, name="near_wall3")
    patch("near_garden", [(-40, -40), (8.4, -40), (8.4, -19.2), (-40, -19.2)], .03, "grass"); patch("near_garden2", [(17.6, -40), (60, -40), (60, -13.2), (17.6, -13.2)], .03, "grass")
    house("near_a", 1.0, -26.0, 8, 5.6, 0, 2.8, 1.5); house("near_b", 24.6, -17.6, 8, 5.4, 0, 2.8, 1.5); tree(-12.6, -20.8, h=5.4, seed=11); tree(6.6, -21.8, h=4.6, crown=1.5, seed=12); bamboo(19.4, -15.4, n=12, h=4.8, seed=8); tree(30.2, -9.8, h=5, seed=14); scholar_rock(-3.6, -21.4, 0, .8, 10)
    for i, (x, y) in enumerate(((-19.6, -17.9), (-14.8, -18.1), (18.6, -11.9), (18.4, 5.6), (9.6, -18.2), (-10.6, -20.6), (18.8, -13.9), (-3, -18.2), (24.4, -12.0))): shrub(x, y, r_=.5, seed=i)
    pots([(-12.6, 7.9), (-13.4, 8.0), (14.2, 8.4), (15.0, 8.5), (25.8, 4.9)], seed=2); jars(-17.0, 8.3, 2, 1); cargo(-23.4, 8.0, n=2)
    # the west side: a yard of parked chairs and an old tablet, cypresses that keep the side door dark
    planter(26.8, 3.4, 2.2, 2.2, .26); planter(-14.8, 7.4, 2.0, 2.0, .26); ground("bed_nw", [(-27.8, 1.6), (-22.6, 1.6), (-22.6, 7.2), (-27.8, 7.2)], .22, .5, "stone_pale", "stone_pale"); patch("bed_nw_soil", [(-27.5, 1.9), (-22.9, 1.9), (-22.9, 6.9), (-27.5, 6.9)], .26, "moss", False)
    cypress(-26.4, 3.6, .2, 7.2, seed=21); shrub(-24.6, 2.8, .24, seed=22); scholar_rock(-24.2, 4.2, .2, .85, 4); cypress(-14.8, 7.4, .2, 7.4, seed=23)
    stele(-22.4, -1.2, .45, h=3.7, carried=True); garden_lantern(-23.7, -2.9, watts=22); garden_lantern(-27.2, -.6, watts=22); sedan_chair(-18.2, -11.6, 0, 1.3); sedan_chair(-15.0, -13.4, 0, 1.15); hitching_posts([(-20.6, -7.2), (-21.0, -5.4)]); jars(-22.6, -9.0, 3, 1)
    patch("stele_moss", wobble([(-23.2, -4.2), (-19.4, -4.2), (-19.2, -.6), (-23.0, -.4)], .35, .6, 5), .02, "moss"); grass(scatter([(-23, -4), (-19.6, -4), (-19.6, -.8), (-23, -.8)], 26, 5), .02)
    crops(-10.4, -26.2, -5.6, -20.6, .04, seed=3); fence([(-4.6, -30), (-4.6, -20.6)], .03, seed=2); clothesline(5.4, -28.6, 7.4, -24.0, .03); stones(along([(.8, -29.6), (5.2, -31.0), (7.8, -34.0)], .8), .03)
    grass(scatter([(-14, -30), (8, -30), (8, -19.6), (-14, -19.6)], 150, 8) + scatter([(18, -20), (30, -20), (30, -13.6), (18, -13.6)], 60, 9), .03)
