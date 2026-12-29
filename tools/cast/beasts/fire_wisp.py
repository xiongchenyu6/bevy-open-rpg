"""Fire wisp: a haunted paper lantern. One burning eye, a torn grin that shines from within, a tongue like an old rag, and a mop of fire for hair. All of it is built here; of the generated model only the design was good."""
import math
from .chains import Shape, Strand, Texels, Trail, V, about, adder, aim, blow, curve, ink, links, live, mix, noise, np, pose, puff, ramp, share, sharer, shiver, step, swing, unit, unwrap, where
from .motion import Rig, turn

HEIGHT = 1.35

# ---- the paper: heights, girth, and the line of the grin ----
HIGH, DEEP, MID, RIBS = .885, .385, .635, 11
GRIN, CORNER, GAPE = .515, 46, .036  # height of the mouth in front, degrees round the side where it ends, and how far its lips stand from that line


def girth(z):
    """radius of the paper at a height, without its folds"""
    return .325 * np.sqrt(np.maximum(1 - ((np.asarray(z, float) - MID) / np.where(np.asarray(z) > MID, .2818, .2748)) ** 2, 0))


spot = lambda deg, z, r: np.array([r * math.sin(math.radians(deg)), -r * math.cos(math.radians(deg)), z])  # degrees from the front to its left
line = lambda deg: GRIN + .125 * (np.minimum(abs(np.asarray(deg, float)), CORNER) / CORNER) ** 1.7
jag = lambda deg, k: .0065 * (2 * abs((np.asarray(deg, float) * .083 + k) % 1 - .5) * 2 - 1) + .004 * np.sin(np.asarray(deg, float) * .71 + 5 * k)  # torn paper


def lip(deg, side):
    """height of the torn edge above (1) or below (-1) the mouth"""
    q = max(0.0, 1 - (abs(deg) / CORNER) ** 2); return float(line(deg) + side * GAPE * q ** .7 + jag(deg, .3 if side > 0 else .77) * min(1, q * 4))


# ---- bones ----
EYE, BALL = np.array([0, -.262, .700]), .080; LEVELS = {"bu1": .8433, "bu2": .7600, "bu3": .6767, "bd1": .5933, "bd2": .5100, "bd3": .4267}
TONGUE = [(0, -.040, .484), (0, -.158, .492), (0, -.262, .4930), (0, -.310, .462), (0, -.325, .385), (0, -.320, .285), (0, -.316, .185), (0, -.316, .085), (0, -.318, -.015)]  # its joints; the third lies on the lower lip
TASSEL = [(0, 0, .278), (0, 0, .21), (0, 0, .14), (0, 0, .07), (0, 0, -.005)]
CHARM = [spot(66, z, r) for z, r in ((.715, .338), (.650, .345), (.580, .344), (.505, .340))]
# hair: degrees round, how far from the middle, height, width, how far it leans outwards, twist
FLAMES = [(20, .012, .43, .078, .02, 120), (-18, .076, .335, .068, .16, -100), (52, .080, .27, .063, .24, 110), (118, .076, .325, .067, .20, -130), (182, .076, .29, .065, .22, 95), (246, .078, .345, .068, .18, -110), (-62, .084, .235, .058, .30, 100), (15, .108, .165, .044, .42, 80), (150, .108, .175, .044, .40, -80)]


def hair(k):
    """line of a tongue of fire"""
    deg, r, h, w, out, _ = FLAMES[k]; o, side = spot(deg, 0, 1), spot(deg + 90, 0, 1); return [spot(deg, .930, r) + o * h * out * u ** 1.4 + side * h * .080 * math.sin(math.tau * (.85 * u + .23 * k)) * u + np.array([0, 0, h * u]) for u in np.linspace(0, 1, 13)]


BONES = [("root", None, (0, 0, 0), (0, 0, .2)), ("core", "root", (0, 0, MID), (0, 0, MID + .1)), ("up", "core", (0, 0, MID), (0, 0, .80)), ("top", "up", (0, 0, HIGH), (0, 0, .965)), ("maw", "core", (0, .10, .56), (0, -.32, .46)), ("base", "maw", (0, 0, DEEP), (0, 0, .315))]
BONES += [(n, "up" if n[1] == "u" else "maw", (0, 0, z), (0, 0, z + .04)) for n, z in LEVELS.items()] + [("socket", "up", tuple(EYE), tuple(EYE + (0, -.12, 0)))] + [(n, "socket", tuple(EYE), tuple(EYE + (0, -.11, 0))) for n in ("eye", "lid_u", "lid_d")] + [(n, "socket", (x, EYE[1], .815), (x, EYE[1] - .11, .815)) for n, x in (("brow_l", .065), ("brow_r", -.065))]
BONES += [(f"tongue{i + 1}", f"tongue{i}" if i else "maw", a, b) for i, (a, b) in enumerate(zip(TONGUE, TONGUE[1:]))] + links("tass", "base", TASSEL, 4) + links("charm", "up", CHARM, 3) + [(f"burn{k}", "top", tuple(hair(k)[0]), tuple(hair(k)[0] + (0, 0, .04))) for k in range(len(FLAMES))] + [b for k in range(len(FLAMES)) for b in links(f"fire{k}_", f"burn{k}", hair(k), 4)] + [("pilot", "base", (.02, .02, .40), (.02, .02, .44)), ("coals", "top", (0, 0, .926), (0, 0, .966))]
# what shines is a skin of its own over a dark one, on bones that can draw it together to nothing: so the light goes out. The burning cracks glow on for a while after it
SHINE = (*list(LEVELS)[:3], "top", *list(LEVELS)[3:], "base"); GLEAMS = tuple(LEVELS); BONES += [(p + n, n, (0, 0, MID), (0, 0, MID + .04)) for p, ns in (("lit_", SHINE), ("glim_", GLEAMS)) for n in ns] + [("halo", "socket", (0, 0, MID), (0, 0, MID + .04))]


def paper(deg, z, part):
    """what a point of the paper follows: the fold it lies in; above the mouth the upper half, below it the lower one"""
    names, zs = list(LEVELS), np.array(list(LEVELS.values())); w = np.zeros(6); i = int(np.clip(np.searchsorted(-zs, -z) - 1, 0, 4)); k = float(np.clip((zs[i] - z) / (zs[i] - zs[i + 1]), 0, 1)); w[i], w[i + 1] = 1 - k, k; inside = float(1 - step(abs(deg), CORNER * .6, CORNER + 2))
    if part > 0: over = w[3:].sum() * inside; w[3:] *= 1 - inside; w[2] += over
    if part < 0: over = w[:3].sum() * inside; w[:3] *= 1 - inside; w[3] += over
    rim = float(step(z, .846, HIGH)) if z > MID else float(step(z, .424, DEEP)); return {n: v for n, v in {**{n: v * (1 - rim) for n, v in zip(names, w)}, "top" if z > MID else "base": rim}.items() if v > .004}


lit = lambda w: {{"socket": "halo"}.get(n, "lit_" + n): v for n, v in w.items()}  # the same place on the skin that shines


def dents(deg, z):
    """how deep the dark skin is crushed there: sharp creases with hollows between them, none at its edges"""
    q = spot(deg, z, .32); edge = float(step(min(HIGH - z, z - DEEP), .004, .055)) * (float(step(min(abs(z - lip(deg, 1)), abs(z - lip(deg, -1))), .004, .05)) if abs(deg) < CORNER else float(step(abs(deg), CORNER, CORNER + 12)) if abs(z - lip(CORNER, 1)) < .05 else 1.0)
    return edge * (.022 * abs(float(noise(q * 6.5, 31))) ** .8 + .009 * abs(float(noise(q * 15, 32))))


def skin_at(deg, z, off=0.0, crushed=False):
    """a point of the paper: ribs, the hollows between them, and what age did to its shape"""
    u = (z - DEEP) / (HIGH - DEEP) * RIBS % 1; rib = math.exp(-(min(u, 1 - u) / .10) ** 2); p = spot(deg, z, float(girth(z)) - .0085 * (1 - (2 * u - 1) ** 2) + .0035 * rib + off - (dents(deg, z) if crushed else 0)); return p + p * (1, 1, 0) * .012 * float(noise(spot(deg, z, .3) * 5.0, 7))


# ---- shapes; colours that stand for something painted later ----
PAPER, WITHIN, FIERY, CLOTH, YELLOW, DARK = ((*c, 0) for c in ((1, 0, 1), (0, 1, 1), (0, 1, 0), (0, 0, 1), (1, 1, 0), (.5, 0, 1)))
CRACKS = [[(17, .842), (23, .822), (21, .806), (31, .790), (36, .797), (43, .775)], [(-29, .742), (-37, .752), (-41, .733), (-52, .741), (-58, .722), (-66, .728)], [(80, .604), (88, .613), (93, .600), (104, .611), (110, .594)], [(-58, .604), (-64, .590), (-73, .597), (-78, .578), (-90, .585)], [(-22, .442), (-26, .425), (-20, .413), (-25, .398)],
          [(150, .80), (158, .775), (152, .757), (166, .733), (161, .712), (172, .690)], [(196, .56), (205, .575), (214, .556), (226, .570), (238, .552)], [(118, .53), (126, .512), (121, .495), (132, .470), (128, .452)], [(262, .70), (270, .682), (266, .662), (279, .640)]]
IRON, WORN, SOOT = ink("#1b1a1d"), ink("#4a464b"), ink("#0d0b0c")
COLUMNS = sorted({*np.linspace(-CORNER, CORNER, 31), *np.linspace(CORNER, 360 - CORNER, 28)[1:-1]})


def sheet(s, heights, off, colour, dress, inwards=False, crushed=False):
    """the skin of the lantern, cut open along the grin; returns the torn edges"""
    ids, edge, n = {}, {1: [], -1: []}, len(COLUMNS); wrap = lambda d: d if d <= 180 else d - 360; mouth = [abs(wrap(d)) < CORNER - 1e-6 for d in COLUMNS]; corner = [abs(abs(wrap(d)) - CORNER) < 1e-6 for d in COLUMNS]

    def at(j, z, part, key):
        if key not in ids:
            d = wrap(COLUMNS[j]); ids[key] = s.point(skin_at(d, z, off, crushed), colour, dress(paper(d, z, part)))
        return ids[key]

    def pick(j, i, part):
        """the point of column j at row i, for the piece above or below the mouth"""
        z = heights[i]
        if mouth[j] or corner[j]:
            q = lip(wrap(COLUMNS[j]), part)
            if (z - q) * part < .005: return at(j, q, part, (j, "lip", part if mouth[j] else 0))
        return at(j, z, part if mouth[j] else 0, (j, i))
    for j in range(n):
        k = (j + 1) % n; free = mouth[j] or mouth[k]
        for i in range(len(heights) - 1):
            for part in ((1, -1) if free or corner[j] or corner[k] else (0,)):
                if part and not free:  # beside a corner of the mouth: that one point more
                    c = j if corner[j] else k; q = lip(wrap(COLUMNS[c]), 1)
                    if part < 0: continue
                    a, b, e, d = at(j, heights[i], 0, (j, i)), at(k, heights[i], 0, (k, i)), at(k, heights[i + 1], 0, (k, i + 1)), at(j, heights[i + 1], 0, (j, i + 1)); f = [a, b, e, d]
                    if heights[i] + .005 <= q < heights[i + 1] - .005 or heights[i] < q < heights[i + 1]: m = at(c, q, 1, (c, "lip", 0)); f = [a, b, m, e, d] if c == k else [a, b, e, d, m]
                else: f = [pick(j, i, part), pick(k, i, part), pick(k, i + 1, part), pick(j, i + 1, part)] if part else [at(j, heights[i], 0, (j, i)), at(k, heights[i], 0, (k, i)), at(k, heights[i + 1], 0, (k, i + 1)), at(j, heights[i + 1], 0, (j, i + 1))]
                f = [v for q, v in enumerate(f) if v != f[q - 1]]
                if len(set(f)) > 2: s.f.append(f[::-1] if inwards else f)
    for part in (1, -1): edge[part] = [(ids[j, "lip", part if mouth[j] else 0]) for j in sorted((j for j in range(n) if mouth[j] or corner[j]), key=lambda j: wrap(COLUMNS[j]))]
    return edge


