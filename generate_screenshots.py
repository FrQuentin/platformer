"""Joue dix moments du jeu, en anglais, et les photographie en 1920 x 1080 dans
target/steam/store/screenshots (voir docs/steam.md).

Kitsu joue pour de vrai (voir src/capture.rs) : pieces, coeurs et chrono sont
ceux de la partie, depuis l'endroit ou il est pose."""
import sys
from pathlib import Path

import capture

OUT = Path("target/steam/store/screenshots")
# Nom : quand prendre l'image, la fiche, et les fichiers a mettre en place.
SHOTS = {
    "01_kuro": (11.88, {"level": 13, "at": [518, 2.5], "robot": 524, "fight": 7}, None),
    "02_galleon": (1.24, {"level": 15, "at": [262, 5.5], "robot": 390}, None),
    "03_wolf": (4.28, {"level": 6, "at": [66, 10.5], "gifts": ["wolf"], "robot": 130}, None),
    "04_kraken": (6.1, {"level": 11, "at": [522, 2.5], "robot": 530, "fight": 7}, None),
    "05_neon": (2.3, {"level": 12, "at": [72, 11.5], "robot": 130}, None),
    "06_snowball": (9.76, {"level": 5, "at": [192, 38.5], "robot": 290}, None),
    "07_tanuki": (
        3.14,
        {"level": 10, "at": [9, 2.5], "gifts": ["tanuki"], "keys": [[0.6, 0.8, "Space"]], "robot": 60},
        None,
    ),
    "08_lava": (
        4.36,
        {"level": 3, "at": [204, 15.5], "path": [[209.4, 15.5], [203.5, 18.5], [198.5, 21.5], [204.5, 24.5]]},
        None,
    ),
    "09_map": (1.5, {"screen": "map", "level": 7}, None),
    "10_editor": (
        2.2,
        {"screen": "editor", "keys": [[0.7, 1.45, "ArrowRight"]], "mouse": [[0, 1240, 330, False]]},
        capture.EDITOR,
    ),
}


def main():
    """Sans argument, tout ; sinon, seulement les noms donnes."""
    OUT.mkdir(parents=True, exist_ok=True)
    capture.build()
    sheets = {}
    for name in sys.argv[1:] or SHOTS:
        time, sheet, files = SHOTS[name]
        stills = [[time, str(OUT / f"{name}.png")]]
        sheets[name] = ({**sheet, "stills": stills, "end": time}, files)
    capture.play_all(sheets)


if __name__ == "__main__":
    main()
