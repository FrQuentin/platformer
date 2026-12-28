"""Dessine la salle des machines des reglages (pip install pillow), dans
assets/ui/ (voir src/options/machine.rs) :
- machine_wall.png : le mur de tole, ses tuyaux, et le trou du hublot ;
- machine_sign.png : l'enseigne ;
- machine_sheet.png : la plaque qui explique le reglage choisi ;
- machine_window.png : le cadre du hublot, d'ou l'on voit le jeu ;
- machine_rack.png : le tableau de commande ;
- machine_vent.png : la fente ou tournent les petits engrenages ;
- gear_big.png et gear_small.png : douze dents, et huit ;
- machine_switch.png : l'interrupteur, eteint puis allume ;
- machine_arrow.png et machine_knob.png : la fleche, et la poignee des barres."""
import math
import random
from PIL import Image, ImageDraw
from generate_bosses import outlined, relief
from generate_results import BRONZE, GOLD, INK, RED, SHINE, save, strip
from generate_shop import blend
from generate_workshop import STEEL, STEEL_DARK, STEEL_LIGHT

BLACK, LIGHT = (0, 0, 0, 255), (255, 255, 255, 255)
IRON, IRON_DARK = (78, 82, 100, 255), (52, 54, 72, 255)
COPPER, COPPER_LIGHT, COPPER_DARK = (190, 104, 62, 255), (240, 168, 112, 255), (120, 58, 46, 255)
BRASS, BRASS_LIGHT, BRASS_DARK = (214, 158, 58, 255), (255, 218, 122, 255), (146, 92, 34, 255)
GLASS = (30, 26, 46, 255)
GREEN = (96, 214, 120, 255)

# Le hublot dans le mur : la meme place que WINDOW dans machine.rs.
HOLE = (170, 125, 291, 160)

def rivet(d, x, y, color=STEEL):
    d.rectangle((x, y, x + 1, y + 1), color)
    d.point((x, y), blend(color, LIGHT, 0.5))
    d.point((x + 1, y + 1), blend(color, BLACK, 0.4))

def pipe(d, start, end, wide=7):
    """Un tuyau droit, couche ou debout."""
    (x0, y0), (x1, y1) = start, end
    shades = [COPPER_DARK, COPPER, COPPER_LIGHT, COPPER, COPPER, COPPER_DARK, COPPER_DARK][:wide]
    upright = x0 == x1
    if upright:
        d.rectangle((x0 - 1, y0, x0 + wide, y1), INK)
    else:
        d.rectangle((x0, y0 - 1, x1, y0 + wide), INK)
    for i, color in enumerate(shades):
        d.line((x0 + i, y0, x0 + i, y1) if upright else (x0, y0 + i, x1, y0 + i), color)

def ring(d, x, y, upright, wide=7):
    """Un collier de laiton autour d'un tuyau."""
    box = (x - 2, y, x + wide + 1, y + 4) if upright else (x, y - 2, x + 4, y + wide + 1)
    d.rectangle(box, BRASS, INK)
    if upright:
        d.line((x, y + 1, x + 1, y + 3), BRASS_LIGHT)
    else:
        d.line((x + 1, y, x + 3, y), BRASS_LIGHT)

def valve(d, x, y):
    """Un volant rouge."""
    d.ellipse((x - 7, y - 7, x + 7, y + 7), INK)
    d.ellipse((x - 6, y - 6, x + 6, y + 6), RED)
    d.ellipse((x - 3, y - 3, x + 3, y + 3), INK)
    d.line((x - 5, y, x + 5, y), RED)
    d.line((x, y - 5, x, y + 5), RED)
    d.arc((x - 6, y - 6, x + 6, y + 6), 190, 280, (250, 130, 120, 255))
    d.rectangle((x - 1, y - 1, x + 1, y + 1), GOLD)

def dial(d, x, y, r, angle):
    """Un cadran et son aiguille."""
    d.ellipse((x - r, y - r, x + r, y + r), BRASS, INK)
    d.ellipse((x - r + 2, y - r + 2, x + r - 2, y + r - 2), (244, 234, 206, 255), INK)
    for i in range(5):
        a = math.radians(150 + 60 * i)
        d.point((round(x + (r - 4) * math.cos(a)), round(y + (r - 4) * math.sin(a))), RED if i == 4 else INK)
    a = math.radians(angle)
    d.line((x, y, round(x + (r - 4) * math.cos(a)), round(y + (r - 4) * math.sin(a))), RED)
    d.point((x, y), INK)

