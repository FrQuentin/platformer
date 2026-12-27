"""Genere assets/foes.png, slime.png et rover.png (pip install pillow) : les
ennemis de chaque monde. Ils regardent a gauche. Une ligne par monde, dans
l'ordre de `Theme` (src/level.rs) ; sur chaque ligne, un ennemi par
comportement, dans l'ordre de `Kind` (src/enemy.rs), en quinze images : voir
`frames`. La derniere ligne contient le reste : la graine, et le pingouin qui
glisse. Apres un changement, relancer aussi generate_previews.py et
generate_achievements.py."""
import math

from PIL import Image, ImageDraw, ImageOps

def rgb(text):
    return tuple(int(text[i:i + 2], 16) for i in (0, 2, 4)) + (255,)

def mix(color, other, part):
    return tuple(round(a + (b - a) * part) for a, b in zip(color[:3], other)) + (255,)

INK = rgb("231928")
# Lettres communes : encre, blanc, truffe, joue.
PAL = {"k": INK, "w": rgb("fff8e8"), "n": rgb("37283c"), "u": rgb("ff96a0")}

def animal(rows, colors):
    """14 pixels de large, pose sur le bas. Le contour est ajoute autour ; le
    haut de chaque volume prend la lumiere, le bas et le dos sont a l'ombre."""
    assert all(len(r) == 14 for r in rows), [r for r in rows if len(r) != 14]
    assert len(rows) <= 15, len(rows)
    colors = {**PAL, **colors}
    grid = ["." * 16] * (15 - len(rows)) + ["." + row + "." for row in rows] + ["." * 16]
    at = lambda x, y: grid[y][x] if 0 <= x < 16 and 0 <= y < 16 else "."
    out = Image.new("RGBA", (16, 16))
    for y in range(16):
        for x in range(16):
            c = at(x, y)
            near = [at(x, y - 1), at(x, y + 1), at(x - 1, y), at(x + 1, y)]
            if c == ".":
                if any(n != "." for n in near):
                    out.putpixel((x, y), INK)
                continue
            color = colors[c]
            # Ni l'encre, ni le blanc d'un oeil.
            if c not in "kn" and not (c == "w" and "k" in near):
                if near[0] == ".":
                    color = mix(color, (255, 245, 200), 0.32)
                elif near[1] == "." or near[3] == ".":
                    color = mix(color, (70, 30, 85), 0.24)
            out.putpixel((x, y), color)
    return out

def shut(rows):
    """Les yeux fermes : l'oeil prend la couleur d'a cote, il reste un trait."""
    out = [list(row) for row in rows]
    for y, row in enumerate(rows):
        for x, c in enumerate(row):
            if c != "k":
                continue
            below = y + 1 < len(rows) and rows[y + 1][x] == "k"
            near = [n for n in (row[x + 1:x + 3] + row[max(x - 2, 0):x][::-1]) if n not in "kw."]
            if (below or not (y and rows[y - 1][x] == "k")) and near:
                out[y][x] = near[0]
                for side in (x - 1, x + 1):  # et le reflet
                    if 0 <= side < 14 and row[side] == "w":
                        out[y][side] = near[0]
    return ["".join(row) for row in out]

