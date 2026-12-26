"""Dessine le renard (pip install pillow) : assets/hero.png, une image de
24x16 par pose, et assets/effects.png, ce qui l'entoure (flammes, bulles...).

Une pose est une tete, un corps, une queue et un bout d'echarpe qui flotte,
ecrits avec des lettres qui disent aussi de quelle partie il s'agit :
generate_outfits.py s'en sert pour habiller toutes les poses. L'ordre est celui
de `pose` et `effect` dans src/hero.rs. Apres un changement, relancer aussi
generate_outfits.py, generate_ui.py, generate_achievements.py et
generate_story.py."""
import math
from PIL import Image

ORANGE, DARK = (240, 130, 40, 255), (180, 80, 30, 255)
CREAM, INK, TEAL = (255, 248, 232, 255), (35, 25, 40, 255), (30, 165, 170, 255)
COLORS = {
    ".": (0, 0, 0, 0), "k": INK, "o": ORANGE, "d": DARK, "w": CREAM,
    "e": INK, "g": (255, 255, 255, 255),  # oeil et son reflet
    "p": (255, 150, 120, 255),  # joue
    "m": (225, 85, 95, 255),    # dans la bouche
    "t": TEAL,                  # echarpe
    "b": ORANGE, "B": ORANGE,   # corps, et le bas du corps
    "v": CREAM,                 # ventre
    "D": DARK, "K": INK,        # pieds
}
# La tete et le corps sont ecrits sur 16 colonnes ; il y en a SPARE de plus de
# chaque cote, pour la queue.
SPARE = 4
WIDTH = 16 + 2 * SPARE

EARS = ["....k.....k.....", "...kok...kok....", "...kodk.kodk....", "...koookoook....",
        "..koooooooook..."]
# Couchees par le vent, et l'une des deux qui fremit.
BACK = ["................", "..kk...kk.......", "..kook.kook.....", "...kodkokodk....",
        "..koooooooook..."]
TWITCH = ["..........k.....", "..kk.....kok....", "..kook..kodk....", "...kodkkoook....",
          "..koooooooook..."]
EYES, MUZZLE = ["..kooooogeookk..", "..koooooeeoowwk."], ["..kooppwwwwwwk..", "...kkwwwwwwkk..."]
SHUT = ["..kooooooookkk..", "..kooooeeeoowwk."]
HEAD, WINDY, ALERT = EARS + EYES + MUZZLE, BACK + EYES + MUZZLE, TWITCH + EYES + MUZZLE
CLOSED = EARS + SHUT + MUZZLE
DOZING = TWITCH + SHUT + MUZZLE
SCARED = BACK + ["..kooooggeookk..", "..koooogeeoowwk.", "..kooppwkkkwwk..", "...kkwwwkmkkk..."]
HIT = BACK + ["..koooeoeookkk..", "..kooooeooowwwk.", "..koooeoewwwwk..", "...kkwwwwkkkk..."]
HAPPY = EARS + ["..koooooeookkk..", "..kooooeoeowwwk.", "..kooppwwwkwwk..", "...kkwwkmmkkk..."]
YAWN = BACK + ["..kooooooookkk..", "..kooooeeeoowwk.", "..kooppwkkkkwk..", "...kkwwkmmmkk..."]
# Oreilles couchees par la vitesse.
SWEPT = ["................", "kkk.............", "kookkkkkkkk.....", ".kodooooooook...",
         "..koooooooook...", "..koooookkkkkk..", "..koooooeeoowwk."] + MUZZLE

