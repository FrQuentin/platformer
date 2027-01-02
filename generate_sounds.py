"""Genere les sons dans assets/sounds/ (pip install numpy soundfile).

Tous sont mis au meme niveau, a l'oreille : voir LOUDNESS."""
import math, os, random

import numpy as np

import ogg

RATE = 44100
os.makedirs("assets/sounds/ambience", exist_ok=True)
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

# Le volume ressenti, en decibels. Un nouveau son est "normal" sans rien faire.
# Les musiques sont a -13 (voir generate_music.py), et le jeu les joue moins fort.
NORMAL = -14
LOUDNESS = {
    # Discrets : les menus et l'editeur.
    **dict.fromkeys(["click", "place", "erase", "undo", "redo", "page"], -17),
    # Encore plus discret : il revient a chaque bouton survole.
    "select": -22,
    # Le carnet de souvenirs s'ouvre, tout doux.
    "memories": -16,
    # Une petite phrase, par-dessus le jeu.
    "chirp": -20, "mumble": -20,
    # Il revient cinq fois par seconde.
    "climb": -20,
    "boo": -19,
    "stem": -20,
    "tick": -24,
    # Ses pas : six par seconde quand il court.
    **dict.fromkeys(["step_" + floor for floor in ("grass", "stone", "sand", "snow", "ice", "metal", "wood", "soft")], -25),
    # Une toute petite bete.
    "scurry": -24, "scamper": -24,
    # Une chaine, au passage d'un dash.
    "clink": -23,
    # Quelques graviers, a chaque atterrissage au bord du vide.
    "pebbles": -21,
    # Ce que prepare un boss : par-dessus la musique du combat.
    **dict.fromkeys(["omen_" + trick for trick in ("burrow", "dung", "swarm", "ring", "candy", "blobs", "blink", "tails",
                                                   "hook", "kegs", "wave", "spiral")], -12.5),
    "cuddle": -20,
    # Forts : les grands chocs, et les grands moments.
    **dict.fromkeys(["tnt", "explosion", "cannon", "crusher", "thunder", "hurt", "bellow", "howl", "win", "lose", "medal",
                     "achievement"], -11.5),
    # En boucle, derriere tout le reste.
    **dict.fromkeys(["ambience/portal", "ambience/laser", "ambience/bonus", "ambience/star"], -21),
    # Le fond de chaque monde : on le remarque surtout quand la musique se calme.
    **dict.fromkeys(["ambience/" + world for world in ("meadow", "cave", "desert", "ice", "haunted", "clouds", "factory",
                                                       "space", "candy", "ocean", "neon", "castle", "island", "pirate",
                                                       "cellar")], -25),
}
CEILING = 0.89

def loudness(samples):
    """Le plus fort passage de 0,2 s, avec le filtre K de la norme BS.1770 : les
    aigus comptent plus que les graves, et un son tres court parait moins fort."""
    n = len(samples) + RATE // 2
    z = np.exp(-2j * np.pi * np.fft.rfftfreq(n))
    def biquad(f, q, high, band):
        k = math.tan(math.pi * f / RATE)
        b = [high + band * k / q + k * k, 2 * (k * k - high), high - band * k / q + k * k]
        a = [1 + k / q + k * k, 2 * (k * k - 1), 1 - k / q + k * k]
        return (b[0] + b[1] * z + b[2] * z * z) / (a[0] + a[1] * z + a[2] * z * z)
    shelf = 10 ** (3.999843853973347 / 20)
    curve = biquad(1681.974450955533, 0.7071752369554196, shelf, shelf ** 0.4996667741545416)
    k = math.tan(math.pi * 38.13547087602444 / RATE)
    curve = curve * (1 - z) ** 2 / (1 + k / 0.5003270373238773 + k * k + 2 * (k * k - 1) * z + (1 - k / 0.5003270373238773 + k * k) * z * z)
    heard = np.fft.irfft(np.fft.rfft(samples, n) * curve, n)
    total = np.concatenate([[0.0], np.cumsum(heard ** 2)])
    window = RATE // 5
    return 10 * math.log10((total[window:] - total[:-window]).max() / window + 1e-12) - 0.691

def level(name, samples):
    """Monte ou baisse le son a son niveau ; ses pointes s'arrondissent au lieu de saturer."""
    # stomp_b est aussi fort que stomp.
    family = name[:-2] if name[-2:] in ("_b", "_c", "_d") else name
    wanted, sound = LOUDNESS.get(family, NORMAL), np.array(samples)
    gain, knee = 1.0, 0.6
    for _ in range(12):
        out = sound * gain
        over = np.abs(out) > knee
        if np.abs(out).max() > CEILING:
            room = CEILING - knee
            out[over] = np.sign(out[over]) * (knee + room * np.tanh((np.abs(out[over]) - knee) / room))
        gain *= 10 ** ((wanted - loudness(out)) / 20)
    return out.tolist()

def save(name, samples):
    ogg.write(f"assets/sounds/{name}.ogg", level(name, samples), RATE)

save("jump", tone(260, 620, 0.16))
save("coin", notes([83], 0.07) + notes([88], 0.22))
save("stomp", mix(tone(320, 70, 0.16), tone(1, 1, 0.08, "noise", 0.25)))
save("hurt", tone(440, 90, 0.45))
save("click", notes([72, 79], 0.05))
save("select", tone(freq(76), freq(79), 0.045, "triangle"))
save("win", notes([72, 76, 79, 84], 0.12) + notes([79], 0.12) + notes([84], 0.5))
save("lose", notes([67, 63, 60], 0.22) + notes([55], 0.6))
save("dash", mix(tone(1, 1, 0.2, "noise", 0.22), tone(900, 240, 0.2, "triangle", 0.3)))
save("smash", mix(tone(1, 1, 0.22, "noise", 0.45), tone(180, 50, 0.2, "square", 0.25)))
save("boing", boing())

# Les bonus : chacun son bruit.
def bells(midis, step, length, volume=0.3, loop=None):
    """Des notes de clochette qui se chevauchent. `loop` : duree d'une boucle,
    dont la fin deborde sur le debut."""
    n = int(RATE * (loop or step * (len(midis) - 1) + length))
    out = [0.0] * n
    for k, midi in enumerate(midis):
        if not midi:
            continue
        start, f = int(RATE * step * k), freq(midi)
        for i in range(int(RATE * length)):
            if not loop and start + i >= n:
                break
            t = i / RATE
            v = math.sin(2 * math.pi * f * t) + 0.3 * math.sin(4 * math.pi * f * t)
            fade = min(1.0, i / 150) * math.exp(-t * 5 / length) * (1 - t / length)
            out[(start + i) % n] += v * volume * fade
    return out

save("gem", bells([88, 92, 95, 100], 0.05, 0.4))
save("heart", bells([72, 76, 79, 84], 0.09, 0.5))
save("star", notes([72, 76, 79, 84, 88, 91], 0.06, volume=0.2) + notes([96], 0.3, volume=0.2))
save("wings", mix(tone(420, 1250, 0.4, "triangle", 0.3), bells([79, 86, 91], 0.1, 0.35, 0.2)))
save("bubble", tone(300, 700, 0.12, "triangle", 0.4) + tone(420, 1000, 0.16, "triangle", 0.4))
save("pop", mix(tone(900, 180, 0.12, "triangle", 0.35), tone(1, 1, 0.06, "noise", 0.18)))
# Il perd sa bulle ou sa forme de loup : une petite melodie qui degringole en trebuchant,
# le temps de la mise en scene (voir boost.rs), avant que la bulle n'eclate.
save("unshield", mix(notes([84, 79, 82, 77, 79, 74, 75, 70, 67], 0.062, volume=0.17),
                     notes([60, 58, 55, 51, 48], 0.1116, shape="triangle", volume=0.3)))
save("flame", mix(tone(1, 1, 0.25, "noise", 0.12), tone(330, 880, 0.25, "triangle", 0.35)))
save("checkpoint", bells([79, 84, 91], 0.12, 0.6))
save("achievement", bells([72, 76, 79, 84, 79, 84, 88, 91], 0.08, 0.7, 0.28))
# Il glisse le long du mat du drapeau.
save("slide", tone(1250, 380, 0.65, "triangle", 0.4))
save("portal", mix(tone(1100, 160, 0.4, "triangle", 0.35), tone(200, 1300, 0.4, "triangle", 0.2)))

# Une presse qui s'ecrase : un choc sourd, puis le metal qui resonne.
def clang(duration=0.45):
    out = []
    for i in range(int(RATE * duration)):
        t = i / RATE
        ring = sum(math.sin(2 * math.pi * f * t) for f in (311, 467, 743, 1129)) / 4
        out.append(0.3 * ring * min(1.0, i / 60) * math.exp(-t * 11) * (1 - t / duration))
    return out

save("crusher", mix(mix(tone(130, 38, 0.28, "triangle", 0.6), tone(1, 1, 0.07, "noise", 0.2)), clang()))

# Un geyser de sable : un grondement, puis un souffle qui retombe.
def gush(duration=1.4):
    out, low = [], 0.0
    for i in range(int(RATE * duration)):
        t = i / RATE
        low += (random.uniform(-1, 1) - low) * (0.05 + 0.16 * math.exp(-t * 3))
        rumble = math.sin(2 * math.pi * (62 - 14 * t) * t)
        out.append((1.1 * low + 0.16 * rumble) * min(1.0, t / 0.05) * (1 - t / duration) ** 1.2)
    return out

save("geyser", gush())

# Un canon : une detonation sourde, puis la fumee qui siffle.
def blast(duration=0.7):
    out, low = [], 0.0
    for i in range(int(RATE * duration)):
        t = i / RATE
        low += (random.uniform(-1, 1) - low) * (0.05 + 0.5 * math.exp(-t * 30))
        boom = math.sin(2 * math.pi * (48 * t + 5 * (1 - math.exp(-t * 26))))
        out.append((0.7 * boom * math.exp(-t * 9) + 1.3 * low * math.exp(-t * 7)) * (1 - t / duration))
    return out

save("cannon", blast())

# Le canon du pic gele : un souffle rond, puis du givre qui tinte.
def frosty_pop(duration=0.5):
    out, low = [], 0.0
    for i in range(int(RATE * duration)):
        t = i / RATE
        low += (random.uniform(-1, 1) - low) * 0.25
        boom = math.sin(2 * math.pi * (95 * t + 4 * (1 - math.exp(-t * 30))))
        chime = sum(math.sin(2 * math.pi * f * t) for f in (1568, 2093, 3136)) / 3
        v = 0.6 * boom * math.exp(-t * 14) + 0.5 * low * math.exp(-t * 12) + 0.12 * chime * math.exp(-t * 9)
        out.append(v * min(1.0, i / 60) * (1 - t / duration))
    return out

