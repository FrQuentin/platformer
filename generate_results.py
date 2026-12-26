"""Dessine les ecrans de fin de niveau, de defaite et de pause (pip install
pillow), dans assets/ui/ :
- ribbon.png : le ruban du titre ;
- rays.png : les rayons qui tournent derriere ;
- podium.png : la ou Kitsu fait la fete ;
- badges.png : quatre badges gagnes, puis les memes a gagner (voir `Badge` dans
  src/results.rs) ;
- socket.png : la place vide d'une grosse piece ;
- confetti.png : un confetti blanc qui tournoie, en six images ;
- stamp.png et stamp_en.png : le tampon "PARFAIT !" ;
et pour la defaite (voir src/defeat.rs) :
- ribbon_lost.png : le meme ruban, delave et dechire ;
- block.png : la pierre fendue ou Kitsu boude ;
- rain_cloud.png et drop.png : son petit nuage, en quatre images, et sa pluie ;
- broken_heart.png : un coeur qui se brise, en sept images ;
- cross.png : la ou il est tombe ;
- bulb.png : l'ampoule du conseil ;
et pour la pause, un petit campement (voir src/pause.rs) :
- ribbon_pause.png : le ruban, en bleu ;
- cushion.png : le coussin ou Kitsu dort, et snore.png, son "Z" ;
- campfire.png : le feu de camp, en huit images ;
- crescent.png : la lune endormie ; glint.png : une etoile, en quatre images."""
import math
from PIL import Image, ImageDraw
from generate_bosses import outlined, relief

INK, WHITE, CREAM = (35, 25, 40, 255), (255, 255, 255, 255), (255, 245, 214, 255)
RED, DARK, DEEP = (214, 52, 62, 255), (160, 32, 56, 255), (104, 20, 46, 255)
GOLD, SHINE, BRONZE = (255, 205, 40, 255), (255, 245, 170, 255), (200, 140, 20, 255)

# Les lettres des titres (voir generate_ui.py, qui refait ses images si on
# l'importe).
FONT = {
    "A": "01110 10001 10001 11111 10001 10001 10001",
    "C": "01110 10001 10000 10000 10000 10001 01110",
    "E": "11111 10000 10000 11110 10000 10000 11111",
    "F": "11111 10000 10000 11110 10000 10000 10000",
    "P": "11110 10001 10001 11110 10000 10000 10000",
    "R": "11110 10001 10001 11110 10100 10010 10001",
    "T": "11111 00100 00100 00100 00100 00100 00100",
    "I": "01110 00100 00100 00100 00100 00100 01110",
    "!": "00100 00100 00100 00100 00100 00000 00100",
    " ": "00000 00000 00000 00000 00000 00000 00000",
}

def save(img, name):
    img.save(f"assets/ui/{name}.png")

def ribbon(main=RED, dark=DARK, deep=DEEP, edge=(GOLD, BRONZE), torn=False):
    """Un ruban a liseres, les deux bouts replies derriere."""
    w, h = 176, 34
    back, front = Image.new("RGBA", (w, h)), Image.new("RGBA", (w, h))
    d = ImageDraw.Draw(back)
    for flip in (lambda x: x, lambda x: w - 1 - x):
        d.polygon([(flip(1), 10), (flip(30), 10), (flip(30), 32), (flip(1), 32), (flip(9), 21)], dark)
    back = outlined(relief(back))
    d = ImageDraw.Draw(back)
    for flip in (lambda x: x, lambda x: w - 1 - x):
        d.polygon([(flip(18), 26), (flip(30), 26), (flip(30), 32)], deep)
    d = ImageDraw.Draw(front)
    d.rectangle((18, 1, w - 19, 26), main)
    if torn:
        # Des accrocs sur les bords.
        for x, y, r in ((40, 27, 3), (47, 27, 2), (118, 0, 3), (126, 0, 2), (143, 27, 4), (70, 0, 2)):
            d.polygon([(x - r, y), (x + r, y), (x, y - r - 1 if y else r + 1)], (0, 0, 0, 0))
    front = outlined(relief(front))
    d = ImageDraw.Draw(front)
    for y, color in ((3, edge[0]), (4, edge[1]), (23, edge[0]), (24, edge[1])):
        for x in range(19, w - 19):
            # Le lisere s'arrete aux accrocs.
            if all(0 <= y + s < h and front.getpixel((x, y + s))[3] for s in (-2, 2)):
                front.putpixel((x, y), color)
    back.alpha_composite(front)
    return back

