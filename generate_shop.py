"""Dessine l'echoppe (pip install pillow), dans assets/ui/ (voir
src/shop/stall.rs) :
- shop_wall.png : le mur de planches ;
- awning.png : une bande rouge et une bande claire du store ;
- sign.png : l'enseigne ; lantern.png : une lanterne ; shelf.png : une etagere ;
- booth.png et booth_front.png : la cabine d'essayage et son cadre ;
- curtain.png : un rideau."""
import math
import random
from PIL import Image, ImageDraw
from generate_bosses import outlined, relief
from generate_results import BRONZE, CREAM, DARK, DEEP, GOLD, INK, RED, SHINE, save, strip

WOOD, WOOD_LIGHT, WOOD_DARK = (150, 92, 54, 255), (190, 126, 74, 255), (98, 56, 44, 255)

def blend(a, b, part):
    return tuple(round(x + (y - x) * part) for x, y in zip(a[:3], b[:3])) + (255,)

def wall():
    """Des planches debout, plus claires pres des lanternes."""
    rng = random.Random(7)
    w, h = 640, 180
    img = Image.new("RGBA", (w, h))
    d = ImageDraw.Draw(img)
    x = 0
    while x < w:
        wide = rng.choice((14, 16, 18, 20))
        base = blend((72, 44, 58, 255), (86, 54, 64, 255), rng.random())
        d.rectangle((x, 0, x + wide - 1, h), base)
        d.line((x, 0, x, h), blend(base, (0, 0, 0), 0.45))
        d.line((x + 1, 0, x + 1, h), blend(base, (255, 210, 170), 0.12))
        for _ in range(3):  # les veines
            vx, vy = x + rng.randrange(4, wide - 2), rng.randrange(h)
            d.line((vx, vy, vx, vy + rng.randrange(8, 34)), blend(base, (0, 0, 0), 0.16))
        cut = rng.randrange(40, 150)
        d.line((x + 1, cut, x + wide - 1, cut), blend(base, (0, 0, 0), 0.4))
        for y in (cut - 3, cut + 3):
            d.point((x + wide // 2, y), (40, 26, 36, 255))
        x += wide
    # La lumiere des deux lanternes, en paliers.
    pixels = img.load()
    for y in range(h):
        for x in range(w):
            near = min(math.hypot(x - lx, (y - 32) * 1.1) for lx in (232, 408))
            level = max(0, 1 - near / 130)
            step = math.floor(level * 6 + (0.5 if (x + y) % 2 else 0)) / 6
            pixels[x, y] = blend(pixels[x, y], (255, 176, 96), 0.3 * step)
    # Le sol.
    d.rectangle((0, 166, w, h), (58, 34, 46, 255))
    d.rectangle((0, 163, w, 166), WOOD_DARK)
    d.line((0, 163, w, 163), WOOD)
    d.line((0, 167, w, 167), INK)
    return img

def awning():
    frames = []
    for main, dark in ((RED, DARK), ((250, 236, 208, 255), (214, 190, 170, 255))):
        img = Image.new("RGBA", (16, 24))
        d = ImageDraw.Draw(img)
        d.rectangle((0, 0, 15, 15), main)
        d.ellipse((0, 8, 15, 22), main)
        for x in range(16):
            for y in range(24):
                if img.getpixel((x, y))[3] and (y in (13, 14) or (y == 12 and x % 2)):
                    img.putpixel((x, y), dark)
        d.line((0, 0, 0, 15), dark)
        for x in range(16):  # le bord du feston
            below = [y for y in range(24) if img.getpixel((x, y))[3]]
            img.putpixel((x, max(below)), INK)
            img.putpixel((x, max(below) - 1), GOLD if main == RED else dark)
        frames.append(img)
    return strip(frames)

def planks(size, box, rows):
    img = Image.new("RGBA", size)
    d = ImageDraw.Draw(img)
    d.rounded_rectangle(box, 2, WOOD)
    img = relief(img)
    d = ImageDraw.Draw(img)
    left, top, right, bottom = box
    for i in range(1, rows):
        y = top + (bottom - top) * i // rows
        d.line((left, y, right, y), WOOD_DARK)
        d.line((left, y + 1, right, y + 1), WOOD_LIGHT)
    return img

def sign():
    w, h = 176, 34
    img = planks((w, h), (18, 2, w - 19, 27), 3)
    d = ImageDraw.Draw(img)
    rng = random.Random(3)
    for _ in range(12):
        x, y = rng.randrange(24, w - 40), rng.randrange(4, 26)
        d.line((x, y, x + rng.randrange(4, 12), y), (128, 76, 48, 255))
    d.rectangle((20, 4, w - 21, 25), None, GOLD)
    for x, y in ((20, 4), (w - 21, 4), (20, 25), (w - 21, 25)):
        d.rectangle((x - 1, y - 1, x + 1, y + 1), GOLD, BRONZE)
    # Deux petits sacs de chaque cote.
    img = outlined(img)
    for x in (3, w - 15):
        bag = Image.new("RGBA", (w, h))
        b = ImageDraw.Draw(bag)
        b.polygon([(x + 1, 13), (x + 10, 13), (x + 11, 25), (x, 25)], RED)
        bag = outlined(relief(bag))
        b = ImageDraw.Draw(bag)
        b.arc((x + 2, 7, x + 9, 17), 180, 360, INK)
        b.rectangle((x + 4, 17, x + 7, 20), GOLD)
        img.alpha_composite(bag)
    return img

def lantern():
    img = Image.new("RGBA", (18, 28))
    d = ImageDraw.Draw(img)
    d.rectangle((4, 11, 13, 22), (255, 196, 84, 255))
    d.polygon([(8, 5), (9, 5), (15, 11), (2, 11)], (92, 80, 108, 255))
    d.rectangle((3, 22, 14, 24), (92, 80, 108, 255))
    img = outlined(relief(img))
    d = ImageDraw.Draw(img)
    d.rectangle((7, 14, 10, 21), SHINE)
    d.rectangle((8, 12, 9, 20), (255, 255, 240, 255))
    for x in (5, 12):
        d.line((x, 12, x, 21), (92, 80, 108, 255))
    for y in range(0, 5):  # la chaine
        d.point((8 + y % 2, y), GOLD if y % 2 else BRONZE)
    return img

def shelf():
    img = Image.new("RGBA", (156, 9))
    d = ImageDraw.Draw(img)
    d.rectangle((1, 1, 154, 4), WOOD)
    for x in (14, 138):
        d.polygon([(x - 3, 5), (x + 3, 5), (x, 8)], BRONZE)
    img = outlined(relief(img))
    d = ImageDraw.Draw(img)
    d.line((2, 1, 153, 1), WOOD_LIGHT)
    for x in range(9, 150, 23):
        d.line((x, 3, x + 9, 3), WOOD_DARK)
    return img

def booth():
    w, h = 115, 109
    back = Image.new("RGBA", (w, h))
    d = ImageDraw.Draw(back)
    d.rectangle((5, 7, w - 6, h - 6), (52, 38, 78, 255))
    # Un papier peint a petites pattes.
    for row, y in enumerate(range(12, 80, 12)):
        for x in range(10 + row % 2 * 8, w - 8, 16):
            for dx, dy in ((0, 1), (1, 0), (2, 1), (0, 3), (1, 3), (2, 3), (1, 2)):
                d.point((x + dx, y + dy), (68, 50, 98, 255))
    # Le faisceau de lumiere.
    light = Image.new("RGBA", (w, h))
    b = ImageDraw.Draw(light)
    for grow, alpha in ((0, 26), (-8, 26)):
        layer = Image.new("RGBA", (w, h))
        ImageDraw.Draw(layer).polygon([(48 - grow // 2, 8), (66 + grow // 2, 8), (97 + grow, 90), (17 - grow, 90)], (255, 226, 160, alpha))
        light.alpha_composite(layer)
    back.alpha_composite(light)
    d = ImageDraw.Draw(back)
    d.rectangle((5, 84, w - 6, h - 6), WOOD_DARK)
    d.line((5, 84, w - 6, 84), INK)
    d.line((5, 85, w - 6, 85), WOOD)
    for x in range(12, w - 6, 15):
        d.line((x, 86, x + (x - 57) // 6, h - 6), (78, 44, 40, 255))
    # L'estrade ronde.
    stage = Image.new("RGBA", (w, h))
    s = ImageDraw.Draw(stage)
    s.ellipse((14, 87, 100, 101), DARK)
    s.rectangle((14, 88, 100, 94), DARK)
    s.ellipse((14, 81, 100, 95), RED)
    stage = outlined(stage)
    s = ImageDraw.Draw(stage)
    s.ellipse((19, 83, 95, 93), None, GOLD)
    for i in range(9):
        a = math.pi * (i + 1) / 10
        x, y = 57 + 42 * math.cos(a), 91 + 7 * math.sin(a)
        s.rectangle((round(x), round(y) + 1, round(x) + 1, round(y) + 2), GOLD)
    back.alpha_composite(stage)
    front = Image.new("RGBA", (w, h))
    d = ImageDraw.Draw(front)
    d.rounded_rectangle((1, 3, w - 2, h - 2), 4, (214, 150, 44, 255))
    front = relief(front)
    d = ImageDraw.Draw(front)
    d.rectangle((6, 9, w - 7, h - 7), (0, 0, 0, 0))
    front = outlined(front)
    d = ImageDraw.Draw(front)
    # Des ampoules tout autour.
    for x in range(10, w - 8, 12):
        d.rectangle((x, 5, x + 1, 6), SHINE)
        d.rectangle((x, h - 5, x + 1, h - 4), SHINE)
    for y in range(17, h - 10, 12):
        d.rectangle((3, y, 4, y + 1), SHINE)
        d.rectangle((w - 5, y, w - 4, y + 1), SHINE)
    # Le petit rideau du haut.
    for i in range(9):
        x = 6 + round(i * 103 / 9)
        d.pieslice((x, 1, x + 11, 19), 0, 180, RED if i % 2 else DARK, INK)
    d.rectangle((6, 9, w - 7, 10), GOLD)
    d.line((6, 11, w - 7, 11), BRONZE)
    return back, front

def curtain():
    w, h = 54, 94
    img = Image.new("RGBA", (w, h))
    for x in range(w):
        fold = math.sin(x / w * math.tau * 5)
        color = RED if fold > 0.35 else DARK if fold > -0.55 else DEEP
        for y in range(h - 1 - (1 if fold > 0 else 0)):
            img.putpixel((x, y), color)
    d = ImageDraw.Draw(img)
    for x in range(w):
        if img.getpixel((x, h - 5))[3]:
            img.putpixel((x, h - 6), GOLD)
            img.putpixel((x, h - 5), BRONZE)
    d.line((w - 1, 0, w - 1, h), INK)
    d.line((w - 2, 0, w - 2, h - 2), GOLD)
    return img

if __name__ == "__main__":
    save(wall(), "shop_wall")
    save(awning(), "awning")
    save(sign(), "sign")
    save(lantern(), "lantern")
    save(shelf(), "shelf")
    back, front = booth()
    save(back, "booth")
    save(front, "booth_front")
    save(curtain(), "curtain")
