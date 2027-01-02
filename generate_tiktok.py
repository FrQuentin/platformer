"""Filme et monte dix videos verticales pour TikTok, en anglais, dans tiktok.

    generate_tiktok.py film               filme tous les plans
    generate_tiktok.py film wolf tanuki   refilme ces plans
    generate_tiktok.py montage            monte les dix videos
    generate_tiktok.py montage 03_wolf    monte celle-la

Kitsu joue pour de vrai, comme pour le trailer (voir capture.py), dans une
fenetre en hauteur. Chaque plan est filme plus long qu'il ne faut : le montage
choisit ses instants, et coupe sur les temps de la musique du jeu."""
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont

import capture
import generate_store as store

CLIPS = capture.HOME / "tiktok"
# Avant, le niveau sort encore du noir.
START = 0.3
TALL = [1080, 1320]
# Une arene de boss entiere : le montage n'en garde que le milieu.
ARENA = [1404, 860]
WIDE = [1920, 1080]
# Pour voir ce qui le poursuit : le montage garde la gauche, d'ou ces compteurs caches.
CHASE = [1600, 1320]
BARE = {"settings": {"show_timer": False, "show_progress": False}}


def taps(key, *times, hold=0.08):
    return [[time, time + hold, key] for time in times]


def worn(*ids, pet=None):
    """Une garde-robe : chapeau, manteau, bottes, echarpe, pelage, animal, legende."""
    clothes = [*ids, *[None] * (5 - len(ids)), pet, None]
    return {"coins": 900, "owned": [item for item in clothes if item], "worn": clothes}


RUN = {"level": 1, "at": [76, 2.5], "keys": [[0.2, 5, "ArrowRight"], [0.3, 0.7, "Space"], [1.75, 1.8, "KeyE"]]}
STORM = {"name": "Storm", "theme": "haunted", "tiles": [
    *["." * 60] * 9,
    "...............ooo" + "." * 42,
    "..............#####" + "." * 41,
    "." * 60,
    "..P....t..E.K..E.R.E..E.................................F...",
    "#" * 60, "#" * 60]}
