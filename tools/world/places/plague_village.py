"""白河村外 / 白河旧井: a mud-walled village in the plague rain; medicine road, gate, old well, sick house, ancestral hall."""
from props_river import *

SIZE, CENTRE, MOODS = (48, 30), (0, 0, 0), ("rain", "well")
LIGHTS = {"rain": (((42, 0, -28), 1.5, (.84, .95, .92)), ((.50, .59, .58), .85), .6), "well": (((66, 0, 58), 3.2, (1.0, .72, .46)), ((.40, .50, .62), .9), .55)}
ANCHORS = {
    "spawn": (3.4, -20.6, 90), "guide": (-1.4, -1.9, 270), "story": (6.0, 3.6, 90), "fight1": (3.2, -2.8, 0), "fight2": (-5.6, -17.4, 0), "elite": (15.4, -1.6, 180), "rest": (-1.2, 5.4, 90),
    "puzzle1": (-4.6, -3.55, 135), "puzzle2": (8.4, -15.4, 135), "puzzle3": (-8.5, 5.7, 135), "chest": (17.0, 6.0, 180), "spring": (-15.4, -8.8, 135), "exit": (12.8, 18.4, 45),
}
MOVED = {"spring": (-15.15, -8.3, 135)}  # on the map, since the painting is done
WATER = -1.0
PALETTE.update({"straw": ((.255, .195, .105), .95), "grass": ((.084, .108, .044), .95), "moss": ((.092, .115, .048), .95), "earth": ((.135, .098, .062), .9), "bamboo": ((.140, .122, .058), .6)})  # sodden, sickly country, last year's poles


