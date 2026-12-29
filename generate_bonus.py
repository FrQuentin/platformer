"""Genere (pip install pillow) :
- assets/bonus.png : ce que le heros ramasse, puis ce qu'il porte ;
- assets/drifters.png : le fantome, la meduse, l'oursin et le piranha ;
- assets/coin.png et assets/medal.png : la piece et la grosse piece, qui
  tournent d'un demi-tour en huit images ;
- assets/power.png : la boule de feu de renard, quatre images de 16x16 ;
- assets/moon.png : la pleine lune derriere le loup qui hurle, 72x72 ;
- assets/wolf_bubble.png : sa bulle, huit images de 72x72 ;
- assets/boost.png : la lueur derriere un pouvoir ramasse, quatre images de
  72x72, blanches : le jeu les colore.
Dans les deux premieres, une ligne par dessin et huit images de 24x24 : voir
`bonus` et `drifter` dans src/art.rs. Apres un changement, relancer aussi
generate_previews.py, generate_story.py et generate_achievements.py."""
import math
from PIL import Image, ImageDraw

N, FRAMES = 24, 8
MID = (N - 1) / 2

def rgb(text, alpha=255):
    return tuple(int(text[i:i + 2], 16) for i in (0, 2, 4)) + (alpha,)

def mix(color, other, part):
    return tuple(round(a + (b - a) * part) for a, b in zip(color[:3], other)) + (color[3],)

INK, WHITE = rgb("231928"), rgb("ffffff")

def new(size=N):
    img = Image.new("RGBA", (size, size))
    return img, ImageDraw.Draw(img)

def wave(i, shift=0.0):
    """Un va-et-vient sur les huit images."""
    return math.sin(2 * math.pi * (i / FRAMES + shift))

def dots(img, places, color):
    for x, y in places:
        if 0 <= x < img.width and 0 <= y < img.height:
            img.putpixel((x, y), color)

def outlined(img, color=INK):
    out = Image.new("RGBA", img.size)
    for y in range(img.height):
        for x in range(img.width):
            if img.getpixel((x, y))[3]:
                dots(out, [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)], color)
    for y in range(img.height):
        for x in range(img.width):
            if img.getpixel((x, y))[3]:
                out.putpixel((x, y), img.getpixel((x, y)))
    return out

def picture(rows, colors, y=0, x=0):
    """Un dessin en lettres, au milieu de l'image."""
    img, _ = new()
    left, top = (N - len(rows[0])) // 2 + x, (N - len(rows)) // 2 + y
    for j, row in enumerate(rows):
        assert len(row) == len(rows[0]), row
        for i, c in enumerate(row):
            if c != ".":
                img.putpixel((left + i, top + j), colors[c])
    return img

def twinkle(img, x, y, age, color=WHITE):
    """Une etincelle : `age` de 0 a 3, rien en dehors."""
    if age in (0, 1, 2):
        dots(img, [(x, y)], color)
    if age == 1:
        dots(img, [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)], color)

def flame(i, colors, wide, high, base, sway=1.6, middle=MID):
    """Une flamme qui danse. `colors` : du bord au coeur ; `base` : son bas."""
    img, _ = new()
    for y in range(N):
        up = (base - y) / high  # 0 en bas, 1 a la pointe
        if not 0 <= up <= 1:
            continue
        lean = sway * up * up * 2 * math.sin(2 * math.pi * (i / FRAMES - up * 0.8))
        shape = math.sin(math.pi * min(1, (up + 0.12) ** 0.62)) ** 0.8
        if up < 0.25:  # un bas arrondi
            shape *= math.sqrt(1 - ((0.25 - up) / 0.27) ** 2)
        for x in range(N):
            far = abs(x - middle - lean)
            for k, color in enumerate(colors):
                part = 1 - k / len(colors)
                if far <= wide * shape * part and 0.05 * k <= up <= part ** 0.7 + 0.02:
                    img.putpixel((x, y), color)
    return img

# --- Le coeur : il bat ---
HEART = ["..rrr...rrr..", ".rwwrr.rrrrr.", "rwwrrrrrrrrdd", "rwrrrrrrrrrdd", "rrrrrrrrrrrdd", "rrrrrrrrrrddd", ".rrrrrrrrddd.",
         "..rrrrrrddd..", "...rrrrddd...", "....rrddd....", ".....ddd.....", "......d......"]
def heart(i):
    beat = (0, 1, 2, 1, 0, 1, 0, 0)[i]
    rows = HEART
    for _ in range(beat):  # plus gros : une colonne et une ligne de plus
        middle = len(rows[0]) // 2 - 1
        rows = [row[:middle] + row[middle] + row[middle:] for row in rows]
        rows = rows[:4] + [rows[4]] + rows[4:]
    img = picture(rows, {"r": rgb("f03c50"), "w": rgb("ffd2d2"), "d": rgb("aa1e46")})
    return outlined(img)

