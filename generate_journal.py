"""Dessine le carnet des statistiques (pip install pillow), dans assets/ui/
(voir src/stats/journal.rs) :
- desk.png : le bureau ; journal.png : le carnet ouvert ; leaf.png : la page
  qui tourne ;
- candle.png : la bougie, en quatre images ; compass.png et compass_needle.png ;
  inkwell.png : l'encrier et sa plume ;
- photo.png : la photo ou Kitsu montre ses mouvements ;
- swim.png : la goutte d'eau de la nage ;
- journal_icons.png : les quatre marque-pages."""
import math
import random
from PIL import Image, ImageDraw
from generate_bosses import outlined, relief
from generate_results import BRONZE, CREAM, DARK, GOLD, INK, RED, SHINE, WHITE, save, strip

PAPER, PAPER_DARK, STAIN = (246, 230, 196, 255), (222, 198, 156, 255), (234, 214, 174, 255)
LEATHER = (140, 66, 50, 255)

def blend(a, b, part):
    return tuple(round(x + (y - x) * part) for x, y in zip(a[:3], b[:3])) + (255,)

def desk():
    rng = random.Random(5)
    w, h = 640, 180
    img = Image.new("RGBA", (w, h))
    d = ImageDraw.Draw(img)
    for y in range(0, h, 30):
        base = blend((92, 56, 50, 255), (106, 66, 54, 255), rng.random())
        d.rectangle((0, y, w, y + 29), base)
        d.line((0, y, w, y), blend(base, (0, 0, 0), 0.45))
        d.line((0, y + 1, w, y + 1), blend(base, (255, 210, 170), 0.14))
        for _ in range(34):
            x, vy = rng.randrange(w), y + rng.randrange(4, 28)
            d.line((x, vy, x + rng.randrange(14, 60), vy), blend(base, (0, 0, 0), 0.13))
        for _ in range(3):  # les noeuds du bois
            x, vy = rng.randrange(w), y + rng.randrange(9, 21)
            d.ellipse((x, vy, x + 9, vy + 5), None, blend(base, (0, 0, 0), 0.25))
            d.ellipse((x + 3, vy + 2, x + 6, vy + 3), blend(base, (0, 0, 0), 0.3))
        x = rng.randrange(60, w - 60)
        d.line((x, y + 1, x, y + 29), blend(base, (0, 0, 0), 0.4))
    pixels = img.load()
    for y in range(h):
        for x in range(w):
            near = max(0, 1 - math.hypot(x - 172, (y - 72) * 1.2) / 150)
            far = min(1, math.hypot(x - 320, (y - 90) * 1.6) / 330)
            step = math.floor(near * 6 + (0.5 if (x + y) % 2 else 0)) / 6
            color = blend(pixels[x, y], (26, 14, 30), 0.12 + 0.3 * far)
            pixels[x, y] = blend(color, (255, 176, 90), 0.34 * step)
    return img

def paper(size, seed):
    rng = random.Random(seed)
    img = Image.new("RGBA", size, PAPER)
    d = ImageDraw.Draw(img)
    w, h = size
    for _ in range(9):
        x, y, r = rng.randrange(w), rng.randrange(h), rng.randrange(2, 7)
        for dx in range(-r, r):
            for dy in range(-r, r):
                if dx * dx + dy * dy < r * r and (x + dx + y + dy) % 2 and 0 <= x + dx < w and 0 <= y + dy < h:
                    img.putpixel((x + dx, y + dy), STAIN)
    for k, color in enumerate((PAPER_DARK, STAIN)):
        d.rectangle((k, k, w - 1 - k, h - 1 - k), None, color)
    return img

