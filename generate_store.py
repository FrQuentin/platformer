"""Compose les images de la page Steam (pip install pillow), dans
steam-page, avec les images du jeu. Voir docs/steam.md.

    python3 generate_store.py && python3 check_store.py

Chaque format a sa propre scene. Le decor est dessine en petit, puis agrandi
d'un nombre entier ; les personnages et le logo ont le leur, comme sur
docs/cover.png. Rien n'est jamais etire."""
import math
from pathlib import Path

from PIL import Image, ImageOps

from generate_cover import grow, load
from generate_grounds import WORLDS

OUT = Path("steam-page")
# Le dessin du decor : ses 212 premieres lignes sont au-dessus du sol.
SKYLINE = 212
# Le monde de la jaquette, dans grounds.png.
FIELD = "meadow"


def trim(image):
    return image.crop(image.getbbox())


def put(canvas, image, x, y):
    """Comme alpha_composite, mais l'image peut depasser de partout."""
    left, top = max(0, -x), max(0, -y)
    right, low = min(image.width, canvas.width - x), min(image.height, canvas.height - y)
    if right > left and low > top:
        canvas.alpha_composite(image.crop((left, top, right, low)), (x + left, y + top))


def logo(tuck=0):
    """Les lettres et la queue. `tuck` : la queue rentre derriere le U, quand la
    place manque."""
    letters, tail = load("ui/logo.png"), load("ui/logo_tail.png")
    image = Image.new("RGBA", (190, 50))
    image.alpha_composite(tail.crop((1, 1, 37, 41)), (130 - tuck, 5))
    if tuck:  # on ne la voit pas dans le creux du U
        image.paste((0, 0, 0, 0), (0, 0, 27 * 4 + 20, 50))
    for i in range(5):
        image.alpha_composite(letters.crop((32 * i + 1, 1, 32 * i + 31, 47)), (27 * i, 0))
    return trim(image)