# Les queues : les colonnes -4 a 4, et la hauteur de leur premiere ligne par
# rapport a l'echarpe. Leur contour est ajoute.
MID = 0, [".ww......", ".wwo.....", ".woooo...", "..ooooooo", "....ooo.."]
HIGH = -2, ["..ww.....", ".www.....", ".wwoo....", ".wooooo..", "..ooooooo", "....ooooo"]
HIGHER = -3, ["...ww....", "..www....", "..wwo....", ".wwooo...", "..ooooo..", "..ooooooo", "....ooooo"]
LOW = 1, [".....oo..", "..ooooooo", ".woooooo.", ".wwwoo..."]
STREAM = 1, ["...oooo..", ".wwoooooo", ".wwwooooo", "....ooo.."]
STREAM_UP = 0, [".ww......", ".wwwoo...", "..wooooo.", "...oooooo", "......ooo"]
STREAM_DOWN = 1, ["......oo.", "...oooooo", ".wwooooo.", ".wwwoo..."]
UP = -4, ["..w......", ".www.....", ".wwo.....", ".wwoo....", ".wooo....", "..oooo...", "..ooooooo", "....ooooo"]
UP_CURL = -4, ["...ww....", "..www....", "..wwo....", ".wwoo....", "..ooo....", "..oooo...", "...oooooo", "....ooooo"]
# Assis, elle est posee par terre.
REST = 0, [".ww......", ".wwooo...", "..ooooooo"]
FLAT = 1, ["...oooo..", ".wwoooooo"]
RAISED = -2, ["..ww.....", ".www.....", ".wwoo....", "..oooo...", "...oooooo"]

# Le bout de l'echarpe, sur les memes colonnes, sans contour ajoute.
HANG = 0, [".....t", "....tt"]
SWAY = 0, ["....tt", "....t."]
WAVE = [(0, ["...ttt", "..tt.."]), (-1, ["..tt..", "...ttt"]), (0, ["..tttt", "......"]), (0, ["...ttt", ".ttt.."])]
RISE = [(-2, ["...t..", "...tt.", "....tt"]), (-2, ["....t.", "...tt.", "....tt"])]

SCARF, LEAN = "..tttttttttk....", "...ttttttttk...."
PAW_UP, PAWS_UP = "..tttttttttkbk..", "kbkttttttttkbk.."
HIPS = "...kBBBBBBk....."
SIDE = ["...kbbvvvbk.....", "...kbbbvvbk....."]      # patte le long du corps
FORWARD = ["...kbbvvvbbbk...", "...kbbbvvbkk...."]   # devant
BEHIND = ["..kbbbvvvvk.....", ".kbbkbvvvbk....."]    # derriere
STAND = ["....KDK.KDK.....", "....KKK.KKK....."]

def body(legs=STAND, arms=SIDE, hips=HIPS, scarf=SCARF):
    return [scarf] + arms + [hips] + legs

def pose(head, body, tail, flap=HANG, lower=0, shift=0, turned=False):
    """`lower` : la tete rentre dans les epaules ; `shift` : elle avance ;
    `turned` : elle regarde derriere lui."""
    return head, body, tail, flap, lower, shift, turned

def run(tail, flap, legs, arms, lower, head=HEAD):
    return pose(head, body(legs, arms, "...kBBBBBBBk....", LEAN), tail, WAVE[flap], lower, 1)

SITTING = [SCARF, "...kbbbvvbk.....", "...kBBBBvBBk....", "...KKKKKKKKK...."]
SCRATCH = [[SCARF, "...kbbbvvbkBk...", "...kBBBBBBBDk...", "...KKKKKKKKK...."],
           ["..tttttttttkBk..", "...kbbbvvbkDk...", "...kBBBBBBBk....", "...KKKKKKKK....."]]
ARMS_UP = [".kbbbbvvvbbbk...", "..kkbbbvvbkk...."]
CROUCH = [SCARF, "...kbbbvvbbk....", "...kBBBBBBBk....", "..KKKK...KKKK..."]