def swollen(x, z, up):
    """a place on the front of the paper, so far above it"""
    q = np.array([x, -math.sqrt(max(float(girth(z)) ** 2 - x * x, 1e-6)), z]); return q + unit(q - (0, 0, MID)) * up


def lantern():
    """paper that shines, with an inner side and a smouldering edge between them; close under both the same once more, crushed and dark, with the cracks that glow on in it; both iron rims, and embers in them"""
    s = Shape(); step_ = (HIGH - DEEP) / RIBS; soot = ink("#0f0707"); half = [DEEP + step_ * k * .5 for k in range(2 * RIBS + 1)]
    for dress, off, rows, mark, within, inner, burn in ((lit, 0, [DEEP + step_ * (k + u) for k in range(RIBS) for u in (0, .14, .5, .86)] + [HIGH], PAPER, -.0110, WITHIN, (ink("#ff9a2c", 1), ink("#7a1a06", .6))), (dict, -.0034, half, DARK, -.0076, soot, (soot, soot))):
        out, inn = sheet(s, rows, off, mark, dress, crushed=off < 0), sheet(s, half, within, inner, dress, True, True)
        for part in (1, -1): a, b = ([s.point(s.v[i], c, s.w[i]) for i in e] for e, c in ((out[part], burn[1]), (inn[part], burn[0]))); s.skin([b, a] if part > 0 else [a, b], ring=False)
    for ln in CRACKS:
        path = np.array(ln, float); far = np.linspace(0, 1, 4 * len(ln)); at = np.stack([np.interp(far, np.linspace(0, 1, len(ln)), path[:, k]) for k in (0, 1)], 1); wide = .0052 * np.sin(math.pi * np.clip(far * .94 + .05, 0, 1)) ** .5; rows = []
        for (d, z), g, w in zip(at, np.gradient(at, axis=0), wide):
            n = np.array([-g[1], math.radians(g[0]) * float(girth(z))]); n /= max(np.hypot(*n), 1e-9); d = d if d <= 180 else d - 360; b = {"glim_" + k: v for k, v in paper(d, float(np.clip(z, .43, .84)), 1 if z > .52 else -1).items()}
            rows.append([s.point(skin_at(d + math.degrees(w * e * n[0] / float(girth(z))), z + w * e * n[1], up, True), ink(c, l), b) for e, up, c, l in ((-1, -.0032, "#35090a", .05), (0, -.0012, "#e0480f", .80), (1, -.0032, "#35090a", .05))])
        s.skin(rows, ring=False)
    ring = lambda *rows: [(r, z, c) for r, z, c in rows]; ember, ash = ink("#ff7a1c", 1), ink("#5e1407", .5)
    s.lathe(ring((.146, .866, SOOT), (.161, .870, IRON), (.162, .884, WORN), (.154, .889, IRON), (.153, .918, IRON), (.154, .946, IRON), (.162, .951, WORN), (.163, .966, WORN), (.152, .971, IRON), (.139, .967, SOOT), (.137, .922, SOOT), (.09, .910, ink("#241a18")), (0, .906, ink("#1a1312"))), 28, {"top": 1.0})
    s.lathe(ring((.1355, .929, ash), (.118, .927, ink("#c8380e", .8)), (.085, .924, ember), (0, .921, ember)), 24, {"coals": 1.0})
    for k in range(11):  # burnt lumps on it
        o = spot(137.5 * k, .912 + .004 * (k % 3), .122 * math.sqrt((k + .4) / 11)); r = .021 + .007 * math.sin(k * 2.1); F = turn(*(60 * np.sin([k, 2 * k, 3 * k]))); s.lathe([(0, -.7 * r, SOOT), (.8 * r, -.35 * r, SOOT), (r, .1 * r, ink("#1d1615")), (.6 * r, .55 * r, ink("#2b2220")), (0, .7 * r, ink("#3a302d"))], 6, {"top": 1.0}, frame=F, at=o)
    s.lathe(ring((0, .312, IRON), (.110, .310, SOOT), (.126, .308, IRON), (.139, .312, WORN), (.140, .327, IRON), (.133, .332, IRON), (.132, .368, IRON), (.140, .373, WORN), (.141, .388, WORN), (.133, .396, SOOT), (.118, .391, SOOT), (0, .386, SOOT)), 28, {"base": 1.0}); s.lathe(ring((.1185, .394, ash), (.09, .3925, ink("#c8380e", .8)), (0, .390, ember)), 28, {"lit_base": 1.0})
    s.lathe([(0, .8795, ash), (.147, .879, ash)][::-1], 20, {"top": 1.0})
    for z, r, b in ((.932, .152, "top"), (.350, .131, "base")):
        for k in range(8):
            o = spot(22.5 + 45 * k, 0, 1); F = np.stack([np.cross((0, 0, 1), o), (0, 0, 1), o], 1); s.lathe([(.0105, -.002, IRON), (.0095, .004, WORN), (.005, .0078, WORN), (0, .0088, WORN)], 7, {b: 1.0}, frame=F, at=spot(22.5 + 45 * k, z, r))
    for a, lean in ((0, .012), (96, -.010)):  # the wire the tassel hangs on
        o = spot(a + 90, 0, 1); s.tube(curve([o * .142 + (0, 0, .352), o * .150 + (0, 0, .315), o * .085 + (0, lean, .280), (0, 0, .274), -o * .085 + (0, lean, .280), -o * .150 + (0, 0, .315), -o * .142 + (0, 0, .352)], 20), lambda t: .0042, lambda t, q: SOOT, lambda t: {"base": 1.0}, sides=5, up=(0, 1, 0), tip=False)
    return s


def face():
    """the eye, its two lids, the swollen paper round it, and the fangs"""
    s = Shape(); A = np.stack([(1.0, 0, 0), (0, 0, 1.0), (0, -1.0, 0)], 1); s.lathe([(BALL * math.sin(a), BALL * math.cos(a), FIERY) for a in np.linspace(math.radians(100), 0, 13)], 26, {"eye": 1.0}, frame=A, at=EYE)
    around = [math.tau * j / 32 for j in range(32)]

    def ring(sink, mark, dress):
        """the swollen paper round the eye: its rim is the paper's own, from there on it goes with the eye more and more"""
        rows = []
        for (r, up), k in zip(((.166, -.004), (.150, .004), (.133, .015), (.116, .027), (.102, .033), (.090, .028), (.081, .004)), (1, .72, .36, .12, 0, 0, 0)):
            rows.append([])
            for a in around:
                q = r + (r - .078) * (.07 * math.sin(a * 2 + 1) + .06 * math.sin(3 * a)); x, z = q * math.cos(a), EYE[2] + q * math.sin(a); d = math.degrees(math.asin(np.clip(x / float(girth(z)), -1, 1))); z = max(z, lip(d, 1) + .004) if k else z; w = {n: v * k for n, v in paper(d, z, 1).items()} if k else {}; rows[-1].append(s.point(swollen(x, z, up - sink), mark, dress({**w, **({"socket": 1 - k} if k < 1 else {})})))
        s.skin(rows); return rows
    ring(0, PAPER, lit); rows = ring(.0032, DARK, dict); pit, back = [ink("#3a0c05"), ink("#4a1206"), ink("#5e1c08")], [ink("#5a1712"), ink("#4a120f"), ink("#3a0d0b")]  # behind the eye the ring is closed, to a ball of paper
    cup = [[s.point(EYE + r * V(math.cos(a), 0, math.sin(a)) + (0, y, 0), c, {"socket": 1.0}) for a in around] for (r, y), c in zip(((.0835, -.055), (.0850, .010), (.060, .062)), pit)]; s.skin([[s.point(s.v[i], pit[0], {"socket": 1.0}) for i in rows[-1]]] + cup); s.f.append([cup[-1][j] for j in range(32)])
    hull = [[s.point(p, back[0], s.w[rows[1][j]]) for j, a in enumerate(around) for p in [swollen(.140 * math.cos(a), EYE[2] + .140 * math.sin(a), -.022)]]] + [[s.point(EYE + r * V(math.cos(a), 0, math.sin(a)) + (0, y, 0), c, {"socket": 1.0}) for a in around] for (r, y), c in zip(((.120, .050), (.070, .080)), back[1:])]; s.skin(hull[::-1]); s.f.append([hull[-1][j] for j in range(31, -1, -1)])
    for name, k in (("brow_l", 1), ("brow_r", -1)):
        line_ = curve([swollen(k * x, z, .006 + .034 * float(step(-math.hypot(x, z - EYE[2]), -.150, -.100))) for x, z in ((.022, .790), (.060, .808), (.105, .832), (.150, .853), (.182, .860))], 14)

        def hold(t, name=name, k=k):  # its thick end goes with the eye, its thin one lies on the paper
            x, z = float(np.interp(t, (0, .22, .5, .8, 1), (.022, .060, .105, .150, .182))) * k, float(np.interp(t, (0, .22, .5, .8, 1), (.790, .808, .832, .853, .860))); q = float(step(t, .15, .62)); return {**({name: 1 - q} if q < 1 else {}), **{n: v * q for n, v in paper(math.degrees(math.asin(x / float(girth(z)))), z, 1).items() if q > 0}}
        s.tube(line_, lambda t: .0185 * (1 - t) ** .55 * (.80 + .20 * math.sin(math.pi * min(1, 2.2 * t))) + .0015 + .0020 * math.sin(31 * t), lambda t, a: mix(ink("#0b0607"), ink("#2a1413"), .5 + .5 * math.sin(3 * a + 17 * t)), hold, sides=8, flat=.42, up=(0, 0, 1), close=True)
    for name, edge, end, sign in (("lid_u", 36, 112, 1), ("lid_d", 44, 112, -1)):
        lash, skin = ink("#120807"), ink("#55130f"); rows = []
        for e, r in ((edge + 1, .0812), (edge - 2, .0862), (edge + 3, .0888), *((e, .0880 - .0020 * (e - edge) / (end - edge)) for e in np.linspace(edge + 12, end, 8))):
            row = []
            for h in np.linspace(-88, 88, 19): b = math.radians(h); x = math.radians(e * sign); row.append(s.point(EYE + r * np.array([math.sin(b), -math.cos(b) * math.cos(x), math.cos(b) * math.sin(x)]), lash if e < edge + 5 else mix(skin, lash, .25 + .25 * math.sin(h * .3 + e)), {name: 1.0}))
            rows.append(row)
        s.skin(rows if sign > 0 else rows[::-1], ring=False)
    bone, old, tip = ink("#ffe3a6", .16), ink("#d8842c", .22), ink("#fff6d8", .12)
    for deg, big, part in ((-7, .034, 1), (6, .028, 1), (-15, .050, 1), (15.5, .056, 1), (-25, .090, 1), (24.5, .084, 1), (-34, .044, 1), (34, .050, 1), (-15, .044, -1), (14, .036, -1), (-21.5, .072, -1), (22, .064, -1), (-30, .046, -1), (30.5, .054, -1), (-38, .028, -1), (38, .026, -1)):
        fat = .0085 + big * .125; z = lip(deg, part) + part * .010; r = float(girth(z)) - .0105 - .72 * fat; root = spot(deg, z, r); side = spot(deg + 90, 0, 1); inwards = -spot(deg, 0, 1); p = [root + np.array([0, 0, -part * big * u]) + inwards * big * .30 * (u * u - .25 * u) + side * big * .10 * math.sin(3 * u + deg) for u in np.linspace(0, 1, 6)]
        s.tube(p, lambda t, fat=fat: fat * (1 - t) ** .8 + .0008, lambda t, a: ramp(t, (0, old), (.28, bone), (1, tip)), lambda t, d=deg, q=lip(deg, part), part=part: paper(d, q, part), sides=7, flat=.72, up=side, close=False)
    return s


