"""Dessine assets/omens.png (pip install pillow) : les medaillons qui annoncent
les ruses des boss. Une colonne par ruse, dans l'ordre de `Trick`
(src/boss/tricks.rs), et deux images de 28x28 chacune : le bord s'allume."""
import math
from PIL import Image, ImageDraw

from generate_bosses import INK, WHITE, canvas, mix, outlined, rgb, sheet, shots

N = 28
SHOTS = shots()
# Leur place dans boss_shots.png : voir `Shot::image` dans src/boss.rs.
BEE, DUNG, CANDY, BLOB, HOOK, KEG = 11, 13, 14, 17, 19, 21

def arrow(d, x, y, up, color=WHITE):
    """Une fleche de 7 pixels de large ; (x, y) est sa pointe."""
    way = 1 if up else -1
    d.polygon([(x, y), (x - 3, y + 3 * way), (x + 3, y + 3 * way)], color)
    d.rectangle((x - 1, min(y + 3 * way, y + 6 * way), x + 1, max(y + 3 * way, y + 6 * way)), color)

def layer(draw):
    img, d = canvas(N)
    draw(d)
    return outlined(img)

def burrow(img, beat):
    def ground(d):
        d.pieslice((5, 15, 22, 29), 180, 360, rgb("f6d492"))
        for x, y in ((6, 13), (21, 12), (9, 11), (19, 9)):
            d.rectangle((x, y - beat, x + 1, y + 1 - beat), rgb("dcb06a"))
    img.alpha_composite(layer(ground))
    img.alpha_composite(layer(lambda d: arrow(d, 14, 6 - beat, True)))

def dung(img, beat):
    d = ImageDraw.Draw(img)
    for y in (10, 14, 18):  # elle file vers la gauche
        d.line((20 + beat, y, 23, y), WHITE)
    img.alpha_composite(SHOTS[DUNG], (4 - beat, 6))

def swarm(img, beat):
    img.alpha_composite(SHOTS[BEE + beat], (3, 3))
    img.alpha_composite(SHOTS[BEE + 1 - beat], (9, 10))

def around(d, near, far, count, color, wide):
    for i in range(count):
        way = 2 * math.pi * i / count
        x, y = math.cos(way), math.sin(way)
        d.polygon([(13.5 + far * x, 13.5 + far * y), (13.5 + near * x - wide * y, 13.5 + near * y + wide * x),
                   (13.5 + near * x + wide * y, 13.5 + near * y - wide * x)], color)

def ring(img, beat):
    img.alpha_composite(layer(lambda d: around(d, 4 + beat, 9 + beat, 8, rgb("fff0b4"), 1.6)))
    ImageDraw.Draw(img).ellipse((12, 12, 15, 15), rgb("ffc828"))

def candy(img, beat):
    img.alpha_composite(SHOTS[CANDY], (6, 1 + beat))
    img.alpha_composite(layer(lambda d: [arrow(d, x, 22 + beat, False) for x in (9, 18)]))

def blobs(img, beat):
    img.alpha_composite(SHOTS[BLOB + beat], (6, 7))
    d = ImageDraw.Draw(img)
    d.arc((3, 6, 24, 24), 200, 240, WHITE)
    d.arc((3, 6, 24, 24), 300, 340, WHITE)

def blink(img, beat):
    def head(color, x):
        def draw(d):
            d.polygon([(x, 8), (x + 3, 11), (x + 7, 11), (x + 10, 8), (x + 10, 16), (x + 5, 20), (x, 16)], color)
        return draw
    # Son double, a peine visible, puis lui.
    ghost, body = (4, 13) if beat == 0 else (13, 4)
    img.alpha_composite(layer(head(rgb("8c6ec8"), ghost)))
    img.alpha_composite(layer(head(rgb("d7b4ff"), body)))
    d = ImageDraw.Draw(img)
    d.rectangle((body + 2, 13, body + 3, 14), INK)
    d.rectangle((body + 7, 13, body + 8, 14), INK)

def tails(img, beat):
    def flame(d, x, y, size):
        d.polygon([(x, y - 2 * size - beat), (x + size, y), (x, y + size), (x - size, y)], rgb("b45aff"))
        d.rectangle((x - 1, y - 1, x, y + 1), rgb("f5e1ff"))
    def five(d):
        for i in range(5):
            way = math.radians(180 + 45 * i)
            flame(d, round(13.5 + 8 * math.cos(way)), round(17 + 8 * math.sin(way)), 2)
    img.alpha_composite(layer(five))

def hook(img, beat):
    d = ImageDraw.Draw(img)
    for x in (18, 22):
        d.ellipse((x, 12, x + 4, 16), INK)
        d.ellipse((x + 1, 13, x + 3, 15), rgb("c8d2e6"))
    img.alpha_composite(SHOTS[HOOK], (4 - beat, 6))

def kegs(img, beat):
    img.alpha_composite(SHOTS[KEG + beat], (6, 6))

def wave(img, beat):
    def arms(d):
        for i, top in enumerate((16, 11, 6)):
            x, top = 6 + 6 * i, top - beat
            d.rectangle((x, top + 2, x + 3, 22), rgb("ff7896"))
            d.rectangle((x + 1, top, x + 4, top + 2), rgb("ff7896"))
    img.alpha_composite(layer(arms))
    d = ImageDraw.Draw(img)
    for i, top in enumerate((16, 11, 6)):
        for y in range(top + 4, 22, 3):
            d.point((7 + 6 * i, y), rgb("ffd2dc"))

def spiral(img, beat):
    def whirl(d):  # deux bras d'encre qui s'enroulent
        for arm in range(2):
            for i in range(40):
                way, far = math.pi * arm + 0.13 * i + 0.6 * beat, 1 + 0.2 * i
                x, y = 13.5 + far * math.cos(way), 13.5 + far * math.sin(way)
                d.rectangle((round(x) - 1, round(y) - 1, round(x), round(y)), rgb("b4a0ff" if arm else "7850c8"))
    img.alpha_composite(layer(whirl))

# Leur dessin, et la couleur de leur bord : la meme que `Trick::color`.
OMENS = (
    (burrow, "f0be5a"),
    (dung, "b47846"),
    (swarm, "ffdc32"),
    (ring, "ff8c28"),
    (candy, "5ac8ff"),
    (blobs, "ff78b4"),
    (blink, "aa8cff"),
    (tails, "c83cff"),
    (hook, "b4d2f0"),
    (kegs, "ff5a32"),
    (spiral, "8278e6"),
    (wave, "ff7896"),
)

def badge(draw, color, beat):
    img, d = canvas(N)
    color = rgb(color)
    d.polygon([(9, 23), (18, 23), (13.5, 27)], color)  # la pointe, vers le boss
    d.ellipse((0, 0, 27, 25), INK)
    d.ellipse((1, 1, 26, 24), mix(color, WHITE[:3], 0.65) if beat else color)
    d.ellipse((3, 3, 24, 22), mix(color, (24, 16, 36), 0.78))
    inside = Image.new("RGBA", (N, N))
    draw(inside, beat)
    inside = inside.crop((0, 1, N, N))  # le rond est un peu au-dessus du milieu
    img.alpha_composite(inside)
    return outlined(img)

if __name__ == "__main__":
    sheet("assets/omens.png", [[badge(draw, color, beat) for draw, color in OMENS] for beat in range(2)])
