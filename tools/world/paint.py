"""Paint a location from its Blender picture.

paint.py <place> <mood> <rawdir> <workdir> [--draft] [--seed 1] [--out assets/places/<place>/<mood>.webp]

The whole view is repainted once, pulled back onto the layout, enlarged, then repainted again in sixteen
overlapping parts for brushwork at full size. Every part keeps the light of the whole picture and is
joined along the seam where neighbours agree best. The painter moves everything by a few pixels, so it
always gets a margin around the picture that is cut off after pulling back.

PAINTER   command: <out.png> <WxH> <seed> <prompt> -r <reference.png>   (sd.cpp with FLUX.2 klein 4B)
ENLARGER  command: <in.png> <out.png>                                   (RealESRGAN x4plus)
"""
import argparse
import hashlib
import json
import os
import shlex
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

import cv2
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
STYLE = ("Repaint this plain 3D layout as a finished hand-painted environment for a premium Chinese wuxia fantasy role-playing game. "
         "Confident ink brush outlines with varied line weight, layered gouache and watercolour washes, rich believable materials: {materials}. "
         "Keep every object and every path edge exactly where it is and add no new objects, same shape, same size, same high isometric camera, same composition, same framing.")
MATERIALS = "weathered grey roof tiles, aged timber, stained white plaster, worn stone with moss in the joints"
END = "Clean still picture without people, animals, writing, falling rain, mist or border."
REFINE = ("Refine this crop of a hand-painted game environment into a high-resolution finished painting. Keep the exact layout, every edge, every object, "
          "all colours and all light exactly as they are. Add fine hand-painted detail: {detail}, crisp ink linework with varied weight, subtle paper-grain watercolour texture.")
DETAIL = ("chipped edges and hairline cracks in the paving stones, moss and tiny weeds in the joints, wood grain, nail heads, individual roof tiles with worn rims")
WIDTH, PART = 4608, (1280, 1024)
MARGIN = 48   # of 2048 pixels, and of WIDTH


def run(command, *args):
    r = subprocess.run([*shlex.split(command), *map(str, args)], capture_output=True, text=True)
    if r.returncode:
        sys.exit(f"{command} failed: {(r.stderr or r.stdout)[-800:]}")


def structure(img):
    """edges and texture without colour or brightness, comparable between a render and a painting"""
    g = cv2.cvtColor(img, cv2.COLOR_BGR2GRAY).astype(np.float32); m = cv2.GaussianBlur(g, (0, 0), 12)
    s = np.sqrt(cv2.GaussianBlur((g - m) ** 2, (0, 0), 12)) + 4
    return np.clip((g - m) / s * 50 + 128, 0, 255)


