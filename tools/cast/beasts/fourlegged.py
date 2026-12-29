"""What creatures on four legs share: keys that flow, legs that bend at the right joints, gaits, and hair, tails and plants that follow late."""
import bisect, json, math, os
from .chains import unwrap
from .motion import Pose, Rig, arc, np, turn
from .winged import unfolded


def flow(t, *ks, loop=False):
    """value at t of keys (time, value) on one curve that does not stop at every key: it rests at both ends and where the value turns round.
    (time, value, k) is reached at k times the mean speed and stopped there: a hoof that hits the ground (2 is a free fall)."""
    at = [k[0] for k in ks]; i = min(max(bisect.bisect_right(at, t) - 1, 0), len(ks) - 2); V = lambda j: np.asarray(ks[j][1], float); n = len(ks)
    if t <= at[0] and not loop: return V(0)
    if t >= at[-1]: return V(-1)

    def slope(j, side):
        """side 0: arriving at key j, 1: leaving it"""
        if len(ks[j]) > 2: return 0 * V(j) if side else ks[j][2] * (V(j) - V(j - 1)) / (at[j] - at[j - 1])
        a, b, c = (n - 2, j, 1) if loop and j in (0, n - 1) else (j - 1, j, j + 1)
        if a < 0 or c >= n: return 0 * V(j)
        h, k = (at[-1] - at[a], at[1] - at[0]) if loop and j in (0, n - 1) else (at[b] - at[a], at[c] - at[b]); d, e = (V(b) - V(a)) / h, (V(c) - V(b)) / k; same = d * e > 0; d, e = np.where(same, d, 1), np.where(same, e, 1)
        return np.where(same, 3 * (h + k) / ((2 * k + h) / d + (k + 2 * h) / e), 0)
    h = at[i + 1] - at[i]; u = (t - at[i]) / h; m, q = slope(i, 1), slope(i + 1, 0)
    return V(i) * (1 + 2 * u) * (1 - u) ** 2 + V(i + 1) * u * u * (3 - 2 * u) + h * m * u * (1 - u) ** 2 - h * q * u * u * (1 - u)


def ring(t, start, hz, fade): return math.exp(-(t - start) / fade) * math.sin(math.tau * hz * (t - start)) if t > start else 0.0


def ease(u): u = min(max(u, 0.0), 1.0); return u * u * (3 - 2 * u)


def world(p, n):
    """where bone n is and how it is turned, as far as the pose is written"""
    R = p.rig; q = R.P[n]
    if q is None: return R.H[n] + p.move, p.local[n]
    at, G = world(p, q); return at + G @ (R.H[n] - R.H[q] + p.slid.get(n, 0)), G @ p.local[n]


class Leg:
    """`bones` from the body down: upper, lower, (shin,) foot. `sole` is the line from toe to heel. Forelegs fold at the knee when asked to; in hind legs stifle and hock
    fold together, as the tendons of a horse make them. `blade` is a shoulder blade that swings with the leg by `share`."""
    def __init__(self, bones, sole, hind=False, blade=None, share=.3): self.bones, self.sole, self.hind, self.blade, self.share = bones, np.array(sole, float), hind, blade, share

    def shoulder(self, p, goal, rest, lift=0):
        """where the leg hangs on the body while it reaches for `goal`, which is at `rest` when it stands: the shoulder blade slides up by `lift` and swings with the leg"""
        R = p.rig; top = self.blade or self.bones[0]; at, G = world(p, R.P[top]); H = R.H[self.bones[0]]
        if not self.blade: return at + G @ (H - R.H[R.P[top]] + p.slid.get(top, 0)), G
        q = R.H[top]; p.slid[top] = np.array([0, .5 * lift, lift]); s = at + G @ (q - R.H[R.P[top]] + p.slid[top]); a, b = G.T @ (goal - s), rest - q
        p.local[top] = turn(x=self.share * math.degrees(math.remainder(math.atan2(a[1], -a[2]) - math.atan2(b[1], -b[2]), math.tau))); at, G = world(p, top); return at + G @ (H - q), G

    def kneel(self, p, spot, cannon=0, tip=0, out=0, lift=0, share=1):
        """puts the knee of a foreleg to `spot` instead of the sole: to lift it and to kneel on it. The cannon points `cannon` degrees backwards from hanging down, the toe `tip` degrees down; `out` turns the elbow away
        from the ribs, `share` is how far the leg goes there from the pose that it has already. Returns the metres that the leg is too short."""
        R = p.rig; arm, fore, shin, hoof = self.bones; own = [n for n in (self.blade, *self.bones) if n]; was = {n: p.local[n] for n in own}, p.slid.get(self.blade); H = [R.H[b] for b in self.bones]; goal = np.asarray(spot, float); h, G = self.shoulder(p, goal, H[2], lift); side = math.copysign(1, H[0][0])
        # shoulder, elbow and knee in the plane of the leg, angles from the line shoulder-knee: rest first
        unit = lambda v: v / np.linalg.norm(v); frame = lambda d, x: (lambda x: np.stack([x, d, np.cross(x, d)], 1))(unit(x - d * (x @ d))); F0 = frame(unit(H[2] - H[0]), np.array([1., 0, 0])); seg = [F0.T @ (b - a) for a, b in zip(H, H[1:3])]; (la, lb), (a0, b0) = [math.hypot(s[1], s[2]) for s in seg], [math.atan2(s[2], s[1]) for s in seg]
        d = goal - h; D = np.linalg.norm(d); d = d / D; L = min(max(D, abs(la - lb) * 1.05), (la + lb) * .999); a = math.copysign(math.acos((la * la + L * L - lb * lb) / (2 * la * L)), a0); b = -math.copysign(math.acos((lb * lb + L * L - la * la) / (2 * lb * L)), a0)
        T = frame(d, about(d, math.radians(side * out)) @ G[:, 0]) @ F0.T; axis = F0[:, 0]; head = turn(z=math.degrees(math.atan2(-G[0, 1], G[1, 1]))); last = G
        high = (h + d * L + head @ turn(x=cannon) @ (H[3] - H[2]))[2]; toe = self.sole[0] - H[3]; long, down = math.hypot(toe[1], toe[2]), math.degrees(math.atan2(-toe[2], -toe[1]))  # the toe drags along the ground instead of entering it
        if high < long * math.sin(math.radians(down + tip)): flat = math.degrees(math.asin(max(high, 0) / long)); tip = (flat if down + tip < 90 else 180 - flat) - down
        for n, Q in ((arm, T @ about(axis, a - a0)), (fore, T @ about(axis, b - b0)), (shin, head @ turn(x=cannon)), (hoof, head @ turn(x=tip))): p.local[n] = last.T @ Q; last = Q
        if share < 1:
            for n in own: p.local[n] = mix(was[0][n], p.local[n], share)
            if self.blade: p.slid[self.blade] = p.slid[self.blade] * share + (0 if was[1] is None else was[1]) * (1 - share)
        return max(0., D - (la + lb) * .999)

    def deep(self, p, radii, wide=.07):
        """metres that the leg is in the ground: a joint nearer to it than its radius, from the second bone on, or an edge of the sole, which is twice `wide`, below it"""
        a, F = world(p, self.bones[-1]); return max([r - world(p, b)[0][2] for b, r in zip(self.bones[1:], radii)] + [wide * abs(F[2, 0]) - (a + F @ (e - p.rig.H[self.bones[-1]]))[2] for e in self.sole])

    def lay(self, p, spots, sole=(0, 0, -1), share=1):
        """points the bones of the leg one after the other at `spots`, the last one with its toe, the sole looking to `sole`; `share`: how far its joints are on their way there. A bone that has to turn round swings sideways over the ground"""
        H, toe = [p.rig.H[b] for b in self.bones], self.sole[0]; now = [world(p, b) for b in self.bones]; ends = [a for a, _ in now[1:]] + [now[-1][0] + now[-1][1] @ (toe - H[-1])]; flat = now[-1][1] @ [0, 0, -1.]; h, last = now[0][0], world(p, p.rig.P[self.bones[0]])[1]; want = flat + (np.array(sole, float) - flat) * share
        for n, a, b, end, goal, (start, G) in zip(self.bones, H, [*H[1:], toe], ends, spots, now):
            d = end + (np.asarray(goal, float) - end) * share - h; long = np.linalg.norm(b - a); low = d[2] / long; way = lambda v: math.atan2(v[1], v[0]); was = way(end - start); round_ = math.remainder(way(goal - h) - was, math.tau)
            if abs(round_) > 1.7: d[:2] = np.array([math.cos(was + round_ * share), math.sin(was + round_ * share)]) * math.sqrt(max(long * long - d[2] ** 2, 1e-6))
            d = d / np.linalg.norm(d)
            if d[2] < low < 1: d[:2] *= math.sqrt((1 - low * low) / max(1 - d[2] ** 2, 1e-9)); d[2] = low  # no joint comes lower than its place
            Q = mix(arc(G @ (b - a), d) @ G, arc(last @ (b - a), d) @ last, share)
            if b is toe: have = Q @ [0, 0, -1.]; Q = about(d, math.atan2(d @ np.cross(have, want), have @ want - (have @ d) * (want @ d))) @ Q
            h = h + Q @ (b - a); p.local[n] = last.T @ Q; last = Q

    def put(self, p, spot, tip=0, fold=0, yaw=0, roll=0, loose=0, bend=0, lift=0):
        """middle of the sole to `spot`, its toe down by `tip` degrees. `loose` lets the foot hang from the leg, `spot` is then where its joint goes. `bend` pushes the knee out sideways, `lift` slides the shoulder blade up along the ribs. Returns the metres that the leg is too short."""
        R = p.rig; *leg, foot = self.bones; H = [R.H[b] for b in self.bones]; toe, heel = self.sole; pivot = toe if tip > 0 else heel; F = turn(x=tip, y=roll, z=yaw); flat = turn(z=yaw)
        goal = np.asarray(spot, float) + (1 - loose) * (flat @ (pivot - (toe + heel) / 2) + F @ (H[-1] - pivot)); h, G = self.shoulder(p, goal, H[-1], lift)
        # in the plane of the leg, angles from the line hip-foot: rest first
        frame = lambda d, x: (lambda d, x: np.stack([x, d, np.cross(x, d)], 1))(d, (lambda v: v / np.linalg.norm(v))(x - d * (x @ d)))
        d0 = H[-1] - H[0]; F0 = frame(d0 / np.linalg.norm(d0), np.array([1., 0, 0])); seg = [F0.T @ (b - a) for a, b in zip(H, H[1:])]; ln = [math.hypot(s[1], s[2]) for s in seg]; an = [math.atan2(s[2], s[1]) for s in seg]
        d = goal - h; D = np.linalg.norm(d); d = d / D; pol = lambda r, a: r * complex(math.cos(a), math.sin(a)); f = math.radians(fold)
        if self.hind and len(leg) == 3:
            c = an[2] - an[0] - f; M = ln[0] + pol(ln[2], c); side = math.copysign(1, math.remainder(an[1] - an[0] - np.angle(ln[0] + pol(ln[2], an[2] - an[0])), math.tau)); r = abs(M); most = (r + ln[1]) * .9995; L = min(max(D, abs(r - ln[1]) * 1.01), most)
            b = np.angle(M) + side * math.acos((L * L - r * r - ln[1] ** 2) / (2 * r * ln[1])); a = -np.angle(M + pol(ln[1], b)); new = [a, a + b, a + c]
        else:
            low = ln[1] + (pol(ln[2], an[2] - an[1] + f) if len(leg) == 3 else 0); r = abs(low); most = (ln[0] + r) * .9995; L = min(max(D, abs(ln[0] - r) * 1.01), most)
            a = math.copysign(math.acos((ln[0] ** 2 + L * L - r * r) / (2 * ln[0] * L)), an[0]); b = np.angle(L - pol(ln[0], a)) - np.angle(low); new = [a, b, b + (an[2] - an[1] if len(leg) == 3 else 0) + f]
        x = G @ (turn(y=bend) @ np.array([1., 0, 0])) if bend else G[:, 0]; T = frame(d, x) @ F0.T; axis = F0[:, 0]; last = G
        for n, a, b in zip(leg, an, new): Q = T @ about(axis, b - a); p.local[n] = last.T @ Q; last = Q
        if loose: F = mix(F, last @ turn(x=tip), loose)
        p.local[foot] = last.T @ F; return max(0., D - most)


