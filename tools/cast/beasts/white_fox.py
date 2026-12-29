"""White fox: no fighter. It stands, sits, walks, runs, and lies with its left hind paw caught."""
import math
from .fourlegged import Leg, Posture, Skin, Strand, alive, fade, flow, grain, np, stride, turn, world

HEIGHT = .78
YAW = -90
BONES = [("root", None, (0, 0, 0), (0, 0, .2)), ("hips", "root", (0, .03, .425), (0, .12, .44)), ("spine", "hips", (0, -.04, .42), (0, -.13, .42)), ("chest", "spine", (0, -.13, .42), (0, -.28, .41)), ("neck1", "chest", (0, -.25, .445), (0, -.315, .52)), ("neck2", "neck1", (0, -.315, .52), (0, -.375, .60)), ("head", "neck2", (0, -.375, .60), (0, -.585, .575)),
         ("tail1", "hips", (0, .11, .435), (0, .20, .39)), ("tail2", "tail1", (0, .20, .39), (0, .30, .345)), ("tail3", "tail2", (0, .30, .345), (0, .41, .36)), ("tail4", "tail3", (0, .41, .36), (0, .50, .45)), ("tail5", "tail4", (0, .50, .45), (0, .54, .58)), ("tail6", "tail5", (0, .54, .58), (0, .495, .75))] + [
         (n + s, p + (s if p[-1] == "_" else ""), (k * h[0], *h[1:]), (k * t[0], *t[1:])) for s, k in (("l", 1), ("r", -1)) for n, p, h, t in (
             ("ear_", "head", (.062, -.42, .665), (.125, -.455, .775)), ("blade_", "chest", (.055, -.20, .47), (.082, -.30, .355)), ("arm_", "blade_", (.082, -.30, .355), (.074, -.232, .30)), ("fore_", "arm_", (.074, -.232, .30), (.074, -.248, .085)), ("shin_", "fore_", (.074, -.248, .085), (.079, -.262, .035)), ("paw_", "shin_", (.079, -.262, .035), (.088, -.325, .012)),
             ("thigh_", "hips", (.06, .03, .42), (.10, .01, .255)), ("shank_", "thigh_", (.10, .01, .255), (.105, .125, .145)), ("rear_", "shank_", (.105, .125, .145), (.125, .095, .035)), ("heel_", "rear_", (.125, .095, .035), (.136, .045, .012)))]

LEGS = {f + s: Leg(tuple(b + s for b in bones), tuple((k * x, y, 0) for x, y in sole), hind=f == "h", blade="blade_" + s if f == "f" else None) for s, k in (("l", 1), ("r", -1)) for f, bones, sole in (("f", ("arm_", "fore_", "shin_", "paw_"), ((.089, -.330), (.080, -.262))), ("h", ("thigh_", "shank_", "rear_", "heel_"), ((.140, .040), (.125, .100))))}
HOME = {"fl": (.084, -.296, 0), "fr": (-.084, -.296, 0), "hl": (.132, .07, 0), "hr": (-.132, .07, 0)}
PATH = {"fl": (.042, -.285, 0), "fr": (-.042, -.285, 0), "hl": (.048, .075, 0), "hr": (-.048, .075, 0)}  # a fox sets one paw nearly before the other
P = Posture("x y z pitch roll yaw arch bend twist n1 n2 h ns nt hs ht earl earr turnl turnr tail tails flow curl wrap upl upr loose", list(LEGS))
SPEED = {"walk": .9, "run": 4.2}
MISSED = {}


