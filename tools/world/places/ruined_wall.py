"""王城旧墙: a broken gate tower and city wall of a dead southern capital, its forecourt half under still, shallow water."""
from kit import *
from props_dream import *

SIZE, CENTRE, MOODS = (48, 30), (0, 0, 0), ("bleached",)
LIGHTS = {"bleached": (((57, 0, -38), 4.6, (1.0, .87, .66)), ((.56, .66, .82), .62), 0.0)}
ANCHORS = {
    "spawn": (-6.5, -19.5, 60), "guide": (-4.2, -14.4, 200), "fight1": (-4.5, -5.0, 90), "story": (9.0, 1.6, 45), "rest": (-16.9, -5.0, 150),
    "exit": (1.0, 6.2, 90), "chest": (-15.1, 4.4, 300), "spring": (5.9, -11.9, 20),
}
MOVED = {"rest": (-17.56, -4.43, 150), "fight1": (-2.5, 4, 90)}  # on the map, since the painting is done
WALL, Z0 = 9.0, -.20  # wall line and water level


def west(s): return 1.0 if s > -9.5 else (.10 + .9 * max(0, (s + 13.4) / 3.9) if s > -13.4 else .12 + .25 * abs(math.sin(s * 1.7))) if s > -17 else min(1, .35 + (-17 - s) * .22)
def east(s): return 1.0 if s < 10.2 else max(.0, .95 - (s - 10.2) * .135 - .10 * math.sin(s * 1.6))


