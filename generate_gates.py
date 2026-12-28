"""Dessine l'ecran ou l'on choisit la difficulte (pip install pillow), dans
assets/ui/ (voir src/difficulty/gates.rs) :
- gates_wall.png : le carrefour au coucher du soleil, entre deux cerisiers ;
- gates_sign.png : l'enseigne ;
- gates.png : les trois portes, et le monde qu'on voit derriere chacune ;
- petal.png : un petale qui tournoie, en quatre images."""
import math
import random
from PIL import Image, ImageDraw
from generate_bosses import outlined, relief
from generate_results import GOLD, INK, SHINE, save, strip
from generate_shop import WOOD, WOOD_DARK, WOOD_LIGHT, blend

BLACK, LIGHT = (0, 0, 0, 255), (255, 255, 255, 255)
PINK, PINK_LIGHT, PINK_DARK = (240, 146, 178, 255), (255, 202, 218, 255), (190, 92, 140, 255)
# Les lignes de plus, en haut, pour les ecrans hauts : ABOVE dans gates.rs.
ABOVE = 60
GROUND = 113

def dithered(d, box, colors):
    """Un degrade de haut en bas, en damier entre deux couleurs."""
    x0, y0, x1, y1 = box
    bayer = ((0, 8, 2, 10), (12, 4, 14, 6), (3, 11, 1, 9), (15, 7, 13, 5))
    for y in range(y0, y1 + 1):
        place = (y - y0) / max(1, y1 - y0) * (len(colors) - 1)
        i = min(int(place), len(colors) - 2)
        for x in range(x0, x1 + 1):
            up = place - i > (bayer[y % 4][x % 4] + 0.5) / 16
            d.point((x, y), colors[i + up])

def ridge(w, base, peaks, rng, rough=2):
    """La hauteur d'une montagne a chaque colonne : des sommets, et du relief."""
    line = []
    bump = 0
    for x in range(w):
        bump = max(-rough, min(rough, bump + rng.choice((-1, 0, 0, 1))))
        top = max([h - abs(x - px) * slope for px, h, slope in peaks] + [0])
        line.append(round(base - top + bump * 0.6))
    return line

def pine(d, x, floor, tall, color):
    d.line((x, floor - 2, x, floor), blend(color, BLACK, 0.3))
    for i in range(tall):
        half = (i % 5) // 1 * 0.55 + i * 0.16
        d.line((round(x - half), floor - tall + i, round(x + half), floor - tall + i), color)

def cherry(img, x, floor, side, rng):
    """Un cerisier : son tronc penche vers le bord, ses fleurs au-dessus."""
    layer = Image.new("RGBA", img.size)
    d = ImageDraw.Draw(layer)
    points = [(x, floor), (x + 2 * side, floor - 28), (x - 3 * side, floor - 55), (x - 8 * side, floor - 78)]
    for (ax, ay), (bx, by), wide in zip(points, points[1:], (8, 7, 5)):
        d.line((ax, ay, bx, by), (96, 56, 62, 255), wide)
    d.polygon([(x - 8, floor), (x + 8, floor), (x + 3, floor - 9), (x - 3, floor - 9)], (96, 56, 62, 255))
    d.line((x + side, floor - 40, x - 20 * side, floor - 66), (96, 56, 62, 255), 3)
    layer = outlined(relief(layer))
    img.alpha_composite(layer)
    blooms = Image.new("RGBA", img.size)
    d = ImageDraw.Draw(blooms)
    spots = [(0, -88, 17), (-22, -84, 14), (-38, -74, 11), (18, -82, 13), (-10, -99, 13), (-26, -68, 9), (28, -70, 9)]
    for dx, dy, r in spots:
        cx, cy = x + dx * side, floor + dy
        d.ellipse((cx - r, cy - r * 0.8, cx + r, cy + r * 0.8), PINK)
    pixels = blooms.load()
    edge = outlined(blooms)
    out = edge.load()
    for y in range(img.height):
        for px in range(max(0, x - 70), min(img.width, x + 70)):
            if not pixels[px, y][3]:
                continue
            # Des touffes : claires en haut de chaque boule, sombres en bas.
            shade = max((-(y - floor - dy) / r for dx, dy, r in spots
                         if math.hypot(px - x - dx * side, (y - floor - dy) / 0.8) < r), default=0)
            roll = rng.random() * 0.5 + shade
            out[px, y] = PINK_LIGHT if roll > 0.62 else PINK_DARK if roll < -0.12 else PINK
    img.alpha_composite(edge)

