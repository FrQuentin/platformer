"""Genere assets/checkpoints.png (pip install pillow) : les petits drapeaux des
points de passage. Une ligne par niveau, chacune avec son mat, sa forme, ses
couleurs et son embleme : les deux premiers niveaux, puis un par monde, dans
l'ordre de `Theme::row` (src/level.rs). Sur chaque ligne, dans l'ordre de
`checkpoint` (src/art.rs) : pendant au mat x2, hisse x3, flottant x8.
Apres un changement, relancer aussi generate_previews.py."""
import math

from PIL import Image

W, H = 26, 30
LONG, TALL = 17, 11  # l'etoffe
LEFT = 7  # au bord du mat
REST, RAISE, WAVES = 2, 3, 8

def rgb(text):
    return tuple(int(text[i:i + 2], 16) for i in (0, 2, 4)) + (255,)

def mix(color, other, part):
    return tuple(round(a + (b - a) * part) for a, b in zip(color[:3], other)) + (255,)

INK = rgb("231928")
PAL = {key: rgb(value) for key, value in {
    "k": "231928", "w": "fff8e8", "s": "c8c0dc", "y": "ffd23c", "o": "ff8c32", "O": "c85a1e", "r": "e63c50",
    "g": "5fc850", "G": "2d873c", "b": "3c8ce8", "B": "2850a8", "c": "5ae6f0", "p": "ff78be", "v": "a050f0",
    "n": "a0683c", "N": "6e4428", "m": "96a0be", "M": "5a6482",
}.items()}

