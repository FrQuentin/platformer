"""Dessine l'ecran de bienvenue (pip install pillow), dans assets/ui/ (voir
src/lesson/welcome.rs) : le campement de Barnabe, au petit matin.
- welcome_wall.png : la prairie, sa tente et son arbre ;
- welcome_sign.png : l'enseigne ;
- welcome_scroll.png : le parchemin ou il parle ;
- welcome_post.png : le poteau qui porte les choix."""
import math
import random
from PIL import Image, ImageDraw
from generate_bosses import outlined, relief
from generate_gates import ABOVE, BLACK, LIGHT, dithered, pine, ridge
from generate_results import GOLD, INK, save
from generate_shop import WOOD, WOOD_DARK, WOOD_LIGHT, blend

# La ligne de l'herbe, sous le haut de l'ecran.
GROUND = 112
GRASS, GRASS_LIGHT, GRASS_DARK = (104, 178, 88, 255), (158, 212, 104, 255), (70, 136, 82, 255)
CLOTH, CLOTH_DARK, CREAM = (76, 140, 124, 255), (48, 98, 96, 255), (250, 238, 208, 255)
BARK = (112, 72, 56, 255)
LEAF, LEAF_LIGHT, LEAF_DARK = (92, 164, 84, 255), (150, 206, 98, 255), (52, 116, 82, 255)
PAPER, PAPER_LIGHT, PAPER_DARK = (246, 226, 180, 255), (255, 242, 210, 255), (206, 170, 116, 255)

def cloud(d, x, y, wide):
    for dx, dy, part in ((0, 0, 1), (wide * 0.18, -4, 0.55), (wide * 0.42, -7, 0.3)):
        long = wide * part
        d.rounded_rectangle((x + dx, y + dy, x + dx + long, y + dy + 6), 3, (255, 250, 240, 255))
    d.line((x + 3, y + 6, x + wide - 3, y + 6), (226, 226, 232, 255))

def tree(img, x, floor, size, rng):
    """Un grand arbre rond."""
    layer = Image.new("RGBA", img.size)
    d = ImageDraw.Draw(layer)
    d.polygon([(x - 5 * size, floor), (x - 3 * size, floor - 40 * size), (x + 3 * size, floor - 40 * size),
               (x + 5 * size, floor)], BARK)
    d.line((x, floor - 30 * size, x - 20 * size, floor - 52 * size), BARK, round(3 * size))
    img.alpha_composite(outlined(relief(layer)))
    layer = Image.new("RGBA", img.size)
    d = ImageDraw.Draw(layer)
    spots = [(0, -70, 24), (-24, -62, 17), (24, -62, 17), (-12, -84, 16), (14, -84, 15), (-36, -54, 10), (37, -53, 10)]
    spots = [(x + dx * size, floor + dy * size, r * size) for dx, dy, r in spots]
    for cx, cy, r in spots:
        d.ellipse((cx - r, cy - r * 0.85, cx + r, cy + r * 0.85), LEAF)
    edge = outlined(layer)
    shape, out = layer.load(), edge.load()
    for py in range(img.height):
        for px in range(img.width):
            if not shape[px, py][3]:
                continue
            shade = max((-(py - cy) / r for cx, cy, r in spots if math.hypot(px - cx, (py - cy) / 0.85) < r), default=0)
            roll = rng.random() * 0.4 + shade
            out[px, py] = LEAF_LIGHT if roll > 0.66 else LEAF_DARK if roll < -0.1 else LEAF
    img.alpha_composite(edge)

def tent(img, x, floor):
    """Sa tente : de la toile rayee, et une petite lumiere dedans."""
    tall, half = 66, 52
    layer = Image.new("RGBA", img.size)
    d = ImageDraw.Draw(layer)
    for i in range(tall):
        # La toile pend un peu.
        side = half * (i / tall) ** 1.12
        y = floor - tall + i
        for px in range(round(x - side), round(x + side) + 1):
            stripe = int((px - x) / max(side, 1) * 4.5 + 20) % 2
            d.point((px, y), CREAM if stripe else CLOTH)
        for px in range(round(x + side * 0.72), round(x + side) + 1):
            d.point((px, y), blend(layer.getpixel((px, y)), BLACK, 0.22))
    layer = outlined(layer)
    d = ImageDraw.Draw(layer)
    # L'entree, et ses deux pans releves.
    d.polygon([(x, floor - 46), (x - 20, floor), (x + 20, floor)], (74, 44, 58, 255), INK)
    for r, color in ((13, (122, 70, 58, 255)), (8, (190, 112, 62, 255)), (4, (255, 196, 96, 255))):
        d.ellipse((x - r, floor - 14 - r, x + r, floor - 14 + r), color)
    for side in (-1, 1):
        d.polygon([(x, floor - 46), (x + side * 20, floor), (x + side * 28, floor), (x + side * 8, floor - 34)],
                  CLOTH_DARK, INK)
    d.line((x, floor - tall - 11, x, floor - tall), INK, 2)
    d.polygon([(x + 1, floor - tall - 11), (x + 13, floor - tall - 8), (x + 1, floor - tall - 4)], (220, 76, 84, 255), INK)
    img.alpha_composite(layer)
    d = ImageDraw.Draw(img)
    for side in (-1, 1):  # les cordes, et leurs piquets
        d.line((x + side * (half - 9), floor - 12, x + side * (half + 12), floor + 2), INK)
        d.line((x + side * (half + 12), floor - 2, x + side * (half + 11), floor + 4), WOOD, 2)

