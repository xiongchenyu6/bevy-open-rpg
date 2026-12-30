"""苗岭旧寨: old hill stockade at dusk. Bonfire square paved like a drum, drum tower, stilt houses on a stone shelf, palisade gate with a torn talisman rope."""
import math

from kit import *
from props_miao import *

SIZE, CENTRE, MOODS = (48, 30), (0, 0, 0), ("bonfire",)
LIGHTS = {"bonfire": (((66, 0, -62), 1.9, (1.0, .52, .36)), ((.30, .33, .62), .95), .75)}
C = compose(-.52, .5, -1.0)
A = lambda s, t, face=-45, reach=1.2: (*[round(v, 2) for v in st(s, t)], face, reach)
ANCHORS = {"spawn": A(-3.4, -16.6, 60), "guide": A(-5.4, 2.0, -45), "story": A(6.4, -5.8, 135), "fight1": A(-3.2, -8.0), "elite": A(7.8, 4.2), "spring": A(14.2, -3.2, 45),
           "chest": A(-15.2, -10.4, 0), "exit": A(7.7, 14.0, 90)}
MOVED = {"chest": (-12.93, -13.44, 0, 1.2), "fight1": (-1.23, -6.73, -45, 1.2), "story": (6.7, -3.08, 135, 1.2)}  # on the map, since the painting is done
FIRE = (1.0, -1.6)
ROAD = [(-5.5, -36), (-4.6, -24), (-3.4, -16), (-2.6, -10), FIRE, (5.0, 4), (8.6, 8), (8.6, 24), (12, 36)]
shelf = lambda s: 11.3 + .4 * math.sin(s * .4)


def h(s, t):
    z = .10 * nz(s, t, .3, 2) + .04 * nz(s, t, 1.1, 3)
    z += 2.5 * ease(shelf(s) - .15, shelf(s) + .35, t) + .20 * clamp(t - 17, 0, 14)
    z += 1.0 * ease(-13.2, -14.2, s + .3 * nz(0, t, .5)) * ease(-8.6, -7.6, t) * (1 - ease(8, 10, t))
    z -= .22 * clamp(-17.2 - t, 0, 30) * (.6 + .4 * ease(2.5, 6, near(ROAD, s, t))) + 1.4 * ease(-17.6, -19.6, t + .8 * nz(s, 0, .3)) * ease(2.0, 4.0, near(ROAD, s, t))
    return z - cliff(s - 20.2 - .12 * max(0, t) + .3 * min(0, t + 14), 17, 7.0, s, t)


def mask(s, t):
    d = math.hypot(s - FIRE[0], t - FIRE[1]); return clamp(max(1.35 - .6 * near(ROAD, s, t), 1.2 - (d / 11.5) ** 4, 1.1 - (math.hypot((s - 7) / 5.6, (t - 6) / 4.6)) ** 4)), 0, 0