def build():
    sky_card(bleached=((.20, .30, .38), (.72, .70, .62), 0))
    bed(-.62, "bleach_dark.slab"); still_water(Z0, (.055, .085, .085), .42, .45, ripple=.02)
    # forecourt: the paving that is still dry, its broken edge stepping down into the water
    court = wobble([(-30, 16), (-36, 0), (-40, -14), (-40, -36), (-12.5, -36), (-2, -36), (-1.6, -22), (-.2, -17.0), (2.6, -15.0), (8.6, -15.4), (10.9, -12.0), (8.6, -8.4), (3.6, -7.0), (.8, -4.6), (2.6, .2), (8.6, -1.2), (12.4, 1.6), (12.0, 7.0), (24, 7.4), (24, 14), (30, 30), (-4, 40)], .5, .8, 3)
    ground("court", court, 0, 1.4, "bleach.slab", "bleach_dark.block")
    slabs([S(9.6 + .7 * math.sin(i * 2.3), -3 - .62 * i) for i in range(5)] + [(3.4, -4.6), (4.4, -5.6), (3.6, -1.4), (13.6, 3.2), (14.6, 1.8), (9.8, -2.4), (11.2, -9.2), (9.2, -16.0), (.6, -20.4), (1.4, -23)], -.22, 1.0, seed=2)
    # processional way: a strip of great pale slabs between kerbs, broken up and drifted over with sand
    way = [(-7.4, -36), (-7.0, -25), (-5.6, -16), (-3.6, -8), (-.6, 0), (1.0, 6.6)]
    patch("drift", wobble([(x - 2.1, y) for x, y in way] + [(x + 2.1, y) for x, y in way[::-1]], .5, .8, 5), .010, "sand")
    b, k = Build("way"), random.Random(4)
    for i, (x, y) in enumerate(along(way, .82)):
        a = math.atan2(8, 2.2)
        with b.at(x, y, 0, a - Q):
            for q in range(3):
                if k.random() < .8:
                    with b.at(-.96 + .96 * q + k.uniform(-.03, .03), k.uniform(-.03, .03), k.uniform(-.01, .02), k.uniform(-.04, .04)): b.prism([(-.46, -.39), (.46 - k.random() * .15, -.39), (.46, .39 - k.random() * .2), (-.46 + k.random() * .15, .39)], -.05, .045, "marble" if k.random() < .4 else "bleach")
            for q in (-1, 1):
                if k.random() < .75: b.box(q * 1.62 - .10, -.40, -.05, q * 1.62 + .10, .40, .12, "bleach_dark")
    b.done(walk=True, block=False)
    for i, poly in enumerate(([(-34, -14), (-15, -13.4), (-14.2, -36), (-34, -36)], [(-31, 10), (-34, -2), (-24, -5), (-20.5, 2), (-22, 9)], [(-15, 0), (-10.5, 1.5), (-10.8, 6), (-15.8, 6.4)], [(-40, 12), (4, 12), (4, 44), (-40, 44)], [(4, 12), (32, 12), (32, 30), (4, 40)])):
        field = wobble(poly, .6, .5, i + 11); patch("dry_grass", field, .016 + .003 * i, "drygrass"); fringe(field, i)

    # wall, gate and what is left of the gate tower
    city_wall("wall_w", -40, -3.2, WALL, 6.2, 2.6, west, seed=3, scars=7, blank=((-8.7, -4.3, .7, 3.1),)); city_wall("wall_e", 5.2, 17.4, WALL, 6.2, 2.6, east, seed=5, scars=3, blank=((5.8, 12.3, .5, 2.9),))
    arch_gate("gate", 1.0, WALL - .2, 8.6, 4.4, 7.0)
    up = lambda x, y, z: x < 2.6 + .7 * math.sin(y * 2.3) + .5 * math.sin(z * 5) or (y > WALL + .6 and x < 3.8)
    ruin_hall("gate_tower", 1.0, WALL + .1, 6.6, 3.2, 0, 7.0, 2.6, 1.7, up, 4, seed=4, broken=((4, -1),), gable=.9)
    railing_z = 7.0; balustrade([(-3.1, WALL - 2.2), (5.1, WALL - 2.2)], railing_z, .7, "bleach", 1.35, broken=(1, 4), name="parapet")
    rubble(-12.6, WALL - 2.4, 60, 3.0, 0, 1.7, seed=1, stretch=(1.2, .8)); rubble(-15.2, WALL + .2, 40, 2.4, 0, 1.6, seed=2); rubble(17.4, WALL - 2.2, 60, 3.0, -.4, 1.7, seed=3, stretch=(1.4, .8)); rubble(22.4, WALL - 2.6, 40, 2.4, -.5, 1.2, seed=4)
    rubble(5.9, 5.2, 14, .9, 0, .5, seed=6, size=.32); rubble(-3.7, 5.6, 16, 1.0, 0, .5, seed=7, size=.34)

    # avenue of columns, most of them down
    columns([(-7.6, -10.4, 0, 4.6, False), (-7.9, -1.2, 0, 3.1, True), (-7.7, 3.2, 0, 4.6, False), (-.2, -11.6, 0, 1.5, True), (3.8, .9, 0, 4.4, True), (8.2, -10.9, -.05, 3.6, True), (5.2, -8.2, -.05, 1.1, True)], .40)
    columns([(14.6, -5.0, -.6, 3.4, True), (17.6, -1.2, -.6, 4.4, False), (13.0, -16.4, -.6, 2.4, True), (25.6, 3.0, -.6, 1.4, True)], .46, "bleach", "column_wet")
    fallen(-11.6, -5.6, .35, 4, .40, seed=1); fallen(12.6, -9.8, 1.05, 4, .46, -.6, seed=2); fallen(-1.6, -24.6, .5, 3, .40, -.1, seed=3); fallen(18.6, 3.2, -.4, 3, .46, -.6, seed=5)
    b = Build("lintel")  # beam of the avenue that came down across two stumps
    with b.at(15.6, -3.2, -.35, .75, rx=.10, ry=-.06):
        b.box(-2.6, -.38, 0, 2.6, .38, .62, "bleach"); b.box(-2.7, -.46, .62, 2.7, .46, .78, "bleach_dark")
        with b.at(0, -.38, 0, rx=Q): waves(b, -2.4, 2.4, .20, 1, "bleach_dark", .3, .045)
    b.done()
    drowned(22.4, -5.6); city_wall("sunk_wall", 20.4, 34, WALL, 1.5, 2.6, lambda s: .2 + .7 * abs(math.sin(s * .9)), False, seed=21, scars=0, z=-.62); city_wall("sunk_kerb", 5.6, 11.6, -25.2, .75, .8, lambda s: .4 + .6 * abs(math.sin(s * 1.3)), False, .5, seed=22, scars=0, z=-.62, ox=-3.0, oy=-1)

    # story: a stone worn blank before the wall of blank memorial stones, standing over a pool that keeps the old roads
    tablet(10.4, 3.8, 0, 3.0, 0, 1.5); small_lamps([(9.3, 3.2), (9.7, 3.0), (11.5, 3.1), (11.8, 3.5), (8.6, 5.9), (7.6, 5.8)], every=2); rubble(12.6, 5.0, 14, .8, 0, .4, seed=8, size=.3)
    # rest: corner of a guard house against the inner wall
    city_wall("guard_n", -21.8, -15.6, 0, 2.8, .7, lambda s: .95 if s < -19.6 else .5 - .05 * (s + 19) + .1 * math.sin(s * 5), False, seed=8, scars=1, batter=.0); city_wall("guard_w", -4.6, 1.0, 0, 2.8, .7, lambda s: .4 + .09 * (s + 4.6), False, Q, -21.8, -.6, seed=9, scars=0, batter=0)
    campfire(-19.0, -3.2); jars(-20.7, -1.6, 2, 1, stack=False); cargo(-17.4, -1.6, n=2)
    # chest: behind the fallen stretch of wall
    columns([(-17.04, 5.0, 0, 1.2, True)], .4); shrub(-16.6, 5.8, seed=3, leaf="drygrass"); rubble(-11.2, 4.2, 12, .8, 0, .45, seed=11, size=.3)
    # spring: lotus basin fed by a broken stone serpent
    b = Build("basin")
    with b.at(8.0, -12.6, -.02):
        lotus_basin(b, 1.25, .56, "bleach", "bleach_dark")
        serpent(b, [(1.3, 1.6, 0), (1.7, 1.2, .5), (1.6, .7, 1.1), (1.2, .55, 1.6), (.8, .45, 1.75)], .24, "bleach", "bleach_dark", (-1, -.6, -.15), jet=(-.18, -.1, .45))
    b.done(); still_water(.44, (.12, .20, .20), .4, .2, ngon(8.0, -12.6, 1.08, 24))

    # inner city behind the wall: hall footprints, a leaning gate post, the white pagoda with its lost top
    ruin_hall("far_hall", -16, 22, 10, 6, 0, .3, 3.4, 2.4, lambda x, y, z: x < -16.5 + math.sin(y * 1.9) * .8 + math.sin(z * 4) * .4, 4, seed=6, broken=((4, -1), (3, -1))); ground("far_base", [(-22.5, 18), (-9.5, 18), (-9.5, 26), (-22.5, 26)], .3, 1, "bleach.slab", "bleach_dark.block")
    pagoda(2.4, 22.6); rubble(8.6, 21, 40, 2.4, 0, 1.4, seed=12); city_wall("inner_wall", 8.6, 30, 17.2, 2.6, .9, lambda s: .55 + .4 * math.sin(s * .8 + 2) ** 2, False, seed=12, scars=1, batter=.02); columns([(12, 14.2, 0, 2.2, True), (15.6, 14.4, 0, 3.6, True), (19.6, 13.6, 0, 1.0, True), (-7.6, 15.6, 0, 2.6, True)], .4)
    # west: remains of a watch post; south: old road between low walls
    city_wall("low_wall", -30, -13.4, -14.2, 2.0, .9, lambda s: .4 + .55 * abs(math.sin(s * .55 + .6)), False, seed=14, scars=2, batter=.02); city_wall("low_wall_s", -31, -17, 0, 2.0, .9, lambda s: .3 + .6 * abs(math.sin(s * .5)), False, Q, -12.6, 0, seed=15, scars=0, batter=.02)
    rubble(-25.6, -8.8, 40, 2.4, 0, 1.3, seed=16); columns([(-22.6, -12, 0, 2.2, True), (-27.2, -10.8, 0, 3.4, True), (-29, -4.8, 0, 1.4, True), (-19.2, -21.0, 0, 2.8, True), (-24.4, -20, 0, 1.2, True)], .4); fallen(-22.0, -17.6, .6, 4, .4, seed=8); tablet(-10.8, -16.6, 0, 2.2, .5, .95, lean=.10)
    ruin_hall("west_hall", -30.0, 4.0, 8, 6, Q, 0, 3.0, 2.2, lambda x, y, z: y > 4.4 + math.sin(x * 2) * .7 + .4 * math.sin(z * 5), 3, seed=8, broken=((0, -1), (1, -1)))

    for i, (x, y, h) in enumerate(((-11.4, -10.0, 4.6), (-24.0, 1.4, 5.4), (-13.4, 13.4, 5.6), (10.4, 13.0, 5.0), (-16.4, -26.6, 5.2), (-30, -15.6, 5.0), (-26.5, 13, 5.5))): bare_tree(x, y, 0, h, i, blossoms="drygrass" if i % 2 else None, dense=4)
    vines([(-7.4, WALL - 1.62, 5.6, 2.8), (-6.8, WALL - 1.62, 5.9, 1.6), (6.0, WALL - 1.62, 5.8, 1.8), (8.9, WALL - 1.62, 6.0, 1.1), (-22, WALL - 1.6, 4.6, 2.4), (4.7, WALL - 2.5, 6.6, 2.6), (-2.6, WALL - 2.5, 6.6, 1.9)], "moss", 3, "drygrass")
    reeds([(3.4 + .5 * math.sin(i * 2.1), -21.5 - i * .5) for i in range(12)] + [S(17 + .5 * i, -16.5 + 1.2 * math.sin(i * 1.7)) for i in range(14)] + [(23.6 + .4 * math.sin(i * 3), 5.4 - .45 * i) for i in range(6)], -.5, 1.5, seed=3); lotus(9.4, -20.2, Z0, 1.8, 16, 3, 1); lotus(16.6, -14.6, Z0, 1.6, 12, 2, 2); lotus(6.4, -3.6, Z0, .9, 7, 1, 3)
    for i, (x, y) in enumerate(((-9.6, -8.6), (-9.2, 5.8), (-12.8, -12.2), (-17.8, -10.4), (.8, -14.6), (-14.4, -22), (-20.6, 4.4), (12.8, 12.2), (-6.4, 13.6), (-27, -1), (6.8, 6.6))): shrub(x, y, r_=.42 + .1 * (i % 3), leaf="drygrass" if i % 2 else "moss", seed=i)
    clear = lambda x, y: not (abs(x + 4.6 - (y + 12) * .33) < 2.4 or y > WALL - 2 or (x > 7 and y > 3))
    dryland = lambda x, y: clear(x, y) and inside(court, x, y, 1.4) and math.hypot(x + 18.6, y + 3.4) > 3.2
    wear([(-21, -13.5), (10, -14.5), (13, 1), (13, 7), (-21, 7)], 84, .004, 3, dryland); wear([(-13, -30), (-1, -28), (-1, -13), (-13, -13)], 20, .008, 5, dryland); wear([(-20, 11.5), (24, 11.5), (24, 17), (-20, 17)], 30, .0265, 7)
    dry = lambda x, y: abs(y - WALL) > 2.4 and math.hypot(x + 15.1, y - 4.4) > 1.2 and not (abs(x - 2.4) < 3.6 and abs(y - 22.6) < 3.6) and not (-22.8 < x < -9.2 and 17.7 < y < 26.3)
    meadow([(-34, -14), (-15.4, -14), (-15, -34), (-34, -30)], 1100, 0, .36, 3); meadow([(-34, 12), (22, 12), (28, 24), (-4, 36), (-24, 34)], 3000, 0, .38, 4, keep=dry); meadow([(-31, 9), (-33, -3), (-24, -4.6), (-21, 2), (-22, 8.4)], 1000, 0, .36, 6, keep=dry); meadow([(-15, .6), (-10.9, 2), (-11, 5.8), (-15.4, 6.2)], 150, 0, .26, 7, keep=dry)
    footing(-30.0, 4.0, 8, 6, Q, .012, 3, 3); footing(15.8, 14.0, 10.5, 3.6, 0, .012, 5, 5); footing(-24.6, -24.0, 9, 5, .1, .012, 7, 4)
    grass([(x, y) for x, y in scatter([(-13, -13), (1, -13), (1, 6), (-13, 6)], 70, 5) if x < -8.6 or y < -10], 0, .16, "drygrass")