def rags():
    """tongue, tassel, wire bead, and the charm that failed to hold it"""
    s = Shape(); path = curve(TONGUE, 80); lead = np.gradient(path, axis=0); far = np.append(0, np.cumsum(np.linalg.norm(np.diff(path, axis=0), axis=1))); far /= far[-1]; at = np.array([far[((path - q) ** 2).sum(1).argmin()] for q in TONGUE]); torn = np.array([(-1, .70), (-.84, .85), (-.66, .91), (-.50, .74), (-.38, .66), (-.22, .84), (-.06, .97), (.08, 1.0), (.22, .86), (.34, .68), (.44, .63), (.60, .77), (.74, .83), (.88, .76), (1, .64)]); rows = []; over = lambda x: lip(math.degrees(math.asin(np.clip(x / .2675, -1, 1))), -1) - lip(0, -1)

    def hang(t):
        """every point follows the two bones whose joint is next to it"""
        past = [float(step(t, a - h, a + h)) for a, h in ((at[i], .42 * min(at[i] - at[i - 1], at[i + 1] - at[i])) for i in range(1, 8))]; w = -np.diff([1.0, *past, 0.0]); return {f"tongue{i + 1}": float(v) for i, v in enumerate(w) if v > .004}
    for (y, z), w, held in (((.066, .386), .020, {"base": 1.0}), ((.058, .425), .030, {"base": .75, "tongue1": .25}), ((.034, .458), .039, {"base": .35, "tongue1": .65}), ((-.003, .477), .045, {"tongue1": 1.0})):  # its root comes up out of the embers, charred
        d = unit((0, .4, 1) if z < .44 else (0, 1, .7) if z < .47 else (0, 1, .25)); out = unit((0, d[2], -d[1])); rows.append([s.point((q * w, y, z) + out * (-side * (.0072 - .0045 * q * q) - .008 * abs(q) ** 1.7), (*CLOTH[:3], .5 + .12 * math.sin(q * 9)), held) for side in (1, -1) for q, _ in torn[::side]])
    for v in np.linspace(0, 1, 27):
        faces = {1: [], -1: []}
        for q, long in torn:
            t = v * (long + (1 - long) * float(1 - step(v, .30, .50))); c, d = (np.array([np.interp(t, far, m[:, k]) for k in range(3)]) for m in (path, lead)); out = unit((0, d[2], -d[1])); wide = (.047 + .016 * math.sin(math.pi * min(1, t * 1.15)) - .008 * t) * (1 + .09 * float(noise((t * 11, q > 0, 0), 2)) * float(step(t, .3, .5)))
            free = float(step(t, .30, .50)); fold = math.sin(q * 5.2 + .4 + 1.1 * math.sin(3.4 * t + .4)) * free; x = q * wide + .016 * t * t * (q + .2); dish = (1 - free) * mix(.008 * abs(q) ** 1.7, 1.12 * over(x), float(step(t, .10, .26)))  # in the mouth a shallow trough that fits the lip it lies on
            for side in (1, -1): faces[side].append(s.point(c + out * dish + out * (.0012 * fold + .0045 * math.sin(2.1 * q + 2.6 * t + .4) * free + side * (mix(.0062 - .0036 * q * q, .0034 - .0014 * v, free))) + (x, 0, 0), (*CLOTH[:3], .5 - .5 * side * fold + .12 * (1 - free) * math.sin(q * 9 + 5 * t)), hang(t)))
        rows.append(faces[1] + faces[-1][::-1])
    s.skin([r[::-1] for r in rows]); s.f.append(rows[0]); s.f += [[rows[-1][-i - 1], rows[-1][-i - 2], rows[-1][i + 1], rows[-1][i]] for i in range(len(torn) - 1)]
    red, dark, gold = ink("#b3161d"), ink("#4b070d"), ink("#a8792c"); tas = share("tass", 4)
    s.lathe([(0, .2465, gold), (.012, .249, gold), (.0165, .258, gold), (.012, .267, gold), (.004, .272, gold), (0, .273, gold)], 10, {"tass1": 1.0}); s.lathe([(.012, .214, dark), (.021, .218, red), (.024, .230, red), (.019, .240, red), (.008, .2475, dark), (0, .248, dark)], 12, {"tass1": 1.0})
    for z in (.222, .229): s.lathe([(.0215, z - .003, gold), (.0265, z, gold), (.0215, z + .003, gold)], 12, {"tass1": 1.0})
    for j in range(13):
        a = 360 * j / 13 + 7 * (j % 3); long = .205 + .030 * math.sin(j * 2.3); r = .017 if j < 9 else .006; p = [spot(a + 16 * u, .222 - long * u, r + (.026 + .008 * math.sin(j * 1.7)) * u ** .8 * (1 if j < 9 else .5)) for u in np.linspace(0, 1, 7)]
        s.tube(p, lambda t: .0088 * (1 - .35 * t), lambda t, q, j=j: mix(red, dark, .15 + .45 * t + .2 * math.sin(j * 5)), lambda t, long=long: tas((.056 + long * t) / .283), sides=4, flat=.45, up=spot(a + 90, 0, 1), tip=True)
    across = spot(66 + 90, 0, 1); out = spot(66, 0, 1); p = curve(CHARM, 12); cb = share("charm", 3); rims = []
    for side in (1, -1):
        rows = [[s.point(q + across * .040 * x * (1 - .10 * (i == 12) * (abs(x) < .5)) + out * (.0035 * side + .006 * math.sin(i * .8) * x) + (0, 0, .010 * (i == 12) * math.sin(x * 9)), YELLOW, cb(i / 12)) for x in (-1, -.33, .33, 1)] for i, q in enumerate(p)]; s.skin(rows if side < 0 else [r[::-1] for r in rows], ring=False); rims.append([r[0] for r in rows] + rows[-1][1:] + [r[-1] for r in rows[::-1][1:]] + rows[0][::-1][1:])
    s.f += [[a, b, d, c] for (a, b), (c, d) in zip(zip(rims[1], rims[1][1:]), zip(rims[0], rims[0][1:]))]
    s.lathe([(0, -.002, IRON), (.009, .0, WORN), (.008, .006, WORN), (0, .009, WORN)], 8, {"charm1": 1.0}, frame=np.stack([across, (0, 0, 1), out], 1), at=CHARM[0] + out * .003 - (0, 0, .012)); return s


HEAT = [(0, ink("#fff6c0", 1)), (.16, ink("#ffe05a", 1)), (.38, ink("#ffae22", 1)), (.60, ink("#fb6a14", 1)), (.80, ink("#d42c10", 1)), (1, ink("#7c0d10", 1))]


def fire():
    """solid tongues, pale at the root, deep red at the tips and edges"""
    s = Shape()
    for k, (deg, r, h, w, out, twist) in enumerate(FLAMES):
        s.tube(hair(k), lambda t, w=w: w * (.66 + .50 * math.sin(math.pi * min(1, t * 1.55 + .05))) * (1 - t) ** .80 + .0012, lambda t, a, k=k: ramp(float(np.clip(t * 1.02 + .26 * abs(math.cos(a)) ** 4 * min(1, t * 4) - .05 + .05 * math.sin(7 * t + 2 * a + k), 0, 1)), *HEAT), share(f"fire{k}_", 4), sides=10, flat=.50, twist=twist, up=spot(deg + 90, 0, 1))
    s.tube(curve([(.02, .02, .395), (.015, .0, .47), (0, -.03, .56)], 9), lambda t: .050 * (.7 + .5 * math.sin(math.pi * min(1, 1.6 * t))) * (1 - t) ** .8 + .001, lambda t, a: ramp(t * .75, *HEAT), lambda t: {"pilot": 1.0}, sides=8, flat=.7, twist=90, up=(1, 0, 0)); return s


SHAPES = lantern(), face(), rags(), fire()
DROP = lambda c, n: np.arange(len(c)) != np.linalg.norm(c - (0, 0, .5), axis=1).argmin()  # one face has to stay until ADD
UNWRAP = unwrap(lambda c: np.where((c[:, 1] < -.16) & (c[:, 2] > .42) & (c[:, 2] < .86), 1.35, 1.0))


def ADD(bm, paint):
    import bmesh
    bmesh.ops.delete(bm, geom=list(bm.faces), context="FACES"); adder(*SHAPES)(bm, paint)


# ---- paint ----

def strokes(q, *lines):
    """distance from pieces of line in the plane, and how far along the whole of each the nearest place is"""
    d, along = np.full(len(q), 9.0), np.zeros(len(q))
    for ln in lines:
        ln = np.asarray(ln, float)
        for i, (a, b) in enumerate(zip(ln, ln[1:])): ab = b - a; u = np.clip((q - a) @ ab / (ab @ ab), 0, 1); e = np.linalg.norm(q - a - u[:, None] * ab, axis=1); k = e < d; d[k] = e[k]; along[k] = (i + u[k]) / (len(ln) - 1)
    return d, along


srgb = lambda c: np.where(c < .0031308, c * 12.92, 1.055 * np.maximum(c, 1e-9) ** (1 / 2.4) - .055)
hexa = lambda c: np.array([int(c[i:i + 2], 16) / 255 for i in (1, 3, 5)])


