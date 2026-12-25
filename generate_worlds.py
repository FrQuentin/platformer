"""Genere les dimensions des niveaux 4 et suivants : decors, sols, pieges et
bonus (pip install pillow)."""
import math
import os
import random
from PIL import Image, ImageDraw

os.makedirs("assets/background", exist_ok=True)
W, H = 512, 240
INK = (35, 25, 40, 255)

def rgb(text):
    return tuple(int(text[i:i + 2], 16) for i in (0, 2, 4)) + (255,)

def mix(a, b, t):
    return tuple(round(p + (q - p) * t) for p, q in zip(a[:3], b[:3])) + (255,)

def wave(x, *terms):
    """Somme de sinus (amplitude, periodes entieres, phase) : raccord parfait."""
    return sum(a * math.sin(2 * math.pi * n * x / W + p) for a, n, p in terms)

def around(x):
    """Un motif qui depasse a droite revient a gauche."""
    return (x - W, x, x + W)

# ---------------------------------------------------------------- Decors
def fill_ground(img, d, tops, color, edge):
    for x in range(W):
        top = round(tops[x])
        d.line([x, top, x, H], fill=color)
        d.line([x, top, x, top + 1], fill=edge)

def hills(d, img, base, color, edge, rough=1.0):
    fill_ground(img, d, [base + wave(x, (12 * rough, 2, 1), (6 * rough, 5, 0)) for x in range(W)], color, edge)

