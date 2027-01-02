"""Dessine les traces noires des explosions et du feu (pip install pillow) :
scorches.png (voir src/scorch.rs). Une ligne par taille ; en colonnes : deux
suies, puis la braise de chacune, qui s'eteint."""
import math
import random
from PIL import Image

WIDTH, HEIGHT = 64, 10
# La largeur et la hauteur de chaque trace, dans l'ordre de Burn : une flamme, une
# bombe, une TNT, un boss.
SIZES = [(18, 7), (36, 9), (54, 10), (64, 10)]
SOOT = (20, 13, 20)
# Des aplats nets, du bord vers le milieu.
SHADES = [115, 180, 230]
HOT = [(214, 60, 24, 150), (255, 132, 36, 210), (255, 222, 120, 240)]

def marks(size, seed):
    """La suie, et sa braise."""
    rng = random.Random(seed)
    wide, high = size
    soot, ember = (Image.new("RGBA", (WIDTH, HEIGHT)) for _ in range(2))
    # Le bord est dechire : chaque direction va plus ou moins loin.
    rays = [rng.uniform(0.6, 1.0) for _ in range(22)]
    middle = (WIDTH - 1) / 2, (HEIGHT - 1) / 2
    for x in range(WIDTH):
        for y in range(HEIGHT):
            across, down = (x - middle[0]) / (wide / 2), (y - middle[1]) / (high / 2)
            turn = math.atan2(down, across) / math.tau * len(rays)
            far = math.hypot(across, down) / rays[int(turn) % len(rays)]
            far += rng.uniform(-0.07, 0.07)
            if far < 1:
                shade = SHADES[0 if far > 0.82 else 1 if far > 0.58 else 2]
                soot.putpixel((x, y), SOOT + (shade,))
            elif math.hypot(across, down) < 1 and rng.random() < 0.3:
                # Des eclaboussures.
                soot.putpixel((x, y), SOOT + (SHADES[1],))
            if far < 0.56:
                ember.putpixel((x, y), HOT[0 if far > 0.4 else 1 if far > 0.2 else 2])
    return soot, ember

if __name__ == "__main__":
    sheet = Image.new("RGBA", (4 * (WIDTH + 2), len(SIZES) * (HEIGHT + 2)))
    for row, size in enumerate(SIZES):
        pairs = [marks(size, 10 * row + k) for k in range(2)]
        images = [pair[layer] for layer in range(2) for pair in pairs]
        for column, image in enumerate(images):
            sheet.paste(image, (column * (WIDTH + 2) + 1, row * (HEIGHT + 2) + 1))
    sheet.save("assets/scorches.png")