# Les plaques de plus, au-dessus, pour les ecrans hauts : ABOVE dans machine.rs.
ABOVE = 82

def plates(d, w, h, rng):
    """Des plaques de tole rivetees."""
    tall, wide = 41, 80
    for row, y in enumerate(range(0, h, tall)):
        for x in range(-wide if row % 2 else -wide // 2, w, wide):
            base = blend((62, 66, 84, 255), (74, 78, 96, 255), rng.random())
            d.rectangle((x, y, x + wide - 1, y + tall - 1), base)
            d.line((x, y, x + wide - 1, y), blend(base, LIGHT, 0.16))
            d.line((x, y, x, y + tall - 1), blend(base, LIGHT, 0.08))
            d.line((x, y + tall - 1, x + wide - 1, y + tall - 1), blend(base, BLACK, 0.5))
            d.line((x + wide - 1, y, x + wide - 1, y + tall - 1), blend(base, BLACK, 0.45))
            for rx in range(x + 4, x + wide - 4, 14):
                for ry in (y + 3, y + tall - 6):
                    rivet(d, rx, ry, blend(base, LIGHT, 0.14))
            for _ in range(5):  # des rayures, un peu de rouille
                sx, sy = x + rng.randrange(6, wide - 20), y + rng.randrange(9, tall - 9)
                d.line((sx, sy, sx + rng.randrange(4, 14), sy), blend(base, BLACK, 0.16))
            if rng.random() < 0.4:
                sx = x + rng.randrange(8, wide - 8)
                for i in range(rng.randrange(6, 15)):
                    d.point((sx + rng.randrange(2), y + tall - 8 - i), blend(base, COPPER_DARK, 0.5))

def wall():
    rng = random.Random(9)
    w, h, floor = 640, 180, 165
    img = Image.new("RGBA", (w, h))
    d = ImageDraw.Draw(img)
    plates(d, w, floor, rng)
    # La lumiere chaude de deux lampes, en paliers.
    pixels = img.load()
    for y in range(floor):
        for x in range(w):
            near = min(math.hypot(x - lx, (y - 34) * 1.2) for lx in (206, 434))
            step = math.floor(max(0, 1 - near / 150) * 6 + (0.5 if (x + y) % 2 else 0)) / 6
            pixels[x, y] = blend(pixels[x, y], (255, 176, 96), 0.22 * step)
    # Les tuyaux : un en haut, d'autres sur les cotes, et ceux qu'on ne voit
    # que sur les ecrans larges.
    pipe(d, (0, 4), (w, 4))
    for x in (26, 96, 212, 296, 344, 428, 536, 610):
        ring(d, x, 4, False)
    for x in (120, 144, 489, 513):
        pipe(d, (x, 11), (x, floor))
        for y in (11, 60, 118):
            ring(d, x, y, True)
    pipe(d, (0, 88), (120, 88))
    pipe(d, (520, 88), (w, 88))
    for x in (30, 90, 545, 600):
        ring(d, x, 88, False)
    for x in (60, 577):
        valve(d, x, 91)
    for x, angle in ((80, 210), (560, 300)):
        dial(d, x, 50, 12, angle)
    # Le sol : une bande jaune et noire, puis des dalles.
    d.rectangle((0, floor, w, h), (44, 44, 60, 255))
    for x in range(-8, w, 12):
        d.polygon([(x, floor + 5), (x + 6, floor + 5), (x + 11, floor), (x + 5, floor)], GOLD)
    d.line((0, floor - 1, w, floor - 1), INK)
    d.line((0, floor + 6, w, floor + 6), INK)
    d.line((0, floor + 7, w, floor + 7), (86, 88, 108, 255))
    for x in range(0, w, 32):
        d.line((x, floor + 8, x, h), (30, 30, 44, 255))
    d.rectangle(HOLE, (0, 0, 0, 0))
    tall = Image.new("RGBA", (w, h + ABOVE))
    plates(ImageDraw.Draw(tall), w, ABOVE, rng)
    tall.paste(img, (0, ABOVE))
    return tall

def plate(size, color, border=5):
    """Une plaque de metal, ses rivets aux coins, et son creux sombre."""
    w, h = size
    img = Image.new("RGBA", size)
    d = ImageDraw.Draw(img)
    d.rounded_rectangle((1, 1, w - 2, h - 2), 2, color)
    img = outlined(relief(img))
    d = ImageDraw.Draw(img)
    d.rectangle((border - 1, border - 1, w - border, h - border), GLASS, INK)
    return img, d

def corners(d, size, color):
    w, h = size
    for x in (2, w - 4):
        for y in (2, h - 4):
            rivet(d, x, y, color)

def sign():
    w, h = 176, 34
    img = Image.new("RGBA", (w, h))
    d = ImageDraw.Draw(img)
    d.rounded_rectangle((12, 4, w - 13, 30), 3, BRASS)
    img = outlined(relief(img))
    d = ImageDraw.Draw(img)
    d.rectangle((17, 8, w - 18, 26), IRON_DARK, INK)
    d.line((18, 9, w - 19, 9), blend(IRON_DARK, BLACK, 0.4))
    d.line((18, 25, w - 19, 25), IRON)
    for x in (14, w - 16):
        for y in (7, 16, 26):
            rivet(d, x, y, BRASS_LIGHT)
    # Une ampoule a chaque bout.
    for x in (23, w - 24):
        d.ellipse((x - 3, 14, x + 3, 20), (255, 176, 60, 255), INK)
        d.rectangle((x - 1, 16, x, 17), SHINE)
    return img

def sheet():
    size = (128, 67)
    img, d = plate(size, BRASS)
    corners(d, size, BRASS_LIGHT)
    for y in range(6, size[1] - 6, 2):  # les lignes d'un vieil ecran
        d.line((5, y, size[0] - 6, y), blend(GLASS, BLACK, 0.18))
    return img

def window():
    w, h = 128, 42
    img, d = plate((w, h), COPPER, 4)
    d.rectangle((4, 4, w - 5, h - 5), (0, 0, 0, 0))
    for x in range(8, w - 8, 11):
        for y in (1, h - 3):
            rivet(d, x, y, COPPER_LIGHT)
    for y in range(8, h - 8, 9):
        for x in (1, w - 3):
            rivet(d, x, y, COPPER_LIGHT)
    # Un reflet sur la vitre.
    pixels = img.load()
    for y in range(4, h - 4):
        for x in range(4, w - 4):
            if 98 < x + y < 108 or 111 < x + y < 114:
                pixels[x, y] = (255, 255, 255, 38)
    return img

def rack():
    size = w, h = 174, 98
    img = Image.new("RGBA", size)
    d = ImageDraw.Draw(img)
    d.rounded_rectangle((1, 1, w - 2, h - 2), 1, STEEL)
    img = outlined(relief(img))
    d = ImageDraw.Draw(img)
    d.rectangle((4, 4, w - 5, h - 5), IRON_DARK, INK)
    d.line((5, 5, w - 6, 5), blend(IRON_DARK, BLACK, 0.45))
    d.line((5, 6, w - 6, 6), blend(IRON_DARK, BLACK, 0.2))
    d.line((5, 5, 5, h - 6), blend(IRON_DARK, BLACK, 0.45))
    for x in range(12, w - 8, 21):
        for y in (1, h - 3):
            rivet(d, x, y, STEEL_LIGHT)
    return img

def vent():
    """La fente au milieu, un cadran et des voyants de chaque cote."""
    w, h = 160, 22
    img = Image.new("RGBA", (w, h))
    d = ImageDraw.Draw(img)
    d.rounded_rectangle((36, 0, w - 37, h - 1), 2, GLASS, INK)
    d.line((38, h - 1, w - 39, h - 1), IRON)
    dial(d, 14, 11, 10, 235)
    dial(d, w - 15, 11, 10, 290)
    for x, color in ((29, GREEN), (w - 30, (255, 176, 60, 255))):
        for y, on in ((5, True), (11, color == GREEN), (17, False)):
            lamp = color if on else blend(color, BLACK, 0.65)
            d.rectangle((x - 1, y - 1, x + 1, y + 1), INK)
            d.rectangle((x - 1, y - 1, x, y), lamp)
    return img

def gear(teeth, pitch, color, light, dark):
    """`pitch` : le rayon ou deux engrenages se touchent. Une dent est a droite."""
    n = 2 * pitch + 9
    big = 8  # dessine en grand, pour des dents regulieres
    middle = n * big / 2
    mask = Image.new("L", (n * big, n * big))
    d = ImageDraw.Draw(mask)
    disc = lambda r, value: d.ellipse([middle - r * big, middle - r * big, middle + r * big, middle + r * big], fill=value)
    disc(pitch - 2, 255)
    for i in range(teeth):
        a, half = math.tau * i / teeth, math.pi / teeth
        points = [(r, a + s * half * part) for r, s, part in
                  ((pitch - 3, -1, 0.62), (pitch + 2.4, -1, 0.34), (pitch + 2.4, 1, 0.34), (pitch - 3, 1, 0.62))]
        d.polygon([(middle + r * big * math.cos(b), middle + r * big * math.sin(b)) for r, b in points], fill=255)
    for i in range(4 if teeth > 8 else 0):  # quatre fenetres
        a = math.tau * (i + 0.5) / 4
        r = pitch * 0.55 * big
        x, y, s = middle + r * math.cos(a), middle + r * math.sin(a), pitch * 0.2 * big
        d.ellipse((x - s, y - s, x + s, y + s), fill=0)
    mask = mask.resize((n, n), Image.BOX)
    img = Image.new("RGBA", (n, n))
    for y in range(n):
        for x in range(n):
            if mask.getpixel((x, y)) > 127:
                far = math.hypot(x - n // 2, y - n // 2)
                shade = light if pitch - 5 < far < pitch - 3 else dark if far > pitch - 0.5 else color
                img.putpixel((x, y), shade)
    img = outlined(img)
    d = ImageDraw.Draw(img)
    c = n // 2
    d.ellipse((c - 3, c - 3, c + 3, c + 3), dark, INK)
    d.rectangle((c - 1, c - 1, c, c), light)
    return img

def switch(on):
    w, h = 22, 10
    img = Image.new("RGBA", (w, h))
    d = ImageDraw.Draw(img)
    d.rounded_rectangle((0, 0, w - 1, h - 1), 3, (58, 160, 86, 255) if on else (74, 62, 84, 255), INK)
    d.line((3, 1, w - 4, 1), (34, 110, 62, 255) if on else (48, 40, 60, 255))
    if on:
        d.rectangle((5, 4, 6, 6), (200, 255, 190, 255))
    else:
        d.rectangle((w - 8, 4, w - 6, 6), (120, 106, 130, 255))
        d.point((w - 7, 5), (74, 62, 84, 255))
    x = w - 11 if on else 0
    d.rounded_rectangle((x, 0, x + 10, h - 1), 3, BRASS if on else STEEL, INK)
    d.line((x + 3, 1, x + 7, 1), BRASS_LIGHT if on else STEEL_LIGHT)
    d.line((x + 2, h - 2, x + 8, h - 2), BRASS_DARK if on else STEEL_DARK)
    for i in (4, 6):
        d.line((x + i, 4, x + i, 6), BRASS_DARK if on else STEEL_DARK)
    return img

def arrow():
    """Vers la droite."""
    n = 10
    img = Image.new("RGBA", (n, n))
    d = ImageDraw.Draw(img)
    d.rounded_rectangle((0, 0, n - 1, n - 1), 2, BRASS, INK)
    d.line((2, 1, n - 3, 1), BRASS_LIGHT)
    d.line((2, n - 2, n - 3, n - 2), BRASS_DARK)
    for i in range(3):
        d.line((3 + i, 3 + i - 1, 3 + i, 8 - i - 1), INK)
    return img

def knob():
    img = Image.new("RGBA", (7, 9))
    d = ImageDraw.Draw(img)
    d.rounded_rectangle((0, 0, 6, 8), 2, BRASS, INK)
    d.rectangle((1, 2, 5, 6), BRASS)
    d.line((2, 1, 4, 1), BRASS_LIGHT)
    d.line((1, 2, 1, 6), BRASS_LIGHT)
    d.line((2, 7, 4, 7), BRASS_DARK)
    d.line((3, 3, 3, 5), BRASS_DARK)
    return img

if __name__ == "__main__":
    save(wall(), "machine_wall")
    save(sign(), "machine_sign")
    save(sheet(), "machine_sheet")
    save(window(), "machine_window")
    save(rack(), "machine_rack")
    save(vent(), "machine_vent")
    save(gear(12, 15, BRASS, BRASS_LIGHT, BRASS_DARK), "gear_big")
    save(gear(8, 10, COPPER, COPPER_LIGHT, COPPER_DARK), "gear_small")
    save(strip([switch(on) for on in (False, True)]), "machine_switch")
    save(arrow(), "machine_arrow")
    save(knob(), "machine_knob")
