"""Les icones des blocs de l'editeur dont l'image du jeu n'est pas claire en
petit : assets/ui/tool_icons.png. Une ligne, 24 x 24 pixels par icone."""
from PIL import Image, ImageDraw

K = (35, 25, 40, 255)
W = (255, 250, 240, 255)
YELLOW, ORANGE, BLUE, RED = [tuple(int(c[i:i + 2], 16) for i in (0, 2, 4)) + (255,)
                             for c in ("ffcd28", "f08c32", "50d2f0", "f05050")]


def new():
    return Image.new("RGBA", (24, 24))


def tile(name, col, row, size=(16, 16)):
    """Une image d'une planche qui a un pixel de bord."""
    x, y = col * (size[0] + 2) + 1, row * (size[1] + 2) + 1
    return Image.open(f"assets/{name}.png").convert("RGBA").crop((x, y, x + size[0], y + size[1]))


def outlined(img):
    """Un contour sombre autour de ce qui est dessine."""
    out = new()
    for y in range(24):
        for x in range(24):
            if img.getpixel((x, y))[3]:
                for near in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)):
                    if 0 <= near[0] < 24 and 0 <= near[1] < 24:
                        out.putpixel(near, K)
    out.alpha_composite(img)
    return out


def arrow(way, x, y, color, stem=3):
    """Une fleche ; (x, y) est sa pointe."""
    img = new()
    dx, dy = {"up": (0, 1), "down": (0, -1), "left": (1, 0), "right": (-1, 0)}[way]
    for step in range(3 + stem):
        half = step if step < 3 else 0 if stem < 3 else 1
        if step >= 3 and stem < 3:
            break
        for side in range(-half, half + 1):
            px, py = x + dx * step + (side if dy else 0), y + dy * step + (side if dx else 0)
            if 0 <= px < 24 and 0 <= py < 24:
                img.putpixel((px, py), color)
    return outlined(img)


def slide(up):
    img = new()
    img.alpha_composite(tile("platforms", 0, 7 if up else 3), (4, 8 if up else 7))
    for way, x, y in [("up", 12, 1), ("down", 12, 22)] if up else [("left", 1, 17), ("right", 22, 17)]:
        img.alpha_composite(arrow(way, x, y, YELLOW, 0 if up else 4))
    return img


def blink(second):
    img = new()
    img.alpha_composite(tile("platforms", 0, 15 if second else 11), (1, 1))
    img.alpha_composite(tile("platforms", 5 if second else 4, 19), (5, 13))
    return img


def crumble():
    img = new()
    img.alpha_composite(tile("platforms", 2, 19), (4, 2))
    bits = new()
    pen = ImageDraw.Draw(bits)
    for x, y, size in ((5, 15, 2), (12, 18, 3), (18, 14, 1), (8, 21, 1), (18, 20, 1)):
        pen.rectangle((x, y, x + size, y + size), fill=(200, 144, 80, 255))
    img.alpha_composite(outlined(bits))
    return img


def cloud():
    img = new()
    pen = ImageDraw.Draw(img)
    for x, y, r in ((6, 13, 4), (12, 10, 6), (18, 13, 4)):
        pen.ellipse((x - r, y - r, x + r, y + r), fill=W)
    pen.rectangle((4, 13, 19, 17), fill=W)
    pen.rectangle((4, 16, 19, 17), fill=(190, 212, 240, 255))
    img = outlined(img)
    for x in (9, 14):
        img.putpixel((x, 11), K)
        img.putpixel((x, 12), K)
    for x, y in ((11, 13), (12, 13)):
        img.putpixel((x, y), K)
    return img


def rope():
    img = new()
    pen = ImageDraw.Draw(img)
    pen.rectangle((2, 2, 4, 22), fill=(160, 100, 60, 255))
    pen.rectangle((2, 2, 2, 22), fill=(210, 145, 85, 255))
    pen.rectangle((2, 3, 15, 5), fill=(160, 100, 60, 255))
    pen.rectangle((2, 3, 15, 3), fill=(210, 145, 85, 255))
    for y in range(6, 20):
        x = 14 + (y - 6) * 5 // 13
        shade = (240, 210, 140, 255) if y % 3 else (190, 145, 80, 255)
        pen.rectangle((x, y, x + 1, y), fill=shade)
    pen.rectangle((18, 19, 21, 21), fill=(240, 210, 140, 255))
    return outlined(img)