save("ice_shot", frosty_pop())

# Un bloc de glace qui se brise : un craquement, puis des eclats qui tombent.
def shatter(duration=0.55):
    shards = [(random.uniform(0, 0.22), random.uniform(1800, 5200), random.uniform(18, 40)) for _ in range(14)]
    out = []
    for i in range(int(RATE * duration)):
        t = i / RATE
        v = 0.3 * random.uniform(-1, 1) * math.exp(-t * 38)
        for start, f, fade in shards:
            if t > start:
                v += 0.09 * math.sin(2 * math.pi * f * (t - start)) * math.exp(-(t - start) * fade)
        out.append(v * min(1.0, i / 40) * (1 - t / duration))
    return out

save("shatter", shatter())

# Un plongeon : un claquement, puis des gouttes qui retombent.
def plunge(duration=0.8):
    out, low = [], 0.0
    for i in range(int(RATE * duration)):
        t = i / RATE
        low += (random.uniform(-1, 1) - low) * (0.12 + 0.35 * math.exp(-t * 9))
        drops = math.sin(2 * math.pi * (380 + 260 * math.sin(t * 47)) * t) * 0.1 * max(0.0, math.sin(t * 40))
        out.append((low * math.exp(-t * 5) + drops * math.exp(-t * 4)) * min(1.0, t / 0.01) * (1 - t / duration))
    return out

save("splash", plunge())

# Les ambiances, en boucle : voir src/ambience.rs. Chaque frequence fait un
# nombre entier de tours dans la boucle, pour qu'on n'entende pas le raccord.
def hum(duration, waves, pulse, depth, volume):
    """`waves` : (frequence, force). `pulse` : battements par seconde."""
    whole = lambda f: round(f * duration) / duration
    waves, pulse = [(whole(f), v) for f, v in waves], whole(pulse)
    out = []
    for i in range(int(RATE * duration)):
        t = i / RATE
        beat = 1 - depth * (0.5 + 0.5 * math.sin(2 * math.pi * pulse * t))
        out.append(volume * beat * sum(v * math.sin(2 * math.pi * f * t) for f, v in waves))
    return out

save("ambience/portal", hum(4, [(110, 0.5), (110.5, 0.5), (165, 0.4), (220.75, 0.3), (330, 0.15), (441, 0.1)],
                            0.75, 0.6, 0.22))
save("ambience/laser", hum(2, [(120 * k, 1 / k) for k in range(1, 10)], 24, 0.35, 0.13))
save("ambience/bonus", bells([84, 0, 91, 0, 88, 0, 96, 0], 0.3, 0.9, 0.12, loop=2.4))
save("ambience/star", bells([72, 79, 84, 88, 74, 81, 86, 89], 0.1, 0.25, 0.2, loop=0.8))

# Les musiques, celle de l'accueil comprise : voir generate_music.py.
print("Sons generes dans assets/sounds/")

# Une stalactite qui se detache : la glace craque, par petits coups secs.
def crack(duration=0.42):
    clicks = [(k * 0.055 + random.uniform(0, 0.02), random.uniform(900, 2600)) for k in range(7)]
    out = []
    for i in range(int(RATE * duration)):
        t, v = i / RATE, 0.0
        for k, (start, f) in enumerate(clicks):
            if t > start:
                fade = math.exp(-(t - start) * 90)
                v += (0.1 + 0.03 * k) * fade * (random.uniform(-1, 1) + math.sin(2 * math.pi * f * (t - start)))
        out.append(v * min(1.0, i / 40) * (1 - t / duration))
    return out

save("crack", crack())

# Celle de la grotte s'ecrase : un choc sourd, puis des cailloux qui roulent.
def rubble(duration=0.6):
    stones = [(random.uniform(0.03, 0.4), random.uniform(240, 700), random.uniform(0.08, 0.2)) for _ in range(12)]
    out, low = [], 0.0
    for i in range(int(RATE * duration)):
        t = i / RATE
        low += (random.uniform(-1, 1) - low) * 0.18
        v = 0.45 * math.sin(2 * math.pi * 85 * t) * math.exp(-t * 20) + 1.2 * low * math.exp(-t * 14)
        for start, f, loud in stones:
            if t > start:
                v += loud * math.sin(2 * math.pi * f * (t - start)) * math.exp(-(t - start) * 60)
        out.append(v * min(1.0, i / 40) * (1 - t / duration))
    return out

save("rubble", rubble())

# Une plante carnivore : deux coups de dents, puis une qui crache du feu.
save("chomp", mix(tone(210, 330, 0.09, "triangle", 0.4), tone(1, 1, 0.03, "noise", 0.12))
     + [0.0] * int(RATE * 0.05) + mix(tone(180, 290, 0.1, "triangle", 0.4), tone(1, 1, 0.03, "noise", 0.12)))

def fire_spit(duration=0.45):
    out, low = [], 0.0
    for i in range(int(RATE * duration)):
        t = i / RATE
        low += (random.uniform(-1, 1) - low) * (0.08 + 0.4 * math.exp(-t * 12))
        thump = math.sin(2 * math.pi * (190 - 160 * t) * t) * math.exp(-t * 16)
        out.append((0.9 * low * math.exp(-t * 5) + 0.35 * thump) * min(1.0, t / 0.015) * (1 - t / duration))
    return out

save("spit", fire_spit())

# Une mine : son bip, puis l'explosion etouffee par l'eau, et ses bulles.
save("beep", tone(1180, 1180, 0.07, "square", 0.16))

# Le laser du rover.
save("laser", mix(tone(1500, 260, 0.24, "square", 0.16), tone(760, 130, 0.24, "triangle", 0.25)))

def deep_blast(duration=1.1):
    bubbles = [(random.uniform(0.15, 0.8), random.uniform(260, 620)) for _ in range(12)]
    out, low = [], 0.0
    for i in range(int(RATE * duration)):
        t = i / RATE
        low += (random.uniform(-1, 1) - low) * (0.03 + 0.3 * math.exp(-t * 18))
        boom = math.sin(2 * math.pi * (38 * t + 4 * (1 - math.exp(-t * 20))))
        v = 0.75 * boom * math.exp(-t * 5) + 1.6 * low * math.exp(-t * 4)
        for start, f in bubbles:
            if start < t < start + 0.08:
                s = t - start
                v += 0.08 * math.sin(2 * math.pi * (f + 2500 * s) * s) * math.sin(math.pi * s / 0.08)
        out.append(v * min(1.0, i / 60) * (1 - t / duration))
    return out

save("explosion", deep_blast())

def dry_blast(duration=0.9):
    """La TNT : un claquement sec, puis un grondement et des gravats."""
    dice = random.Random(7)  # a part : les autres sons ne changent pas
    chunks = [(dice.uniform(0.2, 0.7), dice.uniform(140, 320)) for _ in range(9)]
    out, low = [], 0.0
    for i in range(int(RATE * duration)):
        t = i / RATE
        noise = dice.uniform(-1, 1)
        low += (noise - low) * (0.06 + 0.6 * math.exp(-t * 14))
        boom = math.sin(2 * math.pi * (45 * t + 5 * (1 - math.exp(-t * 24))))
        v = 0.7 * boom * math.exp(-t * 6) + 1.3 * low * math.exp(-t * 5) + 0.35 * noise * math.exp(-t * 40)
        for start, f in chunks:
            if start < t < start + 0.05:
                v += 0.1 * math.sin(2 * math.pi * f * (t - start)) * (1 - (t - start) / 0.05)
        out.append(v * min(1.0, i / 40) * (1 - t / duration))
    return out

save("tnt", dry_blast())

def pipe_slide(duration=0.42):
    """Trois "blop" qui descendent, comme dans un tuyau creux."""
    out, phase = [], 0.0
    for i in range(int(RATE * duration)):
        t = i / RATE
        beat = t % 0.14
        pitch = (330 - 75 * int(t / 0.14)) * (1 - 2.6 * beat)
        phase += pitch / RATE
        v = 0.6 * math.sin(2 * math.pi * phase) + 0.2 * math.sin(4 * math.pi * phase)
        out.append(0.6 * v * min(1.0, beat / 0.006) * math.exp(-beat * 11) * min(1.0, (0.14 - beat) / 0.01))
    return out

save("pipe", pipe_slide())

def thunder(duration=1.0):
    """Un claquement, puis un grondement qui s'eloigne."""
    n, low, out = int(RATE * duration), 0.0, []
    for i in range(n):
        t = i / RATE
        noise = random.uniform(-1, 1)
        low += (noise - low) * 0.035
        snap = noise * math.exp(-t * 26) * 0.5
        roll = low * 2.6 * math.exp(-t * 3.6) * (0.75 + 0.25 * math.sin(2 * math.pi * 9 * t))
        out.append((snap + roll) * min(1.0, i / 60, (n - i) / (n * 0.3)))
    return out

save("thunder", thunder())
save("power", bells([67, 71, 74, 79, 83], 0.07, 0.5, 0.3))
def howl(duration=1.15):
    """Le hurlement du loup : il monte, tient en tremblant, puis retombe."""
    n, phase, out = int(RATE * duration), 0.0, []
    for i in range(n):
        t = i / RATE
        rise = min(1.0, t / 0.28)
        fall = max(0.0, (t - 0.72) / (duration - 0.72))
        pitch = 250 + 270 * rise ** 0.6 - 190 * fall ** 1.4
        pitch *= 1 + 0.018 * rise * math.sin(2 * math.pi * 5.5 * t)
        phase += pitch / RATE
        v = sum(force * math.sin(2 * math.pi * k * phase) for k, force in ((1, 1), (2, 0.42), (3, 0.2), (4, 0.08)))
        out.append(0.3 * v * min(1.0, t / 0.05) * min(1.0, (n - i) / (RATE * 0.3)))
    # Le souffle de la transformation, dessous.
    return mix(out, tone(120, 420, 0.4, "triangle", 0.25))

save("howl", howl())
# Il gobe un monstre : les machoires claquent, puis ca descend.
save("bite", mix(tone(1, 1, 0.05, "noise", 0.22), tone(520, 170, 0.09, "square", 0.18)))
save("gulp", tone(420, 150, 0.09, "triangle", 0.5) + [0.0] * 1300 + tone(140, 330, 0.12, "triangle", 0.5))
save("fire", mix(tone(1, 1, 0.16, "noise", 0.12), tone(380, 950, 0.16, "triangle", 0.32)))
save("medal", mix(bells([76, 83, 88, 95], 0.09, 0.8, 0.3), notes([64, 71, 76], 0.09, shape="triangle", volume=0.2)))

