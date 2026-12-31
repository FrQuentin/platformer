"""Dessine le blaireau artificier (pip install pillow), tourne vers la gauche
comme tous les ennemis (voir src/bomb.rs et src/enemy.rs) :
- assets/bomber.png : ses poses, dans l'ordre de `bomber` dans src/art.rs ;
- assets/bomb.png : sa bombe, dont la meche brule, puis qui rougit."""
import math

from PIL import Image, ImageDraw

from generate_bosses import INK, outlined, relief
from generate_golem import strip

SIDE = 32
SKY = 12  # au-dessus de lui, la place de la bombe qu'il leve
FLOOR = 30  # la derniere ligne, sous le contour, reste vide
FUR, BACK, WHITE = (112, 116, 140, 255), (78, 80, 104, 255), (250, 246, 236, 255)
STRIPE, NOSE = (52, 46, 66, 255), (240, 120, 130, 255)
COAT, BELT, GOLD = (196, 52, 60, 255), (96, 56, 48, 255), (255, 205, 60, 255)
IRON, SHINE, GLOW = (58, 60, 84, 255), (170, 180, 210, 255), (226, 74, 60, 255)
ROPE, FIRE, HOT = (214, 170, 110, 255), (255, 130, 40, 255), (255, 240, 150, 255)


def part(img, shape, points, color):
    """Un morceau, avec son volume et son contour."""
    piece = Image.new("RGBA", img.size)
    draw = ImageDraw.Draw(piece)
    if shape == "rond":
        draw.ellipse(points, color)
    else:
        draw.polygon(points, color)
    img.alpha_composite(outlined(relief(piece)))


def ball(img, x, y, wide, tall, color):
    part(img, "rond", (round(x - wide), round(y - tall), round(x + wide), round(y + tall)), color)


def bomb(frame, red=False, size=18):
    """Une boule de fonte, sa meche et son etincelle, qui change de forme."""
    img = Image.new("RGBA", (size, size))
    part(img, "rond", (3, 5, 14, 16), GLOW if red else IRON)
    draw = ImageDraw.Draw(img)
    draw.line((6, 8, 6, 10), SHINE)
    draw.point((7, 7), WHITE)
    draw.rectangle((8, 3, 10, 4), INK)
    draw.line((10, 3, 12, 2), ROPE)
    draw.point((13, 2), HOT)
    sparks = [[(14, 1), (14, 3)], [(13, 1), (15, 2)], [(14, 2), (12, 1), (14, 0)], [(13, 3), (14, 1), (15, 3)]][frame % 4]
    draw.point(sparks, FIRE)
    return img


def tall(img, held=None, shake=0):
    """La case entiere, avec la bombe qu'il tient au-dessus de sa tete."""
    out = Image.new("RGBA", (SIDE, SIDE + SKY))
    if held:
        out.alpha_composite(bomb(shake), (held[0] + shake, held[1]))
    out.alpha_composite(img, (0, SKY))
    return out


