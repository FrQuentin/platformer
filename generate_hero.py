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

SCARF = "..tttttttttk...."
BODY = [SCARF, ".okkbbvvvbk.....", "owokbbbvvbk....."]
UP = ["..tttttttttk....", "wwkkbbvvvbkbk...", "owkkbbbvvbbkk..."]  # patte levee

def pose(head, body, lower=0, shift=0):
    """`lower` : la tete rentre dans les epaules ; `shift` : elle recule."""
    return head, body, lower, shift

POSES = [
    # 0 : repos, clignement
    pose(HEAD, BODY + ["wwkkBBBBBBk.....", ".k..KDK.KDK.....", "....KKK.KKK....."]),
    pose(CLOSED, BODY + ["wwkkBBBBBBk.....", ".k..KDK.KDK.....", "....KKK.KKK....."]),
    # 2 : course
    pose(HEAD, BODY + ["wwkkBBBBBBBk....", ".k.KDK....KDK...", "..KKK......KKK.."]),
    pose(HEAD, BODY + ["wwkkBBBBBBBk....", ".k...KDKKDK.....", ".....KKKKKK....."], 1),
    pose(HEAD, BODY + ["wwkkBBBBBBBk....", ".k..KDK..KDK....", "...KKK....KKK..."]),
    pose(HEAD, BODY + ["wwkkBBBBBBBk....", ".k....KDDK......", "......KKKK......"], 1),
    # 6 : saut, chute
    pose(HEAD, [SCARF, "owkkbbvvvbkbk...", "wwkobbvvvbkk....", ".kkkoooooooKDK..",
                "..KDKk....kKKK..", "..KKK..........."]),
    pose(HEAD, ["wkttttttttkbk...", "wwkkbbvvvbbbk...", ".okkbbbvvbkk....", "..kkBBBBBBk.....",
                "..KDKk..kKDK....", "..KKK....KKK...."]),
    # 8 : atterrissage, derapage
    pose(HEAD, [SCARF, "owkkbbbvvbbk....", "wwkkBBBBBBBk....", "..KKKK...KKKK..."]),
    pose(HEAD, [".tttttttttk.....", "okkbbvvvbk......", "owkbbbvvbkk.....", "wwkkBBBBBBBk....",
                ".k..KDKkkKDK....", "....KKKK.KKKK..."], 0, -1),
    # 10 : nage
    pose(HEAD, [SCARF, "owkkbbvvvbbbbk..", "wwkobbbvvbkkk...", ".kkkBBBBBBk.....",
                "..KDKk.KDK......", "..KKK..KKK......"]),
    pose(HEAD, [SCARF, ".okkbbvvvbbk....", "owokbbbvvbbbk...", "wwkkBBBBBBkk....",
                ".k.KDK..KDK.....", "..KKK...KKK....."]),
    pose(HEAD, [SCARF, ".okkbbvvvbk.....", "owokbbbvvbbk....", "wwkkBBBBBBbk....",
                ".k..KDKKDKk.....", "....KKKKKK......"]),
    pose(HEAD, [SCARF, "owkkbbvvvbk.....", "wwkobbbvvbk.....", ".kkkBBBBBBk.....",
                "...KDK.kKDK.....", "...KKK..KKK....."]),
    # 14 : il brule, et agite les pattes
    pose(SCARED, UP + [".kkkBBBBBBBk....", "..KDK.....KDK...", "..KKK.....KKK..."]),
    pose(SCARED, ["kbkttttttttk....", ".kbbbbvvvbk.....", "owkkbbbvvbk.....", "wwkkBBBBBBk.....",
                  ".k...KDKKDK.....", ".....KKKKKK....."]),
    # 16 : touche
    pose(HIT, ["kbkttttttttkbk..", ".kbbbbvvvbbbk...", "owkkbbbvvbkk....", "wwkkBBBBBBk.....",
               ".kKDKk..kKDK....", "..KKK....KKK...."]),
    # 17 : victoire
    pose(HAPPY, ["..tttttttttkbk..", ".okkbbvvvbbbk...", "owokbbbvvbkk....", "wwkkBBBBBBk.....",
                 ".k..KDK.KDK.....", "....KKK.KKK....."]),
    pose(HAPPY, ["kbkttttttttk....", ".kbbbbvvvbk.....", "owkkbbbvvbk.....", "wwkkBBBBBBBk....",
                 ".k.KDK...KDK....", "..KKK.....KKK..."], 1),
    # 19 : sieste, assis
    pose(CLOSED, [SCARF, "owkkbbbvvbk.....", "wwkkBBBBBBBk....", ".kk.KKKKKKKKK..."]),
    pose(CLOSED, [SCARF, "owkkbbbvvbk.....", "wwkkBBBBBBBk....", ".kk.KKKKKKKKK..."], 1),
    # 21 : accroche a un mur, une patte et un pied dessus
    pose(HEAD, ["..tttttttttkbk..", ".okkbbvvvbbbk...", "owokbbbvvbkk....", "wwkkBBBBBBBKDK..",
                ".k..KDK...KKK...", "....KKK........."]),
]

def layout(index):
    """Les 16 lignes de lettres d'une pose, et le decalage (x, y) de sa tete
    par rapport au repos."""
    head, body, lower, shift = POSES[index]
    for row in head + body:
        assert len(row) == 16, (index, row, len(row))
    top = 16 - len(body)
    y = top - len(head) + lower
    rows = ["." * 16] * y + head[:top - y] + body
    if shift:
        moved = [(row + "." * 16)[-shift:16 - shift] for row in rows[:top]]
        rows = moved + rows[top:]
    return rows, (shift, y - 1)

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
