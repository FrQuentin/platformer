"""Dessine les courants des abysses (pip install pillow).

assets/flow.png, 64 x 64, se repete : le jeu en fait une nappe aux bords doux
(voir src/current.rs). assets/currents.png, pour l'editeur, montre une case.

A gauche, un courant vers la droite, sur 80 x 64 ; a droite, un courant vers le
haut, sur 64 x 80. Les deux se repetent tous les 64 pixels, plus une case pour
deborder (voir `sprite` dans src/current.rs), et l'editeur les retourne."""
import random

from PIL import Image

PERIOD, CELL = 64, 16
FOAM, GLOW, DEEP = (236, 255, 255), (150, 232, 246), (92, 190, 232)


def flowing():
    """Le motif de base, vers la droite."""
    img = Image.new("RGBA", (PERIOD, PERIOD), (*GLOW, 26))
    dice = random.Random(11)

    def dot(x, y, color, alpha):
        x, y = x % PERIOD, y % PERIOD
        if img.getpixel((x, y))[3] < alpha:
            img.putpixel((x, y), (*color, alpha))

    # De longs filets, clairs devant et qui s'effacent derriere.
    for lane in range(16):
        y = lane * 4 + dice.randrange(2)
        head, long = dice.randrange(PERIOD), dice.randrange(16, 34)
        bright = lane % 3 == 0
        for i in range(long):
            fade = 1 - i / long
            color = FOAM if bright and i < 5 else GLOW if i < long / 2 else DEEP
            # Une legere ondulation.
            dip = 1 if (head - i) % 32 < 8 else 0
            dot(head - i, y + dip, color, int((210 if bright else 125) * fade))
    # Des chevrons : on lit le sens, meme sur une image arretee.
    for x, y in ((12, 9), (44, 25), (20, 41), (52, 57)):
        for i in range(4):
            for side in (-1, 1):
                for thick in range(2):
                    dot(x - i - thick, y + side * i, FOAM, 215 - 60 * thick)
    # Des petites bulles.
    for _ in range(7):
        x, y = dice.randrange(PERIOD), dice.randrange(PERIOD)
        for dx, dy in ((0, -1), (-1, 0), (1, 0), (0, 1)):
            dot(x + dx, y + dy, FOAM, 170)
    return img


def tiled(img, size):
    out = Image.new("RGBA", size)
    for x in range(0, size[0], PERIOD):
        for y in range(0, size[1], PERIOD):
            out.paste(img, (x, y))
    return out


if __name__ == "__main__":
    right = flowing()
    right.save("assets/flow.png", optimize=True)
    sheet = Image.new("RGBA", (2 * PERIOD + CELL, PERIOD + CELL))
    sheet.paste(tiled(right, (PERIOD + CELL, PERIOD)), (0, 0))
    sheet.paste(tiled(right.rotate(90), (PERIOD, PERIOD + CELL)), (PERIOD + CELL, 0))
    sheet.save("assets/currents.png", optimize=True)
