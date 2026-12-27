"""Dessine la carte secrete (pip install pillow numpy) :
- assets/map_secret.png, 32 images de 640x330, huit par ligne : une boucle de 4 s ;
- assets/portal.png, le portail entre les deux cartes : eteint, puis huit images ;
- assets/previews/portal.png, sa mini image.
La place des etapes est dans assets/map.json, que src/select.rs lit aussi.

Comme dans generate_map.py, `t` va de 0 a 1 : tout doit revenir a son depart."""
import json
import math
import random
from PIL import Image, ImageDraw

W, H, FRAMES, COLUMNS = 640, 330, 32, 8
PLACES = json.load(open("assets/map.json"))["secret"]["places"]
TAU = 2 * math.pi

def rgb(text):
    return tuple(int(text[i:i + 2], 16) for i in (0, 2, 4)) + (255,)

INK = rgb("150f2c")

def swing(t, size, turns=1, phase=0.0):
    return round(size * math.sin(TAU * (t * turns + phase)))

# --- Le ciel ---
SKY = ["181238", "1c1540", "211a4c", "282058", "302664", "3a2d70", "45357c", "523e86"]
BAYER = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]

def sky():
    """Un degrade en damier, et une trainee d'etoiles."""
    img = Image.new("RGB", (W, H))
    for y in range(H):
        for x in range(W):
            level = y / H * (len(SKY) - 1)
            band = math.exp(-((y - 150 + 0.28 * (x - 320) + 16 * math.sin(x / 47)) / 34) ** 2)
            level = min(len(SKY) - 1.01, level + 2.2 * band)
            step = int(level + BAYER[y % 4][x % 4] / 16)
            img.putpixel((x, y), rgb(SKY[min(step, len(SKY) - 1)])[:3])
    return img

BACK = sky()
DICE = random.Random(12)
STARS = [(DICE.randrange(W), DICE.randrange(250), DICE.random(), DICE.randrange(1, 4)) for _ in range(230)]

def stars(d, t):
    for x, y, phase, turns in STARS:
        glow = math.sin(TAU * (t * turns + phase))
        color = "ffffff" if glow > 0.5 else "b9a8f0" if glow > -0.4 else "6f5cae"
        d.point((x, y), fill=rgb(color))
        if glow > 0.8 and phase > 0.75:
            for i, j in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                d.point((x + i, y + j), fill=rgb("b9a8f0"))

def comet(d, t):
    """Une etoile filante, une fois par boucle."""
    part = (t - 0.55) / 0.16
    if 0 < part < 1:
        x, y = 500 - 150 * part, 84 + 60 * part
        for k in range(14):
            d.point((round(x + k * 1.6), round(y - k * 0.64)), fill=rgb("ffffff" if k < 4 else "b9a8f0" if k < 9 else "6f5cae"))

def moon(d, x, y):
    d.ellipse([x - 22, y - 22, x + 22, y + 22], fill=rgb("4a3b8c"))
    d.ellipse([x - 17, y - 17, x + 17, y + 17], fill=rgb("fff3c8"))
    d.ellipse([x - 9, y - 19, x + 21, y + 12], fill=rgb("4a3b8c"))

