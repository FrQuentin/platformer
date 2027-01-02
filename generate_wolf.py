"""Dessine Kitsu en loup (pip install pillow) : assets/wolf.png, une image de
80x68 par pose, dans le meme ordre que hero.png (voir ANIMATIONS dans
generate_hero.py), puis celles qu'il est seul a avoir (voir LOW).

Le loup a un squelette : des hanches, des epaules, quatre pattes articulees, une
tete qui pivote et une queue qui ondule. Chaque pixel garde la lettre de la
partie du corps, comme pour le renard : generate_wolf_outfits.py s'en sert pour
l'habiller. Apres un changement, relancer aussi generate_wardrobe.py."""
import math
from PIL import Image
from generate_hero import ANIMATIONS as FOX, COLORS as FOX_COLORS

W, H = 80, 68
LEFT, TOP = 8, 28  # la marge autour du dessin, pour les sauts, les chapeaux et les capes
GROUND = 38  # la ligne des semelles ; le contour est dessous
SHOULDER, HIP = (38.5, 24.0), (23.0, 25.0)
MIDDLE = (31.0, 25.0)
UPPER, LOWER = 7.6, 7.6  # les deux os d'une patte

# En plus des lettres du renard : l (pattes), n (truffe), f (crocs), s (sourcil).
COLORS = {**FOX_COLORS, "l": FOX_COLORS["o"], "n": FOX_COLORS["k"], "K": FOX_COLORS["k"], "f": (255, 255, 255, 255),
          # Le poil sombre du loup : a (tete, queue), A (dos).
          "a": (104, 90, 112, 255), "A": (104, 90, 112, 255),
          "d": (70, 56, 78, 255), "D": (84, 70, 92, 255),
          "s": (52, 40, 60, 255)}

def turn(point, angle, center=(0, 0)):
    x, y = point[0] - center[0], point[1] - center[1]
    c, s = math.cos(angle), math.sin(angle)
    return center[0] + x * c - y * s, center[1] + x * s + y * c

def inside(polygon, x, y):
    odd = False
    for (x0, y0), (x1, y1) in zip(polygon, polygon[1:] + polygon[:1]):
        if (y0 > y) != (y1 > y) and x < (x1 - x0) * (y - y0) / (y1 - y0) + x0:
            odd = not odd
    return odd

def blob(points):
    """Les pixels d'une forme ronde : une suite de disques (x, y, rayon)."""
    found = set()
    for (x0, y0, r0), (x1, y1, r1) in zip(points, points[1:] or points):
        n = max(2, round(2 * math.hypot(x1 - x0, y1 - y0)))
        for k in range(n + 1):
            t = k / n
            x, y, r = x0 + (x1 - x0) * t, y0 + (y1 - y0) * t, r0 + (r1 - r0) * t
            for i in range(math.floor(x - r), math.ceil(x + r) + 1):
                for j in range(math.floor(y - r), math.ceil(y + r) + 1):
                    if math.hypot(i + 0.5 - x, j + 0.5 - y) <= r:
                        found.add((i, j))
    return found

def fill(polygon):
    xs, ys = [p[0] for p in polygon], [p[1] for p in polygon]
    return {(i, j) for i in range(math.floor(min(xs)), math.ceil(max(xs)) + 1)
            for j in range(math.floor(min(ys)), math.ceil(max(ys)) + 1) if inside(polygon, i + 0.5, j + 0.5)}

def smooth(points, parts=5):
    """Une courbe fermee qui passe par ces points."""
    curve, n = [], len(points)
    for i in range(n):
        p = [points[(i + k - 1) % n] for k in range(4)]
        for k in range(parts):
            t = k / parts
            curve.append(tuple(0.5 * (2 * p[1][a] + (p[2][a] - p[0][a]) * t + (2 * p[0][a] - 5 * p[1][a] + 4 * p[2][a] - p[3][a]) * t * t
                                      + (3 * p[1][a] - p[0][a] - 3 * p[2][a] + p[3][a]) * t ** 3) for a in (0, 1)))
    return curve

class Picture:
    """Une lettre, une lumiere (de -3 a 1) et une partie du corps par pixel."""
    def __init__(self):
        self.letters, self.levels, self.parts = {}, {}, {}
        self.part = None  # celle qu'on est en train de dessiner

    def add(self, pixels, letter, dim=0, line=True, flat=False):
        """Une partie du corps. `line` : son contour la separe de ce qui est
        derriere elle ; `dim` : elle est plus loin, donc plus sombre."""
        pixels = {p for p in pixels if p[1] < GROUND + 1}
        if line:
            for x, y in pixels:
                for p in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)):
                    if p in self.letters and p not in pixels:
                        self.letters[p], self.levels[p] = "k", 0
        for x, y in pixels:
            up = next((k for k in range(1, 4) if (x, y - k) not in pixels), 4)
            down = next((k for k in range(1, 4) if (x, y + k) not in pixels), 4)
            back = (x - 1, y) not in pixels
            level = 1 if up == 1 else -1 if down <= 2 or back else 0
            if down == 1 and up > 2:
                level = -2
            self.letters[x, y] = letter(x, y) if callable(letter) else letter
            self.levels[x, y] = 0 if flat else max(-3, level - dim)
            self.parts[x, y] = self.part(x, y) if callable(self.part) else self.part

    def put(self, x, y, letter, level=0):
        self.letters[math.floor(x), math.floor(y)] = letter
        self.levels[math.floor(x), math.floor(y)] = level
        self.parts[math.floor(x), math.floor(y)] = self.part if not callable(self.part) else "leg"

    def outline(self):
        for x, y in list(self.letters):
            for p in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)):
                if p not in self.letters:
                    self.letters[p], self.levels[p] = "k", 0

