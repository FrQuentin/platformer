"""Dessine Barnabe, l'escargot voyageur, dans assets/snail.png (pip install
pillow). Une ligne par monde ou on le croise : la prairie, le pic gele, le bois
hante, la lune, le chateau, le neon, l'ile. Dans chaque ligne, l'ordre de `image`
(src/chatter/snail.rs) : il respire x4, cligne, parle x2, rentre dans sa
coquille. Tout en bas, le signe au-dessus de sa tete, x2, puis ses tapis, larges
de deux cases. Il regarde a droite."""
from PIL import Image, ImageDraw

W, H = 30, 28
INK = (42, 28, 46, 255)

def rgb(text):
    return tuple(int(text[i:i + 2], 16) for i in (0, 2, 4)) + (255,)

SKIN, LIGHT, SHADE = rgb("e8c48c"), rgb("f8e0b0"), rgb("bc8c60")
SHELL, GLOW, DARK, LINE = rgb("c8643c"), rgb("f09a5a"), rgb("8c3c34"), rgb("6c2c30")
WHITE, GREY = rgb("fffaf0"), rgb("d0c8d4")
WOOD, GOLD, FLAME = rgb("7a4c34"), rgb("ffc83c"), rgb("fff2a0")

def outlined(image):
    out = image.copy()
    for y in range(H):
        for x in range(W):
            if image.getpixel((x, y))[3]:
                continue
            near = [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)]
            if any(0 <= a < W and 0 <= b < H and image.getpixel((a, b))[3] for a, b in near):
                out.putpixel((x, y), INK)
    return out

def dots(image, color, *places):
    for place in places:
        image.putpixel(place, color)

def shell(d, image, y):
    """Ronde, eclairee en haut a gauche, avec sa spirale."""
    d.ellipse((4, 9 + y, 18, 23 + y), DARK)
    d.ellipse((4, 9 + y, 17, 21 + y), SHELL)
    d.ellipse((6, 10 + y, 12, 14 + y), GLOW)
    d.arc((6, 11 + y, 16, 21 + y), 200, 110, LINE)
    d.arc((8, 13 + y, 14, 19 + y), 20, 290, LINE)
    dots(image, LINE, (11, 16 + y), (12, 16 + y))

def lantern(d, image, y, lit):
    """Au bout d'un baton, plante dans son sac."""
    d.line((5, 12 + y, 3, 4 + y), WOOD)
    d.line((3, 4 + y, 1, 4 + y), WOOD)
    d.rectangle((1, 6 + y, 3, 9 + y), GOLD)
    dots(image, FLAME if lit else GOLD, (2, 7 + y), (2, 8 + y))
    dots(image, WOOD, (2, 5 + y))

def bag(d, y, world):
    """Son sac de couchage, roule sur la coquille."""
    cloth, light = {3: ("9ca8c4", "e4ecff"), 5: ("c83cb4", "ff8ce8"),
                    6: ("f08c3c", "ffd078")}.get(world, ("4c8c7c", "78bca0"))
    d.rectangle((7, 6 + y, 15, 8 + y), rgb(cloth))
    d.line((7, 6 + y, 15, 6 + y), rgb(light))
    for x in (9, 13):
        d.line((x, 6 + y, x, 9 + y), WOOD)

