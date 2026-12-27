"""Habille le loup (pip install pillow) : assets/wolf/0.png, 1.png... une bande
par article de la boutique, dans l'ordre de outfits.png, avec une image par pose
de wolf.png. Les couleurs viennent de generate_outfits.py, les poses de
generate_wolf.py.

Une bande par fichier : le jeu ne charge que ce que le heros porte."""
import math, os
from concurrent.futures import ProcessPoolExecutor
from PIL import Image
from generate_outfits import BOOTS, COATS, FURS, INK, SCARVES, boot, rainbow, rgb, shade
from generate_wolf import COLORS, H, LEFT, POSES, TOP, W, Picture, blob, build, fill, lit, smooth, tail, turn

BODIES = [build(p) for p in POSES]

def blank():
    return Image.new("RGBA", (W, H))

def dot(img, x, y, color):
    x, y = x + LEFT, y + TOP
    if 0 <= x < W and 0 <= y < H:
        img.putpixel((x, y), color)

def paint(picture, colors):
    """Un dessin a part, avec ses propres lettres. "k" : le contour."""
    img = blank()
    for (x, y), c in picture.letters.items():
        dot(img, x, y, INK if c == "k" else lit(colors[c], picture.levels[x, y]))
    return img

# ---------------------------------------------------------------- Chapeaux
# Dessines comme la tete, avec le milieu du crane en (0, 0) : ils tournent avec
# elle. Le front est vers y = -6.
def cap(h, i):
    h.shape([(-8, -5), (-7.6, -11), (-1.5, -14), (5, -12), (7.6, -6.2), (0, -5)], "r", True)
    h.line([(-1.4, -14.2, 1.0), (-0.6, -14.2, 1.0)], "R")
    h.shape([(3, -8.4), (9, -8.2), (15, -5.8), (14.6, -4.2), (4, -4.8)], "R")

def santa(h, i):
    h.shape([(-7.6, -6), (-7, -12), (-10, -13), (-13.4, -9.6), (-15.6, -12), (-10, -18), (-2.4, -18), (4.6, -13), (7.4, -6)], "r")
    h.line([(-14.4, -9.4, 2.9), (-14.2, -9.4, 2.9)], "w")
    h.line([(-7.8, -5.8, 2.2), (7.6, -6.2, 2.2)], "w")

def top_hat(h, i):
    h.shape([(-6.4, -6), (-7.4, -20), (7.2, -20.6), (6.2, -6)], "b")
    h.shape([(-6.6, -7), (-6.8, -10.6), (6.6, -11), (6.4, -7)], "r", line=False)
    h.line([(-10.6, -6.4, 1.4), (10.8, -6.8, 1.4)], "b")

def wizard(h, i):
    h.shape([(-7.6, -6), (-4.8, -14), (-6.4, -20), (-11.6, -22.4), (-3.4, -24.4), (1.6, -18), (4.4, -12), (7.6, -6)], "p")
    for x, y in ((-1.6, -18.6), (1.6, -13), (-3.4, -12.6)):
        h.star(x, y, "y")
    h.shape([(-7.4, -7), (-6.6, -9.8), (6.2, -10), (7.4, -7)], "y", line=False)
    h.line([(-13, -5.6, 1.3), (0, -6.6, 1.7), (13.4, -6, 1.3)], "p")

def crown(h, i):
    h.shape([(-7.6, -5.4), (-9.4, -14.4), (-5.2, -11), (-3.6, -16.4), (0, -11.6), (3.8, -16.8), (5.4, -11.2), (9.4, -15), (7.6, -5.8)], "y")
    h.shape([(-7.6, -5.2), (-8, -7.8), (8, -8.2), (7.6, -5.6)], "Y", line=False)
    for x, c in ((-5, "r"), (0.2, "b"), (5.2, "r")):
        h.jewel(x, -9.6, c)

