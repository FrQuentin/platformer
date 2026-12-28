"""Dessine les pieges et les objets (pip install pillow) :
- assets/traps.png : meteore, boulet enflamme, boulet, bloc de glace et les deux
  portails, une ligne chacun, en huit images de 24x24 (voir `trap`, src/art.rs) ;
- assets/gadgets.png : le laser et la petite image du canon (voir `gadget`) ;
- assets/cannon.png, ice_cannon.png, crusher.png et whale.png : voir hazard.rs ;
- assets/icicle.png, mine.png, blast.png, chain.png et geyser.png.
A lancer avant generate_previews.py et generate_achievements.py."""
import math
from PIL import Image, ImageDraw

FRAMES = 8
TAU = 2 * math.pi

def rgb(text, alpha=255):
    return tuple(int(text[i:i + 2], 16) for i in (0, 2, 4)) + (alpha,)

def mix(a, b, t):
    return tuple(round(a[i] + (b[i] - a[i]) * t) for i in range(3)) + (a[3],)

INK, WHITE, CLEAR = rgb("231928"), (255, 255, 255, 255), (0, 0, 0, 0)

def picture(w, h, paint):
    img = Image.new("RGBA", (w, h))
    img.putdata([paint(x, y) for y in range(h) for x in range(w)])
    return img

def put(img, x, y, color):
    x, y = round(x), round(y)
    if 0 <= x < img.width and 0 <= y < img.height:
        img.putpixel((x, y), color)

def stamp(img, x, y, rows, colors):
    for j, row in enumerate(rows):
        for i, c in enumerate(row):
            if c != ".":
                put(img, x + i, y + j, colors[c])

def ball(img, cx, cy, r, colors, ink=INK):
    """Une boule eclairee en haut a gauche. `colors` : du clair au sombre."""
    for y in range(img.height):
        for x in range(img.width):
            dx, dy = x - cx, y - cy
            far = math.hypot(dx, dy)
            if far > r:
                continue
            lit = math.hypot(dx + r * 0.35, dy + r * 0.4) / r
            step = 0 if lit < 0.35 else 1 if lit < 0.8 else 2 if lit < 1.12 else 3
            img.putpixel((x, y), ink if far > r - 1 else colors[min(step, len(colors) - 1)])

def flames(img, cx, cy, i, tongues, long, colors):
    """Des langues de feu vers le haut, derriere ce qui tombe."""
    t = TAU * i / FRAMES
    for level, color in enumerate(colors):
        for k, (place, height) in enumerate(tongues):
            reach = (height * long + 1.6 * math.sin(t * (1 + k % 2) + 2.1 * k)) * (1 - 0.27 * level)
            for up in range(int(reach) + 1):
                half = (3.4 - 0.8 * level) * (1 - up / (reach + 1)) ** 0.8
                sway = 1.1 * math.sin(t + up * 0.55 + k) * up / reach
                for x in range(-3, 4):
                    if abs(x) <= half:
                        put(img, cx + place * (1 - 0.4 * up / reach) + sway + x, cy - up, color)

FIRE = [rgb("d83c20"), rgb("ff8a2c"), rgb("ffd84c"), rgb("fff6c8")]

# ------------------------------------------------------------- Ce qui tombe
def meteor(i):
    img = Image.new("RGBA", (24, 24))
    flames(img, 11.5, 13, i, ((-4, 0.75), (4, 0.7), (0, 1)), 12, FIRE)
    ball(img, 11.5, 14, 6.3, [rgb(c) for c in ("c89a78", "96684e", "6e4638", "4c2e2c")], rgb("5a1c1c"))
    for x, y in ((9, 12), (13, 15), (10, 17)):  # des crateres, et des braises
        put(img, x, y, rgb("4c2e2c"))
        put(img, x + 1, y, rgb("4c2e2c"))
        put(img, x + 1, y + 1, rgb("ff9a3c") if (i + x) % 4 < 2 else rgb("e0482a"))
    for x in range(8, 16):  # le ventre chauffe
        put(img, x, 19 if 9 < x < 14 else 18, FIRE[2] if (x + i) % 3 else FIRE[1])
    return img

def shell(i):
    img = Image.new("RGBA", (24, 24))
    flames(img, 11.5, 13, i, ((-3, 0.7), (3, 0.75), (0, 1)), 12, FIRE)
    ball(img, 11.5, 14, 5.8, IRON)
    stamp(img, 9, 12, [".www.", "wwwww", "wkwkw", ".www.", ".w.w."], {"w": rgb("d8d0c4"), "k": INK})
    return img

IRON = [rgb(c) for c in ("c8d0e4", "6a7290", "444a62", "2f3346")]

def cannonball(i):
    """Il part vers la gauche, sa fumee derriere lui."""
    img = Image.new("RGBA", (24, 24))
    for k in range(3):
        age = (i / 2 + k * 4 / 3) % 4
        r = 1.9 - age * 0.35
        x, y = 15.5 + age * 1.9, 11.5 + math.sin(k * 2.4 + age) * 1.3
        for dx in range(-2, 3):
            for dy in range(-2, 3):
                if math.hypot(dx, dy) <= r:
                    put(img, x + dx, y + dy, rgb("d6d0dc" if dy < 1 else "aaa4b8", 230 - int(age * 40)))
    ball(img, 11.5, 11.5, 5, IRON)
    return img

