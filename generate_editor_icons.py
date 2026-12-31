"""Dessine assets/ui/editor_icons.png : les icones des boutons de l'editeur et des
menus, sur une ligne, dans l'ordre de `icon` (src/editor.rs). Chacune fait 12x12, contour
compris. Pour regenerer : python3 generate_editor_icons.py (necessite pillow)"""
from PIL import Image

COLORS = {
    "w": "fffaf0", "s": "b4b9cd", "d": "787d96", "k": "231928",
    "y": "ffcd28", "f": "ffe98c", "o": "f08c32", "r": "f05050", "p": "ffaaa0", "h": "e6788c",
    "g": "64d25a", "l": "b4f58c", "c": "50d2f0", "b": "3c8ce6", "u": "2864b4",
    "t": "3c963c", "e": "78462d", "v": "8c50dc", "a": "d2a0ff", "n": "a0643c", "m": "d29155",
}

ICONS = {
    # Mes niveaux : un dossier.
    "leave": """
..........
yyyy......
yyyyy.....
yyyyyyyyyy
yyyyyyyyyy
ffffffffff
ffffffffff
yyyyyyyyyy
yyyyyyyyyy
oooooooooo""",
    "settings": """
....ss....
.s.ssss.s.
.ssssssss.
..sskkss..
sssk..ksss
sssk..ksss
..sskkss..
.ssssssss.
.d.dddd.d.
....dd....""",
    "undo": """
...c......
..cc......
.ccccccc..
ccccccccc.
.cccccccc.
..cc...ccc
...c....cc
.......ccc
...cccccc.
...ccccc..""",
    # Faisable ? : une loupe.
    "judge": """
..wwww....
.wccccw...
wccfccccw.
wcfcccccw.
wcccccccw.
wccccccw..
.wccccw...
..wwwwnn..
.......nnn
........nn""",
    # Tester d'ici : un repere sur la carte.
    "begin": """
..rrrrrr..
.rprrrrrr.
.rprwwrrr.
.rrwwwwrr.
.rrwwwwrr.
.rrrwwrrr.
..rrrrrr..
...rrrr...
....rr....
....rr....""",
    "test": """
.gg.......
.glgg.....
.gllggg...
.gllllggg.
.glllllggg
.gggggggg.
.gggggg...
.ggggg....
.ggg......
.g........""",
    "brush": """
........mn
.......mnn
......mnn.
.....mnn..
...ssnn...
..yssd....
.yyyss....
.yyyyo....
yyyyo.....
yyoo......""",
    "rectangle": """
wwwwwwwwww
wccccccccw
wcccccccbw
wcccccccbw
wcccccccbw
wcccccccbw
wcccccccbw
wcccccccbw
wbbbbbbbbw
wwwwwwwwww""",
    "fill": """
...ss.....
..s..s....
..s.wss...
..swssss..
.swssssss.
swsssssssc
.ssssssdcc
..ssssd.cc
...ssd..cc
....d...cc""",
    "select": """
www.ww.www
w........w
w........w
..........
w........w
w........w
..........
w........w
w........w
www.ww.www""",
    "copy": """
wwwwww....
wssssw....
wwwwww....
wssswwwwww
wwwwwssssw
wssswwwwww
wwwwwssssw
....wwwwww
....wssssw
....wwwwww""",
    "cut": """
ss......ss
.ss....ss.
..ss..ss..
...ssss...
....ss....
...rrrr...
.rrr..rrr.
r..r..r..r
r..r..r..r
.rr....rr.""",
    "paste": """
...ssss...
nnnsddsnnn
nnssssssnn
nwwwwwwwwn
nwddddddwn
nwwwwwwwwn
nwddddddwn
nwwwwwwwwn
nwddddwwwn
nnnnnnnnnn""",
    # Vider : une poubelle.
    "clear": """
....rr....
.rrrrrrrr.
..........
.rrrrrrrr.
.rprprprr.
.rprprprr.
.rprprprr.
.rprprprr.
.rrrrrrrr.
..rrrrrr..""",
    # La gomme, dans son etui bleu.
    "eraser": """
......cc..
.....cbbb.
....cbbbbb
...wbbbbbb
..pwwbbbu.
.ppppwwu..
ppppppw...
hpppph....
.hpph.....
..hh......""",
    # Les onglets : du sol, une plateforme, une gelee, des piques, un bloc
    # surprise, une gemme, un drapeau et un portail.
    "ground": """
llllllllll
gggggggggg
gtggtggtgg
ntnntnntnn
nnnnnnnnnn
nnennnnnen
nnnnnnnnnn
nnnnnennnn
nennnnnnnn
nnnnnnnnen""",
    "platforms": """
....ww....
...wwww...
..wwwwww..
..........
mmmmmmmmmm
nenneenenn
..........
..wwwwww..
...wwww...
....ww....""",
    "enemies": """
..........
...llll...
..lggggg..
.lgggggggg
.ggwkgwkgg
gggwkgwkgg
gggggggggg
ggggkkgggg
gggggggggg
tttttttttt""",
    "traps": """
..w....w..
..w....w..
..w....w..
.wws..wws.
.wws..wws.
.wws..wws.
wwwsswwwss
wwwsswwwss
dddddddddd
dddddddddd""",
    "surprises": """
ffffffffff
fyyyyyyyyo
fyywwwwyyo
fyywyywyyo
fyyyyywyyo
fyyyywwyyo
fyyyyyyyyo
fyyyywyyyo
fyyyyyyyyo
oooooooooo""",
    "items": """
..........
.rr....rr.
rprr..rrrr
rprrrrrrrr
rrrrrrrrrr
rrrrrrrrrr
.rrrrrrrr.
..rrrrrr..
...rrrr...
....rr....""",
    "course": """
.srr......
.srrrrr...
.srrrrrrrr
.srrrrrrrr
.srrrrrr..
.srrr.....
.s........
.s........
.s........
sss.......""",
    "areas": """
...vvvv...
..vaaaav..
.vakkkkav.
.vakbckav.
vakbcckkav
vakccbkkav
.vakcbkav.
.vakkkkav.
..vaaaav..
...vvvv...""",
    # Les reglages : un crayon, une planete, une regle, un ecran qui avance.
    "name": """
......rr..
.....rrrr.
....swrrr.
...yyswr..
..yyyos...
.yyyoo....
myyoo.....
mmoo......
kmm.......
kk........""",
    "world": """
...bbbb...
.bggbbbcb.
.gggggbcc.
bggggbbbcb
bbggbbbbbb
bbbgbbgggb
bbbbbggggb
.ubbbbggb.
.uubbbgbb.
...uuuu...""",
    "length": """
..........
..k....k..
.kw....wk.
kwwwwwwwwk
.kw....wk.
..k....k..
yyyyyyyyyy
ykykykykyy
ykyyykyyyy
oooooooooo""",
    "scroll": """
wwwwwwwwww
wbbbbbbbbw
wbbwbbbbbw
wbbwwbbbbw
wbbwwwbbbw
wbbwwbbbbw
wbbwbbbbbw
wggggggggw
wwwwwwwwww
...dddd...""",
    # Puis les choix : non, trois vitesses et trois longueurs.
    "crescent": """
...fff....
..fff.....
.fff......
ffff......
ffff......
ffff.....f
fffff...ff
.ffffffff.
..ffffff..
...oooo...""",
    "ok": """
..........
........gg
.......ggg
......ggl.
gg...ggl..
ggg.ggl...
.ggggl....
..ggl.....
...l......
..........""",
    "none": """
rr......rr
rrr....rrr
.rrr..rrr.
..rrrrrr..
...rrrr...
...rrrr...
..rrrrrr..
.rrr..rrr.
rrr....rrr
rr......rr""",
    "slow": """
...cc.....
...ccc....
....ccc...
.....ccc..
......ccc.
......ccc.
.....ccc..
....ccc...
...ccc....
...cc.....""",
    "normal": """
.cc..cc...
.ccc.ccc..
..ccc.ccc.
...ccc.ccc
....ccc.cc
....ccc.cc
...ccc.ccc
..ccc.ccc.
.ccc.ccc..
.cc..cc...""",
    "fast": """
o..o..o...
oo.oo.oo..
.oo.oo.oo.
..oo.oo.oo
...oo.oo.o
...oo.oo.o
..oo.oo.oo
.oo.oo.oo.
oo.oo.oo..
o..o..o...""",
    "half": """
...fffd...
.ffffddd..
.ffffdddd.
fffffddddd
fffffddddd
fffffddddd
fffffddddd
.ffffdddd.
.ooffdddd.
...oood...""",
    "full": """
...ffff...
.ffffffff.
.ffyyffff.
fffyyfffff
ffffffffff
ffffffyyff
fyfffffyff
.fffffffo.
.ooffffoo.
...oooo...""",
    # Mes niveaux : nouveau, importer, partager, retour.
    "new": """
...gggg...
...glgg...
...glgg...
gggglggggg
glllllgggg
gggglggggg
gggggggggg
...gggg...
...gggg...
...gggg...""",
    "import": """
...gggg...
...gggg...
...gggg...
.gggggggg.
..gggggg..
s..gggg..s
s...gg...s
ss......ss
ssssssssss
dddddddddd""",
    "share": """
....cc....
...cccc...
..cccccc..
.cccccccc.
...cccc...
s..cccc..s
s..cccc..s
ss......ss
ssssssssss
dddddddddd""",
    "back": """
....oo....
...ooo....
..oooo....
.ooooooooo
oooooooooo
oooooooooo
.ooooooooo
..oooo....
...ooo....
....oo....""",
    # L'accueil : un sac, une coupe, un graphique et une sortie.
    "shop": """
...wwww...
..w....w..
..w....w..
rrrrrrrrrr
rprrrrrrrr
rprryyrrrr
rprryyrrrr
rrrrrrrrrr
rrrrrrrrrr
.rrrrrrrr.""",
    "trophy": """
.yyyyyyyy.
yyfyyyyoyy
y.fyyyyo.y
yyfyyyyoyy
.yyyyyyyy.
..yyyyoo..
...yyoo...
....yo....
...yyoo...
..mnnnnn..""",
    "stats": """
.......rr.
.......rr.
.......rr.
....yy.rr.
....yy.rr.
....yy.rr.
.cc.yy.rr.
.cc.yy.rr.
.cc.yy.rr.
ssssssssss""",
    "quit": """
nnnnnn....
nmmmmn....
nmmmmn..o.
nmmmmn..oo
nmmmyooooo
nmmmmooooo
nmmmmn..oo
nmmmmn..o.
nmmmmn....
nnnnnn....""",
    # La pause : recommencer, et la maison du menu principal.
    "restart": """
...cccc..c
..cccccccc
.cc....ccc
cc....cccc
cc........
cc........
cc......cc
.cc....cc.
..cccccc..
...cccc...""",
    "home": """
....rr....
...rrrr.n.
..rrrrrrn.
.rrrrrrrr.
rrrrrrrrrr
.wwwwwwww.
.wccwwnnw.
.wccwwnnw.
.wwwwwnnw.
.wwwwwnnw.""",
    # Les reglages : les pages, l'affichage, le son et les commandes.
    "keyboard": """
..........
dddddddddd
dwdwdwdwdd
dddddddddd
ddwdwdwdwd
dddddddddd
ddwwwwwwdd
dddddddddd
..........
..........""",
    "pad": """
..........
.vvv..vvv.
vvvvvvvvvv
vvwvvvvrvv
vwwwvvyvgv
vvwvvvvcvv
vvvvvvvvvv
vvvv..vvvv
vvv....vvv
.v......v.""",
    "speaker": """
....s.....
...ss..c..
..sss...c.
sssss.c..c
sssss..c.c
sssss..c.c
sssss.c..c
..sss...c.
...ss..c..
....s.....""",
    "language": """
.wwwwwwww.
wwwwbbwwww
wwwbwwbwww
wwwbwwbwww
wwwbbbbwww
wwwbwwbwww
.wwwwwwww.
..www.....
..ww......
..w.......""",
    "skull": """
..wwwwww..
.wwwwwwww.
wwwwwwwwww
wwkkwwkkww
wwkkwwkkww
wwwwkkwwww
.wwwwwwww.
..wwwwww..
..wkwwkw..
..wkwwkw..""",
    "fullscreen": """
.....ccccc
......cccc
......cccc
.....ccc.c
....ccc...
...ccc....
c.ccc.....
cccc......
cccc......
ccccc.....""",
    "vsync": """
..g....b..
.ggg...b..
ggggg..b..
..g....b..
..g....b..
..g....b..
..g....b..
..g..bbbbb
..g...bbb.
..g....b..""",
    "fps": """
..........
..ggyyoo..
.gwwwwwwo.
gwwwwwwkwr
gwwwwwkwwr
gwwwwkwwwr
gwwwkkwwwr
gwwwwwwwwr
dddddddddd
..........""",
    "music": """
...vvvvvvv
...vvvvvvv
...v.....v
...v.....v
...v.....v
...v.....v
.vvv...vvv
vvvv..vvvv
vvvv..vvvv
.vv....vv.""",
    "bell": """
....yy....
...yyyy...
..yfyyyo..
..yfyyyo..
..yfyyyo..
..yfyyyo..
.yyyyyyoo.
yyyyyyyooo
....nn....
....nn....""",
    "left": """
....cc....
...ccc....
..cccc....
.ccccccccc
cccccccccc
cccccccccc
.ccccccccc
..cccc....
...ccc....
....cc....""",
    "jump": """
....cc....
...cccc...
..cccccc..
.cccccccc.
cccccccccc
...cccc...
...cccc...
...cccc...
..........
gggggggggg""",
    "pound": """
...rrrr...
...rrrr...
...rrrr...
rrrrrrrrrr
.rrrrrrrr.
..rrrrrr..
...rrrr...
....rr....
..........
nnnnnnnnnn""",
    "fire": """
....r.....
....rr....
...rrr..r.
.r.rorr.r.
.rrroorrr.
rrrooyorrr
rroyyyyorr
rroyffyorr
.rroffyrr.
..rrrrrr..""",
    "door": """
..nnnnnn..
.nnnnnnnn.
.nmmmmmmn.
.nmmmmmmn.
.nmmmmmmn.
.nmmmmymn.
.nmmmmmmn.
.nmmmmmmn.
.nmmmmmmn.
.nmmmmmmn.""",
    "pause": """
..........
.www..www.
.www..www.
.www..www.
.www..www.
.www..www.
.www..www.
.www..www.
.www..www.
..........""",
    # Les trois difficultes, puis la boutique : ses onglets et ses prix.
    "easy": """
..gggggg..
.gggggggg.
gggggggggg
ggkggggkgg
ggkggggkgg
gggggggggg
ggkggggkgg
gggkkkkggg
.gggggggg.
..gggggg..""",
    "medium": """
..yyyyyy..
.yyyyyyyy.
yyyyyyyyyy
yykyyyykyy
yykyyyykyy
yyyyyyyyyy
yyyyyyyyyy
yyykkkkyyy
.yyyyyyyy.
..yyyyyy..""",
    "hard": """
..rrrrrr..
.rrrrrrrr.
rkrrrrrrkr
rrkkrrkkrr
rrkrrrrkrr
rrrrrrrrrr
rrrkkkkrrr
rrkrrrrkrr
.rrrrrrrr.
..rrrrrr..""",
    "hats": """
..vvvvvv..
..vavvvv..
..vavvvv..
..vavvvv..
..yyyyyy..
..yyyyyy..
..vvvvvv..
vvvvvvvvvv
vvvvvvvvvv
..........""",
    "coats": """
..rr..rr..
.rrrwwrrr.
rrrrwwrrrr
rrrrwwrrrr
rrrrryrrrr
rr.rrrr.rr
rr.rryr.rr
...rrrr...
..rrryrr..
..rrrrrr..""",
    "boots": """
..mmmm....
..mmmm....
..nnnn....
..nnnn....
..nnnn....
..nnnnnn..
..nnnnnnnn
..nnnnnnnn
..eeeeeeee
..ee...eee""",
    "scarves": """
..gggggg..
.gggggggg.
gg......gg
ggg....ggg
.gllggggg.
..gggggg..
..ggg.ggg.
..yyy.yyy.
..ggg.ggg.
..g.g.g.g.""",
    "furs": """
o........o
oo......oo
ooo....ooo
oooooooooo
ookooookoo
oooooooooo
wwooooooww
.wwwoowww.
..wwkkww..
...wwww...""",
    "pets": """
..nn..nn..
..nn..nn..
nn......nn
nn.nnnn.nn
..nnnnnn..
.nnnnnnnn.
.nnnnnnnn.
.nnnnnnnn.
..nn..nn..
..........""",
    "legend": """
..........
y...yy...y
yy..yy..yy
yyyyyyyyyy
yyyyyyyyyy
yryyccyyry
yyyyyyyyyy
oooooooooo
..........
..........""",
    "coin": """
...yyyy...
.yyyyyyyy.
.yfyyyyoy.
yyfyooyyoy
yyfyooyyoy
yyfyooyyoy
yyfyooyyoy
.yfyyyyoy.
.yyyyyyyy.
...yyyy...""",
    "gift": """
..rr..rr..
.r..rr..r.
..rrrrrr..
bbbbrrbbbb
bbbbrrbbbb
.bbbrrbbb.
.bbbrrbbb.
.bbbrrbbb.
.bbbrrbbb.
.bbbrrbbb.""",
    # Le loup gobe un monstre : une gueule pleine de crocs.
    "eat": """
.ssssssss.
ssssssssss
swwsrrswws
swwrrrrwws
srwrrrrwrs
srrrrrrrrs
srwrrrrwrs
swwrrrrwws
ssssssssss
.ssssssss.""",
    # La hauteur d'un niveau : une tour, et une fleche qui monte.
    "height": """
.r....ssss
rrr...swss
.r....ssws
.r....ssss
.r....swss
.r....ssws
.r....ssss
.r...ssnns
.r...ssnns
.r...ssnns""",
    # Un morceau et son reflet, de chaque cote d'un miroir.
    "flip": """
....ss....
...c..u...
..cc..uu..
.ccc..uuu.
ccccssuuuu
ccccssuuuu
.ccc..uuu.
..cc..uu..
...c..u...
....ss....""",
}
ICONS["blocks"] = """
nnnn..yyyy
nnnn..yyyy
nnnn..yyyy
nnnn..yyyy
..........
..........
rrrr..cccc
rrrr..cccc
rrrr..cccc
rrrr..cccc"""
ICONS["dots"] = """
..........
..........
..........
ww..ww..ww
ww..ww..ww
ww..ww..ww
..........
..........
..........
.........."""
ICONS["pipe"] = """
gggggggggg
lggggggttt
lggggggttt
gggggggggg
.lgggggtt.
.lgggggtt.
.lgggggtt.
.lgggggtt.
.lgggggtt.
.lgggggtt."""
ICONS["sea"] = """
..........
...ccc....
..cwwcc...
.cw..cc...
.cc...c..c
cccccccccc
bbcccbbccc
bbbbbbbbbb
ubbbuubbbu
uuuuuuuuuu"""
ICONS["lock"] = """
...ssss...
..ss..ss..
..s....s..
..s....s..
yyyyyyyyyy
yffyyyyyyo
yyyykkyyyo
yyyykkyyyo
yyyyyyyyyo
oooooooooo"""
ICONS["unlock"] = """
.....ssss.
....ss..ss
....s....s
....s.....
gggggggggg
gllgggggge
ggggkkgggt
ggggkkgggt
gggggggggt
tttttttttt""".replace("e", "t")
ICONS["save"] = """
bbbbbbbbb.
bbwwwwwbbb
bbwwwwubbb
bbwwwwwbbb
bbbbbbbbbb
bbbbbbbbbb
bwwwwwwwwb
bwssssswwb
bwwwwwwwwb
uuuuuuuuuu"""
ICONS["pipette"] = """
.......rr.
......rrrr
....d.rrrr
.....drrr.
....sddd..
...sws.d..
..sws.....
.scs......
.cc.......
c........."""
ICONS["mask"] = """
..........
..........
kkkkkkkkkk
kkkkkkkkkk
kwwkkkkwwk
kwkwkkwkwk
kkkkkkkkkk
.kkk..kkk.
..........
.........."""
ICONS["redo"] = "\n".join(line[::-1] for line in ICONS["undo"].split("\n"))
ICONS["right"] = "\n".join(line[::-1] for line in ICONS["left"].split("\n"))

