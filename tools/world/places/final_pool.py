"""宿命水影: one still pool that mirrors everything, a round stone stage lying on it, the water gate, and pieces of the whole journey adrift."""
import bpy

from kit import *
from props_dream import *

SIZE, CENTRE, MOODS = (48, 30), (0, 0, 0), ("fate",)
LIGHTS = {"fate": (((54, 0, -112), 2.6, (1.0, .74, .62)), ((.23, .22, .44), 1.0), .5)}
ANCHORS = {"spawn": (-4.4, -5.6, 45), "boss": (1.6, 1.4, 225)}
MOVED = {"boss": (-2.4, 5.3, 225)}  # on the map, since the painting is done
X, Y, Z0, H = 0.0, -.8, -.22, .20


def build():
    sky_card(fate=((.018, .016, .085), (.27, .15, .31), 1.0))
    still_water(Z0, (.016, .018, .050), .52, 0, rough=.09)
    # the stage: a paved disc, a sunken step round it, rings of the pool's own ripples cut into the stone
    ground("stage", ngon(X, Y, 8.4, 96), H, 1.6, "marble.slab", "basalt_pale.block"); annulus("stage_rim", X, Y, 7.95, 8.45, H + .05, 1.4, "basalt_pale", "basalt_pale"); annulus("stage_step", X, Y, 8.3, lambda a: 9.3 + .12 * math.sin(a * 9), -.06, 1.4, "basalt_pale.slab", "basalt_pale.block")
    array(X, Y, H + .012, 7.3, "glow_moon", "basalt_pale", (math.radians(205), math.radians(238))); b = Build("ripples")
    with b.at(X, Y, H + .012):
        for q in (1.25, 2.1): ring(b, q, q + .11, 0, "bronze_gold")
        ring(b, 0, .55, .004, "glow_moon")
    b.done(walk=False, block=False); wear(ngon(X, Y, 8.4, 40), 34, H + .003, 5, lambda x, y: math.hypot(x - X, y - Y) > 3.2, holes=False, moss="lichen", chip="marble")
    slabs([(X + 8.6 * math.cos(a), Y + 8.6 * math.sin(a)) for a in (3.7, 3.85, 4.0, 5.6, .3)], -.05, .9, "marble", 3)
    for i, a in enumerate((20, 52, 84, 100, 170, 186, 214, 246, 290, 322)):  # low lamps on the rim, never in the way of the fight
        c = (X + 8.2 * math.cos(math.radians(a)), Y + 8.2 * math.sin(math.radians(a))); b = Build("rim_lamp")
        with b.at(*c, H + .05): b.lathe([(.26, 0), (.26, .10), (.13, .16), (.11, .42), (.24, .52), (.28, .60), (.22, .60)], "marble", 10); flame(b, 0, 0, .56, .17, "glow_gold", "lantern")
        b.done(block=False)
    # the water gate behind, broken steps leading to it over the water
    by_mood("glow_white", fate=((1.0, .86, .78), 6.0)); water_gate(*S(0, 13.2), Z0 - 1.0, 3.8)
    for i, d in enumerate((8.9, 9.9, 10.9, 11.9)):
        b = Build("gate_step")
        with b.at(*S(.25 * math.sin(i * 2.3) - .5, d), 0, Q / 2 + .05 * math.sin(i * 3)): b.box(-1.5 + .1 * i, -.42, -1.2, 1.5 - .12 * i, .42, -.04 - .02 * i, "marble")
        b.done(walk=True, block=False)
    b = Build("gate_joints")  # what a foot finds between them
    with b.at(*S(-.5, 10.4), 0, Q / 2): b.box(-1.1, -1.9, -1.0, 1.1, 1.9, -.12, "marble")
    b.done(walk=True, block=False)["ghost"] = True
    for u, d, h, br in ((-7.6, 13.4, 6.2, False), (7.6, 13.4, 6.2, False), (-10.6, 10.2, 4.0, True), (10.6, 10.0, 4.6, True)): snake_pillar(*S(u, d), Z0 - .4, h, .46, material="marble", snake="jade", broken=br, seed=int(u + d))

    # what the journey left behind, half-sunk and adrift: the inn, the bridge, the ferry, the city wall, the palace bell, the pagoda
    adrift("inn_roof", -17.6, 4.0, -.55, .5, .06, -.05, inn_piece); adrift("palace_roof", 17.8, 6.4, -.6, -.35, -.05, .07, palace_piece)
    adrift("bridge_piece", -15.8, -8.0, -.5, .25, .05, .03, bridge_piece); adrift("wall_piece", 17.6, -7.4, -.9, -.2, -.05, .06, wall_piece); wupeng_boat(*S(-6.4, -17.0), Z0 + .05, .35, 6.0); wupeng_boat(*S(20.6, -1.0), Z0 + .05, 1.9, 5.6)
    adrift("pagoda_piece", -7.0, 21.4, -1.2, .3, .10, -.06, pagoda_piece); x, y = S(9.4, -15.8); paifang("lost_gate", x, y, Z0 - 1.6, 3.4, 4.6, -.25)
    x, y = S(-19.0, 12.6); bell(x, y, .16, 2.0, .3, post=3.7); c, q = math.cos(.3), math.sin(.3); plinth = lambda e: [(x + c * a - q * e_, y + q * a + c * e_) for a, e_ in ((-2.7 - e, -2.0 - e), (2.7 + e, -2.0 - e), (2.7 + e, 2.0 + e), (-2.7 - e, 2.0 + e))]
    ground("bell_base", plinth(0), .16, 1.4, "marble.slab", "basalt_pale.block"); ground("bell_foot", plinth(.42), -.06, 1.4, "basalt_pale.slab", "basalt_pale.block"); x, y = S(11.9, 13.4); branch_lamp(x, y, Z0 - .1, 3.9); x, y = S(-13.2, -13.4); tablet(x, y, -.6, 2.4, .5, 1.0, "marble", "basalt_pale", .12); x, y = S(3.0, -20.4); snake_pillar(x, y, Z0 - .5, 3.4, .44, material="marble", snake="jade", broken=True, seed=3)
    columns([(*S(u, d), Z0 - .5, h, br) for u, d, h, br in ((-21.6, -2.2, 4.4, True), (-20.0, -15.0, 3.0, True), (15.6, -13.4, 4.6, False), (-3.4, -22.6, 2.2, True), (23.4, 3.2, 4.6, False), (-22.8, 18.4, 4.0, True))], .44, "marble", "column_wet")
    for u, d, a in ((-9.6, -19.6, .4), (13.4, -19.4, -.5), (-22.6, 7.0, 2.2)): fallen(*S(u, d), a, 3, .44, Z0 - .12, "marble", int(u))

    # pieces that no longer touch the water at all, not even with a mirror image: far below, it would read as a dark rock in the pool
    before = set(bpy.data.objects)
    for i, (u, v, z, r, what) in enumerate(((-13.7, 10.6, 5.0, 2.1, "pine"), (17.2, 12.4, 5.0, 2.1, "blossom"), (22.3, 10.6, 4.0, 1.4, "lamp"), (-21.8, -4.9, 4.0, 1.5, "lamp"), (21.7, -5.4, 4.2, 1.7, "blossom"))):
        x, y = S(u, (v - z * .809) / .588); float_isle(x, y, z, r, i + 2)  # v: height in the picture
        if what == "pine": pine(x, y, z - .05, 3.2, i)
        elif what == "blossom": bare_tree(x, y, z, 3.2, i, blossoms="blossom", dense=9)
        elif what == "lamp": lamp_stand(x, y, z, 2.2, .4)
        grass(scatter(ngon(x, y, r * .75, 10), 12, i), z, .26)
    for o in set(bpy.data.objects) - before: o.visible_glossy = False

    # everyone met on the road, now a light on the water: two arms winding in towards the gate
    lights = []; r = random.Random(12)
    for arm in (0, 1):
        for i in range(46):
            t = i / 45; a = math.radians(-90 + (150 if arm else -150) * t + (8 if arm else -8)); q = 24 - 9.5 * t + .5 * math.sin(i * 1.9); lights.append((q * math.cos(a) * 1.0 + r.gauss(0, .5), q * math.sin(a) + r.gauss(0, .5)))
    lights = [S(u, d) for u, d in lights if abs(u) < 25]; float_lamps(lights[::2], Z0, "glow_gold", .24, 5); float_lamps(lights[1::2], Z0, "glow_rose", .20, 6);
    for i, (u, d) in enumerate(((-11.6, -8.6), (11.8, -8.4), (-3.6, -15.0), (12.6, 4.6), (-16.4, -18.0), (17.8, -17.6), (-12.0, 4.4), (-12.6, -20.6), (21.0, -9.0))): lotus(*S(u, d), Z0 + .02, 1.2 + .3 * (i % 3), 11 + i, 2 + i % 3, i)