def about(axis, a): K = np.array([[0, -axis[2], axis[1]], [axis[2], 0, -axis[0]], [-axis[1], axis[0], 0]]); return np.eye(3) + math.sin(a) * K + (1 - math.cos(a)) * K @ K


def vec(R):
    """turn matrix as axis times angle"""
    a = math.acos(min(max((np.trace(R) - 1) / 2, -1), 1)); v = np.array([R[2, 1] - R[1, 2], R[0, 2] - R[2, 0], R[1, 0] - R[0, 1]]); s = np.linalg.norm(v)
    return v * (a / s if s > 1e-9 else 0)


def mix(A, B, k): v = vec(A.T @ B); a = np.linalg.norm(v); return A @ about(v / a, a * k) if a > 1e-9 else A


def stride(ph, duty, way, lift, roll=(35, 70, -12), fold=0, late=.78, carry=.8):
    """one leg's way through a stride at phase ph: (y, z, tip, fold). `duty` of it on the ground, moving back by `way` at the creature's own speed; the heel leaves the ground after `late` of that.
    `roll` is the tip of the hoof when it leaves the ground, highest in the air, and before it lands."""
    ph %= 1.0
    if ph < duty: u = ph / duty; return way * (u - .5), 0.0, roll[0] * ease((u - late) / (1 - late)) ** 1.5, 0.0
    s = (ph - duty) / (1 - duty); m = carry * way / duty * (1 - duty); y = way / 2 * (1 - 2 * s * s * (3 - 2 * s)) + m * s * (1 - s) * (1 - 2 * s)
    return y, lift * math.sin(math.pi * s ** .75), float(flow(s, (0, roll[0]), (.28, roll[1]), (.62, .3 * roll[1]), (.88, roll[2]), (1, 0))), fold * float(flow(s, (0, 0), (.38, 1), (.80, .12), (1, 0)))


class Strand:
    """a chain of bones that hangs on the body. `hz` is how fast root and tip swing by themselves, `damp` 1 is dead, `weight` how much gravity pulls when the body leans, `air` how much the wind of its own speed carries it,
    `floor` the radius that keeps it above the ground, `most` the degrees that a joint gives way, `round` balls of the body (bone, centre, radius) that it cannot enter, `gap` how near it may come to them at most (nothing: no nearer than in rest), `hang` how far it hangs down as in rest however the body is tilted (1), instead of being tilted with it (0).
    `limp`: {clip: (from, to, floor)}, the time in which it loses its own form and only falls, and stays where it comes to lie."""
    def __init__(self, bones, hz=(3, 1.5), damp=.35, weight=.6, air=1.0, floor=.03, most=50, round=(), gap=9, hang=0, limp={}): self.bones, self.hz, self.damp, self.weight, self.air, self.floor, self.most, self.round, self.gap, self.hang, self.limp = bones, hz, damp, weight, air, floor, math.radians(most), round, gap, hang, limp


STEPS, FPS, PARTS = 5, 30, (.4, .7, 1)


def outward(p, C, r): e = p - C; far = np.linalg.norm(e, axis=1); w = np.exp((r - far - (r - far).max()) / .04); return (e / far[:, None] * w[:, None]).sum(0) / w.sum(), (far - r).min()  # from a body of balls to a point beside it, and how far that is


def lie(N, a, rest, flat, C, r):
    """turns a bone about its own length, so that hair which lies flat on the body in rest does so in every pose"""
    axis = N @ rest / np.linalg.norm(rest); want, gap = outward(a + .6 * N @ rest, C, r); have = N @ flat; return about(axis, math.atan2(axis @ np.cross(have, want), have @ want - (have @ axis) * (want @ axis)) * (1 - ease((gap - .06) / .14))) @ N


