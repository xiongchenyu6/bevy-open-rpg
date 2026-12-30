"""Cut the two fonts down to the characters that the texts use.  fonts.py <dir with the full fonts>

Noto Serif SC at weight 600                 <dir>/NotoSerifSC.ttf (the variable font)
Ma Shan Zheng, for names and headings       <dir>/MaShanZheng.ttf; what it lacks is taken from the first
  the game   assets/fonts/{body,brush}.ttf   the texts in src/
  the page   web/fonts/{words,brush}.woff2   the texts in web/ and the names of the places; the brush only for web/names.js
Both are under the SIL Open Font License (assets/fonts/OFL.txt, web/fonts/OFL.txt). Run it again after adding texts:
the tests `every_character_can_be_drawn` and tools/test_page.cjs fail while one is missing."""
import copy, glob, os, re, sys
from fontTools import subset
from fontTools.pens.transformPen import TransformPen
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib import TTFont
from fontTools.varLib import instancer

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."); FULL = sys.argv[1]
text = "".join(line.split("//")[0] for path in glob.glob(f"{ROOT}/src/**/*.rs", recursive=True) for line in open(path, encoding="utf-8"))
chars = {c for c in text if ord(c) > 126} | {chr(c) for c in range(32, 127)} | set("·—…「」『』《》，。、；：？！（）×↑↓←→％＋－")


def cut(font, wanted, features=()):
    options = subset.Options(); options.layout_features = list(features); options.hinting = False; options.notdef_outline = True; options.name_IDs = [0, 1, 2, 3, 4, 5, 6, 13, 14]
    s = subset.Subsetter(options); s.populate(unicodes=[ord(c) for c in wanted]); s.subset(font); return font


def page_font(full, name, wanted):
    lacking = {c for c in wanted if ord(c) not in full.getBestCmap()}
    if lacking: print(f"not in the page's {name} font:", "".join(sorted(lacking)))
    font = cut(full, wanted - lacking, ["kern"]); font.flavor = "woff2"; path = f"{ROOT}/web/fonts/{name}.woff2"; font.save(path)
    print("page", name, round(os.path.getsize(path) / 1024, 1), "KB", len(wanted), "characters")


body = instancer.instantiateVariableFont(TTFont(f"{FULL}/NotoSerifSC.ttf"), {"wght": 600}, inplace=True)

page = "".join(open(path, encoding="utf-8").read() for path in glob.glob(f"{ROOT}/web/*.js") + [f"{ROOT}/web/index.html"])
page += "".join(re.findall('title: "(.+)"', open(f"{ROOT}/src/game/roguelike/mod.rs", encoding="utf-8").read()))
page_font(copy.deepcopy(body), "words", {c for c in page if ord(c) > 126} | {chr(c) for c in range(32, 127)})
page_font(TTFont(f"{FULL}/MaShanZheng.ttf"), "brush", {c for c in open(f"{ROOT}/web/names.js", encoding="utf-8").read() if c.isalnum() or c in "’ "})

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
