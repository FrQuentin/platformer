"""Genere assets/pets.png (pip install pillow) : les compagnons de la boutique.
Une ligne par compagnon, dans l'ordre de src/shop.rs. Dessines tournes vers la
gauche, puis retournes : comme le renard, ils regardent a droite."""
from PIL import Image, ImageOps

INK = (35, 25, 40, 255)
# Ces lettres n'ont pas de contour : bulle de sommeil, flammes.
BARE = "zZfFs"
COMMON = {"r": "e63c46", "R": "b4283c", "z": "e6f5ff", "Z": "a0d2f5",
          "f": "ffe15a", "F": "ff8232", "s": "c8c8d7"}

def rgb(text):
    return tuple(int(text[i:i + 2], 16) for i in (0, 2, 4)) + (255,)

def mix(color, other, part):
    return tuple(round(a + (b - a) * part) for a, b in zip(color, other))

def animal(rows, colors, soft=""):
    """14 pixels de large et de haut ; le contour est ajoute autour. Les
    lettres de `soft` sont eclairees en haut et ombrees en bas."""
    colors = {"k": INK, **{key: rgb(value) for key, value in {**COMMON, **colors}.items()}}
    at = lambda x, y: rows[y][x] if 0 <= x < 14 and 0 <= y < 14 else "."
    out = Image.new("RGBA", (16, 16))
    for y in range(-1, 15):
        for x in range(-1, 15):
            c = at(x, y)
            near = [at(x - 1, y), at(x + 1, y), at(x, y - 1), at(x, y + 1)]
            if c == ".":
                if any(n not in "." + BARE for n in near):
                    out.putpixel((x + 1, y + 1), INK)
                continue
            color = colors[c]
            if c in soft:
                if at(x, y - 1) in "." + BARE:
                    color = mix(color, (255, 250, 220, 255), 0.38)
                elif at(x, y + 1) in "." + BARE or at(x + 1, y) in "." + BARE:
                    color = mix(color, (90, 40, 90, 255), 0.25)
            out.putpixel((x + 1, y + 1), color)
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
    """Les memes lignes, avec d'autres lettres."""
    return ["".join(letters.get(c, c) for c in row) for row in rows]

def shut(rows):
    """Ferme les yeux : ils font deux pixels de haut, il reste celui du bas."""
    rows = [list(row) for row in rows]
    for y in range(len(rows) - 1):
        for x, c in enumerate(rows[y]):
            if c == "k" and rows[y + 1][x] == "k":
                rows[y][x] = rows[y][x + 1]
    return ["".join(row) for row in rows]

def silhouette(rows, letter):
    return ["".join("." if c == "." else letter for c in row) for row in rows]

# La bulle de sommeil, qui gonfle au bout du nez puis eclate.
BUBBLES = [["Z"], ["zZ", "ZZ"], [".ZZ.", "ZzZZ", "ZZZZ", ".ZZ."], ["Z..Z", "....", "....", "Z..Z"]]
# Pour ceux qui dorment debout, sans deborder sur eux.
SMALL = [["Z"], ["zZ", "ZZ"], ["zZ", "ZZ"], ["Z"]]

# Les images d'une ligne, dans l'ordre de `image` dans src/pet.rs : course x6,
# debout x4, clignement, assis x2, tour x4, sieste x4, saut, chute, reception,
# jeu x8, joie x4, baillement x4.
COUNT = 40