def swing(R, strand, body, own, wind, balls, start=None, laps=1, limp=None):
    """lets a strand follow `body` (place and turn of the bone it hangs on, per step), its own turns and `balls` in its way; `limp`: per step how far it has lost its form, and the floor then; returns its bones' turns per step and the last state"""
    B = strand.bones; n = len(B); root = R.P[B[0]]; off = R.H[B[0]] - R.H[root]; rest = [R.T[b] - R.H[b] for b in B]; k = [(math.tau * (strand.hz[0] + (strand.hz[1] - strand.hz[0]) * i / max(n - 1, 1))) ** 2 for i in range(n)]
    if strand.round: still = np.array([c for _, c, _ in strand.round]), np.array([r for *_, r in strand.round]); flat = [outward(R.H[b] + .6 * r, *still)[0] for b, r in zip(B, rest)]; near = [[min(max(outward(R.H[b] + u * r, *still)[1] - .01, 0), strand.gap) for u in PARTS] for b, r in zip(B, rest)]
    down, dt, out = np.array([0, 0, -9.81 * strand.weight]), 1 / FPS / STEPS, None; x, v = start if start else (None, None)
    for _ in range(laps):
        out = []
        for step, ((at, G), locals_, hard) in enumerate(zip(body, own, balls)):
            slack, low = limp[step] if limp else (0, strand.floor); fall = down * (1 + slack * (1 / strand.weight - 1)); a = at + G @ off; Q, turns = G, []; plumb = turn(z=math.degrees(math.atan2(-G[0, 1], G[1, 1]))); hang = strand.hang * (1 - ease((abs(G[2, 0]) - .4) / .5))  # hair lies on a body that lies on its side
            if x is None: x, v = np.zeros((n, 3)), np.zeros((n, 3)); fresh = True
            else: fresh = False
            for i in range(n):
                T = mix(Q @ locals_[i], plumb, hang); g = a + T @ rest[i]
                if fresh: x[i] = g
                f = k[i] * (1 - .94 * slack) * (g - x[i]) - 2 * strand.damp * math.sqrt(k[i]) * (1 - .6 * slack) * v[i] + fall - G @ down * (1 - slack) + strand.air * wind; v[i] += f * dt; y = x[i] + v[i] * dt
                for part, room in zip(PARTS, near[i]) if hard else ():  # no part of a bone comes nearer to the body than in rest: its hair has a thickness
                    e = a + (y - a) * part - hard[0]; far = np.linalg.norm(e, axis=1); u = (hard[1] - far).argmax(); y = y + e[u] * (max((hard[1][u] + room) / far[u] - 1, 0) / part)
                if y[2] <= low: y = np.array([*(x[i, :2] + (y[:2] - x[i, :2]) * (1 - .15 * slack)), low])  # what lies on the ground rubs on it
                N = arc(T @ rest[i], y - a); bow = vec(N); by = np.linalg.norm(bow); most = strand.most * (1 + slack); N = (about(bow / by, most) if by > most else N) @ T; y = a + N @ rest[i]; N = lie(N, a, rest[i], flat[i], *hard) if hard and strand.hang else N; v[i] = (y - x[i]) / dt; x[i] = y; turns.append(Q.T @ N); Q, a = N, y
            out.append(turns)
    return out, (x, v)


def alive(bones, clips, strands, speed={}, back=.4):
    """clips with their strands added. Loops swing until they close; the others set out from the first frame of `ready` and come back to it in the last `back` seconds, except the fall, in which they come to rest where they are."""
    R = Rig(bones); store = {}

    def raw(clip, t): p = Pose(R); clips[clip][2](p, t, clips[clip][0]); return p

    def bake(clip):
        if clip in store: return store[clip]
        secs, loop, _ = clips[clip]; N = max(1, round(secs * FPS)); n = N * STEPS; P = [raw(clip, secs * i / n) for i in range(n + 1)]; wind = np.array([0, speed.get(clip, 0), 0.]); out = {}; ends = {}
        for s in strands:
            body = [world(p, R.P[s.bones[0]]) for p in P]; own = [[p.local[b] for b in s.bones] for p in P]; key = s.bones[0]; balls = [s.round and (np.array([(lambda at, G: at + G @ (np.array(c) - R.H[b]))(*world(p, b)) for b, c, _ in s.round]), np.array([r for *_, r in s.round])) for p in P]
            if loop:
                turns, state = swing(R, s, body[:-1], own[:-1], wind, balls, laps=max(3, math.ceil(5 / secs))); again, _ = swing(R, s, body[:1], own[:1], wind, balls, state); turns.append(again[0]); gap = [vec(a.T @ b) for a, b in zip(turns[-1], turns[0])]
                turns = [[m @ about(g / max(np.linalg.norm(g), 1e-12), np.linalg.norm(g) * ease(i / n)) for m, g in zip(row, gap)] for i, row in enumerate(turns)]
            else:
                state = tuple(np.copy(a) for a in bake("ready")[1][key]); fall = s.limp.get(clip); limp = fall and [(u := float(fade(np.array(secs * i / n), *fall[:2])), s.floor + (fall[2] - s.floor) * u) for i in range(n + 1)]; turns, state = swing(R, s, body, own, wind, balls, state, limp=limp); first = [bake("ready")[0][b][0] for b in s.bones]; rest = turns[-1] if clip == "fall" else first
                turns = [[mix(g, mix(m, h, ease((secs * i / n - secs + back) / back)), ease(secs * i / n / .15)) for g, m, h in zip(first, row, rest)] for i, row in enumerate(turns)]
            ends[key] = state
            for j, b in enumerate(s.bones): out[b] = [turns[i * STEPS][j] for i in range(N + 1)]
        store[clip] = out, ends; return store[clip]

    def play(clip):
        def pose(p, t, T):
            out, _ = bake(clip); clips[clip][2](p, t, T); f = t / T * (len(next(iter(out.values()))) - 1); i = min(int(f + 1e-6), int(len(next(iter(out.values()))) - 1)); u = f - i
            for b, rows in out.items(): p.local[b] = rows[i] if u < 1e-4 or i + 1 >= len(rows) else mix(rows[i], rows[i + 1], u)
        return pose
    return {c: (secs, loop, play(c)) for c, (secs, loop, _) in clips.items()}


def painted():
    """colour of every point of the model that is being rigged, and the pairs of points that share an edge (runs inside Blender)"""
    import bpy
    me = bpy.data.objects["Body"].data; im = bpy.data.images["packed"]; N = im.size[0]; px = np.array(im.pixels[:], np.float32).reshape(N, N, 4); uv = np.array([u.uv[:] for u in me.uv_layers.active.data]); at = np.array([l.vertex_index for l in me.loops]); E = np.array([e.vertices[:] for e in me.edges])
    c, k = np.zeros((len(me.vertices), 3)), np.zeros(len(me.vertices)); xy = np.clip((uv * N).astype(int), 0, N - 1); np.add.at(c, at, px[xy[:, 1], xy[:, 0], :3]); np.add.at(k, at, 1); return c / np.maximum(k, 1)[:, None], E


def shades(bm):
    """mean colour of every face in the skin that the model came with (runs inside Blender, in ADD)"""
    import bpy
    me = bpy.context.view_layer.objects.active.data; im = next(n.image for n in me.materials[0].node_tree.nodes if n.type == "TEX_IMAGE" and any(l.to_socket.name == "Base Color" for l in n.outputs[0].links)); w, h = im.size; px = np.empty(w * h * 4, np.float32); im.pixels.foreach_get(px)
    uv = bm.loops.layers.uv.active; t = np.array([[l[uv].uv[:] for l in f.loops] for f in bm.faces]); m = t.mean(1, keepdims=True); t = np.concatenate([t * .55 + m * .45, m], 1) % 1; return px.reshape(h, w, 4)[(t[..., 1] * h).astype(int) % h, (t[..., 0] * w).astype(int) % w, :3].mean(1)


def agree(bm, rounds=6):
    """turns faces round that are wound against their neighbours (one sees through them)"""
    for _ in range(rounds):
        wrong = [f for f in bm.faces if sum((1 if l.link_loop_radial_next.vert == l.vert else -1) for l in f.loops if len(l.edge.link_faces) == 2) > 0]
        for f in wrong: f.normal_flip()
        if not wrong: return


def listed(items, kind):
    """elements of a mesh in the order in which it holds them (`kind`: its verts, edges or faces). A set of them has another order in every run, and with it every run would close holes in its own way"""
    kind.index_update(); return sorted((e for e in items if e.is_valid), key=lambda e: e.index)


def dye(bm, paint, f, colour):
    """colour (as seen on the screen) of a new face; None takes one from the faces around it"""
    uv = bm.loops.layers.uv.active; f.smooth = f.tag = True; near = min((k.face for l in f.loops for k in l.vert.link_loops if k.face is not f), key=lambda g: g.tag, default=f); spot = sum((k[uv].uv for k in near.loops[1:]), near.loops[0][uv].uv.copy()) / len(near.loops)
    for l in f.loops:
        if colour is None: l[uv].uv, l[paint] = spot, near.loops[0][paint]
        else: l[paint] = (*np.array(colour) ** 2.2, 1)


def tidy(bm):
    """what unwrap() cannot lay flat: faces without an area go, of two on the same three points one goes, and where two that share an edge lie back to back the skin is lifted by half a millimetre"""
    import bmesh
    bmesh.ops.dissolve_degenerate(bm, dist=1e-4, edges=list(bm.edges)); bmesh.ops.triangulate(bm, faces=list(bm.faces)); seen, bad, up = {}, set(), 0
    for f in bm.faces:
        k = frozenset(tuple(round(c, 5) for c in v.co) for v in f.verts)
        if f.calc_area() < 1e-8 or len(k) < 3: bad.add(f); continue
        for g in seen.setdefault(k, []):
            own = [v for v in f.verts if v not in g.verts]
            if not own: bad.add(f)
            elif len(own) < 3: own[0].co += f.normal * 5e-4; up += 1
        seen[k].append(f)
    bmesh.ops.delete(bm, geom=list(bad), context="FACES_ONLY"); print("FILLED: %d faces without a place on the texture gone, %d lifted" % (len(bad), up))