def pulley():
    """Une roue, sa corde, et ses deux plateformes : une basse, une haute."""
    img = new()
    pen = ImageDraw.Draw(img)
    hemp, wood, light = (240, 210, 140, 255), (160, 100, 60, 255), (210, 145, 85, 255)
    pen.rectangle((4, 4, 4, 17), fill=hemp)
    pen.rectangle((19, 4, 19, 9), fill=hemp)
    pen.rectangle((4, 3, 19, 3), fill=hemp)
    for x, y in ((1, 18), (16, 10)):
        pen.rectangle((x, y, x + 6, y + 2), fill=wood)
        pen.rectangle((x, y, x + 6, y), fill=light)
    pen.ellipse((8, 2, 15, 9), fill=(143, 155, 176, 255))
    pen.rectangle((11, 5, 12, 6), fill=K)
    return outlined(img)


def belt(left):
    img = new()
    img.alpha_composite(tile("blocks", 0, 3), (4, 8))
    if left:
        img = img.transpose(Image.FLIP_LEFT_RIGHT)
    img.alpha_composite(arrow("left", 6, 3, YELLOW, 8) if left else arrow("right", 17, 3, YELLOW, 8))
    return img


def cannon(left):
    img = new()
    img.alpha_composite(tile("gadgets", 0, 5), (8, 5))
    ball = new()
    pen = ImageDraw.Draw(ball)
    pen.ellipse((1, 7, 6, 12), fill=(96, 100, 124, 255))
    pen.rectangle((2, 8, 3, 9), fill=W)
    img.alpha_composite(outlined(ball))
    return img if left else img.transpose(Image.FLIP_LEFT_RIGHT)


def laser():
    img = new()
    beam = tile("gadgets", 0, 3)
    img.alpha_composite(beam, (4, 8))
    img.alpha_composite(tile("gadgets", 0, 4), (4, 8))
    img.alpha_composite(tile("gadgets", 0, 2), (4, -2 + 2))
    return img


def geyser():
    img = new()
    pen = ImageDraw.Draw(img)
    light, sand, dark = (255, 240, 196, 255), (240, 204, 130, 255), (204, 150, 84, 255)
    pen.rectangle((9, 7, 14, 20), fill=sand)
    pen.rectangle((9, 7, 10, 20), fill=light)
    pen.rectangle((14, 9, 14, 20), fill=dark)
    for x, y, r in ((6, 6, 3), (12, 4, 3), (17, 6, 3)):
        pen.ellipse((x - r, y - r, x + r, y + r), fill=sand)
        pen.rectangle((x - 1, y - r + 1, x + 1, y - r + 1), fill=light)
    pen.ellipse((3, 19, 20, 25), fill=dark)
    return outlined(img)


