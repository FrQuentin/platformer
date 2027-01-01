"""Dessine les ciels des quatorze mondes dans assets/background/, les palmiers et
les mats (pip install pillow).

Par monde, du plus loin au plus pres : le ciel, l'astre, puis ce qui derive
(drift). Les paysages, devant, viennent de generate_depth.py. La prairie et la
grotte gardent leurs anciens noms : voir NAMES.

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
    "meadow": {"sky": "sky", "orb": "sun", "drift": "clouds"},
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

# ----------------------------------------------------------------- Les mondes
def meadow(L):
    white = rgb("ffffff"), rgb("e6f1fb"), rgb("bcd6ee")
    for k, (x, y, s) in enumerate(((44, 66, 14), (152, 32, 9), (236, 88, 11), (322, 50, 17), (446, 78, 10), (398, 24, 7))):
        cloud(L["drift"], x, y, s, white, k)

def cave(L):
    pass  # pas de ciel sous terre

def desert(L):
    streaks(L["drift"], [(40, 120, rgb("fff0d0", 120)), (62, 70, rgb("fff0d0", 90)), (88, 150, rgb("ffe4b8", 110)), (30, 60, rgb("fff0d0", 80)), (112, 90, rgb("ffe0b0", 90))], 4)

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

def haunted(L):
    stars(L["drift"], 70, rgb("b8b0dc"), 6)
    streaks(L["drift"], [(58, 130, rgb("5c4a80", 150)), (84, 90, rgb("4c3e70", 150)), (36, 80, rgb("54447a", 120)), (104, 160, rgb("4c3e70", 120))], 8)

def clouds(L):
    for k, (x, y, s) in enumerate(((60, 52, 9), (190, 84, 12), (300, 36, 8), (430, 66, 13))):
        cloud(L["drift"], x, y, s, (rgb("ffffff", 200), rgb("e8f2fd", 200), rgb("c8def6", 200)), k + 3)

def factory(L):
    smoke = rgb("7c7a80", 110), rgb("66666e", 110), rgb("54555e", 110)
    for k, (x, y, s) in enumerate(((30, 58, 17), (140, 40, 12), (244, 74, 19), (356, 48, 14), (456, 80, 17))):
        cloud(L["drift"], x, y, s, smoke, k)

def space(L):
    stars(L["drift"], 150, rgb("ffffff"), 7, 190)
    for x in range(W):  # une nebuleuse
        for y in range(10, 150):
            v = math.sin(TAU * 2 * x / W + y * 0.03) + 0.7 * math.sin(TAU * 5 * x / W - y * 0.06 + 1) + 0.5 * math.sin(TAU * 9 * x / W + y * 0.1)
            power = step((v - 0.5) / 1.6 * (1 - abs(y - 74) / 70), x, y, 4)
            if power > 0:
                L["drift"].put(x, y, rgb("7a4cc8" if v < 1.35 else "d868b0", round(80 * power)))

def candy(L):
    for k, (x, y, s) in enumerate(((50, 60, 14), (170, 34, 10), (270, 82, 12), (390, 98, 15), (470, 40, 9))):
        cloud(L["drift"], x, y, s, (rgb("ffffff"), rgb("ffe4f2"), rgb("fbc4e0")), k)

def ocean(L):
    for x in range(W):  # la lumiere tombe de la surface
        for y in range(0, 190):
            u = x + y * 0.42
            ray = math.sin(TAU * 4 * u / W) + 0.7 * math.sin(TAU * 7 * u / W + 1) + 0.4 * math.sin(TAU * 15 * u / W)
            power = step((ray - 0.55) / 1.3 * (1 - y / 190), x, y, 5)
            if power > 0:
                L["drift"].put(x, y, rgb("c0f4ff", round(74 * power)))

def neon(L):
    stars(L["drift"], 110, rgb("e8c8ff"), 9, 130)

def castle(L):
    dark = rgb("6c2428", 170), rgb("541a24", 170), rgb("401420", 170)
    for k, (x, y, s) in enumerate(((30, 48, 17), (150, 70, 14), (270, 38, 19), (400, 84, 16), (480, 30, 12))):
        cloud(L["drift"], x, y, s, dark, k)
    stars(L["drift"], 34, rgb("ff9a5a"), 5, 160)

def island(L):
    white = rgb("ffffff"), rgb("eaf6fd"), rgb("c0e0f4")
    for k, (x, y, s) in enumerate(((58, 78, 13), (166, 40, 10), (270, 98, 11), (404, 108, 15), (480, 56, 9))):
        cloud(L["drift"], x, y, s, white, k + 5)

def pirate(L):
    warm = rgb("ffb888", 190), rgb("d87c84", 190), rgb("9c5480", 190)
    for k, (x, y, s) in enumerate(((40, 82, 13), (150, 50, 11), (262, 100, 15), (376, 112, 12), (476, 62, 12))):
        cloud(L["drift"], x, y, s, warm, k + 2)
    streaks(L["drift"], [(34, 110, rgb("c86c88", 130)), (128, 140, rgb("ffb080", 120))], 3)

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

# Les trous des voiles, selon leur hauteur : x depuis le mat, y depuis la vergue,
# et leurs rayons. Jamais dans la tete de mort.
TEARS = {34: ((-17, 20, 4, 5), (15, 33, 4, 9), (21, 12, 2, 3)), 42: ((-33, 41, 5, 12), (-28, 14, 3, 4), (20, 42, 4, 9), (36, 30, 3, 4))}
ALGAE = {30: ((-27, 12), (-24, 19), (-21, 9), (11, 8), (14, 15), (17, 10)),
         42: ((-39, 14), (-36, 24), (-33, 17), (-30, 9), (8, 7), (26, 13), (29, 26), (32, 19), (35, 10))}

def torn(x, y, height):
    """2 : dans un trou de la voile ; 1 : a son bord."""
    found = 0
    for a, b, wide, tall in TEARS[height]:
        far = math.hypot((x - a) / wide, (y - b) / tall) + 0.16 * math.sin(x * 2.3 + y * 1.1)
        found = max(found, 2 if far < 0.85 else 1 if far < 1.15 else 0)
    return found

def drape(img, x, top, long, phase):
    """Un brin d'algue mouillee."""
    for k in range(long):
        place = x + round(1.6 * k / 14 * math.sin(phase - k * 0.25))
        for i, color in enumerate(("62b04a", "2c6a3c")):
            if 0 <= place + i < img.width:
                img.putpixel((place + i, top + k), rgb("b0e078" if k == long - 1 else color))

