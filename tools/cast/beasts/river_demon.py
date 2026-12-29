"""River demon: a black flood dragon that lies on its belly, raises its neck and carries a drowned ship's lantern at its jaw.
Skull, antlers and mane are the generated ones; neck, trunk, tail, limbs and fins are built here as closed skins that share their shape and their bones where they meet."""
import math
from .chains import Flow, Shape, Strand, Texels, Trail, V, about, adder, aim, along, blow, curve, graph, ink, leg, links, live, mend, mix, noise, np, pose, puff, ramp, relief, sever, share, sharer, shiver, step, swing, unit, unseen, unwrap, where
from .motion import Rig, turn

HEIGHT = 2.1
FACES = 14000
TONE = .62
SMOOTH = 8

# ---- places on the generated head ----
TURN = math.radians(22)  # it was built looking to its left
SIDE, FORE, UP = np.array([math.cos(TURN), math.sin(TURN), 0]), np.array([math.sin(TURN), -math.cos(TURN), 0]), np.array([0, 0, 1.0])
face = lambda s, f, z: np.array([-.105, -1.18, 0]) + s * SIDE + f * FORE + z * UP  # metres to its left, in front of the eyes, above the ground
facing = lambda p: np.stack([(p - face(0, 0, 0)) @ SIDE, (p - face(0, 0, 0)) @ FORE, p[..., 2]], -1)
EYES = {"eye_l": face(.140, .012, 1.661), "eye_r": face(-.075, .012, 1.661)}
SKULL = (-.18, -.83, 1.47)  # where the head turns on the neck

# ---- the line of the body: from the skull down the neck, along the back, to the tip of the tail, which is built straight ----
MIDST = -.22  # the plane it is symmetrical about
SPINE = [(MIDST, 1.02, .33), (MIDST, .62, .34), (MIDST, .22, .34), (MIDST, -.16, .34), (MIDST, -.60, .35)]
NAPE = [SPINE[-1], (-.215, -.93, .47), (-.20, -1.10, .72), (-.185, -1.08, .97), (-.18, -.98, 1.20), SKULL]
TAIL_LONG = [.300, .274, .305, .318, .292, .282, .283, .260, .294, .283, .330]
TAIL = [(MIDST, 1.06 + sum(TAIL_LONG[:i]), .325 - .10 * float(step(i, 0, 11))) for i in range(12)]
LINE = curve([*NAPE[::-1], *SPINE[3::-1], *TAIL[1:]], 1200); FAR = np.append(0, np.cumsum(np.linalg.norm(np.diff(LINE, axis=0), axis=1))); WAY = np.gradient(LINE, axis=0); WAY /= np.linalg.norm(WAY, axis=1)[:, None]
reach = lambda q: float(FAR[((LINE - np.asarray(q)) ** 2).sum(1).argmin()])  # how far from the skull a place on the line is
CROWN = np.empty_like(WAY); _k = len(LINE) // 2; CROWN[_k] = unit(UP - WAY[_k] * WAY[_k][2])
for _i in [*range(_k + 1, len(LINE)), *range(_k - 1, -1, -1)]: _u = CROWN[_i - 1 if _i > _k else _i + 1]; CROWN[_i] = unit(_u - WAY[_i] * (_u @ WAY[_i]))  # towards the spines
LEFT = np.cross(WAY, CROWN); END = float(FAR[-1])
GIRTH = Flow([(-.1, (.205, .28, .175, 2)), (.05, (.225, .322, .175, 2)), (.20, (.235, .320, .185, 2)), (.30, (.236, .285, .195, 2)), (.42, (.232, .258, .212, 2.1)), (.56, (.230, .238, .235, 2.1)), (.74, (.240, .232, .265, 2.2)), (.95, (.268, .235, .305, 2.3)), (1.20, (.320, .255, .335, 2.4)), (1.50, (.362, .290, .340, 2.5)), (1.85, (.370, .308, .335, 2.6)), (2.25, (.366, .310, .334, 2.6)), (2.60, (.348, .305, .333, 2.6)),
              (2.95, (.338, .300, .325, 2.5)), (3.20, (.300, .276, .292, 2.4)), (3.45, (.255, .243, .248, 2.2)), (3.80, (.206, .200, .192, 2.1)), (4.30, (.163, .165, .150, 2)), (4.90, (.128, .132, .118, 2)), (5.45, (.098, .104, .090, 2)), (5.95, (.066, .072, .060, 2)), (6.20, (.036, .040, .034, 2)), (END, (.008, .010, .008, 2))])  # half width, height above and depth below the line, and how square the belly is
_G = np.stack([GIRTH(s) for s in FAR])
at_line = lambda s: [np.stack([np.interp(s, FAR, M[:, k]) for k in range(3)], -1) for M in (LINE, WAY, CROWN, LEFT)]
GAUSS = lambda x, w: np.exp(-(x / w) ** 2)


def hull(s, phi):
    """distance of the skin from the line, `phi` degrees round from the spines to its left: trunk with ridge, shoulder blades and haunches"""
    w, u, d, n = (np.interp(s, FAR, _G[:, k]) for k in range(4)); a = np.radians(phi); c, q = np.cos(a), np.sin(a); h, n = np.where(c > 0, u, d), np.where(c > 0, 2, n); side = np.abs((np.asarray(phi) + 180) % 360 - 180)
    return (abs(q / w) ** n + abs(c / h) ** n) ** (-1 / n) + .012 * GAUSS(side, 9) * step(s, .3, .6) + .030 * GAUSS(s - 1.42, .17) * GAUSS(side - 58, 30) + .040 * GAUSS(s - 2.88, .22) * GAUSS(side - 66, 34) - .016 * GAUSS(s - 1.80, .16) * GAUSS(side - 80, 34) - .012 * GAUSS(s - 1.08, .10) * GAUSS(side - 80, 40)


