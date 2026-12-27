"""Dessine la salle des trophees (pip install pillow), dans assets/ui/ (voir
src/achievements/hall.rs) :
- hall_wall.png : le mur de pierre, ses colonnes et le tapis ;
- hall_ribbon.png : le ruban du titre ;
- banner.png : une banniere ;
- niche.png : l'alcove et son piedestal ;
- trophy_frame.png : le cadre d'un succes, a gagner, gagne, puis choisi ;
- padlock.png : le cadenas ;
- cups.png et small_cups.png : les coupes de bronze, d'argent et d'or, en grand
  sur le podium, puis en petit ;
- cup_podium.png : ses trois marches."""
import math
import random
from PIL import Image, ImageDraw
from generate_bosses import outlined, relief
from generate_results import BRONZE, DARK, GOLD, INK, RED, SHINE, WHITE, ribbon, save, star, strip

ROYAL, ROYAL_DARK, ROYAL_DEEP = (92, 62, 168, 255), (66, 42, 128, 255), (44, 28, 90, 255)
MARBLE = (186, 180, 212, 255)

def blend(a, b, part):
    return tuple(round(x + (y - x) * part) for x, y in zip(a[:3], b[:3])) + (255,)

def column(img, left, wide, bottom):
    """Une colonne cannelee, avec son chapiteau et son socle."""
    d = ImageDraw.Draw(img)
    base = (108, 98, 146, 255)
    for x in range(wide):
        part = math.sin(math.pi * (x + 0.5) / wide)
        color = blend((62, 52, 98, 255), base, part)
        if x % 4 == 0:
            color = blend(color, (0, 0, 0), 0.22)
        d.line((left + x, 0, left + x, bottom), color)
    d.line((left - 1, 0, left - 1, bottom), INK)
    d.line((left + wide, 0, left + wide, bottom), INK)
    for top, tall, out in ((26, 5, 3), (31, 3, 1), (bottom - 12, 4, 2), (bottom - 8, 8, 4)):
        d.rectangle((left - out - 1, top - 1, left + wide + out, top + tall), INK)
        d.rectangle((left - out, top, left + wide + out - 1, top + tall - 1), base)
        d.line((left - out, top, left + wide + out - 1, top), MARBLE)
    d.rectangle((left - 1, 34, left + wide, 35), GOLD)

def wall():
    rng = random.Random(11)
    w, h, floor = 640, 180, 164
    img = Image.new("RGBA", (w, h))
    d = ImageDraw.Draw(img)
    for row, y in enumerate(range(0, floor, 12)):
        x = -(row % 2) * 12
        while x < w:
            base = blend((50, 42, 82, 255), (60, 50, 94, 255), rng.random())
            d.rectangle((x, y, x + 23, y + 11), base)
            d.line((x, y, x + 23, y), blend(base, WHITE, 0.08))
            d.line((x, y + 11, x + 23, y + 11), blend(base, (0, 0, 0), 0.35))
            d.line((x + 23, y, x + 23, y + 11), blend(base, (0, 0, 0), 0.35))
            if rng.random() < 0.12:  # une fissure
                cx = x + rng.randrange(5, 18)
                d.line([(cx, y + 2), (cx + 2, y + 5), (cx + 1, y + 8)], blend(base, (0, 0, 0), 0.3))
            x += 24
    # Des rayons de lumiere tombent en biais.
    pixels = img.load()
    for y in range(floor):
        for x in range(w):
            lit = sum(1 for start in (210, 318, 420) if start - y * 0.55 < x < start + 26 - y * 0.45)
            fade = 1 - y / floor
            if lit and ((x + y) % 2 or fade > 0.45):
                pixels[x, y] = blend(pixels[x, y], (255, 226, 170), 0.13 * fade + 0.03)
    for left in (12, 132, 492, 612):
        column(img, left, 16, floor)
    d = ImageDraw.Draw(img)
    # Le sol poli, et le tapis.
    d.rectangle((0, floor, w, h), (36, 28, 62, 255))
    d.line((0, floor, w, floor), INK)
    d.rectangle((0, floor + 3, w, h), RED)
    d.line((0, floor + 4, w, floor + 4), GOLD)
    d.line((0, floor + 5, w, floor + 5), BRONZE)
    for x in range(0, w, 8):
        d.polygon([(x + 2, h - 6), (x + 4, h - 8), (x + 6, h - 6), (x + 4, h - 4)], DARK)
    return img