def old_paper(p, dark=False):
    """red paper, sooty and worn, lit from within, with an angry face in ink, and burning cracks and seams; dark: the same without its light"""
    x, y, z = p.T; phi = np.degrees(np.arctan2(x, -y)); turned = np.where(phi < -95, phi + 360, phi); u = (z - DEEP) / (HIGH - DEEP) * RIBS; n = np.round(u); rib = np.exp(-(abs(u - n) / .085) ** 2) * np.where(y < 0, .25 + .75 * step(np.hypot(x, z - EYE[2]), .105, .150), 1); belly = 1 - abs(2 * (u % 1) - 1) ** 2; round_ = np.stack([np.sin(np.radians(phi)), np.cos(np.radians(phi))], 1) * 3.2; flow = np.column_stack([round_, z * 34])
    wide, fine, streak = noise(p * 6, 1), noise(p * 38, 2), noise(flow * (1.5, 1.5, 1.6), 3); c = mix(hexa("#7d1214"), hexa("#c62a1e"), np.clip(.5 + .55 * wide + .25 * streak, 0, 1)[:, None]); c = mix(c, hexa("#dd5a34"), (.35 * step(streak, .25, .8) * belly)[:, None]); c = c * (.80 + .20 * belly + .07 * fine)[:, None]
    stain = step(noise(p * 4.3 + 9, 5), .18, .62); c = mix(c, hexa("#451512"), (.65 * stain)[:, None]); lit = .22 * (.55 + .45 * belly) * (1 - .7 * stain) * (.75 + .35 * wide) * (1 - .55 * step(abs(z - .60), .12, .27)); c = mix(c, hexa("#ff5a1e"), (.9 * lit)[:, None]) if not dark else mix(c * .62, c.mean(1, keepdims=True) * .55, .35)
    soot = np.maximum(step(z + .03 * wide, .815, .890), step(-z + .03 * wide, -.440, -.380)); c = mix(c, hexa("#1a0c0b"), (.80 * soot)[:, None]); flat = np.stack([np.radians(phi) * girth(z), z], 1); front = y < 0; q = np.stack([x, z - EYE[2]], 1); rr = np.where(front, np.hypot(*q.T), 9); a = np.arctan2(q[:, 1], q[:, 0]); dry = noise(np.stack([a * 2.6, np.minimum(rr, 1) * 90, 0 * a], 1), 6)
    socket = 1 - step(rr, .080, .116); c = mix(c, hexa("#2a0e0a" if dark else "#ff7a1a"), (.80 * socket)[:, None]); lit = np.maximum(lit * (1 - soot), .75 * socket ** 1.5)
    black = step(.014 + .009 * noise(np.stack([a * 1.7, 0 * a, 0 * a], 1), 8) - abs(rr - .152 - .005 * np.sin(2 * a)), -.003, .004) * step(dry - .9 * np.sin(a) + .25 * np.sin(2.5 * a), -.55, -.25)
    for k in (1, -1):  # the corners of the grin
        e = np.radians(CORNER) * .32; d, s = strokes(flat, [(k * (e - .030), .606), (k * e, .638), (k * (e + .024), .674), (k * (e + .022), .708)]); black = np.maximum(black, step(.016 * (1 - s) ** .6 + .003 * fine - d, -.003, .003) * front)
    m = z - line(phi); far = np.clip(1 - (abs(phi) / CORNER) ** 2, 0, 1); black = np.maximum(black, (abs(phi) < CORNER + 1) * step(GAPE * far ** .7 + .017 + .008 * far + .010 * noise(np.stack([phi * .11, np.sign(m) * 2.0, 0 * m], 1), 4) - abs(m), -.004, .004) * front); splash = step(noise(flow * (.62, .62, .20) + 3, 11), .20, .42) * step(noise(flow * (2.2, 2.2, 1.5), 12), -.02, .22) * (rr > .17) * (abs(m) > .05); black = np.maximum(black, .92 * splash)
    c = mix(c, hexa("#0e0708") * (1 + .8 * step(dry, .2, .8))[:, None], black[:, None]); seam = rib * step(noise(np.column_stack([round_ * 1.1, n * 3.7]), 14), .22, .50) * (1 - black) * (1 - soot); c = c * (1 - .78 * rib * (1 - .3 * wide))[:, None]; c = mix(c, hexa("#1c0a08" if dark else "#ff8c2e"), (.95 * seam)[:, None]); lit = np.maximum(lit * (1 - black) * (1 - rib), .9 * seam)
    d = strokes(np.stack([np.radians(turned) * .30, z], 1), *[[(math.radians(g) * .30, h) for g, h in ln] for ln in CRACKS])[0] + .0014 * fine; halo, core = np.exp(-(d / .017) ** 2), step(-d, -.0052, -.0022)
    if dark: c = mix(c, hexa("#0c0505"), (.85 * halo)[:, None]); return c * (1 + .10 * fine[:, None]), 0 * halo
    c = mix(c, hexa("#e8420e"), (.75 * halo)[:, None]); c = mix(c, hexa("#ffd873"), core[:, None]); return c, np.clip(np.maximum(np.maximum(lit, .75 * halo), core), 0, 1)


def PAINT(skin, me):
    T = Texels(me, len(skin)); on = T.on; own = T.own; rgb, g = srgb(np.clip(own[..., :3], 0, 1)).astype(float), np.clip(own[..., 3] - 1, 0, 1).astype(float); is_ = lambda c: on & (abs(own[..., :3] - c[:3]).max(-1) < .02)
    k = is_(PAPER); rgb[k], g[k] = old_paper(T.at[k].astype(float)); k = is_(DARK); rgb[k], g[k] = old_paper(T.at[k].astype(float), True)
    k = is_(WITHIN); p = T.at[k].astype(float); u = (p[:, 2] - DEEP) / (HIGH - DEEP); ribs = np.exp(-(abs(u * RIBS - np.round(u * RIBS)) / .12) ** 2); t = np.clip(u + .12 * noise(p * 7, 3), 0, 1); c = np.stack([np.interp(t, (0, .10, .26, .50, .75), [hexa(x)[i] for x in ("#ffb040", "#ff8a1e", "#d8400c", "#7a1606", "#2e0805")]) for i in range(3)], 1); rgb[k] = c * (1 - .70 * ribs)[:, None]; g[k] = np.interp(t, (0, .3, .8), (1, .85, .4)) * (1 - .5 * ribs)
    k = is_(FIERY); q = (T.at[k].astype(float) - EYE) / BALL; h, v = q[:, 0], q[:, 2]; r = np.hypot(h, v); a = np.arctan2(v, h); burn = .5 + .5 * np.sin(a * 17 + 4 * np.sin(a * 5 + 1) + 9 * r); t = r + .13 * (burn - .5) * step(r, .3, .6); c = np.stack([np.interp(t, (0, .34, .42, .56, .70, .82, .95, 1.2), [hexa(x)[i] for x in ("#fff6cf", "#fff6cf", "#ffe778", "#ffc030", "#ff8a14", "#e8480c", "#8f1406", "#3a0705")]) for i in range(3)], 1)
    slit = step(.300 + .012 * np.sin(5 * a) - np.hypot(h * 1.10, v * .94), -.012, .012); glint = step(.075 - np.hypot(h + .13, v - .15), -.01, .01); c = mix(c, hexa("#160403"), slit[:, None]); c = mix(c, hexa("#fff3d0"), glint[:, None]); rgb[k], g[k] = c, np.maximum((1 - slit) * (1 - .55 * step(r, .80, 1.0)), glint)
    k = is_(CLOTH); p = T.at[k].astype(float); fold = np.clip(own[k][:, 3] - 1, 0, 1); path = curve(TONGUE, 60); t = ((p[:, None] - path[None]) ** 2).sum(2).argmin(1) / 60; thread, spots, dirt = noise(np.stack([p[:, 0] * 160, t * 9, 0 * t], 1), 4), noise(p * (46, 46, 8), 5), noise(p * (60, 60, 20), 6); c = mix(hexa("#f0d3ad"), hexa("#c08f6c"), np.clip(.30 + .55 * fold + .22 * thread, 0, 1)[:, None]); c = mix(c, hexa("#6b3a2c"), (.70 * step(fold, .62, 1.0))[:, None]); c = mix(c, hexa("#7a4a3a"), (.55 * step(spots, .35, .8))[:, None]); c = mix(c, hexa("#3a1a16"), (step(t + .20 * dirt, .62, 1.10) * .60)[:, None]); deep = 1 - step(-p[:, 1] - .6 * (p[:, 2] < .47) * (p[:, 1] > -.2), -.02, .235); c = mix(c, hexa("#8a3a1a"), (.55 * step(deep, .0, .35))[:, None]); c = mix(c, hexa("#160605"), (.93 * step(deep, .20, .85))[:, None]); rgb[k] = c * (1 + .18 * (thread * step(deep, .1, .4))[:, None]); g[k] = .16 * step(deep, 0, .3) * (1 - step(deep, .3, .8))
    k = is_(YELLOW); p = T.at[k].astype(float); w = (p - CHARM[0]) @ spot(66 + 90, 0, 1) / .040; h = (CHARM[0][2] - p[:, 2]) / .21; q = np.stack([w * .40, h * 2.0], 1); d = strokes(q, [(-.22, .22), (.22, .20)], [(0, .12), (.02, .62)], [(-.26, .40), (.0, .34), (.26, .42)], [(-.20, .56), (.18, .52), (.22, .70), (-.22, .76), (-.20, .92), (.24, .88)], [(.0, .92), (-.02, 1.30)], [(-.24, 1.06), (.24, 1.02)], [(-.24, 1.40), (-.05, 1.24), (.10, 1.44), (.26, 1.26)], [(-.02, 1.44), (.0, 1.76)], [(-.14, 1.62), (.0, 1.76), (.16, 1.60)])[0]; red = step(.034 + .016 * noise(p * 60, 2) - d, -.012, .012); age = noise(p * 30, 9); c = mix(hexa("#d8ab45"), hexa("#8f6322"), np.clip(.35 + .5 * age + .5 * step(h, .8, 1), 0, 1)[:, None]); rgb[k] = mix(c, hexa("#a3120f"), (.92 * red)[:, None]); g[k] = .12
    rgb, g = T.bleed(rgb, g); return np.dstack([np.clip(rgb, 0, 1), 1 - .9 * np.clip(g, 0, 1)]).astype(np.float32)


WEIGHTS = sharer(*SHAPES)


# ---- the puppet: one dictionary of numbers is one pose ----
# move   metres it leaves its place in the air; lean: degrees (nod, tip, turn left) of the whole; roll: degrees about its own axis
# up low   degrees (nod, tip, turn) that the upper and the lower half bend and twist besides: nothing in the middle, all of it at the rims
# fold   height of the upper and the lower half, 1 as built, .35 folded flat; wide: their girth; sag: girth across and from front to back
# jaw    degrees the lower half hangs open; gaze: where the eye looks (down, left); lids: degrees they close, 55 and 25 meet; eye: its size
# brow   degrees the brows are drawn down to an angry V, and metres they are lifted
# fire   height and girth of the flames, degrees they spread outwards; swept: degrees they are blown back from upright; coals: 1 glowing
# rise veer   how steeply each link of the tongue points beyond the lip, 0 ahead, 90 up, and how far to its left, against where the lantern faces
# lit glim    1 while the paper shines and the cracks glow, 0 when they are out; the cracks from the collar down to the foot
# rest   how far collar, belly and foot have come down to lie on the ground; crush: how crooked the paper is folded

HOME = np.array([0, 0, .13]); R = Rig(BONES); HALF = .25; HINGE = R.H["maw"] - R.H["core"]; TONGUES = tuple(f"tongue{i + 1}" for i in range(8)); EIGHT = np.arange(8)
LOW = {"bd1": .50, "bd2": .82, "bd3": 1.0, "base": 1.0}  # how much of the open jaw every fold takes
HANG = V(-3, 2, -34, -82, -90, -91, -90, -89)
REST = {"move": V(0, 0, 0), "lean": V(0, 0, 0), "roll": V(0), "up": V(0, 0, 0), "low": V(0, 0, 0), "fold": V(1, 1), "wide": V(1, 1), "sag": V(1, 1), "jaw": V(0), "gaze": V(0, 0), "lids": V(0, 0), "eye": V(1), "brow": V(0, 0), "fire": V(1, 1, 0), "swept": V(0), "coals": V(1), "rise": HANG, "veer": HANG * 0, "lit": V(1), "glim": np.ones(6), "rest": V(0, 0, 0), "crush": V(0)}
CROOKED = {"bu1": (7, -10), "bu2": (-11, 8), "bu3": (9, 12), "bd1": (-10, -9), "bd2": (12, 7), "bd3": (-8, 10)}
way = lambda e, y: np.array([math.sin(math.radians(y)) * math.cos(math.radians(e)), -math.cos(math.radians(y)) * math.cos(math.radians(e)), math.sin(math.radians(e))])
PLACES = {k: (skin_at(d, z), paper(d, z, part)) for k, (d, z, part) in {"eye": (0, EYE[2], 1), "over": (0, EYE[2] + .045, 1), "under": (0, EYE[2] - .045, 1), "left": (16, EYE[2], 1), "right": (-16, EYE[2], 1), "lip": (0, lip(0, -1), -1), "above": (0, lip(0, 1), 1), "charm": (66, CHARM[0][2], 0)}.items()}  # places on the paper that something sits on


def facing(q):
    """the frame of the paper round the eye from four places beside it"""
    x, z = unit(q["left"] - q["right"]), q["over"] - q["under"]; y = unit(np.cross(z, x)); return np.stack([x, y, np.cross(x, y)], 1)