def on_line(p):
    """where points are along the body, how many degrees round, and how far out"""
    i = np.concatenate([((q[:, None] - LINE[None, ::3]) ** 2).sum(2).argmin(1) * 3 for q in np.array_split(p, len(p) // 4000 + 1)]); lo = np.clip(i[:, None] + np.arange(-3, 4), 0, len(LINE) - 1); i = lo[np.arange(len(p)), ((p[:, None] - LINE[lo]) ** 2).sum(2).argmin(1)]; d = p - LINE[i]; a, b = (d * CROWN[i]).sum(1), (d * LEFT[i]).sum(1); return FAR[i] + (d * WAY[i]).sum(1), np.degrees(np.arctan2(b, a)), np.hypot(a, b)


# ---- skeleton ----
SPINES, NECKS, TAILS = ("hips", "spine1", "spine2", "chest"), tuple(f"neck{i}" for i in range(1, 10)), tuple(f"tail{i}" for i in range(1, 12))
_n = reach(SPINE[-1]); NECK = [np.array([np.interp(_n * (1 - i / 9), FAR, LINE[:, k]) for k in range(3)]) for i in range(10)]
LEGS = {"fl": ("arm_l", "fore_l", "hand_l", "claw_l"), "fr": ("arm_r", "fore_r", "hand_r", "claw_r"), "hl": ("thigh_l", "shin_l", "foot_l", "toe_l"), "hr": ("thigh_r", "shin_r", "foot_r", "toe_r")}
LIMB = {"f": [(.255, -.46, .375), (.625, -.27, .330), (1.000, -.507, .105), (1.104, -.637, .050), (1.2175, -.774, .030)], "h": [(.205, .92, .365), (.590, .74, .345), (.961, .979, .120), (.924, .792, .050), (.895, .613, .030)]}  # hip, knee, ankle, ball and tip of the left side, from the plane of symmetry
JOINTS = {k: [np.array((MIDST + (x if k[1] == "l" else -x), y, z)) for x, y, z in LIMB[k[0]]] for k in LEGS}
BLADE = {k: (np.array((MIDST + (.09 if k == "l" else -.09), -.34, .60)), JOINTS["f" + k][0]) for k in "lr"}  # shoulder blades
HOOK = face(-.062, .185, 1.452); CHAIN, LAMP = .115, .32
def feeler(side, start, long, n, out, lift):
    """a whisker as a long soft curve: leaves the snout sideways, turns back along the head; out and lift: degrees backwards and upwards at its root, middle and tip"""
    p, line = np.array(start), []
    for t in (np.arange(24) + .5) / 24: h, e = (math.radians(np.interp(t, (0, .5, 1), v)) for v in (out, lift)); line.append(p); p = p + long / 24 * np.array([side * math.cos(h) * math.cos(e), -math.sin(h) * math.cos(e), math.sin(e)])
    return [face(*q) for q in curve(line + [p], n)]


WHISKERS = {"whisk_l": feeler(1, (.135, .185, 1.605), 1.34, 9, (-16, 34, 62), (-16, 10, -14)), "whisk_r": feeler(-1, (-.075, .185, 1.605), 1.34, 9, (-16, 34, 62), (-16, 10, -14)), "tuft_l": feeler(1, (.215, -.10, 1.50), .60, 5, (6, 40, 66), (-24, -14, 8)), "tuft_r": feeler(-1, (-.165, -.10, 1.50), .60, 5, (6, 40, 66), (-24, -14, 8))}; HAIRS = {"w": 9, "t": 5}  # bones of each
LOCKS = {"lock_l": (V(.06, -.74, 1.37), V(.17, -.63, 1.11)), "lock_r": (V(-.435, -.92, 1.39), V(-.595, -.93, 1.15))}  # the long hair on both sides of the throat, from its roots to its tips
run = lambda names, first, P: [(n, (first, *names)[i], tuple(P[i]), tuple(P[i + 1])) for i, n in enumerate(names)]
BONES = [("root", None, (0, 0, 0), (0, 0, .2))] + run(SPINES, "root", SPINE) + run(NECKS, "chest", NECK) + [("head", NECKS[-1], SKULL, tuple(face(.03, .26, 1.62))), ("jaw", "head", tuple(face(.03, -.12, 1.55)), tuple(face(.03, .26, 1.45)))]
BONES += [(n, "head", tuple(c - .02 * SIDE * (1 if n == "eye_l" else -1)), tuple(c + .03 * SIDE * (1 if n == "eye_l" else -1))) for n, c in EYES.items()] + [("chain", "jaw", tuple(HOOK), tuple(HOOK - CHAIN * UP)), ("lamp", "chain", tuple(HOOK - CHAIN * UP), tuple(HOOK - (CHAIN + LAMP) * UP)), ("flame", "lamp", tuple(HOOK - (CHAIN + .18) * UP), tuple(HOOK - (CHAIN + .10) * UP))]
BONES += [b for k, p in WHISKERS.items() for b in links(k, "head", p, HAIRS[k[0]])] + [(n, "neck9", tuple(a), tuple(b)) for n, (a, b) in LOCKS.items()] + run(TAILS, "hips", TAIL) + [(f"blade_{k}", "chest", tuple(a), tuple(b)) for k, (a, b) in BLADE.items()] + [b for k, names in LEGS.items() for b in run(names, "blade_" + k[1] if k[0] == "f" else "hips", JOINTS[k])]
NAMES = [b[0] for b in BONES]; NTH = {n: i for i, n in enumerate(NAMES)}


# ---- skins that know how far a place is from them and which bones move it ----

class Trunk:
    """neck, back and tail in one"""
    names = ("head", *NECKS[::-1], *SPINES[::-1], *TAILS); at = [NTH[n] for n in names]; joints = np.array([reach(q) for q in (SKULL, *NECK[8::-1], *SPINE[3:0:-1], *TAIL[:-1])])

    def near(self, p): s, phi, r = on_line(p); return r - hull(s, phi), s

    def shares(self, s, p=None):
        """every point follows the two bones next to it; the skin over a shoulder blade slides with that. In front of the neck the head begins further down than behind it: its jaw reaches over the throat"""
        j = self.joints; gap = np.diff(np.concatenate([[j[0] - .3], j, [END]])); half = .5 * np.minimum(gap[1:], gap[:-1]); half[0] = .11
        if p is not None: O, _, C, _ = at_line(np.clip(s, 0, END)); s = s - .55 * np.maximum(-((p - O) * C).sum(1), 0) * (1 - step(s, .30, .75))
        past = np.stack([step(s, q - h, q + h) for q, h in zip(j, half)], 1); W = np.zeros((len(s), len(NAMES))); W[:, self.at] = np.concatenate([1 - past[:, :1], past[:, :-1] - past[:, 1:], past[:, -1:]], 1)
        if p is not None:
            for k, (a, b) in BLADE.items(): u = np.clip((p - a) @ (b - a) / ((b - a) @ (b - a)), 0, 1); q = .75 * (1 - step(np.linalg.norm(p - a - u[:, None] * (b - a), axis=1), .13, .34)) * step((p[:, 0] - MIDST) * (1 if k == "l" else -1), .0, .10); W *= (1 - q)[:, None]; W[:, NTH["blade_" + k]] += q
        return W


def soften(P, w):
    """rows of numbers, each mixed with its neighbours over w rows; the ends stay"""
    i = np.arange(len(P)); K = np.exp(-((i[:, None] - i) / max(w, 1e-3)) ** 2 / 2) * (abs(i[:, None] - i) <= np.minimum(i, i[::-1])[:, None]); return K @ P / K.sum(1, keepdims=True)


class Tube:
    """round a bent axis. keys: (place on the axis, half thickness towards `out`, half width across, how far it stands out there); out: that direction at both ends; joints: (place, half width of the bend) between its bones; round, bend: metres over which the axis, and the sections across it, go round a corner"""
    def __init__(self, keys, out, bones, joints, n=72, round=.035, bend=.045):
        axis = [k[0] for k in keys]; C = curve(axis, n); h = float(np.linalg.norm(np.diff(C, axis=0), axis=1).mean()); self.C = soften(C, round / h); self.d = d = np.append(0, np.cumsum(np.linalg.norm(np.diff(self.C, axis=0), axis=1))); find = lambda q: d[((self.C - q) ** 2).sum(1).argmin()]; at = [0, *(find(q) for q in axis[1:-1]), d[-1]]
        self.a, self.b, push = (Flow([(x, (k[j],)) for x, k in zip(at, keys)]) for j in (1, 2, 3)); self.a, self.b, push = (np.array([f(q)[0] for q in d]) for f in (self.a, self.b, push)); T = np.gradient(self.C, axis=0); T = soften(T / np.linalg.norm(T, axis=1)[:, None], bend / h); self.T = T = T / np.linalg.norm(T, axis=1)[:, None]
        k = step(d, .45 * d[-1], .85 * d[-1])[:, None]; A = unit(out[0]) * (1 - k) + unit(out[1]) * k; A = A - T * (A * T).sum(1)[:, None]; self.A = A / np.linalg.norm(A, axis=1)[:, None]; self.B = np.cross(T, self.A); self.C = self.C + self.A * push[:, None]
        past = np.stack([step(d, find(q) - h, find(q) + h) for q, h in joints], 1) if joints else np.zeros((n + 1, 0)); one = np.ones((n + 1, 1)); past = np.hstack([one, past, 0 * one]); self.W = np.zeros((n + 1, len(NAMES))); self.W[:, [NTH[b] for b in bones]] = past[:, :-1] - past[:, 1:]

    def near(self, p):
        i = np.concatenate([((q[:, None] - self.C[None]) ** 2).sum(2).argmin(1) for q in np.array_split(p, len(p) // 8000 + 1)]); q = p - self.C[i]; x, y, z = ((q * M[i]).sum(1) for M in (self.A, self.B, self.T)); r, e = np.hypot(x, y), np.hypot(x / self.a[i], y / self.b[i]); flat = np.where(e > .05, r * (1 - 1 / np.maximum(e, .05)), r - np.minimum(self.a[i], self.b[i])); return flat + np.maximum(abs(z) - .02, 0), i

    def shares(self, i, p=None): return self.W[i]

    def rows(self, sides, gap, square=2.0):
        """points round the axis, row by row. square: 2 round, more like a box, one number or one for every place on the axis"""
        i = np.unique(np.round(np.interp(np.linspace(0, self.d[-1], max(3, round(self.d[-1] / gap)) + 1), self.d, np.arange(len(self.d)))).astype(int)); t = np.arange(sides) * math.tau / sides; c, s = np.cos(t), np.sin(t); square = np.broadcast_to(square, self.d.shape)[i][:, None]; r = (abs(c) ** square + abs(s) ** square) ** (-1 / square); return self.C[i][:, None] + self.A[i][:, None] * (self.a[i][:, None] * c * r)[..., None] + self.B[i][:, None] * (self.b[i][:, None] * s * r)[..., None], i


def weld(p, mine, other, blend, soft, deep, over=0.0):
    """draws points of one skin onto the smooth surface it forms with another one, `over` it, and gives them the bones of both there; deep inside the other they stay as they are and are never seen"""
    def field(q): a, b = mine.near(q)[0], other.near(q)[0]; h = np.maximum(blend - abs(a - b), 0) / blend; return np.minimum(a, b) - h * h * blend / 4
    k = 1 - step(-other.near(p)[0], *deep); q = p.copy(); w = k > 0; high = (over * step(other.near(p)[0], blend, 0))[w]
    for _ in range(5): f = field(q[w]) - high; g = np.stack([field(q[w] + e) - high - f for e in np.eye(3) * .003], 1) / .003; q[w] -= np.clip(f, -.03, .03)[:, None] * g / np.maximum((g * g).sum(1), .2)[:, None]
    q = p + (q - p) * k[:, None]; (a, i), (b, j) = mine.near(q), other.near(q); m = step(b - a, -soft, soft)[:, None]; return q, mine.shares(i, q) * m + other.shares(j, q) * (1 - m)


def lay(s, P, W, close=(True, True)):
    """rows of points become a tube of the shape s, both ends closed"""
    n, m = P.shape[:2]; ids = [[s.point(p, HIDE, {NAMES[i]: float(w[i]) for i in np.nonzero(w > .004)[0]}) for p, w in zip(ps, ws)] for ps, ws in zip(P, W.reshape(n, m, -1))]; ends = [[s.point(ps.mean(0), HIDE, {NAMES[i]: float(w[i]) for i in np.nonzero(w > .004)[0]})] for ps, w in ((P[0], W.reshape(n, m, -1)[0].mean(0)), (P[-1], W.reshape(n, m, -1)[-1].mean(0)))]
    s.skin([*ends[:1], *ids, *ends[1:]])


# ---- the shapes ----

HIDE = ink("#14171a")  # colour under the coat
COAT, ARM, FIN, CLAW = .02, .06, .10, .14  # marks that tell the painter what it has before it: trunk, limbs, spines and fins, claws
BROAD = lambda s: np.interp(s, (.2, .32, .55, 1.0, 1.5, 3.0, 3.7, 5.0, 6.1), (20, 40, 57, 64, 62, 58, 48, 42, 36))  # degrees the belly plates reach up on either side


def plates():
    """rows round the trunk: every belly plate begins under the edge of the one before it, rises and ends in an edge of its own. (place of the row on the back, on the belly, height of the plate there)"""
    rows, s = [(.02, .02, 0), (.06, .06, 0), (.11, .11, 0), (.16, .16, 0)], .205
    while s < END - .30:
        L = float(np.interp(s, (.2, .45, 1.0, 2.9, 3.6, 5.0, 6.2), (.085, .105, .128, .124, .098, .072, .050))); h = float(np.interp(s, (.2, .5, 1.2, 3.2, 4.5, 6), (.010, .016, .017, .013, .008, .004))); k = 3 if s < 3.4 else 2
        rows += [(s + L * i / k, s + L * i / (k - 1) if i else s, h * i / (k - 1) if i else -.003) for i in range(k)]; s += L
    return rows + [(s + (END - s) * u,) * 2 + (0,) for u in (0, .3, .6, .85, .97)]


TOES = {"f": [(-.088, -30, .125, .034), (-.032, -9, .165, .038), (.032, 9, .165, .038), (.088, 31, .130, .034), (-.070, -118, .100, .029)], "h": [(-.080, -26, .125, .032), (-.030, -8, .160, .036), (.030, 9, .160, .036), (.080, 28, .125, .032)]}  # how far out it stands, where it points (0 ahead, 90 outwards), length, thickness; the last one of a fore paw is its thumb


def toe(k, j):
    """a toe, arched over its knuckle"""
    (_, _, ankle, ball, tip), (o, a, long, r) = JOINTS[k], TOES[k[0]][j]; thumb = j == 4; ahead = unit((tip - ball) * (1, 1, 0)); out = np.cross(UP, ahead) * (1 if k[1] == "l" else -1); f = math.cos(math.radians(a)) * ahead + math.sin(math.radians(a)) * out; root = ball + out * o - ahead * (.075 if thumb else .030 + .10 * abs(o)) + UP * (.012 if thumb else -.004); up = lambda u, z: root + f * long * u + UP * (z - root[2])
    T = Tube([(root - f * .012, r * .34, r * .34, 0), (root + f * .018, r * .86, r * .86, 0), (up(.42, root[2] + .022), r * 1.04, r, 0), (up(.78, .046), r * .92, r * .95, 0), (up(1.0, .034), r * .78, r * .84, 0), (up(1.12, .028), r * .50, r * .56, 0)], (UP, UP), LEGS[k][2:3] if thumb else LEGS[k][3:4], [], 24); T.ahead = f; return T


HOCK = {"f": (.050, .045), "h": (.065, .100)}  # how round the axis goes through wrist and ankle, and over what length the sections turn


def leg_tubes():
    """a leg and its paw are one skin from inside the trunk to the balls of the toes, so that nothing parts at wrist and ankle"""
    out = {}
    for k, J in JOINTS.items():
        hip, knee, ankle, ball, tip = J; fore = k[0] == "f"; pole = knee - (hip + ankle) / 2; ahead = unit((tip - ball) * (1, 1, 0)); at = lambda u: hip + (knee - hip) * u if u <= 1 else knee + (ankle - knee) * (u - 1); mid = ankle * .45 + ball * .55
        form = [(-.35, .105, .125, 0), (0, .134, .146, 0), (.35, .124, .128, .006), (.70, .102, .102, .006), (.95, .098, .092, .020), (1.12, .100, .096, .020), (1.32, .098, .096, .006), (1.62, .080, .078, 0), (1.86, .062, .070, 0)] if fore else [(-.25, .150, .170, 0), (0, .178, .200, 0), (.35, .162, .178, .006), (.70, .124, .130, .008), (.95, .106, .100, .022), (1.12, .100, .098, .018), (1.32, .092, .098, .004), (1.62, .070, .074, 0), (1.80, .060, .060, 0)]
        paw = [(ankle, .054, .068, 0), (mid, .050, .096, 0), (ball, .050, .124, 0), (ball + ahead * .035 - UP * .006, .044, .120, 0), (ball + ahead * .065 - UP * .014, .030, .098, 0)] if fore else [(ankle * (1, 1, 0) - ahead * .036 + UP * .064, .052, .058, 0), (mid - UP * .018, .054, .090, 0), (ball, .050, .116, 0), (ball + ahead * .035 - UP * .006, .044, .112, 0), (ball + ahead * .065 - UP * .014, .030, .092, 0)]
        out[k] = Tube([(at(u), a, b, c) for u, a, b, c in form] + paw, (pole, ahead + .5 * UP), LEGS[k], [(knee, .125 if fore else .10), (ankle, .045), (ball, .045)], 110, *HOCK[k[0]]); out[k + "t"] = [toe(k, j) for j in range(len(TOES[k[0]]))]
    return out


TRUNK, TUBES = Trunk(), leg_tubes()


def body(sides=36):
    """the trunk with its belly plates, drawn out into shoulders and haunches"""
    s = Shape(COAT); phi = np.linspace(-180, 180, sides, endpoint=False); low = 180 - abs(phi); rows = []
    for back, belly, lift in plates():
        w = 1 - step(low, BROAD(belly) - 9, BROAD(belly) + 5); tip = .030 * step(back, .15, .4) * (1 - step(low, 0, 46)) * (1 - step(back, 4, 6)); at = np.minimum(back + (belly - back) * w + tip, END - 1e-3); r = hull(at, phi) + lift * w - .014 * (1 - step(at, .10, .21)); O, _, C, L = at_line(at); a = np.radians(phi); rows.append(O + (C * np.cos(a)[:, None] + L * np.sin(a)[:, None]) * r[:, None])
    P = np.array(rows); p = P.reshape(-1, 3).copy(); W = TRUNK.shares(TRUNK.near(p)[1], p)
    for k in LEGS: near = TUBES[k].near(p)[0] < .24; p[near], W[near] = weld(p[near], TRUNK, TUBES[k], .12, .11, (.06, .11))
    lay(s, p.reshape(P.shape), W); return s


def limbs():
    """legs, soles and toes"""
    s = Shape(ARM)
    for k in LEGS:
        L = TUBES[k]; P, i = L.rows(20, .028, 2 + .5 * L.W[:, NTH[LEGS[k][2]]:NTH[LEGS[k][3]] + 1].sum(1)); p = P.reshape(-1, 3).copy(); W = L.shares(np.repeat(i, P.shape[1]))
        for O, *how in ((TRUNK, .12, .11, (.02, .10), .002), *((t, .030, .02, (.012, .030)) for t in TUBES[k + "t"])): near = O.near(p)[0] < 2 * how[0]; p[near], W[near] = weld(p[near], L, O, *how)
        lay(s, p.reshape(P.shape), W)
        for T in TUBES[k + "t"]: P, i = T.rows(9, .026); p = P.reshape(-1, 3).copy(); lay(s, *(lambda q, w: (q.reshape(P.shape), w))(*weld(p, T, L, .030, .02, (.012, .030), .0015)))
    return s


def claws():
    s = Shape(CLAW)
    for k in LEGS:
        for T in TUBES[k + "t"]:
            f, end, r = T.ahead, T.C[-1], T.b.max(); share = {NAMES[i]: float(T.W[-1, i]) for i in np.nonzero(T.W[-1])[0]}; s.tube(curve([end - f * .040 + UP * .006, end + f * .006 + UP * .016, end + f * .050 + UP * .006, end + f * .086 + UP * (.004 - end[2])], 6), lambda t: r * .62 * (1 - t) ** .62 + .0012, lambda t, q: np.array([t, 0, 0, 0]), lambda t: share, sides=7, flat=.82, up=UP, close=True)
    return s


def spines():
    """a comb of horn blades from the nape to the tail, each bent back, no two alike"""
    s = Shape(FIN); at, i = .50, 0
    while at < 5.55:
        h = float(np.interp(at, (.4, .9, 1.4, 1.9, 2.5, 3.1, 3.8, 4.8, 5.6), (.055, .085, .150, .195, .180, .150, .105, .070, .040))) * (1, .66, .88, .58, .94, .74)[i % 6] * (1 + .10 * math.sin(i * 2.7)); lean = 9 * math.sin(i * 4.1); O, T, C, L = (q[0] for q in at_line(np.array([at]))); out = unit(C * math.cos(math.radians(lean)) + L * math.sin(math.radians(lean))); r = float(hull(np.array([at]), np.array([lean]))[0]); w = h * .30 + .012
        path = curve([O + out * (r - .035) - T * .02, O + out * (r + h * .36) + T * h * .12, O + out * (r + h * .74) + T * h * .40, O + out * (r + h) + T * h * .92], 6); share = {n: float(v) for n, v in zip(NAMES, TRUNK.shares(np.array([at]))[0]) if v > .004}
        s.tube(path, lambda t: w * (1 - t) ** .80 + .0015, lambda t, q: np.array([t, .5 + .5 * math.cos(q), 0, 0]), lambda t: share, sides=8, flat=.30, up=T, close=True); at += .052 + h * .62; i += 1
    return s


def mane():
    """three rows of long pointed scales over the nape, where the generated head goes over into the neck"""
    s = Shape(FIN); luck = np.random.default_rng(7)
    for row, (at, n, span, long, wide) in enumerate(((.02, 9, 100, .34, .062), (.12, 10, 112, .31, .058), (.235, 9, 100, .27, .050))):
        for j in range(n):
            phi = -span + 2 * span * (j + .45 * (row % 2) + .1) / (n - .4) + luck.uniform(-4, 4); u = luck.uniform(.78, 1.18); L = long * u * (1 - .25 * abs(phi) / 110); lift = luck.uniform(.05, .115) * u; curl = luck.uniform(-8, 8) + phi * .06; q = np.array([0, .22, .5, .78, 1]); S = at + L * q; P = phi + curl * q ** 1.5; r = hull(S, P) + np.array([-.024, .016, .48 * lift, .80 * lift, lift]); O, T, C, D = at_line(S); a = np.radians(P); path = curve(O + (C * np.cos(a)[:, None] + D * np.sin(a)[:, None]) * r[:, None], 7); out = C[0] * math.cos(a[0]) + D[0] * math.sin(a[0])
            W = TRUNK.shares(at + L * .55 * np.linspace(0, 1, 8), path); s.tube(path, lambda t: wide * u * .34 * float(np.interp(t, (0, .25, .6, 1), (.75, 1, .66, .05))), lambda t, q: np.array([t, .5 + .5 * math.cos(q), 1, 0]), lambda t: {n: float(v) for n, v in zip(NAMES, W[int(round(t * 7))]) if v > .004}, sides=6, flat=2.9, up=out, close=True)
    return s


RIBS = [(4.70, 74, .08), (4.92, 72, .17), (5.14, 68, .27), (5.36, 62, .37), (5.58, 54, .45), (5.80, 43, .51), (6.00, 29, .55), (6.16, 13, .50), (6.24, -3, .40), (6.16, -20, .46), (6.00, -36, .44), (5.80, -50, .36), (5.60, -60, .26), (5.40, -66, .15)]  # place on the tail, degrees up from it, length


def tail_fin():
    """rays with a torn skin between them, thin as they are closed all round"""
    s = Shape(FIN); luck = np.random.default_rng(3); rays, n = [], 7
    for at, a, long in RIBS:
        O, T, C, L = (q[0] for q in at_line(np.array([min(at, END - .02)]))); u = np.linspace(0, 1, n)[:, None]; b = np.radians(a * (1 - .45 * u)); P = O + np.cumsum(np.vstack([np.zeros(3), (T * np.cos(b[1:]) + C * np.sin(b[1:])) * long / (n - 1)]), 0); w = {m: float(v) for m, v in zip(NAMES, TRUNK.shares(np.array([min(at + .04, END)]))[0]) if v > .004}; rays.append((P, w, L)); s.tube(P, lambda t: .0125 * (1 - t) ** .7 + .0016, lambda t, q: np.array([t, .3, 2, 0]), lambda t: w, sides=5, up=C)
    for (P, wp, L), (Q, wq, _) in zip(rays, rays[1:]):
        deep = luck.uniform(.62, .86); tear = luck.uniform(.3, .7); torn = luck.random() < .45; cols = 5; sheets = []
        for side in (1, -1):
            rows = []
            for i in range(5):
                row = []
                for j in range(cols):
                    u = j / (cols - 1); edge = 1 - (1 - deep) * (4 * u * (1 - u)) ** .7 - (.30 * math.exp(-((u - tear) / .16) ** 2) if torn else 0); v = edge * i / 4 * .97; x = v * (n - 1); a, b = (R[min(int(x), n - 2)] * (1 - x + min(int(x), n - 2)) + R[min(int(x), n - 2) + 1] * (x - min(int(x), n - 2)) for R in (P, Q)); w = {m: wp.get(m, 0) * (1 - u) + wq.get(m, 0) * u for m in {*wp, *wq}}; row.append(s.point(a * (1 - u) + b * u + L * side * .0028 * (1 - .8 * v), np.array([v, .9, 3, 0]), w))
                rows.append(row)
            sheets.append(rows)
            for i, j in np.ndindex(4, cols - 1):  # both sheets fold along the same diagonals, so neither shows through the other
                a, b, c, d = rows[i][j], rows[i][j + 1], rows[i + 1][j + 1], rows[i + 1][j]; s.f += [[a, b, c], [a, c, d]] if side > 0 else [[a, c, b], [a, d, c]]
        F, B = sheets; rim = lambda q: [r[0] for r in q] + q[-1][1:] + [r[-1] for r in q[::-1][1:]]; f, b = rim(F), rim(B); s.f += [[f[i], f[i + 1], b[i + 1], b[i]] for i in range(len(f) - 1)]
    return s


# ---- what hangs on the head ----

IRON, RUST, BRASS = ink("#2b2723"), ink("#5b4128"), ink("#8a6a38")


def lantern():
    """chain, cap, glass with six bars, and foot. The light in the glass is a skin of its own over dark glass: drawn in it goes out"""
    s = Shape(); top = HOOK - CHAIN * UP; soot, pane = ink("#17110c"), ink("#2c2014")
    for i in range(5):  # links, each turned against the last; the fifth is the eye on the cap
        c = HOOK - UP * (.004 + .030 * i); e = SIDE if i % 2 else FORE; ring = [c + e * .013 * math.cos(a) + UP * .021 * math.sin(a) for a in np.linspace(0, math.tau, 9)]; s.tube(ring, lambda t: .0055, lambda t, a: IRON, lambda t, i=i: {"chain": 1.0} if i < 3 else {"lamp": 1.0}, sides=5, up=np.cross(e, UP), tip=False)
    lit = lambda r, z: (r, z, ramp((z + .25) / .14, (0, ink("#ffd872", 1)), (.35, ink("#fff0b0", 1)), (.7, ink("#ffb43c", 1)), (1, ink("#ee7a18", 1)))); glass = [(.054, -.254), (.063, -.236), (.068, -.205), (.069, -.170), (.066, -.135), (.058, -.110)]
    s.lathe([(0, -.318, BRASS), (.013, -.308, BRASS), (.014, -.298, BRASS), (.009, -.290, IRON), (.044, -.286, IRON), (.066, -.278, RUST), (.073, -.266, BRASS), (.073, -.256, BRASS), (.050, -.250, RUST)], 12, {"lamp": 1.0}, at=top)
    s.lathe([(r - .007, z, mix(soot, pane, k)) for (r, z), k in zip(glass, (0, .6, 1, .9, .5, 0))], 12, {"lamp": 1.0}, at=top); s.lathe([(0, -.252, lit(0, -.25)[2]), *(lit(r, z) for r, z in glass), (0, -.108, lit(0, -.11)[2])], 12, {"flame": 1.0}, at=top)
    s.lathe([(.050, -.113, RUST), (.086, -.112, ink("#4a2c16")), (.093, -.104, BRASS), (.088, -.097, BRASS), (.062, -.082, RUST), (.040, -.060, IRON), (.030, -.048, BRASS), (.012, -.044, IRON), (.017, -.034, BRASS), (.014, -.025, BRASS), (0, -.020, IRON)], 12, {"lamp": 1.0}, at=top)
    for r, z in ((.070, -.236), (.0755, -.172), (.0725, -.118)): s.lathe([(r - .012, z - .006, IRON), (r, z - .004, RUST), (r, z + .004, BRASS), (r - .012, z + .006, IRON)], 12, {"lamp": 1.0}, at=top)
    for j in range(6):
        a = math.tau * (j + .5) / 6; o = np.array([math.cos(a), math.sin(a), 0]); s.tube([top + o * r + UP * z for r, z in ((.056, -.254), (.064, -.236), (.069, -.205), (.070, -.170), (.067, -.135), (.060, -.110))], lambda t: .0065, lambda t, q: mix(IRON, RUST, .4 + .4 * math.sin(9 * t + j)), lambda t: {"lamp": 1.0}, sides=4, up=o, tip=False)
    return s


def whiskers():
    s = Shape(); dark, pale = ink("#1c2a2c"), ink("#4d7f7b")
    for k, p in WHISKERS.items(): n, big = HAIRS[k[0]], .0165 if k[0] == "w" else .0125; s.tube(curve(p, 28 if k[0] == "w" else 15), lambda t, big=big: big * (1 - t) ** .75 + .0022, lambda t, a: mix(dark, pale, step(t, .35, 1) * .75), share(k, n), sides=6, tip=True)
    return s


def orbit(n):
    """axes of an eye: across, up and along its gaze, each as long as the eye is wide that way"""
    k = 1 if n == "eye_l" else -1; g = unit(.72 * k * SIDE + .66 * FORE + .12 * UP); r = unit(np.cross(UP, g)); return np.stack([r * .036, unit(np.cross(g, r)) * .027, g * .022], 1)


def eyes():
    s = Shape()
    for n, c in EYES.items(): s.lathe([(math.sin(a), -math.cos(a), ink("#ff9a1e", 1)) for a in np.linspace(0, math.pi, 11)], 14, {n: 1.0}, frame=orbit(n), at=c)
    return s


SHAPES = body(), limbs(), claws(), spines(), mane(), tail_fin(), lantern(), whiskers(), eyes()


# ---- the generated head ----

def beside(p, line, r):
    """points within r of a line of points"""
    d = np.full(len(p), 9.0)
    for a, b in zip(np.asarray(line, float)[:-1], np.asarray(line, float)[1:]): ab = b - a; s = np.clip((p - a) @ ab / (ab @ ab), 0, 1); d = np.minimum(d, np.linalg.norm(p - a - s[:, None] * ab, axis=1))
    return d < r


STRAWS = [[(-.47, -1.02, 1.565), (-.7, -1.0, 1.595), (-.85, -.97, 1.60), (-1.0, -.96, 1.585), (-1.12, -1.0, 1.555), (-1.18, -1.05, 1.53)], [(-.44, -.995, 1.49), (-.7, -.975, 1.49), (-.85, -.985, 1.48), (-1.04, -.985, 1.425)],
          [(.13, -.995, 1.565), (.3, -.94, 1.57), (.55, -.88, 1.57), (.8, -.855, 1.515)], [(.13, -.895, 1.485), (.3, -.82, 1.46), (.45, -.81, 1.415)]]


def standoff(c):
    """how far the hair of the mane beside the throat hangs free there"""
    s, phi, r = on_line(c); return step(r - hull(np.maximum(s, 0), phi), .05, .13) * step(-c[:, 2], -1.46, -1.20) * step(facing(c)[:, 1], -.68, -.54)


def neckless(c):
    """what is kept of the generated creature: skull, jaw, antlers and mane"""
    s, phi, r = on_line(c); return (c[:, 2] > 1.0) & (c[:, 1] < -.35) & ~((s > .27) & (r < hull(s, phi) + .035))


def DROP(c, n):
    """all but the head, and of that the stiff whiskers, the small lantern and the inside of the shell"""
    x, y, z = c.T; q = facing(c); lantern = (np.hypot(x + .32, y + 1.295) < .085) & (z > 1.115) & (z < 1.46) | (q[:, 0] < -.162) & (abs(q[:, 1] - .025) < .095) & (z > 1.36) & (z < 1.585); maw = (abs(q[:, 0] - .03) < .13) & (abs(q[:, 1] - .08) < .22) & (z > 1.46) & (z < 1.64)
    return ~neckless(c) | lantern | np.any([beside(c, s, .03) for s in STRAWS], 0) | unseen(len(c), maw, np.where(standoff(c) > .02, .03, 9))


def collar(p):
    """the stump of the generated neck lies down on the new one and ends under its skin"""
    s, phi, r = on_line(p); O, T, C, L = at_line(np.clip(s, 0, END)); h = hull(np.maximum(s, 0), phi); k = step(s, .09, .18) * (1 - step(r - h, .025, .055)); to = r + (h + .004 - .014 * step(s, .17, .27) - r) * k; a = np.radians(phi); return p + (C * np.cos(a)[:, None] + L * np.sin(a)[:, None]) * (to - r)[:, None]


def maw(X, E, L):
    """how far every point goes to the lower jaw: measured along the skin, so a fang that hangs low still belongs to the skull"""
    s, f, z = facing(X).T; k = (f > -.22) & (f < .4) & (z > 1.37) & (z < 1.72) & (abs(s - .03) < .25); i = np.cumsum(k) - 1; e = k[E].all(1); up, low = (along(int(k.sum()), i[E[e]], L[e], g[k]) for g in (z > 1.60, (z < 1.495) & (f > -.10))); out = np.zeros(len(X)); out[k] = up / np.maximum(up + low, 1e-6); return out


def ADD(bm, paint):
    mend(bm, paint, .9, lambda c: c[:, 2] > 1.2)
    for v, q in zip(bm.verts, collar(np.array([v.co for v in bm.verts]))): v.co = q
    X, E, L = graph(bm); q = facing(X); sever(bm, paint, np.where((q[:, 1] > -.02) & (abs(q[:, 0] - .03) < .17) & (q[:, 2] > 1.37) & (q[:, 2] < 1.72), .5 - maw(X, E, L), np.nan), lambda p: np.tile(UP, (len(p), 1)), most=.16); adder(*SHAPES)(bm, paint)


def skull(co, W, B, faces, place):
    """the generated skin: the stump of the neck and the mane that lies on it go with the neck as its new skin does, the lower jaw has its own bone, all else is the head. The long hair beside the throat leaves the skin it grows from for a bone of its own"""
    X = np.zeros((place.max() + 1, 3)); X[place] = co; E = np.unique(np.sort(np.concatenate([faces[:, [0, 1]], faces[:, [1, 2]], faces[:, [2, 0]]]), 1), axis=0); L = np.linalg.norm(X[E[:, 0]] - X[E[:, 1]], axis=1); s, phi, r = on_line(X); out = r - hull(np.maximum(s, 0), phi)
    S = TRUNK.shares(s, X); far = along(len(X), E, L, out < .035); ease = step(far, 0, .38); loose = .6 * np.minimum(step(out, .03, .12), ease); S *= (1 - loose)[:, None]; S[:, NTH["head"]] += loose; side, f, z = facing(X).T; jaw = step(maw(X, E, L), .3, .7) * step(f, -.16, .04) * step(z, 1.30, 1.45) * ease
    for n, (a, b) in LOCKS.items():
        t = np.clip((X - a) @ (b - a) / ((b - a) @ (b - a)), 0, 1); mine = (1 - step(np.linalg.norm(X - a - t[:, None] * (b - a), axis=1), .11, .17)) * (1 - jaw)
        for to, k in ((TRUNK.shares(on_line(a[None])[0]), mine * step(far, 0, .05)), (np.eye(len(NAMES))[[NTH[n]]], mine * step(far, .02, .12))): S += (to - S) * k[:, None]
    B.append("jaw"); S *= (1 - jaw)[:, None]; S[:, NTH["jaw"]] = jaw; return S[place][:, [NTH[b] for b in B]]


WEIGHTS = sharer(*SHAPES, body=skull)


# ---- paint: colours as they are seen, 0 to 1 ----

def unbent(p):
    """places on the trunk as they are with the neck stretched out straight: its nape stands folded and opens in a bite, so its drawing and its share of the texture are made for that"""
    s, phi, r = on_line(p); k = s < _n; a = np.radians(phi[k]); O, X, C, L = (M[int(np.searchsorted(FAR, _n))] for M in (LINE, WAY, CROWN, LEFT)); out = np.array(p, float); out[k] = O + (s[k] - _n)[:, None] * X + r[k][:, None] * (np.cos(a)[:, None] * C + np.sin(a)[:, None] * L); return out


def asked(c):
    """how much of the texture a place gets: the face more, and so do nape, throat and breast, which stretch; the belly on the ground less"""
    s, phi, r = on_line(c); skin = r < hull(np.maximum(s, 0), phi) + .04; low = 180 - abs(phi); out = np.where((c[:, 2] > 1.4) & (c[:, 1] < -1.0), 1.7, 1.0)
    out[skin & (s > .10) & (s < 1.32) & (low > 100)] = 1.3; out[skin & (s > .10) & (s < 1.62) & (low < 70)] = 1.4; out[skin & (s > 1.62) & (c[:, 2] < .12)] = .55; return out


def UNWRAP(body):
    """lays out the skin with the neck unbent"""
    me = body.data; n = len(me.vertices); X, C, own, at = np.empty(n * 3), np.empty(len(me.polygons) * 3), np.empty(len(me.loops) * 4), np.empty(len(me.loops), int); me.vertices.foreach_get("co", X); me.polygons.foreach_get("center", C); me.color_attributes["paint"].data.foreach_get("color", own); me.loops.foreach_get("vertex_index", at)
    much, open_, trunk = asked(C.reshape(-1, 3)), X.reshape(-1, 3).copy(), np.unique(at[abs(own[3::4] - COAT) < .015]); open_[trunk] = unbent(open_[trunk]); me.vertices.foreach_set("co", open_.ravel()); unwrap(lambda c: much)(body); me.vertices.foreach_set("co", X); me.update()


COLS = 24; _high = .74 * math.tau * (_G[:, 0] + (_G[:, 1] + _G[:, 2]) / 2) / 2 / COLS; ROWS = np.append(0, np.cumsum(np.diff(FAR) / ((_high[1:] + _high[:-1]) / 2)))  # scales round the body, and rows of them along it
PLATES = np.array([b for _, b, h in plates() if h < 0] + [END])
SLATE, PALE, TEAL, GLEAM, DEEP = np.array([.070, .080, .092]), np.array([.185, .210, .222]), np.array([.235, .455, .435]), np.array([.60, .83, .77]), np.array([.035, .085, .090])


def coats(T, p, mark):
    """for every texel of a hide: its place in a coat of scales (row, column), how far it stands out of the skin, and on the trunk how far it is along and how many degrees up from the middle of the belly"""
    v, a, out = np.zeros(len(p)), np.zeros(len(p)), np.zeros(len(p)); s, low = np.full(len(p), 9.0), np.full(len(p), 180.0); k = mark < (COAT + ARM) / 2; s[k], phi, r = on_line(p[k]); low[k] = 180 - abs(phi); v[k], a[k], out[k] = np.interp(s[k], FAR, ROWS), phi / 360 * COLS, r - hull(np.maximum(s[k], 0), phi)
    for n in JOINTS:
        of = np.nonzero(~k & ((p[:, 0] > MIDST) == (n[1] == "l")) & ((p[:, 1] < .2) == (n[0] == "f")))[0]; best = np.full(len(of), 9.0)
        for m, t in enumerate([TUBES[n], *TUBES[n + "t"]]):
            d, i = t.near(p[of]); q = p[of] - t.C[i]; better = abs(d) < best; best[better] = abs(d[better]); thick = (t.a + t.b) / 2; cols, high = (13, .74 * math.tau * thick / 13) if m < 1 else (4, np.full(len(thick), .023)); rows = np.append(0, np.cumsum(np.diff(t.d) / ((high[1:] + high[:-1]) / 2))); w = of[better]
            v[w] = (rows[i] + (q * t.T[i]).sum(1) / high[i])[better] + 100 * (m + 1); a[w] = (np.arctan2((q * t.B[i]).sum(1), (q * t.A[i]).sum(1)) / math.tau * cols)[better]
    return v, a, out, s, low


def hide_tone(p, n, c, bend):
    """the black hide came out without any drawing in it: gives it a worn slate tone, light on ridges, dark in folds; and one tone of old bone to the antlers"""
    ridge, fold = step(bend, 7, 45), step(-bend, 4, 36); wide, fine = noise(p * 5.5, 21), noise(p * (70, 26, 70), 22); bone = step(p[:, 2], 1.755, 1.80); grain = noise(p * (55, 55, 12), 23); c = mix(c, mix(np.array([.24, .20, .16]), np.array([.62, .55, .44]), np.clip(step(p[:, 2], 1.72, 2.12) * .75 + .25 + .22 * grain + .25 * wide, 0, 1)[:, None]), .72 * bone[:, None])
    dark = (1 - step(c.mean(1), .06, .30)) * (1 - bone); c = c + mix(SLATE, PALE, np.clip(.45 + .55 * wide + .30 * fine, 0, 1)[:, None]) * (.80 + .20 * n[:, 2:]) * dark[:, None]; c = c * (1 - .65 * fold)[:, None]; return c + (np.array([.46, .50, .51]) - c) * (ridge * np.clip(.42 + .30 * wide + .20 * fine, 0, .8) * np.maximum(dark, .5 * bone))[:, None]


def scales(p, c, v, a, k, teal):
    """a coat of lapped scales: a worn light rim, the shadow of the scale above, some of them teal"""
    row = np.floor(v)

    def edge(k): x = a - .5 * (k % 2); j = np.round(x); return k + 1 + .66 * np.sqrt(np.maximum(1 - (2 * (x - j)) ** 2 * .96, 0)), j
    e0, j0 = edge(row - 1); e1, j1 = edge(row); on_top = v < e0; tip = np.where(on_top, e0 - v, e1 - v); under = np.where(on_top, 9.0, v - e0); j, n = np.where(on_top, j0, j1), np.where(on_top, row - 1, row); luck = np.modf(np.abs(np.sin(j * 127.1 + n * 311.7) * 43758.5))[0]
    rim, crease = np.exp(-(tip / .15) ** 2), np.exp(-(under / .24) ** 2); wear = .72 + .28 * noise(p * 5.0, 3); base = c * (.78 + .5 * luck * wear)[:, None]; some = np.maximum((luck > .82) * .5, np.clip(1.5 * teal - .5 * luck, 0, 1) * .8) * wear
    base = mix(base, base * .3 + np.array([.12, .27, .28]), some[:, None]); base = base * (1 - .62 * crease)[:, None]; base = base + (np.array([.42, .52, .56]) - base) * (rim * .80 * wear)[:, None]; return mix(c, base, k[:, None])


def belly(p, s, low):
    """broad plates of worn teal horn, each in the shadow of the one before it, and how far they cover a place"""
    at = s - .030 * step(s, .15, .4) * (1 - step(low, 0, 46)) * (1 - step(s, 4, 6)); wide = BROAD(at); k = np.clip(np.searchsorted(PLATES, at, side="right") - 1, 0, len(PLATES) - 2); u = (at - PLATES[k]) / (PLATES[k + 1] - PLATES[k]); x = low / wide; luck = np.modf(abs(np.sin(k * 91.7) * 4375.5))[0]; grain, blot, vein = noise(p * (46, 46, 46), 5), noise(p * (9, 9, 9), 6), noise(p * (24, 120, 120), 8)
    c = mix(TEAL * (.50 + .10 * luck[:, None]), TEAL * (1.02 + .14 * luck[:, None]), step(u, .02, .45)[:, None]); c = c * (1 + .10 * grain + .13 * blot + .06 * vein)[:, None]; c = c + (GLEAM - c) * (np.clip(.62 * GAUSS(u - .86, .085) * (.75 + .35 * blot + .2 * grain) + .20 * GAUSS(u - .52, .17) * (1 - step(x, .15, .75)) * (.6 + .5 * blot), 0, 1))[:, None]
    c = c * (1 - .50 * step(x, .45, 1.05))[:, None]; chip = step(noise(p * (60, 60, 60), 9) + .55 * step(u, .75, .98), .72, .95); shade = np.clip(np.exp(-((1 - u) / .045) ** 2) + .85 * np.exp(-(u / .075) ** 2) + .55 * chip, 0, 1); return mix(c, DEEP, .92 * shade[:, None]), (1 - step(low, wide - 7, wide + 3)) * step(s, .20, .27) * (1 - step(s, 5.7, 6.1)), 1 - step(low - wide, 0, 30)


def fins(p, u, kind):
    """horn blades, mane, rays and the skin between them"""
    grain, wide = noise(p * (60, 60, 60), 12), noise(p * 7.0, 13); horn = mix(np.array([.085, .097, .108]), np.array([.47, .50, .47]), step(u, .25, 1.05)[:, None]); hair = mix(np.array([.095, .108, .120]), np.array([.33, .41, .42]), step(u, .20, 1.0)[:, None]); ray = mix(np.array([.12, .16, .17]), np.array([.46, .58, .56]), step(u, .2, 1)[:, None]); web = mix(np.array([.060, .090, .100]), np.array([.20, .40, .39]), step(u, .05, .80)[:, None]) * (1 - .35 * step(u, .86, 1.0))[:, None]
    c = np.select([kind[:, None] < .5, kind[:, None] < 1.5, kind[:, None] < 2.5], [horn, hair, ray], web); return c * (1 + .16 * grain + .16 * wide)[:, None]


def PAINT(skin, me):
    T = Texels(me, len(skin)); on = T.on; own, mark = T.own[on], T.own[on][:, 3]; p, n = T.at[on].astype(float), T.normal[on].astype(float); rgb, g = skin[..., :3].copy(), (1 - skin[..., 3]) / .9; c, glow = rgb[on].astype(float), g[on].astype(float); srgb = lambda c: np.where(c < .0031308, c * 12.92, 1.055 * np.maximum(c, 1e-9) ** (1 / 2.4) - .055); at = T.points.astype(float); near, round_, out = on_line(at); skin_ = (near > 0) & (abs(out - hull(np.maximum(near, 0), round_)) < .035); at[skin_] = unbent(at[skin_]); bend = T.carry(relief(at, T.triangles).astype(np.float32))
    is_ = lambda m: abs(mark - m) < .015; hide = (mark < .01) | is_(COAT) | is_(ARM); bare = hide & (mark > .01); c[bare] = srgb(HIDE[:3]); q = p[hide]; raw = mark[hide] < .01; v, a, out, s, low = coats(T, q, np.where(raw, COAT, mark[hide])); stump = np.where(raw, step(s, .09, .18) * (1 - step(out, .025, .055)), 1.0); f = facing(q)[:, 1]; h = c[hide]; h = mix(h, srgb(HIDE[:3]), (stump * raw)[:, None]); flat = q.copy(); flat[~raw] = unbent(q[~raw]); h = hide_tone(flat, n[hide], h, bend[hide])
    plate, cover, near = belly(q, s, low); cover, near = cover * stump, near * stump; old = (h[:, 1] + h[:, 2]) / 2 - h[:, 0]; k = np.where(raw, np.maximum((1 - step(old, .05, .13)) * step(-f, .10, .26) * (1 - step(out, .08, .17)), stump), 1.0); h = scales(flat, h, v, a, k, near * .75); c[hide] = mix(h, plate, cover[:, None])
    k = is_(FIN); c[k] = fins(p[k], own[k][:, 0], own[k][:, 2]); k = is_(CLAW); c[k] = mix(np.array([.17, .155, .14]), np.array([.70, .64, .52]), step(own[k][:, 0], .05, .85)[:, None]) * (.88 + .20 * noise(p[k] * (70, 26, 70), 22)[:, None]); k = mark > .5; c[k] = srgb(np.clip(own[k][:, :3], 0, 1)); glow[k] = np.clip(mark[k] - 1, 0, 1)
    for m, at in EYES.items():
        e = k & (np.linalg.norm(p - at, axis=1) < .05); x = np.linalg.solve(orbit(m), (p[e] - at).T).T; h, v, w = x.T; r = np.hypot(h, v); a = np.arctan2(v, h); fire = .5 + .5 * np.sin(a * 13 + 3 * np.sin(a * 5)); slit = abs(h) < .17 * np.sqrt(np.maximum(1 - (v / .74) ** 2, 0)); z = step(r + .10 * (fire - .5), .18, .78)[:, None]
        col = mix(np.array([1, .88, .42]), np.array([1, .52, .08]), z); col = mix(col, np.array([.62, .12, .02]), step(r, .66, .86)[:, None]); lid = step(r, .84, .93) + (w < 0); c[e] = mix(col, np.array([.05, .02, .02]), np.clip(lid + slit, 0, 1)[:, None]); glow[e] = 1 - np.clip(lid + slit, 0, 1)
    rgb[on], g[on] = np.clip(c, 0, 1), np.clip(glow, 0, 1); rgb, g = T.bleed(rgb, g); return np.dstack([rgb, 1 - .9 * g]).astype(np.float32)


# ---- the puppet: one dictionary of numbers is one pose ----
# move   metres the body leaves its place; hips spine1 spine2 chest: degrees (nod, tip, turn left) against the bone before
# rise   how steeply the neck points at five places from its root to its end, 0 ahead, 90 up; veer: how far to its left; both against the world, so the head stays where it is put
# head   (nod, tip, turn left) against the world; coil: about how many degrees the neck twists on its way to it; jaw: degrees open; eyes: 1 open; lamp: 1 lit
# fl fr hl hr   (x, y, z) of the ball of a foot against its place, degrees the sole is tipped (heel up), turned left, and the toes are bent down
# bl br  how far a shoulder blade has slid back, and up
# limp   how slack a leg is (fl fr hl hr): elbow or knee falls outwards, the paw onto its edge
# tail   heading of each tail bone, 0 straight behind, 90 to its left; high: metres of each joint above where it lies

HOME = np.array([-MIDST, .55, .016]); R = Rig(BONES)
PLACE = {"fl": (.60, -.95, 8), "fr": (-.62, -.86, -12), "hl": (.70, .86, 25), "hr": (-.68, .90, -35)}  # where the balls of the feet stand from the plane of symmetry, and where they point
deep = lambda s: np.interp(s, FAR, _G[:, 2]) + np.interp(s, (0, .5, 1.2, 3.2, 4.5, 6), (0, .016, .017, .013, .008, .002)) * .8  # from the line of the body to the edges of the belly plates
LAIN = np.array([deep(reach(q)) for q in TAIL[1:]]) + np.append(np.zeros(8), (.008, .018, .032)); CURL = V(8, 18, 48, 81, 108, 131, 154, 172, 186, 201, 204)  # the tail as it lies round the creature's left side
SOLES = {"f": (V(-.010, .034, -.054), V(.019, .061, -.034), V(-.192, -.157, -.101)), "h": (V(-.005, .056, -.109), V(.023, .052, -.109), V(.047, .050, -.093), V(-.144, -.160, -.084), V(.046, -.177, -.109))}, {"f": (V(.057, .100, -.026), V(-.125, -.030, 0), V(-.055, -.249, -.046), V(.092, -.228, -.046), V(.207, -.133, -.046), V(.262, .009, -.046)), "h": (V(.104, .039, -.029), V(-.099, .073, 0), V(-.203, -.134, -.046), V(-.103, -.216, -.046), V(.034, -.237, -.046), V(.158, -.189, -.046))}  # what touches the ground first when a left foot is tipped: heel and thumb from the ankle, claws from the ball
HORNS = np.array([(-.638, -.874, 1.776), (.065, -.657, 1.331), (.069, -.458, 2.1), (.034, -1.422, 1.613), (-.665, -.432, 1.339), (-.842, -.799, 2.065), (-.497, -.951, 1.329), (-.177, -.328, 1.37), (.02, -1.411, 1.69), (-.015, -1.423, 1.561), (.093, -1.374, 1.595), (.138, -.621, 1.988), (.012, -.466, 1.398), (-.036, -1.432, 1.609), (-.84, -.805, 1.98), (.064, -1.375, 1.692), (-.527, -.376, 1.355), (-.182, -.318, 1.389), (.064, -1.362, 1.554), (.077, -.455, 2.093), (.132, -.884, 1.496), (-.768, -.889, 1.862), (-.653, -.45, 1.333), (-.005, -1.41, 1.696), (-.25, -1.276, 1.535), (.102, -1.354, 1.592), (-.846, -.798, 2.05), (.124, -.541, 1.898), (-.059, -1.423, 1.591), (.068, -1.403, 1.614), (-.718, -.933, 1.961)]); CHOPS = np.array([(-.298, -1.192, 1.499), (-.259, -1.185, 1.449), (-.07, -1.407, 1.47), (-.034, -1.418, 1.432), (.014, -1.407, 1.41), (.038, -1.049, 1.431), (.06, -1.38, 1.427), (.08, -1.369, 1.479), (.089, -1.056, 1.529)])  # the outermost points of the skull with the firm part of its mane, and of the lower jaw
UPRIGHT = V(22, 57, 97, 119, 117); AT5, AT9 = np.array([.119, .339, .530, .711, .901]), (np.arange(9) + .5) / 9; LONG = np.array([np.linalg.norm(np.subtract(b, a)) for a, b in zip(NECK, NECK[1:])])
LYING = [deep(_n * (1 - (i + 1) / 9)) + .01 + k for i, k in enumerate((0, 0, 0, 0, .020, .056, .096, .106, 0))]  # how high the joints of the neck stay above the ground; its upper end lies on its hair
way = lambda e, y: np.array([math.sin(math.radians(y)) * math.cos(math.radians(e)), -math.cos(math.radians(y)) * math.cos(math.radians(e)), math.sin(math.radians(e))])
REST = {"move": V(0, 0, 0), "hips": V(0, 0, 0), "spine1": V(0, 0, 0), "spine2": V(0, 0, 0), "chest": V(0, 0, 0), "rise": UPRIGHT, "veer": V(0, 0, 0, 0, 0), "head": V(0, 0, 0), "coil": V(0), "jaw": V(0), "eyes": V(1), "lamp": V(1), "bl": V(0, 0), "br": V(0, 0), "limp": V(0, 0, 0, 0), "fl": V(0, 0, 0, 0, 0, 0), "fr": V(0, 0, 0, 0, 0, 0), "hl": V(0, 0, 0, 0, 0, 0), "hr": V(0, 0, 0, 0, 0, 0), "tail": CURL, "high": LAIN * 0}
_ring = np.radians(np.arange(0, 360, 15)); GIRDLE = [(n, np.array([O + (C * math.cos(a) + L * math.sin(a)) * (float(hull(np.array([s]), np.array([math.degrees(a)]))[0]) + .012) for a in _ring])) for n, s in (("neck2", _n * 7.6 / 9), ("neck1", _n * 8.4 / 9), ("chest", _n + .06), ("chest", _n + .20), ("chest", reach(SPINE[3])), ("spine2", reach(SPINE[2])), ("spine1", reach(SPINE[1])), ("hips", reach(SPINE[0]) - .1)) for O, _, C, L in [[q[0] for q in at_line(np.array([s]))]]]  # rings of the trunk and the root of the neck that must not sink into the ground


def bow(p, c):
    """the neck and the head: every bone of the neck points its own way in the world and stays above the ground; the last three share the bend with the head, all nine its twist"""
    at = where(p, "neck1")[1]; nod, tip, left = c["head"]; skull = turn(z=left) @ turn(x=nod) @ turn(y=tip) @ turn(z=-22); hinge = R.H["jaw"] - R.H["head"]; chin = .004 - min(float(((HORNS - R.H["head"]) @ skull[2]).min()), float(((hinge + (CHOPS - R.H["jaw"]) @ about(SIDE, c["jaw"][0]).T) @ skull[2]).min())); dirs = []
    for i, (e, y) in enumerate(zip(np.interp(AT9, AT5, c["rise"]), np.interp(AT9, AT5, c["veer"]))):
        d = way(e, y); k = (0, 0, 0, 0, 0, 0, .12, .30, .50)[i]; d = unit(d + (skull @ unit(R.T[NECKS[i]] - R.H[NECKS[i]]) - d) * k); r = max(LYING[i], chin if i == 8 else 0)
        if at[2] + LONG[i] * d[2] < r: z = float(np.clip((r - at[2]) / LONG[i], -1, 1)); d = np.append(unit(d[:2]) * math.sqrt(1 - z * z), z)
        dirs.append(d); at = at + d * LONG[i]
    aim(p, NECKS, dirs); q = where(p, NECKS[-1])[0].T @ skull; b = unit(R.T[NECKS[-1]] - R.H[NECKS[-1]]); spin = math.degrees(2 * math.atan2(b @ (q[2, 1] - q[1, 2], q[0, 2] - q[2, 0], q[1, 0] - q[0, 1]), 1 + np.trace(q))); spin += 360 * round((c["coil"][0] - spin) / 360); aim(p, NECKS, dirs, np.full(9, spin / 10)); p.local["head"] = where(p, NECKS[-1])[0].T @ skull




def puppet(p, c):
    for n in SPINES: p.turn(n, *c[n])
    p.move[:] = HOME + c["move"]
    for _ in range(2):
        bow(p, c); known = {}; low = max(-float((at + (ring - R.H[n]) @ G.T)[:, 2].min()) for n, ring in GIRDLE for G, at in [where(p, n, known)])
        if low > -.05: p.move[2] += .010 * math.log1p(math.exp(min(low / .010, 50)))
    bow(p, c); p.local["jaw"] = about(SIDE, c["jaw"][0]); lit = float(np.clip(c["lamp"][0], 0, 1)); p.size["flame"] = (.80 + .20 * lit, .80 + .20 * lit, .94 + .06 * lit)
    for n in LOCKS: p.size[n] = (float(np.clip((where(p, n)[1][2] - .02) / .30, .2, 1)),) * 3  # hair is squeezed where the neck lies down on it
    for n in EYES: shut = 1 - float(step(c["eyes"][0], 0, .2)); p.size[n] = (1, 1, max(.12, c["eyes"][0])); p.slid[n] = -shut * .026 * unit(.55 * SIDE * (1 if n == "eye_l" else -1) + .8 * FORE)  # shut eyes sink behind their lids
    for k in "lr": back, up = c["b" + k]; p.slid["blade_" + k] = np.array([0, back, up])
    for k, chain in LEGS.items():
        x, y, z, nod, left, curl = c[k]; X, Y, face_ = PLACE[k]; ball = R.H[chain[3]]; tip = R.T[chain[3]] - ball; across = unit(np.cross(UP, tip)); left = left + face_ - math.degrees(math.atan2(tip[0], -tip[1])); slack = c["limp"][("fl", "fr", "hl", "hr").index(k)]; roll = about(tip * (1, 1, 0), (58 if k[1] == "l" else -58) * slack); sole, toes = turn(z=left) @ roll @ about(across, nod), turn(z=left) @ roll @ about(across, curl); goal = np.array([MIDST + X + x, Y + y, ball[2] + z - .003]) + HOME * (1, 1, 0); goal[2] += max(0, .030 + .6 * z - (goal + toes @ tip)[2]); side = V(1 if k[1] == "l" else -1, 1, 1); goal[2] += max(0, -min(float((goal + sole @ (R.H[chain[2]] - ball) + np.array(SOLES[0][k[0]]) * side @ sole.T)[:, 2].min()), float((goal + np.array(SOLES[1][k[0]]) * side @ toes.T)[:, 2].min())))
        leg(p, chain, goal + sole @ (R.H[chain[2]] - ball), sole, out=2.2 * slack, pole=mix(V(.13, .31, .09), V(.30, .10, -.30), step(z, .10, .70)) * side if k[0] == "f" else V(.14, -.31, .10) * side); p.local[chain[3]] = sole.T @ toes
    G, at = where(p, "hips"); at = at + G @ (R.H["tail1"] - R.H["hips"]); dirs = []
    for i, (h, up) in enumerate(zip(np.radians(c["tail"]), c["high"])): L = TAIL_LONG[i]; e = math.asin(np.clip((LAIN[i] + up - at[2]) / L, -.85, .95)); d = np.array([math.sin(h) * math.cos(e), math.cos(h) * math.cos(e), math.sin(e)]); dirs.append(d); at = at + d * L
    aim(p, TAILS, dirs)


FIVE, ELEVEN = np.arange(5), np.arange(11)


# ---- standing ----

def ready(t, T):
    """low in front of the hind legs, neck in an S, the head hangs in the air like a cobra's and draws a lying eight"""
    b, side = swing(t, T), swing(t, T, .18 + .055 * FIVE); up = swing(t, T / 2, .12 + .05 * FIVE)
    return pose(REST, move=V(.030 * swing(t, T, .1), .012 * b, .012 + .008 * b), hips=V(-1, 1.2 * swing(t, T, .1), -2), spine1=V(-2.0 - .5 * b, 0, 2), spine2=V(-3.0 - .8 * b, .6 * swing(t, T, .12), 1.5), chest=V(-2.5 - 1.4 * b, 1.6 * swing(t, T, .15), -1.5),
        rise=V(24, 58, 94, 112, 98) + V(1.2, 2.2, 2.6, 2.2, 3.0) * up, veer=V(3, 6, 8, 7, 4) * side, head=V(11 + 2.5 * swing(t, T / 2, .42), 4.0 * swing(t, T, .50), 4 - 6.0 * swing(t, T, .42)), jaw=V(5 + 3.0 * swing(t, T, .55)),
        fl=V(.06, -.02, 0, 0, 6, 0), fr=V(-.03, .02, 0, 0, -8, 0), hl=V(.02, -.02, 0, 0, 0, 0), hr=V(0, -.03, 0, 0, 10, 0),
        tail=V(48, 68, 84, 96, 104, 106, 100, 88, 72, 54, 36) + V(1, 2, 3, 4, 6, 8, 10, 13, 16, 19, 22) * swing(t, T, .1 + .055 * ELEVEN), high=V(0, 0, 0, 0, .01, .03, .07, .13, .21, .31, .42) + V(0, 0, 0, 0, 0, .01, .015, .02, .03, .04, .05) * swing(t, T, .3 + .03 * ELEVEN))


def idle(t, T):
    """lies as it was drawn: breathes, looks round once, the tip of the tail beats"""
    b, look = swing(t, T / 2), swing(t, T, .02 + .02 * FIVE); up = swing(t, T / 2, .1 + .04 * FIVE); blink = 1 - .9 * math.exp(-((t / T - .37) * T / .07) ** 2)
    return pose(REST, move=V(0, 0, .004 + .004 * b), spine2=V(-.6 * b, 0, 0), chest=V(-1.2 * b, 0, 0), rise=UPRIGHT + V(.8, 1.4, 1.4, 1.2, 1.4) * up + V(0, 0, 0, -4, -8), veer=V(1, 4, 8, 12, 16) * look, head=V(6 + 2 * swing(t, T / 2, .3), 3 * swing(t, T, .2), 6 + 26 * swing(t, T, .13)), jaw=V(1.5 + 1.5 * swing(t, T / 2, .3)), eyes=V(blink),
        tail=CURL - V(0, 0, 0, 4, 8, 11, 13, 14, 16, 18, 18) + V(0, 0, 0, 0, 0, 1, 2, 3, 6, 9, 13) * swing(t, T / 2, .1 + .03 * ELEVEN), high=V(0, 0, 0, 0, 0, 0, .005, .015, .03, .05, .08) + V(0, 0, 0, 0, 0, 0, 0, .008, .02, .035, .05) * swing(t, T / 2, .25 + .03 * ELEVEN))


# ---- gaits ----

def tread(s, v, T, duty, high, out, tip):
    """one foot of a gait: s goes from 0 to 1 from one landing to the next; on the ground it runs back at v, in the air it hurries ahead"""
    S = v * duty * T
    if s < duty: k = step(s / duty, .70, 1.0); return V(0, -S / 2 + v * s * T, 0, 28 * k * tip, 0, 0)
    u = (s - duty) / (1 - duty); m = v * (1 - duty) * T; y = (2 * u ** 3 - 3 * u ** 2 + 1) * S / 2 + (u ** 3 - 2 * u ** 2 + u) * m - (3 * u ** 2 - 2 * u ** 3) * S / 2 + (u ** 3 - u ** 2) * m
    nod = float(Flow([(0, 28), (.22, 54), (.62, 16), (.86, 1), (1, 0)])(u)[0]) * tip; return V(out * math.sin(math.pi * u) ** 2, y, high * math.sin(math.pi * u ** .82) ** .95, nod, 0, float(Flow([(0, 0), (.25, 46), (.6, 22), (.86, -4), (1, 0)])(u)[0]) * tip)


def blade(s, duty, back, up):
    """a shoulder blade through a step: carried back while the paw stands and pressed up by the weight, thrown ahead for the next"""
    far = float(Flow([(0, -1), (duty * .5, .1), (duty, 1), ((1 + duty) / 2, .1)], 1)(s)[0]); return V(back * far, up * math.sin(math.pi * min(s / duty, 1)) ** 1.5)


def walk(t, T, v=1.3):
    """a crocodile's high walk: the diagonal feet move almost together, the trunk bends from side to side between them, the tail carries the wave on; the chest sinks into every step of a fore paw and the hips rise, neck and head come after"""
    a = t / T; w = math.tau * a; F, H = .58, .64; foot = lambda land, duty, high, out: tread((a - land) % 1, v, T, duty, high, out, 1); load = lambda late: np.cos(2 * w - 4 * math.pi * (.475 + np.asarray(late, float) / T))  # 1 when the weight has come down on a fore paw
    hip, bend = -10 * math.cos(w), 7.6 * math.cos(w - .15)
    return pose(REST, move=V(.028 * math.sin(w - .3), 0, .135 + .020 * load(0)), hips=V(.4 + 2.3 * load(0), 3.6 * math.sin(w), hip), spine1=V(-1 - .3 * load(0), -1.8 * math.sin(w), bend), spine2=V(-1.2 + .4 * load(0), -2.6 * math.sin(w + .2), bend), chest=V(-1.2 + 1.0 * load(.02), -4.2 * math.sin(w + .5), bend),
        rise=V(22, 48, 78, 92, 66) - V(4.0, 5.4, 6.0, 5.4, 4.6) * load(.155 + .02 * FIVE), veer=V(6, 3, -1, -3.5, -4) * np.cos(w - .5 - .3 * FIVE), head=V(8 - 2.8 * load(.11), 3 * math.sin(w - .9), -2 * math.cos(w - 1.4)), jaw=V(3 + 1.5 * load(.18)),
        hl=foot(0, H, .09, .06) + V(.03, -.02, 0, 0, -8, 0), fl=foot(.40, F, .065, .13) + V(.07, .02, 0, 0, 4, 0), hr=foot(.50, H, .09, -.06) + V(.02, -.04, 0, 0, 24, 0), fr=foot(.90, F, .065, -.12) + V(-.07, -.03, 0, 0, -4, 0),
        bl=blade((a - .40) % 1, F, .07, .022), br=blade((a - .90) % 1, F, .07, .022),
        tail=V(9, 11, 13, 15, 17, 19, 21, 23, 25, 27, 29) * np.cos(w - .3 - .44 * ELEVEN), high=V(.11, .11, .11, .10, .09, .09, .10, .13, .17, .21, .25) + .018 * np.cos(2 * w - .5 * ELEVEN))


def run(t, T, v=3.0):
    """a monitor lizard's rush: diagonal feet together, for a moment none on the ground, neck stretched at the enemy"""
    a = t / T; w = math.tau * a; D = .46; foot = lambda land, high, out: tread((a - land) % 1, v, T, D, high, out, 1.15); load = lambda late: np.cos(2 * w - 4 * math.pi * (.57 + np.asarray(late, float) / T))
    hip, bend = -14 * math.cos(w), 10.5 * math.cos(w - .2)
    return pose(REST, move=V(.02 * math.sin(w), -.02, .215 - .026 * load(.02)), hips=V(2 + 1.0 * load(-.03), 5 * math.sin(w), hip), spine1=V(-1.5, -2 * math.sin(w), bend), spine2=V(-2 + .8 * load(0), -3 * math.sin(w), bend), chest=V(-1 + 2.0 * load(.02), -5 * math.sin(w + .5), bend),
        rise=V(16, 32, 48, 52, 30) - V(2.8, 3.4, 3.4, 3, 2.4) * load(.05 + .012 * FIVE), veer=V(8, 4, -1, -5, -6) * np.cos(w - .6 - .3 * FIVE), head=V(4 - 3.5 * load(.075), 5 * math.sin(w - 1.0), -3 * math.cos(w - 1.6)), jaw=V(15 + 4 * load(.12)),
        hl=foot(0, .12, .08) + V(.03, -.06, 0, 0, -12, 0), fl=foot(.46, .08, .15) + V(.08, .0, 0, 0, 4, 0), hr=foot(.50, .12, -.08) + V(.04, -.08, 0, 0, 32, 0), fr=foot(.96, .08, -.13) + V(-.08, -.05, 0, 0, -4, 0),
        bl=blade((a - .46) % 1, D, .085, .025), br=blade((a - .96) % 1, D, .085, .025),
        tail=V(12, 14, 16, 18, 20, 21, 22, 23, 24, 25, 26) * np.cos(w - .35 - .42 * ELEVEN), high=V(.17, .18, .19, .20, .21, .22, .24, .27, .31, .35, .40) + .012 * np.cos(2 * w - .5 * ELEVEN))


# ---- blows: keys (time, values) of the controls, from the first frame of ready back to it ----

READY, TAU = 5 / 3, math.tau


def act(T, lag, **keys): return blow(ready(0, READY), T, lag, **keys)


LATE = {"rise": .011, "veer": .016, "tail": .022, "high": .022}
GRIP = {k: ready(0, READY)[k] for k in ("fl", "fr", "hl", "hr")}  # where the feet stand in a fight
BEND, LIFT = ready(0, READY)["tail"], ready(0, READY)["high"]

strike = act(1.0, LATE,  # the neck folds, then lets go from its root to the jaws; they come down on the man and snap shut in him
    move=[(.15, (.02, .13, -.004)), (.23, (.02, .16, -.006)), (.36, (-.04, -.22, .045)), (.46, (-.04, -.27, .020)), (.64, (0, -.08, .005))],
    hips=[(.22, (3, 0, -4)), (.37, (-4, 0, 1)), (.60, (0, 1, -2))], spine1=[(.20, (4, 0, 4)), (.37, (-5, 0, -1)), (.62, (-1, 0, 2))], spine2=[(.20, (3, -3, 4)), (.38, (-3, 3, -3)), (.62, (-3, 0, 2))], chest=[(.20, (-8, -4, 5)), (.38, (6, 5, -5)), (.50, (4, 3, -3)), (.66, (-5, 0, 0))],
    rise=[(.13, (54, 96, 122, 112, 66)), (.225, (80, 114, 130, 94, 44)), (.30, (76, 90, 92, 68, 26)), (.355, (64, 55, 50, 27, -14)), (.44, (54, 45, 42, 22, -18)), (.58, (40, 66, 82, 74, 44)), (.75, (25, 61, 99, 118, 104))],
    veer=[(.20, (-6, -10, -12, -8, -2)), (.36, (6, 8, 6, 2, 0)), (.50, (8, 12, 12, 4, -6)), (.70, (0, -3, -5, -5, -2))],
    head=[(.14, (20, -3, 6)), (.24, (15, 6, 4)), (.33, (-8, 10, 0)), (.40, (26, 12, -2)), (.47, (34, -14, 8)), (.56, (26, 10, -4)), (.70, (14, 0, 3))], jaw=[(.13, (9,)), (.24, (15,)), (.345, (48,)), (.40, (1,)), (.45, (7,)), (.52, (2,)), (.66, (6,))], eyes=[(.2, (.7,)), (.34, (1.15,)), (.6, (.9,))],
    fr=[(.22, GRIP["fr"]), (.30, (-.02, -.16, .13, 24, -6, 20)), (.385, (0, -.32, 0, 0, -4, 0)), (.60, (0, -.32, 0, 0, -4, 0)), (.68, (-.02, -.14, .10, 30, -6, 30)), (.77, GRIP["fr"])],
    tail=[(.21, BEND + V(4, 6, 8, 8, 6, 2, -4, -10, -18, -26, -34)), (.40, BEND - V(16, 22, 26, 28, 28, 26, 22, 16, 8, 0, -8)), (.62, BEND + V(2, 4, 8, 12, 16, 20, 24, 28, 30, 32, 34))], high=[(.23, V(0, 0, .01, .02, .05, .10, .18, .28, .40, .53, .66)), (.46, V(0, 0, 0, 0, 0, 0, .01, .02, .03, .05, .08)), (.66, LIFT * 1.1)])

swipe = act(1.0, LATE,  # the left paw goes up and back, the chest turns with it and throws it across; the head keeps out of its way
    move=[(.14, (-.05, .05, .05)), (.25, (-.09, .06, .12)), (.39, (-.02, -.58, .16)), (.50, (.0, -.62, .06)), (.66, (0, -.22, .012))],
    hips=[(.24, (-7, 4, 4)), (.40, (-6, -4, -6)), (.60, (-1, 0, -4))], spine1=[(.24, (-7, 4, 8)), (.40, (-4, -4, -8)), (.62, (-2, 0, 0))], spine2=[(.24, (-7, 5, 9)), (.40, (-3, -5, -10)), (.62, (-3, 0, 0))], chest=[(.24, (-10, 12, 14)), (.41, (0, -14, -18)), (.52, (3, -6, -12)), (.70, (-4, 0, -2))],
    rise=[(.14, (40, 72, 100, 112, 92)), (.26, (52, 86, 112, 116, 84)), (.40, (38, 66, 98, 108, 78)), (.52, (22, 46, 78, 92, 74)), (.72, (24, 58, 95, 114, 100))], veer=[(.25, (-14, -26, -30, -20, -6)), (.42, (-24, -40, -40, -22, -4)), (.55, (-14, -22, -24, -14, -4)), (.76, (-2, -5, -7, -7, -4))],
    head=[(.16, (12, -8, 8)), (.27, (6, -12, 10)), (.40, (8, 14, 4)), (.54, (16, 10, 2)), (.72, (12, 0, 3))], jaw=[(.24, (20,)), (.38, (34,)), (.50, (24,)), (.66, (7,))], eyes=[(.38, (1.15,)), (.7, (1,))],
    fl=[(.05, GRIP["fl"]), (.15, (.24, .16, .46, -10, 20, 40)), (.26, (.36, .30, .98, -44, 34, -30)), (.33, (.20, -.60, 1.12, -30, 24, -34)), (.40, (-.40, -1.17, .96, 26, -24, 10)), (.47, (-.74, -.80, .46, 60, -46, 44)), (.56, (-.40, -.42, .06, 16, -20, 0)), (.60, (-.38, -.42, 0, 0, -14, 0)), (.70, (-.36, -.40, 0, 0, -12, 0)), (.78, (-.14, -.22, .09, 30, -4, 30)), (.87, GRIP["fl"])],
    hl=[(.21, GRIP["hl"]), (.30, (.03, -.20, .09, 34, 0, 34)), (.385, (.04, -.34, 0, 0, -4, 0)), (.62, (.04, -.34, 0, 0, -4, 0)), (.71, (.03, -.20, .07, 30, 0, 30)), (.80, GRIP["hl"])],
    tail=[(.24, BEND + V(-14, -20, -24, -26, -26, -24, -20, -14, -8, 0, 8)), (.44, BEND + V(-20, -28, -42, -44, -30, -12, 2, 10, 12, 10, 4)), (.70, BEND + V(-14, -18, -20, -16, -10, -8, -8, -10, -10, -12, -12))], high=[(.28, V(0, 0, 0, .01, .03, .06, .12, .20, .30, .42, .55)), (.50, V(0, 0, 0, 0, 0, .01, .02, .05, .10, .16, .22))])

heavy = act(1.5, {**LATE, "rise": .014, "tail": .028},  # heaves itself up on its hind legs, hangs there, and falls on the man with all its weight
    move=[(.13, (.02, .06, -.004)), (.40, (.0, .14, .05)), (.52, (.0, .10, .07)), (.69, (-.02, -.14, .010)), (.76, (-.02, -.17, -.006)), (.88, (-.02, -.15, .014)), (1.02, (-.02, -.14, .0)), (1.30, (0, -.05, .008))],
    hips=[(.13, (3, 0, -2)), (.40, (-17, 1, -1)), (.53, (-19, -1, -1)), (.70, (4, 0, -2)), (.86, (-1, 0, -2))], spine1=[(.14, (3, 0, 2)), (.42, (-17, 1, 1)), (.545, (-19, -1, 1)), (.70, (3, 0, 0)), (.86, (-3, 0, 1))], spine2=[(.14, (4, 0, 1)), (.44, (-15, 2, 0)), (.56, (-17, -2, 0)), (.70, (5, 0, 0)), (.86, (-5, 0, 1))], chest=[(.14, (6, 0, 0)), (.45, (-13, 3, 0)), (.57, (-14, -3, 0)), (.705, (8, 0, 0)), (.86, (-6, 0, 0)), (1.1, (-1, 0, 0))],
    rise=[(.14, (12, 40, 78, 104, 100)), (.38, (56, 82, 106, 118, 96)), (.53, (72, 94, 118, 126, 88)), (.62, (62, 62, 60, 38, -4)), (.685, (28, 10, -2, -18, -50)), (.75, (12, 1, -4, -18, -44)), (.88, (8, 21, 25, 10, -10)), (1.04, (6, 26, 46, 48, 24)), (1.30, (22, 54, 90, 108, 92))],
    veer=[(.40, (4, 6, 6, 4, 0)), (.56, (-3, -6, -8, -6, -2)), (.72, (0, 2, 3, 2, 0)), (.94, (4, 10, 14, 10, 2)), (1.14, (-6, -12, -14, -10, -4))],
    head=[(.16, (16, 0, 4)), (.40, (14, 6, 2)), (.55, (22, -5, 0)), (.63, (6, 0, 0)), (.70, (30, 0, 0)), (.76, (22, 0, 0)), (.87, (-4, 5, 0)), (1.0, (14, -10, 6)), (1.10, (10, 9, -2)), (1.22, (14, -3, 4))], jaw=[(.16, (3,)), (.42, (22,)), (.60, (42,)), (.70, (6,)), (.78, (18,)), (1.0, (10,)), (1.2, (6,))], eyes=[(.5, (1.2,)), (.72, (.5,)), (.95, (.9,))],
    fl=[(.15, GRIP["fl"]), (.26, (.06, .06, .34, 30, 6, 40)), (.40, (.02, .34, .92, 34, 0, 30)), (.54, (.02, .34, 1.06, 6, 4, -24)), (.63, (-.04, -.16, .66, -20, 0, -30)), (.695, (-.08, -.30, 0, 0, 4, 0)), (1.02, (-.08, -.30, 0, 0, 4, 0)), (1.11, (0, -.16, .09, 30, 6, 30)), (1.20, GRIP["fl"])],
    fr=[(.13, GRIP["fr"]), (.24, (-.03, .08, .34, 30, -6, 40)), (.38, (.04, .28, .94, 34, 0, 30)), (.53, (.02, .30, 1.10, 6, -4, -24)), (.63, (.02, -.26, .66, -20, 0, -30)), (.70, (.06, -.46, 0, 0, -4, 0)), (1.16, (.06, -.46, 0, 0, -4, 0)), (1.26, (0, -.22, .09, 30, -6, 30)), (1.36, GRIP["fr"])],
    tail=[(.34, BEND + V(-20, -28, -32, -34, -34, -32, -28, -22, -16, -10, -4)), (.60, BEND + V(-26, -34, -38, -40, -40, -38, -34, -30, -26, -22, -18)), (.80, BEND + V(-14, -14, -10, -4, 4, 10, 14, 14, 10, 4, -4)), (1.1, BEND + V(-10, -12, -12, -12, -12, -10, -8, -4, 2, 8, 14))], high=[(.45, V(0, 0, 0, 0, 0, .01, .03, .07, .13, .20, .29)), (.64, V(0, 0, 0, .01, .03, .07, .14, .23, .33, .44, .55)), (.84, V(.0, .02, .06, .11, .17, .24, .30, .36, .42, .48, .54)), (1.04, V(0, 0, 0, 0, 0, 0, .01, .03, .06, .11, .17))])


def spit(t, c):
    """the torrent shakes the whole neck"""
    k = puff(t, .79, .82, 1.16, 1.32); c["rise"] = c["rise"] + k * V(1.0, 1.6, 2.2, 2.6, 3.0) * shiver(t, 11, .5 * FIVE); c["veer"] = c["veer"] + k * V(.8, 1.2, 1.6, 2.0, 2.4) * shiver(t, 9, .6 * FIVE); c["jaw"] = c["jaw"] + k * 3.0 * shiver(t, 13); c["head"] = c["head"] + k * V(1.6, 2.2, 0) * shiver(t, 12, (0, 1.4, 0)); b = puff(t, .30, .6, .72, .80); c["rise"] = c["rise"] + b * .9 * shiver(t, 14, FIVE); return c


cast = act(1.5, LATE, layer=spit,  # draws breath until the neck stands like a bow, throws it down and holds it against the torrent
    move=[(.30, (.02, .15, .02)), (.66, (.02, .20, .045)), (.80, (0, -.12, -.002)), (.90, (0, -.02, .0)), (1.16, (0, .06, .002)), (1.38, (0, .02, .008))],
    hips=[(.40, (-3, 0, -2)), (.68, (-4, 0, -2)), (.82, (3, 0, -2)), (1.15, (2, 0, -2))], spine1=[(.42, (-5, 0, 2)), (.70, (-7, 0, 2)), (.82, (3, 0, 1)), (1.15, (3, 0, 1))], spine2=[(.44, (-7, 0, 2)), (.70, (-9, 0, 2)), (.82, (4, 0, 0)), (1.15, (3, 0, 0))], chest=[(.46, (-10, 0, 0)), (.71, (-13, 0, -1)), (.82, (6, 0, 0)), (1.16, (4, 0, 0)), (1.4, (-3, 0, -1))],
    rise=[(.24, (44, 80, 110, 118, 96)), (.58, (76, 110, 130, 118, 76)), (.70, (80, 114, 136, 118, 66)), (.785, (46, 74, 86, 66, 30)), (.86, (44, 80, 98, 82, 42)), (1.16, (48, 84, 102, 86, 44)), (1.34, (30, 66, 98, 108, 88))],
    veer=[(.40, (-4, -8, -10, -8, -4)), (.70, (-2, -4, -4, -2, 0)), (.80, (0, 0, 0, 0, 0)), (1.0, (4, 6, 6, 4, 2)), (1.18, (-4, -6, -6, -4, -2))],
    head=[(.26, (4, 3, 6)), (.58, (-12, -3, 4)), (.70, (-6, 0, 2)), (.79, (17, 0, 0)), (1.0, (14, 3, 3)), (1.18, (16, -3, -3)), (1.36, (14, 2, 4))], jaw=[(.25, (13,)), (.55, (9,)), (.70, (4,)), (.79, (50,)), (1.18, (46,)), (1.32, (8,))], eyes=[(.6, (.65,)), (.80, (1.2,)), (1.2, (1.1,))],
    fl=[(.10, GRIP["fl"]), (.20, (.13, .06, .08, 20, 12, 20)), (.30, (.16, .10, 0, 0, 16, 0)), (1.24, (.16, .10, 0, 0, 16, 0)), (1.33, (.11, .04, .07, 24, 10, 24)), (1.42, GRIP["fl"])], fr=[(.22, GRIP["fr"]), (.32, (-.10, .06, .08, 20, -14, 20)), (.42, (-.13, .08, 0, 0, -18, 0)), (1.18, (-.13, .08, 0, 0, -18, 0)), (1.26, (-.08, .05, .07, 24, -12, 24)), (1.35, GRIP["fr"])],
    tail=[(.60, BEND + V(-6, -8, -10, -10, -8, -4, 2, 10, 18, 26, 34)), (.88, BEND + V(-22, -30, -36, -40, -42, -42, -40, -36, -30, -24, -18)), (1.2, BEND + V(-16, -22, -26, -28, -28, -26, -22, -18, -14, -10, -6))], high=[(.62, V(0, 0, .01, .03, .07, .13, .22, .33, .46, .60, .74)), (.92, V(0, 0, 0, 0, .01, .03, .06, .11, .17, .25, .34)), (1.2, V(0, 0, 0, 0, .01, .03, .07, .13, .20, .29, .39))])

hit = act(.5, {"rise": .012, "veer": .012, "tail": .010, "high": .010},  # the blow runs up the neck and out through the tail
    move=[(.07, (.05, .10, .0)), (.20, (.02, .13, .004)), (.40, (-.01, .02, .012))], chest=[(.06, (-8, -7, 9)), (.20, (4, 4, -4)), (.40, (-4, 0, -1))], spine2=[(.08, (-6, -4, 5)), (.24, (0, 2, 0))], spine1=[(.09, (-3, -2, 0)), (.26, (0, 0, 3))], hips=[(.10, (2, 0, -5)), (.28, (-1, 0, -1))],
    rise=[(.055, (44, 84, 122, 132, 104)), (.18, (16, 40, 72, 98, 98)), (.36, (27, 64, 99, 116, 100))], veer=[(.055, (14, 28, 36, 34, 22)), (.19, (-8, -16, -22, -20, -14)), (.38, (0, 0, -2, -4, -3))], head=[(.06, (-22, 24, 34)), (.20, (24, -12, -10)), (.38, (8, 4, 6))], jaw=[(.05, (30,)), (.20, (14,)), (.38, (7,))], eyes=[(.04, (.0,)), (.20, (.25,)), (.40, (1,))],
    fl=[(.03, GRIP["fl"]), (.09, (.13, .06, .07, 20, 14, 10)), (.16, (.17, .12, 0, 0, 18, 0)), (.32, (.17, .12, 0, 0, 18, 0)), (.40, (.11, .05, .06, 24, 10, 20)), (.48, GRIP["fl"])],
    tail=[(.08, BEND + V(8, 12, 16, 18, 20, 20, 18, 14, 8, 0, -8)), (.24, BEND - V(6, 10, 14, 18, 22, 26, 28, 28, 26, 22, 18))], high=[(.10, LIFT + V(0, 0, .01, .02, .04, .07, .11, .15, .19, .23, .26)), (.30, LIFT * .6)])


def flicker(t, c):
    """the light goes out: it stutters, flares once more and dies"""
    k = float(np.interp(t, (1.11, 1.15, 1.19, 1.22, 1.27, 1.31, 1.36, 1.40, 1.46, 1.50), (1, .2, .9, .35, .8, .12, .6, .1, .3, 0))); c["lamp"] = V(min(c["lamp"][0], k)); c["eyes"] = c["eyes"] * (.45 + .55 * k if t < 1.46 else 1); return c


fall = act(5 / 3, {"rise": .026, "veer": .022, "tail": .018, "high": .034}, end=False, layer=flicker,  # rears once more, sways, and the neck comes down along its length, root first and head last; the trunk rolls after it onto its flank, the legs give way, the tail slaps down behind
    move=[(.18, (.02, .12, .03)), (.46, (.05, .10, .03)), (.78, (.02, -.02, .0)), (.88, (.03, -.04, -.01)), (.97, (.05, -.05, .045)), (1.08, (.08, -.05, -.01)), (1.16, (.09, -.05, .014)), (1.25, (.10, -.05, -.01)), (1.7, (.10, -.05, -.01))],
    hips=[(.20, (-5, 0, -4)), (.50, (-4, 4, 2)), (.84, (1, 2, -2)), (.98, (0, 8, -2)), (1.24, (-1.6, 25, -4)), (1.34, (-1.6, 22, -4)), (1.7, (-1.6, 23, -4))], spine1=[(.20, (-6, 0, 4)), (.50, (-5, 5, -2)), (.86, (1, 3, 3)), (1.2, (0, 1, 5)), (1.7, (0, 1, 5))], spine2=[(.20, (-8, -4, 4)), (.50, (-7, 7, -4)), (.86, (2, 5, 1)), (1.2, (0, 1, -4)), (1.7, (0, 1, -4))], chest=[(.20, (-12, -6, 3)), (.50, (-8, 9, -6)), (.80, (4, 8, -3)), (1.0, (0, 10, -6)), (1.2, (0, 2, -8)), (1.7, (0, 2, -8))],
    rise=[(.09, (40, 78, 112, 122, 104)), (.24, (68, 94, 108, 100, 78)), (.46, (74, 104, 116, 102, 72)), (.64, (44, 74, 84, 76, 52)), (.78, (-8, 14, 26, 28, 22)), (.85, (-19, -8, -2, -2, -2)), (.92, (-15, 0, 9, 7, 2)), (1.01, (-19, -9, -4, -4, -8)), (1.7, (-19, -9, -4, -4, -8))],
    veer=[(.22, (8, 14, 16, 12, 6)), (.46, (-14, -26, -34, -34, -26)), (.70, (8, -4, -18, -28, -30)), (.88, (24, 8, -20, -48, -62)), (1.10, (26, 10, -22, -56, -74)), (1.7, (26, 10, -22, -56, -74))],
    head=[(.20, (-40, -8, 0)), (.44, (-46, 20, -24)), (.64, (-16, 14, -28)), (.80, (6, 26, -46)), (.90, (12, 48, -64)), (.98, (8, 70, -76)), (1.06, (24, 87, -82)), (1.16, (19, 77, -82)), (1.26, (27, 81, -82)), (1.7, (26, 80, -82))], jaw=[(.18, (40,)), (.46, (44,)), (.80, (22,)), (.95, (6,)), (1.04, (18,)), (1.18, (10,)), (1.7, (12,))], eyes=[(.2, (1.25,)), (.62, (1.0,)), (.98, (.7,)), (1.40, (.35,)), (1.52, (0,)), (1.7, (0,))],
    limp=[(.66, (0, 0, 0, 0)), (.92, (.8, .5, .1, .0)), (1.12, (1, 1, .6, .5)), (1.26, (1, 1, 1, 1)), (1.7, (1, 1, 1, 1))],
    fl=[(.60, GRIP["fl"]), (.72, (.18, .0, .06, 14, 26, 16)), (.84, (.30, -.02, 0, 10, 40, 10)), (1.10, (.46, .0, 0, 24, 58, 24)), (1.7, (.46, .0, 0, 24, 58, 24))], fr=[(.10, GRIP["fr"]), (.24, (-.06, -.02, .22, 20, -6, 40)), (.44, (-.02, -.06, .26, 10, -8, 20)), (.72, (-.12, .02, .03, 0, -24, 0)), (.82, (-.16, .0, 0, 0, -28, 0)), (1.12, (-.12, -.16, 0, 30, -30, 30)), (1.7, (-.12, -.16, 0, 30, -30, 30))],
    hl=[(.84, GRIP["hl"]), (.94, (.08, .04, .03, 12, 8, 20)), (1.20, (.34, .22, 0, 20, 44, 26)), (1.7, (.34, .22, 0, 20, 44, 26))], hr=[(.88, GRIP["hr"]), (.98, (-.04, .02, .03, 12, 2, 20)), (1.24, (-.06, .40, 0, 40, -40, 30)), (1.7, (-.06, .40, 0, 40, -40, 30))],
    tail=[(.22, BEND + V(-10, -14, -16, -16, -14, -10, -4, 4, 14, 24, 34)), (.52, BEND + V(8, 12, 14, 14, 12, 8, 2, -6, -16, -26, -36)), (.92, BEND + V(-4, -8, -12, -16, -20, -22, -22, -20, -16, -12, -8)), (1.25, BEND + V(-6, -10, -14, -18, -22, -26, -28, -28, -26, -24, -22)), (1.7, BEND + V(-6, -10, -14, -18, -22, -26, -28, -28, -26, -24, -22))], high=[(.30, V(0, 0, .02, .05, .10, .18, .28, .40, .54, .70, .86)), (.62, V(0, 0, .02, .06, .11, .18, .26, .36, .48, .60, .74)), (.80, V(0, 0, .02, .06, .12, .20, .30, .40, .50, .60, .70)), (.93, LAIN * 0), (1.00, V(0, .01, .02, .03, .04, .05, .06, .07, .08, .09, .10)), (1.09, LAIN * 0), (1.7, LAIN * 0)])


def bellow(t, c):
    k = puff(t, .64, .72, 1.36, 1.56); c["rise"] = c["rise"] + k * V(.5, .9, 1.3, 1.7, 2.2) * shiver(t, 10, .5 * FIVE); c["jaw"] = c["jaw"] + k * 2.6 * shiver(t, 12); c["head"] = c["head"] + k * V(1.5, 2.4, 0) * shiver(t, 11, (0, 1.4, 0)); return c


roar = act(11 / 6, LATE, layer=bellow,  # sinks and draws breath, stamps, throws its head up and bellows from side to side
    move=[(.34, (.02, .15, -.006)), (.58, (.0, .05, .10)), (.70, (0, -.06, .06)), (1.34, (0, -.03, .07)), (1.64, (0, .02, .012))],
    hips=[(.34, (3, 0, -2)), (.60, (-8, 1, -2)), (.74, (-7, -1, -2)), (1.36, (-7, 1, -2)), (1.66, (-1, 0, -2))], spine1=[(.34, (3, 0, 2)), (.62, (-9, 1, 2)), (1.36, (-8, -1, 1)), (1.66, (-2, 0, 2))], spine2=[(.34, (3, 0, 1)), (.63, (-10, 2, 0)), (1.36, (-9, -2, 2)), (1.66, (-3, 0, 1))], chest=[(.34, (6, 0, 0)), (.64, (-14, 3, 0)), (.78, (-8, -2, 2)), (1.36, (-9, 2, -3)), (1.66, (-3, 0, -1))],
    rise=[(.30, (14, 52, 104, 134, 122)), (.42, (14, 54, 108, 136, 118)), (.60, (62, 88, 104, 98, 70)), (.70, (54, 74, 84, 72, 40)), (1.36, (52, 74, 86, 74, 42)), (1.62, (28, 62, 96, 110, 92))],
    veer=[(.34, (-4, -8, -8, -4, 0)), (.66, (-10, -18, -22, -20, -14)), (.96, (4, 8, 12, 14, 14)), (1.30, (10, 18, 22, 20, 14)), (1.60, (-2, -4, -5, -5, -3))],
    head=[(.32, (24, 0, 4)), (.44, (26, 4, 4)), (.60, (-24, -8, -10)), (.70, (-8, -8, -14)), (.98, (-6, 6, 8)), (1.32, (-8, 10, 20)), (1.58, (12, 2, 8))], jaw=[(.36, (4,)), (.62, (36,)), (.71, (50,)), (1.34, (48,)), (1.56, (8,))], eyes=[(.40, (.6,)), (.68, (1.25,)), (1.4, (1.15,))],
    fr=[(.36, GRIP["fr"]), (.50, (-.05, .02, .34, 10, -10, 30)), (.60, (-.06, -.06, .30, -14, -10, -20)), (.68, (-.08, -.12, 0, 0, -12, 0)), (1.46, (-.08, -.12, 0, 0, -12, 0)), (1.56, (-.05, -.04, .08, 26, -10, 26)), (1.66, GRIP["fr"])],
    tail=[(.36, BEND + V(4, 6, 6, 6, 4, 0, -6, -12, -20, -28, -36)), (.72, BEND + V(-14, -20, -24, -26, -26, -22, -16, -8, 2, 12, 22)), (1.02, BEND + V(-14, -20, -26, -32, -38, -42, -46, -48, -50, -50, -50)), (1.34, BEND + V(-12, -16, -18, -16, -12, -4, 6, 18, 30, 40, 50))], high=[(.40, LIFT * .7), (.76, V(0, 0, .02, .06, .12, .21, .33, .47, .62, .78, .94)), (1.36, V(0, 0, .02, .06, .12, .21, .33, .47, .62, .78, .94)), (1.68, LIFT)])


def charge(t, T):
    """coiled like a spring: chest on the ground, hind quarters up, neck drawn back over the shoulders, tail held high like a whip; everything trembles and the claws rake"""
    q = lambda k, lag=0.0: np.sin(TAU * k * t / T - np.asarray(lag, float)); s = lambda lag=0.0: .6 * q(11, lag) + .4 * q(8, lag)

    def paw(u):  # draws back over the ground, claws dug in, then is set forward again
        u %= 1; k = float(step(u, .0, .62)); a = max(0, (u - .62) / .38); return V(0, .16 * k - .16 * float(step(a)), .055 * math.sin(math.pi * a) ** 1.4 if a else 0, 10 * k * (1 - float(step(a, 0, .7))) + (0 if not a else 26 * math.sin(math.pi * a)), 0, -14 * k * (1 - float(step(a, 0, .4))) + (0 if not a else 20 * math.sin(math.pi * a)))
    return pose(REST, move=V(.006 * s() + .012 * q(1), .16 + .018 * q(1, .5) + .004 * s(1), -.004 + .003 * q(2)), hips=V(9 + 1.0 * q(2), 1.4 * q(1), -3), spine1=V(3 + .5 * s(), 0, 3), spine2=V(-2 + .8 * q(2, 1), 1.0 * q(1, .5), 3), chest=V(-9 + 1.6 * q(2, 1.4), 2.0 * q(1, .8), -3),
        rise=V(86, 122, 140, 92, 26) + V(1.5, 2.2, 2.4, 2.6, 3.0) * q(2, 1 + .4 * FIVE) + V(.3, .5, .7, .9, 1.2) * s(.8 * FIVE), veer=V(-8, -14, -16, -10, -3) + V(2, 4, 5, 5, 4) * q(1, 1 + .5 * FIVE), head=V(15 + 2.2 * q(2, 3) + 1.2 * s(), 4 * q(1, 2.6) + 1.2 * s(1), 5 - 4 * q(1, 2.2)), jaw=V(19 + 4 * q(2, 3.4) + 2 * s(2)), eyes=V(.8 + .06 * s()),
        fl=GRIP["fl"] + V(.10, .02, 0, 0, 10, 0) + paw(t / T), fr=GRIP["fr"] + V(-.08, .04, 0, 0, -10, 0) + paw(t / T + .5), hl=GRIP["hl"] + V(.05, 0, 0, 0, 6, 0), hr=GRIP["hr"] + V(-.05, .02, 0, 0, -6, 0),
        tail=V(20, 26, 30, 32, 32, 30, 26, 20, 12, 2, -8) + V(2, 4, 6, 9, 12, 15, 18, 22, 26, 30, 34) * q(1, .4 + .34 * ELEVEN), high=V(.10, .16, .25, .37, .51, .66, .81, .95, 1.08, 1.19, 1.28) + V(0, .01, .02, .03, .04, .05, .06, .07, .08, .09, .10) * q(2, .8 + .3 * ELEVEN))


def guard(t, T):
    """a closed ring: its flank to the enemy, the tail drawn round before it with the fin set up as a shield; behind that the neck lies in a coil on the shoulders, and the eyes glare over the edge, brow and antlers first"""
    b = swing(t, T); q = lambda k, lag=0.0: np.sin(TAU * k * t / T - np.asarray(lag, float)); s = .5 * q(9) + .5 * q(7, 1)
    return pose(REST, move=V(.88 + .008 * b, -.90 + .006 * q(2), -.004 + .004 * b), hips=V(1, 2, -106), spine1=V(-1 - .5 * b, 2, 17), spine2=V(-2 - .7 * b, 2, 17), chest=V(-3 - 1.4 * b, 1.0 * q(1, .6), 16),
        rise=V(52, 38, 14, -2, -8) + V(1, 1.8, 2, 2, 1.6) * q(1, .8 + .4 * FIVE), veer=V(-78, -150, -230, -315, -357) + V(1, 2, 2.5, 2.5, 2) * q(1, 1.6 + .4 * FIVE), head=V(18 + 1.6 * q(1, 2.4) + .4 * s, 4 + 1.5 * q(1, 1), 0 + 3 * q(1, 2)), coil=V(-180), jaw=V(3 + 1.5 * q(1, 2.6)), eyes=V(.8),
        fl=V(-.60, .10, 0, 0, -34, 0), fr=V(-.66, .92, 0, 0, -62, 0), hl=V(-.10, -1.40, 0, 0, -108, 0), hr=V(1.62, -.12, 0, 0, -95, 0),
        tail=V(124, 150, 175, 198, 219, 237, 250, 259, 265, 268, 270) + V(0, .5, 1, 1.5, 2, 2, 2, 3, 4, 5, 6) * q(1, .6 + .3 * ELEVEN), high=V(0, 0, 0, .02, .06, .13, .23, .35, .47, .58, .66) + V(0, 0, 0, 0, .004, .008, .012, .018, .025, .035, .045) * q(1, 1.4 + .3 * ELEVEN))


def stagger(t, T):
    """its legs have slid away, the chest lies on the ground, and the head goes round and round at the end of a neck that no longer carries it"""
    q = lambda k, lag=0.0: np.sin(TAU * k * t / T - np.asarray(lag, float)); drop = q(2, .6)
    return pose(REST, move=V(.045 * q(1), .10 + .025 * q(2, .4), -.008 + .010 * max(0, q(2, 1.2))), hips=V(2, 3.5 * q(1, .4), -4 + 2 * q(1)), spine1=V(1, 4 * q(1, .7), 3 + 2 * q(1, .5)), spine2=V(0, 5 * q(1, 1.0), 2 + 3 * q(1, .9)), chest=V(3 - 2 * drop, 7 * q(1, 1.3), -2 + 4 * q(1, 1.2)),
        rise=V(18, 36, 40, 12, -28) + V(4, 8, 11, 12, 12) * q(2, 1.0 + .35 * FIVE), veer=V(8, 16, 22, 24, 20) * q(1, 1.4 + .42 * FIVE), head=V(26 + 9 * q(2, 2.6), 17 * q(1, 3.0), 4 + 16 * q(1, 3.3)), jaw=V(17 + 6 * q(2, 3.4)), eyes=V(.42 + .16 * q(1, 2)),
        fl=GRIP["fl"] + V(.21, .02, 0, 0, 28, 0), fr=GRIP["fr"] + V(-.17, .0, 0, 0, -24, 0), hl=GRIP["hl"] + V(.09, .04, 0, 0, 14, 0), hr=GRIP["hr"] + V(-.08, .05, 0, 0, -10, 0),
        tail=V(38, 54, 68, 80, 88, 92, 92, 88, 80, 70, 58) + V(1, 2, 3, 5, 7, 9, 11, 13, 15, 17, 19) * q(1, .8 + .25 * ELEVEN), high=LAIN * 0 + V(0, 0, 0, 0, 0, 0, 0, .005, .015, .03, .05) * (1 + q(1, .4)))


# ---- what hangs and trails ----

def drift(n, big, side):
    """whiskers move as if under water: a slow wave runs out along them"""
    far = np.linspace(.12, 1, n) ** 1.3 * big
    return lambda t, T: far[:, None] * np.stack([side * .7 * swing(t, T, .10 + .085 * np.arange(n)), .6 * swing(t, T, .35 + .085 * np.arange(n)), 1.0 * swing(t, T, .60 + .085 * np.arange(n))], 1)


THROAT = [(a, b, float(np.interp(_n * (1 - (i + .5) / 9), FAR, _G[:, 2])) + .040) for i, (a, b) in enumerate(zip(NECKS, (*NECKS[1:], "head"))) if i > 1] + [((n, face(*a)), (n, face(*b)), r) for n, a, b, r in (("head", (-.07, -.10, 1.58), (.13, -.10, 1.58), .13), ("head", (-.045, .01, 1.58), (.105, .01, 1.58), .12), ("head", (.03, .04, 1.62), (.03, .18, 1.61), .105), ("jaw", (.03, -.08, 1.50), (.03, .19, 1.465), .08))]
CHIN = [("jaw", HOOK + .012 * UP, unit(.25 * FORE + .97 * UP))]  # the lantern never comes up past the lower jaw
STRANDS = [Strand(("chain", "lamp"), pull=13, drag=1.9, jolt=24, dense={"run": 2.2, "cast": 5, "fall": .1}, tears={"fall": .66}, rims=((-.043, .012), (.104, .093), (.272, .070), (.318, .004)), gust={"cast": lambda t: puff(t, .74, .80, 1.12, 1.3) * V(5 * shiver(t, 3), 3, -9), "roar": lambda t: puff(t, .68, .76, 1.3, 1.5) * V(3 * shiver(t, 3), 1.5, -5)}, thick=V(.03, .094, .082), off=(*NECKS[2:], "head", "jaw"), spring=.25, wheel=.075)]
STRANDS += [Trail(tuple(f"{k}{i + 1}" for i in range(HAIRS[k[0]])), quick=(26, 6.5) if k[0] == "w" else (26, 9), calm=.62, air=(.02, .15), supple=8 if k[0] == "w" else 7, limp=.9, sway=drift(HAIRS[k[0]], .30 if k[0] == "w" else .16, 1 if k[-1] == "l" else -1)) for k in WHISKERS]
STRANDS += [Trail((n,), quick=(12, 12), calm=.42, hang=(.2, .2), air=(.07, .07), supple=13, thick=.03, weigh=.5, limp=.4, soon=1.2) for n in LOCKS]
STRANDS += [Strand(TAILS, pull=0, shape=V(900, 700, 480, 340, 260, 210, 175, 150, 130, 115, 100, 90), hold=V(40, 34, 28, 24, 20, 17, 15, 13, 12, 11, 10, 9), drag=.5, thick=np.append(TAIL[0][2], LAIN) - .002, posed=True, limp=False, flat=UP, near=(.05, .42), turns=np.interp(np.arange(11), (3, 7), (0, 1)), side=1)]
MOVES = {"ready": (READY, 1, ready), "idle": (4.0, 1, idle), "walk": (1.0, 1, walk), "run": (.5, 1, run), "charge": (7 / 6, 1, charge), "guard": (5 / 3, 1, guard), "stagger": (5 / 3, 1, stagger),
         "strike": (1.0, 0, strike), "strike_b": (1.0, 0, swipe), "heavy": (1.5, 0, heavy), "cast": (1.5, 0, cast), "hit": (.5, 0, hit), "fall": (5 / 3, 0, fall), "roar": (11 / 6, 0, roar)}  # sixths of a second fall on whole frames at 24 and at 30 a second
CLIPS = live({k: (T, loop, lambda p, t, T, f=f: puppet(p, f(t, T))) for k, (T, loop, f) in MOVES.items()}, STRANDS, wind={"walk": (0, 1.3, 0), "run": (0, 3.0, 0)}, solid=THROAT, roof=CHIN)
