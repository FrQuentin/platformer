"""Dessine la Taupinouille (pip install pillow), tournee vers la gauche comme
tous les ennemis (voir src/mole.rs et src/enemy.rs) : assets/mole.png, dans
l'ordre de `mole` dans src/art.rs. Cachee, on ne voit que sa motte de terre et
la paquerette qu'elle porte sur la tete."""
import math

from PIL import Image, ImageDraw

from generate_bosses import INK, outlined, relief
from generate_golem import strip

SIDE = 28
FLOOR = 26  # la derniere ligne, sous le contour, reste vide
FUR, BACK, BELLY = (92, 104, 158, 255), (66, 72, 120, 255), (196, 198, 226, 255)
PAW, NOSE, WHITE = (255, 176, 160, 255), (255, 112, 140, 255), (255, 248, 232, 255)
SOIL, CLOD, CRUMB = (146, 96, 62, 255), (112, 70, 52, 255), (190, 136, 86, 255)
HEART, STEM = (255, 205, 60, 255), (90, 170, 80, 255)


def ball(img, x, y, wide, tall, color):
    """Une boule, avec son volume et son contour."""
    piece = Image.new("RGBA", img.size)
    ImageDraw.Draw(piece).ellipse((round(x - wide), round(y - tall), round(x + wide), round(y + tall)), color)
    img.alpha_composite(outlined(relief(piece)))


def daisy(img, x, y, sway=0):
    """La paquerette, au bout de sa tige ; `y` : le pied."""
    draw = ImageDraw.Draw(img)
    x, top = round(x), round(y) - 3
    draw.line((x, y, x + sway, top), STEM)
    x += sway
    petals = [(x - 2, top), (x + 2, top), (x, top - 2), (x, top + 2), (x - 1, top - 1), (x + 1, top - 1), (x - 1, top + 1), (x + 1, top + 1)]
    for px, py in petals:
        for near in ((px + 1, py), (px - 1, py), (px, py + 1), (px, py - 1)):
            draw.point(near, INK)
    draw.point(petals, WHITE)
    draw.point((x, top), HEART)


def mound(sway=0, nose=0, swell=0, shake=0):
    """La motte. `nose` : de combien son museau depasse. `swell` : elle gonfle."""
    img = Image.new("RGBA", (SIDE, SIDE))
    x = 14 + shake
    if nose:
        ball(img, x - 3, 22 - swell - nose, 4, 3, FUR)
        ball(img, x - 6, 22 - swell - nose, 1, 1, NOSE)
    daisy(img, x + 2, 20 - swell, sway)
    piece = Image.new("RGBA", img.size)
    draw = ImageDraw.Draw(piece)
    draw.pieslice((x - 10, 20 - swell, x + 10, 32 + swell), 180, 360, SOIL)
    draw.rectangle((0, FLOOR + 1, SIDE, SIDE), (0, 0, 0, 0))
    img.alpha_composite(outlined(relief(piece)))
    draw = ImageDraw.Draw(img)
    draw.point([(x - 6, 24), (x + 1, 23 - swell), (x + 6, 25), (x - 2, 25)], CLOD)
    draw.point([(x - 3, 23 - swell), (x + 4, 24), (x - 7, 25)], CRUMB)
    draw.rectangle((0, FLOOR + 1, SIDE, SIDE), (0, 0, 0, 0))
    return img


def taupe(step=None, leap=False, duck=0, shut=False, sway=0):
    """`step` : sa course, de 0 a 5. `leap` : elle jaillit, les pattes en l'air."""
    img = Image.new("RGBA", (SIDE, SIDE))
    angle = 0 if step is None else step * math.tau / 6
    swing = 0 if step is None else 3 * math.sin(angle)
    lift = lambda phase: 0 if step is None else max(0, round(2 * math.cos(angle + phase)))
    y = 17 + duck - (0 if step is None else round(abs(math.sin(angle))))
    # La queue, les pieds, puis la patte du fond.
    ball(img, 24, y + 4, 1, 1, PAW)
    if leap:
        ball(img, 18, FLOOR - 2, 1, 2, PAW)
        ball(img, 12, FLOOR - 2, 1, 2, PAW)
        ball(img, 21, 9, 2, 3, PAW)
    else:
        ball(img, 18 - swing, FLOOR - 1 - lift(math.pi), 2, 1, PAW)
        ball(img, 11 + swing, FLOOR - 1 - lift(0), 2, 1, PAW)
        ball(img, 15 + swing, y + 4, 3, 2, PAW)
    # Tout en rond : une boule de velours.
    ball(img, 15, y, 8, 7, FUR)
    daisy(img, 16, y - 7, sway)
    ball(img, 12, y + 4, 4, 2, BELLY)
    # Le museau.
    ball(img, 8, y + 1, 4, 3, FUR)
    ball(img, 4, y, 1, 1, NOSE)
    draw = ImageDraw.Draw(img)
    # Elle n'y voit rien : de tout petits yeux, et deux sourcils tetus.
    for ex in (9, 14):
        if shut:
            draw.line((ex - 1, y - 2, ex + 1, y - 2), INK)
        else:
            draw.rectangle((ex, y - 3, ex + 1, y - 1), WHITE)
            draw.line((ex, y - 2, ex, y - 1), INK)
            draw.line((ex - 1, y - 4, ex + 1, y - 3 if ex == 9 else y - 5), INK)
    draw.line((7, y + 4, 10, y + 4), INK)
    draw.point((8, y + 5), WHITE)  # une dent
    # La grosse patte de devant, une pelle.
    px, py = (6, 9) if leap else (18 - swing, y + 4)
    ball(img, px, py, 3, 3 if leap else 2, PAW)
    draw = ImageDraw.Draw(img)
    for k in (-2, 0, 2):  # ses griffes
        draw.point((round(px) + k, round(py) - 3 if leap else round(py) + 2), WHITE)
    return img


def flat():
    img = Image.new("RGBA", (SIDE, SIDE))
    ball(img, 14, 24, 11, 2, FUR)
    ball(img, 3, 24, 1, 1, NOSE)
    daisy(img, 17, 22, 2)
    ImageDraw.Draw(img).line((7, 23, 10, 23), INK)
    return img


if __name__ == "__main__":
    strip([mound(), mound(1), mound(nose=2), mound(1, nose=3)]
          + [mound(-1, 2, 2, -1), mound(1, 3, 3, 1)]
          + [taupe(leap=True)]
          + [taupe(step, sway=(0, 1, 1, 0, 1, 1)[step]) for step in range(6)]
          + [taupe(), taupe(duck=1, shut=True)]
          + [flat()]).save("assets/mole.png")
