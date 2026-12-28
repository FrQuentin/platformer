"""Dessine l'atelier de "Mes niveaux" (pip install pillow), dans assets/ui/
(voir src/workshop/room.rs) :
- workshop_wall.png : le mur de planches bleues, et le bord de l'etabli ;
- workshop_sign.png : l'enseigne ;
- tools.png : quatre outils pendus a leur clou ;
- drafting.png : la planche a dessin et son papier bleu ;
- cork.png : le tableau de liege ;
- pins.png : quatre punaises."""
import math
import random
from PIL import Image, ImageDraw
from generate_bosses import outlined, relief
from generate_results import BRONZE, DARK, GOLD, INK, RED, save, strip
from generate_shop import WOOD, WOOD_LIGHT, blend

PAPER, PAPER_LIGHT, PAPER_DARK = (44, 88, 150, 255), (70, 118, 180, 255), (32, 66, 122, 255)
STEEL, STEEL_LIGHT, STEEL_DARK = (150, 164, 186, 255), (206, 218, 232, 255), (98, 108, 136, 255)

def wall():
    """Des planches couchees, peintes en bleu canard."""
    rng = random.Random(5)
    w, h, floor = 640, 180, 163
    img = Image.new("RGBA", (w, h))
    d = ImageDraw.Draw(img)
    for y in range(0, floor, 15):
        x = -rng.randrange(80)
        while x < w:
            wide = rng.randrange(70, 150)
            base = blend((40, 72, 86, 255), (48, 84, 98, 255), rng.random())
            d.rectangle((x, y, x + wide - 1, y + 14), base)
            d.line((x, y, x + wide - 1, y), blend(base, (255, 255, 255), 0.12))
            d.line((x, y + 14, x + wide - 1, y + 14), blend(base, (0, 0, 0), 0.45))
            d.line((x + wide - 1, y, x + wide - 1, y + 14), blend(base, (0, 0, 0), 0.4))
            for nail in (x + 3, x + wide - 5):
                d.point((nail, y + 7), (24, 40, 54, 255))
            for _ in range(3):  # les veines
                vx, vy = x + rng.randrange(8, wide - 24), y + rng.randrange(3, 12)
                d.line((vx, vy, vx + rng.randrange(8, 22), vy), blend(base, (0, 0, 0), 0.14))
            x += wide
    # La lumiere d'une lampe au-dessus de la planche, en paliers.
    pixels = img.load()
    for y in range(floor):
        for x in range(w):
            near = min(math.hypot(x - lx, (y - 50) * 1.2) for lx in (231, 387))
            level = max(0, 1 - near / 140)
            step = math.floor(level * 6 + (0.5 if (x + y) % 2 else 0)) / 6
            pixels[x, y] = blend(pixels[x, y], (255, 220, 150), 0.24 * step)
    # Le bord de l'etabli.
    d.rectangle((0, floor, w, h), (84, 50, 44, 255))
    d.rectangle((0, floor, w, floor + 4), WOOD)
    d.line((0, floor, w, floor), INK)
    d.line((0, floor + 1, w, floor + 1), WOOD_LIGHT)
    d.line((0, floor + 5, w, floor + 5), INK)
    for _ in range(60):
        x, y = rng.randrange(w), rng.randrange(floor + 8, h)
        d.line((x, y, x + rng.randrange(8, 26), y), (70, 40, 38, 255))
    return img

def grid(d, box, step):
    """Le quadrillage du papier bleu."""
    left, top, right, bottom = box
    for i, x in enumerate(range(left + step, right, step)):
        d.line((x, top, x, bottom), blend(PAPER, PAPER_LIGHT, 0.55 if i % 4 == 3 else 0.25))
    for i, y in enumerate(range(top + step, bottom, step)):
        d.line((left, y, right, y), blend(PAPER, PAPER_LIGHT, 0.55 if i % 4 == 3 else 0.25))

def sign():
    w, h = 176, 34
    img = Image.new("RGBA", (w, h))
    d = ImageDraw.Draw(img)
    d.rounded_rectangle((18, 2, w - 19, 27), 2, WOOD)
    img = outlined(relief(img))
    d = ImageDraw.Draw(img)
    d.rectangle((21, 5, w - 22, 24), PAPER)
    grid(d, (21, 5, w - 22, 24), 5)
    d.rectangle((21, 5, w - 22, 24), None, INK)
    for x in (24, w - 25):
        for y in (8, 21):
            d.rectangle((x - 1, y - 1, x, y), GOLD)
    # Un crayon a gauche, un pinceau a droite.
    left = Image.new("RGBA", (w, h))
    d = ImageDraw.Draw(left)
    d.rectangle((4, 8, 10, 23), (245, 170, 40, 255))
    d.rectangle((4, 3, 10, 5), (236, 120, 140, 255))
    d.rectangle((4, 6, 10, 7), STEEL)
    d.polygon([(4, 24), (10, 24), (7, 31)], (246, 214, 168, 255))
    left = outlined(left)
    d = ImageDraw.Draw(left)
    d.line((6, 8, 6, 23), (255, 214, 96, 255))
    d.line((9, 8, 9, 23), (206, 126, 24, 255))
    d.rectangle((6, 29, 8, 30), INK)
    right = Image.new("RGBA", (w, h))
    d = ImageDraw.Draw(right)
    d.rectangle((w - 9, 15, w - 7, 31), WOOD)
    d.rectangle((w - 11, 11, w - 5, 14), STEEL)
    d.polygon([(w - 11, 10), (w - 5, 10), (w - 5, 6), (w - 8, 1), (w - 11, 6)], RED)
    right = outlined(right)
    d = ImageDraw.Draw(right)
    d.line((w - 9, 15, w - 9, 30), WOOD_LIGHT)
    d.line((w - 10, 6, w - 10, 9), (246, 110, 104, 255))
    d.line((w - 10, 12, w - 6, 12), STEEL_LIGHT)
    img.alpha_composite(left)
    img.alpha_composite(right)
    return img

