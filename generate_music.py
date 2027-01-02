"""Compose les musiques des niveaux, de la carte et de l'histoire dans assets/sounds/levels/,
et celle de l'accueil, "music", dans assets/sounds/ (voir `lounge`), avec les fanfares
(pip install numpy, et ffmpeg : brew install ffmpeg).

Chaque musique a un theme A et un theme B de 4 mesures, joues A A B A. Celles
des niveaux et des boss ont aussi un theme C : voir FORMS.
Une melodie est ecrite en degres de la gamme : 0 = la tonique, 7 = la meme a
l'octave, "-" prolonge la note, "." est un silence. Un symbole = une croche.

La musique d'un niveau ou d'un boss a aussi deux couches, que le jeu ajoute par-dessus
(voir src/tension.rs) : N_danger.ogg et N_rush.ogg. Pour ne refaire qu'elles :
python3 generate_music.py layers, puis les numeros voulus, ou rien pour toutes.

Leurs melodies sont aussi dans assets/sounds/tunes.json : Kitsu les fredonne (voir
src/hum.rs). Pour ne refaire que ce fichier : python3 generate_music.py tunes.
"""
import json, os, subprocess, sys, tempfile, wave
import numpy as np

RATE = 44100
OUT = "assets/sounds/levels"
LOUDNESS = 0.17  # le meme pour toutes, sauf celle de l'accueil

SCALES = {
    "majeur": [0, 2, 4, 5, 7, 9, 11],
    "mineur": [0, 2, 3, 5, 7, 8, 10],
    "harmonique": [0, 2, 3, 5, 7, 8, 11],
    "dorien": [0, 2, 3, 5, 7, 9, 10],
    "lydien": [0, 2, 4, 6, 7, 9, 11],
    "mixolydien": [0, 2, 4, 5, 7, 9, 10],
    "oriental": [0, 1, 4, 5, 7, 8, 10],
}

# Instruments : forme de l'onde, attaque et chute en secondes, vibrato.
VOICES = {
    "carre": ("square", 0.5, 0.004, 0.5, 0),
    "flute": ("triangle", 0, 0.02, 1.2, 0.004),
    "nasal": ("square", 0.125, 0.01, 0.6, 0.006),
    "cloche": ("bell", 0, 0.002, 0.45, 0),
    "fantome": ("sine", 0, 0.06, 3.0, 0.012),
    "scie": ("saw", 0, 0.006, 0.7, 0.003),
    "robot": ("square", 0.25, 0.002, 0.12, 0),
    "nappe": ("triangle", 0, 0.15, 5.0, 0.003),
    "sifflet": ("sine", 0, 0.02, 1.0, 0.007),
}

# Batteries, en croches : G grosse caisse, C caisse claire, h charleston.
DRUMS = {
    "marche": "G h C h G h C h",
    "galop": "G h C G G h C h",
    "lourde": "G . . h C . G .",
    "desert": "G . h G C . h h",
    "neige": "h . h . h . h .",
    "valse": "G . h . h .",
    "douce": "G . h . C . h .",
    "usine": "G G C h G C C h",
    "danse": "G h G h G h G h",
    "bonbon": "G h C h G G C h",
    "guerre": "G h h C G G C C",
    "ile": "G . h G C . h h",
    "gigue": "G . h C . h",
    "abordage": "G h C G G G C C",
    "balade": "G . h h C . h .",
    "coeur": "G G . . . . . .",
    "goutte": "h . . h . . h .",
    "aucune": ". . . . . . . .",
}