# Une porte : la poignee, les gonds qui grincent, puis le battant qui se referme.
def door(duration=0.8):
    dice = random.Random(7)  # a part : les autres sons ne changent pas
    n = int(RATE * duration)
    out = [0.0] * n

    def ring(start, volume, sounds):
        """Un petit choc : des notes (hauteur, force, vitesse) qui s'eteignent."""
        first = int(RATE * start)
        for i in range(min(n - first, int(RATE * 0.16))):
            t = i / RATE
            v = sum(force * math.sin(2 * math.pi * f * t) * math.exp(-t * fall) for f, force, fall in sounds)
            out[first + i] += v * volume * min(1.0, i / 20)

    latch = [(1500, 1, 90), (2350, 0.7, 120), (3900, 0.4, 200)]
    ring(0.0, 0.28, latch)
    ring(0.05, 0.36, latch)
    # Le bois accroche et lache, de plus en plus vite : c'est ca, un grincement.
    t = 0.11
    while t < 0.5:
        way = (t - 0.11) / 0.39
        swell = math.sin(math.pi * way) ** 0.6
        pitch = 1 + 0.35 * way
        ring(t, 0.34 * swell * dice.uniform(0.75, 1), [(520 * pitch, 1, 70), (1130 * pitch, 0.8, 110), (1900 * pitch, 0.35, 160)])
        t += dice.uniform(0.9, 1.1) / (55 + 75 * way)
    # Le battant : un coup sourd, puis le loquet.
    low, first = 0.0, int(RATE * 0.53)
    for i in range(n - first):
        t = i / RATE
        low += (dice.uniform(-1, 1) - low) * 0.12
        thud = math.sin(2 * math.pi * (105 * t + 4 * (1 - math.exp(-t * 22)) / 2.2))
        fade = min(1.0, i / 40) * min(1.0, (n - first - i) / (RATE * 0.05))
        out[first + i] += (0.5 * thud * math.exp(-t * 17) + 0.9 * low * math.exp(-t * 32)) * fade
    ring(0.56, 0.2, latch)
    return out

save("door", door())
# Un sas en metal : l'air s'echappe, le panneau coulisse, puis se verrouille.
def airlock(duration=0.8):
    dice = random.Random(11)  # a part, comme pour la porte
    n, out, slow, low, turn = int(RATE * duration), [], 0.0, 0.0, 0.0
    lock = 0.5
    for i in range(n):
        t = i / RATE
        noise = dice.uniform(-1, 1)
        # Le pschitt : du bruit sans ses graves.
        slow += (noise - slow) * 0.35
        air = min(1.0, t / 0.012) * (math.exp(-t * 9) + 0.25 * math.exp(-((t - 0.62) / 0.06) ** 2))
        v = (noise - slow) * air
        # Le moteur du panneau, de plus en plus aigu.
        way = (t - 0.1) / (lock - 0.1)
        if 0 < way < 1:
            low += (noise - low) * 0.06
            turn += (150 + 170 * way) / RATE
            hum = math.sin(2 * math.pi * turn) + 0.5 * math.sin(6 * math.pi * turn)
            v += (0.16 * hum + 0.5 * low) * math.sin(math.pi * way) ** 0.5
        # Le verrou : le metal resonne.
        if t > lock:
            u = t - lock
            metal = ((210, 1, 20), (547, 0.7, 24), (1130, 0.6, 28), (1873, 0.45, 34), (2960, 0.3, 45))
            v += 0.33 * min(1.0, u * 1500) * sum(
                force * math.sin(2 * math.pi * f * u) * math.exp(-u * fall) for f, force, fall in metal)
        out.append(v * min(1.0, (n - i) / (RATE * 0.06)))
    return out

save("airlock", airlock())
# La foret sans lumiere : ses animaux.
save("squeak", tone(2500, 3300, 0.06, "triangle", 0.22) + tone(3200, 2200, 0.09, "triangle", 0.22))
save("hiss", tone(1, 1, 0.42, "noise", 0.13))
save("bellow", mix(tone(165, 95, 0.7, "triangle", 0.45), tone(168, 92, 0.7, "square", 0.1)))
# L'ecran de chargement : un souffle grave qui monte, et trois clochettes dans
# la nuit. En la mineur.
def studio(duration=1.9):
    n, out = int(RATE * duration), []
    for i in range(n):
        t = i / RATE
        swell = min(1.0, t / 0.35) * math.exp(-max(0.0, t - 0.35) * 2.2) * min(1.0, (n - i) / (RATE * 0.3))
        pad = sum(force * math.sin(2 * math.pi * freq(m) * t + math.sin(2 * math.pi * 4 * t) * 0.15)
                  for m, force in ((45, 1), (52, 0.6), (57, 0.45)))
        out.append(0.15 * pad * swell)
    return mix(out, bells([76, 81, 88], 0.16, 1.4, 0.24))

save("studio", studio())

# Il attrape une corde (voir rope.rs) : ses pattes claquent dessus, le chanvre
# frotte, puis la vergue grince sous son poids.
def rope(duration=0.62):
    dice = random.Random(8)
    n, out = int(RATE * duration), []
    low = high = thump = 0.0
    beat = 0.0  # le bois colle, puis glisse : une secousse a chaque tour
    knocks = []
    for i in range(n):
        t = i / RATE
        noise = dice.uniform(-1, 1)
        low += (noise - low) * 0.3
        high += (low - high) * 0.06
        hemp = low - high  # ni trop grave, ni trop aigu
        thump += (210 - 420 * min(t, 0.25)) / RATE
        v = 0.55 * math.sin(2 * math.pi * thump) * math.exp(-t * 32) + 1.1 * hemp * math.exp(-t * 60)
        # Les fibres accrochent par petits coups.
        rub = max(0.0, 1 - abs(t - 0.09) / 0.09)
        v += 0.6 * hemp * rub * (0.6 + 0.4 * math.sin(2 * math.pi * 55 * t))
        way = (t - 0.12) / (duration - 0.16)
        if 0 < way < 1:
            beat += (62 + 58 * math.sin(math.pi * way) + 5 * noise) / RATE
            if beat >= 1:
                beat -= 1
                knocks.append((t, dice.uniform(0.7, 1) * math.sin(math.pi * way) ** 0.7))
        knocks = [(start, force) for start, force in knocks if t - start < 0.05]
        for start, force in knocks:
            u = t - start
            v += 0.2 * force * sum(part * math.sin(2 * math.pi * f * u) * math.exp(-u * fall)
                                   for f, part, fall in ((390, 1, 90), (830, 0.8, 120), (1460, 0.45, 170)))
        out.append(v * 0.75 * min(1.0, i / 60, (n - i) / (RATE * 0.05)))
    return out

save("rope", rope())

# Il se pose sur une plateforme a poulie (voir pulley.rs) : la planche cogne,
# puis la roue grince et cliquette en prenant de la vitesse.
def pulley(duration=0.6):
    dice = random.Random(21)
    n, out = int(RATE * duration), []
    thump = squeak = beat = low = click = 0.0
    for i in range(n):
        t = i / RATE
        low += (dice.uniform(-1, 1) - low) * 0.35
        thump += (150 - 260 * min(t, 0.2)) / RATE
        v = 0.8 * math.sin(2 * math.pi * thump) * math.exp(-t * 24) + 0.5 * low * math.exp(-t * 45)
        way = (t - 0.07) / (duration - 0.07)
        if way > 0:
            # Le grincement tremble : le fer n'est pas bien graisse.
            squeak += (620 + 170 * math.sin(math.pi * way) + 45 * math.sin(2 * math.pi * 19 * t)) / RATE
            tone_ = math.sin(2 * math.pi * squeak) + 0.4 * math.sin(4 * math.pi * squeak)
            v += 0.13 * tone_ * math.sin(math.pi * way) ** 1.5 * (0.6 + 0.4 * math.sin(2 * math.pi * 27 * t))
            beat += (9 + 14 * way) / RATE
            if beat >= 1:
                beat -= 1
                click = 1.0
        click *= 1 - 260 / RATE
        v += 0.4 * low * click * (1 - max(way, 0)) ** 0.5
        out.append(v * min(1.0, i / 60, (n - i) / (RATE * 0.08)))
    return out

save("pulley", pulley())

# Il y reste trop longtemps : la corde claque, ses brins fouettent l'air, et les
# planches s'en vont en sifflant vers le bas.
def snap(duration=0.75):
    dice = random.Random(8)
    n, out = int(RATE * duration), []
    low = high = body = whistle = 0.0
    for i in range(n):
        t = i / RATE
        noise = dice.uniform(-1, 1)
        low += (noise - low) * 0.5
        high += (low - high) * 0.12
        body += (95 + 260 * math.exp(-t * 60)) / RATE
        v = 1.1 * noise * math.exp(-t * 130) + 0.8 * math.sin(2 * math.pi * body) * math.exp(-t * 26)
        # Un second claquement, plus petit : le bout qui revient.
        late = t - 0.075
        if late > 0:
            v += 0.5 * (low - high) * math.exp(-late * 55)
            whistle += (900 * math.exp(-late * 2.6)) / RATE
            v += 0.16 * math.sin(2 * math.pi * whistle) * min(1, late * 12) * math.exp(-late * 4)
        out.append(v * min(1.0, i / 20, (n - i) / (RATE * 0.12)))
    return out

save("snap", snap())

# Une caisse se pose : un coup de bois creux, et les planches qui tremblent.
def crate(duration=0.3):
    dice = random.Random(21)
    n, out = int(RATE * duration), []
    low = body = plank = 0.0
    for i in range(n):
        t = i / RATE
        low += (dice.uniform(-1, 1) - low) * 0.22
        body += (88 + 70 * math.exp(-t * 45)) / RATE
        plank += 236 / RATE
        v = 0.9 * math.sin(2 * math.pi * body) * math.exp(-t * 20)
        v += 0.4 * math.sin(2 * math.pi * plank) * math.exp(-t * 34)
        v += 0.9 * low * math.exp(-t * 60)
        late = t - 0.06
        if late > 0:
            v += 0.25 * math.sin(2 * math.pi * plank * 1.3) * math.exp(-late * 48)
        out.append(v * min(1.0, i / 30, (n - i) / (RATE * 0.08)))
    return out

save("crate", crate())

# Il y grimpe : une patte serre la corde, et le chanvre frotte tout bas. Le jeu
# le joue un peu plus aigu pour l'autre patte.
def climb(duration=0.13):
    dice = random.Random(12)
    n, out = int(RATE * duration), []
    low = high = thump = 0.0
    for i in range(n):
        t = i / RATE
        low += (dice.uniform(-1, 1) - low) * 0.26
        high += (low - high) * 0.06
        hemp = low - high
        thump += (240 - 700 * t) / RATE
        v = 0.4 * math.sin(2 * math.pi * thump) * math.exp(-t * 55) + 0.7 * hemp * math.exp(-t * 70)
        # Le frottement s'ouvre et se referme.
        v += 0.5 * hemp * math.sin(math.pi * i / n) ** 2 * (0.7 + 0.3 * math.sin(2 * math.pi * 70 * t))
        out.append(v * min(1.0, i / 60, (n - i) / (RATE * 0.03)))
    return out

