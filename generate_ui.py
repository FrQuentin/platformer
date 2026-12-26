"""Genere les images des menus dans assets/ui/ (pip install pillow)."""
import os
from PIL import Image, ImageDraw

os.makedirs("assets/ui", exist_ok=True)

INK, GOLD, LIGHT, DARK = (35, 25, 40, 255), (255, 205, 40, 255), (255, 245, 170, 255), (200, 140, 20, 255)

def save(img, name, scale):
    img.resize((img.width * scale, img.height * scale), Image.NEAREST).save(f"assets/ui/{name}.png")

def frame(fill, edge, shine, shade):
    """Cadre 16x16 decoupable en 9 (bord de 4 pixels)."""
    img = Image.new("RGBA", (16, 16))
    d = ImageDraw.Draw(img)
    d.rectangle([1, 0, 14, 15], fill=INK)
    d.rectangle([0, 1, 15, 14], fill=INK)
    d.rectangle([1, 1, 14, 14], fill=edge)
    d.rectangle([3, 3, 12, 12], fill=fill)
    d.line([2, 1, 13, 1], fill=shine)
    d.line([2, 14, 13, 14], fill=shade)
    return img

save(frame((60, 45, 85, 255), (235, 125, 35, 255), (255, 190, 100, 255), (150, 70, 30, 255)), "panel", 3)
save(frame((235, 220, 190, 255), (180, 150, 120, 255), (255, 248, 232, 255), (130, 100, 85, 255)), "button", 3)
save(frame(GOLD, (30, 165, 170, 255), (150, 235, 235, 255), (20, 100, 110, 255)), "button_selected", 3)

FONT = {
    "A": "01110 10001 10001 11111 10001 10001 10001",
    "B": "11110 10001 10001 11110 10001 10001 11110",
    "C": "01110 10001 10000 10000 10000 10001 01110",
    "D": "11110 10001 10001 10001 10001 10001 11110",
    "E": "11111 10000 10000 11110 10000 10000 11111",
    "F": "11111 10000 10000 11110 10000 10000 10000",
    "G": "01110 10001 10000 10111 10001 10001 01110",
    "K": "10001 10010 10100 11000 10100 10010 10001",
    "L": "10000 10000 10000 10000 10000 10000 11111",
    "M": "10001 11011 10101 10101 10001 10001 10001",
    "N": "10001 11001 10101 10101 10011 10001 10001",
    "O": "01110 10001 10001 10001 10001 10001 01110",
    "P": "11110 10001 10001 11110 10000 10000 10000",
    "R": "11110 10001 10001 11110 10100 10010 10001",
    "S": "01111 10000 10000 01110 00001 00001 11110",
    "T": "11111 00100 00100 00100 00100 00100 00100",
    "U": "10001 10001 10001 10001 10001 10001 01110",
    "Q": "01110 10001 10001 10001 10101 10010 01101",
    "H": "10001 10001 10001 11111 10001 10001 10001",
    "W": "10001 10001 10001 10101 10101 11011 10001",
    "Y": "10001 10001 01010 00100 00100 00100 00100",
    "I": "01110 00100 00100 00100 00100 00100 01110",
    "V": "10001 10001 10001 10001 10001 01010 00100",
    "X": "10001 10001 01010 00100 01010 10001 10001",
    "!": "00100 00100 00100 00100 00100 00000 00100",
    " ": "00000 00000 00000 00000 00000 00000 00000",
}

def title(name, text, color):
    img = Image.new("RGBA", (len(text) * 6 + 2, 12))
    pixels = []
    for i, letter in enumerate(text):
        glyph = FONT["E" if letter in "ÉÈ" else letter].split()
        for y, row in enumerate(glyph):
            pixels += [(i * 6 + x + 1, y + 3, y) for x, c in enumerate(row) if c == "1"]
        if letter == "É":  # accent
            pixels += [(i * 6 + 4, 0, 0), (i * 6 + 3, 1, 0)]
        if letter == "È":
            pixels += [(i * 6 + 2, 0, 0), (i * 6 + 3, 1, 0)]
    for x, y, _ in pixels:  # contour puis ombre
        for dx in (-1, 0, 1):
            for dy in (-1, 0, 1, 2):
                if 0 <= x + dx < img.width and 0 <= y + dy < img.height:
                    img.putpixel((x + dx, y + dy), INK)
    for x, y, row in pixels:
        img.putpixel((x, y), LIGHT if row < 2 else color)
    save(img, name, 7)

