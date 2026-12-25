"""Genere assets/pets.png (pip install pillow) : les compagnons de la boutique.
Une ligne par compagnon, dans l'ordre de src/shop.rs. Dessines tournes vers la
gauche, puis retournes : comme le renard, ils regardent a droite."""
from PIL import Image, ImageOps

INK = (35, 25, 40, 255)

def rgb(text):
    return tuple(int(text[i:i + 2], 16) for i in (0, 2, 4)) + (255,)

def animal(rows, colors):
    """14 pixels de large et de haut ; le contour est ajoute autour."""
    colors = {"k": INK, "r": rgb("e63c46"), **{key: rgb(value) for key, value in colors.items()}}
    inside = Image.new("RGBA", (16, 16))
    for y, row in enumerate(rows):
        for x, c in enumerate(row):
            if c != ".":
                inside.putpixel((x + 1, y + 1), colors[c])
    out = Image.new("RGBA", (16, 16))
    for x in range(16):
        for y in range(16):
            near = [(x, y), (x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)]
            if any(0 <= i < 16 and 0 <= j < 16 and inside.getpixel((i, j))[3] for i, j in near):
                out.putpixel((x, y), INK)
    out.alpha_composite(inside)
    return ImageOps.mirror(out)

def stack(*parts):
    """Pose des morceaux (x, y, lignes) l'un sur l'autre, dans 14x14 lettres."""
    grid = [["."] * 14 for _ in range(14)]
    for x0, y0, rows in parts:
        for y, row in enumerate(rows):
            for x, c in enumerate(row):
                if c != ".":
                    assert 0 <= x0 + x < 14 and 0 <= y0 + y < 14, (x0 + x, y0 + y, rows)
                    grid[y0 + y][x0 + x] = c
    return ["".join(row) for row in grid]

def swap(rows, **letters):
    """Les memes lignes, avec d'autres lettres : des yeux fermes, par exemple."""
    return ["".join(letters.get(c, c) for c in row) for row in rows]

def silhouette(rows, letter):
    return ["".join("." if c == "." else letter for c in row) for row in rows]

# Les images d'une ligne, dans l'ordre de `image` dans src/pet.rs : marche x4,
# debout x2, clignement, assis x2, sieste x2, saut, chute.
COUNT = 13

# Tous (sauf ceux qui volent) ont un collier rouge : on ne les confond pas avec
# les animaux des niveaux.
def four_legs(head, trunk, tails, y=4, **colors):
    """Chien, chat, renardeau : `b` le poil, `w` le poitrail, `d` les pattes.
    `tails` : basse, milieu, haute, chacune (x, y, lignes)."""
    low, middle, high = tails
    closed = swap(head, k="e")
    shadow = silhouette(head, "e")  # detache la tete du dos
    def stand(legs, tail, nod=0, face=head):
        return stack(tail, (0, y + nod, face), (0, 9, trunk), (0, 13, [legs]))
    def sit(tail, face=head):
        return stack((tail[0], tail[1] + 3, tail[2]), (0, y, face), (0, 9, [
            "..rrrrb.......", "..wwbbbb......", "..wwbbbbbb....", "..wwbbbbbbb...", "..dd.bbdddb..."]))
    def sleep(breath):
        mound = [".......bbbb...", ".....bbbbbbbb.", ".....bbbbbbbbb"]
        return stack((0, 10 - breath, mound), (0, 13, [".....bbbbbbbbb"]), (0, 12, [".....bbbbbbbbb"]),
                     (1, 14 - len(head), shadow), (0, 14 - len(head), closed), (6, 13, ["wwbbbb"]))
    return [animal(image, colors) for image in [
        stand("..dd..dd.dd.dd", middle), stand("...dd.d..ddd..", high, 1),
        stand("....ddd...ddd.", middle), stand("...d.dd..dd.d.", low, 1),
        stand("..dd.dd..dd.dd", middle), stand("..dd.dd..dd.dd", high),
        stand("..dd.dd..dd.dd", middle, 0, closed),
        sit(low), sit(middle), sleep(0), sleep(1),
        stand(".dd........ddd", low), stand("..dd......dd..", high)]]

