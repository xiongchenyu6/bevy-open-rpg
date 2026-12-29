"""What the river demon and the fire wisp share: shapes to build with, paint by place, legs, and strands that hang, trail and lick."""
import math
from .motion import Pose, arc, np

unit = lambda v: np.asarray(v, float) / max(float(np.linalg.norm(v)), 1e-9)
step = lambda x, a=0.0, b=1.0: (lambda u: u * u * (3 - 2 * u))(np.clip((np.asarray(x, float) - a) / (b - a), 0, 1))
mix = lambda a, b, k: np.asarray(a, float) * (1 - k) + np.asarray(b, float) * k


def ink(code, glow=0.0):
    """#rrggbb as the linear colour of a point, with how much it shines by itself"""
    s = np.array([int(code[i:i + 2], 16) / 255 for i in (1, 3, 5)]); return np.append(np.where(s < .04045, s / 12.92, ((s + .055) / 1.055) ** 2.4), glow)


def ramp(t, *stops):
    """colour at t of (t, colour) stops"""
    for (a, ca), (b, cb) in zip(stops, stops[1:]):
        if t <= b: return mix(ca, cb, float(step(t, a, b)))
    return stops[-1][1]


# ---- shapes ----

class Shape:
    """points with a colour and a share in bones, and the faces between them; `bare` (a small colour alpha of its own) marks what gets the coat of the generated skin over its colour"""
    def __init__(self, bare=0.0): self.bare = bare; self.v, self.c, self.w, self.f = [], [], [], []
    def point(self, p, colour, bones): self.v.append(np.asarray(p, float)); self.c.append(np.asarray(colour, float)); self.w.append(bones); return len(self.v) - 1

    def skin(self, rows, ring=True):
        """faces between neighbouring rows of points; a row of one point closes the end"""
        for a, b in zip(rows, rows[1:]):
            n = max(len(a), len(b))
            for j in range(n if ring else n - 1):
                q = [a[j % len(a)], a[(j + 1) % len(a)], b[(j + 1) % len(b)], b[j % len(b)]]; q = [x for i, x in enumerate(q) if x != q[i - 1]]
                if len(q) > 2: self.f.append(q)

    def tube(self, path, radius, colour, bones, sides=6, flat=1.0, twist=0.0, up=(0, 0, 1), tip=True, close=False):
        """along the points of `path`; radius(t), colour(t, a) and bones(t) with t from 0 to 1; flat squeezes the cross-section, twist turns it on the way"""
        path = np.asarray(path, float); n = len(path) - 1; T = np.gradient(path, axis=0); T /= np.linalg.norm(T, axis=1)[:, None]; u = np.asarray(up, float); u = unit(u - T[0] * (u @ T[0])) if np.linalg.norm(np.cross(u, T[0])) > .05 else unit(np.cross(T[0], (.3, .9, .1))); rows = []
        for i, p in enumerate(path):
            if i: u = unit(arc(T[i - 1], T[i]) @ u)
            t = i / n; r = radius(t); b = np.cross(T[i], u); k = math.radians(twist) * t; e, g = u * math.cos(k) + b * math.sin(k), b * math.cos(k) - u * math.sin(k)
            if tip and i == n: rows.append([self.point(p, colour(t, 0), bones(t))]); break
            rows.append([self.point(p + r * (e * math.cos(a) + g * flat * math.sin(a)), colour(t, a), bones(t)) for a in (math.tau * j / sides for j in range(sides))])
        if close: rows.insert(0, [self.point(path[0], colour(0, 0), bones(0))])
        self.skin(rows); return rows

    def lathe(self, profile, sides, bones, frame=np.eye(3), at=(0, 0, 0)):
        """(radius, height, colour) rows turned about the frame's z; rising rows face outwards, falling ones inwards"""
        rows = [[self.point(np.asarray(at) + frame @ np.array([r * math.cos(a), r * math.sin(a), z]), c, bones) for a in (math.tau * j / sides for j in range(sides if r > 1e-5 else 1))] for r, z, c in profile]; self.skin(rows); return rows


def adder(*shapes):
    """the ADD of a creature: colour alpha is 1 for own geometry, plus its glow"""
    def add(bm, paint):
        for s in shapes:
            vs = [bm.verts.new(p) for p in s.v]
            for f in s.f:
                q = bm.faces.new([vs[i] for i in f]); q.smooth = True
                for l, i in zip(q.loops, f): l[paint] = (*s.c[i][:3], s.bare or 1 + s.c[i][3])
    return add


def sever(bm, paint, values, away, gap=.006, most=9.0):
    """parts the generated skin where two limbs grew together, along the line where `values` (one per vertex, nan for no concern) change their sign; both sides are closed and stand `gap` apart, away(points) pointing from the negative to the positive one. Lines longer than `most` stay whole"""
    import bmesh
    uv = bm.loops.layers.uv.active; val = {v: float(x) for v, x in zip(bm.verts, values)}; cross = lambda e: val[e.verts[0]] * val[e.verts[1]] < 0
    for e in bm.edges:
        if cross(e):
            a, b = e.verts; k = val[a] / (val[a] - val[b])
            if k < .1: val[a] = 0.0
            elif k > .9: val[b] = 0.0
    for e in [e for e in bm.edges if cross(e)]: a, b = e.verts; k = val[a] / (val[a] - val[b]); val[bmesh.utils.edge_split(e, a, k)[1]] = 0.0
    side = lambda f: next((math.copysign(1, val[v]) for v in f.verts if val[v] != 0), 0.0) if not any(math.isnan(val[v]) for v in f.verts) else math.nan
    for f in list(bm.faces):
        z = [v for v in f.verts if val[v] == 0]
        if len(z) == 2 and min(val[v] for v in f.verts) < 0 < max(val[v] for v in f.verts) and not any(set(e.verts) == set(z) for e in f.edges): bmesh.utils.face_split(f, z[0], z[1])
    line = [e for e in bm.edges if len(e.link_faces) == 2 and side(e.link_faces[0]) * side(e.link_faces[1]) < 0]; left = set(line)
    while left:
        todo, run = [left.pop()], []
        while todo:
            e = todo.pop(); run.append(e)
            for k in {k for v in e.verts for k in v.link_edges} & left: left.discard(k); todo.append(k)
        if sum(e.calc_length() for e in run) > most: line = [e for e in line if e not in set(run)]
    bmesh.ops.split_edges(bm, edges=line); spot = {tuple(v.co) for v in bm.verts if v not in val or val[v] == 0}; new, move = [], {-1: set(), 1: set()}
    for s in (-1, 1):
        after = {}
        for e in bm.edges:
            if e.is_boundary and tuple(e.verts[0].co) in spot and tuple(e.verts[1].co) in spot and all(v.is_boundary for v in e.verts):
                l = e.link_loops[0]; k = next((math.copysign(1, val[v]) for v in l.face.verts if v in val and val[v] != 0 and tuple(v.co) not in spot), 0)
                if k == s: after[l.link_loop_next.vert] = l.vert
        for start in [v for v in after if v not in set(after.values())] + list(after):
            ring = [start]
            while (n := after.pop(ring[-1], None)) is not None and n is not start: ring.append(n)
            if len(ring) > 2:
                try: new.append(bm.faces.new(ring)); move[s] |= set(ring)
                except ValueError: pass
    for f in new:
        f.smooth = True; old = next((l[uv].uv.copy() for v in f.verts for l in v.link_loops if l.face not in new), (0, 0))
        for l in f.loops: l[uv].uv = old; l[paint] = (0, 0, 0, 0)
    both = move[-1] & move[1]
    for s in (-1, 1):
        vs = list(move[s] - both)
        if vs:
            for v, d in zip(vs, away(np.array([v.co for v in vs]))): v.co += type(v.co)(d * s * gap / 2)
    print("TORN apart along", len(line), "edges, closed", [len(f.verts) for f in new])
    bmesh.ops.triangulate(bm, faces=new)