def badger(step=None, near=(8, 23), far=(20, 23), duck=0, lean=0, look="malin", held=None, hat=True, shake=0):
    """`step` : son pas, de 0 a 5. `near`, `far` : ses pattes. `held` : la bombe
    qu'il tient. `hat` : il a encore son chapeau."""
    img = Image.new("RGBA", (SIDE, SIDE))
    angle = 0 if step is None else step * math.tau / 6
    swing = 0 if step is None else 2.4 * math.sin(angle)
    lift = lambda phase: 0 if step is None else max(0, round(1.6 * math.cos(angle + phase)))
    top = duck - (0 if step is None else round(abs(math.sin(angle))))
    x = 16 + lean + shake
    # Sa queue, puis ses pieds.
    ball(img, x + 8, 25 + top, 3, 2, BACK)
    ball(img, 19 - swing, FLOOR - 2 - lift(math.pi), 3, 2, BACK)
    ball(img, 13 + swing, FLOOR - 2 - lift(0), 3, 2, STRIPE)
    # Le bras du fond.
    ball(img, far[0] + shake, far[1] + top * (step is not None), 2, 2, BACK)
    # Le gros ventre, dans un gilet.
    ball(img, x + 1, 23 + top, 7, 6, COAT)
    draw = ImageDraw.Draw(img)
    draw.line((x - 5, 25 + top, x + 7, 25 + top), BELT)
    draw.rectangle((x - 3, 24 + top, x - 1, 26 + top), GOLD)
    # La tete : blanche, deux bandes noires.
    hy = 14 + top
    ball(img, x + 6, hy - 4, 2, 2, STRIPE)
    ball(img, x - 1, hy, 8, 6, WHITE)
    draw = ImageDraw.Draw(img)
    draw.polygon([(x + 1, hy - 5), (x + 5, hy - 4), (x + 6, hy + 2), (x + 2, hy + 2)], STRIPE)
    draw.polygon([(x - 6, hy - 3), (x - 4, hy - 5), (x - 3, hy + 1), (x - 6, hy + 1)], STRIPE)
    ball(img, x - 6, hy + 3, 3, 2, WHITE)
    draw = ImageDraw.Draw(img)
    draw.rectangle((x - 10, hy + 1, x - 8, hy + 2), NOSE)
    eyes = (x - 5, x + 3)
    if look == "sonne":
        for ex in eyes:
            draw.point([(ex - 1, hy - 2), (ex + 1, hy - 2), (ex, hy - 1), (ex - 1, hy), (ex + 1, hy)], HOT)
    else:
        for ex in eyes:
            draw.rectangle((ex, hy - 2, ex, hy - 1), HOT)
        if look == "rit":  # il montre les dents
            draw.line((x - 7, hy + 5, x - 2, hy + 5), INK)
            draw.point([(x - 6, hy + 5), (x - 4, hy + 5)], WHITE)
    # Son tricorne, avec une meche dessus.
    if hat:
        part(img, "bloc", [(x - 10, hy - 4), (x - 5, hy - 8), (x - 1, hy - 10), (x + 4, hy - 8), (x + 9, hy - 4), (x, hy - 5)], IRON)
        draw = ImageDraw.Draw(img)
        draw.line((x - 8, hy - 4, x - 1, hy - 6), GOLD)
        draw.line((x, hy - 6, x + 7, hy - 4), GOLD)
    else:
        ball(img, x, hy - 5, 2, 1, WHITE)
    ball(img, near[0] + shake + (0 if step is None else -swing / 2), near[1] + top * (step is not None), 2, 2, FUR)
    return tall(img, held, shake)


def flat():
    """Ecrase, tout noir de suie."""
    img = Image.new("RGBA", (SIDE, SIDE))
    ball(img, 16, 28, 11, 2, STRIPE)
    ball(img, 8, 27, 4, 2, WHITE)
    part(img, "bloc", [(4, 25), (10, 22), (16, 25)], IRON)
    draw = ImageDraw.Draw(img)
    draw.point([(7, 27), (9, 27)], INK)
    return tall(img)


def poses(hat):
    """Douze images : six pas, il leve sa bombe, la lance, puis il est sonne."""
    up = {"near": (8, 5), "far": (25, 6), "look": "rit", "hat": hat, "duck": 3}
    return ([badger(step, hat=hat) for step in range(6)]
            + [badger(held=(8, 3), shake=shake, **up) for shake in (0, 1)]
            + [badger(near=(4, 16), far=(21, 22), lean=-2, look="rit", hat=hat), badger(near=(5, 24), far=(22, 21), lean=-1, look="rit", hat=hat)]
            + [badger(near=(7, 26), far=(23, 26), duck=2 + i, lean=i, look="sonne", hat=hat) for i in range(2)])


if __name__ == "__main__":
    strip(poses(True) + poses(False) + [flat()]).save("assets/bomber.png")
    strip([bomb(i) for i in range(4)] + [bomb(i, True) for i in range(4)]).save("assets/bomb.png")