# numero du niveau, "boss", "captain", "map", "stars", "story", "credits", "dark" ou "cellar" : (tempo, tonique MIDI, gamme, melodie, basse, batterie, echo,
#           accords A, theme A, accords B, theme B)
SONGS = {
    1: (132, 60, "majeur", "carre", "saute", "marche", 0.1,  # La prairie
        [0, 5, 3, 4], "4 - 2 4 7 - 4 2 | 5 - 7 5 9 - 7 5 | 3 - 5 3 7 - 5 3 | 4 - 6 8 6 - 4 .",
        [3, 4, 2, 5], "5 5 . 5 7 - 5 3 | 6 6 . 6 8 - 6 4 | 4 - 6 4 2 - 4 6 | 5 - 7 9 7 - 5 ."),
    2: (152, 55, "mixolydien", "flute", "galop", "galop", 0.15,  # Les collines
        [0, 6, 3, 0], "0 2 4 2 7 - 4 - | 6 - 8 6 10 - 8 6 | 7 5 3 5 7 - 10 - | 9 - 7 4 7 - . .",
        [3, 0, 4, 4], "5 - 7 - 10 9 7 5 | 4 - 7 - 9 7 4 2 | 4 - 8 - 6 - 4 - | 8 9 8 6 4 - . ."),
    3: (118, 52, "mineur", "scie", "lourde", "lourde", 0.3,  # La grotte de lave
        [0, 0, 5, 4], "0 . 0 2 4 - 2 0 | 0 . 0 2 4 - 5 4 | 5 . 5 4 7 - 5 . | 4 - 3 1 4 - . .",
        [3, 0, 5, 6], "7 - 5 3 5 - 3 - | 7 - 4 2 4 - 2 - | 9 - 7 5 7 - 5 - | 8 - 6 3 6 - 8 -"),
    4: (106, 62, "oriental", "nasal", "bourdon", "desert", 0.2,  # Le desert oublie
        [0, 1, 0, 6], "4 5 4 2 2 - 1 0 | 1 2 3 5 3 - 2 1 | 0 1 2 4 4 - 5 4 | 3 2 1 3 1 - . .",
        [3, 0, 1, 0], "7 - 8 7 5 4 3 5 | 4 - 5 4 2 - 4 - | 3 - 5 - 8 7 5 3 | 4 2 1 0 0 - . ."),
    5: (112, 65, "majeur", "cloche", "longue", "neige", 0.35,  # Le pic gele
        [0, 2, 3, 4], "7 - 4 - 9 - 7 - | 6 - 4 - 9 - 6 - | 7 - 5 - 10 - 7 - | 8 - 6 - 4 - 6 8",
        [5, 2, 3, 4], "9 - 7 5 7 - 9 - | 11 - 9 6 9 - 6 - | 10 - 9 7 5 - 7 - | 8 - 9 8 6 - 4 -"),
    6: (138, 57, "harmonique", "fantome", "valse", "valse", 0.35,  # Le bois hante
        [0, 4, 0, 4], "7 - 4 - 2 - | 6 - 4 - 1 - | 0 - 2 - 4 - | 6 - 4 6 8 -",
        [3, 0, 4, 4], "10 - 7 - 5 - | 9 - 7 - 4 - | 8 - 9 8 6 - | 4 - 6 - . ."),
    7: (98, 58, "majeur", "flute", "longue", "douce", 0.4,  # Le royaume des nuages
        [0, 4, 5, 3], "4 - - 2 4 - 7 - | 6 - - 4 8 - 6 - | 7 - - 5 9 - 7 - | 5 - - 3 7 - 5 3",
        [3, 4, 5, 0], "7 - 9 10 10 - 9 7 | 8 - 9 11 11 - 8 6 | 9 - 7 5 7 - 9 - | 7 - 4 2 4 - . ."),
    8: (144, 48, "mineur", "robot", "moteur", "usine", 0.12,  # L'usine infernale
        [0, 0, 3, 4], "0 0 . 0 2 . 4 . | 0 0 . 0 4 . 2 . | 3 3 . 3 5 . 7 . | 4 4 . 4 6 . 8 .",
        [5, 6, 5, 4], "7 5 2 5 7 5 2 5 | 8 6 3 6 8 6 3 6 | 9 7 5 7 9 7 5 7 | 8 6 4 6 8 - . ."),
    9: (92, 57, "mineur", "nappe", "longue", "aucune", 0.5,  # La face cachee de la lune
        [0, 5, 2, 6], "4 - - - 7 - 4 - | 5 - - - 9 - 7 - | 4 - - - 6 - 9 - | 8 - - - 6 - 3 -",
        [3, 0, 5, 4], "10 - 9 7 5 - - - | 9 - 7 4 2 - - - | 7 - 5 - 9 - 7 - | 8 - - - 6 - 4 -"),
    10: (164, 57, "majeur", "cloche", "saute", "bonbon", 0.12,  # Le pays des bonbons
        [0, 3, 4, 0], "4 7 4 7 9 - 7 4 | 5 7 5 7 10 - 7 5 | 6 8 6 8 11 - 8 6 | 9 8 7 4 7 - . .",
        [5, 1, 4, 4], "5 - 5 7 9 - 7 5 | 3 - 3 5 8 - 5 3 | 4 - 4 6 8 - 9 8 | 11 9 8 6 4 - 5 6"),
    11: (84, 53, "dorien", "nappe", "bourdon", "neige", 0.45,  # Les abysses
        [0, 3, 0, 4], "0 - 2 - 4 - 3 2 | 3 - 5 - 7 - 5 - | 4 - 2 - 0 - 2 4 | 4 - 3 - 1 - - -",
        [2, 6, 3, 4], "6 - 4 - 9 - 6 - | 8 - 6 - 3 - 6 - | 7 - 9 7 5 - 3 - | 4 - - - 6 - 4 -"),
    12: (126, 54, "mineur", "scie", "moteur", "danse", 0.25,  # La dimension neon
        [5, 6, 0, 0], "7 - . 7 9 - 7 - | 8 - . 8 10 - 8 - | 9 - . 7 4 - 7 9 | 11 - 9 7 9 - - -",
        [3, 4, 5, 6], "5 7 10 7 5 7 10 7 | 4 6 8 6 4 6 8 6 | 5 7 9 7 5 7 9 7 | 6 8 10 8 6 8 10 11"),
    13: (156, 50, "harmonique", "scie", "galop", "guerre", 0.2,  # Le chateau de Kuro
        [0, 5, 3, 4], "7 . 7 7 4 - 7 - | 9 . 9 8 7 - 5 - | 10 . 10 9 7 - 5 - | 8 - 6 - 4 5 6 8",
        [5, 3, 0, 4], "9 - 7 5 7 - 9 - | 10 - 7 5 7 - 10 - | 11 - 9 7 9 - 11 - | 11 - 8 - 6 - 4 -"),
    14: (118, 62, "majeur", "cloche", "saute", "ile", 0.2,  # L'ile au tresor
        [0, 3, 4, 0], "4 . 4 7 . 7 4 - | 5 . 5 7 . 9 7 - | 6 . 6 8 . 8 6 - | 7 - 4 2 0 - . .",
        [5, 3, 4, 4], "9 - 7 5 7 - 5 - | 7 - 5 3 5 - 7 - | 8 - 6 4 6 - 8 - | 8 9 8 6 4 - . ."),
    15: (184, 50, "mineur", "nasal", "gigue", "gigue", 0.15,  # Le galion pirate
        [0, 6, 5, 4], "4 - 4 4 3 2 | 3 - 3 3 2 1 | 2 - 2 5 4 2 | 4 - 6 8 - .",
        [0, 3, 6, 4], "7 - 7 9 8 7 | 7 - 5 10 - 9 | 8 - 8 10 9 8 | 8 - 6 4 - ."),
    "boss": (172, 52, "harmonique", "carre", "moteur", "guerre", 0.12,  # Les boss
        [0, 0, 5, 4], "0 . 7 0 4 . 7 . | 0 . 7 0 9 8 7 6 | 5 . 9 5 7 . 9 . | 4 6 8 11 11 8 6 4",
        [3, 5, 1, 4], "10 - 9 10 7 - 5 - | 9 - 7 9 5 - 7 - | 8 - 7 8 5 - 3 - | 6 6 . 6 8 8 . 11"),
    "captain": (176, 52, "dorien", "nasal", "roulis", "abordage", 0.12,  # Le capitaine : un chant de marins
        [0, 6, 0, 4], "7 7 . 4 7 - 9 7 | 6 6 . 3 6 - 8 6 | 7 7 . 4 9 - 10 9 | 8 7 6 5 4 - . 4",
        [3, 0, 6, 4], "10 - 10 9 7 - 5 7 | 9 - 9 7 4 - 2 4 | 8 - 10 8 6 - 3 6 | 8 9 8 6 11 - 11 ."),
    "map": (112, 64, "majeur", "sifflet", "balade", "balade", 0.18,  # La carte : une balade en sifflant
        [0, 5, 1, 4], "4 . 2 4 7 - . 4 | 5 . 4 5 9 - 7 . | 8 . 7 8 10 - 8 5 | 6 . 8 7 6 5 4 .",
        [3, 0, 1, 4], "10 - 9 7 5 - 7 9 | 9 - 7 4 2 - 4 . | 8 - 7 5 3 - 5 7 | 8 . 6 . 8 9 11 ."),
    "story": (84, 60, "majeur", "flute", "longue", "aucune", 0.4,  # L'histoire
        [0, 5, 3, 4], "4 - - 2 4 - 7 - | 9 - 7 - 7 - 5 - | 5 - - 3 7 - 5 - | 6 - 8 - 4 - - -",
        [5, 2, 3, 4], "9 - 10 9 7 - 5 - | 6 - 8 6 4 - 2 - | 5 - 7 - 10 - 9 7 | 8 - - 6 8 - . ."),
    "credits": (126, 60, "majeur", "flute", "saute", "marche", 0.2,  # Le generique
        [0, 4, 5, 3], "4 . 4 5 4 - 2 4 | 6 - 4 6 8 - 6 - | 9 - 7 9 7 - 5 - | 7 - 5 3 5 - . .",
        [3, 4, 0, 5], "10 - 9 7 7 - 5 - | 8 - 6 8 11 - 8 - | 11 - 9 7 9 - 7 4 | 9 - 7 5 7 - 9 8"),
    "stars": (96, 64, "lydien", "cloche", "balade", "neige", 0.4,  # La carte secrete : une berceuse d'etoiles
        [0, 1, 0, 4], "4 - 7 - 9 - 7 4 | 5 - 8 - 10 - 8 5 | 7 - 9 - 11 - 9 7 | 8 - 6 4 6 - . .",
        [5, 2, 3, 4], "9 - 7 5 7 - 9 - | 6 - 4 2 4 - 6 9 | 7 - 10 9 10 - 7 5 | 8 - 11 - 6 - 4 -"),
    101: (138, 57, "dorien", "flute", "saute", "douce", 0.25,  # Les cordes de la lune
        [0, 3, 0, 6], "4 . 7 . 4 2 4 . | 5 . 7 . 10 9 7 . | 7 . 9 . 11 9 7 . | 8 . 6 . 3 6 8 .",
        [2, 3, 5, 4], "9 - 8 6 4 - 6 - | 10 - 9 7 5 - 7 - | 12 - 11 9 7 - 9 - | 11 - 8 6 8 - . ."),
    102: (178, 50, "mineur", "robot", "galop", "usine", 0.12,  # La course aux carapaces
        [0, 0, 5, 6], "0 2 4 . 7 . 4 2 | 0 2 4 . 9 8 7 . | 5 7 9 . 12 . 9 7 | 6 8 10 . 13 . 10 8",
        [3, 0, 5, 4], "10 10 . 9 7 - 5 . | 9 9 . 7 4 - 2 . | 12 12 . 11 9 - 7 . | 11 . 8 . 6 4 6 8"),
    103: (128, 62, "lydien", "sifflet", "saute", "danse", 0.3,  # Le ciel qui s'efface
        [0, 4, 1, 0], "7 . 9 . 11 . 9 7 | 8 . 6 . 4 . 6 8 | 10 . 8 . 5 . 8 10 | 9 . 7 . 4 - . .",
        [5, 4, 1, 4], "12 - 11 9 7 - 9 - | 11 - 9 8 6 - 8 - | 10 - 8 5 8 - 10 - | 11 . 8 . 6 . 4 ."),
    104: (160, 50, "harmonique", "nasal", "moteur", "guerre", 0.2,  # L'epreuve de Kuro
        [0, 3, 5, 4], "7 . 7 9 11 - 9 7 | 10 . 10 9 7 - 5 7 | 9 . 9 10 12 - 11 9 | 11 - 8 - 6 8 11 .",
        [0, 5, 3, 4], "11 - 9 7 9 - 11 - | 12 - 11 9 7 - 9 - | 10 - 12 10 7 - 5 - | 8 9 8 6 4 - 6 8"),
    "dark": (76, 50, "harmonique", "cloche", "bourdon", "coeur", 0.5,  # La foret sans lumiere : une boite a musique
        [0, 5, 0, 4], "7 - . 4 2 - . . | 5 - . 4 9 - 7 . | 7 - . 8 9 - . 4 | 8 - 6 - 4 - - .",
        [3, 0, 1, 4], "10 - . 9 7 - 5 . | 9 - . 8 7 - 4 . | 8 - . 7 5 - 3 . | 6 - - 5 4 - . ."),
    # Un souterrain : des questions. Presque chaque phrase monte et reste en suspens.
    "cellar": (104, 52, "dorien", "flute", "pas", "goutte", 0.45,
        [0, 3, 0, 4], "0 . 2 4 . . 6 - | 3 . 5 7 . . 8 - | 7 . 6 4 . . 2 . | 4 . 6 8 . . 10 -",
        [5, 1, 3, 4], "9 - . 7 . 9 . 8 | 8 - . 5 . 8 . 10 | 7 . 7 . 5 . 7 9 | 8 . . 6 . . 11 -"),
}

