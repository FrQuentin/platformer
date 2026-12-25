"""Genere assets/pets.png (pip install pillow) : les compagnons de la boutique.
Une ligne par compagnon, dans l'ordre de src/shop.rs, et deux images : debout,
puis un pas (ou un battement d'ailes). Dessines tournes vers la gauche, puis
retournes : comme le renard, ils regardent a droite."""
from PIL import Image, ImageOps

INK = (35, 25, 40, 255)

def rgb(text):
    return tuple(int(text[i:i + 2], 16) for i in (0, 2, 4)) + (255,)

def animal(rows, colors):
    """14 pixels de large, pose en bas ; le contour est ajoute autour."""
    assert all(len(row) == 14 for row in rows), [row for row in rows if len(row) != 14]
    colors = {"k": INK, "r": rgb("e63c46"), **{key: rgb(value) for key, value in colors.items()}}
    inside = Image.new("RGBA", (16, 16))
    for y, row in enumerate(rows):
        for x, c in enumerate(row):
            if c != ".":
                inside.putpixel((x + 1, y + 15 - len(rows)), colors[c])
    out = Image.new("RGBA", (16, 16))
    for x in range(16):
        for y in range(16):
            near = [(x, y), (x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)]
            if any(0 <= i < 16 and 0 <= j < 16 and inside.getpixel((i, j))[3] for i, j in near):
                out.putpixel((x, y), INK)
    out.alpha_composite(inside)
    return ImageOps.mirror(out)

def pet(first, second, **colors):
    return [animal(first, colors), animal(second, colors)]

# Tous (sauf ceux qui volent) ont un collier rouge : on ne les confond pas avec
# les animaux des niveaux.
DOG = ["..bbbb........", ".bwwbbB.......", ".wkwbBB.....b.", "nwwwbBB....bb.", ".wwwwBb....b..",
       "..rrrrbbbbbb..", "..wwbbbbbbbb..", "..wwwbbbbbbb..", "..wwwwwbbbb..."]
CAT = [".g...g........", ".gg.gg......g.", ".ggggg.......g", ".kggkg.......g", ".wpwgg......gg",
       "..rrrr.....gg.", "..wggGggGggg..", "..wwgGggGggg..", "..wggggggggg.."]
FOX = [".o...o........", ".oo.oo........", ".ooooo......w.", ".kookoo....www", "nwwwwo.....oww",
       "..rrrr....ooo.", "..wooooooooo..", "..wwoooooooo..", "...ooooooooo.."]
CHICK = ["...dddd.......", "..dwwwwd......", "..wkwwkw......", "..wwyyww......", "...rrrr.......",
         "..gggggg......", ".ggllllggg....", ".gglllllgg....", ".gglllllgg....", "..glllllg....."]
GHOST = ["...mmmmm......", "..mmmmmmm.....", ".mmmmmmmmm....", ".mkmmkmmmm....", ".mkmmkmmmm....",
         ".pmmmmpmmm....", ".mmkkmmmmm....", ".mmmmmmmmMM...", ".mmmmmmmmMM..."]
DRAGON = ["..h.h..pp..pp.", ".tttt..ppppp..", ".tkttt..ppp...", "tttttt..pp....", ".tttttttttt...",
          "...yyttttttt..", "...yyytttttttt", "....yytttt..tt", "....tt..tt...."]

PETS = [
    pet(DOG + ["..ww.ww..bb.bb"], DOG + ["...www....bbb."], b="c88246", B="8c5230", w="fff8e8", n="50384a"),
    pet(CAT + ["..gg.gg.gg.gg."], CAT + ["...ggg...ggg.."], g="96a0b9", G="6e7896", w="f0f5ff", p="ff96aa"),
    pet(["...cc.cc......", "...cp.cp......", "...cp.cp......", "..ccccc.......", "..kcccc.......",
         ".pccccc.......", "..rrrrccccc...", "..ccccccccccw.", "..cccccCCcccw.", "..ccccCcccc...",
         "..cc..cccc...."],
        [".....cc.cc....", "....cp.cp.....", "..cccccp......", "..kcccc.......", ".pccccccccc...",
         "..rrrrcccccc..", "..ccccccCCccw.", ".cc.ccccCccc..", ".c.......ccc..", ".............."],
        c="f5dcb4", C="d2aa7d", p="ff96aa", w="ffffff"),
    pet(FOX + ["...dd.d...d.dd"], FOX + ["...ddd....ddd."], o="ffaa50", w="fff8e8", n="50384a", d="78463c"),
    pet(CHICK + ["..yy..yy......"], CHICK + ["...yyyy......."], d="3c4164", w="ffffff", y="ffa62e",
        g="96a0b9", l="d7def0"),
    pet(["bb........bb..", ".bbb.bb.bbb...", "..bbbbbbbb....", "..byybyyb.....", "..bkybkyb.....",
         "..bbbobbb.....", "...cbcbc......", "...bcbcb......", "....o.o.......", ".............."],
        ["...bb.bb......", "..bbbbbbb.....", "..byybyyb.....", ".bbkybkybb....", ".bbbbobbbb....",
         "bb.cbcbc.bb...", "b..bcbcb..b...", "....o.o.......", "..............", ".............."],
        b="a06e46", c="f0d7aa", y="ffe15a", o="ff963c"),
    pet(GHOST + [".mm.mmm.mM....", ".m...m...M...."], GHOST + ["..mmm.mmmM....", "...m...m......"],
        m="b4f5dc", M="78d2b4", p="ff96b4"),
    pet(DRAGON, ["..h.h.........", ".tttt.........", ".tkttt........", "tttttt........", ".tttttttttt...",
                 "...yytppptttt.", "...yyyppppp.tt", "....yypppp....", "....tt.pp....."],
        t="3cb4b4", y="ffeba0", p="ff9650", h="fff8e8"),
]
# Une marge transparente d'un pixel entoure chaque case.
sheet = Image.new("RGBA", (18 * 2, 18 * len(PETS)))
for y, frames in enumerate(PETS):
    for x, frame in enumerate(frames):
        sheet.paste(frame, (18 * x + 1, 18 * y + 1))
sheet.save("assets/pets.png")
print(f"{len(PETS)} compagnons dans assets/pets.png")