def scenery():
    rng = random.Random(3)
    w, h = 640, 180 + ABOVE
    top = ABOVE
    img = Image.new("RGBA", (w, h))
    d = ImageDraw.Draw(img)
    dithered(d, (0, 0, w - 1, top + 104), [
        (42, 34, 82, 255), (66, 44, 104, 255), (108, 58, 122, 255), (170, 78, 120, 255),
        (226, 112, 104, 255), (250, 160, 104, 255), (255, 206, 132, 255)])
    for _ in range(70):  # les premieres etoiles
        x, y = rng.randrange(w), rng.randrange(top + 34)
        d.point((x, y), blend(img.getpixel((x, y)), LIGHT, 0.6))
    # Le soleil se couche derriere la montagne.
    cx, cy = w // 2, top + 78
    pixels = img.load()
    for r, part in ((60, 0.14), (48, 0.2), (37, 0.3)):
        for y in range(cy - r, cy + r):
            for x in range(cx - r, cx + r):
                if math.hypot(x - cx, y - cy) < r and (r < 40 or (x + y) % 2):
                    pixels[x, y] = blend(pixels[x, y], (255, 226, 150), part)
    d.ellipse((cx - 28, cy - 28, cx + 28, cy + 28), (255, 236, 170, 255))
    # De longs nuages.
    for _ in range(15):
        x, y, long = rng.randrange(w), top + rng.randrange(6, 74), rng.randrange(24, 60)
        color = blend(img.getpixel((min(x, w - 1), y)), (255, 196, 180), 0.45)
        for i in range(3):
            d.line((x + i * 5 - i * i, y + i, x + long - i * 7, y + i), color)
    # Trois rangs de montagnes, de plus en plus sombres.
    peaks = [(190, 46, 0.62), (252, 30, 0.6), (400, 40, 0.58), (462, 54, 0.66), (70, 50, 0.6), (570, 42, 0.6)]
    far = ridge(w, top + 98, peaks, rng)
    for x, y in enumerate(far):
        d.line((x, y, x, h), (150, 84, 134, 255))
        snow = y < top + 66
        if snow:
            d.line((x, y, x, min(top + 66 + (x * 7 % 5), y + 9)), (244, 200, 206, 255))
    middle = ridge(w, top + 103, [(140, 26, 0.3), (330, 14, 0.12), (520, 28, 0.3), (20, 20, 0.2), (630, 24, 0.2)], rng, 1)
    for x, y in enumerate(middle):
        d.line((x, y, x, h), (104, 62, 118, 255))
    for x in range(0, w, 5):
        pine(d, x + rng.randrange(-1, 2), top + GROUND + 1, rng.randrange(11, 25), (64, 48, 92, 255))
    # L'herbe, puis le chemin de pierre qui mene aux trois portes.
    d.rectangle((0, top + GROUND, w, h), (70, 92, 84, 255))
    d.rectangle((0, top + GROUND, w, top + GROUND + 3), (128, 158, 96, 255))
    d.line((0, top + GROUND, w, top + GROUND), (186, 200, 112, 255))
    for x in range(w):
        if rng.random() < 0.5:
            d.line((x, top + GROUND + 4, x, top + GROUND + 4 + rng.randrange(3)), (128, 158, 96, 255))
    for y in range(top + GROUND + 9, h, 9):
        x = -rng.randrange(20)
        while x < w:
            wide = rng.randrange(16, 30)
            base = blend((96, 88, 112, 255), (116, 104, 124, 255), rng.random())
            d.rounded_rectangle((x, y, x + wide - 2, y + 7), 2, base)
            d.line((x + 2, y, x + wide - 4, y), blend(base, LIGHT, 0.22))
            d.line((x + 2, y + 7, x + wide - 4, y + 7), blend(base, BLACK, 0.3))
            x += wide
    for _ in range(150):  # des petales tombes
        x, y = rng.randrange(w), rng.randrange(top + GROUND + 3, h)
        d.line((x, y, x + rng.randrange(2), y), rng.choice((PINK, PINK_LIGHT, PINK_DARK)))
    for x, side in ((163, 1), (w - 164, -1)):
        cherry(img, x, top + GROUND + 4, side, rng)
    for x, side in ((52, 1), (w - 53, -1)):
        cherry(img, x, top + GROUND + 4, side, rng)
    return img

