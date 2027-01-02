"""Filme, fait parler et monte le devlog, en francais (fr) ou en anglais (en),
dans devlog/devlog_fr.mp4 et devlog/devlog_en.mp4, avec ses sous-titres.

    generate_devlog.py fr film               filme tous les plans
    generate_devlog.py en film badger mole   refilme ces plans
    generate_devlog.py fr voix               la voix (voir devlog/voice.py)
    generate_devlog.py fr montage            monte la video

Le texte et ses images sont dans devlog/script.py, et sa traduction dans
devlog/english.py. Kitsu joue pour de vrai, comme pour le trailer (voir
capture.py)."""
import hashlib
import json
import re
import subprocess
import sys
import textwrap
from concurrent.futures import ProcessPoolExecutor, ThreadPoolExecutor
from functools import cache
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont
from pygments.lexers import get_lexer_for_filename
from pygments.token import Token

import capture
from generate_store import add_logo, title_card
from generate_tiktok import CREAM, DARK, GOLD, ORANGE, PURPLE, SHADOW, SHOTS as TALL, START, STORM, WIDE, line, taps
from generate_trailer import caption, decode, title

sys.path.insert(0, "devlog")
from script import chapters
from english import WORDS

LANGUAGE = "en" if "en" in sys.argv else "fr"
FRENCH = LANGUAGE == "fr"
WORK = Path("target/devlog")
CLIPS = WORK / f"clips_{LANGUAGE}"
SETTINGS = {**capture.SETTINGS, "language": "french" if FRENCH else "english", "resolution": WIDE}

HILLS = {**capture.SUNNY_HILLS, "name": "Mes collines" if FRENCH else "Sunny Hills"}
EDITOR = {"levels/level_1.json": HILLS}


def small(name, theme, floor):
    """Un petit niveau plat, pour un seul ennemi."""
    rows = ["." * 60] * 12 + [floor.ljust(56, ".") + "F...", "#" * 60, "#" * 60]
    return {"levels/level_1.json": {"name": name, "theme": theme, "tiles": rows}}


def click(time, x, y):
    return [[time - 0.3, x, y, False], [time, x, y, True], [time + 0.08, x, y, False]]


# Nom : la duree filmee, la fiche, et les sauvegardes a mettre en place.
SHOTS = {
    "badger": (9, {"screen": "editor", "keys": [
        [1.2, 1.3, "Tab"], [1.9, 2.5, "ArrowRight"], *taps("ArrowDown", *[3.2 + 0.3 * i for i in range(18)])]},
        small("Le blaireau" if FRENCH else "The Badger", "castle", "......P..............¢")),
    "mole": (8, {"screen": "editor", "keys": [
        [1.2, 1.3, "Tab"], [1.9, 2.9, "ArrowRight"], [3.4, 6.5, "ArrowLeft"]]},
        small("La taupe" if FRENCH else "The Mole", "meadow", "..........P.........£")),
    "fall": (5, {"level": 2, "at": [30, 3.5], "keys": [[0.5, 5, "ArrowRight"]]}, {}),
    "editor": (9, TALL["editor"][1], EDITOR),
    "whale": (6, TALL["island"][1], {}),
    "sunset": (7, {"level": 4, "at": [98, 2.5], "robot": 170}, {}),
    "diagnostic": (16, {"level": 1, "at": [76, 2.5], "robot": 200, "keys": [
        [0.9, 1.2, "SuperLeft"], [1.0, 1.1, "KeyT"]]}, {}),
    # Rectangle, puis remplir en briques, puis deplacer les pieces, puis la gomme.
    "tools": (11, {"screen": "editor", "mouse": [
        [0, 900, 640, False], *click(1.0, 1280, 1015), [1.6, 1320, 560, False], [1.65, 1320, 560, True],
        [2.5, 1560, 690, True], [2.55, 1560, 690, False], *click(3.3, 480, 1015), *click(3.9, 1405, 1015),
        *click(4.7, 1440, 620), *click(5.6, 1532, 1015), [6.2, 990, 460, False], [6.25, 990, 460, True],
        [6.9, 1170, 520, True], [6.95, 1170, 520, False], [7.3, 1080, 490, False], [7.35, 1080, 490, True],
        [8.2, 1080, 330, True], [8.25, 1080, 330, False], *click(9.0, 1658, 1015),
        [9.6, 1330, 590, False], [9.65, 1330, 590, True], [10.6, 1560, 590, True], [10.65, 1560, 590, False]]}, EDITOR),
    "families": (11, {"screen": "editor", "mouse": [
        [0, 900, 640, False], *[move for i in range(1, 13) for move in click(0.8 * i, 70, 126 + 65 * i)]]}, EDITOR),
    "check": (12, {"screen": "editor", "mouse": [[0, 900, 640, False], *click(1.2, 1670, 40), *click(2.2, 1650, 385), [3.2, 1200, 300, False]]}, EDITOR),
}
# L'atelier, avec quelques niveaux.
SHELF = [HILLS, *(SHOTS[name][2]["levels/level_1.json"] for name in ("badger", "mole")),
         {**STORM, "name": "La tempête" if FRENCH else "Storm"}]
