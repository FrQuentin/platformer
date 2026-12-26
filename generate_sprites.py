"""Genere les spritesheets du jeu dans assets/ (pip install pillow)."""
import math
import os
from PIL import Image, ImageDraw

os.makedirs("assets", exist_ok=True)

PAL = {
    ".": (0, 0, 0, 0), "k": (35, 25, 40, 255), "o": (235, 125, 35, 255),
    "d": (180, 80, 30, 255), "w": (255, 248, 232, 255), "t": (30, 165, 170, 255),
    "g": (95, 200, 80, 255), "G": (45, 135, 60, 255), "l": (185, 240, 140, 255),
    "y": (255, 205, 40, 255), "Y": (200, 140, 20, 255), "h": (255, 245, 170, 255),
    "r": (220, 50, 60, 255),
}

def art(rows):
    """Image 16x16 ; les lignes manquantes sont ajoutees en haut."""
    rows = ["." * 16] * (16 - len(rows)) + rows
    assert all(len(r) == 16 for r in rows), [r for r in rows if len(r) != 16]
    img = Image.new("RGBA", (16, 16))
    for y, row in enumerate(rows):
        for x, c in enumerate(row):
            img.putpixel((x, y), PAL[c])
    return img

def sheet(name, frames):
    img = Image.new("RGBA", (16 * len(frames), 16))
    for i, frame in enumerate(frames):
        img.paste(frame, (16 * i, 0))
    img.save(f"assets/{name}.png")

def padded_sheet(name, frames):
    """Chaque case est entouree d'une copie de son bord (1 pixel), pour que
    la couleur de la case voisine ne deborde pas a l'affichage."""
    img = Image.new("RGBA", (18 * len(frames), 18))
    for i, frame in enumerate(frames):
        for y in range(18):
            for x in range(18):
                source = (min(max(x - 1, 0), 15), min(max(y - 1, 0), 15))
                img.putpixel((18 * i + x, y), frame.getpixel(source))
    img.save(f"assets/{name}.png")

# Le heros est dessine par generate_hero.py.

# --- Ennemi : une gelee verte ---
sheet("slime", [
    art([
        "......GGGG......", "....GGggggGG....", "...GgllgggggG...", "..GglwgggggggG..",
        "..GgggggggggggG.", ".GggwkgggwkggG..", ".GggkkgggkkgggG.", ".GgggggggggggggG",
        "GggggGGGGggggggG", "GgggggggggggggGG", "GGggggggggggggG.", ".GGGGGGGGGGGGG..",
    ]),
    art([
        ".....GGGGGG.....", "...GGllggggGG...", "..GglwggggggggG.", ".GggwkgggwkgggG.",
        ".GggkkgggkkgggG.", "GggggggggggggggG", "GgggggGGGGgggggG", "GggggggggggggggG",
        "GGggggggggggggGG", ".GGGGGGGGGGGGGG.",
    ]),
    art([
        "....GGGGGGGG....", ".GGGllggggggGGG.", "GggkkkgggkkkgggG",
        "GggggggggggggggG", "GGGGGGGGGGGGGGGG",
    ]),
])

# --- Piece qui tourne ---
def coin(width):
    img = Image.new("RGBA", (16, 16))
    d = ImageDraw.Draw(img)
    x0, x1 = 8 - width // 2, 7 + width // 2
    d.ellipse([x0, 2, x1, 13], fill=PAL["y"], outline=PAL["Y"])
    if width > 4:
        d.line([7, 5, 7, 10], fill=PAL["h"], width=2)
    return img

sheet("coin", [coin(12), coin(8), coin(2), coin(8)])

# --- Tuiles ---
def tile(color):
    img = Image.new("RGBA", (16, 16), color)
    return img, ImageDraw.Draw(img)

def dirt(grass):
    img, d = tile((150, 90, 50, 255))
    for x, y in [(2, 6), (11, 5), (6, 10), (13, 12), (3, 13), (9, 2)]:
        d.rectangle([x, y, x + 1, y + 1], fill=(115, 65, 40, 255))
    if grass:
        d.rectangle([0, 0, 15, 3], fill=PAL["g"])
        d.line([0, 0, 15, 0], fill=PAL["l"])
        for x in range(0, 16, 4):
            d.rectangle([x, 4, x + 1, 4], fill=PAL["G"])
    return img

