"""心渊外台 / 圣姑旧阵: a round spirit terrace standing in still water, Nuwa's stele over it, a ring of water, a half-broken life-line circle."""
from kit import *
from props_dream import *

SIZE, CENTRE, MOODS = (48, 30), (0, 0, 0), ("mirror", "lifeline")
LIGHTS = {"mirror": (((46, 0, -42), 2.7, (.80, .90, 1.0)), ((.34, .46, .62), .75), .1),
          "lifeline": (((64, 0, 66), 1.25, (1.0, .46, .24)), ((.15, .13, .26), .95), .42)}
X, Y, H, Z0 = -1.0, 1.0, 1.0, -.45
P = lambda a, r: (X + r * math.cos(math.radians(a)), Y + r * math.sin(math.radians(a)))
ANCHORS = {
    "spawn": (-1.0, -21.0, 90), "guide": (1.6, -14.6, 160), "elite": (X, Y, 315), "story": (*P(135, 7.6), 135), "market": (-17.2, -.6, 90), "rest": (15.2, -.4, 60),
    "puzzle1": (*P(196, 8.9), 135), "puzzle2": (*P(64, 9.2), 135), "puzzle3": (*P(-24, 8.9), 135), "exit": (-1.0, 16.0, 90), "spring": (-19.8, -2.6, 180), "chest": (18.3, -4.5, 135),
}
MOVED = {"elite": (-8.8, 2.5, 315)}  # on the map, since the painting is done


