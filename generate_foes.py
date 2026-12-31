"""Genere assets/foes.png, slime.png et rover.png (pip install pillow) : les
ennemis de chaque monde. Ils regardent a gauche. Une ligne par monde, dans
l'ordre de `Theme` (src/level.rs) ; sur chaque ligne, un ennemi par
comportement, dans l'ordre de `Kind` (src/enemy.rs), en quinze images : voir
`poses`. La derniere ligne contient le reste : la graine, et le pingouin qui
glisse. Apres un changement, relancer aussi generate_previews.py et
generate_achievements.py.

Chaque animal est une fonction qui se dessine dans une pose, piece par piece,
du fond vers l'avant : des boules, des membres et des plaques, ombres tout
seuls, puis les details au pixel."""
import math
from types import SimpleNamespace

from PIL import Image, ImageDraw, ImageOps

def rgb(text):
    return tuple(int(text[i:i + 2], 16) for i in (0, 2, 4)) + (255,)

def mix(color, other, part):
    return tuple(round(a + (b - a) * part) for a, b in zip(color[:3], other)) + (255,)

INK, WHITE = rgb("231928"), rgb("fff8e8")
PINK = rgb("ff96a0")
# Une image fait 24 pixels de cote, contour compris. Le sol est tout en bas.
SIDE = 24
FLOOR = 23

def tones(color):
    """Du plus sombre au plus clair : l'ombre tire vers le violet, la lumiere
    vers le jaune."""
    color = rgb(color) if isinstance(color, str) else color
    return [mix(color, (52, 22, 74), 0.62), mix(color, (70, 30, 95), 0.32), color,
            mix(color, (255, 244, 200), 0.34), mix(color, (255, 252, 235), 0.7)]

def turned(x, y, angle, length):
    return x + math.cos(angle) * length, y - math.sin(angle) * length

class Canvas:
    def __init__(self, pose):
        self.pose, self.pixels = pose, {}

    def at(self, x, y):
        """La place d'un point quand il se tasse, penche ou s'eleve."""
        pose = self.pose
        high = (FLOOR - y) * pose.tall
        return 12 + (x - 12) * pose.wide + pose.lean * high / 14, FLOOR - high - pose.up

    def paint(self, pixels, edge):
        """Pose une piece. Un trait sombre la detache de ce qu'elle couvre."""
        if edge:
            for x, y in pixels:
                for near in ((x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)):
                    if near in self.pixels and near not in pixels:
                        self.pixels[near] = edge
        for (x, y), color in pixels.items():
            if 1 <= x < SIDE - 1 and 1 <= y < FLOOR:
                self.pixels[x, y] = color

    def ball(self, x, y, rx, ry, color, edge=True, shade=True):
        ramp = tones(color)
        x, y = self.at(x, y)
        rx, ry = rx * self.pose.wide, ry * self.pose.tall
        pixels = {}
        for j in range(SIDE):
            for i in range(SIDE):
                dx, dy = (i + 0.5 - x) / rx, (j + 0.5 - y) / ry
                if dx * dx + dy * dy <= 1:
                    light = -0.42 * dx - 0.9 * dy
                    tone = 3 if light > 0.58 else 2 if light > -0.34 else 1 if light > -0.86 else 0
                    pixels[i, j] = ramp[tone if shade else 2]
        self.paint(pixels, ramp[0] if edge else None)

    def limb(self, points, start, end, color, edge=True):
        """Un membre, de plus en plus fin ou epais."""
        ramp = tones(color)
        points = [self.at(*point) for point in points]
        parts = len(points) - 1
        pixels = {}
        for j in range(SIDE):
            for i in range(SIDE):
                best = None
                for n in range(parts):
                    (ax, ay), (bx, by) = points[n], points[n + 1]
                    length = (bx - ax) ** 2 + (by - ay) ** 2 or 1
                    part = ((i + 0.5 - ax) * (bx - ax) + (j + 0.5 - ay) * (by - ay)) / length
                    part = max(0, min(1, part))
                    dx, dy = i + 0.5 - ax - part * (bx - ax), j + 0.5 - ay - part * (by - ay)
                    radius = start + (end - start) * (n + part) / parts
                    far = math.hypot(dx, dy) / radius
                    if far <= 1 and (best is None or far < best[0]):
                        best = far, -0.42 * dx / radius - 0.9 * dy / radius
                if best:
                    pixels[i, j] = ramp[3 if best[1] > 0.5 else 1 if best[1] < -0.45 else 2]
        self.paint(pixels, ramp[0] if edge else None)

    def plate(self, points, color, edge=True, flat=False):
        """Une surface a angles : le bord du haut est clair, celui du bas sombre."""
        ramp = tones(color)
        points = [self.at(*point) for point in points]
        inside = set()
        for j in range(SIDE):
            for i in range(SIDE):
                x, y, hit = i + 0.5, j + 0.5, False
                for (ax, ay), (bx, by) in zip(points, points[1:] + points[:1]):
                    if (ay > y) != (by > y) and x < (bx - ax) * (y - ay) / (by - ay) + ax:
                        hit = not hit
                if hit:
                    inside.add((i, j))
        tone = lambda x, y: (2 if flat else 3 if (x, y - 1) not in inside
                             else 1 if (x, y + 1) not in inside or (x + 1, y) not in inside else 2)
        self.paint({place: ramp[tone(*place)] for place in inside}, ramp[0] if edge else None)

    def line(self, points, color):
        color = rgb(color) if isinstance(color, str) else color
        points = [self.at(*point) for point in points]
        for (ax, ay), (bx, by) in zip(points, points[1:]):
            count = max(1, math.ceil(max(abs(bx - ax), abs(by - ay))))
            for i in range(count + 1):
                x, y = ax + (bx - ax) * i / count, ay + (by - ay) * i / count
                self.paint({(math.floor(x), math.floor(y)): color}, None)

    def dots(self, places, color, over=False):
        """Des pixels. `over` : seulement sur ce qui est deja dessine."""
        color = rgb(color) if isinstance(color, str) else color
        for place in places:
            x, y = map(math.floor, self.at(place[0] + 0.5, place[1] + 0.5))
            if not over or (x, y) in self.pixels:
                self.paint({(x, y): color}, None)

    def stamp(self, x, y, rows, /, **colors):
        """Un detail dessine au pixel, jamais deforme."""
        colors = {"k": INK, "w": WHITE, **{key: rgb(c) if isinstance(c, str) else c for key, c in colors.items()}}
        x, y = map(math.floor, self.at(x + 0.5, y + 0.5))
        self.paint({(x + i, y + j): colors[c] for j, row in enumerate(rows) for i, c in enumerate(row) if c != "."}, None)

    def eye(self, x, y, look="mean", iris=WHITE):
        """`mean` : le sourcil fronce ; `big` : pareil, en grand ; `dot` : rond."""
        if self.pose.shut:
            wide = {"big": 4, "mean": 3, "dot": 2}[look]
            return self.stamp(x, y + (2 if look == "big" else 1), ["k" * wide])
        rows = {"mean": ["..k", "kkc", "kkc"], "big": ["..kk", "kkcc", "ckkc", "ckkc"], "dot": ["wk", "kk", "kk"]}
        self.stamp(x, y, rows[look], c=iris)

    def spikes(self, x, y, inner, outer, start, end, count, width, color, tip=None):
        """Des piques en eventail, angles en degres."""
        for i in range(count):
            angle = math.radians(start + (end - start) * i / max(1, count - 1))
            side = math.pi / 2
            base = turned(x, y, angle, inner)
            top = turned(x, y, angle, outer)
            self.plate([turned(*base, angle + side, width), top, turned(*base, angle - side, width)], color)
            if tip:
                self.dots([(math.floor(a), math.floor(b)) for a, b in [turned(x, y, angle, outer - 1.1)]], tip)

    def leg(self, x, y, foot, color, shift=0.0, thick=1.3, stride=2.0, toe=1.0):
        """Une patte, et son pas. En l'air, elles s'etirent vers l'arriere."""
        pose = self.pose
        if pose.jump:
            back = 2.5 if pose.jump > 0 else -1.0
            end = (foot + back, FLOOR - 1.6 + (0.6 if pose.jump > 0 else 0))
        else:
            angle = pose.angle + shift * 2 * math.pi
            walk = stride if pose.walks else 0
            end = foot + walk * math.cos(angle), FLOOR - 1.2 - (1.8 * max(0, math.sin(angle)) if pose.walks else 0)
        self.limb([(x, y), end], thick, thick * 0.85, color)
        self.limb([end, (end[0] - toe, end[1] + 0.2)], thick * 0.9, thick * 0.8, color, edge=False)

    def image(self):
        out = Image.new("RGBA", (SIDE, SIDE))
        for (x, y), color in self.pixels.items():
            for near in ((x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)):
                if near not in self.pixels:
                    out.putpixel(near, INK)
        for place, color in self.pixels.items():
            out.putpixel(place, color)
        return out

def pose(**more):
    """`angle` : ou il en est de son pas ou de son coup d'ailes ; `wing` : ses
    ailes, de 1 (en haut) a -1 ; `jump` : il monte (1) ou retombe (-1)."""
    base = dict(angle=0.0, walks=False, wing=0.0, jump=0, tall=1.0, wide=1.0, lean=0.0, up=0.0, shut=False,
                ready=0, shot=0, flat=False)
    return SimpleNamespace(**{**base, **more})

# Meme ordre que `foe` dans src/art.rs.
COUNT = 15

def poses(flies):
    """Bouger x6, se reposer x4, monter, retomber, prendre son elan x2, ecrase."""
    moves = []
    for i in range(6):
        angle = i * math.pi / 3
        if flies:  # il monte quand ses ailes descendent
            moves.append(pose(angle=angle, wing=math.cos(angle), up=0.5 + 0.9 * math.sin(angle)))
        else:
            moves.append(pose(angle=angle, walks=True, tall=1 + 0.035 * math.sin(2 * angle), wide=1 - 0.02 * math.sin(2 * angle)))
    rest = [pose(), pose(tall=0.95, wide=1.02), pose(tall=0.93, wide=1.03, shut=True), pose(tall=0.97)]
    air = [pose(jump=1, tall=1.06, wide=0.95, wing=-1, up=1, shot=1), pose(jump=-1, wing=1, up=1, shot=2)]
    ready = [pose(tall=0.8, wide=1.07, lean=1.2, ready=1), pose(tall=0.76, wide=1.09, lean=0.6, ready=2)]
    return moves + rest + air + ready + [pose(tall=0.36, wide=1.12, shut=True, flat=True)]

