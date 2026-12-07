"""Regenerates logo/ and gems/ SVGs. Requires: pip install fonttools cairosvg"""
import os, cairosvg
from glyphs import font, text_path

OUT = str(__import__("pathlib").Path(__file__).resolve().parent.parent)
PREV = os.environ.get("PREVIEW_DIR", "/tmp/jewel-thief-brand-preview")
os.makedirs(f"{OUT}/logo", exist_ok=True)
os.makedirs(PREV, exist_ok=True)

INK, PEARL, SMOKE, GRAPHITE = "#0B0B0D", "#ECE8E1", "#8A8A94", "#23232A"

bod = font("BodoniModa[opsz,wght].ttf", wght=500, opsz=96)
bodW = font("BodoniModa[opsz,wght].ttf", wght=500, opsz=40)
bodS = font("BodoniModa[opsz,wght].ttf", wght=500, opsz=11)
ital = font("BodoniModa-Italic[opsz,wght].ttf", wght=400, opsz=28)


def octa(x, y, w, h, c):
    return f"M{x+c},{y}H{x+w-c}L{x+w},{y+c}V{y+h-c}L{x+w-c},{y+h}H{x+c}L{x},{y+h-c}V{y+c}Z"


def monogram_group(fill, frame=True, uid="m"):
    """JT ligature, T stem continues into J hook. Native box: x -78..723, y 130..1390."""
    dy = 240
    T, _ = text_path(bod, "T", 1000, 0, 1000)
    J, _ = text_path(bod, "J", 1000, 43.1, 1000 + dy)
    jt = 1000 + dy - 750
    g = (f'<clipPath id="{uid}t"><rect x="-100" y="0" width="1000" height="985"/></clipPath>'
         f'<clipPath id="{uid}j"><rect x="-100" y="{jt+40}" width="1000" height="2000"/></clipPath>'
         f'<g fill="{fill}"><path d="{T}" clip-path="url(#{uid}t)"/><path d="{J}" clip-path="url(#{uid}j)"/></g>')
    if frame:
        cx, top, bot, w = 322.5, 130, 1390, 800
        h = bot - top
        g += (f'<g fill="none" stroke="{fill}"><path d="{octa(cx-w/2, top, w, h, 110)}" stroke-width="10"/>'
              f'<path d="{octa(cx-w/2+26, top+26, w-52, h-52, 100)}" stroke-width="3"/></g>')
    return g


MONO_VB = (-78 - 10, 130 - 10, 800 + 20, 1260 + 20)


def svg(vb, body, title, w=None, bg=None):
    x, y, vw, vh = vb
    size = f' width="{w}" height="{w*vh/vw:.0f}"' if w else ""
    bgr = f'<rect x="{x}" y="{y}" width="{vw}" height="{vh}" fill="{bg}"/>' if bg else ""
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{x} {y} {vw} {vh}"{size} role="img" aria-label="{title}">'
            f'<title>{title}</title>{bgr}{body}</svg>\n')


def save(name, content, preview_w=600):
    with open(f"{OUT}/logo/{name}.svg", "w") as f:
        f.write(content)
    cairosvg.svg2png(bytestring=content.encode(), write_to=f"{PREV}/{name}.png", output_width=preview_w,
                     background_color="#555")


# Monogram
for variant, fill in (("pearl", PEARL), ("ink", INK)):
    save(f"monogram-{variant}", svg(MONO_VB, monogram_group(fill), "Jewel Thief monogram"))

# Wordmark: JEWEL THIEF, tracked caps
WM_SIZE, WM_TRACK = 200, 0.10


def wordmark(fill, x, y, anchor="start"):
    d, w = text_path(bodW, "JEWEL THIEF", WM_SIZE, x, y, tracking=WM_TRACK, anchor=anchor)
    return f'<path fill="{fill}" d="{d}"/>', w


_, WM_W = wordmark(PEARL, 0, 0)
for variant, fill in (("pearl", PEARL), ("ink", INK)):
    p, _ = wordmark(fill, 0, 150)
    save(f"wordmark-{variant}", svg((-10, -10, WM_W + 20, 190), p, "Jewel Thief"), 900)

# Stacked lockup: monogram, wordmark, hairline, tagline
TAG = "EVERY FORTUNE HAS A WEAK POINT"


def lockup(fill, muted):
    s = 0.30
    mw = 800 * s
    cx = WM_W / 2
    body = f'<g transform="translate({cx - 322.5*s},{-130*s}) scale({s})">{monogram_group(fill, uid="l")}</g>'
    y0 = 1260 * s + 90
    p, _ = wordmark(fill, cx, y0 + 150, "middle")
    body += p
    ty = y0 + 150 + 90
    body += f'<rect x="{cx-60}" y="{ty-40}" width="120" height="2" fill="{muted}"/>'
    d, _ = text_path(bodS, TAG, 34, cx, ty + 20, tracking=0.30, anchor="middle")
    body += f'<path fill="{muted}" d="{d}"/>'
    return svg((-40, -40, WM_W + 80, ty + 20 + 80), body, "Jewel Thief — Every fortune has a weak point")


save("lockup-pearl", lockup(PEARL, SMOKE), 900)
save("lockup-ink", lockup(INK, "#5A5A63"), 900)

# App icon: monogram on ink, rounded square, 1024 grid
ICON = 1024
s = 0.62
icon_body = (f'<rect width="{ICON}" height="{ICON}" rx="180" fill="{INK}"/>'
             f'<rect x="8" y="8" width="{ICON-16}" height="{ICON-16}" rx="174" fill="none" stroke="{GRAPHITE}" stroke-width="4"/>'
             f'<g transform="translate({ICON/2 - 322.5*s},{ICON/2 - 760*s}) scale({s})">{monogram_group(PEARL, frame=False, uid="i")}</g>')
save("app-icon", svg((0, 0, ICON, ICON), icon_body, "Jewel Thief app icon"), 512)

# Calling card: 3.5 x 2 in at 300 units/in
CW, CH = 1050, 600
cs = 0.30
card = (f'<rect width="{CW}" height="{CH}" rx="14" fill="{INK}"/>'
        f'<path d="{octa(28, 28, CW-56, CH-56, 36)}" fill="none" stroke="{GRAPHITE}" stroke-width="2"/>'
        f'<g transform="translate({190 - 322.5*cs},{CH/2 - 760*cs}) scale({cs})">{monogram_group(PEARL, uid="c")}</g>'
        f'<rect x="355" y="150" width="1.5" height="300" fill="{GRAPHITE}"/>')
lines = [("With my compliments", ital, 54, PEARL, 285),
         ("— and my thanks for your hospitality.", ital, 34, SMOKE, 345)]
for t, f, sz, col, y in lines:
    d, _ = text_path(f, t, sz, 410, y)
    card += f'<path fill="{col}" d="{d}"/>'
save("calling-card", svg((0, 0, CW, CH), card, "Calling card: With my compliments"), 900)

# Gems: step cut, brilliant diamond
from gems import GEMS, gem

os.makedirs(f"{OUT}/gems", exist_ok=True)
strip = ""
for i, (name, (color, cut)) in enumerate(GEMS.items()):
    body = gem(name)
    with open(f"{OUT}/gems/{name}.svg", "w") as f:
        f.write(svg((0, 0, 100, 100), body, f"{name.title()} ({cut} cut)"))
    strip += f'<g transform="translate({i*110},0)">{body}</g>'
cairosvg.svg2png(bytestring=svg((-10, -10, 790, 120), strip, "gems", bg=INK).encode(),
                 write_to=f"{PREV}/gems.png", output_width=900)
print("done")