def mast(wind=0.0):
    """Un vieux mat, sa vigie, deux voiles trouees et le drapeau noir, avec des
    algues echouees dessus : 96x144. `wind` : ou en est la rafale, de 0 a 1."""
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
                color = rgb("e4dfc4") if fold > 0.35 else rgb("cdc6a4") if fold > -0.55 else rgb("aea682")
                # L'humidite verdit le bas et les coins.
                damp = 0.5 * (down * 1.15 + 0.3 * math.sin(x * 0.4) - 0.45)
                color = mix(color, rgb("6f8a58"), max(0, min(0.55, damp)))
                if down > 0.8 or across < -0.8:
                    color = mix(color, rgb("a88c6c"), 0.35)
                edge = x in (48 - half, 48 + half) or y == hem
                tear = torn(x - 48, y - top, height)
                if tear == 2:
                    continue
                edge = edge or tear == 1
                img.putpixel((max(0, min(95, x + (round(pull * 0.6) if abs(across) < 1 else 0))), y), INK if edge else color)
        if half == 42:  # un rapiecage
            d.rectangle([72, 100, 79, 106], fill=rgb("d8a878"), outline=rgb("8c6848"))
        d.rectangle([48 - half - 4, top - 2, 48 + half + 4, top + 1], fill=wood, outline=INK)
        d.line([48 - half - 3, top - 1, 48 + half + 3, top - 1], fill=pale)
        for x in range(48 - half + 3, 48 + half, 9):  # les cordages
            d.line([x, top - 2, x, top + 2], fill=rgb("f0e4c0"))
        for i, (x, long) in enumerate(ALGAE[half]):  # les algues, sur la vergue
            drape(img, 48 + x, top - 2, long, turn + i * 0.8)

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
    parts = {"drift": Layer()}
    globals()[name](parts)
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
