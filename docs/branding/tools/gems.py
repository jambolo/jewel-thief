"""Faceted gem art: step cut for colored stones, brilliant cut for the diamond."""
import math

INK = "#0B0B0D"
GEMS = [("ruby", "#D7263D", "heart"), ("sapphire", "#2E5BFF", "cushion"), ("emerald", "#12A86B", "emerald"),
        ("topaz", "#F2A900", "pear"), ("amethyst", "#9B4DFF", "marquise"), ("aquamarine", "#3EC6D6", "trillion"),
        ("diamond", "#E8EEF4", "round")]
LIGHT = (-0.6, -0.8)  # from top-left


def poly(cut, n=24):
    """Outline as a point list (clockwise, screen coords, 100x100 box)."""
    if cut == "round":
        return [(50 + 44 * math.cos(2 * math.pi * i / 16 - math.pi / 2), 50 + 44 * math.sin(2 * math.pi * i / 16 - math.pi / 2)) for i in range(16)]
    if cut == "cushion":
        pts = []
        for i in range(16):
            a = 2 * math.pi * i / 16 - math.pi / 2 + math.pi / 16
            c, s = math.cos(a), math.sin(a)
            pts.append((50 + 43 * math.copysign(abs(c) ** 0.55, c), 50 + 43 * math.copysign(abs(s) ** 0.55, s)))
        return pts
    if cut == "emerald":
        return [(28, 8), (72, 8), (88, 24), (88, 76), (72, 92), (28, 92), (12, 76), (12, 24)]
    if cut == "marquise":
        # Pointed ends: half-width w * (1 - |y/h|^q) has a finite slope at the tips
        w, h, q, n = 27, 47, 2.0, 10
        ys = [-h + 2 * h * k / n for k in range(n)]
        right = [(50 + w * (1 - abs(y / h) ** q), 50 + y) for y in ys]
        left = [(100 - x, 100 - y) for x, y in right]
        return right + left
    if cut == "pear":
        cx, cy, r, tip = 50, 62, 31, (50, 5)
        d = cy - tip[1]
        al = math.asin(r / d)
        t0 = -math.pi / 2 + (math.pi / 2 - al)  # tangent point angle on the right
        span = 2 * math.pi - 2 * (math.pi / 2 - al) - math.pi + math.pi  # arc through the bottom
        n = 15
        a_start, a_end = -al + 0, math.pi + al
        arc = [(cx + r * math.cos(a), cy + r * math.sin(a)) for a in (a_start + (a_end - a_start) * k / (n - 1) for k in range(n))]
        return [tip] + arc
    if cut == "trillion":
        a, b, c = (50, 8), (93, 86), (7, 86)
        pts = []
        for p, q in ((a, b), (b, c), (c, a)):
            for k in range(3):
                t = k / 3
                pts.append((p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t))
        return pts
    if cut == "heart":
        pts = []
        for i in range(20):
            t = 2 * math.pi * i / 20
            x = 16 * math.sin(t) ** 3
            y = -(13 * math.cos(t) - 5 * math.cos(2 * t) - 2 * math.cos(3 * t) - math.cos(4 * t))
            pts.append((50 + x * 2.7, 47 + y * 2.7))
        return pts


def centroid(pts):
    return sum(p[0] for p in pts) / len(pts), sum(p[1] for p in pts) / len(pts)


def inset(pts, k, c=None, dy=0):
    cx, cy = c or centroid(pts)
    return [(cx + (x - cx) * k, cy + (y - cy) * k + dy) for x, y in pts]


def mix(hexc, t):
    """t<0 darken toward black, t>0 lighten toward white."""
    r, g, b = (int(hexc[i:i + 2], 16) for i in (1, 3, 5))
    tgt = 255 if t > 0 else 0
    t = abs(t)
    return "#%02x%02x%02x" % tuple(round(v + (tgt - v) * t) for v in (r, g, b))


def shade(face, c, gain=1.0, bias=0.0):
    fx, fy = centroid(face)
    dx, dy = fx - c[0], fy - c[1]
    d = math.hypot(dx, dy) or 1
    lam = (dx * LIGHT[0] + dy * LIGHT[1]) / d  # -1..1
    return max(-0.75, min(0.7, lam * 0.55 * gain + bias))


def P(pts):
    return "M" + " L".join(f"{x:.1f},{y:.1f}" for x, y in pts) + "Z"