# Le nom et les images de chaque animation.
ANIMATIONS = [
    # Il respire, sa queue se balance.
    ("repos", [
        pose(HEAD, body(), MID), pose(HEAD, body(), HIGH, SWAY), pose(HEAD, body(), HIGHER, SWAY),
        pose(HEAD, body(), HIGH, HANG, 1), pose(HEAD, body(), MID, HANG, 1), pose(HEAD, body(), LOW, SWAY, 1)]),
    ("clignement", [pose(CLOSED, body(), MID)]),
    ("regard", [pose(HEAD, body(), HIGH, turned=True), pose(ALERT, body(), HIGHER, SWAY, turned=True)]),
    ("course", [
        run(STREAM, 0, ["...KDK....KDK...", "..KKK......KKK.."], FORWARD, 0, WINDY),
        run(STREAM_DOWN, 1, ["....KDK..KDK....", "...KKK....KKK..."], FORWARD, 1),
        run(STREAM_DOWN, 2, [".....KDKKDK.....", ".....KKKKKK....."], SIDE, 1),
        run(STREAM, 3, ["....KDKKDK......", "...KKK.KKK......"], BEHIND, 0),
        run(STREAM_UP, 0, ["...KDK...KDK....", "..KKK.....KKK..."], BEHIND, 0, WINDY),
        run(STREAM_UP, 1, ["....KDK.KDK.....", "...KKK...KKK...."], SIDE, 1),
        run(STREAM, 2, [".....KDDK.......", "......KKKK......"], SIDE, 1),
        run(STREAM_DOWN, 3, ["....KDDKDK......", "....KKKKKK......"], FORWARD, 0)]),
    ("saut", [
        pose(WINDY, body(["...KDK.KDK......", "..KKK.KKK......."], ["...kbbvvvbbbk...", "...kbbbvvbkk...."],
                         scarf=PAW_UP), LOW, HANG),
        pose(HEAD, [SCARF, "...kbbvvvbkbk...", "...kbbvvvbkk....", "...kBBBBBBBKDK..",
                    "..KDKk....kKKK..", "..KKK..........."], STREAM_DOWN, HANG)]),
    ("sommet", [
        pose(HEAD, body(["...KDKkkKDK.....", "...KKK..KKK....."], FORWARD), STREAM, WAVE[0]),
        pose(HEAD, body(["...KDKkkKDK.....", "...KKK..KKK....."], FORWARD), STREAM_UP, WAVE[1])]),
    ("chute", [
        pose(WINDY, ["..tttttttttkbk..", ".kbbbbvvvbbbk...", "..kkbbbvvbkk....", "...kBBBBBBk.....",
                     "..KDKk..kKDK....", "..KKK....KKK...."], UP, RISE[0]),
        pose(ALERT, [PAWS_UP, ".kbbbbvvvbbbk...", "..kkbbbvvbkk....", "...kBBBBBBk.....",
                     "...KDK.kKDK.....", "...KKK..KKK....."], UP_CURL, RISE[1])]),
    ("atterrissage", [
        pose(CLOSED, CROUCH, RAISED, RISE[0]),
        pose(HEAD, body(["...KDK..KDK.....", "...KKK..KKK....."]), HIGH, SWAY, 1)]),
    ("derapage", [
        pose(HEAD, [".tttttttttk.....", "..kbbvvvbk......", "...kbbbvvbkk....", "...kBBBBBBBk....",
                    "....KDKkkKDK....", "....KKKK.KKKK..."], HIGH, HANG, 0, -1),
        pose(ALERT, [".tttttttttkbk...", "..kbbvvvbbk.....", "...kbbbvvbk.....", "...kBBBBBBBk....",
                     "....KDKkkKDK....", "....KKKK.KKKK..."], HIGHER, SWAY, 0, -1)]),
    ("nage", [
        pose(HEAD, [SCARF, "...kbbvvvbbbbk..", "...kbbbvvbkkk...", "...kBBBBBBk.....",
                    "..KDKk.KDK......", "..KKK..KKK......"], STREAM_UP, WAVE[0]),
        pose(HEAD, [SCARF, "...kbbvvvbbk....", "...kbbbvvbbbk...", "...kBBBBBBkk....",
                    "...KDK..KDK.....", "..KKK...KKK....."], STREAM, WAVE[1]),
        pose(HEAD, [SCARF, "...kbbvvvbk.....", "...kbbbvvbbk....", "...kBBBBBBbk....",
                    "....KDKKDKk.....", "....KKKKKK......"], STREAM_DOWN, WAVE[2]),
        pose(HEAD, [SCARF, "..kbbbvvvbk.....", "...kbbbvvbk.....", "...kBBBBBBk.....",
                    "...KDK.kKDK.....", "...KKK..KKK....."], STREAM, WAVE[3])]),
    # Il brule, et agite les pattes.
    ("brule", [
        pose(SCARED, body(["..KDK.....KDK...", "..KKK.....KKK..."], FORWARD), HIGHER, RISE[0]),
        pose(SCARED, ["kbkttttttttk....", ".kbbbbvvvbk.....", "..kkbbbvvbk.....", "...kBBBBBBk.....",
                      ".....KDKKDK.....", ".....KKKKKK....."], UP, RISE[1], 1),
        pose(SCARED, body(["...KDK...KDK....", "..KKK.....KKK..."], scarf=PAW_UP), HIGHER, RISE[0]),
        pose(SCARED, [PAWS_UP] + ARMS_UP + [HIPS, ".....KDDK.......", "......KKKK......"], UP_CURL, RISE[1], 1)]),
    ("touche", [
        pose(HIT, [PAWS_UP] + ARMS_UP + [HIPS, "..KDKk..kKDK....", "..KKK....KKK...."], UP, RISE[0]),
        pose(HIT, [SCARF, "...kbbvvvbbbbk..", "...kbbbvvbkkk...", HIPS,
                   "...KDK.kKDK.....", "...KKK..KKK....."], HIGH, RISE[1])]),
    ("victoire", [
        pose(HAPPY, body(["....KDK.KDK.....", "....KKK.KKK....."], FORWARD, scarf=PAW_UP), LOW, HANG),
        pose(HAPPY, [PAWS_UP] + ARMS_UP + [HIPS] + STAND, HIGH, SWAY),
        pose(HAPPY, ["kbkttttttttk....", ".kbbbbvvvbk.....", "..kkbbbvvbk.....", "...kBBBBBBBk....",
                     "...KDK...KDK....", "..KKK.....KKK..."], HIGHER, RISE[0], 1),
        pose(HAPPY, [PAWS_UP] + ARMS_UP + [HIPS] + STAND, HIGH, SWAY)]),
    ("assis", [pose(HEAD, SITTING, REST), pose(HEAD, SITTING, RAISED, SWAY),
               pose(HEAD, SITTING, REST), pose(ALERT, SITTING, FLAT)]),
    ("baille", [pose(CLOSED, SITTING, FLAT), pose(YAWN, SITTING, REST, SWAY)]),
    ("sieste", [pose(CLOSED, SITTING, FLAT), pose(CLOSED, SITTING, FLAT, HANG, 1),
                pose(CLOSED, SITTING, REST, HANG, 1), pose(DOZING, SITTING, FLAT)]),
    # Accroche a un mur, une patte et un pied dessus.
    ("mur", [
        pose(HEAD, [PAW_UP, "...kbbvvvbbbk...", "...kbbbvvbkk....", "...kBBBBBBBKDK..",
                    "....KDK...KKK...", "....KKK........."], HIGHER, RISE[0]),
        pose(HEAD, [PAW_UP, "...kbbvvvbbbk...", "...kbbbvvbkk....", "...kBBBBBBBKDK..",
                    "...KDK....KKK...", "...KKK.........."], UP, RISE[1])]),
    ("dash", [
        pose(SWEPT, [SCARF, "...kbbvvvbbbk...", "...kbbbvvbkk....", "...kBBBBBBk.....",
                     ".KDKKDKkk.......", ".KKKKKK........."], STREAM, WAVE[2]),
        pose(SWEPT, [SCARF, "...kbbvvvbbbk...", "...kbbbvvbkk....", "...kBBBBBBk.....",
                     "KDKKDKkk........", "KKKKKK.........."], STREAM_UP, WAVE[0])]),
    # L'attaque vers le bas : en boule, puis les pieds en avant.
    ("boule", [pose(CLOSED, CROUCH, RAISED, SWAY, 1)]),
    ("pique", [
        pose(WINDY, [PAWS_UP, "..kbbbvvvbbbk...", "...kbbbvvbkk....", HIPS,
                     "....KDKKDK......", "....KKKKKK......"], UP, RISE[0]),
        pose(WINDY, [PAWS_UP, "..kbbbvvvbbbk...", "...kbbbvvbkk....", HIPS,
                     "....KDKKDK......", "....KKKKKK......"], UP_CURL, RISE[1])]),
    # Il se gratte sous le menton, tout content.
    ("gratte", [pose(CLOSED, SCRATCH[0], FLAT), pose(DOZING, SCRATCH[1], REST, SWAY),
                pose(CLOSED, SCRATCH[0], REST), pose(DOZING, SCRATCH[1], FLAT, SWAY)]),
]
POSES = [image for _, images in ANIMATIONS for image in images]
FIRST = {}
for _name, _images in ANIMATIONS:
    FIRST[_name] = sum(len(images) for name, images in ANIMATIONS[:len(FIRST)])