def leg(picture, joint, foot, hind, far):
    """Une patte a deux os, de l'articulation au pied. Le jarret plie vers
    l'arriere, le genou de devant aussi, mais moins."""
    (x0, y0), (x1, y1) = joint, foot
    y1 -= 1.6
    long = math.hypot(x1 - x0, y1 - y0)
    if long > UPPER + LOWER - 0.2:  # trop loin : la patte est tendue
        part = (UPPER + LOWER - 0.2) / long
        x1, y1, long = x0 + (x1 - x0) * part, y0 + (y1 - y0) * part, UPPER + LOWER - 0.2
    bend = math.acos(max(-1, min(1, long / (UPPER + LOWER))))
    angle = math.atan2(y1 - y0, x1 - x0) + (bend * (1 if hind else -0.9))
    knee = x0 + UPPER * math.cos(angle) , y0 + UPPER * math.sin(angle)
    # Le haut d'une patte arriere est une cuisse.
    thick = 5.4 if hind else 4.6
    pixels = blob([(x0, y0, thick), (*knee, 3.0), (x1, y1 - 0.6, 2.4)])
    paw = blob([(x1 - 0.8, y1 - 0.2, 2.5), (x1 + 2.4, y1 + 0.1, 2.2)])
    sole = max(y for _, y in paw)
    def letter(x, y):
        if (x, y) in paw or math.hypot(x + 0.5 - x1, y + 0.5 - y1) < 4.2:
            return "K" if y == sole else "D"
        # Le dos sombre descend sur la croupe et l'epaule.
        return "a" if y + 0.5 < y0 - (1.6 if hind else 3.2) + 1.4 * (x % 3 == 0) else "l"
    # Les manches s'arretent au-dessus du genou.
    reach = lambda x, y: math.hypot(x + 0.5 - x0, y + 0.5 - y0)
    picture.part = lambda x, y: "sleeve" if reach(x, y) < 6.0 else "cuff" if reach(x, y) < 7.6 and (x, y) not in paw else "leg"
    picture.add(pixels | paw, letter, 1 if far else 0)
    if not far:
        for x in (x1 + 1.4, x1 + 3.4):  # les doigts
            if (math.floor(x), sole - 1) in paw:
                picture.put(x, sole - 1, "K")

def tail(picture, root, angle, curl, long=17):
    """`angle` : 0 = droit derriere lui, positif = vers le haut."""
    x, y = root
    spine = []
    for k in range(18):
        t = k / 17
        radius = 2.0 + 3.5 * math.sin(math.pi * min(1, t * 0.95) ** 1.15)
        spine.append((x, y, max(0.5, radius)))
        now = angle + curl * t
        x -= long / 17 * math.cos(now)
        y -= long / 17 * math.sin(now)
    def letter(i, j):
        k = min(range(18), key=lambda k: math.hypot(i + 0.5 - spine[k][0], j + 0.5 - spine[k][1]))
        if k + (i + 2 * j) % 3 > 13:
            return "w"
        return "a" if j + 0.5 < spine[k][1] - 0.4 + (i % 3 == 0) else "o"
    picture.add(blob(spine), letter)

# Les yeux, poses sur la tete sans tourner avec elle : (x, y, lettre).
EYES = {
    "ouvert": ["sss.", ".geh", ".ee."],
    "ferme": ["....", "...e", "eee."],
    "peur": [".ss.", "gggg", "ggeg", ".gg."],
    "mal": ["e..e", ".ee.", ".ee.", "e..e"],
    "joie": [".ee.", "e..e", "...."],
    "vitesse": ["sss.", ".eee", "...."],
    "plisse": ["ssss", ".ege", "...."],
}

