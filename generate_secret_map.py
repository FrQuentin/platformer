"""Dessine la carte secrete, en relief (pip install pillow numpy) :
- assets/map/secret.png, les iles qui flottent dans la nuit (voir relief.py) ;
- assets/map/night.png, les etoiles et la comete : une boucle de 8 images ;
- assets/map/secret_life.png, ce qui bouge sur chaque ile : 24 images par ligne ;
- assets/portal.png, le portail entre les deux cartes : eteint, puis huit images ;
- assets/previews/portal.png, sa mini image.
A lancer apres generate_map.py, dont il reprend les outils.

`t` va de 0 a 1 pendant la boucle : tout doit revenir a son depart."""
import math
import random
import numpy as np
from PIL import Image, ImageDraw
from generate_map import H, LIFE, LIFE_FRAMES, W, canvas, crystal, full, save_trails, swing
from relief import INK, Relief, ball, noise, rgb, road, shade, sheet, tint

DEPTH, NIGHT_FRAMES = 684, 8
STOPS = [(150, 442, 30), (326, 384, 40), (512, 444, 34), (704, 370, 46), (884, 276, 52)]
BENDS = [(238, 438), (420, 442), (612, 438), (806, 352)]
# Le sol, ses taches, la roche, le chemin, et les rayons.
GROUND = [
    ("6a6cb4", "5a5aa0", "453a74", "a8a8e4", (50, 32)),
    ("4aa0a4", "3c8a94", "4c4280", "a8dcd8", (74, 46)),
    ("6cc06a", "58a85c", "5e4874", "d4e8a0", (76, 48)),
    ("6a58cc", "5846b4", "40307c", "b0a4f8", (72, 46)),
    ("8a5a9e", "754a8a", "3c2858", "d8a8e0", (78, 50)),
]
PEBBLES = [(236, 510, 16), (420, 340, 14), (604, 506, 18), (800, 460, 20), (94, 340, 15), (960, 380, 16), (560, 280, 12)]

SKY = ["151034", "1a143e", "20194a", "282058", "302666", "3a2e74", "463882", "564692", "6a56a4"]
BAYER = np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]])

