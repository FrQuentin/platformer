"""Dessine Tentaclor, le calmar geant des abysses (pip install pillow) :
- assets/kraken.png : 40 images de 96x96, dans l'ordre de `pose` (src/boss.rs),
  avec a la fin celles que lui seul a : il a mal en pleine eau, il dirige ses
  tentacules, il gonfle et crache son encre, il est furieux ;
- assets/kraken_arm.png : un tentacule, en 48x104 : huit images ou il fouette,
  puis quatre ou il est coince, epuise.
Apres un changement, relancer aussi generate_achievements.py."""
import math
from PIL import Image, ImageDraw
from generate_bosses import INK, WHITE, eye, mix, outlined, relief, rgb

N = 96
SKIN, DARK, LIGHT = rgb("c8374f"), rgb("8f2347"), rgb("ee6a5e")
SPOT, CUP, GOLD = rgb("a52c4b"), rgb("ffd7b9"), rgb("ffd24b")
BEAK, THROAT, BRUISE = rgb("3c2846"), rgb("5a1432"), rgb("ff9ab4")

class Layers:
    def __init__(self, size=(N, N)):
        self.size, self.out = size, Image.new("RGBA", size)

    def add(self, paint):
        """Un morceau, avec son relief et son contour."""
        img = Image.new("RGBA", self.size)
        paint(ImageDraw.Draw(img))
        self.out.alpha_composite(outlined(relief(img)))

    def over(self, paint):
        """Des details, sans contour."""
        paint(ImageDraw.Draw(self.out))

def dot(d, x, y, r, color):
    d.ellipse((round(x - r), round(y - r), round(x + r), round(y + r)), color)

def limb(layers, points, big, small, color, cups=1):
    """Un tentacule le long de ces points, de plus en plus fin. `cups` : le
    cote de ses ventouses."""
    count = len(points)
    size = lambda i: big + (small - big) * (i / (count - 1)) ** 0.8
    def flesh(d):
        for i, (x, y) in enumerate(points):
            dot(d, x, y, size(i), color)
    layers.add(flesh)
    def suckers(d):
        gone = 0.0
        for i in range(1, count - 2):
            (x, y), (nx, ny) = points[i], points[i + 1]
            gone += math.hypot(nx - x, ny - y)
            if gone < 2.2 * max(size(i), 1.6):
                continue
            gone = 0.0
            long = math.hypot(nx - x, ny - y) or 1
            r = size(i)
            sx, sy = x - (ny - y) / long * r * 0.45 * cups, y + (nx - x) / long * r * 0.45 * cups
            dot(d, sx, sy, max(0, r * 0.3), CUP)
    layers.over(suckers)

def curve(start, end, bend, wave, turn, steps=26):
    """Des points de `start` a `end`, courbes puis ondulants."""
    (x0, y0), (x1, y1) = start, end
    long = math.hypot(x1 - x0, y1 - y0)
    side = ((y1 - y0) / long, -(x1 - x0) / long)
    out = []
    for i in range(steps):
        s = i / (steps - 1)
        off = bend * math.sin(math.pi * s) + wave * s * math.sin(turn - 5 * s)
        out.append((x0 + (x1 - x0) * s + side[0] * off, y0 + (y1 - y0) * s + side[1] * off))
    return out