# Leur troisieme theme : accords, puis melodie.
BRIDGES = {
    1: ([5, 3, 0, 4], "9 - 7 9 12 - 9 7 | 10 - 9 7 5 - 7 - | 9 - 7 4 7 - 4 2 | 4 - 6 8 11 - . ."),
    2: ([0, 3, 6, 0], "7 9 11 9 7 - 4 - | 10 9 7 5 3 - 5 7 | 8 6 3 6 8 - 10 - | 11 - 9 7 4 - . ."),
    3: ([5, 3, 0, 4], "9 - 7 5 2 - 5 - | 10 - 7 5 3 - 5 - | 7 . 7 4 2 - 4 . | 6 - 4 1 4 - . ."),
    4: ([0, 6, 1, 0], "7 8 9 8 7 - 4 - | 6 7 8 6 3 - 6 - | 5 6 8 7 5 - 3 - | 4 5 4 2 0 - . ."),
    5: ([3, 0, 5, 4], "5 - 7 - 10 - 9 - | 11 - 9 - 7 - 9 - | 12 - 9 - 7 - 5 - | 6 - 8 - 11 - - -"),
    6: ([5, 3, 0, 4], "9 - 10 9 7 - | 10 - 9 7 5 - | 11 - 9 - 7 - | 8 6 4 6 - -"),
    7: ([5, 3, 0, 4], "9 - - 7 9 - 12 - | 10 - - 9 7 - 5 - | 7 - 9 11 9 - 7 4 | 8 - - 6 4 - - ."),
    8: ([3, 3, 0, 4], "10 . 7 . 5 . 7 10 | 10 . 7 . 5 3 5 7 | 11 . 9 . 7 . 4 . | 8 . 8 6 4 . 6 8"),
    9: ([5, 2, 3, 0], "9 - - - 7 - 5 - | 6 - - - 9 - 11 - | 10 - - 9 7 - 5 - | 4 - - - 7 - - -"),
    10: ([3, 0, 1, 4], "7 5 7 10 7 - 5 . | 7 4 7 9 11 - 9 . | 8 5 8 10 12 - 10 . | 11 8 6 8 11 - . ."),
    11: ([5, 6, 0, 0], "7 - 9 - 12 - 9 - | 8 - 10 - 13 - 10 - | 11 - 9 - 7 - 4 - | 2 - 4 - 7 - - -"),
    12: ([0, 6, 5, 4], "7 - 11 - 9 - 7 . | 6 - 10 - 8 - 6 . | 5 - 9 - 7 - 5 . | 4 6 8 11 8 - 6 4"),
    13: ([3, 0, 5, 4], "10 10 . 9 7 - 5 7 | 9 9 . 7 4 - 7 9 | 12 - 11 9 7 - 5 - | 6 8 11 8 6 - 4 ."),
    14: ([3, 0, 1, 4], "10 . 9 7 5 . 7 - | 9 . 7 4 2 . 4 - | 8 . 7 5 3 . 5 8 | 11 - 9 8 6 - . ."),
    15: ([5, 6, 0, 0], "9 - 9 7 5 7 | 8 - 10 8 6 3 | 7 - 9 11 9 7 | 4 5 4 2 0 ."),
    101: ([5, 6, 0, 0], "9 . 12 . 9 7 5 . | 8 . 10 . 13 10 8 . | 11 . 9 . 7 9 11 . | 9 7 4 2 0 - . ."),
    102: ([6, 5, 0, 4], "8 10 13 . 10 . 8 6 | 7 9 12 . 9 . 7 5 | 7 9 11 . 9 7 4 . | 8 6 8 11 8 - 6 4"),
    103: ([2, 5, 1, 4], "9 . 11 . 13 - 11 . | 12 . 9 . 7 - 9 . | 8 . 10 . 12 - 10 . | 11 . 8 . 6 - . ."),
    104: ([3, 5, 0, 4], "10 - 12 10 7 . 7 5 | 9 - 12 9 7 . 5 7 | 11 - 9 7 4 . 7 9 | 8 . 11 8 6 - 4 ."),
    "boss": ([5, 3, 0, 4], "12 - 11 9 7 . 9 . | 10 - 9 7 5 . 7 . | 11 . 11 9 7 . 4 . | 8 8 . 6 4 6 8 11"),
    "captain": ([5, 6, 0, 4], "9 9 . 7 5 - 7 9 | 10 10 . 8 6 - 8 10 | 11 - 9 7 9 - 7 4 | 8 . 6 . 4 - . ."),
}

