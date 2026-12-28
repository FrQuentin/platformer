"""Dessine les images de l'histoire (pip install pillow), avec les personnages
et les decors du jeu : a relancer s'ils changent.
- assets/story/NOM.png : une scene en plein ecran, ses 8 images l'une sous
  l'autre. Un ecran 16:9 en montre 320x180, au milieu et en bas : le reste est
  pour les ecrans plus larges ou plus hauts ;
- assets/story/bubble.png et tail.png : la bulle, et sa pointe ;
- assets/story/grounds.png : le sol de chaque monde, pour le generique ;
- assets/story/kuro.png : Kuro apaise qui marche, pour le generique."""
import math, os, random
from functools import cache
from multiprocessing import Pool
from PIL import Image, ImageDraw
from generate_bosses import FIRST as BOSS_FIRST
from generate_hero import FIRST, HEIGHT, WIDTH
from generate_victory import altar

OUT = "assets/story"
FRAMES = 8
# Une image entiere, puis ce qu'on en voit toujours : de LEFT a RIGHT, sous TOP.
# G : le sol. Le bas est cache par la bulle.
W, H = 430, 240
LEFT, RIGHT, TOP, MID, G = 55, 375, 60, 215, 190
INK = (35, 25, 40, 255)
IDLE, LOOK, RUN, FALL, HURT, WIN, SIT, SLEEP = (
    FIRST[name] for name in ("repos", "regard", "course", "chute", "touche", "victoire", "assis", "sieste"))
SCARAB, QUEEN, JELLY, KURO, CAPTAIN = range(5)
WORLDS = ["desert", "ice", "haunted", "clouds", "factory", "space", "candy", "ocean", "neon", "castle", "island", "pirate"]
ROWS = ["meadow", "cave"] + WORLDS

def load(name):
    return Image.open(f"assets/{name}.png").convert("RGBA")

HERO, OUTFITS, BOSSES = load("hero"), load("outfits"), load("bosses")
GROUNDS, TOPS = load("grounds"), load("tops")
BACK = 10  # le dessus du sol, au-dessus de sa case
MAST, MEDAL = load("mast"), load("medal")

def tile(world, column, row, top):
    """Une case de grounds.png : voir generate_grounds.py."""
    x, y = 4 * top + column % 4, 4 * ROWS.index(world) + row % 4
    return GROUNDS.crop((x * 18 + 1, y * 18 + 1, x * 18 + 17, y * 18 + 17))

def cap(world, column):
    """Le dessus de cette case, derriere les pieds : voir generate_depth.py."""
    x, y = 18 * (column % 4) + 1, 28 * ROWS.index(world) + 1
    return TOPS.crop((x, y, x + 16, y + BACK))

def hero(i):
    return HERO.crop((i * WIDTH, 0, (i + 1) * WIDTH, HEIGHT))

def boss(row, i):
    return BOSSES.crop((i * 50 + 1, row * 50 + 1, i * 50 + 49, row * 50 + 49))

def recolor(img, change):
    out = img.copy()
    for x in range(img.width):
        for y in range(img.height):
            color = img.getpixel((x, y))
            if color[3]:
                out.putpixel((x, y), change(*color[:3]) + (255,))
    return out

def kuro(i, calm=False):
    """Apaise, ses yeux ne sont plus rouges mais bleus."""
    def soften(r, g, b):
        return (120, 210, 255) if calm and r > 180 and g < 130 and b < 130 else (r, g, b)
    return recolor(boss(KURO, i), soften)

def king(i):
    """Le Roi des renards : tout en or et en lumiere."""
    def gild(r, g, b):
        light = (r + g + b) / 3
        if r > 180 and g < 130 and b < 130:
            return (60, 140, 230)
        if light < 45:
            return (150, 90, 30)
        if b > 150 and b > g + 40:  # les neuf queues
            return (255, 214, 90) if r > 150 else (255, 180, 50)
        return tuple(min(255, round(v)) for v in (light * 0.4 + 200, light * 0.6 + 165, light * 0.9 + 90))
    return recolor(boss(KURO, i), gild)

def flip(img):
    return img.transpose(Image.FLIP_LEFT_RIGHT)

def paste(img, sprite, x, y, zoom=1):
    """x : le milieu, y : les pieds."""
    sprite = big(sprite, zoom)
    put(img, sprite, x - sprite.width / 2, y - sprite.height)

def tint(img, color, strength):
    return Image.blend(img, Image.new("RGBA", img.size, color + (255,)), strength)

