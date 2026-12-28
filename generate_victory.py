"""Dessine l'ecran de fin du jeu (pip install pillow), dans assets/ui/ (voir
src/victory.rs) :
- feast_wall.png : la fete au village, la nuit, autour de l'autel ;
- feast_sign.png : le ruban du titre ;
- feast_flame.png : la Flamme bleue, en huit images ;
- firework.png : une fusee puis son bouquet, en blanc, en huit images."""
import math
import random
from PIL import Image, ImageDraw
from generate_bosses import outlined, relief
from generate_gates import dithered, pine, ridge
from generate_results import INK, WHITE, ribbon, save, strip
from generate_shop import blend

BLACK = (0, 0, 0, 255)
# Comme dans src/victory.rs.
ABOVE, GROUND, FLAME, BURST = 60, 110, (40, 48), 48
WARM = (255, 214, 120, 255)
BLUES = [(38, 92, 220, 255), (70, 160, 250, 255), (150, 225, 255, 255), (240, 252, 255, 255)]

def glow(img, x, y, radius, color, part=0.2):
    """Un halo en anneaux nets, en damier sur les bords."""
    pixels = img.load()
    for r, strength in ((radius, part * 0.6), (radius * 0.72, part * 0.8), (radius * 0.46, part)):
        for py in range(max(0, int(y - r)), min(img.height, int(y + r) + 1)):
            for px in range(max(0, int(x - r)), min(img.width, int(x + r) + 1)):
                if math.hypot(px - x, py - y) < r and (r < radius or (px + py) % 2):
                    pixels[px, py] = blend(pixels[px, py], color, strength)

def house(d, x, floor, wide, tall, rng):
    wall, roof = (58, 46, 88, 255), (34, 28, 62, 255)
    d.rectangle((x, floor - tall, x + wide, floor), wall)
    for i in range(6):
        d.line((x - 4 + i, floor - tall - i, x + wide + 4 - i, floor - tall - i), roof)
    d.point(((x - 5, floor - tall - 1), (x + wide + 5, floor - tall - 1)), roof)
    for wx in range(x + 3, x + wide - 3, 6):
        for wy in range(floor - tall + 3, floor - 4, 7):
            if rng.random() < 0.85:
                d.rectangle((wx, wy, wx + 2, wy + 3), rng.choice((WARM, (255, 178, 84, 255))))

def lantern(img, x, y, color):
    glow(img, x, y + 5, 11, color, 0.16)
    d = ImageDraw.Draw(img)
    d.line((x, y - 1, x, y + 1), INK)
    d.rounded_rectangle((x - 4, y + 1, x + 4, y + 9), 3, color, INK)
    d.line((x - 1, y + 3, x - 1, y + 7), blend(color, WHITE, 0.7))
    d.line((x + 2, y + 3, x + 2, y + 7), blend(color, BLACK, 0.2))
    d.line((x - 2, y + 1, x + 2, y + 1), INK)
    d.line((x, y + 10, x, y + 11), (255, 205, 40, 255))

