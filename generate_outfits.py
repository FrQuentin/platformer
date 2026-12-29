"""Genere les vetements de la boutique (pip install pillow) :
- assets/outfits.png : 1 ligne par article, 1 image par pose du renard ;
- assets/outfit_icons.png : 1 icone par article.
Le meme ordre est utilise dans src/shop.rs. Les poses viennent de
generate_hero.py : un vetement recolore les pixels du corps qu'il couvre, un
chapeau ou une cape est dessine en plus."""
import colorsys
import math
from PIL import Image
from generate_hero import COLORS, FIRST, HEIGHT, INK, PLAIN, POSES, WIDTH, Canvas, chain, layout, lit

SIDE, TOP = 6, 12  # place de chaque cote pour les neuf queues, et des chapeaux
WIDE, H = WIDTH + 2 * SIDE, HEIGHT + TOP
FRAMES = len(POSES)
LAYOUTS = [layout(i) for i in range(FRAMES)]
ICON = 24

def rgb(text):
    return tuple(int(text[i:i + 2], 16) for i in (0, 2, 4)) + (255,)

def shade(color, by):
    return tuple(max(0, min(255, int(c * by))) for c in color[:3]) + (255,)

def tinted(part, level, x, y):
    """Quand les parties sont deja des couleurs."""
    return lit(part, level)

WHITE, GOLD, RED = rgb("fff8e8"), rgb("ffcd28"), rgb("dc323c")

# --- Chapeaux : ils se posent a 2 pixels au-dessus de y, sur le front. x est le
# milieu du crane ---
BROW = 3.6  # le front est plus haut que le milieu du crane
class Mirror:
    """Dessine a l'envers, quand la tete se retourne."""
    def __init__(self, canvas, middle):
        self.canvas, self.middle = canvas, middle

    def flip(self, points):
        return [(2 * self.middle - x, y) for x, y in points]

    def ball(self, x, y, *rest, **more):
        self.canvas.ball(2 * self.middle - x, y, *rest, **more)

    def limb(self, points, *rest, **more):
        self.canvas.limb(self.flip(points), *rest, **more)

    def plate(self, points, *rest, **more):
        self.canvas.plate(self.flip(points), *rest, **more)

    def line(self, points, *rest, **more):
        self.canvas.line(self.flip(points), *rest, **more)

    def dot(self, x, y, *rest, **more):
        self.canvas.dot(2 * self.middle - x, y, *rest, **more)

def cap(c, x, y):
    c.ball(x - 0.4, y - 2, 6.9, 6.6, RED, below=y - 1.6)
    c.plate([(x + 1.5, y - 7.4), (x + 6, y - 4.5), (x + 6.4, y - 1.6), (x + 1, y - 1.6)], WHITE)
    c.ball(x + 3.8, y - 4.2, 1.3, 1.3, rgb("3c78dc"))
    c.limb([(x + 2, y - 1.8), (x + 10, y - 1.2)], [1.2, 0.9], shade(RED, 0.8))
    c.line([(x - 2.4, y - 8), (x - 3.2, y - 2.4)], RED, -1, over=True)
    c.ball(x - 0.4, y - 8.8, 1.3, 0.9, RED)

def santa(c, x, y):
    c.limb([(x, y - 4), (x - 2.4, y - 8.4), (x - 7.4, y - 9)], [5.8, 3.6, 1.6], RED, below=y - 2)
    c.line([(x + 1, y - 8), (x - 3, y - 7)], RED, -1, over=True)
    c.ball(x - 9, y - 7.4, 2.4, 2.4, WHITE)
    c.limb([(x - 6, y - 2.6), (x, y - 3), (x + 6, y - 2.6)], 1.8, WHITE)

def top_hat(c, x, y):
    felt = rgb("534c70")
    c.plate([(x - 5, y - 13.6), (x + 5.4, y - 13.6), (x + 4.8, y - 2), (x - 4.6, y - 2)], felt)
    c.plate([(x - 4.8, y - 5.8), (x + 5, y - 5.8), (x + 4.9, y - 3), (x - 4.7, y - 3)], RED, edge=False)
    c.line([(x + 2.6, y - 12), (x + 2.4, y - 7.4)], felt, 1)
    c.dot(x + 3, y - 4.6, GOLD, 1)
    c.limb([(x - 8, y - 2.8), (x, y - 1.9), (x + 8, y - 2.8)], 1.1, felt)

