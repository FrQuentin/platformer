"""Genere les vetements de la boutique (pip install pillow) :
- assets/outfits.png : 1 ligne par article, 1 image par pose du renard ;
- assets/outfit_icons.png : 1 icone par article.
Le meme ordre est utilise dans src/shop.rs. Les poses viennent de
generate_hero.py."""
import colorsys
import math
from PIL import Image
from generate_hero import COLORS, FIRST, POSES, SPARE, WIDTH, layout, lit, tone

W, H, TOP = WIDTH, 24, 8  # TOP : place au-dessus de la tete pour les chapeaux
SIDE = 4            # place de chaque cote du heros, pour les neuf queues
WIDE = W + 2 * SIDE
FRAMES = len(POSES)
LAYOUTS = [layout(i) for i in range(FRAMES)]

INK = (35, 25, 40, 255)
def rgb(text):
    return tuple(int(text[i:i + 2], 16) for i in (0, 2, 4)) + (255,)

def shade(color, by):
    return tuple(max(0, min(255, int(c * by))) for c in color[:3]) + (255,)

# --- Chapeaux : la derniere ligne est posee sur le haut du front ---
HATS = [
    (["....kkkkkk......", "...krrrRrrk.....", "..krrrrRrrrk....", "..krrrrRrrrkkkk.",
      "..kRRRRRRRRRRRRk", "...kkkkkkkkkkkk."],
     {"r": rgb("dc323c"), "R": rgb("a02030")}),  # casquette
    ([".kkk............", "kwwwkkkkk.......", "kwwwkrrrrkk.....", ".kkkkrrrrrrk....",
      "...krrrrrrrRk...", "..kwwwwwwwwwwk..", "..kwwwwwwwwwwk..", "...kkkkkkkkkk..."],
     {"r": rgb("dc323c"), "R": rgb("a02030"), "w": rgb("fff8e8")}),  # Noel
    (["...kkkkkkkk.....", "...kbBBBBBk.....", "...kbBBBBBk.....", "...kbBBBBBk.....",
      "...krrrrrrk.....", ".kkkbBBBBBkkk...", ".kbbBBBBBBBBk...", "..kkkkkkkkkk...."],
     {"b": rgb("6a6488"), "B": rgb("453f5e"), "r": rgb("dc323c")}),  # haut-de-forme
    ([".....kk.........", "....kpPk........", "....kppPk.......", "...kpyppPk......",
      "...kppppPk......", "..kpppyppPk.....", "..kyyyyyyyk.....", ".kkpppppppPkkk..",
      "kppppppppppPPPk.", ".kkkkkkkkkkkkk.."],
     {"p": rgb("7d4bc8"), "P": rgb("56309a"), "y": rgb("ffcd28")}),  # sorcier
    (["..k...kk...k....", ".kyk.kyyk.kyk...", ".kyykyyyykyyk...", ".kyyyyyyyyyyk...",
      ".kyryybbyyryk...", ".kYYYYYYYYYYk...", "..kkkkkkkkkk...."],
     {"y": rgb("ffcd28"), "Y": rgb("c88c14"), "r": rgb("dc323c"), "b": rgb("46a0f0")}),  # couronne
    ([".....kkkkk......", "...kkBBwBBkk....", "..kBBBwwwBBBk...", ".kBBBBkwkBBBBk..",
      "kBBBBBwwwBBBBBk.", "kyyyyyyyyyyyyyk.", ".kkkkkkkkkkkkk.."],
     {"B": rgb("3a3650"), "w": rgb("fff8e8"), "y": rgb("ffcd28")}),  # pirate
    (["kk..........kk..", "kwk........kwk..", "kwwk.kkkk.kwwk..", ".kwwkssSskwwk...",
      "..kkssssSSkk....", "..kssssssSSk....", "..kyySyySyyk....", "...kkkkkkkk....."],
     {"w": rgb("fff8e8"), "s": rgb("b4bed2"), "S": rgb("8089a5"), "y": rgb("c88c14")}),  # viking
    (["......c.........", "..c...cc...c....", "..cc.cbbc.cc....", ".cbc.cbbc.cbc...",
      ".cbbcbwwbcbbc...", ".cbwbbwwbbwbc...", "..bwwbwwbwwb....", "..BBBBBBBBBB...."],
     {"c": rgb("2878f0"), "b": rgb("5ac8ff"), "w": rgb("f0ffff"), "B": rgb("1e46b4")}),  # feu bleu
]
HAT_BOTTOM = 5  # ligne du front, tete haute