def scenery():
    rng = random.Random(11)
    w, h, top = 640, 180 + ABOVE, ABOVE
    floor = top + GROUND
    img = Image.new("RGBA", (w, h))
    d = ImageDraw.Draw(img)
    dithered(d, (0, 0, w - 1, floor), [
        (88, 148, 214, 255), (112, 176, 226, 255), (158, 208, 232, 255), (212, 230, 220, 255),
        (255, 232, 190, 255), (255, 206, 160, 255)])
    # Le soleil se leve, au milieu de la vallee.
    cx, cy, pixels = 340, top + 84, img.load()
    for r, part in ((58, 0.18), (44, 0.26), (33, 0.36)):
        for y in range(cy - r, cy + r):
            for x in range(cx - r, cx + r):
                if math.hypot(x - cx, y - cy) < r and (r < 40 or (x + y) % 2):
                    pixels[x, y] = blend(pixels[x, y], (255, 246, 196), part)
    d.ellipse((cx - 22, cy - 22, cx + 22, cy + 22), (255, 248, 206, 255))
    for x, y, wide in ((20, 52, 46), (118, 78, 36), (196, 88, 30), (300, 40, 52), (420, 82, 34), (516, 60, 48), (590, 90, 38), (232, 24, 40)):
        cloud(d, x, y, wide)
    # Les montagnes, puis deux rangs de collines.
    peaks = [(70, 56, 0.8), (150, 40, 0.7), (238, 50, 0.8), (424, 54, 0.8), (500, 38, 0.7), (580, 58, 0.8)]
    for x, y in enumerate(ridge(w, floor - 6, peaks, rng)):
        d.line((x, y, x, h), (142, 158, 204, 255))
        if y < floor - 36:
            d.line((x, y, x, min(floor - 36 + x * 7 % 5, y + 12)), (250, 246, 250, 255))
    for base, tall, color in ((6, 15, (128, 186, 150, 255)), (0, 12, (112, 178, 118, 255))):
        for x in range(w):
            y = floor - base - round(tall * (0.5 + 0.5 * math.sin(x / (34 + 3 * base) + base)))
            d.line((x, y, x, h), color)
            d.point((x, y), blend(color, LIGHT, 0.35))
        for x in range(0, w, 13):
            if rng.random() < 0.55:
                at = floor - base - round(tall * (0.5 + 0.5 * math.sin(x / (34 + 3 * base) + base))) + 3
                pine(d, x, at, rng.randrange(9, 17), blend((58, 122, 98, 255), color, 0.25 if base else 0))
    # L'herbe du campement.
    d.rectangle((0, floor, w, h), GRASS)
    for y in range(floor, h):
        for x in range(w):
            wave = math.sin(x / 23 + y / 5) + math.sin(x / 9 - y / 7)
            if wave + rng.random() * 0.5 < -1.1:
                d.point((x, y), blend(GRASS, GRASS_DARK, 0.4))
    d.line((0, floor, w, floor), GRASS_LIGHT)
    for x in range(w):
        if rng.random() < 0.5:
            d.line((x, floor - rng.randrange(3), x, floor + 1), GRASS_LIGHT)
    # Un sentier passe devant la tente, et s'en va a droite.
    for x in range(w):
        y = floor + 44 + round(3 * math.sin(x / 31))
        d.line((x, y, x, y + 13), (206, 172, 118, 255))
        d.point((x, y), (236, 210, 156, 255))
        d.point((x, y + 13), (158, 120, 88, 255))
        if rng.random() < 0.16:
            d.point((x, y + rng.randrange(3, 12)), (168, 132, 96, 255))
    for _ in range(230):
        x, y = rng.randrange(w), rng.randrange(floor + 5, h - 2)
        if floor + 38 < y < floor + 64:
            continue
        kind = rng.random()
        if kind < 0.62:  # une touffe
            for dx, up in ((-2, 2), (0, 4), (2, 3)):
                d.line((x, y, x + dx, y - up), GRASS_DARK if kind < 0.35 else GRASS_LIGHT)
        else:  # une fleur
            petals = rng.choice(((255, 255, 255, 255), (255, 150, 180, 255), (255, 214, 96, 255), (176, 150, 240, 255)))
            d.line((x, y, x, y + 2), GRASS_DARK)
            d.rectangle((x - 1, y - 1, x + 1, y + 1), petals)
            d.point((x, y), GOLD if petals != (255, 214, 96, 255) else (220, 120, 60, 255))
    for x, size in ((46, 0.9), (128, 0.7), (540, 0.8), (614, 1)):
        tree(img, x, floor + 5, size, rng)
    tree(img, 470, floor + 14, 1.35, rng)
    tent(img, 236, floor + 10)
    # Son bois, pour le feu.
    logs = Image.new("RGBA", img.size)
    d = ImageDraw.Draw(logs)
    for x, y in ((438, 0), (449, 0), (443, -6)):
        d.ellipse((x, floor + 15 + y, x + 8, floor + 22 + y), (150, 98, 66, 255))
    logs = outlined(relief(logs))
    d = ImageDraw.Draw(logs)
    for x, y in ((438, 0), (449, 0), (443, -6)):
        d.ellipse((x + 2, floor + 17 + y, x + 6, floor + 20 + y), (226, 178, 120, 255))
    img.alpha_composite(logs)
    return img