def rays():
    """Des rayons blancs, de plus en plus clairsemes vers le bord."""
    n = 150
    img = Image.new("RGBA", (n, n))
    bayer = ((0, 8, 2, 10), (12, 4, 14, 6), (3, 11, 1, 9), (15, 7, 13, 5))
    for y in range(n):
        for x in range(n):
            dx, dy = x + 0.5 - n / 2, y + 0.5 - n / 2
            far = math.hypot(dx, dy) / (n / 2)
            if (math.atan2(dy, dx) / math.tau * 12) % 1 < 0.5 and 1 - far > bayer[y % 4][x % 4] / 16 * 0.9:
                img.putpixel((x, y), WHITE)
    return img

def podium():
    img = Image.new("RGBA", (52, 30))
    d = ImageDraw.Draw(img)
    d.rectangle((5, 7, 46, 28), RED)
    img = outlined(relief(img))
    top = Image.new("RGBA", img.size)
    d = ImageDraw.Draw(top)
    d.rectangle((1, 1, 50, 7), GOLD)
    img.alpha_composite(outlined(relief(top)))
    d = ImageDraw.Draw(img)
    star(d, 26, 18, 8, GOLD, BRONZE)
    return img

def star(d, x, y, r, fill, edge=None):
    points = [((r if i % 2 == 0 else r * 0.45) * math.sin(math.pi * i / 5) + x, y - (r if i % 2 == 0 else r * 0.45) * math.cos(math.pi * i / 5))
              for i in range(10)]
    d.polygon(points, fill, edge)

def badge(color, draw, won):
    """Un ecusson rond, borde d'or, et son dessin."""
    n = 26
    base = Image.new("RGBA", (n, n))
    d = ImageDraw.Draw(base)
    d.ellipse((1, 1, n - 2, n - 2), GOLD if won else (105, 90, 125, 255))
    base = outlined(relief(base))
    d = ImageDraw.Draw(base)
    d.ellipse((4, 4, n - 5, n - 5), color if won else (62, 50, 82, 255), INK)
    picture = Image.new("RGBA", (n, n))
    draw(ImageDraw.Draw(picture))
    picture = outlined(picture)
    if not won:
        # Seulement son ombre.
        for y in range(n):
            for x in range(n):
                if picture.getpixel((x, y))[3]:
                    picture.putpixel((x, y), (90, 76, 112, 255))
    base.alpha_composite(picture)
    if won:
        d = ImageDraw.Draw(base)
        d.line((6, 5, 9, 3), WHITE)
        d.point((4, 7), WHITE)
    return base

def coins(d):
    for x, y in ((9, 15), (15, 15), (12, 9)):
        d.ellipse((x - 3, y - 3, x + 4, y + 4), GOLD, BRONZE)
        d.line((x - 1, y - 1, x - 1, y + 1), SHINE)

def heart(d):
    d.ellipse((7, 7, 13, 13), RED)
    d.ellipse((12, 7, 18, 13), RED)
    d.polygon([(7, 11), (18, 11), (13, 18), (12, 18)], RED)
    d.rectangle((9, 9, 10, 10), (255, 190, 190, 255))

def watch(d):
    d.rectangle((11, 5, 14, 7), GOLD)
    d.ellipse((7, 7, 18, 18), CREAM, GOLD)
    d.line((12, 12, 12, 9), INK)
    d.line((12, 12, 15, 12), RED)

def skull(d):
    d.ellipse((7, 6, 18, 15), CREAM)
    d.rectangle((10, 14, 15, 18), CREAM)
    d.rectangle((9, 10, 11, 12), INK)
    d.rectangle((14, 10, 16, 12), INK)
    d.line((12, 16, 12, 18), INK)
    d.line((14, 16, 14, 18), INK)

