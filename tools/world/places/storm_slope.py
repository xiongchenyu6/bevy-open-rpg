"""灵道终坡: bare summit under the storm. Lock array cut into the rock, ring of thunder poles, the tree the lightning split."""
import math

from kit import *
from props_miao import *

SIZE, CENTRE, MOODS = (48, 30), (0, 0, 0), ("thunder",)
LIGHTS = {"thunder": (((54, 0, -46), 3.4, (.74, .86, 1.0)), ((.24, .30, .50), 1.0), .6)}
C = compose(-.25, .5, .5)
A = lambda s, t, face=-45, reach=1.2: (*[round(v, 2) for v in st(s, t)], face, reach)
ANCHORS = {"spawn": A(-11.4, -10.8, 60), "boss": A(.4, 1.8, -90)}
MOVED = {"spawn": (-4.47, -15.79, 75, 1.2)}  # on the map, since the painting is done
WAY = [(-28, -30), (-17, -16.4), (-11.4, -10.8), (-6.2, -6.0)]
TREE = (-13.6, 1.4)
RIDGE = [(-3.6, 16.2), (4, 18.6), (13, 24), (22, 36)]


def h(s, t):
    r = math.hypot(s, t); q = 1.6 * nz(s, t, .15, 1) + .6 * nz(s, t, .55, 2); out = ease(9.2, 13.5, r)
    z = out * (.16 * clamp(t, -30, 12) + .35 * nz(s, t, .3, 3) + .18 * abs(nz(s, t, 1.1, 4)))
    k = 7.0 - near(RIDGE, s, t) + 1.8 * nz(s, t, .3, 5); z += out * (4.6 * ease(0, 3.0, k) * (.7 + .3 * abs(nz(s, t, .5, 6))) + 2.6 * ease(3.6, 5.6, k)) if k > 0 else 0
    L = max(13.6 - math.hypot(s * .94, t), 4.8 - near(WAY, s, t), 7.6 - near(RIDGE, s, t), 5.2 - math.hypot(s - TREE[0], t - TREE[1])); return z - cliff(-(L + .6 * q), 19, 8, s, t)


def mask(s, t):
    r = math.hypot(s, t); return clamp(1.2 - .6 * near(WAY, s, t)) * ease(8.5, 10.5, r) * .9, clamp(1.4 - .1 * r + .7 * nz(s, t, .25, 8)), 0