def build():
    river((.030, .055, .050), (.110, .120, .085), 1.2, .10, .10)
    water(WATER); rock_skin("boulder", (.150, .150, .138), WATER)
    bank("village", "silt", "grass", -.42, .22, "earth", .57); polished("puddle", .75, .04, base=(.44, .49, .52)); polished("mud_wet", coat=1.0)
    creek = distance([S(p[0], p[1]) for p in smooth([(-3.6, -40, 0), (-2.4, -25.8, 0), (2.4, -22.6, 0), (7.6, -20.8, 0), (12.0, -17.4, 0), (17.0, -15.8, 0), (21.2, -12.6, 0), (30, -10.0, 0), (30, -14.6, 0), (22.4, -16.8, 0), (17.8, -20.0, 0), (12.8, -21.6, 0), (9.0, -25, 0), (5.4, -40, 0)], 1.2, True)])
    memo = {}

    def h(x, y):
        k = (round(x, 3), round(y, 3))
        if k not in memo:
            d = creek(x, y) + .5 * noise.noise(Vector((x * .7, y * .7, 2))) - 3.4 * max(0, 1 - math.hypot(x - 19.7, y + 6.6) / 3.0); t = max(0, min(1, (d + 1.1) / 1.9)); memo[k] = .10 * noise.noise(Vector((x * .32, y * .32, 1))) + .05 * noise.noise(Vector((x * 1.1, y * 1.1, 5))) - 2.2 * t * t * (3 - 2 * t)
        return memo[k]
    walkable = lambda x, y: h(x, y) > WATER + .1
    field("land", (-27, -29, 27, 29), h, "village"); g = lambda x, y: (x, y, h(x, y))

    # the medicine road, in through the gate, past the well to the hall and out east
    roads = (([(2.6, -36), (3.2, -20), (4.0, -12), (3.6, -5), (1.4, 1.0), (-3.4, 4.4), (-7, 6.6)], 2.6), ([(2.6, -2), (7, 1.6), (11.0, 8), (12.8, 18), (18, 28)], 2.0), ([(2.2, -5.4), (-2.6, -4.6), (-7.6, -4.6), (-14.6, -7.6)], 1.7), ([(4.6, -2), (10, -2.2), (15.4, -1.4), (18.6, -4.0), (20.4, -6.0)], 1.8), ([(3.4, -17), (-2, -17.2), (-9, -17.6), (-22, -13.4)], 1.5))
    for i, (line, wide) in enumerate(roads): trail(line, wide + .8, h, "damp", .014, i + 11, "road_edge"); trail(line, wide, h, "mud_wet", .030, i + 1)  # wet and pale in the middle, dark where the water runs off
    ruts([(2.6, -36), (3.2, -20), (4.0, -12), (3.6, -5), (2.6, -1.6), (4.4, .6), (7.6, 2.4), (11.0, 8), (12.8, 18), (18, 28)], h, seed=1); ruts([(4.4, -3.4), (10, -2.2), (15.4, -1.4), (18.6, -4.0), (20.4, -6.0)], h, .95, 5); r = random.Random(12)
    papers([(x + r.gauss(0, s), y + r.gauss(0, s)) for x, y, s, n in ((4.2, -11.0, 1.6, 9), (4.0, -14.6, 1.5, 7), (17.0, .6, 1.7, 8), (-6.2, -1.6, 1.3, 6), (3.0, -4.0, 2.4, 6), (-7.0, 5.6, 1.8, 6), (*S(17.0, -22.6), 1.5, 8)) for _ in range(n)], h, 1)
    mud_wall([(2.0 - 1.6, -12), (-6, -12.2), (-14, -11.8), (-21, -12.4), (-34, -11.6)], 2.2, seed=1, gaps=(4, 15)); mud_wall([(7.7, -12), (11.6, -12.0), (13.4, -10.2), (13.6, -7.6)], 2.1, seed=2, gaps=(5, 6, 7)); gatehouse(4.0, -12, 0, 0)
    mud_wall([(-13.8, 9.4), (-13.8, 4.2), (-13.0, 3.6)], 1.7, seed=3); mud_wall([(.6, 9.4), (.8, 7.8)], 1.7, seed=4); mud_wall([(10.8, 12.6), (4.4, 13.2)], 1.6, seed=5, cap=.3)

    # ancestral hall: the sick lie under its eaves, medicine boils in the yard
    hall("hall", -6.6, 13.2, 11.4, 6.4, 0, .55, 3.3, 5, 2.7, 1.5, frame="wood", open_bay=2); medicine_stove(-1.4, 7.4, h(-1.4, 7.4), 0, 3); b = Build("sick_mats")
    for i, (x, y, a) in enumerate(((-11.0, 9.3, 0), (-9.0, 9.3, .05), (-3.9, 9.3, -.05), (-1.8, 9.35, 0))): sick_mat(b, x, y, .56, a, ("linen", "cloth_blue", "linen", "cloth_pale")[i])
    for i, (x, y, a) in enumerate(((-4.6, 5.9, .2), (-9.6, 4.0, -.15), (-11.8, 2.6, .3))): sick_mat(b, x, y, h(x, y), a, ("cloth_pale", "linen", "cloth_blue")[i])
    b.done(); bell_stand(-9.4, 6.6, h(-9.4, 6.6)); b = Build("cloth_strips"); strips(b, (-13.6, 5.0, 1.9), (-11.3, 5.2, 2.1), .2, 6); b.tube([(-11.3, 5.2, -.2), (-11.3, 5.2, 2.2)], .06, "wood", 6); b.done(); firewood(-12.6, 7.2, h(-12.6, 7.2), .1); stone_lantern(-4.4, 7.3, h(-4.4, 7.3)); jars(-.4, 8.8, 2, 1, .02, False)
    # sick house, its lamp lit again
    hut("sick_house", 6.4, 8.0, 6.6, 4.6, 0, 2.5, 1.7, 0, True, "mudwall", .6); b = Build("sick_lamp"); b.beam((8.4, 5.5, 2.25), (8.4, 4.7, 2.25), .06, .07, "wood"); lantern(b, 8.4, 4.75, 1.95, .24, .28); sick_mat(b, 4.2, 5.0, h(4.2, 5), .05); basket(b, 9.4, 5.0, h(9.4, 5), .3, .42, "leaf_pale"); jar(b, 10.0, 5.6, h(10, 5.6), .28, .6); strips(b, (3.2, 5.3, 2.05), (5.8, 5.3, 2.05), .15, 7, .4, 3); b.done()
    # old well with its bell
    old_well(-8.4, -3.2, h(-8.4, -3.2)); bell_stand(-5.6, -2.35, h(-5.6, -2.35)); x, y = -7.6, -1.0; b = Build("offerings"); b.box(x - .5, y - .3, 0, x + .5, y + .3, .34, "stone.block"); b.tube([(x, y, .34), (x + .03, y, .72)], .015, "cloth_red", 4); b.done()
    bell_stand(7.4, -14.2, h(7.4, -14.2))

    # cottages
    for i, (x, y, w, d, a, lit) in enumerate(((-18.6, 1.4, 5.6, 4.2, .28, False), (-25.6, -4.4, 5.6, 4.4, -.1, True), (-19.8, 11.2, 5.4, 4.2, -.22, False), (-28.4, 5.0, 5.4, 4.2, .1, False), (5.4, 18.4, 5.2, 4.2, .3, True), (-6.6, 23.6, 6.6, 4.6, -.12, False), (17.8, 9.8, 5.2, 4.2, Q - .25, False), (-17.4, 20.0, 5.8, 4.4, -.08, False), (4.4, 28.0, 6, 4.4, 0, False), (12.0, 24.6, 5.4, 4.2, .1, False), (-35.0, -1.4, 5.6, 4.4, .12, False), (-4.6, 33.2, 5.4, 4.2, -.1, False))): hut(f"cottage_{i}", x, y, w, d, a, 2.2, 1.5, h(x, y) - .05, lit, "mudwall")
    # outside: drowned medicine fields, the stuck cart, the burning place
    for i, (x0, y0, x1, y1) in enumerate(((-12.6, -23.6, -9.4, -19.4), (-8.6, -24.6, -5.2, -20.0), (-17.4, -21.4, -14.0, -16.4), (-4.4, -26.6, -1.0, -21.6))): crops(x0, y0, x1, y1, h((x0 + x1) / 2, (y0 + y1) / 2) + .06, 5, ("moss", "straw", "leaf_pale", "straw")[i], i)
    for i, (x0, y0, x1, y1) in enumerate(((-12.6, -23.6, -9.4, -19.4), (-8.6, -24.6, -5.2, -20.0), (-17.4, -21.4, -14.0, -16.4), (-4.4, -26.6, -1.0, -21.6), (-3.0, -8.7, -.2, -6.2), (14.2, -8.6, 17.0, -5.0))): trail([(x0 - .2, y0 - .2), (x1 + .2, y0 - .2), (x1 + .2, y1 + .2), (x0 - .2, y1 + .2), (x0 - .2, y0 + .4)], .95, h, "damp", .016, i + 21, "ditch")
    cart(1.0, -15.0, h(1, -15), .5); cargo(-.8, -13.7, 0, 3); baskets(6.2, -18.4, h(6.2, -18.4), 4); scarecrow(-8.9, -19.2, 0, .5); fence([(-19.4, -15.0), (-13.4, -15.6), (-13.0, -18.6)], -.02, seed=4); haystack(-22.4, -14.8, 0, 1.0); drying_rack(-11.0, -9.6, 0, .1); drying_rack(-3.0, -9.8, 0, -.1, 2)
    crops(-3.0, -9.0 + .3, -.2, -6.2, .05, 4, "moss", 9); fence([(-3.6, -5.8), (-3.6, -9.2)], 0, .8, 6); crops(14.2, -8.6, 17.0, -5.0, .05, 5, "straw", 10); fence([(13.8, -4.3), (16.6, -4.3)], 0, .85, 7); haystack(-.6, 27.6, 0, .95); firewood(1.0, 25.6, 0, .5); haystack(-30.6, 1.6, 0, 1.0)
    b = Build("pyre"); x, y = 17.6, 1.8; [b.tube([(x + math.cos(k) * .9, y + math.sin(k) * .9, .05 + .1 * (k % 3)), (x - math.cos(k) * .8, y - math.sin(k) * .8, .25 + .12 * (k % 3))], .09, "void" if k % 2 else "bark", 6) for k in range(8)]; b.done(); blot("char", [(x, y, 2.0, 1.6, .3)], h, "char", .010, .8, .05, seed=1); blot("ash", [(x + .2, y - .1, 1.1, .85, .3)], h, "ash", .018, 1.0, -.05, seed=2); firewood(14.7, 3.3, h(14.7, 3.3), -.35, 1.5, 5); table(10.6, .8, 0, .2, 1); clothesline(-16.0, -3.0, -12.6, -2.4, 0, cloths=("linen", "linen", "cloth_pale")); cart(-13.0, .4, 0, 2.4); jars(-20.2, -1.6, 2, 2)
    for i, (gx, gy, a) in enumerate(((5.3, -26.2, 2.2), (7.4, -24.4, 2.5), (8.0, -27.6, 2.3), (-.4, -29.0, 2.0), (23.6, -13.2, 2.4), (25.6, -11.2, 2.6), (*S(15.2, -23.0), 2.3), (*S(17.3, -23.6), 2.5), (*S(21.4, -21.6), 2.2))): grave(gx, gy, h(gx, gy), a, 1, i)
    x, y = -16.6, -7.4; spring_pool(x, y, h(x, y)); plank_bridge(24.2, -3.8, .55, 8.9, 1.7, .19); wayside_shrine(1.2, -18.2, 0, .3); lantern_post(6.6, -9.8); lantern_post(12.4, 12.0); lantern_post(-3.8, -2.0)
    for i, (x, y, r) in enumerate(((3.0, .2, 1.4), (-2.4, -14.8, 1.5), (9.6, -5.4, 1.6), (-10.4, .6, 1.2), (13.0, 5.0, 1.2), (5.4, -17.0, 1.1), (-17.0, -14.2, 1.4), (2.0, 15.6, 1.4), (.6, -22.4, 1.5))): puddle(x, y, lambda a, b: h(a, b) + .022, r, i)

    for i, (x, y, k, lean) in enumerate(((-3.4, 1.4, 5.2, .7), (12.2, -8.8, 5.0, -.6), (-15.6, 6.4, 5.4, .5), (10.4, 14.6, 5.0, .6), (-23.0, 1.6, 5.6, .5), (-12.4, 18.8, 5.6, .4), (21.0, 3.6, 5.4, .4), (9.4, -25.8, 4.4, .6), (31.2, -3.6, 4.6, -.5))): bare_tree(x, y, h(x, y), k, i, lean, rags=5)
    for i, (x, y) in enumerate(((-22.4, 7.4), (-10.8, 20.0), (.6, 22.6), (17.8, 17.4), (-29, .4), (-20.6, -7.6), (8.6, 22.0))): tree(x, y, 0, 5.4 + .3 * (i % 3), 1.8, "moss", i)
    pine(2.0, 11.6, 0, 5.4, 1.0, 5, 11); pine(-14.6, 13.6, 0, 5.6, 1.0, 7, 11)
    for i, (x, y) in enumerate(((-14.8, 8.4), (2.6, 9.8), (-16.4, -10.6), (9.2, -10.8), (-6.8, -10.8), (-11.6, -13.2), (10.4, -13.2), (-21.4, -10.4), (14.6, 11.4), (-14.4, -1.2), (19.6, -10.0), (11.8, 6.6), (-10.6, -26))): shrub(x, y, h(x, y) - .05, .4 + .1 * (i % 3), "moss" if i % 3 == 0 else "leaf", i)
    reedbed(shore(h, (-6, -27, 24, -9), 1500, -1.5, -.62, 5, in_view(ANCHORS.values()), .02), h, 1.7, 5, dry=.7); r = random.Random(4)
    clear = lambda x, y: walkable(x, y) and h(x, y) > -.5
    tufts(shore(h, (-25, -25, 25, 25), 3400, -.5, .5, 11, clear, .02), h, .30, "moss", 1); tufts(shore(h, (-25, -25, 25, 25), 1500, -.5, .5, 13, clear, .14), h, .44, "straw", 2, 7)
    crag([(*S(u, w), -1.5, q * 1.6, q * .7 + .75) for u, w, q in ((-1.6, -23.8, .7), (6.4, -20.4, .5), (11.6, -16.4, .6), (18.6, -15.0, .5), (16.2, -21.8, .8), (9.6, -23.6, .6), (22.2, -11.4, .7))], "creek_rock", "boulder", "moss", seed=8); small = shore(h, (-24, -24, 24, 24), 90, -.4, .5, 17, lambda x, y: all(math.dist((x, y), a[:2]) > 1.5 for a in ANCHORS.values())); crag([(x, y, h(x, y) - .1, q, q * .8) for (x, y), q in zip(small, (r.uniform(.1, .24) for _ in small))], "pebbles", "boulder", seed=20)
    # warm light on the wet ground: the hall's open door, the sick house, the gate, the lamps
    for x, y, z, watts in ((-6.6, 8.5, 1.5, 170), (8.4, 4.1, 1.6, 110), (4.0, -13.9, 1.9, 120), (5.9, -10.2, 1.9, 60), (7.0, -9.9, 1.8, 30), (12.8, 11.9, 1.8, 46), (-3.4, -2.1, 1.8, 46), (-4.4, 6.9, 1.2, 24)): glow(x, y, h(x, y) + z, (1.0, .58, .24), watts, .25)
    haze(14.5, 26, 3.4, .62)
    ANCHORS["well"] = (-8.0, -5.4, 90)  # the old village head sits before the well (stage 19); named after building, because the planting keeps the view to every anchor open