def wizard(c, x, y):
    cloth = rgb("7d4bc8")
    c.plate([(x - 6, y - 2.6), (x - 3.4, y - 10), (x - 6.6, y - 14.4), (x - 0.4, y - 14), (x + 3.6, y - 8), (x + 6, y - 2.6)], cloth)
    c.line([(x - 3, y - 10), (x + 0.6, y - 10.6)], cloth, -1, over=True)
    c.plate([(x - 6, y - 5), (x + 5, y - 5), (x + 6, y - 2.6), (x - 6, y - 2.6)], GOLD, edge=False)
    for a, b in ((0.4, -8), (-2.6, -12), (2.6, -6.6)):
        c.dot(x + a, y + b, rgb("ffe67a"), 1)
    c.limb([(x - 9.4, y - 2), (x, y - 1.8), (x + 9.4, y - 2.4)], [0.9, 1.4, 0.9], cloth)

def crown(c, x, y, gold=GOLD):
    c.plate([(x - 6.4, y - 9), (x - 3.4, y - 5.8), (x - 2.8, y - 9.4), (x, y - 11.6), (x + 2.8, y - 9.4), (x + 3.4, y - 5.8),
             (x + 6.6, y - 9), (x + 6, y - 1.8), (x - 6, y - 1.8)], gold)
    c.line([(x - 5.6, y - 2.4), (x + 5.4, y - 2.4)], gold, -1, over=True)
    for a, b, color in ((-4, -4.4, RED), (0, -5, rgb("46a0f0")), (3.8, -4.4, RED)):
        c.dot(x + a, y + b, color, 1)
        c.dot(x + a, y + b + 1, color)
    for a, b in ((-6, -9.4), (0, -11.8), (6, -9.4)):
        c.ball(x + a, y + b, 1.1, 1.1, RED if a == 0 else gold)

def pirate(c, x, y):
    felt = rgb("46415f")
    c.plate([(x - 9.6, y - 4.4), (x - 6, y - 8), (x - 2, y - 11), (x + 3, y - 11), (x + 7, y - 7.6), (x + 9.8, y - 4), (x + 6, y - 1.8), (x - 6, y - 1.8)], felt)
    c.line([(x - 8.6, y - 3.8), (x - 5.4, y - 2.4), (x + 5.4, y - 2.4), (x + 8.8, y - 3.6)], GOLD, 0, over=True)
    c.ball(x + 0.6, y - 7, 2.3, 2, WHITE, edge=False)
    for a, b in ((0, -5), (1, -5)):
        c.dot(x + a, y + b, WHITE)
    for a in (-0.6, 1.4):
        c.dot(x + a, y - 7, INK)
    for a, b in ((-2.6, -4.6), (3.6, -4.6), (-2.6, -9), (3.6, -9)):
        c.dot(x + a, y + b, WHITE)

def viking(c, x, y):
    steel = rgb("b4bed2")
    for side in (-1, 1):
        c.limb([(x + side * 5, y - 4.6), (x + side * 9, y - 6), (x + side * 9.6, y - 11)], [2, 1.6, 0.6], WHITE)
    c.ball(x, y - 2, 6.7, 7, steel, below=y - 1.6)
    c.line([(x + 0.4, y - 8.6), (x + 0.4, y - 3.6)], GOLD, 0)
    c.limb([(x - 5.8, y - 2.8), (x + 5.8, y - 2.8)], 1.1, rgb("c88c14"))
    for a in (-4, 0, 4):
        c.dot(x + a, y - 2.8, GOLD, 1)

