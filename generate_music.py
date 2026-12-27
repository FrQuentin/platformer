"""Compose les musiques des niveaux, de la carte et de l'histoire dans assets/sounds/levels/
(pip install numpy, et ffmpeg : brew install ffmpeg).

Chaque musique a un theme A et un theme B de 4 mesures, joues A A B A.
Une melodie est ecrite en degres de la gamme : 0 = la tonique, 7 = la meme a
l'octave, "-" prolonge la note, "." est un silence. Un symbole = une croche.
"""
import os, subprocess, sys, tempfile, wave
import numpy as np

RATE = 44100
OUT = "assets/sounds/levels"
LOUDNESS = 0.17  # le meme pour toutes, comme music.ogg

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

def compose(number):
    tempo, root, scale, lead, bass, drums, echo, chords_a, a, chords_b, b = SONGS[number]
    beats = len(DRUMS[drums].split())
    eighth = 60 / tempo / 2
    check(number, chords_a, a, beats)
    check(number, chords_b, b, beats)
    size = int(RATE * eighth * beats * 16)
    melody, backing = np.zeros(size), np.zeros(size)
    # Ramene chaque partie dans une octave agreable a l'oreille.
    low = root - 12 if root >= 60 else root
    high = root + 12 if root < 60 and root != 54 else root
    for part, (chords, theme) in enumerate([(chords_a, a), (chords_a, a), (chords_b, b), (chords_a, a)]):
        begin = part * 4 * beats
        for i, length, degree in events(theme.replace("|", " ")):
            midi = note(scale, high, int(degree))
            play(melody, (begin + i) * eighth, length * eighth * 0.95, midi, VOICES[lead], 0.3)
            if part == 3:  # le dernier A est double a la tierce
                play(melody, (begin + i) * eighth, length * eighth * 0.95,
                     note(scale, high, int(degree) - 2), VOICES[lead], 0.12)
        for bar, chord in enumerate(chords):
            first = begin + bar * beats
            for i, length, step in events(BASSES[bass]):
                midi = note(scale, low - 12, chord + int(step))
                play(backing, (first + i) * eighth, length * eighth * 0.9, midi,
                     ("triangle", 0, 0.005, 1.5, 0), 0.38)
            if beats == 6:  # valse : l'accord sur les temps 2 et 3
                strums = [(i, step) for i in (2, 4) for step in (0, 2, 4)]
            elif part == 0:
                strums = []
            else:  # accord egrene
                strums = [(i, [0, 2, 4, 2][i % 4]) for i in range(beats)]
            for i, step in strums:
                play(backing, (first + i) * eighth, eighth * 0.8, note(scale, low, chord + step),
                     ("square", 0.25, 0.005, 0.15, 0), 0.1)
            for i, symbol in enumerate(DRUMS[drums].split()):
                if symbol != ".":
                    add(backing, (first + i) * eighth, drum(symbol))
    delay = int(RATE * eighth * 3)
    melody += echo * np.roll(melody, delay) + echo**2 * np.roll(melody, 2 * delay)
    song = melody + backing
    song *= LOUDNESS / loudness(song)
    return np.tanh(song * 1.1) / 1.1  # arrondit les cretes

def save(number, song):
    with tempfile.TemporaryDirectory() as folder:
        path = os.path.join(folder, "s.wav")
        with wave.open(path, "wb") as f:
            f.setnchannels(1)
            f.setsampwidth(2)
            f.setframerate(RATE)
            f.writeframes((song * 32767).astype("<i2").tobytes())
        subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-i", path,
                        "-c:a", "libvorbis", f"{OUT}/{number}.ogg"], check=True)

if __name__ == "__main__":
    os.makedirs(OUT, exist_ok=True)
    # Sans rien dire de plus : toutes. Sinon, seulement celles-la.
    wanted = [n for n in SONGS if str(n) in sys.argv[1:]] or SONGS
    for number in wanted:
        save(number, compose(number))
    print(f"{len(wanted)} musiques generees dans {OUT}/")