BADGES = [((40, 110, 190, 255), coins), ((70, 160, 90, 255), heart), ((150, 80, 200, 255), watch), ((190, 60, 40, 255), skull)]

def strip(frames):
    """Un pixel transparent autour de chaque image."""
    w, h = frames[0].size
    sheet = Image.new("RGBA", ((w + 2) * len(frames), h + 2))
    for i, frame in enumerate(frames):
        sheet.paste(frame, ((w + 2) * i + 1, 1))
    return sheet

def socket():
    img = Image.new("RGBA", (24, 24))
    d = ImageDraw.Draw(img)
    d.ellipse((1, 1, 22, 22), (42, 31, 62, 255), INK)
    d.arc((2, 2, 21, 21), 20, 160, (105, 90, 125, 255))
    for i in range(12):
        a = math.tau * i / 12
        img.putpixel((round(11.5 + 7.5 * math.cos(a)), round(11.5 + 7.5 * math.sin(a))), (90, 76, 112, 255))
    return img

def confetti():
    frames = []
    for i, half in enumerate((2.5, 2, 1, 0, 1, 2)):
        img = Image.new("RGBA", (6, 6))
        shade = WHITE if i < 3 else (200, 200, 214, 255)
        ImageDraw.Draw(img).rectangle((1, round(2.5 - half), 4, round(2.5 + half)), shade)
        frames.append(img)
    return frames

def stamp(text):
    w, h = len(text) * 6 + 13, 21
    img = Image.new("RGBA", (w, h))
    d = ImageDraw.Draw(img)
    d.rounded_rectangle((0, 0, w - 1, h - 1), 3, INK)
    d.rounded_rectangle((1, 1, w - 2, h - 2), 3, GOLD)
    d.rounded_rectangle((3, 3, w - 4, h - 4), 2, RED, BRONZE)
    for shift, color in ((1, DEEP), (0, None)):
        for i, letter in enumerate(text):
            for y, row in enumerate(FONT[letter].split()):
                for x, c in enumerate(row):
                    if c == "1":
                        img.putpixel((7 + i * 6 + x, 7 + y + shift), color or (WHITE if y < 3 else SHINE))
    return img

def block():
    img = Image.new("RGBA", (52, 30))
    d = ImageDraw.Draw(img)
    d.polygon([(4, 5), (30, 3), (47, 6), (48, 28), (3, 28)], (112, 104, 138, 255))
    img = outlined(relief(img))
    d = ImageDraw.Draw(img)
    for points in ([(30, 4), (27, 9), (31, 14), (26, 20), (28, 28)], [(31, 14), (37, 17), (39, 22)], [(9, 27), (13, 21), (11, 17)]):
        d.line(points, INK)
    # Un peu de mousse, et une flaque.
    for x, long in ((8, 3), (10, 5), (12, 4), (14, 2), (42, 3), (44, 4)):
        d.line((x, 5, x, 5 + long), (86, 134, 104, 255))
    return img

def rain_cloud():
    frames = []
    for i in range(4):
        puff = (0, 1, 1, 0)[i]
        img = Image.new("RGBA", (40, 22))
        d = ImageDraw.Draw(img)
        for x, y, r in ((9, 14, 6), (17, 10, 8), (26, 11, 7), (32, 15, 5)):
            d.ellipse((x - r, y - r + puff * (x % 2), x + r, y + r - 1), (110, 112, 146, 255))
        d.rectangle((8, 15, 33, 19), (110, 112, 146, 255))
        img = outlined(relief(img))
        d = ImageDraw.Draw(img)
        # Il fait la tete.
        for x, side in ((15, 1), (24, -1)):
            d.rectangle((x, 12, x + 1, 13), INK)
            d.line((x - 1, 10 if side > 0 else 11, x + 2, 11 if side > 0 else 10), INK)
        d.line([(18, 17), (19, 16), (21, 16), (22, 17)], INK)
        frames.append(img)
    return frames

