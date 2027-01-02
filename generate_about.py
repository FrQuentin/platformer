"""Les images de « About This Game », sur la page Steam, dans
steam-page/about : un bandeau par partie, et des GIF tires des plans du
trailer (voir docs/steam.md).

    python3 generate_about.py
"""
import subprocess
from concurrent.futures import ThreadPoolExecutor

from PIL import Image, ImageDraw, ImageFont

import capture
from generate_cover import ASSETS, grow, load
from generate_store import BEAR, BLUE, CAPTAIN, FROG, OUT, PENGUIN, put, sprite, stand

ABOUT = OUT / "about"
CLIPS = capture.HOME / "clips"
# La largeur du texte sur la page Steam.
WIDTH, HEIGHT = 616, 110
# Le texte, le monde du decor, et qui se tient a droite.
BANNERS = {
    "banner_worlds": ("15 WORLDS TO EXPLORE", "candy", BEAR),
    "banner_moves": ("RUN, DASH, TRANSFORM", "ice", PENGUIN),
    "banner_bosses": ("6 BIG BOSSES", "castle", CAPTAIN),
    "banner_secrets": ("SECRETS EVERYWHERE", "neon", BLUE),
    "banner_editor": ("BUILD YOUR OWN LEVELS", "island", FROG),
    "banner_everyone": ("MADE FOR EVERYONE", "clouds", sprite("snail.png", 0, 0, 32, 30)),
}
# Le plan du trailer, son debut et sa duree.
GIFS = {
    "gif_moves": ("stomp", 0, 2.7),
    "gif_chase": ("snowball", 0.4, 3.2),
    "gif_wolf": ("wolf", 0.3, 3),
    "gif_boss": ("kraken", 0, 2.7),
    "gif_editor": ("editor", 0.5, 4.5),
}


def banner(text, world, who):
    width, height = WIDTH // 2, HEIGHT // 2
    image = load(f"background/{world}_sky.png").resize((width, 240), Image.NEAREST)
    for layer in ("far", "mid", "near"):
        put(image, load(f"background/{world}_{layer}.png"), -60, 0)
    image = grow(image.crop((0, 150, width, 150 + height)), 2)
    # Un voile a gauche, pour que le texte se lise partout.
    veil = Image.new("RGBA", image.size)
    draw = ImageDraw.Draw(veil)
    for x in range(0, WIDTH, 4):
        draw.rectangle((x, 0, x + 3, HEIGHT), (24, 16, 40, round(215 * min(1, 1.35 - x / WIDTH))))
    image.alpha_composite(veil)
    # Un pixel de la police fait 75 unites sur 1400 : ici, 3 pixels.
    font = ImageFont.truetype(ASSETS / "fonts/Jersey10-Regular.ttf", 1400 / 75 * 3)
    draw = ImageDraw.Draw(image)
    draw.fontmode = "1"
    draw.text((24, HEIGHT // 2 + 3), text, (120, 50, 20), font, "lm")
    draw.text((24, HEIGHT // 2), text, (255, 244, 214), font, "lm")
    stand(image, who, max(1, 98 // who.height), WIDTH - 62, HEIGHT - 8)
    draw.rectangle((0, 0, WIDTH - 1, HEIGHT - 1), outline=(240, 128, 36), width=4)
    return image.convert("RGB")


def film(name):
    clip, start, length = GIFS[name]
    colors = "fps=20,scale=616:-2:flags=area,split[a][b];[a]palettegen=max_colors=128:stats_mode=diff[p];"
    colors += "[b][p]paletteuse=dither=none:diff_mode=rectangle"
    command = ["ffmpeg", "-y", "-v", "error", "-ss", str(start), "-t", str(length)]
    command += ["-i", CLIPS / f"{clip}.mkv", "-filter_complex", colors, ABOUT / f"{name}.gif"]
    subprocess.run(command, env=capture.tools(), check=True)


def main():
    ABOUT.mkdir(parents=True, exist_ok=True)
    for name, parts in BANNERS.items():
        banner(*parts).save(ABOUT / f"{name}.png", optimize=True)
    with ThreadPoolExecutor() as pool:
        list(pool.map(film, GIFS))
    print(f"Images du texte dans {ABOUT}")


if __name__ == "__main__":
    main()
