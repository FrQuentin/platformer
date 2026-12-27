"""Dessine le golem de la grotte de lave (pip install pillow), tourne vers la
gauche comme tous les ennemis (voir src/golem.rs et src/enemy.rs) :
- assets/golem.png : ses poses, dans l'ordre de `golem` dans src/art.rs ;
- assets/boulder.png : la pierre qu'il lance, et qui roule."""
import math
import random

from PIL import Image, ImageDraw

from generate_bosses import INK, outlined, relief

W, H = 40, 48
FLOOR = 46  # la derniere ligne, sous le contour, reste vide
STONE, DARK, BACK = (164, 112, 98, 255), (124, 80, 80, 255), (86, 56, 66, 255)
LAVA, HOT, GLOW = (255, 122, 36, 255), (255, 214, 92, 255), (190, 60, 30, 255)
ROCK = (138, 130, 146, 255)


def part(img, shape, points, color):
    """Un bloc de pierre, avec son volume et son contour."""
    piece = Image.new("RGBA", img.size)
    draw = ImageDraw.Draw(piece)
    if shape == "rond":
        draw.ellipse(points, color)
    else:
        draw.polygon(points, color)
    img.alpha_composite(outlined(relief(piece)))


def block(img, x, y, wide, tall, color, cut=2):
    """Un bloc aux coins coupes, centre sur (x, y)."""
    l, t = round(x - wide / 2), round(y - tall / 2)
    r, b = l + wide - 1, t + tall - 1
    corners = [(l + cut, t), (r - cut, t), (r, t + cut), (r, b - cut), (r - cut, b), (l + cut, b), (l, b - cut), (l, t + cut)]
    part(img, "bloc", corners, color)


