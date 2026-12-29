"""Thunder roc: a storm eagle that fights standing, half folded, and beats its wings for everything that needs force. Wings, tail and lower beak are built here, feather by feather, on the generated trunk."""
import math
from .chains import unwrap
from .motion import Pose, Rig, np, turn, wave
from .winged import GOLD, SLATE, Actor, Dial, Plumage, Wing, above, atlas, bolt, bump, dressed, ease, evened, feather, hills, leaves, leg, ramp, reach, rolled, share, spin, step, tidy, tiles, tone, unfolded, vector, world

HEIGHT, FACES = 2.3, 9500
C = -.035  # the body stands a little to its right
BACK = np.array([0, 1.0, 0])
flat = lambda a: np.array([math.cos(math.radians(a)), 0, math.sin(math.radians(a))])

# ---- the left wing, spread: joints and feathers. (direction, length) from the leading edge to the body, 0 outwards, -90 down
SHOULDER, ELBOW, WRIST, HAND = np.array([.235, -.28, 1.47]), np.array([.485, -.25, 1.40]), np.array([.805, -.25, 1.53]), np.array([1.075, -.25, 1.56])
PRIMARIES = [(28, .74), (21, .90), (13, .98), (4, 1.0), (-6, .96), (-17, .89), (-29, .82), (-41, .77), (-52, .74)]
SECONDARIES = [(-61, .72), (-66, .71), (-70, .70), (-74, .69), (-77, .68), (-80, .67), (-83, .65)]
TERTIALS = [(-87, .60), (-91, .53), (-96, .45)]
LINE = [("arm", SHOULDER, ELBOW), ("fore", ELBOW, WRIST), ("hand", WRIST, HAND)]


def quills():
    """[(arm bone, base, direction, length)] of all feathers that fly; each lies a little further back than the one before it"""
    n = [len(PRIMARIES), len(SECONDARIES), len(TERTIALS)]; Q = [("hand", WRIST + (HAND - WRIST) * (1 - .93 * i / (n[0] - 1)) + [0, 0, -.018 - .0112 * i / (n[0] - 1)], *q) for i, q in enumerate(PRIMARIES)]
    Q += [("fore", ELBOW + (WRIST - ELBOW) * (.93 - .86 * i / (n[1] - 1)) + [.01, 0, -.030], *q) for i, q in enumerate(SECONDARIES)] + [("arm", SHOULDER + (ELBOW - SHOULDER) * (.86 - .30 * i) + [0, 0, -.030], *q) for i, q in enumerate(TERTIALS)]
    return [(arm, b + BACK * .0035 * (i - sum(n) / 2), flat(a), l) for i, (arm, b, a, l) in enumerate(Q)]


QUILLS = quills(); FINGERS = len(PRIMARIES)
SHUT = {"arm": ((.02, .24, -.10), (.72, .10, .60)), "fore": ((.29, -.955, .07), (.93, .28, .20)), "hand": ((-.12, .83, -.54), (.96, .16, .22))}  # the closed wing: (direction, where the back looks)
for i in range(len(QUILLS)):
    u = i / 8 if i < 9 else (i - 9) / 6 if i < 16 else (i - 16) / 2
    SHUT[i] = ((-.25, .81 - .03 * u, -.55 + .02 * u), (.93 - .03 * u, .16, .30 + .05 * u)) if i < 9 else ((-.25 - .05 * u, .81 - .06 * u, -.53 - .06 * u), (.88 - .20 * u, .24 + .14 * u, .38 + .22 * u)) if i < 16 else ((-.32 - .04 * u, .70, -.64), (.55 - .15 * u, .46 + .06 * u, .68 + .06 * u))
FAN = [(2.5 + 4.2 * i, .86 - .012 * i - .005 * i * i, (.013 * (i + .8), .36, .522 - .007 * i)) for i in range(6)]  # tail feathers of the left half, inner first: (degrees outwards, length, base)
TAIL = np.array([0, .57, -.35]) / math.hypot(.57, .35); UP = np.cross((1, 0, 0), TAIL)  # along the tail, out of its back
EYES = {}  # side: (middle of the eye on the skin, outwards, along it: forwards on the right, backwards on the left)
for s, at, n in (("L", (.060, -.735, 1.853), (.761, -.623, -.10)), ("R", (-.137, -.735, 1.853), (-.739, -.600, -.16))): n = np.array(n) / np.linalg.norm(n); a = np.cross((0, 0, 1), n); EYES[s] = np.array(at), n, a / np.linalg.norm(a)
BONES = [("root", None, (0, 0, 0), (0, 0, .2)), ("hips", "root", (C, -.18, .72), (C, -.28, 1.0)), ("chest", "hips", (C, -.30, 1.0), (C, -.42, 1.42)), ("belly", "hips", (C, -.18, .72), (C, -.18, 1.0)), ("breast", "chest", (C, -.30, 1.0), (C, -.30, 1.42)),  # the last two carry the skin of the trunk: they breathe, and nothing hangs on them
         ("neck1", "chest", (C, -.42, 1.42), (C, -.50, 1.60)), ("neck2", "neck1", (C, -.50, 1.60), (C, -.57, 1.76)), ("head", "neck2", (C, -.57, 1.76), (C, -.93, 1.84)),
         ("beak", "head", (C, -.745, 1.757), (C, -.90, 1.748)), *((f"lid{s}", "head", tuple(at - n * .017), tuple(at + n * .03)) for s, (at, n, _) in EYES.items()), ("crest1", "head", (C, -.70, 1.97), (C, -.57, 2.33)), ("crest2", "head", (C, -.60, 1.99), (C, -.33, 2.24)), ("crest3", "head", (C, -.49, 1.95), (C, -.06, 2.04)),
         ("tail1", "hips", (0, .06, .66), (0, .40, .47)), ("tail2", "tail1", (0, .40, .47), (0, .97, .12))]
for s, x in (("L", 1), ("R", -1)):
    to = lambda p: tuple(p) if x > 0 else (2 * C - p[0], *p[1:]); BONES += [("thigh" + s, "hips", (.17 * x, -.22, .74), (.25 * x, -.17, .345)), ("shank" + s, "thigh" + s, (.25 * x, -.17, .345), (.295 * x, -.375, .105)), ("foot" + s, "shank" + s, (.295 * x, -.375, .105), (.33 * x, -.52, .075)), ("ankle" + s, "shank" + s, (.295 * x, -.375, .105), (.302 * x, -.405, .088)),
              ("toes" + s, "foot" + s, (.33 * x, -.52, .075), (.36 * x, -.67, .08)), ("claws" + s, "toes" + s, (.36 * x, -.67, .08), (.37 * x, -.82, .04)), ("spur" + s, "foot" + s, (.28 * x, -.26, .08), (.245 * x, .11, .08)), ("hem" + s, "thigh" + s, (.255 * x, -.200, .43), (.260 * x, -.160, .20))]
    BONES += [("arm" + s, "chest", to(SHOULDER), to(ELBOW)), ("fore" + s, "arm" + s, to(ELBOW), to(WRIST)), ("hand" + s, "fore" + s, to(WRIST), to(HAND))] + [(f"quill{s}{i}", arm + s, to(b), to(b + d * l)) for i, (arm, b, d, l) in enumerate(QUILLS)] + [(f"tip{s}{i}", f"quill{s}{i}", to(b + d * l * .5), to(b + d * l)) for i, (_, b, d, l) in enumerate(QUILLS[:FINGERS])]
    BONES += [(f"fan{s}{i}", "tail2", (b[0] * x, *b[1:]), tuple(np.array(b) * [x, 1, 1] + (TAIL * math.cos(math.radians(a)) + np.array([x, 0, 0]) * math.sin(math.radians(a))) * l)) for i, (a, l, b) in enumerate(FAN)]

RIG_AT = {n: h for n, _, h, _ in BONES}


