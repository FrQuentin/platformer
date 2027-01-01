"""Dessine le broyeur de l'usine (pip install pillow), voir src/scrap.rs :
- assets/roller.png : un rouleau a dents qui tourne, en huit images. Son voisin
  est la meme image retournee : il tourne dans l'autre sens ;
- assets/grinder.png : son socle (bout gauche, milieu, bout droit) ;
- assets/grinder_face.png : il attend, puis il mache (deux images) ;
- assets/chute.png : la goulotte au repos, puis quand elle va lacher ;
- assets/scrap.png : la ferraille."""
import math
from PIL import Image, ImageDraw
from generate_traps import INK, WHITE, mix, put, rgb, sheet

LIGHT, FACE, SHADE, DEEP = map(rgb, ("d0d8e8", "8a94aa", "5c657c", "3c4356"))
YELLOW, BLACK = rgb("ffc83c"), rgb("30343e")
RED, HOT = rgb("ff5a3c"), rgb("ffd24a")
RUST, RUST_LIGHT, RUST_DEEP = map(rgb, ("b06038", "e0945c", "74382c"))
TEETH = 6

def roller(i, n=24):
    """Un sixieme de tour en huit images : la boucle ne se voit pas."""
    img = Image.new("RGBA", (n, n))
    c, turn = (n - 1) / 2, math.tau / TEETH * i / 8
    for y in range(n):
        for x in range(n):
            dx, dy = x - c, y - c
            far = math.hypot(dx, dy)
            # Des dents penchees : un cote droit, l'autre en pente.
            part = ((math.atan2(dy, dx) - turn) / (math.tau / TEETH)) % 1
            edge = 7.2 + 4.3 * max(0.0, 1 - part / 0.62)
            if far > edge:
                continue
            lit = -(dx + dy) / (far + 0.1)
            if far > edge - 1.1:
                color = INK
            elif far > 7:
                color = WHITE if lit > 0 else LIGHT
            elif far > 5.8:
                color = SHADE
            elif far > 2.6:
                color = FACE if lit > 0.2 else mix(FACE, SHADE, 0.6)
            else:
                color = INK if far > 1.5 else RED
            put(img, x, y, color)
    for k in range(3):  # des boulons, pour le voir tourner
        a = turn + math.tau * k / 3
        put(img, c + 4.2 * math.cos(a), c + 4.2 * math.sin(a), DEEP)
    return img

