"""Dessine assets/bits.png (pip install pillow) : les particules des coups, des
ennemis battus, de la poussiere et des objets ramasses. Une ligne par particule,
dans l'ordre de `Bit` (src/bits.rs), en huit images de 32x32. Presque toutes
sont blanches et grises : le jeu leur donne la couleur de ce qui casse."""
import math
from PIL import Image, ImageDraw

N, FRAMES, BIG = 32, 8, 8
INK, WHITE = (35, 25, 40, 255), (255, 255, 255, 255)
LIGHT, MID, SHADE = WHITE, (226, 224, 234, 255), (164, 158, 184, 255)
YELLOW, ORANGE = (255, 224, 96, 255), (255, 150, 50, 255)

def shape(*polygons, holes=()):
    """Les pixels couverts par ces formes (centre en 0, 0)."""
    big = Image.new("L", (N * BIG, N * BIG))
    d = ImageDraw.Draw(big)
    for group, value in ((polygons, 255), (holes, 0)):
        for points in group:
            d.polygon([((x + N / 2) * BIG, (y + N / 2) * BIG) for x, y in points], value)
    small = big.resize((N, N), Image.BOX)
    return {(x, y) for y in range(N) for x in range(N) if small.getpixel((x, y)) > 110}

def disc(x, y, r, sides=28):
    return [(x + r * math.cos(math.tau * i / sides), y + r * math.sin(math.tau * i / sides)) for i in range(sides)]

def star(points, long, short, turn=0.0):
    return [((long, short)[i % 2] * math.sin(turn + math.pi * i / points), -(long, short)[i % 2] * math.cos(turn + math.pi * i / points))
            for i in range(2 * points)]

def turned(points, angle):
    c, s = math.cos(angle), math.sin(angle)
    return [(x * c - y * s, x * s + y * c) for x, y in points]

def lit(cells, edge=INK, colors=(LIGHT, MID, SHADE)):
    """La lumiere vient d'en haut a gauche ; `edge` : le contour, ou rien."""
    img = Image.new("RGBA", (N, N))
    for x, y in cells:
        up = (x - 1, y) not in cells or (x, y - 1) not in cells
        down = (x + 1, y) not in cells or (x, y + 1) not in cells
        img.putpixel((x, y), colors[2] if down and not up else colors[0] if up and not down else colors[1])
    if edge:
        for x, y in cells:
            for near in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)):
                if near not in cells and 0 <= near[0] < N and 0 <= near[1] < N:
                    img.putpixel(near, edge)
    return img

def ink(img, cells, color):
    for x, y in cells:
        if img.getpixel((x, y))[3]:
            img.putpixel((x, y), color)
    return img

def spinning(*polygons, detail=None, holes=(), round_=math.tau):
    """Il tourne sur lui-meme."""
    frames = []
    for i in range(FRAMES):
        turn = lambda points: turned(points, round_ * i / FRAMES)
        img = lit(shape(*map(turn, polygons), holes=[turn(hole) for hole in holes]))
        if detail:
            ink(img, shape(turn(detail)), SHADE)
        frames.append(img)
    return frames

def impact():
    """L'eclair du coup, puis un anneau qui s'ouvre et se brise."""
    frames = []
    flash = [(5, 3), (15, 5), (15, 3)]
    for i, (long, short) in enumerate(flash):
        img = Image.new("RGBA", (N, N))
        for color, extra in ((ORANGE, 0), (YELLOW, -1.5), (WHITE, -4)):
            for x, y in shape(star(8, max(1, long + extra), max(1, short + extra / 2), 0.2 * i)):
                img.putpixel((x, y), color)
        frames.append(img)
    for i, (r, thick) in enumerate(((11, 3.5), (13, 2.6), (14.3, 2), (15, 1.5), (15.4, 1.2))):
        img = Image.new("RGBA", (N, N))
        for x, y in shape(disc(0, 0, r), holes=[disc(0, 0, r - thick)]):
            angle = math.atan2(y + 0.5 - N / 2, x + 0.5 - N / 2)
            # Des trous de plus en plus grands.
            if math.cos(8 * angle + 0.6) > 1.0 - 0.42 * i:
                continue
            img.putpixel((x, y), (WHITE, WHITE, YELLOW, YELLOW, ORANGE)[i])
        frames.append(img)
    return frames