# Tous (sauf ceux qui volent) ont un collier rouge : on ne les confond pas avec
# les animaux des niveaux.
def four_legs(head, trunk, tails, tricks, yawn, play, **colors):
    """Chien, chat, renardeau : `b` le poil, `B` son ombre, `w` le poitrail,
    `d` les pattes. `tails` : basse, milieu, haute, chacune (x, y, lignes).
    `tricks` : quatre (hauteur de la tete, tete, queue, morceaux en plus).
    `yawn` : la gueule grande ouverte. `play` : son jeu, huit noms de `poses`."""
    low, middle, high = tails
    closed = shut(head)
    collar = ["rrrR"]
    def stand(legs, tail, nod=0, face=head, up=0):
        x, y, rows = tail
        return stack((x, y - up, rows), (0, 12 - up, legs), (0, 9 - up, trunk),
                     (2, 9 - up + max(nod, 0), collar), (0, 3 - up + nod, face))
    def sit(tail, face=head, nod=0, extra=()):
        x, y, rows = tail
        return stack((x, y + 3, rows), (0, 9, [
            "..wwbb........", "..wwbbbb......", "..wwbbbbbb....", "..wwbbBBbbb...", "..ddBBdddbb..."]),
            (2, 9, collar), (0, 3 + nod, face), *extra)
    def sleep(step):
        breath = [0, 1, 1, 0][step]
        mound = [".......bbbb...", ".....bbbbbbbb.", "....bbbbbbbbbb"]
        size = len(BUBBLES[step])
        return stack((0, 10 - breath, mound), (0, 12, ["....bbbbbbbbbb", "....BBbbbbbbbb"]),
                     (1, 14 - len(head), silhouette(head, "B")), (0, 14 - len(head), closed),
                     (7, 13, ["dddwww"]), (0, 7 - size, BUBBLES[step]))
    def bow(tail, face=head, y=7):
        """Les coudes par terre, l'arriere en l'air."""
        tx, ty, rows = tails[tail]
        return stack((tx, ty - 3, rows), (0, 6, [
            "........bbbb..", "......bbbbbbb.", "....bbbbbbbbb.", "...bbbbbbbbbb.", "..wwbbbbb.bbb.",
            "..wwbbb...BBb.", "..........BBb.", "ddddd.....ddd."]), (0, y, face))
    def dive(tail):
        """Le museau dans le sol : on ne voit plus que ses oreilles."""
        tx, ty, rows = tails[tail]
        return stack((tx, ty - 4, rows), (0, 5, [
            "........bbbb..", "......bbbbbbb.", ".....bbbbbbbb.", "....bbbbbbbbb.", "...bbbbbb.bbb.",
            "..wwbbbb..BBb.", "..wwbbb...BBb.", "..........BBb.", "..........ddd."]), (0, 11, head[:3]))
    still = ["..bbBB..BBbb..", "..ddBB..BBdd.."]
    fore = ["..bbBB..BBbb..", "..dd....BBdd.."]
    back = ["..bbBB..BBbb..", "....BB..BBdd.."]
    poses = {
        "bow": lambda: bow(0), "wag": lambda: bow(2), "dive": lambda: dive(0), "dig": lambda: dive(2),
        "hop": lambda: stand([".bbBB....BBbb.", "..dd......dd.."], high, up=2),
        "leap": lambda: stand(["bbBB......BBbb", "d............d"], low, -1, up=2),
        "land": lambda: stand(["..bbBB..BBbb..", ".dddBB..BBddd."], high, 2),
        "bark": lambda: stand(still, high, -1, yawn), "look": lambda: stand(still, middle),
        "lurk": lambda: bow(1, y=8), "sit": lambda: sit(high)}
    images = [
        # Le galop : ramasse, pousse, vole, se recoit.
        stand(["...bbBBBBbb...", "....dd..dd...."], middle),
        stand([".bbBB....BBbb.", "dd.........ddd"], low),
        stand(["bbBB......BBbb", "d............d"], low, 0, up=1),
        stand([".bbBB.....BBbb", ".dd..........."], middle),
        stand(["..bbBB..BBbb..", "..dd...dd....."], high, 1),
        stand(["...bbBBBBb....", "...dd.dd......"], high, 1),
        # Debout, il respire et remue la queue.
        stand(still, middle), stand(still, high), stand(still, middle, 1), stand(still, low, 1),
        stand(still, middle, 0, closed),
        sit(low), sit(middle),
        *[sit(tails[tail], face, nod, extra) for nod, face, tail, extra in tricks],
        *[sleep(step) for step in range(4)],
        stand([".bbBB.....BBbb", "dd..........dd"], low, -1),
        stand(["..bbBB....BBb.", "..dd.......dd."], high),
        stand(["..bbBB..BBbb..", ".dddBB..BBddd."], high, 2),
        *[poses[name]() for name in play],
        # La joie : il trepigne, les yeux fermes.
        stand(fore, middle, 0, closed), stand(still, high, -1, closed, up=1),
        stand(back, middle, 0, closed), stand(still, high, -1, closed, up=1),
        # Il baille, puis s'etire.
        sit(low, closed), sit(middle, shut(yawn), -1), sit(middle, shut(yawn), -1), bow(1, closed)]
    return [animal(image, colors, "bdw") for image in images]