def fire_lava():
    img = new()
    pen = ImageDraw.Draw(img)
    pen.rectangle((1, 15, 22, 22), fill=(236, 84, 30, 255))
    for x in range(1, 23):
        pen.point((x, 14 + (x // 3) % 2), fill=(255, 205, 40, 255))
        pen.point((x, 15 + (x // 3) % 2), fill=(255, 150, 40, 255))
    img = outlined(img)
    ball = Image.open("assets/fireball.png").convert("RGBA").crop((0, 0, 16, 16))
    img.alpha_composite(ball, (4, 0))
    return img


def finish():
    img = new()
    pen = ImageDraw.Draw(img)
    pen.rectangle((4, 4, 5, 22), fill=(180, 185, 205, 255))
    pen.rectangle((3, 1, 6, 3), fill=YELLOW)
    pen.polygon(((6, 5), (21, 5), (18, 9), (21, 14), (6, 14)), fill=(222, 48, 58, 255))
    pen.rectangle((6, 5, 20, 5), fill=(255, 120, 110, 255))
    pen.rectangle((10, 9, 13, 11), fill=W)
    for x in (9, 11, 12, 14):
        pen.point((x, 7), fill=W)
    return outlined(img)


def pipe(out):
    img = new()
    pen = ImageDraw.Draw(img)
    light, green, dark = (166, 240, 110, 255), (72, 184, 72, 255), (36, 120, 64, 255)
    for box in ((4, 18, 19, 22), (2, 12, 21, 16)):
        pen.rectangle(box, fill=green)
        pen.rectangle((box[0] + 1, box[1], box[0] + 3, box[3]), fill=light)
        pen.rectangle((box[2] - 3, box[1], box[2], box[3]), fill=dark)
    img = outlined(img)
    img.alpha_composite(arrow("up", 12, 1, BLUE, 5) if out else arrow("down", 12, 10, YELLOW, 6))
    return img


def way(back):
    """Le tuyau du niveau cache : violet, avec une etoile."""
    img = pipe(back)
    for y in range(24):
        for x in range(24):
            r, g, b, a = img.getpixel((x, y))
            if (r, g, b) in (BLUE[:3], YELLOW[:3]):
                img.putpixel((x, y), (W if a else (r, g, b, a)))
            elif a and g > r and g > b:
                img.putpixel((x, y), (min(255, r // 2 + g // 2 + 20), g // 3 + b // 5, min(255, g + 40), a))
    star = new()
    for x, y in ((19, 1), (18, 2), (19, 2), (20, 2), (17, 3), (18, 3), (19, 3), (20, 3), (21, 3),
                 (18, 4), (19, 4), (20, 4), (18, 5), (20, 5)):
        star.putpixel((x, y), YELLOW)
    img.alpha_composite(outlined(star))
    return img


def portal(out):
    img = new()
    # Les tourbillons : apres les trois lignes du golem de glace et des boulets.
    swirl = tile("traps", 0, 5 if out else 4, (24, 24))
    img.alpha_composite(swirl.crop((0, 0, 20, 24)) if out else swirl, (0, 0) if out else (0, 0))
    spot = new()
    spot.alpha_composite(img.crop(img.getbbox()), (1, 1) if out else (9, 1))
    way = arrow("right", 22, 19, W, 6) if out else arrow("right", 9, 19, W, 6)
    spot.alpha_composite(way)
    return spot


def tower(raze):
    img = new()
    pen = ImageDraw.Draw(img)
    for x in (1, 17):
        pen.rectangle((x, 2, x + 5, 22), fill=(150, 140, 175, 255))
        pen.rectangle((x, 2, x + 5, 3), fill=(205, 200, 225, 255))
        for y in range(7, 23, 5):
            pen.rectangle((x, y, x + 5, y), fill=(105, 95, 130, 255))
    img = outlined(img)
    if raze:
        cross = new()
        pen = ImageDraw.Draw(cross)
        for i in range(12):
            pen.rectangle((6 + i, 6 + i, 7 + i, 7 + i), fill=RED)
            pen.rectangle((17 - i, 6 + i, 18 - i, 7 + i), fill=RED)
        img.alpha_composite(outlined(cross))
    else:
        img.alpha_composite(arrow("up", 12, 4, (130, 240, 100, 255), 13))
    return img


def current(way):
    """De l'eau qui file, et une grosse fleche."""
    img = new()
    pen = ImageDraw.Draw(img)
    for lane, (start, end) in ((3, (3, 15)), (8, (8, 21)), (15, (2, 14)), (20, (7, 20))):
        pen.line((start, lane, end, lane) if way in ("left", "right") else (lane, start, lane, end), fill=BLUE)
    tips = {"left": (4, 12), "right": (19, 12), "up": (12, 4), "down": (12, 19)}
    img.alpha_composite(arrow(way, *tips[way], W, 11))
    return img

# Dans l'ordre de TOOL_ICONS (src/editor.rs).
ICONS = [slide(False), slide(True), blink(False), blink(True), crumble(), cloud(), rope(), pulley(), belt(True), belt(False),
         cannon(True), cannon(False), laser(), geyser(), fire_lava(), finish(), pipe(False), pipe(True),
         portal(False), portal(True), tower(False), tower(True), way(False), way(True),
         *(current(side) for side in ("left", "right", "up", "down"))]

if __name__ == "__main__":
    # Un pixel transparent autour de chaque image.
    sheet = Image.new("RGBA", (26 * len(ICONS), 26))
    for index, img in enumerate(ICONS):
        sheet.paste(img, (26 * index + 1, 1))
    sheet.save("assets/ui/tool_icons.png")
