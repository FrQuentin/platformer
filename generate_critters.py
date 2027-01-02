"""Dessine les petites betes qui detalent (pip install pillow) : critters.png (voir
src/critter.rs). Deux lignes par bete : le lezard, le crabe, la souris. En colonnes :
au repos, autrement, deux images de course, elle plonge, elle guette, puis son trou."""
from PIL import Image

WIDTH, HEIGHT = 16, 11
INK = (58, 34, 52, 255)
# Toutes vers la droite, les pattes sur la derniere ligne. g : le corps, d : son
# ombre, h : sa lumiere, e : l'oeil, p : une autre couleur.
LIZARD = [
    ["..........gg..", "........ghgeg.", "t....hhghggg..", ".ttgggggddd...", ".....d...d...."],
    ["..........gg..", ".........ggeg.", "........ggpp..", "t....hghgg....", ".ttgggddd.....", ".....d...d...."],
    ["..........gg..", "tt...hghggheg.", "..tggggggggg..", "....d.dd...d.."],
    ["..........gg..", ".t...hghggheg.", "t.tggggggggg..", ".....d.d.dd..."],
    ["..............", "t.............", ".tt..hg.......", "...tggdd......", "....d.dd......"],
    ["......gg......", ".....ggeg.....", ".....gggg....."],
]
CRAB = [
    ["...t..t...", "gg.h..h.gg", "g.ghhggg.g", ".gggggggg.", "..dddddd..", ".d.d..d.d."],
    ["gg.t..t.gg", "g..h..h..g", ".gghhgggg.", "..gggggg..", "..dddddd..", ".d.d..d.d."],
    ["...t..t...", "gg.h..h...", "g.ghhggggg", ".gggggggg.", "..dddddd..", "d..d.d..d."],
    ["...t..t...", "...h..h.gg", "ggghhggg.g", ".gggggggg.", "..dddddd..", ".d..d.d..d"],
    ["..........", ".gg....gg.", ".g.ghhg.g.", "..dddddd.."],
    ["..t..t..", "..h..h..", "..gghg.."],
]
MOUSE = [
    ["......pg....", "......hgg...", "......ggeg..", ".....gghhp..", "t...ggghd...", ".t..gggdd...", "..ttdd.dd..."],
    ["......pg....", "......hgg...", "......ggegp.", ".....gghh...", "t...gggdd...", ".t..gggdd...", "..ttdd.dd..."],
    ["........pg...", "...hhhhhgeg..", "..ggggggggggp", "ttdggdddgg...", "..d.......d.."],
    ["........pg...", "...hhhhhgeg..", "tgggggggggggp", ".tdggdddgg...", "....dd..dd..."],
    ["............", "t...hhg.....", ".t.ggggg....", "..tgggdd....", "...dd......."],
    ["...pg.pg..", "...ggggg..", "...gegeg..", "....gpg..."],
]
# Le corps, l'ombre, la lumiere, l'oeil, l'autre couleur, la queue.
BEASTS = [
    (LIZARD, [("7aa83c", "4c7434", "c8dc64", "1c1424", "f0a03c", "5c8c38"), ("4ca8a0", "2c7480", "a0e8c8", "1c1424", "f4c850", "3c8c90")]),
    (CRAB, [("f4703c", "b83c34", "ffb878", "1c1424", "ffffff", "ffffff"), ("e85878", "a83460", "ffa8b8", "1c1424", "ffffff", "ffffff")]),
    (MOUSE, [("cabed0", "9488a8", "f6f0f8", "1c1424", "ffb4c0", "f4a0ac"), ("d09c70", "9c6c4c", "f8d4a8", "1c1424", "ffb4c0", "f0a09c")]),
]
# Le trou, vu de biais : o, le noir, r, son bord devant, c, derriere.
HOLE = ["..ccccc..", ".cooooocc", "cooooooor", ".rrrrrrr."]
# Par monde : derriere, devant, et le fond. Pas trop noir : ce n'est pas un piege.
RIMS = [("bc8a4a", "f4d490", "7c5030"), ("c8a262", "fff0bc", "94703c"), ("5c3448", "b07080", "2c1628")]

def rgb(text):
    return tuple(bytes.fromhex(text)) + (255,)

def place(rows, inks, edge=True):
    """Au milieu, pose en bas ; puis son contour."""
    img = Image.new("RGBA", (WIDTH, HEIGHT))
    wide = max(map(len, rows))
    left, top = (WIDTH - wide) // 2, HEIGHT - len(rows) - int(edge)
    for y, row in enumerate(rows):
        for x, c in enumerate(row):
            if c != ".":
                img.putpixel((left + x, top + y), inks[c])
    out = img.copy()
    for x in range(WIDTH * edge):
        for y in range(HEIGHT):
            near = [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]
            if not img.getpixel((x, y))[3] and any(0 <= a < WIDTH and 0 <= b < HEIGHT and img.getpixel((a, b))[3] for a, b in near):
                out.putpixel((x, y), INK)
    return out

def line(beast, colors, rim):
    inks = dict(zip("gdhept", map(rgb, colors)))
    hole = dict(zip("cro", map(rgb, rim)))
    return [place(rows, inks) for rows in beast] + [place(HOLE, hole, edge=False)]

if __name__ == "__main__":
    lines = [line(beast, colors, rim) for (beast, looks), rim in zip(BEASTS, RIMS) for colors in looks]
    sheet = Image.new("RGBA", ((WIDTH + 2) * len(lines[0]), (HEIGHT + 2) * len(lines)))
    for y, images in enumerate(lines):
        for x, img in enumerate(images):
            sheet.paste(img, ((WIDTH + 2) * x + 1, (HEIGHT + 2) * y + 1))
    sheet.save("assets/critters.png", optimize=True)
    print(f"Petites betes dans assets/critters.png : {sheet.size}")
