"""Cave bat: hangs in the air on real wingbeats, bites, claws and drops on its prey. Its arms, sails, tail, eyelids and the long fur over shoulders, back and haunches are built here, on the generated trunk."""
import math
from .chains import unwrap
from .motion import Pose, Rig, arc, np, turn, wave
from .winged import FLIP, Actor, Curve, Dial, Plumage, above, agree, atlas, basis, bump, dressed, ease, evened, frame, leg, ramp, share, soften, spin, tidy, tone, unfolded, vector, world

HEIGHT, FACES, TONE = 1.3, 12500, .74
MOUTH = dict(at=(0, -.40, .826), hinge=(0, -.265, .832), forward=(0, -1, 0), chin=.055, half=.10, tooth=.016, fade=.05)

# ---- the left wing, spread with its leading edge up: joints, and the lines its sails hang between
SHOULDER, ELBOW, WRIST = np.array([.135, -.05, .845]), np.array([.345, .005, .895]), np.array([.44, -.05, 1.24])
THUMB = [(.440, -.055, 1.255), (.400, -.050, 1.41), (.505, -.215, 1.385)]  # the claw at the wrist: base, bow, point
FINGERS = [[(.455, -.05, 1.250), (.82, .02, 1.285), (1.20, .15, 1.225)], [(.455, -.05, 1.235), (.81, .0, 1.095), (1.135, .075, .835)], [(.445, -.05, 1.22), (.67, -.025, .965), (.845, .02, .625)], [(.435, -.05, 1.21), (.51, -.035, .92), (.53, -.01, .575)]]  # second to fifth: wrist, knuckle, tip
FLANK = [(.135, -.02, .80), (.15, -.01, .70), (.15, .0, .60), (.155, .01, .50)]  # where the inner sail is sewn to the body
TAIL = [(0, .07, .485), (0, .18, .43), (0, .30, .385), (0, .42, .355), (0, .53, .345)]
SHANK = [(.050, .085, .440), (.108, .050, .320), (.122, .078, .215)]  # and the skin of the tail to the leg, down to the heel
HOLD = .91  # skin reaches this far down a finger; the rest is bare claw
SAG = (.17, .19, .17, .22, .24)  # how far the hem of each sail is drawn in between its ribs
NODES = [[(.5, .46), (.5, .93)]] * 3 + [[(.34, .5), (.34, 1), (.68, .5), (.68, 1)], [(.5, .5), (.5, .95)]]  # places of a sail that have a bone of their own: across, and from the wrist to the hem


def on(line, s):
    """the place s metres down a line of joints, and how far that is past its middle joint"""
    L = np.array(line, float); d = np.linalg.norm(np.diff(L, axis=0), axis=1); i = min(int(np.searchsorted(np.cumsum(d), s)), len(d) - 1); return L[i] + (L[i + 1] - L[i]) * (s - d[:i].sum()) / d[i], s - d[0]


length = lambda line: float(np.linalg.norm(np.diff(np.array(line, float), axis=0), axis=1).sum())


def rib(i, v):
    """a place on finger i, 0 to 3, and the bones that carry it; the skin ends at v = 1"""
    p, past = on(FINGERS[i], v * HOLD * length(FINGERS[i])); k = float(ease(past / .05 + .5)); n = f"digitL{i + 2}"; return p, {n + "a": 1 - k, n + "b": k}


def sleeve(u):
    """a place on the arm, from the wrist at 0 to the armpit at 1"""
    line = [FINGERS[3][0], ELBOW, FLANK[0]]; p, past = on(line, u * length(line)); k = float(ease(past / .07 + .5)); c = float(ease((u - .84) / .16)); return p, {"foreL": 1 - k, "armL": k * (1 - c), "chest": k * c}


def flank(v): p, _ = on(FLANK, v * length(FLANK)); k = float(ease((p[2] - .54) / .14)); return p, {"chest": k, "hips": 1 - k}


def shank(v):
    """a place on the leg, from the root of the tail to the heel; the skin gives over all its length when the knee straightens"""
    p, _ = on(SHANK, v * length(SHANK)); a, b = float(ease(v / .30)), float(np.clip((v - .12) / .84, 0, 1)); return p, {"hips": 1 - a, "thighL": a * (1 - b), "shinL": a * b}



def dock(t):
    """a place on the tail, and its bones"""
    s = t * 4 - .5; i = int(np.clip(math.floor(s), 0, 2)); k = float(np.clip(s - i, 0, 1)); return on(TAIL, t * length(TAIL))[0], {f"tail{i + 1}": 1 - k, f"tail{i + 2}": k}


RIBS = [(lambda v: rib(0, v), lambda v: rib(1, v)), (lambda v: rib(1, v), lambda v: rib(2, v)), (lambda v: rib(2, v), lambda v: rib(3, v)), (lambda v: rib(3, v), flank), (lambda v: dock(.68 * v), shank)]  # what each sail hangs between: three between two fingers, one between the fifth, the arm and the flank, one between tail and leg


def web(i, u, v, move=lambda p, w: p):
    """a place on sail i; u across from the leading rib, v from the wrist to the hem. move: where a place on a rib is now"""
    v = v - SAG[i] * 4 * u * (1 - u) * v ** 3; a, b = RIBS[i]; p = (1 - u) * move(*a(v)) + u * move(*b(v)); return p if i != 3 else p + (1 - v) * (move(*sleeve(u)) - (1 - u) * move(*sleeve(0)) - u * move(*sleeve(1)))


def carried(i, u, v):
    """the bones that carry this place of a sail"""
    w = {}; name = lambda j: f"sailL{i + 2}{'abcd'[j]}"
    def add(o, k):
        for b, x in o.items(): w[b] = w.get(b, 0) + x * k
    if i != 3: h, s = float(np.clip((v - .46) / .47, 0, 1)), .96 * math.sin(math.pi * u) * float(ease(v / (.44 if i == 4 else .22))); add({name(0): 1 - h, name(1): h}, s); add(RIBS[i][0](v)[1], (1 - u) * (1 - s)); add(RIBS[i][1](v)[1], u * (1 - s))
    else:
        for c, a in enumerate(np.interp(u, (0, .34, .68, 1), q) for q in np.eye(4)):
            for r, b in enumerate(np.interp(v, (0, .5, 1), q) for q in np.eye(3)):
                if a * b > 1e-6: add(rib(3, v)[1] if c == 0 else flank(v)[1] if c == 3 else sleeve(u)[1] if r == 0 else {name(2 * (c - 1) + r - 1): 1.0}, a * b)
    top = sorted(w.items(), key=lambda q: -q[1])[:4]; all_ = sum(x for _, x in top); return {b: x / all_ for b, x in top if x > .004}


EYES = {}  # side: (middle of the eye on the skin, outwards, along it: forwards on the right, backwards on the left)
for s, x in (("L", 1), ("R", -1)): n = np.array([.52 * x, -.84, -.12]) / np.linalg.norm([.52, .84, .12]); a = np.cross((0, 0, 1), n) + np.array([0, 0, .30 * x]); EYES[s] = np.array([.069 * x, -.331, .911]), n, a / np.linalg.norm(a)
BONES = [("root", None, (0, 0, 0), (0, 0, .2)), ("hips", "root", (0, -.03, .46), (0, -.09, .64)), ("chest", "hips", (0, -.09, .64), (0, -.10, .86)), ("head", "chest", (0, -.10, .87), (0, -.38, .90)), ("jaw", "head", (0, -.255, .835), (0, -.39, .80)),
         *((f"lid{s}", "head", tuple(at - n * .012), tuple(at + n * .03)) for s, (at, n, _) in EYES.items()), *((f"tail{i + 1}", f"tail{i}" if i else "hips", a, b) for i, (a, b) in enumerate(zip(TAIL, TAIL[1:])))]
for s, x in (("L", 1), ("R", -1)):
    to = lambda p: tuple(np.array(p) * [x, 1, 1]); BONES += [("ear" + s, "head", (.13 * x, -.15, .99), (.185 * x, -.21, 1.22)), ("thigh" + s, "hips", (.13 * x, -.01, .47), (.155 * x, -.16, .345)), ("shin" + s, "thigh" + s, (.155 * x, -.16, .345), (.125 * x, .05, .205)), ("foot" + s, "shin" + s, (.125 * x, .05, .205), (.145 * x, -.13, .065)), ("claws" + s, "foot" + s, (.145 * x, -.13, .065), (.145 * x, -.20, .04))]
    BONES += [("arm" + s, "chest", to(SHOULDER), to(ELBOW)), ("fore" + s, "arm" + s, to(ELBOW), to(WRIST)), ("thumb" + s, "fore" + s, to(THUMB[0]), to(THUMB[2]))] + [(f"digit{s}{i + 2}{q}", "fore" + s if q == "a" else f"digit{s}{i + 2}a", to(a), to(b)) for i, f in enumerate(FINGERS) for q, a, b in zip("ab", f, f[1:])]
    for i, nodes in enumerate(NODES):
        for q, (u, v) in zip("abcd", nodes): a = web(i, u, v); d = web(i, u + .1, v) - web(i, u - .1, v); BONES.append((f"sail{s}{i + 2}{q}", "fore" + s if i < 4 else "hips", to(a), to(a + d / np.linalg.norm(d) * .06)))


# <skin>
BAND = 384  # rows of the texture for what is built here, at its top
SLOT = {f"sail{i}": (208 * i, 0, 208 if i < 3 else 288, 288) for i in range(4)} | {f"lock{i}": (912, 48 * i, 112, 48) for i in range(6)} | {"finger": (0, 288, 512, 28), "edge": (512, 288, 512, 28), "arm": (0, 316, 512, 68), "tail": (512, 316, 256, 28), "claw": (512, 344, 128, 40), "eye": (640, 344, 64, 32), "lid": (704, 344, 64, 32), "pelt": (768, 316, 256, 68)}
FUR = np.array([[5, 5, 7], [22, 23, 28], [44, 46, 54], [68, 71, 83], [104, 107, 122]]) / 255
VIOLET = np.array([[16, 4, 18], [50, 8, 46], [96, 17, 80], [142, 36, 112], [196, 90, 164]]) / 255