def banner():
    img = Image.new("RGBA", (26, 42))
    d = ImageDraw.Draw(img)
    d.polygon([(4, 4), (21, 4), (21, 38), (12.5, 31), (4, 38)], ROYAL)
    img = outlined(relief(img))
    d = ImageDraw.Draw(img)
    for x in (6, 19):
        d.line((x, 6, x, 32), GOLD)
    # Une patte doree.
    d.ellipse((9, 17, 16, 23), GOLD)
    for x, y in ((8, 14), (11, 12), (14, 12), (17, 14)):
        d.rectangle((x, y, x + 1, y + 2), GOLD)
    d.rectangle((1, 2, 24, 4), GOLD, INK)
    d.point([(2, 3), (23, 3)], SHINE)
    return img

def niche():
    w, h = 100, 78
    img = Image.new("RGBA", (w, h))
    d = ImageDraw.Draw(img)
    # Le cadre de marbre, arrondi en haut.
    d.rounded_rectangle((1, 1, w - 2, h + 20), 24, MARBLE)
    img = outlined(relief(img))
    d = ImageDraw.Draw(img)
    d.rounded_rectangle((7, 7, w - 8, h + 20), 19, INK)
    d.rounded_rectangle((8, 8, w - 9, h + 20), 18, (38, 28, 66, 255))
    inside = Image.new("L", (w, h))
    ImageDraw.Draw(inside).rounded_rectangle((8, 8, w - 9, h + 20), 18, 255)
    light = Image.new("RGBA", (w, h))
    for y in range(h):
        for x in range(w):
            near = 1 - math.hypot(x - 49.5, (y - 34) * 1.05) / 46
            step = math.floor(max(0, near) * 5 + (0.5 if (x + y) % 2 else 0)) / 5
            if inside.getpixel((x, y)) and step > 0:
                light.putpixel((x, y), (255, 206, 130, round(74 * step)))
    img.alpha_composite(light)
    d = ImageDraw.Draw(img)
    for x in range(14, w - 12, 9):  # les pierres de l'arc
        d.line((x, 2, x, 5), (140, 132, 172, 255))
    d.polygon([(45, 1), (54, 1), (56, 10), (43, 10)], GOLD, INK)
    # Le piedestal.
    stand = Image.new("RGBA", (w, h))
    s = ImageDraw.Draw(stand)
    s.rectangle((27, 59, 72, 63), MARBLE)
    s.rectangle((32, 64, 67, 72), blend(MARBLE, (0, 0, 0), 0.12))
    s.rectangle((24, 72, 75, 77), blend(MARBLE, (0, 0, 0), 0.04))
    stand = outlined(relief(stand))
    s = ImageDraw.Draw(stand)
    s.rectangle((42, 65, 57, 70), GOLD, INK)
    for x in range(45, 56, 3):
        s.line((x, 67, x + 1, 67), BRONZE)
    img.alpha_composite(stand)
    return img

def frames():
    out = []
    for edge, back in (((92, 82, 124, 255), (30, 23, 50, 255)), (GOLD, (84, 56, 140, 255))):
        img = Image.new("RGBA", (22, 22))
        d = ImageDraw.Draw(img)
        d.rounded_rectangle((1, 1, 20, 20), 2, edge)
        img = outlined(relief(img))
        d = ImageDraw.Draw(img)
        # L'image du succes fait juste cette taille : 16 pixels.
        d.rectangle((3, 3, 18, 18), back)
        if edge == GOLD:
            for y in range(3, 19):
                for x in range(3, 19):
                    near = 1 - math.hypot(x - 10.5, y - 10.5) / 8
                    if near > 0.45 or (near > 0.15 and (x + y) % 2):
                        img.putpixel((x, y), blend(back, (255, 200, 130), 0.3))
            for x, y in ((2, 2), (19, 2), (2, 19), (19, 19)):
                img.putpixel((x, y), WHITE)
        else:
            d.line((3, 3, 18, 3), (22, 16, 38, 255))
            d.line((3, 3, 3, 18), (22, 16, 38, 255))
        out.append(img)
    # Des coins brillants, par-dessus le cadre choisi.
    img = Image.new("RGBA", (22, 22))
    d = ImageDraw.Draw(img)
    d.rectangle((0, 0, 21, 21), None, INK)
    d.rectangle((1, 1, 20, 20), None, (70, 220, 220, 255), 2)
    d.line((1, 1, 20, 1), (200, 255, 250, 255))
    out.append(img)
    return strip(out)