def kraken(turn, mood="calme", jaw=0, slumped=False, tight=0.0, flung=False, wide=None, puff=0):
    """`turn` : l'ondulation, en radians ; `slumped` : affale sur le sol ;
    `tight` : les bras serres, quand il fonce ; `flung` : les bras jetes de
    tous les cotes, l'un d'eux tout meurtri ; `wide` : ou vont ses trois paires
    de bras, et de combien elles battent ; `puff` : gonfle d'encre."""
    layers = Layers()
    low = 36 if slumped else 0
    breath = round(math.sin(turn))
    y = low + (0 if slumped else breath)
    # Les bras de derriere, puis ceux de devant.
    order = [(-1, 21, 40), (1, 21, 40), (-1, 13, 27), (1, 13, 27), (-1, 5, 10), (1, 5, 10)]
    for k, (side, near, far) in enumerate(order):
        phase = turn + k * 1.1
        if slumped:
            # Etales par terre, le bout qui se releve.
            reach = (42, 34, 24)[k // 2]
            lift = (9, 5, 1)[k // 2] + 1.5 * math.sin(phase)
            points = [(48 + side * (near * 0.7 + (reach - near * 0.7) * s),
                       89 + 2 * math.sin(math.pi * s) - lift * s ** 4) for s in [i / 24 for i in range(25)]]
            limb(layers, points, 5, 2, DARK if k < 2 else SKIN, side)
            continue
        if flung:
            # Le bout se releve ; il ramene contre lui celui qu'on a frappe.
            sore = k == 3
            (ex, ey), bend = [((43, 50), 13), ((35, 77), 10), ((13, 90), 4)][k // 2]
            if sore:
                (ex, ey), bend = (27, 72), 13
            wave = 1.0 if sore else 2.5
            start = (48 + side * near * 0.75, 54 + y)
            end = (48 + side * ex + math.sin(phase), ey + 2 * math.cos(phase))
            limb(layers, curve(start, end, side * bend, wave, phase), 5.5, 3 if sore else 1.8, DARK if k < 2 else SKIN, side)
            if sore:
                tip = end
            continue
        if wide:
            ex, ey, beat = wide[k // 2]
            # Un cote monte pendant que l'autre descend.
            swing = beat * math.sin(turn + (math.pi if side > 0 else 0))
            start = (48 + side * near * 0.75, 54 + y)
            end = (48 + side * ex, ey + swing)
            limb(layers, curve(start, end, side * (12 if ey < 50 else 6), 3, phase), 5.5, 1.8, DARK if k < 2 else SKIN, side)
            continue
        spread = near * 0.75 + (far - near * 0.75) * (1 - tight)
        points = curve((48 + side * near * 0.75, 54 + y), (48 + side * spread, 90 - 3 * (k % 3) + 2 * math.cos(phase)),
                       -side * 5 * (1 - tight), 4.5, phase)
        limb(layers, points, 5.5, 1.8, DARK if k < 2 else SKIN, side)
    # Les deux nageoires, en haut du manteau.
    flap = 3 * math.sin(turn + 0.8)
    for side in (-1, 1):
        layers.add(lambda d: d.polygon([(48 + side * 4, 2 + y), (48 + side * 32, 17 + y + flap), (48 + side * 31, 21 + y + flap),
                                        (48 + side * 15, 28 + y)], DARK))
    # Le manteau, pointu, puis la tete.
    def mantle(d):
        for row in range(3, 47):
            s = (row - 3) / 43
            half = 23 * math.sin(math.pi / 2 * min(1, s * 1.25)) ** 0.75 - 3.5 * max(0, s - 0.75) * 4 * 0.5 + puff * math.sin(math.pi * s)
            d.line((round(48 - half), row + y, round(48 + half), row + y), SKIN)
    layers.add(mantle)
    layers.add(lambda d: d.rounded_rectangle((25 - puff // 2, 38 + y, 71 + puff // 2, 59 + y), 9, SKIN))
    def details(d):
        d.polygon([(36, 14 + y), (41, 9 + y), (38, 24 + y), (33, 30 + y)], LIGHT)
        for x, at, r in ((56, 14, 2), (62, 22, 3), (52, 24, 2), (58, 32, 2), (43, 31, 1), (65, 31, 1), (48, 13, 1)):
            dot(d, x, at + y, r, SPOT)
        # Une vieille cicatrice de harpon.
        d.line((46, 18 + y, 53, 28 + y), CUP)
        for i in (0, 1, 2):
            d.line((47 + 2 * i + 1, 19 + 3 * i + y, 45 + 2 * i, 21 + 3 * i + y), CUP)
        for x in (30, 31, 65, 66):
            d.line((x, 54 + y, x + 1, 54 + y), LIGHT)
    layers.over(details)
    if puff:  # l'encre se voit a travers sa peau
        def ink(d):
            for row in range(-6, 7):
                half = round((9 + puff) * math.sqrt(1 - (row / 7) ** 2))
                for x in range(48 - half, 49 + half):
                    if abs(x - 48) < half - 2 or (x + row) % 2:  # le bord se fond
                        d.point((x, 31 + row + y), rgb("6e2858"))
            dot(d, 43, 28 + y, 1, rgb("a05082"))
        layers.over(ink)
    # Ses gros yeux jaunes.
    for x, side in ((37, -1), (59, 1)):
        if flung:
            # Il serre les yeux : > <
            layers.add(lambda d: dot(d, x, 45 + y, 6, CUP))
            layers.over(lambda d: d.line([(x + side * 3, 41 + y), (x - side * 3, 45 + y), (x + side * 3, 49 + y)], INK, 2))
            continue
        if mood in ("sonne", "touche"):
            layers.add(lambda d: dot(d, x, 45 + y, 6, CUP))
            layers.over(lambda d: eye(d, x - 3, 42 + y, mood, size=7))
            continue
        angry = mood == "fache"
        layers.add(lambda d: dot(d, x, 45 + y, 7, rgb("ff5a3c") if angry else GOLD))
        def look(d):
            d.rectangle((x - 5, 44 + y, x + 3, 47 + y), INK)
            d.rectangle((x - 4, 43 + y, x + 2, 48 + y), INK)
            d.rectangle((x - 3, 44 + y, x - 2, 45 + y), WHITE)
            # La paupiere, en colere.
            drop = 4 if angry else 2
            inner, outer = x - side * 8, x + side * 8
            d.polygon([(outer, 36 + y), (inner, 36 + y), (inner, 39 + drop + y), (outer, 38 + y)], SKIN)
            d.line((inner, 40 + drop + y, outer, 38 + y), INK, 2)
        layers.over(look)
    # Le bec, au milieu des bras.
    if jaw:
        layers.add(lambda d: d.ellipse((41, 52 + y, 55, 54 + 2 * jaw + y), THROAT))
        layers.add(lambda d: d.polygon([(43, 52 + y), (53, 52 + y), (48, 57 + y)], BEAK))
        layers.over(lambda d: d.polygon([(45, 53 + 2 * jaw + y), (51, 53 + 2 * jaw + y), (48, 50 + 2 * jaw + y)], BEAK))
    elif mood in ("sonne", "touche"):
        layers.over(lambda d: d.line([(43, 55 + y), (45, 53 + y), (48, 55 + y), (51, 53 + y), (53, 55 + y)], INK))
    else:
        layers.over(lambda d: d.polygon([(45, 53 + y), (51, 53 + y), (48, 57 + y)], BEAK))
    if wide and jaw >= 7:  # l'encre jaillit de son bec
        def spit(d):
            dot(d, 48, 60 + y, 5, rgb("3c2864"))
            dot(d, 46, 58 + y, 1, rgb("a082e6"))
            for i in range(5):
                a = turn + i * 1.26
                dot(d, 48 + 12 * math.cos(a), 62 + y + 8 * math.sin(a), 2, rgb("3c2864"))
        layers.add(spit)
    if flung:
        def pain(d):
            tx, ty = map(round, tip)
            dot(d, tx, ty, 4, BRUISE)
            dot(d, tx, ty, 1 + round(math.sin(turn) > 0), WHITE)
        layers.over(pain)
    return layers.out

def arm(turn):
    """Il sort du sol et fouette l'eau."""
    layers = Layers((48, 104))
    points = []
    for i in range(60):
        s = i / 59
        x = 24 + 9 * s ** 1.3 * math.sin(turn - 3.4 * s) + 5 * max(0, s - 0.8) * 5 * math.cos(turn)
        points.append((x, 104 - 99 * s))
    limb(layers, points, 9, 2.4, SKIN, 1)
    return layers.out

def stuck(turn):
    """Coince, replie sur lui-meme : le haut de la bosse est tout meurtri."""
    layers = Layers((48, 104))
    puff = 0.8 * math.sin(turn)
    points = [(15, 104), (14.5, 92), (15, 80), (17, 70 - puff), (23, 63 - puff), (30, 66 - puff), (34, 74), (35, 84), (38, 92), (43, 95 + puff)]
    smooth = []
    for (x0, y0), (x1, y1) in zip(points, points[1:]):
        smooth += [(x0 + (x1 - x0) * i / 6, y0 + (y1 - y0) * i / 6) for i in range(6)]
    limb(layers, smooth, 8.5, 2.6, SKIN, 1)
    def pain(d):
        y = round(63 - puff)
        dot(d, 23, y - 1, 5, BRUISE)
        dot(d, 23, y - 1, 2, WHITE)
        d.line((18, y - 7, 15, y - 11), GOLD)
        d.line((23, y - 9, 23, y - 14), GOLD)
        d.line((28, y - 7, 31, y - 11), GOLD)
    layers.over(pain)
    return layers.out

TURN = 2 * math.pi
IMAGES = [kraken(TURN * i / 8) for i in range(8)]  # il flotte
IMAGES += [kraken(TURN * i / 4, "fache", 2 + i % 2, tight=0.5) for i in range(4)]  # il prend son elan
IMAGES += [kraken(TURN * i / 4, "fache", 4, tight=0.9) for i in range(4)]  # il fonce
IMAGES += [kraken(TURN * i / 4, "sonne", slumped=True) for i in range(4)]
IMAGES += [kraken(TURN * i / 2, "touche", 3, slumped=True) for i in range(2)]
IMAGES += [kraken(TURN * i / 2, "fache", 5) for i in range(2)]  # il crie, ou crache
IMAGES += [kraken(TURN * i / 4, "touche", 3 + i % 2, flung=True) for i in range(4)]  # il a mal, en pleine eau
IMAGES += [kraken(TURN * i / 4, "fache", wide=((41, 22, 13), (38, 66, 7), (9, 88, 2))) for i in range(4)]  # il dirige
IMAGES += [kraken(TURN * i / 2, "fache", tight=1.0, puff=5 + 2 * i) for i in range(2)]  # il gonfle
IMAGES += [kraken(TURN * i / 2 + 1, "fache", 7, wide=((43, 44, 3), (40, 74, 3), (18, 91, 2))) for i in range(2)]  # il crache
IMAGES += [kraken(TURN * i / 4, "fache", 5 + i % 2, wide=((42, 14 + 3 * (i % 2), 4), (43, 50, 5), (25, 88, 3))) for i in range(4)]  # furieux

def strip(path, frames):
    """Un pixel transparent autour de chaque image."""
    w, h = frames[0].size
    sheet = Image.new("RGBA", ((w + 2) * len(frames), h + 2))
    for i, frame in enumerate(frames):
        sheet.paste(frame, ((w + 2) * i + 1, 1))
    sheet.save(path)

if __name__ == "__main__":
    strip("assets/kraken.png", IMAGES)
    strip("assets/kraken_arm.png", [arm(TURN * i / 8) for i in range(8)] + [stuck(TURN * i / 4) for i in range(4)])
    print(f"{len(IMAGES)} images dans assets/kraken.png")
