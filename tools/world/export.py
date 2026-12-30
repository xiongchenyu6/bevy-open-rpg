"""Turn a location's raw Blender passes into the files the game loads.

export.py geometry <rawdir> <assets/places/name>       height.webp, aux.webp, ground.place
export.py picture  <painting.png> <rawdir> <out.webp>  the painting and the light it throws on people (<out>.light.webp)

height.webp (lossless, 48 px/m): R,G height above -8 m in centimetres (high, low byte), B surface: 0 solid, 16 leaves, 32 flame,
  36 the air close to a flame, 44 boat, 56 lamp on the water, 128 water, 255 nothing
aux.webp (24 px/m): R,G horizontal normal, B how far the surface moves: leaves and cloth in the wind, a flame by its height above its
  foot (FLAME_TOP), what floats and the water close to it 1; A 255 on land falling to 1 in water 1.2 m from any edge
ground.place: "PLC1", length and JSON header, then zlib(height u16 cm, clearance u8 in 2 cm units) of the walk grid. Of the lights
  [x, y, z, kind] ("cold": it is not lit) those with a painted flame are listed again in "flames": [number, height of the foot, height of the tip, metres
  the tip lies to the right of the light]. Where the painting exists already, its own flames are marked, else those of the scene
"""
import glob
import json
import os
import struct
import sys
import zlib

import cv2
import numpy as np
from scipy import ndimage

SWAY = {"willow": 1.0, "bamboo": 0.9, "tree": 0.6, "banana": 0.7, "shrub": 0.45, "grass": 0.35, "reed": 1.0, "banner": 1.0, "cloth": 0.8, "lotus": 0.3}
LEAVES = tuple(n for n in SWAY if n not in ("banner", "cloth", "lotus"))
# where a burning thing is flame: metres around its light, then from and to which height above the ground; a share counts from its foot
# to its tip
FLAMES = {"campfire": (.55, .22, 1.35), "bonfire": (1.6, .7, 9), "brazier": (.5, .62, 9), "fire_bowl": (.34, .62, 9), "fire_basin": (1.0, .95, 9),
          "medicine_stove": (.6, .02, .42)}
SHARES = ("brazier", "fire_bowl")
UNDER_A_KETTLE = {"plank_road": .75}  # the flame ends below it
CANDLE = (.16, -.08, .4)  # heights from the light itself
# lanterns of the scene that the painting shows as open flames: metres to both sides of the light, and from and to which height above it
OPEN = {"reed_ferry": {11: (.5, .1, 1.75), 12: (.5, .1, 1.9), 13: (.34, -.1, 1.05)}, "final_pool": dict.fromkeys(range(10), (.13, -.12, .26)),
        "old_palace": dict.fromkeys((92, 93, 95, 96, 97, 98, 99, 103, 104, 105), (.09, -.2, .14)), "nuwa_altar": {3: (.09, -.14, .14)},
        "water_palace": dict.fromkeys((23, 24), (.1, -.16, .18)), "final_steps": {16: (.09, -.14, .2)}}
UNLIT = {"drowned_town": (26,), "moon_stair": (3, 4)}  # lights of the scene that the painting shows without a flame: they are no lamps
BEHIND = {"mirror_court": (9, 16)}  # burn where the painting has something in front
AS_BRIGHT = {"water_palace": (3, 4), "final_steps": (6,)}  # painted beside stone as bright as they are: here the scene's flame is the mark
LOWER = {"miao_stockade": {"log_gate": .25}}  # roofs that the painting shows lower than the scene has them: metres of the picture
FLAME_TOP = 1.6  # metres above its foot that count as 255 in aux.webp
FLAME_RIM = .035  # metres around the body of a flame that its painted outline takes
BOATS = ("boat", "goods_boat")
WATER_LAMPS = ("river_lanterns", "float_lamp", "lotus_lamp", "floats")


def webp(path, bgr, quality):
    """quality above 100 is lossless"""
    os.makedirs(os.path.dirname(path) or ".", exist_ok=True)
    assert cv2.imwrite(path, bgr, [cv2.IMWRITE_WEBP_QUALITY, quality]), path


