"""Compose docs/itch/cover.png, l'image de couverture de la page itch.io, et
docs/cover.png, la meme en francais pour le README, avec les images du
jeu. itch.io demande 630 x 500 : elles sont deux fois plus grandes, pour rester
nettes.

    python3 generate_cover.py
"""

from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ASSETS = Path("assets")
WORLD = "castle"
WIDTH, HEIGHT = 315, 250
SCALE = 4
LOGO = 7
# Une couverture par langue : la page itch.io, et le README.
COVERS = {
    "docs/itch/cover.png": "and the {} Worlds",
    "docs/cover.png": "et les {} mondes",
}
GROUND = 218


def load(name):
    return Image.open(ASSETS / name).convert("RGBA")


def grow(image, times):
    return image.resize((image.width * times, image.height * times), Image.NEAREST)


def cut(name, column, row, side):
    left, top = column * side, row * side
    return load(name).crop((left, top, left + side, top + side))


def stand(cover, image, middle):
    """Pose l'image sur le sol, sans tenir compte du vide autour d'elle."""
    image = image.crop(image.getbbox())
    cover.alpha_composite(image, (middle - image.width // 2, GROUND - image.height))


def background():
    cover = load(f"background/{WORLD}_sky.png").resize((WIDTH, HEIGHT), Image.NEAREST)
    # Le lointain est decale : son volcan se dresse a droite, pas sur Kitsu.
    for layer, left in (("drift", 60), ("far", 130), ("mid", 60), ("glow", 60), ("near", 60)):
        if layer == "far":  # l'astre passe devant les etoiles
            cover.alpha_composite(load(f"background/{WORLD}_orb.png"), (WIDTH // 2 - 48, 76))
        image = load(f"background/{WORLD}_{layer}.png")
        cover.alpha_composite(image.crop((left, 0, left + WIDTH, image.height)), (0, GROUND - 212))
    return cover


def ground(cover):
    dark, light, edge = (58, 36, 52, 255), (92, 58, 74, 255), (168, 104, 122, 255)
    cover.paste(light, (0, GROUND, WIDTH, HEIGHT))
    for row, y in enumerate(range(GROUND + 3, HEIGHT, 8)):
        cover.paste(dark, (0, y, WIDTH, y + 1))
        for x in range(row % 2 * 8, WIDTH, 16):
            cover.paste(dark, (x, y, x + 1, y + 8))
    cover.paste(edge, (0, GROUND, WIDTH, GROUND + 3))


def logo():
    """Les lettres et la queue de l'accueil, placees comme dans src/home.rs."""
    letters, tail = load("ui/logo.png"), load("ui/logo_tail.png")
    image = Image.new("RGBA", (190, 50))
    # Un pixel transparent entoure chaque image de ces planches.
    image.alpha_composite(tail.crop((1, 1, 37, 41)), (130, 5))
    for i in range(5):
        image.alpha_composite(letters.crop((32 * i + 1, 1, 32 * i + 31, 47)), (27 * i, 0))
    return image.crop(image.getbbox())


def add_ribbon(cover, top, text):
    """Le ruban de l'accueil."""
    worlds = sum(1 for file in (ASSETS / "levels").glob("*.json") if int(file.stem) < 100)
    ribbon = grow(load("ui/ribbon.png"), 4)
    # Un pixel de la police fait 75 unites sur 1400 : ici, 4 pixels.
    font = ImageFont.truetype(ASSETS / "fonts/Jersey10-Regular.ttf", 1400 / 75 * 4)
    draw = ImageDraw.Draw(ribbon)
    draw.fontmode = "1"  # sans flou
    # Le milieu du bandeau, entre ses deux traits dores.
    middle = (ribbon.width // 2, 54)
    text = text.format(worlds)
    draw.text((middle[0], middle[1] + 4), text, (110, 20, 44), font, "mm")
    draw.text(middle, text, (255, 244, 214), font, "mm")
    cover.alpha_composite(ribbon, ((cover.width - ribbon.width) // 2, top))


def add_glints(cover, left, top):
    """Les etincelles, aux memes endroits des lettres que dans src/home.rs."""
    glints = load("ui/glint.png")
    side = glints.height
    for i, (x, y) in enumerate([(34, 52), (196, 60), (290, 48), (418, 72)]):
        frame = (1, 2, 1, 2)[i] * side
        glint = grow(glints.crop((frame, 0, frame + side, side)), 5)
        cover.alpha_composite(glint, (left + x * LOGO // 4, top + y * LOGO // 4))


def main():
    cover = background()
    ground(cover)
    stand(cover, grow(load("hero.png").crop((2 * 24, 0, 3 * 24, 16)), 5), 74)
    stand(cover, grow(cut("bosses.png", 0, 3, 50), 2), 238)
    flame = load("ui/flame_full.png")
    flame = grow(flame.crop(flame.getbbox()), 2)
    cover.alpha_composite(flame, (150 - flame.width // 2, 150))
    cover = grow(cover, SCALE)
    title = grow(logo(), LOGO)
    left, top = (cover.width - title.width) // 2, 12
    cover.alpha_composite(title, (left, top))
    add_glints(cover, left, top)
    for name, text in COVERS.items():
        image = cover.copy()
        add_ribbon(image, top + 40 * LOGO, text)
        path = Path(name)
        path.parent.mkdir(parents=True, exist_ok=True)
        image.convert("RGB").save(path, optimize=True)


main()