save("climb", climb())

# Une plante ou grimper (voir climber.rs). Des feuilles qui se froissent : une
# pluie de petits grains de bruit clair, chacun a sa hauteur, sur un souffle.
def foliage(duration, grains, swell, seed):
    dice = random.Random(seed)
    n = int(RATE * duration)
    out, low, air = [0.0] * n, 0.0, 0.0
    for i in range(n):
        noise = dice.uniform(-1, 1)
        low += (noise - low) * 0.5
        air += (low - air) * 0.2
        out[i] = 0.16 * (low - air) * swell(i / n)
    for _ in range(grains):
        start = dice.random()
        loud = swell(start) * dice.uniform(0.3, 1.0)
        pitch, fall = dice.uniform(1800, 5200), dice.uniform(160, 420)
        first = int(start * n)
        for i in range(first, min(n, first + int(RATE * 0.03))):
            t = (i - first) / RATE
            grit = 0.5 * math.sin(2 * math.pi * pitch * t) + 0.5 * dice.uniform(-1, 1)
            out[i] += 0.3 * loud * grit * min(1, t * 2500) * math.exp(-t * fall)
    return out

# Il l'attrape : tout le feuillage fremit, et la tige plie puis se redresse.
def leaves(duration=0.55):
    out = foliage(duration, 70, lambda x: min(1, x * 14) * (1 - x) ** 2.2, 31)
    bend = 0.0
    for i in range(len(out)):
        t = i / RATE
        bend += (170 + 60 * math.sin(2 * math.pi * 7 * t) * math.exp(-t * 6)) / RATE
        out[i] += 0.07 * math.sin(2 * math.pi * bend) * min(1, t * 200) * math.exp(-t * 11)
        out[i] *= min(1.0, i / 40, (len(out) - i) / (RATE * 0.1))
    return out

save("leaves", leaves())

# Il y grimpe : une patte ecarte quelques feuilles. Le jeu le joue un peu plus
# aigu pour l'autre patte.
def stem(duration=0.15):
    out = foliage(duration, 16, lambda x: math.sin(math.pi * x ** 0.6) ** 2, 47)
    for i in range(len(out)):
        t = i / RATE
        out[i] += 0.16 * math.sin(2 * math.pi * (310 - 500 * t) * t) * min(1, t * 400) * math.exp(-t * 45)
        out[i] *= min(1.0, i / 40, (len(out) - i) / (RATE * 0.03))
    return out

save("stem", stem())

# Une dalle a rune (voir switch.rs) : la pierre s'enfonce, et trois notes montent.
def plate(duration=0.6):
    dice = random.Random(5)
    n, out, low = int(RATE * duration), [], 0.0
    for i in range(n):
        t = i / RATE
        low += (dice.uniform(-1, 1) - low) * 0.12
        v = 1.2 * low * math.exp(-t * 30) + 0.5 * math.sin(2 * math.pi * 110 * t) * math.exp(-t * 26)
        for rank, pitch in enumerate((523.25, 659.26, 987.77)):
            late = t - 0.06 - 0.08 * rank
            if late > 0:
                v += 0.3 * math.sin(2 * math.pi * pitch * late) * min(1, late * 300) * math.exp(-late * 9)
        out.append(v * min(1.0, i / 30, (n - i) / (RATE * 0.1)))
    return out

save("plate", plate())

# Le temps qui reste : une petite goutte de bois.
def tick(duration=0.06):
    n = int(RATE * duration)
    return [math.sin(2 * math.pi * 1240 * i / RATE) * math.exp(-i / RATE * 90) * min(1, i / 20, (n - i) / 200)
            for i in range(n)]

save("tick", tick())

# Une carapace part, ou cogne un mur (voir shell.rs) : un choc sec et creux,
# comme deux noix de coco.
def shell(duration=0.2):
    dice = random.Random(3)
    n, out = int(RATE * duration), []
    for i in range(n):
        t = i / RATE
        v = sum(part * math.sin(2 * math.pi * f * t) * math.exp(-t * fall)
                for f, part, fall in ((420, 0.6, 26), (905, 0.45, 38), (1730, 0.25, 60), (150, 0.4, 30)))
        v += 0.35 * dice.uniform(-1, 1) * math.exp(-t * 260)
        out.append(v * 0.6 * min(1.0, i / 30, (n - i) / (RATE * 0.04)))
    return out

save("shell", shell())

# Le golem (voir golem.rs) : la pierre racle en sortant du sol, sur un
# grondement qui monte ; puis elle tombe, un gros choc sourd et ses gravats.
def scrape(duration=0.75):
    dice = random.Random(8)
    n, low, slow, out = int(RATE * duration), 0.0, 0.0, []
    for i in range(n):
        t = i / RATE
        low += (dice.uniform(-1, 1) - low) * 0.09
        slow += (low - slow) * 0.02
        # Elle accroche, puis lache, de plus en plus vite.
        grip = 0.35 + 0.65 * abs(math.sin(math.pi * (9 * t + 9 * t * t)))
        growl = math.sin(2 * math.pi * (52 * t + 16 * t * t)) + 0.5 * math.sin(2 * math.pi * (104 * t + 32 * t * t))
        v = 1.9 * (low - slow) * grip + 0.28 * growl
        out.append(v * 0.6 * min(1.0, i / 1500, (n - i) / (RATE * 0.2)))
    return out

def thud(duration=0.38):
    dice = random.Random(9)
    n, low, phase, out = int(RATE * duration), 0.0, 0.0, []
    pebbles = [(0.05 + 0.05 * k + dice.uniform(0, 0.03), dice.uniform(500, 1100)) for k in range(5)]
    for i in range(n):
        t = i / RATE
        low += (dice.uniform(-1, 1) - low) * 0.25
        phase += (48 + 95 * math.exp(-t * 28)) / RATE
        v = 0.95 * math.sin(2 * math.pi * phase) * math.exp(-t * 13) + 0.9 * low * math.exp(-t * 24)
        for start, f in pebbles:
            if t > start:
                v += 0.13 * math.sin(2 * math.pi * f * (t - start)) * math.exp(-(t - start) * 90)
        out.append(max(-1, min(1, v * 0.6)) * min(1.0, i / 40, (n - i) / (RATE * 0.05)))
    return out

save("golem", scrape())

# Le castor pousse son tronc (voir beaver.rs) : un gros coup de bois creux, puis
# il part en roulant, de plus en plus vite.
def timber(duration=0.9):
    dice = random.Random(31)
    n, low, out = int(RATE * duration), 0.0, []
    knocks = [(0.0, 1.0), (0.2, 0.5), (0.37, 0.6), (0.51, 0.5), (0.63, 0.42), (0.73, 0.32)]
    for i in range(n):
        t = i / RATE
        low += (dice.uniform(-1, 1) - low) * 0.05
        v = 1.5 * low * min(1.0, t / 0.25)
        for start, part in knocks:
            if t >= start:
                s = t - start
                v += part * (0.8 * math.sin(2 * math.pi * 118 * s) * math.exp(-s * 20)
                             + 0.4 * math.sin(2 * math.pi * 287 * s) * math.exp(-s * 34)
                             + 0.2 * math.sin(2 * math.pi * 610 * s) * math.exp(-s * 60))
        out.append(max(-1, min(1, v * 0.6)) * min(1.0, i / 40, (n - i) / (RATE * 0.25)))
    return out

save("log", timber())

# La boule de neige geante (voir snowball.rs) : la neige craque, puis un
# grondement d'avalanche qui enfle et s'eloigne.
def avalanche(duration=1.9):
    dice = random.Random(37)
    n, low, deep, crisp, out = int(RATE * duration), 0.0, 0.0, 0.0, []
    for i in range(n):
        t, noise = i / RATE, dice.uniform(-1, 1)
        low += (noise - low) * 0.06
        deep += (low - deep) * 0.03
        crisp = 1.0 if dice.random() < (60 if t < 0.7 else 14) / RATE else crisp * 0.995
        swell = min(1.0, (t / 0.9) ** 2)
        turn = 0.7 + 0.3 * math.sin(2 * math.pi * (3 * t + 1.6 * t * t))
        v = (2.2 * low + 5 * deep) * swell * turn + 0.5 * math.sin(2 * math.pi * 46 * t) * swell + 0.35 * noise * crisp
        out.append(max(-1, min(1, v * 0.6)) * min(1.0, i / 200, (n - i) / (RATE * 0.6)))
    return out

save("snowball", avalanche())

# L'arbre geant se reveille (voir treant.rs) : le bois craque, puis un
# rugissement creux. Et chacun de ses pas, un coup sourd plein de terre.
def uproot(duration=1.5):
    dice = random.Random(41)
    n, low, snap, phase, out = int(RATE * duration), 0.0, 0.0, 0.0, []
    for i in range(n):
        t, noise = i / RATE, dice.uniform(-1, 1)
        low += (noise - low) * 0.12
        snap = 1.0 if dice.random() < (38 if t < 0.5 else 9) / RATE else snap * 0.99
        roar = min(1.0, max(0.0, (t - 0.3) / 0.25))
        pitch = 74 + 26 * math.sin(math.pi * min(1, max(0, t - 0.3) / 1.2)) + 5 * math.sin(2 * math.pi * 23 * t)
        phase += 2 * math.pi * pitch / RATE
        voice = sum(math.sin(k * phase) / k for k in range(1, 7)) * (0.75 + 0.25 * math.sin(2 * math.pi * 31 * t))
        v = roar * (0.75 * voice + 1.3 * low) + 0.9 * snap * (0.6 * noise + 0.5 * math.sin(2 * math.pi * 340 * t))
        out.append(max(-1, min(1, math.tanh(v) * 0.8)) * min(1.0, i / 60, (n - i) / (RATE * 0.45)))
    return out

def stride(duration=0.3):
    dice = random.Random(43)
    n, low, out = int(RATE * duration), 0.0, []
    for i in range(n):
        t = i / RATE
        low += (dice.uniform(-1, 1) - low) * 0.1
        v = 0.9 * math.sin(2 * math.pi * (58 * t + 2.2 * (1 - math.exp(-t * 30)))) * math.exp(-t * 15) + 1.4 * low * math.exp(-t * 18)
        out.append(max(-1, min(1, v * 0.6)) * min(1.0, i / 60, (n - i) / (RATE * 0.08)))
    return out

save("treant", uproot())