def tool(draw):
    """Un outil, pendu par le haut."""
    img = Image.new("RGBA", (20, 34))
    draw(ImageDraw.Draw(img))
    img = outlined(relief(img))
    d = ImageDraw.Draw(img)
    d.rectangle((9, 1, 10, 2), GOLD)
    d.point((10, 2), BRONZE)
    return img

def hammer(d):
    d.rectangle((8, 11, 11, 32), WOOD)
    d.rectangle((2, 4, 15, 10), STEEL)
    d.polygon([(15, 4), (18, 6), (15, 8)], STEEL_DARK)
    d.rectangle((8, 24, 11, 32), RED)

def saw(d):
    d.rounded_rectangle((4, 2, 15, 11), 3, (214, 130, 60, 255))
    d.rectangle((8, 5, 11, 8), (0, 0, 0, 0))
    d.polygon([(4, 12), (15, 12), (11, 32), (7, 32)], STEEL_LIGHT)
    for y in range(14, 31, 3):
        d.point((round(15 - (y - 12) * 0.2), y), (0, 0, 0, 0))

def square(d):
    d.polygon([(6, 3), (11, 3), (17, 32), (6, 32)], GOLD)
    d.polygon([(9, 18), (11, 28), (9, 28)], (0, 0, 0, 0))

def roller(d):
    d.rectangle((2, 24, 17, 31), (92, 190, 110, 255))
    d.rectangle((8, 2, 11, 14), DARK)
    d.rectangle((9, 15, 10, 18), STEEL)
    d.rectangle((9, 18, 18, 19), STEEL)
    d.rectangle((17, 18, 18, 27), STEEL)

def drafting():
    w, h = 128, 118
    img = Image.new("RGBA", (w, h))
    d = ImageDraw.Draw(img)
    d.rounded_rectangle((1, 1, w - 2, h - 2), 2, WOOD)
    img = outlined(relief(img))
    d = ImageDraw.Draw(img)
    d.rectangle((4, 4, w - 5, h - 5), PAPER, INK)
    grid(d, (5, 5, w - 6, h - 6), 6)
    d.line((5, 5, w - 6, 5), PAPER_DARK)
    d.line((5, 5, 5, h - 6), PAPER_DARK)
    # Quatre bouts de ruban adhesif.
    tape = (240, 222, 160, 255)
    for flip_x in (lambda x: x, lambda x: w - 1 - x):
        for flip_y in (lambda y: y, lambda y: h - 1 - y):
            points = [(2, 9), (9, 2), (12, 5), (5, 12)]
            d.polygon([(flip_x(x), flip_y(y)) for x, y in points], tape, (204, 178, 112, 255))
    return img

def cork():
    w, h = 174, 98
    img = Image.new("RGBA", (w, h))
    d = ImageDraw.Draw(img)
    d.rounded_rectangle((1, 1, w - 2, h - 2), 1, WOOD)
    img = outlined(relief(img))
    d = ImageDraw.Draw(img)
    base = (196, 142, 92, 255)
    d.rectangle((4, 4, w - 5, h - 5), base, INK)
    rng = random.Random(4)
    for _ in range(1500):
        x, y = rng.randrange(5, w - 5), rng.randrange(5, h - 5)
        color = rng.choice(((178, 124, 78), (212, 160, 108), (164, 110, 70), (206, 152, 100)))
        d.line((x, y, min(x + rng.randrange(2), w - 6), y), color + (255,))
    d.line((5, 5, w - 6, 5), (132, 86, 60, 255))
    d.line((5, 6, w - 6, 6), (160, 108, 72, 255))
    d.line((5, 5, 5, h - 6), (132, 86, 60, 255))
    return img

def pin(color):
    img = Image.new("RGBA", (9, 9))
    ImageDraw.Draw(img).ellipse((1, 1, 7, 7), color)
    img = outlined(img)
    d = ImageDraw.Draw(img)
    d.arc((1, 1, 7, 7), 20, 160, blend(color, (0, 0, 0), 0.35))
    d.rectangle((3, 3, 4, 4), blend(color, (255, 255, 255), 0.7))
    return img

if __name__ == "__main__":
    save(wall(), "workshop_wall")
    save(sign(), "workshop_sign")
    save(strip([tool(draw) for draw in (hammer, saw, square, roller)]), "tools")
    save(drafting(), "drafting")
    save(cork(), "cork")
    colors = (RED, (60, 150, 220, 255), (90, 180, 90, 255), GOLD)
    save(strip([pin(color) for color in colors]), "pins")