def broken_heart():
    """Intact, un eclair, une fente, puis les deux moities tombent."""
    w, h = 28, 26
    full = Image.new("RGBA", (w, h))
    d = ImageDraw.Draw(full)
    d.ellipse((5, 3, 14, 12), RED)
    d.ellipse((13, 3, 22, 12), RED)
    d.polygon([(5, 9), (22, 9), (14, 19), (13, 19)], RED)
    crack = [(14, 2), (11, 7), (16, 11), (12, 15), (14, 21)]
    def side(x, y):
        for (x0, y0), (x1, y1) in zip(crack, crack[1:]):
            if y0 <= y <= y1:
                return x < x0 + (x1 - x0) * (y - y0) / (y1 - y0)
        return x < 14
    def half(left):
        img = full.copy()
        for y in range(h):
            for x in range(w):
                if side(x, y) != left:
                    img.putpixel((x, y), (0, 0, 0, 0))
        return outlined(relief(img))
    def shine(img):
        ImageDraw.Draw(img).rectangle((8, 6, 9, 7), (255, 190, 190, 255))
        return img
    whole = shine(outlined(relief(full)))
    flash = whole.copy()
    for y in range(h):
        for x in range(w):
            if flash.getpixel((x, y))[3] and flash.getpixel((x, y)) != INK:
                flash.putpixel((x, y), WHITE)
    split = whole.copy()
    ImageDraw.Draw(split).line(crack, INK)
    frames = [whole, flash, split]
    empty = Image.new("RGBA", (w, h))
    for y in range(h):
        for x in range(w):
            if full.getpixel((x, y))[3]:
                empty.putpixel((x, y), (42, 31, 62, 255))
    empty = outlined(empty)
    for apart, down, angle in ((1, 0, 4), (3, 2, 14), (4, 6, 26)):
        img = Image.new("RGBA", (w, h))
        for left, way in ((True, -1), (False, 1)):
            piece = shine(half(True)) if left else half(False)
            piece = piece.rotate(-way * angle, Image.NEAREST, center=(13, 11), translate=(way * apart, down))
            img.alpha_composite(piece)
        frames.append(img)
    return frames + [empty]

def cross():
    img = Image.new("RGBA", (13, 13))
    d = ImageDraw.Draw(img)
    for x0, x1 in ((2, 10), (10, 2)):
        d.line((x0, 2, x1, 10), (240, 70, 80, 255), 3)
    return outlined(img)

def drop():
    img = Image.new("RGBA", (3, 7))
    for y, color in enumerate(("7896d2", "8cb4e6", "8cb4e6", "aad2fa", "aad2fa", "d2ebff", "aad2fa")):
        color = tuple(int(color[i:i + 2], 16) for i in (0, 2, 4)) + (70 + 28 * y,)
        img.putpixel((1, y), color)
    return img

def bulb():
    img = Image.new("RGBA", (16, 18))
    d = ImageDraw.Draw(img)
    d.ellipse((2, 1, 13, 12), GOLD)
    d.rectangle((6, 11, 9, 13), GOLD)
    img = outlined(relief(img))
    d = ImageDraw.Draw(img)
    d.rectangle((5, 14, 10, 16), (150, 145, 175, 255), INK)
    d.line((5, 4, 5, 6), WHITE)
    d.line([(6, 8), (7, 10), (8, 10), (9, 8)], BRONZE)
    return img

def cushion():
    img = Image.new("RGBA", (54, 20))
    d = ImageDraw.Draw(img)
    d.rounded_rectangle((3, 4, 50, 17), 6, (52, 150, 160, 255))
    img = outlined(relief(img))
    d = ImageDraw.Draw(img)
    d.arc((14, 1, 39, 9), 20, 160, (32, 104, 122, 255))
    for x in range(9, 46, 6):
        d.line((x, 14, x + 2, 14), GOLD)
    # Un pompon a chaque bout.
    for x in (3, 50):
        d.ellipse((x - 3, 9, x + 2, 14), GOLD, INK)
    return img

