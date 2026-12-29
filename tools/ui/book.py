"""Parts of the book that need no painter: the ribbon that marks a page, its cover, a drop of ink, a fade.

book.py            writes assets/ui/{ink,paper}/*.webp; the cover takes its cloth's colour and its slip from the painted book and sheet"""
import os
import numpy as np
from PIL import Image, ImageDraw, ImageFilter
import drawings
from drawings import UI, noise, step

rng = drawings.rng = np.random.default_rng(29)


def save(name, rgb, alpha, half=True, quality=92):
    """Quality above 100 is lossless."""
    img = Image.fromarray((np.dstack([rgb, alpha]).clip(0, 1) * 255).round().astype(np.uint8), "RGBA"); path = f"{UI}/{name}.webp"
    if half: img = img.convert("RGBa").resize((img.width // 2, img.height // 2), Image.LANCZOS).convert("RGBA")
    img.save(path, quality=min(quality, 100), lossless=quality > 100, method=6, exact=True); print(name, *img.size, os.path.getsize(path))


def grey(value):
    return np.repeat(value[..., None], 3, 2)


def ribbon(w=1240, h=380):
    """Pale silk that takes any colour: comes from the left, ends in a swallowtail."""
    y, x = np.mgrid[0:h, 0:w].astype(np.float32); v = y / h
    sway = 7 * noise(1, w, 1, 260)[0]; top, low = 12 + sway, h - 12 - 7 * noise(1, w, 1, 230)[0]
    across = (y - top) / (low - top)
    end = w - 14 - 128 * (1 - np.abs(2 * across - 1)).clip(0) ** 0.94 - 10 * noise(h, 1, 60, 1)
    alpha = step(0, 3, y - top) * step(0, 3, low - y) * step(0, 4, end - x)
    folds = np.sin(across * 7.0 + 2.2 * noise(h, w, 400, 420) + 0.5) * 0.5 + 0.5
    light = 0.66 + 0.20 * folds + 0.10 * (noise(h, w, 90, 520) - 0.5)
    light += 0.085 * (noise(h, w, 2.2, 150) - 0.5) + 0.045 * (noise(h, w, 26, 2.4) - 0.5)  # warp and weft
    edge = np.minimum(y - top, low - y)
    light *= 1 - 0.30 * np.exp(-((edge - 19) / 2.6) ** 2) + 0.10 * np.exp(-((edge - 25) / 2.4) ** 2)  # the hem
    light *= 1 - 0.22 * np.exp(-edge / 7)
    curl = (end - x) / h
    light *= 1 + 0.16 * np.exp(-((curl - 0.30) / 0.13) ** 2) - 0.26 * np.exp(-curl / 0.10)
    save("paper/ribbon", grey(light), alpha)


def dot(s=256):
    """One touch of a full brush."""
    y, x = np.mgrid[0:s, 0:s].astype(np.float32) - s / 2 + 0.5; a = np.arctan2(y, x)
    r = np.hypot(x, y) / (0.43 * s + 6 * np.sin(2 * a + 0.7) + 4 * np.sin(3 * a + 2) + 2.5 * np.sin(5 * a + 1) + 1.5 * np.sin(9 * a))
    body = 0.80 + 0.12 * noise(s, s, 60, 60) + 0.16 * step(0.72, 0.95, r)  # the rim dries darker
    save("ink/dot", np.ones((s, s, 3)), body * (1 - step(0.955, 1.02, r)), quality=101)


def cloth(w, h, base):
    """Indigo cloth with its fibres."""
    fibres = Image.new("L", (w, h), 0); pen = ImageDraw.Draw(fibres)
    for _ in range(w * h // 70):
        x, y = rng.random(2) * (w, h); a = rng.random() * np.pi * 2; n = rng.uniform(4, 15)
        pen.line([(x, y), (x + n * np.cos(a), y + n * np.sin(a)), (x + 1.8 * n * np.cos(a + 0.6), y + 1.8 * n * np.sin(a + 0.6))], fill=int(rng.uniform(40, 200)), width=1)
    fibres = np.asarray(fibres.filter(ImageFilter.GaussianBlur(0.7))).astype(np.float32) / 255
    shade = 0.74 + 0.34 * noise(h, w, 260, 260) + 0.30 * (noise(h, w, 2.5, 2.5) - 0.5) + 0.12 * (noise(h, w, 30, 30) - 0.5)
    return base * shade[..., None] + fibres[..., None] * np.array([0.13, 0.19, 0.33]) * 0.85


def cover(w=1400, h=1720):
    """The front of a book sewn with thread; the blank slip for its title is `paper/slip`."""
    book = np.asarray(Image.open(f"{UI}/paper/book.webp").convert("RGB")).astype(np.float32) / 255
    base = np.median(book[200:900, 1508:1522].reshape(-1, 3), 0)
    img = cloth(w, h, base); y, x = np.mgrid[0:h, 0:w].astype(np.float32)
    edge = np.minimum(np.minimum(x, w - 1 - x), np.minimum(y, h - 1 - y)) + 5 * (noise(h, w, 40, 40) - 0.5)
    worn = np.exp(-np.maximum(edge - 8, 0) / 9) * noise(h, w, 34, 34)
    img = img * (1 - 0.5 * np.exp(-edge / 6))[..., None] + worn[..., None] * np.array([0.20, 0.21, 0.24]) * 0.8
    img *= (1 - 0.34 * np.exp(-((x - 150) / 9) ** 2))[..., None]  # where the cover bends
    thread, shadow = Image.new("L", (w, h), 0), Image.new("L", (w, h), 0); line = 104
    ys = [66, 0.27 * h, 0.5 * h, 0.73 * h, h - 66]
    for mask, off in ((shadow, 5), (thread, 0)):
        pen = ImageDraw.Draw(mask)
        pen.line([(line + off, ys[0] + off), (line + off, ys[-1] + off)], fill=255, width=9)
        for at in ys: pen.line([(0, at + off), (line + off, at + off)], fill=255, width=9)
        pen.line([(line + off, ys[0] + off), (line + off, 0)], fill=255, width=9); pen.line([(line + off, ys[-1] + off), (line + off, h)], fill=255, width=9)
    shadow = np.asarray(shadow.filter(ImageFilter.GaussianBlur(4))).astype(np.float32)[..., None] / 255
    twist = 0.82 + 0.18 * np.sin((x + y) * 0.55); body = np.asarray(thread.filter(ImageFilter.GaussianBlur(1))).astype(np.float32)[..., None] / 255
    img = img * (1 - 0.6 * shadow); img = img * (1 - body) + np.array([0.86, 0.80, 0.66]) * twist[..., None] * body
    alpha = step(0, 3, edge + 2)
    save("paper/cover", img, alpha, quality=88)
    sheet = np.asarray(Image.open(f"{UI}/paper/sheet.webp").convert("RGB")).astype(np.float32) / 255
    sw, sh = 230, 760; slip = sheet[120:120 + sh, 300:300 + sw].copy(); y, x = np.mgrid[0:sh, 0:sw].astype(np.float32)
    near = np.minimum(np.minimum(x, sw - 1 - x), np.minimum(y, sh - 1 - y))
    frame = step(1.4, 0.4, np.abs(near - 17) - 2.4) * (0.86 + 0.14 * noise(sh, sw, 40, 40)) + 0.8 * step(1.2, 0.2, np.abs(near - 26) - 0.6)
    slip = slip * (1 - 0.10 * np.exp(-near / 9))[..., None]; slip = slip * (1 - 0.86 * frame.clip(0, 1)[..., None]) + np.array([0.07, 0.07, 0.08]) * 0.86 * frame.clip(0, 1)[..., None]
    save("paper/slip", slip, step(0, 2, near + 1), half=False, quality=90)


def fade(w=8, h=64):
    save("ink/fade", np.ones((h, w, 3)), np.repeat(step(0, 1, np.linspace(0, 1, h))[:, None], w, 1), half=False, quality=101)


if __name__ == "__main__":
    ribbon(); dot(); cover(); fade()
