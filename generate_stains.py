"""Salit les vetements de Kitsu (pip install pillow) : assets/stains.png, les
taches sur ses bottes et le bas de ses manteaux ; et assets/stains.json, ou est
chacune : une liste du moins au plus sale, chaque fois comme dans outfits.json
(voir generate_wardrobe.py). Blanc et gris : le jeu leur donne la couleur du
sol, comme dans generate_dirt.py. A relancer apres generate_wardrobe.py."""
import json
from PIL import Image
from generate_dirt import DEGREES, SHADE, WHITE, noise
from generate_hero import INK
from generate_wardrobe import NAMES, WIDE, pack

COATS, BOOTS, COSTUMES = NAMES[8:16], NAMES[16:24], NAMES[-2:]
# Jusqu'ou monte la salete, en pixels depuis le bas de l'habit, puis la taille
# des taches. Pas trop : on doit reconnaitre ce qu'il a achete.
CLIMB = {
    "fox": {"coat": (0.7, 1.1, 1.7), "boot": (0.7, 0.9, 1.2), "costume": (0.7, 1.0, 1.4), "size": 2.2},
    "wolf": {"coat": (1.4, 2.4, 3.6), "boot": (0.9, 1.2, 1.7), "costume": (1.0, 1.5, 2.1), "size": 3.2},
}
# Une tenue d'un seul tenant : au-dessus, c'est la couronne.
CROWN = 0.5

def stain(img, climb, size, crown):
    out = Image.new("RGBA", img.size)
    w, h = img.size
    cloth = img.load()
    for x in range(w):
        column = [y for y in range(h) if cloth[x, y][3] > 200]
        if not column:
            continue
        low = column[-1]
        if low < h * crown:
            continue
        for y in column:
            if cloth[x, y][:3] == INK[:3]:
                continue
            # L'ourlet, plus ou moins haut selon l'endroit.
            much = climb * (0.55 + 0.9 * noise(x, y * 0.5, size, 11)) - (low - y - 1) - 0.6
            if much > 0:
                out.putpixel((x, y), SHADE if much < 1 and climb > 1.5 else WHITE)
    return out

def main():
    sheet = Image.open("assets/outfits.png").convert("RGBA")
    with open("assets/outfits.json") as file:
        plan = json.load(file)
    kinds = [(name, kind) for kind, names in (("coat", COATS), ("boot", BOOTS), ("costume", COSTUMES)) for name in names]
    images, done = set(), {}
    def cut(place, body, kind, degree):
        """La tache de ce morceau : son image rognee, et son coin."""
        key = (*place, body, kind, degree)
        if key not in done:
            x, y, w, h = place
            rules = CLIMB[body]
            img = stain(sheet.crop((x, y, x + w, y + h)), rules[kind][degree], rules["size"], CROWN if kind == "costume" else 0)
            box = img.getbbox()
            if box:
                img = img.crop(box)
                images.add(one := (img.size, img.tobytes()))
            done[key] = box and (one, box[:2])
        return done[key]
    shown = []
    for degree in range(DEGREES):
        shown.append({body: {} for body in CLIMB})
        for body in CLIMB:
            for name, kind in kinds:
                row = []
                for place in plan[body][name]:
                    spot = place and cut(tuple(place[:4]), body, kind, degree)
                    row.append(spot and (spot[0], (place[4] + spot[1][0], place[5] + spot[1][1])))
                shown[degree][body][name] = row
    places, high = pack(images)
    full = Image.new("RGBA", (WIDE, high))
    for (size, pixels), place in places.items():
        full.paste(Image.frombytes("RGBA", size, pixels), place)
    full.save("assets/stains.png", optimize=True)
    rows = [{body: {name: [one and (*places[one[0]], *one[0][0], *one[1]) for one in row] for name, row in names.items()}
             for body, names in bodies.items()} for bodies in shown]
    with open("assets/stains.json", "w") as file:
        json.dump(rows, file, separators=(",", ":"))
    print(len(kinds), "habits,", len(images), "taches, planche de", full.size)

if __name__ == "__main__":
    main()