def sky():
    """Un degrade en damier, une trainee d'etoiles, la lune et des nuages."""
    y, x = np.mgrid[0:H, 0:W].astype(float)
    band = np.exp(-((y - 230 + 0.26 * (x - 512) + 26 * np.sin(x / 75)) / 60) ** 2) * (1 + 0.4 * noise(8, 30, W, H))
    level = y / H * (len(SKY) - 2) + 2.4 * band
    step = (level + BAYER[y.astype(int) % 4, x.astype(int) % 4] / 16).astype(int).clip(0, len(SKY) - 1)
    img = Image.fromarray(np.array([rgb(c) for c in SKY], "uint8")[step]).convert("RGBA")
    d = ImageDraw.Draw(img)
    dice = random.Random(12)
    for _ in range(420):
        d.point((dice.randrange(W), dice.randrange(480)), fill=full(dice.choice(["6f5cae", "8d7cc8", "b9a8f0"])))
    for r, color in ((58, "2e2566"), (50, "3a2f78"), (43, "4a3e8e")):
        d.ellipse([196 - r, 130 - r, 196 + r, 130 + r], fill=full(color))
    ball(img, 196, 130, 36, "f4e4b0", None)
    for cx, cy, r in ((184, 118, 7), (206, 140, 9), (180, 146, 4), (212, 114, 4)):
        d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=full("d8c494"))
        d.arc([cx - r, cy - r, cx + r, cy + r], 20, 160, fill=full("fff6d4"))
    for y, size, gap, color in ((558, 30, 58, "5b478f"), (580, 32, 74, "7259a8"), (606, 40, 96, "8d74c4")):
        for k in range(-1, W // gap + 2):
            cx, r = k * gap + 13 * (k % 3), size * (0.8 + 0.3 * (k * 7 % 5) / 5)
            for lift, level in ((0, 1.4), (2, 0.6), (5, 0)):
                d.ellipse([cx - r, y - r * 0.3 + lift, cx + r, y + r * 1.4 + lift], fill=shade(color, level) + (255,))
        d.rectangle([0, min(H, y + size * 0.7), W, H], fill=full(color))
    return img

class Night(Relief):
    def __init__(self):
        super().__init__(W, H, DEPTH, sea=False)
        self.wobble = noise(21, 24, W, DEPTH) * 0.17 + noise(22, 8, W, DEPTH) * 0.08
        self.speck = noise(23, 5, W, DEPTH)
        self.drip = noise(24, 6, W, DEPTH)[0] * 0.3 + noise(25, 3, W, DEPTH)[1] * 0.16

    def island(self, x, y, rx, ry, z, soil, spots, cliff, hang):
        """Sa roche pend dessous, en pointe."""
        far = np.hypot((self.X - x) / rx, (self.Y - y) / ry) + self.wobble
        paint = np.where((self.speck > 0.4)[..., None], np.array(rgb(spots), float), np.array(rgb(soil), float))
        here = far < 1
        low = z - np.where(far < 0.9, 0, 6)
        self.put(here, low, paint, cliff)
        round_ = np.sqrt((1 - ((self.X - x) / rx) ** 2).clip(0, 1))
        self.floor[here] = (z - 10 - hang * round_ ** 1.6 * (0.9 + self.drip[None, :]))[here]

def place(n):
    x, y, z = STOPS[n]
    return x, y + z, z

def ropes(m, x, y):
    m.drum(x - 44, y - 34, 20, 9, "5cb4b0", "3c3470", flat=0.6)
    m.drum(x + 46, y - 38, 22, 14, "5cb4b0", "3c3470", flat=0.6)
    # Un grand portique, d'ou pendent des cordes.
    img, d = canvas(121, 92)
    for a in (12, 108):
        d.rectangle([a - 3, 8, a + 3, 91], fill=full("a8703e"), outline=INK)
        d.line([a - 1, 10, a - 1, 90], fill=full("e0a868"))
        d.line([a, 30, a + (15 if a < 60 else -15), 14], fill=full("7a4f2c"), width=3)
    d.rectangle([2, 7, 118, 13], fill=full("a8703e"), outline=INK)
    d.line([3, 8, 117, 8], fill=full("e0a868"))
    m.board(img, x + 1, y - 38, shadow=0)

def shells(m, x, y):
    cx, cy = x - 2, y - 44
    face, d = canvas(84, 14)
    d.rectangle([0, 0, 84, 14], fill=full("fff0c8"))
    for u in range(0, 84, 9):
        d.line([u, 0, u, 14], fill=full("d8bc88"))
    d.line([0, 12, 84, 12], fill=full("b89868"), width=2)
    m.drum(cx, cy, 42, 13, "fff0c8", "fff0c8", face, 0.58)
    far = np.hypot((m.X - cx) / 38, (m.Y - cy) / 22)
    up = m.height(cx, cy) + 36 * np.sqrt(1 - far.clip(0, 1) ** 2)
    turn = np.round(((cx - m.X) / 38 * 1.6 + (cy - m.Y) / 22 * 0.3 + 0.4) * 2) / 2
    angle = np.arctan2((m.Y - cy) / 22, (m.X - cx) / 38)
    seam = ((angle * 4 / math.pi) % 1 < 0.1) & (far > 0.42) | (np.abs(far - 0.42) < 0.03) | (np.abs(far - 0.82) < 0.025)
    paint = tint(np.where(seam[..., None], np.array(rgb("1c7a50"), float), np.array(rgb("3cb868"), float)), turn)
    m.put(far < 1, up, paint, paint, True)
    for dx, dy, h in ((52, -8, 12), (62, -2, 10), (-58, -6, 12)):
        face, d = canvas(13, h)
        d.rectangle([0, 0, 13, h], fill=full("d06a44"))
        for v in range(0, h, 4):
            d.line([0, v, 13, v], fill=full("8c3c30"))
            d.line([(v * 2) % 9 + 2, v, (v * 2) % 9 + 2, v + 4], fill=full("8c3c30"))
        m.box(x + dx, y + dy, 13, 9, h, "f0a06a", "d06a44", face)

def blinks(m, x, y):
    m.drum(x + 34, y - 44, 26, 16, "7c6ae0", "3a2c78", flat=0.6)
    m.drum(x + 38, y - 48, 15, 15, "9484f0", "44348a", flat=0.6)
    for dx, dy, c, tall in ((-54, -30, "35e0f0", 24), (-46, -22, "ff4a9c", 15), (60, -14, "35e0f0", 17), (-60, -12, "b45aff", 13)):
        m.board(crystal(c, tall), x + dx, y + dy)

def shrine(m, x, y):
    cy = y - 42
    for half, h, back in ((46, 8, 0), (38, 8, -5), (30, 8, -10)):
        m.box(x, cy + back, half * 2, 30 + back, h, "8878b0", "5c4c84")
    top = cy - 14
    img, d = canvas(91, 84)
    mid = 45
    for side in (-1, 1):
        a = mid + side * 25
        for k in range(-4, 5):
            d.line([a + k, 14, a + k, 83], fill=shade("d84868", -k / 2.4) + (255,))
        d.rectangle([a - 5, 14, a + 5, 83], outline=INK)
        d.rectangle([a - 6, 76, a + 6, 83], fill=full("3a2c54"), outline=INK)
    d.rectangle([mid - 36, 27, mid + 36, 33], fill=full("c03c5c"), outline=INK)
    d.polygon([(mid - 45, 4), (mid - 30, 9), (mid + 30, 9), (mid + 45, 4), (mid + 40, 17), (mid - 40, 17)], fill=full("f0647c"), outline=INK)
    d.polygon([(mid - 45, 1), (mid - 30, 6), (mid + 30, 6), (mid + 45, 1), (mid + 43, 7), (mid - 43, 7)], fill=full("4a3a6c"), outline=INK)
    d.rectangle([mid - 5, 17, mid + 5, 29], fill=full("ffd24a"), outline=INK)
    # Le masque de Kuro.
    d.polygon([(mid - 16, 36), (mid - 7, 45), (mid + 7, 45), (mid + 16, 36), (mid + 14, 56), (mid, 68), (mid - 14, 56)], fill=full("4a4070"), outline=INK)
    d.polygon([(mid - 14, 40), (mid - 7, 47), (mid, 47), (mid, 65), (mid - 12, 55)], fill=full("625690"))
    d.polygon([(mid - 5, 60), (mid + 5, 60), (mid, 66)], fill=full("e8e0f8"))
    m.board(img, x, top, shadow=0)
    for side in (-1, 1):
        img, d = canvas(15, 24)
        d.rectangle([5, 8, 9, 23], fill=full("6c5c94"), outline=INK)
        d.rectangle([1, 4, 13, 9], fill=full("8878b0"), outline=INK)
        m.board(img, x + side * 56, y - 18)

def build():
    m = Night()
    for x, y, r in PEBBLES:
        m.island(x, y + 20, r, r * 0.55, 20, "6a6cb4", "5a5aa0", "3c3268", r)
    for number in sorted(range(5), key=lambda n: STOPS[n][1]):
        x, y, z = place(number)
        soil, spots, cliff, _, (rx, ry) = GROUND[number]
        m.island(x, y - ry * 0.5 + 6, rx, ry, z, soil, spots, cliff, rx * 0.85)
    for number, scene in ((1, ropes), (2, shells), (3, blinks), (4, shrine)):
        floor = m.floor.copy()
        scene(m, *place(number)[:2])
        m.floor = floor
    stops = [place(n) for n in range(5)]
    for (x, y, z), ground in zip(stops, GROUND):
        far = np.hypot((m.X - x) / 21, (m.Y - y) / 14)
        m.put(far < 1, z, tint(np.broadcast_to(np.array(rgb(ground[3]), float), m.top.shape), np.where(far > 0.9, -1, 0)), ground[2])
    heights = [(a[2] + b[2]) / 2 for a, b in zip(stops, stops[1:])]
    bends = [(x, y + z, z) for (x, y), z in zip(BENDS, heights)]
    deck, height = road(m, stops, bends, [g[3] for g in GROUND], "8a6ac0")
    m.floor[deck] = height[deck] - 5
    x, y, _ = place(0)
    m.drum(x, y - 3, 30, 4, "9a92c8", "5a508c", flat=0.6)
    return m

def night(t):
    """Des etoiles qui brillent, et une comete."""
    img, d = canvas(W, H)
    dice = random.Random(31)
    for _ in range(170):
        x, y, phase = dice.randrange(W), dice.randrange(470), dice.random()
        glow = math.sin(math.tau * (t + phase))
        if glow > 0:
            d.point((x, y), fill=full("ffffff" if glow > 0.6 else "b9a8f0"))
        if glow > 0.8 and phase > 0.6:
            for i, j in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                d.point((x + i, y + j), fill=full("b9a8f0"))
    part = (t - 0.3) / 0.5
    if 0 < part < 1:
        x, y = 760 - 260 * part, 60 + 100 * part
        for k in range(26):
            d.point((round(x + k * 1.6), round(y - k * 0.62)), fill=full("ffffff" if k < 7 else "b9a8f0" if k < 16 else "6f5cae"))
    return img

# --- Ce qui bouge. (x, y) : l'etape dans la case. ---
def pebbles(d, x, y, t, wide):
    for side in (-1, 1):
        cx, cy = x + side * wide, y + 4 - swing(t, 3, 1, 0.3 * side)
        d.rectangle([cx - 3, cy - 2, cx + 3, cy + 3], fill=full("5c5094"), outline=INK)
        d.line([cx - 2, cy - 2, cx + 2, cy - 2], fill=full("9a8ee0"))

def live_ropes(img, d, x, y, t):
    top = y - 38 - 14 - 77
    for dx, phase, long in ((-28, 0, 44), (1, 0.33, 52), (30, 0.66, 44)):
        lean = swing(t, 10, 1, phase)
        for k in range(long):
            at = x + dx + lean * (k / long) ** 1.4
            d.rectangle([at - 1, top + k, at + 1, top + k], fill=full("f2d69a" if k % 5 < 3 else "b98a4c"))
        # Une poignee de bois, pour s'y accrocher.
        d.rectangle([x + dx + lean - 7, top + long, x + dx + lean + 7, top + long + 4], fill=full("ff8a5a"), outline=INK)

def live_shells(img, d, x, y, t):
    low = y - 27  # des yeux, sous la carapace
    d.rectangle([x - 20, low - 6, x + 16, low + 1], fill=full("123c38"), outline=INK)
    if not 0.86 < t < 0.94:
        for dx in (-13, 6):
            d.rectangle([x + dx, low - 5, x + dx + 4, low - 1], fill=full("ffe65a"))
            d.rectangle([x + dx + 1 + round(swing(t, 1.4)), low - 4, x + dx + 2 + round(swing(t, 1.4)), low - 2], fill=INK)

def live_blinks(img, d, x, y, t):
    first = t < 0.5
    for i, (dx, dy) in enumerate(((-44, -50), (-24, -72), (0, -92), (24, -112))):
        color, box = ("35e0f0", "ff4a9c")[i % 2], [x + dx, y + dy, x + dx + 19, y + dy + 12]
        if first == (i % 2 == 0):
            d.rectangle(box, fill=full(color), outline=INK)
            d.rectangle([box[0] + 1, box[1] + 1, box[2] - 1, box[1] + 3], fill=shade(color, 2) + (255,))
            d.rectangle([box[0] + 1, box[3] - 3, box[2] - 1, box[3] - 1], fill=shade(color, -1.5) + (255,))
        else:
            for k in range(0, 20, 4):
                d.line([box[0] + k, box[1], box[0] + k + 1, box[1]], fill=full(color))
                d.line([box[0] + k, box[3], box[0] + k + 1, box[3]], fill=full(color))
            for k in range(0, 13, 4):
                d.point([(box[0], box[1] + k), (box[2], box[1] + k)], fill=full(color))
    up, wx, wy = swing(t, 5, 3), x - 40, y - 96 + swing(t, 4)
    for side in (-1, 1):
        d.polygon([(wx + side, wy), (wx + 17 * side, wy - 8 - up), (wx + 13 * side, wy + 4), (wx + side, wy + 6)], fill=full("ffffff"), outline=INK)
        d.line([wx + 3 * side, wy + 3, wx + 11 * side, wy + 1 - up / 2], fill=full("b9a8f0"))

def live_shrine(img, d, x, y, t):
    glow = full("f0c8ff" if swing(t, 1, 2) > 0 else "b060ff")
    ey = y - 42 - 14 - 24 - 83 + 52
    for side in (-1, 1):
        d.polygon([(x + side * 3, ey + 3), (x + side * 10, ey - 1), (x + side * 9, ey + 4)], fill=glow)
        fx, fy = x + side * 56, y - 18 - 20
        tall = 15 + swing(t, 3, 3, side * 0.2)
        d.polygon([(fx - 6, fy), (fx - 4, fy - tall * 0.5), (fx + swing(t, 3, 2, side * 0.3), fy - tall), (fx + 5, fy - tall * 0.4), (fx + 6, fy)], fill=full("a04cf0"), outline=INK)
        d.polygon([(fx - 3, fy), (fx, fy - tall * 0.6), (fx + 3, fy)], fill=full("f0d0ff"))
    for k in range(7):
        part = (t + k / 7) % 1
        sx, sy = x - 48 + 16 * k + 4 * math.sin(part * 7), y - 30 - 90 * part
        d.rectangle([sx, sy, sx + (part < 0.5), sy + (part < 0.5)], fill=full("d9a0ff"))

LIVES = [None, live_ropes, live_shells, live_blinks, live_shrine]

def life(number, t):
    img, d = canvas(*LIFE)
    if LIVES[number]:
        LIVES[number](img, d, LIFE[0] // 2, LIFE[1] - 12, t)
        pebbles(d, LIFE[0] // 2, LIFE[1] - 12, t, 71)
    return img

# --- Le portail : un anneau de pierre, 60x72 ---
def portal(t=None):
    img, d = canvas(60, 72)
    for k, color in ((0, "231928"), (1, "7a7296")):
        d.rectangle([12 + k, 58 + k, 47 - k, 71 - k], fill=full(color))
    d.rectangle([14, 60, 45, 62], fill=full("b0abc8"))
    for y in range(72):
        for x in range(60):
            dx, dy = x - 29.5, y - 33.5
            far, angle = math.hypot(dx / 22, dy / 28), math.atan2(dy, dx)
            if far > 1.03:
                continue
            if far > 0.975:
                color = "231928"
            elif far > 0.7:
                turn = (angle / math.tau * 12) % 1
                lit = (-dx - dy) / 40 + (0.25 if far > 0.9 else -0.25 if far < 0.76 else 0)
                color = "".join(f"{v:02x}" for v in (shade("8a84a8", -2.6) if turn < 0.09 else shade("9892b8", round(lit * 4) / 2)))
                if turn > 0.45 and turn < 0.62 and 0.8 < far < 0.9:  # des runes
                    color = "5d5878" if t is None else "e8b0ff"
            elif far > 0.655:
                color = "231928" if t is None else "f8e4ff"
            elif t is None:
                color = "2a2444" if (x + 2 * y) % 9 else "3d3856"
            else:
                turn = (angle / math.tau * 3 + far * 2.6 - t * 3) % 1
                color = "ffffff" if far < 0.08 else "f4dcff" if turn < 0.12 else "c078ff" if turn < 0.3 else "9040e8" if turn < 0.55 else "4a2ab0" if turn < 0.8 else "2a1a78"
            img.putpixel((x, y), full(color))
    star, points = ("ffd640" if t is not None else "7a7296"), []
    for k in range(10):
        r, a = (8.5 if k % 2 == 0 else 3.8), math.tau * k / 10 - math.pi / 2
        points.append((29.5 + r * math.cos(a), 8.5 + r * math.sin(a)))
    d.polygon(points, fill=full(star), outline=INK)
    if t is not None:
        for k in range(8):  # des etincelles s'en echappent
            part, side = (t + k / 8) % 1, 1 if k % 2 else -1
            at = (round(29.5 + side * (6 + 22 * part)), round(36 - 14 * math.sin(math.pi * part) + 9 * part + 3 * k - 10))
            d.rectangle([at[0], at[1], at[0] + (part < 0.5), at[1] + (part < 0.5)], fill=full("fff3c8"))
    return img

if __name__ == "__main__":
    save_trails("secret", [s[:2] for s in STOPS], BENDS)
    m = build()
    m.cast()
    land = sky()
    land.alpha_composite(m.render())
    land.convert("RGB").save("assets/map/secret.png", optimize=True)
    # Les etoiles sont derriere les iles.
    hidden = Image.fromarray(np.where((m.seen >= 0) | m.covered, 255, 0).astype("uint8"))
    nights = []
    for i in range(NIGHT_FRAMES):
        image = night(i / NIGHT_FRAMES)
        image.paste((0, 0, 0, 0), (0, 0), hidden)
        nights.append(image)
    sheet(nights, 4).save("assets/map/night.png", optimize=True)
    frames = [life(n, i / LIFE_FRAMES) for n in range(len(LIVES)) for i in range(LIFE_FRAMES)]
    sheet(frames, LIFE_FRAMES).save("assets/map/secret_life.png", optimize=True)
    gates = [portal()] + [portal(i / 8) for i in range(8)]
    strip = Image.new("RGBA", (62 * len(gates), 74))
    for i, image in enumerate(gates):
        strip.paste(image, (62 * i + 1, 1))
    strip.save("assets/portal.png")
    x, y, _ = STOPS[0]
    land.alpha_composite(portal(0.1), (x - 30, y - 64))
    land.crop((x - 76, y - 74, x + 76, y + 6)).resize((304, 160), Image.NEAREST).convert("RGB").save("assets/previews/portal.png")
    print("Carte secrete dans assets/map/")
