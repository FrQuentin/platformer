"""Dessine le renard (pip install pillow) : assets/hero.png, une image de
36x24 par pose, et assets/effects.png, ce qui l'entoure (flammes, bulles...).

Une pose dit ou sont sa tete, ses pattes, sa queue et le bout de son echarpe ;
`Canvas` assemble des boules, des membres et des plaques, du fond vers l'avant.
Chaque pixel garde le nom de sa partie : generate_outfits.py s'en sert pour
habiller toutes les poses. L'ordre est celui de `pose` et `effect` dans
src/hero.rs. Apres un changement, relancer aussi generate_wardrobe.py,
generate_ui.py, generate_achievements.py, generate_story.py et
generate_cover.py."""
import math
from types import SimpleNamespace

from PIL import Image

ORANGE, DARK = (240, 130, 40, 255), (180, 80, 30, 255)
CREAM, INK, TEAL = (255, 248, 232, 255), (35, 25, 40, 255), (30, 165, 170, 255)
COLORS = {
    ".": (0, 0, 0, 0), "k": INK, "o": ORANGE, "d": DARK, "w": CREAM,
    "e": INK, "g": (255, 255, 255, 255),  # oeil et son reflet
    "p": (255, 150, 120, 255),  # joue
    "m": (225, 85, 95, 255),    # dans la bouche
    "t": TEAL,                  # echarpe
    "b": ORANGE, "B": ORANGE,   # corps, et le bas du corps
    "a": ORANGE,                # bras
    "v": CREAM,                 # ventre
    "D": (92, 48, 48, 255), "L": (92, 48, 48, 255),  # pieds, et bas des pattes
    "h": (92, 48, 48, 255),     # mains
    "T": ORANGE, "W": CREAM,    # queue, et son bout
}
WIDTH, HEIGHT = 36, 24
# Ce qui ne prend ni ombre ni lumiere.
PLAIN = "kegpm"

def mix(color, other, part):
    return tuple(round(a + (b - a) * part) for a, b in zip(color[:3], other)) + (255,)

def lit(color, level):
    """La couleur, plus chaude au soleil et plus violette a l'ombre. -2 est le
    trait entre deux parties."""
    if level == 0:
        return color
    other, part = {2: ((255, 252, 235), 0.65), 1: ((255, 245, 190), 0.32), -1: ((80, 35, 95), 0.27),
                   -2: ((52, 22, 62), 0.62)}[level]
    return mix(color, other, part)

class Canvas:
    """Des pixels (partie, lumiere). `left`, `top` : la place en plus autour du
    heros, pour les chapeaux et les capes."""
    def __init__(self, width=WIDTH, height=HEIGHT, left=0, top=0):
        self.width, self.height, self.left, self.top = width, height, left, top
        self.pixels = {}

    def paint(self, pixels, edge=True, dim=0):
        if edge:
            for x, y in pixels:
                for near in ((x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)):
                    if near in self.pixels and near not in pixels:
                        self.pixels[near] = self.pixels[near][0], -2
        for (x, y), (part, level) in pixels.items():
            if 1 <= x < self.width - 1 and 1 <= y < self.height - 1:
                self.pixels[x, y] = part, max(-2, level - dim)

    def cells(self):
        for j in range(self.height):
            for i in range(self.width):
                yield i, j, i + 0.5 - self.left, j + 0.5 - self.top

    def ball(self, x, y, rx, ry, part, edge=True, dim=0, below=99):
        """`below` : coupee net a cette hauteur."""
        pixels = {}
        for i, j, px, py in self.cells():
            dx, dy = (px - x) / rx, (py - y) / ry
            if dx * dx + dy * dy <= 1 and py < below:
                light = 0.35 * dx - 0.92 * dy
                pixels[i, j] = part, 1 if light > 0.55 else 0 if light > -0.42 else -1
        self.paint(pixels, edge, dim)

    def limb(self, points, radii, part, edge=True, dim=0, tip=None, below=99):
        """Un membre qui passe par ces points. `tip` : (depart, partie) du bout ;
        `below` : comme pour `ball`."""
        if not isinstance(radii, (list, tuple)):
            radii = [radii] * len(points)
        pixels = {}
        last = len(points) - 1
        for i, j, px, py in self.cells():
            best = None
            for n in range(last if py < below else 0):
                (ax, ay), (bx, by) = points[n], points[n + 1]
                length = (bx - ax) ** 2 + (by - ay) ** 2 or 1
                along = max(0, min(1, ((px - ax) * (bx - ax) + (py - ay) * (by - ay)) / length))
                dx, dy = px - ax - along * (bx - ax), py - ay - along * (by - ay)
                radius = radii[n] + (radii[n + 1] - radii[n]) * along
                far = math.hypot(dx, dy) / radius
                if far <= 1 and (best is None or far < best[0]):
                    best = far, (0.35 * dx - 0.92 * dy) / radius, (n + along) / last
            if best:
                level = 1 if best[1] > 0.45 else 0 if best[1] > -0.45 else -1
                pixels[i, j] = tip[1] if tip and best[2] > tip[0] else part, level
        self.paint(pixels, edge, dim)

    def plate(self, points, part, edge=True, dim=0):
        inside = set()
        for i, j, x, y in self.cells():
            hit = False
            for (ax, ay), (bx, by) in zip(points, points[1:] + points[:1]):
                if (ay > y) != (by > y) and x < (bx - ax) * (y - ay) / (by - ay) + ax:
                    hit = not hit
            if hit:
                inside.add((i, j))
        level = lambda x, y: 1 if (x, y - 1) not in inside else -1 if (x, y + 1) not in inside else 0
        self.paint({place: (part, level(*place)) for place in inside}, edge, dim)

    def line(self, points, part, level=0, over=False):
        """`over` : seulement sur ce qui est deja dessine."""
        for (ax, ay), (bx, by) in zip(points, points[1:]):
            count = max(1, math.ceil(max(abs(bx - ax), abs(by - ay))))
            for i in range(count + 1):
                self.dot(ax + (bx - ax) * i / count, ay + (by - ay) * i / count, part, level, over)

    def dot(self, x, y, part, level=0, over=False):
        place = math.floor(x) + self.left, math.floor(y) + self.top
        if not over or place in self.pixels:
            self.paint({place: (part, level)}, False)

    def stamp(self, x, y, rows, flip=False, **parts):
        """Des lettres posees au pixel. `parts` : la partie de chaque lettre."""
        for j, row in enumerate(rows):
            for i, c in enumerate(row[::-1] if flip else row):
                if c != ".":
                    self.dot(x + i, y + j, parts.get(c, c))

    def outline(self):
        """Les pixels vides qui touchent le dessin."""
        near = {(x + a, y + b) for x, y in self.pixels for a, b in ((1, 0), (-1, 0), (0, 1), (0, -1))}
        return near - set(self.pixels)

    def image(self, color, line=INK):
        """`color(partie, lumiere, x, y)` donne la couleur, ou rien."""
        img = Image.new("RGBA", (self.width, self.height))
        for x, y in self.outline() if line else ():
            img.putpixel((x, y), line)
        for (x, y), (part, level) in self.pixels.items():
            shown = color(part, level, x, y)
            if shown:
                img.putpixel((x, y), shown)
        return img

