"""Genere assets/foes.png et rover.png (pip install pillow) : les ennemis de chaque monde.
Ils regardent a gauche. Une ligne par monde, dans l'ordre de `Theme`
(src/level.rs) ; sur chaque ligne, un ennemi par comportement, dans l'ordre de
`Kind` (src/enemy.rs), en six images : voir `frames`. La derniere ligne
contient le reste : la graine, et le pingouin qui glisse."""
from PIL import Image, ImageDraw, ImageOps

def rgb(text):
    return tuple(int(text[i:i + 2], 16) for i in (0, 2, 4)) + (255,)

PAL = {".": (0, 0, 0, 0), "k": rgb("231928"), "w": rgb("fff8e8")}

def art(rows, colors):
    """Image 16x16, posee sur le bas."""
    assert all(len(r) == 16 for r in rows), [r for r in rows if len(r) != 16]
    img = Image.new("RGBA", (16, 16))
    for y, row in enumerate(rows):
        for x, c in enumerate(row):
            img.putpixel((x, y + 16 - len(rows)), {**PAL, **colors}[c])
    return img

def flat(img):
    """L'ennemi ecrase : aplati contre le sol."""
    box = img.getbbox()
    small = img.crop((0, box[1], 16, box[3])).resize((16, 5), Image.NEAREST)
    out = Image.new("RGBA", (16, 16))
    out.paste(small, (0, 11))
    return out

