"""Dessine les mini images de l'ecran des niveaux (pip install pillow) :
assets/previews/N.png, 304x160, d'apres les fichiers des niveaux. A relancer
apres avoir change un niveau, ou pour en montrer un autre endroit."""
import json, math, os
from PIL import Image

# numero : premiere colonne montree (19 colonnes, les 10 lignes du bas).
PLACES = {1: 28, 2: 52, 3: 94, 4: 60, 5: 170, 6: 68, 7: 24, 8: 13, 9: 24, 10: 38, 11: 50, 12: 60, 13: 25, 14: 60, 15: 60}
COLUMNS, ROWS, FIRST = 19, 10, 5
W, H = COLUMNS * 16, ROWS * 16

def load(name):
    return Image.open(f"assets/{name}.png").convert("RGBA")

def frames(name, border):
    img = load(name)
    size = 16 + 2 * border
    return [img.crop((i + border, border, i + border + 16, border + 16))
            for i in range(0, img.width, size)]

TILES, GROUNDS, OBJECTS = (frames(n, 1) for n in ("tiles", "grounds", "objects"))
COIN, FIRE = (frames(n, 0) for n in ("coin", "fireball"))
FOES = load("foes")
CACTUS = load("cactus")
GEYSER = load("geyser")
PALM, MAST, WHALE = (load(n) for n in ("palm", "mast", "whale"))
WHALE = WHALE.crop((1, 1, 57, 27))  # sa premiere image
PALM, MAST = PALM.crop((1, 1, 61, 81)), MAST.crop((1, 1, 97, 145))
SPRING = load("springs").crop((1, 17, 17, 33))
WORLDS = ["desert", "ice", "haunted", "clouds", "factory", "space", "candy", "ocean", "neon", "castle", "island", "pirate"]
# Les cases de objects.png : voir src/art.rs.
OBJECT = {"C": 0, "M": 1, "A": 5, "D": 5, "a": 7, "d": 7, "Q": 13, "q": 13}
# Une ligne de blocks.png, et la premiere ligne de chaque plateforme.
BLOCK = {"?": 0, "=": 1, "I": 2, "<": 3, ">": 3}
PLATFORM = {"m": 0, "w": 4, "1": 8, "2": 12, "~": 16}
# Une ligne de bonus.png, ou de drifters.png.
BONUS = {"h": 0, "s": 1, "W": 2, "b": 3, "$": 4, "*": 5, "r": 6, "n": 7, "t": 8}
DRIFTERS = {"G": 0, "J": 1}
# foes.png : une ligne par monde, quinze images par ennemi (voir generate_foes.py).
FOE_ROWS = ["meadow", "cave", "desert", "ice", "haunted", "clouds", "factory", "space", "candy", "ocean", "neon", "castle", "island", "pirate"]

def foe(theme, symbol):
    x, y = "EHRNKV".index(symbol) * 15 * 18 + 1, FOE_ROWS.index(theme) * 18 + 1
    return FOES.crop((x, y, x + 16, y + 16))

def cell(name, column, row):
    return load(name).crop((18 * column + 1, 18 * row + 1, 18 * column + 17, 18 * row + 17))

