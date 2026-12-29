"""Donne du relief aux niveaux, comme sur la carte (pip install pillow numpy).
Voir src/tops.rs :
- assets/background/ : les trois plans de chaque monde, et leurs lumieres. Ils
  sont dessines dans landscapes.py ;
- assets/tops.png : le dessus du sol et des pentes, vu derriere les pieds. Une
  ligne par monde ;
- assets/block_tops.png : celui de chaque bloc, a la meme place que dans
  blocks.png ;
- assets/pipe_tops.png : la bouche des tuyaux, une ligne par monde ;
- assets/platform_tops.png : le dessus des plateformes, a la meme place que dans
  platforms.png ;
- assets/liquid_tops.png : la surface de la lave et des deux mers ;
- assets/shade.png : l'ombre au sol de ceux qui marchent ;
- assets/prints.png : leurs traces dans le sable et la neige (src/prints.rs) ;
- assets/butterflies.png : les papillons des fleurs (src/butterfly.rs).
Pour ne refaire que certains paysages : python3 generate_depth.py cave ice

A lancer apres generate_background.py, generate_grounds.py, generate_dangers.py
et generate_blocks.py ; avant generate_previews.py."""
import math
import sys
from concurrent.futures import ProcessPoolExecutor
import numpy as np
from PIL import Image
from generate_grounds import DEEP, LEFT, RIGHT, SURFACES, WORLDS, mix, surface
import landscapes
from generate_map import canvas
from relief import INK, rgb

# ---------------------------------------------------------------- Les dessus
N, BACK = 16, 10  # la place laissee au-dessus d'une case
GRASS = 8
BLADES = [0, 1, 0, 2, 1, 0, 1, 0, 0, 2, 1, 0, 1, 1, 0, 2]

def ground(world, x, up, edge, shaded):
    """Tout ce qui n'est pas de l'herbe."""
    shine, _, low, shape = SURFACES[world]
    hard = shape in ("metal", "dalle", "planche")
    bump = {"neige": 1.2 * math.sin(math.tau * x / 16 + 1), "glacage": math.sin(math.tau * x / 32), "roche": BLADES[(x * 3) % 16] / 2 - 0.5}.get(shape, 0.7 * math.sin(math.tau * x / 32))
    tall = DEEP - 1 if hard else DEEP - 1 + round(bump) - (2 if edge < 1 else 1 if edge < 2 else 0)
    if up > tall:
        return None
    color = surface(world, x, up)
    if up == tall:  # le bord du fond
        color = rgb(shine) if world == "neon" else mix(rgb(low), INK, 0.35 if hard else 0.1)
    if shaded:
        color = mix(color, INK, 0.3)
    return color + (255,)