def ice_shot(i):
    """Un glacon de mauvaise humeur, tourne vers la gauche."""
    img = Image.new("RGBA", (24, 24))
    d = ImageDraw.Draw(img)
    for k in range(4):  # le givre qu'il seme
        age = (i + k * 2) % FRAMES
        put(img, 19.5 + age * 0.5, 7 + k * 3 + math.sin(age + k), rgb("ffffff" if age < 4 else "bfe6ff"))
    d.rounded_rectangle([4, 5, 18, 19], 2, fill=rgb("8fd4f6"), outline=INK)
    d.line([6, 6, 16, 6], fill=WHITE)
    d.line([5, 7, 17, 7], fill=rgb("e4f8ff"))
    d.line([5, 8, 5, 17], fill=rgb("d2f2ff"))
    d.line([17, 8, 17, 17], fill=rgb("5aa4dc"))
    d.line([6, 18, 16, 18], fill=rgb("5aa4dc"))
    for k in range(9):  # un reflet le traverse
        x = 2 + i * 3 + (8 - k) // 2
        if 5 < x < 17:
            put(img, x, 8 + k, rgb("c8eeff"))
    for x, brow in ((7, ((6, 9), (7, 9), (8, 10))), (12, ((12, 10), (13, 9), (14, 9)))):
        d.rectangle([x, 11, x + 1, 13], fill=INK)
        put(img, x, 11, WHITE)
        for place in brow:
            put(img, *place, INK)
    d.line([8, 16, 12, 16], fill=INK)
    put(img, 9, 17, WHITE)
    return img

# ------------------------------------------------------------- Les portails
def portal(i, colors, way):
    """Un tourbillon dans un anneau. `way` : il aspire (1), ou il recrache."""
    pale, light, middle, dark, deep = map(rgb, colors)
    t = TAU * i / FRAMES
    def paint(x, y):
        dx, dy = (x - 11.5) / 8.2, (y - 11.5) / 11.2
        far, angle = math.hypot(dx, dy), math.atan2(dy, dx)
        if far > 1:
            return CLEAR
        if far > 0.89 or 0.62 < far < 0.69:
            return INK
        if far >= 0.69:  # l'anneau, et ses lueurs qui tournent
            turn = math.cos(2 * angle - 2 * t * way / 2 * 2)
            return pale if turn > 0.8 else light if turn > 0.1 else middle
        if far < 0.13:
            return WHITE
        arm = math.sin(2 * angle + 9 * far + t * way * 2 / 2 * 2)
        return (pale if arm > 0.75 else light) if arm > 0.35 else middle if arm > -0.2 else dark if arm > -0.7 else deep
    img = picture(24, 24, paint)
    for k in range(4):  # des etincelles autour
        age = ((i if way < 0 else -i) / FRAMES + k / 4) % 1
        a = k * TAU / 4 + 0.7
        put(img, 11.5 + (9 + 3 * age) * math.cos(a), 11.5 + (9 + 3 * age) * math.sin(a), pale if age < 0.5 else light)
    return img

# --------------------------------------------------------------- Le laser
def emitter(i, state):
    """Accroche au plafond. `state` : eteint, en charge, allume."""
    img = Image.new("RGBA", (16, 16))
    d = ImageDraw.Draw(img)
    steel = [rgb(c) for c in ("c4ccdc", "7c869c", "525a70", "3a4054")]
    d.rounded_rectangle([1, -3, 14, 7], 2, fill=steel[1], outline=INK)
    d.line([2, 0, 13, 0], fill=steel[0])
    d.line([2, 1, 2, 5], fill=steel[0])
    d.line([13, 1, 13, 5], fill=steel[2])
    d.line([3, 6, 12, 6], fill=steel[2])
    for x in range(3, 13):  # une bande de danger
        for y in (2, 3):
            put(img, x, y, rgb("ffc83c") if (x + y) % 4 < 2 else rgb("30343e"))
    d.rectangle([4, 7, 11, 9], fill=steel[2], outline=INK)
    lens = [rgb("6a2434"), rgb("ff5a5a") if i % 2 else rgb("d83048"), rgb("fff0f0")][state]
    d.rectangle([5, 9, 10, 11], fill=lens, outline=INK)
    put(img, 6, 10, WHITE if state else rgb("b05068"))
    put(img, 9, 4, [rgb("3a5a40"), rgb("ffd24a"), rgb("ff4040")][state])
    if state == 1:  # l'energie converge
        for k in range(3):
            a, far = math.pi * (0.2 + 0.3 * k), 5 * (1 - (i / FRAMES + k / 3) % 1)
            put(img, 7.5 + (1 + far) * math.cos(a), 11.5 + far * math.sin(a) * 0.8, rgb("ff8a8a"))
    if state == 2:
        for x in range(3, 13):
            for y in range(11, 16):
                if math.hypot(x - 7.5, (y - 11) * 1.2) < 4.2 + (i % 2) * 0.6 and not img.getpixel((x, y))[3]:
                    img.putpixel((x, y), rgb("ff5a6e", 130))
    return img

def beam(i):
    """Des pulsations qui descendent ; l'image se repete vers le bas."""
    def paint(x, y):
        pulse = math.sin(TAU * (y / 16 - i / FRAMES)) + 0.5 * math.sin(TAU * (2 * y / 16 - 3 * i / FRAMES))
        far = abs(x - 7.5)
        if far < 1:
            return WHITE
        if far < 1.7 + 0.5 * pulse:
            return rgb("ffc4cc")
        if far < 2.7 + 0.4 * pulse:
            return rgb("ff4a64")
        return rgb("ff3c58", 90) if far < 4.2 + 0.7 * pulse else CLEAR
    return picture(16, 16, paint)

def impact(i):
    """La ou le rayon touche le sol."""
    img = Image.new("RGBA", (16, 16))
    size = 1 + 0.18 * math.sin(TAU * i / 4)
    for y in range(16):
        for x in range(16):
            far = math.hypot((x - 7.5) / 1.5, 15.5 - y) / size
            if far < 4.2:
                img.putpixel((x, y), WHITE if far < 1.7 else rgb("ffc4cc") if far < 2.6 else rgb("ff4a64", 220 if far < 3.4 else 110))
    for k in range(5):
        age = (i / FRAMES + k * 0.37) % 1
        side = (k - 2) * 3.4
        put(img, 7.5 + side * age * 1.1, 14 - 26 * age * (1 - age) - k % 2 * 2, rgb("fff0a0") if age < 0.6 else rgb("ff8a4c"))
    return img

