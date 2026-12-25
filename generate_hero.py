"""Dessine le renard (pip install pillow) : assets/hero.png, une image de
16x16 par pose, et assets/effects.png, ce qui l'entoure (flammes, bulles...).

Une pose est une tete et un corps, ecrits avec des lettres qui disent aussi
de quelle partie il s'agit : generate_outfits.py s'en sert pour habiller
toutes les poses. L'ordre est celui de `pose` et `effect` dans src/hero.rs.
Apres un changement, relancer aussi generate_outfits.py."""
import math
from PIL import Image

ORANGE, DARK = (235, 125, 35, 255), (180, 80, 30, 255)
CREAM, INK, TEAL = (255, 248, 232, 255), (35, 25, 40, 255), (30, 165, 170, 255)
COLORS = {
    ".": (0, 0, 0, 0), "k": INK, "o": ORANGE, "d": DARK, "w": CREAM,
    "t": TEAL,                  # echarpe
    "b": ORANGE, "B": ORANGE,   # corps, et le bas du corps
    "v": CREAM,                 # ventre
    "D": DARK, "K": INK,        # pieds
}

EARS = ["....k.....k.....", "...kok...kok....", "...kodk.kodk....", "...koookoook....",
        "..koooooooook..."]
MUZZLE = ["..kooowwwwwwwk..", "...kkwwwwwwkk..."]
HEAD = EARS + ["..koooookoookk..", "..koooookooowwk."] + MUZZLE
CLOSED = EARS + ["..kooooooooookk.", "..koooookkoowwk."] + MUZZLE
SCARED = EARS + ["..koooowwwookk..", "..koooowkwoowwk.", "..kooowwkkkwwk..", "...kkwwwkkwkk..."]
HIT = EARS + ["..koookoooookk..", "..kooookoooowwk.", "..koookwwwwwwk..", MUZZLE[1]]
HAPPY = EARS + ["..koooookoookk..", "..kooookokoowwk.", "..kooowwwwkwwk..", "...kkwwwkkwkk..."]

YAWN = EARS + ["..kooooooooookk.", "..koooookkoowwk.", "..kooowwwkkkwk..", "...kkwwwkkkk...."]
# Oreilles couchees par la vitesse.
SWEPT = ["................", "kkk.............", "kookkkkkkkk.....", ".kodooooooook...",
         "..koooooooook...", "..koooooookkkk..", "..koooookooowwk."] + MUZZLE

# La queue : 4 colonnes, 4 lignes sous l'echarpe.
MID = [".okk", "owok", "wwkk", ".k.."]
HIGH = ["wokk", "wwok", ".kkk", "...."]
LOW = ["..kk", ".okk", "owok", "wwk."]
FLY = ["wwkk", "owok", ".kkk", "...."]

SCARF = "..tttttttttk...."
PAW_UP, PAWS_UP = "..tttttttttkbk..", "kbkttttttttkbk.."
SIDE = ["bbvvvbk.....", "bbbvvbk....."]         # patte le long du corps
FORWARD = ["bbvvvbbbk...", "bbbvvbkk...."]      # patte devant
STAND = ["....KDK.KDK.....", "....KKK.KKK....."]

def body(tail, legs=STAND, arms=SIDE, hips="BBBBBBk.....", scarf=SCARF):
    """Le corps debout ; les pieds passent devant la queue."""
    rows = [t + r for t, r in zip(tail, arms + [hips])]
    first = "".join(b if b != "." else a for a, b in zip(tail[3].ljust(16, "."), legs[0]))
    return [scarf] + rows + [first, legs[1]]

def pose(head, body, lower=0, shift=0, turned=False):
    """`lower` : la tete rentre dans les epaules ; `shift` : elle recule ;
    `turned` : elle regarde derriere lui."""
    return head, body, lower, shift, turned

def run(tail, legs, arms, lower):
    return pose(HEAD, body(tail, legs, arms, "BBBBBBBk...."), lower)

SIT = ["wwkkBBBBBBBk....", ".kk.KKKKKKKKK..."]
SITTING = [SCARF, "owkkbbbvvbk....."] + SIT
WAGGING = [SCARF, "wokkbbbvvbk.....", "wwokBBBBBBBk....", ".kk.KKKKKKKKK..."]
ARMS_UP = [".kbbbbvvvbbbk...", "owkkbbbvvbkk...."]