# Nom : la duree filmee, la fiche, la taille, et les sauvegardes a mettre en
# place ("settings" s'ajoute aux reglages).
SHOTS = {
    # Les mondes.
    "meadow": (4, RUN, TALL, {}),
    "hills": (5, {"level": 2, "at": [86, 2.5], "robot": 130}, TALL, {}),
    "lava": (5, {"level": 3, "at": [51, 2.5],
                 "path": [[53.5, 2.5], [60, 4.5], [67.5, 6.5], [74.5, 5.5], [80, 2.5]]}, TALL, {}),
    "desert": (5, {"level": 4, "at": [98, 2.5], "robot": 150}, TALL, {}),
    "ice": (5, {"level": 5, "at": [3, 2.5], "robot": 70}, TALL, {}),
    "woods": (5, {"level": 6, "at": [203, 2.5], "robot": 300}, TALL, {}),
    "clouds": (5, {"level": 7, "at": [27, 2.5], "robot": 70}, TALL, {}),
    "factory": (5, {"level": 8, "at": [101, 2.5], "robot": 150}, TALL, {}),
    "moon": (6, {"level": 9, "at": [104, 2.5], "robot": 126}, TALL, {}),
    "candy": (4, {"level": 10, "at": [56, 2.5], "robot": 120}, TALL, {}),
    "abyss": (5, {"level": 11, "at": [42, 7], "path": [[49, 9.3], [63, 9.3]]}, TALL, {}),
    "neon": (4, {"level": 12, "at": [72, 11.5], "robot": 130}, TALL, {}),
    "castle": (5, {"level": 13, "at": [178, 2.5], "robot": 230}, TALL, {}),
    "island": (6, {"level": 14, "at": [112, 2.5], "path": [[120.5, 2.5], [128, 5.5], [140, 5.5]]}, TALL, {}),
    "galleon": (5, {"level": 15, "at": [262, 5.5], "robot": 390}, TALL, {}),
    # Les poursuites.
    "snowball": (13, {"level": 5, "at": [192, 38.5], "robot": 290}, CHASE, BARE),
    "tower": (8, {"level": 3, "at": [204, 15.5], "wait": 1.2,
                  "path": [[209.4, 15.5], [203.5, 18.5], [198.5, 21.5], [204.5, 24.5]],
                  "keys": [[5.15, 5.2, "KeyE"]]}, TALL, {}),
    "tree": (10, {"level": 6, "at": [403, 2.5], "robot": 500}, [1920, 1320], BARE),
    "beaver": (7, {"level": 2, "at": [352, 2.5], "robot": 372}, TALL, {}),
    "grinder": (8, {"level": 8, "at": [334, 2.5], "robot": 372}, TALL, {}),
    # Le loup.
    "wolf": (8, {"level": 6, "at": [66, 10.5], "gifts": ["wolf"], "robot": 130}, TALL, {}),
    "gobble": (8, {"level": 2, "at": [86, 2.5], "gifts": ["wolf"], "robot": 130,
                   "keys": taps("KeyC", *[1 + 0.3 * i for i in range(20)])}, TALL, {}),
    "bricks": (7, {"level": 1, "at": [204, 2.5], "gifts": ["wolf"], "keys": [[0.5, 7, "ArrowRight"]]}, TALL, {}),
    # Les boss.
    "scarab": (16, {"level": 4, "at": [393, 2.5], "robot": 400, "fight": 7}, ARENA, {}),
    "queen": (16, {"level": 7, "at": [377, 2.5], "robot": 384, "fight": 7}, ARENA, {}),
    "jelly": (16, {"level": 10, "at": [427, 2.5], "robot": 434, "fight": 7}, ARENA, {}),
    "kraken": (16, {"level": 11, "at": [522, 2.5], "robot": 530, "fight": 7}, ARENA, {}),
    "captain": (16, {"level": 15, "at": [397, 5.5], "robot": 403, "fight": 7}, ARENA, {}),
    "kuro": (16, {"level": 13, "at": [518, 2.5], "robot": 524, "fight": 7}, ARENA, {}),
    # Les pouvoirs.
    "fire": (5, {"level": 6, "at": [75, 10.5], "gifts": ["fox"], "robot": 130,
                 "keys": taps("KeyF", 1.0, 1.4, 1.8, 2.2, 2.8, 3.4)}, TALL, {}),
    "ring": (5, {"level": 2, "at": [87, 2.5], "gifts": ["ring"], "keys": [[0.5, 5, "ArrowRight"]]}, TALL, {}),
    # L'eclair, dans un petit niveau fait pour lui.
    "thunder": (6, {"screen": "editor", "keys": [[1.2, 1.3, "Tab"], [2.2, 6, "ArrowRight"]]}, TALL,
                {"levels/level_1.json": STORM}),
    "wings": (5, {"level": 7, "at": [34, 2.5], "gifts": ["wings"], "robot": 130}, TALL, {}),
    "bubble": (5, {"level": 1, "at": [186, 2.5], "gifts": ["bubble"], "keys": [[0.5, 5, "ArrowRight"]]}, TALL, {}),
    "star": (5, {"level": 1, "at": [186, 2.5], "gifts": ["star"], "keys": [[0.5, 5, "ArrowRight"]]}, TALL, {}),
    "tanuki": (5, {"level": 10, "at": [9, 2.5], "gifts": ["tanuki"], "robot": 60,
                   "keys": [[0.6, 0.8, "Space"]]}, TALL, {}),
    # Les cinq autres couleurs : elles dependent de la colonne (voir tanuki.rs).
    **{name: (3, {"level": level, "at": at, "gifts": ["tanuki"],
                  "keys": [[0.6, 0.8, "Space"], [0.65, 0.83, "ArrowRight"], [1.5, 3, "ArrowRight"], [1.7, 3, "Space"]]}, TALL, {})
       for name, level, at in [("tanuki2", 2, [38, 2.5]), ("tanuki3", 13, [5, 2.5]), ("tanuki4", 12, [3, 2.5]),
                               ("tanuki5", 8, [2, 2.5]), ("tanuki6", 8, [104.5, 2.5])]},
    # Les mouvements.
    "wall": (5, {"level": 1, "at": [109, 2.5], "keys": [
        [0.2, 0.97, "ArrowRight"], [0.5, 0.64, "Space"], [0.95, 1.4, "Space"],
        [0.97, 1.07, "ArrowLeft"], [1.15, 5, "ArrowRight"], [2.0, 2.45, "Space"]]}, TALL, {}),
    "slide": (5, {"level": 2, "at": [375, 10.5],
                  "keys": [[0.3, 5, "ArrowRight"], [1.0, 4, "ArrowDown"]]}, TALL, {}),
    "rope": (6, {"level": 101, "at": [11, 6.5],
                 "keys": [[0.3, 6, "ArrowRight"], [0.72, 1.1, "Space"], [2.2, 2.6, "Space"]]}, TALL, {}),
    "notes": (6, {"level": 7, "at": [7, 2.5],
                  "keys": [[0.3, 6, "ArrowRight"], [0.5, 1.2, "Space"], *taps("Space", 1.3, 1.9, 2.5, 3.1, 3.7, hold=0.4)]},
              TALL, {}),
    "pound": (5, {"level": 1, "at": [147, 2.5], "keys": [
        [0.3, 1.0, "ArrowRight"], [0.6, 0.95, "Space"], [1.0, 1.1, "ArrowDown"]]}, TALL, {}),
    "crate": (6, {"level": 4, "at": [217, 2.5], "keys": [
        [0.3, 0.7, "ArrowRight"], [0.9, 1.0, "ArrowDown"], [1.3, 6, "ArrowRight"], [2.3, 2.7, "Space"]]}, TALL, {}),
    # Les secrets.
    "pipe": (6, {"level": 1, "at": [112, 7], "keys": [
        [1.1, 1.4, "ArrowDown"], [2.8, 6, "ArrowRight"], [3.5, 3.8, "Space"]]}, TALL, {}),
    "medal": (3, {"level": 1, "at": [88.6, 11.5], "keys": [[0.5, 1.5, "ArrowRight"]]}, TALL, {}),
    "slabs": (7, {"level": 1, "at": [72, 2.5], "path": [[74.5, 2.5], [79.5, 6.5], [86.5, 9.5], [90.5, 11.5]]}, TALL, {}),
    "fake": (6, {"level": 1, "at": [42, 2.5], "path": [[46, 2.5], [60, 2.5]]}, TALL, {}),
    # Les ennemis et Barnabe.
    "nap": (5, {"level": 1, "at": [128.9, 2.5]}, CHASE, BARE),
    "ball": (5, {"level": 2, "at": [84.8, 2.5]}, [1920, 1320], BARE),
    "snail": (9, {"level": 1, "at": [95, 2.5], "keys": [[0.5, 1.1, "ArrowRight"], *taps("KeyW", 3.4, 5.6, 7.6)]}, TALL, {}),
    "snail2": (9, {"level": 6, "at": [112, 2.5], "keys": [[0.5, 1.1, "ArrowRight"], *taps("KeyW", 3.4, 5.6, 7.6)]}, TALL, {}),
    "snail3": (9, {"level": 5, "at": [130, 2.5], "keys": [[0.5, 1.0, "ArrowRight"], *taps("KeyW", 3.4, 5.6, 7.6)]}, TALL, {}),
    # La boutique, et la meme course dans d'autres tenues.
    "shop": (12, {"screen": "shop", "keys": [
        *taps("ArrowRight", 0.8, 1.2, 1.6), *taps("Enter", 2.0), *taps("Tab", 3.0), *taps("ArrowRight", 3.4, 3.8),
        *taps("Enter", 4.2), *taps("Tab", 5.0, 5.4, 5.8), *taps("ArrowRight", 6.2), *taps("Enter", 6.6),
        *taps("Tab", 7.4), *taps("ArrowRight", 7.8, 8.2), *taps("Enter", 8.6)]}, WIDE, {"shop.json": {"coins": 2000}}),
    "look_wizard": (4, RUN, TALL, {"shop.json": worn("wizard_hat", "cape", "rubber_boots", "star_scarf", pet="pet_owl")}),
    "look_pirate": (4, RUN, TALL, {"shop.json": worn("pirate_hat", None, "leather_boots", "red_scarf", pet="pet_cat")}),
    "look_viking": (4, RUN, TALL, {"shop.json": worn("viking_helmet", "armor", "gold_boots", None, "arctic_fur", pet="pet_dragon")}),
    "look_santa": (4, RUN, TALL, {"shop.json": worn("santa_hat", "santa_coat", "snow_boots", "candy_scarf", "panda_fur", pet="pet_penguin")}),
    "look_tails": (4, RUN, TALL, {"shop.json": worn("fire_crown", "nine_tails", None, "gold_scarf", "spirit_fur", pet="pet_ghost")}),
    "look_rainbow": (4, RUN, TALL, {"shop.json": worn("crown", None, "rainbow_boots", "rainbow_scarf", "rainbow_fur", pet="pet_fox")}),
    "subtitles": (4, RUN, TALL, {"settings": {"subtitles": "full", "subtitle_size": "large"}}),
    "crt": (4, RUN, TALL, {"settings": {"crt": True}}),
    "awards": (4, {"screen": "achievements", "keys": taps("ArrowRight", 0.8, 1.1, 1.4, 1.7, 2.0, 2.3, 2.6, 2.9)}, WIDE, {}),
    "memoir": (6, {"screen": "memoir", "keys": taps("ArrowRight", 1.0)}, WIDE, {}),
    "map": (5, {"screen": "map", "level": 7, "keys": taps("ArrowRight", 1.2, 2.4)}, WIDE, {}),
    # L'editeur.
    "editor": (9, {"screen": "editor", "path": [[8, 6.5], [11.5, 7.5], [16, 9.5], [27.5, 10.5]],
                   "wait": 2.2, "keys": [[3.0, 3.1, "Digit5"], [5.3, 5.4, "Tab"]], "mouse": [
        [0, 900, 640, False], [1.0, 1130, 610, False], [1.05, 1130, 610, True],
        [1.6, 1290, 610, True], [1.65, 1290, 610, False], [1.9, 1370, 500, False],
        [1.95, 1370, 500, True], [2.5, 1570, 500, True], [2.55, 1570, 500, False],
        [3.7, 1180, 560, False], [3.75, 1180, 560, True], [3.85, 1180, 560, False],
        [4.2, 1470, 450, False], [4.25, 1470, 450, True], [4.35, 1470, 450, False]]}, WIDE, capture.EDITOR),
}