def brilliant(color, cut, gid):
    o = poly(cut)
    c = centroid(o)
    c = (c[0], c[1] - 2)
    mid = inset(o, 0.78, c)
    tab = inset(o, 0.48, c)
    n = len(o)
    out = [f'<path d="{P(o)}" fill="{mix(color, -0.55)}"/>']
    for i in range(n):
        j = (i + 1) % n
        m_o = ((o[i][0] + o[j][0]) / 2, (o[i][1] + o[j][1]) / 2)
        m_mid = ((mid[i][0] + mid[j][0]) / 2, (mid[i][1] + mid[j][1]) / 2)
        faces = [
            ([o[i], m_o, mid[i]], 1.0, -0.05),          # upper girdle facets
            ([m_o, o[j], mid[j]], 1.0, -0.12),
            ([m_o, mid[j], m_mid, mid[i]], 1.1, 0.02),  # kite
            ([mid[i], m_mid, tab[i]], 0.9, 0.12),       # star facets
            ([m_mid, mid[j], tab[j]], 0.9, 0.05),
            ([m_mid, tab[j], tab[i]], 0.7, 0.18),
        ]
        for f, g, b in faces:
            out.append(f'<path d="{P(f)}" fill="{mix(color, shade(f, c, g, b))}"/>')
    out.append(f'<path d="{P(tab)}" fill="{mix(color, 0.22)}"/>')
    out.append(f'<path d="{P(tab)}" fill="url(#{gid})" />')
    out.append(f'<path d="{P(o)}" fill="none" stroke="{mix(color, 0.5)}" stroke-opacity=".5" stroke-width=".8"/>')
    out.append(f'<g fill="none" stroke="#fff" stroke-opacity=".18" stroke-width=".4">' +
               "".join(f'<path d="M{o[i][0]:.1f},{o[i][1]:.1f} L{mid[i][0]:.1f},{mid[i][1]:.1f} L{tab[i][0]:.1f},{tab[i][1]:.1f}"/>' for i in range(n)) + "</g>")
    sx, sy = tab[0]
    out.append(f'<path d="M{c[0]-14},{c[1]-18} l3,-5 l3,5 l5,3 l-5,3 l-3,5 l-3,-5 l-5,-3 z" fill="#fff" opacity=".75"/>')
    return "".join(out)


def step(color, cut, gid, rings=3):
    o = poly(cut)
    c = centroid(o)
    levels = [o] + [inset(o, 1 - 0.17 * (k + 1), c) for k in range(rings)]
    n = len(o)
    out = []
    for k in range(rings):
        a, b = levels[k], levels[k + 1]
        for i in range(n):
            j = (i + 1) % n
            f = [a[i], a[j], b[j], b[i]]
            out.append(f'<path d="{P(f)}" fill="{mix(color, shade(f, c, 1.25 - 0.25 * k, -0.1 + 0.08 * k))}"/>')
    tab = levels[-1]
    out.append(f'<path d="{P(tab)}" fill="{mix(color, 0.15)}"/>')
    out.append(f'<path d="{P(tab)}" fill="url(#{gid})"/>')
    out.append(f'<g fill="none" stroke="#fff" stroke-opacity=".22" stroke-width=".5">' +
               "".join(f'<path d="{P(l)}"/>' for l in levels) +
               "".join(f'<path d="M{o[i][0]:.1f},{o[i][1]:.1f} L{tab[i][0]:.1f},{tab[i][1]:.1f}"/>' for i in range(n)) + "</g>")
    out.append(f'<path d="M{c[0]-14},{c[1]-16} l2.5,-4 l2.5,4 l4,2.5 l-4,2.5 l-2.5,4 l-2.5,-4 l-4,-2.5 z" fill="#fff" opacity=".7"/>')
    return "".join(out)



GEMS = {name: (color, cut) for name, color, cut in GEMS}


def gem(name):
    """SVG body for one gem in a 100x100 box."""
    color, cut = GEMS[name]
    gid = f"sheen-{name}"
    defs = (f'<defs><linearGradient id="{gid}" x1="0" y1="0" x2="1" y2="1">'
            '<stop offset="0" stop-color="#fff" stop-opacity=".35"/><stop offset=".5" stop-color="#fff" stop-opacity="0"/>'
            '</linearGradient></defs>')
    return defs + (brilliant if name == "diamond" else step)(color, cut, gid)
