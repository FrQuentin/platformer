"""Dessine l'accueil, en relief (pip install pillow numpy) : la maison de Kitsu
au bord de la mer. Tout va dans assets/home/ :
- back_*.png et land_*.png, le ciel et la mer, puis la cote : le matin, le soir et
  la nuit (voir `Mood`, src/home/scenery.rs) ;
- isles.png, les 15 mondes au loin : chacun apparait une fois fini ;
- glints.png, stars.png, mill.png, fire.png, smoke.png et front.png, ce qui bouge ;
- card, line, left, right et quit .png, les planches du panneau, puis les memes
  choisies (_on) ; post.png, ses poteaux.
A lancer apres generate_map.py, dont il reprend les outils.

`t` va de 0 a 1 pendant une boucle : tout doit revenir a son depart."""
import math
import os
import random
import numpy as np
from PIL import Image, ImageDraw
import generate_map as world
from generate_map import GROUND, LIFE, Sea, canvas, full, life, pine, tree
from relief import INK, Relief, ball, noise, reach, rgb, road, shade, sheet

W, H, DEPTH = 900, 560, 660
HORIZON = 215
SUN = (640, 146)
FIRE = (466, 430)
OUT = "assets/home"
MOODS = ["day", "dusk", "night"]
BAYER = np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]) / 16

SKIES = {
    "day": ["3f8fe0", "559fe8", "6db0ee", "88c2f3", "a6d4f7", "c6e6fa", "e2f4fc"],
    "dusk": ["4a3a86", "6e4596", "96509c", "c25e92", "e67a7c", "f9a066", "ffcb78"],
    "night": ["0f0e2c", "14143a", "1a1b48", "222658", "2c3368", "384279", "485389"],
}
SEAS = {
    "day": ["a8e0f4", "6cc4ea", "48abdf", "3796d4", "2c84c4"],
    "dusk": ["ffc48a", "d98a8c", "a0688e", "6f528a", "503f7a"],
    "night": ["5a68a0", "3c4a86", "2c3872", "222c60", "1a2250"],
}

def grade(img, mood):
    """La lumiere du moment, sur un dessin fait en plein jour."""
    if mood == "day":
        return img
    a = np.asarray(img.convert("RGBA")).astype(float)
    c = a[..., :3]
    if mood == "dusk":
        c = c * [0.98, 0.76, 0.74] + [20, 2, 22]
    else:
        grey = c.mean(-1, keepdims=True)
        c = (c * 0.65 + grey * 0.35) * [0.46, 0.56, 0.86] + [10, 14, 34]
    a[..., :3] = np.round(c.clip(0, 255))
    return Image.fromarray(a.astype("uint8"))

# --- Le ciel et la mer ---
def ramp(level, colors):
    y, x = np.mgrid[0:level.shape[0], 0:level.shape[1]]
    step = (level + BAYER[y % 4, x % 4]).astype(int).clip(0, len(colors) - 1)
    return np.array([rgb(c) for c in colors], "uint8")[step]

def bank(d, y, sizes, color, seed):
    """De gros nuages poses sur l'horizon."""
    dice = random.Random(seed)
    x = -40
    while x < W + 40:
        r = dice.randrange(*sizes)
        for lift, level in ((0, 1.2), (3, 0), (8, -0.6)):
            d.ellipse([x - r, y - r * 0.8 + lift, x + r, y + r * 1.2 + lift], fill=shade(color, level) + (255,))
        x += round(r * dice.uniform(0.8, 2.6))

