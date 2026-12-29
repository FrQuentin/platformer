"""Dessine assets/switches.png : la dalle a rune et les plateformes qu'elle fait
apparaitre (pip install pillow). Une ligne de cases de 16x16 avec un pixel
transparent autour : la dalle levee, puis enfoncee ; la plateforme allumee (bout
gauche, milieu, bout droit, seule), puis eteinte. Voir src/switch.rs."""
from PIL import Image, ImageDraw

N = 16
INK, STONE, LIGHT, DARK = (34, 26, 44, 255), (122, 112, 148, 255), (176, 168, 200, 255), (78, 68, 104, 255)
GOLD, GLOW, EMBER = (255, 208, 80, 255), (255, 246, 190, 255), (214, 130, 40, 255)

def new():
    img = Image.new("RGBA", (N, N))
    return img, ImageDraw.Draw(img)

def plate(down):
    img, d = new()
    top = 12 if down else 8
    d.rectangle([2, top, 13, 15], fill=INK)
    d.rectangle([3, top + 1, 12, 14], fill=GOLD if down else STONE)
    d.line([3, top + 1, 12, top + 1], fill=GLOW if down else LIGHT)
    if not down:
        d.line([3, 14, 12, 14], fill=DARK)
        d.rectangle([6, 10, 9, 12], fill=GOLD)
        d.point([(7, 11), (8, 11)], fill=GLOW)
    d.rectangle([0, 14, 15, 15], fill=INK)
    d.line([1, 14, 14, 14], fill=DARK)
    return img

def slab(left, right, lit):
    img, d = new()
    if not lit:
        # Des points : l'endroit ou elle va venir.
        pale = (255, 216, 110, 120)
        d.point([(x, y) for x in range(1, 16, 4) for y in (1, 7)], fill=pale)
        d.point([(x + 1, y) for x in range(1, 15, 4) for y in (1, 7)], fill=pale)
        for x in ([0] if left else []) + ([15] if right else []):
            d.line([x, 1, x, 7], fill=pale)
        return img
    d.rectangle([0, 0, 15, 8], fill=INK)
    first, last = int(left), 15 - int(right)
    d.rectangle([first, 1, last, 7], fill=EMBER)
    d.rectangle([first, 1, last, 4], fill=GOLD)
    d.line([first, 1, last, 1], fill=GLOW)
    d.point([(4, 5), (5, 4), (6, 5), (10, 5), (11, 4), (12, 5)], fill=GLOW)
    for x in ([0] if left else []) + ([15] if right else []):
        d.point([(x, 0), (x, 8)], fill=(0, 0, 0, 0))
    return img

if __name__ == "__main__":
    ends = [(True, False), (False, False), (False, True), (True, True)]
    images = [plate(False), plate(True)] + [slab(*e, lit) for lit in (True, False) for e in ends]
    out = Image.new("RGBA", (18 * len(images), 18))
    for x, img in enumerate(images):
        out.paste(img, (18 * x + 1, 1))
    out.save("assets/switches.png", optimize=True)