def padlock():
    img = Image.new("RGBA", (13, 15))
    d = ImageDraw.Draw(img)
    d.rounded_rectangle((3, 1, 9, 10), 3, None, (170, 166, 196, 255), 2)
    img = outlined(img)
    body = Image.new("RGBA", (13, 15))
    ImageDraw.Draw(body).rectangle((1, 6, 11, 13), GOLD)
    img.alpha_composite(outlined(relief(body)))
    d = ImageDraw.Draw(img)
    d.rectangle((5, 8, 7, 9), INK)
    d.line((6, 9, 6, 11), INK)
    return img

# Clair, moyen, sombre : bronze, argent, or (voir src/cups.rs).
METALS = [
    ((246, 178, 122, 255), (205, 122, 66, 255), (138, 72, 40, 255)),
    ((250, 252, 255, 255), (184, 192, 216, 255), (112, 118, 152, 255)),
    ((255, 246, 176, 255), (255, 200, 60, 255), (206, 130, 30, 255)),
]

def cup(rank):
    """Une grande coupe : plus elle est belle, plus elle est decoree."""
    light, main, dark = METALS[rank]
    img = Image.new("RGBA", (32, 32))
    d = ImageDraw.Draw(img)
    for box in ((2, 4, 11, 14), (20, 4, 29, 14)):  # les anses
        d.ellipse(box, None, dark, 2)
    d.polygon([(7, 2), (24, 2), (23, 11), (19, 17), (12, 17), (8, 11)], main)
    d.rectangle((14, 18, 17, 23), dark)
    d.rectangle((12, 20, 19, 21), main)
    d.rectangle((10, 24, 21, 26), main)
    img = outlined(img)
    d = ImageDraw.Draw(img)
    d.rectangle((7, 27, 24, 30), (74, 50, 92, 255), INK)  # le socle
    d.line((8, 28, 23, 28), (112, 82, 134, 255))
    d.rectangle((7, 2, 24, 3), light)
    d.line((10, 5, 10, 10), light)
    d.line((11, 5, 11, 12), light)
    d.point((10, 4), WHITE)
    d.line((22, 5, 21, 11), dark)
    d.line((21, 12, 18, 16), dark)
    d.line((11, 24, 20, 24), light)
    if rank == 0:
        d.rectangle((15, 7, 16, 12), dark)
    elif rank == 1:
        d.polygon([(15, 6), (16, 6), (19, 9), (16, 13), (15, 13), (12, 9)], light, dark)
    else:
        star(d, 15.5, 9.5, 5, (224, 60, 74, 255), dark)
    return img

def small_cup(rank):
    light, main, dark = METALS[rank]
    img = Image.new("RGBA", (16, 16))
    d = ImageDraw.Draw(img)
    d.ellipse((1, 2, 6, 8), None, dark, 1)
    d.ellipse((9, 2, 14, 8), None, dark, 1)
    d.polygon([(4, 1), (11, 1), (10, 7), (8, 9), (7, 9), (5, 7)], main)
    d.rectangle((7, 10, 8, 11), dark)
    d.rectangle((5, 12, 10, 13), main)
    img = outlined(img)
    d = ImageDraw.Draw(img)
    d.line((4, 1, 11, 1), light)
    d.line((6, 3, 6, 6), light)
    d.line((5, 12, 10, 12), light)
    return img

def cup_podium():
    """Argent a gauche, or au milieu, bronze a droite."""
    w, h, wide = 144, 58, 46
    img = Image.new("RGBA", (w, h))
    for rank, left, top in ((1, 3, 20), (0, 95, 30), (2, 49, 4)):
        light, main, dark = METALS[rank]
        step = Image.new("RGBA", (w, h))
        d = ImageDraw.Draw(step)
        d.rectangle((left + 1, top + 5, left + wide - 2, h - 2), ROYAL)
        step = outlined(relief(step))
        d = ImageDraw.Draw(step)
        for x in range(left + 5, left + wide - 4, 6):
            d.line((x, top + 8, x, h - 3), ROYAL_DARK)
        d.rectangle((left - 1, top, left + wide, top + 5), main, INK)
        d.line((left, top + 1, left + wide - 1, top + 1), light)
        d.line((left, top + 4, left + wide - 1, top + 4), dark)
        img.alpha_composite(step)
    return img

if __name__ == "__main__":
    save(wall(), "hall_wall")
    save(ribbon(ROYAL, ROYAL_DARK, ROYAL_DEEP), "hall_ribbon")
    save(banner(), "banner")
    save(niche(), "niche")
    save(frames(), "trophy_frame")
    save(padlock(), "padlock")
    save(strip([cup(rank) for rank in range(3)]), "cups")
    save(strip([small_cup(rank) for rank in range(3)]), "small_cups")
    save(cup_podium(), "cup_podium")