# L'ordre des themes, du plus court au plus long : chaque musique prend le premier
# qui dure LONG secondes. Apres la lettre : "'" double a la tierce, "*" sur l'autre
# instrument, "_" sans batterie, "1" sans l'accompagnement.
FORMS = ["A1 A B A' C* C' B* A'",
         "A1 A B A' C* C' A*_ B* B' C A A'",
         "A1 A B A' C* C' B A' A*_ B*_ C B' C* A B* A'"]
PLAIN = "A1 A B A'"
LONG = 60
# L'autre instrument, pour varier.
SECOND = {"carre": "flute", "flute": "cloche", "scie": "carre", "cloche": "flute", "nasal": "flute",
          "fantome": "cloche", "robot": "carre", "nappe": "cloche", "sifflet": "flute"}

# Basses, en croches : 0 = fondamentale, 4 = quinte, 7 = octave.
BASSES = {
    "saute": "0 . 4 . 0 . 4 .",
    "galop": "0 0 7 0 4 4 7 4",
    "lourde": "0 - . 0 . 0 4 -",
    "bourdon": "0 - - - 0 - 4 -",
    "longue": "0 - - - 4 - - -",
    "valse": "0 - . . . .",
    "gigue": "0 - 4 7 - 4",
    "roulis": "0 . 7 0 4 . 7 4",
    "balade": "0 . 4 . 7 . 4 2",
    "moteur": "0 0 7 0 0 7 0 7",
    "pas": "0 . . 4 . . 7 .",
}

noise = np.random.default_rng(1)

def note(scale, root, degree):
    octave, step = divmod(degree, 7)
    return root + 12 * octave + SCALES[scale][step]

def wave_shape(shape, duty, phase):
    p = phase % 1.0
    if shape == "square":
        return np.where(p < duty, 1.0, -1.0) * 0.6
    if shape == "triangle":
        return 4 * np.abs(p - 0.5) - 1
    if shape == "saw":  # deux scies legerement desaccordees
        return ((2 * p - 1) + (2 * (phase * 1.006 % 1.0) - 1)) * 0.35
    if shape == "bell":
        return 0.7 * np.sin(2 * np.pi * phase + 1.2 * np.sin(6 * np.pi * phase))
    return np.sin(2 * np.pi * phase)

def play(track, start, seconds, midi, voice, volume):
    """Ajoute une note. Ce qui depasse la fin revient au debut : la boucle
    ne s'entend pas."""
    shape, duty, attack, decay, vibrato = voice
    n = int(RATE * seconds)
    t = np.arange(n) / RATE
    bend = vibrato * np.sin(2 * np.pi * 5.5 * t) * np.minimum(1, t / 0.25)
    phase = np.cumsum(440 * 2 ** ((midi - 69) / 12) * (1 + bend)) / RATE
    envelope = np.minimum(1, t / attack) * np.exp(-t / decay)
    envelope *= np.minimum(1, (seconds - t) / min(0.03, seconds / 3))
    add(track, start, wave_shape(shape, duty, phase) * envelope * volume)

