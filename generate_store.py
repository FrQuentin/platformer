"""Compose les images de la page Steam (pip install pillow), dans
target/steam/store, avec les images du jeu. Voir docs/steam.md.

    python3 generate_store.py && python3 check_store.py

Chaque format a sa propre scene. Le decor est dessine en petit, puis agrandi
d'un nombre entier ; les personnages et le logo ont le leur, comme sur
docs/cover.png. Rien n'est jamais etire."""
import math
from pathlib import Path

from PIL import Image

from generate_cover import WORLD, cut, grow, load
from generate_grounds import WORLDS

OUT = Path("target/steam/store")
NIGHT = (24, 8, 20)
# Le dessin du decor : ses 212 premieres lignes sont au-dessus du sol.
SKYLINE = 212


def trim(image):
    return image.crop(image.getbbox())


def put(canvas, image, x, y):
    """Comme alpha_composite, mais l'image peut depasser de partout."""
    left, top = max(0, -x), max(0, -y)
    right, low = min(image.width, canvas.width - x), min(image.height, canvas.height - y)
    if right > left and low > top:
        canvas.alpha_composite(image.crop((left, top, right, low)), (x + left, y + top))


def scenery(size, scale, floor, shifts=(60, 130, 60, 60, 131), orb=0.5):
    """Le chateau de Kuro. `floor` : la hauteur du sol, dans l'image finale.
    `shifts` : ou commence chaque plan, du plus loin au plus pres."""
    width, height = (math.ceil(side / scale) for side in size)
    floor = round(floor / scale)
    canvas = load(f"background/{WORLD}_sky.png").resize((width, height), Image.NEAREST)
    top = floor - SKYLINE
    for layer, shift in zip(("drift", "far", "mid", "glow", "near"), shifts):
        if layer == "far" and orb is not None:
            put(canvas, load(f"background/{WORLD}_orb.png"), round(width * orb) - 48, top + 70)
        image = load(f"background/{WORLD}_{layer}.png")
        # Les etoiles montent jusqu'en haut des grandes images.
        rows = range(top, -image.height, -image.height) if layer == "drift" else [top]
        for y in rows:
            for x in range(-(shift % image.width), width, image.width):
                put(canvas, image, x, y)
    # Le sol et son dessus, comme dans generate_cover.py.
    grounds, tops, line = load("grounds.png"), load("tops.png"), WORLDS.index(WORLD)
    for x in range(0, width, 16):
        column = x // 16 % 4
        for row, y in enumerate(range(floor, height, 16)):
            left, up = 18 * (4 * (row == 0) + column) + 1, 18 * (4 * line + row % 4) + 1
            put(canvas, grounds.crop((left, up, left + 16, up + 16)), x, y)
        left, up = 18 * column + 1, 28 * line + 1
        put(canvas, tops.crop((left, up, left + 16, up + 10)), x, floor - 10)
    # Le mur s'assombrit vers le bas, une rangee de briques apres l'autre.
    for row, y in enumerate(range(floor + 16, height, 16)):
        shade = Image.new("RGBA", (width, 16), (*NIGHT, min(40 * (row + 1), 215)))
        put(canvas, shade, 0, y)
    return grow(canvas, scale).crop((0, 0, *size))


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


HERO = trim(load("hero.png").crop((2 * 36, 0, 3 * 36, 24)))
KURO = trim(cut("bosses.png", 0, 3, 50))
FLAME = trim(load("ui/flame_full.png"))


def stand(canvas, image, scale, middle, floor):
    image = grow(image, scale)
    put(canvas, image, middle - image.width // 2, floor - image.height)


def shine(canvas, middle, height, reach, step):
    """La lueur bleue de la flamme, en anneaux de gros pixels."""
    glow = Image.new("RGBA", (2 * reach // step,) * 2)
    half = glow.width / 2
    for y in range(glow.height):
        for x in range(glow.width):
            far = math.hypot(x + 0.5 - half, y + 0.5 - half) / half
            # Une trame en damier entre deux anneaux, comme dans les decors.
            ring = math.floor((1 - far) * 5 + (x + y) % 2 * 0.5)
            if ring > 0:
                glow.putpixel((x, y), (60, 140, 255, 17 * min(ring, 5)))
    put(canvas, grow(glow, step), middle - reach, height - reach)


def header():
    image = scenery((920, 430), 2, 394, orb=0.5)
    stand(image, HERO, 8, 150, 398)
    stand(image, KURO, 4, 770, 398)
    shine(image, 460, 318, 120, 4)
    stand(image, FLAME, 4, 460, 386)
    add_logo(image, 4, 8)
    return image


def small():
    image = scenery((462, 174), 1, 166, orb=None)
    image = Image.blend(image, Image.new("RGBA", image.size, (*NIGHT, 255)), 0.45)
    add_logo(image, 3, 16, tuck=14, glints=False)
    return image


def main_capsule():
    image = scenery((1232, 706), 3, 612, orb=0.5)
    stand(image, HERO, 12, 250, 618)
    stand(image, KURO, 6, 985, 618)
    shine(image, 616, 500, 190, 6)
    stand(image, FLAME, 6, 616, 600)
    add_logo(image, 6, 20)
    return image


def vertical():
    image = scenery((748, 896), 3, 786, orb=0.5)
    stand(image, HERO, 12, 180, 792)
    stand(image, KURO, 6, 575, 792)
    shine(image, 374, 400, 210, 6)
    stand(image, FLAME, 7, 374, 510)
    add_logo(image, 4, 48)
    return image


def library_capsule():
    image = scenery((600, 900), 3, 780, shifts=(60, 250, 190, 190, 30), orb=0.5)
    stand(image, HERO, 11, 158, 786)
    stand(image, KURO, 6, 444, 786)
    shine(image, 300, 360, 210, 6)
    stand(image, FLAME, 7, 300, 470)
    add_logo(image, 3, 70)
    return image


def page_background():
    """Steam ecrit par-dessus : sombre, et sans rien qui attire l'oeil."""
    image = scenery((1438, 810), 3, 738, orb=None)
    return Image.blend(image, Image.new("RGBA", image.size, (*NIGHT, 255)), 0.62)


def library_hero():
    """L'essentiel tient dans les 860x380 du centre : Steam coupe le reste."""
    image = scenery((3840, 1240), 4, 802, orb=0.5)
    shine(image, 1935, 680, 180, 8)
    stand(image, HERO, 13, 1668, 810)
    stand(image, FLAME, 6, 1935, 790)
    stand(image, KURO, 7, 2180, 810)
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
