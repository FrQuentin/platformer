"""Dessine les images des succes (pip install pillow) : assets/ui/achievements.png,
une case de 48x48 par succes, avec les images du jeu. A lancer apres les autres."""
import colorsys
from PIL import Image, ImageDraw
from generate_hero import FIRST, WIDTH
from generate_wardrobe import icon

def load(name):
    return Image.open(f"assets/{name}.png").convert("RGBA")

def cell(name, x, size=16, y=0):
    """Une case de 16 pixels, agrandie trois fois."""
    return load(name).crop((x, y, x + size, y + size)).resize((size * 3, size * 3), Image.NEAREST)

def big(name, x, y):
    """Une case de 24 pixels, agrandie deux fois."""
    return load(name).crop((x, y, x + 24, y + 24)).resize((48, 48), Image.NEAREST)

def boss(kind):
    # Une ligne de poses de 48x48 par boss, avec une marge d'un pixel.
    return load("bosses").crop((1, kind * 50 + 1, 49, kind * 50 + 49))

def bonus(row):
    """La premiere image d'un bonus, agrandie deux fois."""
    return load("bonus").crop((1, 26 * row + 1, 25, 26 * row + 25)).resize((48, 48), Image.NEAREST)

def flag():
    """Le drapeau, avec un mat blanc."""
    img = Image.new("RGBA", (48, 48))
    img.paste((255, 255, 255, 255), (6, 3, 10, 48))
    img.alpha_composite(cell("flag", 0), (10, 0))
    return img

def geyser():
    """Le sommet du jet, et un bout de sa colonne."""
    img = Image.new("RGBA", (48, 48))
    for x, y in ((1, 32), (4 * 26 + 1, 0)):
        img.alpha_composite(load("geyser").crop((x, 1, x + 24, 17)).resize((48, 32), Image.NEAREST).crop((0, 0, 48, 48 - y)), (0, y))
    return img

def mine():
    """Une mine allumee, agrandie deux fois."""
    return load("mine").crop((25, 1, 47, 23)).resize((44, 44), Image.NEAREST)

def rover():
    """Le rover sans sa bulle, agrandi deux fois. Pour tenir dans la case, il
    perd sa roue du milieu et un bout de son mat."""
    look = load("rover").crop((1, 1, 29, 41))
    look.paste((0, 0, 0, 0), (11, 34, 18, 40))
    columns = [x for x in range(28) if not 12 <= x <= 17]
    rows = [y for y in range(14, 40) if y not in (17, 21)]
    img = Image.new("RGBA", (len(columns), len(rows)))
    for y, row in enumerate(rows):
        for x, column in enumerate(columns):
            img.putpixel((x, y), look.getpixel((column, row)))
    return img.resize((img.width * 2, img.height * 2), Image.NEAREST)

def slide():
    """Kitsu assis dans une pente d'herbe."""
    img = Image.new("RGBA", (48, 48))
    hill = load("grounds").crop((18 * 72 + 1, 1, 18 * 72 + 17, 17))
    img.alpha_composite(hill.resize((48, 48), Image.NEAREST))
    x = FIRST["assis"] * WIDTH + 3
    fox = load("hero").crop((x, 0, x + 26, 24)).resize((39, 36), Image.LANCZOS)
    fox = fox.rotate(-45, Image.NEAREST, expand=True)
    img.alpha_composite(fox.crop(fox.getbbox()), (12, 0))
    return img

def stag():
    """La tete du cerf dans le noir, agrandie deux fois."""
    img = Image.new("RGBA", (24, 24), (6, 4, 14, 255))
    img.alpha_composite(load("night").crop((1, 69, 25, 93)))
    return img.resize((48, 48), Image.NEAREST)

def lantern():
    """La lanterne de la cale, devant des planches sombres."""
    img = Image.new("RGBA", (24, 24), (44, 26, 22, 255))
    for y in (5, 11, 17, 23):
        img.paste((28, 16, 16, 255), (0, y, 24, y + 1))
    look = load("night_lights")
    size = look.width // 5
    left = 4 * size + (size - 32) // 2
    img.alpha_composite(look.crop((left + 4, look.height - 25, left + 28, look.height - 1)))
    return img.resize((48, 48), Image.NEAREST)

