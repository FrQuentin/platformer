"""Genere les pieges et les bonus des niveaux 4 et suivants (pip install pillow)."""
import math
import os
import random
from PIL import Image, ImageDraw

os.makedirs("assets", exist_ok=True)
INK = (35, 25, 40, 255)

def rgb(text):
    return tuple(int(text[i:i + 2], 16) for i in (0, 2, 4)) + (255,)

def mix(a, b, t):
    return tuple(round(p + (q - p) * t) for p, q in zip(a[:3], b[:3])) + (255,)

# Les decors, les palmiers et les mats sont dessines par generate_background.py.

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

# Le sol est dessine par generate_grounds.py.

# ---------------------------------------------------------------- Objets
# Les blocs et les plateformes sont dessines par generate_blocks.py.
SAW_FRAMES = 8
def saw(frame):
    """Une lame de 20x20. Elle tourne d'un quart de tour en huit images, ses
    dents en avant ; la lumiere, elle, reste en haut a gauche."""
    img = Image.new("RGBA", (20, 20))
    turn = frame / SAW_FRAMES * math.pi / 2
    steel = [rgb(c) for c in ("6b7594", "929cb8", "bcc5d9", "e6ecf7")]
    for y in range(20):
        for x in range(20):
            dx, dy = x - 9.5, y - 9.5
            far, angle = math.hypot(dx, dy), math.atan2(dy, dx) - turn
            tooth = angle / (math.pi / 4) % 1  # huit dents en crochet
            edge = 6.1 + 2.9 * tooth ** 1.5
            if far > edge:
                continue
            light = -(dx + dy) / max(far, 1) / 1.42  # de -1 a 1
            if far > 6.1:
                color = steel[3] if light > -0.3 else steel[2]
            elif far > 5.2:
                color = steel[0]  # la gorge, au pied des dents
            else:
                color = steel[2 if light > 0.5 else 1 if light > -0.5 else 0]
                # Deux reflets opposes, comme sur du metal brosse.
                if abs(math.sin(math.atan2(dy, dx) + math.pi / 4)) > 0.93:
                    color = steel[3]
            img.putpixel((x, y), color)
    d = ImageDraw.Draw(img)
    d.ellipse([6, 6, 13, 13], fill=rgb("dc323c"), outline=INK)
    d.arc([7, 7, 12, 12], 170, 280, fill=rgb("ff8c82"))
    d.arc([7, 7, 12, 12], 0, 90, fill=rgb("8c1e32"))
    for side in (-1, 1):  # la vis du milieu tourne avec elle
        d.point((round(9.5 + side * 1.3 * math.cos(turn * 2)), round(9.5 + side * 1.3 * math.sin(turn * 2))), fill=rgb("fff8e8"))
    d.rectangle([9, 9, 10, 10], fill=INK)
    out = Image.new("RGBA", (22, 22))
    for dx, dy in ((0, 1), (2, 1), (1, 0), (1, 2)):
        shadow = Image.new("RGBA", (20, 20), INK)
        out.paste(shadow, (dx, dy), img.getchannel("A"))
    out.alpha_composite(img, (1, 1))
    return out

def pixels(rows, colors):
    img, d = blank()
    top, left = (16 - len(rows)) // 2, (16 - len(rows[0])) // 2
    for y, row in enumerate(rows):
        for x, c in enumerate(row):
            if c != ".":
                img.putpixel((x + left, y + top), rgb(colors[c]))
    return img

# La flamme qui recharge le dash : bleue, pour ne pas la confondre avec
# les boules de feu (la premiere image est aussi dans generate_ui.py).
# Les pieges et les objets sont dessines par generate_traps.py.

# La scie : voir `SAW_SIZE` dans src/art.rs.
sheet = Image.new("RGBA", (24 * SAW_FRAMES, 24))
for i in range(SAW_FRAMES):
    sheet.paste(saw(i), (24 * i + 1, 1))
sheet.save("assets/saw.png")
def particle(rows):
    """Un flocon, une bulle... au milieu d'une image de 8x8."""
    img = Image.new("RGBA", (8, 8))
    left, top = (8 - len(rows[0])) // 2, (8 - len(rows)) // 2
    colors = {"W": rgb("ffffff"), "B": rgb("a8e4ff"), "b": rgb("6cc0ec"),
              "Y": rgb("ffe08a"), "O": rgb("ff9a3c"), "R": rgb("e0482a"),
              "S": rgb("fff0c0"), "s": rgb("b07a3c"),
              "G": rgb("b4e04a"), "g": rgb("5c9a2c"), "A": rgb("ffb43c"), "a": rgb("d8702a"),
              "w": rgb("c8d2e6"), "P": rgb("ff8cb4"), "p": rgb("dc5a8c"),
              # Une trainee qui s'efface.
              **{str(i): (255, 255, 255, 28 * i) for i in range(1, 9)}}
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
    # Un grain, un eclat, une graine de pissenlit, une plume, un petale, un
    # vermicelle, un pixel, une trainee, une goutte.
    particle(["W"]),
    particle(["W5", "55"]),
    particle([".4.", "4W4", ".4."]),
    particle(["..4..", "..W..", "4WWW4", "..W..", "..4.."]),
    particle(["W.W.W", ".WWW.", "..w..", "..s.."]),
    particle(["W..W..W", ".W.W.W.", "..WWW..", "...w...", "...w...", "...s..."]),
    particle(["...WW", ".WWWw", "WWWw.", "sw..."]),
    particle([".....WW", "...WWWw", "..WWWWw", ".WWWww.", "WWww...", "s......"]),
    particle(["PP.", "PPp", ".pp"]),
    particle([".PP..", "PPPP.", "PPPPp", ".PPpp", "..pp."]),
    particle(["WWw"]),
    particle(["WWWW", "wwww"]),
    particle(["WW", "WW"]),
    particle(["WWWW", "W..W", "W..W", "WWWW"]),
    particle(["W8765432"]),
    particle(["WW765432", "WW765432"]),
    particle([".W", "W5"]),
    particle(["..WW", ".WW6", "WW6."]),
]
sheet = Image.new("RGBA", (10 * len(particles), 10))
for i, frame in enumerate(particles):
    sheet.paste(frame, (10 * i + 1, 1))
