"""Dessine l'arbre geant du bois hante (pip install pillow), tourne vers la
gauche comme tous les ennemis (voir src/treant.rs et src/enemy.rs) :
- assets/treant.png : il ronfle, se reveille, court sur ses racines, puis
  s'essouffle. Dans l'ordre de `image` dans src/treant.rs ;
- assets/root.png : une racine qui jaillit du sol, dans l'ordre de `root`."""
import math
import random

from PIL import Image, ImageDraw

from generate_bosses import INK, outlined
from generate_golem import strip

W, H = 128, 128
FLOOR = 127
# L'ecorce, de l'ombre a la lumiere de la lune.
BARK = [(40, 26, 52, 255), (66, 44, 72, 255), (96, 66, 92, 255), (134, 96, 114, 255), (176, 138, 142, 255)]
LEAVES = [(84, 34, 84, 255), (136, 50, 98, 255), (196, 82, 100, 255)]
GLOW, HOT, EMBER = (255, 158, 52, 255), (255, 232, 130, 255), (198, 78, 40, 255)
MOSS, MOLD = (92, 138, 84, 255), (60, 98, 74, 255)
SOIL, CLOD, CRUMB = (92, 72, 92, 255), (62, 46, 72, 255), (140, 112, 128, 255)


def inked(piece):
    """`outlined`, mais seulement la ou il y a quelque chose : bien plus vite."""
    box = piece.getbbox()
    if box is None:
        return piece
    box = (max(0, box[0] - 2), max(0, box[1] - 2), min(piece.width, box[2] + 2), min(piece.height, box[3] + 2))
    full = Image.new("RGBA", piece.size)
    full.paste(outlined(piece.crop(box)), box[:2])
    return full


def limb(img, points, big, small, back=False):
    """Une branche ou une racine : ronde, de plus en plus fine."""
    path = []
    for (ax, ay), (bx, by) in zip(points, points[1:]):
        steps = max(1, round(math.hypot(bx - ax, by - ay)))
        path += [(ax + (bx - ax) * k / steps, ay + (by - ay) * k / steps) for k in range(steps)]
    path.append(points[-1])
    shift = 1 if back else 0
    piece = Image.new("RGBA", img.size)
    draw = ImageDraw.Draw(piece)
    for part, off, tone in ((1.0, 0.0, 1), (0.72, 0.22, 2), (0.34, 0.45, 3)):
        for k, (x, y) in enumerate(path):
            r = big + (small - big) * k / len(path)
            x, y, r = x - r * off * 0.7, y - r * off, r * part
            if part < 1 and r < 0.6:
                continue
            draw.ellipse((x - r, y - r, x + r, y + r), BARK[tone - shift])
    img.alpha_composite(inked(piece))


def bend(x, y, angle, long, curl, parts=4):
    """Les points d'une branche qui part de la et se courbe."""
    points = [(x, y)]
    for _ in range(parts):
        x, y = x + long / parts * math.cos(angle), y - long / parts * math.sin(angle)
        points.append((x, y))
        angle += curl / parts
    return points, angle


def leaves(img, x, y, seed):
    dice = random.Random(seed)
    piece = Image.new("RGBA", img.size)
    draw = ImageDraw.Draw(piece)
    for _ in range(4):
        lx, ly = round(x + dice.uniform(-4, 4)), round(y + dice.uniform(-3, 3))
        draw.polygon([(lx - 2, ly), (lx, ly - 2), (lx + 2, ly), (lx, ly + 1)], LEAVES[dice.randrange(1, 3)])
        draw.point((lx, ly + 1), LEAVES[0])
    img.alpha_composite(inked(piece))


def crown(img, x, y, sway, lean):
    """Ses branches nues, et ses dernieres feuilles."""
    for k, (off, way, long, curl) in enumerate((
            (9, 0.45, 34, 0.9), (-9, 2.75, 30, -0.9), (7, 0.95, 40, 0.5), (-6, 2.25, 40, -0.6), (0, 1.6, 44, 0.25))):
        wave = sway * (1 if k % 2 else -1) * 0.07
        points, end = bend(x + off, y, way + wave + lean * 0.08, long, curl + wave)
        limb(img, points, 5.5 if k > 1 else 4.5, 1.2, back=k < 2)
        for j, side in ((2, 0.9), (3, -0.8)):
            twig, _ = bend(*points[j], way + side + wave, long * 0.42, -side * 0.5, 3)
            limb(img, twig, 2, 0.6)
            if (j + k) % 2:
                leaves(img, *twig[-1], 10 * k + j)
        leaves(img, *points[-1], k)


