"""Salit Kitsu, son compagnon et les ennemis (pip install pillow) :
assets/dirt.png, wolf_dirt.png, pets_dirt.png, foes_dirt.png, night_dirt.png,
golem_dirt.png, turtle_dirt.png et bosses_dirt.png, ce qui se pose sur eux dans chaque image de
hero.png, wolf.png, pets.png... Des
bandes l'une sous l'autre : la poussiere, de plus en plus, puis la neige. C'est
blanc et gris : le jeu lui donne la couleur du sol. Voir src/dirt.rs. A relancer
apres generate_hero.py, generate_wolf.py, generate_pets.py,
generate_foes.py, generate_night.py, generate_golem.py ou generate_bosses.py."""
import math
from PIL import Image
import generate_hero as fox
import generate_wolf as wolf

DEGREES = 3
WHITE, SHADE = (255, 255, 255, 235), (214, 214, 226, 225)
# Les lettres qui se salissent : ni les yeux, ni la truffe, ni l'echarpe.
FOX_FEET, FOX_LOW, FOX_REST = "DLh", "BTW", "obavwd"
WOLF_FEET, WOLF_LOW, WOLF_REST = "Dl", "BTWb", "owaAvd"

def noise(x, y, size, seed):
    """Des taches rondes, de 0 a 1, toujours les memes."""
    def corner(i, j):
        n = math.sin(i * 127.1 + j * 311.7 + seed * 74.7) * 43758.5453
        return n - math.floor(n)
    i, j = math.floor(x / size), math.floor(y / size)
    u, v = x / size - i, y / size - j
    u, v = u * u * (3 - 2 * u), v * v * (3 - 2 * v)
    return ((corner(i, j) * (1 - u) + corner(i + 1, j) * u) * (1 - v) + (corner(i, j + 1) * (1 - u) + corner(i + 1, j + 1) * u) * v)

def dust(letters, center, floor, tall, kinds, size, degree):
    """Du sable colle aux pattes, puis au ventre et a la queue, puis partout."""
    feet, low, rest = kinds
    img = {}
    for (x, y), letter in letters.items():
        height = (floor - y) / tall
        part = 0.42 if letter in feet else 0.08 if letter in low else 0.0 if letter in rest else None
        if part is None:
            continue
        much = part + (0.34, 0.5, 0.64)[degree] - 0.62 * height
        # Les taches suivent le corps, pour ne pas grouiller quand il bouge.
        spot = noise(x - center[0], y - center[1], size, 3)
        if spot < much:
            img[x, y] = SHADE if spot > much - 0.09 else WHITE
    return img

def snow(letters, center, floor, tall, kinds, size, degree):
    """De la neige sur tout ce qui est tourne vers le ciel, et aux pattes."""
    feet, low, rest = kinds
    img = {}
    soft = feet + low + rest
    solid = lambda x, y: letters.get((x, y), "k") != "k"
    for (x, y), letter in letters.items():
        if letter not in soft:
            continue
        # A quelle profondeur sous le ciel ?
        deep = next((k for k in range(1, 5) if not solid(x, y - k)), 9)
        open_ = all((x, y - deep - k) not in letters or letters[x, y - deep - k] == "k" for k in range(3))
        spot = noise(x - center[0], 0, size * 1.1, 8)
        thick = ((0.9, 1.7, 2.6)[degree] * (size / 2.6) ** 0.7) * (0.35 + 1.1 * spot)
        if open_ and deep <= round(thick) and letter not in feet:
            img[x, y] = SHADE if deep == round(thick) and deep > 1 else WHITE
        elif letter in feet and noise(x - center[0], y, size, 5) < (0.25, 0.42, 0.6)[degree]:
            img[x, y] = SHADE if y >= floor - 1 else WHITE
    return img

# Une case de pets.png, et ce qui n'est pas du pelage : le contour, le collier,
# les bulles et les flammes (voir generate_pets.py).
PET = 16
NOT_FUR = {fox.INK[:3]} | {tuple(bytes.fromhex(color)) for color in ("e63c46", "b4283c", "e6f5ff", "a0d2f5", "ffe15a", "ff8232", "c8c8d7")}

def small_dirt(img, style, degree, climb=(1.4, 2.4, 3.5), tall=11, most=1):
    """Ils sont tout petits : quelques pixels suffisent. `climb` : jusqu'ou monte
    la poussiere sur une bete haute de `tall`, et `most` fois plus au maximum."""
    out = Image.new("RGBA", img.size)
    solid = {(x, y) for x in range(img.width) for y in range(img.height) if img.getpixel((x, y))[3]}
    fur = {place for place in solid if img.getpixel(place)[:3] not in NOT_FUR}
    if not fur:
        return out
    floor = max(y for _, y in fur)
    # Couche, il est moins haut : il en montre moins.
    size = min(most, (floor - min(y for _, y in fur) + 1) / tall)
    for x, y in fur:
        if style is dust:
            much = climb[degree] * size * (0.5 + 0.9 * noise(x, y, 2.2, 4)) - (floor - y)
            dirty = much > 0
        else:
            # Juste sous le contour, vers le ciel.
            sky = all((x, y - k) not in fur for k in range(1, 5))
            dirty = sky and noise(x, 0, 1.7, 6) < (0.45, 0.7, 1.1)[degree]
            under = (x, y - 1) in fur and all((x, y - k) not in fur for k in range(2, 6))
            dirty = dirty or degree == 2 and under and noise(x, 3, 2.0, 9) < 0.55
            much = 1 if sky else 0
        if dirty:
            out.putpixel((x, y), SHADE if much < 0.7 else WHITE)
    return out