def back(mood):
    y, x = np.mgrid[0:H, 0:W].astype(float)
    sky = ramp(y / HORIZON * (len(SKIES[mood]) - 1), SKIES[mood])
    img = Image.fromarray(sky).convert("RGBA")
    d = ImageDraw.Draw(img)
    sx, sy = SUN if mood != "dusk" else (SUN[0], HORIZON - 14)
    halo = {"day": "ffffff", "dusk": "ffe0a0", "night": "8c9ce0"}[mood]
    a = np.asarray(img).astype(float).copy()
    far = np.hypot(x - sx, y - sy)
    for r, part in ((104, 0.1), (78, 0.13), (56, 0.18)):
        a[far < r, :3] += (np.array(rgb(halo)) - a[far < r, :3]) * part
    img = Image.fromarray(a.astype("uint8"))
    d = ImageDraw.Draw(img)
    if mood == "day":
        ball(img, sx, sy, 32, "ffd84a", None)
        d.ellipse([sx - 27, sy - 27, sx + 25, sy + 25], fill=full("ffe678"))
        d.ellipse([sx - 20, sy - 20, sx + 4, sy + 4], fill=full("fff6b4"))
    elif mood == "dusk":
        d.ellipse([sx - 42, sy - 42, sx + 42, sy + 42], fill=full("ffdf8a"))
        d.ellipse([sx - 36, sy - 38, sx + 34, sy + 32], fill=full("fff2b8"))
    else:
        ball(img, sx, sy, 30, "f4ecc8", None)
        for cx, cy, r in ((-10, -8, 6), (9, 8, 8), (-12, 12, 4), (13, -12, 4)):
            d.ellipse([sx + cx - r, sy + cy - r, sx + cx + r, sy + cy + r], fill=full("d8ceac"))
    if mood == "night":
        dice = random.Random(4)
        for _ in range(260):
            d.point((dice.randrange(W), dice.randrange(HORIZON - 8)), fill=full(dice.choice(["6a76b8", "98a4e0", "d4dcff"])))
    tones = {"day": ("d4ecfa", "f4fbff"), "dusk": ("b8648c", "f0907c"), "night": ("26305e", "323e70")}[mood]
    bank(d, HORIZON - 4, (16, 34), tones[0], 3)
    bank(d, HORIZON + 6, (9, 20), tones[1], 8)
    a = np.asarray(img).copy()
    # La mer : claire au loin, sombre pres de nous.
    level = ((y - HORIZON) / 150).clip(0, 1) ** 0.6 * 4 + 0.5 * noise(5, 40, W, H) * ((y - HORIZON) / 90).clip(0, 1)
    sea = ramp(level.clip(0, 4), SEAS[mood])
    under = y >= HORIZON
    a[under, :3] = sea[under]
    # Le reflet du soleil : des lignes de plus en plus larges.
    wide = 14 + (y - HORIZON) * 0.36
    line = np.sin(y * 1.9 + 3 * np.sin(x / 23)) > 0.15 + 0.5 * np.abs(x - sx) / wide
    here = under & (np.abs(x - sx) < wide) & line & (y < HORIZON + 170)
    light = {"day": "d8f4fc", "dusk": "ffe6a4", "night": "98a8dc"}[mood]
    a[here, :3] = (a[here, :3] * 0.45 + np.array(rgb(light)) * 0.55).astype("uint8")
    a[HORIZON:HORIZON + 1, :, :3] = rgb(light)
    return Image.fromarray(a)

def glints(t):
    """Des reflets qui s'etirent, puis s'effacent."""
    img, d = canvas(W, H - HORIZON)
    dice = random.Random(9)
    for _ in range(430):
        y = int(dice.random() ** 1.5 * (H - HORIZON - 4)) + 2
        near = dice.random() < 0.35
        x = SUN[0] + dice.gauss(0, 8 + y * 0.2) if near else dice.randrange(W)
        size = (2 + y / 26) * math.sin(math.tau * (t + dice.random()))
        if size > 0.8:
            d.line([x - size, y, x + size, y], fill=(255, 255, 255, 230 if near else 120))
    return img

def stars(t):
    img, d = canvas(W, HORIZON - 30)
    dice = random.Random(17)
    for _ in range(120):
        x, y, glow = dice.randrange(W), dice.randrange(HORIZON - 34), math.sin(math.tau * (t + dice.random()))
        big = dice.random() < 0.2
        if glow > 0.1:
            d.point((x, y), fill=full("ffffff"))
        if glow > 0.7 and big:
            d.point([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)], fill=full("a8b4f0"))
    return img