def pose(p, v, home=HOME):
    """pitch: front up; arch: back rounded; bend: spine to the left; n1 n2 h: neck and head as seen from outside, down; ns nt hs ht: their turn and tilt; ear: laid back, turn: turned to the side; tail: raised, as seen from outside, tails: to the right,
    flow: 1 takes the bend of the rest out of it (then `tail` is its slope), curl: rolled up, wrap: laid round the body; up: the shoulder blade slides up. The five numbers of a leg are the place, tip and fold of its paw"""
    c, legs = P.read(v); held = lambda n: world(p, p.rig.P[n])[1].T; b = c["bend"]
    p.shift(c["x"], c["y"], c["z"]); p.turn("hips", -c["pitch"] - c["arch"], c["roll"], c["yaw"] - b * .5); p.turn("spine", c["arch"], c["twist"] * .4, b * .5); p.turn("chest", c["arch"] * .6, c["twist"] * .6, b * .5)
    for n, a, k in (("neck1", "n1", .4), ("neck2", "n2", .75)): p.local[n] = held(n) @ turn(c[a], c["roll"] * (1 - k) + c["nt"] * k, c["yaw"] + b * .5 + c["ns"] * k)
    p.local["head"] = held("head") @ turn(c["h"], c["nt"] + c["ht"], c["yaw"] + b * .5 + c["ns"] + c["hs"])
    for s, k in (("l", 1), ("r", -1)): p.turn("ear_" + s, -c["ear" + s], k * c["ear" + s] * .25, k * c["turn" + s])
    up, side, was = c["tail"], c["yaw"], world(p, "hips")[1]
    for i, (bent, wrap) in enumerate(((27, 40), (2, 60), (-34, 50), (-36, 26), (-27, 18), (-32, 10)), 1): up += c["flow"] * bent + c["curl"] * min(i - 1, 3) / 3; side += c["tails"] * (.35 if i == 1 else 1) + c["wrap"] * wrap; now = turn(z=side) @ turn(x=up); p.local[f"tail{i}"] = was.T @ now; was = now
    for n, leg in LEGS.items(): x, y, z, tip, fold = legs[n]; MISSED[n] = leg.put(p, np.array(home[n]) + (x, y, z), tip, fold, loose=c["loose"], lift=c["up" + n[1]] if n[0] == "f" else 0)


def walk(t, T, duty=.62):
    """four beats: left hind, left fore, right hind, right fore. Head low and quiet, the back level, the tail straight behind."""
    f = t / T; w = lambda k, at: math.cos(math.tau * k * (f - at)); way = duty * T * SPEED["walk"]; mid = duty / 2; legs = {}
    for n, at in (("hl", 0), ("fl", .25), ("hr", .5), ("fr", .75)): hind = n[0] == "h"; y, z, tip, fold = stride(f - at, duty, way, .055 if hind else .065, (38, 62, -8) if hind else (30, 72, -14), 0 if hind else 62); legs[n] = (0, y, z, tip, fold)
    load = .25 + mid; nod = lambda late: w(2, load + late)
    return P(z=-.036 - .004 * nod(0), pitch=-.5 - .8 * nod(.02), x=.008 * w(1, mid + .08), roll=-2.5 * w(1, mid), yaw=-3.5 * w(1, 0), bend=7 * w(1, -.03), twist=4 * w(1, mid + .02), arch=1.5 + 1.0 * nod(.1), n1=16 + 2.5 * nod(.03), n2=20 + 3 * nod(.06), h=13 + 2.2 * nod(.10), ns=2 * w(1, .1), ht=1.5 * w(1, .3), earl=6 + 3 * nod(.12), earr=6 + 3 * nod(.12),
             tail=-24 + 2 * nod(.1), flow=.80, tails=5 * w(1, .2), upl=.014 * w(1, .25 + mid), upr=.014 * w(1, .75 + mid), **legs)


def run(t, T, duty=.17):
    """gallop with two leaps: right hind, left hind, a leap stretched out, left fore, right fore, a leap with all four gathered under a round back"""
    f = t / T; w = lambda k, at: math.cos(math.tau * k * (f - at)); way = duty * T * SPEED["run"]; legs = {}
    for n, at in (("hr", 0), ("hl", .09), ("fl", .46), ("fr", .56)): hind = n[0] == "h"; y, z, tip, fold = stride(f - at, duty, way, .17 if hind else .16, (48, 80, -14) if hind else (42, 95, -20), 0 if hind else 80, carry=.62); legs[n] = (0, y + (-.03 if hind else -.02), z, tip, fold)
    return P(z=-.035 + .024 * w(1, .40) + .018 * w(2, .42), pitch=2 + 8 * w(1, .28), arch=2 + 15 * w(1, .92), n1=30 - 7 * w(1, .30), n2=34 - 9 * w(1, .34), h=16 - 6 * w(1, .40), roll=1.5 * w(1, .1), earl=34, earr=34, tail=-3 + 5 * w(1, .75), flow=1, curl=2 * w(1, .98), tails=2 * w(1, .3), **legs)


