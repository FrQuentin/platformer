"""Dessine l'accueil (pip install pillow), dans assets/ui/ (voir src/home.rs) :
- logo.png : les cinq lettres de KITSU, le U avec des oreilles de renard ;
- logo_tail.png : la queue qui remue derriere le logo, en six images ;
- home_icons.png : niveaux, editeur, boutique, succes, statistiques, reglages,
  joueurs, quitter, nouvelle partie."""
import math
from PIL import Image, ImageDraw
from generate_bosses import outlined, relief
from generate_results import BRONZE, CREAM, GOLD, INK, RED, SHINE, WHITE, save, strip

ORANGE, PINK, TEAL = (240, 126, 38, 255), (255, 160, 140, 255), (40, 160, 170, 255)
LETTERS = {
    "K": "10001 10010 10100 11000 10100 10010 10001",
    "I": "11111 00100 00100 00100 00100 00100 11111",
    "T": "11111 00100 00100 00100 00100 00100 00100",
    "S": "01111 10000 10000 01110 00001 00001 11110",
    "U": "10001 10001 10001 10001 10001 10001 01110",
}
BLOCK, LEFT, TOP = 4, 5, 12
CELL = (30, 46)

def letter(name):
    rows = LETTERS[name].split()
    filled = {(x, y) for y, row in enumerate(rows) for x, c in enumerate(row) if c == "1"}
    shape = Image.new("RGBA", CELL)
    d = ImageDraw.Draw(shape)
    for x, y in filled:
        x0, y0 = LEFT + x * BLOCK, TOP + y * BLOCK
        d.rectangle((x0, y0, x0 + BLOCK - 1, y0 + BLOCK - 1), ORANGE)
        # Les diagonales se rejoignent par un petit pont.
        for side in (-1, 1):
            if (x + side, y + 1) in filled and (x + side, y) not in filled and (x, y + 1) not in filled:
                bx = x0 + (BLOCK if side > 0 else 0)
                d.polygon([(bx - 2, y0 + BLOCK - 1), (bx + 1, y0 + BLOCK - 1), (bx + 1, y0 + BLOCK), (bx - 2, y0 + BLOCK)], ORANGE)
                d.rectangle((bx - 2, y0 + BLOCK - 2, bx + 1, y0 + BLOCK + 1), ORANGE)
    # Des lettres bien grasses : un pixel de plus de chaque cote.
    fat = shape.copy()
    for dx in (-1, 0, 1):
        for dy in (-1, 0, 1):
            fat.alpha_composite(shape.transform(CELL, Image.AFFINE, (1, 0, -dx, 0, 1, -dy)))
    shape = fat
    ears = ((LEFT + 1.5, -1), (LEFT + 17.5, 1))
    if name == "U":
        d = ImageDraw.Draw(shape)
        for x, lean in ears:
            d.polygon([(x - 4, TOP + 4), (x + 4, TOP + 4), (x + 3 + lean, TOP - 2), (x + 2.5 * lean, TOP - 7), (x - 3 + lean, TOP - 2)], ORANGE)
    shape = relief(shape)
    # Le haut est clair, avec un bord en pointes comme de la fourrure.
    for y in range(TOP - 1, CELL[1]):
        for x in range(CELL[0]):
            if shape.getpixel((x, y))[3] and y < TOP + 6 + (0, 1, 2, 1)[x % 4] and name != "U":
                shape.putpixel((x, y), WHITE if y == TOP - 1 else SHINE)
    if name == "U":
        d = ImageDraw.Draw(shape)
        for x, lean in ears:
            d.polygon([(x - 1.5, TOP), (x + 1.5, TOP), (x + 1.5 * lean, TOP - 5)], PINK)
        # Le bas du museau est blanc.
        for y in range(TOP + 20, CELL[1]):
            for x in range(CELL[0]):
                if shape.getpixel((x, y))[3] and y > TOP + 21 + (2, 1, 0, 1)[x % 4]:
                    shape.putpixel((x, y), CREAM)
    # Une epaisseur sombre dessous, puis un contour epais.
    deep = Image.new("RGBA", CELL)
    for down in (3, 2, 1):
        ghost = Image.new("RGBA", CELL)
        ghost.paste(Image.new("RGBA", CELL, (126, 50, 36, 255)), (0, down), shape)
        deep.alpha_composite(ghost)
    deep.alpha_composite(shape)
    return outlined(outlined(deep))

def tail():
    frames = []
    for i in range(6):
        sway = math.sin(math.tau * i / 6)
        img = Image.new("RGBA", (36, 40))
        d = ImageDraw.Draw(img)
        for k in range(60):
            t = k / 59
            angle = 0.5 - 1.7 * t + 0.35 * sway * t
            x = 5 + 20 * math.sin(t * 1.7) + 3.5 * sway * t
            y = 33 - 24 * t - 2 * math.cos(angle)
            r = 2 + 6.2 * math.sin(math.pi * min(1, t * 0.86 + 0.08)) ** 0.8
            color = CREAM if t > 0.72 else ORANGE
            d.ellipse((x - r, y - r, x + r, y + r), color)
        frames.append(outlined(outlined(relief(img))))
    return frames