def rabbit(**colors):
    face = [".cccc..", "ckcccc.", "ckcccc.", "pwccCc."]
    asleep = [".cccc..", "cccccc.", "cckkcc.", "pwccCc."]
    ears = {"up": (2, 0, ["cc.cc", "cp.cp", "cp.cp", "cp.cp"]),
            "back": (3, 2, ["...ccc", ".ccppc", "ccpcc."]),
            "flop": (2, 1, ["cc....", "cp.cc.", "cp.cpc", "cp.c.c"]),
            "down": (4, 3, ["cc.", "cpc", ".pc", ".cc"])}
    trunk = ["....ccccc.....", "..wccccccccww.", "..wwcccCCccww.", "..wwccCcccc..."]
    collar = ["rrrR"]
    def pose(ear, legs, eyes=face, nod=0, up=0):
        x, y, rows = ears[ear]
        return stack((0, 9 - up, trunk), (0, 12 - up, legs), (2, 8 + nod - up, collar),
                     (1, 4 + nod - up, eyes), (x, y + max(nod - up, -y), rows))
    def leap(up, legs, ear="back"):
        return pose(ear, legs, up=up)
    still = ["..wwccCcccc...", "..cc..cccccc.."]
    def sleep(step):
        breath, size = [0, 1, 1, 0][step], len(BUBBLES[step])
        return stack((0, 10 - breath, ["......cccccc..", "....ccccccccw.", "...ccccccccwww"]),
                     (0, 12, ["....ccccccccww", "...CCcccccccc."]), (1, 10, silhouette(face, "C")),
                     (0, 10, asleep), (6, 9, ["ccccc", "Cpppc"]), (0, 9 - size, BUBBLES[step]))
    crouch = pose("down", ["..wwccCccccc..", ".ccc.ccccccc.."], nod=2)
    # Un petit bond de joie.
    joy = [crouch, leap(2, ["..wccccccccc..", "..cc....cccc.."], "up"), leap(2, [".cwcccccccccc.", "cc.........ccc"]), crouch]
    # Il se debarbouille a deux pattes, puis une oreille.
    def wash(y, ear="flop", nod=0, x=0):
        return stack((0, 0, pose(ear, still, asleep, nod)), (x, y, ["ww", "wC"]))
    gape = asleep[:3] + ["kpccCc."]
    images = [
        pose("up", ["...wccCccccc..", "...cc.ccccc..."], nod=1),
        leap(1, ["..wccCcccccc..", ".cc......cccc."]),
        leap(2, [".cwcccccccccc.", "cc.........ccc"]),
        leap(2, [".cwcccccccccc.", ".cc.......ccc."]),
        leap(1, ["..wccccccccc..", "..cc....ccc..."], "up"),
        pose("up", ["..wwccCccccc..", "..cc.ccccc...."], nod=1),
        pose("up", still), pose("up", still, nod=1), pose("flop", still, nod=1), pose("flop", still),
        pose("up", still, asleep),
        pose("up", still), pose("flop", still, nod=1), *joy,
        *[sleep(step) for step in range(4)],
        leap(2, [".cwcccccccccc.", "cc.........ccc"]),
        leap(1, ["..wccccccccc..", ".cc.....ccc..."], "up"),
        crouch,
        wash(8, nod=1), wash(5), wash(8, nod=1), wash(5), wash(2, x=1), wash(6, "down", 1, 1), wash(2, x=1), pose("up", still),
        pose("flop", still, asleep, 1), pose("up", ["..wccccccccc..", "..cc....cccc.."], asleep, up=1),
        pose("flop", still, asleep, 1), pose("up", ["..wccccccccc..", "..cc....cccc.."], asleep, up=2),
        pose("flop", still, asleep), pose("down", still, gape), pose("down", still, gape),
        pose("down", ["..wwccCccccc..", "cccc.ccccccc.."], asleep, nod=2)]
    return [animal(image, colors, "cw") for image in images]