# Le nom et les images de chaque animation.
ANIMATIONS = [
    ("repos", [
        pose(HEAD, body(MID)), pose(HEAD, body(HIGH)),
        pose(HEAD, body(MID), 1), pose(HEAD, body(LOW), 1)]),
    ("clignement", [pose(CLOSED, body(MID))]),
    ("regard", [pose(HEAD, body(HIGH), turned=True)]),
    ("course", [
        run(FLY, ["...KDK....KDK...", "..KKK......KKK.."], FORWARD, 0),
        run(MID, ["....KDK..KDK....", "...KKK....KKK..."], FORWARD, 1),
        run(LOW, [".....KDKKDK.....", ".....KKKKKK....."], SIDE, 1),
        run(MID, ["....KDKKDK......", "...KKK.KKK......"], SIDE, 0),
        run(FLY, ["...KDK...KDK....", "..KKK.....KKK..."], SIDE, 0),
        run(HIGH, ["....KDK.KDK.....", "...KKK...KKK...."], SIDE, 1),
        run(MID, [".....KDDK.......", "......KKKK......"], FORWARD, 1),
        run(HIGH, ["....KDDKDK......", "....KKKKKK......"], FORWARD, 0)]),
    ("saut", [
        pose(HEAD, body(LOW, ["...KDK.KDK......", "..KKK.KKK......."], scarf=PAW_UP,
                        arms=["bbvvvbbbk...", "bbbvvbkk...."])),
        pose(HEAD, [SCARF, "owkkbbvvvbkbk...", "wwkobbvvvbkk....", ".kkkoooooooKDK..",
                    "..KDKk....kKKK..", "..KKK..........."])]),
    ("sommet", [
        pose(HEAD, body(FLY, ["...KDKkkKDK.....", "...KKK..KKK....."], FORWARD))]),
    ("chute", [
        pose(HEAD, ["wkttttttttkbk...", "wwkkbbvvvbbbk...", ".okkbbbvvbkk....", "..kkBBBBBBk.....",
                    "..KDKk..kKDK....", "..KKK....KKK...."]),
        pose(HEAD, ["wwtttttttttk....", "wokkbbvvvbbbbk..", ".okkbbbvvbkkk...", "..kkBBBBBBk.....",
                    "...KDK.kKDK.....", "...KKK..KKK....."])]),
    ("atterrissage", [
        pose(HEAD, [SCARF, "owkkbbbvvbbk....", "wwkkBBBBBBBk....", "..KKKK...KKKK..."]),
        pose(HEAD, body(LOW, ["...KDK..KDK.....", "...KKK..KKK....."]), 1)]),
    ("derapage", [
        pose(HEAD, [".tttttttttk.....", "okkbbvvvbk......", "owkbbbvvbkk.....", "wwkkBBBBBBBk....",
                    ".k..KDKkkKDK....", "....KKKK.KKKK..."], 0, -1),
        pose(HEAD, [".tttttttttkbk...", "wokbbvvvbbk.....", "wwkbbbvvbk......", ".kkkBBBBBBBk....",
                    "....KDKkkKDK....", "....KKKK.KKKK..."], 0, -1)]),
    ("nage", [
        pose(HEAD, [SCARF, "owkkbbvvvbbbbk..", "wwkobbbvvbkkk...", ".kkkBBBBBBk.....",
                    "..KDKk.KDK......", "..KKK..KKK......"]),
        pose(HEAD, [SCARF, ".okkbbvvvbbk....", "owokbbbvvbbbk...", "wwkkBBBBBBkk....",
                    ".k.KDK..KDK.....", "..KKK...KKK....."]),
        pose(HEAD, [SCARF, ".okkbbvvvbk.....", "owokbbbvvbbk....", "wwkkBBBBBBbk....",
                    ".k..KDKKDKk.....", "....KKKKKK......"]),
        pose(HEAD, [SCARF, "owkkbbvvvbk.....", "wwkobbbvvbk.....", ".kkkBBBBBBk.....",
                    "...KDK.kKDK.....", "...KKK..KKK....."])]),
    # Il brule, et agite les pattes.
    ("brule", [
        pose(SCARED, body(HIGH, ["..KDK.....KDK...", "..KKK.....KKK..."], FORWARD, "BBBBBBBk....")),
        pose(SCARED, ["kbkttttttttk....", ".kbbbbvvvbk.....", "owkkbbbvvbk.....", "wwkkBBBBBBk.....",
                      ".k...KDKKDK.....", ".....KKKKKK....."], 1),
        pose(SCARED, body(LOW, ["...KDK...KDK....", "..KKK.....KKK..."], scarf=PAW_UP)),
        pose(SCARED, [PAWS_UP] + ARMS_UP + ["wwkkBBBBBBk.....",
                      ".....KDDK.......", "......KKKK......"], 1)]),
    ("touche", [
        pose(HIT, [PAWS_UP] + ARMS_UP + ["wwkkBBBBBBk.....", ".kKDKk..kKDK....", "..KKK....KKK...."]),
        pose(HIT, [SCARF, "wokkbbvvvbbbbk..", "wwokbbbvvbkkk...", ".kkkBBBBBBk.....",
                   "...KDK.kKDK.....", "...KKK..KKK....."])]),
    ("victoire", [
        pose(HAPPY, [PAW_UP, ".okkbbvvvbbbk...", "owokbbbvvbkk....", "wwkkBBBBBBk.....",
                     ".k..KDK.KDK.....", "....KKK.KKK....."]),
        pose(HAPPY, [PAWS_UP] + ARMS_UP + ["wwkkBBBBBBk.....", "....KDK.KDK.....", "....KKK.KKK....."]),
        pose(HAPPY, ["kbkttttttttk....", ".kbbbbvvvbk.....", "owkkbbbvvbk.....", "wwkkBBBBBBBk....",
                     ".k.KDK...KDK....", "..KKK.....KKK..."], 1),
        pose(HAPPY, [PAWS_UP, "wkbbbbvvvbbbk...", "wokkbbbvvbkk....", ".kkkBBBBBBk.....",
                     "....KDK.KDK.....", "....KKK.KKK....."])]),
    ("assis", [pose(HEAD, SITTING), pose(HEAD, WAGGING)]),
    ("baille", [pose(YAWN, SITTING)]),
    ("sieste", [pose(CLOSED, SITTING), pose(CLOSED, SITTING, 1)]),
    # Accroche a un mur, une patte et un pied dessus.
    ("mur", [
        pose(HEAD, [PAW_UP, ".okkbbvvvbbbk...", "owokbbbvvbkk....", "wwkkBBBBBBBKDK..",
                    ".k..KDK...KKK...", "....KKK........."]),
        pose(HEAD, [PAW_UP, "wokkbbvvvbbbk...", "wwokbbbvvbkk....", ".kkkBBBBBBBKDK..",
                    "...KDK....KKK...", "...KKK.........."])]),
    ("dash", [
        pose(SWEPT, [SCARF, "wwokbbvvvbbbk...", "owkkbbbvvbkk....", ".kkkBBBBBBk.....",
                     ".KDKKDKkk.......", ".KKKKKK........."]),
        pose(SWEPT, [SCARF, "owkkbbvvvbbbk...", "wwokbbbvvbkk....", ".kkkBBBBBBk.....",
                     "KDKKDKkk........", "KKKKKK.........."])]),
    # L'attaque vers le bas : en boule, puis les pieds en avant.
    ("boule", [pose(CLOSED, [SCARF, "owkkbbbvvbbk....", "wwkkBBBBBBBk....", "..KKKK...KKKK..."], 1)]),
    ("pique", [
        pose(HEAD, [PAWS_UP, "wkbbbbvvvbbbk...", "wokkbbbvvbkk....", ".kkkBBBBBBk.....",
                    "....KDKKDK......", "....KKKKKK......"]),
        pose(HEAD, [PAWS_UP, "okbbbbvvvbbbk...", "wwkkbbbvvbkk....", ".wkkBBBBBBk.....",
                    "....KDKKDK......", "....KKKKKK......"])]),
]
POSES = [image for _, images in ANIMATIONS for image in images]
FIRST = {}
for _name, _images in ANIMATIONS:
    FIRST[_name] = sum(len(images) for name, images in ANIMATIONS[:len(FIRST)])