def blue_fire(c, x, y):
    deep, mid, pale = rgb("2878f0"), rgb("5ac8ff"), rgb("e6ffff")
    for size, color in ((1, deep), (0.72, mid), (0.4, pale)):
        points = [(-6.4, 0)]
        for a, b in ((-7, -6), (-4.4, -4.4), (-3.4, -10), (-1.2, -6.6), (0.8, -13), (2.6, -6.8), (5, -9.6), (5, -4.6), (7.4, -6)):
            points.append((a, b))
        points.append((6.4, 0))
        c.plate([(x + a * (0.4 + 0.6 * size), y - 1.8 + b * size) for a, b in points], color, edge=False)
    c.limb([(x - 5.8, y - 2.2), (x + 5.8, y - 2.2)], 0.9, rgb("1e46b4"))

HATS = [cap, santa, top_hat, wizard, crown, pirate, viking, blue_fire]

def hat(shape):
    frames = []
    for _, (x, y, turned), _ in LAYOUTS:
        c = Canvas(WIDE, H, SIDE, TOP)
        shape(Mirror(c, x) if turned else c, x, y - BROW)
        frames.append(c.image(tinted))
    return frames

# --- Manteaux : (couleur, devant, cape) ---
COATS = [
    (rgb("3c78dc"), rgb("9cc4ff"), None),               # gilet
    (rgb("ffcd28"), rgb("c88c14"), None),               # impermeable
    (rgb("dc323c"), rgb("fff8e8"), None),               # Noel
    (rgb("453f5e"), rgb("ffcd28"), rgb("7d4bc8")),      # cape
    (rgb("b4bed2"), rgb("ffffff"), None),               # armure
    (rgb("2d2a3e"), rgb("dc323c"), None),               # ninja
    (rgb("2d2a3e"), rgb("fff8e8"), rgb("b01428")),      # vampire
    (None, None, rgb("fff8e8")),                        # neuf queues
]
# Les finitions : l'ourlet, puis les boutons.
TRIMS = [(rgb("285096"), GOLD), (rgb("e69614"), rgb("fff5c8")), (WHITE, INK), (GOLD, RED), (GOLD, rgb("788299")),
         (RED, None), (RED, RED), None]

# La cape flotte plus ou moins haut selon la pose.
CAPE_LIFT = {FIRST[name] + i: lift for name, lifts in {
    "course": [2, 2, 3, 2, 2, 2, 3, 2], "saut": [0, 1], "sommet": [3, 3], "chute": [3.6, 3.3],
    "atterrissage": [3, 1], "derapage": [2, 1], "nage": [2, 3, 2, 1], "brule": [3, 4, 3, 4],
    "touche": [4, 3], "victoire": [0, 1, 0, 1], "dash": [3, 4], "boule": [2], "pique": [3.7, 3.4], "assis": [1.4] * 4, "baille": [1.4] * 2, "gratte": [1.4] * 4, "ebroue": [1, 0, 1, 0], "equilibre": [1, 2, 1, 2], "panique": [2, 3, 2, 3], "ebroue en courant": [2, 2, 3, 2, 2, 2, 3, 2], "sieste": [2] * 4,
}.items() for i, lift in enumerate(lifts)}

def middle(pixels, parts):
    found = [place for place, (part, _) in pixels.items() if part in parts]
    return tuple(sum(p[k] for p in found) / len(found) for k in (0, 1)) if found else None

def hidden(i, parts="TW"):
    """Ce qui est devant une cape : tout le renard, sauf ces parties et leur
    contour."""
    pixels = LAYOUTS[i][0]
    front = {place for place, (part, _) in pixels.items() if part not in parts}
    return front | {(x + a, y + b) for x, y in front for a, b in ((1, 0), (-1, 0), (0, 1), (0, -1)) if (x + a, y + b) not in pixels}

def behind(img, i, parts="TW"):
    for x, y in hidden(i, parts):
        if 0 <= x < WIDTH and 0 <= y < HEIGHT:
            img.putpixel((x + SIDE, y + TOP), (0, 0, 0, 0))
    return img

