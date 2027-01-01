"""Dessine assets/door.png : la porte de chaque monde, eteinte, allumee, puis de
plus en plus ouverte, dans l'ordre de `Theme::row` (src/level.rs). Chaque image
fait 28x36.
Pour regenerer : python3 generate_doors.py (necessite pillow)"""
import math
from PIL import Image, ImageDraw

def rgb(text, alpha=255):
    return tuple(int(text[i:i + 2], 16) for i in (0, 2, 4)) + (alpha,)

INK = rgb("231928")
CELL = (28, 36)

def new(size=CELL):
    return Image.new("RGBA", size)

def outline(img, color=INK):
    """Un contour d'un pixel autour du dessin."""
    out = img.copy()
    for y in range(img.height):
        for x in range(img.width):
            near = [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]
            inside = lambda p: 0 <= p[0] < img.width and 0 <= p[1] < img.height
            if img.getpixel((x, y))[3] == 0 and any(inside(p) and img.getpixel(p)[3] for p in near):
                out.putpixel((x, y), color)
    return out

def sheet(rows, cell):
    """Un pixel transparent autour de chaque image."""
    w, h = cell[0] + 2, cell[1] + 2
    out = Image.new("RGBA", (w * len(rows[0]), h * len(rows)))
    for y, row in enumerate(rows):
        for x, img in enumerate(row):
            out.paste(img, (x * w + 1, y * h + 1))
    return out

def start():
    img = new()
    return img, ImageDraw.Draw(img)