def dirty_sheet(source, cell, rows):
    """La planche `source`, une bande par (premiere ligne, style, degre), chaque
    case avec sa marge."""
    w, h = cell[0] + 2, cell[1] + 2
    sheet = Image.new("RGBA", (source.width, h * len(rows)))
    for row, (line, style, degree) in enumerate(rows):
        for x in range(0, source.width, w):
            box = x + 1, line * h + 1, x + 1 + cell[0], line * h + 1 + cell[1]
            sheet.paste(small_dirt(source.crop(box), style, degree, (1.7, 3.0, 4.4), 14, 2.4), (x + 1, row * h + 1))
    return sheet

# Les lignes de foes.png des mondes qui salissent, dans l'ordre de src/dirt.rs :
# grotte, desert, neige, usine, ile, puis le pingouin qui glisse.
FOES = [(1, dust), (2, dust), (3, snow), (6, dust), (12, dust), (14, snow)]

def fox_pose(index):
    pixels, skull, _ = fox.layout(index)
    return {place: part for place, (part, _) in pixels.items()}, skull[:2]

def wolf_pose(pose):
    picture, marks = wolf.build(pose)
    letters = {(x + wolf.LEFT, y + wolf.TOP): c for (x, y), c in picture.letters.items()}
    return letters, (marks["head"][0] + wolf.LEFT, marks["head"][1] + wolf.TOP)

def paint(size, pixels):
    img = Image.new("RGBA", size)
    for (x, y), color in pixels.items():
        if 0 <= x < size[0] and 0 <= y < size[1]:
            img.putpixel((x, y), color)
    return img

if __name__ == "__main__":
    kinds = [(style, degree) for style in (dust, snow) for degree in range(DEGREES)]
    foxes = [fox_pose(i) for i in range(len(fox.POSES))]
    size = fox.WIDTH, fox.HEIGHT
    sheet = Image.new("RGBA", (size[0] * len(foxes), size[1] * len(kinds)))
    for row, (style, degree) in enumerate(kinds):
        for i, (letters, center) in enumerate(foxes):
            sheet.paste(paint(size, style(letters, center, 22, 22, (FOX_FEET, FOX_LOW, FOX_REST), 2.6, degree)), (size[0] * i, size[1] * row))
    sheet.save("assets/dirt.png", optimize=True)
    wolves = [wolf_pose(p) for p in wolf.POSES]
    floor = wolf.GROUND + wolf.TOP
    bands = [wolf.sheet([paint((wolf.W, wolf.H), style(letters, center, floor, 42, (WOLF_FEET, WOLF_LOW, WOLF_REST), 3.6, degree))
                         for letters, center in wolves]) for style, degree in kinds]
    sheet = Image.new("RGBA", (bands[0].width, bands[0].height * len(bands)))
    for row, band in enumerate(bands):
        sheet.paste(band, (0, band.height * row))
    sheet.save("assets/wolf_dirt.png", optimize=True)
    pets = Image.open("assets/pets.png").convert("RGBA")
    sheet = Image.new("RGBA", (pets.width, pets.height * len(kinds)))
    for row, (style, degree) in enumerate(kinds):
        for y in range(1, pets.height, PET + 2):
            for x in range(1, pets.width, PET + 2):
                spots = small_dirt(pets.crop((x, y, x + PET, y + PET)), style, degree)
                sheet.paste(spots, (x, y + pets.height * row))
    sheet.save("assets/pets_dirt.png", optimize=True)
    load = lambda name: Image.open(f"assets/{name}.png").convert("RGBA")
    rows = [(line, style, degree) for line, style in FOES for degree in range(DEGREES)]
    dirty_sheet(load("foes"), (24, 24), rows).save("assets/foes_dirt.png", optimize=True)
    for name, cell, lines in (("night", (32, 32), 3), ("golem", (40, 48), 1), ("turtle", (24, 20), 1)):
        rows = [(line, style, degree) for style, degree in kinds for line in range(lines)]
        dirty_sheet(load(name), cell, rows).save(f"assets/{name}_dirt.png", optimize=True)
    # Un boss par ligne, trois degres chacun ; sa matiere est dans src/boss.rs.
    rows = [(line, dust, degree) for line in range(5) for degree in range(DEGREES)]
    dirty_sheet(load("bosses"), (48, 48), rows).save("assets/bosses_dirt.png", optimize=True)
    print("Le pelage sali dans assets/")