def campfire():
    frames = []
    for i in range(8):
        turn = math.tau * i / 8
        img = Image.new("RGBA", (40, 44))
        for color, wide, high, shift in (((226, 72, 42, 255), 11, 31, 0), ((255, 154, 60, 255), 8, 22, 0.7), ((255, 224, 138, 255), 4.5, 13, 1.4)):
            layer = Image.new("RGBA", img.size)
            d = ImageDraw.Draw(layer)
            for x, part, late in ((-0.55, 0.62, 2.0), (0.6, 0.7, 4.0), (0, 1, 0)):
                tall = high * part * (1 + 0.1 * math.sin(turn + late + shift))
                sway = 2.6 * math.sin(turn + late + shift)
                x0 = 20 + x * wide
                w = wide * (0.62 if x else 0.85)
                d.polygon([(x0 - w, 34), (x0 - w * 0.75, 34 - tall * 0.42), (x0 + sway, 34 - tall), (x0 + w * 0.75, 34 - tall * 0.42), (x0 + w, 34)], color)
            d.ellipse((20 - wide, 28, 20 + wide, 37), color)
            img.alpha_composite(outlined(layer) if wide == 11 else layer)
        # Deux buches, et des pierres autour.
        logs = Image.new("RGBA", img.size)
        d = ImageDraw.Draw(logs)
        d.line((7, 40, 32, 35), (122, 78, 48, 255), 4)
        img.alpha_composite(outlined(relief(logs)))
        logs = Image.new("RGBA", img.size)
        d = ImageDraw.Draw(logs)
        d.line((8, 35, 33, 40), (150, 98, 58, 255), 4)
        img.alpha_composite(outlined(relief(logs)))
        # Une etincelle monte.
        x, y = 20 + 9 * math.sin(i * 2.4), 14 - 1.6 * i
        if y > 0:
            img.putpixel((round(x), round(y)), (255, 224, 138, 255))
        frames.append(img)
    return frames

def crescent():
    n = 34
    img = Image.new("RGBA", (n, n))
    for y in range(n):
        for x in range(n):
            if math.hypot(x - 16.5, y - 16.5) < 14.5 and math.hypot(x - 24.5, y - 13) > 11.5:
                img.putpixel((x, y), (255, 236, 170, 255))
    img = outlined(relief(img))
    d = ImageDraw.Draw(img)
    # Elle dort aussi.
    d.line([(6, 16), (7, 17), (9, 17), (10, 16)], INK)
    d.line([(10, 23), (11, 24), (13, 24)], INK)
    d.rectangle((6, 20, 7, 20), (255, 170, 140, 255))
    return img

def snore():
    img = Image.new("RGBA", (9, 9))
    d = ImageDraw.Draw(img)
    d.line((2, 2, 6, 2), WHITE)
    d.line((6, 2, 2, 6), WHITE)
    d.line((2, 6, 6, 6), WHITE)
    return outlined(img)

def glint():
    frames = []
    for r in (0, 1, 2, 1):
        img = Image.new("RGBA", (5, 5))
        d = ImageDraw.Draw(img)
        d.line((2 - r, 2, 2 + r, 2), (255, 245, 200, 255))
        d.line((2, 2 - r, 2, 2 + r), (255, 245, 200, 255))
        frames.append(img)
    return frames

if __name__ == "__main__":
    calm = ((40, 128, 146, 255), (28, 92, 116, 255), (18, 60, 84, 255))
    save(ribbon(*calm), "ribbon_pause")
    save(cushion(), "cushion")
    save(strip(campfire()), "campfire")
    save(crescent(), "crescent")
    save(snore(), "snore")
    save(strip(glint()), "glint")
    faded = ((96, 92, 130, 255), (70, 64, 100, 255), (48, 42, 72, 255), ((158, 154, 188, 255), (120, 114, 150, 255)))
    save(ribbon(*faded, torn=True), "ribbon_lost")
    save(block(), "block")
    save(strip(rain_cloud()), "rain_cloud")
    save(strip(broken_heart()), "broken_heart")
    save(cross(), "cross")
    save(drop(), "drop")
    save(bulb(), "bulb")
    save(ribbon(), "ribbon")
    save(rays(), "rays")
    save(podium(), "podium")
    save(strip([badge(color, draw, won) for won in (True, False) for color, draw in BADGES]), "badges")
    save(socket(), "socket")
    save(strip(confetti()), "confetti")
    save(stamp("PARFAIT !"), "stamp")
    save(stamp("PERFECT!"), "stamp_en")