def add(track, start, sound):
    where = (int(RATE * start) + np.arange(len(sound))) % len(track)
    np.add.at(track, where, sound)

def drum(kind):
    t = np.arange(int(RATE * {"G": 0.16, "C": 0.13, "h": 0.04}[kind])) / RATE
    if kind == "G":
        return np.sin(2 * np.pi * (45 * t + 9 * (1 - np.exp(-t * 28)))) * np.exp(-t * 18) * 0.75
    hiss = np.diff(noise.uniform(-1, 1, len(t) + 1))
    return hiss * np.exp(-t * (28 if kind == "C" else 90)) * (0.22 if kind == "C" else 0.09)

def events(text):
    """(position, duree en croches, valeur) de chaque note."""
    found = []
    for i, symbol in enumerate(text.split()):
        if symbol == "-" and found:
            found[-1][1] += 1
        elif symbol not in ".-":
            found.append([i, 1, symbol])
    return found

def check(number, chords, theme, beats):
    """Au debut et au milieu d'une mesure, la melodie suit l'accord."""
    bars = [bar.split() for bar in theme.split("|")]
    assert len(bars) == len(chords) == 4, number
    for bar, chord in zip(bars, chords):
        assert len(bar) == beats, (number, bar)
        for i in (0,) if beats == 6 else (0, 4):
            if bar[i] not in "-.":
                assert (int(bar[i]) - chord) % 7 in (0, 2, 4), (number, bar, chord)

def loudness(song):
    """Volume percu : l'oreille entend moins les graves que les aigus."""
    f = np.fft.rfftfreq(len(song), 1 / RATE) ** 2
    heard = np.fft.rfft(song) * f / (f + 60**2) * (1 + 0.58 * f / (f + 1500**2))
    return np.sqrt(np.mean(np.fft.irfft(heard, len(song)) ** 2))

def form_of(number):
    """Les themes d'une musique, et leur ordre."""
    tempo, root, scale, lead, bass, drums, echo, chords_a, a, chords_b, b = SONGS[number]
    beats = len(DRUMS[drums].split())
    eighth = 60 / tempo / 2
    check(number, chords_a, a, beats)
    check(number, chords_b, b, beats)
    themes = {"A": (chords_a, a), "B": (chords_b, b)}
    form = PLAIN
    if number in BRIDGES:
        themes["C"] = BRIDGES[number]
        check(number, *themes["C"], beats)
        lasts = lambda form: len(form.split()) * 4 * beats * eighth
        form = next((form for form in FORMS if lasts(form) >= LONG), FORMS[-1])
    return themes, form.split()

def compose(number):
    tempo, root, scale, lead, bass, drums, echo, *_ = SONGS[number]
    beats = len(DRUMS[drums].split())
    eighth = 60 / tempo / 2
    themes, parts = form_of(number)
    size = int(RATE * eighth * beats * 4 * len(parts))
    melody, backing = np.zeros(size), np.zeros(size)
    # Ramene chaque partie dans une octave agreable a l'oreille.
    low = root - 12 if root >= 60 else root
    high = root + 12 if root < 60 and root != 54 else root
    for part, name in enumerate(parts):
        chords, theme = themes[name[0]]
        begin = part * 4 * beats
        voice = VOICES[SECOND[lead] if "*" in name else lead]
        for i, length, degree in events(theme.replace("|", " ")):
            midi = note(scale, high, int(degree))
            play(melody, (begin + i) * eighth, length * eighth * 0.95, midi, voice, 0.3)
            if "'" in name:  # doublee a la tierce
                play(melody, (begin + i) * eighth, length * eighth * 0.95,
                     note(scale, high, int(degree) - 2), voice, 0.12)
        for bar, chord in enumerate(chords):
            first = begin + bar * beats
            for i, length, step in events(BASSES[bass]):
                midi = note(scale, low - 12, chord + int(step))
                play(backing, (first + i) * eighth, length * eighth * 0.9, midi,
                     ("triangle", 0, 0.005, 1.5, 0), 0.38)
            if beats == 6:  # valse : l'accord sur les temps 2 et 3
                strums = [(i, step) for i in (2, 4) for step in (0, 2, 4)]
            elif "1" in name:
                strums = []
            else:  # accord egrene
                strums = [(i, [0, 2, 4, 2][i % 4]) for i in range(beats)]
            for i, step in strums:
                play(backing, (first + i) * eighth, eighth * 0.8, note(scale, low, chord + step),
                     ("square", 0.25, 0.005, 0.15, 0), 0.1)
            for i, symbol in enumerate(DRUMS[drums].split()):
                if symbol != "." and "_" not in name:
                    add(backing, (first + i) * eighth, drum(symbol))
    delay = int(RATE * eighth * 3)
    melody += echo * np.roll(melody, delay) + echo**2 * np.roll(melody, 2 * delay)
    song = melody + backing
    song *= LOUDNESS / loudness(song)
    return np.tanh(song * 1.1) / 1.1  # arrondit les cretes

# Les couches. Celles qui n'en ont pas : aucun danger n'y guette.
QUIET = ["map", "stars", "story", "credits"]
LAYERS = ["danger", "rush"]
# Le milieu de la voix de Kitsu, en MIDI.
VOICE = 67
# Leur force, a cote de la musique.
LAYER_LOUDNESS = {"danger": 0.62, "rush": 0.5}
# En croches. T un tambour, t un plus aigu ; X un accord de cuivres.
TOMS = {8: "T . . T . . T t", 6: "T . t T . t"}
STABS = {8: "X . . X . . X .", 6: "X . . X . ."}

def strings(track, start, seconds, midi, volume, tremble=0):
    """Des cordes : une scie sans ses aigus, qui tremble tant de fois par seconde."""
    t = np.arange(int(RATE * seconds)) / RATE
    f = 440 * 2 ** ((midi - 69) / 12)
    sound = sum(np.sin(2 * np.pi * f * k * t) / k / (1 + (f * k / 1500) ** 2)
                for k in range(1, 13) if f * k < RATE / 2)
    if tremble:
        sound *= 0.55 + 0.45 * np.cos(2 * np.pi * tremble * t)
        sound *= np.minimum(1, t / 0.08)
    else:
        sound *= np.minimum(1, t / 0.006) * np.exp(-t / 0.16)
    add(track, start, sound * np.minimum(1, (seconds - t) / min(0.05, seconds / 3)) * volume)