SHOTS["levels"] = (11, {"screen": "levels", "keys": taps("ArrowRight", 2.5, 4.5, 6.5)},
                   {f"levels/level_{index}.json": level for index, level in enumerate(SHELF, 1)})
# Ceux-la sont trop courts pour leur phrase.
LONGER = {"candy": 6, "map": 7, "medal": 5.5, "rope": 7.5, "hills": 6, "woods": 9, "look_rainbow": 5.5, "abyss": 6, "tanuki": 7, "desert": 8}
for name, (end, sheet, _, files) in TALL.items():
    SHOTS.setdefault(name, (LONGER.get(name, end), sheet, files))


def film(names):
    CLIPS.mkdir(parents=True, exist_ok=True)
    capture.build()

    def shoot(name):
        end, sheet, files = SHOTS[name]
        files = dict(files)
        settings = {**SETTINGS, **files.pop("settings", {})}
        reel = {"from": START, "to": end, "path": str(CLIPS / f"{name}.mkv")}
        log = capture.play(f"devlog_{LANGUAGE}_{name}", {**sheet, "film": reel, "end": end}, {**files, "settings.json": settings})
        (CLIPS / f"{name}.log").write_text(log)

    with ThreadPoolExecutor(capture.AT_ONCE) as pool:
        jobs = {name: pool.submit(shoot, name) for name in names}
    lost = {name: job.exception() for name, job in jobs.items() if job.exception()}
    for name, error in lost.items():
        print(f"Plan rate : {name} : {str(error)[-300:]}")


# --- Le montage ---

RATE, SOUND, SIZE = 60, 48000, (1920, 1080)
OUT = Path("devlog")
SEGMENTS = WORK / f"segments_{LANGUAGE}"
# A augmenter quand le dessin d'un plan change : tout se remonte.
VERSION = 1
# Le silence entre deux phrases, et avant la premiere d'un chapitre.
REST, BREATH = 0.4, 1.0
# Combien de temps reste le titre d'un chapitre.
SIGN = 3.4
# La musique de chaque chapitre.
SONGS = ["1", "2", "8", "10", "7", "12", "4", "14", "credits"]
# La musique pendant la voix, puis entre les phrases ; les bruits du jeu.
UNDER, ALONE, NOISES = 0.1, 0.24, 0.16
MENLO = "/System/Library/Fonts/Menlo.ttc"
INK, GUTTER, PAPER, BAR = (212, 212, 220), (96, 92, 120), (30, 29, 40), (43, 41, 56)
COLORS = [(Token.Comment, (122, 138, 122)), (Token.Literal.String, (152, 195, 121)), (Token.Keyword, (240, 150, 90)),
          (Token.Literal.Number, (110, 190, 220)), (Token.Name.Function, (97, 175, 239)),
          (Token.Name.Class, (229, 192, 123)), (Token.Name.Decorator, (229, 192, 123)),
          (Token.Name.Builtin, (110, 190, 220)), (Token.Operator, (200, 160, 220))]