def spiral(d, x, y):
    """Une petite coquille."""
    d.ellipse((x - 5, y - 5, x + 5, y + 5), (200, 100, 60, 255), INK)
    d.arc((x - 3, y - 3, x + 3, y + 3), 200, 110, (108, 44, 48, 255))
    d.point((x, y), (108, 44, 48, 255))
    d.line((x - 2, y - 4, x + 1, y - 4), (240, 154, 90, 255))

def sign():
    """Une planche, du lierre, et une coquille a chaque bout."""
    w, h = 176, 34
    img = Image.new("RGBA", (w, h))
    d = ImageDraw.Draw(img)
    d.polygon([(8, 3), (w - 9, 2), (w - 6, 14), (w - 9, 28), (9, 29), (5, 16)], WOOD)
    img = outlined(relief(img))
    d = ImageDraw.Draw(img)
    for y, a, b in ((8, 26, 60), (8, 110, 150), (15, 26, 40), (23, 84, 150), (25, 24, 60)):
        d.line((a, y, b, y), WOOD_DARK)
    d.line((12, 5, w - 13, 4), WOOD_LIGHT)
    for x in (17, w - 18):
        spiral(d, x, 15)
    rng = random.Random(4)
    for start, end in ((8, 38), (138, 168)):
        d.line((start, 3, end, 3), LEAF_DARK)
        for x in range(start, end, 5):
            y = 3 + rng.randrange(0, 4)
            d.ellipse((x - 3, y - 2, x + 3, y + 2), INK)
            d.ellipse((x - 2, y - 1, x + 2, y + 1), rng.choice((LEAF, LEAF_LIGHT, LEAF_DARK)))
    return img

def scroll():
    """Un parchemin, roule aux deux bouts ; sa pointe montre qui parle."""
    w, h = 166, 56
    img = Image.new("RGBA", (w, h))
    d = ImageDraw.Draw(img)
    d.rectangle((9, 4, w - 5, h - 8), PAPER)
    d.polygon([(10, 34), (10, 46), (1, 49)], PAPER)
    img = outlined(img)
    d = ImageDraw.Draw(img)
    d.line((10, 5, w - 7, 5), PAPER_LIGHT)
    rng = random.Random(2)
    for _ in range(70):
        x, y = rng.randrange(12, w - 8), rng.randrange(8, h - 12)
        d.line((x, y, x + rng.randrange(3), y), blend(PAPER, PAPER_DARK, 0.22))
    for y in (2, h - 11):  # les deux rouleaux
        roll = Image.new("RGBA", (w, h))
        r = ImageDraw.Draw(roll)
        r.rounded_rectangle((7, y, w - 3, y + 6), 3, PAPER)
        roll = outlined(roll)
        r = ImageDraw.Draw(roll)
        r.line((10, y + 1, w - 6, y + 1), PAPER_LIGHT)
        r.line((9, y + 5, w - 5, y + 5), PAPER_DARK)
        img.alpha_composite(roll)
    return img

def post():
    """Un poteau plante dans l'herbe."""
    w, h = 20, 56
    img = Image.new("RGBA", (w, h))
    d = ImageDraw.Draw(img)
    d.rectangle((6, 3, 13, h - 4), WOOD)
    d.rectangle((7, 1, 12, 3), WOOD)
    img = outlined(relief(img))
    d = ImageDraw.Draw(img)
    for y in range(9, h - 8, 8):
        d.line((8, y, 8 + y % 4, y + 3), WOOD_DARK)
    for x in range(1, w - 1):
        d.line((x, h - 2 - (x * 5 % 7), x, h - 1), GRASS_LIGHT if x % 3 else GRASS_DARK)
    return img

if __name__ == "__main__":
    save(scenery(), "welcome_wall")
    save(sign(), "welcome_sign")
    save(scroll(), "welcome_scroll")
    save(post(), "welcome_post")