def mend(bm, paint, longest, inside=lambda c: np.ones(len(c), bool)):
    """closes the holes of the generated skin whose rim is shorter than `longest`; inside(rim) says which holes"""
    import bmesh
    uv = bm.loops.layers.uv.active; left, fill = {e for e in bm.edges if e.is_boundary}, []
    while left:
        todo, rim = [left.pop()], []
        while todo:
            e = todo.pop(); rim.append(e)
            for k in {k for v in e.verts for k in v.link_edges} & left: left.discard(k); todo.append(k)
        if sum(e.calc_length() for e in rim) < longest and inside(np.array([v.co for e in rim for v in e.verts])).all(): fill += rim
    new = set(bmesh.ops.holes_fill(bm, edges=fill, sides=0)["faces"])
    for f in new:
        f.smooth = True; old = next((l[uv].uv.copy() for v in f.verts for l in v.link_loops if l.face not in new), (0, 0))
        for l in f.loops: l[uv].uv = old; l[paint] = (0, 0, 0, 0)
    print("FILLED", len(new), "more"); bmesh.ops.triangulate(bm, faces=list(new))


def graph(bm):
    """points, edges and their lengths"""
    bm.verts.index_update(); X = np.array([v.co for v in bm.verts]); E = np.array([[v.index for v in e.verts] for e in bm.edges]); return X, E, np.linalg.norm(X[E[:, 0]] - X[E[:, 1]], axis=1)


def along(n, E, L, seeds):
    """distance from the seeds along the edges"""
    d = np.full(n, 9.0); d[seeds] = 0
    for _ in range(4000):
        old = d.copy(); np.minimum.at(d, E[:, 1], old[E[:, 0]] + L); np.minimum.at(d, E[:, 0], old[E[:, 1]] + L)
        if (d == old).all(): break
    return d


def sharer(*shapes, body=None):
    """the WEIGHTS of a creature: own geometry follows the bones it was built with; body(co, W, B, faces, place) sees to the rest"""
    def weights(co, W, B, faces, place):
        W = body(co, W, B, faces, place) if body else W; own = {np.asarray(p, np.float32).tobytes(): w for s in shapes for p, w in zip(s.v, s.w)}
        for i, p in enumerate(co.astype(np.float32)):
            w = own.get(p.tobytes())
            if w: W[i] = 0; W[i, [B.index(b) for b in w]] = list(w.values())
        return W
    return weights


# ---- skin: what is seen, and its unfolding ----

def unseen(faces, keep, near, rays=64):
    """mask of the faces of the active mesh that no eye outside can see: the inner wall of a generated shell. `keep` is never asked about; near: metres a face must be able to see to stay (one per face)"""
    import bpy
    from mathutils import Vector
    from mathutils.bvhtree import BVHTree
    me = bpy.context.view_layer.objects.active.data; tree = BVHTree.FromPolygons([v.co for v in me.vertices], [p.vertices for p in me.polygons]); out = np.zeros(faces, bool); dirs = []
    for i in range(rays): z = 1 - 2 * (i + .5) / rays; t = i * 2.39996; dirs.append(Vector((math.cos(t) * math.sqrt(1 - z * z), math.sin(t) * math.sqrt(1 - z * z), z)))
    for i in np.nonzero(~keep)[0]: p = me.polygons[i]; n, c = p.normal, p.center + p.normal * 1e-4; out[i] = not any(d.dot(n) > .05 and tree.ray_cast(c, d, near[i])[0] is None for d in dirs)
    print("MOUTH kept", int(keep.sum()), "unseen", int(out.sum()), "of", faces); return out


