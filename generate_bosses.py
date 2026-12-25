"""Dessine les boss (pip install pillow) :
- assets/bosses.png : une ligne par boss, tourne vers la gauche, et 12 images
  de 48x48 par ligne (voir POSES) ;
- assets/boss_shots.png : leurs tirs, l'etoile, la grille et l'eclair, en 16x16.
L'ordre est celui de src/boss.rs."""
import math
from PIL import Image, ImageDraw

N = 48
INK = (35, 25, 40, 255)
WHITE = (255, 255, 255, 255)

def rgb(text):
    return tuple(int(text[i:i + 2], 16) for i in (0, 2, 4)) + (255,)

def outlined(img):
    """Ajoute un contour d'encre autour du dessin."""
    out = img.copy()
    w, h = img.size
    for x in range(w):
        for y in range(h):
            if img.getpixel((x, y))[3]:
                continue
            around = ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1))
            if any(0 <= a < w and 0 <= b < h and img.getpixel((a, b))[3] for a, b in around):
                out.putpixel((x, y), INK)
    return out

def canvas(size=N):
    img = Image.new("RGBA", (size, size))
    return img, ImageDraw.Draw(img)

def img_is_dark(d, x, y):
    return sum(d._image.getpixel((x, y))[:3]) < 350

def eye(d, x, y, mood, color=WHITE, pupil=INK, size=5):
    """Un oeil fache ; une croix quand il est sonne ; plisse sur un coup."""
    ink = WHITE if mood in ("sonne", "touche") and img_is_dark(d, x, y) else INK
    if mood == "sonne":
        for i in range(size):
            d.point([(x + i, y + i), (x + size - 1 - i, y + i)], ink)
        return
    if mood == "touche":  # ">"
        for i in range(size):
            d.point((x + size - 1 - abs(size // 2 - i) * 2, y + i), ink)
            d.point((x + size - 2 - abs(size // 2 - i) * 2, y + i), ink)
        return
    d.rectangle((x, y, x + size - 1, y + size - 1), color)
    d.rectangle((x + 1, y + 2, x + 2, y + size - 1), pupil)
    d.line((x - 1, y - 1, x + size - 1, y + 1), INK)  # sourcil

class Pose:
    """step : les pattes ; down : le corps qui descend ; t : pour ce qui bat ou
    ondule (ailes, queues, plume)."""
    def __init__(self, name, step, down, t, mood="calme"):
        self.name, self.step, self.down, self.t, self.mood = name, step, down, t, mood
        self.angry = mood == "fache"

# Meme ordre que `pose` dans src/boss.rs.
POSES = [
    Pose("marche", 0, 0, 0), Pose("marche", 2, 1, 1), Pose("marche", 0, 0, 2), Pose("marche", -2, 1, 3),
    Pose("elan", 1, 2, 0, "fache"), Pose("elan", 1, 3, 1, "fache"),
    Pose("attaque", 3, 1, 1, "fache"), Pose("attaque", -3, 0, 3, "fache"),
    Pose("sonne", 0, 4, 2, "sonne"), Pose("sonne", 0, 5, 3, "sonne"),
    Pose("touche", -1, 2, 0, "touche"),
    Pose("cri", 0, 0, 1, "fache"),
]

def crown(d, x, y, w=11):
    gold, dark = rgb("ffcd28"), rgb("c88c14")
    d.rectangle((x, y + 4, x + w - 1, y + 7), gold)
    for i in (0, w // 2, w - 1):
        d.line((x + i, y, x + i, y + 4), gold)
    for i in (1, w // 2 - 1, w // 2 + 1, w - 2):
        d.line((x + i, y + 2, x + i, y + 4), gold)
    d.line((x, y + 7, x + w - 1, y + 7), dark)
    d.point([(x + w // 2, y + 5), (x + 2, y + 5), (x + w - 3, y + 5)], rgb("dc323c"))

def scarab(p):
    img, d = canvas()
    shell, light, dark = rgb("1e9696"), rgb("5ad7c3"), rgb("126070")
    gold, skin = rgb("ffcd28"), rgb("3c3250")
    b = min(p.down, 3)
    for i, x in enumerate((15, 25, 35)):  # pattes
        s = p.step if i % 2 else -p.step
        d.line((x, 37 + b // 2, x - 3 + s, 43), skin, 3)
        d.line((x - 3 + s, 43, x - 5 + s, 46), skin, 2)
    if p.name == "cri":  # il ouvre sa carapace et deploie ses ailes
        d.ellipse((24, 2, 47, 20), (215, 240, 255, 235))
        d.ellipse((13, 0, 32, 16), (215, 240, 255, 235))
        d.pieslice((13, 18, 44, 58), 180, 360, skin)
        d.pieslice((2, 12, 34, 52), 180, 270, shell)
        d.pieslice((14, 14, 46, 54), 280, 360, dark)
    else:
        d.pieslice((9, 12 + b, 46, 62 + b), 180, 360, shell)  # carapace
        d.pieslice((9, 12 + b, 46, 62 + b), 290, 360, dark)
        d.arc((13, 15 + b, 41, 58 + b), 195, 265, light, 2)
        d.line((29, 13 + b, 33, 36), dark)
        d.ellipse((24, 20 + b, 30, 26 + b), gold)  # le soleil sur son dos
        rays = [(27, 17), (27, 29), (21, 23), (33, 23)] if p.t % 2 == 0 else [(23, 19), (31, 19), (23, 27), (31, 27)]
        d.point([(x, y + b) for x, y in rays], gold)
    d.rectangle((10, 35, 45, 39), gold)
    d.line((10, 39, 45, 39), rgb("c88c14"))
    drop = {"elan": 4, "attaque": 5, "sonne": 2 + p.down // 2, "touche": -1, "cri": -4}.get(p.name, p.down)
    push = {"elan": 3, "attaque": -1, "touche": 3}.get(p.name, 0)  # la tete recule, puis pointe
    x, y = 2 + push, 21 + drop
    d.ellipse((x, y, x + 16, y + 18), skin)  # tete
    horn = rgb("fff0c8")
    tip = [(1, -4), (4, -10)] if p.name != "attaque" else [(-2, 0), (-2, -6)]
    d.line((x + 3, y + 3, x - 1 + tip[0][0], y - 1 + tip[0][1]), horn, 2)
    d.line((x - 1 + tip[0][0], y - 1 + tip[0][1], x - 2 + tip[1][0], y + tip[1][1]), horn, 2)
    eye(d, x + 3, y + 6, p.mood, rgb("ff5a3c") if p.angry else WHITE)
    if p.name in ("cri", "touche"):
        d.rectangle((x + 1, y + 13, x + 7, y + 16), rgb("8c1e28"))
        d.line((x + 1, y + 13, x + 7, y + 13), WHITE)
    else:
        d.line((x + 1, y + 15, x + 7, y + 15), gold)
    crown(d, x + 6, y - 7 + (1 if p.t == 1 else 0))
    return outlined(img)

def queen(p):
    img, d = canvas()
    yellow, dark, black = rgb("ffc828"), rgb("e18c14"), rgb("372846")
    wing = (215, 240, 255, 235)
    up = {"sonne": 13 + p.t % 2 * 2, "touche": 11}.get(p.name, [0, 5, 10, 5][p.t])
    d.ellipse((25, 1 + up, 45, 17 + up // 2), wing)
    d.ellipse((29, 10 + up, 47, 22 + up // 2), wing)
    d.line((28, 14 + up // 2, 41, 7 + up), rgb("96c8e6"))
    # L'abdomen se balance, et se replie dard en avant pour piquer.
    sway = {"elan": 3, "attaque": -3, "cri": -5, "touche": 3}.get(p.name, [0, 1, 0, -1][p.t])
    d.ellipse((17 + sway // 2, 18, 41 + sway // 2, 41), yellow)
    for x in (23, 30, 37):
        for dx in range(3):
            for y in range(18, 42):
                if img.getpixel((x + dx, y)) == yellow:
                    img.putpixel((x + dx, y), black)
    d.arc((17 + sway // 2, 18, 41 + sway // 2, 41), 30, 140, dark, 2)
    long = 3 if p.name in ("attaque", "cri") else 0
    d.polygon([(26 + sway, 39), (32 + sway, 39), (28 + sway * 2, 44 + long)], rgb("dce6f0"))  # dard
    d.ellipse((13, 21, 24, 34), rgb("fff0b4"))  # col de fourrure
    b = {"sonne": p.down - 1, "touche": -2, "elan": 2}.get(p.name, p.t % 2)
    d.ellipse((3, 14 + b, 21, 32 + b), yellow)
    d.arc((3, 14 + b, 21, 32 + b), 40, 140, dark, 2)
    bend = -2 if p.t % 2 else 0
    d.line((8, 14 + b, 3 + bend // 2, 7 + b), black)
    d.point((2 + bend // 2, 6 + b), black)
    eye(d, 6, 20 + b, p.mood, rgb("ff5a3c") if p.angry else WHITE)
    if p.name in ("cri", "touche"):
        d.ellipse((6, 27 + b, 11, 31 + b), INK)
        d.point([(8, 30 + b), (9, 30 + b)], rgb("dc323c"))
    elif p.angry:
        d.rectangle((7, 28 + b, 11, 29 + b), INK)
    else:
        d.line((7, 28 + b, 11, 28 + b), INK)
    d.point((14, 27 + b), rgb("ff8c8c"))
    crown(d, 8 + (3 if p.name == "sonne" else 0), 6 + b)
    for i, x in enumerate((16, 20)):  # petites pattes
        s = (p.t % 2) * (1 if i else -1)
        d.line((x, 34, x - 3 + s, 39), black)
    return outlined(img)

def jelly(p):
    img, d = canvas()
    pink, light, dark = rgb("ff78b4"), rgb("ffc3e1"), rgb("d23c82")
    # Il s'ecrase et s'etire : (haut, demi-largeur).
    top, half = [(12, 19), (15, 20), (13, 19), (10, 18), (19, 21), (22, 22),
                 (9, 17), (11, 18), (23, 22), (21, 21), (18, 23), (9, 18)][POSES.index(p)]
    lean = {"attaque": -1, "sonne": [2, -2][p.t % 2], "touche": 3}.get(p.name, [0, 1, 0, -1][p.t])
    def x(value, y):
        """Le haut penche, le bas reste colle au sol."""
        return value + round(lean * (46 - y) / 30)
    d.pieslice((24 - half, top, 23 + half, 92 - top), 180, 360, pink)
    d.pieslice((24 - half, top, 23 + half, 92 - top), 300, 360, dark)
    d.pieslice((24 - half, top, 19 + half, 86 - top), 180, 360, pink)
    d.rectangle((24 - half, 44, 23 + half, 46), dark)
    for i, a in enumerate(range(24 - half, 20 + half, 6)):  # il degouline
        d.rectangle((a, 43, a + 2, 45 + (i + p.t) % 2), pink)
    d.arc((24 - half + 4, top + 4, 20 + half, 90 - top), 190, 250, light, 3)
    float_ = [0, -1, -2, -1][p.t]
    for a, y, c in ((34, 34, "5ac8ff"), (30, 40, "ffe15a"), (12, 39, "8ce66e"), (37, 40, "b478ff")):
        y = max(y + (float_ if a % 4 else -float_), top + 12)
        d.ellipse((a, y, a + 3, y + 3), rgb(c))  # bonbons avales
    cream = rgb("fff8f0")
    c = x(0, top)
    d.ellipse((13 + c, top - 3, 35 + c, top + 6), cream)
    d.ellipse((17 + c, top - 6, 30 + c, top + 3), cream)
    d.arc((13 + c, top - 3, 35 + c, top + 6), 20, 160, rgb("e1c8d2"))
    jump = {"touche": 4, "attaque": 0}.get(p.name, 1 if p.t == 2 else 0)
    d.ellipse((21 + c * 2, top - 8 - jump, 27 + c * 2, top - 2 - jump), rgb("dc323c"))  # cerise
    d.point((23 + c * 2, top - 6 - jump), WHITE)
    y = top + (8 if top > 17 else 12)
    c = x(0, y)
    eye(d, 11 + c, y, p.mood, size=6)
    eye(d, 22 + c, y, p.mood, size=6)
    if p.name in ("attaque", "cri", "touche"):
        d.ellipse((14 + c, y + 8, 23 + c, y + (16 if p.name == "cri" else 14)), INK)
        d.rectangle((17 + c, y + 12, 20 + c, y + 13), rgb("dc323c"))
    elif p.name == "sonne":
        d.line([(14 + c, y + 9), (17 + c, y + 8), (20 + c, y + 10), (23 + c, y + 9)], INK, 2)
    else:
        d.line((14 + c, y + 9, 23 + c, y + 9), INK, 2)
    return outlined(img)

def kuro(p):
    img, d = canvas()
    fur, light, dark = rgb("413a5a"), rgb("6e6496"), rgb("282337")
    violet, glow, mask = rgb("a03cff"), rgb("e1aaff"), rgb("f5ebff")
    down = min(p.down, 5)
    # Cinq queues au bout en feu violet : en eventail, couchees ou tombantes.
    spread, base = {"attaque": (11, -6), "sonne": (15, -28), "touche": (30, 14), "cri": (29, 14), "elan": (27, 6)}.get(p.name, (24, 6))
    for i in range(5):
        wag = math.sin(p.t * math.pi / 2 + i * 1.1) * 6
        for r in range(4, 21):
            angle = math.radians(base + spread * i + wag * r / 20)
            x, y = 31 + math.cos(angle) * r * 0.8, 33 - math.sin(angle) * r + down / 2
            s = 2.6 if r < 13 else 3.4 - (r - 13) * 0.35
            hot = 13 if p.angry else 14
            color = (light if i % 2 else fur) if r < hot else violet if r < hot + 4 else glow
            d.ellipse((x - s, y - s, x + s, y + s), color)
    d.ellipse((16, 27 + down, 38, 42), fur)  # corps
    d.ellipse((15, 29 + down, 25, 40), light)
    for x, s in ((18, -p.step), (23, p.step), (30, -p.step), (34, p.step)):
        d.line((x, 39, x + s, 44), fur, 4)
        d.rectangle((x + s - 2, 44, x + s + 1, 46), dark)
    y = 9 + down + (2 if p.name == "elan" else 0)
    ear = 5 if p.name in ("attaque", "touche", "sonne") else 0  # oreilles couchees
    d.polygon([(9, y + 8), (9 + ear, y - 8 + ear), (17, y + 3)], fur)
    d.polygon([(18, y + 3), (26 + ear // 2, y - 8 + ear), (27, y + 8)], fur)
    d.polygon([(11, y + 5), (11 + ear, y - 3 + ear // 2), (15, y + 3)], violet)
    d.polygon([(21, y + 3), (25 + ear // 2, y - 3 + ear // 2), (25, y + 5)], violet)
    d.ellipse((7, y, 28, y + 19), fur)
    d.polygon([(9, y + 9), (0, y + 15), (3, y + 18), (18, y + 18)], fur)
    d.polygon([(3, y + 17), (13, y + 13), (20, y + 18), (8, y + 19)], light)
    d.rectangle((0, y + 14, 2, y + 15), INK)  # truffe
    d.line((14, y + 1, 14, y + 6), mask)  # marques blanches
    d.line((18, y + 1, 18, y + 5), mask)
    d.line((22, y + 12, 26, y + 11), mask)
    d.line((21, y + 15, 25, y + 15), mask)
    eye(d, 10, y + 8, p.mood, rgb("ff3c3c"), rgb("ffe65a"), 4)
    eye(d, 18, y + 8, p.mood, rgb("ff3c3c"), rgb("ffe65a"), 4)
    if p.name == "cri":  # la gueule ouverte, pleine de feu
        d.polygon([(2, y + 17), (15, y + 17), (12, y + 24), (6, y + 24)], INK)
        d.ellipse((4, y + 18, 12, y + 23), violet)
        d.ellipse((6, y + 19, 10, y + 22), glow)
        d.point([(4, y + 18), (13, y + 18)], WHITE)
    elif p.name in ("attaque", "elan"):
        d.line((5, y + 17, 13, y + 17), WHITE)
    elif p.name == "sonne":
        d.rectangle((6, y + 18, 9, y + 21), rgb("ff8cb4"))  # langue pendante
    return outlined(img)

def captain(p):
    """Un morse pirate : tricorne, defenses, canon a la main et crochet."""
    img, d = canvas()
    skin, light, dark = rgb("a5786e"), rgb("d2aa96"), rgb("73504f")
    coat, shade, gold = rgb("be2d37"), rgb("82192d"), rgb("ffcd28")
    hat, iron, shine = rgb("2d2846"), rgb("4b5069"), rgb("8c96b4")
    down, step = min(p.down, 5), p.step
    charge = p.name == "attaque"
    lift = 2 if p.t % 2 and p.name == "marche" else 0
    d.rectangle((17 - step, 40, 22 - step, 46 - lift), rgb("503228"))  # botte
    d.rectangle((14 - step, 44 - lift, 22 - step, 46 - lift), rgb("503228"))
    d.rectangle((32 + step, 40, 35 + step, 46), rgb("c89650"))  # jambe de bois
    y = 21 + down
    d.ellipse((12, y, 41, 43), coat)  # manteau
    d.pieslice((12, y, 41, 43), 290, 70, shade)
    tail = [0, 2, 0, -1][p.t] + (3 if charge else 0)
    d.polygon([(34, 36), (41, 32), (43 + tail, 43), (36 + tail, 44)], shade)  # pan du manteau
    d.ellipse((13, y + 4, 25, 42), rgb("f0e6d2"))  # chemise
    d.rectangle((14, 36, 38, 38), hat)
    d.rectangle((17, 35, 21, 39), gold)  # boucle
    d.point([(27, y + 5), (27, y + 9)], gold)
    if not charge:
        swing = {"touche": -9, "cri": -6, "sonne": 2}.get(p.name, [0, 1, 0, -1][p.t])
        d.line((36, y + 6, 42, y + 11 + swing), shade, 5)  # le bras du crochet
        d.arc((40, y + 10 + swing, 46, y + 17 + swing), 270, 160, shine, 2)
    y = 9 + down + (-1 if p.name == "cri" else 0)
    x = {"touche": 2, "attaque": -2, "cri": 2, "elan": 1}.get(p.name, 0)  # la tete
    d.ellipse((10 + x, y, 32 + x, y + 18), skin)
    d.arc((10 + x, y, 32 + x, y + 18), 300, 80, dark, 2)
    puff = 1 if p.name == "elan" else 0  # il gonfle les joues
    d.ellipse((6 + x - puff, y + 9, 16 + x, y + 17 + puff), light)  # museau
    d.ellipse((14 + x, y + 9, 25 + x + puff, y + 17 + puff), light)
    d.point([(9 + x, y + 13), (11 + x, y + 15), (18 + x, y + 13), (21 + x, y + 15), (20 + x, y + 11)], dark)
    d.rectangle((11 + x, y + 8, 15 + x, y + 10), INK)  # truffe
    for a in (8 + x, 17 + x):  # defenses
        d.polygon([(a, y + 15), (a + 3, y + 15), (a + 2, y + 23), (a + 1, y + 23)], rgb("fff8e6"))
        d.line((a + 3, y + 15, a + 2, y + 23), rgb("c8b496"))
    if p.name in ("attaque", "cri", "touche"):
        d.rectangle((12 + x, y + 17, 16 + x, y + 20), rgb("8c1e28"))
    eye(d, 11 + x, y + 4, p.mood, rgb("ff5a3c") if p.angry else WHITE, size=4)
    d.rectangle((19 + x, y + 3, 24 + x, y + 7), INK)  # bandeau
    d.line((24 + x, y + 4, 31 + x, y + 1), INK)
    # Le chapeau saute sur un coup, et glisse quand il est sonne.
    y += {"touche": -2, "cri": -1, "sonne": 1}.get(p.name, 0)
    x += {"touche": 2, "sonne": -1}.get(p.name, 0)
    y = max(y, 9)
    d.polygon([(4 + x, y + 3), (8 + x, y - 5), (18 + x, y - 9), (29 + x, y - 6), (37 + x, y + 2), (22 + x, y), (12 + x, y + 2)], hat)
    d.line([(4 + x, y + 3), (12 + x, y + 2), (22 + x, y), (37 + x, y + 2)], gold)
    d.rectangle((15 + x, y - 6, 19 + x, y - 3), WHITE)  # tete de mort
    d.point([(16 + x, y - 5), (18 + x, y - 5)], INK)
    d.rectangle((16 + x, y - 2, 18 + x, y - 2), WHITE)
    wave = [0, -1, 0, 1][p.t]
    d.line((29 + x, y - 7, 35 + x, y - 8 + wave), rgb("5ad7c3"), 2)  # plume
    d.point((36 + x, y - 8 + wave * 2), rgb("5ad7c3"))
    if charge:  # le canon sur la hanche, le crochet en avant
        arm = 24 + p.t
        d.rectangle((20, 33, 34, 39), iron)
        d.rectangle((18, 32, 21, 40), hat)
        d.line((22, 32, 9, arm + 4), coat, 5)
        d.ellipse((6, arm + 1, 11, arm + 6), gold)
        d.arc((0, arm - 5, 8, arm + 3), 90, 340, shine, 2)
        return outlined(img)
    # Le canon : porte, pointe, cabre par le tir, ou tombe et fumant.
    x, y = {"elan": (2, 29), "cri": (6, 31), "sonne": (0, 38), "touche": (4, 34)}.get(p.name, (0, 30 + p.t % 2))
    d.rectangle((3 + x, y, 18 + x, y + 6), iron)
    d.line((4 + x, y + 1, 17 + x, y + 1), shine)
    tilt = 2 if p.name == "cri" else 0
    d.rectangle((1 + x, y - 1 - tilt, 4 + x, y + 7 - tilt), hat)
    d.rectangle((13 + x, y, 14 + x, y + 6), gold)
    d.ellipse((15 + x, y + 1, 21 + x, y + 7), skin)
    if p.name == "elan":  # la meche brule
        d.line((17 + x, y - 1, 19 + x, y - 3), rgb("f0e6d2"))
        s = 1 + p.t
        d.ellipse((19 + x - s, y - 4 - s, 19 + x + s, y - 4 + s), rgb("ff8c28"))
        d.point((19 + x, y - 4), rgb("fff5b4"))
    if p.name == "sonne":
        rise = p.t % 2 * 2
        for a, top, r in ((3, 30, 2), (1, 25, 2), (5, 21, 1)):
            d.ellipse((a + rise // 2, top - rise, a + rise // 2 + 2 * r, top - rise + 2 * r), rgb("d7d2e1"))
    return outlined(img)

def shots():
    frames = []
    def new():
        img, d = canvas(16)
        frames.append(img)
        return d
    d = new()  # dard, pointe vers la droite
    d.polygon([(2, 5), (2, 10), (14, 8), (14, 7)], rgb("fff0b4"))
    d.rectangle((2, 5, 5, 10), rgb("ffc828"))
    d = new()  # onde de choc
    d.polygon([(1, 15), (4, 6), (8, 2), (12, 6), (14, 15)], rgb("fff0fa"))
    d.polygon([(4, 15), (6, 9), (8, 6), (10, 9), (12, 15)], rgb("ff96c8"))
    d = new()  # rocher
    d.polygon([(2, 9), (4, 3), (10, 1), (14, 6), (13, 12), (7, 14), (3, 13)], rgb("b48c5a"))
    d.polygon([(4, 7), (6, 4), (9, 3), (8, 7)], rgb("dcb982"))
    d = new()  # feu violet
    d.ellipse((2, 2, 13, 13), rgb("7828dc"))
    d.ellipse((4, 4, 11, 11), rgb("b45aff"))
    d.ellipse((6, 6, 9, 9), rgb("f5e1ff"))
    d = new()  # etoile
    points = []
    for i in range(10):
        r = 7 if i % 2 == 0 else 3
        a = math.radians(-90 + 36 * i)
        points.append((7.5 + r * math.cos(a), 7.5 + r * math.sin(a)))
    d.polygon(points, rgb("ffe15a"))
    frames[:] = [outlined(f) for f in frames]
    d = new()  # grille
    for x in (2, 10):
        d.rectangle((x, 0, x + 3, 15), rgb("8791aa"))
        d.line((x, 0, x, 15), rgb("c8d2e6"))
        d.line((x + 4, 0, x + 4, 15), INK)
        d.line((x - 1, 0, x - 1, 15), INK)
    d.rectangle((0, 6, 15, 9), rgb("646e87"))
    d.line((0, 5, 15, 5), INK)
    d.line((0, 10, 15, 10), INK)
    d = new()  # boulet
    d.ellipse((2, 2, 13, 13), rgb("37374b"))
    d.ellipse((4, 4, 7, 7), rgb("8c96b4"))
    frames[-1] = outlined(frames[-1])
    d = new()  # boulet enflamme, qui tombe
    d.polygon([(2, 9), (4, 1), (7, 4), (9, 0), (11, 4), (13, 2), (13, 9)], rgb("ff821e"))
    d.polygon([(4, 8), (6, 4), (8, 6), (10, 4), (11, 8)], rgb("ffe15a"))
    d.ellipse((3, 5, 12, 14), rgb("37374b"))
    d.point([(5, 8), (6, 7)], rgb("8c96b4"))
    frames[-1] = outlined(frames[-1])
    for size in (7, 4):  # l'eclair du canon
        d = new()
        points = []
        for i in range(16):
            r = size if i % 2 == 0 else size * 0.55
            angle = math.radians(22.5 * i)
            points.append((7.5 + r * math.cos(angle), 7.5 + r * math.sin(angle)))
        d.polygon(points, rgb("ff9628"))
        d.ellipse((7.5 - size / 2, 7.5 - size / 2, 7.5 + size / 2, 7.5 + size / 2), rgb("fff5b4"))
    return frames

def sheet(path, rows):
    """Marge transparente d'un pixel autour de chaque image."""
    size = rows[0][0].width + 2
    img = Image.new("RGBA", (size * len(rows[0]), size * len(rows)))
    for y, row in enumerate(rows):
        for x, frame in enumerate(row):
            img.paste(frame, (size * x + 1, size * y + 1))
    img.save(path)

sheet("assets/bosses.png", [[draw(p) for p in POSES] for draw in (scarab, queen, jelly, kuro, captain)])
sheet("assets/boss_shots.png", [shots()])
