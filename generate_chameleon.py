"""Dessine le cameleon chapardeur (pip install pillow), tourne vers la gauche
comme tous les ennemis (voir src/chameleon.rs et src/enemy.rs) :
assets/chameleon.png, dans l'ordre de `chameleon` dans src/art.rs. Camoufle, son
corps prend les couleurs de chaque monde, unies : on ne voit bien que ses yeux.
Accroche, le mur est a droite."""
import math
from contextlib import contextmanager

from PIL import Image, ImageDraw

from generate_bosses import INK, outlined, relief
from generate_golem import strip
from generate_grounds import WORLDS, rgb

W, H = 36, 30
FLOOR = 28  # la derniere ligne, sous le contour, reste vide
SKIN, BACK, BELLY = (74, 190, 120, 255), (44, 140, 104, 255), (222, 236, 150, 255)
STRIPE, CREST, MOUTH = (255, 196, 70, 255), (240, 110, 90, 255), (150, 40, 70, 255)
LID, WHITE = (140, 220, 130, 255), (255, 248, 232, 255)


def ball(img, x, y, wide, tall, color):
    """Une boule, avec son volume et son contour."""
    piece = Image.new("RGBA", img.size)
    ImageDraw.Draw(piece).ellipse((round(x - wide), round(y - tall), round(x + wide), round(y + tall)), color)
    img.alpha_composite(outlined(relief(piece)))


def curl(img, x, y, side=1):
    """Sa queue en colimacon, au bout de son dos."""
    piece = Image.new("RGBA", img.size)
    draw = ImageDraw.Draw(piece)
    draw.ellipse((x - 4, y - 4, x + 4, y + 4), None, BACK, 2)
    draw.rectangle((x - 1, y + 1, x + 4, y + 1) if side > 0 else (x - 4, y, x + 1, y), (0, 0, 0, 0))
    draw.point([(x, y), (x + side, y), (x, y - 1), (x + side, y - 1)], BACK)
    img.alpha_composite(outlined(piece))


# Camoufle : sa peau, comme le mur (aussi dans src/bits.rs) ; ses rayures,
# comme le dessus du sol.
CAMOUFLAGE = {
    "meadow": ("a06c40", "62bc4c"),
    "cave": ("6a6088", "a09ac4"),
    "desert": ("d8a058", "f6d890"),
    "ice": ("7cb0dc", "e8f6ff"),
    "haunted": ("4c4064", "6c8c58"),
    "clouds": ("c0b0ec", "fcf8ff"),
    "factory": ("68707e", "a4acba"),
    "space": ("8084a0", "b4b8d0"),
    "candy": ("f4a8cc", "fff0f4"),
    "ocean": ("c4b074", "eadc9c"),
    "neon": ("3a2470", "2cb4cc"),
    "castle": ("70424e", "ac6870"),
    "island": ("e8cc8c", "fff4cc"),
    "pirate": ("925e38", "d08c4c"),
}


def mix(a, b, part):
    return tuple(round(a[i] + (b[i] - a[i]) * part) for i in range(3)) + (255,)


@contextmanager
def dressed(world):
    """Tout ce qu'on dessine ici est aux couleurs de ce monde."""
    names = ("SKIN", "BACK", "BELLY", "STRIPE", "CREST", "LID")
    before = {name: globals()[name] for name in names}
    skin, stripe = (rgb(color) for color in CAMOUFLAGE[world])
    globals().update(SKIN=mix(skin, skin, 0), BACK=mix(skin, INK, 0.22), BELLY=mix(skin, stripe, 0.45),
                     STRIPE=mix(stripe, stripe, 0), CREST=mix(skin, stripe, 0.7), LID=mix(skin, stripe, 0.25))
    yield
    globals().update(before)


def soften(img):
    """Son contour, presque noir, se fond aussi dans le mur."""
    shade = mix(SKIN, INK, 0.55)
    for y in range(H):
        for x in range(W):
            if img.getpixel((x, y)) == INK:
                img.putpixel((x, y), shade)


def eye(img, x, y, look=(-1, 0), wide=False, hidden=False):
    """Une tourelle : la pupille regarde Kitsu."""
    ball(img, x, y, 3, 3, LID)
    if hidden:
        soften(img)
    draw = ImageDraw.Draw(img)
    r = 2 if wide else 1
    draw.rectangle((x - r, y - r, x + r, y + r), WHITE)
    px, py = x + look[0], y + look[1]
    draw.rectangle((px, py, px + (look[0] >= 0), py), INK)