def draw(animal, one, **colors):
    canvas = Canvas(one)
    animal(canvas, one, **colors)
    return canvas.image()

def beast(animal, flies=False, **colors):
    return [draw(animal, one, **colors) for one in poses(flies)]

# --- Ils marchent ---
def slime(c, p, g="5fc850"):
    sway = math.sin(p.angle) if p.walks else 0
    c.limb([(13, 10), (13.5 + sway, 6.5)], 1, 0.7, "46a03c")
    c.plate([(13 + sway, 7.5), (8 + sway, 6.5), (9 + sway, 3.5), (12 + sway, 4)], "8ce650")
    c.plate([(14 + sway, 7), (15 + sway, 3), (19 + sway, 3), (18 + sway, 6)], "78d246")
    c.ball(12, 21.5, 10.6 + 0.4 * sway, 3.6, g)
    c.ball(12.3 - 0.4 * sway, 18, 8.8 - 0.3 * sway, 9.4, g, edge=False)
    ramp = tones(g)
    c.dots([(17, 13), (18, 13), (17, 14), (18, 17), (15, 19), (16, 19), (4, 20)], ramp[3], True)
    c.dots([(18, 14), (16, 20)], ramp[1], True)
    c.stamp(8, 10, ["ww.", "w.."])
    c.eye(5, 13, "big")
    c.eye(11, 13, "big")
    c.stamp(7, 18, ["k...k", ".kwk."] if not p.ready else [".kkk.", ".kuk."], u=PINK)
    c.dots([(4, 17), (15, 17)], PINK, True)

def salamander(c, p, r="e6502d", y="ffc83c"):
    swing = math.sin(p.angle) if p.walks else 0
    c.limb([(15, 18), (19, 18), (21, 14 + swing), (19.5, 10.5 + swing)], 2.4, 0.9, r)
    c.stamp(18, 7 + swing, [".y..", "yyy.", "ywyy", ".yy."], y=y)
    for x, shift in ((8, 0.5), (16, 0.0)):
        c.leg(x, 18, x + 0.5, tones(r)[1], shift)
    c.spikes(12, 18, 3.5, 8, 125, 45, 5, 1.5, y, "ff8c28")
    c.ball(13, 18, 6.8, 3.8, r)
    c.ball(12, 20, 5.2, 1.9, y, edge=False)
    c.dots([(12, 16), (15, 16), (17, 18), (14, 17)], "8c2324", True)
    c.leg(9, 19, 8, r, 0.0)
    c.leg(17, 19, 17, r, 0.5)
    c.ball(6, 15.5, 4.7, 3.7, r)
    c.ball(5, 17.5, 3.4, 1.5, y, edge=False)
    c.line([(1.8, 17), (6.5, 17)], INK)
    c.eye(4, 12)
    c.dots([(8, 14), (9, 15)], "8c2324", True)

def scorpion(c, p, o="d2783c"):
    swing = 0.8 * math.sin(p.angle) if p.walks else 0
    ramp = tones(o)
    for i, x in enumerate((12, 15, 18)):
        c.leg(x, 19, x + 1, ramp[1], i * 0.5, 0.8, 1.3, 0)
    joints = [(19, 16.5), (20.5, 13), (19.5, 9), (16.3, 6.3 + swing), (12.8, 6.6 + swing)]
    for i, place in enumerate(joints):
        c.ball(*place, 2.5 - i * 0.15, 2.4 - i * 0.15, o)
    c.plate([(12.5, 5 + swing), (12.5, 9 + swing), (8.5, 10 + swing)], "ff465a")
    claw = 13 + swing
    c.limb([(10, 18), (7, 16), (6, claw + 1)], 1, 1, ramp[1])
    for i in range(3):
        c.ball(17.5 - 2.6 * i, 18.2, 3, 2.9, o)
    c.ball(10, 18, 3.7, 3.5, o)
    c.limb([(9, 20.5), (4.5, 21)], 1.1, 1.1, o)
    for x, y in ((5.3, claw - 1.2), (3.6, 19.5)):
        c.ball(x, y, 2.7, 2.5, ramp[3])
        c.stamp(math.floor(x) - 3, math.floor(y) - 1, ["kk."] if p.ready else ["k..", ".kk"])
    c.eye(7, 15)
    c.dots([(14, 16), (17, 16)], ramp[4], True)

def seal(c, p, g="b4c8e1"):
    sway = math.sin(p.angle) if p.walks else 0
    c.plate([(18, 19), (22, 14 + sway), (23, 18), (22, 22), (18, 21)], g)
    c.ball(13, 18.5, 8, 4.8, g)
    c.dots([(15, 15), (17, 16), (18, 18), (13, 16), (16, 18)], tones(g)[1], True)
    c.ball(10, 20.5, 5, 2.4, "f5faff", edge=False)
    c.plate([(9, 19), (13, 19), (12 + 2 * sway, 23), (7 + 2 * sway, 23)], tones(g)[1])
    c.ball(7.5, 13, 5.2, 5, g)
    c.ball(4.8, 15.5, 3.1, 2.2, "f5faff")
    c.stamp(3, 13, ["kk"])
    c.dots([(4, 16)], INK)
    c.eye(6, 10, "dot")
    c.dots([(9, 14)], PINK, True)

def spider(c, p, b="785aaa", r="ff4650"):
    ramp = tones(b)
    for i in range(4):
        for side in (1, -1):
            beat = math.sin(p.angle + i * 1.7 + side) if p.walks else 0
            x = lambda d: 12 + side * d
            knee = [(9.8, 7), (8.6, 10.5), (7.5, 13), (6, 16)][i]
            foot = [(10.4, 22), (8.3, 22), (6, 22), (3.6, 22)][i]
            c.line([(x(3), 15), (x(knee[0]), knee[1] + beat), (x(foot[0]) + beat, foot[1])], ramp[(2, 2, 1, 1)[i]])
    c.ball(12, 11.5, 5, 5, b)
    c.stamp(10, 8, ["w.w", ".w.", "www", ".w."], w=ramp[4])
    c.ball(12, 16.8, 4.6, 3.8, b)
    if p.shut:
        c.stamp(8, 16, ["kkk.kkk"])
    else:
        c.stamp(8, 14, ["r.....r", "rr.r.rr", ".rr.rr."], r=r)
    c.stamp(10, 19, ["w..w", "w..w"])

def sheep(c, p, f="5a5078"):
    for x, shift in ((9, 0.5), (18, 0.0)):
        c.leg(x, 18, x, tones(f)[1], shift, 1.2)
    wool = "f5f5ff"
    for x, y, r in ((17.5, 17, 4.2), (9, 17, 4), (13, 18, 4.3), (19, 13, 3.4), (9.5, 12, 3.6), (14.5, 10.5, 4.2), (14, 14, 4)):
        c.ball(x, y, r, r * 0.95, wool, edge=False)
    ramp = tones("b4c3eb")
    for x, y in ((12, 13), (17, 11), (17, 16), (12, 17), (20, 15)):
        c.stamp(x, y, ["s..", ".ss"], s=ramp[2])
    c.leg(11, 19, 10.5, f, 0.0, 1.2)
    c.leg(16, 19, 16, f, 0.5, 1.2)
    c.plate([(8, 12), (11.5, 11), (11, 14)], f)
    c.ball(5.8, 14.5, 3.9, 4.4, f)
    c.ball(6.5, 10, 3.2, 2.2, wool)
    c.eye(3, 13)
    c.stamp(3, 17, ["k.k"])

def mouse(c, p, m="aab4c8", y="ffb432", r="ff4646"):
    """Une souris a remonter, sur roulettes."""
    turn = p.angle if p.walks else 0
    c.limb([(20, 17), (22, 14), (21, 11)], 0.8, 0.6, "6e7896")
    wide = 2.6 * abs(math.cos(turn)) + 0.6
    c.line([(15, 11), (15, 7)], "6e7896")
    c.ball(15 - wide * 0.8, 6, max(1.1, wide * 0.8), 2, y)
    c.ball(15 + wide * 0.8, 6, max(1.1, wide * 0.8), 2, y)
    c.ball(13, 17, 8.5, 5.8, m)
    c.limb([(7, 18), (3, 19)], 3.2, 1.2, m, edge=False)
    c.line([(13.5, 11), (12.5, 16), (13.5, 21)], tones(m)[1])
    c.dots([(15, 13), (15, 19), (19, 15), (19, 19)], tones(m)[0], True)
    c.stamp(16, 15, ["yy", "yy"], y=y)
    c.ball(9.5, 10.5, 3.5, 3.5, m)
    c.ball(9.3, 10.8, 1.9, 2, y, edge=False)
    c.stamp(1, 18, ["rr", "rr"], r=r)
    if p.shut:
        c.stamp(5, 16, ["kkk"])
    else:
        c.stamp(4, 14, ["..kk", "kkrr", ".krw", ".kk."], r=r)
    for x in (8, 17):
        c.ball(x, 20.8, 2.4, 2.4, "46415a")
        c.dots([(math.floor(x + 1.1 * math.cos(turn)), math.floor(20.8 - 1.1 * math.sin(turn)))], "d2d7e6")

def alien(c, p, g="78d25a", a="ff78c8"):
    sway = 0.8 * math.sin(p.angle) if p.walks else 0
    for x, side in ((8.5, -1), (15, 1)):
        c.line([(x, 9), (x + side + sway, 4)], tones(g)[1])
        c.ball(x + side + sway, 3.6, 1.8, 1.8, a)
    for x, shift in ((9, 0.0), (12, 0.5), (15.5, 0.0)):
        c.leg(x, 19, x, g, shift, 1.8, 1.4)
    c.limb([(18, 15), (20.5, 17.5 - sway)], 1.4, 1.7, g)
    c.ball(12, 13.5, 7.5, 7.3, g)
    c.limb([(5.5, 15.5), (3.2, 18 + sway)], 1.3, 1.6, g)
    c.dots([(17, 10), (18, 11), (17, 13), (16, 16), (18, 14), (15, 7)], tones(g)[1], True)
    if p.shut:
        c.stamp(6, 12, ["kkkkkkk"])
    else:
        c.ball(9.5, 11.5, 4, 3.8, "fffaf0")
        c.stamp(6, 9, ["....kkk", "..kkkk.", "kkppk..", ".pkkp..", ".pkwp..", "..pp..."], p="b450dc")
    c.stamp(7, 17, ["kkkkk", "wk.kw"])