def head(picture, center, angle, eyes, jaw, ears, flip, tongue=0):
    """`jaw` : la gueule ouverte, de 0 a 1 ; `ears` : couchees, de 0 a 1 ;
    `tongue` : de combien sa langue depasse."""
    side = -1 if flip else 1
    def place(point):
        x, y = turn(point, angle)
        return center[0] + side * x, center[1] + y
    shape = lambda points, soft=True: fill([place(p) for p in (smooth(points) if soft else points)])
    def ear(base, tip, back, far):
        pivot = (base[0][0] + base[1][0]) / 2, (base[0][1] + base[1][1]) / 2
        tip = turn(tip, -ears * 1.15, pivot)
        points = [base[0], tip, base[1]]
        picture.add(shape(points, False), "a", 1 if far else 0)
        inner = [turn((pivot[0] + (p[0] - pivot[0]) * 0.52 + back, pivot[1] + (p[1] - pivot[1]) * 0.6), 0) for p in points]
        for p in shape(inner, False):
            if p in picture.letters:
                picture.put(*p, "d", 0)
    ear([(0.6, -4.5), (7.2, -3.6)], (5.6, -12.6), 0.3, True)
    if jaw:
        drop = jaw * 0.62
        hinge = (4.5, 4.5)
        low = [turn(p, drop, hinge) for p in [(2, 4), (8, 4.4), (14, 4.0), (14.8, 5.8), (9.5, 8.4), (3, 9)]]
        picture.add(shape(low), "w", 1)
        mouth = [hinge, (14.6, 4.2), turn((13.2, 4.6), drop, hinge)]
        for p in shape(mouth, False):
            picture.put(*p, "m")
    skull = [(-6.8, -3.5), (-3.5, -7.0), (2.5, -7.4), (6.2, -5.6), (8.6, -2.9), (13.6, -2.1), (16.4, -0.4),
             (16.4, 3.4), (12.5, 5.8), (6.5, 8.0), (1.0, 8.8)]
    ruff = [(-6.8, -5), (-11.0, -1.2), (-8.4, 0.6), (-11.8, 4.4), (-8.0, 4.6), (-9.8, 9.4), (-5.0, 8.4), (-4.0, 12.4),
            (-1.0, 9.2), (1.6, 11.6), (3.6, 7.0), (3, 0)]
    pixels = shape(skull) | shape(ruff, False)
    # Le dessous de la tete est clair : joue, babines.
    pale = shape([(-10.4, 11), (-5.6, 5.0), (-0.6, 3.6), (3.0, 1.8), (7.0, 1.6), (12.0, 1.0), (17, 2.2), (17, 8), (5, 12)], False)
    # Le masque sombre : le crane, l'arriere des joues, le dessus du museau.
    mask = shape([(-14, -4), (-8, -9), (6, -9), (9, -3.6), (17, -3.6), (17, -0.6), (8.6, -1.0), (5.4, -3.2), (3.0, -1.6), (0.8, -4.0),
                  (-3.0, -1.6), (-5.4, 1.4), (-6.8, 5.2), (-14, 8)], False)
    picture.add(pixels, lambda x, y: "w" if (x, y) in pale else "a" if (x, y) in mask else "o")
    for a, b in ((-4.4, 0.4), (-3.6, 1.4), (-5.6, -2.4), (-4.8, -1.4)):  # des meches
        x, y = map(math.floor, place((a, b)))
        if picture.letters.get((x, y)) == "o":
            picture.levels[x, y] = -2
    ear([(-8.0, -2.8), (1.2, -5.8)], (-5.0, -14.0), 0.6, False)
    # La truffe et la gueule.
    nose = place((15.4, -0.6))
    for i in (0, 1):
        for j in (0, 1, 2)[: 2 + i]:
            picture.put(nose[0] - 0.6 + i, nose[1] - 0.4 + j, "n")
    for k in range(9 if not jaw else 0):
        t = k / 8
        x, y = place((6.8 + 8.0 * t, 4.8 - 0.9 * t - 0.9 * (t < 0.1)))
        picture.put(x, y, "k")
    if jaw:
        for a in (13.8, 10.4):  # les crocs
            x, y = place((a, 4.4))
            picture.put(x, y, "f")
            picture.put(x, y + 0.8, "f")
    if tongue:
        root, bend, tip = (turn(p, drop * 0.7, hinge) for p in ((8.0, 4.9), (14.0, 4.9), (14.0 + tongue, 7.0)))
        picture.add(blob([(*place(root), 1.1), (*place(bend), 1.1), (*place(tip), 1.2)]), "m", flat=True)
    x, y = place((4.8, 0.6))
    rows = EYES[eyes]
    for j, row in enumerate(rows):
        for i, c in enumerate(row[::-1] if flip else row):
            if c == "h":
                c = "e"
            if c != ".":
                picture.put(round(x) - 2 + i, round(y) - 2 + j, c)
    x, y = place((1.2, 4.0))
    for i in range(3):  # la joue
        picture.put(round(x) - 1 + i, round(y), "p")

def pose(feet, lift=0.0, pitch=0.0, look=(0, 0), nod=0.0, eyes="ouvert", jaw=0.0, ears=0.0,
         wag=(0.35, 0.7), scarf=0.0, flow=0.0, flip=False, shift=0.0, squat=0.0, tongue=0):
    """`feet` : ou sont les pieds (devant pres, devant loin, derriere pres,
    derriere loin), par rapport a leur articulation : (avance, hauteur au-dessus
    du sol). `lift`, `pitch` : le corps monte, se cabre. `look`, `nod` : la tete
    se deplace, et se leve. `wag` : la queue. `flow` : l'echarpe s'envole."""
    return locals()