def snail(world, breath=0, sway=0, blink=False, mouth=0, hidden=False, lit=True):
    image = Image.new("RGBA", (W, H))
    d = ImageDraw.Draw(image)
    down = 3 if hidden else breath
    lantern(d, image, down, lit)
    bag(d, down, world)
    if hidden:
        shell(d, image, 3)
        # Deux yeux, dans le noir de l'entree.
        d.ellipse((13, 18, 18, 25), LINE)
        dots(image, WHITE, (15, 21), (17, 21))
        image = outlined(image)
        return image
    # Le pied, puis le cou.
    d.polygon([(2, 26), (6, 23), (20, 23), (25, 24), (26, 26)], SKIN)
    d.line((2, 26, 26, 26), SHADE)
    d.polygon([(18, 25), (19, 15 + breath), (24, 15 + breath), (25, 25)], SKIN)
    d.line((18, 24, 19, 18 + breath), SHADE)
    shell(d, image, 1 + breath)
    # La tete.
    top = 11 + breath
    d.ellipse((18, top, 26, top + 7), SKIN)
    d.line((20, top + 1, 23, top + 1), LIGHT)
    # Les yeux, au bout de leurs tiges.
    for x, lean in ((20, sway), (24, sway)):
        d.line((x, top, x + lean, top - 4), SKIN)
        d.rectangle((x + lean - 1, top - 6, x + lean + 1, top - 4), SKIN if blink else WHITE)
        if blink:
            d.line((x + lean - 1, top - 4, x + lean + 1, top - 4), INK)
        else:
            d.line((x + lean, top - 5, x + lean, top - 4), INK)
    # Sa grosse moustache blanche.
    d.rectangle((21, top + 4, 27, top + 5), WHITE)
    dots(image, WHITE, (20, top + 5), (27, top + 6), (20, top + 6))
    dots(image, GREY, (22, top + 5), (25, top + 5))
    dots(image, rgb("f0907c"), (19, top + 4))
    if mouth:
        d.rectangle((22, top + 6, 24, top + 5 + mouth), rgb("8c2c3c"))
    if world == 0:  # une fleur derriere l'oreille
        dots(image, rgb("ff8cb4"), (19, top), (18, top + 1), (20, top + 1), (19, top + 2))
        dots(image, GOLD, (19, top + 1))
    if world == 1:  # une echarpe de laine
        d.rectangle((18, top + 8, 25, top + 9), rgb("dc3c50"))
        d.rectangle((18, top + 9, 20, top + 12), rgb("b42c44"))
        dots(image, WHITE, (20, top + 8), (23, top + 8))
        # et de la neige sur ses affaires
        d.line((7, 5 + breath, 14, 5 + breath), rgb("f4faff"))
    if world == 2:  # une petite cape contre les courants d'air
        d.polygon([(17, top + 8), (25, top + 7), (26, top + 9), (17, top + 11)], rgb("7c50b4"))
        dots(image, GOLD, (24, top + 8))
    if world == 5:  # des lunettes de soleil, une par oeil
        for x in (19 + sway, 23 + sway):
            d.rectangle((x, top - 6, x + 2, top - 4), rgb("3c2c5c"))
            dots(image, rgb("5cf0ff"), (x, top - 6), (x + 1, top - 6))
            dots(image, rgb("ff5cd8"), (x + 2, top - 4))
        d.line((18 + sway, top - 6, 26 + sway, top - 6), rgb("5cf0ff"))
    if world == 6:  # un chapeau de paille, pose sur ses yeux
        straw, band = rgb("f4d078"), rgb("dc3c50")
        d.rectangle((19 + sway, top - 10, 25 + sway, top - 8), straw)
        d.line((19 + sway, top - 8, 25 + sway, top - 8), band)
        d.line((16 + sway, top - 7, 27 + sway, top - 7), straw)
        d.line((20 + sway, top - 10, 22 + sway, top - 10), rgb("fff0b0"))
    image = outlined(image)
    if world == 3:  # un bocal a poissons, pour respirer
        glass = Image.new("RGBA", (W, H))
        g = ImageDraw.Draw(glass)
        g.ellipse((15, top - 9, 29, top + 9), (170, 214, 255, 70), (214, 236, 255, 255))
        g.line((18, top - 4, 18, top + 1), WHITE)
        g.line((19, top - 6, 20, top - 7), WHITE)
        g.rectangle((17, top + 9, 27, top + 10), rgb("9ca8c4"))
        image.alpha_composite(glass)
    return image

def sign(up):
    """Trois points dans une bulle : il a quelque chose a dire."""
    image = Image.new("RGBA", (W, H))
    d = ImageDraw.Draw(image)
    y = 12 - up
    d.rectangle((9, y, 20, y + 6), WHITE)
    d.line((9, y + 6, 20, y + 6), rgb("cce8c4"))
    dots(image, WHITE, (14, y + 7), (15, y + 7), (14, y + 8))
    for x in (11, 14, 17):
        d.rectangle((x, y + 2, x + 1, y + 3), rgb("4c9c5c"))
    return outlined(image)

