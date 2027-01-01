"""Dessine le castor bucheron (pip install pillow), tourne vers la gauche comme
tous les ennemis (voir src/beaver.rs et src/enemy.rs) :
- assets/beaver.png : ses poses, dans l'ordre de `beaver` dans src/art.rs ;
- assets/log.png : le tronc geant qu'il pousse, et qui roule vers la gauche."""
import math

from PIL import Image, ImageDraw

from generate_bosses import INK, mix, outlined, relief
from generate_golem import strip

SIDE = 32
FLOOR = 30  # la derniere ligne, sous le contour, reste vide
FUR, BACK, BELLY = (176, 108, 62, 255), (128, 76, 50, 255), (226, 176, 120, 255)
TAIL, NET, NOSE = (110, 78, 74, 255), (78, 54, 58, 255), (70, 44, 52, 255)
CAP, CHECK, BRIM = (206, 56, 52, 255), (132, 34, 46, 255), (246, 232, 208, 255)
TOOTH, WHITE, CHEEK = (255, 250, 226, 255), (255, 255, 255, 255), (236, 132, 104, 255)
BARK, DARK, MOSS = (122, 80, 54, 255), (84, 54, 44, 255), (112, 168, 70, 255)
WOOD, RING, HEART = (232, 186, 122, 255), (190, 134, 82, 255), (160, 100, 62, 255)
CHIP = (244, 208, 148, 255)
TURNS, WIDE, DEEP = 8, 28, 10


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