# La lave monte (voir tide.rs) : un grondement tres grave, et de grosses bulles
# epaisses qui eclatent.
def magma(duration=2.6):
    dice = random.Random(47)
    n, low, deep, out = int(RATE * duration), 0.0, 0.0, []
    pops = sorted((dice.uniform(0.15, duration - 0.5), dice.uniform(70, 150)) for _ in range(11))
    for i in range(n):
        t = i / RATE
        low += (dice.uniform(-1, 1) - low) * 0.05
        deep += (low - deep) * 0.04
        v = 5.5 * deep + 0.9 * low + 0.3 * math.sin(2 * math.pi * 41 * t) * (0.7 + 0.3 * math.sin(2 * math.pi * 3.1 * t))
        for start, pitch in pops:
            s = t - start
            if 0 <= s < 0.25:
                v += 0.55 * math.sin(2 * math.pi * pitch * (s + 5 * s * s)) * math.sin(math.pi * s / 0.25) ** 2
        out.append(max(-1, min(1, math.tanh(v) * 0.75)) * min(1.0, t / 0.35, (n - i) / (RATE * 0.7)))
    return out

save("lava", magma())

# Le broyeur mache (voir scrap.rs) : des craquements de tole, sur un moteur.
def munch(duration=0.75):
    dice = random.Random(61)
    n, low, out = int(RATE * duration), 0.0, []
    bites = [(0.03 + 0.11 * k + dice.uniform(0, 0.03), dice.uniform(320, 900)) for k in range(6)]
    for i in range(n):
        t = i / RATE
        noise = dice.uniform(-1, 1)
        low += (noise - low) * 0.12
        v = 0.9 * low + 0.25 * math.sin(2 * math.pi * 62 * t) * (1 + math.sin(2 * math.pi * 15 * t)) / 2
        for start, pitch in bites:
            s = t - start
            if 0 <= s < 0.12:
                ring = math.sin(2 * math.pi * pitch * s) + 0.6 * math.sin(2 * math.pi * pitch * 1.51 * s)
                v += (0.5 * ring + 0.5 * noise) * math.exp(-s * 38)
        out.append(max(-1, min(1, math.tanh(v) * 0.6)) * min(1.0, t / 0.01, (n - i) / (RATE * 0.2)))
    return out

save("grinder", munch())
save("stride", stride())

# Le blaireau allume une bombe (voir bomb.rs) : l'allumette, puis la meche.
def fizz(duration=0.7):
    dice = random.Random(13)
    n, last, spit, out = int(RATE * duration), 0.0, 0.0, []
    for i in range(n):
        t, noise = i / RATE, dice.uniform(-1, 1)
        if dice.random() < 90 / RATE:
            spit = 1.0
        spit *= 0.9965
        strike = math.exp(-((t - 0.05) / 0.035) ** 2)
        out.append((noise - last) * (0.16 + 0.4 * spit + 0.7 * strike) * min(1.0, i / 300, (n - i) / (RATE * 0.25)))
        last = noise
    return out

save("fuse", fizz())

# Une taupe (voir mole.rs) : elle gratte de plus en plus vite, puis la terre
# saute, 0,55 s plus tard.
def dig(duration=0.95, burst=0.55):
    dice = random.Random(17)
    n, low, phase, out = int(RATE * duration), 0.0, 0.0, []
    for i in range(n):
        t = i / RATE
        low += (dice.uniform(-1, 1) - low) * 0.12
        if t < burst:
            paws = max(0.0, math.sin(2 * math.pi * (7 * t + 7 * t * t))) ** 2
            v = 1.5 * low * paws * (0.35 + t)
        else:
            after = t - burst
            phase += (150 + 420 * min(after, 0.12) / 0.12) / RATE
            v = 1.7 * low * math.exp(-after * 13) + 0.45 * math.sin(2 * math.pi * phase) * math.exp(-after * 16)
        out.append(v * min(1.0, i / 300, (n - i) / (RATE * 0.1)))
    return out

save("dig", dig())

# Le cameleon (voir chameleon.rs) : sa langue file, claque, puis revient.
def slurp(duration=0.36):
    dice = random.Random(23)
    n, phase, low, out = int(RATE * duration), 0.0, 0.0, []
    for i in range(n):
        t, way = i / RATE, i / n
        low += (dice.uniform(-1, 1) - low) * 0.3
        pitch = 260 + 900 * math.sin(math.pi * way) ** 2 + 60 * math.sin(2 * math.pi * 34 * t)
        phase += pitch / RATE
        snap = math.exp(-((way - 0.5) / 0.03) ** 2)
        v = 0.5 * math.sin(2 * math.pi * phase) * (0.4 + 0.6 * way) + 0.35 * low * way + 1.2 * low * snap
        out.append(v * min(1.0, i / 200, (n - i) / (RATE * 0.05)))
    return out

save("slurp", slurp())
save("boulder", thud())

# L'editeur de niveaux (voir editor.rs). On les entend sans arret : courts et
# doux. Poser fait un "toc" de bois, effacer un petit souffle qui descend.
def knock(duration=0.09):
    n, out = int(RATE * duration), []
    for i in range(n):
        t = i / RATE
        v = sum(part * math.sin(2 * math.pi * f * t) * math.exp(-t * fall)
                for f, part, fall in ((520, 0.6, 48), (1040, 0.25, 75), (1870, 0.12, 120)))
        out.append(v * 0.42 * min(1.0, i / 40, (n - i) / (RATE * 0.02)))
    return out

def wipe(duration=0.12):
    dice = random.Random(5)
    n, low, phase, out = int(RATE * duration), 0.0, 0.0, []
    for i in range(n):
        way = i / n
        low += (dice.uniform(-1, 1) - low) * (0.35 - 0.25 * way)
        phase += (430 - 230 * way) / RATE
        v = 0.45 * low + 0.3 * math.sin(2 * math.pi * phase)
        out.append(v * 0.6 * min(1.0, i / 150) * (1 - way) ** 1.5)
    return out

save("place", knock())
save("erase", wipe())

# Une page du carnet de Kitsu : le papier se leve, file dans l'air et se pose.
def paper(duration=0.36):
    dice = random.Random(11)
    n, low, deep, out = int(RATE * duration), 0.0, 0.0, []
    for i in range(n):
        way = i / n
        noise = dice.uniform(-1, 1)
        low += (noise - low) * (0.25 + 0.5 * math.sin(math.pi * way))
        deep += (low - deep) * 0.06
        swish = math.sin(math.pi * min(1, way / 0.8)) ** 2 if way < 0.8 else 0
        land = math.exp(-((way - 0.86) / 0.05) ** 2)
        crackle = 1.5 if dice.random() < 0.004 else 0
        v = (low - deep) * (0.5 * swish + 0.55 * land) + noise * 0.25 * crackle * swish
        out.append(v * 0.6 * min(1.0, i / 200, (n - i) / 400))
    return out

save("page", paper())

def memories():
    """Le carnet s'ouvre : le cuir grince, les pages filent, la couverture se
    pose a 0,6 s (voir OPEN_TIME dans memoir/book.rs), et trois notes de boite
    a musique."""
    dice = random.Random(24)
    n, out = int(RATE * 1.6), []
    low = deep = creak = thud = 0.0
    # Les pages, de plus en plus serrees.
    flicks = [0.2 + 0.36 * (k / 9) ** 0.7 for k in range(10)]
    for i in range(n):
        t = i / RATE
        noise = dice.uniform(-1, 1)
        low += (noise - low) * 0.42
        deep += (low - deep) * 0.05
        paper = low - deep
        creak += (150 + 130 * min(1.0, t / 0.3) + 14 * math.sin(2 * math.pi * 23 * t)) / RATE
        v = 0.16 * (2 * (creak % 1.0) - 1) * math.sin(math.pi * min(1.0, t / 0.3)) ** 2
        v += 0.3 * paper * math.sin(math.pi * min(1.0, t / 0.62)) ** 2
        v += sum(0.45 * paper * math.exp(-(t - at) * 85) for at in flicks if t >= at)
        late = t - 0.6
        if late > 0:
            thud += (78 + 60 * math.exp(-late * 40)) / RATE
            v += 0.5 * math.sin(2 * math.pi * thud) * math.exp(-late * 24) + 0.7 * paper * math.exp(-late * 45)
        for at, midi in ((0.66, 79), (0.78, 84), (0.9, 88)):
            age = t - at
            if age > 0:
                bell = math.sin(2 * math.pi * freq(midi) * age) + 0.3 * math.sin(2 * math.pi * freq(midi) * 3 * age) * math.exp(-age * 18)
                v += 0.17 * bell * math.exp(-age * 6.5) * min(1.0, age / 0.004)
        out.append(v * min(1.0, i / 200, (n - i) / (RATE * 0.2)))
    return out

save("memories", memories())

# Une petite phrase : trois syllabes sans mots, legeres pour Kitsu, plus graves
# et plus molles pour un ennemi.
def babble(midis, duration, wah):
    out = []
    for k, midi in enumerate(midis):
        n, phase = int(RATE * duration), 0.0
        for i in range(n):
            way = i / n
            phase = (phase + freq(midi + 1.5 * math.sin(math.pi * way)) / RATE) % 1.0
            # La bouche s'ouvre puis se ferme : les harmoniques suivent.
            mouth = math.sin(math.pi * way)
            v = sum(math.sin(2 * math.pi * h * phase) * (wah * mouth) ** (h - 1) / h for h in range(1, 7))
            out.append(v * 0.3 * mouth ** 0.7)
        out += [0.0] * int(RATE * 0.018)
    return out

save("chirp", babble([79, 83, 81], 0.062, 0.7))
save("mumble", babble([57, 55, 59], 0.075, 0.95))
# Annuler revient en arriere, retablir repart en avant.
save("undo", notes([76], 0.05, shape="triangle", volume=0.26) + notes([69], 0.09, shape="triangle", volume=0.26))
save("redo", notes([69], 0.05, shape="triangle", volume=0.26) + notes([76], 0.09, shape="triangle", volume=0.26))

# Un bloc de note (voir note.rs) : le do d'une boite a musique. Le jeu le joue
# plus ou moins vite pour les autres notes.
def chime(midi=72, duration=0.9):
    n, f, out = int(RATE * duration), freq(midi), []
    for i in range(n):
        t = i / RATE
        v = sum(part * math.sin(2 * math.pi * f * ratio * t) * math.exp(-t * fall)
                for ratio, part, fall in ((1, 0.62, 5), (2, 0.2, 7), (4, 0.16, 13), (6.3, 0.06, 34)))
        out.append(v * 0.5 * min(1.0, i / 90) * min(1.0, (n - i) / (0.1 * n)))
    return out

save("note", chime())