def sails(P):
    """the skin of the wing, closed along the hem and in the bones, so that light and ink run round it"""
    R = np.random.RandomState(5)
    for i in range(5):
        n = (12, 12, 12, 15, 9)[i]; U, V = np.linspace(0, 1, n + 1), (0, .13, .26, .39, .56, .70, .85, 1) if i < 3 else (0, .14, .29, .43, .57, .71, .86, 1); x, y, w, h = SLOT[f"sail{min(i, 3)}"]; torn = R.uniform(-.03, .035, n + 1) + .10 * (R.rand(n + 1) < .16); torn[[0, -1]] = 0
        up, low, uv = [], [], []
        for v in V:
            at = [web(i, u, v - t * v ** 8) for u, t in zip(U, torn)]; k = [carried(i, u, v) for u in U]; rim = lambda j: v in (0, 1) or j in (0, n)
            up.append([P.point(p + (0, 0 if rim(j) else .003, 0), k[j]) for j, p in enumerate(at)]); low.append([up[-1][j] if rim(j) else P.point(p - (0, .003, 0), k[j]) for j, p in enumerate(at)]); uv.append([(x + 2 + u * (w - 4), y + 2 + v * (h - 4)) for u in U])
        for j in range(len(V) - 1): P.strip(up[j], up[j + 1], uv[j], uv[j + 1], True); P.strip(low[j], low[j + 1], uv[j], uv[j + 1])


def limbs(P):
    """arm, thumb claw and fingers"""
    back = np.array([0, 1.0, 0]); S, E, W = SHOULDER, ELBOW, WRIST; mix = lambda a, b, k: {a: 1 - k, b: k} if 0 < k < 1 else {(a, b)[int(k)]: 1.0}; way = lambda a, b, t: a + (b - a) * t; L = W - E
    arm = [(S - (.085, 0, .02), 0, "chest", "armL", 0), (S - (.07, 0, .015), .068, "chest", "armL", 0), (S - (.01, 0, 0), .078, "chest", "armL", .35), (way(S, E, .22), .072, "chest", "armL", .8), (way(S, E, .50), .056, "armL", "foreL", 0), (way(S, E, .80), .047, "armL", "foreL", .12), (E + (.004, 0, .006), .046, "armL", "foreL", .5), (way(E, W, .10), .043, "armL", "foreL", .85), (way(E, W, .28), .041, "armL", "foreL", 1), (way(E, W, .55), .034, "armL", "foreL", 1), (way(E, W, .82), .029, "armL", "foreL", 1), (way(E, W, .95), .035, "armL", "foreL", 1), (W, .037, "armL", "foreL", 1), (W + L * .07, .027, "armL", "foreL", 1), (W + L * .10, 0, "armL", "foreL", 1)]
    far = np.cumsum([0, *(np.linalg.norm(a[0] - b[0]) for a, b in zip(arm, arm[1:]))]); P.rod([(p, back, r, r * .86) for p, r, *_ in arm], SLOT["arm"], lambda i: mix(*arm[i][2:]), lambda i, a: (far[i] / far[-1], a / math.tau), 10)
    a, b, c = (np.array(q) for q in THUMB); T = (0, .10, .24, .40, .56, .72, .86, 1); wide = (0, .034, .033, .029, .024, .017, .009, 0); P.rod([((1 - t) ** 2 * (a - (0, 0, .03)) + 2 * t * (1 - t) * b + t * t * c, back, r, r) for t, r in zip(T, wide)], SLOT["claw"], lambda i: mix("foreL", "thumbL", min(i / 2, 1)), lambda i, a: (T[i], a / math.tau))
    P.rod([(E - (.0, 0, .0), back, 0, 0), (E + (.004, .012, -.02), back, .026, .022), (E + (-.004, .035, -.055), back, .014, .012), (E + (-.018, .052, -.095), back, 0, 0)], SLOT["finger"], lambda i: {"foreL": .5, "armL": .5}, lambda i, a: (.08 + .05 * i, a / math.tau), 6)  # a thorn at the elbow
    for i, f in enumerate(FINGERS):
        all_ = length(f); knee = length(f[:2]) / all_; T = (0, .02, .12, .30, knee - .05, knee, knee + .05, .5 + knee / 2, .86, .93, 1); wide = np.array([0, 1.15, 1.0, .82, .86, 1.12, .80, .70, .62, .60, 0]) * (.0195 if i == 0 else .0165); box = SLOT["edge" if i == 0 else "finger"]; n = f"digitL{i + 2}"
        P.rod([(on(f, t * all_)[0] - (0, .012 * ease((t - .9) / .1), 0), back, r, r * 1.05) for t, r in zip(T, wide)], box, lambda j: mix(n + "a", n + "b", float(np.interp(T[j] - knee, (-.04, .04), (0, 1)))), lambda j, a: (np.interp(T[j], (0, knee, 1), (0, .5, 1)), a / math.tau), 7)


TURNS, LEVELS = np.arange(0, 181, 30.0), np.array([.45, .50, .55, .60, .65, .70, .75, .80, .85, .90, .95, 1.0])
GIRTH = np.array([[.182, .133, .183, .209, .213, .200, .215], [.208, .191, .144, .180, .195, .186, .205], [.243, .211, .174, .159, .165, .163, .188], [.250, .230, .201, .167, .168, .168, .190], [.244, .243, .201, .185, .172, .181, .188], [.241, .217, .211, .179, .163, .171, .192], [.216, .211, .210, .180, .165, .172, .195], [.220, .201, .205, .180, .165, .178, .188], [.220, .219, .200, .175, .160, .168, .170], [.220, .220, .190, .165, .145, .140, .150], [.220, .200, .170, .130, .112, .105, .115], [.220, .180, .120, .080, .065, .055, .055]])  # how far the trunk reaches from the axis x = 0, y = -.06, by height and by the angle from its front


def trunk(a, z):
    """a point on the skin of the trunk, a degrees round to its left from the front, and where the skin looks there"""
    def at(a, z): j = np.array([np.interp(abs(a), TURNS, r) for r in GIRTH]); r = np.interp(z, LEVELS, j); q = math.radians(a); return np.array([r * math.sin(q), -.06 - r * math.cos(q), z])
    n = np.cross(at(a + 4, z) - at(a - 4, z), at(a, z + .02) - at(a, z - .02)); return at(a, z), n / np.linalg.norm(n)


LOCK = [(0, .34, .34), (.22, .92, .92), (.48, .84, .84), (.74, .48, .48), (1, 0, 0)]


def patch(P, A, Z, bones):
    """skin that closes a hole in the trunk, a little under it and deeper towards its own rim"""
    x, y, w, h = SLOT["pelt"]; a_, z_ = (A[0] + A[-1]) / 2, (Z[0] + Z[-1]) / 2; rows = []
    for z in Z: rows.append([P.point((lambda p, n: p - n * (.008 + .05 * max(math.hypot((a - a_) / (A[-1] - a_), (z - z_) / (Z[-1] - z_)) - .75, 0)))(*trunk(a, z)), bones(z)) for a in A])
    for i in range(len(Z) - 1): P.strip(rows[i], rows[i + 1], *([(x + 3 + j / (len(A) - 1) * (w - 6), y + 3 + (1 - k / (len(Z) - 1)) * (h - 6)) for j in range(len(A))] for k in (i, i + 1)))


