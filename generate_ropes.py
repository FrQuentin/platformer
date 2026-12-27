"""Dessine assets/ropes.png : les mats a corde de chaque monde (pip install pillow).
Deux lignes par monde, dans l'ordre de grounds.png, en cases de 16x16 avec un
pixel transparent autour :
- le mat, sa pomme, la vergue, son bout avec la poulie, leur croisement, un
  morceau de corde, son noeud, le lien en biais ;
- le fanion, en huit images.
Voir `rigging` dans src/art.rs, et src/rope.rs."""
import math
from PIL import Image, ImageDraw

N = 16

def rgb(text):
    return tuple(int(text[i:i + 2], 16) for i in (0, 2, 4)) + (255,)

INK = rgb("231928")
STEEL = [rgb(c) for c in ("c4ccd8", "8f9bb0", "5a647c")]

class Look:
    """Les couleurs vont de la plus claire a la plus sombre. `mark` : ce qui
    decore le mat, la vergue et le lien. Un trait se lit le long de la piece."""
    def __init__(self, wood, rope, flag, mark, top, strand="twist", end="tuft", metal=STEEL, bolted=False, cloth="plain", ink=INK):
        self.wood, self.rope = [rgb(c) for c in wood.split()], [rgb(c) for c in rope.split()]
        self.flag, self.metal = [rgb(c) for c in flag.split()], metal
        self.mark, self.top, self.strand, self.end = mark, top, strand, end
        self.bolted, self.cloth, self.ink = bolted, cloth, ink

    def grain(self, along, across, size):
        """La couleur d'un pixel : `along` le long de la piece, `across` depuis
        le bord eclaire, sur `size` pixels."""
        pale, main, dark = self.wood[:3]
        base = pale if across == 0 else dark if across >= size - (2 if size > 4 else 1) else main
        return self.mark(self.wood, along % 16, across, size, base)

# ------------------------------------------------- Les matieres
def plain(c, a, x, size, base):
    return c[2] if (a, x) in ((3, 2), (4, 2), (11, 3), (12, 2)) else base

def bark(c, a, x, size, base):
    """De l'ecorce, et des feuilles qui poussent dessus."""
    if (a, x) in ((2, 0), (3, 0), (3, 1), (4, 1), (11, size - 1), (12, size - 1), (12, size - 2)):
        return c[3]
    if (a, x) in ((4, 0), (13, size - 1)):
        return c[4]
    return c[2] if (a, x) in ((7, 2), (8, 2), (9, 2), (14, 1), (15, 1)) else base

def rock(c, a, x, size, base):
    """De la pierre fendue, avec un eclat de cristal."""
    if (a, x) in ((9, 1), (10, 1), (10, 2)):
        return c[3]
    return c[2] if (a, x) in ((2, 0), (3, 1), (4, 2), (4, 3), (13, 3), (14, 2), (15, 2)) else base

def carved(c, a, x, size, base):
    """Des anneaux graves, dont un peint."""
    if a in (3, 6):
        return c[2]
    if a in (4, 5):
        return c[3] if x < size - 2 or size == 4 and x < 3 else c[4]
    return c[2] if a == 12 and x in (1, 2) else base

def ice(c, a, x, size, base):
    if (a - x) % 16 in (3, 4, 7):
        return c[3]
    return base

def gnarled(c, a, x, size, base):
    """Du bois mort, avec un oeil qui guette."""
    if (a, x) in ((8, 1), (8, 2), (9, 1), (9, 2)):
        return c[3] if a == 8 else c[2]
    return c[2] if (a + 2 * (x % 2)) % 7 == 1 and x else base

def marble(c, a, x, size, base):
    """Une colonne blanche, avec un anneau d'or."""
    if a in (7, 8):
        return c[3] if x < size - 2 else c[4]
    return c[2] if x == 2 and size > 4 and a not in (6, 9) else base

