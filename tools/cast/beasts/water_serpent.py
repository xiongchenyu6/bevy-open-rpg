"""Water serpent: a coil that carries a striking neck."""
import math
from .motion import coil, keys, np, snap, wave

HEIGHT = 1.55
SMOOTH = 10
MOUTH = dict(at=(-.1, -1.0, 1.098), hinge=(-.145, -.80, 1.10), forward=(.29, -.96, 0), chin=.075, half=.17, tooth=.026, fade=.07)
GLOW = [dict(at=(-.22, -.80, 1.17), radius=.14, colour=(.35, .92, .92), near=.42), dict(at=(-.02, -.76, 1.17), radius=.14, colour=(.35, .92, .92), near=.42)]
BONES = [("root", None, (0, 0, 0), (0, 0, .2))] + coil((.02, .08), (.60, .80), .26, 9, 215, -330) + [
    ("neck1", "root", (-.40, -.66, .28), (-.33, -.74, .52)), ("neck2", "neck1", (-.33, -.74, .52), (-.25, -.66, .78)), ("neck3", "neck2", (-.25, -.66, .78), (-.20, -.58, 1.04)),
    ("head", "neck3", (-.20, -.58, 1.04), (-.12, -.90, 1.20)), ("jaw", "head", (-.17, -.76, 1.12), (-.09, -1.10, 1.07)), ("frill", "head", (-.20, -.55, 1.18), (-.22, -.30, 1.24))]


def serpent(n1=0, n2=0, n3=0, head=0, jaw=0, side=0, twist=0, tip=0, frill=0):
    """a pose of the neck as one vector, so poses can be blended"""
    return np.array([n1, n2, n3, head, jaw, side, twist, tip, frill], float)


def serpent_pose(p, v, t, sway=1.0, period=2.6, ripple=.012, speed=None):
    n1, n2, n3, head, jaw, side, twist, tip, frill = v; w = lambda lag, k=1: wave(t, period / k, lag) * sway
    p.turn("neck1", n1 + 1.5 * w(.0), side * .4 + 2.5 * w(.1), twist * .2); p.turn("neck2", n2 + 2 * w(.15), side * .35 + 3 * w(.25), twist * .3); p.turn("neck3", n3 - 2 * w(.3), side * .25 - 2.5 * w(.4), twist * .3)
    p.turn("head", head - 1.5 * w(.2), tip - side * .9 - 3 * w(.2), twist * .2 + 2 * w(.5)); p.turn("jaw", jaw + max(0, 1.5 * w(.1))); p.turn("frill", -frill + 3 * w(.6))
    lean = (max(n1, 0) + .6 * max(n2, 0)) / 80  # the first coils follow the neck, so its skin does not have to
    for i, k in enumerate((.17, .10, .04)): p.slide(f"coil{i}", y=-k * lean, z=.25 * k * lean)
    p.slide("coil8", y=-.07 * lean)
    for i in range(9): a = math.tau * (t / (speed or period) - i / 4.5); r = math.radians(215 - 330 * (i + .5) / 9); p.slide(f"coil{i}", math.cos(r) * ripple * math.sin(a), math.sin(r) * ripple * math.sin(a), ripple * .5 * (1 + math.sin(a + 1)))


S_READY = serpent(-16, -8, 26, 2, 5, 0, 0, 0, 8); S_COILED = serpent(-34, -26, 46, 12, 10, 0, 0, 0, 22)


def serpent_strike(p, t, T, reach=1.0, wind=.26, hit=.40, side=0):
    v = keys(t, (0, S_READY), (wind, S_COILED + serpent(side=side, twist=side)), (T, S_READY)) if t < wind else snap(t, (wind, S_COILED + serpent(side=side, twist=side)), (hit, serpent(46, 40, -18, -62 + 18 * (1 - reach), 8, -side * .5, -side, 0, 0)), (hit + .10, serpent(50, 42, -16, -66, 2, -side * .6, -side, 0, 0))) if t < hit + .10 else keys(t, (hit + .10, serpent(50, 42, -16, -66, 2, -side * .6, -side, 0, 0)), (hit + .20, serpent(46, 38, -10, -60, 4, -side * .4, -side)), (T, S_READY))
    v = v + serpent(jaw=float(keys(t, (wind - .1, 0), (hit - .05, 30), (hit + .02, 0)))); serpent_pose(p, v, t, .3, T); p.shift(y=float(keys(t, (0, 0), (wind, .12), (hit, -.34), (hit + .15, -.30), (T, 0))))