def layout(index):
    """Les 16 lignes de lettres d'une pose, puis le decalage (x, y) de sa tete
    par rapport au repos, et si elle est retournee."""
    head, body, lower, shift, turned = POSES[index]
    if turned:
        head = [row[::-1][1:] + "." for row in head]
    for row in head + body:
        assert len(row) == 16, (index, row, len(row))
    top = 16 - len(body)
    y = top - len(head) + lower
    rows = ["." * 16] * y + head[:top - y] + body
    if shift:
        moved = [(row + "." * 16)[-shift:16 - shift] for row in rows[:top]]
        rows = moved + rows[top:]
    return rows, (shift, y - 1, turned)

def draw(index):
    img = Image.new("RGBA", (16, 16))
    for y, row in enumerate(layout(index)[0]):
        for x, c in enumerate(row):
            img.putpixel((x, y), COLORS[c])
    return img

# --- Effets : cases de 16x24, calees comme les vetements (tete a y = 8) ---
W, H = 16, 24
YELLOW, FIRE, RED = (255, 230, 90, 255), (255, 150, 40, 255), (225, 60, 40, 255)

def flames(step):
    """Des langues de feu : hautes sur les cotes, basses devant lui pour
    qu'on le voie encore."""
    img = Image.new("RGBA", (W, H))
    for x in range(W):
        side = abs(x - 7.5) / 7.5
        wave = math.sin(x * 1.9 + step * 2.1) + math.sin(x * 0.9 - step * 2.1)
        height = 2 + 9 * side ** 3 + 1.6 * wave
        if x in (0, W - 1):
            height *= 0.5
        for i in range(max(int(height), 0)):
            level = i / height
            color = YELLOW if level < 0.35 else FIRE if level < 0.7 else RED
            img.putpixel((x, H - 1 - i), color)
    # Quelques etincelles.
    for x, y in [(1, 7), (14, 9), (12, 3), (3, 2)]:
        img.putpixel((x, y + (step * 2 + x) % 5), FIRE if x % 2 else YELLOW)
    return img