def film(names):
    CLIPS.mkdir(parents=True, exist_ok=True)
    capture.build()
    sheets = {}
    for name in names:
        end, sheet, size, files = SHOTS[name]
        files = dict(files)
        settings = {**capture.SETTINGS, "resolution": size, **files.pop("settings", {})}
        clip = {"from": START, "to": end, "path": str(CLIPS / f"{name}.mkv")}
        sheets[f"tiktok_{name}"] = ({**sheet, "film": clip, "end": end}, {**files, "settings.json": settings})
    with ThreadPoolExecutor(capture.AT_ONCE) as pool:
        jobs = {name: pool.submit(capture.play, name, *what) for name, what in sheets.items()}
    # Un plan rate n'arrete pas les autres.
    lost = [name for name, job in jobs.items() if job.exception()]
    for name, job in jobs.items():
        if name not in lost:
            (CLIPS / f"{name[len('tiktok_'):]}.log").write_text(job.result())
    if lost:
        sys.exit(f"Plans rates : {', '.join(lost)}")


# --- Le montage ---

OUT = Path("tiktok")
RATE = 60
SOUND = 48000
SIZE = (1080, 1920)
# Ou se pose l'image du jeu : TikTok couvre le haut, le bas et un peu la droite.
TOP = 350
PURPLE, DARK, ORANGE = (43, 33, 64), (30, 22, 46), (240, 128, 36)
CREAM, GOLD, SHADOW = (255, 244, 214), (255, 205, 60), (20, 12, 30)
# La carte de fin, en secondes.
END = 2.6