def pieces(bm):
    """the faces of the model, one list for every part that hangs together"""
    left, out = set(bm.faces), []
    while left:
        part = [left.pop()]
        for f in part:
            for g in {g for v in f.verts for g in v.link_faces if g in left}: left.discard(g); part.append(g)
        out.append(part)
    return out


def curve(rows, step):
    """a smooth line through rows of numbers, the first three of them a place: one row every `step` metres"""
    P = np.array(rows, float); s = np.concatenate([[0], np.linalg.norm(np.diff(P[:, :3], axis=0), axis=1).cumsum()]); n, h = len(P), np.diff(s)[:, None]; A, B = np.eye(n), np.zeros_like(P)
    for i in range(1, n - 1): A[i, i - 1:i + 2] = h[i - 1, 0], 2 * (h[i - 1, 0] + h[i, 0]), h[i, 0]; B[i] = 6 * ((P[i + 1] - P[i]) / h[i] - (P[i] - P[i - 1]) / h[i - 1])
    M = np.linalg.solve(A, B); t = np.linspace(0, s[-1], max(round(s[-1] / step), 2) + 1); i = np.clip(np.searchsorted(s, t, "right") - 1, 0, n - 2); a, b, h = (s[i + 1] - t)[:, None], (t - s[i])[:, None], h[i]
    return M[i] * (a ** 3 / h - h * a) / 6 + M[i + 1] * (b ** 3 / h - h * b) / 6 + (P[i] * a + P[i + 1] * b) / h


def limb(bm, paint, rows, up, n=8, step=.025, folds=0):
    """a smooth skin over ellipses along a line: every row is (x, y, z, half width, half height, colour as seen on the screen), `up` the direction of the height. An end that is less than 4 mm wide is closed to a point; `folds` uneven wrinkles go round it, darker in their depths"""
    q = curve([(*r[:5], *r[5]) for r in rows], step); C, w, h, c = q[:, :3], q[:, 3], q[:, 4], q[:, 5:]; unit = lambda v: v / np.linalg.norm(v, axis=1, keepdims=True); T = unit(np.gradient(C, axis=0)); side = unit(np.cross(T, up)); top = np.cross(side, T); a = np.arange(n) * math.tau / n; u = np.linspace(0, 1, len(C))[:, None]
    deep = np.sin(math.tau * folds * u + 1.1 * np.sin(2 * a + 5 * u) + .7 * np.sin(5 * a - 9 * u)) if folds else np.zeros((len(C), n)); k = 1 + .022 * deep
    row = [[bm.verts.new(C[i])] * n if w[i] < .002 and i in (0, len(C) - 1) else [bm.verts.new(C[i] + (side[i] * w[i] * math.cos(b) + top[i] * h[i] * math.sin(b)) * k[i, j]) for j, b in enumerate(a)] for i in range(len(C))]
    for i, (p, q) in enumerate(zip(row, row[1:])):
        for j in range(n): m = (j + 1) % n; [dye(bm, paint, bm.faces.new(t), np.clip(c[i] * (1 + .16 * deep[i, j]), 0, 1)) for t in ((p[j], q[j], q[m]), (p[j], q[m], p[m])) if len(set(t)) == 3]


def leaf(bm, paint, path, front, half, outer, inner, n=6):
    """an ear along the points `path`: broadest before its middle, pointed, hollow on the side `front`"""
    C = curve(path, .02); u = np.linspace(0, 1, len(C)); unit = lambda v: v / np.linalg.norm(v, axis=-1, keepdims=True); T = unit(np.gradient(C, axis=0)); side = unit(np.cross(T, front)); top = np.cross(side, T); w = half * np.interp(u, (0, .12, .38, .65, .88, 1), (.50, .72, 1, .80, .36, 0)); a = np.pi * np.arange(n + 1) / n
    at = lambda i, x, y: bm.verts.new(C[i] + side[i] * w[i] * x + top[i] * w[i] * y); row = [[at(i, math.cos(b), -.62 * math.sin(b)) for b in a] + [at(i, -.80 * math.cos(b), -.40 * math.sin(b) + .06) for b in a[1:-1]] for i in range(len(C) - 1)]; row.append([bm.verts.new(C[-1])] * len(row[0]))
    for p, q in zip(row, row[1:]):
        for j in range(len(p)): m = (j + 1) % len(p); [dye(bm, paint, bm.faces.new(t), outer if j < n else inner) for t in ((p[j], q[m], q[j]), (p[j], p[m], q[m])) if len(set(t)) == 3]


class Eye:
    """An eye with lids that close. `mid` is the place on the face, `out` the way it looks, `long` the way from its front corner to the back one, all of the left side. The ball turns the profile of the opening, `a` long and `b` high from its middle, about its long axis and stands `rise` out of the face; the lid is a shell of the same form, rolled up inside the skull by `opens` degrees."""
    BALL, RIM, LID = (0, 1, 1), (1, 0, 1), (1, 1, 0)

    def __init__(self, mid, out, long, a=.042, b=.024, rise=.010, opens=100):
        unit = lambda v: v / np.linalg.norm(v); self.OPEN = opens; self.mid, self.out = np.array(mid, float), unit(np.array(out, float)); long = np.array(long, float); self.long = unit(long - self.out * (long @ self.out)); self.up = np.cross(self.out, self.long); self.up *= np.sign(self.up[2]); self.a, self.b, self.rise = a, b, rise
        self.r = (b * b + rise * rise) / (2 * rise); self.half = a / math.sqrt(1 - (1 - rise / self.r) ** 2); self.axle = self.mid - self.out * (self.r - rise); self.edge = math.degrees(math.asin(b / self.r))

    def side(self, k): """the same for the left (1) or the right side (-1)"""; m = np.array([k, 1, 1]); return self.axle * m, self.out * m, self.long * m, self.up * m

    def bones(self): return [(f"lid_{s}", "head", tuple(self.axle * (k, 1, 1)), tuple((self.axle + self.up * .04) * (k, 1, 1))) for s, k in (("l", 1), ("r", -1))]

    def shut(self, p, amount, name="lid_"):
        """closes both eyes by `amount` (0 open, 1 shut)"""
        for s, k in (("l", 1), ("r", -1)): _, out, long, up = self.side(k); w = np.cross(up, out) @ long; p.local[name + s] = about(long, math.radians(self.OPEN * amount) * w)

    def near(self, co): """distance of points from the nearer eye"""; return np.linalg.norm(np.column_stack([abs(co[:, 0]), co[:, 1:]]) - self.mid, axis=1)

    def place(self, co):
        """for points of either side: how far along the eye (-1 front corner, 1 back corner) and how far up (1 the middle of the upper lid), and degrees up from the way it looks, seen from its axle"""
        q = np.column_stack([abs(co[:, 0]), co[:, 1:]]) - self.axle; o, u = q @ self.out, q @ self.up; return q @ self.long / self.a, u / self.b, np.degrees(np.arctan2(u, o))

    def add(self, bm, paint, socket=.085, lids=False):
        """lays the face around it flat, then puts in ball, rims and lids; `lids`: these alone, for a face that has its eyes"""
        for v in () if lids else bm.verts:
            co = np.array(v.co); k = 1 if co[0] > 0 else -1; q = co * [k, 1, 1] - self.mid; h = q @ self.out; far = np.linalg.norm(q - self.out * h)
            if far < socket and abs(h) < .04: v.co = co - self.out * (k, 1, 1) * float(h * (1 - fade(far, .65 * socket, socket)))
        for k in (1, -1):
            axle, out, long, up = self.side(k)

            def shell(size, wide, lo, hi, colour, m=12, n=9):
                u = np.linspace(-1, 1, m + 1) * wide; v = np.radians(np.linspace(lo, hi, n + 1)); P = [[bm.verts.new(axle + long * self.half * size * x + (out * math.cos(b) + up * math.sin(b)) * self.r * size * math.sqrt(1 - x * x)) for b in v] for x in u]
                for i in range(m):
                    for j in range(n):
                        for t in ((P[i][j], P[i + 1][j], P[i + 1][j + 1]), (P[i][j], P[i + 1][j + 1], P[i][j + 1])): dye(bm, paint, bm.faces.new(t if np.cross(long, up) @ out > 0 else t[::-1]), colour)
            shell(1.06, .985, self.OPEN - self.edge - 6, self.OPEN + self.edge + 14, self.LID)
            if lids: continue
            shell(1, .93 * self.a / self.half, -self.edge, self.edge, self.BALL)
            mid = self.mid * (k, 1, 1); at = lambda x, y, z: mid + long * x * self.a + up * y * self.b + out * z
            limb(bm, paint, [(*at(x, y, z), w, w * .9, self.RIM) for x, y, z, w in ((-1.16, -.34, .001, .0015), (-.98, .02, .003, .005), (-.55, .62, .006, .008), (.05, .92, .007, .0095), (.60, .74, .006, .008), (1.02, .30, .003, .006), (1.55, .36, .001, .0015))], out, 8, .010)
            limb(bm, paint, [(*at(x, y, z), w, w * .9, self.RIM) for x, y, z, w in ((-1.10, -.22, .000, .0015), (-.60, -.72, .003, .005), (.05, -.98, .004, .006), (.62, -.70, .003, .005), (1.12, .16, .000, .0015))], out, 6, .012)