def pirate(h, i):
    h.shape([(-13.6, -5), (-12, -10), (-6, -13), (-3, -17), (4, -17.4), (7.4, -13.4), (13, -10.6), (15, -5.6), (6, -7), (0, -5.4), (-6, -6.4)], "B")
    h.line([(-13, -5.6, 0.9), (-6, -6.8, 0.9), (0.4, -5.8, 0.9), (6.4, -7.2, 0.9), (14.4, -6, 0.9)], "y", line=False)
    for j, row in enumerate((".www.", "wwwww", "wkwkw", "wwwww", ".w.w.")):
        for k, c in enumerate(row):
            if c != ".":
                h.dot(-1.4 + k, -14.6 + j, c)

def viking(h, i):
    for side in (-1, 1):
        x = 6.6 * side
        h.line([(x, -8, 2.3), (x + 4.6 * side, -9.4, 2.1), (x + 7.2 * side, -13, 1.5), (x + 6.6 * side, -17.4, 0.7)], "w")
    h.shape([(-7.8, -5.6), (-7, -11.6), (0, -15.4), (6.8, -12), (7.8, -6)], "s", True)
    h.shape([(-1.2, -5.6), (-1.2, -15), (1.4, -15), (1.4, -5.6)], "S", line=False)
    h.line([(-7.6, -6.2, 1.5), (7.8, -6.6, 1.5)], "y")

def fire(h, i):
    """Le feu bleu : des langues qui dansent d'une image a l'autre."""
    for part, c in ((1, "c"), (0.74, "b"), (0.44, "w")):
        points = [(-8.4 * part, -5)]
        for k in range(5):
            x = -8 + 4 * k
            tall = (7.5, 11.5, 16.5, 12, 8)[k] + 2.4 * math.sin(i * 2.4 + k * 1.9)
            points += [((x + 0.8 * math.sin(i * 1.7 + k)) * part, -5 - tall * part), ((x + 2) * part, -5 - (tall * 0.42 + 1) * part)]
        points[-1] = (8.4 * part, -5)
        h.shape(points, c, line=False, flat=True)

def royal_crown(h, i):
    h.shape([(-6, -8), (-5, -16), (0, -18.6), (5, -16.4), (6, -8)], "r", True)
    h.shape([(-7.8, -6), (-10, -17), (-5.6, -12), (-4, -19), (0, -12.6), (4.2, -19.4), (5.8, -12.2), (10.2, -17.4), (7.8, -6.4)], "y")
    for x, y, c in ((-9.8, -17.4, "b"), (-3.9, -19.6, "r"), (4.2, -20, "r"), (10, -17.8, "b")):
        h.jewel(x, y, c)
    for x, c in ((-5, "r"), (0.2, "b"), (5.2, "r")):
        h.jewel(x, -10.4, c)
    h.line([(-8.2, -5.8, 1.9), (8.2, -6.2, 1.9)], "w")
    for x in (-6, -1, 4):
        h.dot(x, -6, "k")

def winged_helmet(h, i):
    for side in (-1, 1):
        h.shape([(6.6 * side, -7), (14.6 * side, -13), (13.4 * side, -21), (9.4 * side, -16.4), (6 * side, -12)], "w", True)
        h.line([(8 * side, -10, 0.7), (12.4 * side, -16, 0.7)], "W")
    h.shape([(-8, -6), (-7.6, -13), (-3, -17), (3, -17), (7.6, -13), (8, -6)], "y")
    h.shape([(-2, -15.4), (0, -23), (2, -15.4)], "y")
    h.line([(-8.2, -6, 1.9), (8.2, -6.2, 1.9)], "Y")
    h.jewel(0.2, -11.4, "b")

RED, CREAM, GOLD = rgb("dc323c"), rgb("fff8e8"), rgb("ffcd28")
JEWELS = {"y": GOLD, "Y": rgb("c88c14"), "r": RED, "b": rgb("46a0f0"), "w": CREAM}
HATS = [
    (cap, {"r": RED, "R": rgb("a02030")}), (santa, {"r": RED, "w": CREAM}),
    (top_hat, {"b": rgb("534d70"), "r": RED}), (wizard, {"p": rgb("7d4bc8"), "y": GOLD}), (crown, JEWELS),
    (pirate, {"B": rgb("3a3650"), "w": CREAM, "y": GOLD}),
    (viking, {"w": CREAM, "s": rgb("b4bed2"), "S": rgb("8089a5"), "y": rgb("c88c14")}),
    (fire, {"c": rgb("2878f0"), "b": rgb("5ac8ff"), "w": rgb("f0ffff")}),
]

