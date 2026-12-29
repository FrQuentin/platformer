"""Dessine assets/pulleys.png : les plateformes a poulie de chaque monde (pip
install pillow). Une ligne par monde, dans l'ordre de grounds.png, en cases de
16x16 avec un pixel transparent autour : la planche (son bout gauche, son milieu,
son bout droit, et seule), la roue, et l'anneau ou la corde s'attache.
Les couleurs sont celles des mats : voir generate_ropes.py.
Voir `pulley` dans src/art.rs, et src/pulley.rs."""
import math
from PIL import Image

from generate_ropes import LOOKS, N, new

TALL = 9

def board(look, left, right):
    """Le dessus est clair, et des bouts en metal tiennent la planche."""
    img, d = new()
    d.rectangle([0, 0, N - 1, TALL - 1], fill=look.ink)
    first, last = (1 if left else 0), (N - 2 if right else N - 1)
    for x in range(first, last + 1):
        for y in range(1, TALL - 1):
            color = look.wood[0] if y < 3 else look.grain(x, y - 2, TALL - 3)
            d.point((x, y), fill=color)
        # Une rainure separe le dessus du bord.
        d.point((x, 3), fill=look.wood[2])
    light, main, dark = look.metal[:3]
    for x in ([first] if left else []) + ([last - 2] if right else []):
        d.rectangle([x, 1, x + 2, TALL - 2], fill=main)
        d.line([x, 1, x + 2, 1], fill=light)
        d.line([x, TALL - 2, x + 2, TALL - 2], fill=dark)
        d.point((x + 1, 5), fill=look.ink)
    for x in ([0] if left else []) + ([N - 1] if right else []):
        for y in (0, TALL - 1):
            d.point((x, y), fill=(0, 0, 0, 0))
    return img

def wheel(look):
    """Quatre rayons : on la voit tourner."""
    img, d = new()
    light, main, dark = look.metal[:3]
    for y in range(N):
        for x in range(N):
            dx, dy = x - 7.5, y - 7.5
            far = math.hypot(dx, dy)
            if far > 7.8:
                continue
            spoke = min(abs(dx), abs(dy)) < 1
            if far > 6.7 or 4.2 < far <= 4.9:
                color = look.ink
            elif far > 4.9:
                color = light if dx + dy < -3 else dark if dx + dy > 4 else main
            elif far < 2.2:
                color = look.wood[0] if far < 1.2 else look.ink
            else:
                color = main if spoke else look.ink
            d.point((x, y), fill=color)
    return img

def ring(look):
    """Il touche la planche, en bas de sa case."""
    img, d = new()
    light, main, dark = look.metal[:3]
    d.ellipse([4, 8, 11, 15], outline=look.ink, fill=look.ink)
    d.ellipse([5, 9, 10, 14], outline=main)
    d.point([(6, 9), (7, 9), (5, 10), (5, 11)], fill=light)
    d.point([(8, 14), (9, 14), (10, 13)], fill=dark)
    d.rectangle([3, 14, 12, 15], fill=look.ink)
    d.line([4, 14, 11, 14], fill=main)
    return img

if __name__ == "__main__":
    out = Image.new("RGBA", (18 * 6, 18 * len(LOOKS)))
    for line, look in enumerate(LOOKS.values()):
        images = [board(look, True, False), board(look, False, False), board(look, False, True),
                  board(look, True, True), wheel(look), ring(look)]
        for column, img in enumerate(images):
            out.paste(img, (18 * column + 1, 18 * line + 1))
    out.save("assets/pulleys.png", optimize=True)
    print("Poulies generees dans assets/")