def chain(x, y, angle, curl, count, length):
    """Des points qui se suivent et tournent, pour une queue ou un ruban."""
    points = [(x, y)]
    for _ in range(count):
        x, y = x + math.cos(math.radians(angle)) * length, y - math.sin(math.radians(angle)) * length
        points.append((x, y))
        angle += curl
    return points

# --- Les poses ---
def pose(**more):
    """`head` : le decalage de la tete, `body` : celui du corps, `fat` : sa
    largeur et sa hauteur ; `snout` : de combien son museau se leve ; `near`, `far` :
    ses mains, depuis l'epaule ; `foot`,
    `other` : ses pieds, (avance, hauteur) ; `tail` : (angle, courbure) ; `flap` :
    pareil pour le bout de l'echarpe ; `kind` : debout, assis, couche, a plat (fonce,
    nage), en boule."""
    base = dict(head=(0, 0), ears="up", eyes="open", snout=0, turned=False, body=(0, 0), fat=(1, 1), near=(-0.4, 3),
                far=(1.2, 3.4), foot=(0, 0), other=(0, 0), tail=(195, -38), flap=(205, 25), kind="debout")
    return SimpleNamespace(**{**base, **more})

def wave(i, count, size, shift=0.0):
    return size * math.sin(2 * math.pi * (i / count + shift))

def idle(i):
    low = i in (2, 3, 4)
    return dict(head=(0, int(low)), body=(0, 0.4 * low), fat=(1 + 0.03 * low, 1), near=(-0.4, 3 - 0.4 * low),
                tail=(192 + wave(i, 6, 9), -38 + wave(i, 6, 7, 0.2)), flap=(205 + wave(i, 6, 14), 22))

def run(i):
    turn = 2 * math.pi * i / 8
    step = lambda a: (0.6 + 4.6 * math.cos(a), 2.9 * max(0, math.sin(a)))
    bob = (0, 1, 1, 0)[i % 4]
    return pose(head=(2, bob), ears="back" if i % 4 == 0 else "half", body=(0.6, bob * 0.6), fat=(1.08, 0.95),
                foot=step(turn), other=step(turn + math.pi), near=(-3.2 * math.cos(turn), 2.3 - 0.6 * abs(math.cos(turn))),
                far=(3.4 * math.cos(turn), 1.8), tail=(182 + wave(i, 8, 12), wave(i, 8, 14, 0.2)),
                flap=(172 + wave(i, 4, 14), wave(i, 4, 40, 0.3)))

def swim(i):
    turn = math.pi * i / 2
    return pose(head=(1, 0), near=(3.6 * math.cos(turn), 1.2 + 2 * math.sin(turn)), far=(3.6 * math.cos(turn + 2.4), 1 + 2 * math.sin(turn + 2.4)),
                foot=(-1.5 + 2.6 * math.sin(turn), 0.6), other=(1.2 - 2.6 * math.sin(turn), 0.6),
                tail=(184 + wave(i, 4, 14), wave(i, 4, 16, 0.25)), flap=(165 + wave(i, 4, 16), wave(i, 4, 30, 0.3)))

# Il avance dans l'eau, couche sur le ventre : une patte tire vers l'arriere
# pendant que l'autre revient devant, et ses pieds battent deux fois plus vite.
def paddle(i):
    turn = 2 * math.pi * i / 8
    hand = lambda a: (3 + 5 * math.cos(a), 2 + 2.6 * math.sin(a))
    kick = 1.7 * math.sin(2 * turn)
    return pose(kind="nage", head=(2, 0.6 + 0.5 * math.sin(2 * turn)), ears="back" if i % 4 == 1 else "half", near=hand(turn), far=hand(turn + math.pi),
                foot=(-6, 2.2 + kick), other=(-4.2, 2.2 - kick), tail=(166 + wave(i, 8, 13), wave(i, 8, 17, 0.25)),
                flap=(170 + wave(i, 8, 14), wave(i, 8, 32, 0.3)))

