"""Dessine les boss (pip install pillow) :
- assets/bosses.png : une ligne par boss, tourne vers la gauche, et 32 images
  de 48x48 par ligne (voir POSES) ;
- assets/boss_shots.png : leurs tirs, l'etoile, la grille et l'eclair, en 16x16.
L'ordre est celui de src/boss.rs. Apres un changement, relancer aussi
generate_story.py, generate_achievements.py et generate_cover.py."""
import math
from PIL import Image, ImageDraw

N = 48
INK = (35, 25, 40, 255)
WHITE = (255, 255, 255, 255)

def rgb(text):
    return tuple(int(text[i:i + 2], 16) for i in (0, 2, 4)) + (255,)

def outlined(img):
    """Ajoute un contour d'encre autour du dessin."""
    out = img.copy()
    w, h = img.size
    for x in range(w):
        for y in range(h):
            if img.getpixel((x, y))[3]:
                continue
            around = ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1))
            if any(0 <= a < w and 0 <= b < h and img.getpixel((a, b))[3] for a, b in around):
                out.putpixel((x, y), INK)
    return out

def canvas(size=N):
    img = Image.new("RGBA", (size, size))
    return img, ImageDraw.Draw(img)

def mix(color, other, part):
    return tuple(round(a + (b - a) * part) for a, b in zip(color[:3], other)) + (color[3],)

def relief(img):
    """Donne du volume a chaque grande zone d'une seule couleur : le haut prend
    la lumiere, le bas est a l'ombre. Les details poses dessus ne comptent pas
    comme des bords, et restent intacts."""
    pixels = img.load()
    w, h = img.size
    zones, small = [], set()
    todo = {(x, y) for y in range(h) for x in range(w) if pixels[x, y][3]}
    while todo:
        start = todo.pop()
        zone, border = {start}, [start]
        while border:
            x, y = border.pop()
            for near in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)):
                if near in todo and pixels[near] == pixels[start]:
                    todo.remove(near)
                    zone.add(near)
                    border.append(near)
        if len(zone) < 28:
            small |= zone
        elif pixels[start] != INK:
            zones.append(zone)
    shaded = []
    for zone in zones:
        inside = zone | small
        for x, y in zone:
            above = next((i for i in range(1, 3) if (x, y - i) not in inside), 3)
            below = next((i for i in range(1, 5) if (x, y + i) not in inside), 5)
            # Un tramage adoucit le passage a l'ombre.
            if above == 1 or (above == 2 and (x + y) % 2):
                shaded.append((x, y, mix(pixels[x, y], (255, 240, 205), 0.3)))
            elif below <= 2 or (below <= 4 and (x + y) % 2):
                shaded.append((x, y, mix(pixels[x, y], (45, 15, 70), 0.26)))
    for x, y, color in shaded:
        pixels[x, y] = color
    return img

class Layers:
    """Des morceaux poses l'un sur l'autre, chacun avec son relief et son
    contour : la tete se detache du corps."""
    def __init__(self):
        self.images = []

    def new(self):
        img, d = canvas()
        self.images.append(img)
        return d

    def flat(self):
        out = Image.new("RGBA", (N, N))
        for img in self.images:
            out.alpha_composite(outlined(relief(img)))
        return out

def img_is_dark(d, x, y):
    return sum(d._image.getpixel((x, y))[:3]) < 350

