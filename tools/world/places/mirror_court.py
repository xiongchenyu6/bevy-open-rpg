"""照影妖门 镜阵中庭: the minister's court, a mosaic floor inside a ring of tall bronze mirrors, the green-tiled hall above it."""
from kit import *
from props_capital import *

SIZE, CENTRE, MOODS = (48, 30), (0, 0, 0), ("minister",)
LIGHTS = {"minister": (((46, 0, 34), 1.6, (.46, .84, .80)), ((.05, .13, .13), 1.0), .85)}
CX, CY = 1.0, -6.0
RING = (-20, 8, 35, 62, 118, 145, 172, 200, 228, 254)
TURN = {35: 35, 62: 8, 228: -28}  # mirrors that would be seen edge-on show some of their face
ANCHORS = {"spawn": (CX, -20.6, 90), "boss": (CX, CY + 1.2, -90)}
MOVED = {"spawn": (1, -20.6, 75)}  # on the map, since the painting is done


def build():
    metal(); pools = [[(-12.4, -22.6), (-2.0, -22.6), (-2.0, -18.2), (-12.4, -18.2)], [(4.0, -22.6), (14.4, -22.6), (14.4, -18.2), (4.0, -18.2)]]
    basin_ground("court", [(-60, -60), (60, -60), (60, 60), (-60, 60)], pools, 0, 1.4, "court_stone.slab", "stone_pale.block"); water(-.42)
    for x0, x1 in ((-12.4, -2.0), (4.0, 14.4)):
        for a in ([(x0 - .3, -22.9), (x1 + .3, -22.9), (x1 + .3, -22.56), (x0 - .3, -22.56)], [(x0 - .3, -18.24), (x1 + .3, -18.24), (x1 + .3, -17.9), (x0 - .3, -17.9)], [(x0 - .3, -22.6), (x0 + .04, -22.58), (x0 + .04, -18.22), (x0 - .3, -18.2)], [(x1 - .04, -22.58), (x1 + .3, -22.58), (x1 + .3, -18.22), (x1 - .04, -18.22)]): ground("pool_lip", a, .12, .4, "marble", "marble")
    patch("axis", [(CX - 1.9, -40), (CX + 1.9, -40), (CX + 1.9, 6), (CX - 1.9, 6)], .015, "stone_pale.slab"); patch("cross", [(-15.6, CY - 1.4), (20.0, CY - 1.4), (20.0, CY + 1.4), (-15.6, CY + 1.4)], .012, "stone_pale.slab")
    mosaic(CX, CY, 8.0); palace(CX, 16.0); spirit_ramp(CX, 9.7, 2.2, 14, 2.0)
    b = Build("light_paths")  # bronze lines and a ring of pale stones that tie every mirror to the floor of the array
    for k in range(64):
        a0, a1 = (k + .012) * math.tau / 64, (k + .988) * math.tau / 64; b.add([(CX + q * math.cos(a), CY + q * math.sin(a), .030 + .004 * (k % 3)) for q, a in ((11.5, a0), (11.84, a0), (11.84, a1), (11.5, a1))], [(0, 1, 2, 3)], "bronze" if k % 8 == 0 else ("stone", "stone_pale", "stone")[k % 3])
    for deg in RING:
        a = math.radians(deg); u, v = Vector((math.cos(a), math.sin(a), 0)), Vector((-math.sin(a), math.cos(a), 0)); c = Vector((CX, CY, .028)); b.add([c + u * q + v * e for q, e in ((8.5, -.07), (11.5, -.07), (11.5, .07), (8.5, .07))], [(0, 1, 2, 3)], "bronze")
    b.done(walk=True, block=False)

    # the ring: open towards the viewer so nothing stands in front of the fight
    for deg in RING:
        a = math.radians(deg); r = 10.1; great_mirror(CX + r * math.cos(a), CY + r * math.sin(a), a - Q + math.radians(TURN.get(deg, 0)), 3.9 if 30 < deg < 180 else 3.3)
    for deg in (-6, 21, 48, 76, 104, 131.5, 158, 186, 214, 241):
        a = math.radians(deg); fire_bowl(CX + 9.6 * math.cos(a), CY + 9.6 * math.sin(a), flame="flame_green" if deg not in (76, 104) else "lan_gold")
    # reflected light crossing the floor
    for deg, to in ((62, 215), (118, 320), (145, 10), (35, 180), (200, 60)): a, t = math.radians(deg), math.radians(to); light_patch((CX + 9.4 * math.cos(a), CY + 9.4 * math.sin(a), 3.2), (CX + 4.2 * math.cos(t), CY + 4.2 * math.sin(t), 0), 1100, 13, (.75, 1.0, .62) if deg % 2 else (1.0, .82, .42))

    # foot of the terrace
    mirror_rack(-7.2, 9.0, cols=7, rows=3); mirror_rack(9.2, 9.0, cols=7, rows=3); tripod_cauldron(-4.0, 7.4, s=1.1); tripod_cauldron(6.0, 7.4, s=1.1); map_table(11.4, 4.4, 0, .3); stone_lion(-3.6, 4.4, .1, s=.9, eye="flame_green"); stone_lion(5.6, 4.4, -.1, s=.9, eye="flame_green", cub=True)
    for x in (-6.6, 8.6): tripod_cauldron(x, 11.0, 2.2, .85)
    # west gallery and the houses behind it
    gallery([(-17.6, -24.0), (-17.6, 9.6)], gates=[(-16.4, CY), (-16.4, -14)], w=2.6, h=3.0)
    pavilion(-17.6, CY, 4, 2.0, base=.34, h=3.7, rise=2.0, seat=False, steps=(1,))
    for y in (-18.6, -11.2, -1.2, 4.6): plinth(-14.9, y, .3); standing_mirror(-14.9, y, 1.2, .3, 2.5, name="mirror_tall")
    hall("west_hall", -25.6, 0, 12, 7, Q, .8, 3.8, 5, 2.8, 1.6); hall("north_hall", -17.6, 21, 9, 7, 0, .8, 3.6, 3, 2.6, 1.5); house("far_n", -9.6, 29, 9, 6, 0, 3.4, 1.9); cypress(-13.4, 13.4, h=7.6, seed=1); cypress(-14.6, 16.8, h=7, seed=2); cypress(-12.6, 10.6, h=6.6, seed=3)
    hall("rear_hall", 3.4, 31.0, 13, 7, 0, .8, 3.8, 5, 2.8, 1.6)
    for i, (x, y, h) in enumerate(((-3.4, 25.6, 7.4), (6.2, 25.0, 7.8), (10.4, 25.8, 7.0), (13.6, 23.4, 7.4))): cypress(x, y, 0, h, seed=i + 20)
    # east side: spare mirrors under the trees, a wall and roofs beyond
    for x, y, a in ((16.6, 1.6, .5), (20.2, .9, .65), (23.8, .2, .6)): great_mirror(x, y, a, 3.0)
    ground("bed_e", [(16.6, -16.4), (23.2, -16.4), (23.2, -12.4), (16.6, -12.4)], .24, .5, "marble", "marble"); patch("bed_e_soil", [(16.9, -16.1), (22.9, -16.1), (22.9, -12.7), (16.9, -12.7)], .28, "moss", False)
    cypress(18.6, -14.0, .22, 5.8, seed=4); cypress(21.4, -14.2, .22, 5.4, seed=5); shrub(20.0, -15.2, .26, seed=1); scholar_rock(22.2, -13.4, .22, .6, 10); shrub(17.6, -15.4, .26, .45, seed=2)
    ground("bed_ne", [(15.6, 3.6), (26, 3.6), (26, 7.0), (15.6, 7.0)], .24, .5, "marble", "marble"); patch("bed_ne_soil", [(15.9, 3.9), (25.7, 3.9), (25.7, 6.7), (15.9, 6.7)], .28, "moss", False)
    for i, (x, y, h) in enumerate(((16.8, 5.2, 7.2), (19.2, 5.8, 6.6), (21.6, 5.0, 7.4), (24.2, 5.6, 6.8))): cypress(x, y, .22, h, seed=i + 8)
    for i, (x, y, r) in enumerate(((17.9, 4.4, .45), (20.5, 4.6, .6), (22.9, 4.5, .4), (25.2, 4.5, .55), (18.2, 6.3, .5))): shrub(x, y, .26, r, "leaf" if i % 2 else "leaf_pale", i + 60)
    tall_wall([(15.0, 10.6), (15.0, 9.6), (60, 9.6)], 4.2, name="wall_n"); hall("east_hall", 22, 15.4, 9, 6, 0, .6, 3.4, 3, 2.4, 1.4); tall_wall([(25.4, -9.6), (25.4, -40)], 3.0, name="wall_e"); house("far_e", 30.6, -7.0, 7, 6, 0, 3, 1.6)
    # south: pools, lamps, near trees
    lotus(-8.6, -20.8, -.41, 1.6, 18, 4, 1); lotus(11.4, -20.2, -.41, 1.5, 16, 3, 2); lotus(-4.0, -19.4, -.41, .8, 7, 1, 3)
    for x in (CX - 2.4, CX + 2.4): garden_lantern(x, -17.2, s=1.0); garden_lantern(x, -24.0, s=1.0)
    for x, y in ((-13.6, -15.4), (13.0, -16.6), (22.6, -5.4), (-13.4, 7.6), (13.2, 1.6)): garden_lantern(x, y, s=1.0)
    banner(-3.4, 8.9, h=6.4, cloth="cloth_green"); banner(4.6, 8.9, h=6.4, cloth="cloth_green")
    patch("lawn_s", wobble([(-30, -40), (-1.6, -40), (-1.6, -25.2), (-13, -25.0), (-30, -25.4)], .3, .8, 3), .03, "grass"); patch("lawn_s2", wobble([(3.8, -40), (24.8, -40), (24.8, -25.0), (3.8, -25.2)], .3, .8, 4), .03, "grass"); grass(scatter([(-12, -34), (-2, -34), (-2, -25.6), (-12, -25.6)], 70, 3) + scatter([(4.2, -31), (11, -31), (11, -25.6), (4.2, -25.6)], 60, 4), .03)
    tree(-6.8, -27.0, h=4.6, crown=1.7, seed=3); cypress(5.8, -27.4, h=4.8, seed=7); shrub(-3.0, -26.6, seed=5); shrub(8.4, -25.8, seed=6); boulders(-3.4, -28.6, 0, .55, 7); shrub(23.6, -10.4, seed=8); shrub(-15.0, -22.0, seed=9)
    # clutter that tells of the work done here: crates of mirrors, one broken
    shattered_mirror(18.4, -4.4); cargo(23.0, -8.4, n=4); leaning_mirrors(24.6, -12.4, Q + math.pi, 4, 3); cargo(-14.2, -9.0, n=3)