def mist(d, t):
    """Une mer de nuages, qui avance d'un motif par boucle."""
    for y, size, gap, turns, color in ((286, 17, 40, 1, "5b478f"), (300, 19, 64, 1, "7259a8"), (318, 24, 80, 1, "8d74c4")):
        for k in range(-2, W // gap + 3):
            x = k * gap + round(gap * t * turns)
            d.ellipse([x - size - 8, y - size // 2, x + size + 8, y + size], fill=rgb(color))
        d.rectangle([0, y + 5, W, H], fill=rgb(color))

# --- Les iles ---
def isle(d, x, y, rx, soil, light, rock, t, seed):
    """Une ile qui flotte : sa roche pend dessous, avec quelques cailloux."""
    dice = random.Random(seed)
    dark = tuple(round(c * 0.72) for c in rgb(rock)[:3]) + (255,)
    ry = rx // 3
    for i in range(-rx + 1, rx):
        edge = math.sqrt(1 - (i / rx) ** 2)
        deep = edge * rx * 0.72 + dice.randrange(5) + 4 * math.sin(i * 0.9)
        top = y + round(ry * edge)
        d.line([x + i, top, x + i, top + round(deep)], fill=dark if i > rx * 0.25 else rgb(rock))
        d.point((x + i, top + round(deep) + 1), fill=INK)
    d.ellipse([x - rx, y - ry, x + rx, y + ry + 1], fill=INK)
    d.ellipse([x - rx + 1, y - ry + 1, x + rx - 1, y + ry], fill=rgb(soil))
    for _ in range(rx):
        a, r = dice.random() * TAU, math.sqrt(dice.random()) * 0.85
        d.point((x + round(rx * r * math.cos(a)), y + round(ry * r * math.sin(a))), fill=rgb(light))
    for k in (-1, 1):  # des cailloux qui flottent
        cx, cy = x + k * (rx - 4), y + ry + 17 + 5 * k + swing(t, 2, 1, 0.3 * k + seed / 7)
        d.rectangle([cx - 2, cy - 1, cx + 2, cy + 2], fill=dark, outline=INK)

def ropes(d, x, y, t):
    isle(d, x, y - 8, 38, "3f7f8c", "57a3a6", "4c4078", t, 1)
    for dx, side, phase in ((-23, 1, 0), (25, -1, 0.35)):
        d.rectangle([x + dx - 1, y - 50, x + dx + 1, y - 10], fill=rgb("a8703e"), outline=INK)
        d.rectangle([min(x + dx, x + dx + 15 * side), y - 49, max(x + dx, x + dx + 15 * side), y - 47], fill=rgb("a8703e"), outline=INK)
        top, lean = x + dx + 14 * side, swing(t, 7, 2, phase)
        for k in range(21):
            d.rectangle([top + round(lean * (k / 20) ** 1.4), y - 46 + k, top + round(lean * (k / 20) ** 1.4) + 1, y - 46 + k],
                        fill=rgb("f2d69a" if k % 4 < 2 else "c79a58"))
        d.rectangle([top + lean - 1, y - 26, top + lean + 2, y - 23], fill=rgb("f2d69a"), outline=INK)

def shells(d, x, y, t):
    isle(d, x, y - 8, 38, "4f9a55", "78c26a", "5a4468", t, 2)
    d.pieslice([x - 21, y - 43, x + 19, y - 5], 180, 360, fill=rgb("2faa5f"), outline=INK)
    d.pieslice([x - 17, y - 40, x + 6, y - 12], 185, 300, fill=rgb("5fd26e"))
    d.line([(x - 12, y - 24), (x - 7, y - 35), (x + 6, y - 35), (x + 11, y - 24)], fill=rgb("157048"), width=2)
    d.line([x - 19, y - 24, x + 17, y - 24], fill=rgb("157048"))
    d.rectangle([x - 23, y - 24, x + 21, y - 19], fill=rgb("fff5d2"), outline=INK)
    d.rectangle([x - 18, y - 18, x + 16, y - 14], fill=rgb("145548"), outline=INK)
    glow = math.sin(TAU * t) > -0.85  # des yeux, qui clignent
    for dx in (-8, 3):
        d.rectangle([x + dx, y - 17 if glow else y - 16, x + dx + 2, y - 16], fill=rgb("ffe65a"))
    for dx, dy in ((26, -13), (26, -20), (-34, -11)):
        d.rectangle([x + dx, y + dy, x + dx + 8, y + dy + 6], fill=rgb("c8643c"), outline=INK)
        d.line([x + dx + 1, y + dy + 1, x + dx + 7, y + dy + 1], fill=rgb("f0a06a"))

def blinks(d, x, y, t):
    isle(d, x, y - 8, 36, "4b3f9c", "7a66d6", "3b2c6c", t, 3)
    first = t < 0.5
    for i, (dx, dy) in enumerate(((-27, -18), (-13, -28), (1, -38), (15, -48))):
        on, color = first == (i % 2 == 0), ("35e0f0", "ff4a9c")[i % 2]
        box = [x + dx, y + dy, x + dx + 11, y + dy + 7]
        if on:
            d.rectangle(box, fill=rgb(color), outline=INK)
            d.line([box[0] + 2, box[1] + 2, box[2] - 3, box[1] + 2], fill=rgb("ffffff"))
        else:
            for k in range(0, 12, 3):
                d.point([(box[0] + k, box[1]), (box[0] + k, box[3])], fill=rgb(color))
    up = swing(t, 3, 4)
    wx, wy = x - 14, y - 50 + swing(t, 2)  # les ailes
    for side in (-1, 1):
        d.polygon([(wx + side, wy), (wx + 11 * side, wy - 5 - up), (wx + 8 * side, wy + 3), (wx + side, wy + 4)], fill=rgb("ffffff"), outline=INK)

def shrine(d, x, y, t):
    isle(d, x, y - 8, 37, "5a3a6e", "7d5296", "35244e", t, 4)
    stone, shade = rgb("463a66"), rgb("2c2446")
    for k in range(3):
        d.rectangle([x - 20 + 3 * k, y - 13 - 3 * k, x + 20 - 3 * k, y - 10 - 3 * k], fill=stone, outline=INK)
    for dx in (-13, 13):
        d.rectangle([x + dx - 2, y - 44, x + dx + 2, y - 19], fill=rgb("b03a5c"), outline=INK)
    d.rectangle([x - 21, y - 49, x + 21, y - 45], fill=rgb("d8506e"), outline=INK)
    d.rectangle([x - 16, y - 40, x + 16, y - 38], fill=rgb("b03a5c"), outline=INK)
    # La tete de Kuro, et ses yeux violets.
    d.polygon([(x - 8, y - 36), (x - 3, y - 31), (x + 3, y - 31), (x + 8, y - 36), (x + 7, y - 26), (x, y - 20), (x - 7, y - 26)], fill=shade, outline=INK)
    for dx in (-4, 3):
        d.rectangle([x + dx, y - 28, x + dx + 1, y - 27], fill=rgb("d9a0ff" if math.sin(TAU * t * 2) > 0 else "a04cf0"))
    for dx, phase in ((-29, 0), (29, 0.4)):
        d.rectangle([x + dx - 1, y - 18, x + dx + 1, y - 8], fill=stone, outline=INK)
        high = 7 + swing(t, 2, 4, phase)
        d.polygon([(x + dx - 4, y - 19), (x + dx + swing(t, 1.5, 3, phase), y - 19 - high), (x + dx + 4, y - 19)], fill=rgb("a04cf0"))
        d.polygon([(x + dx - 2, y - 19), (x + dx, y - 19 - high // 2), (x + dx + 2, y - 19)], fill=rgb("f0d0ff"))

def scene(t):
    img = BACK.copy()
    d = ImageDraw.Draw(img)
    stars(d, t)
    moon(d, 146, 92)
    comet(d, t)
    mist(d, t)
    x, y = PLACES[0]
    draws = [(x, y, lambda d, x, y, t: isle(d, x, y - 2, 27, "4a4a8c", "6f70b8", "3c3266", t, 5))]
    draws += [(x, y, draw) for (x, y), draw in zip(PLACES[1:], (ropes, shells, blinks, shrine))]
    for x, y, draw in sorted(draws, key=lambda one: one[1]):
        draw(d, x, y, t)
    return img

# --- Le portail : un anneau de pierre sur son rocher, 40x48 ---
def portal(t=None):
    img = Image.new("RGBA", (40, 48))
    d = ImageDraw.Draw(img)
    d.ellipse([3, 35, 36, 47], fill=INK)
    d.ellipse([4, 36, 35, 45], fill=rgb("5d5878"))
    d.ellipse([6, 36, 33, 42], fill=rgb("7f7a9c"))
    for y in range(48):
        for x in range(40):
            dx, dy = x - 19.5, y - 21.5
            far = math.hypot(dx / 14, dy / 18)
            angle = math.atan2(dy, dx)
            if far > 1.05:
                continue
            if far > 0.97:
                color = "150f2c"
            elif far > 0.7:
                block = (angle / TAU * 12) % 1 < 0.12
                lit = -dx - dy > 6
                color = "3d3856" if block else "b0abc8" if lit else "7f7a9c" if dx < 6 else "5d5878"
            elif far > 0.62:
                color = "150f2c" if t is None else "f0d0ff"
            elif t is None:
                color = "2a2444" if (x + y) % 7 else "3d3856"
            else:
                turn = (angle / TAU * 2 + far * 2.1 - t * 2) % 1
                color = "ffffff" if far < 0.09 else "f0d0ff" if turn < 0.18 else "a04cf0" if turn < 0.5 else "4a2ab0" if turn < 0.8 else "2a1a78"
            img.putpixel((x, y), rgb(color))
    # L'etoile, au sommet.
    star = "ffd640" if t is not None else "5d5878"
    d.polygon([(19, 0), (21, 4), (25, 4), (22, 7), (23, 11), (19, 9), (15, 11), (16, 7), (13, 4), (17, 4)], fill=rgb(star), outline=INK)
    if t is not None:
        for k in range(5):  # des etincelles s'en echappent
            part, side = (t + k / 5) % 1, 1 if k % 2 else -1
            d.point((round(19.5 + side * (4 + 13 * part)), round(24 - 9 * math.sin(math.pi * part) + 6 * part + 2 * k - 5)), fill=rgb("fff3c8"))
    return img

def picture():
    """La mini image : le portail, en grand, dans la nuit."""
    img = scene(0.2).crop((112, 58, 264, 138)).resize((304, 160), Image.NEAREST).convert("RGBA")
    img.alpha_composite(portal(0.1).resize((120, 144), Image.NEAREST), (158, 8))
    return img.convert("RGB")

if __name__ == "__main__":
    sheet = Image.new("RGB", (W * COLUMNS, H * FRAMES // COLUMNS))
    for i in range(FRAMES):
        sheet.paste(scene(i / FRAMES), (i % COLUMNS * W, i // COLUMNS * H))
    assert sheet.getcolors(256), "plus de 256 couleurs"
    sheet.quantize(256, dither=Image.Dither.NONE).save("assets/map_secret.png", optimize=True)
    gates = [portal()] + [portal(i / 8) for i in range(8)]
    sheet = Image.new("RGBA", (42 * len(gates), 50))
    for i, image in enumerate(gates):
        sheet.paste(image, (42 * i + 1, 1))
    sheet.save("assets/portal.png")
    picture().save("assets/previews/portal.png")
    print("Carte secrete dans assets/map_secret.png")