def build(p):
    picture = Picture()
    move = lambda point: tuple(a + b for a, b in zip(turn(point, -p["pitch"], MIDDLE), (p["shift"], -p["lift"])))
    shoulder, hip = move(SHOULDER), move((HIP[0], HIP[1] + p["squat"]))
    along = turn((1, 0), -p["pitch"])
    foot = lambda joint, k: (joint[0] + p["feet"][k][0], GROUND + 1 - p["feet"][k][1])
    picture.part = "tail"
    tail(picture, move((HIP[0] - 4.2, HIP[1] - 2.2 + p["squat"])), *p["wag"])
    far_front = shoulder[0] + 2.0 * along[0], shoulder[1] + 1.6
    far_hind = hip[0] + 2.4 * along[0], hip[1] + 1.0
    leg(picture, far_hind, foot(far_hind, 3), True, True)
    leg(picture, far_front, foot(far_front, 1), False, True)
    # Le tronc : la croupe, le ventre rentre, le poitrail.
    belly = move((30.0, 24.4 + p["squat"] * 0.5))
    trunk = blob([(*hip, 6.1), (*belly, 5.7), (*shoulder, 8.2)])
    chest = blob([(shoulder[0] + 5.5 * along[0], shoulder[1] + 3.0 + 5 * along[1], 5.0)])
    under = blob([(*move((26, 31 + p["squat"])), 2.0), (*move((36, 32)), 3.0)])
    def coat(x, y):
        if (x, y) in chest or (x, y) in under:
            return "v"
        # Le dos sombre, dentele.
        side = turn((x + 0.5 - shoulder[0], y + 0.5 - shoulder[1]), p["pitch"])
        if side[1] < -2.6 + 1.3 * (math.floor(side[0]) % 3 == 0) + p["squat"]:
            return "A"
        return "B" if (x + 0.5 - hip[0]) * along[0] < 1 else "b"
    picture.part = "trunk"
    picture.add(trunk, coat)
    neck = move((SHOULDER[0] + 2.0, SHOULDER[1] - 4.6))
    skull = neck[0] + 3.4 + p["look"][0], neck[1] - 6.6 - p["look"][1]
    mane = blob([(*shoulder, 7.0), (*neck, 7.4), (*skull, 6.0)])
    # La criniere, en pointes le long du cou.
    dx, dy = skull[0] - shoulder[0], skull[1] - shoulder[1]
    long = math.hypot(dx, dy)
    ux, uy = dx / long, dy / long
    for k in range(4):
        x, y = shoulder[0] + ux * long * (k * 0.27 - 0.25), shoulder[1] + uy * long * (k * 0.27 - 0.25)
        mane |= fill([(x + uy * 4 + ux * 3.2, y - ux * 4 + uy * 3.2), (x + uy * 11.6 - ux * 2.6, y - ux * 11.6 - uy * 2.6),
                      (x + uy * 4 - ux * 2.4, y - ux * 4 - uy * 2.4)])
    across = lambda x, y: (x + 0.5 - neck[0]) * -uy + (y + 0.5 - neck[1]) * ux
    def fur(x, y):
        if (x, y) in chest or across(x, y) > 2.6 and (x, y) not in trunk:
            return "v"
        return "A" if across(x, y) < -2.4 + (x + y) % 2 else "b"
    picture.add(mane, fur, line=False)
    # Le plastron, touffu.
    for k in range(3):
        x, y = shoulder[0] + 7.0 * along[0] - k * 1.4, shoulder[1] + 7.0 * along[1] - 3.5 + k * 3.4
        picture.add(fill([(x - 3, y - 2.5), (x + 3.4, y + 2.6), (x - 3.4, y + 2.6)]), "v", line=False)
    leg(picture, hip, foot(hip, 2), True, False)
    leg(picture, shoulder, foot(shoulder, 0), False, False)
    picture.part = "scarf"
    # L'echarpe : son bout flotte derriere lui, puis elle fait le tour du cou.
    knot = neck[0] + uy * 6.4 - ux * 0.5, neck[1] - ux * 6.4 - uy * 0.5
    for part, (long_, late) in enumerate(((13, 0.0), (9, 1.3))):
        x, y = knot
        strip = set()
        for k in range(long_ * 2):
            wave = math.sin(p["scarf"] * math.tau - k * 0.32 - late) * 0.5
            down = 1.25 - 1.25 * p["flow"] + wave + part * 0.45
            x, y = x - 0.5 * math.cos(down), y + 0.5 * math.sin(down)
            thick = 1.2 + 0.7 * k / long_ / 2
            strip |= blob([(x, y, thick), (x, y, thick)])
        picture.add(strip, "t", part)
    band = []
    for k in range(13):
        t = k / 12 * 2 - 1
        sag = 2.0 * (1 - t * t)
        band.append((neck[0] - uy * 7.8 * t - ux * sag, neck[1] + ux * 7.8 * t - uy * sag, 2.3))
    picture.add(blob(band), "t")
    picture.part = "head"
    head(picture, skull, -p["nod"], p["eyes"], p["jaw"], p["ears"], p["flip"], p["tongue"])
    picture.outline()
    return picture, {"head": skull, "neck": neck, "knot": knot, "move": move}

# ---------------------------------------------------------------- Les poses
STAND = [(0.5, 0), (3.0, 0), (-1.0, 0), (2.4, 0)]

def gallop(step):
    """Un vrai galop : les pattes arriere poussent, il s'etire, puis se ramasse."""
    t = step / 8
    def paw(late):
        u = (t - late) % 1
        if u < 0.4:  # au sol, elle part vers l'arriere
            return 10 - 20 * u / 0.4, 0
        u = (u - 0.4) / 0.6
        return -10 + 20 * (0.5 - 0.5 * math.cos(math.pi * u)), 7.5 * math.sin(math.pi * u)
    beat = math.tau * t
    return pose([paw(0.5), paw(0.62), paw(0.0), paw(0.12)], 1.2 + 1.6 * math.sin(beat - 0.6), 0.13 * math.sin(beat + 0.4),
                (2.0, -2.5 + 0.8 * math.sin(beat)), -0.05 + 0.08 * math.sin(beat + 1), ears=0.75,
                wag=(0.12 + 0.3 * math.sin(beat), -0.35 * math.cos(beat)), scarf=t, flow=0.95)

def breath(k):
    up = math.sin(math.tau * k / 6)
    return pose(STAND, 0.0, 0.0, (0, 0.7 * up), 0.02 * up, wag=(0.30 + 0.22 * up, 0.85 - 0.3 * up), scarf=k / 6, flow=0.12)

