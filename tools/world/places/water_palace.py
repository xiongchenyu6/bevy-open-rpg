"""黑水祭台: a palace hall standing in black water, a round moon altar before it, causeways between snake pillars."""
from kit import *
from props_dream import *

SIZE, CENTRE, MOODS = (48, 30), (0, 0, 0), ("black",)
LIGHTS = {"black": (((50, 0, -48), 2.3, (.50, .72, 1.0)), ((.07, .135, .19), 1.1), .78)}
AX, AY = -1.0, -3.0  # altar
ANCHORS = {
    "spawn": (-1.0, -24.0, 90), "guide": (-3.6, -17.0, 300), "fight1": (-.6, -15.4, 90), "elite": (-.6, -3.4, 315), "event": (-14.0, -3.8, 180),
    "spring": (-10.4, 6.7, 90), "exit": (-1.0, 8.6, 90), "chest": (15.8, -5.1, 135),
}
MOVED = {"spring": (-9.9, 7.2, 90)}  # on the map, since the painting is done
Z0 = -.85


def build():
    sky_card(black=((.014, .040, .060), (.10, .20, .28), .5))
    still_water(Z0, (.006, .012, .016), .34, 0, ripple=.03)
    # round altar: three marble tiers, moon phases inlaid, ring at the back
    round_steps(AX, AY, .51, 5.6, 2); ground("altar", ngon(AX, AY, 5.6, 64), .51, 2.2, "basalt_pale.slab", "marble")
    array(AX, AY, .52, 4.9, "glow_moon", "basalt"); moon_ring(AX - 3.5, AY + 3.5, .51)
    for a, h in ((165, 5.6), (105, 5.6)): snake_pillar(AX + 6.0 * math.cos(math.radians(a)), AY + 6.0 * math.sin(math.radians(a)), .1, h, .44, seed=a)
    for a in (-68, -22, 22, -112, -158, 68): fire_bowl(AX + 6.3 * math.cos(math.radians(a)), AY + 6.3 * math.sin(math.radians(a)), .17)
    ground("altar_foot", ngon(AX, AY, 7.4, 64), 0, 3, "marble.slab", "basalt_pale.block")

    # ways in and out
    causeway("way_s", AX, -36, AX, AY - 7.0, 3.2, rails=()); [balustrade([(AX + q * 1.6, -36), (AX + q * 1.6, -19.7)], .062, .8, gap=1.6, broken=(5, 6)) for q in (-1, 1)]; causeway("way_n", AX, AY + 7.0, AX, 6.0, 3.2, rails=()); causeway("way_w", AX - 7.0, AY, -13.0, AY, 2.4, broken=(2,)); causeway("way_e", AX + 7.0, AY, 11.0, AY, 2.4, broken=(1,))
    ground("court_s", [(-6, -19.6), (4, -19.6), (4, -11.4), (-6, -11.4)], .02, 3, "marble.slab", "basalt_pale.block")
    balustrade([(-6, -11.4), (-6, -19.6)], .02, .85, broken=(3,)); balustrade([(-2.8, -11.4), (-6, -11.4)], .02); balustrade([(4, -11.4), (.8, -11.4)], .02); balustrade([(-6, -19.6), (-2.8, -19.6)], .02); balustrade([(.8, -19.6), (4, -19.6), (4, -11.4)], .02, .85, broken=(2, 5, 6))
    for x, y, h, br in ((-5.2, -12.2, 5.0, False), (3.2, -12.2, 5.0, False), (-5.2, -18.8, 3.0, True)): snake_pillar(x, y, 0, h, .40, broken=br, seed=int(h * x))
    fire_bowl(3.2, -18.8, .02)

    # the hall and its terrace
    ground("terrace", [(-14, 5.6), (11.4, 5.6), (11.4, 24), (-14, 24)], 0, 3, "basalt_pale.slab", "basalt_pale.block"); palace("hall", AX, 14.6, 14.0, 7.6, 0, 1.15, 3.7, 5, "wood_red", open_bay=2, keep=lambda x, y, z: not (x > 3.8 + .6 * math.sin(y * 2.1) + .4 * math.sin(z * 4) and y < 13.4 + .5 * math.sin(x * 3)))
    balustrade([(-14, 5.7), (AX - 1.7, 5.7)], 0, broken=(3,)); balustrade([(AX + 1.7, 5.7), (11.3, 5.7), (11.3, 14)], 0, broken=(2, 3, 9))
    balustrade([(-13.9, 10.9), (-10.05, 10.9)], 0); balustrade([(8.05, 19.4), (11.25, 19.4)], 0)  # the court behind the hall is closed
    for x in (-5.8, 3.8): snake_pillar(x, 6.9, 0, 5.4, .42, seed=int(x))
    rubble(5.4, 8.6, 34, 1.7, 0, .8, "basalt_pale", "tile_pale", 3, .4); b = Build("beams"); [b.beam((4.2 + i * .8, 7.6 + .4 * i, .2), (6.6 + i * .3, 10.4, 1.7 - .3 * i), .2, .24, "wood_red") for i in range(3)]; b.done()
    lamp_stand(-8.9, 6.6, 0, 2.6); lamp_stand(8.8, 6.6, 0, 2.6, lean=.1, lit=False); jars(9.6, 8.6, 2, 2)
    # spring: two bronze serpents pouring into a lotus basin
    b = Build("basin")
    with b.at(-11.8, 8.6, 0):
        lotus_basin(b, 1.34, .63)
        serpent(b, [(-1.6, .6, 0), (-1.75, .9, .6), (-1.4, 1.1, 1.3), (-1.0, .9, 1.75), (-.7, .6, 1.8)], .22, "bronze", head=(1, -.9, -.1), jet=(.18, -.25, .5))
    b.done(); still_water(.52, (.05, .16, .17), .3, 0, ngon(-11.8, 8.6, 1.15, 24)); small_lamps([(-10.3, 9.6), (-10.0, 9.9), (-13.3, 7.4), (-12.9, 6.9)], every=2)

    # west: an islet where one old tree still leans over the way
    isle = wobble(ngon(-16.4, -3.2, 4.3, 20), .5, .9, 4); islet("isle", isle, .28, Z0, slope=2.4, paths=[wobble([(-12.0, -4.5), (-12.0, -2.3), (-15, -2.6), (-17.6, -3.4), (-17.2, -5.3), (-14.8, -5.0)], .3, .5, 2)])
    bare_tree(-17.2, -1.6, .2, 7.0, 11, blossoms="petal", lean=.35, spread=1.25, dense=13); [rock(x, y, -.7, r) for x, y, r in ((-20.2, -4.6, 1.3), (-18.8, -7.0, 1.0), (-13.6, 1.0, 1.0), (-20.4, -.4, 1.2), (-14.2, -7.6, .8))]
    b = Build("offering"); b.box(-16.6, -4.6, .15, -15.6, -4.0, .75, "marble"); b.box(-16.75, -4.75, .75, -15.45, -3.85, .87, "basalt_pale"); b.done(); small_lamps([(-16.3, -4.4, .87), (-15.9, -4.2, .87), (-15.2, -5.2, .28), (-17.2, -5.4, .2)], every=1); dry = lambda x, y: inside(isle, x, y, 1.15) and not (-18 < x and -5.6 < y < -2.2); grass(scatter(isle, 60, 3, dry), .22, .26); grass(scatter(isle, 18, 8, dry), .22, .32, "leaf_pale"); shrub(-19, -2.6, .1, .5, seed=2); reeds([(-16.4 + 4.6 * math.cos(a * .5 + 3.4), -3.2 + 4.6 * math.sin(a * .5 + 3.4)) for a in range(6)], -.9, 1.6, seed=4)

    # east: a landing whose pavilion has lost its roof; the way beyond has sunk
    ground("landing_e", [(11, -6.6), (17.4, -6.6), (17.4, 1.2), (11, 1.2)], 0, 3, "marble.slab", "basalt_pale.block"); ruin_hall("kiosk", 14.2, -1.6, 3.4, 3.0, 0, 0, 2.8, 1.5, lambda x, y, z: x < 13.8 + .5 * math.sin(y * 3) or y > -.8, 2, "wood_red", .8, "tile", 3, ((2, -1),), .8); rubble(16.4, -.6, 24, 1.1, 0, .6, "basalt_pale", "tile_pale", 5, .34)
    balustrade([(11, 1.2), (17.4, 1.2), (17.4, -6.6), (11, -6.6)], 0, broken=(1, 5, 6, 10, 11)); lamp_stand(11.8, -6.0, 0, 2.5, rz=Q)
    for i, (x, dz, t) in enumerate(((19.0, -.55, .10), (21.7, -.70, -.06))):
        b = Build("sunk_way"); 
        with b.at(x, AY + .3 * (i % 2), dz, .06 * i, rx=t, ry=.10): b.box(-1.2, -1.2, -.6, 1.2, 1.2, 0, "marble.slab")
        b.done()
    # right: the watch pavilion of the outer court, waist-deep
    palace("side_hall", 21.4, 9.4, 7.6, 5.6, Q, -.35, 3.2, 3, "wood_red", steps=(), lamps=False, rise=2.4, upper=.9); ground("side_base", [(16.9, 3.8), (26, 3.8), (26, 15.2), (16.9, 15.2)], -.42, 3, "basalt_pale.slab", "basalt_pale.block")
    # stone serpent circling the altar in the deep
    dragon([(9.6, -14.0, -1.9), (11.0, -13.7, -.5), (12.3, -13.2, .75), (13.8, -12.6, 1.35), (15.2, -12.0, .7), (16.3, -11.5, -.6), (17.6, -11.0, -1.7), (18.9, -10.6, -.8), (20.2, -10.2, .9), (21.6, -9.7, 1.95), (23.0, -9.2, 1.1), (24.1, -8.8, -.5), (25.3, -8.3, -1.5), (26.5, -7.5, -.4), (26.6, -6.8, 1.5), (26.0, -6.4, 3.0), (25.2, -6.4, 3.9)], .72, Z0, (-1, -.55, -.22), "basalt_pale", "basalt", "bleach_dark", "basalt_pale", "bleach_dark", "dragon_statue")

    # drowned outer court: colonnade, roofs, gates fading away
    gallery("far_gallery", -25.5, 11.0, 0, 20, base=-.45, lit=False, lamps=0, keep=lambda x, y, z: not (-27 < x < -22.5 + .6 * math.sin(y * 3)), tile="tile_pale"); gallery("west_gallery", -28.4, -8, Q, 24, base=-.45, lamps=2, keep=lambda x, y, z: not (-7 < y < -2 + .7 * math.sin(x * 3)), tile="tile_pale")
    gallery('north_gallery', 5.0, 28.6, 0, 22, base=-.45, lamps=2, keep=lambda x, y, z: not (5 < x < 9 + .7 * math.sin(y * 3)), tile='tile_pale'); columns([(12.8, 24.6, -1.4, 4.0, True), (15.6, 21.0, -1.4, 3.0, True)], .42, 'basalt_pale', 'column_wet'); fallen(11.8, 20.2, .3, 3, .42, -.9, 'basalt_pale', 8)
    columns([(-20.8, 4.8, -1.4, 4.4, True), (-16.8, 6.4, -1.4, 3.0, True), (-22.4, -13.6, -1.4, 4.6, False), (-18.6, -14.8, -1.4, 2.6, True), (-12.0, -13.2, -1.4, 3.8, True), (-15.4, -20.4, -1.4, 4.6, False), (-11.2, -21.6, -1.4, 2.2, True), (-9.0, -29.4, -1.4, 3.6, True), (7.4, -20.0, -1.4, 2.8, True), (9.0, 3.0, -1.4, 3.2, True)], .42, "basalt_pale", "column_wet")
    fallen(-22.0, -17.6, .5, 4, .42, -.9, "basalt_pale", 2); fallen(5.6, -23.0, .9, 3, .42, -.95, "basalt_pale", 4); fallen(-10.4, -8.8, 2.6, 3, .40, -.95, "basalt_pale", 6)
    b = Build("sunk_roof")
    with b.at(-17.4, -26.0, -1.9, .3, rx=.08, ry=.04): n = len(b.f); roof(b, 9, 6.4, 0, 2.8, gable=1.3, lift=.5, tile="tile"); bite(b, n, lambda x, y, z: not (x > -15.6 + .5 * math.sin(y * 2) and y < -25.4))
    b.done()
    # lamp light on the water like snakes: three winding lines of drifting lotus lamps
    winding = lambda x0, y0, x1, y1, n, k: [(x0 + (x1 - x0) * i / n + math.sin(i * .9 + k) * .9, y0 + (y1 - y0) * i / n + math.cos(i * .9 + k) * .9) for i in range(n)]
    float_lamps(winding(7.6, -9.6, 26, 2.4, 15, 0), Z0, "glow_gold", .26, 1); float_lamps(winding(-9.0, -26, -8.6, -7.6, 12, 2), Z0, "glow_gold", .26, 2); float_lamps([p for p in winding(-24.6, -3, -9.6, 3.4, 9, 1) if not -23.6 < p[0] < -18], Z0, "glow_teal", .24, 3); float_lamps(winding(4.6, -34, 12.6, -17.6, 9, 1), Z0, "glow_gold", .26, 5)
    lotus(6.8, -15.6, Z0 + .02, 1.7, 16, 3, 1); lotus(-8.4, -16.0, Z0 + .02, 1.6, 14, 2, 2); lotus(13.2, 3.6, Z0 + .02, 1.3, 12, 2, 3); lotus(-9.4, 2.6, Z0 + .02, 1.2, 9, 1, 4); lotus(17.4, -17.0, Z0 + .02, 1.8, 16, 3, 5); lotus(1.4, -30.6, Z0 + .02, 1.6, 12, 2, 6); lotus(5.0, -26.4, Z0 + .02, 1.5, 13, 3, 7); lotus(-14.6, -17.4, Z0 + .02, 1.4, 12, 2, 8); lotus(-11.6, -11.0, Z0 + .02, 1.0, 8, 1, 9)
    ripples([(-20.8, 4.8, .44), (-16.8, 6.4, .44), (-22.4, -13.6, .44), (-18.6, -14.8, .44), (-12.0, -13.2, .44), (-15.4, -20.4, .44), (-11.2, -21.6, .44), (7.4, -20.0, .44), (11.1, -13.7, .8), (15.9, -11.6, .8), (18.9, -10.6, .8), (23.8, -9.0, .8), (26.2, -7.8, .8), (3.2, -25.0, .3), (-13.0, -15.4, .3), (-19.4, -9.0, .3), (9.6, -17.6, .3)], Z0, 3)
    chips = lambda x, y: math.hypot(x - AX, y - AY) > 7.6
    for poly, n, s in (([(-6, -19.6), (4, -19.6), (4, -11.4), (-6, -11.4)], 14, 3), ([(-14, 5.6), (11.4, 5.6), (11.4, 9), (-14, 9)], 16, 5), ([(11, -6.6), (17.4, -6.6), (17.4, 1.2), (11, 1.2)], 8, 6), ([(-2.6, -36), (.6, -36), (.6, -20), (-2.6, -20)], 0, 7)):
        if n: wear(poly, n, .024, s, fill="basalt", tuft="moss", chip="basalt_pale")


def fire_bowl(x, y, z):
    b = Build("fire_bowl")
    with b.at(x, y, z): b.lathe([(.34, 0), (.34, .12), (.16, .22), (.13, .75), (.36, .95), (.46, 1.12), (.38, 1.12)], "bronze", 12); flame(b, 0, 0, 1.05, .30, "glow_teal")
    return b.done()
