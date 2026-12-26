"""Genere les images de la foret sans lumiere du bois hante (pip install pillow) :
- assets/night.png : la chauve-souris, le serpent et le cerf, une ligne chacun.
  Dix images de 32x32 : voir `night` dans src/art.rs. Ils regardent a gauche.
- assets/night_eyes.png : la meme chose, avec seulement ce qui brille ;
- assets/door.png : la porte, eteinte puis allumee, puis celle du bateau ;
- assets/night_lights.png : un champignon qui brille, l'etincelle d'une piece,
  la lanterne du bateau ;
- assets/dark.png : le noir, avec un trou de lumiere au milieu."""
import math
from PIL import Image, ImageDraw

def rgb(text, alpha=255):
    return tuple(int(text[i:i + 2], 16) for i in (0, 2, 4)) + (alpha,)

INK = rgb("231928")
SIZE = 32

def new(size=(SIZE, SIZE)):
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

def glow(points, color, halo=True):
    """Seulement les points qui brillent, avec un petit halo."""
    img = new()
    if halo:
        for x, y in points:
            for dx in range(-2, 3):
                for dy in range(-2, 3):
                    place = (x + dx, y + dy)
                    if 0 < abs(dx) + abs(dy) < 4 and all(0 <= v < SIZE for v in place):
                        alpha = 90 if abs(dx) + abs(dy) == 1 else 40
                        if img.getpixel(place)[3] < alpha:
                            img.putpixel(place, color[:3] + (alpha,))
    for place in points:
        img.putpixel(place, color)
    return img

def flat(img):
    """Ecrase contre le sol."""
    box = img.getbbox()
    out = new()
    out.paste(img.crop(box).resize((box[2] - box[0], 6), Image.NEAREST), (box[0], SIZE - 6))
    return out

# --- La chauve-souris ---
FUR, FUR_LIGHT, WING, WING_LIGHT = rgb("6e4c96"), rgb("9670be"), rgb("452e66"), rgb("5e4288")
RED = rgb("ff5a46")

