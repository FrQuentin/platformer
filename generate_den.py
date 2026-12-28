"""Dessine la tanière de Kuro (pip install pillow), dans assets/den/ (voir
src/den.rs) :
- claws.png : trois coups de griffe sur un mur qui a l'air plein ;
- back.png : le mur du fond ; mural.png : son dessin a la craie ;
- tablet.png : la pierre gravee ; scarf.png : une vieille echarpe ;
- candle.png : une bougie violette, en quatre images ;
- slab.png : la pierre ou s'affiche son message (l'interface l'etire) ;
- paw.png : sa signature."""
import math
import os
import random
from PIL import Image, ImageDraw
from generate_bosses import outlined, relief
from generate_hero import FIRST, HEIGHT, WIDTH

OUT = "assets/den"
INK = (28, 18, 40, 255)
VIOLET, LILAC, DEEP = (150, 76, 230, 255), (214, 160, 255, 255), (84, 40, 140, 255)

def save(img, name):
    img.save(f"{OUT}/{name}.png")

def claws():
    img = Image.new("RGBA", (16, 32))
    d = ImageDraw.Draw(img)
    for x, top, long in ((3, 6, 17), (7, 3, 23), (11, 7, 16)):
        for i in range(long):
            px = x + round(i * 0.14)
            wide = 1 if 2 < i < long - 3 else 0
            d.line((px, top + i, px + wide, top + i), (64, 30, 60, 210))
            if wide:
                d.point((px + wide + 1, top + i), (255, 240, 214, 110))
    return img

def back():
    rng = random.Random(4)
    img = Image.new("RGBA", (32, 32), (46, 34, 66, 255))
    d = ImageDraw.Draw(img)
    for row in range(4):
        x = -8 * (row % 2)
        while x < 32:
            shade = rng.randrange(-5, 6)
            d.rectangle((x + 1, row * 8 + 1, x + 14, row * 8 + 6), (58 + shade, 44 + shade, 82 + shade, 255))
            d.line((x + 1, row * 8 + 1, x + 14, row * 8 + 1), (72 + shade, 56 + shade, 98 + shade, 255))
            x += 16
    return img

def chalk(shape, color, rng):
    """Les contours d'un personnage, a la craie : le trait saute par endroits."""
    solid = shape.getchannel("A").load()
    w, h = shape.size
    out = Image.new("RGBA", (w, h))
    for y in range(h):
        for x in range(w):
            if not solid[x, y]:
                continue
            edge = any(not (0 <= x + a < w and 0 <= y + b < h) or not solid[x + a, y + b] for a, b in ((1, 0), (-1, 0), (0, 1), (0, -1)))
            if edge and rng.random() < 0.9:
                out.putpixel((x, y), color)
            elif not edge and (x + y) % 4 == 0 and rng.random() < 0.6:
                out.putpixel((x, y), color[:3] + (110,))
    return out

