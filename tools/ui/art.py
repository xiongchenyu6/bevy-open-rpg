"""Paint the pictures of the interface that art.json describes, and prepare the chosen ones for the game.

art.py paint <raw dir> [name or folder ...]     every seed, to <raw dir>/<name>.<seed>.png; PAINTER is the command: <model> <out.png> <WxH> <seed> <prompt> [-r <picture to paint over>]
art.py sheet <raw dir> <out.jpg> [name or folder ...]   all seeds side by side, to choose from
art.py make <raw dir> [name or folder ...]      assets/ui/<name>.webp (events, faces and plates: assets/<name>.webp) from the picked seeds

A draft is a raw picture that others are painted over. Where words do not get an object right it is `drawn`: a sketch by hand or a render, kept with the raw pictures. `over` may name several."""
import json, os, subprocess, sys
import cv2
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__)); ASSETS = os.environ.get("ASSETS", os.path.join(HERE, "../../assets"))
ART = json.load(open(f"{HERE}/art.json"))["art"]


def chosen(names):
    return {n: a for n, a in ART.items() if not names or n in names or n.split("/")[0] in names}


def crop(rgba, margin=0.0, square=False):
    """The part that is not transparent, with a margin in proportion to its size."""
    ys, xs = np.nonzero(rgba[..., 3] > 24)
    x0, x1, y0, y1 = xs.min(), xs.max() + 1, ys.min(), ys.max() + 1
    w, h = x1 - x0, y1 - y0
    if square:
        s = max(w, h); x0 -= (s - w) // 2; y0 -= (s - h) // 2; w = h = s
    m = int(max(w, h) * margin); out = np.zeros((h + 2 * m, w + 2 * m, 4), rgba.dtype); out[..., :3] = rgba[..., :3].max()
    sx, sy = max(0, x0 - m), max(0, y0 - m); part = rgba[sy:y0 + h + m, sx:x0 + w + m]
    out[sy - (y0 - m):, sx - (x0 - m):][:part.shape[0], :part.shape[1]] = part
    return out


def ink(img, dark, light):
    """Black ink on white paper as white with alpha."""
    grey = cv2.cvtColor(img, cv2.COLOR_BGR2GRAY).astype(np.float32) / 255
    alpha = np.clip((light - grey) / (light - dark), 0, 1)
    return np.dstack([np.full((*grey.shape, 3), 255, np.uint8), (alpha * 255).astype(np.uint8)])


def cut(img, ground):
    """The object without the plain ground around it."""
    f = img.astype(np.float32) / 255; b, g, r = cv2.split(f)
    if ground == "green":
        key = np.clip((g - np.maximum(r, b)) / 0.45, 0, 1); alpha = 1 - key
        f[..., 1] = np.minimum(g, np.maximum(r, b) * 1.02)
    else:
        far = f.max(2) if ground == "black" else 1 - f.min(2)
        alpha = np.clip((far - 0.10) / 0.16, 0, 1)
    solid = (alpha > 0.5).astype(np.uint8); n, label, stats, _ = cv2.connectedComponentsWithStats(solid)
    keep = np.isin(label, [i for i in range(1, n) if stats[i, 4] > 0.02 * solid.size]).astype(np.uint8)
    if ground != "green":  # an edge that is half ground shows half of its colour
        a = np.maximum(alpha, 0.3)[..., None]; f = np.clip((f - (1 - a) * (ground == "white")) / a, 0, 1)
    inner = cv2.morphologyEx(keep, cv2.MORPH_CLOSE, np.ones((25, 25), np.uint8))
    alpha = np.where(cv2.erode(inner, np.ones((9, 9), np.uint8)) > 0, 1, alpha * cv2.dilate(keep, np.ones((3, 3), np.uint8)))
    return np.dstack([(f * 255).astype(np.uint8), (alpha * 255).astype(np.uint8)])