def crouch(img, count=1):
    """Il se tasse : on retire les lignes qui se remarquent le moins."""
    for _ in range(count):
        box = img.getbbox()
        lines = [[img.getpixel((x, y)) for x in range(16)] for y in range(16)]
        height = box[3] - box[1]
        body = range(box[1] + height * 2 // 5, box[3] - 3)
        def change(y):
            return sum(a != b for a, b in zip(lines[y], lines[y + 1]))
        gone = min(body, key=change)
        out = Image.new("RGBA", (16, 16))
        out.paste(img.crop((0, 0, 16, gone)), (0, 1))
        out.paste(img.crop((0, gone + 1, 16, 16)), (0, gone + 1))
        img = out
    return img

def frames(a, b, squashed):
    """Quatre images qui s'enchainent (le corps se tasse entre deux pas), la
    prise d'elan ou le contrecoup, puis l'ennemi ecrase."""
    return [a, crouch(a), b, crouch(b), crouch(a, 2), squashed]

def foe(colors, first, second):
    a, b = art(first, colors), art(second, colors)
    return frames(a, b, flat(a))

def tint(colors, changes):
    """Les memes couleurs, sauf celles qu'on change."""
    return {**colors, **{key: rgb(value) for key, value in changes.items()}}

SPINES = ["......k.k.k.....", "....kkbkbkbkk...", "...kbBbBbBbBbk..", "..kbBbBbBbBbBbk.",
          "..kffbBbBbBbBbk.", ".kffffbBbBbBbBk.", ".kfwkffbBbBbBbk.", "kkfkkffbBbBbBbk.",
          "kkffffffbBbBbk..", ".kkffffffffffk.."]
HEDGEHOG_COLORS = {"b": rgb("a0683c"), "B": rgb("5e3a28"), "f": rgb("f0c898")}
hedgehog = lambda **colors: foe(tint(HEDGEHOG_COLORS, colors),
               SPINES + ["..kk.kk..kk.kk.."], SPINES + ["...kk.kkkk.kk..."])

FROG_COLORS = {"g": rgb("4688e6"), "G": rgb("2c5ab4"), "y": rgb("ffe08c")}
frog = lambda **colors: foe(tint(FROG_COLORS, colors), [
    "..kkk....kkk....", ".kwwwk..kwwwk...", ".kkwwkkkkkwwk...", ".kgggggggggggk..",
    "kgggggggggggggk.", "kgkkkkkkkkkgggk.", "kggyyyyyyyggggk.", ".kgyyyyyyyggkGk.",
    ".kkgyyyyyggkGGk.", "kggkggggggkGGGk.", "kkkkkkkkkkkkkkk.",
], [
    "..kkk....kkk....", ".kwwwk..kwwwk...", ".kkwwkkkkkwwk...", ".kgggggggggggk..",
    "kgkkkkkkkkkgggk.", "kggyyyyyyygggk..", ".kgyyyyyyygggk..", "..kgyyyyygggk...",
    ".kgk.kkkkkkGk...", ".kgk......kGGk..", "kggk.......kGGk.", "kkk.........kkk.",
])

STEM = ["....kkkgkk......", ".kk...kgk..kk...", "kGgkkkkgkkkgGk..", ".kGggggggggGk...", "..kkkkkkkkkk...."]
PLANT_COLORS = {"r": rgb("e03c5a"), "R": rgb("a8243c"), "g": rgb("5fc850"), "G": rgb("2d873c"), "y": rgb("ffcd28")}
def recoil(images):
    """La plante recule la bouche encore ouverte."""
    images[4] = crouch(images[2], 2)
    return images

plant = lambda **colors: recoil(foe(tint(PLANT_COLORS, colors), [
    "....kkkkk.......", "..kkrrrrrkk.....", ".krrwrrrwrrk....", "krrrrrrrrrrrk...",
    "kkkkkkkrrwrrk...", "krrrrrrrrrrRk...", ".kRrwrrrrrRk....", "..kkRRRRRkk.....",
] + STEM, [
    "..kkkkkkk.......", ".krrwrrrrkk.....", "krrrrrrwrrrk....", "kkwkwkrrrrrrk...",
    ".kyyyykrrwrrk...", ".kyyyykrrrrRk...", "kkwkwkrrrrRk....", "kRrrrrrRRRkk....",
    ".kkkkkkgkk......",
] + STEM[1:]))

SHELL = ["k.......kkkk....", "kk....kkcccCkk..", ".kk..kchhccCcck.", ".kkkkkchcccCccck",
         "..kddkkccccCccck", ".kdwkdkcccCcccck",
         ".kdkkdkcccCcccCk", ".kddddkccCcccCCk", "..kkkkkkkkkkkkk."]
BEETLE_COLORS = {"c": rgb("7a6ed2"), "C": rgb("4c409c"), "h": rgb("c8c0ff"), "d": rgb("5a5078")}
beetle = lambda **colors: foe(tint(BEETLE_COLORS, colors),
             SHELL + ["..k..k..k..k..k.", ".kk.kk.kk.kk.kk."], SHELL + ["...k..k..k..k...", "..kk.kk.kk.kk..."])

BAT_COLORS = {"p": rgb("8c5ac8"), "P": rgb("5a3690"), "r": rgb("ff5a5a")}
bat = lambda **colors: foe(tint(BAT_COLORS, colors), [
    "kk...........kk.", "kPk..k...k..kPk.", "kPPk.kk.kk.kPPk.", "kPPPkkpkpkkPPPk.",
    ".kPPkpppppkPPk..", ".kPPkrkprkkPPk..", "..kkkpppppkkk...", "....kpwpwpk.....",
    ".....kpppk......", "......k.k.......",
], [
    ".....k...k......", ".....kk.kk......", "....kkpkpkk.....", "..kkkpppppkkk...",
    ".kPPkrkprkkPPk..", "kPPPkpppppkPPPk.", "kPPkkpwpwpkkPPk.", "kPk..kpppk..kPk.",
    "kk....k.k....kk.",
])

FISH_COLORS = {"o": rgb("ff8c3c"), "O": rgb("d2602a")}
fish = lambda **colors: foe(tint(FISH_COLORS, colors), [
    "......kkkk......", "....kkoooOkk..kk", "..kkoowwoooOkkOk", ".kwwkowwoowoOOOk",
    "kowkkowwoowoOOOk", "koooookwwowooOOk", ".kkooowwoowOkkOk", "..kkoowwoOkk..kk",
    "....kkkkkk......",
], [
    "......kkkk......", "....kkoooOkk.kk.", "..kkoowwoooOkOk.", ".kwwkowwoowoOOk.",
    "kowkkowwoowoOOk.", "koooookwwowooOk.", ".kkooowwoowOkOk.", "..kkoowwoOkk.kk.",
    "....kkkkkk......",
])

UFO = [".....kkkkk......", "...kkaaaaakk....", "..kaawgkgkaak...", "..kaagggggaak...",
       ".kkkkkkkkkkkkk..", "kmmmmmmmmmmmmmk."]
UFO_COLORS = {"a": rgb("a0e6ff"), "g": rgb("78d25a"), "m": rgb("b4bed2"), "M": rgb("6e7896"), "y": rgb("ffe650"), "r": rgb("ff5a78")}
ufo = lambda **colors: foe(tint(UFO_COLORS, colors),
          UFO + ["kMyMMrMMyMMrMMk.", ".kkMMMMMMMMMkk..", "...kkkkkkkkk...."],
          UFO + ["kMrMMyMMrMMyMMk.", ".kkMMMMMMMMMkk..", "...kkkkkkkkk...."])

BEE = [".kkkkkkkkkkkk...", "kyyykyyykyyykk..", "kkwkkyyykyyykyk.", "kwkkkyyykyyykykk",
       "kyyykyyykyyykyk.", ".kYYkYYYkYYYkk..", "..kkkkkkkkkkk..."]
BEE_COLORS = {"y": rgb("ffcd28"), "Y": rgb("d2911e"), "a": rgb("d2f0ff")}
bee = lambda **colors: foe(tint(BEE_COLORS, colors),
          ["....kkk..kkk....", "...kaaakkaaak...", "...kaaaakaaak...", "....kaaakaak...."] + BEE,
          ["................", "................", "..kkkkkkkkkkk...", "..kaaaakaaaak..."] + BEE)

seed = art(["......kkkk......", ".....kggggk.....", "....kghgggGk....", "....kgggggGk....",
            "....kggggGGk....", ".....kGGGGk.....", "......kkkk......"] + ["." * 16] * 4,
           {"g": rgb("b4e650"), "h": rgb("f5ffc8"), "G": rgb("78aa28")})


# --- Les animaux propres a un monde : le contour est ajoute tout seul ---
def animal(rows, colors):
    """14 pixels de large, contour en plus."""
    assert all(len(r) == 14 for r in rows), [r for r in rows if len(r) != 14]
    inside = art(["." + row + "." for row in rows] + ["." * 16], colors)
    out = Image.new("RGBA", (16, 16))
    for x in range(16):
        for y in range(16):
            near = [(x, y), (x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)]
            if any(0 <= i < 16 and 0 <= j < 16 and inside.getpixel((i, j))[3] for i, j in near):
                out.putpixel((x, y), PAL["k"])
    out.alpha_composite(inside)
    return out

def beast(first, second, **colors):
    colors = {key: rgb(value) for key, value in colors.items()}
    a, b = animal(first, colors), animal(second, colors)
    return frames(a, b, flat(a))

PENGUIN = ["....bbbbb.....", "...bbbbbbb....", "..bwwbbbbbb...", "..bwkwbbbbb...", ".yywwwbbbbb...",
           "yyywwbbbbbbb..", "..bwwwwbbbbb..", "..wwwwwwbBbbb.", "..wwwwwwbBBbb.", "..wwwwwwbBBb..",
           "..wwwwwwbbbb..", "...wwwwbbbb..."]
PENGUIN_COLORS = dict(b="34406e", B="5b6ca6", y="ffa62e")
penguin = beast(PENGUIN + ["..yyy..yyy...."],
                PENGUIN[:6] + ["..bwwwwbbbbbbb", "..wwwwwwbBBbbb", "..wwwwwwbBBb..", "..wwwwwwbbbb.."]
                + PENGUIN[10:] + ["...yyyyyy....."], **PENGUIN_COLORS)
penguin_slide = animal([
    "...bbbb...bb..", "..bbbbbbbbbb..", ".bwkwbbbBBBbb.", "yyywwbbbbBBbbb", ".yywwwbbbbbbyy",
    "..wwwwwwwwwbyy", "...wwwwwwww...",
], {key: rgb(value) for key, value in PENGUIN_COLORS.items()})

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
], y="ffd23c", o="f08c32", G="a0aac8")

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
drone = lambda **colors: beast(["bbbbbb..bbbbbb"] + DRONE, [".bbb......bbb."] + DRONE, **colors)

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
], p="ff82d2", y="fff08c", c="8cc8ff", b="78466e")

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
], r="b43246", p="ff8c46", y="ffd282")