def each(letters):
    """Pour chaque pose, les pixels (x, y, lettre) des parties demandees."""
    for rows, _, _ in LAYOUTS:
        yield [(x, y, c) for y, row in enumerate(rows) for x, c in enumerate(row) if c in letters]

def put_rows(img, rows, colors, x0, y0):
    for y, row in enumerate(rows):
        for x, c in enumerate(row):
            px, py = x + x0, y + y0
            if c != "." and 0 <= px < img.width and 0 <= py < img.height:
                img.putpixel((px, py), INK if c == "k" else colors[c])

def hat(rows, colors):
    frames = []
    for _, (dx, dy, turned), _ in LAYOUTS:
        img = Image.new("RGBA", (W, H))
        # Il suit la tete quand elle se retourne.
        shown = [row.ljust(16, ".")[::-1] for row in rows] if turned else rows
        put_rows(img, shown, colors, SPARE + dx - turned, TOP + HAT_BOTTOM + dy - len(rows) + 1)
        frames.append(img)
    return frames

# --- Manteaux : (couleur, devant, cape) ---
COATS = [
    (rgb("3c78dc"), rgb("9cc4ff"), None),               # gilet
    (rgb("ffcd28"), rgb("c88c14"), None),               # impermeable
    (rgb("dc323c"), rgb("fff8e8"), None),               # Noel
    (rgb("453f5e"), rgb("ffcd28"), rgb("7d4bc8")),      # cape
    (rgb("b4bed2"), rgb("ffffff"), None),               # armure
    (rgb("2d2a3e"), rgb("dc323c"), None),               # ninja
    (rgb("2d2a3e"), rgb("fff8e8"), rgb("b01428")),      # vampire
    (None, None, rgb("fff8e8")),                        # neuf queues
]

# La cape flotte plus ou moins haut selon la pose.
CAPE_LIFT = {FIRST[name] + i: lift for name, lifts in {
    "course": [1, 2, 2, 1, 1, 2, 2, 1], "saut": [1, 3], "sommet": [3, 3], "chute": [4, 3],
    "atterrissage": [0, 1], "derapage": [2, 1], "nage": [2, 3, 2, 1], "brule": [3, 2, 2, 3],
    "touche": [3, 2], "victoire": [0, 1, 1, 2], "dash": [2, 3], "boule": [2], "pique": [4, 3],
}.items() for i, lift in enumerate(lifts)}

def fan(color, cx, cy, step):
    """Neuf queues en eventail derriere lui, le bout en feu bleu."""
    img = Image.new("RGBA", (WIDE, H))
    for x in range(WIDE):
        for y in range(H):
            dx, dy = x + 0.5 - cx, cy - y - 0.5
            r, angle = math.hypot(dx, dy), math.degrees(math.atan2(dy, dx)) % 360
            place = (angle - 62) / 15  # 9 queues, de 62 a 197 degres
            if not 0 <= place < 9:
                continue
            tail, across = int(place), abs(place % 1 - 0.5) * 2
            length = 12.8 + (0.8 if (tail + step) % 2 else 0) - 3.2 * across ** 2
            if r > length:
                continue
            tone = 1 if tail % 2 else 0.84
            tip = rgb("5ac8ff") if tail % 2 else rgb("3296f0")
            img.putpixel((x, y), tip if r > length - 3 else shade(color, tone))
    full = {(x, y) for x in range(WIDE) for y in range(H) if img.getpixel((x, y))[3]}
    for x, y in full:
        for px, py in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)):
            if (px, py) not in full and 0 <= px < WIDE and 0 <= py < H:
                img.putpixel((px, py), INK)
    return img

