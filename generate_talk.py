"""Dessine les bulles des petites phrases dans assets/talk.png (pip install
pillow) : Kitsu, un ennemi, un cri, un murmure, une perle et un ami, puis leurs
pointes dessous. Meme ordre que `Tone` (src/chatter/lines.rs). Un pixel transparent
entoure chaque image, et les 4 pixels du bord ne s'etirent pas."""
from PIL import Image, ImageDraw

CELL, TAIL = 12, (8, 7)
# Le contour, le lisere, le papier et son ombre.
STYLES = [
    ("2a1c2e", "f08a3c", "fff8e8", "f4e0c0"),  # Kitsu : orange
    ("2a1c2e", "9c88b8", "f8f4ff", "dcd2ec"),  # un ennemi
    ("5a1020", "f0484c", "fff0d8", "ffd2a8"),  # un cri
    ("5a6cae", "b4c8f4", "eaf2ff", "cddcf8"),  # un murmure
    ("5c3408", "ffc828", "fff6c8", "ffe07c"),  # une perle
    ("22382c", "6cbc70", "f8fff0", "d4ecc8"),  # un ami : vert
]

def rgb(text):
    return tuple(int(text[i:i + 2], 16) for i in (0, 2, 4)) + (255,)

def box(style, rank):
    edge, rim, paper, shade = map(rgb, style)
    img = Image.new("RGBA", (CELL, CELL))
    d = ImageDraw.Draw(img)
    d.rectangle((0, 0, 11, 11), edge)
    d.rectangle((1, 1, 10, 10), rim)
    d.rectangle((2, 2, 9, 9), paper)
    d.line((2, 9, 9, 9), shade)
    clear = (0, 0, 0, 0)
    for x in (0, 11):
        for y in (0, 11):
            sx, sy = (1 if x == 0 else -1), (1 if y == 0 else -1)
            img.putpixel((x, y), clear)
            if rank != 2:  # un cri a des coins durs
                img.putpixel((x + sx, y), clear)
                img.putpixel((x, y + sy), clear)
                img.putpixel((x + sx, y + sy), edge)
                img.putpixel((x + 2 * sx, y + 2 * sy), rim)
            else:  # et des pointes
                img.putpixel((x + sx, y + sy), edge)
    if rank == 4:  # un reflet
        for spot in ((2, 1), (1, 2), (3, 1)):
            img.putpixel(spot, (255, 255, 255, 255))
    return img

def tail(style, rank):
    edge, rim, paper, shade = map(rgb, style)
    img = Image.new("RGBA", TAIL)
    if rank == 3:  # trois petits ronds, comme un reve
        d = ImageDraw.Draw(img)
        d.rectangle((2, 2, 5, 4), edge)
        d.rectangle((3, 3, 4, 3), paper)
        d.rectangle((1, 5, 2, 6), edge)
        return img
    # Ouverte en haut : elle prolonge le papier.
    for y, row in enumerate(("epppppse", "eprpprse", ".epppse.", ".epprse.", "..epre..", "..ere...", "..e.....")):
        for x, dot in enumerate(row):
            if dot != ".":
                img.putpixel((x, y), {"e": edge, "p": paper, "r": rim, "s": shade}[dot])
    return img

sheet = Image.new("RGBA", ((CELL + 2) * len(STYLES), CELL + TAIL[1] + 4))
for rank, style in enumerate(STYLES):
    sheet.paste(box(style, rank), ((CELL + 2) * rank + 1, 1))
    sheet.paste(tail(style, rank), ((CELL + 2) * rank + 1, CELL + 3))
sheet.save("assets/talk.png")
print("assets/talk.png", sheet.size)