def backdrop(theme):
    if theme == "meadow":
        sky, orb, layers = "sky", "sun", ["clouds", "mountains", "hills", "forest"]
    elif theme == "cave":
        sky, orb, layers = "cave_wall", None, ["cave_far", "cave_near"]
    else:
        sky, orb, layers = f"{theme}_sky", f"{theme}_orb", [f"{theme}_far", f"{theme}_near"]
    img = load(f"background/{sky}").resize((W, 240), Image.NEAREST)
    if orb:
        disc = load(f"background/{orb}")
        img.alpha_composite(disc, (W - 70 - disc.width // 2, 118 - disc.height // 2))
    for layer in layers:
        img.alpha_composite(load(f"background/{layer}").crop((60, 0, 60 + W, 240)))
    return img.crop((0, 240 - H, W, 240))

def preview(number):
    with open(f"assets/levels/{number}.json") as file:
        level = json.load(file)
    theme, tiles = level.get("theme", "meadow"), level["tiles"]
    first = PLACES.get(number, 0)
    img = backdrop(theme)
    at = lambda x, y: tiles[y][x] if 0 <= y < 15 and 0 <= x < len(tiles[0]) else "."

    def picture(x, y, c):
        above = at(x, y - 1)
        if c in "/|" or (c == "#" and above in "/|"):
            row = FOE_ROWS.index(theme)
            left = 36 * row + (1 if c in "/|" else 19)
            hill = load("slopes").crop((left, 1, left + 16, 17))
            return hill.transpose(Image.FLIP_LEFT_RIGHT) if "|" in (c, above) else hill
        if c == "#":
            inside = above in "#Lf"
            if theme in ("meadow", "cave"):
                return TILES[(2 if theme == "cave" else 0) + inside]
            return GROUNDS[2 * WORLDS.index(theme) + inside]
        if c == "T":
            part = 2 * (above == "T") + (at(x - 1, y) == "T")
            row = FOE_ROWS.index(theme)
            return load("pipes").crop((18 * part + 1, 18 * row + 1, 18 * part + 17, 18 * row + 17))
        if c in "Lf":
            return TILES[6 if above in "Lf" else 4]
        if c in "^v":
            spikes = TILES[7]
            if theme in ("ice", "clouds", "candy"):
                tint = Image.new("RGBA", (16, 16), (97, 82, 158, 255))
                tint.putalpha(spikes.getchannel("A"))
                spikes = tint
            return spikes.transpose(Image.FLIP_TOP_BOTTOM) if c == "v" else spikes
        if c in "34567890&":  # un bloc surprise
            c = "?"
        simple = {"S": SPRING, "o": COIN[0]}
        if c == "B":
            row = FOE_ROWS.index(theme)
            return cell("blocks", row % 8, 4 + row // 8)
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
        if c == "q":
            return OBJECTS[13].transpose(Image.FLIP_LEFT_RIGHT)
        if c == "M" and theme == "pirate":
            return OBJECTS[15]
        if c in simple:
            return simple[c]
        if c in "EHRNKV":
            return foe(theme, c)
        return OBJECTS[OBJECT[c]] if c in OBJECT else None

    for y in range(15):  # les grands decors, derriere tout
        for x in range(first - 4, first + COLUMNS + 4):
            if at(x, y) == "!":
                big = MAST if theme == "pirate" else PALM
                left, top = (x - first) * 16 + 8 - big.width // 2, (y - FIRST + 1) * 16 - big.height
                layer = Image.new("RGBA", img.size)
                layer.paste(big, (left, top))
                img.alpha_composite(layer)
    for y in range(15):
        for x in range(first, first + COLUMNS):
            c = at(x, y)
            px, py = (x - first) * 16, (y - FIRST) * 16
            if c == "l":  # l'emetteur, et son rayon jusqu'au sol
                end = next((k for k in range(y + 1, 15) if at(x, k) in "#B?I<>"), 15)
                beam = OBJECTS[4].resize((16, (end - y - 1) * 16))
                img.alpha_composite(beam, (px, max(py + 16, 0)))
                img.alpha_composite(OBJECTS[3], (px, max(py, 0)))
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
            if c == "X":
                layer = Image.new("RGBA", img.size)
                layer.paste(load("saw").crop((1, 1, 23, 23)), (px - 3, py - 3))
                img.alpha_composite(layer)
                continue
            if c == "i":
                layer = Image.new("RGBA", img.size)
                layer.paste(load("icicle").crop((37, 1, 53, 25) if theme == "cave" else (1, 1, 17, 25)), (px, py))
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
            if image:
                img.alpha_composite(image, (px, py))
    if theme in ("island", "pirate"):
        for x in range(first, first + COLUMNS):
            if theme == "pirate" or at(x, 14) == ".":
                for y in (13, 14):
                    img.alpha_composite(OBJECTS[10 if y == 13 else 12], ((x - first) * 16, (y - FIRST) * 16))
    img.convert("RGB").save(f"assets/previews/{number}.png")

os.makedirs("assets/previews", exist_ok=True)
number = 1
while os.path.exists(f"assets/levels/{number}.json"):
    preview(number)
    number += 1
print(f"{number - 1} mini images dans assets/previews/")