def idle(t, T):
    """stands, breathes, looks to its left and back, pricks its ears"""
    a = math.tau * t / T; f = t / T; look = float(flow(f, (0, 0), (.16, 0), (.27, 1), (.58, 1), (.72, 0), (1, 0), loop=True)); ear = lambda *at: sum(float(flow(f, (0, 0), (s, 0), (s + .018, 1), (s + .045, 0), (1, 0))) for s in at)
    return P(z=-.010 + .002 * math.cos(3 * a), x=.007 * math.sin(a), roll=-1.2 * math.sin(a), pitch=.5 * math.cos(3 * a - .5), bend=2 * math.sin(a) + 4 * look, n1=2 + 1.2 * math.cos(3 * a - .7) + 3 * look, n2=3 + 1.4 * math.cos(3 * a - 1), h=4 + 1.6 * math.cos(3 * a - 1.4) + 3 * look, ns=34 * look - 3 * math.sin(a), hs=12 * look, ht=-6 * look,
             earl=22 * ear(.42, .49), earr=22 * ear(.82), turnl=14 * look, turnr=-10 * look, tail=-38 + 2 * math.sin(3 * a), flow=.70, tails=7 * math.sin(a - .6))


REST = {"hl": ((.115, -.02, .172), (.125, .064, .036), (.138, -.05, .030), (.146, -.105, .010))}  # stifle, hock, paw and toes of a hind leg that is folded under the body


def folded(p, v, spots, share=1.0):
    """a pose in which some legs lie: their joints one after the other at `spots`, for the left side"""
    pose(p, v)
    for n, at in spots.items(): LEGS[n].lay(p, [np.array(q) * ((-1 if n[1] == "r" else 1), 1, 1) for q in at], share=share)


def sit(t, T):
    """sits upright, the tail laid round its right side: it breathes, looks round, tips its head at something, and the end of the tail beats"""
    a = math.tau * t / T; f = t / T; w = lambda k, late=0.0: math.cos(k * a - late); K = lambda *ks: float(flow(f, *ks, loop=True)); look = K((0, 0), (.10, 0), (.19, 1), (.36, 1), (.46, -.8), (.62, -.8), (.72, 0), (1, 0)); tip = K((0, 0), (.21, 0), (.26, 1), (.34, 1), (.40, 0), (1, 0)); ear = lambda *at: sum(float(flow(f, (0, 0), (s, 0), (s + .012, 1), (s + .03, 0), (1, 0))) for s in at)
    beat = sum(float(flow(f, (0, 0), (s, 0), (s + .035, -1), (s + .085, .5), (s + .14, 0), (1, 0))) for s in (.40, .74))
    return P(y=.100, z=-.262, pitch=46 + .8 * w(4), arch=11, bend=3 * look, n1=-14 + 1.2 * w(4, .6), n2=-2 + 1.2 * w(4, .9), h=5 + 1.2 * w(4, 1.2) + 3 * tip, ns=30 * look, hs=12 * look, ht=16 * tip - 3 * look, earl=24 * ear(.52, .565), earr=24 * ear(.86), turnl=10 * max(look, 0), turnr=10 * min(look, 0),
             tail=2, flow=1, curl=-3.4, wrap=1, tails=1.5 * w(1) + 5 * beat, fl=(-.028, .118, 0, 0, 0), fr=(.028, .118, 0, 0, 0))


CAUGHT = (.205, .375, .030)  # the toes of the left hind paw while it is held
FLAT = {"fl": ((.108, -.205, .034), (.104, -.42, .030), (.110, -1.2, -.02), (.118, -1.2, -.15)), "fr": ((.112, -.215, .034), (.090, -.41, .030), (.060, -1.2, -.02), (.050, -1.2, -.15)), "hr": ((.150, -.085, .060), (.185, .045, .030), (.165, -.065, .026), (.150, -.12, .010))}  # where elbow and wrist of the forelegs lie and their paws point, stifle, hock, paw and toes of the hind leg on which it lies