BUILT = {k: q for k, (q, _) in PLACES.items()}; SEAT = facing(BUILT)


def stem(bend, high):
    """the bent middle line of one half: s from 0 in the middle of the lantern to 1 at its rim -> place and turn"""
    q = [np.zeros(3)]
    for i in range(12): q.append(q[-1] + turn(*(bend * (i + .5) / 12))[:, 2] * high / 12)
    q = np.array(q); return lambda s: (np.array([np.interp(s, np.linspace(0, 1, 13), q[:, k]) for k in range(3)]), turn(*(bend * s)))


def puppet(p, c, t, T):
    G, at = turn(*c["lean"]) @ turn(z=c["roll"][0]), R.H["core"] + HOME + c["move"]; open_ = c["jaw"][0]; line = {1: stem(c["up"], c["fold"][0] * HALF), -1: stem(c["low"], -c["fold"][1] * HALF)}; low = []; known = {}

    def put(n, q, g): up = R.P[n]; a, b = where(p, up); p.local[n], p.slid[n] = a.T @ g, a.T @ (q - b) - (R.H[n] - R.H[up])
    p.move[:] = HOME + c["move"]; p.local["core"] = G; put("maw", at + G @ HINGE, G @ turn(x=open_))
    for n, z in {**LEVELS, "top": HIGH, "base": DEEP}.items():
        k = 0 if z > MID else 1; q, g = line[1 - 2 * k](abs(z - MID) / HALF); q = np.array(q)
        if k: j = turn(x=open_ * LOW[n]); q, g = HINGE + j @ (q - HINGE), j @ g
        q, g = at + G @ q, G @ g; w = 1 + (c["wide"][k] - 1) * (1 - .75 * ((z - MID) / HALF) ** 2)
        if n in LEVELS: g = g @ turn(*(c["crush"][0] * np.array(CROOKED[n]))); p.size[n] = (w * c["sag"][0], w * c["sag"][1], c["fold"][k]); rims = [(float(girth(z)) * w * c["sag"], 0)]
        else: rims = [(.163, 0), (.163, .086)] if k == 0 else [(.163, .004), (.163, -.076), (.05, -.106)]
        deep = max(math.hypot(*(g[2, :2] * r)) - g[2, 2] * d for r, d in rims) + .004; q[2] += (deep - q[2]) * float(np.interp(z, (DEEP, MID, HIGH), c["rest"][::-1])); put(n, q, g); low.append(deep - q[2])
    low = max(low); p.move[2] += .008 * math.log1p(math.exp(min(low / .008, 90))) if low > -.05 else 0
    on = {k: sum(v * (b + a @ (np.array(p.size.get(n, (1, 1, 1))) * (q - R.H[n]))) for n, v in w.items() for a, b in [where(p, n, known)]) for k, (q, w) in PLACES.items()}  # those places now
    g = facing(on) @ SEAT.T; tall, broad = (np.linalg.norm(on[a] - on[b]) / np.linalg.norm(BUILT[a] - BUILT[b]) for a, b in (("over", "under"), ("left", "right"))); size = c["eye"][0] * V(1 + .4 * (broad - 1), .80 + .20 * float(step(tall, .45, .9)), np.clip(.12 + .88 * tall, .5, 1.12)); q = on["eye"] + g @ (size * (EYE - BUILT["eye"]) + (0, .010 * (1 - float(step(tall, .45, .85))) + .02 * (1 - c["eye"][0]), 0)); put("socket", q, g); p.size["socket"] = tuple(size)
    p.turn("eye", c["gaze"][0], 0, c["gaze"][1]); p.turn("lid_u", x=c["lids"][0]); p.turn("lid_d", x=-c["lids"][1]); p.size["eye"] = (1 - .10 * float(step(c["lids"][0] / 55 + c["lids"][1] / 25, 1.2, 1.8)),) * 3  # shut, the ball draws back behind its lids
    for n, k in (("brow_l", 1), ("brow_r", -1)): p.turn(n, y=-k * c["brow"][0]); p.slide(n, z=c["brow"][1])
    a, b = where(p, "up"); p.slid["charm1"] = a.T @ (on["charm"] + G @ (CHARM[0] - BUILT["charm"]) - b) - (R.H["charm1"] - R.H["up"])
    for n, k in [*(("lit_" + n, c["lit"][0]) for n in SHINE), ("halo", c["lit"][0]), *(("glim_" + n, k) for n, k in zip(GLEAMS, c["glim"]))]:  # what goes out shrinks to one point in the middle
        k = float(np.clip(k, .01, 1)); a, b = where(p, R.P[n]); p.size[n] = (k,) * 3; p.slid[n] = (1 - k) * (a.T @ (at - b) / np.array(p.size.get(R.P[n], (1, 1, 1))) - (R.H[n] - R.H[R.P[n]]))
    burn(p, c, t, T, G)
    # the tongue lies on the lower lip, between the teeth; shut on it, the mouth has drawn its root in
    a, b = where(p, "maw"); m = where(p, "bd2")[0]; ahead, up = -m[:, 1], m[:, 2]; gap = float((on["above"] - on["lip"]) @ up); ride = min(.0165, max(.5 * gap, .009)); draw = .045 * (1 - float(step(gap, .020, .050))); bones = [R.T[n] - R.H[n] for n in TONGUES[:2]]; dirs = [ahead * -d[1] + up * d[2] for d in bones]
    root = on["lip"] - ahead * (.0055 + draw) + up * ride - dirs[0] - dirs[1]; p.slid["tongue1"] = a.T @ (root - b) - (R.H["tongue1"] - R.H["maw"]); Z = turn(z=c["lean"][2]); d = unit(a @ way(c["rise"][2], c["veer"][2]) + Z @ way(c["rise"][2], c["veer"][2])); s = max(float(d @ up), -math.sin(math.radians(6 + 34 * (1 - draw / .045)))); d = d - up * (d @ up); d = unit(d) * math.sqrt(max(1 - s * s, 0)) + up * s; z = (.016 - (root + dirs[0] + dirs[1])[2]) / np.linalg.norm(R.T["tongue3"] - R.H["tongue3"]); d = d if d[2] >= z else np.append(unit(d[:2]) * math.sqrt(max(1 - min(z, .9) ** 2, 0)), min(z, .9)); aim(p, TONGUES, [*dirs, d, *(Z @ way(e, y) for e, y in zip(c["rise"][3:], c["veer"][3:]))])


def burn(p, c, t, T, G):
    """the fire: its roots stand upright inside the collar and close up in the middle when it sinks; over the rim it licks, spreads and is blown about, and always wants to rise"""
    high, girth_, spread = c["fire"]; top = where(p, "top")[0]; free = turn(z=c["lean"][2]); gather = 1 - float(step(high, .10, .60)); waves = lambda hz: max(1, round(hz * T)) * t / T
    for k, (deg, r, tall, thick, *_) in enumerate(FLAMES):
        beat = 1 + .13 * math.sin(math.tau * waves(2.7) + 2.4 * k) + .07 * math.sin(math.tau * waves(4.3) + 1.7 * k); o, side = spot(deg, 0, 1), spot(deg + 90, 0, 1); w = girth_ * (1 - .35 * (beat - 1)); names = [f"fire{k}_{i + 1}" for i in range(4)]; size = V(w, w, high * beat); z = 0.0; dirs = []
        p.size[f"burn{k}"] = tuple(size); p.slid[f"burn{k}"] = o * (min(r * (1 - .85 * gather), max(0.0, .128 - .98 * thick * w)) - r) - (0, 0, .012 * gather + .04 * (1 - c["coals"][0]))
        for i, name in enumerate(names):  # all angles as they are seen, so the stretching is taken out of them again
            over = float(step(z, .036, .085)); lag = .14 * i + .37 * k; reach = (1.5, 8, 13, 17)[i] * (.15 + .85 * over); e = (R.T[name] - R.H[name]) * size; long = np.linalg.norm(e)
            e = about(o, reach * math.sin(math.tau * (waves(2.1) - lag))) @ about(side, .6 * reach * math.sin(math.tau * (waves(3.3) - 1.3 * lag - .2)) + over * spread * (0, .75, 1.0, .9)[i] * (.4 if k < 1 else 1)) @ e; e = turn(x=-over * c["swept"][0] * (0, .62, .95, 1.10)[i]) @ e
            e = mix(e, top.T @ free @ e, over * (0, .45, .8, 1.0)[i]); dirs.append(unit(top @ (e / size))); z += long * float(unit(e)[2])
        aim(p, names, dirs)
    beat = 1 + .12 * math.sin(math.tau * waves(3.3)); p.size["pilot"] = (1, 1, beat * min(1.0, high + .02) * min(1.0, max(.12, 1.25 * float(np.mean(c["fold"])) - .25)) * max(.01, c["lit"][-1])); p.slid["coals"] = V(0, 0, -.028 * (1 - c["coals"][0]))


# ---- in the air ----

READY = 5 / 3


def ready(t, T):
    """hovers with its brow lowered, leans at you, never still: the paper pumps, the lower half swings after the upper one"""
    return pose(REST, move=V(.030 * swing(t, T, .2), .014 * swing(t, T / 2, .1), .015 + .034 * swing(t, T)), lean=V(-9 + 3.0 * swing(t, T, .35), 3.5 * swing(t, T, .30), 6 * swing(t, T, .12)), up=V(-2 + 3 * swing(t, T, .5), 3.5 * swing(t, T, .42), 4 * swing(t, T, .28)), low=V(2 + 4 * swing(t, T, .55), 5 * swing(t, T, .48), -5 * swing(t, T, .34)),
        fold=V(1.0 + .055 * swing(t, T, .22), 1.0 + .065 * swing(t, T, .30)), wide=V(1 - .025 * swing(t, T, .22), 1 - .03 * swing(t, T, .30)), jaw=V(9 + 3 * swing(t, T / 2, .15)), gaze=V(-8 - 3 * swing(t, T, .35), -6 * swing(t, T, .12)), lids=V(5 + 2 * swing(t, T / 2, .3), 4), brow=V(3 + 2 * swing(t, T, .4), 0), rise=HANG + V(0, 0, 3, 4, 4, 5, 6, 8) * swing(t, T, .1 + .07 * EIGHT), veer=V(0, 0, 4, 6, 8, 10, 12, 14) * swing(t, T, .2 + .07 * EIGHT))


def idle(t, T):
    """hangs in the air like a lamp nobody lit: turns a little on its thread, looks about, blinks, licks its lip"""
    look = swing(t, T, .02); q = lambda k, lag=0.0: swing(t, T / k, lag); blink = sum(math.exp(-(((t / T - a) * T) / .055) ** 2) for a in (.30, .36, .81)); lick = puff(t / T, .50, .58, .66, .76)
    return pose(REST, move=V(.025 * q(1, .1), .02 * q(2, .3), .030 * q(2)), lean=V(-8 + 1.5 * q(2, .3), 2.5 * q(1, .4) + 1.2 * q(2), 16 * look), up=V(1.5 * q(2, .4), 2.5 * q(1, .5), 5 * swing(t, T, -.02)), low=V(2 * q(2, .5), 3 * q(1, .56), -6 * swing(t, T, .08)),
        fold=V(1 + .035 * q(2, .2), 1 + .045 * q(2, .28)), wide=V(1 - .015 * q(2, .2), 1 - .02 * q(2, .28)), jaw=V(2 + 1.5 * q(2, .1) + 7 * lick), gaze=V(-2 + 5 * swing(t, T, .22) - 6 * lick, 17 * swing(t, T, -.10)), lids=V(6 + 52 * blink, 3 + 22 * blink), brow=V(-5 + 4 * q(1, .3) - 5 * lick, .004 + .006 * lick - .008 * min(1, blink)), fire=V(.84 + .06 * q(2, .2), .97, 0),
        rise=HANG + lick * V(0, 6, 40, 78, 92, 84, 60, 34) + V(0, 0, 1, 2, 3, 3, 4, 5) * q(2, .1 + .06 * EIGHT), veer=lick * V(0, 0, 14, 30, 40, 46, 50, 54) * math.sin(math.tau * (t / T - .5) * 5) + V(0, 0, 2, 3, 5, 7, 9, 11) * swing(t, T, .1 + .05 * EIGHT))