def girder(c, a, x, size, base):
    """Une poutre en treillis, ou les bandes de danger."""
    if size == 4:
        return c[3] if (a + x) % 8 < 4 else c[4]
    if 0 < x < size - 1:
        return c[0] if (a - x) % 8 == 0 or (a + x) % 8 == 5 else c[5]
    return base

def panels(c, a, x, size, base):
    """Des panneaux de fusee, avec un voyant."""
    if a in (0, 15):
        return c[2]
    return c[3] if a in (6, 7, 8) and x == 2 else c[4] if a == 11 and x in (1, 2) else base

def cane(c, a, x, size, base):
    """Un sucre d'orge."""
    red = (a + x) % 8 < 4
    if x >= size - 1:
        return c[4] if red else c[2]
    return c[3] if red else base

def coral(c, a, x, size, base):
    if (a, x) in ((3, 1), (7, 3), (12, 2), (14, 0)):
        return c[3]
    return c[2] if (a, x) in ((4, 1), (8, 3), (13, 2), (9, 0)) else base

def glow(c, a, x, size, base):
    """Un tube allume sur les bords, un circuit au milieu."""
    if x in (0, size - 1):
        return c[0]
    return c[3] if a in (5, 6, 7) and x == 2 else c[4] if a in (12, 13) and x == 1 else c[1]

def bricks(c, a, x, size, base):
    """Des briques, ferrees de temps en temps."""
    if a in (0, 5, 10):
        return c[3]
    return c[3] if x == (2 if 0 < a < 5 else 3 if a > 10 else 1) and size > 4 else base

def bamboo(c, a, x, size, base):
    """Un noeud toutes les huit cases."""
    return c[3] if a % 8 == 3 else c[0] if a % 8 == 4 and x < size - 1 else base

# ------------------------------------------------- Les pommes, sur 16x7
TOPS = {
    "ball": ["......kk........", ".....kyyk.......", "....kywyyk......", "....kyyyyk......", ".....kyyk.......", "......kk........"],
    "leaves": ["....kkkkkkk.....", "...kyywyyyyk....", "..kywyyyzyyyk...", "..kyyyzyyyzyk...", "..kyzyyyzyyzk...", "...kkzykzykk....", ".....kk.kk......"],
    "crystal": [".......k........", "......kwk.......", "...k.kwyzk.k....", "..kwkkwyzkkzk...", "..kwykwyzkyzk...", "...kwkwyzkzk....", "....kkkkkkk....."],
    "sun": [".......k........", "....k.kyk.k.....", ".....kywyk......", "...kkywyyykk....", "....kyyyzyk.....", ".....kyzyk......", "......kkk......."],
    "snow": ["......kk........", ".....kwwk.......", "....kwwwwk......", "...kwwwwyyk.....", "..kwwwwwwyyk....", "..kywwyywyyk....", "...kkkkkkkk....."],
    "skull": ["....kkkkkkk.....", "...kwwwwwwyk....", "...kwwwwwwyk....", "...kwkkwkkyk....", "...kwkkwkkyk....", "....kwwkwyk.....", "....kwkwkyk....."],
    "star": [".......k........", "......kyk.......", "...kkkywykkk....", "....kyywyyk.....", ".....kyyyk......", "....kyykyyk.....", "....kkk.kkk....."],
    "lamp": ["......kkkk......", ".....kwyyzk.....", "....kwyyyyzk....", "....kwyyyyzk....", "....kyyyyyzk....", "...kkkkkkkkkk...", "................"],
    "antenna": ["...k.......k....", "..kwk..k..kwk...", "..kwyk.y.kywk...", "...kwykkkywk....", "....kwwwwwk.....", ".....kkykk......", "......kyk......."],
    "lolly": ["....kkkkkk......", "...kyywwyyk.....", "...kywyyywk.....", "...kwywwywk.....", "...kwyyywyk.....", "...kyywwyyk.....", "....kkkkkk......"],
    "shell": ["................", "....kkkkkkk.....", "...kywyzywyk....", "..kyywyzywyyk...", "..kyzwyzywzyk...", "...kyzkwkzyk....", "....kkkkkkk....."],
    "diamond": [".......y........", "......yzy.......", ".....yzwzy......", "....yzwwwzy.....", ".....yzwzy......", "......yzy.......", ".......y........"],
    "flame": [".......k........", "......kyk..k....", "....k.kyyk......", "...kykyyyzk.....", "...kyyywyyk.....", "...kzywwwyk.....", "....kkkkkk......"],
    "coconut": ["..kkk...kkkk....", ".kyyykkkyyyyk...", "kyykkyyyykkyyk..", "kk.kyykkyyk.kk..", "...kyzwzkyk.....", "...kkzzzkkk.....", ".....kkk........"],
}

