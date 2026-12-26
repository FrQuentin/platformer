"""Dessine les blocs mysteres dans assets/mystery.png : tiles.png, dont les
jaunes et les bruns deviennent violets. A relancer si tiles.png change.
Pour regenerer : python3 generate_mystery.py (necessite pillow)"""

import colorsys

from PIL import Image

image = Image.open("assets/tiles.png").convert("RGBA")
pixels = image.load()
for y in range(image.height):
    for x in range(image.width):
        r, g, b, a = pixels[x, y]
        h, s, v = colorsys.rgb_to_hsv(r / 255, g / 255, b / 255)
        if h < 0.2 and s > 0.3:
            r, g, b = colorsys.hsv_to_rgb(0.76 + h / 4, 0.75 * s, v)
            pixels[x, y] = tuple(round(255 * c) for c in (r, g, b)) + (a,)
image.save("assets/mystery.png")