def sign():
    """Un panneau de bois, sous une corde tressee."""
    w, h = 176, 34
    img = Image.new("RGBA", (w, h))
    d = ImageDraw.Draw(img)
    red = (206, 66, 52, 255)
    d.polygon([(4, 3), (w - 5, 3), (w - 1, 0), (w - 3, 8), (2, 8), (0, 0)], red)
    d.rectangle((16, 9, w - 17, 30), WOOD)
    img = outlined(relief(img))
    d = ImageDraw.Draw(img)
    d.rectangle((19, 11, w - 20, 27), WOOD_DARK, INK)
    for y in (15, 20, 24):
        d.line((21, y, w - 22, y), blend(WOOD_DARK, BLACK, 0.16))
    for x in (17, w - 18):
        d.line((x, 11, x, 28), WOOD_LIGHT)
    for x in (24, w - 25):  # une fleur de cerisier a chaque bout
        for i in range(5):
            a = math.tau * i / 5 - math.pi / 2
            px, py = round(x + 2.6 * math.cos(a)), round(19 + 2.6 * math.sin(a))
            d.rectangle((px - 1, py - 1, px, py), PINK_LIGHT)
        d.point((x, 19), GOLD)
    return img

def sunny(d, w, h, rng):
    dithered(d, (0, 0, w, h), [(92, 180, 240, 255), (150, 214, 248, 255), (206, 240, 250, 255)])
    d.ellipse((w - 13, 13, w - 4, 22), (255, 236, 130, 255))
    for x, y in ((3, 18), (15, 14)):
        d.rounded_rectangle((x, y, x + 9, y + 3), 1, LIGHT)
        d.rectangle((x + 3, y - 1, x + 6, y), LIGHT)
    for x in range(w + 1):
        d.line((x, h - 17 + round(3 * math.sin(x / 6)), x, h), (126, 206, 110, 255))
        d.line((x, h - 9 + round(2 * math.sin(x / 5 + 2)), x, h), (84, 176, 82, 255))
    for x, color in ((4, (240, 90, 100, 255)), (11, GOLD), (24, (240, 90, 100, 255)), (29, LIGHT), (17, PINK)):
        y = h - 5 + x % 3
        d.line((x, y, x, y + 3), (46, 124, 62, 255))
        d.rectangle((x - 1, y - 1, x + 1, y), color)

def woods(d, w, h, rng):
    dithered(d, (0, 0, w, h), [(56, 96, 138, 255), (104, 156, 178, 255), (186, 212, 200, 255)])
    for x in range(w + 1):
        y = h - 36 + abs(x - 19)
        d.line((x, y, x, h), (104, 116, 156, 255))
        if y < h - 27:
            d.line((x, y, x, h - 28 + x % 3), LIGHT)
        if x > 19 and y < h - 10:
            d.line((x, max(y, h - 26), x, h), (82, 92, 134, 255))
    for x, tall in ((2, 20), (9, 15), (27, 17), (32, 23), (21, 11), (15, 10)):
        pine(d, x, h - 3, tall, (40, 94, 82, 255))
    d.rectangle((0, h - 5, w, h), (62, 124, 84, 255))
    d.line((0, h - 5, w, h - 5), (118, 172, 98, 255))

