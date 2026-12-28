"""Dessine les blocs et les plateformes (pip install pillow) :
- assets/blocks.png : huit images par ligne (bloc "?", bloc mystere, glace,
  tapis roulant), puis une brique par monde et les blocs vides, puis l'acier
  de chaque monde et la TNT (eteinte, allumee) ;
- assets/platforms.png : huit images par ligne, et quatre lignes par sorte de
  plateforme (bout gauche, milieu, bout droit, toute seule) ;
- assets/springs.png et assets/cloud.png.
Les lignes sont nommees dans src/art.rs (`block` et `platform`). A lancer avant
generate_previews.py et generate_achievements.py."""
import math
from PIL import Image, ImageDraw

FRAMES = 8

def rgb(text):
    return tuple(int(text[i:i + 2], 16) for i in (0, 2, 4)) + (255,)

INK, WHITE = rgb("231928"), (255, 255, 255, 255)

def mix(a, b, t):
    return tuple(round(a[i] + (b[i] - a[i]) * t) for i in range(3)) + (255,)

def new(width=16, height=16, color=(0, 0, 0, 0)):
    img = Image.new("RGBA", (width, height), color)
    return img, ImageDraw.Draw(img)

def sheet(name, rows):
    """Autour de chaque case, une copie de son bord : la voisine ne deborde pas."""
    w, h = rows[0][0].size
    img = Image.new("RGBA", ((w + 2) * max(map(len, rows)), (h + 2) * len(rows)))
    for row, frames in enumerate(rows):
        for i, frame in enumerate(frames):
            for y in range(h + 2):
                for x in range(w + 2):
                    source = min(max(x - 1, 0), w - 1), min(max(y - 1, 0), h - 1)
                    img.putpixel(((w + 2) * i + x, (h + 2) * row + y), frame.getpixel(source))
    img.save(f"assets/{name}.png")

def glint(img, at, width, box, strength):
    """Un reflet en diagonale, dans ce cadre."""
    for y in range(box[1], box[3] + 1):
        for x in range(box[0], box[2] + 1):
            if at <= x + y < at + width:
                img.putpixel((x, y), mix(img.getpixel((x, y)), WHITE, strength))

# ---------------------------------------------------------------- Blocs
MARK = [".www.", "ww.ww", "...ww", "..ww.", "..w..", ".....", "..w.."]

def bevel(light, face, low, dark):
    """Un cube : un contour, une arete eclairee, une autre dans l'ombre."""
    img, d = new(color=INK)
    d.rectangle([1, 1, 14, 14], fill=face)
    d.rectangle([1, 9, 14, 14], fill=low)
    for x in range(2, 14, 2):  # le passage de l'un a l'autre
        img.putpixel((x, 8), low)
    d.line([1, 1, 14, 1], fill=light)
    d.line([1, 1, 1, 14], fill=light)
    d.line([2, 14, 14, 14], fill=dark)
    d.line([14, 2, 14, 14], fill=dark)
    return img, d

def rivets(d, color, shine):
    for x in (3, 12):
        for y in (3, 12):
            d.point((x, y), fill=color)
            d.point((x - 1, y - 1), fill=shine)

def lucky(i):
    img, d = bevel(rgb("fff3b0"), rgb("ffcf33"), rgb("f9b21f"), rgb("cf7413"))
    rivets(d, rgb("b05c10"), rgb("ffe884"))
    lift = [0, 0, 0, 0, 0, -1, -1, 0][i]
    for shade in (True, False):
        for y, row in enumerate(MARK):
            for x, c in enumerate(row):
                if c == "w":
                    place = (x + 5 + shade, y + 5 + lift + shade)
                    img.putpixel(place, rgb("a4500f") if shade else WHITE)
    if i < 5:
        glint(img, 2 + 6 * i, 3, (1, 1, 14, 14), 0.6)
    return img