def trunk(img, x, top, lean, breath):
    """Le tronc : un fut vrille, eclaire par la gauche."""
    dice = random.Random(3)
    grooves = [(dice.uniform(-0.85, 0.85), dice.uniform(0, 6)) for _ in range(8)]
    low = 107
    piece = Image.new("RGBA", img.size)
    for y in range(top, low):
        part = (y - top) / (low - top)
        half = 17 - 5 * math.sin(math.pi * min(1, part * 1.25)) + 9 * part ** 3 + breath * math.sin(math.pi * part)
        middle = x - lean * 5 * (1 - part)
        for px in range(round(middle - half), round(middle + half) + 1):
            u = (px - middle) / half
            if y < top + 3 + 3 * math.sin(px * 0.9) + 2 * math.sin(px * 2.3):
                continue  # le haut est casse, plein d'echardes
            light = 2.45 - 2.0 * (u + 0.3) ** 2 - 0.9 * max(0, u) + (0.35 if (px + y) % 2 else 0)
            for at, phase in grooves:
                near = abs(u - at - 0.08 * math.sin(y * 0.16 + phase)) * half
                if near < 0.6:
                    light -= 1.3
                elif near < 1.5 and u < at:
                    light += 0.5
            piece.putpixel((px, y), BARK[max(0, min(4, round(light)))])
    img.alpha_composite(inked(piece))
    draw = ImageDraw.Draw(img)
    for k in range(26):  # de la mousse, du cote de l'ombre
        mx, my = x + dice.randrange(5, 15), low - 2 - dice.randrange(0, 20)
        if img.getpixel((mx, my)) in BARK:
            draw.line((mx, my, mx + 1, my), MOSS if k % 3 else MOLD)


