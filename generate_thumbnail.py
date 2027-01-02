"""Compose les miniatures YouTube du devlog, avec les images du jeu :
devlog/miniature_fr.png et devlog/miniature_en.png.

    python3 generate_thumbnail.py
"""

from PIL import Image, ImageChops, ImageDraw, ImageFont

import generate_cover as cover

SCALE = 4
WIDTH, HEIGHT = 1280 // SCALE, 720 // SCALE
# La scene est celle de la couverture, en plus large ; on garde le bas.
cover.WIDTH, cover.HEIGHT = WIDTH, 230
TOP = cover.HEIGHT - HEIGHT
CREAM, ORANGE, INK = (255, 244, 214), (255, 150, 40), (34, 24, 44)
TEXTS = {"fr": ("MON JEU", "EN RUST !"), "en": ("MY GAME", "IN RUST!")}


def outline(image, color, wide):
    """Un trait autour de l'image, pour la detacher du decor."""
    big = Image.new("RGBA", (image.width + 2 * wide, image.height + 2 * wide))
    shape = Image.new("L", big.size)
    solid = image.getchannel("A").point(lambda alpha: 255 if alpha > 127 else 0)
    for x in range(-wide, wide + 1):
        for y in range(-wide, wide + 1):
            if x * x + y * y <= wide * wide + 1:
                moved = Image.new("L", big.size)
                moved.paste(solid, (wide + x, wide + y))
                shape = ImageChops.lighter(shape, moved)
    big.paste(color, mask=shape)
    big.alpha_composite(image, (wide, wide))
    return big


def hero(image, times):
    return outline(cover.grow(image.crop(image.getbbox()), times), CREAM, 2)


def write(picture, words):
    """Deux lignes, deux couleurs, en haut a gauche : Kuro prend toute la droite."""
    # Un pixel de la police fait 75 unites sur 1400 : ici, 11 pixels.
    size = 11
    font = ImageFont.truetype(cover.ASSETS / "fonts/Jersey10-Regular.ttf", 1400 / 75 * size)
    for row, (word, color) in enumerate(zip(words, (CREAM, ORANGE))):
        layer = Image.new("RGBA", (1280, 300))
        draw = ImageDraw.Draw(layer)
        draw.fontmode = "1"  # sans flou
        draw.text((40, 20), word, color, font)
        shadow = outline(layer.crop(layer.getbbox()), INK, 12)
        for down in (10, 0):
            picture.alpha_composite(shadow, (28, 14 + 130 * row + down))


def main():
    scene = cover.background()
    cover.ground(scene)
    cover.stand(scene, hero(cover.load("hero.png").crop((2 * 36, 0, 3 * 36, 24)), 4), 72)
    cover.stand(scene, hero(cover.cut("bosses.png", 0, 3, 50), 3), 243)
    flame = cover.load("ui/flame_full.png")
    flame = hero(flame, 2)
    scene.alpha_composite(flame, (152 - flame.width // 2, 146))
    scene = cover.grow(scene.crop((0, TOP, WIDTH, cover.HEIGHT)), SCALE)
    for language, words in TEXTS.items():
        picture = scene.copy()
        write(picture, words)
        picture.convert("RGB").save(f"devlog/miniature_{language}.png", optimize=True)


if __name__ == "__main__":
    main()
