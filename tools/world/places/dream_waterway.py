"""旧梦归潮 / 黑水鳞湾: waterways that fork between garden islands, a gallery whose bays are curtains of falling water, two doors."""
from kit import *
from props_dream import *

SIZE, CENTRE, MOODS = (48, 30), (0, 0, 0), ("memory", "scales")
LIGHTS = {"memory": (((60, 0, -52), 2.6, (1.0, .74, .72)), ((.40, .50, .82), .75), .15),
          "scales": (((40, 0, -30), 1.7, (.58, .90, .86)), ((.045, .10, .11), 1.1), .85)}
Z0 = -.6
ANCHORS = {
    "spawn": (-5.0, -23.0, 80), "guide": (-6.8, -15.4, 320), "fight1": (.2, -1.6, 90), "story": (-.4, 4.2, 90), "event": (-13.0, -5.8, 160), "elite": (15.0, -2.6, 135),
    "rest": (16.3, 10.9, 60), "exit": (2.8, 6.2, 90), "spring": (2.2, -15.3, 40), "chest": (-13.6, 1.1, 300),
}
MOVED = {"chest": (-13.6, 1.6, 300), "rest": (16.3, 10.65, 60)}  # on the map, since the painting is done


def build():
    sky_card(memory=((.13, .18, .40), (.62, .40, .50), 0), scales=((.004, .022, .021), (.034, .150, .112), .3))
    pond = still_water(Z0, (.014, .040, .052), .36, 0, ripple=.10, rough=.09)
    scale_ripples("scales", (((-26, -12.0), (-19, -13.6), (-12, -11.6), (-6.4, -13.2), (-2.2, -9.0), (1.6, -6.6), (.6, -11.4), (4.6, -14.4), (10.4, -13.0), (15.4, -13.4), (18.6, -8.6), (22.4, -6.6), (27, -8.0)),
                             ((-9.4, 13.8), (-15.0, 12.6), (-20.6, 11.6), (-22.0, 6.6), (-20.2, 2.0), (-16.8, .4), (-12.6, -.2), (-8.6, .6), (-6.6, 4.4), (-5.6, 8.6), (-6.4, 13.0))), pond.data.materials[0].name)
    # south bank: a garden shore with a paved landing
    bank = wobble([(-13, -40), (-13.5, -20), (-12, -12.6), (-7, -10.6), (4.6, -10.8), (6.4, -14), (4.6, -18.2), (-.4, -20), (-1.2, -40)], .6, .8, 3); islet("bank", bank, .05, Z0)
    patch("bank_path", wobble([(-7.0, -40), (-3.4, -40), (-3.2, -22), (-1.6, -15.6), (.6, -13.8), (.8, -10.4), (-3.8, -10.4), (-4.4, -13.6), (-6.6, -20)], .35, .6, 4), .115, "stone.flag"); ground("landing_s", [(-4.0, -11.4), (.8, -11.4), (.8, -9.4), (-4.0, -9.4)], .14, 1.8, "stone_pale.slab")
    arch_bridge(-1.6, -7.2, Q, 5.0, 2.6, 1.05, .10)
    # middle island: the court where the ways divide
    court = wobble([(-7.4, -4.6), (7.0, -5.0), (7.4, 3.6), (6.6, 5.6), (-6.6, 5.6), (-7.8, 2)], .10, 1.2, 5); ground("court", court, .12, 2.4, "stone_pale.slab")
    patch("lawn_c", wobble([(-7.0, -4.2), (-4.6, -4.2), (-5.2, -.2), (-4.4, 2.6), (-5.6, 5.0), (-7.2, 1.6)], .35, .5, 7), .15, "moss"); patch("lawn_c2", wobble([(3.4, -4.6), (6.6, -4.6), (6.8, -2.8), (4.8, -3.0)], .3, .5, 9), .15, "moss")
    array(.2, -.4, .125, 2.7, "stone_dark", "stone_dark"); balustrade([(-3.2, -4.9), (-7.3, -4.7), (-7.4, -2.7)], .12, .8, "stone_pale", broken=(3,)); balustrade([(.2, -4.9), (6.9, -5.0), (7.2, -2.6)], .12, .8, "stone_pale", broken=(2,))

    # gallery of water curtains with the two doors, 留 and 行
    gallery("gallery", -2.6, 10.0, 0, 25, 2.6, .5, 3.1, 1.15, bays=9, lamps=2)
    c = lambda i: -2.6 - 12.5 + .3 + 24.4 * i / 9
    for i in range(9):
        if i not in (3, 6): curtain((c(i) + c(i + 1)) / 2, 8.35, Z0, 3.42, 24.4 / 9 - .3)
    for i, glow, turn in ((3, "glow_dawn", .25), (6, "glow_moon", 1.0)):
        x = (c(i) + c(i + 1)) / 2; ground("door_way", [(x - 1.25, 5.3), (x + 1.25, 5.3), (x + 1.25, 8.5), (x - 1.25, 8.5)], .18 + .16 * (i == 9), 1.6, "stone_pale.slab"); dream_door(x, 7.7, .18, 0, 2.3, 3.3, turn, glow=glow)
    ground("north", [(-20, 11.6), (12, 11.6), (12, 40), (-20, 40)], .1, 2, "stone.flag"); patch("north_lawn", wobble([(-19.6, 12), (11.6, 12), (11.6, 38), (-19.6, 38)], .5, .8, 8), .13, "moss")

    # west island: rain shelter, qin and an old flowering tree
    west = wobble([(-21, -8), (-13, -10), (-10, -7.4), (-9.8, -2), (-12, 2.4), (-17, 4), (-21.6, 1.6)], .7, .8, 6); islet("west", west, .10, Z0); plank_bridge(-8.9, -1.4, 0, 4.4, 1.7, .22)
    kiosk("shelter", -14.4, -2.8, 3.2, .08, rail=(2, 3)); qin(-14.4, -3.0, .26, .15); stones(along([(-10.9, -1.6), (-12.0, -4.6), (-13.2, -7.6)], .72), .13); stones(along([(-12.2, -1.3), (-13.2, .2)], .72), .13)
    tree(-18.6, -4.4, .1, 6.2, 2.5, "blossom", 3, .8); rockery(-19.6, -.8, .0, .8); stone_lantern(-11.6, -8.4, .1); pots([(-12.4, -.6), (-12.8, -.3)], .12, 3); banana(-16.6, -7.8, .1, seed=4)

    # east island: round court for the elite, wrapped by the tide
    ground("east", ngon(15.0, -2.4, 5.6, 56), .12, 2.4, "stone_pale.slab"); ground("east_rim", ngon(15.0, -2.4, 6.1, 56), -.05, 2.4, "stone.flag"); array(15.0, -2.4, .125, 4.6, "stone_dark", "stone_dark")
    arch_bridge(8.3, -1.6, 0, 4.4, 2.4, .8, .10); arc = lambda a0, a1, r=5.45: [(15 + r * math.cos(math.radians(a0 + (a1 - a0) * i / 7)), -2.4 + r * math.sin(math.radians(a0 + (a1 - a0) * i / 7))) for i in range(8)]
    balustrade(arc(-155, -75), .12, .8, "stone_pale", 1.2, broken=(3,)); balustrade(arc(-50, 55), .12, .8, "stone_pale", 1.2, broken=(1, 2, 6)); snake_pillar(10.9, 1.7, .1, 4.6, .36, material="stone_pale", seed=1); snake_pillar(18.6, 1.9, .1, 4.6, .36, material="stone_pale", seed=4)
    gallery("link", 15.0, 6.5, Q, 7.4, 2.2, .24, 2.7, 1.0, bays=2, rail=(-1, 1), lamps=1)
    # north-east island: the rest place by the boat steps
    ne = wobble([(11.6, 8.4), (20.6, 8.2), (22.4, 12), (20.8, 15.6), (21.2, 18.7), (11.8, 18.7)], .4, .8, 8); islet("ne", ne, .12, Z0); campfire(16.8, 12.0, .14); kiosk("ne_kiosk", 13.8, 13.8, 3.0, .10, rail=(2, 3)); tree(19.6, 14.4, .1, 5.6, 2.2, "blossom", 5); jars(12.4, 10.0, 2, 1, .14, False); rock(20.4, 9.6, 0, .8); stairs(21.4, 11.4, Q, 2.4, 3, .16, .22, .4)
    wupeng_boat(24.0, 9.6, Z0 + .05, Q + .3, 5.8)

    # spring: a rock lip spilling into a bowl on the south bank
    rockery(4.6, -13.4, -.1, .75); b = Build("bowl")
    with b.at(3.4, -13.6, .06): b.lathe([(1.0, 0), (1.15, .2), (1.2, .42), (1.0, .42), (.9, .25)], "stone_pale", 18); b.tube([(1.0, .15, 1.05), (.6, .05, 1.0), (.35, 0, .8), (.25, 0, .3)], [.10, .11, .12, .16], "foam", 8)
    b.done(); still_water(.40, (.08, .20, .22), .35, 0, ngon(3.4, -13.6, .98, 20))

    # frames of falling water receding into the forks, islets, drifting lamps
    fall_frame(17.4, -13.0, Z0, .12, 3.2); fall_frame(24.0, -8.4, Z0, -.15, 3.0, 4.0);
    fall_frame(-20.0, -14.6, Z0, .2, 3.2); fall_frame(-26.2, -6.4, Z0, -.1, 3.0, 4.0); fall_frame(9.0, -21.6, Z0, .1, 3.0, 3.6)
    for i, (x, y, r) in enumerate(((26.6, 1.6, 2.6), (12.4, -17.0, 1.7), (-24.8, 8.6, 3.2), (-16.0, -20.0, 2.0), (-28.0, -12.6, 2.6), (30.6, -3.0, 2.0))):
        islet(f"isle{i}", wobble(ngon(x, y, r, 12), .5, .7, i + 20), .0, Z0, slope=1.2, stones=0 if i == 2 else 3); rock(x + r * (-.6 if i == 2 else .5), y - r * .4, -.3, r * .32); shrub(x - .5, y + .3, .0, .5, seed=i); grass(scatter(ngon(x, y, r * .8, 10), 14, i), .0, .3)
        if i in (0, 2): tree(x, y, 0, 5.4, 2.1, "blossom", i + 3, .7)
        elif i != 1: bare_tree(x, y, 0, 4.4, i + 2, blossoms="blossom", dense=6)
    drift = lambda pts, k: [(x + .5 * math.sin(i * 1.7 + k), y + .5 * math.cos(i * 2.3 + k)) for i, (x, y) in enumerate(along(pts, 1.5))]
    float_lamps(drift([(28, 8), (22.4, 3), (21.6, -5), (15, -10.4), (8.8, -9), (8.6, -18), (4, -26)], 1), Z0, "glow_gold", .24, 1); float_lamps(drift([(-24, 4), (-22.6, -4), (-19, -11.4), (-11, -12), (-8.8, -7)], 2), Z0, "glow_rose", .24, 2); float_lamps(drift([(-9, 7), (9.8, 6.9)], 3), Z0, "glow_moon", .20, 3)
    wupeng_boat(8.6, -15.2, Z0 + .05, .9, 5.4)
    for i, (x, y) in enumerate(((10.6, -8.0), (-9.0, 4.0), (22.0, -1.6), (12.8, -13.6), (-15.6, -13.4), (3.6, -23.6), (27.4, -5.6))): lotus(x, y, Z0 + .02, 1.3 + .3 * (i % 3), 12 + i, 2 + i % 2, i)
    reeds([(5.4 + .4 * math.sin(i), -17.4 + .45 * i) for i in range(5)] + [(-13.6 + .4 * math.sin(i * 2), -17 - .6 * i) for i in range(12)] + [(-21.6 + .4 * math.sin(i * 2), -6 + .6 * i) for i in range(9)] + [(22.0 + .3 * math.sin(i * 2), 12.6 + .5 * i) for i in range(6)], -.9, 1.7, seed=2)

    # north garden behind the gallery and the far corners
    palace("far_hall", -9, 22.4, 12, 7, 0, .8, 3.3, 5, rise=2.6, lamps=False); palace("east_hall", 9.6, 21.6, 7.6, 6, 0, .6, 3.1, 3, rise=2.3, lamps=False, upper=.9); gallery("west_gallery", -23.0, 13.6, Q, 14, 2.4, .3, 2.8, 1.0, lamps=2); gallery("ne_gallery", 18.4, 19.4, 0, 14, 2.4, .3, 2.8, 1.0, lamps=2)
    tree(-15.6, 15.6, .1, 6, 2.3, "blossom", 8); tree(2.4, 15.2, .1, 5.6, 2.1, "blossom", 2); tree(-26.6, 18, -.2, 6, 2.3, "blossom", 7); willow(10.6, 14.0, .1, 5.6, seed=3); willow(-10.6, -19.4, .05, 5.6, seed=5); tree(-8.6, -26.4, .1, 6, 2.3, "blossom", 4); willow(4.8, -11.6, .1, 5.0, seed=8)
    pine(-2.4, 28.8, .1, 5.6, 4); pine(1.6, 29.6, .1, 4.6, 7); stone_lantern(-4.4, 29.4, .1); [rock(x, y, .0, r) for x, y, r in ((-1.0, 30.4, .9), (-.2, 31.0, .5), (.4, 28.2, .45), (-3.4, 27.9, .35))]; grass(scatter([(-5.6, 27.8), (4, 27.8), (4, 34), (-5.6, 34)], 70, 6), .12, .26)
    for i, (x, y) in enumerate(((-9.6, -14.4), (-11, -23), (-8.6, -12.2), (-1.4, -18.4), (6.0, -4.0), (-6.4, 4.6), (-5.6, -3.4), (-12.2, -9.0), (-19.8, 2.6), (12.6, 15.8), (18.0, 9.2), (-9.2, -29))): shrub(x, y, .1, .42 + .09 * (i % 4), seed=i)
    grass(scatter(bank, 170, 2, lambda x, y: inside(bank, x, y, 1.0)) + scatter(west, 80, 3, lambda x, y: inside(west, x, y, .9)) + scatter(ne, 50, 4, lambda x, y: inside(ne, x, y, .9)), .10, .26); lamp_stand(-4.8, -13.2, .1, 2.5); lamp_stand(6.4, 4.8, .12, 2.5); lamp_stand(-6.0, -24.4, .1, 2.5); stone_lantern(-8.8, -17.6, .1); stone_lantern(11.4, -6.0, .0, .9)
    dry = lambda x, y: inside(court, x, y, 1.0) and math.hypot(x - .2, y + .4) > 2.9; wear(court, 16, .124, 4, dry, fill="earth", tuft="moss", moss="moss", chip="stone_pale")
    for o in bpy.data.objects:
        if o.name.startswith("balustrade"): o.visible_glossy = False  # their mirror image reads as sunken rails
