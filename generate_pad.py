"""Dessine les boutons de manette (assets/ui/pad_buttons.png), les touches du
clavier (keycap.png, key_signs.png), la souris (mouse.png) et le fond des
rappels de touches (pad_bar.png). pip install pillow numpy"""
import os

import numpy as np
from PIL import Image

os.makedirs("assets/ui", exist_ok=True)

SIZE = 32
Y, X = np.mgrid[0:SIZE, 0:SIZE] + 0.5

INK = (30, 21, 38)
SIDE = (47, 39, 68)
TOP, BOTTOM = (98, 87, 130), (71, 61, 99)
RIM, EDGE = (178, 167, 210), (112, 100, 146)
WELL = (43, 35, 60)
WHITE, FAINT = (252, 249, 255), (158, 147, 190)
ORANGE, ORANGE_TOP, ORANGE_SIDE = (235, 125, 35), (255, 176, 84), (150, 70, 30)

# Le dessus d'un bouton est un peu plus haut que son socle.
LIFT = 3
CX, CY = 16, 14.5


# --- Les formes : la distance au bord, negative a l'interieur ---
def circle(cx, cy, r):
    return np.hypot(X - cx, Y - cy) - r


def box(x0, y0, x1, y1, radii):
    """Un rectangle aux coins ronds : haut gauche, haut droit, bas droit, bas gauche."""
    cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
    left, up = X < cx, Y < cy
    a, b, c, d = radii if isinstance(radii, tuple) else (radii,) * 4
    r = np.where(up, np.where(left, a, b), np.where(left, d, c))
    qx, qy = np.abs(X - cx) - (x1 - x0) / 2 + r, np.abs(Y - cy) - (y1 - y0) / 2 + r
    return np.minimum(np.maximum(qx, qy), 0) + np.hypot(np.maximum(qx, 0), np.maximum(qy, 0)) - r


def line(x0, y0, x1, y1, width):
    dx, dy = x1 - x0, y1 - y0
    t = np.clip(((X - x0) * dx + (Y - y0) * dy) / (dx * dx + dy * dy), 0, 1)
    return np.hypot(X - x0 - t * dx, Y - y0 - t * dy) - width / 2


def lines(points, width):
    return np.minimum.reduce([line(*a, *b, width) for a, b in zip(points, points[1:])])


def polygon(points):
    """Convexe, dans le sens des aiguilles d'une montre."""
    sides = []
    for (x0, y0), (x1, y1) in zip(points, points[1:] + points[:1]):
        dx, dy = x1 - x0, y1 - y0
        sides.append((dy * (X - x0) - dx * (Y - y0)) / np.hypot(dx, dy))
    return np.maximum.reduce(sides)


# --- La peinture ---
class Icon:
    def __init__(self):
        self.pixels = np.zeros((SIZE, SIZE, 4), np.uint8)

    def fill(self, mask, color):
        self.pixels[mask] = (*color, 255)

    def shade(self, mask, top, bottom):
        """Du clair en haut au sombre en bas, en quatre bandes nettes."""
        rows = np.where(mask.any(axis=1))[0]
        first, last = rows[0], rows[-1]
        for y in rows:
            t = min(int((y - first) / (last - first + 1) * 4), 3) / 3
            color = [round(a + (b - a) * t) for a, b in zip(top, bottom)]
            self.fill(mask & (np.arange(SIZE)[:, None] == y), color)

    def cap(self, shape, top=TOP, bottom=BOTTOM, rim=RIM, edge=EDGE, side=SIDE):
        """Une touche en relief. `shape(dy)` : son dessus, descendu de `dy`."""
        base = np.minimum.reduce([shape(dy) for dy in range(LIFT + 1)])
        self.fill(base <= 1.5, INK)
        self.fill(base <= 0, side)
        face = shape(0)
        self.shade(face <= 0, top, bottom)
        ring = (face <= 0) & (face > -1.2)
        self.fill(ring, edge)
        # La lumiere vient d'en haut.
        self.fill(ring & (shape(1.2) > 0), rim)
        return self

    def mark(self, shape, color):
        """Un signe grave : une ombre, puis sa couleur."""
        inside = shape <= 0 if shape.dtype != bool else shape
        self.fill(np.roll(inside, 1, axis=0) & (self.pixels[..., 3] > 0), WELL)
        self.fill(inside, color)
        return self


def round_cap():
    return Icon().cap(lambda dy: circle(CX, CY + dy, 13))


