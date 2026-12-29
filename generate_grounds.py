"""Dessine le sol des quatorze mondes (pip install pillow) :
- assets/grounds.png : par monde, une grande texture de 4 x 4 cases, qui se
  raccorde avec elle-meme. Une colonne par place dans la texture et par bords
  visibles (dessus, gauche, droite, dessous), puis les pentes ;
- assets/tufts.png : les petites touffes posees dessus, quatre par monde, en
  huit images dans le vent, puis pliees a gauche et a droite.
Voir `ground` et `tuft` dans src/art.rs. A lancer avant generate_story.py,
generate_previews.py et generate_achievements.py."""
import math, random
from PIL import Image, ImageDraw

WORLDS = ["meadow", "cave", "desert", "ice", "haunted", "clouds", "factory", "space", "candy", "ocean", "neon", "castle",
          "island", "pirate"]
N, SIDE = 16, 64
TOP, LEFT, RIGHT, BOTTOM = 1, 2, 4, 8
FRAMES = 8

def rgb(text):
    return tuple(int(text[i:i + 2], 16) for i in (0, 2, 4))

def mix(a, b, t):
    return tuple(round(a[i] + (b[i] - a[i]) * t) for i in range(3))

INK, WHITE = rgb("231928"), (255, 255, 255)

class Texture:
    """Une image de 64 x 64 dont les bords se rejoignent."""
    def __init__(self, base):
        self.base = rgb(base)
        self.pixels = {(x, y): self.base for x in range(SIDE) for y in range(SIDE)}

    def put(self, x, y, color):
        self.pixels[(int(x) % SIDE, int(y) % SIDE)] = color

    def get(self, x, y):
        return self.pixels[(int(x) % SIDE, int(y) % SIDE)]

    def shade(self, x, y, part):
        """Eclaircit (positif) ou assombrit ce pixel."""
        self.put(x, y, mix(self.get(x, y), WHITE if part > 0 else INK, abs(part)))

    def box(self, x, y, w, h, color):
        for i in range(w):
            for j in range(h):
                self.put(x + i, y + j, color)

    def pebble(self, x, y, w, h, color):
        """Un caillou arrondi, eclaire en haut, avec son ombre."""
        for i in range(w):
            for j in range(h):
                if (i in (0, w - 1)) and (j in (0, h - 1)) and w > 2 and h > 2:
                    continue
                tone = 0.35 if j == 0 else -0.25 if j == h - 1 else 0
                self.put(x + i, y + j, mix(color, WHITE if tone > 0 else INK, abs(tone)))

    def stones(self, count, seed, joint, light=0.22, dark=0.18, spread=0.05):
        """Des pierres irregulieres, serrees les unes contre les autres."""
        rng = random.Random(seed)
        centers = []
        while len(centers) < count:  # assez loin les uns des autres
            best = max(((rng.random() * SIDE, rng.random() * SIDE) for _ in range(12)),
                       key=lambda p: min([self.gap(p, c)[0] for c in centers] or [0]))
            centers.append(best)
        tones = [rng.uniform(-spread, spread) for _ in centers]
        owner = {}
        for x in range(SIDE):
            for y in range(SIDE):
                order = sorted((self.gap((x, y), c)[0], k) for k, c in enumerate(centers))
                owner[(x, y)] = -1 if order[1][0] - order[0][0] < 1.5 else order[0][1]
        at = lambda x, y: owner[(x % SIDE, y % SIDE)]
        for (x, y), k in owner.items():
            if k < 0:
                self.put(x, y, joint)
                continue
            tone = tones[k]
            if at(x, y - 1) < 0 or at(x - 1, y) < 0:
                tone += light
            elif at(x, y + 1) < 0 or at(x + 1, y) < 0:
                tone -= dark
            self.put(x, y, mix(self.base, WHITE if tone > 0 else INK, abs(tone)))

    @staticmethod
    def gap(a, b):
        dx, dy = ((a[i] - b[i] + SIDE / 2) % SIDE - SIDE / 2 for i in (0, 1))
        return math.hypot(dx, dy * 1.25), dx, dy

    def scatter(self, count, seed, draw, room=9):
        """Appelle `draw(x, y, rng)` a des places qui ne se touchent pas."""
        rng, places = random.Random(seed), []
        for _ in range(4000):
            p = (rng.randrange(SIDE), rng.randrange(SIDE))
            if all(self.gap(p, q)[0] >= room for q in places):
                places.append(p)
                draw(*p, rng)
            if len(places) == count:
                break