def build():
    sky_card(mirror=((.15, .25, .37), (.58, .68, .78), .9), lifeline=((.06, .05, .13), (.50, .20, .14), .6))
    by_mood("glow_moon", lifeline=((1.0, .15, .012), 1.5)); [mood_light("lifeline", *P(a, 3.6), H + .7, 80, (1.0, .27, .05), .5) for a in (100, 145, 190, 235, 40, 80, 10)]; by_mood("glow_white", lifeline=((.75, .85, 1.0), 4.0)); by_mood("rockface", lifeline=((.15, .12, .13), 0)); by_mood("boulder", lifeline=((.145, .118, .128), 0)); by_mood("needle_dark", lifeline=((.036, .050, .030), 0)); by_mood("needle", lifeline=((.082, .116, .052), 0)); by_mood("needle_pale", lifeline=((.165, .180, .070), 0))
    bed(-1.5, "basalt_pale.slab"); still_water(Z0, (.045, .105, .125), .44, .30, ripple=.02)
    # the terrace: outer walk with a stretch fallen away, ring of water, inner disc
    broken = lambda a: 11.2 - (0 if not -64 < (math.degrees(a) + 180) % 360 - 180 < -33 else 1.7 + 1.0 * math.sin(a * 23) + .5 * math.sin(a * 41))
    annulus("walk", X, Y, 6.5, broken, H, 3); annulus("walk_foot", X, Y, 6.5, lambda a: broken(a) + .55, H - .5, 3, "basalt_pale", "basalt_pale.block"); annulus("walk_curb", X, Y, 6.4, 6.75, H + .05, 2, "jade", "jade")
    ground("disc", ngon(X, Y, 5.2, 72), H, 3, "marble.slab", "basalt_pale.block"); annulus("disc_curb", X, Y, 4.95, 5.25, H + .05, 2, "jade", "jade"); still_water(H - .28, (.05, .13, .16), .5, 0, ngon(X, Y, 6.5, 72))
    for a in (0, 90, 180, 270):
        b = Build("slab_bridge")
        with b.at(X, Y, 0, math.radians(a)): b.box(4.9, -.95, H - .16, 6.85, .95, H + .075, "marble"); [b.box(5.0, q * .95 - .09, H + .05, 6.75, q * .95 + .09, H + .22, "jade") for q in (-1, 1)]
        b.done(walk=True, block=False)
    array(X, Y, H + .012, 4.55, "glow_moon", "basalt", (math.radians(262), math.radians(262 + 128))); life_line(X, Y, H)
    rubble(*P(-49, 11.6), 40, 2.2, Z0 - .4, 1.1, "marble", "basalt_pale", 5, .55); rubble(*P(-56, 9.2), 9, .7, H, .3, "marble", "basalt_pale", 6, .28)

    # stele, its half-circle of columns, offerings
    nuwa(*P(135, 9.7), H, 7.4, math.pi / 4); small_lamps([(*P(135 + d, 8.6 - .02 * abs(d)), H) for d in (-17, -14.5, -12, -9, 9, 12, 14, 17)], every=2); b = Build("burner")
    with b.at(*P(124, 8.2), H): b.lathe([(.30, .25), (.42, .45), (.40, .70), (.46, .78), (.38, .78)], "bronze", 14); [b.tube([(math.cos(a) * .3, math.sin(a) * .3, .3), (math.cos(a) * .36, math.sin(a) * .36, 0)], .06, "bronze", 6) for a in (.3, 2.4, 4.5)]; [b.tube([(.12 * k, .05, .75), (.13 * k, .05, 1.15)], .012, "cloth_red", 4) for k in (-1, 0, 1)]
    b.done()
    for a, h, br in ((168, 5.0, True), (154, 6.0, False), (117, 6.0, False), (103, 3.4, True)): snake_pillar(*P(a, 10.3), H, h, .40, material="marble", snake="jade", broken=br, seed=a)
    rail = lambda a0, a1: [P(a0 + (a1 - a0) * i / max(1, round(abs(a1 - a0) / 9)), 11.0) for i in range(round(abs(a1 - a0) / 9) + 1)]
    for a0, a1, br in ((12, 76, (3,)), (190, 256, (4,)), (284, 294, ()), (-31, -12, (1,))): balustrade(rail(a0, a1), H, .8, "marble", 1.7, br)
    for name, kind in (("puzzle1", 0), ("puzzle2", 1), ("puzzle3", 2)): ax, ay = ANCHORS[name][:2]; soul_lamp(ax - .78, ay + .78, H, kind)

    # stairs and the outer landings
    for a, x, y, rz in ((270, X, Y - 11.1, 0), (90, X, Y + 11.1, math.pi), (180, X - 11.1, Y, -Q), (0, X + 11.1, Y, Q)):
        stairs(x, y, rz, 4.0, 6, H, .163, .36); b = Build("stair_side")
        with b.at(x, y, 0, rz):
            for q in (-1, 1): b.add([(q * 2.2 + e, yy, zz) for e in (-.2, .2) for yy, zz in ((.2, -1.4), (.2, H + .12), (-2.3, .16), (-2.3, -1.4))], [(0, 1, 2, 3), (7, 6, 5, 4), (1, 5, 6, 2), (2, 6, 7, 3), (0, 4, 5, 1)], "marble")
        b.done()
    ground("south", [(-5.6, -19.4), (3.6, -19.4), (3.6, -12.0), (-5.6, -12.0)], .01, 3, "marble.slab", "basalt_pale.block"); causeway("way_s", X, -38, X, -19.4, 3.2, broken=(3, 8)); balustrade([(-2.7, -19.3), (-5.5, -19.3), (-5.5, -12.1), (-3.6, -12.1)], .02, broken=(2,)); balustrade([(.7, -19.3), (3.5, -19.3), (3.5, -12.1), (1.6, -12.1)], .02, broken=(4,))
    ground("north", [(-5.6, 14.0), (3.6, 14.0), (3.6, 40), (-5.6, 40)], .01, 3, "marble.slab", "basalt_pale.block"); paifang("gate", X, 18.4, 0, 4.2, 5.4); balustrade([(3.5, 14.2), (3.5, 30)], .02, broken=(5,)); balustrade([(-5.5, 14.2), (-5.5, 30)], .02); lamp_stand(2.6, 15.2, 0, 2.5); lamp_stand(-4.8, 15.2, 0, 2.5, math.pi)
    b = Build("way_band")  # a darker strip down the middle of the road out, kerbed with jade, with carved round stones let in
    b.box(X - 1.25, 14.5, -.2, X + 1.25, 40, .028, "basalt_pale.slab"); [b.box(X + q * 1.33 - .08, 14.5, -.2, X + q * 1.33 + .08, 40, .045, "jade") for q in (-1, 1)]
    for yy in (21.8, 25.4, 29.0):
        with b.at(X, yy, .03): ring(b, 0, .95, .004, "marble"); ring(b, .72, .80, .010, "jade"); ring(b, .28, .36, .010, "jade"); [b.box(math.cos(a) * .54 - .07, math.sin(a) * .54 - .07, 0, math.cos(a) * .54 + .07, math.sin(a) * .54 + .07, .011, "jade") for a in (k * math.tau / 8 for k in range(8))]
    b.done(walk=True, block=False)
    for q, yy, h, br in ((-1, 22.4, 4.6, False), (1, 22.4, 2.6, True), (-1, 28.4, 3.2, True), (1, 28.4, 4.6, False)): snake_pillar(X + q * 3.5, yy, 0, h, .38, material="marble", snake="jade", broken=br, seed=int(yy + q))
    lamp_stand(X + 3.5, 25.4, 0, 2.5); lamp_stand(X - 3.5, 25.4, 0, 2.5, math.pi); fallen(X + 1.9, 24.0, 1.1, 2, .36, 0, "marble", 9); rubble(X + 3.0, 21.2, 18, .7, 0, .5, "marble", "basalt_pale", 11, .3)
    west = [(-14.0, -4.8), (-14.0, 5.8), (-22.6, 5.8), (-22.6, -5.4), (-17, -6.0)]; ground("west", wobble(west, .12, 1.4, 3), .01, 3, "stone_pale.slab", "basalt_pale.block")
    stall(-17.2, 2.4, cloth="cloth_blue"); jars(-20.6, 3.8, 2, 2); baskets(-14.9, 3.0, n=3); banner(-19.8, 1.4, h=4.2, cloth="cloth_red"); cargo(-15.6, 4.2, n=2)
    east = [(12.0, -6.6), (20.4, -6.8), (21.4, 0), (20.2, 6.2), (12.0, 6.0)]; ground("east", wobble(east, .12, 1.4, 4), .01, 3, "stone_pale.slab", "basalt_pale.block"); campfire(16.6, 1.0); kiosk("east_kiosk", 18.2, 4.0, 3.2, 0, keep=lambda x, y, z: not (x > 18.4 and y < 4.2 + .4 * math.sin(x * 3)), rail=(2, 3)); lamp_stand(12.8, 4.8, 0, 2.5); fallen(13.4, -5.4, .1, 3, .36, 0, "marble", 3); tablet(20.2, -3.0, 0, 2.2, .3, 1.0, "marble", "basalt_pale")
    # spring: water running from the cliff into a basin on the west landing
    peak(-25.0, -1.2, -1.2, 9.5, 3.4, 3); rock_spring(-22.35, -2.7, .46, 3.1, Q); b = Build("basin")
    with b.at(-21.7, -2.7, 0): lotus_basin(b, .96, .54, "jade_pale", "jade", 10); splash(b, .62, .02, .45, 1.2)
    b.done(); still_water(.44, (.08, .24, .26), .35, 0, ngon(-21.7, -2.7, .84, 20)); shrub(-22.5, -4.3, .0, .42, seed=4); shrub(-22.7, -1.0, .0, .5, seed=6)

    # limestone pillars standing in the mirror, falls, islets, half-sunk ring stones
    for i, (x, y, h, r) in enumerate(((-20.4, 11.8, 9, 3.4), (-13.6, 16.8, 7.5, 2.6), (10.0, 17.6, 10, 3.2), (17.6, 13.6, 8, 3.0), (26.4, 3.8, 6, 2.6), (-29.4, -10.6, 7, 2.8), (24.0, 14.6, 11, 3.6))): peak(x, y, -1.2, h, r, i + 11)
    for i, (x, y, r) in enumerate(((-13.0, -15.4, 2.2), (-20.0, -14.6, 2.6), (12.6, -13.6, 2.6), (22.6, -12.0, 2.2), (6.0, -25.0, 2.4), (-11.0, -26, 2.6))):
        islet(f"isle{i}", wobble(ngon(x, y, r, 12), .5, .7, i + 40), .0, Z0, slope=1.3, stones=3); pine(x, y, -.05, 3.7 + .4 * (i % 3), i); [rock(x + r * .6 * math.cos(i + k * 2), y + r * .6 * math.sin(i + k * 2), -.30, r * .24) for k in (0, 1)]; grass(scatter(ngon(x, y, r * .86, 10), 56, i), 0, .24); grass(scatter(ngon(x, y, r * .8, 10), 14, i + 9), 0, .3, "leaf_pale")
    b = Build("ring_stone")  # an older, greater circle lying under the water
    for i in range(26):
        a = 200 + i * 10.5
        if i % 7 in (2, 5): continue
        with b.at(*P(a, 16.6 + .3 * math.sin(i * 2.7)), -.75 + .12 * math.sin(i * 1.7), math.radians(a) + Q, rx=.07 * math.sin(i * 3)): b.box(-1.25, -.55, -.4, 1.25, .55, .42, "marble")
    b.done(); columns([(9.6, -9.0, -1.2, 3.2, True), (-10.2, -8.8, -1.2, 2.6, True), (18.8, -10.4, -1.2, 4.2, False), (-8.6, -20.6, -1.2, 3.0, True), (9.4, 12.6, -1.2, 3.4, True), (27.2, -4.6, -1.2, 3.0, True)], .42, "marble", "column_wet"); fallen(8.2, -16.0, .7, 4, .42, -.65, "marble", 7); fallen(-16.4, -10.6, 2.6, 3, .42, -.65, "marble", 8)
    float_lamps([(5.6 + 1.6 * i, -12.6 + 1.1 * math.sin(i * 1.3) + .5 * i) for i in range(9)] + [(-7.4 - 1.5 * i, -13.0 + 1.2 * math.sin(i * 1.4) + .4 * i) for i in range(8)] + [(8.8 + 1.2 * i, 8.8 + .8 * math.sin(i * 2)) for i in range(5)], Z0, "glow_gold", .22, 2)
    for i, (x, y) in enumerate(((5.6, -13.8), (-8.2, -11.4), (16.6, -14.6), (-15.2, -18.4), (12.0, 9.6), (-10.6, 12.4), (24.4, -7.6), (4.8, -30))): lotus(x, y, Z0 + .02, 1.2 + .3 * (i % 3), 12 + i, 2 + i % 2, i)
    for poly, n, s, z in (([(-5.4, -19), (3.4, -19), (3.4, -12.2), (-5.4, -12.2)], 14, 3, .012), (west, 14, 5, .012), (east, 14, 6, .012)): wear(poly, n, z, s, lambda x, y: math.hypot(x - 16.6, y - 1.0) > 2.9, fill="earth", tuft="moss", moss="moss", chip="marble")
    road = [(-5.4, 14.2), (3.4, 14.2), (3.4, 36), (-5.4, 36)]; wear(road, 30, .012, 9, lambda x, y: abs(x - X) > 2.0 and math.hypot(x - X, y - 16) > 1.6, fill="earth", tuft="moss", moss="moss", chip="marble")
    ring_ = lambda x, y: 6.9 < math.hypot(x - X, y - Y) < 9.4 and not -70 < math.degrees(math.atan2(y - Y, x - X)) < -28; wear([(-13, -11), (11, -11), (11, 13), (-13, 13)], 26, H + .002, 8, ring_, holes=False, moss="moss", chip="marble")


