"""Dessine assets/climbers.png : les plantes ou grimper de chaque monde (pip
install pillow). Une ligne par monde, dans l'ordre de grounds.png, en cases de
16x16 avec un pixel transparent autour : le pied, deux morceaux de tige qui se
raccordent, et le bout avec sa fleur. Voir `climber` dans src/art.rs, et
src/climber.rs."""
import math
from PIL import Image

N = 16
INK = (34, 26, 44, 255)
# Tige et feuilles (claire, moyenne, sombre), puis la fleur (petale, ombre, coeur).
LOOKS = [
    ("meadow", "a8e05c 5cb03c 35803a", "ffffff f8b8d8 ffd040"),
    ("cave", "8ce8c8 3ca890 246c6c", "e0b8ff a060e8 fff0a0"),
    ("desert", "c8d870 88a040 586c30", "ff90b0 e04878 ffe080"),
    ("ice", "c8f4f0 70c0d0 3c80a8", "ffffff a8d0ff 78b8ff"),
    ("haunted", "a8b070 687048 40483c", "d090ff 7c40b8 c8f050"),
    ("clouds", "b8f0c0 70c898 4890a0", "fff8d0 ffd870 ff9cc8"),
    ("factory", "a0c078 607c50 3c5044", "ffc828 e08820 fff0c0"),
    ("space", "a0ffd8 40c8a8 2478a0", "ff9cf0 b04ce0 ffffff"),
    ("candy", "a0f0d0 50c8a8 309088", "ff9cc8 f04870 ffffff"),
    ("ocean", "98e890 40b078 24746c", "ffb0a0 f07880 fff0c0"),
    ("neon", "60ffb0 20c888 187070", "ff50c8 a030e0 60f4ff"),
    ("castle", "90b068 587c48 385040", "e85060 98283c ffd050"),
    ("island", "b8e858 60b838 34803c", "ffa040 e85c50 fff0c0"),
    ("pirate", "a8d068 609848 3c6840", "f8e4b0 f06058 ffd040"),
]
LEAF = ["..ll.", ".llmm", "lmmmd", ".mdd."]
FLOWER = ["..pp..pp..", ".pppppppp.", ".ppqccqpp.", "..pccccp..", ".ppqccqpp.", ".pqqqqqqp.", "..qq..qq.."]

def colors(text):
    return [tuple(bytes.fromhex(c)) + (255,) for c in text.split()]

def outline(img):
    out = img.copy()
    for y in range(N):
        for x in range(N):
            if img.getpixel((x, y))[3]:
                continue
            around = [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]
            if any(0 <= a < N and 0 <= b < N and img.getpixel((a, b))[3] for a, b in around):
                out.putpixel((x, y), INK)
    return out

def stem(img, green, first=0):
    """Deux brins qui se tressent : ils se raccordent d'une case a l'autre."""
    light, main, dark = green
    for y in range(first, N):
        wave = math.sin(2 * math.pi * (y + 0.5) / N)
        for way, shades in ((-1, (dark, dark)), (1, (light, main))):
            x = round(7 + way * 1.7 * wave)
            img.putpixel((x, y), shades[0])
            img.putpixel((x + 1, y), shades[1])

def leaf(img, green, x, y, flip):
    names = dict(zip("lmd", green))
    for dy, line in enumerate(LEAF):
        for dx, c in enumerate(line[::-1] if flip else line):
            if c != "." and 0 <= x + dx < N and 0 <= y + dy < N:
                img.putpixel((x + dx, y + dy), names[c])

def cells(green, petals):
    foot, one, two, tip = (Image.new("RGBA", (N, N)) for _ in range(4))
    stem(foot, green), stem(one, green), stem(two, green), stem(tip, green, 7)
    for x, y, flip in ((1, 11, False), (10, 11, True), (2, 6, False)):
        leaf(foot, green, x, y, flip)
    leaf(one, green, 10, 2, True), leaf(one, green, 1, 9, False)
    leaf(two, green, 1, 3, False), leaf(two, green, 10, 10, True)
    leaf(tip, green, 1, 10, False), leaf(tip, green, 10, 9, True)
    names = dict(zip("pqc", petals))
    for y, line in enumerate(FLOWER):
        for x, c in enumerate(line):
            if c != ".":
                tip.putpixel((x + 3, y + 1), names[c])
    return [outline(img) for img in (foot, one, two, tip)]

if __name__ == "__main__":
    out = Image.new("RGBA", (18 * 4, 18 * len(LOOKS)))
    for row, (_, green, petals) in enumerate(LOOKS):
        for x, img in enumerate(cells(colors(green), colors(petals))):
            out.paste(img, (18 * x + 1, 18 * row + 1))
    out.save("assets/climbers.png", optimize=True)