def arch(d, box, color):
    """Un rectangle au sommet arrondi."""
    left, top, right, bottom = box
    width = right - left
    d.ellipse((left, top, right, top + width), fill=color)
    d.rectangle((left, top + width // 2, right, bottom), fill=color)

def planks(d, columns, top, color):
    for x in columns:
        d.line((x, top, x, 34), fill=color)

def dots(d, places, color):
    for place in places:
        d.point(place, fill=color)

def meadow(lit):
    """Une porte ronde et verte dans un tronc, avec des feuilles et des fleurs."""
    img, d = start()
    arch(d, (2, 3, 25, 34), rgb("7a4a26"))
    arch(d, (3, 4, 24, 34), rgb("a0683a"))
    for y in (17, 23, 29):  # l'ecorce
        d.line((3, y, 4, y), fill=rgb("7a4a26"))
        d.line((23, y + 2, 24, y + 2), fill=rgb("7a4a26"))
    arch(d, (5, 7, 22, 34), INK)
    arch(d, (6, 8, 21, 34), rgb("4a9a46"))
    planks(d, (9, 13, 17), 9, rgb("34783a"))
    d.line((8, 11, 10, 9), fill=rgb("78c85a"))
    for y in (22, 31):
        d.line((6, y, 21, y), fill=rgb("2a5c34"))
    # Une fenetre en coeur.
    shine = rgb("fff08c" if lit else "e0a83c")
    heart = ["0110110", "1111111", "1111111", "0111110", "0011100", "0001000"]
    for y, line in enumerate(heart):
        for x, dot in enumerate(line):
            if dot == "1":
                d.point((10 + x, 13 + y), fill=shine)
    d.point((11, 14), fill=rgb("ffffff"))
    d.rectangle((18, 25, 19, 26), fill=rgb("ffcd28"))
    leaf, leaf_light = rgb("3c8c3a"), rgb("6cc850")
    for x, y in ((1, 10), (3, 6), (7, 3), (11, 1), (15, 1), (19, 3), (22, 7), (23, 11)):
        d.ellipse((x, y, x + 4, y + 3), fill=leaf)
        d.line((x + 1, y, x + 2, y), fill=leaf_light)
    for (x, y), color in (((4, 7), "ff78aa"), ((13, 2), "fff5e6"), ((23, 9), "ffc83c")):
        dots(d, ((x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)), rgb(color))
        d.point((x, y), fill=rgb("e08c28"))
    return outline(img)

def cave(lit):
    """Un trou dans la roche, des planches et des cristaux."""
    img, d = start()
    rock, light, dark = rgb("645a78"), rgb("8a80a0"), rgb("463c5a")
    d.polygon(((1, 34), (1, 20), (3, 13), (3, 9), (8, 3), (13, 4), (17, 1), (22, 5), (24, 11), (26, 17), (26, 34)), fill=rock)
    for x, y in ((3, 14), (8, 4), (17, 3), (23, 13), (2, 25), (24, 24)):
        d.line((x, y, x + 2, y), fill=light)
        d.point((x, y + 1), fill=light)
        d.line((x, y + 3, x + 2, y + 3), fill=dark)
    d.polygon(((5, 34), (5, 14), (9, 8), (18, 8), (22, 14), (22, 34)), fill=INK)
    d.polygon(((6, 34), (6, 15), (10, 9), (17, 9), (21, 15), (21, 34)), fill=rgb("7d5a3c"))
    planks(d, (10, 14, 18), 9, rgb("553a28"))
    d.line((6, 31, 21, 16), fill=rgb("553a28"))
    d.line((6, 30, 20, 16), fill=rgb("a07850"))
    d.line((6, 29, 19, 16), fill=rgb("a07850"))
    d.rectangle((17, 25, 18, 26), fill=rgb("ffcd28"))
    edge, body = ("e6ffff", "50e6f0") if lit else ("78c8dc", "328ca8")
    for x, top, bottom in ((2, 27, 34), (5, 30, 34), (23, 25, 34), (20, 31, 34), (13, 0, 5)):
        d.rectangle((x, top + 1, x + 2, bottom), fill=rgb(body))
        d.point((x + 1, top), fill=rgb(body))
        d.line((x, top + 1, x, bottom), fill=rgb(edge))
    return outline(img)

def desert(lit):
    """L'entree d'un temple, sous un soleil d'or."""
    img, d = start()
    sand, light, dark = rgb("d8a050"), rgb("f5d08c"), rgb("a06e32")
    d.polygon(((4, 9), (23, 9), (26, 34), (1, 34)), fill=sand)
    for y in (15, 21, 27):  # les blocs
        d.line((1, y, 26, y), fill=dark)
    d.line((4, 10, 2, 34), fill=light)
    d.rectangle((1, 5, 26, 9), fill=sand)
    d.line((1, 5, 26, 5), fill=light)
    d.line((1, 9, 26, 9), fill=dark)
    for x in range(3, 26, 4):
        d.rectangle((x, 7, x + 1, 8), fill=rgb("2a96a0"))
    img = trim(img, lambda x, y: y > 9 and (x < 3 - (y - 10) // 12 or x > 24 + (y - 10) // 12))
    d = ImageDraw.Draw(img)
    d.rectangle((7, 12, 20, 34), fill=INK)
    d.rectangle((8, 13, 19, 34), fill=rgb("2a96a0"))
    d.line((8, 13, 8, 34), fill=rgb("5ac8c8"))
    d.line((14, 13, 14, 34), fill=rgb("1c6478"))
    d.rectangle((8, 30, 19, 31), fill=rgb("e0a83c"))
    # Un oeil, au milieu.
    gold = rgb("fff08c" if lit else "e0a83c")
    d.ellipse((9, 17, 18, 23), fill=INK)
    d.ellipse((10, 18, 17, 22), fill=gold)
    d.rectangle((13, 19, 14, 21), fill=INK)
    d.line((11, 24, 11, 26), fill=INK)
    d.line((11, 26, 13, 26), fill=INK)
    d.pieslice((8, 0, 19, 11), 180, 360, fill=gold)
    d.pieslice((10, 2, 17, 9), 180, 360, fill=rgb("ff8c3c" if lit else "c8642d"))
    return outline(img)

def trim(img, outside):
    for y in range(img.height):
        for x in range(img.width):
            if outside(x, y):
                img.putpixel((x, y), (0, 0, 0, 0))
    return img

def ice(lit):
    """Un igloo, avec de la neige et des stalactites."""
    img, d = start()
    block, light, dark = rgb("8cc8eb"), rgb("d2f0ff"), rgb("5a96c8")
    arch(d, (1, 3, 26, 34), block)
    for y in (16, 22, 28):
        d.line((1, y, 26, y), fill=dark)
        d.line((1, y + 1, 26, y + 1), fill=light)
    for x, y in ((3, 18), (24, 18), (2, 30), (25, 30)):
        d.line((x, y - 1, x, y + 3), fill=dark)
    arch(d, (5, 8, 22, 34), rgb("28508c"))
    arch(d, (6, 9, 21, 34), rgb("5aaae6"))
    d.line((8, 14, 8, 33), fill=rgb("96d2fa"))
    d.line((10, 25, 10, 33), fill=rgb("96d2fa"))
    d.line((19, 14, 19, 33), fill=rgb("3c82c8"))
    # Un flocon.
    flake = rgb("ffffff" if lit else "b4e1fa")
    for way in range(-4, 5):
        d.point((13, 19 + way), fill=flake)
        d.point((13 + way, 19), fill=flake)
        if abs(way) < 4:
            dots(d, ((13 + way, 19 + way), (13 + way, 19 - way)), flake)
    d.point((13, 19), fill=rgb("28508c"))
    d.rectangle((17, 26, 18, 27), fill=rgb("f0faff"))
    snow = rgb("ffffff")
    for x, y, width in ((1, 10, 5), (3, 6, 6), (7, 3, 7), (13, 3, 7), (18, 6, 6), (21, 10, 5)):
        d.ellipse((x, y, x + width, y + 4), fill=snow)
        d.line((x + 1, y + 4, x + width - 1, y + 4), fill=rgb("c8e6fa"))
    for x, long in ((8, 3), (11, 5), (15, 3), (18, 4)):
        d.line((x, 8, x, 8 + long), fill=rgb("e6faff"))
    return outline(img)

def clouds(lit):
    """Un portail dore, entre deux nuages."""
    img, d = start()
    gold, light, dark = rgb("f0be46"), rgb("ffe696"), rgb("b47d28")
    arch(d, (4, 5, 23, 34), gold)
    arch(d, (6, 7, 21, 34), rgb("5a78c8"))
    arch(d, (7, 8, 20, 34), rgb("9bc3f5" if lit else "82aae6"))
    for x in (9, 12, 15, 18):
        d.line((x, 9, x, 34), fill=gold)
        d.line((x + 1, 10, x + 1, 34), fill=dark)
    d.line((13, 7, 13, 34), fill=INK)
    for y in (20, 31):
        d.line((7, y, 20, y), fill=light)
        d.line((7, y + 1, 20, y + 1), fill=dark)
    d.rectangle((15, 24, 16, 26), fill=rgb("fff5c8"))
    # Une etoile, tout en haut.
    star = rgb("fffadc" if lit else "ffd23c")
    for y, (left, right) in enumerate(((13, 13), (13, 13), (12, 14), (10, 16), (11, 15), (11, 15), (10, 16))):
        d.line((left, 1 + y, right, 1 + y), fill=star)
    puff, shade = rgb("ffffff"), rgb("cdbef0")
    for x, y, size in ((0, 26, 7), (3, 29, 6), (1, 20, 5), (20, 26, 7), (18, 29, 6), (21, 20, 5)):
        d.ellipse((x, y, x + size, min(y + size, 34)), fill=puff)
    for x in (1, 2, 3, 4, 5, 6, 7, 8, 19, 20, 21, 22, 23, 24, 25, 26):
        d.line((x, 33, x, 34), fill=shade)
    return outline(img)

def factory(lit):
    """Un sas en metal, des bandes jaunes et un voyant."""
    img, d = start()
    steel, light, dark = rgb("6e7887"), rgb("a0aab9"), rgb("414855")
    d.rectangle((1, 4, 26, 34), fill=steel)
    d.line((1, 4, 26, 4), fill=light)
    d.line((1, 4, 1, 34), fill=light)
    d.rectangle((2, 5, 25, 9), fill=INK)
    for y in range(5, 10):  # attention !
        for x in range(2, 26):
            if (x + y) % 6 < 3:
                d.point((x, y), fill=rgb("ffc828"))
    d.rectangle((5, 11, 22, 34), fill=INK)
    d.rectangle((6, 12, 21, 34), fill=rgb("8c96a5"))
    d.rectangle((13, 12, 14, 34), fill=INK)
    for left in (6, 15):
        d.line((left, 12, left, 34), fill=rgb("bec8d2"))
        for y in (22, 26, 30):
            d.line((left + 1, y, left + 6, y), fill=dark)
            d.line((left + 1, y + 1, left + 6, y + 1), fill=rgb("bec8d2"))
        d.rectangle((left + 1, 14, left + 5, 18), fill=dark)
        d.rectangle((left + 2, 15, left + 4, 17), fill=rgb("ffbe50" if lit else "965a32"))
    dots(d, ((3, 12), (3, 32), (24, 12), (24, 32)), rgb("dce6f0"))
    d.rectangle((23, 20, 25, 25), fill=INK)
    d.point((24, 21), fill=rgb("5a2828" if lit else "ff5046"))
    d.point((24, 24), fill=rgb("78ff78" if lit else "285a32"))
    # Un gyrophare.
    d.rectangle((11, 3, 16, 3), fill=dark)
    d.rectangle((12, 1, 15, 2), fill=rgb("ff8c5a" if lit else "b43c32"))
    return outline(img)

def space(lit):
    """Le sas d'une fusee, avec un grand hublot."""
    img, d = start()
    hull, light, dark = rgb("d2dceb"), rgb("ffffff"), rgb("8c9bb9")
    d.polygon(((1, 34), (1, 8), (7, 2), (20, 2), (26, 8), (26, 34)), fill=hull)
    d.line((1, 8, 7, 2), fill=light)
    d.line((7, 2, 20, 2), fill=light)
    d.line((26, 9, 26, 34), fill=dark)
    d.polygon(((4, 34), (4, 10), (9, 5), (18, 5), (23, 10), (23, 34)), fill=INK)
    d.polygon(((5, 34), (5, 11), (9, 6), (18, 6), (22, 11), (22, 34)), fill=rgb("5f6e96"))
    d.line((5, 12, 5, 34), fill=rgb("8296be"))
    d.ellipse((7, 9, 20, 22), fill=hull)
    d.ellipse((9, 11, 18, 20), fill=INK)
    d.ellipse((10, 12, 17, 19), fill=rgb("5ae6ff" if lit else "3278aa"))
    d.line((11, 15, 13, 13), fill=rgb("ffffff"))
    d.rectangle((5, 25, 22, 26), fill=rgb("ff783c"))
    d.rectangle((5, 27, 22, 27), fill=rgb("b4462d"))
    d.rectangle((11, 30, 16, 31), fill=INK)  # la poignee
    d.line((11, 30, 16, 30), fill=light)
    for index, y in enumerate((13, 19, 25, 31)):
        on = (index % 2 == 0) == lit
        color = rgb("78ffb4" if on else "468c78")
        d.rectangle((2, y, 2, y + 1), fill=color)
        d.rectangle((25, y, 25, y + 1), fill=color)
    return outline(img)

def candy(lit):
    """Du pain d'epice, du glacage, et deux sucres d'orge."""
    img, d = start()
    arch(d, (3, 3, 24, 34), rgb("b46e3c"))
    for left in (1, 23):
        for y in range(12, 35):
            for x in range(left, left + 4):
                d.point((x, y), fill=rgb("ff4678" if (x + y) % 6 < 3 else "fff5fa"))
    arch(d, (5, 7, 22, 34), INK)
    arch(d, (6, 8, 21, 34), rgb("ff96c3"))
    planks(d, (10, 17), 9, rgb("e66ea5"))
    d.line((8, 12, 8, 33), fill=rgb("ffc8e1"))
    # Une sucette pour fenetre.
    swirl = (rgb("fffafa"), rgb("ff5a8c")) if lit else (rgb("ffd2e6"), rgb("d24678"))
    for y in range(12, 22):
        for x in range(9, 19):
            far = math.hypot(x - 13.5, y - 16.5)
            if far < 5.2:
                turn = math.atan2(y - 16.5, x - 13.5) / math.tau + far / 9
                d.point((x, y), fill=INK if far > 4.4 else swirl[int(turn * 6) % 2])
    d.ellipse((17, 25, 19, 27), fill=rgb("5ad2e6"))
    d.point((17, 25), fill=rgb("ffffff"))
    icing = rgb("ffffff")
    for x, y in ((1, 10), (3, 6), (7, 3), (11, 2), (15, 3), (19, 6), (21, 10)):
        d.ellipse((x, y, x + 5, y + 4), fill=icing)
    for (x, y), color in (((4, 9), "ffc83c"), ((8, 5), "5ad2e6"), ((13, 4), "ff5a8c"), ((19, 5), "78dc64"), ((23, 10), "b478f0")):
        d.rectangle((x, y, x + 1, y + 1), fill=rgb(color))
    return outline(img)

def ocean(lit):
    """Un coquillage au-dessus d'une ecoutille, et du corail."""
    img, d = start()
    d.rectangle((3, 11, 24, 34), fill=rgb("c8b478"))
    d.line((3, 11, 3, 34), fill=rgb("ebdca5"))
    d.rectangle((5, 13, 22, 34), fill=INK)
    d.rectangle((6, 14, 21, 34), fill=rgb("28828c"))
    d.line((6, 14, 6, 34), fill=rgb("50b4b4"))
    for x, y in ((8, 16), (19, 16), (8, 32), (19, 32)):  # les rivets
        d.point((x, y), fill=rgb("a0e6dc"))
    d.ellipse((8, 17, 19, 28), fill=rgb("c8965a"))
    d.ellipse((10, 19, 17, 26), fill=rgb("82faf0" if lit else "3cb4be"))
    d.line((13, 17, 13, 28), fill=rgb("966432"))
    d.line((8, 22, 19, 22), fill=rgb("966432"))
    d.line((11, 21, 12, 20), fill=rgb("ffffff"))
    # Le coquillage, avec sa perle.
    d.pieslice((2, 1, 25, 24), 180, 360, fill=rgb("ff9b91"))
    d.rectangle((2, 11, 25, 12), fill=rgb("d26e78"))
    for x in (4, 9, 18, 23):
        d.line((13 if x < 13 else 14, 12, x, 5 if x in (9, 18) else 9), fill=rgb("d26e78"))
    d.line((13, 2, 13, 11), fill=rgb("ffcdc3"))
    d.ellipse((10, 7, 17, 14), fill=rgb("a04660"))
    d.ellipse((11, 8, 16, 13), fill=rgb("ffffff" if lit else "e6dcf0"))
    d.point((15, 12), fill=rgb("bea0d2"))
    coral, coral_light = rgb("e6466e"), rgb("ff82a0")
    for x, side in ((2, 1), (25, -1)):
        d.line((x, 24, x, 34), fill=coral)
        d.line((x + side, 29, x + side, 34), fill=coral)
        d.line((x + 2 * side, 26, x + 2 * side, 30), fill=coral)
        dots(d, ((x, 24), (x + 2 * side, 26)), coral_light)
    return outline(img)

def neon(lit):
    """Un ecran noir, borde de tubes qui changent de couleur."""
    img, d = start()
    cyan, pink = rgb("28e6fa"), rgb("fa3cc8")
    one, two = (cyan, pink) if lit else (pink, cyan)
    d.polygon(((1, 34), (1, 6), (5, 2), (22, 2), (26, 6), (26, 34)), fill=rgb("1e1441"))
    d.line(((3, 34), (3, 7), (6, 4), (21, 4), (24, 7), (24, 34)), fill=one)
    d.rectangle((6, 8, 21, 34), fill=rgb("0f0a28"))
    d.line(((6, 34), (6, 8), (21, 8), (21, 34)), fill=two)
    for y in range(11, 34, 3):  # l'image de l'ecran
        d.line((8, y, 19, y), fill=rgb("2d1e64"))
    # Une fleche vers la porte.
    for step in range(5):
        for shift in (0, 6):
            d.line((13 - step, 13 + step + shift, 14 + step, 13 + step + shift), fill=rgb("0f0a28"))
            dots(d, ((13 - step, 13 + step + shift), (14 + step, 13 + step + shift)), one if shift else two)
    d.rectangle((17, 27, 19, 30), fill=rgb("5028b4"))
    d.point((18, 28), fill=rgb("fafa78"))
    dots(d, ((1, 12), (1, 20), (1, 28), (26, 12), (26, 20), (26, 28)), rgb("7850f0"))
    return outline(img)

def castle(lit):
    """Une tour a creneaux, deux torches et une porte cloutee."""
    img, d = start()
    brick, light, dark = rgb("784650"), rgb("a0646e"), rgb("502d3c")
    for x in (1, 7, 13, 19):
        d.rectangle((x, 1, x + 3 + (x == 19), 5), fill=brick)
        d.line((x, 1, x + 3 + (x == 19), 1), fill=light)
    d.rectangle((1, 5, 26, 34), fill=brick)
    d.rectangle((23, 1, 26, 5), fill=brick)
    d.line((23, 1, 26, 1), fill=light)
    for x in (5, 11, 17):
        d.rectangle((x, 1, x + 1, 4), fill=(0, 0, 0, 0))
    for index, y in enumerate(range(7, 35, 4)):
        d.line((1, y, 26, y), fill=dark)
        for x in range(4 - 3 * (index % 2), 27, 6):
            d.line((x, y, x, y + 3), fill=dark)
    arch(d, (6, 10, 21, 34), INK)
    arch(d, (7, 11, 20, 34), rgb("8c2d32"))
    planks(d, (10, 13, 17), 12, rgb("641e28"))
    iron = rgb("464155")
    for y in (18, 25, 32):
        d.rectangle((7, y, 20, y + 1), fill=iron)
        dots(d, ((8, y), (12, y), (15, y), (19, y)), rgb("aaa5be"))
    d.rectangle((17, 22, 18, 23), fill=rgb("ffcd28"))
    for x in (3, 24):
        d.line((x, 19, x, 23), fill=rgb("3c2828"))
        top = 13 if lit else 14
        d.rectangle((x - 1, top + 2, x + 1, 18), fill=rgb("ff8c28"))
        d.line((x, top, x, 18), fill=rgb("ffe678"))
    return outline(img)

def island(lit):
    """Une hutte : un toit de paille, des bambous et un masque."""
    img, d = start()
    bamboo, light, dark = rgb("aabe50"), rgb("d7e682"), rgb("6e8232")
    d.rectangle((5, 10, 22, 34), fill=INK)
    d.rectangle((7, 11, 20, 34), fill=rgb("a5693c"))
    planks(d, (7, 20), 11, rgb("7d4b2d"))
    for left in (3, 21):
        d.rectangle((left, 10, left + 3, 34), fill=bamboo)
        d.line((left, 10, left, 34), fill=light)
        for y in (16, 23, 30):
            d.line((left, y, left + 3, y), fill=dark)
    # Le masque : des yeux qui brillent, un nez et des dents.
    eye = rgb("fff08c" if lit else "f0a03c")
    for left in (8, 15):
        d.rectangle((left, 15, left + 4, 18), fill=INK)
        d.rectangle((left + 1, 16, left + 3, 17), fill=eye)
        d.line((left, 13, left + 4, 13), fill=rgb("e65046"))
    d.rectangle((13, 17, 14, 23), fill=rgb("d29155"))
    d.rectangle((12, 22, 15, 23), fill=rgb("d29155"))
    d.rectangle((9, 26, 18, 30), fill=INK)
    for x in (10, 13, 16):
        d.rectangle((x, 26, x + 1, 27), fill=rgb("fffae6"))
        d.rectangle((x, 29, x + 1, 30), fill=rgb("fffae6"))
    d.line((8, 32, 19, 32), fill=rgb("32aaa0"))
    straw, straw_light, straw_dark = rgb("e1b450"), rgb("fadc82"), rgb("aa7d2d")
    d.polygon(((13, 1), (14, 1), (26, 11), (1, 11)), fill=straw)
    for x in range(1, 27, 3):
        d.line((x, 11, x, 12 + x % 2), fill=straw)
        d.line((x + 1, 10, 13, 3), fill=straw_dark if x % 2 else straw_light)
    d.rectangle((11, 1, 16, 2), fill=straw_dark)
    return outline(img)

def haunted(lit):
    img = new((28, 36))
    d = ImageDraw.Draw(img)
    stone, stone_light, stone_dark = rgb("6c6488"), rgb("8e86ac"), rgb("4a4366")
    d.ellipse((1, 1, 26, 26), fill=stone)
    d.rectangle((1, 13, 26, 34), fill=stone)
    for x, y in [(2, 16), (3, 24), (2, 31), (23, 14), (22, 21), (23, 29), (6, 6), (18, 4), (12, 2)]:
        d.rectangle((x, y, x + 2, y + 1), fill=stone_light)
        d.line((x, y + 3, x + 3, y + 3), fill=stone_dark)
    d.ellipse((5, 5, 22, 22), fill=INK)
    d.rectangle((5, 13, 22, 34), fill=INK)
    wood, wood_dark = rgb("7a4a34"), rgb("5a3226")
    d.ellipse((6, 6, 21, 21), fill=wood)
    d.rectangle((6, 14, 21, 34), fill=wood)
    for x in (9, 13, 17):
        d.line((x, 7, x, 34), fill=wood_dark)
    for y in (18, 29):  # ferrures
        d.rectangle((6, y, 21, y + 1), fill=rgb("3c3650"))
    # Une fenetre en croissant de lune, et la poignee.
    shine = rgb("d2a0ff" if lit else "8a5ac8")
    d.ellipse((10, 9, 17, 16), fill=INK)
    d.ellipse((11, 10, 16, 15), fill=shine)
    d.ellipse((13, 9, 17, 13), fill=INK)
    d.rectangle((18, 24, 19, 25), fill=rgb("ffcd28"))
    return outline(img)

def pirate(lit):
    """Des planches, un cadre de laiton et un hublot."""
    img = new((28, 36))
    d = ImageDraw.Draw(img)
    brass, brass_dark = rgb("e0a83c"), rgb("9a6a24")
    d.rectangle((2, 2, 25, 34), fill=rgb("5f3b26"))
    d.rectangle((3, 3, 24, 34), fill=rgb("a87048"))
    d.rectangle((5, 5, 22, 34), fill=INK)
    d.rectangle((6, 6, 21, 34), fill=rgb("8a5a38"))
    for x in (9, 13, 17):
        d.line((x, 6, x, 34), fill=rgb("5f3b26"))
    for y in (22, 31):  # ferrures
        d.rectangle((6, y, 21, y + 1), fill=brass_dark)
        for x in (7, 20):
            d.point((x, y), fill=brass)
    d.ellipse((8, 8, 19, 19), fill=brass)
    d.ellipse((9, 9, 19, 19), fill=brass_dark)
    d.ellipse((10, 10, 17, 17), fill=rgb("ffd66e" if lit else "c8823c"))
    d.line((11, 13, 13, 11), fill=rgb("fff6d2" if lit else "e8b064"))
    d.rectangle((18, 26, 19, 27), fill=rgb("ffcd28"))
    return outline(img)

# Ce qui bouge dans chaque porte : la forme du battant, puis sa facon de s'ouvrir.
# "swing" : il tourne sur ses gonds, a gauche. "double" : deux battants.
# "slide" : deux panneaux rentrent dans les murs.
def rounded(box):
    return lambda d: arch(d, box, 255)

def square(box):
    return lambda d: d.rectangle(box, fill=255)

def cut(*corners):
    return lambda d: d.polygon(corners, fill=255)

LEAVES = {
    meadow: (rounded((6, 8, 21, 34)), "swing"),
    cave: (cut((6, 34), (6, 15), (10, 9), (17, 9), (21, 15), (21, 34)), "swing"),
    desert: (square((8, 13, 19, 34)), "slide"),
    ice: (rounded((6, 9, 21, 34)), "swing"),
    haunted: (rounded((6, 6, 21, 34)), "swing"),
    clouds: (rounded((7, 8, 20, 34)), "double"),
    factory: (square((6, 12, 21, 34)), "slide"),
    space: (cut((5, 34), (5, 11), (9, 6), (18, 6), (22, 11), (22, 34)), "slide"),
    candy: (rounded((6, 8, 21, 34)), "swing"),
    ocean: (square((6, 14, 21, 34)), "swing"),
    neon: (square((7, 9, 20, 34)), "slide"),
    castle: (rounded((7, 11, 20, 34)), "double"),
    island: (square((7, 14, 20, 34)), "swing"),
    pirate: (square((6, 6, 21, 34)), "swing"),
}

# Ce qui depasse devant le battant ne bouge pas avec lui : des rectangles, et
# les couleurs qui en font partie.
FRONT = {
    cave: (((5, 29, 7, 34), (20, 30, 22, 34)), ("e6ffff", "50e6f0", "231928")),
    ice: (((6, 9, 21, 13),), ("ffffff", "c8e6fa", "e6faff")),
    clouds: (((7, 26, 10, 34), (18, 26, 20, 34)), ("ffffff", "cdbef0")),
    candy: (((6, 8, 21, 11),), ("ffffff", "ffc83c", "5ad2e6", "ff5a8c", "78dc64")),
    meadow: (((6, 8, 9, 11), (18, 8, 21, 11)), ("3c8c3a", "6cc850")),
    ocean: (((9, 14, 18, 14),), ("a04660", "ffffff", "e6dcf0")),
}

# La part du battant encore visible, a chaque image.
TURNS = (0.8, 0.5, 0.28, 0.16)
SLIDES = (0.75, 0.45, 0.2, 0.08)

def leaf_mask(door, img):
    mask = Image.new("L", CELL)
    shape, _ = LEAVES[door]
    shape(ImageDraw.Draw(mask))
    boxes, colors = FRONT.get(door, ((), ()))
    colors = [rgb(color) for color in colors]
    for left, top, right, bottom in boxes:
        for y in range(top, bottom + 1):
            for x in range(left, right + 1):
                if img.getpixel((x, y)) in colors:
                    mask.putpixel((x, y), 0)
    return mask

def shade(color, by):
    return tuple(int(c * by) for c in color[:3]) + (255,)

def opened(door, step):
    """La porte ouverte un peu plus a chaque etape."""
    img = door(True)
    mask = leaf_mask(door, img)
    _, way = LEAVES[door]
    left, _, right, bottom = mask.getbbox()
    right, bottom = right - 1, bottom - 1
    out = img.copy()
    # Derriere, il fait noir, avec un peu de lumiere sur le sol.
    for y in range(CELL[1]):
        for x in range(CELL[0]):
            if mask.getpixel((x, y)):
                near = max(0, y - bottom + 5)
                out.putpixel((x, y), rgb(("0e0a16", "0e0a16", "15101f", "1e172b", "2b2139", "3a2d49")[near]))

    def put(x, y, color):
        if mask.getpixel((x, y)):
            out.putpixel((x, y), color)

    def turn(hinge, free, part, by):
        """Un battant qui tourne : ses colonnes se serrent contre les gonds."""
        side = 1 if free > hinge else -1
        width = abs(free - hinge) + 1
        shown = max(2, round(width * part))
        for i in range(shown):
            source = hinge + side * min(width - 1, int((i + 0.5) * width / shown))
            # Le bord libre vient vers nous : on voit sa tranche.
            edge = i == shown - 1
            rows = [y for y in range(CELL[1]) if mask.getpixel((source, y))]
            for y in rows:
                color = img.getpixel((source, y))
                put(hinge + side * i, y, INK if edge else shade(color, by))

    if way == "swing":
        turn(left, right, TURNS[step], 1 - 0.1 * (step + 1))
    elif way == "double":
        middle = (left + right) // 2
        turn(left, middle, TURNS[step], 1 - 0.1 * (step + 1))
        turn(right, middle + 1, TURNS[step], 1 - 0.1 * (step + 1))
    else:
        middle = (left + right) // 2
        gone = round((middle - left + 1) * (1 - SLIDES[step]))
        for y in range(CELL[1]):
            for x in range(left, middle - gone + 1):
                if mask.getpixel((x + gone, y)):
                    put(x, y, INK if x == middle - gone else img.getpixel((x + gone, y)))
            for x in range(middle + 1 + gone, right + 1):
                if mask.getpixel((x - gone, y)):
                    put(x, y, INK if x == middle + 1 + gone else img.getpixel((x - gone, y)))
    return out

# L'ordre de `Theme::row`.
DOORS = [meadow, cave, desert, ice, haunted, clouds, factory, space, candy, ocean, neon, castle, island, pirate]

if __name__ == "__main__":
    row = []
    for door in DOORS:
        row += [door(False), door(True)] + [opened(door, step) for step in range(len(TURNS))]
    sheet([row], CELL).save("assets/door.png")