def adrift(name, u, d, z, rz, rx, ry, make):
    b = Build(name); x, y = S(u, d)
    with b.at(x, y, z, rz, rx=rx, ry=ry): make(b, x, y)
    b.done()


def inn_piece(b, x, y):
    storey(b, 7.0, 4.6, -1.6, 2.6, 4, lit=True); railing(b, 7.3, 4.9, -.35); n = len(b.f); roof(b, 9.0, 6.6, 1.0, 2.3, gable=1.4, lift=.6); bite(b, n, lambda px, py, pz: px + py < x + y + 2.6 + .5 * math.sin(px * 3)); [lantern(b, q * 3.9, -2.9, .7, .2) for q in (-1, 1)]


def palace_piece(b, x, y):
    storey(b, 7.4, 5.0, -2.0, 3.0, 4, lit=True, frame="wood_red"); n = len(b.f); roof(b, 9.8, 7.4, 1.0, 1.0, skirt=1.7, lift=.5); storey(b, 6.2, 3.8, 1.8, .8, 4, lit=False, frame="wood_red"); roof(b, 8.0, 5.6, 2.6, 2.2, gable=1.2, lift=.6); bite(b, n, lambda px, py, pz: px - py > x - y - 3.4 + .5 * math.sin(pz * 4) or pz < 1.6)