# Un courant emporte le heros (voir current.rs).
def rush(duration=0.8):
    """L'eau file : un souffle grave qui enfle, passe, et s'eloigne."""
    dice = random.Random(21)
    n, low, deep, out = int(RATE * duration), 0.0, 0.0, []
    for i in range(n):
        way, t = i / n, i / RATE
        swell = math.sin(math.pi * way ** 0.6)
        low += (dice.uniform(-1, 1) - low) * (0.02 + 0.09 * swell)
        deep += (low - deep) * 0.02
        gurgle = 0.1 * math.sin(2 * math.pi * (230 + 70 * math.sin(2 * math.pi * 7 * t)) * t)
        out.append((2.2 * (low - deep) + gurgle) * swell ** 1.4)
    return out

save("current", rush())

# Le tanuki (voir tanuki.rs).
def yip(notes, wobble=0.05, volume=0.42):
    """Une petite voix ronde : chaque note (de, a, duree) glisse et s'ouvre."""
    out = []
    for start, end, duration in notes:
        n, phase = int(RATE * duration), 0.0
        for i in range(n):
            way, t = i / n, i / RATE
            pitch = (start + (end - start) * way) * (1 + wobble * math.sin(2 * math.pi * 28 * t))
            phase += pitch / RATE
            v = math.sin(2 * math.pi * phase) + 0.45 * math.sin(4 * math.pi * phase) + 0.2 * math.sin(6 * math.pi * phase)
            out.append(v * volume * math.sin(math.pi * min(1.0, way * 1.02)) ** 0.7)
    return out

def inflate(duration=0.34):
    """Il aspire l'air, et son ventre se tend comme un ballon."""
    dice = random.Random(9)
    n, low, phase, out = int(RATE * duration), 0.0, 0.0, []
    for i in range(n):
        way = i / n
        low += (dice.uniform(-1, 1) - low) * (0.08 + 0.3 * way)
        phase += (150 + 330 * way ** 1.4) * (1 + 0.04 * math.sin(2 * math.pi * 34 * i / RATE)) / RATE
        v = 0.5 * low + 0.55 * math.sin(2 * math.pi * phase)
        out.append(v * 0.5 * min(1.0, i / 700) * min(1.0, (n - i) / (0.35 * n)))
    return out

def hatch():
    """La coquille craque trois fois, puis une petite voix."""
    dice = random.Random(3)
    out = [0.0] * int(RATE * 0.2)
    for start, force in ((0.0, 0.5), (0.06, 0.6), (0.13, 0.9)):
        for i in range(int(RATE * 0.05)):
            out[int(RATE * start) + i] += dice.uniform(-1, 1) * force * 0.6 * math.exp(-i / RATE * 90)
    return out + yip([(520, 900, 0.12), (900, 760, 0.1)])

save("hatch", hatch())
save("tanuki", yip([(430, 640, 0.09), (560, 880, 0.13)]))
save("inflate", inflate())
save("yelp", yip([(980, 620, 0.1), (900, 480, 0.12), (760, 360, 0.16)], wobble=0.12))

def boo(duration=0.55):
    """Un fantome ouvre les yeux : un petit "ouuuh" moqueur, qui tremble."""
    n, phase, out = int(RATE * duration), 0.0, []
    for i in range(n):
        t = i / RATE
        x = t / duration
        pitch = (330 + 210 * math.sin(math.pi * min(1, x * 1.25)) ** 1.5) * (1 + 0.035 * math.sin(2 * math.pi * 9 * t))
        phase += pitch / RATE
        v = sum(force * math.sin(2 * math.pi * k * phase) for k, force in ((1, 1), (2, 0.22), (3, 0.1)))
        out.append(0.4 * v * min(1.0, t / 0.05) * min(1.0, (n - i) / (RATE * 0.2)))
    return out

save("boo", boo())

def pebbles():
    """Des graviers se detachent, et tintent de plus en plus bas et loin."""
    dice = random.Random(5)
    out = [0.0] * int(RATE * 0.5)
    for start, force in ((0.0, 0.8), (0.035, 0.5), (0.085, 1.0), (0.13, 0.55), (0.2, 0.7), (0.265, 0.35), (0.35, 0.3)):
        pitch = dice.uniform(1500, 2500) * (1 - 0.9 * start)
        for i in range(int(RATE * 0.06)):
            t = i / RATE
            # Un petit choc sec, puis la pierre qui sonne a peine.
            stone = math.sin(2 * math.pi * pitch * t) + 0.5 * math.sin(2 * math.pi * pitch * 1.63 * t)
            v = 0.5 * stone * math.exp(-t * 130) + 0.35 * dice.uniform(-1, 1) * math.exp(-t * 260)
            out[int(RATE * start) + i] += v * force * min(1.0, i / 20)
    return out

save("pebbles", pebbles())

def cuddle(duration=0.75):
    """Une caresse : un petit ronron, et deux notes toutes douces."""
    out = [0.0] * int(RATE * duration)
    for i in range(len(out)):
        t = i / RATE
        purr = (0.5 + 0.5 * math.sin(2 * math.pi * 24 * t)) ** 2 * math.sin(math.pi * t / duration)
        out[i] = 0.3 * purr * (math.sin(2 * math.pi * 170 * t) + 0.5 * math.sin(2 * math.pi * 340 * t))
    return mix(out, bells([76, 83], 0.13, 0.6, 0.22))

save("cuddle", cuddle())

# --- Les ruses des boss : chacune a son annonce, d'un peu plus d'une demi-seconde ---
# (voir boss/tricks.rs). On doit les reconnaitre sans regarder.

def voice(duration, pitch, loud, shape="triangle"):
    """Une note dont la hauteur (en Hz) et la force dependent du temps."""
    n, phase, out = int(RATE * duration), 0.0, []
    for i in range(n):
        t = i / RATE
        phase = (phase + pitch(t) / RATE) % 1.0
        v = 4 * abs(phase - 0.5) - 1 if shape == "triangle" else (1.0 if phase < 0.5 else -1.0)
        out.append(v * loud(t) * min(1.0, i / 200, (n - i) / 800))
    return out

def breath(duration, dark, loud):
    """Du souffle ; `dark(t)` : de 0 (clair) a presque 1 (sourd)."""
    n, low, out = int(RATE * duration), 0.0, []
    for i in range(n):
        t = i / RATE
        low += (1 - dark(t)) * (random.uniform(-1, 1) - low)
        out.append(low * loud(t) * min(1.0, i / 200, (n - i) / 800))
    return out

def after(delay, samples):
    return [0.0] * int(RATE * delay) + samples

def layers(*sounds):
    out = []
    for sound in sounds:
        out = mix(out, sound)
    return out

def repeat(count, step, sound):
    """`sound(i)`, a chaque pas."""
    return layers(*[after(step * i, sound(i)) for i in range(count)])

# Le sol gronde, et ca gratte de plus en plus.
save("omen_burrow", layers(
    voice(0.7, lambda t: 62 + 30 * t, lambda t: 0.5 * (0.6 + 0.4 * math.sin(2 * math.pi * 14 * t))),
    repeat(7, 0.09, lambda i: breath(0.05, lambda t: 0.75, lambda t: 0.5 + 0.12 * i))))
# Une grosse boule qui se met a rouler : des coups de plus en plus presses.
save("omen_dung", layers(*[
    after(at, mix(tone(150 + 12 * i, 70, 0.1, "triangle", 0.6), breath(0.05, lambda t: 0.9, lambda t: 0.8)))
    for i, at in enumerate((0, 0.18, 0.33, 0.45, 0.54, 0.61))]))
# L'essaim approche : un bourdonnement qui monte.
save("omen_swarm", layers(*[
    voice(0.75, lambda t, f=f: f * (1 + 0.35 * t) * (1 + 0.04 * math.sin(2 * math.pi * 23 * t)),
          lambda t: 0.06 + 0.2 * t, "square") for f in (196, 203, 294)]))
# La reine tourne : un sifflement en spirale, de plus en plus vite.
save("omen_ring", voice(0.7, lambda t: 900 + 700 * t + 260 * math.sin(2 * math.pi * (6 * t + 9 * t * t)),
                        lambda t: 0.4))
# Une boite a musique qui descend : ca va tomber du ciel.
save("omen_candy", bells([96, 91, 88, 84, 79], 0.1, 0.35, 0.3))
# Trois gargouillis qui gonflent.
save("omen_blobs", repeat(3, 0.2, lambda i: voice(
    0.17, lambda t: (150 + 45 * i) * (1 + 7 * t * t * 9) * (1 + 0.25 * math.sin(2 * math.pi * 28 * t)), lambda t: 0.5)))
# Un souffle a l'envers, coupe net : il s'efface.
save("omen_blink", mix(
    breath(0.6, lambda t: 0.93 - 0.9 * t, lambda t: 0.9 * (t / 0.6) ** 2),
    voice(0.6, lambda t: 300 + 1500 * (t / 0.6) ** 3, lambda t: 0.4 * (t / 0.6) ** 2)))
# Cinq flammes s'allument, l'une apres l'autre, sur une gamme inquiete.
save("omen_tails", repeat(5, 0.13, lambda i: mix(
    breath(0.12, lambda t: 0.6, lambda t: 0.5 * math.exp(-t * 20)),
    voice(0.22, lambda t: freq((57, 60, 63, 66, 69)[i]), lambda t: 0.4 * math.exp(-t * 9)))))
# La chaine tourne au-dessus de sa tete : des cliquetis de metal.
def clink(midi):
    parts = ((1, 0.3), (2.76, 0.22), (5.4, 0.14))
    return [sum(v * math.sin(2 * math.pi * freq(midi) * k * i / RATE) for k, v in parts) * math.exp(-i / RATE * 32)
            for i in range(int(RATE * 0.14))]
save("omen_hook", repeat(8, 0.08, lambda i: clink(86 + 5 * (i % 2))))
# La meche : ca gresille, avec deux coups sourds sur le bois.
save("omen_kegs", layers(
    breath(0.7, lambda t: 0.15, lambda t: 0.1 + (0.35 if random.random() < 0.012 else 0.0) + 0.15 * t),
    tone(210, 120, 0.09, "triangle", 0.6), after(0.16, tone(210, 120, 0.09, "triangle", 0.6))))
# Des ventouses qui remontent du fond, de plus en plus haut.
save("omen_wave", repeat(6, 0.11, lambda i: voice(
    0.1, lambda t: 110 * 1.22 ** i * (1 + 9 * t), lambda t: 0.6 * math.exp(-t * 14))))
# Il aspire l'eau, et gonfle : une note grave qui ondule en montant.
save("omen_spiral", mix(
    voice(0.75, lambda t: 95 + 150 * t * t * 1.8 + 14 * math.sin(2 * math.pi * 9 * t), lambda t: 0.2 + 0.5 * t),
    breath(0.75, lambda t: 0.95 - 0.25 * t, lambda t: 0.3 + 0.6 * t)))