def face(img, x, y, eyes, mouth, mad):
    """`eyes` : de 0, ferme, a 1. `mouth` : pareil, en pixels."""
    draw = ImageDraw.Draw(img)
    for side, ex in ((-1, x - 9), (1, x + 5)):
        if eyes == 0:
            draw.arc((ex - 4, y - 5, ex + 4, y + 2), 10, 170, INK, 2)
            continue
        tall = max(1, round(4 * eyes))
        slant = 2 if mad else 0
        hole = [(ex - 5, y - tall + (slant if side > 0 else -slant // 2)), (ex + 4, y - tall + (slant if side < 0 else -slant // 2)), (ex + 3, y + tall - 1), (ex - 3, y + tall - 1)]
        draw.polygon(hole, EMBER, INK)
        draw.ellipse((ex - 3, y - tall + 2, ex + 2, y + tall - 2), GLOW)
        if eyes > 0.6:
            draw.rectangle((ex - 2, y - 1, ex - 1, y + 1), HOT)
        # Une arcade de bois.
        brow = [(ex - 6, y - tall - 3 + (3 if side > 0 and mad else -1)), (ex + 5, y - tall - 3 + (3 if side < 0 and mad else -1))]
        draw.line(brow, INK, 4)
        draw.line(brow, BARK[3], 2)
    # Le nez : une branche cassee.
    limb(img, [(x - 2, y + 4), (x - 9, y + 7)], 2.6, 2)
    draw = ImageDraw.Draw(img)
    draw.ellipse((x - 11, y + 5, x - 8, y + 8), BARK[4], INK)
    my = y + 14
    if mouth == 0:
        draw.line([(x - 10, my + 1), (x - 5, my + 3), (x, my + 2), (x + 6, my + 4)], INK, 2)
        return
    lips = [(x - 12, my), (x - 7, my + 2), (x - 3, my - 1), (x + 2, my + 2), (x + 8, my - 1),
            (x + 6, my + mouth), (x + 2, my + mouth - 3), (x - 2, my + mouth + 2), (x - 6, my + mouth - 2), (x - 9, my + mouth)]
    draw.polygon(lips, EMBER, INK)
    inner = [(px + (1 if px < x - 2 else -1), py + (2 if py < my + 3 else -2)) for px, py in lips]
    if mouth > 6:
        draw.polygon(inner, GLOW)
        draw.line((x - 5, my + mouth // 2 + 1, x + 2, my + mouth // 2 + 1), HOT, 2)


def treant(step=None, eyes=1.0, mouth=8, mad=True, lean=0.0, sway=0.0, reach=0.0, breath=0.0, duck=0, shake=0):
    """`step` : sa course, de 0 a 7. `reach` : ses bras se tendent en avant."""
    img = Image.new("RGBA", (W, H))
    phase = 0 if step is None else step * math.tau / 8
    bob = duck - (0 if step is None else round(3 * abs(math.sin(phase))))
    x, top = 68 + shake, 50 + bob
    # Ses racines : celles du fond, puis devant.
    roots = [(-15, 0.0), (-8, 2.6), (-1, 4.6), (7, 1.2), (14, 3.4), (18, 5.6)]
    for row in (1, 0):
        for k, (off, late) in enumerate(roots):
            if k % 2 != row:
                continue
            spread = off * 2.0
            fx, fy = x + spread, FLOOR - 1
            if step is not None:
                fx += 11 * math.cos(phase + late)
                fy -= max(0, 10 * math.sin(phase + late))
            side = 1 if off > 0 else -1
            knee = (x + off * 1.5 + side * 4, 105 + bob / 2 - (4 if step is not None else 0))
            limb(img, [(x + off * 0.8, 100 + bob), knee, (fx, fy - 2), (fx + side * 6, fy)], 6.5, 1.4, back=row == 1)
    # Le bras du fond, ses branches, le tronc.
    hang = 1 - reach
    def arm(ax, ay, back):
        if back:  # il se tend vers Kitsu
            way, curl = math.pi + 0.9 * hang - 0.35 * reach, 0.5 * hang - 0.5 * reach
        else:  # il se leve, pret a frapper, sans cacher son visage
            way, curl = -2.24 * hang + 0.75 * reach, 0.5 * hang + 1.3 * reach
        points, end = bend(ax, ay, way + 0.12 * sway, 30, curl)
        limb(img, points, 5, 2.4, back)
        for turn in (-0.6, 0.0, 0.55):  # ses griffes
            claw, _ = bend(*points[-1], end + turn, 11, 0.5 * turn, 3)
            limb(img, claw, 1.8, 0.6, back)
    arm(x - 2 - lean * 5, top + 16, True)
    crown(img, x - lean * 5, top + 3, sway, lean)
    trunk(img, x, top, lean, breath)
    face(img, round(x - 3 - lean * 3.5), top + 19, eyes, mouth, mad)
    arm(x + 12 - lean * 4, top + 26, False)
    return img


def root(high, shake=0, sway=0.0):
    """`high` : de combien elle sort, de 0 a 1. A zero, la terre tremble."""
    img = Image.new("RGBA", (28, 44))
    x, floor = 14, 41
    if high:
        points, _ = bend(x + 3, floor + 4, 1.75, 29 * high, 0.9 * sway + 0.35)
        limb(img, points, 5, 0.8)
        for j, side in ((1, 1.0), (2, -0.9)):
            if high > 0.6:
                thorn, _ = bend(*points[j], 1.7 - side, 8, side * 0.6, 3)
                limb(img, thorn, 2, 0.5)
    piece = Image.new("RGBA", img.size)
    draw = ImageDraw.Draw(piece)
    swell = 3 + (shake != 0) * 2 if not high else 4
    draw.pieslice((x - 9 + shake, floor - swell, x + 9 + shake, floor + swell), 180, 360, SOIL)
    draw.rectangle((0, floor + 1, 28, 44), (0, 0, 0, 0))
    img.alpha_composite(inked(piece))
    draw = ImageDraw.Draw(img)
    for k, (cx, cy) in enumerate(((5, 4), (22, 6), (9, 9), (19, 2))):
        if shake or 0 < high < 1:
            draw.rectangle((cx + shake, floor - cy - 4, cx + 1 + shake, floor - cy - 3), CRUMB if k % 2 else CLOD)
    draw.rectangle((0, floor + 1, 28, 44), (0, 0, 0, 0))
    return img


if __name__ == "__main__":
    asleep = {"eyes": 0, "mouth": 0, "mad": False}
    strip([treant(breath=b, sway=s, duck=d, **asleep) for b, s, d in ((0, 0, 0), (1, 0.4, 0), (2, 0.8, -1), (1, 0.4, 0))]
          + [treant(eyes=0.5, mouth=0, mad=False, shake=1), treant(eyes=1, mouth=6, shake=-1, sway=1), treant(eyes=1, mouth=14, lean=-0.5, sway=-1, reach=0.5), treant(eyes=1, mouth=15, lean=-0.5, sway=1, reach=0.6, shake=1)]
          + [treant(step, mouth=10 + 3 * (step % 4 > 1), lean=1, reach=0.9 + 0.1 * math.sin(step * math.tau / 8), sway=math.sin(step * math.tau / 8)) for step in range(8)]
          + [treant(eyes=0.5, mouth=m, mad=False, lean=0.6, duck=d, breath=b) for m, d, b in ((6, 3, 0), (9, 4, 2))]
          ).save("assets/treant.png")
    strip([root(0, -1), root(0, 1), root(0.45), root(0.85), root(1), root(1, sway=0.25), root(0.5)]).save("assets/root.png")