# Les images d'un script : le fichier, la case, le zoom, et les poses a jouer.
POSES = {
    "hero.png": ((36, 24), 14, [(0, range(9, 21))]),
    "bosses.png": ((50, 50), 6, [(row, range(8)) for row in range(5)]),
    "foes.png": ((26, 26), 7, [(row, range(8)) for row in range(9)]),
    "mole.png": ((30, 30), 16, [(0, range(6, 15))]),
    "bomber.png": ((34, 46), 11, [(0, [0, 1, 2, 3, 4, 5, 6, 7, 6, 7])]),
    "bomb.png": ((20, 20), 9, [(0, range(8))]),
}


def timeline():
    """Tout le film, en images : les phrases, les plans, et les chapitres."""
    takes = json.loads((WORK / f"takes_{LANGUAGE}.json").read_text())
    now, speech, shots, marks = 0, [], [], []
    for title, scenes in chapters(LANGUAGE):
        marks.append((now, title))
        for index, (text, what) in enumerate(scenes):
            first = now
            if text:
                lead = BREATH if index == 0 and title else 0.15 if index else 0.3
                wave = read_take(takes[text])
                speech.append((now / RATE + lead, wave, text))
                last = BREATH if index == len(scenes) - 1 else REST
                now += round((lead + len(wave) / SOUND + last) * RATE)
            else:
                now += round(what[1] * RATE)
                what = [("clip", 1, clip, start, label) for clip, start, label in LAYERS] if what[0] == "layers" else [what]
            total, done = sum(part[1] for part in what), 0
            for part in what:
                begin = first + round((now - first) * done / total)
                done += part[1]
                shots.append((part, begin, first + round((now - first) * done / total)))
    return speech, shots, marks, now


def write(text):
    """Ce qui s'ecrit dans l'image, dans la bonne langue."""
    return text if FRENCH else WORDS[text]


LAYERS = [("woods", 0.3, "LA MUSIQUE SEULE"), ("gobble", 2.0, "UN DANGER : LES TAMBOURS"), ("abyss", 0.4, "SOUS L'EAU")]