def spires(d, img, base, color, edge, height, count, power=1.0):
    """Pics : montagnes, glaciers, cornes..."""
    tops = [base] * W
    for i in range(count):
        cx, h = (i + 0.5) * W / count + random.randint(-12, 12), random.randint(height // 2, height)
        half = W / count * 0.7
        for x in range(W):
            dx = abs((x - cx + W / 2) % W - W / 2)
            if dx < half:
                tops[x] = min(tops[x], base - h * (1 - dx / half) ** power)
    fill_ground(img, d, tops, color, edge)

def dunes(d, img, base, color, edge):
    fill_ground(img, d, [base - 26 * abs(math.sin(math.pi * 4 * x / W + 0.4)) ** 1.5 + wave(x, (5, 1, 0)) for x in range(W)], color, edge)

def pyramids(d, img, base, color, edge):
    for cx, s in ((90, 62), (170, 36), (360, 78)):
        for c in around(cx):
            d.polygon([(c - s, base), (c + s, base), (c, base - s)], fill=color)
            d.polygon([(c, base - s), (c + s, base), (c + s // 5, base)], fill=edge)

def dead_trees(d, img, base, color, edge):
    for i in range(9):
        cx, h = i * 57 + random.randint(0, 24), random.randint(50, 95)
        for c in around(cx):
            d.polygon([(c - 4, base), (c + 4, base), (c + 1, base - h), (c - 1, base - h)], fill=color)
            for k in range(4):
                y, side = base - h * (0.4 + k * 0.15), 1 if (k + i) % 2 else -1
                d.line([c, y, c + side * 14, y - 12], fill=color, width=2)
                d.line([c + side * 14, y - 12, c + side * 12, y - 20], fill=color)
    hills(d, img, base, color, edge, 0.4)

def puffs(d, img, base, color, edge):
    for i in range(14):
        cx, r = i * W / 14 + random.randint(-6, 6), random.randint(18, 34)
        for c in around(cx):
            d.ellipse([c - r, base - r, c + r, base + r], fill=edge)
    for i in range(14):
        cx, r = i * W / 14 + random.randint(-6, 6), random.randint(16, 30)
        for c in around(cx):
            d.ellipse([c - r, base - r + 6, c + r, base + r + 6], fill=color)
    d.rectangle([0, base + 8, W, H], fill=color)

def towers(d, img, base, color, edge, lights=None):
    x = 0
    while x < W - 10:
        w, h = min(random.randint(22, 46), W - x), random.randint(30, 100)
        d.rectangle([x, base - h, x + w - 2, H], fill=color)
        d.line([x, base - h, x + w - 2, base - h], fill=edge)
        if lights:
            for wy in range(base - h + 6, base + 20, 9):
                for wx in range(x + 4, x + w - 6, 7):
                    if random.random() < 0.45:
                        d.rectangle([wx, wy, wx + 2, wy + 3], fill=lights)
        x += w
    d.rectangle([0, base, W, H], fill=color)

def chimneys(d, img, base, color, edge):
    towers(d, img, base, color, edge)
    for cx in (60, 190, 330, 450):
        d.rectangle([cx - 7, base - 125, cx + 7, base], fill=color)
        d.rectangle([cx - 9, base - 129, cx + 9, base - 123], fill=edge)

def craters(d, img, base, color, edge):
    hills(d, img, base, color, edge, 0.6)
    for cx, cy, r in ((50, 24, 14), (160, 34, 20), (280, 26, 11), (390, 36, 24), (470, 22, 9)):
        y = base + cy
        for c in around(cx):
            d.ellipse([c - r, y - r // 3, c + r, y + r // 3], fill=edge)
            d.ellipse([c - r + 2, y - r // 3 + 2, c + r, y + r // 3], fill=mix(color, INK, 0.25))

def lollipops(d, img, base, color, edge):
    hills(d, img, base, color, edge, 0.7)
    for i in range(7):
        cx, h, r = i * 73 + random.randint(5, 30), random.randint(35, 70), random.randint(11, 17)
        hue = [rgb("f58bb8"), rgb("8fd3f0"), rgb("ffd479")][i % 3]
        for c in around(cx):
            d.rectangle([c - 1, base - h, c + 1, base + 10], fill=rgb("fff4f8"))
            d.ellipse([c - r, base - h - r, c + r, base - h + r], fill=hue)
            for k in (0.7, 0.4):
                d.ellipse([c - r * k, base - h - r * k, c + r * k, base - h + r * k], outline=rgb("fff4f8"), width=2)

def seaweed(d, img, base, color, edge):
    hills(d, img, base, color, edge, 0.5)
    for i in range(26):
        cx, h = i * W // 26 + random.randint(0, 10), random.randint(20, 75)
        for c in around(cx):
            for k in range(h):
                x = c + math.sin(k / 7 + i) * 4
                d.line([x - 1, base + 6 - k, x + 1, base + 6 - k], fill=edge if i % 3 else color)

def grid(d, img, base, color, edge):
    d.rectangle([0, base, W, H], fill=color)
    for k in range(7):
        y = base + k * k * 1.6
        d.line([0, y, W, y], fill=edge)
    for x in range(0, W, 32):
        d.line([x, base, x, H], fill=edge)

def battlements(d, img, base, color, edge):
    for i in range(4):
        cx, h = i * 128 + 50, random.randint(60, 105)
        d.rectangle([cx - 18, base - h, cx + 18, H], fill=color)
        for k in range(-18, 18, 12):
            d.rectangle([cx + k, base - h - 7, cx + k + 6, base - h], fill=color)
        d.rectangle([cx - 3, base - h + 14, cx + 3, base - h + 26], fill=edge)
    for x in range(0, W, 16):
        d.rectangle([x, base - 8, x + 8, base], fill=color)
    d.rectangle([0, base, W, H], fill=color)

def sea(d, base, color, edge):
    """La mer jusqu'en bas, avec des reflets."""
    d.rectangle([0, base, W, H], fill=color)
    d.line([0, base, W, base], fill=edge)
    for i in range(46):
        x, y = random.randint(0, W), base + 3 + random.randint(0, 38)
        for c in around(x):
            d.line([c, y, c + 4 + (y - base) // 4, y], fill=edge)

def islands(d, img, base, color, edge):
    """Des iles au loin, dont une a un volcan."""
    green, shade = rgb("5fae7c"), rgb("478f6a")
    for cx, half, h in ((70, 62, 34), (250, 46, 22), (400, 78, 58)):
        for c in around(cx):
            d.polygon([(c - half, base), (c - half // 4, base - h), (c + half // 5, base - h), (c + half, base)], fill=green)
            d.polygon([(c + half // 5, base - h), (c + half, base), (c + half // 4, base)], fill=shade)
            d.rectangle([c - half - 6, base - 2, c + half + 6, base], fill=rgb("f3dca0"))
    sea(d, base, color, edge)

def draw_palm(d, x, y, h, trunk, leaf, light, wind=0.0):
    """Un palmier penche, pose en (x, y). `wind` : ou en est la rafale, de 0 a 1."""
    sway, flutter = math.sin(wind * math.tau), lambda i: math.sin(wind * math.tau - i * 1.1) + math.sin(i * 1.1)
    for k in range(h):
        bend = round((8 + 2.4 * sway) * (k / h) ** 2)
        d.rectangle([x + bend - 2, y - k, x + bend + 1, y - k], fill=trunk if k % 5 else mix(trunk, INK, 0.3))
    tx, ty = x + round(8 + 2.4 * sway), y - h
    # Les palmes ondulent l'une apres l'autre.
    for i, (dx, dy) in enumerate(((-22, 6), (-18, -6), (-6, -13), (9, -12), (20, -4), (22, 8))):
        dx, dy = dx + 1.5 * sway, dy + 2.2 * flutter(i)
        for t in range(24):
            k = t / 23
            px, py = tx + dx * k, ty + dy * k + 9 * k * k
            thick = 3 * (1 - k) + 1
            d.line([px, py - 1, px, py + thick], fill=leaf)
            d.point((px, py - 1), fill=light)
    d.ellipse([tx - 3, ty + 1, tx, ty + 4], fill=rgb("7a4a2c"))
    d.ellipse([tx + 1, ty + 2, tx + 4, ty + 5], fill=rgb("7a4a2c"))

def palms(d, img, base, color, edge):
    hills(d, img, base, color, edge, 0.4)
    for i, cx in enumerate((40, 96, 210, 300, 352, 470)):
        for c in around(cx):
            draw_palm(d, c, base + 4, 44 + i * 13 % 30, rgb("b08a5c"), rgb("3f9a6c"), rgb("74c48a"))

def ship(d, x, y, s, hull, sail):
    d.polygon([(x - 30 * s, y - 12 * s), (x + 34 * s, y - 14 * s), (x + 24 * s, y), (x - 22 * s, y)], fill=hull)
    d.rectangle([x - 30 * s, y - 19 * s, x - 16 * s, y - 11 * s], fill=hull)
    for mx, h in ((-12, 48), (10, 56)):
        d.line([x + mx * s, y - 10 * s, x + mx * s, y - h * s], fill=hull, width=2)
        for k in (0.35, 0.68):
            top, half = y - h * s * (k + 0.28), 12 * s * (1.25 - k * 0.6)
            d.polygon([(x + mx * s - half, top), (x + mx * s + half, top), (x + mx * s + half * 1.25, top + 13 * s), (x + mx * s - half * 0.75, top + 13 * s)], fill=sail)

def fleet(d, img, base, color, edge):
    """Les autres bateaux, en ombres sur le soleil couchant."""
    for cx, s in ((84, 1.0), (262, 0.6), (408, 1.3)):
        for c in around(cx):
            ship(d, c, base + 3, s, rgb("4a2c50"), rgb("8c4a66"))
    sea(d, base, color, edge)

def waves(d, img, base, color, edge):
    fill_ground(img, d, [base - 7 * abs(math.sin(math.pi * 8 * x / W)) ** 0.7 + wave(x, (3, 1, 0)) for x in range(W)], color, edge)

def stars(img, count, color):
    d = ImageDraw.Draw(img)
    for _ in range(count):
        x, y = random.randint(2, W - 3), random.randint(0, 150)
        d.point((x, y), fill=color)
        if random.random() < 0.2:
            d.line([x - 1, y, x + 1, y], fill=color)
            d.line([x, y - 1, x, y + 1], fill=color)

def orb(name, color, shine, radius, ring=None, spots=()):
    img = Image.new("RGBA", (96, 96))
    halo = Image.new("RGBA", (96, 96))
    ImageDraw.Draw(halo).ellipse([47 - radius - 8, 47 - radius - 8, 48 + radius + 8, 48 + radius + 8], fill=color[:3] + (45,))
    img.alpha_composite(halo)
    d = ImageDraw.Draw(img)
    d.ellipse([47 - radius, 47 - radius, 48 + radius, 48 + radius], fill=color)
    d.ellipse([47 - radius + 4, 47 - radius + 3, 47 + radius // 3, 47 + radius // 3], fill=shine)
    for x, y, r in spots:
        d.ellipse([47 + x - r, 47 + y - r, 47 + x + r, 47 + y + r], fill=mix(color, INK, 0.2))
    if ring:
        d.arc([2, 36, 93, 60], 0, 180, fill=ring, width=4)
    img.save(f"assets/background/{name}_orb.png")

def world(name, sky, far, near, star_color=None):
    """sky : couleurs de haut en bas. far / near : (dessin, hauteur, couleur, bord)."""
    random.seed(name)
    colors = [rgb(c) for c in sky]
    img = Image.new("RGBA", (1, H))
    for y in range(H):
        t = (y // 8 * 8) / H * (len(colors) - 1)
        img.putpixel((0, y), mix(colors[int(t)], colors[min(int(t) + 1, len(colors) - 1)], t % 1))
    img.save(f"assets/background/{name}_sky.png")
    for layer, (draw, base, color, edge, *more) in (("far", far), ("near", near)):
        img = Image.new("RGBA", (W, H))
        if layer == "far" and star_color:
            stars(img, 90, rgb(star_color))
        draw(ImageDraw.Draw(img), img, base, rgb(color), rgb(edge), *more)
        if layer == "near":  # visible dans les trous : s'assombrit vers le vide
            pixels = img.load()
            for x in range(W):
                for y in range(212, H):
                    if pixels[x, y][3]:
                        pixels[x, y] = mix(pixels[x, y], (16, 14, 30), min((y - 212) // 4 / 6, 1))
        img.save(f"assets/background/{name}_{layer}.png")

world("desert", ["f7a35c", "fbc97f", "fdeab8"], (pyramids, 208, "dba566", "c08a50"), (dunes, 206, "e8bd78", "f5d596"))
orb("desert", rgb("fff3c4"), rgb("ffffff"), 22)
world("ice", ["2f5d9b", "6fa8d8", "d5eef8"], (spires, 190, "8fb8dc", "c5e0f2", 100, 7), (spires, 212, "b5d5ec", "f2fbff", 50, 11), "e8f6ff")
orb("ice", rgb("f2fbff"), rgb("ffffff"), 18)
world("haunted", ["120f24", "2a2145", "4b3a63"], (hills, 178, "2c2447", "3a305a"), (dead_trees, 204, "1a152e", "2f2748"), "b8b0dc")
orb("haunted", rgb("f3e9b5"), rgb("fff8d8"), 26, spots=((8, -6, 5), (-2, 12, 4), (13, 9, 3)))
world("clouds", ["4a8fe0", "8cc4f5", "f7d9ec"], (puffs, 178, "cfe4f8", "e4f1fc"), (puffs, 214, "f3f8fe", "ffffff"))
orb("clouds", rgb("ffe27a"), rgb("fff6cf"), 20)
world("factory", ["2a2f3a", "4b4f58", "8a6a4f"], (chimneys, 180, "343a46", "454c5a"), (towers, 208, "22262f", "39404d", rgb("e0a040")))
orb("factory", rgb("c9774a"), rgb("dc9468"), 20)
world("space", ["05060f", "0c1026", "1b1f45"], (spires, 196, "3b3f5c", "4d5274", 45, 6, 1.4), (craters, 200, "6a6e88", "8b90ab"), "ffffff")
orb("space", rgb("4b8fd6"), rgb("7fc08a"), 28, spots=((12, 8, 6), (-6, 16, 4)))
world("candy", ["f9b4d8", "fcd5e6", "fff2dc"], (hills, 176, "f2a6cf", "f9c6e0"), (lollipops, 206, "c98be0", "e0b4f0"))
orb("candy", rgb("ffb3c9"), rgb("ffe0ea"), 24, ring=rgb("fff2dc"))
world("ocean", ["3fa3cf", "1f6fa8", "123d70"], (spires, 200, "1b5488", "24659c", 60, 6, 1.6), (seaweed, 206, "124a63", "1f7a6e"))
orb("ocean", rgb("bfeaf7"), rgb("e8fbff"), 16)
world("neon", ["0a0618", "241046", "7a1e78"], (towers, 184, "1a0d38", "4a2a88", rgb("38d8e8")), (grid, 204, "14092c", "e838a8"), "d8a8ff")
orb("neon", rgb("ff4f9a"), rgb("ffb35c"), 28)
world("castle", ["1c0a12", "4a1420", "a8401f"], (battlements, 182, "32101c", "f08a30"), (battlements, 212, "1c0a14", "c04a20"), "ff9a5a")
orb("castle", rgb("d83a2a"), rgb("f0603a"), 26, spots=((8, 4, 5),))
world("island", ["2f9be6", "86d3f7", "fdf3cf"], (islands, 176, "36a9cf", "8fe0ee"), (palms, 210, "e6c98a", "fbe8b4"))
orb("island", rgb("ffe98a"), rgb("fffbdc"), 22)
world("pirate", ["2a1f4e", "9c4470", "ffae62"], (fleet, 178, "5c3a72", "f09a72"), (waves, 208, "33285c", "7a5a94"))
orb("pirate", rgb("ff9a52"), rgb("ffd08a"), 28)

# ---------------------------------------------------------------- Tuiles
def blank(color=(0, 0, 0, 0)):
    img = Image.new("RGBA", (16, 16), color)
    return img, ImageDraw.Draw(img)

def padded_sheet(name, frames):
    """Chaque case est entouree d'une copie de son bord (1 pixel), pour que
    la couleur de la case voisine ne deborde pas a l'affichage."""
    img = Image.new("RGBA", (18 * len(frames), 18))
    for i, frame in enumerate(frames):
        for y in range(18):
            for x in range(18):
                source = (min(max(x - 1, 0), 15), min(max(y - 1, 0), 15))
                img.putpixel((18 * i + x, y), frame.getpixel(source))
    img.save(f"assets/{name}.png")

def ground(body, dots, top, shine, style="dots"):
    """Les deux tuiles d'un sol : la surface, puis l'interieur."""
    body, dots, top, shine = map(rgb, (body, dots, top, shine))
    frames = []
    for surface in (True, False):
        img, d = blank(body)
        if style == "dots":
            for x, y in ((2, 6), (11, 5), (6, 10), (13, 12), (3, 13), (9, 2)):
                d.rectangle([x, y, x + 1, y + 1], fill=dots)
        elif style == "bricks":
            for row, y in enumerate((3, 7, 11, 15)):
                d.line([0, y, 15, y], fill=dots)
                d.line([(row % 2) * 8 + 3, y - 3, (row % 2) * 8 + 3, y], fill=dots)
        elif style == "plates":
            d.rectangle([0, 0, 15, 15], outline=dots)
            for x, y in ((2, 2), (13, 2), (2, 13), (13, 13)):
                d.point((x, y), fill=shine)
        elif style == "stripes":
            for k in range(-16, 16, 8):
                d.line([k, 15, k + 15, 0], fill=dots, width=3)
        elif style == "planks":
            for row, y in enumerate((7, 11, 15)):
                d.line([0, y, 15, y], fill=dots)
                x = (row * 6 + 3) % 16
                d.line([x, y - 3, x, y], fill=dots)
                d.point((x + 1, y - 2), fill=shine)
        elif style == "circuit":
            d.line([3, 0, 3, 8], fill=dots)
            d.line([3, 8, 11, 8], fill=dots)
            d.line([11, 8, 11, 15], fill=dots)
            d.rectangle([10, 3, 12, 5], fill=dots)
        if surface:
            d.rectangle([0, 0, 15, 3], fill=top)
            d.line([0, 0, 15, 0], fill=shine)
            for x in range(1, 16, 5):
                d.rectangle([x, 4, x + 1, 4], fill=top)
        frames.append(img)
    return frames

# Dans l'ordre de l'enum Theme (level.rs), a partir du desert.
padded_sheet("grounds", sum([
    ground("d9a45c", "b98343", "f3d08a", "fff0c0"),
    ground("7fb2d9", "6699c4", "f4fbff", "ffffff"),
    ground("3d3352", "2c2440", "5f7a55", "86a070"),
    ground("c3b4ee", "a996e0", "8f78d6", "ffffff"),
    ground("5b6270", "454b57", "8c94a3", "c2c8d4", "plates"),
    ground("7f8399", "686c82", "a9adc2", "d0d3e2"),
    ground("f7c6de", "ef8fbd", "fff4f8", "ffffff", "stripes"),
    ground("c8b478", "a8935c", "e8d8a0", "fff4c8"),
    ground("1c1238", "7a3ae0", "38d8e8", "c0fbff", "circuit"),
    ground("5a3440", "3c2029", "8a5260", "b87a80", "bricks"),
    ground("ecd295", "d2b071", "fbeebc", "fffbe0"),
    ground("8a5a38", "5f3b26", "b57d4c", "deab72", "planks"),
], []))

# ---------------------------------------------------------------- Objets
def moving():
    img, d = blank()
    d.rectangle([0, 0, 15, 7], fill=rgb("8a94a8"), outline=INK)
    d.line([1, 1, 14, 1], fill=rgb("dfe6f2"))
    d.rectangle([5, 3, 10, 5], fill=rgb("ffcd28"))
    return img

def crumble():
    img, d = blank()
    d.rectangle([0, 0, 15, 8], fill=rgb("b98a5c"), outline=rgb("6e4a30"))
    d.line([1, 1, 14, 1], fill=rgb("e0b888"))
    d.line([4, 1, 6, 4, 4, 8], fill=rgb("6e4a30"))
    d.line([11, 1, 9, 5, 12, 8], fill=rgb("6e4a30"))
    return img

def soft_cloud(tiles):
    """Un nuage ou l'on s'enfonce, large de `tiles` cases et haut de 24. Les
    bords des cases sont tous pareils : on peut les mettre dans tout ordre."""
    w = 16 * tiles
    shape = Image.new("L", (w, 24))
    d = ImageDraw.Draw(shape)
    d.rounded_rectangle([1, 9, w - 2, 19], 5, fill=255)
    for k in range(tiles):
        x, r = 16 * k + 8, 7 if k % 2 else 6
        d.ellipse([x - r, 9 - r, x + r - 1, 9 + r], fill=255)
        d.ellipse([x - 6, 13, x + 5, 21], fill=255)
        if k:
            d.ellipse([x - 13, 5, x - 4, 16], fill=255)
    solid = lambda x, y: 0 <= x < w and 0 <= y < 24 and shape.getpixel((x, y)) > 0
    img = Image.new("RGBA", (w, 24))
    for y in range(24):
        for x in range(w):
            if solid(x, y):
                edge = not all(solid(x + dx, y + dy) for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)))
                color = "7f9fcf" if edge else "c3d8f3" if not solid(x, y + 4) else "ffffff"
                img.putpixel((x, y), rgb(color))
    return img

def cloud_face(worried):
    img = Image.new("RGBA", (16, 24))
    d = ImageDraw.Draw(img)
    for x in (4, 10):
        d.rectangle([x, 10, x + 1, 12 if not worried else 11], fill=INK)
    d.point([(2, 14), (13, 14)], fill=rgb("ffb0c0"))
    if worried:
        d.rectangle([7, 14, 8, 15], fill=INK)
    else:
        d.line([6, 14, 7, 15, 8, 15, 9, 14], fill=INK)
    return img

def blink(color):
    img, d = blank()
    d.rectangle([0, 0, 15, 9], fill=rgb(color), outline=(255, 255, 255, 255))
    d.line([3, 6, 12, 6], fill=mix(rgb(color), INK, 0.4))
    return img

def ice():
    img, d = blank(rgb("a8e0f8"))
    d.rectangle([0, 0, 15, 15], outline=rgb("6cbce4"))
    d.line([0, 0, 15, 0], fill=rgb("ffffff"))
    d.line([3, 9, 8, 4], fill=rgb("ffffff"))
    d.line([8, 12, 12, 8], fill=rgb("e4f8ff"))
    return img

def spring(height=16):
    """Un ressort plus ou moins etire, dans une image de deux cases de haut."""
    img = Image.new("RGBA", (16, 32))
    d = ImageDraw.Draw(img)
    top = 32 - height
    # Trois spires, reparties entre le plateau et le socle.
    turn = (height - 6) / 3
    for front in (False, True):
        for i in range(3):
            y = top + 4 + i * turn
            a, b = (3, round(y)), (12, round(y + turn / 2))
            if front:
                d.line([a, b], fill=rgb("e4e8f0"), width=2)
            else:
                d.line([b, (3, round(y + turn))], fill=rgb("7c8494"), width=2)
    d.rectangle([1, 29, 14, 31], fill=rgb("5b6270"), outline=INK)
    d.rectangle([0, top, 15, top + 4], fill=rgb("dc323c"), outline=INK)
    d.line([1, top + 1, 14, top + 1], fill=rgb("ff8278"))
    return img

def belt(phase):
    img, d = blank(rgb("3a3f4a"))
    d.rectangle([0, 0, 15, 4], fill=rgb("22252c"))
    for x in range(-8, 16, 8):
        k = x + phase
        d.polygon([(k, 1), (k + 3, 1), (k + 5, 2), (k + 3, 4), (k, 4), (k + 2, 2)], fill=rgb("ffcd28"))
    for x in (4, 12):
        d.ellipse([x - 3, 7, x + 2, 12], fill=rgb("8a94a8"), outline=INK)
    return img

def saw(phase):
    img, d = blank()
    for k in range(8):
        a = (k + phase / 2) * math.pi / 4
        points = [(7.5 + math.cos(a + o) * r, 7.5 + math.sin(a + o) * r) for o, r in ((-0.3, 5), (0.05, 8), (0.3, 5))]
        d.polygon(points, fill=rgb("dfe6f2"))
    d.ellipse([2, 2, 13, 13], fill=rgb("a4adbe"))
    d.ellipse([5, 5, 10, 10], fill=rgb("dc323c"), outline=INK)
    return img

def crusher(mood="repos"):
    """Une presse, et son humeur : voir `press_look` dans src/hazard.rs."""
    img, d = blank(rgb("6b7282"))
    d.rectangle([0, 0, 15, 15], outline=INK)
    d.line([1, 1, 14, 1], fill=rgb("a4adbe"))
    red, hot, pale = rgb("ff5a3c"), rgb("ffd24a"), rgb("fff6d8")
    for left, brow in ((3, [3, 3, 6, 5]), (10, [12, 3, 9, 5])):
        if mood == "choc":  # les yeux plisses
            d.line([left - 1, 6, left + 3, 6], fill=INK)
            d.point([(left, 5), (left + 2, 5)], fill=INK)
        elif mood == "fatigue":  # les paupieres a moitie fermees
            d.rectangle([left, 5, left + 2, 7], fill=rgb("a8463a"))
            d.rectangle([left, 4, left + 2, 5], fill=rgb("4a5060"))
        else:
            top = 4 if mood == "chute" else 5
            d.rectangle([left, top, left + 2, 7], fill={"alerte": hot, "alerte2": red, "chute": hot}.get(mood, red))
            if mood in ("alerte", "chute"):
                d.point((left + 1, 6), fill=pale)
            d.line(brow, fill=INK)
    # Les dents : serrees, ou la gueule ouverte.
    if mood in ("chute", "alerte"):
        d.rectangle([1, 9, 14, 14], fill=rgb("3a2430"))
        for x in range(1, 15, 3):
            d.polygon([(x, 9), (x + 2, 9), (x + 1, 11)], fill=rgb("c8ccd8"))
    for x in range(1, 15, 3):
        d.polygon([(x, 11), (x + 2, 11), (x + 1, 15)], fill=rgb("f2f4f8"))
    return img

def meteor(phase):
    img, d = blank()
    for x, h in ((4, 5), (8, 7), (11, 4)):
        d.polygon([(x - 2, 8), (x + 2, 8), (x, 7 - h + phase)], fill=rgb("ff8a30"))
    d.ellipse([2, 5, 13, 15], fill=rgb("7a5a4a"), outline=rgb("ffb450"))
    d.rectangle([5, 9, 6, 10], fill=INK)
    d.rectangle([9, 11, 10, 12], fill=INK)
    return img

def ghost(phase):
    img, d = blank()
    white = rgb("eef0ff")
    d.ellipse([2, 1, 13, 12], fill=white)
    d.rectangle([2, 7, 13, 12], fill=white)
    for x in range(2, 14, 4):
        d.rectangle([x + phase * 2, 13, x + 1 + phase * 2, 14], fill=white)
    d.rectangle([4, 5, 5, 7], fill=INK)
    d.rectangle([9, 5, 10, 7], fill=INK)
    d.ellipse([6, 9, 9, 11], fill=rgb("9a5ad8"))
    return img

def jelly(phase):
    img, d = blank()
    d.pieslice([2, 1 + phase, 13, 14 - phase], 180, 360, fill=rgb("f58be0"), outline=rgb("b04aa8"))
    d.line([5, 4, 7, 3], fill=rgb("ffe0fa"))
    for x in (3, 6, 9, 12):
        d.line([x, 8, x + (1 if phase else -1), 11, x, 15], fill=rgb("ffb4ec"))
    return img

def emitter():
    img, d = blank()
    d.rectangle([3, 0, 12, 7], fill=rgb("454b57"), outline=INK)
    d.rectangle([6, 7, 9, 11], fill=rgb("ff3c50"))
    return img

def beam():
    img, d = blank()
    d.rectangle([5, 0, 10, 15], fill=(255, 60, 80, 110))
    d.rectangle([7, 0, 8, 15], fill=(255, 230, 235, 255))
    return img

def portal(color, phase):
    img, d = blank()
    c = rgb(color)
    d.ellipse([2, 0, 13, 15], fill=mix(c, INK, 0.5), outline=c, width=2)
    d.ellipse([5 - phase, 4, 9 - phase, 10], fill=c)
    d.ellipse([7 + phase, 6, 10 + phase, 11], fill=(255, 255, 255, 255))
    return img

def pixels(rows, colors):
    img, d = blank()
    top, left = (16 - len(rows)) // 2, (16 - len(rows[0])) // 2
    for y, row in enumerate(rows):
        for x, c in enumerate(row):
            if c != ".":
                img.putpixel((x + left, y + top), rgb(colors[c]))
    return img

HEART = pixels(["..KKK.KKK..", ".KRRRKRRRK.", "KRWWRRRRRDK", "KRWRRRRRRDK", "KRRRRRRRRDK", ".KRRRRRRDK.",
                "..KRRRRDK..", "...KRRDK...", "....KDK....", ".....K....."],
               {"K": "231928", "R": "dc323c", "W": "ffbebe", "D": "961e32"})

def star():
    img, d = blank()
    pts = [(8, 0), (10, 5), (15, 6), (11, 9), (13, 15), (8, 12), (3, 15), (5, 9), (0, 6), (6, 5)]
    d.polygon(pts, fill=rgb("ffe95a"), outline=INK)
    d.line([7, 7, 7, 9], fill=INK)
    d.line([9, 7, 9, 9], fill=INK)
    return img

WINGS = pixels(["W.........W", "WW.......WW", "WWW.....WWW", "WWWW.K.WWWW", ".WWWWKWWWW.", "..BWWKWWB..", "...BWKWB...", "....BKB...."],
               {"W": "ffffff", "B": "8fc4f0", "K": "ffcd28"})

def bubble(size):
    img, d = blank()
    a, b = 8 - size, 7 + size
    d.ellipse([a, a, b, b], fill=(140, 220, 255, 70), outline=(190, 240, 255, 255))
    d.line([a + 3, a + 4, a + 5, a + 2], fill=(255, 255, 255, 255))
    return img

def shield():
    img = bubble(7)
    ImageDraw.Draw(img).polygon([(5, 5), (10, 5), (10, 9), (7.5, 12), (5, 9)], fill=rgb("3c8ce8"), outline=(255, 255, 255, 255))
    return img

def gem():
    img, d = blank()
    d.polygon([(4, 2), (11, 2), (15, 6), (8, 14), (7, 14), (0, 6)], fill=rgb("38c8b0"), outline=INK)
    d.polygon([(5, 3), (10, 3), (8, 6), (7, 6)], fill=rgb("c8fff0"))
    d.polygon([(4, 7), (7, 7), (7, 12)], fill=rgb("7ce8d4"))
    return img

def checkpoint(on):
    img, d = blank()
    d.rectangle([3, 0, 4, 15], fill=rgb("c2c8d4"))
    d.polygon([(5, 1), (14, 4), (5, 8)], fill=rgb("5fc850" if on else "8a94a8"))
    d.rectangle([1, 14, 6, 15], fill=INK)
    return img

def cactus():
    img, d = blank()
    g, s = rgb("4a9a50"), rgb("8fd080")
    d.rectangle([6, 2, 9, 15], fill=g)
    d.rectangle([1, 6, 3, 10], fill=g)
    d.rectangle([3, 9, 6, 10], fill=g)
    d.rectangle([12, 4, 14, 8], fill=g)
    d.rectangle([9, 7, 12, 8], fill=g)
    for y in range(3, 15, 3):
        d.point((7, y), fill=s)
        d.point((9, y + 1), fill=(255, 255, 255, 255))
    d.rectangle([6, 0, 9, 1], fill=rgb("f58bb8"))
    return img

def tall_cactus():
    """Le grand cactus : 24x32, un tronc arrondi et deux bras."""
    img = Image.new("RGBA", (24, 32))
    d = ImageDraw.Draw(img)
    dark, g, s = rgb("2f7040"), rgb("4a9a50"), rgb("8fd080")
    # Le contour d'abord, puis le vert par-dessus.
    trunk = (8, 3, 15, 31)
    arms = [(1, 9, 5, 19), (1, 16, 9, 20), (18, 6, 22, 16), (14, 13, 22, 17)]
    for x0, y0, x1, y1 in [trunk] + arms:
        d.rounded_rectangle([x0, y0, x1, y1], 2, fill=INK)
    for x0, y0, x1, y1 in arms + [trunk]:
        d.rounded_rectangle([x0 + 1, y0 + 1, x1 - 1, y1 - 1], 1, fill=g)
    # Les bras rejoignent le tronc.
    d.rectangle([7, 17, 9, 19], fill=g)
    d.rectangle([14, 14, 16, 16], fill=g)
    # Lumiere a gauche, ombre a droite, puis les epines.
    d.line([9, 5, 9, 30], fill=s)
    d.line([2, 11, 2, 17], fill=s)
    d.line([19, 8, 19, 13], fill=s)
    d.line([14, 5, 14, 12], fill=dark)
    d.line([14, 18, 14, 30], fill=dark)
    for y in range(7, 30, 5):
        d.point((11, y), fill=(255, 255, 255, 255))
        d.point((13, y + 2), fill=(255, 255, 255, 255))
    for x, y in ((4, 13), (21, 10)):
        d.point((x, y), fill=(255, 255, 255, 255))
    # La fleur.
    d.rectangle([9, 1, 14, 3], fill=rgb("f58bb8"), outline=INK)
    d.rectangle([10, 1, 13, 2], fill=rgb("f58bb8"))
    d.rectangle([11, 0, 12, 1], fill=rgb("ffc4dc"))
    return img

# La flamme qui recharge le dash : bleue, pour ne pas la confondre avec
# les boules de feu (la premiere image est aussi dans generate_ui.py).
FLAME = {"K": "231928", "R": "2850d2", "O": "32a0ff", "Y": "96ebff", "W": "ffffff"}
FLAME_1 = [
    "....K....",
    "...KRK...",
    "...KRRK..",
    "K.KRORK..",
    "KKROORRK.",
    "KRROYORRK",
    "KROYYOORK",
    "KROYWYORK",
    ".KROWWORK",
    "..KRRRRK.",
    "...KKKK..",
]
FLAME_2 = [
    "....K....",
    "...KRK...",
    "..KRRK...",
    "..KRORK.K",
    ".KRROORKK",
    "KRROYORRK",
    "KROOYYORK",
    "KROYWYORK",
    "KROWWORK.",
    ".KRRRRK..",
    "..KKKK...",
]

def sea_top(phase):
    """La surface de la mer, un peu transparente."""
    img, d = blank()
    for x in range(16):
        top = 4 + round(1.6 * math.sin((x + phase * 8) * math.pi / 8))
        d.line([x, top, x, 15], fill=(48, 128, 190, 205))
        d.point((x, top), fill=(238, 252, 255, 255))
        d.point((x, top + 1), fill=(140, 214, 240, 235))
    d.line([3 + phase * 6, 10, 7 + phase * 6, 10], fill=(110, 186, 224, 220))
    return img

def sea_body():
    return blank((48, 128, 190, 205))[0]

def cannon():
    """Il tire vers la gauche."""
    img, d = blank()
    d.rectangle([2, 3, 13, 10], fill=rgb("3c4256"), outline=INK)
    d.rectangle([0, 2, 3, 11], fill=rgb("5a6280"), outline=INK)
    d.rectangle([13, 5, 15, 8], fill=rgb("5a6280"), outline=INK)
    d.line([4, 4, 12, 4], fill=rgb("9aa4c0"))
    d.line([8, 4, 8, 9], fill=rgb("ffcd28"))
    d.rectangle([4, 11, 14, 12], fill=rgb("8a5a38"))
    for x in (4, 11):
        d.ellipse([x - 1, 10, x + 4, 15], fill=rgb("b57d4c"), outline=INK)
    return img

def cannonball():
    img, d = blank()
    d.ellipse([3, 3, 12, 12], fill=rgb("3c4256"), outline=INK)
    d.rectangle([5, 5, 6, 6], fill=rgb("c2cae0"))
    return img

def shell(phase):
    """Un boulet enflamme qui tombe du ciel."""
    img, d = blank()
    for x, h, c in ((4, 5, "ff8a30"), (11, 4, "ff8a30"), (8, 7, "ffd75a")):
        d.polygon([(x - 2, 9), (x + 2, 9), (x, 7 - h + phase)], fill=rgb(c))
    d.ellipse([3, 6, 12, 15], fill=rgb("3c4256"), outline=INK)
    d.rectangle([5, 8, 6, 9], fill=rgb("c2cae0"))
    return img

def crate():
    img, d = blank(rgb("b57d4c"))
    d.line([1, 14, 14, 1], fill=rgb("7a4c30"), width=2)
    d.line([1, 1, 14, 14], fill=rgb("7a4c30"), width=2)
    d.rectangle([0, 0, 15, 15], outline=INK)
    d.rectangle([1, 1, 14, 14], outline=rgb("deab72"))
    return img

# L'ordre correspond aux constantes de art.rs.
padded_sheet("objects", [
    moving(), crumble(), blink("38d8e8"), blink("ff4f9a"), ice(),
    spring().crop((0, 16, 16, 32)),
    belt(0), belt(4), saw(0), saw(1), crusher(), meteor(0), meteor(2), ghost(0), ghost(1),
    jelly(0), jelly(1), emitter(), beam(),
    portal("ff8a30", 0), portal("ff8a30", 1), portal("3c8ce8", 0), portal("3c8ce8", 1),
    HEART, star(), WINGS, shield(), gem(), checkpoint(False), checkpoint(True), bubble(8), cactus(),
    pixels(FLAME_1, FLAME), pixels(FLAME_2, FLAME),
    sea_top(0), sea_top(1), sea_body(), cannon(), cannonball(), shell(0), shell(2), crate(),
])
# Ses etapes quand il lance le heros : voir `Spring` dans src/hazard.rs.
springs = [spring(height) for height in (16, 28, 9, 22, 13)]
sheet = Image.new("RGBA", (18 * len(springs), 34))
for i, frame in enumerate(springs):
    sheet.paste(frame, (18 * i + 1, 1))
sheet.save("assets/springs.png")
def particle(rows):
    """Un flocon, une bulle... au milieu d'une image de 8x8."""
    img = Image.new("RGBA", (8, 8))
    left, top = (8 - len(rows[0])) // 2, (8 - len(rows)) // 2
    colors = {"W": rgb("ffffff"), "B": rgb("a8e4ff"), "b": rgb("6cc0ec"),
              "Y": rgb("ffe08a"), "O": rgb("ff9a3c"), "R": rgb("e0482a"),
              "S": rgb("fff0c0"), "s": rgb("b07a3c"),
              "G": rgb("b4e04a"), "g": rgb("5c9a2c"), "A": rgb("ffb43c"), "a": rgb("d8702a")}
    for y, row in enumerate(rows):
        for x, c in enumerate(row):
            if c != ".":
                img.putpixel((left + x, top + y), colors[c])
    return img

# Voir src/particles.rs.
particles = [
    particle(["WW", "WW"]),
    particle([".WW.", "WWWW", "WWWW", ".WW."]),
    particle([".BB.", "BW.b", "B..b", ".bb."]),
    particle(["..BBB..", ".B...B.", "B.WW..b", "B.W...b", "B.....b", ".b...b.", "..bbb.."]),
    particle(["OR", "RR"]),
    particle([".OR.", "OYOR", "ROOR", ".RR."]),
    particle(["ss"]),
    particle(["sSSSS"]),
    particle(["..GG", ".GGg", "gGg.", "g..."]),
    particle(["...AA.", "..AAAa", ".AAaa.", "AAaa..", "a....."]),
]
sheet = Image.new("RGBA", (10 * len(particles), 10))
for i, frame in enumerate(particles):
    sheet.paste(frame, (10 * i + 1, 1))
sheet.save("assets/particles.png")
tall_cactus().save("assets/cactus.png")

# --- Le geyser de sable du desert : cases de 24x16, voir src/geyser.rs ---
# Une ligne par couleur : le sable, puis l'eau des baleines.
SAND = [rgb(c) for c in ("fff0c0", "f0cf8a", "dcae66", "b98444")]
WATER = [rgb(c) for c in ("ffffff", "c4f0ff", "86d4f2", "4a9fd6")]

def jet(phase, top, colors):
    """Quatre images qui montent en boucle ; `top` : le panache du sommet."""
    img = Image.new("RGBA", (24, 16))
    for y in range(16):
        flow = (y + phase * 4) % 16
        wave = [0, 1, 1, 0, 0, -1, -1, 0][flow // 2]
        left, right = 5 + wave, 18 + wave
        if top:
            # Une boule qui deborde de chaque cote, et retombe en gouttes.
            spread = [3, 6, 8, 9, 10, 11, 11, 11, 10, 9, 8, 8, 7, 7, 7, 7][y] + (y + phase) % 2
            left, right = 12 - spread, 11 + spread
        for x in range(max(left, 0), min(right, 23) + 1):
            # Des trainees irregulieres, claires au milieu, sombres aux bords.
            streak = (x * 37 + (flow + x * 7) % 16 // 6 * 53) % 11 + abs(x - 11.5) * 0.7
            shade = 0 if streak < 5 else 1 if streak < 11 else 2
            if x in (left, right) and (x + flow) % 3 or (top and y == 0):
                shade = 3
            img.putpixel((x, y), colors[shade])
    return img

vent = Image.new("RGBA", (24, 16))
for y, (left, right) in enumerate([(8, 15), (5, 18), (3, 20), (1, 22)]):
    for x in range(left, right + 1):
        hole = y == 0 and 9 <= x <= 14
        edge = x in (left, right) or y == 0
        vent.putpixel((x, 12 + y), SAND[3] if hole or edge else SAND[(x * 5 + y * 3) % 3])
sheet = Image.new("RGBA", (26 * 9, 18 * 2))
for row, colors in enumerate((SAND, WATER)):
    frames = [jet(i, top, colors) for top in (False, True) for i in range(4)] + [vent] * (row == 0)
    for i, frame in enumerate(frames):
        sheet.paste(frame, (26 * i + 1, 18 * row + 1))
sheet.save("assets/geyser.png")

# --- Les grands decors des niveaux 14 et 15, et la baleine ---
def palm(wind):
    img = Image.new("RGBA", (60, 80))
    draw_palm(ImageDraw.Draw(img), 24, 79, 56, rgb("b9824e"), rgb("2f9a4e"), rgb("8fdc6a"), wind)
    return img

def mast(wind=0.0):
    """Un mat, sa vigie, deux voiles et le drapeau noir : 96x144. `wind` : ou
    en est la rafale, de 0 a 1."""
    turn = wind * math.tau
    swell = math.sin(turn)
    img = Image.new("RGBA", (96, 144))
    d = ImageDraw.Draw(img)
    wood, dark, cloth, fold = rgb("8a5a38"), rgb("5f3b26"), rgb("efe3c6"), rgb("cdbb98")
    d.rectangle([45, 6, 50, 143], fill=wood, outline=INK)
    d.line([49, 8, 49, 143], fill=dark)
    for top, half, height in ((34, 30, 34), (76, 42, 42)):
        # La vergue tient le haut ; le bas ondule, et le milieu se gonfle.
        middle, bottom = top + height // 2, top + height
        side = round(2 * swell)
        hem = lambda x: bottom + round(1.6 * math.sin(turn - x * 0.09))
        d.polygon([(48 - half, top), (48 + half, top), (48 + half - 4 + side, middle), (48 + half, hem(48 + half))]
                  + [(x, hem(x)) for x in range(48 + half - 1, 48 - half, -1)]
                  + [(48 - half, hem(48 - half)), (48 - half - 2 + side, middle)], fill=cloth, outline=INK)
        for x in range(48 - half + 10, 48 + half - 4, 12):
            bulge = round(2.4 * math.sin(turn - x * 0.06))
            d.line([(x, top + 2), (x + bulge, middle), (x - 2, bottom - 3)], fill=fold)
        d.rectangle([48 - half - 4, top - 2, 48 + half + 4, top + 1], fill=wood, outline=INK)
    # La tete de mort de la grande voile.
    s = round(1.4 * swell)  # elle suit la toile
    d.line([32 + s, 108, 64 + s, 90], fill=INK, width=3)
    d.line([32 + s, 90, 64 + s, 108], fill=INK, width=3)
    d.ellipse([39 + s, 86, 57 + s, 102], fill=INK)
    d.rectangle([43 + s, 100, 53 + s, 107], fill=INK)
    d.rectangle([42 + s, 92, 46 + s, 96], fill=cloth)
    d.rectangle([50 + s, 92, 54 + s, 96], fill=cloth)
    d.line([46 + s, 102, 46 + s, 106], fill=cloth)
    d.line([50 + s, 102, 50 + s, 106], fill=cloth)
    d.rectangle([38, 22, 57, 30], fill=wood, outline=INK)
    d.line([39, 26, 56, 26], fill=dark)
    # Le drapeau, colonne par colonne : il claque plus fort au bout.
    flag = Image.new("RGBA", (26, 14))
    f = ImageDraw.Draw(flag)
    f.polygon([(0, 1), (25, 1), (20, 7), (25, 13), (0, 13)], fill=INK)
    f.rectangle([8, 4, 12, 7], fill=cloth)
    f.line([6, 10, 14, 10], fill=cloth)
    for x in range(26):
        wave = round(3.4 * min(x / 14, 1) * math.sin(turn - x * 0.32))
        img.alpha_composite(flag.crop((x, 0, x + 1, 14)), (51 + x, 5 + wave))
    return img

def whale(tail=0, blink=False, puff=False):
    """Son dos est le haut de l'image : 56x26. `tail` : la queue, de -2 a 2."""
    img = Image.new("RGBA", (56, 26))
    d = ImageDraw.Draw(img)
    body, light, belly = rgb("4a78c8"), rgb("86b0ee"), rgb("e4f0ff")
    d.polygon([(44, 12), (50, 4 + tail), (47, max(0, tail)), (52, 2 + tail), (55, max(0, tail)), (54, 7 + tail), (50, 16), (44, 20)],
              fill=body, outline=INK)
    d.rounded_rectangle([0, 0, 47, 25], 9, fill=body, outline=INK)
    d.rounded_rectangle([2, 13 if puff else 15, 42 if puff else 40, 24], 5, fill=belly)
    for x in range(6, 38, 5):
        d.line([x, 17 if puff else 19, x, 23], fill=rgb("b0c8e8"))
    d.line([8, 1, 40, 1], fill=light)
    if blink or puff:  # les yeux fermes, ou plisses par l'effort
        d.line([7, 11, 11, 11], fill=INK)
        d.point([(7, 10), (11, 10)] if puff else [(7, 12), (11, 12)], fill=INK)
    else:
        d.rectangle([8, 9, 10, 12], fill=INK)
        d.point((8, 9), fill=(255, 255, 255, 255))
    if puff:
        d.ellipse([2, 14, 7, 19], fill=rgb("f0a0b4"))
        d.line([9, 16, 12, 16], fill=INK)
    else:
        d.line([2, 15, 13, 15], fill=INK)
    d.rectangle([20 if puff else 21, 0, 27 if puff else 26, 1], fill=INK)
    return img

def bleed(frame):
    """L'image avec une copie de son bord (1 pixel) autour : sans elle, une ligne
    apparait entre deux images collees l'une a l'autre."""
    w, h = frame.size
    img = Image.new("RGBA", (w + 2, h + 2))
    for y in range(h + 2):
        for x in range(w + 2):
            img.putpixel((x, y), frame.getpixel((min(max(x - 1, 0), w - 1), min(max(y - 1, 0), h - 1))))
    return img

def strip(name, frames, joined=False):
    """Une bande d'images, avec une marge transparente d'un pixel."""
    w, h = frames[0].width + 2, frames[0].height + 2
    sheet = Image.new("RGBA", (w * len(frames), h))
    for i, frame in enumerate(frames):
        sheet.paste(bleed(frame) if joined else frame, (w * i + (not joined), int(not joined)))
    sheet.save(f"assets/{name}.png")

# Voir `whale_movement` dans src/hazard.rs.
strip("whale", [whale(-2), whale(0), whale(3), whale(0, blink=True), whale(1, puff=True)])

def gun(back=0, up=0, flash=0, spark=0, smoke=False):
    """Un canon de 40x16 : sa case est entre 20 et 35, l'eclair devant. Le tube
    recule de `back` sur son affut, qui suit a moitie."""
    img = Image.new("RGBA", (40, 16))
    d = ImageDraw.Draw(img)
    x, y = 20 + back, -up
    base = 20 + (back + 1) // 2
    d.rectangle([base + 6, y + 8, base + 11, 11], fill=rgb("6b4329"), outline=INK)  # son support
    d.rectangle([x + 2, y + 3, x + 13, y + 10], fill=rgb("3c4256"), outline=INK)
    d.rectangle([x, y + 2, x + 3, y + 11], fill=rgb("5a6280"), outline=INK)
    d.rectangle([x + 13, y + 5, x + 15, y + 8], fill=rgb("5a6280"), outline=INK)
    d.line([x + 4, y + 4, x + 12, y + 4], fill=rgb("9aa4c0"))
    d.line([x + 8, y + 4, x + 8, y + 9], fill=rgb("ffcd28"))
    d.rectangle([base + 4, 11, base + 14, 12], fill=rgb("8a5a38"))
    for wheel in (4, 11):
        d.ellipse([base + wheel - 1, 10, base + wheel + 4, 15], fill=rgb("b57d4c"), outline=INK)
    if spark:  # la meche, de plus en plus courte
        d.line([x + 11, y + 2, x + 12, y + 1], fill=rgb("f0e6d2"))
        d.ellipse([x + 12 - spark, 1 - spark, x + 12 + spark, 1 + spark], fill=rgb("ff8c28"))
        d.point((x + 12, 1), fill=rgb("fff5b4"))
        d.line([x, y + 5, x, y + 8], fill=rgb("ff8c28"))
    if flash:
        tip, mid = x - 4 * flash, y + 6
        d.polygon([(x - 1, mid - 2), (x - flash, mid - 2 * flash), (x - 2 * flash, mid - 2), (tip, mid), (x - 2 * flash, mid + 2),
                   (x - flash, mid + 2 * flash), (x - 1, mid + 3)], fill=rgb("ff8c28"))
        d.polygon([(x - 1, mid - 1), (x - 2 * flash, mid), (x - 1, mid + 1)], fill=rgb("fff5b4"))
    if smoke:
        for a, b, r in ((13, 5, 3), (8, 3, 2), (15, 1, 2)):
            d.ellipse([a - r, b - r, a + r, b + r], fill=rgb("d6d0dc"))
    return img

# Repos, meche (2), eclair (2), recul, retour : voir `Gun` dans src/hazard.rs.
strip("cannon", [gun(), gun(spark=1), gun(back=1, spark=2), gun(back=3, up=1, flash=4), gun(back=4, up=2, flash=2),
                 gun(back=3, up=1, smoke=True), gun(back=1)])

def ice_gun(back=0, up=0, flash=0, frost=0, smoke=False):
    """Comme `gun`, pour le pic gele : un gros tube de glace sous la neige."""
    img = Image.new("RGBA", (40, 16))
    d = ImageDraw.Draw(img)
    x, y = 20 + back, -up
    # Le tube, arrondi au fond, et sa grande bouche noire tournee vers nous.
    d.rectangle([x + 4, y + 2, x + 12, y + 13], fill=rgb("4a7cc8"), outline=INK)
    d.ellipse([x + 9, y + 2, x + 15, y + 13], fill=rgb("4a7cc8"), outline=INK)
    d.rectangle([x + 7, y + 3, x + 12, y + 12], fill=rgb("4a7cc8"))
    d.line([x + 7, y + 11, x + 13, y + 11], fill=rgb("2f5698"))
    d.line([x + 10, y + 3, x + 10, y + 12], fill=rgb("8fc4f0"))
    d.ellipse([x, y, x + 8, y + 15], fill=rgb("8fc4f0"), outline=INK)
    d.ellipse([x + 1, y + 3, x + 6, y + 12], fill=rgb("16233f"), outline=rgb("dff4ff"))
    # La neige sur son dos, un glacon, et le tas ou il est pose.
    d.line([x + 7, y + 1, x + 13, y + 1], fill=rgb("ffffff"))
    d.line([x + 8, y + 2, x + 14, y + 2], fill=rgb("ffffff"))
    d.line([x + 12, y + 3, x + 12, y + 5], fill=rgb("ffffff"))
    d.line([20, 15, 35, 15], fill=rgb("c4dcf2"))
    d.line([22, 14, 35, 14], fill=rgb("ffffff"))
    d.line([28, 13, 34, 13], fill=rgb("ffffff"))
    if frost:  # le givre s'amasse a la bouche
        for dx, dy in ((-2, 3), (-4, 7), (-2, 11), (-6, 5), (-6, 9))[:1 + 2 * frost]:
            d.point((x + dx, y + dy), fill=rgb("bfe6ff"))
        d.ellipse([x + 2, y + 5, x + 5, y + 10], fill=rgb("bfe6ff"))
    if flash:
        for k, (dx, dy, r) in enumerate(((-3, 7, 4), (-7, 4, 3), (-7, 10, 3), (-11, 7, 2), (-14, 5, 1), (-14, 10, 1))):
            if k < flash + 2:
                d.ellipse([x + dx - r, dy - r, x + dx + r, dy + r], fill=rgb("ffffff" if k % 2 else "d4efff"))
    if smoke:
        for a, b, r in ((14, 5, 3), (9, 3, 2), (15, 10, 1)):
            d.ellipse([a - r, b - r, a + r, b + r], fill=rgb("e4f6ff"))
    return img

def ice_block(shine):
    """Ce qu'il tire : un glacon de mauvaise humeur, tourne vers la gauche."""
    img, d = blank()
    d.rectangle([1, 1, 14, 15], fill=rgb("8fd4f6"), outline=INK)
    d.rectangle([2, 2, 13, 3], fill=rgb("e4f8ff"))
    d.line([2, 4, 2, 13], fill=rgb("c4ecff"))
    d.line([3, 14, 13, 14], fill=rgb("5aa4dc"))
    d.line([13, 4, 13, 14], fill=rgb("5aa4dc"))
    d.line([11, 13, 12, 12] if shine else [10, 12, 12, 10], fill=rgb("ffffff"))
    for ex in (4, 8):
        d.rectangle([ex, 7, ex + 1, 9], fill=INK)
    d.line([3, 5, 5, 6], fill=INK)
    d.line([8, 6, 10, 5], fill=INK)
    d.line([5, 12, 8, 12], fill=INK)
    return img

strip("ice_cannon", [ice_gun(), ice_gun(frost=1), ice_gun(back=1, frost=2), ice_gun(back=3, up=1, flash=4),
                     ice_gun(back=4, up=1, flash=2), ice_gun(back=3, up=1, smoke=True), ice_gun(back=1)])
strip("ice_block", [ice_block(0), ice_block(1)])

def icicle(spikes, edge, light, middle, dark, frost, root):
    """Une stalactite : pour chaque pointe, son milieu, sa largeur et sa longueur."""
    img = Image.new("RGBA", (16, 24))
    shape = Image.new("L", img.size)
    d = ImageDraw.Draw(shape)
    for x, half, length in spikes:
        for y in range(length):
            w = round(half * (1 - y / length) ** 0.75)
            d.line([x - w, y, x + w, y], fill=255)
    solid = lambda x, y: y < 0 or (0 <= x < 16 and y < 24 and shape.getpixel((x, y)) > 0)
    for y in range(24):
        run = [x for x in range(16) if solid(x, y)]
        for x in run:
            rim = not (solid(x - 1, y) and solid(x + 1, y) and solid(x, y + 1))
            lit = not solid(x - 2, y) or not solid(x - 3, y)
            shade = not solid(x + 2, y) or not solid(x + 3, y)
            color = edge if rim else light if lit else dark if shade else middle
            img.putpixel((x, y), rgb(color))
    # Ce qui la tient au plafond.
    ImageDraw.Draw(img).line([1, 0, 14, 0], fill=rgb(frost))
    ImageDraw.Draw(img).line([2, 1, 13, 1], fill=rgb(root))
    return img

spikes = [(8, 6, 24)], [(6, 5, 24), (12, 3, 14)]
frozen = "2f5d9b", "f2fcff", "8fd4f6", "5aa4dc", "ffffff", "e4f8ff"
stone = "2a2440", "c0b8d4", "8a81a6", "655d80", "5f5878", "5f5878"  # celle de la grotte
strip("icicle", [icicle(s, *colors) for colors in (frozen, stone) for s in spikes])

def darker(color, part=0.68):
    return tuple(int(c * part) for c in rgb(color)[:3]) + (255,)

def plant(kind, opened, colors):
    """Une plante carnivore, sur sa longue tige. La tete fait 16 de large."""
    leaf, light, spots = colors[3:]
    skin = colors[("biter", "spitter", "sneaky").index(kind)]
    img = Image.new("RGBA", (20, 32))
    d = ImageDraw.Draw(img)
    d.rectangle([8, 14, 11, 31], fill=darker(leaf, 0.75), outline=INK)
    d.line([9, 15, 9, 31], fill=rgb(light))
    low = 27 if kind == "sneaky" else 20
    for side in (-1, 1):  # deux feuilles
        x = 10 if side > 0 else 9
        d.polygon([(x + side * 2, low + 2), (x + side * 5, low - 3), (x + side * 9, low - 3), (x + side * 7, low + 1)],
                  fill=rgb(leaf), outline=INK)
    # Ses feuilles depassent du tuyau avant elle.
    if kind == "sneaky":
        for side in (-1, 1):
            x = 10 if side > 0 else 9
            d.polygon([(x + side * 4, 7), (x + side * 9, 1), (x + side * 8, 9)], fill=rgb(leaf), outline=INK)
    d.ellipse([2, 1, 17, 16], fill=rgb(skin), outline=INK)
    d.arc([3, 2, 16, 15], 20, 160, fill=darker(skin))
    for x, y in ((5, 9), (13, 9), (8, 13), (12, 5) if kind == "spitter" else (12, 13)):
        d.rectangle([x, y, x + 1, y + 1], fill=rgb(spots))
    lip, throat = rgb("fff8e8"), rgb("5a1428")
    if kind == "spitter":  # la gueule a gauche
        if opened:
            d.polygon([(1, 4), (10, 9), (1, 14)], fill=throat)
            d.line([2, 3, 10, 8], fill=lip, width=2)
            d.line([2, 14, 10, 10], fill=lip, width=2)
            d.rectangle([4, 8, 6, 10], fill=rgb("ffd840"))
        else:
            d.line([1, 9, 9, 9], fill=lip, width=2)
        d.rectangle([9, 4, 10, 6], fill=INK)
    else:  # la gueule en haut
        if opened:
            for y in range(0, 10):
                half = (9 - y) * 5 // 9
                d.line([9 - half, y, 10 + half, y], fill=throat if y > 1 else (0, 0, 0, 0))
            d.line([3, 1, 9, 9], fill=lip, width=2)
            d.line([16, 1, 10, 9], fill=lip, width=2)
            d.point([(7, 3), (12, 3), (8, 5), (11, 5)], fill=lip)
        else:
            d.rectangle([8, 1, 11, 8], fill=lip)
            d.line([9, 1, 9, 8], fill=INK)
            d.line([10, 1, 10, 8], fill=INK)
        d.rectangle([4, 6, 5, 7], fill=INK)
        d.rectangle([14, 6, 15, 7], fill=INK)
    return img

def pipe(part, colors):
    """Un quart de tuyau : haut puis corps, moitie gauche puis droite."""
    light, middle, dark = colors
    img = Image.new("RGBA", (32, 16))
    d = ImageDraw.Draw(img)
    for x0, x1, y0, y1 in ((2, 29, 6, 16), (0, 31, 0, 6)) if part < 2 else ((2, 29, -1, 16),):
        d.rectangle([x0, y0, x1, y1], fill=rgb(middle), outline=rgb(dark))
        d.rectangle([x0 + 3, y0 + 1, x0 + 6, y1 - 1], fill=rgb(light))
        d.rectangle([x1 - 6, y0 + 1, x1 - 4, y1 - 1], fill=rgb(dark))
    return img.crop((16 * (part % 2), 0, 16 * (part % 2) + 16, 16))

# Une ligne par monde, voir `Theme::row` dans src/level.rs. Le tuyau : clair,
# moyen, fonce. Les plantes : la croqueuse, la cracheuse, la sournoise, leurs
# feuilles, le reflet de la tige et les taches.
GARDENS = {
    "meadow": (("b9f08c", "5fc850", "2d873c"), ("e23c50", "f08a28", "9a58d0", "5cc050", "8fdc6a", "fff8e8")),
    "cave": (("c8bedc", "8a80a4", "544c6c"), ("d84a30", "f0a030", "48b8c8", "8a9a58", "c0cc88", "ffe0a0")),
    "desert": (("ffe0a8", "d08848", "8a4c28"), ("e05838", "f0b838", "4aa878", "7aa048", "b8d070", "fff0c0")),
    "ice": (("f0fcff", "88c8ee", "3f7ab8"), ("5a8ae0", "a8dcf8", "9a78e0", "58b0b8", "b0ecec", "ffffff")),
    "haunted": (("a890c8", "644c88", "382854"), ("a8d048", "58c8d8", "d868b0", "5a7848", "90b068", "f0ffe0")),
    "clouds": (("ffffff", "f0c8e8", "b088c8"), ("f07898", "ffc050", "88a0f0", "80cc90", "c0f0b8", "ffffff")),
    "factory": (("e8c088", "b07840", "684020"), ("c84838", "e89830", "6890a8", "708068", "a8b898", "ffe8a0")),
    "space": (("d0f8e8", "60b8a8", "286878"), ("e858a8", "80e060", "8868f0", "40a890", "90f0c8", "f8ffb0")),
    "candy": (("ffffff", "ff88b8", "c83878"), ("f04878", "a86840", "60c8e0", "60d088", "b8f8b0", "fff0a0")),
    "ocean": (("ffc8b0", "f07868", "a03c50"), ("e85878", "7858b8", "f0a838", "38a088", "80e0b0", "fff0e0")),
    "neon": (("a8fbff", "2090c8", "183878"), ("ff3c98", "ffd028", "a848ff", "28d888", "a0ffc8", "e8ffff")),
    "castle": (("d09098", "884050", "481c30"), ("c82838", "f07820", "7848a0", "687040", "a0a868", "ffd8a0")),
    "island": (("e8f0a0", "a0b848", "587028"), ("f05060", "ff9830", "30a8c0", "48a850", "98dc70", "fff8d0")),
    "pirate": (("ffe898", "d8a038", "885418"), ("c83848", "e88828", "4878a8", "609048", "a0c870", "fff0c8")),
}

def garden(name, rows, joined=False):
    """Une ligne de `strip` par monde."""
    w, h = rows[0][0].width + 2, rows[0][0].height + 2
    sheet = Image.new("RGBA", (w * len(rows[0]), h * len(rows)))
    for y, row in enumerate(rows):
        for x, image in enumerate(row):
            sheet.paste(bleed(image) if joined else image, (w * x + (not joined), h * y + (not joined)))
    sheet.save(f"assets/{name}.png")

garden("pipes", [[pipe(part, pipes) for part in range(4)] for pipes, _ in GARDENS.values()], joined=True)
garden("plant", [[plant(kind, opened, colors) for kind in ("biter", "spitter", "sneaky") for opened in (False, True)]
                 for _, colors in GARDENS.values()])

def spit(light, middle, dark):
    img = Image.new("RGBA", (16, 16))
    d = ImageDraw.Draw(img)
    d.ellipse([3, 3, 12, 12], fill=rgb(middle), outline=rgb(dark))
    d.arc([4, 4, 11, 11], 20, 120, fill=rgb(dark))
    d.rectangle([5, 5, 7, 6], fill=rgb(light))
    return img

def ghost_fire():
    """La boule de feu, en bleu."""
    fire = Image.open("assets/fireball.png").convert("RGBA").crop((0, 0, 16, 16))
    red, green, blue, alpha = fire.split()
    return Image.merge("RGBA", (blue, green, red, alpha))

# La boule de neige, l'encre, le chewing-gum et le feu follet : voir `spit` dans src/plant.rs.
strip("spit", [spit("ffffff", "e4f6ff", "7fb8e0"), spit("b898f0", "5a3c98", "2c1c58"), spit("ffffff", "ff8cc0", "c83878"), ghost_fire()])

# Les mines des abysses : voir src/mine.rs.
def mine(lit):
    img = Image.new("RGBA", (22, 22))
    d = ImageDraw.Draw(img)
    for k in range(8):  # les pointes
        a = k * math.pi / 4
        x, y = 10.5 + 9 * math.cos(a), 10.5 + 9 * math.sin(a)
        d.rectangle([round(x - 1), round(y - 1), round(x + 1), round(y + 1)], fill=rgb("a9b3c8"), outline=INK)
    d.ellipse([3, 3, 18, 18], fill=rgb("565f78"), outline=INK)
    d.arc([5, 5, 16, 16], 20, 150, fill=rgb("3a4158"))
    d.arc([5, 5, 16, 16], 190, 260, fill=rgb("a9b3c8"))
    d.ellipse([8, 8, 13, 13], fill=rgb("ff4040" if lit else "7a2434"), outline=INK)
    if lit:
        d.rectangle([9, 9, 10, 10], fill=rgb("ffe0d0"))
        d.arc([3, 3, 18, 18], 0, 360, fill=rgb("ff4040"))
    return img

def underwater_blast(step):
    """Un eclair, une boule de feu, puis un anneau de bulles."""
    img = Image.new("RGBA", (72, 72))
    d = ImageDraw.Draw(img)
    disc = lambda r, color: d.ellipse([36 - r, 36 - r, 35 + r, 35 + r], fill=rgb(color))
    if step < 3:
        for r, color in (((18, "ff8a30"), (14, "ffd860"), (9, "ffffff")), ((33, "e8502c"), (26, "ff9a38"), (17, "ffe078"), (7, "ffffff")),
                         ((35, "cfeeff"), (32, "7fb8e8"), (25, "e8502c"), (15, "ffb848")))[step]:
            disc(r, color)
    if step == 2:
        for k in range(10):  # le feu se dechire
            a = k * 2.4
            x, y, r = 36 + 20 * math.cos(a), 36 + 20 * math.sin(a), 3 + k % 4
            d.ellipse([x - r, y - r, x + r, y + r], fill=rgb("7fb8e8"))
    if step >= 2:
        for k in range(16):
            a, r = k * math.pi / 8, 2 + k % 3
            far = 32 if k % 2 else 26
            x, y = 36 + far * math.cos(a), 36 + far * math.sin(a)
            d.ellipse([x - r, y - r, x + r, y + r], fill=rgb("cfeeff"), outline=rgb("ffffff"))
    return img

strip("mine", [mine(False), mine(True)])
strip("blast", [underwater_blast(k) for k in range(4)])
link = Image.new("RGBA", (6, 8))
ImageDraw.Draw(link).rectangle([1, 0, 4, 4], outline=rgb("8d97ae"))
ImageDraw.Draw(link).line([2, 5, 2, 7], fill=rgb("565f78"))
ImageDraw.Draw(link).line([3, 5, 3, 7], fill=rgb("565f78"))
link.save("assets/chain.png")

# Le bout gauche, deux milieux, le bout droit, puis le visage : voir
# `cloud_image` dans src/hazard.rs.
whole = soft_cloud(4)
strip("cloud", [whole.crop((16 * k, 0, 16 * k + 16, 24)) for k in range(4)] + [cloud_face(False), cloud_face(True)], joined=True)

# Un palmier et un mat dans le vent, en boucle.
strip("palm", [palm(i / 8) for i in range(8)])
strip("mast", [mast(i / 8) for i in range(8)])

def rod():
    """Le verin d'une presse : la meme ligne partout, pour l'etirer."""
    img = Image.new("RGBA", (16, 16))
    d = ImageDraw.Draw(img)
    for x, color in zip(range(5, 11), (INK, rgb("a4adbe"), rgb("dfe6f2"), rgb("a4adbe"), rgb("6b7282"), INK)):
        d.line([x, 0, x, 15], fill=color)
    return img

# Repos, alerte (2), chute, choc, remontee, puis le verin.
strip("crusher", [crusher(mood) for mood in ("repos", "alerte", "alerte2", "chute", "choc", "fatigue")] + [rod()])
print("Dimensions generees dans assets/")

# --- Les pouvoirs : voir `power` dans src/art.rs ---
VIOLET = {"V": "5a1ea8", "P": "a04cf0", "L": "e6c0ff", "W": "ffffff", "K": "241433"}
def fox_flame(tips):
    """Une flamme a tete de renard, dont les oreilles dansent."""
    return pixels([tips, "...VVV...VVV...", "...VPVV.VVPV...", "..VVPPVVVPPVV..", "..VPPPPPPPPPV..", ".VVPPLLLLLPPVV.",
                   ".VPPLKLLLKLPPV.", ".VPPLKLLLKLPPV.", ".VVPLLWKWLLPVV.", "..VPPLWWWLPPV..", "..VVPPLLLPPVV..",
                   "....VVPPPVV....", "......VVV......"], VIOLET)

def fire_ball(turn):
    img, d = blank()
    d.pieslice([1, 1, 14, 14], 200, 330, fill=rgb("5a1ea8"))
    d.pieslice([1, 1, 14, 14], 20, 150, fill=rgb("5a1ea8"))
    d.ellipse([3, 3, 12, 12], fill=rgb("a04cf0"), outline=rgb("5a1ea8"))
    d.ellipse([5, 5, 10, 10], fill=rgb("e6c0ff"))
    d.rectangle([7, 6, 8, 8], fill=rgb("ffffff"))
    return img.rotate(-90 * turn)

def fire_ring():
    img, d = blank()
    d.ellipse([3, 3, 12, 12], outline=rgb("a04cf0"))
    for x, y in ((8, 3), (3, 11), (12, 11)):
        d.ellipse([x - 3, y - 3, x + 2, y + 3], fill=rgb("a04cf0"), outline=rgb("5a1ea8"))
        d.rectangle([x - 1, y - 1, x, y + 1], fill=rgb("f4e4ff"))
    return img

def storm():
    img, d = blank()
    for box in ([1, 3, 7, 9], [5, 1, 12, 9], [9, 3, 14, 9]):
        d.ellipse(box, fill=rgb("5c6c98"), outline=INK)
    d.rectangle([4, 4, 11, 8], fill=rgb("5c6c98"))
    d.line([6, 3, 9, 3], fill=rgb("9cacd4"))
    d.polygon([(8, 6), (4, 11), (7, 11), (6, 15), (12, 9), (9, 9), (11, 6)], fill=rgb("ffe040"), outline=INK)
    return img

strip("power", [fox_flame("....V.....V...."), fox_flame("...V.......V..."), fire_ring(), storm()] + [fire_ball(k) for k in range(4)])

def bolt(seed, width):
    """Un eclair de 24x96, qui frappe en bas au milieu."""
    dice = random.Random(seed)
    img = Image.new("RGBA", (24, 96))
    d = ImageDraw.Draw(img)
    points = [(dice.randint(5, 18), y) for y in range(0, 90, 13)] + [(12, 95)]
    if width:
        d.line(points, fill=rgb("ffb020"), width=width + 4)
        d.line(points, fill=rgb("ffe95a"), width=width + 2)
    d.line(points, fill=rgb("ffffff"), width=max(width, 1))
    return img

strip("bolt", [bolt(3, 3), bolt(8, 2), bolt(5, 0)])

# --- Les grosses pieces : voir src/medal.rs ---
def medal(half):
    """Une piece de 24x24 a tete de renard, vue de plus en plus de cote."""
    img = Image.new("RGBA", (24, 24))
    d = ImageDraw.Draw(img)
    d.ellipse([12 - half, 1, 11 + half, 22], fill=rgb("ffcd28"), outline=INK)
    if half > 3:
        d.ellipse([13 - half, 2, 10 + half, 21], outline=rgb("c88c14"))
        d.arc([13 - half, 2, 10 + half, 21], 170, 290, fill=rgb("fff5aa"))
        face = pixels(["O.......O", "OO.....OO", "OLO...OLO", "OOOOOOOOO", "OOKOOOKOO", "OOOOOOOOO", ".WWWKWWW.", "..WWWWW..", "...WWW..."],
                      {"O": "e87820", "L": "ffb870", "K": "241433", "W": "fff8e8"})
        face = face.crop(face.getbbox())
        width = max(2, round(face.width * half / 11))
        face = face.resize((width, face.height), Image.NEAREST)
        img.alpha_composite(face, (12 - (width + 1) // 2, 7))
    else:
        d.line([12, 3, 12, 20], fill=rgb("fff5aa"))
    return img

strip("medal", [medal(half) for half in (11, 9, 5, 2, 5, 9)])
