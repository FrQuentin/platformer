"""Dessine les mini images de l'ecran des niveaux (pip install pillow) :
assets/previews/N.png, 304x160, d'apres les fichiers des niveaux. A relancer
apres avoir change un niveau, ou pour en montrer un autre endroit."""
import json, math, os
from PIL import Image

# numero : premiere colonne montree (19 colonnes, les 10 lignes du bas).
PLACES = {1: 176, 2: 401, 3: 328, 4: 62, 5: 47, 6: 223, 7: 246, 8: 266, 9: 438, 10: 379, 11: 198, 12: 138, 13: 332, 14: 142, 15: 36, 101: 41, 102: 50, 103: 88, 104: 178}
# Les lignes a sauter en bas, quand le sol y est haut.
LIFTS = {}
COLUMNS, ROWS, FIRST = 19, 10, 5
SOLID = "#B?TIS<>()Qq34567890&:=_'♪Œœ"
W, H = COLUMNS * 16, ROWS * 16

def load(name):
    return Image.open(f"assets/{name}.png").convert("RGBA")

def frames(name, border):
    img = load(name)
    size = 16 + 2 * border
    return [img.crop((i + border, border, i + border + 16, border + 16))
            for i in range(0, img.width, size)]

GROUNDS = load("grounds")
COIN, FIRE = (frames(n, 0) for n in ("coin", "fireball"))
FOES = load("foes")
CACTUS = load("cactus").crop((1, 1, 25, 33))
TRAPS = load("traps")
GEYSER = load("geyser")
WRECK = load("wreck")
PALM, MAST, WHALE = (load(n) for n in ("palm", "mast", "whale"))
WHALE = WHALE.crop((1, 1, 57, 27))  # sa premiere image
PALM, MAST = PALM.crop((1, 1, 61, 81)), MAST.crop((1, 1, 97, 145))
SPRING = load("springs").crop((1, 17, 17, 33))
WORLDS = ["desert", "ice", "haunted", "clouds", "factory", "space", "candy", "ocean", "neon", "castle", "island", "pirate"]
# Le tour des images : voir src/art.rs.
# Leurs lignes dans traps.png.
TRAP = {"M": 0, "A": 4, "D": 4, "a": 5, "d": 5}
# Une ligne de blocks.png, et la premiere ligne de chaque plateforme.
BLOCK = {"?": 0, "=": 1, "I": 2, "<": 3, ">": 3}
PLATFORM = {"m": 0, "w": 4, "1": 8, "2": 12, "~": 16}
# Une ligne de bonus.png, ou de drifters.png.
BONUS = {"h": 0, "s": 1, "W": 2, "b": 3, "$": 4, "*": 5, "r": 6, "n": 7, "t": 8, "+": 11}
DRIFTERS = {"G": 0, "J": 1, "@": 2, ",": 3}
# foes.png : une ligne par monde, quinze images par ennemi (voir generate_foes.py).
FOE_ROWS = ["meadow", "cave", "desert", "ice", "haunted", "clouds", "factory", "space", "candy", "ocean", "neon", "castle", "island", "pirate"]

def foe(theme, symbol):
    x, y = "EHRNKV".index(symbol) * 15 * 26 + 1, FOE_ROWS.index(theme) * 26 + 1
    return FOES.crop((x, y, x + 24, y + 24))

def cell(name, column, row):
    return load(name).crop((18 * column + 1, 18 * row + 1, 18 * column + 17, 18 * row + 17))

def soil(theme, kind, x, y):
    """Une case de grounds.png : voir generate_grounds.py. `y` descend."""
    column, row = 4 * kind + x % 4, 4 * FOE_ROWS.index(theme) + (y - 14) % 4
    return GROUNDS.crop((18 * column + 1, 18 * row + 1, 18 * column + 17, 18 * row + 17))

def liquid(kind, x, depth):
    """Une case de liquids.png : voir `liquid` dans src/art.rs."""
    return cell("liquids", 0, 20 * kind + x % 4 + (4 + 4 * ((depth - 1) % 4) if depth else 0))

# Le galion pourri : les lignes de wreck.png, et la teinte du bois. Les memes
# regles que `rot_at`, `spawn_wreck` et `tint` dans src/wreck.rs.
KELP, FRINGE, DRIP, HEAP, HOLE, MOSS, BARNACLES, PATCH, SLIME = range(9)
DAMP = (0.82, 0.86, 0.8)

