"""Filme et monte le trailer de la page Steam, en anglais, dans
target/steam/store : trailer.mp4 et trailer_thumbnail.png (voir docs/steam.md).

    generate_trailer.py               filme tout, puis monte
    generate_trailer.py kuro tree     refilme ces plans, puis monte
    generate_trailer.py montage       monte seulement

Kitsu joue pour de vrai (voir src/capture.rs). Les coupes tombent sur les temps
de la musique de la prairie. A ce rythme, le jeu ne peut pas s'enregistrer
lui-meme : il note ses bruits, et on remet ici les memes fichiers a leur place."""
import subprocess
import sys

import numpy as np
from PIL import Image

import capture
from generate_store import HERO, KURO, OUT, add_logo, scenery, shine, stand

CLIPS = capture.HOME / "clips"
SHEETS = capture.HOME / "sheets"
RATE = 60
SOUND = 48000
TEMPO = 132
MUSIC = "assets/sounds/levels/1"
# Le dernier plan, en temps de musique.
TITLE = 9
# L'image de la miniature : le plan, et l'instant depuis son debut.
THUMBNAIL = ("snowball", 2.6)

# Nom : sa duree en temps de musique, quand il commence dans le niveau, sa
# fiche, et les fichiers a mettre en place.
SHOTS = {
    # La prairie : ecraser, foncer, sauter de mur en mur.
    "stomp": (6, 0.3, {
        "level": 1, "at": [76, 2.5],
        "keys": [[0.2, 4, "ArrowRight"], [0.3, 0.7, "Space"], [1.75, 1.8, "KeyE"]],
    }, None),
    "wall": (6, 0.3, {
        "level": 1, "at": [109, 2.5],
        "keys": [
            [0.2, 0.97, "ArrowRight"], [0.5, 0.64, "Space"], [0.95, 1.4, "Space"],
            [0.97, 1.07, "ArrowLeft"], [1.15, 4, "ArrowRight"], [2.0, 2.45, "Space"],
        ],
    }, None),
    # Sept mondes.
    "lava": (4, 1.25, {
        "level": 3, "at": [51, 2.5],
        "path": [[53.5, 2.5], [60, 4.5], [67.5, 6.5], [74.5, 5.5], [80, 2.5]],
    }, None),
    "ice": (4, 2.0, {"level": 5, "at": [3, 2.5], "robot": 70}, None),
    "clouds": (4, 1.8, {"level": 7, "at": [27, 2.5], "robot": 70}, None),
    "candy": (4, 0.95, {"level": 10, "at": [56, 2.5], "robot": 120}, None),
    "abyss": (6, 1.0, {"level": 11, "at": [42, 7], "path": [[49, 9.3], [63, 9.3]]}, None),
    "neon": (4, 0.9, {"level": 12, "at": [72, 11.5], "robot": 130}, None),
    "galleon": (6, 0.8, {"level": 15, "at": [262, 5.5], "robot": 390}, None),
    # Les pouvoirs.
    "wolf": (8, 2.5, {"level": 6, "at": [66, 10.5], "gifts": ["wolf"], "robot": 130}, None),
    "tanuki": (6, 1.2, {
        "level": 10, "at": [9, 2.5], "gifts": ["tanuki"], "robot": 60,
        "keys": [[0.6, 0.8, "Space"]],
    }, None),
    "wings": (6, 1.0, {"level": 7, "at": [34, 2.5], "gifts": ["wings"], "robot": 130}, None),
    "fire": (6, 0.8, {
        "level": 6, "at": [75, 10.5], "gifts": ["fox"], "robot": 130,
        "keys": [[t, t + 0.1, "KeyF"] for t in (1.0, 1.4, 1.8, 2.2)],
    }, None),
    # Les poursuites.
    "snowball": (8, 7.2, {"level": 5, "at": [192, 38.5], "robot": 290}, None),
    "tower": (6, 3.6, {
        "level": 3, "at": [204, 15.5], "wait": 1.2,
        "path": [[209.4, 15.5], [203.5, 18.5], [198.5, 21.5], [204.5, 24.5]],
        "keys": [[5.15, 5.2, "KeyE"]],
    }, None),
    "tree": (8, 3.2, {"level": 6, "at": [403, 2.5], "robot": 500}, None),
    # Les boss.
    "kraken": (6, 6.1, {"level": 11, "at": [522, 2.5], "robot": 530, "fight": 7}, None),
    "captain": (6, 4.8, {"level": 15, "at": [397, 5.5], "robot": 403, "fight": 7}, None),
    "kuro": (6, 4.2, {"level": 13, "at": [518, 2.5], "robot": 524, "fight": 7}, None),
    # L'editeur : deux traits de blocs, puis l'essai.
    "editor": (12, 1.0, {
        "screen": "editor", "path": [[8, 6.5], [11.5, 7.5], [16, 9.5], [27.5, 10.5]], "keys": [[3.1, 3.2, "Tab"]],
        "mouse": [
            [0, 900, 640, False], [1.2, 1130, 610, False], [1.25, 1130, 610, True],
            [1.8, 1290, 610, True], [1.85, 1290, 610, False], [2.1, 1370, 500, False],
            [2.15, 1370, 500, True], [2.7, 1570, 500, True], [2.75, 1570, 500, False],
        ],
    }, capture.EDITOR),
}