class Hat:
    """De quoi dessiner sur la tete du loup, ou qu'elle soit."""
    def __init__(self, center, angle, flip):
        self.center, self.angle, self.side = center, angle, -1 if flip else 1
        self.picture = Picture()

    def place(self, x, y):
        x, y = turn((x, y), self.angle)
        return self.center[0] + self.side * x, self.center[1] + y

    def shape(self, points, letter, soft=False, line=True, flat=False):
        points = smooth(points) if soft else points
        self.picture.add(fill([self.place(*p) for p in points]), letter, line=line, flat=flat)

    def line(self, points, letter, line=True):
        self.picture.add(blob([(*self.place(x, y), r) for x, y, r in points]), letter, line=line)

    def dot(self, x, y, letter):
        self.picture.put(*self.place(x, y), letter)

    def star(self, x, y, letter):
        x, y = self.place(x, y)
        for i, j in ((0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)):
            self.picture.put(x + i, y + j, letter, int(not i and not j))

    def jewel(self, x, y, letter):
        x, y = self.place(x, y)
        for i in (0, 1):
            for j in (0, 1):
                self.picture.put(x + i - 0.5, y + j - 0.5, letter, 1 if (i, j) == (0, 0) else 0 if i + j < 2 else -2)

def hat(draw, colors):
    frames = []
    for i, (p, (_, at)) in enumerate(zip(POSES, BODIES)):
        h = Hat(at["head"], -p["nod"], p["flip"])
        draw(h, i)
        if draw is not fire:
            h.picture.outline()
        frames.append(paint(h.picture, colors))
    return frames

# ---------------------------------------------------------------- Manteaux
def trunk_details(kind, x, y, side):
    """Ce qui distingue un manteau d'un autre : -1 ou -2 pour un pli, "front"
    pour un galon."""
    if kind == 4:  # l'armure : des plaques, et leurs rivets
        if side[0] % 6 < 1:
            return -3
        return 1 if side[0] % 6 < 2 else 0
    if kind == 5:  # la ceinture du ninja
        return "front" if -9 < side[0] < -6 else 0
    if kind in (0, 1, 2) and -8.4 < side[0] < -7.2:  # une couture
        return -2
    return 0

def coat(kind, main, front, cape, ermine=False):
    if not main:
        return tails(cape)
    frames = []
    for i, (p, (picture, at)) in enumerate(zip(POSES, BODIES)):
        img = blank()
        for (x, y), part in picture.parts.items():
            c, level = picture.letters[x, y], picture.levels[x, y]
            if c in "kK" or part not in ("trunk", "sleeve", "cuff"):
                continue
            if part == "cuff":
                color = front
            elif c == "v":
                color = front
            else:
                color = main
                if part == "trunk":
                    side = turn((x + 0.5 - at["neck"][0], y + 0.5 - at["neck"][1]), p["pitch"])
                    more = trunk_details(kind, x, y, side)
                    if more == "front":
                        color = front
                    else:
                        level = max(-3, min(1, level + more))
            dot(img, x, y, lit(color, level))
        if cape:
            img.alpha_composite(drape(i, cape, ermine))
        frames.append(img)
    return frames