def walk(t, T):
    """drifts along like something carried by a breath of wind, face first, its lower half swinging behind"""
    q = lambda k, lag=0.0: swing(t, T / k, lag)
    return pose(REST, move=V(.045 * q(1, .1), .015 * q(2, .2), .02 + .032 * q(2)), lean=V(-5 + 3.5 * q(2, .3), 7 * q(1, .22), 6 * q(1, .02)), up=V(-3 + 3 * q(2, .42), 5 * q(1, .34), 4 * q(1, .12)), low=V(16 + 6 * q(2, .5), 7 * q(1, .42), -6 * q(1, .2)),
        fold=V(1 + .06 * q(2, .22), 1 + .075 * q(2, .30)), wide=V(1 - .028 * q(2, .22), 1 - .035 * q(2, .30)), jaw=V(5 + 3 * q(2, .12)), gaze=V(-8 - 3 * q(2, .3), -7 * q(1, .06)), lids=V(8, 4), brow=V(1 + 2 * q(2, .4), 0), fire=V(1.0, .95, 0), swept=V(17 + 4 * q(2, .4)), rise=HANG + V(0, 0, 2, 3, 4, 5, 6, 8) * q(2, .1 + .07 * EIGHT), veer=V(0, 0, 4, 7, 10, 12, 14, 16) * q(1, .25 + .06 * EIGHT))


def run(t, T):
    """hurls itself at you head first with its jaws open: gathers and shoots forward in beats, crown and brow leading, belly, foot, tassel and fire streaming behind"""
    q = lambda k, lag=0.0: swing(t, T / k, lag)
    return pose(REST, move=V(.02 * q(1, .1), -.035 * q(1, .05), .04 + .040 * q(1, .2)), lean=V(20 + 4 * q(1, .22), 5 * q(1, .5), 4 * q(1, .4)), up=V(3 + 3 * q(1, .10), 3 * q(1, .6), 0), low=V(24 + 9 * q(1, .42), 4 * q(1, .65), 0),
        fold=V(1.10 + .13 * q(1, .16), 1.12 + .16 * q(1, .24)), wide=V(.96 - .055 * q(1, .16), .95 - .065 * q(1, .24)), jaw=V(21 + 6 * q(1, .1)), gaze=V(-21 - 3 * q(1, .22), 0), lids=V(-9 + 3 * q(1), 5), eye=V(1.06), brow=V(12 + 3 * q(1, .2), -.002), fire=V(1.40 + .14 * q(1, .3), 1.02, 0), swept=V(74 + 6 * q(1, .5)), rise=HANG + V(0, 0, 6, 0, -20, -38, -48, -54) + V(0, 0, 3, 6, 9, 12, 15, 18) * q(2, .1 + .09 * EIGHT), veer=V(0, 0, 5, 9, 13, 17, 21, 25) * q(1, .2 + .08 * EIGHT))


def charge(t, T):
    """the fire feeds on it: swells and shudders, jaws apart, flames roaring up as from a bellows, the tongue writhing"""
    q = lambda k, lag=0.0: swing(t, T / k, lag); s = .6 * q(12) + .4 * q(9, .2); r = .5 * q(11, .3) + .5 * q(8); pump = .5 + .5 * q(2, .25); k = pump ** 1.5
    return pose(REST, move=V(.010 * s + .012 * q(1), .10 + .008 * r, -.02 + .035 * k + .006 * r), lean=V(1 - 11 * k + 1.2 * r, 1.8 * s + 3 * q(1, .3), 1.5 * r + 4 * q(1, .1)), up=V(9 - 14 * k, 2 * r, 1.5 * s), low=V(-8 + 10 * k, 2 * s, -2 * r), fold=V(1.0 + .17 * k + .012 * s, .98 + .16 * k + .014 * r), wide=V(1.10 + .15 * k, 1.12 + .15 * k), jaw=V(20 + 11 * k + 1.5 * s), gaze=V(-5, 2 * r), lids=V(4 - 9 * k, 1 - 6 * k), eye=V(1.05 + .07 * k), brow=V(13 + 7 * k + 1.5 * s, .004 * k),
        fire=V(1.56 + .48 * k, 1.26 + .18 * k, 9), rise=V(0, 4, 2, -22, -34, -20, 18, 60) + V(0, 2, 8, 12, 16, 20, 24, 28) * q(2, .1 + .11 * EIGHT), veer=V(0, 0, 14, 24, 32, 40, 46, 52) * q(1, .1 + .11 * EIGHT))


def guard(t, T):
    """folded flat between its iron rims, flames pressed down, one eye staring out of the slit"""
    q = lambda k, lag=0.0: swing(t, T / k, lag); s = .6 * q(11) + .4 * q(8)
    return pose(REST, move=V(.008 * q(1), .10, -.13 + .014 * q(1, .1)), lean=V(-13 + 1.6 * q(1, .3), 2.2 * q(1, .2), 3 * q(1, .1)), up=V(13 + 1.0 * q(1, .4), 1.0 * q(1), 0), low=V(4, 1.0 * q(1, .3), 0), fold=V(.40 + .022 * q(1, .2), .34 + .022 * q(1, .28)), wide=V(1.10 - .01 * q(1, .2), 1.12), jaw=V(1.2 + .5 * q(1, .3)), gaze=V(-9 + .5 * s, 13 * swing(t, T, .35) + 5 * swing(t, T / 3, .1)), lids=V(13 + 2 * q(1), 5), eye=V(.98), brow=V(14, -.020),
        fire=V(.40 + .03 * q(1, .3), .92, 20), rise=HANG + V(0, 0, 4, 4, 2, 0, 0, 0), veer=V(0, 0, 2, 4, 5, 6, 7, 8) * q(1, .1 + .06 * EIGHT))


def stutter(t, *times):
    """its light at t: drawn in under the paper for a moment at every one of `times`, so that only its mouth and its eye still glow"""
    return 1 - .1 * max(puff(t, a - .012, a, b, b + .012) for a, b in times)


def stagger(t, T):
    """reels like a top about to fall: the rims go round in circles, the eye rolls, the fire coughs and the light stutters with it"""
    w = math.tau * t / T; q = lambda k, lag=0.0: swing(t, T / k, lag); cough = puff(t / T, .08, .14, .18, .30) + .7 * puff(t / T, .58, .63, .68, .80)
    return pose(REST, move=V(.085 * math.sin(w), .12 + .055 * math.cos(w), -.13 + .025 * q(2, .1) + .03 * cough), lean=V(-6 + 18 * math.cos(w + 2.6), 19 * math.sin(w + 2.6), 14 * q(1, .3)), up=V(13 * math.cos(w + 1.7), 13 * math.sin(w + 1.7), 9 * q(1, .5)), low=V(-10 * math.cos(w + 1.2), -10 * math.sin(w + 1.2), -10 * q(1, .2)),
        fold=V(.88 + .06 * q(2, .2), .84 + .07 * q(2, .32)), wide=V(1.04, 1.06), jaw=V(17 + 5 * q(2, .4)), gaze=V(-4 + 17 * math.cos(2 * w), 19 * math.sin(2 * w)), lids=V(25 + 7 * q(1, .1), 6 + 3 * q(1, .4)), eye=V(1.02), brow=V(-21 + 5 * q(2, .3), .008 + .004 * q(1)), fire=V(.42 + .75 * cough, .90 + .25 * cough, 12), lit=V(1) * stutter(t, (.03, .07), (.13, .16), (.90, .97)), rise=HANG + V(0, 0, 0, 2, 4, 6, 8, 10) * q(1, .2 + .05 * EIGHT), veer=V(0, 0, 8, 14, 18, 20, 22, 24) * q(1, .3 + .05 * EIGHT))


# ---- once: keys (time, values) of the controls, from the first frame of ready back to it ----

LATE = {"rise": .016, "veer": .016}; act = lambda T, **keys: blow(ready(0, READY), T, LATE, **keys); STILL = ready(0, READY)

strike = act(1.0,  # rears back and down, springs at the face from below, bites, and is thrown back by its own blow
    move=[(.10, (0, .07, -.05)), (.21, (.01, .19, -.11)), (.28, (0, .12, .02)), (.385, (0, -.40, .33)), (.45, (0, -.43, .36)), (.56, (0, -.20, .27)), (.72, (0, .02, .06))],
    lean=[(.20, (-33, 3, -5)), (.29, (-26, -2, 2)), (.39, (-3, 0, 0)), (.46, (7, 2, 2)), (.60, (-17, -4, 3)), (.74, (-5, 2, 0))], up=[(.20, (-14, 3, -4)), (.31, (-14, 0, 0)), (.41, (3, 0, 0)), (.50, (-2, 0, 0)), (.62, (-8, 0, 2)), (.76, (2, 0, 0))], low=[(.20, (10, 2, 3)), (.33, (-20, 0, 0)), (.44, (8, 0, 0)), (.56, (12, 0, 0)), (.70, (-6, 0, 0))],
    fold=[(.12, (.88, .86)), (.21, (.74, .74)), (.32, (1.22, 1.26)), (.385, (1.12, 1.10)), (.43, (.80, .76)), (.53, (1.10, 1.12)), (.66, (.95, .94)), (.80, (1.02, 1.03))], wide=[(.21, (1.12, 1.12)), (.32, (.92, .90)), (.43, (1.12, 1.14)), (.54, (.97, .96)), (.68, (1.02, 1.02))],
    jaw=[(.14, (4,)), (.24, (20,)), (.335, (38,)), (.40, (-3,)), (.46, (-3,)), (.53, (9,)), (.60, (2,)), (.72, (8,))], gaze=[(.20, (10, 0)), (.36, (-14, 0)), (.55, (-12, 0))], lids=[(.18, (22, 10)), (.30, (-10, -6)), (.385, (0, 0)), (.42, (34, 16)), (.50, (30, 14)), (.62, (6, 4))], eye=[(.20, (.96,)), (.32, (1.08,)), (.46, (.98,))], brow=[(.20, (14, .0)), (.32, (17, .006)), (.42, (21, -.008)), (.62, (8, 0))],
    fire=[(.20, (.72, 1.08, 6)), (.34, (1.30, .95, -6)), (.42, (1.60, 1.25, 22)), (.58, (1.05, 1.0, 6))], rise=[(.20, (0, 10, 24, 34, 40, 30, 10, -10)), (.36, (0, -4, -30, -50, -60, -64, -66, -70)), (.52, HANG)], veer=[(.20, (0, 0, 10, 20, 28, 34, 38, 40)), (.40, V(0, 0, 8, 12, 14, 16, 18, 20)), (.60, HANG * 0)])