# --- Les lettres : aux traits de 2 pixels, et de 3 pour les boutons Xbox ---
LETTERS = {
    "L": "11.... 11.... 11.... 11.... 11.... 11.... 11.... 111111 111111",
    "R": "11111. 111111 11..11 11..11 11111. 11111. 11..11 11..11 11..11",
    "B": "11111. 111111 11..11 11111. 11111. 11..11 11..11 111111 11111.",
    "T": "111111 111111 ..11.. ..11.. ..11.. ..11.. ..11.. ..11.. ..11..",
    "S": ".11111 111111 11.... 11111. .11111 ....11 ....11 111111 11111.",
    "1": "..11 .111 1111 ..11 ..11 ..11 ..11 ..11 ..11",
    "2": "11111. 111111 ....11 ....11 .11111 11111. 11.... 111111 111111",
    "3": "11111. 111111 ....11 .1111. .1111. ....11 ....11 111111 11111.",
}
FACES = {
    "A": "...111... ..11111.. ..11111.. .111.111. .111.111. .111.111. 111...111 111111111 111111111 111...111 111...111",
    "B": "11111111. 111111111 111...111 111...111 11111111. 11111111. 111...111 111...111 111...111 111111111 11111111.",
    "X": "111...111 111...111 .111.111. .1111111. ..11111.. ...111... ..11111.. .1111111. .111.111. 111...111 111...111",
    "Y": "111...111 111...111 .111.111. .1111111. ..11111.. ...111... ...111... ...111... ...111... ...111... ...111...",
}


def text(word, cy, font=LETTERS):
    """Les pixels d'un mot, centre sur cette hauteur."""
    rows = [font[letter].split() for letter in word]
    width = sum(len(letter[0]) for letter in rows) + 2 * (len(rows) - 1)
    mask = np.zeros((SIZE, SIZE), bool)
    x, y = SIZE // 2 - width // 2, round(cy - len(rows[0]) / 2)
    for letter in rows:
        for dy, row in enumerate(letter):
            for dx, pixel in enumerate(row):
                mask[y + dy, x + dx] = pixel == "1"
        x += len(letter[0]) + 2
    return mask


# --- Les boutons ---
BLUE, RED, PINK, GREEN = (134, 180, 255), (255, 122, 118), (250, 160, 220), (98, 226, 176)
LIME, CORAL, SKY, GOLD = (134, 226, 98), (255, 112, 100), (104, 184, 255), (255, 208, 60)


def cross():
    a, b = 5, 2.8
    one = line(CX - a, CY - a, CX + a, CY + a, b)
    return np.minimum(one, line(CX - a, CY + a, CX + a, CY - a, b))


def ring():
    return np.abs(circle(CX, CY, 6)) - 1.2


def square():
    return np.abs(box(CX - 5, CY - 5.5, CX + 5, CY + 4.5, 0.5)) - 1.1


def triangle():
    points = [(CX, CY - 6), (CX + 6.4, CY + 4.5), (CX - 6.4, CY + 4.5), (CX, CY - 6)]
    return lines(points, 2.5)


def bumper(word):
    """L1 et R1 : large et plat, arrondi du cote exterieur."""
    corners = (8, 4, 4, 4) if word[0] == "L" else (4, 8, 4, 4)
    icon = Icon().cap(lambda dy: box(2, 6 + dy, 30, 23 + dy, corners))
    return icon.mark(text(word, 14.5), WHITE)


def trigger(word):
    """L2 et R2 : haut et bombe."""
    corners = (15, 7, 4, 4) if word[0] == "L" else (7, 15, 4, 4)
    icon = Icon().cap(lambda dy: box(4, 2 + dy, 28, 27 + dy, corners))
    return icon.mark(text(word, 17.5), WHITE)


def well():
    """Le creux d'ou sort un stick."""
    icon = Icon()
    icon.fill(circle(16, 16, 15.5) <= 0, INK)
    icon.fill(circle(16, 16, 14) <= 0, EDGE)
    icon.fill(circle(16, 16, 12.8) <= 0, WELL)
    return icon


def pressed_stick(word):
    icon = well().cap(lambda dy: circle(16, 14 + dy, 10))
    return icon.mark(text(word, 14), WHITE)


def arrow(side, reach, size):
    """Une petite fleche vers ce cote."""
    dx, dy = {"up": (0, -1), "down": (0, 1), "left": (-1, 0), "right": (1, 0)}[side]
    return lambda cx, cy: polygon([
        (cx + dx * (reach + size), cy + dy * (reach + size)),
        (cx + dx * reach - dy * size, cy + dy * reach + dx * size),
        (cx + dx * reach + dy * size, cy + dy * reach - dx * size),
    ])