ORDER = ["leave", "settings", "undo", "redo", "judge", "begin", "test", "brush", "rectangle",
         "fill", "select", "copy", "cut", "paste", "clear", "eraser", "ground", "platforms", "enemies", "traps",
         "surprises", "items", "course", "areas",
         "name", "world", "length", "scroll", "crescent", "ok", "none", "slow", "normal", "fast",
         "half", "full", "new", "import", "share", "back",
         "shop", "trophy", "stats", "quit", "restart", "home",
         "keyboard", "pad", "speaker", "language", "skull", "fullscreen", "vsync", "fps", "music",
         "bell", "left", "right", "jump", "pound", "fire", "door", "pause",
         "easy", "medium", "hard", "hats", "coats", "boots", "scarves", "furs", "pets", "legend",
         "coin", "gift", "height", "eat", "flip", "blocks", "dots",
         "pipe", "sea", "lock", "unlock", "save", "pipette", "mask"]

def color(name):
    return tuple(int(COLORS[name][i:i + 2], 16) for i in (0, 2, 4)) + (255,)

def draw(name):
    lines = ICONS[name].strip().split("\n")
    assert len(lines) == 10 and all(len(line) == 10 for line in lines), name
    img = Image.new("RGBA", (12, 12))
    full = {(x + 1, y + 1): c for y, line in enumerate(lines) for x, c in enumerate(line) if c != "."}
    for x, y in full:  # le contour d'abord
        for near in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)):
            img.putpixel(near, color("k"))
    for place, c in full.items():
        img.putpixel(place, color(c))
    return img

if __name__ == "__main__":
    # Un pixel transparent autour de chaque image.
    sheet = Image.new("RGBA", (14 * len(ORDER), 14))
    for index, name in enumerate(ORDER):
        sheet.paste(draw(name), (14 * index + 1, 1))
    sheet.save("assets/ui/editor_icons.png")
