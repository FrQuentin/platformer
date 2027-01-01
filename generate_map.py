"""Dessine la carte des 15 mondes, en relief (pip install pillow numpy) :
- assets/map/land.png, les iles et la mer, vues de trois quarts (voir relief.py) ;
- assets/map/sea.png, l'ecume et les reflets : une boucle de 12 images ;
- assets/map/life.png, ce qui bouge dans chaque monde : une ligne de 24 images ;
- assets/map/nodes.png, les etapes ; cloud.png et lock.png, ce qui cache les
  niveaux fermes ; puff.png et birds.png, qui passent au-dessus de tout.
La place des etapes est ecrite dans assets/map/trails.json, que src/select.rs lit.

Dans ce qui bouge, `t` va de 0 a 1 pendant la boucle : tout mouvement doit
revenir a son depart quand t vaut 1."""
import json
import math
import os
import random
import numpy as np
from PIL import Image, ImageDraw
from relief import INK, Relief, ball, bridge_sides, noise, reach, rgb, road, shade, sheet, tint

W, H, DEPTH = 1024, 620, 684
LIFE, LIFE_FRAMES, SEA_FRAMES = (150, 188), 24, 12
FILE = "assets/map/trails.json"

# Chaque etape : sa place a l'ecran, et la hauteur du sol.
STOPS = [
    (128, 474, 18), (308, 458, 26), (490, 482, 20), (672, 462, 18), (858, 470, 30),
    (902, 322, 26), (716, 306, 38), (540, 330, 22), (362, 312, 24), (178, 328, 20),
    (120, 190, 10), (290, 180, 24), (468, 194, 26), (640, 182, 12), (792, 196, 12),
    (934, 188, 18),
]
BENDS = [
    (218, 484), (398, 494), (582, 494), (762, 488),
    (926, 420), (808, 334), (628, 336), (452, 338), (272, 342),
    (120, 262), (204, 204), (380, 208), (554, 206), (716, 206), (866, 208),
]
# Le sol, ses taches, la falaise, le chemin, et les rayons de l'ile.
GROUND = [
    ("74c94c", "5fb344", "9a6a40", "e8cf94", (78, 54)),
    ("8bd358", "74bf4a", "9a6a40", "e8cf94", (80, 54)),
    ("75688c", "62567a", "4a3f5e", "b09cc0", (78, 56)),
    ("f0cf88", "e2ba6c", "bd8646", "fff0c4", (80, 54)),
    ("f2f8ff", "dbeafa", "7fa4cc", "b8d0ea", (80, 58)),
    ("667a50", "546644", "4a3a52", "a89878", (76, 54)),
    ("ffffff", "eaf3ff", "b4cdf0", "ffe9a8", (72, 48)),
    ("8d95a6", "7b8294", "4e5466", "c8c0a8", (78, 52)),
    ("b9bdd0", "a4a8be", "6a6f88", "e6e8f4", (76, 52)),
    ("ffc4de", "ffaed2", "d0709e", "fff4d8", (80, 54)),
    ("e8b48c", "d89a78", "8c5a70", "fff0d0", (34, 20)),
    ("463284", "3a2872", "241650", "8f6ae0", (74, 52)),
    ("694050", "583442", "381e2c", "c08a78", (80, 56)),
    ("f8e2a4", "ecd088", "c89a58", "fff6d4", (72, 42)),
    ("f8e2a4", "ecd088", "c89a58", "fff6d4", (22, 14)),
    ("8f88b0", "7d769e", "524a74", "d8d0f0", (34, 24)),
]
ISLETS = [(30, 392, 26, 15), (985, 552, 34, 18), (588, 566, 34, 16), (30, 566, 34, 18), (1000, 414, 22, 14),
          (270, 410, 13, 8), (438, 256, 13, 8), (820, 266, 14, 8), (60, 86, 26, 14), (560, 86, 24, 13), (990, 90, 26, 14)]

# De la place en haut, sous le panneau.
SKYLINE = 44
STOPS = [(x, y + SKYLINE, z) for x, y, z in STOPS]
BENDS = [(x, y + SKYLINE) for x, y in BENDS]
ISLETS = [(x, y + SKYLINE, rx, ry) for x, y, rx, ry in ISLETS]

def full(color):
    return rgb(color) + (255,)

def canvas(w, h):
    img = Image.new("RGBA", (w, h))
    return img, ImageDraw.Draw(img)

# --- Ce qui tient debout ---
def tree(size=9, leaf="3fa052", trunk="7a4f2c"):
    img, d = canvas(size * 2 + 8, size * 2 + 10)
    x, low = img.width // 2, img.height - 1
    d.rectangle([x - 2, low - 8, x + 1, low], fill=full(trunk), outline=INK)
    ball(img, x, low - 6 - size, size, leaf)
    ball(img, x - size * 0.5, low - 4 - size * 0.8, size * 0.6, leaf, None)
    return img

