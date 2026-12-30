"""Signs for moves of a foe that are put together from painted ones: a guard split in two, a blade that waits, a bird over the
ground; and two strokes that point ahead, for words that run past.

signs.py           writes assets/ui/icons/{crush,parry,soar,rush}.webp"""
import math
import numpy as np
from PIL import Image, ImageDraw, ImageFilter
from drawings import UI

rng = np.random.default_rng(5)
painted = lambda name: np.asarray(Image.open(f"{UI}/icons/{name}.webp").convert("RGBA").getchannel("A")).astype(float) / 255
N = painted("guard").shape[0]


def image(a):
    return Image.fromarray((np.clip(a, 0, 1) * 255).astype("uint8"))


def placed(a, scale, turn, dx, dy):
    """The sign `a` scaled, turned by degrees and moved by shares of the picture."""
    im = image(a).rotate(turn, Image.BICUBIC, expand=True); w, h = (max(1, round(side * scale)) for side in im.size)
    canvas = Image.new("L", (N, N)); canvas.paste(im.resize((w, h), Image.LANCZOS), (round(N * (.5 + dx) - w / 2), round(N * (.5 + dy) - h / 2)))
    return np.asarray(canvas).astype(float) / 255


def drawn(paint):
    """What `paint` draws, four times as large, on a canvas of 0..1."""
    big = Image.new("L", (N * 4, N * 4)); paint(ImageDraw.Draw(big), N * 4)
    return np.asarray(big.resize((N, N), Image.LANCZOS)).astype(float) / 255


def stroke(points, width):
    """A line through `points` with the rough edge of a brush."""
    line = drawn(lambda d, s: d.line([(x * s, y * s) for x, y in points], fill=255, width=round(width * s), joint="curve"))
    grain = np.asarray(image(rng.random((N // 6, N // 6))).resize((N, N), Image.BICUBIC)).astype(float) / 255
    soft = np.asarray(image(line).filter(ImageFilter.GaussianBlur(N / 90))).astype(float) / 255
    return np.clip((soft - .5 + (grain - .5) * .35) * 8 + .5, 0, 1)


def crush():
    gap = stroke([(.56, -.05), (.47, .22), (.58, .40), (.42, .60), (.53, .80), (.44, 1.05)], .10)
    y, x = np.mgrid[0:N, 0:N] / N; left = x < np.interp(y, [0, .22, .40, .60, .80, 1], [.55, .47, .58, .42, .53, .45])
    guard = painted("guard") * (1 - gap)
    return np.maximum(placed(guard * left, .94, 7, -.035, .01), placed(guard * ~left, .94, -7, .035, -.01))


def parry():
    arc = lambda t: (.52 + .3885 * math.cos(t), .56 - .37 * math.sin(t))
    back = stroke([arc(t) for t in np.linspace(.32, 2.55, 24)], .085); x, y = arc(2.72)
    tip = drawn(lambda d, s: d.polygon([((x + dx) * s, (y + dy) * s) for dx, dy in ((-.06, .12), (-.105, -.125), (.15, -.01))], fill=255))
    return np.maximum(placed(painted("elem_sword"), 1.12, 102, 0, .20), np.maximum(back, tip))


def soar():
    ground = placed(stroke([(.16, .5), (.40, .47), (.66, .5), (.86, .485)], .055), 1, 0, 0, .40)
    return np.maximum(placed(painted("flee"), .86, -8, 0, -.10), ground)


def rush():
    ahead = lambda x: stroke([(x, .20), (x + .29, .50), (x, .80)], .115)
    return np.maximum(ahead(.16), ahead(.50))


for sign in (crush, parry, soar, rush):
    rgba = np.full((N, N, 4), 255, "uint8"); rgba[..., 3] = (np.clip(sign(), 0, 1) * 255).astype("uint8")
    Image.fromarray(rgba).save(f"{UI}/icons/{sign.__name__}.webp", lossless=True)
