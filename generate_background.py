"""Genere les calques du decor dans assets/background/ (pip install pillow)."""
import math
import os
import random
from PIL import Image, ImageDraw

os.makedirs("assets/background", exist_ok=True)
random.seed(7)  # toujours le meme decor

# Les calques se repetent : tout ce qui sort a droite doit revenir a gauche.
W, H = 512, 240

def save(img, name):
    img.save(f"assets/background/{name}.png")

def layer():
    img = Image.new("RGBA", (W, H))
    return img, ImageDraw.Draw(img)

def wave(x, *terms):
    """Somme de sinus (amplitude, periodes entieres, phase) : raccord parfait."""
    return sum(a * math.sin(2 * math.pi * n * x / W + p) for a, n, p in terms)

def mix(a, b, t):
    return tuple(round(p + (q - p) * t) for p, q in zip(a[:3], b)) + (255,)

# --- Ciel : une colonne de bandes, etiree sur toute la largeur ---
sky = Image.new("RGBA", (1, H))
TOP, MIDDLE, BOTTOM = (88, 164, 236), (158, 212, 246), (255, 236, 200)
for y in range(H):
    t = (y // 8 * 8) / (H - 40)
    color = mix(TOP, MIDDLE, t * 2) if t < 0.5 else mix(MIDDLE, BOTTOM, min(t * 2 - 1, 1))
    sky.putpixel((0, y), color)
save(sky, "sky")

# --- Soleil : halos transparents, rayons et disque ---
sun = Image.new("RGBA", (96, 96))
for y in range(96):
    for x in range(96):
        dx, dy = x - 47.5, y - 47.5
        r = math.hypot(dx, dy)
        ray = math.cos(math.atan2(dy, dx) * 12) > 0.55
        if r < 17:
            color = (255, 250, 205, 255) if math.hypot(dx + 4, dy + 4) < 10 else (255, 232, 120, 255)
        elif r < 19:
            color = (255, 205, 80, 255)
        elif 22 < r < 30 and ray:
            color = (255, 226, 120, 230)
        elif r < 34:
            color = (255, 244, 190, 90)
        elif r < 46:
            color = (255, 244, 200, 45)
        else:
            continue
        sun.putpixel((x, y), color)
save(sun, "sun")

# --- Nuages ---
img, d = layer()
for cx, cy, size in [(40, 62, 1.0), (150, 28, 0.7), (235, 84, 0.8), (330, 45, 1.2), (455, 74, 0.7)]:
    puffs = [(-22, 2, 9), (-10, -4, 12), (6, -8, 14), (20, 0, 10)]
    for color, lift in [((205, 226, 244, 255), 0), ((255, 255, 255, 255), 3)]:
        for wrap in (-W, 0, W):
            for px, py, r in puffs:
                x, y, r = cx + wrap + px * size, cy + py * size - lift, r * size
                d.ellipse([x - r, y - r, x + r, y + r], fill=color)
    # Le dessous du nuage est plat.
    for wrap in (-W, 0, W):
        x, half = cx + wrap, 34 * size
        d.rectangle([x - half, cy + 6 * size, x + half, cy + 20 * size], fill=(0, 0, 0, 0))
save(img, "clouds")

# --- Montagnes enneigees : le soleil est a droite ---
img, d = layer()
PEAKS = [(30, 92, 1.0), (105, 118, 0.8), (180, 78, 1.1), (262, 108, 0.9), (345, 84, 1.0), (430, 112, 0.8)]
for x in range(W):
    top, peak, side = H, 0, 0
    for cx, summit, slope in PEAKS:
        dx = (x - cx + W / 2) % W - W / 2
        y = summit + abs(dx) * slope + wave(x, (1.5, 37, 0), (1.5, 61, 1))
        if y < top:
            top, peak, side = y, summit, dx
    lit = side + wave(x, (3, 23, 0)) > 0
    d.line([x, top, x, H], fill=(158, 178, 218, 255) if lit else (134, 154, 202, 255))
    snow = peak + 20 + (x * 5 % 7)
    if top < snow:
        d.line([x, top, x, snow], fill=(250, 250, 255, 255) if lit else (214, 224, 244, 255))
save(img, "mountains")

# --- Collines arrondies ---
img, d = layer()
for base, color, edge, terms in [
    (160, (140, 196, 184, 255), (164, 214, 196, 255), [(12, 3, 0), (6, 5, 2)]),
    (182, (118, 184, 154, 255), (148, 206, 168, 255), [(10, 2, 1), (7, 5, 0)]),
]:
    for x in range(W):
        top = round(base + wave(x, *terms))
        d.line([x, top, x, H], fill=color)
        d.line([x, top, x, top + 2], fill=edge)
save(img, "hills")

# --- Foret : sapins et arbres ronds ---
img, d = layer()
DARK, MID, LIGHT, TRUNK = (70, 140, 112, 255), (84, 158, 120, 255), (112, 182, 132, 255), (104, 98, 92, 255)
def ground(x):
    return round(208 + wave(x, (4, 2, 0), (2, 7, 1)))

x = 0
while x < W - 8:
    size, pine = random.randint(16, 28), random.random() < 0.6
    for cx in (x - W, x, x + W):
        y = ground(x) + 2
        d.rectangle([cx - 1, y - 8, cx + 1, y], fill=TRUNK)
        if pine:
            for i in range(3):
                half, base = size // 3 - i * 2, y - 5 - i * size // 3
                tip = base - size // 2
                d.polygon([(cx - half, base), (cx + half, base), (cx, tip)], fill=DARK)
                d.polygon([(cx + 1, base), (cx + half, base), (cx, tip)], fill=MID)
        else:
            r, cy = size // 2 - 1, y - 6 - size // 2
            d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=DARK)
            d.ellipse([cx - r + 3, cy - r, cx + r, cy + r - 4], fill=MID)
            d.ellipse([cx + 1, cy - r + 2, cx + r - 3, cy - 1], fill=LIGHT)
    x += random.randint(12, 30)
