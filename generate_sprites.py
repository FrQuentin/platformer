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

# Les ennemis sont dessines par generate_foes.py.

# Les pieces sont dessinees par generate_bonus.py.

# --- Tuiles ---
def tile(color):
    img = Image.new("RGBA", (16, 16), color)
    return img, ImageDraw.Draw(img)

# Le sol et les pentes sont dessines par generate_grounds.py.
# Les blocs et les plateformes sont dessines par generate_blocks.py, les tuyaux
# par generate_worlds.py.

# La lave, les piques et la boule de feu sont dessinees par
# generate_dangers.py.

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
