"""Dessine les fleurs qui poussent la ou Kitsu est mort (pip install pillow) :
flowers.png (voir src/flower.rs). Une ligne par etape, du premier bouton au
bouquet ; en colonnes, leur balancement dans le vent, puis couchees sous les pas :
trois images vers la gauche, trois vers la droite, comme l'herbe."""
import math
from PIL import Image

WIDTH, HEIGHT, FRAMES, BENDS = 48, 24, 6, 3
# Le milieu des dessins de STAGES, ramene au milieu de l'image.
SHIFT = WIDTH // 2 - 14
INK = (92, 46, 44, 255)
STEM, LEAF = (62, 138, 70, 255), (104, 184, 84, 255)
# Le renard : orange, aux bouts blancs. Puis ses compagnes, dans le bouquet.
FOX = ((244, 124, 36, 255), (255, 250, 236, 255), (120, 58, 36, 255))
SNOW = ((250, 246, 255, 255), (214, 206, 238, 255), (255, 206, 72, 255))
SKY = ((104, 160, 244, 255), (196, 224, 255, 255), (255, 226, 120, 255))
# Son echarpe.
RIBBON, FOLD = (44, 176, 168, 255), (24, 122, 124, 255)
# p : petale, t : son bout, h : le coeur.
BLOOM = [".ttt.", "tpppt", "tphpt", "tpppt", ".ttt."]
WIDE = ["..t.t..", ".tpppt.", "tpphppt", ".phhhp.", "tpphppt", ".tpppt.", "..t.t.."]
SMALL = [".p.", "php", ".p."]
# Le pied, la hauteur, le penchant, la fleur, sa couleur : du fond vers l'avant.
STAGES = [
    [(14, 13, 0, WIDE, FOX)],
    [(17, 9, 2, BLOOM, FOX), (12, 14, -1, WIDE, FOX)],
    [(18, 11, 3, BLOOM, FOX), (10, 9, -3, BLOOM, SNOW), (14, 15, 0, WIDE, FOX)],
    [(14, 17, -4, BLOOM, SKY), (14, 18, 4, BLOOM, SNOW), (14, 14, 9, BLOOM, FOX), (14, 14, -9, BLOOM, FOX),
     (14, 19, 0, BLOOM, FOX), (14, 11, 6, SMALL, SKY), (14, 11, -6, SMALL, SNOW), (14, 13, 0, WIDE, FOX)],
]

def put(img, x, y, color):
    if 0 <= x < WIDTH and 0 <= y < HEIGHT:
        img.putpixel((x, y), color)

def outlined(img):
    out = img.copy()
    for x in range(WIDTH):
        for y in range(HEIGHT):
            around = ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1))
            if not img.getpixel((x, y))[3] and any(0 <= a < WIDTH and 0 <= b < HEIGHT and img.getpixel((a, b))[3] for a, b in around):
                out.putpixel((x, y), INK)
    return out

def draw(stage, frame):
    """`frame` : le vent, puis de plus en plus couchee."""
    img = Image.new("RGBA", (WIDTH, HEIGHT))
    bouquet = stage == len(STAGES) - 1
    wind, bent = math.sin(math.tau * frame / FRAMES) * (0.7 if bouquet else 1.2), 0
    if frame >= FRAMES:
        level = (frame - FRAMES) % BENDS + 1
        side = -1 if frame < FRAMES + BENDS else 1
        # Le noeud du bouquet le retient un peu.
        wind, bent = 0, side * level * math.radians(15 if bouquet else 24)
    for number, (foot, tall, lean, bloom, (petal, tip, heart)) in enumerate(STAGES[stage]):
        foot += SHIFT
        layer = Image.new("RGBA", (WIDTH, HEIGHT))
        def reach(up):
            """Ou passe la tige a cette hauteur : elle plie de plus en plus."""
            part = up / tall
            across, turn = (lean + wind) * part ** 1.6, bent * part ** 0.7
            return (foot + round(across * math.cos(turn) + up * math.sin(turn)),
                    HEIGHT - 2 - round(up * math.cos(turn) - across * math.sin(turn)))
        for step in range(2 * tall):
            put(layer, *reach(step / 2), STEM)
        if not bouquet:
            side = 1 if number % 2 else -1
            for right, up in ((1, 3), (2, 4), (3, 4)):
                put(layer, foot + side * right, HEIGHT - 2 - up, LEAF)
        # Sans contour : une tige noire ferait croire a un objet a ramasser.
        img.alpha_composite(layer)
        layer = Image.new("RGBA", (WIDTH, HEIGHT))
        inks = {"p": petal, "t": tip, "h": heart}
        middle = reach(tall)
        left, top = middle[0] - len(bloom[0]) // 2, middle[1] - len(bloom) // 2
        for y, row in enumerate(bloom):
            for x, c in enumerate(row):
                if c != ".":
                    put(layer, left + x, top + y, inks[c])
        img.alpha_composite(outlined(layer))
    if bouquet:
        # Les tiges s'evasent sous le noeud.
        layer = Image.new("RGBA", (WIDTH, HEIGHT))
        for side in (-2, -1, 0, 1, 2):
            put(layer, foot + side, HEIGHT - 2, STEM)
            put(layer, foot + side // 2, HEIGHT - 3, LEAF)
        for x in range(-2, 3):
            put(layer, foot + x, HEIGHT - 5, RIBBON)
            put(layer, foot + x, HEIGHT - 4, FOLD)
        for x, y in ((3, 6), (4, 7), (4, 6), (-3, 6), (-4, 7), (-4, 6), (3, 3), (4, 2), (-3, 3), (-4, 2)):
            put(layer, foot + x, HEIGHT - y, RIBBON)
        img.alpha_composite(outlined(layer))
    return img

if __name__ == "__main__":
    sheet = Image.new("RGBA", ((WIDTH + 2) * (FRAMES + 2 * BENDS), (HEIGHT + 2) * len(STAGES)))
    for row in range(len(STAGES)):
        for frame in range(FRAMES + 2 * BENDS):
            sheet.paste(draw(row, frame), ((WIDTH + 2) * frame + 1, (HEIGHT + 2) * row + 1))
    sheet.save("assets/flowers.png")
