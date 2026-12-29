#!/usr/bin/env python3
"""Validate shipped polish art: uv run --with pillow python tools/verify_polish_assets.py."""
from pathlib import Path
from PIL import Image

root = Path(__file__).resolve().parents[1] / 'assets'
report = []
for name in ['village', 'bamboo', 'cave', 'river', 'plague', 'capital', 'southern', 'dream']:
    image = Image.open(root / f'backgrounds/battle-{name}.png')
    assert image.size == (1024, 576), (name, image.size)
report.append('8 complete 16:9 painted battle environments')
for name in ['attack', 'guard', 'spell', 'combo', 'item', 'flee', 'market', 'camp', 'story', 'event']:
    image = Image.open(root / f'ui/icons/{name}.png').convert('RGBA')
    assert image.size == (64, 64) and image.getchannel('A').getbbox(), name
for name in ['contact_shadow.png', 'vignette.png', 'brush.webp', 'marks.webp']:
    file = root / 'effects' / name
    assert file.stat().st_size < 300_000, name
    if name.endswith('.png'):
        alpha = Image.open(file).convert('RGBA').getchannel('A')
        assert alpha.getextrema()[0] == 0 and alpha.getbbox(), name
report.append('10 command/map icons and 4 effect textures')
assert (root / 'fonts/NotoSansCJKsc-Regular.otf').stat().st_size > 1000000
assert 'SIL OPEN FONT LICENSE' in (root / 'fonts/OFL.txt').read_text()
report.append('Noto CJK font and redistributable license present')
print('\n'.join(report))