def make(raw, name, a):
    img = cv2.imread(f"{raw}/{name}.{a['pick']}.png"); kind = a["kind"]; quality = a.get("quality", 88)
    if kind == "card":  # the painter sometimes leaves the edge of the paper bare
        y, x = (round(a.get("inset", 0.035) * side) for side in img.shape[:2]); img = img[y:img.shape[0] - y, x:img.shape[1] - x]
    elif kind == "icon":
        img = ink(img, 0.25, 0.70)
        if "trim" in a: img = crop(img); img = img[round(a["trim"] * img.shape[0]):]  # a cord that it hangs from
        img = crop(img, 0.05, True)
    elif kind == "mask": img = crop(ink(img, 0.10, 0.93))
    elif kind == "cut":
        img = crop(cut(img, a["ground"])); img = img[round(a.get("trim", 0) * img.shape[0]):]
        if a.get("shadow"):  # the one it throws on the ground is left around it like a dark haze
            img[..., 3] = np.clip((img[..., 3] / 255 - 0.8) / 0.18, 0, 1) * 255
        img[..., :3] = (img[..., :3] * np.array(a.get("tone", [1, 1, 1])[::-1])).astype(np.uint8)
    if kind in ("icon", "mask"): quality = 101  # lossless
    w, h = a["out"]; h = h or round(w * img.shape[0] / img.shape[1]); w = w or round(h * img.shape[1] / img.shape[0])
    way = cv2.INTER_AREA if w <= img.shape[1] else cv2.INTER_CUBIC
    if img.shape[2] == 4:  # colour under transparent texels must not bleed into the edge
        alpha = img[..., 3:].astype(np.float32) / 255; pre = cv2.resize(img[..., :3] * alpha, (w, h), interpolation=way)
        small = np.clip(cv2.resize(alpha, (w, h), interpolation=way), 0, 1)[..., None]
        rgb = np.where(small > 0.004, pre / np.maximum(small, 0.004), 255 if kind != "cut" else 0)
        img = np.dstack([np.clip(rgb, 0, 255), small * 255]).round().astype(np.uint8)
    else: img = cv2.resize(img, (w, h), interpolation=way)
    path = f"{ASSETS}/{'' if name.startswith(('events', 'faces', 'plates')) else 'ui/'}{name}.webp"; os.makedirs(os.path.dirname(path), exist_ok=True)
    cv2.imwrite(path, img, [cv2.IMWRITE_WEBP_QUALITY, quality]); return w, h, os.path.getsize(path)


if __name__ == "__main__":
    what, raw, rest = sys.argv[1], sys.argv[2], sys.argv[3:]
    if what == "paint":
        for name, a in chosen(rest).items():
            for seed in range(1, a["seeds"] + 1):
                path = f"{raw}/{name}.{seed}.png"
                if os.path.exists(path): continue
                if a.get("drawn"): sys.exit(f"{name} is drawn, not painted: {path} is missing")
                os.makedirs(os.path.dirname(path), exist_ok=True)
                over = [x for o in np.atleast_1d(a.get("over", [])) for x in ("-r", f"{raw}/{o}.png")]
                r = subprocess.run([*os.environ["PAINTER"].split(), "klein", path, a["size"], str(seed), a["prompt"], *over], capture_output=True, text=True)
                if not os.path.exists(path): sys.exit(f"{name}: {r.stderr[-400:]}")
            print("painted", name, flush=True)
    elif what == "sheet":
        cells = []
        for name, a in chosen(rest[1:]).items():
            for seed in range(1, 99):
                img = cv2.imread(f"{raw}/{name}.{seed}.png")
                if img is None: break
                s = min(300 / img.shape[1], 300 / img.shape[0]); img = cv2.resize(img, None, fx=s, fy=s, interpolation=cv2.INTER_AREA)
                cell = np.full((324, 304, 3), 90, np.uint8); y, x = (300 - img.shape[0]) // 2, (304 - img.shape[1]) // 2; cell[y:y + img.shape[0], x:x + img.shape[1]] = img
                cv2.putText(cell, f"{name.split('/')[1]} {seed}", (4, 318), cv2.FONT_HERSHEY_SIMPLEX, 0.5, (255, 255, 255), 1, cv2.LINE_AA); cells.append(cell)
        cols = 6; cells += [np.zeros_like(cells[0])] * (-len(cells) % cols)
        cv2.imwrite(rest[0], np.vstack([np.hstack(cells[i:i + cols]) for i in range(0, len(cells), cols)]), [cv2.IMWRITE_JPEG_QUALITY, 84])
    elif what == "make":
        for name, a in chosen(rest).items():
            if "pick" in a: print(name, *make(raw, name, a))