def picture(texture, x, y, rows, colors):
    for j, row in enumerate(rows):
        for i, c in enumerate(row):
            if c != ".":
                texture.put(x + i, y + j, rgb(colors[c]))

# ---------------------------------------------------------------- L'interieur
def meadow():
    """Une falaise en couches, comme sur la carte (voir relief.py)."""
    t = Texture("9a6a40")
    tones = [mix(rgb("9a6a40"), WHITE, 0.1), rgb("9a6a40"), mix(rgb("9a6a40"), INK, 0.08), mix(rgb("9a6a40"), INK, 0.18)]
    for x in range(SIDE):
        bend = 1.6 * math.sin(math.tau * x / 32) + 1.4 * math.sin(math.tau * 3 * x / SIDE + 1)
        for y in range(SIDE):
            # Huit marches ; chacune claire en haut, et sombre dessous.
            depth = (y + bend + (x * 7919 % 13) // 7) % 8
            t.put(x, y, tones[0 if depth < 1.2 else 1 if depth < 4 else 2 if depth < 6.6 else 3])
    t.scatter(20, 1, lambda x, y, r: t.box(x, y, r.choice((3, 5)), 1, mix(rgb("9a6a40"), INK, 0.34)), 9)
    t.scatter(9, 3, lambda x, y, r: t.pebble(x, y, r.choice((4, 5, 7)), r.choice((3, 4)), rgb("b49a80")), 15)
    return t

def cave():
    t = Texture("645980")
    t.stones(22, 4, rgb("42395a"))
    t.scatter(12, 5, lambda x, y, r: t.shade(x, y, 0.3), 12)
    return t

def strata(base, bands, seed):
    """Des couches de sable qui ondulent."""
    t = Texture(base)
    for x in range(SIDE):
        bend = 2.2 * math.sin(2 * math.pi * x / SIDE) + 1.1 * math.sin(6 * math.pi * x / SIDE + 1)
        for start, height, color in bands:
            for k in range(height):
                t.put(x, start + bend + k, rgb(color))
    t.scatter(20, seed, lambda x, y, r: t.shade(x, y, r.choice((-0.16, 0.22))), 8)
    return t

def desert():
    t = strata("d9a45c", [(4, 2, "cb934c"), (6, 1, "e8bb76"), (19, 4, "d09a52"), (23, 1, "ba8242"), (37, 1, "e8bb76"),
                          (38, 3, "cb934c"), (52, 2, "ba8242"), (54, 1, "e8bb76")], 6)
    shell = ["..aaa..", ".abbba.", "abaaaba", "abab.ba", ".abba.."]
    picture(t, 10, 27, shell, {"a": "b07a3e", "b": "f0cc8e"})
    picture(t, 44, 42, ["a.a.a.a", "bbbbbbb", "a.a.a.a"], {"a": "f0dcb0", "b": "e4c890"})
    return t

def ice():
    t = Texture("7fb2d9")
    t.stones(15, 7, rgb("679bc6"), 0.3, 0.08, 0.06)
    def crack(x, y, r):
        for k in range(r.choice((4, 6))):
            t.shade(x + k, y - k, 0.45)
    t.scatter(9, 8, crack, 15)
    return t

def haunted():
    t = Texture("3d3352")
    t.scatter(26, 9, lambda x, y, r: t.box(x, y, 3, 2, rgb("332a47")), 8)
    def root(x, y, r):
        for k in range(10):
            t.put(x + round(1.6 * math.sin(k * 0.8)), y + k, rgb("5c4a5e"))
            if k == 5:
                t.box(x + 1, y + k, 3, 1, rgb("5c4a5e"))
    t.scatter(5, 10, root, 20)
    picture(t, 42, 12, [".aaaa.", "aaaaaa", "akaaka", "aaaaaa", ".abab."], {"a": "8f86a6", "b": "6a6182", "k": "231928"})
    picture(t, 12, 44, ["a....a", "aaaaaa", "a....a"], {"a": "8f86a6"})
    t.scatter(8, 11, lambda x, y, r: t.pebble(x, y, 4, 3, rgb("574b70")), 16)
    return t

def clouds():
    t = Texture("c3b4ee")
    def curl(x, y, r):
        size = r.choice((5, 6, 7))
        for k in range(26):
            a = math.pi + k * 0.24
            reach = size * (1 - max(0, k - 13) / 18)
            t.put(x + reach * math.cos(a), y + reach * 0.8 * math.sin(a), rgb("dcd2fa"))
            t.put(x + reach * math.cos(a), y + reach * 0.8 * math.sin(a) + 1, rgb("b3a2e4"))
    t.scatter(9, 12, curl, 17)
    t.scatter(12, 13, lambda x, y, r: t.put(x, y, WHITE), 13)
    return t

def factory():
    t = Texture("5b6270")
    for px in (0, 32):
        for py in (0, 32):
            tone = 0.05 if (px + py) % 64 else -0.05
            t.box(px, py, 32, 32, mix(t.base, WHITE if tone > 0 else INK, abs(tone)))
            t.box(px, py, 32, 1, rgb("7a8294"))
            t.box(px, py, 1, 32, rgb("7a8294"))
            t.box(px, py + 31, 32, 1, rgb("3a404c"))
            t.box(px + 31, py, 1, 32, rgb("3a404c"))
            for x in (3, 27):
                for y in (3, 27):
                    t.box(px + x, py + y, 2, 2, rgb("3f4653"))
                    t.put(px + x, py + y, rgb("aab2c4"))
    for y in range(4):  # une grille d'aeration
        t.box(9, 10 + 3 * y, 14, 1, rgb("343a46"))
        t.box(9, 11 + 3 * y, 14, 1, rgb("727a8c"))
    for x in range(16):  # une bande de danger
        for y in range(5):
            t.put(40 + x, 46 + y, rgb("e0aa30") if (x + y) % 6 < 3 else rgb("30343e"))
    t.box(9, 45, 14, 1, rgb("4a5160"))
    t.box(9, 49, 9, 1, rgb("4a5160"))
    return t

def space():
    t = Texture("7f8399")
    t.scatter(24, 14, lambda x, y, r: t.box(x, y, 3, 1, rgb("747890")), 8)
    def crater(x, y, r):
        a, b = r.choice(((5, 3.5), (4, 3), (3, 2)))
        for i in range(-6, 7):
            for j in range(-5, 6):
                far = math.hypot(i / a, j / b)
                if far <= 1:
                    t.put(x + i, y + j, rgb("666a82"))
                if 0.72 < far <= 1:
                    t.put(x + i, y + j, rgb("5a5e75") if j < 0 else rgb("a4a8bd"))
    t.scatter(9, 15, crater, 17)
    return t

def candy():
    t = Texture("f4b6d2")  # un gateau : genoise, creme, confiture
    for y in range(SIDE):
        for x in range(SIDE):
            drop = round(1.2 * math.sin(2 * math.pi * x / 16) + 0.8 * math.sin(2 * math.pi * x / 32))
            k = (y + drop) % 32
            if k < 4:
                t.put(x, y, rgb("fff4f0") if k else rgb("ffffff"))
            elif k == 4:
                t.put(x, y, rgb("e290b6"))
            elif 17 <= k < 20:
                t.put(x, y, rgb("e8689c") if k < 19 else rgb("cf4f86"))
    def hole(x, y, r):
        if t.get(x, y) == t.base:
            t.box(x, y, 2, 1, rgb("e79fc0"))
    t.scatter(34, 16, hole, 7)
    return t

def ocean():
    t = strata("c8b478", [(9, 2, "bba668"), (11, 1, "d8c68e"), (30, 3, "bfaa6c"), (47, 1, "d8c68e"), (48, 2, "b39d60")], 17)
    picture(t, 6, 18, ["..a..", ".aba.", "ababa", "ababa", ".aaa."], {"a": "f0a898", "b": "fbd6c8"})
    picture(t, 40, 34, ["..a..", "..a..", "aabaa", ".aaa.", "a...a"], {"a": "e08858", "b": "f8bc88"})
    t.scatter(7, 18, lambda x, y, r: t.pebble(x, y, 5, 3, rgb("90a0a0")), 17)
    return t

def neon():
    t = Texture("1c1238")
    for x in range(0, SIDE, 8):
        for y in range(0, SIDE, 8):
            t.put(x, y, rgb("2c1e54"))
    glow, wire = rgb("a868ff"), rgb("6a34cc")
    def path(points, core=glow, halo=rgb("2e1a60")):
        spots = []
        for (x0, y0), (x1, y1) in zip(points, points[1:]):
            n = max(abs(x1 - x0), abs(y1 - y0))
            spots += [(x0 + (x1 - x0) * k // n, y0 + (y1 - y0) * k // n) for k in range(n + 1)]
        for x, y in spots:
            for i, j in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                if t.get(x + i, y + j) not in (glow, wire, core):
                    t.put(x + i, y + j, halo)
        for x, y in spots:
            t.put(x, y, core)
        for x, y in (points[0], points[-1]):
            if 0 < x < SIDE and 0 < y < SIDE:
                t.box(x - 1, y - 1, 3, 3, core)
                t.put(x, y, t.base)
    path([(6, 0), (6, 14), (20, 28), (20, 40)], wire)
    path([(6, 64), (6, 52), (14, 44)], wire)
    path([(0, 24), (8, 24)], wire)
    path([(64, 24), (52, 24), (40, 12), (28, 12)], wire)
    path([(34, 34), (46, 34), (46, 50), (56, 50)], rgb("28a8c8"), rgb("16305a"))
    path([(28, 56), (38, 56)], rgb("d83c98"), rgb("401848"))
    return t

def bricks(base, joint, wide, tall, seed, light=0.2, dark=0.22):
    t = Texture(base)
    rng = random.Random(seed)
    for row in range(SIDE // tall):
        for k in range(SIDE // wide):
            x, y = k * wide + (row % 2) * wide // 2, row * tall
            tone = rng.uniform(-0.12, 0.1)
            face = mix(t.base, WHITE if tone > 0 else INK, abs(tone))
            t.box(x, y, wide, tall, rgb(joint))
            t.box(x, y, wide - 1, tall - 1, face)
            t.box(x, y, wide - 1, 1, mix(face, WHITE, light))
            t.box(x, y + tall - 2, wide - 1, 1, mix(face, INK, dark))
            if rng.random() < 0.3:  # une fente
                cx = x + rng.randrange(3, wide - 4)
                for j, i in enumerate((0, 1, 1, 2)[:tall - 3]):
                    t.put(cx + i, y + 1 + j, rgb(joint))
    return t

def castle():
    t = bricks("5f3844", "331a24", 16, 8, 19)
    picture(t, 26, 33, ["a..a", ".aa.", "a..a"], {"a": "7c4a56"})
    return t

def island():
    t = strata("ecd295", [(6, 2, "e2c584"), (22, 3, "e4c888"), (25, 1, "d3b26e"), (44, 1, "f7e4b4"), (45, 3, "e0c280")], 20)
    picture(t, 30, 10, ["..a..", ".aba.", "ababa", "ababa", ".aaa."], {"a": "e8a48c", "b": "fbd8c4"})
    picture(t, 8, 50, ["aaa.", "abba", ".aa."], {"a": "c8a468", "b": "fff4d4"})
    t.scatter(6, 21, lambda x, y, r: t.pebble(x, y, 4, 3, rgb("c0a888")), 19)
    return t

def pirate():
    t = Texture("8a5a38")
    rng = random.Random(22)
    for row in range(8):
        y, tone = row * 8, rng.uniform(-0.1, 0.08)
        face = mix(t.base, WHITE if tone > 0 else INK, abs(tone))
        t.box(0, y, SIDE, 7, face)
        t.box(0, y, SIDE, 1, mix(face, rgb("ffd8a0"), 0.3))
        t.box(0, y + 7, SIDE, 1, rgb("4a2c20"))
        for _ in range(5):  # les veines du bois
            t.box(rng.randrange(SIDE), y + rng.randrange(2, 6), rng.randrange(5, 12), 1, mix(face, INK, 0.16))
        joint = (row * 26 + 9) % SIDE
        t.box(joint, y, 1, 7, rgb("4a2c20"))
        for x in (joint - 3, joint + 3):
            t.put(x, y + 3, rgb("c8ccd8"))
            t.put(x, y + 4, rgb("4a2c20"))
    for x, y in ((40, 18), (12, 50)):  # des noeuds
        picture(t, x, y, [".aaa.", "abbba", ".aaa."], {"a": "6a4028", "b": "55321f"})
    return t

# ---------------------------------------------------------------- La surface
# Par monde : reflet, dessus, son ombre, puis la forme du bas de la couche.
SURFACES = {
    "meadow": ("c8f58a", "62cc50", "35964a", "herbe"),
    "cave": ("cfc8e4", "9d94ba", "786e98", "roche"),
    "desert": ("fff2c4", "f5d48e", "d8a860", "vague"),
    "ice": ("ffffff", "eef8ff", "b4d6f0", "neige"),
    "haunted": ("a4c088", "6a8a5c", "44604a", "herbe"),
    "clouds": ("ffffff", "f3eeff", "a48fe0", "neige"),
    "factory": ("dfe4ee", "9aa2b4", "646c7e", "metal"),
    "space": ("e4e6f2", "b2b6ca", "888ca4", "vague"),
    "candy": ("ffffff", "fff2f6", "f0a8c8", "glacage"),
    "ocean": ("fff8d4", "ecdca4", "c4ae70", "vague"),
    "neon": ("e4ffff", "38d8e8", "1a7fa8", "metal"),
    "castle": ("cc929a", "9a6070", "6c3e4c", "dalle"),
    "island": ("fffdf0", "fdf0c4", "dcc088", "vague"),
    "pirate": ("f0c48a", "bc8450", "80502f", "planche"),
}
BLADES = [1, 3, 2, 0, 2, 1, 0, 2, 3, 1, 0, 1, 3, 2, 0, 1]
DRIPS = [0, 1, 2, 2, 1, 0, 0, 1, 3, 4, 4, 3, 1, 0, 0, 0]

def thickness(shape, x):
    """La hauteur de la couche du dessus dans cette colonne de la texture."""
    k = x % 16
    if shape == "herbe":
        return 4 + BLADES[(x * 7 // 3 + x // 16 * 5) % 16]
    if shape == "neige":
        return 4 + round(1.5 + 1.5 * math.sin(2 * math.pi * x / 16) * math.cos(2 * math.pi * x / 64 + 1))
    if shape == "glacage":
        return 4 + DRIPS[(k + (x // 16 % 2) * 5) % 16]
    if shape == "vague":
        return 4 + round(0.8 + 0.9 * math.sin(2 * math.pi * x / 32 + 1))
    if shape == "roche":
        return 3 + [0, 0, 1, 1, 0, 0, 1, 2, 1, 0, 0, 0, 1, 1, 2, 1][(x + x // 16 * 3) % 16]
    return {"metal": 4, "dalle": 5, "planche": 5}[shape]

CANDIES = [rgb("ff5c98"), rgb("58c8e8"), rgb("ffc83c")]
# Le dessus d'une case, en profondeur : de -2 (son arete) a DEEP, tout au fond.
DEEP = 8

def surface(world, x, up):
    """Le dessus du sol, a `up` pixels derriere les pieds."""
    shine, middle, low, shape = SURFACES[world]
    shine, middle, low = map(rgb, (shine, middle, low))
    x %= SIDE
    if up < 0 and shape == "herbe":
        return mix(middle, shine, 0.35) if (x * 7 + (-1 - up) * 3) % 16 < 3 else middle
    turn = lambda n: math.tau * n * x / SIDE
    if shape == "metal":
        if world == "neon":  # une grille de lumiere, dans le noir
            floor = rgb("1c3c70")
            if up in (0, 4) or x % 8 == 0:
                return mix(middle, floor, 0.25 if up < 4 else 0.45)
            return mix(floor, rgb("2c1c5c"), 0.4 if (x // 8 + (up > 4)) % 2 else 0)
        if x % 16 == 15 or up == 3:
            return mix(middle, INK, 0.4)
        if x % 16 == 0 or up == 2:
            return mix(middle, shine, 0.55)
        if (x % 16, up) in ((3, 5), (12, 5), (3, 0), (12, 0)):  # ses rivets
            return mix(low, INK, 0.25)
        return mix(middle, shine, 0.2) if (x - up * 2) % 32 < 7 else middle
    if shape == "dalle":
        row = (up + 2) // 5
        if (up + 2) % 5 == 4 or (x + row * 8) % 16 == 7:
            return mix(low, INK, 0.3)
        tone = mix(middle, low, ((x + row * 8) // 16 * 7 + row * 3) % 4 * 0.16)
        return mix(tone, shine, 0.35) if (up + 2) % 5 == 3 or (x + row * 8) % 16 == 8 else tone
    if shape == "planche":
        row = (up + 2) // 4
        if (up + 2) % 4 == 3 or (x + row * 26) % 32 == 20:
            return mix(low, INK, 0.35)
        if (x + row * 26) % 32 in (18, 22) and (up + 2) % 4 == 1:  # ses clous
            return rgb("d8c8a8")
        grain = math.sin(turn(3) + row * 2 + up) > 0.72
        return mix(middle, low, 0.35) if grain else mix(middle, shine, 0.22 * (row % 2))
    if shape == "roche":
        # De grandes pierres plates.
        cut = (x + 3 * up + round(2 * math.sin(turn(2)))) % 21 % 11
        across = up == 3 + round(math.sin(turn(3)))
        if cut == 0 or across:
            return mix(low, INK, 0.25)
        return mix(middle, shine, 0.4) if cut == 1 or up == 2 + round(math.sin(turn(3))) else middle
    if shape == "glacage":
        if (x * 11 + (up + 2) * 17) % 37 == 0:  # des vermicelles
            return CANDIES[(x + up) % 3]
        return mix(middle, low, 0.3) if math.sin(turn(2) + up * 0.9) + math.sin(turn(5) + up) > 1.05 else middle
    if world == "space" and up >= 0:  # de petits crateres
        far = min(math.hypot((x - a) / r, (up - b) / (r * 0.5)) for a, b, r in ((11, 3, 5), (36, 4, 7), (55, 2, 4)))
        if far < 1:
            return mix(low, INK, 0.12) if far < 0.7 else mix(middle, shine, 0.7)
    # Le sable et la neige : des vagues douces.
    ripple = math.sin(turn(2) + up * 1.15) + 0.6 * math.sin(turn(5) - up * 0.7)
    if ripple > 1.0:
        return mix(middle, shine, 0.7)
    return mix(middle, low, 0.32 if shape == "neige" else 0.42) if ripple < -0.95 else middle

def cover(world, x, depth, color):
    """La couleur d'un pixel a cette profondeur sous la surface."""
    shine, middle, low, shape = SURFACES[world]
    shine, middle, low = map(rgb, (shine, middle, low))
    thick = thickness(shape, x)
    # Le devant du dessus (generate_depth.py dessine le fond), et son arete.
    if depth < 2:
        return surface(world, x, -1 - int(depth))
    if depth < 3:
        return shine
    # Puis ce qui pend, et son ombre sur le mur.
    if depth >= thick + 1.5:
        return mix(color, INK, 0.35) if depth < thick + 3 else color
    if shape in ("metal", "dalle", "planche"):
        joint = {"metal": x % 16 == 15 and world != "neon", "dalle": x % 16 == 7, "planche": x % 32 == 20}[shape]
        return mix(low, INK, 0.45) if joint or depth >= thick + 0.5 else mix(low, middle, 0.35)
    if world == "candy" and (x * 7 + int(depth) * 5) % 29 == 0:
        return CANDIES[x % 3]
    return mix(low, middle, 0.35) if depth < thick else low

def cell(world, texture, column, row, mask):
    """Une case de sol. `mask` : ses cotes a l'air libre."""
    img = Image.new("RGBA", (N, N))
    line = mix(texture.base, INK, 0.72)
    for y in range(N):
        for x in range(N):
            wx, wy = 16 * column + x, 16 * row + y
            sides = [d for bit, d in ((LEFT, x), (RIGHT, N - 1 - x)) if mask & bit]
            near, floor = min(sides, default=99), N - 1 - y if mask & BOTTOM else 99
            # Les coins libres sont un peu arrondis.
            if near + floor < 1 or (mask & TOP and near + y < 1):
                continue
            color = texture.get(wx, wy)
            if floor == 0 or near == 0:
                color = line
            elif near + floor == 1 + 1 and floor == 1:
                color = line
            elif floor < 3:
                color = mix(color, INK, 0.34 if floor == 1 else 0.18)
            elif mask & LEFT and x == 1:
                color = mix(color, WHITE, 0.2)
            elif mask & RIGHT and x == N - 2:
                color = mix(color, INK, 0.25)
            if mask & TOP:
                color = cover(world, wx, y, color)
                if near == 0 and y < thickness(SURFACES[world][3], wx):
                    color = mix(color, INK, 0.12 if y == 0 else 0.3)
            img.putpixel((x, y), color + (255,))
    return img

def slope(world, texture, column, row, falls, below):
    """Une pente, ou le bout de sa surface dans la case juste en dessous."""
    img = Image.new("RGBA", (N, N))
    for y in range(N):
        for x in range(N):
            across = N - 1 - x if falls else x
            depth = across + y + 1 if below else across + y - 15
            if depth < 0:
                continue
            wx, wy = 16 * column + x, 16 * row + y
            # En biais, la couche a la meme epaisseur qu'a plat.
            color = cover(world, wx, depth / 1.35, texture.get(wx, wy))
            img.putpixel((x, y), color + (255,))
    return img

# ---------------------------------------------------------------- Les touffes
# Trois par monde. `~` devant : elle se balance ; sinon ses `*` s'allument.
COLORS = {
    "g": "4db848", "G": "2f8a42", "l": "a8ec78", "r": "f04858", "y": "ffd23c", "w": "ffffff", "p": "b070f0", "P": "7440b8",
    "k": "231928", "b": "a87048", "B": "6e4630", "s": "9aa2b8", "S": "646c84", "o": "f89840", "c": "58d0f0", "C": "2888c0",
    "e": "f0e0c0", "E": "c0a880", "m": "ff80b8", "M": "d04888", "d": "5a7058", "D": "3e5044", "t": "e0b868", "T": "a87c40",
}
TUFTS = {
    "meadow": (["~", "..l...l..", "l.g.l.g.l", "gGgGgGgGg"],
               ["~", ".rr..", "ryyr.", ".rr..", "..G..", ".lG.l", "..GgG"],
               ["~", "..w......", ".wyw..w..", "..w..wyw.", "..G...w..", "l.G.l.G.l"]),
    "cave": (["", "..pp...", ".p*pp..", "pppp*p.", "..ee..p", "..eE.pp", "..eE.eE"],
             ["", "...ss..", "ss.sSS.", "sSSsSSS"],
             ["", "..c....", ".c*c.c.", ".c*Cc*C", ".cCC*CC"]),
    "desert": (["~", "t....t..", ".t.t.t.t", "T.tT.Tt.", ".TTtTT.."],
               ["", "..ee...", ".eeee..", "ekeeke.", "eeeeee.", ".eEeE.."],
               ["", "..tt...", ".tTTt.t", "tTTTTtT"]),
    "ice": (["", "...ww.....", ".wwww*w...", "wwwwwwww*w"],
            ["", "..kk..", ".kkkk.", ".wwww.", ".kwkw.", ".wwoo.", "wwwwww", "w*wwww", "wwwwww"],
            ["~", "c..w..c", "c.c.c.w", ".CcCcC."]),
    "haunted": (["~", "d...d..", ".d.d..d", ".dD.dD.", "D.DdD.D"],
                ["", ".PPP..", "Pp*pP.", "pPPp*P", "..ee..", "..eE.."],
                ["", "e....e.", "eeeeee.", "e....e."]),
    "clouds": (["", "..www....", ".wwwww.w.", "wwwwwwwww"],
               ["~", "..y..", ".yyy.", "..y..", "..P..", "..P.."],
               ["~", ".m.m..", "mwmwm.", ".m.m..", "..P...", ".pPp.."]),
    "factory": (["", "..ss..", ".s*yS.", ".s**S.", ".SSSS.", "kkkkkk"],
                ["", ".ssss.", "sSkkSs", ".SSSS."],
                ["", "o.....", "oo.ss.", "BB.sS."]),
    "space": (["", "...*..", "...S..", ".s.S..", ".ssS..", "..SSS."],
              ["", "..ss...", ".sSSs..", "sSSSSss"],
              ["~", ".c..c.", "cwc.C.", ".C.C..", "..CC.."]),
    "candy": (["~", ".mwm.", "mwmwm", "wmmmw", "mwmwm", ".mwm.", "..w..", "..w..", "..w.."],
              ["", "..cc..", ".cwcc.", ".cccc.", "cccccc", "wCwCwC"],
              ["", ".rwr.", "w...r", "....w", "....r", "....w"]),
    "ocean": (["~", ".g..", "g...", ".g.G", ".gG.", "G.G.", "GG.G"],
              ["", "..m...", ".mMm..", "mMmMm.", "mMmMm.", ".mmm.."],
              ["~", "o.o.o.o", ".o.o.o.", ".oMoMo.", "..MMM.."]),
    "neon": (["", ".***.", ".***.", "..S..", "..S..", ".SSS."],
             ["~", "c..c..c", "c.cc.c.", ".CcCcC."],
             ["", "MMMM", "M**M", "M**M", "MMMM"]),
    "castle": (["", ".eeee.", "eeeeee", "ekeeke", "eeEeee", ".eEeE."],
               ["~", "d..d...", ".d.d.d.", "DdDDdD."],
               ["", "..SS...", ".SssS..", "SssSSS.", "SSSSkSS"]),
    "island": (["~", "l...l...", ".l.g.l.l", ".gGgGg.g", "GgGgGGgG"],
               ["", "...o...", "o.ooo.o", ".ooyoo.", "..ooo..", ".oo.oo."],
               ["", "..e...", ".eEe..", "eEeEe.", ".eee.."]),
    "pirate": (["", "..tttt..", ".tTTTTt.", "tTttttTt", ".tTTTTt.", "..tttt.."],
               ["", "..b..", "..k..", ".gGg.", ".gw*.", ".gwG.", ".gGG."],
               ["", ".s..s.", "s....s", "bbbbbb", "bBbBbB", ".bBbB."]),
}

# De hautes herbes, la ou le sol est vert (voir `tuft_at`, level.rs).
TALL = {
    "meadow": ["~", "..l...l.", ".ll.l.l.", ".lg.gll.", "l.g.g.gl", "gl.ggGg.", ".gGgGg.g", "gGgGGgGg"],
    "haunted": ["~", ".d...d..", ".d.d.d..", "..dd.dd.", "d.d.dD.d", "dD.dDd.d", ".DdDdDdD", "DdDDDdDD"],
}
# Les touffes pliees : de quel angle, et jusqu'ou leur tete s'ecarte.
BENDS = [32, 56, 76]
ASIDE = 4

def bent(rows, angle):
    """Une touffe couchee a droite, ou a gauche si `angle` est negatif."""
    if rows[0] != "~":
        return tuft(rows, 0)
    img = Image.new("RGBA", (N, N))
    rows = rows[1:]
    left = (N - max(map(len, rows))) // 2
    lean, side = math.radians(abs(angle)), 1 if angle > 0 else -1
    for j in reversed(range(len(rows))):  # la tete par-dessus
        height = len(rows) - 1 - j
        shift = side * min(round(height * math.sin(lean)), ASIDE)
        for k, c in enumerate(rows[j]):
            x = left + k + shift
            if c != "." and 0 <= x < N:
                img.putpixel((x, N - 1 - round(height * math.cos(lean))), rgb(COLORS[c]) + (255,))
    return img

def plant(rows):
    """Dans le vent, puis pliee a gauche et a droite."""
    return [tuft(rows, i) for i in range(FRAMES)] + [bent(rows, side * angle) for side in (-1, 1) for angle in BENDS]

def tuft(rows, i):
    img = Image.new("RGBA", (N, N))
    sways, rows = rows[0] == "~", rows[1:]
    left = (N - max(map(len, rows))) // 2
    wind = math.sin(2 * math.pi * i / FRAMES)
    for j, row in enumerate(rows):
        height = len(rows) - 1 - j
        shift = round(wind * 1.6 * height / max(len(rows) - 1, 3)) if sways else 0
        for k, c in enumerate(row):
            if c == ".":
                continue
            color = rgb(COLORS[c]) if c != "*" else rgb("fffbe0") if i in (2, 3, 4) else rgb("ffd23c") if i in (1, 5) else rgb("d8b8d8")
            img.putpixel((left + k + shift, N - 1 - height), color + (255,))
    return img

def sheet(name, rows, bleed):
    """`bleed` : une copie du bord autour de chaque case, contre les raccords."""
    img = Image.new("RGBA", (18 * len(rows[0]), 18 * len(rows)))
    for r, row in enumerate(rows):
        for c, frame in enumerate(row):
            if bleed:
                for box, place in (((0, 0, 16, 1), (1, 0)), ((0, 15, 16, 16), (1, 17)), ((0, 0, 1, 16), (0, 1)), ((15, 0, 16, 16), (17, 1))):
                    img.paste(frame.crop(box), (18 * c + place[0], 18 * r + place[1]))
            img.paste(frame, (18 * c + 1, 18 * r + 1))
    img.save(f"assets/{name}.png", optimize=True)

if __name__ == "__main__":
    rows = []
    for world in WORLDS:
        texture = globals()[world]()
        for row in range(4):
            line = [cell(world, texture, column, row, mask) for mask in range(16) for column in range(4)]
            line += [slope(world, texture, column, row, falls, below)
                     for falls in (False, True) for below in (False, True) for column in range(4)]
            rows.append(line)
    sheet("grounds", rows, True)
    sheet("tufts", [[image for kind in (*TUFTS[world], TALL.get(world, ["", "."])) for image in plant(kind)] for world in WORLDS], False)
    print("Sols generes dans assets/")