def eye(d, x, y, mood, color=WHITE, pupil=INK, size=5):
    """Un oeil fache ; une croix quand il est sonne ; plisse sur un coup."""
    ink = WHITE if mood in ("sonne", "touche") and img_is_dark(d, x, y) else INK
    if mood == "sonne":
        for i in range(size):
            d.point([(x + i, y + i), (x + size - 1 - i, y + i)], ink)
        return
    if mood == "touche":  # ">"
        for i in range(size):
            d.point((x + size - 1 - abs(size // 2 - i) * 2, y + i), ink)
            d.point((x + size - 2 - abs(size // 2 - i) * 2, y + i), ink)
        return
    d.rectangle((x, y, x + size - 1, y + size - 1), color)
    d.rectangle((x + 1, y + 2, x + 2, y + size - 1), pupil)
    if pupil == INK:
        d.point((x + 2, y + 2), WHITE)  # reflet
    d.line((x - 1, y - 1, x + size - 1, y + 1), INK, 2 if mood == "fache" else 1)  # sourcil

class Pose:
    """step : les pattes ; down : le corps qui descend ; t : de 0 a 4, pour ce
    qui bat ou ondule (ailes, queues, plume) ; part : l'avancement, de 0 a 1."""
    def __init__(self, name, step, down, t, mood="calme", part=0.0):
        self.name, self.step, self.down, self.t, self.mood = name, step, down, t, mood
        self.angry = mood == "fache"
        self.part = part

    def wave(self, size=1.0, shift=0.0):
        """Un va-et-vient, arrondi au pixel."""
        return round(size * math.sin((self.t + shift) * math.pi / 2))

    def cycle(self, *values):
        """La valeur du moment, entre les quatre temps donnes."""
        i = int(self.t) % 4
        return round(values[i] + (values[(i + 1) % 4] - values[i]) * (self.t % 1))

# Meme ordre que `pose` dans src/boss.rs.
POSES = (
    [Pose("marche", round(3 * math.sin(i * math.pi / 4)), i // 2 % 2, i / 2) for i in range(8)]
    + [Pose("elan", 1, 2 + i % 2, i, "fache", i / 3) for i in range(4)]
    + [Pose("attaque", s, d, t, "fache", i / 3) for i, (s, d, t) in enumerate([(3, 1, 1), (1, 0, 2), (-3, 0, 3), (-1, 1, 0)])]
    + [Pose("sonne", 0, 4 + i // 2, i, "sonne", i / 3) for i in range(4)]
    + [Pose("touche", -1, 2 - i, i, "touche", i) for i in range(2)]
    + [Pose("cri", 0, 0, 1 + i, "fache", i) for i in range(2)]
    # Ses deux attaques speciales : voir src/boss/tricks.rs.
    + [Pose("ruse", 3 - 6 * (i % 2), 2 + i % 2, i, "fache", i / 3) for i in range(4)]
    + [Pose("tour", 1, i % 2, i, "fache", i / 3) for i in range(4)]
)
FIRST = {name: [p.name for p in POSES].index(name) for name in ("marche", "elan", "attaque", "sonne", "touche", "cri", "ruse", "tour")}

def crown(d, x, y, w=11):
    gold, dark = rgb("ffcd28"), rgb("c88c14")
    d.rectangle((x, y + 4, x + w - 1, y + 7), gold)
    for i in (0, w // 2, w - 1):
        d.line((x + i, y, x + i, y + 4), gold)
    for i in (1, w // 2 - 1, w // 2 + 1, w - 2):
        d.line((x + i, y + 2, x + i, y + 4), gold)
    d.line((x, y + 7, x + w - 1, y + 7), dark)
    d.point([(x + w // 2, y + 5), (x + 2, y + 5), (x + w - 3, y + 5)], rgb("dc323c"))

def scarab(p):
    layers = Layers()
    shell, light, dark = rgb("1e9696"), rgb("5ad7c3"), rgb("126070")
    gold, skin, joint = rgb("ffcd28"), rgb("4b3e64"), rgb("6e5a8c")
    b = min(p.down, 3)
    d = layers.new()
    for i, x in enumerate((15, 25, 35)):  # pattes, avec leur genou
        s = p.step if i % 2 else -p.step
        d.line((x + 2, 36 + b // 2, x - 2 + s, 41), skin, 4)
        d.line((x - 2 + s, 41, x - 5 + s, 46), skin, 3)
        d.rectangle((x - 3 + s, 40, x - 1 + s, 41), joint)
    d = layers.new()
    if p.name in ("cri", "tour"):  # il ouvre sa carapace et deploie ses ailes
        beat = 2 * (int(p.part) if p.name == "cri" else int(p.t) % 2)
        d.ellipse((24, 2 + beat, 46, 20), (215, 240, 255, 235))
        d.ellipse((13, 1 + beat, 32, 16), (215, 240, 255, 235))
        d.line((26, 17, 40, 7 + beat), rgb("96c8e6"))
        d = layers.new()
        d.pieslice((13, 18, 44, 58), 180, 360, skin)
        d.pieslice((2, 12, 34, 52), 180, 270, shell)
        d.pieslice((14, 14, 46, 54), 280, 360, dark)
    else:
        d.pieslice((9, 12 + b, 46, 62 + b), 180, 360, shell)  # carapace
        d.pieslice((9, 12 + b, 46, 62 + b), 292, 360, dark)
        d.arc((14, 16 + b, 41, 58 + b), 195, 262, light, 2)
        d.line((29, 13 + b, 33, 36), INK)
        for x, y in ((38, 26), (41, 31), (36, 32), (15, 31), (21, 33)):  # taches
            d.rectangle((x, y + b // 2, x + 1, y + 1 + b // 2), light if x < 30 else shell)
        d.ellipse((23, 19 + b, 31, 27 + b), INK)
        d.ellipse((24, 20 + b, 30, 26 + b), gold)  # le soleil sur son dos
        d.point((26, 22 + b), WHITE)
        rays = [(27, 17), (27, 29), (21, 23), (33, 23)] if int(p.t) % 2 == 0 else [(23, 19), (31, 19), (23, 27), (31, 27)]
        d.point([(x, y + b) for x, y in rays], gold)
    d.rectangle((10, 35, 45, 39), gold)
    d.line((10, 39, 45, 39), rgb("c88c14"))
    for x in range(14, 45, 6):  # rivets
        d.point((x, 37), rgb("c88c14"))
    drop = {"elan": 4, "attaque": 5, "ruse": 9 + p.wave(1), "tour": 1, "sonne": 4 + p.wave(1), "touche": -1, "cri": -4}.get(p.name, p.down)
    push = {"elan": 3, "attaque": -1, "ruse": 1, "tour": -1, "touche": 3 + int(p.part)}.get(p.name, 0)  # la tete recule, puis pointe
    x, y = 2 + push, 21 + drop
    d = layers.new()
    horn = rgb("fff0c8")
    tip = [(1, -4), (4, -10)] if p.name not in ("attaque", "ruse") else [(-2, 0), (-2, -6)]
    d.line((x + 3, y + 3, x - 1 + tip[0][0], y - 1 + tip[0][1]), horn, 3)
    d.line((x - 1 + tip[0][0], y - 1 + tip[0][1], x - 2 + tip[1][0], y + tip[1][1]), horn, 2)
    d = layers.new()
    d.ellipse((x, y, x + 16, y + 18), skin)  # tete
    d.arc((x + 2, y + 2, x + 14, y + 16), 200, 260, joint, 2)
    eye(d, x + 3, y + 6, p.mood, rgb("ff5a3c") if p.angry else WHITE)
    if p.name in ("cri", "touche"):
        d.rectangle((x + 1, y + 12, x + 8, y + 16), rgb("8c1e28"))
        d.line((x + 1, y + 12, x + 8, y + 12), WHITE)
        d.point([(x + 2, y + 16), (x + 5, y + 16)], WHITE)
    else:
        d.line((x + 1, y + 15, x + 7, y + 15), gold)
        d.point([(x + 1, y + 16), (x + 5, y + 16)], WHITE)  # mandibules
    d = layers.new()
    crown(d, x + 6, y - 7 + (1 if int(p.t) == 1 else 0))
    if p.name == "ruse":  # le sable vole
        d = layers.new()
        for i, (a, b) in enumerate(((1, 40), (12, 38), (21, 41), (31, 39), (42, 41), (6, 34), (37, 34))):
            jump = (i * 3 + int(p.t) * 4) % 9
            d.rectangle((a, b - jump, a + 2, b + 2 - jump), rgb("f6d492" if i % 2 else "dcb06a"))
        d.ellipse((0, 42, 14, 50), rgb("f6d492"))
        d.ellipse((26, 43, 47, 51), rgb("f6d492"))
    return layers.flat()

def queen(p):
    layers = Layers()
    yellow, dark, black = rgb("ffc828"), rgb("e18c14"), rgb("4b365f")
    wing, far, vein = (215, 240, 255, 235), (170, 205, 235, 235), rgb("96c8e6")
    up = {"sonne": 13 + 2 * abs(p.wave()), "touche": 11}.get(p.name, p.cycle(0, 5, 10, 5))
    d = layers.new()  # les ailes du fond
    d.ellipse((20, 4 + up, 37, 18 + up // 2), far)
    d = layers.new()
    d.ellipse((29, 10 + up, 46, 22 + up // 2), wing)
    d = layers.new()
    d.ellipse((25, 1 + up, 45, 17 + up // 2), wing)
    d.line((28, 14 + up // 2, 41, 7 + up), vein)
    d.line((31, 13 + up // 2, 36, 5 + up), vein)
    # L'abdomen se balance, et se replie dard en avant pour piquer.
    sway = {"elan": 3, "attaque": -3, "cri": -5, "touche": 3, "tour": -6}.get(p.name, p.wave(1.4))
    long = 3 if p.name in ("attaque", "cri", "tour") else 0
    d = layers.new()
    d.polygon([(25 + sway, 38), (33 + sway, 38), (28 + sway * 2, 45 + long // 2)], rgb("dce6f0"))  # dard
    d = layers.new()
    body = (17 + sway // 2, 18, 41 + sway // 2, 41)
    d.ellipse(body, yellow)
    img = layers.images[-1]
    for x in (23, 30, 37):  # rayures bombees
        for y in range(18, 42):
            bend = round(((y - 29) / 9) ** 2)
            for dx in range(3):
                if x + dx - bend >= 0 and img.getpixel((x + dx - bend, y)) == yellow:
                    img.putpixel((x + dx - bend, y), black)
    d = layers.new()
    for i, x in enumerate((15, 19, 23)):  # petites pattes
        s = p.wave(1.5, i)
        d.line((x, 33, x - 1 + s, 37), black, 2)
        d.line((x - 1 + s, 37, x - 3 + s, 39), black)
    d = layers.new()
    fluff = rgb("fff0b4")
    d.ellipse((13, 21, 24, 34), fluff)  # col de fourrure
    d.polygon([(22, 21), (27, 22), (24, 25), (28, 28), (24, 30), (25, 34), (19, 34)], fluff)
    b = {"sonne": p.down - 1, "touche": -2, "elan": 2, "ruse": -2, "tour": 3}.get(p.name, abs(p.wave()))
    bend = -abs(p.wave(2))
    d = layers.new()
    for x in (8, 13):  # antennes
        d.line((x, 15 + b, x - 5 + bend // 2, 8 + b), black)
        d.rectangle((x - 6 + bend // 2, 6 + b, x - 5 + bend // 2, 7 + b), black)
    d = layers.new()
    d.ellipse((3, 14 + b, 21, 32 + b), yellow)
    eye(d, 6, 20 + b, p.mood, rgb("ff5a3c") if p.angry else WHITE)
    if p.mood in ("calme", "fache"):  # des cils de reine
        d.point([(11, 19 + b), (12, 18 + b), (12, 21 + b)], INK)
    if p.name in ("cri", "touche", "ruse"):
        d.ellipse((6, 27 + b, 11, 31 + b), INK)
        d.point([(8, 30 + b), (9, 30 + b)], rgb("dc323c"))
        d.point([(7, 28 + b), (10, 28 + b)], WHITE)
    elif p.angry:
        d.rectangle((7, 28 + b, 11, 29 + b), INK)
        d.point([(8, 28 + b), (10, 28 + b)], WHITE)
    else:
        d.line((7, 28 + b, 11, 28 + b), INK)
    d.rectangle((13, 26 + b, 15, 27 + b), rgb("ff8c8c"))
    d = layers.new()
    crown(d, 8 + (3 if p.name == "sonne" else 0), 6 + b)
    out = layers.flat()
    if p.name == "ruse":  # son appel resonne
        d = ImageDraw.Draw(out)
        for i in range(2):
            size = 3 + (int(p.t) + 2 * i) % 4 * 2
            d.arc((3 - size, 27 - size, 3 + size, 27 + size), 110, 250, rgb("fff0b4"))
    return out

def jelly(p):
    layers = Layers()
    pink, light, dark = rgb("ff78b4"), rgb("ffc3e1"), rgb("d23c82")
    # Il s'ecrase et s'etire : (haut, demi-largeur).
    top, half = {
        "marche": lambda: (13 + p.wave(2.5), 19 + p.wave(1)),
        "elan": lambda: (19 + round(3 * p.part), 21 + round(p.part)),
        "attaque": lambda: [(9, 17), (10, 17), (11, 18), (13, 19)][round(3 * p.part)],
        "sonne": lambda: (22 + p.wave(1.5), 22 - p.wave(1)),
        "touche": lambda: (18 - 2 * p.part, 22 - p.part),
        "cri": lambda: (9 + p.part, 18),
        "ruse": lambda: [(20, 22), (12, 18), (9, 16), (15, 20)][int(p.t)],
        "tour": lambda: [(17, 21), (16, 22), (12, 19), (14, 19)][int(p.t)],
    }[p.name]()
    lean = {"attaque": -1, "tour": [2, 3, -4, -2][int(p.t)], "sonne": p.wave(2.4), "touche": 3 - 2 * p.part}.get(p.name, p.wave(1))
    def x(value, y):
        """Le haut penche, le bas reste colle au sol."""
        return value + round(lean * (46 - y) / 30)
    d = layers.new()
    d.pieslice((24 - half, top, 23 + half, 92 - top), 180, 360, pink)
    d.pieslice((24 - half, top, 23 + half, 92 - top), 304, 360, dark)
    d.pieslice((24 - half, top, 19 + half, 86 - top), 180, 360, pink)
    d.rectangle((24 - half, 44, 23 + half, 46), dark)
    for i, a in enumerate(range(int(24 - half), int(20 + half), 6)):  # il degouline
        d.rectangle((a, 43, a + 2, 45 + (i + int(p.t)) % 2), pink)
    d.arc((24 - half + 4, top + 4, 20 + half, 90 - top), 190, 250, light, 3)
    d.rectangle((24 - half + 6, 40, 24 - half + 7, 41), light)
    drift = [p.wave(1.6, i) for i in range(4)]
    for (a, y, c), move in zip(((34, 34, "5ac8ff"), (30, 40, "ffe15a"), (12, 39, "8ce66e"), (37, 40, "b478ff")), drift):
        y = max(y + move, top + 12)
        d.ellipse((a - 1, y - 1, a + 4, y + 4), dark)
        d.ellipse((a, y, a + 3, y + 3), rgb(c))  # bonbons avales
        d.point((a + 1, y + 1), WHITE)
    y = top + (8 if top > 17 else 12)
    c = x(0, y)
    if p.name != "touche":  # les joues
        d.rectangle((8 + c, y + 8, 10 + c, y + 9), rgb("ff4b8c"))
        d.rectangle((27 + c, y + 8, 29 + c, y + 9), rgb("ff4b8c"))
    eye(d, 11 + c, y, p.mood, size=6)
    eye(d, 22 + c, y, p.mood, size=6)
    if p.name in ("attaque", "cri", "touche", "ruse") or (p.name == "tour" and p.t >= 2):
        d.ellipse((14 + c, y + 8, 23 + c, y + (16 if p.name == "cri" else 14)), INK)
        d.rectangle((17 + c, y + 12, 20 + c, y + 13), rgb("dc323c"))
        d.line((17 + c, y + 9, 20 + c, y + 9), WHITE)
    elif p.name == "sonne":
        d.line([(14 + c, y + 9), (17 + c, y + 8), (20 + c, y + 10), (23 + c, y + 9)], INK, 2)
    else:
        d.line((14 + c, y + 9, 23 + c, y + 9), INK, 2)
        if p.angry:
            d.point([(15 + c, y + 9), (22 + c, y + 9)], WHITE)
    if p.name == "tour" and p.t < 2:  # les joues pleines
        for a in (5, 27):
            d.ellipse((a + c, y + 6, a + 7 + c, y + 13), light)
    cream = rgb("fff8f0")
    c = x(0, top)
    jump = {"touche": 4 - 2 * p.part, "attaque": 0}.get(p.name, max(0, p.wave(1.4, -1)))
    d = layers.new()  # la cerise et sa queue
    d.line((24 + c * 2, top - 7 - jump, 27 + c * 2, max(1, top - 10 - jump)), rgb("5aa03c"))
    d.ellipse((21 + c * 2, top - 8 - jump, 27 + c * 2, top - 2 - jump), rgb("dc323c"))
    d.point((23 + c * 2, top - 6 - jump), WHITE)
    d = layers.new()  # la creme
    d.ellipse((13 + c, top - 3, 35 + c, top + 6), cream)
    d.ellipse((17 + c, top - 6, 30 + c, top + 3), cream)
    for i, a in enumerate((15, 21, 28)):  # elle coule
        d.rectangle((a + c, top + 4, a + 3 + c, top + 7 + (i + int(p.t)) % 2), cream)
    for a, b, color in ((17, 1, "5ac8ff"), (24, 2, "ffb432"), (30, 1, "8ce66e"), (21, -2, "ff78b4")):
        d.line((a + c, top + b, a + 1 + c, top + b), rgb(color))  # vermicelles
    layers.images[-2:] = layers.images[:-3:-1]
    return layers.flat()

def kuro(p):
    layers = Layers()
    fur, light, dark = rgb("4b4269"), rgb("7d72a5"), rgb("322b46")
    violet, glow, mask = rgb("a03cff"), rgb("e1aaff"), rgb("f5ebff")
    down = min(p.down, 5)
    # Cinq queues au bout en feu violet : en eventail, couchees ou tombantes.
    spread, base = {"attaque": (11, -6), "sonne": (15, -28), "touche": (30, 14), "cri": (29, 14), "elan": (27, 6), "ruse": (34, -12), "tour": (33, 2)}.get(p.name, (24, 6))
    for i in (4, 0, 3, 1, 2):  # celle du milieu devant
        d = layers.new()
        wag = math.sin(p.t * math.pi / 2 + i * 1.1) * 7
        for r in range(4, 21):
            angle = math.radians(base + spread * i + wag * r / 20)
            x, y = 31 + math.cos(angle) * r * 0.8, 33 - math.sin(angle) * r + down / 2
            s = 2.6 if r < 13 else 3.4 - (r - 13) * 0.35
            hot = 12 if p.angry else 14
            color = (light if i % 2 else fur) if r < hot else violet if r < hot + 4 else glow
            if p.name == "tour" and r >= hot:  # elles s'embrasent
                s += 0.8 + (int(p.t) + i) % 2 * 0.7
            d.ellipse((x - s, y - s, x + s, y + s), color)
    d = layers.new()  # les pattes du fond
    for x, s in ((23, p.step), (34, p.step)):
        d.line((x, 38, x + s, 44), dark, 4)
        d.rectangle((x + s - 3, 44, x + s + 1, 46), dark)
    d = layers.new()
    d.ellipse((16, 27 + down, 38, 42), fur)  # corps
    for x, s in ((18, -p.step), (30, -p.step)):
        d.line((x, 38, x + s, 44), fur, 5)
        d.rectangle((x + s - 3, 44, x + s + 2, 46), fur)
        d.point([(x + s - 2, 46), (x + s, 46)], INK)  # griffes
    puff = abs(p.wave(1))
    d.polygon([(14, 28 + down), (26, 28 + down), (25, 35 + down // 2), (22, 34 + down // 2), (20, 40),
               (18, 35 + down // 2), (15 - puff, 37)], light)  # poitrail ebouriffe
    y = 9 + down + (2 if p.name == "elan" else 0)
    ear = 5 if p.name in ("attaque", "touche", "sonne", "ruse") else 0  # oreilles couchees
    twitch = 1 if p.name == "marche" and p.t >= 3 else 0
    d = layers.new()
    d.polygon([(18, y + 3), (26 + ear // 2, y - 8 + ear + twitch), (27, y + 8)], fur)
    d.polygon([(21, y + 3), (25 + ear // 2, y - 3 + ear // 2 + twitch), (25, y + 5)], violet)
    d = layers.new()
    d.polygon([(9, y + 8), (9 + ear, y - 8 + ear), (17, y + 3)], fur)
    d.ellipse((7, y, 28, y + 19), fur)
    d.polygon([(9, y + 9), (0, y + 15), (3, y + 18), (18, y + 18)], fur)
    d.polygon([(24, y + 10), (31, y + 14), (27, y + 15), (29, y + 19), (22, y + 18)], fur)  # joue
    d.polygon([(11, y + 5), (11 + ear, y - 3 + ear // 2), (15, y + 3)], violet)
    d.polygon([(3, y + 17), (13, y + 13), (20, y + 18), (8, y + 19)], light)
    d.rectangle((0, y + 13, 2, y + 15), INK)  # truffe
    d.point((1, y + 13), light)
    d.line((14, y + 1, 14, y + 6), mask)  # marques blanches
    d.line((18, y + 1, 18, y + 5), mask)
    d.line((22, y + 12, 26, y + 11), mask)
    d.line((21, y + 15, 25, y + 15), mask)
    eye(d, 10, y + 8, p.mood, rgb("ff3c3c"), rgb("ffe65a"), 4)
    eye(d, 18, y + 8, p.mood, rgb("ff3c3c"), rgb("ffe65a"), 4)
    if p.name == "cri":  # la gueule ouverte, pleine de feu
        big = int(p.part)
        d.polygon([(2, y + 17), (15, y + 17), (12, y + 24), (6, y + 24)], INK)
        d.ellipse((4 - big, y + 18, 12 + big, y + 23), violet)
        d.ellipse((6 - big, y + 19, 10 + big, y + 22), glow)
        d.point([(4, y + 17), (8, y + 17), (13, y + 17)], WHITE)
    elif p.name in ("attaque", "elan", "ruse", "tour"):
        d.line((5, y + 17, 14, y + 17), INK)
        d.point([(5, y + 17), (7, y + 17), (9, y + 17), (11, y + 17), (13, y + 17)], WHITE)
    elif p.name == "sonne":
        d.rectangle((6, y + 18, 9, y + 21 + int(p.t) % 2), rgb("ff8cb4"))  # langue pendante
    out = layers.flat()
    if p.name == "ruse":  # il se dissout en fumee violette
        for x in range(N):
            for y in range(N):
                if out.getpixel((x, y))[3] and (x * 3 + y * 5) % 8 < 2 * int(p.t):
                    out.putpixel((x, y), violet if (x + y) % 3 else (0, 0, 0, 0))
    return out

def barrel(d, x, y):
    """Un baril de poudre, de 12 sur 13."""
    d.rectangle((x + 1, y, x + 10, y + 12), rgb("8c5a32"))
    d.rectangle((x, y + 2, x + 11, y + 10), rgb("8c5a32"))
    for a in (3, 7):
        d.line((x + a, y, x + a, y + 12), rgb("643c23"))
    for b in (2, 10):
        d.line((x, y + b, x + 11, y + b), rgb("96a0be"))
    d.rectangle((x + 4, y + 4, x + 7, y + 7), rgb("dc323c"))

def captain(p):
    """Un morse pirate : tricorne, defenses, canon a la main et crochet."""
    layers = Layers()
    skin, light, dark = rgb("af8074"), rgb("dcb4a0"), rgb("7d5855")
    coat, shade, gold = rgb("c8323c"), rgb("8c1e32"), rgb("ffcd28")
    hat, iron, shine = rgb("37305a"), rgb("555a78"), rgb("96a0be")
    leather, wood = rgb("643c2d"), rgb("c89650")
    down, step = min(p.down, 5), p.step
    charge = p.name in ("attaque", "ruse")
    keg = p.name == "tour"
    lift = max(0, p.wave(2)) if p.name == "marche" else 0
    d = layers.new()
    d.rectangle((32 + step, 40, 35 + step, 46), wood)  # jambe de bois
    d.line((32 + step, 43, 35 + step, 43), rgb("8c6432"))
    y = 21 + down
    tail = p.cycle(0, 2, 0, -1) + (3 if charge else 0)
    d = layers.new()
    d.polygon([(34, 33), (41, 32), (43 + tail, 43), (36 + tail, 44)], shade)  # pan du manteau
    d.line((37 + tail, 43, 43 + tail, 42), gold)
    d = layers.new()
    d.rectangle((17 - step, 40, 22 - step, 46 - lift), leather)  # botte
    d.rectangle((13 - step, 43 - lift, 22 - step, 46 - lift), leather)
    d.line((17 - step, 40, 22 - step, 40), gold)
    d = layers.new()
    d.ellipse((12, y, 41, 43), coat)  # manteau
    d.pieslice((12, y, 41, 43), 295, 65, shade)
    d.ellipse((13, y + 4, 25, 42), rgb("f0e6d2"))  # chemise
    d.line((25, y + 5, 26, 36), gold)
    d.rectangle((13, 36, 39, 38), hat)
    d.rectangle((17, 35, 21, 39), gold)  # boucle
    d.rectangle((18, 36, 20, 38), hat)
    for a in (6, 10, 14):
        if y + a < 36:
            d.point((29, y + a), gold)
    if not charge:
        swing = {"touche": -9, "cri": -6, "sonne": 2}.get(p.name, p.wave(1.4))
        d = layers.new()
        d.arc((39, y + 10 + swing, 46, y + 17 + swing), 270, 160, shine, 2)
        d = layers.new()
        d.line((35, y + 6, 41, y + 11 + swing), coat, 6)  # le bras du crochet
        d.line((40, y + 9 + swing, 43, y + 13 + swing), gold, 2)
    y = 9 + down + (-1 if p.name == "cri" else 0)
    x = {"touche": 2 + int(p.part), "attaque": -2, "ruse": 1, "cri": 2, "elan": 1}.get(p.name, 0)  # la tete
    d = layers.new()
    d.ellipse((10 + x, y, 32 + x, y + 18), skin)
    d.pieslice((10 + x, y, 32 + x, y + 18), 310, 60, dark)
    d.rectangle((26 + x, y + 11, 27 + x, y + 13), dark)  # oreille
    puff = 1 if p.name == "elan" else 0  # il gonfle les joues
    if p.name in ("attaque", "cri", "touche", "ruse", "tour"):
        d.rectangle((12 + x, y + 16, 16 + x, y + 20), rgb("8c1e28"))
        d.line((13 + x, y + 20, 15 + x, y + 20), rgb("ff8c96"))
    eye(d, 11 + x, y + 4, p.mood, rgb("ff5a3c") if p.angry else WHITE, size=4)
    d.rectangle((19 + x, y + 3, 24 + x, y + 7), INK)  # bandeau
    d.line((24 + x, y + 4, 31 + x, y + 1), INK)
    d.point((20 + x, y + 4), rgb("6e6496"))
    d = layers.new()  # le museau devant
    d.ellipse((14 + x, y + 9, 25 + x + puff, y + 17 + puff), light)
    d.ellipse((6 + x - puff, y + 9, 16 + x, y + 17 + puff), light)
    d.point([(9 + x, y + 13), (11 + x, y + 15), (18 + x, y + 13), (21 + x, y + 15), (20 + x, y + 11)], dark)
    d.rectangle((11 + x, y + 8, 15 + x, y + 10), INK)  # truffe
    d.point((12 + x, y + 8), light)
    d = layers.new()
    for a in (8 + x, 17 + x):  # defenses
        d.polygon([(a, y + 15), (a + 3, y + 15), (a + 2, y + 23), (a + 1, y + 23)], rgb("fff8e6"))
        d.line((a + 3, y + 15, a + 2, y + 23), rgb("c8b496"))
    # Le chapeau saute sur un coup, et glisse quand il est sonne.
    y += {"touche": -2 - int(p.part), "cri": -1, "sonne": 1}.get(p.name, 0)
    x += {"touche": 2, "sonne": -1}.get(p.name, 0)
    y = max(y - 1, 9)
    d = layers.new()
    wave = p.wave(1.4)
    feather, tip = rgb("5ad7c3"), rgb("beffeb")
    d.line((28 + x, y - 6, 34 + x, y - 8 + wave), feather, 3)  # plume
    d.line((34 + x, y - 8 + wave, 38 + x, y - 7 + wave * 2), feather, 2)
    d.line((30 + x, y - 7, 35 + x, y - 8 + wave), tip)
    d = layers.new()
    d.polygon([(4 + x, y + 3), (8 + x, y - 5), (18 + x, y - 9), (29 + x, y - 6), (37 + x, y + 2), (22 + x, y), (12 + x, y + 2)], hat)
    d.line([(4 + x, y + 3), (12 + x, y + 2), (22 + x, y), (37 + x, y + 2)], gold)
    d.rectangle((15 + x, y - 6, 19 + x, y - 3), WHITE)  # tete de mort
    d.point([(16 + x, y - 5), (18 + x, y - 5)], INK)
    d.rectangle((16 + x, y - 2, 18 + x, y - 2), WHITE)
    if charge:  # le canon sur la hanche, le crochet en avant
        arm = 24 + p.wave(2)
        d = layers.new()
        d.rectangle((20, 33, 34, 39), iron)
        d.line((21, 34, 33, 34), shine)
        d.rectangle((18, 32, 21, 40), hat)
        if p.name == "ruse":  # son crochet est au bout de la chaine
            d = layers.new()
            for a in (0, 4):
                d.rectangle((a, arm + 2 - a // 4, a + 2, arm + 4 - a // 4), shine)
        else:
            d = layers.new()
            d.arc((0, arm - 5, 8, arm + 3), 90, 340, shine, 2)
        d = layers.new()
        d.line((22, 32, 9, arm + 4), coat, 6)
        d.ellipse((6, arm + 1, 11, arm + 6), gold)
        return layers.flat()
    if keg:  # un baril de poudre a bout de bras, puis lance
        high = [30, 26, 21, 24][int(p.t)]
        if p.t < 2:
            d = layers.new()
            barrel(d, 0, high - 9)
        d = layers.new()
        d.line((22, 31, 9, high + 6), coat, 6)
        d.ellipse((5, high + 2, 11, high + 8), skin)
        return layers.flat()
    # Le canon : porte, pointe, cabre par le tir, ou tombe et fumant.
    x, y = {"elan": (2, 29), "cri": (6 - 2 * int(p.part), 31), "sonne": (0, 38), "touche": (4, 34)}.get(p.name, (0, 30 + abs(p.wave())))
    d = layers.new()
    d.rectangle((3 + x, y, 18 + x, y + 6), iron)
    d.line((4 + x, y + 1, 17 + x, y + 1), shine)
    tilt = 2 if p.name == "cri" else 0
    d.rectangle((1 + x, y - 1 - tilt, 4 + x, y + 7 - tilt), hat)
    d.rectangle((13 + x, y, 14 + x, y + 6), gold)
    d.rectangle((7 + x, y, 7 + x, y + 6), hat)
    d = layers.new()
    d.ellipse((15 + x, y + 1, 21 + x, y + 7), skin)
    d.line((16 + x, y + 4, 18 + x, y + 4), dark)
    if p.name == "elan":  # la meche brule
        d = layers.new()
        d.line((17 + x, y - 1, 19 + x, y - 3), rgb("f0e6d2"))
        s = 1 + int(p.t) % 2
        d.ellipse((19 + x - s, y - 4 - s, 19 + x + s, y - 4 + s), rgb("ff8c28"))
        d.point((19 + x, y - 4), rgb("fff5b4"))
    if p.name == "sonne":
        d = layers.new()
        rise = int(p.t)
        for a, top, r in ((3, 31, 2), (1, 26, 2), (5, 22, 1)):
            d.ellipse((a + rise // 2, top - rise, a + rise // 2 + 2 * r, top - rise + 2 * r), rgb("d7d2e1"))
    return layers.flat()

def shots():
    frames = []
    def new():
        img, d = canvas(16)
        frames.append(img)
        return d
    d = new()  # dard, pointe vers la droite
    d.polygon([(2, 5), (2, 10), (14, 8), (14, 7)], rgb("fff0b4"))
    d.rectangle((2, 5, 5, 10), rgb("ffc828"))
    d = new()  # onde de choc
    d.polygon([(1, 15), (4, 6), (8, 2), (12, 6), (14, 15)], rgb("fff0fa"))
    d.polygon([(4, 15), (6, 9), (8, 6), (10, 9), (12, 15)], rgb("ff96c8"))
    d = new()  # rocher
    d.polygon([(2, 9), (4, 3), (10, 1), (14, 6), (13, 12), (7, 14), (3, 13)], rgb("b48c5a"))
    d.polygon([(4, 7), (6, 4), (9, 3), (8, 7)], rgb("dcb982"))
    d = new()  # feu violet
    d.ellipse((2, 2, 13, 13), rgb("7828dc"))
    d.ellipse((4, 4, 11, 11), rgb("b45aff"))
    d.ellipse((6, 6, 9, 9), rgb("f5e1ff"))
    d = new()  # etoile
    points = []
    for i in range(10):
        r = 7 if i % 2 == 0 else 3
        a = math.radians(-90 + 36 * i)
        points.append((7.5 + r * math.cos(a), 7.5 + r * math.sin(a)))
    d.polygon(points, rgb("ffe15a"))
    frames[:] = [outlined(relief(f)) for f in frames]
    d = new()  # grille
    for x in (2, 10):
        d.rectangle((x, 0, x + 3, 15), rgb("8791aa"))
        d.line((x, 0, x, 15), rgb("c8d2e6"))
        d.line((x + 4, 0, x + 4, 15), INK)
        d.line((x - 1, 0, x - 1, 15), INK)
    d.rectangle((0, 6, 15, 9), rgb("646e87"))
    d.line((0, 5, 15, 5), INK)
    d.line((0, 10, 15, 10), INK)
    d = new()  # boulet
    d.ellipse((2, 2, 13, 13), rgb("37374b"))
    d.ellipse((4, 4, 7, 7), rgb("8c96b4"))
    frames[-1] = outlined(relief(frames[-1]))
    d = new()  # boulet enflamme, qui tombe
    d.polygon([(2, 9), (4, 1), (7, 4), (9, 0), (11, 4), (13, 2), (13, 9)], rgb("ff821e"))
    d.polygon([(4, 8), (6, 4), (8, 6), (10, 4), (11, 8)], rgb("ffe15a"))
    d.ellipse((3, 5, 12, 14), rgb("37374b"))
    d.point([(5, 8), (6, 7)], rgb("8c96b4"))
    frames[-1] = outlined(relief(frames[-1]))
    for size in (7, 4):  # l'eclair du canon
        d = new()
        points = []
        for i in range(16):
            r = size if i % 2 == 0 else size * 0.55
            angle = math.radians(22.5 * i)
            points.append((7.5 + r * math.cos(angle), 7.5 + r * math.sin(angle)))
        d.polygon(points, rgb("ff9628"))
        d.ellipse((7.5 - size / 2, 7.5 - size / 2, 7.5 + size / 2, 7.5 + size / 2), rgb("fff5b4"))
    d = new()  # une boule d'encre
    d.ellipse((2, 3, 13, 13), rgb("3c2864"))
    d.ellipse((1, 7, 5, 11), rgb("3c2864"))
    d.ellipse((9, 1, 14, 6), rgb("3c2864"))
    d.ellipse((5, 5, 8, 7), rgb("a082e6"))
    frames[-1] = outlined(relief(frames[-1]))
    def done():
        frames[-1] = outlined(relief(frames[-1]))
    for up in (0, 3):  # une petite abeille, vers la droite
        d = new()
        d.ellipse((4, 1 + up, 9, 6 + up // 2), (215, 240, 255, 235))
        d.ellipse((2, 5, 13, 12), rgb("ffc828"))
        for x in (4, 7):
            d.line((x, 5, x, 12), INK)
        d.point([(0, 9), (1, 8), (1, 9)], INK)
        d.rectangle((10, 7, 11, 8), INK)
        done()
    d = new()  # la boule du scarabee
    d.ellipse((1, 1, 14, 14), rgb("a0703c"))
    d.arc((3, 3, 12, 12), 20, 160, rgb("6e4623"), 2)
    d.arc((3, 3, 12, 12), 200, 330, rgb("d2a064"), 2)
    d.point([(6, 7), (9, 9), (8, 5)], rgb("f6d492"))
    done()
    for color, stripe in (("5ac8ff", "ffffff"), ("ffb432", "fff0b4"), ("8ce66e", "ffffff")):  # des bonbons
        d = new()
        d.polygon([(0, 4), (4, 7), (0, 11)], rgb(color))
        d.polygon([(15, 4), (11, 7), (15, 11)], rgb(color))
        d.ellipse((3, 3, 12, 12), rgb(color))
        d.line((6, 11, 9, 4), rgb(stripe), 2)
        done()
    for top in (4, 8):  # une petite gelee, etiree puis tassee
        d = new()
        wide = 5 if top == 4 else 7
        d.pieslice((8 - wide, top, 7 + wide, 28 - top), 180, 360, rgb("ff78b4"))
        d.rectangle((8 - wide, 13, 7 + wide, 14), rgb("d23c82"))
        d.rectangle((5, top + 4, 6, top + 5), INK)
        d.rectangle((9, top + 4, 10, top + 5), INK)
        done()
    d = new()  # le crochet, vers la gauche
    d.arc((1, 2, 12, 13), 60, 330, rgb("c8d2e6"), 3)
    d.rectangle((11, 6, 15, 10), rgb("ffcd28"))
    done()
    d = new()  # un maillon
    d.ellipse((2, 5, 13, 11), rgb("96a0be"))
    d.ellipse((5, 7, 10, 9), INK)
    done()
    for spark in (1, 2):  # le baril, meche allumee
        d = new()
        barrel(d, 2, 3)
        done()
        d = ImageDraw.Draw(frames[-1])
        d.ellipse((8 - spark, 2 - spark, 8 + spark, 2 + spark), rgb("ff8c28"))
        d.point((8, 2), rgb("fff5b4"))
    for size, colors in ((8, ("ff6414", "ffb432", "fff5b4")), (8, ("6e5a6e", "ff8c28", "ffd25a"))):  # l'explosion
        d = new()
        for part, color in zip((1, 0.72, 0.4), colors):
            points = []
            for i in range(18):
                r = size * part * (1 if i % 2 == 0 else 0.72)
                angle = math.radians(20 * i + 9)
                points.append((7.5 + r * math.cos(angle), 7.5 + r * math.sin(angle)))
            d.polygon(points, rgb(color))
    for i in range(2):  # le sable qui se souleve
        d = new()
        d.pieslice((0, 7 - i, 15, 24 - i), 180, 360, rgb("f6d492"))
        d.point([(4 + i, 11), (9 - i, 9), (11, 13), (6, 14)], rgb("c8965a"))
        d.rectangle((3 + 8 * i, 3, 4 + 8 * i, 4), rgb("f6d492"))
        d.rectangle((11 - 6 * i, 2 + i, 12 - 6 * i, 3 + i), rgb("dcb06a"))
        done()
    return frames

def sheet(path, rows):
    """Marge transparente d'un pixel autour de chaque image."""
    size = rows[0][0].width + 2
    img = Image.new("RGBA", (size * len(rows[0]), size * len(rows)))
    for y, row in enumerate(rows):
        for x, frame in enumerate(row):
            img.paste(frame, (size * x + 1, size * y + 1))
    img.save(path)

if __name__ == "__main__":
    sheet("assets/bosses.png", [[draw(p) for p in POSES] for draw in (scarab, queen, jelly, kuro, captain)])
    sheet("assets/boss_shots.png", [shots()])
    print(FIRST, len(POSES))