def covered(z, meta, walk, x, y):
    """whether someone standing at x, y is mostly behind other things"""
    h, w = z.shape; c, el = walk["cell"], meta["elevation"]; ground = walk["height"][int((y - walk["origin"][1]) / c), int((x - walk["origin"][0]) / c)]; seen = 0
    for up in (0.3, 0.8, 1.3):
        dx, dy, dz = x - meta["centre"][0], y - meta["centre"][1], ground + up - meta["centre"][2]
        u = (dx + dy) * .7071 / meta["size"][0] + .5; v = .5 - ((dy - dx) * .7071 * np.sin(el) + dz * np.cos(el)) / meta["size"][1]
        # the surface seen at this pixel is in front when it lies higher along the line of sight
        seen += 0 <= u < 1 and 0 <= v < 1 and z[int(v * h), int(u * w)] < ground + up + 0.05
    return seen < 2


def paintings(place, shape):
    """every painting of the place at twice the size of the maps"""
    here = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../assets/places", place)
    names = [f for f in sorted(glob.glob(f"{here}/*.webp")) if os.path.basename(f).count(".") == 1 and os.path.basename(f) not in ("height.webp", "aux.webp")]
    return [cv2.resize(cv2.imread(f), (shape[1] * 2, shape[0] * 2), interpolation=cv2.INTER_AREA) for f in names]