def layout(index):
    """Les 16 lignes de WIDTH lettres d'une pose, puis le decalage (x, y) de sa
    tete par rapport au repos, si elle est retournee, et les pixels de la queue."""
    head, body, tail, flap, lower, shift, turned = POSES[index]
    if turned:
        head = [row[::-1][1:] + "." for row in head]
    for row in head + body:
        assert len(row) == 16, (index, row, len(row))
    top = 16 - len(body)
    y = top - len(head) + lower
    grid = [["."] * WIDTH for _ in range(16)]
    def put(rows, x0, y0):
        for j, row in enumerate(rows):
            for i, c in enumerate(row):
                if c != ".":
                    assert 0 <= x0 + i < WIDTH and 0 <= y0 + j < 16, (index, x0 + i, y0 + j)
                    grid[y0 + j][x0 + i] = c
    put(tail[1], 0, top + tail[0])
    full = {(i, j) for j in range(16) for i in range(WIDTH) if grid[j][i] != "."}
    line = {(i + a, j + b) for i, j in full for a, b in ((1, 0), (-1, 0), (0, 1), (0, -1))} - full
    line = {(i, j) for i, j in line if 0 <= i < WIDTH and 0 <= j < 16}
    for i, j in line:
        grid[j][i] = "k"
    put(flap[1], 0, top + flap[0])
    before = [row[:] for row in grid]
    put(body, SPARE, top)
    put(head[:top - y], SPARE + shift, y)
    behind = {(i, j) for i, j in full | line if grid[j][i] == before[j][i] != "t"}
    return ["".join(row) for row in grid], (shift, y - 1, turned), behind