def gummy(c, p, r="ff5078"):
    sway = math.sin(p.angle) if p.walks else 0
    shine = tones(r)[4]
    for x, shift in ((8.5, 0.0), (15.5, 0.5)):
        c.leg(x, 18, x, r, shift, 2.5, 1.2, 0.6)
    c.limb([(17, 14), (19.5, 16 - sway)], 2.1, 2.2, r)
    c.ball(12, 17, 6.3, 5.3, r)
    c.ball(11, 18, 3.8, 3.4, tones(r)[3], edge=False)
    c.ball(6.5, 5.5, 2.6, 2.6, r)
    c.ball(16.5, 5.5, 2.6, 2.6, r)
    c.dots([(6, 5), (16, 5)], tones(r)[1])
    c.ball(11.5, 9.5, 6.8, 5.4, r)
    c.limb([(6, 14), (4.2, 16 + sway)], 2.1, 2.2, r)
    c.ball(9.5, 11.6, 2.9, 2.1, tones(r)[3])
    c.stamp(8, 10, ["kk"])
    c.dots([(9, 12)], INK)
    c.eye(5, 7)
    c.eye(12, 7)
    c.stamp(13, 5, ["ww", ".w"], w=shine)
    c.dots([(8, 16), (14, 15), (17, 18), (6, 20), (16, 11)], shine, True)

def crab(c, p, r="ff643c"):
    snap = p.walks and math.sin(p.angle) > 0 or p.ready == 1
    ramp = tones(r)
    for i in range(3):
        for side in (-1, 1):
            beat = 1.1 * math.sin(p.angle + 2.1 * i + side) if p.walks else 0
            x = 12 + side * (5 + 1.4 * i)
            c.limb([(12 + side * 5, 18), (x + side, 17.5 + i * 0.6), (x + side * 1.4 + beat, 22)], 1, 0.6, ramp[1])
    for side in (-1, 1):
        x = 12 + side * 7.5
        c.limb([(12 + side * 6, 16), (12 + side * 9, 13)], 1.2, 1.2, r)
        c.ball(x + side * 0.6, 9, 3.2, 3.4, r)
        gap = [(0, 0), (0, 1), (0, 2), (-1, 0), (1, 0)] if snap else [(0, 0), (0, 1), (0, 2)]
        for i, j in gap:
            c.pixels.pop(tuple(map(math.floor, c.at(math.floor(x + side * 0.6) + i + 0.5, 6.5 + j))), None)
        c.line([(12 + side * 2.6, 13), (12 + side * 2.6, 10)], ramp[1])
    c.ball(12, 17, 8.2, 4.9, r)
    c.ball(12, 19.8, 5.8, 1.7, ramp[3], edge=False)
    c.dots([(7, 15), (9, 14), (16, 15), (17, 17), (14, 14)], ramp[4], True)
    for x in (10, 14):
        c.ball(x, 10.5, 1.9, 2.5, WHITE)
        c.stamp(math.floor(x) - 1, 11 if p.shut else 9, ["kkk"] if p.shut else ["kk", "kk"])
    c.stamp(10, 17, ["kkkk", "w..w"])

def rat(c, p, g="82788c", bandana=None):
    swing = math.sin(p.angle) if p.walks else 0
    skin = "f0969b"
    c.limb([(18, 19), (21, 18), (22, 14 + swing), (20, 11 + swing)], 1, 0.6, skin)
    for x, shift in ((8, 0.5), (18, 0.0)):
        c.leg(x, 19, x, tones(skin)[1], shift, 1)
    c.ball(14, 16.5, 7.3, 5.5, g)
    c.dots([(13, 11), (16, 12), (18, 14), (15, 14), (19, 17), (12, 14)], tones(g)[1], True)
    c.leg(10, 20, 9.5, skin, 0.0, 1)
    c.leg(17, 20, 16.5, skin, 0.5, 1)
    c.ball(10, 10, 3.1, 3.2, g)
    c.ball(9.8, 10.3, 1.7, 1.9, skin, edge=False)
    c.ball(7, 15.5, 4.4, 3.8, g)
    c.limb([(5, 16.5), (2.5, 17.5)], 2.3, 1.2, g, edge=False)
    c.stamp(1, 16, ["pp"], p=skin)
    c.stamp(3, 19, ["ww", "w."])
    c.eye(5, 13, iris="ffe650")
    c.line([(4, 18), (7, 18.5)], INK)
    if bandana:
        c.plate([(3.5, 13), (5, 10), (9.5, 9.5), (12, 13), (8, 12.8)], bandana)
        c.plate([(11, 11.5), (15, 10 + swing), (14.5, 13 + swing)], bandana)
        c.dots([(7, 10), (10, 11)], WHITE, True)

def skeleton(c, p, r="dc323c"):
    swing = 1.2 * math.sin(p.angle) if p.walks else 0
    bone, dark = "f5f0dc", "b4aab4"
    c.leg(13.5, 19, 14.2, dark, 0.5, 0.9, 1.8, 1.4)
    c.leg(10.5, 19, 10, bone, 0.0, 0.9, 1.8, 1.4)
    c.limb([(15, 15.5), (17.8, 16.5), (18.3 - swing, 19)], 0.9, 1, dark)
    c.plate([(8, 14), (16, 14), (15.3, 20), (8.8, 20)], bone)
    for y in (16, 18):
        c.line([(9.5, y), (11, y)], INK)
        c.line([(13, y), (14.5, y)], INK)
    c.limb([(8.5, 16), (5, 17.5)], 0.9, 1.1, bone)
    c.plate([(3.6, 17), (1, 12.5 + swing), (1.2, 7.5 + swing), (3.8, 11.5 + swing), (5.6, 16.5)], "c8d7eb")  # un sabre
    c.line([(2.6, 18), (6, 16.2)], "f0b43c")
    c.ball(11.5, 8.8, 6.3, 5, bone)
    c.plate([(7.5, 11), (15.5, 11), (14.5, 15), (8.5, 15)], bone, edge=False)
    c.line([(8.5, 13.4), (14, 13.4)], INK)
    c.dots([(9, 12), (11, 12), (13, 12), (9, 14), (11, 14), (13, 14)], "a096a0")
    if p.shut:
        c.stamp(7, 9, ["kkk..kkk"])
    else:
        c.stamp(7, 8, ["kkk..kkk", "krk..krk", "kkk..kkk"], r="ff5a50")
    c.plate([(5, 7), (6.3, 3.5), (9, 1.8), (14, 1.8), (17, 4), (18, 7)], r)
    c.plate([(17, 5.5), (22, 5 + swing), (20.5, 9 + swing)], r)
    c.dots([(8, 4), (11, 3), (14, 5)], WHITE, True)