def tails(color):
    frames = []
    for i, (rows, _, own) in enumerate(LAYOUTS):
        scarf = min(y for y, row in enumerate(rows) if "ttt" in row)
        img = fan(color, SIDE + SPARE + 5, TOP + scarf + 3, i)
        for y, row in enumerate(rows):
            for x, c in enumerate(row):
                # Il est devant, mais elles cachent sa queue de tous les jours.
                if c != "." and (x, y) not in own:
                    img.putpixel((x + SIDE, y + TOP), (0, 0, 0, 0))
        frames.append(img)
    return frames

def coat(main, front, cape):
    if not main:
        return tails(cape)
    frames = []
    for i, pixels in enumerate(each("bBv")):
        img = Image.new("RGBA", (W, H))
        for x, y, part in pixels:
            color = {"v": front, "b": main, "B": shade(main, 0.75)}[part]
            level = tone(LAYOUTS[i][0], x, y)
            img.putpixel((x, y + TOP), lit(color, max(level, 0) if part == "B" else level))
        if cape:
            lift = CAPE_LIFT.get(i, 0)
            rows = ["...ccc", "..cccc", ".cccc.", "ccccC.", "cccC..", "CCC..."]
            if lift == 0:
                rows = ["..kccc", ".kcccc", ".kccC.", ".kccC.", ".kcCC.", "..kkk."]
            scarf = min(y for y, row in enumerate(LAYOUTS[i][0]) if "ttt" in row)
            put_rows(img, rows, {"c": cape, "C": shade(cape, 0.7)}, SPARE,
                     TOP + scarf - max(lift - 1, 0))
        frames.append(img)
    return frames

# --- Bottes ---
BOOTS = [rgb("dc323c"), rgb("50b45a"), rgb("96562d"), rgb("e6f0ff"), rgb("ffb400"),
         (rgb("f0f4ff"), rgb("28c8f0")), (rgb("ff9628"), rgb("dc281e")), None]

def boot(color, x):
    """La couleur du dessus et celle de la semelle."""
    if color is None:
        return rainbow(x * 1.3), rainbow(x * 1.3 + 3)
    return color if isinstance(color[0], tuple) else (color, shade(color, 0.6))

def boots(color):
    frames = []
    for pixels in each("DK"):
        img = Image.new("RGBA", (W, H))
        feet = {(x, y) for x, y, _ in pixels}
        for x, y in feet:
            img.putpixel((x, y + TOP), boot(color, x - SPARE)[(x, y + 1) not in feet])
        frames.append(img)
    return frames

# --- Echarpes ---
def rainbow(x):
    r, g, b = colorsys.hsv_to_rgb((x % 9) / 9, 0.75, 1.0)
    return (int(r * 255), int(g * 255), int(b * 255), 255)