def fur(P):
    """locks of long fur, left side: over the root of the arm, down the back, and over haunches and thighs, which the generated skin has bare"""
    patch(P, np.linspace(38, 146, 9), np.linspace(.65, .97, 9), lambda z: {"chest": 1.0})
    R = np.random.RandomState(8); some = lambda a: 1 + a * (R.rand() - .5)
    def lock(at, d, n, long, wide, bones, closed=False, bow=-.10): t = SLOT[f"lock{R.randint(6)}"]; P.blade(at, d, n, long * some(.35), [(t_, a * wide * some(.2), b * wide * some(.2)) for t_, a, b in LOCK], t, t if closed else None, bones, cross=2, camber=.16, bow=bow * some(.6), sabre=.14 * (R.rand() - .5), thick=.010)
    lean = lambda d, n, up: (lambda e: e / np.linalg.norm(e) + n * up)(np.asarray(d, float) - n * (np.asarray(d, float) @ n))
    for row, z in enumerate(np.arange(.945, .40, -.047)):  # the back, from the nape to the haunches
        first = 100 if z > .70 else 78 if z > .60 else 62; step = 21 if z < .9 else 27
        for a in np.arange(first + (row % 2) * step / 2, 182, step):
            p, n = trunk(a, z); k = float(ease((z - .54) / .14)); t = float(ease((.53 - z) / .08)) * float(ease((158 - a) / 30)) * .75; lock(p + n * .002, lean((0, .10, -1), n, .16 + .10 * R.rand()), n, .125 if z > .6 else .115, .029, {b: x for b, x in (("chest", k), ("hips", (1 - k) * (1 - t)), ("thighL", (1 - k) * t)) if x > .01}, closed=a < first + step or z < .46)
    for row, (z, first, last) in enumerate([(.905, 40, 66), (.940, 36, 104), (.972, 30, 108)]):  # the side of the neck, down over the root of the arm
        for a in np.arange(first + 8 * (row % 2), last, 16): p, n = trunk(a, z); lock(p - n * .004, lean((0, .06, -1), n, .20 + .10 * R.rand()), n, .125, .029, {"chest": 1.0})
    d = (ELBOW - SHOULDER) / np.linalg.norm(ELBOW - SHOULDER); e, f = np.array([0, 1.0, 0]) - d * d[1], None; e /= np.linalg.norm(e); f = np.cross(d, e)
    for row, (s, r, long) in enumerate([(-.070, .092, .15), (-.02, .080, .13), (.035, .074, .12), (.09, .058, .105)]):  # the shoulder, out along the arm
        for j in range(9): a = math.tau * (j + .5 * (row % 2)) / 9; n = e * math.cos(a) + f * math.sin(a); k = float(ease((s + .05) / .12)); lock(SHOULDER + d * s + n * r * .92, d + n * .22 + np.array([0, 0, -.25]), n, long, .030, {"chest": 1 - k, "armL": k} if k < 1 else {"armL": 1.0})
    A, B = np.array([.13, -.01, .47]), np.array([.155, -.16, .345]); d = (B - A) / np.linalg.norm(B - A); o = np.array([1.0, 0, 0]) - d * d[0]; o /= np.linalg.norm(o); q = np.cross(o, d)  # q: towards the back and below
    for row, (u, r) in enumerate([(.10, (.075, .100, .085)), (.42, (.076, .102, .098)), (.74, (.070, .088, .090))]):
        for j, a in enumerate(np.arange(-62 + 14 * (row % 2), 118, 29)): n = o * math.cos(math.radians(a)) + q * math.sin(math.radians(a)); g = float(np.interp(a, (-90, 0, 90), (r[1], r[0], r[2]))); lock(A + (B - A) * u + n * g * .93, lean(d * .55 + np.array([0, .10, -.75]), n, .20), n, .105, .027, {"thighL": 1.0}, closed=row == 2)
    for row, (u, r) in enumerate([(.34, .070), (.60, .068), (.86, .061)]):
        for a in np.arange(-190 + 13 * (row % 2), -72, 26): n = o * math.cos(math.radians(a)) + q * math.sin(math.radians(a)); lock(A + (B - A) * u + n * r * .95, lean(d * .55 + np.array([0, .10, -.75]), n, .16), n, .095, .025, {"thighL": 1.0}, closed=row == 2)


TALONS = [((.158, -.180), (.03, -1.0)), ((.076, -.140), (-.06, -1.0)), ((.196, -.104), (.32, -.95))]  # of the left foot: where each leaves its toe, and which way it points
HOOK = [(-.022, .070, 0), (0, .071, .0200), (.026, .073, .0185), (.050, .067, .0170), (.070, .050, .0145), (.080, .026, .0112), (.079, .004, .0070), (.074, -.012, 0)]  # a claw: how far out, how high, how thick


def paws(P):
    """hooked claws on the left foot, and long hair down the shin to the ankle"""
    for (x, y), (a, b) in TALONS: P.rod([((x + a * u, y + b * u, z), (0, -.1, 1), r * .82, r) for u, z, r in HOOK], SLOT["claw"], lambda i: {"clawsL": 1.0}, lambda i, q: (.10 + .70 * i / (len(HOOK) - 1), q / math.tau), 7)
    R = np.random.RandomState(12); knee, heel = np.array([.155, -.16, .345]), np.array([.125, .05, .205]); d = (heel - knee) / np.linalg.norm(heel - knee); o = np.array([1.0, 0, 0]) - d * d[0]; o /= np.linalg.norm(o); q = np.cross(o, d)
    for row, (u, r, long, wide) in enumerate([(.16, (.050, .060), .105, .024), (.44, (.046, .054), .100, .022), (.72, (.040, .046), .090, .020)]):
        for j in range(8): a = math.tau * (j + .5 * (row % 2)) / 8; n = o * math.cos(a) + q * math.sin(a); t = SLOT[f"lock{R.randint(6)}"]; e = d * .8 + np.array([0, .05, -.55]); e = e - n * (e @ n); P.blade(knee + (heel - knee) * u + n * math.hypot(r[0] * math.cos(a), r[1] * math.sin(a)) * .92, e / np.linalg.norm(e) + n * .16, n, long * (.85 + .35 * R.rand()), [(t_, wide * a_, wide * b_) for t_, a_, b_ in LOCK], t, t, {"shinL": 1.0}, cross=2, camber=.16, bow=-.10, sabre=.14 * (R.rand() - .5), thick=.008)


def hind(P):
    """the thin tail, with longer hair at its root"""
    line = [(0, .05, .495), *TAIL[1:]]; all_ = length(line); T = (0, .03, .12, .25, .40, .55, .70, .84, .95, 1); wide = (0, .031, .024, .0185, .0155, .0135, .0120, .0100, .0075, 0)
    P.rod([(on(line, t * all_)[0], (0, .2, 1), r, r) for t, r in zip(T, wide)], SLOT["tail"], lambda j: dock(T[j])[1], lambda j, a: (T[j], a / math.tau), 7)
    for j in range(9): a = math.tau * j / 9; n = np.array([math.cos(a), 0, math.sin(a)]); P.blade(np.array(on(line, .035)[0]) + n * .030, np.array([0, .9, -.38]) + n * .30, n, .12, [(t, x * .026, y * .026) for t, x, y in LOCK], SLOT[f"lock{j % 6}"], None, {"tail1": .6, "hips": .4}, cross=2, camber=.16, bow=-.14)


def eye(P, s):
    """an eyeball in the skin and the lid that turns over it"""
    at, n, a = EYES[s]; up = np.cross(n, a); up = up if up[2] > 0 else -up; c = at - n * .012; ball = lambda r, u, e: c + a * (.029 * r * math.sin(u)) + (n * math.cos(e) + up * math.sin(e)) * (.0205 * r * math.cos(u)); U = np.radians(np.linspace(-80, 80, 9))
    for name, r, E, bone in (("eye", 1.0, np.radians(np.linspace(-80, 80, 7)), "head"), ("lid", 1.12, np.radians(np.linspace(-84, 100, 9)), "lid" + s)):
        x, y, w, h = SLOT[name]; rows = [[P.point(ball(r, u, e), {bone: 1.0}) for u in U] for e in E]; place = lambda u, e: (x + 32 + 29 * math.sin(u) * (1 if s == "R" else -1), y + 16 - 13.5 * math.cos(u) * math.sin(e)) if name == "eye" else (x + 32 + 29 * u / 1.4, y + 2 + 28 * (e - E[0]) / (E[-1] - E[0]))
        for i in range(len(E) - 1): P.strip(rows[i], rows[i + 1], [place(u, E[i]) for u in U], [place(u, E[i + 1]) for u in U])


def built():
    """everything that is built, both sides"""
    P, B = Plumage(), Plumage(); sails(P); limbs(P); fur(P); paws(P); patch(B, np.linspace(140, 220, 7), np.linspace(.34, .60, 6), lambda z: {"hips": 1.0}); hind(B); eye(B, "L"); eye(B, "R"); P += P.mirrored(); P += B; return P


OWN = built()


def girth(a, z): return sum(np.interp(z, LEVELS, GIRTH[:, j]) * np.clip(1 - abs(a - t) / 30, 0, 1) for j, t in enumerate(TURNS))


def DROP(c, n):
    """the generated wings, whose skin does not fold, the stump of a tail and the blunt claws"""
    x, y, z = abs(c[:, 0]), c[:, 1], c[:, 2]; far = np.hypot(x, y + .06) > girth(np.degrees(np.arctan2(x, -(y + .06))), z) + .014; ear = (z > .93) & (y < -.10) & (x < .28)
    return (x > .28) & (z > .45) | far & (y > -.16) & (z > .64) & (z < 1.02) & ~ear | (y > .158) & (z > .33) & (z < .56) & (x < .08) | (z < .050) & (y < -.09) | (z < .030) & (y < -.05)


def ADD(bm, paint): tidy(bm, .0004)


dense = lambda c: np.where((abs(c[:, 0]) < .17) & (c[:, 1] < -.14) & (c[:, 2] > .74), 1.6, 1.0)  # more for the face
UNWRAP = dressed(unfolded(evened(unwrap(dense), dense)), OWN, BAND)


def noise(x, y, seed):
    """smooth random hills between 0 and 1, one per unit"""
    r = np.random.RandomState(seed).rand(64, 64); i, j = np.floor(x).astype(int), np.floor(y).astype(int); u, v = x - i, y - j; u, v = u * u * (3 - 2 * u), v * v * (3 - 2 * v); g = lambda a, b: r[(i + a) % 64, (j + b) % 64]
    return (g(0, 0) * (1 - u) + g(1, 0) * u) * (1 - v) + (g(0, 1) * (1 - u) + g(1, 1) * u) * v