CLIPS = {
    "idle": (2.6, 1, lambda p, t, T: serpent_pose(p, serpent(-4, -2, 6), t)),
    "ready": (1.6, 1, lambda p, t, T: serpent_pose(p, S_READY, t, 1.2, T)),
    "strike": (.95, 0, serpent_strike),
    "strike_b": (1.0, 0, lambda p, t, T: serpent_strike(p, t, T, .9, .27, .40, -30)),
    "heavy": (1.45, 0, lambda p, t, T: serpent_strike(p, t, T, .8, .50, .70, 34)),
    "cast": (1.5, 0, lambda p, t, T: (serpent_pose(p, keys(t, (0, S_READY), (.55, serpent(-22, -20, 10, -34, 24, 0, 0, 0, 26)), (.70, serpent(-26, -22, 14, -36, 30, 0, 0, 0, 30)), (.82, serpent(20, 16, 8, -32, 34)), (1.1, serpent(18, 14, 6, -28, 30)), (T, S_READY)) + serpent(tip=5 * math.sin(t * 60) * (t > .8) * (t < 1.15)), t, .3, T), p.shift(y=float(keys(t, (0, 0), (.6, .10), (.82, -.16), (1.1, -.14), (T, 0)))))),
    "charge": (1.2, 1, lambda p, t, T: serpent_pose(p, S_COILED + serpent(jaw=12 + 4 * wave(t, T / 3), tip=1.6 * wave(t, T / 12)), t, .5, T)),
    "guard": (1.6, 1, lambda p, t, T: serpent_pose(p, serpent(30, -44, 40, 8, 0, 10, 24, 0, 26), t, .5, T)),
    "hit": (.60, 0, lambda p, t, T: serpent_pose(p, snap(t, (0, S_READY), (.09, serpent(-40, -28, -8, -30, 18, 16, 12, 14, 0)), (.6, S_READY)) if t < .09 else keys(t, (.09, serpent(-40, -28, -8, -30, 18, 16, 12, 14, 0)), (.24, serpent(-26, -16, 20, -6, 6, 8, 6, 4, 0)), (T, S_READY)), t, .2, T)),
    "stagger": (1.7, 1, lambda p, t, T: serpent_pose(p, serpent(26 + 7 * wave(t, T), 30 + 6 * wave(t, T, .2), 16, 22 + 8 * wave(t, T, .4), 10, 16 * wave(t, T, .25), 10 * wave(t, T, .5), 8 * wave(t, T, .1), 0), t, .3, T)),
    "fall": (1.5, 0, lambda p, t, T: serpent_pose(p, keys(t, (0, S_READY), (.22, serpent(-34, -30, -14, -34, 34, -10, 0, -10, 20)), (.50, serpent(-20, -18, 0, -20, 26, 20, 10, 10)), (.92, serpent(58, 42, 3, -76, 12, 26, 14, 24)), (1.04, serpent(54, 39, 2, -76, 16, 25, 14, 22)), (1.2, serpent(59, 43, 3, -77, 10, 27, 14, 26)), (T, serpent(59, 43, 3, -77, 10, 27, 14, 26))), t, .3 * max(0, 1 - t / .8), T, ripple=.012 * max(0, 1 - t / 1.2))),
    "walk": (1.0, 1, lambda p, t, T: (serpent_pose(p, serpent(14, 4, 4, -20, 0, 0, 0, 0, 0) + serpent(side=7 * wave(t, T), twist=9 * wave(t, T, .2)), t, .4, T, ripple=.05, speed=T), p.shift(x=.05 * wave(t, T), z=.015 * wave(t, T / 2)))),
    "run": (.7, 1, lambda p, t, T: (serpent_pose(p, serpent(30, 12, 2, -40, 6, 0, 0, 0, 0) + serpent(side=8 * wave(t, T), twist=10 * wave(t, T, .2)), t, .4, T, ripple=.06, speed=T), p.shift(x=.06 * wave(t, T), z=.02 * wave(t, T / 2)))),
    "roar": (1.9, 0, lambda p, t, T: serpent_pose(p, keys(t, (0, S_READY), (.45, S_COILED), (.75, serpent(-6, -4, -4, -26, 36, 0, 0, 0, 34)), (1.45, serpent(-4, -4, -6, -24, 34, 0, 0, 0, 34)), (T, S_READY)) + serpent(twist=9 * math.sin(t * 14), tip=5 * math.sin(t * 34)) * float(keys(t, (.6, 0), (.8, 1), (1.4, 1), (1.6, 0))), t, .3, T)),
}
