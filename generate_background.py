"""Dessine les decors de fond des quatorze mondes dans assets/background/, les
palmiers et les mats (pip install pillow).

Par monde, du plus loin au plus pres : le ciel, l'astre, ce qui derive (drift),
le lointain (far), le milieu (mid) et ses lumieres (glow), puis le premier plan
(near). La prairie et la grotte gardent leurs anciens noms : voir NAMES.

    python3 generate_background.py [monde...]

Voir src/background.rs. A lancer avant generate_story.py, generate_previews.py et
generate_cover.py."""
import math, os, random, sys
from concurrent.futures import ProcessPoolExecutor
from PIL import Image, ImageDraw

# Les calques se repetent : tout ce qui sort a droite revient a gauche.
W, H = 512, 240
FLOOR = 206  # le sol du niveau cache a peu pres tout ce qui est dessous
TAU = 2 * math.pi
NAMES = {
    "meadow": {"sky": "sky", "orb": "sun", "drift": "clouds", "far": "mountains", "mid": "hills", "near": "forest"},
    "cave": {"sky": "cave_wall"},
}

def rgb(text, alpha=255):
    return tuple(int(text[i:i + 2], 16) for i in (0, 2, 4)) + (alpha,)

def mix(a, b, t):
    return tuple(round(a[i] + (b[i] - a[i]) * t) for i in range(3)) + (a[3],)

INK, WHITE = rgb("231928"), (255, 255, 255, 255)
# Une trame de 4 x 4 : le passage d'une teinte a l'autre, en pixels nets.
BAYER = ((0, 8, 2, 10), (12, 4, 14, 6), (3, 11, 1, 9), (15, 7, 13, 5))

def step(value, x, y, count):
    """`value`, de 0 a 1, arrondi a `count` paliers trames."""
    value = max(0, min(1, value)) * count
    return min(count, math.floor(value + (BAYER[y % 4][x % 4] + 0.5) / 16)) / count

def wave(x, *terms):
    """Somme de sinus (amplitude, periodes entieres, phase) : raccord parfait."""
    return sum(a * math.sin(TAU * n * x / W + p) for a, n, p in terms)

def gap(x, center):
    """L'ecart entre deux colonnes, en faisant le tour."""
    return (x - center + W / 2) % W - W / 2