def build():
    ready(); nature("yard", (.060, .100, .030), (.120, .140, .045), (.150, .130, .105), path=(.215, .150, .095)); r = random.Random(21); on = lambda s, t: (*st(s, t), h(s, t)); V = lambda s, t, z: (*st(s, t), z)
    land("yard_ground", h, mask, "yard", dry=lambda s, t: h(s, t) > -4)

    # square: courses like the rings of a bronze drum, a star round the fire
    star = lambda i, k, m: "cobble_dark" if i in (3, 8, 13) or (i in (5, 6, 10, 11) and (k * 12 // m + (i > 8)) % 2) else "cobble"
    ring_paving("square", *FIRE, .06, 1.9, 7.6, .40, .55, tone=star, seed=3, skip=lambda d, a: d > 6.4 and noise.noise(Vector((math.cos(a) * d, math.sin(a) * d, 1)) * .5) < -.12)
    flags("way", lambda s, t: near(ROAD, s, t) < 1.25 and math.hypot(s - FIRE[0], t - FIRE[1]) > 7.7 and not 7.5 < t < 12.8 and nz(s, t, .7, 3) > -.36, h, .8, .06, seed=2)
    bonfire(*FIRE, h(*FIRE) + .02, 1.15)

    # shelf, stairs, tower, houses
    drywall([(s, shelf(s) - .15) for s in (-27, -23, -19, -15, -11, -7, -3, 1, 4, 7.3)], -.1, 2.42, seed=1); drywall([(s, shelf(s) - .15) for s in (9.9, 12, 15, 18, 21)], -.1, 2.42, seed=2)
    flight(8.6, shelf(8.6) + .3, 0, 2.5, 14, 2.55, .185, .34, seed=2, walls=h); b = Build("landing")
    with b.at(*st(8.6, shelf(8.6) + .3), 0, C):  # slabs from the last step to the ground behind the wall
        b.box(-1.24, .06, 1.6, 1.24, .90, 2.49, "stone_dark"); b.box(-.66, .88, 1.6, .98, 1.40, 2.49, "stone_dark")
        for x0, x1, y0, y1, tone in ((-1.24, -.46, .065, .86, "cobble"), (-.44, .50, .065, .74, "stone_pale"), (.52, 1.24, .065, .92, "cobble"), (-.70, .16, .76, 1.42, "cobble"), (.18, 1.0, .94, 1.50, "stone_pale")): b.box(x0, y0, 1.3, x1, y1, 2.55 + .01 * (tone == "cobble"), tone)
    b.done(walk=True, block=False)
    drum_tower(-1.8, 7.4, h(-1.8, 7.4) - .05, .04, 4.7, 5)
    stilt_house("house_a", -12.0, 12.4, 2.52, .10, 9.2, 4.8, 2.5, 5, "tile", lit=True, seed=1); stilt_house("house_b", 16.0, 12.4, 2.52, -.08, 7.4, 4.6, 2.5, 4, "bark", 2.0, True, 2)
    stilt_house("house_c", -17.2, -1.2, 1.06, 1.50, 7.6, 4.8, 1.05, 4, "bark", 2.0, True, 3, back=.3)
    stilt_house("house_d", 1.6, 20.6, 3.2, -.05, 8.0, 4.6, .9, 4, "tile", lit=True, seed=4); stilt_house("house_e", -12.4, 22.4, 3.6, .12, 7.4, 4.6, .9, 4, "bark", lit=True, seed=5); stilt_house("house_f", -25.8, 9.4, 2.7, .7, 7.4, 4.6, .9, 4, "tile", lit=True, seed=6); stilt_house("house_g", 19.4, 21.6, 3.4, -.1, 7.0, 4.6, .8, 4, "bark", lit=True, seed=7)

    # palisade, gate, the torn rope
    palisade([(-24, -12.4), (-20, -14.0), (-13, -14.6), (-6.2, -14.2)], h, 2.3, 1); palisade([(-.9, -14.2), (6, -14.8), (13, -14.4), (17.4, -12.4), (18.9, -7), (18.9, .5), (19.8, 6.4)], h, 2.3, 2)
    log_gate(-3.5, -14.1, h(-3.5, -14.1), .05, 4.2, 3.9, 3); b = Build("banner_rope_torn")
    for q in (-1, 1):  # wound round each post, hanging down, its torn end on the road
        u, g = -3.5 + q * 2.1, lambda s, t: (*st(s, t), h(s, t) + .10)
        for k in range(4): b.tube([V(u + math.cos(j * math.tau / 16) * .30, -14.1 + math.sin(j * math.tau / 16) * .30, 2.55 + .10 * k) for j in range(17)], .055, "straw" if k % 2 else "ochre", 6, False)
        torn_rope(b, [V(u - q * .10, -14.42, 2.7), V(u - q * .24, -14.52, 2.2), V(u - q * .20, -14.54, 1.5), V(u - q * .32, -14.62, .7), g(u - q * .55, -14.95), g(u - q * .95, -15.25), g(u - q * 1.30, -15.05), g(u - q * 1.45, -15.45)], q + 1)
    for i in range(10):  # slips that came off, curled on the road
        s, t = -3.6 + r.uniform(-1.9, 1.9), -15.5 + r.uniform(-1.1, .8); x, y, z = on(s, t); a = r.uniform(0, 6.2); d, o = Vector((math.cos(a), math.sin(a), 0)), Vector((-math.sin(a), math.cos(a), 0)) * .08; vs = []
        for k in range(6): p = Vector((x, y, z + .075 + .055 * abs(math.sin(k * 1.1 + i)))) + d * (.11 * k - .27); vs += [p - o, p + o]
        for ks, tone in ((range(4), "talisman"), ((4,), "cloth_red")): b.add(vs, [(2 * k, 2 * k + 2, 2 * k + 3, 2 * k + 1) for k in ks], tone)
    b.done(block=False)
    lusheng_pole(-7.4, -16.3, h(-7.4, -16.3), 4.5, 1, .25); lusheng_pole(-6.6, 4.4, h(-6.6, 4.4), 5.4, 0, .1); lusheng_pole(3.6, 7.8, h(3.6, 7.8), 5.4, 2, -.1)
    for i, (s, t) in enumerate(((-6.6, -12.6), (-.4, -12.4), (10.9, 9.6), (-10.6, 7.6))): lantern_post(*st(s, t), h(s, t)); light(s + .3, t - .2, h(s, t) + 2.0, (1, .5, .2), 70, .2)

    # the feast that was being set out: silver, pipes, drums, tables, cloth
    silver_rack(11.6, -.2, h(11.6, -.2), -.55, 1); silver_rack(-10.4, 1.4, h(-10.4, 1.4), .5, 2); lusheng(-7.4, .2, h(-7.4, .2), .5, 1); batik_line(13.6, 5.6, h(13.6, 5.6), -.1, 4.4, 4, 2)
    b = Build("long_drum")  # hollow-log drum on trestles
    with b.at(*V(8.2, -7.6, h(8.2, -7.6)), C - .5):
        for x in (-.8, .8): b.beam((x, -.6, 0), (x, .1, 1.0), .11, .11, "wood"); b.beam((x, .6, 0), (x, -.1, 1.0), .11, .11, "wood")
        with b.at(0, 0, 1.15, math.pi / 2): skin_drum(b, .48, 2.6)
        for p, q in (((-.62, -.14, 1.67), (.28, .02, 1.69)), ((-.42, .10, 1.68), (.46, -.12, 1.72))):  # the sticks lie crossed on it
            b.tube([p, q], .038, "wood_pale", 7); b.at(*q); b.blob(.085, "cloth_pale", 1, 0, 2); b.stack.pop()
    b.done()
    for i, (s, t, a) in enumerate(((-7.0, -4.2, .3), (-8.2, -6.4, .5), (8.6, -4.2, -.4), (4.6, -9.6, .1), (6.6, -10.2, -.1))): table(*st(s, t), h(s, t) + .06, C + a)
    jars(*st(-10.0, -3.4), 3, 2, h(-10, -3)); jars(*st(12.4, -9.4), 4, 2, h(12.6, -9.2)); crates(-11.4, 4.6, h(-11.4, 4.6), 5); crates(16.4, 3.0, h(16.4, 3.0), 7); baskets(*st(-9.6, 5.4), h(-9.6, 5.4), 4, ("chilli", "corn", "leaf_pale", "clay")); baskets(*st(6.0, -11.6), h(6, -11.6), 3, ("corn", "chilli", "gold")); cart(*st(-11.2, -8.8), h(-11.2, -8.8), 1.2)
    b = Build("woodpile")
    for s0, t0, a in ((-17.4, -12.2, .1), (14.6, -11.6, .15)):
        with b.at(*V(s0, t0, h(s0, t0)), C + a):
            for j in range(6):
                for i in range(12 - j % 2): b.tube([(-1.3 + .235 * i + .12 * (j % 2), -.55, .12 + .21 * j), (-1.3 + .235 * i + .12 * (j % 2), .5, .12 + .21 * j)], .115, "wood_pale" if (i * 3 + j) % 4 else "bark", 7)
            for x in (-1.5, 1.5): b.tube([(x, 0, -.2), (x, 0, 1.5)], .06, "wood", 6)
    b.done(); spout(15.6, -2.2, h(15.6, -2.2), -.9, 2.6); drying_rack(*st(-13.2, -6.6), h(-13.2, -6.6), C + 1.3); banner(*st(-13.0, -11.5), h(-13.0, -11.5), 4.6, "cloth_red", C + .1); banner(*st(5.6, 9.6), h(5.6, 9.6), 4.4, "indigo", C)
    boulders([(17.0, -.4, .8), (17.4, -2.4, .6), (17.2, -4.6, .7), (-19.4, -10.0, .8), (-12.4, 9.8, .6), (20.6, -10, .8), (20.4, -3, .9), (21, 3, .8), (-9.4, -18.6, .9), (.6, -17.8, .7), (3.4, -19.0, 1.0), (-14, -18.4, .8), (9.0, -18.2, .9), (12.8, 9.8, .5)], h, seed=3)

    # hill, gorge, plants
    crags("gorge", h, lambda s, t: s > 20.8 and -17 < h(s, t) < -1.0 and seen(s, t, h(s, t), 2), 210, 4, (.8, 1.8), (18, -40, 46, 30), lambda s, t, top: h(s, t) > -12.3); crags("foot", h, lambda s, t: -19.6 < t < -17.8 and near(ROAD, s, t) > 3.4 and s < 19, 34, 5, (.5, 1.0), (-30, -20, 19, -17))
    bare_faces("faces", h, lambda s, t: s > 20.4 and -12.3 < h(s, t) < -.4 and seen(s, t, h(s, t), 1), 4)
    bare_faces("foot_faces", h, lambda s, t: -20.8 < t < -17.0 and s < 19 and near(ROAD, s, t) > 3.4 and seen(s, t, h(s, t), 1), 6, (.35, 1.0), slope=.75)
    cloudsea(-11.5, h, lambda s, t: s > 20, 1.0, 5); peak(37, -8, -17, 3.4, 9, 3); peak(33, -24, -17, 2.8, 7, 5)
    for i, (s, t, k) in enumerate(((-6.6, 17.6, 7.5), (5.6, 25.0, 8), (12.6, 19.8, 7.4), (-19.6, 17.8, 8), (-20.4, 25, 8), (-5.2, 27.4, 8), (12.8, 27, 8), (-22.4, 3.4, 7), (-23.4, -4.2, 7), (-26.4, -8.6, 7.5), (-22.4, -16.8, 6.0), (-17.4, -19.6, 5.2), (-12.2, -22.6, 5.4), (-24.8, -21, 6.4), (2.6, -24.4, 5.4), (7.6, -22.4, 5), (13.6, -21, 5.4), (-9.4, -27, 5.4), (17.8, -18.4, 5.6), (22.6, 15.8, 7), (24, 25, 8), (-28, 16, 8), (-1.0, 32, 8))): fir(*on(s, t), k, i)
    tree(*on(14.2, 18.4), 5.4, 2.1, "maple", 3); tree(*on(-5.4, 13.8), 5.2, 1.9, "maple", 6); tree(*on(-19.4, -6.8), 5.0, 1.9, "maple", 8); banana(*on(-7.2, 10.2), 2.5, 2); banana(*on(20.0, 9.0), 2.5, 3); banana(*on(-13.4, 4.4), 2.4, 5); treefern(16.4, -16.8, h(16.4, -16.8), 2.0, 2.0, 1); treefern(-8.0, -21.6, h(-8, -21.6), 2.0, 2.0, 2)
    clear = lambda s, t: near(ROAD, s, t) > 2.2 and mask(s, t)[0] < .6 and h(s, t) > -7
    ferns([(s, t, r.uniform(.5, 1.0)) for s, t in spread(150, 5, lambda s, t: clear(s, t) and (t < -15.4 or t > 13 or s < -19 or s > 19.4) and seen(s, t, h(s, t), 1), (-32, -36, 24, 34))], h, 1)
    tufts(spread(1500, 6, lambda s, t: clear(s, t) and seen(s, t, h(s, t), 1), (-32, -36, 24, 34)), h, .30, ("grass_blade", "grass_gold"), flowers=.07); tufts(spread(170, 7, lambda s, t: h(s, t) > -.4 and -13 < t < 11 and math.hypot(s - FIRE[0], t - FIRE[1]) > 7.8 and abs(s) < 18), h, .2, ("grass_gold", "moss"))