def slope(inside, light, middle, edge, below):
    """Une pente qui monte vers la droite, ou le bout de sa surface qui deborde
    sur la case juste en dessous. `edge` : le bord, un pixel sur deux."""
    img = inside.copy()
    for y in range(16):
        for x in range(16):
            depth = x + y + 1 if below else x + y - 15
            if depth < 0:
                img.putpixel((x, y), PAL["."])
            elif depth < 2:
                img.putpixel((x, y), light)
            elif depth < 5:
                img.putpixel((x, y), middle)
            elif depth == 5 and x % 4 < 2:
                img.putpixel((x, y), edge)
    return img

def brick():
    img, d = tile((195, 100, 55, 255))
    for y in (3, 7, 11, 15):
        d.line([0, y, 15, y], fill=(95, 45, 35, 255))
    for row, x in enumerate((7, 3, 11, 5)):
        d.line([x, row * 4, x, row * 4 + 3], fill=(95, 45, 35, 255))
    return img

def block(color, mark=None):
    img, d = tile(color)
    d.rectangle([0, 0, 15, 15], outline=PAL["k"])
    for p in [(2, 2), (13, 2), (2, 13), (13, 13)]:
        d.point(p, fill=PAL["k"])
    if mark:
        for y, row in enumerate(["01110", "10001", "00001", "00110", "00100", "00000", "00100"]):
            for x, c in enumerate(row):
                if c == "1":
                    d.point((x + 6, y + 5), fill=PAL["k"])
                    d.point((x + 5, y + 4), fill=mark)
    return img

def pipe(top, left):
    """Un quart de tuyau : haut/corps, moitie gauche/droite."""
    img = Image.new("RGBA", (32, 16))
    d = ImageDraw.Draw(img)
    def tube(x0, x1, y0, y1):
        d.rectangle([x0, y0, x1, y1], fill=PAL["g"], outline=PAL["G"])
        d.rectangle([x0 + 3, y0 + 1, x0 + 6, y1 - 1], fill=PAL["l"])
        d.rectangle([x1 - 6, y0 + 1, x1 - 4, y1 - 1], fill=PAL["G"])
    if top:
        tube(2, 29, 6, 16)
        tube(0, 31, 0, 6)
    else:
        tube(2, 29, -1, 16)
    return img.crop((0, 0, 16, 16) if left else (16, 0, 32, 16))

# --- Grotte : pierre, lave et piques ---
LAVA, HOT, CRUST = (240, 95, 30, 255), (255, 200, 60, 255), (190, 45, 30, 255)

def stone(top):
    img, d = tile((98, 88, 122, 255))
    for x, y in [(1, 6), (9, 8), (4, 12), (12, 13)]:
        d.rectangle([x, y, x + 3, y + 1], fill=(76, 67, 100, 255))
        d.point((x, y - 1), fill=(120, 110, 146, 255))
    if top:
        d.rectangle([0, 0, 15, 2], fill=(150, 142, 178, 255))
        d.line([0, 0, 15, 0], fill=(190, 184, 212, 255))
        for x in (2, 7, 8, 13):
            d.point((x, 3), fill=(150, 142, 178, 255))
    return img