# Une brassee vers le haut : les pattes en l'air et les pieds ramasses, il
# pousse l'eau vers le bas, puis file, les bras le long du corps.
def surge(i):
    near = [(-3.2, -5.4), (-5.4, -2.6), (-5, 1.2), (-2.6, 3.6), (-1.4, 3.8), (-1.2, 3.8)][i]
    far = [(5.6, -5.4), (6.6, -2.4), (5.8, 1.4), (3, 3.6), (2, 3.8), (1.8, 3.8)][i]
    lift, wide = [(3.6, 1.8), (2.6, 2.4), (0.4, 1.6), (0, 0.4), (0, -0.4), (0.4, -0.6)][i]
    rise = (0.8, 0.4, -0.2, -0.6, -0.6, -0.4)[i]
    return pose(head=(0.6, rise), ears=("half", "half", "back", "back", "back", "half")[i], body=(0, rise * 0.6),
                fat=((1.08, 0.94), (1.04, 0.97), (0.96, 1.04), (0.92, 1.08), (0.92, 1.08), (0.95, 1.05))[i], near=near, far=far,
                foot=(-0.8 - wide, lift), other=(-0.4 + wide, lift * 0.8), tail=((190, 196, 206, 212, 212, 204)[i], (-20, -16, -10, -8, -4, -10)[i]),
                flap=((190, 200, 218, 230, 232, 224)[i], (24, 14, 6, -8, 8, 16)[i]))

# Il se laisse couler : tout ce qui est leger flotte au-dessus de lui.
def sink(i):
    return pose(head=(0.4, 0.4 + 0.4 * (i % 2)), ears=("up", "half", "up", "twitch")[i], near=(-4.6 + wave(i, 4, 0.6), -3.4 + wave(i, 4, 1.3)),
                far=(6.4 - wave(i, 4, 0.6), -2.6 + wave(i, 4, 1.3, 0.25)), foot=(-1.8 + wave(i, 4, 1.4), 1 + wave(i, 4, 0.9)),
                other=(1.8 + wave(i, 4, 1.4), 1 - wave(i, 4, 0.9)), tail=(156 + wave(i, 4, 8), -10 + wave(i, 4, 9, 0.25)),
                flap=(122 + wave(i, 4, 16), wave(i, 4, 30, 0.3)))

def burn(i):
    side = 1 if i % 2 else -1
    return pose(head=(0, i % 2), ears="back", eyes="scared", near=(-3.4, -2 * side), far=(4, 1.6 * side),
                foot=(3.4 * side, 0), other=(-3.4 * side, 1), tail=(140 + 12 * side, -14 * side), flap=(125 + 15 * side, 20 * side))

