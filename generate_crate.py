"""Dessine assets/crate.png : la caisse que porte Kitsu, en 14x14, agrandie deux
fois (pip install pillow). Voir src/boxes.rs."""
from PIL import Image

INK, IRON, SHINE = "2a1c24", "78839a", "c4ccdc"
# Des planches entre deux barres, et une croix pour la solidite.
PICTURE = [
    ".kkkkkkkkkkkk.",
    "kwillllllllwik",
    "kiimmmmmmmmiik",
    "klmkkkkkkkkmlk",
    "klmkbllllbkmdk",
    "klmklbllbdkmdk",
    "klmkmmbbmmkmdk",
    "klmkmmbbmmkmdk",
    "klmkdbddbdkmdk",
    "klmkbddddbkmdk",
    "klmkkkkkkkkmdk",
    "kiimmmmmmmmiik",
    "kiiddddddddiik",
    ".kkkkkkkkkkkk.",
]
COLORS = {"k": INK, "w": SHINE, "i": IRON, "l": "f0c078", "m": "c88848", "d": "965c34", "b": "e0a45c"}

img = Image.new("RGBA", (14, 14))
for y, line in enumerate(PICTURE):
    for x, symbol in enumerate(line):
        if symbol != ".":
            img.putpixel((x, y), tuple(bytes.fromhex(COLORS[symbol])) + (255,))
img.resize((28, 28), Image.NEAREST).save("assets/crate.png")