SCARVES = [lambda x: rgb("dc323c"), lambda x: rgb("5fc850"), lambda x: rgb("ff8cc8"),
           lambda x: rgb("fff8e8") if x % 4 < 2 else rgb("dc323c"), rainbow,
           lambda x: rgb("ffe65a") if x % 3 == 0 else rgb("28328c"),
           lambda x: [rgb("ffe65a"), rgb("ff9628"), rgb("dc281e")][x // 2 % 3],
           lambda x: rgb("fff5b4") if x % 4 == 1 else rgb("ffbe14")]

def scarf(color):
    frames = []
    for i, pixels in enumerate(each("t")):
        img = Image.new("RGBA", (W, H))
        for x, y, _ in pixels:
            img.putpixel((x, y + TOP), lit(color(x - SPARE), tone(LAYOUTS[i][0], x, y)))
        frames.append(img)
    return frames

# --- Pelages : poil, ombre, partie claire, contour, yeux ---
FURS = [
    (rgb("dcebfa"), rgb("96b4d7"), rgb("ffffff"), INK, rgb("1e6ed2")),           # polaire
    (rgb("a83c1e"), rgb("46231e"), rgb("ffe6be"), INK, INK),                     # panda roux
    (rgb("ff96c8"), rgb("d2559b"), rgb("fff0fa"), INK, rgb("7d28a0")),           # bonbon
    (rgb("37324f"), rgb("231e32"), rgb("6e6491"), rgb("120e1c"), rgb("ff3c3c")), # ombre
    (rgb("3cb4ff"), rgb("1e5adc"), rgb("e6ffff"), rgb("142864"), rgb("ffffff")), # esprit
    (rgb("4b2828"), rgb("ff6414"), rgb("ffa01e"), rgb("1e0f0f"), rgb("ffe65a")), # lave
    (None, None, rgb("ffffff"), INK, INK),                                       # arc-en-ciel
    (rgb("ffc81e"), rgb("d28200"), rgb("fff5aa"), rgb("643200"), rgb("643200")), # or
]

def fur(main, dark, light, line, eyes):
    frames = []
    for rows, _, _ in LAYOUTS:
        img = Image.new("RGBA", (W, H))
        for y, row in enumerate(rows):
            for x, c in enumerate(row):
                if c in ".t":
                    continue  # l'echarpe reste celle du heros
                if c == "e":
                    color = eyes
                elif c in "gm":
                    color = COLORS[c]
                elif c in "kK":
                    color = line
                elif c in "wv":
                    color = light
                elif c == "p":  # la joue, un peu rose
                    color = tuple((3 * a + b) // 4 for a, b in zip(light, COLORS["p"]))
                elif main is None:
                    color = shade(rainbow((x - SPARE + y) * 0.6), 0.75 if c in "dD" else 1)
                else:
                    color = dark if c in "dD" else main
                if c in "odwbBv":
                    color = lit(color, tone(rows, x, y))
                img.putpixel((x, y + TOP), color)
        frames.append(img)
    return frames

# --- Icones ---
COAT_ICON = ["....kkk..kkk....", "...kmmmkkmmmk...", "..kmmmmffmmmmk..", ".kmmmmmffmmmmmk.",
             ".kmmkmmffmmkmmk.", ".kmmkmmffmmkmmk.", ".kmmkmmffmmkmmk.", ".kkkkmmffmmkkkk.",
             "...kmmmffmmmk...", "...kMMMffMMMk...", "...kkkkkkkkkk..."]
CAPE_ICON = ["....kkkkkkkk....", "...kfffffffk....", "...kccccccck....", "..kcccccccCk....",
             "..kcccccccCk....", ".kccccccccCCk...", ".kccccccccCCk...", ".kcccccccccCCk..",
             "kccccccccccCCk..", "kCCcccCCcccCCCk.", ".kkkkkkkkkkkkk.."]
BOOT_ICON = ["..kkkkk.........", "..kmmmk.........", "..kmmmk.........", "..kmmmk.........",
             "..kmmmmkkkk.....", "..kmmmmmmmmk....", "..kmmmmmmmmmk...", "..kMMMMMMMMMk...",
             "..kkkkkkkkkkk..."]
SCARF_ICON = ["..kkkkkkkkkkk...", ".ksssssssssssk..", ".ksssssssssssk..", "..kkkksssskkk...",
              ".....ksssk......", ".....kssssk.....", "......kssssk....", "......kssssk....",
              ".......k.k.k...."]

def icon(rows, colors, pick=None):
    img = Image.new("RGBA", (16, 16))
    top = (16 - len(rows)) // 2
    put_rows(img, rows, colors, 0, top)
    if pick:
        for y, row in enumerate(rows):
            for x, c in enumerate(row):
                if c == "s":
                    img.putpixel((x, y + top), pick(x))
    return img

articles = [(hat(*h), icon(*h)) for h in HATS]
for main, front, cape in COATS:
    if not main:
        image = fan(cape, 14.5, 16, 0).crop((0, 1, 16, 17))
    elif cape:
        image = icon(CAPE_ICON, {"c": cape, "C": shade(cape, 0.7), "f": front})
    else:
        image = icon(COAT_ICON, {"m": main, "M": shade(main, 0.75), "f": front})
    articles.append((coat(main, front, cape), image))
for color in BOOTS:
    top, sole = boot(color, 0)
    image = icon(BOOT_ICON, {"m": top, "M": sole})
    if color is None:
        image = icon([row.replace("m", "s").replace("M", "s") for row in BOOT_ICON], {"s": INK}, rainbow)
    articles.append((boots(color), image))
for color in SCARVES:
    articles.append((scarf(color), icon(SCARF_ICON, {"s": INK}, color)))
for colors in FURS:
    frames = fur(*colors)
    image = Image.new("RGBA", (16, 16))  # sa tete, avec l'echarpe
    put_rows(image, ["..tttttttttk...."], {"t": COLORS["t"]}, 0, 12)
    image.alpha_composite(frames[0].crop((SPARE, TOP, SPARE + 16, TOP + 9)), (0, 3))
    articles.append((frames, image))

# --- La tenue du roi des renards, d'un seul tenant : la recompense des 45
# grosses pieces ---
CROWN = (["......kk........", "..k..krrk..k....", ".kyk.krrk.kyk...", ".kyykkyykkyyk...",
          ".kyyyyyyyyyyk...", ".kyryybbyyryk...", ".kYYYYYYYYYYk...", "kwwKwwwKwwwKwk..",
          ".kkkkkkkkkkkk..."],
         {"y": rgb("ffcd28"), "Y": rgb("c88c14"), "r": rgb("dc323c"), "b": rgb("46a0f0"),
          "w": rgb("fff8e8"), "K": INK})

def sparkle(img, i, light, color):
    """Des eclats autour de lui, qui changent a chaque image."""
    for x, y in [[(3, 12), (27, 5)], [(5, 6), (28, 14)], [(2, 17), (26, 9)]][i % 3]:
        img.putpixel((x, y), light)
        for px, py in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)):
            img.putpixel((px, py), color)

