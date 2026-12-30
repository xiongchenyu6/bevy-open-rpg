"""扬州夜市 灯市暗巷: over the canal bridge into the lantern fair, round the lantern tower, to the dark mirror alley."""
from kit import *
from props_capital import *

SIZE, CENTRE, MOODS = (48, 30), (0, 0, 0), ("fair",)
LIGHTS = {"fair": (((42, 0, -25), 1.0, (.40, .52, 1.0)), ((.07, .11, .27), 1.0), 0.5)}
ANCHORS = {  # x, y, facing in degrees (0 = +X), reach
    "spawn": (3.5, -23.5, 90), "guide": (6.8, -10.8, 200), "story": (-7.0, -8.8, -30), "market": (8.6, -4.0, -60), "event": (15.4, 8.2, 90),
    "chest": (10.8, 18.2, -90), "spring": (19.2, -10.4, 135), "exit": (27.0, 3.6, 0),
}
MOVED = {"chest": (10.8, 17.95, -90), "exit": (26.75, 3.6, 0), "market": (7.85, -4.5, -60)}  # on the map, since the painting is done


def build():
    metal(); quay, bank = -12.5, -19.0
    ground("town", [(-60, quay), (60, quay), (60, 60), (-60, 60)], 0, 2.6, "stone.flag"); ground("near_bank", [(-60, -60), (60, -60), (60, bank), (-60, bank)], 0, 2.6, "stone.flag")
    ground("quay_lip", [(-60, quay - .12), (60, quay - .12), (60, quay + .5), (-60, quay + .5)], .07, .3, "stone_pale.slab"); ground("bank_lip", [(-60, bank - .5), (60, bank - .5), (60, bank + .12), (-60, bank + .12)], .07, .3, "stone_pale.slab")
    water(-1.05)
    # the paved way: bridge, tower square, east to the gateway
    patch("way", [(1.6, quay), (5.4, quay), (5.4, 2.6), (40, 2.6), (40, 6.4), (5.4, 6.4), (2.6, 9.4), (-7.6, 9.4), (-9.6, 7), (-9.6, 1.5), (-7.4, -.6), (1.6, -.6)], .025, "stone_pale.slab")
    patch("near_way", [(1.6, -40), (5.4, -40), (5.4, bank), (1.6, bank)], .025, "stone_pale.slab")
    bridge(3.5, -15.75, Q, 9.0, 3.4, 1.5)
    lantern_tower(-3.2, 4.4)

    # north side: wine house, silk shop, the alley, a tea house
    shop("wine", 1.8, 16.2, 11.0, 6.6, 0, bays=5, kind="china", storeys=3, h1=3.3, h2=2.5, seed=1); shop("silk", -9.8, 16.6, 8.6, 6.4, 0, kind="cloth", seed=2, trim="wood")
    shop("tea", 22.8, 14.4, 8.4, 5.4, 0, bays=3, kind="china", storeys=1, seed=3, h1=3.0)
    # west side
    shop("lantern_shop", -18.2, -6.4, 8.4, 6.4, Q, kind="ware", seed=4); shop("apothecary", -18.6, 4.4, 9.6, 6.4, Q, kind="china", bays=3, seed=5, trim="wood", h1=3.4)
    for a in ((-19, 17, 8, 7, 0), (-29.5, -1, 9, 7, Q), (-29, 9.5, 8, 7, Q), (-14, 28, 9, 7, 0), (-3.6, 28.4, 9, 7, 0), (-24.6, 17, 8, 7, Q), (6, 28, 8, 6.5, 0)): house(f"far_{a[0]}", *a[:5], 3.4, 2.0)
    planter(-26.6, -6.8, 4.2, 2.8); bamboo(-26.4, -6.6, .2, n=16, h=5.6, seed=21); shrub(-25.2, -7.4, .2, seed=22); jars(-24.6, -3.4, 2, 2)
    # dark alley: tall party wall with small mirrors, a low wall on the open side
    plaster_wall([(8.4, 12.8), (8.4, 24.5)], 4.4, .4, "alley_wall"); plaster_wall([(13.8, 13.2), (13.8, 24.5)], 1.7, .3, "alley_low"); plaster_wall([(8.4, 24.5), (13.8, 24.5)], 2.8, .3, "alley_end")
    alley_mirrors(8.62, 13.6, 23.4, 9)
    cargo(9.6, 20.6, n=3); jars(12.4, 16.6, 2, 3, stack=False); baskets(12.6, 14.2, n=3, fills=(None, "cloth_pale")); tree(17, 21.5, h=6.2, crown=2.4, seed=3); bamboo(15.6, 17.2, n=12, h=5, seed=2); shrub(15.2, 14.6, seed=1); bamboo(18.6, 26, seed=4)

    # stalls
    booth(8.8, -1.8, 0, "fruit", 3.6, ("cloth_red", "cloth_pale"), seed=1); booth(13.2, -2.0, 0, "ware", 3.2, ("cloth_gold", "cloth_blue"), "gable", seed=2); booth(17.6, -1.6, 0, "cloth", 3.4, ("cloth_plum", "cloth_pale"), seed=3)
    booth(-12.2, -8.6, Q, "ware", 3.6, top="frame", seed=4); booth(-12.0, -4.2, Q, "china", 3.2, ("cloth_blue", "cloth_pale"), seed=5); booth(-12.4, 1.6, Q, "food", 3.2, ("cloth_green", "cloth_gold"), "gable", seed=6)
    booth(8.8, 10.4, 0, "ware", 3.4, top="frame", seed=7); booth(19.8, 9.2, 0, "food", 3.4, ("cloth_red", "cloth_gold"), seed=8)
    parasol(-3.6, -4.4, kind="fruit", seed=1); parasol(-6.6, -3.2, cloth="cloth_plum", kind="ware", seed=2); parasol(21.8, -1.2, cloth="cloth_gold", trim="cloth_red", kind="ware", seed=3)
    noodle_stove(9.6, -8.6, 0, 0); table(12.2, -7.6, rz=.1); table(14.6, -8.6, rz=-.2); table(9.4, -10.9, rz=.05); parasol(15.2, -7.0, r=1.6, h=2.8, trim="cloth_pale"); 
    notice_board(15.4, 10.0)

    # strings of lanterns over the street
    for i, (p, q, n) in enumerate((((-13.6, -2, 5.2), (.3, -8.8, 4.0), 11), ((.3, -8.8, 4.6), (7.0, 1.4, 5.4), 8), ((7.0, 1.4, 5.6), (22.6, .6, 5.6), 11), ((7, 1.4, 5.2), (6.4, 12, 6), 8), ((-13.8, 5, 5.6), (-5.2, 5.4, 7.2), 7), ((-1.2, 3.8, 7.4), (7, 1.4, 5.8), 7), ((-1.4, 5.2, 6), (3, 12.6, 6.4), 7), ((12.4, -6.2, 4.8), (22.6, .6, 5.4), 9))): lantern_string(p, q, n, seed=i)
    lantern_string((.3, -8.8, 4.7), (12.4, -6.2, 5.3), 9, .4, seed=8); lantern_gate(3.5, -8.8, 0); lantern_mast(7.0, 1.4, rz=.2, seed=2); lantern_mast(12.4, -6.2, h=5.4, rz=-.3, seed=3); lantern_mast(22.6, .6, rz=.6, seed=4)
    paifang(24.6, 4.5, Q)

    # quay, boats, near bank
    cargo(-9.8, -11.0); cargo(-5.4, -11.2, n=3); cart(-3.0, -10.8, rz=.3, load="jars"); jars(-13.4, -11.4, 3, 1)
    landing(-7.2, quay)
    covered_boat(-12.3, -14.5, -1.0, .05); covered_boat(-3.2, -17.0, -1.0, -.08, 5.8); covered_boat(11.4, -14.4, -1.0, .06); river_lanterns([(6.8 + .9 * i, -16.4 - .8 * math.sin(i * 1.9), i) for i in range(9)] + [(-14 + 1.3 * i, -17.4 + .7 * math.sin(i * 2.3), i) for i in range(5)], -1.03)
    lotus(17.2, -17.4, -1.04, 1.6, 18, 3, 1); lotus(-17.6, -14.2, -1.04, 1.2, 10, 1, 2)
    windlass_well(18.0, -9.0); pots([(13.0, -11.6), (13.6, -11.8)], seed=8); willow(15.4, -20.8, seed=5, h=5); willow(-13.6, -20.4, seed=3)
    house("boat_house", -7.0, -25.4, 7.6, 5.4, 0, 2.7, 1.5, door=.8); house("far_e", 33.4, -10.6, 7.4, 6, 0, 2.9, 1.6); house("near_e", 14.4, -27.0, 6.6, 4.6, 0, 2.5, 1.3)
    booth(9.6, -21.6, Q * 0, "fruit", 3.0, ("cloth_blue", "cloth_gold"), seed=9); lamp_post(6.2, -24.0); lamp_post(.3, -28.4); glow(1.6, -25.5, 3, 60); glow(3.4, -29.5, 3, 60); cargo(-1.2, -21.4, n=3); pots([(-3.5, -28.6), (-5.4, -28.7), (.7, -26.6)]); jars(-2.0, -24.6, 2, 2)
    booth(-8.6, -5.2, Q * 0, "ware", 3.2, ("cloth_red", "cloth_gold"), "gable", seed=10); booth(27.4, 9.6, 0, "cloth", 3.2, ("cloth_blue", "cloth_pale"), seed=11); booth(24.2, -4.8, Q * 0, "china", 3.2, ("cloth_red", "cloth_pale"), seed=12)
    mat_wares(-1.4, -5.8, .15, "china", "cloth_blue", 1); mat_wares(12.0, 8.6, -.1, "ware", "cloth_plum", 2, 2.0); mat_wares(20.6, -5.6, .2, "china", "cloth_green", 3)
    lantern_string((26, 1.6, 5.2), (32, 1.4, 5), 5, seed=12); lantern_string((26, 7.6, 5.2), (22.6, .6, 5), 7, seed=14); lantern_string((.6, -20.4, 4.4), (6.4, -20.6, 4.4), 6, .5, seed=13); lantern_mast(6.4, -20.6, h=5, tiers=2, seed=6); lantern_mast(.6, -20.4, h=5, tiers=2, seed=7)
    pinwheels(5.6, -5.0); mat_wares(3.0, 10.8, .1, "ware", "cloth_red", 5, 2.2); booth(28.4, -2.2, 0, "fruit", 3.0, ("cloth_gold", "cloth_red"), seed=13); mat_wares(-9.4, 8.6, .4, "china", "cloth_blue", 6)
    cart(.1, -25.8, rz=1.3); shrub(20.6, -11.6, seed=7); lamp_post(20.6, -9.0)
    planter(-1.7, -28.2, 2.4, 2.8); tree(-1.8, -28.2, .2, h=4.6, crown=1.7, leaf="blossom", seed=2); boulders(-2.3, -27.3, .2, .3, 8); shrub(-1.0, -29.0, .2, .4, seed=4)
    for i, (x, y) in enumerate(((25.4, -10.8), (16.0, -11.6), (-15.0, -1.2), (5.0, 11.9), (-4.8, 12.2), (24.4, 10.6))): shrub(x, y, r_=.42, seed=i)
    pots([(-5.2, 12.0), (-3.4, 11.9), (7.6, 12.0), (-14.0, -.6), (-13.9, .0), (26.4, 11.0), (18.4, 11.2)], seed=3)
