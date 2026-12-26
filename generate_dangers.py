"""Dessine la lave, la mer et les piques (pip install pillow) :
- assets/liquids.png : la lave, la mer de l'ile, celle des pirates : une grande
  texture de 4 x 4 cases qui se raccorde, et sa surface ; puis la lueur posee
  sur la lave. Une ligne par case, en huit images ;
- assets/spikes.png : les piques de chaque monde, au sol puis au plafond, en
  deux variantes et huit images ;
- assets/cactus.png : le grand cactus du desert ;
- assets/fireball.png : la boule de feu.
Voir `liquid` et `spike` dans src/art.rs. A lancer avant generate_worlds.py (le
feu follet), generate_previews.py et generate_achievements.py."""
import math
from PIL import Image, ImageDraw

WORLDS = ["meadow", "cave", "desert", "ice", "haunted", "clouds", "factory", "space", "candy", "ocean", "neon", "castle",
          "island", "pirate"]
N, SIDE, FRAMES = 16, 64, 8
TAU = 2 * math.pi

def rgb(text, alpha=255):
    return tuple(int(text[i:i + 2], 16) for i in (0, 2, 4)) + (alpha,)

def mix(a, b, t):
    return tuple(round(a[i] + (b[i] - a[i]) * t) for i in range(3)) + (a[3],)

INK, WHITE, CLEAR = rgb("231928"), (255, 255, 255, 255), (0, 0, 0, 0)

# --------------------------------------------------------------- Les liquides
def swirl(x, y, i, seed):
    """Un champ de vagues entre -1 et 1. Il se raccorde tous les 64 pixels, et
    toutes les huit images."""
    t = TAU * i / FRAMES
    u, v = TAU * x / SIDE, TAU * y / SIDE
    u += 0.22 * math.sin(2 * v + t + seed) + 0.10 * math.sin(3 * v - t)
    v += 0.22 * math.sin(2 * u - t + 2 * seed) + 0.10 * math.cos(3 * u + t)
    return (math.sin(2 * u + 3 * v + seed) + math.sin(3 * u - 2 * v + 1.7 * seed) + math.sin(u + 4 * v + 0.6)) / 3

def crest(x, i, height):
    """La hauteur de la vague : elle avance de 32 pixels par boucle."""
    t = TAU * i / FRAMES
    return height * math.sin(TAU * x / 32 - t) + 0.45 * height * math.sin(TAU * x / 64 + t + 1)

LAVA = [rgb(c) for c in ("a82420", "cf3a1e", "ee5c1e", "f98328", "ffb63c")]

def lava(x, y, i):
    """Des plaques sombres qui derivent entre des veines brulantes."""
    v = swirl(x, y, i, 1.3)
    vein = abs(swirl(x + 21, y + 9, i, 4.1))
    if vein < 0.035 and v > -0.25:
        return LAVA[4]
    if vein < 0.09:
        return LAVA[3]
    return LAVA[0] if v < -0.42 else LAVA[1] if v < -0.08 else LAVA[2]

BUBBLES = ((22, 0, 3), (51, 4, 2))  # place, premiere image, rayon

def lava_top(x, y, i):
    top = 3.5 + crest(x, i, 0.9)
    for place, first, size in BUBBLES:  # une bulle gonfle, puis eclate
        age = (i - first) % FRAMES
        far = math.hypot(x + 0.5 - place, y - top + age * 0.35)
        if age < 5:
            r = size * (age + 1) / 5
            if far <= r:
                return LAVA[4] if far > r - 1 else rgb("fff3b0") if x < place and y < top - r / 3 else LAVA[3]
        elif age < 7 and y < top and abs(far - size - age + 4) < 0.6 and (x + y) % 2:
            return LAVA[4]
    depth = y - math.floor(top)
    if depth < 0:
        return CLEAR
    if depth == 0:
        return rgb("fff3b0")
    if depth == 1:
        return rgb("ffd24a")
    if depth == 2 or depth == 3 and (x + i) % 2:
        return LAVA[4] if depth == 2 else LAVA[3]
    return lava(x, y, i) if depth > 4 else mix(lava(x, y, i), LAVA[3], 0.5)

# Fond, ombre, reflet, filet de lumiere, ecume.
SEAS = {
    "island": ("27a2c4", "1f8fb6", "55c8dc", "a4ecec", "ffffff"),
    "pirate": ("35589c", "2c4888", "5a7cc0", "e8a08c", "ffe6d0"),
}