def damp(img):
    parts = img.split()
    return Image.merge("RGBA", [part.point(lambda v, by=by: round(v * by)) for part, by in zip(parts, DAMP)] + [parts[3]])

def dice(x, y):
    top = 0xffffffff
    roll = (((x ^ 0x71c3) * 0x9e3779b1 & top) + (y * 0x85ebca6b & top)) & top
    roll = (roll ^ roll >> 15) * 0xc2b2ae35 & top
    return roll ^ roll >> 13

def rot_at(level, x, y):
    """Ce qui a pousse sur cette case. `y` monte, comme dans le jeu."""
    rows = level["tiles"] + level.get("under", [])
    def at(x, y):
        row = 14 - y
        return rows[row][x] if 0 <= row < len(rows) and 0 <= x < len(rows[row]) else "."
    around = lambda symbol, *ups: all(at(x + side, y + up) == symbol for up in ups for side in (-1, 0, 1))
    if at(x, y) != "#":
        return []
    found, roll, turn = [], dice(x, y), x % 2 == 0
    row = level["tiles"][0]
    arena = "(" in row and row.index("(") <= x <= row.index(")")
    hold = x >= level.get("dark", len(row))
    if turn and around(".", 1):
        if around("#", -1, 0) and roll % 100 < 58:
            found.append(KELP if roll % 100 < 30 else FRINGE)
        if not arena and around("#", 0) and roll // 100 % 100 < 16:
            found.append(HEAP)
    if turn and not hold and around("#", 0) and around(".", -1) and roll // 300 % 100 < 55:
        found.append(DRIP)
    if y % 2 == 1 and (x + y // 2) % 3 == 0 and around("#", -1, 0, 1):
        part = roll // 700 % 100
        found += [kind for kind, low, high in ((HOLE, 0, 16), (MOSS, 16, 40), (BARNACLES, 40, 56), (PATCH, 56, 68)) if low <= part < high]
    if y == 1 and not hold and at(x, y + 1) == "#":
        found.append(SLIME)
    return found

def wreck(img, level, first):
    """Derriere les algues, la vase et les trous ; les algues du bord devant."""
    spots = [(kind, x, y) for y in range(15) for x in range(first - 1, first + COLUMNS + 1) for kind in rot_at(level, x, y)]
    order = {HEAP: 0, SLIME: 2, KELP: 3, FRINGE: 3}
    for kind, x, y in sorted(spots, key=lambda spot: order.get(spot[0], 1)):
        px, py = (x - first) * 16, (14 - y - FIRST) * 16
        column = 0 if kind in (KELP, FRINGE, DRIP, HEAP) else x % 8 if kind == SLIME else dice(x, y) // 5 % 8
        left, top = 34 * column + 1, 34 * kind + 1
        piece = WRECK.crop((left, top, left + 32, top + 32))
        if kind != SLIME and dice(x, y) // 3 % 2 == 0:
            piece = piece.transpose(Image.FLIP_LEFT_RIGHT)
        # La mer monte a 28 pixels du bas.
        up = {KELP: py - 2, FRINGE: py - 2, DRIP: py + 16, HEAP: py - 32, SLIME: H - 28 - 32}.get(kind, py - 8)
        layer = Image.new("RGBA", img.size)
        layer.paste(piece, (px - 8, up))
        img.alpha_composite(layer)

def backdrop(theme):
    if theme == "meadow":
        sky, orb, layers = "sky", "sun", ["clouds", "mountains", "hills", "forest"]
    elif theme == "cave":
        sky, orb, layers = "cave_wall", None, ["cave_far", "cave_mid", "cave_glow", "cave_near"]
    else:
        sky, orb, layers = f"{theme}_sky", f"{theme}_orb", [f"{theme}_{part}" for part in ("drift", "far", "mid", "glow", "near")]
    img = load(f"background/{sky}").resize((W, 240), Image.NEAREST)
    if orb:
        disc = load(f"background/{orb}")
        img.alpha_composite(disc, (W - 70 - disc.width // 2, 118 - disc.height // 2))
    for layer in layers:
        if not os.path.exists(f"assets/background/{layer}.png"):
            continue  # toutes les ambiances n'ont pas de lumieres
        img.alpha_composite(load(f"background/{layer}").crop((60, 0, 60 + W, 240)))
    return img.crop((0, 240 - H, W, 240))

def preview(number):
    with open(f"assets/levels/{number}.json") as file:
        level = json.load(file)
    theme, tiles = level.get("theme", "meadow"), level["tiles"]
    tiles = [row.replace("¦", "#") for row in tiles]  # les faux murs restent secrets
    lift = LIFTS.get(number, 0)
    if lift:  # les tours au-dessus, puis quinze lignes plus haut
        towers = level.get("towers", [])
        above = [["#"] * len(tiles[0]) for _ in range(lift)]
        for tower in towers:
            for y in range(1, min(lift, len(tower["tiles"])) + 1):
                row = tower["tiles"][-y]
                above[-y][tower["x"]:tower["x"] + len(row)] = row
        tiles = (["".join(row) for row in above] + tiles)[:15]
    first = PLACES.get(number, 0)
    img = backdrop(theme)
    at = lambda x, y: tiles[y][x] if 0 <= y < 15 and 0 <= x < len(tiles[0]) else "."

    def picture(x, y, c):
        above = at(x, y - 1)
        if c in "/|" or (c == "#" and above in "/|"):
            return soil(theme, 16 + 2 * ("|" in (c, above)) + (c == "#"), x, y)
        if c == "#":
            # Ses bords a l'air libre : voir `ground_edges` dans src/level.rs.
            solid = lambda x, y: not (0 <= x < len(tiles[0]) and 0 <= y < 15) or at(x, y) in "#B?TIS<>()Qq34567890&:=_'♪Œ/|"
            top = above not in "#Lf♪" and y > 0
            return soil(theme, top + 2 * (not solid(x - 1, y)) + 4 * (not solid(x + 1, y)) + 8 * (not solid(x, y + 1)), x, y)
        if c == "T":
            part = 2 * (above == "T") + (at(x - 1, y) == "T")
            row = FOE_ROWS.index(theme)
            return load("pipes").crop((18 * part + 1, 18 * row + 1, 18 * part + 17, 18 * row + 17))
        if c in "Lf":
            return liquid(0, x, y - next(k for k in range(y, -2, -1) if at(x, k - 1) not in "Lf"))
        if c in "^v":
            return cell("spikes", 0, 4 * FOE_ROWS.index(theme) + 2 * (c == "v") + x % 2)
        if c in "34567890&:Œ":  # un bloc surprise
            c = "?"
        simple = {"S": SPRING, "o": COIN[0]}
        if c == "B":
            row = FOE_ROWS.index(theme)
            return cell("blocks", row % 8, 4 + row // 8)
        if c in "_'":
            row = FOE_ROWS.index(theme)
            image = 14 if c == "'" else row
            return cell("blocks", image % 8, 6 + image // 8)
        if c == "♪":
            return cell("blocks", 2, 8)
        if c in BLOCK:
            block = cell("blocks", 0, BLOCK[c])
            return block.transpose(Image.FLIP_LEFT_RIGHT) if c == "<" else block
        if c in PLATFORM:
            # Une dalle tombe toute seule : elle a toujours ses deux bouts.
            left, right = (at(x + k, y) == c != "~" for k in (-1, 1))
            part = 1 if left and right else 2 if left else 0 if right else 3
            return cell("platforms", 0, PLATFORM[c] + part)
        if c in "Qq" and theme == "ice":
            gun = load("ice_cannon").crop((21, 1, 37, 17))
            return gun if c == "Q" else gun.transpose(Image.FLIP_LEFT_RIGHT)
        if c in "Qq":
            gun = cell("gadgets", 0, 5)
            return gun if c == "Q" else gun.transpose(Image.FLIP_LEFT_RIGHT)
        if c in simple:
            return simple[c]
        if c == "-":
            return load("turtle").crop((1, -3, 25, 21)).resize((16, 16), Image.NEAREST)
        if c == "`":
            return load("golem").crop((1, 9, 41, 49)).resize((28, 28), Image.NEAREST)
        if c == "¶":
            return load("chameleon").crop((1, 1, 37, 31)).resize((36, 30), Image.NEAREST).crop((8, 2, 32, 30))
        if c == "£":
            return load("mole").crop((181, 1, 209, 29)).resize((24, 24), Image.NEAREST)
        if c == "¢":
            return load("bomber").crop((1, 13, 33, 45)).resize((26, 26), Image.NEAREST)
        if c == "®":
            return load("snowball").crop((1, 1, 57, 57)).crop((8, 8, 48, 44))
        if c == "¿":
            return load("treant").crop((1, 1, 129, 129))
        if c == "¡":
            return load("beaver").crop((1, 1, 33, 33))
        if c in "EHRNKV":
            return foe(theme, c)
        return None

    # Le dessus de chaque case : voir src/tops.rs.
    for y in range(FIRST - 1, 15):
        for x in range(first, first + COLUMNS):
            c, above = at(x, y), at(x, y - 1)
            px, py = (x - first) * 16, (y - FIRST) * 16
            row = FOE_ROWS.index(theme)
            shaded = at(x - 1, y - 1) in SOLID and y > 0
            if c in "/|" or c == "#" and y > 0 and above not in "#Lf♪/|":
                free = lambda k: 0 <= x + k < len(tiles[0]) and at(x + k, y) not in SOLID + "/|"
                look = 8 + (c == "|") if c in "/|" else free(-1) + 2 * free(1) + 4 * shaded
                left = 18 * (4 * look + x % 4) + 1
                top, up = load("tops").crop((left, 28 * row + 1, left + 16, 28 * row + 27)), 10
            elif c == "T" and above != "T":
                left = 18 * (at(x - 1, y) == "T") + 1
                top, up = load("pipe_tops").crop((left, 11 * row + 1, left + 16, 11 * row + 10)), 9
            elif c in "?=B_'♪34567890&:Œœ":
                image = {"=": 8, "B": 32 + row, "_": 48 + row, "'": 62, "♪": 66}.get(c, 0)
                left, high = 18 * (image % 8) + 1, 10 * (image // 8) + 1
                top, up = load("block_tops").crop((left, high, left + 16, high + 8)), 6
            else:
                continue
            layer = Image.new("RGBA", img.size)
            layer.paste(damp(top) if theme == "pirate" and c == "#" else top, (px, py - up))
            img.alpha_composite(layer)
    for y in range(15):  # les grands decors, derriere tout
        for x in range(first - 4, first + COLUMNS + 4):
            if at(x, y) == "!":
                big = MAST if theme == "pirate" else PALM
                left, top = (x - first) * 16 + 8 - big.width // 2, (y - FIRST + 1) * 16 - big.height
                layer = Image.new("RGBA", img.size)
                layer.paste(big, (left, top))
                img.alpha_composite(layer)
    if theme == "pirate":  # la coque d'abord, puis ce qui pourrit dessus
        for y in range(FIRST, 15):
            for x in range(first, first + COLUMNS):
                if at(x, y) == "#":
                    img.alpha_composite(damp(picture(x, y, "#")), ((x - first) * 16, (y - FIRST) * 16))
        wreck(img, level, first)
    for y in range(15):
        for x in range(first, first + COLUMNS):
            c = at(x, y)
            px, py = (x - first) * 16, (y - FIRST) * 16
            if c == "#" and theme == "pirate":
                continue
            if c == "l":  # l'emetteur, et son rayon jusqu'au sol
                end = next((k for k in range(y + 1, 15) if at(x, k) in "#B?I<>_'"), 15)
                for k in range(max(y + 1, FIRST), end):
                    img.alpha_composite(cell("gadgets", 0, 3), (px, (k - FIRST) * 16))
                img.alpha_composite(cell("gadgets", 0, 4), (px, (end - 1 - FIRST) * 16))
                img.alpha_composite(cell("gadgets", 0, 2), (px, max(py, 0)))
                continue
            if c in TRAP:  # des images de 24x24, au milieu de leur case
                row = 26 * (TRAP[c] + (c == "M" and theme == "pirate")) + 1
                layer = Image.new("RGBA", img.size)
                layer.paste(TRAPS.crop((1, row, 25, row + 24)), (px - 4, py - 4))
                img.alpha_composite(layer)
                continue
            if c == ";":  # la corde de ce monde, et le bout de sa vergue
                row = 2 * FOE_ROWS.index(theme)
                layer = Image.new("RGBA", img.size)
                for k in range(11):
                    piece = cell("ropes", 6 if k == 10 else 5, row)
                    layer.paste(piece, (px, py + 4 + 8 * k), piece)
                for part, left in ((2, -32), (2, -16), (3, 0)):
                    piece = cell("ropes", part, row)
                    layer.paste(piece, (px + left, py), piece)
                img.alpha_composite(layer)
                continue
            if c == "O":
                layer = Image.new("RGBA", img.size)
                layer.paste(WHALE, (px + 8 - 24, py + 11))
                img.alpha_composite(layer)
                continue
            if c == "%":  # une case de nuage : voir `cloud_image` dans src/hazard.rs
                left = right = x
                while at(left - 1, y) == "%":
                    left -= 1
                while at(right + 1, y) == "%":
                    right += 1
                part = 0 if x == left else 3 if x == right else 1 + (x - left + 1) % 2
                layer = Image.new("RGBA", img.size)
                layer.paste(load("cloud").crop((18 * part + 1, 1, 18 * part + 17, 25)), (px, py - 5))
                img.alpha_composite(layer)
                continue
            if c in "xyz":  # au milieu du tuyau, sortie de 24
                left = 22 * (2 * "xyz".index(c) + 1) + 1
                layer = Image.new("RGBA", img.size)
                top = 34 * FOE_ROWS.index(theme) + 1
                layer.paste(load("plant").crop((left, top, left + 20, top + 24)), (px + 6, py - 8))
                img.alpha_composite(layer)
                continue
            if c == "e":  # la mine et sa chaine
                layer = Image.new("RGBA", img.size)
                end = next((k for k in range(y + 1, 15) if at(x, k) == "#"), 15)
                for k in range(py + 8, (end - FIRST) * 16, 8):
                    layer.paste(load("chain"), (px + 5, k))
                img.alpha_composite(layer)
                layer = Image.new("RGBA", img.size)
                layer.paste(load("mine").crop((1, 1, 23, 23)), (px - 3, py - 3))
                img.alpha_composite(layer)
                continue
            if c == "c":  # flottant, comme dans l'editeur : voir src/checkpoint.rs
                row = number - 1 if number <= 2 else FOE_ROWS.index(theme) + 1
                layer = Image.new("RGBA", img.size)
                layer.paste(load("checkpoints").crop((141, 32 * row + 1, 167, 32 * row + 31)), (px + 1, py - 14))
                img.alpha_composite(layer)
                continue
            if c in BONUS or c in DRIFTERS:
                name, row = ("bonus", BONUS[c]) if c in BONUS else ("drifters", DRIFTERS[c])
                layer = Image.new("RGBA", img.size)
                layer.paste(load(name).crop((1, 26 * row + 1, 25, 26 * row + 25)), (px - 4, py - 4))
                img.alpha_composite(layer)
                continue
            if c == "C":  # deux cases de cote
                left = 34 * 7 * (theme == "castle") + 1
                layer = Image.new("RGBA", img.size)
                layer.paste(load("crusher").crop((left, 1, left + 32, 33)), (px - 8, py))
                img.alpha_composite(layer)
                continue
            if c == "X":
                layer = Image.new("RGBA", img.size)
                layer.paste(load("saw").crop((1, 1, 23, 23)), (px - 3, py - 3))
                img.alpha_composite(layer)
                continue
            if c == "i":
                layer = Image.new("RGBA", img.size)
                layer.paste(load("icicle").crop((1, 26 * FOE_ROWS.index(theme) + 1, 17, 26 * FOE_ROWS.index(theme) + 25)), (px, py))
                img.alpha_composite(layer)
                continue
            if c == "Y":  # le jet, sommet compris
                for part in range(5):
                    left = 105 if part == 4 else 1
                    img.alpha_composite(GEYSER.crop((left, 1, left + 24, 17)), (max(px - 4, 0), py - 16 * part))
                continue
            if c == "f":
                img.alpha_composite(FIRE[0], (px, py - 40))
            if c == "^" and theme == "desert":
                img.alpha_composite(CACTUS, (max(px - 4, 0), py - 16))
                continue
            image = picture(x, y, c) if y >= FIRST else None
            if image and c in "EHRNKV":  # plus grands que leur case, les pieds au sol
                layer = Image.new("RGBA", img.size)
                layer.paste(image, (px - 4, py - 8))
                img.alpha_composite(layer)
            elif image:  # les plus grands aussi ont les pieds au sol
                layer = Image.new("RGBA", img.size)
                layer.paste(image, (px + 8 - image.width // 2, py + 16 - image.height))
                img.alpha_composite(layer)
    if theme in ("island", "pirate"):
        for x in range(first, first + COLUMNS):
            if theme == "pirate" or at(x, 14) in ".,":
                for y in (13, 14):
                    img.alpha_composite(liquid(1 + (theme == "pirate"), x, y - 13), ((x - first) * 16, (y - FIRST) * 16))
    img.convert("RGB").save(f"assets/previews/{number}.png")

os.makedirs("assets/previews", exist_ok=True)
# Ceux de l'aventure, puis les secrets, a partir de 101.
for number in range(1, 200):
    if os.path.exists(f"assets/levels/{number}.json"):
        preview(number)
print("Mini images dans assets/previews/")