def unwrap(dense=lambda c: np.ones(len(c)), cone=52):
    """the UNWRAP of a creature: few large pieces instead of thousands of crumbs, so four times as much of the texture reaches the skin; dense(centres) asks for more of it"""
    def run(body):
        import bmesh, bpy, heapq
        me = body.data; bm = bmesh.new(); bm.from_mesh(me); bm.faces.ensure_lookup_table(); bm.faces.index_update(); n = len(bm.faces); C, N, A = np.array([f.calc_center_median() for f in bm.faces]), np.array([f.normal for f in bm.faces]), np.array([f.calc_area() for f in bm.faces]); E = [(e.link_faces[0].index, e.link_faces[1].index, e.calc_length()) for e in bm.edges if len(e.link_faces) == 2]; near = [[] for _ in range(n)]
        for a, b, l in E: near[a].append((b, l)); near[b].append((a, l))
        i, j = np.array([(a, b) for a, b, _ in E]).T; M = N.copy()
        for _ in range(3): S = M * A[:, None]; T = S.copy(); np.add.at(T, i, S[j]); np.add.at(T, j, S[i]); M = T / np.maximum(np.linalg.norm(T, axis=1)[:, None], 1e-12)
        chart, lean, count = np.full(n, -1), math.cos(math.radians(cone)), 0
        for seed in np.argsort(-A):
            if chart[seed] >= 0: continue
            heap, total = [(0.0, int(seed), 0.0)], np.zeros(3)
            while heap:
                _, f, d = heapq.heappop(heap)
                if chart[f] >= 0: continue
                mean = unit(total) if total.any() else M[f]
                if total.any() and (M[f] @ mean < lean or N[f] @ mean < .2): continue
                chart[f] = count; total = total + M[f] * A[f]
                for g, _ in near[f]:
                    if chart[g] < 0: e = d + float(np.linalg.norm(C[g] - C[f])); heapq.heappush(heap, (e + 1.5 * (1 - float(M[g] @ mean)), g, e))
            count += 1
        while True:  # crumbs join the neighbour they share the longest edge with
            size, mean = np.bincount(chart, A, count), np.stack([np.bincount(chart, A * N[:, k], count) for k in range(3)], 1); mean /= np.maximum(np.linalg.norm(mean, axis=1)[:, None], 1e-12); edge = {}
            for a, b, l in E:
                a, b = int(chart[a]), int(chart[b])
                if a != b: edge[a, b] = edge.get((a, b), 0) + l; edge[b, a] = edge.get((b, a), 0) + l
            best = {}
            for (a, b), l in edge.items():
                if size[a] < 6e-4 * A.sum() and size[a] <= size[b] and mean[a] @ mean[b] > .05 and l > best.get(a, (0, 0))[0]: best[a] = (l, b)
            if not best: break
            to = np.arange(count); taken = set()
            for a, (l, b) in sorted(best.items(), key=lambda q: size[q[0]]):
                if a not in taken and b not in taken: to[a] = b; taken |= {a, b}
            chart = np.unique(to[chart], return_inverse=True)[1]; count = int(chart.max()) + 1
        for e in bm.edges: e.seam = bool(len(e.link_faces) != 2 or chart[e.link_faces[0].index] != chart[e.link_faces[1].index])
        bm.to_mesh(me); bm.free(); uvs = bpy.ops.uv; mode = bpy.ops.object.mode_set; owner, vert = np.empty(len(me.loops), np.int32), np.empty(len(me.loops), np.int32); me.loops.foreach_get("vertex_index", vert)
        for p in me.polygons: owner[p.loop_start:p.loop_start + p.loop_total] = chart[p.index]
        mean = np.stack([np.bincount(chart, A * N[:, k], count) for k in range(3)], 1); mean /= np.maximum(np.linalg.norm(mean, axis=1)[:, None], 1e-12); side = np.cross(mean, np.where(abs(mean[:, 2:]) < .9, (0, 0, 1.0), (1.0, 0, 0))); side /= np.maximum(np.linalg.norm(side, axis=1)[:, None], 1e-12); up = np.cross(mean, side); at = np.array([v.co for v in me.vertices])[vert]
        read = lambda: (me.uv_layers.active.data.foreach_get("uv", uv), uv.reshape(-1, 2).astype(float))[1]; write = lambda q: (me.uv_layers.active.data.foreach_set("uv", q.astype(np.float32).ravel()), me.update()); uv = np.empty(len(me.loops) * 2, np.float32); flat = np.stack([(at * side[owner]).sum(1), (at * up[owner]).sum(1)], 1) + owner[:, None] * 7.0
        me.calc_loop_triangles(); tri = np.array([t.loops[:] for t in me.loop_triangles]); of = owner[tri[:, 0]]; area3 = np.array([t.area for t in me.loop_triangles])

        def area(q): d, e = q[tri[:, 1]] - q[tri[:, 0]], q[tri[:, 2]] - q[tri[:, 0]]; return (d[:, 0] * e[:, 1] - d[:, 1] * e[:, 0]) / 2
        write(flat); mode(mode="EDIT"); bpy.ops.mesh.select_all(action="SELECT"); uvs.unwrap(method="ANGLE_BASED", fill_holes=True, margin=.001); mode(mode="OBJECT"); q = read(); a = area(q); size = np.maximum(np.bincount(of, area3, count), 1e-12); k = np.bincount(of, abs(a), count) / size; bad = np.bincount(of, np.where(abs(a) < area3 * k[of] * .04, area3, 0) + np.where(a * np.sign(np.bincount(of, a, count))[of] < 0, area3, 0), count) > .12 * size; bad |= ~np.isfinite(k) | (k < 1e-12); q[bad[owner]] = flat[bad[owner]]
        k = np.sqrt(np.bincount(of, abs(area(q)), count) / size); want = np.sqrt(np.bincount(chart, A * dense(C) ** 2, count) / np.maximum(np.bincount(chart, A, count), 1e-12)); q *= (want / np.maximum(k, 1e-9))[owner][:, None]; write(q); mode(mode="EDIT"); uvs.select_all(action="SELECT"); uvs.pack_islands(rotate=True, margin_method="FRACTION", margin=.003, shape_method="CONCAVE"); mode(mode="OBJECT")
        used = float(abs(area(read())).sum()); print("PREP unwrapped into", count, "pieces,", int(bad.sum()), "of them flat, texture used %.0f %%, %.1f mm a texel" % (used * 100, 1000 * math.sqrt(area3.sum() / used) / 1024))
    return run


# ---- paint by place ----

class Texels:
    """for every texel of the skin: the place, normal and own colour it has on the model"""
    def __init__(self, me, N):
        me.calc_loop_triangles(); m = len(me.loop_triangles); V, L = np.empty(m * 3, np.int32), np.empty(m * 3, np.int32); me.loop_triangles.foreach_get("vertices", V); me.loop_triangles.foreach_get("loops", L); V, L = V.reshape(-1, 3), L.reshape(-1, 3)
        def read(items, key, w, k=np.float32): a = np.empty(len(items) * w, k); items.foreach_get(key, a); return a.reshape(-1, w)
        self.lay(read(me.vertices, "co", 3), read(me.vertices, "normal", 3), V, read(me.uv_layers.active.data, "uv", 2)[L] * N, read(me.color_attributes["paint"].data, "color", 4)[L], N)

    def lay(self, co, no, V, uv, own, N):
        """V: points of every triangle; uv and own: texel and colour of each of its corners"""
        hit, bary = np.full((N, N), -1, np.int32), np.zeros((N, N, 3), np.float32)
        for i, t in enumerate(uv):
            a, b = np.maximum(np.floor(t.min(0)).astype(int) - 1, 0), np.minimum(np.ceil(t.max(0)).astype(int) + 1, N); D = (t[1][0] - t[0][0]) * (t[2][1] - t[0][1]) - (t[1][1] - t[0][1]) * (t[2][0] - t[0][0])
            if abs(D) < 1e-9 or (b <= a).any(): continue
            y, x = np.mgrid[a[1]:b[1], a[0]:b[0]] + .5; w1 = ((x - t[0][0]) * (t[2][1] - t[0][1]) - (y - t[0][1]) * (t[2][0] - t[0][0])) / D; w2 = ((t[1][0] - t[0][0]) * (y - t[0][1]) - (t[1][1] - t[0][1]) * (x - t[0][0])) / D; w = np.stack([1 - w1 - w2, w1, w2], 2); s = (w > -.02).all(2)
            hit[a[1]:b[1], a[0]:b[0]][s] = i; bary[a[1]:b[1], a[0]:b[0]][s] = w[s]
        self.on = hit >= 0; k, w = hit[self.on], bary[self.on][:, :, None]; self.points, self.triangles, self.at, self.normal, self.own = co, V, *(np.zeros((N, N, c.shape[-1]), np.float32) for c in (co, no, own))
        self.carry = lambda values: (values[V[k]] * w[..., 0]).sum(1)  # numbers of the points, spread over the texels that are `on`
        self.at[self.on], self.normal[self.on], self.own[self.on] = (co[V[k]] * w).sum(1), (no[V[k]] * w).sum(1), (own[k] * w).sum(1)

    def bleed(self, *maps, steps=4):
        """carries the colours over the edges of the islands"""
        known = self.on.copy(); maps = [np.asarray(m, np.float32).copy() for m in maps]
        for _ in range(steps):
            n, sums = np.zeros(known.shape, np.float32), [np.zeros_like(m) for m in maps]
            for dy, dx in ((0, 1), (0, -1), (1, 0), (-1, 0)):
                k = np.roll(known, (dy, dx), (0, 1)); n += k
                for s, m in zip(sums, maps): s += np.roll(m, (dy, dx), (0, 1)) * (k if m.ndim == 2 else k[..., None])
            new = ~known & (n > 0)
            for s, m in zip(sums, maps): m[new] = s[new] / (n[new] if m.ndim == 2 else n[new][:, None])
            known |= new
        return maps


