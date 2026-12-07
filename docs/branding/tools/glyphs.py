from functools import lru_cache
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.pens.boundsPen import BoundsPen

FONTS = str(__import__("pathlib").Path(__file__).resolve().parent.parent / "fonts") + "/"


@lru_cache
def font(name, **axes):
    return instantiateVariableFont(TTFont(FONTS + name), axes)


def text_path(f, text, size, x=0.0, y=0.0, tracking=0.0, anchor="start"):
    """Return (svg path d, width) for text with baseline at y. tracking in em."""
    upm = f["head"].unitsPerEm
    s = size / upm
    cmap, gs, hmtx = f.getBestCmap(), f.getGlyphSet(), f["hmtx"]
    names = [cmap[ord(c)] for c in text]
    adv = [hmtx[n][0] * s + tracking * size for n in names]
    width = sum(adv) - tracking * size
    if anchor == "middle":
        x -= width / 2
    elif anchor == "end":
        x -= width
    pen = SVGPathPen(gs, ntos=lambda v: f"{v:.2f}".rstrip("0").rstrip("."))
    cx = x
    for n, a in zip(names, adv):
        gs[n].draw(TransformPen(pen, (s, 0, 0, -s, cx, y)))
        cx += a
    return pen.getCommands(), width


def glyph_bounds(f, ch):
    gs = f.getGlyphSet()
    bp = BoundsPen(gs)
    gs[f.getBestCmap()[ord(ch)]].draw(bp)
    return bp.bounds, f["head"].unitsPerEm