def tail(img, x, y, lift):
    """Sa queue plate et quadrillee ; `lift` : elle se leve."""
    points = [(x, y - 2), (x + 5, y - 3 - lift), (x + 9, y - 2 - lift), (x + 10, y + 1 - lift), (x + 7, y + 3 - lift), (x, y + 2)]
    part(img, "bloc", points, TAIL)
    draw = ImageDraw.Draw(img)
    for k in range(3, 9, 2):
        draw.point([(x + k, y - 1 - lift * k // 8), (x + k + 1, y + 1 - lift * k // 8)], NET)


def castor(near=(11, 25), far=(7, 25), duck=0, lean=0, look="calme", lift=0, feet=(12, 20), bite=0, hop=0, shake=0):
    """`near`, `far` : ses pattes. `lean` : il se penche en avant. `bite` : ses
    dents descendent. `hop` : il saute, les pieds replies."""
    img = Image.new("RGBA", (SIDE, SIDE))
    x = 17 - lean + shake
    tail(img, 21 - lean // 2, 26 + duck // 2 - hop, lift)
    ball(img, feet[1], FLOOR - 2 - hop, 3, 2, BACK)
    ball(img, feet[0], FLOOR - 2 - hop, 3, 2, BACK)
    ball(img, far[0] + shake, far[1], 2, 2, BACK)
    # Un gros ventre rond.
    ball(img, x + 1, 23 + duck - hop, 7, 6, FUR)
    ball(img, x - 2, 24 + duck - hop, 4, 4, BELLY)
    # La tete : des joues, deux grandes dents.
    hx, hy = x - 2 - lean, 13 + duck - hop
    ball(img, hx + 6, hy - 3, 2, 2, BACK)
    ball(img, hx, hy, 7, 6, FUR)
    ball(img, hx - 5, hy + 2, 4, 2, BELLY)
    draw = ImageDraw.Draw(img)
    draw.rectangle((hx - 8, hy + 4, hx - 3, hy + 8 + bite), INK)
    draw.rectangle((hx - 7, hy + 4, hx - 4, hy + 7 + bite), TOOTH)
    draw.line((hx - 5, hy + 5, hx - 5, hy + 7 + bite), BELLY)
    draw.rectangle((hx - 10, hy, hx - 7, hy + 1), NOSE)
    draw.point((hx - 9, hy), WHITE)
    draw.rectangle((hx + 2, hy + 2, hx + 3, hy + 3), CHEEK)
    eyes = (hx - 4, hx + 1)
    for ex in eyes:
        if look == "ferme":
            draw.line((ex - 1, hy - 1, ex + 1, hy - 1), INK)
        else:
            draw.rectangle((ex - 1, hy - 3, ex + 1, hy), WHITE)
            draw.rectangle((ex - 1, hy - 2, ex, hy), INK)
            draw.point((ex, hy - 2), WHITE)
        if look == "force":  # les sourcils fronces
            draw.line((ex - 1, hy - 3, ex + 1, hy - 4 if ex == eyes[1] else hy - 2), INK)
    # Son bonnet de bucheron, a carreaux.
    top = hy - 4
    piece = Image.new("RGBA", img.size)
    draw = ImageDraw.Draw(piece)
    draw.ellipse((hx - 6, top - 6, hx + 6, top + 6), CAP)
    draw.rectangle((0, top + 1, SIDE, SIDE), (0, 0, 0, 0))
    img.alpha_composite(outlined(piece))
    draw = ImageDraw.Draw(img)
    for row in range(-6, 0):
        for col in range(-6, 7):
            if img.getpixel((hx + col, top + row)) == CAP:
                across, down = (col + 6) % 4 < 2, (row + 6) % 4 < 2
                color = CHECK if across and down else (168, 42, 48, 255) if across or down else CAP
                draw.point((hx + col, top + row), color)
    draw.rectangle((hx - 7, top - 1, hx + 7, top + 1), INK)
    draw.line((hx - 6, top, hx + 6, top), BRIM)
    ball(img, near[0] + shake, near[1], 2, 2, FUR)
    return img


def chips(img, frame):
    """Les copeaux qui volent pendant qu'il ronge."""
    draw = ImageDraw.Draw(img)
    for x, y in (((2, 20), (5, 26), (1, 27)), ((3, 17), (1, 23), (6, 28)))[frame]:
        draw.rectangle((x - 1, y - 1, x + 1, y + 1), INK)
        draw.point([(x, y), (x + 1, y)], CHIP)
    return img


def flat():
    img = Image.new("RGBA", (SIDE, SIDE))
    tail(img, 21, 27, 0)
    ball(img, 15, 28, 11, 2, FUR)
    draw = ImageDraw.Draw(img)
    draw.rectangle((5, 29, 8, 30), TOOTH)
    for ex in (8, 14):
        draw.point([(ex - 1, 27), (ex + 1, 27), (ex, 28), (ex - 1, 29), (ex + 1, 29)], INK)
    part(img, "bloc", [(6, 25), (8, 22), (11, 20), (15, 20), (18, 22), (20, 25)], CAP)
    ImageDraw.Draw(img).line((7, 25, 19, 25), BRIM)
    return img


def log(turn):
    """Un tronc geant, en relief comme les blocs (voir generate_depth.py) : le bout
    coupe et ses anneaux devant, et l'ecorce qui part derriere, vue d'un peu
    au-dessus. Tout tourne comme la pierre du golem."""
    img = Image.new("RGBA", (WIDE, WIDE + DEEP))
    middle, low = (WIDE - 1) / 2, DEEP + (WIDE - 1) / 2
    angle = turn * math.tau / TURNS
    spin = lambda r, a, back=0: (middle + r * math.cos(angle + a), low - back + r * math.sin(angle + a))
    rim = lambda k: 10.4 + 0.6 * math.sin(k * 2.4)
    rings = [[spin(rim(k), k * math.tau / 18, back) for k in range(18)] for back in range(DEEP, -1, -1)]
    draw = ImageDraw.Draw(img)
    # Du fond vers nous : l'ecorce, plus sombre loin derriere.
    for back, ring in zip(range(DEEP, -1, -1), rings):
        draw.polygon(ring, mix(BARK, INK[:3], 0.28 * back / DEEP))
    img = outlined(img)
    draw = ImageDraw.Draw(img)
    # Les sillons de l'ecorce filent vers le fond, et la mousse pousse dessus.
    for k in range(18):
        way = k * math.tau / 18
        if math.sin(angle + way) > -0.25:
            continue  # dessous, ou cache par le bout
        light = math.sin(angle + way) < -0.8
        for back in range(1, DEEP + 1):
            x, y = map(round, spin(rim(k) - 0.6, way, back))
            color = MOSS if k in (10, 11, 12) and (back + k) % 4 else (150, 102, 68, 255) if light and k % 2 else DARK if k % 2 == 0 else None
            if color and img.getpixel((x, y)) not in (INK, WOOD):
                draw.point((x, y), color)
    # Une branche coupee, au milieu du tronc : on la perd de vue dessous.
    x, y = map(round, spin(10.4, 0.5, 5))
    knot = Image.new("RGBA", img.size)
    ImageDraw.Draw(knot).ellipse((x - 2, y - 2, x + 2, y + 1), BARK)
    ImageDraw.Draw(knot).rectangle((x - 1, y - 1, x + 1, y), WOOD)
    img.alpha_composite(outlined(knot))
    # Le bois coupe, et ses anneaux.
    for x in range(WIDE):
        for y in range(DEEP, WIDE + DEEP):
            dx, dy = x - middle, y - low
            far, way = math.hypot(dx, dy), math.atan2(dy, dx) - angle
            far += 0.35 * math.sin(3 * way + 1)
            if far >= 9.6:
                continue
            color = RING if 5.8 < far < 6.7 or 3.0 < far < 3.9 else HEART if far < 1.2 else WOOD
            if far > 8.6:
                color = DARK if dy > -2 else (164, 112, 74, 255)  # l'arete prend la lumiere
            elif color == WOOD and dy < -3 and far > 6.6:
                color = (250, 214, 158, 255)
            elif color == WOOD and dy > 4:
                color = (212, 160, 102, 255)
            img.putpixel((x, y), color)
    # Une grande fente, du coeur jusqu'au bord.
    draw = ImageDraw.Draw(img)
    draw.line([tuple(map(round, spin(r, 2.2 + bend))) for r, bend in ((1.5, 0), (4.5, 0.12), (7.5, 0))], HEART)
    return img


if __name__ == "__main__":
    push = {"look": "force", "duck": 2, "lean": 2, "feet": (14, 23), "lift": 3}
    strip([castor(), castor(duck=1), castor(lift=2), castor(duck=1, look="ferme")]
          + [castor((5, 25), (3, 23), **push), castor((5, 25), (3, 23), shake=-1, **push)]
          + [castor((4, 23), (3, 21), look="force", lean=3, duck=2, feet=(12, 24), lift=5), castor((6, 24), (5, 21), lean=1, lift=4)]
          + [chips(castor((7, 24), (5, 22), duck=3, lean=1, look="ferme", bite=k, lift=2 * k), k) for k in (0, 1)]
          + [castor((10, 22), (6, 21), lift=-3, hop=2, look="force")]
          + [flat()]).save("assets/beaver.png")
    strip([log(turn) for turn in range(TURNS)]).save("assets/log.png")