def sheet():
    """the band of paint for what is built, rows from the top; the fourth channel is 1 where nothing glows"""
    im, shut = np.zeros((BAND, 1024, 3)), np.ones((BAND, 1024)); mix = lambda a, b, k: np.array(a) * (1 - k[..., None]) + np.array(b) * k[..., None]
    for n, (x, y, w, h) in SLOT.items():
        v, u = np.mgrid[0:h, 0:w] + .5; v, u = v / h, u / w; box = np.s_[y:y + h, x:x + w]; i = int(n[-1]) if n[-1].isdigit() else 0; ridge = np.exp(-((v % .5 - .25) / .10) ** 2)  # the middle of the back and of the belly of a round thing
        if n.startswith("sail"):  # dark along the bones, veins that leave them and run out to the hem, streaks, a burnt and torn rim
            wide = (.46, .42, .34, .40)[i] * (np.maximum(v, .05) if i < 3 else .9); d = np.minimum(u, 1 - u) * wide; far = v * (.70, .64, .60, .52)[i]; vein = np.zeros_like(u)
            for k, (start, bow, to) in enumerate([(.06, .9, .40), (.18, .75, .31), (.31, .6, .24), (.42, .5, .17)]):
                for q in (u, 1 - u): way = to * (1 - np.exp(-np.maximum(far - start, 0) / .20)) * bow + .015 * np.sin(far * 40 + k * 2 + i); vein = np.maximum(vein, (far > start) * np.clip(1.25 - abs(q - way) * wide / (.0058 - .0030 * np.clip((far - start) / .4, 0, 1)), 0, 1))
            t = .13 + .42 * ease(d / .080) + .34 * (noise(u * 24 + 40 * i, v * 3.2, 3) - .5) + .34 * (noise(u * 6 + 20, v * 5 + 9 * i, 5) - .5) + .18 * (noise(u * 60 + 7, v * 7, 8) - .5) + .24 * v ** 1.4; glare = noise(u * 4 + 11 * i, v * 4 + 3, 17); t = t + .26 * ease((glare - .62) / .2) * ease(d / .05) * ease((v - .3) / .3); t = np.clip(t, 0, 1) * (1 - .42 * vein)
            R = np.random.RandomState(40 + i); rim = ease((v - .945 + .035 * noise(u * 14, v * 0, 60 + i)) / .03)
            for _ in range(5): a, deep = R.uniform(.12, .88), R.uniform(.05, .20); rim = np.maximum(rim, ease((.010 + .035 * np.maximum(v - 1 + deep, 0) / deep - abs(u - a + .02 * np.sin(v * 50))) / .008) * (v > 1 - deep))
            for _ in range(3): a, b, r = R.uniform(.25, .75), R.uniform(.45, .85), R.uniform(.004, .010); rim = np.maximum(rim, ease((r - np.hypot((u - a) * wide, (v - b) * .65 * (1 + .5 * R.rand()))) / .003 + .5))
            rgb = mix(tone(t, VIOLET), (.030, .012, .030), .93 * rim); shut[box] = 1 - .06 * t * (1 - rim)
        elif n.startswith("lock"):  # blue-grey at the root, black points
            across = v * 2 - 1; split = noise(u * 2.2 + 9 * i, v * 9 + 7 * i, 21); t = .52 + .55 * (split - .5) + .30 * (noise(u * 3, v * 22 + 5 * i, 22) - .5) - .16 * ease((abs(across) - .55) / .4) + .10 * np.exp(-((across + .30) / .22) ** 2) - .12 * ease((.18 - u) / .18); t = t * (1 - .86 * ease((u - .56 - .22 * (split - .5)) / .30)); rgb = tone(t, FUR)
        elif n in ("finger", "edge"):  # smooth black skin over bone, paler over the knuckle, a horn point
            t = .15 + .24 * ridge * (.6 + .8 * noise(u * 14, v * 3, 31)) + .16 * np.exp(-((u - .5) / .018) ** 2) + .20 * (noise(u * 26, v * 5, 32) - .5) - .10 * ease((.05 - u) / .05); rgb = mix(tone(t, FUR) * (1.02, .94, 1.03), np.array([.40, .37, .36]) * (.25 + .9 * ridge)[..., None], ease((u - .935) / .02))
        elif n == "arm": k = ease((.60 - u) / .15); t = k * (.40 + .60 * (noise(u * 9, v * 26, 33) - .5) + .22 * (noise(u * 26, v * 12, 34) - .5)) + (1 - k) * (.20 + .24 * ridge + .22 * (noise(u * 22, v * 7, 35) - .5)); rgb = tone(t, FUR)
        elif n == "pelt": rgb = tone(.26 + .5 * (noise(u * 22, v * 3.5, 36) - .5), FUR)
        elif n == "tail": t = .20 + .24 * ridge - .13 * ease((np.cos(u * math.tau * 15) - .55) / .3) + .14 * (noise(u * 30, v * 5, 37) - .5); rgb = tone(t, FUR) * (1.04, .93, 1.0)
        elif n == "claw": k = ease((u - .22) / .55); rgb = mix((.055, .050, .062), (.80, .71, .54), k) * (.62 + .30 * ridge + .20 * noise(u * 3, v * 20, 38) + .28 * ridge * k)[..., None]
        elif n == "eye": a, b = (u - .5) * 64 / 29, (.5 - v) * 32 / 13.5; r = np.hypot(a - .06, b); iris = mix(mix((.98, .74, 1.0), (.78, .22, 1.0), ease((r - .10) / .26)), (.36, .03, .66), ease((r - .52) / .34)); dark = ease((np.hypot(a, b) - .88) / .08); rgb = mix(iris, (.03, .01, .05), dark); shut[box] = np.where(dark < .5, .1, 1)
        else: rgb = tone(.30 + .30 * (noise(u * 14, v * 4, 39) - .5) - .20 * ease((.14 - v) / .1) + .12 * np.exp(-((v - .22) / .06) ** 2), FUR)
        im[box] = rgb
    return np.dstack([np.clip(im, 0, 1), shut])


def PAINT(px, me): return painted(px, *atlas(me, px.shape[0]))


def painted(px, P, D, on):
    """ivory tusks, flesh-coloured ears, eyes sunk in shadow and violet light, and hair drawn over the smooth haunches; P, D: place and direction of every texel"""
    x, y, z = abs(P[..., 0]), P[..., 1], P[..., 2]; rgb = px[..., :3]; r, g, b = (rgb[..., i].copy() for i in range(3)); mix = lambda a, b, k: a * (1 - k[..., None]) + b * k[..., None]
    rgb = mix(rgb, rgb * [.95, .94, 1.07], 1 - np.clip((rgb.max(-1) - rgb.min(-1)) / .12, 0, 1)); ear = np.clip((r - b - .05) / .08, 0, 1) * (z > .95) * (x > .09) * (x < .22); rgb = mix(rgb, rgb * [.84, .58, .74], ear); tusk = np.clip((r - b - .16) / .10, 0, 1) * (y < -.24) * (z < .90) * (z > .80) * (x > .045); rgb = mix(rgb, np.array([1.02, .95, .80]) * np.clip(r * 1.18, 0, 1)[..., None], tusk)
    plum = np.clip((np.minimum(r, b) - g - .08) / .16, 0, 1) * ((x > .10) & (y > -.14)); rgb = mix(rgb, tone(.30 + 0 * r, FUR), plum)  # what the old sails left behind on the flanks
    for e, n, a in EYES.values(): q = P - e; d = np.hypot(q @ a / .036, q @ np.cross(n, a) / .027); near = (abs(q @ n) < .04) * (D @ n > -.2); rgb = mix(rgb, rgb.mean(-1, keepdims=True) * [.80, .80, .92], np.clip((r - g - .04) / .06, 0, 1) * near * (d < 3)); rgb = mix(rgb, np.array([.42, .10, .78]), .42 * np.exp(-np.maximum(d - 1, 0) / .55) * near); rgb = mix(rgb, np.array([.030, .012, .045]), ease((1.18 - d) / .30) * near)
    around = np.arctan2(x, -(y + .06)); hair = 1 + .55 * (noise(around * 34 + 3 * z, z * 9, 41) - .5) + .35 * (noise(around * 70, z * 16, 42) - .5); low = ease((.60 - z) / .05) * ease((z - .24) / .06); rgb = mix(rgb, rgb * hair[..., None] * .88, low)
    skin = ease((.215 - z) / .04); wrinkles = 1.02 + .50 * (noise(x * 62 + 5 * y, (y - 1.3 * z) * 13, 43) - .5) + .30 * (noise(x * 14, (y - z) * 120, 44) - .5); rgb = mix(rgb, tone(np.clip(.46 * wrinkles + .10 * D[..., 2], 0, 1), FUR) * [1.05, .98, 1.02], skin)  # sinews and folds of the feet
    px[..., :3] = np.clip(rgb, 0, 1); px[-BAND:] = sheet()[::-1]; print("GLOW painted %.2f %%" % (100 * float((px[..., 3] < .5).mean()))); return px


def WEIGHTS(co, W, B, tri, back):
    """The trunk is left alone by wings and tail"""
    at = {b: i for i, b in enumerate(B)}; W = W.copy(); W[:, [i for b, i in at.items() if b.startswith(("arm", "fore", "thumb", "digit", "sail", "lid", "tail"))]] = 0; x, y, z = abs(co[:, 0]), co[:, 1], co[:, 2]
    W[:, at["jaw"]] *= (z > .765) & (y < -.25) & (x < .115); W[:, at["head"]] *= ease((z - .74) / .12)  # the cut of the mouth takes the tufts of the chest for whiskers
    for s in "LR": W[:, at["ear" + s]] *= ease((x - .07) / .05) * ease((z - .93) / .10); W[:, at["thigh" + s]] *= ease((.66 - z) / .12) * (1 - ease((-.17 - y) / .06) * ease((z - .47) / .08)); W[:, at["shin" + s]] *= ease((.48 - z) / .08)
    k = ease((z - .54) / .20); W[:, at["chest"]] += 1e-4 * k; W[:, at["hips"]] += 1e-4 * (1 - k); W /= W.sum(1, keepdims=True)
    s = .8 * ease((z - .60) / .16) * ease((-.14 - y) / .10) * ease((.17 - x) / .08)  # the throat gives over a hand's breadth when the head comes up
    for b in ("chest", "hips"): W[:, at["head"]] += s * W[:, at[b]]; W[:, at[b]] *= 1 - s
    n, end = OWN.find(co); skin = np.ones(len(co), bool); skin[n:end] = False; W = agree(co, W, ease((.76 - z) / .06) * ease((z - .24) / .06), skin)
    return OWN.hang(co, soften(W, tri, back, ease((np.linalg.norm((co - (0, -.36, .83)) * (1, 1, 1.4), axis=1) - .13) / .05), 30), at)