# <skin>
BAND = 384  # the feathers' share of the texture: this many of its 1024 rows, at the top
SLOT = {n: (512 * (i % 2), 48 * (i // 2), 512, 48) for i, n in enumerate("slate storm storm2 gold gold2 crest tail tail2 slate_ storm_ gold_ tail_".split())} | {n: (180 * i, 288, 180, 64) for i, n in enumerate("cover cover2 cover3 mail cover_".split())} | {n: (900 + 62 * (i % 2), 288 + 32 * (i // 2), 62, 32) for i, n in enumerate("horn mouth tongue gape".split())} | {"throat": (904, 324, 8, 8), "eye": (0, 352, 64, 32), "lid": (64, 352, 64, 32), "toe": (128, 352, 256, 32), "shin": (384, 352, 160, 32), "claw": (544, 352, 96, 32), "gilt": (640, 352, 128, 32)}
LOOK = dict(gilt=(.22, .11), crest=(.36, .09), slate=(.8, .14), storm=(.95, .14), gold=(.70, .14), tail=(.6, .13), cover=(.24, .13))  # length and width in metres, for the painter
FINGER = [(0, .012, .014), (.07, .026, .040), (.20, .040, .076), (.40, .044, .090), (.50, .041, .084), (.60, .029, .058), (.74, .024, .046), (.88, .018, .034), (.96, .009, .016), (1, 0, 0)]  # notched to a finger
BROAD = [(0, .014, .016), (.07, .030, .046), (.25, .048, .074), (.55, .054, .086), (.76, .051, .080), (.88, .036, .056), (.96, .016, .024), (1, 0, 0)]
STEER = [(0, .016, .016), (.12, .036, .040), (.5, .052, .062), (.8, .056, .068), (.92, .040, .046), (.98, .014, .016), (1, 0, 0)]
cover = lambda w: [(0, .5 * w, .55 * w), (.3, .92 * w, .98 * w), (.62, w, w), (.86, .62 * w, .60 * w), (1, 0, 0)]


def along(s):
    """a place on the arm, 0 at the shoulder, 1 elbow, 2 wrist, 3 end of the hand, and the bones that carry it"""
    i = min(int(s), 2); n, a, b = LINE[i]; u = s - i; w = {n + "L": 1.0}
    for j, e in ((i - 1, u), (i + 1, 1 - u)):
        if 0 <= j < 3 and e < .22: k = .5 * (1 - float(ease(e / .22))); w = {n + "L": 1 - k, LINE[j][0] + "L": k}
    return a + (b - a) * u, w


def wing(P):
    """the left wing: flight feathers, each with its greater coverts above and below, shorter coverts on the arm between them, the arm and the thumb"""
    for i, (arm, b, d, l) in enumerate(QUILLS):
        q, tip, prim = f"quillL{i}", f"tipL{i}", i < FINGERS; k = "slate" if i < 2 else ("storm", "storm2")[i % 2] if i < 6 else ("gold", "gold2")[i % 2]; bend = lambda t: (lambda s: {q: 1 - s, tip: s} if s > 0 else {q: 1.0})(float(ease((t - .34) / .42)))
        P.blade(b, d, BACK, l, FINGER if i < 6 else BROAD, SLOT[k], SLOT[k.rstrip("23") + "_"], bend if prim else {q: 1.0}, camber=.07, bow=-.035 if prim else -.05, sabre=.07 * (1 - i / FINGERS) if prim else .02, tilt=7)
        P.blade(b + d * .005 + BACK * .012, d, BACK, (.36 if prim else .345) * (1 - .15 * (i > 15)), cover(.064), SLOT["cover" + ("", "2", "3")[i % 3]], SLOT["cover_"], {q: 1.0}, cross=2, camber=.10, bow=-.06, tilt=9); P.blade(b - BACK * .010, d, -BACK, .30, cover(.064), SLOT["cover_"], None, {q: 1.0}, cross=2, camber=.06, bow=-.03, tilt=-6)
    lie = lambda s: float(np.interp(s, [0, .5, 1, 1.5, 2, 2.2, 2.6, 3], [-98, -92, -84, -73, -58, -44, -12, 20])); R = np.random.RandomState(4)

    def hang(p, w, k):
        """share k of a covert turns with the nearest quill, the rest stays on the arm"""
        i = min(range(len(QUILLS)), key=lambda i: np.linalg.norm((QUILLS[i][1] - p) * [1, 0, 1])); o = {n: x * (1 - k) for n, x in w.items() if x * (1 - k) > .01}; o[f"quillL{i}"] = k; return o
    for row, (up, long, wide, n, off, k) in enumerate([(-.012, .235, .066, 15, .022, 1.0), (.020, .185, .060, 15, .032, .75), (.050, .135, .052, 15, .039, .5)]):
        for j in range(n): s = .25 + 2.67 * (j + .5 * (row % 2)) / (n - .5); p, w = along(s); P.blade(p + [0, 0, up] + BACK * (off - .004 * (s - 1.5)), flat(lie(s) + 6 * (R.rand() - .5) - 4 * row), BACK, long * (1 + .12 * R.rand()), cover(wide), SLOT["cover" + ("", "2", "3")[(j * 2 + row) % 3]], None, hang(p, w, k), cross=2, camber=.14, bow=-.08, tilt=8)
    for row, (up, long, wide, n, off, k) in enumerate([(-.012, .20, .064, 14, .020, 1.0), (.028, .14, .056, 14, .026, .6)]):
        for j in range(n): s = .35 + 2.55 * (j + .5 * row) / (n - .5); p, w = along(s); P.blade(p + [0, 0, up] - BACK * off, flat(lie(s) - 3 * row), -BACK, long, cover(wide), SLOT["cover_"], None, hang(p, w, k), cross=2, camber=.12, bow=-.08, tilt=-8)
    arm = [(.0, 0, 0), (.02, .07, .055), (.5, .060, .045), (.93, .052, .038), (1.07, .052, .036), (1.5, .046, .032), (1.93, .046, .030), (2.07, .046, .030), (2.5, .034, .022), (2.93, .020, .013), (3.0, 0, 0)]
    P.rod([(along(min(s, 2.9999))[0] + [0, 0, .015], BACK, w, h) for s, w, h in arm], SLOT["mail"], lambda i: along(min(arm[i][0], 2.9999))[1], lay=lambda i, a: (1 - abs(1 - arm[i][0] / 1.5), 1 - abs(1 - a / math.pi)))
    for j, (a, l) in enumerate([(33, .20), (24, .17), (14, .14)]): P.blade(WRIST + [.02 + .012 * j, -.004 + .012 * j, .045 - .01 * j], flat(a), BACK, l, [(t, x * .55, y * .55) for t, x, y in BROAD], SLOT["slate"], SLOT["slate_"], {"handL": 1.0}, cross=2, camber=.1, bow=-.05, tilt=6)


def mail(k, n):
    """places on the painted small feathers for strip k of a skin that shows between the big ones: n points across, its upper and its lower row"""
    x, y, w, _ = SLOT["mail"]; v = y + 5 + 18.8 * (k % 2); return [[(x + 3 + j / (n - 1) * (w - 6), v + d) for j in range(n)] for d in (0, 18.8)]


def spine(z): return np.interp(z, [.96, 1.1, 1.2, 1.32, 1.44, 1.5, 1.62, 1.74], [.10, .07, .03, .0, -.04, -.06, -.12, -.20])


def flank(y, z):
    """how far the side of the trunk is from its middle"""
    y, z = np.asarray(y, float), np.asarray(z, float); u = np.clip((y + .36) / (.36 + spine(z)), 0, 1); return np.interp(z, [.9, 1.0, 1.1, 1.3, 1.4, 1.5, 1.56, 1.62, 1.7, 1.8], [.32, .35, .375, .39, .375, .32, .27, .245, .20, .17]) * (1 - u ** 2.4) ** (1 / 2.4)


def lifted(f, u, v, out=0.0, e=2e-3):
    """a point of the surface f(u, v), `out` above it, and where the surface looks there"""
    a = f(u, v); n = np.cross(f(u + e, v) - f(u - e, v), f(u, v + e) - f(u, v - e)); n /= np.linalg.norm(n); return a + n * out, n


def side(y, z, out=0.0): """the left side of the trunk"""; return lifted(lambda y, z: np.array([C + float(flank(y, z)), y, z]), y, z, out)


def cloak(P):
    """what lies over the root of the left wing: the flank, closed under it, and long feathers from the shoulder over the back"""
    Y, Z = np.linspace(-.46, -.012, 9), np.linspace(.98, 1.62, 11); rows = [[P.point(side(y, z, -.014 - .09 * max(math.hypot((y + .22) / .23, (z - 1.30) / .32) - .8, 0))[0], {"chest": 1.0}) for y in Y] for z in Z]
    for i, (a, b) in enumerate(zip(rows, rows[1:])): P.strip(a, b, *mail(-i, len(Y))[::-1])
    R = np.random.RandomState(7)
    for i, (z, front, n, long, wide, arm, off) in enumerate([(.88, -.37, 8, .16, .050, 0, .012), (.96, -.34, 7, .19, .055, 0, .010), (1.04, -.30, 7, .23, .060, 0, .009), (1.12, -.28, 6, .24, .062, 0, .010), (1.20, -.30, 6, .24, .064, 0, .012), (1.28, -.34, 6, .25, .066, .06, .015), (1.36, -.38, 6, .26, .066, .16, .020), (1.44, -.40, 6, .29, .066, .26, .026), (1.52, -.40, 6, .31, .064, .32, .032), (1.60, -.40, 5, .30, .062, .20, .036), (1.67, -.40, 4, .26, .056, .06, .034)]):
        line = np.array([(y, float(flank(y, z))) for y in np.linspace(front, float(spine(z)), 60)]); far = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(line, axis=0), axis=1))])  # evenly round the body, from the side to the middle of the back
        for j in range(n): y = float(np.interp((j + .5 * (i % 2) + .25 * R.rand()) / (n - .35) * far[-1], far, line[:, 0])); at, m = side(y, z, off); d = np.array([-.10 - .30 * max(0, (y + .2) / .2), .72, -.68]); k = arm * float(1 - ease((y + .16) / .10)); P.blade(at, d - m * (d @ m) + m * .05, m, long * (1 + .1 * R.rand()), cover(wide), SLOT["cover" + ("", "2", "3")[(j + 2 * i) % 3]], None, {"chest": 1 - k, "armL": k} if k > .01 else {"chest": 1.0} if z > 1 else {"hips": 1.0} if z < .9 else {"hips": .5, "chest": .5}, cross=2, camber=.12, bow=-.05, tilt=4)


THROAT = np.array([C, -.36, 1.42]), np.array([0, -.408, .913]), np.array([0, .913, .408])  # the foot of the neck, along it, and towards the nape
COLLAR = np.array([(-.07, .375, .372, .430), (-.02, .365, .362, .408), (.03, .335, .348, .384), (.08, .300, .338, .365), (.13, .290, .330, .342), (.18, .262, .300, .314), (.23, .243, .266, .284), (.28, .216, .240, .248), (.33, .190, .222, .210), (.38, .172, .210, .190), (.44, .170, .200, .180)])  # how far along it, then from its middle to the sides, the nape and the throat


def collar(a, s):
    """the skin of the neck, a round it from the left over the nape"""
    w, b, f = (np.interp(s, COLLAR[:, 0], COLLAR[:, i]) for i in (1, 2, 3)); k = math.sin(a); return THROAT[0] + THROAT[1] * s + (np.array([w * math.cos(a), 0, 0]) + THROAT[2] * (b if k > 0 else f) * k) * (1 + .07 * math.sin(2 * a) ** 2)


def on_neck(p): s = (np.asarray(p) - THROAT[0]) @ THROAT[1]; a, b, c = (float(ease((s - x) / .13)) for x in (-.03, .15, .34)); return named(chest=1 - a, neck1=a * (1 - b), neck2=a * b * (1 - c), head=a * b * c)


def ruff(P):
    """the hackles, long and pointed, from the cheeks over breast, shoulders and back; those on the nape are gilded"""
    R = np.random.RandomState(9)
    for i, (at, front, n, long, wide, off) in enumerate([(.125, .105, 23, .235, .040, .014), (.180, .095, 22, .225, .038, .019), (.235, .080, 21, .205, .035, .021), (.290, .062, 19, .180, .031, .020), (.342, .045, 17, .150, .027, .016)]):
        for j in range(n):
            a = math.tau * (j + .5 * (i % 2) + .25 * (R.rand() - .5)) / n; f = max(0, -math.sin(a)); s = at + front * f
            if i == 4 and f > .75: continue  # here the beak opens
            p, m = lifted(collar, a, s, off, .02); d = collar(a, s - .06) - collar(a, s + .02); d /= np.linalg.norm(d); d = d - m * (d @ m) + m * .07; d /= np.linalg.norm(d); l = long * (1 - .24 * f - .10 * abs(math.cos(a)) ** 3) * (.94 + .14 * R.rand())
            P.blade(p, d, m, l, [(0, .5 * wide, .5 * wide), (.30, wide, wide), (.68, .66 * wide, .66 * wide), (1, 0, 0)], SLOT["gilt" if i > 2 and math.sin(a) > .1 else "cover" + ("", "2", "3")[(j + i) % 3]], None, lambda t: on_neck(p + d * l * t), cross=2, camber=.16, bow=-.07, tilt=7)


CREST = [(1, -.715, 1.975, ((0, .34, 1), .40), ((.30, .32, .95), .37), ((.58, .32, .80), .31), ((.86, .34, .55), .24)), (2, -.615, 2.00, ((.15, .74, .68), .40), ((.44, .74, .56), .36), ((.74, .68, .40), .29)), (3, -.50, 1.965, ((0, .97, .24), .46), ((.24, .95, .16), .42), ((.48, .86, .06), .36), ((.72, .68, -.06), .28))]  # bone, where the row stands, (direction, length) of its feathers from the middle outwards


def crown(P):
    """the top of the head, small feathers over it and the golden crest, all with the head and its three crest bones"""
    Y, top, half = np.linspace(-.77, -.30, 9), (1.945, 1.982, 1.998, 1.998, 1.985, 1.960, 1.925, 1.880, 1.825), (.085, .125, .150, .160, .162, .158, .150, .140, .125); at = lambda y, u: (lambda z, w: np.array([C + w * math.sin(u * 1.45), y, z - .62 * w * (1 - math.cos(u * 1.45))]))(np.interp(y, Y, top), np.interp(y, Y, half))
    U = np.linspace(-1, 1, 9); rows = [[P.point(at(y, u) - [0, 0, .004], {"head": 1.0}) for u in U] for y in Y]
    for i, (a, b) in enumerate(zip(rows, rows[1:])): P.strip(a, b, *mail(i, len(U)), True)
    def out(y, u): e = 1e-3; a = at(y, u); n = np.cross(at(y, u + e) - a, at(y + e, u) - a); return a, n / np.linalg.norm(n)
    for i, y in enumerate(np.linspace(-.765, -.36, 8)):
        n = 5 + i % 2
        for j in range(n): a, m = out(y, (j - (n - 1) / 2) / (n - 1) * 1.9); d = np.array([(a[0] - C) * .8, 1.0, .05]); P.blade(a + m * .003, d - m * (d @ m) + m * .10, m, .125, cover(.036), SLOT["cover" + ("", "2", "3")[(i + j) % 3]], None, {"head": 1.0}, cross=2, camber=.15, bow=-.10)
    for k, y, z, *feathers in CREST:
        for i, (d, l) in enumerate(feathers):
            for m in (1, -1)[:1 if d[0] == 0 else 2]:
                d_ = np.array([d[0] * m, d[1], d[2]]); d_ /= np.linalg.norm(d_); u = m * (i if feathers[0][0][0] == 0 else i + .5) / 3.4; a, _ = out(y + .035 * abs(u) ** 1.5, u); n = np.array([.0, .75, .65]) if k == 1 else np.array([d_[0] * .4, .1, 1.0]); P.blade(a - d_ * .02, d_, n, l, [(0, .010, .010), (.10, .026, .026), (.30, .040, .040), (.55, .036, .036), (.80, .019, .019), (1, 0, 0)], SLOT["crest"], SLOT["crest"], {f"crest{k}": 1.0}, camber=.16, bow=-.10 if k == 1 else -.16, thick=.012)


