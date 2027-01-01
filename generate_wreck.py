"""Dessine assets/wreck.png : ce qui pourrit sur le galion (pip install pillow).
Une ligne de huit images par chose, dans l'ordre de `Kind` (src/wreck.rs). Les
algues ondulent : huit images du meme mouvement. Le reste ne bouge pas : huit
dessins differents. Chaque image fait 32x32.
Pour regenerer : python3 generate_wreck.py"""
import math, random
from PIL import Image

N, FRAMES = 32, 8

def rgb(text, alpha=255):
    return tuple(int(text[i:i + 2], 16) for i in (0, 2, 4)) + (alpha,)

INK = rgb("16281f")
# Sombre, moyen, clair, et un reflet mouille.
WEED = [rgb(c) for c in "24583a 3a8444 62b04a b0e078".split()]
BROWN = [rgb(c) for c in "3c4a28 5e7030 8c9c40 c8d078".split()]
HOLLOW, ROT, WOOD, PALE = rgb("140e18"), rgb("38241e"), rgb("6a4630"), rgb("a07850")

def new():
    return Image.new("RGBA", (N, N))

def put(img, x, y, color):
    x, y = round(x), round(y)
    if 0 <= x < N and 0 <= y < N:
        img.putpixel((x, y), color)

def outline(img, color=INK):
    out = img.copy()
    for y in range(N):
        for x in range(N):
            near = [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]
            if not img.getpixel((x, y))[3] and any(0 <= a < N and 0 <= b < N and img.getpixel((a, b))[3] for a, b in near):
                out.putpixel((x, y), color)
    return out

def strand(img, x, top, long, colors, phase, frame, reach):
    """Un ruban d'algue qui pend : le bas ondule plus que le haut."""
    for k in range(long):
        down = k / max(long, 12)
        wave = math.sin(math.tau * (frame / FRAMES - k / 18) + phase) * reach * down
        wide = 2 if k < long - 3 else 1
        for i in range(wide):
            tone = colors[2] if i == 0 and k % 5 else colors[1] if i == 0 else colors[0]
            put(img, x + wave + i, top + k, tone)
        if k % 6 == 4 and k < long - 2:  # une petite feuille
            put(img, x + wave + (-1 if k % 12 == 4 else wide), top + k, colors[1])
    put(img, x + wave, top + long - 1, colors[3])

def lump(img, left, right, top, colors, dice):
    """La touffe, pliee sur le bord du pont."""
    for x in range(left, right + 1):
        part = (x - left) / (right - left)
        high = round(2.4 * math.sin(math.pi * part) + dice.uniform(-0.4, 0.6))
        for y in range(top - high, top + 3):
            tone = 2 if y == top - high else 0 if y == top + 2 or dice.random() < 0.2 else 1
            put(img, x, y, colors[tone])
        if dice.random() < 0.25:
            put(img, x, top - high, colors[3])

def kelp(frame):
    """De longues algues, echouees sur le bord, qui pendent loin."""
    img, dice = new(), random.Random(3)
    for i, long in enumerate((11, 20, 14, 25, 17, 22, 9)):
        strand(img, 5 + i * 3.4, 4, long, BROWN if i in (2, 5) else WEED, i * 0.7, frame, 2.2)
    lump(img, 3, 28, 4, WEED, dice)
    return outline(img)

def fringe(frame):
    """Une frange plus courte."""
    img, dice = new(), random.Random(8)
    for i, long in enumerate((5, 9, 6, 12, 8, 14, 7, 10, 5)):
        strand(img, 2 + i * 3.1, 4, long, BROWN if i % 4 == 1 else WEED, i * 0.9, frame, 1.5)
    lump(img, 1, 30, 4, WEED, dice)
    return outline(img)

def drip(frame):
    """Quelques brins sous une plateforme."""
    img = new()
    for i, long in enumerate((6, 11, 8, 13, 5)):
        strand(img, 6 + i * 4.3, 0, long, BROWN if i == 2 else WEED, i * 1.1, frame, 1.8)
    return outline(img)

def heap(frame):
    """Un tas d'algues sur le pont ; ses brins fremissent."""
    img, dice = new(), random.Random(12)
    for i in range(7):
        x = 6 + i * 3.2
        tall = (4, 7, 9, 8, 10, 6, 4)[i]
        for k in range(tall):
            wave = math.sin(math.tau * frame / FRAMES + i) * 1.2 * (k / tall) ** 2 + (i - 3) * 0.16 * k
            colors = BROWN if i in (1, 4) else WEED
            put(img, x + wave, N - 1 - k, colors[3 if k == tall - 1 else 2 if k > 4 else 1])
            put(img, x + wave + 1, N - 1 - k, colors[0])
    for x in range(3, 29):
        high = round(4.5 * math.sin(math.pi * (x - 2) / 27) + dice.uniform(-0.5, 0.5))
        for k in range(high + 1):
            put(img, x, N - 1 - k, WEED[2 if k == high else 0 if dice.random() < 0.35 else 1])
    for x, y in ((9, 1), (17, 3), (23, 1)):  # des bulles de varech
        put(img, x, N - 2 - y, WEED[3])
    return outline(img)