def cloak(i, color, lining):
    pixels, (x, y, _), _ = LAYOUTS[i]
    c = Canvas(WIDE, H, SIDE, TOP)
    lift = CAPE_LIFT.get(i, 0)
    angle = 240 - 24 * lift
    x0, y0 = x - 3.4, y + 5.6
    c.limb(chain(x0, y0, angle, -6 if lift else 4, 3, 3.3 if lift else 2.8), [1.8, 2.7, 3.4, 3.6], color)
    shape = set(c.pixels)
    for px, py in shape:  # la doublure, sur le bord du bas
        if (px, py + 1) not in shape or (px, py + 1) in shape and (px, py + 2) not in shape and lift:
            c.pixels[px, py] = lining, -1
    c.line(chain(x0 - 0.5, y0 + 1, angle, -6 if lift else 4, 3, 2.6), color, -1, over=True)
    return behind(c.image(tinted), i)

def tails(color):
    """Neuf queues en eventail derriere lui, le bout en feu bleu."""
    frames = []
    for i, (pixels, (x, y, _), _) in enumerate(LAYOUTS):
        c = Canvas(WIDE, H, SIDE, TOP)
        fan(c, x - 6.4, min(y + 9.6, 20.4), color, i)
        frames.append(behind(c.image(tinted), i))
    return frames

def fan(c, x, y, color, step, size=1.0):
    for k in (0, 8, 1, 7, 2, 6, 3, 5, 4):  # celle du milieu est devant
        angle = 196 - 16.5 * k
        curl = (4 - k) * 2.2 + (3 if (k + step) % 2 else -3)
        tip = rgb("5ac8ff") if k % 2 else rgb("3296f0")
        points = chain(x, y, angle - curl, curl, 4, (4.05 + 0.25 * ((k + step) % 2)) * size)
        c.limb(points, [r * size for r in (1.2, 2, 2.6, 2.5, 0.9)], color, tip=(0.7, tip))

def coat(main, front, cape, trim=None):
    if not main:
        return tails(cape)
    frames = []
    hem, button = trim or (shade(main, 0.75), None)
    for i, (pixels, _, _) in enumerate(LAYOUTS):
        img = cloak(i, cape, front if front != WHITE else shade(cape, 0.6)) if cape else Image.new("RGBA", (WIDE, H))
        part = lambda x, y: pixels.get((x, y), (".", 0))[0]
        for (x, y), (name, level) in pixels.items():
            if name not in "bBav":
                continue
            color = front if name == "v" else main
            if name in "Bv" and part(x, y + 1) not in "bBva":
                color = hem
            img.putpixel((x + SIDE, y + TOP), lit(color, level))
        belly = middle(pixels, "v")
        if belly and button:
            for b in (-1, 1):
                place = round(belly[0]) , round(belly[1]) + b
                if part(*place) == "v":
                    img.putpixel((place[0] + SIDE, place[1] + TOP), button)
        frames.append(img)
    return frames

# --- Bottes ---
BOOTS = [rgb("dc323c"), rgb("50b45a"), rgb("96562d"), rgb("e6f0ff"), rgb("ffb400"),
         (rgb("f0f4ff"), rgb("28c8f0")), (rgb("ff9628"), rgb("dc281e")), None]

def boot(color, x):
    """La couleur du dessus et celle de la semelle."""
    if color is None:
        return rainbow(x * 1.3), rainbow(x * 1.3 + 3)
    return color if isinstance(color[0], tuple) else (color, shade(color, 0.6))

def boots(color):
    frames = []
    for pixels, _, _ in LAYOUTS:
        img = Image.new("RGBA", (WIDE, H))
        part = lambda x, y: pixels.get((x, y), (".", 0))[0]
        for (x, y), (name, level) in pixels.items():
            if name not in "DL":
                continue
            top, sole = boot(color, x * 0.7)
            shown = sole if part(x, y + 1) == "." else top
            # Le revers, en haut de la tige.
            level = max(level, 1) if name == "L" and part(x, y - 1) in "Bbv" else level
            img.putpixel((x + SIDE, y + TOP), lit(shown, level))
        frames.append(img)
    return frames

