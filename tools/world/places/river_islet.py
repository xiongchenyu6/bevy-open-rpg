"""苏州江心: a rock in the storming river; stone and plank causeways, wrecks, a watch hut, and the mouth of the dragon's lair."""
from props_river import *

SIZE, CENTRE, MOODS = (48, 30), (0, 0, 0), ("tide",)
LIGHTS = {"tide": (((50, 0, -38), 2.0, (.74, .92, .94)), ((.34, .50, .54), .95), .35)}
P = {
    "spawn": (-20.6, -7.2, 0), "guide": (-13.0, -1.6, 200), "fight1": (-.6, -2.6, 0), "rest": (-7.2, 3.8, 90), "event": (6.6, .4, 90), "spring": (1.2, 6.8, 90), "chest": (-6.6, -18.2, 45), "exit": (17.2, 6.6, 60),
}
ANCHORS = {k: (*[round(c, 2) for c in S(u, w)], a) for k, (u, w, a) in P.items()}
MOVED = {"guide": (-8.56, -10.82, 200), "fight1": (-2.2, 8.3, 0)}  # on the map, since the painting is done
WATER = -.75


def build():
    river((.018, .062, .068), (.075, .150, .135), 1.1, .12, .30, .75, .6, foam=1.0, caps=.55)
    water(WATER)
    rock_skin("rock_wet", None, WATER); bank("rockland", "rock_wet", "stone_dark", WATER, .35, "silt", .50, True); bank("sandland", "silt", "sand", WATER, .3, "silt", .52)
    pools = [S(-9.4, -4.6), S(4.4, -6.6), S(-3.6, -8.0)]
    dips = lambda x, y: -sum(.60 * math.exp(-(math.dist((x, y), p) / (.95 + .2 * i) * (1 + .5 * noise.noise(Vector((x * .9, y * .9, 2))))) ** 3) for i, p in enumerate(pools)) + beds(x, y) + .05 * ((y - x) * R2 + 2) * .5
    shape = smooth(Ss([(-15.4, -3.4), (-12.4, -7.6), (-6, -10.4), (.4, -11.6), (6.4, -9.8), (10.4, -5.6), (11.2, 0), (9.4, 5.4), (6.4, 9.6), (1, 12.4), (-6, 12.8), (-12, 9.6), (-15.6, 3.4)]), .8, True)
    isle = island("isle", shape, "rockland", .05, -2.4, 1.35, .06, .2, dips, level=WATER + .05)
    rock_s = island("chest_rock", smooth(Ss([(-9.6, -18.6), (-7.6, -15.8), (-4.4, -16.4), (-3.6, -19.0), (-6.4, -21.0)]), .6, True), "rockland", -.05, -2.4, 1.6, .06, .2, lambda x, y: beds(x, y, seed=8.0), level=WATER + .05)
    lair = island("lair_shelf", smooth(Ss([(12.6, 5.6), (13.4, 9.4), (17, 11), (21.6, 9.6), (22.4, 6.4), (18.6, 4.2), (14.6, 4.0)]), .7, True), "rockland", .05, -2.4, 1.7, .06, .2, lambda x, y: beds(x, y, seed=4.0), level=WATER + .05)
    g = lambda h, u, w: (*S(u, w), h(*S(u, w)))
    for i, p in enumerate(pools): tide_pool(*p, isle, 1.5 + .25 * i)

    # the crag behind, with the watch hut on its shoulder
    back = [(-14.6, 8.4, 2.0, 3.0), (-12.2, 10.6, 2.3, 4.2), (-9.4, 13.2, 2.8, 5.4), (-5.6, 14.6, 3.0, 5.0), (-2.4, 13.4, 2.2, 3.8), (.8, 13.6, 2.7, 6.6), (3.8, 12.6, 2.4, 7.6), (6.6, 11.0, 2.2, 5.6), (8.8, 8.8, 1.9, 4.0), (10.4, 6.4, 1.4, 2.4), (1.6, 10.4, 1.4, 2.6), (4.6, 9.8, 1.3, 2.2), (-15.8, 5.6, 1.4, 1.9), (-1.0, 11.0, 1.0, 1.4), (7.2, 7.8, .9, 1.2)]
    crag([(*S(u, w), -1.1, r, hh + .8) for u, w, r, hh in back], cap="moss", seed=1)
    x, y, z = g(isle, -7.6, 8.8); watch_hut(x, y, z, .35, 1.7); x, y, z = g(isle, -5.8, 4.9); campfire(x, y, z); x, y, z = g(isle, -9.8, 4.6); jars(x, y, 2, 2, z, False); x, y, z = g(isle, -10.8, 1.8); cargo(x, y, z, 3); x, y, z = g(isle, -3.2, 6.8); nets(x, y, z, .5, 2.8)
    x, y, z = g(isle, 1.2, 8.6); spring_pool(x, y, z, 1.0)

    # lair: a black mouth at the waterline, split rock, claw-torn chains and a trail of black scale-water
    lx, ly = 18.4, 15.2
    crag([(*S(lx + u, ly + w), -1.6, r, hh + 1.0) for u, w, r, hh in ((-4.9, -1.0, 1.9, 4.2), (-4.3, 1.8, 2.4, 7.2), (-1.8, 3.8, 2.8, 8.6), (1.8, 4.0, 2.9, 8.0), (4.6, 1.8, 2.5, 6.6), (5.2, -1.4, 2.0, 4.6), (7.4, .4, 2.0, 5.0), (-7.2, .8, 1.7, 3.6), (-6.2, -3.6, 1.0, 1.5), (6.8, -4.0, 1.1, 1.6))], cap="moss", seed=9)
    cave_mouth(*S(lx, ly - .4), -1.0, Q / 2, 3.5, 4.4)
    for a, e in (((-3.6, -1.6, 3.4), (-2.2, -5.2, .2)), ((3.7, -1.6, 3.6), (2.6, -5.4, .2))): chain([(*S(lx + a[0], ly + a[1]), a[2]), (*S(lx + e[0], ly + e[1]), e[2]), (*S(lx + e[0] - .8, ly + e[1] - 1.6), .12)], .17, .05, sag=.5)

    # causeways
    slabs(Ss([(-28, -9.6), (-21, -7.4), (-17.6, -5.4), (-13.4, -3.2)]), -.18, 1, 2.2, .12, 1.3); slabs(Ss([(-1.6, -10.4), (-2.6, -13.2), (-4.2, -15.4), (-5.0, -17.0)]), -.22, 2, 1.5, .2, 1.05)
    jetty = Ss([(9.4, -3.0), (12.4, -4.2), (15.6, -3.2), (17.4, 0), (16.8, 3.6), (16.9, 5.0)]); walkway(jetty, 1.9, ashore(jetty, .06, isle, lair), (1,), 3, worn=.12)
    for u, w, hh in ((13.6, -5.6, 1.2), (18.8, -1.6, 1.4), (10.2, -4.6, .8)): moor(*S(u, w), 0, hh)

    for i, (line, wide) in enumerate((([(-14.4, -3.4), (-9, -1.6), (-4, -.6), (2, -1.0), (6.4, -1.8), (9.8, -3.0)], 1.7), ([(-3.4, -.8), (-5.2, 1.6), (-5.8, 4.0)], 1.4), ([(-1.8, -1.4), (-1.0, -5), (-1.4, -10.4)], 1.4), ([(3.6, -1.2), (3.0, 2.6), (1.6, 6.4)], 1.2))):  # cobbles the river washed into the low ground, where the ferrymen walk
        trail(Ss(line), wide, isle, shingle(), .055, i + 1, "cobbles")
    drift(Ss([(-10.4, -7.0), (-6.4, -5.6), (5.2, 3.8), (2.2, -4.6), (7.6, -5.4), (-3.0, -9.8)]), lambda x, y: isle(x, y) + .08, 9, ("plank",))

    # wrecks and what they carried
    x, y = S(12.6, -11.6); wreck(x, y, WATER - .1, .35, 9.4, 1.4, -.55, -.16, .0, .66); x, y = S(20.4, -9.4); wreck(x, y, WATER - .45, 1.3, 9.0, 1.4, .3, .32, .50, 1.0, False)
    x, y = S(-13.0, -11.6); wreck(x, y, WATER - .15, 2.5, 6.6, .95, .6, .18, cabin=False); x, y, z = g(isle, 1.8, -9.0); move(boat_hulk(), x, y, z + .28, .75, .04, .6)
    drift(Ss([(16.2, -13.2), (17.4, -11), (9.2, -14.6), (14.6, -8.2), (6.4, -13.2), (19.6, -14.6), (-10.4, -13.4), (-15.4, -14.2), (3.0, -15.6), (12, -17.4), (20.8, -4.8), (13.4, .4)]), WATER + .06, 1)
    x, y, z = g(isle, 5.6, -7.9); b = Build("salvage"); [basket(b, x + dx, y + dy, z, .27, .36, f) for dx, dy, f in ((0, 0, "leaf_pale"), (.7, .1, None), (.3, .7, "cloth_red"))]; jar(b, x - .8, y - .2, z, .26, .6); b.done()
    # the ferrymen's stone against the river spirit, bound with rope
    x, y = S(6.8, 2.6); charm_ring(x, y, isle, 1.45, 7, 1); z = isle(x, y); bound_stone(x, y, z, Q / 2, 1.95, 2)
    lantern_post(*g(isle, -12.0, -3.8), 2.4); lantern_post(*g(isle, 8.8, -1.4), 2.4); lantern_post(*g(lair, 15.0, 6.6), 2.4)

    # rocks: skerries in the open, stones along every edge
    sk = [(-22, 6, 1.5, 1.7), (-20.4, 8.4, 2.0, 3.0), (-23.4, 9.8, 2.2, 3.8), (-18.6, 14.0, 1.4, 1.6), (-22.6, 17.4, 2.4, 3.4), (-12, 19.8, 2.0, 2.6), (-2, 20.4, 1.6, 1.8), (8.4, 19.6, 2.0, 3.0), (-18.4, -12.8, .9, .9), (-21.6, -16.6, 1.7, 1.5), (-23.6, -19.4, 2.2, 2.4), (-13.6, -20.6, 1.0, .8), (2.4, -20.4, 1.2, .9), (8.6, -21.6, 1.8, 1.5), (11.2, -23.4, 2.0, 1.9), (22.8, -17.8, 1.7, 1.6), (18.8, -20.8, 1.1, .9), (23, -.6, 1.3, 1.6), (22.6, 3.0, 1.1, 1.1), (12.2, 2.6, .8, .9)]
    crag([(*S(u, w), -1.5, r, hh + .9) for u, w, r, hh in sk], "skerry", seed=30)
    r = random.Random(5); ring = [(-15.8, -2.4), (-14.0, -6.4), (-10.6, -8.8), (-7.6, -10.2), (-4.4, -11.4), (3.0, -11.6), (7.4, -9.6), (9.8, -7.4), (11.2, -4.8), (11.4, .8), (10.6, 3.6), (-15.6, 1.2), (12.4, 7.6), (21.8, 5.4), (15.4, 3.6), (-9.6, -17.6), (-8.0, -20.4), (-3.4, -18.6), (-5.6, -15.2)]
    crag([(*S(u + r.uniform(-.5, .5), w + r.uniform(-.5, .5)), -1.2, r.uniform(.4, .95), r.uniform(.5, 1.3)) for u, w in ring], "shore_rock", seed=60)
    rim([p for p in shape if (p[1] - p[0]) * R2 < 5], isle, 1.7, 3)
    outcrop(Ss([(-13.4, 1.8), (-11.0, -6.0), (-5.6, -7.4), (.4, -9.2), (7.6, -6.6), (9.6, .8), (8.8, 3.8), (3.6, 4.6), (-2.6, 2.6), (-12.6, 5.4), (-9.0, -.6), (-1.2, 9.4)]), isle, 1); outcrop(Ss([(20.6, 7.6), (14.2, 8.2), (19.4, 5.4)]), lair, 2); outcrop(Ss([(-7.8, -19.6), (-4.6, -19.2), (-8.4, -17.0)]), rock_s, 3)
    small = [p for p in shore(isle, (-15, -11, 11, 12), 420, -.35, .5, 3, lambda x, y: all(math.dist((x, y), a[:2]) > 1.4 for a in ANCHORS.values()))][:46]; crag([(x, y, isle(x, y) - .12, q, q * .8) for (x, y), q in zip(small, (r.uniform(.10, .26) for _ in small))], "pebbles", seed=90)
    clear = lambda x, y: math.dist((x, y), ANCHORS["fight1"][:2]) > 3.2
    tufts(shore(isle, (-15, -10, 11, 12), 900, -.2, .6, 4, clear, .08), isle, .34, "moss", 1); tufts(shore(isle, (-15, -10, 11, 12), 500, -.2, .6, 6, clear, .12), isle, .5, "straw", 2, 7); reedbed(shore(isle, (-16, -12, 12, 12), 900, -1.0, -.35, 8, in_view(ANCHORS.values()), .18), isle, 1.5, 2, dry=.8)
    x, y, z = g(isle, -11.4, 7.0); pine(x, y, z - .1, 5.0, 1.6, 3); pine(*S(2.2, 13.0), 4.9, 3.6, -1.5, 5); pine(*S(-8.2, 12.8), 3.6, 3.4, 1.4, 8); pine(*S(12.8, 16.4), 3.0, 4.0, -1.6, 11, 11); pine(*S(-20.2, 8.4), 1.6, 3.0, 1.0, 14); x, y, z = g(isle, 4.0, 6.0); shrub(x, y, z, .55, seed=2); x, y, z = g(isle, -3.6, 9.8); shrub(x, y, z, .6, seed=3); x, y, z = g(rock_s, -5.0, -17.6); shrub(x, y, z, .4, seed=4)