parrot = beast([
    "...rrr....bb..", "..rrrrr..bbb..", ".yrwkrr.bbby..", "yyrwwrrbbbyy..", "ykrrrrbbbyy...",
    "...rrrrbbyrr..", "...rrrrrrrrrg.", "....rrrrrrgggg", "......rr..ggg.", "..............",
], [
    "...rrr........", "..rrrrr.......", ".yrwkrr.......", "yyrwwrrrrr....", "ykrrrryyyyrr..",
    "...rrrybbbyrg.", "...rrrbbbbbggg", "....rrrbbb.ggg", "......bb......", "..............",
], r="eb3c46", b="3282e6", y="ffcd3c", g="46b45a")

gull = beast([
    "........ww....", ".......wwg....", ".www..wwgg....", "wwkww.wwg.....", "owwwwwwwgg....",
    "o.wwwwwwwwwwk.", "...wwwwwwwwkk.", ".....wwwww....", "......o.o.....", "..............",
], [
    "..............", ".www..........", "wwkww.........", "owwwwwwwwwwwk.", "o.wwwwwwgggkk.",
    "...wwwwwggg...", ".....wwwgg....", "......wgg.....", "......gg......", "..............",
], g="a0b4d2", o="ffa02e")

SKELETON = [".rrrrrrr......", "rrrwrrrrrr....", ".wwwwwwww.r...", ".kkwkkwww.....", ".kkwkkwww.....",
            ".wwwwwwww.....", "..wkwkww......", "....ww........", "..wwwwwww.....", ".w.wwwww.w....",
            ".w..www..w....", "...wwwww......"]