SIDES = ("up", "down", "left", "right")


def stick():
    icon = well().cap(lambda dy: circle(16, 14.5 + dy, 5.5))
    for side in SIDES:
        icon.fill(arrow(side, 9.5, 2.5)(16, 16) <= 0, WHITE)
    return icon


def dpad(side):
    def plus(dy):
        tall = box(CX - 5, CY - 13 + dy, CX + 5, CY + 13 + dy, 3)
        return np.minimum(tall, box(CX - 13, CY - 5 + dy, CX + 13, CY + 5 + dy, 3))

    icon = Icon().cap(plus)
    lit = Icon().cap(plus, ORANGE_TOP, ORANGE, (255, 224, 160), (255, 176, 84), ORANGE_SIDE)
    arm = {
        "up": Y < CY - 5, "down": (Y > CY + 5) & (abs(X - CX) < 5), "left": X < CX - 5, "right": X > CX + 5,
    }[side]
    # Le contour reste le meme : seul le bras s'allume.
    changed = arm & (lit.pixels[..., :3] != np.array(INK)).any(axis=2)
    icon.pixels[changed] = lit.pixels[changed]
    for other in SIDES:
        icon.fill(arrow(other, 7, 3)(CX, CY) <= 0, WHITE if other == side else FAINT)
    return icon


def create():
    """Le petit bouton de la PS5, et ses trois rayons."""
    icon = round_cap()
    rays = [line(CX, 6, CX, 10, 2), line(8.5, 9, 11, 12, 2), line(23.5, 9, 21, 12, 2)]
    pill = box(CX - 5, 15, CX + 5, 20, 2.5)
    return icon.mark(np.minimum.reduce([*rays, pill]), WHITE)


def menu():
    bars = [box(CX - 6, y, CX + 6, y + 2, 0) for y in (9, 13, 17)]
    return round_cap().mark(np.minimum.reduce(bars), WHITE)


def view():
    """Deux fenetres l'une sur l'autre."""
    icon = round_cap()
    back, front = box(9, 8, 19, 16, 0.5), box(13, 12, 23, 20, 0.5)
    outline = (back <= 0) & (back > -2) & (front > 1)
    return icon.mark(outline | ((front <= 0) & (front > -2)), WHITE)


def house():
    icon = round_cap()
    roof = polygon([(CX, 6), (CX + 8, 14), (CX - 8, 14)]) <= 0
    walls = box(CX - 5, 13, CX + 5, 21, 0) <= 0
    door = box(CX - 2, 16, CX + 2, 21, 0) <= 0
    return icon.mark((roof | walls) & ~door, WHITE)


def face(letter, color):
    return round_cap().mark(text(letter, CY, FACES), color)


# Meme ordre que `icon_index` dans src/gamepad.rs : une ligne PlayStation, une
# ligne Xbox.
arrows = [dpad(side) for side in SIDES]
SONY = [
    round_cap().mark(cross(), BLUE), round_cap().mark(ring(), RED),
    round_cap().mark(square(), PINK), round_cap().mark(triangle(), GREEN),
    bumper("L1"), bumper("R1"), trigger("L2"), trigger("R2"),
    pressed_stick("L3"), pressed_stick("R3"),
    create(), menu(), house(), *arrows, stick(),
]
XBOX = [
    face("A", LIME), face("B", CORAL), face("X", SKY), face("Y", GOLD),
    bumper("LB"), bumper("RB"), trigger("LT"), trigger("RT"),
    pressed_stick("LS"), pressed_stick("RS"),
    view(), menu(), house(), *arrows, stick(),
]
sheet = np.vstack([np.hstack([icon.pixels for icon in row]) for row in (SONY, XBOX)])
Image.fromarray(sheet).save("assets/ui/pad_buttons.png")


# --- Le fond : 32x32, decoupable en 9 (bord de 12 pixels) ---
def bar():
    icon = Icon()
    plate = box(1, 1, 31, 30, 9)
    icon.fill(np.minimum(plate, box(1, 2, 31, 31, 9)) <= 0, INK)
    icon.fill(plate <= -2, EDGE)
    icon.fill((plate <= -2) & (box(1, 3, 31, 32, 9) > -2), RIM)
    icon.fill(plate <= -4, (52, 42, 74))
    # On devine le decor derriere.
    icon.pixels[..., 3] = np.where(plate <= -4, 238, icon.pixels[..., 3])
    return icon


