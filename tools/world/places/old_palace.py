"""王城旧宫 / 心渊回廊: the old palace court, a corridor hung with lamps from end to end, halls falling in, a stone door going down."""
import bpy

from kit import *
from props_dream import *

SIZE, CENTRE, MOODS = (48, 30), (0, 0, 0), ("lamps", "hearts")
LIGHTS = {"lamps": (((58, 0, -44), 1.25, (.80, .70, .90)), ((.150, .152, .27), 1.0), 1.0),
          "hearts": (((40, 0, -30), .60, (.38, .54, .96)), ((.030, .042, .095), 1.0), 1.0)}
Z0 = -.75
ANCHORS = {
    "spawn": (-2.0, -23.0, 90), "guide": (-4.4, -13.8, 330), "fight1": (1.0, -2.6, 90), "story": (-4.0, 3.2, 135), "event": (11.6, 3.6, 135), "exit": (3.2, 7.4, 90),
    "spring": (10.4, -7.4, 0), "chest": (21.6, .6, 200),
}
MOVED = {"fight1": (0.5, 5, 90)}  # on the map, since the painting is done


def build():
    sky_card(lamps=((.045, .055, .14), (.22, .16, .27), 0), hearts=((.012, .018, .055), (.06, .08, .20), .8))
    by_mood("moss", hearts=((.030, .055, .045), 0)); by_mood("glow_gold", hearts=((1.0, .48, .12), 7.0), lamps=((1.0, .40, .05), 2.2)); still_water(Z0, (.012, .022, .036), .36, 0, ripple=.03)
    court = wobble([(-44, -12), (-7.1, -12), (-7.1, -40), (2.6, -40), (2.6, -19), (4.0, -13.6), (9.6, -11.8), (13.4, -11.0), (15.2, -6), (20.0, -4.4), (23.6, .4), (40, 2), (40, 44), (-44, 44)], .45, .8, 4, lambda x, y: x < -7 and y < -11)
    ground("court", court, 0, 2.6, "stone.slab", "basalt_pale.block"); slabs([(5.6, -14.4), (7.4, -13.6), (4.2, -17), (15.2, -8.6), (17.2, -6.6), (22, -2.4), (3.8, -21), (12.0, -13.0)], Z0 + .1, 1.1, "stone_pale", 3)
    ground("west_yard", [(-44, -44), (-7.4, -44), (-7.4, -12.4), (-44, -12.4)], -.02, 2, "moss", "basalt_pale.block")
    b, k = Build("way"), random.Random(6)  # carved middle way from the gate to the stone door
    for i in range(52):
        y = -36 + i * .85; x = -2 + 5.2 * max(0, min(1, (y + 14) / 14)) ** 2 * (3 - 2 * max(0, min(1, (y + 14) / 14)))
        if y > 7: break
        for q in (-1, 0, 1):
            if k.random() < .86: b.box(x + q * 1.0 - .48, y + .02, -.05, x + q * 1.0 + .48, y + .83, .035 + k.uniform(-.008, .012), "stone_pale" if q else "marble")
        for q in (-1, 1):
            if k.random() < .85: b.box(x + q * 1.62 - .09, y, -.05, x + q * 1.62 + .09, y + .85, .10, "basalt_pale")
    b.done(walk=True, block=False)

    # west: the throne hall facing the court, its near corner fallen in; in front the branch lamp for all the names
    palace("throne", -14.6, 1.6, 15, 8, Q, 1.1, 3.8, 5, "wood_red", open_bay=2, keep=lambda x, y, z: not (y < -2.2 + .7 * math.sin(x * 2) + .4 * math.sin(z * 4) and x > -14.2 + .6 * math.sin(y * 3)), steps=(0,)); rubble(-8.0, -5.4, 46, 1.9, 0, .9, "bleach_dark", "tile_pale", 3, .42)
    b = Build("beams"); [b.beam((-9.6 + .5 * i, -7.4 + 1.1 * i, .1), (-10.6 + .3 * i, -4.6 + .5 * i, 2.0 - .4 * i), .22, .26, "wood_red") for i in range(4)]; b.done()
    branch_lamp(-5.8, 5.0, 0, 4.2); branch_lamp(-6.2, -1.4, 0, 3.7, .7, 5)
    # north: the long corridor, a lamp in every bay, one stretch open to the sky
    gallery("corridor", 3.4, 12.6, 0, 46, 3.0, .32, 3.2, 1.25, bays=18, keep=lambda x, y, z: not (7.4 + .5 * math.sin(y * 3) < x < 12.4 + .6 * math.sin(y * 2.2)), skip=((11, -1), (11, 1), (12, -1)), rail=(1,)); rubble(9.8, 10.2, 34, 1.7, 0, .7, "tile_pale", "red_faded", 4, .36); stairs(3.2, 10.8, 0, 2.6, 1, .32, .16, .34)
    stone_door(3.2, 9.4, 0, 3.4, 4.5, .85); broken_mirror(12.6, 5.6, 0, 1.6); columns([(15.2, 6.4, 0, 4.4, False), (17.0, 8.4, 0, 2.2, True), (7.4, -9.6, 0, 1.6, True), (-3.6, 8.4, 0, 3.6, True)], .36, "marble"); fallen(14.4, .4, .5, 4, .36, 0, "marble", 2)
    # rows of standing palace lamps along the way; some still dark
    spots = [(-4.4, -34, 1), (-4.4, -29.4, 1), (-4.5, -25, 0), (-4.4, -20.2, 1), (.4, -31, 1), (.4, -26.6, 0), (.5, -21.8, 1), (.5, -17.2, 1), (-4.2, -16.0, 1), (-3.0, -9.2, 1), (-1.6, -5.4, 0), (4.4, -9.0, 1), (5.4, -5.0, 1), (6.0, -.6, 0), (6.6, 3.6, 1), (-.8, 6.4, 1)]
    for i, (x, y, lit) in enumerate(spots): lamp_stand(x, y, 0, 2.5 + .12 * (i % 3), (0 if x < -1.7 else math.pi) if i % 5 else .6, bool(lit), 2 if i % 4 == 2 else 1, lean=.10 if i in (6, 13) else 0)
    b = Build("fallen_lamp")
    for x, y in ((8.6, -3.4), (-5.0, -7.6)):
        with b.at(x, y, .30, x, rx=1.3): palace_lamp(b, 0, 0, .3, 1.0, lit=False)
    b.done()

    # red walls, the ruined gate house by the entry, the west garden
    palace_wall("wall_w", -7.0, -40, -7.0, -12.2, 3.0, breaks=((13.4, 17.0),)); palace_wall("wall_sw", -30, -12.2, -7.0, -12.2, 3.0, breaks=((9.5, 12.8),)); ruin_hall("west_hall", -17.6, -21.0, 9, 6, Q, 0, 3.2, 2.2, lambda x, y, z: y < -20.4 + .7 * math.sin(x * 2) + .4 * math.sin(z * 4), 3, "wood_red", tile="tile", seed=3, broken=((3, 1),)); ground("west_base", [(-21.4, -26.4), (-13.8, -26.4), (-13.8, -15.6), (-21.4, -15.6)], .22, 1, "stone.slab", "basalt_pale.block"); rubble(-16.6, -16.6, 30, 1.7, .2, .7, "tile_pale", "red_faded", 6, .36)
    patch("west_path", wobble([(-10.4, -40), (-8.2, -40), (-8.0, -14), (-20, -13), (-20, -14.8), (-10.6, -15.4)], .3, .6, 3), .0, "stone.flag"); still_water(.03, (.02, .05, .06), .4, 0, wobble(ngon(-11.4, -21.0, 1.7, 20), .25, .5, 4), name="water_pool"); lotus(-11.4, -21, .05, 1.0, 9, 2, 3)
    # east: the pool court, a dragon spout, a side hall with its roof half gone
    b = Build("basin")
    with b.at(12.2, -7.0, 0):
        b.box(-1.0, -1.7, 0, 1.4, 1.7, .5, "marble"); serpent(b, [(1.7, .4, 0), (2.0, .3, .7), (1.8, .1, 1.4), (1.4, 0, 1.75), (1.1, 0, 1.75)], .24, "jade", head=(-1, -.15, -.2), jet=(.05, 0, .5))
    b.done(); still_water(.505, (.05, .15, .18), .38, 0, [(11.4, -8.5), (13.4, -8.5), (13.4, -5.5), (11.4, -5.5)])
    ruin_hall("east_hall", 22.6, 6.2, 8.0, 5.4, Q, .3, 3.3, 2.1, lambda x, y, z: y > 6.6 + .7 * math.sin(x * 2) + .4 * math.sin(z * 4), 3, "wood_red", tile="tile", seed=8, broken=((0, -1), (0, 1))); ground("east_base", [(18.4, 1.6), (26, 1.6), (26, 11), (18.4, 11)], .30, 1, "stone_pale.slab", "basalt_pale.block"); rubble(22.0, 3.4, 30, 1.6, .3, .7, "tile_pale", "red_faded", 9, .36)
    # behind the corridor and out on the water
    palace("north_hall", -3.0, 23.6, 13, 7, 0, .9, 3.4, 5, rise=2.7); palace("north_east", 14.0, 22.4, 9, 6.4, 0, .7, 3.2, 3, rise=2.4, upper=1.0); palace("far_west", -27.0, -4.0, 10, 7, Q, .8, 3.3, 4, rise=2.5, lamps=False)
    for x, y, h, br in ((9.0, -18.0, 3.6, True), (13.6, -16.4, 5.0, False), (18.4, -12.4, 2.6, True), (22.8, -8.6, 5.0, False), (27.0, -5.0, 3.4, True), (6.4, -25.4, 4.6, True)): columns([(x, y, Z0 - .5, h, br)], .42, "marble", "column_wet")
    gallery("sunk_corridor", 17.4, -18.6, .0, 11, 2.6, -.55, 2.8, 1.1, keep=lambda x, y, z: x < 19.4 + .6 * math.sin(y * 3), lamps=1, rail=()); fallen(10.6, -21.6, .6, 4, .42, Z0 - .1, "marble", 5)

    for i, (x, y) in enumerate(((-20.4, 12.0), (-10.0, 16.4), (24.0, 15.4), (-12.6, -14.4), (-23.4, -14.6), (5.6, 17.4))): bare_tree(x, y, 0, 5.4 + .4 * (i % 3), i + 3, blossoms="cloth_pale" if i % 2 else "blossom", dense=6)
    for i, (x, y) in enumerate(((-8.6, 9.2), (-8.4, -11.0), (14.2, -3.0), (7.6, 9.6), (-10.4, -30), (-13.0, -27), (1.4, 16), (-5.8, -14.8), (16.6, 9.8), (19.8, -1.6), (-13.2, -18.0))): shrub(x, y, 0, .42 + .1 * (i % 3), seed=i)
    # countless small lamps: along the corridor, on steps and stumps, round the door, out over the water
    r = random.Random(8); row = [(x + r.uniform(-.2, .2), 10.45 + r.uniform(-.25, .15)) for x in [-17 + .47 * i for i in range(85)] if not (.8 < x < 5.8 or 7.8 < x < 12)]
    near = [(x + r.gauss(0, .7), y + r.gauss(0, .7)) for x, y in ((-5.6, 3.2), (-6.6, 6.8), (-7.6, 4.0), (-4.0, 6.2), (-6.8, -3.0), (13.8, 4.2), (10.6, 6.6), (15.8, 5.6), (5.8, 8.4), (.6, 8.2), (12.6, -9.6), (-3.2, 7.6), (7.0, -9.0)) for _ in range(17)]
    small_lamps(row, .0, seed=1, every=11); small_lamps([p for p in near if inside(court, *p, .3) and min(math.hypot(p[0] - a[0], p[1] - a[1]) for a in ANCHORS.values()) > .9], 0, seed=2, every=13)
    float_lamps([(x, y) for x, y in ((5 + r.uniform(0, 24), -30 + r.uniform(0, 28)) for _ in range(150)) if not inside(court, x, y) and not (11.5 < x < 23.5 and -20.6 < y < -16.6)][:62], Z0, "glow_gold", .20, 4)
    lotus(8.6, -15.0, Z0 + .02, 1.4, 12, 2, 1); lotus(18.8, -8.8, Z0 + .02, 1.4, 12, 2, 2); lotus(25.4, -2.0, Z0 + .02, 1.3, 10, 1, 3)
    clear = lambda x, y: inside(court, x, y, 1.2) and not (x < -3.4 and y > -7.4) and abs(x + 2 - 5.2 * max(0, min(1, (y + 14) / 14)) ** 2) > 2.4; wear([(-9, -11.6), (13, -11), (20, -3), (20, 9.6), (-9, 9.6)], 58, .004, 3, clear, fill="earth", tuft="moss", moss="lichen", chip="stone_pale"); wear([(-6.4, -36), (-2, -36), (-2, -13), (-6.4, -13)], 8, .004, 6, clear, fill="earth", tuft="moss", moss="moss", chip="stone_pale"); wear([(-2, -36), (2.4, -36), (2.4, -13), (-2, -13)], 8, .004, 5, clear, fill="earth", tuft="moss", moss="moss", chip="stone_pale")
    grass(scatter([(-34, -36), (-7.8, -36), (-7.8, -12.8), (-34, -12.8)], 200, 3), 0, .28); vines([(-6.7, -13.6, 2.9, 1.2)], "leaf", 2)
    for o in [o for o in bpy.data.objects if o.type == "LIGHT" and o.name.startswith("lamp")]:  # the standing lamps throw warm islands on a cool floor, the countless flames only glow
        if not 90 < o.data.energy < 96: o.data.energy *= .6; continue
        o.data.energy *= 5.5; o.data.type = "SPOT"; d = bpy.data.lights[o.data.name]; d.spot_size, d.spot_blend = math.radians(104), 1.0