def tress(bm, paint, path, out, half, thick, colour, n=6, root=.35):
    """a lock of hair along the points `path`: a lens `half` wide to each side and `thick` high, broadest before its middle, its end loose and pointed, `root` of its width where it begins (0: pointed too); `out`: for every point the side that lies on top"""
    P, s = np.array(path, float), np.linalg.norm(np.diff(path, axis=0), axis=1).cumsum(); s = np.concatenate([[0], s]) / s[-1]; fine = np.linspace(0, 1, int(np.linalg.norm(np.diff(P, axis=0), axis=1).sum() / .04) + 2); C, O = (np.array([flow(t, *zip(s, k)) for t in fine]) for k in (P, np.array(out, float)))
    T = np.gradient(C, axis=0); T /= np.linalg.norm(T, axis=1, keepdims=True); side = np.cross(T, O); side /= np.linalg.norm(side, axis=1, keepdims=True); up = np.cross(side, T); w = np.interp(fine, (0, .2, .4, .7, .9, 1), (root, .85, 1, .8, .42, 0)); end = bm.verts.new(C[-1])
    row = [[bm.verts.new(C[i] + side[i] * math.cos(b) * half * w[i] + up[i] * math.sin(b) * thick * w[i] ** .7) for b in np.arange(n) * math.tau / n] for i in range(0 if root else 1, len(fine) - 1)] + [[end] * n]
    if not root: row.insert(0, [bm.verts.new(C[0])] * n)
    for i, (a, b) in enumerate(zip(row, row[1:])):
        for j in range(n): q = (j + 1) % n; [dye(bm, paint, bm.faces.new(t), colour) for t in ((a[j], b[j], b[q]), (a[j], b[q], a[q])) if len(set(t)) == 3]


class Lining:
    """A tube just under the skin round the straight line from `a` to `b`: through a slit in the skin one sees more skin and never the world behind. All its points lie on `n` half planes that start at the line, in rows `step` apart; by that it is known again when only its shape is left."""
    def __init__(s, a, b, n=28, step=.035):
        a, b = np.array(a, float), np.array(b, float); long = np.linalg.norm(b - a); s.a, s.d, s.n, s.rows, s.step = a, (b - a) / long, n, round(long / step) + 1, long / round(long / step); s.side = np.array([1.0, 0, 0]); s.top = np.cross(s.side, s.d)

    def place(s, p): """how many rows up the line points are, how many of the `n` turns round it, and how far from it"""; q = p - s.a; x, y = q @ s.side, q @ s.top; return q @ s.d / s.step, np.arctan2(y, x) / math.tau * s.n, np.hypot(x, y)

    def off(s, p): """how far, as a share of a turn, points are from the nearest half plane"""; row, turn_, far = s.place(p); return np.where((far < .6) & (row > -.5) & (row < s.rows), abs(turn_ - np.round(turn_)) * (far > .03), .5)

    def inside(s, c): """whether middles of triangles are of the tube: they lie a third of the way between two rows"""; row, turn_, far = s.place(c); return (abs(abs(row % 1 - .5) - 1 / 6) < .004) & (abs(turn_ % 1 - .5) < .34) & (far < .6) & (row > 0) & (row < s.rows)

    def fit(s, cast, near, depth=.012):
        """the points, row by row: `cast(from, towards)` is the distance to the skin along a ray (None: a hole), `near(point)` the distance to the nearest skin"""
        t = np.arange(s.n) * math.tau / s.n; out = np.cos(t)[:, None] * s.side + np.sin(t)[:, None] * s.top; C = s.a + s.d * (np.arange(s.rows) * s.step)[:, None]; R = np.array([[cast(c, o) or np.nan for o in out] for c in C])
        for _ in range(3): R = np.fmin(R, np.nanmedian([np.roll(R[np.clip(np.arange(s.rows) + i, 0, s.rows - 1)], j, 1) for i in (-2, -1, 0, 1, 2) for j in (-2, -1, 0, 1, 2)], 0))
        for i, j in np.ndindex(R.shape):
            r = R[i, j] - depth
            while r > .02 and near(C[i] + out[j] * r) < .8 * depth: r *= .97
            R[i, j] = r
        return C[:, None] + out[None] * R[:, :, None]

    def add(s, bm, paint, tree, colour):
        from mathutils import Vector
        row = [[bm.verts.new(p) for p in r] for r in s.fit(lambda c, o: tree.ray_cast(Vector(c), Vector(o), .6)[3], lambda p: tree.find_nearest(Vector(p))[3])]
        for a, b in zip(row, row[1:]):
            for j in range(s.n): q = (j + 1) % s.n; [dye(bm, paint, bm.faces.new(t), colour) for t in ((a[j], b[q], a[q]), (a[j], b[j], b[q]))]


def close(bm, paint, edges, colour=None, most=400):
    """closes the holes that open `edges` go round, if they have no more than `most` sides"""
    def face(*v):
        if len(set(v)) == 3 and not bm.faces.get(v): dye(bm, paint, bm.faces.new(v), colour)

    def patch(hole):
        if not 2 < len(hole) <= most: return
        if sum(1 if l.link_loop_next.vert is a else -1 for a, b in zip(hole, hole[1:]) for e in b.link_edges if e.other_vert(b) is a for l in e.link_loops if l.vert in (a, b)) < 0: hole = hole[::-1]  # wound like the faces around it
        X = np.array([v.co for v in hole]); N = np.cross(X, np.roll(X, -1, 0)).sum(0)
        while len(hole) > 3:  # cut off the corner with the shortest chord
            A, B = np.roll(X, 1, 0), np.roll(X, -1, 0); j = int((np.linalg.norm(A - B, axis=1) * np.where(np.cross(X - A, B - X) @ N < 0, 4, 1)).argmin()); face(hole[j - 1], hole[j], hole[(j + 1) % len(hole)]); hole.pop(j); X = np.delete(X, j, 0)
        face(*hole)
    edges = listed(edges, bm.edges)
    for strict in (True, False):  # first the holes whose faces are all wound the same way, then what is left, also what runs into a seam of three faces
        ways = {}
        for e in edges:
            if not e.is_boundary: continue
            l = e.link_loops[0]; a, b = l.link_loop_next.vert, l.vert; ways.setdefault(a, []).append(b)
            if not strict: ways.setdefault(b, []).append(a)
        while ways:
            path = [next((v for v in ways if len(ways[v]) % 2), None) or next(iter(ways)) if not strict else next(iter(ways))]
            while path[-1] in ways:
                here = path[-1]; to = ways[here].pop()
                if not ways[here]: del ways[here]
                if not strict:
                    ways[to].remove(here)
                    if not ways[to]: del ways[to]
                if to not in path: path.append(to)
                else: i = path.index(to); patch(path[i:]); path = path[:i + 1]
            if not strict and len(path) > 2 and (path[0].co - path[-1].co).length < .6 * sum((a.co - b.co).length for a, b in zip(path, path[1:])): patch(path)