# --- Ses pas, un bruit par sol (voir steps.rs) ---
# Le jeu change un peu leur hauteur a chaque fois.

def rustle(dice, low, high, shape, duration=0.16):
    """Du bruit entre ces deux frequences ; `shape(t)` est sa force."""
    n = int(RATE * duration)
    f = np.fft.rfftfreq(n, 1 / RATE)
    band = 1 / (1 + (low / np.maximum(f, 1)) ** 4) / (1 + (f / high) ** 4)
    sound = np.fft.irfft(np.fft.rfft(dice.uniform(-1, 1, n)) * band, n)
    return sound / np.abs(sound).max() * shape(np.arange(n) / RATE)

def ring(tones, duration=0.16):
    """Des notes qui s'eteignent : (frequence, force, vitesse a laquelle elle meurt)."""
    t = np.arange(int(RATE * duration)) / RATE
    return sum(force * np.sin(2 * np.pi * f * t) * np.exp(-t * fade) for f, force, fade in tones)

def grains(dice, count, last, fade):
    """La force d'une poignee de petits craquements."""
    starts = [(at, dice.uniform(0.5, 1)) for at in np.sort(dice.uniform(0, last, count))]
    return lambda t: sum(force * np.exp(-np.maximum(t - at, 0) * fade) * (t >= at) for at, force in starts)

def footstep(floor, seed=3):
    """`seed` : un autre pas sur le meme sol."""
    dice = np.random.default_rng(seed)
    # Le premier garde ses notes ; les autres s'en ecartent un peu.
    off = (lambda width: 1.0) if seed == 3 else (lambda width: dice.uniform(1 - width, 1 + width))
    tones = lambda parts: ring([(f * off(0.12), force * off(0.3), fade * off(0.2)) for f, force, fade in parts])
    puff = lambda length: lambda t: np.sin(np.pi * np.clip(t / length, 0, 1)) ** 2
    sound = {
        "grass": lambda: rustle(dice, 1400, 5500, grains(dice, 4, 0.045, 75)) + tones([(120, 0.5, 60)]),
        "stone": lambda: 0.6 * rustle(dice, 900, 3500, lambda t: np.exp(-t * 170)) + tones([(190, 0.6, 70), (820, 0.25, 110)]),
        "sand": lambda: rustle(dice, 500, 2800, puff(0.11)) + tones([(95, 0.3, 50)]),
        "snow": lambda: rustle(dice, 350, 2200, grains(dice, 11, 0.09, 130)) + tones([(100, 0.35, 50)]),
        "ice": lambda: 0.3 * rustle(dice, 2500, 8000, lambda t: np.exp(-t * 200))
            + tones([(230, 0.4, 80), (1850, 0.3, 75), (2930, 0.18, 90)]),
        "metal": lambda: 0.35 * rustle(dice, 1500, 6000, lambda t: np.exp(-t * 220))
            + tones([(170, 0.5, 60), (540, 0.3, 38), (1390, 0.16, 45), (2230, 0.08, 55)]),
        "wood": lambda: 0.3 * rustle(dice, 600, 2500, lambda t: np.exp(-t * 200))
            + tones([(205, 0.7, 48), (430, 0.4, 65), (770, 0.15, 90)]),
        "soft": lambda: 0.8 * rustle(dice, 180, 800, puff(0.13)) + tones([(140, 0.3, 40)]),
        # Une flaque : ca gicle, puis les gouttes retombent.
        "puddle": lambda: 0.7 * rustle(dice, 700, 4200, puff(0.07)) + 0.35 * rustle(dice, 1800, 5000, grains(dice, 6, 0.12, 110))
            + tones([(150, 0.3, 45)]),
    }[floor]()
    n = len(sound)
    ends = np.minimum(1, np.minimum(np.arange(n) / 60, (n - np.arange(n)) / 1200))
    return (sound * ends).tolist()

for floor in ("grass", "stone", "sand", "snow", "ice", "metal", "wood", "soft", "puddle"):
    save("step_" + floor, footstep(floor))

def patter(claws, seed):
    """Une petite bete detale (voir critter.rs) : des pattes minuscules, tres vite, qui
    s'eloignent. `claws` : ses griffes sur la pierre, sinon ses pas dans le sable."""
    dice = np.random.default_rng(seed)
    out, start = np.zeros(int(RATE * 0.5)), 0.0
    for k in range(13):
        force = (1 - k / 15) * dice.uniform(0.6, 1) * (1 if k % 2 else 0.75)
        if claws:
            f = dice.uniform(2300, 3100)
            tap = ring([(f, 0.6, 190), (f * 1.58, 0.25, 260)], 0.03) + 0.4 * rustle(dice, 2000, 7000, lambda t: np.exp(-t * 320), 0.03)
        else:
            tap = rustle(dice, 1100, 4200, lambda t: np.sin(np.pi * np.clip(t / 0.022, 0, 1)) ** 2, 0.03)
        at = int(RATE * start)
        out[at:at + len(tap)] += tap * force * np.minimum(1, np.arange(len(tap)) / 25)
        start += dice.uniform(0.027, 0.038)
    return out.tolist()

def clink():
    """Une chaine se balance (voir chain.rs) : ses maillons s'entrechoquent, de moins en moins."""
    dice = np.random.default_rng(6)
    out = np.zeros(int(RATE * 0.9))
    for k, start in enumerate((0.0, 0.045, 0.11, 0.2, 0.33, 0.5)):
        f, n = dice.uniform(1500, 2300), 0.35
        # Du fer : des notes qui ne s'accordent pas.
        hit = ring([(f, 0.5, 26), (f * 1.47, 0.35, 34), (f * 2.09, 0.25, 48), (f * 2.9, 0.12, 70)], n)
        hit += 0.25 * rustle(dice, 2500, 8000, lambda t: np.exp(-t * 300), n)
        at = int(RATE * start)
        out[at:at + len(hit)] += hit * 0.72 ** k * np.minimum(1, np.arange(len(hit)) / 40)
    return (out * np.minimum(1, (len(out) - np.arange(len(out))) / 2000)).tolist()

save("clink", clink())
save("scurry", patter(False, 4))
save("scamper", patter(True, 4))

# --- Le fond de chaque monde (voir backdrop.rs) ---
# Vingt secondes en boucle. Tout ce qui depasse la fin revient au debut, et le bruit
# est calcule en rond : on n'entend pas le raccord.
SPAN = 20
LENGTH = RATE * SPAN
clock = np.arange(LENGTH) / RATE

def air(dice, low, high):
    """Un souffle entre ces deux frequences."""
    f = np.fft.rfftfreq(LENGTH, 1 / RATE)
    band = 1 / (1 + (low / np.maximum(f, 0.01)) ** 4) / (1 + (f / high) ** 4)
    sound = np.fft.irfft(np.fft.rfft(dice.normal(0, 1, LENGTH)) * band, LENGTH)
    return sound / np.sqrt(np.mean(sound ** 2))

def swell(dice, least, waves=(1, 2, 3, 5)):
    """Une force qui va et vient sans se presser, de `least` a 1."""
    total = sum(np.sin(2 * np.pi * (k * clock / SPAN + dice.uniform())) / k ** 0.5 for k in waves)
    return least + (1 - least) * (total - total.min()) / (total.max() - total.min())

def scatter(dice, count, sound, gap=0.0):
    """`sound(i)` a `count` moments au hasard, bien repartis ; `gap` : un echo a ce delai."""
    out = np.zeros(LENGTH)
    for i in range(count):
        start = int(LENGTH * (i + dice.uniform(0.1, 0.9)) / count)
        piece = sound(i)
        for back in range(4 if gap else 1):
            where = (start + int(RATE * gap * back) + np.arange(len(piece))) % LENGTH
            np.add.at(out, where, piece * 0.42 ** back)
    return out

def sung(duration, pitch, force, harmonics=(1.0,)):
    """Une voix : `pitch(x)` en Hz et `force(x)`, avec x de 0 a 1."""
    x = np.linspace(0, 1, int(RATE * duration), endpoint=False)
    turn = 2 * np.pi * np.cumsum(pitch(x) * np.ones(len(x))) / RATE
    ends = np.clip(np.minimum(x, 1 - x) * duration / 0.008, 0, 1)
    return sum(v * np.sin(turn * (k + 1)) for k, v in enumerate(harmonics)) * force(x) * ends

hill = lambda x: np.sin(np.pi * x) ** 2
fades = lambda speed: lambda x: np.exp(-x * speed)
quiet = lambda seconds: np.zeros(int(RATE * seconds))

def bird(dice):
    """Quelques notes qui glissent, jamais tout a fait les memes."""
    base, song = dice.uniform(2600, 4200), []
    for _ in range(dice.integers(2, 6)):
        start, bend = base * dice.uniform(0.85, 1.2), dice.uniform(-0.25, 0.3)
        song += [sung(dice.uniform(0.06, 0.14), lambda x: start * (1 + bend * x + 0.05 * np.sin(12 * x)), hill, (1, 0.12)),
                 quiet(dice.uniform(0.03, 0.09))]
    return np.concatenate(song) * dice.uniform(0.35, 1)

def drip(dice):
    f = dice.uniform(900, 1900)
    return sung(0.09, lambda x: f * (1 + 0.5 * x), fades(5)) * dice.uniform(0.4, 1)

def blub(dice, low, high):
    f = dice.uniform(low, high)
    return sung(dice.uniform(0.07, 0.16), lambda x: f * (1 + 1.1 * x * x), hill, (1, 0.2)) * dice.uniform(0.4, 1)

def bubbles(dice):
    """Un chapelet de bulles qui remontent."""
    return np.concatenate([piece for _ in range(dice.integers(3, 8))
                           for piece in (blub(dice, 300, 900), quiet(dice.uniform(0.02, 0.1)))])

def gull(dice):
    f = dice.uniform(950, 1250)
    cry = lambda: sung(dice.uniform(0.25, 0.4), lambda x: f * (1 + 0.5 * np.sin(np.pi * x ** 0.6)), hill, (1, 0.6, 0.35, 0.15))
    return np.concatenate([piece for _ in range(dice.integers(2, 5)) for piece in (cry(), quiet(0.07))]) * dice.uniform(0.4, 1)

def chime(dice, scale, duration=1.6):
    f = freq(int(dice.choice(scale)))
    return sung(duration, lambda x: f, fades(6), (1, 0.3, 0.1)) * dice.uniform(0.4, 1)

