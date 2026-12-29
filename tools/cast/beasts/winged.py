"""What the flyers share: feathers with a sheet they are painted on, wings that fold along their own joints, poses that blend as vectors, limbs that trail behind, feet that stay where they are put."""
import math
from types import SimpleNamespace
from .motion import Pose, arc, np, turn


def spin(axis, deg):
    """rotation about any axis"""
    a = np.asarray(axis, float); a = a / np.linalg.norm(a); r = math.radians(deg); K = np.array([[0, -a[2], a[1]], [a[2], 0, -a[0]], [-a[1], a[0], 0]]); return np.eye(3) + math.sin(r) * K + (1 - math.cos(r)) * K @ K


def vector(R):
    """a rotation as its axis times the angle in degrees"""
    a = np.array([R[2, 1] - R[1, 2], R[0, 2] - R[2, 0], R[1, 0] - R[0, 1]]); n = np.linalg.norm(a); return a / n * math.degrees(math.atan2(n, np.trace(R) - 1)) if n > 1e-9 else np.zeros(3)


def share(v, k=1.0): n = np.linalg.norm(v); return spin(v, n * k) if n * abs(k) > 1e-6 else np.eye(3)


def world(p, bone):
    """where a bone's joint is and how the bone is turned, with the pose as it is now"""
    R = p.rig; up = R.P[bone]
    if up is None: return R.H[bone] + p.move, p.local[bone]
    at, G = world(p, up); return at + G @ (R.H[bone] - R.H[up] + p.slid.get(bone, 0)), G @ p.local[bone]


# <skin>
def reach(P, line):
    """distance of the points from a line of joints"""
    line = np.asarray(line, float); d = np.full(len(P), 9.0)
    for a, b in zip(line, line[1:]): u = np.clip((P - a) @ (b - a) / ((b - a) @ (b - a)), 0, 1); d = np.minimum(d, np.linalg.norm(P - a - u[:, None] * (b - a), axis=1))
    return d


def tidy(bm, least=.0075):
    """throws away loose crumbs of skin, smaller than `least` square metres"""
    import bmesh
    left, crumbs = set(bm.faces), []
    while left:
        todo = [left.pop()]; g = list(todo)
        while todo:
            for v in todo.pop().verts:
                for f in v.link_faces:
                    if f in left: left.discard(f); g.append(f); todo.append(f)
        if sum(f.calc_area() for f in g) < least: crumbs += g
    bmesh.ops.delete(bm, geom=crumbs, context="FACES"); print("PREP crumbs", len(crumbs))


def leaves(bm):
    """throws away faces that lie back to back on the same three corners: together they have no direction, and unwrapping them crashes Blender"""
    import bmesh
    same = {}
    for f in bm.faces: same.setdefault(frozenset(f.verts), []).append(f)
    double = [f for g in same.values() if len(g) > 1 for f in g]; bmesh.ops.delete(bm, geom=double, context="FACES"); print("PREP leaves", len(double))


def unfold(q, near):
    """cuts a layout into pieces that do not lie on themselves: grows each from its largest face over the neighbours, as long as these fall on free texels. q: faces x 3 corners x 2, in texels; near: each face's neighbours on the layout"""
    import heapq
    u, v = q[:, 1] - q[:, 0], q[:, 2] - q[:, 0]; double = u[:, 0] * v[:, 1] - u[:, 1] * v[:, 0]; texels = []
    for t, e, f, d, a, b in zip(q, u, v, np.where(abs(double) > 1e-9, double, 1e-9), np.floor(q.min(1)).astype(int), np.ceil(q.max(1)).astype(int)):
        y, x = np.mgrid[a[1]:b[1], a[0]:b[0]].reshape(2, -1); px, py = x + .5 - t[0, 0], y + .5 - t[0, 1]; i, j = (px * f[1] - py * f[0]) / d, (e[0] * py - e[1] * px) / d; k = (i > 1e-5) & (j > 1e-5) & (i + j < 1 - 1e-5); texels.append({*zip(x[k].tolist(), y[k].tolist())})
    piece, count, mid = np.full(len(q), -1), 0, q.mean(1)
    for seed in np.argsort(-abs(double)):
        if piece[seed] >= 0: continue
        heap, taken = [(0.0, int(seed))], set()
        while heap:
            way, f = heapq.heappop(heap)
            if piece[f] >= 0 or not taken.isdisjoint(texels[f]): continue
            piece[f] = count; taken |= texels[f]
            for g in near[f]:
                if piece[g] < 0: heapq.heappush(heap, (way + float(np.hypot(*(mid[g] - mid[f]))), g))
        count += 1
    return piece