def royal():
    parts = [coat(rgb("ffcd28"), rgb("fff8e8"), rgb("c8143c")),
             boots((rgb("dc323c"), rgb("ffcd28"))),
             scarf(lambda x: INK if x % 4 == 1 else rgb("fff8e8")),  # hermine
             hat(*CROWN)]
    frames = []
    for i, layers in enumerate(zip(*parts)):
        img = Image.new("RGBA", (WIDE, H))
        for layer in layers:
            img.alpha_composite(layer, (SIDE, 0))
        sparkle(img, i, rgb("fffbe0"), rgb("ffcd28"))
        frames.append(img)
    return frames

articles.append((royal(), icon(*CROWN)))

# --- Le gardien des etoiles : la recompense du monde secret. Une armure d'or,
# un casque aile et une cape de nuit. Toujours apres celle du roi ---
WINGED = (["......kk......", "k....kyyk....k", "kk..kyyyyk..kk", "kwkkyyyyyykkwk",
           "kwwkyybbyykwwk", ".kwkyybbyykwk.", "..kYYYYYYYYk..", ".kYYYYYYYYYYk."],
          {"y": rgb("ffcd28"), "Y": rgb("d28c14"), "w": rgb("ffffff"), "b": rgb("5ac8ff")})
NIGHT, STAR = rgb("3a3aa0"), rgb("ffe65a")

def guardian():
    parts = [coat(rgb("ffb91e"), rgb("fff0a0"), NIGHT), boots((rgb("ffcd28"), rgb("c87814"))),
             scarf(lambda x: rgb("a0e6ff") if x % 4 == 1 else rgb("46a0f0")), hat(*WINGED)]
    frames = []
    for i, layers in enumerate(zip(*parts)):
        cloak = layers[0]  # des etoiles cousues sur la cape
        for x in range(W):
            for y in range(H):
                if cloak.getpixel((x, y)) == NIGHT and (x * 2 + y * 3) % 7 == 0:
                    cloak.putpixel((x, y), STAR)
        img = Image.new("RGBA", (WIDE, H))
        for layer in layers:
            img.alpha_composite(layer, (SIDE, 0))
        sparkle(img, i, rgb("ffffff"), rgb("5ac8ff"))
        frames.append(img)
    return frames

articles.append((guardian(), icon(*WINGED)))

# Marge transparente d'un pixel autour de chaque case.
outfits = Image.new("RGBA", ((WIDE + 2) * FRAMES, (H + 2) * len(articles)))
icons = Image.new("RGBA", (18 * len(articles), 18))
for row, (frames, image) in enumerate(articles):
    for i, frame in enumerate(frames):
        side = (WIDE - frame.width) // 2
        outfits.paste(frame, ((WIDE + 2) * i + 1 + side, (H + 2) * row + 1))
    icons.paste(image, (18 * row + 1, 1))
if __name__ == "__main__":  # generate_wolf_outfits.py ne prend que les couleurs
    outfits.save("assets/outfits.png")
    icons.save("assets/outfit_icons.png")