# --- Echarpes ---
def rainbow(x):
    r, g, b = colorsys.hsv_to_rgb((x % 9) / 9, 0.75, 1.0)
    return (int(r * 255), int(g * 255), int(b * 255), 255)

SCARVES = [lambda x: rgb("dc323c"), lambda x: rgb("5fc850"), lambda x: rgb("ff8cc8"),
           lambda x: rgb("fff8e8") if x % 4 < 2 else rgb("dc323c"), rainbow,
           lambda x: rgb("ffe65a") if x % 3 == 0 else rgb("28328c"),
           lambda x: [rgb("ffe65a"), rgb("ff9628"), rgb("dc281e")][x // 2 % 3],
           lambda x: rgb("fff5b4") if x % 4 == 1 else rgb("ffbe14")]

def scarf(color):
    frames = []
    for pixels, _, _ in LAYOUTS:
        img = Image.new("RGBA", (WIDE, H))
        for (x, y), (name, level) in pixels.items():
            if name == "t":
                img.putpixel((x + SIDE, y + TOP), lit(color(x), level))
        frames.append(img)
    return frames

# --- Pelages : poil, ombre, partie claire, contour, yeux ---
FURS = [
    (rgb("dcebfa"), rgb("96b4d7"), rgb("ffffff"), INK, rgb("1e6ed2")),           # polaire
    (rgb("a83c1e"), rgb("46231e"), rgb("ffe6be"), INK, INK),                     # panda roux
    (rgb("ff96c8"), rgb("d2559b"), rgb("fff0fa"), INK, rgb("7d28a0")),           # bonbon
    (rgb("37324f"), rgb("231e32"), rgb("6e6491"), rgb("120e1c"), rgb("ff3c3c")), # ombre
    (rgb("3cb4ff"), rgb("1e5adc"), rgb("e6ffff"), rgb("142864"), rgb("ffffff")), # esprit
    (rgb("4b2828"), rgb("ff6414"), rgb("ffa01e"), rgb("1e0f0f"), rgb("ffe65a")), # lave
    (None, None, rgb("ffffff"), INK, INK),                                       # arc-en-ciel
    (rgb("ffc81e"), rgb("d28200"), rgb("fff5aa"), rgb("643200"), rgb("643200")), # or
]

def fur(main, dark, light, line, eyes):
    frames = []
    for pixels, _, outline in LAYOUTS:
        img = Image.new("RGBA", (WIDE, H))
        beside = lambda x, y: any(pixels.get((x + a, y + b), (".",))[0] not in ".t" for a, b in ((1, 0), (-1, 0), (0, 1), (0, -1)))
        for x, y in outline:
            if 0 <= x < WIDTH and 0 <= y < HEIGHT and beside(x, y):
                img.putpixel((x + SIDE, y + TOP), line)
        for (x, y), (name, level) in pixels.items():
            if name == "t":
                continue  # l'echarpe reste celle du heros
            if name in "gm":
                color = COLORS[name]
            elif name in "ek":
                color = eyes if name == "e" else line
            elif name in "wvW":
                color = light
            elif name == "p":  # la joue, un peu rose
                color = tuple((3 * a + b) // 4 for a, b in zip(light, COLORS["p"]))
            elif main is None:
                color = shade(rainbow((x + y) * 0.42), 0.75 if name in "dDLh" else 1)
            else:
                color = dark if name in "dDLh" else main
            img.putpixel((x + SIDE, y + TOP), color if name in PLAIN else lit(color, level))
        frames.append(img)
    return frames

# --- Icones ---
def fitted(img):
    """Le dessin, au milieu d'une case."""
    img = img.crop(img.getbbox())
    assert img.width <= ICON and img.height <= ICON, img.size
    out = Image.new("RGBA", (ICON, ICON))
    out.paste(img, ((ICON - img.width) // 2, (ICON - img.height) // 2))
    return out

def hat_icon(shape):
    c = Canvas(30, 30)
    shape(c, 15, 20)
    return fitted(c.image(tinted))

def coat_icon(main, front, cape, trim):
    c = Canvas(ICON, ICON)
    hem, button = trim or (shade(main, 0.75), None)
    if cape:
        c.plate([(7, 3), (17, 3), (21.5, 20), (17, 22), (12, 20.5), (7, 22), (2.5, 20)], cape)
        for x, foot in ((9, 6.5), (15, 17.5)):
            c.line([(x, 8), (foot, 20)], cape, -1)
    for side in (-1, 1):
        x = lambda d: 12 + side * d
        c.limb([(x(4.6), 6.6), (x(7.8), 13.6)], [2.4, 1.8], main)
        c.limb([(x(7.6), 14), (x(8), 14.8)], 1.9, hem)
    c.plate([(6.4, 4), (17.6, 4), (17, 20), (7, 20)], main)
    c.plate([(10, 4), (14, 4), (14, 18), (10, 18)], front, edge=False)
    c.plate([(7, 17.6), (17, 17.6), (17, 20), (7, 20)], hem)
    c.plate([(8, 3), (16, 3), (13.6, 7), (10.4, 7)], hem)
    for y in (9, 12, 15) if button else ():
        c.dot(12, y, button)
        c.dot(11, y, button, 1)
    return c.image(tinted)

def boot_icon(color):
    c = Canvas(ICON, ICON)
    c.limb([(8, 7), (8, 16)], 3.6, "top")
    c.limb([(8, 16.6), (16.6, 17)], [3.6, 3.2], "top", edge=False)
    c.limb([(4.8, 5), (11.2, 5)], 1.8, "top")
    c.limb([(5.4, 20.6), (18.6, 20.6)], 1.3, "sole")
    c.line([(12, 13), (13.4, 15.4)], "top", 1)
    return c.image(lambda part, level, x, y: lit(boot(color, x * 0.7)[part == "sole"], level))

def scarf_icon(color):
    c = Canvas(ICON, ICON)
    c.limb([(14, 10), (16, 16), (15.6, 20.6)], [2, 2.6, 2.6], "s")
    c.limb([(10.4, 10), (9, 15), (9.6, 18)], [2, 2.6, 2.6], "s")
    c.limb([(4.4, 6.4), (12, 9.4), (19.6, 6.4)], [2.6, 3, 2.6], "s")
    c.ball(12, 10, 2.8, 2.6, "s")
    return c.image(lambda part, level, x, y: lit(color(x), level))

def fur_icon(frames):
    """Sa tete, avec l'echarpe."""
    x, y, _ = LAYOUTS[0][1]
    left, top = round(x) + SIDE - 11, TOP - 2
    out = Image.new("RGBA", (ICON, ICON))
    for img in (scarf(lambda x: COLORS["t"])[0], frames[0]):
        out.alpha_composite(img.crop((left, top, left + ICON, top + 19)), (0, 3))
    for place, (name, _) in LAYOUTS[0][0].items():
        a, b = place[0] + SIDE - left, place[1] + TOP - top + 3
        if (name not in "odwegpmkt" or place[0] < x - 7) and 0 <= a < ICON and 0 <= b < ICON:
            out.putpixel((a, b), (0, 0, 0, 0))
    for a in range(round(x) - 7 + SIDE - left):  # la queue et son contour
        for b in range(13, ICON):
            out.putpixel((a, b), (0, 0, 0, 0))
    return fitted(out)

articles = [(hat(shape), hat_icon(shape)) for shape in HATS]
for (main, front, cape), trim in zip(COATS, TRIMS):
    if main:
        image = coat_icon(main, front, cape, trim)
    else:
        c = Canvas(ICON, ICON)
        fan(c, 14.5, 20.5, cape, 0, 0.82)
        image = c.image(tinted)
    articles.append((coat(main, front, cape, trim), image))
for color in BOOTS:
    articles.append((boots(color), boot_icon(color)))
for color in SCARVES:
    articles.append((scarf(color), scarf_icon(color)))
for colors in FURS:
    frames = fur(*colors)
    articles.append((frames, fur_icon(frames)))

def sparkle(img, i, light, color):
    """Des eclats autour de lui, qui changent a chaque image."""
    for x, y in [[(4, 18), (42, 8)], [(7, 9), (43, 21)], [(3, 26), (40, 13)]][i % 3]:
        img.putpixel((x, y), light)
        for px, py in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)):
            img.putpixel((px, py), color)

def costume(parts, light, color):
    """Une tenue d'un seul tenant : tous ses calques, et des eclats."""
    frames = []
    for i, layers in enumerate(zip(*parts)):
        img = Image.new("RGBA", (WIDE, H))
        for layer in layers:
            img.alpha_composite(layer)
        sparkle(img, i, light, color)
        frames.append(img)
    return frames

# --- La tenue du roi des renards : la recompense des 45 grosses pieces ---
def royal_crown(c, x, y):
    c.ball(x, y - 5, 5.4, 6.4, rgb("c8143c"), below=y - 2)
    crown(c, x, y - 1.4)
    c.limb([(x - 6, y - 2.2), (x + 6, y - 2.2)], 1.4, WHITE)
    for a in (-4.6, -1, 2.6, 5.6):
        c.dot(x + a, y - 2.2, INK)

articles.append((costume([
    coat(rgb("ffcd28"), rgb("fff8e8"), rgb("c8143c"), (rgb("c88c14"), RED)),
    boots((rgb("dc323c"), rgb("ffcd28"))),
    scarf(lambda x: INK if x % 4 == 1 else rgb("fff8e8")),  # hermine
    hat(royal_crown)], rgb("fffbe0"), rgb("ffcd28")), hat_icon(royal_crown)))

# --- Le gardien des etoiles : la recompense du monde secret. Une armure d'or,
# un casque aile et une cape de nuit. Toujours apres celle du roi ---
NIGHT, STAR = rgb("3a3aa0"), rgb("ffe65a")

def winged(c, x, y):
    for side in (-1, 1):
        for k, (a, b) in enumerate(((10.4, -11), (10.6, -8), (9.4, -5))):
            c.limb([(x + side * 5, y - 4), (x + side * a, y + b)], [1.5, 0.8], rgb("ffffff"))
    c.ball(x, y - 2, 6.7, 7.4, GOLD, below=y - 1.6)
    c.plate([(x - 1.4, y - 11), (x + 1.8, y - 11), (x + 1.4, y - 6), (x - 1, y - 6)], rgb("d28c14"))
    c.limb([(x - 5.8, y - 2.8), (x + 5.8, y - 2.8)], 1.1, rgb("d28c14"))
    c.ball(x + 0.4, y - 5.2, 1.7, 1.9, rgb("5ac8ff"))
    c.dot(x + 0.8, y - 6.4, rgb("ffffff"))

def guardian_coat():
    frames = coat(rgb("ffb91e"), rgb("fff0a0"), NIGHT, (rgb("fff5c8"), rgb("5ac8ff")))
    for img in frames:  # des etoiles cousues sur la cape
        for x in range(WIDE):
            for y in range(H):
                if img.getpixel((x, y)) == NIGHT and (x * 2 + y * 3) % 11 == 0:
                    img.putpixel((x, y), STAR)
    return frames

articles.append((costume([
    guardian_coat(), boots((rgb("ffcd28"), rgb("c87814"))),
    scarf(lambda x: rgb("a0e6ff") if x % 4 == 1 else rgb("46a0f0")),
    hat(winged)], rgb("ffffff"), rgb("5ac8ff")), hat_icon(winged)))

if __name__ == "__main__":  # generate_wolf_outfits.py ne prend que les couleurs
    # Marge transparente d'un pixel autour de chaque case.
    outfits = Image.new("RGBA", ((WIDE + 2) * FRAMES, (H + 2) * len(articles)))
    icons = Image.new("RGBA", ((ICON + 2) * len(articles), ICON + 2))
    for row, (frames, image) in enumerate(articles):
        for i, frame in enumerate(frames):
            outfits.paste(frame, ((WIDE + 2) * i + 1, (H + 2) * row + 1))
        icons.paste(image, ((ICON + 2) * row + 1, 1))
    outfits.save("assets/outfits.png")
    icons.save("assets/outfit_icons.png")