# Comment un plan entre dans ses 1080 pixels : des filtres de ffmpeg, puis la
# hauteur de l'image obtenue.
FRAMES = {
    "tall": ("null", 1320),
    # Il court vers la droite : on garde ce qui est derriere lui, ou devant.
    "behind": ("crop=1080:1320:0:0", 1320),
    "ahead": ("crop=1080:1320:iw-1080:0", 1320),
    "arena": ("crop=1080:860:162:0", 860),
    "arena_right": ("crop=1080:860:iw-1080:0", 860),
    # Un ecran en largeur : ses deux moities, l'une sur l'autre.
    "shop": ("split[a][b];[a]crop=720:440:30:500,scale=1080:660:flags=lanczos[a];"
             "[b]crop=936:572:845:310,scale=1080:660:flags=lanczos[b];[a][b]vstack", 1320),
    "awards": ("split[a][b];[a]crop=620:379:50:285,scale=1080:660:flags=lanczos[a];"
               "[b]crop=1160:709:710:225,scale=1080:660:flags=lanczos[b];[a][b]vstack", 1320),
    "memoir": ("split[a][b];[a]crop=840:513:130:330,scale=1080:660:flags=lanczos[a];"
               "[b]crop=840:513:970:300,scale=1080:660:flags=lanczos[b];[a][b]vstack", 1320),
    "map": ("crop=884:1080:620:0,scale=1080:1320:flags=lanczos", 1320),
    "editor": ("split[a][b];[a]scale=1080:608:flags=lanczos[a];"
               "[b]crop=900:594:800:330,scale=1080:712:flags=lanczos[b];[a][b]vstack", 1320),
    "test": ("crop=884:1080:300:0,scale=1080:1320:flags=lanczos", 1320),
}
LOOKS = ["meadow", "look_wizard", "look_pirate", "look_viking", "look_santa", "look_tails", "look_rainbow"]

