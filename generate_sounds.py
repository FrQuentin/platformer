"""Genere les sons dans assets/sounds/ (il faut ffmpeg : brew install ffmpeg)."""
import math, os, random, struct, subprocess, tempfile, wave

RATE = 44100
os.makedirs("assets/sounds", exist_ok=True)
random.seed(1)

def freq(midi):
    return 440.0 * 2 ** ((midi - 69) / 12)

def tone(start, end, duration, shape="square", volume=0.3):
    """Note dont la frequence glisse de start a end."""
    n, phase, out = int(RATE * duration), 0.0, []
    for i in range(n):
        phase = (phase + (start + (end - start) * i / n) / RATE) % 1.0
        if shape == "square":
            v = 1.0 if phase < 0.5 else -1.0
        elif shape == "triangle":
            v = 4 * abs(phase - 0.5) - 1
        else:  # bruit
            v = random.uniform(-1, 1)
        # Attaque et fin adoucies pour eviter les "clics".
        envelope = min(1.0, i / 200, (n - i) / (n * 0.4))
        out.append(v * volume * envelope)
    return out

def boing(duration=0.5):
    """Un ressort : la note monte en tremblant, de moins en moins fort."""
    n, phase, out = int(RATE * duration), 0.0, []
    for i in range(n):
        t = i / RATE
        wobble = 1 + 0.32 * math.exp(-t * 5) * math.sin(2 * math.pi * 17 * t)
        phase = (phase + (170 + 330 * t / duration) * wobble / RATE) % 1.0
        v = 0.75 * (4 * abs(phase - 0.5) - 1) + 0.25 * (1.0 if phase < 0.5 else -1.0)
        envelope = min(1.0, i / 150) * math.exp(-t * 6) * min(1.0, (n - i) / (n * 0.2))
        out.append(v * 0.5 * envelope)
    return out

def notes(midis, duration, **kw):
    return [s for m in midis for s in tone(freq(m), freq(m), duration, **kw)]

def mix(a, b):
    n = max(len(a), len(b))
    a, b = a + [0.0] * (n - len(a)), b + [0.0] * (n - len(b))
    return [x + y for x, y in zip(a, b)]

def save(name, samples):
    with tempfile.TemporaryDirectory() as tmp:
        path = os.path.join(tmp, "s.wav")
        with wave.open(path, "wb") as f:
            f.setnchannels(1)
            f.setsampwidth(2)
            f.setframerate(RATE)
            f.writeframes(b"".join(
                struct.pack("<h", int(max(-1, min(1, s)) * 32767)) for s in samples))
        # Bevy lit l'OGG Vorbis sans option supplementaire.
        subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-i", path,
                        "-c:a", "libvorbis", f"assets/sounds/{name}.ogg"], check=True)

save("jump", tone(260, 620, 0.16))
save("coin", notes([83], 0.07) + notes([88], 0.22))
save("stomp", mix(tone(320, 70, 0.16), tone(1, 1, 0.08, "noise", 0.25)))
save("hurt", tone(440, 90, 0.45))
save("click", notes([72, 79], 0.05))
save("win", notes([72, 76, 79, 84], 0.12) + notes([79], 0.12) + notes([84], 0.5))
save("lose", notes([67, 63, 60], 0.22) + notes([55], 0.6))
save("dash", mix(tone(1, 1, 0.2, "noise", 0.22), tone(900, 240, 0.2, "triangle", 0.3)))
save("smash", mix(tone(1, 1, 0.22, "noise", 0.45), tone(180, 50, 0.2, "square", 0.25)))
save("boing", boing())

# Musique : 8 mesures de 8 croches, composees pour ce jeu (0 = silence).
EIGHTH = 60 / 140 / 2
MELODY = [
    76, 0, 79, 76, 72, 0, 74, 76,   77, 0, 81, 77, 74, 0, 72, 74,
    76, 0, 79, 83, 84, 0, 83, 79,   81, 79, 77, 74, 79, 0, 0, 0,
    76, 0, 79, 76, 72, 0, 74, 76,   77, 0, 81, 84, 83, 0, 81, 79,
    84, 0, 79, 76, 77, 81, 79, 74,  72, 0, 76, 79, 72, 0, 0, 0,
]
ROOTS = [48, 53, 48, 55, 48, 53, 48, 48]

melody, bass = [], []
for m in MELODY:
    melody += notes([m], EIGHTH, volume=0.16) if m else [0.0] * int(RATE * EIGHTH)
for root in ROOTS:
    bass += notes([root, root + 12, root + 7, root + 12] * 2, EIGHTH,
                  shape="triangle", volume=0.22)
save("music", mix(melody, bass))
# Les musiques des niveaux : voir generate_music.py.
print("Sons generes dans assets/sounds/")