def tom(pitch):
    t = np.arange(int(RATE * 0.26)) / RATE
    return np.sin(2 * np.pi * (pitch * t + 2.5 * (1 - np.exp(-t * 26)))) * np.exp(-t * 13) * np.minimum(1, t / 0.002)

def rattle(rng, seconds, fade, volume):
    """Un tambourin, ou une caisse claire, selon la duree."""
    t = np.arange(int(RATE * seconds)) / RATE
    return np.diff(rng.uniform(-1, 1, len(t) + 1)) * np.exp(-t * fade) * volume

def layer(number, kind):
    """La couche "danger" : des tambours, des cordes graves qui pressent, et d'autres,
    aigues, qui tremblent. La couche "rush" : des clochettes et un tambourin pour une serie
    d'ennemis battus ; contre un boss furieux, des cuivres et un roulement."""
    tempo, root, scale, *_ , drums, _, _, _, _, _ = SONGS[number]
    beats = len(DRUMS[drums].split())
    eighth = 60 / tempo / 2
    themes, parts = form_of(number)
    size = int(RATE * eighth * beats * 4 * len(parts))
    track = np.zeros(size)
    rng = np.random.default_rng(7)  # a part : les musiques ne changent pas
    # La tonique, dans l'octave de chaque instrument.
    low, middle, high = (base + (root - base) % 12 for base in (36, 50, 66))
    # Les croches paires sont fortes ; les triples d'une musique lente seulement.
    fast = 1 if tempo > 120 else 2
    boss = number in ("boss", "captain")
    chords = [chord for part in parts for chord in themes[part[0]][0]]
    for bar, chord in enumerate(chords):
        first = bar * beats * eighth
        when = lambda i: first + i * eighth
        pitch_of = lambda base, step: note(scale, base, chord + step)
        if kind == "danger":
            for i, symbol in enumerate(TOMS[beats].split()):
                if symbol != ".":
                    add(track, when(i), tom(62 if symbol == "T" else 96) * (0.6 if i else 0.8))
            for i in range(beats):
                step = 4 if i == beats - 1 else 0
                strings(track, when(i), eighth * 0.8, pitch_of(low, step), 0.3 if i % 2 else 0.42)
                strings(track, when(i), eighth * 0.8, pitch_of(low + 12, step), 0.16)
            for step in (0, 4):
                strings(track, first, beats * eighth, pitch_of(middle + 12, step), 0.09, 2 / eighth / 2)
        elif boss:
            for i, symbol in enumerate(STABS[beats].split()):
                if symbol == "X":
                    for step in (0, 2, 4, 7):
                        strings(track, when(i), eighth * 1.4, pitch_of(middle, step), 0.24)
            for i in range(beats * 2):
                swell = 0.5 + 0.5 * (bar % 2 * beats * 2 + i) / (beats * 4)
                add(track, when(i / 2), rattle(rng, 0.07, 45, 0.16 * swell))
        else:
            steps = [0, 2, 4, 7, 4, 2]
            for i in range(beats * fast):
                play(track, when(i / fast), eighth * 1.2 / fast, pitch_of(high, steps[i % len(steps)] if beats == 6
                     else [0, 2, 4, 7][i % 4]), VOICES["cloche"], 0.16)
            for i in range(beats):
                accent = i % 4 == 2 if beats == 8 else i % 3 == 2
                add(track, when(i), rattle(rng, 0.09, 40, 0.16 if accent else 0.06))
    track *= LOUDNESS * LAYER_LOUDNESS[kind] / loudness(track)
    return np.tanh(track * 1.1) / 1.1

# L'accueil : une musique calme, a part. Un piano electrique, une basse ronde, une
# batterie aux balais et une flute, qui reprend au ralenti l'ancien air du jeu.
CALM = 76  # le tempo
SOFT = 0.13  # moins forte que les autres
SWING = 0.16  # le retard des contretemps, en croches
# La basse, puis les notes du piano. Les accords bougent le moins possible.
CHORDS = {
    "C": (36, 52, 55, 57, 62), "F": (41, 55, 57, 60, 62), "Am": (45, 55, 57, 60, 64),
    "Dm": (38, 53, 57, 60, 62), "G": (43, 53, 57, 59, 64), "Em": (40, 55, 59, 62, 64),
}
# L'instrument, les accords de chaque mesure (deux : un par moitie), et la melodie.
CALM_PARTS = [
    ("flute", "C | F | Am | Dm G",
     "E5 - G5 E5 C5 - - . | F5 - A5 F5 D5 - - . | E5 - G5 B5 C6 - B5 - | A5 - - D5 G5 - - ."),
    ("flute", "C | F | Em Am | Dm G",
     "E5 - G5 E5 C5 - D5 E5 | F5 - A5 C6 A5 - G5 F5 | E5 - - G5 E5 - D5 C5 | D5 - E5 - D5 - - ."),
    ("kalimba", "F | Em | Dm | C",
     "A5 - C6 - E6 - C6 . | G5 - B5 - D6 - B5 . | F5 - A5 - C6 - A5 . | E5 - G5 - B5 - - ."),
    ("kalimba", "F | G | Em | Dm G",
     "A5 - - G5 A5 - C6 - | B5 - - A5 B5 - D6 - | G5 - - E5 G5 - B5 - | A5 - - - G5 - - ."),
    ("flute", "C | F | Am | Dm G",
     "E5 - G5 E5 C5 - - . | F5 - A5 F5 D5 - - . | E5 - G5 B5 C6 - B5 - | A5 - - D5 G5 - - ."),
    ("flute", "C | F | Dm G | C",
     "E5 - G5 E5 C5 - D5 E5 | F5 - A5 C6 A5 - G5 F5 | D5 - F5 A5 G5 - F5 D5 | C5 - - - - - . ."),
]

def pitch(name):
    """"C5" donne 72."""
    return 12 * (int(name[1]) + 1) + {"C": 0, "D": 2, "E": 4, "F": 5, "G": 7, "A": 9, "B": 11}[name[0]]