# --- Des piques ---
def hedgehog(c, p, b="a0683c", f="f0c898", tip="f5dcaa", look="quill"):
    dark = tones(b)[1]
    for x, shift in ((8, 0.5), (18, 0.0)):
        c.leg(x, 20, x, tones(f)[1], shift, 1.1, 1.4)
    inner, outer, count, width = {"quill": (5, 11, 11, 1.5), "crystal": (4, 12, 7, 2.4), "iron": (5, 11, 7, 2.2),
                                  "flame": (5, 11.5, 8, 2)}[look]
    beat = 0.7 * math.sin(p.angle) if p.walks else p.ready
    c.spikes(14, 18.5, inner, outer + beat * (look == "flame"), 148, -8, count, width, dark, tip)
    c.ball(14, 17.8, 7.4, 5.6, b)
    c.spikes(14.5, 19.5, 3.5, 8.3, 140, 5, count - 3, width, b, tip)
    c.spikes(15, 20.5, 1.5, 5, 130, 20, max(3, count // 3), width, tones(b)[2], tip)
    c.leg(10, 20.5, 10, f, 0.0, 1.1, 1.4)
    c.leg(16.5, 20.5, 16.5, f, 0.5, 1.1, 1.4)
    c.ball(8, 14.5, 1.9, 1.9, f)
    c.ball(7, 18, 4.2, 3.6, f)
    c.limb([(5.5, 18.5), (2.7, 19)], 2.3, 1.2, f, edge=False)
    c.stamp(1, 17, ["kk", "kk"])
    c.eye(5, 15)
    c.dots([(8, 19), (7, 19)], PINK, True)

def urchin(c, p, v="6e4baa"):
    beat = 0.6 * math.sin(p.angle) if p.walks else -p.ready
    ramp = tones(v)
    c.spikes(12, 15.5, 4, 10.8 + beat, -20, 200, 11, 1.4, ramp[1], ramp[4])
    c.spikes(12, 15.5, 4, 9, -35, 215, 3, 1.4, ramp[1], ramp[4])
    c.ball(12, 16.5, 6.8, 6.2, v)
    c.spikes(12, 15, 3.4, 7.6 - beat, 10, 170, 6, 1.2, v, "ff96dc")
    c.dots([(8, 20), (12, 21), (16, 20), (17, 17)], ramp[4], True)
    c.eye(7, 14)
    c.eye(12, 14)
    c.stamp(9, 18, [".kk.", "k..k"])

# --- Ils sautent ---
def frog(c, p, g="4688e6", y="ffe08c", look="plain"):
    ramp = tones(g)
    if p.jump > 0:
        c.limb([(17, 17), (20, 19), (18, 21.5), (21.5, 22)], 1.9, 0.9, ramp[1])
    else:
        c.limb([(17, 21.8), (21.5, 22)], 1.2, 0.9, ramp[1])
    c.ball(13.5, 16.8, 7.8, 5.4, g)
    c.ball(9, 18.8, 5, 3.4, y, edge=False)
    c.ball(17.5, 18 - p.jump, 4, 3.9, g)
    if p.jump <= 0:
        c.limb([(14, 22), (18, 22)], 1.1, 1.1, g)
    c.limb([(9, 18.5), (7.5 - 2 * abs(p.jump), 21.8)], 1.3, 1.1, g)
    c.limb([(6.5 - 2 * abs(p.jump), 22), (9 - 2 * abs(p.jump), 22)], 0.9, 0.9, g, edge=False)
    c.ball(10, 12.5, 7.8, 4.5, g)
    c.ball(8.5, 15, 5.6, 1.8, y, edge=False)
    c.line([(2.8, 13.6), (6, 14.6), (12, 14.6), (16, 12.5)], INK)
    for x in (5.8, 13):
        c.ball(x, 8, 3.2, 3.3, g)
    if p.shut:
        c.stamp(4, 8, ["kkk"])
        c.stamp(11, 8, ["kkkk"])
    else:
        c.stamp(4, 6, ["..k", "kww", "kkw", "kkw"])
        c.stamp(11, 6, ["..kk", "kkww", "wkkw", "wkkw"])
    if look == "robot":
        c.line([(16.5, 7), (18, 2.5)], "6e7896")
        c.ball(18, 2.8, 1.5, 1.5, "ff4646")
        c.dots([(5, 12), (9, 11), (15, 11), (16, 17), (19, 17), (17, 20)], ramp[0], True)
    elif look == "lava":
        c.dots([(16, 15), (17, 16), (18, 16), (19, 18), (9, 11), (10, 12), (15, 11)], "ffb43c", True)
        c.spikes(16, 15, 3, 6.5, 80, 20, 3, 1.3, "ff8c32")
    else:
        c.dots([(9, 10), (16, 10), (17, 16), (19, 17), (17, 19), (18, 13), (15, 14)], ramp[1], True)

def hare(c, p, g="f0f5ff", s="ffaabe", tail="ffffff"):
    back = 5 * abs(p.jump) + 2 * (p.ready > 0)
    c.ball(20, 18, 2.4, 2.4, tail)
    c.limb([(11, 9), (13 + back, 3.5 + back * 0.6)], 1.5, 1.4, tones(g)[1])
    if p.jump:
        c.limb([(17, 18), (21, 21 + p.jump)], 2, 1.1, g)
    c.ball(13, 17.5, 6.6, 4.9, g)
    c.ball(16, 18, 4.2, 4, g)
    if not p.jump:
        c.limb([(12.5, 22), (18, 22)], 1.1, 1.3, g)
    ahead = 3 if p.jump else 0
    c.limb([(9, 18), (8 - ahead, 21.8 - ahead * 0.4)], 1.4, 1.1, g)
    c.ball(8.5, 20, 2, 1.6, "ffffff", edge=False)
    c.limb([(9, 9), (9.5 + back, 2.8 + back * 0.6)], 1.7, 1.5, g)
    c.line([(9.5, 8), (9.8 + back, 3.4 + back * 0.6)], s)
    c.ball(7.5, 12.3, 5, 4.5, g)
    c.ball(4.5, 14, 2.5, 1.9, "ffffff", edge=False)
    c.stamp(2, 12, ["ss"], s=s)
    c.stamp(4, 15, ["ww"])
    c.dots([(3, 14)], INK, True)
    c.eye(5, 10)
    c.dots([(9, 14)], s, True)

def jerboa(c, p, g="e6b478", s="ff9c8c"):
    swing = 1.5 * p.jump
    c.limb([(16, 19), (20, 20 - swing), (21.5, 15 - swing), (20, 11 - swing)], 0.9, 0.7, tones(g)[1])
    c.ball(19.5, 10 - swing, 2, 2.4, "6e4628")
    c.dots([(19, math.floor(8 - swing))], WHITE)
    if p.jump:
        c.limb([(14, 18), (18, 20), (20 if p.jump > 0 else 14, 22)], 1.6, 0.8, g)
    c.ball(12, 17, 4.9, 5, g)
    c.ball(9.3, 18, 2.9, 3.4, "fff0d2", edge=False)
    c.ball(14.5, 18.8, 3.1, 3, g)
    if not p.jump:
        c.limb([(11, 22), (16, 22)], 0.9, 1, g)
    c.limb([(8.5, 16), (6.3, 17.5)], 0.9, 0.8, g)
    c.ball(13.5, 5.5, 3, 4.4, g)
    c.ball(13.3, 6, 1.6, 2.9, s, edge=False)
    c.ball(8, 5, 2.4, 3.8, g)
    c.ball(7.9, 5.5, 1.2, 2.4, s, edge=False)
    c.ball(8.8, 11.5, 5, 3.9, g)
    c.ball(6, 13.3, 2.8, 1.6, "fff0d2", edge=False)
    c.stamp(3, 11, ["ss"], s=s)
    c.eye(6, 9)
    c.dots([(10, 13)], s, True)

def cat(c, p, f="8470b4", y="ffe646"):
    ramp = tones(f)
    if p.jump:
        c.limb([(18, 14), (21, 11), (21, 6)], 1.4, 1.1, f)
        for x, y1, foot in ((16, 17, 20.5), (18, 16, 21.5), (9, 17, 4), (8, 16, 2.5)):
            c.limb([(x, y1), (foot, 20.5 - (p.jump > 0) * (foot < 9) * 2)], 1.6, 1.1, f)
        c.ball(13.5, 15, 6.5, 3.9, f)
    else:
        c.limb([(17, 20), (21, 20), (21.5, 14), (19.5, 10)], 1.4, 1.1, f)
        c.ball(14.5, 18, 5, 4.9, f)
        c.limb([(14, 22), (17.5, 22)], 1.1, 1.1, f)
        c.limb([(11.5, 14), (11, 21.5)], 2.1, 1.4, f)
        c.limb([(8.5, 15), (8, 21.8)], 1.7, 1.3, f)
    for x, side in ((5, 0), (11, 0)):
        c.plate([(x - 1.5, 9), (x + 0.3, 2.5), (x + 3.5, 8)], f)
        c.dots([(x, 6), (x, 7)], PINK, True)
    c.ball(8.5, 11, 6.2, 4.9, f)
    c.dots([(8, 7), (10, 7), (13, 12), (13, 10), (16, 15), (18, 17), (17, 14)], ramp[1], True)
    if p.shut:
        c.stamp(4, 11, ["kkk..kkk"])
    else:
        c.stamp(4, 9, ["..k..k..", "kyy..yyk", "yky..yky"], y=y)
    c.stamp(6, 13, [".uu", "k.k", ".w."], u=PINK)

def chick(c, p, y="ffdc46"):
    ramp = tones(y)
    for x in (10, 14):
        foot = 21.8 if not p.jump else 20.5
        c.line([(x, 18), (x, foot)], "e6782d")
        c.line([(x - 2, foot + 0.4), (x + 1, foot + 0.4)], "ff9b3c")
    c.plate([(17, 14), (22, 10), (21.5, 16), (17, 19)], y)
    c.ball(12.5, 14.5, 7, 6, y)
    c.ball(9.5, 16.8, 4, 3.2, ramp[3], edge=False)
    c.spikes(9.5, 6, 0.5, 4.8, 120, 40, 3, 1, "ff9b3c")
    c.ball(8.5, 8.5, 5.2, 4.9, y)
    high = 4.5 * p.jump
    c.plate([(12, 13), (18.5, 12 - high), (19, 15 - high), (14, 18)], ramp[1])
    c.plate([(4.5, 8), (1, 10.3), (4.5, 12)], "ff7832")
    c.dots([(2, 10), (3, 10), (4, 10)], "a03c28", True)
    c.eye(6, 6)
    c.dots([(9, 11), (8, 11)], "ffa06e", True)

# --- Elle crache des graines ---
def plant(c, p, r="e03c5a", g="5fc850", y="ffcd28", look="spots"):
    p.up = 0  # elle a des racines
    ramp = tones(r)
    sway = [0, 0.8, 0.4, -0.6][round(p.angle)] if not p.walks and p.angle < 4 else 0
    open_ = p.ready * 1.7 + (2.6 if p.shot == 1 else 0.8 if p.shot == 2 else 0)
    x, y0 = 11 + sway + (1.5 if p.ready else 0) + (1.2 if p.shot == 1 else 0), 11
    c.limb([(12.5, 22), (14, 19), (x + 2, 15)], 1.4, 1.2, g)
    c.dots([(15, 17), (13, 21)], tones(g)[3], True)
    c.plate([(12, 22.5), (4, 21.5), (2, 17.5), (8, 18.5)], g)
    c.plate([(13, 22.5), (20, 21.8), (22.5, 17.8), (16, 18.8)], g)
    c.line([(4, 19.3), (10, 21.8)], tones(g)[1])
    c.line([(20.5, 19.6), (15, 21.8)], tones(g)[1])
    if look == "petals":
        for i in range(8):
            c.ball(*turned(x + 1, y0, i * math.pi / 4 + 0.2, 6.3), 3, 3, y)
    elif look == "thorns":
        c.spikes(x + 1, y0, 5, 10, 110, -60, 7, 1.7, ramp[1], y)
    elif look == "tentacles":
        for i in range(6):
            a = math.radians(100 - i * 34)
            end = turned(x + 1, y0, a, 10 + (i + round(p.tall * 100)) % 2)
            c.limb([turned(x + 1, y0, a, 5), end], 1.3, 1.1, y if i % 2 else r)
    elif look == "crystal":
        c.spikes(x + 1, y0, 4, 10.5, 120, -60, 6, 2.2, ramp[3], WHITE)
    c.ball(x + 1, y0, 7, 6.6, r)
    # La bouche s'ouvre vers la gauche.
    lip = ramp[4] if look != "pumpkin" else ramp[3]
    c.plate([(x - 7, y0 + 0.2 - open_), (x + 2, y0 + 0.2), (x - 7, y0 + 2.8 + open_)], lip)
    c.plate([(x - 7.5, y0 + 1 - open_ * 0.9), (x + 0.5, y0 + 1.2), (x - 7.5, y0 + 2 + open_ * 0.9)], "461928", edge=False, flat=True)
    if open_ > 1:
        c.stamp(math.floor(x) - 4, y0 + 1, ["yyy"], y=y)
    for i in (-5, -3):
        c.dots([(math.floor(x) + i, math.floor(y0 + 0.4 - open_ * 0.45 * (-i - 1) / 4))], WHITE)
        c.dots([(math.floor(x) + i + 1, math.floor(y0 + 2.2 + open_ * 0.45 * (-i - 1) / 4))], WHITE)
    c.eye(math.floor(x) - 2, y0 - 5)
    if look == "pumpkin":
        for i in (2, 5):
            c.line([(x + i, y0 - 5.5 + i / 3), (x + i + 0.8, y0), (x + i, y0 + 5 - i / 3)], ramp[1])
        c.limb([(x + 1, y0 - 6), (x + 2.5, y0 - 8)], 1.1, 0.9, g)
    elif look == "swirl":
        for i in range(13):
            c.dots([tuple(map(math.floor, turned(x + 3, y0 - 0.5, i * 0.62, 0.6 + i * 0.32)))], WHITE, True)
    elif look == "robot":
        c.dots([(math.floor(x) + i, y0 + j) for i, j in ((3, -4), (6, -1), (3, 4), (5, 3))], ramp[0], True)
        c.line([(x + 2.5, y0 - 6), (x + 2.5, y0 + 6)], ramp[1])
    else:
        c.dots([(math.floor(x) + i, y0 + j) for i, j in ((3, -4), (4, -4), (3, -3), (6, -1), (3, 1), (5, 3), (2, 4), (1, 4))], ramp[4], True)

# --- Ils chargent ---
def beetle(c, p, b="7a6ed2", h="ffe8b4", d="5a5078"):
    ramp = tones(b)
    for i, x in enumerate((7.5, 12, 17)):
        c.leg(x, 18, x - 0.5, tones(d)[1], i * 0.5 + 0.5, 0.95, 1.6)
    c.ball(14.3, 15, 7.6, 6.8, b)
    c.line([(12, 8.5), (15.5, 14), (16, 21)], ramp[0])
    c.dots([(19, 12), (18, 16), (20, 17), (13, 17), (12, 14)], ramp[1], True)
    c.stamp(9, 10, [".ww", "ww.", "w.."], w=ramp[4])
    for i, x in enumerate((8.5, 13, 17.5)):
        c.leg(x, 20, x - 0.5, d, i * 0.5, 0.95, 1.6)
    c.ball(7, 17, 3.9, 4, d)
    c.limb([(5.5, 14.5), (2.8, 11.5), (3, 7)], 1.8, 0.8, h)
    c.limb([(4, 17.5), (1.6, 15.5)], 1, 0.7, h)
    c.eye(5, 15)
    c.line([(4, 20), (7, 19.7)], INK)

PENGUIN = "34406e"
def penguin(c, p):
    sway = math.sin(p.angle) if p.walks else 0
    for x, shift in ((9, 0.0), (14, 0.5)):
        c.leg(x, 20, x, "ffa62e", shift, 1.1, 1.3, 2)
    c.plate([(16, 18), (20.5, 21), (15, 21.5)], PENGUIN)
    c.ball(12, 15.5, 6.4, 6.6, PENGUIN)
    c.ball(9.8, 16.8, 4.5, 5, "fff8f0", edge=False)
    c.limb([(15.5, 12.5), (18.5 + abs(sway), 17 - 2 * p.ready)], 1.7, 1.2, tones(PENGUIN)[3])
    c.ball(10.5, 7.5, 5.4, 4.9, PENGUIN)
    c.ball(7.8, 8.7, 3.3, 3.1, "fff8f0", edge=False)
    c.plate([(5.5, 8), (1, 10), (5.5, 11.5)], "ffa62e")
    c.spikes(11, 4.5, 0, 4, 95, 40, 2, 1, "ffe650")
    c.plate([(6.2, 12.3), (15.5, 11), (16, 13.4), (7, 14.4)], "e63c50")  # une echarpe
    c.plate([(14, 12), (18 + sway, 11), (18, 14)], "e63c50")
    c.eye(7, 6)
    c.dots([(9, 10)], PINK, True)

def penguin_slide(c, p):
    beat = math.sin(p.angle)
    c.plate([(18, 17), (22.5, 15), (22.5, 19)], "ffa62e")
    c.ball(13, 18, 8, 4.4, PENGUIN)
    c.ball(11, 20.3, 7, 2.3, "fff8f0", edge=False)
    c.limb([(14, 16), (19, 12 + beat)], 1.6, 1.1, tones(PENGUIN)[3])
    c.ball(7, 14.5, 4.9, 4.3, PENGUIN)
    c.ball(5, 15.8, 3.2, 2.6, "fff8f0", edge=False)
    c.plate([(3.5, 14.5), (0.5, 16.5), (3.5, 18)], "ffa62e")
    c.plate([(10, 11), (12.5, 13), (11, 19), (9.5, 18)], "e63c50")
    c.plate([(11, 11.5), (17, 9 + beat), (16.5, 12 + beat)], "e63c50")
    c.eye(4, 13)

def boar(c, p, b="87644f", m="503a3c", look="plain"):
    s = "e6969b"
    ramp = tones(b)
    for x, shift in ((9, 0.5), (18.5, 0.0)):
        c.leg(x, 18, x, ramp[0], shift, 1.4)
    c.limb([(20, 14), (22, 11)], 0.8, 0.6, m)
    c.spikes(14.5, 15, 4.5, 9.5, 140, 25, 8, 1.7, m)
    c.ball(14.5, 15.8, 7.4, 5.4, b)
    c.dots([(13, 14), (14, 15), (17, 13), (18, 16), (19, 15), (15, 18), (16, 18)], ramp[1], True)
    c.leg(11.5, 19, 11, b, 0.0, 1.5)
    c.leg(17, 19, 16.5, b, 0.5, 1.5)
    c.plate([(9, 11), (11.5, 6.5), (13, 11.5)], b)
    c.ball(8, 14.5, 5.2, 4.8, b)
    c.limb([(5, 16), (3, 16.7)], 2.8, 2.4, b, edge=False)
    c.ball(2.8, 16.5, 1.8, 2.3, s)
    c.stamp(2, 16, ["k", "k"])
    c.limb([(5.8, 19), (4.2, 18), (4, 14.8)], 1, 0.6, "fff8e8")
    c.eye(6, 11, iris="ffdc64")
    if look == "armour":
        c.plate([(4.5, 12), (6, 8.5), (11, 8), (12, 11), (8, 11)], "a0a5b9")
        c.plate([(10, 9.5), (19, 9), (21, 14), (17, 15.5), (11, 14)], "a0a5b9")
        c.dots([(12, 11), (15, 10), (18, 11), (16, 13)], "dc3c46", True)

# --- Ils volent ---
def bee(c, p, y="ffcd28"):
    for side, x in ((0, 15.5), (1, 12)):
        top = 5.5 - 2.6 * p.wing + side
        c.ball(x + 1.5, top + 2, 3 + (p.wing < 0), 4 - 1.3 * (p.wing < 0), "d2f0ff" if side else "a0c8e6")
    c.plate([(20, 14.5), (23, 16), (20, 17.5)], "503246")
    c.ball(14, 16, 7.2, 5, y)
    for x in (13, 17.5):
        for i in range(2):
            c.line([(x + i, 10.8), (x + 0.8 + i, 16), (x + i, 21)], "46324f")
    for place in list(c.pixels):  # les rayures ne depassent pas du corps
        i, j = place
        cx, cy = c.at(14, 16)
        if c.pixels[place] == rgb("46324f") and ((i + 0.5 - cx) / 7.2) ** 2 + ((j + 0.5 - cy) / 5) ** 2 > 1:
            del c.pixels[place]
    c.ball(7, 15.5, 4.3, 4.2, y)
    c.line([(6, 11), (4, 8.5)], "46324f")
    c.line([(8, 11), (8, 8)], "46324f")
    c.eye(4, 13)
    c.dots([(7, 17), (8, 17)], "ff965a", True)
    for x in (10, 14):
        c.line([(x, 20.5), (x + 0.5, 21.8)], "46324f")

def bat(c, p, b="8c5ac8", r="ff5a5a"):
    ramp = tones(b)
    lift = 1 + 4.5 * p.wing
    for side in (-1, 1):
        x = lambda d: 12 + side * d
        c.plate([(x(3), 13), (x(6), 11 - lift), (x(11), 12.5 - lift), (x(10.5), 17 - lift * 0.55), (x(8.3), 15.8 - lift * 0.4),
                 (x(7), 18.5 - lift * 0.2), (x(5), 16.8), (x(3), 19)], ramp[1])
        c.line([(x(3), 14), (x(6), 11.5 - lift)], b)
        c.line([(x(6), 12 - lift), (x(7), 17 - lift * 0.3)], b)
        c.plate([(x(1.2), 11), (x(4.2), 6), (x(5), 12)], b)
        c.dots([(math.floor(x(3.3)), 9)], PINK, True)
    c.ball(12, 15.5, 4.9, 5.2, b)
    c.ball(12, 18, 3, 2.3, ramp[3], edge=False)
    if p.shut:
        c.stamp(8, 14, ["kkk.kkk"])
    else:
        c.stamp(8, 13, ["kk...kk", "rrk.krr", "rwk.kwr"], r=r)
    c.stamp(10, 17, ["kkkk", "w..w"])

def owl(c, p):
    w, g = "fff8f0", "a0aac8"
    lift = 5.5 * p.wing
    for side in (-1, 1):
        x = lambda d: 12 + side * d
        c.plate([(x(4), 12), (x(8), 11 - lift), (x(11.5), 13 - lift), (x(10), 17 - lift * 0.6), (x(7), 18.5 - lift * 0.3), (x(4), 18)], g)
        c.plate([(x(4), 11.5), (x(8), 10.5 - lift), (x(10), 12 - lift), (x(7), 15 - lift * 0.5), (x(4), 16)], w)
    for x in (10, 14):
        c.line([(x, 20), (x, 21.8)], "f08c32")
    c.ball(12, 17, 5.2, 4.8, w)
    c.dots([(9, 18), (12, 19), (15, 18), (10, 20), (14, 20)], g, True)
    c.plate([(6, 10), (5.5, 4.5), (10, 7.5)], g)
    c.plate([(18, 10), (18.5, 4.5), (14, 7.5)], g)
    c.ball(12, 11.5, 6.4, 4.9, w)
    if p.shut:
        c.stamp(7, 11, ["kkkk..kkkk"])
    else:
        c.stamp(7, 9, ["kk......kk", "ykkk..kkky", "ykky..ykky", "ykky..ykky", ".yy....yy."], y="ffd23c")
    c.stamp(11, 12, ["oo", "oo", "oo"], o="f08c32")

def drone(c, p, m="f0b43c", b="c8d2e6", r="ff4646"):
    ramp = tones(m)
    for x in (5.5, 18.5):
        wide = 1.2 + 3.6 * abs(math.cos(p.angle * 1.5 + 0.2))
        c.line([(x, 13), (x, 9)], "6e6478")
        c.ball(x, 8.3, max(1.5, wide), 1.1, b)
    c.limb([(5.5, 13), (18.5, 13)], 1.3, 1.3, "6e6478")
    for side in (-1, 1):
        c.line([(12 + side * 4, 19), (12 + side * 6, 21.8)], "6e6478")
        c.line([(12 + side * 5, 22), (12 + side * 7.5, 22)], "6e6478")
    c.plate([(6, 12), (8, 10), (16, 10), (18, 12), (18, 18), (16, 20.5), (8, 20.5), (6, 18)], m)
    c.line([(15, 11), (15, 19)], ramp[1])
    for i in range(3):
        c.stamp(13 + 2 * i, 18, ["k"])
    c.ball(10, 15, 3.6, 3.5, "46415a")
    if p.shut:
        c.stamp(8, 15, ["rrrr"], r=r)
    else:
        c.stamp(7, 12, ["..kk..", "kk.rr.", ".rrww.", ".rrrr.", "..rr.."], r=r)
    c.stamp(17, 13, ["r"] if math.cos(p.angle) > 0 else ["w"], r=r)

def ufo(c, p):
    m, g = "aab4cd", "78d25a"
    c.ball(12, 11, 6.3, 6.5, "96dcff")
    c.ball(12, 12.5, 4.2, 4.2, g)
    c.line([(10, 8), (9, 6.5)], g)
    c.line([(14, 8), (15, 6.5)], g)
    if p.shut:
        c.stamp(8, 11, ["kkk.kkk"])
    else:
        c.stamp(8, 10, ["k.....k", "kkk.kkk", ".kw.kw."])
    c.stamp(7, 7, [".w", "w.", "w."])
    c.ball(12, 18.5, 5.5, 3.5, "6e7896")
    if p.wing < 0:
        c.ball(12, 21, 3, 1.2, "ffe650", edge=False)
    c.ball(12, 17, 10.4, 3.1, m)
    c.line([(4, 15.4), (9, 14.7)], WHITE)
    lit = round(p.angle / (math.pi / 3))
    for i, x in enumerate((4, 8, 12, 16, 19)):
        c.stamp(x, 17, ["l"], l=("ffe650", "ff5a78", "ffffff")[(i + lit) % 3])

def butterfly(c, p, w="ff82d2", y="fff08c", b="8cc8ff"):
    spread = 0.8 + 0.24 * p.wing
    for side in (-1, 1):
        x = lambda d: 12 + side * d * spread
        c.ball(x(6), 18, 3.8 * spread, 3.7, b)
        c.ball(x(6.5), 11.5, 5 * spread, 5, w)
        c.ball(x(6.5), 11.5, 2.6 * spread, 2.5, y, edge=False)
        c.dots([(math.floor(x(6.5)), 11)], "eb3c8c", True)
        c.dots([(math.floor(x(6)), 18)], WHITE, True)
        c.line([(12 + side, 8.5), (12 + side * 3, 4.5)], "78466e")
        c.dots([(math.floor(12 + side * 3.4), 4)], y)
    c.limb([(12, 14), (12, 20.5)], 1.7, 1, "a05a96")
    c.ball(12, 11, 3.2, 3.2, "a05a96")
    c.eye(9, 9)
    c.eye(12, 9)

def fish(c, p, o="ff8c3c"):
    sway = 1.6 * math.sin(p.angle)
    c.plate([(18, 15.5), (22.5, 10.5 + sway), (21.5, 15.5 + sway * 0.5), (22.5, 20.5 + sway), (18, 17)], o)
    c.plate([(9, 11), (12, 6.5), (17, 9), (17, 12)], tones(o)[1])
    c.plate([(11, 19), (15, 19), (15, 22.5)], tones(o)[1])
    c.ball(11.5, 15.5, 8.4, 5.6, o)
    for x in (9.5, 15.5):
        for i in range(2):
            top = 5 * math.sqrt(max(0, 1 - ((x + i - 11.5) / 8.4) ** 2))
            c.line([(x + i, 15.5 - top), (x + 0.8 + i, 15.5), (x + i, 15.5 + top - 0.6)], WHITE)
        c.line([(x + 2, 11.5), (x + 2.8, 15.5), (x + 2, 19.3)], INK)
    c.plate([(12, 15), (15.5, 15.5 + sway * 0.6), (13, 18.5)], tones(o)[3])
    c.eye(5, 12, "big")
    c.line([(3.3, 18), (6.5, 17.5)], INK)
    c.dots([(4, 18)], WHITE)

def dragon(c, p, r="b43246", y="ff8c46"):
    lift = 6 * p.wing
    ramp = tones(r)
    wing = lambda x: [(x, 15), (x + 2, 9.5 - lift), (x + 8, 9 - lift), (x + 6.5, 13 - lift * 0.5), (x + 7, 16 - lift * 0.3), (x + 3.5, 16.5)]
    c.plate(wing(12), tones(y)[1])
    c.limb([(17, 17), (20, 19), (22, 16)], 1.8, 0.7, r)
    c.plate([(20.5, 16), (22, 12.5), (23, 17)], y)
    for x in (12, 16):
        c.limb([(x, 19), (x - 0.5, 21.5)], 1.2, 0.9, ramp[1])
    c.ball(14, 17, 5.2, 4, r)
    c.ball(12.5, 18.6, 3.8, 2.2, "ffd282", edge=False)
    c.plate(wing(13), y)
    c.line([(13.5, 14.5), (15.2, 10 - lift)], ramp[0])
    c.line([(15.5, 10 - lift), (18.5, 14 - lift * 0.5)], tones(y)[1])
    c.limb([(11, 7), (13.5, 4)], 1.2, 0.6, "ffe6b4")
    c.limb([(8.5, 7), (10, 3.5)], 1.1, 0.6, "ffe6b4")
    c.ball(8.5, 10.8, 4.8, 4.2, r)
    c.limb([(6, 12.3), (3, 13)], 2.6, 1.9, r, edge=False)
    c.dots([(2, 12)], INK)
    c.line([(1.8, 14.4), (6.5, 14.4)], INK)
    c.dots([(3, 15), (5, 15)], WHITE)
    c.eye(6, 8, iris="ffe650")

def parrot(c, p, r="eb3c46", b="3282e6", y="ffcd3c", g="46b45a"):
    lift = 6 * p.wing
    c.plate([(17, 16), (22.5, 18), (22, 21.5), (16, 19)], g)
    c.plate([(17, 15.5), (22.8, 15), (22.5, 18), (17, 18)], b)
    c.ball(13, 15.8, 6.2, 4.9, r)
    c.ball(11, 18, 4, 2.4, tones(r)[3], edge=False)
    for x in (11, 14):
        c.line([(x, 20), (x + 0.5, 21.8)], "78788c")
    c.plate([(11, 14), (13, 10 - lift), (21, 9 - lift), (20, 13 - lift * 0.6), (15, 17.5)], b)
    c.plate([(11, 14), (12.8, 11 - lift * 0.9), (17, 10.5 - lift * 0.8), (15, 15)], y)
    c.plate([(10.8, 14.5), (12.5, 12 - lift * 0.6), (15, 12.5 - lift * 0.4), (13.5, 15.5)], r)
    c.spikes(10, 7.5, 1.5, 6, 85, 25, 3, 1.2, y)
    c.ball(8.5, 10.3, 5, 4.6, r)
    c.ball(6.3, 10.5, 2.7, 2.6, "fff8f0", edge=False)
    c.limb([(4, 10.8), (2.3, 11.8), (2.8, 14)], 1.9, 0.8, "46415a")
    c.eye(5, 8)

def gull(c, p):
    w, g = "fffaf0", "a0b4d2"
    lift = 6.5 * p.wing
    c.plate([(18, 15), (22.8, 14), (22, 18.5), (17, 18)], w)
    c.dots([(21, 14), (21, 16), (21, 17)], INK, True)
    c.plate([(9, 13), (6.5, 8 - lift * 0.8), (12, 10 - lift * 0.6), (14, 14)], tones(g)[1])
    for x in (12, 15):
        c.line([(x, 19), (x + 1, 21.8)], "ffa02e")
    c.ball(13, 16.3, 6.8, 4.4, w)
    c.plate([(10, 15), (13, 10 - lift), (20.5, 8 - lift), (20, 12 - lift * 0.7), (16, 17)], g)
    c.plate([(18, 9.5 - lift * 0.97), (21.5, 7 - lift), (20.5, 11.5 - lift * 0.8)], "46415a")
    c.ball(7.8, 11.3, 4.6, 4.3, w)
    c.limb([(4, 12), (1.8, 13)], 1.7, 1, "ffa02e")
    c.dots([(2, 14)], "dc3c32")
    c.eye(5, 9)

# Marche, pique, saute, crache, charge, vole.
fly = lambda animal, **colors: beast(animal, True, **colors)
WORLDS = {
    "meadow": [beast(slime), beast(hedgehog), beast(frog), beast(plant), beast(beetle), fly(bee)],
    "cave": [beast(salamander), beast(hedgehog, b="dc5a32", f="8c7882", tip="ffe664", look="flame"),
             beast(frog, g="c85a46", y="ffc83c", look="lava"), beast(plant, r="f07832", y="ffd23c", look="thorns"),
             beast(beetle, b="d25a3c", h="ffc878", d="503c46"), fly(bat)],
    "desert": [beast(scorpion), beast(hedgehog, b="c89650", f="ffe6be", tip="fff5dc"), beast(jerboa),
               beast(plant, r="ff78a0", g="50b478", y="fff0c8", look="thorns"), beast(beetle, b="3ca0aa", h="ffe08c"), fly(bee)],
    "ice": [beast(seal), beast(hedgehog, b="78bef5", f="f0f5ff", tip="ffffff", look="crystal"), beast(hare),
            beast(plant, r="6eaaf0", g="78bec8", y="ffe08c", look="crystal"), beast(penguin), fly(owl)],
    "haunted": [beast(spider), beast(hedgehog, b="78649b", f="c8d2b4", tip="d2ff96"), beast(cat),
                beast(plant, r="f08c32", g="7d9646", y="ffe650", look="pumpkin"), beast(boar), fly(bat)],
    "clouds": [beast(sheep), beast(hedgehog, b="ffd24b", f="e6ebff", tip="ffffff", look="iron"), beast(chick),
               beast(plant, r="78a0f0", g="5abe82", y="fffaf5", look="petals"), beast(beetle, b="78b4f0", h="ffffff"), fly(bee)],
    "factory": [beast(mouse), beast(hedgehog, b="a0aac3", f="ffaa46", tip="ffffff", look="iron"),
                beast(frog, g="aab4c8", y="ffb432", look="robot"), beast(plant, r="c86446", g="8291aa", y="ffc83c", look="robot"),
                beast(beetle, b="f0963c", h="d7dceb", d="6e7896"), fly(drone)],
    "space": [beast(alien), beast(hedgehog, b="a0a0d7", f="96e6be", tip="82ffe6", look="crystal"),
              beast(frog, g="aa78e6", y="aaffd2"), beast(plant, r="46c8be", g="a078dc", y="ff96dc", look="tentacles"),
              beast(beetle, b="5ac896", h="d2ffe6", d="6e6496"), fly(ufo)],
    "candy": [beast(gummy), beast(hedgehog, b="f578b4", f="fff0d2", tip="fff582"), beast(hare, g="965a37", s="ff96b4", tail="fff0dc"),
              beast(plant, r="f05a96", g="64d2a0", y="ffe696", look="swirl"),
              beast(beetle, b="ff8cbe", h="fff0dc", d="8c5046"), fly(butterfly)],
    "ocean": [beast(crab), beast(urchin), beast(frog), beast(plant, r="f0648c", g="3caa96", y="ffbe96", look="tentacles"), beast(beetle), fly(fish)],
    "neon": [beast(mouse, m="3cd2e6", y="ff5ac8", r="ffff64"), beast(hedgehog, b="d746b4", f="64f0f0", tip="ffff82", look="iron"),
             beast(frog, g="ff5ac8", y="64f0f0", look="robot"), beast(plant, r="32c8dc", g="d246aa", y="ffff64", look="robot"),
             beast(beetle, b="9b5af0", h="64ffff", d="d246aa"), fly(drone, m="ff5ac8", b="64f0f0", r="ffff64")],
    "castle": [beast(rat), beast(hedgehog, b="6e6e87", f="d26450", tip="e1e6f0", look="iron"),
               beast(frog, g="b43c46", y="ffb45a", look="lava"), beast(plant, r="96325f", g="6e8246", y="ff7850", look="thorns"),
               beast(boar, b="5f556e", m="b42d37", look="armour"), fly(dragon)],
    "island": [beast(crab, r="4696f0"), beast(urchin, v="5a4baf"), beast(frog, g="50be5a", y="ffe678"),
               beast(plant, r="f06446", g="3cb478", y="ffd250", look="petals"), beast(boar, b="b9734f", m="6e3c32"), fly(parrot)],
    "pirate": [beast(skeleton), beast(hedgehog, b="50a0a5", f="fff0c8", tip="d2fff5"), beast(cat, f="46465f"),
               beast(plant, r="9150c8", g="50aa50", y="ffd250", look="thorns"), beast(rat, g="9b8c82", bandana="dc323c"), fly(gull)],
}

def seed(c, p):
    """La graine qu'elle crache."""
    c.ball(12, 12, 3.4, 3.2, "a0dc3c")
    c.stamp(10, 10, ["w"])
    c.plate([(14, 10), (17, 8.5), (16, 11.5)], "5faa32")

rows = [sum(world, []) for world in WORLDS.values()]
rows.append([draw(seed, pose())] + [draw(penguin_slide, pose(angle=angle)) for angle in (math.pi / 2, -math.pi / 2)])
# Une marge transparente d'un pixel entoure chaque case.
assert all(len(row) == 6 * COUNT for row in rows[:-1])
CELL = SIDE + 2
sheet = Image.new("RGBA", (CELL * 6 * COUNT, CELL * len(rows)))
for y, row in enumerate(rows):
    for x, frame in enumerate(row):
        sheet.paste(frame, (CELL * x + 1, CELL * y + 1))
sheet.save("assets/foes.png")
# La gelee de l'ecran-titre, qui regarde a droite : deux pas, puis ecrasee.
hop = WORLDS["meadow"][0]
sheet = Image.new("RGBA", (3 * CELL, CELL))
for i, image in enumerate((hop[0], hop[1], hop[-1])):
    sheet.paste(ImageOps.mirror(image), (CELL * i + 1, 1))
sheet.save("assets/slime.png")

# rover.png : le rover perdu sur la lune. Ses images : voir `rover` dans
# src/art.rs. Lui aussi regarde a gauche.
METAL, SHADE, DARK = rgb("e1e8f2"), rgb("9aa5c3"), rgb("555d80")
GOLD, GOLD_LIGHT, GOLD_DARK = rgb("f0b43c"), rgb("ffe08c"), rgb("b06e2d")
PANEL, PANEL_DARK, SHINE = rgb("3c6ed2"), rgb("28468c"), rgb("a0d2ff")
RED, RED_DARK, BRIGHT, SMOKE = rgb("ff3c46"), rgb("96142d"), rgb("ffd2be"), rgb("8c8c9b")
SPARK = rgb("ffe65a")
SEA, LAND = rgb("46a0ff"), rgb("64c864")

def bubble(draw, alert, step):
    """Ce qu'il pense : la Terre ne repond plus, ou il a vu quelqu'un."""
    draw.rounded_rectangle((13, 0, 26, 12), 4, WHITE, INK)
    draw.point([(12, 13), (13, 13)], INK)
    if alert:
        draw.rectangle((19, 3 - step % 2, 20, 7), RED)
        draw.rectangle((19, 9, 20, 10), RED)
    else:
        draw.ellipse((16, 2, 23, 9), SEA, INK)
        turn = step // 2 % 4  # la Terre tourne
        for x, y in ((18, 4), (19, 4), (18, 5), (21, 6), (20, 7), (21, 7)):
            draw.point((17 + (x - 17 + turn) % 6, y), LAND)
        draw.line((16, 10, 23, 1), RED)

def wheel(draw, x, y, turn):
    """Une roue et ses rayons, qui tournent."""
    draw.ellipse((x - 3, y - 3, x + 3, y + 3), DARK, INK)
    draw.arc((x - 2, y - 2, x + 2, y + 2), 200, 290, rgb("7882a5"))
    a = turn * math.pi / 8
    for side in (-1, 1):
        draw.point((round(x + side * 1.8 * math.cos(a)), round(y - side * 1.8 * math.sin(a))), METAL)
        draw.point((round(x + side * math.cos(a)), round(y - side * math.sin(a))), METAL)
        draw.point((round(x + side * 1.8 * math.sin(a)), round(y + side * 1.8 * math.cos(a))), INK)
    draw.point((x, y), WHITE)

def smoke(draw, x, base, step, count=3):
    """Une fumee qui monte et s'etale."""
    for i in range(count):
        age = (step / 8 + i / count) % 1
        r = 1 + round(age * 1.5)
        cx, cy = x + round(math.sin(age * 6 + i) * 2), base - round(age * 13)
        draw.ellipse((cx - r, cy - r, cx + r, cy + r), SMOKE if age > 0.4 else rgb("5f5f6e"))
        draw.point((cx - 1, cy - r), rgb("bebecd"))

def head(draw, x, y, look):
    """Sa camera, un gros oeil. `look` : ouvert, mi-clos, ferme, fache, sonne."""
    draw.rounded_rectangle((x, y, x + 10, y + 8), 2, METAL, INK)
    draw.line((x + 2, y + 1, x + 8, y + 1), WHITE)
    draw.line((x + 2, y + 7, x + 9, y + 7), SHADE)
    draw.rectangle((x + 8, y + 3, x + 9, y + 6), SHADE)
    draw.point((x + 9, y + 4), DARK)
    lens = (x + 1, y + 1, x + 7, y + 7)
    if look == "sonne":
        draw.ellipse(lens, DARK, INK)
        for i in range(3):
            draw.point([(x + 3 + i, y + 3 + i), (x + 5 - i, y + 3 + i)], WHITE)
        return
    draw.ellipse(lens, RED_DARK, INK)
    draw.rectangle((x + 3, y + 3, x + 5, y + 5), RED)
    draw.point((x + 3, y + 3), WHITE)
    if look == "charge":
        draw.rectangle((x + 3, y + 3, x + 5, y + 5), BRIGHT)
    if look in ("fache", "charge"):  # la paupiere penche vers l'avant
        draw.line((x + 1, y + 3, x + 7, y + 1), INK)
        draw.line((x + 2, y + 1, x + 5, y + 1), METAL)
    if look == "mi-clos":
        draw.rectangle((x + 3, y + 4, x + 5, y + 6), RED)
        draw.point((x + 3, y + 4), WHITE)
        draw.rectangle((x + 2, y + 2, x + 6, y + 3), METAL)
    if look == "ferme":
        draw.rectangle((x + 2, y + 2, x + 6, y + 6), METAL)
        draw.line((x + 2, y + 5, x + 6, y + 5), INK)

def rover(step=0, look="ouvert", alert=False, talk=True, back=0, hurt=False, flash=False, charge=0, sparks=0):
    """`step` : un demi-tour de roue en huit images."""
    img = Image.new("RGBA", (28, 40))
    draw = ImageDraw.Draw(img)
    if hurt:
        smoke(draw, 19, 19, step, 2 if talk else 3)
    if talk:
        bubble(draw, alert, step)
    x, y = back, (0, 0, 1, 1)[step % 4]  # le corps rebondit
    late = (0, 1, 1, 0)[step % 4]  # la tete suit un peu apres
    # L'antenne qui cherche la Terre, puis cassee.
    if hurt:
        draw.line([(23 + x, 22 + y), (24 + x, 19 + y), (26 + x, 20 + y), (26 + x, 22 + y)], SHADE)
        draw.point((26 + x, 23 + y), RED if step % 4 < 2 else DARK)
    else:
        lean = round(1.4 * math.sin(step * math.pi / 4))
        draw.line((22 + x, 22 + y, 22 + x + lean, 17 + y), INK, 3)
        draw.line((22 + x, 22 + y, 22 + x + lean, 17 + y), SHADE)
        draw.polygon([(18 + x + lean, 14 + y), (25 + x + lean, 14 + y), (23 + x + lean, 18 + y), (20 + x + lean, 18 + y)], METAL, INK)
        draw.line((20 + x + lean, 15 + y, 21 + x + lean, 16 + y), WHITE)
        draw.point((23 + x + lean, 16 + y), SHADE)
    # Les bras des roues.
    for a, b in (((8, 31), (5, 36)), ((8, 31), (14, 36)), ((20, 31), (14, 36)), ((20, 31), (23, 36))):
        draw.line((a[0], a[1] + y, *b), INK, 3)
        draw.line((a[0], a[1] + y, *b), SHADE)
    # Le cou, en accordeon.
    low = late + (3 if hurt else 0)
    draw.rectangle((6 + x, 20 + low, 9 + x, 26 + y), DARK, INK)
    for row in range(22 + low, 26 + y, 2):
        draw.line((7 + x, row, 8 + x, row), SHADE)
    # Le corps, dans sa feuille d'or froissee.
    draw.rounded_rectangle((3 + x, 24 + y, 25 + x, 32 + y), 2, GOLD, INK)
    draw.line((5 + x, 25 + y, 23 + x, 25 + y), GOLD_LIGHT)
    draw.rectangle((4 + x, 30 + y, 24 + x, 31 + y), GOLD_DARK)
    for i in range(5, 23, 5):
        draw.line((i + x, 29 + y, i + 2 + x, 27 + y), GOLD_LIGHT)
        draw.line((i + 1 + x, 29 + y, i + 3 + x, 27 + y), GOLD_DARK)
    draw.rectangle((19 + x, 27 + y, 22 + x, 29 + y), WHITE)  # un petit drapeau, rouge comme les notres
    draw.rectangle((21 + x, 27 + y, 22 + x, 29 + y), RED)
    # Le panneau solaire, ou passe un reflet.
    draw.polygon([(12 + x, 20 + y), (27, 20 + y), (26, 24 + y), (11 + x, 24 + y)], PANEL, INK)
    for column in range(15, 27, 4):
        draw.line((column + x, 21 + y, column + x, 23 + y), PANEL_DARK)
    shine = 12 + step * 2
    for i in range(3):
        place = (shine + x + 2 - i, 21 + y + i)
        if 13 + x <= place[0] <= 25:
            draw.point(place, SHINE)
    if hurt:
        draw.line([(17 + x, 20 + y), (19 + x, 22 + y), (18 + x, 23 + y), (20 + x, 24 + y)], INK)
        draw.point([(22 + x, 21 + y), (23 + x, 22 + y), (22 + x, 22 + y)], INK)
        draw.line([(12 + x, 25 + y), (14 + x, 27 + y), (12 + x, 29 + y), (15 + x, 31 + y)], INK)
        draw.point([(13 + x, 26 + y), (13 + x, 29 + y)], GOLD_DARK)
    head(draw, 1 + x, 13 + low, look)
    # Le petit canon de l'avant, qui se charge.
    draw.rectangle((max(0, 1 + x), 28 + y, 6 + x, 31 + y), DARK, INK)
    draw.line((2 + x, 29 + y, 5 + x, 29 + y), SHADE)
    if charge:
        r = (charge + 1) // 2
        draw.ellipse((1 + x - r, 29 + y - r, 2 + x + r, 30 + y + r), RED)
        draw.rectangle((1 + x, 29 + y, 2 + x, 30 + y), WHITE if charge % 2 else BRIGHT)
    if flash:
        draw.polygon([(0, 24), (2, 28), (4, 29), (2, 31), (0, 35)], RED)
        draw.polygon([(0, 27), (3, 29), (0, 32)], WHITE)
    for middle in (5, 14, 23):
        wheel(draw, middle, 36, step)
    for i in range(sparks):
        px, py = [(2, 11), (13, 12), (25, 16), (1, 24), (16, 17), (25, 29)][(i * 2 + step) % 6]
        draw.line((px - 1, py, px + 1, py), SPARK)
        draw.line((px, py - 1, px, py + 1), SPARK)
        draw.point((px, py), WHITE)
    return img

def wreck():
    img = Image.new("RGBA", (28, 40))
    draw = ImageDraw.Draw(img)
    smoke(draw, 17, 28, 3)
    draw.polygon([(8, 30), (24, 27), (26, 36), (9, 38)], GOLD, INK)
    draw.line((10, 31, 23, 28), GOLD_LIGHT)
    draw.line((11, 36, 24, 34), GOLD_DARK, 2)
    draw.line([(15, 30), (17, 32), (15, 34), (18, 36)], INK)
    draw.polygon([(13, 25), (26, 22), (27, 25), (14, 28)], PANEL, INK)
    draw.line((18, 24, 19, 27), PANEL_DARK)
    draw.line((22, 23, 23, 26), INK)
    head(draw, 0, 31, "sonne")
    wheel(draw, 14, 36, 1)
    wheel(draw, 24, 36, 3)
    return img

def laser():
    img = Image.new("RGBA", (28, 40))
    draw = ImageDraw.Draw(img)
    draw.rounded_rectangle((6, 17, 21, 22), 2, RED[:3] + (90,))
    draw.rounded_rectangle((7, 18, 20, 21), 1, RED)
    draw.rectangle((8, 19, 18, 20), BRIGHT)
    draw.line((8, 19, 15, 19), WHITE)
    return img

# Meme ordre que `rover` dans src/art.rs.
ROLL = ["ouvert"] * 6 + ["mi-clos", "ferme"]
def aims(**more):
    return [rover(look="charge" if i % 2 else "fache", alert=True, charge=i + 1, step=i % 2, **more) for i in range(4)]
looks = ([rover(i, ROLL[i]) for i in range(8)] + aims() + [rover(look="fache", alert=True, back=1, flash=True), wreck()]
         + [rover(i, "mi-clos", hurt=True, talk=False) for i in range(8)] + aims(hurt=True)
         + [rover(look="fache", hurt=True, alert=True, back=1, flash=True)]
         + [rover(i * 2, "sonne", hurt=True, talk=False, sparks=2 + i % 2) for i in range(4)]
         + [laser()])
sheet = Image.new("RGBA", (30 * len(looks), 42))
for x, look in enumerate(looks):
    sheet.paste(look, (30 * x + 1, 1))
sheet.save("assets/rover.png")

# La tortue (voir shell.rs), sur une image plus grande : quatre pas, la carapace
# seule, deux images ou elle se reveille, quatre ou elle tourne, puis ecrasee.
SHELL = {"h": rgb("a5f078"), "l": rgb("5fd26e"), "s": rgb("2faa5f"), "d": rgb("157048"), "D": rgb("145548"),
         "c": rgb("fff5d2"), "C": rgb("e6b978"), "y": rgb("ffeb96"), "g": rgb("ffcd5f"), "G": rgb("e6963c"),
         "k": INK, "w": rgb("ffffff"), "u": rgb("ff8c82"), "m": rgb("a0503c")}
DOME = [
    ".....hhlll....",
    "...hhllllsss..",
    "..hldddddddds.",
    ".hldhhlllssddd",
    ".ldhhllllsssdd",
    "ddhlllllssssdD",
    "lldlllssssssdD",
    "lssdsssssssdsD",
    "sssddddddddssD",
]
RIM = ["cccccccccccccC", ".CCCCCCCCCCCC."]
HEAD = [
    "..yyyy..",
    ".yyyggg.",
    "yyyggggg",
    "ywkggggg",
    "gkkggggG",
    "gkkgguuG",
    "ggggggG.",
    ".mmggG..",
]
FOOT = ["gggG", "gggG", "yggG"]
SIZE = (24, 20)

def put(img, rows, x, y):
    for j, row in enumerate(rows):
        for i, c in enumerate(row):
            if c != ".":
                img.putpixel((x + i, y + j), SHELL[c])

def inked(img):
    """Le contour, comme pour les autres."""
    out = img.copy()
    full = lambda x, y: 0 <= x < SIZE[0] and 0 <= y < SIZE[1] and img.getpixel((x, y))[3]
    for y in range(SIZE[1]):
        for x in range(SIZE[0]):
            if not full(x, y) and any(full(x + i, y + j) for i, j in ((0, 1), (0, -1), (1, 0), (-1, 0))):
                out.putpixel((x, y), INK)
    return out

def turtle_walk(front, back, bob):
    """`front`, `back` : ou sont ses pattes, et si elles sont levees."""
    img = Image.new("RGBA", SIZE)
    put(img, ["ggG", ".gG"], 20, 14)
    for x, up in (front, back):
        put(img, FOOT[up:], x, 16)
    img = inked(img)
    body = Image.new("RGBA", SIZE)
    put(body, DOME + RIM, 8, 5 + bob)
    img.alpha_composite(inked(body))
    head = Image.new("RGBA", SIZE)
    put(head, HEAD, 1, 5 + bob)
    img.alpha_composite(inked(head))
    return img

def hull(dome=DOME, feet=0, eyes=False, shift=0):
    img = Image.new("RGBA", SIZE)
    for x in (5, 15) if feet else ():
        put(img, ["gggG", "yggG"], x + shift, 17)
    # Le trou d'ou sort sa tete.
    put(img, ["DDDDDDDDDDDD", ".DDDDDDDDDD."], 6 + shift, 17)
    if eyes:
        put(img, ["wk"], 7 + shift, 17)
        put(img, ["wk"], 10 + shift, 17)
    put(img, dome + RIM, 5 + shift, 6)
    return inked(img)

def spun(turn):
    """Les ecailles defilent autour de la carapace."""
    rows = []
    for y, row in enumerate(DOME):
        out = ""
        for x, c in enumerate(row):
            # Plus serrees sur les bords, comme sur une boule.
            angle = math.asin(max(-1, min(1, (x - 6.5) / 7.5))) * 16 / math.pi
            seam = y in (2, 8) or int(angle + 2 * turn + 32) % 8 == 0
            tone = "h" if x + 2 * y < 8 else "l" if x + y < 11 else "s"
            out += "." if c == "." else "d" if seam and y > 1 else tone
        rows.append(out)
    return rows

turtle = [turtle_walk((6, 0), (17, 0), 0), turtle_walk((8, 0), (15, 1), -1),
          turtle_walk((9, 0), (14, 0), 0), turtle_walk((8, 1), (15, 0), -1)]
turtle += [hull(), hull(feet=1, eyes=True, shift=1)]
turtle += [hull(spun(turn)) for turn in range(4)]
low = turtle[4].crop((0, 4, 24, 20)).resize((24, 7), Image.NEAREST)
turtle.append(Image.new("RGBA", SIZE))
turtle[-1].paste(low, (0, 13))

def cracked(img, x):
    """La meme, fissuree : elle a deja cogne un ennemi (voir src/shell.rs)."""
    img = img.copy()
    crack = [(0, 0), (1, 1), (0, 2), (1, 3), (2, 4), (1, 5), (0, 6), (1, 7), (3, 4), (4, 3), (-1, 3), (-2, 4)]
    for dx, dy in crack:
        place = (x + dx, 7 + dy)
        if img.getpixel(place)[3]:
            img.putpixel(place, INK)
            beside = (place[0] + 1, place[1])
            if (dx + 1, dy) not in crack and img.getpixel(beside)[:3] != INK[:3]:
                img.putpixel(beside, rgb("d2ffdc"))
    return img

turtle += [cracked(turtle[4], 11), cracked(turtle[5], 12)]
turtle += [cracked(turtle[6 + turn], 8 + 2 * turn) for turn in range(4)]
sheet = Image.new("RGBA", (26 * len(turtle), 22))
for x, image in enumerate(turtle):
    sheet.paste(image, (26 * x + 1, 1))
sheet.save("assets/turtle.png")
