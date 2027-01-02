"""Dessine les chaines et les lanternes qui pendent aux plafonds (pip install pillow) :
chains.png (voir src/chain.rs). Une ligne par monde : la grotte, le manoir, l'usine, le
chateau, la cale. En colonnes : un maillon de face, un de profil, l'attache, la lanterne
(deux images), et ce qui pend au bout d'une chaine seule. Tout est accroche par le haut."""
from PIL import Image

WIDTH, HEIGHT = 16, 20
INK = (40, 26, 44, 255)
# d : l'ombre, m : le metal, h : sa lumiere, l : la flamme, w : son coeur, g : la vitre.
FACE = [".mh.", "m..h", "m..h", "m..d", "d..d", ".dd."]
SIDE = ["mh", "mh", "mh", "md", "dd"]
BOLT = ["mmhhhm", ".dmmd.", "..dd.."]
# Une lampe de mineur, une vieille lanterne, une lampe d'atelier, une cage de fer, et
# celle du bateau.
MINER = ["....mh....", "...m..h...", "...m..h...", "..mmhhhm..", ".dmmmmmmd.", "..gllllg..", "..glwwlg..", "..glwwlg..", "..gllllg..", ".dmmmmmmd.", "..dddddd.."]
OLD = ["....mh....", "....mh....", "...mmhh...", "..mmmhhh..", ".dmmmmmhd.", ".mgglgglm.", ".mgllwlgm.", ".mglwwlgm.", ".mglwwlgm.", ".dmmmmmhd.", "..dddddd..", "....dd...."]
WORKS = ["....mh....", "....mh....", "....mh....", "...mmhh...", "..mmmhhh..", ".mmmmmmhh.", "mmmmmmmmhh", "dddddddddd", "..gllllg..", "...lwwl...", "....ll...."]
CAGE = ["....mh....", "...m..h...", "..mmmhhh..", ".m.m..h.h.", ".m.m..h.h.", ".mgmllhgh.", ".mlmwwhlh.", ".mlmwwhlh.", ".mlmllhlh.", ".dmmmmmhd.", "..ddddddd.", "....dd...."]
SHIP = ["....mh....", "...m..h...", "...m..h...", "..mmhhhm..", "..gllllg..", "..glwwlg..", "..glwwlg..", "..glwwlg..", "..gllllg..", ".mmmmmmhm.", ".dddddddd."]
# Un crochet, un anneau, une menotte ouverte.
HOOK = ["..mh....", "..mh....", "..mmh...", "...mmh..", "....mmh.", "m....mh.", "mh...mh.", ".mmmmd..", "..ddd..."]
RING = ["...mh...", "..mmhh..", ".mm..hh.", ".m....h.", ".m....h.", ".dm..md.", "..dddd.."]
CUFF = ["...mh...", "..mmhh..", ".mm..hh.", ".md...h.", ".md.....", ".dm.....", "..ddm..."]
# Le metal, puis le feu.
WORLDS = [
    (MINER, HOOK, ("5c4a5c", "94808c", "d4c0b8"), ("c86820", "ffb43c", "fff4b0")),
    (OLD, RING, ("3c3a5c", "686890", "a8acd0"), ("6c3cc0", "b088ff", "f4e8ff")),
    (WORKS, HOOK, ("4c5060", "808898", "c4ccd4"), ("d89020", "ffdc64", "fffce0")),
    (CAGE, CUFF, ("4c2c40", "84586c", "c49498"), ("d04818", "ff9430", "fff0a0")),
    (SHIP, HOOK, ("6c4420", "a87430", "e4b458"), ("d08828", "ffc850", "fffadc")),
]

def rgb(text):
    return tuple(bytes.fromhex(text)) + (255,)

def draw(rows, inks):
    """Accroche en haut, au milieu ; puis son contour."""
    img = Image.new("RGBA", (WIDTH, HEIGHT))
    left = (WIDTH - max(map(len, rows))) // 2
    for y, row in enumerate(rows):
        for x, c in enumerate(row):
            if c != ".":
                img.putpixel((left + x, y), inks[c])
    out = img.copy()
    for x in range(1, WIDTH - 1):
        for y in range(HEIGHT - 1):
            near = [(x + 1, y), (x - 1, y), (x, y + 1)] + [(x, y - 1)] * (y > 0)
            if not img.getpixel((x, y))[3] and any(img.getpixel(one)[3] for one in near):
                out.putpixel((x, y), INK)
    return out

def line(lantern, end, metal, fire):
    dark, middle, light = map(rgb, metal)
    low, flame, heart = map(rgb, fire)
    inks = {"d": dark, "m": middle, "h": light, "g": low, "l": flame, "w": heart}
    # La flamme baisse un peu.
    dim = inks | {"l": tuple((a + b) // 2 for a, b in zip(low, flame)), "w": flame}
    return [draw(FACE, inks), draw(SIDE, inks), draw(BOLT, inks), draw(lantern, inks), draw(lantern, dim), draw(end, inks)]

if __name__ == "__main__":
    lines = [line(*world) for world in WORLDS]
    sheet = Image.new("RGBA", ((WIDTH + 2) * len(lines[0]), (HEIGHT + 2) * len(lines)))
    for y, images in enumerate(lines):
        for x, img in enumerate(images):
            sheet.paste(img, ((WIDTH + 2) * x + 1, (HEIGHT + 2) * y + 1))
    sheet.save("assets/chains.png", optimize=True)
    print(f"Chaines dans assets/chains.png : {sheet.size}")