def life_line(x, y, z):
    """Red cord running round the disc from post to post; on the broken side it has snapped and lies on the stones."""
    b, r = Build("life_line"), random.Random(3)
    for q in range(4):
        angles = [q * 90 + 17 + i * 18.7 for i in range(4)]; pts = [(x + 4.92 * math.cos(math.radians(a)), y + 4.92 * math.sin(math.radians(a))) for a in angles]; torn = q == 3 or (q == 0)
        for i, (px, py) in enumerate(pts):
            h = .95 if not (torn and i % 2) else .55
            with b.at(px, py, z): b.lathe([(.13, 0), (.13, .08), (.07, .12), (.06, h), (.10, h + .03), (.02, h + .15)], "bronze", 8)
        for (ax, ay), (cx, cy) in zip(pts, pts[1:]):
            if torn and r.random() < .7:
                b.tube([(ax, ay, z + .8), (ax + (cx - ax) * .15, ay + (cy - ay) * .15, z + .3), (ax + (cx - ax) * .3, ay + (cy - ay) * .3, z + .03), (ax + (cx - ax) * .55 - .2, ay + (cy - ay) * .55 + .2, z + .03)], .028, "cloth_red", 5); continue
            for hh, sag in ((.85, .16), (.55, .10)): b.tube([(ax + (cx - ax) * t, ay + (cy - ay) * t, z + hh - sag * math.sin(math.pi * t)) for t in (0, .2, .4, .6, .8, 1)], .026, "cloth_red", 5)
            with b.at((ax + cx) / 2, (ay + cy) / 2, z + .60): b.lathe([(.05, -.05), (.07, .02), (.02, .09)], "gold", 8)
    b.done(block=False)
