"""Dessine le tanuki, la monture (pip install pillow) : assets/tanuki.png, dans
l'ordre de `image` dans src/tanuki.rs, une ligne par pelage. Il regarde a droite, comme le renard.

Les cases ont de la place sous ses pattes (FLOOR) : quand il plane, son ventre
gonfle vers le bas, et son dos, ou est assis le heros, ne bouge pas."""
import math

from PIL import Image

from generate_hero import COLORS as FOX, Canvas, chain, lit

W, H = 48, 46
FLOOR = 32.6
COLORS = {
    "b": (158, 122, 92, 255), "B": (158, 122, 92, 255),   # le poil
    "v": (246, 226, 190, 255),                            # le ventre
    "m": (82, 60, 66, 255),                               # le masque et les pattes
    "w": (255, 246, 226, 255),                            # les joues, le museau
    "T": (158, 122, 92, 255), "S": (82, 60, 66, 255),     # la queue, ses anneaux
    "f": (104, 190, 74, 255), "F": (58, 128, 58, 255),    # sa feuille
    "p": (255, 150, 130, 255), "k": FOX["k"], "g": (255, 255, 255, 255),
    "r": (216, 76, 92, 255),                              # la bouche
    "c": (120, 205, 250, 255),                            # les gouttes de sueur
    "o": (250, 238, 212, 255), "O": (176, 132, 96, 255),  # l'oeuf et ses taches
}
PLAIN = "kgprc"


def coat(fur, belly, mask, cheeks, leaf, spots):
    leaf, dark = leaf
    parts = {"b": fur, "B": fur, "T": fur, "v": belly, "m": mask, "S": mask, "w": cheeks, "f": leaf, "F": dark, "O": spots}
    return {**COLORS, **{part: (*color, 255) for part, color in parts.items()}}


GREEN = (104, 190, 74), (58, 128, 58)
# Une ligne par pelage, dans l'ordre de `coat` dans src/tanuki.rs. Les taches de
# l'oeuf annoncent sa couleur.
COATS = [
    COLORS,
    coat((214, 104, 58), (255, 214, 170), (98, 44, 50), (255, 240, 220), GREEN, (214, 104, 58)),             # roux
    coat((226, 232, 244), (255, 255, 255), (104, 120, 158), (255, 255, 255), ((120, 200, 224), (62, 134, 176)), (134, 170, 214)),  # neige
    coat((238, 186, 70), (255, 240, 190), (138, 84, 44), (255, 248, 218), ((232, 98, 62), (168, 52, 50)), (236, 176, 48)),         # or
    coat((92, 98, 158), (190, 200, 238), (46, 44, 88), (222, 228, 250), ((250, 208, 84), (198, 142, 48)), (92, 98, 158)),          # nuit
    coat((244, 158, 184), (255, 232, 236), (150, 74, 116), (255, 244, 244), ((255, 206, 224), (222, 110, 150)), (240, 134, 170)),  # cerisier
]


def leg(c, x, y, foot, lift, dim=0):
    c.limb([(x, y), ((x + foot) / 2, y + 2.4), (foot, FLOOR - 1.7 - lift)], [2.6, 2.3, 1.9], "m", dim=dim)
    c.limb([(foot, FLOOR - 1.5 - lift), (foot + 1.7, FLOOR - 1.4 - lift)], 1.7, "m", dim=dim, edge=False)


def tail(c, x, y, angle, curl):
    points = chain(x, y, angle, curl, 4, 2.6)
    c.limb(points, [2.2, 3.4, 4, 3.6, 2], "T")
    for i in (1, 3):
        c.limb([points[i], points[i + 1]], [3.2 if i == 1 else 3.4, 3.6 if i == 1 else 2], "S", edge=False)
        middle = ((points[i][0] + points[i + 1][0]) / 2, (points[i][1] + points[i + 1][1]) / 2)
        c.ball(*middle, 1.5, 3, "T" if i == 1 else "S", edge=False)