def penguin(**colors):
    head = [".dddddd.", "ddwddwdd", "dwkwwkwd", "dwkyykwd", ".wwyyww."]
    asleep = shut(head)
    happy = asleep[:4] + [".wwYYww."]
    trunk = ["dwwwwwwd", "dwwwwwwd", "ddwwwwdd", ".dlwwld."]
    wings = {"down": [(1, 9, [".d", "dd", "d."]), (11, 9, ["d.", "dd", ".d"])],
             "out": [(0, 9, ["..d", "ddd"]), (11, 9, ["d..", "ddd"])],
             "up": [(0, 6, ["d..", "dd.", ".dd", "..d"]), (11, 6, ["..d", ".dd", "dd.", "d.."])]}
    def bird(lean, wing, feet="..yy..yy..", face=head, sink=0, up=0):
        return stack(*[(x, y - up + sink, rows) for x, y, rows in wings[wing]],
                     (3, 9 + sink - up, trunk[:4 - sink]),
                     (3 + lean, 4 + sink - up, face), (3, 9 + sink - up, ["rrrrrrrR"]),
                     (2, 13 - up, [feet]))
    def sleep(step):
        sink, size = [2, 1, 1, 2][step], len(BUBBLES[step])
        return stack((0, 0, bird(0, "down", ".yyyllyyy.", asleep, sink)), (10, 8 - size, BUBBLES[step]))
    def slide(flipper, y=0):
        """Il glisse sur le ventre."""
        return stack((0, 7 + y, ["..ddddd.......", ".ddwwdddddd...", ".dkwddddddddd.", "yywwrdddddddd.",
                                 "YYwwrwwwwwwdyy", "..wwwwwwwww.yy"]), (6, 5 + y if flipper else 9 + y,
                                 ["...d", "..dd", ".dd."] if flipper else ["dddd", ".lll"]))
    gape = asleep[:3] + ["dwkYYkwd", ".wwYYww."]
    images = [
        bird(-1, "out", "..yy......"), bird(-1, "down", ".yyy..yy.."), bird(0, "down", "..yy..yy.."),
        bird(1, "out", "......yy.."), bird(1, "down", "..yy..yyy."), bird(0, "down", "..yy..yy.."),
        bird(0, "down"), bird(0, "down"), bird(0, "out", sink=1), bird(0, "down", sink=1),
        bird(0, "down", face=asleep),
        bird(0, "down", ".yyyllyyy.", sink=1), bird(0, "out", ".yyyllyyy.", sink=1),
        bird(0, "out", face=happy, sink=1), bird(0, "up", face=happy, up=2),
        bird(0, "out", face=happy, up=2), bird(0, "up", face=happy),
        *[sleep(step) for step in range(4)],
        bird(0, "up", "...yy.yy..", up=1), bird(0, "out", "..yy..yy..", up=1),
        bird(0, "out", ".yyy..yyy.", sink=2),
        bird(-1, "up", up=1), slide(True), slide(False, 1), slide(True, 1), slide(False, 1), slide(True, 1),
        bird(0, "out", ".yyy..yyy.", sink=2), bird(0, "up", face=happy),
        bird(-1, "up", "..yy......", happy, up=1), bird(-1, "out", face=happy),
        bird(1, "up", "......yy..", happy, up=1), bird(1, "out", face=happy),
        bird(0, "down", face=asleep, sink=1), bird(0, "out", face=gape), bird(0, "up", face=gape),
        bird(0, "down", face=asleep, sink=1)]
    return [animal(image, colors, "dwy") for image in images]

def flying(wings, blink, trick, asleep, play, joy, yawn, colors, soft):
    """Ils volent toujours, sauf pour dormir : six battements d'ailes."""
    a, b, c, d, e, f = wings
    images = [a, b, c, d, e, f, a, b, c, d, blink, a, c, *trick, *asleep, d, a, d, *play, *joy, *yawn]
    return [animal(image, colors, soft) for image in images]

