"""Dessine la carte des niveaux (pip install pillow numpy) :
- assets/map.png, quatre images de 640x330 l'une sous l'autre (l'eau bouge) ;
- assets/map_nodes.png, les etapes ; assets/map_cloud.png et map_lock.png, ce
  qui cache les niveaux fermes.
La place des etapes et les virages du chemin sont dans assets/map.json, que
src/select.rs lit aussi."""
import json
import math
import random
import numpy as np
from PIL import Image, ImageDraw

W, H, FRAMES = 640, 330, 4
MAP = json.load(open("assets/map.json"))
PLACES = MAP["places"]

def rgb(text):
    return tuple(int(text[i:i + 2], 16) for i in (0, 2, 4)) + (255,)

INK, WHITE = rgb("231928"), rgb("ffffff")

# --- Les terres : (niveau, decalage du centre, rayons, sol, sol fonce, bord) ---
LANDS = [
    (1, (-4, -8), (47, 27), "6cc04a", "58a83e", "8a5a34"),
    (2, (0, -8), (44, 26), "8ccf58", "72b848", "8a5a34"),
    (3, (0, -10), (42, 26), "6a5f7c", "574d68", "3a3248"),
    (4, (0, -8), (44, 26), "ecc983", "dcb468", "a8773e"),
    (5, (4, -10), (50, 30), "eef6ff", "d3e6f7", "7fa8cc"),
    (6, (6, -8), (42, 25), "5c6b4e", "4a573f", "33283f"),
    (8, (0, -9), (42, 25), "7d8494", "6a7080", "3c4150"),
    (9, (0, -9), (40, 25), "a9adc0", "9297ac", "5d6178"),
    (10, (-4, -9), (46, 26), "ffc0dc", "f7a5cb", "c86a9a"),
    (12, (0, -9), (38, 25), "3c2a70", "30205c", "1c1238"),
    (13, (0, -9), (44, 26), "5a3440", "492934", "2a1620"),
    (14, (0, -5), (33, 17), "f3dca0", "e4c883", "b08a50"),
]
# Pour les ecrans tres larges ou tres hauts.
ISLETS = [(40, 96, 26, 13), (52, 214, 34, 17), (590, 150, 30, 15), (584, 262, 36, 17), (320, 300, 30, 12)]