lash = act(1.0,  # winds itself up, lets go and spins once round; the tongue stands out like a whip and cracks across the man
    move=[(.16, (.04, .08, -.06)), (.23, (.04, .07, -.03)), (.40, (-.02, -.18, .33)), (.52, (0, -.10, .35)), (.72, (0, .01, .06))], lean=[(.15, (-5, -7, -58)), (.215, (-6, -6, -66)), (.31, (-6, 4, -28)), (.40, (-2, 12, 48)), (.50, (-3, 12, 186)), (.60, (-8, 4, 298)), (.70, (-8, -6, 362)), (.79, (-6, -3, 376)), (1.0, STILL["lean"] + (0, 0, 360))],
    up=[(.17, (6, -4, -22)), (.30, (0, 0, -8)), (.42, (2, 5, 20)), (.60, (0, 0, 10)), (.74, (6, 0, -12)), (.86, (4, 0, 3))], low=[(.15, (0, 4, 16)), (.31, (-4, -5, -24)), (.45, (-6, -8, -22)), (.62, (0, 0, -8)), (.76, (0, 4, 16)), (.88, (-4, 0, -4))],
    fold=[(.18, (.82, .78)), (.33, (1.16, 1.14)), (.48, (1.10, 1.06)), (.66, (.94, .92)), (.80, (1.03, 1.04))], wide=[(.18, (1.08, 1.10)), (.40, (1.10, 1.12)), (.60, (1.04, 1.05)), (.76, (1, 1))], jaw=[(.16, (3,)), (.28, (18,)), (.52, (22,)), (.72, (8,))], gaze=[(.16, (-10, 24)), (.30, (-8, 10)), (.62, (-10, -16)), (.78, (-12, 0))], lids=[(.18, (20, 9)), (.32, (-6, -4)), (.60, (2, 2))], brow=[(.18, (13, 0)), (.40, (16, .004)), (.70, (6, 0))],
    fire=[(.18, (.80, 1.06, 6)), (.40, (1.20, 1.0, 26)), (.56, (1.15, 1.0, 30)), (.74, (1.05, 1.0, 10))], rise=[(.13, (0, 2, -8, -26, -44, -56, -60, -60)), (.22, (0, 2, 8, 14, 16, 16, 14, 10)), (.33, (0, 4, 16, 26, 30, 32, 32, 30)), (.50, (0, 2, 8, 14, 16, 14, 12, 10)), (.68, (0, 2, -20, -46, -56, -60, -62, -64)), (.84, HANG)], veer=[(.18, (0, 4, 14, 26, 36, 42, 46, 48)), (.34, (0, 0, -4, -8, -12, -16, -20, -24)), (.56, (0, 0, -6, -12, -16, -18, -20, -22)), (.80, HANG * 0)])


def seethe(a, b, c, d, big=1.0):
    """trembles from a to d"""
    def layer(t, q):
        k = puff(t, a, b, c, d) * big; q["move"] = q["move"] + k * .012 * V(shiver(t, 12), shiver(t, 10, 1), shiver(t, 13, 2)); q["lean"] = q["lean"] + k * V(1.6, 2.0, 1.4) * shiver(t, 11, (0, 1.5, 3)); q["wide"] = q["wide"] + k * .018 * shiver(t, 13, (0, 1.2)); q["jaw"] = q["jaw"] + k * 1.8 * shiver(t, 12, 2); return q
    return layer


heavy = act(1.5, layer=seethe(.30, .52, .60, .66),  # fills itself with fire until it is near bursting, hangs over the man, and comes down on him face first, right to the ground
    move=[(.12, (0, .05, -.07)), (.36, (.01, .10, .36)), (.50, (0, .09, .52)), (.60, (0, .05, .57)), (.70, (0, -.36, .26)), (.775, (0, -.36, -.52)), (.86, (0, -.35, -.60)), (1.02, (0, -.20, .02)), (1.14, (0, -.08, .13)), (1.32, (0, 0, -.01))],
    lean=[(.12, (4, 0, 0)), (.36, (-20, -4, 6)), (.52, (-30, 3, -4)), (.61, (-27, 0, 0)), (.70, (27, 0, 0)), (.775, (14, 0, 0)), (.86, (0, 0, 0)), (1.02, (-19, 5, 5)), (1.20, (-3, -3, 3))], up=[(.14, (8, 0, 0)), (.50, (-14, 0, 0)), (.62, (-12, 0, 0)), (.71, (12, 0, 0)), (.82, (3, 0, 0)), (1.0, (-10, 0, 0)), (1.2, (7, 0, 0))], low=[(.14, (-6, 0, 0)), (.50, (12, 0, 0)), (.62, (10, 0, 0)), (.70, (-26, 0, 0)), (.80, (0, 0, 0)), (1.02, (14, 0, 0)), (1.2, (-6, 0, 0))],
    fold=[(.12, (.84, .80)), (.40, (1.18, 1.16)), (.58, (1.32, 1.30)), (.65, (1.22, 1.26)), (.70, (1.0, 1.0)), (.78, (.44, .40)), (.87, (.38, .34)), (.99, (1.14, 1.20)), (1.10, (1.05, 1.06)), (1.25, (.96, .95)), (1.38, (1.02, 1.02))], wide=[(.12, (1.06, 1.08)), (.42, (1.20, 1.18)), (.59, (1.38, 1.36)), (.70, (1.16, 1.18)), (.80, (1.24, 1.30)), (1.0, (.94, .92)), (1.2, (1.02, 1.02))],
    jaw=[(.12, (2,)), (.40, (10,)), (.58, (18,)), (.68, (42,)), (.73, (12,)), (.80, (1,)), (.90, (1,)), (1.02, (12,)), (1.2, (6,))], gaze=[(.40, (4, 0)), (.60, (10, 0)), (.70, (-20, 0)), (1.0, (-8, 0))], lids=[(.12, (22, 10)), (.40, (4, 2)), (.58, (-14, -8)), (.70, (-6, -4)), (.78, (46, 20)), (.90, (44, 20)), (1.02, (4, 2))], eye=[(.40, (1.05,)), (.60, (1.18,)), (.80, (.86,)), (1.0, (1.0,))], brow=[(.12, (10, -.004)), (.45, (15, .008)), (.60, (20, .012)), (.78, (23, -.010)), (.90, (20, -.008)), (1.05, (4, 0))],
    fire=[(.12, (.72, 1.08, 4)), (.45, (1.50, 1.20, 4)), (.60, (2.05, 1.38, 0)), (.70, (1.70, 1.30, -4)), (.79, (.80, 1.45, 34)), (.88, (.90, 1.35, 26)), (1.0, (1.55, 1.15, 8)), (1.15, (1.10, 1.05, 4)), (1.30, (1.0, 1.0, 2))], rise=[(.40, (0, 2, -26, -70, -84, -88, -88, -86)), (.60, (0, 4, 10, 10, -10, -30, -40, -40)), (.72, (0, 0, 0, 6, 12, 18, 22, 26)), (.90, (0, 0, -10, -20, -20, -10, -6, 0)), (1.12, HANG)], veer=[(.60, (0, 0, 8, 16, 22, 26, 28, 30)), (.74, HANG * 0)])


def torrent(t, q):
    q = seethe(.79, .83, 1.14, 1.32, 1.5)(t, q); b = puff(t, .35, .62, .70, .79); q["lean"] = q["lean"] + b * V(1.2, 1.4, 0) * shiver(t, 14, (0, 1, 0)); return q


cast = act(1.5, layer=torrent,  # sucks its own flames in through the crown, shuts eye and mouth on them, then the fire bursts out above and in front
    move=[(.30, (0, .08, -.03)), (.60, (0, .16, .03)), (.72, (0, .15, .05)), (.81, (0, -.11, .22)), (.92, (0, -.02, .20)), (1.14, (0, .06, .19)), (1.36, (0, .02, .03))], lean=[(.32, (-13, 3, 4)), (.62, (-25, -2, 0)), (.73, (-28, 0, 0)), (.81, (3, 0, 0)), (.95, (-5, 2, 3)), (1.14, (-7, -2, -3)), (1.34, (-3, 0, 0))], up=[(.40, (6, 0, 0)), (.70, (10, 0, 0)), (.82, (-16, 0, 0)), (1.14, (-12, 0, 0)), (1.36, (6, 0, 0))], low=[(.40, (-6, 0, 0)), (.70, (-10, 0, 0)), (.82, (10, 0, 0)), (1.14, (8, 0, 0)), (1.36, (-5, 0, 0))],
    fold=[(.30, (.86, .86)), (.64, (.70, .72)), (.74, (.68, .70)), (.82, (1.24, 1.24)), (.92, (1.12, 1.14)), (1.14, (1.15, 1.17)), (1.34, (.94, .93)), (1.42, (1.02, 1.02))], wide=[(.30, (1.08, 1.06)), (.66, (1.26, 1.24)), (.75, (1.30, 1.28)), (.83, (.98, .98)), (1.14, (1.0, 1.0)), (1.32, (1.03, 1.03))], jaw=[(.26, (12,)), (.52, (3,)), (.70, (0,)), (.755, (2,)), (.81, (40,)), (1.14, (37,)), (1.30, (5,))],
    gaze=[(.4, (-6, 0)), (.8, (-6, 0)), (1.1, (-8, 0))], lids=[(.30, (16, 8)), (.62, (44, 20)), (.74, (48, 22)), (.81, (-14, -8)), (1.10, (-10, -6)), (1.30, (10, 5))], eye=[(.60, (.94,)), (.82, (1.15,)), (1.12, (1.10,)), (1.30, (1.0,))], brow=[(.35, (12, -.004)), (.66, (24, -.012)), (.75, (25, -.012)), (.83, (15, .010)), (1.14, (13, .008)), (1.34, (4, 0))], fire=[(.30, (.78, 1.05, 0)), (.62, (.34, .85, -14)), (.73, (.28, .85, -16)), (.82, (2.10, 1.42, 4)), (.96, (1.85, 1.26, 8)), (1.14, (1.80, 1.20, 8)), (1.34, (.90, 1.0, 4))],
    rise=[(.40, (0, 2, -30, -76, -88, -90, -90, -90)), (.70, (0, 2, -50, -96, -100, -98, -96, -94)), (.82, (0, 0, -4, -20, -34, -40, -40, -36)), (1.14, (0, 0, -8, -26, -40, -46, -46, -42)), (1.36, HANG)], veer=[(.80, HANG * 0), (.96, (0, 0, 8, 14, 18, 20, 22, 24)), (1.12, (0, 0, -8, -14, -18, -20, -22, -24)), (1.36, HANG * 0)])

def struck(t, q):
    q["lit"] = q["lit"] * stutter(t, (.040, .075), (.125, .145)); return q


hit = act(.5, layer=struck,  # caves in where the blow lands, is knocked back spinning, its fire blown flat
    move=[(.055, (.03, .16, .05)), (.13, (.05, .25, .07)), (.28, (.02, .13, -.03)), (.42, (-.01, .02, .03))], lean=[(.05, (-32, -10, 22)), (.13, (-42, -14, 34)), (.27, (4, 8, -12)), (.42, (-10, -2, 3))], up=[(.05, (-22, -6, 14)), (.14, (12, 4, -6)), (.27, (12, 4, -4)), (.42, (2, 0, 0))], low=[(.05, (16, 6, -16)), (.15, (-14, -6, 10)), (.30, (-10, 0, 4)), (.43, (-2, 0, 0))], fold=[(.05, (.70, .78)), (.14, (1.18, 1.16)), (.26, (.90, .90)), (.40, (1.03, 1.03))], wide=[(.05, (1.14, 1.10)), (.14, (.92, .94)), (.27, (1.05, 1.05)), (.42, (1, 1))],
    jaw=[(.045, (26,)), (.16, (12,)), (.28, (3,)), (.42, (8,))], gaze=[(.05, (6, -14)), (.25, (-4, 6))], lids=[(.04, (56, 25)), (.17, (54, 24)), (.30, (18, 9))], eye=[(.05, (.88,)), (.25, (1.02,))], brow=[(.05, (-20, .012)), (.18, (-24, .010)), (.36, (0, 0))], fire=[(.05, (.55, 1.25, 30)), (.16, (.60, 1.0, 16)), (.32, (1.20, 1.0, 4))], rise=[(.07, (0, 4, 20, 40, 46, 40, 30, 20)), (.22, HANG)], veer=[(.07, (0, 0, -14, -26, -34, -38, -40, -42)), (.24, HANG * 0)])