def owl(**colors):
    body = ["b......b", "bbb..bbb", "bbbbbbbb", "yyybbyyy", "ykybbyky", "ykyooyky", "bbbOObbb",
            ".bcbcbB.", ".cbcbcB.", "..o..o.."]
    asleep = body[:3] + ["bbbbbbbb", "BkkBBkkB", "bbbooBbb"] + body[6:]
    left = body[:3] + ["yybbyyyb", "kybbkyyb", "kyookyyb", "bbOObbbb"] + body[7:]
    right = body[:3] + ["byyybbyy", "byykbbyk", "byykooyk", "bbbbOObb"] + body[7:]
    behind = body[:3] + ["bbBbbBbb", "bBbbbbBb", "bbBbbBbb", "bbbBBbbb"] + body[7:]
    wings = [[(0, 2, ["b...", "Bb..", "Bbb.", ".Bbb", "..bb"])], [(0, 5, ["bb..", "Bbbb", ".Bbb"])],
             [(0, 8, [".bbb", "bbbb", "B.B."])], [(0, 8, ["..bb", ".bbb", "bbb.", "BB.."])],
             [(1, 8, [".bb", "bbb", "Bb.", "B.."])], [(0, 7, [".bbb", "bbbb", "BB.."])]]
    def both(parts):
        return parts + [(14 - x - len(rows[0]), y, [row[::-1] for row in rows]) for x, y, rows in parts]
    def bird(step, y, face=body):
        return stack(*both(wings[step]), (3, y, face))
    def sleep(step):
        breath, size = [0, 1, 1, 0][step], len(SMALL[step])
        sides = both([(2, 10, ["b", "b", "B"])])
        return stack(*sides, (3, 4, asleep), (3, 4 - breath, asleep[:7]), (0, 5 - size, SMALL[step]))
    hoot = asleep[:5] + ["bbbOObbb", "bbbOObbb"] + body[7:]
    def preen(step, fallen=None):
        """Il se lisse les plumes, et en perd une."""
        feather = [] if fallen is None else [(12 + fallen // 2 % 2, 5 + fallen, ["c"])]
        return stack(*both([(1, 8, [".b", "bb", "b."])]), (3, 11, body[7:]), (2 - step, 5 + step, asleep[:7]), *feather)
    def ruffle(step):
        """Il s'ebouriffe : tout rond."""
        fluff = ["b.b.bb.b.b", "bbbbbbbbbb", "cbbcbbcbbB", "bcbbcbbcbB", ".bcbbcbbB.", "...o..o..."]
        return stack((2 - step, 8, fluff), (4 - step, 3, asleep[:7]))
    return flying([bird(0, 4), bird(1, 4), bird(2, 3), bird(3, 2), bird(4, 3), bird(5, 3)],
                  bird(0, 4, asleep), [bird(1, 4, left), bird(3, 3, behind), bird(1, 4, right), bird(3, 3)],
                  [sleep(step) for step in range(4)],
                  [preen(0), preen(1), preen(0, 1), preen(1, 3), preen(0, 5), preen(1, 7), ruffle(0), ruffle(1)],
                  [bird(0, 4, asleep), bird(2, 2, asleep), bird(0, 3, asleep), bird(2, 1, asleep)],
                  [bird(5, 4, asleep), bird(0, 4, hoot), bird(0, 4, hoot), bird(4, 4, asleep)], colors, "bc")

def ghost(**colors):
    head = ["..mmmmm...", ".mmmmmmm..", "mmmmmmmmm.", "mmkmmkmmm.", "mmkmmkmmmM",
            "mpmmmmpmmM", "mmmkkmmmmM", "mmmmmmmmMM", "mmmmmmmMMM"]
    closed = shut(head)
    asleep = closed[:6] + ["mmmmkmmmmM"] + closed[7:]
    boo = head[:6] + ["mmkkkkmmmM", "mmkppkmmMM", "mmmkkmmMMM"]
    hems = [["mm.mmm.mMM", "m...m...M."], ["mmm.mmm.MM", ".m...m...M"], [".mmm.mmm.M", ".m...m...M"],
            ["..mmm.mmMM", "..m...m..M"], ["m..mmm.mMM", "...m...M.."], ["mm..mmm.MM", "m....m..M."]]
    arms = {0: [(0, 9, ["mm"]), (11, 9, ["MM"])], 1: [(0, 7, ["m.", "mm"]), (11, 7, [".M", "MM"])],
            2: [(0, 5, ["m.", "mm", ".m"]), (11, 5, [".M", "MM", "M."])]}
    def spook(step, face=head, arm=0, y=2):
        return stack(*arms[arm], (2, y, face), (2, y + 9, hems[step]))
    def sleep(step):
        y, size = [3, 2, 2, 3][step], len(SMALL[step])
        return stack((2, y, asleep), (2, y + 9, hems[step][:2]), (0, 4 - size, SMALL[step]))
    gape = closed[:5] + ["mmmkkmmmmM", "mmkppkmmMM", "mmmkkmmMMM", "mmmmmmMMMM"]
    def melt(rows):
        """Il fond, la tete la derniere."""
        return stack((2, 13 - rows, head[:rows]), (1, 12, [".mmmmmmmmmM.", "mmmmmmmmmmMM"]))
    def puddle(peeks):
        eyes = "mmkmmkmmmmMM" if peeks else "mmmmmmmmmmMM"
        return stack((1, 11, ["..mmmmmmmM..", eyes, eyes]))
    return flying([spook(i, y=[2, 2, 1, 1, 1, 2][i]) for i in range(6)], spook(0, closed),
                  [spook(0, closed, 0, 3), spook(1, boo, 2, 1), spook(2, boo, 2, 0), spook(3, boo, 1, 1)],
                  [sleep(step) for step in range(4)],
                  [spook(0, closed, 0, 3), melt(5), melt(3), puddle(False), puddle(True), puddle(False),
                   spook(1, boo, 2, 0), spook(2, boo, 2, 1)],
                  [spook(0, closed, 1, 2), spook(2, closed, 2, 0), spook(3, closed, 1, 1), spook(5, closed, 2, 0)],
                  [spook(0, closed, 0, 3), spook(1, gape, 1, 2), spook(2, gape, 2, 1), spook(3, closed, 0, 3)],
                  colors, "mM")

def dragon(**colors):
    body = ["..h.h.....", ".ttttt....", ".tkttt....", "ttktttt...", "nttttttt..", ".yyttttttt", "...yyttttt",
            "...yyytttT", "....yyttT.", "....tt.TT."]
    asleep = shut(body)
    roar = body[:4] + ["ntttttt...", ".rrttttt..", "yy.ytttttt"] + body[7:]
    gape = shut(roar)
    tails = [(9, 9, ["t....", ".tt.h", "..ttt"]), (9, 8, ["...h.", ".tttt", "tt..."]), (9, 7, ["....h", "...tt", "tttt."]),
             (9, 8, ["....h", ".tttt", "tt..."])]
    wings = [(6, 1, ["P...PP.", "PpPppP.", ".PppppP", ".PpppP.", ".PppP..", ".PpP...", ".PP....", ".P....."]), (6, 2, ["..PPPPP", ".PppppP", ".Pppp..", ".PppP..", ".PpP...", ".PP...."]),
             (7, 5, [".PPPPPP", "PppppP.", "Ppp...."]), (6, 7, ["PPPP...", ".PpppP.", "..PppPP", "...P..."]),
             (6, 7, ["PPP....", ".PppP..", ".PppP..", "..PP..."]), (7, 5, ["..PPPP.", "PPpppP.", "PPpp...", ".P....."])]
    def fly(step, face=body, dx=0, y=4, flame=()):
        x0, y0, rows = tails[[0, 1, 2, 2, 3, 0][step]]
        tail = [row[:14 - x0] for row in rows]
        x, wy, wing = wings[step]
        return stack((x0, y0 + y - 4, tail), (dx, y, face), (x, wy, wing), *flame)
    def sleep(step):
        breath, size = [0, 1, 1, 0][step], len(BUBBLES[step])
        head = ["..h.h..", ".ttttt.", ".tttttt", "ntkttt."]
        return stack((4, 9 - breath, ["..tttttt..", ".tttttttt.", "tttttttttt"]), (4, 11, ["tttttttttt", "tttttttttt"]),
                     (6, 8 - breath, [".PPPPP..", "PppppPP.", ".PppP..."]), (1, 10, silhouette(head, "T")),
                     (0, 10, head), (7, 13, ["TTttttt"]), (0, 9 - size, BUBBLES[step]))
    trick = [fly(1, asleep, 1), fly(3, roar, 3, flame=[(0, 8, [".Ff", "Fff", ".F."])]),
             fly(4, roar, 3, flame=[(0, 7, ["F..", ".Ff", "Fff", "FFf", "F.."])]),
             fly(5, body, 1, flame=[(0, 6, ["s"]), (1, 4, ["s"])])]
    return flying([fly(i, y=[4, 4, 3, 3, 3, 4][i]) for i in range(6)], fly(0, asleep), trick,
                  [sleep(step) for step in range(4)],
                  # Un looping (voir `Pet` dans src/pet.rs), puis il en souffle encore.
                  [fly(0), fly(1), fly(2, y=3), fly(3, y=3), fly(4, y=3), fly(5), fly(0, asleep), fly(1, roar, 1)],
                  [fly(1, asleep), fly(3, asleep, y=3), fly(5, asleep, y=2), fly(3, asleep, y=3)],
                  [fly(5, asleep, 1), fly(0, gape, 2, flame=[(0, 8, ["s"])]),
                   fly(1, gape, 2, flame=[(1, 6, ["s"]), (0, 4, ["s"])]), fly(4, asleep, 1)], colors, "tpy")

DOG = ["..bbbb.", ".bwwbbB", ".wkwbBB", "nwkwbBB", "wwwwwBB", ".www..B"]
PANT = DOG[:5] + [".pwww.B"]
CAT = ["b...b..", "bp.pb..", "bbBbbb.", "bkbbkb.", "bkwwkb.", ".wpwwb."]
FOX = ["n...n..", "bb.bb..", "bbbbbb.", "bkbbkb.", "wkwwkb.", "nwwwwb."]
YIP = FOX[:3] + ["bbbbbb.", "nkwwkb.", ".wppww."]

PETS = [
    # Il halete en remuant la queue.
    four_legs(DOG, ["....bbbbbbb...", "..wwbbbbbbbb..", "..wwwbbBBbbb.."],
              [(11, 8, ["..b", "bb."]), (11, 6, [".b", "bb", "b."]), (10, 5, [".w", ".b", "bb", "b."])],
              [(0, PANT, 1, ()), (1, PANT, 2, ()), (0, PANT, 1, ()), (1, PANT, 0, ())],
              # Il invite a jouer, saute sur place et aboie.
              PANT, ["bow", "wag", "bow", "wag", "hop", "land", "bark", "look"],
              b="cd8746", B="8c5230", w="fff8e8", n="50384a", d="ebbe82", p="ff7896"),
    # Il se leche la patte.
    four_legs(CAT, ["....bBbBbBb...", "..wwbBbBbBbb..", "..wwbbbbbbbb.."],
              [(10, 8, ["...b", ".bbb", "bb.."]), (11, 5, [".b.", "..b", "..b", ".bb", "bb."]),
               (11, 4, ["bb.", "b..", "b..", "bb.", ".b."])],
              [(nod, shut(CAT), tail, ((0, y, ["ww", "wB", "bB"]),))
               for nod, tail, y in ((0, 0, 9), (0, 1, 8), (1, 2, 8), (0, 1, 9))],
              # Il se tapit, remue l'arriere-train et bondit.
              CAT[:4] + ["bwppwb.", ".wppwb."], ["lurk", "wag", "lurk", "wag", "leap", "leap", "land", "sit"],
              b="96a0b9", B="6e7896", w="f0f5ff", p="ff96aa", d="dce4f0"),
    rabbit(c="f5dcb4", C="d2aa7d", p="ff96aa", w="ffffff"),
    # Il glapit, le museau en l'air.
    four_legs(FOX, ["....bbbbbbb...", "..wwbbbbbbbb..", "..wwwbbBBbbb.."],
              [(10, 8, ["..ww", ".bbw", "bbb."]), (10, 6, [".w.", "www", "bww", "bb."]),
               (9, 5, [".w..", "www.", "wwb.", ".bb.", ".bb."])],
              [(0, shut(FOX), 1, ()), (-1, YIP, 2, ()), (0, FOX, 1, ()), (-1, YIP, 2, ())],
              # Il mulote : un bond, et le museau dans le sol.
              YIP, ["bow", "lurk", "hop", "leap", "dive", "dig", "dive", "dig"],
              b="ffa046", B="cd6e32", w="fff8e8", n="50384a", d="78463c", p="e65a6e"),
    penguin(d="46508c", w="ffffff", y="ffa62e", Y="d2553c", l="c8d2eb"),
    owl(b="aa7346", B="78482d", c="f0d7aa", y="ffe15a", o="ff963c", O="d2691e"),
    ghost(m="b4f5dc", M="82dcbe", p="ff96b4"),
    dragon(t="3cb9b4", T="288c91", y="ffeba0", p="ff9650", P="d75f37", h="fff8e8", n="1e6e78", r="e63c46"),
]
assert all(len(images) == COUNT for images in PETS)
# Une marge transparente d'un pixel entoure chaque case.
sheet = Image.new("RGBA", (18 * COUNT, 18 * len(PETS)))
for y, frames in enumerate(PETS):
    for x, frame in enumerate(frames):
        sheet.paste(frame, (18 * x + 1, 18 * y + 1))
sheet.save("assets/pets.png")
print(f"{len(PETS)} compagnons dans assets/pets.png")