def noise(seed, scale):
    """Du bruit doux, entre -1 et 1."""
    rng = np.random.default_rng(seed)
    small = Image.fromarray((rng.random((H // scale + 2, W // scale + 2)) * 255).astype("uint8"))
    big = small.resize(((W // scale + 2) * scale, (H // scale + 2) * scale), Image.BICUBIC)
    return np.asarray(big, dtype=float)[:H, :W] / 127.5 - 1

def ground():
    """Pour chaque pixel : le numero de sa terre, -1 dans l'eau."""
    ys, xs = np.mgrid[0:H, 0:W]
    wobble = noise(1, 12) * 0.16 + noise(2, 5) * 0.07
    best, land = np.full((H, W), 1.0), np.full((H, W), -1)
    blobs = [(PLACES[n - 1][0] + dx, PLACES[n - 1][1] + dy, rx, ry) for n, (dx, dy), (rx, ry), *_ in LANDS]
    for i, (x, y, rx, ry) in enumerate(blobs + ISLETS):
        far = np.hypot((xs - x) / rx, (ys - y) / ry) + wobble
        inside = far < best
        best[inside], land[inside] = far[inside], i
    return land

LAND = ground()
SPECK = noise(3, 3)

def base(t):
    img = np.zeros((H, W, 4), dtype="uint8")
    ys, xs = np.mgrid[0:H, 0:W]
    img[:] = rgb("3a9fd8")
    # Une eau plus claire autour des terres, plus sombre au large.
    solid = LAND >= 0
    near = solid.copy()
    for step in range(9):
        grown = near.copy()
        grown[1:], grown[:-1] = grown[1:] | near[:-1], grown[:-1] | near[1:]
        grown[:, 1:], grown[:, :-1] = grown[:, 1:] | near[:, :-1], grown[:, :-1] | near[:, 1:]
        near = grown
        if step == 2 + t % 2:
            foam = near.copy()
        if step == 1 + t % 2:
            foam_in = near.copy()
    img[noise(4, 40) < -0.15] = rgb("3394cf")
    img[near] = rgb("58bfe6")
    img[foam & ~foam_in] = rgb("b8ecfa")
    # Des vaguelettes.
    rng = random.Random(5)
    for _ in range(420):
        x, y, phase = rng.randrange(4, W - 10), rng.randrange(4, H - 4), rng.randrange(4)
        if near[y, x] or near[y, x + 6]:
            continue
        size = [0, 3, 5, 3][(t + phase) % 4]
        img[y, x + 3 - size // 2:x + 3 + (size + 1) // 2] = rgb("7fd0ef")
    # La falaise, sous le bord.
    for i in range(len(LANDS) + len(ISLETS)):
        soil, dark, cliff = LANDS[i][3:] if i < len(LANDS) else ("86cc5c", "6fb54a", "8a5a34")
        here = LAND == i
        for depth in range(5, 0, -1):
            down = np.zeros_like(here)
            down[depth:] = here[:-depth]
            img[down & ~solid] = rgb(cliff)
        img[here] = rgb(soil)
        img[here & (SPECK > 0.42)] = rgb(dark)
        edge = np.zeros_like(here)
        edge[1:] = ~solid[:-1]
        light = tuple(min(255, c + 28) for c in rgb(soil)[:3]) + (255,)
        img[here & edge] = light
    return Image.fromarray(img)

# --- Le decor de chaque monde. (x, y) : le milieu de l'etape. ---
def tree(d, x, y, leaf="2f8f4a", light="5cba5e"):
    d.rectangle([x - 1, y - 3, x, y], fill=rgb("7a4f2c"))
    d.ellipse([x - 5, y - 13, x + 4, y - 3], fill=rgb(leaf), outline=INK)
    d.rectangle([x - 2, y - 11, x, y - 10], fill=rgb(light))

def pine(d, x, y, leaf="2f7f55"):
    d.rectangle([x - 1, y - 2, x, y], fill=rgb("7a4f2c"))
    for k, half in ((3, 5), (7, 4), (11, 3)):
        d.polygon([(x - half - 1, y - k + 1), (x + half, y - k + 1), (x - 0.5, y - k - 5)], fill=rgb(leaf))
    d.point((x - 1, y - 12), fill=rgb("8fd0a0"))

def meadow(d, x, y, t):
    for dx, dy in ((-34, -6), (-24, -14), (24, -14), (31, -5)):
        tree(d, x + dx, y + dy)
    # La maison de Kitsu.
    d.rectangle([x - 11, y - 20, x + 9, y - 9], fill=rgb("f2dfb8"), outline=INK)
    d.polygon([(x - 15, y - 20), (x - 1, y - 32), (x + 13, y - 20)], fill=rgb("dc5a3c"), outline=INK)
    d.rectangle([x - 3, y - 16, x + 1, y - 9], fill=rgb("7a4f2c"), outline=INK)
    d.rectangle([x + 4, y - 17, x + 7, y - 14], fill=rgb("8fe0ff"), outline=INK)
    d.rectangle([x + 5, y - 32, x + 8, y - 26], fill=rgb("8a5a48"), outline=INK)
    for k in range(3):
        rise = (k * 4 + t) % 12
        d.rectangle([x + 6 + rise // 3, y - 36 - rise, x + 8 + rise // 3, y - 34 - rise], fill=rgb("f0f4fa"))

def hills(d, x, y, t):
    for dx, half, top, color in ((-17, 17, 21, "5fae46"), (16, 18, 25, "6dbd4e"), (0, 15, 15, "82cf5a")):
        d.pieslice([x + dx - half, y - 8 - top, x + dx + half, y - 8 + top], 180, 360, fill=rgb(color), outline=INK)
        d.arc([x + dx - half + 3, y - 5 - top, x + dx + half - 3, y - 8 + top], 200, 260, fill=rgb("b4ec84"))
    tree(d, x + 17, y - 30)
    pine(d, x - 18, y - 27)
    d.rectangle([x - 34, y - 7, x - 28, y - 6], fill=rgb("f5e65a"))

def cave(d, x, y, t):
    d.polygon([(x - 28, y - 8), (x - 20, y - 26), (x - 7, y - 37), (x + 8, y - 36), (x + 21, y - 24), (x + 28, y - 8)],
              fill=rgb("5a4f6c"), outline=INK)
    d.polygon([(x - 20, y - 26), (x - 7, y - 37), (x - 4, y - 20), (x - 14, y - 12)], fill=rgb("75698a"))
    d.pieslice([x - 11, y - 25, x + 11, y + 9], 180, 360, fill=rgb("1d1526"), outline=INK)
    glow = rgb(["ff7a20", "ff9a30", "ffb440", "ff9a30"][t])
    d.rectangle([x - 9, y - 11, x + 9, y - 8], fill=glow)
    for k, (dx, h) in enumerate(((-6, 3), (0, 5), (6, 3))):
        d.line([x + dx, y - 12 - (h + t + k) % 4, x + dx, y - 11], fill=rgb("ffd860"))
    for dx in (-8, -3, 4, 8):
        d.line([x + dx, y - 21 + abs(dx) // 2, x + dx, y - 18 + abs(dx) // 2], fill=rgb("75698a"))
    d.line([x - 34, y - 2, x - 26, y + 3], fill=glow)
    d.line([x + 24, y + 1, x + 33, y - 4], fill=glow)

def desert(d, x, y, t):
    for dx, half, top in ((14, 20, 28), (-15, 15, 20)):
        d.polygon([(x + dx - half, y - 9), (x + dx, y - 9 - top), (x + dx + half, y - 9)], fill=rgb("e0b060"), outline=INK)
        d.polygon([(x + dx, y - 9 - top + 1), (x + dx + half - 1, y - 10), (x + dx + half // 3, y - 10)], fill=rgb("b98444"))
        for k in range(5, top, 5):
            d.line([x + dx - half * k // top + 2, y - 9 - top + k, x + dx - 2, y - 9 - top + k], fill=rgb("cf9c50"))
    for dx, dy in ((-34, -5), (33, -1)):
        d.rectangle([x + dx - 1, y + dy - 11, x + dx + 1, y + dy], fill=rgb("3f8f4a"))
        d.line([x + dx - 4, y + dy - 8, x + dx - 4, y + dy - 5], fill=rgb("3f8f4a"), width=2)
        d.line([x + dx - 4, y + dy - 5, x + dx + 4, y + dy - 5], fill=rgb("3f8f4a"))
        d.line([x + dx + 4, y + dy - 10, x + dx + 4, y + dy - 5], fill=rgb("3f8f4a"), width=2)

def ice(d, x, y, t):
    for dx, half, top in ((22, 17, 27), (-19, 16, 24), (1, 20, 40)):
        px, py = x + dx, y - 8
        d.polygon([(px - half, py), (px, py - top), (px + half, py)], fill=rgb("8fb8de"), outline=rgb("3d5f8c"))
        d.polygon([(px + 1, py - top + 2), (px + half - 1, py - 1), (px + 4, py - 1)], fill=rgb("6f9acb"))
        cap = top // 2
        wide = half * cap // top
        d.polygon([(px, py - top), (px - wide, py - top + cap), (px - wide // 2, py - top + cap - 4),
                   (px, py - top + cap), (px + wide // 2, py - top + cap - 4), (px + wide, py - top + cap)], fill=WHITE)
    for dx, dy in ((-37, -2), (40, -6), (34, 3)):
        pine(d, x + dx, y + dy, "5f93a8")
    rng = random.Random(8)
    for _ in range(12):
        fx, fy = rng.randrange(-34, 40), rng.randrange(0, 40)
        d.point((x + fx, y - 44 + (fy + t * 10) % 40), fill=WHITE)

def dead_tree(d, x, y):
    ink = rgb("2a2036")
    d.line([x, y, x, y - 14], fill=ink, width=2)
    d.line([x, y - 9, x - 5, y - 15], fill=ink)
    d.line([x + 1, y - 7, x + 6, y - 13], fill=ink)
    d.line([x - 3, y - 12, x - 6, y - 12], fill=ink)
    d.line([x + 1, y - 13, x + 3, y - 18], fill=ink)

def haunted(d, x, y, t):
    for dx, dy in ((-29, -5), (-21, -16), (27, -14), (35, -4)):
        dead_tree(d, x + dx, y + dy)
    wall, roof = rgb("4a3a5c"), rgb("2e2340")
    d.rectangle([x - 12, y - 24, x + 13, y - 8], fill=wall, outline=INK)
    d.polygon([(x - 16, y - 24), (x + 1, y - 34), (x + 17, y - 24)], fill=roof, outline=INK)
    d.rectangle([x + 6, y - 38, x + 13, y - 24], fill=wall, outline=INK)
    d.polygon([(x + 4, y - 38), (x + 9.5, y - 46), (x + 15, y - 38)], fill=roof, outline=INK)
    lit = rgb("ffd24a") if t != 2 else rgb("8a6a3a")
    d.rectangle([x - 8, y - 21, x - 5, y - 17], fill=lit)
    d.rectangle([x + 8, y - 35, x + 10, y - 32], fill=lit)
    d.rectangle([x - 1, y - 16, x + 3, y - 8], fill=roof)
    gx, gy = x - 33, y - 33 + [0, -1, -2, -1][t]
    d.ellipse([gx - 4, gy - 5, gx + 4, gy + 3], fill=rgb("eef0ff"))
    d.rectangle([gx - 4, gy, gx + 4, gy + 4], fill=rgb("eef0ff"))
    d.point([(gx - 2, gy - 1), (gx + 1, gy - 1), (gx - 3, gy + 4), (gx, gy + 4), (gx + 3, gy + 4)], fill=INK)

def puffs(d, x, y, shape, fill, shade):
    for dx, dy, r in shape:
        d.ellipse([x + dx - r, y + dy - r + 2, x + dx + r, y + dy + r + 2], fill=shade)
    for dx, dy, r in shape:
        d.ellipse([x + dx - r, y + dy - r, x + dx + r, y + dy + r], fill=fill)

def clouds(d, x, y, t):
    up = [0, 1, 1, 0][t]
    puffs(d, x, y + 14, [(-20, 4, 9), (0, 6, 11), (20, 4, 9)], rgb("2f8bc4"), rgb("2f8bc4"))  # leur ombre
    puffs(d, x, y - 4 - up, [(-31, 2, 9), (-19, -3, 13), (-2, -4, 16), (16, -3, 14), (31, 2, 9), (-10, 5, 11), (10, 5, 11)],
          rgb("ffffff"), rgb("bcd6f2"))
    # Un petit temple dore.
    y -= up
    d.rectangle([x - 13, y - 12, x + 13, y - 10], fill=rgb("e0b84a"), outline=INK)
    for dx in (-11, -4, 3, 10):
        d.rectangle([x + dx, y - 25, x + dx + 2, y - 12], fill=rgb("fff6d8"), outline=INK)
    d.polygon([(x - 16, y - 25), (x, y - 35), (x + 16, y - 25)], fill=rgb("ffd24a"), outline=INK)

def factory(d, x, y, t):
    wall, dark = rgb("4d5364"), rgb("353a48")
    for k, (dx, h) in enumerate(((-17, 34), (-7, 28), (17, 38))):
        d.rectangle([x + dx - 3, y - 8 - h, x + dx + 3, y - 8], fill=rgb("8a4a3c"), outline=INK)
        d.rectangle([x + dx - 2, y - 6 - h, x + dx + 2, y - 4 - h], fill=rgb("e0c040"))
        for j in range(2):
            rise = (j * 4 + t + k) % 8
            d.ellipse([x + dx - 3 + rise, y - 14 - h - rise, x + dx + 1 + rise, y - 10 - h - rise], fill=rgb("6a6e7c"))
    d.rectangle([x - 25, y - 22, x + 25, y - 8], fill=wall, outline=INK)
    for k in range(4):
        d.polygon([(x - 25 + k * 12, y - 22), (x - 25 + k * 12, y - 28), (x - 14 + k * 12, y - 22)], fill=dark, outline=INK)
    for k in range(6):
        d.rectangle([x - 21 + k * 7, y - 17, x - 18 + k * 7, y - 13], fill=rgb("ffb030" if (k + t) % 4 else "8a5a28"))
    d.line([x - 24, y - 10, x + 24, y - 10], fill=rgb("ffd020"))

def moon(d, x, y, t):
    for dx, dy, r in ((-27, -8, 6), (25, -16, 7), (30, -2, 4), (-14, -23, 4)):
        d.ellipse([x + dx - r, y + dy - r // 2, x + dx + r, y + dy + r // 2], fill=rgb("7d829a"))
        d.arc([x + dx - r, y + dy - r // 2, x + dx + r, y + dy + r // 2], 0, 180, fill=rgb("d4d8e6"))
    # Une fusee.
    d.polygon([(x - 9, y - 9), (x - 5, y - 20), (x + 5, y - 20), (x + 9, y - 9)], fill=rgb("dc3c46"), outline=INK)
    d.ellipse([x - 6, y - 42, x + 6, y - 10], fill=rgb("f0f4fa"), outline=INK)
    d.pieslice([x - 6, y - 42, x + 6, y - 18], 200, 340, fill=rgb("dc3c46"))
    d.ellipse([x - 3, y - 30, x + 3, y - 24], fill=rgb("5ac8ff"), outline=INK)
    ux, uy = x + 21 + [0, 1, 2, 1][t], y - 33 + [0, -1, 0, 1][t]
    d.ellipse([ux - 4, uy - 5, ux + 4, uy + 2], fill=rgb("8fffc8"), outline=INK)
    d.ellipse([ux - 9, uy - 2, ux + 9, uy + 3], fill=rgb("a4adbe"), outline=INK)
    d.point([(ux - 5 + (t * 4) % 11, uy + 1)], fill=rgb("ffe65a"))

def candy(d, x, y, t):
    for dx, dy, r, a, b in ((-31, -8, 8, "ff6ea8", "fff0f8"), (26, -10, 9, "5ac8f0", "fff8e8"), (-18, -22, 6, "ffc040", "fff8e8")):
        d.line([x + dx, y + dy - r, x + dx, y + dy + 3], fill=WHITE, width=2)
        cy = y + dy - r - 4
        d.ellipse([x + dx - r, cy - r, x + dx + r, cy + r], fill=rgb(a), outline=INK)
        d.arc([x + dx - r + 3, cy - r + 3, x + dx + r - 3, cy + r - 3], t * 90, t * 90 + 270, fill=rgb(b), width=2)
    # Un gateau.
    for half, top, low, color in ((14, 18, 8, "ffe0a8"), (10, 26, 18, "ff9ac4"), (6, 33, 26, "fff0f8")):
        d.rectangle([x - half, y - top, x + half, y - low], fill=rgb(color), outline=INK)
        for k in range(-half + 2, half - 1, 4):
            d.rectangle([x + k, y - top + 1, x + k + 1, y - top + 3], fill=rgb("ffffff"))
    d.ellipse([x - 3, y - 39, x + 3, y - 33], fill=rgb("dc323c"), outline=INK)

def abyss(d, x, y, t):
    for k, (rx, ry) in enumerate(((36, 25), (28, 19), (19, 13), (10, 7))):
        d.ellipse([x - rx, y - 13 - ry, x + rx, y - 13 + ry], fill=rgb(["2c84c0", "2268a4", "184c86", "103464"][k]))
    for k in range(3):  # le tourbillon
        r = 9 + k * 9
        d.arc([x - r, y - 13 - r * 0.7, x + r, y - 13 + r * 0.7], t * 90 + k * 60, t * 90 + k * 60 + 110, fill=rgb("9fe0f4"))
    for dx, dy, c in ((-31, 4, "ff7a8a"), (30, 2, "ffb060"), (-26, -30, "c88af0")):
        for k in (-3, 0, 3):
            d.line([x + dx, y + dy, x + dx + k, y + dy - 7 + abs(k)], fill=rgb(c), width=2)
    for k, (ox, oy) in enumerate(((-12, -20), (0, -23), (12, -20))):  # une pieuvre
        d.line([x + ox // 2, y - 20, x + ox, y - 14 + [0, 1, 2, 1][(t + k) % 4]], fill=rgb("e05a8a"), width=3)
    d.ellipse([x - 9, y - 34, x + 9, y - 17], fill=rgb("f0709c"), outline=INK)
    d.rectangle([x - 5, y - 27, x - 3, y - 23], fill=INK)
    d.rectangle([x + 3, y - 27, x + 5, y - 23], fill=INK)

def neon(d, x, y, t):
    lights = ["35e0f0", "ff4a9c", "b45aff", "ffe65a"]
    for k, (dx, half, h) in enumerate(((-22, 6, 24), (-9, 7, 37), (6, 6, 29), (20, 7, 34))):
        d.rectangle([x + dx - half, y - 8 - h, x + dx + half, y - 8], fill=rgb("1c1238"), outline=rgb(lights[k]))
        for wy in range(y - 4 - h, y - 11, 5):
            for wx in range(x + dx - half + 3, x + dx + half - 2, 4):
                if (wx * 7 + wy * 3 + t * 5) % 11 > 3:
                    d.rectangle([wx, wy, wx + 1, wy + 1], fill=rgb(lights[(k + wy) % 2]))
    d.line([x - 9, y - 50, x - 9, y - 45], fill=rgb("ffffff" if t % 2 else "ff4a9c"))
    d.line([x - 32, y - 3, x - 14, y - 3], fill=rgb("ff4a9c"))
    d.line([x + 14, y - 3, x + 31, y - 3], fill=rgb("35e0f0"))

def castle(d, x, y, t):
    wall, dark = rgb("3a2430"), rgb("28161f")
    def tower(dx, half, h):
        d.rectangle([x + dx - half, y - 8 - h, x + dx + half, y - 8], fill=wall, outline=INK)
        for k in range(-half, half, 4):
            d.rectangle([x + dx + k, y - 11 - h, x + dx + k + 2, y - 8 - h], fill=wall, outline=INK)
        glow = rgb("ff9a30" if (t + dx) % 4 else "b05a20")
        d.rectangle([x + dx - 1, y - 3 - h, x + dx + 1, y + 1 - h], fill=glow)
    d.rectangle([x - 24, y - 24, x + 24, y - 8], fill=dark, outline=INK)
    tower(0, 9, 34)
    tower(-24, 6, 25)
    tower(24, 6, 25)
    d.pieslice([x - 6, y - 21, x + 6, y + 5], 180, 360, fill=rgb("120a10"), outline=rgb("6a4450"))
    d.line([x, y - 54, x, y - 45], fill=INK)
    wave = [0, 1, 0, -1][t]
    d.polygon([(x + 1, y - 54), (x + 10, y - 53 + wave), (x + 1, y - 49)], fill=rgb("b45aff"))
    d.line([x - 40, y - 2, x - 28, y + 1], fill=rgb("ff7a20"))
    d.line([x + 26, y + 2, x + 38, y - 3], fill=rgb("ff7a20"))

def palm(d, x, y, lean, t):
    sway = [0, 1, 1, 0][t]
    for k in range(20):
        d.rectangle([x + lean * k * k // 400, y - k, x + lean * k * k // 400 + 1, y - k], fill=rgb("b9824e" if k % 4 else "8a5a34"))
    tx, ty = x + lean + sway, y - 20
    for dx, dy in ((-11, 3), (-8, -4), (0, -6), (8, -4), (11, 3)):
        d.line([tx, ty, tx + dx // 2, ty + dy - 1, tx + dx, ty + dy + 2], fill=rgb("2f9a4e"), width=2)
        d.point((tx + dx // 2, ty + dy - 2), fill=rgb("8fdc6a"))

def island(d, x, y, t):
    palm(d, x - 15, y - 6, -5, t)
    palm(d, x + 14, y - 8, 6, t)
    d.rectangle([x - 8, y - 17, x + 6, y - 9], fill=rgb("9a6034"), outline=INK)
    d.pieslice([x - 8, y - 23, x + 6, y - 11], 180, 360, fill=rgb("b8763e"), outline=INK)
    d.rectangle([x - 2, y - 18, x, y - 14], fill=rgb("ffd24a"), outline=INK)
    if t % 2:
        d.point([(x - 10, y - 23), (x + 8, y - 20)], fill=rgb("fff6b0"))
    for k in (-1, 0, 1):
        d.point([(x + 24 + k, y - 4 + k), (x + 24 + k, y - 4 - k)], fill=rgb("dc323c"))

def galleon(d, x, y, t):
    bob = [0, 0, 1, 1][t]
    y += bob
    for dx in (-17, 0, 17):
        d.rectangle([x + dx - 1, y - 46 + abs(dx) // 3, x + dx, y - 16], fill=rgb("8a5a38"))
    for dx, top, half, h in ((-17, 37, 8, 15), (17, 37, 8, 15), (0, 43, 11, 22)):
        swell = [0, 1, 1, 0][t]
        d.polygon([(x + dx - half, y - top), (x + dx + half, y - top), (x + dx + half - 2 + swell, y - top + h // 2),
                   (x + dx + half, y - top + h), (x + dx - half, y - top + h), (x + dx - half - 2 + swell, y - top + h // 2)],
                  fill=rgb("efe3c6"), outline=INK)
    d.ellipse([x - 4, y - 38, x + 4, y - 31], fill=INK)
    d.rectangle([x - 2, y - 32, x + 2, y - 28], fill=INK)
    d.point([(x - 2, y - 35), (x + 2, y - 35)], fill=rgb("efe3c6"))
    d.polygon([(x - 32, y - 23), (x - 24, y - 18), (x + 24, y - 18), (x + 34, y - 25), (x + 27, y - 7), (x - 24, y - 7)],
              fill=rgb("8a4f2c"), outline=INK)
    d.line([x - 27, y - 14, x + 28, y - 14], fill=rgb("c88a4a"))
    for dx in range(-18, 22, 9):
        d.rectangle([x + dx, y - 12, x + dx + 2, y - 10], fill=INK)
    d.polygon([(x + 1, y - 50), (x + 11, y - 49 + [0, 1, 0, -1][t]), (x + 1, y - 45)], fill=INK)
    for k in range(-26, 30, 6):
        d.line([x + k, y - 6 - bob + (k // 6 + t) % 2, x + k + 3, y - 6 - bob + (k // 6 + t) % 2], fill=rgb("d8f4fc"))

SCENES = [meadow, hills, cave, desert, ice, haunted, clouds, factory, moon, candy, abyss, neon, castle, island, galleon]

def scene(t):
    img = base(t)
    d = ImageDraw.Draw(img)
    for x, y, rx, _ in ISLETS:
        tree(d, x - rx // 3, y)
        pine(d, x + rx // 4, y + 1)
    # Du haut vers le bas : ce qui est devant recouvre.
    for number in sorted(range(len(SCENES)), key=lambda n: PLACES[n][1]):
        x, y = PLACES[number]
        SCENES[number](d, x, y, t)
    return img

# --- Les etapes : 18x12, ferme / a faire / fini, puis pareil pour un boss ---
def node(fill, light, dark, boss=False):
    img = Image.new("RGBA", (18, 13))
    d = ImageDraw.Draw(img)
    d.ellipse([0, 2, 17, 12], fill=INK)
    d.ellipse([1, 2, 16, 11], fill=rgb(dark))
    d.ellipse([0, 0, 17, 10], fill=INK)
    d.ellipse([1, 1, 16, 9], fill=rgb("f4ecd8"))
    d.ellipse([3, 2, 14, 8], fill=rgb(fill))
    d.line([6, 3, 10, 3], fill=rgb(light))
    if boss:
        d.rectangle([6, 3, 11, 6], fill=WHITE)
        d.rectangle([7, 7, 10, 7], fill=WHITE)
        d.point([(7, 4), (7, 5), (10, 4), (10, 5)], fill=INK)
    return img

def cloud():
    """Ce qui cache un niveau ferme."""
    img = Image.new("RGBA", (84, 62))
    d = ImageDraw.Draw(img)
    puffs(d, 42, 32, [(-29, 6, 11), (-18, -8, 14), (0, -14, 15), (18, -8, 14), (29, 6, 11), (-14, 12, 14), (14, 12, 14), (0, 4, 18)],
          rgb("f4f8ff"), rgb("b4c8e6"))
    return img

def lock():
    img = Image.new("RGBA", (13, 15))
    d = ImageDraw.Draw(img)
    d.ellipse([2, 0, 10, 10], outline=INK, width=3)
    d.arc([3, 1, 9, 9], 180, 360, fill=rgb("c8d0e0"))
    d.rectangle([0, 6, 12, 14], fill=rgb("ffc832"), outline=INK)
    d.line([1, 7, 11, 7], fill=rgb("fff0a0"))
    d.rectangle([5, 9, 7, 12], fill=INK)
    return img

if __name__ == "__main__":
    sheet = Image.new("RGB", (W, H * FRAMES))
    for t in range(FRAMES):
        sheet.paste(scene(t).convert("RGB"), (0, H * t))
    sheet.save("assets/map.png")
    looks = [("8a8698", "a8a4b4", "4a4658"), ("e64632", "ff9a80", "8a2a20"), ("ffc828", "fff0a0", "a87414")]
    nodes = [node(*look, boss) for boss in (False, True) for look in looks]
    sheet = Image.new("RGBA", (20 * len(nodes), 15))
    for i, image in enumerate(nodes):
        sheet.paste(image, (20 * i + 1, 1))
    sheet.save("assets/map_nodes.png")
    cloud().save("assets/map_cloud.png")
    lock().save("assets/map_lock.png")
    print("Carte dans assets/map.png")