def head(c, x, y, eyes="open", mouth="smile", ears=0, puff=0):
    for side, dim in ((3.2, 1), (-4.4, 0)):
        c.ball(x + side, y - 5.6 + ears, 2.6, 2.5, "m", dim=dim)
        c.ball(x + side + 0.2, y - 5.2 + ears, 1.2, 1.2, "p", edge=False)
    c.ball(x, y, 7.8 + puff, 6.4, "b")
    # Les joues claires, le masque autour des yeux, puis le museau.
    c.ball(x + 1.6, y + 3, 6 + puff, 3.3, "w", edge=False)
    c.ball(x - 0.6, y + 0.8, 2.8, 2.6, "m", edge=False)
    c.ball(x + 5.4, y + 0.6, 2, 2.4, "m", edge=False)
    c.line([(x - 3.4, y + 2.4), (x - 5.4, y + 3.8)], "m", over=True)
    c.ball(x + 4.4, y + 3, 3.6, 2.2, "w", edge=False)
    c.stamp(x + 5, y + 0.6, ["kkk", ".k."])
    if eyes == "open":
        for ex in (x - 1.4, x + 4):
            c.stamp(ex, y - 1, ["kg", "kk", "kk"])
    elif eyes == "shut":
        for ex in (x - 2, x + 3.6):
            c.stamp(ex, y + 0.6, ["ggg"])
    elif eyes == "happy":
        c.stamp(x - 2, y, [".g.", "g.g"])
        c.stamp(x + 3.6, y, ["g.", ".g"])
    else:  # il a peur
        c.stamp(x - 2, y - 1, ["ggg", "gkg", "ggg"])
        c.stamp(x + 3.6, y - 1, ["gg", "kg", "gg"])
    if mouth == "smile":
        c.stamp(x + 2, y + 4, ["k..k", ".kk."])
    elif mouth == "puff":  # les joues pleines
        c.stamp(x + 4, y + 4, ["kk"])
        c.ball(x + 0.4, y + 3.4, 1.7, 1.4, "p", edge=False)
    else:
        c.stamp(x + 2, y + 3.6, [".kk.", "krrk", ".kk."])
    if mouth != "puff":
        c.stamp(x - 3, y + 3, ["pp"])
    # La feuille des tanukis des contes japonais.
    c.plate([(x - 3.6, y - 7), (x - 0.6, y - 9.6), (x + 3.6, y - 8.8), (x + 1.2, y - 6)], "f")
    c.line([(x - 2.4, y - 7), (x + 2, y - 8.6)], "F")


def tanuki(front=(0, 0), back=(0, 0), front2=(0, 0), back2=(0, 0), bob=0, wag=(150, -24), nod=0, sweat=None, **face):
    """Chaque patte : (de combien elle avance, de combien elle se leve)."""
    c = Canvas(W, H)
    y = 23.4 - bob
    tail(c, 11.5, y + 1, *wag)
    leg(c, 15.5, y + 4, 15 + back2[0], back2[1], 1)
    leg(c, 28, y + 4, 28.5 + front2[0], front2[1], 1)
    c.ball(20.5, y, 11.4, 7.4, "b")
    c.ball(21.5, y + 3.6, 8.4, 3.8, "v", edge=False)
    leg(c, 13.5, y + 4.4, 12.5 + back[0], back[1])
    leg(c, 25.5, y + 4.6, 25.5 + front[0], front[1])
    head(c, 34, y - 3.2 + nod, **face)
    if sweat is not None:
        for dx, dy in ((-9, -5 - sweat), (-11, 0 - sweat), (9, -8 + sweat)):
            c.stamp(34 + dx, y - 3 + dy, ["c", "c"])
    return c


# La corde ou la tige qu'il serre, dans sa case (ROPE dans src/tanuki.rs).
ROPE = 33


def clinger(near, far, foot, other, rise=0, lean=0, wag=(236, -16), nod=0, **face):
    """Debout contre une corde, le ventre dessus. `near`, `far`, `foot`, `other` :
    la hauteur de ses mains et de ses pieds sur la corde ; ceux du fond d'abord."""
    c = Canvas(W, H)
    y = 27 - rise
    x = 21.5 + lean

    def grip(from_x, from_y, bend, at, wide, dim):
        c.limb([(from_x, from_y), ((from_x + ROPE) / 2 - 0.6, (from_y + at) / 2 + bend), (ROPE - 1, at)], [wide, wide - 0.2, 1.9], "m", dim=dim)
        c.ball(ROPE, at, 2.3, 2, "m", dim=dim, edge=False)

    tail(c, x - 5, y + 7, *wag)
    grip(x + 4, y + 6.4, -1, other, 2.7, 1)
    grip(x + 4, y - 4.6, 1.4, far, 2.4, 1)
    c.ball(x, y, 7.8, 10.6, "b")
    c.ball(x + 3.2, y + 1.6, 4.4, 8, "v", edge=False)
    head(c, x + 0.4, y - 13.6 + nod, **face)
    grip(x + 1, y + 7, -1.6, foot, 3, 0)
    grip(x + 1.4, y - 3.6, 2, near, 2.6, 0)
    return c


def climb(i):
    """Une patte attrape plus haut et le pied oppose se ramasse, puis il se hisse."""
    high = i < 2  # la main du fond est la plus haute
    pull = i % 2
    return clinger(near=(25.4 if high else 16.4) + (-1.6 if high else 2.6) * pull,
                   far=(16 if high else 25) + (2.6 if high else -1.6) * pull,
                   foot=(33 if high else 39.4) + 1.4 * pull, other=(39 if high else 32.6) + 1.4 * pull,
                   rise=1.8 * pull, lean=0.8 * pull, nod=-0.5 * pull, ears=-0.6 * pull,
                   wag=(236 + (16, 5, -14, -4)[i], -16), eyes="shut" if i == 3 else "open")


def hold(i):
    """Il se tient, la queue qui balance."""
    way = (0, 1, 0, -1)[i]
    return clinger(near=22.6, far=18.4, foot=37.6, other=34, rise=-0.4 * (i == 2), nod=0.5 * (i % 2),
                   wag=(236 + 14 * way, -16 - 4 * way), eyes="shut" if i == 2 else "open")