title("title_main", "KITSU", (235, 125, 35, 255))
title("title_won", "GAGNÉ !", GOLD)
title("title_pause", "PAUSE", (80, 200, 205, 255))
title("title_settings", "RÉGLAGES", (80, 200, 205, 255))
title("title_shop", "BOUTIQUE", GOLD)
title("title_achievements", "SUCCÈS", GOLD)
title("title_stats", "STATISTIQUES", GOLD)
title("title_difficulty", "DIFFICULTÉ", (80, 200, 205, 255))
title("title_editor", "MES NIVEAUX", GOLD)
title("title_lost", "PERDU", (220, 50, 60, 255))
# Les memes en anglais (PAUSE ne change pas).
title("title_won_en", "YOU WIN!", GOLD)
title("title_settings_en", "SETTINGS", (80, 200, 205, 255))
title("title_shop_en", "SHOP", GOLD)
title("title_achievements_en", "ACHIEVEMENTS", GOLD)
title("title_stats_en", "STATISTICS", GOLD)
title("title_difficulty_en", "DIFFICULTY", (80, 200, 205, 255))
title("title_editor_en", "MY LEVELS", GOLD)
title("title_lost_en", "GAME OVER", (220, 50, 60, 255))

def star(name, fill, shine):
    big = Image.new("RGBA", (16, 16))
    pts = [(8, 0), (10, 5), (15, 6), (11, 9), (13, 15), (8, 12), (3, 15), (5, 9), (0, 6), (6, 5)]
    d = ImageDraw.Draw(big)
    d.polygon(pts, fill=fill, outline=INK)
    d.line([7, 4, 7, 7], fill=shine)
    save(big, name, 4)

star("star_full", GOLD, LIGHT)
star("star_empty", (105, 90, 125, 255), (135, 120, 155, 255))

trophy = Image.new("RGBA", (16, 16))
d = ImageDraw.Draw(trophy)
d.ellipse([0, 2, 6, 8], outline=DARK, width=2)
d.ellipse([9, 2, 15, 8], outline=DARK, width=2)
d.polygon([(3, 1), (12, 1), (11, 7), (9, 9), (6, 9), (4, 7)], fill=GOLD, outline=INK)
d.rectangle([7, 10, 8, 12], fill=DARK)
d.rectangle([4, 13, 11, 15], fill=GOLD, outline=INK)
d.line([5, 3, 5, 6], fill=LIGHT)
save(trophy, "trophy", 6)
# --- Icones en haut a gauche (pieces et vies) ---
def icon(name, rows, colors):
    img = Image.new("RGBA", (len(rows[0]), len(rows)))
    for y, row in enumerate(rows):
        for x, c in enumerate(row):
            if c != ".":
                img.putpixel((x, y), colors[c])
    save(img, name, 3)

HEART = [
    "..KKK.KKK..",
    ".KRRRKRRRK.",
    "KRWWRRRRRDK",
    "KRWRRRRRRDK",
    "KRRRRRRRRDK",
    ".KRRRRRRDK.",
    "..KRRRRDK..",
    "...KRRDK...",
    "....KDK....",
    ".....K.....",
]
icon("heart_full", HEART, {"K": INK, "R": (220, 50, 60, 255), "W": (255, 190, 190, 255), "D": (150, 30, 50, 255)})
icon("heart_empty", HEART, {"K": INK, "R": (105, 90, 125, 255), "W": (135, 120, 155, 255), "D": (85, 70, 105, 255)})