# Nom : la musique, son tempo, et les plans : lequel, son debut dans ce qu'on a
# filme, sa duree en temps de musique, le cadre, la petite ligne et la grande.
VIDEOS = {
    "01_fifteen_worlds": ("levels/10", 164, [
        ("map", 1.0, 5, "map", "1 TINY FOX", "15 WORLDS"),
        *[(clip, start, 4, "tall", f"WORLD {number} OF 15", name) for number, (clip, start, name) in enumerate([
            ("meadow", 0.5, "THE MEADOW"), ("hills", 1.0, "THE HILLS"), ("lava", 1.3, "THE LAVA CAVE"),
            ("desert", 2.0, "THE LOST DESERT"), ("ice", 1.6, "THE FROZEN PEAK"), ("woods", 1.9, "THE HAUNTED WOODS"),
            ("clouds", 1.8, "THE CLOUD KINGDOM"), ("factory", 2.0, "THE INFERNAL FACTORY"),
            ("moon", 0.8, "THE DARK SIDE OF THE MOON"), ("candy", 1.0, "CANDY LAND"), ("abyss", 1.2, "THE ABYSS"),
            ("neon", 0.9, "THE NEON DIMENSION"), ("castle", 3.4, "KURO'S CASTLE"),
            ("island", 0.8, "TREASURE ISLAND"), ("galleon", 0.5, "THE PIRATE GALLEON")], 1)],
    ]),
    "02_dont_look_back": ("levels/13", 156, [
        ("snowball", 7.6, 8, "behind", "WHATEVER YOU DO...", "DON'T LOOK BACK"),
        ("tree", 1.0, 4, "behind", "IS THAT TREE...", "SNORING?"),
        ("tree", 5.4, 9, "behind", "OH NO.", "IT WOKE UP"),
        ("beaver", 1.55, 4, "tall", "BEAVER + HILL =", "GIANT LOG"),
        ("tower", 3.6, 10, "tall", "THE LAVA IS RISING", "CLIMB!"),
        ("grinder", 2.9, 4, "tall", "THIS MACHINE", "IS HUNGRY"),
    ]),
    "03_giant_wolf": ("levels/6", 138, [
        ("woods", 1.3, 4, "tall", "", "THIS IS KITSU"),
        ("wolf", 0.4, 8, "tall", "UNDER A FULL MOON", "THIS IS ALSO KITSU"),
        ("bricks", 1.3, 9, "tall", "BRICK WALLS?", "WHAT WALLS?"),
        ("gobble", 1.0, 6, "tall", "MONSTERS?", "SNACKS."),
        ("wolf", 3.6, 8, "tall", "EVEN THE GHOSTS", "ARE SCARED"),
    ]),
    "04_powers_and_tanuki": ("levels/12", 126, [
        ("fire", 1.4, 4, "tall", "PICK A POWER", "FOX FIRE"),
        ("ring", 0.5, 4, "tall", "PICK A POWER", "RING OF FLAMES"),
        ("thunder", 2.9, 4, "tall", "PICK A POWER", "LIGHTNING"),
        ("wings", 0.9, 4, "tall", "PICK A POWER", "WINGS"),
        ("bubble", 0.5, 4, "tall", "PICK A POWER", "BUBBLE SHIELD"),
        ("star", 0.5, 4, "tall", "PICK A POWER", "SUPER STAR"),
        ("tanuki", 0.5, 6, "tall", "OR JUST...", "RIDE A TANUKI"),
        *[(f"tanuki{number}", 1.35, 2, "tall", "THERE ARE 6 TO FIND", f"COLOR {number} OF 6") for number in range(2, 7)],
    ]),
    "05_six_bosses": ("levels/boss", 172, [
        ("kuro", 4.2, 6, "arena", "1 TINY FOX", "6 BIG BOSSES"),
        ("scarab", 10.5, 8, "arena", "BOSS 1 OF 6", "THE SCARAB KING"),
        ("queen", 6.2, 8, "arena", "BOSS 2 OF 6", "THE QUEEN BEE"),
        ("jelly", 4.3, 8, "arena", "BOSS 3 OF 6", "THE JELLY GIANT"),
        ("kraken", 8.0, 8, "arena", "BOSS 4 OF 6", "TENTACLOR"),
        ("captain", 5.5, 8, "arena_right", "BOSS 5 OF 6", "CAPTAIN SALTFANG"),
        ("kuro", 8.0, 10, "arena", "AND FINALLY...", "KURO, THE BLACK FOX"),
    ]),
    "06_smooth_moves": ("levels/1", 132, [
        ("meadow", 0.35, 5, "tall", "ONE FOX, SO MANY MOVES", "STOMP + DASH"),
        ("wall", 0.35, 5, "tall", "PIPES ARE WALLS TOO", "WALL-JUMP"),
        ("slide", 0.5, 4, "tall", "HOLD DOWN ON A SLOPE", "SLIDE"),
        ("rope", 0.4, 5, "tall", "GRAB A ROPE AND", "SWING"),
        ("notes", 0.35, 4, "tall", "THESE BLOCKS PLAY MUSIC", "BOUNCE"),
        ("pound", 0.4, 3, "tall", "IN MID-AIR, PRESS DOWN", "SMASH"),
        ("crate", 0.6, 6, "tall", "PICK UP A CRATE AND", "CARRY IT"),
        ("island", 1.0, 5, "tall", "OR SIMPLY...", "RIDE A WHALE"),
    ]),
    "07_enemies_have_lives": ("levels/14", 118, [
        ("ball", 0.5, 5, "ahead", "WHEN YOU'RE NOT AROUND", "THEY PLAY BALL"),
        ("ice", 3.3, 3, "tall", "SOME OF THEM", "NAP ON THE JOB"),
        ("castle", 0.3, 3, "tall", "AND IF THEY BEAT YOU", "THEY BRAG"),
        ("snail", 1.0, 6, "tall", "THE SLOWEST ANIMAL ALIVE", "BARNABY THE SNAIL"),
        ("snail3", 0.9, 5, "tall", "4 WORLDS LATER", "ALREADY THERE"),
        ("snail2", 0.9, 5, "tall", "THE NEXT WORLD", "HOW?!"),
    ]),
    "08_secrets_everywhere": ("levels/map", 112, [
        ("fake", 0.7, 4, "tall", "THIS WALL", "IS FAKE"),
        ("pipe", 0.9, 7, "tall", "THIS PIPE", "GOES SOMEWHERE"),
        ("slabs", 0.5, 3, "tall", "STEP ON THE SLAB", "PLATFORMS!"),
        ("medal", 0.35, 2, "tall", "HIDDEN IN THE GAME", "45 BIG COINS"),
        ("rope", 0.4, 4, "tall", "AT THE END OF SOME PIPES", "5 HIDDEN LEVELS"),
        ("awards", 0.6, 4, "awards", "TO UNLOCK", "44 ACHIEVEMENTS"),
        ("memoir", 2.8, 5, "memoir", "KITSU WRITES IT ALL DOWN", "MEMORY BOOK"),
    ]),
    "09_level_editor": ("levels/2", 152, [
        ("editor", 0.8, 5, "editor", "STEP 1", "DRAW A LEVEL"),
        ("editor", 2.9, 4, "editor", "STEP 2", "ADD SOME TROUBLE"),
        ("editor", 5.6, 8, "test", "STEP 3", "PLAY IT INSTANTLY"),
        ("grinder", 2.9, 4, "tall", "USE THE GAME'S OWN", "TRAPS"),
        ("hills", 1.0, 4, "tall", "USE THE GAME'S OWN", "ENEMIES"),
        ("jelly", 4.3, 6, "arena", "YES, EVEN THE", "BOSSES"),
        ("clouds", 1.8, 5, "tall", "SAVE IT AS ONE FILE", "SEND IT TO A FRIEND"),
    ]),
    "10_play_your_way": ("levels/credits", 126, [
        *[(clip, 0.4 + index * 60 / 126, 1, "tall", "SAME FOX, SAME RUN", "NEW OUTFIT EVERY BEAT")
          for index, clip in enumerate(LOOKS)],
        ("shop", 1.5, 3, "shop", "IN THE SHOP", "50 ITEMS"),
        ("shop", 6.0, 3, "shop", "IN THE SHOP", "EVEN NEW FUR"),
        ("shop", 7.9, 3, "shop", "IN THE SHOP", "AND A BABY DRAGON"),
        ("crt", 0.4, 4, "tall", "FEELING NOSTALGIC?", "CRT MODE"),
        ("subtitles", 0.6, 6, "tall", "CAN'T HEAR IT? READ IT", "ACTION SUBTITLES"),
    ]),
}