def soft_note(track, start, seconds, midi, voice, volume):
    """Des notes rondes, qui s'eteignent doucement."""
    t = np.arange(int(RATE * (seconds + 0.35))) / RATE
    f = 440 * 2 ** ((midi - 69) / 12)
    turn = 2 * np.pi * f * t
    if voice == "piano":  # le tremblement d'un piano electrique
        sound = np.sin(turn + 0.7 * np.exp(-t * 5) * np.sin(2 * turn)) * np.exp(-t / 1.6)
        sound *= 1 + 0.12 * np.sin(2 * np.pi * 4.2 * t)
        attack = 0.012
    elif voice == "kalimba":
        sound = np.sin(turn) * np.exp(-t / 0.55) + 0.18 * np.sin(2 * turn) * np.exp(-t / 0.2)
        attack = 0.004
    elif voice == "flute":
        shake = 0.05 * np.sin(2 * np.pi * 4.8 * t) * np.clip((t - 0.25) / 0.4, 0, 1) * f / 100
        sound = np.sin(turn + shake) + 0.16 * np.sin(2 * (turn + shake)) + 0.05 * np.sin(3 * (turn + shake))
        sound *= np.exp(-t / 2.5)
        attack = 0.05
    else:  # la basse
        sound = (np.sin(turn) + 0.3 * np.sin(2 * turn) + 0.1 * np.sin(3 * turn)) * np.exp(-t / 1.2)
        attack = 0.015
    release = np.clip((seconds + 0.35 - t) / 0.35, 0, 1) ** 2
    add(track, start, sound * np.minimum(1, t / attack) * release * volume)

def brush(kind):
    """Une grosse caisse feutree, un balai, ou un grain de sable."""
    rng = np.random.default_rng(ord(kind))
    t = np.arange(int(RATE * {"G": 0.3, "C": 0.22, "h": 0.07}[kind])) / RATE
    if kind == "G":
        return np.sin(2 * np.pi * (48 * t + 2.2 * (1 - np.exp(-t * 30)))) * np.exp(-t * 13) * np.minimum(1, t / 0.004) * 0.5
    size, fade, volume = {"C": (7, 20, 0.16), "h": (3, 60, 0.05)}[kind]
    hiss = np.convolve(np.diff(rng.uniform(-1, 1, len(t) + 1)), np.ones(size) / size ** 0.5, "same")
    return hiss * np.exp(-t * fade) * np.minimum(1, t / 0.006) * volume

def room(track, seconds=1.6):
    """L'echo d'une petite salle. Il revient au debut, comme les notes."""
    rng = np.random.default_rng(4)
    t = np.arange(int(RATE * seconds)) / RATE
    tail = np.convolve(rng.normal(0, 1, len(t)), np.ones(12) / 12, "same") * np.exp(-t * 4.5)
    tail *= np.minimum(1, t / 0.02)
    tail /= np.sqrt(np.sum(tail ** 2))
    return np.fft.irfft(np.fft.rfft(track) * np.fft.rfft(tail, len(track)), len(track))

def lounge():
    eighth = 60 / CALM / 2
    size = int(RATE * eighth * 8 * 4 * len(CALM_PARTS))
    wet, dry = np.zeros(size), np.zeros(size)
    when = lambda i: (i + SWING * (i % 2)) * eighth
    for part, (lead, chords, theme) in enumerate(CALM_PARTS):
        begin = part * 32
        bars = [bar.split() for bar in theme.split("|")]
        assert [len(bar) for bar in bars] == [8] * 4, part
        for i, length, name in events(theme.replace("|", " ")):
            volume = {"flute": 0.17, "kalimba": 0.24}[lead]
            soft_note(wet, when(begin + i), length * eighth, pitch(name), lead, volume)
        for bar, names in enumerate(chords.split("|")):
            names = names.split()
            for half in range(2):
                low, *hand = CHORDS[names[half % len(names)]]
                first = begin + bar * 8 + half * 4
                # Le piano pose l'accord, puis le rappelle tout bas.
                for start, length, force in ((0, 3, 0.085), (3, 1, 0.045)):
                    for finger, midi in enumerate(hand):
                        late = 0.018 * finger if start == 0 else 0
                        soft_note(wet, when(first + start) + late, length * eighth, midi, "piano", force)
                soft_note(dry, when(first), 2.6 * eighth, low, "basse", 0.3)
                if half:
                    soft_note(dry, when(first + 3), 0.8 * eighth, low + 7, "basse", 0.17)
            # La batterie n'entre qu'a la deuxieme partie, et sort pour la derniere mesure.
            if part == 0 or (part == len(CALM_PARTS) - 1 and bar == 3):
                continue
            for i, symbol in enumerate("G h C h G h C h".split()):
                add(dry, when(begin + bar * 8 + i), brush(symbol))
    song = wet + dry + 0.3 * room(wet)
    song *= SOFT / loudness(song)
    return np.tanh(song * 1.1) / 1.1

# Les fanfares des boss battus (voir src/fanfare.rs). En do majeur, comme le petit air
# des succes, qui peut sonner en meme temps. Duree d'une croche, melodie en notes MIDI,
# accords (debut et fin en croches, notes), et batterie : T timbale, r roulement, C claire.
FANFARES = {
    "fanfare": (0.18, "67 . 72 76 79 - - 76 | 81 - - 77 83 - - 79 | 84 - - - - - - -",
                [(0, 2, (48, 60, 64, 67)), (2, 4, (48, 60, 64, 67)), (4, 8, (48, 60, 64, 67, 72)), (8, 12, (53, 60, 65, 69)),
                 (12, 16, (55, 62, 67, 71)), (16, 24, (48, 55, 60, 64, 67, 72, 76))],
                "T . C C T . . C T . . C T r r r T . . . . . . ."),
    "fanfare_captain": (0.155, "72 - 72 74 76 72 | 74 - 71 67 69 71 | 72 76 79 81 79 76 | 84 - - 79 - 79 | 84 - - - - -",
                        [(0, 3, (48, 60, 64, 67)), (3, 6, (48, 60, 64, 67)), (6, 9, (43, 59, 62, 67)), (9, 12, (43, 59, 62, 67)),
                         (12, 15, (48, 60, 64, 67)), (15, 18, (53, 60, 65, 69)), (18, 21, (48, 60, 64, 67)),
                         (21, 24, (43, 59, 62, 65)), (24, 30, (48, 55, 60, 64, 67, 72))],
                        "T . . C . . T . . C . . T . . C . C T . . T r r T . . . . ."),
}