def swim(k):
    beat = math.tau * k / 4
    paw = lambda late: (6.5 * math.cos(beat - late), 6 + 4 * math.sin(beat - late))
    return pose([paw(0), paw(math.pi), paw(math.pi), paw(0)], 4 + 0.8 * math.sin(beat), 0.1, (1, 0), 0.08, ears=0.3,
                wag=(0.1 + 0.3 * math.sin(beat), 0.5 * math.cos(beat)), scarf=k / 4, flow=0.85)

def paddle(k):
    """Il avance dans l'eau, allonge : ses pattes tirent l'une apres l'autre."""
    beat = math.tau * k / 8
    paw = lambda late, x, y: (x + 8.5 * math.cos(beat - late), y + 4.2 * math.sin(beat - late))
    return pose([paw(0, 3, 8), paw(math.pi, 4, 9), paw(math.pi * 0.75, -4, 7), paw(math.pi * 1.75, -3, 8)], 4 + 0.7 * math.sin(2 * beat), 0.04,
                (2.2, -1.6 + 0.4 * math.sin(2 * beat)), 0.06, ears=0.55 + 0.15 * math.sin(beat),
                wag=(0.05 + 0.28 * math.sin(beat), 0.5 * math.cos(beat)), scarf=k / 8, flow=0.95)

def surge(k):
    """Une brassee vers le haut : il ramasse ses pattes, pousse, puis file."""
    front, hind = [((9, 15), (0, 10)), ((11, 11), (-2, 8)), ((7, 5), (-5, 4)), ((0, 3), (-8, 1)), ((-3, 4), (-9, 1)), ((-1, 6), (-7, 3))][k]
    pitch = (0.3, 0.38, 0.48, 0.54, 0.52, 0.44)[k]
    return pose([front, (front[0] + 2.5, front[1] + 1.5), hind, (hind[0] + 2.5, hind[1] + 1.5)], 5, pitch, (1, 0), 0.1, ears=(0.3, 0.45, 0.7, 0.8, 0.75, 0.5)[k],
                wag=((-0.1, -0.2, -0.4, -0.55, -0.55, -0.4)[k], (0.4, 0.3, 0.1, -0.1, 0.1, 0.3)[k]), scarf=k / 6, flow=0.6)

def sink(k):
    """Il se laisse couler, les pattes molles et la queue en l'air."""
    beat = math.tau * k / 4
    sway = lambda late: (3 * math.cos(beat - late), 1.6 * math.sin(beat - late))
    feet = [(x + a, y + b) for (x, y), (a, b) in zip([(5, 7), (8, 9), (-3, 6), (0, 8)], map(sway, (0, 1.6, 3.1, 4.7)))]
    return pose(feet, 5, -0.12 + 0.04 * math.sin(beat), (0.5, 0.5), 0.14, ears=0.1 + 0.1 * (k % 2),
                wag=(0.8 + 0.16 * math.sin(beat), 0.4 + 0.2 * math.cos(beat)), scarf=k / 4, flow=1.6)

LYING = [(8, 0.0), (10, 0.0), (6.5, 0.0), (8.5, 0.0)]
SITTING = dict(lift=-1.5, pitch=0.5, squat=1.5)
SEAT = [(1.5, 0), (4, 0), (6.5, 0), (8.5, 0)]
sit = lambda **more: pose(SEAT, **{**SITTING, "wag": (-0.1, 0.5), "look": (-1.0, 0.5), "scarf": 0.1, **more})
lie = lambda **more: pose(LYING, **{"lift": -7.4, "wag": (-0.1, 0.35), "look": (2, -3.5), "nod": -0.12, "ears": 0.4, "eyes": "ferme", **more})

def haul(k):
    high, pull = k < 2, k % 2
    paws = [(16, 30 - 6 * pull), (15, 15 + 3 * pull)]
    feet = [(10, 0), (13, 9 - 3 * pull)]
    (far, near), (far_foot, near_foot) = (paws, feet[::-1]) if high else (paws[::-1], feet)
    return pose([near, far, near_foot, far_foot], 5 + 1.6 * pull, 0.95, (-7.5, 0.6), 0.3 - 0.12 * pull, ears=(0.1, 0.45)[pull],
                wag=(-0.35 + (0.25, 0.1, -0.25, -0.1)[k], 0.7), scarf=k / 4, flow=0.35 + 0.25 * pull, shift=-3)

