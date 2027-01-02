"""Ecrit les sons du jeu en OGG Vorbis, pour generate_sounds.py et generate_music.py
(pip install soundfile). Le ffmpeg de Homebrew ne sait plus le faire."""
import numpy as np
import soundfile

# En une seule fois, une longue musique peut faire planter l'encodeur.
BLOCK = 1 << 16

def write(path, samples, rate, quality=3):
    """`samples` : de -1 a 1, en mono. `quality` : de 0 a 10, comme celle de Vorbis."""
    samples = (np.clip(samples, -1, 1) * 32767).astype("<i2")
    with soundfile.SoundFile(path, "w", rate, 1, format="OGG", subtype="VORBIS",
                             compression_level=1 - quality / 10) as file:
        for start in range(0, len(samples), BLOCK):
            file.write(samples[start:start + BLOCK])