# ------------------------------------------------------------- Les canons
def tube(img, x, middle, sizes, colors, bands=()):
    """Un cylindre couche : `sizes`, son rayon a chaque colonne."""
    for k, r in enumerate(sizes):
        for y in range(img.height):
            up = (middle - y) / r
            if abs(middle - y) > r:
                continue
            tone = 0 if 0.35 < up < 0.72 else 1 if up > -0.15 else 2 if up > -0.6 else 3
            color = colors[tone]
            if k in bands:
                color = [rgb("fff0a0"), rgb("ffc83c"), rgb("d8902c"), rgb("9a5c1c")][tone]
            rim = abs(middle - y) > r - 1 or k in (0, len(sizes) - 1)
            step = k and sizes[k - 1] > r + 0.4 and abs(middle - y) > r - 1
            put(img, x + k, y, INK if rim or step else color)

def wheel(img, cx, cy, turn):
    """Une roue de sept pixels, et ses rayons qui tournent."""
    for dx in range(-3, 4):
        for dy in range(-3, 4):
            far, angle = math.hypot(dx, dy), math.atan2(dy, dx)
            if far < 3.7:
                spoke = abs(math.sin(2 * (angle + turn))) < 0.6
                color = INK if far > 2.9 else rgb("e8b070") if far > 2.1 else rgb("ffd890") if far < 0.5 else rgb("b87840") if spoke else rgb("5a3424")
                put(img, cx + dx, cy + dy, color)

def puff(img, clouds, colors):
    for a, b, r in clouds:
        for x in range(int(a - r), int(a + r) + 2):
            for y in range(int(b - r), int(b + r) + 2):
                if math.hypot(x - a, y - b) <= r:
                    put(img, x, y, colors[0] if (y - b) + (x - a) * 0.5 < r * 0.3 else colors[1])

def flare(img, x, y, size, colors):
    """L'eclair du tir, en etoile couchee."""
    for px in range(0, x + 1):
        for py in range(img.height):
            dx, dy = (x - px) / (4.2 * size), abs(py - y) / (1.9 * size)
            for level, color in enumerate(colors):
                k = 1 - 0.28 * level
                if dx < k and dy < k * (0.35 + 0.65 * math.sin(math.pi * min(dx * 2.2, 1))) * (1 - dx / k) ** 0.5:
                    put(img, px, py, color)

def gun(back=0, up=0, flash=0, spark=0, smoke=False):
    """Un canon de 40x16, tourne vers la gauche : sa case est entre 20 et 35,
    l'eclair devant. Le tube recule de `back` sur son affut."""
    img = Image.new("RGBA", (40, 16))
    d = ImageDraw.Draw(img)
    x, y = 20 + back, 6.5 - up
    base = 20 + (back + 1) // 2
    d.polygon([(base + 3, 13), (base + 6, 8), (base + 13, 8), (base + 15, 13)], fill=rgb("8a5636"), outline=INK)
    d.line([base + 6, 9, base + 12, 9], fill=rgb("b87c4c"))
    tube(img, x, y, [4.9, 5.4, 5.4, 4.4, 4, 4, 4, 4.2, 4.4, 4.4, 4.6, 4.6, 4.4, 3.6, 1.9, 1.9], IRON, (1, 7, 11))
    wheel(img, base + 4, 12, back * 0.3)
    wheel(img, base + 12, 12, back * 0.3)
    if spark:  # la meche, de plus en plus courte
        put(img, x + 12, y - 5, rgb("f0e6d2"))
        for dx, dy in ((0, 0), (1, 0), (-1, 0), (0, -1), (0, 1))[:1 + 4 * (spark - 1)]:
            put(img, x + 13 + dx, 1 + dy, FIRE[1])
        put(img, x + 13, 1, FIRE[3])
        d.line([x, y - 2, x, y + 2], fill=FIRE[spark - 1])
    if flash:
        flare(img, x - 1, y, flash, FIRE)
    if smoke:
        puff(img, ((13, 6, 3.4), (8, 4, 2.4), (16, 2.5, 2.2), (4, 6, 1.3)), (rgb("ece6f0"), rgb("b8b0c4")))
    return img

def ice_gun(back=0, up=0, flash=0, frost=0, smoke=False):
    """Comme `gun`, pour le pic gele : un tube de glace, la gueule ouverte."""
    img = Image.new("RGBA", (40, 16))
    d = ImageDraw.Draw(img)
    x, y = 20 + back, 7.5 - up
    ice = [rgb(c) for c in ("e8fbff", "8fd0f4", "5a9ce0", "3a6cb8")]
    tube(img, x + 3, y, [6.4, 6.4, 6, 5.8, 5.8, 5.8, 6, 6, 5.6, 5, 4.2, 2.8], ice)
    d.line([x + 8, y - 3.5, x + 8, y + 4], fill=ice[3])
    for px in range(9):  # sa gueule, et ses crocs
        for py in range(16):
            far = math.hypot((px - 4) / 4.4, (py - y) / 7.3)
            if far <= 1:
                put(img, x + px, py, INK if far > 0.86 else ice[0] if far > 0.68 else rgb("bfe6ff" if frost else "14203c"))
    for dx in (3, 5):
        put(img, x + dx, y - 4, WHITE)
        put(img, x + dx, y - 3, WHITE)
        put(img, x + dx, y + 4, WHITE)
    for k in range(6, 15):  # la neige sur son dos
        for j in range(1 + [1, 2, 1, 1, 2, 3, 2, 1, 1][k - 6]):
            put(img, x + k, y - 6 + j + (k > 12) * (k - 12), WHITE if j < 2 else rgb("c4e4fa"))
    for k, tall in enumerate((1, 2, 2, 3, 2, 2, 3, 3, 2, 3, 3, 3, 2, 2, 2, 1)):  # le tas ou il est pose
        for j in range(tall):
            put(img, 20 + k, 15 - j, WHITE if j == tall - 1 else rgb("c4dcf2"))
    if frost:  # le givre s'amasse
        for dx, dy in ((-2, 3), (-4, 7), (-2, 11), (-6, 5), (-6, 9))[:1 + 2 * frost]:
            put(img, x + dx, dy, WHITE)
            put(img, x + dx + 1, dy, rgb("bfe6ff"))
    if flash:
        flare(img, x - 1, y, flash, (rgb("8fd0f4"), rgb("d4efff"), WHITE))
        for dx, dy in ((-7, 2), (-11, 12), (-14, 5)):
            put(img, x + dx, dy, WHITE)
    if smoke:
        puff(img, ((14, 6, 3.4), (9, 4, 2.4), (15, 11, 1.8), (5, 7, 1.3)), (WHITE, rgb("bcdcf4")))
    return img