ANIMATIONS = {
    "repos": [breath(k) for k in range(6)],
    "clignement": [pose(STAND, eyes="ferme", flow=0.12)],
    "regard": [pose(STAND, look=(-3.5, 0.5), flip=True, flow=0.12, wag=(0.5, 0.6)),
               pose(STAND, look=(-3.5, 1), flip=True, ears=0.15, flow=0.15, scarf=0.4, wag=(0.65, 0.5))],
    "course": [gallop(k) for k in range(8)],
    "saut": [pose([(8, 11), (11, 13), (-7, 0), (-9, 1)], 4.5, 0.48, (1, 0), 0.05, ears=0.5, wag=(-0.5, 0.2), flow=0.5),
             pose([(9, 13), (11, 15), (-9, 2), (-6, 4)], 6, 0.34, (1, 0), 0.05, ears=0.4, wag=(-0.4, 0.4), flow=0.4, scarf=0.4)],
    "sommet": [pose([(7, 9), (10, 11), (-5, 6), (-2, 8)], 6, 0.08, (1, 0), wag=(0.2, 0.5), flow=0.9),
               pose([(8, 8), (10, 10), (-6, 7), (-3, 9)], 6, 0.0, (1, 0), wag=(0.4, 0.4), flow=1.0, scarf=0.5)],
    "chute": [pose([(6, 4), (9, 6), (-5, 9), (-2, 11)], 5.5, -0.26, (0.5, 0.5), 0.2, ears=0.1, wag=(0.95, 0.4), flow=1.7),
              pose([(7, 5), (9, 7), (-6, 10), (-3, 12)], 5.5, -0.30, (0.5, 0.5), 0.22, ears=0.25, wag=(1.1, 0.2), flow=1.8, scarf=0.5)],
    "atterrissage": [pose([(5, 0), (7, 0), (-4, 0), (-1, 0)], -4.6, -0.06, (0.5, -2.5), eyes="ferme", ears=0.4, wag=(0.75, 0.4), flow=1.2),
                     pose([(3, 0), (5, 0), (-2, 0), (1, 0)], -2.0, 0, (0, -1), wag=(0.5, 0.6), flow=0.5)],
    "derapage": [pose([(9, 0), (11, 0), (6, 0), (9, 0)], -2.6, 0.16, (-2, 0.5), 0.1, ears=0.2, wag=(0.6, 0.4), flow=0.2, shift=-3),
                 pose([(9.5, 0), (11.5, 0), (6.5, 0), (9, 0)], -3.0, 0.2, (-2, 0.5), 0.12, ears=0.35, wag=(0.8, 0.3), flow=0.1, scarf=0.4, shift=-3)],
    "nage": [swim(k) for k in range(4)],
    "brule": [pose([(8 * (-1) ** k, 7 + 3 * (k % 2)), (-6 * (-1) ** k + 3, 10), (-7 * (-1) ** k, 6), (6 * (-1) ** k, 8)], 5, 0.1 * (-1) ** k,
                   (0, 1), 0.25, "peur", 0.9, 0.9, (0.9, 0.3 * (-1) ** k), k / 4, 1.5) for k in range(4)],
    "touche": [pose([(8, 9), (11, 11), (5, 5), (8, 7)], 4, 0.3, (-2, 0.5), 0.25, "mal", 0.55, 0.9, (0.6, 0.6), 0, 0.2, shift=-2),
               pose([(7, 7), (10, 9), (4, 3), (7, 5)], 3, 0.2, (-2, 0), 0.12, "mal", 0.3, 0.8, (0.5, 0.5), 0.5, 0.4, shift=-2)],
    # Il hurle.
    "victoire": [sit(look=(0, 1), nod=0.25, eyes="joie", ears=0.3),
                 sit(look=(-2, 1.5), nod=0.85, eyes="ferme", jaw=0.7, ears=0.8, wag=(0.1, 0.5), scarf=0.3),
                 sit(look=(-2.5, 1.5), nod=1.0, eyes="ferme", jaw=0.95, ears=0.9, wag=(0.25, 0.5), scarf=0.55),
                 sit(look=(-2, 1.5), nod=0.92, eyes="ferme", jaw=0.8, ears=0.85, wag=(0.1, 0.5), scarf=0.8)],
    "assis": [sit(), sit(wag=(0.15, 0.5), scarf=0.3), sit(wag=(0.05, 0.6), look=(-1, 0), scarf=0.6), sit(ears=0.25, scarf=0.8)],
    "baille": [sit(eyes="ferme", nod=-0.05), sit(eyes="ferme", nod=0.3, jaw=1.0, ears=0.8)],
    "sieste": [lie(), lie(look=(2, -3.0)), lie(look=(2, -2.8), scarf=0.3), lie(ears=0.15)],
    # Dresse contre le mur, les griffes dedans.
    "mur": [pose([(9, 21), (8, 14), (6, 2), (7, 7)], 5.5, 1.0, (-3, 0), 0.05, ears=0.3, wag=(-0.2, 0.9), flow=0.9, shift=-3),
            pose([(9, 20), (8, 13), (6, 1), (7, 6)], 5, 1.0, (-3, 0), 0.05, ears=0.4, wag=(-0.05, 0.9), flow=1.1, scarf=0.5, shift=-3)],
    "dash": [pose([(12, 9), (13, 11), (-12, 8), (-11, 10)], 4, 0.0, (3.5, -3.5), 0, "vitesse", 0, 1.0, (0.05, 0.1), 0.0, 1.05),
             pose([(12, 10), (13, 12), (-12, 9), (-11, 11)], 4, 0.03, (3.5, -3.5), 0, "vitesse", 0, 1.0, (0.12, -0.2), 0.5, 1.05)],
    "boule": [pose([(3, 7), (5, 8), (3, 7), (5, 8)], 2, -0.1, (-3, -4), -0.5, "ferme", 0, 0.8, (-0.3, -0.9), 0, 0.6)],
    # Il plonge, griffes devant.
    "pique": [pose([(6, 0), (9, 2), (-3, 14), (0, 16)], 5, -0.62, (0.5, 0), -0.1, "vitesse", 0.35, 0.9, (1.3, 0.2), 0, 1.9),
              pose([(6, 0), (9, 2), (-4, 14), (-1, 16)], 5, -0.62, (0.5, 0), -0.1, "vitesse", 0.35, 1.0, (1.45, 0.0), 0.5, 2.0)],
    "ebroue": [pose(STAND, look=(0.8 * way, -0.8), nod=-0.08 * way, eyes="ferme", ears=ears, wag=(0.3 + 0.2 * way, 0.7), scarf=k / 4, flow=0.2)
               for k, (way, ears) in enumerate([(-1, 1.0), (0, 0.3), (1, -0.45), (0, 0.3)])],
    "ebroue en courant": [{**gallop(k), "eyes": "ferme", "ears": (1.0, -0.4)[k % 2]} for k in range(8)],
    # Au bord du vide, une patte en l'air.
    "equilibre": [pose([(4 + 2 * way, 5 + 3 * way), (3.0, 0), (-1.0, 0), (2.4, 0)], 0.6, 0.12 * way, (-1, 0.6 * way), 0.1, "peur", 0.3, 0.7,
                       (0.7 + 0.5 * way, 0.4), k / 4, 0.4) for k, way in enumerate((1, 0, -1, 0))],
    # Sa plateforme va tomber : il pietine en regardant partout.
    "panique": [pose([(4, 5 * up), (3.0, 5 * (1 - up)), (-1.0, 4 * (1 - up)), (2.4, 4 * up)], 0.8 * up, -0.1 * way, (2.4 * way, -1.2 * up), 0.1, "peur",
                     (1.0, 0.2)[up], 0.7, (0.9 - 0.5 * up, 0.5), k / 4, 0.5) for k, (way, up) in enumerate([(-1, 0), (0, 1), (1, 0), (0, 1)])],
    # Il grimpe, dresse, les griffes l'une apres l'autre.
    "grimpe": [haul(k) for k in range(4)],
    # Trop grand pour une main : il baisse la tete et se frotte du museau.
    "caresse": [pose([(6, 0), (8.5, 0), (-1.0, 0), (2.4, 0)], -3.4, -0.16, (2.5 + 1.2 * way, -8.5 - 0.6 * abs(way)), -0.12 + 0.07 * way, "joie",
                     ears=0.45 + 0.2 * way, wag=(0.55 + 0.4 * (-1) ** k, 0.5), scarf=k / 4, flow=0.15) for k, way in enumerate((-1, 0, 1, 0))],
    "nage a plat": [paddle(k) for k in range(8)],
    "remonte": [surge(k) for k in range(6)],
    "coule": [sink(k) for k in range(4)],
    "salto": [pose([(9, 10), (11, 12), (-1, 7), (2, 9)], 4, -0.12, (1, -2.5), -0.3, "vitesse", 0, 0.8, (0.5, 0.5), 0, 1.2),
              pose([(4, 9), (6, 10), (6, 9), (8, 10)], 3, -0.2, (-3.5, -5), -0.75, "ferme", 0, 1.0, (0.7, -1.6), 0.3, 1.3),
              pose([(4, 10), (6, 11), (7, 10), (9, 11)], 3, -0.2, (-3.5, -5), -0.8, "joie", 0, 0.85, (0.9, -1.4), 0.6, 1.5),
              pose([(9, 9), (11, 11), (-6, 7), (-3, 9)], 5, 0.08, (1, 0), 0.1, "joie", 0, 0.45, (0.6, 0.2), 0.8, 1.2)],
    "gratte": [sit(eyes="joie" if k % 2 else "ferme", nod=-0.12 - 0.08 * (k % 2), look=(-2, -1), ears=0.5 * (k % 2), scarf=k / 4) for k in range(4)],
    # Le vent de sable : il baisse la tete, face au vent. Et un flocon.
    "vent de sable": [pose(STAND, look=(1.0, -3.2 - 0.3 * (k % 2)), nod=-0.16, eyes="plisse", ears=0.8 + 0.2 * (k % 2),
                           wag=(0.1 + 0.12 * (-1) ** k, 0.3), scarf=k / 4, flow=0.95) for k in range(4)],
    "vent de sable en courant": [{**gallop(k), "eyes": "plisse", "ears": 1.0} for k in range(8)],
    "flocon": [pose(STAND, look=(-1.5, 1.2), nod=0.5, ears=0.3, flow=0.1),
               pose(STAND, look=(-1.5, 1.2), nod=0.5, jaw=0.5, ears=0.2, wag=(0.5, 0.6), flow=0.1, tongue=3),
               pose(STAND, look=(-1.5, 1.2), nod=0.5, jaw=0.5, ears=0.35, wag=(0.25, 0.7), flow=0.1, scarf=0.4, tongue=3),
               pose(STAND, look=(0, 0.5), nod=0.15, eyes="joie", wag=(0.6, 0.6), flow=0.1),
               pose(STAND, look=(0, -0.3), nod=0.05, eyes="joie", ears=0.3, wag=(0.3, 0.7), flow=0.1, scarf=0.4)],
    # Essouffle : la tete basse, la langue pendante, puis un bon soupir.
    "essouffle": [pose(STAND, lift=-1.6 + 0.8 * full, look=(1.5, -6.5 + 1.2 * full), nod=-0.24 + 0.05 * full, eyes="ferme", jaw=0.55 - 0.15 * full, ears=0.5,
                       wag=(-0.25, 0.5), scarf=k / 4, flow=0.05, tongue=1.5) for k, full in enumerate((0, 1, 1, 0))]
                 + [pose(STAND, look=(-0.5, 0.8), nod=0.2, eyes="joie", ears=0.3, wag=(0.4, 0.6), flow=0.1)],
    # Arrete contre un mur, une patte de devant posee dessus.
    "contre un mur": [pose([(15, 15), (4, 0), (-1, 0), (2.4, 0)], 1 - 0.5 * (k == 1), 0.2, (-5, 1.5 - 0.5 * (k == 1)), 0.1, "ferme" if k == 2 else "ouvert",
                           ears=(0, 0, 0.1, 0.3)[k], wag=(0.35 + 0.1 * (k == 1), 0.6), scarf=k / 4, flow=0.1, shift=6) for k in range(4)],
    # Assis, il fredonne, la gueule a peine ouverte.
    "fredonne": [sit(look=(-1 + 1.2 * way, 0.8 - 0.8 * (k % 2)), nod=0.16 + 0.08 * way, eyes="joie", jaw=0.0 if k % 2 else 0.18, ears=0.1 + 0.1 * (k % 2),
                     wag=(0.05 + 0.12 * way, 0.5), scarf=k / 4) for k, way in enumerate((-1, 0, 1, 0))],
}
# La patte arriere qui gratte sous le menton.
for k, image in enumerate(ANIMATIONS["gratte"]):
    image["feet"] = [(1.5, 0), (4, 0), (13 + k % 2, 12 + 2.5 * (k % 2)), (8.5, 0)]