def brass(track, start, seconds, midi, volume):
    """Un cuivre : ses aigus s'ouvrent apres l'attaque, puis il tremble un peu."""
    t = np.arange(int(RATE * seconds)) / RATE
    f = 440 * 2 ** ((midi - 69) / 12)
    shake = 0.004 * np.clip((t - 0.25) / 0.3, 0, 1) * np.sin(2 * np.pi * 5.5 * t)
    turn = 2 * np.pi * np.cumsum(f * (1 + shake)) / RATE
    bright = np.minimum(1, t / 0.05) * (0.55 + 0.45 * np.exp(-t * 3))
    sound = sum(np.sin(turn * k) / k * bright ** (k / 3) for k in range(1, 11) if f * k < 9000)
    ends = np.minimum(1, t / 0.012) * np.clip((seconds - t) / min(0.12, seconds / 2), 0, 1)
    add(track, start, sound * ends * volume)

def fanfare(number):
    eighth, theme, chords, drums = FANFARES[number]
    count = len(drums.split())
    captain = number == "fanfare_captain"
    # Un peu de silence a la fin, pour l'echo de la salle.
    track = np.zeros(int(RATE * (count * eighth + 1.1)))
    rng = np.random.default_rng(9)
    last = max(i for i, _, _ in events(theme.replace("|", " ")))
    for i, length, midi in events(theme.replace("|", " ")):
        lasts = length * eighth * (1.0 if i == last else 0.92)
        if captain:  # un accordeon, et un sifflet par-dessus
            play(track, i * eighth, lasts, int(midi), ("square", 0.125, 0.012, 2.0, 0.005), 0.3)
            play(track, i * eighth, lasts, int(midi) + 0.08, ("saw", 0, 0.012, 2.0, 0.004), 0.2)
            play(track, i * eighth, lasts, int(midi) + 12, VOICES["sifflet"], 0.12)
        else:
            brass(track, i * eighth, lasts, int(midi), 0.3)
            brass(track, i * eighth, lasts, int(midi) - 12, 0.12)
    for begin, end, notes in chords:
        final = end == count
        for midi in notes:
            brass(track, begin * eighth, (end - begin) * eighth * (1.0 if final else 0.7), midi, 0.075)
        play(track, begin * eighth, (end - begin) * eighth * 0.9, notes[0] - 12, ("triangle", 0, 0.005, 1.5, 0), 0.4)
        if final:
            for k in range(12):  # des clochettes montent sur le dernier accord
                midi = (72, 76, 79, 84)[k % 4] + 12 * (k // 4)
                play(track, begin * eighth + k * 0.07, 0.6, midi, VOICES["cloche"], 0.1 * (1 - k / 18))
            t = np.arange(int(RATE * 1.6)) / RATE  # et la cymbale
            add(track, begin * eighth, np.diff(rng.uniform(-1, 1, len(t) + 1)) * np.exp(-t * 3.2) * 0.13)
    for i, symbol in enumerate(drums.split()):
        if symbol == "T":
            add(track, i * eighth, tom(66) * 0.8)
        elif symbol == "C":
            add(track, i * eighth, rattle(rng, 0.13, 28, 0.2))
        elif symbol == "r":
            for k in range(3):
                add(track, (i + k / 3) * eighth, rattle(rng, 0.07, 45, 0.13 + 0.03 * k))
    # Rien ne revient au debut : ce n'est pas une boucle.
    wet = np.concatenate([track, np.zeros(RATE * 2)])
    song = (wet + 0.25 * room(wet, 1.2))[:len(track)]
    song *= np.clip((len(song) - np.arange(len(song))) / (RATE * 0.5), 0, 1)
    song *= 1.15 * LOUDNESS / loudness(song[:int(RATE * count * eighth)])
    return np.tanh(song * 1.1) / 1.1

def tune(number):
    """La melodie a fredonner : la duree d'une croche, puis chaque note (sa place et sa
    longueur, en croches, et sa hauteur MIDI), ramenee dans la voix de Kitsu."""
    tempo, root, scale, lead, bass, drums, *_ = SONGS[number]
    beats = len(DRUMS[drums].split())
    themes, parts = form_of(number)
    notes = [[part * 4 * beats + i, length, note(scale, root, int(degree))]
             for part, name in enumerate(parts)
             for i, length, degree in events(themes[name[0]][1].replace("|", " "))]
    middle = sum(pitch for *_, pitch in notes) / len(notes)
    shift = 12 * round((VOICE - middle) / 12)
    return {"eighth": 60 / tempo / 2, "length": len(parts) * 4 * beats,
            "notes": [[i, length, pitch + shift] for i, length, pitch in notes]}

def save_tunes():
    tunes = {str(number): tune(number) for number in SONGS if number not in QUIET}
    with open("assets/sounds/tunes.json", "w") as file:
        json.dump(tunes, file, separators=(",", ":"))

def folder_of(number):
    return "assets/sounds" if number == "music" or number in FANFARES else OUT

def save(number, song, quality=3):
    with tempfile.TemporaryDirectory() as folder:
        path = os.path.join(folder, "s.wav")
        with wave.open(path, "wb") as f:
            f.setnchannels(1)
            f.setsampwidth(2)
            f.setframerate(RATE)
            f.writeframes((song * 32767).astype("<i2").tobytes())
        subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-i", path,
                        "-c:a", "libvorbis", "-q:a", str(quality), f"{folder_of(number)}/{number}.ogg"], check=True)

if __name__ == "__main__":
    os.makedirs(OUT, exist_ok=True)
    save_tunes()
    if "tunes" in sys.argv:
        sys.exit()
    # Sans rien dire de plus : toutes. Sinon, seulement celles-la.
    everything = [*SONGS, "music", *FANFARES]
    wanted = [n for n in everything if str(n) in sys.argv[1:]] or everything
    for number in wanted:
        if number in FANFARES:
            save(number, fanfare(number))
        elif "layers" not in sys.argv:
            save(number, lounge() if number == "music" else compose(number))
        if number in SONGS and number not in QUIET:
            for kind in LAYERS:
                save(f"{number}_{kind}", layer(number, kind), quality=0)
    print(f"{len(wanted)} musiques generees")
