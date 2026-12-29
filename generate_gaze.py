"""Dessine le regard de Kitsu (pip install pillow) : assets/gaze.png, son oeil
qui regarde dans neuf directions, a poser par-dessus le sien ; et
assets/gaze.json, la place de cet oeil dans chaque image de hero.png et de
wolf.png. Voir src/gaze.rs. A relancer apres generate_hero.py ou
generate_wolf.py."""
import json
from PIL import Image
import generate_hero as fox
import generate_wolf as wolf

INK, WHITE = fox.INK, (255, 255, 255, 255)
W, H = 4, 5
# w : le blanc, k : la paupiere. L'oeil du renard couvre tout l'ancien, pour
# aller avec tous les pelages. Il regarde a droite.
FOX = [".kk.", "wwww", "wwww", "www.", ".w.."]
WOLF = ["wwww", "wwww", ".ww.", "....", "...."]
# Le haut de la pupille, si elle est en haut, au milieu ou en bas.
FOX_ROWS, WOLF_ROWS = (0, 1, 2), (0, 0, 1)
WAYS = [(x, y) for y in (-1, 0, 1) for x in (-1, 0, 1)]

def eye(rows, tops, turned, way):
    img = Image.new("RGBA", (W, H))
    for y, row in enumerate(rows):
        for x, c in enumerate(row[::-1] if turned else row):
            if c != ".":
                img.putpixel((x, y), WHITE if c == "w" else INK)
    left, top = way[0] + 1, tops[way[1] + 1]
    if way[1] < 0 and rows is FOX:  # la paupiere se leve
        for x in (1, 2):
            img.putpixel((x, 0), WHITE)
    for x in (left, left + 1):
        for y in (top, top + 1):
            img.putpixel((x, y), INK)
    return img

def glint(letters):
    """Le reflet de l'oeil ouvert : il n'y en a qu'un."""
    places = [place for place, letter in letters.items() if letter == "g"]
    return places[0] if len(places) == 1 else None

def fox_eye(index):
    if fox.POSES[index].eyes != "open":
        return None
    pixels, (_, _, turned), _ = fox.layout(index)
    place = glint({place: part for place, (part, _) in pixels.items()})
    return place and [place[0] - (1 if turned else 2), place[1] - 1, turned]

def wolf_eye(pose):
    if pose["eyes"] != "ouvert":
        return None
    place = glint(wolf.build(pose)[0].letters)
    return place and [place[0] + wolf.LEFT - (2 if pose["flip"] else 1), place[1] + wolf.TOP, bool(pose["flip"])]

if __name__ == "__main__":
    sheet = Image.new("RGBA", ((W + 2) * len(WAYS), (H + 2) * 4))
    kinds = [(FOX, FOX_ROWS, False), (FOX, FOX_ROWS, True), (WOLF, WOLF_ROWS, False), (WOLF, WOLF_ROWS, True)]
    for row, kind in enumerate(kinds):
        for column, way in enumerate(WAYS):
            sheet.paste(eye(*kind, way), ((W + 2) * column + 1, (H + 2) * row + 1))
    sheet.save("assets/gaze.png", optimize=True)
    eyes = {"fox": [fox_eye(i) for i in range(len(fox.POSES))], "wolf": [wolf_eye(p) for p in wolf.POSES]}
    with open("assets/gaze.json", "w") as file:
        json.dump(eyes, file, separators=(",", ":"))
    print({name: f"{sum(map(bool, places))} yeux ouverts sur {len(places)}" for name, places in eyes.items()})
