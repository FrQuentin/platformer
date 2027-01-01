"""Dessine la boule de neige geante du pic gele (pip install pillow), voir
src/snowball.rs : assets/snowball.png. Huit images ou elle roule vers la gauche,
pour chacune de ses `SIZES` tailles, puis ce qu'il en reste. Un bonhomme de neige
est pris dedans : on voit tourner sa carotte, ses boutons et ses bras."""
import math
import random

from PIL import Image, ImageDraw

from generate_bosses import INK, outlined
from generate_golem import strip

SIDE, TURNS = 56, 8
SIZES = [14, 16, 18, 20, 22, 24]  # ses rayons
WHITE, SNOW, PALE = (255, 255, 255, 255), (232, 244, 255, 255), (198, 222, 248, 255)
SHADE, DEEP = (156, 188, 230, 255), (118, 150, 204, 255)
CARROT, TIP, COAL, GLINT = (255, 140, 50, 255), (216, 92, 40, 255), (52, 50, 74, 255), (130, 134, 168, 255)
TWIG, SCARF, FRINGE = (112, 72, 54, 255), (222, 62, 70, 255), (160, 38, 62, 255)


def snowball(radius, turn):
    img = Image.new("RGBA", (SIDE, SIDE))
    middle = (SIDE - 1) / 2
    angle = -turn * math.tau / TURNS  # vers la gauche
    spin = lambda r, a: (middle + radius * r * math.cos(angle + a), middle + radius * r * math.sin(angle + a))
    near = lambda r, a: tuple(map(round, spin(r, a)))
    draw = ImageDraw.Draw(img)
    # Ses bras depassent.
    for way, side in ((2.5, 1), (5.4, -1)):
        draw.line([near(0.8, way), near(1.12, way)], TWIG, 2)
        draw.line([near(1.0, way), near(1.13, way + 0.14 * side)], TWIG)
    # La boule : des paquets de neige sur son bord, et une lumiere qui, elle, ne
    # tourne pas.
    for x in range(SIDE):
        for y in range(SIDE):
            dx, dy = x - middle, y - middle
            way, far = math.atan2(dy, dx) - angle, math.hypot(dx, dy) / radius
            edge = 0.96 + 0.035 * math.sin(5 * way) + 0.025 * math.sin(11 * way + 2)
            if far > edge:
                continue
            # Eclairee d'en haut a gauche, avec un damier entre deux tons.
            lit = (-0.45 * dx - 0.85 * dy) / radius + 0.5 * math.sqrt(max(0, 1 - far * far))
            lit += 0.07 if (x + y) % 2 else -0.07
            color = WHITE if lit > 0.72 else SNOW if lit > 0.3 else PALE if lit > -0.12 else SHADE if lit > -0.55 else DEEP
            img.putpixel((x, y), color)
    img = outlined(img)
    draw = ImageDraw.Draw(img)
    # Des creux dans la neige.
    dents = random.Random(7)
    for _ in range(radius // 2):
        r, a = 0.85 * math.sqrt(dents.random()), dents.uniform(0, math.tau)
        x, y = near(r, a)
        draw.line((x - 1, y, x + 1, y), SHADE)
        draw.line((x, y + 1, x + 1, y + 1), WHITE)
    # Le bonhomme : deux yeux, une carotte, des boutons, son echarpe.
    draw.line([near(0.62, 3.5), near(0.5, 4.3), near(0.66, 5.1)], FRINGE, 4)
    draw.line([near(0.62, 3.5), near(0.5, 4.3), near(0.66, 5.1)], SCARF, 2)
    for r, a in ((0.2, 1.0), (0.3, 3.0), (0.62, 1.2)):
        x, y = near(r, a)
        draw.rectangle((x - 1, y - 1, x + 1, y + 1), COAL)
        draw.point((x - 1, y - 1), GLINT)
    ax, ay = spin(0.34, 1.9)
    bx, by = spin(0.74, 2.15)
    px, py = -(by - ay), bx - ax
    long = math.hypot(px, py)
    px, py = 2.4 * px / long, 2.4 * py / long
    piece = Image.new("RGBA", img.size)
    pen = ImageDraw.Draw(piece)
    pen.polygon([(ax + px, ay + py), (bx, by), (ax - px, ay - py)], CARROT)
    pen.line([(ax - px, ay - py), (bx, by)], TIP)
    img.alpha_composite(outlined(piece))
    return img


def pile():
    """Un tas de neige, et la carotte."""
    img = Image.new("RGBA", (SIDE, SIDE))
    draw = ImageDraw.Draw(img)
    floor = SIDE - 4
    for x, wide, tall, color in ((16, 10, 7, PALE), (40, 11, 8, PALE), (28, 14, 13, SNOW)):
        draw.pieslice((x - wide, floor - tall, x + wide, floor + tall), 180, 360, color)
    draw.arc((17, floor - 11, 39, floor + 11), 200, 300, WHITE, 2)
    img = outlined(img)
    draw = ImageDraw.Draw(img)
    draw.polygon([(30, floor - 15), (33, floor - 11), (41, floor - 17)], CARROT, INK)
    draw.line((14, floor - 8, 8, floor - 15), TWIG, 2)
    return img


if __name__ == "__main__":
    strip([snowball(radius, turn) for radius in SIZES for turn in range(TURNS)] + [pile()]).save("assets/snowball.png")