# --- L'etoile : elle se dandine ---
def star(i):
    img, _ = new()
    tilt = 0.16 * wave(i)
    big, small = 9.8 + 0.4 * wave(i, 0.25), 5.4
    corners = []
    for k in range(10):
        a = -math.pi / 2 + k * math.pi / 5 + tilt
        r = small if k % 2 else big
        corners.append((MID + r * math.cos(a), 12.4 + r * math.sin(a)))
    mask, d = new()
    d.polygon(corners, fill=WHITE)
    for y in range(N):
        for x in range(N):
            if not mask.getpixel((x, y))[3]:
                continue
            a = (math.atan2(y - 12.4, x - MID) + math.pi / 2 - tilt) / (math.pi / 5) % 2
            far = math.hypot(x - MID, y - 12.4)
            color = rgb("ffdc3c") if a < 1 else rgb("ffc028")  # chaque branche a deux faces
            if far > 5 and a >= 1:
                color = rgb("f09a1e") if y > 12 else rgb("ffb428")
            if (x - MID) + (y - 12.4) < -7:
                color = rgb("fff5b4")
            img.putpixel((x, y), color)
    img = outlined(img)
    x = round(wave(i) * 0.8)
    for side in (8 + x, 14 + x):
        dots(img, [(side, 11), (side + 1, 11), (side, 12), (side + 1, 12), (side, 13), (side + 1, 13)], INK)
        dots(img, [(side, 11)], WHITE)
    dots(img, [(7 + x, 14), (16 + x, 14)], rgb("ff8c5a"))
    dots(img, [(11 + x, 14), (12 + x, 14)], rgb("a0461e"))
    twinkle(img, 3, 4, i - 1)
    twinkle(img, 21, 18, i - 4)
    return img