# Une charge de dash (voir FLAME_1 dans generate_worlds.py).
FLAME = [
    "....K....",
    "...KRK...",
    "...KRRK..",
    "K.KRORK..",
    "KKROORRK.",
    "KRROYORRK",
    "KROYYOORK",
    "KROYWYORK",
    ".KROWWORK",
    "..KRRRRK.",
    "...KKKK..",
]
icon("flame_full", FLAME, {"K": INK, "R": (40, 80, 210, 255), "O": (50, 160, 255, 255), "Y": (150, 235, 255, 255), "W": (255, 255, 255, 255)})
icon("flame_empty", FLAME, {"K": INK, "R": (85, 70, 105, 255), "O": (105, 90, 125, 255), "Y": (120, 105, 140, 255), "W": (135, 120, 155, 255)})

icon("coin", [
    "...KKKKK...",
    ".KKGGGGGKK.",
    ".KGWWWGGDK.",
    "KGWGGGGGGDK",
    "KGWGGDDGGDK",
    "KGWGGDDGGDK",
    "KGWGGDDGGDK",
    "KGGGGGGGGDK",
    ".KGGGGGGDK.",
    ".KKDDDDDKK.",
    "...KKKKK...",
], {"K": INK, "G": GOLD, "W": LIGHT, "D": DARK})

icon("clock", [
    "...KKKKK...",
    ".KKGGGGGKK.",
    ".KGWWWWWGK.",
    "KGWWWKWWWGK",
    "KGWWWKWWWGK",
    "KGWWWKKKWGK",
    "KGWWWWWWWGK",
    "KGWWWWWWWGK",
    ".KGWWWWWGK.",
    ".KKGGGGGKK.",
    "...KKKKK...",
], {"K": INK, "G": GOLD, "W": (255, 248, 232, 255)})

DIGITS = [
    "01110 10001 10011 10101 11001 10001 01110",
    "00100 01100 00100 00100 00100 00100 01110",
    "01110 10001 00001 00110 01000 10000 11111",
    "11110 00001 00001 01110 00001 00001 11110",
    "00010 00110 01010 10010 11111 00010 00010",
    "11111 10000 11110 00001 00001 10001 01110",
    "01110 10000 10000 11110 10001 10001 01110",
    "11111 00001 00010 00100 01000 01000 01000",
    "01110 10001 10001 01110 10001 10001 01110",
    "01110 10001 10001 01111 00001 00001 01110",
    "00000 01000 01000 00000 01000 01000 00000",  # :
    "00000 00000 00000 00000 00000 01000 01000",  # .
]
# Une seule image : une case de 6x7 pixels par chiffre, puis ":" et ".".
digits = Image.new("RGBA", (6 * len(DIGITS), 7))
for i, glyph in enumerate(DIGITS):
    for y, row in enumerate(glyph.split()):
        for x, c in enumerate(row):
            if c == "1":
                digits.putpixel((i * 6 + x, y), LIGHT if y < 2 else GOLD)
save(digits, "digits", 3)

# --- Boutons de manette : une ligne PlayStation, une ligne Xbox ---
# Meme ordre que `icon_index` dans src/gamepad.rs.
SMALL_FONT = {
    "L": "100 100 100 100 111", "R": "110 101 110 101 101", "B": "110 101 110 101 110",
    "T": "111 010 010 010 010", "S": "111 100 111 001 111", "1": "010 110 010 010 111",
    "2": "111 001 111 100 111", "3": "111 001 111 001 111",
}
FACE = {
    "A": "0110 1001 1001 1111 1001 1001", "B": "1110 1001 1110 1001 1001 1110",
    "X": "1001 1001 0110 0110 1001 1001", "Y": "10001 10001 01010 00100 00100 00100",
}
BODY, RIM, WHITE = (72, 64, 94, 255), (150, 140, 175, 255), (255, 255, 255, 255)

def glyph(d, rows, x, y, color):
    for dy, row in enumerate(rows.split()):
        for dx, c in enumerate(row):
            if c == "1":
                d.point([x + dx, y + dy], fill=color)