def new():
    img = Image.new("RGBA", (N, N))
    return img, ImageDraw.Draw(img)

def post(look, d, top=0):
    d.rectangle([4, top, 11, N], fill=look.ink)
    for y in range(top, N):
        for x in range(6):
            d.point((5 + x, y), fill=look.grain(y, x, 6))

def yard(look, d, end=N):
    d.rectangle([0, 5, end, 10], fill=look.ink)
    for x in range(end):
        for y in range(4):
            d.point((x, 6 + y), fill=look.grain(x, y, 4))

def mast(look):
    img, d = new()
    post(look, d)
    return img

def top(look):
    img, d = new()
    post(look, d, 7)
    d.rectangle([3, 6, 12, 9], fill=look.ink)
    d.rectangle([4, 7, 11, 8], fill=look.wood[0])
    name, colors = look.top
    colors = dict(zip("wyz", map(rgb, colors.split())), k=look.ink)
    for y, row in enumerate(TOPS[name]):
        for x, c in enumerate(row):
            if c != ".":
                d.point((x, y), fill=colors[c])
    return img

def beam(look):
    img, d = new()
    yard(look, d)
    return img

def tip(look):
    """Le bout de la vergue : la corde part de sa poulie, au milieu."""
    img, d = new()
    yard(look, d, 13)
    d.rectangle([12, 4, 14, 11], fill=look.ink)
    d.line([13, 5, 13, 10], fill=look.wood[0])
    d.rectangle([5, 4, 10, 10], fill=look.ink)
    light, main, dark = look.rope[:3]
    if look.bolted:  # un collier de metal
        d.rectangle([6, 5, 9, 10], fill=look.metal[1])
        d.line([6, 5, 9, 5], fill=look.metal[0])
        d.point([(7, 7), (8, 8)], fill=look.metal[2])
    else:  # trois tours de corde
        for x in (6, 8):
            d.line([x, 5, x, 10], fill=light)
            d.line([x + 1, 5, x + 1, 10], fill=main)
    d.ellipse([5, 9, 10, 14], fill=look.metal[2], outline=look.ink)
    d.point([(7, 11), (7, 12)], fill=look.metal[0])
    return img

def cross(look):
    img, d = new()
    yard(look, d)
    post(look, d)
    if look.bolted:  # une plaque et quatre boulons
        d.rectangle([2, 3, 13, 12], fill=look.ink)
        d.rectangle([3, 4, 12, 11], fill=look.metal[1])
        d.line([3, 4, 12, 4], fill=look.metal[0])
        d.line([3, 11, 12, 11], fill=look.metal[2])
        for x in (4, 10):
            for y in (5, 9):
                d.rectangle([x, y, x + 1, y + 1], fill=look.metal[2])
                d.point((x, y), fill=look.metal[0])
        return img
    for x in range(3, 13):  # deux liens croises
        for y in (x, 15 - x):
            d.line([x, y - 1, x, y + 1], fill=look.ink)
    for x in range(3, 13):
        d.point([(x, x), (x, 15 - x)], fill=look.rope[0] if x % 3 else look.rope[1])
    return img