def drift(ref, img, size, reach):
    """how far img moved from ref, as a smooth field, with the median and 90th percentile in pixels"""
    a, b = structure(ref), structure(img); h, w = a.shape; win = cv2.createHanningWindow((size, size), cv2.CV_32F)
    num, den = np.zeros((h // 8 + 1, w // 8 + 1, 2), np.float32), np.zeros((h // 8 + 1, w // 8 + 1), np.float32); far = []
    for y in range(0, h - size + 1, size // 2):
        for x in range(0, w - size + 1, size // 2):
            (dx, dy), q = cv2.phaseCorrelate(a[y:y + size, x:x + size], b[y:y + size, x:x + size], win)
            if q > 0.12 and np.hypot(dx, dy) < reach:
                c = (y + size // 2) // 8, (x + size // 2) // 8; num[c] += np.array([dx, dy]) * q; den[c] += q; far.append(np.hypot(dx, dy))
    k = size / 10; num, den = cv2.GaussianBlur(num, (0, 0), k), cv2.GaussianBlur(den, (0, 0), k)
    field = cv2.resize(num / (den[..., None] + 1e-4), (w, h), interpolation=cv2.INTER_CUBIC)
    return field, (np.median(far), np.percentile(far, 90)) if far else (0.0, 0.0)


def pull_back(ref, img, passes):
    h, w = img.shape[:2]; gx, gy = np.meshgrid(np.arange(w, dtype=np.float32), np.arange(h, dtype=np.float32)); total = np.zeros((h, w, 2), np.float32); out = img; seen = []
    for size, reach in passes:
        field, stat = drift(ref, out, size, reach); seen.append("%.1f/%.1f" % stat)
        total = cv2.remap(total, gx + field[..., 0], gy + field[..., 1], cv2.INTER_LINEAR, borderMode=cv2.BORDER_REPLICATE) + field
        out = cv2.remap(img, gx + total[..., 0], gy + total[..., 1], cv2.INTER_LANCZOS4, borderMode=cv2.BORDER_REFLECT)
    return out, " -> ".join(seen + ["%.1f/%.1f" % drift(ref, out, *passes[-1])[1]])


def keep_light(whole, part, sigma=26):
    """the part's brushwork under the whole picture's light"""
    a, b = (np.float32(x / 255.0) ** 2.2 for x in (whole, part)); e = 0.004
    ratio = np.clip((cv2.GaussianBlur(a, (0, 0), sigma) + e) / (cv2.GaussianBlur(b, (0, 0), sigma) + e), 0.4, 2.5)
    out = np.clip(np.clip(b * ratio, 0, 1) ** (1 / 2.2), 0, 1).astype(np.float32)
    # colour follows the whole picture more closely than brightness does, or neighbouring parts differ in tint
    x, y = cv2.cvtColor(whole / 255, cv2.COLOR_BGR2Lab), cv2.cvtColor(out, cv2.COLOR_BGR2Lab)
    y[..., 1:] += cv2.GaussianBlur(x[..., 1:] - y[..., 1:], (0, 0), 9)
    return np.clip(cv2.cvtColor(y, cv2.COLOR_Lab2BGR) * 255, 0, 255)


def seam(a, b):
    """weight of b along the cheapest cut through the overlap (axis 1 runs across the cut)"""
    cost = cv2.GaussianBlur(np.abs(a - b).sum(2), (0, 0), 2) + 1; h, w = cost.shape; acc = cost.copy()
    for y in range(1, h):
        p = np.pad(acc[y - 1], 1, constant_values=1e9); acc[y] += np.minimum(np.minimum(p[:-2], p[1:-1]), p[2:])
    cut = np.empty(h, int); edge = min(12, w // 4); cut[-1] = edge + acc[-1, edge:w - edge].argmin()
    for y in range(h - 2, -1, -1):
        lo, hi = max(cut[y + 1] - 1, edge), min(cut[y + 1] + 2, w - edge); cut[y] = lo + acc[y, lo:hi].argmin()
    x = np.arange(w)[None]; return np.clip((x - cut[:, None]) / 10 + 0.5, 0, 1)[..., None].astype(np.float32)


def join(a, b, overlap):
    """brushwork changes along the seam, broad colour across the whole overlap"""
    p, q = a[:, -overlap:], b[:, :overlap]; w = seam(p, q); wide = np.linspace(0, 1, overlap, dtype=np.float32)[None, :, None]; wide = wide * wide * (3 - 2 * wide)
    low = [cv2.GaussianBlur(np.ascontiguousarray(i), (0, 0), 30) for i in (p, q)]
    mid = (p - low[0]) * (1 - w) + (q - low[1]) * w + low[0] * (1 - wide) + low[1] * wide
    return np.concatenate([a[:, :-overlap], mid, b[:, overlap:]], 1)


def stains(img, raw, out):
    """Mud, blood and scorch marks are clues: laid on afterwards, because the painter turns them into leaves."""
    names = json.load(open(f"{raw}/place.json"))["objects"]; ids = np.load(f"{raw}/data.npz")["ids"]
    mask = np.isin(ids, [int(k) for k, v in names.items() if v[0].startswith("decal")]).astype(np.float32)
    mask = cv2.GaussianBlur(cv2.resize(mask, img.shape[1::-1], interpolation=cv2.INTER_LINEAR), (0, 0), 2.2)
    grain = cv2.GaussianBlur(np.random.default_rng(1).random(mask.shape, np.float32), (0, 0), 3); grain = np.clip((grain - .5) * 9 + .75, .35, 1)
    k = (mask * grain * .82)[..., None]; cv2.imwrite(out, np.clip(img * (1 - k) + np.array([22, 24, 28]) * k, 0, 255).astype(np.uint8)); return out


def main():
    ap = argparse.ArgumentParser(); [ap.add_argument(n) for n in ("place", "mood", "raw", "work")]
    ap.add_argument("--draft", action="store_true"); ap.add_argument("--seed", type=int); ap.add_argument("--out"); a = ap.parse_args()
    mood = json.load(open(f"{HERE}/places/{a.place}.json"))[a.mood]; beauty = f"{a.raw}/beauty.{a.mood}.png"; seed = a.seed or mood.get("seed", 1)
    painter = os.environ["PAINTER"]; enlarger = os.environ["ENLARGER"]
    # work is kept per layout, wording and seed, so an interrupted run continues and a changed one starts again
    mark = hashlib.md5(open(beauty, "rb").read() + json.dumps([STYLE, END, REFINE, MARGIN, mood, seed]).encode()).hexdigest()[:8]
    work = f"{a.work}/{a.mood}-{mark}"; os.makedirs(work, exist_ok=True); w = lambda n: f"{work}/{n}.png"
    layout = cv2.imread(beauty); h, wd = layout.shape[:2]; mx, my = MARGIN * wd // 2048, MARGIN * h // 2048
    if not os.path.exists(w("base")):
        layout = cv2.copyMakeBorder(cv2.resize(layout, (wd - 2 * mx, h - 2 * my), interpolation=cv2.INTER_AREA), my, my, mx, mx, cv2.BORDER_REFLECT_101); cv2.imwrite(w("layout"), layout)
        run(painter, w("raw"), f"{wd}x{h}", seed, " ".join([STYLE.format(materials=mood.get("materials", MATERIALS)), mood["look"], END]), "-r", w("layout"))
        base, moved = pull_back(layout, cv2.imread(w("raw")), [(192, 24), (96, 12)]); print("layout drift median/p90 px:", moved, flush=True)
        cv2.imwrite(w("base"), base)
    if a.draft:  # soft, but it shows what the final will look like without taking the card for the enlarger
        base = cv2.imread(w("base"))[my:h - my, mx:wd - mx]; final = w("draft"); cv2.imwrite(final, cv2.resize(base, (WIDTH, WIDTH * h // wd), interpolation=cv2.INTER_LANCZOS4))
    elif not os.path.exists(w("large")):
        run(enlarger, w("base"), w("x4")); big = cv2.imread(w("x4"))
        if big is None or big.shape[:2] != (4 * h, 4 * wd):
            sys.exit(f"{enlarger}: expected a picture of {4 * wd}x{4 * h}")
        big = big[4 * my:4 * (h - my), 4 * mx:4 * (wd - mx)]; cv2.imwrite(w("large"), cv2.resize(big, (WIDTH, WIDTH * h // wd), interpolation=cv2.INTER_AREA)); os.remove(w("x4"))
    if not a.draft:
        large = cv2.imread(w("large")); large = cv2.copyMakeBorder(large, *[MARGIN] * 4, cv2.BORDER_REFLECT_101); H, W = large.shape[:2]; pw, ph = PART; nx, ny = 4, 4; xs = [round(i * (W - pw) / (nx - 1)) for i in range(nx)]; ys = [round(i * (H - ph) / (ny - 1)) for i in range(ny)]
        text = REFINE.format(detail=mood.get("detail", DETAIL))

        def part(i):
            x, y = xs[i % nx], ys[i // nx]; src = w(f"in{i:02}"); dst = w(f"part{i:02}")
            if not os.path.exists(dst):
                cv2.imwrite(src, large[y:y + ph, x:x + pw]); run(painter, dst, f"{pw}x{ph}", seed * 100 + i, text, "-r", src)
            whole = large[y:y + ph, x:x + pw]; img, moved = pull_back(whole, cv2.imread(dst), [(256, 40), (128, 20), (64, 8)]); print(f"part {i} drift", moved, flush=True)
            return keep_light(whole.astype(np.float32), img.astype(np.float32))
        with ThreadPoolExecutor(int(os.environ.get("PAINTERS", 1))) as pool:
            parts = list(pool.map(part, range(nx * ny)))
        rows = []
        for r in range(ny):
            row = parts[r * nx]
            for c in range(1, nx): row = join(row, parts[r * nx + c], xs[c - 1] + pw - xs[c])
            rows.append(row.transpose(1, 0, 2))
        img = rows[0]
        for r in range(1, ny): img = join(img, rows[r], ys[r - 1] + ph - ys[r])
        final = w("final"); cv2.imwrite(final, np.clip(img.transpose(1, 0, 2)[MARGIN:-MARGIN, MARGIN:-MARGIN], 0, 255).astype(np.uint8))
    final = stains(cv2.imread(final), a.raw, w("stained"))
    run(sys.executable, f"{HERE}/export.py", "picture", final, a.raw, a.out or f"{HERE}/../../assets/places/{a.place}/{a.mood}.webp")
    print("painted", a.place, a.mood)


if __name__ == "__main__":
    main()