def last(t, q):
    """its light goes out by fits when it strikes the ground, the cracks glow on for a while, one after the other; then nothing does"""
    q["lit"] = q["lit"] * stutter(t, (.40, .43), (.50, .54)) * (t < .60); q["glim"] = 1 - step(t, V(1.10, .98, 1.04, .86, .92, .80) - .02, V(1.10, .98, 1.04, .86, .92, .80)); return q


fall = act(11 / 6, end=False, layer=last,  # flares up once more, gutters, drops like the thing of paper and iron it was, bounces, tips over and lies crumpled on its side
    move=[(.08, (.01, .07, .05)), (.24, (.0, .06, .07)), (.38, (.02, .05, -.03)), (.60, (.03, .02, -.60)), (.67, (.03, .02, -.62)), (.82, (.05, -.01, -.36)), (.96, (.10, -.03, -.50)), (1.08, (.16, -.04, -.575)), (1.17, (.20, -.05, -.545)), (1.27, (.23, -.05, -.575)), (1.45, (.235, -.05, -.58)), (1.8, (.235, -.05, -.58))],
    lean=[(.09, (-25, -6, 8)), (.26, (-9, 9, -6)), (.42, (-2, -8, 6)), (.60, (-6, 4, 4)), (.70, (-5, 9, 4)), (.84, (0, 36, 0)), (.96, (2, 64, -6)), (1.08, (2, 93, -11)), (1.17, (0, 85, -13)), (1.28, (0, 91, -15)), (1.45, (0, 90, -15)), (1.8, (0, 90, -15))], roll=[(.80, (0,)), (1.10, (-10,)), (1.30, (-17,)), (1.50, (-14,)), (1.8, (-14,))],
    up=[(.09, (-12, 0, 0)), (.30, (6, 5, 0)), (.62, (0, -4, 0)), (.84, (0, -10, 6)), (.98, (3, -12, 4)), (1.10, (2, 12, 0)), (1.20, (2, -3, 0)), (1.32, (2, 5, 0)), (1.8, (2, 5, 0))], low=[(.30, (-4, -6, 0)), (.62, (0, 4, 0)), (.86, (4, 10, -8)), (1.02, (0, -8, 0)), (1.14, (-3, 6, 0)), (1.26, (-3, -6, 0)), (1.40, (-3, -4, 0)), (1.8, (-3, -4, 0))],
    fold=[(.09, (1.12, 1.12)), (.30, (.96, .94)), (.52, (1.10, 1.12)), (.60, (.86, .60)), (.67, (.40, .34)), (.82, (.94, .98)), (.97, (.80, .74)), (1.09, (.92, .88)), (1.24, (.74, .68)), (1.42, (.70, .64)), (1.8, (.69, .63))], wide=[(.52, (.97, .96)), (.67, (1.14, 1.16)), (.84, (.98, .97)), (1.0, (1.04, 1.05)), (1.3, (1.0, 1.0)), (1.8, (1.0, 1.0))], sag=[(.99, (1, 1)), (1.10, (.66, 1.18)), (1.19, (.82, 1.08)), (1.31, (.65, 1.17)), (1.50, (.62, 1.18)), (1.8, (.61, 1.185))],
    rest=[(.98, (0, 0, 0)), (1.08, (.9, .9, .5)), (1.17, (.75, .9, .9)), (1.28, (1, 1, 1)), (1.8, (1, 1, 1))], crush=[(.58, (0,)), (.67, (.8,)), (.84, (.35,)), (1.02, (.45,)), (1.12, (1.0,)), (1.8, (1.15,))],
    jaw=[(.09, (30,)), (.30, (15,)), (.58, (20,)), (.67, (1,)), (.84, (17,)), (1.0, (6,)), (1.12, (16,)), (1.30, (10,)), (1.8, (9,))], gaze=[(.10, (-20, 0)), (.40, (8, 10)), (.70, (14, -6)), (1.2, (18, 0)), (1.8, (18, 0))], lids=[(.08, (-14, -8)), (.24, (-8, -4)), (.44, (26, 8)), (.66, (46, 20)), (.84, (30, 10)), (1.02, (50, 22)), (1.18, (59, 28)), (1.8, (59, 28))], eye=[(.09, (1.12,)), (.44, (.98,)), (.70, (.92,)), (1.3, (.92,)), (1.8, (.92,))], brow=[(.09, (-16, .014)), (.40, (-24, .006)), (.70, (-20, -.004)), (1.2, (-24, -.004)), (1.8, (-26, -.006))],
    fire=[(.09, (1.55, 1.10, 4)), (.24, (.95, .95, 0)), (.38, (.50, .85, 0)), (.47, (.30, .80, 0)), (.55, (.62, .82, 0)), (.65, (.16, .80, 0)), (.74, (.05, .60, 0)), (.86, (.012, .3, 0)), (1.8, (.012, .3, 0))], coals=[(.78, (1,)), (1.16, (.45,)), (1.30, (0,)), (1.8, (0,))],
    rise=[(.09, (0, 4, 10, 10, 0, -10, -20, -20)), (.34, HANG), (1.0, HANG), (1.3, (0, 0, -20, -40, -30, -12, -4, 0)), (1.8, (0, 0, -20, -40, -30, -12, -4, 0))], veer=[(.9, HANG * 0), (1.3, (0, 0, 6, 12, 20, 28, 36, 42)), (1.8, (0, 0, 6, 12, 20, 28, 36, 42))])

roar = act(11 / 6, layer=seethe(.86, .94, 1.40, 1.58, 1.2),  # folds up small, unwinds into the air in one turn, and bursts open with all its fire
    move=[(.12, (0, .03, -.05)), (.30, (0, .05, -.17)), (.40, (0, .05, -.16)), (.66, (0, .02, .22)), (.86, (0, -.03, .30)), (1.02, (0, .0, .24)), (1.40, (0, .02, .25)), (1.66, (0, .01, .03))], lean=[(.18, (2, 0, -18)), (.36, (8, 0, -34)), (.46, (4, 3, -10)), (.58, (-4, 8, 110)), (.70, (-9, 6, 240)), (.82, (-19, 0, 338)), (.93, (-18, -3, 370)), (1.15, (-16, 4, 352)), (1.38, (-17, -4, 368)), (1.60, (-4, 0, 361)), (11 / 6, STILL["lean"] + (0, 0, 360))],
    up=[(.34, (10, 0, -16)), (.60, (0, 0, 22)), (.84, (-22, 0, 8)), (1.40, (-19, 0, 0)), (1.62, (5, 0, 0))], low=[(.34, (-6, 0, 14)), (.60, (0, 0, -26)), (.84, (12, 0, -6)), (1.40, (10, 0, 0)), (1.62, (-5, 0, 0))],
    fold=[(.16, (.80, .78)), (.34, (.52, .50)), (.41, (.52, .50)), (.62, (1.12, 1.12)), (.86, (1.30, 1.28)), (1.0, (1.18, 1.18)), (1.40, (1.22, 1.22)), (1.60, (.93, .92)), (1.72, (1.02, 1.02))], wide=[(.34, (1.14, 1.14)), (.62, (.96, .96)), (.88, (1.14, 1.12)), (1.40, (1.12, 1.10)), (1.62, (1.02, 1.02))], jaw=[(.30, (1,)), (.60, (10,)), (.88, (42,)), (1.40, (39,)), (1.60, (5,))], gaze=[(.34, (4, 0)), (.86, (-2, 0)), (1.4, (-2, 0))], lids=[(.30, (46, 20)), (.44, (44, 20)), (.80, (-10, -6)), (.92, (-16, -9)), (1.40, (-12, -7)), (1.60, (10, 5))], eye=[(.34, (.86,)), (.90, (1.16,)), (1.40, (1.12,)), (1.60, (1.0,))], brow=[(.30, (18, -.010)), (.60, (12, 0)), (.90, (19, .012)), (1.40, (17, .010)), (1.62, (4, 0))],
    fire=[(.18, (.62, 1.05, 0)), (.36, (.34, .95, 6)), (.58, (.95, 1.0, 24)), (.76, (1.35, 1.10, 26)), (.90, (2.10, 1.48, 12)), (1.10, (1.85, 1.34, 14)), (1.40, (1.95, 1.34, 14)), (1.62, (.95, 1.05, 4))], rise=[(.34, (0, 0, -40, -84, -90, -90, -90, -90)), (.58, (0, 2, 0, 0, -4, -8, -10, -12)), (.74, (0, 2, 2, 0, -6, -10, -14, -16)), (.92, (0, 4, 0, -30, -46, -40, -10, 30)), (1.16, (0, 4, -6, -44, -56, -50, -20, 20)), (1.40, (0, 4, 0, -34, -50, -46, -20, 16)), (1.66, HANG)], veer=[(.56, (0, 0, -8, -14, -18, -20, -22, -24)), (.92, (0, 0, 10, 20, 28, 34, 38, 40)), (1.14, (0, 0, -10, -20, -28, -34, -38, -40)), (1.38, (0, 0, 10, 20, 26, 30, 32, 34)), (1.66, HANG * 0)])


# ---- what hangs, trails and burns ----

STRANDS = [Strand(tuple(f"fire{k}_{i + 1}" for i in range(1, 4)), pull=-9.0, shape=V(1000, 700, 420, 260), hold=V(24, 20, 16, 14), drag=14.0, thick=.02, posed=True, limp=False, firm={"heavy": 2, "cast": 2, "hit": 1.6}, stray=V(9, 22, 34)) for k in range(len(FLAMES))]
STRANDS += [Strand(TONGUES[3:], pull=7.0, shape=V(900, 380, 180, 110, 75, 52), hold=V(40, 22, 12, 8, 5, 4), drag=1.1, thick=.012, posed=True, off=("core",), skip=1, firm={"strike_b": 4, "heavy": 2.5}, dense={"run": 2.0, "fall": 4.0}, gust={"fall": lambda t: puff(t, -1, 0, 1.0, 1.4) * V(-1, -3, 0)}, flat=V(1, 0, 0)), Trail(tuple(f"tass{i + 1}" for i in range(4)), quick=(7.6, 5.6), calm=.46, hang=(1, 1), air=(.03, .08), supple=15, thick=.032, weigh=1.9, limp=.95, soon=1.6), Strand(tuple(f"charm{i + 1}" for i in range(3)), pull=5.0, shape=22, hold=2.0, drag=3.0, thick=.01, off=("core",), flat=spot(66 + 90, 0, 1))]
MOVES = {"ready": (READY, 1, ready), "idle": (4.0, 1, idle), "walk": (7 / 6, 1, walk), "run": (2 / 3, 1, run), "charge": (7 / 6, 1, charge), "guard": (5 / 3, 1, guard), "stagger": (5 / 3, 1, stagger),
         "strike": (1.0, 0, strike), "strike_b": (1.0, 0, lash), "heavy": (1.5, 0, heavy), "cast": (1.5, 0, cast), "hit": (.5, 0, hit), "fall": (11 / 6, 0, fall), "roar": (11 / 6, 0, roar)}  # sixths of a second fall on whole frames at 24 and at 30 a second
CLIPS = live({k: (T, loop, lambda p, t, T, f=f: puppet(p, f(t, T), t, T)) for k, (T, loop, f) in MOVES.items()}, STRANDS, wind={"walk": (0, 1.5, 0), "run": (0, 4.0, 0)}, solid=[("core", "bd3", lambda p: .31 * p.size["bu3"][0])])