def loosen(bm, paint, part, under, inside, coarse=.025, rounds=4000):
    """Cuts the faces `part` free of the skin that they are fused with. A skin stretched over the hole closes both sides: the body in the colour `under`, the part in `inside`."""
    import bmesh
    part = set(part); key = lambda v: tuple(np.round(v.co, 5)); rim = [e for e in bm.edges if 0 < sum(f in part for f in e.link_faces) < len(e.link_faces)]; bmesh.ops.split_edges(bm, edges=rim)
    for v in listed({v for f in part for v in f.verts if any(g not in part for g in v.link_faces)}, bm.verts): bmesh.utils.vert_separate(v, ())  # where they only touch in a point
    own = listed({v for f in part for v in f.verts}, bm.verts); mine = set(own); other = {key(v): v for v in bm.verts if v not in mine}; mate = {v: v if any(f not in part for f in v.link_faces) else other.get(key(v)) for v in own}
    at = {v: i for i, v in enumerate(own)}; X = np.array([v.co for v in own]); fixed = np.array([mate[v] is not None for v in own]); E = np.array([[at[v] for v in e.verts] for e in listed({e for f in part for e in f.edges}, bm.edges)]); k = np.bincount(E.ravel(), minlength=len(own)); held = fixed.copy()
    while True:
        n = held.copy(); n[E[held[E[:, 0]], 1]] = True; n[E[held[E[:, 1]], 0]] = True
        if (n == held).all(): break
        held = n
    for _ in range(rounds): S = np.stack([np.bincount(E[:, 0], X[E[:, 1], i], len(own)) + np.bincount(E[:, 1], X[E[:, 0], i], len(own)) for i in range(3)], 1) / k[:, None]; X = np.where((held & ~fixed)[:, None], S, X)
    count = len(bm.faces)
    for colour, turned in ((under, 1), (inside, -1)):
        corner = {v: ((mate[v] if turned > 0 else v) if fixed[at[v]] else bm.verts.new(X[at[v]] + 4e-4 * (turned < 0) * np.sin(X[at[v]] * 9e3))) for v in own if held[at[v]]}; new = []  # never two faces back to back on the same spot, unwrap() finds no side for them
        for f in listed(part, bm.faces):
            c = [corner.get(v) for v in f.verts][::turned]
            if None in c or len(set(c)) < 3 or bm.faces.get(c): continue
            g = bm.faces.new(c); dye(bm, paint, g, colour); new.append(g)
        bmesh.ops.remove_doubles(bm, verts=[corner[v] for v in corner if not fixed[at[v]] and corner[v].link_faces], dist=coarse); close(bm, paint, list({e for f in new if f.is_valid for e in f.edges if e.is_boundary}), colour)
        if turned > 0:  # the body keeps no fins where the part was cut off
            scar = {v for f in new if f.is_valid for v in f.verts}; [dye(bm, paint, f, colour) for f in {f for v in scar for f in v.link_faces} - part]
            for _ in range(2): scar |= {e.other_vert(v) for v in scar for e in v.link_edges}
            for _ in range(8): bmesh.ops.smooth_vert(bm, verts=[v for v in scar if part.isdisjoint(v.link_faces)], factor=.5, use_axis_x=True, use_axis_y=True, use_axis_z=True)
    print("FILLED: cut free along %.2f m, %d faces more behind %d" % (sum(e.calc_length() for e in rim if e.is_valid), len(bm.faces) - count, len(part)))


def blur(A, edges, times, where=None, size=None, co=None):
    """values averaged with those of their neighbours, again and again; only at `where`; `size` is how much each counts; with the places `co` near neighbours count more than far ones"""
    A = np.array(A, float); B = A.reshape(len(A), -1); w = np.ones(len(A)) if size is None else size; i, j = edges.T; n = len(A); e = 1 if co is None else 1 / (np.linalg.norm(co[i] - co[j], axis=1) + .004); total = np.maximum(np.bincount(i, w[j] * e, n) + np.bincount(j, w[i] * e, n), 1e-12); go = (np.bincount(edges.ravel(), minlength=n) > 0) & (True if where is None else where)
    for _ in range(times): s = np.stack([np.bincount(i, w[j] * e * b[j], n) + np.bincount(j, w[i] * e * b[i], n) for b in B.T], 1) / total[:, None]; B[go] = (.5 * B + .5 * s)[go]
    return A


def along(co, a, b): """distance of points from the line a-b, and how far along it they are"""; a, b = np.array(a, float), np.array(b, float); u = np.clip((co - a) @ (b - a) / ((b - a) @ (b - a)), 0, 1); return np.linalg.norm(co - a - u[:, None] * (b - a), axis=1), u


def fade(x, a, b): u = np.clip((x - a) / (b - a), 0, 1); return u * u * (3 - 2 * u)


def linked(corners):
    """number of the part that every triangle (or edge) belongs to; those that share a corner hang together"""
    p = np.arange(corners.max() + 1)
    while True:
        low = p.copy(); np.minimum.at(low, corners.ravel(), np.repeat(p[corners].min(1), corners.shape[1])); low = low[low]
        if (low == p).all(): return np.unique(p[corners[:, 0]], return_inverse=True)[1]
        p = low


def paper(X, corners, q, rounds=1500):
    """lays the triangles `X` (m, 3, 3) flat like paper: each keeps its shape and size as far as those that share its corners let it. `q` is where they lie to begin with; gives where they lie then, in metres"""
    u, v = X[:, 1] - X[:, 0], X[:, 2] - X[:, 0]; l = np.maximum(np.linalg.norm(u, axis=1), 1e-9); area = np.linalg.norm(np.cross(u, v), axis=1) / 2; x = np.zeros((len(X), 3, 2)); x[:, 1, 0], x[:, 2, 0], x[:, 2, 1] = l, (u * v).sum(1) / l, 2 * area / l
    a, b = q[:, 1] - q[:, 0], q[:, 2] - q[:, 0]; s = (a[:, 0] * b[:, 1] - a[:, 1] * b[:, 0]) / 2; x[:, :, 1] *= 1 if s.sum() > 0 else -1; q = q * math.sqrt(area.sum() / max(abs(s).sum(), 1e-12))
    d = x - np.roll(x, -1, 1); a, b = x - np.roll(x, 1, 1), np.roll(x, -1, 1) - np.roll(x, 1, 1); w = np.clip((a * b).sum(2) / np.maximum(abs(a[:, :, 0] * b[:, :, 1] - a[:, :, 1] * b[:, :, 0]), 1e-12), .05, 8)[:, :, None]  # how much each side counts
    i, j = corners.ravel(), np.roll(corners, -1, 1).ravel(); n = i.max() + 1; L = np.zeros((n, n)); [np.add.at(L, at, k * w.ravel()) for at, k in (((i, i), 1), ((j, j), 1), ((i, j), -1), ((j, i), -1))]; L[0, 0] += 1; L = np.linalg.inv(L); p = np.zeros((n, 2)); p[i] = q.reshape(-1, 2)
    for _ in range(rounds):
        D = (p[i] - p[j]).reshape(-1, 3, 2) * w; z = (D[:, :, 0] - 1j * D[:, :, 1]) * (d[:, :, 0] + 1j * d[:, :, 1]); z = z.sum(1).conj(); z /= np.maximum(abs(z), 1e-15); t = (d[:, :, 0] + 1j * d[:, :, 1]) * z[:, None]; t = (w * np.stack([t.real, t.imag], 2)).reshape(-1, 2)
        f = np.zeros((n, 2)); np.add.at(f, i, t); np.add.at(f, j, -t); f = L @ f; far = abs(f - f[0] - p + p[0]).max(); p = f
        if far < 2e-6: break
    return p[corners]


def layout(X, vert, q, dense):
    """every patch of the layout `q` of the triangles `X` (their points: `vert`) as `paper`, side by side and `dense` times (one number per triangle) as large; where that changes a patch ends"""
    name = lambda f: np.unique(np.concatenate([vert[f].reshape(-1, 1), np.round(q[f].reshape(-1, 2) * 1e6), np.repeat(np.round(dense[f] * 1e3), 3)[:, None]], 1).astype(np.int64), axis=0, return_inverse=True)[1].reshape(-1, 3); part = linked(name(slice(None))); out, side = np.zeros_like(q), 0.0
    for f in np.split(np.argsort(part, kind="stable"), np.cumsum(np.bincount(part))[:-1]): lain = paper(X[f], name(f), q[f]); lain = (lain - lain.min((0, 1))) * dense[f[0]]; out[f] = lain + (side, 0); side += lain[:, :, 0].max() + .01
    return out


def spread(dense=lambda c: np.ones(len(c))):
    """the UNWRAP of `chains` with every patch laid out like paper, so that the texture is equally sharp all over it, or `dense` times as sharp; what would then lie on itself is cut off"""
    first = unwrap(dense)

    def run(body):
        import bpy
        mode = bpy.ops.object.mode_set; mode(mode="EDIT"); bpy.ops.mesh.select_all(action="SELECT"); bpy.ops.mesh.quads_convert_to_tris(); mode(mode="OBJECT"); first(body); me = body.data; get = lambda items, what, t, n: (lambda a: (items.foreach_get(what, a), a.reshape(-1, 3, n))[1])(np.empty(len(me.loops) * n, t))
        vert = get(me.loops, "vertex_index", np.int32, 1)[:, :, 0]; co = np.empty(3 * len(me.vertices), np.float32); me.vertices.foreach_get("co", co); X = co.reshape(-1, 3)[vert].astype(float); q = layout(X, vert, get(me.uv_layers.active.data, "uv", np.float32, 2).astype(float), dense(X.mean(1)))
        me.uv_layers.active.data.foreach_set("uv", q.astype(np.float32).ravel()); me.update(); mode(mode="EDIT"); bpy.ops.mesh.select_all(action="SELECT"); bpy.ops.uv.select_all(action="SELECT"); bpy.ops.uv.pack_islands(rotate=True, margin_method="FRACTION", margin=.003, shape_method="CONCAVE"); mode(mode="OBJECT")
    return unfolded(run)