def grass(world, x, up, edge=99, shaded=False):
    """Le dessus du sol, a `up` pixels derriere les pieds."""
    if SURFACES[world][3] != "herbe":
        return ground(world, x, up, edge, shaded)
    shine, middle, low, _ = SURFACES[world]
    tall = GRASS - 1 + BLADES[(x * 5 + x // 16 * 3) % 16] // 2 - (2 if edge < 1 else 1 if edge < 2 else 0)
    if up > tall:
        return None
    color = rgb(middle)
    if up >= tall:
        color = mix(color, rgb(low), 0.55)
    elif math.sin(x * math.tau / 32 + up * 0.9) + math.sin(x * math.tau * 3 / 64 + up * 1.7) > 0.75:
        color = mix(color, rgb(shine), 0.35)  # des taches de lumiere
    elif (x * 7 + up * 5) % 23 == 0:
        color = mix(color, rgb(low), 0.4)
    if shaded:
        color = mix(color, INK, 0.3)
    return color + (255,)

def flat_top(world, column, mask, shaded):
    img = Image.new("RGBA", (N, N + BACK))
    for x in range(N):
        edge = min([x] * bool(mask & LEFT) + [N - 1 - x] * bool(mask & RIGHT), default=99)
        for up in range(BACK):
            # L'ombre du mur de gauche, plus longue au fond.
            color = grass(world, 16 * column + x, up, edge, shaded and x < 5 + up)
            if color:
                img.putpixel((x, BACK - 1 - up), color)
    return img

def slope_top(world, column, falls):
    img = Image.new("RGBA", (N, N + BACK))
    for x in range(N):
        across = N - 1 - x if falls else x
        for up in range(BACK):
            color = grass(world, 16 * column + x, up)
            y = BACK + 14 - across - up
            if color and y >= 0:
                # Le versant tourne vers le soleil est plus clair.
                color = mix(color[:3], INK, 0.12) + (255,) if falls else color
                img.putpixel((x, y), color)
    return img

def block_top(block, belt=False, outline=INK):
    """Le dessus d'un bloc, d'apres ses couleurs."""
    a = np.asarray(block.convert("RGBA")).astype(int)
    solid = a[a[..., 3] > 200][:, :3]
    img = Image.new("RGBA", (N, 8))  # dont deux lignes derriere lui
    if len(solid) < 120:  # une fleche, une note : rien dessous
        return img
    light = solid.sum(1)
    bright = solid[light > np.percentile(light, 45)]
    color = tuple(int(v) for v in np.median(bright, axis=0))
    seams = a[2, :, :3].sum(-1) < light.max() * 0.36
    if belt:
        color, seams = (92, 98, 120), seams & False
    for x in range(N):
        for up in range(6):
            if up == 5 or x in (0, 15) and not belt:
                tone = outline
                if up == 5 and x in (0, 15) and not belt:
                    continue
            elif belt:  # ses maillons
                tone = mix(color, INK, 0.45 if x % 4 == 3 else 0.1)
            elif seams[x]:
                tone = mix(color, INK, 0.6)
            else:
                tone = mix(color, (255, 255, 255), (0.62, 0.42, 0.42, 0.36, 0.26)[up])
                if x == 14:
                    tone = mix(tone, INK, 0.12)
            for y in (5, 6, 7) if up == 0 else (5 - up,):
                img.putpixel((x, y), tone + (255,))
    return img

def pipe_top(pipe, part):
    """La moitie de la bouche : le bord arrondi, et le noir dedans."""
    a = np.asarray(pipe.convert("RGBA")).astype(int)
    img = Image.new("RGBA", (N, 9))
    for x in range(N):
        across = (x + 0.5 if part else x + 0.5 - 16) / 16
        body = tuple(int(v) for v in a[3, x, :3])
        if sum(body) < 200:
            body = tuple(int(v) for v in a[3, 14 if x > 8 else 1, :3])
        for up in range(9):
            far = math.hypot(across, (up + 0.5) / 9)
            hole = math.hypot(across / 0.78, (up + 0.5) / 6.2)
            if far > 1:
                continue
            if far > 0.9 or abs(across) > 0.955:
                tone = INK
            elif hole < 1:
                tone = mix((22, 16, 34), body, 0.3 if hole > 0.8 else 0)
            else:
                tone = mix(body, (255, 255, 255), 0.4)
            img.putpixel((x, 8 - up), tuple(tone) + (255,))
    return img

def platform_top(platform, model):
    """Le dessus d'une plateforme, aux couleurs de `model`. Rien si elle est
    eteinte."""
    a = np.asarray(platform.convert("RGBA")).astype(int)
    img = Image.new("RGBA", (N, 8))
    full = a[:4, :, 3].min(0) > 200
    if not full.any():
        return img
    face = np.asarray(model.convert("RGB")).astype(int)[1:6].reshape(-1, 3)
    color = tuple(int(v) for v in np.median(face[face.sum(1) > np.percentile(face.sum(1), 55)], axis=0))
    solid = a[:3, :, 3].max(0) > 200
    for x in range(N):
        if not solid[x]:
            continue
        side = x > 0 and not solid[x - 1] or x < N - 1 and not solid[x + 1] or a[2, x, :3].sum() < 130
        for up in range(5):
            tone = INK if up == 4 or side else mix(color, (255, 255, 255), (0.12, 0.3, 0.22, 0.1)[up])
            for y in (5, 6, 7) if up == 0 else (5 - up,):
                img.putpixel((x, y), tone + (255,))
    return img

# Reflet, dessus et fond : la lave, la mer de l'ile et celle des pirates.
LIQUIDS = [("ffd860", "ff8c28", "c83c1c"), ("d0f8fc", "4cc0e0", "2890c4"), ("f0b0a0", "5468a8", "3c4884")]

def liquid_top(kind, column, i):
    """La surface vue de haut, sur 9 pixels, et de quoi passer derriere les vagues."""
    light, middle, deep = map(rgb, LIQUIDS[kind])
    img = Image.new("RGBA", (N, 14))
    turn = math.tau * i / 8
    for x in range(N):
        wide = math.tau * (16 * column + x) / 64
        tall = 8 + round(0.6 * math.sin(wide * 3 + turn))
        for up in range(-5, tall + 1):
            color = mix(middle, deep, max(up, 0) / 11)
            if math.sin(wide * 4 + up * 1.4 + turn) + 0.7 * math.sin(wide * 7 - up * 2.1 - turn) > 1.05:
                color = mix(color, light, 0.75)
            if up == tall:
                color = mix(color, light, 0.55)
            img.putpixel((x, 8 - up), color + (255,))
    return img

def cell(img, column, row, size=16):
    x, y = (size + 2) * column + 1, 18 * row + 1
    return img.crop((x, y, x + 16, y + 16))

def sheet(name, rows, size, bleed=True):
    w, h = size
    img = Image.new("RGBA", ((w + 2) * max(map(len, rows)), (h + 2) * len(rows)))
    for r, row in enumerate(rows):
        for c, frame in enumerate(row):
            x, y = c * (w + 2) + 1, r * (h + 2) + 1
            if bleed:  # contre les raccords, sur les cotes et dessous
                img.paste(frame.crop((0, 0, 1, h)), (x - 1, y))
                img.paste(frame.crop((w - 1, 0, w, h)), (x + w, y))
                img.paste(frame.crop((0, h - 1, w, h)), (x, y + h))
            img.paste(frame, (x, y))
    img.save(f"assets/{name}.png", optimize=True)

# La prairie a garde ses anciens noms.
MEADOW = ["mountains", "hills", "forest"]

# ---------------------------------------------------------------- Les traces
# Vues de biais, vers la droite. # : le creux, o : son fond, - : le bord eclaire.
PRINTS = [
    ["", "", "..##.#", ".#oo#", ".####.#", "..---"],  # le renard
    ["..##..#", ".#oo#..#", "#oooo#", ".#oo#..#", "..##..#", "...--.-"],  # le loup
    ["", "..###.#", ".#ooo#", ".#ooo#.#", "..###.#", "...---"],  # le tanuki
    ["", "", "", "..#.#", "..##", "..--"],  # les petites pattes
    ["", "", ".#..#..#", "", "..#..#", ".-..-"],  # les pinces et les pattes d'insecte
    ["", "", ".#o#.#", "", ".#o#.#", "..--.-"],  # un saut, a deux pattes
    ["", "", "...##", ".#####", "...##", "...--"],  # le pingouin
    ["", "", "#########", "ooooooooo", "#########", "---------"],  # il glisse sur le ventre
    ["#...#..#", ".#..#.#", "..#o##", ".#..#.#", "#...#..#", "..-..-"],  # le Roi Scarabee
]
# Le desert, la neige, le fond de la mer, l'ile, et du givre sur la glace : dans
# l'ordre de `soil`.
SOILS = [("c8904a", "dca95e", "fff0c0"), ("9cc3e4", "bcdaf0", "ffffff"), ("b89c5c", "cdb474", "fbf4d0"), ("d2ae6c", "e4c688", "fffdf0"), ("ffffff", "e4f4ff", "8cc4ea")]

def footprint(rows, soil):
    img = Image.new("RGBA", (10, 6))
    inks = dict(zip("#o-", (rgb(color) + (255,) for color in soil)))
    for y, row in enumerate(rows):
        for x, c in enumerate(row):
            if c != ".":
                img.putpixel((x + 1, y), inks[c])
    if len(rows[2]) == 9:  # une trainee se suit d'une image a l'autre
        img.paste(img.crop((1, 0, 2, 6)), (0, 0))
    return img

def prints():
    sheet("prints", [[footprint(rows, soil) for soil in SOILS] for rows in PRINTS], (10, 6), bleed=False)

# ---------------------------------------------------------------- Les papillons
# Vers la droite. k : le corps, e : le bord des ailes, w : l'aile, d : sa tache.
BUTTERFLY = [
    [".eee.....", "ewwwe....", "ewdwwe..k", ".ewwwe.k.", "..ewwek..", ".ewdek...", ".eeek....", "...k....."],  # pose
    ["", "..k.k....", "ee.k.ee..", "ewekewe..", "ewdkdwe..", ".ewkwe...", ".edkde...", "..eke...."],  # il ouvre les ailes
    ["ee..ee...", "ewe.ewe..", "ewdewwe.k", ".ewwwe.k.", "..ekkkk.."],  # les ailes en haut
    ["", "", "eee.eee.k", "ewdewwek.", ".ekkkkk.."],  # au milieu
    ["", "", "........k", "..kkkkkk.", ".ewdwwe..", ".ewewwe..", "..e.ee..."],  # en bas
]
# L'orange, le bleu, le citron, le rose, et deux papillons de nuit.
WINGS = [("a83c14", "ff9a2e", "fff0b4"), ("2450b4", "5cb4ff", "e6f8ff"), ("c89614", "fff078", "ffffff"),
         ("b43278", "ff8cc8", "fff0fa"), ("6e46b4", "b490ff", "f0dcff"), ("8c7896", "e6dcf0", "ffd278")]

def butterfly(rows, wing):
    img = Image.new("RGBA", (10, 8))
    inks = dict(zip("kewd", [INK + (255,)] + [rgb(color) + (255,) for color in wing]))
    for y, row in enumerate(rows):
        for x, c in enumerate(row):
            if c != ".":
                img.putpixel((x + 1, y), inks[c])
    return img

def butterflies():
    sheet("butterflies", [[butterfly(rows, wing) for rows in BUTTERFLY] for wing in WINGS], (10, 8), bleed=False)

def landscape(job):
    world, k = job
    img = landscapes.WORLDS[world][k]()
    if isinstance(img, tuple):
        img, glow = img
        glow.save(f"assets/background/{world}_glow.png", optimize=True)
    name = MEADOW[k] if world == "meadow" else f"{world}_{('far', 'mid', 'near')[k]}"
    img.save(f"assets/background/{name}.png", optimize=True)

if __name__ == "__main__":
    chosen = sys.argv[1:] or list(landscapes.WORLDS)
    with ProcessPoolExecutor() as pool:
        list(pool.map(landscape, [(world, k) for world in chosen for k in range(3)]))
    rows = []
    for world in WORLDS:
        rows.append([flat_top(world, column, mask * 2, shaded) for shaded in (False, True) for mask in range(4) for column in range(4)]
                    + [slope_top(world, column, falls) for falls in (False, True) for column in range(4)])
    sheet("tops", rows, (N, N + BACK))
    blocks = Image.open("assets/blocks.png").convert("RGBA")
    sheet("block_tops", [[block_top(cell(blocks, 0 if r < 4 else c, r), r == 3, rgb("4c94c4") if r == 2 else INK) for c in range(8)] for r in range(9)], (N, 8))
    pipes = Image.open("assets/pipes.png").convert("RGBA")
    sheet("pipe_tops", [[pipe_top(cell(pipes, part, r), part) for part in range(2)] for r in range(len(WORLDS))], (N, 9))
    platforms = Image.open("assets/platforms.png").convert("RGBA")
    sheet("platform_tops", [[platform_top(cell(platforms, c, r), cell(platforms, 0, r // 4 * 4 + 1)) for c in range(8)] for r in range(platforms.height // 18)], (N, 8))
    sheet("liquid_tops", [[liquid_top(kind, column, i) for i in range(8)] for kind in range(3) for column in range(4)], (N, 14))
    shadow, d = canvas(18, 5)
    for y, side in enumerate((4, 1, 0, 1, 4)):
        d.line([side, y, 17 - side, y], fill=INK + (255,))
    shadow.save("assets/shade.png", optimize=True)
    prints()
    butterflies()
    print("Relief des mondes dans assets/")