Image.fromarray(bar().pixels).save("assets/ui/pad_bar.png")


# --- Le clavier : une touche vide, 32x32, decoupable en 9 (bord de 12 pixels) ---
keycap = Icon().cap(lambda dy: box(2, 2 + dy, 30, 27 + dy, 5))
Image.fromarray(keycap.pixels).save("assets/ui/keycap.png")

# Ce qui est grave dessus : 14x14, meme ordre que `sign` dans src/keycap.rs.
SIGNS = [
    # Fleches : gauche, droite, haut, bas.
    """
.....##.......
....###.......
...####.......
..############
.#############
.#############
..############
...####.......
....###.......
.....##.......""",
    None,
    """
......##......
.....####.....
....######....
...########...
..##########..
..##########..
.....####.....
.....####.....
.....####.....
.....####.....
.....####.....""",
    None,
    # Entree.
    """
............##
............##
............##
....##......##
...###......##
..############
.#############
..############
...###........
....##........""",
    # Majuscule.
    """
......##......
.....####.....
....##..##....
...##....##...
..##......##..
.####....####.
.####....####.
....##..##....
....##..##....
....######....
....######....""",
    # Tabulation.
    """
.......#....##
.......##...##
.......###..##
##########..##
###########.##
##########..##
.......###..##
.......##...##
.......#....##""",
    # Effacer.
    """
....##########
...###########
..####.###.###
.######.#.####
########.#####
.######.#.####
..####.###.###
...###########
....##########""",
    # Espace.
    """
##..........##
##..........##
##..........##
##############
##############""",
]


def sign(rows):
    drawn = rows.strip("\n").split("\n")
    tile = np.zeros((14, 14), bool)
    top = (14 - len(drawn)) // 2
    for y, row in enumerate(drawn):
        for x, pixel in enumerate(row):
            tile[top + y, x] = pixel == "#"
    return tile


left, up = sign(SIGNS[0]), sign(SIGNS[2])
tiles = [left, left[:, ::-1], up, up[::-1]] + [sign(rows) for rows in SIGNS[4:]]
signs = np.zeros((16, 16 * len(tiles), 4), np.uint8)
for i, tile in enumerate(tiles):
    cell = np.zeros((16, 16), bool)
    cell[1:15, 1:15] = tile
    part = signs[:, i * 16:(i + 1) * 16]
    part[np.roll(cell, 1, axis=0)] = (*WELL, 255)
    part[cell] = (*WHITE, 255)
Image.fromarray(signs).save("assets/ui/key_signs.png")


# --- Les fleches ensemble, puis la souris : gauche, droite, molette ---
def cluster():
    """Les quatre touches flechees, en petit."""
    icon = Icon()
    for side, x, y in (("up", 16, 8.5), ("left", 5.5, 20.5), ("down", 16, 20.5), ("right", 26.5, 20.5)):
        part = Icon().cap(lambda dy: box(x - 4, y - 5 + dy, x + 4, y + 4 + dy, 1.5))
        seen = part.pixels[..., 3] > 0
        icon.pixels[seen] = part.pixels[seen]
        icon.fill(arrow(side, -1, 3)(x, y - 0.5) <= 0, WHITE)
    return icon


def mouse(lit):
    def shape(dy):
        return box(6, 2 + dy, 26, 28 + dy, (9, 9, 9, 9))

    icon = Icon().cap(shape)
    glow = Icon().cap(shape, ORANGE_TOP, ORANGE, (255, 224, 160), (255, 176, 84), ORANGE_SIDE)
    inside = shape(0) <= 0
    half = {"left": X < 15, "right": X > 17, "wheel": np.zeros_like(inside)}[lit]
    button = inside & (Y < 14) & half
    icon.pixels[button] = glow.pixels[button]
    icon.fill(inside & (abs(Y - 14.5) < 1), WELL)
    icon.fill(inside & (abs(X - 16) < 1) & (Y < 14), WELL)
    wheel = box(14, 5, 18, 12, 1.5)
    icon.fill(wheel <= 1, INK)
    icon.fill(wheel <= 0, ORANGE_TOP if lit == "wheel" else RIM)
    return icon


tools = [cluster(), mouse("left"), mouse("right"), mouse("wheel")]
Image.fromarray(np.hstack([icon.pixels for icon in tools])).save("assets/ui/mouse.png")