# </skin>


class Web:
    """One wing: arm, forearm, thumb and four fingers with a sail between each two. In the model it is spread in the x-z plane with its leading edge up"""
    SHUT = dict(arm=-58, fore=82, digit2a=-93, digit2b=-93, digit3a=-91, digit3b=-91, digit4a=-88, digit4b=-90, digit5a=-84, digit5b=-88)  # angle of every bone in the plane of the wing, 0 outwards, -90 down
    WIDE = dict(arm=24, fore=54, digit2a=14, digit2b=6, digit3a=-14, digit3b=-34, digit4a=-42, digit4b=-58, digit5a=-72, digit5b=-82)
    TUCK = (22, 8, 2, 0)  # how much further towards the belly the fingers lie when shut

    def __init__(self, rig, side):
        self.side, self.s, self.rig = side, 1 if side == "L" else -1, rig; self.name = lambda n: n[:5] + side + n[5:] if n.startswith("digit") else n + side; self.dir = {}
        for n in self.SHUT: d = rig.T[self.name(n)] - rig.H[self.name(n)]; self.dir[n] = math.degrees(math.atan2(d[2], d[0] * self.s))

        self.lines = {"arm": (SHOULDER, ELBOW), "fore": (ELBOW, WRIST), "thumb": (np.array(THUMB[0]), np.array(THUMB[2])), **{f"digit{i + 2}{q}": (np.array(a), np.array(b)) for i, f in enumerate(FINGERS) for q, a, b in zip("ab", f, f[1:])}}; self.shut = {}

    def wind(self, stand, line, out):
        """learns how the wing lies when it is wound round the crouched body. stand: the trunk in that pose, posed; line: name -> (metres round the body from the middle of its front, height) of wrist, knuckles and tips; out: how far this wing lies over the other one"""
        at, G = world(stand, "chest"); M = np.diag([self.s, 1, 1]); R = self.rig
        def place(a, z): q = a / .30; half, front, behind = (np.interp(z, (0, .15, .45, .60, .80), line[r]) for r in ("half", "front", "behind")); return np.array([(half + out) * math.sin(q), (front + behind) / 2 - ((behind - front) / 2 + out) * math.cos(q), z]), np.array([math.sin(q) / half, -math.cos(q) * 2 / (behind - front), .15])
        def along(a, b, far):
            """the place at distance `far` from a, on the way to b"""
            (p, _), lo, hi = place(*a), .3, 1.8; go = lambda k: place(*(np.array(a) + (np.array(b) - a) * k))
            for _ in range(24): k = (lo + hi) / 2; lo, hi = (k, hi) if np.linalg.norm(go(k)[0] - p) < far else (lo, k)
            k = (lo + hi) / 2; return np.array(a) + (np.array(b) - a) * k
        size = {n: np.linalg.norm(b - a) for n, (a, b) in self.lines.items()}; w = np.array(line["wrist"]); W, _ = place(*w); S = M @ (at + G @ (R.H["arm" + self.side] - R.H["chest"])); d = W - S; far = np.linalg.norm(d); d /= far; far = min(far, size["arm"] + size["fore"] - .004); x = (size["arm"] ** 2 - size["fore"] ** 2 + far ** 2) / 2 / far; up = np.array(line["elbow"], float); up = up - d * (d @ up); E = S + d * x + up / np.linalg.norm(up) * math.sqrt(max(size["arm"] ** 2 - x * x, 0)); W = E + (W - E) / np.linalg.norm(W - E) * size["fore"]
        goal = {"arm": (E - S, E - (0, -.10, E[2] - .1)), "fore": (W - E, (E + W) / 2 * (1, 1, 0) + (0, .10, .12)), "thumb": line["thumb"]}
        for i in range(4): k = along(w, line[f"knuckle{i + 2}"], size[f"digit{i + 2}a"]); t = along(k, line[f"tip{i + 2}"], size[f"digit{i + 2}b"]); (a, _), (b, n), (c, m) = place(*w), place(*k), place(*t); goal[f"digit{i + 2}a"], goal[f"digit{i + 2}b"] = (b - a, place(*((w + k) / 2))[1]), (c - b, place(*((k + t) / 2))[1])
        for n, (d, up) in goal.items(): a, b = self.lines[n]; Q = basis(d, up) @ basis(b - a, (0, 1, 0)).T; self.shut[n] = G.T @ (M @ Q @ M)

    def wrap(self, p, k):
        """turns the wing, as it stands, k of the way into the wound one"""
        N = self.name; G = {"arm": p.local[N("arm")]}; G["fore"] = G["arm"] @ p.local[N("fore")]; G["thumb"] = G["fore"] @ p.local[N("thumb")]
        for i in "2345": G[f"digit{i}a"] = G["fore"] @ p.local[N(f"digit{i}a")]; G[f"digit{i}b"] = G[f"digit{i}a"] @ p.local[N(f"digit{i}b")]
        for n, Q in G.items(): G[n] = Q @ share(vector(Q.T @ self.shut[n]), k)
        p.local[N("arm")] = G["arm"]; p.local[N("fore")] = G["arm"].T @ G["fore"]; p.local[N("thumb")] = G["fore"].T @ G["thumb"]
        for i in "2345": p.local[N(f"digit{i}a")] = G["fore"].T @ G[f"digit{i}a"]; p.local[N(f"digit{i}b")] = G[f"digit{i}a"].T @ G[f"digit{i}b"]

    def flat(self, deg): return turn(y=-deg * self.s)
    def cup(self, n, deg): a = math.radians(self.dir[n]); return spin((math.sin(a) * self.s, 0, -math.cos(a) * self.s), deg) if self.s > 0 else spin((math.sin(a), 0, math.cos(a)), deg)

    def put(self, p, fold=0, lift=0, sweep=0, twist=0, elbow=0, wrist=0, fan=0, curl=0, billow=0, thumb=0, hand=0):
        """fold 0 as modelled, 1 shut, -1 wide open; lift up; sweep forwards; twist leading edge forwards; elbow, wrist, curl: bend forearm, fingers, their ends towards the belly; fan: fingers apart; billow: sails towards the belly, 1 full; hand: folds the fingers further than the arm"""
        s = self.s; shut = min(max(fold + hand, 0), 1); N = self.name; net = {n: ((self.SHUT if f > 0 else self.WIDE)[n] - a) * abs(f) for n, a in self.dir.items() for f in [min(max(fold + hand * (n[0] == "d"), -1), 1)]}; p.fill = {**getattr(p, "fill", {}), self.side: billow}
        p.local[N("arm")] = turn(z=-sweep * s) @ self.flat(lift) @ spin((.985, 0, .17 * s), twist) @ self.flat(net["arm"]) @ p.local[N("arm")]; p.local[N("fore")] = self.flat(net["fore"] - net["arm"]) @ self.cup("fore", elbow); p.local[N("thumb")] = turn(x=thumb) @ p.local[N("thumb")]
        for i in range(4): a, b = f"digit{i + 2}a", f"digit{i + 2}b"; p.local[N(a)] = self.flat(net[a] - net["fore"] + fan * (1 - i / 1.5)) @ self.cup(a, wrist * (1 - .15 * i) + self.TUCK[i] * shut); p.local[N(b)] = self.flat(net[b] - net[a]) @ self.cup(b, curl * (1 - .2 * i))


class Skin:
    """The sails of one side: they span what the bones span, and what they lose in width they gain in depth"""
    def __init__(self, rig, side):
        self.rig, self.side, self.flip = rig, side, np.array([1 if side == "L" else -1, 1, 1]); self.swap = str.maketrans("L", side)
        self.nodes = [(f"sail{side}{i + 2}{q}", i, u, v, *(o * self.flip for o in self.ways(i, u, v))) for i, nodes in enumerate(NODES) for q, (u, v) in zip("abcd", nodes)]  # name, sail, place on it, and there the way across and down

    @staticmethod
    def ways(i, u, v, move=lambda p, w: p): return (web(i, u + .1, v, move) - web(i, u - .1, v, move)) / .2, (web(i, u, v, move) - web(i, u, v - .12, move)) / .12

    def hang(self, p, air):
        """puts the bones of the sails where they belong, with all other bones as they are now; air: how full of it each sail is, towards the belly"""
        R = self.rig; known = {}
        def whole(b): known[b] = known.get(b) or world(p, b); return known[b]
        def move(q, w): return sum(k * (at + G @ (q * self.flip - R.H[b])) for b, k in ((b.translate(self.swap), k) for b, k in w.items() if k > 1e-3) for at, G in [whole(b)])
        turned = lambda w: whole(max(w, key=w.get).translate(self.swap))[1]
        for n, i, u, v, across, down in self.nodes:
            A, B = turned(RIBS[i][0](v)[1]), turned(RIBS[i][1](v)[1]); Q = A @ share(vector(A.T @ B), u); a, d = self.ways(i, u, v, move); wide, gap = np.linalg.norm(across), np.linalg.norm(a)
            if gap > .08 * wide: Q = share(vector(arc(Q @ across, a)), float(ease((gap / wide - .08) / .22))) @ Q; e = a / gap; f, g = (o - e * (o @ e) for o in (Q @ down, d)); Q = share(vector(arc(f, g)), float(ease((np.linalg.norm(g) / np.linalg.norm(f) - .15) / .3) * ease((gap / wide - .08) / .22))) @ Q
            slack = math.sqrt(max(wide ** 2 - gap ** 2, 0)); q = web(i, u, v, move) + Q @ (0, -1, 0) * math.sin(math.pi * u) * (.24 * wide * air[i] + .42 * slack * math.tanh(3 * (air[i] - .3))) * (.75 + .25 * v); q[2] = max(q[2], .02)
            at, G = whole(R.P[n]); p.local[n] = G.T @ Q; p.slid[n] = G.T @ (q - at) - (R.H[n] - R.H[R.P[n]]); p.size[n] = frame(R.H[n], R.T[n]) @ (1, min(max(gap / wide, .12), 2.4 if i == 4 else 1.4), 1)