def lava(phase=None):
    """La surface ondule ; sans phase, c'est la lave profonde."""
    img, d = tile(LAVA)
    for x, y in [(2, 9), (10, 7), (6, 13)]:
        d.rectangle([x, y, x + 3, y], fill=CRUST)
        d.point((x + 5, y + 1), fill=HOT)
    if phase is not None:
        for x in range(16):
            top = 3 + [0, 1, 1, 0][(x // 2 + phase) % 4]
            d.line([x, 0, x, top - 1], fill=PAL["."])
            d.line([x, top, x, top + 1], fill=HOT)
    return img

def spikes():
    img = Image.new("RGBA", (16, 16))
    d = ImageDraw.Draw(img)
    for x in (0, 5, 10):
        for y in range(5, 16):
            half = (y - 5) / 4.5
            for px in range(6):
                if abs(px - 2.5) <= half + 0.5:
                    shade = (250, 250, 255, 255) if px < 3 else (168, 168, 190, 255)
                    img.putpixel((x + px, y), shade)
    return img

padded_sheet("tiles", [
    dirt(True), dirt(False), brick(),
    block((245, 175, 30, 255), PAL["w"]), block((255, 200, 60, 255), PAL["h"]),
    block((130, 105, 90, 255)),
    pipe(True, True), pipe(True, False), pipe(False, True), pipe(False, False),
    stone(True), stone(False), lava(0), lava(2), lava(), spikes(),
])

# --- Boule de feu qui saute hors de la lave ---
def fireball(tail):
    img = Image.new("RGBA", (16, 16))
    d = ImageDraw.Draw(img)
    d.polygon([(3, 7), (12, 7), (8 + tail, 15)], fill=CRUST)
    d.ellipse([2, 1, 13, 12], fill=LAVA, outline=CRUST)
    d.ellipse([5, 3, 10, 8], fill=HOT)
    return img

sheet("fireball", [fireball(-2), fireball(2)])

# --- Drapeau de fin : il ondule, de plus en plus fort loin du mat ---
FOLDS = [(150, 26, 48, 255), PAL["r"], (246, 92, 84, 255)]  # du creux a la bosse
# Un embleme par monde, dans l'ordre de `Theme::row` (level.rs).
EMBLEMS = {
    "meadow": ["..w.w..", "w.w.w.w", "w.....w", "..www..", ".wwwww.", ".wwwww.", "..w.w.."],
    "cave": ["...w....", "...ww...", ".w.www..", ".wwwww.w", "wwwyywww", "wwyyywww", "wwyyyyww",
             ".wwyyww."],
    "desert": ["....w....", "...wws...", "...wws...", "..wwwss..", "..wwwss..", ".wwwwsss.",
               ".wwwwsss.", "wwwwwssss"],
    "ice": ["w..w..w", ".w.w.w.", "..www..", "wwwwwww", "..www..", ".w.w.w.", "w..w..w"],
    "haunted": ["..www..", ".wwwww.", "wwkwkww", "wwkwkww", "wwwwwww", "wwwwwww", "wwwwwww", "w.w.w.w"],
    "clouds": ["...www....", "..wwwww...", ".wwwwwwww.", "wwwwwwwwww", "wwwwwwwwww", ".ssssssss."],
    "factory": [".w.w.w.", "wwwwwww", ".ww.ww.", "ww...ww", ".ww.ww.", "wwwwwww", ".w.w.w."],
    "space": ["..www....", ".www...w.", "www...www", "www....w.", "www......", ".www...w.", "..wwwww.."],
    "candy": ["w..www..w", "wwwywwwww", ".wwwywww.", "wwwwwywww", "w..www..w"],
    "ocean": ["..wwww...w", ".wwwwww.ww", "wwkwwwwww.", "wwwwwwwww.", ".wwwwww.ww", "..wwww...w"],
    "neon": ["...www.", "..www..", ".www...", "wwwwww.", "...www.", "..ww...", ".ww....", ".w....."],
    "castle": ["y...y...y", "yy.yyy.yy", "yyyyyyyyy", "ywyywyywy", "yyyyyyyyy", "YYYYYYYYY"],
    "island": ["..gg.gg..", ".ggggggg.", "gg.gwg.gg", "g...w...g", "....w....", "...ww....", "...w.....",
               ".yyyyyyy."],
    "pirate": ["..wwwww..", ".wwwwwww.", ".wkkwkkw.", ".wkkwkkw.", ".wwwkwww.", "w.wwwww.w", ".w.w.w.w.",
               "..w...w..", "ww.....ww"],
}
INKS = {**PAL, "s": (206, 188, 190, 255)}  # l'ombre du blanc

def flag(width, height, phase, emblem=None):
    """Une etoffe de cette taille, contour compris ; `phase` va de 0 a 1."""
    room = 4 if emblem else 2  # la hauteur des vagues
    long, tall = width - 2, height - 2 - room
    cloth = {}

    def wave(x):
        turn = 2 * math.pi * (x / (long * 0.8) - phase)
        swing = min(x / (long * 0.5), 1)
        return room / 2 * (1 + swing * math.sin(turn)), swing * math.cos(turn)

    for x in range(long):
        height_here, slope = wave(x)
        top = 1 + round(height_here)
        # L'embleme se tord deux fois moins que l'etoffe, pour rester lisible.
        calm = 1 + round((height_here + wave(9)[0]) / 2) - top
        # Au bout, une queue d'hirondelle.
        notch = max(0, x - (long - tall // 2 - 1))
        fold = 0 if slope > 0.45 else 2 if slope < -0.45 else 1
        for y in range(tall):
            if abs(y - (tall - 1) / 2) < notch:
                continue
            color = FOLDS[fold]
            if emblem and y in (1, tall - 2):
                color = PAL["Y"] if fold == 0 else PAL["y"]  # un galon dore
            if emblem:
                # Centre sur la partie pleine, avant la queue.
                left, high = 9 - len(emblem[0]) // 2, (tall - len(emblem)) // 2
                line = y - high - calm
                if 0 <= x - left < len(emblem[0]) and 0 <= line < len(emblem):
                    ink = emblem[line][x - left]
                    color = INKS[ink] if ink != "." else color
            cloth[(x + 1, top + y)] = color
    img = Image.new("RGBA", (width, height))
    for x, y in cloth:
        for near in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)):
            img.putpixel(near, PAL["k"])
    for place, color in cloth.items():
        img.putpixel(place, color)
    return img

def flag_pole():
    """Le mat : 96 pixels depuis le sol, puis une boule doree."""
    img = Image.new("RGBA", (16, 104))
    d = ImageDraw.Draw(img)
    d.rectangle([5, 7, 10, 103], fill=PAL["k"])
    for x, color in ((6, "fff8e8"), (7, "fff8e8"), (8, "d6cfe0"), (9, "a79dbd")):
        d.line([x, 8, x, 103], fill="#" + color)
    d.ellipse([3, 0, 12, 9], fill=PAL["y"], outline=PAL["k"])
    d.arc([4, 1, 11, 8], 0, 100, fill=PAL["Y"])
    d.rectangle([5, 2, 6, 3], fill=PAL["w"])
    # Le socle en pierre.
    for box, light in (([3, 94, 12, 99], "#c0b8d4"), ([0, 98, 15, 103], "#c0b8d4")):
        d.rectangle(box, fill="#8a81a6", outline=PAL["k"])
        d.line([box[0] + 1, box[1] + 1, box[2] - 1, box[1] + 1], fill=light)
    return img

# La petite sert dans l'editeur et pour un succes.
sheet("flag", [flag(16, 16, i / 2) for i in range(2)])
# Une marge d'un pixel, comme `padded_sheet`, mais transparente.
WAVES = 8
big = Image.new("RGBA", (30 * WAVES, 24 * len(EMBLEMS)))
for row, emblem in enumerate(EMBLEMS.values()):
    for i in range(WAVES):
        big.paste(flag(28, 22, i / WAVES, emblem), (30 * i + 1, 24 * row + 1))
big.save("assets/finish_flag.png")
flag_pole().save("assets/flag_pole.png")
print("Sprites generes dans assets/")

# --- Pentes, une par monde, dans l'ordre de l'enum Theme (level.rs). A lancer
# apres generate_worlds.py, dont elles reprennent les sols ---
def world_slopes(name, index):
    grounds = Image.open(f"assets/{name}.png").convert("RGBA")
    top, inside = (grounds.crop((18 * i + 1, 1, 18 * i + 17, 17)) for i in (index, index + 1))
    light, middle = top.getpixel((0, 0)), top.getpixel((0, 3))
    return [slope(inside, light, middle, middle, below) for below in (False, True)]

meadow = [slope(dirt(False), PAL["l"], PAL["g"], PAL["G"], below) for below in (False, True)]
cave = world_slopes("tiles", 10)
padded_sheet("slopes", sum([world_slopes("grounds", 2 * i) for i in range(12)], meadow + cave))
