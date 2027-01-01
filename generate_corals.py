"""Dessine assets/corals.png : les coraux du fond de l'eau (pip install pillow).
Une ligne par forme, dans l'ordre de `coral` (src/coral.rs) : les grands, puis
les petits. Dans chaque ligne, quatre couleurs de huit images dans le courant.
Chaque image fait 32x32, le pied du corail au milieu, en bas.
Pour regenerer : python3 generate_corals.py"""
import math, random
from PIL import Image

N, FRAMES = 32, 8
MIDDLE = N // 2

def rgb(text):
    return tuple(int(text[i:i + 2], 16) for i in (0, 2, 4))

INK = rgb("2a1c3c")
# Sombre, moyen, clair, et le bout des branches.
COLORS = [[rgb(c) for c in line.split()] for line in (
    "a83060 e8587c ff94a4 ffdcd4",
    "b8502c f48c44 ffbc68 fff0b8",
    "6838a0 a064d8 cc98f4 f0dcff",
    "1c7c80 34bcac 84ecd0 e0fff0",
)]

class Shape:
    """Des pixels, chacun avec sa teinte, de 0 (sombre) a 3 (le bout). None : un trou."""
    def __init__(self):
        self.dots = {}

    def put(self, x, y, tone):
        """`y` : la hauteur au-dessus du sol."""
        self.dots[round(x), round(y)] = tone

    def limb(self, a, b, width):
        """Une branche ronde : claire a gauche, sombre a droite."""
        steps = max(1, round(math.dist(a, b) * 2))
        for i in range(steps + 1):
            x = a[0] + (b[0] - a[0]) * i / steps
            y = a[1] + (b[1] - a[1]) * i / steps
            for k in range(width):
                tone = 1 if width < 2 else 2 if k == 0 else 0 if k == width - 1 and width > 2 else 1
                self.put(math.floor(x - width / 2 + 0.5) + k, y, tone)

    def image(self, colors, lean=lambda height: 0):
        img = Image.new("RGBA", (N, N))
        dots = {(x + lean(y), y): tone for (x, y), tone in self.dots.items()}
        near = ((1, 0), (-1, 0), (0, 1), (0, -1))
        edge = {(x + i, y + j) for x, y in dots for i, j in near} - set(dots)
        for places, color in ((edge, lambda _: INK), (dots, lambda place: INK if dots[place] is None else colors[dots[place]])):
            for x, y in places:
                if 0 <= x + MIDDLE < N and 0 <= y < N:
                    img.putpixel((x + MIDDLE, N - 1 - y), color((x, y)) + (255,))
        return img

def waves(frame, reach, tall):
    """Le courant penche le haut, pas le pied."""
    wind = math.sin(math.tau * frame / FRAMES)
    return lambda height: round(wind * reach * (max(0, height) / tall) ** 1.5)

def branches(shape, x, y, angle, long, width, dice, tips):
    a, b = x + math.cos(angle) * long, y + math.sin(angle) * long
    shape.limb((x, y), (a, b), width)
    if long < 4.5:
        tips.append((a, b))
        return
    for side in (-1, 1):
        turn = side * dice.uniform(0.35, 0.6)
        branches(shape, a, b, angle + turn, long * dice.uniform(0.66, 0.8), max(2, width - 1), dice, tips)

def antler(frame):
    """Le corail en bois de cerf."""
    shape, dice, tips = Shape(), random.Random(5), []
    for x, angle, long in ((-2, 2.15, 7), (2, 1.0, 7), (0, 1.6, 9)):
        branches(shape, x, 0, angle, long, 4, dice, tips)
    for x, y in tips:
        shape.put(x, y, 3)
        shape.put(x - 1, y, 3)
    return shape, waves(frame, 0.8, 26)

def fan(frame):
    """La gorgone : un eventail nervure, qui se balance."""
    shape = Shape()
    for y in range(5, 29):
        for x in range(-14, 15):
            angle = math.atan2(y - 2, x)
            far = math.hypot(x, y - 2)
            # Le bord est festonne.
            edge = 23 - 7 * abs(math.cos(angle)) ** 1.5 + 1.3 * math.cos(angle * 16)
            if far > edge or not 0.5 < angle < math.pi - 0.5:
                continue
            if far > edge - 1.3:
                tone = 3
            elif (round(x * 0.9 + y) % 4 == 0) != (round(y - x * 0.9) % 4 == 0):
                tone = 2 if x < 3 else 1
            else:
                tone = 1 if x < 3 else 0
            shape.put(x, y, tone)
    for angle in (0.8, 1.18, 1.57, 1.96, 2.34):  # les nervures
        for k in range(36):
            k /= 2
            shape.put(math.cos(angle) * k, 3 + math.sin(angle) * k, 0)
    shape.limb((0, 0), (0, 7), 3)
    return shape, waves(frame, 2.4, 28)