def shots(draw, charge):
    """Repos, meche (2), eclair (2), recul, retour : voir `Gun`."""
    return [draw(), draw(**{charge: 1}), draw(back=1, **{charge: 2}), draw(back=3, up=1, flash=4),
            draw(back=4, up=1, flash=2), draw(back=3, up=1, smoke=True), draw(back=1)]

# -------------------------------------------------------------- La presse
PRESSES = {  # reflet, face, ombre, creux, dents
    "acier": ("d0d8e8", "8a94aa", "5c657c", "3c4356", "f4f6fc"),
    "pierre": ("c49aa0", "8a5c66", "5e3a46", "3e2430", "f0dcc0"),
}

PRESS = 32  # deux cases de cote

def crusher(style, mood):
    light, face, shade, deep, tooth = map(rgb, PRESSES[style])
    img = Image.new("RGBA", (PRESS, PRESS))
    d = ImageDraw.Draw(img)
    end = PRESS - 1
    d.rounded_rectangle([0, 0, end, 28], 2, fill=face, outline=INK)
    d.line([2, 1, end - 2, 1], fill=light)
    d.line([1, 2, 1, 25], fill=light)
    d.line([end - 1, 2, end - 1, 26], fill=shade)
    d.line([end - 2, 7, end - 2, 26], fill=mix(face, shade, 0.5))
    d.line([2, 26, end - 2, 26], fill=shade)
    if style == "acier":
        for y in range(2, 6):  # la bande jaune et noire
            for x in range(2, end - 1):
                put(img, x, y, rgb("ffc83c") if (x + y) // 3 % 2 else rgb("30343e"))
        d.line([1, 6, end - 1, 6], fill=INK)
        d.line([2, 7, end - 2, 7], fill=light)
        for x in (3, end - 4):  # les rivets
            for y in (9, 22):
                d.rectangle([x, y, x + 1, y + 1], fill=shade)
                put(img, x, y, light)
    else:  # une corniche, des joints, et une fissure
        d.line([1, 6, end - 1, 6], fill=deep)
        d.line([2, 7, end - 2, 7], fill=light)
        for x in (10, 21):
            d.line([x, 2, x, 5], fill=deep)
            put(img, x + 1, 2, light)
        for x, y in ((2, 17), (3, 17), (4, 18), (28, 17), (27, 17), (29, 17), (5, 8), (5, 9), (4, 10), (4, 11),
                     (24, 8), (25, 9), (25, 10), (26, 11), (27, 12), (27, 13), (15, 8), (15, 9), (16, 10)):
            put(img, x, y, deep)
    red, hot, pale = rgb("ff5a3c"), rgb("ffd24a"), rgb("fff6d8")
    wild = mood in ("alerte", "alerte2", "chute")
    for side in (1, -1):
        at = lambda x: x if side > 0 else end - x
        box = lambda x0, y0, x1, y1, c: d.rectangle([min(at(x0), at(x1)), y0, max(at(x0), at(x1)), y1], fill=c)
        box(6, 11, 13, 18, deep)  # l'orbite
        if mood == "choc":  # les yeux plisses
            for x, y in ((7, 13), (8, 13), (9, 14), (10, 14), (11, 15), (12, 15), (10, 16), (9, 16), (8, 17), (7, 17)):
                put(img, at(x), y, INK)
        else:
            glow = rgb("b04a3c") if mood == "fatigue" else hot if wild else red
            box(7, 12, 12, 17, glow)
            box(7, 17, 12, 17, mix(glow, deep, 0.35))
            if mood == "fatigue":  # les paupieres tombent
                box(6, 11, 13, 14, shade)
                box(6, 14, 13, 14, INK)
                box(10, 15, 11, 16, INK)
            else:
                box(10, 14, 11, 16, INK)
                put(img, at(8), 15, pale)
        if mood not in ("choc", "fatigue"):  # les sourcils
            for k in range(10):
                y = 9 + k // 2
                put(img, at(5 + k), y, INK)
                put(img, at(5 + k), y + 1, INK)
    # La bouche : serree, ou la gueule ouverte.
    if wild:
        d.rectangle([6, 20, end - 6, 25], fill=rgb("4a1c28"), outline=INK)
        for x in range(8, end - 7, 4):
            d.line([x, 21, x + 1, 21], fill=tooth)
            put(img, x, 22, tooth)
            d.line([x + 1, 24, x + 2, 24], fill=mix(tooth, shade, 0.4))
    elif mood == "choc":
        d.rectangle([8, 21, end - 8, 24], fill=tooth, outline=INK)
        for x in range(11, end - 8, 3):
            put(img, x, 22, shade)
            put(img, x, 23, shade)
    else:
        d.line([10, 22, end - 10, 22], fill=INK)
        for x in (9, end - 9):
            put(img, x, 23, INK)
        d.line([11, 23, end - 11, 23], fill=light if mood == "repos" else shade)
    d.line([0, 27, end, 27], fill=INK)
    for x in range(0, PRESS, 4):  # huit crocs
        for y, (a, b) in enumerate(((0, 3), (0, 3), (1, 2), (1, 2))):
            for px in range(x + a, x + b + 1):
                put(img, px, 28 + y, WHITE if px == x + 1 and y < 2 else tooth if px < x + 2 else mix(tooth, shade, 0.5))
        put(img, x + 3, 28, INK)
    return img

def rod(style):
    """Le verin : la meme ligne partout, pour l'etirer."""
    light, face, shade, _, _ = map(rgb, PRESSES[style])
    colors = [INK, face, light, WHITE if style == "acier" else light, face, shade, INK]
    return picture(PRESS, PRESS, lambda x, y: colors[x - 12] if 12 <= x <= 18 else CLEAR)

# --------------------------------------------------------- Les stalactites
# Une ligne par monde, dans l'ordre de Theme::row (src/level.rs) : contour,
# eclat, clair, moyen, sombre ; puis ce qui la tient au plafond, haut et bas.
HANGING = {
    "prairie": ("3c2418", "e0b482", "b47c4c", "8c5a36", "684028", "7cd048", "3f9438"),
    "grotte": ("231928", "b8a4c0", "7c6c90", "5c4e70", "42365a", "8a80a8", "5f5878"),
    "desert": ("5c3018", "ffe8b0", "eab868", "cc9048", "a06830", "ffe0a0", "d8a050"),
    "glace": ("2c5490", "ffffff", "b8e8ff", "78c0f0", "4c90d4", "ffffff", "cfeaff"),
    "hante": ("2a1238", "d8a4f4", "9858c8", "70389c", "4c2470", "7ca050", "4c6c38"),
    "nuages": ("a0601c", "fffbd0", "ffe460", "ffc030", "e8922c", "ffffff", "d4d8f8"),
    "usine": ("262838", "ffffff", "b4c0d0", "8490a8", "586480", "ffc830", "30303c"),
    "lune": ("0c4450", "e0fff4", "80f0d0", "38bca8", "1c8088", "b0b0c4", "74748c"),
    "bonbon": ("8c2048", "ffffff", "fff4f4", "f04c70", "c02c54", "ffb0d0", "f078a8"),
    "ocean": ("4c1c5c", "ffe4f4", "f4a0d0", "cc68b0", "904088", "ff9c80", "d85c68"),
    "neon": ("ff48b8", "ffffff", "6c2c9c", "48207c", "30145c", "60f8ff", "28a8e0"),
    "chateau": ("1c1824", "e8e4f0", "8c8898", "686474", "484454", "504858", "302a38"),
    "ile": ("3c3c28", "f0f0c8", "b8b888", "909068", "68684c", "68c858", "2f8c48"),
    "pirate": ("2c2430", "ffffff", "dce4f0", "a8b4cc", "78849c", "b07840", "784c28"),
}

def spike(world, center, half, length):
    """Les pixels d'une pointe : de quel cote de son axe (de -1 a 1), a quelle
    part de sa longueur, et sa demi-largeur a cet endroit."""
    shape = {}
    for y in range(length):
        down, axis = y / length, center
        w = half * (1 - down) ** 0.75
        if world in ("prairie", "hante"):  # une racine, une ronce
            axis += (1.3 if world == "hante" else 0.9) * math.sin(y * 0.5) * min(1, 1.6 * (1 - down))
            w = half * 0.85 * (1 - down) ** 0.65
        elif world in ("grotte", "ile"):  # une roche cassee, par paliers
            w = half * (1 - (y // 3 * 3) / length) ** 0.8 + (0.4 if y % 3 == 0 else 0)
        elif world == "desert":  # des couches de gres, usees par le vent
            w = half * (1 - down) ** 0.6 * (1.0 if y // 3 % 2 else 0.84)
        elif world == "glace":
            w *= 1 + 0.08 * math.sin(y * 1.4)
        elif world == "nuages":  # un eclair
            part = down * 3 % 1  # trois traits penches, qui se decalent d'un coup
            axis += half * 0.42 * (1 - 2 * part) * (1 - 0.5 * down)
            w = half * 0.55 * (1 - down) ** 0.6
        elif world in ("lune", "neon"):  # un cristal : droit, puis pointu
            w = half * 0.8 * min(1, 1.9 * (1 - down))
        elif world == "usine":
            w = half * (1 - down) ** 0.85
        elif world == "chateau":  # une lance de grille
            w = half * 0.3 if down < 0.45 else half * 0.95 * (1 - (down - 0.45) / 0.55) ** 0.8
        elif world == "pirate":  # une lame, sous sa garde
            w = half * (0.3 if y < 6 else 0.5 * min(1, 3.4 * (1 - down)))
        for x in range(16):
            if abs(x - axis) <= max(w, 0.5):
                shape[(x, y)] = (x - axis) / max(w, 1), down
    return shape

def shade(world, x, y, side, down, tones):
    """La couleur de l'interieur."""
    edge, pale, light, middle, dark = tones
    color = pale if -0.62 < side < -0.3 else light if side < 0.1 else middle if side < 0.5 else dark
    if world == "prairie" and (y + round(1.5 * side)) % 5 == 4:
        color = mix(color, edge, 0.35)
    if world == "grotte":  # la lave brille dans une fissure
        crack = [0, 1, 1, 0, -1, -1][y // 2 % 6] * 0.28
        if abs(side - crack) < 0.17 and y > 4:
            color = rgb("ffe070") if y % 5 == 2 else rgb("ff8a2c")
    if world == "desert":
        color = mix(color, [edge, pale, edge][y // 3 % 3], [0.28, 0.12, 0.05][y // 3 % 3])
    if world == "glace" and (y + round(2 * side)) % 6 == 5 and side > -0.3:
        color = mix(color, edge, 0.25)
    if world == "usine":  # le filet d'une vis
        turn = (y + round(2.4 * side)) % 4
        color = pale if turn == 0 and side < 0.2 else light if turn in (0, 1) else dark if turn == 3 else middle
    if world in ("lune", "neon"):  # des facettes nettes
        color = light if side < -0.25 else middle if side < 0.35 else dark
        if world == "lune" and -0.45 < side < -0.05 and down < 0.7:
            color = pale
        if world == "neon" and abs(side) < 0.2 and down < 0.8:
            color = rgb("60f8ff")
    if world == "bonbon":  # un sucre d'orge
        stripe = (y + round(2.5 * side)) % 6 < 3
        color = (middle if side < 0.45 else dark) if stripe else (pale if side < 0.45 else rgb("f0c8d4"))
    if world == "ocean" and (y - round(2.2 * side)) % 4 == 3:  # une corne torsadee
        color = dark
    if world == "chateau" and down > 0.8:
        color = rgb("ff6048") if side < 0 else rgb("c02c34")
    if world == "ile" and (x * 5 + y * 3) % 11 == 0:
        color = rgb("68c858")
    if world == "pirate":
        color = pale if side < -0.35 else light if side < 0.2 else middle
    return color

def icicle(world, spikes):
    """Pour chaque pointe, son milieu, sa demi-largeur et sa longueur."""
    *tones, top, under = map(rgb, HANGING[world])
    edge = tones[0]
    img = Image.new("RGBA", (16, 24))
    shape = {}
    for one in spikes:
        shape.update(spike(world, *one))
    for (x, y), (side, down) in shape.items():
        rim = any(place not in shape for place in ((x - 1, y), (x + 1, y), (x, y + 1))) and (y or x in (0, 15))
        img.putpixel((x, y), edge if rim else shade(world, x, y, side, down, tones))
        tip = {"glace": tones[1], "grotte": rgb("ffe070"), "lune": tones[1], "neon": tones[1]}.get(world)
        if rim and down > 0.9 and tip:
            put(img, x, y, tip)
    if world == "hante":  # des epines
        for center, half, length in spikes:
            for k, y in enumerate(range(5, length - 5, 4)):
                xs = [x for x in range(16) if (x, y) in shape and abs(x - center) <= half + 2]
                x, out = (max(xs) + 1, 1) if k % 2 else (min(xs) - 1, -1)
                put(img, x, y, edge)
                put(img, x + out, y - 1, edge)
    if world == "pirate":  # la poignee et la garde, plantees dans le bois
        for center, half, length in spikes:
            for x in range(math.ceil(center - half * 0.8), math.floor(center + half * 0.8) + 1):
                put(img, x, 6, rgb("ffd84c"))
                put(img, x, 7, rgb("b87420"))
            for y in range(6):
                for x in range(16):
                    if (x, y) in shape:
                        put(img, x, y, rgb("6c3040") if y % 2 else rgb("94485a"))
    # Ce qui la tient au plafond.
    drops = {"prairie": [3, 1, 4, 2, 1, 3, 2], "nuages": [2, 3, 4, 4, 3, 2, 3], "bonbon": [2, 4, 5, 3, 1, 3, 2],
             "ile": [2, 5, 2, 1, 3, 6, 2], "hante": [2, 1, 3, 4, 1, 2, 1], "ocean": [3, 2, 1, 3, 4, 2, 1]}
    flat = world in ("usine", "chateau", "neon", "pirate")
    for x, y in [(x, y) for x in (0, 15) for y in range(3)]:
        put(img, x, y, CLEAR)  # des coins ronds
    for x in range(0 if flat else 1, 16 if flat else 15):
        deep = 2 if flat else drops.get(world, [1, 2, 1, 1, 2, 3, 1])[x % 7]
        for y in range(1 + deep):
            color = top if y < max(1, deep) else under
            if world == "usine":
                color = edge if y == 2 else top if (x + y) % 6 < 3 else under
            elif flat and y == 2:
                color = under
            put(img, x, y, color)
        if world == "chateau" and x % 5 == 2:
            put(img, x, 1, tones[1])
    return img

# ---------------------------------------------------------------- La mine
def mine(lit):
    """Elle dort ; allumee, elle est furieuse."""
    img = Image.new("RGBA", (22, 22))
    d = ImageDraw.Draw(img)
    for k in range(8):
        a, side = k * TAU / 8, k * TAU / 8 + math.pi / 2
        x, y = 10.5 + 10.4 * math.cos(a), 10.5 + 10.4 * math.sin(a)
        foot = [(10.5 + 6 * math.cos(a) + w * math.cos(side), 10.5 + 6 * math.sin(a) + w * math.sin(side)) for w in (-3, 3)]
        d.polygon([(round(u), round(v)) for u, v in foot + [(x, y)]], fill=rgb("ff8a6a" if lit else "c4ccdc"), outline=INK)
    # Pareilles des quatre cotes.
    corner = img.crop((0, 0, 11, 11))
    top = Image.new("RGBA", (22, 11))
    top.paste(corner, (0, 0))
    top.paste(corner.transpose(Image.FLIP_LEFT_RIGHT), (11, 0))
    img.paste(top, (0, 0))
    img.paste(top.transpose(Image.FLIP_TOP_BOTTOM), (0, 11))
    ball(img, 10.5, 10.5, 7.8, [rgb(c) for c in (("ffb0a0", "e04a4a", "a82838", "701c30") if lit else ("a4b0cc", "66708e", "485070", "343a54"))])
    for x in (4, 8, 13, 17):  # des rivets
        put(img, x, 15 if x in (4, 17) else 17, INK)
    if lit:
        for x, brow in ((6, ((5, 7), (6, 7), (7, 8), (8, 8))), (12, ((13, 8), (14, 8), (15, 7), (16, 7)))):
            for dx in range(3):
                for dy in range(3):
                    put(img, x + dx, 9 + dy, WHITE)
            put(img, x + 1, 10, INK)
            for place in brow:
                put(img, *place, INK)
        for x in range(7, 15):
            put(img, x, 14, INK)
            put(img, x, 15, WHITE if x % 2 else INK)
    else:
        for x in (6, 12):
            for dx, dy in ((0, 0), (1, 1), (2, 1), (3, 0)):
                put(img, x + dx, 10 + dy, INK)
        for x in (5, 16):
            put(img, x, 13, rgb("c07890"))
        put(img, 10, 14, INK)
        put(img, 11, 14, INK)
    return img

SMOKE = [rgb("4a4456"), rgb("7c7488"), rgb("b4acbc")]

def blast(step, dry=False):
    """Un eclair, une boule de feu, puis un anneau de bulles, ou de la fumee."""
    def edge(angle, seed):
        return 1 + 0.09 * math.sin(7 * angle + seed) + 0.06 * math.sin(12 * angle - 2 * seed)
    def paint(x, y):
        dx, dy = x - 35.5, y - 35.5
        far, angle = math.hypot(dx, dy), math.atan2(dy, dx)
        r = far / edge(angle, step * 1.7)
        if step == 0:
            star = 11 + 9 * abs(math.cos(4 * angle)) ** 3
            return WHITE if far < star * 0.6 else FIRE[2] if far < star * 0.85 else FIRE[1] if far < star else CLEAR
        if step == 1:
            for size, color in ((8, WHITE), (16, FIRE[3]), (22, FIRE[2]), (27, FIRE[1]), (31, FIRE[0])):
                if r < size:
                    return color
            return CLEAR
        if step == 2:
            if 31 < far < 34.5 and not dry:
                return rgb("e8fbff" if far > 33 else "9ad4f4")
            hole = math.sin(5 * angle + 1) + math.sin(3 * angle + far * 0.4) > 0.5 and far > 9
            if hole or r > 26:
                if dry:
                    return SMOKE[0] if r < 30 else CLEAR
                return rgb("7fb8e8", 150) if far < 31 else CLEAR
            return FIRE[2] if r < 11 else FIRE[1] if r < 19 else FIRE[0]
        return CLEAR
    img = picture(72, 72, paint)
    if dry:
        for k in range(14 if step >= 2 else 0):  # des bouffees, plus petites a la fin
            a, r = k * TAU / 14 + 0.1, (6 if step == 2 else 4) + k % 3
            far = (25 if k % 2 else 28) if step == 2 else (27 if k % 2 else 31) - r / 2
            cx, cy = 35.5 + far * math.cos(a), 35.5 + far * math.sin(a)
            for x in range(int(cx - r), int(cx + r) + 2):
                for y in range(int(cy - r), int(cy + r) + 2):
                    if 0 <= x < 72 and 0 <= y < 72 and math.hypot(x - cx, y - cy) <= r:
                        near = math.hypot(x - cx + r / 3, y - cy + r / 3)
                        img.putpixel((x, y), SMOKE[2 if near < r * 0.6 else 1 if near < r * 1.05 else 0])
        return img
    for k in range(16 if step >= 2 else 0):
        a, r = k * TAU / 16 + 0.2, 1.8 + k % 3
        far = (31 if k % 2 else 24) + (step == 3) * (k % 3 - 1)
        cx, cy = 35.5 + far * math.cos(a) * 0.96, 35.5 + far * math.sin(a) * 0.96
        for x in range(int(cx - r), int(cx + r) + 2):
            for y in range(int(cy - r), int(cy + r) + 2):
                gap = math.hypot(x - cx, y - cy)
                if gap <= r:
                    put(img, x, y, rgb("6cc0ec") if gap > r - 1 else rgb("d4f2ff", 150))
        put(img, cx - r * 0.35, cy - r * 0.35, WHITE)
    return img

def chain():
    colors = {"k": INK, "l": rgb("c4ccdc"), "m": rgb("7c869c"), "d": rgb("525a70")}
    img = Image.new("RGBA", (6, 8))
    stamp(img, 0, 0, [".kllk.", "kl..mk", "kl..mk", "kl..dk", ".kmdk.", "..lm..", "..lm..", "..md.."], colors)
    return img

# -------------------------------------------------------------- Le geyser
SAND = [rgb(c) for c in ("fff6d4", "f4d592", "dcae66", "a87438")]
WATER = [rgb(c) for c in ("ffffff", "c4f0ff", "7fd0f2", "3c90cc")]

def jet(phase, top, colors):
    """Quatre images qui montent en boucle ; `top` : le panache du sommet."""
    turn = TAU * phase / 4
    def column(x, y):
        flow = (y + phase * 4) % 16
        wave = 1.2 * math.sin(TAU * flow / 16)
        left, right = 5 + wave, 18 + 1.2 * math.sin(TAU * flow / 16 + 2)
        if not left <= x <= right:
            return CLEAR
        if x - left < 1 or right - x < 1:
            return colors[3]
        streak = math.sin(TAU * flow / 16 + x * 2.4) + 0.7 * math.sin(2 * TAU * flow / 16 + x * 1.3) - abs(x - 11) * 0.13
        return colors[0] if streak > 0.35 else colors[1] if streak > -0.75 else colors[2]
    img = picture(24, 16, column)
    if top:
        for x in range(24):
            for y in range(8):
                img.putpixel((x, y), CLEAR)
        discs = [(12 + side * 1.0, 7.5 + drop + 0.8 * math.sin(turn + k), r) for k, (side, drop, r) in enumerate(
            ((-8, 3, 3.2), (8, 3, 3.2), (-5, 0, 4.2), (5, 0, 4.2), (0, -2, 5)))]
        inside = lambda x, y: any(math.hypot(x - a, y - b) <= r for a, b, r in discs)
        for x in range(24):
            for y in range(16):
                if not inside(x, y):
                    continue
                rim = not all(inside(x + i, y + j) for i, j in ((1, 0), (-1, 0), (0, -1)))
                a, b, r = min(discs, key=lambda c: math.hypot(x - c[0], y - c[1]) / c[2])
                lit = (y - b) / r + 0.4 * (x - a) / r
                if not rim or y < 13:
                    img.putpixel((x, y), colors[3] if rim else colors[0] if lit < -0.1 else colors[1] if lit < 0.6 else colors[2])
        for k in range(4):  # des gouttes qui retombent
            side = -1 if k % 2 else 1
            put(img, 12 + side * (10 + k // 2), 7 + (k * 3 + phase * 2) % 8, colors[k % 2])
    return img

def vent():
    """Le trou d'ou il sort : un petit crateres de sable."""
    img = Image.new("RGBA", (24, 16))
    for y, (left, right) in enumerate(((7, 16), (5, 18), (3, 20), (1, 22), (0, 23))):
        for x in range(left, right + 1):
            hole = y < 2 and 9 - y < x < 14 + y
            rim = x in (left, right) or y == 0
            put(img, x, 11 + y, rgb("5c3820") if hole else SAND[3] if rim else SAND[0] if y == 1 or x < left + 3 else SAND[1 + (x * 5 + y * 3) % 2])
    return img

# -------------------------------------------------------------- La baleine
def whale(tail=0, blink=False, puffed=False):
    """Son dos est le haut de l'image : 56x26. `tail` : la queue, de -2 a 3."""
    img = Image.new("RGBA", (56, 26))
    d = ImageDraw.Draw(img)
    light, body, shade, deep = (rgb(c) for c in ("9cc8ff", "5688dc", "3c66b4", "2c4c90"))
    lift = lambda y: max(0, y + tail)
    d.polygon([(42, 13), (47, 9), (49, lift(6)), (45, lift(1)), (50, lift(2)), (52, lift(4)), (55, lift(0)), (54, lift(7)), (51, 15), (44, 21)],
              fill=body, outline=INK)
    d.line([(46, 16), (50, 11), (51, lift(6))], fill=shade)
    mask = Image.new("L", img.size)
    ImageDraw.Draw(mask).rounded_rectangle([0, 0, 47, 25], 10, fill=255)
    inside = lambda x, y: 0 <= x < 48 and 0 <= y < 26 and mask.getpixel((x, y)) > 0
    edge = 14 - 2 * puffed
    for x in range(48):
        # Le ventre remonte vers la bouche.
        belly = edge + (0 if x < 14 else ((x - 14) / 30) ** 2 * 11)
        for y in range(26):
            if not inside(x, y):
                continue
            if not (inside(x - 1, y) and inside(x + 1, y) and inside(x, y - 1) and inside(x, y + 1)):
                color = INK
            elif y > belly and x < 43:
                color = rgb("fbfdff") if y < belly + 3 else rgb("dce8fa") if y < 23 else rgb("b4c8e8")
                if (x + 1) % 5 == 0 and y > belly + 2:
                    color = rgb("a8c0e4")
            else:
                color = light if y == 1 or y == 2 and 8 < x < 36 else body if y < 11 else shade if y < 19 else deep
            img.putpixel((x, y), color)
    for x, y in ((30, 5), (34, 7), (37, 4), (27, 8), (40, 9)):  # des taches claires
        put(img, x, y, light)
    d.polygon([(24, 16), (31, 16), (33, 22), (28, 21)], fill=body, outline=INK)  # la nageoire
    d.line([26, 17, 30, 17], fill=light)
    if blink or puffed:
        for dx, dy in ((0, 0), (1, -1), (2, -1), (3, 0)) if puffed else ((0, 0), (1, 1), (2, 1), (3, 0)):
            put(img, 8 + dx, 9 + dy, INK)
    else:
        d.rectangle([8, 7, 10, 10], fill=INK)
        d.rectangle([8, 7, 9, 8], fill=WHITE)
        put(img, 10, 10, rgb("6a8ce0"))
    if puffed:
        d.ellipse([1, 11, 8, 18], fill=rgb("ffb4c4"), outline=rgb("e07c98"))
        d.line([10, 15, 12, 15], fill=INK)
    else:
        for x in (4, 5, 6, 13, 14):
            put(img, x, 12, rgb("f49ab4"))
        for x in range(1, 14):  # un sourire
            put(img, x, 14 if x < 12 else 13, INK)
    d.rectangle([20 - puffed, 0, 27 + puffed, 1], fill=INK)  # l'event
    d.line([21, 1, 26, 1], fill=deep)
    return img

def sheet(name, rows, bleed=False):
    """Une marge d'un pixel. `bleed` : une copie du bord, contre les raccords."""
    w, h = rows[0][0].size
    img = Image.new("RGBA", ((w + 2) * len(rows[0]), (h + 2) * len(rows)))
    for r, row in enumerate(rows):
        for c, frame in enumerate(row):
            x, y = c * (w + 2) + 1, r * (h + 2) + 1
            if bleed:
                for box, place in (((0, 0, w, 1), (0, -1)), ((0, h - 1, w, h), (0, h)),
                                   ((0, 0, 1, h), (-1, 0)), ((w - 1, 0, w, h), (w, 0))):
                    img.paste(frame.crop(box), (x + place[0], y + place[1]))
            img.paste(frame, (x, y))
    img.save(f"assets/{name}.png", optimize=True)

if __name__ == "__main__":
    loop = lambda draw, *args: [draw(i, *args) for i in range(FRAMES)]
    orange = "fff0b0", "ffb040", "f07824", "a83c1c", "5c1c24"
    blue = "d8faff", "6cc8ff", "3c88ec", "2850b0", "1c2866"
    sheet("traps", [loop(meteor), loop(shell), loop(cannonball), loop(ice_shot), loop(portal, orange, 1), loop(portal, blue, -1)])
    small = gun().crop((20, 0, 36, 16))
    sheet("gadgets", [loop(emitter, 0), loop(emitter, 1), loop(emitter, 2), loop(beam), loop(impact), [small] * FRAMES], bleed=True)
    sheet("cannon", [shots(gun, "spark")])
    sheet("ice_cannon", [shots(ice_gun, "frost")])
    moods = "repos", "alerte", "alerte2", "chute", "choc", "fatigue"
    sheet("crusher", [[frame for style in PRESSES for frame in [crusher(style, mood) for mood in moods] + [rod(style)]]])
    shapes = [(7.5, 6.6, 24)], [(5, 4.8, 24), (12, 2.9, 15)]
    sheet("icicle", [[icicle(world, shape) for shape in shapes] for world in HANGING])
    sheet("mine", [[mine(False), mine(True)]])
    sheet("blast", [[blast(step, dry) for dry in (False, True) for step in range(4)]])
    chain().save("assets/chain.png")
    jets = [[jet(i, top, colors) for top in (False, True) for i in range(4)] for colors in (SAND, WATER)]
    sheet("geyser", [jets[0] + [vent()], jets[1] + [Image.new("RGBA", (24, 16))]])
    sheet("whale", [[whale(-2), whale(0), whale(3), whale(0, blink=True), whale(1, puffed=True)]])
    print("Pieges et objets generes dans assets/")