def rope(look):
    """Huit pixels de corde, plus un a chaque bout pour cacher les plis."""
    img, d = new()
    light, main, dark = look.rope[:3]
    if look.strand == "chain":  # un maillon de face, un maillon de profil
        for y0, half in ((2, 2), (10, 2)):
            d.rectangle([7 - half, y0, 8 + half, y0 + 4], fill=look.ink)
        d.rectangle([5, 3, 10, 10], fill=(0, 0, 0, 0))
        d.rectangle([4, 3, 11, 9], fill=look.ink)
        d.rectangle([5, 4, 10, 8], fill=main)
        d.line([5, 4, 5, 8], fill=light)
        d.line([5, 8, 10, 8], fill=dark)
        d.rectangle([7, 5, 8, 7], fill=look.ink)
        for y in (3, 9, 10, 11, 12):
            d.line([6, y, 9, y], fill=look.ink)
            d.point((7, y), fill=light)
            d.point((8, y), fill=dark)
        return img
    if look.strand == "beam":  # un rayon de lumiere
        for x, c in zip(range(5, 11), (dark, main, light, light, main, dark)):
            d.line([x, 3, x, 12], fill=c)
        d.line([6, 8, 9, 8], fill=light)
        return img
    d.rectangle([5, 3, 10, 12], fill=look.ink)
    for y in range(3, 13):
        for x in range(6, 10):
            if look.strand == "cable":  # une gaine, et une bague
                c = (light, main, main, dark)[x - 6] if y not in (7, 8) else look.rope[3]
            else:
                c = (light, main, main, dark)[(x + y) % 4]
            d.point((x, y), fill=c)
    if look.strand == "vine":  # une feuille de chaque cote
        for x, y, c in ((3, 5, 0), (4, 5, 0), (4, 6, 1), (3, 6, 1), (11, 9, 0), (12, 9, 0), (11, 10, 1), (12, 10, 1)):
            d.point((x, y), fill=look.rope[3 + c])
        d.point([(2, 5), (3, 4), (4, 4), (3, 7), (4, 7), (13, 9), (11, 8), (12, 8), (11, 11), (12, 11)], fill=look.ink)
    return img

ENDS = {
    "ring": ["....kkkkkkkk....", "...kwyyyyyyzk...", "...kwykkkkyzk...", "...kwk....kzk...", "...kwk....kzk...", "...kwykkkkyzk...", "...kyyyyyyzzk...", "....kkkkkkkk...."],
    "flower": [".....kkkkkk.....", "....kwwkkwwk....", "...kwwwwwwwyk...", "...kywwzzwwyk...", "....kwwzzwwk....", "...kwwwwwwwyk...", "...kywykkywyk...", "....kkk..kkk...."],
    "candy": ["......kkkk......", ".k...kwwyyk...k.", "kykkkwwyyzzkkkyk", "kwyykwyyzzwkyywk", "kwyykyyzzwwkyywk", "kykkkyzzwwykkkyk", ".k...kzwwyk...k.", "......kkkk......"],
    "orb": [".....zzzzzz.....", "....zyyyyyyz....", "...zyywwwwyyz...", "...zywwwwwwyz...", "...zywwwwwwyz...", "...zyywwwwyyz...", "....zyyyyyyz....", ".....zzzzzz....."],
    "ice": ["....kkkkkkkk....", "...kwwwyyyyzk...", "...kwyyyyyzzk...", "....kwykwyzk....", "....kwykwyzk....", ".....kk.kyk.....", "........kyk.....", ".........k......"],
    "star": [".......kk.......", "......kwyk......", "..kkkkwwyykkkk..", "...kwwwyyyyzk...", "....kwyyyyzk....", "....kwyyyyzk....", "...kwyzkkyyzk...", "...kkk....kkk..."],
}