def add_logo(canvas, scale, top, tuck=0, glints=True):
    title = grow(logo(tuck), scale)
    left = (canvas.width - title.width) // 2
    canvas.alpha_composite(title, (left, top))
    if glints:  # aux memes endroits des lettres que dans src/home.rs
        sheet = load("ui/glint.png")
        side = sheet.height
        for i, (x, y) in enumerate([(34, 52), (196, 60), (290, 48), (418, 72)]):
            frame = (1, 2, 1, 2)[i] * side
            glint = grow(sheet.crop((frame, 0, frame + side, side)), max(1, scale - 2))
            put(canvas, glint, left + x * scale // 4, top + y * scale // 4)


def stand(canvas, image, scale, middle, floor):
    image = grow(image, scale)
    put(canvas, image, middle - image.width // 2, floor - image.height)


def sunburst(size, middle, step):
    """Des rayons de soleil, en gros pixels, autour de `middle`."""
    width, height = (math.ceil(side / step) for side in size)
    x0, y0 = (side / step for side in middle)
    rays = Image.new("RGBA", (width, height))
    pixels = rays.load()
    for y in range(height):
        for x in range(width):
            far = math.hypot(x - x0, y - y0) / math.hypot(width, height)
            if math.floor(math.atan2(y - y0, x - x0) / math.pi * 12 + 0.5) % 2 == 0:
                # Une trame en damier la ou ils s'effacent, comme dans les decors.
                ring = math.floor((0.75 - far) * 7 + (x + y) % 2 * 0.5)
                if ring > 0:
                    pixels[x, y] = (255, 250, 214, 24 * min(ring, 5))
    return grow(rays, step).crop((0, 0, *size))


def meadow(size, scale, floor, sun, behind=(), shifts=(40, 250, 300, 60)):
    """La prairie en plein jour. `behind` : ceux qui se dressent entre les
    montagnes et les collines (image, echelle, milieu, pieds)."""
    width, height = (math.ceil(side / scale) for side in size)
    low = round(floor / scale)
    top = low - SKYLINE
    sky = load("background/sky.png")
    canvas = sky.resize((width, height), Image.NEAREST)
    canvas.paste(sky.resize((width, max(low, 1)), Image.NEAREST), (0, 0))
    canvas = grow(canvas, scale).crop((0, 0, *size))
    canvas.alpha_composite(sunburst(size, sun, scale * 2))

    def plan(name, shift):
        image = grow(load(f"background/{name}.png"), scale)
        for x in range(-(shift % 512) * scale, size[0], image.width):
            put(canvas, image, x, top * scale)

    for name, shift in zip(("clouds", "mountains"), shifts):
        plan(name, shift)
    for image, times, middle, feet in behind:
        stand(canvas, image, times, middle, feet)
    for name, shift in zip(("hills", "forest"), shifts[2:]):
        plan(name, shift)
    # L'herbe et la terre, comme dans generate_cover.py.
    grounds, tops = load("grounds.png"), load("tops.png")
    line = WORLDS.index(FIELD)
    strip = Image.new("RGBA", (width, height - low + 10))
    for x in range(0, width, 16):
        column = x // 16 % 4
        for row, y in enumerate(range(10, strip.height, 16)):
            left, up = 18 * (4 * (row == 0) + column) + 1, 18 * (4 * line + row % 4) + 1
            put(strip, grounds.crop((left, up, left + 16, up + 16)), x, y)
        left, up = 18 * column + 1, 28 * line + 1
        put(strip, tops.crop((left, up, left + 16, up + 10)), x, 0)
    put(canvas, grow(strip, scale), 0, (low - 10) * scale)
    return canvas


def sprite(name, column, row, width, height=None, flip=False):
    height = height or width
    box = (column * width, row * height, (column + 1) * width, (row + 1) * height)
    image = trim(load(name).crop(box))
    return ImageOps.mirror(image) if flip else image


def halo(image, color):
    """Un contour d'un pixel, pour detacher Kitsu de la foule."""
    out = Image.new("RGBA", (image.width + 2, image.height + 2))
    shape = Image.new("RGBA", image.size, (*color, 255))
    shape.putalpha(image.getchannel("A"))
    for x, y in ((0, 1), (2, 1), (1, 0), (1, 2)):
        out.alpha_composite(shape, (x, y))
    out.alpha_composite(image, (1, 1))
    return out


def haze(image, color, amount):
    """L'air bleuit ce qui est loin."""
    veil = Image.new("RGBA", image.size, (*color, 255))
    mixed = Image.blend(image, veil, amount)
    mixed.putalpha(image.getchannel("A"))
    return mixed


JUMP = halo(sprite("hero.png", 12, 0, 36, 24), (255, 250, 226))
GIANT = haze(sprite("bosses.png", 22, 3, 50), (74, 60, 140), 0.22)
KRAKEN = haze(sprite("kraken.png", 36, 0, 98), (120, 130, 200), 0.18)
BEE = sprite("bosses.png", 24, 1, 50)
JELLY = sprite("bosses.png", 12, 2, 50)
JELLY_LEFT = sprite("bosses.png", 12, 2, 50, flip=True)
BEETLE = sprite("bosses.png", 8, 0, 50, flip=True)
CAPTAIN = sprite("bosses.png", 22, 4, 50)
COIN = sprite("coin.png", 0, 0, 16)
BLUE = sprite("bonus.png", 0, 5, 26)


def foe(column, row, flip=False):
    return sprite("foes.png", column, row, 26, flip=flip)


# Tous regardent vers la gauche : ceux de gauche sont retournes.
SLIME = foe(10, 0, True)
FROG = foe(40, 0, True)
BEETLE_SMALL = foe(70, 0)
PENGUIN = foe(70, 3)
CRAB = foe(10, 9)
BEAR = foe(10, 8, True)
PIRATE = foe(10, 13)
BUNNY = foe(40, 3, True)
BAT = foe(75, 1, True)
UFO = foe(80, 7)
PARROT = foe(75, 12)


def trail(canvas, points, scale):
    """Les pieces et les flammes que Kitsu laisse derriere lui."""
    for image, x, y in points:
        image = grow(image, scale)
        put(canvas, image, x - image.width // 2, y - image.height // 2)


def crowd(canvas, actors):
    for image, scale, middle, feet in actors:
        stand(canvas, image, scale, middle, feet)


def header():
    image = meadow(
        (920, 430), 2, 400, (460, 270),
        behind=[(KRAKEN, 3, 150, 412), (GIANT, 6, 765, 396)],
    )
    crowd(image, [
        (BEETLE, 3, 205, 404), (CAPTAIN, 3, 790, 404), (JELLY, 3, 662, 404),
        (BEAR, 3, 112, 406), (SLIME, 3, 36, 406), (BUNNY, 3, 318, 406),
        (PIRATE, 3, 580, 406), (CRAB, 3, 882, 406),
    ])
    trail(image, [(COIN, 285, 322), (BLUE, 325, 282)], 3)
    stand(image, JUMP, 8, 462, 372)
    add_logo(image, 4, 6)
    return image


def small():
    """Tout petit sur Steam : le nom d'abord."""
    image = meadow((462, 174), 1, 156, (231, 90), shifts=(40, 120, 300, 60))
    add_logo(image, 3, 16, tuck=14, glints=False)
    return image


def main_capsule():
    image = meadow(
        (1232, 706), 3, 654, (616, 420),
        behind=[(KRAKEN, 4, 200, 640), (GIANT, 9, 1030, 640)],
    )
    crowd(image, [
        (BEETLE, 5, 270, 660), (CAPTAIN, 5, 1040, 660), (JELLY, 4, 870, 660),
        (BEAR, 4, 140, 664), (SLIME, 4, 48, 664), (BUNNY, 4, 430, 664),
        (PIRATE, 4, 765, 664), (CRAB, 4, 1180, 664), (FROG, 4, 530, 664),
    ])
    trail(image, [(COIN, 375, 470), (BLUE, 425, 405)], 4)
    stand(image, JUMP, 12, 625, 574)
    add_logo(image, 6, 14)
    return image


def title_card():
    """La fin du trailer (generate_trailer.py) : le logo y tombe ensuite."""
    image = meadow(
        (1920, 1080), 4, 1000, (960, 640),
        behind=[(KRAKEN, 6, 300, 1000), (GIANT, 13, 1600, 980)],
    )
    crowd(image, [
        (BEETLE, 7, 420, 1008), (CAPTAIN, 7, 1630, 1008), (JELLY, 6, 1360, 1008),
        (BEAR, 6, 220, 1014), (SLIME, 6, 76, 1014), (BUNNY, 6, 670, 1014),
        (PIRATE, 6, 1190, 1014), (CRAB, 6, 1840, 1014), (FROG, 6, 830, 1014),
    ])
    trail(image, [(COIN, 600, 740), (BLUE, 680, 640)], 6)
    stand(image, JUMP, 15, 975, 885)
    return image


def tall(size, hero, giant, logo_scale, logo_top):
    """Les deux formats en hauteur : Kuro domine, Kitsu bondit, la bande attend."""
    width, height = size
    floor = height - 54
    peak = logo_top + 46 * logo_scale  # le haut de Kuro, sous le logo
    image = meadow(
        size, 3, floor, (width // 2, height // 2),
        behind=[
            (KRAKEN, 3, 120, floor - 130),
            (GIANT, giant, round(width * 0.62), peak + 20 + GIANT.height * giant),
        ],
        shifts=(40, 250, 200, 60),
    )
    crowd(image, [
        (BEE, 3, 84, peak + 170),
        (BEETLE, 4, 120, floor + 6), (CAPTAIN, 4, width - 110, floor + 6),
        (JELLY, 3, width - 240, floor + 6),
        (SLIME, 3, 42, floor + 10), (BUNNY, 3, 240, floor + 10),
        (PIRATE, 3, width // 2 - 14, floor + 10), (CRAB, 3, width - 40, floor + 10),
    ])
    trail(image, [(COIN, width // 2 - 200, floor - 190)], 4)
    stand(image, JUMP, hero, width // 2, floor - 120)
    add_logo(image, logo_scale, logo_top)
    return image


def vertical():
    return tall((748, 896), 10, 10, 4, 30)


def library_capsule():
    return tall((600, 900), 10, 10, 3, 40)


def page_background():
    """Steam ecrit par-dessus : sombre, et sans rien qui attire l'oeil."""
    image = meadow((1438, 810), 3, 738, (719, 420))
    return Image.blend(image, Image.new("RGBA", image.size, (14, 24, 48, 255)), 0.66)


def library_hero():
    """L'essentiel tient dans les 860x380 du centre : Steam coupe le reste."""
    image = meadow(
        (3840, 1240), 5, 1100, (1920, 640),
        behind=[(KRAKEN, 8, 1080, 1080), (GIANT, 15, 2700, 1060)],
        shifts=(40, 130, 0, 60),
    )
    crowd(image, [
        (BEETLE, 9, 1130, 1110), (JELLY_LEFT, 8, 620, 1110), (CAPTAIN, 9, 2860, 1110),
        (JELLY, 8, 2440, 1110), (BEE, 8, 3330, 620), (BAT, 8, 560, 430),
        (UFO, 8, 3600, 330), (PARROT, 8, 2240, 400),
        (SLIME, 8, 330, 1115), (BEAR, 8, 830, 1115), (FROG, 8, 1430, 1115),
        (BUNNY, 8, 1620, 1115), (PIRATE, 8, 2210, 1115), (PENGUIN, 8, 3140, 1115),
        (CRAB, 8, 3400, 1115), (SLIME, 8, 110, 1115), (BEETLE_SMALL, 8, 3650, 1115),
    ])
    trail(image, [(COIN, 1420, 830), (BLUE, 1540, 720), (COIN, 1330, 700)], 8)
    stand(image, JUMP, 18, 1920, 900)
    return image


def library_logo():
    """Huit fois plus grand, il depasserait : sept, et des marges."""
    title = grow(logo(), 7)
    image = Image.new("RGBA", (1280, title.height + 28))
    image.alpha_composite(title, ((image.width - title.width) // 2, 14))
    return image


def app_icon():
    """L'icone a des coins ronds : chaque ligne y continue jusqu'au bord."""
    icon = trim(Image.open("icon/icon.png").convert("RGBA"))
    solid = icon.getchannel("A").point(lambda alpha: 255 * (alpha == 255))
    icon = icon.crop(solid.getbbox())
    pixels = icon.load()
    edge = 8  # le bord de l'icone est plus clair
    for y in range(icon.height):
        full = [x for x in range(icon.width) if pixels[x, y][3] == 255]
        left, right = full[0] + edge, full[-1] - edge
        for x in range(icon.width):
            if x < left or x > right:
                pixels[x, y] = pixels[min(max(x, left), right), y]
    side = min(icon.size)
    return icon.crop((0, 0, side, side)).convert("RGB").resize((184, 184), Image.LANCZOS)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    top = header()
    for name, image in {
        "header": top,
        "small": small(),
        "main": main_capsule(),
        "vertical": vertical(),
        "page_background": page_background(),
        "library_capsule": library_capsule(),
        "library_header": top,
        "library_hero": library_hero(),
    }.items():
        image.convert("RGB").save(OUT / f"{name}.png", optimize=True)
    library_logo().save(OUT / "library_logo.png", optimize=True)
    app_icon().save(OUT / "app_icon.jpg", quality=95, subsampling=0)
    icon = Image.open("icon/icon.png").convert("RGBA")
    icon.resize((256, 256), Image.LANCZOS).save(OUT / "shortcut_icon.png", optimize=True)
    print(f"Images de la boutique dans {OUT}")


if __name__ == "__main__":
    main()