def unfolded(unwrapping):
    """the UNWRAP `unwrapping`, after which no two places of the skin share a texel: what a piece folds over itself becomes a piece of its own"""
    def run(body):
        import bpy
        unwrapping(body); me = body.data; n = len(me.polygons); assert len(me.loops) == 3 * n, "the skin has faces with more than three corners"
        uv, vert, layer = np.empty(6 * n, np.float32), np.empty(3 * n, np.int32), me.uv_layers.active.data; layer.foreach_get("uv", uv); me.loops.foreach_get("vertex_index", vert); q = uv.reshape(n, 3, 2); near, edges = [[] for _ in range(n)], {}
        for f, (t, c) in enumerate(zip(vert.reshape(n, 3).tolist(), q.round(6).tolist())):
            for i in range(3): edges.setdefault(tuple(sorted([(t[i], *c[i]), (t[i - 1], *c[i - 1])])), []).append(f)
        for g in edges.values():
            for f in g: near[f] += [h for h in g if h != f]
        piece = unfold(q * 1024.0, near); q += (np.stack([piece % 32, piece // 32], 1) * 1.5)[:, None]; layer.foreach_set("uv", q.ravel()); me.update()  # moved apart, so that the packing sees them as pieces
        bpy.ops.object.mode_set(mode="EDIT"); bpy.ops.mesh.select_all(action="SELECT"); bpy.ops.uv.select_all(action="SELECT"); bpy.ops.uv.pack_islands(rotate=True, margin_method="FRACTION", margin=.003, shape_method="CONCAVE"); bpy.ops.object.mode_set(mode="OBJECT")
        me.uv_layers.active.data.foreach_get("uv", uv); q = uv.reshape(n, 3, 2); u, v = q[:, 1] - q[:, 0], q[:, 2] - q[:, 0]; print("PREP unfolded into", piece.max() + 1, "pieces, texture used %.0f %%" % (50 * abs(u[:, 0] * v[:, 1] - u[:, 1] * v[:, 0]).sum()))
    return run


def evened(unwrapping, dense, least=.62, cone=58):
    """the UNWRAP `unwrapping`, after which no part of the skin starves: what a piece shrinks too much, at the end of a narrow neck, is laid out flat once more by itself. dense(centres): how much more of the texture than others a place gets"""
    def run(body):
        unwrapping(body); me = body.data; n = len(me.polygons); uv, vert, co, layer = np.empty(6 * n, np.float32), np.empty(3 * n, np.int32), np.empty(3 * len(me.vertices), np.float32), me.uv_layers.active.data; layer.foreach_get("uv", uv); me.loops.foreach_get("vertex_index", vert); me.vertices.foreach_get("co", co); q, vert = uv.reshape(n, 3, 2), vert.reshape(n, 3); q, poor = lay_out(q, co.reshape(-1, 3)[vert].astype(float), vert, dense, least, cone); layer.foreach_set("uv", q.astype(np.float32).ravel()); me.update(); print("PREP laid out again", poor.sum(), "starved faces of", n)
    return run


def lay_out(q, T, vert, dense, least, cone):
    """evened, from bare numbers: q places on the texture, T places in space, vert points of the faces' corners"""
    c = np.cross(T[:, 1] - T[:, 0], T[:, 2] - T[:, 0]); A = np.linalg.norm(c, axis=1) / 2; N = c / np.maximum(2 * A, 1e-12)[:, None]; u, v = q[:, 1] - q[:, 0], q[:, 2] - q[:, 0]; k = np.sqrt(abs(u[:, 0] * v[:, 1] - u[:, 1] * v[:, 0]) / 2 / np.maximum(A, 1e-12)); want = dense(T.mean(1)); want = want * np.median(k / want); poor = k < least * want; near = {}; q = q.astype(float).copy(); done = ~poor
    for f in np.nonzero(poor)[0]:
        for i in range(3): near.setdefault(tuple(sorted((vert[f, i], vert[f, i - 1]))), []).append(f)
    for seed in np.nonzero(poor)[0][np.argsort(-A[poor])]:
        if done[seed]: continue
        done[seed] = True; piece, todo, total = [], [seed], N[seed] * A[seed]
        while todo:
            f = todo.pop(0); piece.append(f)
            for i in range(3):
                for g in near[tuple(sorted((vert[f, i], vert[f, i - 1])))]:
                    if not done[g] and N[g] @ total > math.cos(math.radians(cone)) * np.linalg.norm(total): done[g] = True; todo.append(g); total = total + N[g] * A[g]
        m = total / np.linalg.norm(total); a = np.cross((0, 0, 1) if abs(m[2]) < .9 else (1, 0, 0), m); a /= np.linalg.norm(a); q[piece] = np.stack([T[piece] @ a, T[piece] @ np.cross(m, a)], -1) * np.median(want[piece])
    return q, poor


def atlas(me, N):
    """(place, direction, used) of every texel of the skin: N x N x 3 metres, N x N x 3 normals, N x N"""
    read = lambda items, key, w: np.array([getattr(i, key)[:] for i in items], float).reshape(-1, w); return spread(np.array([u.uv[:] for u in me.uv_layers.active.data]) * N, read(me.vertices, "co", 3), read(me.vertices, "normal", 3), [(list(f.loop_indices), list(f.vertices)) for f in me.polygons if len(f.vertices) == 3], N)


def spread(uv, co, no, faces, N):
    """atlas, from bare numbers: uv in texels, faces as (corners, points)"""
    P, D, on = np.zeros((N, N, 3), np.float32), np.zeros((N, N, 3), np.float32), np.zeros((N, N), bool)
    for l, v in faces:
        t = uv[l]; a, b = np.maximum(np.floor(t.min(0)).astype(int) - 3, 0), np.minimum(np.ceil(t.max(0)).astype(int) + 4, N); area = (t[1][0] - t[0][0]) * (t[2][1] - t[0][1]) - (t[1][1] - t[0][1]) * (t[2][0] - t[0][0])
        if abs(area) < 1e-6: continue
        y, x = np.mgrid[a[1]:b[1], a[0]:b[0]] + .5; w = np.stack([(t[j][0] - t[i][0]) * (y - t[i][1]) - (t[j][1] - t[i][1]) * (x - t[i][0]) for i, j in ((1, 2), (2, 0), (0, 1))], -1) / area; far = (w * math.sqrt(abs(area))).min(-1); box = np.s_[a[1]:b[1], a[0]:b[0]]; k = (far > -.01) | (far > -2.2) & ~on[box]; P[box][k], D[box][k] = (w @ co[v])[k], (w @ no[v])[k]; on[box] |= far > -.01
    return P, D / np.maximum(np.linalg.norm(D, axis=2, keepdims=True), 1e-9), on


def bolt(u, v, line, wide):
    """how far the points (u, v) are from a jagged line that thins out from `wide` to nothing, minus its own width there"""
    best = np.full(u.shape, 9.0, np.float32); L = np.asarray(line, float); d = np.linalg.norm(np.diff(L, axis=0), axis=1); s = np.concatenate([[0], np.cumsum(d)]) / d.sum()
    for i in range(len(L) - 1): e = L[i + 1] - L[i]; t = np.clip(((u - L[i, 0]) * e[0] + (v - L[i, 1]) * e[1]) / (e @ e), 0, 1); q = s[i] + (s[i + 1] - s[i]) * t; best = np.minimum(best, np.hypot(u - L[i, 0] - t * e[0], v - L[i, 1] - t * e[1]) - wide / 2 * np.maximum((1 - q) ** .7, .22) * np.minimum(q * 9 + .35, 1))
    return best


def soften(W, tri, back, where, rounds=10):
    """spreads the change of the weights over the neighbours, where told to"""
    e = np.unique(np.sort(np.concatenate([tri[:, [0, 1]], tri[:, [1, 2]], tri[:, [2, 0]]]), 1), axis=0); n = back.max() + 1; X, k = np.zeros((n, W.shape[1])), np.zeros(n); X[back] = W; k[back] = where; e = e[(k[e[:, 0]] > 0) | (k[e[:, 1]] > 0)]; count = np.maximum(np.bincount(e.ravel(), minlength=n), 1)
    for _ in range(rounds):
        S = np.zeros_like(X); np.add.at(S, e[:, 0], X[e[:, 1]]); np.add.at(S, e[:, 1], X[e[:, 0]]); X += (S / count[:, None] - X) * (.6 * k)[:, None]
    return np.where(np.asarray(where)[:, None] > 0, X[back] / X[back].sum(1, keepdims=True), W)  # lips lie on each other and must not grow together


def agree(co, W, where, skin, wide=.022):
    """skin that lies in several layers moves as one, or the inner layer comes out of the outer one: a point takes the mean of the weights around it, as far as told to. skin: the points that count"""
    i, X, near = np.nonzero(where * skin > 0)[0], W.copy(), co[skin]
    for part in np.array_split(i, max(len(i) // 400, 1)): g = np.exp(-((co[part, None] - near[None]) ** 2).sum(-1) / (2 * wide ** 2)); X[part] += (g @ W[skin] / g.sum(1, keepdims=True) - W[part]) * where[part, None]
    return X


ease = lambda a: (lambda u: u * u * (3 - 2 * u))(np.clip(a, 0, 1))
SLATE, GOLD = np.array([[26, 28, 34], [50, 54, 62], [78, 84, 95], [118, 126, 140], [160, 168, 180]]) / 255, np.array([[24, 17, 12], [66, 42, 18], [128, 80, 28], [190, 124, 44], [240, 188, 100]]) / 255


def tone(k, ramp):
    """colour from a ramp of five, dark to light"""
    k = np.clip(k, 0, 1) * 4; i = np.minimum(k.astype(int), 3); return ramp[i] * (1 - (k - i))[..., None] + ramp[i + 1] * (k - i)[..., None]


def hills(x, seed, n=512):
    """smooth random numbers around 0 along a line, one hill per unit"""
    r = np.random.RandomState(seed).rand(n) - .5; i = np.floor(x).astype(int); u = x - i; u = u * u * (3 - 2 * u); return (r[i % n] * (1 - u) + r[(i + 1) % n] * u) * 2


def feather(w, h, seed, length, wide, kind, belly=False):
    """paints one feather, tip to the right, leading edge at the top: h x w x 3. kind: slate, storm (slate finger with a golden inner vane), gold, tail, crest, cover (small ones that lie over the others)"""
    q = 2; y, x = np.mgrid[0:h * q, 0:w * q].astype(float) + .5; t, v = x / (w * q), y / (h * q) * 2 - 1; a = abs(v); half = wide / 2 * np.interp(t, (0, .15, .7, 1), (.6, 1, .9, .05)); R = np.random.RandomState(seed)
    s = t * length - a * half * 1.55  # barbs leave the shaft at a slant: all points with the same s lie on one
    lead = v < 0; side = np.where(lead, 0, 200); fine, mid, coarse = hills(s / .0035 + side, seed + 1), hills(s / .011 + side, seed + 2), hills(s / .045 + side, seed + 3)
    grain = .10 * fine * ease(a / .5) + .13 * mid * ease(a / .25) + .16 * coarse
    if kind in ("slate", "cover"):
        if kind == "slate": k = .40 + grain + .20 * np.exp(-((v + .42) / .30) ** 2) - .22 * ease((v - .25) / .7) - .20 * ease((.25 - t) / .25) - .30 * ease((t - .62) / .38)
        else: k = .32 + .45 * grain + .10 * np.exp(-((v + .40) / .30) ** 2) - .07 * ease((v - .25) / .7) + .06 * ease((t - .5) / .4) - .22 * ease((.50 - t) / .40)
        rgb = tone(k, SLATE)
    else:
        inner = ease((v + (.05 if kind == "storm" else .75)) / .35) if kind != "crest" else ease((t - .03) / .12); core = np.exp(-((v - .10) / np.interp(t, (0, .5, 1), (.55, .34, .2))) ** 2); bars = .5 + .5 * np.sin((s / (.115 if kind != "tail" else .10) + .35 * hills(s / .05 + side, seed + 5)) * math.tau)
        g = .62 + .9 * grain + .22 * ease((a - .55) / .35) - .42 * core - (.13 if kind != "crest" else .05) * ease((bars - .55) / .25) * ease((.92 - a) / .3) - .30 * ease((.30 - t) / .30); tip = ease((t - np.where(lead, .60, .70) - .05 * mid) / .16) if kind == "storm" else ease((t - .84 - .03 * mid) / .10); g = g * (1 - .75 * tip * (kind not in ("tail", "crest"))) + (.16 * tip if kind in ("tail", "crest") else 0) + (.10 + .30 * core - .30 * ease((.22 - t) / .2) if kind == "crest" else 0)
        k = .44 + grain + .18 * np.exp(-((v + .5) / .28) ** 2) - .25 * ease((v - .3) / .6); k = k - .34 * tip; gold = inner * (1 - tip * (.88 if kind == "storm" else .55 if kind not in ("tail", "crest") else 0)); rgb = tone(k, SLATE) * (1 - gold)[..., None] + tone(g, GOLD) * gold[..., None]
        glint = ease((a - .80) / .12) * ease((t - .12) / .2) * (1 - tip) * inner; rgb = rgb * (1 - .55 * glint[..., None]) + GOLD[3] * .55 * glint[..., None]
    rim = ease((-v - .82) / .14) * ease((.97 - t) / .1); rgb = rgb + rim[..., None] * (SLATE[4] - rgb) * (.42 if kind in ("slate", "cover", "storm") else .25)
    if kind == "cover": r = np.maximum(np.exp(-((a - .74) / .11) ** 2) * ease((t - .25) / .3), np.exp(-((t - .955) / .03) ** 2)); rgb = rgb + r[..., None] * (SLATE[3] - rgb) * .40
    # barbs that have come apart
    for _ in range(3 if kind == "cover" else 6): at, far = R.uniform(.25, .93) * length, R.uniform(.35, .75); d = abs(s - at) / .0032; m = np.exp(-d ** 2) * ease((a - far) / .2) * ((v > 0) == (R.rand() < .7)); rgb = rgb * (1 - .75 * m[..., None])
    ink = np.maximum(ease((a - .93) / .05), ease((t - .985) / .012)) if kind != "cover" else np.maximum(ease((a - .86) / .07), ease((t - .975) / .015)); rgb = rgb * (1 - (.78 * ink)[..., None])
    wide_s = (.075 if belly else .060) * np.interp(t, (0, .6, 1), (1.3, .8, .25)); shaft = np.clip(1.25 - a / wide_s, 0, 1) * ease((.99 - t) / .05); groove = np.exp(-((v - 1.9 * wide_s) / (.8 * wide_s)) ** 2) * ease((.95 - t) / .1); rgb = rgb * (1 - .45 * groove[..., None]); pale = (np.array([.86, .74, .50]) if kind != "cover" else np.array([.52, .55, .60])) * np.interp(t, (0, .55, .95), (.95, .85, .30))[..., None]; pale = pale * (.7 if belly else 1) + (.1 if belly else 0); rgb = rgb * (1 - (.85 if kind != "cover" else .5) * shaft[..., None]) + pale * (.85 if kind != "cover" else .5) * shaft[..., None]
    if belly: rgb = rgb * .86 + np.array([.20, .16, .12]) * .14 * 2
    return np.clip(rgb, 0, 1).reshape(h, q, w, q, 3).mean((1, 3))


def tiles(u, v, seed=1):
    """small feathers that lie over each other like tiles, one per unit across and down, v downwards: how bright they make the skin, around 1"""
    m, R = np.floor(v), np.random.RandomState(seed).rand(64, 64)

    def row(j):
        """how far the feather of row j reaches below the point, where across it that is, and its number"""
        q = u - .5 * (j % 2); i = np.floor(q).astype(int); r = R[i % 64, j.astype(int) % 64]; x = q - i - .5; return 1.66 + .30 * r - abs(2 * x) ** 1.7 - (v - j), x + .12 * (r - .5) * (v - j), r
    (e0, x0, r0), (e1, x1, r1) = row(m - 1), row(m); top = e0 > 0; e, x, r = np.where(top, e0, e1), np.where(top, x0, x1), np.where(top, r0, r1)  # the upper row lies on top and shades the next
    return 1 + .22 * (r - .5) + .15 * np.exp(-((e - .26) / .16) ** 2) - .26 * ease(1 - e / .12) - .08 * np.exp(-(x / .035) ** 2) * ease((e - .15) / .2) + .20 * hills(np.arctan2(x, e + .55) * 34 + 7 * r, seed) * ease(e / .3) - np.where(top, 0, .24 * np.exp(np.minimum(e0, 0) / .26))


# ---- plumage: thin closed blades that hang on bones ----

class Plumage:
    """points, faces, places on the texture (texels from the top left, one per corner of a face) and bones of everything that is built"""
    def __init__(self): self.v, self.f, self.uv, self.w = [], [], [], []

    def point(self, p, bones): self.v.append(np.asarray(p, float)); self.w.append(bones); return len(self.v) - 1

    def strip(self, a, b, ua, ub, flip=False):
        """faces between two rows of points, of which one may be a single point; ua, ub: their places on the texture"""
        n = max(len(a), len(b)); at = lambda r, j: min(j, len(r) - 1)
        for j in range(n - 1):
            q = [(a[at(a, j)], ua[at(a, j)]), (a[at(a, j + 1)], ua[at(a, j + 1)]), (b[at(b, j + 1)], ub[at(b, j + 1)]), (b[at(b, j)], ub[at(b, j)])]; q = [x for i, x in enumerate(q) if x[0] != q[i - 1][0]]; q = q[::-1] if flip else q
            for k in range(1, len(q) - 1): self.f.append((q[0][0], q[k][0], q[k + 1][0])); self.uv.append((q[0][1], q[k][1], q[k + 1][1]))

    def blade(self, at, d, n, length, shape, top, under, bones, cross=4, camber=.10, bow=0.0, sabre=0.0, tilt=0.0, thick=.005):
        """one feather from `at` along d, its back towards n: a closed lens whose rim both sides share, so that light and ink run round it. shape: (t, width of the leading vane, of the trailing vane) rows; top, under: (x, y, w, h) on the texture, without `under` it has one side only and no ink around it; bow: how far the tip bends towards the back, sabre: towards the trailing side, both in lengths; camber: how far the vanes hang down beside the shaft, in widths; tilt: leading edge up, degrees"""
        d, n = np.asarray(d, float) / np.linalg.norm(d), np.asarray(n, float); n = n - d * (n @ d); n /= np.linalg.norm(n); e = np.cross(n, d); c, s = math.cos(math.radians(tilt)), math.sin(math.radians(tilt)); n, e = n * c + e * s, e * c - n * s; us = np.linspace(-1, 1, cross + 1); rows = []
        place = lambda box, t, x: (box[0] + 1.5 + t * (box[2] - 3), box[1] + 1.5 + (x + 1) / 2 * (box[3] - 3))
        for t, lead, trail in shape:
            m = np.asarray(at) + d * length * t + e * sabre * length * t * t + n * bow * length * t * t; w = lead + trail; u = us if w > 1e-6 else np.zeros(1); b = bones(t) if callable(bones) else bones; mid = [m + e * (x * (trail if x > 0 else lead)) - n * camber * w * x * x for x in u]; h = thick / 2 * min(1, w / .03)
            up = [self.point(p + n * h * (1 - x * x), b) for p, x in zip(mid, u)]; low = [] if not under else up if len(up) == 1 else [up[0], *(self.point(p - n * h * (1 - x * x), b) for p, x in zip(mid[1:-1], u[1:-1])), up[-1]] if cross > 2 else [up[0], up[-1]]
            rows.append((up, [place(top, t, x) for x in u], low, [place(under, t, x) for x in (u if len(low) == len(u) else (-1, 1))] if under else []))
        for a, b in zip(rows, rows[1:]): self.strip(a[0], b[0], a[1], b[1], True); under and self.strip(a[2], b[2], a[3], b[3])

    def rod(self, line, box, bones, lay, sides=8):
        """a limb through (place, towards the back, half width, half thickness) rows, closed by the first and the last, which have no width; lay: (row, angle round it from the leading edge over the back) -> place in the box, 0 to 1"""
        P = [np.asarray(r[0], float) for r in line]; ring, uv = [], []
        for i, (p, n, w, h) in enumerate(line):
            d = P[min(i + 1, len(P) - 1)] - P[max(i - 1, 0)]; d /= np.linalg.norm(d); n = np.asarray(n, float) - d * (d @ n); n /= np.linalg.norm(n); e = np.cross(d, n); b = bones(i)
            r = [self.point(p, b)] if w < 1e-6 else [self.point(p + e * w * math.cos(a) + n * h * math.sin(a), b) for a in (math.tau * j / sides for j in range(sides))]; r = r if len(r) == 1 else [*r, r[0]]; ring.append(r); uv.append([(box[0] + 2 + a * (box[2] - 4), box[1] + 2 + b * (box[3] - 4)) for a, b in (lay(i, math.tau * j / sides) for j in range(len(r)))])
        for i in range(len(ring) - 1): self.strip(ring[i], ring[i + 1], uv[i], uv[i + 1], True)

    def mirrored(self, about=0.0):
        """the same on the other side of x = about, with L and R changed over"""
        o = Plumage(); swap = lambda n: n.translate(str.maketrans("LR", "RL")); o.v = [np.array([2 * about - p[0], p[1], p[2]]) for p in self.v]; o.f = [t[::-1] for t in self.f]; o.uv = [t[::-1] for t in self.uv]; o.w = [{swap(k): x for k, x in w.items()} for w in self.w]; return o

    def join(self, me, name):
        """puts what is built into the mesh, with its places on the texture"""
        import bmesh
        bm = bmesh.new(); bm.from_mesh(me); lay, paint = bm.loops.layers.uv[name], bm.loops.layers.float_color["paint"]; vs = [bm.verts.new(p) for p in self.v]
        for f, q in zip(self.f, self.uv):
            new = bm.faces.new([vs[i] for i in f]); new.smooth = True
            for l, (x, y) in zip(new.loops, q): l[lay].uv = (x / 1024, 1 - y / 1024); l[paint] = (.05, .05, .06, 1)
        bm.to_mesh(me); bm.free(); me.uv_layers[name].active = True; print("PREP built", len(self.v), "points", len(self.f), "faces of", len(me.polygons))

    def find(self, co):
        """which points of the mesh were built: from .. to; they follow each other as here, though a mouth cut later may have put its own behind them"""
        v = np.array(self.v); n = next((i for i in np.nonzero(abs(co - v[0]).max(1) < 1e-4)[0] if i + len(v) <= len(co) and abs(co[i:i + len(v)] - v).max() < 1e-4), None); assert n is not None, "what was built is not where it was built"; return n, n + len(v)

    def hang(self, co, W, at):
        """hands the points of the mesh that were built to the bones they were built with"""
        n, end = self.find(co); W[n:end] = 0
        for i, w in enumerate(self.w, n):
            for b, x in w.items(): W[i, at[b]] = x
        return W

    def __iadd__(self, o): k = len(self.v); self.v += o.v; self.f += [tuple(i + k for i in t) for t in o.f]; self.uv += o.uv; self.w += o.w; return self


def dressed(unwrapping, own, band):
    """the UNWRAP `unwrapping` for the generated skin in the lower part of the texture; then what is built joins, whose paint lies in the `band` rows above it"""
    def run(body):
        unwrapping(body); me = body.data; layer = me.uv_layers.active; uv = np.empty(2 * len(me.loops), np.float32); layer.data.foreach_get("uv", uv); uv[1::2] *= 1 - (band + 6) / 1024; layer.data.foreach_set("uv", uv); own.join(me, layer.name)
    return run
# </skin>


FLIP = np.diag([-1.0, 1, 1])


def frame(head, tail):
    """the axes of a bone as Blender lays them, as columns; the second runs along it"""
    x, y, z = (np.asarray(tail, float) - head) / np.linalg.norm(np.asarray(tail, float) - head); q = 1 + y; assert q > 1e-3, "a bone that points straight at the viewer"; return np.array([[1 - x * x / q, x, -x * z / q], [-x, y, -z], [-x * z / q, z, 1 - z * z / q]])


def basis(d, n):
    """a right-handed frame: along d, back towards n, the trailing side"""
    d = np.asarray(d, float) / np.linalg.norm(d); n = np.asarray(n, float); n = n - d * (n @ d); n = n / np.linalg.norm(n); return np.stack([d, n, np.cross(d, n)], 1)


class Wing:
    """One wing. In the model it is spread in the x-z plane, leading edge up and back to +y; everything is worked out for the left one and mirrored for the right.

    arm: its three bones; quills: [(bone, arm bone)] from the leading edge to the body; tips: {quill: bone of its outer half}; shut: {bone: (direction, where its back looks)} of the closed wing, both in the frame of the trunk"""
    def __init__(self, rig, side, arm, quills, tips, shut):
        self.s, self.arm, self.quills, self.tips = 1 if side == "L" else -1, arm, quills, tips; flip = np.array([self.s, 1, 1]); at = lambda n: (rig.T[n] - rig.H[n]) * flip; up = {**dict(quills), arm[1]: arm[0], arm[2]: arm[1]}; F = {n: basis(*shut[n]) @ basis(at(n), (0, 1, 0)).T for n in shut}
        self.fold = {n: vector(F[n] if n == arm[0] else F[up[n]].T @ F[n]) for n in shut}; self.dir = {n: math.degrees(math.atan2(at(n)[2], at(n)[0])) for n in shut}; a = [self.dir[q] for q, _ in quills]; self.mid = (max(a) + min(a)) / 2; self.rank = {q: i / (len(quills) - 1) for i, (q, _) in enumerate(quills)}
        tip = (rig.T[arm[2]] - rig.H[arm[0]]) * flip * [1, 0, 1]; self.span = tip / np.linalg.norm(tip)

    def flat(self, deg): return turn(y=-deg)
    def cup(self, n, deg): """bends a bone out of the wing's plane, + towards the belly"""; a = math.radians(self.dir[n]); return spin((math.sin(a), 0, -math.cos(a)), deg)

    def put(self, p, fold=0, lift=0, sweep=0, twist=0, elbow=0, wrist=0, fan=0, droop=0, hand=0, bend=0):
        """fold 0 as modelled, 1 shut, below 0 stretched; hand: how much more the wrist is shut than the elbow; lift up; sweep forwards; twist leading edge forwards; elbow, wrist, droop, bend: arm, hand, quills and their tips towards the belly; fan: quills apart, degrees"""
        a, f, h = self.arm; k, w, s = min(max(fold, 0), 1.1), min(max(fold + hand, 0), 1.1), max(-fold, 0); L = {n: share(self.fold[n], k if n in (a, f) else w if n == h or dict(self.quills)[n] == h else k) for n in self.fold}
        L[a] = turn(z=-sweep) @ self.flat(lift) @ spin((self.span[0], 0, self.span[2]), twist) @ self.flat(40 * s) @ L[a]; L[f] = L[f] @ self.flat(-55 * s) @ self.cup(f, elbow); L[h] = L[h] @ self.flat(45 * s) @ self.cup(h, wrist)
        for q, on in self.quills: L[q] = L[q] @ self.flat(fan * (self.dir[q] - self.mid) / 60 * (1 - .8 * (w if on == h else k))) @ self.cup(q, droop * (1 - .6 * self.rank[q]))
        for q, t in self.tips.items(): L[t] = self.cup(q, bend * (1 - .5 * self.rank[q]) + .8 * droop * (1 - self.rank[q]))
        for n, R in L.items(): p.local[n] = R if self.s > 0 else FLIP @ R @ FLIP


def above(p, bone, last, tip, floor=.03):
    """turns `bone` up until the point `tip` of the model, which hangs on the bone `last`, is not under the ground any more"""
    at, _ = world(p, bone); a, G = world(p, last); v = a + G @ (np.asarray(tip) - p.rig.H[last]) - at; n = np.linalg.norm(v)
    if at[2] + v[2] >= floor: return
    U = world(p, p.rig.P[bone])[1]; e = lambda z: math.degrees(math.asin(min(max(z / n, -1), 1))); p.local[bone] = U.T @ spin(np.cross(v, (0, 0, 1)) + [1e-9, 0, 0], e(floor - at[2]) - e(v[2])) @ U @ p.local[bone]


def rolled(p, bone, points, axis, floor=.03, most=130):
    """rolls `bone` about the axis, given in the frame of what it hangs on, the shorter way, until none of the points of the model that it carries is under the ground"""
    at, _ = world(p, bone); G = world(p, p.rig.P[bone])[1]; L = p.local[bone]; q = np.asarray(points) - p.rig.H[bone]; low = lambda a: (at + q @ (G @ spin(axis, a) @ L).T)[:, 2].min() - floor
    if low(0) >= 0: return
    for a in range(4, most, 4):
        if max(low(a), low(-a)) >= 0: side = 1 if low(a) >= 0 else -1; break
    else: return
    lo, hi = a - 4.0, float(a)
    for _ in range(6): m = (lo + hi) / 2; lo, hi = (lo, m) if low(side * m) >= 0 else (m, hi)
    p.local[bone] = spin(axis, side * hi) @ L


def leg(p, bones, goal, R, splay=0):
    """bends a leg of two bones until the foot's joint is at `goal`, with the foot turned by R; splay: knee outwards, degrees"""
    rig = p.rig; hip, knee, foot = bones; G = world(p, rig.P[hip])[1]; h = world(p, hip)[0]; u, w = rig.H[knee] - rig.H[hip], rig.H[foot] - rig.H[knee]; a, b = np.linalg.norm(u), np.linalg.norm(w)
    d = goal - h; far = np.linalg.norm(d); d = d / far; L = min(max(far, abs(a - b) * 1.02), (a + b) * .9995); x = (a * a - b * b + L * L) / (2 * L); pole = G @ (rig.H[knee] - (rig.H[hip] + rig.H[foot]) / 2); pole = pole - d * (pole @ d); pole = spin(d, splay) @ pole / np.linalg.norm(pole); k = h + d * x + pole * math.sqrt(max(a * a - x * x, 0))
    A = arc(G @ u, k - h) @ G; B = arc(A @ w, h + d * L - k) @ A; p.local[hip], p.local[knee], p.local[foot] = G.T @ A, A.T @ B, B.T @ R


class Dial:
    """Names the numbers of a pose, so that poses are vectors and blend: D(READY, pitch=10, foldL=.3); a name without its L or R sets both sides"""
    def __init__(self, names): self.names = names.split(); self.at = {n: i for i, n in enumerate(self.names)}
    def read(self, v): return SimpleNamespace(**dict(zip(self.names, v)))
    def __call__(self, base=None, **k):
        v = np.zeros(len(self.names)) if base is None else base.copy()
        for n, x in k.items():
            for m in [n] if n in self.at else [n + "L", n + "R"]: v[self.at[m]] = x
        return v


def bump(t, at, wide):
    """0, but rises to 1 at `at` and is gone `wide` seconds before and after"""
    x = (t - at) / wide; return math.cos(x * math.pi / 2) ** 2 if abs(x) < 1 else 0.0


def ramp(t, a, b): x = min(max((t - a) / (b - a), 0), 1); return x * x * (3 - 2 * x)


def step(phase, duty, half, high, roll=30, curl=45):
    """One foot of a gait, phase 0 where it touches down: (fwd, up, heel, grip). On the ground it moves back from -half to +half at an even speed and leaves it just as fast"""
    f = phase % 1
    if f < duty: s = f / duty; return -half + 2 * half * s, 0.0, roll * ramp(s, .5, 1.05), 0.0
    u = (f - duty) / (1 - duty); m = 2 * half * (1 - duty) / duty; h = lambda a, b: a + m * u + (3 * (b - a) - 3 * m) * u * u + (2 * m - 2 * (b - a)) * u ** 3
    return h(half, -half), high * math.sin(math.pi * u ** .8) ** 1.25, roll + (1.7 * roll - roll) * ramp(u, 0, .22) - (1.7 * roll + 16) * ramp(u, .22, .75) + 16 * ramp(u, .8, 1), curl * bump(u, .38, .38) - 12 * bump(u, .86, .2)


class Curve:
    """One smooth line through keys (time, pose[, speed]) that rests only where a number turns round.

    speed: how fast the key is passed, in times the average speed on the way to it: 1 to 1.5 where a blow lands; lead: seconds by which each number runs ahead of the others"""
    def __init__(self, T, loop, keys, lead):
        keys = [*keys, (T, keys[0][1])] if loop and keys[-1][0] < T else list(keys); self.T, self.loop, self.lead = T, loop, lead; self.t = np.array([k[0] for k in keys], float); self.v = np.array([k[1] for k in keys], float)
        h = np.diff(self.t)[:, None]; s = np.diff(self.v, axis=0) / h; wrap = lambda x, i: x[i:][:1] if loop else 0 * x[:1]; b, a = np.vstack([wrap(s, -1), s]), np.vstack([s, s[:1] * loop]); hb, ha = np.vstack([h[-1:], h]), np.vstack([h, h[:1]])
        with np.errstate(divide="ignore", invalid="ignore"): self.m = np.where(a * b > 0, 3 * (hb + ha) / ((2 * ha + hb) / b + (ha + 2 * hb) / a), 0)
        for i, k in enumerate(keys):
            if len(k) > 2: self.m[i] = b[i] * k[2]

    def __call__(self, t):
        q = (t + self.lead) % self.T if self.loop else np.clip(t + self.lead * min(max(min(t, self.T - t) / .2, 0), 1), 0, self.T); i = np.clip(np.searchsorted(self.t, q, "right") - 1, 0, len(self.t) - 2); c = np.arange(len(q)); h = self.t[i + 1] - self.t[i]; u = (q - self.t[i]) / h
        a, d, m, n = self.v[i, c], self.v[i + 1, c] - self.v[i, c], self.m[i, c] * h, self.m[i + 1, c] * h; return a + m * u + (3 * d - 2 * m - n) * u * u + (m + n - 2 * d) * u ** 3


class Actor:
    """Plays clips written as poses; what hangs on the body swings behind it by itself.

    body(p, v, o): turns a pose v and the small motion o on top of it into bones
    trail: [(bone, swings per second, damping, limit in degrees)], parents first
    soft: [(pose -> degrees, number it bends, gain, swings per second, damping, limit)]: numbers that lag behind others, like quills behind a wingbeat
    lead: {number: seconds}, see Curve; last(p): a last touch when everything hangs in its place"""
    STEP = 1 / 60
    def __init__(self, rig, dial, body, trail, soft=(), lead=None, last=None): self.rig, self.dial, self.body, self.trail, self.soft, self.lead, self.last, self.home = rig, dial, body, trail, soft, lead or {}, last, None

    def clip(self, T, loop, keys, sway=None, lead=None, back=True, stiff=()):
        """keys: see Curve, or t -> pose; sway: t -> small motion on top; back: ends as ready begins, otherwise everything loose comes to rest before the end; stiff: bones that do not swing here, like the legs one stands on"""
        L = np.zeros(len(self.dial.names))
        for n, x in {**self.lead, **(lead or {})}.items(): L += self.dial(**{n: x})
        line = keys if callable(keys) else Curve(T, loop, keys, L); swing = []; none = np.zeros(len(L))
        def pose(p, t, bend): v = line(t); o = sway(t) if sway else none; self.body(p, v, o + bend); return p
        def fn(p, t, _):
            if not swing: swing.append(self.swing(line, sway or (lambda t: none), pose, T, loop, back, stiff))
            B, O = swing[0]; x = t / T * (len(B) - 1); i = min(int(x), len(B) - 2); k = x - i; pose(p, t, B[i] * (1 - k) + B[i + 1] * k)
            for j, (n, *_) in enumerate(self.trail): p.local[n] = share(O[i, j] * (1 - k) + O[i + 1, j] * k) @ p.local[n]
            if self.last: self.last(p)
        if self.home is None: self.home = lambda: (fn(Pose(self.rig), 0, T), (swing[0][0][0], swing[0][1][0]))[1]
        return T, loop, fn

    def swing(self, line, sway, pose, T, loop, back, stiff):
        """lets everything loose swing through the whole clip: what `soft` adds to the pose and how far the trailing bones are turned away, at even steps"""
        N = max(2, round(T / self.STEP)); h = T / N / 4; ts = [T * i / N for i in range(N + 1)]; V = [line(t) + sway(t) for t in ts]; names = self.dial.names; B = np.zeros((N + 1, len(names))); O = np.zeros((N + 1, len(self.trail), 3)); start = None if loop else self.home()
        for drive, n, gain, f, damp, most in self.soft:
            x = np.array([drive(v) for v in V]); w = math.tau * f; y, u = (x[0], 0.0); c = self.dial.at[n]; first = start[0][c] if start else 0
            if gain: y = x[0] + first / gain
            for _ in range(6 if loop else 1):
                for i in range(N + 1):
                    for q in range(4 if i else 0): g = x[i - 1] + (x[i] - x[i - 1]) * (q + 1) / 4; u += (w * w * (g - y) - 2 * damp * w * u) * h; y += u * h
                    B[i, c] += (np.clip((y - x[i]) * gain, -most, most) - B[i, c])
        if start is not None: self.settle(B, start[0], ts, T, back)
        P = [pose(Pose(self.rig), t, b) for t, b in zip(ts, B)]; mass = {}
        for r in range(5 if loop else 1):
            for i, p in enumerate(P):
                q = Pose(self.rig); q.local, q.move, q.slid = dict(p.local), p.move, p.slid
                for j, (n, f, damp, most) in enumerate(self.trail):
                    if n in stiff: continue
                    at, G = world(q, n); up = world(q, self.rig.P[n])[1]; arm = G @ (self.rig.T[n] - self.rig.H[n]); goal = at + arm; w = math.tau * f
                    if n not in mass: turned = np.linalg.norm(start[1][j]) / most if start is not None else 0; x = at + up @ share(start[1][j], math.atanh(min(turned, .999)) / turned if turned > 1e-6 else 1) @ up.T @ arm if start is not None else goal; mass[n] = [x, np.zeros(3), goal]
                    x, u, was = mass[n]
                    for k in range(4 if i else 0): g = was + (goal - was) * (k + 1) / 4; u = u + (w * w * (g - x) - 2 * damp * w * (u - .4 * (goal - was) / (4 * h))) * h; x = x + u * h
                    v = vector(up.T @ arc(arm, x - at) @ up); a = np.linalg.norm(v); v = v * (most * math.tanh(a / most) / a if a > 1e-6 else 1); O[i, j] = v; mass[n] = [x, u, goal]; q.local[n] = share(v) @ q.local[n]
        for j, (n, *_) in enumerate(self.trail):
            if n in stiff and start is not None: O[:, j] = [start[1][j] * (1 - ramp(t, 0, .15)) for t in ts]
        if start is not None: self.settle(O, start[1], ts, T, back)
        return B, O

    def settle(self, X, home, ts, T, back):
        for i, t in enumerate(ts): k = float(ease((t - T + (.35 if back else .50)) / .35)); X[i] = X[i] * (1 - k) + home * k * back