def pine(tall=26, leaf="2f7f55", snow=False):
    img, d = canvas(tall * 3 // 4 | 1, tall + 4)
    x, low = img.width // 2, img.height - 1
    d.rectangle([x - 1, low - 4, x + 1, low], fill=full("6e4630"))
    for k in range(3):
        half, y = (tall * 0.36) * (1 - k * 0.24), low - 3 - k * tall * 0.24
        d.polygon([(x - half, y), (x, y - tall * 0.44), (x + half, y)], fill=full(leaf), outline=INK)
        d.polygon([(x + 1, y - 1), (x + 1, y - tall * 0.36), (x + half - 2, y - 1)], fill=shade(leaf, -1.5) + (255,))
        light = full("ffffff") if snow else shade(leaf, 1.5) + (255,)
        d.line([(x - half + 3, y - 2), (x - 1, y - tall * 0.36)], fill=light, width=2 if snow else 1)
    return img

def bare_tree(tall=26):
    img, d = canvas(26, tall + 2)
    x, low, ink = 12, tall + 1, full("33263f")
    d.line([x, low, x, low - tall * 0.6], fill=ink, width=3)
    for dx, a, b in ((-9, 0.42, 0.75), (9, 0.35, 0.68), (-5, 0.6, 1), (6, 0.55, 0.95)):
        d.line([x, low - tall * a, x + dx, low - tall * b], fill=ink, width=2)
        d.line([x + dx * 0.6, low - tall * (a + b) / 2, x + dx * 1.1, low - tall * (a + b) / 2 - 1], fill=ink)
    d.line([x - 1, low - 1, x - 1, low - tall * 0.5], fill=full("5d4a6c"))
    return img

def palm(lean=6, tall=30):
    img, d = canvas(48, tall + 14)
    x, low = 24, img.height - 1
    for k in range(tall):
        at = x + lean * (k / tall) ** 2 - lean / 2
        d.line([at - 1, low - k, at + 2, low - k], fill=full("c48c54" if k % 5 else "8a5a34"))
        d.point((at + 2, low - k), fill=full("8a5a34"))
    tx, ty = x + lean / 2, low - tall
    for dx, dy, color in ((-17, 6, "2f9a4e"), (17, 6, "237a44"), (-14, -5, "4fbf5c"), (14, -5, "2f9a4e"), (-6, -9, "4fbf5c"), (5, 9, "2f9a4e")):
        for w in (3, 1):
            d.line([(tx, ty), (tx + dx * 0.55, ty + dy * 0.5 - 4), (tx + dx, ty + dy)], fill=full(color) if w == 3 else shade(color, 1.5) + (255,), width=w)
    for dx in (-2, 2):
        ball(img, tx + dx, ty + 2, 2.4, "9a6034")
    return img

def cactus(tall=18):
    img, d = canvas(17, tall + 2)
    low = tall + 1
    for a, b, c, e in ((6, low - tall, 10, low), (1, low - 13, 4, low - 7), (12, low - 15, 15, low - 8)):
        d.rounded_rectangle([a, b, c, e], 2, fill=full("47a058"), outline=INK)
        d.line([a + 1, b + 2, a + 1, e - 1], fill=full("8fd07c"))
    d.rectangle([4, low - 9, 6, low - 8], fill=full("47a058"))
    d.rectangle([10, low - 10, 12, low - 9], fill=full("47a058"))
    return img

def lollipop(r, a, b):
    img, d = canvas(r * 2 + 3, r * 2 + 16)
    x = img.width // 2
    d.rectangle([x - 1, r, x + 1, img.height - 1], fill=full("ffffff"), outline=None)
    d.line([x + 1, r, x + 1, img.height - 1], fill=full("d8c4dc"))
    ball(img, x, r + 1, r, a)
    for k in range(34):  # une spirale
        angle, far = k * 0.42, k / 34 * (r - 2.5)
        d.point((x + far * math.cos(angle), r + 1 + far * math.sin(angle)), fill=full(b))
        d.point((x + far * math.cos(angle) + 1, r + 1 + far * math.sin(angle)), fill=full(b))
    return img

def cane():
    img, d = canvas(13, 24)
    path = [(2 + 0, 8), (2, 5), (4, 2), (7, 2), (9, 5)] + [(9, y) for y in range(6, 24)]
    for w, color in ((5, "231928"), (3, "ffffff")):
        d.line(path, fill=full(color), width=w)
    for y in range(4, 24, 5):
        d.line([8, y + 1, 10, y], fill=full("ff4a6a"), width=2)
    return img

def rocket():
    img, d = canvas(33, 58)
    for side in (-1, 1):
        d.polygon([(16 + side * 6, 34), (16 + side * 15, 52), (16 + side * 14, 56), (16 + side * 6, 48)], fill=full("dc3c46" if side < 0 else "a82a3a"), outline=INK)
    for y in range(4, 50):
        half = 8 * math.sin(math.pi * min(0.5, (y - 2) / 44)) if y < 24 else 8 - (y - 24) * 0.08
        for x in range(-round(half), round(half) + 1):
            part = x / max(half, 1)
            color = ("e84a50" if y < 17 else "f4f6fc")
            d.point((16 + x, y), fill=shade(color, 0.8 if part < -0.35 else 0 if part < 0.3 else -1.2) + (255,))
        d.point([(16 - round(half) - 1, y), (16 + round(half) + 1, y)], fill=INK)
    ball(img, 16, 25, 4.4, "5ac8ff")
    d.line([9, 38, 23, 38], fill=full("dc3c46"), width=2)
    d.rectangle([12, 49, 20, 53], fill=full("5a5f74"), outline=INK)
    return img

def grave(cross=False):
    img, d = canvas(9, 12)
    if cross:
        d.rectangle([3, 0, 5, 11], fill=full("9a92ac"), outline=INK)
        d.rectangle([0, 3, 8, 5], fill=full("9a92ac"), outline=INK)
    else:
        d.rounded_rectangle([0, 0, 8, 14], 4, fill=full("8d86a4"), outline=INK)
        d.line([2, 5, 6, 5], fill=full("5a5470"))
    return img

def cherry():
    img, d = canvas(13, 16)
    d.arc([5, -4, 15, 10], 180, 270, fill=INK, width=2)
    ball(img, 6, 10, 5.4, "e0304a")
    return img

def chest():
    img, d = canvas(23, 19)
    d.rectangle([1, 8, 21, 18], fill=full("a8683a"), outline=INK)
    d.pieslice([1, 1, 21, 17], 180, 360, fill=full("c07c44"), outline=INK)
    d.rectangle([2, 9, 20, 10], fill=full("ffd24a"))
    for x in (4, 17):
        d.line([x, 3, x, 17], fill=full("e0a030"), width=2)
    d.rectangle([9, 8, 13, 13], fill=full("ffe88a"), outline=INK)
    return img

def lighthouse():
    img, d = canvas(19, 46)
    for y in range(14, 46):
        half = 4 + (y - 14) * 0.1
        color = "f4f0e4" if (y // 6) % 2 else "e04a40"
        d.line([9 - half, y, 9 + half, y], fill=full(color))
        d.line([9 + half * 0.3, y, 9 + half, y], fill=shade(color, -1.3) + (255,))
        d.point([(9 - half - 1, y), (9 + half + 1, y)], fill=INK)
    d.rectangle([4, 6, 14, 13], fill=full("ffe680"), outline=INK)
    d.polygon([(2, 6), (9, 0), (16, 6)], fill=full("e04a40"), outline=INK)
    return img

def coral(color):
    img, d = canvas(15, 15)
    for path in ([(7, 14), (7, 3)], [(7, 10), (2, 6), (2, 2)], [(7, 8), (12, 5), (12, 1)]):
        d.line(path, fill=INK, width=4)
    for path in ([(7, 14), (7, 4)], [(7, 10), (2, 6), (2, 3)], [(7, 8), (12, 5), (12, 2)]):
        d.line(path, fill=full(color), width=2)
    return img

def crystal(color, tall=16):
    img, d = canvas(13, tall + 1)
    d.polygon([(6, 0), (11, 5), (9, tall), (3, tall), (1, 5)], fill=full(color), outline=INK)
    d.polygon([(6, 1), (6, tall - 1), (4, tall - 1), (2, 5)], fill=shade(color, 2) + (255,))
    return img

def windows(w, h, wall, lights, step=(6, 7), size=(3, 4), seed=1, off=0.25, edge=None, door=None):
    """Une facade percee de fenetres."""
    dice = random.Random(seed)
    img, d = canvas(w, h)
    d.rectangle([0, 0, w, h], fill=full(wall))
    d.rectangle([w * 3 // 4, 0, w, h], fill=shade(wall, -0.6) + (255,))
    for y in range(4, h - 4, step[1]):
        for x in range((w - 2) % step[0] // 2 + 2, w - size[0], step[0]):
            lit = dice.random() > off
            d.rectangle([x, y, x + size[0] - 1, y + size[1] - 1], fill=full(dice.choice(lights)) if lit else shade(wall, -1.5) + (255,))
    if edge:
        d.rectangle([0, 0, w - 1, h - 1], outline=full(edge))
    if door:
        a, b = door
        d.rectangle([w // 2 - a // 2, h - b, w // 2 + a // 2, h], fill=INK)
        d.rectangle([w // 2 - a // 2 + 1, h - b + 1, w // 2 + a // 2 - 1, h], fill=full("6e4630"))
    return img

# --- Les iles ---
class Sea(Relief):
    def __init__(self):
        super().__init__(W, H, DEPTH)
        self.wobble = noise(1, 26, W, DEPTH) * 0.2 + noise(2, 9, W, DEPTH) * 0.09
        self.speck, self.rough = noise(3, 5, W, DEPTH), noise(9, 7, W, DEPTH)

    def island(self, x, y, rx, ry, z, soil, spots, cliff):
        """Un plateau, avec une marche plus basse autour."""
        far = np.hypot((self.X - x) / rx, (self.Y - y) / ry) + self.wobble
        paint = np.where((self.speck > 0.4)[..., None], np.array(rgb(spots), float), np.array(rgb(soil), float))
        here = far < 1
        low = z * np.where(far < 0.9, 1, 0.5)
        self.put(here & (low > self.z), low, paint, cliff)

    def hill(self, x, y, rx, ry, h, top, side, step=5, power=0.5, rough=0.0, z0=None):
        """Une bosse en terrasses ; `power` : 0.5 rond, 1 pointu."""
        far = np.hypot((self.X - x) / rx, (self.Y - y) / ry)
        z0 = self.height(x, y) if z0 is None else z0
        up = h * (1 - far.clip(0, 1) ** 2) ** power if power < 1 else h * (1 - far.clip(0, 1)) ** power
        up = up * (1 + rough * self.rough)
        up = z0 + np.floor(up / step) * step
        here = (far < 1) & (up > self.z) & self.land
        self.put(here, up, top, side)
        return here

def place(number):
    x, y, z = STOPS[number]
    return x, y + z, z

def meadow(m, x, y):
    m.hill(x - 34, y - 52, 40, 26, 16, "82d656", "9a6a40", 8)
    m.hill(x + 40, y - 50, 30, 20, 11, "82d656", "9a6a40", 10)
    face = windows(34, 20, "f6e6c0", ["8fe0ff"], (22, 30), (6, 6), off=0, door=(7, 12))
    hx, hy = x - 30, y - 42
    m.box(hx, hy, 34, 20, 20, "f6e6c0", "f6e6c0", face)
    m.roof(hx, hy, 34, 20, 16, "e0603e")
    m.box(hx + 9, hy - 11, 6, 4, 9, "6e4438", "b0705a")
    for dx, dy, size in ((-64, -34, 8), (-8, -64, 9), (24, -52, 10), (46, -48, 8), (60, -26, 7), (-58, -14, 6)):
        m.board(tree(size), x + dx, y + dy)
    for dx, dy, c in ((36, 10, "ff6a7a"), (28, 16, "ffe65a"), (-34, 14, "ffffff"), (44, 2, "ffe65a"), (-46, 4, "ff6a7a"), (12, -24, "ffffff")):
        img, d = canvas(5, 5)
        d.rectangle([1, 0, 3, 2], fill=full(c))
        d.line([2, 3, 2, 4], fill=full("3f8f4a"))
        m.board(img, x + dx, y + dy, shadow=0)

def hills(m, x, y):
    m.hill(x - 40, y - 44, 36, 24, 40, "9ade62", "62ac44", 7)
    m.hill(x + 36, y - 50, 42, 27, 58, "8bd358", "58a040", 7)
    m.hill(x + 2, y - 34, 28, 17, 24, "aae870", "6cb84a", 7)
    for dx, dy, size in ((-44, -46, 7), (40, -52, 8), (62, -20, 7), (-66, -20, 6)):
        m.board(tree(size, "4fb050"), x + dx, y + dy)
    m.board(pine(22), x + 22, y - 48)
    m.board(pine(18), x - 26, y - 44)

def cave(m, x, y):
    h, cy = 74, y - 50
    m.hill(x, cy, 62, 38, h, "6a5c82", "54486c", 6, 0.95, 0.16)
    far = np.hypot((m.X - x) / 15, (m.Y - cy) / 9)
    rim = m.height(x - 17, cy)
    crater = far < 1
    m.put(crater, rim - 9, "ffb038", "ff7a20", flat=True)
    # Deux coulees jusqu'a la mer.
    for side, wide in ((-1, 5.0), (1, 4.2)):
        for k in range(190):
            part = k / 190
            lx, ly = x + side * (9 + 46 * part + 5 * math.sin(part * 9)), cy + 7 + 62 * part
            here = (np.hypot(m.X - lx, m.Y - ly) < wide * (0.55 + 0.45 * part)) & m.land & (m.z > 3)
            m.top[here], m.side[here], m.flat[here] = rgb("ff9a30"), rgb("ff7a20"), True
            core = here & (np.hypot(m.X - lx, m.Y - ly) < wide * 0.3)
            m.top[core], m.side[core] = rgb("ffe070"), rgb("ffc048")
    img, d = canvas(33, 25)
    d.pieslice([0, 0, 32, 48], 180, 360, fill=full("8d7ea6"), outline=INK)
    d.pieslice([4, 4, 28, 46], 180, 360, fill=full("1d1526"))
    d.pieslice([9, 13, 23, 40], 180, 360, fill=full("a8401c"))
    d.pieslice([12, 18, 20, 36], 180, 360, fill=full("ffb040"))
    m.board(img, x, y - 21, shadow=0)
    for dx, dy, c, tall in ((-58, -2, "c078ff", 17), (-50, 4, "8fd0ff", 12), (60, 2, "c078ff", 15), (28, 14, "8fd0ff", 10)):
        m.board(crystal(c, tall), x + dx, y + dy)

def pyramid(m, x, y, half, h):
    """Des gradins : la face gauche au soleil, la droite dans l'ombre."""
    far = np.maximum(np.abs(m.X - x) / half, np.abs(m.Y - y) / (half * 0.6))
    z0 = m.height(x, y)
    up = z0 + np.floor(h * (1 - far.clip(0, 1)) / 4) * 4
    right = (m.X - x) / half > np.abs(m.Y - y) / (half * 0.6)
    left = (x - m.X) / half > np.abs(m.Y - y) / (half * 0.6)
    joint = (m.X + (up // 4 % 2) * 4) % 8 < 1
    paint = tint(np.broadcast_to(np.array(rgb("f0c070"), float), m.top.shape), np.where(right, -1.5, np.where(left, 1, 0)))
    here = (far < 1) & (up > m.z)
    m.put(here, up, tint(paint, 0.5 + 0 * up), tint(paint, -0.8 - joint * 0.8), True, flat=True)
    m.built[here] = False
    m.top[here & (up > z0 + h * 0.86)] = rgb("ffe65a")

def desert(m, x, y):
    m.hill(x - 58, y - 14, 24, 14, 8, "f8dc98", "dcae60", 4)
    m.hill(x + 60, y - 10, 22, 14, 9, "f8dc98", "dcae60", 4)
    pyramid(m, x + 28, y - 50, 44, 66)
    pyramid(m, x - 34, y - 44, 30, 42)
    for dx, dy, tall in ((-64, 0, 18), (56, 6, 20), (-16, -22, 13)):
        m.board(cactus(tall), x + dx, y + dy)
    m.board(palm(6, 24), x + 68, y - 24)

def ice(m, x, y):
    for dx, dy, r, h in ((-42, -48, 32, 58), (34, -52, 32, 60), (0, -56, 44, 100)):
        far = np.hypot((m.X - x - dx) / r, (m.Y - y - dy) / (r * 0.62))
        up = h * (1 - far.clip(0, 1)) * (1 + 0.2 * m.rough)
        z0 = m.height(x + dx, y + dy + r * 0.5)
        up = np.floor(up / 4) * 4
        here = (far < 1) & (z0 + up > m.z) & m.land
        line = h * 0.42 + 9 * np.sin(m.X / 2.6) + 5 * np.sin(m.X / 1.3)
        snow = (up > line)[..., None]
        top = np.where(snow, np.array(rgb("ffffff"), float), np.array(rgb("9cc0e6"), float))
        side = np.where(snow, np.array(rgb("dcebfb"), float), np.array(rgb("6f9acb"), float))
        m.put(here, z0 + up, top, side)
    for dx, dy, tall in ((-66, -10, 22), (-54, 2, 18), (64, -8, 24), (54, 6, 18), (28, -20, 18), (-28, -18, 17)):
        m.board(pine(tall, "4f8f8c", True), x + dx, y + dy)

def haunted(m, x, y):
    m.hill(x + 4, y - 48, 50, 28, 26, "70855a", "4f3f5a", 9)
    wall, roof = "6a5680", "3c2c54"
    lit = ["ffd24a", "ffb030"]
    hx, hy = x + 2, y - 40
    m.box(hx, hy - 4, 44, 18, 26, wall, wall, windows(44, 26, wall, lit, (9, 12), (4, 6), 3, 0.4, door=(9, 13)))
    m.roof(hx, hy - 4, 44, 18, 15, roof)
    for dx, tall in ((-24, 40), (25, 50)):
        m.box(hx + dx, hy - 3, 13, 11, tall, wall, wall, windows(13, tall, wall, lit, (7, 13), (4, 6), 5 + tall, 0.2))
        m.cone(hx + dx, hy - 8, 10, 24, roof, m.height(hx + dx, hy - 8))
    for dx, dy, tall in ((-60, -22, 28), (-50, -2, 22), (60, -16, 30), (54, 6, 20)):
        m.board(bare_tree(tall), x + dx, y + dy)
    for dx, dy, cross in ((-34, 6, False), (-24, 12, True), (34, 10, False), (42, 2, True), (30, -6, False)):
        m.board(grave(cross), x + dx, y + dy, shadow=3)

def clouds(m, x, y):
    # Que des boules de nuage.
    for dx, dy, r, h in ((-52, -18, 26, 16), (52, -20, 27, 18), (-28, -50, 28, 22), (30, -54, 28, 24), (0, -40, 38, 15), (-38, 6, 20, 5), (40, 6, 20, 5), (62, -2, 15, 8), (-64, -2, 14, 7)):
        m.hill(x + dx, y + dy, r, r * 0.66, h, "ffffff", "cfe0f8", 4, z0=m.height(x, y) - 2)
    tx, ty = x, y - 38
    m.box(tx, ty, 58, 26, 5, "fff0c0", "e8c46a")
    m.box(tx, ty - 3, 52, 21, 4, "fff8dc", "f0d488")
    img, d = canvas(48, 28)
    d.rectangle([0, 0, 48, 28], fill=full("8a78b8"))
    for k in range(5):
        d.rectangle([k * 10 + 1, 0, k * 10 + 6, 28], fill=full("fff8e4"))
        d.line([k * 10 + 6, 0, k * 10 + 6, 28], fill=full("d8c8a8"))
        d.line([k * 10 + 3, 2, k * 10 + 3, 26], fill=full("ecdfc4"))
        d.rectangle([k * 10, 0, k * 10 + 7, 2], fill=full("ffd24a"))
    m.box(tx, ty - 6, 48, 16, 28, "fff8dc", "fff8dc", img)
    m.roof(tx, ty - 6, 48, 16, 14, "ffcc40")
    ball_img, _ = canvas(11, 11)
    ball(ball_img, 5, 5, 5, "ffe65a")
    m.board(ball_img, tx, ty - 15, shadow=0)

def factory(m, x, y):
    wall = "6c7488"
    fx, fy = x - 4, y - 34
    face = windows(84, 28, wall, ["ffb030", "ffd860"], (9, 13), (6, 6), 2, 0.2, door=(12, 14))
    ImageDraw.Draw(face).line([0, 27, 84, 27], fill=full("ffd020"), width=3)
    for dx, tall in ((-26, 62), (-6, 50), (30, 72)):
        img, d = canvas(16, tall)
        for v in range(tall):
            for u in range(16):
                brick = "e8c84a" if 4 < v < 10 else "8a4438" if v % 4 == 0 or (u + v // 4 * 3) % 6 == 0 else "b0604c"
                d.point((u, v), fill=shade(brick, round((u - 7) / 7 * -3) / 2) + (255,))
        m.drum(fx + dx, fy - 28, 7, tall, "3a2a30", "a85a48", img, 0.6)
    m.box(fx, fy, 84, 22, 28, "565d72", wall, face)
    for k in range(5):  # un toit en dents de scie
        left = fx - 42 + k * 17
        here = (m.X >= left) & (m.X < left + 16) & (m.Y < fy) & (m.Y > fy - 22)
        z0 = m.height(left + 8, fy - 2)
        m.put(here, z0 + 13 * (1 - (m.X - left) / 16), "8a94ac", "4a5268", True)
    m.drum(x + 56, y - 24, 14, 26, "a4adc0", "8d95a8", flat=0.6)
    m.drum(x + 56, y - 24, 10, 5, "c8d0e0", "a4adc0", flat=0.6)
    for dx, dy in ((-60, -6), (-52, 4), (58, 6)):
        m.box(x + dx, y + dy, 11, 8, 10, "c88a4a", "a8683a")

def moon(m, x, y):
    m.hill(x - 40, y - 48, 34, 22, 20, "c8ccdc", "8a8fa8", 5)
    for dx, dy, r, deep in ((-46, -12, 15, 8), (48, -40, 20, 11), (52, 4, 12, 6), (-20, -58, 11, 6), (14, -34, 9, 5), (-60, -34, 8, 5)):
        far = np.hypot((m.X - x - dx) / r, (m.Y - y - dy) / (r * 0.66))
        z0 = m.height(x + dx, y + dy)
        rim = (far < 1.28) & m.land & (np.abs(m.z - z0) < 10)
        m.put(rim, z0 + 3, "d8dcea", "8a8fa8")
        m.put(far < 1, z0 - deep * (1 - far ** 2 * 0.6), "8a8fa8", "767b94")
    m.board(rocket(), x + 2, y - 42, shadow=9)
    img, d = canvas(17, 20)
    d.line([1, 0, 1, 19], fill=full("f4f6fc"), width=1)
    d.rectangle([2, 0, 15, 8], fill=full("ff8a3c"), outline=INK)
    m.board(img, x + 28, y - 10, shadow=2)

def candy(m, x, y):
    cx, cy = x - 2, y - 46
    for r, h, body, cream in ((38, 20, "ffdca0", "ff8ec0"), (27, 18, "ff9cc8", "fff6fc"), (16, 16, "a8e4f4", "ffffff")):
        img, d = canvas(r * 2 + 2, h)
        d.rectangle([0, 0, r * 2 + 2, h], fill=full(body))
        d.line([0, h - 5, r * 2 + 2, h - 5], fill=shade(body, -1) + (255,), width=2)
        for k in range(r * 2 + 2):  # le glacage coule
            d.line([k, 0, k, 3 + 3 * abs(math.sin(k * 0.42))], fill=full(cream))
        turn = np.asarray(img).copy()
        for k in range(img.width):
            turn[:, k, :3] = tint(turn[:, k, :3], np.full(h, round(((k - r) / r * -1.5 - 0.2) * 2) / 2))
        z0 = m.height(cx, cy)
        m.drum(cx, cy, r, h, cream, body, Image.fromarray(turn), 0.55, z0)
    for k in range(8):
        a = math.tau * k / 8
        dot, _ = canvas(7, 7)
        ball(dot, 3, 3, 3.2, "e0304a" if k % 2 else "ffe65a")
        m.board(dot, cx + 32 * math.cos(a), cy + 17 * math.sin(a), shadow=0)
    m.board(cherry(), cx, cy + 2, shadow=0)
    for dx, dy, r, a, b in ((-60, -14, 12, "ff5a9c", "fff0f8"), (58, -18, 14, "4ac0f0", "ffffff"), (42, 6, 8, "ffc040", "fff8e0"), (-46, 8, 8, "a070f0", "f4ecff")):
        m.board(lollipop(r, a, b), x + dx, y + dy)
    m.board(cane(), x + 66, y + 0)
    m.board(cane(), x - 68, y - 2)

def abyss(m, x, y):
    # Un tourbillon : un vrai trou dans la mer.
    cx, cy = x - 4, y - 62
    far = np.hypot((m.X - cx) / 66, (m.Y - cy) / 38)
    angle = np.arctan2((m.Y - cy) / 38, (m.X - cx) / 66)
    here = far < 1
    deep = -54 * (1 - far.clip(0, 1)) ** 1.25
    bands = ((angle / math.tau * 3 + far * 4.2) % 1)
    paint = tint(np.broadcast_to(np.array(rgb("2f8fd0"), float), m.top.shape), np.round((far * 4.4 - 4.2) * 2) / 2)
    paint = np.where((bands < 0.16)[..., None], tint(paint, 1.5), paint)
    m.put(here, deep, paint, paint, flat=True)
    m.built[here] = True
    for dx, dy, c in ((-26, 0, "ff6a80"), (24, 4, "ffb050"), (30, -8, "c078f0"), (-18, -12, "ffb050")):
        m.board(coral(c), x + dx, y + dy, shadow=3)

def neon(m, x, y):
    lights = [["35e0f0", "bff8ff"], ["ff4a9c", "ffb0d4"], ["b45aff", "e4c4ff"], ["ffe65a", "fff6b8"]]
    towers = [(-52, -52, 22, 44, 0), (46, -56, 24, 62, 3), (-26, -58, 22, 78, 1), (6, -54, 26, 96, 2),
              (-40, -32, 18, 30, 3), (30, -34, 20, 42, 0), (56, -24, 16, 24, 1), (-60, -18, 14, 18, 2)]
    for dx, dy, w, h, k in towers:
        edge = lights[k][0]
        z = m.box(x + dx, y + dy, w, 13, h, "3c2a78", "1c1240", windows(w, h, "1e1444", lights[k] + ["5a4a9c"], (5, 6), (3, 3), h, 0.3, edge))
        roof = (m.X >= x + dx - w // 2) & (m.X < x + dx - w // 2 + w) & (m.Y <= y + dy) & (m.Y > y + dy - 13)
        rim = roof & ~((m.X > x + dx - w // 2) & (m.X < x + dx - w // 2 + w - 1) & (m.Y < y + dy) & (m.Y > y + dy - 12))
        m.top[rim] = rgb(edge)
    # Des lignes de lumiere au sol.
    for dy, c in ((16, "ff4a9c"), (-12, "35e0f0")):
        line = m.land & ~m.built & (np.abs(m.Y - y - dy) < 1) & (np.abs(m.X - x) < 62) & (m.X % 12 < 9)
        m.top[line], m.flat[line] = rgb(c), True

def castle(m, x, y):
    wall, dark = "6a4656", "4a2e3c"
    m.hill(x, y - 46, 66, 34, 14, "694050", "381e2c", 7)
    cx, cy = x, y - 38
    def tower(dx, dy, r, tall, cap=None):
        img = windows(r * 2 + 2, tall, wall, ["ffb040"], (30, 18), (4, 7), tall, 0)
        face = np.asarray(img).copy()
        for v in range(0, tall, 4):  # des pierres
            face[v, :, :3] = tint(face[v, :, :3], np.full(face.shape[1], -0.7))
        for k in range(face.shape[1]):
            face[:, k, :3] = tint(face[:, k, :3], np.full(tall, round(((k - r) / r * -1.4 - 0.2) * 2) / 2))
        m.drum(cx + dx, cy + dy, r, tall, dark, wall, Image.fromarray(face), 0.6)
        if cap:
            m.cone(cx + dx, cy + dy, r + 2, cap, "7a3aa8", m.height(cx + dx, cy + dy), 0.6)
        else:
            far = np.hypot((m.X - cx - dx) / r, (m.Y - cy - dy) / (r * 0.6))
            rim = (far <= 1) & (far > 0.66) & ((np.arctan2(m.Y - cy - dy, m.X - cx - dx) * 5 / math.pi) % 1 < 0.55)
            m.z[rim] += 5
            m.top[rim] = rgb(wall)
    img = windows(78, 26, wall, ["3a2230"], (13, 14), (3, 6), 3, 0)
    d = ImageDraw.Draw(img)
    for v in range(0, 26, 4):
        for u in range((v // 4 % 2) * 4, 78, 8):
            d.point((u, v), fill=shade(wall, -1.5) + (255,))
    d.pieslice([30, 5, 47, 45], 180, 360, fill=full("a07a68"), outline=INK)
    d.pieslice([32, 8, 45, 44], 180, 360, fill=full("150c14"))
    tower(-34, -26, 9, 46, 20)
    tower(34, -26, 9, 46, 20)
    tower(0, -22, 17, 78)
    m.box(cx, cy, 78, 8, 26, dark, wall, img)
    for k in range(10):
        left = cx - 39 + k * 8
        here = (m.X >= left) & (m.X < left + 5) & (m.Y <= cy) & (m.Y > cy - 3)
        m.z[here] += 5
    tower(-40, -2, 11, 42)
    tower(40, -2, 11, 42)
    # Des fissures de lave.
    for side in (-1, 1):
        for k in range(80):
            lx, ly = x + side * (26 + k * 0.5), y + 12 - k * 0.24 + 3 * math.sin(k / 6)
            crack = (np.hypot(m.X - lx, m.Y - ly) < 1.6) & m.land & ~m.built
            m.top[crack], m.flat[crack] = rgb("ff8a28"), True

def island(m, x, y):
    # Le lagon, et une bosse d'herbe.
    far = np.hypot((m.X - x - 30) / 25, (m.Y - y + 26) / 13) + m.wobble
    m.put(far < 1, 5, "5fd4e8", "e8c884", flat=True)
    m.put(far < 0.62, 5, "3fb4dc", "e8c884", flat=True)
    m.hill(x - 34, y - 32, 34, 20, 22, "7fd05a", "b08a50", 7)
    m.board(palm(-9, 34), x - 44, y - 30)
    m.board(palm(9, 28), x - 20, y - 30)
    m.board(palm(8, 32), x + 58, y - 14)
    m.board(palm(-7, 22), x - 60, y - 4)
    m.board(chest(), x + 2, y - 20, shadow=8)
    for k in range(-4, 5):
        for side in (-1, 1):
            m.top[int(y + 14 + k * side * 0.6), int(x + 38 + k):int(x + 40 + k)] = rgb("e0304a")

def harbor(m, x, y):
    # Un ponton vers le bateau, qui est dans life.png.
    here = (np.abs(m.X - x) < 6) & (m.Y < y) & (m.Y > y - 28)
    m.put(here & ~m.land, 11, np.where((m.Y % 5 < 1)[..., None], np.array(rgb("7a5030"), float), np.array(rgb("b07a48"), float)), "7a5030", True)
    m.box(x + 13, y + 4, 9, 7, 9, "c88a4a", "a8683a")

def gate(m, x, y):
    m.drum(x, y - 2, 30, 5, "a49cc4", "6a6290", flat=0.6)
    m.drum(x, y - 3, 23, 4, "b8b0d6", "7a72a0", flat=0.6)
    for dx, dy, tall in ((-27, -12, 20), (27, -12, 20)):
        m.board(crystal("a070f0", tall), x + dx, y + dy)

SCENES = [meadow, hills, cave, desert, ice, haunted, clouds, factory, moon, candy, abyss, neon, castle, island, harbor, gate]

def build():
    m = Sea()
    order = sorted(range(len(STOPS)), key=lambda n: STOPS[n][1])
    for number in order:
        x, y, z = place(number)
        soil, spots, cliff, _, (rx, ry) = GROUND[number]
        # L'etape est devant : le decor a toute la place derriere.
        m.island(x, y - ry * 0.5 + 6, rx, ry, z, soil, spots, cliff)
    for x, y, rx, ry in ISLETS:
        m.island(x, y, rx, ry, 9, "74c94c", "5fb344", "9a6a40")
    for number in order:
        if number != 15:
            x, y, _ = place(number)
            SCENES[number](m, x, y)
    # Le dessous des etapes, bien plat, puis le chemin.
    stops = [place(n) for n in range(len(STOPS))]
    for (x, y, z), ground in zip(stops, GROUND):
        far = np.hypot((m.X - x) / 21, (m.Y - y) / 14)
        m.put(far < 1, z, tint(np.broadcast_to(np.array(rgb(ground[3]), float), m.top.shape), np.where(far > 0.9, -1, 0)), ground[2])
    heights = [(a[2] + b[2]) / 2 for a, b in zip(stops, stops[1:])]
    bends = [(x, y + z, z) for (x, y), z in zip(BENDS, heights)]
    deck, height = road(m, stops, bends, [g[3] for g in GROUND])
    SCENES[15](m, *place(15)[:2])
    trees = [(tree, 6), (pine, 18), (tree, 7), (pine, 16)]
    for i, (x, y, rx, ry) in enumerate(ISLETS):
        if i == 4:
            m.board(lighthouse(), x, y - 2)
        elif rx > 20:
            for k, dx in enumerate((-0.45, 0.35, -0.02)):
                make, size = trees[(i + k) % 4]
                m.board(make(size), x + rx * dx, y - 4 + 5 * (k == 2))
    m.deck, m.high = deck, height
    return m

# --- La mer ---
def paint_sea(m):
    """Des bandes de plus en plus sombres vers le large."""
    sea = ~m.land
    solid = m.land & (m.z >= 0)
    solid &= ~m.deck
    m.far = reach(solid, 30)
    far = m.far + noise(6, 12, W, DEPTH) * 4
    deep = noise(4, 60, W, DEPTH) + 0.4 * noise(5, 24, W, DEPTH)
    color = np.zeros(m.top.shape)
    color[:] = rgb("2f8fd0")
    color[deep < -0.25] = rgb("2985c6")
    color[deep < -0.7] = rgb("2479b8")
    check = (m.X + m.Y) % 2 == 0
    for limit, soft, tone in ((26, 3, "3a9fda"), (17, 3, "4fb6e4"), (9, 2, "74d2ec")):
        color[(far < limit) | ((far < limit + soft) & check)] = rgb(tone)
    m.top[sea], m.side[sea] = color[sea], color[sea]
    m.flat[sea], m.built[sea] = True, True

def sea_frame(m, t):
    """L'ecume, et des vaguelettes qui s'etirent puis s'effacent."""
    y, x = m.seen.clip(0), np.mgrid[0:H, 0:W][1]
    water = (~m.land)[y, x] & (m.seen >= 0) & ~m.covered
    far = m.far[y, x]
    swell = noise(6, 34, W, DEPTH)[y, x]
    out = np.zeros((H, W, 4), "uint8")
    edge = 3.6 + 1.9 * np.sin(2 * np.pi * (t + swell * 0.9))
    out[water & (far >= edge) & (far < edge + 1.5)] = (214, 246, 252, 255)
    out[water & (far < 1.6)] = (240, 253, 255, 255)
    dice = random.Random(5)
    for _ in range(620):
        px, py, phase = dice.randrange(6, W - 20), dice.randrange(4, H - 4), dice.random()
        if not water[py, px:px + 14].all() or far[py, px] < 12 or far[py, px + 12] < 12:
            continue
        life = (t + phase) % 1
        size = round(9 * math.sin(math.pi * life) - 1.5)
        if size > 0:
            left = round(px + 6 * life - size / 2)
            out[py, left:left + size] = (128, 208, 240, 255)
            if size > 5:
                out[py + 1, left + 2:left + size - 1] = (76, 172, 222, 255)
    return Image.fromarray(out)

# --- Ce qui bouge. (x, y) : l'etape dans la case. ---
def swing(t, size, turns=1, phase=0.0):
    return size * math.sin(math.tau * (t * turns + phase))

def smoke(img, x, y, t, color, count=4, rise=30, drift=12, size=5):
    for k in range(count):
        life = (t + k / count) % 1
        r = size * (0.45 + 0.75 * life) * min(1, (1 - life) * 3)
        if r > 1:
            ball(img, x + drift * life + 2 * math.sin(life * 9), y - rise * life, r, color, None)

def flag(d, x, y, length, height, color, t):
    d.line([x, y - 2, x, y + 16], fill=INK, width=2)
    for i in range(length):
        half = height * (1 - i / length) / 2
        middle = y + height / 2 + 2 * min(1, i / 4) * math.sin(math.tau * (t * 3 - i / 11))
        d.line([x + 2 + i, middle - half, x + 2 + i, middle + half], fill=full(color))

def live_meadow(img, d, x, y, t):
    smoke(img, x - 21, y - 104, t, "f4f6fc", 4, 26, 12, 4)
    for k in range(2):  # des papillons
        bx, by = x + 40 + 26 * k + swing(t, 9, 1, k * 0.4), y - 20 - 12 * k + swing(t, 5, 2, k * 0.3)
        wide = 1 + abs(swing(t, 2.4, 6, k * 0.2))
        d.rectangle([bx - wide, by - 1, bx + wide, by + 1], fill=full("fff0a0" if k else "ff9ad0"))
        d.line([bx, by - 1, bx, by + 2], fill=INK)

def live_hills(img, d, x, y, t):
    px, py = x + 6 + swing(t, 5), y - 96 + swing(t, 3, 2)  # un cerf-volant
    d.line([(px, py + 8), (px - 8, py + 24), (x - 34, y - 60)], fill=full("f4f6fc"))
    d.polygon([(px, py - 8), (px + 6, py), (px, py + 9), (px - 6, py)], fill=full("ff6a5a"), outline=INK)
    d.polygon([(px, py - 6), (px, py + 7), (px - 4, py)], fill=full("ffd24a"))

def live_cave(img, d, x, y, t):
    smoke(img, x, y - 118, t, "6a6078", 4, 18, 14, 7)
    dice = random.Random(3)
    for k in range(9):
        life, side = (t * 2 + dice.random()) % 1, dice.uniform(-1, 1)
        ex, ey = x + side * 26 * life, y - 114 - 40 * life * (1 - life) * 2 + 26 * life * life
        d.rectangle([ex, ey, ex + 1, ey + 1], fill=full("ffe070" if life < 0.5 else "ff8a28"))

def live_desert(img, d, x, y, t):
    glow = max(0, swing(t, 4, 1))
    d.line([x + 28 - glow, y - 109, x + 28 + glow, y - 109], fill=full("fff8c8"))
    d.line([x + 28, y - 109 - glow, x + 28, y - 109 + glow], fill=full("fff8c8"))
    for k in range(3):  # le vent pousse le sable
        life = (t + k / 3) % 1
        sx, sy = x - 60 + 110 * life, y - 6 + 9 * k
        d.line([sx, sy, sx + 10 * math.sin(math.pi * life), sy], fill=full("fff4cc"))

def live_ice(img, d, x, y, t):
    dice = random.Random(8)
    for _ in range(34):
        fx, fall, turns = dice.randrange(-70, 70), (t + dice.random()) % 1, dice.random() * 6
        sx, sy = x + fx + 3 * math.sin(fall * 6 + turns), y - 108 + 112 * fall
        d.rectangle([sx, sy, sx + (turns > 4), sy + (turns > 4)], fill=full("ffffff"))

def live_haunted(img, d, x, y, t):
    for gx, gy, size, phase in ((x - 44, y - 62, 7, 0), (x + 54, y - 76, 5, 0.5)):
        gx, gy = gx + swing(t, 7, 1, phase), gy + swing(t, 4, 2, phase)
        d.ellipse([gx - size, gy - size, gx + size, gy + size], fill=full("f0f2ff"), outline=INK)
        d.rectangle([gx - size, gy, gx + size, gy + size], fill=full("f0f2ff"))
        for k in range(-size, size + 1):
            low = gy + size + 2 * math.sin(k * 1.4 + t * math.tau * 2)
            d.line([gx + k, gy + size - 1, gx + k, low], fill=full("d4daf6"))
        for k in (-2, 2):
            d.rectangle([gx + k - 1, gy - 2, gx + k, gy], fill=INK)

def live_clouds(img, d, x, y, t):
    for k in range(4):
        life = (t + k / 4) % 1
        sx, sy = x - 58 + 38 * k, y - 60 - 16 * (k % 2)
        size = 4 * math.sin(math.pi * life)
        d.line([sx - size, sy, sx + size, sy], fill=full("fff3a0"))
        d.line([sx, sy - size, sx, sy + size], fill=full("fff3a0"))

def live_factory(img, d, x, y, t):
    for k, (dx, top) in enumerate(((-30, 140), (-10, 128), (26, 150))):
        smoke(img, x + dx, y - top + 14, (t * 2 + k * 0.3) % 1, "9a9eb0", 3, 18, 14, 6)
    gx, gy = x + 56, y - 60  # un engrenage
    for k in range(8):
        a = math.tau * (k / 8 + t / 4)
        d.line([gx, gy, gx + 11 * math.cos(a), gy + 11 * math.sin(a)], fill=INK, width=5)
        d.line([gx, gy, gx + 10 * math.cos(a), gy + 10 * math.sin(a)], fill=full("e0a848"), width=3)
    ball(img, gx, gy, 7.5, "e0a848")
    d.ellipse([gx - 2, gy - 2, gx + 2, gy + 2], fill=INK)

def live_moon(img, d, x, y, t):
    ux, uy = x + 44 + swing(t, 12), y - 84 + swing(t, 4, 2)
    if t < 0.6:
        d.polygon([(ux - 4, uy + 5), (ux + 4, uy + 5), (ux + 11, uy + 26), (ux - 11, uy + 26)], fill=(180, 255, 214, 110))
    ball(img, ux, uy - 3, 7, "8fffc8")
    d.ellipse([ux - 14, uy - 3, ux + 14, uy + 6], fill=full("a4adc4"), outline=INK)
    d.arc([ux - 12, uy - 3, ux + 12, uy + 4], 180, 300, fill=full("e4e8f4"))
    for k in range(4):
        d.rectangle([ux - 10 + 6 * k, uy + 2, ux - 9 + 6 * k, uy + 3], fill=full("ffe65a" if (k + int(t * 8)) % 2 else "ff6a5a"))

def live_candy(img, d, x, y, t):
    dice = random.Random(6)
    for k in range(12):
        life, color = (t + dice.random()) % 1, dice.choice(["ff5a9c", "ffe65a", "4ac0f0", "ffffff"])
        sx, sy = x + dice.randrange(-60, 60), y - 112 + 76 * life
        d.rectangle([sx + 2 * math.sin(life * 12), sy, sx + 2 * math.sin(life * 12) + 1, sy + 1], fill=full(color))

def live_abyss(img, d, x, y, t):
    cx, cy = x - 4, y - 46
    for k in range(3):  # l'ecume tourne
        r = 26 + k * 16
        for i in range(12):
            a = math.tau * (t + k * 0.37) + i * 0.09
            d.point((cx + r * math.cos(a), cy - 12 + k * 3 + r * 0.56 * math.sin(a)), fill=full("c8f0fc"))
    for dx, phase, tall in ((-34, 0, 34), (34, 0.35, 32), (-14, 0.6, 24), (17, 0.15, 22)):
        for k in range(tall):  # des tentacules
            part = k / tall
            ax = cx + dx + swing(t, 7 * part * part, 1, phase + part * 0.5) + (10 if dx > 0 else -10) * part * part
            r = 4.6 * (1 - part) + 1.4
            d.ellipse([ax - r - 1, cy - k - r * 0.6, ax + r + 1, cy - k + r * 0.6], fill=INK)
            d.ellipse([ax - r, cy - k - r * 0.6, ax + r, cy - k + r * 0.6], fill=full("e85a90"))
            d.line([ax - r, cy - k, ax - r * 0.3, cy - k], fill=full("ff9cc0"))
    up = swing(t, 3)
    ball(img, cx, cy - 18 - up, 17, "f0709c", squash=0.95)
    for side in (-1, 1):
        ex, ey = cx + side * 6, cy - 17 - up
        d.ellipse([ex - 4, ey - 4, ex + 4, ey + 4], fill=full("ffffff"), outline=INK)
        d.rectangle([ex - 1, ey - 2, ex + 1, ey + 2], fill=INK)
        d.line([ex - 4, ey - 6 + side, ex + 4, ey - 6 - side], fill=INK, width=2)

def live_neon(img, d, x, y, t):
    for k, (dx, top, c) in enumerate(((6, 162, "b45aff"), (-26, 148, "ff4a9c"), (46, 106, "ffe65a"))):
        d.line([x + dx, y - top - 10, x + dx, y - top + 2], fill=INK)
        on = (int(t * 6) + k) % 2
        ball(img, x + dx, y - top - 11, 2.6, "ffffff" if on else c, None)
    for k in range(2):  # des voitures volantes
        life = (t + k * 0.5) % 1
        side = 1 if k else -1
        cx, cy = x + side * (70 - 140 * life), y - 34 - 26 * k
        d.rectangle([cx - 4, cy - 2, cx + 4, cy + 1], fill=full("35e0f0" if k else "ff4a9c"), outline=INK)
        d.line([cx + side * 6, cy, cx + side * 12, cy], fill=full("ffffff"))

def live_castle(img, d, x, y, t):
    flag(d, x, y - 172, 20, 11, "b45aff", t)
    for dx, phase in ((-18, 0), (18, 0.4)):  # des torches
        tall = 7 + swing(t, 2, 4, phase)
        fx, fy = x + dx, y - 26
        d.polygon([(fx - 3, fy), (fx + swing(t, 2, 3, phase), fy - tall), (fx + 3, fy)], fill=full("ff8a28"))
        d.polygon([(fx - 1, fy), (fx, fy - tall / 2), (fx + 1, fy)], fill=full("ffe070"))
    for k in range(2):  # des chauves-souris
        bx, by = x + swing(t, 56, 1, k * 0.5), y - 84 - 14 * k + swing(t, 5, 2, k * 0.3)
        up = swing(t, 4, 6, k * 0.3)
        d.polygon([(bx, by), (bx - 7, by - up), (bx - 4, by + 3), (bx, by + 3), (bx + 4, by + 3), (bx + 7, by - up)], fill=full("2a1830"))

def live_island(img, d, x, y, t):
    for sx, sy, phase in ((x - 8, y - 34, 0), (x + 12, y - 38, 0.5), (x + 40, y - 22, 0.25)):
        size = max(0, swing(t, 4, 1, phase))
        d.line([sx - size, sy, sx + size, sy], fill=full("fff6b0"))
        d.line([sx, sy - size, sx, sy + size], fill=full("fff6b0"))
    cx = x - 34 + swing(t, 10)  # un crabe
    ball(img, cx, y + 10, 4, "f0583c", squash=0.7)
    d.point([(cx - 5, y + 7), (cx + 5, y + 7), (cx - 4, y + 13), (cx + 4, y + 13)], fill=full("f0583c"))

def live_galleon(img, d, x, y, t):
    """Une epave qui flotte encore, comme dans son niveau : voir generate_wreck.py."""
    y -= 16 - swing(t, 2)
    x += 0
    def weed(wx, top, long, phase):
        """Une algue qui pend, et qui ondule."""
        for k in range(long):
            px = round(wx + swing(t, 1.3 * k / 8, 1, phase - k * 0.05))
            d.point((px, top + k), fill=full("a8dc70" if k == long - 1 else "4a9c44"))
            d.point((px + 1, top + k), fill=full("245c38"))
    def sail(sx, top, half, tall, *tears):
        swell = 2 + swing(t, 1.6, 2, sx / 60)
        for v in range(tall + 1):
            bow = swell * math.sin(math.pi * v / tall)
            wide = half * (0.86 + 0.14 * v / tall)
            left, right = round(sx - wide + bow), round(sx + wide + bow)
            for px in range(left - 1, right + 2):
                # Les dechirures suivent la toile : leur place, et leurs rayons.
                u = px - sx - bow
                far = min((math.hypot((u - a) / w, (v - b) / h) + 0.14 * math.sin(px * 2.1 + v) for a, b, w, h in tears), default=9)
                if far < 0.8:
                    continue
                color = "c0b890" if u > wide * 0.4 else "dcd6b6"
                if v > tall * 0.7 and (px + v) % 3:  # le bas a verdi
                    color = "94a070" if u > wide * 0.4 else "b4bc8c"
                edge = px in (left - 1, right + 1) or v == tall or far < 1.15
                d.point((px, top + v), fill=INK if edge else full(color))
        d.line([sx - half, top - 1, sx + half, top - 1], fill=full("6e4630"), width=2)
    for dx, top in ((-28, 84), (2, 100), (31, 80)):
        d.rectangle([x + dx - 1, y - top, x + dx + 1, y - 22], fill=full("8a5a38"), outline=None)
        d.line([x + dx + 1, y - top, x + dx + 1, y - 22], fill=full("5a3828"))
    sail(x - 28, y - 80, 12, 18, (5, 11, 3, 4))
    sail(x - 28, y - 58, 14, 22, (-7, 22, 4, 9), (5, 8, 2.5, 3))
    sail(x + 31, y - 76, 12, 17, (6, 17, 4, 8))
    sail(x + 31, y - 55, 14, 20, (-3, 9, 3, 4), (10, 20, 4, 7))
    sail(x + 2, y - 95, 13, 17, (-6, 9, 3, 3.5))
    sail(x + 2, y - 74, 18, 34, (-12, 34, 4, 9), (13, 30, 3, 4), (-12, 8, 2.5, 3))
    ball(img, x + 4, y - 60, 6.4, "2f2438", None)
    d.rectangle([x + 1, y - 56, x + 7, y - 51], fill=full("2f2438"))
    d.rectangle([x, y - 61, x + 2, y - 59], fill=full("dcd6b6"))
    d.rectangle([x + 6, y - 61, x + 8, y - 59], fill=full("dcd6b6"))
    for wx, top, long, phase in ((-39, 80, 7, 0), (-36, 80, 11, 0.2), (-17, 58, 8, 0.5), (-14, 74, 12, 0.1), (-11, 74, 7, 0.4),
                                 (14, 74, 9, 0.7), (17, 74, 14, 0.9), (41, 76, 9, 0.3), (19, 55, 7, 0.6), (43, 55, 10, 0.8)):
        weed(x + wx, y - top, long, phase)
    # La coque.
    for v in range(30):
        part = v / 30
        left, right = x - 56 + 16 * part ** 1.5, x + 58 - 20 * part ** 1.3
        lift = 0
        color = "987048" if v < 4 else "7c5236" if v % 6 else "5c3a26"
        d.line([left, y - 34 + v + lift, right, y - 34 + v + lift], fill=full(color))
        d.line([right - (right - left) * 0.25, y - 34 + v, right, y - 34 + v], fill=shade(color, -1) + (255,))
        d.point([(left - 1, y - 34 + v), (right + 1, y - 34 + v)], fill=INK)
    d.rectangle([x - 58, y - 46, x - 34, y - 33], fill=full("88603c"), outline=INK)
    d.line([x - 57, y - 45, x - 35, y - 45], fill=full("b48c58"))
    d.rectangle([x - 53, y - 41, x - 49, y - 37], fill=full("ffe070"), outline=INK)
    d.rectangle([x - 44, y - 41, x - 40, y - 37], fill=full("ffe070"), outline=INK)
    d.rectangle([x + 40, y - 42, x + 57, y - 33], fill=full("88603c"), outline=INK)
    d.line([x + 57, y - 38, x + 71, y - 48], fill=full("8a5a38"), width=3)
    for dx in range(-32, 40, 12):
        d.rectangle([x + dx, y - 24, x + dx + 5, y - 19], fill=INK)
        d.line([x + dx + 1, y - 21, x + dx + 4, y - 21], fill=full("6a6a78"))
    for hx, hy, half in ((-26, 30, 5), (18, 15, 6), (30, 29, 3)):  # des planches ont cede
        for v in range(4):
            jag = (v * 5 + hx) % 3
            d.line([x + hx - half - jag, y - hy + v, x + hx + half + (v + hx) % 3, y - hy + v], fill=INK)
        d.line([x + hx - half, y - hy + 4, x + hx + half - 1, y - hy + 4], fill=full("b48c58"))
    d.line([x - 14, y - 12, x + 2, y - 15], fill=full("3c2618"), width=4)  # une planche clouee
    d.line([x - 14, y - 12, x + 2, y - 15], fill=full("a87c50"), width=2)
    for px, py in ((-36, 12), (-33, 14), (-35, 15), (6, 9), (9, 11), (34, 14), (36, 12)):  # des bernacles
        d.rectangle([x + px, y - py, x + px + 1, y - py + 1], fill=full("d8d4c8"))
    # Les algues echouees sur le bord, et la vase a la ligne d'eau.
    for left, right, longs in ((-34, -22, (6, 10, 7)), (-8, 8, (7, 12, 9, 5)), (24, 38, (9, 6, 11))):
        for k, long in enumerate(longs):
            weed(x + left + 2 + k * (right - left - 4) // (len(longs) - 1), y - 34, long, k * 0.3 + left)
        d.rectangle([x + left, y - 36, x + right, y - 33], fill=full("245c38"))
        d.rectangle([x + left + 1, y - 36, x + right - 1, y - 34], fill=full("3a8444"))
        d.line([x + left + 2, y - 37, x + right - 2, y - 37], fill=full("7cc458"))
    weed(x - 56, y - 33, 7, 0.1)
    weed(x - 38, y - 33, 5, 0.6)
    weed(x + 62, y - 43, 11, 0.5)
    for px in range(-42, 42):
        high = round(2.5 + 1.6 * math.sin(px * 0.33) + 0.9 * math.sin(px * 0.9 + 1))
        d.line([x + px, y - 5 - high, x + px, y - 5], fill=full("2c6c3c"))
        d.point((x + px, y - 5 - high), fill=full("62b04a"))
    flag(d, x + 2, y - 106, 16, 9, "2f2438", t)
    for k in range(-44, 44, 6):  # l'eau autour
        foam = y - 5 + swing(t, 1.2, 2, k / 24)
        slide = (t * 12) % 6
        d.line([x + k - slide, foam, x + k + 4 - slide, foam], fill=full("e4f8fc"))

LIVES = [live_meadow, live_hills, live_cave, live_desert, live_ice, live_haunted, live_clouds, live_factory, live_moon, live_candy, live_abyss, live_neon, live_castle, live_island, live_galleon]

def life(number, t):
    """Une case : l'etape est a 12 pixels du bas, au milieu."""
    img, d = canvas(*LIFE)
    LIVES[number](img, d, LIFE[0] // 2, LIFE[1] - 12, t)
    return img

# --- Les etapes : un socle de pierre. Fermee, a faire, finie ; puis un boss. ---
def node(fill, boss=False):
    img, d = canvas(34, 26)
    d.ellipse([1, 9, 32, 25], fill=INK)
    d.ellipse([2, 9, 31, 24], fill=full("6e6684"))
    d.rectangle([2, 12, 31, 16], fill=full("6e6684"))
    d.ellipse([1, 4, 32, 20], fill=INK)
    d.ellipse([2, 5, 31, 19], fill=full("f6eedc"))
    d.ellipse([5, 6, 28, 18], fill=shade(fill, -2) + (255,))
    d.ellipse([5, 5, 28, 16], fill=full(fill))
    d.arc([6, 5, 27, 16], 170, 290, fill=shade(fill, 2.4) + (255,))
    for x in (4, 29):
        d.line([x, 17, x, 20], fill=full("a49cba"))
    if boss:
        d.ellipse([11, 6, 22, 13], fill=full("ffffff"))
        d.rectangle([14, 12, 19, 15], fill=full("ffffff"))
        d.rectangle([13, 9, 15, 11], fill=INK)
        d.rectangle([18, 9, 20, 11], fill=INK)
        d.point([(16, 14), (18, 14)], fill=INK)
    return img

def cloud():
    """Ce qui cache un niveau ferme."""
    img, _ = canvas(172, 128)
    shape = [(-60, 14, 23), (-40, -14, 28), (0, -30, 32), (40, -16, 28), (60, 12, 23), (-30, 26, 28), (30, 26, 28), (0, 8, 40), (0, 32, 26)]
    mask = np.zeros((128, 172))
    ys, xs = np.mgrid[0:128, 0:172]
    level = np.full((128, 172), -9.0)
    for dx, dy, r in shape:
        far = np.hypot(xs - 86 - dx, ys - 64 - dy) / r
        lit = -((xs - 86 - dx) * 0.6 + (ys - 64 - dy)) / r
        here = far <= 1
        mask[here] = 1
        level[here] = np.maximum(level, lit)[here]
    out = np.zeros((128, 172, 4), "uint8")
    check = (xs + ys) % 2 * 0.12
    for limit, color in ((-9, "9db8e0"), (-0.72, "bcd2f0"), (-0.35, "dbe8fa"), (0.1, "f4f9ff"), (0.62, "ffffff")):
        here = (mask > 0) & (level + check >= limit)
        out[here] = full(color)
    return Image.fromarray(out)

def lock():
    img, d = canvas(24, 28)
    d.ellipse([4, 1, 19, 18], outline=INK, width=5)
    d.ellipse([5, 2, 18, 17], outline=full("c8d0e0"), width=3)
    d.arc([5, 2, 18, 17], 180, 260, fill=full("ffffff"))
    d.rounded_rectangle([1, 11, 22, 27], 3, fill=full("ffc832"), outline=INK)
    d.rectangle([3, 13, 20, 14], fill=full("fff0a0"))
    d.rectangle([3, 24, 20, 25], fill=full("d08a1c"))
    d.ellipse([9, 15, 14, 20], fill=INK)
    d.rectangle([11, 18, 12, 23], fill=INK)
    return img

def puff(seed):
    """Un nuage leger, qui passe entre la carte et l'oeil."""
    dice = random.Random(seed)
    img, _ = canvas(120, 52)
    out = np.zeros((52, 120, 4), "uint8")
    ys, xs = np.mgrid[0:52, 0:120]
    level = np.full((52, 120), -9.0)
    for k in range(7):
        x, r = 20 + 13.5 * k, 10 + 9 * math.sin(math.pi * (k + 0.6) / 7.2) + dice.uniform(-2, 2)
        y = 34 - r * 0.45 + 3 * (k % 2)
        here = np.hypot(xs - x, (ys - y) * 1.15) <= r
        level[here] = np.maximum(level, -((xs - x) * 0.6 + ys - y) / r)[here]
    for limit, color in ((-8, "dcebff"), (-0.5, "f0f7ff"), (0.1, "ffffff")):
        out[level >= limit] = full(color)
    return Image.fromarray(out)

def bird(k):
    img, d = canvas(14, 9)
    up = (-3, 0, 3, 0)[k]
    d.line([(1, 4 + up), (4, 3 + up / 3), (6, 5), (8, 3 + up / 3), (12, 4 + up)], fill=full("ffffff"), width=2)
    d.line([6, 5, 8, 5], fill=full("ffb040"))
    return img

def pips():
    """Les grosses pieces d'un niveau, sous son etape : manquante, trouvee."""
    cells = []
    for color in ("5a5270", "ffcc30"):
        img, _ = canvas(9, 9)
        ball(img, 4, 4, 4, color)
        cells.append(img)
    return sheet(cells, 2)

def marker():
    """Il flotte au-dessus du prochain niveau a finir."""
    img, d = canvas(19, 22)
    d.polygon([(4, 0), (14, 0), (14, 9), (18, 9), (9, 21), (0, 9), (4, 9)], fill=full("ff5a44"), outline=INK)
    d.polygon([(5, 1), (7, 1), (7, 10), (9, 18), (2, 10), (5, 10)], fill=full("ffa080"))
    return img

def card():
    """Le panneau : un parchemin dans un cadre de bois, coins de laiton. Dessine
    a l'echelle de l'interface ; 24 pixels de bord ne s'etirent pas."""
    img, d = canvas(32, 32)
    d.rounded_rectangle([0, 0, 31, 31], 2, fill=INK)
    d.rounded_rectangle([1, 1, 30, 30], 1, fill=full("a8683a"))
    d.line([2, 1, 29, 1], fill=full("e0a060"))
    d.line([1, 2, 1, 29], fill=full("c88448"))
    d.line([2, 30, 29, 30], fill=full("6e4028"))
    d.line([30, 2, 30, 29], fill=full("7e4a2c"))
    d.rectangle([4, 4, 27, 27], fill=INK)
    d.rectangle([5, 5, 26, 26], fill=full("f6e8c4"))
    d.line([5, 5, 26, 5], fill=full("c8b083"))
    d.line([5, 6, 5, 26], fill=full("dcc89c"))
    d.line([6, 26, 26, 26], fill=full("fff6dc"))
    for x in (0, 25):
        for y in (0, 25):
            d.rectangle([x, y, x + 6, y + 6], fill=INK)
            d.rectangle([x + 1, y + 1, x + 5, y + 5], fill=full("e8b040"))
            d.line([x + 1, y + 1, x + 5, y + 1], fill=full("ffe890"))
            d.rectangle([x + 3, y + 3, x + 4, y + 4], fill=full("8a5a1c"))
    return img.resize((96, 96), Image.NEAREST)

def compass(land):
    """Une rose des vents, gravee dans la mer."""
    d = ImageDraw.Draw(land)
    x, y = 762, 592
    for k in range(8):
        a, r = math.tau * k / 8, 20 if k % 2 == 0 else 11
        tip = (x + r * math.cos(a), y + r * 0.62 * math.sin(a))
        for side, color in ((-1, "8fd4f0"), (1, "1f6ca8")):
            b = a + side * math.pi / 8
            d.polygon([(x, y), tip, (x + 6 * math.cos(b), y + 4 * math.sin(b))], fill=full(color))
    d.ellipse([x - 25, y - 16, x + 25, y + 16], outline=full("5fb8e4"))

def save_trails(key, stops, bends):
    trails = json.load(open(FILE)) if os.path.exists(FILE) else {}
    trails[key] = {"places": stops, "bends": bends}
    text = ",\n".join(f'  "{k}": {json.dumps(v)}' for k, v in sorted(trails.items()))
    open(FILE, "w").write("{\n" + text + "\n}\n")

if __name__ == "__main__":
    os.makedirs("assets/map", exist_ok=True)
    save_trails("adventure", [s[:2] for s in STOPS], BENDS)
    m = build()
    paint_sea(m)
    bridge_sides(m, m.deck, m.high, "b07a48", "6e4630", "1f6ca8")
    m.cast()
    land = m.render()
    compass(land)
    land.convert("RGB").save("assets/map/land.png", optimize=True)
    if "--quick" not in os.sys.argv:  # sinon, seulement les iles
        sheet([sea_frame(m, i / SEA_FRAMES) for i in range(SEA_FRAMES)], 4).save("assets/map/sea.png", optimize=True)
        frames = [life(n, i / LIFE_FRAMES) for n in range(len(LIVES)) for i in range(LIFE_FRAMES)]
        sheet(frames, LIFE_FRAMES).save("assets/map/life.png", optimize=True)
        looks = ["8a8698", "ee4a38", "ffcc30"]
        sheet([node(look, boss) for boss in (False, True) for look in looks], 6).save("assets/map/nodes.png")
        cloud().save("assets/map/cloud.png")
        lock().save("assets/map/lock.png")
        sheet([puff(k) for k in range(3)], 3).save("assets/map/puff.png")
        sheet([bird(k) for k in range(4)], 4).save("assets/map/birds.png")
        pips().save("assets/map/pips.png")
        marker().save("assets/map/marker.png")
        card().save("assets/map/card.png")
    print("Carte dans assets/map/")