# --- Les ailes ---
def wing_pair(i, orb):
    half, d = new()
    lift = wave(i, 0.25)
    # Quatre plumes, de la plus longue, en haut, a la plus courte.
    for k in (3, 2, 1, 0):
        a = math.radians(205 + 26 * lift - k * (24 + 5 * lift))
        long = 10.5 - k * 1.9
        x, y = 10, 12 - lift
        end = (x + long * math.cos(a), y + long * math.sin(a))
        feather, f = new()
        f.line([(x, y), end], fill=[WHITE, rgb("eef6ff"), rgb("cfe4fb"), rgb("a5caf0")][k], width=4 - k // 2)
        f.ellipse((end[0] - 1, end[1] - 1, end[0] + 1, end[1] + 1), fill=[WHITE, rgb("eef6ff"), rgb("cfe4fb"), rgb("a5caf0")][k])
        half.alpha_composite(outlined(feather, rgb("5a78b4")) if k else feather)
    half = outlined(half)
    img = half.copy()
    img.alpha_composite(half.transpose(Image.FLIP_LEFT_RIGHT))
    if orb:
        y = round(12 - lift * 0.6)
        gold, d = new()
        d.ellipse((9, y - 3, 14, y + 2), fill=rgb("ffc828"))
        dots(gold, [(10, y - 2), (11, y - 2), (10, y - 1)], rgb("fff5be"))
        dots(gold, [(13, y), (13, y + 1), (12, y + 1), (12, y + 2), (11, y + 2)], rgb("d2821e"))
        img.alpha_composite(outlined(gold))
    return img

# --- Les bulles : un reflet en fait le tour ---
def sphere(i, r, squash=0.0, size=N):
    img, _ = new(size)
    middle = (size - 1) / 2
    rx, ry = r + squash * wave(i), r - squash * wave(i)
    shine = 2 * math.pi * i / FRAMES
    for y in range(size):
        for x in range(size):
            dx, dy = (x - middle) / rx, (y - middle) / ry
            far = math.hypot(dx, dy)
            if far > 1.02:
                continue
            rim = far > 1 - 1.25 / r
            angle = math.atan2(dy, dx)
            gap = abs((angle - shine + math.pi) % (2 * math.pi) - math.pi)
            if rim:
                color = rgb("ffffff") if gap < 0.45 else rgb("ffc8f0") if gap < 0.95 else rgb("aaebff")
            elif far > 0.72 and dx + dy > 0.7:
                color = rgb("8cd2ff", 110)
            else:
                color = rgb("8cdcff", 60)
            img.putpixel((x, y), color)
    k = round(r * 0.55)
    x, y = round(middle - k), round(middle - k)
    dots(img, [(x, y), (x + 1, y - 1), (x - 1, y + 1), (x, y + 1), (x + 1, y)], WHITE)
    return img

SHIELD = ["wwwwwwwww", "wbbbbBBBw", "wbbbyBBBw", "wbyyyyyBw", "wbbyyyBBw", "wbbyByBBw", "wbbbbBBBw", ".wbbbBBw.", "..wbbBw..", "...www..."]
def shield(i):
    img = sphere(i, 10.3, 0.4)
    inside = picture(SHIELD, {"w": rgb("f5faff"), "b": rgb("4696fa"), "B": rgb("2864c8"), "y": rgb("ffd73c")}, y=round(0.7 * wave(i)))
    img.alpha_composite(outlined(inside))
    return img

# --- La gemme : un eclat la traverse ---
GEM = ["...llllmmmm...", "..lwwllmmmmd..", ".lwwlllmmmmdd.", "wwllLllmmMmddd", "LLLLLMMMMMDDDD", ".lllLmmmmMddd.", "..lllLmmMddd..",
       "...lllmmMdd...", "....llmMdd....", ".....lmMd.....", "......md......"]
def gem(i):
    colors = {"w": rgb("f0fffa"), "l": rgb("96f5dc"), "L": rgb("50d7be"), "m": rgb("3cd2b4"), "M": rgb("28aa96"),
              "d": rgb("1e968c"), "D": rgb("147078")}
    img = picture(GEM, colors)
    for y in range(N):
        for x in range(N):
            if img.getpixel((x, y))[3] and x + y - (10 + i * 5) in (0, 1, 3):
                img.putpixel((x, y), mix(img.getpixel((x, y)), (255, 255, 255), 0.7))
    img = outlined(img)
    twinkle(img, 19, 6, i - 4)
    twinkle(img, 4, 17, i - 1)
    return img

# --- La flamme bleue du dash ---
def blue_flame(i):
    img = flame(i, [rgb("2346c8"), rgb("2d8cff"), rgb("82dcff"), rgb("ffffff")], 6.6, 17, 20)
    img = outlined(img)
    age = i / FRAMES  # deux flammeches s'envolent
    for x, shift in ((6, 0.0), (18, 0.5)):
        t = (age + shift) % 1
        if t < 0.7:
            dots(img, [(x, round(13 - t * 10))], rgb("82dcff") if t < 0.4 else rgb("2d8cff"))
    return img

# --- Le feu de renard ---
FOX = ["P...........P", "PP.........PP", "PVP.......PVP", "PVVP.PPP.PVVP", "PPPPPPPPPPPPP", "PPPPPPPPPPPPP", "PPWKPPPPPWKPP",
       "PLKKLPPPLKKLP", "LLLLLPPPLLLLL", ".LLLLLKLLLLL.", "..LLLLLLLLL..", "....LLLLL...."]
def fox(i):
    back = flame(i, [rgb("5a1ea8"), rgb("8232dc"), rgb("b464ff")], 9.4, 21, 21, 1.4)
    for middle, shift in ((5.5, 3), (17.5, 5)):
        tongue = flame((i + shift) % FRAMES, [rgb("5a1ea8"), rgb("8232dc"), rgb("b464ff")], 4, 14, 18, 1.2, middle)
        back.alpha_composite(tongue)
    img = outlined(back)
    colors = {"P": rgb("a550f5"), "V": rgb("e6a0ff"), "L": rgb("f5e6ff"), "K": INK, "W": WHITE}
    rows = FOX
    if i == 6:  # il cligne des yeux
        rows = [row.replace("W", "P").replace("K", "P") if y == 6 else row for y, row in enumerate(rows)]
    img.alpha_composite(outlined(picture(rows, colors, y=3), rgb("3c147d")))
    return img

# --- La ronde de flammes ---
def ring(i):
    img, _ = new()
    for y in range(N):
        for x in range(N):
            dx, dy = x - MID, y - MID
            far = math.hypot(dx, dy)
            if abs(far - 7.4) < 0.75:  # la trainee palit derriere chaque flamme
                lag = (math.atan2(dy, dx) - i / FRAMES * 2 * math.pi / 3) / (2 * math.pi / 3) % 1
                img.putpixel((x, y), mix(rgb("dcaaff"), (90, 30, 168), 1 - lag))
    balls, d = new()
    for k in range(3):
        a = (k + i / FRAMES) * 2 * math.pi / 3
        x, y = MID + 7.4 * math.cos(a), MID + 7.4 * math.sin(a)
        d.ellipse((round(x - 2.6), round(y - 2.6), round(x + 2.6), round(y + 2.6)), fill=rgb("a04cf0"))
        d.ellipse((round(x - 1.5), round(y - 1.5), round(x + 1.5), round(y + 1.5)), fill=rgb("e6c0ff"))
        dots(balls, [(round(x), round(y)), (round(x) - 1, round(y) - 1)], WHITE)
    img.alpha_composite(outlined(balls, rgb("3c147d")))
    core, d = new()
    r = 2 + (i % 4 < 2)
    d.ellipse((12 - r, 12 - r, 11 + r, 11 + r), fill=rgb("ff96dc", 90))
    d.rectangle((11, 11, 12, 12), fill=WHITE)
    img.alpha_composite(core)
    return img

# --- L'orage : un petit nuage fache ---
def thunder(i):
    flash = i in (2, 4)
    bolt, d = new()
    y = i % 2
    d.polygon([(12, 12), (7, 17 + y), (11, 17 + y), (9, 22), (16, 16 + y), (13, 16 + y), (15, 12)], fill=rgb("ffffff" if flash else "ffe146"))
    if not flash:
        dots(bolt, [(13, 13), (12, 14), (11, 15), (10, 16)], rgb("fffad2"))
        dots(bolt, [(14, 16), (13, 18), (12, 19), (11, 20)], rgb("f0a01e"))
    img = outlined(bolt)
    cloud, d = new()
    puff = wave(i) * 0.6
    base = rgb("8ca0d2" if flash else "6478aa")
    for box in ((2, 6, 10, 14), (6, 2 - puff, 15, 11), (12, 4 + puff, 20, 13), (15, 7, 22, 14)):
        d.ellipse(box, fill=base)
    d.rectangle((6, 9, 18, 14), fill=base)
    for y in range(N):
        for x in range(N):
            if not cloud.getpixel((x, y))[3]:
                continue
            solid = lambda n: 0 <= y + n < N and cloud.getpixel((x, y + n))[3] > 0
            if not solid(-1) or (not solid(-2) and (x + y) % 2):
                cloud.putpixel((x, y), rgb("c8d7f5")[:3] + (254,))
            elif not solid(1) or (not solid(2) and (x + y) % 2):
                cloud.putpixel((x, y), rgb("46558c")[:3] + (254,))
    img.alpha_composite(outlined(cloud))
    for side, brow in ((8, 1), (14, -1)):
        dots(img, [(side, 9), (side + 1, 9), (side, 10), (side + 1, 10)], rgb("ffe146") if flash else WHITE)
        dots(img, [(side + (brow > 0), 9), (side + (brow > 0), 10)], INK)
        dots(img, [(side - (brow > 0), 7 + (brow < 0)), (side + (brow < 0), 8), (side + 1 + (brow < 0), 8 - (brow < 0))], INK)
    dots(img, [(11, 12), (12, 12), (10, 13), (13, 13)], INK)
    return img

# --- La pleine lune, qui change Kitsu en loup ---
CRATERS = [(-0.42, -0.30, 0.24), (0.34, -0.48, 0.15), (0.40, 0.22, 0.27), (-0.18, 0.44, 0.18), (-0.62, 0.22, 0.12), (0.02, -0.04, 0.10)]
def disc(size, r, drift=0.0):
    """Une lune ; `drift` : ses crateres ont tourne d'autant."""
    img, _ = new(size)
    middle = (size - 1) / 2
    for y in range(size):
        for x in range(size):
            u, v = (x - middle) / r, (y - middle) / r
            if u * u + v * v > 1:
                continue
            shade = math.hypot(u + 0.35, v + 0.35)
            color = rgb("fff6cf") if shade < 0.62 else rgb("f7e3a0") if shade < 1.12 else rgb("dcb978")
            for cx, cy, cr in CRATERS:
                far = math.hypot(u - cx - drift, v - cy) / cr
                if far < 1:  # le fond est sombre, le bord d'en bas eclaire
                    color = rgb("fffbe6") if far > 0.68 and u - cx - drift + v - cy > 0.55 * cr else mix(color, (190, 150, 110), 0.55)
            img.putpixel((x, y), color)
    return img

HOWLER = ["....w......", "...ww......", "..www......", ".wwwww.....", "...wwww....", "...wwwww...", "...wwwwww.w", "...ww.wwwww", "...ww.wwww."]
def moon(i):
    glow, _ = new()
    r = 10.6 + 0.7 * wave(i)
    for y in range(N):
        for x in range(N):
            far = math.hypot(x - MID, y - MID)
            if far <= r + 1:
                glow.putpixel((x, y), rgb("b9c8ff", 120 if far <= r else 60))
    img = outlined(disc(N, 8.6, 0.05 * wave(i)))
    # Un petit loup qui hurle, en ombre.
    for j, row in enumerate(HOWLER):
        for k, c in enumerate(row):
            if c != ".":
                dots(img, [(7 + k, 9 + j)], rgb("5a4678"))
    glow.alpha_composite(img)
    twinkle(glow, 3, 5, i - 1)
    twinkle(glow, 20, 17, i - 4)
    return glow

# --- Le fantome : un petit esprit tout rond, et sa queue de brume ---
MIST = [rgb("ffffff"), rgb("f3f0ff"), rgb("d9d3fb"), rgb("b5abf0"), rgb("8f9cf0")]
NIGHT = rgb("41357c")

def spirit(i, mood):
    """Son corps, sans visage. Il regarde a droite, sa queue traine a gauche."""
    img, _ = new()
    beat = 2 * math.pi * i / FRAMES
    rush = mood == "fonce"
    # Du crane au bout de la queue : (x, y, rayon).
    if rush:
        spine = [(13.5, 10, 7.8), (12, 13.4, 6), (7, 15.4, 3.4), (3.8, 15, 1.9), (1.6, 13.4, 0.8)]
    else:
        spine = [(12.5, 10, 7.8), (11.8, 14, 6.2), (9, 18, 3.6), (5.4, 19.8, 2.1), (2.4, 18.4, 0.9)]
    points = []
    for k in range(len(spine) - 1):
        for step in range(8):
            t = step / 8
            x, y, r = (a + (b - a) * t for a, b in zip(spine[k], spine[k + 1]))
            far = (k + t) / (len(spine) - 1)  # la queue ondule, pas la tete
            points.append((x, y + 1.9 * far ** 1.5 * math.sin(beat - 3.4 * far), r))
    body = {(x, y) for x in range(1, N - 1) for y in range(1, N - 1)
            if any(math.hypot(x - a, y - b) <= r for a, b, r in points)}
    x0, y0 = spine[0][:2]
    for x, y in body:
        low = (0.42 * (x - x0) + 0.9 * (y - y0)) / 7.8
        tone = 0 if low < -0.5 else 1 if low < (0.1 if rush else 0.32) else 2 if low < 0.78 else 3
        # Un reflet bleu tout en bas, comme un feu follet.
        if tone >= 2 and (x, y + 1) not in body:
            tone = 4
        dots(img, [(x, y)], MIST[tone])
    dots(img, [(round(x0) - 5, round(y0) - 3), (round(x0) - 4, round(y0) - 4), (round(x0) - 5, round(y0) - 2)], WHITE)
    return img

def paw(img, x, y, rows):
    """Une petite patte ronde. k : son bord, w : elle, s : son ombre."""
    ink = {"k": rgb("7a6fc4"), "w": WHITE, "s": MIST[2]}
    for j, row in enumerate(rows):
        for k, c in enumerate(row):
            if c != ".":
                dots(img, [(x + k, y + j)], ink[c])

HAND = [".kkk.", "kwwwk", "kwwsk", ".kkk."]

def ghost(i, mood="calme"):
    """`mood` : calme, cache (les yeux fermes tres fort, les pattes sur les joues),
    guette (il en rouvre un) ou fonce (la gueule ouverte)."""
    img = spirit(i, mood)
    d = ImageDraw.Draw(img)
    pink, plum = rgb("ffa3cf"), rgb("5a2f93")
    if mood == "fonce":
        img = outlined(img, NIGHT)
        d = ImageDraw.Draw(img)
        # Les memes grands yeux, coupes en biais par les paupieres.
        for x, lids in ((10, (5, 6, 7)), (16, (7, 6, 5))):
            for k, top in enumerate(lids):
                d.line((x + k, top, x + k, 10), fill=INK)
            dots(img, [(x + 1, 8)], WHITE)
            dots(img, [(x + 1, 10), (x + 2, 10)], rgb("7f63e0"))
        dots(img, [(8, 11), (9, 11), (20, 11)], pink)
        # Un grand sourire qui s'ouvre et se ferme, avec deux crocs.
        low = 14 + (0, 1, 2, 2, 1, 0, 1, 1)[i]
        d.rectangle((11, 12, 18, low - 1), fill=plum)
        d.line((12, low, 17, low), fill=plum)
        d.line((13, low, 16, low), fill=rgb("ff7fa8"))
        dots(img, [(12, 12), (12, 13), (17, 12), (17, 13)], WHITE)
        up = round(wave(i))
        paw(img, 4, 9 + up, [".kkk", "kwwk", "kwsk", ".kk."])
        paw(img, 19, 13 - up, [".kk.", "kwwk", "kwsk", ".kk."])
        return img
    img = outlined(img, NIGHT)
    d = ImageDraw.Draw(img)
    if mood == "calme":
        for x in (11, 16):
            if i == 6:
                dots(img, [(x, 10), (x + 1, 11), (x + 2, 10)], INK)  # il cligne
                continue
            d.rectangle((x, 7, x + 2, 11), fill=INK)
            dots(img, [(x, 7), (x + 1, 7), (x, 8)], WHITE)
            dots(img, [(x + 2, 11), (x + 1, 11)], rgb("7f63e0"))
        dots(img, [(8, 12), (9, 12), (19, 12)], pink)
        dots(img, [(13, 13), (14, 14), (15, 14), (16, 13)], plum)
        dots(img, [(15, 13)], WHITE)  # une petite dent
        up = round(wave(i, 0.2))
        paw(img, 5, 12 + up, [".kk.", "kwwk", "kwsk", ".kk."])
        return img
    x = i % 2 if mood == "cache" else 0  # il tremble
    for left in (7, 17):  # tout rouge
        d.rectangle((left + x, 11, left + x + 2, 12), fill=pink)
    dots(img, [(10 + x, 7), (11 + x, 8), (12 + x, 9), (11 + x, 10), (10 + x, 11)], INK)  # > <
    if mood == "guette":
        d.rectangle((16, 7, 18, 11), fill=INK)
        dots(img, [(17, 7), (18, 7), (18, 8)], WHITE)  # il regarde de cote
        dots(img, [(16, 11), (17, 11)], rgb("7f63e0"))
    else:
        dots(img, [(18 + x, 7), (17 + x, 8), (16 + x, 9), (17 + x, 10), (18 + x, 11)], INK)
    dots(img, [(13 + x, 13), (14 + x, 12), (15 + x, 13)], plum)  # la bouche pincee
    paw(img, 6 + x, 13, HAND)
    paw(img, 16 + x, 13, HAND)
    return img

# --- La meduse : elle pousse, puis se laisse porter ---
def jelly(i):
    push = wave(i)  # 1 : l'ombrelle serree
    half, high = 8.3 - 1.5 * push, 8.6 + 1.4 * push
    top = 2.6 - push * 0.8
    img, d = new()
    # Les tentacules, derriere, avec du retard.
    arms = new()[0]
    for k, x in enumerate((-5.4, -2.6, 0, 2.6, 5.4)):
        long = 10 + (k % 2) * 2
        for n in range(long):
            y = round(top + high + n - 1)
            sx = x * half / 8.3 * (1 - 0.02 * n) + 1.3 * (n / long) * math.sin(2 * math.pi * (i / FRAMES - n / 9 + k * 0.13))
            color = rgb("ffbeeb") if k % 2 else rgb("e182dc")
            dots(arms, [(round(MID + sx), y)], color)
            if k % 2 and n < long - 3:
                dots(arms, [(round(MID + sx) + 1, y)], rgb("ff9be1"))
    img.alpha_composite(outlined(arms, rgb("7d3296")))
    bell, _ = new()
    for y in range(N):
        for x in range(N):
            dx, dy = (x - MID) / half, (top + high - y) / high
            frill = 0.8 * math.sin((x - MID) * 1.7 + push * 2) / high
            if dy < -0.05 + frill or dx * dx + dy * dy > 1:
                continue
            color = rgb("f582dc")
            if dy < 0.16 + frill:
                color = rgb("ffc8f0")  # le bord en dentelle
            elif dx * 0.8 - dy * 0.5 > 0.3:
                color = rgb("c85ac8")
            elif dx + dy * 0.2 < -0.52:
                color = rgb("ffa5e6")
            bell.putpixel((x, y), color)
    img.alpha_composite(outlined(bell, rgb("7d3296")))
    y = round(top)
    dots(img, [(8, y + 2), (9, y + 2), (7, y + 3), (8, y + 3)], WHITE)
    dots(img, [(13, y + 2), (14, y + 2), (16, y + 4)], rgb("ffdcf5"))
    y = round(top + high * 0.55)
    for x in (8, 14):
        if i == 5:
            dots(img, [(x, y + 1), (x + 1, y + 1)], INK)
        else:
            dots(img, [(x, y), (x + 1, y), (x, y + 1), (x + 1, y + 1)], INK)
            dots(img, [(x, y)], WHITE)
    dots(img, [(11, y + 2), (12, y + 2)], rgb("7d3296"))
    return img

# --- L'oursin : pose au sol, il agite ses epines ---
def urchin(i):
    middle, floor = 14.5, 19  # le bas de sa case
    spines = new()[0]
    for k in range(11):
        angle = math.pi * (k / 10 * 1.16 - 0.08) + 0.09 * wave(i, k * 0.3)
        long = (10.4 if k % 2 else 8.6) + 0.5 * wave(i, k * 0.37)
        for n in range(8, round(long * 2) + 1):
            x, y = round(MID + math.cos(angle) * n / 2), round(middle - math.sin(angle) * n / 2)
            if y <= floor:
                up = n / 2 / long
                dots(spines, [(x, y)], rgb("ffe6fa") if up > 0.86 else rgb("d08cff") if up > 0.62 else rgb("9650dc"))
    img = outlined(spines)
    body, _ = new()
    for y in range(floor + 1):
        for x in range(N):
            dx, dy = (x - MID) / 6.2, (y - middle) / 5.6
            if dx * dx + dy * dy > 1:
                continue
            light = -dx - dy
            color = rgb("a064e6") if light > 0.75 else rgb("7a3cc0") if light > -0.6 else rgb("58288f")
            body.putpixel((x, y), color)
    img.alpha_composite(outlined(body))
    dots(img, [(9, 11), (10, 11), (14, 11)], rgb("d2a5ff"))
    for x in (8, 14):
        if i == 5:
            dots(img, [(x, 15), (x + 1, 15)], INK)
        else:
            dots(img, [(x, 14), (x + 1, 14), (x, 15), (x + 1, 15)], INK)
            dots(img, [(x, 14)], WHITE)
    dots(img, [(7, 16), (16, 16)], rgb("ff82b4"))
    dots(img, [(11, 16), (12, 16)], INK)
    # Rien ne depasse sous le sol.
    img.paste((0, 0, 0, 0), (0, floor + 1, N, N))
    return img

# --- Le piranha : il regarde a droite, et claque des dents ---
def piranha(i):
    jaw = (0, 2, 4, 5, 4, 2, 0, 0)[i]
    wag = math.sin(2 * math.pi * i / 4)
    tail, d = new()
    d.polygon([(6, 12), (1, 6 + wag * 2), (3, 12 + wag), (1, 18 + wag * 2)], fill=rgb("e0483c"))
    d.line([(2, 8 + wag * 2), (5, 12)], fill=rgb("ff8c64"))
    d.polygon([(8, 7), (11, 1), (16, 6)], fill=rgb("e0483c"))
    d.line([(10, 4), (11, 7)], fill=rgb("ff8c64"))
    d.polygon([(9, 17), (8, 22), (14, 18)], fill=rgb("e0483c"))
    img = outlined(tail)
    body, _ = new()
    for y in range(N):
        for x in range(N):
            dx, dy = (x - 12.5) / 8.6, (y - 12) / 7
            if dx * dx + dy * dy > 1:
                continue
            # La gueule : un coin ouvert vers l'avant.
            if x > 14 and abs(y - 14) < jaw * (x - 14) / 9:
                body.putpixel((x, y), rgb("6e1432"))
                continue
            color = rgb("2e8fa0") if dy < -0.45 else rgb("48bcc0") if dy < 0.15 else rgb("ff7a4a") if dy < 0.62 else rgb("d84a34")
            if dy < 0.15 and (x + 2 * y) % 7 == 0 and x < 14:
                color = rgb("227084")
            body.putpixel((x, y), color)
    img.alpha_composite(outlined(body))
    # Ses dents, en dents de scie, le long des deux machoires.
    for x in range(15, 21):
        gap = jaw * (x - 14) / 9
        if jaw:
            dots(img, [(x, math.ceil(14 - gap))], WHITE)
            if x % 2:
                dots(img, [(x, math.floor(14 + gap))], WHITE)
        else:
            dots(img, [(x, 14)], WHITE if x % 2 else INK)
    d = ImageDraw.Draw(img)
    d.rectangle((14, 8, 17, 10), fill=WHITE)
    d.rectangle((16, 9, 17, 10), fill=INK)
    d.line([(13, 6), (17, 8)], fill=INK)  # un sourcil en colere
    return img

# --- La boule de feu de renard, qui tourbillonne ---
def fire_ball(k):
    img, _ = new(16)
    for y in range(16):
        for x in range(16):
            dx, dy = x - 7.5, y - 7.5
            far = math.hypot(dx, dy)
            # Trois langues claires, en spirale.
            swirl = math.sin(3 * math.atan2(dy, dx) + far * 0.7 - k * math.pi / 2)
            for color, r, reach in (("5a1ea8", 6.7, 0.25), ("a04cf0", 5.3, 0.5), ("e6c0ff", 3.3, 0.9), ("ffffff", 1.7, 0.3)):
                if far <= r + reach * swirl:
                    img.putpixel((x, y), rgb(color))
    return img

# --- Les pieces : une face, une tranche, et un reflet qui passe ---
PAW = ["..o..o..", "o.o..o.o", "o......o", "...oo...", "..oooo..", ".oooooo."]
FACE = ["o..........o", "oo........oo", "olo......olo", "olloooooollo", "oooooooooooo", "oowkoooowkoo", "ookkooookkoo",
        "wwooooooooww", ".wwwwkkwwww.", "..wwwkkwww..", "...wwwwww...", "....wwww...."]
def coin(i, size, r, thick, emblem, colors):
    """`r` : son rayon ; `thick` : l'epaisseur de la tranche."""
    img, _ = new(size)
    middle = (size - 1) / 2
    turn = math.pi * i / FRAMES
    c, side = abs(math.cos(turn)), math.sin(turn)
    # La face avance d'un cote, le dos recule de l'autre.
    shift = thick / 2 * side * (1 if math.cos(turn) >= 0 else -1)
    flat = max(c, 0.001)
    for y in range(size):
        v = y - middle
        if abs(v) > r:
            continue
        half = math.sqrt(r * r - v * v)
        for x in range(size):
            u = (x - middle - shift) / flat
            if c > 0.1 and u * u + v * v <= r * r:
                far = math.hypot(u, v)
                light = -(u + v) / max(far, 1) / 1.42
                if far > r - 1.3:  # le bord
                    color = rgb("fff5b9") if light > 0.45 else rgb("ffd737") if light > -0.4 else rgb("dc961e")
                elif far > r - 2.3 and size > 16:
                    color = rgb("dc961e") if light > 0 else rgb("ffe678")  # le creux
                else:
                    color = rgb("ffcd28") if light * far > -r * 0.35 else rgb("f5b41e")
                    column = math.floor(u + len(emblem[0]) / 2)
                    line = math.floor(v + len(emblem) / 2)
                    if 0 <= line < len(emblem) and 0 <= column < len(emblem[0]) and emblem[line][column] != ".":
                        color = colors[emblem[line][column]]
                band = u + v + r * 1.5 - i * r * 1.3  # le reflet, sur les premieres images
                if i < 3 and 0 <= band < r * 0.3:
                    color = mix(color, (255, 255, 255), 0.65)
                img.putpixel((x, y), color)
            elif abs(x - middle) <= half * c + thick / 2 * side:
                # La tranche, striee.
                color = rgb("e6a01e") if y % 2 else rgb("b46e14")
                img.putpixel((x, y), rgb("fff0a0") if v < -r * 0.6 else color)
    return outlined(img)

def sheet(name, rows):
    """Un pixel transparent autour de chaque image."""
    size = rows[0][0].width
    out = Image.new("RGBA", ((size + 2) * len(rows[0]), (size + 2) * len(rows)))
    for y, row in enumerate(rows):
        for x, img in enumerate(row):
            out.paste(img, ((size + 2) * x + 1, (size + 2) * y + 1))
    out.save(f"assets/{name}.png")

def halo(k, size=72):
    """Huit rayons qui tournent, et un coeur clair. Quatre teintes nettes."""
    img = Image.new("RGBA", (size, size))
    mid = (size - 1) / 2
    for y in range(size):
        for x in range(size):
            dx, dy = x - mid, y - mid
            far = math.hypot(dx, dy) / (size / 2)
            turn = (math.atan2(dy, dx) / (math.tau / 8) + k / 4) % 1
            ray = abs(turn - 0.5) < 0.24 and far < 0.98
            light = max(1.0 - far / 0.62, (1.05 - far) * 0.75 if ray else 0.0)
            level = min(4, int(light * 5.5))
            if level > 0:
                img.putpixel((x, y), (255, 255, 255, 50 * level))
    return img

if __name__ == "__main__":
    every = lambda draw: [draw(i) for i in range(FRAMES)]
    sheet("bonus", [every(draw) for draw in (
        heart, star, lambda i: wing_pair(i, True), shield, gem, blue_flame, fox, ring, thunder,
        lambda i: sphere(i, 11.4, 0.5), lambda i: wing_pair(i, False), moon)])
    sheet("drifters", [every(ghost), every(jelly), every(urchin), every(piranha)]
          + [every(lambda i: ghost(i, mood)) for mood in ("cache", "guette", "fonce")])
    # Sans marge : voir `grid` dans src/art.rs.
    strip = Image.new("RGBA", (16 * FRAMES, 16))
    for i in range(FRAMES):
        strip.paste(coin(i, 16, 6.3, 3, PAW, {"o": rgb("c8781e")}), (16 * i, 0))
    strip.save("assets/coin.png")
    face = {"o": rgb("eb7823"), "l": rgb("ffb978"), "k": INK, "w": rgb("fff8e8")}
    sheet("medal", [[coin(i, 24, 10.4, 4, FACE, face) for i in range(FRAMES)]])
    sheet("power", [[fire_ball(k) for k in range(4)]])
    sheet("wolf_bubble", [every(lambda i: sphere(i, 34, 0.9, 72))])
    disc(72, 35.5).save("assets/moon.png")
    sheet("boost", [[halo(k) for k in range(4)]])
    print("Bonus, fantome, meduse, oursin et piranha generes dans assets/")
