"""Dessine des maquettes en relief (pip install pillow numpy), pour
generate_map.py et generate_secret_map.py.

Le sol est une grille : chaque case a une hauteur et des couleurs. On la regarde
de trois quarts, d'en haut : une case (x, y) de hauteur z se dessine en
(x, y - z), et sa face avant descend jusqu'a la case de devant. La lumiere vient
de la gauche : les ombres tombent a droite."""
import math
import numpy as np
from PIL import Image, ImageDraw

INK = (35, 25, 40)

def rgb(text):
    return tuple(int(text[i:i + 2], 16) for i in (0, 2, 4))

def tint(color, level):
    """Plus clair (vers le soleil) ou plus sombre (vers la nuit), par crans."""
    color, level = np.asarray(color, float), np.asarray(level, float)[..., None]
    light = color + (np.array([255, 250, 214]) - color) * 0.2 * np.clip(level, 0, 3)
    dark = color + (np.array([34, 26, 78]) - color) * 0.19 * np.clip(-level, 0, 4.4)
    return np.where(level > 0, light, dark)

def shade(text, level):
    return tuple(int(v) for v in tint(rgb(text), level))

def noise(seed, scale, w, h):
    """Du bruit doux, entre -1 et 1."""
    rng = np.random.default_rng(seed)
    small = Image.fromarray((rng.random((h // scale + 3, w // scale + 3)) * 255).astype("uint8"))
    big = small.resize((small.width * scale, small.height * scale), Image.BICUBIC)
    return np.asarray(big, dtype=float)[:h, :w] / 127.5 - 1

def ball(img, x, y, r, color, outline=INK, squash=1.0):
    """Une boule eclairee de la gauche."""
    px = img.load()
    for j in range(-math.ceil(r) - 1, math.ceil(r) + 2):
        for i in range(-math.ceil(r) - 1, math.ceil(r) + 2):
            far = math.hypot(i, j / squash) / r
            px_x, px_y = round(x) + i, round(y) + j
            if far > 1.0 or not (0 <= px_x < img.width and 0 <= px_y < img.height):
                continue
            if outline and far > 1 - 1.05 / r:
                px[px_x, px_y] = outline + (255,)
                continue
            lit = -(i * 0.75 + j) / r
            level = 2 if lit > 0.72 else 1 if lit > 0.3 else 0 if lit > -0.25 else -1 if lit > -0.7 else -2
            px[px_x, px_y] = shade(color, level) + (255,)

class Relief:
    def __init__(self, w, h, depth, sea=True):
        self.w, self.h, self.depth = w, h, depth
        self.Y, self.X = np.mgrid[0:depth, 0:w].astype(float)
        shape = (depth, w)
        self.z = np.zeros(shape) if sea else np.full(shape, -999.0)
        self.floor = np.full(shape, -9999.0)   # le dessous d'une ile qui flotte
        self.top = np.zeros(shape + (3,))
        self.side = np.zeros(shape + (3,))
        self.land = np.zeros(shape, bool)
        self.built = np.zeros(shape, bool)  # construit : aretes nettes, sans terre
        self.flat = np.zeros(shape, bool)   # sa couleur ne depend pas de la pente
        self.face = np.zeros(shape, int)
        self.u = np.zeros(shape, int)
        self.faces = [None]
        self.shadow = np.full(shape, -999.0)
        self.boards = []

    def put(self, here, z, top=None, side=None, built=False, face=None, u=None, flat=None):
        """Pose cette matiere la ou `here` est vrai."""
        z = np.broadcast_to(z, self.z.shape)
        self.z[here] = z[here]
        for layer, color in ((self.top, top), (self.side, side)):
            if color is not None:
                color = np.asarray(rgb(color) if isinstance(color, str) else color, float)
                layer[here] = np.broadcast_to(color, layer.shape)[here]
        self.land[here], self.built[here] = True, built
        self.flat[here] = built if flat is None else flat
        self.face[here] = 0
        if face is not None:
            self.faces.append(np.asarray(face.convert("RGBA")).astype(float))
            self.face[here] = len(self.faces) - 1
            self.u[here] = u[here]

    def height(self, x, y):
        return self.z[int(y), int(x)]

    # --- Des volumes. (x, y) : le milieu de leur face avant, au sol. ---
    def box(self, x, y, w, d, h, top, side, face=None):
        """Une boite ; `face` est l'image de sa facade, de w x h."""
        left = x - w // 2
        here = (self.X >= left) & (self.X < left + w) & (self.Y <= y) & (self.Y > y - d)
        z0 = self.height(x, y)
        self.put(here, z0 + h, top, side, True, face, (self.X - left).astype(int))
        return z0 + h

    def drum(self, x, y, rx, h, top, side, face=None, flat=0.5, z0=None):
        """Un cylindre ; `y` est son milieu."""
        far = np.hypot((self.X - x) / rx, (self.Y - y) / (rx * flat))
        z0 = self.height(x, y) if z0 is None else z0
        here = far <= 1
        self.put(here, z0 + h, top, side, True, face, (self.X - x + rx).astype(int).clip(0))
        # Sa face tourne : claire a gauche, sombre a droite.
        turn = np.round((self.X - x) / rx * -1.6 - 0.2)
        self.side[here] = tint(self.side, turn)[here]
        return z0 + h

    def roof(self, x, y, w, d, h, color):
        """Deux pans ; le faite va de gauche a droite. Une case derriere le mur,
        qui reste visible dessous."""
        y, left = y - 1, x - w // 2
        here = (self.X >= left) & (self.X < left + w) & (self.Y <= y) & (self.Y > y - d)
        z0, part = self.height(x, y - d / 2), 1 - np.abs(self.Y - (y - d / 2)) / (d / 2)
        tile = np.where((self.X + (self.Y // 3 % 2) * 3) % 6 < 1, -1, 0) + np.where(self.X < left + 2, 1, 0) - np.where(self.X > left + w - 3, 1, 0)
        paint = tint(np.broadcast_to(np.array(rgb(color), float), self.top.shape), tile)
        self.put(here, z0 + h * part, paint, paint, True)

    def cone(self, x, y, rx, h, color, z0=None, flat=0.5, power=1.0):
        far = np.hypot((self.X - x) / rx, (self.Y - y) / (rx * flat))
        z0 = self.height(x, y) if z0 is None else z0
        turn = np.round(np.clip((self.X - x) / rx * -3, -2, 2))
        paint = tint(np.broadcast_to(np.array(rgb(color), float), self.top.shape), turn)
        self.put(far <= 1, z0 + h * (1 - far.clip(0, 1) ** power), paint, paint, True)

    def board(self, img, x, y, lift=0, shadow=5):
        """Une image debout, les pieds en (x, y)."""
        z = self.height(x, y)
        self.boards.append((img, round(x), round(y), z + lift))
        if shadow:
            far = np.hypot((self.X - x - shadow * 0.7) / (shadow * 1.5), (self.Y - y - 1) / (shadow * 0.6))
            here = (far <= 1) & (np.abs(self.z - z) < 4)
            self.shadow[here] = np.maximum(self.shadow, self.z + 1)[here]

    def cast(self, reach=110, fall=0.85):
        """L'ombre portee : jusqu'a quelle hauteur chaque case est dans le noir."""
        for s in range(1, reach):
            dy = round(s * 0.35)
            moved = np.full_like(self.z, -999.0)
            moved[dy:, s:] = self.z[:self.depth - dy, :self.w - s] - s * fall
            self.shadow = np.maximum(self.shadow, moved)

    def render(self):
        """L'image, transparente ou il n'y a rien, et la case vue en chaque point."""
        rows, cols = np.mgrid[0:self.h, 0:self.w]
        seen = np.full((self.h, self.w), -1)
        limit = np.full(self.w, self.h)
        for y in range(self.depth - 1, -1, -1):
            top = np.floor(y - self.z[y]).astype(int)
            real = self.z[y] > -900
            low = np.minimum(limit, np.where(self.floor[y] > -9000, y - self.floor[y], 9999)).astype(int)
            here = (rows >= top) & (rows < low) & real
            seen[here] = y
            limit = np.where(real, np.minimum(limit, top), limit)
        self.seen = seen
        y, x = seen.clip(0), cols
        z = self.z[y, x]
        v = y - rows                      # la hauteur de ce point
        # Une moyenne, pour une lumiere sans grain.
        soft = np.where(self.z < -900, 0, self.z)
        for axis in (0, 1):
            soft = sum(np.roll(soft, k, axis) for k in range(-2, 3)) / 5
        slope = (np.roll(soft, -2, 1) - np.roll(soft, 2, 1)) / 4
        light = np.clip(np.round(slope * 1.5), -2, 2)
        built, flat = self.built[y, x], self.flat[y, x]
        upper = rows == np.floor(y - z)
        lit = np.where(flat, 0, light[y, x])
        ragged = (self.X * 7919 % 13 // 4)[y, x] + 1
        lip = ~built & (z - v <= ragged)   # l'herbe deborde un peu
        color = np.where((upper | lip)[..., None], self.top[y, x], self.side[y, x])
        level = np.where(upper, lit, np.where(lip, lit - 1, np.where(built, -0.0, lit * 0.8 - 0.4)))
        # Des couches de roche.
        layer = ((v + (self.X * 0.13 + 3 * np.sin(self.X / 9))[y, x]) // 5) % 3
        level = level - np.where(~upper & ~lip & ~built, (layer == 0) * 0.8, 0)
        level = level - (~upper & ~built & (v < 3)) * 1
        # Les facades.
        for number in range(1, len(self.faces)):
            image = self.faces[number]
            here = (self.face[y, x] == number) & ~upper
            row = (z - v - 1).astype(int).clip(0, image.shape[0] - 1)
            pixel = image[row, self.u[y, x].clip(0, image.shape[1] - 1)]
            here &= pixel[..., 3] > 0
            color = np.where(here[..., None], pixel[..., :3], color)
        # Une face est eclairee par devant, pas par son propre sommet.
        front = self.shadow[(y + 2).clip(0, self.depth - 1), x]
        dark = np.where(upper, self.shadow[y, x] > z + 0.5, front > v + 0.5)
        level = level - dark * 1.5
        color = tint(color, np.round(level * 2) / 2)
        # Un contour, la ou ce qui est construit se detache.
        far = np.pad(seen, 1, mode="edge")
        gap = np.zeros_like(seen, bool)
        for dy, dx in ((0, 1), (2, 1), (1, 0), (1, 2)):
            gap |= seen - far[dy:dy + self.h, dx:dx + self.w] > 5
        color = np.where((gap & built)[..., None], np.array(INK, float), color)
        out = np.zeros((self.h, self.w, 4), "uint8")
        out[..., :3] = color.clip(0, 255)
        out[..., 3] = np.where(seen >= 0, 255, 0)
        self.stand(out)
        return Image.fromarray(out)

    def stand(self, out):
        """Les images debout, cachees par ce qui est devant elles."""
        self.covered = np.zeros(self.seen.shape, bool)
        for img, x, y, z in sorted(self.boards, key=lambda one: one[2]):
            art = np.asarray(img.convert("RGBA"))
            top, left = round(y - z) - art.shape[0] + 1, x - art.shape[1] // 2
            for j in range(art.shape[0]):
                for i in range(art.shape[1]):
                    r, c = top + j, left + i
                    if art[j, i, 3] and 0 <= r < self.h and 0 <= c < self.w and self.seen[r, c] <= y + 1:
                        out[r, c] = art[j, i]
                        self.seen[r, c] = y
                        self.covered[r, c] = True

def reach(mask, size):
    """La distance de chaque case a la plus proche de `mask`, jusqu'a `size`."""
    h, w = mask.shape
    far = np.full((h, w), 99.0)
    solid = np.pad(mask, size)
    for dy in range(-size, size + 1):
        for dx in range(-size, size + 1):
            away = math.hypot(dx, dy)
            if away <= size:
                here = solid[size + dy:size + dy + h, size + dx:size + dx + w]
                far[here] = np.minimum(far[here], away)
    return far

def bend(a, b, c, t):
    """Une courbe de a vers c, tiree par b."""
    return tuple(p * (1 - t) ** 2 + q * 2 * t * (1 - t) + r * t * t for p, q, r in zip(a, b, c))

def road(land, stops, bends, colors, plank="b07a48", post="6e4630", wide=6.0):
    """Le chemin : il suit le sol, et devient un pont au-dessus du vide."""
    ground = land.land.copy()
    best = np.full(land.z.shape, 99.0)
    height, along = np.zeros_like(best), np.zeros_like(best)
    legs = np.zeros(land.z.shape, int)
    length = 0
    for k, (a, b, c) in enumerate(zip(stops, bends, stops[1:])):
        steps = 260
        last = None
        for i in range(steps + 1):
            x, y, z = bend(a, b, c, i / steps)
            if last:
                length += math.hypot(x - last[0], y - last[1])
            last = (x, y)
            x0, x1, y0, y1 = int(x) - 18, int(x) + 19, int(y) - 14, int(y) + 15
            area = (slice(max(y0, 0), y1), slice(max(x0, 0), x1))
            far = np.hypot(land.X[area] - x, (land.Y[area] - y) * 1.35)
            near = far < best[area]
            best[area] = np.where(near, far, best[area])
            height[area] = np.where(near, z, height[area])
            along[area] = np.where(near, length, along[area])
            legs[area] = np.where(near, k + (i > steps / 2), legs[area])
    # Le sol rejoint le chemin en pente douce.
    part = np.clip((best - wide) / 9, 0, 1)
    hold = ground & (best < wide + 9) & ~land.built
    land.z[hold] = (height * (1 - part) + land.z * part)[hold]
    paint = np.array([rgb(c) for c in colors], float)[legs]
    grain = noise(77, 3, land.w, land.depth) > 0.35
    on = ground & (best < wide) & ~land.built
    land.top[on] = tint(paint, np.where(grain, -0.5, 0) - (best > wide - 1.3))[on]
    # Le pont : des planches, une corde de chaque cote, et des poteaux.
    deck = ~ground & (best < wide)
    boards = np.where(along % 5 < 1, -2.0, np.where(along % 10 < 5, 0, 0.5))
    land.put(deck, height, tint(np.broadcast_to(np.array(rgb(plank), float), land.top.shape), boards), plank, True)
    return deck, height

def bridge_sides(land, deck, height, plank, post, under):
    """Sous un pont : des poteaux, et l'ombre de l'eau."""
    tall = int(height[deck].max()) + 2 if deck.any() else 1
    face = Image.new("RGBA", (land.w, tall))
    d = ImageDraw.Draw(face)
    for x in range(land.w):
        d.line([x, 0, x, 2], fill=shade(plank, -1) + (255,))
        d.point((x, 3), fill=INK + (255,))
        if x % 14 < 3:
            d.line([x, 4, x, tall], fill=shade(post, 1 - x % 14) + (255,))
        elif under:
            d.line([x, 4, x, tall], fill=rgb(under) + (255,))
    land.faces.append(np.asarray(face).astype(float))
    land.face[deck], land.u[deck] = len(land.faces) - 1, land.X[deck].astype(int)

def sheet(cells, columns):
    """Range des images de meme taille par lignes."""
    w, h = cells[0].size
    out = Image.new("RGBA", (w * columns, h * math.ceil(len(cells) / columns)))
    for i, cell in enumerate(cells):
        out.paste(cell, (i % columns * w, i // columns * h))
    return out