def creep(k):
    """Sous un plafond bas, il avance ventre a terre."""
    t = k / 4
    def paw(late):
        u = (t - late) % 1
        if u < 0.5:
            return 7 - 12 * u, 0
        return 1 + 12 * (u - 0.5), 2.6 * math.sin(math.tau * (u - 0.5))
    beat = math.tau * t
    return pose([paw(0), paw(0.5), paw(0.5), paw(0)], -7.0 + 0.4 * math.sin(2 * beat), 0.0, (3.0, -4.2), -0.02, ears=0.8,
                wag=(0.05 + 0.1 * math.sin(beat), 0.25 * math.cos(beat)), scarf=t, flow=0.75)

# Le renard passe partout debout : ces poses n'existent que pour le loup.
LOW = ([creep(k) for k in range(4)]
       + [lie(eyes="ouvert", ears=0.7, look=(2, -4.0 + 0.5 * k), scarf=k / 2, wag=(-0.1 + 0.2 * k, 0.35)) for k in range(2)])

def bite(base, **more):
    """Il gobe un monstre : la gueule grande ouverte, puis fermee d'un coup,
    puis il avale, la tete haute. La meme chose sur trois corps."""
    x, y = base["look"]
    return [{**base, **more, "look": (x + 1.0, y - 1.5), "nod": 0.16, "jaw": 1.0, "eyes": "ouvert", "ears": 0.7},
            {**base, **more, "look": (x + 2.0, y - 2.5), "nod": -0.1, "jaw": 0.0, "eyes": "vitesse", "ears": 0.9},
            {**base, **more, "look": (x - 1.5, y + 0.5), "nod": 0.42, "jaw": 0.0, "eyes": "joie", "ears": 0.3}]

