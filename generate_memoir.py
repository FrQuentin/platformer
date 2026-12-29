"""Dessine le carnet de souvenirs de Kitsu (pip install pillow), avec les
personnages et les decors du jeu : a relancer s'ils changent (voir
src/memoir.rs).
- assets/memoir/NOM.png : une photo collee par page, ses 6 images l'une sous
  l'autre ; blank.png et sealed.png : les pages pas encore ecrites. Les pages
  qui changent (NOM_0, NOM_1...) ont une photo par version ;
- assets/ui/memoir_*.png : la couverture, sur laquelle il est pose, le livre
  ouvert, la page qui tourne, et les petites marques de chaque page.
Avec des noms (portrait_0 king...), seulement ces photos-la."""
import math, os, random, sys
from multiprocessing import Pool
from PIL import Image, ImageDraw
import generate_journal
from generate_bosses import FIRST as BOSS_FIRST, outlined, relief
from generate_hero import FIRST
from generate_results import CREAM, GOLD, INK, RED, WHITE, strip
from generate_story import (
    BLUES, CAPTAIN, G, GREEN, GREEN_LEAF, H, IDLE, JELLY, KURO, NAVY, BLUE_LEAF, QUEEN, RUN, SCARAB, SIT, SLEEP, W, WIN,
    backdrop, big, blades, boss, day, fire, fireflies, flip, flowers, galleon, globe, glow, guardian, hero, king, kuro, load,
    night, paste, pulse, put, rays, sea, shadow, shine, shrine, soil, sparks, stars, temple, temple_night, tint)

OUT = "assets/memoir"
FRAMES = 6
# Ce que la photo montre de la scene, et la photo avec son bord.
LEFT, TOP, WIDE, HIGH = 105, 78, 220, 132
PHOTO = (232, 140)
MID = LEFT + WIDE // 2

def foe(row, kind, i=0):
    """Un ennemi de foes.png : les mondes en lignes, quinze images par espece."""
    x = (kind * 15 + i) * 26
    return load("foes").crop((x + 1, row * 26 + 1, x + 25, row * 26 + 25))

def cut(name, x, y, w, h):
    """Une image d'une planche dont les cases ont un pixel de marge."""
    return load(name).crop((x * (w + 2) + 1, y * (h + 2) + 1, x * (w + 2) + 1 + w, y * (h + 2) + 1 + h))

def pose(name, i=0):
    return hero(FIRST[name] + i)

def world(name, left=60, orb=None):
    return backdrop(f"{name}_sky", [f"{name}_far", f"{name}_mid", f"{name}_near"], left, 34, orb and (f"{name}_orb",) + orb)

def idle(t):
    return hero(IDLE + int(t * 4) % 4)

def win(t):
    return hero(WIN + int(t * 4) % 4)

def stand(img, sprite, x, zoom=2, y=G):
    shadow(img, x, y, sprite.width * zoom * 0.36)
    paste(img, sprite, x, y + 1, zoom)

# --- Les quinze mondes. t va de 0 a 1, et revient au debut sans a-coup. ---

def page_meadow(t):
    """Il bombe le torse devant deux gelees."""
    img = day(60, (290, 104, 1))
    soil(img, "meadow")
    flowers(img)
    stand(img, win(t), 170, 3)
    for k, x in enumerate((246, 288)):
        stand(img, foe(0, 0, (int(t * 6) + 3 * k) % 6), x, 2)
    blades(img, GREEN, GREEN_LEAF, t)
    return img

def page_hills(t):
    img = day(6, (150, 104, 1))
    soil(img, "meadow")
    flowers(img, 7)
    stand(img, hero(RUN + int(t * 6) % 6), 160, 3)
    stand(img, foe(0, 1, int(t * 6)), 262, 2)
    stand(img, foe(0, 1, (int(t * 6) + 3) % 6), 304, 2)
    return img

def page_cave(t):
    img = backdrop("cave_wall", ["cave_far", "cave_mid", "cave_glow", "cave_near"], 60, 34)
    soil(img, "cave")
    img = tint(img, (120, 40, 20), 0.08)
    stand(img, flip(load("golem").crop((10 * 42, 0, 11 * 42, 50))), 278, 2)
    # Sa pierre passe par-dessus Kitsu.
    a = math.pi * t
    rock = cut("boulder", int(t * 6) % 7, 0, 18, 18).rotate(-360 * t)
    paste(img, rock, 250 - 140 * t, 128 - 34 * math.sin(a), 2)
    stand(img, pose("boule"), 156, 2)
    rng, d = random.Random(4), ImageDraw.Draw(img)
    for _ in range(40):
        x, late = rng.randrange(W), rng.random()
        up = (t + late) % 1
        d.point((x, G - 90 * up), (255, 220, 100, 255) if up < 0.5 else (255, 120, 40, 255))
    return img

def page_desert(t):
    img = world("desert", 60, (300, 106, 1))
    soil(img, "desert")
    stand(img, boss(SCARAB, BOSS_FIRST["sonne"] + int(t * 4) % 4), 262, 2)
    stand(img, win(t), 164, 3)
    paste(img, load("cactus").crop((0, 0, 26, 34)), 122, G + 1, 1)
    d, rng = ImageDraw.Draw(img), random.Random(3)
    for _ in range(30):  # le sable vole
        x, y = (rng.randrange(W) + round(t * W)) % W, rng.randrange(TOP, G)
        d.line((x, y, x + 3, y), (255, 232, 170, 255))
    return img