def small_text(d, text, y):
    for i, letter in enumerate(text):
        glyph(d, SMALL_FONT[letter], 5 + i * 4 - (len(text) - 2) * 2, y, WHITE)

def cell(draw):
    img = Image.new("RGBA", (16, 16))
    draw(ImageDraw.Draw(img))
    return img

def disc(d):
    d.ellipse([0, 0, 15, 15], fill=INK)
    d.ellipse([1, 1, 14, 14], fill=RIM)
    d.ellipse([2, 2, 13, 13], fill=BODY)

def on_disc(draw):
    def both(d):
        disc(d)
        draw(d)
    return cell(both)

def shoulder(text):
    def draw(d):
        d.rounded_rectangle([0, 3, 15, 12], 3, fill=INK)
        d.rounded_rectangle([1, 4, 14, 11], 2, fill=BODY)
        d.line([3, 4, 12, 4], fill=RIM)
        small_text(d, text, 6)
    return cell(draw)

def trigger(text):
    def draw(d):
        d.rounded_rectangle([1, 0, 14, 18], 5, fill=INK)
        d.rectangle([0, 9, 15, 14], fill=INK)
        d.rounded_rectangle([2, 1, 13, 17], 4, fill=BODY)
        d.rectangle([1, 10, 14, 13], fill=BODY)
        d.rectangle([0, 14, 15, 15], fill=INK)
        d.line([5, 1, 10, 1], fill=RIM)
        small_text(d, text, 6)
    return cell(draw)

def dpad(side):
    def draw(d):
        d.rectangle([5, 0, 10, 15], fill=INK)
        d.rectangle([0, 5, 15, 10], fill=INK)
        d.rectangle([6, 1, 9, 14], fill=RIM)
        d.rectangle([1, 6, 14, 9], fill=RIM)
        arm = {"up": [6, 1, 9, 5], "down": [6, 10, 9, 14], "left": [1, 6, 5, 9], "right": [10, 6, 14, 9]}
        d.rectangle(arm[side], fill=(235, 125, 35, 255))
    return cell(draw)

def create(d):
    for line in ([4, 5, 5, 7], [7, 4, 7, 7], [8, 4, 8, 7], [11, 5, 10, 7]):
        d.line(line, fill=WHITE)
    d.line([5, 10, 10, 10], fill=WHITE)

def view(d):
    d.rectangle([4, 4, 9, 8], outline=WHITE)
    d.rectangle([6, 7, 11, 11], fill=BODY, outline=WHITE)

def lines(d):
    for y in (5, 7, 9):
        d.line([4, y, 11, y], fill=WHITE)

def house(d):
    d.polygon([(7, 3), (8, 3), (12, 7), (3, 7)], fill=WHITE)
    d.rectangle([5, 8, 10, 11], fill=WHITE)
    d.rectangle([7, 9, 8, 11], fill=BODY)

def stick(d):
    disc(d)
    for x, y, dx, dy in ((7, 2, 1, 0), (7, 13, 1, 0), (2, 7, 0, 1), (13, 7, 0, 1)):
        d.line([x, y, x + dx, y + dy], fill=WHITE)
    d.ellipse([4, 4, 11, 11], fill=INK)
    d.ellipse([5, 5, 10, 10], fill=RIM)

def cross(d):
    for x in range(6):
        d.line([5 + x, 5 + x, 5 + x, 5 + x], fill=(130, 175, 255, 255))
        d.line([10 - x, 5 + x, 10 - x, 5 + x], fill=(130, 175, 255, 255))

def triangle(d):
    d.line([(7, 4), (4, 10), (11, 10), (8, 4), (7, 4)], fill=(90, 225, 170, 255))