def backdrop(sky, names, left=40, lift=30, orb=None):
    """Le decor d'un monde, remonte de `lift` : le sol cache le bas."""
    img = load(f"background/{sky}").resize((512, 240)).crop((0, 0, W, H))
    if orb:
        name, x, y, zoom = orb
        disc = big(load(f"background/{name}"), zoom)
        put(img, disc, x - disc.width // 2, y - disc.height // 2)
    for name in names:
        layer = load(f"background/{name}")
        put(img, layer, -left, -lift)
    return img

def put(img, part, x, y):
    """Comme alpha_composite, meme si `part` depasse."""
    x, y = round(x), round(y)
    box = (max(0, -x), max(0, -y), min(part.width, img.width - x), min(part.height, img.height - y))
    if box[0] < box[2] and box[1] < box[3]:
        img.alpha_composite(part, (max(0, x), max(0, y)), box)

@cache
def grown(data, w, h, zoom):
    """Agrandit en arrondissant les escaliers (Scale2x et Scale3x)."""
    img = Image.frombytes("RGBA", (w, h), data)
    src = img.load()
    at = lambda x, y: src[x, y] if 0 <= x < w and 0 <= y < h else (0, 0, 0, 0)
    out = Image.new("RGBA", (w * zoom, h * zoom))
    dst = out.load()
    for y in range(h):
        for x in range(w):
            a, b, c = at(x - 1, y - 1), at(x, y - 1), at(x + 1, y - 1)
            d, e, f = at(x - 1, y), at(x, y), at(x + 1, y)
            g, n, i = at(x - 1, y + 1), at(x, y + 1), at(x + 1, y + 1)
            cells = [e] * (zoom * zoom)
            if b != n and d != f:
                if zoom == 2:
                    cells = [d if d == b else e, f if b == f else e, d if d == n else e, f if n == f else e]
                else:
                    cells = [
                        d if d == b else e, b if (d == b and e != c) or (b == f and e != a) else e, f if b == f else e,
                        d if (d == b and e != g) or (d == n and e != a) else e, e,
                        f if (b == f and e != i) or (n == f and e != c) else e,
                        d if d == n else e, n if (d == n and e != i) or (n == f and e != g) else e, f if n == f else e]
            for k, color in enumerate(cells):
                dst[x * zoom + k % zoom, y * zoom + k // zoom] = color
    return out

def big(sprite, zoom):
    if zoom == 1:
        return sprite
    if zoom == 4:
        return big(big(sprite, 2), 2)
    return grown(sprite.tobytes(), *sprite.size, zoom)

def ground(img, world, y):
    for column in range(-(-img.width // 16)):
        for row, below in enumerate(range(y, img.height, 16)):
            img.alpha_composite(tile(world, column, row, row == 0), (column * 16, below))
        img.alpha_composite(cap(world, column), (column * 16, y - BACK))

BLUES = [(38, 92, 220), (70, 160, 250), (150, 225, 255), (240, 252, 255)]

def glow(img, x, y, radius, strength, color=(110, 190, 255)):
    """Un halo, en anneaux nets comme ceux du soleil."""
    for part in (1, 0.72, 0.46):
        halo = Image.new("RGBA", img.size)
        r = radius * part
        ImageDraw.Draw(halo).ellipse((x - r, y - r, x + r, y + r), fill=color + (strength,))
        img.alpha_composite(halo)

def flame(img, x, y, size, t):
    """La Flamme bleue. y : son pied ; t : de 0 a 1, en boucle."""
    d = ImageDraw.Draw(img)
    turn = 2 * math.pi * t
    for color, part in zip(BLUES, (1, 0.74, 0.5, 0.26)):
        high = size * part * (1 + 0.07 * math.sin(turn * 2 + part * 5))
        for i in range(round(high)):
            up = i / high
            half = size * 0.34 * part * math.sqrt(min(1, up * 5 + 0.25)) * (1 - up) ** 0.75
            sway = math.sin(turn - up * 4) * up * up * size * 0.12
            d.line((round(x + sway - half), y - i, round(x + sway + half), y - i), fill=color + (255,))

def sparks(img, x, y, spread, height, t, count=8, seed=1):
    """Des etincelles qui montent et s'eteignent."""
    rng, d = random.Random(seed), ImageDraw.Draw(img)
    for _ in range(count):
        px, phase = x + rng.uniform(-spread, spread), rng.random()
        up = (t + phase) % 1
        color = BLUES[3 if up < 0.3 else 2 if up < 0.65 else 1]
        d.point((round(px + 2 * math.sin(up * 6 + phase * 9)), round(y - up * height)), color + (255,))

def stars(img, t, count, bottom, seed=4):
    rng, d = random.Random(seed), ImageDraw.Draw(img)
    for i in range(count):
        x, y = rng.randrange(img.width), rng.randrange(bottom)
        bright = math.sin(2 * math.pi * (t + i / count)) > -0.5
        d.point((x, y), (240, 240, 255, 255) if bright else (130, 130, 170, 255))

def sea(img, y, t, dark=(52, 34, 84), light=(255, 170, 110)):
    d, rng = ImageDraw.Draw(img), random.Random(3)
    for x in range(img.width):
        top = y + round(1.5 * math.sin(2 * math.pi * (x / 40 + t)))
        d.line((x, top, x, img.height), dark + (255,))
        d.point((x, top), light + (255,))
    for _ in range(img.width // 5):
        x, line = rng.randrange(img.width), rng.randrange(y + 5, max(img.height, y + 6))
        d.line((x + round(3 * math.sin(2 * math.pi * t + line)), line, x + 5, line), light + (255,))

def galleon(t):
    """Le bateau du capitaine, tourne vers la droite, avec une lueur a bord."""
    img = Image.new("RGBA", (124, 124))
    d = ImageDraw.Draw(img)
    mast = MAST.crop((int(t * 8) * 98 + 1, 1, int(t * 8) * 98 + 97, 145)).resize((60, 90), Image.NEAREST)
    img.alpha_composite(mast, (28, 0))
    wood, light, dark = (122, 78, 46, 255), (164, 108, 62, 255), (84, 52, 36, 255)
    hull = [(6, 76), (28, 76), (30, 88), (92, 88), (96, 82), (120, 78), (106, 110), (20, 110)]
    d.polygon(hull, wood, INK)
    for y in (94, 100, 106):
        d.line((16 + (y - 88) // 4, y, 112 - (y - 88) // 2, y), dark)
    d.line((30, 89, 92, 89), light)
    for x in range(36, 92, 14):
        d.rectangle((x, 95, x + 5, 99), INK)
    d.rectangle((10, 80, 22, 87), INK)
    d.rectangle((11, 81, 21, 86), BLUES[1 + int(t * 8) % 2] + (255,))
    return img

# --- Ce qui donne de la profondeur. ---

def pulse(t, by=1.0, turns=1):
    return by * math.sin(2 * math.pi * t * turns)

def rays(img, x, y, t, color, strength=70, count=14):
    """Des rayons qui tournent lentement."""
    light = Image.new("RGBA", img.size)
    d = ImageDraw.Draw(light)
    for k in range(count):
        a = 2 * math.pi * (k + t) / count
        ends = [(x + 500 * math.cos(b), y + 500 * math.sin(b)) for b in (a - 0.1, a + 0.1)]
        d.polygon([(x, y)] + ends, color + (strength,))
    img.alpha_composite(light)

def shine(img, x, y, radius, t, color=(110, 190, 255), strength=34):
    """Une grande lumiere, en cinq anneaux qui respirent."""
    for part in (1, 0.78, 0.58, 0.4, 0.24):
        halo = Image.new("RGBA", img.size)
        r = radius * part + pulse(t + part, 1.5)
        ImageDraw.Draw(halo).ellipse((x - r, y - r, x + r, y + r), color + (strength,))
        # Le sol l'arrete.
        put(img, halo.crop((0, 0, W, G + 2)), 0, 0)

def shadow(img, x, y, half):
    """L'ombre d'un personnage au sol."""
    dark = Image.new("RGBA", img.size)
    ImageDraw.Draw(dark).ellipse((x - half, y - 2, x + half, y + 4), (20, 14, 34, 110))
    img.alpha_composite(dark)

def soil(img, world, y=G):
    """Le sol, de plus en plus sombre vers le bas."""
    ground(img, world, y)
    for i, row in enumerate(range(y + 12, H, 6)):
        dark = Image.new("RGBA", (W, 6), (22, 14, 34, min(200, 26 * (i + 1))))
        put(img, dark, 0, row)

def leaves(img, color, light, seed=1, sides=(True, True)):
    """Des branches au premier plan, dans les coins du haut."""
    rng, d = random.Random(seed), ImageDraw.Draw(img)
    spots = []
    for side, wanted in enumerate(sides):
        for _ in range(230 if wanted else 0):
            far = rng.random() ** 1.5
            x = LEFT + 74 * far - 70 * (rng.random() < 0.45) * rng.random()
            low = TOP + 30 * (1 - far) ** 1.4 + rng.uniform(-14, 5)
            spots.append((x if side == 0 else W - x, low if rng.random() < 0.55 else rng.uniform(0, low)))
        if wanted:
            edge = lambda x: x if side == 0 else W - x
            for x in range(0, LEFT + 52, 6):
                d.rectangle(sorted((edge(x), edge(x + 6)))[:1] + [0] + sorted((edge(x), edge(x + 6)))[1:] + [TOP - 6 + round(18 * max(0, 1 - x / 100))], color)
    for x, y in spots:
        way = rng.choice((-1, 1))
        d.polygon([(x - 6 * way, y - 3), (x, y - 5), (x + 6 * way, y + 3), (x - 1 * way, y + 3)], color)
        if rng.random() < 0.35:
            d.line((x - 4 * way, y - 2, x + 3 * way, y + 1), light)

def blades(img, color, light, t, seed=2):
    """De hautes herbes au premier plan, en bas des deux cotes."""
    rng, d = random.Random(seed), ImageDraw.Draw(img)
    for _ in range(150):
        near = rng.random() ** 1.6
        x = LEFT - 50 + 105 * near
        if rng.random() < 0.5:
            x = W - x
        tall = rng.uniform(14, 44) * (1.05 - near)
        base = G + 26 + rng.uniform(0, 26)
        lean = rng.uniform(-6, 6) + pulse(t + x / 90, 1.6)
        top = (round(x + lean), round(base - tall - 8))
        d.polygon([(x - 2, H), (x + 2, H), (x + 1, base - 6), top, (x - 2, base - 6)], light if rng.random() < 0.2 else color)

def flowers(img, seed=5, count=34):
    rng, d = random.Random(seed), ImageDraw.Draw(img)
    for _ in range(count):
        x, y = rng.randrange(W), G - rng.randrange(1, 9)
        color = rng.choice(((255, 240, 150), (255, 170, 190), (255, 255, 255), (170, 150, 255)))
        d.line((x, y, x, y + 3), (60, 130, 60, 255))
        d.rectangle((x - 1, y - 2, x + 1, y - 1), color + (255,))
        d.point((x, y - 2), (255, 200, 60, 255))

def fireflies(img, t, color, count=26, seed=9, top=TOP + 10):
    rng, d = random.Random(seed), ImageDraw.Draw(img)
    for _ in range(count):
        x, y, phase = rng.randrange(W), rng.randrange(top, G + 14), rng.random()
        x, y = round(x + pulse(t + phase, 4)), round(y + pulse(t + phase * 3, 3))
        if math.sin(2 * math.pi * (t + phase)) > -0.4:
            d.point([(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)], color + (110,))
            d.point((x, y), (255, 255, 240, 255))

def shrine(img, x, zoom=1, lit=0, t=0.0):
    """L'autel, et la Flamme si `lit` : sa hauteur. Rend le haut de l'autel."""
    stone = Image.new("RGBA", (62, 32))
    altar(stone, 31, 31)
    top = G - 27 * zoom + zoom
    if lit:
        shine(img, x, top - lit * 0.45, lit * 1.9, t)
    paste(img, stone, x, G + 2, zoom)
    if lit:
        fire(img, x, top + 2, lit, t)
        sparks(img, x, top - lit * 0.4, lit * 0.5, lit * 1.5, t, 22)
    return top

def fire(img, x, y, size, t):
    """La Flamme, avec son contour."""
    part = Image.new("RGBA", (size * 2, size * 2))
    flame(part, size, size * 2 - 3, size, t)
    img_edge = part.getchannel("A").point(lambda a: 255 if a else 0)
    ink = Image.new("RGBA", part.size, (24, 40, 110, 255))
    for dx, dy in ((-1, 0), (1, 0), (0, -1), (0, 1)):
        edge = Image.new("RGBA", part.size)
        edge.paste(ink, (dx, dy), img_edge)
        put(img, edge, x - size, y - size * 2 + 2)
    put(img, part, x - size, y - size * 2 + 2)

def dusk(img, color, strength):
    return tint(img, color, strength)

def day(left=40, orb=(330, 92, 1)):
    x, y, zoom = orb
    return backdrop("sky", ["clouds", "mountains", "hills", "forest"], left, 34, ("sun", x, y, zoom))

def night(t, left=40, strength=0.42):
    img = backdrop("haunted_sky", ["mountains", "hills", "forest"], left, 34)
    img = tint(img, (20, 20, 62), strength)
    stars(img, t, 90, 120)
    return img

NAVY, BLUE_LEAF = (14, 16, 44, 255), (34, 42, 88, 255)
GREEN, GREEN_LEAF = (24, 74, 62, 255), (52, 124, 78, 255)

# --- Les scenes. t va de 0 a 1, et revient au debut sans a-coup. ---

def scene_flame(t):
    img = day(60)
    rays(img, MID, 120, t, (220, 245, 255), 46)
    soil(img, "meadow")
    flowers(img)
    shrine(img, MID, 2, 62, t)
    leaves(img, GREEN, GREEN_LEAF)
    blades(img, GREEN, GREEN_LEAF, t)
    return img

def scene_guard(t):
    img = day(10, (120, 92, 1))
    soil(img, "meadow")
    flowers(img, 7)
    shrine(img, 285, 2, 58, t)
    shadow(img, 150, G, 40)
    paste(img, hero(SIT + int(t * 2)), 158, G + 2, 3)
    leaves(img, GREEN, GREEN_LEAF, 4, (False, True))
    blades(img, GREEN, GREEN_LEAF, t, 6)
    return img

def scene_night(t):
    img = night(t, 60)
    soil(img, "meadow")
    img = tint(img, (20, 20, 62), 0.36)
    shrine(img, 190, 1, 40, t)
    shadow(img, 112, G, 30)
    paste(img, hero(SLEEP + int(t * 2)), 112, G + 1, 2)
    # Il sort de l'ombre, a pas de loup : seuls ses yeux brillent.
    x = 316 - 3 * math.sin(math.pi * t)
    shape = kuro(int(t * 8))
    dark = tint(shape, (16, 14, 46), 0.52)
    dark.putalpha(shape.getchannel("A"))
    for px in range(48):
        for py in range(48):
            r, g, b, a = shape.getpixel((px, py))
            if a and r > 180 and g < 130 and b < 130:
                dark.putpixel((px, py), (255, 70, 60, 255))
    shadow(img, x, G + 13, 56)
    paste(img, dark, x, G + 16, 3)
    leaves(img, NAVY, BLUE_LEAF, 3)
    blades(img, NAVY, BLUE_LEAF, t, 3)
    return img

def scene_theft(t):
    img = backdrop("haunted_sky", [], 0, 0, ("haunted_orb", 262, 112, 2))
    stars(img, t, 110, 130)
    for name in ("mountains", "hills"):
        put(img, load(f"background/{name}"), -30, -22)
    img = tint(img, (20, 20, 62), 0.4)
    soil(img, "meadow")
    img = tint(img, (20, 20, 62), 0.26)
    d = ImageDraw.Draw(img)
    hop = round(7 * abs(math.sin(2 * math.pi * t)))
    x, y = 206, G + 2 - hop
    # Les etincelles s'envolent derriere lui, vers tous les mondes.
    rng = random.Random(8)
    for _ in range(70):
        phase, way = rng.random(), rng.uniform(0.1, 1.25)
        go = (t + phase) % 1
        px, py = round(x - 30 + 260 * go * math.cos(way)), round(y - 56 - 190 * go * math.sin(way) + 90 * go * go)
        size = 2 if go < 0.35 else 1
        d.line((px - size, py, px + size, py), BLUES[1] + (255,))
        d.line((px, py - size, px, py + size), BLUES[1] + (255,))
        d.point((px, py), BLUES[3] + (255,))
    shadow(img, x, G, 46 - hop)
    paste(img, kuro(int(t * 16) % 8), x, y, 2)
    shine(img, x - 54, y - 46, 46, t)
    fire(img, x - 54, y - 28, 36, t)
    for k in range(9):  # l'herbe file sous lui
        line = rng.randrange(G - 60, G - 4)
        px = (rng.randrange(W) + round(t * W)) % W
        d.line((px, line, px + 22, line), (150, 160, 220, 255))
    blades(img, NAVY, BLUE_LEAF, t, 8)
    return img

def scene_vow(t):
    img = backdrop("pirate_sky", [], 0, 0, ("pirate_orb", 250, 120, 2))
    for name in ("hills", "forest"):
        part = load(f"background/{name}")
        shade = tint(part, (84, 38, 92), 0.6)
        shade.putalpha(part.getchannel("A"))
        put(img, shade, -80, -30)
    soil(img, "meadow")
    img = tint(img, (130, 56, 84), 0.2)
    shrine(img, 120, 1)
    # Un filet de fumee : la Flamme n'est plus la.
    d = ImageDraw.Draw(img)
    for k in range(5):
        go = (t + k / 5) % 1
        x, y = 120 + 5 * math.sin(go * 7 + k), 158 - 44 * go
        r = 1 + 3 * go
        d.ellipse((x - r, y - r, x + r, y + r), (226, 190, 200, round(150 * (1 - go))))
    shadow(img, 252, G, 40)
    paste(img, hero(IDLE + int(t * 4) % 4), 252, G + 2, 3)
    rng = random.Random(4)
    for _ in range(26):  # des feuilles dans le vent
        px, py = (rng.randrange(W) + round(t * W)) % W, rng.randrange(TOP, G)
        py += pulse(t + px / 100, 4)
        d.line((px, py, px + 2, py + 1), rng.choice(((255, 190, 90, 255), (226, 96, 84, 255))))
    leaves(img, (58, 22, 62, 255), (112, 46, 84, 255), 6, (True, False))
    blades(img, (58, 22, 62, 255), (112, 46, 84, 255), t, 5)
    return img

def embers(img, t, count=44):
    rng, d = random.Random(12), ImageDraw.Draw(img)
    for _ in range(count):
        x, phase = rng.randrange(W), rng.random()
        go = (t + phase) % 1
        x = round(x + 6 * math.sin(go * 6 + phase * 9))
        d.point((x, round(G - 170 * go)), (255, 226, 110, 255) if go < 0.4 else (255, 132, 48, 255))

def scene_kneel(t):
    img = backdrop("castle_sky", ["castle_far", "castle_mid", "castle_glow", "castle_near"], 0, 34)
    soil(img, "castle")
    embers(img, t)
    # A genoux : ses pattes sont repliees sous lui.
    shadow(img, 290, G, 58)
    paste(img, kuro(BOSS_FIRST["touche"]).crop((0, 0, 48, 42)), 290, G, 3)
    shadow(img, 124, G, 26)
    paste(img, hero(IDLE + int(t * 4) % 4), 124, G + 1, 2)
    d = ImageDraw.Draw(img)
    for late in (0, 0.5):  # ses larmes
        go = (t + late) % 1
        x, y = 262, 128 + 58 * go * go
        d.ellipse((x - 1, y - 2, x + 1, y + 2), BLUES[2] + (255,))
        d.point((x, y - 3), BLUES[2] + (255,))
    for x in (LEFT - 34, W - LEFT + 34):  # deux colonnes, tout pres
        d.rectangle((x - 24, 0, x + 24, H), (30, 14, 34, 255))
        d.line((x + (22 if x < MID else -22), 0, x + (22 if x < MID else -22), H), (96, 34, 46, 255), 2)
    return img

def scene_captain(t):
    """Un souvenir : les couleurs ont passe, et les bords s'effacent."""
    img = backdrop("pirate_sky", ["pirate_far", "pirate_mid"], 60, 30, ("pirate_orb", 330, 90, 1))
    soil(img, "pirate")
    shadow(img, 312, G, 44)
    paste(img, kuro(BOSS_FIRST["touche"]), 318, G + 2, 2)
    shadow(img, 176, G + 13, 56)
    paste(img, boss(CAPTAIN, int(t * 8)), 180, G + 16, 3)
    img = tint(img, (206, 160, 112), 0.34)
    shine(img, 98, 124, 50, t)
    fire(img, 98, 146, 44, t)
    sparks(img, 98, 120, 24, 60, t, 18)
    mist = Image.new("L", img.size, 0)
    bayer = ((0, 8, 2, 10), (12, 4, 14, 6), (3, 11, 1, 9), (15, 7, 13, 5))
    pixels = mist.load()
    for y in range(H):
        for x in range(W):
            far = max(abs(x - MID) / 160, (TOP + 70 - y) / 72)
            level = (far - 0.84) * 5
            if level > (bayer[y % 4][x % 4] + 0.5) / 16:
                pixels[x, y] = 255
    img.paste(Image.new("RGBA", img.size, (92, 58, 62, 255)), (0, 0), mist)
    return img

def scene_galleon(t):
    img = backdrop("pirate_sky", [], 0, 0, ("pirate_orb", 304, 138, 2))
    d = ImageDraw.Draw(img)
    rng = random.Random(6)
    for _ in range(12):  # de longs nuages
        x, y, long = rng.randrange(W), rng.randrange(20, 130), rng.randrange(30, 80)
        for i in range(3):
            d.line((x + 6 * i, y + i, x + long - 8 * i, y + i), (250, 176, 140, 255))
    for k in range(5):  # des mouettes
        x, y = 100 + 22 * k + pulse(t, 2), 84 + (k * 17) % 26
        wing = round(pulse(t + k / 5, 2, 2))
        d.line([(x - 4, y - wing), (x, y), (x + 4, y - wing)], (70, 36, 74, 255))
    bob = pulse(t, 2)
    ship = galleon(t)
    shine(img, 206, 156 + bob, 40, t)
    put(img, ship, 190, 58 + bob)
    sea(img, 164, t)
    for k in range(9):  # le reflet du soleil
        half = 34 - 3 * k + pulse(t + k / 4, 4)
        d.line((304 - half, 170 + 4 * k, 304 + half, 170 + 4 * k), (255, 196, 120, 255))
    # La plage descend dans l'eau.
    beach = Image.new("RGBA", img.size)
    for x in range(0, 208, 16):
        for row in range(4):
            put(beach, tile("island", x // 16, row, row == 0), x, G + 16 * row)
        put(beach, cap("island", x // 16), x, G - BACK)
    line = lambda x: G + max(0, x - 124) ** 1.35 * 0.32
    for x in range(208):
        top = round(line(x) + pulse(t + x / 30, 1) * (x > 124))
        if x > 124:
            beach.paste((0, 0, 0, 0), (x, 0, x + 1, min(H, top)))
            if top < H - 2:
                beach.paste((255, 236, 214, 255), (x, top, x + 1, top + 2))
    img.alpha_composite(beach)
    shadow(img, 108, G, 26)
    paste(img, hero(IDLE + int(t * 4) % 4), 108, G + 1, 2)
    for x, tall, lean in ((64, 96, 12), (30, 124, 8)):  # des palmiers
        for i in range(tall):
            px = x + lean * (i / tall) ** 2 * 2
            d.line((px - 2, G - i, px + 2, G - i), (66, 30, 56, 255) if i % 7 else (110, 52, 66, 255))
        px, py = x + lean * 2, G - tall
        for k in range(8):  # chaque palme retombe, ses feuilles pendent
            a = math.pi * k / 7 + 0.05 * pulse(t + k / 7)
            for i in range(44):
                s = i / 43
                sx = px + 46 * s * math.cos(a)
                sy = py - 30 * math.sin(a) * s + 26 * s * s
                hang = 9 * math.sin(math.pi * min(1, s + 0.12)) if i % 3 else 2
                d.line((sx, sy, sx + 2 * math.cos(a), sy + hang), (44, 24, 58, 255) if k % 2 else (66, 30, 72, 255))
                d.point((sx, sy), (126, 62, 86, 255))
    return img

def deck(img, x0, y0, x1, y1, thick=2):
    """Le pont du bateau, penche."""
    d = ImageDraw.Draw(img)
    rows = [INK] * 2 + [(186, 128, 74, 255)] * 3 + [(170, 114, 66, 255)] * 5 + [(132, 86, 50, 255)] * 12 + [(92, 58, 38, 255)] * 8 + [INK] * 2
    for i, color in enumerate(rows):
        d.line((x0, y0 + i, x1, y1 + i), color)
    for k in range(1, 12):
        x = x0 + (x1 - x0) * k // 12
        y = y0 + (y1 - y0) * k // 12
        d.line((x, y + 9, x - 3, y + 29), INK)
        d.point((x + 4, y + 13), INK)

def splashes(img, t, x, y, wide, count, seed=5):
    rng, d = random.Random(seed), ImageDraw.Draw(img)
    for _ in range(count):
        px, phase, high = x + rng.uniform(-wide, wide), rng.random(), rng.uniform(50, 130)
        go = (t + phase) % 1
        py = y - high * 4 * go * (1 - go) * 0.6
        px += (px - x) * go * 0.4
        d.rectangle((px, py, px + 1, py + 1), (226, 240, 255, 255) if go < 0.6 else (150, 170, 220, 255))

def scene_sinking(t):
    img = backdrop("pirate_sky", [], 0, 0, ("pirate_orb", 118, 104, 2))
    ship = MAST.crop((int(t * 8) * 98 + 1, 1, int(t * 8) * 98 + 97, 145))
    ship = big(ship, 2).rotate(-24, Image.NEAREST, True)
    put(img, ship, 158, -100)
    slope = lambda x: 96 + (x - 30) * 0.29
    deck(img, 30, 96, W, round(slope(W)))
    slide = 9 * math.sin(math.pi * t)
    x = 196 + slide
    y = slope(x)
    shine(img, x + 34, y - 30, 48, t)
    paste(img, hero(HURT + int(t * 8) % 2), x, y + 5, 2)
    fire(img, round(x + 34), round(y - 8), 36, t)
    d = ImageDraw.Draw(img)
    for late in (0, 0.33, 0.66):  # des planches et un tonneau glissent
        go = (t + late) % 1
        bx = 250 + 170 * go
        by = slope(bx)
        d.rectangle((bx - 7, by - 14, bx + 7, by), (150, 92, 54, 255), INK)
        for row in (-11, -4):
            d.line((bx - 6, by + row, bx + 6, by + row), (92, 84, 104, 255))
    sea(img, 182, t)
    splashes(img, t, 340, 190, 60, 90)
    return img

def scene_paw(t):
    img = backdrop("pirate_sky", [], 0, 0, ("pirate_orb", 292, 118, 2))
    sway = pulse(t, 2)
    x, y = 268 + sway, 172
    deck(img, 0, 154, 196, 154)
    shine(img, x + 36, y - 26, 44, t)
    # Une patte tendue jusqu'a Kitsu.
    d = ImageDraw.Draw(img)
    fur, light = (62, 54, 84, 255), (92, 82, 122, 255)
    points = [(142, 131), (180, 131), (212, 140), (x - 36, y - 16)]
    for wide, color in ((17, INK), (13, fur)):
        d.line(points, color, wide, "curve")
    d.line([(px, py - 4) for px, py in points[:-1]], light, 2)
    paste(img, hero(HURT), x, y, 2)
    fire(img, round(x + 36), round(y - 4), 34, t)
    # Elle le tient par la queue.
    d.ellipse((x - 46, y - 27, x - 24, y - 5), fur, INK)
    for k in range(3):
        d.line((x - 30 - 5 * k, y - 11, x - 30 - 5 * k, y - 6), (235, 230, 245, 255))
    paste(img, flip(kuro(int(t * 2) * 2, True)), 138, 157, 2)
    sea(img, 186, t)
    splashes(img, t, 330, 194, 70, 34, 7)
    return img

@cache
def globe(world):
    """Un monde dans une bulle : sa carte postale, en rond."""
    side = 26
    picture = Image.open(f"assets/previews/{world}.png").convert("RGBA")
    scale = max(side / picture.width, side / picture.height)
    picture = picture.resize((round(picture.width * scale), round(picture.height * scale)), Image.LANCZOS)
    left = (picture.width - side) // 2
    picture = picture.crop((left, 0, left + side, side))
    mask = Image.new("L", (side, side))
    ImageDraw.Draw(mask).ellipse((1, 1, side - 2, side - 2), fill=255)
    out = Image.new("RGBA", (side, side))
    out.paste(picture, (0, 0), mask)
    d = ImageDraw.Draw(out)
    d.ellipse((0, 0, side - 1, side - 1), outline=INK)
    d.ellipse((1, 1, side - 2, side - 2), outline=(255, 236, 160, 255))
    d.arc((4, 4, side - 6, side - 6), 190, 250, (255, 255, 255, 255))
    return out

def scene_home(t):
    img = day(60, (330, 40, 1))
    rays(img, MID, 128, t, (190, 235, 255), 80)
    soil(img, "meadow")
    flowers(img, 3)
    shrine(img, MID, 1, 56, t)
    # Les 15 mondes s'allument autour de la Flamme.
    for k in range(15):
        x = MID - 146 + 292 * k / 14
        y = 96 - 14 * math.sin(math.pi * k / 14) + pulse(t + k / 5, 1.5) + (13 if k % 2 else -13)
        glow(img, x, y, 17 + pulse(t + k / 15, 1.5), 60, (255, 240, 170))
        paste(img, globe(k + 1), x, y + 13)
    sparks(img, MID, 150, 150, 110, t, 60)
    shadow(img, 146, G, 26)
    paste(img, hero(WIN + int(t * 4) % 4), 146, G + 1, 2)
    shadow(img, 296, G, 40)
    paste(img, kuro(int(t * 2) * 2, True), 296, G + 2, 2)
    blades(img, GREEN, GREEN_LEAF, t, 4)
    return img

def scene_together(t):
    img = night(t, 20, 0.3)
    d = ImageDraw.Draw(img)
    go = (t * 1.6) % 1.6  # une etoile filante
    if go < 1:
        x, y = 90 + 120 * go, 68 + 30 * go
        for k in range(12):
            d.point((round(x - 2 * k), round(y - k * 0.5)), (240, 240, 255, 255 - 20 * k))
    soil(img, "meadow")
    img = tint(img, (20, 20, 62), 0.24)
    shrine(img, 196, 1, 52, t)
    shadow(img, 118, G + 13, 40)
    paste(img, hero(SIT + int(t * 2)), 116, G + 16, 3)
    shadow(img, 304, G + 13, 58)
    paste(img, kuro(int(t * 2) * 2, True), 306, G + 16, 3)
    fireflies(img, t, (150, 230, 255))
    leaves(img, NAVY, BLUE_LEAF, 9)
    blades(img, NAVY, BLUE_LEAF, t, 9)
    return img

def scene_king(t):
    img = backdrop("space_sky", ["space_far"], 40, 20)
    img = tint(img, (92, 58, 18), 0.34)
    rays(img, 268, 122, t, (255, 214, 110), 44, 16)
    soil(img, "meadow")
    img = tint(img, (70, 44, 18), 0.2)
    shine(img, 268, 118, 104, t, (255, 214, 110), 30)
    # Les pieces tournent autour de lui : celles de derriere d'abord.
    size = MEDAL.width // 8
    coins = []
    for k in range(15):
        a = 2 * math.pi * (k + t) / 15
        coins.append((math.sin(a), 268 + 90 * math.cos(a), 128 + 30 * math.sin(a), (k + int(t * 8)) % 8))
    def draw(front):
        for depth, x, y, i in sorted(coins):
            if (depth > 0) == front:
                paste(img, MEDAL.crop((i * size, 0, (i + 1) * size, MEDAL.height)), x, y + 12)
    draw(False)
    lift = round(pulse(t, 2.5))
    paste(img, king(int(t * 2)), 268, 178 + lift, 2)
    crown = Image.new("RGBA", (26, 16))
    d = ImageDraw.Draw(crown)
    d.polygon([(0, 15), (0, 3), (6, 9), (12, 0), (13, 0), (19, 9), (25, 3), (25, 15)], (255, 206, 60, 255), (140, 84, 20, 255))
    d.line((2, 12, 23, 12), (255, 244, 170, 255))
    for x, color in ((6, (240, 90, 90, 255)), (12, (90, 180, 255, 255)), (18, (240, 90, 90, 255))):
        d.rectangle((x, 9, x + 1, 11), color)
    paste(img, crown, 254, 112 + lift)
    draw(True)
    shadow(img, 108, G, 26)
    paste(img, hero(WIN + int(t * 4) % 4), 108, G + 1, 2)
    fireflies(img, t, (255, 214, 110), 34)
    return img

def temple(img, x, y, t):
    """La porte du sanctuaire de Kuro, et ses deux flammes violettes."""
    d = ImageDraw.Draw(img)
    red, light, dark = (196, 62, 96, 255), (240, 120, 134, 255), (120, 34, 74, 255)
    for dx in (-46, 46):
        d.rectangle((x + dx - 5, y - 98, x + dx + 5, y), red, INK)
        d.line((x + dx - 3, y - 96, x + dx - 3, y - 2), light)
        d.line((x + dx + 3, y - 96, x + dx + 3, y - 2), dark)
        d.rectangle((x + dx - 8, y - 9, x + dx + 8, y), (56, 40, 74, 255), INK)
    d.rectangle((x - 58, y - 88, x + 58, y - 80), red, INK)
    d.line((x - 56, y - 86, x + 56, y - 86), light)
    for px in range(-74, 75):
        lift = round(9 * (abs(px) / 74) ** 3)
        d.line((x + px, y - 114 - lift, x + px, y - 100 - lift // 2), INK)
        d.line((x + px, y - 113 - lift, x + px, y - 108 - lift), (74, 54, 104, 255))
        d.line((x + px, y - 107 - lift, x + px, y - 101 - lift // 2), red)
    d.rectangle((x - 8, y - 100, x + 8, y - 80), (255, 205, 40, 255), INK)
    d.rectangle((x - 5, y - 97, x + 5, y - 83), (56, 40, 74, 255))
    d.polygon([(x, y - 96), (x + 3, y - 89), (x, y - 85), (x - 3, y - 89)], (190, 110, 255, 255))
    for dx in (-76, 76):
        d.rectangle((x + dx - 2, y - 32, x + dx + 2, y), (70, 58, 102, 255), INK)
        d.rectangle((x + dx - 7, y - 36, x + dx + 7, y - 31), (96, 82, 134, 255), INK)
        glow(img, x + dx, y - 46, 20 + pulse(t, 1.5), 45, (170, 90, 255))
        for color, size in (((130, 60, 220), 22), ((186, 110, 255), 15), ((244, 220, 255), 8)):
            high = size * (1 + 0.12 * math.sin(2 * math.pi * (t * 2 + dx)))
            d.polygon([(x + dx - size * 0.32, y - 38), (x + dx + pulse(t, 2), y - 37 - high),
                       (x + dx + size * 0.32, y - 38)], color + (255,))

def temple_night(t):
    img = backdrop("space_sky", ["space_far"], 40, 30)
    img = tint(img, (40, 26, 96), 0.36)
    stars(img, t, 170, G - 30)
    return img

GUARDIAN = 41  # sa ligne dans outfits.png

def guardian(i):
    """Kitsu dans l'armure d'or : 48x36, les pieds en bas."""
    img = Image.new("RGBA", (48, 36))
    img.alpha_composite(hero(i), ((48 - WIDTH) // 2, 12))
    img.alpha_composite(load("outfits").crop((i * 50 + 1, GUARDIAN * 38 + 1, i * 50 + 49, GUARDIAN * 38 + 37)))
    return img

def scene_trial(t):
    img = temple_night(t)
    temple(img, 156, G, t)
    soil(img, "castle")
    shadow(img, 156, G, 26)
    paste(img, hero(IDLE + int(t * 4) % 4), 156, G + 1, 2)
    shadow(img, 316, G, 50)
    # Il s'incline : la tete plus basse, a chaque souffle.
    paste(img, kuro(int(t * 2) * 2, True), 312, G + 2 + round(1 + pulse(t)), 2)
    fireflies(img, t, (190, 120, 255), 24)
    return img

def scene_armor(t):
    img = temple_night(t)
    rays(img, 200, 116, t, (255, 220, 120), 34)
    soil(img, "castle")
    # Les etoiles descendent du ciel et tournent autour de l'armure.
    shine(img, 200, 114, 78 + pulse(t, 2), t, (255, 214, 110), 32)
    d = ImageDraw.Draw(img)
    for k in range(22):
        a = 2 * math.pi * (k / 22 + t / 11)
        x, y = 200 + (68 + 14 * (k % 2)) * math.cos(a), 116 + (36 + 9 * (k % 2)) * math.sin(a)
        size = 3 if (k + int(t * 8)) % 4 == 0 else 2
        d.line((x - size, y, x + size, y), (255, 226, 110, 255))
        d.line((x, y - size, x, y + size), (255, 226, 110, 255))
        d.point((x, y), (255, 255, 255, 255))
    icon = Image.open("assets/outfit_icons.png").convert("RGBA").crop((GUARDIAN * 26 + 1, 1, GUARDIAN * 26 + 25, 25))
    paste(img, icon, 200, 152 + round(pulse(t, 3)), 3)
    shadow(img, 318, G, 44)
    paste(img, kuro(int(t * 2) * 2, True), 322, G + 2, 2)
    shadow(img, 100, G, 26)
    paste(img, hero(IDLE + int(t * 4) % 4), 100, G + 1, 2)
    return img

def scene_guardian(t):
    img = temple_night(t)
    rays(img, 158, 130, t, (255, 220, 120), 48, 16)
    shine(img, 158, 134, 84, t, (255, 214, 110), 30)
    soil(img, "meadow")
    sparks(img, 158, 150, 80, 100, t, 40)
    shadow(img, 306, G, 44)
    paste(img, kuro(int(t * 2) * 2, True), 310, G + 2, 2)
    shadow(img, 158, G, 42)
    paste(img, guardian(WIN + int(t * 4) % 4), 158, G + 2, 3)
    fireflies(img, t, (255, 214, 110), 26)
    blades(img, NAVY, BLUE_LEAF, t, 2)
    return img

def bubble():
    """Une bulle de papier : le jeu l'etire par le milieu."""
    img = Image.new("RGBA", (24, 24))
    d = ImageDraw.Draw(img)
    d.rounded_rectangle((0, 0, 23, 23), 7, INK)
    d.rounded_rectangle((2, 2, 21, 21), 5, (226, 204, 176, 255))
    d.rounded_rectangle((2, 2, 21, 19), 5, (255, 248, 228, 255))
    return img

def tail():
    """Sa pointe, vers le bas a gauche. Son haut recouvre le bord de la bulle."""
    img = Image.new("RGBA", (16, 16))
    d = ImageDraw.Draw(img)
    d.polygon([(2, 0), (15, 0), (0, 15)], INK)
    d.polygon([(4, 0), (12, 0), (3, 10)], (226, 204, 176, 255))
    return img

SCENES = {name[6:]: draw for name, draw in list(globals().items()) if name.startswith("scene_")}

def grounds():
    """Une ligne par monde : prairie, grotte, puis l'ordre de WORLDS."""
    high = BACK + 32
    img = Image.new("RGBA", (448, high * len(ROWS)))
    for line, world in enumerate(ROWS):
        for column in range(28):
            img.paste(cap(world, column), (column * 16, high * line))
            for row in range(2):
                img.paste(tile(world, column, row, row == 0), (column * 16, high * line + BACK + 16 * row))
    return img

def draw_sheet(name):
    sheet = Image.new("RGB", (W, H * FRAMES))
    for i in range(FRAMES):
        sheet.paste(SCENES[name](i / FRAMES).convert("RGB"), (0, i * H))
    sheet.save(f"{OUT}/{name}.png", optimize=True)

if __name__ == "__main__":
    os.makedirs(OUT, exist_ok=True)
    with Pool(4) as pool:
        pool.map(draw_sheet, SCENES)
    for part, name in ((bubble(), "bubble"), (tail(), "tail")):
        part.resize((part.width * 4, part.height * 4), Image.NEAREST).save(f"{OUT}/{name}.png")
    walk = Image.new("RGBA", (4 * 48, 48))
    for i in range(4):
        walk.paste(flip(kuro(i * 2, True)), (i * 48, 0))
    walk.save(f"{OUT}/kuro.png", optimize=True)
    grounds().save(f"{OUT}/grounds.png", optimize=True)
    print(f"{len(SCENES)} scenes dessinees dans {OUT}/")
