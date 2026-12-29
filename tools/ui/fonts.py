"""Cut the two fonts of the game down to the characters that its texts use.  fonts.py <dir with the full fonts>

body.ttf   Noto Serif SC at weight 600                 <dir>/NotoSerifSC.ttf (the variable font)
brush.ttf  Ma Shan Zheng, for names and headings       <dir>/MaShanZheng.ttf; what it lacks is taken from the body font
Both are under the SIL Open Font License (assets/fonts/OFL.txt). Run it again after adding texts: the test
`every_character_can_be_drawn` fails while one is missing."""
import glob, os, sys
from fontTools import subset
from fontTools.pens.transformPen import TransformPen
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib import TTFont
from fontTools.varLib import instancer

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."); FULL = sys.argv[1]
text = "".join(line.split("//")[0] for path in glob.glob(f"{ROOT}/src/**/*.rs", recursive=True) for line in open(path, encoding="utf-8"))
chars = {c for c in text if ord(c) > 126} | {chr(c) for c in range(32, 127)} | set("·—…「」『』《》，。、；：？！（）×↑↓←→％＋－")


def cut(font, wanted):
    options = subset.Options(); options.layout_features = []; options.hinting = False; options.notdef_outline = True; options.name_IDs = [0, 1, 2, 3, 4, 5, 6, 13, 14]
    s = subset.Subsetter(options); s.populate(unicodes=[ord(c) for c in wanted]); s.subset(font); return font


body = instancer.instantiateVariableFont(TTFont(f"{FULL}/NotoSerifSC.ttf"), {"wght": 600}, inplace=True)
missing = {c for c in chars if ord(c) not in body.getBestCmap()}
if missing: print("not in the body font, will not be drawn:", "".join(sorted(missing)))
chars -= missing; body = cut(body, chars); body.save(f"{ROOT}/assets/fonts/body.ttf")

brush = TTFont(f"{FULL}/MaShanZheng.ttf"); have = brush.getBestCmap(); glyphs = body.getGlyphSet(); names = body.getBestCmap()
lent = sorted(c for c in chars if ord(c) not in have); brush = cut(brush, chars - set(lent)); scale = brush["head"].unitsPerEm / body["head"].unitsPerEm
order = brush.getGlyphOrder(); tables = [t for t in brush["cmap"].tables if t.isUnicode()]
for c in lent:
    name = f"lent{ord(c):04X}"; pen = TTGlyphPen(None); glyphs[names[ord(c)]].draw(TransformPen(pen, (scale, 0, 0, scale, 0, 0)))
    order.append(name); brush["glyf"].glyphs[name] = pen.glyph(); width, bearing = body["hmtx"][names[ord(c)]]; brush["hmtx"][name] = (round(width * scale), round(bearing * scale))
    for t in tables: t.cmap[ord(c)] = name
brush.setGlyphOrder(order); brush["glyf"].glyphOrder = order; brush["maxp"].numGlyphs = len(order); brush["post"].formatType = 3.0
brush.save(f"{ROOT}/assets/fonts/brush.ttf")
for f in ("body", "brush"): print(f, os.path.getsize(f"{ROOT}/assets/fonts/{f}.ttf") // 1024, "KB")
print(len(chars), "characters;", len(lent), "lent to the brush font:", "".join(lent)[:120])
