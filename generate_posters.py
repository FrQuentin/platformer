"""Dessine les avis de recherche de Kuro (pip install pillow) : posters.png (voir
src/poster.rs). Une ligne par affiche, avec sa prime ; en colonnes : francais,
anglais, puis les memes dechirees. Le portrait est vide : le jeu y met Kitsu,
dans sa tenue."""
import random
from PIL import Image, ImageDraw
from generate_bosses import INK

WIDTH, HEIGHT, GAP = 48, 64, 2
# Dans l'ordre de POSTERS, dans src/poster.rs.
PRICES = [10, 50, 100, 500, 1000, 5000, 10000, 99999]
WOOD, LIGHT_WOOD, DARK_WOOD = (140, 88, 52, 255), (176, 116, 68, 255), (98, 60, 42, 255)
PAPER, WORN, FRAME = (244, 226, 178, 255), (222, 196, 142, 255), (206, 176, 122, 255)
WORDS, VIOLET = (72, 42, 48, 255), (128, 58, 196, 255)
GOLD, DARK_GOLD = (255, 205, 40, 255), (176, 112, 20, 255)
# Le papier, et la fenetre du portrait dedans : voir WINDOW, dans poster.rs.
SHEET = (4, 4, 43, 53)
PORTRAIT = (11, 15, 36, 42)
# Dechiree, il n'en reste que le haut.
TEAR = 29

LETTERS = {
    "A": "010 101 111 101 101", "C": "011 100 100 100 011", "D": "110 101 101 101 110",
    "E": "111 100 110 100 111", "H": "101 101 111 101 101", "N": "1001 1101 1011 1001 1001",
    "R": "110 101 110 101 101", "T": "111 010 010 010 010", "W": "10101 10101 10101 11111 01010",
    "0": "111 101 101 101 111", "1": "010 110 010 010 111", "5": "111 100 110 001 110",
    "9": "111 101 111 001 111", " ": "0 0 0 0 0", ",": "00 00 00 00 01 10",
}

def width(text):
    return sum(len(LETTERS["E" if c == "É" else c].split()[0]) + 1 for c in text) - 1

def write(img, text, x, y):
    for c in text:
        rows = LETTERS["E" if c == "É" else c].split()
        for down, row in enumerate(rows):
            for right, dot in enumerate(row):
                if dot == "1":
                    img.putpixel((x + right, y + down), WORDS)
        if c == "É":
            img.putpixel((x + 2, y - 3), WORDS)
            img.putpixel((x + 1, y - 2), WORDS)
        x += len(rows[0]) + 1

def board():
    """Deux poteaux et trois planches."""
    img = Image.new("RGBA", (WIDTH, HEIGHT))
    d = ImageDraw.Draw(img)
    for x in (8, 36):
        d.rectangle((x - 1, 0, x + 4, HEIGHT - 1), INK)
        d.rectangle((x, 1, x + 3, HEIGHT - 1), WOOD)
        d.line((x, 1, x, HEIGHT - 1), LIGHT_WOOD)
        d.line((x + 3, 1, x + 3, HEIGHT - 1), DARK_WOOD)
    d.rectangle((0, 2, WIDTH - 1, 55), INK)
    for top in (3, 21, 39):
        d.rectangle((1, top, WIDTH - 2, top + 15), WOOD)
        d.line((1, top, WIDTH - 2, top), LIGHT_WOOD)
        d.line((1, top + 15, WIDTH - 2, top + 15), DARK_WOOD)
        d.line((6, top + 9, 19, top + 9), DARK_WOOD)
        d.line((25, top + 5, 41, top + 5), DARK_WOOD)
    return img

def paw(d, x, y):
    """La signature de Kuro."""
    d.rectangle((x + 1, y + 4, x + 3, y + 5), VIOLET)
    d.point((x + 2, y + 3), VIOLET)
    for right, down in ((0, 1), (2, 0), (4, 1)):
        d.rectangle((x + right, y + down, x + right, y + down + 1), VIOLET)

def paper(price, english):
    img = Image.new("RGBA", (WIDTH, HEIGHT))
    d = ImageDraw.Draw(img)
    left, top, right, bottom = SHEET
    d.rectangle(SHEET, PAPER)
    d.line((left, bottom, right, bottom), WORN)
    d.line((right, top, right, bottom), WORN)
    for corner in ((left, top), (right, top), (left, bottom), (right, bottom)):
        img.putpixel(corner, (0, 0, 0, 0))
    title = "WANTED" if english else "RECHERCHÉ"
    write(img, title, (WIDTH - width(title)) // 2, 8)
    a, b, c, e = PORTRAIT
    d.rectangle((a - 1, b - 1, c + 1, e + 1), FRAME)
    d.rectangle(PORTRAIT, WORN)
    amount = f"{price:,}" if english else f"{price:,}".replace(",", " ")
    x = (WIDTH - width(amount) - 8) // 2
    write(img, amount, x, 46)
    x += width(amount) + 2
    d.ellipse((x, 45, x + 6, 51), DARK_GOLD)
    d.ellipse((x + 1, 46, x + 5, 50), GOLD)
    paw(d, 38, 36)
    return img

def torn(img, seed):
    """Le bas est parti, sauf deux coins restes sous leur clou."""
    rng = random.Random(seed)
    edge = TEAR
    for x in range(WIDTH):
        edge = min(max(edge + rng.choice((-1, 0, 0, 1)), TEAR), TEAR + 4)
        for y in range(edge, HEIGHT):
            corner = min(x - SHEET[0], SHEET[2] - x) + (SHEET[3] - y) < 7
            if not corner:
                img.putpixel((x, y), (0, 0, 0, 0))
        if img.getpixel((x, edge - 1))[3]:
            img.putpixel((x, edge - 1), (255, 246, 220, 255))
    return img

def nails(img):
    # Un seul en haut : l'accent de "RECHERCHÉ" prend un des coins.
    for x, y in ((23, SHEET[1]), (SHEET[0] + 1, SHEET[3] - 2), (SHEET[2] - 1, SHEET[3] - 2)):
        img.putpixel((x, y), (96, 92, 112, 255))
        img.putpixel((x, y + 1), INK)

def poster(price, english, ripped, seed):
    img = board()
    sheet = paper(price, english)
    img.alpha_composite(torn(sheet, seed) if ripped else sheet)
    nails(img)
    return img

if __name__ == "__main__":
    sheet = Image.new("RGBA", (4 * (WIDTH + GAP), len(PRICES) * (HEIGHT + GAP)))
    for row, price in enumerate(PRICES):
        for column in range(4):
            picture = poster(price, column % 2 == 1, column >= 2, row)
            sheet.paste(picture, (column * (WIDTH + GAP), row * (HEIGHT + GAP)))
    sheet.save("assets/posters.png")
