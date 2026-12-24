"""Genere assets/foes.png (pip install pillow) : les ennemis autres que la
gelee. Ils regardent a gauche. Pour chacun : deux images, puis l'ennemi
ecrase. L'ordre des cases est celui de `foe` dans src/art.rs."""
from PIL import Image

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

def foe(colors, first, second):
    a, b = art(first, colors), art(second, colors)
    return [a, b, flat(a)]

SPINES = ["......k.k.k.....", "....kkbkbkbkk...", "...kbBbBbBbBbk..", "..kbBbBbBbBbBbk.",
          "..kffbBbBbBbBbk.", ".kffffbBbBbBbBk.", ".kfwkffbBbBbBbk.", "kkfkkffbBbBbBbk.",
          "kkffffffbBbBbk..", ".kkffffffffffk.."]
hedgehog = foe({"b": rgb("a0683c"), "B": rgb("5e3a28"), "f": rgb("f0c898")},
               SPINES + ["..kk.kk..kk.kk.."], SPINES + ["...kk.kkkk.kk..."])

frog = foe({"g": rgb("4688e6"), "G": rgb("2c5ab4"), "y": rgb("ffe08c")}, [
    "..kkk....kkk....", ".kwwwk..kwwwk...", ".kkwwkkkkkwwk...", ".kgggggggggggk..",
    "kgggggggggggggk.", "kgkkkkkkkkkgggk.", "kggyyyyyyyggggk.", ".kgyyyyyyyggkGk.",
    ".kkgyyyyyggkGGk.", "kggkggggggkGGGk.", "kkkkkkkkkkkkkkk.",
], [
    "..kkk....kkk....", ".kwwwk..kwwwk...", ".kkwwkkkkkwwk...", ".kgggggggggggk..",
    "kgkkkkkkkkkgggk.", "kggyyyyyyygggk..", ".kgyyyyyyygggk..", "..kgyyyyygggk...",
    ".kgk.kkkkkkGk...", ".kgk......kGGk..", "kggk.......kGGk.", "kkk.........kkk.",
])

STEM = ["....kkkgkk......", ".kk...kgk..kk...", "kGgkkkkgkkkgGk..", ".kGggggggggGk...", "..kkkkkkkkkk...."]
plant = foe({"r": rgb("e03c5a"), "R": rgb("a8243c"), "g": rgb("5fc850"), "G": rgb("2d873c"),
             "y": rgb("ffcd28")}, [
    "....kkkkk.......", "..kkrrrrrkk.....", ".krrwrrrwrrk....", "krrrrrrrrrrrk...",
    "kkkkkkkrrwrrk...", "krrrrrrrrrrRk...", ".kRrwrrrrrRk....", "..kkRRRRRkk.....",
] + STEM, [
    "..kkkkkkk.......", ".krrwrrrrkk.....", "krrrrrrwrrrk....", "kkwkwkrrrrrrk...",
    ".kyyyykrrwrrk...", ".kyyyykrrrrRk...", "kkwkwkrrrrRk....", "kRrrrrrRRRkk....",
    ".kkkkkkgkk......",
] + STEM[1:])

SHELL = ["k.......kkkk....", "kk....kkcccCkk..", ".kk..kchhccCcck.", ".kkkkkchcccCccck",
         "..kddkkccccCccck", ".kdwkdkcccCcccck",
         ".kdkkdkcccCcccCk", ".kddddkccCcccCCk", "..kkkkkkkkkkkkk."]
beetle = foe({"c": rgb("7a6ed2"), "C": rgb("4c409c"), "h": rgb("c8c0ff"), "d": rgb("5a5078")},
             SHELL + ["..k..k..k..k..k.", ".kk.kk.kk.kk.kk."], SHELL + ["...k..k..k..k...", "..kk.kk.kk.kk..."])

bat = foe({"p": rgb("8c5ac8"), "P": rgb("5a3690"), "r": rgb("ff5a5a")}, [
    "kk...........kk.", "kPk..k...k..kPk.", "kPPk.kk.kk.kPPk.", "kPPPkkpkpkkPPPk.",
    ".kPPkpppppkPPk..", ".kPPkrkprkkPPk..", "..kkkpppppkkk...", "....kpwpwpk.....",
    ".....kpppk......", "......k.k.......",
], [
    ".....k...k......", ".....kk.kk......", "....kkpkpkk.....", "..kkkpppppkkk...",
    ".kPPkrkprkkPPk..", "kPPPkpppppkPPPk.", "kPPkkpwpwpkkPPk.", "kPk..kpppk..kPk.",
    "kk....k.k....kk.",
])

fish = foe({"o": rgb("ff8c3c"), "O": rgb("d2602a")}, [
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
ufo = foe({"a": rgb("a0e6ff"), "g": rgb("78d25a"), "m": rgb("b4bed2"), "M": rgb("6e7896"),
           "y": rgb("ffe650"), "r": rgb("ff5a78")},
          UFO + ["kMyMMrMMyMMrMMk.", ".kkMMMMMMMMMkk..", "...kkkkkkkkk...."],
          UFO + ["kMrMMyMMrMMyMMk.", ".kkMMMMMMMMMkk..", "...kkkkkkkkk...."])

BEE = [".kkkkkkkkkkkk...", "kyyykyyykyyykk..", "kkwkkyyykyyykyk.", "kwkkkyyykyyykykk",
       "kyyykyyykyyykyk.", ".kYYkYYYkYYYkk..", "..kkkkkkkkkkk..."]
bee = foe({"y": rgb("ffcd28"), "Y": rgb("d2911e"), "a": rgb("d2f0ff")},
          ["....kkk..kkk....", "...kaaakkaaak...", "...kaaaakaaak...", "....kaaakaak...."] + BEE,
          ["................", "................", "..kkkkkkkkkkk...", "..kaaaakaaaak..."] + BEE)

seed = art(["......kkkk......", ".....kggggk.....", "....kghgggGk....", "....kgggggGk....",
            "....kggggGGk....", ".....kGGGGk.....", "......kkkk......"] + ["." * 16] * 4,
           {"g": rgb("b4e650"), "h": rgb("f5ffc8"), "G": rgb("78aa28")})

frames = hedgehog + frog + plant + beetle + bee + bat + fish + ufo + [seed]
# Une marge transparente d'un pixel entoure chaque case.
sheet = Image.new("RGBA", (18 * len(frames), 18))
for i, frame in enumerate(frames):
    sheet.paste(frame, (18 * i + 1, 1))
sheet.save("assets/foes.png")