# ---- rump, tail and legs, the left half about x = 0
VENT, STERN = np.array([0, -.10, .80]), np.array([0, .52, -.28])  # the axis of the rump, from between the hips to the root of the tail
RUMP = np.array([(-.15, .335, .30, .27), (0, .325, .268, .27), (.25, .295, .220, .215), (.5, .245, .170, .150), (.75, .185, .125, .100), (1.0, .130, .088, .068), (1.12, .085, .060, .045)]).T  # along it: half width, height above, depth below
TROUSERS = np.array([(.29, .298, .216, -.272, -.150), (.35, .314, .186, -.330, -.090), (.42, .332, .148, -.405, -.030), (.50, .347, .115, -.472, .020), (.60, .352, .085, -.512, .045), (.70, .340, .062, -.510, .050), (.78, .318, .050, -.488, .040), (.86, .290, .050, -.450, .015), (.93, .250, .060, -.395, -.030)]).T  # the feathered leg at a height: outer side, inner side, front, back
SHIN = [(.249, -.168, .352, 0, 0), (.253, -.185, .328, .042, .046), (.262, -.228, .278, .044, .049), (.272, -.275, .222, .043, .048), (.282, -.322, .165, .045, .050), (.290, -.356, .122, .052, .054), (.297, -.380, .086, .058, .052), (.301, -.392, .052, .055, .044), (.303, -.398, .024, .042, .032), (.304, -.400, .006, 0, 0)]  # rings from the hock to the sole: middle, half width, half depth
TOES = [  # each: rings of the toe, where its claw starts and touches the ground, the bones of its root, its end and its claw
    ([(.296, -.360, .066, 0, 0), (.298, -.375, .066, .038, .040), (.309, -.440, .052, .037, .043), (.324, -.515, .048, .043, .044), (.338, -.580, .044, .036, .039), (.353, -.645, .046, .040, .041), (.363, -.690, .052, .034, .038), (.367, -.714, .058, .022, .027), (.368, -.724, .060, 0, 0)], ((.362, -.690), (.383, -.842)), ("foot", "toes", "claws")),
    ([(.288, -.360, .062, 0, 0), (.285, -.375, .062, .034, .038), (.250, -.445, .050, .034, .041), (.220, -.525, .046, .040, .042), (.205, -.585, .044, .034, .038), (.197, -.635, .050, .033, .037), (.194, -.660, .056, .021, .026), (.193, -.670, .058, 0, 0)], ((.197, -.636), (.178, -.785)), ("foot", "toes", "claws")),
    ([(.308, -.362, .062, 0, 0), (.316, -.375, .062, .034, .038), (.374, -.440, .050, .034, .041), (.436, -.520, .046, .040, .042), (.474, -.578, .044, .034, .038), (.500, -.622, .050, .033, .037), (.513, -.643, .056, .021, .026), (.518, -.652, .058, 0, 0)], ((.500, -.622), (.580, -.752)), ("foot", "toes", "claws")),
    ([(.291, -.365, .064, 0, 0), (.290, -.350, .064, .034, .038), (.281, -.270, .052, .035, .041), (.268, -.185, .046, .040, .042), (.258, -.115, .044, .035, .038), (.252, -.068, .050, .034, .037), (.250, -.043, .056, .022, .027), (.249, -.033, .058, 0, 0)], ((.253, -.068), (.244, .106)), ("foot", "spur", "spur"))]
HOOK = [(-.06, .056, 0, 0), (0, .058, .027, .032), (.22, .077, .026, .032), (.44, .088, .023, .029), (.64, .085, .019, .025), (.81, .068, .014, .019), (.93, .040, .008, .011), (1.0, 0, 0, 0)]  # a claw: how far on its way, height of the middle, half width, half height
row = lambda table, at: (np.interp(at, table[0], r) for r in table[1:])
named = lambda **w: {n: x for n, x in w.items() if x > .01}


def rump(a, s):
    """its surface at s of the axis, a degrees from the back over the left side"""
    wide, up, down = row(RUMP, s); c = math.cos(math.radians(a)); return VENT + STERN * s + np.array([wide * math.sin(math.radians(a)), .474 * c * (up if c > 0 else down), .880 * c * (up if c > 0 else down)])


def trouser(a, z):
    """the surface of the feathered leg, a degrees from outside over the back"""
    out, inn, front, back = row(TROUSERS, z); return np.array([(out + inn + (out - inn) * math.cos(math.radians(a))) / 2, (front + back + (back - front) * math.sin(math.radians(a))) / 2, z])


def on_rump(p): s = (np.asarray(p) - VENT) @ STERN / (STERN @ STERN); k, m = float(ease((s - .20) / .5)), .7 * float(ease((s - .80) / .35)); return named(hips=1 - k, tail1=k * (1 - m), tail2=k * m)
def on_leg(p): """the lowest feathers hang loose"""; k, m = .85 * float(ease((p[2] - .68) / .22)), float(ease((.52 - p[2]) / .14)); return named(hips=k, thighL=(1 - k) * (1 - m), hemL=(1 - k) * m)


def on_shin(p):
    """the ankle bends over a hand's breadth, round a bone that turns half way and keeps it thick"""
    hock, ankle, ball = (np.array(RIG_AT[n]) for n in ("shankL", "footL", "toesL")); u = (ankle - hock) / np.linalg.norm(ankle - hock) + (ball - ankle) / np.linalg.norm(ball - ankle); q = 2 * float(ease(((np.asarray(p) - ankle) @ u / np.linalg.norm(u) + .06) / .12)); return named(shankL=1 - q, ankleL=1 - abs(q - 1), footL=q - 1)