RIG = Rig(BONES); WEBS, SKINS = {s: Web(RIG, s) for s in "LR"}, {s: Skin(RIG, s) for s in "LR"}
SIDE = "fold lift sweep twist elbow wrist fan curl billow thumb hand wrap ear flare hip splay knee ankle claw plant out fwd up".split()
D = Dial("x y z pitch roll yaw bend tilt twirl nod tip look hx hy hz jaw lid tailx taily tailz " + " ".join(n + s for s in "LR" for n in SIDE)); STEADY = .6


def stance(p, k):
    """trunk and head; the head's aim is given in the world"""
    p.shift(k.x, k.y, k.z); p.turn("hips", k.pitch, k.roll, k.yaw); p.turn("chest", k.bend, k.tilt, k.twirl); p.local["head"] = world(p, "chest")[1].T @ turn(k.nod, k.tip, k.look)


def body(p, v, o):
    """v: the pose; o: small motion on top of it, which the head only follows in part"""
    k = D.read(v + o); stance(p, k); still = Pose(RIG); stance(still, D.read(v)); p.slide("head", *(world(p, "chest")[1].T @ ((world(still, "head")[0] - world(p, "head")[0]) * STEADY + [k.hx, k.hy, k.hz])))
    p.turn("jaw", k.jaw); [p.turn(f"tail{i}", k.tailx * f, k.taily * f, k.tailz * f) for i, f in ((1, .8), (2, .4), (3, .3), (4, .3))]; [p.local.__setitem__("lid" + s, spin(EYES[s][2], (-133 if s == "R" else 133) * (1 - min(max(k.lid, 0), 1)))) for s in "LR"]
    for s, m in (("L", 1), ("R", -1)):
        w = {n: getattr(k, n + s) for n in SIDE}; WEBS[s].put(p, **{n: w[n] for n in SIDE[:11]}); p.wound = {**getattr(p, "wound", {}), s: min(max(w["wrap"], 0), 1)}; p.wound[s] and WEBS[s].wrap(p, p.wound[s]); p.turn("ear" + s, w["ear"], w["flare"] * m, w["flare"] * m * .5)
        p.turn("thigh" + s, w["hip"], w["splay"] * m, w["splay"] * m * .8); p.turn("shin" + s, w["knee"]); p.turn("foot" + s, w["ankle"]); p.turn("claws" + s, w["claw"])
        if w["plant"] > 0: F = "foot" + s; q = min(w["plant"], 1); a, G = world(p, F); leg(p, ("thigh" + s, "shin" + s, F), a * (1 - q) + (RIG.H[F] + [w["out"] * m, w["fwd"], w["up"]]) * q, G @ share(vector(G.T), q))


def settle(p):
    """a wing that would go through the ground lies down flat on it, and so does the tail; then the sails are hung"""
    for i in range(1, 5): above(p, f"tail{i}", f"tail{i}", TAIL[i], .022)
    for s in "LR":
        m = FLIP if s == "R" else np.eye(3); elbow, wrist = m @ ELBOW, m @ WRIST; arm, fore = "arm" + s, "fore" + s; above(p, arm, arm, elbow, .05); at, G = world(p, fore); hand = [(f"digit{s}{i + 2}a", f"digit{s}{i + 2}b", *(m @ np.array(q) for q in f[1:])) for i, f in enumerate(FINGERS)]
        low = min(z for a, b, joint, tip in hand for q, Q in [world(p, b)] for z in (q[2], (q + Q @ (np.array(tip) - RIG.H[b]))[2])); k = float(ease((.05 - low) / .22)) * (1 - p.wound[s])
        if k > 0: n, U = G @ (0, -1, 0), world(p, arm)[1]; p.local[fore] = U.T @ share(vector(arc(n, (0, 0, math.copysign(1, n[2])))), k) @ U @ p.local[fore]
        above(p, fore, fore, wrist, .05)
        for a, b, joint, tip in hand: above(p, a, a, joint, .03); above(p, b, b, tip, .026)
        SKINS[s].hang(p, [p.fill[s]] * 4 + [.35])


def beat(k, s): """how far a wing has swept towards the belly, degrees"""; a = math.radians(k.__dict__["twist" + s]); return k.__dict__["sweep" + s] * math.cos(a) - k.__dict__["lift" + s] * math.sin(a)


TRAIL = [("tail1", 2.2, .30, 20), ("tail2", 2.5, .28, 22), ("tail3", 2.8, .26, 24), ("tail4", 3.2, .26, 26), *((n + s, f, d, most) for s in "LR" for n, f, d, most in (("ear", 4.2, .22, 22), ("thigh", 1.9, .34, 11), ("shin", 2.4, .32, 17), ("foot", 3.0, .30, 16)))]
BAT = Actor(RIG, D, body, TRAIL, [(lambda v, s=s: beat(D.read(v), s), n + s, g, f, .6, most) for s in "LR" for n, g, f, most in (("billow", 1 / 28, 5.5, 1), ("curl", .55, 5.0, 24))], {}, settle)


def flap(f, up=52, down=-44, slant=60, fold=.06, bent=.46, twist=44, tilt=16):
    """numbers of both wings in flight, f 0 at the top of the beat: spread and flat on the air on the way down, folded and edge on on the way up"""
    c = lambda at: math.cos(math.tau * (f - at)); lift = (up + down) / 2 + (up - down) / 2 * c(0); a = math.radians(slant)
    return dict(lift=lift * math.cos(a), sweep=-lift * math.sin(a), twist=twist + tilt * c(.25), fold=fold - bent * c(.24), elbow=8 + 14 * c(.80), wrist=4 + 16 * c(.82), fan=5 * c(.25))


def one(s, f, **k): """flap for one wing"""; return {n + s: x for n, x in flap(f, **k).items()}


READY = D(y=.16, z=.47, pitch=1, bend=2, nod=4, jaw=8, tailx=-12, ear=6, hipL=16, kneeL=-64, ankleL=94, clawL=4, hipR=32, kneeR=-83, ankleR=100, clawR=10, splay=7, **flap(0))


def hover(f, k=1.0):
    """what the body does against its wings: it sinks into the beat and is lifted out of it"""
    c = lambda at: math.cos(math.tau * (f - at)); return k * D(z=-.045 * c(.25), y=.012 * c(.4), pitch=3.5 * c(.12), bend=-3 * c(.3), tailx=6 * c(.5), nod=1.2 * c(.3))


def beats(f, k=1.0, **o):
    """the motion of a wingbeat on top of a pose that holds the wings as at its top"""
    return D(**flap(f, **o)) - D(**flap(0, **o)) + hover(f, k) - hover(0, k)


def strokes(T, *marks):
    """t -> which wingbeat it is, through marks (time, beats[, speed]); whole numbers are pauses at the top"""
    line = Curve(T, 0, [(t, np.array([float(f)]), *v) for t, f, *v in marks], np.zeros(1)); return lambda t: line(t)[0]


def mix(a, b, k, **o): return D(a * (1 - k) + b * k, **o)


def tremble(t, a, b, deg=1.0): """a short shake of the head and the wings between two moments"""; k = deg * ramp(t, a, a + .06) * (1 - ramp(t, b - .12, b)); w = math.sin(math.tau * 13 * t); return k * D(tip=2.2 * w, look=1.6 * math.sin(math.tau * 9 * t), lift=2.4 * math.sin(math.tau * 11 * t), jaw=2.5 * w, ear=5 * w)


def quiver(t, a, b, rate=5.5, k=1.0):
    """fast shallow beats that hold it up while the wings stay spread, between two moments"""
    return k * ramp(t, a, a + .10) * (1 - ramp(t, b - .10, b)) * (D(**flap((t - a) * rate, **FURY)) - D(**flap(0, **FURY)) + hover((t - a) * rate, .5) - hover(0, .5))


def ready(t, T=5 / 3, n=5):
    """hovers on the spot, drifts in a lying eight, one ear for this and one for that, a foot that opens and closes"""
    f = t / T * n; w = lambda lag=0, n=1: wave(t, T / n, lag) - wave(0, T / n, lag)
    return beats(f) + D(x=.035 * w(), z=.018 * w(.1, 2), roll=3 * w(.06), yaw=3 * w(.15), earL=-20 * bump(t, .55, .09) + 9 * bump(t, .68, .07), earR=16 * bump(t, 1.15, .10), look=4 * bump(t, .62, .2) - 3 * bump(t, 1.2, .25), lid=bump(t, .98, .07), hipL=5 * w(.2), hipR=6 * w(.7), clawR=34 * bump(t, .78, .30), clawL=20 * bump(t, 1.38, .22), jaw=6 * w(.3))


def idle(t, T=10 / 3, n=8): f = t / T * n; return beats(f, .9, up=42, down=-34) + D(lid=max(bump(t, .52, .08), bump(t, 1.78, .08), bump(t, 2.9, .09)), clawL=30 * bump(t, 1.35, .4), clawR=30 * bump(t, 2.55, .4), kneeR=-8 * bump(t, 2.5, .5), hipR=-10 * bump(t, 2.5, .5), tailx=-10 * bump(t, 2.55, .5), x=.05 * wave(t, T), z=.03 * wave(t, T / 2, .1), roll=4 * wave(t, T, .05), yaw=5 * wave(t, T, .2), look=26 * (ramp(t, .5, .8) - ramp(t, 1.5, 1.75)) - 22 * (ramp(t, 1.75, 2.05) - ramp(t, 2.75, 3.1)), nod=6 * bump(t, 1.15, .4), tip=7 * bump(t, 1.1, .5) - 8 * bump(t, 2.4, .5), earL=-26 * bump(t, .9, .09) + 14 * bump(t, 1.03, .08) + 12 * bump(t, 2.3, .1), earR=-22 * bump(t, 2.15, .09) + 12 * bump(t, 2.28, .08), hipL=6 * wave(t, T / 2, .2))