class Layer:
    def __init__(self):
        self.img = Image.new("RGBA", (W, H))
        self.pixels = self.img.load()

    def put(self, x, y, color):
        y = round(y)
        if color and 0 <= y < H:
            x = round(x) % W
            if color[3] < 255 and self.pixels[x, y][3]:
                color = mix(self.pixels[x, y], color, color[3] / 255)
            self.pixels[x, y] = color

    def rect(self, x, y, w, h, color):
        # round() arrondit les demis au pair : il laisserait une colonne sur deux.
        x, y = math.floor(x + 0.5), math.floor(y + 0.5)
        for i in range(round(w)):
            for j in range(round(h)):
                self.put(x + i, y + j, color)

    def line(self, x0, y0, x1, y1, color, width=1):
        n = max(1, round(max(abs(x1 - x0), abs(y1 - y0))))
        for k in range(n + 1):
            for w in range(width):
                self.put(x0 + (x1 - x0) * k / n + w, y0 + (y1 - y0) * k / n, color)

    def disc(self, cx, cy, r, paint, flat=1.0):
        """`paint` : une couleur, ou une fonction de la place dans le disque."""
        for x in range(math.floor(cx - r), math.ceil(cx + r) + 1):
            for y in range(math.floor(cy - r * flat), math.ceil(cy + r * flat) + 1):
                u, v = (x - cx) / r, (y - cy) / (r * flat)
                if u * u + v * v <= 1:
                    self.put(x, y, paint(u, v) if callable(paint) else paint)

    def ground(self, tops, colors, haze=None, deep=40, texture=None):
        """Un relief : son bord clair, son corps, et la brume qui monte."""
        edge, body, shade = colors
        for x in range(W):
            top = round(tops(x))
            for y in range(max(top, 0), H):
                depth = y - top
                if depth < 1:
                    color = edge
                else:
                    color = mix(edge, body, step(depth / 5, x, y, 3)) if depth < 5 else mix(body, shade, step((depth - 5) / deep, x, y, 4))
                    if texture:
                        color = texture(x, y, depth, color)
                if haze:
                    color = mix(color, haze[0], haze[1] * step((y - haze[2]) / (FLOOR - haze[2]), x, y, 6))
                self.pixels[x, y] = color

    def fade(self, start=212):
        """Visible dans les trous : s'assombrit vers le vide."""
        for x in range(W):
            for y in range(start, H):
                if self.pixels[x, y][3]:
                    self.pixels[x, y] = mix(self.pixels[x, y], (16, 14, 30), min((y - start) // 4 / 6, 1))

def mountains(layer, peaks, base, colors, haze, snow=None, rough=2.0, power=1.0):
    """Des sommets a facettes : le soleil est a droite. `peaks` : la place, la
    hauteur et la demi-largeur de chacun."""
    light, middle, dark = colors
    for x in range(W):
        noise = wave(x, (rough, 23, 1), (rough * 0.7, 41, 2), (rough * 0.4, 71, 0))
        best = max((h * max(0, 1 - abs(gap(x, c)) / half) ** power, -i) for i, (c, h, half) in enumerate(peaks))
        height, k = best[0], -best[1]
        center, tall, half = peaks[k]
        side = gap(x, center)
        top = base - height - noise * min(1, height / 12)
        for y in range(max(0, round(top)), H):
            down = y - (base - tall)
            # L'arete descend en zigzag, et des contreforts en partent.
            crest = 3.5 * math.sin(down * 0.16 + k * 2) + 2.2 * math.sin(down * 0.41 + k)
            fold = (side - crest) * 0.9 + down * 0.55
            rib = math.sin(fold * 0.21 + k) + 0.5 * math.sin(fold * 0.47)
            if side > crest:
                color = middle if rib < -0.7 else light
            else:
                fold = -(side - crest) * 0.9 + down * 0.55
                rib = math.sin(fold * 0.21 + k) + 0.5 * math.sin(fold * 0.47)
                color = middle if rib > 0.95 else dark
            if snow:
                line = snow[2] * tall + 5 * math.sin(side * 0.5 + k) + 3.5 * math.sin(side * 1.15 + 2 * k)
                if down < line or down < line * 1.5 and rib > 1.05 and side > crest:
                    color = snow[0] if side > crest else snow[1]
            if y - top < 1:
                color = mix(color, WHITE, 0.25)
            self_haze = step((y - haze[2]) / (base - haze[2]), x, y, 6)
            layer.pixels[x, y] = mix(color, haze[0], haze[1] * self_haze)

def cloud(layer, cx, cy, size, colors, seed=0, flat=True):
    """Un nuage bombe, plat dessous, eclaire par le haut a droite."""
    top, middle, low = colors
    dice = random.Random(seed)
    puffs = [(-1.5, 0.1, 0.62), (-0.75, -0.3, 0.85), (0.15, -0.62, 1.05), (0.95, -0.2, 0.8), (1.65, 0.12, 0.55)]
    puffs = [((u + dice.uniform(-0.12, 0.12)) * size, v * size, r * size * dice.uniform(0.9, 1.1)) for u, v, r in puffs]
    for x in range(round(-3 * size), round(3 * size)):
        for y in range(round(-2 * size), round(0.5 * size) if flat else round(1.6 * size)):
            inside = [(math.hypot(x - a, y - b) / r, (y - b) / r - 0.45 * (x - a) / r) for a, b, r in puffs if math.hypot(x - a, y - b) <= r]
            if not inside:
                continue
            lit = min(inside)[1] + 0.35 * y / size
            layer.put(cx + x, cy + y, top if lit < 0.12 else middle if lit < 0.6 else low)

def conifer(layer, cx, base, h, colors, snow=None):
    """Un sapin en etages, plus clair a droite."""
    light, middle, dark, trunk = colors
    layer.rect(cx - 1, base - h * 0.14, 2, h * 0.14 + 2, trunk)
    tier = max(4, h * 0.27)
    for k in range(round(h * 0.9)):
        y = base - h + k
        part = k / (h * 0.9)
        half = 0.5 + h * 0.27 * (0.45 * part + 0.55 * part * ((k % tier) / tier)) + 0.4
        for x in range(-math.ceil(half), math.ceil(half) + 1):
            if abs(x) <= half:
                color = light if x > half * 0.35 else middle if x > -half * 0.3 else dark
                if snow and k % tier < tier * 0.42 and (x + k) % 5:
                    color = snow[0] if x > -half * 0.2 else snow[1]
                layer.put(cx + x, y, color)

def leafy(layer, cx, base, h, colors, seed=0):
    """Un arbre rond, en touffes."""
    light, middle, dark, trunk = colors
    r = h * 0.33
    layer.rect(cx - 1, base - h * 0.4, 2 + (h > 24), h * 0.4 + 2, trunk)
    dice = random.Random(seed)
    tufts = [(-0.62, 0.25, 0.62), (0.62, 0.22, 0.62), (0, -0.4, 0.8), (0, 0.3, 0.75)]
    for a, b, k in tufts:
        shift = dice.uniform(-0.1, 0.1)
        layer.disc(cx + (a + shift) * r, base - h + r * 1.2 + b * r, k * r,
                   lambda u, v: light if v - u < -0.62 else middle if v - 0.6 * u < 0.35 else dark)

def dead_tree(layer, cx, base, h, color, light, seed):
    dice = random.Random(seed)
    def branch(x, y, angle, long, width):
        for k in range(round(long)):
            x += math.cos(angle)
            y += math.sin(angle)
            angle += dice.uniform(-0.09, 0.09)
            now = max(1, round(width * (1 - k / long)))
            for w in range(now):
                layer.put(x + w - now // 2, y, light if w == now - 1 and now > 1 else color)
            if long > 9 and k in (round(long * 0.45), round(long * 0.68), round(long * 0.88)):
                side = 1 if dice.random() < 0.5 else -1
                branch(x, y, angle + side * dice.uniform(0.6, 1.1), long * dice.uniform(0.34, 0.5), max(1, width * 0.5))
    branch(cx, base + 3, -math.pi / 2 + dice.uniform(-0.12, 0.12), h, max(3, h // 13))

def windows(layer, x, y, w, h, on, off, dice, glow=None, size=(2, 3), gaps=(5, 7), chance=0.4):
    """Une facade : des fenetres eteintes, et d'autres allumees dans `glow`."""
    for wy in range(round(y), round(y + h) - size[1], gaps[1]):
        for wx in range(round(x), round(x + w) - size[0] + 1, gaps[0]):
            lit = dice.random() < chance
            layer.rect(wx, wy, *size, mix(on, off, 0.45) if lit else off)
            if lit and glow:
                glow.rect(wx, wy, *size, on)

def tower(layer, x, base, w, h, colors):
    """Un batiment : sa face, son cote a l'ombre et son bord clair."""
    edge, face, shade = colors
    layer.rect(x, base - h, w, h + H - base, face)
    layer.rect(x, base - h, max(2, w // 5), h + H - base, shade)
    layer.rect(x, base - h, w, 1, edge)
    layer.rect(x + w - 1, base - h, 1, h + H - base, edge)

def stars(layer, count, color, seed, low=150):
    dice = random.Random(seed)
    for _ in range(count):
        x, y, bright = dice.randrange(W), dice.randrange(low), dice.random()
        layer.put(x, y, mix(color, INK, 0.35 if bright < 0.5 else 0))
        if bright > 0.88:
            for i, j in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                layer.put(x + i, y + j, mix(color, INK, 0.45))

def streaks(layer, bands, seed):
    """De longs nuages fins : hauteur, longueur, couleur."""
    dice = random.Random(seed)
    for y, long, color in bands:
        cx = dice.randrange(W)
        for row in range(4):
            half = long * (0.5, 1, 0.8, 0.45)[row] / 2
            shift = dice.randint(-9, 9)
            layer.rect(cx + shift - half, y + row, 2 * half, 1, color)

def sea(layer, base, colors, seed, sun=None):
    """La mer jusqu'en bas, ses reflets, et la trainee du soleil."""
    edge, light, body, deep = colors
    dice = random.Random(seed)
    for y in range(base, H):
        t = (y - base) / (H - base)
        for x in range(W):
            layer.pixels[x, y] = edge if y == base else mix(body, deep, step(t * 1.3, x, y, 5))
    for _ in range(90):
        t = dice.random() ** 1.4
        y, long = base + 2 + round(t * 40), 3 + round(t * 12) + dice.randrange(4)
        layer.rect(dice.randrange(W), y, long, 1, mix(light, body, 0.25 + 0.3 * dice.random()))
    if sun:
        x0, color = sun
        for k in range(26):
            half = 3 + k * 0.5 + dice.uniform(-2, 4)
            layer.rect(x0 - half + dice.randint(-3, 3), base + 1 + k, 2 * half, 1, color if k % 2 else mix(color, body, 0.5))

# ----------------------------------------------------------------- Les mondes
def meadow(L):
    white = rgb("ffffff"), rgb("e6f1fb"), rgb("bcd6ee")
    for k, (x, y, s) in enumerate(((44, 66, 14), (152, 32, 9), (236, 88, 11), (322, 50, 17), (446, 78, 10), (398, 24, 7))):
        cloud(L["drift"], x, y, s, white, k)
    mountains(L["far"], [(24, 92, 84), (104, 74, 70), (184, 118, 100), (262, 80, 74), (346, 108, 96), (436, 84, 80)], 196,
              (rgb("a8b8e4"), rgb("91a4d8"), rgb("7c90c8")), (rgb("b4dcd8"), 0.75, 130), (rgb("ffffff"), rgb("d4e0f6"), 0.3))
    far, near = (lambda x: 164 + wave(x, (10, 3, 0), (5, 5, 2))), (lambda x: 184 + wave(x, (9, 2, 1), (5, 5, 0)))
    dice = random.Random(3)
    L["mid"].ground(far, (rgb("b8e4c0"), rgb("9cd2b4"), rgb("88c2a8")), deep=26)
    for x in range(4, W, 9):  # une foret au loin
        if math.sin(x * 0.05) > -0.35:
            h = dice.randint(9, 15)
            conifer(L["mid"], x, far(x) + 3, h, [rgb(c) for c in ("90ccaa", "7cbc9e", "6cac94", "6c9c90")])
    # Un moulin sur la colline.
    x, y = 268, far(268) + 2
    for k in range(20):
        half = 3 + k // 6
        L["mid"].rect(x - half, y - 20 + k, 2 * half, 1, rgb("f0f0e4"))
        L["mid"].rect(x - half, y - 20 + k, half, 1, rgb("c8d8d4"))
    for k in range(5):
        L["mid"].rect(x - 5 + k, y - 21 - k, 10 - 2 * k, 1, rgb("d89080"))
    for a in range(4):
        angle = 0.5 + a * math.pi / 2
        for k in range(2, 15):
            for w in range(-1 if k > 4 else 0, 2 if k > 4 else 1):
                L["mid"].put(x + k * math.cos(angle) - w * math.sin(angle), y - 18 + k * math.sin(angle) + w * math.cos(angle),
                             rgb("a0a8b0") if not w else rgb("fbfbf4"))
    def fields(x, y, depth, color):  # des champs en lanieres
        return mix(color, rgb("c8e4a0"), 0.35) if math.sin(x * 0.045 + 1) > 0.55 and depth > 5 and (depth + x // 9) % 5 < 2 else color
    L["mid"].ground(near, (rgb("a4deac"), rgb("80c89c"), rgb("6cb490")), deep=26, texture=fields)
    green = [rgb(c) for c in ("8cd08c", "5cac80", "46907a", "6c6460")]
    floor = lambda x: 204 + wave(x, (3, 2, 0), (2, 7, 1))
    for k, x in enumerate(range(0, W, 14)):
        x += dice.randint(-4, 4)
        if dice.random() < 0.55:
            conifer(L["near"], x, floor(x) + 2, dice.randint(24, 44), green)
        else:
            leafy(L["near"], x, floor(x) + 2, dice.randint(22, 36), green, k)
    L["near"].ground(floor, (rgb("a0dc94"), rgb("6cba88"), rgb("50987c")), deep=16)

def cave(L):
    def rock(layer, colors, ceiling, floor, spread, seed, tall):
        """La voute et le sol, avec leurs pointes."""
        dice = random.Random(seed)
        teeth = [(x + dice.randint(-9, 9), dice.uniform(0.35, 1) * tall, dice.uniform(0.35, 1) * tall * 0.75, spread * dice.uniform(0.3, 0.5))
                 for x in range(spread // 2, W, spread)]
        edge, light, body, dark = colors
        for x in range(W):
            shape = [(max(0, 1 - abs(gap(x, c)) / half) ** 1.7, c, up, down) for c, down, up, half in teeth]
            s, c, up, down = max(shape)
            bump = wave(x, (1.4, 31, 0), (1, 53, 2))
            top = ceiling + wave(x, (6, 2, 0), (4, 5, 1)) + down * s + bump
            low = floor + wave(x, (5, 3, 2), (3, 7, 0)) - up * s + bump
            lit = gap(x, c) > 0
            for y in list(range(0, round(top) + 1)) + list(range(round(low), H)):
                near = min(abs(y - round(top)), abs(y - round(low)))
                strata = math.sin(y * 0.5 + 1.6 * math.sin(x * TAU * 6 / W) + s * 3)
                color = edge if near < 1 else light if near < 3 + 2 * lit or strata > 0.88 else dark if strata < -0.72 else body
                layer.pixels[x, y] = color
        return lambda x: floor + wave(x, (5, 3, 2), (3, 7, 0)) - max((max(0, 1 - abs(gap(x, c)) / half) ** 1.7 * up) for c, down, up, half in teeth)
    rock(L["far"], [rgb(c) for c in ("5a4a7a", "4c3e6a", "423660", "3a3056")], 38, 172, 46, 1, 44)
    low = rock(L["mid"], [rgb(c) for c in ("54447a", "443664", "382c56", "30264c")], 24, 188, 74, 2, 66)
    for x, w in ((120, 11), (330, 15), (470, 9)):  # des colonnes
        for y in range(20, H):
            half = w * (0.55 + 0.45 * abs((y - 110) / 90) ** 1.6)
            for k in range(-round(half), round(half) + 1):
                ring = math.sin(y * 0.45 + k * 0.12)
                L["mid"].put(x + k, y, rgb("54447a") if k > half - 2 else rgb("30264c") if k < -half * 0.4 or ring < -0.8 else rgb("443664") if ring > 0.7 else rgb("382c56"))
    for x, s, hue in ((52, 13, 0), (196, 17, 1), (262, 10, 0), (404, 16, 0), (500, 11, 1)):
        base = low(x) + 5
        # Eteints : ce ne sont pas des gemmes a ramasser.
        pale, color, dark = (("7cb4cc", "4684a4", "2c5880"), ("b490d8", "7c58b0", "523c88"))[hue]
        for lean, h in ((-0.55, 0.6), (0.6, 0.7), (0, 1)):
            for k in range(round(s * 1.7 * h)):
                part = k / (s * 1.7 * h)
                half = max(0.5, s * 0.2 * (1 if part < 0.7 else (1 - part) / 0.3))
                for w in range(-round(half), round(half) + 1):
                    place = x + lean * k + w, base - k
                    L["mid"].put(*place, rgb(color) if w > 0 else rgb(dark))
                    L["glow"].put(*place, rgb(pale) if w >= 0 else rgb(color))
    rock(L["near"], [rgb(c) for c in ("46386a", "332848", "261d3a", "201832")], 10, 205, 92, 5, 46)

def desert(L):
    streaks(L["drift"], [(40, 120, rgb("fff0d0", 120)), (62, 70, rgb("fff0d0", 90)), (88, 150, rgb("ffe4b8", 110)), (30, 60, rgb("fff0d0", 80)), (112, 90, rgb("ffe0b0", 90))], 4)
    # Des mesas dans la brume.
    layer = L["far"]
    for c, half, h in ((46, 44, 46), (150, 26, 62), (214, 40, 34), (330, 52, 54), (440, 30, 70), (486, 22, 40)):
        for x in range(-half, half + 1):
            top = 190 - h + 2 * math.sin((c + x) * 0.6) - (4 if abs(x) < half * 0.5 else 0)
            for y in range(round(top), 200):
                if abs(x) > half * (0.78 + 0.22 * (y - top) / h):
                    continue
                band = (y - round(top)) // 5 % 3
                color = [rgb("e8a470"), rgb("dc9464"), rgb("e4a06c")][band]
                if x < -half * 0.25 + 2 * math.sin(y * 0.17 + c):
                    color = mix(color, rgb("a86050"), 0.4)
                layer.put(c + x, y, mix(rgb("ffd098"), color, 0.72 - 0.5 * step((y - 130) / 70, x, y, 5)) if y - top > 1 else rgb("ffc890"))
    layer.ground(lambda x: 182 + wave(x, (5, 2, 1), (3, 5, 0)), (rgb("ffe0a8"), rgb("f4c488"), rgb("ecb878")))
    # Les pyramides, assise par assise.
    layer = L["mid"]
    for c, s, base in ((176, 40, 206), (96, 72, 208), (366, 88, 210), (446, 34, 206)):
        for k in range(s):
            y = base - s + k
            for x in range(-k, k + 1):
                edge = x > k * 0.22  # l'arete
                brick = k % 4 == 3 or (x + (k // 4 % 2) * 5) % 10 == 0
                color = rgb("f0c484") if edge else rgb("c48c58")
                if brick:
                    color = mix(color, rgb("8c5838"), 0.28 if edge else 0.2)
                if k < s * 0.16:
                    color = rgb("fff0c0") if edge else rgb("dcb070")
                if x == k:
                    color = rgb("ffe4b0")
                layer.put(c + x, y, mix(color, rgb("f4c890"), 0.55 * step((k / s - 0.35) / 0.65, x, y, 5)))
    for c, h in ((250, 46), (290, 38)):  # deux obelisques
        for k in range(h):
            half = 2 + k // 16
            for x in range(-half, half + 1):
                layer.put(c + x, 206 - h + k, rgb("e8bc80") if x > 0 else rgb("b88458"))
            if k > 6 and k % 5 == 0:
                layer.put(c, 206 - h + k, rgb("986844"))
        layer.rect(c - 1, 205 - h, 2, 3, rgb("fff0c0"))
    near = lambda x: 200 - 15 * abs(math.sin(TAU * 2 * x / W + 0.4)) ** 1.6 + wave(x, (4, 1, 0))
    def ripples(x, y, depth, color):
        # La face a l'ombre, qui se fond dans le sable.
        slope = near(x + 3) - near(x - 3)
        color = mix(color, rgb("b87c4c"), 0.4 * step(-slope / 2.5, x, y, 5) * step(1 - depth / 26, x, y, 5))
        return mix(color, rgb("fff0c4"), 0.35) if depth > 6 and (depth + round(3 * math.sin(x * TAU * 9 / W))) % 9 == 0 else color
    layer = L["near"]
    layer.ground(near, (rgb("fff0c4"), rgb("f0c888"), rgb("dcaa6c")), texture=ripples)
    for c, tall in ((54, 34), (74, 20), (300, 30)):  # des colonnes en ruine
        y = near(c) + 4
        for k in range(tall):
            for x in range(-4, 5):
                layer.put(c + x, y - k, rgb("f8dca4") if x in (2, 3) else rgb("b88454") if x < -2 or x == 0 else rgb("dcae74"))
        layer.rect(c - 6, y - tall - 2, 13, 3, rgb("f0cc90"))
        layer.rect(c - 6, y - tall, 13, 1, rgb("b88454"))

def ice(L):
    stars(L["drift"], 60, rgb("e8f6ff"), 5, 110)
    for x in range(W):  # une aurore, en rideaux
        for k, (base, tall, color) in enumerate((("7cf0c8", 0, 0), ("88b8ff", 0, 0))):
            y0 = 70 - 22 * k + wave(x, (13, 2, k), (6, 5, 2 * k), (2, 13, 0))
            tall = 40 + wave(x, (12, 7, k), (6, 17, 1))
            for y in range(round(y0 - tall), round(y0)):
                part = 1 - (y0 - y) / tall
                power = step(part * (0.75 + 0.25 * math.sin(x * TAU * 32 / W)), x, y, 5)
                if power:
                    L["drift"].put(x, y, rgb(base, round(105 * power)))
    mountains(L["far"], [(40, 96, 74), (120, 70, 60), (196, 110, 86), (286, 80, 70), (370, 104, 84), (456, 78, 70)], 196,
              (rgb("a8cce8"), rgb("90b8dc"), rgb("7ca4d0")), (rgb("c4e2f4"), 0.7, 120), (rgb("f8fdff"), rgb("c4dcf2"), 0.42))
    mountains(L["mid"], [(80, 56, 44), (150, 40, 34), (236, 66, 52), (318, 44, 40), (412, 60, 50), (492, 42, 36)], 208,
              (rgb("d4f0fc"), rgb("a8d8f2"), rgb("84bce4")), (rgb("e0f2fc"), 0.8, 165), rough=3, power=0.9)
    green = [rgb(c) for c in ("7cb8c4", "5c9cb4", "4a84a4", "6c7c98")]
    floor = lambda x: 203 + wave(x, (4, 2, 2), (2, 5, 0))
    dice = random.Random(9)
    for x in range(0, W, 21):
        x, h = x + dice.randint(-7, 7), dice.randint(22, 46)
        if abs(x - 266) > 30:
            conifer(L["near"], x, floor(x) + 2, h, green, (rgb("ffffff"), rgb("cce4f6")))
    c = 262  # un igloo
    L["near"].disc(c, floor(c) + 3, 17, lambda u, v: None if v > 0.1 else rgb("a8cce8") if (round(v * 17) % 5 == 0 or (round(u * 17) + round(v * 17) // 5 * 4) % 8 == 0) else rgb("ffffff") if u - v > 0.6 else rgb("e0f0fb"))
    L["near"].disc(c + 13, floor(c) + 3, 7, lambda u, v: None if v > 0.1 else rgb("3f6ca0") if u * u + v * v < 0.5 else rgb("cce4f6"))
    L["near"].ground(floor, (rgb("ffffff"), rgb("e4f3fc"), rgb("b4d4ee")), deep=14)

def haunted(L):
    stars(L["drift"], 70, rgb("b8b0dc"), 6)
    streaks(L["drift"], [(58, 130, rgb("5c4a80", 150)), (84, 90, rgb("4c3e70", 150)), (36, 80, rgb("54447a", 120)), (104, 160, rgb("4c3e70", 120))], 8)
    hill = lambda x: 176 + wave(x, (10, 2, 1), (5, 5, 0)) - 16 * max(0, 1 - abs(gap(x, 180)) / 70) ** 0.6
    L["far"].ground(hill, (rgb("5c4c84"), rgb("40345f"), rgb("362c54")), (rgb("5a4878"), 0.6, 165))
    # Le manoir sur sa colline.
    colors = rgb("6a5894"), rgb("382c56"), rgb("2c2246")
    y = round(hill(180)) + 4
    for x, w, h in ((150, 60, 26), (142, 15, 44), (202, 17, 38), (172, 13, 58)):
        tower(L["far"], x, y, w, h, colors)
        for k in range(round(w * 0.95)):
            half = (w + 4) / 2 * (1 - k / (w * 0.95))
            L["far"].rect(x + w / 2 - half, y - h - k, 2 * half, 1, rgb("4a3c70"))
            L["far"].rect(x + w / 2 + half - 1, y - h - k, 1, 1, rgb("7c68a8"))
    for x, up in ((147, 34), (208, 28), (176, 46), (163, 14), (190, 14), (176, 22)):
        L["far"].rect(x, y - up, 4, 6, rgb("f0b850"))
        L["far"].rect(x + 2, y - up, 1, 6, rgb("6a4430"))
    floor = lambda x: 196 + wave(x, (4, 3, 0), (3, 7, 1))
    for k, x in enumerate((22, 84, 262, 330, 408, 476)):
        dead_tree(L["mid"], x, floor(x), 62 + 13 * (k * 5 % 4), rgb("342a50"), rgb("4c3e70"), 20 + k)
    L["mid"].ground(floor, (rgb("54467a"), rgb("342a50"), rgb("2a2244")), (rgb("6a5c90"), 0.5, 190))
    dice = random.Random(4)
    for x in range(8, W, 34):  # le cimetiere
        x, h = x + dice.randint(-6, 6), dice.randint(9, 14)
        y = round(floor(x)) + 3
        if dice.random() < 0.45:
            L["mid"].rect(x - 1, y - h - 3, 3, h + 3, rgb("5c5080"))
            L["mid"].rect(x - 4, y - h, 9, 3, rgb("5c5080"))
            L["mid"].rect(x + 1, y - h - 3, 1, h + 3, rgb("7a6ca0"))
        else:
            L["mid"].rect(x - 4, y - h + 3, 9, h - 3, rgb("564a78"))
            L["mid"].disc(x, y - h + 3, 4.4, rgb("564a78"))
            L["mid"].rect(x + 4, y - h + 3, 1, h - 3, rgb("7a6ca0"))
            L["mid"].rect(x - 2, y - h + 5, 4, 1, rgb("3a3058"))
    near = lambda x: 203 + wave(x, (3, 2, 0), (2, 9, 1))
    for k, x in enumerate((40, 104, 262, 318, 384, 456)):
        dead_tree(L["near"], x, near(x), 84 + 12 * (k * 3 % 4), rgb("171128"), rgb("2c2344"), 40 + k)
        if k % 2:  # des yeux dans le noir
            for side in (0, 5):
                L["glow"].rect(x + 22 + side, near(x) - 13 - k, 2, 2, rgb("ffd84c") if k % 4 == 1 else rgb("ff7a5a"))
    for x in range(0, W, 8):  # une grille de fer
        if math.sin(x * 0.03 + 2) > 0:
            y = near(x)
            L["near"].rect(x, y - 13, 1, 14, rgb("1c1530"))
            L["near"].put(x, y - 14, rgb("3a3058"))
            L["near"].rect(x, y - 10, 8, 1, rgb("1c1530"))
    L["near"].ground(near, (rgb("382d56"), rgb("1c1530"), rgb("171128")))

def clouds(L):
    for k, (x, y, s) in enumerate(((60, 52, 9), (190, 84, 12), (300, 36, 8), (430, 66, 13))):
        cloud(L["drift"], x, y, s, (rgb("ffffff", 200), rgb("e8f2fd", 200), rgb("c8def6", 200)), k + 3)
    def sea_of(layer, base, sizes, colors, seed, body):
        dice = random.Random(seed)
        for row in range(3):
            for k, x in enumerate(range(0, W, 40)):
                tone = [mix(c, body, row * 0.12) for c in colors]
                cloud(layer, x + dice.randint(-9, 9) + row * 14, base + row * 13 + dice.randint(-5, 5), dice.uniform(*sizes), tone, seed + k + 31 * row, False)
        for x in range(W):
            for y in range(base + 22, H):
                if not layer.pixels[x, y][3]:
                    layer.pixels[x, y] = body
    for x, h, s in ((70, 0, 26), (90, -26, 20), (74, -46, 14), (380, 0, 28), (400, -30, 22), (384, -54, 15), (376, -70, 9)):  # des cumulus
        cloud(L["far"], x, 176 + h, s, (rgb("f4f9ff"), rgb("dcebfb"), rgb("bcd8f4")), x, False)
    sea_of(L["far"], 172, (13, 21), (rgb("eaf4fe"), rgb("d2e6fa"), rgb("b8d6f4")), 1, rgb("c4def6"))
    # Un arc-en-ciel, et un palais pose sur les nuages.
    for x in range(W):
        for y in range(80, 200):
            far = math.hypot(gap(x, 150), y - 204)
            if 92 < far < 110:
                L["mid"].put(x, y, rgb(("ff9cb0", "ffc890", "fff0a0", "b0ecb0", "a0d0ff", "ccb0f8")[int((110 - far) / 3)], 120))
    wall = rgb("ffffff"), rgb("f4ecfa"), rgb("d0c4e8")
    for x, w, h, roof in ((262, 60, 26, 0), (256, 15, 46, 1), (312, 15, 42, 1), (282, 19, 62, 1)):
        tower(L["mid"], x, 194, w, h, wall)
        if roof:
            for k in range(round(w * 1.3)):
                half = (w + 4) / 2 * (1 - k / (w * 1.3))
                L["mid"].rect(x + w / 2 - half, 194 - h - k, 2 * half, 1, rgb("8cb4f0"))
                L["mid"].rect(x + w / 2, 194 - h - k, half, 1, rgb("b4d4ff"))
            L["mid"].rect(x + w / 2 - 1, 194 - h - w * 1.3 - 6, 1, 7, rgb("f0b838"))
            L["mid"].rect(x + w / 2, 194 - h - w * 1.3 - 6, 6, 3, rgb("ff9cb0"))
        else:
            for k in range(0, w, 8):
                L["mid"].rect(x + k, 194 - h - 4, 5, 4, rgb("f4ecfa"))
        L["mid"].rect(x + w / 2 - 1, 194 - h + 8, 3, 6, rgb("8c9cd0"))
    sea_of(L["mid"], 196, (11, 18), (rgb("ffffff"), rgb("eaf3fd"), rgb("cfe2f8")), 5, rgb("dcebfb"))
    sea_of(L["near"], 212, (12, 21), (rgb("ffffff"), rgb("fbf4fd"), rgb("e4daf4")), 9, rgb("f0eafa"))

def factory(L):
    smoke = rgb("7c7a80", 110), rgb("66666e", 110), rgb("54555e", 110)
    for k, (x, y, s) in enumerate(((30, 58, 17), (140, 40, 12), (244, 74, 19), (356, 48, 14), (456, 80, 17))):
        cloud(L["drift"], x, y, s, smoke, k)
    dice = random.Random(2)
    colors = rgb("6a6c74"), rgb("4c5058"), rgb("42464f")
    x = 0
    while x < W:
        w, h = min(dice.randint(18, 44), W - x), dice.randint(34, 78)
        tower(L["far"], x, 196, w, h, colors)
        if dice.random() < 0.4:  # un toit en dents de scie
            for k in range(0, w - 7, 8):
                for j in range(6):
                    L["far"].rect(x + k + j, 196 - h - j, 8 - j, 1, colors[1])
        x += w
    for x, h in ((58, 116), (76, 100), (228, 124), (398, 110), (418, 128)):  # des cheminees, et leur fumee
        for k in range(h):
            half = 4 + k // 34
            for j in range(-half, half + 1):
                L["far"].put(x + j, 196 - h + k, rgb("a86450") if 4 < k < 10 else colors[0] if j > half - 2 else colors[2] if j < 0 else colors[1])
        for k in range(4):
            L["far"].disc(x - 4 - 7 * k, 192 - h - 9 * k, 5 + 2.4 * k, rgb("8c8a8e", 150 - 26 * k))
    layer, glow = L["mid"], L["glow"]
    colors = rgb("565c6a"), rgb("333945"), rgb("292e39")
    x = 0
    while x < W:
        w, h = min(dice.randint(26, 50), W - x), dice.randint(26, 72)
        tower(layer, x, 206, w, h, colors)
        windows(layer, x + 9, 206 - h + 7, w - 13, h - 8, rgb("ffb648"), rgb("262b35"), dice, glow, (3, 3), (6, 8), 0.42)
        if w > 30 and dice.random() < 0.6:  # un reservoir sur le toit
            layer.rect(x + 9, 206 - h - 12, 13, 9, rgb("3e4552"))
            layer.rect(x + 20, 206 - h - 12, 2, 9, colors[0])
            layer.rect(x + 8, 206 - h - 13, 15, 1, colors[0])
            for leg in (10, 20):
                layer.rect(x + leg, 206 - h - 3, 1, 3, colors[2])
        else:
            layer.rect(x + w // 2, 206 - h - 14, 1, 14, colors[0])
            glow.rect(x + w // 2 - 0, 206 - h - 15, 2, 2, rgb("ff5040"))
        x += w
    dark, face, edge = rgb("1a1e27"), rgb("222732"), rgb("3c4452")
    for x, h in ((40, 40), (176, 52), (344, 44), (470, 36)):  # des silos
        for j in range(26):
            top = 206 - h - round(5 * math.sin(math.pi * j / 25))
            layer = L["near"]
            layer.rect(x + j, top, 1, H - top, edge if j in (22, 23) else dark if j < 8 else face)
            layer.put(x + j, top, edge)
        for k in range(10, h, 12):
            layer.rect(x, 206 - k, 26, 1, dark)
    for y, x0, x1 in ((178, 66, 176), (166, 202, 344), (184, 370, 470)):  # des tuyaux
        L["near"].rect(x0, y, x1 - x0, 1, edge)
        L["near"].rect(x0, y + 1, x1 - x0, 4, face)
        L["near"].rect(x0, y + 5, x1 - x0, 1, dark)
        for x in range(x0 + 14, x1 - 6, 28):
            L["near"].rect(x, y - 1, 4, 8, edge)
            L["near"].rect(x, y - 1, 2, 8, face)
            L["near"].rect(x + 1, y + 7, 2, 206 - y, dark)
    L["near"].ground(lambda x: 201 - (x // 16 % 2), (edge, face, dark), deep=8)

def space(L):
    stars(L["drift"], 150, rgb("ffffff"), 7, 190)
    for x in range(W):  # une nebuleuse
        for y in range(10, 150):
            v = math.sin(TAU * 2 * x / W + y * 0.03) + 0.7 * math.sin(TAU * 5 * x / W - y * 0.06 + 1) + 0.5 * math.sin(TAU * 9 * x / W + y * 0.1)
            power = step((v - 0.5) / 1.6 * (1 - abs(y - 74) / 70), x, y, 4)
            if power > 0:
                L["drift"].put(x, y, rgb("7a4cc8" if v < 1.35 else "d868b0", round(80 * power)))
    mountains(L["far"], [(30, 50, 40), (92, 72, 50), (170, 44, 42), (244, 80, 60), (330, 52, 46), (404, 70, 52), (476, 48, 40)], 196,
              (rgb("6a7098"), rgb("50567c"), rgb("3c4064")), (rgb("585e8c"), 0.6, 140), rough=2.5, power=1.25)
    floor = lambda x: 194 + wave(x, (5, 2, 0), (3, 5, 2))
    layer, glow = L["mid"], L["glow"]
    for c, r in ((110, 22), (142, 13), (360, 26)):  # la base sous ses domes
        y = floor(c) + 4
        layer.disc(c, y, r, lambda u, v: None if v > 0.1 else rgb("d4f4ff") if 0.8 < math.hypot(u, v) and u > 0 or math.hypot(u - 0.35, v + 0.45) < 0.16 else rgb("4a7ca8") if math.hypot(u, v) > 0.88 else rgb("3a6490") if v > -0.45 else rgb("34587f"))
        for k in range(-r + 6, r - 6, 6):
            layer.rect(c + k, y - 8, 4, 8, rgb("56608c"))
            glow.rect(c + k + 1, y - 6, 2, 3, rgb("ffe48c"))
    for x, h in ((166, 44), (326, 36)):  # des antennes
        y = floor(x) + 2
        for k in range(h):
            layer.put(x + (k % 6 < 3), y - k, rgb("8c94b8"))
            layer.put(x + 3 - (k % 6 < 3), y - k, rgb("5c6490"))
        layer.disc(x + 2, y - h, 6, lambda u, v: rgb("c8d0e8") if u + v > 0.1 else rgb("7c84ac") if u + v > -0.3 else None)
        glow.rect(x + 1, y - h - 8, 2, 2, rgb("ff6060"))
    c, y = 232, round(floor(232))  # une fusee
    for k in range(48):
        half = 7 * math.sin(min(1, k / 24) * math.pi / 2)
        for j in range(-round(half), round(half) + 1):
            layer.put(c + j, y - 52 + k, rgb("e07070") if k < 13 else rgb("f4f6ff") if j > half * 0.2 else rgb("a8b0d0"))
    layer.disc(c, y - 30, 3.2, rgb("58a8d8"))
    for side in (-1, 1):
        for k in range(16):
            layer.rect(c + side * 7 - (k // 2 if side < 0 else 0), y - 16 + k, k // 2 + 1, 1, rgb("c85060"))
    layer.ground(floor, (rgb("9ca2c8"), rgb("6c7298"), rgb("565c84")), (rgb("7a80a8"), 0.3, 190))
    near = lambda x: 203 + wave(x, (3, 2, 2), (2, 5, 0))
    layer = L["near"]
    dice = random.Random(3)
    layer.ground(near, (rgb("b4b8d0"), rgb("7c809c"), rgb("5c6080")), deep=18)
    for c, r in ((40, 11), (120, 17), (214, 9), (290, 20), (388, 13), (468, 16)):
        layer.disc(c, near(c) + 5, r, lambda u, v: rgb("c4c8dc") if math.hypot(u, v) > 0.8 and v > 0 else rgb("9498b4") if math.hypot(u, v) > 0.8 else rgb("4c5070") if u > -0.2 else rgb("3e4260"), 0.28)
    for _ in range(14):
        x, r = dice.randrange(W), dice.randint(2, 5)
        layer.disc(x, near(x), r, lambda u, v: rgb("b4b8d0") if u - v > 0.7 else rgb("7c809c") if u > -0.3 else rgb("565a78"))

def candy(L):
    for k, (x, y, s) in enumerate(((50, 60, 14), (170, 34, 10), (270, 82, 12), (390, 98, 15), (470, 40, 9))):
        cloud(L["drift"], x, y, s, (rgb("ffffff"), rgb("ffe4f2"), rgb("fbc4e0")), k)
    # Des montagnes de glace, nappees de coulis.
    layer = L["far"]
    for k, (c, r, scoop, sauce) in enumerate(((44, 46, "fbd0e4", "e88cb4"), (150, 58, "fff0d4", "c08868"), (256, 44, "d8c8f8", "a88ce0"), (352, 60, "fbd0e4", "e88cb4"), (456, 50, "cdeee4", "7cc8b8"))):
        body, sauce = rgb(scoop), rgb(sauce)
        def paint(u, v, body=body, sauce=sauce, k=k):
            drip = -0.42 + 0.16 * math.sin(u * 9 + k) + 0.1 * math.sin(u * 21 + 2 * k)
            color = mix(sauce, WHITE, 0.45) if v < drip else body
            if u < -0.35 + 0.1 * math.sin(v * 12):
                color = mix(color, rgb("d880b0"), 0.28)
            if math.hypot(u - 0.4, v + 0.6) < 0.13:
                color = WHITE
            return mix(color, rgb("fcd4e8"), 0.35)
        layer.disc(c, 196, r, paint, 1.15)
        layer.disc(c + 4, 196 - r * 1.15 - 3, 5, lambda u, v: WHITE if math.hypot(u - 0.3, v + 0.3) < 0.3 else rgb("f0809c"))
    layer.ground(lambda x: 180 + wave(x, (6, 3, 0), (3, 7, 2)), (rgb("ffe0ee"), rgb("f8bcd8"), rgb("f0a8cc")))
    layer = L["mid"]
    floor = lambda x: 192 + wave(x, (5, 2, 2), (3, 5, 0))
    layer.ground(floor, (rgb("ffffff"), rgb("f4b0dc"), rgb("dc94cc")), deep=20)
    for c, w, h in ((84, 34, 24), (232, 28, 20), (424, 38, 26)):  # des maisons en pain d'epices
        y = round(floor(c)) + 4
        layer.rect(c - w // 2, y - h, w, h, rgb("d49468"))
        layer.rect(c - w // 2, y - h, w // 4, h, rgb("b87850"))
        for k in range(w // 2 + 4):
            half = w // 2 + 3 - k
            layer.rect(c - half, y - h - k, 2 * half, 1, WHITE if k < 2 or k % 6 == 0 else rgb("f088b0"))
        for k in range(0, w + 6, 4):  # le glacage goutte
            layer.rect(c - w // 2 - 3 + k, y - h, 2, 2 + k * 3 % 4, WHITE)
        layer.rect(c - 3, y - 13, 7, 13, rgb("8c5040"))
        layer.disc(c + 0.5, y - 13, 3.4, rgb("8c5040"))
        for side in (-w // 3 - 1, w // 3 - 3):
            layer.rect(c + side, y - 16, 5, 5, rgb("fff0a8"))
            layer.rect(c + side + 2, y - 16, 1, 5, WHITE)
    for c, h in ((30, 30), (150, 38), (330, 34), (490, 28)):  # des cupcakes
        y = round(floor(c)) + 4
        for k in range(h // 2):
            half = h * 0.3 + k * -0.12 + 2
            for j in range(-round(half), round(half) + 1):
                layer.put(c + j, y - k, rgb("a0dcf0") if j % 4 < 2 else rgb("78bce0"))
        for k, r in enumerate((h * 0.42, h * 0.31, h * 0.19)):
            layer.disc(c, y - h // 2 - k * h * 0.19, r, lambda u, v: WHITE if u - v > 0.75 else rgb("ffe0ee") if u > -0.4 else rgb("f4b4d4"), 0.6)
        layer.disc(c, y - h * 1.08, 2.6, rgb("f05878"))
    layer = L["near"]
    near = lambda x: 202 + wave(x, (4, 2, 0), (2, 5, 1))
    hues = [("ff9cc4", "f06ca4"), ("a4e0f4", "64bce4"), ("ffe08c", "f8b850"), ("c8f0a8", "8cd07c")]
    dice = random.Random(12)
    for i in range(9):
        c, h, r = i * 57 + dice.randint(4, 22), dice.randint(36, 74), dice.randint(10, 16)
        pale, strong = (mix(rgb(c), rgb("fcd0e4"), 0.35) for c in hues[i % 4])
        y = near(c) + 3
        if i % 3 == 2:  # un sucre d'orge
            for k in range(h):
                layer.rect(c, y - k, 4, 1, rgb("f0587c") if k // 4 % 2 else WHITE)
                layer.put(c, y - k, rgb("d8a0c0"))
            for a in range(0, 180, 3):
                x, up = c + 9 - 7.5 * math.cos(math.radians(a)), y - h - 7.5 * math.sin(math.radians(a))
                for j in range(4):
                    layer.put(x + j - 1, up, rgb("f0587c") if a // 30 % 2 else WHITE)
            continue
        for k in range(h):
            layer.rect(c - 1, y - k, 3, 1, WHITE)
            layer.put(c - 1, y - k, rgb("e4b8d4"))
        def swirl(u, v, pale=pale, strong=strong):
            far, angle = math.hypot(u, v), math.atan2(v, u)
            if far > 0.9:
                return strong
            arm = math.sin(3 * angle + far * 7)
            return WHITE if math.hypot(u - 0.42, v + 0.48) < 0.15 else pale if arm > 0 else mix(WHITE, pale, 0.2) if arm > -0.6 else strong
        layer.disc(c + 0.5, y - h - r + 2, r, swirl)
    layer.ground(near, (rgb("ffffff"), rgb("d8a0e8"), rgb("b880d4")), deep=14,
                 texture=lambda x, y, d, c: rgb(("fff0a0", "a0e8f8", "ffb0cc")[x % 3]) if (x * 7 + y * 13) % 71 == 0 and d > 3 else c)

def ocean(L):
    for x in range(W):  # la lumiere tombe de la surface
        for y in range(0, 190):
            u = x + y * 0.42
            ray = math.sin(TAU * 4 * u / W) + 0.7 * math.sin(TAU * 7 * u / W + 1) + 0.4 * math.sin(TAU * 15 * u / W)
            power = step((ray - 0.55) / 1.3 * (1 - y / 190), x, y, 5)
            if power > 0:
                L["drift"].put(x, y, rgb("c0f4ff", round(74 * power)))
    mountains(L["far"], [(34, 58, 34), (96, 86, 42), (170, 46, 36), (236, 74, 40), (318, 96, 46), (392, 54, 38), (462, 80, 42)], 202,
              (rgb("3a88b4"), rgb("2c74a4"), rgb("246494")), (rgb("2a6ea4"), 0.7, 120), rough=3, power=0.8)
    layer = L["mid"]
    floor = lambda x: 194 + wave(x, (5, 2, 2), (3, 5, 0))
    rock = rgb("2c6c94"), rgb("1f5880"), rgb("184a70")
    for c, r in ((90, 40), (420, 34)):  # des arches de roche
        for x in range(-r, r + 1):
            for y in range(-r - 14, 8):
                far, hole = math.hypot(x / r, y / (r + 12)), math.hypot(x / (r * 0.6), y / (r * 0.72))
                if far + 0.05 * math.sin(x * 0.7) + 0.05 * math.sin(y * 0.6) < 1 and hole > 1:
                    layer.put(c + x, floor(c) + y, rock[0] if far > 0.9 and y < -6 else rock[2] if x < 0 and far < 0.8 else rock[1])
    c, y = 260, round(floor(260)) + 5  # une epave
    for x in range(-44, 45):
        deck = 24 + (x / 44) ** 2 * 11 + x * 0.16
        keel = 22 * (abs(x) / 44) ** 3
        for k in range(round(keel), round(deck)):
            hole = math.hypot((x - 14) / 7, (k - 13) / 5) < 1 or math.hypot((x + 20) / 5, (k - 16) / 4) < 1
            layer.put(c + x, y - k, rgb("123a58") if hole else rgb("4c7c8c") if k > deck - 2 else rgb("245068") if k % 5 == 0 else rgb("33647c"))
    for x, h, lean in ((-14, 62, 0.16), (16, 46, 0.16)):
        layer.line(c + x, y - 20, c + x + h * lean, y - h, rgb("3c6c80"), 3)
        layer.line(c + x - 8, y - h + 14, c + x + 22, y - h + 19, rgb("3c6c80"), 1)
    layer.ground(floor, (rgb("4c94a8"), rgb("245e80"), rgb("1a4c70")), (rgb("2a6a90"), 0.3, 190))
    layer = L["near"]
    near = lambda x: 203 + wave(x, (3, 3, 0), (2, 7, 1))
    dice = random.Random(8)
    for i in range(30):  # des algues
        c, h = i * W // 30 + dice.randint(0, 10), dice.randint(18, 66)
        dark, light = (rgb("12586a"), rgb("1c7c78")) if i % 3 else (rgb("10485f"), rgb("185f70"))
        for k in range(h):
            x = c + math.sin(k / 8 + i) * 3.6 * (0.4 + k / h)
            width = 3 if k < h * 0.7 else 2
            layer.rect(x - 1, near(c) + 4 - k, width, 1, dark)
            layer.put(x + width - 2, near(c) + 4 - k, light)
            if k % 9 == 4 and h > 34:
                side = 1 if k % 18 == 4 else -1
                layer.line(x, near(c) + 4 - k, x + side * 5, near(c) - k, light)
    for i, (c, s) in enumerate(((36, 16), (142, 20), (228, 14), (344, 21), (456, 17))):  # des coraux
        pale, strong = (("c87898", "8c4870"), ("d09058", "94583c"), ("9878c4", "644c90"))[i % 3]
        def coral(x, y, angle, long, width):
            for k in range(round(long)):
                x, y = x + math.cos(angle), y + math.sin(angle)
                for w in range(round(width)):
                    layer.put(x + w, y, rgb(pale) if w == round(width) - 1 else rgb(strong))
            if long > 4:
                coral(x, y, angle - 0.5, long * 0.68, max(2, width - 1))
                coral(x, y, angle + 0.5, long * 0.68, max(2, width - 1))
        coral(c, near(c) + 3, -math.pi / 2, s * 0.55, 4)
    layer.ground(near, (rgb("3c8c94"), rgb("174f6c"), rgb("123c58")), deep=14)

def neon(L):
    stars(L["drift"], 110, rgb("e8c8ff"), 9, 130)
    dice = random.Random(4)
    colors = rgb("5a2f94"), rgb("2a1454"), rgb("211046")
    x = 0
    while x < W:
        w, h = min(dice.randint(15, 34), W - x), dice.randint(48, 118)
        tower(L["far"], x, 200, w, h, colors)
        if w > 20:  # des etages en retrait
            tower(L["far"], x + 5, 200, w - 10, h + dice.randint(6, 16), colors)
            L["far"].rect(x + w // 2, 200 - h - 28, 1, 14, colors[0])
        windows(L["far"], x + 4, 200 - h + 5, w - 6, h - 6, rgb("8a4cc8"), rgb("241250"), dice, None, (1, 2), (4, 5), 0.4)
        x += w
    layer, glow = L["mid"], L["glow"]
    colors = rgb("7a3cc0"), rgb("190c38"), rgb("120828")
    x, k = 0, 0
    while x < W:
        w, h = min(dice.randint(28, 48), W - x), dice.randint(34, 88)
        tower(layer, x, 206, w, h, colors)
        color = rgb(("38e0f0", "ff4ca0", "ffd040")[k % 3])
        windows(layer, x + 9, 206 - h + 8, w - 13, h - 10, rgb("48d8f0") if k % 2 else rgb("e080ff"), rgb("26144c"), dice, glow, (3, 2), (6, 6), 0.4)
        if k % 3 == 0 and w > 30:  # une enseigne
            top = 206 - h - 15
            layer.rect(x + 7, top, w - 14, 12, rgb("120828"))
            for i in range(w - 14):
                for j in range(12):
                    border = i in (0, w - 15) or j in (0, 11)
                    mark = 3 <= j <= 8 and i > 3 and i < w - 18 and (i + j * (k % 2)) % 5 < 2
                    if border or mark:
                        layer.put(x + 7 + i, top + j, mix(color, INK, 0.55))
                        glow.put(x + 7 + i, top + j, color)
            layer.rect(x + 11, top + 12, 1, 3, colors[0])
            layer.rect(x + w - 12, top + 12, 1, 3, colors[0])
        elif k % 3 == 1:  # un tube le long du mur
            layer.rect(x + w - 4, 206 - h + 3, 2, h - 6, mix(color, INK, 0.55))
            glow.rect(x + w - 4, 206 - h + 3, 2, h - 6, color)
        else:
            layer.rect(x + w // 2, 206 - h - 18, 1, 18, colors[0])
            glow.rect(x + w // 2 - 1, 206 - h - 19, 3, 2, rgb("ff4060"))
        x, k = x + w, k + 1
    layer = L["near"]  # la grille, et une barriere de lumiere
    layer.rect(0, 200, W, H - 200, rgb("14092c"))
    for x in range(W):
        for y in range(200, H):
            layer.pixels[x, y] = mix(rgb("3a1458"), rgb("14092c"), step((y - 200) / 16, x, y, 5))
    for k in range(7):
        y = 201 + round(k * k * 0.95 + k)
        layer.rect(0, y, W, 1, rgb("ff4cb4") if k < 3 else rgb("c83498"))
    for c in range(0, W, 32):
        for y in range(201, H):
            layer.put(c + (y - 201) * 0.35 * (1 if c % 64 else -1), y, rgb("c83498"))
    layer.rect(0, 199, W, 1, rgb("ffb0e0"))
    for c in range(20, W, 64):  # des palmiers en ombre
        if c // 64 % 2 == 0:
            for k in range(46):
                layer.rect(c + 5 * (k / 46) ** 2, 200 - k, 2, 1, rgb("3c1c68"))
            for a in range(7):
                angle = math.pi * (1.08 - a * 0.195 + 0.1 * (a % 2))
                for t in range(19):
                    x, y = c + 6 + t * math.cos(angle), 154 - t * math.sin(angle) * 0.75 + (t / 7) ** 2 * 1.6
                    layer.rect(x, y, 2, 1 + (t % 3 > 0) * 2, rgb("3c1c68"))
                    layer.put(x, y - 1, rgb("a838a8"))

def castle(L):
    dark = rgb("6c2428", 170), rgb("541a24", 170), rgb("401420", 170)
    for k, (x, y, s) in enumerate(((30, 48, 17), (150, 70, 14), (270, 38, 19), (400, 84, 16), (480, 30, 12))):
        cloud(L["drift"], x, y, s, dark, k)
    stars(L["drift"], 34, rgb("ff9a5a"), 5, 160)
    peaks = [(50, 66, 60), (140, 104, 84), (236, 58, 56), (330, 78, 66), (420, 118, 92), (500, 60, 50)]
    mountains(L["far"], peaks, 198, (rgb("7a2c34"), rgb("5a2030"), rgb("44182a")), (rgb("a04028"), 0.6, 150), rough=2.5)
    for c, h in ((140, 104), (420, 118)):  # des coulees de lave
        L["far"].rect(c - 7, 198 - h, 15, 3, rgb("ff9a3c"))
        for k, lean in enumerate((-0.25, 0.12, 0.4)):
            for down in range(round(h * (0.75 - 0.17 * k))):
                x = c + lean * down + 2.6 * math.sin(down * 0.22 + 2 * k)
                L["far"].rect(x, 198 - h + down, 3 if down < h * 0.35 else 2, 1, rgb("ffb848") if down < h * 0.3 else rgb("f0642c"))
        for k in range(4):
            L["far"].disc(c + 5 * k - 3, 188 - h - 8 * k, 6 + 2.5 * k, rgb("8c3430", 150 - 28 * k))
    layer, glow = L["mid"], L["glow"]
    colors = rgb("6c2c3c"), rgb("38141f"), rgb("2b0f1a")
    def keep(x, w, h, roof=False, base=206):
        tower(layer, x, base, w, h, colors)
        for y in range(base - h + 6, base, 6):  # les pierres
            for i in range((y // 6 % 2) * 5 + 3, w - 2, 10):
                layer.rect(x + i, y, 4, 1, colors[2] if i > w // 5 else rgb("210b14"))
        if roof:
            for k in range(round(w * 1.25)):
                half = (w + 6) / 2 * (1 - k / (w * 1.25))
                layer.rect(x + w / 2 - half, base - h - k, 2 * half, 1, rgb("4c1a28"))
                layer.rect(x + w / 2 + half * 0.4, base - h - k, half * 0.6, 1, rgb("84303c"))
        else:
            layer.rect(x - 2, base - h - 2, w + 4, 3, colors[1])
            for i in range(-2, w + 2, 7):
                layer.rect(x + i, base - h - 7, 4, 5, colors[1])
                layer.rect(x + i, base - h - 7, 4, 1, colors[0])
    def slit(x, y):
        layer.rect(x, y, 4, 8, rgb("a85428"))
        layer.rect(x + 1, y - 1, 2, 1, rgb("a85428"))
        glow.rect(x, y, 4, 8, rgb("ffae48"))
        glow.rect(x + 1, y - 1, 2, 1, rgb("ffae48"))
    for x, w, h, roof in ((60, 100, 34, False), (52, 24, 78, True), (146, 24, 66, True), (94, 32, 104, True),
                          (300, 90, 30, False), (290, 26, 88, False), (382, 22, 60, True), (232, 20, 48, False), (464, 24, 70, True)):
        keep(x, w, h, roof)
        if h > 40:
            slit(x + w // 2 - 2, 206 - h + 12)
            if h > 75:
                slit(x + w // 2 - 2, 206 - h + 34)
        if h > 85:  # une banniere
            for k in range(26):
                layer.rect(x + 3, 206 - h + 52 + k, 8 if k < 22 else 3, 1, rgb("a42c30") if k % 26 > 1 else rgb("e0a040"))
                if k >= 22:
                    layer.rect(x + 8, 206 - h + 52 + k, 3, 1, rgb("a42c30"))
    layer = L["near"]
    face, edge, shade = rgb("20090f"), rgb("4c1c28"), rgb("17060c")
    layer.rect(0, 194, W, H - 194, face)
    for x in range(0, W, 16):
        layer.rect(x, 186, 9, 8, face)
        layer.rect(x, 186, 9, 1, edge)
        layer.rect(x + 8, 186, 1, 8, edge)
        layer.rect(x + 9, 194, 7, 1, edge)
    for y in range(198, H, 6):
        for x in range((y // 6 % 2) * 8, W, 16):
            layer.rect(x, y, 7, 1, shade)
    for x in range(56, W, 128):  # des torches
        layer.rect(x, 176, 2, 12, rgb("5c3428"))
        for k, (r, color) in enumerate(((4.4, "c8401c"), (3, "ff9a30"), (1.6, "fff0a8"))):
            layer.disc(x + 1, 172 + k, r, rgb(color), 1.3)

def island(L):
    white = rgb("ffffff"), rgb("eaf6fd"), rgb("c0e0f4")
    for k, (x, y, s) in enumerate(((58, 78, 13), (166, 40, 10), (270, 98, 11), (404, 108, 15), (480, 56, 9))):
        cloud(L["drift"], x, y, s, white, k + 5)
    layer = L["far"]
    for c, half, h, volcano in ((250, 58, 30, 0), (66, 74, 46, 0), (408, 92, 84, 1), (150, 36, 18, 0)):
        for x in range(-half, half + 1):
            shape = (1 - abs(x) / half) ** (1.25 if volcano else 0.75)
            top = min(h * shape + 1.6 * math.sin((c + x) * 0.55) * shape, h - 10 if volcano else h)
            for y in range(round(top)):
                fold = math.sin(x * 0.28 + y * 0.12 + c) + 0.6 * math.sin(x * 0.6 - y * 0.2)
                color = rgb("7cc890") if x > half * 0.1 * math.sin(y * 0.2) and fold > -0.5 else rgb("5cae88") if fold > -0.6 else rgb("4a9880")
                if volcano and y > h * 0.62 + 5 * math.sin(x * 0.6):
                    color = rgb("a08c84") if x > 0 else rgb("84747c")
                layer.put(c + x, 177 - y, mix(color, rgb("b4e4ec"), 0.4 - 0.2 * volcano))
        layer.rect(c - half - 5, 175, 2 * half + 10, 2, rgb("fbe8b4"))
    layer.rect(396, 102, 25, 2, rgb("f09058"))  # le cratere fume
    for k in range(5):
        layer.disc(408 - 6 * k, 94 - 9 * k, 5 + 2.2 * k, rgb("ffffff", 170 - 26 * k))
    sea(layer, 177, [rgb(c) for c in ("e0fbff", "9cecf4", "40b4d8", "1c80b8")], 3)
    layer = L["mid"]
    for c, s in ((104, 1.0), (330, 0.7)):  # des voiliers
        y = 190
        for k in range(round(26 * s)):
            layer.rect(c + 1, y - 7 * s - k, round((26 * s - k) * 0.62), 1, rgb("ffffff"))
            layer.rect(c - 1 - round((26 * s - k) * 0.4), y - 5 * s - k * 0.85, round((26 * s - k) * 0.4), 1, rgb("ffd0c0"))
        layer.rect(c, y - 34 * s, 1, 30 * s, rgb("8c6450"))
        for k in range(round(7 * s)):
            layer.rect(c - 15 * s + k * 1.2, y - 6 * s + k, 31 * s - 2.4 * k, 1, rgb("f07860") if k else rgb("ffc0a0"))
        layer.rect(c - 14 * s, y + 1, 30 * s, 1, rgb("c8f6fa"))
    for c in (214, 238, 440):  # des cases sur pilotis
        y = 188
        for leg in (-9, -2, 7):
            layer.rect(c + leg, y - 8, 2, 13, rgb("8c6450"))
        layer.rect(c - 11, y - 9, 23, 2, rgb("c89868"))
        layer.rect(c - 8, y - 19, 17, 10, rgb("d8b080"))
        layer.rect(c - 8, y - 19, 5, 10, rgb("b08860"))
        layer.rect(c, y - 16, 4, 7, rgb("6c4c40"))
        for k in range(10):
            layer.rect(c - 12 + k, y - 18 - k, 25 - 2 * k, 1, rgb("e8c878") if k % 3 else rgb("bc9850"))
    near = lambda x: 203 + wave(x, (3, 2, 1), (2, 5, 0))
    layer = L["near"]
    for i, c in enumerate((34, 104, 214, 296, 356, 470)):
        for lift in (-W, 0, W):
            draw_palm(ImageDraw.Draw(layer.img), c + lift, round(near(c)) + 3, 42 + i * 13 % 32, FAR_PALM, 0, i % 2)
    layer.pixels = layer.img.load()
    for c in (70, 160, 262, 420):  # des buissons
        for k, (a, r) in enumerate(((-9, 7), (0, 10), (9, 7))):
            layer.disc(c + a, near(c) + 1, r, lambda u, v: rgb("90d890") if u - v > 0.85 else rgb("5cb88c") if u - v > -0.1 else rgb("44987c"))
    layer.ground(near, (rgb("fffbe0"), rgb("f0d8a0"), rgb("d8b880")), deep=14)

def ship(layer, x, y, s, hull, sail, lights=None):
    light, body, dark = hull
    for k in range(round(15 * s)):  # la coque
        a, b = -31 * s + k * 0.6, 33 * s - k * 0.75
        layer.rect(x + a, y - 14 * s + k, b - a, 1, light if k < 1 or round(k / s) == 6 else body if k < 9 * s else dark)
    layer.rect(x - 32 * s, y - 23 * s, 17 * s, 10 * s, body)
    layer.rect(x - 33 * s, y - 24 * s, 19 * s, 1, light)
    layer.rect(x + 24 * s, y - 18 * s, 10 * s, 5 * s, body)
    layer.line(x + 32 * s, y - 17 * s, x + 48 * s, y - 25 * s, body, 2)
    for mx, h in ((-13, 54), (8, 64), (25, 44)):
        layer.rect(x + mx * s, y - h * s, max(1, 2 * s), (h - 13) * s, body)
        for low, high, half in ((0.33, 0.62, 13), (0.68, 0.93, 9)):
            for k in range(round((high - low) * h * s)):
                part = k / ((high - low) * h * s)
                wide = half * s * (0.86 + 0.14 * part)
                puff = 3.4 * s * math.sin(math.pi * part)
                top = y - high * h * s + k
                layer.rect(x + mx * s - wide + puff, top, 2 * wide, 1, sail[0] if part < 0.85 else sail[1])
                layer.rect(x + mx * s - wide + puff, top, wide * 0.6, 1, sail[1])
        layer.rect(x + mx * s, y - h * s - 3 * s, 7 * s, 3 * s, dark)
    if lights:
        for k in range(3):
            layer.rect(x - 28 * s + 5 * k * s, y - 19 * s, 2, 3, lights)

def pirate(L):
    warm = rgb("ffb888", 190), rgb("d87c84", 190), rgb("9c5480", 190)
    for k, (x, y, s) in enumerate(((40, 82, 13), (150, 50, 11), (262, 100, 15), (376, 112, 12), (476, 62, 12))):
        cloud(L["drift"], x, y, s, warm, k + 2)
    streaks(L["drift"], [(34, 110, rgb("c86c88", 130)), (128, 140, rgb("ffb080", 120))], 3)
    layer = L["far"]
    hull, sail = (rgb("8c4c68"), rgb("6c385c"), rgb("582e54")), (rgb("d8848c"), rgb("b0647c"))
    ship(layer, 90, 181, 0.75, hull, sail)
    ship(layer, 446, 181, 0.6, hull, sail)
    for c, half, h in ((250, 48, 34), (296, 26, 20)):  # l'ile au crane
        for x in range(-half, half + 1):
            for y in range(round(h * (1 - (abs(x) / half) ** 2.2) + 2 * math.sin(x * 0.7))):
                layer.put(c + x, 179 - y, rgb("7a4468") if x > 4 * math.sin(y * 0.4) else rgb("643a60"))
    for a, b, r in ((238, 162, 5), (258, 162, 5)):
        layer.disc(a, b, r, rgb("3c2448"))
    layer.rect(246, 168, 4, 4, rgb("3c2448"))
    for k in range(4):
        layer.rect(238 + 6 * k, 174, 3, 5, rgb("3c2448"))
    sea(layer, 179, [rgb(c) for c in ("ffc890", "f0988c", "7a4678", "3c2c60")], 6, (360, rgb("ffc078")))
    layer = L["mid"]
    ship(layer, 190, 204, 1.35, (rgb("7c4458"), rgb("4c2a48"), rgb("38203e")), (rgb("b86478"), rgb("8c4868")), rgb("ffd070"))
    for c, h in ((350, 34), (372, 22), (20, 28), (482, 18)):  # des recifs
        for k in range(h + 8):
            half = 3 + k * 0.42 + 1.5 * math.sin(k * 0.8 + c)
            for x in range(-round(half), round(half) + 1):
                layer.put(c + x, 200 - h + k, rgb("7c4c70") if x > half * 0.3 else rgb("4c3058") if x > -half * 0.4 else rgb("3c264c"))
    crest = lambda x: 199 - 5 * abs(math.sin(TAU * 5 * x / W)) ** 0.7
    layer.ground(crest, (rgb("e08c90"), rgb("5c3c70"), rgb("443060")), deep=18)
    near = lambda x: 207 - 7 * abs(math.sin(TAU * 4 * x / W + 0.7)) ** 0.7 + wave(x, (2, 1, 0))
    def foam(x, y, depth, color):
        return mix(color, rgb("a87ca8"), 0.5) if depth in (7, 12) and math.sin(x * TAU * 20 / W + depth) > 0.4 else color
    L["near"].ground(near, (rgb("c490b4"), rgb("40306c"), rgb("2c2454")), deep=14, texture=foam)

# ---------------------------------------------------------- Le ciel et l'astre
SKIES = {
    "meadow": ("4c98e8", "7cc0f4", "b8e4f8", "fff0d0"), "cave": ("181430", "241c3e", "382a54", "7a3438"),
    "desert": ("f0905c", "f8b06c", "fcd090", "fff0c4"), "ice": ("244c90", "4c84c4", "94c8e8", "e0f4fc"),
    "haunted": ("0e0b20", "1e1838", "38285a", "5c4070"), "clouds": ("3c80dc", "74b4f4", "b8dcfa", "fbdcec"),
    "factory": ("23272f", "3a3e47", "5c5450", "a06c4c"), "space": ("04050e", "0a0d22", "161a42", "2c2a60"),
    "candy": ("f49ccc", "fbc0dc", "fddce8", "fff4dc"), "ocean": ("58bcdc", "2c88bc", "1c649c", "14487c"),
    "neon": ("090516", "1a0c38", "44145c", "a42880"), "castle": ("14060e", "34101c", "6c1c20", "c4502c"),
    "island": ("2490e4", "5cbcf4", "a4e0f8", "fff4d4"), "pirate": ("24194a", "643468", "c45c70", "ffb468"),
}

def sky(name):
    """Une colonne de bandes, etiree sur toute la largeur."""
    colors = [rgb(c) for c in SKIES[name]]
    img = Image.new("RGBA", (1, H))
    for y in range(H):
        t = min((y // 6 * 6) / (FLOOR - 6), 0.999) * (len(colors) - 1)
        img.putpixel((0, y), mix(colors[int(t)], colors[int(t) + 1], t % 1))
    return img

# Rayon, reflet, corps, ombre, halo.
ORBS = {
    "meadow": (19, "fffbd8", "ffe468", "ffc03c", "fff0a8"), "desert": (22, "ffffff", "fff2c0", "ffd88c", "fff0c0"),
    "ice": (18, "ffffff", "eef8ff", "bcdcf2", "d8f0ff"), "haunted": (27, "fffae0", "f0e4b0", "ccb884", "e8dca8"),
    "clouds": (21, "fffbe0", "ffe684", "ffc454", "fff0b8"), "factory": (21, "f0a880", "d47c50", "a85840", "d88058"),
    "space": (29, "a8dcf8", "4c94dc", "2c5ca8", "68a8e8"), "candy": (23, "fff0f4", "ffb8d0", "f088b0", "ffd0e0"),
    "ocean": (17, "ffffff", "d4f6fc", "9cdcf0", "c8f4ff"), "neon": (31, "ffe068", "ff8060", "e82c90", "ff50a8"),
    "castle": (27, "ff8c58", "e04830", "a0242c", "e84c34"), "island": (22, "ffffe8", "fff08c", "ffcc54", "fff4b8"),
    "pirate": (29, "ffecb0", "ffb868", "f07c54", "ffb070"),
}

def orb(name):
    r, *colors = ORBS[name]
    shine, body, shade, halo = map(rgb, colors)
    img = Image.new("RGBA", (96, 96))
    for x in range(96):
        for y in range(96):
            dx, dy = x - 47.5, y - 47.5
            far, angle = math.hypot(dx, dy), math.atan2(dy, dx)
            if far <= r:
                lit = math.hypot(dx + r * 0.3, dy + r * 0.35) / r
                color = shine if step((lit - 0.3) / 0.2, x, y, 2) < 0.5 else body if step((lit - 0.95) / 0.2, x, y, 2) < 0.5 else shade
                if name in ("haunted", "ice"):  # des crateres
                    for a, b, c in ((8, -7, 5), (-3, 11, 4), (13, 9, 3), (-12, -2, 3), (3, 1, 2)):
                        gap_ = math.hypot(dx - a * r / 27, dy - b * r / 27) / (c * r / 27)
                        color = mix(color, shade, 0.75) if gap_ < 0.8 else mix(color, WHITE, 0.4) if gap_ < 1.1 and dx - a > 0 else color
                elif name == "space":  # des continents, des nuages
                    land = math.sin(dx * 0.17 + 1) + math.sin(dy * 0.21 + dx * 0.09) + 0.6 * math.sin(dx * 0.4 - dy * 0.3)
                    if land > 0.75:
                        color = rgb("a4e098") if lit < 0.6 else rgb("5cb47c") if lit < 1.05 else rgb("34788c")
                    if math.sin(dy * 0.55 + 1.5 * math.sin(dx * 0.14)) > 0.9:
                        color = mix(color, WHITE, 0.65)
                elif name == "candy" and math.sin(dy * 0.5 + dx * 0.12) > 0.55:
                    color = mix(color, WHITE, 0.5)
                elif name == "neon":  # un soleil coupe en bandes
                    t = (dy + r) / (2 * r)
                    color = mix(rgb("ffe068"), rgb("ff3c98"), step(t, x, y, 8))
                    if dy > 2 and (dy - 2) % 6 < 1 + (dy - 2) / 9:
                        continue
                elif name == "castle" and math.sin(dx * 0.3 + 2 * math.sin(dy * 0.17)) > 0.86:
                    color = mix(color, rgb("ffb060"), 0.6)
            elif name == "meadow" and r + 4 < far < r + 12 + 2 * math.cos(angle * 8) and math.cos(angle * 16) > 0.35:
                color = rgb("ffe884", 225)
            elif far < r + 5:
                color = halo[:3] + (92,)
            elif far < r + 10 or name == "meadow" and far < 46 and far < r + 18:
                color = halo[:3] + (52,)
            elif far < min(r + 16, 47):
                color = halo[:3] + (24,)
            else:
                continue
            img.putpixel((x, y), color)
    if name == "candy":  # son anneau passe devant et derriere
        for a in range(720):
            t = TAU * a / 720
            for k in range(4):
                x, y = 47.5 + (38 + k) * math.cos(t), 47.5 + (9 + k * 0.5) * math.sin(t) - 0.22 * (38 + k) * math.cos(t)
                if math.sin(t) > 0 or math.hypot(x - 47.5, y - 47.5) > r:
                    if 0 <= x < 95 and 0 <= y < 95:
                        img.putpixel((round(x), round(y)), rgb(("fff8e4", "ffe4b8", "ffffff", "f8d0a8")[k]))
    return img

# ------------------------------------------------------- Les palmiers et le mat
NEAR_PALM = ("d8a868", "b07c48", "80542f", "a8ec78", "4cb858", "2c8450")
FAR_PALM = ("dcb480", "bc9064", "98704c", "a0e098", "5cbc84", "409878")

def draw_palm(d, x, y, h, colors, wind=0.0, flip=False):
    """Un palmier penche, pose en (x, y). `wind` : ou en est la rafale, de 0 a 1."""
    pale, wood, dark, light, leaf, shade = map(rgb, colors)
    side = -1 if flip else 1
    sway = math.sin(wind * TAU)
    lean = lambda k: side * (8 + 2.4 * sway * side) * (k / h) ** 2
    for k in range(h):
        px, wide = x + round(lean(k)), 3 if k < h * 0.25 else 2
        d.line([px - 2, y - k, px + wide - 1, y - k], fill=wood)
        d.point((px + wide - 1, y - k), fill=pale)
        d.point((px - 2, y - k), fill=dark)
        if k % 4 == 0:  # les anneaux du tronc
            d.line([px - 2, y - k, px + wide - 2, y - k], fill=dark)
    tx, ty = x + round(lean(h)), y - h
    # Les palmes ondulent l'une apres l'autre : celles du fond d'abord.
    for i, (dx, dy, back) in enumerate(((-17, -9, 1), (15, -10, 1), (-23, 4, 0), (22, 5, 0), (-9, -14, 0), (8, -14, 0), (-14, 12, 0), (15, 12, 0))):
        dx, dy = dx + 1.5 * sway, dy + 2.2 * math.sin(wind * TAU - i * 1.1)
        for t in range(25):
            k = t / 24
            px, py = tx + dx * k, ty + dy * k + 9 * k * k
            long = round((3.6 if t % 3 else 5) * math.sin(math.pi * min(1, k * 0.85 + 0.15)) ** 0.8)
            d.line([px, py, px, py + long], fill=shade if back else leaf)
            if long > 2 and not back:
                d.point((px, py + long), fill=shade)
            d.point((px, py), fill=leaf if back else light)
    for a, b in ((-3, 2), (2, 3), (-1, 5)):
        d.ellipse([tx + a - 1, ty + b - 1, tx + a + 2, ty + b + 2], fill=rgb("7a4a2c"))
        d.point((tx + a + 1, ty + b), fill=rgb("c08858"))

def palm(wind):
    img = Image.new("RGBA", (60, 80))
    draw_palm(ImageDraw.Draw(img), 24, 79, 56, NEAR_PALM, wind)
    return img

def mast(wind=0.0):
    """Un mat, sa vigie, deux voiles et le drapeau noir : 96x144. `wind` : ou
    en est la rafale, de 0 a 1."""
    turn = wind * TAU
    swell = math.sin(turn)
    img = Image.new("RGBA", (96, 144))
    d = ImageDraw.Draw(img)
    pale, wood, dark = rgb("c08850"), rgb("8a5a38"), rgb("5f3b26")
    for y0, y1, x0 in ((20, 0, 47), (143, 34, 14), (143, 34, 81)):  # les haubans
        if y0 == 143:
            d.line([x0, y0, 47, y1], fill=rgb("5c4840"))
    d.rectangle([45, 6, 50, 143], fill=wood, outline=INK)
    d.line([49, 8, 49, 143], fill=dark)
    d.line([46, 8, 46, 143], fill=pale)
    for y in range(120, 142, 8):
        d.line([46, y, 49, y], fill=rgb("e8d8b0"))
    for top, half, height in ((34, 30, 34), (76, 42, 42)):
        # La vergue tient le haut ; le bas ondule, et le milieu se gonfle.
        for x in range(48 - half, 48 + half + 1):
            across = (x - 48) / half
            hem = top + height - round(4 * (1 - across * across)) + round(1.6 * math.sin(turn - x * 0.09))
            for y in range(top, hem + 1):
                down = (y - top) / height
                pull = 2.2 * math.sin(math.pi * down) * (0.6 + 0.4 * swell)
                fold = math.sin((x + pull * 2) * 0.52 + 1.2 * math.sin(down * 3 + turn))
                color = rgb("fbf3dc") if fold > 0.35 else rgb("ecdfc0") if fold > -0.55 else rgb("d2c09a")
                if down > 0.8 or across < -0.8:
                    color = mix(color, rgb("a88c6c"), 0.35)
                edge = x in (48 - half, 48 + half) or y == hem
                img.putpixel((max(0, min(95, x + (round(pull * 0.6) if abs(across) < 1 else 0))), y), INK if edge else color)
        if half == 42:  # un rapiecage
            d.rectangle([72, 100, 79, 106], fill=rgb("d8a878"), outline=rgb("8c6848"))
        d.rectangle([48 - half - 4, top - 2, 48 + half + 4, top + 1], fill=wood, outline=INK)
        d.line([48 - half - 3, top - 1, 48 + half + 3, top - 1], fill=pale)
        for x in range(48 - half + 3, 48 + half, 9):  # les cordages
            d.line([x, top - 2, x, top + 2], fill=rgb("f0e4c0"))
    # La tete de mort de la grande voile suit la toile.
    s = round(1.4 * swell)
    for x0, y0, x1, y1 in ((32, 107, 64, 89), (32, 89, 64, 107)):
        d.line([x0 + s, y0, x1 + s, y1], fill=INK, width=3)
        for x, y in ((x0, y0), (x1, y1)):
            d.ellipse([x + s - 2, y - 2, x + s + 2, y + 2], fill=INK)
    d.ellipse([38 + s, 84, 58 + s, 102], fill=INK)
    d.rectangle([42 + s, 99, 54 + s, 107], fill=INK)
    cloth = rgb("fbf3dc")
    d.rectangle([42 + s, 91, 46 + s, 95], fill=cloth)
    d.rectangle([50 + s, 91, 54 + s, 95], fill=cloth)
    d.point([(42 + s, 91), (54 + s, 91)], fill=INK)
    d.rectangle([47 + s, 97, 49 + s, 99], fill=cloth)
    for x in (45, 48, 51):
        d.line([x + s, 103, x + s, 106], fill=cloth)
    d.rectangle([38, 22, 57, 30], fill=wood, outline=INK)  # la vigie
    d.line([39, 23, 56, 23], fill=pale)
    for x in range(41, 57, 4):
        d.line([x, 24, x, 29], fill=dark)
    d.rectangle([36, 20, 59, 22], fill=wood, outline=INK)
    # Le drapeau, colonne par colonne : il claque plus fort au bout.
    flag = Image.new("RGBA", (26, 14))
    f = ImageDraw.Draw(flag)
    f.polygon([(0, 1), (25, 1), (20, 7), (25, 13), (0, 13)], fill=INK)
    f.line([1, 2, 22, 2], fill=rgb("4c3c5c"))
    f.rectangle([8, 4, 12, 7], fill=cloth)
    f.point([(9, 6), (11, 6)], fill=INK)
    f.line([6, 10, 14, 10], fill=cloth)
    for x in range(26):
        lift = round(3.4 * min(x / 14, 1) * math.sin(turn - x * 0.32))
        img.alpha_composite(flag.crop((x, 0, x + 1, 14)), (51 + x if 51 + x < 96 else 95, 5 + lift))
    return img

def strip(name, frames):
    w, h = frames[0].width + 2, frames[0].height + 2
    img = Image.new("RGBA", (w * len(frames), h))
    for i, frame in enumerate(frames):
        img.paste(frame, (w * i + 1, 1))
    img.save(f"assets/{name}.png", optimize=True)

def draw(name):
    parts = {part: Layer() for part in ("drift", "far", "mid", "glow", "near")}
    globals()[name](parts)
    if name != "cave":
        parts["near"].fade()
    images = {part: layer.img for part, layer in parts.items() if layer.img.getbbox()}
    images["sky"] = sky(name)
    if name in ORBS:
        images["orb"] = orb(name)
    for part, img in images.items():
        img.save(f"assets/background/{NAMES.get(name, {}).get(part, f'{name}_{part}')}.png", optimize=True)

if __name__ == "__main__":
    os.makedirs("assets/background", exist_ok=True)
    with ProcessPoolExecutor(4) as pool:
        list(pool.map(draw, sys.argv[1:] or SKIES))
    strip("palm", [palm(i / 8) for i in range(8)])
    strip("mast", [mast(i / 8) for i in range(8)])
    print("Decors generes dans assets/")