def letter(name, color):
    width = len(FACE[name].split()[0])
    return on_disc(lambda d: glyph(d, FACE[name], 8 - (width + 1) // 2 + (width == 5), 5, color))

GREEN, RED, BLUE = (120, 220, 90, 255), (255, 105, 95, 255), (95, 175, 255, 255)
arrows = [dpad(side) for side in ("up", "down", "left", "right")]
SONY = [
    on_disc(cross),
    on_disc(lambda d: d.ellipse([4, 4, 11, 11], outline=(255, 115, 115, 255))),
    on_disc(lambda d: d.rectangle([5, 5, 10, 10], outline=(245, 150, 215, 255))),
    on_disc(triangle),
    shoulder("L1"), shoulder("R1"), trigger("L2"), trigger("R2"),
    on_disc(lambda d: small_text(d, "L3", 6)), on_disc(lambda d: small_text(d, "R3", 6)),
    on_disc(create), on_disc(lines), on_disc(house), *arrows, cell(stick),
]
XBOX = [
    letter("A", GREEN), letter("B", RED), letter("X", BLUE), letter("Y", GOLD),
    shoulder("LB"), shoulder("RB"), trigger("LT"), trigger("RT"),
    on_disc(lambda d: small_text(d, "LS", 6)), on_disc(lambda d: small_text(d, "RS", 6)),
    on_disc(view), on_disc(lines), on_disc(house), *arrows, cell(stick),
]
sheet = Image.new("RGBA", (16 * len(SONY), 32))
for y, row in enumerate((SONY, XBOX)):
    for x, img in enumerate(row):
        sheet.paste(img, (x * 16, y * 16))
save(sheet, "pad_buttons", 2)

print("Interfaces generees dans assets/ui/")

# --- La barre d'avancement : la tete de Kitsu, le drapeau et le boss ---
from generate_hero import HEAD, SPARE, draw
save(draw(0).crop((SPARE + 1, 1, SPARE + 15, 1 + len(HEAD))), "progress_hero", 3)
icon("progress_flag", [
    "KKKKKKKK..",
    "KWKRRRRKK.",
    "KWKRRRRRRK",
    "KWKRRRRKK.",
    "KWKKKKK...",
    "KWK.......",
    "KWK.......",
    "KWK.......",
    "KKK.......",
], {"K": INK, "W": (255, 255, 255, 255), "R": (220, 50, 60, 255)})
icon("progress_boss", [
    ".KKKKKKK.",
    "KWWWWWWWK",
    "KWKKWKKWK",
    "KWKRWRKWK",
    "KWWWKWWWK",
    ".KWWWWWK.",
    ".KWKWKWK.",
    "..KKKKK..",
], {"K": INK, "W": (255, 248, 232, 255), "R": (255, 80, 60, 255)})

# Les grosses pieces : trois par niveau.
MEDAL = [
    "...KKKK...",
    ".KKGGGGKK.",
    ".KGOGGOGK.",
    "KGGOOOOGGK",
    "KGOKOOKOGK",
    "KGOOOOOOGK",
    "KGGWKKWGDK",
    ".KGGWWGDK.",
    ".KKDDDDKK.",
    "...KKKK...",
]
icon("medal_full", MEDAL, {"K": INK, "G": GOLD, "D": DARK, "O": (232, 120, 32, 255), "W": (255, 248, 232, 255)})
SHADE = (70, 56, 96, 255)
icon("medal_empty", MEDAL,
     {"K": INK, "G": SHADE, "D": SHADE, "O": (92, 76, 122, 255), "W": (92, 76, 122, 255)})

# Le logo de l'ecran de chargement (voir splash.rs), que le jeu met en couleur.
STUDIO = """
#...............#
##.............##
###...........###
####.........####
#####.......#####
#################
#################
#################
###..#######..###
###..#######..###
#################
.###############.
...###.....###...
....###...###....
.....#######.....
......##.##......
.......###.......
""".split()
studio = Image.new("RGBA", (17, 17))
for y, row in enumerate(STUDIO):
    for x, cell in enumerate(row):
        if cell == "#":
            studio.putpixel((x, y), (255, 255, 255, 255))
save(studio, "studio", 1)
