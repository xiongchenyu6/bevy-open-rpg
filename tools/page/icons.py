#!/usr/bin/env python3
"""Makes web/icons: the letter 剑 of the written name on a ring of ink.  python3 tools/page/icons.py [folder like assets/ui]"""
import sys
from pathlib import Path
from PIL import Image, ImageChops, ImageFilter

ROOT = Path(__file__).resolve().parents[2]
UI = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / 'assets/ui'
GROUND, PAPER, VERMILION = (17, 23, 25), (234, 223, 198), (181, 50, 42)
SIDE = 1024
SWORD = (0, 390, 382, 780)  # where the letter is in ui/ink/name.webp


def shape(path, box=None):
    picture = Image.open(UI / path).convert('RGBA')
    alpha = picture.crop(box).getchannel('A') if box else picture.getchannel('A')
    return alpha.crop(alpha.getbbox())


def lay(ground, colour, mask, size, middle):
    """Paints a shape in one colour; `size` is its longer side, both in parts of the icon."""
    scale = size * SIDE / max(mask.size)
    mask = mask.resize([round(side * scale) for side in mask.size], Image.Resampling.LANCZOS)
    corner = [round(at * SIDE - side / 2) for at, side in zip(middle, mask.size)]
    ground.paste(colour, (*corner, corner[0] + mask.width, corner[1] + mask.height), mask)


def icon(part):
    """`part` is how much of the side the picture takes: a phone may cut everything off outside the middle."""
    picture = Image.new('RGB', (SIDE, SIDE), GROUND)
    lay(picture, VERMILION, shape('ink/enso.webp'), 0.94 * part, (0.5, 0.5))
    lay(picture, PAPER, shape('ink/name.webp', SWORD), 0.80 * part, (0.5, 0.5))
    return picture


OUT = ROOT / 'web/icons'
OUT.mkdir(exist_ok=True)
for name, side, part in [('icon-180', 180, 0.96), ('icon-192', 192, 1.0), ('icon-512', 512, 1.0), ('maskable-512', 512, 0.76), ('favicon', 48, 1.06)]:
    icon(part).resize((side, side), Image.Resampling.LANCZOS).quantize(128, dither=Image.Dither.NONE).save(OUT / f'{name}.png', optimize=True)
    print(name, side, round((OUT / f'{name}.png').stat().st_size / 1024, 1), 'KB')
