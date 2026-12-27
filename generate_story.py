"""Dessine les images de l'histoire (pip install pillow), avec les personnages
et les decors du jeu : a relancer s'ils changent.
- assets/story/NOM.png : une scene, ses 8 images l'une sous l'autre. Toutes ont
  la forme 2:1 ; plus elles sont petites, plus on est pres ;
- assets/story/grounds.png : le sol de chaque monde, pour le generique ;
- assets/story/kuro.png : Kuro apaise qui marche, pour le generique."""
import math, os, random
from PIL import Image, ImageDraw
from generate_bosses import FIRST as BOSS_FIRST
from generate_hero import FIRST, HEIGHT, WIDTH

OUT = "assets/story"
FRAMES = 8
INK = (35, 25, 40, 255)
IDLE, LOOK, RUN, FALL, HURT, WIN, SIT, SLEEP = (
    FIRST[name] for name in ("repos", "regard", "course", "chute", "touche", "victoire", "assis", "sieste"))
SCARAB, QUEEN, JELLY, KURO, CAPTAIN = range(5)
WORLDS = ["desert", "ice", "haunted", "clouds", "factory", "space", "candy", "ocean", "neon", "castle", "island", "pirate"]
ROWS = ["meadow", "cave"] + WORLDS

def load(name):
    return Image.open(f"assets/{name}.png").convert("RGBA")

HERO, OUTFITS, BOSSES = load("hero"), load("outfits"), load("bosses")
GROUNDS = load("grounds")
MAST, MEDAL = load("mast"), load("medal")

def tile(world, column, row, top):
    """Une case de grounds.png : voir generate_grounds.py."""
    x, y = 4 * top + column % 4, 4 * ROWS.index(world) + row % 4
    return GROUNDS.crop((x * 18 + 1, y * 18 + 1, x * 18 + 17, y * 18 + 17))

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

def paste(img, sprite, x, y):
    """x : le milieu, y : les pieds."""
    img.alpha_composite(sprite, (max(0, round(x - sprite.width / 2)), max(0, round(y - sprite.height))))

def tint(img, color, strength):
    return Image.blend(img, Image.new("RGBA", img.size, color + (255,)), strength)