def relief(co, tri, rounds=1):
    """for every point how the skin bends there: positive on ridges and tips, negative in folds, in 1/m"""
    _, first, back = np.unique(np.round(co, 5), axis=0, return_index=True, return_inverse=True); back = back.ravel(); X, T = co[first].astype(float), back[tri]; n = np.cross(X[T[:, 1]] - X[T[:, 0]], X[T[:, 2]] - X[T[:, 0]]); N = np.zeros_like(X)
    for c in range(3): np.add.at(N, T[:, c], n)
    N /= np.maximum(np.linalg.norm(N, axis=1), 1e-12)[:, None]; E = np.unique(np.sort(np.concatenate([T[:, [0, 1]], T[:, [1, 2]], T[:, [2, 0]]]), 1), axis=0); E = E[E[:, 0] != E[:, 1]]; d = X[E[:, 1]] - X[E[:, 0]]; k = ((N[E[:, 1]] - N[E[:, 0]]) * d).sum(1) / np.maximum((d * d).sum(1), 1e-8); m = np.bincount(E.ravel(), minlength=len(X)); r = np.bincount(E[:, 0], k, len(X)) + np.bincount(E[:, 1], k, len(X)); r /= np.maximum(m, 1)
    for _ in range(rounds): r = .5 * r + .5 * (np.bincount(E[:, 0], r[E[:, 1]], len(X)) + np.bincount(E[:, 1], r[E[:, 0]], len(X))) / np.maximum(m, 1)
    return r[back]


def noise(p, seed=0):
    """smooth noise in space, about -1 to 1"""
    p = np.asarray(p, float); i = np.floor(p).astype(np.int64); f = p - i; f = f * f * (3 - 2 * f); out = 0.0
    for c in np.ndindex(2, 2, 2):
        with np.errstate(over="ignore"): h = (i[..., 0] + c[0]) * 374761393 + (i[..., 1] + c[1]) * 668265263 + (i[..., 2] + c[2]) * 2147483647 + seed * 1274126177; h = (h ^ (h >> 13)) * 1103515245; h = (h ^ (h >> 16)) & 0xffff  # running over is what mixes the numbers
        out = out + (h / 32767.5 - 1) * np.prod([f[..., k] if c[k] else 1 - f[..., k] for k in range(3)], axis=0)
    return out


# ---- where bones are ----

def where(p, n, known=None):
    """rotation and place of a bone's head in a pose under construction; known: a dictionary that remembers the answers while the pose stays as it is"""
    if known is not None and n in known: return known[n]
    r = p.rig; up = r.P[n]
    if up is None: got = p.local[n], r.H[n] + p.move
    else: G, at = where(p, up, known); got = G @ p.local[n], at + G @ (r.H[n] - r.H[up] + p.slid.get(n, 0))
    if known is not None: known[n] = got
    return got


def aim(p, names, dirs, roll=None):
    """turns a chain so that every bone points along its direction (model axes); roll: degrees each of them turns about itself, against the one before"""
    r = p.rig; G = where(p, r.P[names[0]])[0]
    for i, (n, d) in enumerate(zip(names, dirs)):
        g = arc(G @ unit(r.T[n] - r.H[n]), unit(d)) @ G
        if roll is not None: g = about(d, roll[i]) @ g
        p.local[n] = G.T @ g; G = g


def about(axis, degrees):
    x, y, z = unit(axis); K = np.array([[0, -z, y], [z, 0, -x], [-y, x, 0]]); a = math.radians(degrees); return np.eye(3) + math.sin(a) * K + (1 - math.cos(a)) * K @ K


def leg(p, chain, goal, foot=np.eye(3), toes=0.0, out=0.0, pole=None):
    """bends hip and knee until the ankle is at `goal`; `foot` turns the sole (model axes), toes curl down by degrees, out swings the knee outwards; pole: where the knee points as the rig was built, if not as it was built"""
    hip, knee, ankle, toe = chain; r = p.rig; Gp, _ = where(p, r.P[hip]); h = where(p, hip)[1]; a, b = np.linalg.norm(r.H[knee] - r.H[hip]), np.linalg.norm(r.H[ankle] - r.H[knee])
    d = np.asarray(goal, float) - h; L = min(np.linalg.norm(d), (a + b) * .995); d = unit(d); u = (a * a - b * b + L * L) / (2 * L); e = math.sqrt(max(a * a - u * u, 0)); pole = Gp @ (r.H[knee] - (r.H[hip] + r.H[ankle]) / 2 if pole is None else pole) + np.array([out * (1 if r.H[hip][0] > r.H[r.P[hip]][0] else -1), 0, 0]); pole = unit(pole - d * (pole @ d))
    k = h + d * u + pole * e; G1 = arc(Gp @ (r.H[knee] - r.H[hip]), k - h) @ Gp; G2 = arc(G1 @ (r.H[ankle] - r.H[knee]), h + d * L - k) @ G1; side = unit(np.cross(r.T[ankle] - r.H[ankle], (0, 0, 1)))
    p.local[hip], p.local[knee], p.local[ankle] = Gp.T @ G1, G1.T @ G2, G2.T @ foot
    if toe: p.local[toe] = about(side, -toes)


# ---- strands ----

class Strand:
    """bones that hang from their parent and follow it late, each pulling the next
    pull   metres per second squared downwards (9.8 for what is heavy, less or negative for what floats)
    shape  how strongly it returns to its shape, 1/s² (a number, or one per joint)
    hold   how strongly it goes along with that shape's own speed, 1/s (a number, or one per joint)
    drag   how strongly the air holds it, 1/s
    thick  how far its middle stays above the ground (a number, or one per joint)
    sway   (t, T) -> offsets of its joints from the shape, repeating with T
    off    the first bones of the solids and the bones of the roofs it stays out of; skip: how many of its joints may be inside
    posed  the shape is what the clip bends it to, not what it was built in
    limp   nothing but its weight moves it once the creature dies
    firm   {clip: how many times stronger shape and hold are there}
    dense  {clip: how many times thicker the air is there}
    gust   {clip: metres per second the air moves for this strand alone, or t -> that}
    spring what is left of its speed when it hits the ground
    jolt   metres per second squared of its root's jerks that it feels at most
    flat   the axis across a ribbon, as built: close to the ground it lies down on its face; near: (metres above the ground where it lies, where it stands); turns: how much of that each bone does; side: 1 or -1 if it always falls to that side, 0 if both its faces are the same
    wheel  the radius on which it rolls over the ground once it has torn off
    stray  degrees every bone may at most be off its shape (a number, or one per bone)
    tears  {clip: the second at which it tears off and flies on by itself}
    rims   rings of its last bone, if that is a stiff body: (metres along it, radius) of each that touches the ground"""
    def __init__(self, bones, pull=9.8, shape=0.0, drag=1.0, thick=.01, sway=None, off=(), skip=1, hold=0.0, posed=False, limp=True, firm={}, dense={}, gust={}, spring=0.0, jolt=None, flat=None, near=(.03, .15), turns=1.0, side=0, wheel=None, stray=180.0, tears={}, rims=()):
        self.bones, self.pull, self.shape, self.drag, self.thick, self.sway, self.off, self.skip, self.hold, self.posed, self.limp, self.firm = bones, pull, shape, drag, thick, sway, off, skip, hold, posed, limp, firm; self.dense, self.gust, self.spring, self.jolt, self.flat, self.near, self.turns, self.side, self.wheel, self.stray, self.tears, self.rims = dense, gust, spring, jolt, flat, near, turns, side, wheel, stray, tears, rims