def cloud():
    """Un gros nuage, qui se separe en petits et s'efface."""
    frames = []
    size = (5.5, 7, 7, 6.2, 5.2, 4, 2.7, 1.4)
    for i, r in enumerate(size):
        far = 2 + 9 * (1 - (1 - i / 7) ** 2)
        balls = [disc(far * math.cos(math.tau * k / 6 + 0.4), 0.85 * far * math.sin(math.tau * k / 6 + 0.4) - 0.3 * i, min(r * (1.0, 0.8, 0.92)[k % 3], 15.5 - far))
                 for k in range(6)]
        if i < 3:
            balls.append(disc(0, 0, r + 1))
        frames.append(lit(shape(*balls), edge=None))
    return frames

def dust():
    frames = []
    for i, r in enumerate((3, 4.2, 4.6, 4.4, 3.8, 3, 2.1, 1.2)):
        # Il se creuse en s'en allant.
        hole = [disc(1.4, 1.2, r * (i - 3) / 6)] if i > 3 else []
        frames.append(lit(shape(disc(0, 0, r), disc(-0.6 * r, 0.4 * r, 0.6 * r), holes=hole), edge=None))
    return frames

def goo():
    """Une goutte epaisse, qui se tord puis s'amincit."""
    frames = []
    for i, r in enumerate((2.6, 3.3, 3.2, 3, 2.8, 2.4, 1.9, 1.3)):
        wide = 1 + 0.18 * math.sin(i * 1.8)
        body = [(x * wide, y / wide) for x, y in disc(0, 0, r)]
        img = lit(shape(body))
        if r > 2:
            ink(img, {(N // 2 - 2, N // 2 - 2), (N // 2 - 1, N // 2 - 2), (N // 2 - 2, N // 2 - 1)}, WHITE)
        frames.append(img)
    return frames

def bubble():
    frames = []
    for i, r in enumerate((2.6, 3.4, 4.2, 4.8, 5.2, 5.4, 5.6)):
        cells = shape(disc(0, 0, r))
        img = Image.new("RGBA", (N, N))
        for x, y in cells:
            border = any(near not in cells for near in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)))
            img.putpixel((x, y), (LIGHT if x + y < N else MID) if border else (255, 255, 255, 46))
        side = round(r * 0.45)
        img.putpixel((N // 2 - side - 1, N // 2 - side), WHITE)
        img.putpixel((N // 2 - side, N // 2 - side - 1), WHITE)
        frames.append(img)
    pop = Image.new("RGBA", (N, N))
    for k in range(8):
        a = math.tau * k / 8
        for r in (6, 7):
            pop.putpixel((round(15.5 + r * math.cos(a)), round(15.5 + r * math.sin(a))), WHITE)
    return frames + [pop]

def flame():
    frames = []
    for i, r in enumerate((3.4, 4.6, 5, 4.6, 4, 3.2, 2.3, 1.4)):
        lean = 1.6 * math.sin(i * 1.7)
        tip = [(-r * 0.85, 0), (lean, -2.6 * r), (r * 0.85, 0)]
        outer = shape(disc(0, 1, r), tip)
        img = Image.new("RGBA", (N, N))
        for x, y in outer:
            img.putpixel((x, y), SHADE)
        for x, y in shape(disc(0, 1.4, r * 0.72), [(-r * 0.55, 1), (lean * 0.6, -1.6 * r), (r * 0.55, 1)]):
            img.putpixel((x, y), MID)
        for x, y in shape(disc(0, 2, r * 0.42)):
            img.putpixel((x, y), WHITE)
        frames.append(img)
    return frames

def twinkle():
    frames = []
    for i, long in enumerate((2, 4.5, 7, 8, 6.5, 5, 3.2, 1.6)):
        cells = shape(star(4, long, max(0.9, long * 0.24)), disc(0, 0, max(0.8, long * 0.24)))
        frames.append(lit(cells, edge=None, colors=(WHITE, WHITE, MID)))
    return frames

def breath(size=1.0):
    """De la buee : elle s'etale, se dechire et disparait."""
    frames = []
    for i, r in enumerate((1.4, 2.2, 2.9, 3.3, 3.4, 3.1, 2.5, 1.7)):
        r, far = r * size, 0.75 * i * size  # ses trois volutes s'ecartent
        cells = shape(disc(0.6 * far, -0.3 * far, r), disc(-0.8 * far, 0.25 * far, 0.75 * r), disc(1.6 * far, 0.35 * far, 0.55 * r))
        img = lit(cells, edge=None, colors=(WHITE, (244, 250, 255, 255), (206, 228, 246, 255)))
        img.putalpha(img.getchannel("A").point(lambda a: round(a * (0.9, 0.9, 0.85, 0.75, 0.62, 0.48, 0.34, 0.2)[i])))
        frames.append(img)
    return frames

HEART = [".kk.kk.", "krrkrrk", "krwrrrk", "krrrrrk", ".krrrk.", "..krk..", "...k..."]
SMALL_HEART = [".k.k.", "krkrk", "krrrk", ".krk.", "..k.."]
BIG_HEART = [".kkk.kkk.", "krrrkrrrk", "krwwrrrrk", "krwrrrrrk", "krrrrrrDk", ".krrrrDk.", "..krrDk..", "...kDk...", "....k...."]

def heart():
    """Il eclot, bat une fois, puis rapetisse."""
    colors = {"k": INK, "r": (255, 92, 122, 255), "w": (255, 214, 222, 255), "D": (214, 52, 96, 255)}
    frames = []
    for rows in (SMALL_HEART, BIG_HEART, BIG_HEART, HEART, BIG_HEART, BIG_HEART, HEART, SMALL_HEART):
        img = Image.new("RGBA", (N, N))
        left, top = (N - len(rows[0])) // 2, (N - len(rows)) // 2
        for y, row in enumerate(rows):
            for x, c in enumerate(row):
                if c != ".":
                    img.putpixel((left + x, top + y), colors[c])
        frames.append(img)
    return frames

DROP = ["...k...", "..kwk..", "..kbk..", ".kwbbk.", ".kwbbk.", "kwbbbDk", "kwbbbDk", "kbbbDDk", ".kbDDk.", "..kkk.."]
SMALL_DROP = ["..k..", ".kwk.", ".kbk.", "kwbDk", "kbbDk", ".kkk."]

def sweat():
    """Une goutte de sueur : elle perle, tombe, puis rapetisse."""
    colors = {"k": INK, "w": WHITE, "b": (112, 200, 255, 255), "D": (58, 134, 224, 255)}
    frames = []
    for rows in (SMALL_DROP, DROP, DROP, DROP, DROP, DROP, SMALL_DROP, SMALL_DROP):
        img = Image.new("RGBA", (N, N))
        left, top = (N - len(rows[0])) // 2, (N - len(rows)) // 2
        for y, row in enumerate(rows):
            for x, c in enumerate(row):
                if c != ".":
                    img.putpixel((left + x, top + y), colors[c])
        frames.append(img)
    return frames

def drawn(rows, colors, shift=(0, 0)):
    """Une image ecrite lettre par lettre, au milieu de sa case."""
    img = Image.new("RGBA", (N, N))
    left, top = (N - len(rows[0])) // 2 + shift[0], (N - len(rows)) // 2 + shift[1]
    for y, row in enumerate(rows):
        for x, c in enumerate(row):
            if c != ".":
                img.putpixel((left + x, top + y), colors[c])
    return img

BIG_Z = ["kkkkkkk", "kwwwwwk", "kkkkwwk", ".kkwwk.", "kkwwkk.", "kwwkkkk", "kwwwwwk", "kkkkkkk"]
SMALL_Z = ["kkkkkk", "kwwwwk", "kkkwwk", "kwwkkk", "kwwwwk", "kkkkkk"]

def snooze():
    """Un "Z" qui grandit en se balancant, puis s'en va."""
    colors = {"k": INK, "w": (206, 226, 255, 255)}
    sways = (0, 1, 1, 0, -1, -1, 0, 1)
    return [drawn(SMALL_Z if i in (0, 1, 7) else BIG_Z, colors, (sway, 0)) for i, sway in enumerate(sways)]

CROSS = ["..kk.kk..", ".krk.krk.", "krrk.krrk", "kkkk.kkkk", ".........", "kkkk.kkkk", "krrk.krrk", ".krk.krk.", "..kk.kk.."]
SMALL_CROSS = [".kk.kk.", "krk.krk", "kkk.kkk", ".......", "kkk.kkk", "krk.krk", ".kk.kk."]

def grumble():
    """La marque de la colere : elle bat deux fois."""
    colors = {"k": INK, "r": (255, 74, 74, 255)}
    return [drawn(rows, colors) for rows in (SMALL_CROSS, CROSS, CROSS, SMALL_CROSS, CROSS, CROSS, SMALL_CROSS, SMALL_CROSS)]

NOTE = ["...kkk..", "...kwkk.", "...kwwkk", "...kwkwk", "...kwkkk", ".kkkwk..", "kkwwwk..", "kwwwwk..", "kkwwkk..", ".kkkk..."]
NOTES = [".kkkkkkkkk", ".kwwwwwwwk", ".kwkkkkkwk", ".kwk...kwk", ".kwk...kwk", "kkwk.kkkwk", "kwwk.kwwwk", "kwwk.kwwkk", "kkkk.kkkk."]

def note(rows):
    """Une note de musique, qui se balance en montant. Le jeu lui donne sa couleur."""
    return [drawn(rows, {"k": INK, "w": WHITE}, (sway, 0)) for sway in (0, 1, 1, 0, -1, -1, 0, 1)]

def ball():
    """Un ballon rouge et blanc, qui tourne."""
    frames = []
    for i in range(FRAMES):
        img = Image.new("RGBA", (N, N))
        cells = shape(disc(0, 0, 4.6))
        for x, y in cells:
            dx, dy = x + 0.5 - N / 2, y + 0.5 - N / 2
            part = int(((math.atan2(dy, dx) / math.tau - i / FRAMES) % 1) * 4)
            shade = dx + dy > 3.4
            red, white = ((206, 44, 66, 255), (198, 200, 222, 255)) if shade else ((244, 72, 84, 255), WHITE)
            img.putpixel((x, y), red if part % 2 else white)
            for near in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)):
                if near not in cells:
                    img.putpixel(near, INK)
        frames.append(img)
    return frames

ovale = lambda w, h: [(w * math.cos(math.tau * i / 20) * (1 - 0.35 * math.sin(math.tau * i / 20)), h * math.sin(math.tau * i / 20)) for i in range(20)]
bar = lambda w, h: [(-w, -h), (w, -h), (w, h), (-w, h)]
gear = [p for k in range(8) for p in ((r * math.cos(math.tau * (k + s) / 8), r * math.sin(math.tau * (k + s) / 8))
                                       for r, s in ((3.2, -0.28), (4.8, -0.2), (4.8, 0.2), (3.2, 0.28)))]

ROWS = [
    impact(),
    cloud(),
    dust(),
    goo(),
    spinning(ovale(2, 5), bar(0.6, 6.5), detail=bar(0.5, 5)),  # une plume
    spinning([(-1.2, 4), (-2, 1), (-1, -2), (2.6, -4.6), (1, -1), (1, 2), (0.2, 4)]),  # une meche de poils
    spinning([(0, -5), (2.6, -1.5), (2, 2.4), (0, 4.6), (-2, 2.4), (-2.6, -1.5)], detail=bar(0.5, 3.5)),  # une feuille
    spinning(gear, holes=[disc(0, 0, 1.4)], round_=math.tau / 4),
    spinning(bar(3.6, 1.7), [(-5, -3.4), (-2, -3.4), (-2, 3.4), (-5, 3.4)], bar(5.5, 1.5)),  # une vis
    spinning([(-0.8, -4.2), (2.8, -1), (1.8, 3.2), (-2.4, 2.2), (-2.8, -1.4)]),  # un eclat
    spinning([(-1.2, 3.6), (0, -5.6), (1.2, 3.6)]),  # un piquant
    spinning(bar(4, 1.3), disc(-4.5, -1.7, 2), disc(-4.5, 1.7, 2), disc(4.5, -1.7, 2), disc(4.5, 1.7, 2)),
    spinning(star(5, 5.6, 2.5), round_=math.tau / 5),
    bubble(),
    flame(),
    twinkle(),
    breath(),
    breath(0.65),
    heart(),
    sweat(),
    snooze(),
    grumble(),
    ball(),
    note(NOTE),
    note(NOTES),
]

if __name__ == "__main__":
    sheet = Image.new("RGBA", ((N + 2) * FRAMES, (N + 2) * len(ROWS)))
    for y, row in enumerate(ROWS):
        assert len(row) == FRAMES
        for x, frame in enumerate(row):
            sheet.paste(frame, ((N + 2) * x + 1, (N + 2) * y + 1))
    sheet.save("assets/bits.png")
    print(f"{len(ROWS)} particules dans assets/bits.png")
