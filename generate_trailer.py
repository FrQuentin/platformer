"""Filme et monte le trailer de la page Steam, en anglais, dans
steam-page : trailer.mp4 et trailer_thumbnail.png (voir docs/steam.md).

    generate_trailer.py               filme tout, puis monte
    generate_trailer.py kuro tree     refilme ces plans, puis monte
    generate_trailer.py montage       monte seulement
    generate_trailer.py miniature     ne refait que la miniature

Kitsu joue pour de vrai (voir src/capture.rs). Le trailer va par chapitres :
chacun a sa musique, et ses coupes tombent sur les temps. A ce rythme, le jeu ne
peut pas s'enregistrer lui-meme : il note ses bruits, et on remet ici les memes
fichiers a leur place."""
import subprocess
import sys

import numpy as np
from PIL import Image, ImageDraw

import capture
import generate_store as store
from generate_cover import grow, load
from generate_store import OUT, add_logo, title_card
from generate_tiktok import CREAM, DARK, LOOKS, ORANGE, PURPLE, SHADOW, line
from generate_tiktok import SHOTS as TALL

CLIPS = capture.HOME / "clips"
RATE = 60
SOUND = 48000
SIZE = (1920, 1080)
# Le logo, a la fin, en secondes.
TITLE = 3.6
# Filme en plus, pour generate_about.py et pour changer un peu le montage.
SPARE = 1.5
# Sans le chrono ni l'avancement : le titre du chapitre prend leur place.
BARE = {"show_timer": False, "show_progress": False}