def sea(x, y, i, colors):
    """De grandes taches d'ombre, et des rides de lumiere couchees."""
    base, dark, light, shine, _ = (rgb(c, 212) for c in colors)
    field = lambda x, y: math.sin(TAU * (2 * y + 3 * math.sin(TAU * x / SIDE + 1)) / SIDE * 2
                                  + 1.1 * math.sin(TAU * 2 * x / SIDE + TAU * i / FRAMES))
    ripple = field(x, y) > 0.55 >= field(x, y - 1)
    if ripple and math.sin(TAU * (3 * x + 17 * (y // 8)) / SIDE - TAU * i / FRAMES) > 0.35:
        return light
    return dark if swirl(x + 30, y + 13, i, 5.0) < -0.34 else base

def sea_top(x, y, i, colors):
    base, dark, light, shine, _ = (rgb(c, 225) for c in colors)
    foam = rgb(colors[4])
    wave = crest(x, i, 1.3)
    depth = y - math.floor(4 + wave)
    if depth < 0:
        return CLEAR
    if depth == 0:
        return foam
    if depth == 1:  # l'ecume s'epaissit sur les cretes
        return foam if wave < -0.7 else shine
    if depth == 2:
        return shine if wave < -1.1 else light
    if depth in (5, 8) and (x + 4 * i + depth * 11) % 32 < 14 - depth:  # des reflets
        return shine if depth == 5 else light
    return light if depth == 3 and x % 2 else sea(x, y, i, colors)

def glow(x, y, i):
    """La chaleur au-dessus de la lave : basse, et a peine visible en haut."""
    band = (y - 5 + round(0.8 * math.sin(TAU * i / FRAMES))) // 2
    return rgb("ff8a30", max(0, min(5, band)) * 9)

def cells(paint):
    """La surface, puis les 4 x 4 cases de l'interieur."""
    top, inside = paint
    rows = [[picture(lambda x, y, i=i, c=c: top(16 * c + x, y, i)) for i in range(FRAMES)] for c in range(4)]
    for r in range(4):
        rows += [[picture(lambda x, y, i=i, c=c, r=r: inside(16 * c + x, 16 * r + y, i)) for i in range(FRAMES)]
                 for c in range(4)]
    return rows

def picture(paint, w=N, h=N):
    img = Image.new("RGBA", (w, h))
    img.putdata([paint(x, y) for y in range(h) for x in range(w)])
    return img

# ----------------------------------------------------------------- Les piques
# Par monde : clair, moyen, sombre, pointe, socle, et la forme.
SPIKES = {
    "meadow": ("f4f7ff", "b4bdd4", "717a98", "ffffff", "8a5a38", "metal"),
    "cave": ("d6cce8", "9486b4", "5e5080", "f4ecff", "5e5080", "roche"),
    "desert": ("ffe6ac", "d8a45c", "9a6636", "fff6d8", "b07a40", "roche"),
    "ice": ("f4fdff", "86ccf4", "3f80c4", "ffffff", "5aa0d8", "cristal"),
    "haunted": ("c88ae8", "7c4aa4", "482868", "f0d0ff", "5a7848", "ronce"),
    "clouds": ("fff0a8", "f0b838", "a86c1c", "ffffff", "a48fe0", "metal"),
    "factory": ("e4eaf6", "98a2b8", "566078", "ff6040", "e0aa30", "danger"),
    "space": ("d0ffec", "48c8a0", "1c7870", "f4fff8", "666a82", "cristal"),
    "candy": ("ffffff", "f04870", "a82850", "ffffff", "ff9cc0", "sucre"),
    "ocean": ("f0a0d0", "983c88", "541c5c", "ffe4f4", "7a3070", "ronce"),
    "neon": ("ffd0ec", "ff3c98", "981c68", "ffffff", "38d8e8", "cristal"),
    "castle": ("c4b8c4", "7c6c7c", "443844", "f04848", "3c2c34", "metal"),
    "island": ("f0e8a0", "b8b050", "707028", "fff8d8", "8a5a38", "bambou"),
    "pirate": ("fff2cc", "c4ccd8", "68748c", "ffffff", "d8a038", "metal"),
}
# Centre, hauteur, inclinaison : deux variantes, pour ne pas repeter une case.
TEETH = [((3.5, 13, 0), (11.5, 11, 0.5)), ((3.5, 11, -0.4), (11.5, 13, 0.2))]

def tooth(shape, center, tall, lean, number):
    """Les pixels d'une pique : leur place en travers, et leur hauteur."""
    pixels = {}
    for y in range(N - tall, N):
        up = (N - 1 - y) / (tall - 1)  # 0 au sol, 1 a la pointe
        middle = center + lean * 3 * up
        if shape == "ronce":
            middle += 1.3 * math.sin(up * 4 + number * 2) - 0.6
        half = {"roche": 3 * (1 - up) ** 0.75, "cristal": 2.6 if up < 0.45 else 4.7 * (1 - up),
                "bambou": 2.1 if up < 0.6 else 5.2 * (1 - up)}.get(shape, 2.9 * (1 - up)) + 0.5
        for x in range(N):
            if abs(x - middle) <= half:
                pixels[(x, y)] = ((x - middle) / half, up)
    return pixels

def spikes(world, ceiling, variant, i):
    if world == "desert" and not ceiling:
        return small_cactus(variant, i)
    light, middle, dark, tip, base, shape = SPIKES[world]
    light, middle, dark, tip, base = map(rgb, (light, middle, dark, tip, base))
    img = Image.new("RGBA", (N, N))
    shine = (i - 4 * variant) % FRAMES  # le reflet monte le long d'une pique
    teeth = [tooth(shape, *place, number) for number, place in enumerate(TEETH[variant])]
    for pixels in teeth:  # le contour, autour
        for x, y in pixels:
            for place in ((x - 1, y), (x + 1, y), (x, y - 1)):
                if 0 <= place[0] < N and place not in pixels:
                    img.putpixel(place, INK)
    for number, pixels in enumerate(teeth):
        for (x, y), (side, up) in pixels.items():
            if up > 0.8:
                color = tip
            elif shape == "sucre":
                color = (WHITE if side < 0.4 else rgb("e8c4d4")) if (y + x) % 6 < 3 else middle if side < 0.4 else dark
            elif shape == "bambou" and y % 5 == 1 or shape == "roche" and (3 * x + 5 * y) % 17 == 0:
                color = dark
            else:
                color = light if side < -0.3 else middle if side < 0.42 else dark
            if ceiling and up <= 0.8:  # la lumiere vient d'en haut
                color = mix(color, INK, 0.1 + 0.15 * up)
            if number == variant and shine < 5 and side < 0.4 and abs(up * 5 - shine - 0.3) < 0.55:
                color = WHITE
            img.putpixel((x, y), color)
    # Le socle.
    for x in range(N):
        if shape == "roche" or shape == "cristal" and world != "neon":
            tall = 2 + [1, 0, 0, 1, 1, 0, 1, 0][x % 8]
        else:
            tall = 3
        for k in range(tall):
            color = mix(base, WHITE, 0.35) if k == tall - 1 else base if k else mix(base, INK, 0.4)
            if shape == "danger" and (x + k) % 6 < 3:
                color = rgb("30343e")
            if world == "neon" and k == 1:
                color = mix(base, WHITE, 0.25 + 0.25 * math.sin(TAU * i / FRAMES))
            img.putpixel((x, N - 1 - k), color)
        if tall < N and img.getpixel((x, N - 1 - tall))[3]:
            img.putpixel((x, N - 1 - tall), INK)
    if shape in ("metal", "danger"):
        for x in (4, 11):  # des rivets
            img.putpixel((x, N - 2), mix(base, INK, 0.6))
    return img.transpose(Image.FLIP_TOP_BOTTOM) if ceiling else img

# ----------------------------------------------------------------- Les cactus
GREENS = [rgb(c) for c in ("a4e07c", "56b05c", "35804c")]

def cactus(size, trunk, arms, thorns, flower):
    """Des troncs arrondis : le contour, puis le volume, puis les epines."""
    img = Image.new("RGBA", size)
    d = ImageDraw.Draw(img)
    for x0, y0, x1, y1 in [trunk] + arms:
        d.rounded_rectangle([x0, y0, x1, y1], 2, fill=INK)
    for x0, y0, x1, y1 in arms + [trunk]:
        d.rounded_rectangle([x0 + 1, y0 + 1, x1 - 1, y1 - 1], 1, fill=GREENS[1])
        if y1 - y0 > x1 - x0:
            d.line([x0 + 1, y0 + 2, x0 + 1, y1 - 1], fill=GREENS[0])
            d.line([x1 - 1, y0 + 2, x1 - 1, y1 - 1], fill=GREENS[2])
        else:
            d.line([x0 + 1, y1 - 1, x1 - 1, y1 - 1], fill=GREENS[2])
    x0, y0, x1, y1 = trunk
    for y in range(y0 + 3, y1, 2):  # une cote
        img.putpixel(((x0 + x1) // 2, y), GREENS[2])
    for x, y in thorns:
        img.putpixel((x, y), WHITE)
    x, y = flower
    for i, j, c in ((-2, 0, "f0609c"), (-1, 0, "ff9cc4"), (0, 0, "ffd84c"), (1, 0, "ff9cc4"), (2, 0, "f0609c"),
                    (-1, -1, "f0609c"), (0, -1, "ff9cc4"), (1, -1, "f0609c"), (-1, 1, "f0609c"), (1, 1, "f0609c")):
        if 0 <= y + j:
            img.putpixel((x + i, y + j), rgb(c))
    return img

def bend(img, i, force):
    """Le vent pousse surtout le haut."""
    out = Image.new("RGBA", img.size)
    for y in range(img.height):
        shift = round(force * (1 - y / img.height) ** 1.5 * math.sin(TAU * i / FRAMES))
        out.paste(img.crop((0, y, img.width, y + 1)), (shift, y))
    return out

def small_cactus(variant, i):
    if variant:  # une boule
        img = cactus((N, N), (3, 6, 12, 16), [], [(5, 9), (10, 10), (7, 12), (4, 13), (11, 14)], (7, 5))
    else:
        img = cactus((N, N), (5, 3, 10, 16), [(1, 7, 4, 12), (1, 9, 6, 12), (11, 5, 14, 11), (9, 8, 14, 11)],
                     [(6, 7), (9, 9), (6, 12), (2, 8), (13, 7)], (7, 2))
    return bend(img, i, 1)

def tall_cactus(i):
    img = cactus((24, 32), (8, 3, 15, 32), [(2, 10, 6, 19), (2, 16, 9, 20), (17, 7, 21, 16), (14, 13, 21, 17)],
                 [(10, 7), (13, 10), (10, 14), (13, 19), (10, 23), (13, 27), (4, 13), (20, 10)], (11, 2))
    return bend(img, i, 1.4)

# ------------------------------------------------------------ La boule de feu
def fireball(i):
    t = TAU * i / FRAMES
    def paint(x, y):
        dx, dy = x - 7.5, y - 6.5
        ball = math.hypot(dx, dy)
        # Trois langues de feu, vers le bas.
        tail = 0
        for k, (place, long) in enumerate(((-3, 6), (0, 9), (3, 6.5))):
            reach = long + 1.3 * math.sin(t + 2.1 * k)
            bend = place * 0.8 + 0.9 * math.sin(t + dy * 0.6 + k)
            if 0 <= dy < reach and abs(dx - bend) < 2.4 * (1 - dy / reach):
                tail = max(tail, 1 - dy / reach)
        if ball > 5.6 and not tail:
            return CLEAR
        if ball > 4.6:
            return rgb("8c1c20") if ball <= 5.6 and not tail else rgb("ff9a30") if tail > 0.45 else rgb("d83c20")
        spot = math.hypot(dx + 1.2 + 0.5 * math.sin(t), dy + 1.2 + 0.5 * math.cos(t))
        return rgb("fffbe0") if spot < 1.5 else rgb("ffe060") if spot < 2.8 else rgb("ffa232") if spot < 4.4 else rgb("ee5c1e")
    return picture(paint)

def sheet(name, rows, bleed=False, margin=1):
    """`bleed` : une copie du bord autour de chaque case, contre les raccords."""
    w, h = rows[0][0].size
    img = Image.new("RGBA", ((w + 2 * margin) * len(rows[0]), (h + 2 * margin) * len(rows)))
    for r, row in enumerate(rows):
        for c, frame in enumerate(row):
            x, y = c * (w + 2 * margin) + margin, r * (h + 2 * margin) + margin
            if bleed:
                for box, place in (((0, 0, w, 1), (0, -1)), ((0, h - 1, w, h), (0, h)),
                                   ((0, 0, 1, h), (-1, 0)), ((w - 1, 0, w, h), (w, 0))):
                    img.paste(frame.crop(box), (x + place[0], y + place[1]))
            img.paste(frame, (x, y))
    img.save(f"assets/{name}.png", optimize=True)

if __name__ == "__main__":
    liquids = cells((lava_top, lava))
    for colors in SEAS.values():
        liquids += cells((lambda x, y, i, c=colors: sea_top(x, y, i, c), lambda x, y, i, c=colors: sea(x, y, i, c)))
    liquids.append([picture(lambda x, y, i=i: glow(x, y, i)) for i in range(FRAMES)])
    sheet("liquids", liquids, bleed=True)
    sheet("spikes", [[spikes(world, ceiling, variant, i) for i in range(FRAMES)]
                     for world in WORLDS for ceiling in (False, True) for variant in (0, 1)])
    sheet("cactus", [[tall_cactus(i) for i in range(FRAMES)]])
    sheet("fireball", [[fireball(i) for i in range(FRAMES)]], margin=0)
    print("Lave, mer et piques generees dans assets/")
