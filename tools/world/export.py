"""Turn a location's raw Blender passes into the files the game loads.

export.py geometry <rawdir> <assets/places/name>       height.webp, aux.webp, ground.place
export.py picture  <painting.png> <rawdir> <out.webp>  the painting and the light it throws on people (<out>.light.webp)

height.webp (lossless, 48 px/m): R,G height above -8 m in centimetres (high, low byte), B surface: 0 solid, 128 water, 255 nothing
aux.webp (24 px/m): R,G horizontal normal, B how far the wind moves the surface, A 255 on land falling to 1 in water 1.2 m from any edge
ground.place: "PLC1", length and JSON header, then zlib(height u16 cm, clearance u8 in 2 cm units) of the walk grid
"""
import json
import os
import struct
import sys
import zlib

import cv2
import numpy as np
from scipy import ndimage

SWAY = {"willow": 1.0, "bamboo": 0.9, "tree": 0.6, "banana": 0.7, "shrub": 0.45, "grass": 0.35, "reed": 1.0, "banner": 1.0, "cloth": 0.8, "lotus": 0.3}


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


def geometry(raw, out):
    meta = json.load(open(f"{raw}/place.json")); d = np.load(f"{raw}/data.npz"); walk = np.load(f"{raw}/walk.npz")
    names = {int(k): v[0].split(".")[0] for k, v in meta["objects"].items()}; ids = d["ids"]
    kind = np.zeros(max(names) + 2, np.uint8); sway = np.zeros(max(names) + 2, np.float32)
    for i, n in names.items():
        kind[i] = 128 if n.startswith("water") else 0
        sway[i] = max([v for k, v in SWAY.items() if n.startswith(k)], default=0)
    kind[0] = 255
    cm = np.clip(np.rint(d["z"] / 10), 0, 65535).astype(np.uint16); cm[ids == 0] = 0
    webp(f"{out}/height.webp", np.dstack([kind[ids], cm & 255, cm >> 8]).astype(np.uint8), 101)
    h, w = ids.shape; small = (w // 2, h // 2)
    n = d["normal"].astype(np.float32) / 127; n = cv2.resize(cv2.GaussianBlur(n, (0, 0), 1.2), small, interpolation=cv2.INTER_AREA)
    s = cv2.resize(cv2.GaussianBlur(sway[ids], (0, 0), 5), small, interpolation=cv2.INTER_AREA)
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
            "origin": [float(lo[0] + x0 * cell), float(lo[1] + y0 * cell)], "keys": keys, "lamps": meta["lamps"], "anchors": meta["anchors"]}
    head = json.dumps(head, separators=(",", ":")).encode()
    body = zlib.compress(height[crop].astype("<u2").tobytes() + np.clip(clear[crop] / 0.02, 0, 255).astype(np.uint8).tobytes(), 9)
    open(f"{out}/ground.place", "wb").write(b"PLC1" + struct.pack("<I", len(head)) + head + body)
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
