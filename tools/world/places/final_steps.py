"""终门祭阶: three great flights past a colonnade of hanging water to a gate full of white light, a bell on either hand."""
from kit import *
from props_dream import *

SIZE, CENTRE, MOODS = (48, 30), (0, 0, 0), ("ascent",)
LIGHTS = {"ascent": (((52, 0, 74), 1.7, (.74, .86, 1.0)), ((.10, .16, .31), 1.05), .42)}
C, Z0, RISE, RUN, N = 3.0, -1.0, .17, .36, 10
H1, H2, H3 = 1.7, 3.4, 5.1
ANCHORS = {
    "spawn": (1.6, -25.0, 90), "guide": (5.4, -20.8, 200), "fight1": (2.6, -9.6, 90), "elite": (3.0, 2.2, 90), "story": (-2.6, 12.2, 90), "exit": (3.0, 13.2, 90),
    "spring": (-5.5, -9.4, 180), "chest": (12.4, 4.2, 200),
}

DRAGON = [(-8.9, -21.6, 2.6), (-9.6, -21.3, 1.5), (-11.2, -20.0, .55), (-13.6, -17.6, .15), (-15.8, -14.6, .10), (-16.2, -11.8, .7), (-14.6, -9.6, 1.8), (-12.5, -7.6, 2.1), (-11.5, -5.2, 1.0), (-12.5, -2.8, .0), (-14.8, -1.2, .2), (-16.0, .6, 1.5), (-15.8, 2.4, 3.6), (-14.9, 3.2, 5.6), (-13.8, 3.0, 6.8), (-12.7, 2.6, 6.9)]