class Trail:
    """bones that stream behind their parent like hair under water, or hang from it like a cord. Every bone turns by itself to where it should point, like a damped spring that is softer from one to the next; none pulls another, so nothing folds or cracks like a whip
    quick  how fast the first and the last answer, 1/s; calm: how much of the swinging is damped, 1 all of it
    hang   how much the first and the last point down instead of the way they were built
    air    how far a metre per second of air bends the first and the last
    sway   (t, T) -> what is added to their directions, repeating with T
    supple degrees a bone may bend against the one before it beyond how it was built
    thick  how far it stays above the ground
    soft   {clip: how many times slower it answers there}
    weigh  how much what hangs swings back when its root is jerked away: 1 like a weight on a string
    soon   how many of its lengths above the ground a bone begins to level out
    limp   how far it points down once the creature dies"""
    def __init__(self, bones, quick=(28, 7), calm=.6, hang=(0, 0), air=(.02, .12), sway=None, supple=14, thick=.02, soft={}, limp=.7, weigh=0.0, soon=2.4):
        self.bones, self.quick, self.calm, self.hang, self.air, self.sway, self.supple, self.thick, self.soft, self.limp, self.weigh, self.soon = bones, quick, calm, hang, air, sway, supple, thick, soft, limp, weigh, soon


RATE, FINE = 60, 4  # poses per second that are looked at, and steps of the strands between two of them
RUB = .93  # what is left of the speed after a step of rubbing along the ground or a body
SLIP = .6  # how much of the force of a fall works against sliding on
SKID = .4  # how much of its way on the ground a torn-off thing rolls instead of sliding
LIMP = .05  # how fast a torn end gives in to what it hangs on
GRIP = 1.5  # how firmly a trail that lies on the ground keeps the way it points
DOWN = np.array([0, 0, -1.0])
units = lambda v: v / np.maximum(np.linalg.norm(v, axis=-1), 1e-9)[..., None]


def bent(d, to, limit):
    """direction d brought to within `limit` radians of `to`"""
    c = float(np.clip(d @ to, -1, 1)); return d if c >= math.cos(limit) else to * math.cos(limit) + unit(d - to * c) * math.sin(limit)