def cracks(img, lines, wide=False):
    """Des fissures ou la lave brille."""
    draw = ImageDraw.Draw(img)
    for line in lines:
        if wide:
            draw.line(line, GLOW, 3)
        draw.line(line, LAVA)
        draw.point(line[len(line) // 2], HOT)


def boulder(turn, size=18):
    """La pierre : une boule cabossee, dont les taches tournent."""
    img = Image.new("RGBA", (size, size))
    middle, radius = (size - 1) / 2, size / 2 - 1.6
    angle = turn * math.pi / 4
    dents = random.Random(4)
    bumps = [dents.uniform(-0.9, 0.5) for _ in range(9)]
    outline = []
    for i in range(9):
        a = angle + i * math.tau / 9
        r = radius + bumps[i]
        outline.append((middle + r * math.cos(a), middle + r * math.sin(a)))
    ImageDraw.Draw(img).polygon(outline, ROCK)
    img = relief(img)
    draw = ImageDraw.Draw(img)
    spin = lambda r, a: (round(middle + r * math.cos(angle + a)), round(middle + r * math.sin(angle + a)))
    dark, light = (92, 84, 104, 255), (184, 178, 190, 255)
    for r, a in ((4.2, 0.4), (3.6, 2.6), (4.6, 4.3)):
        x, y = spin(r, a)
        draw.rectangle((x - 1, y - 1, x + 1, y), dark)
        draw.point((x, y + 1), light)
    draw.line([spin(5.5, 1.5), spin(2, 1.2), spin(2.4, 5.4)], LAVA)
    draw.point(spin(2, 1.2), HOT)
    return outlined(img)


def arm(img, shoulder, fist, color):
    """L'epaule, l'avant-bras et le poing."""
    mx, my = (shoulder[0] + fist[0]) / 2, (shoulder[1] + fist[1]) / 2
    block(img, mx, my, 6, 7, color)
    block(img, *shoulder, 9, 9, color, 3)
    block(img, *fist, 9, 8, color)


def golem(step=None, back=(8, 40), front=(27, 41), duck=0, lean=0, look="calme", rock=None, hurt=False, shake=0):
    """`step` : son pas, de 0 a 7. `back`, `front` : ses poings. `rock` : la
    pierre qu'il tient, devant ou derriere ses mains."""
    img = Image.new("RGBA", (W, H))
    swing = 0 if step is None else math.sin(step * math.pi / 4)
    lift = lambda phase: 0 if step is None else max(0, round(2 * math.cos(step * math.pi / 4 + phase)))
    bob = 0 if step is None else round(abs(math.cos(step * math.pi / 4)))
    top = 21 + duck - bob
    x = 20 + lean + shake
    # Les jambes.
    block(img, 25 - 3 * swing, FLOOR - 3 - lift(math.pi), 9, 8, BACK)
    block(img, 15 + 3 * swing, FLOOR - 3 - lift(0), 9, 8, DARK)
    held = lambda: img.alpha_composite(boulder(0), (rock[0] + shake, rock[1]))
    if rock and rock[1] < top:
        held()
    # Le bras du fond.
    arm(img, (x - 9, top + 7), (back[0] + shake - round(3 * swing), back[1]), BACK)
    # Le corps, bossu.
    body = [(x - 8, top + 5), (x - 4, top), (x + 4, top - 2), (x + 10, top + 2), (x + 12, top + 9),
            (x + 9, top + 17), (x + 3, top + 20), (x - 6, top + 19), (x - 10, top + 13)]
    part(img, "bloc", body, STONE)
    draw = ImageDraw.Draw(img)
    for px, py in ((x + 2, top + 1), (x + 7, top + 4), (x - 1, top + 16)):
        draw.line((px, py, px + 2, py), (206, 156, 130, 255))
    lines = [[(x + 1, top + 5), (x + 3, top + 8), (x + 1, top + 11), (x + 4, top + 14)]]
    if hurt:
        lines += [[(x + 4, top), (x + 6, top + 4), (x + 3, top + 8)], [(x + 1, top + 11), (x - 3, top + 14), (x - 5, top + 17)],
                  [(x + 4, top + 14), (x + 8, top + 15), (x + 9, top + 12)]]
    cracks(img, lines, wide=True)
    # La tete, enfoncee dans les epaules.
    hx, hy = x - 7, top + 5 + (1 if look == "sonne" else 0)
    block(img, hx, hy, 13, 11, STONE)
    draw = ImageDraw.Draw(img)
    if look == "sonne":
        for ex in (hx - 4, hx + 1):
            draw.line((ex, hy - 1, ex + 2, hy + 1), HOT)
            draw.line((ex, hy + 1, ex + 2, hy - 1), HOT)
    else:
        mad = look == "fache" or hurt
        draw.rectangle((hx - 5, hy - 2, hx + 3, hy + 1), INK)
        for ex in (hx - 4, hx + 1):
            draw.rectangle((ex, hy - 1 + mad, ex + 1, hy + 1), LAVA)
            draw.point((ex, hy + mad), HOT)
        if look == "fache":  # il serre les dents
            draw.line((hx - 4, hy + 3, hx + 2, hy + 3), INK)
            draw.point([(hx - 3, hy + 3), (hx - 1, hy + 3), (hx + 1, hy + 3)], HOT)
        elif look != "calme":
            draw.line((hx - 3, hy + 3, hx + 1, hy + 3), INK)
    if hurt:
        cracks(img, [[(hx + 1, hy - 5), (hx + 2, hy - 3), (hx + 4, hy - 2)]])
    if rock and rock[1] >= top:
        held()
    # Le bras de devant.
    fist = (front[0] + shake + round(3 * swing), front[1])
    arm(img, (x + 7, top + 8), fist, DARK)
    cracks(img, [[(fist[0] - 2, fist[1] - 1), (fist[0], fist[1]), (fist[0] + 1, fist[1] + 2)]])
    return img


def rubble():
    """Ce qu'il en reste : un tas de pierres."""
    img = Image.new("RGBA", (W, H))
    for x, y, wide, tall, color in ((29, 41, 11, 9, BACK), (10, 42, 10, 8, DARK), (19, 36, 13, 9, STONE), (21, 42, 12, 8, DARK), (33, 43, 7, 6, STONE), (5, 44, 6, 5, STONE)):
        block(img, x, y, wide, tall, color)
    cracks(img, [[(15, 35), (18, 37), (22, 35)], [(19, 41), (21, 43), (24, 42)]])
    return img


def poses(hurt):
    """Seize images : huit pas, il arrache la pierre, la leve, la lance, puis
    il est sonne. Deux images a chaque fois."""
    mad = {"look": "fache", "hurt": hurt}
    return ([golem(step, hurt=hurt) for step in range(8)]
            + [golem(back=(7, 42), front=(17, 43), duck=5, lean=-3, **mad),
               golem(back=(5, 41), front=(18, 42), duck=3, lean=-3, rock=(0, 29), shake=1, **mad)]
            + [golem(back=(11, 15), front=(28, 15), rock=(10, 1), shake=shake, **mad) for shake in (0, 1)]
            + [golem(back=(4, 34), front=(11, 36), lean=-3, duck=1, **mad), golem(back=(6, 40), front=(15, 41), lean=-4, duck=3, **mad)]
            + [golem(back=(9, 42), front=(28, 43), duck=3 + i, lean=i, look="sonne", hurt=hurt) for i in range(2)])


def strip(images):
    w, h = images[0].size
    sheet = Image.new("RGBA", ((w + 2) * len(images), h + 2))
    for i, image in enumerate(images):
        sheet.paste(image, ((w + 2) * i + 1, 1))
    return sheet


if __name__ == "__main__":
    strip(poses(False) + poses(True) + [rubble()]).save("assets/golem.png")
    strip([boulder(turn) for turn in range(8)]).save("assets/boulder.png")