def shell(P, f, U, V, bones, flip=False):
    """a skin with small feathers painted on it: the surface f where U and V cross, closed at both ends"""
    rows = [[P.point(q, bones(q)) for q in (f(u, v) for u in U)] for v in V]
    for i, (a, b) in enumerate(zip(rows, rows[1:])): P.strip(a, b, *mail(i, len(U)), flip)
    for r, turned in ((rows[0], not flip), (rows[-1], flip)): q = np.mean([P.v[i] for i in r], 0); P.strip(r, [P.point(q, bones(q))], mail(0, len(U))[0], [mail(0, len(U))[1][len(U) // 2]], turned)


def stern(P, M):
    """the hindquarters: small feathers over the rump, longer ones over and under the root of the tail, the tail and the trousers; M gets the feathers that stand in the middle"""
    R = np.random.RandomState(11); coat = lambda i: SLOT["cover" + ("", "2", "3")[i % 3]]; inside = lambda f, d: lambda u, v: lifted(f, u, v, d)[0]

    def lay(Q, f, u, v, off, d, long, wide, k, bones, loft=.05, gilt=False, back=False): at, m = lifted(f, u, v, off); d = d(at, m); d = d - m * (d @ m); d /= np.linalg.norm(d); Q.blade(at, d + m * loft, m, long, cover(wide), SLOT["gilt"] if gilt else coat(k), SLOT["cover_"] if back else None, bones(at + d * .06), cross=2, camber=.12, bow=-.05, tilt=4 * (Q is P))
    shell(P, inside(rump, -.014), np.linspace(0, 180, 11), np.linspace(-.15, 1.12, 10), on_rump); shell(P, inside(trouser, -.012), np.linspace(-180, 180, 17), np.linspace(.92, .29, 11), on_leg, True)
    for i, (s, n, long, wide) in enumerate([(-.10, 6, .23, .060), (.05, 6, .23, .060), (.20, 6, .23, .058), (.35, 6, .22, .056), (.50, 5, .22, .055), (.64, 5, .22, .054), (.76, 4, .22, .054), (.86, 4, .21, .055), (.95, 3, .21, .056)]):
        for j in range(n + 1): a = (j + .5 * (i % 2)) * 112 / n; lay(P if a > 1 else M, rump, a, s, .004 + .0035 * i, lambda at, m: STERN + [.18 * at[0], 0, -.22 * abs(m[0])], long * (1 + .12 * R.rand()), wide, j + 2 * i, on_rump, gilt=i > 6, back=i > 6)  # at the root of the tail one looks under them
    for i, (s, long) in enumerate([(.40, .21), (.56, .21), (.72, .22), (.88, .22)]):
        for j in range(3): a = 180 - (j + .5 * (i % 2)) * 24; lay(P if a < 179 else M, rump, a, s, .004 + .003 * i, lambda at, m: TAIL + [.3 * at[0], 0, 0], long, .058, i + j, on_rump)
    for i, (z, n, long, wide) in enumerate([(.88, 11, .17, .052), (.81, 12, .17, .052), (.74, 12, .17, .052), (.67, 12, .165, .050), (.60, 12, .16, .048), (.53, 11, .155, .046), (.470, 10, .145, .043), (.415, 9, .125, .040), (.365, 8, .105, .036), (.325, 7, .08, .031)]):
        for j in range(n): lay(P, trouser, (j + .5 * (i % 2)) * 360 / n, z, .004 + .001 * i, lambda at, m: np.array([0, .30, -1.0]), long * (1 + .15 * R.rand()), wide, j + i, on_leg, .08)
    for i, (a, l, b) in enumerate(FAN): a = math.radians(a); P.blade(b, TAIL * math.cos(a) + np.array([math.sin(a), 0, 0]), UP, l, STEER, SLOT["tail" + ("", "2")[i % 2]], SLOT["tail_"], {f"fanL{i}": 1.0}, camber=.05, bow=-.05, sabre=-.03, tilt=-5)
    M.blade((0, .36, .532), TAIL, UP, .88, STEER, SLOT["tail"], SLOT["tail_"], {"tail2": 1.0}, camber=.07, bow=-.05)


def talons(P):
    """the left foot from the hock down: shin, toes with plates on top and pads below, and their claws"""
    round_ = lambda n: lambda i, a: (i / (n - 1), 1 - abs((a + math.pi / 2) % math.tau - math.pi) / math.pi)  # along; from the sole, 0, to the top, 1
    P.rod([(r[:3], (0, -1, .2), *r[3:]) for r in SHIN], SLOT["shin"], lambda i: on_shin(SHIN[i][:3]), round_(len(SHIN)), 10)
    for toe, (base, tip), (root, end, nail) in TOES:
        joint, ahead = RIG_AT[end + "L"][1], 1 if end == "spur" else -1; far = lambda y: float(ease((ahead * (y - joint) + .03) / .06))
        P.rod([(r[:3], (0, 0, 1), *r[3:]) for r in toe], SLOT["toe"], lambda i: named(**{root + "L": 1 - far(toe[i][1]), end + "L": far(toe[i][1])}), round_(len(toe)), 8); P.rod([((base[0] + (tip[0] - base[0]) * u, base[1] + (tip[1] - base[1]) * u, z), (0, 0, 1), w, h) for u, z, w, h in HOOK], SLOT["claw"], lambda i: {nail + "L": 1.0}, round_(len(HOOK)), 8)


def beak(P):
    """the lower beak with its tongue, the roof of the mouth, and the skin at the corners between them"""
    jaw = [(-.18, .034, 1.764, .040), (0, .051, 1.768, .056), (.2, .047, 1.766, .057), (.45, .037, 1.763, .051), (.7, .026, 1.760, .040), (.88, .015, 1.757, .027), (1, .004, 1.754, .012)]; y = lambda t: -.745 - .155 * t; B, H = {"beak": 1.0}, {"head": 1.0}; at = lambda box, t, u: (SLOT[box][0] + 2 + t * 58, SLOT[box][1] + 2 + u * 28); out, floor = [], []
    for t, w, z, h in jaw: out.append([P.point((C + w * math.cos(a), y(t), z - h * math.sin(a) ** .8), B) for a in np.linspace(0, math.pi, 9)]); floor.append([out[-1][0], *(P.point((C + w * x, y(t), z - .55 * h * (1 - x * x)), B) for x in (.6, 0, -.6)), out[-1][-1]])
    for (t, *_), (v, *_), a, b, c, d in zip(jaw, jaw[1:], out, out[1:], floor, floor[1:]): P.strip(a, b, [at("horn", t, j / 8) for j in range(9)], [at("horn", v, j / 8) for j in range(9)], True); P.strip(c, d, [at("mouth", t, j / 4) for j in range(5)], [at("mouth", v, j / 4) for j in range(5)])
    P.strip(out[-1], [P.point((C, y(1.03), 1.746), B)], [at("horn", 1, .5)] * 9, [at("horn", 1, .5)], True)
    lick = [(.05, .020, 1.735), (.35, .019, 1.736), (.62, .013, 1.740), (.76, .007, 1.747), (.82, 0, 1.752)]; rows = [[P.point((C + w * x, y(t), z + .004 * (1 - x * x)), B) for x in ((1, 0, -1) if w else (0,))] for t, w, z in lick]
    for (t, *_), (v, *_), a, b in zip(lick, lick[1:], rows, rows[1:]): P.strip(a, b, [at("tongue", t, u) for u in (0, .5, 1)], [at("tongue", v, u) for u in (0, .5, 1)][:len(b)])
    roof = [(-.02, .044, 1.750), (.25, .040, 1.748), (.5, .033, 1.746), (.75, .024, 1.748), (.95, .014, 1.751)]; rows = [[P.point((C + w * x, y(t), z + .010 * (1 - x * x) * (t < .6)), H) for x in (1, .5, 0, -.5, -1)] for t, w, z in roof]
    for (t, *_), (v, *_), a, b in zip(roof, roof[1:], rows, rows[1:]): P.strip(a, b, [at("mouth", t, j / 4) for j in range(5)], [at("mouth", v, j / 4) for j in range(5)], True)
    P.strip(rows[0], floor[0], [at("throat", .5, j / 4) for j in range(5)], [at("throat", .5, j / 4) for j in range(5)])
    for m in (1, -1):
        rows = [[P.point((C + m * (w - .003), y(t), z + .004 - .003 * k), {"head": 1 - k / 2, "beak": k / 2} if 0 < k < 2 else (H, B)[k // 2]) for k in range(3)] for t, w, z in ((-.05, .050, 1.766), (.12, .048, 1.764), (.27, .044, 1.762), (.38, .039, 1.760))]
        for i in range(3): P.strip(rows[i], rows[i + 1], [at("gape", i / 3, k / 2) for k in range(3)], [at("gape", (i + 1) / 3, k / 2) for k in range(3)], m > 0)


def eye(P, s):
    """an eyeball in the skin and the lid that turns over it"""
    at, n, a = EYES[s]; up = np.cross(n, a); c = at - n * .017; ball = lambda r, u, e: c + a * (.046 * r * math.sin(u)) + (n * math.cos(e) + up * math.sin(e)) * (.034 * r * math.cos(u)); U = np.radians(np.linspace(-80, 80, 9))
    for name, r, E, bone in (("eye", 1.0, np.radians(np.linspace(-80, 80, 7)), "head"), ("lid", 1.10, np.radians(np.linspace(-84, 100, 9)), "lid" + s)):
        x, y, w, h = SLOT[name]; rows = [[P.point(ball(r, u, e), {bone: 1.0}) for u in U] for e in E]; place = lambda u, e: (x + 32 + 29 * math.sin(u) * (1 if s == "R" else -1), y + 16 - 13.5 * math.cos(u) * math.sin(e)) if name == "eye" else (x + 32 + 29 * u / 1.4, y + 2 + 28 * (e - E[0]) / (E[-1] - E[0]))
        for i in range(len(E) - 1): P.strip(rows[i], rows[i + 1], [place(u, E[i]) for u in U], [place(u, E[i + 1]) for u in U])


def plumage():
    """everything that is built, both sides; hindquarters and legs lie about x = 0, all else about C"""
    P, T, M, B = Plumage(), Plumage(), Plumage(), Plumage(); wing(P); cloak(P); stern(T, M); talons(T); beak(B); crown(B); ruff(B); eye(B, "L"); eye(B, "R"); P += P.mirrored(C); T += T.mirrored(0); T += M
    for i, w in enumerate(T.w):
        if set(w) & {"hips", "tail1", "tail2"} and T.v[i][1] < .38: T.v[i] = T.v[i] + [C * min((.38 - T.v[i][1]) / .48, 1) * sum(x for n, x in w.items() if n in ("hips", "tail1", "tail2")), 0, 0]  # the tail stands in the middle, the trunk does not
    P += T; P += B; return P


OWN = plumage()


def DROP(c, n):
    """the generated wings, which have too few feathers to fold, the lower beak, which does not close, the crest, and what was only slabs: rump, tail and legs"""
    q = np.sqrt((c[:, 0] - C) ** 2 / .165 ** 2 + (c[:, 1] + .60) ** 2 / .20 ** 2 + (c[:, 2] - 1.86) ** 2 / .135 ** 2); crest = (c[:, 2] > 1.93) & (q > 1.10) & (c[:, 1] > -.79) | (c[:, 1] > -.46) & (c[:, 2] > 1.80 + .35 * (-.30 - c[:, 1])) & (c[:, 2] > 1.84) | (c[:, 1] > -.33) & (c[:, 2] > 1.795)
    x, y, z = abs(c[:, 0] - C), c[:, 1], c[:, 2]; belly = (abs(c[:, 0]) < np.interp(z, [.50, .55, .60, .65, .70, .75, .80], [0, .03, .05, .08, .115, .155, .22])) & (y < -.25); rear = ((c - VENT) @ STERN > -.10 * (STERN @ STERN)) & (z < 1.05); return (z < .80) & ~belly | rear | (z > .97) & (z < 1.8) & (y > -.6) & (x > flank(y, z) + .02 + .05 * np.clip((z - 1.52) / .1, 0, 1)) | (x > .52) & (z > .55) | (x < .085) & (y < -.765) & (y > -.868) & (z < 1.7575) & (z > 1.60) | crest


def ADD(bm, paint): tidy(bm); leaves(bm)


dense = lambda c: np.where((c[:, 1] < -.42) & (abs(c[:, 0]) < .36) & (c[:, 2] > .92), 1.9, 1.0)  # more for the head and the lightning on the chest
UNWRAP = dressed(unfolded(evened(unwrap(dense), dense)), OWN, BAND)


HORN = np.array([[24, 18, 12], [66, 45, 21], [116, 82, 36], [164, 122, 58], [214, 176, 104]]) / 255


def horny(u, v, kind, long):
    """leg and claws, u along them, v from the sole, 0, to the top, 1: broad plates on top, small scales at the sides, pads below"""
    if kind == "claw": k = .10 + .42 * np.exp(-((v - .74) / .10) ** 2) * ease((u - .10) / .25) + .05 * hills(u * 30, 3) - .05 * v; return tone(k, SLATE * [1.0, .97, .93]) * ease((u + .02) / .16)[..., None] + tone(np.full(u.shape, .42), HORN) * (1 - ease((u + .02) / .16))[..., None]
    n = 17 * long; p = u * n + .35 * (v - .8) ** 2; i, f = np.floor(p), p % 1; plate = .60 + .16 * f - .46 * np.exp(-(np.minimum(f, 1 - f) / .085) ** 2) + .07 * hills(i * 1.7 + .5, 5) + .10 * np.exp(-((v - .80) / .10) ** 2); small = .42 + .55 * (tiles(u * n * 2.2, v * 9, 7) - 1); pad = .26 + .10 * np.cos(u * n / 4 * math.tau) + .05 * hills(u * 90 + v * 40, 8); a, b = ease((v - .56) / .06), ease((v - .22) / .10)
    return tone((small * b + pad * (1 - b)) * (1 - a) + plate * a - .10 * ease((abs(v - .56) < .05) * 1.0), HORN)


def sheet():
    """the band of painted feathers, rows from the top; the fourth channel is 1 where nothing glows"""
    im, shut = np.zeros((BAND, 1024, 3)), np.ones((BAND, 1024)); T = lambda n: np.mgrid[0:SLOT[n][3], 0:SLOT[n][2]].astype(float) / [[[SLOT[n][3]]], [[SLOT[n][2]]]]; mix = lambda a, b, k: np.array(a) * (1 - k[..., None]) + np.array(b) * k[..., None]
    for i, (n, (x, y, w, h)) in enumerate(SLOT.items()):
        k = n.rstrip("_234")
        if n == "throat": continue
        if n == "eye":
            v, u = T(n); a, b = (u - .5) * 64 / 29, (.5 - v) * 32 / 13.5; r = np.hypot(a - .10, b) * (1 + .03 * np.sin(np.arctan2(b, a - .10) * 23)); iris = mix(mix((.90, .36, .02), (1, .80, .12), ease((r - .30) / .22)), (1, .96, .52), .75 * ease((r - .50) / .16) * ease((.86 - r) / .2)); dark = np.maximum(ease((.25 - r) / .06), ease((np.hypot(a, b) - .86) / .08)); spark = ease((.17 - np.hypot(a - .32, b - .34)) / .07); im[y:y + h, x:x + w] = mix(mix(iris, (.02, .02, .025), dark), (1, 1, .92), spark); shut[y:y + h, x:x + w] = np.where(np.maximum((1 - dark), spark) > .5, .1, 1); continue
        if n == "lid": v, u = T(n); im[y:y + h, x:x + w] = tone(.26 + .10 * tiles(u * 7, (1 - v) * 5, 9) - .16 * ease((.12 - v) / .1) + .10 * np.exp(-((v - .18) / .06) ** 2), SLATE); continue
        if n == "mail": v, u = T(n); im[y:y + h, x:x + w] = tone(.10 + .30 * tiles(u * 9, v * 3.4 + .3, 5), SLATE); continue
        if k in LOOK:
            v, u = T(n); one = feather(w, h, 11 * i + 3, *LOOK[k], "cover" if k == "gilt" else k, n.endswith("_")) * {"cover2": (.80, .82, .86), "cover3": (1.16, 1.15, 1.12)}.get(n, 1); band = lambda a, b: ease((u - a) / .02) * ease((b - u) / .02)
            if k == "tail": one = mix(one, SLATE[0] * .9 + SLATE[1] * .25, np.maximum(.88 * band(.80, .915), .55 * np.maximum(band(.67, .715), band(.56, .60))))  # the bands of an eagle's tail
            if k == "gilt": one = mix(one, tone(.35 + .45 * u + .12 * hills(u * 40 + 60 * abs(v - .5), 2), GOLD), .85 * np.maximum(ease((abs(v - .5) * 2 - .52) / .2) * ease((u - .35) / .2), ease((u - .80 + .25 * abs(v - .5)) / .08)) * ease((.985 - u) / .01))
            im[y:y + h, x:x + w] = one; continue
        if n in ("toe", "shin", "claw"): v, u = T(n); im[y:y + h, x:x + w] = horny(u, v, n, w / 256); continue
        v, u = T(n); ridge = abs(v - .5) * 2
        im[y:y + h, x:x + w] = {"horn": lambda: mix(mix((.40, .26, .10), (.05, .045, .05), ease((u - .10) / .42)), (.30, .30, .33), .7 * np.exp(-((v - .5) / .10) ** 2) * ease((u - .3) / .2)), "mouth": lambda: mix(mix((.12, .012, .02), (.46, .055, .06), ease((u - .05) / .5)), (.62, .16, .14), .5 * np.exp(-((ridge % .5 - .25) / .10) ** 2)), "tongue": lambda: mix((.42, .10, .11), (.86, .42, .38), ease(u / .8) * (1 - .5 * np.exp(-(ridge / .16) ** 2))), "gape": lambda: mix((.50, .30, .09), (.40, .07, .06), ease((v - .30) / .4))}[n]()
    return np.dstack([im, shut])


BOLTS = [(.030, [(-.105, 1.335), (-.185, 1.275), (-.155, 1.262), (-.262, 1.165)]), (.034, [(-.085, 1.262), (-.030 - .10, 1.200), (-.092, 1.180), (-.150, 1.105), (-.118, 1.090), (-.205, .985)]), (.018, [(-.118, 1.150), (-.060, 1.110), (-.072, 1.085), (-.028, 1.035)]),
         (.030, [(.100, 1.340), (.185, 1.285), (.158, 1.268), (.270, 1.180)]), (.034, [(.105, 1.258), (.060, 1.205), (.102, 1.180), (.085, 1.120), (.130, 1.100), (.200, .990)]), (.018, [(.094, 1.150), (.040, 1.105), (.055, 1.078), (.018, 1.020)])]


def plumes(x, y, z, D):
    """brightness of the small feathers painted on what the generated skin left smooth: breast and belly"""
    fade = lambda v, a, b: ease((v - a) / (b - a)); round_ = np.arctan2(x, -(y + .26)); breast = tiles(round_ * .40 / .058, (1.52 - z - .05 * np.cos(round_) + .012 * np.sin(round_ * 9)) / .066, 1)
    return 1 + (breast - 1) * (1 - fade(z, 1.20 + .22 * fade(abs(x), .14, .24), 1.30 + .22 * fade(abs(x), .14, .24))) * fade(-D[..., 1] - .55 * (y + .42), -.25, .05) * (1 - fade(abs(x), .40, .44))


def PAINT(px, me): return painted(px, *atlas(me, px.shape[0]))


def painted(px, P, D, on):
    """small feathers on the smooth breast, lightning on the chest, sharper than the generated skin has it, and a dark rim round the eyes; P, D: place and direction of every texel"""
    x, y, z = P[..., 0] - C, P[..., 1], P[..., 2]; rgb = px[..., :3]; bit = lambda v, a, b: ease((v - a) / (b - a)); rgb = rgb * plumes(x, y, z, D)[..., None]; front = (D[..., 1] < -.12) & (abs(x) < .36) & (z > .92) & (z < 1.40) & (y < -.42)
    old = np.clip((rgb[..., 0] - rgb[..., 2] - .05) / .10, 0, 1) * front; plain = np.median(rgb[front & (old < .1) & on], 0); rgb = rgb * (1 - old[..., None]) + plain * old[..., None]
    d = np.min([bolt(x, z, line, wide) for wide, line in BOLTS], 0); d = np.where(front, d, 9); core, halo = np.clip(.5 - (d - .001) / .006, 0, 1), np.exp(-np.maximum(d, 0) / .022) * .5; k = np.maximum(core, halo)[..., None]; hot = np.clip(-d / .008, 0, 1)[..., None]
    rgb = rgb * (1 - k) + (np.array([1, .80, .22]) * (1 - hot) + np.array([1, .97, .72]) * hot) * k; glow = np.maximum(core, .45 * halo)
    for e, n, a in EYES.values(): d = np.hypot((P - e) @ a / .052, (P - e) @ np.cross(n, a) / .041); k = ease((1.10 - d) / .25) * (D @ n > 0) * (abs((P - e) @ n) < .035); rgb = rgb * (1 - k[..., None]) + np.array([.035, .035, .042]) * k[..., None]
    px[..., :3] = rgb; px[..., 3] = np.minimum(px[..., 3], 1 - .9 * glow); px[-BAND:] = sheet()[::-1]; print("GLOW painted %.2f %%" % (100 * float((glow > .5).mean()))); return px


def WEIGHTS(co, W, B, tri, back):
    """the generated skin follows trunk, neck, head and the root of the tail alone; what is built hangs on the bones it was built with"""
    at, joint, mine = {b: i for i, b in enumerate(B)}, {b: (np.array(h), np.array(t)) for b, _, h, t in BONES}, ("hips", "chest", "neck1", "neck2", "head", "tail1"); own = W[:, [at[b] for b in mine]]; pull = np.stack([reach(co, joint[b]) for b in mine], 1) ** -6.0; W = np.zeros_like(W); W[:, [at[b] for b in mine]] = own + pull / pull.sum(1, keepdims=True) * np.maximum(1 - own.sum(1), 0)[:, None]; W = OWN.hang(co, W, at)
    for a, b in (("hips", "belly"), ("chest", "breast")): W[:, at[b]] += W[:, at[a]]; W[:, at[a]] = 0
    return W
# </skin>


BACKS = lambda c: np.concatenate([~((c[:-len(OWN.f), 1] < -.42) & (abs(c[:-len(OWN.f), 0] - C) < .36) & (c[:-len(OWN.f), 2] > .92) & (c[:-len(OWN.f), 2] < 1.42)), np.zeros(len(OWN.f), bool)])  # the lightning would shine out of its back, and feathers have two sides as it is
RIG = Rig(BONES); WINGS = {s: Wing(RIG, s, ("arm" + s, "fore" + s, "hand" + s), [(f"quill{s}{i}", q[0] + s) for i, q in enumerate(QUILLS)], {f"quill{s}{i}": f"tip{s}{i}" for i in range(FINGERS)}, {f"quill{s}{n}" if isinstance(n, int) else n + s: v for n, v in SHUT.items()}) for s in "LR"}
SIDE = "fold lift sweep twist elbow wrist fan droop hand bend out fwd up heel toe air tuck reach rise flex grip splay".split()
D = Dial("deep wide lid x y z pitch roll yaw bend tilt twirl neck1 neck2 crane nod tip look hx hy hz beak crest tailx taily tailz spread free " + " ".join(n + s for s in "LR" for n in SIDE))


def stance(p, k):
    """trunk, neck and head: deep and wide swell or flatten the trunk; the head's aim is given in the world, the neck shares the turn between chest and head"""
    p.size["belly"] = (1 + k.wide * .7, 1 + k.deep * .8, 1); p.size["breast"] = (1 + k.wide, 1 + k.deep, 1); p.shift(k.x, k.y, k.z); p.turn("hips", k.pitch, k.roll, k.yaw); p.turn("chest", k.bend, k.tilt, k.twirl)
    aim = turn(k.nod, k.tip, k.look); r = vector(world(p, "chest")[1].T @ aim); p.local["neck1"] = share(r, .3) @ turn(k.neck1, k.crane); p.local["neck2"] = share(r, .3) @ turn(k.neck2, -k.crane * .5); p.local["head"] = world(p, "neck2")[1].T @ aim


def body(p, v, o):
    """v: the pose; o: small motion on top of it, through which the head stays where v alone would hold it"""
    k = D.read(v + o); stance(p, k); still = Pose(RIG); stance(still, D.read(v)); gap = (world(still, "head")[0] - world(p, "head")[0]) * (1 - k.free) + [k.hx, k.hy, k.hz]
    for n in ("neck1", "neck2", "head"): p.slide(n, *(world(p, RIG.P[n])[1].T @ gap / 3))
    for s in "LR": p.local["lid" + s] = spin(EYES[s][2], -133 * (1 - min(max(k.lid, 0), 1)))
    p.turn("beak", 44 * k.beak); p.turn("crest1", k.crest * .6); p.turn("crest2", k.crest); p.turn("crest3", k.crest * .9); p.turn("tail1", k.tailx, k.taily, k.tailz); p.turn("tail2", k.tailx * .5, k.taily * .5, k.tailz * .6)
    for i in range(len(FAN)):
        for s, m in (("L", 1), ("R", -1)): p.local[f"fan{s}{i}"] = spin(UP, -k.spread * m * (i + .6) / len(FAN)) @ turn(k.tailx * .15 * i / len(FAN))
    at, G = world(p, "hips")
    for s, m in (("L", 1), ("R", -1)):
        w = {n: getattr(k, n + s) for n in SIDE}; WINGS[s].put(p, **{n: w[n] for n in SIDE[:10]})
        F, ball, toe, spur = (RIG.H[n + s] for n in ("foot", "toes", "claws", "spur")); R = turn(w["heel"], 0, w["toe"] * m); on = ball + [w["out"] * m, w["fwd"], w["up"]] + R @ (F - ball)  # on the ground it rolls over the ball
        A = G @ turn(w["flex"]); off = at + G @ (F - RIG.H["hips"] + [w["tuck"] * m, w["reach"], w["rise"]]); a = min(max(w["air"], 0), 1); R = share(vector(A @ R.T), a) @ R; goal = on * (1 - a) + off * a
        room = 90 * a + math.degrees(math.asin(min(max(w["up"], 0) / .36, 1))); grip = min(w["grip"], room) if w["heel"] >= 0 else w["grip"]; bend = min(room - grip - w["heel"], 0) + grip  # near the ground the toes stay flat
        T = R @ turn(bend); a_ball = goal + R @ (ball - F); a_toe = a_ball + T @ (toe - ball); claw = T @ turn(grip * .8); tip = min((a_toe + claw @ ((CLAW + q) * [m, 1, 1] - toe))[2] for q in KNUCKLE); pad = min((goal + R @ (np.array([.31 * m, y, .008]) - F))[2] for y in (-.52, -.40)); heel = goal + R @ (spur - F) + R @ turn(-grip * .8) @ (SPUR * [m, 1, 1] - spur)
        goal = goal - [0, 0, min(a_ball[2] - ball[2], a_toe[2] - toe[2], tip, pad, heel[2], 0)]  # nothing of it goes through the ground
        leg(p, ("thigh" + s, "shank" + s, "foot" + s), goal, R, w["splay"] * m); p.local["ankle" + s] = share(vector(p.local["foot" + s]), .5); p.turn("toes" + s, bend); p.turn("claws" + s, grip * .8); p.turn("spur" + s, -grip * .8)


CLAW, SPUR, HEM = np.array([.383, -.842, 0]), np.array([.244, .106, 0]), np.array([.260, -.160, .20]); KNUCKLE = [(0, 0, 0), (0, .015, .081), (0, .046, .109), (0, .07, .116)]  # from the point of the front claw up over its back


TUFT = {b: np.array([q for q, w in zip(OWN.v, OWN.w) if b in w]) for b in ("crest1", "crest2", "crest3")}


def settle(p):
    """tail and feathers bend against the ground"""
    above(p, "tail1", "tail2", (0, 1.11, .075), .03)
    for s, m in (("L", 1), ("R", -1)):
        above(p, "hem" + s, "hem" + s, HEM * [m, 1, 1], .055)
        for i in range(len(FAN)): above(p, f"fan{s}{i}", f"fan{s}{i}", RIG.T[f"fan{s}{i}"], .03)
    for b, q in TUFT.items(): rolled(p, b, q, (0, 1, 0))
    for s, m in (("L", 1), ("R", -1)):
        to = lambda q: q if m > 0 else np.array([2 * C - q[0], q[1], q[2]])
        for i, (_, b, d, l) in enumerate(QUILLS):
            q = f"quill{s}{i}"; lie = .040 + .002 * i
            if i < FINGERS: above(p, q, q, to(b + d * l * .5), lie); above(p, f"tip{s}{i}", f"tip{s}{i}", to(b + d * l), lie)
            else: above(p, q, q, to(b + d * l), lie)


def beat(k, s): """how far a wing has swept towards the belly, degrees"""; a = math.radians(k.__dict__["twist" + s]); return k.__dict__["sweep" + s] * math.cos(a) - k.__dict__["lift" + s] * math.sin(a)


LEAD = dict(z=.03, y=.02, pitch=.03, roll=.03, yaw=.03, bend=.015, twirl=.01, elbow=-.02, wrist=-.035, fan=-.03, crest=-.03, tailx=-.04, tailz=-.05)
ROC = Actor(RIG, D, body, [("tail1", 1.6, .35, 22), ("tail2", 2.2, .30, 24), ("hemL", 3.0, .22, 20), ("hemR", 3.2, .22, 20), ("crest1", 3.2, .22, 16), ("crest2", 2.8, .22, 18), ("crest3", 2.3, .24, 20)], [(lambda v, s=s: beat(D.read(v), s), n + s, g, f, .55, most) for s in "LR" for n, g, f, most in (("droop", .5, 4.2, 15), ("bend", 1.0, 3.6, 34), ("wrist", .4, 5.5, 12))], LEAD, settle)

# ---- standing
READY = D(y=.37, z=.02, pitch=21, yaw=4, bend=-4, neck1=9, neck2=-6, nod=3, crest=-2, tailx=-4, spread=12, fold=.64, lift=17, sweep=-7, twist=-3, hand=.03, elbow=0, wrist=2, fwdL=.28, fwdR=.42, toe=3)
CALM = D(y=.26, z=-.02, pitch=4, bend=-2, neck1=2, neck2=-6, nod=2, crest=-10, tailx=6, spread=3, fold=1, fwdL=.24, fwdR=.29)


def darts(t, *ks, quick=.10):
    """a bird's head: it rests, then is somewhere else all at once; ks: (time, value)"""
    a = ks[0][1]
    for (at, b) in ks[1:]: a = a + (b - a) * ramp(t, at, at + quick)
    return a


def ready(t, T=5 / 3):
    """rocks on its feet like a boxer, pumps its shoulders, eyes the foe now from here, now from there, and hisses once"""
    w = lambda lag, n=1: wave(t, T / n, lag) - wave(0, T / n, lag); go = lambda *v: darts(t, *zip((0, .27, .73, 1.17, 1.50), (0, *v, 0))); hiss = bump(t, 1.29, .17)
    return D(x=.030 * w(.20), y=.046 * w(.0), z=.029 * w(.08, 2), roll=2.2 * w(.24), yaw=2.2 * w(.12), pitch=2.4 * w(.10), bend=-3.0 * w(.20), twirl=-1.8 * w(.24), hx=go(.050, -.050, .012), hy=go(-.055, .050, -.085), hz=go(-.035, .030, -.050), tip=go(11, -10, 3), look=go(-9, 9, 0), nod=go(2, -5, 6) - 4 * hiss,
             beak=.45 * hiss, crest=14 * bump(t, .36, .22) + 20 * bump(t, 1.30, .30), tailx=3 * w(.30, 2), tailz=6 * w(.35), spread=5 * w(.3), liftL=4.5 * w(.16, 2), liftR=4.5 * w(.20, 2), fold=-.022 * w(.22, 2) - .03 * hiss, sweep=4 * w(.28), twist=3 * w(.36, 2), wrist=3 * w(.40, 2), fan=5 * hiss,
             gripL=-13 * bump(t, .50, .16) + 9 * bump(t, .72, .14), gripR=-13 * bump(t, 1.22, .15) + 9 * bump(t, 1.42, .13))


def idle(t, T=11 / 3):
    """at rest: breathes, looks about in jerks, blinks, shrugs its wings into place and shakes its tail"""
    w = lambda lag, n=1: wave(t, T / n, lag) - wave(0, T / n, lag); shrug = bump(t, 2.72, .36); go = lambda *v: darts(t, *zip((0, .45, 1.32, 1.74, 2.42), (0, *v, 0)), quick=.12); blink = max(bump(t, .50, .09), bump(t, 1.80, .09), bump(t, 2.47, .10), .9 * bump(t, 3.30, .10))
    return D(deep=.030 * w(.2, 2), wide=.022 * w(.24, 2), x=.014 * w(0), z=.008 * w(.1, 2) + .025 * shrug, roll=1.2 * w(.05), pitch=.9 * w(.3, 2), bend=1.0 * w(.4, 2) - 4 * shrug, look=go(34, 25, -31), tip=go(-7, 12, 8), nod=go(4, 10, -4), hx=go(.02, .02, -.02), hy=go(-.02, -.05, .0), lid=blink, crest=16 * bump(t, .62, .3) + 24 * shrug,
             fold=-.13 * shrug + .010 * w(.2, 2), lift=13 * shrug + 1.0 * w(.2, 2), sweep=7 * shrug, fan=8 * shrug, tailx=2 * w(.2, 2) + 6 * shrug, spread=16 * shrug, tailz=4 * w(.3) + 11 * bump(t, 2.95, .16) - 11 * bump(t, 3.13, .16), gripR=-9 * bump(t, 1.15, .2) + 6 * bump(t, 1.38, .16))


# ---- moving
def thrust(f, hold=.60):
    """a walking bird's head, f 0 where a foot lands: 1 shot forward, then held in space while the body walks up to it, -1, and shot forward again"""
    u = f % 1; m = -2 / hold
    if u < hold: return 1 + m * u
    u = (u - hold) / (1 - hold); m *= 1 - hold; return -1 + m * u + (6 - 3 * m) * u * u + (2 * m - 4) * u ** 3


def walk(T=5 / 6, speed=1.3, duty=.62):
    half = speed * T * duty / 2; base = D(y=.25, z=-.070, pitch=7, bend=-5, neck1=6, neck2=-8, nod=3, crest=-6, tailx=6, spread=4, fold=.95, lift=2.5, sweep=1)
    def feet(t):
        k = thrust(2 * t / T); v = D(base, neck1=6 + 13 * k, neck2=-8 - 11 * k, crest=-6 * k)
        for s, lag in (("L", 0), ("R", .5)): f, u, h, g = step(t / T + lag, duty, half, .27, curl=62); v = D(v, **{"fwd" + s: f + .34, "up" + s: u, "heel" + s: h, "grip" + s: g, "out" + s: -.09, "toe" + s: 3})
        return v
    def sway(t):
        f = t / T; c = lambda at, n=1: math.cos(math.tau * n * (f - at)); left = c(.31)  # the left foot carries at .31
        return D(x=.066 * left, z=-.030 * c(.07, 2), roll=6.5 * c(.29), yaw=-7 * c(.02), pitch=2.0 * c(.10, 2), bend=-1.8 * c(.16, 2), twirl=10 * c(.05), tilt=-4.4 * c(.33), hx=.030 * c(.33), hy=-.025 * thrust(2 * f), hz=-.008 * c(.1, 2), nod=1.5 * c(.32, 2), foldL=.03 * c(.2, 2), foldR=.03 * c(.2, 2), liftL=5 * c(.12), liftR=-5 * c(.12), lift=0, sweep=3 * c(.18, 2), tailz=7 * c(.08), taily=-6 * c(.33), tailx=3 * c(.2, 2))
    return ROC.clip(T, 1, feet, sway)


def flap(f, up=-60, down=38, fold=.10, bent=.30, twist=20, tilt=18):
    """numbers of both wings in flight, f 0 at the top of the beat: open and leading edge down on the way down, half shut and edge up on the way up"""
    c = lambda at: math.cos(math.tau * (f - at)); return dict(sweep=(up + down) / 2 - (down - up) / 2 * c(0), fold=fold - bent * c(.26), hand=-.10 * c(.30), twist=twist + tilt * c(.25), elbow=10 + 14 * c(.78), wrist=10 + 22 * c(.82), fan=8 + 9 * c(.27))


def run(T=2 / 3):
    """low over the ground on slow, heavy beats, legs stretched back under the tail, feet shut to fists"""
    base = D(y=.60, z=.40, deep=-.17, wide=-.04, pitch=71, bend=-10, neck1=-4, neck2=-12, nod=8, crest=-40, tailx=-25, spread=26, lift=-12, air=1, tuck=-.10, reach=.23, rise=.0, flex=84, grip=72)
    def wings(t): f = t / T; c = lambda at: math.cos(math.tau * (f - at)); return D(base, lift=-12 + 9 * c(.36), **flap(f))
    def sway(t): f = t / T; c = lambda at: math.cos(math.tau * (f - at)); return D(z=-.080 * c(.24), y=-.035 * c(.42), pitch=4.5 * c(.02), bend=-5 * c(.30), deep=.03 * c(.45), hz=-.030 * c(.27), hy=-.015 * c(.4), nod=1.5 * c(.2), tailx=9 * c(.55), spread=8 * c(.25), rise=.030 * c(.37), reach=.02 * c(.5), flex=9 * c(.42), grip=8 * c(.5), roll=1.0 * math.sin(math.tau * f))
    return ROC.clip(T, 1, wings, sway)


# ---- fighting
R_ = lambda **k: D(READY, **k)
# coils its neck, stabs, tears at what it has got and is out again while the body still swings on
STRIKE = [(0, READY), (.12, R_(y=.46, z=-.12, deep=.03, pitch=10, bend=-8, yaw=-3, neck1=-14, neck2=12, nod=12, beak=.1, crest=12, hand=0, fold=.44, lift=22, sweep=0, twist=2, tailx=0)),
          (.26, R_(y=.52, z=-.14, deep=.05, pitch=3, bend=-11, yaw=-7, neck1=-30, neck2=25, nod=16, look=5, beak=.6, crest=20, hand=0, fold=.28, lift=32, sweep=-8, twist=0, tailx=8, spread=22)),
          (.40, R_(y=.49, z=.0, deep=-.03, pitch=23, bend=5, yaw=7, neck1=22, neck2=8, nod=14, look=-2, beak=.12, crest=-26, hand=0, fold=.16, lift=36, sweep=-32, twist=4, elbow=2, tailx=-16, spread=34), 1.3),
          (.465, R_(y=.47, z=-.06, pitch=26, bend=3, yaw=8, neck1=-2, neck2=6, nod=26, tip=13, look=9, beak=.0, crest=-14, hand=0, fold=.20, lift=32, sweep=-38, twist=4, tailx=-20, spread=30)),
          (.53, R_(y=.46, z=-.10, pitch=23, bend=0, yaw=7, neck1=-8, neck2=4, nod=15, tip=-15, look=-11, beak=.0, crest=12, hand=0, fold=.34, lift=24, sweep=-20, twist=2, tailx=-12)),
          (.61, R_(y=.43, z=-.09, pitch=20, bend=-2, yaw=6, neck1=0, neck2=0, nod=8, tip=6, look=5, beak=.15, crest=4, hand=0, fold=.50, lift=16, sweep=-4, twist=0, tailx=-6)), (1.0, READY)]

# a wingbeat carries it off the ground; the left foot is drawn up, thrown out and rakes down, lands, and is brought home in a step
RAKE = dict(fwdR=.36, upR=.16, heelR=36, gripR=26, airR=.7, riseR=.04, reachR=.08, flexR=30)
KICK = [(0, READY), (.12, R_(y=.46, z=-.20, deep=-.03, pitch=24, roll=-3, yaw=8, bend=-6, neck1=12, neck2=-10, nod=2, beak=.3, crest=10, hand=0, fold=.08, lift=42, sweep=-26, twist=4, elbow=2, wrist=4, tailx=-4)),
        (.25, R_(x=-.05, y=.44, z=.04, deep=.04, pitch=0, roll=-6, yaw=16, bend=-8, neck1=4, neck2=0, nod=4, beak=.5, crest=16, hand=0, fold=-.02, lift=-14, sweep=14, twist=34, elbow=10, wrist=8, fan=8, tailx=10, spread=26, fwdL=.10, upL=.50, outL=-.06, heelL=12, gripL=56, upR=.03, heelR=38, gripR=10)),
        (.40, R_(x=-.05, y=.25, z=.24, pitch=-24, roll=-10, yaw=-10, bend=6, neck1=20, neck2=6, nod=14, tip=6, beak=1.0, crest=22, hand=0, fold=.0, liftL=34, liftR=46, sweepL=-40, sweepR=-30, twist=-4, elbow=-4, wrist=-8, fan=14, tailx=14, spread=40, fwdL=-.47, upL=1.10, outL=-.22, heelL=-52, gripL=-18, fwdR=.36, upR=.20, heelR=48, gripR=30, airR=.85, riseR=.06, reachR=.10, flexR=38), 1.15),
        (.47, R_(x=-.05, y=.22, z=.18, pitch=-10, roll=-8, yaw=-18, bend=8, neck1=16, neck2=4, nod=20, tip=8, beak=.85, crest=8, hand=0, fold=-.02, liftL=40, liftR=44, sweepL=-34, sweepR=-22, twist=-2, elbow=-4, wrist=-8, fan=14, tailx=12, spread=36, fwdL=-.42, upL=.66, outL=-.24, heelL=-12, gripL=42, **RAKE)),
        (.53, R_(x=-.04, y=.29, z=.02, pitch=4, roll=-3, yaw=-12, bend=2, neck1=10, neck2=-2, nod=16, tip=4, beak=.6, crest=-4, hand=0, fold=.06, lift=30, sweep=-14, twist=8, elbow=2, wrist=0, fan=10, tailx=6, spread=28, fwdL=-.24, upL=.22, outL=-.17, heelL=0, gripL=16, **{**RAKE, "upR": .08, "airR": .35, "heelR": 16, "gripR": 8})),
        (.585, R_(x=-.02, y=.33, z=-.12, pitch=14, roll=1, yaw=-6, bend=-4, neck1=2, neck2=-6, nod=11, beak=.35, crest=-8, hand=0, fold=.18, lift=16, sweep=4, twist=14, elbow=8, wrist=8, tailx=2, spread=22, fwdL=-.08, outL=-.10)),
        (.67, R_(x=-.03, y=.35, z=-.22, deep=-.05, pitch=21, roll=1, yaw=-3, bend=-5, neck1=0, neck2=-8, nod=6, beak=.2, crest=-8, hand=0, fold=.36, lift=0, sweep=16, twist=14, elbow=14, wrist=18, tailx=-6, fwdL=-.08, outL=-.10, grip=8)),
        (.75, R_(x=-.085, y=.35, z=-.13, pitch=19, roll=-3, yaw=0, bend=-4, neck1=5, neck2=-7, nod=4, crest=2, hand=0, fold=.46, lift=12, sweep=6, twist=6, elbow=6, wrist=10, tailx=-6, fwdL=-.08, outL=-.10, heelL=8, gripL=4)),
        (.84, R_(x=-.095, y=.36, z=-.05, pitch=18, roll=-4, yaw=3, crest=6, fold=.54, hand=.02, lift=18, sweep=-2, fwdL=.10, upL=.25, outL=-.05, heelL=4, gripL=50)), (.93, R_(x=-.03, z=-.03, roll=-1, fwdL=.28, gripL=6)), (1.0, READY)]

# rises on two beats, hangs, drops with both feet on his chest, rides him down, mantles over him and hops home
GRASP = dict(air=0, fwd=-.29, up=1.13, out=-.14, heel=-74, grip=-14)
PRESS = dict(air=0, fwd=-.12, up=0, out=.02, heel=0, hand=0)
STOMP = [(0, READY), (.12, R_(y=.42, z=-.24, deep=-.03, pitch=30, bend=-4, neck1=14, neck2=-12, nod=0, beak=.2, crest=8, hand=0, fold=.10, lift=44, sweep=-30, twist=6, wrist=2, tailx=-10, grip=10)),
         (.25, R_(y=.46, z=.20, pitch=4, bend=-4, neck1=10, neck2=-6, nod=8, beak=.4, crest=-14, hand=0, fold=-.04, lift=-18, sweep=30, twist=36, elbow=8, wrist=2, fan=12, tailx=14, spread=30, air=.75, rise=.02, reach=-.02, flex=26, grip=34)),
         (.40, R_(y=.54, z=.64, pitch=-6, bend=-6, neck1=12, neck2=-2, nod=20, beak=.5, crest=10, hand=.05, fold=.36, lift=24, sweep=2, twist=18, elbow=16, wrist=22, tailx=10, spread=24, air=1, rise=.28, reach=-.18, flex=0, grip=48)),
         (.54, R_(y=.50, z=.90, pitch=-10, bend=-8, neck1=10, neck2=-2, nod=30, beak=.9, crest=22, hand=0, fold=-.10, lift=42, sweep=-26, twist=0, elbow=-4, wrist=-6, fan=16, tailx=18, spread=42, air=1, rise=.36, reach=-.26, flex=-24, grip=20)),
         (.70, R_(y=.10, z=.42, pitch=-20, bend=4, neck1=2, neck2=-8, nod=26, beak=1, crest=6, hand=0, fold=.0, lift=52, sweep=-30, twist=-2, elbow=-6, wrist=-10, fan=12, tailx=26, spread=46, **GRASP), 1.3),
         (.75, R_(y=.09, z=.20, pitch=-14, bend=5, neck1=-2, neck2=-12, nod=26, beak=.9, crest=-8, hand=0, fold=.0, lift=46, sweep=-18, twist=4, elbow=-6, wrist=-12, fan=10, tailx=20, spread=44, **{**GRASP, "fwd": -.27, "up": .84, "heel": -58, "grip": 44})),
         (.81, R_(y=.13, z=-.10, deep=.0, pitch=0, bend=-2, neck1=-16, neck2=-14, nod=24, hy=.04, beak=.7, crest=-22, fold=.06, lift=32, sweep=2, twist=10, elbow=0, wrist=-8, fan=6, tailx=4, spread=36, **PRESS, grip=30)),
         (.88, R_(y=.17, z=-.26, deep=-.08, wide=.05, pitch=12, bend=-11, neck1=-20, neck2=-14, nod=18, beak=.4, crest=-20, fold=.24, lift=6, sweep=26, twist=20, elbow=14, wrist=14, tailx=-14, spread=26, **PRESS, grip=34)),
         (1.02, R_(y=.18, z=-.21, deep=.02, pitch=11, bend=-11, neck1=-14, neck2=-10, nod=12, beak=.55, crest=4, fold=.26, lift=12, sweep=20, twist=16, elbow=12, wrist=14, tailx=-10, spread=26, **PRESS, grip=24)),
         (1.13, R_(y=.18, z=-.17, pitch=9, bend=-8, neck1=-6, neck2=-6, nod=8, hy=.02, beak=.3, crest=6, fold=.06, lift=38, sweep=-20, twist=8, elbow=2, wrist=2, tailx=-4, spread=24, **{**PRESS, "heel": 16}, grip=6)),
         (1.25, R_(y=.26, z=.13, pitch=4, bend=-4, neck1=8, neck2=-4, nod=6, beak=.15, crest=-4, hand=0, fold=.06, lift=-10, sweep=26, twist=32, elbow=10, wrist=6, fan=8, tailx=10, spread=26, air=0, fwdL=.09, fwdR=.18, up=.24, heel=26, grip=40)),
         (1.36, R_(y=.38, z=-.12, pitch=20, bend=-4, neck1=10, neck2=-8, fold=.42, hand=.02, lift=16, sweep=8, twist=10, tailx=-6, air=0, grip=12)), (1.5, READY)]

# draws the storm in under its wings, lifts it to the sky and throws it at the foe with wings, breast and beak
CALL = R_(y=.45, z=.07, deep=.09, wide=.05, pitch=-7, yaw=8, bend=-10, neck1=0, neck2=4, nod=-28, beak=.65, crest=20, hand=0, fold=-.08, liftL=38, liftR=46, sweepL=-34, sweepR=-20, twist=-6, elbow=0, wrist=-6, fan=16, spread=30, tailx=10, heel=20)
HURL = R_(y=.36, z=-.03, deep=-.04, pitch=15, yaw=6, bend=0, neck1=26, neck2=6, nod=-6, beak=1.1, crest=26, hand=0, fold=-.06, liftL=2, liftR=44, sweepL=48, sweepR=50, twist=10, elbow=2, wrist=0, fan=16, spread=32, tailx=-10, grip=16)
STORM = [(0, READY), (.21, R_(y=.45, z=-.17, deep=-.03, pitch=27, bend=4, neck1=6, neck2=10, nod=30, lid=.55, beak=0, crest=-30, hand=0, fold=.84, lift=2, sweep=8, twist=0, tailx=-14, spread=6)),
         (.42, R_(y=.45, z=-.06, deep=.03, pitch=12, yaw=6, bend=-4, neck1=4, neck2=6, nod=6, lid=.2, beak=.2, crest=-4, hand=0, fold=.30, liftL=20, liftR=26, sweepL=-20, sweepR=-10, twist=-2, elbow=8, wrist=12, tailx=0, spread=18, heel=8)),
         (.58, CALL), (.69, D(CALL, z=.10, deep=.12, pitch=-10, nod=-36, beak=.8, crest=26, liftL=44, liftR=52, sweepL=-42, sweepR=-28, fan=20, heel=26)), (.80, HURL, 1.2),
         (.87, D(HURL, y=.32, z=-.06, deep=-.08, pitch=19, nod=-2, beak=1.15, crest=30, liftL=-3, liftR=40, sweepL=58, sweepR=60, wrist=5, fan=20, grip=22)), (1.06, D(HURL, y=.33, z=-.05, deep=-.05, pitch=17, liftL=1, liftR=43, sweepL=53, sweepR=55, beak=1.0, fan=17)),
         (1.25, R_(y=.38, z=-.10, pitch=19, bend=-3, neck1=10, neck2=-2, nod=6, beak=.3, crest=4, fold=.34, hand=0, liftL=6, liftR=20, sweep=22, twist=10, elbow=10, wrist=12, tailx=-4, spread=20, grip=4)), (1.5, READY)]


def tremble(t, a, b, k=1.0, f=17):
    """a shiver through feathers and head between a and b"""
    g = k * ramp(t, a, a + .12) * (1 - ramp(t, b - .15, b)); q = lambda n: math.sin(math.tau * f * t / 1.6 * n + n)
    return D(nod=1.6 * g * q(1.0), look=1.3 * g * q(.83), tip=1.5 * g * q(.71), beak=.07 * g * q(1.2), lift=1.6 * g * q(.9), droopL=5 * g * q(1.13), droopR=5 * g * q(1.03), fan=2.5 * g * q(.8), crest=5 * g * q(1.07), bend=.8 * g * q(.6), z=.004 * g * q(.9))


# draws breath deep down, throws its wings and its head open and screams; the wings go on opening while it does
OPEN = R_(y=.27, z=.10, deep=-.05, pitch=-6, yaw=7, bend=-8, neck1=14, neck2=6, nod=-23, beak=1.18, crest=28, hand=0, fold=-.19, liftL=10, liftR=30, sweepL=-40, sweepR=6, twistL=6, twistR=-19, elbow=-2, wrist=-4, fan=22, spread=46, tailx=14, heel=19)
SCREAM = [(0, READY), (.20, R_(y=.43, z=-.17, deep=.06, pitch=24, bend=0, neck1=-6, neck2=12, nod=20, lid=.4, beak=.05, crest=-18, hand=0, fold=.80, lift=6, sweep=4, twist=0, elbow=4, wrist=4, tailx=-10, spread=4)),
          (.37, R_(y=.46, z=-.21, deep=.13, wide=.04, pitch=27, bend=2, neck1=-10, neck2=16, nod=28, lid=.7, beak=.05, crest=-26, hand=0, fold=.86, lift=3, sweep=6, twist=0, elbow=6, wrist=6, tailx=-14, spread=2)),
          (.56, OPEN, 1.15), (.65, D(OPEN, y=.24, z=.12, deep=-.07, pitch=-9, nod=-28, beak=1.25, crest=33, fold=-.24, liftL=15, liftR=35, fan=28, spread=54, heel=25)), (.95, D(OPEN, look=-7, tip=4)), (1.28, D(OPEN, z=.07, look=8, tip=-4, nod=-17, beak=1.08, fold=-.22, liftL=13, liftR=33, fan=26, heel=14)),
          (1.52, R_(y=.39, z=-.11, pitch=19, bend=-3, neck1=10, neck2=-2, nod=6, beak=.3, crest=0, hand=0, fold=.34, liftL=10, liftR=20, sweepL=-4, sweepR=6, twist=2, elbow=8, wrist=12, tailx=-6, spread=16, heel=0)), (11 / 6, READY)]

THREAT = R_(y=.40, z=.06, yaw=16, pitch=18, bend=-8, neck1=28, neck2=-10, nod=8, look=-4, beak=.6, crest=22, tailx=8, spread=34, fold=-.04, hand=0, liftL=30, sweepL=-44, twistL=6, liftR=46, sweepR=4, twistR=-18, elbow=0, wrist=0, fan=14)


def charge(t, T=7 / 6):
    """wings up and open, the near one to the side, the far one behind the head; it swells, shakes its feathers and thrusts the head forward"""
    w = lambda lag, n=1: wave(t, T / n, lag); q = lambda n, lag=0: math.sin(math.tau * (n * t / T + lag)); jab = bump(t, .50, .24)
    return D(y=.022 * w(.2) - .03 * jab, z=.030 * w(.0), pitch=2.5 * w(.05) + 3 * jab, bend=-3.0 * w(.15), roll=1.2 * w(.3), hy=-.055 * jab + .012 * w(.2), hz=-.045 * jab + .010 * w(.0), nod=5 * jab + .7 * q(7), tip=5 * w(.35), beak=.45 * jab + .10 * w(.1) + .03 * q(8), crest=6 * w(.2) + 8 * jab + 2 * q(9), tailx=5 * w(.3), spread=7 * w(.15),
             liftL=7 * w(.12) + .8 * q(11), liftR=7 * w(.17) + .8 * q(11, .4), fold=-.04 * w(.2), sweepL=-5 * w(.05), sweepR=5 * w(.10), wrist=6 * w(.3), fan=5 * w(.25), droopL=3 * q(10) + 2 * w(.4), droopR=3 * q(10, .3) + 2 * w(.4), gripL=9 * jab, gripR=9 * jab)


SHIELD = R_(y=.44, z=-.13, pitch=2, yaw=-3, bend=8, neck1=-40, neck2=34, nod=8, hy=.17, hz=-.12, crest=-60, spread=16, fan=-8, twist=0, fold=-.03, handL=.44, handR=.36, sweepL=78, sweepR=70, elbowL=74, elbowR=76, wristL=34, wristR=30, liftL=50, liftR=44)


def guard(t, T=5 / 3):
    """breathes behind its wings, leans into them, and looks over the edge"""
    w = lambda lag, n=1: wave(t, T / n, lag); q = lambda n: math.sin(math.tau * n * t / T); peep = bump(t, .86, .36)
    return D(y=-.020 * w(.05), z=.016 * w(.0), pitch=1.6 * w(.08), bend=1.6 * w(.18), roll=1.4 * w(.3), hz=.045 * peep, hy=-.01 * w(.1), sweepL=2.5 * w(.2), sweepR=2.5 * w(.26), liftL=3 * w(.12), liftR=3 * w(.18), elbow=2.0 * w(.28), wrist=2.5 * w(.36), droop=2.5 * w(.45) + .8 * q(9), look=7 * darts(t, (0, 0), (.62, 1), (.98, -.8), (1.22, 0)), tip=6 * darts(t, (0, 0), (.62, 1), (.98, -.6), (1.22, 0)), crest=16 * peep, tailz=5 * w(.3), spread=4 * w(.2), nod=1.0 * w(.5))


FLINCH = [(0, READY), (.08, R_(lid=.75, y=.50, z=-.12, pitch=-3, roll=5, yaw=-10, bend=-12, twirl=-8, neck1=-18, neck2=-14, nod=-24, tip=18, look=-22, beak=.95, crest=-24, foldL=.16, liftL=30, sweepL=-8, foldR=.24, liftR=16, sweepR=-22, twist=0, elbow=2, wrist=0, tailx=12), .9),
          (.15, R_(lid=.5, y=.53, z=-.16, pitch=-1, roll=6, yaw=-12, bend=-12, twirl=-9, neck1=-16, neck2=-8, nod=-16, tip=20, look=-18, beak=.8, crest=-20, foldL=.14, liftL=34, sweepL=-12, foldR=.22, liftR=18, sweepR=-26, twist=0, tailx=14)),
          (.28, R_(y=.42, z=-.13, pitch=19, roll=-1, yaw=3, bend=-2, twirl=2, neck1=10, neck2=-2, nod=12, tip=-6, look=6, beak=.3, crest=4, fold=.46, lift=2, sweep=24, elbow=12, wrist=14, tailx=-8)), (.5, READY)]

DAZE = R_(y=.38, z=-.05, pitch=29, yaw=0, bend=7, neck1=30, neck2=24, nod=34, hz=-.05, free=1, lid=.5, beak=.5, crest=-34, tailx=-12, spread=4, fold=.52, hand=.04, lift=-12, sweep=-2, twist=2, elbow=8, wrist=12, droop=6, fwdL=.30, fwdR=.40, out=.05)


def stagger(t, T=5 / 3):
    """sways from foot to foot, the head hangs and swings after the breast in a loose eight; once it is pulled up to find the foe, and sinks again"""
    w = lambda lag, n=1: wave(t, T / n, lag); left, right = bump(t, .44, .26), bump(t, 1.27, .26); up = ramp(t, .90, 1.02) * (1 - ramp(t, 1.14, 1.52)); limp = 1 - .7 * up
    return D(x=.105 * w(.0), y=.035 * w(.15, 2), z=-.022 * w(.1, 2) - .030 * (left + right), roll=8.5 * w(.05), yaw=7 * w(.13), pitch=3.5 * w(.2, 2) - 5 * up, bend=3 * w(.28, 2), tilt=6 * w(.12), twirl=-6 * w(.18), deep=.035 * w(.1, 2), wide=.02 * w(.1, 2),
             hx=.055 * w(.24) * limp, hy=.02 * w(.3, 2), hz=.040 * w(.27, 2) * limp + .10 * up, crane=6 * w(.22), nod=8 * w(.30, 2) * limp - 30 * up, tip=23 * w(.26) * limp, look=15 * w(.30) * limp, lid=-.42 * up + .12 * w(.3, 2), beak=.12 * w(.3, 2) + .10 * up, crest=5 * w(.4, 2) + 22 * up,
             liftL=-6 * w(.12) + 26 * left, liftR=6 * w(.12) + 26 * right, sweepL=6 * w(.3), sweepR=-6 * w(.3), foldL=-.16 * left, foldR=-.16 * right, wrist=6 * w(.3, 2), droop=5 * w(.4, 2), tailz=11 * w(.3), taily=-6 * w(.2), upR=.085 * left, heelR=16 * left, gripR=34 * left, upL=.085 * right, heelL=16 * right, gripL=34 * right)


# reels, its knees give way, it falls forward on its breast and the wings come down after it
DEAD = D(x=.06, y=.42, z=-.355, deep=-.32, wide=.08, lid=1, pitch=72, roll=14, yaw=10, bend=2, tilt=4, twirl=6, neck1=34, neck2=16, nod=2, tip=84, look=24, hz=.018, beak=.32, crest=-60, tailx=-62, tailz=6, spread=20, foldL=.05, foldR=.06, liftL=-30, liftR=-8, sweepL=1, sweepR=42, twistL=-14, twistR=8, elbowL=15, elbowR=0, wristL=-16, wristR=-10, air=1, tuckL=.06, reachL=.02, riseL=.58, flexL=-68, gripL=34, tuckR=.02, reachR=.22, riseR=.06, flexR=74, gripR=34)
FALL = [(0, READY), (.10, R_(y=.46, z=-.10, pitch=-4, roll=4, yaw=-8, bend=-12, neck1=-10, neck2=-12, nod=-26, tip=12, look=-10, lid=.6, beak=1.0, crest=-10, fold=.12, lift=30, sweep=-14, twist=0, elbow=0, wrist=-4, hand=0, tailx=10)),
        (.32, R_(y=.50, z=-.04, deep=.08, pitch=-12, roll=-6, yaw=4, bend=-12, neck1=-4, neck2=-10, nod=-38, tip=-14, look=14, lid=.2, beak=1.15, crest=16, fold=-.06, hand=0, liftL=44, liftR=30, sweepL=-16, sweepR=-12, twist=0, elbow=-4, wrist=-8, fan=12, spread=34, tailx=16, heelL=14, heelR=4)),
        (.54, R_(x=.03, y=.44, z=-.16, deep=.0, pitch=14, roll=6, yaw=8, bend=0, neck1=16, neck2=10, nod=8, tip=14, look=16, lid=.5, beak=.8, crest=-12, fold=.16, hand=0, liftL=16, liftR=28, sweepL=-6, sweepR=-10, twist=6, elbow=12, wrist=18, tailx=4, heelL=16, heelR=22)),
        (.74, D(DEAD, z=-.20, deep=-.02, wide=0, lid=.8, pitch=46, roll=12, nod=34, tip=34, look=18, neck1=14, neck2=8, hz=.03, beak=.7, crest=-20, foldL=.0, foldR=.10, liftL=26, liftR=20, sweepL=-26, sweepR=-22, twistL=0, twistR=0, elbowL=-6, elbowR=-4, wristL=-16, wristR=-14, tailx=-6, air=.75, riseL=.52, riseR=.385, reachR=.10, flexL=-40, flexR=50, heel=30)),
        (.90, D(DEAD, z=-.33, deep=-.26, wide=.06, lid=.95, pitch=71, roll=12, nod=20, tip=62, neck1=26, neck2=14, hz=.05, beak=.6, crest=-20, foldL=-.02, foldR=.05, liftL=16, liftR=12, sweepL=-20, sweepR=-10, twistL=-6, twistR=0, elbowL=-10, elbowR=-8, wristL=-26, wristR=-24, tailx=-14), 1.1),
        (1.00, D(DEAD, z=-.325, deep=-.24, roll=17, pitch=70, nod=-4, tip=80, hz=.055, beak=.5, crest=-50, liftL=-22, sweepL=-2, elbowL=6, wristL=-26, liftR=-2, sweepR=20, twistR=4, elbowR=-4, wristR=-30, tailx=-44)), (1.10, D(DEAD, z=-.355, deep=-.34, wide=.09, roll=13, nod=2, hz=.02, beak=.38, liftL=-33, sweepR=45, wristR=-2, tailx=-60)), (1.24, DEAD), (5 / 3, D(DEAD, beak=.26))]


def last_breath(t):
    """after the fall one hand still shivers, less and less"""
    k = ramp(t, 1.06, 1.14) * (1 - ramp(t, 1.18, 1.56)); return D(droopL=5 * k * math.sin(math.tau * 9 * t), wristL=-2.5 * k * math.sin(math.tau * 9 * t + .6), gripR=8 * bump(t, 1.34, .14))


# a clip lasts a multiple of 1/6 s: whole frames at 24 and at 30 per second
CLIPS = {"ready": ROC.clip(5 / 3, 1, [(0, READY)], ready), "idle": ROC.clip(11 / 3, 1, [(0, CALM)], idle), "strike": ROC.clip(1.0, 0, STRIKE), "strike_b": ROC.clip(1.0, 0, KICK), "heavy": ROC.clip(1.5, 0, STOMP), "cast": ROC.clip(1.5, 0, STORM, lambda t: tremble(t, .25, .62, .5) + tremble(t, .82, 1.2)),
         "charge": ROC.clip(7 / 6, 1, [(0, THREAT)], charge), "guard": ROC.clip(5 / 3, 1, [(0, SHIELD)], guard), "hit": ROC.clip(.5, 0, FLINCH), "stagger": ROC.clip(5 / 3, 1, [(0, DAZE)], stagger), "fall": ROC.clip(5 / 3, 0, FALL, last_breath, back=False), "walk": walk(), "run": run(), "roar": ROC.clip(11 / 6, 0, SCREAM, lambda t: tremble(t, .56, 1.42))}