def live(clips, strands, wind={}, solid=(), roof=()):
    """the same clips with every Strand and Trail simulated: it swings behind the moves, repeats with the loops and ends where `ready` begins; in `fall` it goes limp
    wind: metres per second of the air by clip; solid: (a, b, radius) that strands marked `off` stay out of; its ends are the heads of bones, or (bone, a place as built), its radius a number or found from the pose; roof: (bone, a place, a way as built): they stay on the far side of that plane, until they tear off"""
    trails, strands = [s for s in strands if isinstance(s, Trail)], [s for s in strands if isinstance(s, Strand)]; n = max(len(s.bones) for s in strands) + 1; C = len(strands); root = lambda e: e if isinstance(e, str) else e[0]; seen, done, first = {}, {}, {}
    each = lambda v, m: np.resize(np.append(np.atleast_1d(np.asarray(v, float)), np.full(m, np.atleast_1d(v)[-1])), m); per = lambda key, m: np.stack([each(getattr(s, key), m) for s in strands])

    def watch(rig, name):
        """rotation and place of every bone that something hangs from or runs into, RATE times a second"""
        if name not in seen:
            secs, _, fn = clips[name]; N = max(2, round(secs * RATE)); need = {rig.P[s.bones[0]] for s in (*strands, *trails)} | {b for s in strands if s.posed for b in s.bones} | {root(e) for s in solid for e in s[:2]} | {s[0] for s in roof}; film = {b: (np.empty((N + 1, 3, 3)), np.empty((N + 1, 3))) for b in need}; slid = {s.bones[0]: np.zeros((N + 1, 3)) for s in (*strands, *trails)}; rads = np.empty((N + 1, len(solid)))
            for f in range(N + 1):
                p = Pose(rig); fn(p, f / N * secs, secs); known = {}
                for b in need: film[b][0][f], film[b][1][f] = where(p, b, known)
                for b in slid: slid[b][f] = p.slid.get(b, 0)
                for k, s in enumerate(solid): rads[f, k] = s[2](p) if callable(s[2]) else s[2]
            seen[name] = film, slid, rads
        return seen[name]

    def track(rig, name):
        """rest shapes, solids and roofs over the clip"""
        film, slid, rads = watch(rig, name); secs = clips[name][0]; N = len(rads) - 1; fixed = lambda b, q: film[b][1] + film[b][0] @ (np.asarray(q, float) - rig.H[b]); end = lambda e: film[e][1] if isinstance(e, str) else fixed(*e); goal = np.empty((N + 1, C, n, 3))
        for c, s in enumerate(strands):
            m = len(s.bones); up = rig.P[s.bones[0]]; built = [rig.H[b] for b in s.bones] + [rig.T[s.bones[-1]]]
            for i in range(m + 1):
                if s.posed: goal[:, c, i] = film[s.bones[i]][1] if i < m else fixed(s.bones[-1], built[-1])
                else: goal[:, c, i] = film[up][1] + np.einsum("fij,fj->fi", film[up][0], built[i] - rig.H[up] + slid[s.bones[0]] + (0 if s.sway is None else np.array([s.sway(f / N * secs, secs)[i] for f in range(N + 1)])))
            goal[:, c, m + 1:] = goal[:, c, m:m + 1]
        return goal, np.stack([np.stack([end(a), end(b)], 1) for a, b, _ in solid], 1) if solid else np.empty((N + 1, 0, 2, 3)), rads, np.stack([np.stack([fixed(b, at), film[b][0] @ unit(way)], 1) for b, at, way in roof], 1) if roof else np.empty((N + 1, 0, 2, 3))

    def run(rig, name, start=None):
        secs, loop, _ = clips[name]; goal, caps, rads, tops = track(rig, name); N = len(goal) - 1; dt = secs / N / FINE; has = np.array([[i <= len(s.bones) for i in range(n)] for s in strands]); L = np.linalg.norm(np.diff(goal[0], axis=1), axis=2)
        for c, s in enumerate(strands): L[c, :len(s.bones)] = [np.linalg.norm(rig.T[b] - rig.H[b]) if b == s.bones[-1] else np.linalg.norm(rig.H[s.bones[i + 1]] - rig.H[b]) for i, b in enumerate(s.bones)]
        gust = [s.gust.get(name, (0, 0, 0)) for s in strands]; air = lambda t: np.array([[np.add(wind.get(name, (0, 0, 0)), g(t) if callable(g) else g)] for g in gust], float); still = None if any(map(callable, gust)) else air(0)
        pull, shape, drag, thick, hold = (per(k, n)[:, :, None] for k in ("pull", "shape", "drag", "thick", "hold")); firm, dense, spring = (np.array(q, float)[:, None, None] for q in ([s.firm.get(name, 1) for s in strands], [s.dense.get(name, 1) for s in strands], [s.spring for s in strands])); drag = drag * dense; shape, hold = shape * firm, hold * firm; limp = step(np.arange(N) / N, .15, .6) if name == "fall" else np.zeros(N); loose = np.array([s.limp for s in strands])[:, None, None]; tear = np.array([s.tears.get(name, 1e9) for s in strands])
        stiff = {c: (len(s.bones) - 1, np.array(s.rims, float) / (L[c, len(s.bones) - 1], 1)) for c, s in enumerate(strands) if s.rims}; floor = thick[..., 0].copy()
        for c, (i, _) in stiff.items(): floor[c, i:i + 2] = -9

        def above(q, a, r): u = unit(q[1] - q[0])[2]; return q[0, 2] + a * (q[1, 2] - q[0, 2]) - r * math.sqrt(max(0, 1 - u * u))  # height of a ring's lowest point
        share = lambda a: np.array([1 - a, a])[:, None] / ((1 - a) ** 2 + a * a)
        held = {c: np.radians(each(s.stray, len(s.bones))) for c, s in enumerate(strands) if np.min(s.stray) < 180}; free = {c: ([k for k, s in enumerate(solid) if root(s[0]) in strands[c].off], [k for k, s in enumerate(roof) if s[0] in strands[c].off]) for c in range(C) if strands[c].off}; x, v = start if start else (goal[0].copy(), np.zeros((C, n, 3))); film = np.empty((N + 1, C, n, 3)); speed = np.diff(goal[:, :, 0], axis=0) / (dt * FINE); jerk = speed - np.concatenate([speed[-1:] if loop else speed[:1], speed[:-1]]); most = np.array([s.jolt or 1e9 for s in strands])[None, :, None] * dt * FINE; spared = (jerk - jerk / np.sqrt(1 + (jerk ** 2).sum(2, keepdims=True) / most ** 2))[:, :, None]

        def push(q, thick, a, ab, r, tops):
            """how far points must move to leave the solid they are deepest in, and the roofs"""
            o = 0 * q
            if len(a): s = np.clip(((q[:, None] - a) * ab).sum(2) / np.maximum((ab * ab).sum(1), 1e-9), 0, 1); w = q[:, None] - a - s[..., None] * ab; l = np.maximum(np.linalg.norm(w, axis=2), 1e-6); e = r + thick[:, None] - l; k = e.argmax(1); i = np.arange(len(q)); o = w[i, k] / l[i, k][:, None] * np.maximum(e[i, k], 0)[:, None]
            for at, way in tops: o = o - way * np.maximum((q + o - at) @ way + thick, 0)[:, None]
            return o
        for _ in range(max(1, math.ceil(4.5 / secs)) if loop else 1):
            film[0] = x; begin = (x.copy(), v.copy())
            for f in range(N):
                gone = f * dt * FINE >= tear; v = v + spared[f] * ~gone[:, None, None]
                for k in range(FINE):
                    u = (k + 1) / FINE; g = goal[f] * (1 - u) + goal[f + 1] * u; pace = (goal[f + 1] - goal[f]) / (dt * FINE); q = np.maximum(limp[f] * loose, gone[:, None, None]); v = v + dt * (DOWN * (pull * (1 - q) + 9.8 * q) + shape * (1 - q) * (g - x)); v = (v + dt * (drag * (still if still is not None else air((f + u) * dt * FINE)) + hold * (1 - q) * pace)) / (1 + dt * (drag + hold * (1 - q))); y = x + v * dt; y[~gone, 0] = g[~gone, 0]; rub = np.zeros((C, n), bool); hit = (y[..., 2] < floor) & (x[..., 2] > floor + 1e-4) & (v[..., 2] < -.5); fell = v.copy()
                    knock = [(c, i, a, (1 - a) * v[c, i] + a * v[c, i + 1]) for c, (i, rims) in stiff.items() for h, a in [min((above(y[c, i:i + 2], a, r), a) for a, r in rims)] if h < 0 < min(above(x[c, i:i + 2], a, r) for a, r in rims) - 1e-4]
                    for _ in range(3):
                        lies = []
                        for i in range(1, n):
                            d = y[:, i] - y[:, i - 1]; l = np.maximum(np.linalg.norm(d, axis=1), 1e-9); e = (d * (1 - L[:, i - 1] / l)[:, None]); e[~has[:, i]] = 0
                            if i > 1: y[:, i] -= e * .5; y[:, i - 1] += e * .5
                            else: w = .8 * gone[:, None]; y[:, 1] -= e * (1 - w); y[:, 0] += e * w  # a torn end is light
                        for c, (ks, rs) in free.items():
                            h = strands[c].skip; m = len(strands[c].bones) + 1; a, b = (caps[f, ks] * (1 - u) + caps[f + 1, ks] * u).transpose(1, 0, 2); rad = rads[f, ks] * (1 - u) + rads[f + 1, ks] * u; top = () if gone[c] else tops[f, rs] * (1 - u) + tops[f + 1, rs] * u
                            o = push(y[c, h:m], thick[c, h:m, 0], a, b - a, rad, top); y[c, h:m] += o; rub[c, h:m] |= o.any(1); o = push((y[c, h:m - 1] + y[c, h + 1:m]) / 2, thick[c, h + 1:m, 0], a, b - a, rad, top); y[c, h:m - 1] += o; y[c, h + 1:m] += o; rub[c, h + 1:m] |= o.any(1)  # and the middle of every bone
                        for c, (i, rims) in stiff.items():
                            for a, r in rims:
                                h = above(y[c, i:i + 2], a, r)
                                if h < 0: y[c, i:i + 2, 2] -= h * share(a)[:, 0]; lies.append((c, i, a))
                        rub |= y[..., 2] < floor; y[..., 2] = np.maximum(y[..., 2], floor); y[~gone, 0] = g[~gone, 0]
                    for c, most_ in held.items():
                        d = [y[c, i + 1] - y[c, i] for i in range(len(most_))]
                        for i, q in enumerate(d): y[c, i + 1] = y[c, i] + bent(unit(q), unit(g[c, i + 1] - g[c, i]), most_[i]) * L[c, i]
                    for i in range(1, n): d = y[:, i] - y[:, i - 1]; l = np.maximum(np.linalg.norm(d, axis=1), 1e-9); y[:, i] = np.where(has[:, i, None], y[:, i - 1] + d * (L[:, i - 1] / l)[:, None], y[:, i - 1])
                    v = np.clip((y - x) / dt, -25, 25); v[gone, 0] += LIMP * (v[gone, 1] - v[gone, 0]); v[rub] *= RUB; back = hit & (spring[..., 0] > 0); v[back, 2] = (-spring[..., 0] * fell[..., 2])[back]
                    for c, i, a in lies: v[c, i:i + 2, :2] -= (1 - RUB) * ((1 - a) * v[c, i, :2] + a * v[c, i + 1, :2]) * share(a)
                    for c, i, a, w in knock:  # it bounces off the ring it lands on, which takes most of its way sideways
                        e = float(spring[c, 0, 0]); go = math.hypot(*w[:2]); keep = max(0, 1 + SLIP * (1 + e) * w[2] / max(go, 1e-9)); v[c, i:i + 2] += (np.array([w[0] * keep, w[1] * keep, -e * w[2]]) - (1 - a) * v[c, i] - a * v[c, i + 1]) * share(a)
                    x = y
                film[f + 1] = x
        if loop: film += (film[0] - film[-1])[None] * np.linspace(0, 1, N + 1)[:, None, None, None]
        return film, begin

    def lie(rig, name, film):
        """degrees by which every bone turns about itself: a ribbon to lie flat where it is near the ground, without ever turning over from one moment to the next; a wheel as far as it rolls"""
        secs, loop, _ = clips[name]; N = len(film) - 1; out = np.zeros((N + 1, C, n - 1)); turns = per("turns", n - 1)
        for c, s in enumerate(strands):
            last = [None] * len(s.bones)
            for f in ([*range(N + 1)] * (2 if loop else 1) if s.flat is not None else []):
                G = watch(rig, name)[0][rig.P[s.bones[0]]][0][f]; had = 0.0
                for i, b in enumerate(s.bones):
                    a, e = film[f, c, i:i + 2]; d = unit(e - a); g = arc(G @ unit(rig.T[b] - rig.H[b]), d) @ G; h = np.cross((0, 0, 1), d); k = float(step(np.linalg.norm(h), .3, .8) * (1 - step((a[2] + e[2]) / 2, *s.near))) * turns[c, i]; w = g @ s.flat; q = math.degrees(math.atan2(np.cross(w, h) @ d, w @ h)); out[f, c, i] = 0
                    if s.side: turned = k * (q % 180 - (0 if s.side > 0 else 180)); out[f, c, i], had = turned - had, turned  # G stays the frame without the turns, so the angle never runs over its end
                    elif k > 0: q = (q + 90) % 180 - 90; out[f, c, i], g = max(((k * v, about(d, k * v) @ g) for v in (q, q - 180, q + 180)), key=lambda o: (0 if last[i] is None else np.sum(o[1] * last[i])) - .002 * abs(o[0]))
                    last[i] = G = g
            if name in s.tears:  # what flies by itself keeps its own way of turning, and rolls where it lies
                mid = film[:, c, len(s.bones) - 1:len(s.bones) + 1].mean(1); d = film[:, c, len(s.bones)] - film[:, c, len(s.bones) - 1]; across = units(np.cross((0, 0, 1), d)); low = (mid[1:, 2] < s.wheel * 1.25) & (abs(d[1:, 2]) < .5 * np.linalg.norm(d[1:], axis=1)); roll = np.append(0, low * (np.diff(mid, axis=0) * across[1:]).sum(1)) / s.wheel * SKID
                for f in range(N + 1):
                    G = watch(rig, name)[0][rig.P[s.bones[0]]][0][f]
                    for i, b in enumerate(s.bones):
                        d = unit(film[f, c, i + 1] - film[f, c, i]); g = arc(G @ unit(rig.T[b] - rig.H[b]), d) @ G
                        if f * secs / N > s.tears[name]: free = arc(last[i][1], d) @ last[i][0]; free = about(d, math.degrees(roll[f])) @ free if i == len(s.bones) - 1 else free; x = np.cross(d, g[:, abs(d @ g).argmin()]); y = free @ g.T @ x; out[f, c, i] = math.degrees(math.atan2(np.cross(x, y) @ d, x @ y)); g = free
                        last[i] = g, d; G = g
                out[:, c] = np.degrees(np.unwrap(np.radians(out[:, c]), axis=0))
        return out

    def stream(rig, name, s, start=None):
        """directions of a trail's bones"""
        secs, loop, _ = clips[name]; film, slid, _ = watch(rig, name); G, at = film[rig.P[s.bones[0]]]; N = len(G) - 1; m = len(s.bones); u = np.arange(m) / max(m - 1, 1); H = np.array([rig.H[b] for b in s.bones]); L = np.linalg.norm(np.array([rig.T[b] for b in s.bones]) - H, axis=1); built = units(np.array([rig.T[b] for b in s.bones]) - H); dt = secs / N / FINE
        quick = s.quick[0] * (s.quick[1] / s.quick[0]) ** u / s.soft.get(name, 1); hang, air = (mix(q[0], q[1], u)[:, None] for q in (s.hang, s.air)); dead = step(np.arange(N + 1) / N, .25, .62) if name == "fall" else np.zeros(N + 1); sit = at[:, None] + np.einsum("fij,mj->fmi", G, H - rig.H[rig.P[s.bones[0]]]); speed = np.gradient(sit, secs / N, axis=0)
        if loop: speed[0] = speed[-1] = (sit[1] - sit[-2]) / (2 * secs / N)
        jerk = np.gradient(speed, secs / N, axis=0) * s.weigh; jerk /= np.sqrt(1 + (jerk ** 2).sum(2) / 100)[..., None]
        if loop: jerk[0] = jerk[-1] = (jerk[1] + jerk[-2]) / 2
        blow = (np.asarray(wind.get(name, (0, 0, 0)), float) - speed) * air; blow /= np.sqrt(1 + (blow ** 2).sum(2) / .81)[..., None]; goal = np.einsum("fij,mj->fmi", G, built); goal = goal + (units(DOWN * 9.8 - jerk) - goal) * np.maximum(hang, dead[:, None, None] * s.limp) + blow * (1 - .7 * dead[:, None, None])
        if s.sway is not None: goal = goal + np.array([s.sway(f / N * secs, secs) for f in range(N + 1)]) * (1 - dead[:, None, None])
        goal = units(goal); x, v = start if start else (goal[0].copy(), np.zeros((m, 3))); out = np.empty((N + 1, m, 3)); q = quick[:, None]
        for _ in range(max(1, math.ceil(4.5 / secs)) if loop else 1):
            out[0] = x; begin = (x.copy(), v.copy())
            for f in range(N):
                k = 1 + 1.2 * dead[f]
                for j in range(FINE): w = (j + 1) / FINE; v = (v + dt * (q * k) ** 2 * (goal[f] * (1 - w) + goal[f + 1] * w - x)) / (1 + 2 * dt * s.calm * k * q * k); v -= x * (v * x).sum(1)[:, None]; x = units(x + v * dt)
                out[f + 1] = x
        if loop: out = units(out + (out[0] - out[-1])[None] * np.linspace(0, 1, N + 1)[:, None, None])
        return out, begin, (dead, s, G, at, slid[s.bones[0]], built, L, H[0] - rig.H[rig.P[s.bones[0]]])

    def settle(out, loop, dead, s, G, at, slid, built, L, start):
        """no bone bends further than it may, and none goes into the ground: it comes down to it in a curve, and what lies there does not spin round but is dragged along"""
        most = math.radians(s.supple); kernel = np.exp(-(np.arange(-4, 5) / 2.0) ** 2); kernel /= kernel.sum(); out = out.copy()
        for again in range(2):
            laid = [np.zeros(2)] * len(built)
            for f in range(len(out)):
                z = float((at[f] + G[f] @ (start + slid[f]))[2]); to = G[f] @ built[0]; aside = (G[f] @ built.mean(0))[:2]
                for i in range(len(built)):
                    d = out[f, i] if again else bent(out[f, i], to, most * (1.6 + 7 * dead[f] if i == 0 else 1 + 1.7 * dead[f])); least = min((s.thick - z) / (L[i] * s.soon), .9) if z > s.thick else min((s.thick - z) / L[i], .9)
                    low = float(d[2] < least if loop else step(least - d[2], -.15, .05))
                    if low: side = d[:2] + low * (.3 * aside + (0 if loop else GRIP * laid[i])); rise = max(d[2], least); d = np.append(side / max(np.hypot(*side), 1e-9) * math.sqrt(1 - rise * rise), rise)
                    laid[i] = d[:2] / max(np.hypot(*d[:2]), 1e-9)
                    out[f, i] = d; z += L[i] * d[2]; to = arc(G[f] @ built[i], d) @ G[f] @ built[i + 1] if i < len(built) - 1 else to
            if dead.any() and not again: out = units(sum(k * out[np.clip(np.arange(len(out)) + j, 0, len(out) - 1)] for j, k in zip(range(-4, 5), kernel)))  # what is pressed to the ground does not jump
        return out

    def simulated(rig, name):
        if name not in done:
            secs, loop, _ = clips[name]; back = (lambda m: step(np.linspace(0, secs, m), secs - min(.38, secs * .45), secs)); hair = []
            if loop: film = run(rig, name)[0]
            else:
                if "" not in first: first[""] = run(rig, "ready")
                still, speed = first[""][0][0], first[""][1][1]; film = run(rig, name, (still.copy(), speed.copy()))[0]
                if name != "fall": k = back(len(film))[:, None, None, None]; film = film * (1 - k) + still * k
            for c, s in enumerate(trails):
                if loop: out, _, seat = stream(rig, name, s)
                else:
                    if c not in first: first[c] = stream(rig, "ready", s)[1]
                    out, _, seat = stream(rig, name, s, first[c])
                    if name != "fall": k = back(len(out))[:, None, None]; out = units(out * (1 - k) + first[c][0] * k)
                hair.append(settle(out, loop, *seat))
            done[name] = film, lie(rig, name, film), hair
        return done[name]

    def wrap(name, fn):
        def pose(p, t, T):
            fn(p, t, T); film, rolls, hair = simulated(p.rig, name); u = min(max(t / T, 0), 1) * (len(film) - 1); i = min(int(u), len(film) - 2); at = lambda a: a[i] * (1 - u + i) + a[i + 1] * (u - i); x, roll = at(film), at(rolls)
            for c, s in enumerate(strands):
                if name in s.tears: b = s.bones[0]; up = p.rig.P[b]; G, a = where(p, up); p.slid[b] = G.T @ (x[c, 0] - a) - (p.rig.H[b] - p.rig.H[up])
                aim(p, s.bones, np.diff(x[c, :len(s.bones) + 1], axis=0), None if s.flat is None and not s.wheel else roll[c])
            for s, d in zip(trails, hair): aim(p, s.bones, at(d))
        return pose
    return {k: (secs, loop, wrap(k, fn)) for k, (secs, loop, fn) in clips.items()}


