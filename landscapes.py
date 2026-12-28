"""Les paysages des niveaux, en relief, comme sur la carte (pip install pillow
numpy). Chaque monde a trois plans qui se repetent : `far`, `mid` et `near`.
Ceux de LIT ont aussi des lumieres : leur milieu est dessine deux fois, allume
et eteint, et ce qui change va dans `glow`. Voir relief.py, et generate_depth.py
qui range les images."""
import math
import random
import numpy as np
from PIL import Image, ImageDraw
from generate_map import (Sea, bare_tree, cactus, canvas, cherry, chest, crystal, full, grave, lollipop,
                          palm, pine, pyramid, rocket, tree, windows)
from relief import INK, Relief, ball, rgb, shade

W, H, SIDE, DEPTH = 512, 240, 128, 400
WIDE = W + 2 * SIDE

def around(seed, scale):
    """Du bruit qui se raccorde avec lui-meme."""
    rng = np.random.default_rng(seed)
    small = rng.random((DEPTH // scale + 3, W // scale))
    small = Image.fromarray((np.tile(small, (1, 3)) * 255).astype("uint8"))
    big = np.asarray(small.resize((3 * W, small.height * scale), Image.BICUBIC), float)
    return big[:DEPTH, W - SIDE:2 * W + SIDE] / 127.5 - 1

class Land(Sea):
    """Un paysage qui se repete : tout ce qui sort a droite revient a gauche."""
    def __init__(self, edge, top, spots, side):
        """`edge` : le bord du fond, colonne par colonne."""
        Relief.__init__(self, WIDE, H, DEPTH, sea=False)
        self.X -= SIDE
        self.speck, self.rough = around(3, 4), around(9, 8)
        here = self.Y >= edge(self.X)
        paint = np.where((self.speck > 0.38)[..., None], np.array(rgb(spots), float), np.array(rgb(top), float))
        self.put(here, 0, paint, side)

    def height(self, x, y):
        return super().height(min(max(x + SIDE, 0), WIDE - 1), y)

    def everywhere(self, draw, x, *rest):
        for shift in (-W, 0, W):
            if -SIDE <= x + shift < W + SIDE:
                draw(x + shift, *rest)

    def rise(self, x, y, rx, ry, h, top, side, step=5, power=0.5, rough=0.0):
        # Un rien plus bas : sinon son milieu fait une marche a lui seul.
        self.everywhere(lambda x: self.hill(x, y, rx, ry, h - 0.01, top, side, step, power, rough, 0), x)

    def stand(self, out):
        # Les images debout sont rangees d'apres le bord gauche.
        self.boards = [(img, x + SIDE, y, z) for img, x, y, z in self.boards]
        super().stand(out)

    def plant(self, img, x, y, shadow=5):
        def one(x):
            if 0 <= x + SIDE < WIDE:
                self.board(img, x, y, shadow=shadow)
        self.everywhere(one, x)

    def peak(self, x, y, r, h, low, high=None, line=0.6, step=5, power=1.12, foot=None):
        """Un sommet en terrasses. `low`, `high` et `foot` : le dessus et la
        face, sous la ligne de neige, au-dessus, et tout en bas."""
        def one(x):
            far = np.hypot((self.X - x) / r, (self.Y - y) / (r * 0.5))
            up = h * (1 - far.clip(0, 1)) ** power * (1 + 0.2 * SOFT)
            up = np.floor(up / step) * step
            here = (far < 1) & (up > self.z)
            limit = h * line + 9 * np.sin(self.X * 2 * math.pi * 26 / W) + 5 * np.sin(self.X * 2 * math.pi * 59 / W)
            paint = [np.broadcast_to(np.array(rgb(c), float), self.top.shape) for c in low]
            for where, colors in ((up > limit, high), (up < 14, foot)):
                if colors:
                    paint = [np.where(where[..., None], np.array(rgb(c), float), p) for c, p in zip(colors, paint)]
            self.put(here, up, *paint)
        self.everywhere(one, x)

    def lake(self, x, y, rx, ry, water, light, shore=None, deep=3):
        """Un creux plein d'eau, ou de lave."""
        for shift in (-W, 0, W):
            far = np.hypot((self.X - x - shift) / rx, (self.Y - y) / ry) + 0.12 * self.rough
            if shore:
                self.put(far < 1.12, 0, *shore)
            shine = (self.Y + (self.X // 9) % 3) % 5 < 1
            paint = np.where(shine[..., None], np.array(rgb(light), float), np.array(rgb(water), float))
            self.put(far < 1, -deep, paint, water, flat=True)

    def picture(self, haze, strength, bottom=0.0, dark=True):
        """`haze` : la brume, de plus en plus epaisse vers le bas si `bottom`."""
        if not hasattr(self, "raw"):
            self.cast()
            self.raw = np.asarray(self.render()).astype(float)[:, SIDE:SIDE + W]
        a = self.raw.copy()
        rows = np.arange(H)[:, None, None]
        part = strength + bottom * ((rows - 120) / 90).clip(0, 1)
        a[..., :3] += (np.array(rgb(haze)) - a[..., :3]) * part
        if dark:  # visible dans les trous : s'assombrit vers le vide
            a[..., :3] += (np.array([16, 14, 30]) - a[..., :3]) * ((rows - 212) // 4 / 6).clip(0, 1)
        return Image.fromarray(a.round().astype("uint8"))

SOFT = around(12, 16)

def lit(draw, *haze):
    """Un plan, et ses lumieres a part. `draw(on)` dessine les deux."""
    on, off = draw(True), draw(False)
    plain = off.picture(*haze)
    glow = np.asarray(on.picture(haze[0], haze[1] * 0.3)).copy()
    glow[(on.raw == off.raw).all(-1)] = 0
    return plain, Image.fromarray(glow)

def wave(x, *terms):
    return sum(a * np.sin(2 * math.pi * n * x / W + p) for a, n, p in terms)

def meadow_far():
    m = Land(lambda x: 168 + wave(x, (4, 3, 0), (3, 7, 1)), "9cc890", "8cbc88", "7c94b0")
    for x, y, r, h in ((30, 196, 66, 112), (92, 190, 46, 70), (188, 198, 80, 140), (254, 190, 48, 78), (336, 197, 72, 122), (412, 192, 54, 88), (470, 200, 48, 72)):
        m.peak(x, y, r, h, ("93a8dc", "7289c8"), ("ffffff", "d6e4fa"), foot=("94c48c", "7289c8"))
    dice = random.Random(4)
    for _ in range(46):
        x, y = dice.randrange(W), dice.randrange(200, 226)
        if m.height(x, y) < 15:  # pas sur les rochers
            m.plant(pine(dice.randrange(12, 18), "5c9c84"), x, y, 3)
    return m.picture("bfe2f6", 0.32, 0.3)

def meadow_mid():
    m = Land(lambda x: 172 + wave(x, (4, 2, 1), (3, 5, 0)), "8ed66a", "7cc85e", "8c7452")
    # Un lac, dans un creux.
    m.lake(150, 193, 78, 11, "5cbcec", "a4e4fa", ("f0dca0", "c8a870"))
    top, side = "98de70", "6cb05a"
    for x, y, rx, ry, h in ((36, 206, 62, 24, 40), (300, 208, 80, 30, 58), (238, 198, 40, 16, 26), (398, 200, 52, 20, 30), (474, 206, 56, 20, 46)):
        m.rise(x, y, rx, ry, h, top, side, 6)
    # Le moulin, sur la plus haute colline.
    def mill(x, y):
        for k in range(8):
            m.drum(x, y, 9 - k * 0.5, 4, "f4ead0", "f4ead0", z0=56 + 4 * k)
        m.cone(x, y - 1, 5, 11, "e0603e", 88)
    m.everywhere(mill, 300, 210)
    def house(x, y, wide, roof):
        face = windows(wide, 13, "f6e6c0", ["8fe0ff"], (13, 20), (4, 4), off=0, door=(5, 8))
        m.box(x, y, wide, 12, 13, "f6e6c0", "f6e6c0", face)
        m.roof(x, y, wide, 12, 10, roof)
    for x, y, wide, roof in ((86, 207, 24, "e0603e"), (218, 208, 22, "5a8ad0"), (384, 212, 26, "e0603e"), (424, 214, 20, "d89a3c")):
        m.everywhere(house, x, y, wide, roof)
    dice = random.Random(8)
    for x, y in ((10, 206), (30, 198), (52, 208), (240, 200), (256, 206), (272, 216), (336, 212), (352, 216), (398, 200), (412, 206), (446, 214), (478, 204), (494, 210), (110, 210), (190, 212), (100, 180), (206, 182)):
        m.plant(tree(dice.randrange(6, 9), "4cae58") if dice.random() < 0.55 else pine(dice.randrange(17, 25), "3f9468"), x, y, 5)
    img = m.picture("b4e4dc", 0.32, 0.1)
    # Ses ailes.
    sails, d = canvas(46, 46)
    for k in range(4):
        a = math.tau * k / 4 + 0.5
        ux, uy, vx, vy = math.cos(a), math.sin(a), -math.sin(a), math.cos(a)
        at = lambda along, side: (23 + ux * along + vx * side, 23 + uy * along + vy * side)
        d.polygon([at(5, 0), at(21, 0), at(21, 5), at(5, 4)], fill=full("fffaf0"), outline=(120, 120, 140, 255))
        d.line([at(0, 0), at(21, 0)], fill=(110, 100, 110, 255), width=1)
    img.alpha_composite(sails, (300 - 23, 210 - 86 - 23))
    return img

def meadow_near():
    m = Land(lambda x: 207 + wave(x, (4, 2, 0), (2, 7, 1)), "72c862", "62b858", "7a6048")
    for x, y, rx, ry, h in ((70, 226, 64, 18, 20), (210, 228, 52, 16, 14), (340, 226, 70, 20, 24), (470, 228, 54, 16, 16)):
        m.rise(x, y, rx, ry, h, "80d468", "5a9a50", 5)
    dice = random.Random(21)
    x = 0
    while x < W - 12:
        y = dice.randrange(212, 232)
        kind = dice.random()
        if kind < 0.5:
            m.plant(pine(dice.randrange(34, 54), "2f8a5c"), x, y, 8)
        elif kind < 0.86:
            m.plant(tree(dice.randrange(12, 18), dice.choice(["3fa052", "4cae58"])), x, y, 9)
        else:
            m.plant(tree(6, "5cbc5c"), x, y, 4)
        # Des bosquets, et des trous pour voir le lac.
        x += dice.randrange(12, 26) if math.sin(x * 2 * math.pi * 3 / W + 1) > -0.35 else dice.randrange(44, 76)
    return m.picture("a0dcc0", 0.3, 0.14)

def mounds(m, spots, top, side, step=5, **how):
    for x, y, rx, ry, h in spots:
        m.rise(x, y, rx, ry, h, top, side, step, **how)

def spire(m, x, y, r, tall, color, z0):
    """Le toit pointu d'une tour ronde, sans deborder sur son mur."""
    m.cone(x, y, r - 1, tall, color, z0, 0.6 - 1.8 / r)

def scatter(m, seed, count, rows, draw, shadow=5, room=0):
    """Des images posees au hasard. `draw(dice)` dessine la suivante."""
    dice, last = random.Random(seed), []
    while len(last) < count:
        x, y = dice.randrange(W), dice.randrange(*rows)
        if all(min(abs(x - a), W - abs(x - a)) >= room for a in last):
            last.append(x)
            m.plant(draw(dice), x, y, shadow)

# --- La grotte de lave
def vault(draw):
    """Une voute : un sol dessine a l'envers, colle au plafond."""
    return draw.transpose(Image.FLIP_TOP_BOTTOM)

def cave_rocks(edge, spikes, colors, seed, haze, roof=False):
    top, spots, side = colors
    m = Land(edge, top, spots, side)
    dice = random.Random(seed)
    for x, h, r in spikes:
        m.peak(x + dice.randint(-6, 6), dice.randint(208, 224), r, h * dice.uniform(0.8, 1.1), (top, side), power=1.3, step=6)
    return m.picture(*haze, dark=not roof)

def cave_far():
    colors, haze = ("64548a", "594a7c", "463a68"), ("33284e", 0.45, 0.1)
    low = cave_rocks(lambda x: 176 + wave(x, (4, 3, 0), (3, 7, 1)), [(20, 60, 30), (84, 90, 34), (150, 46, 30), (214, 70, 34), (300, 100, 38), (372, 54, 32), (436, 82, 34), (490, 44, 26)], colors, 1, haze)
    high = cave_rocks(lambda x: 194 + wave(x, (5, 2, 0), (4, 5, 1)), [(48, 56, 28), (116, 84, 32), (182, 60, 26), (252, 92, 34), (338, 58, 30), (404, 80, 30), (470, 64, 28)], colors, 2, haze, True)
    low.alpha_composite(vault(high))
    return low

def cave_mid_on(on):
    m = Land(lambda x: 180 + wave(x, (4, 2, 1), (3, 5, 0)), "6c5c94", "605086", "4a3c6c")
    m.lake(80, 199, 60, 9, "f07c30" if on else "5c3a5c", "ffd060" if on else "74486a", ("56487c", "3c3058"))
    m.lake(384, 200, 74, 9, "f07c30" if on else "5c3a5c", "ffd060" if on else "74486a", ("56487c", "3c3058"))
    mounds(m, ((200, 208, 62, 24, 34), (290, 210, 48, 20, 22), (484, 208, 40, 18, 28)), "7464a0", "504274", 6)
    for x, y, r, h in ((168, 212, 28, 62), (246, 216, 24, 44), (332, 216, 26, 58), (474, 214, 26, 66), (22, 216, 26, 50)):
        m.peak(x, y, r, h, ("7464a0", "504274"), power=1.3, step=6)
    def pillar(x, y, r):  # jusqu'a la voute
        img, d = canvas(r * 2 + 2, 230)
        for v in range(230):
            for u in range(r * 2 + 2):
                strata = math.sin(v * 0.42 + 1.4 * math.sin(u * 0.35))
                level = round(((u - r) / r * -1.5 - 0.1) * 2) / 2 + (0.7 if strata > 0.75 else -0.7 if strata < -0.6 else 0)
                d.point((u, v), fill=shade("5e508a", level) + (255,))
        m.peak(x, y, r * 2.4, 34, ("7464a0", "504274"), power=1.1)
        m.drum(x, y, r, 230, "7464a0", "54467a", img, z0=0)
    m.everywhere(pillar, 122, 212, 13)
    m.everywhere(pillar, 428, 216, 16)
    for x, y, tall, hue in ((52, 220, 22, 0), (200, 214, 30, 1), (212, 220, 18, 1), (272, 218, 20, 0), (296, 212, 28, 0), (352, 222, 18, 1), (490, 214, 26, 0), (150, 224, 16, 1)):
        color = ("8fd0ff", "c890ff")[hue] if on else ("4a7aa4", "6e52a0")[hue]
        m.plant(crystal(color, tall), x, y, 4)
    return m

def cave_mid():
    img, glow = lit(cave_mid_on, "2c2244", 0.36, 0.1)
    high = cave_rocks(lambda x: 206 + wave(x, (5, 2, 2), (3, 7, 1)), [(30, 60, 30), (92, 92, 36), (186, 50, 30), (258, 74, 32), (326, 96, 34), (386, 50, 26), (476, 84, 34)], ("6c5c94", "605086", "463868"), 4, ("2c2244", 0.36), True)
    img.alpha_composite(vault(high))
    return img, glow

def cave_near():
    colors, haze = ("4c3e70", "443766", "332850"), ("1c1530", 0.4)
    low = cave_rocks(lambda x: 210 + wave(x, (4, 2, 0), (2, 7, 1)), [(36, 40, 34), (130, 26, 40), (236, 48, 36), (330, 24, 44), (430, 44, 38)], colors, 5, haze)
    high = cave_rocks(lambda x: 222 + wave(x, (4, 3, 2), (2, 7, 1)), [(70, 58, 36), (168, 34, 30), (270, 66, 40), (370, 36, 34), (476, 56, 36)], colors, 6, haze, True)
    low.alpha_composite(vault(high))
    return low

# --- Le desert
def desert_far():
    m = Land(lambda x: 176 + wave(x, (4, 2, 1), (3, 5, 0)), "f4cc88", "eabd78", "d09a5c")
    for x, y, rx, ry, h in ((46, 194, 46, 16, 52), (84, 200, 26, 11, 30), (196, 192, 32, 13, 68), (330, 196, 52, 17, 58), (380, 202, 28, 11, 32), (446, 194, 30, 13, 76)):
        m.rise(x, y, rx, ry, h, "f0a870", "d08050", 9, power=0.14, rough=0.08)
    mounds(m, ((130, 214, 70, 20, 16), (264, 216, 64, 18, 14), (490, 216, 60, 18, 16)), "f8d898", "dcae6c", 4)
    return m.picture("ffdca4", 0.42, 0.25)

def desert_mid():
    m = Land(lambda x: 178 + wave(x, (4, 3, 1), (2, 7, 0)), "f6d490", "eac27c", "cc985c")
    m.everywhere(lambda x: pyramid(m, x, 206, 74, 100), 120)
    m.everywhere(lambda x: pyramid(m, x, 212, 44, 56), 208)
    m.everywhere(lambda x: pyramid(m, x, 208, 58, 78), 392)
    m.lake(300, 206, 46, 8, "5cc4d8", "b0ecf0", ("c8d080", "b09858"))
    mounds(m, ((40, 220, 60, 18, 18), (340, 226, 60, 16, 14), (470, 220, 56, 18, 20)), "fce0a0", "dcae6c", 4)
    def obelisk(x, y):
        m.box(x, y, 9, 6, 42, "ffe8a8", "d8a868")
        m.cone(x, y - 3, 3.4, 9, "ffe070", 42)
    m.everywhere(obelisk, 252, 218)
    m.everywhere(obelisk, 478, 224)
    for x, y, lean, tall in ((268, 210, -7, 30), (330, 212, 8, 34), (346, 204, 6, 24), (286, 222, 6, 26)):
        m.plant(palm(lean, tall), x, y, 6)
    return m.picture("ffdca4", 0.27, 0.1)

def column(tall, color="f4dca4", broken=False):
    """Une colonne cannelee."""
    img, d = canvas(17, tall)
    for x in range(3, 14):
        d.line([x, 4, x, tall - 4], fill=shade(color, (1, 1, 0, 0.5, 0, 0, -0.5, 0, -1, -1.5, -2)[x - 3]) + (255,))
    for y in (() if broken else (0,)) + (tall - 4,):
        d.rectangle([1, y, 15, y + 3], fill=full(color), outline=INK)
    if broken:
        d.polygon([(2, 0), (15, 0), (15, 9), (10, 4), (7, 8), (2, 3)], fill=(0, 0, 0, 0))
    d.line([2, 4, 2, tall - 4], fill=INK)
    d.line([14, 9 if broken else 4, 14, tall - 4], fill=INK)
    return img

def desert_near():
    m = Land(lambda x: 206 + wave(x, (4, 2, 0), (2, 5, 1)), "f8d894", "eec682", "cc985c")
    mounds(m, ((60, 230, 74, 20, 26), (190, 232, 60, 16, 14), (320, 230, 78, 20, 28), (456, 232, 60, 16, 16)), "fce0a0", "dcae6c", 4)
    for x, y, tall, broken in ((38, 226, 44, False), (62, 230, 26, True), (318, 226, 38, True), (342, 230, 46, False)):
        m.plant(column(tall, "f4dca4", broken), x, y, 7)
    scatter(m, 5, 7, (218, 234), lambda dice: cactus(dice.randrange(18, 34)), 6, 40)
    return m.picture("f8d8a0", 0.3, 0.12)

# --- Le pic gele
def ice_far():
    m = Land(lambda x: 170 + wave(x, (4, 3, 0), (3, 7, 1)), "e4f0fc", "d4e6f8", "8cb4dc")
    for x, y, r, h in ((40, 196, 70, 128), (118, 192, 54, 84), (206, 198, 84, 152), (290, 192, 52, 90), (372, 197, 78, 136), (450, 194, 58, 100)):
        m.peak(x, y, r, h, ("9cc0e6", "6f9acb"), ("ffffff", "cfe2f8"), 0.45, foot=("e4f0fc", "8cb4dc"))
    return m.picture("b8dcf4", 0.36, 0.3)

def igloo():
    img, d = canvas(47, 26)
    d.pieslice([0, 0, 40, 50], 180, 360, fill=full("eef6ff"), outline=INK)
    for x in range(1, 40):
        for y in range(1, 26):
            if math.hypot((x - 20) / 19, (y - 25) / 24) < 1:
                lit = 1 if x + y < 22 else 0 if x < 26 else -1
                joint = y % 6 == 0 or (x + y // 6 * 5) % 10 == 0
                d.point((x, y), fill=shade("c4dcf2" if joint else "eef6ff", lit) + (255,))
    d.pieslice([26, 10, 46, 42], 180, 360, fill=full("d4e6f8"), outline=INK)
    d.pieslice([31, 14, 43, 40], 180, 360, fill=full("34507c"))
    return img

def ice_mid():
    m = Land(lambda x: 176 + wave(x, (4, 2, 1), (3, 5, 0)), "f2f8ff", "e0eefc", "94bce0")
    m.lake(176, 200, 74, 11, "84c8ee", "e4f8ff", ("ffffff", "b4d4f0"), 2)
    mounds(m, ((40, 210, 70, 26, 48), (300, 212, 80, 28, 56), (396, 208, 50, 20, 30), (478, 212, 54, 20, 38)), "ffffff", "a8caea", 7)
    for x, y, r, h in ((78, 214, 26, 46), (262, 216, 24, 40), (430, 216, 28, 54)):  # des aiguilles de glace
        m.peak(x, y, r, h, ("c4ecff", "7cbce8"), power=1.2, step=8)
    m.plant(igloo(), 214, 220, 12)
    m.plant(igloo(), 364, 224, 12)
    scatter(m, 3, 18, (204, 224), lambda dice: pine(dice.randrange(18, 30), "4f8f9c", True), 5, 13)
    return m.picture("cce6f8", 0.3, 0.12)

def ice_near():
    m = Land(lambda x: 207 + wave(x, (4, 2, 2), (2, 5, 0)), "ffffff", "eaf4ff", "94bce0")
    mounds(m, ((70, 230, 70, 18, 22), (236, 232, 60, 16, 14), (380, 230, 76, 20, 26)), "ffffff", "b4d4f0", 5)
    dice, x = random.Random(21), 6
    while x < W - 12:
        m.plant(pine(dice.randrange(34, 58), "3f8490", True), x, dice.randrange(214, 232), 8)
        x += dice.randrange(16, 30) if math.sin(x * 2 * math.pi * 3 / W + 1) > -0.3 else dice.randrange(50, 80)
    return m.picture("b4d8ec", 0.28, 0.14)

# --- Le bois hante
def twisted(tall, seed, ink="2c2140", light="54436c"):
    """Un grand arbre mort."""
    img, d = canvas(tall + 21, tall + 3)
    dice = random.Random(seed)
    def branch(x, y, angle, long, width):
        for k in range(round(long)):
            x, y = x + math.cos(angle), y + math.sin(angle)
            angle += dice.uniform(-0.09, 0.09)
            now = max(1, round(width * (1 - k / long)))
            d.line([x - now // 2, y, x - now // 2 + now - 1, y], fill=full(ink))
            if now > 2:
                d.point((x - now // 2, y), fill=full(light))
            if long > 8 and k in (round(long * 0.45), round(long * 0.66), round(long * 0.86)):
                side = 1 if dice.random() < 0.5 else -1
                branch(x, y, angle + side * dice.uniform(0.6, 1.1), long * dice.uniform(0.36, 0.52), max(1, width * 0.5))
    branch(img.width // 2, tall + 2, -math.pi / 2 + dice.uniform(-0.1, 0.1), tall * 0.82, max(3, tall // 9))
    return img

def haunted_far():
    m = Land(lambda x: 170 + wave(x, (5, 3, 0), (3, 7, 1)), "5e5486", "544a7a", "3e3260")
    mounds(m, ((50, 200, 70, 26, 56), (170, 204, 60, 22, 34), (276, 202, 80, 28, 70), (390, 204, 62, 24, 44), (474, 200, 50, 20, 60)), "6a6094", "443868", 8)
    dice = random.Random(6)
    for x in range(6, W, 17):
        m.plant(bare_tree(dice.randrange(18, 30)) if dice.random() < 0.6 else pine(dice.randrange(18, 28), "4a4478"), x, dice.randrange(196, 220), 4)
    return m.picture("4a3c70", 0.45, 0.2)

def haunted_mid_on(on):
    m = Land(lambda x: 180 + wave(x, (4, 3, 0), (3, 7, 1)), "647458", "586850", "44365a")
    mounds(m, ((150, 212, 84, 30, 34), (330, 216, 60, 20, 20), (456, 214, 66, 22, 28), (30, 218, 40, 16, 14)), "72845e", "4c3e62", 7)
    wall, roof = "6e5a88", "443460"
    light = ["ffd24a", "ffb030"] if on else ["4a3a64"]
    def manor(x, y):
        m.box(x, y - 4, 56, 18, 34, wall, wall, windows(56, 34, wall, light, (10, 13), (4, 7), 3, 0.35, door=(11, 15)))
        m.roof(x, y - 4, 56, 18, 18, roof)
        for dx, tall in ((-30, 52), (31, 66), (4, 58)):
            back = y - 3 - 9 * (dx == 4)
            z = m.box(x + dx, back, 17, 13, tall, wall, wall, windows(17, tall, wall, light, (9, 14), (4, 7), 5 + tall, 0.2))
            m.cone(x + dx, back - 6, 8, 28, roof, z, 0.6)
    m.everywhere(manor, 150, 210)
    def chapel(x, y):
        m.box(x, y, 24, 16, 20, wall, wall, windows(24, 20, wall, light, (9, 12), (4, 7), 2, 0, door=(7, 9)))
        m.roof(x, y, 24, 16, 13, roof)
        m.cone(x, y - 8, 6, 24, roof, m.height(x, y - 8) - 3)
    m.everywhere(chapel, 440, 214)
    for k, (x, y) in enumerate(((60, 214), (232, 212), (300, 216), (372, 214), (496, 216))):
        m.plant(twisted(50 + 7 * (k * 3 % 4), 20 + k), x, y, 8)
    scatter(m, 4, 16, (214, 232), lambda dice: grave(dice.random() < 0.45), 3, 12)
    return m

def haunted_mid():
    return lit(haunted_mid_on, "4a3c6c", 0.32, 0.12)

def haunted_near():
    m = Land(lambda x: 208 + wave(x, (3, 2, 0), (2, 7, 1)), "465240", "3e4a3a", "2c2240")
    mounds(m, ((50, 230, 60, 16, 16), (250, 232, 70, 18, 20), (420, 230, 60, 16, 16)), "4e5c44", "30263f", 5)
    for k, x in enumerate((36, 116, 246, 322, 410, 478)):
        m.plant(twisted(74 + 8 * (k * 3 % 4), 40 + k, "1c1530", "3c3054"), x, 222 + k % 3 * 4, 9)
    fence, d = canvas(9, 17)  # une grille de fer
    d.line([4, 0, 4, 16], fill=INK)
    d.line([0, 5, 8, 5], fill=INK)
    d.line([0, 13, 8, 13], fill=INK)
    d.point((3, 1), fill=full("54486c"))
    for x in range(0, W, 8):
        if math.sin(x * 2 * math.pi * 2 / W + 2) > -0.1:
            m.plant(fence, x, 218, 0)
    return m.picture("2a2040", 0.34)

# --- Le royaume des nuages
PUFF = "ffffff", "c4d8f4"
def cumulus(m, x, y, r, h):
    """Un tas de boules de nuage."""
    for dx, dy, part, up in ((-0.8, 0, 0.6, 0.5), (0.8, 0, 0.62, 0.55), (0, -3, 0.95, 1), (-0.35, 4, 0.55, 0.45), (0.45, 5, 0.5, 0.4)):
        m.rise(x + dx * r, y + dy, r * part, r * part * 0.5, h * up, *PUFF, 6)

def clouds_far():
    m = Land(lambda x: 168 + wave(x, (4, 3, 0), (3, 7, 1)), *PUFF[:1], "f0f6ff", PUFF[1])
    for x, y, r, h in ((60, 200, 52, 84), (150, 204, 40, 44), (246, 200, 46, 66), (356, 198, 60, 104), (446, 206, 44, 50), (500, 200, 36, 64)):
        cumulus(m, x, y, r, h)
    return m.picture("b4d6f8", 0.42, 0.1)

def clouds_mid():
    m = Land(lambda x: 182 + wave(x, (4, 2, 1), (3, 5, 0)), *PUFF[:1], "f0f6ff", PUFF[1])
    for x, y, r, h in ((40, 212, 44, 34), (150, 216, 40, 28), (400, 212, 50, 40), (476, 216, 40, 26)):
        cumulus(m, x, y, r, h)
    m.rise(284, 212, 70, 26, 22, *PUFF, 6)
    wall, roof = "fff4e4", "84b0f0"
    face = lambda w, h, seed: windows(w, h, wall, ["8ca8dc"], (9, 13), (3, 6), seed, 0)
    def palace(x, y):
        for dx, dy, w, h, cap in ((0, -24, 24, 78, 28), (-24, -20, 17, 56, 20), (24, -20, 17, 60, 20)):
            m.drum(x + dx, y + dy, w // 2, h, wall, wall, face(w + 2, h, h), 0.6, 20)
            spire(m, x + dx, y + dy, w // 2, cap, roof, 20 + h)
        m.box(x, y, 66, 14, 26, "ffe9a8", wall, windows(66, 26, wall, ["8ca8dc"], (10, 13), (4, 7), 3, 0, door=(13, 16)))
        for k in range(9):  # les creneaux
            here = (np.abs(m.X - (x - 30 + 7.5 * k)) < 2) & (m.Y <= y) & (m.Y > y - 3)
            m.z[here] += 5
        for dx in (-37, 37):
            m.drum(x + dx, y, 7, 36, wall, wall, face(16, 36, 4), 0.6, 18)
            spire(m, x + dx, y, 7, 17, "f8a8c8", 54)
    m.everywhere(palace, 284, 216)
    img = m.picture("c4e0fa", 0.2, 0.1)
    # L'arc-en-ciel passe derriere.
    bow = Image.new("RGBA", img.size)
    for x in range(W):
        for y in range(70, 230):
            far = math.hypot(x - 110, (y - 206) * 0.95)
            if 90 < far < 111:
                bow.putpixel((x, y), rgb(("ff9cb0", "ffc890", "fff0a0", "b0ecb0", "a0d0ff", "ccb0f8", "ccb0f8")[int((111 - far) / 3)]) + (150,))
    bow.alpha_composite(img)
    return bow

def clouds_near():
    m = Land(lambda x: 210 + wave(x, (3, 2, 0), (2, 5, 1)), "ffffff", "f6f2ff", "cbbcec")
    for x, y, r, h in ((30, 230, 36, 22), (110, 234, 44, 30), (208, 232, 38, 16), (290, 232, 48, 32), (384, 234, 38, 18), (460, 232, 46, 28)):
        for dx, part, up in ((-0.8, 0.6, 0.5), (0.8, 0.62, 0.55), (0, 0.95, 1)):
            m.rise(x + dx * r, y, r * part, r * part * 0.45, h * up, "ffffff", "d4c8f0", 6)
    return m.picture("e8e4fc", 0.2)

# --- L'usine infernale
def chimney(m, x, y, r, tall, z0=None):
    img, d = canvas(r * 2 + 2, tall)
    for v in range(tall):
        for u in range(r * 2 + 2):
            brick = "e8c84a" if 4 < v < 11 else "7c4438" if v % 4 == 0 or (u + v // 4 * 3) % 6 == 0 else "a05c4c"
            d.point((u, v), fill=shade(brick, round((u - r) / r * -3) / 2) + (255,))
    m.drum(x, y, r, tall, "2c2430", "985444", img, 0.6, z0)

def factory_far():
    m = Land(lambda x: 176, "6c7080", "636776", "464a58")
    dice, x = random.Random(2), 0
    while x < W:
        w, h = dice.randint(26, 46), dice.randint(30, 72)
        wall = dice.choice(("747a8c", "6a7082", "7c7c88"))
        if x + w < W - 4:
            m.everywhere(lambda x, w=w, h=h, wall=wall: m.box(x + w // 2, 196, w, 16, h, "8a90a2", wall, windows(w, h, wall, ["4c5264"], (8, 10), (4, 4), h, 0.2)), x)
        x += w + dice.randint(0, 10)
    for x, r, tall in ((58, 8, 124), (84, 7, 102), (226, 9, 134), (392, 7, 108), (420, 9, 138), (486, 7, 92)):
        m.everywhere(lambda x: chimney(m, x, 204, r, tall, 0), x)
    img = m.picture("5a5450", 0.45, 0.15)
    smoke = Image.new("RGBA", img.size)
    for x, tall in ((58, 124), (226, 134), (420, 138), (392, 108)):
        for k in range(4):
            puff, _ = canvas(40, 40)
            ball(puff, 20, 20, 6 + 3 * k, "a09a98", None)
            puff.putalpha(puff.getchannel("A").point(lambda a: a * (150 - 28 * k) // 255))
            smoke.alpha_composite(puff, ((x + 8 * k - 20) % (W - 40), max(0, 204 - tall - 26 - 10 * k)))
    smoke.alpha_composite(img)
    return smoke

def factory_mid_on(on):
    m = Land(lambda x: 184, "646a7a", "5a6070", "3c4250")
    light = ["ffb030", "ffd860"] if on else ["3a4050"]
    def hall(x, y, w, h):
        wall = "5c6478"
        face = windows(w, h, wall, light, (9, 12), (5, 6), w + h, 0.35, door=(12, 14))
        ImageDraw.Draw(face).line([0, h - 2, w, h - 2], fill=full("c8a430"), width=2)
        m.box(x, y, w, 20, h, "4c5266", wall, face)
        for k in range(w // 15):  # un toit en dents de scie
            left = x - w // 2 + k * 15
            here = (m.X >= left) & (m.X < left + 14) & (m.Y < y) & (m.Y > y - 20)
            m.put(here, h + 11 * (1 - (m.X - left) / 14), "7c869e", "434a5e", True)
    for x, y, w, h in ((50, 212, 78, 40), (180, 210, 60, 58), (316, 212, 92, 36), (446, 210, 62, 52)):
        m.everywhere(hall, x, y, w, h)
    def tank(x, y, r, tall):
        m.drum(x, y, r, tall, "a4adc0", "7c8498", flat=0.6, z0=0)
        m.drum(x, y, r * 0.7, 4, "b8c0d2", "8d95a8", flat=0.6, z0=tall)
    for x, y, r, tall in ((116, 214, 15, 34), (246, 214, 18, 44), (394, 216, 14, 30), (498, 216, 12, 38)):
        m.everywhere(tank, x, y, r, tall)
    def lamp():
        img, d = canvas(7, 40)
        d.line([3, 4, 3, 39], fill=INK, width=1)
        d.line([2, 6, 2, 39], fill=full("7c8498"))
        d.rectangle([1, 0, 5, 4], fill=full("ff5040" if on else "5c2c34"), outline=INK)
        return img
    for x in (142, 278, 416):
        m.plant(lamp(), x, 222, 3)
    return m

def factory_mid():
    return lit(factory_mid_on, "3c3e48", 0.34, 0.1)

def factory_near():
    m = Land(lambda x: 210, "4c5262", "464c5b", "2c303c")
    def pipe(x0, x1, y, z):  # un gros tuyau couche, sur ses pieds
        here = (m.X >= x0) & (m.X < x1) & (np.abs(m.Y - y) < 5)
        band = ((m.X - x0) % 26 < 4)[..., None]
        z = np.where(here, z + 5 * np.sqrt(1 - (np.abs(m.Y - y) / 5).clip(0, 1) ** 2), 0)
        top = np.where(band, np.array(rgb("8a90a4"), float), np.array(rgb("5e6678"), float))
        side = np.where(band, np.array(rgb("5c6274"), float), np.array(rgb("3e4454"), float))
        m.put(here, z, top, side, True)
    def silo(x, y, r, tall):
        m.drum(x, y, r, tall, "6c7488", "545c70", flat=0.6, z0=0)
        spire(m, x, y, r, 8, "7c8498", tall)
    pipe(84, 208, 222, 12)
    pipe(300, 420, 222, 18)
    for x, y, r, tall in ((60, 222, 17, 46), (228, 222, 15, 58), (262, 226, 11, 34), (440, 222, 18, 50)):
        m.everywhere(silo, x, y, r, tall)
    for x, y, size in ((130, 230, 14), (146, 232, 11), (350, 230, 15), (482, 230, 14), (18, 232, 12)):
        m.everywhere(lambda x: m.box(x, y, size, 9, size - 2, "94643c", "744a30"), x)
    return m.picture("24262f", 0.34)

# --- La lune
def crater(m, x, y, r, deep, rim="d8dcea", hole="8a8fa8"):
    def one(x):
        far = np.hypot((m.X - x) / r, (m.Y - y) / (r * 0.5))
        m.put((far < 1.25) & m.land, 3, rim, "8a8fa8")
        m.put(far < 1, 3 - deep * (1 - far ** 2 * 0.6), hole, "767b94")
    m.everywhere(one, x)

def space_far():
    m = Land(lambda x: 172 + wave(x, (4, 3, 0), (3, 7, 1)), "8c90b0", "8286a6", "5c6088")
    for x, y, r, h in ((30, 194, 56, 76), (104, 196, 64, 104), (180, 192, 46, 58), (262, 197, 72, 118), (344, 192, 52, 70), (418, 196, 62, 96), (482, 192, 44, 60)):
        m.peak(x, y, r, h, ("8c92b8", "5c6290"), ("c4c8e0", "888eb8"), 0.62, power=1.3)
    for x, y, r in ((150, 210, 20), (320, 212, 24), (456, 214, 16)):
        crater(m, x, y, r, 6, "a8acc8", "646a90")
    return m.picture("34386a", 0.42, 0.12)

def dome(r, on):
    """Une base sous sa bulle."""
    img, d = canvas(r * 2 + 3, r + 9)
    x0 = r + 1
    for x in range(img.width):
        for y in range(r + 2):
            u, v = (x - x0) / r, (y - r - 1) / r
            far = math.hypot(u, v)
            if far <= 1:
                color = INK if far > 0.95 else rgb("d4f4ff") if math.hypot(u + 0.42, v + 0.52) < 0.16 else shade("4a84b8", 1 if u + v < -0.7 else 0 if u < 0.35 else -1)
                img.putpixel((x, y), color + (255,))
    for x in range(-r + 5, r - 6, 8):
        d.rectangle([x0 + x, r - 7, x0 + x + 4, r + 1], fill=full("5c6490"))
        d.rectangle([x0 + x + 1, r - 5, x0 + x + 3, r - 3], fill=full("ffe48c" if on else "3c4468"))
    d.rectangle([0, r + 1, img.width - 1, r + 8], fill=full("a8aecc"), outline=INK)
    d.line([1, r + 2, img.width - 2, r + 2], fill=full("dce0f0"))
    return img

def space_mid_on(on):
    m = Land(lambda x: 182 + wave(x, (4, 2, 0), (3, 5, 2)), "a8acc6", "9a9eba", "646a8c")
    mounds(m, ((40, 214, 56, 20, 24), (300, 216, 70, 22, 26), (470, 214, 50, 18, 20)), "b4b8d0", "70769a", 6)
    for x, y, r, deep in ((190, 206, 26, 9), (396, 206, 30, 10), (270, 226, 16, 6), (88, 226, 18, 6)):
        crater(m, x, y, r, deep, "c4c8de", "727898")
    for x, y, r in ((106, 210, 22), (142, 216, 14), (340, 212, 26)):
        m.plant(dome(r, on), x, y, r * 0.7)
    m.plant(rocket(), 230, 216, 9)
    dish, d = canvas(21, 44)
    for y in range(12, 44):
        d.point([(10 - (y % 6 < 3) * 2, y), (12 + (y % 6 < 3) * 2 - 2, y)], fill=full("c0c6de"))
    d.line([8, 14, 8, 43], fill=INK)
    d.line([13, 14, 13, 43], fill=INK)
    ball(dish, 10, 9, 8, "ccd2e8")
    d.ellipse([7, 5, 17, 13], fill=full("7c84ac"))
    d.rectangle([13, 5, 15, 7], fill=full("ff6060" if on else "6c3c50"))
    m.plant(dish, 172, 218, 4)
    m.plant(dish, 440, 216, 4)
    return m

def space_mid():
    return lit(space_mid_on, "2c3060", 0.28, 0.08)

def space_near():
    m = Land(lambda x: 208 + wave(x, (3, 2, 2), (2, 5, 0)), "9498b2", "888ca8", "545a78")
    mounds(m, ((70, 230, 60, 16, 18), (350, 230, 70, 18, 20)), "a0a4be", "5c6282", 5)
    for x, y, r, deep in ((26, 224, 15, 6), (160, 226, 24, 9), (252, 224, 18, 7), (438, 226, 26, 9)):
        crater(m, x, y, r, deep, "b0b4cc", "5c6082")
    for x, y, r, h in ((108, 228, 14, 20), (210, 230, 16, 26), (300, 230, 14, 18), (396, 230, 13, 22), (488, 230, 16, 24)):
        m.peak(x, y, r, h, ("a0a4be", "5c6282"), power=0.7, step=6)
    return m.picture("2c2e54", 0.3)

# --- Le pays des bonbons
def frosting(m, x, y, r, h, scoop, sauce):
    """Une boule de glace, et le coulis qui degouline."""
    m.rise(x, y, r, r * 0.5, h, scoop, scoop, 4)
    def drip(x):
        far = np.hypot((m.X - x) / r, (m.Y - y) / (r * 0.5))
        line = h * (0.62 + 0.13 * np.sin((m.X - x) * 9 / r) + 0.08 * np.sin((m.X - x) * 21 / r))
        here = (far < 1) & (m.z > line)
        m.top[here], m.side[here] = rgb(sauce), rgb(sauce)
    m.everywhere(drip, x)

def candy_far():
    m = Land(lambda x: 174 + wave(x, (4, 3, 0), (3, 7, 2)), "ffd4e8", "ffc4de", "e890b8")
    for x, y, r, h, scoop, sauce in ((46, 200, 54, 86, "ffd0e4", "e87cac"), (152, 202, 64, 112, "fff0d0", "b87858"), (256, 200, 50, 80, "dcd0ff", "a48ae8"), (350, 202, 66, 116, "ffd0e4", "e87cac"), (456, 200, 56, 94, "ccf2e6", "70c8b4")):
        frosting(m, x, y, r, h, scoop, sauce)
        dot, _ = canvas(17, 17)
        ball(dot, 8, 8, 7, "e8506c")
        m.everywhere(lambda x: 0 <= x + SIDE < WIDE and m.board(dot, x, y, lift=-3, shadow=0), x)
    return m.picture("ffd8ea", 0.38, 0.2)

def cupcake(tall, cream="ffd0e4", cup="78c4ec"):
    img, d = canvas(tall + 5, tall + 8)
    x0, low = img.width // 2, img.height - 1
    for y in range(tall // 2):
        half = round(tall * 0.3 + y * 0.14)
        for x in range(-half, half + 1):
            level = (0.8 if x % 4 < 2 else -0.6) - x / half
            d.point((x0 + x, low - y), fill=shade(cup, round(level * 2) / 2) + (255,))
        d.point([(x0 - half - 1, low - y), (x0 + half + 1, low - y)], fill=INK)
    for k, r in enumerate((0.46, 0.34, 0.2)):
        ball(img, x0, low - tall * (0.55 + 0.2 * k), tall * r, cream, squash=0.6)
    ball(img, x0, low - tall * 1.05, 3.4, "f04468")
    return img

def candy_mid():
    m = Land(lambda x: 180 + wave(x, (4, 2, 2), (3, 5, 0)), "ffeaf4", "ffdcec", "e088b4")
    mounds(m, ((40, 212, 64, 24, 30), (170, 216, 56, 20, 18), (296, 212, 74, 26, 36), (436, 214, 64, 22, 28)), "ffffff", "f0a0c8", 6)
    def cake(x, y):
        z = 32
        for r, h, body, cream in ((34, 20, "ffdca0", "ff8ec0"), (25, 18, "ff9cc8", "fff6fc"), (15, 16, "a8e4f4", "ffffff")):
            img, d = canvas(r * 2 + 2, h)
            for u in range(r * 2 + 2):
                turn = round(((u - r) / r * -1.5 - 0.2) * 2) / 2
                for v in range(h):
                    color = cream if v < 4 + 3 * abs(math.sin(u * 0.42)) else body
                    d.point((u, v), fill=shade(color, turn - (v > h - 4) * 0.7) + (255,))
            m.drum(x, y, r, h, cream, body, img, 0.55, z)
            z += h
        if 0 <= x + SIDE < WIDE:
            m.board(cherry(), x, y + 2, shadow=0)
    m.everywhere(cake, 296, 212)
    def house(x, y, w, h):
        face = windows(w, h, "d49060", ["fff0a8"], (w - 12, 30), (6, 6), 1, 0, door=(9, 13))
        d = ImageDraw.Draw(face)
        for u in range(0, w):
            d.line([u, 0, u, 1 + 2 * abs(math.sin(u * 0.8))], fill=full("ffffff"))
        m.box(x, y, w, 18, h, "d49060", "d49060", face)
        m.roof(x, y, w, 18, 17, "f078a8")
    m.everywhere(house, 94, 216, 34, 22)
    m.everywhere(house, 196, 218, 30, 20)
    m.everywhere(house, 414, 214, 36, 24)
    for x, y, tall, cream in ((36, 216, 24, "ffd0e4"), (146, 222, 20, "fff0d0"), (364, 218, 26, "dcd0ff"), (482, 218, 22, "ffd0e4")):
        m.plant(cupcake(tall, cream), x, y, 9)
    for x, y, r, a in ((62, 220, 9, "4ac0f0"), (232, 214, 11, "ffc040"), (452, 222, 10, "a070f0"), (122, 210, 9, "6cd08c")):
        m.plant(lollipop(r, a, "ffffff"), x, y)
    return m.picture("ffd8ea", 0.26, 0.1)

def candy_near():
    m = Land(lambda x: 208 + wave(x, (4, 2, 0), (2, 5, 1)), "f8d0f0", "f0c0ea", "b880d0")
    mounds(m, ((60, 230, 70, 18, 20), (240, 232, 60, 16, 14), (400, 230, 76, 20, 24)), "fce0f6", "cc94dc", 5)
    dice = random.Random(12)
    colors = ["ff5a9c", "4ac0f0", "ffc040", "6cd08c", "a070f0"]
    big, d = canvas(25, 54)  # un sucre d'orge geant
    path = [(4, 16), (4, 10), (7, 5), (12, 3), (17, 5), (20, 10)] + [(20, y) for y in range(12, 54)]
    for w, color in ((8, INK), (6, full("ffffff"))):
        d.line(path, fill=color, width=w, joint="curve")
    for y in range(10, 54, 9):
        d.polygon([(17, y + 5), (22, y), (22, y + 4), (17, y + 9)], fill=full("f04468"))
    d.polygon([(5, 5), (9, 7), (6, 11), (2, 10)], fill=full("f04468"))
    for i in range(9):
        x, y = i * 57 + dice.randint(4, 22), dice.randrange(216, 232)
        if i % 3 == 2:
            m.plant(big, x, y, 7)
        else:
            r, tall = dice.randrange(11, 17), dice.randrange(14, 36)
            pop = lollipop(r, colors[i % 5], "ffffff")
            img, d = canvas(pop.width, pop.height + tall)
            d.rectangle([pop.width // 2 - 1, r, pop.width // 2 + 1, img.height - 1], fill=full("ffffff"))
            d.line([pop.width // 2 + 1, r, pop.width // 2 + 1, img.height - 1], fill=full("d8c4dc"))
            img.alpha_composite(pop, (0, 0))
            m.plant(img, x, y, 8)
    return m.picture("ffd0e8", 0.3, 0.1)

# --- Les abysses
def weed(tall, seed, dark="1c7a6c", light="48b890"):
    img, d = canvas(19, tall)
    for k in range(tall):
        x = 9 + math.sin(k / 7 + seed) * 4 * (0.4 + k / tall * 0.6)
        half = 2 if k < tall * 0.75 else 1
        d.line([x - half, tall - 1 - k, x + half - 1, tall - 1 - k], fill=full(dark))
        d.point((x - half, tall - 1 - k), fill=full(light))
        if k % 9 == 4 and k < tall - 6:
            side = 1 if k % 18 == 4 else -1
            d.line([x, tall - 1 - k, x + side * 6, tall - 6 - k], fill=full(light), width=2)
    return img

def big_coral(tall, color):
    img, d = canvas(tall + 9, tall + 2)
    def branch(x, y, angle, long, width):
        a, b = x + math.cos(angle) * long, y + math.sin(angle) * long
        for grow, tone in ((2, INK), (0, shade(color, -0.5) + (255,))):
            strokes.append((grow, [x, y, a, b], tone, width))
        if long > 4:
            branch(a, b, angle - 0.5, long * 0.7, max(2, width - 1))
            branch(a, b, angle + 0.5, long * 0.7, max(2, width - 1))
    strokes = []
    branch(img.width // 2, tall + 1, -math.pi / 2, tall * 0.34, 5)
    for grow, line, tone, width in sorted(strokes, key=lambda s: -s[0]):
        d.line(line, fill=tone, width=width + grow)
    for grow, (a, b, c, e), _, width in strokes:
        if not grow:
            d.line([a - width // 2, b, c - width // 2, e], fill=shade(color, 1) + (255,))
    return img

def ocean_far():
    m = Land(lambda x: 172 + wave(x, (4, 3, 0), (3, 7, 1)), "4c9cc0", "4490b4", "2c6c98")
    for x, y, r, h in ((36, 198, 46, 72), (100, 200, 58, 104), (176, 196, 44, 56), (238, 200, 56, 92), (320, 202, 64, 118), (396, 197, 48, 66), (466, 200, 56, 98)):
        m.peak(x, y, r, h, ("58a4c4", "2c6c9c"), ("7cc4d8", "3c80ac"), 0.7, power=0.9, step=7)
    return m.picture("2878b0", 0.5, 0.1)

def ocean_mid():
    m = Land(lambda x: 182 + wave(x, (4, 2, 2), (3, 5, 0)), "a8c4a0", "98b492", "4c7888")
    mounds(m, ((60, 214, 66, 24, 28), (252, 216, 70, 22, 20), (420, 212, 74, 26, 36)), "b4d0a8", "508090", 6)
    ruin, d = canvas(91, 74)  # un temple englouti
    for x in (6, 28, 50, 72):
        broken = x == 72
        ruin.alpha_composite(column(34 if broken else 50, "d0e4d8", broken), (x - 2, 34 if broken else 18))
    d.rectangle([0, 67, 90, 73], fill=full("c4d8cc"), outline=INK)
    d.polygon([(0, 18), (34, 2), (68, 18)], fill=full("b8d0c8"), outline=INK)
    d.polygon([(12, 16), (34, 6), (56, 16)], fill=full("88a8a8"))
    d.rectangle([0, 14, 68, 20], fill=full("d0e4d8"), outline=INK)
    m.plant(ruin, 420, 214, 26)
    for x, y, r, h in ((130, 212, 30, 60), (176, 216, 24, 40), (330, 216, 28, 52), (500, 218, 24, 44)):
        m.peak(x, y, r, h, ("6cb0c0", "34708c"), power=0.8, step=7)
    hull, d = canvas(101, 60)  # une epave
    d.polygon([(4, 26), (96, 14), (90, 40), (78, 56), (22, 56), (10, 44)], fill=full("8a6a54"), outline=INK)
    for k in range(4):
        d.line([8 + 3 * k, 33 + 6 * k, 92 - 3 * k, 23 + 8 * k], fill=full("6a4c44"))
    d.line([5, 27, 95, 15], fill=full("c49c74"), width=2)
    for x, y in ((30, 40), (50, 37), (70, 34)):
        d.ellipse([x - 4, y - 4, x + 4, y + 4], fill=full("24344c"), outline=INK)
    d.line([40, 24, 44, 0], fill=INK, width=5)
    d.line([40, 24, 44, 1], fill=full("8a6a54"), width=3)
    m.plant(hull, 252, 222, 24)
    for x, y, tall, color in ((26, 220, 20, "ff7a90"), (94, 224, 18, "ffb050"), (196, 226, 20, "c078f0"), (312, 224, 22, "ff7a90"), (372, 226, 18, "ffb050"), (470, 224, 20, "c078f0")):
        m.plant(big_coral(tall, color), x, y, 6)
    return m.picture("2468a0", 0.5, 0.12)

def ocean_near():
    m = Land(lambda x: 208 + wave(x, (3, 3, 0), (2, 7, 1)), "8cb0a0", "7ca092", "3c6478")
    mounds(m, ((80, 230, 66, 18, 18), (270, 232, 60, 16, 14), (430, 230, 70, 18, 22)), "98bca8", "40687c", 5)
    dice = random.Random(8)
    for i in range(24):
        x = i * W // 24 + dice.randint(0, 12)
        m.plant(weed(dice.randrange(24, 66), i, *(("1c7a6c", "48b890"), ("1c6480", "409cb4"))[i % 3 == 0]), x, dice.randrange(214, 232), 4)
    for i, (x, tall) in enumerate(((44, 28), (146, 32), (232, 26), (348, 34), (458, 30))):
        m.plant(big_coral(tall, ("ff7a90", "ffb050", "c078f0")[i % 3]), x, 226 + i % 2 * 4, 8)
    return m.picture("1c5488", 0.46, 0.08)

# --- La dimension neon
NEON = [["35e0f0", "bff8ff"], ["ff4a9c", "ffb0d4"], ["b45aff", "e4c4ff"], ["ffd040", "fff0a8"]]
def skyscraper(m, x, y, w, h, k, on, d=14, wall="1e1444"):
    lights = NEON[k % 4]
    dim = lambda c: c if on else "3c2a70"
    img = windows(w, h, wall, [dim(c) for c in lights] + ["40307c"], (6, 7), (3, 3), h, 0.35, dim(lights[0]))
    m.box(x, y, w, d, h, "3c2a78", wall, img)
    left = x - w // 2
    roof = (m.X >= left) & (m.X < left + w) & (m.Y <= y) & (m.Y > y - d)
    rim = roof & ~((m.X > left) & (m.X < left + w - 1) & (m.Y < y) & (m.Y > y - d + 1))
    m.top[rim] = rgb(dim(lights[0]))

def neon_far():
    m = Land(lambda x: 176, "2c1e5c", "281a54", "1c1040")
    dice, x = random.Random(4), 0
    while x < W - 14:
        w, h = min(dice.randrange(18, 34), W - x), dice.randrange(50, 126)
        k = dice.randrange(4)
        m.everywhere(lambda x: skyscraper(m, x + w // 2, 196 + k * 3, w, h, k, False, wall="2c1c60"), x)
        x += w + dice.randrange(0, 7)
    return m.picture("401c70", 0.4, 0.1)

def neon_mid_on(on):
    m = Land(lambda x: 182, "281a54", "241850", "180e38")
    for i, (x, w, h) in enumerate(((22, 34, 52), (62, 28, 86), (104, 36, 44), (150, 30, 98), (190, 34, 62), (236, 38, 40), (280, 28, 80), (318, 32, 54), (360, 30, 104), (402, 38, 48), (446, 28, 74), (486, 32, 38))):
        m.everywhere(lambda x: skyscraper(m, x, 206 + i % 3 * 5, w, h, i, on), x)
    def sign(x, y, color, k):  # une enseigne sur un toit
        img, d = canvas(33, 22)
        d.rectangle([5, 14, 6, 21], fill=INK)
        d.rectangle([26, 14, 27, 21], fill=INK)
        d.rectangle([0, 0, 32, 14], fill=full("120828"), outline=full(color if on else "3c2a70"))
        for j in range(4):
            bar = [5 + 6 * j, 4, 8 + 6 * j, 10] if k else [5 + 6 * j, 4 + j % 2 * 3, 9 + 6 * j, 7 + j % 2 * 3]
            d.rectangle(bar, fill=full(color if on else "3c2a70"))
        m.plant(img, x, y, 0)
    sign(104, 210, "35e0f0", 0)
    sign(236, 210, "ff4a9c", 1)
    sign(402, 206, "ffd040", 0)
    return m

def neon_mid():
    return lit(neon_mid_on, "2c1258", 0.3, 0.1)

def neon_near():
    m = Land(lambda x: 206, "1c1040", "1c1040", "12082c")
    # La grille de lumiere, et ses palmiers.
    lines = ((m.X % 32 < 1) | (m.Y % 8 < 1)) & m.land
    m.top[lines] = rgb("e040a8")
    m.flat[m.land] = True
    first = (m.Y == 206) & m.land
    m.top[first] = rgb("ffb0e0")
    for x, y, w, h in ((60, 224, 40, 12), (196, 226, 30, 16), (330, 224, 44, 12), (452, 226, 34, 18)):
        m.everywhere(lambda x: skyscraper(m, x, y, w, h, 1 + x % 2, False, 12), x)
    tall, d = canvas(48, 60)
    for k in range(48):
        x = 24 + 5 * (k / 48) ** 2
        d.line([x - 1, 59 - k, x + 1, 59 - k], fill=full("4c2c84" if k % 6 else "8a4cc0"))
    for dx, dy in ((-20, 9), (20, 9), (-17, -5), (17, -5), (-8, -11), (8, -11)):
        for w, color in ((5, "2c1858"), (2, "d048b8")):
            d.line([(29, 12), (29 + dx * 0.55, 12 + dy * 0.5 - 5), (29 + dx, 12 + dy)], fill=full(color), width=w)
    for x, y in ((24, 222), (112, 226), (160, 220), (258, 224), (380, 226), (494, 224)):
        m.plant(tall, x, y, 6)
    return m.picture("200c40", 0.3)

# --- Le chateau de Kuro
def castle_far():
    m = Land(lambda x: 172 + wave(x, (4, 3, 0), (3, 7, 1)), "7c3c48", "70343f", "4c2030")
    for x, y, r, h in ((40, 194, 58, 80), (222, 192, 52, 66), (308, 196, 62, 92), (498, 194, 52, 74)):
        m.peak(x, y, r, h, ("8a4854", "542636"), power=1.2)
    def volcano(x, y, r, h):
        m.peak(x, y, r, h * 1.3, ("7c3c48", "4c2030"), power=1.0)
        far = np.hypot((m.X - x) / 13, (m.Y - y) / 7)
        m.put(far < 1.5, h, "8a4854", "4c2030")
        m.put(far < 1, h - 4, "ffb040", "ff7a20", flat=True)
        for side, wide in ((-0.5, 3.4), (0.35, 4.0), (1.1, 2.8)):  # des coulees
            for k in range(130):
                part = k / 130
                lx, ly = x + side * r * 0.5 * part + 4 * math.sin(part * 11 + side), y + 6 + r * 0.42 * part
                here = (np.hypot(m.X - lx, m.Y - ly) < wide * (1 - 0.4 * part)) & (m.z > 3)
                m.top[here], m.side[here], m.flat[here] = rgb("ff9a30"), rgb("ff7a20"), True
    m.everywhere(lambda x: volcano(x, 198, 82, 92), 136)
    m.everywhere(lambda x: volcano(x, 200, 88, 108), 410)
    img = m.picture("7a2c28", 0.4, 0.15)
    smoke = Image.new("RGBA", img.size)
    for x, tall in ((136, 92), (410, 108)):
        for k in range(5):
            puff, _ = canvas(50, 50)
            ball(puff, 25, 25, 8 + 3 * k, "8c4038", None)
            puff.putalpha(puff.getchannel("A").point(lambda a: a * (170 - 28 * k) // 255))
            smoke.alpha_composite(puff, (x + 6 * k - 25, max(0, 198 - tall - 30 - 11 * k)))
    smoke.alpha_composite(img)
    return smoke

def stone_face(w, h, wall, on, holes, turn=False):
    """Un mur de pierres, avec ses fenetres ; `turn` : celui d'une tour ronde."""
    img, d = canvas(w, h)
    for v in range(h):
        for u in range(w):
            joint = v % 6 == 5 or (u + v // 6 * 5) % 10 == 0
            level = (-1.2 if joint else 0) + (round(((u - w / 2) / w * -2.8 - 0.2) * 2) / 2 if turn else 0)
            d.point((u, v), fill=shade(wall, level) + (255,))
    for u, v in holes:
        d.rectangle([u, v, u + 4, v + 8], fill=full("ffae48" if on else "4a2430"), outline=INK)
    return img

def castle_mid_on(on):
    m = Land(lambda x: 184 + wave(x, (3, 3, 0), (2, 7, 1)), "6c3c4a", "603440", "3c1c2a")
    mounds(m, ((140, 214, 110, 30, 22), (390, 216, 90, 26, 16)), "764452", "442030", 6)
    wall, dark, cap = "7a4656", "54303e", "7a3aa8"
    def tower(x, y, r, tall, roof=0):
        holes = [(r - 2, 14)] + [(r - 2, 38)] * (tall > 66)
        m.drum(x, y, r, tall, dark, wall, stone_face(r * 2 + 2, tall, wall, on, holes, True), 0.6, 0)
        if roof:
            spire(m, x, y, r, roof, cap, tall)
        else:
            far = np.hypot((m.X - x) / r, (m.Y - y) / (r * 0.6))
            rim = (far <= 1) & (far > 0.66) & ((np.arctan2(m.Y - y, m.X - x) * 5 / math.pi) % 1 < 0.55)
            m.z[rim] += 5
            m.top[rim] = rgb(wall)
    def rampart(x, y, w, h, gate=False):
        img = stone_face(w, h, wall, on, [] if gate else [(u, 9) for u in range(12, w - 10, 22)])
        if gate:
            d = ImageDraw.Draw(img)
            d.pieslice([w // 2 - 12, h - 26, w // 2 + 12, h + 22], 180, 360, fill=full("a07a68"), outline=INK)
            d.pieslice([w // 2 - 9, h - 22, w // 2 + 9, h + 20], 180, 360, fill=full("150c14"))
        m.box(x, y, w, 8, h, dark, wall, img)
        z0 = m.height(x, y)
        for k in range(w // 8):
            left = x - w // 2 + k * 8
            here = (m.X >= left) & (m.X < left + 5) & (m.Y <= y) & (m.Y > y - 3)
            m.z[here] = z0 + 5
    def keep(x):
        tower(x - 40, 194, 11, 84, 26)
        tower(x + 38, 194, 11, 78, 26)
        tower(x, 196, 19, 112, 0)
        rampart(x, 214, 92, 32, True)
        tower(x - 48, 214, 13, 58)
        tower(x + 48, 214, 13, 58)
    m.everywhere(keep, 140)
    def outpost(x):
        tower(x - 44, 206, 10, 56, 22)
        rampart(x, 216, 84, 26)
        tower(x + 42, 214, 14, 76, 0)
        tower(x - 2, 200, 12, 66, 24)
    m.everywhere(outpost, 372)
    return m

def castle_mid():
    return lit(castle_mid_on, "4c1822", 0.34, 0.12)

def torch():
    img, d = canvas(13, 30)
    d.rectangle([5, 12, 7, 29], fill=full("6c4030"), outline=INK)
    for r, color in ((6, "d8481c"), (4, "ff9a30"), (2, "fff0a8")):
        d.ellipse([6 - r * 0.8, 9 - r * 1.3, 6 + r * 0.8, 9 + r * 0.8], fill=full(color))
    return img

def castle_near():
    m = Land(lambda x: 214, "4c2834", "44222e", "28121c")
    def wall(x):
        w = 84
        m.box(x, 226, w, 9, 16, "5c3240", "44222e", stone_face(w, 16, "50293a", False, []))
        for k in range(w // 12):
            here = (m.X >= x - w // 2 + 12 * k) & (m.X < x - w // 2 + 12 * k + 8) & (m.Y <= 226) & (m.Y > 221)
            m.z[here] = 23
    for x in (64, 192, 320, 448):
        m.everywhere(wall, x)
        def post(x):
            m.drum(x, 224, 10, 30, "5c3240", "50293a", stone_face(22, 30, "5c3240", False, [], True), 0.6, 0)
            m.drum(x, 224, 7, 3, "3c1c28", "50293a", flat=0.6)
        m.everywhere(post, x + 64)
        m.plant(torch(), x + 64, 226, 0)
    return m.picture("28101a", 0.34)

# --- L'ile au tresor, et la mer
def sea_floor(m, edge, colors, seed, step=9):
    """La mer jusqu'en bas : des bandes, et des reflets qui s'allongent."""
    light, water, deep = (np.array(rgb(c), float) for c in colors)
    part = ((m.Y - edge) / 44).clip(0, 1)[..., None]
    paint = water + (deep - water) * np.floor(part * 5) / 5
    shine = np.sin(m.X * 2 * math.pi * 9 / W + 3 * np.sin(m.Y * 0.9 + seed)) + np.sin(m.X * 2 * math.pi * 23 / W + m.Y * 1.7)
    paint = np.where(((shine > 1.1) & (m.Y % 3 < 1))[..., None], light, paint)
    m.put(m.Y >= edge, 0, paint, colors[1], flat=True)
    m.top[(m.Y >= edge) & (m.Y < edge + 1)] = light

def isle(m, x, y, r, sand="f8e2a4", side="c89a58"):
    m.rise(x, y, r, r * 0.3, 3, sand, side, 3)

def island_far():
    m = Land(lambda x: 170, "40b4d8", "40b4d8", "1c80b8")
    sea_floor(m, 170, ("a8ecf6", "48bce0", "2490c8"), 1)
    for x, y, r, h in ((66, 184, 66, 44), (150, 180, 40, 24), (268, 182, 54, 34), (480, 182, 40, 26)):
        isle(m, x, y, r * 1.1)
        m.rise(x, y - 1, r * 0.95, r * 0.24, h, "7cd08c", "4a9c74", 6, rough=0.12)
    isle(m, 390, 190, 98)
    m.peak(390, 188, 88, 128, ("7cd08c", "4a9c74"), ("a89088", "786470"), 0.52, power=1.0)
    far = np.hypot((m.X - 390) / 14, (m.Y - 188) / 7)
    m.put(far < 1.4, 100, "a89088", "786470")
    m.put(far < 1, 96, "ff9a50", "f07838", flat=True)
    for x, y in ((40, 188), (92, 190), (252, 186), (330, 194), (440, 196)):
        m.plant(palm(6 if x % 4 else -6, 15), x, y, 3)
    img = m.picture("b8ecf8", 0.34, 0.05)
    smoke = Image.new("RGBA", img.size)
    for k in range(5):
        puff, _ = canvas(40, 40)
        ball(puff, 20, 20, 6 + 2.6 * k, "ffffff", None)
        puff.putalpha(puff.getchannel("A").point(lambda a: a * (190 - 30 * k) // 255))
        smoke.alpha_composite(puff, (370 - 6 * k, max(0, 58 - 11 * k)))
    smoke.alpha_composite(img)
    return smoke

def sailboat(tall=40, sail="ffffff", hull="f07860"):
    img, d = canvas(39, tall + 10)
    low = tall + 9
    d.line([19, 2, 19, tall], fill=full("8c6450"), width=2)
    d.polygon([(21, 3), (36, tall - 5), (21, tall - 5)], fill=full(sail), outline=INK)
    d.polygon([(17, 9), (17, tall - 5), (5, tall - 5)], fill=shade(sail, -0.8) + (255,), outline=INK)
    d.polygon([(1, tall - 2), (37, tall - 2), (31, low), (8, low)], fill=full(hull), outline=INK)
    d.line([3, tall - 1, 35, tall - 1], fill=shade(hull, 2) + (255,))
    return img

def island_mid():
    m = Land(lambda x: 186, "38accf", "38accf", "1c80b8")
    sea_floor(m, 186, ("b0f0f8", "3cb4dc", "1c88c0"), 2)
    isle(m, 226, 212, 76)
    m.rise(214, 208, 44, 14, 20, "7fd05a", "b08a50", 6)
    isle(m, 446, 214, 64)
    m.rise(458, 210, 34, 11, 14, "7fd05a", "b08a50", 6)
    def hut(x, y, z):
        m.box(x, y, 26, 14, 15, "d8b080", "d8b080", windows(26, 15, "d8b080", ["6c4c40"], (15, 20), (5, 5), 1, 0, door=(7, 10)))
        m.roof(x, y, 26, 14, 14, "e8c060")
    m.everywhere(lambda x: hut(x, 212, 0), 206)
    m.everywhere(lambda x: hut(x, 216, 0), 440)
    def pier(x, y0, y1):
        here = (np.abs(m.X - x) < 7) & (m.Y > y0) & (m.Y < y1)
        m.put(here, 5, np.where((m.Y % 4 < 1)[..., None], np.array(rgb("8a5a34"), float), np.array(rgb("c89058"), float)), "7a5030", True)
    m.everywhere(lambda x: pier(x, 214, 230), 262)
    for x, y, lean, tall in ((172, 214, -8, 30), (240, 206, 7, 34), (284, 214, 9, 28), (398, 216, -8, 32), (482, 212, 7, 30)):
        m.plant(palm(lean, tall), x, y, 6)
    m.plant(sailboat(44), 84, 214, 0)
    m.plant(sailboat(34, "ffe8c0", "5a8ad0"), 344, 206, 0)
    return m.picture("b4ecf4", 0.24, 0.05)

def bush(size, leaf="4cb060"):
    img, _ = canvas(size * 4, size * 2 + 2)
    for dx, r in ((-0.9, 0.75), (0.9, 0.75), (0, 1)):
        ball(img, img.width / 2 + dx * size, size * 1.2, size * r, leaf)
    return img

def island_near():
    m = Land(lambda x: 209 + wave(x, (3, 2, 1), (2, 5, 0)), "fbe8b0", "f2dc9c", "cca060")
    mounds(m, ((70, 230, 66, 18, 16), (270, 232, 60, 16, 12), (430, 230, 72, 18, 20)), "fff0c0", "d8b070", 4)
    for i, x in enumerate((32, 104, 212, 298, 366, 474)):
        m.plant(palm((-12, 11)[i % 2], 46 + i * 13 % 26), x, 220 + i * 7 % 12, 8)
    for x, y, size in ((66, 230, 8), (156, 228, 9), (256, 230, 7), (334, 228, 8), (424, 230, 9)):
        m.plant(bush(size), x, y, 9)
    m.plant(chest(), 128, 232, 8)
    return m.picture("d8f0e4", 0.24, 0.08)

# --- Le galion pirate
def galleon(s, hull="8a4c4c", sail="f0a890", lights=False):
    """Un galion vu de trois quarts : on voit son pont."""
    img, d = canvas(round(110 * s), round(92 * s))
    at = lambda *points: [(x * s, y * s) for x, y in points]
    wood, dark, deck = full(hull), shade(hull, -1.5) + (255,), shade(hull, 2) + (255,)
    for x, high in ((32, 6), (56, 0), (78, 12)):  # les mats
        d.line(at((x, high), (x, 64)), fill=INK, width=max(3, round(4 * s)))
        d.line(at((x, high), (x, 64)), fill=dark, width=max(1, round(2 * s)))
    d.polygon(at((4, 50), (22, 48), (26, 58), (84, 58), (98, 50), (104, 52), (94, 74), (84, 88), (24, 88), (10, 76)), fill=wood, outline=INK)
    d.polygon(at((24, 60), (30, 56), (82, 56), (90, 60), (84, 64), (30, 64)), fill=deck, outline=INK)
    d.polygon(at((4, 50), (22, 48), (25, 53), (7, 56)), fill=deck, outline=INK)
    d.line(at((98, 52), (109, 40)), fill=INK, width=max(2, round(3 * s)))
    for k, y in enumerate((70, 78)):
        d.line(at((12 + 5 * k, y), (94 - 4 * k, y)), fill=dark)
    d.polygon(at((62, 65), (94, 65), (84, 87), (58, 87)), fill=tuple(int(a * 0.86) for a in wood[:3]) + (255,))
    for k in range(5):
        x, y = (30 + 12 * k) * s, 73 * s
        d.rectangle([x, y, x + 3 * s, y + 3 * s], fill=full("ffd070") if lights else INK)
    for x, high, half in ((32, 10, 13), (56, 4, 16), (78, 16, 12)):  # les voiles, gonflees
        for a, b, wide in ((high, high + 17, half * 0.75), (high + 20, high + 41, half)):
            for y in range(round(a * s), round(b * s)):
                part = (y / s - a) / (b - a)
                puff = 5 * math.sin(math.pi * part)
                left, right = (x - wide + puff) * s, (x + wide + puff) * s
                for u in range(round(left), round(right) + 1):
                    lit = 1 if u < left + (right - left) * 0.4 else 0 if u < left + (right - left) * 0.75 else -1
                    edge = u in (round(left), round(right)) or part < 1 / (b - a) / s or part > 1 - 1.2 / (b - a) / s
                    if 0 <= u < img.width:
                        img.putpixel((u, y), INK + (255,) if edge else shade(sail, lit - (part > 0.75)) + (255,))
    d.polygon(at((56, 0), (68, 3), (56, 6)), fill=full("3c2448"))
    return img

SUNSET = "ffc890", "8c4c78", "4c3468"
def pirate_far():
    m = Land(lambda x: 172, "8c4c78", "8c4c78", "4c3468")
    sea_floor(m, 172, SUNSET, 1)
    glare = (np.abs(m.X - 360) < 8 + (m.Y - 172) * 0.7) & (m.Y % 3 < 2) & (m.Y < 214) & m.land
    m.top[glare] = rgb("ffb878")
    isle(m, 256, 190, 70, "e8a880", "8c5068")
    m.rise(256, 188, 56, 15, 42, "a86884", "6c3c64", 7, rough=0.12)
    m.rise(306, 190, 30, 10, 22, "a86884", "6c3c64", 7, rough=0.12)
    skull, d = canvas(27, 24)  # le rocher au crane
    ball(skull, 13, 11, 10.5, "d8a0a0")
    d.rectangle([7, 16, 19, 23], fill=full("d8a0a0"), outline=INK)
    for x in (9, 17):
        d.ellipse([x - 3, 8, x + 3, 14], fill=full("3c2448"))
    for x in (10, 13, 16):
        d.line([x, 19, x, 22], fill=full("3c2448"))
    m.plant(skull, 256, 196, 8)
    for x, y, r, h in ((40, 196, 20, 34), (470, 200, 22, 40), (400, 188, 14, 20)):
        m.peak(x, y, r, h, ("a86884", "6c3c64"), power=0.8, step=6)
    m.plant(galleon(0.5), 120, 192, 0)
    m.plant(galleon(0.42), 438, 184, 0)
    return m.picture("f09a7c", 0.34, 0.05)

def rolling(m, edge, spread, tall, count, colors, phase=0):
    """Des vagues en rouleaux, bien rangees."""
    crest, body, side = colors
    long = 2 * math.pi * count / W
    row = np.floor((m.Y - edge) / spread)
    swell = np.abs(np.sin(m.X * long / 2 + row * 1.3 + phase)) ** 0.7
    along = 1 - np.abs((m.Y - edge) % spread / spread - 0.5) * 2
    z = np.floor(tall * swell * along / 2) * 2
    foam = (z >= tall * 0.72)[..., None]
    paint = np.where(foam, np.array(rgb(crest), float), np.array(rgb(body), float))
    m.put(m.Y >= edge, z, paint, side)

def pirate_mid():
    m = Land(lambda x: 186, "6c4078", "6c4078", "40305c")
    rolling(m, 186, 12, 8, 14, ("f0a898", "7c4a80", "543868"))
    for x, y, r, h in ((352, 212, 24, 44), (384, 218, 18, 28), (24, 216, 22, 36), (490, 220, 18, 26)):
        m.peak(x, y, r, h, ("a06888", "5c3860"), power=0.8, step=6)
    m.plant(galleon(1.25, "8a4c4c", "e89c8c", True), 188, 224, 0)
    return m.picture("c06478", 0.24, 0.05)

def pirate_near():
    m = Land(lambda x: 208, "4c3c78", "4c3c78", "2c2454")
    rolling(m, 208, 11, 11, 10, ("d8a0c0", "54427e", "3c3064"), 0.7)
    return m.picture("382a5c", 0.24)

WORLDS = {name: [globals()[f"{name}_{part}"] for part in ("far", "mid", "near")] for name in
          ("meadow", "cave", "desert", "ice", "haunted", "clouds", "factory", "space", "candy", "ocean", "neon", "castle", "island", "pirate")}
