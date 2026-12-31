"""Prepare les succes pour le site de Steam (pip install pillow), dans target/steam :
deux icones de 256x256 par succes, obtenu ou non, et succes.csv avec les textes.
A lancer apres generate_achievements.py."""
import csv
import re
from pathlib import Path
from PIL import Image, ImageEnhance

OUT = Path("target/steam")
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
OUT.mkdir(parents=True, exist_ok=True)
for i, (name, *_) in enumerate(succes):
    # Un cadre, et l'image agrandie quatre fois.
    icon = Image.new("RGBA", (SIZE, SIZE), EDGE)
    icon.paste(BACK, (8, 8, SIZE - 8, SIZE - 8))
    image = sheet.crop((48 * i, 0, 48 * i + 48, 48)).resize((192, 192), Image.NEAREST)
    icon.alpha_composite(image, (32, 32))
    icon = icon.convert("RGB")
    icon.save(OUT / f"{name}.png")
    ImageEnhance.Brightness(icon.convert("L")).enhance(0.6).convert("RGB").save(OUT / f"{name}_off.png")

with open(OUT / "succes.csv", "w", newline="", encoding="utf-8-sig") as file:
    lines = csv.writer(file, delimiter=";")
    lines.writerow(["API Name", "Nom (fr)", "Name (en)", "Description (fr)", "Description (en)", "Hidden", "Icone", "Icone sans le succes"])
    for name, *texts in succes:
        lines.writerow([name, *texts, "oui" if name == secret else "non", f"{name}.png", f"{name}_off.png"])
print(f"{len(succes)} succes dans {OUT}")