def shade_spine(img, left):
    """L'ombre pres de la reliure ; `left` : la page de gauche."""
    w, h = img.size
    for k in range(12):
        x = w - 1 - k if left else k
        for y in range(h):
            if k < 4 or (k < 8 and (x + y) % 2) or (y % 2 == 0 and (x + y // 2) % 3 == 0):
                img.putpixel((x, y), blend(img.getpixel((x, y)), (120, 84, 66), 0.32 if k < 2 else 0.17))
    return img

def journal():
    w, h = 280, 119
    img = Image.new("RGBA", (w, h))
    d = ImageDraw.Draw(img)
    d.rounded_rectangle((1, 1, w - 2, h - 2), 4, LEATHER)
    img = outlined(relief(img))
    d = ImageDraw.Draw(img)
    d.rounded_rectangle((3, 3, w - 4, h - 4), 3, None, GOLD)
    for x, y in ((2, 2), (w - 9, 2), (2, h - 9), (w - 9, h - 9)):
        d.rectangle((x, y, x + 6, y + 6), GOLD, BRONZE)
    # Les pages du dessous depassent.
    for k in range(3):
        color = blend(PAPER_DARK, (120, 84, 66), 0.35 - 0.12 * k)
        d.rectangle((5 + k, 6, w - 6 - k, h - 5 - k), color, blend(color, (60, 36, 40), 0.4))
    img.paste(shade_spine(paper((132, 107), 1), True), (8, 4))
    img.paste(shade_spine(paper((132, 107), 2), False), (140, 4))
    d.rectangle((7, 3, w - 8, 111), None, (126, 88, 70, 255))
    d.line((139, 4, 139, 111), (150, 110, 84, 255))
    d.line((140, 4, 140, 111), (110, 74, 62, 255))
    return img

def candle():
    frames = []
    for i in range(4):
        turn = math.tau * i / 4
        img = Image.new("RGBA", (18, 40))
        d = ImageDraw.Draw(img)
        d.rectangle((5, 18, 12, 34), CREAM)
        d.rectangle((2, 34, 15, 37), BRONZE)
        img = outlined(relief(img))
        d = ImageDraw.Draw(img)
        d.line((6, 18, 6, 24), WHITE)
        d.line((11, 18, 11, 21), (214, 196, 170, 255))
        d.line((8, 15, 8, 17), INK)
        flame = Image.new("RGBA", img.size)
        f = ImageDraw.Draw(flame)
        tip = 8.5 + 1.6 * math.sin(turn)
        top = 4 + 1.4 * math.cos(turn)
        f.polygon([(5, 12), (tip, top), (12, 12), (10, 16), (7, 16)], (255, 154, 60, 255))
        f.polygon([(7, 13), (8.5 + 0.6 * math.sin(turn), top + 5), (10, 13), (9, 15), (8, 15)], SHINE)
        img.alpha_composite(outlined(flame))
        frames.append(img)
    return frames

def compass():
    img = Image.new("RGBA", (33, 37))
    d = ImageDraw.Draw(img)
    d.ellipse((13, 0, 19, 6), None, GOLD, 2)
    d.ellipse((1, 4, 31, 34), GOLD)
    img = outlined(relief(img))
    d = ImageDraw.Draw(img)
    d.ellipse((4, 7, 28, 31), CREAM, INK)
    for i in range(8):
        a = math.tau * i / 8
        x, y = 16 + 9.6 * math.cos(a), 19 + 9.6 * math.sin(a)
        d.rectangle((round(x), round(y), round(x) + (i % 2 == 0), round(y)), BRONZE if i % 2 else INK)
    needle = Image.new("RGBA", (21, 21))
    d = ImageDraw.Draw(needle)
    d.polygon([(8, 10), (10, 1), (12, 10)], RED, INK)
    d.polygon([(8, 10), (10, 19), (12, 10)], (150, 170, 200, 255), INK)
    d.rectangle((9, 9, 11, 11), GOLD, INK)
    return img, needle

def inkwell():
    img = Image.new("RGBA", (19, 46))
    d = ImageDraw.Draw(img)
    d.polygon([(4, 32), (13, 32), (17, 37), (17, 43), (1, 43), (1, 37)], (70, 96, 168, 255))
    d.rectangle((5, 29, 12, 31), (150, 156, 184, 255))
    img = outlined(relief(img))
    quill = Image.new("RGBA", (19, 46))
    d = ImageDraw.Draw(quill)
    d.polygon([(8, 24), (6, 14), (9, 5), (15, 1), (16, 8), (13, 18), (10, 25)], CREAM)
    quill = outlined(relief(quill))
    d = ImageDraw.Draw(quill)
    d.line((8, 29, 14, 4), (150, 120, 104, 255))
    for y in (9, 14, 19):
        d.line((8, y, 10, y + 2), INK)
    img.alpha_composite(quill)
    return img

def photo():
    """Un tirage colle dans le carnet : la prairie, sans personne."""
    w, h = 104, 66
    img = Image.new("RGBA", (w, h))
    d = ImageDraw.Draw(img)
    d.rectangle((1, 1, w - 2, h - 2), (252, 246, 230, 255))
    img = outlined(img)
    d = ImageDraw.Draw(img)
    d.rectangle((4, 4, w - 5, 55), (128, 194, 244, 255))
    d.rectangle((4, 20, w - 5, 55), (164, 214, 248, 255))
    d.ellipse((80, 8, 92, 20), GOLD)
    for x, y in ((14, 12), (52, 8)):
        d.ellipse((x, y, x + 12, y + 6), WHITE)
        d.ellipse((x + 6, y - 3, x + 16, y + 6), WHITE)
    for x, top, wide in ((26, 24, 24), (66, 20, 30)):
        d.polygon([(x - wide, 46), (x, top), (x + wide, 46)], (136, 152, 206, 255))
        d.polygon([(x - 5, top + 5), (x, top), (x + 5, top + 5), (x, top + 8)], WHITE)
    d.rectangle((0, 0, 3, h), (0, 0, 0, 0))
    d.rectangle((1, 1, 3, h - 2), (252, 246, 230, 255))
    d.rectangle((w - 4, 1, w - 2, h - 2), (252, 246, 230, 255))
    d.line((0, 0, 0, h), INK)
    d.line((0, 0, 4, 0), INK)
    d.line((0, h - 1, 4, h - 1), INK)
    for x in range(4, w - 4):
        top = round(42 - 4 * math.sin(x / 13) - 2 * math.sin(x / 5))
        d.line((x, top, x, 55), (112, 186, 120, 255))
    d.rectangle((4, 48, w - 5, 55), (150, 98, 62, 255))
    d.rectangle((4, 47, w - 5, 49), (92, 190, 84, 255))
    d.line((4, 4, w - 5, 4), (80, 130, 180, 255))
    d.line((4, 4, 4, 55), (80, 130, 180, 255))
    # Deux bouts de ruban adhesif.
    for x in (6, w - 24):
        for y in range(0, 5):
            d.line((x, y, x + 17, y), (240, 214, 120, 235))
    return img

def swim():
    img = Image.new("RGBA", (12, 14))
    d = ImageDraw.Draw(img)
    d.polygon([(5, 1), (6, 1), (10, 7), (10, 10), (8, 12), (3, 12), (1, 10), (1, 7)], (70, 160, 236, 255))
    img = outlined(relief(img))
    d = ImageDraw.Draw(img)
    d.line((3, 7, 3, 9), WHITE)
    return img

def icons():
    out = []
    def new():
        img = Image.new("RGBA", (16, 16))
        return img, ImageDraw.Draw(img)
    # Un drapeau sur une bosse.
    img, d = new()
    d.ellipse((1, 10, 14, 20), (92, 190, 84, 255))
    d.rectangle((1, 15, 15, 15), (0, 0, 0, 0))
    img = outlined(relief(img))
    d = ImageDraw.Draw(img)
    d.line((6, 2, 6, 11), INK, 3)
    d.line((6, 2, 6, 11), WHITE)
    d.polygon([(7, 1), (14, 4), (7, 7)], RED, INK)
    out.append(img)
    # Une botte ailee.
    img, d = new()
    d.polygon([(6, 2), (11, 2), (11, 8), (14, 10), (14, 13), (5, 13)], RED)
    d.polygon([(5, 5), (0, 2), (1, 7), (5, 9)], WHITE)
    out.append(outlined(relief(img)))
    # Une epee.
    img, d = new()
    d.line((5, 10, 12, 3), (206, 214, 234, 255), 3)
    d.line((3, 8, 7, 12), GOLD, 2)
    d.line((2, 13, 4, 11), BRONZE, 2)
    out.append(outlined(img))
    # Un pansement.
    img, d = new()
    d.line((3, 12, 12, 3), (240, 186, 140, 255), 6)
    img = outlined(relief(img))
    d = ImageDraw.Draw(img)
    d.polygon([(7, 5), (10, 8), (8, 10), (5, 7)], CREAM)
    for x, y in ((7, 7), (8, 8), (4, 11), (11, 4)):
        d.point((x, y), DARK)
    out.append(img)
    return out

if __name__ == "__main__":
    save(desk(), "desk")
    save(journal(), "journal")
    save(paper((132, 107), 2), "leaf")
    save(strip(candle()), "candle")
    body, needle = compass()
    save(body, "compass")
    save(needle, "compass_needle")
    save(inkwell(), "inkwell")
    save(photo(), "photo")
    save(swim(), "swim")
    save(strip(icons()), "journal_icons")