def mystery(i):
    img, d = bevel(rgb("ecc4ff"), rgb("b45cf5"), rgb("9440de"), rgb("5c2299"))
    rivets(d, rgb("511c8c"), rgb("d79bff"))
    # Le signe change de couleur, et des etoiles s'allument autour.
    hues = ["ffffff", "ffe9a0", "ffd45e", "ffb0c8", "ff94d0", "a8e0ff", "8ef0ff", "d0ffe4"]
    for shade in (True, False):
        for y, row in enumerate(MARK):
            for x, c in enumerate(row):
                if c == "w":
                    img.putpixel((x + 5 + shade, y + 5 + shade), rgb("451478") if shade else rgb(hues[i]))
    for k, (x, y) in enumerate([(12, 6), (3, 9), (11, 2), (6, 13)]):
        age = (i - 2 * k) % FRAMES
        if age < 2:
            img.putpixel((x, y), WHITE)
            if age == 0:
                for near in ((x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)):
                    img.putpixel(near, mix(img.getpixel(near), WHITE, 0.45))
    return img

def used(light, face, dark):
    """Vide : un creux, et plus rien qui brille."""
    light, face, dark = map(rgb, (light, face, dark))
    img, d = new(color=INK)
    d.rectangle([1, 1, 14, 14], fill=face)
    d.line([1, 1, 14, 1], fill=light)
    d.line([1, 14, 14, 14], fill=dark)
    d.rectangle([4, 4, 11, 11], fill=mix(face, dark, 0.5))
    d.line([4, 4, 11, 4], fill=dark)
    d.line([4, 4, 4, 11], fill=dark)
    d.line([5, 11, 11, 11], fill=light)
    for p in ((2, 2), (13, 2), (2, 13), (13, 13)):
        d.point(p, fill=dark)
    return img

def ice(i):
    img, d = new(color=rgb("9bdcf7"))
    d.rectangle([0, 10, 15, 15], fill=rgb("82cdf0"))
    for x in range(0, 16, 2):
        img.putpixel((x, 9), rgb("82cdf0"))
    d.rectangle([0, 0, 15, 15], outline=rgb("4f9fd0"))
    d.rectangle([1, 1, 14, 2], fill=rgb("f2fcff"))  # le givre
    for x, tall in ((2, 2), (3, 1), (7, 1), (10, 3), (11, 1), (14, 1)):
        d.line([x, 3, x, 2 + tall], fill=rgb("f2fcff"))
    d.line([1, 3, 1, 14], fill=rgb("c9f0ff"))
    d.line([2, 14, 14, 14], fill=rgb("62b2de"))
    # Une bulle prise dedans, et une felure.
    d.point([(5, 11), (12, 7)], fill=rgb("e4f9ff"))
    d.line([8, 13, 10, 11], fill=rgb("bdeaff"))
    d.line([10, 11, 13, 11], fill=rgb("bdeaff"))
    if i < 5:
        glint(img, 3 + 6 * i, 2, (1, 1, 14, 14), 0.75)
        glint(img, 6 + 6 * i, 1, (1, 1, 14, 14), 0.5)
    return img

def belt(i):
    """Il avance d'un pixel par image, et son motif revient tous les huit."""
    img, d = new(color=rgb("4a5062"))
    d.line([0, 0, 15, 0], fill=INK)
    d.rectangle([0, 1, 15, 5], fill=rgb("2c2f3b"))
    d.line([0, 1, 15, 1], fill=rgb("555b6e"))
    d.line([0, 6, 15, 6], fill=INK)
    for x in range(16):
        k = (x - i) % 8
        for y in range(1, 6):
            if 0 <= k - (2 - abs(y - 3)) < 3:
                img.putpixel((x, y), rgb("ffe27a") if y < 3 else rgb("ffc42e") if y == 3 else rgb("d98a18"))
    d.line([0, 7, 15, 7], fill=rgb("7a8299"))
    d.line([0, 14, 15, 14], fill=rgb("343947"))
    d.line([0, 15, 15, 15], fill=INK)
    for center in (3.5, 11.5):  # les rouleaux tournent avec
        for y in range(8, 14):
            for x in range(int(center - 3), int(center + 4)):
                dx, dy = x - center, y - 10.5
                far = math.hypot(dx, dy)
                if far < 3.1:
                    angle = (math.atan2(dy, dx) - math.pi * i / FRAMES) % math.pi
                    spoke = angle < 0.75 and far > 0.8
                    color = INK if far > 2.6 else rgb("5d6680") if spoke else rgb("c3cbdd")
                    img.putpixel((x, y), color)
    return img

# La brique de chaque monde, dans l'ordre de `Theme::row` (level.rs). Les deux
# derniers mondes ont des caisses.
BRICKS = ["d4683c", "8e7fb4", "dd9a4a", "6fa4dc", "76609c", "a58be8", "b8694a", "7d86ac", "9a5a3e", "e08468", "5b3fc0", "a34450"]