def rose(frame):
    """Le corail en rose : des feuilles rondes, les plus basses devant."""
    shape = Shape()
    for x, y, wide, tall in ((0, 13, 8, 8), (-7, 9, 6, 7), (7, 10, 6, 7), (1, 6, 7, 6), (-9, 3, 5, 4), (9, 3, 5, 4), (-3, 2, 6, 4)):
        for j in range(-tall, tall + 1):
            for i in range(-wide, wide + 1):
                far = math.hypot(i / (wide + 0.3), j / (tall + 0.3))
                if far > 1 or y + j < 0:
                    continue
                frill = 1 if (i + 20) % 3 else 0
                tone = 3 if far > 0.8 and j > 0 and frill else 2 if far > 0.6 and j > 0 else 0 if j < -tall * 0.3 else 1
                shape.put(x + i, y + j, tone)
    return shape, waves(frame, 0.8, 24)

def tubes(frame):
    """Des eponges en tuyaux, la bouche ouverte, qui respirent."""
    shape = Shape()
    breath = round(0.5 + 0.5 * math.sin(math.tau * frame / FRAMES))
    for foot, x, tall, wide in ((-1, -5, 20, 5), (2, 6, 15, 5), (-3, -10, 9, 4), (4, 11, 7, 4), (0, 1, 10, 5)):
        tall += breath if tall % 2 == 0 else 1 - breath
        for y in range(tall):
            part = y / tall
            middle = foot + (x - foot) * part ** 0.7
            grows = wide - 1 + round(part * 1.6)
            left = round(middle - grows / 2)
            for k in range(grows):
                tone = 2 if k == 0 else 0 if k == grows - 1 else 1
                shape.put(left + k, y, 0 if y % 4 == 2 and k == 2 else tone)
        # La bouche : un bord clair autour d'un trou sombre.
        for row, cells in enumerate(("0111110", "1xxxxx1", "0111110")):
            for k, cell in enumerate(cells):
                if cell != "0":
                    shape.put(round(x) - 3 + k, tall - 1 + row, 3 if cell == "1" else None)
    return shape, waves(frame, 0, 22)

def brain(frame):
    """Le corail cerveau : une boule et ses sillons."""
    shape = Shape()
    for y in range(10):
        half = round(7.4 * math.sqrt(max(0, 1 - (y / 10) ** 2)))
        for x in range(-half, half + 1):
            groove = math.sin(x * 1.25 + 1.6 * math.sin(y * 0.9)) + 0.35 * math.cos(y * 1.7)
            light = y - x * 0.6
            shape.put(x, y, 0 if groove > 0.45 or light < -2 else 3 if light > 9 else 2 if light > 4 else 1)
    return shape, waves(frame, 0, 10)

def anemone(frame):
    """Des tentacules qui ondulent l'un apres l'autre."""
    shape = Shape()
    for y in range(5):
        half = 4 if y in (0, 4) else 3
        for x in range(-half, half + 1):
            shape.put(x, y, 2 if x < -1 else 0 if x > 2 else 1)
    for i in range(7):
        x = (i - 3) * 1.5
        tall = 9 - abs(i - 3)
        for k in range(tall):
            wave = math.sin(math.tau * (frame / FRAMES - k / 11 + i / 9))
            place = x + (i - 3) * k * 0.1 + wave * k / tall * 1.5
            shape.put(place, 5 + k, 3 if k == tall - 1 else 2 if i % 2 else 1)
    return shape, waves(frame, 0, 14)

def twig(frame):
    """Une petite pousse."""
    shape = Shape()
    for a, b in (((0, 0), (0, 7)), ((0, 3), (-5, 8)), ((0, 4), (4, 9)), ((-5, 8), (-5, 11)), ((4, 9), (4, 12)), ((0, 7), (-1, 13))):
        shape.limb(a, b, 2)
    for x, y in ((-5, 12), (4, 13), (-1, 14)):
        shape.put(x, y, 3)
        shape.put(x - 1, y, 3)
    return shape, waves(frame, 0.8, 14)

# L'ordre de `coral` : d'abord les grands.
KINDS = [antler, fan, rose, tubes, brain, anemone, twig]

if __name__ == "__main__":
    side = N + 2
    out = Image.new("RGBA", (side * FRAMES * len(COLORS), side * len(KINDS)))
    for row, kind in enumerate(KINDS):
        for column, colors in enumerate(COLORS):
            for frame in range(FRAMES):
                shape, lean = kind(frame)
                place = ((column * FRAMES + frame) * side + 1, row * side + 1)
                out.paste(shape.image(colors, lean), place)
    out.save("assets/corals.png", optimize=True)