def page_ice(t):
    img = world("ice", 60, (150, 104, 1))
    soil(img, "ice")
    stand(img, pose("assis", int(t * 2)), 168, 3)
    stand(img, foe(3, 4, int(t * 6)), 256, 2)
    stand(img, foe(3, 2, int(t * 6) % 3), 300, 2)
    d, rng = ImageDraw.Draw(img), random.Random(2)
    for _ in range(80):
        x, late = rng.randrange(W), rng.random()
        down = (t + late) % 1
        d.point((round(x + 6 * math.sin(6 * down)), TOP + round(130 * down)), WHITE)
    return img

def page_haunted(t):
    img = world("haunted", 60, (276, 112, 1))
    soil(img, "haunted")
    img = tint(img, (14, 10, 40), 0.42)
    # Un grand cerf, dans le fond.
    deer = load("night").crop((int(t * 6) * 34 + 1, 69, int(t * 6) * 34 + 35, 102))
    paste(img, deer, 292, G + 1, 2)
    for k, (x, y) in enumerate(((136, 128), (240, 112))):
        ghost = cut("drifters", (int(t * 6) + 2 * k) % 6, 0, 24, 24)
        faded = ghost.copy()
        faded.putalpha(ghost.getchannel("A").point(lambda a: a * 3 // 5))
        paste(img, faded, x, y + pulse(t + k / 2, 3) + 12, 1)
    lamp = load("night_lights").crop((102, 0, 136, 34))
    shine(img, 214, 164, 58, t, (255, 196, 96), 26)
    paste(img, lamp, 218, G + 1, 1)
    stand(img, pose("regard", int(t * 2)), 178, 3)
    fireflies(img, t, (190, 140, 255), 18)
    return img

def cloud(img, x, y, count=1):
    puff = load("cloud").crop((1, 1, 71, 25))
    for k in range(count):
        put(img, puff, x + 60 * k, y)

def page_clouds(t):
    img = world("clouds", 60, (146, 104, 1))
    for k in range(9):  # une mer de nuages
        cloud(img, 80 + 34 * k, 176 + 5 * (k % 2) + pulse(t + k / 9, 1))
    ImageDraw.Draw(img).rectangle((0, 196, W, H), (238, 244, 255, 255))
    bob = pulse(t, 2)
    queen = boss(QUEEN, int(t * 6))
    paste(img, queen, 268, 176 + pulse(t + 0.3, 3), 2)
    for k, (x, y) in enumerate(((216, 104), (306, 98), (226, 138))):  # ses petites
        paste(img, foe(5, 5, (int(t * 6) + k) % 6), x + pulse(t + k / 3, 3), y + 12, 1)
    cloud(img, 122, 180 + bob, 1)
    cloud(img, 142, 184 + bob, 1)
    paste(img, win(t), 164, 187 + bob, 3)
    return img

def page_factory(t):
    img = backdrop("factory_sky", ["factory_far", "factory_mid", "factory_glow", "factory_near"], 60, 34)
    soil(img, "factory")
    down = [0, 10, 34, 34, 22, 10][int(t * 6)]
    press = load("crusher").crop((1, 1, 33, 33))
    rod = load("crusher").crop((216, 0, 226, 34))
    for x, low in ((262, down), (312, 34 - down)):
        for y in range(0, 90 + low, 32):
            put(img, rod, x - 5, 40 + y - 32 + low % 32 - 10)
        paste(img, press, x, 146 + low + 8, 2)
    stand(img, pose("touche", 0) if down == 34 else idle(t), 166, 3)
    d = ImageDraw.Draw(img)
    for k in range(5):  # des etincelles sous la presse
        if down == 34:
            d.line((240 + 10 * k, G - 2, 236 + 12 * k, G - 8 - k % 2 * 4), (255, 230, 120, 255))
    return img

def page_space(t):
    img = world("space", 60)
    stars(img, t, 90, 180)
    earth = big(load("background/space_orb"), 1)
    put(img, earth, 226, 80)
    soil(img, "space")
    lift = 8 * abs(math.sin(math.pi * t))
    shadow(img, 166, G, 24 - lift)
    paste(img, pose("sommet", int(t * 2)), 166, G - 12 - lift, 3)
    rover = load("rover").crop((int(t * 6) * 30, 0, int(t * 6) * 30 + 30, 42))
    stand(img, rover, 286, 1)
    stand(img, foe(7, 0, int(t * 6)), 246, 1)
    return img

def page_candy(t):
    img = world("candy", 60, (150, 104, 1))
    soil(img, "candy")
    squash = pulse(t, 2)
    stand(img, boss(JELLY, int(t * 6)), 262, 2, G + round(squash / 2))
    stand(img, pose("victoire", int(t * 4) % 4), 164, 3)
    d, rng = ImageDraw.Draw(img), random.Random(6)
    for _ in range(26):
        x, late = rng.randrange(W), rng.random()
        down = (t + late) % 1
        color = rng.choice(((255, 120, 170), (255, 230, 120), (130, 220, 255), (190, 150, 255)))
        d.rectangle((x, TOP + 120 * down, x + 1, TOP + 120 * down + 1), color + (255,))
    return img

def bubbles(img, t, count=26, seed=3):
    rng, d = random.Random(seed), ImageDraw.Draw(img)
    for _ in range(count):
        x, late, r = rng.randrange(W), rng.random(), rng.choice((1, 1, 2))
        y = H - 170 * ((t + late) % 1)
        d.ellipse((x - r, y - r, x + r, y + r), None, (190, 235, 255, 255))

def page_ocean(t):
    img = world("ocean", 60)
    soil(img, "ocean")
    beast = load("kraken").crop((int(t * 6) * 98 + 1, 1, int(t * 6) * 98 + 97, 97))
    dark = tint(beast, (16, 40, 96), 0.5)
    dark.putalpha(beast.getchannel("A"))
    paste(img, dark, 274, 186 + pulse(t, 3), 1)
    for k, (x, y) in enumerate(((126, 116), (214, 104), (226, 172))):
        paste(img, cut("drifters", (int(t * 6) + k) % 6, 1, 24, 24), x, y + pulse(t + k / 3, 3) + 12, 1)
    paste(img, pose("nage", int(t * 4) % 4), 170, 172 + pulse(t, 3), 3)
    bubbles(img, t)
    return img

def page_neon(t):
    img = backdrop("neon_sky", ["neon_far", "neon_mid", "neon_glow", "neon_near"], 60, 34)
    soil(img, "neon")
    beat = int(t * 6) % 2
    for x, row, color in ((126, 5, (255, 140, 40)), (300, 7, (70, 160, 255))):  # les deux portails
        portal = load("objects").crop(((row) * 18 + 1, 1, row * 18 + 17, 17))
        glow(img, x, G - 18, 26 + 2 * beat, 46, color)
        paste(img, portal, x, G - 2, 2)
    d = ImageDraw.Draw(img)
    for k in range(16):  # la musique
        high = 6 + 22 * abs(math.sin(k * 1.7 + 2 * math.pi * t))
        d.rectangle((150 + 9 * k, 116 - high, 155 + 9 * k, 116), ((255, 70, 200) if k % 2 else (60, 230, 240)) + (255,))
    stand(img, win(t), 200, 3)
    stand(img, foe(10, 2, int(t * 6) % 3), 256, 2)
    return img

def page_castle(t):
    """Kuro est a genoux, et Kitsu s'approche."""
    img = backdrop("castle_sky", ["castle_far", "castle_mid", "castle_glow", "castle_near"], 60, 34)
    soil(img, "castle")
    stand(img, kuro(BOSS_FIRST["touche"], True).crop((0, 0, 48, 42)), 262, 2)
    stand(img, idle(t), 172, 3)
    d = ImageDraw.Draw(img)
    go = t * t
    d.ellipse((243, 148 + 36 * go, 245, 152 + 36 * go), BLUES[2] + (255,))
    rng = random.Random(12)
    for _ in range(26):
        x, late = rng.randrange(W), rng.random()
        up = (t + late) % 1
        d.point((x, G - 110 * up), (255, 200, 90, 255) if up < 0.4 else (220, 90, 60, 255))
    return img

def page_island(t):
    """La baleine l'envoie en l'air."""
    img = world("island", 60, (146, 104, 1))
    lift = pulse(t, 3)
    for k in range(5):
        d = ImageDraw.Draw(img)
        x = 214 + (k - 2) * 3
        d.line((x, 166 + lift, x + (k - 2) * 2, 138 + lift + abs(k - 2) * 4), (200, 236, 255, 255), 3)
    paste(img, pose("victoire", int(t * 4) % 4), 214, 140 + lift, 2)
    whale = load("whale").crop((int(t * 4) * 58, 0, int(t * 4) * 58 + 58, 28))
    paste(img, whale, 218, 196 + pulse(t + 0.2, 1.5), 2)
    sea(img, 184, t, (30, 110, 170), (190, 240, 255))
    palm = load("palm").crop((int(t * 6) * 62, 0, int(t * 6) * 62 + 62, 82))
    paste(img, palm, 306, 196, 1)
    return img

def page_pirate(t):
    """Ils ramenent la Flamme, tous les deux."""
    img = backdrop("pirate_sky", [], 0, 0, ("pirate_orb", 268, 134, 1))
    ship = galleon(t)
    small = ship.resize((62, 62), Image.NEAREST).rotate(-22, Image.NEAREST)
    put(img, small, 118, 100 + pulse(t, 2))
    sea(img, 156, t)
    soil(img, "island")
    stand(img, flip(kuro(int(t * 2) * 2, True)), 268, 2)
    stand(img, idle(t), 160, 3)
    shine(img, 212, 168, 40, t)
    fire(img, 212, G, 40, t)
    sparks(img, 212, 160, 24, 70, t, 20)
    return img

# --- Les pages secretes. ---

def page_den(t):
    """La taniere de Kuro : il s'assoit devant la vieille echarpe."""
    img = Image.new("RGBA", (W, H))
    wall = load("den/back")
    for x in range(0, W, 32):
        for y in range(0, H, 32):
            img.alpha_composite(wall, (x, y)) if x + 32 <= W and y + 32 <= H else put(img, wall, x, y)
    put(img, load("den/mural"), 156, 96)
    paste(img, load("den/scarf"), 300, 138, 1)
    soil(img, "desert")
    for k, x in enumerate((126, 288)):
        glow(img, x, 158, 34 + pulse(t + k / 2, 1.5), 34, (170, 90, 255))
        candle = load("den/candle").crop(((int(t * 6) + k) % 4 * 24, 0, (int(t * 6) + k) % 4 * 24 + 24, 32))
        paste(img, candle, x, G + 1, 1)
    stand(img, pose("assis", int(t * 2)), 218, 2)
    return img

def page_little(t):
    """Les cinq niveaux caches, comme des bulles au-dessus d'un tuyau."""
    img = day(120, (300, 100, 1))
    soil(img, "meadow")
    pipe = load("pipes")
    for part in (0, 1):
        for row, y in ((0, G - 32), (1, G - 16)):
            look = pipe.crop((18 * (part + 2 * row) + 1, 1, 18 * (part + 2 * row) + 17, 17))
            put(img, look, 199 + 16 * part, y)
    paste(img, pose("assis", int(t * 2)), 215, G - 30, 2)
    for k, n in enumerate((2, 4, 5, 7, 9)):
        x, y = 135 + 40 * k, 116 - 14 * math.sin(math.pi * k / 4) + pulse(t + k / 5, 2)
        glow(img, x, y, 17, 60, (255, 240, 170))
        paste(img, globe(n), x, y + 13)
    flowers(img, 9)
    return img

def page_tanuki(t):
    """Les six tanukis dorment en tas, et Kitsu dessus."""
    img = night(t, 60, 0.3)
    soil(img, "meadow")
    img = tint(img, (20, 20, 62), 0.16)
    def one(row, i):
        return load("tanuki").crop((50 * i + 1, 48 * row + 1, 50 * i + 49, 48 * row + 47))
    puff = int(t * 6) // 3
    for row, x, y in ((3, 160, 0), (4, 262, 0), (0, 211, 0), (1, 186, -26), (5, 238, -26), (2, 211, -52)):
        look = one(row, 13 + (puff + row) % 2)
        look = look.crop(look.getbbox())
        paste(img, look, x, G + 1 + y, 1)
    paste(img, pose("sieste", int(t * 2)), 212, G - 80, 1)
    fireflies(img, t, (255, 226, 130), 22)
    return img

def page_king(t):
    img = temple_night(t)
    img = tint(img, (92, 58, 18), 0.26)
    rays(img, 262, 130, t, (255, 214, 110), 44, 16)
    soil(img, "meadow")
    shine(img, 262, 134, 66, t, (255, 214, 110), 28)
    paste(img, king(int(t * 2)), 262, G - 2 + pulse(t, 2), 2)
    d, rng = ImageDraw.Draw(img), random.Random(7)
    medal = load("medal")
    for k in range(9):  # un tas de pieces
        x = 118 + 12 * k + rng.randrange(-3, 4)
        paste(img, medal.crop((1, 1, 25, 25)).resize((16, 16), Image.NEAREST), x, G + 3 - (8 if k % 2 else 0), 1)
    paste(img, win(t), 160, G - 8, 2)
    fireflies(img, t, (255, 214, 110), 24)
    return img

def page_guardian(t):
    img = temple_night(t)
    temple(img, 215, G, t)
    soil(img, "castle")
    shine(img, 180, 160, 52, t, (255, 214, 110), 26)
    stand(img, guardian(IDLE + int(t * 4) % 4), 180, 2)
    stand(img, kuro(int(t * 2) * 2, True), 262, 2)
    fireflies(img, t, (255, 214, 110), 20)
    return img

# --- Les pages qui changent : une photo par version. ---

def heart(img, x, y, zoom=1):
    paste(img, load("ui/heart_full").resize((12, 12), Image.NEAREST), x, y, zoom)

def page_portrait_0(t):
    """Un peu des deux : une gelee l'aime bien, un herisson s'en mefie."""
    img = day(30, (290, 104, 1))
    soil(img, "meadow")
    flowers(img, 5)
    stand(img, flip(foe(0, 0, int(t * 6))), 152, 2)
    heart(img, 152, 146 - pulse(t, 3))
    stand(img, idle(t), 215, 3)
    stand(img, foe(0, 1, int(t * 6)), 284, 2)
    blades(img, GREEN, GREEN_LEAF, t)
    return img

def page_portrait_1(t):
    """Il est assis au milieu des monstres, tous amis."""
    img = day(60, (150, 104, 1))
    soil(img, "meadow")
    flowers(img, 9)
    d = ImageDraw.Draw(img)
    for k, (x, kind, left) in enumerate(((136, 1, True), (170, 0, True), (264, 0, False), (300, 2, False))):
        one = foe(0, kind, int(t * 6 + k) % 6 if kind < 2 else 0)
        stand(img, flip(one) if left else one, x, 2, G + 2 * (k % 2))
        up = (t + k / 4) % 1
        if up < 0.75:
            heart(img, x + 4 * math.sin(6 * up), 158 - 34 * up)
    stand(img, pose("assis", int(t * 2)), 215, 3)
    blades(img, GREEN, GREEN_LEAF, t)
    return img

def page_portrait_2(t):
    """Il fonce, et les monstres s'envolent."""
    img = world("desert", 60, (290, 106, 1))
    soil(img, "desert")
    d = ImageDraw.Draw(img)
    for k in range(9):  # le vent de sa course
        x, y = 100 + (k * 53 - round(t * W)) % W % 150, 132 + 7 * k % 58
        d.line((x, y, x + 16, y), (255, 246, 214, 255))
    for k, (x, y, kind, spin) in enumerate(((246, 132, 0, 40), (276, 158, 1, 200), (296, 122, 0, 300))):
        one = big(foe(1, kind, 0), 2).rotate(spin - 360 * t, Image.NEAREST)
        put(img, one, x - 24, y - 24 + pulse(t + k / 3, 3))
        for a in range(3):
            at = 2 * math.pi * (t + a / 3)
            sx, sy = x + 26 * math.cos(at), y + 10 * math.sin(at) - 14
            d.rectangle((sx - 1, sy - 1, sx + 1, sy + 1), (255, 232, 110, 255), INK)
    for k in range(6):  # la poussiere
        up = (t + k / 6) % 1
        r = 3 + 5 * up
        x, y = 168 - 46 * up - 3 * k, G - 3 - 9 * up
        d.ellipse((x - r, y - r, x + r, y + r), (246, 222, 168, 255), (206, 164, 104, 255))
    stand(img, pose("dash", int(t * 6) % 2), 196 + pulse(t, 2), 3)
    return img

def treasure(img, count, t):
    """Ses grosses pieces, en tas."""
    medal = load("medal").crop((1, 1, 25, 25))
    rng, spots = random.Random(5), []
    row, wide = 0, max(3, round(math.sqrt(2 * count)) + 1)
    while len(spots) < count:
        spots += [(270 + 12 * (i - (wide - 1) / 2) + rng.randrange(-2, 3), G + 4 - 9 * row) for i in range(wide)]
        row, wide = row + 1, max(1, wide - 1)
    for x, y in spots[:count]:
        paste(img, medal, x, y, 1)
    d = ImageDraw.Draw(img)
    for k in range(4):  # ca brille
        x, y = spots[(k * 5) % count]
        long = 4 * math.sin(math.pi * ((t + k / 4) % 1))
        d.line((x - long, y - 14, x + long, y - 14), WHITE)
        d.line((x, y - 14 - long, x, y - 14 + long), WHITE)

def page_exploits_0(t):
    """Son premier petit tas, devant l'autel."""
    img = temple_night(t)
    soil(img, "meadow")
    shine(img, 278, 176, 30, t, (255, 214, 110), 22)
    treasure(img, 3, t)
    stand(img, idle(t), 190, 3)
    fireflies(img, t, (255, 214, 110), 14)
    return img

def page_exploits_1(t):
    img = temple_night(t)
    soil(img, "meadow")
    shine(img, 278, 164, 50, t, (255, 214, 110), 26)
    treasure(img, 15, t)
    stand(img, win(t), 180, 3)
    fireflies(img, t, (255, 214, 110), 20)
    return img

def page_exploits_2(t):
    """La coupe en haut du tas, et des etoiles partout."""
    img = temple_night(t)
    img = tint(img, (92, 58, 18), 0.26)
    rays(img, 272, 122, t, (255, 214, 110), 44, 16)
    soil(img, "meadow")
    shine(img, 272, 132, 70, t, (255, 214, 110), 30)
    treasure(img, 24, t)
    cup = load("ui/trophy")
    paste(img, cup.resize((48, 48), Image.NEAREST), 270, G - 36, 1)
    stand(img, win(t), 172, 3)
    d, rng = ImageDraw.Draw(img), random.Random(4)
    for _ in range(46):  # des confettis
        x, late, color = rng.randrange(LEFT, LEFT + WIDE), rng.random(), rng.choice((GOLD, RED, WHITE, (90, 190, 220, 255)))
        y = TOP + 116 * ((t + late) % 1)
        d.rectangle((x, y, x + 2, y + 1), color)
    return img

PAGES = {name[5:]: draw for name, draw in list(globals().items()) if name.startswith("page_")}

def tape(d, x, y):
    for k in range(9):
        jag = k % 2
        d.line((x + jag, y + k, x + 34 - jag, y + k), (240, 214, 120, 255) if k % 4 else (250, 230, 156, 255))

def photo(picture, tapes=True):
    """Un tirage au bord blanc, tenu par deux bouts de ruban."""
    img = Image.new("RGBA", PHOTO)
    d = ImageDraw.Draw(img)
    d.rectangle((2, 3, 231, 139), (150, 116, 90, 90))  # son ombre
    d.rectangle((0, 1, 229, 137), (252, 246, 230, 255), (176, 146, 116, 255))
    img.paste(picture.convert("RGBA").resize((222, 131)) if picture.size != (WIDE, HIGH) else picture, (5, 4))
    d.rectangle((4, 3, 225, 136), None, (120, 90, 80, 255))
    if tapes:
        tape(d, 3, 0)
        tape(d, 191, 0)
    return img

def draw_page(name):
    sheet = Image.new("RGBA", (PHOTO[0], PHOTO[1] * FRAMES))
    for i in range(FRAMES):
        scene = PAGES[name](i / FRAMES).crop((LEFT, TOP, LEFT + WIDE, TOP + HIGH)).convert("RGBA")
        sheet.paste(photo(scene), (0, i * PHOTO[1]))
    sheet.quantize(255).convert("RGBA").save(f"{OUT}/{name}.png", optimize=True)

def dashed(d, box, color):
    x0, y0, x1, y1 = box
    for x in range(x0, x1, 8):
        d.line((x, y0, min(x + 4, x1), y0), color)
        d.line((x, y1, min(x + 4, x1), y1), color)
    for y in range(y0, y1, 8):
        d.line((x0, y, x0, min(y + 4, y1)), color)
        d.line((x1, y, x1, min(y + 4, y1)), color)

def blank():
    """La place de la photo est deja tracee, avec une patte au crayon."""
    img = Image.new("RGBA", PHOTO)
    d = ImageDraw.Draw(img)
    pencil = (178, 148, 118, 255)
    dashed(d, (5, 4, 225, 136), pencil)
    d.ellipse((98, 68, 132, 98), None, pencil, 2)
    for x, y in ((84, 54), (99, 40), (117, 40), (132, 54)):
        d.ellipse((x, y, x + 13, y + 18), None, pencil, 2)
    return img

def sealed():
    """Deux pages collees : un ruban et un cachet de cire."""
    img = Image.new("RGBA", PHOTO)
    d = ImageDraw.Draw(img)
    d.rectangle((5, 4, 225, 136), (214, 186, 146, 255), (150, 112, 84, 255))
    for k in range(5):
        d.line((8 + k * 3, 8 + k * 2, 222 - k * 3, 8 + k * 2), (200, 170, 130, 255))
    for x0, y0, x1, y1 in ((5, 66, 225, 74), (111, 4, 119, 136)):
        d.rectangle((x0, y0, x1, y1), (104, 62, 150, 255), (62, 36, 96, 255))
    seal = Image.new("RGBA", (46, 46))
    s = ImageDraw.Draw(seal)
    s.ellipse((3, 3, 42, 42), (150, 76, 214, 255))
    for a in range(0, 360, 40):
        x, y = 22 + 19 * math.cos(math.radians(a)), 22 + 19 * math.sin(math.radians(a))
        s.ellipse((x - 5, y - 5, x + 5, y + 5), (150, 76, 214, 255))
    seal = outlined(relief(seal))
    s = ImageDraw.Draw(seal)
    s.ellipse((11, 11, 34, 34), None, (92, 40, 150, 255))
    for box in ((19, 16, 26, 17), (18, 17, 19, 19), (26, 17, 27, 21), (23, 21, 25, 22), (22, 22, 23, 25), (22, 28, 23, 29)):
        s.rectangle(box, (244, 226, 255, 255))
    img.alpha_composite(seal, (92, 47))
    return img

# --- Le livre. ---

BLUE = (52, 104, 150, 255)

def cover():
    """La couverture bleue, avec une patte, et son echarpe en marque-page."""
    w, h = 140, 119
    img = Image.new("RGBA", (w, h))
    d = ImageDraw.Draw(img)
    d.rounded_rectangle((1, 1, w - 3, h - 2), 4, BLUE)
    img = outlined(relief(img))
    d = ImageDraw.Draw(img)
    d.rectangle((3, 3, 12, h - 4), (36, 76, 118, 255))
    d.line((13, 3, 13, h - 4), (28, 58, 96, 255))
    d.rounded_rectangle((18, 6, w - 8, h - 7), 3, None, GOLD)
    for x, y in ((w - 12, 2), (w - 12, h - 12)):
        d.rectangle((x, y, x + 9, y + 9), GOLD, (170, 104, 30, 255))
    # Une etiquette de papier, avec une patte orange.
    d.rounded_rectangle((44, 26, 112, 90), 4, (246, 230, 196, 255), INK)
    orange = (236, 124, 44, 255)
    d.ellipse((66, 54, 90, 77), orange, INK)
    for x, y in ((55, 44), (66, 35), (80, 35), (91, 44)):
        d.ellipse((x, y, x + 10, y + 14), orange, INK)
    d.line((54, 84, 102, 84), (170, 130, 100, 255))
    return img

def book():
    generate_journal.LEATHER = BLUE
    img = generate_journal.journal()
    d = ImageDraw.Draw(img)
    d.polygon([(152, 111), (160, 111), (160, 118), (156, 115), (152, 118)], (50, 170, 178, 255), INK)
    return img

TURNS = 8
RISE = 14

def leaves():
    """La page qui tourne, vue de dessus : elle se courbe en se levant."""
    frames = []
    for k in range(TURNS):
        angle = math.pi * (k + 0.6) / (TURNS + 0.2)
        img = Image.new("RGBA", (280, 119 + RISE))
        d = ImageDraw.Draw(img)
        x, z, spots = 140.0, 0.0, []
        for u in range(0, 133):
            spots.append((x, z, u))
            # Le bord libre traine derriere le reste.
            bend = angle - 0.85 * math.sin(angle) * (u / 132 - 0.35)
            x, z, last = x + math.cos(bend), z + math.sin(bend), bend
        low = lambda z: 0.1 * z
        for (x0, z0, u), (x1, z1, _) in zip(spots, spots[1:]):
            slope = (x1 - x0)
            light = 0.70 + 0.30 * abs(slope)
            if slope < 0:
                light -= 0.05
            top, bottom = RISE + 4 - low(z0), RISE + 110 + low(z0) * 0.5
            color = tuple(round(c * light) for c in (246, 230, 196)) + (255,)
            a, b = sorted((round(x0), round(x1)))
            d.rectangle((a, round(top), b, round(bottom)), color)
            if 12 < u < 122:  # les lignes ecrites, au dos
                for row in range(9):
                    y = top + (bottom - top) * (0.14 + 0.085 * row)
                    if (u + row * 7) % 13 > 2 and not (row % 4 == 3 and u > 70):
                        d.point((a, round(y)), tuple(round(c * light) for c in (206, 182, 150)) + (255,))
            for y in (top, bottom):
                d.line((a, round(y), b, round(y)), (150, 112, 84, 255))
        x, z, _ = spots[-1]
        d.line((round(x), round(RISE + 4 - low(z)), round(x), round(RISE + 110 + low(z) * 0.5)), (120, 84, 66, 255))
        frames.append(img)
    return frames

def camp():
    """Une couverture a carreaux posee dans l'herbe, la nuit, pres du feu."""
    rng = random.Random(8)
    w, h = 640, 180
    img = Image.new("RGBA", (w, h), (30, 52, 62, 255))
    d = ImageDraw.Draw(img)
    for _ in range(2600):  # l'herbe
        x, y = rng.randrange(w), rng.randrange(h)
        color = rng.choice(((24, 42, 56), (40, 72, 72), (36, 62, 66), (52, 90, 78)))
        d.line((x, y, x + rng.choice((-1, 0, 1)), y - rng.randrange(2, 5)), color + (255,))
    x0, x1, y0, y1 = 118, 522, 22, 176
    d.rectangle((x0 + 3, y0 + 4, x1 + 3, y1 + 4), (14, 24, 36, 255))
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            a, b = (x - x0) // 14 % 2, (y - y0) // 14 % 2
            color = [(150, 52, 62), (188, 78, 76), (188, 78, 76), (226, 176, 150)][a + 2 * b if a == b else 1]
            if (x + y) % 4 == 0:
                color = tuple(round(c * 0.9) for c in color)
            img.putpixel((x, y), color + (255,))
    for x in range(x0, x1, 4):  # les franges
        d.line((x, y0 - 4, x, y0), (226, 176, 150, 255))
        d.line((x, y1, x, y1 + 4), (226, 176, 150, 255))
    for x, y, color in ((146, 40, (214, 120, 50)), (500, 150, (200, 90, 50)), (560, 60, (214, 150, 60)), (76, 120, (200, 90, 50)),
                        (590, 130, (180, 80, 60)), (40, 50, (214, 150, 60))):  # des feuilles mortes
        d.polygon([(x - 5, y), (x, y - 4), (x + 6, y), (x, y + 4)], color + (255,), INK)
        d.line((x - 7, y, x + 5, y), INK)
    # Le feu est a gauche.
    pixels = img.load()
    for y in range(h):
        for x in range(w):
            near = max(0, 1 - math.hypot(x - 150, (y - 100) * 1.1) / 330)
            step = math.floor(near * 6 + (0.5 if (x + y) % 2 else 0)) / 6
            r, g, b, _ = pixels[x, y]
            mix = lambda c, to, part: round(c + (to - c) * part)
            r, g, b = (mix(c, to, 0.52 * (1 - step)) for c, to in zip((r, g, b), (18, 20, 52)))
            pixels[x, y] = tuple(mix(c, to, 0.2 * step) for c, to in zip((r, g, b), (255, 170, 80))) + (255,)
    return img

def marks():
    """Une page par marque : blanche, lue, nouvelle, collee, secrete, et
    secrete nouvelle."""
    out = []
    for kind in range(6):
        img = Image.new("RGBA", (11, 13))
        d = ImageDraw.Draw(img)
        if kind == 3:
            d.rectangle((1, 1, 8, 11), (104, 62, 150, 255), INK)
            d.rectangle((4, 5, 5, 7), (214, 160, 255, 255))
        else:
            paper = {0: (150, 132, 130, 255), 4: (214, 186, 255, 255), 5: (214, 186, 255, 255)}.get(kind, CREAM)
            d.rectangle((1, 1, 8, 11), paper, INK)
            if kind:
                ink = (120, 60, 190, 255) if kind > 3 else (236, 124, 44, 255)
                d.rectangle((3, 3, 6, 5), ink)
                for y in (7, 9):
                    d.line((3, y, 6, y), (150, 112, 84, 255))
        if kind in (2, 5):
            d.ellipse((6, 0, 10, 4), RED, INK)
        out.append(img)
    return out

DOODLE = (44, 36)

def doodles():
    """Les gribouillages de Kitsu, dans l'ordre de Art (memoir/pages.rs). Deux
    images chacun, tracees deux fois : le trait tremble. Le bord creme les
    garde lisibles sur les photos."""
    red, blue, ink, orange, gold = (206, 48, 56), (34, 96, 168), (74, 46, 44), (226, 108, 30), (226, 160, 24)
    violet = (120, 60, 180)

    def ring(x, y, rx, ry, start=0, turn=380):
        """Un rond fait a la patte : il ne se referme pas bien."""
        return [(x + rx * math.cos(math.radians(a)) * (1 + (a - start) / 4000), y + ry * math.sin(math.radians(a)))
                for a in range(start, start + turn, 24)]

    def fox(x, color, tail):
        """Un renard en baton."""
        return [(color, ring(x, 13, 6, 5)), (color, [(x - 6, 11), (x - 6, 3), (x - 2, 8)]), (color, [(x + 2, 8), (x + 6, 3), (x + 6, 11)]),
                (color, [(x, 18), (x, 27)]), (color, [(x - 4, 33), (x, 27), (x + 4, 33)]), (color, [(x - 6, 21), (x, 22), (x + 6, 20)]),
                (color, [(x, 27), (x + tail * 6, 25), (x + tail * 8, 20)]), (ink, [(x - 2, 12), (x - 2, 13)]), (ink, [(x + 2, 12), (x + 2, 13)])]

    art = [
        # Arrow
        [(red, [(6, 6), (16, 5), (27, 10), (33, 19), (35, 29)]), (red, [(28, 24), (35, 30), (40, 22)])],
        # Crown
        [(gold, [(7, 27), (5, 11), (14, 19), (21, 7), (29, 19), (38, 10), (36, 28), (7, 27)]), (red, ring(21, 23, 2, 2))],
        # Sweat
        [(blue, [(14, 7), (9, 17), (12, 22), (17, 20), (17, 14), (14, 7)]), (blue, [(29, 13), (25, 23), (28, 27), (32, 25), (32, 20), (29, 13)])],
        # Heart
        [(red, [(22, 30), (8, 18), (8, 9), (15, 6), (22, 13), (28, 6), (36, 9), (35, 18), (21, 31)])],
        # Snowman
        [(blue, ring(21, 25, 9, 7)), (blue, ring(22, 12, 6, 5, 40)), (ink, [(20, 11), (20, 12)]), (ink, [(24, 11), (24, 12)]),
         (orange, [(22, 13), (30, 15)]), (ink, [(13, 23), (4, 17)]), (ink, [(30, 23), (39, 16)])],
        # Flat : Kitsu sorti de la presse
        [(orange, [(6, 28), (12, 24), (32, 25), (39, 28), (30, 31), (13, 31), (6, 28)]), (orange, [(27, 25), (29, 19), (32, 25)]),
         (orange, [(33, 25), (36, 20), (37, 26)]), (ink, [(29, 27), (31, 29)]), (ink, [(31, 27), (29, 29)]),
         (ink, [(12, 5), (12, 16), (9, 13)]), (ink, [(12, 16), (15, 13)]), (ink, [(23, 4), (23, 14), (20, 11)]), (ink, [(23, 14), (26, 11)])],
        # Moustache
        [(ink, [(22, 16), (15, 12), (8, 17), (4, 13)]), (ink, [(22, 17), (15, 15), (9, 19), (4, 14)]),
         (ink, [(22, 16), (29, 12), (36, 17), (40, 13)]), (ink, [(22, 17), (29, 15), (35, 19), (40, 14)])],
        # Fish
        [(blue, ring(18, 18, 12, 8)), (blue, [(30, 18), (39, 10), (38, 26), (30, 18)]), (ink, [(12, 15), (12, 17)]),
         (orange, [(12, 10), (11, 4), (15, 9)]), (orange, [(18, 9), (22, 4), (22, 10)]), (ink, [(8, 21), (12, 22)])],
        # Note
        [(violet, ring(12, 27, 4, 3)), (violet, [(16, 27), (17, 8), (34, 5), (33, 23)]), (violet, ring(29, 24, 4, 3)), (violet, [(17, 12), (34, 9)])],
        # Pair : lui et Kuro
        fox(12, orange, -1) + fox(31, violet, 1),
        # Star
        [(gold, [(13, 31), (22, 4), (31, 31), (7, 14), (37, 13), (13, 31)])],
        # Dizzy : des etoiles autour de la tete
        [(gold, ring(22, 18, 17, 6, 200, 330)), (gold, [(8, 8), (14, 14)]), (gold, [(14, 8), (8, 14)]), (gold, [(29, 6), (36, 12)]),
         (gold, [(36, 6), (29, 12)]), (gold, [(18, 24), (24, 30)]), (gold, [(24, 24), (18, 30)])],
    ]
    out = []
    for rank, strokes in enumerate(art):
        for take in range(2):
            rng = random.Random(100 * rank + take)
            img = Image.new("RGBA", DOODLE)
            d = ImageDraw.Draw(img)
            shaky = [(color, [(x + rng.uniform(-0.8, 0.8), y + rng.uniform(-0.8, 0.8)) for x, y in line]) for color, line in strokes]
            for color, line in shaky:
                for dx, dy in ((-1, 0), (1, 0), (0, -1), (0, 1), (2, 1), (1, 2)):
                    d.line([(x + dx, y + dy) for x, y in line], (252, 244, 224, 255), 2)
            for color, line in shaky:
                d.line(line, color + (255,), 2)
            out.append(img)
    return out

def icon():
    """Le carnet ferme, pour la pause et l'annonce : 24x24, agrandi deux fois."""
    img = Image.new("RGBA", (24, 24))
    d = ImageDraw.Draw(img)
    d.rounded_rectangle((3, 2, 20, 21), 2, BLUE)
    img = outlined(relief(img))
    d = ImageDraw.Draw(img)
    d.rectangle((4, 3, 6, 20), (36, 76, 118, 255))
    d.rectangle((4, 20, 20, 21), CREAM)
    d.rectangle((9, 6, 18, 16), (246, 230, 196, 255))
    orange = (236, 124, 44, 255)
    d.rectangle((12, 11, 15, 14), orange)
    for x, y in ((10, 9), (12, 7), (15, 7), (17, 9)):
        d.rectangle((x, y, x, y + 1), orange)
    return img.resize((48, 48), Image.NEAREST)

if __name__ == "__main__":
    os.makedirs(OUT, exist_ok=True)
    with Pool(4) as pool:
        pool.map(draw_page, sys.argv[1:] or PAGES)
    if sys.argv[1:]:
        sys.exit()
    blank().save(f"{OUT}/blank.png")
    sealed().save(f"{OUT}/sealed.png")
    for img, name in ((cover(), "cover"), (book(), "book"), (strip(leaves()), "leaf"), (camp(), "camp"), (strip(marks()), "marks"), (strip(doodles()), "doodles"), (icon(), "icon")):
        img.save(f"assets/ui/memoir_{name}.png", optimize=True)
    print(f"{len(PAGES)} pages dessinees dans {OUT}/")
