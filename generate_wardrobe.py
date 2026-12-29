"""Range tous les vetements de la boutique dans une seule planche (pip install
pillow) :
- assets/outfits.png : ceux du renard, ceux du loup, et leurs icones ;
- assets/outfits.json : ou est chacun, par son nom dans src/shop.rs.
generate_outfits.py habille le renard, generate_wolf_outfits.py le loup : c'est
ici qu'on les lance tous les deux.

Chaque image est rognee, et deux images pareilles n'y sont qu'une fois. Dans le
plan, `fox` et `wolf` donnent pour chaque pose [x, y, largeur, hauteur, gauche,
haut] : son morceau de la planche, puis le coin ou le poser dans sa case (voir
CELLS). Rien, si on ne voit pas le vetement. `icons` donne le coin de l'icone."""
import json
from concurrent.futures import ProcessPoolExecutor
from functools import cache
from PIL import Image

# Le meme ordre que les deux autres scripts.
NAMES = """cap santa_hat top_hat wizard_hat crown pirate_hat viking_helmet fire_crown
vest raincoat santa_coat cape armor ninja_suit vampire_cape nine_tails
sneakers rubber_boots leather_boots snow_boots gold_boots space_boots lava_boots rainbow_boots
red_scarf green_scarf pink_scarf candy_scarf rainbow_scarf star_scarf fire_scarf gold_scarf
arctic_fur panda_fur pink_fur shadow_fur spirit_fur lava_fur rainbow_fur gold_fur
fox_king star_guardian""".split()
CELLS = {"fox": (48, 36), "wolf": (80, 68)}
ICON = 24
WIDE = 2048

# --- Pour les autres scripts ---
@cache
def wardrobe():
    with open("assets/outfits.json") as file:
        return Image.open("assets/outfits.png").convert("RGBA"), json.load(file)

def worn(name, pose, body="fox"):
    """Ce vetement, dans sa case entiere."""
    image, plan = wardrobe()
    cell = Image.new("RGBA", CELLS[body])
    if place := plan[body][name][pose]:
        x, y, w, h, left, top = place
        cell.paste(image.crop((x, y, x + w, y + h)), (left, top))
    return cell

def icon(name):
    image, plan = wardrobe()
    x, y = plan["icons"][name]
    return image.crop((x, y, x + ICON, y + ICON))

# --- La planche ---
def wolf(row):
    import generate_wolf_outfits
    return generate_wolf_outfits.frames(row)

def pack(images):
    """Des rangees, de la plus haute a la plus basse, un pixel vide autour de
    chaque image."""
    places, x, y, tall = {}, 1, 1, 0
    for image in sorted(images, key=lambda one: (-one[0][1], -one[0][0], one[1])):
        w, h = image[0]
        if x + w + 1 > WIDE:
            x, y, tall = 1, y + tall + 1, 0
        places[image] = x, y
        x, tall = x + w + 1, max(tall, h)
    return places, y + tall + 1

def main():
    from generate_outfits import articles
    assert len(articles) == len(NAMES)
    with ProcessPoolExecutor(4) as pool:
        wolves = list(pool.map(wolf, range(len(NAMES))))
    images, shown = set(), {"fox": {}, "wolf": {}, "icons": {}}
    def cut(img, box):
        img = img.crop(box)
        images.add(key := (img.size, img.tobytes()))
        return key
    for name, (fox, small), big in zip(NAMES, articles, wolves):
        for body, frames in (("fox", fox), ("wolf", big)):
            assert all(img.size == CELLS[body] for img in frames), name
            boxes = [(img, img.getbbox()) for img in frames]
            shown[body][name] = [box and (cut(img, box), box[:2]) for img, box in boxes]
        shown["icons"][name] = cut(small, (0, 0, ICON, ICON))
    places, high = pack(images)
    full = Image.new("RGBA", (WIDE, high))
    for (size, pixels), place in places.items():
        full.paste(Image.frombytes("RGBA", size, pixels), place)
    full.save("assets/outfits.png", optimize=True)
    lines = []
    for part, rows in shown.items():
        if part == "icons":
            rows = {name: places[key] for name, key in rows.items()}
        else:
            rows = {name: [one and (*places[one[0]], *one[0][0], *one[1]) for one in row] for name, row in rows.items()}
        # Une ligne par article, pour s'y retrouver.
        text = ",\n".join(f'"{name}": {json.dumps(row, separators=(",", ":"))}' for name, row in rows.items())
        lines.append(f'"{part}": {{\n{text}\n}}')
    with open("assets/outfits.json", "w") as file:
        file.write("{\n" + ",\n".join(lines) + "\n}\n")
    print(len(NAMES), "articles,", len(images), "images, planche de", full.size)

if __name__ == "__main__":
    main()