# La partie que montrent les statistiques : une aventure finie.
WORLDS = range(1, 16)
ADVENTURE = {
    "stats.json": {
        "distance": 1_500_000, "jumps": 6120, "strokes": 840, "dashes": 1985, "slides": 312, "pounds": 655,
        "falls": 74, "burns": 31, "combo": 7, "finishes": 38,
        "seconds": {str(n): 420 + 97 * (n * 7 % 11) + 30 * n for n in WORLDS},
        "deaths": {str(n): 2 + n * 5 % 13 + n // 3 for n in WORLDS},
    },
    # Deja obtenus : aucune annonce ne cache le titre.
    "achievements.json": {"unlocked": [path.stem for path in (OUT / "achievements").glob("*.png")],
                          "enemies": 1284, "bricks": 902, "wall_jumps": 436, "springs": 198, "geysers": 57,
                          "powers": 143, "secrets": 24, "coins": 4210},
}


def same(name):
    """Le meme plan que sur TikTok, mais en largeur."""
    _, sheet, _, files = TALL[name]
    return sheet, {key: value for key, value in files.items() if key != "settings"}


def play(name, start, beats, clip=None):
    """Un plan : son nom, quand il commence dans le niveau, et sa duree en temps."""
    return clip or name, start, beats, *same(name)


# Musique, tempo, puis les plans ranges par titre. Le titre va en haut, sauf
# dans les menus, qui ont deja le leur.
CHAPTERS = [
    ("levels/1", 132, [
        ("RUN, JUMP, DASH, SWING", "top", [
            play("meadow", 0.3, 6, "stomp"), play("wall", 0.3, 5), play("rope", 0.45, 4), play("slide", 0.5, 3),
        ]),
        ("15 WORLDS TO EXPLORE", "menu", [
            ("map", 1.0, 4, {"screen": "map", "level": 7, "keys": [[1.2, 1.3, "ArrowRight"]]}, {}),
        ]),
        ("15 WORLDS TO EXPLORE", "top", [
            play("lava", 1.3, 3), play("ice", 1.6, 3), play("clouds", 1.8, 3), play("desert", 2.0, 3),
            play("candy", 1.0, 3), play("abyss", 1.2, 3), play("neon", 0.9, 3), play("island", 0.9, 3),
            play("galleon", 0.8, 3),
        ]),
        ("GRAB A POWER", "top", [play("fire", 1.4, 3), play("thunder", 2.5, 4), play("wings", 1.0, 3)]),
        ("RIDE A TANUKI", "top", [play("tanuki", 1.2, 4)]),
        ("BECOME A GIANT WOLF", "top", [play("wolf", 2.5, 4), play("bricks", 2.0, 4)]),
    ]),
    ("levels/13", 156, [
        ("RUN FOR YOUR LIFE", "top", [play("snowball", 7.2, 7), play("tree", 5.4, 7), play("tower", 3.6, 6)]),
    ]),
    ("levels/boss", 172, [
        ("DEFEAT 6 BOSSES", "top", [
            play("scarab", 3.3, 6), play("queen", 6.3, 6), play("jelly", 4.5, 6), play("kraken", 6.1, 7),
            play("captain", 5.5, 6), play("kuro", 4.2, 9),
        ]),
    ]),
    ("levels/credits", 126, [
        ("FIND EVERY SECRET", "top", [play("fake", 0.8, 3), play("pipe", 1.1, 6), play("medal", 0.35, 2)]),
        ("50 ITEMS IN THE SHOP", "menu", [play("shop", 1.6, 2), play("shop", 7.9, 3, "shop_pets")]),
        ("DRESS UP AS YOU LIKE", "top", [
            play(clip, 0.4 + index * 60 / 126, 1, f"dress_{index}") for index, clip in enumerate(LOOKS)
        ]),
        ("44 ACHIEVEMENTS", "menu", [play("awards", 0.9, 4)]),
        ("CUPS TO WIN", "menu", [("podium", 1.0, 3, {"screen": "podium"}, {})]),
        ("ALL YOUR STATISTICS", "menu", [
            ("stats", 0.9, 7, {"screen": "stats", "keys": [[2.6, 2.7, "ArrowRight"]]}, ADVENTURE),
        ]),
        ("KITSU'S MEMORY BOOK", "menu", [play("memoir", 2.6, 4)]),
    ]),
    ("levels/2", 152, [
        ("BUILD YOUR OWN LEVELS", "editor", [
            play("editor", 1.0, 11), play("editor", 5.75, 7, "editor_test"),
        ]),
    ]),
]


def frames(tempo, beats):
    return round(beats * 60 / tempo * RATE)


def plan():
    """Chaque plan avec son titre et ses images : (nom, debut, premiere image,
    image d'apres, titre, place, fiche, fichiers)."""
    shots, begin = [], 0
    for _, tempo, parts in CHAPTERS:
        beat = 0
        for title, place, clips in parts:
            for name, start, beats, sheet, files in clips:
                cut = begin + frames(tempo, beat)
                beat += beats
                shots.append((name, start, cut, begin + frames(tempo, beat), title, place, sheet, files))
        begin += frames(tempo, beat)
    return shots


def film(names):
    CLIPS.mkdir(parents=True, exist_ok=True)
    capture.build()
    sheets = {}
    for name, start, first, last, _, _, sheet, files in plan():
        if name in names:
            end = start + (last - first) / RATE + SPARE
            clip = {"from": start, "to": end, "path": str(CLIPS / f"{name}.mkv")}
            settings = {**capture.SETTINGS, **BARE}
            sheets[name] = ({**sheet, "film": clip, "end": end}, {"settings.json": settings, **files})
    for name, log in capture.play_all(sheets).items():
        (CLIPS / f"{name}.log").write_text(log)


def caption(text, place):
    """Une pancarte aux couleurs des panneaux du jeu."""
    font = line(6)
    width = round(font.getlength(text)) + 90
    image = Image.new("RGBA", SIZE)
    draw = ImageDraw.Draw(image)
    draw.fontmode = "1"
    middle, top = {"top": (1006, 22), "menu": (960, 950), "editor": (1200, 800)}[place]
    left, right, low = middle - width // 2, middle + width // 2, top + 104
    for edge, color in ((0, SHADOW), (6, ORANGE), (14, DARK), (20, PURPLE)):
        draw.rectangle((left + edge, top + edge, right - edge, low - edge), color)
    draw.text((middle, top + 58), text, SHADOW, font, "mm")
    draw.text((middle, top + 52), text, CREAM, font, "mm")
    return image


def title(count):
    """La jaquette, et le logo qui tombe en place. Chaque pas est un pixel
    entier du logo."""
    scale = 9
    back = title_card()
    still = Image.new("RGBA", SIZE)
    add_logo(still, scale, 90)
    for index in range(count):
        fall = max(0.0, 1 - index / 18)
        bounce = 3 * np.sin((index - 18) / 5) if 18 < index < 18 + 5 * np.pi else 0
        up = scale * round(60 * fall**2 + bounce)
        image = back.copy()
        image.alpha_composite(still.crop((0, up, *SIZE)) if up else still)
        light = min(1.0, (count - index - 1) / 45)
        image = image.convert("RGB")
        yield image if light == 1 else image.point(lambda value: round(value * light))


def decode(path):
    command = ["ffmpeg", "-v", "error", "-i", path, "-f", "f32le", "-ac", "2", "-ar", str(SOUND), "-"]
    done = subprocess.run(command, env=capture.tools(), capture_output=True, check=True)
    return np.frombuffer(done.stdout, np.float32).reshape(-1, 2)


def add_music(sound, shots):
    """Chaque chapitre a la sienne. Elle s'efface un instant sous la suivante."""
    begin = 0
    for index, (music, tempo, parts) in enumerate(CHAPTERS):
        beats = sum(shot[2] for _, _, clips in parts for shot in clips)
        final = index == len(CHAPTERS) - 1
        length = (frames(tempo, beats) * SOUND // RATE) if not final else len(sound) - begin
        tail = 0 if final else SOUND // 4
        # Apres l'introduction, sauf au debut du trailer.
        skip = round(16 * 60 / tempo * SOUND) if index else 0
        wave = 0.6 * decode(f"assets/sounds/{music}.ogg")[skip : skip + length + tail]
        if tail:
            wave[length:] *= np.linspace(1, 0, len(wave) - length, dtype=np.float32)[:, None]
        sound[begin : begin + len(wave)] += wave[: len(sound) - begin]
        begin += length


def mix(shots, total):
    sound = np.zeros((total * SOUND // RATE, 2), np.float32)
    add_music(sound, shots)
    effects = []
    for name, start, first, last, *_ in shots:
        begin, stop = first * SOUND // RATE, last * SOUND // RATE
        for note in (CLIPS / f"{name}.log").read_text().splitlines():
            if note.startswith("SON "):
                time, path, volume, speed, side = note.split()[1:]
                when = begin + round((float(time) - start) * SOUND)
                # Ce qui a commence avant la coupe ne s'entend pas.
                if begin <= when < stop:
                    effects.append((when, stop, path, float(volume), float(speed), float(side)))
    end = shots[-1][3] * SOUND // RATE
    effects.append((end + SOUND * 18 // RATE, len(sound), "sounds/medal.ogg", 0.7, 1.0, 0.0))
    cache = {}
    for when, stop, path, volume, speed, side in effects:
        if path not in cache:
            cache[path] = decode(f"assets/{path}")
        wave = cache[path]
        places = np.arange(0, len(wave) - 1, speed)
        wave = np.stack([np.interp(places, np.arange(len(wave)), wave[:, ear]) for ear in (0, 1)], 1)
        wave = wave * volume * np.array([min(1, 1 - side), min(1, 1 + side)])
        # Le bruit deborde un peu sur le plan suivant, puis s'eteint.
        tail = SOUND // 5
        wave = wave[: min(len(wave), stop + tail - when, len(sound) - when)]
        late = np.arange(when, when + len(wave)) - stop
        wave = wave * np.clip(1 - late / tail, 0, 1)[:, None]
        sound[when : when + len(wave)] += wave.astype(np.float32)
    # Le fondu de la fin, et rien qui sature.
    fade = round(2.5 * SOUND)
    sound[-fade:] *= np.linspace(1, 0, fade, dtype=np.float32)[:, None] ** 1.5
    return np.tanh(sound * 1.7) * 0.87


def edit():
    shots = plan()
    total = shots[-1][3] + round(TITLE * RATE)
    mix(shots, total).astype(np.float32).tofile(CLIPS / "sound.raw")
    command = ["ffmpeg", "-y", "-v", "error", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", "1920x1080"]
    command += ["-r", str(RATE), "-i", "-", "-c:v", "libx264rgb", "-qp", "0", "-preset", "ultrafast"]
    camera = subprocess.Popen([*command, CLIPS / "title.mkv"], env=capture.tools(), stdin=subprocess.PIPE)
    for image in title(total - shots[-1][3]):
        camera.stdin.write(image.tobytes())
    camera.stdin.close()
    assert camera.wait() == 0
    # Les plans bout a bout, chacun a sa longueur.
    text = "".join(f"file '{name}.mkv'\noutpoint {(last - first - 0.5) / RATE:.5f}\n"
                   for name, _, first, last, *_ in shots)
    (CLIPS / "list.txt").write_text(text + "file 'title.mkv'\n")
    command = ["ffmpeg", "-y", "-v", "error", "-f", "concat", "-i", CLIPS / "list.txt"]
    command += ["-f", "f32le", "-ac", "2", "-ar", str(SOUND), "-i", CLIPS / "sound.raw"]
    # Une pancarte par titre : elle glisse en place, et reste jusqu'au suivant.
    signs = []
    for _, _, first, last, text, place, *_ in shots:
        if signs and signs[-1][:2] == [text, place]:
            signs[-1][3] = last
        else:
            signs.append([text, place, first, last])
    # Pas de filtre fps : il perdrait une image a chaque coupe.
    filters = [f"[0:v]setpts=N/{RATE}/TB[v0]"]
    for index, (text, place, first, last) in enumerate(signs):
        path = CLIPS / f"sign_{index}.png"
        caption(text, place).save(path)
        command += ["-i", path]
        away = -1 if place == "top" else 1
        slide = f"{away}*6*round(28*pow(max(0\\,1-(n-{first})/12)\\,2))"
        filters.append(f"[v{index}][{index + 2}:v]overlay=x=0:y={slide}:format=gbrp:"
                       f"enable=between(n\\,{first}\\,{last - 1})[v{index + 1}]")
    filters.append(f"[v{len(signs)}]scale=out_color_matrix=bt709:out_range=tv:flags=accurate_rnd,format=yuv420p[v]")
    command += ["-filter_complex", ";".join(filters), "-map", "[v]", "-map", "1:a"]
    command += ["-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709"]
    command += ["-c:v", "libx264", "-preset", "medium", "-profile:v", "high", "-r", str(RATE)]
    command += ["-b:v", "20M", "-maxrate", "40M", "-bufsize", "44M", "-g", "60"]
    command += ["-c:a", "aac", "-b:a", "320k", "-movflags", "+faststart", OUT / "trailer.mp4"]
    subprocess.run(command, env=capture.tools(), check=True)
    print(f"Trailer de {total / RATE:.1f} s dans {OUT}")


def scene(world, width, shift):
    """Le decor d'un monde, sur toute la hauteur de la miniature."""
    image = load(f"background/{world}_sky.png").resize((width, 270), Image.NEAREST)
    for layer in ("far", "mid", "near"):
        store.put(image, load(f"background/{world}_{layer}.png"), -shift, 20)
    return grow(image, 4)


def thumbnail():
    """Tout le jeu d'un coup d'oeil : six mondes en eventail, les boss, et Kitsu."""
    image = Image.new("RGBA", SIZE)
    worlds = [("haunted", 60), ("desert", 40), ("ice", 120), ("candy", 90), ("neon", 60), ("castle", 130)]
    lean, step = 220, (SIZE[0] + 220) / len(worlds)
    for index, (world, shift) in enumerate(worlds):
        left = round(index * step)
        wide = round(step) + lean
        shape = [(lean, 0), (wide, 0), (wide - lean, SIZE[1]), (0, SIZE[1])]
        mask = Image.new("L", (wide // 4 * 4, SIZE[1]))
        ImageDraw.Draw(mask).polygon(shape, 255)
        strip = scene(world, wide // 4, shift).crop((0, 0, *mask.size))
        image.paste(strip, (left - lean, 0), mask)
    draw = ImageDraw.Draw(image)
    for index in range(1, len(worlds)):
        x = round(index * step)
        for width, color in ((22, SHADOW), (10, ORANGE)):
            draw.line((x, 0, x - lean, SIZE[1]), color, width)
    store.stand(image, store.KRAKEN, 6, 300, 900)
    store.stand(image, store.GIANT, 13, 1600, 950)
    store.crowd(image, [
        (store.BEE, 5, 150, 370), (store.BEETLE, 8, 330, 1070), (store.CAPTAIN, 8, 1700, 1070),
        (store.JELLY, 7, 1390, 1070), (store.SLIME, 7, 70, 1075), (store.BUNNY, 6, 600, 1075),
        (store.PIRATE, 6, 1200, 1075), (store.PENGUIN, 6, 740, 1075),
    ])
    store.stand(image, store.JUMP, 19, 950, 960)
    add_logo(image, 8, 40)
    image.convert("RGB").save(OUT / "trailer_thumbnail.png")


def main():
    names = sys.argv[1:] or [shot[0] for shot in plan()]
    if names not in (["montage"], ["miniature"]):
        film(names)
    if names != ["miniature"]:
        edit()
    thumbnail()


if __name__ == "__main__":
    main()