def drape(i, color, ermine):
    """La cape : elle tombe sur la croupe, et s'envole avec l'echarpe."""
    p, (picture, at) = POSES[i], BODIES[i]
    flow, beat = min(p["flow"], 2.0), p["scarf"] * math.tau
    top = at["neck"][0] - 2.0, at["neck"][1] - 1.0
    # Du cou a l'ourlet ; deux bords, l'un sur le dos, l'autre sur le flanc.
    lift = -p["pitch"] + 0.40 * max(0, flow - 0.12)
    back, flank = [], []
    for k in range(9):
        t = k / 8
        ripple = (0.4 + 1.6 * min(flow, 1)) * t * math.sin(beat - t * 5)
        long = 27 * t
        x, y = -long, -4.2 + 6.4 * t ** 1.6 + ripple
        back.append(turn((x, y), lift))
        x, y = 5 - (long + 1) * 0.93, 5.5 + 9.5 * t ** 0.7 * (1 - 0.25 * min(flow, 1)) + ripple
        flank.append(turn((x, y), lift))
    # Un ourlet en vagues.
    (bx, by), (fx, fy) = back[-1], flank[-1]
    hem = [(bx + (fx - bx) * k / 6 - 1.6 * (k % 2), by + (fy - by) * k / 6) for k in range(1, 6)]
    edge = [(top[0] + x, top[1] + y) for x, y in back + hem + flank[::-1]]
    cloth = Picture()
    pixels = fill(edge)
    hems = {q for q in pixels if any((q[0] + a, q[1] + b) not in pixels for a, b in ((-3, 0), (-2, 2), (0, 3), (-3, -1)))
            and q[0] < top[0] - 6}
    def letter(x, y):
        if ermine and (x, y) in hems:
            return "w"
        # Les plis partent du cou.
        fold = math.atan2(y - top[1], top[0] - x) * 9 + 0.8 * math.sin(beat)
        return "C" if math.sin(fold * 1.7) < -0.35 else "c"
    cloth.add(pixels, letter)
    cloth.outline()
    img = paint(cloth, {"c": color, "C": shade(color, 0.74), "w": CREAM})
    if ermine:
        for x, y in hems:
            if x % 4 == 0 and y % 4 == 1:
                dot(img, x, y, INK)
    # La tete, l'echarpe et les pattes de devant passent devant elle.
    for (x, y), part in picture.parts.items():
        if part in ("head", "scarf") or part in ("leg", "cuff", "sleeve") and x > at["neck"][0] - 5:
            dot(img, x, y, (0, 0, 0, 0))
    return img

def tails(color):
    """Neuf queues en eventail, le bout en feu bleu. La sienne est dessous."""
    colors = {"w": rgb("5ac8ff"), "W": rgb("3296f0"), "o": color, "a": shade(color, 0.86)}
    frames = []
    for i, (p, (picture, at)) in enumerate(zip(POSES, BODIES)):
        fan = Picture()
        root = at["move"]((HIP_X, HIP_Y + p["squat"]))
        for k in (0, 8, 1, 7, 2, 6, 3, 5, 4):
            sway = 0.10 * math.sin(p["scarf"] * math.tau + k * 1.3 + i)
            one = Picture()
            tail(one, root, -0.35 + 0.29 * k - p["pitch"] * 0.6 + sway, 0.25 + 0.05 * k, 19 - 0.35 * abs(k - 4))
            pixels = {q: c for q, c in one.letters.items()}
            fan.add(set(pixels), lambda x, y: {"w": "wW"[k % 2]}.get(pixels[x, y], "oa"[k % 2]))
        own = {q for q, part in picture.parts.items() if part == "tail"}
        fan.outline()
        img = paint(fan, colors)
        for (x, y), c in picture.letters.items():
            if (x, y) in own:
                if (x, y) not in fan.letters:
                    dot(img, x, y, lit(color, picture.levels[x, y]))
            elif picture.parts.get((x, y)) or c != "k":
                dot(img, x, y, (0, 0, 0, 0))
        frames.append(img)
    return frames

HIP_X, HIP_Y = 18.8, 22.8

# ------------------------------------------------- Bottes, echarpes, pelages
def boots(color):
    frames = []
    for picture, _ in BODIES:
        img = blank()
        feet = {q for q, c in picture.letters.items() if c in "DK"}
        for x, y in feet:
            top, sole = boot(color, x / 2)
            c, level = picture.letters[x, y], picture.levels[x, y]
            if c == "K":
                shown = sole
            elif (x, y - 1) not in feet or (x, y - 2) not in feet:  # le revers
                shown = lit(shade(top, 1.12), 1)
            else:
                shown = lit(top, level)
            dot(img, x, y, shown)
        frames.append(img)
    return frames