def read_take(path):
    """Sans le silence du debut et de la fin."""
    wave = decode(path)[:, 0]
    loud = np.flatnonzero(np.abs(wave) > 0.02 * np.abs(wave).max())
    wave = wave[max(0, loud[0] - SOUND // 50): loud[-1] + SOUND // 8].copy()
    fade = SOUND // 100
    wave[:fade] *= np.linspace(0, 1, fade)
    wave[-fade:] *= np.linspace(1, 0, fade)
    # Toutes les phrases au meme volume.
    power = np.sqrt(np.mean(wave[np.abs(wave) > 0.05 * np.abs(wave).max()] ** 2))
    return wave * 0.17 / power


@cache
def backdrop():
    image = Image.new("RGB", SIZE, PURPLE)
    draw = ImageDraw.Draw(image)
    for y in range(0, SIZE[1], 40):
        for x in range((y // 40 % 2) * 40, SIZE[0], 80):
            draw.rectangle((x + 15, y + 15, x + 24, y + 24), DARK)
    return image


def frame(draw, left, top, right, low):
    for edge, color in ((16, SHADOW), (12, ORANGE), (4, SHADOW)):
        draw.rectangle((left - edge, top - edge, right + edge, low + edge), color)


def tint(kind):
    return next((color for parent, color in COLORS if kind in parent), INK)


def page(path, first, count, mark, width):
    """Le code, en une longue image, et la bande a surligner."""
    lines = Path(path).read_text().split("\n")
    start = next(index for index, line in enumerate(lines) if first in line)
    start = max(0, start - 2)
    font, step = ImageFont.truetype(MENLO, 23), 34
    shown = max(count, 24) + 8
    image = Image.new("RGB", (width, step * shown), PAPER)
    draw = ImageDraw.Draw(image)
    bold = None
    if mark:
        words, rows = mark
        top = next(index for index in range(start, len(lines)) if words in lines[index]) - start
        bold = (top * step, (top + rows) * step)
    wide = font.getlength("m")
    row = column = 0
    lexer = get_lexer_for_filename(path, stripnl=False)
    for kind, text in lexer.get_tokens("\n".join(lines[start:start + shown])):
        for index, piece in enumerate(text.split("\n")):
            if index:
                row, column = row + 1, 0
            if row < shown:
                draw.text((92 + column * wide, row * step + 4), piece, tint(kind), font)
            column += len(piece)
    for row in range(min(shown, len(lines) - start)):
        draw.text((70, row * step + 4), str(start + row + 1), GUTTER, font, "ra")
    return image, bold


def window(image, path, left, top, right, low):
    """Une fenetre d'editeur de code, dessinee ici ; le code, lui, est le vrai."""
    draw = ImageDraw.Draw(image)
    frame(draw, left, top, right, low)
    draw.rectangle((left, top, right, low), PAPER)
    draw.rectangle((left, top, right, top + 56), BAR)
    for index, color in enumerate([(255, 95, 86), (255, 189, 46), (39, 201, 63)]):
        draw.ellipse((left + 20 + 30 * index, top + 19, left + 38 + 30 * index, top + 37), color)
    font = ImageFont.truetype(MENLO, 22)
    wide = font.getlength(path) + 40
    draw.rectangle((left + 130, top + 8, left + 130 + wide, top + 56), PAPER)
    draw.rectangle((left + 130, top + 6, left + 130 + wide, top + 9), ORANGE)
    draw.text((left + 150, top + 20), path, INK, font)


def scrolled(image, sheet, bold, box, index, count):
    """Le code glisse doucement, et la bande s'allume."""
    left, top, right, low = box
    tall = low - top
    slide = min(5 * 34, sheet.height - tall)
    if bold:
        # Ce qu'on surligne reste a l'ecran.
        slide = max(0, min(slide, bold[0] - 34))
    ease = index / max(1, count)
    up = round(slide * ease * ease * (3 - 2 * ease))
    part = sheet.crop((0, up, right - left, up + tall))
    light = min(1, max(0, (index - 30) / 20))
    if bold and light:
        glow = Image.new("RGB", (right - left, bold[1] - bold[0]), (255, 180, 60))
        place = (0, bold[0] - up)
        under = part.crop((0, place[1], right - left, place[1] + glow.height))
        part.paste(Image.blend(under, glow, 0.2 * light), place)
        ImageDraw.Draw(part).rectangle((0, place[1], 5, place[1] + glow.height), ORANGE)
    image.paste(part, (left, top))


def code_frames(count, path, first, lines, mark):
    box = (80, 150, 1840, 1010)
    base = backdrop().copy()
    window(base, path, *box)
    draw = ImageDraw.Draw(base)
    # Les vrais voisins du fichier, a gauche.
    font, here = ImageFont.truetype(MENLO, 20), Path(path)
    near = sorted(file.name for file in here.parent.iterdir() if file.suffix in (".rs", ".py", ".toml", ".md"))
    at = max(0, min(near.index(here.name) - 8, len(near) - 23))
    draw.rectangle((80, 206, 400, 1010), (36, 34, 47))
    for row, name in enumerate(near[at:at + 23]):
        y = 220 + 34 * row
        if name == here.name:
            draw.rectangle((80, y - 4, 400, y + 29), (72, 58, 84))
        draw.text((104, y), name[:23], INK if name == here.name else (140, 136, 160), font)
    sheet, bold = page(path, first, lines, mark, 1440)
    for index in range(count):
        image = base.copy()
        scrolled(image, sheet, bold, (400, 206, 1840, 1010), index, count)
        yield image


def duo_frames(count, path, first, sheets):
    base = backdrop().copy()
    window(base, path, 60, 150, 1160, 1010)
    draw = ImageDraw.Draw(base)
    frame(draw, 1230, 150, 1860, 1010)
    draw.rectangle((1230, 150, 1860, 1010), (62, 62, 92))
    source, bold = page(path, first, 23, None, 1100)
    poses = []
    for name in sheets:
        (wide, tall), zoom, rows = POSES[name]
        sheet = Image.open(f"assets/{name}").convert("RGBA")
        for row, columns in rows:
            cells = [sheet.crop((c * wide, row * tall, (c + 1) * wide, (row + 1) * tall)) for c in columns]
            poses.append([cell.resize((wide * zoom, tall * zoom), Image.NEAREST) for cell in cells])
    across = 1 if len(poses) < 3 else 2 if len(poses) < 7 else 3
    down = -(-len(poses) // across)
    for index in range(count):
        image = base.copy()
        scrolled(image, source, bold, (60, 206, 1160, 1010), index, count)
        for place, cells in enumerate(poses):
            cell = cells[index // 7 % len(cells)]
            x = 1230 + 630 * (2 * (place % across) + 1) // (2 * across) - cell.width // 2
            y = 150 + 860 * (2 * (place // across) + 1) // (2 * down) - cell.height // 2
            image.paste(cell, (x, y), cell)
        yield image


def center(draw, text, y, color, size):
    font = line(size)
    draw.fontmode = "1"
    draw.text((960, y + size), text, SHADOW, font, "mm")
    draw.text((960, y), text, color, font, "mm")


def listen_frames(count, sounds):
    """La forme de chaque bruit, et ou on en est."""
    turn = count / len(sounds)
    waves = [np.abs(decode(f"assets/sounds/{name}.ogg")).max(1) for name, _ in sounds]
    for index in range(count):
        which = min(int(index / turn), len(sounds) - 1)
        late = (index - which * turn) / RATE
        image = backdrop().copy()
        draw = ImageDraw.Draw(image)
        center(draw, sounds[which][1], 300, CREAM, 12)
        center(draw, f"assets/sounds/{sounds[which][0]}.ogg", 420, GOLD, 4)
        wave = waves[which]
        bars = [part.max() for part in np.array_split(wave, 80)]
        most = max(bars)
        for bar, height in enumerate(bars):
            x, tall = 240 + bar * 18, max(4, round(height / most * 190))
            heard = bar / 80 * len(wave) / SOUND < late
            draw.rectangle((x, 720 - tall, x + 11, 720 + tall), ORANGE if heard else (92, 78, 122))
        yield image


def image_frames(count, path):
    """Une image entiere, encadree, qui s'approche doucement."""
    picture = Image.open(path).convert("RGB")
    for index in range(count):
        zoom = min(1700 / picture.width, 960 / picture.height) * (0.95 + 0.05 * index / count)
        wide, tall = round(picture.width * zoom), round(picture.height * zoom)
        left, top = (SIZE[0] - wide) // 2, (SIZE[1] - tall) // 2
        image = backdrop().copy()
        frame(ImageDraw.Draw(image), left, top, left + wide, top + tall)
        image.paste(picture.resize((wide, tall), Image.BILINEAR), (left, top))
        yield image


def steam_frames(count):
    """La liste de souhaits : le bouton s'enfonce, et le coeur se remplit."""
    back = title_card().convert("RGBA")
    add_logo(back, 8, 50)
    for index in range(count):
        image = back.copy()
        draw = ImageDraw.Draw(image)
        done = index > min(150, count // 2)
        press = 8 if done and index < min(150, count // 2) + 8 else 0
        top = 770 + press
        frame(draw, 430, top, 1490, top + 210)
        draw.rectangle((430, top, 1490, top + 210), PURPLE)
        draw.rectangle((450, top + 16, 1470, top + 126), (70, 140, 60) if done else (92, 78, 122))
        center(draw, write("DANS MA LISTE !" if done else "+ LISTE DE SOUHAITS"), top + 66, CREAM, 7)
        center(draw, write("BIENTÔT SUR STEAM"), top + 165, GOLD, 5)
        yield image.convert("RGB")


@cache
def arrow():
    """La souris : le jeu ne la dessine pas dans ses captures."""
    image = Image.new("RGBA", (30, 42))
    ImageDraw.Draw(image).polygon([(2, 2), (2, 34), (10, 27), (16, 40), (22, 37), (16, 25), (27, 25)], "white", "black", 2)
    return image


def clip_frames(count, name, start):
    """Un plan ou l'on voit la souris."""
    mouse = SHOTS[name][1]["mouse"]
    times = [point[0] for point in mouse]
    command = ["ffmpeg", "-v", "error", "-ss", f"{fit(name, start, count):.4f}", "-i", CLIPS / f"{name}.mkv"]
    command += ["-frames:v", str(count), "-f", "rawvideo", "-pix_fmt", "rgb24", "-"]
    film = subprocess.Popen(command, env=capture.tools(), stdout=subprocess.PIPE)
    image = None
    for index in range(count):
        data = film.stdout.read(SIZE[0] * SIZE[1] * 3)
        image = Image.frombytes("RGB", SIZE, data) if data else image
        now = fit(name, start, count) + START + index / RATE
        x, y = (round(float(np.interp(now, times, [point[side] for point in mouse]))) for side in (1, 2))
        shown = image.copy()
        if "Tab" not in str(SHOTS[name][1]) or now < 5.3:
            shown.paste(arrow(), (x, y), arrow())
        yield shown
    film.stdout.close()
    film.wait()


@cache
def length(name):
    command = ["ffprobe", "-v", "error", "-show_entries", "format=duration", "-of", "csv=p=0", CLIPS / f"{name}.mkv"]
    return float(subprocess.run(command, env=capture.tools(), capture_output=True, check=True).stdout)


def fit(name, start, count):
    """Le debut du plan dans son fichier : plus tot s'il est trop court."""
    return max(0.0, min(start - START, length(name) - count / RATE - 0.05))


def segment(job):
    """Filme un morceau du montage, avec le titre du chapitre s'il en a un."""
    index, part, count, sign = job
    kind, _, *what = part
    path = SEGMENTS / f"{index:03}.mp4"
    # Deja monte, et rien n'a change.
    sources = [CLIPS / f"{what[0]}.mkv"] if kind == "clip" else [Path(what[0])] if kind in ("code", "duo", "image") else []
    dates = [source.stat().st_mtime for source in sources]
    mark = repr((what, count, sign and (sign[1], sign[2], sign[0].tobytes()[::97]), dates, VERSION))
    mark = hashlib.md5(mark.encode()).hexdigest()
    note = path.with_suffix(".txt")
    if path.exists() and note.exists() and note.read_text() == mark:
        return path
    command = ["ffmpeg", "-y", "-v", "error"]
    frames = None
    if kind == "clip" and not SHOTS[what[0]][1].get("mouse"):
        name, start, *label = what
        command += ["-ss", f"{fit(name, start, count):.4f}", "-i", CLIPS / f"{name}.mkv"]
        if label:
            sign = (caption(write(label[0]), "menu"), 0, "down")
    else:
        frames = {"code": code_frames, "duo": duo_frames, "listen": listen_frames, "image": image_frames,
                  "steam": steam_frames, "clip": clip_frames,
                  "title": title}[kind](count, *what)
        command += ["-f", "rawvideo", "-pix_fmt", "rgb24", "-s", "1920x1080", "-r", str(RATE), "-i", "-"]
    look = f"[0:v]fps={RATE},tpad=stop_mode=clone:stop_duration=3,setpts=N/{RATE}/TB"
    if sign:
        picture, late, way = sign
        picture.save(SEGMENTS / f"{index:03}.png")
        command += ["-i", SEGMENTS / f"{index:03}.png"]
        away = -1 if way == "up" else 1
        slide = f"{away}*6*round(28*pow(max(0\\,1-(n+{late})/12)\\,2))"
        end = round(SIGN * RATE) - late if way == "up" else count
        look += f"[v];[v][1:v]overlay=x=0:y={slide}:format=gbrp:enable=lt(n\\,{end})"
    look += f",trim=end_frame={count},scale=out_color_matrix=bt709:out_range=tv,setsar=1,format=yuv420p[o]"
    command += ["-filter_complex", look, "-map", "[o]", "-c:v", "libx264", "-preset", "fast", "-crf", "17"]
    command += ["-profile:v", "high", "-g", "60", "-bf", "2", "-r", str(RATE), "-video_track_timescale", "15360"]
    command += ["-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709", path]
    with subprocess.Popen(command, env=capture.tools(), stdin=subprocess.PIPE if frames else None) as camera:
        if frames:
            for image in frames:
                camera.stdin.write(image.tobytes())
            camera.stdin.close()
    if camera.returncode:
        raise RuntimeError(f"morceau {index} : {part[:4]}")
    note.write_text(mark)
    return path


def muffled(wave):
    """Le filtre du jeu sous l'eau (voir src/muffle.rs) : les aigus s'effacent."""
    spectrum = np.fft.rfft(wave, axis=0)
    pitch = np.fft.rfftfreq(len(wave), 1 / SOUND)
    return 1.25 * np.fft.irfft(spectrum / (1 + (pitch / 480) ** 2)[:, None], len(wave), axis=0)


def add(sound, wave, when):
    wave = wave[: max(0, len(sound) - when)]
    sound[when:when + len(wave)] += wave


def mix(speech, shots, marks, total):
    size = total * SOUND // RATE
    voice = np.zeros((size, 2), np.float32)
    for when, wave, _ in speech:
        add(voice, np.repeat(wave[:, None], 2, 1).astype(np.float32), round(when * SOUND))
    # La musique baisse pendant la voix, et remonte entre les phrases.
    step = SOUND // 100
    talks = np.array([np.abs(voice[at:at + step]).max() > 0.01 for at in range(0, size, step)], float)
    talks = np.convolve(talks, np.ones(70), "same") > 0
    level = np.convolve(np.pad(np.where(talks, UNDER, ALONE), 30, "edge"), np.ones(61) / 61, "valid")
    level = np.interp(np.arange(size), np.arange(len(level)) * step, level).astype(np.float32)[:, None]
    music = np.zeros_like(voice)
    limits = [first for first, _ in marks] + [total]
    for song, first, last in zip(SONGS, limits, limits[1:]):
        path = f"assets/sounds/levels/{song}.ogg"
        count = (last - first) * SOUND // RATE + SOUND // 2
        wave = decode(path)
        wave = np.tile(wave, (count // len(wave) + 1, 1))[:count].copy()
        wave[-SOUND // 2:] *= np.linspace(1, 0, SOUND // 2)[:, None]
        add(music, wave.astype(np.float32), first * SOUND // RATE)
    music *= level
    noises = np.zeros_like(voice)
    for part, first, last in shots:
        begin, stop = first * SOUND // RATE, last * SOUND // RATE
        if part[0] == "listen":
            # Ici, on n'ecoute que les bruits.
            music[begin:stop] *= 0.25
            for index, (name, _) in enumerate(part[2]):
                at = begin + (stop - begin) * index // len(part[2])
                add(noises, 0.6 * decode(f"assets/sounds/{name}.ogg"), at)
        elif part[0] == "clip" and len(part) == 5:
            index = [name for name, *_ in LAYERS].index(part[2])
            head = first - index * (last - first)
            at = 16 * SOUND + (first - head) * SOUND // RATE
            wave = decode("assets/sounds/levels/6.ogg")
            if index == 1:
                wave = wave + decode("assets/sounds/levels/6_danger.ogg")[:len(wave)]
            if index == 2:
                wave = muffled(wave)
            music[begin:stop] = 0.5 * wave[at:at + stop - begin]
        elif part[0] == "clip":
            shift = fit(part[2], part[3], last - first) + START
            for note in (CLIPS / f"{part[2]}.log").read_text().splitlines():
                if note.startswith("SON "):
                    time, path, volume, speed, side = note.split()[1:]
                    at = begin + round((float(time) - shift) * SOUND)
                    if begin <= at < stop:
                        wave = decode(f"assets/{path}")
                        places = np.arange(0, len(wave) - 1, float(speed))
                        wave = np.stack([np.interp(places, np.arange(len(wave)), wave[:, ear]) for ear in (0, 1)], 1)
                        side = float(side)
                        wave = wave * float(volume) * NOISES * np.array([min(1, 1 - side), min(1, 1 + side)])
                        add(noises, wave[: stop - at + SOUND // 5].astype(np.float32), at)
    sound = voice + music + noises
    fade = 2 * SOUND
    sound[-fade:] *= np.linspace(1, 0, fade, dtype=np.float32)[:, None]
    return np.tanh(sound * 1.25) / 1.25


def subtitles(speech):
    """devlog.srt, a donner a YouTube. Une longue phrase se coupe en plusieurs."""
    stamp = lambda time: f"{int(time // 3600):02}:{int(time // 60 % 60):02}:{int(time % 60):02},{int(time % 1 * 1000):03}"
    blocks = []
    for when, wave, text in speech:
        text = re.sub(r"\[.*?\]", "", text)
        # Des morceaux de meme longueur, sans un mot tout seul a la fin.
        fewest = len(textwrap.wrap(text, 84))
        parts = next(cut for width in range(20, 85) if len(cut := textwrap.wrap(text, width)) <= fewest)
        now = when
        for part in parts:
            then = now + len(wave) / SOUND * len(part) / sum(map(len, parts))
            blocks.append(f"{len(blocks) + 1}\n{stamp(now)} --> {stamp(then)}\n{textwrap.fill(part, 44)}\n")
            now = then
    (OUT / f"devlog_{LANGUAGE}.srt").write_text("\n".join(blocks))


def edit(names):
    SEGMENTS.mkdir(parents=True, exist_ok=True)
    speech, shots, marks, total = timeline()
    signs = [(first, caption(text, "top")) for first, text in marks if text]
    jobs = []
    for index, (part, first, last) in enumerate(shots):
        sign = next(((image, first - begin, "up") for begin, image in signs
                     if begin <= first < begin + SIGN * RATE), None)
        jobs.append((index, part, last - first, sign))
        if part[0] == "clip" and (last - first) / RATE > length(part[2]):
            print(f"Trop court, l'image se fige : {part[2]}, il faut {(last - first) / RATE:.1f} s")
    wanted = [job for job in jobs if not names or str(job[0]) in names]
    with ProcessPoolExecutor(5) as pool:
        list(pool.map(segment, wanted))
    mix(speech, shots, marks, total).astype(np.float32).tofile(WORK / f"sound_{LANGUAGE}.raw")
    subtitles(speech)
    (SEGMENTS / "list.txt").write_text("".join(f"file '{job[0]:03}.mp4'\n" for job in jobs))
    command = ["ffmpeg", "-y", "-v", "error", "-f", "concat", "-i", SEGMENTS / "list.txt"]
    command += ["-f", "f32le", "-ac", "2", "-ar", str(SOUND), "-i", WORK / f"sound_{LANGUAGE}.raw", "-map", "0:v", "-map", "1:a"]
    command += ["-c:v", "copy", "-af", "loudnorm=I=-14:TP=-1.5:LRA=11", "-ar", str(SOUND), "-c:a", "aac", "-b:a", "256k"]
    subprocess.run([*command, "-movflags", "+faststart", OUT / f"devlog_{LANGUAGE}.mp4"], env=capture.tools(), check=True)
    print(f"devlog/devlog_{LANGUAGE}.mp4 : {total / RATE:.1f} s, {len(jobs)} plans")
    for first, text in marks:
        print(f"{first // RATE // 60}:{first // RATE % 60:02} {text or ''}")


def main():
    names = [word for word in sys.argv[1:] if word not in ("fr", "en")]
    what, names = (names or ["montage"])[0], names[1:]
    if what == "film":
        film(names or list(SHOTS))
    if what == "voix":
        env = {**capture.tools(), "HF_HOME": str(WORK.absolute() / "models")}
        voice, reread = [WORK / "kyutai/bin/python", "devlog/voice.py"], [WORK / "hear/bin/python", "devlog/reread.py"]
        for command in (voice, reread, [*voice, LANGUAGE, "redo"], reread):
            command = command if "redo" in command else [*command, LANGUAGE]
            subprocess.run(command, env=env, check=True)
    if what == "montage":
        edit(names)


if __name__ == "__main__":
    main()