def tone(rows, x, y):
    """1 : le haut d'un volume, en pleine lumiere ; -1 : son bas, son dos, ou
    l'ombre de l'echarpe ; 0 entre les deux."""
    at = lambda i, j: rows[j][i] if 0 <= i < len(rows[0]) and 0 <= j < len(rows) else "."
    empty = ".kK"
    if at(x, y - 1) in empty:
        return 1
    if at(x, y + 1) in empty or at(x - 1, y) in empty or (at(x, y - 1), at(x, y)) == ("t", "v"):
        return -1
    return 0

def lit(color, level):
    """La couleur, plus chaude au soleil et plus violette a l'ombre."""
    if level == 0:
        return color
    other, part = ((255, 245, 190), 0.3) if level > 0 else ((80, 35, 85), 0.22)
    return tuple(round(a + (b - a) * part) for a, b in zip(color[:3], other)) + (255,)

def draw(index):
    img = Image.new("RGBA", (WIDTH, 16))
    rows = layout(index)[0]
    for y, row in enumerate(rows):
        for x, c in enumerate(row):
            soft = c in "odwtbBv"
            img.putpixel((x, y), lit(COLORS[c], tone(rows, x, y)) if soft else COLORS[c])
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
    hero = Image.new("RGBA", (WIDTH * len(POSES), 16))
    for i in range(len(POSES)):
        hero.paste(draw(i), (WIDTH * i, 0))
    hero.save("assets/hero.png")
    # Marge transparente d'un pixel autour de chaque case.
    sheet = Image.new("RGBA", ((W + 2) * len(EFFECTS), H + 2))
    for i, image in enumerate(EFFECTS):
        sheet.paste(image, ((W + 2) * i + 1, 1))
    sheet.save("assets/effects.png")
    for name, first in FIRST.items():
        print(first, name)