skeleton = beast(SKELETON + ["...ww.ww......", "..www.www....."], SKELETON + ["....www.......", "...wwwww......"], r="dc323c")

pirate_rat = beast(["..rrrr........", ".rrrrrr......."] + RAT[2:] + ["...gg...ggg..p", "..pp...ppp.pp."],
                   ["..rrrr........", ".rrrrrr......."] + RAT[2:] + ["....gg.ggg..pp", "....pp..pp...."],
                   g="9b8c82", G="6e5f5a", p="f0969b", r="dc323c")

slime = frames(*[ImageOps.mirror(Image.open("assets/slime.png").convert("RGBA").crop((i * 16, 0, i * 16 + 16, 16)))
         for i in range(3)])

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
rows = [sum(world, []) for world in WORLDS.values()] + [[seed, penguin_slide]]
# Une marge transparente d'un pixel entoure chaque case.
sheet = Image.new("RGBA", (18 * 36, 18 * len(rows)))
for y, row in enumerate(rows):
    for x, frame in enumerate(row):
        sheet.paste(frame, (18 * x + 1, 18 * y + 1))
sheet.save("assets/foes.png")

# rover.png : le rover perdu sur la lune. Ses images : voir `rover` dans
# src/art.rs. Lui aussi regarde a gauche.
INK, WHITE = rgb("231928"), rgb("fff8e8")
METAL, SHADE, DARK = rgb("d2dae6"), rgb("8c96b4"), rgb("50587a")
GOLD, GOLD_DARK, PANEL, SHINE = rgb("f0b43c"), rgb("b4782d"), rgb("3c64c8"), rgb("78aaff")
RED, BRIGHT, SMOKE = rgb("ff3c46"), rgb("ffd2be"), rgb("787882")
SEA, LAND = rgb("46a0ff"), rgb("64c864")

def bubble(draw, alert):
    """Ce qu'il pense : la Terre ne repond plus, ou il a vu quelqu'un."""
    draw.rounded_rectangle((13, 0, 26, 12), 4, WHITE, INK)
    draw.line((13, 14, 14, 13), INK)
    if alert:
        draw.rectangle((19, 3, 20, 7), RED)
        draw.rectangle((19, 9, 20, 10), RED)
    else:
        draw.ellipse((16, 2, 23, 9), SEA, INK)
        draw.point([(18, 4), (19, 4), (18, 5), (21, 6), (20, 7), (21, 7)], LAND)
        draw.line((16, 9, 23, 2), RED)