# ---- timing ----

class Flow:
    """a smooth line through (time, values) keys that stops only where a value turns back; with T it repeats"""
    def __init__(self, ks, T=None):
        ks = sorted(((float(a), np.atleast_1d(np.asarray(b, float))) for a, b in ks), key=lambda k: k[0]); x, y = np.array([k[0] for k in ks]), np.array([k[1] for k in ks])
        if T: x, y = np.concatenate([x[-2:] - T, x, x[:2] + T]), np.concatenate([y[-2:], y, y[:2]])
        elif len(x) < 2: x, y = np.array([x[0], x[0] + 1]), np.repeat(y, 2, 0)
        h = np.diff(x); d = np.diff(y, axis=0) / h[:, None]; m = np.zeros_like(y); w, v = (2 * h[1:] + h[:-1])[:, None], (h[1:] + 2 * h[:-1])[:, None]
        with np.errstate(divide="ignore", invalid="ignore"): m[1:-1] = np.where(d[:-1] * d[1:] > 0, (w + v) / (w / d[:-1] + v / d[1:]), 0)
        self.x, self.y, self.m, self.T = x, y, np.nan_to_num(m), T

    def __call__(self, t):
        """values at t, which may be one time for every element"""
        t = np.broadcast_to(np.asarray(t, float), self.y.shape[1:]); t = self.x[2] + (t - self.x[2]) % self.T if self.T else np.clip(t, self.x[0], self.x[-1]); i = np.clip(np.searchsorted(self.x, t, side="right") - 1, 0, len(self.x) - 2); h = self.x[i + 1] - self.x[i]; u = (t - self.x[i]) / h; e = np.arange(self.y.shape[1]); a, b, p, q = self.y[i, e], self.y[i + 1, e], self.m[i, e] * h, self.m[i + 1, e] * h
        return a + u * p + u * u * (3 * (b - a) - 2 * p - q) + u ** 3 * (p + q - 2 * (b - a))


