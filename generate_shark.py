"""Genere assets/shark.png, le requin (pip install pillow) : dix-neuf images de
44x26, dans l'ordre de `night` (src/art.rs). Il regarde a gauche."""
import math
from PIL import Image, ImageDraw
from generate_night import ATTACK, INK, MOVES, READY, REST, WHITE, dots, mix, outline, rgb, volume

W, H = 44, 26
BACK, SIDE, BELLY, FIN = rgb("5f7da5"), rgb("7d9bc3"), rgb("ebf0f5"), rgb("55709a")
STRIPE, MOUTH, GUM, RED = rgb("50698f"), rgb("5a1e3c"), rgb("d25a78"), rgb("ff3c32")

def new():
    return Image.new("RGBA", (W, H))

def half(x):
    """L'epaisseur de son corps, du museau (4) a la queue (36)."""
    t = (x - 3) / 33
    return 6.4 * math.sin(math.pi * min(1, t) ** 0.62) ** 0.8 + 1.0 * t

def shark(turn, jaw=0, eye="open", bend=1.0):
    """`turn` : ou en est le battement de queue ; `jaw` : la gueule, de 0 a 5."""
    sway = lambda x: bend * 1.5 * (max(0, x - 14) / 22) ** 1.4 * math.sin(turn - x * 0.12)
    mid = lambda x: 14 + sway(x)
    back, body, front = new(), new(), new()

    # La queue : deux lobes, plus courts quand elle vient vers nous.
    d = ImageDraw.Draw(back)
    y, reach = mid(36), 3.0 + 2.6 * abs(math.cos(turn - 4.3))
    d.polygon([(33, y - 1), (36 + reach, y - 9), (38 + reach * 0.5, y - 1), (36 + reach * 0.8, y + 6), (33, y + 2)], fill=FIN)
    # L'aileron, et la petite nageoire de derriere.
    d.polygon([(15, mid(15) - 5), (22, mid(20) - 12), (25, mid(24) - 11), (24, mid(24) - 4)], fill=FIN)
    d.polygon([(29, mid(29) - 2), (32, mid(32) - 6), (33, mid(33) - 2)], fill=FIN)
    d.polygon([(28, mid(28) + 2), (32, mid(32) + 6), (32, mid(32) + 1)], fill=FIN)

    for x in range(3, 37):
        thick, center = half(x), mid(x)
        for y in range(H):
            dy = (y - center) / max(thick, 0.6)
            if abs(dy) > 1:
                continue
            belly = 0.25 + 0.25 * max(0, (x - 24) / 12)
            color = BACK if dy < -0.35 else SIDE if dy < belly else BELLY
            # Un tramage entre le dos et le flanc.
            if -0.35 <= dy < -0.1 and (x + y) % 2:
                color = BACK
            body.putpixel((x, y), color)

    # La nageoire de devant, qui rame un peu.
    d = ImageDraw.Draw(front)
    flap = round(1.2 * math.sin(turn + 1))
    d.polygon([(17, 17), (22, 17), (27, 23 + flap), (23, 23 + flap)], fill=FIN)

    img = new()
    img.alpha_composite(outline(volume(back)))
    body = volume(body)
    d = ImageDraw.Draw(body)
    if jaw:
        # La gueule s'ouvre vers l'avant ; la machoire descend.
        d.polygon([(2, 15), (12, 16), (4, 16 + jaw)], fill=MOUTH)
        d.polygon([(4, 17 + jaw), (12, 17), (13, 19), (6, 18 + jaw)], fill=BELLY)
        if jaw > 2:
            d.line([(7, 17), (11, 17)], fill=GUM)
    img.alpha_composite(outline(body))
    d = ImageDraw.Draw(img)
    if jaw:
        dots(img, [(4, 15), (6, 15), (8, 15), (10, 16)] + ([(4, 16), (6, 16), (8, 16)] if jaw > 2 else []), WHITE)
        dots(img, [(x, 16 + jaw - round((x - 5) * (jaw - 1) / 7)) for x in (5, 7, 9)], WHITE)
    else:
        # Un sourire en coin, avec deux dents.
        d.line([(5, 17), (9, 18), (12, 16)], fill=INK)
        dots(img, [(7, 18), (10, 18)], WHITE)
    for x in (14, 16):  # les branchies
        d.line([(x, 12), (x, 15)], fill=STRIPE)
    dots(img, [(x, round(mid(x)) - 3) for x in (27, 30)] + [(26, round(mid(26)) - 2)], STRIPE)
    img.alpha_composite(outline(volume(front)))

    if eye == "open":
        d.rectangle((9, 11, 10, 12), fill=INK)
        dots(img, [(9, 11)], WHITE)
        dots(img, [(8, 9), (9, 10), (10, 10)], INK)
    elif eye == "angry":
        d.rectangle((8, 11, 10, 12), fill=RED)
        dots(img, [(8, 11)], WHITE)
        dots(img, [(7, 9), (8, 9), (9, 10), (10, 10), (11, 11)], INK)
    else:  # fatigue
        d.line([(8, 12), (10, 12)], fill=INK)
        dots(img, [(8, 11), (9, 11), (10, 11)], mix(SIDE, INK[:3], 0.25))
    return img

def moved(img, dx, dy=0):
    out = new()
    out.paste(img, (dx, dy))
    return out

def flat(img):
    """Ecrase, les yeux fermes."""
    out = new()
    out.paste(img.resize((W, 12), Image.NEAREST), (0, 9))
    return out

TURN = 2 * math.pi
IMAGES = [shark(TURN * i / MOVES) for i in range(MOVES)]
# Il recule et tremble, la gueule entrouverte.
IMAGES += [moved(shark(TURN * i / 2, 3, "angry", 0.4), 1 + i) for i in range(READY)]
IMAGES += [shark(TURN * i / ATTACK, (5, 4, 2, 4)[i], "angry", 1.4) for i in range(ATTACK)]
# Essouffle : il flotte a peine.
IMAGES += [moved(shark(TURN * i / REST, (1, 2, 1, 0)[i], "tired", 0.5), 0, (0, 1, 1, 0)[i]) for i in range(REST)]
IMAGES.append(flat(shark(0, 0, "tired")))

if __name__ == "__main__":
    # Un pixel transparent autour de chaque image.
    sheet = Image.new("RGBA", ((W + 2) * len(IMAGES), H + 2))
    for i, img in enumerate(IMAGES):
        sheet.paste(img, ((W + 2) * i + 1, 1))
    sheet.save("assets/shark.png")
    print(f"{len(IMAGES)} images dans assets/shark.png")