def bat(lift, mouth=False):
    """`lift` : la hauteur du bout des ailes, de -8 (en bas) a 8."""
    img = new()
    d = ImageDraw.Draw(img)
    for side in (-1, 1):
        tip = (16 + side * 14, 15 - lift)
        elbow = (16 + side * 8, 12 - lift // 2)
        d.polygon([(16 + side * 3, 13), elbow, tip, (16 + side * 11, 18 - lift // 2),
                   (16 + side * 7, 17 - lift // 4), (16 + side * 3, 19)], fill=WING)
        d.line([(16 + side * 3, 13), elbow, tip], fill=WING_LIGHT)
    d.ellipse((12, 11, 19, 20), fill=FUR)
    d.ellipse((13, 15, 18, 19), fill=FUR_LIGHT)
    for x in (12, 18):  # oreilles
        d.polygon([(x, 12), (x + (0 if x == 12 else 1), 7), (x + 2 if x == 12 else x - 1, 11)], fill=FUR)
    img = outline(img)
    eyes = [(14, 13), (17, 13)]
    for place in eyes:
        img.putpixel(place, RED)
    if mouth:
        d = ImageDraw.Draw(img)
        d.rectangle((14, 15, 17, 16), fill=INK)
    for x in (14, 17):  # crocs
        img.putpixel((x, 16 if mouth else 15), (255, 255, 255, 255))
    return img, glow(eyes, RED)

def sleeping_bat(peek=False):
    """Pendue au plafond, dans ses ailes : le plafond est a la ligne 8."""
    img = new()
    d = ImageDraw.Draw(img)
    d.line((14, 8, 14, 11), fill=FUR)
    d.line((17, 8, 17, 11), fill=FUR)
    d.ellipse((11, 10, 20, 21), fill=WING)
    d.line((15, 11, 15, 19), fill=WING_LIGHT)
    d.ellipse((12, 17, 19, 23), fill=FUR)
    d.polygon([(12, 22), (13, 26), (14, 22)], fill=FUR)
    d.polygon([(17, 22), (18, 26), (19, 22)], fill=FUR)
    img = outline(img)
    eyes = [(14, 20), (17, 20)]
    for place in eyes:
        img.putpixel(place, RED if peek else INK)
    return img, glow(eyes, RED) if peek else new()

def bats():
    fly = [bat(7), bat(2), bat(-6), bat(1)]
    return fly + [sleeping_bat(True), (flat(fly[0][0]), new()), bat(8, True), bat(5, True),
                  sleeping_bat(), sleeping_bat()]

# --- Le serpent ---
SKIN, SKIN_DARK, BELLY = rgb("58a24e"), rgb("2f6e46"), rgb("e6dc82")
YELLOW = rgb("ffe646")

def snake(path, head, mouth=False, tongue=False, awake=True):
    """`path` : les points du corps, de la tete a la queue."""
    img = new()
    d = ImageDraw.Draw(img)
    for i, (x, y) in enumerate(path):
        thick = 2 if i < len(path) * 0.75 else 1
        color = SKIN_DARK if i // 3 % 2 else SKIN
        d.rectangle((x, y - thick, x + 1, y + thick - 1), fill=color)
        if thick == 2:
            d.point([(x, y + 1), (x + 1, y + 1)], fill=BELLY)
    x, y = head
    d.ellipse((x - 4, y - 3, x + 3, y + 2), fill=SKIN)
    img = outline(img)
    d = ImageDraw.Draw(img)
    if mouth:
        d.polygon([(x - 5, y - 2), (x - 1, y), (x - 5, y + 2)], fill=rgb("c83250"))
        img.putpixel((x - 4, y - 2), (255, 255, 255, 255))
        img.putpixel((x - 4, y + 1), (255, 255, 255, 255))
    elif tongue:
        d.line((x - 7, y + 1, x - 5, y + 1), fill=rgb("ff5a78"))
    eye = [(x - 1, y - 2), (x - 2, y - 2)]
    for place in eye:
        img.putpixel(place, YELLOW if awake else INK)
    return img, glow(eye, YELLOW) if awake else new()

def snakes():
    def crawl(step):
        wave = lambda x: 28 + round(1.6 * math.sin((x + step * 3.5) * 0.6))
        return snake([(x, wave(x)) for x in range(6, 30)], (6, 26), tongue=step == 1)
    walk = [crawl(i) for i in range(4)]
    coil = [(8, 17), (9, 18), (10, 20), (11, 22), (11, 24)]
    loops = [(x, 29) for x in range(8, 24)] + [(x, 26) for x in range(22, 9, -1)]
    ready = snake(coil + loops, (8, 16), tongue=True)
    stretched = [(x, 26 + (x > 12) + (x > 20)) for x in range(5, 31)]
    bite = snake(stretched, (6, 25), mouth=True)
    tired = snake([(x, 29) for x in range(6, 30)], (6, 28), awake=False)
    return walk + [ready, (flat(walk[0][0]), new()), bite, bite, tired, tired]

# --- Le cerf ---
COAT, COAT_DARK, COAT_LIGHT = rgb("5c5a8c"), rgb("3e3c66"), rgb("8c8cbe")
HORN, HORN_LIGHT = rgb("78dcf0"), rgb("d2faff")

def stag(legs, low=0, lean=0, awake=True):
    """`legs` : le decalage du bas de chaque patte ; `low` : la tete baissee."""
    img = new()
    d = ImageDraw.Draw(img)
    for i, (x, move) in enumerate(zip((12, 23, 15, 26), legs)):
        color = COAT_DARK if i < 2 else COAT
        d.line((x, 21, x + move, 30), fill=color, width=2)
    d.ellipse((10, 14, 28, 23), fill=COAT)
    d.rectangle((13, 21, 25, 22), fill=COAT_LIGHT)
    d.rectangle((28, 14, 29, 17), fill=COAT_LIGHT)  # queue
    hx, hy = 7 + lean, 10 + low
    d.polygon([(11, 20), (hx + 1, hy + 2), (hx + 5, hy), (17, 15)], fill=COAT)
    d.rectangle((hx - 1, hy - 1, hx + 5, hy + 3), fill=COAT)
    d.rectangle((hx - 4, hy + 1, hx, hy + 3), fill=COAT_LIGHT)  # museau
    d.rectangle((hx + 5, hy - 2, hx + 7, hy - 1), fill=COAT_DARK)  # oreille
    horns = []
    trunk = [(hx + 3, hy - 2), (hx + 4, hy - 4), (hx + 5, hy - 6), (hx + 7, hy - 8)]
    if low > 4:  # les bois pointes vers l'avant
        trunk = [(hx + 1, hy - 2), (hx - 1, hy - 4), (hx - 3, hy - 5), (hx - 5, hy - 6)]
        spikes = [((hx - 1, hy - 4), (hx - 4, hy - 2)), ((hx + 1, hy - 3), (hx, hy - 8)),
                  ((hx - 3, hy - 5), (hx - 3, hy - 9))]
    else:
        spikes = [((hx + 4, hy - 4), (hx + 1, hy - 6)), ((hx + 5, hy - 6), (hx + 3, hy - 9)),
                  ((hx + 4, hy - 4), (hx + 9, hy - 5))]
    layer = new()
    ld = ImageDraw.Draw(layer)
    ld.line(trunk, fill=HORN)
    for a, b in spikes:
        ld.line((a, b), fill=HORN)
        if 0 <= b[0] < SIZE and 0 <= b[1] < SIZE:
            layer.putpixel(b, HORN_LIGHT)
    img = outline(img)
    # Un contour aux bois aussi, derriere eux.
    back = outline(layer)
    back.alpha_composite(img)
    back.alpha_composite(layer)
    img = back
    d = ImageDraw.Draw(img)
    for x, move in zip((12, 23, 15, 26), legs):  # sabots
        d.rectangle((x + move - 1, 30, x + move, 31), fill=INK)
    img.putpixel((hx - 4, hy + 1), INK)
    eye = [(hx + 1, hy)]
    img.putpixel(eye[0], HORN_LIGHT if awake else INK)
    shine = glow(eye, HORN_LIGHT) if awake else new()
    # Les bois brillent faiblement dans le noir.
    faint = layer.copy()
    faint.putalpha(layer.getchannel("A").point(lambda a: a * (200 if awake else 90) // 255))
    shine.alpha_composite(faint)
    return img, shine

def stags():
    walk = [stag((-2, 1, 2, -2)), stag((0, 0, 0, 0)), stag((2, -2, -2, 1)), stag((0, 0, 0, 0))]
    return walk + [stag((-3, 0, 1, 0), low=6, lean=-1), (flat(walk[0][0]), new()),
                   stag((-5, 4, -4, 3), low=6, lean=-1), stag((3, -4, 4, -3), low=7, lean=-1),
                   stag((-1, 1, 1, 1), low=5, awake=False), stag((-1, 1, 1, 1), low=6, awake=False)]

def sheet(rows, cell):
    """Un pixel transparent autour de chaque image."""
    w, h = cell[0] + 2, cell[1] + 2
    out = Image.new("RGBA", (w * len(rows[0]), h * len(rows)))
    for y, row in enumerate(rows):
        for x, img in enumerate(row):
            out.paste(img, (x * w + 1, y * h + 1))
    return out

animals = [bats(), snakes(), stags()]
sheet([[img for img, _ in row] for row in animals], (SIZE, SIZE)).save("assets/night.png")
sheet([[eyes for _, eyes in row] for row in animals], (SIZE, SIZE)).save("assets/night_eyes.png")

# --- La porte ---
def door(lit):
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

def ship_door(lit):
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

sheet([[door(False), door(True), ship_door(False), ship_door(True)]], (28, 36)).save("assets/door.png")

# --- Le champignon et l'etincelle ---
def mushroom(bright):
    img = new()
    for y in range(SIZE):
        for x in range(SIZE):
            far = math.hypot(x - 15.5, (y - 23) * 1.1)
            for radius, alpha in ((7, 70), (11, 40), (14 + bright, 18)):
                if far < radius:
                    img.putpixel((x, y), rgb("5ae6dc", alpha))
                    break
    shape = new()
    d = ImageDraw.Draw(shape)
    d.rectangle((14, 25, 17, 31), fill=rgb("c8f0e6"))
    d.pieslice((9, 18, 22, 31), 180, 360, fill=rgb("3cc8c8" if bright else "32b0b8"))
    for x, y in ((12, 22), (16, 20), (19, 23)):
        d.rectangle((x, y, x + 1, y), fill=rgb("e6fff5"))
    img.alpha_composite(outline(shape))
    return img

def spark():
    img = new()
    for i in range(-3, 4):
        color = rgb("fffadc" if abs(i) < 2 else "ffd640", 255 if abs(i) < 3 else 150)
        img.putpixel((16 + i, 16), color)
        img.putpixel((16, 16 + i), color)
    return img

def lantern(bright):
    img = new()
    for y in range(SIZE):
        for x in range(SIZE):
            far = math.hypot(x - 15.5, y - 24)
            for radius, alpha in ((7, 80), (11, 45), (14 + bright, 20)):
                if far < radius:
                    img.putpixel((x, y), rgb("ffc850", alpha))
                    break
    shape = new()
    d = ImageDraw.Draw(shape)
    metal = rgb("9a6a24")
    d.arc((12, 14, 19, 21), 180, 360, fill=metal)
    d.rectangle((12, 18, 19, 19), fill=metal)
    d.rectangle((12, 20, 19, 28), fill=rgb("ffd66e" if bright else "f0b848"))
    d.rectangle((15, 22 - bright, 16, 27), fill=rgb("fffadc"))
    d.rectangle((11, 29, 20, 31), fill=metal)
    img.alpha_composite(outline(shape))
    return img

sheet([[mushroom(0), mushroom(1), spark(), lantern(0), lantern(1)]], (SIZE, SIZE)).save("assets/night_lights.png")

# --- Le noir : transparent au milieu, puis de plus en plus noir, par paliers ---
DARK = 240
STEPS = [(54, 0), (62, 60), (70, 115), (78, 165), (86, 205), (94, 235)]
def darkness(change):
    img = Image.new("RGBA", (DARK, DARK), (6, 4, 14, 255))
    middle = (DARK - 1) / 2
    for y in range(DARK):
        for x in range(DARK):
            far = math.hypot(x - middle, y - middle) - change
            # Une pixel sur deux passe un peu plus tard : le bord est moins net.
            far += 2 if (x + y) % 2 else 0
            for radius, alpha in STEPS:
                if far < radius:
                    img.putpixel((x, y), (6, 4, 14, alpha))
                    break
    return img

sheet([[darkness(0), darkness(1), darkness(2)]], (DARK, DARK)).save("assets/dark.png")
print("Images de la foret sans lumiere generees")