def pagoda(x, y):
    """White brick pagoda in the Dali manner: slender, square, many close corbelled eaves; plaster has dropped off the brick, the crown is gone."""
    b = Build("pagoda"); r = random.Random(4)
    with b.at(x, y, 0):
        b.box(-3.2, -3.2, 0, 3.2, 3.2, .88, "bleach_dark.block"); b.box(-3.3, -3.3, .82, 3.3, 3.3, .92, "bleach.slab")
        for i in range(4): b.box(-1.15, -3.3 - .34 * (4 - i), 0, 1.15, -3.3 - .34 * (3 - i), .23 * (i + 1), "bleach")
        for q in (-1, 1): b.box(q * 1.31 - .15, -4.7, 0, q * 1.31 + .15, -3.31, .5, "bleach_dark")
        b.box(-2.42, -2.42, .9, 2.42, 2.42, 1.22, "bleach_dark.block"); b.box(-2.28, -2.28, 1.22, 2.28, 2.28, 1.40, "bleach"); b.box(-2.0, -2.0, .9, 2.0, 2.0, 5.2, "marble"); b.box(-2.07, -2.07, 4.62, 2.07, 2.07, 4.78, "bleach")
        for side in (0, 1):  # the two faces in sight: a door, a niche with a lamp, brick laid bare
            with b.at(rz=side * Q):
                arch(b, 0, 1.40, 1.05 if side == 0 else .8, 2.35 if side == 0 else 1.7, -2.0); side == 0 and b.box(-.62, -2.16, 4.02, .62, -2.0, 4.42, "basalt_pale")
                for cx, cz, s in (((1.45, 2.3, .55), (-1.5, 4.1, .42)) if side == 0 else ((-1.35, 3.6, .60), (1.4, 1.9, .5), (.9, 4.2, .3))):
                    bare_brick(b, cx, cz, s, -2.0, 1.96, 1.42, 4.6, int(cx * 9))
        brick_storeys(b, 5.2, 2.0, 9, r)
    b.done(); grass([(x + q, y - 2.3 - .05 * k) for k, q in enumerate((-1.6, -.4, 1.2, 1.7))], 5.56, .34, "drygrass")


def drowned(x, y):
    """Only the roof of a sunken pavilion still stands out of the water."""
    b = Build("drowned_roof")
    with b.at(x, y, -1.35, .32, rx=.07, ry=-.05):
        n = len(b.f); roof(b, 7.6, 5.6, .2, 2.5, gable=1.1, lift=.5, tile="tile_pale"); bite(b, n, lambda px, py, pz: px < x + 3.7 and not (px > x + 1.9 and py > y + 2.8) and not (px > x + 1.0 + .5 * math.sin(py * 2.1) and py < y + .6 + .4 * math.sin(px * 3)))
        for i in range(4): b.beam((1.0 + i * .75, -2.6, .2), (1.0 + i * .75, 0, 2.5), .13, .13, "red_faded")
        b.tube([(-3, 0, 2.4), (3.4, 0, 2.4)], .10, "red_faded", 7)
    b.done()