V = lambda *v: np.array(v, float)
pose = lambda base, **new: {**base, **{k: np.asarray(v, float) for k, v in new.items()}}
swing = lambda t, T, lag=0.0: np.sin(math.tau * (t / T - np.asarray(lag, float)))
puff = lambda t, a, b, c, d: float(step(t, a, b) * (1 - step(t, c, d)))  # rises from a to b, falls from c to d
shiver = lambda t, hz, lag=0.0: np.sin(math.tau * hz * t - np.asarray(lag, float)) * .7 + np.sin(math.tau * hz * .63 * t + 1 - np.asarray(lag, float)) * .3


def blow(base, T, lag, end=True, layer=None, **keys):
    """a move that happens once: keys (time, values) of the controls, from the pose `base` back to it
    lag: seconds every further joint of a control comes later; layer(t, pose): what trembles on top"""
    flows = {k: Flow([(0, base[k]), *((t, v) for t, v in ks), *([(T, base[k])] if end and ks[-1][0] < T else [])]) for k, ks in keys.items()}

    def at(t, T):
        free = float(step(t, 0, .15) * (1 - step(t, T - .35, T) if end else 1)); c = {**base, **{k: f(t - lag.get(k, 0) * free * np.arange(len(base[k]))) for k, f in flows.items()}}
        return layer(t, c) if layer else c
    return at


# ---- curves and the bones along them ----

def curve(points, n):
    """n + 1 points at equal distances along a smooth line through the given ones"""
    P = np.asarray(points, float); P = np.vstack([2 * P[0] - P[1], P, 2 * P[-1] - P[-2]]); out = []
    for i in range(1, len(P) - 2):
        a, b, c, d = P[i - 1:i + 3]
        for u in np.linspace(0, 1, 24, endpoint=False): out.append(.5 * (2 * b + (c - a) * u + (2 * a - 5 * b + 4 * c - d) * u * u + (3 * b - a - 3 * c + d) * u ** 3))
    out = np.array(out + [P[-2]]); s = np.append(0, np.cumsum(np.linalg.norm(np.diff(out, axis=0), axis=1))); return np.stack([np.interp(np.linspace(0, s[-1], n + 1), s, out[:, k]) for k in range(3)], 1)


def links(name, parent, points, n):
    """n bones of equal length along a curve"""
    P = curve(points, n); return [(f"{name}{i + 1}", f"{name}{i}" if i else parent, tuple(P[i]), tuple(P[i + 1])) for i in range(n)]


def share(name, n, root=None):
    """bones(t) for a tube along `links`: every point follows the two nearest links, its first bit the root"""
    def bones(t):
        x = np.clip(t * n - .5, 0, n - 1); i = min(int(x), n - 2) if n > 1 else 0; k = float(step(x - i)) if n > 1 else 0.0; w = {f"{name}{i + 1}": 1 - k, f"{name}{i + 2}": k} if n > 1 else {f"{name}1": 1.0}
        if root: q = float(step(t * n, .5, 0)); w = {b: v * (1 - q) for b, v in w.items()} | {root: q}
        return {b: v for b, v in w.items() if v > .003}
    return bones