for x in range(W):
    d.line([x, ground(x), x, H], fill=MID)
    d.line([x, ground(x), x, ground(x) + 1], fill=LIGHT)
    # Visible seulement dans les trous : s'assombrit pour montrer le vide.
    for y in range(ground(x) + 4, H):
        depth = min((y - ground(x)) // 4 / 6, 1)
        img.putpixel((x, y), mix(MID, (24, 34, 56), depth))
save(img, "forest")

# --- Grotte : paroi du fond, rougie en bas par la lave ---
wall = Image.new("RGBA", (1, H))
for y in range(H):
    t = (y // 8 * 8) / H
    color = mix((24, 20, 42), (44, 34, 66), t / 0.6) if t < 0.6 else mix((44, 34, 66), (128, 52, 48), (t - 0.6) / 0.4)
    wall.putpixel((0, y), color)
save(wall, "cave_wall")

def crystal(d, x, y, size, color, shine):
    for dx, h in ((-size // 2, size), (0, size * 2), (size // 2, size)):
        d.polygon([(x + dx - 2, y), (x + dx + 2, y), (x + dx + 2, y - h + 2), (x + dx, y - h), (x + dx - 2, y - h + 2)], fill=color)
        d.line([x + dx, y - h + 2, x + dx, y], fill=shine)

def cave_layer(name, color, edge, ceiling, floor, step, crystals):
    """Roche en haut et en bas, avec des stalactites et des stalagmites."""
    img, d = layer()
    tops = [ceiling + wave(x, (6, 2, 0), (4, 5, 1)) for x in range(W)]
    lows = [floor + wave(x, (6, 3, 2), (3, 7, 0)) for x in range(W)]
    roof, ground = tops[:], lows[:]
    for cx in range(step // 2, W, step):
        cx += random.randint(-step // 4, step // 4)
        down, up = random.randint(15, 55), random.randint(10, 45)
        for x in range(W):
            dx = abs((x - cx + W / 2) % W - W / 2)
            half = step / 4
            if dx < half:
                shape = (1 - dx / half) ** 1.6
                tops[x] = max(tops[x], roof[x] + down * shape)
                lows[x] = min(lows[x], ground[x] - up * shape)
    for x in range(W):
        top, low = round(tops[x]), round(lows[x])
        d.line([x, 0, x, top], fill=color)
        d.line([x, top - 1, x, top], fill=edge)
        d.line([x, low, x, H], fill=color)
        d.line([x, low, x, low + 1], fill=edge)
    for x in crystals:
        crystal(d, x, round(lows[x]) + 3, 7, (70, 150, 180, 255), (140, 215, 225, 255))
    save(img, name)

cave_layer("cave_far", (50, 41, 74, 255), (64, 53, 92, 255), 42, 178, 64, [])
cave_layer("cave_near", (36, 29, 56, 255), (58, 47, 84, 255), 24, 204, 86, [60, 215, 400])
print("Decor genere dans assets/background/")