def daze(t, T=5 / 3):
    """five beats that come too slowly while it sinks and too fast when it catches itself, the left wing late and weak"""
    s = t / T; w = lambda at, n=1: math.sin(math.tau * n * (s - at)); f = 5 * (s - .5 * w(0) / math.tau); k = .8 + .3 * w(.25)
    return D(**one("R", f, up=46 * k, down=-32 * k, fold=.16), **one("L", f - .14, up=28 * k, down=-20 * k, fold=.36, twist=34)) + hover(f, 1.3) + D(x=.08 * w(.10), y=.05 * w(.4), z=.12 * w(-.05), roll=15 * w(.06), pitch=7 * w(.35), yaw=8 * w(.3), tilt=-7 * w(.16), nod=9 * w(.42), tip=17 * w(.22), look=12 * w(.05), jaw=8 * w(.3), earL=14 * w(.1, 2), earR=14 * w(.3, 2), hipL=9 * w(.2), hipR=-9 * w(.25))


def brace(t, T=5 / 3):
    """breathes in its cloak, which swells and closes again, peers over the rim from one side to the other, blinks, and shivers once"""
    w = lambda lag, n=1: wave(t, T / n, lag) - wave(0, T / n, lag); k = math.sin(math.tau * 12 * t) * bump(t, 1.12, .24); look = lambda *v: sum(x * (ramp(t, a, a + .10) - ramp(t, b, b + .10)) for x, a, b in v)
    return D(wrap=-.045 * (.5 - .5 * math.cos(math.tau * t / T)), z=.010 * w(-.25), pitch=1.6 * w(-.2), bend=-2.2 * w(-.2), roll=1.2 * w(0), look=look((-13, .22, .62), (7, .74, 1.3)), tip=look((5, .24, .6), (-6, .76, 1.28)), nod=-3 * bump(t, .45, .4) + 1.0 * k, hz=.008 * w(-.1), thumb=5 * w(.1) + 2 * k, lid=max(bump(t, .68, .08), .35 * bump(t, 1.12, .2)), tailz=8 * w(.4), earL=-22 * bump(t, .45, .1) + 10 * bump(t, .6, .09) + 5 * k, earR=-18 * bump(t, .95, .1) + 9 * bump(t, 1.08, .09) - 5 * k)


CALM = D(READY, y=.10, z=.46, pitch=0, nod=2, jaw=0, ear=2, **flap(0, up=42, down=-34))
COIL = D(READY, y=.40, z=.66, pitch=-4, bend=-10, nod=-16, jaw=44, lift=16, sweep=38, twist=16, fold=-.45, elbow=10, wrist=14, hipL=-26, hipR=-36, kneeL=26, kneeR=20, tailx=-34, ear=-24)
BITE = D(READY, y=.09, z=.78, pitch=50, bend=6, nod=20, hy=-.06, jaw=5, lift=16, sweep=-74, twist=4, fold=-.3, elbow=-6, wrist=-8, hipL=30, hipR=16, kneeL=-30, kneeR=-16, ankle=60, tailx=-36, ear=-30)
STRIKE = [(0, READY), (.13, mix(READY, COIL, .66, jaw=22)), (.25, COIL), (.35, mix(COIL, BITE, .60, jaw=52, nod=2)), (.40, BITE, 1.2), (.47, D(BITE, y=.05, z=.76, tip=-17, look=-9, nod=26, jaw=1)), (.55, D(BITE, y=.09, z=.74, tip=18, look=10, nod=14, jaw=1, sweep=-62, lift=30)),
          (.68, D(READY, y=.18, z=.60, pitch=26, tip=-7, jaw=18, **flap(.40))), (.84, D(READY, y=.24, z=.58, pitch=16, bend=-2, jaw=14, **flap(.80))), (1.0, READY)]
CLAW = D(READY, y=.30, z=.62, pitch=2, bend=-6, yaw=-30, twirl=-12, roll=8, look=6, jaw=30, liftR=101, sweepR=-68, foldR=-.5, handR=.7, twistR=3, elbowR=47, wristR=0, fanR=0, thumbR=-64, liftL=6, sweepL=-26, foldL=-.7, twistL=16, elbowL=8, wristL=8, hipL=-18, kneeL=-30, hipR=16)
RAKE = D(READY, y=.054, z=.55, pitch=24, bend=6, yaw=26, twirl=16, roll=-10, look=-8, nod=10, jaw=52, liftR=-12, sweepR=12, twistR=39, elbowR=3, wristR=-20, foldR=.59, handR=1.0, fanR=0, thumbR=-12, liftL=34, sweepL=-46, foldL=-.7, twistL=6, elbowL=0, wristL=-4, hipL=26, hipR=2)
REAPED = D(READY, y=.06, z=.50, pitch=34, bend=8, yaw=44, twirl=24, roll=-16, look=18, nod=6, jaw=32, liftR=-31, sweepR=24, foldR=.5, handR=.8, elbowR=19, twistR=38, fanR=0, thumbR=-11, liftL=44, sweepL=-50, foldL=-.6, twistL=0, elbowL=0, wristL=-6, hipL=30, hipR=6)
SLASH = [(0, READY), (.12, D(mix(READY, CLAW, .55), **one("L", .35))), (.24, CLAW), (.31, D(CLAW, y=.32, z=.65, yaw=-36, twirl=-15, thumbR=-70)), (.40, RAKE, 1.35), (.48, REAPED), (.56, D(REAPED, y=.10, z=.47, tailx=-36, yaw=48, twirl=26, liftR=-36, sweepR=28, nod=2, jaw=18)),
         (.72, D(READY, y=.20, z=.55, pitch=20, yaw=16, twirl=6, roll=-5, jaw=14, **one("L", .45), **one("R", .64))), (.86, D(READY, y=.20, z=.54, pitch=13, yaw=-3, jaw=10, **flap(.83))), (1.0, READY)]


def turned(v):
    """the same pose with left and right changed over"""
    w = v.copy()
    for n, i in D.at.items(): w[D.at.get(n[:-1] + {"L": "R", "R": "L"}.get(n[-1], ""), i)] = -v[i] if n in ("x", "roll", "yaw", "tilt", "twirl", "tip", "look", "hx", "taily", "tailz") else v[i]
    return w


SLASH = [(t, v if t in (0, 1) else turned(v), *speed) for t, v, *speed in SLASH]  # with the left claw, which the player sees best
APEX = D(READY, y=.16, z=1.16, pitch=50, bend=16, nod=34, jaw=30, fold=.92, lift=-6, sweep=16, twist=0, elbow=6, wrist=6, hip=-34, knee=44, ankle=50, claw=40, tailx=10)
POUNCE = D(READY, y=-.34, z=.38, pitch=-34, bend=-6, nod=14, hy=-.05, jaw=48, fold=-1, lift=52, sweep=-10, twist=-10, elbow=-4, wrist=-4, hip=-58, knee=-26, ankle=-8, claw=-26, splay=14, tailx=-46, ear=-20)
STOMP = [(0, READY), (.12, D(READY, z=.40, y=.24, pitch=20)), (.30, D(READY, y=.28, z=.84, pitch=6, bend=-6, nod=10, hip=0)), (.45, D(READY, y=.24, z=1.12, pitch=20, nod=24, hip=-20, knee=20)), (.54, APEX), (.63, mix(APEX, POUNCE, .55, z=.96, fold=.3)), (.70, POUNCE, 1.2), (.80, D(POUNCE, y=-.27, z=.28, pitch=-16, bend=14, nod=26, jaw=8, lift=20, sweep=30, twist=20, fold=-.7, hip=-66, knee=6, claw=30)),
         (.92, D(POUNCE, y=-.24, z=.32, pitch=-12, bend=10, nod=16, tip=14, jaw=24, lift=40, sweep=-20, fold=-.2, hip=-62, knee=4, claw=30, tailx=-72)), (1.08, D(READY, y=-.02, z=.56, pitch=-6, bend=-4, jaw=20, hip=-24, tailx=-50, **flap(.4))), (1.25, D(READY, y=.22, z=.54, pitch=16, **flap(1))), (1.5, READY)]