def icons():
    def new():
        img = Image.new("RGBA", (24, 24))
        return img, ImageDraw.Draw(img)
    out = []
    # Un monde, et son drapeau.
    img, d = new()
    d.ellipse((2, 5, 19, 22), (62, 142, 220, 255))
    d.polygon([(4, 10), (9, 6), (13, 8), (11, 12), (7, 14), (5, 13)], (92, 190, 84, 255))
    d.polygon([(11, 15), (17, 13), (18, 16), (14, 21), (10, 19)], (92, 190, 84, 255))
    img = outlined(relief(img))
    d = ImageDraw.Draw(img)
    d.line((14, 1, 14, 9), INK, 3)
    d.line((14, 1, 14, 9), WHITE)
    d.polygon([(15, 0), (22, 3), (15, 7)], RED, INK)
    out.append(img)
    # Un bloc, et le crayon qui le dessine.
    img, d = new()
    d.rectangle((2, 9, 15, 21), (150, 98, 62, 255))
    d.rectangle((2, 9, 15, 12), (92, 190, 84, 255))
    img = outlined(relief(img))
    pencil = Image.new("RGBA", (24, 24))
    d = ImageDraw.Draw(pencil)
    d.polygon([(9, 12), (18, 3), (21, 6), (12, 15)], GOLD)
    d.polygon([(18, 3), (20, 1), (23, 4), (21, 6)], PINK)
    d.polygon([(9, 12), (12, 15), (8, 16)], CREAM)
    img.alpha_composite(outlined(relief(pencil)))
    img.putpixel((8, 16), INK)
    out.append(img)
    # Un sac.
    img, d = new()
    d.polygon([(4, 9), (19, 9), (21, 21), (2, 21)], (216, 62, 84, 255))
    img = outlined(relief(img))
    d = ImageDraw.Draw(img)
    d.arc((7, 2, 16, 14), 180, 360, INK, 3)
    d.arc((8, 3, 15, 13), 180, 360, GOLD)
    d.ellipse((8, 12, 15, 19), GOLD, INK)
    d.line((11, 14, 11, 17), BRONZE)
    out.append(img)
    # Une coupe.
    img, d = new()
    for box in ((1, 3, 8, 11), (15, 3, 22, 11)):
        d.ellipse(box, None, BRONZE, 2)
    d.polygon([(5, 2), (18, 2), (17, 9), (13, 14), (10, 14), (6, 9)], GOLD)
    d.rectangle((10, 14, 13, 17), BRONZE)
    d.rectangle((6, 18, 17, 21), GOLD)
    img = outlined(relief(img))
    ImageDraw.Draw(img).line((8, 4, 8, 8), WHITE)
    out.append(img)
    # Des barres qui montent.
    img, d = new()
    for x, top, color in ((2, 14, RED), (9, 9, GOLD), (16, 3, (92, 190, 84, 255))):
        d.rectangle((x, top, x + 5, 21), color)
    out.append(outlined(relief(img)))
    # Un engrenage.
    img, d = new()
    steel = (150, 156, 184, 255)
    for i in range(8):
        a = math.tau * i / 8
        x, y = 11.5 + 8.6 * math.cos(a), 11.5 + 8.6 * math.sin(a)
        d.ellipse((x - 2.2, y - 2.2, x + 2.2, y + 2.2), steel)
    d.ellipse((4, 4, 19, 19), steel)
    img = relief(img)
    d = ImageDraw.Draw(img)
    d.ellipse((8, 8, 15, 15), (0, 0, 0, 0))
    out.append(outlined(img))
    # Deux renards, l'un derriere l'autre.
    img, _ = new()
    for x, y, fur in ((9, 1, TEAL), (0, 7, ORANGE)):
        head = Image.new("RGBA", (24, 24))
        d = ImageDraw.Draw(head)
        d.polygon([(x + 1, y + 1), (x + 4, y + 4), (x + 9, y + 4), (x + 12, y + 1), (x + 12, y + 8), (x + 7, y + 14), (x + 6, y + 14), (x + 1, y + 8)], fur)
        head = relief(head)
        d = ImageDraw.Draw(head)
        d.polygon([(x + 3, y + 10), (x + 10, y + 10), (x + 7, y + 14), (x + 6, y + 14)], CREAM)
        d.point([(x + 4, y + 8), (x + 9, y + 8), (x + 6, y + 13), (x + 7, y + 13)], INK)
        d.point([(x + 4, y + 7), (x + 9, y + 7)], INK)
        img.alpha_composite(outlined(head))
    out.append(img)
    # Une porte ouverte, et la fleche qui sort.
    img, d = new()
    d.rectangle((2, 2, 13, 21), (150, 98, 62, 255))
    img = outlined(relief(img))
    d = ImageDraw.Draw(img)
    d.rectangle((5, 5, 13, 21), (52, 40, 70, 255))
    arrow = Image.new("RGBA", (24, 24))
    ImageDraw.Draw(arrow).polygon([(8, 10), (14, 10), (14, 6), (21, 12), (14, 18), (14, 14), (8, 14)], RED)
    img.alpha_composite(outlined(relief(arrow)))
    out.append(img)
    # Un gros plus.
    img, d = new()
    for box in ((9, 3, 14, 20), (3, 9, 20, 14)):
        d.rectangle(box, (92, 190, 84, 255))
    out.append(outlined(relief(img)))
    return out

if __name__ == "__main__":
    save(strip([letter(name) for name in "KITSU"]), "logo")
    save(strip(tail()), "logo_tail")
    save(strip(icons()), "home_icons")