def crackle(dice, count):
    """Un feu : des petits claquements secs."""
    pop = lambda i: dice.uniform(-1, 1, 260) * np.exp(-np.arange(260) / 45) * dice.uniform(0.1, 1) ** 2
    return scatter(dice, count, pop)

def surf(dice, count):
    """Des vagues : elles montent vite, et se retirent longtemps."""
    x = (clock * count / SPAN) % 1.0
    wave = np.where(x < 0.3, np.sin(np.pi * x / 0.6) ** 2, np.cos(np.pi * (x - 0.3) / 1.4) ** 2)
    return air(dice, 200, 1500) * (0.12 + 0.88 * wave) + 0.35 * air(dice, 2000, 6000) * wave ** 3

def creak(dice):
    """Du bois qui travaille : des petits a-coups de plus en plus lents."""
    f, rate = dice.uniform(260, 420), dice.uniform(28, 45)
    x = np.linspace(0, 1, int(RATE * dice.uniform(0.5, 0.9)))
    beats = (np.cumsum(rate * (1.3 - 0.7 * x)) / RATE) % 1.0
    return np.exp(-beats * 5) * np.sin(2 * np.pi * f * clock[:len(x)] * (1 + 0.1 * x)) * hill(x) * dice.uniform(0.5, 1)

def drone(tones):
    """Des notes tenues ; chacune fait un nombre entier de tours."""
    return sum(v * np.sin(2 * np.pi * round(f * SPAN) / SPAN * clock) for f, v in tones)

def whistle(dice, f, width):
    """Le vent siffle dans une fente."""
    return air(dice, f * (1 - width), f * (1 + width)) * swell(dice, 0) ** 3

def backdrop(world):
    dice = np.random.default_rng(sum(map(ord, world)))
    if world == "meadow":
        return 0.12 * air(dice, 300, 1800) * swell(dice, 0.3) + scatter(dice, 11, lambda i: bird(dice)) * 0.35
    if world == "cave":
        return (0.16 * air(dice, 35, 130) * swell(dice, 0.5) + 0.4 * scatter(dice, 9, lambda i: drip(dice), 0.21)
                + 0.5 * scatter(dice, 16, lambda i: blub(dice, 80, 150)))
    if world == "desert":
        return (0.3 * air(dice, 200, 900) * swell(dice, 0.15) + 0.09 * whistle(dice, 620, 0.06)
                + 0.07 * air(dice, 3000, 8000) * swell(dice, 0) ** 2)
    if world == "ice":
        crack = lambda i: sung(0.25, lambda x: 2300 * (1 - 0.6 * x ** 0.3), fades(14), (1, 0.5)) * dice.uniform(0.3, 1)
        return (0.22 * air(dice, 350, 1300) * swell(dice, 0.15) + 0.12 * whistle(dice, 1050, 0.04)
                + 0.09 * whistle(dice, 780, 0.04) + 0.22 * scatter(dice, 5, crack, 0.17))
    if world == "haunted":
        # Des grillons, un hibou, et le vent dans les branches.
        chirps = np.maximum(0, np.sin(2 * np.pi * 21 * clock)) ** 2 * (np.sin(2 * np.pi * 0.75 * clock) > 0.1)
        crickets = drone([(4100, 1), (4180, 0.6)]) * chirps * swell(dice, 0.1)
        hoot = lambda i: np.concatenate([sung(0.22, lambda x: 370, hill, (1, 0.15)), quiet(0.12),
                                         sung(0.55, lambda x: 385 - 45 * x, hill, (1, 0.15))]) * (1 - 0.4 * (i % 2))
        return 0.045 * crickets + 0.3 * scatter(dice, 3, hoot, 0.3) + 0.14 * air(dice, 120, 600) * swell(dice, 0.1)
    if world == "clouds":
        return (0.2 * air(dice, 500, 2600) * swell(dice, 0.25)
                + 0.1 * scatter(dice, 9, lambda i: chime(dice, [82, 84, 87, 89, 94]), 0.3))
    if world == "factory":
        # Un marteau a chaque seconde, des engrenages et des jets de vapeur.
        thump = np.exp(-(clock % 1.0) * 14) * np.sin(2 * np.pi * 58 * (clock % 1.0))
        gears = np.exp(-(clock % 0.25) * 90) * np.sin(2 * np.pi * 1300 * (clock % 0.25))
        steam = lambda i: rustle(dice, 2500, 9000, lambda t: np.minimum(1, t / 0.05) * np.exp(-t * 3.5), 1.2)
        return (0.5 * thump + 0.06 * gears + 0.05 * drone([(100, 1), (200, 0.5), (300, 0.3)])
                + 0.1 * air(dice, 50, 220) + 0.3 * scatter(dice, 3, steam))
    if world == "space":
        # Presque rien : une nappe, et un signal tres loin.
        ping = lambda i: sung(0.9, lambda x: (1320, 990, 1480)[i % 3], fades(7))
        return (0.12 * drone([(55, 1), (55.15, 0.9), (82.5, 0.5), (110.1, 0.3)]) * swell(dice, 0.4)
                + 0.05 * air(dice, 90, 350) * swell(dice, 0) + 0.1 * scatter(dice, 3, ping, 0.45))
    if world == "candy":
        # Des clochettes de sucre, dans le ton de sa musique, et des bulles qui petillent.
        return (0.12 * scatter(dice, 14, lambda i: chime(dice, [81, 83, 85, 88, 90, 93], 0.9))
                + 0.14 * scatter(dice, 26, lambda i: blub(dice, 900, 1700)) + 0.05 * air(dice, 500, 2000) * swell(dice, 0.3))
    if world == "ocean":
        whale = lambda i: sung(2.6, lambda x: (170, 210)[i % 2] * (1 + 0.55 * np.sin(np.pi * x) + 0.02 * np.sin(60 * x)), hill, (1, 0.3, 0.1))
        return (0.3 * air(dice, 40, 260) * swell(dice, 0.5) + 0.22 * scatter(dice, 7, lambda i: bubbles(dice))
                + 0.2 * scatter(dice, 2, whale, 0.6))
    if world == "neon":
        # Le courant dans les tubes, des vehicules au loin, des donnees qui passent.
        flicker = 1 - 0.8 * (np.sin(2 * np.pi * 13 * clock) > 0.6) * (swell(dice, 0) > 0.85)
        car = lambda i: rustle(dice, 200, 1100, lambda t: np.sin(np.pi * t / 2.4) ** 4, 2.4)
        data = lambda i: np.concatenate([sung(0.045, lambda x, f=f: f, hill) for f in dice.choice([1760, 2093, 2637, 3136], 6)])
        return (0.05 * drone([(120 * k, 1 / k) for k in range(1, 8)]) * flicker + 0.5 * scatter(dice, 4, car)
                + 0.09 * scatter(dice, 6, data, 0.25))
    if world == "castle":
        clank = lambda i: sum(v * sung(0.5, lambda x, f=f: f, fades(11)) for f, v in ((410, 1), (1130, 0.6), (1870, 0.3)))
        return (0.24 * air(dice, 60, 300) * swell(dice, 0.2) + 0.08 * whistle(dice, 430, 0.07) + 0.45 * crackle(dice, 130)
                + 0.12 * scatter(dice, 3, clank, 0.28))
    if world == "island":
        return 0.2 * surf(dice, 4) + 0.2 * scatter(dice, 4, lambda i: gull(dice))
    if world == "pirate":
        return (0.2 * surf(dice, 5) + 0.35 * scatter(dice, 6, lambda i: creak(dice)) + 0.12 * air(dice, 250, 1000) * swell(dice, 0.1)
                + 0.1 * scatter(dice, 2, lambda i: gull(dice)))
    # Un souterrain.
    return 0.1 * air(dice, 60, 260) * swell(dice, 0.4) + 0.4 * scatter(dice, 7, lambda i: drip(dice), 0.27)

for world in ("meadow", "cave", "desert", "ice", "haunted", "clouds", "factory", "space", "candy", "ocean", "neon", "castle",
              "island", "pirate", "cellar"):
    save("ambience/" + world, backdrop(world).tolist())

# --- D'autres versions des bruits qui reviennent sans arret (voir sound.rs) ---
# Le premier n'a pas de lettre : stomp, puis stomp_b, stomp_c et stomp_d.
def hiss(duration, volume):
    return tone(1, 1, duration, "noise", volume)

def squelch(low, high, duration=0.07):
    """Un petit bruit mouille, quand la gelee s'aplatit."""
    return tone(low, high, duration, "triangle", 0.35)

VERSIONS = {
    # Plus rond et mouille ; plus sec, avec un rebond ; plus lourd.
    "stomp": [
        layers(tone(290, 62, 0.17), hiss(0.06, 0.16), after(0.05, squelch(240, 520))),
        layers(tone(360, 85, 0.13), hiss(0.05, 0.32), after(0.075, tone(210, 95, 0.07, volume=0.16))),
        layers(tone(270, 52, 0.2), tone(135, 40, 0.18, "triangle", 0.3), hiss(0.1, 0.2)),
    ],
    "jump": [
        tone(248, 655, 0.15),
        mix(tone(268, 590, 0.17, volume=0.22), tone(268, 590, 0.17, "triangle", 0.18)),
        tone(255, 440, 0.07) + tone(440, 640, 0.09),
    ],
    "dash": [
        mix(hiss(0.22, 0.26), tone(820, 210, 0.21, "triangle", 0.26)),
        mix(hiss(0.17, 0.2), tone(1000, 290, 0.18, "triangle", 0.32)),
        layers(hiss(0.12, 0.16), after(0.05, hiss(0.15, 0.2)), tone(880, 200, 0.22, "triangle", 0.3)),
    ],
    # Les morceaux ne retombent jamais pareil.
    "smash": [
        layers(hiss(0.2, 0.42), tone(165, 48, 0.2, volume=0.25), after(0.09, hiss(0.05, 0.3)), after(0.16, hiss(0.04, 0.2))),
        layers(hiss(0.24, 0.45), tone(200, 58, 0.17, volume=0.24), after(0.12, hiss(0.06, 0.28))),
        layers(hiss(0.16, 0.48), tone(172, 45, 0.23, volume=0.27), after(0.07, hiss(0.04, 0.3)), after(0.13, hiss(0.05, 0.26)),
               after(0.2, hiss(0.03, 0.16))),
    ],
    "shatter": [shatter(0.5), shatter(0.6), shatter(0.55)],
    "splash": [plunge(0.7), plunge(0.9), plunge(0.76)],
    **{"step_" + floor: [footstep(floor, seed) for seed in (11, 12, 13)]
       for floor in ("grass", "stone", "sand", "snow", "ice", "metal", "wood", "soft", "puddle")},
}
for name, versions in VERSIONS.items():
    for letter, sound in zip("bcd", versions):
        save(f"{name}_{letter}", sound)