def layers(sky, names, w, h, left, top, orb=None):
    """Le decor d'un monde, coupe a la bonne taille."""
    img = load(f"background/{sky}").resize((512, 240))
    if orb:
        name, x, y = orb
        disc = load(f"background/{name}")
        img.alpha_composite(disc, (left + x - disc.width // 2, top + y - disc.height // 2))
    for name in names:
        img.alpha_composite(load(f"background/{name}"))
    return img.crop((left, top, left + w, top + h))

def ground(img, world, y):
    for column in range(-(-img.width // 16)):
        for row, below in enumerate(range(y, img.height, 16)):
            img.alpha_composite(tile(world, column, row, row == 0), (column * 16, below))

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

def pedestal(img, x, y):
    """L'autel de la Flamme. y : le sol. Rend la hauteur de son plateau."""
    d = ImageDraw.Draw(img)
    stone, light, dark = (150, 146, 172, 255), (196, 194, 212, 255), (108, 102, 132, 255)
    for x0, top, half, tall in ((x, y - 4, 13, 4), (x, y - 13, 7, 9), (x, y - 17, 12, 4)):
        d.rectangle((x0 - half - 1, top - 1, x0 + half + 1, top + tall), INK)
        d.rectangle((x0 - half, top, x0 + half, top + tall - 1), stone)
        d.line((x0 - half, top, x0 + half, top), light)
        d.line((x0 + half, top + 1, x0 + half, top + tall - 1), dark)
    d.rectangle((x - 1, y - 11, x + 1, y - 6), BLUES[1] + (255,))
    return y - 18

def meadow(w, h, left, top, night=0.0):
    names = ["clouds", "mountains", "hills", "forest"]
    if not night:
        return layers("sky", names, w, h, left, top, ("sun", round(w * 0.82), round(h * 0.2)))
    img = layers("haunted_sky", names[1:], w, h, left, top)
    return tint(img, (24, 22, 58), night)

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

# --- Les scenes. t va de 0 a 1, et revient au debut sans a-coup. ---

def scene_flame(t):
    img = meadow(160, 80, 40, 132)
    ground(img, "meadow", 68)
    top = pedestal(img, 80, 68)
    glow(img, 80, top - 12, 32 + 2 * math.sin(2 * math.pi * t), 55)
    flame(img, 80, top, 28, t)
    sparks(img, 80, top - 14, 16, 34, t, 14)
    return img

def scene_guard(t):
    img = meadow(120, 60, 200, 152)
    ground(img, "meadow", 50)
    top = pedestal(img, 76, 50)
    glow(img, 76, top - 8, 22 + math.sin(2 * math.pi * t), 55)
    flame(img, 76, top, 20, t)
    sparks(img, 76, top - 8, 10, 22, t, 8)
    paste(img, hero(SIT + int(t * 2)), 44, 50)
    return img

def scene_night(t):
    img = meadow(160, 80, 40, 132, 0.45)
    stars(img, t, 26, 34)
    ground(img, "meadow", 68)
    img = tint(img, (24, 22, 58), 0.45)
    top = pedestal(img, 62, 68)
    glow(img, 62, top - 10, 26 + math.sin(2 * math.pi * t), 45)
    flame(img, 62, top, 22, t)
    paste(img, hero(SLEEP + int(t * 2)), 28, 68)
    # Il avance a pas de loup, a moitie dans le noir.
    paste(img, kuro(int(t * 8)), 124 - 3 * math.sin(math.pi * t), 69)
    return img

def scene_theft(t):
    img = layers("haunted_sky", ["mountains", "hills"], 240, 120, 100, 78, ("haunted_orb", 204, 34))
    img = tint(img, (24, 22, 58), 0.4)
    stars(img, t, 40, 50)
    ground(img, "meadow", 100)
    img = tint(img, (24, 22, 58), 0.3)
    d = ImageDraw.Draw(img)
    hop = round(4 * abs(math.sin(2 * math.pi * t)))
    x, y = 84, 101 - hop
    # Les etincelles s'envolent derriere lui, vers tous les mondes.
    rng = random.Random(8)
    for _ in range(34):
        phase, way = rng.random(), rng.uniform(0.25, 1.15)
        go = (t + phase) % 1
        px, py = x - 20 + 175 * go * math.cos(way), y - 24 - 130 * go * math.sin(way) + 60 * go * go
        color = BLUES[3 if go < 0.4 else 2 if go < 0.8 else 1] + (255,)
        d.point((round(px), round(py)), color)
        if go < 0.6:
            d.point([(round(px) + 1, round(py)), (round(px), round(py) + 1), (round(px) - 1, round(py)), (round(px), round(py) - 1)], BLUES[1] + (255,))
            d.point((round(px), round(py)), BLUES[3] + (255,))
    paste(img, kuro(int(t * 16) % 8), x, y)
    glow(img, x - 26, y - 22, 17, 60)
    flame(img, x - 26, y - 15, 17, t)
    return img

def scene_vow(t):
    img = layers("pirate_sky", [], 120, 60, 0, 150, ("pirate_orb", 92, 22))
    for name in ("hills", "forest"):
        part = load(f"background/{name}").crop((330, 146, 450, 206))
        shade = tint(part, (70, 40, 90), 0.45)
        shade.putalpha(part.getchannel("A"))
        img.alpha_composite(shade)
    ground(img, "meadow", 50)
    img = tint(img, (120, 60, 80), 0.18)
    pedestal(img, 30, 50)
    ImageDraw.Draw(img).line((26, 31, 34, 31), (60, 50, 70, 255))
    paste(img, hero(IDLE + int(t * 4) % 4), 66, 50)
    return img

def castle(w, h, left, top):
    return layers("castle_sky", ["castle_far", "castle_mid", "castle_glow", "castle_near"], w, h, left, top)

def scene_kneel(t):
    img = castle(160, 80, 0, 120)
    ground(img, "castle", 68)
    d = ImageDraw.Draw(img)
    # A genoux : ses pattes sont repliees sous lui.
    paste(img, kuro(BOSS_FIRST["touche"]).crop((0, 0, 48, 42)), 104, 68)
    paste(img, hero(IDLE + int(t * 4) % 4), 48, 68)
    # Une larme.
    drop = (t * 2) % 1
    d.line((94, 52 + drop * 14, 94, 53 + drop * 14), BLUES[2] + (255,))
    return img

def scene_captain(t):
    """Un souvenir : les couleurs ont passe."""
    img = layers("pirate_sky", ["pirate_far"], 160, 80, 60, 118)
    ground(img, "pirate", 68)
    paste(img, kuro(BOSS_FIRST["touche"]), 128, 69)
    paste(img, boss(CAPTAIN, int(t * 8)), 66, 69)
    img = tint(img, (206, 164, 120), 0.32)
    glow(img, 34, 42, 18 + math.sin(2 * math.pi * t), 60)
    flame(img, 34, 53, 20, t)
    sparks(img, 34, 40, 10, 24, t, 8)
    return img

def scene_galleon(t):
    img = layers("pirate_sky", [], 240, 120, 0, 100, ("pirate_orb", 196, 58))
    ship = galleon(t)
    bob = round(1.5 * math.sin(2 * math.pi * t))
    glow(img, 80, 82 + bob, 26, 50)
    img.alpha_composite(ship, (64, 1 + bob if bob > 0 else 0), (0, 0 if bob > 0 else -bob))
    sea(img, 92, t)
    for x in range(0, 48, 16):
        img.alpha_composite(tile("island", x // 16, 0, True), (x, 100))
        img.alpha_composite(tile("island", x // 16, 1, False), (x, 116), (0, 0, 16, 4))
    paste(img, hero(LOOK), 26, 100)
    return img

def deck(img, x0, y0, x1, y1):
    """Le pont du bateau, penche."""
    d = ImageDraw.Draw(img)
    for i, color in enumerate([INK] + [(170, 114, 66, 255)] * 2 + [(132, 86, 50, 255)] * 6 + [(92, 58, 38, 255)] * 4 + [INK]):
        d.line((x0, y0 + i, x1, y1 + i), color)
    for k in range(1, 9):
        x = x0 + (x1 - x0) * k // 9
        y = y0 + (y1 - y0) * k // 9
        d.line((x, y + 3, x - 2, y + 12), INK)

def scene_sinking(t):
    img = layers("pirate_sky", [], 160, 80, 0, 130, ("pirate_orb", 24, 18))
    ship = MAST.crop((int(t * 8) * 98 + 1, 1, int(t * 8) * 98 + 97, 145)).rotate(-24, Image.NEAREST, True)
    img.alpha_composite(ship, (52, 0), (0, 62))
    deck(img, 10, 26, 156, 72)
    slide = 5 * math.sin(math.pi * t)
    x = 82 + slide
    y = 26 + (x - 10) * 46 / 146
    glow(img, x + 13, y - 14, 14, 60)
    paste(img, hero(HURT + int(t * 8) % 2), x, y + 2)
    flame(img, round(x + 13), round(y - 6), 15, t)
    sea(img, 66, t)
    # Le bateau prend l'eau.
    rng, d = random.Random(5), ImageDraw.Draw(img)
    for _ in range(18):
        px, phase = 118 + rng.uniform(-16, 34), rng.random()
        go = (t + phase) % 1
        d.point((round(px), round(68 - 40 * go * (1 - go) - 4)), (220, 235, 255, 255))
    return img

def scene_paw(t):
    img = layers("pirate_sky", [], 120, 60, 0, 140, ("pirate_orb", 98, 16))
    sway = round(1.2 * math.sin(2 * math.pi * t))
    x, y = 72 + sway, 52
    glow(img, x + 12, y - 8, 13, 60)
    paste(img, hero(HURT), x, y)
    flame(img, x + 12, y - 2, 14, t)
    deck(img, 0, 36, 58, 36)
    # Une patte tendue jusqu'a Kitsu.
    d = ImageDraw.Draw(img)
    for width, color in ((7, INK), (5, (62, 54, 84, 255))):
        d.line((40, 30, 54, 34, x - 6, y - 7), color, width, "curve")
    d.ellipse((x - 9, y - 11, x - 2, y - 4), (62, 54, 84, 255), INK)
    paste(img, flip(kuro(int(t * 2) * 2, True)), 34, 37)
    sea(img, 56, t)
    return img

def scene_home(t):
    img = meadow(240, 120, 60, 100)
    d = ImageDraw.Draw(img)
    # Des rayons bleus balaient le ciel.
    rays = Image.new("RGBA", img.size)
    rd = ImageDraw.Draw(rays)
    for k in range(12):
        a = 2 * math.pi * (k + t) / 12
        points = [(120 + 300 * math.cos(b), 62 + 300 * math.sin(b)) for b in (a - 0.12, a + 0.12)]
        rd.polygon([(120, 62)] + points, (190, 235, 255, 90))
    img.alpha_composite(rays)
    ground(img, "meadow", 104)
    top = pedestal(img, 120, 104)
    glow(img, 120, top - 16, 46 + 3 * math.sin(2 * math.pi * t), 60)
    flame(img, 120, top, 40, t)
    sparks(img, 120, top - 10, 90, 80, t, 40)
    paste(img, hero(WIN + int(t * 4) % 4), 82, 104)
    paste(img, kuro(int(t * 2) * 2, True), 166, 105)
    return img

def scene_together(t):
    img = meadow(120, 60, 200, 152, 0.4)
    stars(img, t, 26, 28)
    ground(img, "meadow", 50)
    img = tint(img, (24, 22, 58), 0.3)
    top = pedestal(img, 56, 50)
    glow(img, 56, top - 8, 25 + math.sin(2 * math.pi * t), 55)
    flame(img, 56, top, 22, t)
    sparks(img, 56, top - 8, 12, 24, t, 9)
    paste(img, hero(SIT + int(t * 2)), 28, 50)
    paste(img, kuro(int(t * 2) * 2, True), 92, 51)
    return img

def scene_king(t):
    img = layers("space_sky", ["space_far"], 160, 80, 60, 60)
    img = tint(img, (90, 60, 20), 0.25)
    ground(img, "meadow", 68)
    img = tint(img, (60, 40, 20), 0.15)
    glow(img, 102, 38, 44 + 2 * math.sin(2 * math.pi * t), 40, (255, 214, 110))
    # Les pieces tournent autour de lui : celles de derriere d'abord.
    coins = []
    for k in range(10):
        a = 2 * math.pi * (k + t) / 10
        coins.append((math.sin(a), 102 + 48 * math.cos(a), 34 + 13 * math.sin(a), (k + int(t * 8)) % 8))
    def draw(front):
        for depth, x, y, i in sorted(coins):
            if (depth > 0) == front:
                size = MEDAL.width // 8
                coin = MEDAL.crop((i * size, 0, (i + 1) * size, MEDAL.height))
                paste(img, coin.resize((round(size * 0.5), MEDAL.height // 2), Image.NEAREST), x, y + 6)
    draw(False)
    lift = round(1.5 * math.sin(2 * math.pi * t))
    paste(img, king(int(t * 2)), 102, 62 + lift)
    crown = Image.new("RGBA", (13, 8))
    d = ImageDraw.Draw(crown)
    d.polygon([(0, 7), (0, 1), (3, 4), (6, 0), (9, 4), (12, 1), (12, 7)], (255, 206, 60, 255), (140, 84, 20, 255))
    d.point((6, 5), (90, 180, 255, 255))
    paste(img, crown, 95, 29 + lift)
    draw(True)
    paste(img, hero(WIN + int(t * 4) % 4), 30, 68)
    return img

def temple(img, x, y, t):
    """La porte du sanctuaire de Kuro, et ses deux flammes violettes."""
    d = ImageDraw.Draw(img)
    for dx in (-24, 24):
        d.rectangle((x + dx - 2, y - 46, x + dx + 2, y), (176, 58, 92, 255), INK)
    d.rectangle((x - 34, y - 53, x + 34, y - 48), (216, 80, 110, 255), INK)
    d.rectangle((x - 28, y - 41, x + 28, y - 38), (176, 58, 92, 255), INK)
    for dx in (-42, 42):
        d.rectangle((x + dx - 1, y - 14, x + dx + 1, y), (70, 58, 102, 255), INK)
        for color, size in (((160, 76, 240), 11), ((240, 208, 255), 5)):
            high = size * (1 + 0.15 * math.sin(2 * math.pi * (t * 2 + dx)))
            d.polygon([(x + dx - size * 0.35, y - 15), (x + dx + math.sin(2 * math.pi * t), y - 15 - high),
                       (x + dx + size * 0.35, y - 15)], color + (255,))

def night_hill(t, w=160, h=80, floor=68):
    img = tint(layers("space_sky", [], w, h, 60, 60), (40, 26, 90), 0.35)
    stars(img, t, 60, floor - 10)
    return img

GUARDIAN = 41  # sa ligne dans outfits.png

def guardian(i):
    """Kitsu dans l'armure d'or : 48x36, les pieds en bas."""
    img = Image.new("RGBA", (48, 36))
    img.alpha_composite(hero(i), ((48 - WIDTH) // 2, 12))
    img.alpha_composite(load("outfits").crop((i * 50 + 1, GUARDIAN * 38 + 1, i * 50 + 49, GUARDIAN * 38 + 37)))
    return img

def scene_trial(t):
    img = night_hill(t)
    temple(img, 66, 68, t)
    ground(img, "castle", 68)
    paste(img, kuro(int(t * 2) * 2, True), 130, 69)
    paste(img, hero(IDLE + int(t * 4) % 4), 66, 68)
    return img

def scene_armor(t):
    img = night_hill(t)
    ground(img, "castle", 68)
    d = ImageDraw.Draw(img)
    # Les etoiles descendent du ciel et tournent autour de l'armure.
    glow(img, 80, 34, 30 + 2 * math.sin(2 * math.pi * t), 45, (255, 214, 110))
    for k in range(14):
        a = 2 * math.pi * (k / 14 + t / 7)
        x, y = 80 + (30 + 8 * (k % 2)) * math.cos(a), 34 + (15 + 4 * (k % 2)) * math.sin(a)
        bright = (k + int(t * 8)) % 3
        d.line((x - 1, y, x + 1, y), (255, 236, 130, 255))
        d.line((x, y - 1, x, y + 1), (255, 236, 130, 255))
        d.point((x, y), (255, 255, 255, 255) if bright else (255, 206, 60, 255))
    icon = Image.open("assets/outfit_icons.png").convert("RGBA").crop((GUARDIAN * 26 + 1, 1, GUARDIAN * 26 + 25, 25))
    helmet = icon.resize((48, 48), Image.NEAREST)
    lift = round(2 * math.sin(2 * math.pi * t))
    paste(img, helmet, 82, 58 + lift)
    paste(img, kuro(int(t * 2) * 2, True), 134, 69)
    paste(img, hero(IDLE + int(t * 4) % 4), 26, 68)
    return img

def scene_guardian(t):
    img = night_hill(t, 120, 60, 50)
    glow(img, 40, 36, 22 + math.sin(2 * math.pi * t), 45, (255, 214, 110))
    ground(img, "meadow", 50)
    sparks(img, 40, 40, 26, 30, t, 10)
    paste(img, guardian(WIN + int(t * 4) % 4), 40, 50)
    paste(img, kuro(int(t * 2) * 2, True), 88, 51)
    return img

SCENES = {name[6:]: draw for name, draw in list(globals().items()) if name.startswith("scene_")}

def grounds():
    """Une ligne par monde : prairie, grotte, puis l'ordre de WORLDS."""
    img = Image.new("RGBA", (448, 32 * len(ROWS)))
    for line, world in enumerate(ROWS):
        for column in range(28):
            for row in range(2):
                img.paste(tile(world, column, row, row == 0), (column * 16, 32 * line + 16 * row))
    return img

if __name__ == "__main__":
    os.makedirs(OUT, exist_ok=True)
    for name, draw in SCENES.items():
        images = [draw(i / FRAMES) for i in range(FRAMES)]
        w, h = images[0].size
        assert w == 2 * h, name
        sheet = Image.new("RGB", (w, h * FRAMES))
        for i, image in enumerate(images):
            sheet.paste(image.convert("RGB"), (0, i * h))
        sheet.save(f"{OUT}/{name}.png", optimize=True)
    walk = Image.new("RGBA", (4 * 48, 48))
    for i in range(4):
        walk.paste(flip(kuro(i * 2, True)), (i * 48, 0))
    walk.save(f"{OUT}/kuro.png", optimize=True)
    grounds().save(f"{OUT}/grounds.png", optimize=True)
    print(f"{len(SCENES)} scenes dessinees dans {OUT}/")