def build():
    sky_card(ascent=((.018, .045, .11), (.14, .28, .48), .6))
    still_water(Z0, (.010, .022, .045), .34, 0, ripple=.03, rough=.13)
    ground("landing_0", [(-3.4, -28.0), (9.4, -28.0), (9.4, -18.55), (-3.4, -18.55)], 0, 3, "marble.slab", "basalt_pale.block"); causeway("way_in", C - 1.0, -44, C - 1.0, -28, 4.4, broken=(4,))
    ground("landing_1", [(-8.6, -15.4), (12.0, -15.4), (12.0, -5.2), (-8.6, -5.2)], H1, 5, "marble.slab", "basalt_pale.block"); ground("landing_2", [(-10.4, -1.8), (15.0, -1.8), (15.0, 7.2), (-10.4, 7.2)], H2, 7, "marble.slab", "basalt_pale.block")
    ground("landing_3", [(-12.0, 10.6), (18.0, 10.6), (18.0, 44), (-12.0, 44)], H3, 9, "marble.slab", "basalt_pale.block")
    for y, z in ((-15.4, H1), (-1.8, H2), (10.6, H3)):
        stairs(C, y, 0, 12.0, N - 1, z, RISE, RUN); spirit_ramp(C, y, z, N, RISE, RUN); b = Build("stair_side")
        with b.at(C, y, z - RISE * N):
            for q in (-1, 1): L, D = RUN * N, RISE * N; b.add([(q * 6.3 + e, yy, zz) for e in (-.3, .3) for yy, zz in ((.3, -3), (.3, D + .16), (-L - .1, .22), (-L - .1, -3))], [(0, 1, 2, 3), (7, 6, 5, 4), (1, 5, 6, 2), (2, 6, 7, 3), (0, 4, 5, 1)], "marble")
        b.done()
    ground("shelf_1", [(-8.4, -5.3), (11.8, -5.3), (11.8, -1.7), (-8.4, -1.7)], H1 - .01, 5, "marble.slab", "basalt_pale.block"); ground("shelf_2", [(-10.2, 7.1), (14.8, 7.1), (14.8, 10.7), (-10.2, 10.7)], H2 - .01, 7, "marble.slab", "basalt_pale.block")
    rail = lambda pts, z, br=(): balustrade(pts, z, .85, "marble", 1.6, br)
    rail([(C - 6.4, -18.9), (-3.3, -18.9), (-3.3, -27.9), (-.4, -27.9)], 0, (3,)); rail([(C + 6.3, -18.9), (9.3, -27.9), (4.4, -27.9)], 0, (4, 5)); rail([(-3.4, -15.3), (-8.5, -15.3), (-8.5, -5.3)], H1, (2, 6)); rail([(9.4, -15.3), (11.9, -15.3), (11.9, -5.3)], H1, (3,)); rail([(-3.4, -1.7), (-10.3, -1.7), (-10.3, 7.1)], H2, (6,)); rail([(9.4, -1.7), (14.9, -1.7), (14.9, 7.1)], H2, (2, 7)); rail([(-3.4, 10.7), (-11.9, 10.7), (-11.9, 24)], H3, (3,)); rail([(9.4, 10.7), (17.9, 10.7), (17.9, 26)], H3, (5,))

    # the gate: marble, a passage full of white light, towers and bells
    by_mood("glow_white", ascent=((.93, .97, 1.0), 4.0)); arch_gate("final_gate", C, 17.4, 11.0, 4.0, 5.9, r=2.1, spring=2.5, material="marble.block", trim="basalt_pale", z=H3); b = Build("light")
    with b.at(C, 15.9, H3): b.box(-2.05, 0, 0, 2.05, .05, 4.5, "glow_white"); lamp(b, 0, -1.2, 2.0, energy=260, colour=WHITE)
    b.done(); b = Build("gate_roof")
    with b.at(C, 17.4, H3 + 5.9): b.box(-4.6, -1.2, 0, 4.6, 1.2, 1.2, "wood_red"); roof(b, 11.6, 4.6, 1.1, 1.7, gable=1.0, lift=.6); [lattice(b, -4.4 + i * 1.46, -3.0 + i * 1.46, .1, 1.05, -1.24) for i in range(6)]
    b.done()
    for q in (-1, 1): coils(C + q * 3.6, 15.1, H3, q)
    for x in (-6.4, 12.4): que_tower("que", x, 18.4, H3, 4.0, 4.6)
    b = Build("gate_wall")  # nobody walks round the last gate
    for x0, x1 in ((-5.0, C - 5.4), (C + 5.4, 11.0)): b.box(x0, 17.2, H3, x1, 17.8, H3 + 3.3, "marble.block"); b.box(x0, 17.08, H3 + 3.3, x1, 17.92, H3 + 3.5, "basalt_pale"); b.box(x0, 17.12, H3, x1, 17.88, H3 + .4, "basalt_pale")
    b.done(); bell(-5.6, 14.0, H3, 2.3, 0, post=4.1); bell(11.6, 14.0, H3, 2.3, 0, post=4.1)
    # serpents on their pillars mark every landing
    for x, y, z, h, br in ((-7.4, -6.2, H1, 5.0, False), (10.8, -6.2, H1, 5.0, False), (-9.2, 6.2, H2, 5.0, False), (13.8, 6.2, H2, 3.2, True), (-7.4, -14.4, H1, 3.0, True), (10.9, -14.4, H1, 2.2, True), (-2.4, -20.0, 0, 4.4, False), (8.4, -20.0, 0, 4.4, False)): snake_pillar(x, y, z, h, .42, material="marble", snake="jade", broken=br, seed=int(x * 3 + y))
    for x, y, z in ((-2.4, -26.9, 0), (6.6, -26.9, 0), (-4.4, -14.5, H1), (9.9, -10.4, H1), (-4.4, -.9, H2), (13.6, .2, H2), (-3.9, 11.5, H3), (10.0, 11.5, H3)): brazier(x, y, z)
    array(C, 2.6, H2 + .012, 3.6, "glow_moon", "basalt", (math.radians(280), math.radians(330)))
    b = Build("basin")
    with b.at(-7.4, -9.6, H1): lotus_basin(b, .98, .54, n=10); b.lathe([(.14, .1), (.12, .42), (.22, .52), (.20, .60), (.10, .70), (.02, .74)], "marble", 12); [(b.tube([(math.cos(a) * q, math.sin(a) * q, zz) for q, zz in ((.02, .72), (.12, .86), (.26, .84), (.38, .66), (.44, .47))], [.02, .022, .026, .03, .035], "foam", 6), splash(b, math.cos(a) * .44, math.sin(a) * .44, .45, .5)) for a in (.4, 1.66, 2.9, 4.17, 5.43)]
    b.done(); still_water(H1 + .44, (.05, .16, .20), .38, 0, ngon(-7.4, -9.6, .84, 20)); small_lamps([(-6.3, -10.8, H1), (-8.2, -8.2, H1), (-6.0, -8.3, H1), (11.2, 5.6, H2), (13.6, 4.9, H2), (12.9, 2.6, H2)], every=2)

    # water hanging on the west side: a colossal colonnade whose channel runs over, behind a sky serpent of stone that climbs beside the stair
    water_colonnade(-19.6, -28.6, Q, 5, Z0 - .5, 6.4)
    # serpent heads along the terrace walls let the water of every landing down into the lake
    for x, z, ys in ((12.0, H1, (-13.6, -11.2, -8.8, -6.6)), (15.0, H2, (-.4, 1.9, 4.2, 6.4)), (18.0, H3, (12.0, 14.4, 16.8, 19.2, 21.6)), (9.4, 0, (-26.4, -23.6, -20.8))): serpent_spouts([(x, y) for y in ys], Q, z, Z0)
    serpent_spouts([(13.6, -1.8)], 0, H2, Z0); serpent_spouts([(16.6, 10.6)], 0, H3, Z0)
    dragon(DRAGON, .92, Z0, (1, -.25, -.16))
    # the drowned world below: broken flights, columns, gates, drifting lamps
    for x, y, z, w, n, rz in ((17.4, -16.6, -.1, 4.0, 7, .3), (23.8, -4.4, .3, 4.4, 9, -.2), (-15.6, -30.0, .6, 4.6, 9, .15)): stairs_ruin(x, y, z, w, n, rz)
    columns([(13.4, -25.6, Z0 - .5, 3.6, True), (19.2, -12.0, Z0 - .5, 5.0, False), (25.6, -10.6, Z0 - .5, 3.0, True), (18.4, 5.4, Z0 - .5, 4.6, True), (-6.8, -22.6, Z0 - .5, 3.4, True), (29.6, 3.4, Z0 - .5, 5.0, False)], .46, "marble", "column_wet")
    fallen(15.0, -28.4, .8, 4, .46, Z0 - .1, "marble", 3); fallen(-22.4, -17.0, 2.5, 4, .46, Z0 - .1, "marble", 4); fallen(21.0, -15.6, -.5, 3, .46, Z0 - .1, "marble", 5)
    paifang("sunk_gate", 28.4, -3.6, Z0 - 1.2, 3.8, 5.0, .12); r = random.Random(5); dry = lambda x, y: -13 < x < 18.6 and y > -30.4
    float_lamps([(x, y) for x, y in ((r.uniform(9, 32), r.uniform(-32, 12)) for _ in range(90)) if (not (dry(x, y) and (y > 9 or x < 15.8) and x < 19) or y < -29) and min(abs(x - q) for q in (11.0, 13.6, 16.6, 19.6)) > .7][:42] + [(x, y) for x, y in ((r.uniform(-32, -10), r.uniform(-34, 12)) for _ in range(90)) if -18.2 < x and (x < -11.6 or y < -17) and y < 5][:40], Z0, "glow_gold", .22, 3)
    lotus(12.6, -18.6, Z0 + .02, 1.4, 12, 2, 1); lotus(-6.0, -31.0, Z0 + .02, 1.5, 13, 2, 2); lotus(20.6, -8.2, Z0 + .02, 1.4, 12, 2, 3); lotus(-12.6, -27.4, Z0 + .02, 1.3, 10, 1, 4); lotus(8.8, -31.4, Z0 + .02, 1.4, 11, 2, 5)
    for poly, z, n, s in (([(-3, -27.6), (9, -27.6), (9, -19.4), (-3, -19.4)], 0, 16, 1), ([(-8.2, -15), (11.6, -15), (11.6, -5.6), (-8.2, -5.6)], H1, 30, 2), ([(-10, -1.4), (14.6, -1.4), (14.6, 6.8), (-10, 6.8)], H2, 26, 3), ([(-11.6, 11), (17.6, 11), (17.6, 15), (-11.6, 15)], H3, 18, 4)):
        wear(poly, n, z + .003, s, lambda x, y, zz=z: zz != H2 or math.hypot(x - C, y - 2.6) > 4.2, fill="basalt_pale", tuft="moss", moss="lichen", chip="marble")
    for o in bpy.data.objects:
        if o.name.startswith(("que", "gate_roof", "bell")): o.visible_glossy = False  # red eaves far above would lie as brown stains on the lake