def mural():
    """Un petit renard, un grand, et la Flamme qui n'eclaire que le petit."""
    rng = random.Random(2)
    img = Image.new("RGBA", (120, 54))
    d = ImageDraw.Draw(img)
    hero = Image.open("assets/hero.png").convert("RGBA").crop((FIRST["assis"] * WIDTH, 0, (FIRST["assis"] + 1) * WIDTH, HEIGHT))
    kuro = Image.open("assets/story/kuro.png").convert("RGBA").crop((0, 0, 48, 48)).transpose(Image.FLIP_LEFT_RIGHT)
    img.alpha_composite(chalk(hero, (255, 170, 96, 255), rng), (4, 26))
    img.alpha_composite(chalk(kuro, (190, 130, 255, 255), rng), (72, 3))
    blue = (120, 200, 255, 255)
    for part in (1, 0.5):
        points = []
        for i in range(24):
            a = math.tau * i / 24
            up = (1 - math.cos(a)) / 2
            points.append((56 + 7 * part * math.sin(a) * (1 - up * 0.75), 40 - 26 * part * up))
        d.line(points + points[:1], blue)
    d.line((47, 42, 65, 42), (200, 196, 220, 255))
    d.line((50, 43, 50, 49), (200, 196, 220, 255))
    d.line((62, 43, 62, 49), (200, 196, 220, 255))
    for k in range(5):  # ses rayons, tous du meme cote
        a = math.radians(158 + 13 * k)
        for r in range(12, 21, 2):
            d.point((56 + r * math.cos(a), 28 - r * math.sin(a) * 0.9 + 4), (170, 225, 255, 255))
    d.line([(x, 50 + (x // 9) % 2) for x in range(0, 120)], (150, 140, 176, 160))
    return img

def tablet():
    img = Image.new("RGBA", (26, 30))
    d = ImageDraw.Draw(img)
    d.rounded_rectangle((3, 1, 22, 27), 6, (120, 110, 150, 255))
    d.rectangle((1, 24, 24, 28), (98, 88, 128, 255))
    img = outlined(relief(img))
    d = ImageDraw.Draw(img)
    for y, long in ((7, 10), (11, 12), (15, 11), (19, 6)):
        d.line((7, y, 7 + long, y), VIOLET if y % 8 == 7 else DEEP)
        for x in (10, 14, 17):
            if x < 7 + long:
                d.point((x, y), (120, 110, 150, 255))
    return img

def scarf():
    """Du meme bleu que celle de Kitsu, mais passe et dechire."""
    img = Image.new("RGBA", (16, 24))
    d = ImageDraw.Draw(img)
    d.polygon([(6, 3), (10, 3), (12, 10), (11, 20), (9, 17), (8, 21), (6, 18), (4, 19), (4, 10)], (62, 122, 132, 255))
    d.line((8, 5, 8, 15), (44, 90, 104, 255))
    img = outlined(img)
    d = ImageDraw.Draw(img)
    d.rectangle((7, 1, 8, 3), (206, 196, 220, 255), INK)
    return img

def candle(i):
    img = Image.new("RGBA", (24, 32))
    glow = (170, 90, 255)
    pixels = img.load()
    for y in range(32):
        for x in range(24):
            far = math.hypot(x - 11.5, y - 13)
            for radius, alpha in ((5, 84), (8, 50), (10.4 + 0.7 * (i % 2), 26)):
                if far < radius:
                    pixels[x, y] = glow + (alpha,)
                    break
    shape = Image.new("RGBA", (24, 32))
    d = ImageDraw.Draw(shape)
    d.rectangle((9, 20, 14, 30), (226, 214, 236, 255))
    d.line((9, 20 + i % 2, 9, 25), (255, 255, 255, 255))
    d.line((14, 21, 14, 30), (170, 152, 196, 255))
    d.rectangle((6, 29, 17, 30), (98, 88, 128, 255))
    shape = outlined(shape)
    img.alpha_composite(shape)
    d = ImageDraw.Draw(img)
    lean = (0, 1, 0, -1)[i]
    d.polygon([(9, 17), (14, 17), (12 + lean, 8 + i % 2)], VIOLET)
    d.polygon([(10, 17), (13, 17), (12 + lean, 12)], LILAC)
    d.point((11, 17), (255, 255, 255, 255))
    return img

def slab():
    """Une pierre de 24 pixels, agrandie quatre fois."""
    img = Image.new("RGBA", (24, 24))
    d = ImageDraw.Draw(img)
    d.rounded_rectangle((0, 0, 23, 23), 3, INK)
    d.rounded_rectangle((1, 1, 22, 22), 2, (116, 104, 148, 255))
    d.rectangle((2, 3, 22, 22), (84, 74, 114, 255))
    d.rectangle((3, 3, 20, 20), (52, 42, 76, 255))
    d.line((3, 3, 20, 3), INK)
    d.line((3, 3, 3, 20), INK)
    return img.resize((96, 96), Image.NEAREST)

def paw():
    img = Image.new("RGBA", (12, 12))
    d = ImageDraw.Draw(img)
    d.ellipse((3, 5, 8, 10), VIOLET)
    for x, y in ((1, 4), (3, 1), (7, 1), (9, 4)):
        d.rectangle((x, y, x + 1, y + 2), VIOLET)
    return img

if __name__ == "__main__":
    os.makedirs(OUT, exist_ok=True)
    save(claws(), "claws")
    save(back(), "back")
    save(mural(), "mural")
    save(tablet(), "tablet")
    save(scarf(), "scarf")
    sheet = Image.new("RGBA", (96, 32))
    for i in range(4):
        sheet.paste(candle(i), (24 * i, 0))
    save(sheet, "candle")
    save(slab(), "slab")
    save(paw(), "paw")