sheet.save("assets/particles.png")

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

def pipe(part, colors, world):
    """Un quart de tuyau : haut puis corps, moitie gauche puis droite. Le corps
    se repete ; chaque monde a son detail."""
    light, middle, dark = map(rgb, colors)
    img = Image.new("RGBA", (32, 16))
    def tube(x0, x1, y0, y1):
        """Un cylindre : la lumiere vient de gauche."""
        for x in range(x0, x1 + 1):
            t = (x - x0) / (x1 - x0)
            for y in range(y0, y1 + 1):
                if x in (x0, x1):
                    color = INK
                elif t < 0.1:
                    color = mix(middle, dark, 0.35)
                elif t < 0.17 or 0.32 < t < 0.38 and (x + y) % 2:
                    color = mix(middle, light, 0.45)
                elif t < 0.32:
                    color = light if t > 0.19 else mix(middle, light, 0.75)
                elif t < 0.62:
                    color = middle
                elif t < 0.7:
                    color = mix(middle, dark, 0.45) if (x + y) % 2 else middle
                elif t < 0.84:
                    color = mix(middle, dark, 0.55)
                elif t < 0.93:
                    color = dark
                else:
                    color = mix(dark, middle, 0.4)  # un reflet du sol
                img.putpixel((x, y), color)
    def tint(x, y, color, part=1.0):
        if 0 <= y < 16 and img.getpixel((x, y))[3]:
            img.putpixel((x, y), mix(img.getpixel((x, y)), color, part))
    top = part < 2
    tube(2, 29, 0, 15)
    shine = lambda x: light if x < 12 else middle
    for y in range(16):
        for x in range(3, 29):
            if world in ("factory", "space") and y == 12:
                tint(x, y, INK, 0.45)
            elif world in ("factory", "space") and y == 13:
                tint(x, y, light, 0.4)
            elif world == "candy" and (x + y) % 16 < 6:
                tint(x, y, (255, 255, 255, 255), 0.7)
            elif world in ("cave", "castle") and (y in (7, 15) or (x + (y // 8) * 7) % 14 == 9):
                tint(x, y, INK, 0.4)
            elif world == "island" and y in (13, 14):  # des noeuds de bambou
                tint(x, y, light if y == 13 else INK, 0.5)
            elif world == "neon" and y in (4, 12) and x % 4 != 0:
                tint(x, y, (255, 60, 152, 255), 0.75)
            elif world == "pirate" and y in (10, 13):
                tint(x, y, INK, 0.4)
            elif world == "desert" and y == 10 + abs(x % 6 - 3):  # une frise
                tint(x, y, INK, 0.35)
            elif world == "ocean" and (x * 5 + y * 3) % 23 == 0:
                tint(x, y, light, 0.8)
            elif world == "clouds" and y % 8 == 4 and x % 8 in (3, 4):
                tint(x, y, (255, 255, 255, 255), 0.6)
            elif world == "haunted" and x == 21 + [0, 1, 2, 1, 0, -1, -1, 0][y % 8]:  # une liane
                tint(x, y, rgb("6a8a5c"))
            elif world == "meadow" and y == 14 and 20 <= x <= 24:
                tint(x, y, light, 0.3)
    if top:
        # L'ombre du bord, puis le bord lui-meme.
        for x in range(3, 29):
            tint(x, 8, INK, 0.45)
            tint(x, 9, INK, 0.2)
        img.paste((0, 0, 0, 0), (0, 0, 32, 8))
        tube(0, 31, 0, 7)
        for x in range(32):
            img.putpixel((x, 7), INK)
            img.putpixel((x, 0), INK)
        for x in range(1, 31):
            tint(x, 1, (255, 255, 255, 255), 0.45)
            tint(x, 6, INK, 0.3)
        for corner in ((0, 0), (31, 0), (0, 7), (31, 7)):
            img.putpixel(corner, (0, 0, 0, 0))
        if world in ("factory", "space", "neon", "pirate"):
            for x in (4, 15, 27):
                tint(x, 4, INK, 0.6)
                tint(x, 3, (255, 255, 255, 255), 0.6)
        if world in ("ice", "candy"):  # de la neige, ou du glacage
            for x in range(1, 31):
                for y in range(1, 3 + [0, 1, 2, 2, 1, 0, 0, 1][x % 8]):
                    img.putpixel((x, y), rgb("ffffff" if y < 3 else "dcecff" if world == "ice" else "ffe4f0"))
        if world == "haunted":
            for x in range(1, 31):
                for y in range(1, 2 + [1, 0, 2, 1, 0, 1, 3, 0][x % 8]):
                    img.putpixel((x, y), rgb("6a8a5c" if y > 1 else "a4c088"))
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

garden("pipes", [[pipe(part, pipes, world) for part in range(4)] for world, (pipes, _) in GARDENS.items()], joined=True)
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

print("Dimensions generees dans assets/")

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

