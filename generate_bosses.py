"""Dessine les boss (pip install pillow) :
- assets/bosses.png : 4 images de 48x48 par boss, tourne vers la gauche
  (deux pour bouger, une pour attaquer, une sonne) ;
- assets/boss_shots.png : leurs tirs, l'etoile et la grille, en 16x16.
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

def eye(d, x, y, pose, color=WHITE, pupil=INK, size=5):
    """Un oeil fache, ou une croix quand il est sonne."""
    if pose == 3:
        dark = img_is_dark(d, x, y)
        for i in range(size):
            d.point([(x + i, y + i), (x + size - 1 - i, y + i)], WHITE if dark else INK)
        return
    d.rectangle((x, y, x + size - 1, y + size - 1), color)
    d.rectangle((x + 1, y + 2, x + 2, y + size - 1), pupil)
    d.line((x - 1, y - 1, x + size - 1, y + 1), INK)  # sourcil

def crown(d, x, y, w=11):
    gold, dark = rgb("ffcd28"), rgb("c88c14")
    d.rectangle((x, y + 4, x + w - 1, y + 7), gold)
    for i in (0, w // 2, w - 1):
        d.line((x + i, y, x + i, y + 4), gold)
    for i in (1, w // 2 - 1, w // 2 + 1, w - 2):
        d.line((x + i, y + 2, x + i, y + 4), gold)
    d.line((x, y + 7, x + w - 1, y + 7), dark)
    d.point([(x + w // 2, y + 5), (x + 2, y + 5), (x + w - 3, y + 5)], rgb("dc323c"))

def scarab(pose):
    img, d = canvas()
    shell, light, dark = rgb("1e9696"), rgb("5ad7c3"), rgb("126070")
    gold, skin = rgb("ffcd28"), rgb("3c3250")
    step = [0, 2, 1, 0][pose]
    for i, x in enumerate((15, 25, 35)):  # pattes
        s = step if i % 2 else -step
        d.line((x, 38, x - 3 + s, 43), skin, 3)
        d.line((x - 3 + s, 43, x - 5 + s, 46), skin, 2)
    d.pieslice((9, 12, 46, 62), 180, 360, shell)  # carapace
    d.pieslice((9, 12, 46, 62), 290, 360, dark)
    d.arc((13, 15, 41, 58), 195, 265, light, 2)
    d.line((29, 13, 33, 36), dark)
    d.rectangle((10, 35, 45, 38), gold)
    d.line((10, 38, 45, 38), rgb("c88c14"))
    d.ellipse((24, 20, 30, 26), gold)  # le soleil sur son dos
    d.point([(27, 17), (27, 29), (21, 23), (33, 23)], gold)
    drop = 3 if pose in (2, 3) else 0
    d.ellipse((2, 22 + drop, 18, 40 + drop), skin)  # tete
    horn = rgb("fff0c8")
    d.line((5, 25 + drop, 1, 17 + drop), horn, 2)
    d.line((1, 17 + drop, 4, 11 + drop), horn, 2)
    eye(d, 5, 28 + drop, pose, rgb("ff5a3c") if pose == 2 else WHITE)
    d.line((3, 37 + drop, 9, 37 + drop), rgb("ffcd28"))
    crown(d, 8, 15 + drop)
    return outlined(img)

def queen(pose):
    img, d = canvas()
    yellow, dark, black = rgb("ffc828"), rgb("e18c14"), rgb("372846")
    wing = (215, 240, 255, 235)
    up = [0, 9, 3, 13][pose]
    d.ellipse((25, 1 + up, 45, 17 + up // 2), wing)
    d.ellipse((29, 10 + up, 47, 22 + up // 2), wing)
    d.line((28, 14 + up // 2, 41, 7 + up), rgb("96c8e6"))
    d.ellipse((17, 18, 41, 41), yellow)  # abdomen raye
    for x in (23, 30, 37):
        for dx in range(3):
            for y in range(N):
                if img.getpixel((x + dx, y)) == yellow:
                    img.putpixel((x + dx, y), black)
    d.arc((17, 18, 41, 41), 30, 140, dark, 2)
    d.polygon([(26, 40), (32, 40), (28, 47)], rgb("dce6f0"))  # dard
    d.ellipse((13, 21, 24, 34), rgb("fff0b4"))  # col de fourrure
    d.ellipse((3, 14, 21, 32), yellow)
    d.arc((3, 14, 21, 32), 40, 140, dark, 2)
    d.line((8, 14, 3, 7), black)
    d.point((2, 6), black)
    eye(d, 6, 20, pose, rgb("ff5a3c") if pose == 2 else WHITE)
    if pose == 2:
        d.rectangle((7, 28, 11, 29), INK)
    else:
        d.line((7, 28, 11, 28), INK)
    d.point((14, 27), rgb("ff8c8c"))
    crown(d, 8, 6)
    for x in (16, 20):  # petites pattes
        d.line((x, 34, x - 3, 39), black)
    return outlined(img)

def jelly(pose):
    img, d = canvas()
    pink, light, dark = rgb("ff78b4"), rgb("ffc3e1"), rgb("d23c82")
    # Il s'ecrase plus ou moins : (haut, demi-largeur).
    top, half = [(12, 19), (15, 20), (8, 17), (23, 22)][pose]
    d.pieslice((24 - half, top, 23 + half, 46 + 46 - top), 180, 360, pink)
    d.pieslice((24 - half, top, 23 + half, 46 + 46 - top), 300, 360, dark)
    d.pieslice((24 - half, top, 19 + half, 46 + 40 - top), 180, 360, pink)
    d.rectangle((24 - half, 44, 23 + half, 46), dark)
    for x in range(24 - half, 20 + half, 6):  # il degouline
        d.rectangle((x, 43, x + 2, 45), pink)
    d.arc((24 - half + 4, top + 4, 20 + half, 90 - top), 190, 250, light, 3)
    for x, y, c in ((34, 34, "5ac8ff"), (30, 40, "ffe15a"), (12, 39, "8ce66e"), (37, 40, "b478ff")):
        d.ellipse((x, y, x + 3, y + 3), rgb(c))  # bonbons avales
    cream = rgb("fff8f0")
    d.ellipse((13, top - 3, 35, top + 6), cream)
    d.ellipse((17, top - 6, 30, top + 3), cream)
    d.arc((13, top - 3, 35, top + 6), 20, 160, rgb("e1c8d2"))
    d.ellipse((21, top - 8, 27, top - 2), rgb("dc323c"))  # cerise
    d.point((23, top - 6), WHITE)
    y = top + (8 if pose == 3 else 12)
    eye(d, 11, y, pose, size=6)
    eye(d, 22, y, pose, size=6)
    if pose == 2:
        d.ellipse((14, y + 9, 23, y + 15), INK)
        d.rectangle((17, y + 13, 20, y + 14), rgb("dc323c"))
    else:
        d.line((14, y + 9, 23, y + 9), INK, 2)
    return outlined(img)

def kuro(pose):
    img, d = canvas()
    fur, light, dark = rgb("413a5a"), rgb("6e6496"), rgb("282337")
    violet, glow, mask = rgb("a03cff"), rgb("e1aaff"), rgb("f5ebff")
    down = [0, 1, 2, 5][pose]
    for i in range(5):  # cinq queues au bout en feu violet
        angle = math.radians(8 + 24 * i + [0, 5, -6, -14][pose])
        for r in range(4, 21):
            x, y = 32 + math.cos(angle) * r, 33 - math.sin(angle) * r + down / 2
            s = 2.6 if r < 13 else 3.4 - (r - 13) * 0.35
            color = (light if i % 2 else fur) if r < 14 else violet if r < 18 else glow
            d.ellipse((x - s, y - s, x + s, y + s), color)
    d.ellipse((16, 27 + down, 38, 42), fur)  # corps
    d.ellipse((15, 29 + down, 25, 40), light)
    step = [0, 2, 3, 0][pose]
    for x, s in ((18, -step), (23, step), (30, -step), (34, step)):
        d.line((x, 39, x + s, 44), fur, 4)
        d.rectangle((x + s - 2, 44, x + s + 1, 46), dark)
    y = 9 + down
    d.polygon([(9, y + 8), (9, y - 8), (17, y + 3)], fur)  # oreilles
    d.polygon([(18, y + 3), (26, y - 8), (27, y + 8)], fur)
    d.polygon([(11, y + 5), (11, y - 3), (15, y + 3)], violet)
    d.polygon([(21, y + 3), (25, y - 3), (25, y + 5)], violet)
    d.ellipse((7, y, 28, y + 19), fur)
    d.polygon([(9, y + 9), (0, y + 15), (3, y + 18), (18, y + 18)], fur)
    d.polygon([(3, y + 17), (13, y + 13), (20, y + 18), (8, y + 19)], light)
    d.rectangle((0, y + 14, 2, y + 15), INK)  # truffe
    d.line((14, y + 1, 14, y + 6), mask)  # marques blanches
    d.line((18, y + 1, 18, y + 5), mask)
    d.line((22, y + 12, 26, y + 11), mask)
    d.line((21, y + 15, 25, y + 15), mask)
    eye(d, 10, y + 8, pose, rgb("ff3c3c"), rgb("ffe65a"), 4)
    eye(d, 18, y + 8, pose, rgb("ff3c3c"), rgb("ffe65a"), 4)
    if pose == 2:
        d.line((5, y + 17, 13, y + 17), WHITE)
    return outlined(img)

def captain(pose):
    """Un morse pirate : tricorne, defenses, canon a la main et crochet."""
    img, d = canvas()
    skin, light, dark = rgb("a5786e"), rgb("d2aa96"), rgb("73504f")
    coat, shade, gold = rgb("be2d37"), rgb("82192d"), rgb("ffcd28")
    hat, iron, shine = rgb("2d2846"), rgb("4b5069"), rgb("8c96b4")
    down = [0, 1, 1, 5][pose]
    step = [0, 2, 3, 0][pose]
    d.rectangle((17 - step, 40, 22 - step, 46), rgb("503228"))  # botte
    d.rectangle((14 - step, 44, 22 - step, 46), rgb("503228"))
    d.rectangle((32 + step, 40, 35 + step, 46), rgb("c89650"))  # jambe de bois
    y = 21 + down
    d.ellipse((12, y, 41, 43), coat)  # manteau
    d.pieslice((12, y, 41, 43), 290, 70, shade)
    d.ellipse((13, y + 4, 25, 42), rgb("f0e6d2"))  # chemise
    d.rectangle((14, 36, 38, 38), hat)
    d.rectangle((17, 35, 21, 39), gold)  # boucle
    d.point([(27, y + 5), (27, y + 9)], gold)
    d.line((36, y + 6, 42, y + 11), shade, 5)  # le bras du crochet
    d.arc((40, y + 10, 46, y + 17), 270, 160, shine, 2)
    y = 9 + down
    d.ellipse((10, y, 32, y + 18), skin)  # tete
    d.arc((10, y, 32, y + 18), 300, 80, dark, 2)
    d.ellipse((6, y + 9, 16, y + 17), light)  # museau
    d.ellipse((14, y + 9, 25, y + 17), light)
    d.point([(9, y + 13), (11, y + 15), (18, y + 13), (21, y + 15), (20, y + 11)], dark)
    d.rectangle((11, y + 8, 15, y + 10), INK)  # truffe
    for x in (8, 17):  # defenses
        d.polygon([(x, y + 15), (x + 3, y + 15), (x + 2, y + 23), (x + 1, y + 23)], rgb("fff8e6"))
        d.line((x + 3, y + 15, x + 2, y + 23), rgb("c8b496"))
    if pose == 2:
        d.rectangle((13, y + 17, 17, y + 19), rgb("8c1e28"))
    eye(d, 11, y + 4, pose, rgb("ff5a3c") if pose == 2 else WHITE, size=4)
    d.rectangle((19, y + 3, 24, y + 7), INK)  # bandeau
    d.line((24, y + 4, 31, y + 1), INK)
    d.polygon([(4, y + 3), (8, y - 5), (18, y - 9), (29, y - 6), (37, y + 2), (22, y), (12, y + 2)], hat)
    d.line([(4, y + 3), (12, y + 2), (22, y), (37, y + 2)], gold)
    d.rectangle((15, y - 6, 19, y - 3), WHITE)  # tete de mort
    d.point([(16, y - 5), (18, y - 5)], INK)
    d.rectangle((16, y - 2, 18, y - 2), WHITE)
    d.line((29, y - 7, 35, y - 8), rgb("5ad7c3"), 2)  # plume
    # Le canon : leve, pointe, ou tombe et fumant.
    y = [30, 31, 28, 38][pose]
    d.rectangle((3, y, 18, y + 6), iron)
    d.line((4, y + 1, 17, y + 1), shine)
    d.rectangle((1, y - 1, 4, y + 7), hat)
    d.rectangle((13, y, 14, y + 6), gold)
    d.ellipse((15, y + 1, 21, y + 7), skin)
    if pose == 3:
        for x, top, r in ((3, 30, 2), (1, 25, 2), (5, 21, 1)):
            d.ellipse((x, top, x + 2 * r, top + 2 * r), rgb("d7d2e1"))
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
    return frames

def sheet(path, frames):
    """Marge transparente d'un pixel autour de chaque image."""
    size = frames[0].width + 2
    img = Image.new("RGBA", (size * len(frames), size))
    for i, frame in enumerate(frames):
        img.paste(frame, (size * i + 1, 1))
    img.save(path)

sheet("assets/bosses.png", [draw(p) for draw in (scarab, queen, jelly, kuro, captain) for p in range(4)])
sheet("assets/boss_shots.png", shots())