def frames(beats):
    return round(beats * 60 / TEMPO * RATE)


def timing():
    """La premiere image de chaque plan, puis celle du logo, et la fin."""
    beats = np.cumsum([0] + [shot[0] for shot in SHOTS.values()] + [TITLE])
    return [frames(beat) for beat in beats]


def film(names):
    CLIPS.mkdir(parents=True, exist_ok=True)
    capture.build()
    cuts = timing()
    sheets = {}
    for name in names:
        index = list(SHOTS).index(name)
        _, start, sheet, files = SHOTS[name]
        end = start + (cuts[index + 1] - cuts[index]) / RATE
        clip = {"from": start, "to": end, "path": str(CLIPS / f"{name}.mkv")}
        sheets[name] = ({**sheet, "film": clip, "end": end}, files)
    for name, log in capture.play_all(sheets).items():
        (CLIPS / f"{name}.log").write_text(log)


def title(count):
    """Kitsu et Kuro, et le logo qui tombe en place. Chaque pas est un pixel
    entier du logo."""
    scale = 9
    size = (1920, 1080)
    back = scenery(size, 4, 920, orb=0.5)
    stand(back, HERO, 16, 480, 930)
    stand(back, KURO, 8, 1440, 930)
    shine(back, 960, 760, 200, 8)
    still = Image.new("RGBA", size)
    add_logo(still, scale, 90)
    for index in range(count):
        fall = max(0.0, 1 - index / 18)
        bounce = 3 * np.sin((index - 18) / 5) if 18 < index < 18 + 5 * np.pi else 0
        up = scale * round(60 * fall**2 + bounce)
        image = back.copy()
        image.alpha_composite(still.crop((0, up, *size)) if up else still)
        light = min(1.0, (count - index - 1) / 45)
        image = image.convert("RGB")
        yield image if light == 1 else image.point(lambda value: round(value * light))


def decode(path):
    command = ["ffmpeg", "-v", "error", "-i", path, "-f", "f32le", "-ac", "2", "-ar", str(SOUND), "-"]
    done = subprocess.run(command, env=capture.tools(), capture_output=True, check=True)
    return np.frombuffer(done.stdout, np.float32).reshape(-1, 2)


