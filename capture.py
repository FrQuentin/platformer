"""Lance le mode capture du jeu (voir src/capture.rs), pour les scripts
generate_screenshots.py et generate_trailer.py. Il faut ffmpeg.

Tout se passe dans target/steam/capture : le jeu compile a part, les fiches, et
des sauvegardes neuves. La partie et les reglages du joueur ne bougent pas."""
import json
import os
import shutil
import subprocess
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from queue import Queue

HOME = Path("target/steam/capture")
GAME = HOME / "build/debug/kitsu"
BREW = "/opt/homebrew/bin"
# Combien de jeux a la fois, et la place de chaque fenetre.
AT_ONCE = 3
SLOTS = Queue()
for slot in range(AT_ONCE):
    SLOTS.put(slot)
SETTINGS = {
    "welcomed": True,
    "language": "english",
    "fullscreen": False,
    "resolution": [1920, 1080],
    "vsync": False,
    "fps_limit": 0,
    "show_fps": False,
    "pause_away": False,
    "mute_away": False,
}

# Un niveau fait maison, pour montrer l'editeur. Son nom est en anglais, comme
# le reste des images.
SUNNY_HILLS = {
    "name": "Sunny Hills",
    "theme": "meadow",
    "tiles": [
        "....................................................................................",
        "....................................................................................",
        ".........................o$o........................................................",
        "....................................................................................",
        "....................................................................................",
        ".........................?B4B?......................................................",
        "........ooo.........................................................................",
        "...............................................o$oo......oo.........................",
        ".........................o.H.o.........oo......####...K...........o$$o..............",
        ".......?B?............./######|......................###..........BBBB..............",
        '....................../########|........................mmm.........................',
        "...................../##########|...........TT......................................",
        "...P..........E...../############|..........TT..E.E................R...c..E.....F...",
        "######################################....##############........####################",
        "######################################....##############........####################",
    ],
}
EDITOR = {"levels/level_1.json": SUNNY_HILLS}


def tools():
    """Homebrew n'est pas toujours dans le PATH."""
    path = os.environ["PATH"]
    return {**os.environ, "PATH": path if shutil.which("ffmpeg") else f"{BREW}:{path}"}


def build():
    command = ["cargo", "build", "--features", "capture", "--target-dir", HOME / "build"]
    subprocess.run(command, check=True)


def play(name, sheet, files=None):
    """Joue une fiche, et rend ce que le jeu en dit. `files` : des sauvegardes a
    mettre en place, selon leur nom."""
    path = HOME / "sheets" / f"{name}.json"
    saves = path.with_suffix(".save")
    shutil.rmtree(saves, ignore_errors=True)
    saves.mkdir(parents=True)
    for file, content in {"settings.json": SETTINGS, **(files or {})}.items():
        (saves / file).parent.mkdir(parents=True, exist_ok=True)
        (saves / file).write_text(json.dumps(content, ensure_ascii=False))
    path.write_text(json.dumps(sheet, indent=1))
    slot = SLOTS.get()
    env = {**tools(), "KITSU_CAPTURE": str(path), "KITSU_CAPTURE_SLOT": str(slot), "BEVY_ASSET_ROOT": os.getcwd()}
    try:
        done = subprocess.run([GAME], env=env, capture_output=True, text=True, timeout=600)
    finally:
        SLOTS.put(slot)
    path.with_suffix(".log").write_text(done.stdout + done.stderr)
    if done.returncode:
        raise RuntimeError(f"{name} : {done.stderr[-1500:]}")
    return done.stdout


def play_all(sheets, at_once=AT_ONCE):
    """Plusieurs fiches a la fois : {nom: (fiche, sauvegardes)}."""
    with ThreadPoolExecutor(at_once) as pool:
        jobs = {name: pool.submit(play, name, *what) for name, what in sheets.items()}
        return {name: job.result() for name, job in jobs.items()}