def knot(look):
    img, d = new()
    light, main, dark = look.rope[:3]
    if look.end in ENDS:
        colors = dict(zip("wyz", look.end_colors), k=look.ink)
        for y, row in enumerate(ENDS[look.end]):
            for x, c in enumerate(row):
                if c != ".":
                    d.point((x, y + 3), fill=colors[c])
        return img
    d.rectangle([4, 3, 11, 9], fill=look.ink)
    d.rectangle([5, 4, 10, 8], fill=main)
    d.line([5, 4, 9, 4], fill=light)
    d.line([6, 7, 10, 6], fill=dark)
    for x, y in ((5, 12), (7, 13), (9, 12)):  # les brins
        d.line([x, 9, x, y], fill=main)
        d.line([x + 1, 9, x + 1, y - 1], fill=dark)
    return img

def stay(look):
    """Du mat, en bas a gauche, a la vergue, en haut a droite."""
    img, d = new()
    for x in range(N):
        d.line([x, 13 - x, x, 18 - x], fill=look.ink)
    for x in range(N):
        for y in range(4):
            d.point((x, 14 - x + y), fill=look.grain(x, y, 4))
    return img

def pennant(look, i):
    img, d = new()
    for x in range(N):
        lift = round(1.6 * min(x / 6, 1) * math.sin(math.tau * i / 8 - x * 0.5))
        half = 5 * (1 - x / N)
        if look.cloth in ("banner", "torn", "ribbon"):
            half = {"banner": 4.4, "torn": 4.6 - x * 0.12, "ribbon": 3.4}[look.cloth]
        for y in range(N):
            side = y - 7 - lift
            far = abs(side)
            if far > half + 0.6:
                continue
            edge = far > half - 0.6 or x == 0 or x == N - 1
            color = look.flag[0] if side < 0 else look.flag[1]
            if look.cloth == "banner":  # deux pointes au bout
                if x > 10 and far < x - 10.5:
                    continue
                edge = edge or x > 9 and far < x - 9.2
                if 3 <= x <= 7 and far <= 2 - abs(x - 5):
                    color = look.flag[2]
            elif look.cloth == "torn":  # des trous et un bord en lambeaux
                if x > 9 + (y * 5 + 2) % 6 or (x, side) in ((5, 1), (6, 1), (6, 2), (9, -2)):
                    continue
                edge = edge or x == 9 + (y * 5 + 2) % 6
            elif look.cloth == "ribbon":  # trois bandes
                color = look.flag[0 if side < -1 else 1 if side < 2 else 2]
            elif look.cloth == "light":  # une image qui gresille
                color = look.flag[2] if (y + i) % 4 == 0 else color
            d.point((x, y), fill=look.ink if edge else color)
    return img

