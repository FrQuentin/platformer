"""Prepare les succes pour le site de Steam (pip install pillow), dans steam-page/achievements :
deux icones de 256x256 par succes, obtenu ou non, et succes.csv avec les textes.
A lancer apres generate_achievements.py."""
import csv
import re
from pathlib import Path
from PIL import Image

OUT = Path("steam-page/achievements")
SIZE = 256
BACK, EDGE = (49, 38, 76, 255), (232, 146, 60, 255)

source = Path("src/achievements.rs").read_text()
table = source.split("const ACHIEVEMENTS:")[1].split("\n];")[0]
TEXT = r'"((?:[^"\\]|\\.)*)"'
PAIR = rf"\(\s*{TEXT},\s*{TEXT},?\s*\)"
secret = re.search(rf"const DEN: &str = {TEXT}", source)[1]
ONE = re.compile(rf"id: (?:{TEXT}|DEN),\s*names: {PAIR},\s*texts: {PAIR}")
succes = [[text.replace('\\"', '"') for text in (one[0] or secret, *one[1:])] for one in ONE.findall(table)]
assert len(succes) == table.count("id: "), "un succes n'a pas ete lu"

sheet = Image.open("assets/ui/achievements.png").convert("RGBA")

def enlarge(image):
    """L'image seule, le plus grand possible sans deformer ses pixels."""
    corners = [image.getpixel((x, y))[3] for x in (0, 47) for y in (0, 47)]
    if any(alpha == 255 for alpha in corners):
        # Un decor : il remplit tout le cadre.
        return image.resize((240, 240), Image.NEAREST)
    image = image.crop(image.getbbox())
    scale = min(208 // max(image.size), 6)
    return image.resize((image.width * scale, image.height * scale), Image.NEAREST)

OUT.mkdir(parents=True, exist_ok=True)
for i, (name, *_) in enumerate(succes):
    icon = Image.new("RGBA", (SIZE, SIZE), EDGE)
    icon.paste(BACK, (8, 8, SIZE - 8, SIZE - 8))
    image = enlarge(sheet.crop((48 * i, 0, 48 * i + 48, 48)))
    icon.alpha_composite(image, ((SIZE - image.width) // 2, (SIZE - image.height) // 2))
    icon = icon.convert("RGB")
    icon.save(OUT / f"{name}.png")
    # En gris, un peu eclairci : les images sombres restent lisibles.
    gray = icon.convert("L").point(lambda light: int(30 + light * 0.62))
    gray.convert("RGB").save(OUT / f"{name}_off.png")

with open(OUT / "succes.csv", "w", newline="", encoding="utf-8-sig") as file:
    lines = csv.writer(file, delimiter=";")
    lines.writerow(["API Name", "Nom (fr)", "Name (en)", "Description (fr)", "Description (en)", "Hidden", "Icone", "Icone sans le succes"])
    for name, *texts in succes:
        lines.writerow([name, *texts, "oui" if name == secret else "non", f"{name}.png", f"{name}_off.png"])
print(f"{len(succes)} succes dans {OUT}")