FURY = dict(up=13, down=-13, slant=35, fold=.0, bent=.14, twist=0, tilt=12)  # fast, shallow beats of wings held high
THREAT = D(READY, y=.20, z=.62, pitch=0, bend=-4, nod=8, hy=-.07, jaw=46, hipL=-34, hipR=-20, kneeL=-6, kneeR=-26, ankle=26, claw=-14, splay=18, tailx=4, ear=-20, fold=-.8, twist=0, elbow=4, wrist=6, liftL=8, sweepL=-60, liftR=36, sweepR=24)
CLOAK = D(y=.0, z=-.12, pitch=-3, yaw=40, bend=16, nod=-2, look=-8, hy=.10, hz=.02, tailx=-26, tailz=-10, ear=-14, plant=1, out=-.03, fwd=-.04, splay=-8, wrap=1, lift=10, sweep=50, fold=.3)
WOUND = dict(half=(.27, .30, .31, .32, .32), front=(-.32, -.37, -.43, -.52, -.60), behind=(.20, .24, .23, .19, .12), wrist=(-.03, .70), elbow=(.8, .75, .3), thumb=((-.80, -.15, -.45), (-.2, -1, .5)), knuckle2=(-.03, .30), tip2=(.24, .02), knuckle3=(.13, .33), tip3=(.50, .10), knuckle4=(.28, .48), tip4=(.72, .36), knuckle5=(.34, .66), tip5=(.80, .62))  # the wound wing lies on a surface round the crouched body: half width, front and back of it at five heights, then (metres round it from the middle of its front, height) of wrist, knuckles and tips
for s, out in (("L", .0), ("R", -.03)): p = Pose(RIG); stance(p, D.read(D(CLOAK, yaw=0))); WEBS[s].wind(p, WOUND, out)
BALL = D(CLOAK, y=.17, z=.74, yaw=0, plant=0, out=0, fwd=0, hip=-48, knee=34, ankle=18, claw=30, splay=0, nod=10, hy=.10, hz=.0, look=0, lid=.55, tailx=-40, tailz=0)  # the same in the air, legs drawn up
SHRIEK = D(READY, y=.05, z=.57, pitch=-4, yaw=16, bend=-14, nod=2, hy=-.13, jaw=62, hipL=-40, hipR=-26, kneeL=0, kneeR=-22, ankle=22, claw=-24, splay=22, tailx=-8, ear=12, flare=14, fold=-1, twist=0, elbow=10, wrist=12, billow=.6, liftL=18, sweepL=-26, liftR=26, sweepR=26)
WAIL = [(0, READY), (.07, D(READY, z=.43, pitch=12)), (.19, D(READY, z=.56, pitch=0, bend=4, nod=12, jaw=2, lid=.3, hip=-20, knee=0, ankle=40, **flap(.46, fold=-.3))), (.36, D(BALL, z=.78)), (.45, D(BALL, z=.81, bend=17)), (.70, D(BALL, z=.62, bend=19, nod=16, lid=.8)), (.80, SHRIEK, 1.25), (.87, D(SHRIEK, y=.03, z=.61, hy=-.17, jaw=66, bend=-19, lift=6, liftL=24, liftR=32, sweepR=20)), (1.14, D(SHRIEK, y=.18, z=.58, jaw=58, nod=6, bend=-15)),
        (1.30, D(READY, y=.21, z=.47, pitch=14, jaw=18, **flap(.5))), (1.5, READY)]
RECOIL = D(READY, y=.38, z=.54, pitch=-8, bend=-14, nod=-30, tip=14, look=10, jaw=36, lift=30, sweep=46, fold=-.5, twist=10, hip=-44, knee=-14, ankle=30, tailx=20, ear=-40)
FLINCH = [(0, READY), (.08, RECOIL), (.17, D(RECOIL, y=.42, z=.50, pitch=-2, nod=-12, tip=-10, lift=10, sweep=30, jaw=22)), (.30, D(READY, y=.34, z=.44, pitch=16, jaw=18, **flap(.0))), (.5, READY)]
DAZE = D(READY, x=0, y=.20, z=.425, pitch=18, bend=10, nod=28, jaw=24, hip=-10, knee=-26, ankle=54, ear=-44, flare=14, tailx=-34, lift=0, sweep=0, twist=0, fold=0, elbow=0, wrist=0, fan=0)
CRUISE = dict(up=46, down=-40, slant=24, fold=.06, bent=.50)
FLY = D(READY, y=.12, z=.52, pitch=44, bend=-2, nod=0, jaw=8, hipL=34, hipR=20, kneeL=-44, kneeR=-30, ankle=62, tailx=-34, ear=-10, **flap(0, **CRUISE))
RUSH = dict(up=44, down=-34, slant=4, fold=.16, bent=.40, twist=6, tilt=16)
DIVE = D(READY, y=.12, z=.52, pitch=66, bend=-8, nod=4, hy=-.05, jaw=30, hipL=48, hipR=40, kneeL=-84, kneeR=-66, ankle=84, claw=40, tailx=-40, ear=-46, **flap(0, **RUSH))
LIMP = D(READY, y=.40, z=.52, pitch=-24, bend=-16, nod=-40, jaw=40, lid=.5, lift=50, sweep=40, fold=0, hip=-40, knee=-10, tailx=0)
DEAD = D(y=.46, z=-.236, pitch=-84, bend=-13, nod=-126, tip=40, look=14, hz=-.065, hy=.015, jaw=26, lid=1, tailx=-76, foldL=-.5, liftL=4, sweepL=-34, foldR=.3, liftR=-20, sweepR=-34, billow=-.1, hipL=-46, hipR=-70, kneeL=36, kneeR=60, ankle=44, claw=50, splay=16)
COLLAPSE = [(0, READY), (.08, LIMP), (.25, D(LIMP, y=.44, z=.60, pitch=-10, nod=-10, lid=.2, **flap(.0))), (.41, D(LIMP, y=.40, z=.47, pitch=-18, nod=-18, roll=-14, jaw=30, **flap(.45, down=-20))), (.57, D(LIMP, y=.42, z=.53, pitch=-14, nod=-30, roll=12, tip=12, lid=.7, jaw=36, **one("L", .97, up=30), **one("R", .80, up=44))),
            (.92, D(DEAD, z=-.222, pitch=-82, hz=.0, lid=.8, jaw=40, lift=60, sweep=26, fold=.1, nod=-100, hip=-40, knee=0, tailx=-40), 1.8), (.99, D(DEAD, z=-.15, pitch=-90, lid=.9, jaw=16, nod=-112, liftL=30, sweepL=-14, liftR=14, sweepR=-20, hipL=-60, hipR=-82)), (1.10, D(DEAD, liftL=2, liftR=-22)), (1.20, D(DEAD, z=-.231, jaw=29)), (1.32, DEAD), (5 / 3, DEAD)]
BURST = D(READY, y=.13, z=.86, pitch=-6, yaw=10, bend=-14, nod=-8, hy=-.05, jaw=62, fold=-1, twist=0, elbow=-2, wrist=-4, liftL=26, sweepL=-36, liftR=36, sweepR=8, hipL=-30, hipR=-12, kneeL=-10, kneeR=-34, ankle=34, claw=-22, splay=22, tailx=-4, ear=14, flare=14)
SCREAM = [(0, READY), (.17, D(READY, y=.20, z=.39, pitch=20, bend=6, nod=16, jaw=0, lid=.5, liftL=36, liftR=36)), (.33, D(READY, y=.17, z=.60, pitch=2, bend=6, nod=18, jaw=0, lid=.6, hip=-24, knee=4, ankle=34, **flap(.5, down=-54, fold=-.35))), (.44, D(BALL, z=.80, wrap=.72, nod=14, lid=.7)), (.57, BURST, 1.2), (.68, D(BURST, z=.91, nod=-16, jaw=66, bend=-19, liftL=33, liftR=43)), (1.00, D(BURST, z=.85, nod=-4, look=-8, tip=6)), (1.31, D(BURST, z=.64, nod=6, look=8, tip=-6, hy=-.11, jaw=52, liftL=34, liftR=42)),
          (1.49, D(READY, y=.18, z=.42, pitch=14, bend=4, jaw=16, **flap(.5, down=-50, fold=-.2))), (11 / 6, READY)]


LEGS = [n + s for s in "LR" for n in ("thigh", "shin", "foot")]


def once(T, keys, shake=None, *marks, **k): line = strokes(T, *marks) if marks else None; return BAT.clip(T, 0, keys, lambda t: (beats(line(t)) if line else D()) + (shake(t) if shake else D()), **k)


CLIPS = {"ready": BAT.clip(5 / 3, 1, [(0, READY)], ready), "idle": BAT.clip(10 / 3, 1, [(0, CALM)], idle), "strike": once(1.0, STRIKE), "strike_b": once(1.0, SLASH), "heavy": once(1.5, STOMP, None, (0, 0), (.23, 1, 1), (.45, 2), (1.25, 2), (1.5, 3, 1), stiff=LEGS), "cast": once(1.5, WAIL, lambda t: tremble(t, .80, 1.20, 1.5) + tremble(t, .40, .76, .5) + quiver(t, .84, 1.22), stiff=LEGS, lead=dict(wrap=.035)),
         "charge": BAT.clip(7 / 6, 1, [(0, THREAT)], lambda t: beats(t / (7 / 6) * 6, .35, **FURY) + D(z=.045 * wave(t, 7 / 6), y=.035 * wave(t, 7 / 6, .2), x=.03 * wave(t, 7 / 6, .4), roll=4 * wave(t, 7 / 6, .1), look=5 * wave(t, 7 / 6, .3), jaw=6 * wave(t, 7 / 18), hipL=9 * wave(t, 7 / 12), hipR=-9 * wave(t, 7 / 12), claw=8 * wave(t, 7 / 12, .3))), "guard": BAT.clip(5 / 3, 1, [(0, CLOAK)], brace, stiff=LEGS), "hit": once(.5, FLINCH, None, (0, 0), (.24, 0), (.5, 1, 1)), "stagger": BAT.clip(5 / 3, 1, [(0, DAZE)], daze),
         "fall": BAT.clip(5 / 3, 0, COLLAPSE, back=False), "walk": BAT.clip(4 / 3, 1, [(0, FLY)], lambda t: beats(t * 3, 1.2, **CRUISE) + D(x=.04 * wave(t, 4 / 3), roll=5 * wave(t, 4 / 3, .1), yaw=3 * wave(t, 4 / 3, .2), hipL=6 * wave(t, 2 / 3, .2), hipR=6 * wave(t, 2 / 3, .7))), "run": BAT.clip(1.0, 1, [(0, DIVE)], lambda t: beats(t * 4, 1.1, **RUSH) + D(roll=6 * wave(t, 1), yaw=3 * wave(t, 1, .1), x=.03 * wave(t, 1, .2), jaw=6 * wave(t, .5))), "roar": once(11 / 6, SCREAM, lambda t: tremble(t, .60, 1.36) + quiver(t, .66, 1.30), lead=dict(wrap=.03))}