VINE = "a8e05c 5cb03c 35803a 8ee04e 4a9c38"
IRON = "d0d6e4 8f9bb0 5a647c"
LOOKS = {
    "meadow": Look("c08850 8a5a38 5f3b26 7ed048 3c8c3c", VINE, "ffe066 f0a830", bark,
                   ("leaves", "b8f070 5cc048 35803a"), "vine", "flower"),
    "cave": Look("a496c4 6e6290 4a4068 c88cff", IRON, "ff9c4c d85c30", rock,
                 ("crystal", "f4dcff c078f8 7c3cc0"), "chain", "ring", bolted=True, cloth="torn"),
    "desert": Look("ffe0a0 e0a858 a8703c 34b4b0 1f7c88", "fff0c4 e8c078 b07c44", "4cd0c8 2490a0 ffd84c", carved,
                   ("sun", "fff4b0 ffc830 d88820"), cloth="banner"),
    "ice": Look("e8faff 8cc8f0 5890c8 ffffff", "ffffff b4e0f8 74a8d8", "78b8ff 3c78d8", ice,
                ("snow", "ffffff b4dcf8 78a8d8"), "twist", "ice"),
    "haunted": Look("7c6c8c 51445f 342a42 c8f050", "e0dcec a8a0bc 6c6484", "9c60d8 5c3494", gnarled,
                    ("skull", "f4f0e0 bcb4a8 847c80"), cloth="torn"),
    "clouds": Look("ffffff e8e0fc b4a4dc ffd858 d89c30", "fff8d0 ffdc70 d8a040", "ff9cc8 fff0a0 88d0ff", marble,
                   ("star", "fffbd8 ffd848 d89c30"), "twist", "star", cloth="ribbon"),
    "factory": Look("b4bccc 78839a 4c566c ffc828 332c3c 3a3f50", IRON, "ffc828 e08820 332c3c", girder,
                    ("lamp", "ffd0c0 f04838 a82030"), "chain", "ring", bolted=True, cloth="banner"),
    "space": Look("ffffff ccd4e4 8c98b4 40c8ff ff8c3c", "ffffff dce4f0 98a4bc ff8c3c", "5c8cff 3050c0 ffffff", panels,
                  ("antenna", "ffffff b8c4d8 ff5040"), "cable", "ring", bolted=True, cloth="banner"),
    "candy": Look("ffffff fff0f4 f0bcd0 f04870 b82858", "ffb0d8 f060a8 b03080", "8ce8d8 40b8b8 ffffff", cane,
                  ("lolly", "ffffff ff68a8 c03880"), "twist", "candy", cloth="banner"),
    "ocean": Look("ffb0a0 f07880 b04868 ffe0d0", "80e0a0 38a878 20705c 60d088 2c8c68", "50d8d0 2890b0", coral,
                  ("shell", "fff4e8 ffb8d0 d878a8"), "vine", "tuft"),
    "neon": Look("30f0ff 241848 141030 ff40c0 8c50ff", "ffffff 60f4ff 2878d0", "ff50c8 a030e0 ffc0f0", glow,
                 ("diamond", "ffffff ff40c0 8c2cc0"), "beam", "orb", bolted=True, cloth="light",
                 metal=[rgb(c) for c in ("ff8ce0", "482c80", "ff40c0")], ink=rgb("0c0820")),
    "castle": Look("a87088 784860 502c44 341c30", "a8a4b8 686478 403c50", "b44ce8 6c2ca0 ffd050", bricks,
                   ("flame", "ffffff c070ff 7030c0"), "chain", "ring", bolted=True, cloth="banner",
                   metal=[rgb(c) for c in ("a8a4b8", "686478", "403c50")]),
    "island": Look("e4e08c a8b850 6c8438 54682c", "f8e4b0 d8b070 9c7444", "ffa040 e85c50 fff0c0", bamboo,
                   ("coconut", "c89058 68c048 784c30"), cloth="banner"),
    "pirate": Look("c08850 8a5a38 5f3b26", "f8e4b0 d8b070 9c7444", "f06058 c03048", plain,
                   ("ball", "fff0a8 f0b838 c08020")),
}
# Le bout de la corde, quand il n'a pas ses couleurs.
for look in LOOKS.values():
    look.end_colors = look.metal if look.end == "ring" else look.rope[:3]
LOOKS["meadow"].end_colors = [rgb(c) for c in ("ffffff", "f8b8d8", "ffd040")]

if __name__ == "__main__":
    out = Image.new("RGBA", (18 * 8, 36 * len(LOOKS)))
    for line, look in enumerate(LOOKS.values()):
        rows = [[draw(look) for draw in (mast, top, beam, tip, cross, rope, knot, stay)], [pennant(look, i) for i in range(8)]]
        for y, row in enumerate(rows):
            for x, img in enumerate(row):
                out.paste(img, (18 * x + 1, 36 * line + 18 * y + 1))
    out.save("assets/ropes.png", optimize=True)
    print("Mats et cordes generes dans assets/")