def head(img, x, y, open_=False):
    ball(img, x + 4, y - 4, 2, 3, CREST)
    ball(img, x, y, 6, 4, SKIN)
    draw = ImageDraw.Draw(img)
    if open_:
        draw.rectangle((x - 6, y, x - 2, y + 2), MOUTH)
    else:
        draw.line((x - 5, y + 2, x, y + 2), INK)


def stripes(img, spots):
    draw = ImageDraw.Draw(img)
    for x, y in spots:
        draw.line((x, y, x, y + 3), STRIPE)


def finish(img, place, look, hidden, wide):
    eye(img, *place, look, wide, hidden)
    return img


def sitting(step=None, look=(-1, 0), hidden=False, open_=False, wide=False):
    """Sur ses pattes ; `step` : sa fuite, de 0 a 5."""
    img = Image.new("RGBA", (W, H))
    angle = 0 if step is None else step * math.tau / 6
    swing = 0 if step is None else 3 * math.sin(angle)
    lift = lambda phase: 0 if step is None else max(0, round(2 * math.cos(angle + phase)))
    y = 19 - (0 if step is None else round(abs(math.sin(angle))))
    curl(img, 30, y - 1)
    ball(img, 24 - swing, FLOOR - 2 - lift(math.pi), 2, 2, BACK)
    ball(img, 14 + swing, FLOOR - 2 - lift(math.pi), 2, 2, BACK)
    ball(img, 19, y, 8, 5, SKIN)
    ball(img, 18, y + 3, 5, 1, BELLY)
    stripes(img, [(17, y - 4), (21, y - 4), (25, y - 3)])
    ball(img, 22 + swing, FLOOR - 1 - lift(0), 2, 1, SKIN)
    ball(img, 12 - swing, FLOOR - 1 - lift(0), 2, 1, SKIN)
    head(img, 9, y - 2, open_)
    return finish(img, (9, y - 5), look, hidden, wide)


def clinging(look=(-1, 0), hidden=False, open_=False, wide=False, climb=0):
    """Le ventre contre le mur, la tete tournee vers Kitsu."""
    img = Image.new("RGBA", (W, H))
    curl(img, 22, 25, -1)
    ball(img, 27, 13 + climb, 2, 2, BACK)
    ball(img, 27, 21 - climb, 2, 2, BACK)
    ball(img, 21, 17, 5, 7, SKIN)
    ball(img, 24, 17, 1, 5, BELLY)
    draw = ImageDraw.Draw(img)
    for y in (14, 18, 22):
        draw.line((16, y, 19, y), STRIPE)
    ball(img, 25, 15 + climb, 2, 1, SKIN)
    ball(img, 25, 23 - climb, 2, 1, SKIN)
    head(img, 17, 8, open_)
    # Ses pattes touchent le bord de sa case.
    img = finish(img, (16, 5), look, hidden, wide)
    out = Image.new("RGBA", (W, H))
    out.paste(img.crop((3, 0, W, H)), (0, 0))
    return out


def flat(hidden=False):
    img = Image.new("RGBA", (W, H))
    ball(img, 19, FLOOR - 2, 13, 2, SKIN)
    stripes(img, [(16, FLOOR - 4), (21, FLOOR - 4), (26, FLOOR - 4)])
    draw = ImageDraw.Draw(img)
    for x in (9, 12):
        draw.line((x, FLOOR - 3, x, FLOOR - 1), INK)
    if hidden:
        soften(img)
    return img


if __name__ == "__main__":
    looks = [(-1, 0), (-1, -1), (-1, 1)]
    mirror = lambda img: img.transpose(Image.FLIP_LEFT_RIGHT)
    hidden = []
    for world in WORLDS:
        with dressed(world):
            hidden += [clinging(look, True) for look in looks]
            hidden += [sitting(None, look, True) for look in looks] + [flat(True)]
    strip([clinging(wide=True), clinging(open_=True, wide=True)]
          + [sitting(wide=True), sitting(open_=True, wide=True)]
          + [sitting(step, (1, 0), wide=True) for step in range(6)]
          + [mirror(clinging((-1, 1), wide=True, climb=climb)) for climb in (-2, 2)]
          + [flat()] + hidden).save("assets/chameleon.png")