class Skin:
    """the skin laid out flat: for every pixel of the texture (rows from below) where on the body it lies (`at`), which way it looks (`way`) and whether anything is there (`on`)"""
    def __init__(self, V, F, UV, N):
        self.V, self.F, self.N, self.P = V, F, N, UV * N - .5; key = np.unique(np.round(V / 1e-5).astype(np.int64), axis=0, return_inverse=True)[1].ravel(); n = np.cross(V[F[:, 1]] - V[F[:, 0]], V[F[:, 2]] - V[F[:, 0]]); vn = np.zeros((key.max() + 1, 3)); [np.add.at(vn, key[F[:, i]], n) for i in range(3)]; vn = vn[key]; vn /= np.maximum(np.linalg.norm(vn, axis=1, keepdims=True), 1e-12)
        self.normal = n / np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-12); self.at, self.way, self.on, self.face = np.zeros((N, N, 3)), np.zeros((N, N, 3)), np.zeros((N, N), bool), np.zeros((N, N), int)
        for i, y, x, w in spans(self.P, N, N, 1.0): f = F[i]; self.at[y, x], self.way[y, x], self.on[y, x], self.face[y, x] = w @ V[f], w @ vn[f], True, i
        self.way /= np.maximum(np.linalg.norm(self.way, axis=2, keepdims=True), 1e-12)

    @classmethod
    def of(cls, me, N):
        """of a mesh in Blender"""
        g = lambda items, what, n, t=np.float32: (lambda a: (items.foreach_get(what, a), a)[1])(np.empty(len(items) * n, t)); return cls(g(me.vertices, "co", 3).reshape(-1, 3).astype(float), g(me.loops, "vertex_index", 1, np.int32).reshape(-1, 3), g(me.uv_layers.active.data, "uv", 2).reshape(-1, 3, 2).astype(float), N)

    def soft(self, c, size):
        """values of the pixels in use averaged over `size` pixels around each"""
        N = self.N; r = np.minimum(np.arange(N), N - np.arange(N)); g = np.exp(-(r / size) ** 2 / 2); g = np.fft.fft(g / g.sum()).real; G = g[:, None] * g[None, :N // 2 + 1]; c = c.reshape(len(c), -1)

        def smear(v): a = np.zeros((N, N)); a[self.on] = v; return np.fft.irfft2(np.fft.rfft2(a) * G, (N, N))[self.on]
        return np.stack([smear(v) for v in c.T], 1) / np.maximum(smear(1.0), 1e-6)[:, None]

    def leaves(self):
        """for every pixel in use: the number of the patch of skin it lies on, and its place along and across the patch (m, from the middle)"""
        n = len(self.F); q = np.round((self.P + .5) * 64).astype(np.int64); key = np.unique(np.concatenate([q.reshape(-1, 2), np.round(self.V[self.F].reshape(-1, 3) / 1e-5).astype(np.int64)], 1), axis=0, return_inverse=True)[1].ravel().reshape(n, 3); patch = np.arange(key.max() + 1)
        while True:
            low = patch[key].min(1); new = patch.copy(); np.minimum.at(new, key.ravel(), np.repeat(low, 3)); new = new[new]
            if (new == patch).all(): break
            patch = new
        part = np.unique(patch[key[:, 0]], return_inverse=True)[1][self.face[self.on]]; at = self.at[self.on]; m = part.max() + 1; k = np.maximum(np.bincount(part, minlength=m), 1); mid = np.stack([np.bincount(part, a, m) for a in at.T], 1) / k[:, None]; d = at - mid[part]
        C = np.stack([[np.bincount(part, d[:, i] * d[:, j], m) for j in range(3)] for i in range(3)]).transpose(2, 0, 1); _, e = np.linalg.eigh(C); return part, (d * e[part, :, 2]).sum(1), (d * e[part, :, 1]).sum(1)

    def bleed(self, px, rounds=10):
        """carries the colours over the edges of the patches, so that no seam shows"""
        on = self.on.copy(); px = px.copy()
        for _ in range(rounds):
            s, k = np.zeros_like(px), np.zeros(on.shape)
            for d, a in ((1, 0), (-1, 0), (1, 1), (-1, 1)): m = np.roll(on, d, a); s += np.roll(px, d, a) * m[..., None]; k += m
            new = ~on & (k > 0); px[new] = s[new] / k[new][:, None]; on |= new
        return px


def noise(at, size, seed=0, stretch=(1, 1, 1)):
    """smooth noise in space, -1 to 1, with humps of about `size` metres"""
    q = at / (size * np.array(stretch, float)) + 31.7 * seed + 100; i = np.floor(q).astype(np.int64); f = q - i; f = f * f * (3 - 2 * f); out = 0.0
    for k in range(8):
        c = np.array([k & 1, k >> 1 & 1, k >> 2]); h = (i + c) @ np.array([73856093, 19349663, 83492791]) + 7919 * seed; h = (h ^ h >> 13) * 1274126177 & 0x7fffffff; out = out + np.where(c, f, 1 - f).prod(1) * ((h ^ h >> 16) % 65536 / 32767.5 - 1)
    return out


def grain(at, normal, lead, sizes, reach=.20, grid=.02):
    """noise of the given `sizes` drawn out along hair, for points `at` on it (each about -2 to 2): ink then runs with the locks and over every seam. A lock turns its skin about its own length, so it runs where its normals never point; what is flat runs like the nearest of the lines `lead` (a, b)."""
    low = at.min(0) - 2 * grid; dim = np.ceil((at.max(0) - low) / grid).astype(int) + 3; cell = lambda p: tuple(np.clip(np.round((p - low) / grid).astype(int), 0, dim - 1).T); T = np.zeros((*dim, 3, 3)); np.add.at(T, cell(at), normal[:, :, None] * normal[:, None, :])

    def smear(A):
        for i in (0, 1, 2): B = np.pad(A, [(1, 1) if i == j else (0, 0) for j in range(A.ndim)]); n = A.shape[i]; A = (B.take(range(n), i) + 2 * B.take(range(1, n + 1), i) + B.take(range(2, n + 2), i)) / 4
        return A
    T = smear(smear(T)); full = np.nonzero(np.trace(T, axis1=3, axis2=4) > 1e-3); T = T[full]; spot = low + np.stack(full, 1) * grid; far = np.stack([along(spot, a, b)[0] for a, b in lead], 1).argmin(1); d = np.array([np.subtract(b, a) / np.linalg.norm(np.subtract(b, a)) for a, b in lead])[far]
    e = np.linalg.eigh(T / np.trace(T, axis1=1, axis2=2)[:, None, None] + .15 * (np.eye(3) - d[:, :, None] * d[:, None, :]))[1][:, :, 0]; D = np.zeros((*dim, 3)); D[full] = e * np.sign((e * d).sum(1) + 1e-9)[:, None]; D = smear(D); D /= np.maximum(np.linalg.norm(D, axis=3, keepdims=True), 1e-9); out = [noise(at, size, 7 + i) for i, size in enumerate(sizes)]

    def runs(p): q = np.clip((p - low) / grid, 0, dim - 1.001); i = q.astype(int); f = q - i; d = sum(np.where(c, f, 1 - f).prod(1)[:, None] * D[tuple((i + c).T)] for c in np.ndindex(2, 2, 2)); return d / np.maximum(np.linalg.norm(d, axis=1, keepdims=True), 1e-9)
    step = min(sizes) / 2  # longer ones leave rows of dots
    for way in (1, -1):
        p = at
        for _ in range(round(reach / step)): p = p + way * step * runs(p); out = [o + noise(p, size, 7 + i) for i, (o, size) in enumerate(zip(out, sizes))]
    return [np.clip(o / o.std(), -2.5, 2.5) for o in out]


def cells(at, size, seed=0):
    """scales or stones of about `size` metres: distance to the nearest edge between two of them (m), the way from the middle of the own one (N, 3; m), and a number of its own (0-1) for each"""
    q = at / size + 57.3; i = np.floor(q).astype(np.int64); near, next_ = np.full(len(at), 1e9), np.full(len(at), 1e9); mid, other, who = np.zeros((len(at), 3)), np.zeros((len(at), 3)), np.zeros(len(at))
    for k in np.ndindex(3, 3, 3):
        c = i + np.array(k) - 1; h = c @ np.array([73856093, 19349663, 83492791]) + 7919 * seed; r = np.stack([((h * m ^ h * m >> 15) & 0xffff) / 65536 for m in (1274126177, 1103515245, 26699)], 1); p = c + .15 + .7 * r; d = np.linalg.norm(q - p, axis=1); first = d < near; second = ~first & (d < next_)
        other[first], next_[first] = mid[first], near[first]; mid[first], near[first], who[first] = p[first], d[first], r[first, 0]; other[second], next_[second] = p[second], d[second]
    way = other - mid; return (((mid + other) / 2 - q) * way).sum(1) / np.maximum(np.linalg.norm(way, axis=1), 1e-9) * size, (q - mid) * size, who


def tiles(u, v, size, tip=.55, step=.62):
    """round scales in rows that lie over each other like roof tiles, their tips towards +u: distance to the nearest outline (m), place on the own scale from root (0) to tip (1), place across it (-.5 to .5), and a number of its own (0-1)"""
    step = step * size; row = np.floor(u / step); lift = u - (row - 1) * step; w = v / size - .5 * ((row - 1) % 2); col = np.floor(w + .5); side = w - col; q = np.sqrt((2 * side) ** 2 + (np.maximum(lift / size - (1 - tip), 0) / tip) ** 2); over = q < 1  # the scale of the row above, where it reaches down to here
    w2 = v / size - .5 * (row % 2); col2 = np.floor(w2 + .5); edge = abs(1 - q) * .5 * size; edge = np.where(over, np.where(lift < (1 - tip) * size, np.minimum(edge, (.5 - abs(side)) * size), edge), np.minimum(edge, (.5 - abs(w2 - col2)) * size + 9 * (abs(w2 - col2) < .4)))
    r, c = np.where(over, row - 1, row).astype(np.int64), np.where(over, col, col2).astype(np.int64); h = (r * 73856093 ^ c * 19349663) & 0x7fffffff; h = (h * 1274126177 ^ h >> 7) & 0xffff; return edge, np.where(over, lift, lift - step) / size, np.where(over, side, w2 - col2), h / 65536


def ramp(t, *stops):
    """colours (as seen on the screen) along t: (t, (r, g, b)) ..."""
    a = [k for k, _ in stops]; return np.stack([np.interp(t, a, [c[i] for _, c in stops]) for i in range(3)], 1)


def spans(P, W, H, grow=0.0):
    """the pixels of every triangle of P (m, 3, 2): (number, rows, columns, shares of the corners)"""
    lo, hi = np.maximum(np.floor(P.min(1) - grow).astype(int), 0), np.minimum(np.ceil(P.max(1) + grow).astype(int) + 1, (W, H)); a, b, c = P[:, 0], P[:, 1], P[:, 2]; det = (b[:, 0] - a[:, 0]) * (c[:, 1] - a[:, 1]) - (c[:, 0] - a[:, 0]) * (b[:, 1] - a[:, 1]); size = np.sqrt(np.maximum(((P - np.roll(P, 1, 1)) ** 2).sum(2).max(1), 1e-9))
    for i in np.nonzero((abs(det) > 1e-9) & (hi > lo).all(1))[0]:
        y, x = np.mgrid[lo[i, 1]:hi[i, 1], lo[i, 0]:hi[i, 0]]; y, x = y.ravel(), x.ravel(); u = ((x - a[i, 0]) * (c[i, 1] - a[i, 1]) - (c[i, 0] - a[i, 0]) * (y - a[i, 1])) / det[i]; v = ((b[i, 0] - a[i, 0]) * (y - a[i, 1]) - (x - a[i, 0]) * (b[i, 1] - a[i, 1])) / det[i]; w = np.stack([1 - u - v, u, v], 1); m = (w * abs(det[i]) / size[i]).min(1) > -grow - 1e-6
        if m.any(): w = np.clip(w[m], 0, 1); yield i, y[m], x[m], w / w.sum(1, keepdims=True)


class View:
    """a painting of the creature and the camera it is seen with: `cam` = az, el, distance, focal length, middle (in widths of the picture), roll"""
    def __init__(self, picture, there, cam, mid): self.picture, self.there, self.cam, self.mid, self.H, self.W = picture, there, cam, np.array(mid), *picture.shape[:2]

    def see(self, co):
        """column, row and distance of points, and the direction to the eye"""
        az, el, D, f, cx, cy, ro = self.cam; a, e, ro = map(math.radians, (az, el, ro)); d = np.array([math.sin(a) * math.cos(e), -math.cos(a) * math.cos(e), math.sin(e)]); r = np.array([math.cos(a), math.sin(a), 0]); u = np.cross(d, r); r, u = math.cos(ro) * r + math.sin(ro) * u, math.cos(ro) * u - math.sin(ro) * r
        q = co - self.mid; w = D - q @ d; to = self.mid + d * D - co; return (cx + f * (q @ r) / w) * self.W, (cy - f * (q @ u) / w) * self.W, w, to / np.linalg.norm(to, axis=-1, keepdims=True)

    def lit(self, skin):
        """distance of the nearest skin behind every pixel of the picture"""
        if not hasattr(self, "deep"):
            x, y, w, _ = self.see(skin.V); P = np.stack([x, y], 1)[skin.F]; self.deep = np.full((self.H, self.W), 1e9)
            for i, r, c, s in spans(P, self.W, self.H, .5): self.deep[r, c] = np.minimum(self.deep[r, c], s @ w[skin.F[i]])
        return self.deep

    def paint(self, skin, at, way, near=.02, steep=(.12, .40)):
        """colour (N, 3) that the painting has for points of the skin, and how well it shows them (0: not at all)"""
        x, y, w, to = self.see(at); deep = self.lit(skin); xi, yi = np.clip(x.astype(int), 2, self.W - 3), np.clip(y.astype(int), 2, self.H - 3); front = np.min([deep[yi + j, xi + i] for i in (-2, 0, 2) for j in (-2, 0, 2)], 0); inside = (x > 2) & (x < self.W - 3) & (y > 2) & (y < self.H - 3); k = fade((way * to).sum(-1), *steep) * inside * (w < front + near) * self.there[yi, xi]
        fx, fy = np.clip(x - .5, 0, self.W - 2), np.clip(y - .5, 0, self.H - 2); i, j = fx.astype(int), fy.astype(int); u, v = (fx - i)[..., None], (fy - j)[..., None]; p = self.picture; return (p[j, i] * (1 - u) + p[j, i + 1] * u) * (1 - v) + (p[j + 1, i] * (1 - u) + p[j + 1, i + 1] * u) * v, k


def painting(name, view):
    """a View from $GAMES_ART/rpg/cast/paint/<name>: <view>.png, <view>.air.png (white where the background is) and the camera in views.json"""
    folder = os.environ.get("GAMES_ART", os.path.expanduser("~/.cache/games-art")) + "/rpg/cast/paint/" + name

    def load(f):
        try: import bpy
        except ImportError: import cv2; return cv2.imread(f"{folder}/{f}.png")[..., ::-1].astype(float) / 255
        im = bpy.data.images.load(f"{folder}/{f}.png"); a = np.empty(len(im.pixels), np.float32); im.pixels.foreach_get(a); return a.reshape(im.size[1], im.size[0], -1)[::-1, :, :3].astype(float)
    c = json.load(open(folder + "/views.json"))[view]; return View(load(view), load(view + ".air")[..., 0] < .5, c["cam"], c["mid"])


class Posture:
    """the numbers of a pose as one vector, so that poses can be blended. `names` are single numbers; every leg has five: x, y, z off its place, tip and fold."""
    def __init__(self, names, legs): self.names, self.legs = names.split(), legs; self.at = {n: i for i, n in enumerate(self.names)}; self.size = len(self.names) + 5 * len(legs)

    def __call__(self, base=None, **k):
        v = np.zeros(self.size) if base is None else np.array(base, float)
        for n, a in k.items():
            if n in self.at: v[self.at[n]] = a
            else: i = len(self.names) + 5 * self.legs.index(n); v[i:i + len(a)] = a
        return v

    def read(self, v): return {n: v[i] for n, i in self.at.items()}, {n: v[len(self.names) + 5 * i:][:5] for i, n in enumerate(self.legs)}

    def late(self, t, T, keys, lags, **k):
        """the keys with some numbers coming later (or earlier) than the rest: {names: seconds}; all meet again at both ends"""
        v = np.array(flow(t, *keys, **k)); near = ease(min(t, T - t) / .12)
        for names, s in lags.items(): w = flow(t - s * near, *keys, **k); i = [self.at[n] for n in names.split()]; v[i] = w[i]
        return v
