"""What the creatures' skeletons and moves are written with."""
import math, numpy as np


def turn(x=0, y=0, z=0):
    """degrees about the model's axes: x nods (positive: a forward-pointing part goes down), y tips sideways, z turns left"""
    x, y, z = np.radians([x, y, z]); c, s = math.cos, math.sin
    X = np.array([[1, 0, 0], [0, c(x), -s(x)], [0, s(x), c(x)]]); Y = np.array([[c(y), 0, s(y)], [0, 1, 0], [-s(y), 0, c(y)]]); Z = np.array([[c(z), -s(z), 0], [s(z), c(z), 0], [0, 0, 1]])
    return Z @ Y @ X


def arc(a, b):
    a, b = a / np.linalg.norm(a), b / np.linalg.norm(b); v, c = np.cross(a, b), float(a @ b)
    if c < -.9999: return -np.eye(3)
    K = np.array([[0, -v[2], v[1]], [v[2], 0, -v[0]], [-v[1], v[0], 0]]); return np.eye(3) + K + K @ K / (1 + c)


def keys(t, *ks):
    """value at t of (time, value) keys, easing in and out of each"""
    ks = [(a, np.asarray(b, float)) for a, b in ks]
    if t <= ks[0][0]: return ks[0][1]
    for (a, va), (b, vb) in zip(ks, ks[1:]):
        if t <= b: u = (t - a) / (b - a); return va + (vb - va) * (u * u * (3 - 2 * u))
    return ks[-1][1]


def snap(t, *ks):
    """like keys, but every move bursts out and settles: blows"""
    ks = [(a, np.asarray(b, float)) for a, b in ks]
    if t <= ks[0][0]: return ks[0][1]
    for (a, va), (b, vb) in zip(ks, ks[1:]):
        if t <= b: return va + (vb - va) * (1 - (1 - (t - a) / (b - a)) ** 3)
    return ks[-1][1]


def wave(t, period, lag=0.0): return math.sin(math.tau * (t / period - lag))


class Rig:
    def __init__(self, bones):
        self.names, self.P, self.H, self.T = [], {}, {}, {}
        for n, p, h, t in bones: self.names.append(n); self.P[n] = p; self.H[n] = np.array(h, float); self.T[n] = np.array(t, float)


class Pose:
    """turns per bone in the frame of its parent; feet can be nailed to the ground"""
    def __init__(self, rig): self.rig, self.local, self.move, self.size, self.slid, self.feet = rig, {n: np.eye(3) for n in rig.names}, np.zeros(3), {}, {}, []
    def turn(self, n, x=0, y=0, z=0): self.local[n] = turn(x, y, z) @ self.local[n]
    def shift(self, x=0, y=0, z=0): self.move = self.move + [x, y, z]
    def slide(self, n, x=0, y=0, z=0): self.slid[n] = self.slid.get(n, np.zeros(3)) + [x, y, z]
    def foot(self, chain, x=0, y=0, z=0, tip=0): self.feet.append((chain, np.array([x, y, z], float), tip))

    def solve(self):
        R = self.rig; at, G = {}, {}
        def place(n):
            p = R.P[n]; at[n] = R.H[n] + self.move if p is None else at[p] + G[p] @ (R.H[n] - R.H[p] + self.slid.get(n, 0)); G[n] = self.local[n] if p is None else G[p] @ self.local[n]
        legs = {c[0]: (c, o, tip) for c, o, tip in self.feet}; done = set()
        for n in R.names:
            if n in done: continue
            place(n)
            if n not in legs: continue
            (hip, knee, foot), off, tip = legs[n]; p = R.P[hip]; h, goal = at[hip], R.H[foot] + off; a, b = np.linalg.norm(R.H[knee] - R.H[hip]), np.linalg.norm(R.H[foot] - R.H[knee])
            d = goal - h; L = min(np.linalg.norm(d), (a + b) * .999); d = d / np.linalg.norm(d); u = (a * a - b * b + L * L) / (2 * L); e = math.sqrt(max(a * a - u * u, 0)); pole = G[p] @ (R.H[knee] - (R.H[hip] + R.H[foot]) / 2); pole = pole - d * (pole @ d)
            if np.linalg.norm(pole) < 1e-4: pole = np.array([0, -1, 0.]) - d * -d[1]
            k = h + d * u + pole / np.linalg.norm(pole) * e
            G[hip] = arc(G[p] @ (R.H[knee] - R.H[hip]), k - h) @ G[p]; at[knee] = k; G[knee] = arc(G[hip] @ (R.H[foot] - R.H[knee]), h + d * L - k) @ G[hip]; at[foot] = h + d * L; G[foot] = turn(x=tip)
            self.local[hip], self.local[knee], self.local[foot] = G[p].T @ G[hip], G[hip].T @ G[knee], G[knee].T @ G[foot]; done |= {knee, foot}


def coil(centre, radii, z, n, start, sweep):
    """bones lying along an ellipse, all children of the root"""
    at = lambda a: (centre[0] + radii[0] * math.cos(math.radians(a)), centre[1] + radii[1] * math.sin(math.radians(a)), z)
    return [(f"coil{i}", "root", at(start + sweep * i / n), at(start + sweep * (i + 1) / n)) for i in range(n)]