# Le tissu, son ombre, le motif et les franges.
RUGS = [("dc4c54", "a8343f", "fff0d8", "ffe0a0"),  # la prairie : a carreaux
        ("4c84c8", "345c98", "f4faff", "f4faff"),  # le pic gele : de la laine
        ("7c50b4", "543484", "ffc83c", "e0b048"),  # le bois hante : des lunes
        ("b4c0dc", "7c88a8", "f4f8ff", "f4f8ff"),  # la lune : une couverture de survie
        ("7c4440", "542c30", "a87858", "a87858"),  # le chateau : use, et rapiece
        ("342460", "ff5cd8", "5cf0ff", "5cf0ff"),  # le neon : il brille
        ("ff9c44", "d06c2c", "fffaf0", "fffaf0")]  # l'ile : une serviette de plage
RUG_W, THICK = 46, 7

def rug(world):
    """Pose a plat, vu d'un peu au-dessus : le bord de devant est plus large."""
    wide = 2 * (W + 2) - 2
    image = Image.new("RGBA", (wide, H))
    cloth, shade, motif, fringe = map(rgb, RUGS[world])
    left, top = (wide - RUG_W) // 2, H - 1 - THICK
    for y in range(THICK):
        inset = max(0, 4 - y)
        for x in range(inset, RUG_W - inset):
            across, edge = x - inset, RUG_W - inset - 1 - x
            if min(across, edge) < 2:
                # Des franges : un fil sur deux.
                color = fringe if y % 2 == 0 else None
            elif y == THICK - 1:
                color = shade
            elif min(across, edge) in (3, 4) or y == 0:
                color = motif
            elif world == 0:
                color = motif if (x // 3 + y // 2) % 2 else cloth
            elif world == 1:
                color = motif if (x + abs(y - 3)) % 7 == 0 else cloth
            elif world == 3:
                color = motif if (x + 2 * y) % 8 < 2 else cloth
            elif world == 4:
                color = motif if 9 <= x <= 14 and 2 <= y <= 4 else cloth
                if (x, y) in ((33, 2), (34, 2), (34, 3), (24, 4)):
                    color = shade
            elif world == 5:
                color = shade if (x + y) % 8 == 0 or (x - y) % 8 == 0 else cloth
            elif world == 6:
                color = motif if (x // 5) % 2 else cloth
            else:
                color = motif if (x % 9, y) in ((3, 2), (2, 3), (3, 4)) else cloth
            if color:
                image.putpixel((left + x, top + y), color)
    # Un trait sombre dessous le detache du sol.
    for x in range(2, RUG_W - 2):
        image.putpixel((left + x, H - 1), INK)
    return image

COLUMNS, WORLDS = 8, len(RUGS)
rows = []
for world in range(WORLDS):
    rows.append([
        snail(world), snail(world, 0, 1), snail(world, 1, 1, lit=False), snail(world, 1),
        snail(world, blink=True), snail(world, 0, 0, mouth=2), snail(world, 1, 1, mouth=1),
        snail(world, hidden=True)])
rows.append([sign(0), sign(1)])
lines = len(rows) + -(-2 * WORLDS // COLUMNS)
# Un pixel vide entoure chaque image.
sheet = Image.new("RGBA", ((W + 2) * COLUMNS, (H + 2) * lines))
for y, row in enumerate(rows):
    for x, image in enumerate(row):
        sheet.paste(image, ((W + 2) * x + 1, (H + 2) * y + 1))
for world in range(WORLDS):
    line, column = divmod(2 * world, COLUMNS)
    sheet.paste(rug(world), ((W + 2) * column + 1, (H + 2) * (len(rows) + line) + 1))
sheet.save("assets/snail.png")
print("assets/snail.png", sheet.size)