def line(size):
    """Un pixel de la police fait 75 unites sur 1400."""
    return ImageFont.truetype("assets/fonts/Jersey10-Regular.ttf", 1400 / 75 * size)


def write(draw, text, middle, color, largest):
    """Le plus gros possible, en pixels entiers, avec son ombre."""
    font = next(line(size) for size in range(largest, 2, -1) if line(size).getlength(text) <= 1000)
    for shift in ((0, 8), (-5, 0), (5, 0), (0, -5), (0, 5)):
        draw.text((SIZE[0] // 2 + shift[0], middle + shift[1]), text, SHADOW, font, "mm")
    draw.text((SIZE[0] // 2, middle), text, color, font, "mm")


def panel(height, small, big):
    """Le tour de l'image : un trou transparent laisse voir le jeu."""
    image = Image.new("RGBA", SIZE, PURPLE)
    draw = ImageDraw.Draw(image)
    draw.fontmode = "1"
    for y in range(0, SIZE[1], 40):
        for x in range((y // 40 % 2) * 40, SIZE[0], 80):
            draw.rectangle((x + 15, y + 15, x + 24, y + 24), DARK)
    top = TOP if height == 1320 else 560
    draw.rectangle((0, top - 16, SIZE[0], top + height + 15), SHADOW)
    draw.rectangle((0, top - 12, SIZE[0], top + height + 11), ORANGE)
    draw.rectangle((0, top - 4, SIZE[0], top + height + 3), SHADOW)
    draw.rectangle((0, top, SIZE[0], top + height - 1), (0, 0, 0, 0))
    up = 0 if height == 1320 else 130
    if small:
        write(draw, small, 165 + up, GOLD, 5)
    write(draw, big, 260 + up, CREAM, 9)
    title = store.grow(store.logo(), 4)
    image.alpha_composite(title, ((SIZE[0] - title.width) // 2, top + height + 40))
    return image, top


def end_card():
    """Toute la bande, comme sur la page Steam, mais en 9:16."""
    floor = 1640
    image = store.meadow(
        SIZE, 5, floor, (540, 1000),
        behind=[(store.KRAKEN, 5, 190, floor - 260), (store.GIANT, 15, 700, floor - 190)], shifts=(40, 250, 200, 60))
    store.crowd(image, [
        (store.BEE, 5, 150, 850), (store.BEETLE, 6, 180, floor + 10), (store.CAPTAIN, 6, 910, floor + 10),
        (store.JELLY, 5, 690, floor + 10), (store.SLIME, 5, 60, floor + 20), (store.BUNNY, 5, 360, floor + 20),
        (store.PIRATE, 5, 530, floor + 20)])
    store.stand(image, store.JUMP, 14, 520, floor - 190)
    return image


def beats(tempo, count):
    return round(count * 60 / tempo * RATE)


def timing(tempo, shots):
    cuts = np.cumsum([0] + [shot[2] for shot in shots])
    return [beats(tempo, cut) for cut in cuts]


def decode(path):
    command = ["ffmpeg", "-v", "error", "-i", path, "-f", "f32le", "-ac", "2", "-ar", str(SOUND), "-"]
    done = subprocess.run(command, env=capture.tools(), capture_output=True, check=True)
    return np.frombuffer(done.stdout, np.float32).reshape(-1, 2)


def mix(music, tempo, shots, cuts, total):
    """La musique, et les bruits que le jeu a notes en jouant (voir capture.rs)."""
    length = total * SOUND // RATE
    # Apres l'introduction de quatre mesures, quand l'accompagnement arrive.
    song = decode(f"assets/sounds/{music}.ogg")[round(16 * 60 / tempo * SOUND):]
    sound = np.zeros((length, 2), np.float32)
    song = song[:length]
    sound[: len(song)] = 0.6 * song
    effects = [(cuts[-1] * SOUND // RATE + SOUND * 3 // 10, length, "sounds/medal.ogg", 0.7, 1.0, 0.0)]
    for index, (clip, start, *_) in enumerate(shots):
        begin, stop = (cut * SOUND // RATE for cut in cuts[index : index + 2])
        for note in (CLIPS / f"{clip}.log").read_text().splitlines():
            if note.startswith("SON "):
                time, path, volume, speed, side = note.split()[1:]
                when = begin + round((float(time) - start) * SOUND)
                if begin <= when < stop:
                    effects.append((when, stop, path, float(volume), float(speed), float(side)))
    cache = {}
    for when, stop, path, volume, speed, side in effects:
        if path not in cache:
            cache[path] = decode(f"assets/{path}")
        wave = cache[path]
        places = np.arange(0, len(wave) - 1, speed)
        wave = np.stack([np.interp(places, np.arange(len(wave)), wave[:, ear]) for ear in (0, 1)], 1)
        wave = wave * volume * np.array([min(1, 1 - side), min(1, 1 + side)])
        tail = SOUND // 5
        wave = wave[: min(len(wave), stop + tail - when, length - when)]
        late = np.arange(when, when + len(wave)) - stop
        wave = wave * np.clip(1 - late / tail, 0, 1)[:, None]
        sound[when : when + len(wave)] += wave.astype(np.float32)
    fade = SOUND
    sound[-fade:] *= np.linspace(1, 0, fade, dtype=np.float32)[:, None]
    return np.tanh(sound * 1.7) * 0.87


def edit(name):
    music, tempo, shots = VIDEOS[name]
    cuts = timing(tempo, shots)
    total = cuts[-1] + round(END * RATE)
    work = CLIPS / name
    work.mkdir(exist_ok=True)
    mix(music, tempo, shots, cuts, total).astype(np.float32).tofile(work / "sound.raw")
    command = ["ffmpeg", "-y", "-v", "error"]
    filters = []
    for index, (clip, start, _, frame, small, big) in enumerate(shots):
        look, height = FRAMES[frame]
        picture, top = panel(height, small, big)
        picture.save(work / f"{index}.png")
        count = cuts[index + 1] - cuts[index]
        command += ["-ss", f"{max(0, start - START):.4f}", "-i", CLIPS / f"{clip}.mkv", "-i", work / f"{index}.png"]
        # Les etiquettes de chaque plan lui sont propres.
        look = re.sub(r"\[([ab])\]", rf"[\g<1>{index}]", look)
        filters.append(f"[{2 * index}:v]trim=end_frame={count},setpts=PTS-STARTPTS,{look},"
                       f"pad=1080:1920:0:{top},setsar=1[g{index}];"
                       f"[g{index}][{2 * index + 1}:v]overlay=format=auto,format=gbrp[v{index}]")
    still = end_card()
    title = Image.new("RGBA", SIZE)
    store.add_logo(title, 5, 230)
    words = Image.new("RGBA", SIZE)
    draw = ImageDraw.Draw(words)
    draw.fontmode = "1"
    write(draw, "COMING TO STEAM", 560, CREAM, 7)
    for part, image in (("still", still), ("logo", title), ("words", words)):
        image.save(work / f"{part}.png")
    last = 2 * len(shots)
    for part in ("still", "logo", "words"):
        command += ["-loop", "1", "-framerate", str(RATE), "-t", str(END), "-i", work / f"{part}.png"]
    # Le logo tombe, puis la ligne apparait.
    filters.append(f"[{last}:v][{last + 1}:v]overlay=y='-if(lt(t,0.3),5*round(100*pow(1-t/0.3,2)),0)'[e];"
                   f"[e][{last + 2}:v]overlay=enable='gte(t,0.55)',trim=end_frame={total - cuts[-1]},"
                   f"setsar=1,format=gbrp[v{len(shots)}]")
    joined = "".join(f"[v{index}]" for index in range(len(shots) + 1))
    filters.append(f"{joined}concat=n={len(shots) + 1},scale=out_color_matrix=bt709:out_range=tv,format=yuv420p[v]")
    command += ["-f", "f32le", "-ac", "2", "-ar", str(SOUND), "-i", work / "sound.raw"]
    command += ["-filter_complex", ";".join(filters), "-map", "[v]", "-map", f"{last + 3}:a"]
    command += ["-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709", "-r", str(RATE)]
    command += ["-c:v", "libx264", "-preset", "fast", "-profile:v", "high", "-crf", "17", "-maxrate", "25M"]
    command += ["-bufsize", "40M", "-c:a", "aac", "-b:a", "256k", "-movflags", "+faststart", OUT / f"{name}.mp4"]
    subprocess.run(command, env=capture.tools(), check=True)
    print(f"{name} : {total / RATE:.1f} s")


def main():
    what, names = (sys.argv[1:] or ["tout"])[0], sys.argv[2:]
    if what in ("film", "tout"):
        film(names or list(SHOTS))
    if what in ("montage", "tout"):
        OUT.mkdir(exist_ok=True)
        with ThreadPoolExecutor(3) as pool:
            list(pool.map(edit, names or VIDEOS))


if __name__ == "__main__":
    main()
