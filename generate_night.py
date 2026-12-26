"""Genere les images de la foret sans lumiere du bois hante (pip install pillow) :
- assets/night.png : la chauve-souris, le serpent et le cerf, une ligne chacun.
  Dix-neuf images de 32x32 : voir `night` dans src/art.rs. Ils regardent a gauche.
- assets/night_eyes.png : la meme chose, avec seulement ce qui brille ;
- assets/night_lights.png : un champignon qui brille, l'etincelle d'une piece,
  la lanterne du bateau ;
- assets/dark.png : le noir, avec un trou de lumiere au milieu.
Apres un changement, relancer aussi generate_achievements.py."""
import math
from PIL import Image, ImageDraw

def rgb(text, alpha=255):
    return tuple(int(text[i:i + 2], 16) for i in (0, 2, 4)) + (alpha,)

def mix(color, other, part):
    return tuple(round(a + (b - a) * part) for a, b in zip(color[:3], other)) + (255,)

INK, WHITE = rgb("231928"), rgb("fff8e8")
SIZE = 32

def new(size=(SIZE, SIZE)):
    return Image.new("RGBA", size)

def outline(img, color=INK):
    """Un contour d'un pixel autour du dessin."""
    out = img.copy()
    for y in range(img.height):
        for x in range(img.width):
            near = [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]
            inside = lambda p: 0 <= p[0] < img.width and 0 <= p[1] < img.height
            if img.getpixel((x, y))[3] == 0 and any(inside(p) and img.getpixel(p)[3] for p in near):
                out.putpixel((x, y), color)
    return out

def volume(img):
    """Le haut prend la lumiere, le bas est a l'ombre ; un tramage entre les deux."""
    solid = lambda x, y: 0 <= x < img.width and 0 <= y < img.height and img.getpixel((x, y))[3] > 0
    out = img.copy()
    for y in range(img.height):
        for x in range(img.width):
            if not solid(x, y):
                continue
            color = img.getpixel((x, y))
            if not solid(x, y - 1):
                out.putpixel((x, y), mix(color, (225, 235, 255), 0.3))
            elif not solid(x, y + 1) or (not solid(x, y + 2) and (x + y) % 2):
                out.putpixel((x, y), mix(color, (25, 10, 55), 0.32))
    return out

def stack(*parts):
    """Des morceaux l'un sur l'autre, chacun avec son relief et son contour."""
    out = new()
    for part in parts:
        out.alpha_composite(outline(volume(part)))
    return out

def dots(img, places, color):
    for x, y in places:
        if 0 <= x < img.width and 0 <= y < img.height:
            img.putpixel((x, y), color)

def glow(points, color):
    """Seulement les points qui brillent, avec un petit halo."""
    img = new()
    for x, y in points:
        for dx in range(-2, 3):
            for dy in range(-2, 3):
                place = (x + dx, y + dy)
                if 0 < abs(dx) + abs(dy) < 4 and all(0 <= v < SIZE for v in place):
                    alpha = 90 if abs(dx) + abs(dy) == 1 else 40
                    if img.getpixel(place)[3] < alpha:
                        img.putpixel(place, color[:3] + (alpha,))
    dots(img, points, color)
    return img

def flat(img):
    """Ecrase contre le sol."""
    box = img.getbbox()
    out = new()
    out.paste(img.crop(box).resize((box[2] - box[0], 7), Image.NEAREST), (box[0], SIZE - 7))
    return out

# Combien d'images de chaque sorte, dans l'ordre de `night` (src/art.rs) :
# bouger, se preparer, attaquer, se reposer, puis ecrase.
MOVES, READY, ATTACK, REST = 8, 2, 4, 4

# --- La chauve-souris : elle nous fait face, on dessine sa moitie gauche ---
FUR, RUFF, WING, SKIN_WING, BONE = rgb("7d56b4"), rgb("b996e1"), rgb("4b2f78"), rgb("6b459f"), rgb("9a72cf")
RED, PINK = rgb("ff5a46"), rgb("eb82b4")

def both(half):
    """Ajoute l'autre moitie, en miroir."""
    out = half.copy()
    out.alpha_composite(half.transpose(Image.FLIP_LEFT_RIGHT))
    return out

def eyes_of(x, y):
    left = [(x + a, y + b) for a in (0, 1) for b in (0, 1)]
    return left + [(SIZE - 1 - a, b) for a, b in left]