def rover(step=0, eye=RED, alert=False, talk=True, back=0, hurt=False, flash=False, sparks=0):
    img = Image.new("RGBA", (28, 40))
    draw = ImageDraw.Draw(img)
    bounce = step % 2
    if talk:
        bubble(draw, alert)
    x, y = back, bounce
    # L'antenne qui cherche la Terre, puis cassee.
    if hurt:
        draw.line((21 + x, 23 + y, 24 + x, 20 + y), INK)
        draw.line((24 + x, 20 + y, 26 + x, 22 + y), INK)
    else:
        lean = (0, 1, 0, -1)[step % 4]
        draw.line((21 + x, 23 + y, 21 + x + lean, 18 + y), INK)
        draw.polygon([(18 + x + lean, 15 + y), (24 + x + lean, 15 + y), (21 + x + lean, 19 + y)], METAL, INK)
    # Le mat et sa camera.
    draw.rectangle((7 + x, 19 + y, 8 + x, 26 + y), SHADE)
    low = y + (2 if hurt else 0)
    draw.rectangle((3 + x, 14 + low, 11 + x, 20 + low), METAL, INK)
    draw.rectangle((9 + x, 15 + low, 10 + x, 19 + low), SHADE)
    draw.rectangle((4 + x, 16 + low, 6 + x, 18 + low), eye)
    draw.point((4 + x, 16 + low), BRIGHT)
    # Le corps dore, et son panneau solaire.
    draw.rectangle((4 + x, 25 + y, 24 + x, 33 + y), GOLD, INK)
    draw.rectangle((5 + x, 31 + y, 23 + x, 32 + y), GOLD_DARK)
    draw.point([(8 + x, 28 + y), (13 + x, 29 + y), (18 + x, 28 + y)], WHITE)
    draw.rectangle((11 + x, 22 + y, 26 + x, 25 + y), PANEL, INK)
    draw.point([(13 + x, 23 + y), (17 + x, 23 + y), (21 + x, 23 + y), (14 + x, 24 + y), (18 + x, 24 + y)], SHINE)
    if hurt:
        draw.line([(15 + x, 26 + y), (17 + x, 28 + y), (15 + x, 30 + y), (18 + x, 32 + y)], INK)
        draw.point([(20 + x, 23 + y), (21 + x, 24 + y), (22 + x, 22 + y)], (0, 0, 0, 0))
        puff = 14 - 3 * (step % 4)
        draw.ellipse((17, puff, 20 + step % 2, puff + 3), SMOKE)
    # Le petit canon de l'avant.
    draw.rectangle((max(0, 1 + x), 28 + y, 5 + x, 30 + y), DARK, INK)
    if flash:
        draw.polygon([(0, 26), (3, 29), (0, 32)], BRIGHT, RED)
    # Les roues, dont les rayons tournent.
    for middle in (6, 14, 22):
        draw.ellipse((middle - 3, 33, middle + 3, 39), DARK, INK)
        turn = [(0, -1), (1, -1), (1, 0), (1, 1)][step % 4]
        for side in (-1, 1):
            draw.point((middle + side * turn[0], 36 + side * turn[1]), METAL)
        draw.point((middle, 36), WHITE)
    for i in range(sparks):
        px, py = [(2, 11), (12, 12), (26, 17), (1, 23), (16, 17), (25, 29)][i * 2 % 6 + i // 3]
        draw.line((px - 1, py, px + 1, py), rgb("ffe65a"))
        draw.line((px, py - 1, px, py + 1), rgb("ffe65a"))
    return img

def wreck():
    img = Image.new("RGBA", (28, 40))
    draw = ImageDraw.Draw(img)
    draw.ellipse((8, 16, 14, 22), SMOKE)
    draw.ellipse((13, 11, 17, 15), SMOKE)
    draw.polygon([(3, 34), (22, 30), (24, 37), (5, 38)], GOLD_DARK, INK)
    draw.line((12, 31, 25, 27), PANEL, 2)
    draw.rectangle((1, 33, 7, 38), SHADE, INK)
    draw.rectangle((2, 35, 4, 36), INK)
    for middle in (12, 23):
        draw.ellipse((middle - 3, 33, middle + 3, 39), DARK, INK)
        draw.point((middle, 36), WHITE)
    return img

def laser():
    img = Image.new("RGBA", (28, 40))
    draw = ImageDraw.Draw(img)
    draw.rounded_rectangle((8, 18, 19, 21), 1, RED)
    draw.line((9, 19, 18, 19), BRIGHT)
    draw.line((9, 20, 16, 20), WHITE)
    return img

AIM = [dict(alert=True), dict(alert=True, eye=BRIGHT)]
looks = ([rover(i) for i in range(4)] + [rover(alert=True, back=1, flash=True), wreck()]
         + [rover(**aim) for aim in AIM]
         + [rover(i, hurt=True, talk=False) for i in range(4)]
         + [rover(hurt=True, **aim) for aim in AIM]
         + [rover(hurt=True, alert=True, back=1, flash=True)]
         + [rover(hurt=True, talk=False, eye=INK, step=i, sparks=3 + 3 * i) for i in range(2)]
         + [laser()])
sheet = Image.new("RGBA", (30 * len(looks), 42))
for x, look in enumerate(looks):
    sheet.paste(look, (30 * x + 1, 1))
sheet.save("assets/rover.png")