def volcano(d, w, h, rng):
    dithered(d, (0, 0, w, h), [(34, 20, 44, 255), (84, 28, 54, 255), (176, 52, 44, 255), (236, 112, 48, 255)])
    for x, y in ((0, 12), (12, 9), (22, 14)):
        d.rounded_rectangle((x, y, x + 13, y + 4), 2, (54, 34, 58, 255))
        d.line((x + 2, y + 4, x + 11, y + 4), (104, 44, 66, 255))
    d.line([(27, 18), (24, 23), (27, 23), (23, 30)], SHINE)
    for x in range(w + 1):
        y = max(h - 27, h - 32 + abs(x - 16))
        d.line((x, y, x, h), (52, 34, 50, 255))
    d.rectangle((12, h - 28, 20, h - 27), (255, 214, 92, 255))
    for x, long in ((13, 9), (16, 17), (19, 12)):
        d.line((x, h - 27, x + (x - 16) // 2, h - 27 + long), (255, 140, 40, 255))
    for x, y in ((10, h - 33), (17, h - 36), (22, h - 32), (14, h - 31)):
        d.point((x, y), (255, 196, 72, 255))
    d.rectangle((0, h - 5, w, h), (255, 120, 36, 255))
    d.line((0, h - 5, w, h - 5), (255, 222, 104, 255))
    for x in (3, 9, 27, 31):  # des pics au premier plan
        d.polygon([(x - 3, h), (x + 3, h), (x, h - 8 - x % 4)], (34, 22, 38, 255))

def gate(wood, dark, view, decorate):
    """Une porte de temple ; la vue est dans l'ouverture."""
    w, h = 72, 72
    left, right, top = 18, 53, 23
    scene = Image.new("RGBA", (right - left + 1, h - top))
    view(ImageDraw.Draw(scene), scene.width - 1, scene.height - 1, random.Random(1))
    img = Image.new("RGBA", (w, h))
    d = ImageDraw.Draw(img)
    d.rectangle((left - 7, 9, left - 1, h - 3), wood)
    d.rectangle((right + 1, 9, right + 7, h - 3), wood)
    d.rectangle((5, 16, w - 6, 21), wood)
    img = outlined(relief(img))
    feet = Image.new("RGBA", (w, h))
    d = ImageDraw.Draw(feet)
    for x in (left - 9, right - 1):
        d.rectangle((x, h - 7, x + 10, h - 2), dark)
    img.alpha_composite(outlined(relief(feet)))
    roof = Image.new("RGBA", (w, h))
    d = ImageDraw.Draw(roof)
    # Le toit remonte aux deux bouts.
    for x in range(1, w - 1):
        lift = round(3.4 * (abs(x - (w - 1) / 2) / (w / 2)) ** 3)
        d.line((x, 5 - lift, x, 9 - lift), dark)
    roof = outlined(relief(roof))
    d = ImageDraw.Draw(roof)
    img.alpha_composite(roof)
    img.paste(scene, (left, top))
    d = ImageDraw.Draw(img)
    d.line((left, top, right, top), INK)
    d.line((left, top + 1, right, top + 1), (0, 0, 0, 255))
    # La plaque ou le jeu pose le visage.
    d.rectangle((28, 6, 43, 21), GOLD, INK)
    d.rectangle((30, 8, 41, 19), (62, 42, 66, 255))
    d.line((29, 7, 42, 7), SHINE)
    decorate(d, w, h)
    return img

def flowers(d, w, h):
    """Des fleurs grimpent le long des poteaux."""
    rng = random.Random(6)
    for x0 in (11, 54):
        for y in range(26, h - 8, 3):
            x = x0 + 3 + round(2.6 * math.sin(y / 5))
            d.rectangle((x - 1, y, x + 1, y + 1), (74, 160, 84, 255))
            if rng.random() < 0.45:
                d.rectangle((x - 1, y - 1, x, y), rng.choice((PINK_LIGHT, (255, 240, 150, 255), LIGHT)))

def papers(d, w, h):
    """La corde sacree, et ses papiers plies."""
    for x in (8, 22, 49, 63):
        d.line([(x, 22), (x + 2, 24), (x, 26), (x + 2, 28)], INK, 4)
        d.line([(x, 22), (x + 2, 24), (x, 26), (x + 2, 28)], LIGHT, 2)

def chains(d, w, h):
    """Des pointes sur le toit, et des flammes violettes."""
    for x in (8, 18, 53, 63):
        d.polygon([(x - 2, 5), (x + 2, 5), (x, 0)], (112, 98, 128, 255), INK)
    for x in (14, 57):
        d.polygon([(x - 3, 34), (x + 3, 34), (x + 1, 38), (x - 1, 38)], (84, 74, 98, 255), INK)
        d.polygon([(x - 2, 33), (x + 2, 33), (x + 1, 28), (x, 25), (x - 2, 29)], (176, 84, 240, 255), INK)
        d.rectangle((x - 1, 31, x, 33), (240, 200, 255, 255))

def petal(i):
    img = Image.new("RGBA", (6, 6))
    d = ImageDraw.Draw(img)
    shapes = [[(1, 2, 4, 3), (2, 1, 3, 4)], [(1, 2, 4, 3)], [(2, 1, 3, 4), (1, 3, 2, 4)], [(2, 2, 3, 4)]]
    for box in shapes[i]:
        d.rectangle(box, PINK)
    d.rectangle((2, 2, 2, 2), PINK_LIGHT)
    return img

if __name__ == "__main__":
    save(scenery(), "gates_wall")
    save(sign(), "gates_sign")
    save(strip([
        gate((206, 158, 100, 255), (92, 158, 86, 255), sunny, flowers),
        gate((214, 70, 52, 255), (66, 48, 78, 255), woods, papers),
        gate((86, 74, 100, 255), (52, 40, 66, 255), volcano, chains),
    ]), "gates")
    save(strip([petal(i) for i in range(4)]), "petal")