def rabbit(**colors):
    up = [".....cc.cc....", ".....cp.cp....", ".....cp.cp...."]
    face = [".ccccc........", ".kcccc........", "pccccc........"]
    asleep = swap(face, k="C")
    ears = ["cc.cc.", "cp.cp.", "cp.cp."]
    back = ["..cc.cc", ".cp.cp."]
    trunk = ["..rrrrccccc...", "..ccccccccccw.", "..cccccCCcccw.", "..ccccCcccc..."]
    def stand(top, face, legs="..cc..cccc....", bend=0):
        x, y, rows = top
        return stack((x, y, rows), (1, 6 + bend, [r[1:] for r in face]),
                     (0, 9 + bend, trunk[:4 - bend]), (0, 13, [legs]))
    tall, slanted = (3, 3, ears), (3, 4, back)
    leap = lambda y: stack((3, y, back), (0, y + 2, face), (0, y + 5, [
        "..rrrrccccc...", ".cccccccCCccw.", "cc..ccccCcccc.", "c.........ccc."]))
    flop = (4, 4, ["cc....", "cpccc.", "....pc"])
    sleep = lambda breath: stack((0, 10 - breath, ["......cccccc..", "....ccccccccc.", "...cccccccccww"]),
                                 (0, 12, ["....ccccccccww", "...ccccccccc.."]), (1, 11, silhouette(face, "C")), (0, 11, asleep),
                                 (4, 10, ["ccccc", ".pppc"]))
    return [animal(image, colors) for image in [
        stand((3, 4, ears), face, bend=1), leap(4), leap(3), stand((3, 5, back), face, bend=1),
        stand(tall, face), stand(flop, face), stand(tall, asleep),
        stand(tall, face, "..cc.ccccc...."), stand(flop, face, "..cc.ccccc...."),
        sleep(0), sleep(1), leap(3), stand((3, 3, ears), face, ".cc.....ccc...")]]

def penguin(**colors):
    head = [".dddd.", "dwwwwd", "wkwwkw", "wwyyww"]
    asleep = swap(head, k="g")
    trunk = ["..rrrr..", ".gggggg.", ".glllgg.", ".glllgg.", ".glllgg.", ".gllllg."]
    down, out, up = ["g", "g", "g"], ["g.", "gg", ".g"], ["g.", "g.", "gg"]
    def bird(lean, wing, feet="yy..yy", face=head, sink=0):
        wings = {"down": [(2, 10, down), (9, 10, down)], "out": [(1, 9, ["g.", "gg"]), (9, 9, [".g", "gg"])],
                 "up": [(1, 7, up), (9, 7, [".g", ".g", "gg"])]}[wing]
        return stack((2, 8 + sink, trunk[:5 - sink + 0]), *wings,
                     (3 + lean, 4 + sink, face), (3, 13, [feet]))
    return [animal(image, colors) for image in [
        bird(-1, "out", "yy...."), bird(0, "down", ".yyyy."), bird(1, "out", "....yy"),
        bird(0, "down", ".yyyy."),
        bird(0, "down"), bird(0, "out"), bird(0, "down", face=asleep),
        bird(0, "down", "yyllyy", sink=1), bird(0, "out", "yyllyy", sink=1),
        bird(0, "down", "yyllyy", asleep, 1), bird(-1, "down", "yyllyy", asleep, 2),
        bird(0, "up", "yy..yy"), bird(0, "up", ".yyyy.")]]

def flying(wings, asleep, blink, colors):
    """Ils volent toujours, sauf pour dormir : 4 battements d'ailes."""
    fly = [animal(image, colors) for image in wings]
    rest = [animal(image, colors) for image in asleep]
    blink = animal(blink, colors)
    return fly + [fly[0], fly[1], blink, fly[0], fly[1]] + rest + [fly[1], fly[0]]

def owl(**colors):
    body = ["bb.bb.", "bbbbbb", "yybyyb", "kybkyb", "bbobbb", "cbcbcb", "bcbcb.", ".o.o.."]
    asleep = swap(body, y="b")
    high = [(0, 3, ["bb...", ".bbb.", "..bbb"]), (9, 3, ["...bb", ".bbb.", "bbb.."])]
    flat = [(0, 6, ["bbbbb", ".bbbb"]), (9, 6, ["bbbbb", "bbbb."])]
    low = [(1, 7, ["..bb", ".bbb", "bbb.", "b..."]), (9, 7, ["bb..", "bbb.", ".bbb", "...b"])]
    def bird(wings, y, face=body):
        return stack(*wings, (4, y, face))
    folded = [(3, 10, ["b", "b"]), (10, 10, ["b", "b"])]
    return flying([bird(high, 4), bird(flat, 3), bird(low, 3), bird(flat, 4)],
                  [bird(folded, 6, asleep), bird([(3, 9, ["b", "b", "b"]), (10, 9, ["b", "b", "b"])], 6, asleep)],
                  bird(high, 4, asleep), colors)

def ghost(**colors):
    head = ["..mmmmm...", ".mmmmmmm..", "mmmmmmmmm.", "mkmmkmmmm.", "mkmmkmmmm.",
            "pmmmmpmmm.", "mmkkmmmmm.", "mmmmmmmmMM", "mmmmmmmmMM"]
    closed = head[:3] + ["mmmmmmmmm."] + head[4:]
    asleep = closed[:6] + ["mmmkmmmmm."] + closed[7:]
    hems = [["mm.mmm.mM.", "m...m...M."], ["mmm.mmm.M.", ".m...m...M"],
            [".mmm.mmmM.", "..m...m..."], ["m.mmm.mmM.", "...m...m.M"]]
    def spook(step, face=head):
        return stack((1, 3, face), (1, 12, hems[step]))
    return flying([spook(i) for i in range(4)], [spook(0, asleep), spook(2, asleep)],
                  spook(0, closed), colors)

