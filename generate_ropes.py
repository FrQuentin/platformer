"""Dessine assets/ropes.png : les mats a corde du bateau (pip install pillow).
Huit cases de 16x16 par ligne, avec un pixel transparent autour :
- le mat, sa pomme, la vergue, son bout avec la poulie, leur croisement, un
  morceau de corde, son noeud, le lien en biais ;
- le fanion, en huit images.
Voir `rigging` dans src/art.rs, et src/rope.rs."""
import math
from PIL import Image, ImageDraw

N = 16

def rgb(text):
    return tuple(int(text[i:i + 2], 16) for i in (0, 2, 4)) + (255,)

INK, PALE, WOOD, DARK = map(rgb, ("231928", "c08850", "8a5a38", "5f3b26"))
LIGHT, HEMP, SHADE = map(rgb, ("f8e4b0", "d8b070", "9c7444"))
IRON, SHINE = map(rgb, ("68748c", "c4ccd8"))

def new():
    img = Image.new("RGBA", (N, N))
    return img, ImageDraw.Draw(img)

def post(d, top=0):
    d.rectangle([4, top, 11, N], fill=INK)
    d.rectangle([5, top, 10, N], fill=WOOD)
    d.line([5, top, 5, N], fill=PALE)
    d.line([9, top, 10, top], fill=DARK)
    d.rectangle([9, top, 10, N], fill=DARK)

def yard(d, end=N):
    d.rectangle([0, 5, end, 10], fill=INK)
    d.rectangle([0, 6, end - 1, 9], fill=WOOD)
    d.line([0, 6, end - 1, 6], fill=PALE)
    d.line([0, 9, end - 1, 9], fill=DARK)

def mast():
    img, d = new()
    post(d)
    d.point([(7, 3), (7, 4), (8, 11), (7, 12)], fill=DARK)
    return img

def top():
    img, d = new()
    post(d, 6)
    d.rectangle([3, 5, 12, 8], fill=INK)
    d.rectangle([4, 6, 11, 7], fill=PALE)
    d.ellipse([5, 0, 10, 5], fill=rgb("f0b838"), outline=INK)
    d.point((7, 2), fill=rgb("fff0a8"))
    return img

def beam():
    img, d = new()
    yard(d)
    d.point([(4, 8), (5, 8), (11, 7), (12, 7)], fill=DARK)
    return img

def tip():
    """Le bout de la vergue : la corde part de sa poulie, au milieu."""
    img, d = new()
    yard(d, 13)
    d.rectangle([12, 4, 14, 11], fill=INK)
    d.line([13, 5, 13, 10], fill=PALE)
    d.rectangle([5, 4, 10, 10], fill=INK)  # la corde fait trois tours
    for x in (6, 8):
        d.line([x, 5, x, 10], fill=LIGHT)
        d.line([x + 1, 5, x + 1, 10], fill=HEMP)
    d.ellipse([5, 9, 10, 14], fill=IRON, outline=INK)
    d.point([(7, 11), (7, 12)], fill=SHINE)
    return img

def cross():
    img, d = new()
    yard(d)
    post(d)
    for x in range(3, 13):  # deux liens croises
        for y in (x, 15 - x):
            d.line([x, y - 1, x, y + 1], fill=INK)
    for x in range(3, 13):
        d.point([(x, x), (x, 15 - x)], fill=LIGHT if x % 3 else HEMP)
    return img

def rope():
    """Huit pixels de corde, plus un a chaque bout pour cacher les plis."""
    img, d = new()
    d.rectangle([5, 3, 10, 12], fill=INK)
    for y in range(3, 13):
        for x in range(6, 10):
            d.point((x, y), fill=(LIGHT, HEMP, HEMP, SHADE)[(x + y) % 4])
    return img

def knot():
    img, d = new()
    d.rectangle([4, 3, 11, 9], fill=INK)
    d.rectangle([5, 4, 10, 8], fill=HEMP)
    d.line([5, 4, 9, 4], fill=LIGHT)
    d.line([6, 7, 10, 6], fill=SHADE)
    for x, y in ((5, 12), (7, 13), (9, 12)):  # les brins
        d.line([x, 9, x, y], fill=HEMP)
        d.line([x + 1, 9, x + 1, y - 1], fill=SHADE)
    return img

def stay():
    """Du mat, en bas a gauche, a la vergue, en haut a droite."""
    img, d = new()
    for x in range(N):
        d.line([x, 13 - x, x, 18 - x], fill=INK)
    for x in range(N):
        d.line([x, 14 - x, x, 17 - x], fill=WOOD)
        d.point((x, 14 - x), fill=PALE)
        d.point((x, 17 - x), fill=DARK)
    return img

def pennant(i):
    img, d = new()
    for x in range(N):
        lift = round(1.6 * min(x / 6, 1) * math.sin(math.tau * i / 8 - x * 0.5))
        half = 5 * (1 - x / N)
        for y in range(N):
            far = abs(y - 7 - lift)
            if far <= half + 0.6:
                d.point((x, y), fill=INK if far > half - 0.6 or x == 0 else
                        rgb("f06058") if y < 7 + lift else rgb("c03048"))
    return img

if __name__ == "__main__":
    rows = [[draw() for draw in (mast, top, beam, tip, cross, rope, knot, stay)], [pennant(i) for i in range(8)]]
    out = Image.new("RGBA", (18 * 8, 18 * len(rows)))
    for y, row in enumerate(rows):
        for x, img in enumerate(row):
            out.paste(img, (18 * x + 1, 18 * y + 1))
    out.save("assets/ropes.png", optimize=True)
    print("Mats et cordes generes dans assets/")