def win(i):
    up = i % 2
    return pose(head=(0, 1 - up), eyes="happy", near=(-3.4, -3.2) if up else (-2.4, 1), far=(4.2, -3.2) if up else (3.6, 0.6),
                foot=(0, 0) if up else (-1, 0), other=(0, 0) if up else (1, 0), body=(0, 0.4 - 0.4 * up),
                tail=(168 + 14 * (-1) ** (i // 2 + up), -26), flap=(185 + 20 * up, 20))

def sit(i=0, eyes="open", ears="up", **more):
    return pose(**{**dict(kind="assis", head=(0.5, 2), eyes=eyes, ears=ears, tail=(184 + wave(i, 4, 6), -12 - 10 * (i % 2)),
                          flap=(215, 18)), **more})

def sleep(i):
    return pose(kind="couche", head=(3, 7 + (i in (1, 2))), eyes="shut", ears="twitch" if i == 3 else "half", flap=(190, 14),
                body=(0, 0), fat=(1, 1 if i in (1, 2) else 1.06))

def scratch(i):
    return sit(i, "happy", "twitch" if i % 2 else "up", kind="gratte", head=(0.5, 3), foot=(5.6, 5.6 if i % 2 else 3.8))

# Ses oreilles claquent d'un cote puis de l'autre, pour les secher.
def shake(i):
    way = (-1, 0, 1, 0)[i]
    return pose(head=(way, 1), ears=("back", "wide", "front", "wide")[i], eyes="shut", body=(0, 0.4), fat=(1.04, 0.97),
                near=(-0.4 - way, 2.8), far=(1.2 - way, 3.2), tail=(186 + 16 * way, -30 - 10 * way), flap=(195 - 22 * way, 22))

def shake_run(i):
    p = run(i)
    p.ears, p.eyes = ("back", "front")[i % 2], "shut"
    return p

# Au bord du vide, il fait des moulinets pour ne pas tomber.
def teeter(i):
    turn = math.pi * i / 2
    way = (1, 0, -1, 0)[i]
    return pose(head=(way, 0), ears="back" if i % 2 else "half", eyes="scared", body=(0.4 * way, 0),
                near=(-3.8 + 0.8 * math.cos(turn), -0.6 - 3 * math.sin(turn)), far=(4.4 + 0.8 * math.cos(turn), -0.6 + 3 * math.sin(turn)),
                foot=(-0.6, 0), other=(2.4, 1.6 + 1.2 * way), tail=(165 + 22 * way, -20), flap=(165 - 20 * way, 20))

# La corde de sa poulie va casser : il trepigne, une patte sur la tete et l'autre
# qui s'agite, puis l'inverse.
def panic(i):
    up = i % 2
    way = (-1, 0, 1, 0)[i]
    return pose(head=(1.4 * way, up), ears=("half", "back", "twitch", "back")[i], eyes="scared",
                near=(-5.2, -4.6) if up else (4.4 + way, -7.6), far=(8.4, -3.2) if up else (8, -0.4),
                foot=(-1.6, 2.4 * up), other=(1.8, 2.4 * (1 - up)), tail=(150 + 20 * way, -24), flap=(160 - 30 * up, 20))

# Il grimpe a une corde ou a une tige, une patte apres l'autre : l'une attrape
# plus haut, ses pieds se ramassent, puis il se hisse. La corde est a x = 24,5.
def climb(i):
    high = i < 2  # la patte du fond est la plus haute
    pull = i % 2  # il se hisse
    rise = -0.8 * pull
    return pose(head=(-2, -0.4 + rise), ears=("up", "half", "up", "twitch")[i], body=(-0.6, rise), fat=(0.94, 1.06),
                near=(10.4, 3.4 - pull if high else -1.4 + pull), far=(6.4, -9 + 2.4 * pull if high else 2.6 - pull),
                foot=(7.6, 1 + 3.4 * high - pull), other=(4.4, 4.8 - 3.6 * high - pull),
                tail=(218 + (14, 4, -14, -4)[i], -22), flap=(212 + (12, 0, -12, 0)[i], 16))

# Il se penche et caresse son compagnon, devant lui : sa main va et vient.
def stroke(i):
    way = (0, 1, 2, 1)[i]
    return pose(head=(-2.8, 0.2), ears=("half", "up", "twitch", "up")[i], eyes="happy", body=(0.8, 0.8), fat=(1.04, 0.97),
                near=(8.4 + 1.1 * way, 0.4 - 0.9 * way), far=(2.6, 3), foot=(-1.4, 0), other=(1.4, 0),
                tail=(176 + (0, 14, 0, -14)[i], -30), flap=(200 + 8 * way, 22))

# Le vent lui jette du sable : il rentre la tete, l'echarpe a l'horizontale.
def brace(i):
    way = (0, 1, 0, -1)[i]
    return pose(head=(0.6, 0.8 + 0.3 * (i % 2)), ears=("back", "swept")[i % 2], eyes="squint", body=(0.4, 0.4), fat=(1.02, 0.98),
                near=(-0.8, 3), far=(0.8, 3.2), foot=(-0.8, 0), other=(0.8, 0),
                tail=(176 + 6 * way, -16), flap=(180 + 9 * way, (12, -14, -8, 14)[i]))

def squint_run(i):
    p = run(i)
    p.ears, p.eyes = "swept", "squint"
    return p

# Il leve le museau vers un flocon, tire la langue, puis le savoure.
def taste(i):
    if i == 0:
        return pose(head=(-0.6, -0.4), ears="half", eyes="up", snout=2, tail=(188, -34), flap=(208, 22))
    if i < 3:
        return pose(head=(-0.6, -0.4), ears=("up", "twitch")[i - 1], eyes="tongue", snout=2, tail=((178, 196)[i - 1], -34), flap=((204, 212)[i - 1], 22))
    return pose(head=(0, i - 3), ears=("up", "half")[i - 3], eyes="happy", tail=((170, 200)[i - 3], -36), flap=(206, 22))

# Apres une longue course : plie en deux, les mains sur les genoux, la langue
# pendante. Puis il se redresse, et souffle un bon coup.
def pant(i):
    if i == 4:
        return pose(head=(-0.6, -0.4), ears="half", eyes="happy", snout=1, near=(-0.8, 3.2), far=(1, 3.4), tail=(200, -34), flap=(212, 20))
    full = (0, 1, 1, 0)[i]  # ses poumons sont pleins
    return pose(head=(5, 2.6 - 1.2 * full), ears=("half", "half", "back", "back")[i], eyes=("pant", "puff")[full], body=(-1.6, 0.2 - 0.5 * full),
                fat=(1 + 0.08 * full, 0.94 + 0.1 * full), near=(6.6, 4.4 + 0.3 * full), far=(5.6, 3.8 + 0.3 * full), foot=(1.6, 0), other=(4.2, 0),
                tail=(206 + 5 * full, -24), flap=(190, 14))

# Arrete tout contre un mur : une patte posee dessus, a x = 25, et le poids sur
# l'autre jambe.
def prop(i):
    low = i == 1
    return pose(head=(-2.4, -0.6 + 0.6 * low), ears=("up", "up", "half", "twitch")[i], eyes="shut" if i == 2 else "open", body=(-1, 0.4 * low),
                fat=(1 + 0.03 * low, 1), near=(10.2, 2.4 - 0.4 * low), far=(0.6, 3.4), foot=(0.2, 0), other=(-1.2, 0),
                tail=(192 + (0, 6, 0, -6)[i], -36), flap=(208 + (0, 8, 0, -8)[i], 22))

# Assis, il fredonne en dodelinant de la tete.
def hum(i):
    way = (-1, 0, 1, 0)[i]
    return sit(i, "happy" if i % 2 else "hum", ("half", "up", "up", "twitch")[i], head=(0.5 + 1.2 * way, 2 + i % 2))

# Le nom et les images de chaque animation.
ANIMATIONS = [
    ("repos", [pose(**idle(i)) for i in range(6)]),
    ("clignement", [pose(eyes="shut")]),
    ("regard", [pose(turned=True, tail=(170, -30)), pose(turned=True, ears="twitch", tail=(160, -34), flap=(215, 25))]),
    ("course", [run(i) for i in range(8)]),
    ("saut", [
        pose(head=(1, 0), ears="back", near=(-2.6, -2.8), far=(4.4, -2.6), foot=(-3, 0), other=(-0.5, 0.4), fat=(0.95, 1.05),
             tail=(222, -8), flap=(215, 12)),
        pose(head=(1, 0), ears="half", near=(2.6, 1), far=(4.4, -1.6), foot=(-3.6, 0.6), other=(3.8, 3.2), tail=(214, -12), flap=(210, 15))]),
    ("sommet", [
        pose(head=(1, 0), near=(3.2, 1.2), far=(4.4, 0), foot=(-2, 2), other=(2.4, 2.4), tail=(188, -8), flap=(180, -14)),
        pose(head=(1, 0), near=(3.2, 0.8), far=(4.4, -0.4), foot=(-2.2, 2), other=(2.6, 2.2), tail=(176, -14), flap=(165, 20))]),
    ("chute", [
        pose(ears="back", near=(-4, -1.2), far=(4.6, -1), foot=(-2.4, 1), other=(2.8, 1.4), tail=(135, -10), flap=(110, 18)),
        pose(ears="twitch", near=(-3.8, -2.6), far=(4.4, -2.6), foot=(-1.8, 1.2), other=(2.4, 1), tail=(128, -20), flap=(100, -14))]),
    ("atterrissage", [
        pose(head=(1, 4), ears="half", eyes="shut", body=(0, 2), fat=(1.25, 0.72), near=(-3.4, 2.4), far=(4.6, 2.6), foot=(-2.4, 0),
             other=(2.6, 0), tail=(150, -20), flap=(130, 20)),
        pose(head=(0, 1), body=(0, 0.6), fat=(1.08, 0.92), foot=(-1.2, 0), other=(1.4, 0), tail=(165, -34), flap=(180, 24))]),
    ("derapage", [
        pose(head=(-1.6, 0), near=(3, 1.6), far=(3.4, 1), foot=(3.4, 0), other=(4.6, 0.4), body=(-0.8, 0), tail=(160, -30), flap=(200, 20)),
        pose(head=(-1.6, 0), ears="twitch", near=(-3, -1), far=(3.6, -0.6), foot=(3, 0), other=(4.8, 0), body=(-0.8, 0),
             tail=(150, -34), flap=(190, -10))]),
    ("nage", [swim(i) for i in range(4)]),
    ("brule", [burn(i) for i in range(4)]),
    ("touche", [
        pose(ears="back", eyes="hit", near=(-4, -2.4), far=(4.2, -2.6), foot=(-3.2, 1.4), other=(3.4, 1.6), tail=(140, -16), flap=(120, 20)),
        pose(ears="back", eyes="hit", near=(-3.6, 0.4), far=(4.6, 0), foot=(-2.4, 0.6), other=(3, 2.4), tail=(155, -24), flap=(130, -18))]),
    ("victoire", [win(i) for i in range(4)]),
    ("assis", [sit(0), sit(1), sit(2), sit(3, ears="twitch")]),
    ("baille", [sit(0, "shut"), sit(1, "yawn", "back")]),
    ("sieste", [sleep(i) for i in range(4)]),
    # Accroche a un mur, une patte et un pied dessus.
    ("mur", [
        pose(near=(8, -1), far=(6, -3.4), foot=(0.4, 0), other=(5, 4), head=(-0.6, 0), tail=(165, -34), flap=(120, 18)),
        pose(near=(8, -0.4), far=(6, -3), foot=(-0.6, 0.6), other=(5, 3.6), head=(-0.6, 0), tail=(152, -34), flap=(108, -14))]),
    ("dash", [
        pose(kind="fonce", head=(2, 3), ears="swept", eyes="fierce", near=(5.4, 1.4), far=(7, 0.4), foot=(-6, 1.4), other=(-3.6, 0.4),
             tail=(180, 6), flap=(176, 18)),
        pose(kind="fonce", head=(2, 3), ears="swept", eyes="fierce", near=(5.8, 0.8), far=(6.6, 1), foot=(-6.6, 2), other=(-4.4, 0.8),
             tail=(172, -8), flap=(168, -16))]),
    # L'attaque vers le bas : en boule, puis les pieds en avant.
    ("boule", [pose(kind="boule", head=(0, 5), ears="half", eyes="shut", body=(0.6, 0.4), fat=(1.25, 1), near=(3.6, 3), far=(4.6, 2.4),
                    foot=(1, 0), other=(2.6, 0), tail=(215, 40), flap=(150, 20))]),
    ("pique", [
        pose(ears="back", eyes="fierce", near=(-3.8, -3), far=(4.4, -3), foot=(1, 0), other=(-0.6, 0), fat=(0.92, 1.06), tail=(118, -8), flap=(100, 10)),
        pose(ears="back", eyes="fierce", near=(-3.6, -3.6), far=(4.2, -3.6), foot=(1, 0), other=(-0.6, 0), fat=(0.92, 1.06), tail=(110, 8),
             flap=(92, -12))]),
    # Il se gratte sous le menton, tout content.
    ("gratte", [scratch(i) for i in range(4)]),
    # Il sort de l'eau et s'ebroue, a l'arret ou en courant.
    ("ebroue", [shake(i) for i in range(4)]),
    ("ebroue en courant", [shake_run(i) for i in range(8)]),
    ("equilibre", [teeter(i) for i in range(4)]),
    ("panique", [panic(i) for i in range(4)]),
    ("grimpe", [climb(i) for i in range(4)]),
    ("caresse", [stroke(i) for i in range(4)]),
    # Sous l'eau, en plus de "nage" : a plat, vers le haut, vers le bas.
    ("nage a plat", [paddle(i) for i in range(8)]),
    ("remonte", [surge(i) for i in range(6)]),
    ("coule", [sink(i) for i in range(4)]),
    # Le double saut avec les ailes : il se lance, se met en boule, puis s'ouvre.
    # Le jeu fait tourner ces images.
    ("salto", [
        pose(head=(2, 2.4), ears="back", eyes="fierce", body=(0.4, 0.4), fat=(1.1, 0.94), near=(3.4, 1.4), far=(5.4, 0.8), foot=(-1, 2.2),
             other=(2.2, 3), tail=(160, -18), flap=(165, 18)),
        pose(kind="boule", head=(0.8, 5), ears="swept", eyes="shut", body=(0.4, 0), fat=(1.25, 1), near=(4.4, 3), far=(5.6, 2.2), foot=(2, 2.6),
             other=(4, 3), tail=(132, -30), flap=(140, 24)),
        pose(kind="boule", head=(0.8, 5), ears="back", eyes="happy", body=(0.4, 0), fat=(1.25, 1), near=(4.8, 2.6), far=(6, 1.8), foot=(2.4, 3),
             other=(4.4, 3.4), tail=(116, -22), flap=(118, -16)),
        pose(head=(1, 1), ears="half", eyes="happy", near=(-4, -2.6), far=(5, -2.4), foot=(-1.6, 1.4), other=(2.6, 1.8), tail=(150, -10),
             flap=(140, 16))]),
    # La meteo : le vent de sable, a l'arret ou en courant, et un flocon.
    ("vent de sable", [brace(i) for i in range(4)]),
    ("vent de sable en courant", [squint_run(i) for i in range(8)]),
    ("flocon", [taste(i) for i in range(5)]),
    ("essouffle", [pant(i) for i in range(5)]),
    ("contre un mur", [prop(i) for i in range(4)]),
    ("fredonne", [hum(i) for i in range(4)]),
]
POSES = [image for _, images in ANIMATIONS for image in images]
FIRST = {}
for _name, _images in ANIMATIONS:
    FIRST[_name] = sum(len(images) for name, images in ANIMATIONS[:len(FIRST)])

# Sa place debout : le milieu du crane, du corps, et le sol.
SKULL, CHEST, FLOOR = (17.4, 9.6), (16, 16.4), 22.6

def face(c, x, y, p):
    """La tete, le museau a droite, ou a gauche s'il se retourne."""
    side = -1 if p.turned else 1
    at = lambda *points: [(x + side * a, y + b) for a, b in points]
    def stamp(a, b, rows):
        width = len(rows[0])
        c.stamp(math.floor(x) + (a if side > 0 else 1 - a - width), y - 0.8 + b, rows, p.turned)
    up = ([(-6.2, -1.5), (-5.2, -9), (-0.6, -4)], [(-4.8, -3.6), (-4.6, -6.8), (-2.4, -4.2)])
    far_up = ([(0.6, -3.5), (4, -9), (5.8, -1.5)], [(2.4, -4), (3.7, -6.8), (4.4, -3.2)])
    half = ([(-6.2, -1), (-7.6, -7.4), (-1, -4.4)], [(-5, -3.2), (-6.4, -5.8), (-2.8, -4.2)])
    far_half = ([(0, -4), (2, -8.4), (5.4, -2.4)], [(1.6, -4.4), (2.3, -6.6), (3.8, -3.6)])
    back = ([(-5.4, 0.4), (-10, -4.4), (-2, -4.6)], [(-5.6, -1.4), (-8.2, -3.8), (-3.4, -3.8)])
    far_back = ([(-2, -4), (-3.4, -8), (4, -4)], [(-0.8, -4.6), (-2.2, -6.6), (1.4, -4.6)])
    swept = ([(-3, 0), (-11, -2.8), (-2, -4.8)], [(-4.4, -1.6), (-8.6, -2.8), (-3.4, -3.6)])
    far_swept = ([(-2, -3.4), (-7.6, -6.4), (2, -4.8)], [(-2.4, -4.4), (-5.4, -5.6), (-0.6, -4.8)])
    front = ([(-5.6, -1.6), (0.6, -9), (0.4, -4)], [(-3.6, -3.6), (-0.4, -7), (-0.8, -4.2)])
    far_front = ([(1.4, -4), (9.6, -5.4), (5.6, 0)], [(3, -3.8), (7.8, -4.6), (5, -1.6)])
    wide = ([(-5.8, 0.6), (-10.4, -4), (-2.4, -4.6)], [(-5.8, -1.2), (-8.6, -3.4), (-3.6, -3.8)])
    near, far = {"front": (front, far_front), "wide": (wide, far_front), "up": (up, far_up), "half": (half, far_half), "back": (back, far_back), "swept": (swept, far_swept),
                 "twitch": (half, far_up)}[p.ears]
    for shape, dim in ((far, 1), (near, 0)):
        c.plate(at(*shape[0]), "o", dim=dim)
        c.plate(at(*shape[1]), "d", edge=False)
    c.ball(x, y, 6.3, 4.9, "o")
    # Les joues, en pointes vers l'arriere, puis le museau.
    c.plate(at((-1, 1), (-5.2, 2.6), (-3, 3.2), (-3.4, 5), (3, 5), (5, 1.4)), "w", edge=False)
    c.ball(x + side * 1.8, y + 2.5, 4.4, 2.7, "w", edge=False)
    up_to = lambda a, b: (a, b - p.snout)
    c.limb(at((4, 2.2), up_to(7, 2.4)), [2.3, 1.4], "w", edge=False)
    c.limb(at((3, 0.4), up_to(6.6, 1.3)), [1.6, 0.9], "o", edge=False)
    if p.eyes == "yawn":
        stamp(3, 3, ["kkkkk", "kmmmk", ".kmk."])
    elif p.eyes == "tongue":
        stamp(4, 2, ["..kkkk", "kkmmmm", ".kkk.."])
    elif p.eyes == "hum":
        stamp(5, 3, ["kk.", "kmk", ".k."])
    elif p.eyes == "pant":
        stamp(3, 3, ["kkkkk", "kmmk.", ".mm..", ".mm.."])
    elif p.eyes == "puff":
        stamp(4, 3, ["kkkk", ".mmk", ".mm."])
    elif p.eyes == "happy":
        stamp(4, 4, ["kkk", ".mm"])
    elif p.eyes == "scared":
        stamp(4, 4, [".kk.", "kmmk"])
    elif p.eyes == "hit":
        stamp(4, 4, ["kk.k", "..k."])
    elif p.eyes == "fierce":
        stamp(4, 4, ["kkkk", "ggg."])
    else:
        c.line(at((5, 4), (7, 3.6)), "w", -2)
    stamp(7, 1 - p.snout, ["kk"])
    stamp(*{"open": (1, -1, ["eeg", "eee", "eee", ".e."]), "shut": (0, 1, ["e..e", ".ee."]), "happy": (0, 0, [".ee.", "e..e"]),
            "yawn": (0, 0, ["e..e", ".ee."]), "scared": (0, -2, ["gggg", "ggeg", "ggeg", ".gg."]),
            "hit": (0, -1, ["e.e", ".e.", "e.e"]), "fierce": (0, -1, ["ee..", ".eeg", ".eee"]),
            "hum": (0, 0, [".ee.", "e..e"]), "pant": (0, 0, [".ee.", "e..e"]), "puff": (0, 0, ["e..e", ".ee."]),
            "squint": (0, 0, ["eeee", ".eg."]), "up": (1, -2, [".eg", "eee", "eee"]), "tongue": (1, -2, [".eg", "eee", "eee"])}[p.eyes])
    if p.eyes not in ("scared", "hit"):
        stamp(-1, 3, ["pp"])

def leg(c, x, y, foot, lift, dim=0):
    ankle = foot, FLOOR - 0.9 - lift
    knee = (x + foot) / 2 + 0.5, (y + ankle[1]) / 2
    c.limb([(x, y), knee], [1.7, 1.4], "B", dim=dim)
    c.limb([knee, ankle], [1.3, 1.1], "L", dim=dim, edge=False)
    c.limb([ankle, (foot + 1.5, ankle[1] + 0.2)], [1.25, 1.1], "D", dim=dim, edge=False)

def arm(c, x, y, hand, dim=0):
    end = x + hand[0], y + hand[1]
    c.limb([(x, y), end], [1.7, 1.4], "a", dim=dim)
    c.ball(*end, 1.15, 1.1, "h", dim=dim, edge=False)

def layout(index):
    """Les pixels d'une pose, et le milieu de son crane."""
    p = POSES[index]
    c = Canvas()
    x, y = CHEST[0] + p.body[0], CHEST[1] + p.body[1]
    skull = SKULL[0] + p.head[0], SKULL[1] + p.head[1]
    wide, high = 4.5 * p.fat[0], 3.7 * p.fat[1]
    neck = (x + skull[0]) / 2 - 0.4, skull[1] + 5.5
    ruff = [(neck[0] - 3.8, neck[1] - 0.7), (neck[0], neck[1] + 0.3), (neck[0] + 3.6, neck[1] - 0.7)]
    flap = lambda x0, y0: c.limb(chain(x0, y0, p.flap[0], p.flap[1], 3, 2.2), [0.8, 0.9, 1.1, 1], "t")
    tail = lambda x0, y0: c.limb(chain(x0, y0, p.tail[0], p.tail[1], 4, 2.9), [1.5, 2.5, 3.1, 2.7, 1.2], "T", tip=(0.66, "W"))
    if p.kind == "couche":
        c.ball(13.6, 18.6, 7.4, 3.9 * p.fat[1], "b")
        c.ball(9.8, 19.2, 4, 3.4, "B", edge=False)
        c.limb([(18, 20.8), (22.5, 20.8)], 1.2, "h", dim=1)
        # La queue revient devant lui, comme une couverture.
        c.limb([(6, 18.5), (5.6, 20.4), (10, 20.6), (14, 20.8), (17, 20.8)], [1.6, 2, 2.3, 2.1, 1.1], "T", tip=(0.7, "W"))
        flap(13.6, 16.5)
        c.limb([(13.8, 15.8), (16, 18.8), (18, 20.6)], 1.3, "t")
        face(c, *skull, p)
        return c.pixels, skull + (False,), c.outline()
    if p.kind == "nage":  # plus haut que pour foncer : ses pattes brassent dessous
        c.limb(chain(11.6, 15.6, p.tail[0], p.tail[1], 4, 2.4), [1.5, 2.4, 2.9, 2.5, 1.2], "T", tip=(0.62, "W"))
        flap(13.4, 13.2)
        arm(c, 19, 16.2, p.far, 1)
        leg(c, 13, 16.8, 13 + p.other[0], p.other[1], 1)
        c.limb([(12.6, 15.8), (19.4, 15.4)], [2.9, 3.5], "b")
        c.limb([(14, 17.4), (19.6, 17.2)], [1, 1.6], "v", edge=False)
        leg(c, 12.4, 17, 13 + p.foot[0], p.foot[1])
        c.limb([(14.6, 12.4), (16.6, 14.8), (19, 16.4)], 1.3, "t")
        arm(c, 17.6, 15.8, p.near)
        face(c, *skull, p)
        return c.pixels, skull + (False,), c.outline()
    if p.kind == "fonce":
        tail(10, 18.4)
        flap(12, 15.6)
        arm(c, 18, 18.4, p.far, 1)
        leg(c, 12, 18.6, 12 + p.other[0], p.other[1], 1)
        c.limb([(11.4, 18), (18.4, 17.6)], [3, 3.6], "b")
        c.limb([(13, 19.6), (18.6, 19.4)], [1, 1.6], "v", edge=False)
        leg(c, 11.4, 19, 12 + p.foot[0], p.foot[1])
        c.limb([(13.6, 14.6), (15.6, 17), (18, 18.6)], 1.3, "t")
        arm(c, 16.6, 18, p.near)
        face(c, *skull, p)
        return c.pixels, skull + (False,), c.outline()
    seated = p.kind in ("assis", "gratte")
    if seated:
        y += 1.4
    tail(x - 3 - 1.4 * seated, 20.4 if seated else 18.4 + p.body[1])
    flap(neck[0] - 3.4, neck[1] - 0.5)
    if seated:
        c.limb([(x + 3.6, 17), (x + 4.4, 20.9)], [1.6, 1.2], "a", dim=1)
        c.limb([(x + 4.8, 21.4), (x + 6, 21.5)], 1, "h", dim=1)
    else:
        arm(c, x + 2.4, y - 1.8, p.far, 1)
        leg(c, x + 2.4, y + 1.8, x + 2.4 + p.other[0], p.other[1], 1)
    c.ball(x, y + 0.4 * seated, wide, high, "b")
    for place, (part, level) in list(c.pixels.items()):  # le bas du corps
        if part == "b" and place[1] >= y + 2:
            c.pixels[place] = "B", level
    c.ball(x + 1.8, y + 0.4, 2.5 * p.fat[0], 2.9 * p.fat[1], "v", edge=False)
    if seated:
        c.ball(x - 1.4, 19.2, 3.9, 3, "B")
        if p.kind == "gratte":  # la patte arriere monte jusqu'au menton
            c.limb([(x, 20), (x + p.foot[0], FLOOR - 1 - p.foot[1])], [1.8, 1.2], "L")
            c.ball(x + p.foot[0], FLOOR - 1 - p.foot[1], 1.4, 1.4, "D", edge=False)
        else:
            c.limb([(x - 2.6, 21.4), (x - 0.8, 21.5)], [1.2, 1], "D")
            c.limb([(x + 2, 17), (x + 2.6, 20.9)], [1.7, 1.2], "a")
            c.limb([(x + 2, 21.4), (x + 3, 21.5)], 1, "h")
    else:
        leg(c, x - 2, y + 1.8, x - 2.4 + p.foot[0], p.foot[1])
    c.limb(ruff, [1.2, 1.6, 1.3], "t")
    # Une main levee passe devant la tete.
    if not seated and p.near[1] > -1.5:
        arm(c, x - 1.6, y - 1.6, p.near)
    face(c, *skull, p)
    if not seated and p.near[1] <= -1.5:
        arm(c, x - 2.6, y - 1.6, p.near)
    return c.pixels, skull + (p.turned,), c.outline()

def draw(index):
    c = Canvas()
    c.pixels = layout(index)[0]
    return c.image(lambda part, level, x, y: COLORS[part] if part in PLAIN else lit(COLORS[part], level))

# --- Effets : cases de 16x24, calees comme les vetements (tete a y = 8) ---
W, H = 16, 24
YELLOW, FIRE, RED = (255, 230, 90, 255), (255, 150, 40, 255), (225, 60, 40, 255)

def flames(step):
    """Des langues de feu : hautes sur les cotes, basses devant lui pour
    qu'on le voie encore."""
    img = Image.new("RGBA", (W, H))
    for x in range(W):
        side = abs(x - 7.5) / 7.5
        wave = math.sin(x * 1.9 + step * 2.1) + math.sin(x * 0.9 - step * 2.1)
        height = 2 + 9 * side ** 3 + 1.6 * wave
        if x in (0, W - 1):
            height *= 0.5
        for i in range(max(int(height), 0)):
            level = i / height
            color = YELLOW if level < 0.35 else FIRE if level < 0.7 else RED
            img.putpixel((x, H - 1 - i), color)
    # Quelques etincelles.
    for x, y in [(1, 7), (14, 9), (12, 3), (3, 2)]:
        img.putpixel((x, y + (step * 2 + x) % 5), FIRE if x % 2 else YELLOW)
    return img

def dots(points, shape, color):
    img = Image.new("RGBA", (W, H))
    for x0, y0 in points:
        for y, row in enumerate(shape):
            for x, c in enumerate(row):
                if c != "." and 0 <= x0 + x < W and 0 <= y0 + y < H:
                    img.putpixel((x0 + x, y0 + y), color[c])
    return img

STAR = [".y.", "yhy", ".y."]
GOLD = {"y": (255, 205, 40, 255), "h": (255, 248, 200, 255)}
BUBBLE = [".cc.", "cwac", "caac", ".cc."]
WATER = {"c": (190, 235, 255, 255), "w": (255, 255, 255, 255), "a": (150, 215, 250, 120)}
SMALL = [".c.", "cac", ".c."]
Z, z = ["zzzz", "..z.", ".z..", "zzzz"], ["zzz", ".z.", "zzz"]
WHITE = {"z": (255, 255, 255, 255)}

# Des gouttes de sueur : elles partent de sa tete, de chaque cote.
LEFT_DROP, RIGHT_DROP = ["cc.", "cwa", ".ac"], [".cc", "awc", "ca."]
SWEAT = {"c": (120, 200, 250, 255), "w": (255, 255, 255, 255), "a": (175, 230, 255, 255)}

def sweat(left, right):
    return both(dots(left, LEFT_DROP, SWEAT), dots(right, RIGHT_DROP, SWEAT))

def both(a, b):
    a.alpha_composite(b)
    return a

EFFECTS = [
    flames(0), flames(1), flames(2),
    dots([(1, 5), (7, 3), (12, 6)], STAR, GOLD), dots([(3, 3), (10, 3), (6, 6)], STAR, GOLD),
    both(dots([(12, 9)], SMALL, WATER), dots([(11, 3)], BUBBLE, WATER)),
    both(dots([(12, 6)], SMALL, WATER), dots([(12, 0)], BUBBLE, WATER)),
    dots([(12, 8)], z, WHITE),
    both(dots([(11, 7)], z, WHITE), dots([(12, 1)], Z, WHITE)),
    sweat([(2, 3)], [(11, 3), (13, 8)]), sweat([(0, 1)], [(13, 1)]), sweat([(0, 5), (3, 0)], [(10, 0), (13, 5)]),
]

if __name__ == "__main__":
    hero = Image.new("RGBA", (WIDTH * len(POSES), HEIGHT))
    for i in range(len(POSES)):
        hero.paste(draw(i), (WIDTH * i, 0))
    hero.save("assets/hero.png")
    # Marge transparente d'un pixel autour de chaque case.
    sheet = Image.new("RGBA", ((W + 2) * len(EFFECTS), H + 2))
    for i, image in enumerate(EFFECTS):
        sheet.paste(image, ((W + 2) * i + 1, 1))
    sheet.save("assets/effects.png")
    for name, first in FIRST.items():
        print(first, name)