def dragon(**colors):
    body = ["..h.h.........", ".tttt.........", ".tkttt........", "tttttt........", ".tttttttttt...",
            "...yytttttt...", "...yyyttttt...", "....yytttt....", "....tt..tt...."]
    asleep = swap(body, k="y")
    tails = [(10, 9, ["tt..", ".ttt", "..tt"]), (10, 8, [".ttt", "ttt."]), (10, 8, ["..tt", "ttt.", "t..."]),
             (10, 9, ["ttt.", ".ttt"])]
    wings = [(6, 3, [".pp..pp", ".ppppp.", "..ppp..", "..pp..."]), (7, 6, ["..ppppp", "ppppp..", ".pp...."]),
             (6, 9, ["ppppp..", ".ppppp.", "..ppp..", "...p..."]), (7, 6, ["..ppppp", "pppppp.", ".pp...."])]
    def fly(step, face=body):
        return stack(tails[step], (0, 5, face), wings[step])
    def sleep(breath):
        head = ["..h.h.", ".tttt.", ".tyttt", "tttttt"]
        return stack((4, 9 - breath, ["..tttttt..", ".tttttttt.", "tttttttttt"]), (4, 11, ["tttttttttt", "tttttttttt"]),
                     (6, 9 - breath, [".ppppp.", "ppppp..", ".pp...."]), (1, 10, silhouette(head, "T")), (0, 10, head), (7, 13, ["ttttttt"]))
    return flying([fly(i) for i in range(4)], [sleep(0), sleep(1)], fly(0, asleep), colors)

DOG = ["..bbbb", ".bwwbbB", ".wkwbBB", "nwwwbBB", ".wwwwBb"]
CAT = [".b...b", ".bb.bb", ".bbbbb", ".kbbkb", ".wpwbb"]
FOX = [".b...b", ".bb.bb", ".bbbbb", ".kbbkb", "nwwwwb"]

PETS = [
    four_legs(DOG, ["..rrrrbbbbbb..", "..wwbbbbbbbb..", "..wwwbbbbbbb..", "..wwwwwbbbb..."],
              [(11, 8, ["..b", "bb."]), (11, 6, [".b", "bb", "b."]), (10, 5, [".b", ".b", "bb", "b."])],
              b="c88246", B="8c5230", w="fff8e8", n="50384a", e="8c5230", d="dca064"),
    four_legs(CAT, ["..rrrrbbbbbb..", "..wbbBbbBbbb..", "..wwbBbbBbbb..", "..wbbbbbbbbb.."],
              [(10, 8, ["...b", ".bbb", "bb.."]), (11, 5, [".b.", "..b", "..b", ".bb", "bb."]),
               (11, 4, ["bb.", "b..", "b..", "bb.", ".b."])],
              b="96a0b9", B="6e7896", w="f0f5ff", p="ff96aa", e="5a6482", d="aab4c8"),
    rabbit(c="f5dcb4", C="d2aa7d", p="ff96aa", w="ffffff"),
    four_legs(FOX, ["..rrrrbbbbbb..", "..wbbbbbbbbb..", "..wwbbbbbbbb..", "...bbbbbbbbb.."],
              [(10, 8, ["..ww", ".bbw", "bbb."]), (10, 6, [".w.", "www", "bww", "bb."]),
               (9, 5, [".w..", "www.", "wwb.", ".bb.", ".bb."])],
              b="ffaa50", w="fff8e8", n="50384a", e="c8783c", d="78463c"),
    penguin(d="3c4164", w="ffffff", y="ffa62e", g="96a0b9", l="d7def0"),
    owl(b="a06e46", c="f0d7aa", y="ffe15a", o="ff963c"),
    ghost(m="b4f5dc", M="78d2b4", p="ff96b4"),
    dragon(t="3cb4b4", T="288c91", y="ffeba0", p="ff9650", h="fff8e8"),
]
assert all(len(images) == COUNT for images in PETS)
# Une marge transparente d'un pixel entoure chaque case.
sheet = Image.new("RGBA", (18 * COUNT, 18 * len(PETS)))
for y, frames in enumerate(PETS):
    for x, frame in enumerate(frames):
        sheet.paste(frame, (18 * x + 1, 18 * y + 1))
sheet.save("assets/pets.png")
print(f"{len(PETS)} compagnons dans assets/pets.png")