def base(part, w=16, h=24):
    img = Image.new("RGBA", (w, h))
    d = ImageDraw.Draw(img)
    d.rectangle([0, 3, w - 1, h - 1], fill=FACE)
    d.line([0, 3, w - 1, 3], fill=INK)
    for y in range(4, 8):
        for x in range(w):
            put(img, x, y, YELLOW if (x + y) // 4 % 2 else BLACK)
    d.line([0, 8, w - 1, 8], fill=INK)
    d.line([0, 9, w - 1, 9], fill=LIGHT)
    d.rectangle([0, h - 3, w - 1, h - 2], fill=SHADE)
    d.line([0, h - 1, w - 1, h - 1], fill=INK)
    if part != 1:
        x = 0 if part == 0 else w - 1
        side = 1 if part == 0 else -1
        d.line([x, 3, x, h - 1], fill=INK)
        d.line([x + side, 9, x + side, h - 3], fill=LIGHT if part == 0 else SHADE)
        for y in (12, 18):
            a = x + 3 * side
            d.rectangle([min(a, a + side), y, max(a, a + side), y + 1], fill=SHADE)
            put(img, min(a, a + side), y, WHITE)
    return img

def face(mood, w=36, h=13):
    """Deux yeux, et une grille qui s'ouvre quand il mache."""
    img = Image.new("RGBA", (w, h))
    d = ImageDraw.Draw(img)
    for side in (0, 1):
        at = lambda x: w - 1 - x if side else x
        box = lambda x0, y0, x1, y1, c: d.rectangle([min(at(x0), at(x1)), y0, max(at(x0), at(x1)), y1], fill=c)
        box(1, 1, 9, 9, DEEP)
        glow = HOT if mood else RED
        box(2, 3, 8, 8, glow)
        box(2, 8, 8, 8, mix(glow, DEEP, 0.4))
        box(5, 4 + (mood == 2), 6, 6 + (mood == 2), INK)
        for k in range(8):  # le sourcil fronce
            box(1 + k, 1, 1 + k, max(1, 1 + k // 2 - (mood == 2)), INK)
    top, low = (4, 9) if mood == 0 else (2, 11) if mood == 1 else (5, 9)
    d.rectangle([12, top, w - 13, low], fill=INK)
    for x in range(13, w - 13):
        if x % 3:
            put(img, x, top + 1, WHITE)
            put(img, x, low - 1, WHITE)
    return img

def chute(warn, w=32, h=22):
    img = Image.new("RGBA", (w, h))
    d = ImageDraw.Draw(img)
    d.rectangle([11, 0, 20, 4], fill=SHADE, outline=INK)
    d.line([12, 1, 12, 4], fill=LIGHT)
    d.polygon([(3, 4), (28, 4), (28, 9), (24, 19), (7, 19), (3, 9)], fill=FACE, outline=INK)
    d.line([4, 5, 27, 5], fill=LIGHT)
    d.line([4, 6, 4, 9], fill=LIGHT)
    d.line([27, 6, 27, 9], fill=SHADE)
    for y in range(7, 10):
        for x in range(6, 26):
            put(img, x, y, YELLOW if (x + y) // 3 % 2 else BLACK)
    d.rectangle([6, 18, 25, 21], fill=DEEP, outline=INK)
    d.line([7, 19, 24, 19], fill=SHADE)
    d.ellipse([13, 11, 18, 16], fill=HOT if warn else rgb("7a2c2c"), outline=INK)
    put(img, 15, 12, WHITE if warn else RED)
    return img

def scrap(kind):
    img = Image.new("RGBA", (16, 16))
    d = ImageDraw.Draw(img)
    if kind == 0:  # un engrenage rouille
        for y in range(16):
            for x in range(16):
                dx, dy = x - 7.5, y - 7.5
                far, a = math.hypot(dx, dy), math.atan2(dy, dx)
                edge = 7.9 if math.cos(a * 8) > -0.1 else 6.1
                if 2 < far <= edge:
                    put(img, x, y, INK if far > edge - 1.1 or far < 3 else RUST_LIGHT if dx + dy < -2 else RUST if dx + dy < 5 else RUST_DEEP)
    elif kind == 1:  # la tete d'un vieux robot
        d.rectangle([1, 4, 14, 15], fill=FACE, outline=INK)
        d.line([2, 5, 13, 5], fill=LIGHT)
        d.rectangle([2, 12, 13, 14], fill=SHADE)
        for x in (3, 9):
            d.rectangle([x, 7, x + 3, 10], fill=INK)
        for k in range(4):  # un oeil en croix, l'autre eteint
            put(img, 3 + k, 7 + k, RED)
            put(img, 6 - k, 7 + k, RED)
        for x in range(4, 12, 2):
            put(img, x, 13, INK)
        d.line([7, 1, 7, 3], fill=INK)
        d.line([8, 3, 10, 1], fill=INK)
        for x, y in ((12, 5), (12, 6), (11, 7), (13, 11)):
            put(img, x, y, RUST)
    else:  # des toles tordues, pleines de pointes
        d.polygon([(0, 15), (2, 6), (5, 9), (7, 0), (10, 7), (14, 3), (15, 15)], fill=SHADE, outline=INK)
        d.polygon([(3, 14), (7, 4), (9, 14)], fill=FACE)
        d.polygon([(9, 14), (13, 7), (14, 14)], fill=RUST)
        d.line([13, 7, 14, 13], fill=RUST_LIGHT)
        d.line([7, 4, 4, 13], fill=LIGHT)
        d.line([1, 14, 14, 14], fill=RUST_DEEP)
        d.line([0, 15, 15, 15], fill=INK)
    return img

if __name__ == "__main__":
    sheet("roller", [[roller(i) for i in range(8)]])
    sheet("grinder", [[base(part) for part in range(3)]])
    sheet("grinder_face", [[face(mood) for mood in range(3)]])
    sheet("chute", [[chute(False), chute(True)]])
    sheet("scrap", [[scrap(kind) for kind in range(3)]])
    print("Le broyeur est genere dans assets/")