def hole(number):
    """Une planche pourrie a cede : un trou noir, des echardes autour."""
    img, dice = new(), random.Random(40 + number)
    half, tall = dice.randint(6, 10), dice.choice((7, 7, 15))
    top = 16 - tall // 2
    for row in range(tall):
        # Le bois casse en dents.
        left, right = (16 - half - dice.randint(0, 3), 16 + half + dice.randint(0, 3))
        for x in range(left, right + 1):
            edge = x in (left, right)
            put(img, x, top + row, ROT if edge or row == 0 else HOLLOW)
        if row == tall - 1:
            for x in range(left, right + 1):
                put(img, x, top + row, WOOD if dice.random() < 0.6 else ROT)
        if dice.random() < 0.6:
            put(img, left - 1, top + row, PALE)
    if tall > 7:  # une latte tient encore
        for x in range(16 - half, 16 + half - dice.randint(2, 7)):
            put(img, x, 15, PALE)
            put(img, x, 16, WOOD)
            put(img, x, 17, ROT)
    for _ in range(dice.randint(2, 4)):  # de la mousse au bord du trou
        x = dice.randint(16 - half, 16 + half - 2)
        for k in range(dice.randint(2, 6)):
            put(img, x, top + tall - 1 + k, WEED[2 if k == 0 else 1])
            put(img, x + 1, top + tall - 1 + k, WEED[0])
    return img

def moss(number):
    """Une tache de mousse, qui a coule."""
    img, dice = new(), random.Random(70 + number)
    blobs = [(dice.uniform(9, 23), dice.uniform(10, 17), dice.uniform(3, 6)) for _ in range(5)]
    for y in range(N):
        for x in range(N):
            near = max(1 - math.hypot(x - a, (y - b) * 1.3) / r for a, b, r in blobs)
            if near > 0.25 or (near > 0 and dice.random() < 0.6):
                light = y < 13 and near > 0.3
                put(img, x, y, WEED[2 if light and dice.random() < 0.6 else 1 if near > 0.3 else 0])
    for a, b, r in blobs:
        for k in range(dice.randint(3, 11)):
            put(img, a, b + r * 0.6 + k, WEED[1 if k < 5 else 0])
    return img

def barnacles(number):
    """Des bernacles et des moules, accrochees au bois."""
    img, dice = new(), random.Random(100 + number)
    shell, shade, light = rgb("c8c4bc"), rgb("86808c"), rgb("f2eee4")
    for _ in range(dice.randint(6, 10)):
        x, y = round(dice.gauss(16, 5)), round(dice.gauss(16, 4))
        if dice.random() < 0.25:
            for i, j, color in ((0, 0, rgb("6a6c9c")), (1, 0, rgb("44446c")), (0, 1, rgb("44446c")), (1, 1, rgb("2c2844"))):
                put(img, x + i, y + j, color)
            continue
        for i, j, color in ((0, 0, light), (1, 0, shell), (2, 0, shell), (0, 1, shell), (1, 1, HOLLOW), (2, 1, shade), (0, 2, shade), (1, 2, shade), (2, 2, shade)):
            put(img, x + i, y + j, color)
    return img

def patch(number):
    """Une planche clouee de travers sur une fuite."""
    img, dice = new(), random.Random(130 + number)
    lean, long = dice.choice((-0.3, -0.18, 0.18, 0.3)), dice.randint(10, 13)
    for x in range(16 - long, 16 + long + 1):
        middle = 16 + (x - 16) * lean
        for k in range(-3, 4):
            if abs(x - 16) > long - 2 and dice.random() < 0.35:
                continue
            tone = PALE if k == -2 else ROT if abs(k) == 3 else WOOD
            if k == 1 and dice.random() < 0.4:
                tone = ROT
            put(img, x, middle + k, tone)
    for side in (-1, 1):
        for k in (-1, 1):
            x = 16 + side * (long - 3)
            put(img, x, 16 + (x - 16) * lean + k, rgb("c8ccd8"))
            put(img, x, 17 + (x - 16) * lean + k, rgb("9c4c2c"))  # la rouille coule
    for k in range(5):
        put(img, 14 + k, 17 + (k - 2) * lean - 4, WEED[2 if k % 2 else 1])
    return img

def slime(number):
    """La ligne d'eau : huit morceaux qui se suivent, au milieu de l'image."""
    img = new()
    for i in range(16):
        x = number * 16 + i
        turn = math.tau * x / (16 * FRAMES)
        high = 5.5 + 2 * math.sin(turn * 2) + 1.4 * math.sin(turn * 5 + 1) + 0.8 * math.sin(turn * 11 + 2)
        for k in range(round(high)):
            left = high - k
            speck = (x * 7 + k * 13) % 11
            if left < 1.5:
                color = WEED[2]
            elif left < 4:
                color = WEED[1] if speck else WEED[2]
            else:
                color = WEED[0] if speck % 3 else WEED[1]
            put(img, 8 + i, N - 1 - k, color[:3] + (215,))
    return img

# L'ordre de `Kind`.
KINDS = [kelp, fringe, drip, heap, hole, moss, barnacles, patch, slime]

if __name__ == "__main__":
    side = N + 2
    out = Image.new("RGBA", (side * FRAMES, side * len(KINDS)))
    for row, kind in enumerate(KINDS):
        for column in range(FRAMES):
            out.paste(kind(column), (column * side + 1, row * side + 1))
    out.save("assets/wreck.png", optimize=True)