# Les formes : le point (x, y) est-il dans l'etoffe ?
MID = (TALL - 1) / 2
SHAPES = {
    "pointe": lambda x, y: abs(y - MID) <= MID + 0.5 - max(0, x - 5) * 0.48,
    "carre": lambda x, y: True,
    "hirondelle": lambda x, y: abs(y - MID) >= x - (LONG - 6),
    "dechire": lambda x, y: x < LONG - [0, 3, 1, 4, 2, 0, 3, 5, 2, 4, 1][y] and (x, y) not in ((11, 9), (12, 9), (12, 8)),
    "ronde": lambda x, y: x < LONG - 5 or (x - (LONG - 6)) ** 2 + (y - MID) ** 2 <= 31,
    "glacons": lambda x, y: y < TALL - [3, 1, 0, 2, 3, 1, 3, 2, 0, 1, 3, 2, 1, 3, 0, 1, 3][x],
    "festons": lambda x, y: y < TALL - 1 - (x % 4 in (0, 3)) and not (x == LONG - 1 and y % 3 == 0),
    "marches": lambda x, y: x < LONG - 2 * (abs(y - 5) // 2),
    "fleche": lambda x, y: x < LONG - abs(y - MID),
    "crans": lambda x, y: x < LONG - 2 or y % 4 < 2,
}

# Le haut du mat, sur six pixels de large.
BALL = [".kkkk.", "kywyyk", "kyyyok", "kyyook", ".kkkk."]
TOPS = {
    "feuille": ["...kk.", "..kggk", ".kgGgk", "kgGgk.", ".kkk.."],
    "boule": BALL,
    "cristal": ["..kk..", ".kwck.", "kwccbk", "kccbbk", ".kbbk."],
    "soleil": ["y.yy.y", ".kkkk.", "ykyyky", ".kyok.", "y.kk.y"],
    "glace": ["..kk..", ".kwwk.", ".kwck.", ".kwck.", "..kk.."],
    "crane": [".kkkk.", "kwwwwk", "kkwwkk", "kwwwwk", ".kwsk."],
    "ailes": ["kk..kk", "kwkkwk", "kwyywk", ".kyok.", "..kk.."],
    "ecrou": [".kkkk.", "kmwmmk", "kmkkMk", "kmMMMk", ".kkkk."],
    "antenne": [".krrk.", ".krrk.", "..kk..", "..mm..", "kmmmmk"],
    "sucette": [".kkkk.", "kpwppk", "kwpwpk", "kppwpk", ".kkkk."],
    "coquille": [".kkkk.", "kopopk", "kpopok", ".kpok.", "..kk.."],
    "neon": ["kkkkkk", "kcwwck", "kcwwck", "kcccck", "kkkkkk"],
    "lance": ["..kk..", ".kwsk.", "kwmmsk", ".kmMk.", "..kk.."],
    "coco": [".gg.gg", "ggGGgg", "g.kk.g", ".knNk.", "..kk.."],
    "sabre": ["..kk..", "..wk..", ".kwsk.", "kyyyyk", "..kk.."],
}

# Mat (clair, sombre, et une troisieme couleur en rayures), haut, forme,
# etoffe, bordure, embleme.
FLAGS = [
    # La prairie : une fleur.
    ("n", "N", None, "feuille", "pointe", "46b450", "a0eb78",
     ["..ww...", ".wwwww.", ".wyyw..", ".wyyww.", "..www.."]),
    # Les collines : le soleil derriere une colline.
    ("n", "N", None, "boule", "carre", "3c96eb", "fff8e8",
     ["...y...", ".y.y.y.", "..yyy..", "y.yyy.y", "..ggg..", ".ggggg.", "ggGgggg"]),
    # La grotte : une flamme.
    ("m", "M", None, "cristal", "dechire", "55466e", "ff8c32",
     ["...o...", "..oo...", "..ooo.o", ".ooyooo", ".oyyyoo", ".oywyo.", "..oyo.."]),
    # Le desert : l'oeil du pharaon.
    ("y", "O", None, "soleil", "hirondelle", "149696", "ffd23c",
     [".yyyyy.", "y.....y", "..wkw..", ".wwkww.", "..wkw.y", ".y.y.y.", "y...y.."]),
    # Le pic gele : un flocon.
    ("w", "c", None, "glace", "glacons", "a0dcff", "ffffff",
     ["B..B..B", ".B.B.B.", "..BBB..", "BBBwBBB", "..BBB..", ".B.B.B.", "B..B..B"]),
    # Le bois hante : un fantome.
    ("w", "s", None, "crane", "dechire", "7841b4", "5a288c",
     ["..www..", ".wwwww.", ".wkwkw.", ".wkwkw.", ".wwwww.", ".wwkww.", ".w.w.w."]),
    # Les nuages : un arc-en-ciel sur son nuage.
    ("y", "o", None, "ailes", "festons", "b9aaff", "ffffff",
     [".rrrrr.", "royyyor", "oy...yo", "ww...ww", "wwwwwww", ".wwsww."]),
    # L'usine : un engrenage, sur des bandes de danger.
    ("m", "M", None, "ecrou", "crans", "ffbe28", "danger",
     [".k.k.k.", "kkkkkkk", ".kk.kk.", "kk...kk", ".kk.kk.", "kkkkkkk", ".k.k.k."]),
    # La lune : une planete et son anneau.
    ("w", "m", None, "antenne", "carre", "1e2864", "96a0be",
     ["w.....y", "..ooo.y", ".ooooy.", ".oooyo.", ".oyyoo.", "yy.oo..", "y....w."]),
    # Les bonbons : un bonbon, sur un sucre d'orge.
    ("w", "s", "r", "sucette", "ronde", "ff82be", "fff8e8",
     ["w.www.w", "wwcccww", ".wcwcw.", "wwcccww", "w.www.w"]),
    # Les abysses : un poisson.
    ("p", "O", None, "coquille", "fleche", "fff0d2", "ff7864",
     ["..bbb..", ".bbbb.b", "bkbbbbb", "bbbbBb.", ".bBBb.b", "..bb..."]),
    # Le neon : un eclair.
    ("c", "v", None, "neon", "marches", "281450", "5ae6f0",
     ["....pp.", "...pp..", "..pp...", ".pwwpp.", "...pp..", "..pp...", ".pp...."]),
    # Le chateau : le masque de Kuro.
    ("m", "k", None, "lance", "hirondelle", "a01e32", "231928",
     ["k.....k", "kk...kk", "kkkkkkk", "kykkkyk", "kkkkkkk", ".kkwkk.", "..kkk.."]),
    # L'ile : un palmier.
    ("g", "G", "y", "coco", "pointe", "ff9632", "fff0a0",
     [".GG.GG.", "GGGGGGG", "G.GNG.G", "...N...", "..NN...", "..N....", ".yyyy.."]),
    # Le galion : une tete de mort.
    ("n", "N", "N", "sabre", "dechire", "37304b", "e63c50",
     [".wwwww.", "wwwwwww", "wkkwkkw", "wkkwkkw", "wwwkwww", ".wwwww.", ".w.w.w."]),
]

def pole(img, look):
    light, dark, stripe, top = look[:4]
    for y in range(4, H - 2):
        for x, color in ((3, INK), (4, PAL[light]), (5, PAL[dark]), (6, INK)):
            if stripe and x in (4, 5) and (y - x) % 5 == 0:
                color = PAL[stripe]
            img.putpixel((x, y), color)
    # Le pied : une petite motte de pierre.
    for y, row in enumerate(["..kkkkkk..", ".ksmmmmMk.", "ksmmmmMMMk", "kkkkkkkkkk"]):
        for x, c in enumerate(row):
            if c != ".":
                img.putpixel((x, H - 4 + y), PAL[c])
    for y, row in enumerate(TOPS[top]):
        for x, c in enumerate(row):
            if c != ".":
                img.putpixel((2 + x, y), PAL[c])

def paint(img, cloth):
    """L'etoffe et son contour, derriere le mat."""
    for x, y in cloth:
        for near in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)):
            if near not in cloth:
                img.putpixel(near, INK)
    for place, color in cloth.items():
        img.putpixel(place, color)