def dots(points, shape, color):
    img = Image.new("RGBA", (W, H))
    for x0, y0 in points:
        for y, row in enumerate(shape):
            for x, c in enumerate(row):
                if c != "." and 0 <= x0 + x < W and 0 <= y0 + y < H:
                    img.putpixel((x0 + x, y0 + y), color[c])
    return img

STAR = [".y.", "yhy", ".y."]
GOLD = {"y": (255, 205, 40, 255), "h": (255, 248, 200, 255)}
BUBBLE = [".cc.", "cwac", "caac", ".cc."]
WATER = {"c": (190, 235, 255, 255), "w": (255, 255, 255, 255), "a": (150, 215, 250, 120)}
SMALL = [".c.", "cac", ".c."]
Z, z = ["zzzz", "..z.", ".z..", "zzzz"], ["zzz", ".z.", "zzz"]
WHITE = {"z": (255, 255, 255, 255)}

def both(a, b):
    a.alpha_composite(b)
    return a

EFFECTS = [
    flames(0), flames(1), flames(2),
    dots([(1, 5), (7, 3), (12, 6)], STAR, GOLD), dots([(3, 3), (10, 3), (6, 6)], STAR, GOLD),
    both(dots([(12, 9)], SMALL, WATER), dots([(11, 3)], BUBBLE, WATER)),
    both(dots([(12, 6)], SMALL, WATER), dots([(12, 0)], BUBBLE, WATER)),
    dots([(12, 8)], z, WHITE),
    both(dots([(11, 7)], z, WHITE), dots([(12, 1)], Z, WHITE)),
]

if __name__ == "__main__":
    hero = Image.new("RGBA", (16 * len(POSES), 16))
    for i in range(len(POSES)):
        hero.paste(draw(i), (16 * i, 0))
    hero.save("assets/hero.png")
    # Marge transparente d'un pixel autour de chaque case.
    sheet = Image.new("RGBA", ((W + 2) * len(EFFECTS), H + 2))
    for i, image in enumerate(EFFECTS):
        sheet.paste(image, ((W + 2) * i + 1, 1))
    sheet.save("assets/effects.png")
    for name, first in FIRST.items():
        print(first, name)
