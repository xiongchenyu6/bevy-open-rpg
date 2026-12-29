#!/usr/bin/env python3
"""Puts tiny copies of the title paintings into web/styles.css; the page shows them, blurred, until the paintings are there.
Run it again when a painting has changed:  python3 tools/page/standins.py [folder with wide.webp and tall.webp]"""
import base64, io, re, sys
from pathlib import Path
from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
folder = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / 'assets/ui/title'
path = ROOT / 'web/styles.css'
styles, copies = path.read_text(encoding='utf-8'), []
for name in ('wide', 'tall'):
    picture = Image.open(folder / f'{name}.webp').convert('RGB')
    styles, found = re.subn(rf'--{name}-ratio: [\d.]+;', f'--{name}-ratio: {picture.width / picture.height:.4f};', styles)
    assert found == 1, f'web/styles.css has no --{name}-ratio'
    picture.thumbnail((40, 40), Image.Resampling.LANCZOS)
    out = io.BytesIO()
    picture.save(out, 'WEBP', quality=60, method=6)
    copies.append(f'url(data:image/webp;base64,{base64.b64encode(out.getvalue()).decode()})')
    print(name, picture.size, len(copies[-1]), 'characters')
styles, found = re.subn(r'url\(data:[^)]*\)', lambda _: copies.pop(0), styles)
assert found == 2, 'web/styles.css should have the wide copy first and then the tall one'
path.write_text(styles, encoding='utf-8')