def build():
    ready(); nature("summit", (.085, .100, .062), (.150, .145, .080), (.135, .140, .158), path=(.170, .150, .130), rock=(.105, .112, .128)); r = random.Random(41); on = lambda s, t: (*st(s, t), h(s, t)); V = lambda s, t, z: (*st(s, t), z)
    land("summit_ground", h, mask, "summit", dry=lambda s, t: h(s, t) > -3.6)

    # bedrock plates and the lock wheel cut into them: stone and bronze rings like the face of a bronze drum, light in the grooves, dying outwards
    flags("plates", lambda s, t: 4.7 < math.hypot(s, t) < 8.9 + .8 * nz(s, t, .4, 2), h, 2.3, .07, "bedrock", 3, .05); Z = .10
    P = lambda deg, q, z=Z: (math.cos(math.radians(deg)) * q, math.sin(math.radians(deg)) * q, z)
    gone = lambda d, a: nz(math.cos(a) * d, math.sin(a) * d, .5, 9) > .28; dark = lambda deg, q: nz(*P(deg, q)[:2], .33, 12) > .10
    ring_paving("lock_rim", 0, 0, 0, 7.22, 8.12, .9, 1.35, lift=.15, seed=4, skip=gone, tone=lambda i, k, m: ("wheel_pale", "wheel", "wheel_pale")[(k * 7 + k // 5) % 3])
    ring_paving("lock_band", 0, 0, 0, 4.20, 4.76, .56, 1.05, lift=.15, seed=5, skip=lambda d, a: nz(math.cos(a) * d, math.sin(a) * d, .7, 2) > .34, tone=lambda i, k, m: "patina" if k % 5 == 2 else "bronze")
    for q0, q1 in ((1.50, 2.34), (2.70, 3.92)): ring_paving("lock_floor", 0, 0, 0, q0, q1, .42, .70, lift=.14, seed=6, tone=lambda i, k, m: ("wheel", "wheel_dark", "wheel_pale")[(k * 3 + i * 5 + k // 4) % 3])
    inlay([circle(0, 0, .02, 2.52)], "lock_core", .06, "lock_halo"); inlay([circle(0, 0, .02, 4.06)] + [[P(d, 2.66, .16), P(d, 3.96, .16)] for d in range(0, 360, 45)], "lock_mid", .035, "lock_halo")
    inlay([circle(0, 0, Z, 7.12, a, a + 5, 4) for a in range(0, 360, 5) if not dark(a, 7.12)] + [[P(d + 22.5, 4.85), P(d + 22.5, 7.05)] for d in (0, 90, 180)] + [circle(*P(d + 45, 5.95)[:2], Z, .55, n=24) for d in range(0, 360, 90)], "lock_far", .032, "lock_halo")
    bolts([(*P(45 * i + 22.5, 5.9)[:2], Z, .66) for i in range(8) if i % 2])
    b = Build("star")
    with b.at(*V(0, 0, .06), C):
        b.lathe([(1.40, 0), (1.40, .12), (1.32, .15)], "bronze", 36); b.at(0, 0, .16); emblem(b, "star", 1.12, "lock_core", .05); b.stack.pop()
        for q in (1.08, 1.24): b.tube([(math.cos(k * math.tau / 40) * q, math.sin(k * math.tau / 40) * q, .155) for k in range(41)], .02, "patina", 5, False)
    b.done(walk=True, block=False)
    for i in range(4):  # shackle stones on the outer ring, chains run in and are cut
        d = 90 * i + 45; s, t = P(d, 8.7)[:2]; b = Build("anchor_stone"); q = (1 if i in (0, 1) else .75)
        with b.at(*V(s, t, h(s, t)), C + math.radians(d + 90)): plinth(b, ((.85 * q, -.4, .42 * q), (.66 * q, .42 * q, .9 * q)), 6); b.tube([(math.cos(a * .524) * .24, .02, .92 * q + .20 + math.sin(a * .524) * .24) for a in range(13)], .06, "iron", 6, False)
        ends = [P(d, 8.6, .8), P(d - 2, 7.8, .30), P(d + 4, 6.9, .22), P(d - 3, 6.1, .22), P(d + 6, 5.4, .22)]; chain(b, [V(*e) for e in ends], .16); c = Vector(V(*P(d + 9, 5.12, .23)))
        b.tube([c + Vector((math.cos(a), math.sin(a), 0)) * .27 for a in (d + .7 + k * 4.9 / 12 for k in range(13))], .062, "iron", 7); [b.tube([c + Vector((math.cos(a), math.sin(a), 0)) * .27 for a in (d + x, d + x + y)], .066, "silver", 7) for x, y in ((.7, .10), (5.6, -.10))]  # the last link, cut open
        b.done(block=False)
    light(0, 0, 1.5, (.30, .72, 1), 800, .8)
    for q, power, step in ((2.52, 42, 30), (7.12, 34, 18)):  # the grooves throw their light on the stones beside them
        for a in range(0, 360, step):
            if q < 3 or not dark(a, q): light(*P(a, q)[:2], .42, (.06, .72, 1), power, .12)

    # thunder poles, a dragon on each: behind the ring tall, on the near rim broken
    for i, (deg, q, hh, brk, lit) in enumerate(((112, 10.6, 5.8, 0, 1), (76, 10.6, 5.8, 0, 1), (40, 10.8, 5.4, 0, 0), (148, 10.8, 5.4, 0, 1), (5, 11.0, 5.0, 0, 1), (330, 11.4, 4.4, 1, 0), (252, 11.6, 4.6, 1, 0), (290, 12.0, 4.4, 1, 1))):
        s, t = P(deg, q)[:2]; lusheng_pole(s, t, h(s, t) - .05, hh, i, .1 * (-1) ** i, "rune" if lit else None, bool(brk), .22)
        if lit: light(s, t - .8, h(s, t) + hh * .6, (.35, .75, 1), 110, .3)
    split_tree(*TREE, h(*TREE), 7.2, 5); light(TREE[0] + .6, TREE[1] - .8, h(*TREE) + 2.6, (.5, .3, 1), 220, .4)
    b = Build("splinters")
    for i in range(16): a, d = r.uniform(0, 6.3), r.uniform(1.8, 5.5); s, t = TREE[0] + .6 + math.cos(a) * d * .7, TREE[1] - .6 + math.sin(a) * d * .6; k = r.uniform(0, 3); L = r.uniform(.4, 1.5); b.tube([V(s, t, h(s, t) + .08), V(s + math.cos(k) * L, t + math.sin(k) * L, h(s + math.cos(k) * L, t + math.sin(k) * L) + .10)], [.10, .01], "char" if i % 2 else "wood_pale", 5)
    b.done(block=False)
    for i, (s, t, k) in enumerate(((-12.4, -5.4, 1.4), (11.6, 7.4, 2.1), (3.4, 13.2, 1.9), (13.0, -3.0, 1.5), (-14.2, -7.9, 1.6), (-8.4, -13.6, 1.1))): bolt_stone(s, t, h(s, t), k, i, "rune" if i % 2 else "rune_violet")
    for i, (s, t) in enumerate(((-14.4, -12.6), (-9.0, -11.4), (-19.6, -17.4))): talisman_pole(s, t, h(s, t), 3.4, i + 40, .3)
    flags("way", lambda s, t: near(WAY, s, t) < 1.2 and math.hypot(s, t) > 9.4 and nz(s, t, .7, 3) > -.2, h, .82, .08, seed=2)

    # rock, scree, cloud
    cloud = cloud_top(-9.5, seed=11, amp=1.15); crags("rim", h, lambda s, t: -19 < h(s, t) < -2.6 and seen(s, t, h(s, t), 1), 640, 4, (.9, 2.1), (-34, -40, 40, 40), lambda s, t, top: top > cloud(s, t) + .6); crags("front", h, lambda s, t: t < 2 and -9 < h(s, t) < -2.0 and near(WAY, s, t) > 5.0 and seen(s, t, h(s, t), 1), 110, 14, (.6, 1.4), (-24, -30, 24, 2)); crags("ridge", h, lambda s, t: h(s, t) > 1.6 and abs(h(s + .5, t - .5) - h(s, t)) > .42, 130, 6, (.8, 2.0), (-34, 4, 34, 40))
    bare_faces("faces", h, lambda s, t: math.hypot(s, t) > 9.8 and near(WAY, s, t) > 2.2 and seen(s, t, h(s, t), 1) and h(s, t) > cloud(s, t) - .3, 4)
    b = Build("rock_spires")
    for s, t, q, k in ((5.6, 17.6, 1.3, 2.4), (8.0, 19.6, 1.6, 2.8), (-2.4, 18.4, 1.5, 2.5), (-4.6, 20.6, 1.7, 2.8), (12.4, 23.0, 1.8, 2.7), (1.2, 21.8, 1.9, 2.6)):
        for j in range(4):
            with b.at(*V(s + r.gauss(0, .9), t + r.gauss(0, .7), h(s, t) + q * k * .3 * r.uniform(.4, 1)), r.uniform(0, 6), 1, r.uniform(-.1, .1), r.uniform(-.1, .1)): chunk(b, q * r.uniform(.55, 1), k * r.uniform(.8, 1.1), r, root=2)
    b.done()
    cloudsea(-9.5, h, seed=11, amp=1.15, colour=(.055, .075, .125))
    for s, t, z, c, w in ((-15.0, 13.0, -2.6, (.55, .45, 1), 3600), (-23.0, 7.0, -5.0, (.45, .60, 1), 800), (18.0, -13.0, -3.4, (.40, .70, 1), 3600), (21.5, -21.0, -4.6, (.60, .45, 1), 2600), (4.0, -22.5, -4.6, (.55, .50, 1), 2200)): light(s, t, z, c, w, .8)  # lightning inside the cloud
    for i, (s, t, q, k) in enumerate(((-20, 22, 3.4, 15), (21, -8, 2.8, 9.5), (15.6, -23, 3.4, 9), (26, 9, 2.6, 11), (-2, -27, 2.8, 8))): peak(s, t, -17, q, k, i + 13, firs=4)
    boulders([(s, t, r.uniform(.25, .9)) for s, t in spread(80, 5, lambda s, t: math.hypot(s, t) > 9.8 and h(s, t) > -3.4 and near(WAY, s, t) > 1.9 and seen(s, t, h(s, t), 1) and math.hypot(s - TREE[0], t - TREE[1]) > 2.8)], h, seed=7)
    for i, (s, t, k) in enumerate(((-18.8, -12.4, 3.4), (-21.8, -19.6, 3.8), (-14.8, -17.8, 3.0), (10.6, 11.6, 3.2))): fir(*on(s, t), k, i + 5, .7)
    free = lambda s, t: math.hypot(s, t) > 9 and near(WAY, s, t) > 1.0 and h(s, t) > -4 and seen(s, t, h(s, t), 1); tufts(spread(900, 9, lambda s, t: free(s, t) and nz(s, t, .3, 4) > -.15), h, .34, ("grass_gold", "grass_blade"), flowers=.05, petals=("petal", "rune_flower"))


EMIT.update({"lock_core": 16, "lock_mid": 9, "lock_far": 6, "lock_halo": .55})
PALETTE.update({"lock_core": ((.04, .55, 1.0), .5), "lock_mid": ((.01, .42, .90), .5), "lock_far": ((.01, .34, .75), .5), "lock_halo": ((.02, .26, .42), .8), "wheel": ((.140, .150, .165), .75), "wheel_dark": ((.090, .098, .115), .75), "wheel_pale": ((.240, .240, .235), .8), "rune_flower": ((.42, .30, .72), .8), "bedrock": ((.110, .120, .142), .7), "bedrock_dark": ((.085, .093, .112), .7)})