BITES = bite(pose(STAND, flow=0.4, wag=(0.6, 0.5))) + [b for k in range(3) for b in [bite(gallop(2 * k + 1))[k]]] + bite(lie(), look=(2, -4.0))
# Couche, il ne leve pas la tete : le plafond est juste au-dessus.
for k, nod in enumerate((0.08, -0.12, 0.05)):
    BITES[6 + k].update(nod=nod, look=(2.5 - k * 0.5, -4.2))

for name, images in FOX:
    assert len(ANIMATIONS[name]) == len(images), name
POSES = [p for name, _ in FOX for p in ANIMATIONS[name]] + LOW + BITES

def lit(color, level):
    """La couleur, plus chaude au soleil et plus violette a l'ombre."""
    if level == 0:
        return color
    other, part = ((255, 245, 190), 0.32) if level > 0 else ((80, 35, 85), (0, 0.16, 0.3, 0.42)[-level])
    return tuple(round(a + (b - a) * part) for a, b in zip(color[:3], other)) + (255,)

SOFT = "odwtbBvlDaA"

def draw(picture):
    img = Image.new("RGBA", (W, H))
    for (x, y), c in picture.letters.items():
        x, y, level = x + LEFT, y + TOP, picture.levels[x, y]
        if 0 <= x < W and 0 <= y < H:
            img.putpixel((x, y), lit(COLORS[c], level) if c in SOFT else COLORS[c])
    return img

# Sur plusieurs lignes : certaines cartes graphiques refusent une image de plus
# de 8192 pixels de large. Le meme nombre est dans src/wolf.rs.
COLUMNS = 51

def sheet(images):
    lines = -(-len(images) // COLUMNS)
    full = Image.new("RGBA", ((W + 2) * COLUMNS, (H + 2) * lines))
    for i, image in enumerate(images):
        full.paste(image, ((W + 2) * (i % COLUMNS) + 1, (H + 2) * (i // COLUMNS) + 1))
    return full

if __name__ == "__main__":
    images = []
    for i, p in enumerate(POSES):
        picture, _ = build(p)
        out = [q for q in picture.letters if not (0 <= q[0] + LEFT < W and 0 <= q[1] + TOP < H)]
        if out:
            print("depasse :", i, len(out), min(q[0] for q in out), max(q[0] for q in out), min(q[1] for q in out), max(q[1] for q in out))
        images.append(draw(picture))
    sheet(images).save("assets/wolf.png", optimize=True)