def balloon(size, kick, wag, eyes="shut"):
    """`size` : de 0 a 1, son ventre. Son dos reste a la meme hauteur."""
    c = Canvas(W, H)
    back = 16
    wide, tall = 11.4 + 3.4 * size, 7.4 + 5 * size
    y = back + tall
    tail(c, 21.5 - wide + 2, back + 7, *wag)
    for x, side in ((13 - 2 * size, -1), (30 + 3 * size, 1)):  # les pattes du fond
        c.limb([(x, y + 3), (x + side * 3, y + 5 + kick)], [2.2, 1.8], "m", dim=1)
    c.ball(21.5, y, wide, tall, "b")
    c.ball(22, y + tall * 0.24, wide * 0.8, tall * 0.7, "v", edge=False)
    c.stamp(22, y + tall * 0.5, ["B"])  # son nombril
    for x, side in ((14 - size, -1), (28 + 2 * size, 1)):
        c.limb([(x, y + tall * 0.55), (x + side * 3.4, y + tall * 0.55 + 2.4 - kick)], [2.4, 2], "m")
    head(c, 34 + size, back + 4.2, eyes=eyes, mouth="puff", puff=0.6 * size)
    return c


def egg(turn, crack=False):
    c = Canvas(W, H)
    x, y, lean = 24, FLOOR - 9.6, turn * 0.16
    pixels = {}
    for i, j, px, py in c.cells():
        dy = py - y
        dx = px - x - lean * -dy
        wide = 7.8 - max(0, -dy) * 0.22
        if (dx / wide) ** 2 + (dy / 9.4) ** 2 <= 1:
            light = 0.35 * dx / wide - 0.92 * dy / 9.4
            spots = any((dx - a) ** 2 + (dy - b) ** 2 <= r * r for a, b, r in ((-3.4, -2.6, 2), (3.8, 0.6, 2.2), (-2.4, 4.8, 2.1), (1.6, -6.4, 1.4)))
            pixels[i, j] = "O" if spots else "o", 1 if light > 0.55 else 0 if light > -0.42 else -1
    c.paint(pixels)
    # Une feuille posee dessus : on devine qui est dedans.
    top = x + lean * 9
    c.plate([(top - 4, y - 8.4), (top - 0.6, y - 11.4), (top + 4, y - 10.4), (top + 1.4, y - 7.6)], "f")
    c.line([(top - 2.6, y - 8.6), (top + 2.6, y - 10)], "F")
    return c


def images():
    walk = []
    for i in range(6):
        a = i * math.tau / 6
        step = lambda p: (3 * math.sin(a + p), max(0, 2.6 * math.cos(a + p)))
        walk.append(tanuki(front=step(0), back=step(math.pi), front2=step(math.pi), back2=step(0), bob=abs(math.sin(a)) * 1.2,
                           wag=(150 + 12 * math.sin(a), -24), nod=0.7 * math.cos(2 * a)))
    rest = [tanuki(wag=(150, -24)), tanuki(bob=-0.4, nod=0.5, wag=(160, -30)), tanuki(bob=-0.6, nod=0.8, wag=(150, -24), eyes="shut"),
            tanuki(bob=-0.4, nod=0.5, wag=(140, -18))]
    air = [tanuki(front=(4, 3.4), front2=(3, 4), back=(-3.4, 0.6), back2=(-2.4, 1.4), wag=(205, -10), nod=-0.6),
           tanuki(front=(2.6, 1.8), front2=(3, 2.6), back=(-1, 2.6), back2=(1, 2), wag=(120, -10), nod=0.4, ears=-0.4)]
    float_ = [balloon(0.45, 0, (160, -20)), balloon(1, 0, (165, -20), "happy"), balloon(0.94, 1.4, (150, -20), "happy")]
    flee = []
    for i in range(4):
        a = i * math.tau / 4 + 0.6
        step = lambda p: (5 * math.sin(a + p), max(0, 3.6 * math.cos(a + p)))
        flee.append(tanuki(front=step(0), front2=step(0.7), back=step(math.pi), back2=step(math.pi + 0.7), bob=abs(math.sin(a)) * 2,
                           wag=(190 + 14 * (-1) ** i, 8), eyes="scared", mouth="cry", ears=1, sweat=i % 2 * 2))
    eggs = [egg(turn) for turn in (0, 1, 0, -1)]
    # A la fin : d'autres scripts decoupent les images d'avant.
    return walk + rest + air + float_ + flee + eggs + [climb(i) for i in range(4)] + [hold(i) for i in range(4)]


def paint(canvas, colors=COLORS):
    return canvas.image(lambda part, level, x, y: colors[part] if part in PLAIN else lit(colors[part], level))


if __name__ == "__main__":
    canvases = images()
    sheet = Image.new("RGBA", ((W + 2) * len(canvases), (H + 2) * len(COATS)))
    for row, colors in enumerate(COATS):
        for i, canvas in enumerate(canvases):
            sheet.paste(paint(canvas, colors), ((W + 2) * i + 1, (H + 2) * row + 1))
    sheet.save("assets/tanuki.png")
    print(len(canvases), "images et", len(COATS), "pelages dans assets/tanuki.png")