def mix(cuts):
    total = cuts[-1] * SOUND // RATE
    sound = np.zeros((total, 2), np.float32)
    names = list(SHOTS)
    at = {name: cuts[index] * SOUND // RATE for index, name in enumerate(names)}
    end = cuts[-2] * SOUND // RATE
    # Comme dans le jeu, la musique se presse, puis s'inquiete face aux boss.
    sound += 0.6 * decode(f"{MUSIC}.ogg")[:total]
    layers = [("rush", at["lava"], at["kraken"]), ("danger", at["kraken"], at["editor"])]
    for layer, start, stop in layers:
        sound[start:stop] += 0.5 * decode(f"{MUSIC}_{layer}.ogg")[start:stop]
    cache = {}
    effects = []
    for name in names:
        start = SHOTS[name][1]
        for line in (CLIPS / f"{name}.log").read_text().splitlines():
            if line.startswith("SON "):
                time, path, volume, speed, side = line.split()[1:]
                when = at[name] + round((float(time) - start) * SOUND)
                stop = at[name] + (cuts[names.index(name) + 1] - cuts[names.index(name)]) * SOUND // RATE
                # Ce qui a commence avant la coupe ne s'entend pas.
                if at[name] <= when < stop:
                    effects.append((when, stop, path, float(volume), float(speed), float(side)))
    effects.append((end + SOUND * 18 // RATE, total, "sounds/medal.ogg", 0.7, 1.0, 0.0))
    for when, stop, path, volume, speed, side in effects:
        if path not in cache:
            cache[path] = decode(f"assets/{path}")
        wave = cache[path]
        places = np.arange(0, len(wave) - 1, speed)
        wave = np.stack([np.interp(places, np.arange(len(wave)), wave[:, ear]) for ear in (0, 1)], 1)
        wave = wave * volume * np.array([min(1, 1 - side), min(1, 1 + side)])
        # Le bruit deborde un peu sur le plan suivant, puis s'eteint.
        tail = SOUND // 5
        length = min(len(wave), stop + tail - when, total - when)
        wave = wave[:length]
        late = np.arange(when, when + length) - stop
        wave = wave * np.clip(1 - late / tail, 0, 1)[:, None]
        sound[when : when + length] += wave.astype(np.float32)
    # Le fondu de la fin, et rien qui sature.
    fade = round(2.5 * SOUND)
    sound[-fade:] *= np.linspace(1, 0, fade, dtype=np.float32)[:, None] ** 1.5
    return np.tanh(sound * 1.7) * 0.87


def edit():
    cuts = timing()
    mix(cuts).astype(np.float32).tofile(CLIPS / "sound.raw")
    command = ["ffmpeg", "-y", "-v", "error", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", "1920x1080"]
    command += ["-r", str(RATE), "-i", "-", "-c:v", "libx264rgb", "-qp", "0", "-preset", "ultrafast"]
    camera = subprocess.Popen([*command, CLIPS / "title.mkv"], env=capture.tools(), stdin=subprocess.PIPE)
    for image in title(cuts[-1] - cuts[-2]):
        camera.stdin.write(image.tobytes())
    camera.stdin.close()
    assert camera.wait() == 0
    (CLIPS / "list.txt").write_text("".join(f"file '{name}.mkv'\n" for name in [*SHOTS, "title"]))
    command = ["ffmpeg", "-y", "-v", "error", "-f", "concat", "-i", CLIPS / "list.txt"]
    command += ["-f", "f32le", "-ac", "2", "-ar", str(SOUND), "-i", CLIPS / "sound.raw"]
    command += ["-vf", "scale=out_color_matrix=bt709:out_range=tv:flags=accurate_rnd,format=yuv420p"]
    command += ["-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709"]
    command += ["-c:v", "libx264", "-preset", "slow", "-profile:v", "high", "-r", str(RATE)]
    command += ["-b:v", "22M", "-maxrate", "40M", "-bufsize", "44M", "-g", "60"]
    command += ["-c:a", "aac", "-b:a", "320k", "-movflags", "+faststart", OUT / "trailer.mp4"]
    subprocess.run(command, env=capture.tools(), check=True)
    name, time = THUMBNAIL
    command = ["ffmpeg", "-y", "-v", "error", "-ss", str(time), "-i", CLIPS / f"{name}.mkv"]
    command += ["-frames:v", "1", "-pix_fmt", "rgb24", OUT / "trailer_thumbnail.png"]
    subprocess.run(command, env=capture.tools(), check=True)
    print(f"Trailer de {cuts[-1] / RATE:.1f} s dans {OUT}")


def main():
    names = sys.argv[1:] or list(SHOTS)
    if names != ["montage"]:
        film(names)
    edit()


if __name__ == "__main__":
    main()