def body_lines(img):
    """La hauteur du dessin, et les lignes du corps, de la plus banale a celle
    qui se remarque le plus."""
    box = img.getbbox()
    lines = [[img.getpixel((x, y)) for x in range(16)] for y in range(16)]
    height = box[3] - box[1]
    body = range(box[1] + height * 2 // 5, box[3] - 3)
    return box, sorted(body, key=lambda y: sum(a != b for a, b in zip(lines[y], lines[y + 1])))

def crouch(img, count=1):
    """Il se tasse : on retire les lignes qui se remarquent le moins."""
    for _ in range(count):
        gone = body_lines(img)[1][0]
        out = Image.new("RGBA", (16, 16))
        out.paste(img.crop((0, 0, 16, gone)), (0, 1))
        out.paste(img.crop((0, gone + 1, 16, 16)), (0, gone + 1))
        img = out
    return img

def rise(img):
    """Il se redresse : une ligne du corps en double, s'il y a la place."""
    box, lines = body_lines(img)
    if box[1] == 0:
        return img
    out = Image.new("RGBA", (16, 16))
    out.paste(img.crop((0, 1, 16, lines[0] + 1)), (0, 0))
    out.paste(img.crop((0, lines[0], 16, 16)), (0, lines[0]))
    return out

def move(img, x, y):
    """Le deplace, sans le couper."""
    box = img.getbbox()
    x, y = max(-box[0], min(16 - box[2], x)), max(-box[1], min(16 - box[3], y))
    out = Image.new("RGBA", (16, 16))
    out.paste(img, (x, y))
    return out

def nod(img, x):
    """La tete et le haut du corps penchent d'un pixel."""
    box = img.getbbox()
    if box[0] + x < 0 or box[2] + x > 16:
        return img
    middle = (box[1] + box[3]) // 2
    out = img.copy()
    out.paste((0, 0, 0, 0), (0, 0, 16, middle))
    out.paste(img.crop((0, 0, 16, middle)), (x, 0))
    return out

def flat(img):
    """L'ennemi ecrase : aplati contre le sol."""
    box = img.getbbox()
    small = img.crop((0, box[1], 16, box[3])).resize((16, 5), Image.NEAREST)
    out = Image.new("RGBA", (16, 16))
    out.paste(small, (0, 11))
    return out

# Meme ordre que `foe` dans src/art.rs.
COUNT = 15

def frames(a, b, asleep, flies=False):
    """a et b : ses deux pas, ou ses ailes en haut et en bas. Dans l'ordre :
    bouger x6, se reposer x4, monter, retomber, prendre son elan x2, ecrase."""
    if flies:
        # Il monte quand ses ailes descendent.
        cycle = [a, move(a, 0, 1), move(b, 0, 1), b, move(b, 0, -1), move(a, 0, -1)]
    else:
        cycle = [a, crouch(a), nod(rise(b), -1), b, crouch(b), nod(rise(a), -1)]
    low = crouch(a, 2)
    return cycle + [a, crouch(a), crouch(asleep), a, rise(b), crouch(b),
                    nod(low, 1), move(low, 1, 0), flat(asleep)]

def beast(first, second, flies=False, **colors):
    colors = {key: rgb(value) if isinstance(value, str) else value for key, value in colors.items()}
    return frames(animal(first, colors), animal(second, colors), animal(shut(first), colors), flies)

def family(default, first, second, extra=lambda c: {}, flies=False, change=lambda images: images):
    """Un ennemi present dans plusieurs mondes, a leurs couleurs."""
    def make(**colors):
        colors = {key: rgb(value) for key, value in {**default, **colors}.items()}
        return change(beast(first, second, flies, **{**extra(colors), **colors}))
    return make

SLIME = [".....gggg.....", "...gggggggg...", "..glgggggggg..", ".gllgggggggGg.", ".gkwgggkwggGg.",
         ".gkkgggkkgggG.", "gukkgggkkuggGG", "ggggkkkggggGGG", "ggggggggggGGGG", ".gggggggGGGGG."]
SLIME_WIDE = ["....ggggg.....", "..ggggggggg...", ".glgggggggggg.", "gllggggggggGgg", "gkwgggkwgggGgg",
              "gkkgggkkggggGG", "ukkgggkkugggGG", "gggkkkgggggGGG", ".ggggggggGGGG."]
slime = beast(SLIME, SLIME_WIDE, g="5fc850", G="3c9b4b", l="e6ffc8", u="8ce66e")

HEDGEHOG = ["......b..b....", "...b..bb.bb.b.", "...bbBbbBbbBb.", "..bBbbBbbBbbbb", "..bbbBbbBbbBb.",
            ".ffbBbbBbbBbbb", ".ffffbBbbBbbb.", ".fkfffbbBbbBbb", "ffkfffbBbbBbb.", "nfuuffffbbbbb.",
            ".fffffffffbb.."]
hedgehog = family(dict(b="a0683c", B="5e3a28", f="f0c898"),
                  HEDGEHOG + ["..dd.dd..dd.dd"], HEDGEHOG + ["...dddd.dddd.."],
                  lambda c: {"d": mix(c["f"], (90, 40, 60), 0.45), "u": mix(c["f"], (255, 90, 110), 0.4)})

frog = family(dict(g="4688e6", G="2c5ab4", y="ffe08c"), [
    "..gg....gg....", ".gwwg..gwwg...", ".wkkwggwkkwg..", ".wkkwggwkkwgg.", ".gggggggggggg.",
    "ggggggggggggg.", "GnnnnnnnnnnGg.", "gyyyyyyyyygggg", ".yyyyyyyygGGgg", ".yyyyyyygGggGg",
    "..yyyyyygGgggg", ".ggg.gg.ggggg.",
], [
    "..gg....gg....", ".gwwg..gwwg...", ".wkkwggwkkwg..", ".wkkwggwkkwg..", "ggggggggggggg.",
    "GnnnnnnnnnGgg.", ".yyyyyyyygggg.", "..yyyyyygggGg.", ".gg.yyyy.ggGgg", ".gg.......ggGg",
    "gg.........gg.", "...........ggg",
])

STEM = [".....gg.......", ".g...gg...g...", ".ggg.gg.ggg...", "..gGgggggG....", "...gggggg....."]
def spitter(images):
    """La plante ne marche pas : elle se balance, gonfle la bouche ouverte, puis
    recule quand la graine part (a la place du saut)."""
    calm, wide = images[0], images[3]
    images[:6] = [calm, nod(calm, -1), calm, calm, nod(calm, 1), calm]
    images[6:10] = [calm, nod(calm, -1), crouch(calm), nod(calm, 1)]
    images[10:14] = [nod(crouch(wide, 2), 1), nod(crouch(wide), 1), wide, nod(rise(wide), 1)]
    return images

plant = family(dict(r="e03c5a", R="a8243c", g="5fc850", G="2d873c", y="ffcd28"), [
    "....rrrr......", "..rrrrwrrr....", ".rrwrrrrrrr...", ".rrrrrrrwrrr..", "llllllrrrrrr..",
    "nnnnnnlrrwrr..", "lllllllrrrrR..", ".rrwrrrrrrR...", "..rrrrrrRR....",
] + STEM, [
    "....rrrr......", "..rrrrwrrr....", "lllrrrrrrrr...", "lwnwlrrrwrrr..", "nnnnnlrrrrrr..",
    "nnyynlrrrwrr..", "nyyyylrrrrrR..", "nnnnnlrwrrrR..", "lwnwlrrrrrR...", "lllrrrrrRR....",
] + STEM, lambda c: {"l": mix(c["r"], (255, 250, 235), 0.6)}, change=spitter)

BEETLE = [".........ccc..", "......ccccccc.", "H....cchhcCccc", "HH..cchhccCccc", ".HH.chccccCccc",
          ".dHHcccccccCcc", "dddHcccccccCcc", "dkwdcccccccCcc", "dkkdcccccccCcC", ".dddCCCCCCCCC."]
beetle = family(dict(c="7a6ed2", C="4c409c", h="c8c0ff", d="5a5078"),
                BEETLE + ["..d..d...d..d.", ".dd.dd..dd.dd."], BEETLE + ["...d..d.d..d..", "..dd.dddd.dd.."],
                lambda c: {"H": mix(c["h"], (255, 240, 200), 0.5)})

BEE = ["..yyyysyyssy..", ".yyyyyssyyssy.", ".ykwyyssyyssnn", ".ykkyyssyyssy.", ".yuuyYssYYss..",
       "...YYYssYYs...", "....n..n......"]
bee = family(dict(y="ffcd28", Y="d2911e", a="d2f0ff"),
             ["......aaa.....", ".....aaaa.aaa.", ".....aaa.aaaa.", "..n...aaaaaa.."] + BEE,
             ["......aaaaaaa.", "..n..aaaaaaaa."] + BEE, lambda c: {"s": rgb("46324f")}, True)

bat = family(dict(p="8c5ac8", P="5a3690", r="ff5a5a"), [
    "pp..........pp", "pPp........pPp", "pPPp.p..p.pPPp", "pPPPppppppPPPp", ".pPPprpprpPPp.",
    ".pPPprpprpPPp.", "..pPppppppPp..", "....pwppwp....", ".....pppp.....", "......pp......",
], [
    "....p....p....", "....pp..pp....", "...pppppppp...", ".pPPprpprpPPp.", "pPPPprpprpPPPp",
    "pPPppppppppPPp", "pPp.pwppwp.pPp", "pP...pppp...Pp", "p.....pp.....p",
], flies=True)

fish = family(dict(o="ff8c3c", O="d2602a"), [
    ".....OOO......", "....ooooo.....", "..ooowwooo..OO", ".okwowwoowoOOo", "ookkoowwoowoo.",
    "oooooowwoowoo.", ".Ooooowwowooo.", "..Ooowwooo.ooO", "....OOoO....OO", "......OO......",
], [
    "....OOO.......", "....ooooo.....", "..ooowwooo.OO.", ".okwowwoowoOo.", "ookkoowwoowoo.",
    "oooooowwoowoo.", ".Ooooowwowooo.", "..Ooowwooo.oO.", "....OOoO...OO.", ".....OO.......",
], flies=True)

UFO = [".....aaaa.....", "...awggggaa...", "..awgkggkgaa..", "..aagkggkgaa..", "..aaggggggaa..",
       ".mmmmmmmmmmmm.", "mmmmmmmmmmmmmm"]
ufo = family(dict(a="a0e6ff", g="78d25a", m="b4bed2", M="6e7896", y="ffe650", r="ff5a78"),
             UFO + ["MyMMrMMyMMrMMy", ".MMMMMMMMMMMM.", "...MMMMMMMM..."],
             UFO + ["MrMMyMMrMMyMMr", ".MMMMMMMMMMMM.", "...MMyyyyMM..."], flies=True)

# La graine qu'elle crache.
SEED = ["....gggg......", "...ghhggg.....", "...ghgggG.....", "...ggggGG.....", "....gGGG......"] + ["." * 14] * 4
seed = animal(SEED, {"g": rgb("b4e650"), "h": rgb("f5ffc8"), "G": rgb("78aa28")})


# --- Les animaux propres a un monde ---
PENGUIN = ["....bbbbb.....", "...bbbbbbb....", "..bwwbbbbbb...", "..bwkwbbbbb...", ".yywwwbbbbb...",
           "yyywwbbbbbbb..", "..bwwwwbbbbb..", "..wwwwwwbBbbb.", "..wwwwwwbBBbb.", "..wwwwwwbBBb..",
           "..wwwwwwbbbb..", "...wwwwbbbb..."]
PENGUIN_COLORS = dict(b="34406e", B="5b6ca6", y="ffa62e")
penguin = beast(PENGUIN + ["..yyy..yyy...."],
                PENGUIN[:6] + ["..bwwwwbbbbbbb", "..wwwwwwbBBbbb", "..wwwwwwbBBb..", "..wwwwwwbbbb.."]
                + PENGUIN[10:] + ["...yyyyyy....."], **PENGUIN_COLORS)
penguin_slide = [animal(rows, {key: rgb(value) for key, value in PENGUIN_COLORS.items()}) for rows in ([
    "...bbbb...bb..", "..bbbbbbbbbb..", ".bwkwbbbBBBbb.", "yyywwbbbbBBbbb", ".yywwwbbbbbbyy",
    "..wwwwwwwwwbyy", "...wwwwwwww...",
], [
    "...bbbb.......", "..bbbbbbbbbb..", ".bwkwbbbbbBbb.", "yyywwbbbbBBBbb", ".yywwwbbbBBbyy",
    "..wwwwwwwwwbyy", "...wwwwwwww...",
])]

SEAL = ["..gggg........", ".gggggg.......", ".gkggkg......g", ".ggkkggg....gg", ".wwwwgggggg.g.",
        ".gwwggggggggg.", "..ggggggggggg.", "..wwggggGGggg."]
seal = beast(SEAL + [".wwwwgGGGggg..", ".GGwwwwGgg....", "GGG...GGG....."],
             SEAL + [".wwwwggGGGgg..", "..wGGwwwGGg...", "..GGG....GGG.."],
             g="c3d2e6", G="8ea3c4")

HARE = ["....gg.gg.....", "....gp.gp.....", "....gp.gp.....", "...ggggg......", "..gggggg......",
        "..gkgggg......", ".pggggggggg...", "..gggggggggg..", "...gggggGGggg.", "...ggggGgggggw",
        "..gg.ggGggggww", "..gggggggggg.."]
HARE_LEAP = ["......gg.gg...", ".....gp.gp....", "...ggggpp.....", "..gggggg......", "..gkggggggg...",
             ".pgggggggggg..", "..gggggggggGww", "..gg.gggggGGww", ".gg....ggggG..", ".g.......ggG..",
             "..........ggg."]
hare = lambda **colors: beast(HARE, HARE_LEAP, **colors)

jerboa = beast([
    "...gg.gg......", "..ggpggp......", "..ggpggp......", "...ggggg......", "..gkgggg......",
    ".pggggggg...B.", "..wgggggg....B", "..wwggggg....B", "...wwgggGg..B.", "....gggGgggB..",
    "...gg.gGg.....", "...ggggg......",
], [
    ".....gg.gg....", "....gpggp.....", "...ggggg......", "..gkgggg......", ".pgggggggg....",
    "..wwggggggg.BB", "..gwwgggggGB..", ".g.gggggGGg...", ".......gg.gg..", "........gg..g.",
    ".........g....",
], g="e6b478", p="ff9c8c", G="b47c46", B="8c5a32")

SCORPION = [".........ooo..", "........oo.oo.", "........r...oo", "............oo", ".oo.........oo",
            "oo.o.......oo.", "o..o.oooo.ooo.", "oo.ookoooooOo.", ".oooooooOoOo..", "..o.ooooooo..."]
scorpion = beast(SCORPION + ["....o.o.o.o...", "...o.o.o.o...."], SCORPION + ["...o.o.o.o....", "...o.o.o.o.o.."],
                 o="d2783c", O="8c4628", r="ff4646")

SPIDER = ["..pp......pp..", ".p.pp....pp.p.", "p...pppppp...p", "p.pppPPPPppp.p", "pp.pppPPppp.pp",
          "..pprrpprrpp..", ".p.prrpprrp.p.", "p..pppppppp..p"]
spider = beast(SPIDER + ["p.p.pwppwp.p.p", "p.p........p.p"], SPIDER + [".p.ppwppwpp.p.", ".p.p......p.p."],
               p="785aaa", P="b496e6", r="ff4646")

owl = beast([
    "ww..........ww", "www.wwwwww.www", ".wwwwwwwwwwww.", "..wyywwyywww..", "..wykwwykwww..",
    "...wwoowwww...", "...wGwwGww....", "....wwGww.....", "....oo.oo.....", "..............",
], [
    "...wwwwwww....", "..wwwwwwwww...", "..wyywwyyww...", ".wwykwwykwww..", "wwwwwoowwwwww.",
    "ww.wGwwGww.www", "w...wwGww...ww", "....oo.oo.....", "..............", "..............",
], flies=True, y="ffd23c", o="f08c32", G="a0aac8")

cat = lambda **colors: beast([
    ".c...c........", ".cc.cc........", ".ccccc........", ".yccyc.....cc.", ".ccccc......c.",
    ".cpccc......c.", "..cccccc...cc.", "...ccccccc.c..", "...ccccccccc..", "...cc.cccCcc..",
    "...cc.ccCccc..", "..ccc.cccccc..",
], [
    ".c...c......cc", ".cc.cc.....cc.", ".ccccc....cc..", ".yccyccccccc..", ".ccccccccccc..",
    ".cpccccccCcc..", "..ccccccccCcc.", ".cc..ccc..ccc.", "cc.........ccc", "............cc",
], **colors)

BOAR = [".....BBBBBB...", "...BBBBBBBBB..", ".b.bbBbbBbbbb.", ".bbwkbbbbbbbbb", ".bbkkbbbbbbbbb",
        "bbbbbbbbbbbbbb", "pbbbbbbbbbbbb.", "pwbwbbbbbbbbb.", "..bbbbbbbbbbb."]
boar = lambda **colors: beast(BOAR + ["...bb.bb.bb.b.", "...BB.BB.BB.B."],
                              BOAR + ["...bbb.b.b.bb.", "..BB..BB.B..BB"], **colors)

SHEEP = ["....www.www...", "...wwwwwwwwww.", ".ffwwwwWwwwwww", "ffffwwWwwwWwww", "fkffwwwwwWwwww",
         "ffffwwwwwwwwww", ".ffwwWwwwWwww.", "...wwwwwwwwww.", "....wwwwwwww.."]
sheep = beast(SHEEP + ["....ff...ff...", "....ff...ff..."], SHEEP + ["...ff.....ff..", "..ff.......ff."],
              f="5a5078", W="c3d2f0")

chick = beast([
    "....yyyy......", "...yyyyyy.....", "..yykyyyy.....", ".ooyyyyyy.....", "oooyyyyyyy..y.",
    "..yyyyyyyyyyy.", "..yyyYYYyyyyy.", "..yyyyYYYyyy..", "...yyyyyyyy...", "....yyyyyy....",
    ".....o..o.....", "....oo.oo.....",
], [
    "....yyyy......", "...yyyyyy.YY..", "..yykyyyyYYY..", ".ooyyyyyYYYy..", "oooyyyyyYYyyy.",
    "..yyyyyyYyyyy.", "..yyyyyyyyyy..", "...yyyyyyyy...", "....yyyyyy....", ".....o..o.....",
    "......oo.oo...",
], y="ffdc46", Y="e6a028", o="ff823c")

MOUSE = ["...mm.........", "..mMMm..y..y..", "..mMMmm.yyyy..", "...mmmmm.yy...", "..mmmmmmmyy...",
         ".mmcmmmmmmmm..", "rmmmmmmMMmmmm.", ".mmmmmmMMmmmmm", "..mmmmmmmmmm.."]
mouse = lambda **colors: beast(MOUSE + ["...dd....dd...", "...dd....dd..."],
                               [MOUSE[0], "..mMMm...yy...", "..mMMmm..yy..."] + MOUSE[3:] + ["...dD....dD...", "...Dd....Dd..."],
                               **{"d": "46415a", "D": "8c869e", **colors})

DRONE = ["..M........M..", "..mmmmmmmmmm..", ".mmmmmmmmmmmm.", ".mccmmmmmmmmm.", ".mccmmmMmMmmm.",
         "..mmmmmmmmmm..", "...MM....MM...", "..MM......MM.."]
drone = lambda **colors: beast(["bbbbbb..bbbbbb"] + DRONE, [".bbb......bbb."] + DRONE, True, **colors)

ALIEN = ["..a.....a.....", "...g...g......", "...ggggg......", "..ggggggg.....", ".ggwwwgggg....",
         ".gwkwwwggg....", ".gwkkwwggg....", ".ggwwwgggg....", ".ggggggggg....", "g.ggggggGgg...",
         "g.gggggGg.g..."]
alien = beast(ALIEN + ["..gg...gg.....", ".ggg..ggg....."], ALIEN + ["...gg.gg......", "..ggggggg....."],
              g="78d25a", G="4b9641", a="ff78c8")

BEAR = ["..rr...rr.....", ".rRRrrrRRr....", ".rrrrrrrrr....", ".rkrrrkrrr....", ".rrhkhrrrr....",
        "..rrrrrrr.....", ".rrrrrrrrrr...", "rrrhhhhrrrrr..", "rrhhhhhhrrrr..", ".rhhhhhhrrr...",
        ".rrhhhhrrrr..."]
gummy = beast(BEAR + [".rrrr.rrrr....", ".rrr...rrr...."], BEAR + ["..rrrrrrr.....", "..rrr.rrr....."],
              r="ff5a78", R="d23c5f", h="ffaabe")

butterfly = beast([
    "....k..k......", ".....kk.......", ".ppp.bb.pppp..", "pppppbbpppppp.", "ppyyybbyyyppp.",
    "ppyyybbyyyppp.", ".ppppbbppppp..", "...ccbbccc....", "..cccbbcccc...", "..ccc..cccc...",
], [
    "....k..k......", ".....kk.......", "..pp.bb.pp....", "..pppbbppp....", "..pyybbyyp....",
    "..pyybbyyp....", "..pppbbppp....", "...ccbbcc.....", "...ccbbcc.....", "....c..c......",
], flies=True, p="ff82d2", y="fff08c", c="8cc8ff", b="78466e")

CRAB = ["rrr.w....w.rrr", "r.r.k....k.r.r", "rrr.r....r.rrr", ".rr.rrrrrr.rr.", "..rrrhrrhrrr..",
        "...rrrrrrrr...", "..rrrrrrrrrr..", ".r.rRRRRRRr.r."]
crab = lambda **colors: beast(CRAB + [".r.r.r..r.r.r."], ["r.r.w....w.r.r"] + CRAB[1:] + ["r..r.r..r.r..r"], **colors)

URCHIN = ["..v..v..v..v..", "...v.vv.v.v...", ".v.vvvvvvvv.v.", "..vvVvvvVvvv..", "vvvvvvvvvvvvvv",
          ".vwkvvwkvvvv..", "vvwkvvwkvvvvvv", "..vvvvvvvvvv..", ".vvvVvvvVvvvv."]
urchin = beast(URCHIN + ["v..v.v..v.v..v"], URCHIN + [".v.v..vv..v.v."], v="6e4baa", V="aa82e6")

SALAMANDER = [".rrrr..y..y...", "rrkrrr.yy.yy..", "rrrrrrrrrrrr..", ".yyrrorrorrrr.", "...rrrrrrrrrr."]
salamander = beast(SALAMANDER + ["..rryyyyyrr.rr", ".rr.....rr...r"], SALAMANDER + ["...rryyyrr.rr.", "...rr....rr.rr"],
                   r="e6502d", y="ffc83c", o="82231e")

RAT = ["....gg........", "...gppg.......", "..ggppggggg...", ".gggggggggggg.", "gkgggggggggggg",
       "pggggggggGgggg", ".wgggggggGgggg"]
rat = beast(RAT + ["...gg...ggg..p", "..pp...ppp.pp."], RAT + ["....gg.ggg..pp", "....pp..pp...."],
            g="82788c", G="5f556e", p="f0969b")

dragon = beast([
    ".......pp..pp.", "..r.r..ppppp..", "..rrrr.pppp...", ".rkrrr.ppp....", "rrrrrrrpprrr..",
    "rrr.rrrrrrrrr.", "....yyyrrrr.rr", ".....yyyrr...r", ".....rr.rr....",
], [
    "..r.r.........", "..rrrr........", ".rkrrr........", "rrrrrrrrrrrr..", "rrr.rrppprrrr.",
    "....yyppppr.rr", ".....yppppp..r", ".....rrpp.pp..",
], flies=True, r="b43246", p="ff8c46", y="ffd282")

parrot = beast([
    "...rrr....bb..", "..rrrrr..bbb..", ".yrwkrr.bbby..", "yyrwwrrbbbyy..", "ykrrrrbbbyy...",
    "...rrrrbbyrr..", "...rrrrrrrrrg.", "....rrrrrrgggg", "......rr..ggg.", "..............",
], [
    "...rrr........", "..rrrrr.......", ".yrwkrr.......", "yyrwwrrrrr....", "ykrrrryyyyrr..",
    "...rrrybbbyrg.", "...rrrbbbbbggg", "....rrrbbb.ggg", "......bb......", "..............",
], flies=True, r="eb3c46", b="3282e6", y="ffcd3c", g="46b45a")

gull = beast([
    "........ww....", ".......wwg....", ".www..wwgg....", "wwkww.wwg.....", "owwwwwwwgg....",
    "o.wwwwwwwwwwk.", "...wwwwwwwwkk.", ".....wwwww....", "......o.o.....", "..............",
], [
    "..............", ".www..........", "wwkww.........", "owwwwwwwwwwwk.", "o.wwwwwwgggkk.",
    "...wwwwwggg...", ".....wwwgg....", "......wgg.....", "......gg......", "..............",
], flies=True, g="a0b4d2", o="ffa02e")

SKELETON = [".rrrrrrr......", "rrrwrrrrrr....", ".wwwwwwww.r...", ".kkwkkwww.....", ".kkwkkwww.....",
            ".wwwwwwww.....", "..wkwkww......", "....ww........", "..wwwwwww.....", ".w.wwwww.w....",
            ".w..www..w....", "...wwwww......"]
skeleton = beast(SKELETON + ["...ww.ww......", "..www.www....."], SKELETON + ["....www.......", "...wwwww......"], r="dc323c")

pirate_rat = beast(["..rrrr........", ".rrrrrr......."] + RAT[2:] + ["...gg...ggg..p", "..pp...ppp.pp."],
                   ["..rrrr........", ".rrrrrr......."] + RAT[2:] + ["....gg.ggg..pp", "....pp..pp...."],
                   g="9b8c82", G="6e5f5a", p="f0969b", r="dc323c")

# Marche, pique, saute, crache, charge, vole.
WORLDS = {
    "meadow": [slime, hedgehog(), frog(), plant(), beetle(), bee()],
    "cave": [salamander, hedgehog(b="ff7846", B="a02d32", f="8c7882"), frog(g="c85a46", G="82322d", y="ffc83c"),
             plant(r="ff823c", R="b44628"), beetle(c="d25a3c", C="82282d", h="ffc878", d="503c46"), bat()],
    "desert": [scorpion, hedgehog(b="d2a05a", B="96643c", f="ffe6be"), jerboa,
               plant(r="ff78a0", R="c84678", g="50b478", G="2d7d5a"), beetle(c="3ca0aa", C="236478", h="aaf0e6"), bee()],
    "ice": [seal, hedgehog(b="96d2ff", B="508cd2", f="f0f5ff"), hare(g="f0f5ff", G="aabede", p="ffaabe"),
            plant(r="82c8ff", R="508cd2", g="b4e6e6", G="6eaabe"), penguin, owl],
    "haunted": [spider, hedgehog(b="9682be", B="463764", f="c8d2b4"), cat(c="8470b4", C="5f4e8c", y="ffe646", p="ff8caa"), plant(r="a05ad2", R="6e3796"),
                boar(b="87644f", B="503a3c", p="e6969b"), bat()],
    "clouds": [sheep, hedgehog(b="ffe15a", B="7882aa", f="dce6ff"), chick, plant(),
               beetle(c="78b4f0", C="4678c8", h="e6faff"), bee()],
    "factory": [mouse(m="aab4c8", M="6e7896", y="ffb432", c="ff4646", r="ff4646"),
                hedgehog(b="dce1eb", B="5f6982", f="ffaa46"), frog(g="aab4c8", G="6e7896", y="ffb432"), plant(),
                beetle(c="f0963c", C="a0552d", h="ffdc96", d="6e7896"),
                drone(m="f0b43c", M="6e6478", b="c8d2e6", c="ff4646")],
    "space": [alien, hedgehog(b="b4bed2", B="5a6482", f="96e6be"), frog(g="aa78e6", G="6e46b4", y="aaffd2"),
              plant(r="5ae6d2", R="289696", g="b482e6", G="7846b4", y="ff96dc"),
              beetle(c="5ac896", C="2d8269", h="d2ffe6", d="6e6496"), ufo()],
    "candy": [gummy, hedgehog(b="ff96c8", B="c85096", f="fff0d2"), hare(g="965a37", G="6e3c28", p="ff96b4"),
              plant(r="ff96d2", R="d25aa0", g="8ce6be", G="50aa8c"),
              beetle(c="ff8cbe", C="c8468c", h="ffe6f5", d="8c5046"), butterfly],
    "ocean": [crab(r="ff643c", R="c83c28", h="ffaa82"), urchin, frog(), plant(), beetle(), fish()],
    "neon": [mouse(m="46dce6", M="2882be", y="ff5ac8", c="ffff64", r="ff5ac8"),
             hedgehog(b="ff5ac8", B="6e32aa", f="64f0f0"), frog(g="ff5ac8", G="a02da0", y="64f0f0"),
             plant(r="46dce6", R="2882be", g="ff5ac8", G="a02da0", y="ffff64"),
             beetle(c="b464ff", C="6432c8", h="64ffff", d="ff5ac8"),
             drone(m="ff5ac8", M="78329b", b="64f0f0", c="ffff64")],
    "castle": [rat, hedgehog(b="a0a5b4", B="46465a", f="d26450"), frog(g="b43c46", G="6e2332", y="ffb45a"),
               plant(r="8c2d5a", R="5a1e46", g="7d8c50", G="4b5a37"),
               boar(b="5f556e", B="b42d37", p="d28c8c"), dragon],
    "island": [crab(r="4696f0", R="2864b4", h="a0d2ff"), urchin, frog(g="50be5a", G="2d8246", y="ffe678"),
               plant(r="ff7850", R="c84632", g="3cb478", G="288255"), boar(b="c87d5a", B="6e3c32", p="ffaaa0"), parrot],
    "pirate": [skeleton, hedgehog(b="78c8c8", B="286478", f="fff0c8"), cat(c="3c3c50", C="28283a", y="ffe646", p="ff8caa"),
               plant(r="a05ad2", R="6e3796"), pirate_rat, gull],
}
rows = [sum(world, []) for world in WORLDS.values()] + [[seed] + penguin_slide]
# Une marge transparente d'un pixel entoure chaque case.
assert all(len(row) == 6 * COUNT for row in rows[:-1])
sheet = Image.new("RGBA", (18 * 6 * COUNT, 18 * len(rows)))
for y, row in enumerate(rows):
    for x, frame in enumerate(row):
        sheet.paste(frame, (18 * x + 1, 18 * y + 1))
sheet.save("assets/foes.png")
# La gelee de l'ecran-titre, qui regarde a droite : deux pas, puis ecrasee.
sheet = Image.new("RGBA", (48, 16))
for i, image in enumerate((slime[0], slime[3], slime[-1])):
    sheet.paste(ImageOps.mirror(image), (16 * i, 0))
sheet.save("assets/slime.png")

# rover.png : le rover perdu sur la lune. Ses images : voir `rover` dans
# src/art.rs. Lui aussi regarde a gauche.
INK, WHITE = rgb("231928"), rgb("fff8e8")
METAL, SHADE, DARK = rgb("e1e8f2"), rgb("9aa5c3"), rgb("555d80")
GOLD, GOLD_LIGHT, GOLD_DARK = rgb("f0b43c"), rgb("ffe08c"), rgb("b06e2d")
PANEL, PANEL_DARK, SHINE = rgb("3c6ed2"), rgb("28468c"), rgb("a0d2ff")
RED, RED_DARK, BRIGHT, SMOKE = rgb("ff3c46"), rgb("96142d"), rgb("ffd2be"), rgb("8c8c9b")
SPARK = rgb("ffe65a")
SEA, LAND = rgb("46a0ff"), rgb("64c864")

def bubble(draw, alert, step):
    """Ce qu'il pense : la Terre ne repond plus, ou il a vu quelqu'un."""
    draw.rounded_rectangle((13, 0, 26, 12), 4, WHITE, INK)
    draw.point([(12, 13), (13, 13)], INK)
    if alert:
        draw.rectangle((19, 3 - step % 2, 20, 7), RED)
        draw.rectangle((19, 9, 20, 10), RED)
    else:
        draw.ellipse((16, 2, 23, 9), SEA, INK)
        turn = step // 2 % 4  # la Terre tourne
        for x, y in ((18, 4), (19, 4), (18, 5), (21, 6), (20, 7), (21, 7)):
            draw.point((17 + (x - 17 + turn) % 6, y), LAND)
        draw.line((16, 10, 23, 1), RED)

def wheel(draw, x, y, turn):
    """Une roue et ses rayons, qui tournent."""
    draw.ellipse((x - 3, y - 3, x + 3, y + 3), DARK, INK)
    draw.arc((x - 2, y - 2, x + 2, y + 2), 200, 290, rgb("7882a5"))
    a = turn * math.pi / 8
    for side in (-1, 1):
        draw.point((round(x + side * 1.8 * math.cos(a)), round(y - side * 1.8 * math.sin(a))), METAL)
        draw.point((round(x + side * math.cos(a)), round(y - side * math.sin(a))), METAL)
        draw.point((round(x + side * 1.8 * math.sin(a)), round(y + side * 1.8 * math.cos(a))), INK)
    draw.point((x, y), WHITE)

def smoke(draw, x, base, step, count=3):
    """Une fumee qui monte et s'etale."""
    for i in range(count):
        age = (step / 8 + i / count) % 1
        r = 1 + round(age * 1.5)
        cx, cy = x + round(math.sin(age * 6 + i) * 2), base - round(age * 13)
        draw.ellipse((cx - r, cy - r, cx + r, cy + r), SMOKE if age > 0.4 else rgb("5f5f6e"))
        draw.point((cx - 1, cy - r), rgb("bebecd"))

def head(draw, x, y, look):
    """Sa camera, un gros oeil. `look` : ouvert, mi-clos, ferme, fache, sonne."""
    draw.rounded_rectangle((x, y, x + 10, y + 8), 2, METAL, INK)
    draw.line((x + 2, y + 1, x + 8, y + 1), WHITE)
    draw.line((x + 2, y + 7, x + 9, y + 7), SHADE)
    draw.rectangle((x + 8, y + 3, x + 9, y + 6), SHADE)
    draw.point((x + 9, y + 4), DARK)
    lens = (x + 1, y + 1, x + 7, y + 7)
    if look == "sonne":
        draw.ellipse(lens, DARK, INK)
        for i in range(3):
            draw.point([(x + 3 + i, y + 3 + i), (x + 5 - i, y + 3 + i)], WHITE)
        return
    draw.ellipse(lens, RED_DARK, INK)
    draw.rectangle((x + 3, y + 3, x + 5, y + 5), RED)
    draw.point((x + 3, y + 3), WHITE)
    if look == "charge":
        draw.rectangle((x + 3, y + 3, x + 5, y + 5), BRIGHT)
    if look in ("fache", "charge"):  # la paupiere penche vers l'avant
        draw.line((x + 1, y + 3, x + 7, y + 1), INK)
        draw.line((x + 2, y + 1, x + 5, y + 1), METAL)
    if look == "mi-clos":
        draw.rectangle((x + 3, y + 4, x + 5, y + 6), RED)
        draw.point((x + 3, y + 4), WHITE)
        draw.rectangle((x + 2, y + 2, x + 6, y + 3), METAL)
    if look == "ferme":
        draw.rectangle((x + 2, y + 2, x + 6, y + 6), METAL)
        draw.line((x + 2, y + 5, x + 6, y + 5), INK)

def rover(step=0, look="ouvert", alert=False, talk=True, back=0, hurt=False, flash=False, charge=0, sparks=0):
    """`step` : un demi-tour de roue en huit images."""
    img = Image.new("RGBA", (28, 40))
    draw = ImageDraw.Draw(img)
    if hurt:
        smoke(draw, 19, 19, step, 2 if talk else 3)
    if talk:
        bubble(draw, alert, step)
    x, y = back, (0, 0, 1, 1)[step % 4]  # le corps rebondit
    late = (0, 1, 1, 0)[step % 4]  # la tete suit un peu apres
    # L'antenne qui cherche la Terre, puis cassee.
    if hurt:
        draw.line([(23 + x, 22 + y), (24 + x, 19 + y), (26 + x, 20 + y), (26 + x, 22 + y)], SHADE)
        draw.point((26 + x, 23 + y), RED if step % 4 < 2 else DARK)
    else:
        lean = round(1.4 * math.sin(step * math.pi / 4))
        draw.line((22 + x, 22 + y, 22 + x + lean, 17 + y), INK, 3)
        draw.line((22 + x, 22 + y, 22 + x + lean, 17 + y), SHADE)
        draw.polygon([(18 + x + lean, 14 + y), (25 + x + lean, 14 + y), (23 + x + lean, 18 + y), (20 + x + lean, 18 + y)], METAL, INK)
        draw.line((20 + x + lean, 15 + y, 21 + x + lean, 16 + y), WHITE)
        draw.point((23 + x + lean, 16 + y), SHADE)
    # Les bras des roues.
    for a, b in (((8, 31), (5, 36)), ((8, 31), (14, 36)), ((20, 31), (14, 36)), ((20, 31), (23, 36))):
        draw.line((a[0], a[1] + y, *b), INK, 3)
        draw.line((a[0], a[1] + y, *b), SHADE)
    # Le cou, en accordeon.
    low = late + (3 if hurt else 0)
    draw.rectangle((6 + x, 20 + low, 9 + x, 26 + y), DARK, INK)
    for row in range(22 + low, 26 + y, 2):
        draw.line((7 + x, row, 8 + x, row), SHADE)
    # Le corps, dans sa feuille d'or froissee.
    draw.rounded_rectangle((3 + x, 24 + y, 25 + x, 32 + y), 2, GOLD, INK)
    draw.line((5 + x, 25 + y, 23 + x, 25 + y), GOLD_LIGHT)
    draw.rectangle((4 + x, 30 + y, 24 + x, 31 + y), GOLD_DARK)
    for i in range(5, 23, 5):
        draw.line((i + x, 29 + y, i + 2 + x, 27 + y), GOLD_LIGHT)
        draw.line((i + 1 + x, 29 + y, i + 3 + x, 27 + y), GOLD_DARK)
    draw.rectangle((19 + x, 27 + y, 22 + x, 29 + y), WHITE)  # un petit drapeau, rouge comme les notres
    draw.rectangle((21 + x, 27 + y, 22 + x, 29 + y), RED)
    # Le panneau solaire, ou passe un reflet.
    draw.polygon([(12 + x, 20 + y), (27, 20 + y), (26, 24 + y), (11 + x, 24 + y)], PANEL, INK)
    for column in range(15, 27, 4):
        draw.line((column + x, 21 + y, column + x, 23 + y), PANEL_DARK)
    shine = 12 + step * 2
    for i in range(3):
        place = (shine + x + 2 - i, 21 + y + i)
        if 13 + x <= place[0] <= 25:
            draw.point(place, SHINE)
    if hurt:
        draw.line([(17 + x, 20 + y), (19 + x, 22 + y), (18 + x, 23 + y), (20 + x, 24 + y)], INK)
        draw.point([(22 + x, 21 + y), (23 + x, 22 + y), (22 + x, 22 + y)], INK)
        draw.line([(12 + x, 25 + y), (14 + x, 27 + y), (12 + x, 29 + y), (15 + x, 31 + y)], INK)
        draw.point([(13 + x, 26 + y), (13 + x, 29 + y)], GOLD_DARK)
    head(draw, 1 + x, 13 + low, look)
    # Le petit canon de l'avant, qui se charge.
    draw.rectangle((max(0, 1 + x), 28 + y, 6 + x, 31 + y), DARK, INK)
    draw.line((2 + x, 29 + y, 5 + x, 29 + y), SHADE)
    if charge:
        r = (charge + 1) // 2
        draw.ellipse((1 + x - r, 29 + y - r, 2 + x + r, 30 + y + r), RED)
        draw.rectangle((1 + x, 29 + y, 2 + x, 30 + y), WHITE if charge % 2 else BRIGHT)
    if flash:
        draw.polygon([(0, 24), (2, 28), (4, 29), (2, 31), (0, 35)], RED)
        draw.polygon([(0, 27), (3, 29), (0, 32)], WHITE)
    for middle in (5, 14, 23):
        wheel(draw, middle, 36, step)
    for i in range(sparks):
        px, py = [(2, 11), (13, 12), (25, 16), (1, 24), (16, 17), (25, 29)][(i * 2 + step) % 6]
        draw.line((px - 1, py, px + 1, py), SPARK)
        draw.line((px, py - 1, px, py + 1), SPARK)
        draw.point((px, py), WHITE)
    return img

def wreck():
    img = Image.new("RGBA", (28, 40))
    draw = ImageDraw.Draw(img)
    smoke(draw, 17, 28, 3)
    draw.polygon([(8, 30), (24, 27), (26, 36), (9, 38)], GOLD, INK)
    draw.line((10, 31, 23, 28), GOLD_LIGHT)
    draw.line((11, 36, 24, 34), GOLD_DARK, 2)
    draw.line([(15, 30), (17, 32), (15, 34), (18, 36)], INK)
    draw.polygon([(13, 25), (26, 22), (27, 25), (14, 28)], PANEL, INK)
    draw.line((18, 24, 19, 27), PANEL_DARK)
    draw.line((22, 23, 23, 26), INK)
    head(draw, 0, 31, "sonne")
    wheel(draw, 14, 36, 1)
    wheel(draw, 24, 36, 3)
    return img

def laser():
    img = Image.new("RGBA", (28, 40))
    draw = ImageDraw.Draw(img)
    draw.rounded_rectangle((6, 17, 21, 22), 2, RED[:3] + (90,))
    draw.rounded_rectangle((7, 18, 20, 21), 1, RED)
    draw.rectangle((8, 19, 18, 20), BRIGHT)
    draw.line((8, 19, 15, 19), WHITE)
    return img

# Meme ordre que `rover` dans src/art.rs.
ROLL = ["ouvert"] * 6 + ["mi-clos", "ferme"]
def aims(**more):
    return [rover(look="charge" if i % 2 else "fache", alert=True, charge=i + 1, step=i % 2, **more) for i in range(4)]
looks = ([rover(i, ROLL[i]) for i in range(8)] + aims() + [rover(look="fache", alert=True, back=1, flash=True), wreck()]
         + [rover(i, "mi-clos", hurt=True, talk=False) for i in range(8)] + aims(hurt=True)
         + [rover(look="fache", hurt=True, alert=True, back=1, flash=True)]
         + [rover(i * 2, "sonne", hurt=True, talk=False, sparks=2 + i % 2) for i in range(4)]
         + [laser()])
sheet = Image.new("RGBA", (30 * len(looks), 42))
for x, look in enumerate(looks):
    sheet.paste(look, (30 * x + 1, 1))
sheet.save("assets/rover.png")

# La tortue (voir shell.rs), sur une image plus grande : quatre pas, la carapace
# seule, deux images ou elle se reveille, quatre ou elle tourne, puis ecrasee.
SHELL = {"h": rgb("a5f078"), "l": rgb("5fd26e"), "s": rgb("2faa5f"), "d": rgb("157048"), "D": rgb("145548"),
         "c": rgb("fff5d2"), "C": rgb("e6b978"), "y": rgb("ffeb96"), "g": rgb("ffcd5f"), "G": rgb("e6963c"),
         "k": INK, "w": rgb("ffffff"), "u": rgb("ff8c82"), "m": rgb("a0503c")}
DOME = [
    ".....hhlll....",
    "...hhllllsss..",
    "..hldddddddds.",
    ".hldhhlllssddd",
    ".ldhhllllsssdd",
    "ddhlllllssssdD",
    "lldlllssssssdD",
    "lssdsssssssdsD",
    "sssddddddddssD",
]
RIM = ["cccccccccccccC", ".CCCCCCCCCCCC."]
HEAD = [
    "..yyyy..",
    ".yyyggg.",
    "yyyggggg",
    "ywkggggg",
    "gkkggggG",
    "gkkgguuG",
    "ggggggG.",
    ".mmggG..",
]
FOOT = ["gggG", "gggG", "yggG"]
SIZE = (24, 20)

def put(img, rows, x, y):
    for j, row in enumerate(rows):
        for i, c in enumerate(row):
            if c != ".":
                img.putpixel((x + i, y + j), SHELL[c])

def inked(img):
    """Le contour, comme pour les autres."""
    out = img.copy()
    full = lambda x, y: 0 <= x < SIZE[0] and 0 <= y < SIZE[1] and img.getpixel((x, y))[3]
    for y in range(SIZE[1]):
        for x in range(SIZE[0]):
            if not full(x, y) and any(full(x + i, y + j) for i, j in ((0, 1), (0, -1), (1, 0), (-1, 0))):
                out.putpixel((x, y), INK)
    return out

def turtle_walk(front, back, bob):
    """`front`, `back` : ou sont ses pattes, et si elles sont levees."""
    img = Image.new("RGBA", SIZE)
    put(img, ["ggG", ".gG"], 20, 14)
    for x, up in (front, back):
        put(img, FOOT[up:], x, 16)
    img = inked(img)
    body = Image.new("RGBA", SIZE)
    put(body, DOME + RIM, 8, 5 + bob)
    img.alpha_composite(inked(body))
    head = Image.new("RGBA", SIZE)
    put(head, HEAD, 1, 5 + bob)
    img.alpha_composite(inked(head))
    return img

def hull(dome=DOME, feet=0, eyes=False, shift=0):
    img = Image.new("RGBA", SIZE)
    for x in (5, 15) if feet else ():
        put(img, ["gggG", "yggG"], x + shift, 17)
    # Le trou d'ou sort sa tete.
    put(img, ["DDDDDDDDDDDD", ".DDDDDDDDDD."], 6 + shift, 17)
    if eyes:
        put(img, ["wk"], 7 + shift, 17)
        put(img, ["wk"], 10 + shift, 17)
    put(img, dome + RIM, 5 + shift, 6)
    return inked(img)

def spun(turn):
    """Les ecailles defilent autour de la carapace."""
    rows = []
    for y, row in enumerate(DOME):
        out = ""
        for x, c in enumerate(row):
            # Plus serrees sur les bords, comme sur une boule.
            angle = math.asin(max(-1, min(1, (x - 6.5) / 7.5))) * 16 / math.pi
            seam = y in (2, 8) or int(angle + 2 * turn + 32) % 8 == 0
            tone = "h" if x + 2 * y < 8 else "l" if x + y < 11 else "s"
            out += "." if c == "." else "d" if seam and y > 1 else tone
        rows.append(out)
    return rows

turtle = [turtle_walk((6, 0), (17, 0), 0), turtle_walk((8, 0), (15, 1), -1),
          turtle_walk((9, 0), (14, 0), 0), turtle_walk((8, 1), (15, 0), -1)]
turtle += [hull(), hull(feet=1, eyes=True, shift=1)]
turtle += [hull(spun(turn)) for turn in range(4)]
low = turtle[4].crop((0, 4, 24, 20)).resize((24, 7), Image.NEAREST)
turtle.append(Image.new("RGBA", SIZE))
turtle[-1].paste(low, (0, 13))
sheet = Image.new("RGBA", (26 * len(turtle), 22))
for x, image in enumerate(turtle):
    sheet.paste(image, (26 * x + 1, 1))
sheet.save("assets/turtle.png")