# --- Les mondes au loin ---
def isle(number, zoom):
    """L'ile de la carte, rapetissee et noyee dans la brume."""
    world.W, world.DEPTH = 220, 330
    m = Sea.__new__(Sea)
    Relief.__init__(m, 220, 300, 330)
    m.wobble = noise(1 + number, 26, 220, 330) * 0.2 + noise(2, 9, 220, 330) * 0.09
    m.speck, m.rough = noise(3, 5, 220, 330), noise(9, 7, 220, 330)
    soil, spots, cliff, _, (rx, ry) = GROUND[number]
    x, y, z = 110, 260, world.STOPS[number][2]
    m.island(x, y - ry * 0.5 + 6, rx, ry, z, soil, spots, cliff)
    if number not in (10, 14):
        world.SCENES[number](m, x, y)
    m.cast()
    m.seen_all = m.render()
    a = np.asarray(m.seen_all).copy()
    rows, cols = np.mgrid[0:300, 0:220]
    hidden = (~m.land[m.seen.clip(0), cols]) & ~m.covered
    a[hidden] = 0
    img = Image.fromarray(a)
    if number in (10, 14):  # la pieuvre et le galion
        img.alpha_composite(life(number, 0.3), (x - LIFE[0] // 2, y - z - LIFE[1] + 12))
    box = img.getbbox()
    img = img.crop((x - 84, 60, x + 84, 300))
    # Une moyenne, sans melanger le vide.
    size = (round(168 * zoom), round(240 * zoom))
    b = np.asarray(img).astype(float)
    alpha = b[..., 3:] / 255
    small = [np.asarray(Image.fromarray((b[..., k] * alpha[..., 0]).astype("float32")).resize(size, Image.BOX)) for k in range(3)]
    cover = np.asarray(Image.fromarray(alpha[..., 0].astype("float32")).resize(size, Image.BOX))
    out = np.zeros((size[1], size[0], 4), "uint8")
    color = np.stack(small, -1) / np.maximum(cover, 0.01)[..., None]
    haze = 0.12 + (0.4 - zoom) * 1.8
    color = (color - 128) * 1.12 + 128
    color = color * (1 - haze) + np.array(rgb("b4dcf2")) * haze
    out[..., :3] = (np.round(color / 9) * 9).clip(0, 255)
    out[..., 3] = np.where(cover > 0.45, 255, 0)
    # L'ecume a ses pieds.
    for c in range(size[0]):
        rows = np.nonzero(out[:, c, 3])[0]
        if len(rows) and rows[-1] + 1 < size[1] and rows[-1] > size[1] * 0.6:
            out[rows[-1], c] = (226, 246, 252, 255)
    return Image.fromarray(out)

CELL = (76, 108)

def isles():
    cells = []
    for number in range(15):
        img = isle(number, (0.4, 0.33, 0.27)[number // 5])
        low = img.getbbox()[3]
        cell = Image.new("RGBA", CELL)
        art = img.crop((0, 0, img.width, low))
        # Les pieds en bas de la case.
        cell.paste(art, ((CELL[0] - art.width) // 2, CELL[1] - low))
        cells.append(cell)
    return cells

# --- La cote ---
def tuft(color, seed):
    dice = random.Random(seed)
    img, d = canvas(15, 11)
    for _ in range(8):
        x = dice.randrange(3, 12)
        d.line([x, 10, x + dice.randrange(-3, 4), dice.randrange(1, 6)], fill=shade(color, dice.choice([-1, 0, 1])) + (255,))
    return img

def flower(color):
    img, d = canvas(7, 9)
    d.line([3, 4, 3, 8], fill=full("3f8f4a"))
    d.rectangle([1, 1, 5, 3], fill=full(color))
    d.rectangle([2, 0, 4, 4], fill=full(color))
    d.point((3, 2), fill=full("ffe65a" if color != "ffe65a" else "e08a30"))
    return img

def fence():
    img, d = canvas(27, 15)
    for y in (4, 9):
        d.rectangle([0, y, 26, y + 1], fill=full("c89058"))
        d.line([0, y + 2, 26, y + 2], fill=full("7a4f2c"))
    for x in (2, 12, 22):
        d.rectangle([x, 0, x + 3, 14], fill=full("dca870"), outline=INK)
    return img

def lantern(lit):
    img, d = canvas(13, 40)
    d.rectangle([5, 10, 7, 39], fill=full("7a4f2c"), outline=INK)
    d.rectangle([2, 1, 10, 12], fill=full("ffe88a" if lit else "9fc8d8"), outline=INK)
    d.rectangle([1, 0, 11, 2], fill=full("5a3828"), outline=INK)
    return img

def coast(mood):
    lit = mood != "day"
    m = Sea.__new__(Sea)
    Relief.__init__(m, W, H, DEPTH)
    m.wobble = noise(31, 40, W, DEPTH) * 0.15 + noise(32, 13, W, DEPTH) * 0.06
    m.speck, m.rough = noise(33, 6, W, DEPTH), noise(34, 9, W, DEPTH)
    grass, spots, cliff = "7ccb50", "68b647", "9a6a40"
    def plateau(x, y, rx, ry, z):
        far = np.hypot((m.X - x) / rx, (m.Y - y) / ry) + m.wobble
        here = (far < 1) & (m.z < z)
        paint = np.where((m.speck > 0.42)[..., None], np.array(rgb(spots), float), np.array(rgb(grass), float))
        low = np.where(far < 0.95, z, np.maximum(m.z, z - 9))
        m.put(here & (low > m.z), low, paint, cliff)
    plateau(330, 600, 420, 142, 24)     # la pelouse, au premier plan
    plateau(700, 530, 350, 128, 34)
    plateau(625, 468, 104, 38, 44)      # la terrasse de la maison
    plateau(790, 446, 122, 46, 80)      # la butte du moulin
    # Le sentier : du feu a la porte.
    stops = [(150, 520, 24), (330, 530, 25), (FIRE[0], FIRE[1] + 40, 34), (621, 484, 44)]
    bends = [(240, 545, 24), (410, 515, 30), (560, 520, 35)]
    m.built[:] = False
    road(m, stops, bends, ["ecd49c"] * 4, wide=8)
    x, y = FIRE[0], FIRE[1] + 34
    far = np.hypot((m.X - x) / 46, (m.Y - y) / 20) + m.wobble * 0.4
    m.put((far < 1) & m.land, 34, "e4c88c", cliff)
    # La maison.
    hx, hy = 620, 466
    wide, tall = 108, 48
    face, d = canvas(wide, tall)
    for v in range(tall):
        for u in range(wide):
            d.point((u, v), fill=shade("f6e6c0", -0.7 if v % 8 == 7 else 0.4 if v % 8 == 0 else 0) + (255,))
    for u in (0, 1, wide - 2, wide - 1, 2, wide - 3):
        d.line([u, 0, u, tall], fill=full("a8683a"))
    d.line([0, tall - 2, wide, tall - 2], fill=full("8d86a4"), width=5)
    for u in (16, 74):
        glow = "ffd860" if lit else "8fe0ff"
        d.rectangle([u - 3, 12, u + 20, 31], fill=full("a8683a"), outline=INK)
        d.rectangle([u, 14, u + 17, 28], fill=full(glow))
        if not lit:
            d.polygon([(u, 14), (u + 8, 14), (u, 24)], fill=shade(glow, 2) + (255,))
        d.line([u + 8, 14, u + 8, 28], fill=full("8a5030"), width=2)
        d.line([u, 21, u + 17, 21], fill=full("8a5030"), width=1)
        d.rectangle([u - 3, 31, u + 20, 35], fill=full("c07c44"), outline=INK)
        for k in range(5):
            d.rectangle([u - 1 + k * 4, 28, u + 1 + k * 4, 31], fill=full(["ff6a7a", "ffe65a", "ffffff", "ff9ad0", "ff6a7a"][k]))
    d.pieslice([44, 8, 65, 32], 180, 360, fill=full("a8683a"), outline=INK)
    d.rectangle([44, 19, 65, tall], fill=full("a8683a"), outline=INK)
    d.pieslice([47, 11, 62, 30], 180, 360, fill=full("4f8fa8"))
    d.rectangle([47, 20, 62, tall], fill=full("4f8fa8"))
    d.line([54, 12, 54, tall], fill=full("2f6a84"))
    d.rectangle([58, 30, 60, 32], fill=full("ffd24a"))
    m.box(hx, hy, wide, 42, tall, "f6e6c0", "f6e6c0", face)
    m.roof(hx, hy, wide, 42, 40, "e0603e")
    m.box(hx + 34, hy - 19, 12, 7, 20, "6e4438", "b0705a")
    # Le moulin, dont les ailes tournent dans mill.png.
    mx, my = 726, 440
    for k in range(9):
        r = 19 - k * 0.8
        ring, d = canvas(round(r * 2 + 2), 8)
        for u in range(ring.width):
            for v in range(8):
                stone = (u + (k % 2) * 4) % 9 == 0 or v == 7
                d.point((u, v), fill=shade("d8c8a8" if stone else "f4ead0", round(((r - u) / r * 1.5 - 0.3) * 2) / 2) + (255,))
        z0 = m.height(mx, my)
        m.drum(mx, my, r, 8, "f4ead0", "f4ead0", ring, 0.55, z0)
    m.cone(mx, my, 15, 20, "d0583c", m.height(mx, my), 0.55)
    # Tout ce qui pousse.
    big = tree(26, "46a854")
    m.board(big, 536, 458, shadow=16)
    m.board(tree(13, "58b45a"), 690, 484, shadow=8)
    m.board(tree(17, "3fa052"), 850, 470, shadow=9)
    m.board(pine(46), 812, 446, shadow=8)
    m.board(pine(36), 778, 438, shadow=7)
    m.board(tree(15, "3fa052"), 60, 520, shadow=9)
    m.board(pine(44), 28, 516, shadow=8)
    m.board(pine(36), 92, 512, shadow=8)
    for k in range(5):
        m.board(fence(), 676 + 26 * k, 508 + 2 * k, shadow=2)
    m.board(lantern(lit), 574, 506, shadow=3)
    dice = random.Random(6)
    for k in range(120):
        x, y = dice.randrange(100, 890), dice.randrange(440, 560)
        if m.land[y, x] and not m.built[y, x] and tuple(m.top[y, x]) in (rgb(grass), rgb(spots)):
            art = tuft("5aa844", k) if k % 3 else flower(dice.choice(["ff6a7a", "ffffff", "ffe65a", "ff9ad0", "9ab0ff"]))
            m.board(art, x, y, shadow=0)
    m.cast(reach=90)
    # La mer reste dans l'autre image, sauf l'eau claire du bord.
    img = np.asarray(m.render()).copy()
    # La facade est a l'ombre du toit : on l'eclaircit.
    wall = img[hy - 44 - tall - 1:hy - 44 + 1, hx - wide // 2:hx + wide // 2, :3]
    wall[:] = (wall * [1.3, 1.29, 1.22]).clip(0, 255)
    cols = np.mgrid[0:H, 0:W][1]
    water = ~m.land[m.seen.clip(0), cols] & ~m.covered
    far = reach(m.land, 14)[m.seen.clip(0), cols]
    img[water] = 0
    img = np.asarray(grade(Image.fromarray(img), mood)).copy()
    light = {"day": ("e8faff", "8cd8f0"), "dusk": ("ffe4c0", "d08a9a"), "night": ("8e9cd4", "42508e")}[mood]
    img[water & (far < 6)] = rgb(light[1]) + (150,)
    img[water & (far < 2.2)] = rgb(light[0]) + (255,)
    if lit:
        img = lamplight(img, m, mood, (hx, hy))
    return Image.fromarray(img)

def lamplight(img, m, mood, house):
    """Le feu, les fenetres et la lanterne eclairent ce qui les entoure."""
    y, x = np.mgrid[0:H, 0:W].astype(float)
    solid = img[..., 3] == 255
    fire = "6cb4ff" if mood == "night" else "ffb860"
    lamps = [(FIRE[0], FIRE[1] - 6, 118, fire, 0.5), (574, 436, 46, "ffd070", 0.4),
             (house[0], house[1] - 66, 74, "ffd070", 0.3)]
    c = img[..., :3].astype(float)
    for lx, ly, r, color, force in lamps:
        far = np.hypot(x - lx, (y - ly) * 1.6) / r
        # Par anneaux, comme le reste du dessin.
        part = np.floor((1 - far).clip(0, 1) * 5 + BAYER[y.astype(int) % 4, x.astype(int) % 4] * 0.7) / 5 * force
        part = np.where(solid, part, 0)[..., None]
        c = c + (np.array(rgb(color)) * (0.35 + c / 255) - c * 0.35) * part
    # Les vitres brillent.
    r, g, b = np.moveaxis(np.asarray(m.render())[..., :3].astype(float), -1, 0)
    panes = (np.abs(x - house[0]) < 50) & (y > 370) & (y < 420) | (np.abs(x - 574) < 7) & (y > 425) & (y < 450)
    c[panes & (g < r) & (g > 0.75 * r) & (r - b > 0.4 * r)] = rgb("ffe07c")
    img[..., :3] = c.clip(0, 255).astype("uint8")
    return img

# --- Ce qui bouge ---
def mill(t):
    """Les ailes du moulin : un quart de tour par boucle."""
    img, d = canvas(92, 92)
    for k in range(4):
        a = math.tau * (k + t) / 4 + 0.3
        ux, uy, vx, vy = math.cos(a), math.sin(a), -math.sin(a), math.cos(a)
        at = lambda along, side: (46 + ux * along + vx * side, 46 + uy * along + vy * side)
        d.polygon([at(9, 0), at(43, 0), at(43, 11), at(9, 9)], fill=full("fff4dc"), outline=INK)
        for along in (17, 26, 35):
            d.line([at(along, 0), at(along, 10)], fill=full("c8a878"))
        d.line([at(0, 0), at(44, 0)], fill=INK, width=4)
        d.line([at(0, 0), at(43, 0)], fill=full("a8683a"), width=2)
    ball(img, 46, 46, 4.5, "ffcc40")
    return img

def fire(t, blue):
    img, d = canvas(44, 60)
    if blue:  # la Flamme est rentree, sur son autel
        for half, y, h in ((18, 50, 8), (13, 45, 6), (16, 41, 5)):
            d.rectangle([22 - half, y, 22 + half, y + h], fill=full("8a84a8"), outline=INK)
            d.line([22 - half + 1, y + 1, 22 + half - 1, y + 1], fill=full("c4bedc"))
        base, tones, tall = 41, ("1e3cb4", "3c8cf4", "8cdcff", "ffffff"), 36
    else:
        for side in (-1, 1):
            d.line([22 - 13 * side, 57, 22 + 11 * side, 50], fill=INK, width=7)
            d.line([22 - 12 * side, 57, 22 + 10 * side, 51], fill=full("8a5a38"), width=4)
        for x in range(4, 42, 6):
            ball(img, x, 56 + 2 * math.sin(x), 3.4, "8d86a4")
        base, tones, tall = 53, ("d8402c", "ff8a28", "ffd050", "fff6c0"), 34
    for k, color in enumerate(tones):
        size, wide = tall * (1 - 0.24 * k), 11 * (1 - 0.24 * k)
        for v in range(round(size)):
            part = v / size
            half = wide * math.sin(math.pi * (0.22 + 0.78 * part)) ** 0.8 * (1 - 0.25 * part)
            lean = 5 * part ** 1.6 * math.sin(math.tau * (t - part * 0.7))
            if half > 0.4:
                d.line([22 + lean - half, base - v, 22 + lean + half, base - v], fill=full(color))
    for k in range(5):  # des etincelles
        life_ = (t + k / 5) % 1
        x = 22 + (k - 2) * 5 + 3 * math.sin(math.tau * (life_ + k / 3))
        d.point((x, base - 14 - 30 * life_), fill=full(tones[2]))
    return img

def smoke(t):
    img, _ = canvas(44, 60)
    world.smoke(img, 12, 54, t, "f4f6fc", 5, 46, 20, 6)
    return img

def front():
    """De hautes herbes, tout pres de l'oeil."""
    img, d = canvas(980, 54)
    dice = random.Random(12)
    for _ in range(900):
        x = dice.randrange(980)
        edge = abs(x - 490) / 490
        tall = dice.uniform(6, 14) + 30 * max(0, edge - 0.45) * dice.uniform(0.5, 1.4)
        lean = dice.uniform(-6, 6)
        d.line([(x, 54), (x + lean * 0.3, 54 - tall * 0.6), (x + lean, 54 - tall)], fill=full(dice.choice(["2f7a44", "3a8c48", "27683c", "4a9c50"])), width=2)
    for _ in range(26):
        x = dice.randrange(980)
        y = 54 - dice.uniform(12, 20) - 14 * max(0, abs(x - 490) / 490 - 0.45)
        color = dice.choice(["ff6a7a", "ffffff", "ffe65a", "ff9ad0"])
        d.line([x, y, x, 54], fill=full("27683c"), width=2)
        ball(img, x, y, 3.6, color)
        d.point((x, y), fill=full("ffb030"))
    return img

# --- Le panneau ---
def plank(w, h, point=0, chosen=False, seed=1):
    """Une planche ; `point` : une fleche a droite (1) ou a gauche (-1)."""
    dice = random.Random(seed)
    img, d = canvas(w, h)
    tip = 9 if point else 0
    shape = [(0, 1), (1, 0), (w - 2, 0), (w - 1, 1), (w - 1, h - 2), (w - 2, h - 1), (1, h - 1), (0, h - 2)]
    if point > 0:
        shape = [(1, 0), (w - tip - 1, 0), (w - 1, h // 2), (w - tip - 1, h - 1), (1, h - 1), (0, h - 2), (0, 1)]
    if point < 0:
        shape = [(w - 1 - x, y) for x, y in [(1, 0), (w - tip - 1, 0), (w - 1, h // 2), (w - tip - 1, h - 1), (1, h - 1), (0, h - 2), (0, 1)]]
    wood = "ffcf48" if chosen else "d8a468"
    d.polygon(shape, fill=full(wood))
    inside = np.asarray(img)[..., 3] > 0
    a = np.asarray(img).copy()
    ys, xs = np.mgrid[0:h, 0:w]
    # Les veines du bois : de longues lignes un peu courbes.
    vein = np.sin(ys * 1.5 + 2.2 * np.sin(xs / 31 + seed) + np.sin(xs / 11) * 0.5)
    a[inside & (vein > 0.86)] = shade(wood, -0.7) + (255,)
    a[inside & (vein < -0.93)] = shade(wood, 0.7) + (255,)
    img = Image.fromarray(a)
    d = ImageDraw.Draw(img)
    edge = np.pad(inside, 1)
    a = np.asarray(img).copy()
    up = inside & ~edge[:-2, 1:-1]
    down = inside & ~edge[2:, 1:-1]
    side = inside & (~edge[1:-1, :-2] | ~edge[1:-1, 2:])
    rim = up | down | side
    inner = np.pad(inside & ~rim, 1)
    a[inside & ~rim & ~inner[:-2, 1:-1]] = shade(wood, 2) + (255,)
    a[inside & ~rim & ~inner[2:, 1:-1]] = shade(wood, -2) + (255,)
    a[rim] = (rgb("0f8c96") if chosen else INK) + (255,)
    img = Image.fromarray(a)
    d = ImageDraw.Draw(img)
    # Des clous.
    for x in ((5, w - 6) if not point else (w // 2 - 1 + point * -(w // 2 - 5),)):
        for y in (5, h - 6):
            d.rectangle([x - 1, y - 1, x, y], fill=full("5a3a2c"))
            d.point((x - 1, y - 1), fill=full("f4ead0"))
    return img

def card(chosen):
    """La grande : le cadre ou se pose l'image du niveau."""
    img = plank(228, 56, 0, chosen, 5)
    d = ImageDraw.Draw(img)
    d.rectangle([8, 6, 87, 49], fill=INK)
    d.rectangle([9, 7, 86, 48], fill=full("fff6dc"))
    d.rectangle([9, 48, 86, 48], fill=full("c8b083"))
    return img

def post():
    img, d = canvas(14, 340)
    d.rectangle([0, 3, 13, 339], fill=full("9a6236"), outline=INK)
    for x, level in ((1, 1.5), (2, 1), (3, 0.5), (10, -0.6), (11, -1.2), (12, -1.8)):
        d.line([x, 4, x, 339], fill=shade("9a6236", level) + (255,))
    for y in range(14, 336, 23):
        d.line([5, y, 5, y + 9], fill=shade("9a6236", -1) + (255,))
        d.line([8, y + 11, 8, y + 17], fill=shade("9a6236", -1) + (255,))
    d.polygon([(0, 4), (3, 0), (10, 0), (13, 4)], fill=full("c08a50"), outline=INK)
    return img

if __name__ == "__main__":
    os.makedirs(OUT, exist_ok=True)
    save = lambda img, name: img.save(f"{OUT}/{name}.png", optimize=True)
    for mood in MOODS:
        save(back(mood).convert("RGB"), f"back_{mood}")
        save(coast(mood), f"land_{mood}")
    save(sheet(isles(), 15), "isles")
    save(sheet([glints(i / 8) for i in range(8)], 2), "glints")
    save(sheet([stars(i / 6) for i in range(6)], 2), "stars")
    save(sheet([mill(i / 12) for i in range(12)], 12), "mill")
    save(sheet([fire(i / 8, blue) for blue in (False, True) for i in range(8)], 8), "fire")
    save(sheet([smoke(i / 16) for i in range(16)], 16), "smoke")
    save(front(), "front")
    for chosen, tail in ((False, ""), (True, "_on")):
        save(card(chosen), "card" + tail)
        save(plank(228, 24, 0, chosen, 2), "line" + tail)
        save(plank(112, 30, -1, chosen, 3), "left" + tail)
        save(plank(112, 30, 1, chosen, 4), "right" + tail)
        save(plank(120, 23, 0, chosen, 6), "quit" + tail)
    save(post(), "post")
    print("Accueil dans", OUT)