def coils(x, y, z, q):
    b = Build("gate_serpent"); serpent(b, [(x + .5 * math.sin(k * .55) * q, y - .12 + .18 * math.cos(k * .55), z + .2 + k * .27) for k in range(18)], .24, "jade", head=(-q * .7, -1, -.05), out=lambda p: (0, -1, 0)); b.done()


def brazier(x, y, z):
    b = Build("brazier")
    with b.at(x, y, z): b.lathe([(.36, 0), (.36, .12), (.16, .22), (.13, .75), (.38, .95), (.48, 1.12), (.40, 1.12)], "bronze", 12); flame(b, 0, 0, 1.05, .30, "glow_gold", power=3600)
    b.done()


def stairs_ruin(x, y, z, w, n, rz):
    """A flight that leads nowhere any more."""
    r = random.Random(int(x + y)); b = Build("lost_stair")
    with b.at(x, y, 0, rz):
        for i in range(n): b.box(-w / 2 + (r.uniform(0, .9) if i < 3 else 0), -.36 * (i + 1), z - .17 * i - 2.2, w / 2 - (r.uniform(0, 1.2) if i % 3 == 0 else 0), -.36 * i, z - .17 * i, "marble")
        b.box(-w / 2, 0, z - 2.2, w / 2, 2.2, z + .17, "marble.slab"); [b.box(q * w / 2 - .2, -.36 * n, z - 2.4, q * w / 2 + .2, 2.2, z - .17 * n * .4, "basalt_pale") for q in (-1, 1)]
    b.done(); rubble(x + 1.2, y + 2.6, 24, 1.3, Z0 - .2, 1.0, "marble", "basalt_pale", 3, .4)
