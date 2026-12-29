#!/usr/bin/env python3
"""Draws the signs that only the page needs, white like the painted icons of the game:  python3 tools/page/signs.py [folder like assets/ui]"""
import math, random, sys
from pathlib import Path
from PIL import Image, ImageChops, ImageDraw, ImageFilter

UI = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parents[2] / 'assets/ui'
SIDE, OUT = 1024, 128


def grain(size, seed):
    """Grey clouds of about `size` pixels."""
    side = SIDE // size + 2
    dots = Image.frombytes('L', (side, side), random.Random(seed).randbytes(side * side))
    return dots.resize((SIDE, SIDE), Image.Resampling.BICUBIC)


def save(shape, name, seed):
    """Gives the shape the uneven edge of a brush."""
    edge = Image.blend(grain(46, seed), grain(12, seed + 7), 0.45).point(lambda v: v * 0.36)
    inked = ImageChops.add(shape.filter(ImageFilter.GaussianBlur(9)), edge).point(lambda v: 255 * (v > 168))
    picture = Image.new('RGBA', (OUT, OUT), 'white')
    picture.putalpha(inked.filter(ImageFilter.GaussianBlur(2)).resize((OUT, OUT), Image.Resampling.LANCZOS))
    path = UI / f'icons/{name}.webp'
    picture.save(path, quality=90, method=6)
    print(path.name, path.stat().st_size, 'bytes')


def strokes(*lines):
    """Each line is a width and its corners. It begins full and ends thin."""
    shape = Image.new('L', (SIDE, SIDE))
    pen = ImageDraw.Draw(shape)
    for width, *corners in lines:
        for step in range(161):
            way = step / 160
            part, along = divmod(way * (len(corners) - 1), 1)
            (x0, y0), (x1, y1) = corners[int(part)], corners[min(int(part) + 1, len(corners) - 1)]
            x, y = x0 + (x1 - x0) * along, y0 + (y1 - y0) * along
            r = width * (0.62 + 0.38 * math.sin(math.pi * min(1, way * 1.25 + 0.12))) * (1 - 0.45 * max(0, way - 0.72) / 0.28)
            pen.ellipse((x - r, y - r, x + r, y + r), fill=255)
    return shape


def cog(teeth=8):
    shape = Image.new('L', (SIDE, SIDE))
    pen, middle, corners = ImageDraw.Draw(shape), SIDE / 2, []
    for tooth in range(teeth):
        for part, r in ((-0.31, 330), (-0.20, 452), (0.20, 452), (0.31, 330)):
            turn = 2 * math.pi * (tooth + part) / teeth + 0.06
            corners.append((middle + r * math.cos(turn), middle + r * math.sin(turn)))
    pen.polygon(corners, fill=255)
    pen.circle((middle, middle), 345, fill=255)
    pen.circle((middle, middle), 150, fill=0)
    return shape


save(cog(), 'settings', 3)
save(strokes((74, (200, 190), (520, 500), (838, 836)), (74, (836, 196), (510, 520), (188, 830))), 'close', 5)
save(strokes((66, (512, 90), (512, 640)), (64, (270, 420), (512, 690)), (64, (754, 420), (512, 690)),
             (58, (130, 660), (140, 900), (512, 912), (884, 900), (894, 660))), 'install', 7)
save(strokes((62, (512, 660), (512, 110)), (58, (512, 90), (296, 310)), (58, (512, 90), (728, 310)),
             (54, (330, 440), (180, 446), (176, 920), (512, 930), (848, 920), (844, 446), (694, 440))), 'share', 9)