def brick(color):
    base = rgb(color)
    light, pale, dark = mix(base, WHITE, 0.45), mix(base, WHITE, 0.14), mix(base, INK, 0.3)
    joint = mix(base, INK, 0.75)
    img, d = new(color=joint)
    for course in range(2):
        y = 8 * course
        for left in (0, 8) if course == 0 else (-4, 4, 12):
            box = [left, y, left + 6, y + 6]
            d.rectangle(box, fill=pale if (left // 4 + course) % 4 == 0 else base)
            d.line([left, y, left + 6, y], fill=light)
            d.line([left, y, left, y + 5], fill=mix(base, light, 0.5))
            d.line([left + 1, y + 6, left + 6, y + 6], fill=dark)
            d.line([left + 6, y + 1, left + 6, y + 6], fill=dark)
    for x, y in ((3, 4), (11, 3), (7, 11), (14, 12), (1, 12)):  # l'usure
        d.point((x, y), fill=dark)
    d.point([(10, 2), (6, 10)], fill=light)
    return img

def crate(pirate):
    wood, light, dark = map(rgb, ("a46a40", "d29a62", "6b4029") if pirate else ("c98d55", "f0c088", "8a5a35"))
    img, d = new(color=INK)
    d.rectangle([1, 1, 14, 14], fill=wood)
    for y in (5, 10):  # les planches du fond
        d.line([3, y, 12, y], fill=dark)
    for y in range(3, 13) if not pirate else ():  # la traverse
        for x in range(3, 13):
            if abs(x + y - 15) <= 2:
                img.putpixel((x, y), [light, wood, wood, wood, dark][x + y - 13])
    for box in ([1, 1, 14, 2], [1, 13, 14, 14], [1, 1, 2, 14], [13, 1, 14, 14]):
        d.rectangle(box, fill=wood)
    d.rectangle([3, 3, 12, 12], outline=dark)
    d.line([1, 1, 14, 1], fill=light)
    d.line([1, 1, 1, 14], fill=light)
    d.line([1, 14, 14, 14], fill=dark)
    metal = [rgb("8d97ae"), rgb("dfe6f2")] if pirate else [dark, light]
    for x in (1, 13):
        for y in (1, 13):
            if pirate:
                d.rectangle([x, y, x + 1, y + 1], fill=metal[0])
            d.point((x, y), fill=metal[1])
    if pirate:  # la marque du capitaine
        for y, row in enumerate([".wwww.", "wwwwww", "wkwwkw", "wwwwww", ".w..w."]):
            for x, c in enumerate(row):
                if c != ".":
                    img.putpixel((x + 5, y + 5), rgb("f4ead2") if c == "w" else INK)
    return img

# L'acier de chaque monde, dans l'ordre de foes.png : plus vif que ses briques.
STEELS = ["6fae5c", "8a78c8", "e0a83c", "58b4e8", "7a5cae", "8fa4f0", "c87a3c", "5c7cc8", "f07cb0", "2fa8a0", "d83cc8", "b83c4c", "38b890", "4c78a8"]

def steel(color):
    """Incassable : une plaque d'acier teintee, renforcee en croix."""
    face = mix(rgb(color), rgb("9aa6bf"), 0.25)
    light, low, dark = mix(face, WHITE, 0.7), mix(face, INK, 0.25), mix(face, INK, 0.6)
    img, d = new(color=INK)
    d.rectangle([1, 1, 14, 14], fill=face)
    d.rectangle([3, 3, 12, 12], fill=dark)
    for y in range(3, 13):  # la croix, eclairee par le haut
        for x in range(3, 13):
            for gap in (x - y, x + y - 15):
                if abs(gap) <= 1:
                    img.putpixel((x, y), light if gap == (1 if gap == x - y else -1) else face if gap == 0 else low)
    d.rectangle([6, 6, 9, 9], fill=face, outline=INK)
    d.line([7, 7, 8, 7], fill=WHITE)
    d.line([1, 1, 14, 1], fill=light)
    d.line([1, 1, 1, 14], fill=light)
    d.line([2, 14, 14, 14], fill=low)
    d.line([14, 2, 14, 14], fill=low)
    for x in (2, 13):
        for y in (2, 13):
            d.point((x, y), fill=INK)
    return img

def tnt(lit):
    """Des batons de dynamite, et leur etiquette."""
    img, d = new(color=INK)
    light, face, dark = map(rgb, ("ffd0a0", "ff8a50", "e0502c") if lit else ("ff8a6c", "e03c34", "9c1c2c"))
    for left in (1, 5, 8, 12):
        wide = 3 if left in (1, 12) else 2
        right = min(left + wide - 1, 14)
        d.rectangle([left, 1, right, 14], fill=face)
        d.line([left, 1, left, 14], fill=light)
        d.line([right, 2, right, 14], fill=dark)
        d.line([left, 1, right, 1], fill=light)
    d.line([4, 1, 4, 14], fill=INK)
    d.line([7, 1, 7, 14], fill=INK)
    d.line([11, 1, 11, 14], fill=INK)
    d.line([10, 1, 10, 14], fill=dark)
    d.rectangle([0, 4, 15, 11], fill=INK)
    d.rectangle([0, 5, 15, 10], fill=WHITE if lit else rgb("fff0d0"))
    d.line([0, 10, 15, 10], fill=rgb("ffd45e") if lit else rgb("d8b890"))
    for left, letter in ((1, ("www", ".w.", ".w.", ".w.")), (5, ("w..w", "ww.w", "w.ww", "w..w")), (10, ("www", ".w.", ".w.", ".w."))):
        for y, row in enumerate(letter):
            for x, c in enumerate(row):
                if c == "w":
                    img.putpixel((left + x + (left == 10), y + 6), rgb("c02818") if lit else INK)
    return img

NOTE_SHAPE = ("....ww", "....www", "....w.ww", "....w..w", "....w", ".wwww", "wwwww", "wwwww", ".www")

def note_block(lit):
    """Un coussin et sa note : il s'eclaire quand on marche dessus."""
    img, d = new()
    light, face, low, dark, ink = map(rgb, ("ffffff", "fff2a8", "ffd45e", "e09a2c", "b03c78") if lit
                                      else ("ffffff", "ffe4f0", "f8b4d4", "d4789c", "7c3488"))
    d.rounded_rectangle([0, 0, 15, 15], 3, fill=face, outline=INK)
    d.line([3, 1, 12, 1], fill=light)
    d.line([1, 3, 1, 12], fill=light)
    d.line([3, 14, 12, 14], fill=dark)
    d.line([2, 13, 13, 13], fill=low)
    d.line([14, 3, 14, 12], fill=low)
    for x, y in ((2, 2), (13, 2), (2, 12), (13, 12)):  # les boutons du coussin
        d.point((x, y), fill=dark)
    for y, row in enumerate(NOTE_SHAPE):
        for x, c in enumerate(row):
            if c == "w":
                img.putpixel((4 + x, 3 + y), ink)
    d.point((5, 9), fill=light)
    return img

def note_bit():
    """La note qui s'envole : blanche, le jeu la colore."""
    img, _ = new()
    spots = {(4 + x, 3 + y) for y, row in enumerate(NOTE_SHAPE) for x, c in enumerate(row) if c == "w"}
    for x, y in spots:
        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            if (x + dx, y + dy) not in spots:
                img.putpixel((x + dx, y + dy), INK)
    for spot in spots:
        img.putpixel(spot, WHITE)
    return img

def arrow(up):
    """Dans l'editeur : l'entree d'un tuyau secret, ou son autre bout."""
    img, d = new()
    face, light = map(rgb, ("8ef0ff", "ffffff") if up else ("ffcf33", "fff3b0"))
    shape = [(8, 14), (2, 8), (5, 8), (5, 2), (10, 2), (10, 8), (13, 8)]
    d.polygon([(x - (x == 8) * 0.5, 15 - y if up else y) for x, y in shape], fill=face, outline=INK)
    d.line([6, 4, 6, 9] if not up else [6, 7, 6, 11], fill=light)
    return img

# ---------------------------------------------------------------- Plateformes
def parts(draw):
    """Bout gauche, milieu, bout droit, et une plateforme d'une seule case."""
    long, short = draw(48), draw(16)
    return [long.crop((16 * k, 0, 16 * k + 16, 16)) for k in range(3)] + [short]

def deck(w, height, light, face, low, dark):
    img, d = new(w)
    d.rounded_rectangle([0, 0, w - 1, height - 1], 2, fill=INK)
    d.rectangle([1, 1, w - 2, height - 2], fill=face)
    d.rectangle([1, height - 3, w - 2, height - 2], fill=low)
    d.line([1, 1, w - 2, 1], fill=light)
    d.line([1, height - 2, w - 2, height - 2], fill=dark)
    return img, d

def ends(w):
    """Le milieu de ce qui pend sous chaque bout."""
    return (7,) if w == 16 else (6, w - 8)

def slide(w, i):
    """Elle file de gauche a droite sur ses deux reacteurs."""
    img, d = deck(w, 9, *map(rgb, ("f0f5ff", "aab5cc", "8894b0", "626c8a")))
    d.rectangle([3, 3, w - 4, 5], fill=rgb("3a3f52"))
    for x in range(3, w - 3):  # les lampes courent
        if x % 4 in (1, 2):
            near = (x // 4 * 2 - i) % FRAMES
            color = rgb("fff2b0") if near == 0 else rgb("ffc42e") if near in (1, 2, 7) else rgb("8a5a22")
            d.line([x, 4, x, 4], fill=color)
    for x in ends(w):
        d.rectangle([x - 2, 9, x + 3, 10], fill=INK)
        d.line([x - 1, 9, x + 2, 9], fill=rgb("626c8a"))
        tall = [3, 4, 5, 4, 3, 5, 4, 3][i]
        for k in range(tall):
            half = 1 if k < tall - 2 else 0
            color = rgb("e4fbff") if k == 0 else rgb("7be4ff") if k < 3 else rgb("3c9cf0")
            d.line([x - half, 11 + k, x + 1 + half, 11 + k], fill=color)
    return img

def lift(w, i):
    """Elle monte et descend sous ses helices."""
    img, d = deck(w, 9, *map(rgb, ("d8ffe6", "5cc98e", "3fa878", "2a7a5e")))
    d.rectangle([3, 3, w - 4, 6], fill=rgb("1f4a44"))
    for left in range(5, w - 5, 8):  # des fleches qui montent
        k = i % 4
        color = [rgb("eafff2"), rgb("a8f5c4"), rgb("62c894"), rgb("a8f5c4")][k]
        d.point([(left + 1, 4), (left + 2, 4)], fill=color)
        d.point([(left, 5), (left + 3, 5)], fill=color)
    for x in ends(w):
        d.rectangle([x, 9, x + 1, 11], fill=INK)
        reach = [6, 5, 3, 1, 1, 3, 5, 6][(2 * i) % 8]
        d.line([x - reach, 12, x + 1 + reach, 12], fill=rgb("dfe6f2"))
        d.line([x - reach, 13, x + 1 + reach, 13], fill=rgb("6c7690"))
        d.rectangle([x, 11, x + 1, 13], fill=rgb("ffc42e"))
        d.point((x, 14), fill=INK)
        d.point((x + 1, 14), fill=INK)
    return img

def crumble(w, stage):
    """Une dalle fendue : chaque etape ajoute des felures."""
    img, d = new(w)
    light, face, low, dark = map(rgb, ("f2d3a0", "cf9f68", "ab7a4c", "6e4630"))
    # Le dessous est irregulier, pareil a chaque case.
    under = [8, 9, 9, 10, 10, 9, 8, 8, 9, 10, 11, 10, 9, 9, 8, 8]
    for x in range(w):
        end = under[x % 16] - (3 if x in (0, w - 1) else 1 if x in (1, w - 2) else 0)
        for y in range(end + 1):
            edge = y in (0, end) or x in (0, w - 1)
            color = INK if edge else light if y == 1 else face if y < 5 else low
            if (x in (0, w - 1)) and y == 0:
                continue
            img.putpixel((x, y), color)
    for left in range(0, w, 16):
        d.point([(left + 4, 3), (left + 12, 6), (left + 7, 6)], fill=dark)
        d.point([(left + 5, 3), (left + 13, 3)], fill=light)
        cracks = [[(5, 1), (6, 3), (5, 5)], [(5, 5), (7, 8)], [(11, 1), (10, 4), (12, 9)], [(1, 4), (5, 5)], [(10, 4), (14, 3)],
                  [(6, 3), (10, 4)]]
        for crack in cracks[:[1, 3, 5, 6][stage]]:
            d.line([(left + x, y) for x, y in crack], fill=INK if stage > 1 else dark)
        if stage:  # la poussiere tombe
            for x, y in ((4, 11), (11, 13), (8, 12))[:stage]:
                d.point((left + x, y + stage % 2), fill=face)
    return img

def blink(w, i, color):
    """Une barre d'energie entre deux bornes. Sans `i`, elle est eteinte."""
    base = rgb(color)
    img, d = new(w)
    if i is not None:
        d.rectangle([1, 0, w - 2, 8], fill=INK)
        d.rectangle([2, 1, w - 3, 7], fill=base)
        d.line([2, 1, w - 3, 1], fill=mix(base, WHITE, 0.75))
        d.line([2, 2, w - 3, 2], fill=mix(base, WHITE, 0.35))
        d.rectangle([2, 6, w - 3, 7], fill=mix(base, INK, 0.35))
        for x in range(2, w - 2):  # une onde la parcourt
            y = 4 + round(1.3 * math.sin(2 * math.pi * (x / 16 - i / FRAMES)))
            img.putpixel((x, y), WHITE)
            if (x - 2 * i) % 16 < 3:
                d.line([x, 3, x, 5], fill=mix(base, WHITE, 0.8))
    else:
        for x in range(4, w - 4):
            if x % 4 < 2:
                for y in (0, 8):
                    img.putpixel((x, y), base[:3] + (150,))
        for x in range(4, w - 4):
            for y in range(1, 8):
                img.putpixel((x, y), base[:3] + (28,))
    for x in (0, w - 4):
        d.rectangle([x, 0, x + 3, 9], fill=INK)
        d.rectangle([x + 1, 1, x + 2, 8], fill=rgb("7a8299"))
        d.line([x + 1, 1, x + 1, 8], fill=rgb("c3cbdd"))
        d.rectangle([x + 1, 4, x + 2, 5], fill=mix(base, WHITE, 0.4) if i is not None else mix(base, INK, 0.6))
    return img

def rows(draw, frames=FRAMES):
    """Les quatre lignes d'une sorte de plateforme."""
    drawn = [parts(lambda w, i=i: draw(w, i)) for i in range(frames)]
    return [[frame[part] for frame in drawn] for part in range(4)]

# ---------------------------------------------------------------- Ressort, nuage
def spring(height):
    """Un ressort plus ou moins etire, dans une image de deux cases de haut."""
    img, d = new(16, 32)
    top = 32 - height
    turn = (height - 7) / 3
    for front in (False, True):
        for k in range(3):
            y = top + 4 + k * turn
            if front:
                d.line([3, round(y), 12, round(y + turn / 2)], fill=INK, width=3)
                d.line([3, round(y), 12, round(y + turn / 2)], fill=rgb("f0f5ff"))
                d.line([3, round(y) + 1, 12, round(y + turn / 2) + 1], fill=rgb("aab5cc"))
            else:
                d.line([12, round(y + turn / 2), 3, round(y + turn)], fill=rgb("565f78"), width=2)
    d.rounded_rectangle([1, 28, 14, 31], 1, fill=INK)
    d.line([2, 29, 13, 29], fill=rgb("aab5cc"))
    d.line([2, 30, 13, 30], fill=rgb("626c8a"))
    d.point([(4, 29), (11, 29)], fill=WHITE)
    # Le plateau, bombe, avec deux bandes creme.
    d.rounded_rectangle([0, top, 15, top + 5], 2, fill=INK)
    d.rectangle([1, top + 1, 14, top + 4], fill=rgb("e8384a"))
    d.line([2, top + 1, 13, top + 1], fill=rgb("ff9a8c"))
    d.line([1, top + 4, 14, top + 4], fill=rgb("a01c3c"))
    for x in (4, 10):
        d.rectangle([x, top + 1, x + 1, top + 3], fill=rgb("fff0d0"))
        d.line([x, top + 4, x + 1, top + 4], fill=rgb("d8a890"))
    return img

def soft_cloud(tiles):
    """Un nuage ou l'on s'enfonce, large de `tiles` cases et haut de 24. Les
    bords des cases sont tous pareils : on peut les mettre dans tout ordre."""
    w = 16 * tiles
    shape = Image.new("L", (w, 24))
    d = ImageDraw.Draw(shape)
    d.rounded_rectangle([1, 9, w - 2, 19], 5, fill=255)
    for k in range(tiles):
        x, r = 16 * k + 8, 7 if k % 2 else 6
        d.ellipse([x - r, 9 - r, x + r - 1, 9 + r], fill=255)
        d.ellipse([x - 6, 13, x + 5, 21], fill=255)
        if k:
            d.ellipse([x - 13, 5, x - 4, 16], fill=255)
    solid = lambda x, y: 0 <= x < w and 0 <= y < 24 and shape.getpixel((x, y)) > 0
    img = Image.new("RGBA", (w, 24))
    for y in range(24):
        for x in range(w):
            if not solid(x, y):
                continue
            edge = not all(solid(x + dx, y + dy) for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)))
            below = next(k for k in range(1, 25) if not solid(x, y + k))
            color = "ffffff" if below > 8 else "eef4ff" if below > 6 else "d3e1fa" if below > 3 else "b4c8f0"
            if edge:
                color = "9db8ea" if y < 9 else "6c86c8"
            img.putpixel((x, y), rgb(color))
    return img

def cloud_face(mood):
    """Calme, yeux fermes, ravi, inquiet."""
    img, d = new(16, 24)
    for x in (3, 11):
        if mood == "calme":
            d.rectangle([x, 9, x + 1, 12], fill=INK)
            d.point((x, 9), fill=WHITE)
        elif mood == "ferme":
            d.line([x - 1, 11, x + 2, 11], fill=INK)
        elif mood == "ravi":
            d.point([(x - 1, 11), (x, 10), (x + 1, 10), (x + 2, 11)], fill=INK)
        else:
            d.rectangle([x, 10, x + 1, 12], fill=INK)
            d.point((x, 10), fill=WHITE)
            d.point((x + (2 if x < 8 else -1), 7), fill=INK)
            d.point((x + (1 if x < 8 else 0), 7), fill=INK)
    d.line([1, 13, 2, 13], fill=rgb("ffb0c8"))
    d.line([13, 13, 14, 13], fill=rgb("ffb0c8"))
    if mood == "ravi":
        d.rectangle([6, 12, 9, 13], fill=INK)
        d.line([7, 14, 8, 14], fill=rgb("ff6a88"))
    elif mood == "inquiet":
        d.rectangle([7, 13, 8, 15], fill=INK)
    else:
        d.line([6, 13, 7, 14], fill=INK)
        d.line([8, 14, 9, 13], fill=INK)
    return img

if __name__ == "__main__":
    empty = new()[0]
    solids = [brick(color) for color in BRICKS] + [crate(False), crate(True)]
    solids += [used("a8907c", "84695a", "553f3a"), used("9a86b8", "72608f", "453660")]
    steels = [steel(color) for color in STEELS] + [tnt(False), tnt(True)]
    sheet("blocks", [[draw(i) for i in range(FRAMES)] for draw in (lucky, mystery, ice, belt)]
          + [solids[:FRAMES], solids[FRAMES:], steels[:FRAMES], steels[FRAMES:], [arrow(False), arrow(True), note_block(False), note_block(True), note_bit()]])
    colors = ("2fd0e6", "ff4f9a")
    cracked = rows(crumble, 4)
    ghosts = [parts(lambda w: blink(w, None, color)) for color in colors]
    for part, line in enumerate(cracked):  # `GHOST`, puis des cases libres
        line += [ghost[part] for ghost in ghosts] + [empty] * 2
    sheet("platforms", rows(slide) + rows(lift) + rows(lambda w, i: blink(w, i, colors[0]))
          + rows(lambda w, i: blink(w, i, colors[1])) + cracked)
    # Ses etapes quand il lance le heros : voir `Spring` dans src/hazard.rs.
    sheet("springs", [[spring(height) for height in (16, 28, 9, 22, 13)]])
    # Bout gauche, deux milieux, bout droit : voir `cloud_image` (hazard.rs).
    whole = soft_cloud(4)
    sheet("cloud", [[whole.crop((16 * k, 0, 16 * k + 16, 24)) for k in range(4)]
                    + [cloud_face(mood) for mood in ("calme", "ferme", "ravi", "inquiet")]])
    print("Blocs et plateformes generes dans assets/")
