"""Ecoute la voix avec Whisper (pip install faster-whisper scipy), et garde la
prise la mieux comprise de chaque phrase : target/devlog/takes_fr.json. Celles
qu'il comprend mal vont dans unclear_fr.json, pour voice.py."""
import difflib
import json
import re
import sys
import unicodedata
from concurrent.futures import ThreadPoolExecutor

import numpy as np
import scipy.io.wavfile as wavfile
from faster_whisper import WhisperModel

sys.path.insert(0, "devlog")
import voice

LANGUAGE = sys.argv[1]
GOOD = 0.93
MODEL = WhisperModel("small", compute_type="int8", num_workers=3, cpu_threads=3)


def words(text):
    text = unicodedata.normalize("NFD", text.lower().replace("œ", "oe")).encode("ascii", "ignore").decode()
    text = re.sub(r"[^a-z0-9]+", " ", text)
    return re.sub(r"\b(kitsou|kitsoo|kitsu)\b", "qui dessous", text).split()


def score(text, path):
    rate, wave = wavfile.read(path)
    wave = wave.astype(np.float32) / max(1e-6, np.abs(wave.astype(np.float32)).max())
    places = np.arange(0, len(wave) / rate, 1 / 16000)
    wave = np.interp(places, np.arange(len(wave)) / rate, wave).astype(np.float32)
    heard = " ".join(part.text for part in MODEL.transcribe(wave, language=LANGUAGE)[0])
    return difflib.SequenceMatcher(None, words(voice.spoken(text, LANGUAGE)), words(heard)).ratio(), heard


def choose(text):
    best = (-1, "", None)
    for take in voice.TAKES:
        path = voice.place(text, LANGUAGE, take)
        if best[0] < GOOD and path.exists():
            best = max(best, (*score(text, path), path), key=lambda found: found[0])
    return best


texts = voice.lines(LANGUAGE)
with ThreadPoolExecutor(3) as pool:
    takes = list(pool.map(choose, texts))
(voice.WORK / f"takes_{LANGUAGE}.json").write_text(json.dumps({t: str(take[2]) for t, take in zip(texts, takes)}))
unclear = [text for text, take in zip(texts, takes) if take[0] < GOOD]
(voice.WORK / f"unclear_{LANGUAGE}.json").write_text(json.dumps(unclear))
for text, (mark, heard, path) in zip(texts, takes):
    if mark < GOOD:
        print(f"{mark:.2f} {path.name} | {voice.spoken(text, LANGUAGE)}\n     -> {heard}")