def fold(color, slope):
    """Le creux des plis est a l'ombre, leur bosse a la lumiere."""
    if slope > 0.45:
        return mix(color, (50, 20, 80), 0.26)
    return mix(color, (255, 250, 215), 0.22) if slope < -0.45 else color

def pattern(look, x, y):
    """La couleur de l'etoffe a plat."""
    shape, base, trim = SHAPES[look[4]], rgb(look[5]), look[6]
    inside = lambda a, b: 0 <= b < TALL and a < LONG and shape(a, b)
    if not inside(x, y - 1) or not inside(x, y + 1) or not inside(x + 1, y):
        if trim == "danger":
            return INK if (x + y) % 4 < 2 else base
        return rgb(trim)
    return base

def emblem_at(look, x, y):
    emblem = look[7]
    left, high = 7 - len(emblem[0]) // 2, (TALL - len(emblem)) // 2
    if look[4] == "glacons":
        high -= 1
    if 0 <= x - left < len(emblem[0]) and 0 <= y - high < len(emblem):
        return PAL.get(emblem[y - high][x - left])

def flying(look, phase, spread=1.0, top=5):
    """Au vent. `spread` : ce qui est deja deplie."""
    img = Image.new("RGBA", (W, H))
    cloth, long = {}, round(LONG * spread)
    for i in range(long):
        x = min(LONG - 1, round(i / spread))
        turn = 2 * math.pi * (x / (LONG * 0.9) - phase)
        swing = min(x / (LONG * 0.5), 1)
        drop = top + 1 + round(1 + swing * math.sin(turn))
        # L'embleme suit l'etoffe sans se tordre, pour rester lisible.
        calm = top + 1 + round(1 + 0.8 * math.sin(2 * math.pi * (7 / (LONG * 0.9) - phase)))
        for y in range(TALL):
            if SHAPES[look[4]](x, y):
                color = emblem_at(look, x, drop + y - calm)
                cloth[(LEFT + i, drop + y)] = color or fold(pattern(look, x, y), swing * math.cos(turn))
    paint(img, cloth)
    pole(img, look)
    return img

def hanging(look, sway):
    """Pas encore atteint : il pend a mi-mat, terni."""
    img = Image.new("RGBA", (W, H))
    base = rgb(look[5])
    trim = INK if look[6] == "danger" else rgb(look[6])
    cloth = {}
    for y in range(12):
        width = min(3 + y // 3, 6) - (y == 11) * 2
        for x in range(width):
            shift = sway if y > 6 else 0
            color = trim if y >= 10 or y == 0 else base
            color = fold(color, [0, -1, 1, 0, -1, 1][x])
            cloth[(LEFT + x + shift, 11 + y)] = mix(color, (128, 128, 146), 0.5)
    if sway:  # rien ne se detache du mat
        for y in range(7, 12):
            cloth[(LEFT, 11 + y)] = cloth[(LEFT + 1, 11 + y)]
    paint(img, cloth)
    pole(img, look)
    return img

if __name__ == "__main__":
    count = REST + RAISE + WAVES
    # Une marge transparente d'un pixel autour de chaque image.
    sheet = Image.new("RGBA", ((W + 2) * count, (H + 2) * len(FLAGS)))
    for row, look in enumerate(FLAGS):
        assert all(len(line) == len(look[7][0]) for line in look[7]), row
        images = [hanging(look, i) for i in range(REST)]
        images += [flying(look, 0.4, 0.4, 10), flying(look, 0.6, 0.7, 7), flying(look, 0.8, 1.0, 4)]
        images += [flying(look, i / WAVES) for i in range(WAVES)]
        for i, image in enumerate(images):
            sheet.paste(image, ((W + 2) * i + 1, (H + 2) * row + 1))
    sheet.save("assets/checkpoints.png")
    print(f"{len(FLAGS)} drapeaux dans assets/checkpoints.png")