def bridge_piece(b, x, y):
    n = 15
    for i in range(n):
        t = i / 22; zz = 1.7 * math.sin(math.pi * t) ** .85; b.box(-5.5 + 11 * t, -1.3, zz - .5, -5.5 + 11 * (t + 1 / 22), 1.3, zz, "stone_pale")
        if i % 3 == 0:
            for q in (-1, 1): b.box(-5.5 + 11 * t, q * 1.3 - .1, zz, -5.3 + 11 * t, q * 1.3 + .1, zz + .8, "stone_pale"); i < n - 3 and b.beam((-5.4 + 11 * t, q * 1.3, zz + .5), (-5.4 + 11 * (t + 3 / 22), q * 1.3, 1.7 * math.sin(math.pi * (t + 3 / 22)) ** .85 + .5), .12, .42, "stone_pale")
    b.box(-5.6, -1.25, -2, -3.2, 1.25, .5, "stone.block"); r = random.Random(1); [chunk(b, 2.3 + r.random() * 2, r.uniform(-1.4, 1.4), r.uniform(-.2, .5), .7, "stone_pale", r) for _ in range(7)]


def wall_piece(b, x, y):
    r = random.Random(3)
    for i in range(9): hh = round(3.6 * (1 - abs(i - 3) * .13) / .36) * .36; b.box(-4 + i * .9, -1.1, -1.5, -3.1 + i * .9, 1.1, hh, "bleach.block"); i in (2, 3) and b.box(-4 + i * .9, -1.1, hh, -3.55 + i * .9, -.7, hh + .7, "bleach.block"); chunk(b, -3.6 + i * .9, r.uniform(-.8, .8), hh + .1, .5, "bleach", r)
    niches(b, -2.7, 1.7, .6, 2.3, lambda z: -1.10, seed=5)


def pagoda_piece(b, x, y):
    z = brick_storeys(b, -1.2, 1.9, 7, random.Random(9)); w = 1.5
    b.lathe([(w * .8, z), (w * .5, z + .4), (.2, z + .7), (.25, z + 1.1), (.05, z + 1.8)], "bronze_gold", 12)