def garland(img, start, end, sag, count):
    colors = ((232, 76, 66, 255), (255, 190, 70, 255), (240, 120, 170, 255), (96, 200, 170, 255))
    (ax, ay), (bx, by) = start, end
    place = lambda t: (round(ax + (bx - ax) * t), round(ay + (by - ay) * t + sag * 4 * t * (1 - t)))
    d = ImageDraw.Draw(img)
    d.line([place(i / 24) for i in range(25)], INK)
    for i in range(count):
        x, y = place((i + 0.5) / count)
        lantern(img, x, y, colors[(i + ax // 50) % 4])

def altar(img, x, floor):
    """L'autel de la Flamme, sur ses marches."""
    layer = Image.new("RGBA", img.size)
    d = ImageDraw.Draw(layer)
    stone, dark = (142, 142, 178, 255), (112, 110, 150, 255)
    for half, y0, y1, color in ((27, 5, 0, dark), (22, 10, 6, stone), (11, 21, 11, dark), (17, 26, 22, stone)):
        d.rectangle((x - half, floor - y0, x + half, floor - y1), color)
    layer = outlined(relief(layer))
    d = ImageDraw.Draw(layer)
    for half, y in ((27, 5), (22, 10), (17, 26)):
        d.line((x - half + 1, floor - y, x + half - 1, floor - y), (196, 200, 230, 255))
    d.polygon([(x, floor - 20), (x + 3, floor - 16), (x, floor - 12), (x - 3, floor - 16)], BLUES[1], INK)
    img.alpha_composite(layer)

def scenery():
    rng = random.Random(8)
    w, h, top = 640, 180 + ABOVE, ABOVE
    floor = top + GROUND
    img = Image.new("RGBA", (w, h))
    d = ImageDraw.Draw(img)
    dithered(d, (0, 0, w - 1, floor), [
        (12, 12, 38, 255), (18, 20, 56, 255), (28, 32, 82, 255), (44, 48, 112, 255), (74, 68, 138, 255), (122, 88, 156, 255)])
    for _ in range(330):
        x, y = rng.randrange(w), rng.randrange(floor - 30)
        d.point((x, y), blend(img.getpixel((x, y)), WHITE, rng.choice((0.35, 0.6, 1))))
    for _ in range(16):
        x, y = rng.randrange(w), rng.randrange(floor - 50)
        d.line((x - 1, y, x + 1, y), (190, 206, 255, 255))
        d.line((x, y - 1, x, y + 1), (190, 206, 255, 255))
        d.point((x, y), WHITE)
    peaks = [(100, 50, 0.6), (226, 42, 0.62), (320, 30, 0.4), (416, 46, 0.62), (548, 52, 0.6), (20, 36, 0.5), (630, 38, 0.5)]
    for x, y in enumerate(ridge(w, floor - 6, peaks, rng)):
        d.line((x, y, x, h), (54, 50, 108, 255))
        if y < floor - 34:
            d.line((x, y, x, min(floor - 34 + x * 7 % 5, y + 8)), (156, 160, 214, 255))
    hills = [floor - 15 - round(6 * math.sin(x / 41) + 3 * math.sin(x / 17)) for x in range(w)]
    for x, y in enumerate(hills):
        d.line((x, y, x, h), (36, 38, 84, 255))
    # Le village en fete, des deux cotes.
    for x, wide, tall in ((168, 22, 17), (202, 17, 23), (232, 25, 15), (382, 24, 16), (418, 18, 24), (446, 22, 16),
                          (60, 24, 18), (108, 20, 24), (500, 22, 22), (548, 26, 17), (10, 22, 16), (596, 20, 20)):
        house(d, x, floor, wide, tall, rng)
    for x in range(-2, w, 11):
        if abs(x - w // 2) > 46 and rng.random() < 0.62:
            pine(d, x + rng.randrange(4), floor + 1, rng.randrange(12, 24), (26, 34, 70, 255))
    glow(img, w // 2, floor - 38, 62, (90, 170, 255, 255), 0.26)
    d = ImageDraw.Draw(img)
    # L'herbe, eclairee par la Flamme, puis la place pavee.
    for x in range(w):
        near = max(0, 1 - abs(x - w / 2) / 170)
        d.line((x, floor, x, floor + 5), blend((38, 72, 88, 255), (74, 150, 190, 255), near * 0.6))
        d.point((x, floor), blend((74, 124, 116, 255), (170, 235, 250, 255), near))
        if rng.random() < 0.4:
            d.point((x, floor - 1), blend((74, 124, 116, 255), (170, 235, 250, 255), near))
    d.rectangle((0, floor + 6, w, h), (28, 28, 62, 255))
    for row, y in enumerate(range(floor + 7, h, 8)):
        x = -rng.randrange(18)
        while x < w:
            wide = rng.randrange(13, 25)
            near = max(0, 1 - math.hypot((x + wide / 2 - w / 2) / 150, row / 6))
            base = blend(blend((56, 54, 98, 255), (68, 62, 108, 255), rng.random()), (92, 140, 200, 255), near * 0.5)
            d.rounded_rectangle((x, y, x + wide - 2, y + 6), 2, base)
            d.line((x + 2, y, x + wide - 4, y), blend(base, WHITE, 0.16))
            d.line((x + 2, y + 6, x + wide - 4, y + 6), blend(base, BLACK, 0.28))
            x += wide
    altar(img, w // 2, floor + 2)
    # Les mats, et les guirlandes de lanternes.
    d = ImageDraw.Draw(img)
    for x in (56, 212, 427, 583):
        d.rectangle((x - 1, top + 38, x + 1, floor + 1), (112, 68, 72, 255), INK)
        d.rectangle((x - 2, top + 36, x + 2, top + 38), (255, 205, 40, 255), INK)
    for start, end, sag, count in (((-40, top + 40), (56, top + 40), 9, 5), ((56, top + 40), (212, top + 40), 13, 8),
                                   ((427, top + 40), (583, top + 40), 13, 8), ((583, top + 40), (680, top + 40), 9, 5)):
        garland(img, start, end, sag, count)
    return img

def flame(i):
    w, h = FLAME
    img = Image.new("RGBA", (w, h))
    d = ImageDraw.Draw(img)
    turn = math.tau * i / 8
    for color, part in zip(BLUES, (1, 0.74, 0.5, 0.26)):
        high = 40 * part * (1 + 0.07 * math.sin(turn * 2 + part * 5))
        for y in range(round(high)):
            up = y / high
            half = 13.5 * part * math.sqrt(min(1, up * 5 + 0.25)) * (1 - up) ** 0.75
            x = w / 2 + math.sin(turn - up * 4) * up * up * 5
            d.line((round(x - half), h - 2 - y, round(x + half), h - 2 - y), color)
    for k in range(5):  # des etincelles qui montent
        up = (i / 8 + k * 0.37) % 1
        d.point((round(w / 2 + (k * 7.3 % 24 - 12) + 2 * math.sin(up * 6 + k)), round(h - 12 - up * 34)), BLUES[2 if up < 0.6 else 1])
    return outlined(img)

def firework(i):
    img = Image.new("RGBA", (BURST, BURST))
    d = ImageDraw.Draw(img)
    c = BURST // 2
    if i == 0:  # la fusee et sa trainee
        for y, alpha in enumerate((255, 255, 200, 150, 110, 80, 50, 30)):
            d.point((c, c + y), (255, 255, 255, alpha))
        return img
    age = (i - 1) / 6
    reach = 21 * (1 - (1 - age) ** 2.2) + 2
    fade = 1 if age < 0.5 else 1 - (age - 0.5) * 1.5
    for ring, count in ((1, 16), (0.6, 10)):
        for k in range(count):
            a = math.tau * (k + 0.5 * (ring < 1)) / count
            tail = 0.45 + 0.5 * age
            for s in range(6):
                r = reach * ring * (tail + (1 - tail) * s / 5)
                x, y = c + r * math.cos(a), c + r * math.sin(a) + 3 * age * age
                if age > 0.6 and (k + s + i) % 2:
                    continue
                shade = 170 + 17 * s
                d.point((round(x), round(y)), (shade, shade, shade, round(255 * fade)))
            if age < 0.7:
                x, y = c + reach * ring * math.cos(a), c + reach * ring * math.sin(a) + 3 * age * age
                d.rectangle((round(x), round(y), round(x) + (ring == 1), round(y)), WHITE)
    if i == 1:
        d.ellipse((c - 3, c - 3, c + 3, c + 3), WHITE)
    return img

if __name__ == "__main__":
    save(scenery(), "feast_wall")
    save(ribbon((112, 62, 190, 255), (80, 42, 150, 255), (50, 26, 104, 255)), "feast_sign")
    save(strip([flame(i) for i in range(8)]), "feast_flame")
    save(strip([firework(i) for i in range(8)]), "firework")