def bat(lift, mouth=False, shut=False):
    """`lift` : la hauteur du bout des ailes, de -1 (en bas) a 1."""
    y = round(lift * 1.5)  # le corps descend quand les ailes montent
    tip = (round(2.4 - 1.4 * (1 - lift * lift)), round(14 - 10 * lift) + y)
    wrist = (6, round(9 - 5 * lift) + y)
    a, b, c = (4, round(18 - 7 * lift) + y), (8, round(19 - 3 * lift) + y), (13, 18 + y)
    middle = lambda p, q, up: ((p[0] + q[0]) // 2, (p[1] + q[1]) // 2 - up)
    wing = new()
    d = ImageDraw.Draw(wing)
    # La membrane, en festons entre les doigts.
    d.polygon([(13, 12 + y), wrist, tip, middle(tip, a, 1), a, middle(a, b, 3), b, middle(b, c, 2), c], fill=WING)
    d.polygon([wrist, a, middle(a, b, 3), b], fill=SKIN_WING)
    wings = both(wing)
    body = new()
    d = ImageDraw.Draw(body)
    d.polygon([(11, 12 + y), (10, 6 + y), (11, 6 + y), (14, 10 + y)], fill=FUR)  # oreille
    d.rectangle((13, 21 + y, 14, 22 + y), fill=FUR)  # patte
    body = both(body)
    d = ImageDraw.Draw(body)
    d.ellipse((11, 9 + y, 20, 21 + y), fill=FUR)
    img = outline(volume(wings))
    bones = new()
    d = ImageDraw.Draw(bones)
    for end in (tip, a):
        d.line([wrist, end], fill=BONE)
    d.line([(13, 12 + y), wrist], fill=BONE)
    img.alpha_composite(both(bones))
    img.alpha_composite(outline(volume(body)))
    face = new()
    dots(face, [(11, 8 + y), (12, 9 + y)], PINK)
    dots(face, [(13, 18 + y), (14, 18 + y), (15, 18 + y), (14, 19 + y), (15, 19 + y), (15, 20 + y), (12, 17 + y)], RUFF)
    img.alpha_composite(both(face))
    eyes = eyes_of(12, 12 + y)
    if shut:
        dots(img, [(x, py) for x, py in eyes if py == 13 + y], INK)
        return img, new()
    dots(img, eyes, RED)
    dots(img, [(12, 12 + y), (18, 12 + y)], WHITE)
    dots(img, [(11, 11 + y), (12, 11 + y), (13, 12 + y), (20, 11 + y), (19, 11 + y), (18, 12 + y)], INK)  # sourcils
    if mouth:
        d = ImageDraw.Draw(img)
        d.rectangle((13, 15 + y, 18, 18 + y), fill=INK)
        d.rectangle((14, 17 + y, 17, 18 + y), fill=rgb("c83250"))
    dots(img, [(14, 15 + y), (17, 15 + y)] + ([(14, 16 + y), (17, 16 + y)] if mouth else []), WHITE)
    return img, glow([p for p in eyes if img.getpixel(p) == RED], RED)

def sleeping_bat(breath=0, peek=0):
    """Pendue au plafond, dans ses ailes : le plafond est a la ligne 8."""
    feet, body, wing = new(), new(), new()
    d = ImageDraw.Draw(feet)
    d.rectangle((13, 8, 14, 11), fill=FUR)
    d = ImageDraw.Draw(body)
    d.polygon([(11, 22), (10, 28), (11, 28), (14, 25)], fill=FUR)  # oreille
    feet, body = both(feet), both(body)
    d = ImageDraw.Draw(body)
    d.ellipse((11, 17, 20, 26), fill=FUR)
    d = ImageDraw.Draw(wing)
    d.polygon([(15, 10), (12, 10), (10 - breath, 13), (9 - breath, 17), (11, 21), (13, 19), (15, 20)], fill=SKIN_WING)
    img = stack(feet, body, both(wing))
    lines = new()
    d = ImageDraw.Draw(lines)
    d.line([(13, 11), (11 - breath, 15), (11, 19)], fill=BONE)
    d.line((15, 12, 15, 19), fill=WING)
    img.alpha_composite(both(lines))
    dots(img, [(11, 26), (20, 26)], PINK)
    eyes = eyes_of(12, 21)
    if not peek:
        dots(img, [(12, 22), (13, 22), (18, 22), (19, 22)], INK)
        return img, new()
    eyes = [place for place in eyes if peek > 1 or place[1] == 22]
    dots(img, eyes, RED)
    dots(img, [(14, 24), (17, 24)], WHITE)
    return img, glow(eyes, RED)

def bats():
    fly = [bat(math.cos(2 * math.pi * i / MOVES)) for i in range(MOVES)]
    ready = [sleeping_bat(0, 1), sleeping_bat(1, 2)]
    dive = [bat(lift, True) for lift in (1, 0.75, 0.5, 0.75)]
    rest = [sleeping_bat(breath) for breath in (0, 0, 1, 1)]
    return fly + ready + dive + rest + [(flat(bat(0.4, shut=True)[0]), new())]

# --- Le serpent ---
SKIN, SKIN_DARK, SKIN_LIGHT, BELLY = rgb("55aa50"), rgb("2a6b48"), rgb("96dc6e"), rgb("f0e696")
YELLOW, TONGUE = rgb("ffe646"), rgb("ff5a78")

def coil(path, start=0, tail=True):
    """Un morceau du corps : des points assez proches, de la tete a la queue."""
    dense, far = [], start
    for (ax, ay), (bx, by) in zip(path, path[1:]):
        steps = max(1, round(math.hypot(bx - ax, by - ay) * 3))
        for i in range(steps):
            far += math.hypot(bx - ax, by - ay) / steps
            dense.append((ax + (bx - ax) * i / steps, ay + (by - ay) * i / steps, far))
    total = dense[-1][2] - start
    img = new()
    for y in range(SIZE):
        for x in range(SIZE):
            best = None
            for px, py, s in dense:
                left = (total - (s - start)) / 9
                r = 2.6 * min(1, 0.25 + left) if tail else 2.6
                gap = math.hypot(x - px, y - py) / r
                if gap <= 1 and (best is None or gap < best[0]):
                    best = (gap, y - py, s)
            if best:
                _, rel, s = best
                diamond = abs(s % 7 - 3.5)  # des losanges sur le dos
                color = SKIN
                if rel >= 1.4:
                    color = BELLY
                elif diamond + abs(rel + 0.6) < 2.4:
                    color = SKIN_DARK
                elif rel < -1.4:
                    color = SKIN_LIGHT
                img.putpixel((x, y), color)
    return outline(img)

def snake_head(img, x, y, mouth=0, tongue=0, eye="ouvert"):
    """`x, y` : le bout du museau. `mouth` : l'ouverture de la gueule."""
    head = new()
    d = ImageDraw.Draw(head)
    up = mouth // 2
    if mouth:
        d.polygon([(x + 9, y + 1), (x + 2, y + 2 + mouth), (x + 1, y + 1 + mouth), (x + 5, y)], fill=BELLY)
    d.polygon([(x, y - up), (x + 2, y - 3 - up), (x + 6, y - 4 - up // 2), (x + 9, y - 2), (x + 9, y + 2), (x + 6, y + 3),
               (x + 5 if mouth else x + 1, y + 1 if mouth else y + 2)], fill=SKIN)
    if not mouth:
        d.line((x + 1, y + 2, x + 6, y + 2), fill=BELLY)
    head = outline(volume(head))
    if mouth:  # le fond de la gueule, et les crochets
        d = ImageDraw.Draw(head)
        d.polygon([(x + 2, y + 1 - up), (x + 6, y + 1), (x + 3, y + mouth)], fill=rgb("a01e3c"))
        dots(head, [(x + 1, y + 1 - up), (x + 1, y + 2 - up), (x + 4, y + 1)], WHITE)
        dots(head, [(x + 2, y + mouth)], WHITE)
    if tongue:
        d = ImageDraw.Draw(head)
        d.line((x - tongue, y + 1, x - 1, y + 1), fill=TONGUE)
        dots(head, [(x - tongue - 1, y), (x - tongue - 1, y + 2)], TONGUE)
    dots(head, [(x + 1, y - 1 - up)], SKIN_DARK)  # narine
    img.alpha_composite(head)
    top = y - 3 - up // 2
    if eye != "ouvert":
        dots(img, [(x + 4, top + 1), (x + 5, top + 1)], INK)
        return new()
    dots(img, [(x + 3, top - 1), (x + 4, top - 1), (x + 5, top - 1), (x + 6, top)], INK)  # sourcil
    shine = [(x + 5, top), (x + 5, top + 1), (x + 3, top), (x + 3, top + 1)]
    dots(img, shine, YELLOW)
    dots(img, [(x + 4, top), (x + 4, top + 1)], INK)  # la pupille fendue
    return glow(shine, YELLOW)

def snakes():
    def crawl(i):
        wave = lambda x: 26.6 - 1.9 * math.sin(2 * math.pi * (x / 12 + i / MOVES)) * min(1, (x - 5) / 6)
        img = coil([(x, wave(x)) for x in range(6, 31)])
        return img, snake_head(img, 1, 25 + (i in (3, 4, 5)), tongue=(0, 0, 0, 0, 0, 1, 1, 1)[i])
    def ready(i):  # le cou dresse sur ses anneaux
        img = coil([(x, 28) for x in range(9, 31)])
        img.alpha_composite(coil([(25, 24), (12, 24)], 20, tail=False))
        neck = [(9 + i, 12), (13 + i, 14), (15, 17), (14, 20), (11, 23), (13, 25)]
        img.alpha_composite(coil(neck, 40, tail=False))
        return img, snake_head(img, 3 + i, 12, tongue=1 + i)
    def bite(i):
        path = [(x, 26.4 + 0.9 * math.sin(x / 2.6 + i * math.pi / 2)) for x in range(7, 31)]
        img = coil(path)
        return img, snake_head(img, 2, 25, mouth=(4, 5, 5, 4)[i])
    def tired(i):
        img = coil([(x, 28 - (i > 1) * (0.7 if 12 < x < 22 else 0)) for x in range(7, 31)])
        return img, snake_head(img, 2, 27 + (i > 1), tongue=1 + (i > 1), eye="las")
    squashed = coil([(x, 28 + (x % 6 < 3)) for x in range(7, 30)])
    snake_head(squashed, 2, 27, tongue=1, eye="las")
    return ([crawl(i) for i in range(MOVES)] + [ready(i) for i in range(READY)] + [bite(i) for i in range(ATTACK)]
            + [tired(i) for i in range(REST)] + [(flat(squashed), new())])

# --- Le cerf : un esprit de la foret, aux bois de lumiere ---
COAT, COAT_DARK, COAT_LIGHT = rgb("5f5c9b"), rgb("3f3b70"), rgb("aaa8dc")
HORN, HORN_LIGHT = rgb("64d2f0"), rgb("dcfcff")

def leg(img, hip, foot, back, color):
    """Une patte pliee : `back`, le jarret part vers l'arriere."""
    d = ImageDraw.Draw(img)
    (hx, hy), (fx, fy) = hip, foot
    lift = 30 - fy
    knee = ((hx + fx) // 2 + (2 if back else -1 - lift // 2), (hy + fy) // 2 + (0 if back else -lift // 3))
    d.line([hip, knee], fill=color, width=3)
    d.line([knee, foot], fill=color, width=2)
    d.rectangle((fx - 1, fy, fx, fy + 1), fill=HORN)  # un sabot de lumiere

def stag(feet, low=0, rise=0, awake=True, blink=False):
    """`feet` : (decalage, hauteur) de chaque patte, celles du fond d'abord ;
    `low` : la tete baissee ; `rise` : le corps monte."""
    y = -rise
    far, near, body, head = new(), new(), new(), new()
    hips = ((14, 20 + y), (25, 20 + y), (12, 21 + y), (23, 21 + y))
    for i, (hip, (move, up)) in enumerate(zip(hips, feet)):
        side = far if i < 2 else near
        leg(side, hip, (hip[0] + move, 30 - up), i % 2 == 1, COAT_DARK if i < 2 else COAT)
    d = ImageDraw.Draw(body)
    d.ellipse((9, 13 + y, 20, 23 + y), fill=COAT)  # poitrail
    d.ellipse((18, 13 + y, 28, 22 + y), fill=COAT)  # croupe
    d.rectangle((14, 14 + y, 23, 21 + y), fill=COAT)
    d.polygon([(27, 14 + y), (30, 12 + y), (30, 16 + y), (28, 18 + y)], fill=COAT_LIGHT)  # queue
    hx, hy = 7 - (low > 0), 10 + low + y
    d.polygon([(10, 21 + y), (hx + 1, hy + 2), (hx + 6, hy - 1), (19, 14 + y)], fill=COAT)  # cou
    d = ImageDraw.Draw(head)
    d.polygon([(hx - 4, hy + 1), (hx + 1, hy - 2), (hx + 5, hy - 1), (hx + 5, hy + 3), (hx - 3, hy + 4)], fill=COAT)
    d.rectangle((hx - 4, hy + 2, hx - 1, hy + 4), fill=COAT_LIGHT)  # museau
    d.polygon([(hx + 4, hy), (hx + 9, hy - 2), (hx + 8, hy + 1), (hx + 5, hy + 2)], fill=COAT_LIGHT)  # oreille
    # Les bois : une grande courbe et ses andouillers.
    if low > 3:  # pointes vers l'avant
        lines = [[(hx + 3, hy - 3), (hx, hy - 6), (hx - 3, hy - 7), (hx - 5, hy - 5)],
                 [(hx, hy - 6), (hx - 1, hy - 9)], [(hx - 3, hy - 7), (hx - 5, hy - 9)],
                 [(hx + 4, hy - 3), (hx + 5, hy - 7), (hx + 3, hy - 10)]]
    else:
        lines = [[(hx + 2, hy - 3), (hx - 1, hy - 5), (hx - 2, hy - 8), (hx, hy - 10)],
                 [(hx - 2, hy - 7), (hx - 4, hy - 8)],
                 [(hx + 4, hy - 3), (hx + 7, hy - 5), (hx + 9, hy - 8), (hx + 8, hy - 10)],
                 [(hx + 7, hy - 5), (hx + 5, hy - 8)], [(hx + 9, hy - 7), (hx + 12, hy - 9)]]
    horns = new()
    d = ImageDraw.Draw(horns)
    for line in lines:
        d.line(line, fill=HORN)
    dots(horns, [line[-1] for line in lines], HORN_LIGHT)
    img = stack(far, near, body)
    fur = new()  # la criniere du poitrail
    dots(fur, [(9, 19), (10, 19), (11, 18), (12, 18), (10, 20), (11, 20), (12, 20), (11, 21), (13, 19), (12, 22), (11, 19), (12, 19),
               (13, 21), (12, 21)], COAT_LIGHT)
    img.alpha_composite(fur, (0, max(0, y))) if y >= 0 else img.alpha_composite(fur.crop((0, -y, SIZE, SIZE)))
    spots = [(17, 16 + y), (20, 15 + y), (23, 16 + y), (19, 18 + y), (25, 18 + y), (22, 19 + y)]
    dots(img, spots, HORN if awake else COAT_LIGHT)
    img.alpha_composite(outline(horns))
    img.alpha_composite(horns)
    img.alpha_composite(outline(volume(head)))
    dots(img, [(hx - 4, hy + 2), (hx - 3, hy + 2)], INK)  # truffe
    eye = [(hx + 1, hy), (hx + 1, hy + 1)]
    if not awake or blink:
        dots(img, [(hx, hy + 1), (hx + 1, hy + 1), (hx + 2, hy + 1)], INK)
        eye = []
    else:
        dots(img, [(hx, hy - 1), (hx + 1, hy - 1), (hx + 2, hy), (hx + 2, hy + 1)], INK)
        dots(img, eye, HORN_LIGHT)
    shine = glow(eye, HORN_LIGHT)
    # Les bois et les taches brillent faiblement dans le noir.
    faint = horns.copy()
    dots(faint, spots, HORN)
    faint.putalpha(faint.getchannel("A").point(lambda a: a * (200 if awake else 90) // 255))
    shine.alpha_composite(faint)
    return img, shine

def stags():
    def step(t, long, high):
        """Le pied recule au sol, puis revient en l'air."""
        t %= 1
        if t < 0.5:
            return round(-long + 4 * long * t), 0
        return round(long - 4 * long * (t - 0.5)), round(high * math.sin((t - 0.5) * 2 * math.pi))
    def walk(i):
        t = i / MOVES
        feet = [step(t + shift, 2.6, 3) for shift in (0.5, 0, 0, 0.5)]
        return stag(feet, low=(0, 0, 1, 1)[i % 4], rise=(1, 0, 0, 1)[i % 4])
    def ready(i):  # il gratte le sol
        return stag([(0, 0), (1, 0), ((-3, 2)[i], (3, 0)[i]), (1, 0)], low=6 + i)
    def charge(i):
        front, back, rise = [((-6, 3), (5, 2), 1), ((-3, 0), (2, 4), 0), ((4, 0), (-4, 3), 0), ((1, 5), (-1, 0), 1)][i]
        feet = [(front[0] + 1, front[1]), (back[0] - 1, back[1]), front, back]
        return stag(feet, low=6 + (i % 2), rise=rise)
    def tired(i):
        return stag([(-1, 0), (1, 0), (-1, 0), (1, 0)], low=(4, 5, 6, 5)[i], awake=False)
    squashed = flat(stag([(-3, 0), (3, 0), (-3, 0), (3, 0)], awake=False)[0])
    return ([walk(i) for i in range(MOVES)] + [ready(i) for i in range(READY)] + [charge(i) for i in range(ATTACK)]
            + [tired(i) for i in range(REST)] + [(squashed, new())])

def sheet(rows, cell):
    """Un pixel transparent autour de chaque image."""
    w, h = cell[0] + 2, cell[1] + 2
    out = Image.new("RGBA", (w * len(rows[0]), h * len(rows)))
    for y, row in enumerate(rows):
        for x, img in enumerate(row):
            out.paste(img, (x * w + 1, y * h + 1))
    return out

animals = [bats(), snakes(), stags()]
assert all(len(row) == MOVES + READY + ATTACK + REST + 1 for row in animals)
sheet([[img for img, _ in row] for row in animals], (SIZE, SIZE)).save("assets/night.png")
sheet([[eyes for _, eyes in row] for row in animals], (SIZE, SIZE)).save("assets/night_eyes.png")

# --- Le champignon et l'etincelle ---
def mushroom(bright):
    img = new()
    for y in range(SIZE):
        for x in range(SIZE):
            far = math.hypot(x - 15.5, (y - 23) * 1.1)
            for radius, alpha in ((7, 70), (11, 40), (14 + bright, 18)):
                if far < radius:
                    img.putpixel((x, y), rgb("5ae6dc", alpha))
                    break
    shape = new()
    d = ImageDraw.Draw(shape)
    d.rectangle((14, 25, 17, 31), fill=rgb("c8f0e6"))
    d.pieslice((9, 18, 22, 31), 180, 360, fill=rgb("3cc8c8" if bright else "32b0b8"))
    for x, y in ((12, 22), (16, 20), (19, 23)):
        d.rectangle((x, y, x + 1, y), fill=rgb("e6fff5"))
    img.alpha_composite(outline(shape))
    return img

def spark():
    img = new()
    for i in range(-3, 4):
        color = rgb("fffadc" if abs(i) < 2 else "ffd640", 255 if abs(i) < 3 else 150)
        img.putpixel((16 + i, 16), color)
        img.putpixel((16, 16 + i), color)
    return img

def lantern(bright):
    img = new()
    for y in range(SIZE):
        for x in range(SIZE):
            far = math.hypot(x - 15.5, y - 24)
            for radius, alpha in ((7, 80), (11, 45), (14 + bright, 20)):
                if far < radius:
                    img.putpixel((x, y), rgb("ffc850", alpha))
                    break
    shape = new()
    d = ImageDraw.Draw(shape)
    metal = rgb("9a6a24")
    d.arc((12, 14, 19, 21), 180, 360, fill=metal)
    d.rectangle((12, 18, 19, 19), fill=metal)
    d.rectangle((12, 20, 19, 28), fill=rgb("ffd66e" if bright else "f0b848"))
    d.rectangle((15, 22 - bright, 16, 27), fill=rgb("fffadc"))
    d.rectangle((11, 29, 20, 31), fill=metal)
    img.alpha_composite(outline(shape))
    return img

sheet([[mushroom(0), mushroom(1), spark(), lantern(0), lantern(1)]], (SIZE, SIZE)).save("assets/night_lights.png")

# --- Le noir : transparent au milieu, puis de plus en plus noir, par paliers ---
DARK = 240
STEPS = [(54, 0), (62, 60), (70, 115), (78, 165), (86, 205), (94, 235)]
def darkness(change):
    img = Image.new("RGBA", (DARK, DARK), (6, 4, 14, 255))
    middle = (DARK - 1) / 2
    for y in range(DARK):
        for x in range(DARK):
            far = math.hypot(x - middle, y - middle) - change
            # Une pixel sur deux passe un peu plus tard : le bord est moins net.
            far += 2 if (x + y) % 2 else 0
            for radius, alpha in STEPS:
                if far < radius:
                    img.putpixel((x, y), (6, 4, 14, alpha))
                    break
    return img

sheet([[darkness(0), darkness(1), darkness(2)]], (DARK, DARK)).save("assets/dark.png")
print("Images de la foret sans lumiere generees")