def painted_flame(flame, box, reach, pictures):
    """the flame as it is painted near one of the scene: cut out by its colours, which are not found in the ring around it"""
    pad = int(reach * 1.2); y0, x0 = max(box[0].start - pad, 0), max(box[1].start - pad, 0); area = (slice(y0, box[0].stop), slice(x0, box[1].stop + pad))
    own = flame[area]; away = ndimage.distance_transform_edt(~own); near = away < reach; twice = lambda m: np.kron(m, np.ones((2, 2), bool)); found = np.zeros(own.shape, bool)
    for picture in pictures:
        crop = picture[area[0].start * 2:area[0].stop * 2, area[1].start * 2:area[1].stop * 2]; h, w = crop.shape[:2]; inside = twice(near)[:h, :w]; ring = ~inside
        lab = cv2.cvtColor(crop, cv2.COLOR_BGR2LAB).astype(np.float32); cv2.setRNGSeed(1)
        _, _, usual = cv2.kmeans(lab[ring].reshape(-1, 3), 4, None, (cv2.TERM_CRITERIA_EPS + cv2.TERM_CRITERIA_MAX_ITER, 20, 1), 3, cv2.KMEANS_PP_CENTERS)
        odd = np.min([np.linalg.norm(lab - c, axis=2) for c in usual], axis=0) * (lab[..., 0] > np.median(lab[ring][:, 0])); close = twice(away < reach * .5)[:h, :w]
        mask = np.where(inside, np.where(twice(own)[:h, :w], cv2.GC_PR_FGD, cv2.GC_PR_BGD), cv2.GC_BGD).astype(np.uint8)
        sure = close & (odd > np.quantile(odd[close], .85)); mask[sure] = cv2.GC_FGD
        cv2.grabCut(crop, mask, None, np.zeros((1, 65)), np.zeros((1, 65)), 5, cv2.GC_INIT_WITH_MASK)
        m = ndimage.binary_opening(np.isin(mask, (cv2.GC_FGD, cv2.GC_PR_FGD)), iterations=1); parts, n = ndimage.label(m); size = np.bincount(parts[sure], minlength=n + 1); size[0] = 0
        m = ndimage.binary_fill_holes(np.isin(parts, np.nonzero(size > .1 * max(size.max(), 1))[0])); m = m[:h // 2 * 2, :w // 2 * 2]
        found[:h // 2, :w // 2] |= m.reshape(h // 2, 2, w // 2, 2).mean((1, 3)) >= .5
    if not .25 < found.sum() / own.sum() < 2:
        found = own
    whole = np.zeros(flame.shape, bool); whole[area] = found; return whole


def flames(meta, names, ids, z, place):
    """Every painted flame: how high each pixel of it, and of the air close to it, is above its foot (0..1 of FLAME_TOP), which of them
    burn, and [number of the light, height of the foot, height of the tip, how far to the right the tip lies]."""
    pictures = paintings(place, ids.shape)
    burns = np.zeros(ids.shape, bool); h, w = ids.shape; ppm = w / meta["size"][0]; el = meta["elevation"]; lift = np.zeros((h, w), np.float32); found = []
    v, u = np.mgrid[0:h, 0:w].astype(np.float32); u = ((u + .5) / w - .5) * meta["size"][0]; v = (.5 - (v + .5) / h) * meta["size"][1]
    # where the surface seen at each pixel stands on the map
    up = (z - meta["centre"][2] - v * np.cos(el)) / np.sin(el); r2 = np.float32(np.sqrt(.5))
    x = meta["centre"][0] + u * r2 - v * np.sin(el) * r2 + up * np.cos(el) * r2; y = meta["centre"][1] + u * r2 + v * np.sin(el) * r2 - up * np.cos(el) * r2
    painted = OPEN.get(place, {})
    for number, (lx, ly, lz, kind) in enumerate(meta["lamps"]):
        if kind != "fire" and number not in painted or number in UNLIT.get(place, ()) + BEHIND.get(place, ()):
            continue
        near = np.hypot(x - lx, y - ly); around = [i for i in np.unique(ids[(near < 1.0) & (abs(z - lz) < 2.5)])]
        burning = [i for i in around if names.get(i, "").startswith(tuple(FLAMES))]
        if number in painted:
            wide, low, high = painted[number]; lu, lv = (lx - meta["centre"][0] + ly - meta["centre"][1]) * r2, (ly - meta["centre"][1] - lx + meta["centre"][0]) * r2 * np.sin(el) + (lz - meta["centre"][2]) * np.cos(el)
            half = (high - low) / 2; flame = ((u - lu) / wide) ** 2 + (((v - lv) / np.cos(el) - low - half) / half) ** 2 < 1
        elif burning:
            which = next(k for k in FLAMES if names[burning[0]].startswith(k)); wide, low, high = FLAMES[which]
            body = np.isin(ids, burning) & (near < wide); foot = z[body].min()
            low = foot + (low * (z[body].max() - foot) if which in SHARES else low)
            flame = body & (z > low) & (z < foot + UNDER_A_KETTLE.get(place, high))
        elif any(names.get(i, "").startswith("stove") for i in around):
            continue  # it burns inside
        else:
            flame = (near < CANDLE[0]) & (z > lz + CANDLE[1]) & (z < lz + CANDLE[2])
        if flame.sum() < 6:
            continue
        ys, xs = np.nonzero(flame); high = (ys.max() - ys.min() + 1) / ppm; reach = float(np.clip(.35 * high, .06, .25)) * ppm
        box = (slice(max(int(ys.min() - reach * 1.6), 0), ys.max() + 1), slice(max(int(xs.min() - reach), 0), int(xs.max() + reach) + 1))
        body = painted_flame(flame, box, reach, [] if number in AS_BRIGHT.get(place, ()) else pictures)[box]; away = ndimage.distance_transform_edt(~body); burns[box] |= away < FLAME_RIM * ppm; away /= reach; above = (ys.max() - np.arange(box[0].start, box[0].stop))[:, None] / ppm
        lift[box] = np.maximum(lift[box], np.clip(1 - away, 0, 1) * above / FLAME_TOP)
        rows, columns = np.nonzero(body); tip = rows.min(); top = columns[rows <= tip + .15 * (rows.max() - tip)].mean() + box[1].start + .5; foot = lz + low if number in painted else z[flame].min()
        side = (top / w - .5) * meta["size"][0] - (lx - meta["centre"][0] + ly - meta["centre"][1]) * r2
        # the height above the light at which its tip is painted
        high = ((.5 - (tip + box[0].start) / h) * meta["size"][1] - (ly - meta["centre"][1] - lx + meta["centre"][0]) * r2 * np.sin(el)) / np.cos(el) + meta["centre"][2]
        found.append([number] + [round(float(q), 2) for q in (foot, max(high, foot + .05), side)])
    return np.clip(lift, 0, 1), burns, found


def afloat(names, ids):
    """What rocks on the water: 44 for boats, 56 for lamps, with all that stands on them."""
    kinds = np.zeros(ids.shape, np.uint8); water = np.isin(ids, [i for i, n in names.items() if n.startswith("water")]); boats = np.zeros(ids.shape, bool)
    for i, n in names.items():
        if n in WATER_LAMPS:
            kinds[ids == i] = 56
        if n not in BOATS or not (m := ids == i).any():
            continue
        rim = ids[ndimage.binary_dilation(m, iterations=3) & ~m]; share = lambda *what: np.isin(rim, [k for k, v in names.items() if v.startswith(what)]).mean()
        if share("water") > .3 and share("land", "pebble", "mainland") < .1:  # the others lie on a beach
            boats |= m
    for i, n in names.items():
        m = ids == i
        if boats.any() and 0 < m.sum() < boats.sum() and not (boats & m).any() and not water[m].any():
            rim = ndimage.binary_dilation(m, iterations=2) & ~m; boats |= m if boats[rim].mean() > .6 else False
    kinds[boats] = 44
    return kinds


def as_painted(place, names, ids, z, metre):
    """ids and z without the upper rims that the painting does not have: what lies behind comes out there."""
    for what, by in LOWER.get(place, {}).items():
        m = np.isin(ids, [i for i, n in names.items() if n == what]); k = round(by * metre)
        rim = m & ~np.pad(m, ((k, 0), (0, 0)))[:-k]; behind = tuple(ndimage.distance_transform_edt(m, return_distances=False, return_indices=True))
        ids, z = np.where(rim, ids[behind], ids), np.where(rim, z[behind], z)
    return ids, z


def geometry(raw, out):
    meta = json.load(open(f"{raw}/place.json")); d = dict(np.load(f"{raw}/data.npz")); walk = np.load(f"{raw}/walk.npz")
    names = {int(k): v[0].split(".")[0] for k, v in meta["objects"].items()}
    ids, d["z"] = as_painted(os.path.basename(raw), names, d["ids"], d["z"], d["ids"].shape[1] / meta["size"][0])
    kind = np.zeros(max(names) + 2, np.uint8); sway = np.zeros(max(names) + 2, np.float32)
    for i, n in names.items():
        kind[i] = 128 if n.startswith("water") else 16 if n.startswith(LEAVES) else 0
        sway[i] = max([v for k, v in SWAY.items() if n.startswith(k)], default=0)
    kind[0] = 255
    cm = np.clip(np.rint(d["z"] / 10), 0, 65535).astype(np.uint16); cm[ids == 0] = 0
    h, w = ids.shape; small = (w // 2, h // 2); surface = kind[ids]; floats = afloat(names, ids); surface[floats > 0] = floats[floats > 0]
    lift, burns, burning = flames(meta, names, ids, d["z"].astype(np.float32) / 1000 - 8, os.path.basename(raw))
    surface[lift > 0] = 36; surface[burns & (lift > 0)] = 32
    webp(f"{out}/height.webp", np.dstack([surface, cm & 255, cm >> 8]).astype(np.uint8), 101)
    n = d["normal"].astype(np.float32) / 127; n = cv2.resize(cv2.GaussianBlur(n, (0, 0), 1.2), small, interpolation=cv2.INTER_AREA)
    # around what floats the water goes along, less and less over half a metre
    drift = np.clip(1 - ndimage.distance_transform_edt(floats == 0) / (w / meta["size"][0]) / .5, 0, 1) if floats.any() else np.zeros(ids.shape, np.float32)
    s = cv2.GaussianBlur(sway[ids], (0, 0), 5); s = np.where(lift > 0, lift, np.where((floats > 0) | (kind[ids] == 128), np.maximum(s, drift), s))
    s = cv2.resize(s.astype(np.float32), small, interpolation=cv2.INTER_AREA)
    shore = ndimage.distance_transform_edt(kind[ids] == 128) / (w / meta["size"][0])
    shore = cv2.resize(cv2.GaussianBlur((255 - 254 * np.clip(shore / 1.2, 0, 1)).astype(np.float32), (0, 0), 1.5), small, interpolation=cv2.INTER_AREA)
    webp(f"{out}/aux.webp", np.clip(np.dstack([s * 255, n[..., 1] * 127 + 128, n[..., 0] * 127 + 128, shore]), 0, 255).astype(np.uint8), 90)
    # walk grid cropped to what can be reached; clearance is the distance to the nearest cell nobody may stand in
    cell = float(walk["cell"]); reach = walk["walk"]; ys, xs = np.nonzero(reach); pad = 6
    y0, y1, x0, x1 = max(ys.min() - pad, 0), ys.max() + pad, max(xs.min() - pad, 0), xs.max() + pad
    # reach was eroded by the body radius: grow it back inside the open ground to get the true edges
    grown = ndimage.binary_dilation(reach, iterations=3) & ~walk["blocked"]
    clear = ndimage.distance_transform_edt(np.pad(grown, 1))[1:-1, 1:-1] * cell - cell / 2
    height = np.clip(np.rint((walk["height"] + 8) * 100), 0, 65535).astype(np.uint16)
    crop = (slice(y0, y1), slice(x0, x1)); gh, gw = height[crop].shape
    lo = walk["origin"]; keys = {}
    for mood, (tilt, _, turn) in meta["keys"].items():
        t, r = np.radians(tilt), np.radians(turn); keys[mood] = [round(float(v), 4) for v in (np.sin(t) * np.sin(r), -np.sin(t) * np.cos(r), np.cos(t))]
    head = {"size": meta["size"], "centre": meta["centre"], "elevation": meta["elevation"], "grid": [gw, gh], "cell": cell,
            "origin": [float(lo[0] + x0 * cell), float(lo[1] + y0 * cell)], "keys": keys, "lamps": [[*lamp[:3], "cold" if i in UNLIT.get(os.path.basename(raw), ()) else "fire" if i in OPEN.get(os.path.basename(raw), {}) else lamp[3]] for i, lamp in enumerate(meta["lamps"])], "flames": burning, "anchors": meta["anchors"]}
    head = json.dumps(head, separators=(",", ":")).encode()
    body = zlib.compress(height[crop].astype("<u2").tobytes() + np.clip(clear[crop] / 0.02, 0, 255).astype(np.uint8).tobytes(), 9)
    open(f"{out}/ground.place", "wb").write(b"PLC1" + struct.pack("<I", len(head)) + head + body)
    print(f"{len(burning)} flames, {int((floats > 0).any() and ndimage.label(floats > 0)[1])} things afloat")
    hidden = [n for n, (x, y, *_ ) in meta["anchors"].items() if covered(d["z"] / 1000 - 8, meta, walk, x, y)]
    print("anchors hidden behind something:", hidden or "none")
    for f in ("height.webp", "aux.webp", "ground.place"):
        print(f, os.path.getsize(f"{out}/{f}") // 1024, "KB")


def picture(painting, raw, out, width=4608):
    img = cv2.imread(painting); size = (width, width * img.shape[0] // img.shape[1])
    if img.shape[1] != width:
        img = cv2.resize(img, size, interpolation=cv2.INTER_AREA if img.shape[1] > width else cv2.INTER_LANCZOS4)
    webp(out, img, 88)
    # light on people: the painting's own colour near them, relative to the picture's average, taken from level ground only
    d = np.load(f"{raw}/data.npz"); meta = json.load(open(f"{raw}/place.json")); ids = d["ids"]
    water = np.isin(ids, [int(k) for k, v in meta["objects"].items() if v[0].startswith("water")])
    small = (width // 16, size[1] // 16); lin = (cv2.resize(img, small, interpolation=cv2.INTER_AREA).astype(np.float32) / 255) ** 2.2
    level = cv2.resize(((d["normal"][..., 2] > 110) & ~water & (ids > 0)).astype(np.float32), small, interpolation=cv2.INTER_AREA) + 0.004
    s = 0.7 * meta["scale"] * small[0] / (meta["size"][0] * meta["scale"])
    lit = cv2.GaussianBlur(lin * level[..., None], (0, 0), s) / cv2.GaussianBlur(level, (0, 0), s)[..., None]
    webp(out.replace(".webp", ".light.webp"), np.clip(np.sqrt(lit) * 255, 0, 255).astype(np.uint8), 92)
    print(out, os.path.getsize(out) // 1024, "KB")


if __name__ == "__main__":
    {"geometry": geometry, "picture": picture}[sys.argv[1]](*sys.argv[2:])
