"""Whether a painting still lies over its scene, and the way back when it has drifted.

level.py check <renders> <assets/places> <out> <place.mood>...   measures every painting, into <out>/<place.mood>.npz
level.py pull  <renders> <assets/places> <out> <place.mood>...   pulls the lossless painting back: <out>/<place.mood>.png

The painter redraws what it sees, and a wall may end up half a metre beside the ground it stands on. `check` finds for
every spot of the render where the painting has it. Shifts are pixels of the height map (2048 x 1280, 2.34 cm each): under
4 for nine tenths of a painting is good. What moved on its own (a statue, a stump) is listed apart: move it in the scene,
since pulling it would bend it. `pull` leaves alone what is right already; export the result with export.py picture.
"""
import glob
import os
import sys

import cv2
import numpy as np
from scipy import ndimage

W, H = 2048, 1280
# how far apart two parts of the ground have to be to move differently
SMOOTH = 52
ROWS, COLUMNS = np.mgrid[0:H, 0:W].astype(np.float32)


def blur(image, sigma):
    return cv2.GaussianBlur(image, (0, 0), sigma)


def outlines(image, width, fine=1.0):
    """Edges, evened out until a render and a drawing of the same thing look alike."""
    small = cv2.resize(image, (width, width * H // W), interpolation=cv2.INTER_AREA)
    light = blur(cv2.cvtColor(small, cv2.COLOR_BGR2LAB)[..., 0].astype(np.float32), fine)
    slope = np.hypot(cv2.Sobel(light, cv2.CV_32F, 1, 0), cv2.Sobel(light, cv2.CV_32F, 0, 1))
    edges = blur(np.log1p(slope), 1.6 * fine)
    mean = blur(edges, 14 * fine)
    spread = np.sqrt(np.maximum(blur(edges * edges, 14 * fine) - mean * mean, 1e-3))
    return np.clip((edges - mean) / (spread + 0.12) * 38 + 110, 0, 255).astype(np.uint8)


def likeness(a, b, sigma=12):
    a, b = a.astype(np.float32), b.astype(np.float32)
    mean_a, mean_b = blur(a, sigma), blur(b, sigma)
    own = (blur(a * a, sigma) - mean_a**2) * (blur(b * b, sigma) - mean_b**2)
    return (blur(a * b, sigma) - mean_a * mean_b) / np.sqrt(np.maximum(own, 1))


def pulled(image, shift):
    return cv2.remap(
        image, COLUMNS + shift[..., 0], ROWS + shift[..., 1], cv2.INTER_LINEAR, borderMode=cv2.BORDER_REPLICATE
    )


def matched(render, painting, step, half, reach, guess=None):
    """For the points of a grid: where the painting has the patch around them, and how sure that is."""
    high, wide = render.shape
    rows, columns = np.arange(step // 2, high, step), np.arange(step // 2, wide, step)
    shift = np.zeros((len(rows), len(columns), 2), np.float32)
    sure = np.zeros(shift.shape[:2], np.float32)
    pad = half + reach + 40
    around = cv2.copyMakeBorder(painting, pad, pad, pad, pad, cv2.BORDER_REFLECT)
    for i, y in enumerate(rows):
        for j, x in enumerate(columns):
            top, low = max(y - half, 0), min(y + half + 1, high)
            left, right = max(x - half, 0), min(x + half + 1, wide)
            patch = render[top:low, left:right]
            if patch.std() < 8:
                continue
            by_x, by_y = (0, 0) if guess is None else np.round(guess[y, x]).astype(int)
            area = around[
                pad + top - reach + by_y : pad + low + reach + by_y,
                pad + left - reach + by_x : pad + right + reach + by_x,
            ]
            if area.shape[0] < patch.shape[0] or area.shape[1] < patch.shape[1]:
                continue
            like = cv2.matchTemplate(area, patch, cv2.TM_CCOEFF_NORMED)
            yy, xx = np.mgrid[0 : like.shape[0], 0 : like.shape[1]]
            # of two that look the same it is the nearer one
            near = like - 0.0012 * np.hypot(yy - reach, xx - reach)
            _, best, _, (px, py) = cv2.minMaxLoc(near)
            second = near[np.hypot(yy - py, xx - px) > 7].max()
            shift[i, j] = (px - reach + by_x, py - reach + by_y)
            sure[i, j] = max(like[py, px] - 0.25, 0) * np.clip((best - second) / 0.08, 0, 1)
    # nothing moves without two neighbours
    agree = np.zeros(sure.shape)
    for by in [(-1, -1), (-1, 0), (-1, 1), (0, -1), (0, 1), (1, -1), (1, 0), (1, 1)]:
        same = np.linalg.norm(shift - np.roll(shift, by, (0, 1)), axis=2) < 7
        agree += same * (np.roll(sure, by, (0, 1)) > 0.04)
    return rows, columns, shift, sure * (agree >= 2)


def spread_out(rows, columns, shift, sure, shape, sigma):
    """From the grid to every pixel; from farther away where nothing is near."""
    weight, sums = np.zeros(shape, np.float32), np.zeros((*shape, 2), np.float32)
    y, x = np.meshgrid(rows, columns, indexing="ij")
    weight[y, x], sums[y, x] = sure, shift * sure[..., None]
    out, have = np.zeros_like(sums), np.zeros(shape, np.float32)
    for wider in (1, 2, 4, 8, 16):
        there = blur(weight, sigma * wider)
        mean = blur(sums, sigma * wider) / np.maximum(there, 1e-9)[..., None]
        new = np.clip(there * (sigma * wider) ** 2 * 6.28 / (0.5 * wider), 0, 1) * (1 - have)
        out += mean * new[..., None]
        have += new
    return out / np.maximum(have, 1e-6)[..., None]


def measure(render, painting):
    """The shift of the ground, the shift of every single thing, how sure that is, and the likeness before and after."""
    half = [outlines(image, W // 2, 0.9) for image in (render, painting)]
    rough = spread_out(*matched(*half, 16, 40, 52), half[0].shape, 14)
    rough = spread_out(*matched(*half, 12, 18, 14, rough), half[0].shape, 10)
    start = cv2.resize(rough, (W, H), interpolation=cv2.INTER_LINEAR) * 2

    a, b = outlines(render, W), outlines(painting, W)
    c = pulled(b, start)
    flow = cv2.DISOpticalFlow_create(cv2.DISOPTICAL_FLOW_PRESET_MEDIUM)
    flow.setFinestScale(1)
    flow.setPatchSize(12)
    flow.setPatchStride(4)
    flow.setVariationalRefinementIterations(8)
    fine, back = flow.calc(a, c, None), flow.calc(c, a, None)
    lost = np.linalg.norm(fine + pulled(back, fine), axis=2)
    known = ((lost < 1.5) & (np.linalg.norm(fine, axis=2) < 14)).astype(np.float32)
    # the fine part counts only where it is sure and makes both more alike
    whole = fine + np.dstack([pulled(start[..., k], fine) for k in (0, 1)])
    new = known * np.clip(likeness(a, pulled(b, whole)), 0, 1) ** 2 + 1e-4
    old = np.clip(likeness(a, c), 0, 1) ** 2 * 0.3 + 1e-4
    close = blur(whole * new[..., None] + start * old[..., None], 14) / blur(new + old, 14)[..., None]
    close = close.astype(np.float32)
    sure = np.clip(likeness(a, pulled(b, close)) - 0.25, 0, 1) ** 2 + 1e-5

    # the ground moves smoothly, and what moved on its own has no say in it
    small = [cv2.resize(q, (W // 4, H // 4), interpolation=cv2.INTER_AREA) for q in (close[..., 0], close[..., 1], sure)]
    say = small[2]
    for _ in range(8):
        total = blur(say, SMOOTH / 4)
        ground = [blur(q * say, SMOOTH / 4) / total for q in small[:2]]
        off = np.hypot(small[0] - ground[0], small[1] - ground[1])
        say = small[2] * np.clip(1 - (off / 9) ** 2, 0, 1) ** 2 + small[2] * 1e-4
    ground = cv2.resize(np.dstack(ground), (W, H), interpolation=cv2.INTER_CUBIC)
    return ground, close, sure, likeness(a, b).mean(), likeness(a, pulled(b, ground)).mean()


def report(name, ground, close, sure, before, after):
    far = np.linalg.norm(ground, axis=2)
    print(
        f"{name}: shift median {np.median(far):.1f}, 90% {np.percentile(far, 90):.1f}, most {far.max():.0f} px;"
        f" likeness {before:.3f} -> {after:.3f}"
    )
    own = (np.linalg.norm(close - ground, axis=2) > 8) & (sure > 0.02)
    parts, count = ndimage.label(ndimage.binary_opening(own, iterations=6))
    sizes = ndimage.sum(parts > 0, parts, range(1, count + 1))
    for i in np.argsort(sizes)[::-1][:14]:
        if sizes[i] > 900:
            part = parts == i + 1
            y, x = np.nonzero(part)
            by = np.median((close - ground)[part], 0)
            print(f"    on its own: {len(y)} px around ({x.mean():.0f}, {y.mean():.0f}) by ({by[0]:.0f}, {by[1]:.0f})")


def master(folder, mood, shipped):
    """The lossless painting that the shipped one was made from."""
    small = lambda image: cv2.resize(image, (W, H), interpolation=cv2.INTER_AREA).astype(int)
    steps = [p for p in glob.glob(f"{folder}/paint/{mood}-*/*.png") if os.path.basename(p) in ("final.png", "stained.png", "fixed.png")]
    off = {path: np.abs(small(cv2.imread(path)) - small(shipped)).mean() for path in steps}
    best = min(off, key=off.get)
    print("  from", best, f"which differs by {off[best]:.2f}")
    return cv2.imread(best)


def pull(painting, ground):
    far = np.linalg.norm(ground, axis=2)
    much = np.clip((far - 2.0) / 3.5, 0, 1)
    much = blur((much * much * (3 - 2 * much)).astype(np.float32), 12)
    high, wide = painting.shape[:2]
    shift = cv2.resize(ground * much[..., None], (wide, high), interpolation=cv2.INTER_CUBIC) * (wide / W)
    y, x = np.mgrid[0:high, 0:wide].astype(np.float32)
    out = cv2.remap(painting, x + shift[..., 0], y + shift[..., 1], cv2.INTER_LANCZOS4, borderMode=cv2.BORDER_REFLECT_101)
    still = np.linalg.norm(shift, axis=2) < 0.02
    out[still] = painting[still]
    print(f"  moved {(~still).mean():.0%} of it")
    return out


if __name__ == "__main__":
    what, renders, places, out, *names = sys.argv[1:]
    os.makedirs(out, exist_ok=True)
    for name in names:
        place, mood = name.split(".")
        shipped = cv2.imread(f"{places}/{place}/{mood}.webp")
        if what == "check":
            found = measure(cv2.imread(f"{renders}/{place}/beauty.{mood}.png"), shipped)
            np.savez_compressed(f"{out}/{name}.npz", ground=found[0].astype(np.float16))
            report(name, *found)
        else:
            ground = np.load(f"{out}/{name}.npz")["ground"].astype(np.float32)
            cv2.imwrite(f"{out}/{name}.png", pull(master(f"{renders}/{place}", mood, shipped), ground))
