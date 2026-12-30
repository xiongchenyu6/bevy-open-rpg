"""荒寺石阶: a cracked stair climbs out of the forest to a temple terrace; a jade Buddha between a golden fire and a green one."""
from props_river import *

SIZE, CENTRE, MOODS = (48, 30), (0, 0, 0), ("twofires",)
LIGHTS = {"twofires": (((58, 0, -34), 2.3, (.68, .76, 1.0)), ((.36, .40, .58), 1.05), .95)}
ANCHORS = {
    "spawn": (-1.6, -20.4, 90), "guide": (3.2, -15.0, 200), "fight1": (-2.2, -10.4, 90), "fight2": (6.6, 5.2, 180), "event": (-2.0, 5.6, 90), "spring": (-9.2, -2.2, 90), "chest": (17.0, -8.4, 180), "exit": (16.8, 13.0, 0), "rest": (11.6, -12.6, 270),
}
MOVED = {"spawn": (-1.6, -20.4, 120)}  # on the map, since the painting is done
UP = 3.0
PALETTE.update({"grass": ((.055, .088, .036), .95)})


def ease(a, b, v):
    t = max(0.0, min(1.0, (v - a) / (b - a))); return t * t * (3 - 2 * t)


def build():
    rock_skin("cliff", PALETTE["stone_dark"][0]); rock_skin("boulder", [v * .85 for v in PALETTE["stone"][0]]); bank("forest", "humus", "grass", -9, .3, "humus", .50)

    def h(x, y):
        z = .16 * noise.noise(Vector((x * .22, y * .22, 1))) + .06 * noise.noise(Vector((x * .9, y * .9, 4))) - 1.1 * ease(5.5, 11, x) - 4.6 * ease(17, 33, x - .25 * y) + 4.2 * ease(12.5, 22, -x) * ease(-26, -12, y) - 1.0 * ease(16, 26, -y)
        if y > 1.0 and -15.5 < x < 17.5: z = min(z, 0) if y < 17 else z
        return z + (UP + 1.2) * ease(16.5, 19.5, y) * (1 - ease(17, 22, x)) + (UP + 1.0) * ease(15.8, 17.3, x) * ease(8.6, 10.6, y) * (1 - ease(24, 32, x))
    field("hill", (-27, -31, 27, 33), h, "forest", .42); g = lambda x, y: (x, y, h(x, y)); top = lambda x, y: UP

    # the terrace, its wall and the stair
    moss = [(-12.8, 3.6, 2.0, .9, 0), (-9.6, 12.6, 1.4, 1.2, .3), (5.8, 7.4, 1.2, .6, .1), (12.6, 3.5, 2.2, .7, 0), (3.6, 15.0, 1.5, 1.5, 0), (-5.6, 3.3, 1.0, .5, 0), (9.6, 8.7, 1.5, .5, 0), (-14.4, 9.2, .8, 2.0, 0), (.6, 4.2, 1.3, .6, .5), (-10.6, 7.4, .9, 1.4, .2), (15.0, 8.2, 1.0, 1.6, 0)]
    paved("terrace", [(-15.6, 2), (-5.4, 2), (-5.4, 2.6), (1.4, 2.6), (1.4, 2), (13.6, 2), (17.6, 5.2), (17.6, 19), (-15.6, 19)], UP, 4.6, 3, (1.7, 1.05), 0, [(moss, "flag_moss"), ([(-7.0, 9.4, 1.6, 1.4, .3), (3.0, 9.4, 1.7, 1.4, 1.0)], "flag_soot")])
    ground("terrace_lip", [(-15.75, 1.85), (-5.2, 1.85), (-5.2, 2.5), (-15.75, 2.5)], UP + .06, .32, "stone_pale.slab"); ground("terrace_lip", [(1.2, 1.85), (13.65, 1.85), (13.9, 2.5), (1.2, 2.5)], UP + .06, .32, "stone_pale.slab")
    stone_flight(-2, -4.4, .02, UP / 2, 6.0, seed=1, cheeks=False); ground("landing", [(-5.4, -1.2), (1.4, -1.2), (1.4, .2), (-5.4, .2)], UP / 2, 2, "stone_pale.slab"); stone_flight(-2, .0, UP / 2, UP, 6.0, run=.30, seed=2, cheeks=False)
    for q in (-1, 1):  # stepped side walls of the stair
        b = Build("stair_wall"); x0 = -2 + q * 3.35; [b.box(x0 - .34, y0, -.6, x0 + .34, y1, zz, "stone.block") or b.box(x0 - .42, y0 - .04, zz, x0 + .42, y1 + .04, zz + .13, "stone_pale") for y0, y1, zz in ((-4.8, -3.2, .75), (-3.2, -1.3, 1.45), (-1.3, .5, 2.1), (.5, 2.4, 3.1))]; b.done(); stone_lantern(x0, -4.0, .88, .95); stone_lantern(x0, 1.9, 3.22, .95)

    # Buddha, the two fires, the broken seal
    buddha(-2.0, 11.6, UP, .62); seal(-2.0, 7.0, UP + .0, 2.3); fire_basin(-7.0, 9.6, UP, "fire_gold", 2.0, 1, 1.15); fire_basin(3.0, 9.6, UP, "fire_green", 2.2, 2, 1.15)
    b = Build("altar"); b.box(-3.3, 9.0 - .1, UP, -.7, 9.6 - .1, UP + .62, "stone.block"); b.box(-3.45, 8.8, UP + .62, -.55, 9.6, UP + .74, "stone_pale")
    for i in range(3):
        with b.at(-2.9 + .9 * i, 9.2, UP + .74): b.lathe([(.13, 0), (.15, .05), (.27, .20), (.30, .30), (.26, .30), (.20, .16)], "bronze", 16)
    b.done(); glow(-7.0, 9.4, UP + 2.4, (1.0, .58, .20), 900, 1.2); glow(3.0, 9.4, UP + 2.4, (.20, 1.0, .34), 900, 1.2); glow(-2.0, 7.0, UP + .5, (.3, 1, .4), 60)
    # ruined hall to the east: column bases, fallen roof timbers, tiles
    podium("ruin", 11.2, 14.0, 9.6, 6.6, UP + .28, 0, steps=(), top="stone_pale.slab")
    for i, (x, y, hh, fall) in enumerate(((7.4, 11.4, 2.6, 0), (10.0, 11.4, 1.2, 0), (12.6, 11.4, 3.0, 0), (15.2, 11.4, .9, 0), (7.4, 14.2, 3.2, 0), (7.4, 16.8, 2.0, 0), (10.4, 16.8, 3.3, 0), (13.4, 16.8, 1.4, 0), (4.4, 13.0, 2.8, 1))): pillar(x, y, UP + (.28 if not fall else 0), hh, bool(fall), -.7, .30, i, "lacquer" if not fall else "stone_pale")
    b = Build("fallen_roof"); [b.beam((8.6 + .5 * i, 12.4 + .5 * (i % 3), UP + .5), (12.0 + .45 * i, 15.6 - .7 * (i % 2), UP + .75 + .5 * (i % 3)), .20, .22, "wood_dark" if i % 2 else "wood") for i in range(6)]; b.beam((7.4, 14.2, UP + 3.5), (10.6, 16.6, UP + 1.6), .22, .26, "lacquer")
    b.done(); fallen_roof(13.0, 15.2, UP + 1.05, .5, 4.2, 2.8, .40, .08, 3)
    r = random.Random(3); b = Build("rubble"); [b.box(x - s, y - s * .6, UP, x + s, y + s * .6, UP + s * .55, "tile" if i % 2 else "stone") for i, (x, y, s) in enumerate((r.uniform(5.4, 16.4), r.uniform(8.6, 10.6), r.uniform(.08, .22)) for i in range(34))]; b.done(block=False)
    paifang(-1.7, -17.4, 0, 4.6, 3.8, h(-1.7, -17.4) - .05); ivy([(1.35, y) for y in (-3.4, -1.8, -.2)], 2.2, 1.7, (1, 0), 3)
    # monks' pagodas in the lower grove
    for i, (x, y, t, s, br) in enumerate(((9.0, -5.0, 3, 1.15, 0), (12.6, -3.6, 4, 1.25, 0), (16.6, -4.6, 3, 1.1, 0), (8.6, -10.2, 3, .95, 1), (15.4, -10.8, 3, 1.05, 0), (20.0, -7.6, 4, 1.2, 0), (12.4, -15.6, 3, .9, 1), (19.4, -12.8, 3, 1.0, 0))): stupa(x, y, h(x, y) - .02, t, s, r.uniform(-.25, .25), bool(br))
    campfire(12.6, -11.4, h(12.6, -11.4)); trail([(-1.8, -30), (-1.6, -20), (-2.6, -13), (-2, -5)], 2.8, h, "humus", seed=1); trail([(-1, -9.6), (4, -9), (9.4, -7.6), (13.4, -7.4), (18, -8.8)], 1.5, h, "humus", seed=2); trail([(17.6, 13), (22, 13.4), (30, 16)], 2.4, lambda x, y: UP if x < 17.65 else h(x, y), "humus", seed=3)
    for line, k in ((((-1.8, -24), (-1.6, -19), (-2.6, -13), (-2, -5.2)), 1), (((0, -9.4), (4, -9), (9.4, -7.6), (12.6, -7.6)), 2), (((10.6, -8.2), (11.4, -9.6), (11.2, -11.4)), 3)):
        pts = [p for i, (x, y) in enumerate(along(line, 1.0)) if (i * 5 + k) % 7 for p in ([(x + r.uniform(-.7, -.4), y), (x + r.uniform(.45, .75), y + .35)] if k == 1 else [(x, y)])]; treads(pts, h, .50 if k == 1 else .42, k, ("stone_moss", "stone", "stone", "stone_dark"))
    # spring from a dragon spout in the terrace wall
    b = Build("spout"); x, y = -9.2, 1.95; b.box(x - .55, y - .35, .55, x + .55, y + .1, 1.75, "stone_pale"); b.tube([(x, y - .3, 1.25), (x, y - .75, 1.22)], [.20, .15], "stone", 8); b.tube([(x, y - .72, 1.16), (x, y - .92, .98), (x, y - 1.0, .72), (x, y - 1.02, .48)], [.05, .055, .065, .09], "splash", 8); [b.tube([(x + math.cos(a * math.tau / 24) * q, y - 1.02 + math.sin(a * math.tau / 24) * q, .484) for a in range(25)], .013, "splash", 4) for q in (.20, .36, .54)]; b.box(x - 1.35, y - 2.1, -.2, x + 1.35, y - .1, .46, "stone_pale"); b.done(); b = Build("water_basin"); b.box(x - 1.12, y - 1.86, .47, x + 1.12, y - .36, .475, "pool"); b.done(block=False)
    for i, (x, y, s, rot) in enumerate(((-6.6, -6.6, .95, 0), (2.6, -6.6, .95, 0), (-6.4, -12.0, .9, 0), (2.4, -12.8, .9, 0), (-4.6, -18, .9, 0))): stone_lantern(x, y, h(x, y), s)
    stone_lantern(10.8, 3.6, UP, 1.15)
    mud_wall([(17.4, 5.6), (17.4, 10.2)], 1.5, .5, UP, 7, .2, (2,)); banner(-11.8, 4.0, UP, 4.6, "cloth_red", -.4); banner(-13.4, 9.6, UP, 4.6, "cloth_pale", -.4); [pillar(17.0, yy, UP, 2.6, False, 0, .30, int(yy)) for yy in (11.2, 14.8)]

    # rock and forest around it
    crag([(-7.0, 17.0, UP - 1, 2.2, 5.2), (-3.4, 18.0, UP - 1, 2.6, 6.4), (.8, 17.6, UP - 1, 2.3, 5.4), (-10.6, 17.8, UP - 1, 2.4, 5.0), (-14.6, 16.4, UP - 1, 2.4, 4.6), (4.2, 19.0, UP - 1, 2.2, 4.4), (-17.2, 12.4, UP - 2, 2.4, 5.0), (-18.0, 7.2, UP - 2.4, 2.3, 4.4), (-17.0, 2.6, UP - 3, 2.0, 4.6), (-14.2, -.4, -.8, 1.4, 2.8), (-21.0, 1.0, 1, 2.2, 4.0), (-19.8, -6.4, 1.6, 1.4, 2.0)], "cliff", "cliff", "moss", 11)
    crag([(14.6, 1.2, -2.0, 1.3, 3.0), (16.6, 2.8, -2.2, 1.6, 3.8), (18.8, 5.4, -2.2, 1.8, 4.4), (19.6, 8.4, -1.8, 1.5, 3.6), (5.4, 1.0, -.8, .9, 1.6), (7.0, .8, -.8, .7, 1.1), (-6.6, .7, -.4, .7, 1.0), (21.6, -3.0, -2.6, 1.2, 2.0), (6.6, -17.0, -1.2, 1.0, 1.4), (-9.8, -17.4, -.6, 1.1, 1.6), (-12.8, -10.4, .0, 1.2, 1.6)], "boulders", "boulder", "moss", 31)
    for i, (x, y, k) in enumerate(((-11.6, -6.6, 6.2), (-15.4, -5.0, 6.6), (-16.4, -12.6, 6.8), (-10.6, -21.0, 6.0), (-20.8, -9.8, 7), (-23.6, -3.8, 7), (6.0, -23.6, 5.6), (22.6, -11.4, 6.4), (25.6, -5.8, 6.8), (24.6, .8, 7), (22.8, 5.0, 7), (28.8, -1.6, 7), (28.4, 4.0, 7), (24.2, 9.2, 6.4), (18.0, -17.6, 5.8), (24.0, -15.4, 6), (7.0, 21.4, 6), (13, 22.4, 6.4), (18.4, 19.6, 6.4), (20.6, 23.6, 6.4), (-23.8, -9.6, 7), (-19.4, -14.6, 6.4), (-25.4, 1.8, 7), (-22.4, 9.0, 7), (-20.0, 14.6, 7), (-12.8, 22.4, 7), (2.0, 24.0, 6.4), (31.0, -4.4, 7), (26.4, -12.0, 6.4), (30, 1.6, 7), (22.0, 15.8, 6.4), (26.6, 14.2, 6.8), (13.6, -21.4, 5.8), (.8, -27.6, 5))): tree(x, y, h(x, y) - .1, k, 2.0 + .25 * (i % 3), "leaf" if i % 4 else "moss", i, .5)
    for i, (x, y, z, k, l) in enumerate(((-12.6, 14.6, UP, 5.0, 1.5), (5.4, 16.4, UP, 5.4, -1.2), (-5.0, 17.6, UP + 4.0, 3.2, 1.2), (4.4, -3.2, None, 5.2, 1.0), (10.0, -18.4, None, 5.0, 1.0), (20.6, 1.8, None, 6.4, -1.2), (-17.2, 9.2, UP + 1.6, 4.0, 1.6), (27, -9.4, None, 6, -1))): pine(x, y, h(x, y) if z is None else z, k, l, i + 40, 11)
    for i, (x, y) in enumerate(((-12.4, -3.4), (-18.4, -17.4), (-13.4, -15.8), (-14.8, -21.0), (-22.0, -13.6))): bamboo(x, y, h(x, y) - .1, 15, 6.2, 1.4, i)
    for i, (x, y) in enumerate(((-7.6, -.6), (3.2, .6), (9.4, .9), (-11.8, .8), (4.0, -13.4), (-7.4, -9.2), (6.4, -7.4), (-3.4, -23), (10.6, -8.6), (17.8, -10.2), (14.2, -1.4), (3.2, -17.4), (13.6, -17.8), (20.8, -15), (-8.6, -12.4))): shrub(x, y, h(x, y) - .05, .45 + .12 * (i % 4), "leaf" if i % 3 else "moss", i)
    for i, (x, y) in enumerate(((-14.2, 5.0), (-13.8, 12.6), (.0, 14.4), (15.4, 6.2), (4.6, 5.0 + 6.4), (-9.6, 14.2), (14.6, 9.6))): shrub(x, y, UP - .05, .42 + .1 * (i % 3), "moss" if i % 2 else "leaf", i + 30)
    ivy([(x, 1.8) for x in (-14.6, -12.4, -7.4, 3.0, 4.6, 8.2, 11.8)], UP + .05, 2.6)
    mossy(moss, top, None, 6, size=.28)
    r = random.Random(9); tufts([(r.uniform(-15, 17), r.uniform(2.6, 18)) for _ in range(150)], top, .22, "moss", 40, 6, .06); tufts([(r.uniform(-5, 1), y) for y in (-4.3 + .36 * k for k in range(9)) for _ in range(3)], lambda x, y: .165 * (int((y + 4.42) / .36)) + .02, .24, "moss", 41, 6, .05)
    clear = lambda x, y: not (-15.7 < x < 17.7 and y > 1.8) and not (-5.6 < x < 1.6 and y > -4.6)
    tufts(shore(h, (-25, -27, 25, 26), 5200, -8, 9, 3, clear, -.05), h, .34, "moss", 1); tufts(shore(h, (-25, -27, 25, 26), 1600, -8, 9, 5, clear, .15), h, .52, "leaf", 2, 7)