def scarf(color):
    frames = []
    for picture, _ in BODIES:
        img = blank()
        for (x, y), c in picture.letters.items():
            if c == "t":
                dot(img, x, y, lit(color(x // 2), picture.levels[x, y]))
        frames.append(img)
    return frames

def fur(main, dark, light, line, eyes):
    frames = []
    for picture, _ in BODIES:
        img = blank()
        for (x, y), c in picture.letters.items():
            if c == "t":
                continue  # l'echarpe reste celle du heros
            if c in "gmf":
                color = COLORS[c]
            elif c == "e":
                color = eyes
            elif c in "kKn":
                color = line
            elif c in "wv":
                color = light
            elif c == "p":  # la joue, un peu rose
                color = tuple((3 * a + b) // 4 for a, b in zip(light, COLORS["p"]))
            else:
                part = {"a": 1, "A": 1, "D": 0.84, "d": 0.72, "s": 0.55}.get(c)
                if main is None:
                    color = shade(rainbow((x + y) * 0.3), 1 if part is None else 0.74 * part)
                else:
                    color = main if part is None else shade(dark, part)
            if c in "owvblBaADd":
                color = lit(color, picture.levels[x, y])
            dot(img, x, y, color)
        frames.append(img)
    return frames

def royal():
    """La tenue du roi des renards, d'un seul tenant."""
    parts = [coat(None, GOLD, CREAM, rgb("c8143c"), True), boots((RED, GOLD)),
             scarf(lambda x: INK if x % 3 == 1 else CREAM), hat(royal_crown, JEWELS)]
    frames = []
    for i, layers in enumerate(zip(*parts)):
        img = blank()
        for layer in layers:
            img.alpha_composite(layer)
        # Des eclats dores autour de lui, qui changent a chaque image.
        for x, y in [[(6, 30), (70, 12)], [(14, 14), (72, 40)], [(4, 46), (62, 6)]][i % 3]:
            for k in range(-3, 4):
                color = rgb("fffbe0") if abs(k) < 2 else GOLD
                img.putpixel((x + k, y), color)
                img.putpixel((x, y + k), color)
        frames.append(img)
    return frames

def guardian():
    """Le gardien des etoiles, d'un seul tenant."""
    night = rgb("3a3aa0")
    parts = [coat(None, rgb("ffb91e"), rgb("fff0a0"), night), boots((GOLD, rgb("c87814"))),
             scarf(lambda x: rgb("a0e6ff") if x % 3 == 1 else rgb("46a0f0")),
             hat(winged_helmet, {"y": GOLD, "Y": rgb("d28c14"), "w": rgb("ffffff"), "W": rgb("b4bed2"), "b": rgb("5ac8ff")})]
    frames = []
    for i, layers in enumerate(zip(*parts)):
        cloak = layers[0]
        for x in range(1, W - 1):
            for y in range(1, H - 1):
                r, g, b, a = cloak.getpixel((x, y))
                if a and b > r + 40 and (x // 2 * 5 + y // 2 * 3) % 19 == 0:
                    cloak.putpixel((x, y), rgb("ffe65a"))
        img = blank()
        for layer in layers:
            img.alpha_composite(layer)
        for x, y in [[(6, 30), (70, 12)], [(14, 14), (72, 40)], [(4, 46), (62, 6)]][i % 3]:
            for k in range(-3, 4):
                color = rgb("ffffff") if abs(k) < 2 else rgb("5ac8ff")
                img.putpixel((x + k, y), color)
                img.putpixel((x, y + k), color)
        frames.append(img)
    return frames

ARTICLES = ([(hat, h) for h in HATS] + [(coat, (k, *c)) for k, c in enumerate(COATS)] + [(boots, (c,)) for c in BOOTS]
            + [(scarf, (k,)) for k in range(len(SCARVES))] + [(fur, c) for c in FURS] + [(royal, ()), (guardian, ())])

def save(row):
    make, args = ARTICLES[row]
    if make is scarf:
        args = SCARVES[args[0]],
    sheet = Image.new("RGBA", ((W + 2) * len(POSES), H + 2))
    for i, frame in enumerate(make(*args)):
        sheet.paste(frame, ((W + 2) * i + 1, 1))
    sheet.save(f"assets/wolf/{row}.png", optimize=True)

if __name__ == "__main__":
    os.makedirs("assets/wolf", exist_ok=True)
    with ProcessPoolExecutor(4) as pool:
        list(pool.map(save, range(len(ARTICLES))))
    print(len(ARTICLES), "tenues dans assets/wolf/")