def face(difficulty):
    """Le visage d'une difficulte, agrandi quatre fois."""
    # FACES dans src/difficulty.rs : 63 ; des cases de 12 pixels, avec une marge.
    x = (63 + difficulty) * 14 + 1
    return load("ui/editor_icons").crop((x, 1, x + 12, 13)).resize((48, 48), Image.NEAREST)

def small(name):
    img = load(name)
    return img.resize((48, 48), Image.NEAREST) if img.width > 48 else img

def pipe():
    """Kitsu sort d'un tuyau secret."""
    img = Image.new("RGBA", (48, 48))
    x = FIRST["assis"] * WIDTH + 3
    fox = load("hero").crop((x, 0, x + 26, 24))
    fox = fox.crop(fox.getbbox())
    fox = fox.resize((fox.width * 2, fox.height * 2), Image.NEAREST)
    img.alpha_composite(fox.crop((0, 0, fox.width, min(fox.height, 32))), (24 - fox.width // 2, 0))
    for part in (0, 1):  # le haut du tuyau
        look = load("pipes").crop((18 * part + 1, 1, 18 * part + 17, 17))
        img.alpha_composite(look.resize((24, 24), Image.NEAREST), (24 * part, 24))
    return img

# Le monde secret : ses images sont violettes.
def violet(image):
    """La meme image, du rouge ou du jaune au violet."""
    out = image.copy()
    for y in range(out.height):
        for x in range(out.width):
            r, g, b, a = out.getpixel((x, y))
            hue, light, full = colorsys.rgb_to_hls(r / 255, g / 255, b / 255)
            if a and full > 0.25:
                r, g, b = (round(255 * c) for c in colorsys.hls_to_rgb(0.76, light, full))
                out.putpixel((x, y), (r, g, b, a))
    return out

def swing():
    """Kitsu pendu a sa corde, devant la lune."""
    img = Image.new("RGBA", (48, 48))
    draw = ImageDraw.Draw(img)
    draw.ellipse((3, 3, 44, 44), (30, 24, 66, 255))
    draw.ellipse((5, 5, 42, 42), (232, 226, 196, 255))
    for x, y, r in ((14, 14, 4), (33, 12, 3), (12, 31, 3), (35, 33, 4)):
        draw.ellipse((x - r, y - r, x + r, y + r), (204, 194, 164, 255))
    for y in range(0, 20, 2):  # la corde
        draw.rectangle((25, y, 30, y + 1), (30, 21, 38, 255))
        draw.rectangle((26, y, 29, y + 1), (214, 160, 84, 255) if y % 4 else (170, 112, 56, 255))
    x = FIRST["mur"] * WIDTH + 6
    fox = load("hero").crop((x, 0, x + 24, 24))
    fox = fox.crop(fox.getbbox())
    fox = fox.resize((fox.width * 2, fox.height * 2), Image.NEAREST)
    img.alpha_composite(fox, (max(0, 24 - fox.width // 2), 48 - fox.height))
    return img

def shell():
    """La carapace, agrandie deux fois."""
    x = 4 * 26
    return load("turtle").crop((x + 1, 1, x + 25, 21)).resize((48, 40), Image.NEAREST)

def fading():
    """Un nuage qui s'efface, sous une paire d'ailes."""
    cloud = load("cloud").crop((1, 1, 71, 25))
    cloud.alpha_composite(load("cloud").crop((73, 1, 97, 25)), (12, 0))
    cloud = cloud.crop(cloud.getbbox()).crop((0, 0, 48, 24))
    for y in range(cloud.height):
        for x in range(cloud.width):
            if x // 2 * 2 > 18 + 28 * ((x // 2 * 5 + y // 2 * 3) % 8) / 8:
                cloud.putpixel((x, y), (0, 0, 0, 0))
    img = Image.new("RGBA", (48, 48))
    img.alpha_composite(cloud, (0, 48 - cloud.height))
    wings = load("bonus").crop((1, 26 * 2 + 1, 25, 26 * 2 + 25))
    img.alpha_composite(wings, (12, 0))
    return img

def tanuki():
    """Kitsu sur le dos du tanuki, qui plane."""
    img = Image.new("RGBA", (48, 48))
    img.alpha_composite(load("tanuki").crop((50 * 13 + 1, 1, 50 * 13 + 49, 47)), (0, 2))
    x = FIRST["assis"] * WIDTH
    img.alpha_composite(load("hero").crop((x, 0, x + WIDTH, 24)), (1, 0))
    return img.crop(img.getbbox())

def family():
    """Les oeufs des 6 couleurs de tanuki."""
    img = Image.new("RGBA", (48, 48))
    for row in range(6):
        look = load("tanuki").crop((50 * 19 + 1, 48 * row + 1, 50 * 19 + 49, 48 * row + 47))
        look = look.crop(look.getbbox())
        img.alpha_composite(look, (16 * (row % 3) + (16 - look.width) // 2 + 1 - row % 3, 24 * (row // 3) + (24 - look.height) // 2))
    return img

def gate():
    """Le portique de Kuro, sur la carte du monde secret."""
    return load("map/secret").crop((836, 112, 932, 208)).resize((48, 48), Image.NEAREST)

def portal():
    look = load("portal").crop((62, 0, 124, 74)).resize((42, 50), Image.NEAREST)
    return look.crop((0, 1, 42, 49))

def den():
    """La pierre de Kuro, avec sa patte, dans sa taniere."""
    img = Image.new("RGBA", (24, 24))
    wall = load("den/back").crop((0, 0, 24, 24))
    img.alpha_composite(wall)
    stone = load("den/tablet")
    img.alpha_composite(stone.crop(stone.getbbox()).resize((16, 18), Image.NEAREST), (4, 6))
    paw = load("den/paw")
    img.paste((84, 74, 114, 255), (7, 10, 17, 21))
    img.alpha_composite(paw.crop(paw.getbbox()), (7, 10))
    return img.resize((48, 48), Image.NEAREST)

def mystery():
    """Un point d'interrogation, tant que le succes secret n'est pas trouve."""
    img = Image.new("RGBA", (12, 12))
    draw = ImageDraw.Draw(img)
    for box in ((3, 1, 8, 2), (2, 2, 3, 4), (8, 2, 9, 5), (6, 5, 8, 6), (5, 6, 6, 8), (5, 10, 6, 11)):
        draw.rectangle(box, (255, 255, 255, 255))
    return img.resize((48, 48), Image.NEAREST)

# Meme ordre que ACHIEVEMENTS dans src/achievements.rs.
ICONS = [
    flag(), boss(0), boss(1), boss(2), boss(3), boss(4),
    load("kraken").crop((1, 1, 97, 97)).resize((48, 48), Image.LANCZOS),
    small("background/space_orb"),
    face(2),                             # difficile
    small("ui/heart_full"),
    bonus(4),                            # gemme
    small("ui/clock"),
    big("slime", 1, 1),
    cell("blocks", 1, y=4 * 18 + 1),      # brique
    big("hero", FIRST["mur"] * WIDTH + 6, 0),               # contre un mur
    cell("springs", 1, y=17),
    cell("blocks", 1, y=1),               # bloc "?"
    cell("fireball", 0),
    cell("coin", 0),
    icon("crown").resize((48, 48), Image.NEAREST),
    cell("pets", 6 * 18 + 1, y=1),                # chien
    cell("pets", 6 * 18 + 1, y=7 * 18 + 1),       # dragon
    geyser(),
    mine(),
    bonus(6),                            # feu de renard
    rover(),
    load("icicle").crop((1, 79, 17, 103)).resize((32, 48), Image.NEAREST),
    slide(),
    stag(),
    lantern(),
    load("medal").crop((1, 1, 25, 25)).resize((48, 48), Image.NEAREST),
    pipe(),
    tanuki(),
    family(),
    swing(),
    shell(),
    fading(),
    gate(),
    portal(),
    violet(load("medal").crop((1, 1, 25, 25))).resize((48, 48), Image.NEAREST),
    violet(small("ui/heart_full")),
    violet(face(2)),
    den(),
    small("ui/trophy"),
    mystery(),  # a la place de den()
]
sheet = Image.new("RGBA", (48 * len(ICONS), 48))
for i, icon in enumerate(ICONS):
    sheet.alpha_composite(icon, (48 * i + (48 - icon.width) // 2, (48 - icon.height) // 2))
sheet.save("assets/ui/achievements.png")
print(f"{len(ICONS)} images dans assets/ui/achievements.png")