def trapped(p, t, T):
    """lies on its right haunch, the left hind leg stretched out behind it to what holds the paw. It rests with its head on its paws, looks round at the leg, pulls twice with ears laid back, gives up and sinks down again"""
    a = math.tau * t / T; w = lambda k, late=0.0: math.cos(k * a - late); lie = dict(z=-.276, x=-.02, roll=-15, twist=20, fl=(.014, -.245, 0, 0, 0), fr=(-.004, -.225, 0, 0, 0))
    v = flow(t, (0, P(**lie, n1=34, n2=52, h=24, ns=-6, earl=26, earr=26)), (1.0, P(**lie, n1=34, n2=52, h=24, ns=-6, earl=24, earr=24)), (1.65, P(**{**lie, "z": -.271}, pitch=3, n1=8, n2=12, h=14, ns=62, hs=26, ht=-10, bend=14, earl=2, earr=6, turnl=26)), (2.35, P(**{**lie, "z": -.271}, pitch=3, n1=8, n2=13, h=20, ns=66, hs=28, ht=-12, bend=14, earl=4, earr=8, turnl=30)),
             (2.75, P(**{**lie, "z": -.255, "y": -.045}, pitch=9, n1=4, n2=4, h=6, ns=12, earl=46, earr=46, arch=-3)), (2.98, P(**{**lie, "z": -.268, "y": -.018}, pitch=7, n1=14, n2=20, h=16, ns=14, earl=50, earr=50)), (3.25, P(**{**lie, "z": -.246, "y": -.056}, pitch=12, n1=-2, n2=-6, h=-4, ns=8, ht=8, earl=52, earr=52, arch=-4)), (3.45, P(**{**lie, "z": -.250, "y": -.052}, pitch=11, n1=2, n2=0, h=2, ns=4, ht=-6, earl=52, earr=52, arch=-4)),
             (4.10, P(**{**lie, "z": -.273, "y": -.004}, pitch=1, n1=26, n2=38, h=24, ns=-4, earl=40, earr=40)), (4.70, P(**lie, n1=35, n2=54, h=25, ns=-7, earl=30, earr=30)), (T, P(**lie, n1=34, n2=52, h=24, ns=-6, earl=26, earr=26)), loop=True)
    pose(p, v + P(z=.0035 * w(12), pitch=.6 * w(12, .4), n1=.8 * w(12, .8), tail=-7, flow=1, tails=11 + 2 * w(1), curl=-1)); down = float(flow(t, (0, 1), (2.35, 1), (2.75, 0), (3.50, 0), (4.10, 1), (T, 1), loop=True))
    for n, at in FLAT.items(): LEGS[n].lay(p, [np.array(q) * ((-1 if n[1] == "r" else 1), 1, 1) for q in at], share=down if n[0] == "f" else 1)
    LEGS["hl"].put(p, CAUGHT, tip=138)


CLIPS = {"idle": (4.0, True, lambda p, t, T: pose(p, idle(t, T))), "sit": (6.0, True, lambda p, t, T: folded(p, sit(t, T), {"hl": REST["hl"], "hr": REST["hl"]})), "walk": (20 / 30, True, lambda p, t, T: pose(p, walk(t, T), PATH)), "run": (.5, True, lambda p, t, T: pose(p, run(t, T), PATH)), "trapped": (6.0, True, trapped)}
CLIPS = alive(BONES, CLIPS, [Strand(tuple(f"tail{i}" for i in range(1, 7)), (5.0, 3.4), .85, .3, .8, floor=.06, most=24), Strand(("ear_l",), (7, 7), .3, .2, .4, most=20), Strand(("ear_r",), (7, 7), .3, .2, .4, most=20)], SPEED)


def skin(px, S):
    """the picture's own colours, a little warmer and darker underneath, and short hair on the back and the legs, which the picture leaves smooth"""
    at, way, c = S.at[S.on], S.way[S.on], px[S.on][:, :3].astype(float); y, z = at[:, 1], at[:, 2]; light = c.mean(1); lead = [((0, -.30, .45), (0, .12, .45))] + [(a, b) for n, _, a, b in BONES if n[:4] in ("arm_", "fore", "shin", "thig", "shan", "rear", "tail")]
    body = fade(y, -.36, -.24) * fade(y, .20, .12) * fade(light, .35, .6); fine, broad = grain(at, S.normal[S.face[S.on]], lead, (.008, .026), reach=.07); hair = body * (.55 * fade(-fine, -.2, 1.6) + .45 * fade(-broad, .0, 1.8)); under = fade(-way[:, 2], .0, .9) * fade(light, .2, .5)
    c = c * (1 - (.20 * hair + .16 * under)[:, None] * (.85, 1, 1.22)) * (1 - (np.array([0, .01, .03]) + (1 - light)[:, None] * np.array([0, .06, .18]))); out = np.dstack([px[..., :3], np.ones(px.shape[:2])]).astype(float); out[S.on] = np.column_stack([np.clip(c, .012, 1), np.ones(len(c))]); return S.bleed(out).astype(np.float32)


PAINT = lambda px, me: skin(px, Skin.of(me, len(px)))
