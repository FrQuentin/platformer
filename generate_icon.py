"""Dessine l'icone (pip install pillow numpy) : icon/icon.png, 1024x1024,
icon/Kitsu.icns pour macOS (avec iconutil, fourni avec le systeme),
icon/kitsu.ico pour le .exe de Windows et icon/window.png pour sa fenetre.

Les coordonnees sont celles de l'image finale. Tout est dessine en plus grand
puis reduit, pour des bords lisses."""
import os, shutil, subprocess, tempfile
import numpy as np
from PIL import Image, ImageChops, ImageDraw, ImageFilter

SIZE, BIG = 1024, 3
FULL = SIZE * BIG

def rgb(text):
    return tuple(int(text[i:i + 2], 16) for i in (0, 2, 4))

def curve(start, *segments):
    """Une ligne fermee, faite de courbes de Bezier (deux appuis, une fin)."""
    points, here = [], np.array(start, float)
    for a, b, end in segments:
        a, b, end = (np.array(p, float) for p in (a, b, end))
        for t in np.linspace(0, 1, 40):
            points.append((1 - t) ** 3 * here + 3 * (1 - t) ** 2 * t * a + 3 * (1 - t) * t * t * b + t**3 * end)
        here = end
    return np.array(points)

def mirror(points):
    return np.stack([SIZE - points[:, 0], points[:, 1]], axis=1)

def both(points):
    """La moitie droite, du haut vers le bas, et son reflet."""
    return np.concatenate([points, mirror(points)[::-1]])

def shape(points):
    mask = Image.new("L", (FULL, FULL))
    ImageDraw.Draw(mask).polygon([tuple(p) for p in points * BIG], fill=255)
    return mask

def oval(x, y, rx, ry):
    mask = Image.new("L", (FULL, FULL))
    ImageDraw.Draw(mask).ellipse([(x - rx) * BIG, (y - ry) * BIG, (x + rx) * BIG, (y + ry) * BIG], fill=255)
    return mask

def gradient(top, bottom, y0, y1):
    """Un degrade vertical entre ces deux hauteurs."""
    part = np.clip((np.arange(FULL) / BIG - y0) / (y1 - y0), 0, 1)[:, None]
    column = (np.array(rgb(top)) * (1 - part) + np.array(rgb(bottom)) * part).round().astype("uint8")
    return Image.fromarray(column[:, None, :]).resize((FULL, FULL), Image.NEAREST)

def fade(mask, strength):
    return mask.point(lambda v: round(v * strength))

def inside(mask, other):
    return ImageChops.multiply(mask, other)

def shadow(img, mask, dy, blur, strength, clip=None, color="1c1030"):
    """L'ombre douce d'une forme sur ce qui est derriere."""
    dark = ImageChops.offset(mask, 0, dy * BIG).filter(ImageFilter.GaussianBlur(blur * BIG))
    dark = fade(dark, strength)
    img.paste(rgb(color), (0, 0), inside(dark, clip) if clip else dark)

def tile():
    """La forme exacte des icones de macOS : avec une autre, les versions
    recentes du systeme ajoutent un cadre gris autour."""
    mask = Image.new("L", (FULL, FULL))
    ImageDraw.Draw(mask).rounded_rectangle([100 * BIG, 100 * BIG, 924 * BIG - 1, 924 * BIG - 1], 185 * BIG, fill=255)
    return mask

HEAD = both(curve((512, 338), ((612, 338), (696, 380), (730, 470)), ((748, 524), (786, 560), (826, 590)),
                  ((760, 664), (656, 690), (604, 748)), ((576, 780), (546, 796), (512, 796))))
FACE = both(curve((512, 664), ((548, 660), (566, 632), (592, 600)), ((640, 545), (740, 556), (840, 584)),
                  ((840, 700), (700, 860), (512, 860))))
EAR = curve((566, 372), ((612, 296), (690, 214), (750, 196)), ((782, 188), (796, 214), (797, 250)),
            ((800, 340), (780, 440), (738, 512)), ((690, 450), (620, 400), (566, 372)))
EAR_TIP = curve((640, 180), ((700, 250), (760, 300), (830, 330)), ((830, 250), (800, 160), (740, 150)),
                ((700, 150), (660, 160), (640, 180)))
EAR_INSIDE = curve((640, 380), ((672, 326), (708, 288), (742, 268)), ((756, 330), (748, 400), (722, 456)),
                   ((700, 424), (672, 400), (640, 380)))
BODY = both(curve((512, 730), ((640, 730), (700, 790), (740, 1000)), ((660, 1000), (580, 1000), (512, 1000))))
CHEST = both(curve((512, 800), ((570, 800), (610, 850), (620, 1000)), ((580, 1000), (540, 1000), (512, 1000))))
SCARF = both(curve((512, 770), ((600, 770), (660, 740), (694, 716)), ((730, 740), (742, 790), (730, 826)),
                   ((670, 876), (590, 892), (512, 892))))
KNOT = curve((604, 846), ((640, 836), (684, 820), (708, 806)), ((734, 850), (752, 900), (758, 960)),
             ((720, 968), (672, 968), (640, 960)), ((632, 920), (620, 880), (604, 846)))

def hill(points):
    xs = np.linspace(80, 944, 200)
    ys = np.interp(xs, *zip(*points))
    ys = np.convolve(np.pad(ys, 20, mode="edge"), np.ones(41) / 41, "valid")
    return shape(np.concatenate([np.stack([xs, ys], axis=1), [[944, 960], [80, 960]]]))

def picture():
    img = gradient("2f8fee", "b9e6ff", 100, 760)
    # Le soleil et son halo.
    for radius, strength in ((210, 0.16), (160, 0.22), (112, 1)):
        img.paste(gradient("fff3b0", "ffd24a", 160, 384), (0, 0), fade(oval(286, 276, radius, radius), strength))
    # Des montagnes, puis deux collines.
    peaks = np.array([(80, 640), (190, 500), (270, 590), (380, 440), (520, 610), (660, 470), (790, 600), (880, 520), (944, 580), (944, 960), (80, 960)], float)
    img.paste(gradient("8fbdf0", "c9e6fb", 440, 760), (0, 0), shape(peaks))
    img.paste(gradient("63c558", "2f9a4a", 620, 860), (0, 0), hill([(80, 700), (260, 660), (520, 760), (800, 650), (944, 690)]))
    img.paste(gradient("8fe066", "3fae4c", 730, 940), (0, 0), hill([(80, 800), (300, 830), (560, 790), (760, 830), (944, 780)]))

    head, body, scarf = shape(HEAD), shape(BODY), shape(SCARF)
    ears = ImageChops.lighter(shape(EAR), shape(mirror(EAR)))
    fox = ImageChops.lighter(ImageChops.lighter(head, body), ears)
    shadow(img, fox, 14, 26, 0.38)
    img.paste(gradient("e87420", "b9500f", 740, 940), (0, 0), body)
    img.paste(rgb("fff4e0"), (0, 0), shape(CHEST))

    # L'echarpe.
    for part in (shape(KNOT), scarf):
        shadow(img, part, 10, 12, 0.4, body)
        img.paste(gradient("35d0cc", "128a96", 740, 930), (0, 0), part)
    folds = Image.new("L", (FULL, FULL))
    for dy in (0, 34):
        line = curve((300, 780 + dy), ((400, 850 + dy), (624, 850 + dy), (724, 780 + dy))) * BIG
        ImageDraw.Draw(folds).line([tuple(p) for p in line], fill=70, width=6 * BIG)
    img.paste(rgb("0b5f6c"), (0, 0), inside(folds, scarf))

    # Les oreilles, puis la tete par-dessus.
    img.paste(gradient("ff9a3c", "e8701c", 200, 500), (0, 0), ears)
    tips = ImageChops.lighter(shape(EAR_TIP), shape(mirror(EAR_TIP)))
    img.paste(rgb("4a2430"), (0, 0), inside(tips, ears))
    img.paste(gradient("7a3420", "c25a2a", 270, 460), (0, 0), ImageChops.lighter(shape(EAR_INSIDE), shape(mirror(EAR_INSIDE))))
    shadow(img, head, 14, 18, 0.42, ImageChops.lighter(ImageChops.lighter(body, scarf), shape(KNOT)))
    shadow(img, head, -6, 12, 0.3, ears)
    img.paste(gradient("ffa544", "ee7418", 340, 700), (0, 0), head)
    # Une lumiere douce sur le front.
    glow = oval(512, 398, 150, 46).filter(ImageFilter.GaussianBlur(26 * BIG))
    img.paste(rgb("ffd79a"), (0, 0), fade(inside(glow, head), 0.75))
    img.paste(gradient("fffaf0", "f2dcc4", 560, 800), (0, 0), inside(shape(FACE), head))

    # Les yeux, le museau et le sourire.
    for side in (-1, 1):
        x = 512 + side * 104
        img.paste(rgb("2a1a30"), (0, 0), oval(x, 540, 33, 46))
        img.paste(rgb("ffffff"), (0, 0), oval(x + 10, 522, 12, 15))
        img.paste(rgb("8a6a98"), (0, 0), fade(oval(x - 8, 562, 9, 9), 0.8))
        blush = oval(512 + side * 196, 622, 34, 18).filter(ImageFilter.GaussianBlur(8 * BIG))
        img.paste(rgb("ff9a7a"), (0, 0), fade(inside(blush, head), 0.6))
    draw = ImageDraw.Draw(img)
    for side in (-1, 1):
        smile = curve((512, 712), ((512 + side * 6, 740), (512 + side * 44, 744), (512 + side * 58, 722))) * BIG
        draw.line([tuple(p) for p in smile], fill=rgb("2a1a30"), width=9 * BIG, joint="curve")
        x, y = smile[-1]
        draw.ellipse([x - 4.5 * BIG, y - 4.5 * BIG, x + 4.5 * BIG, y + 4.5 * BIG], fill=rgb("2a1a30"))
    nose = both(curve((512, 664), ((540, 664), (558, 670), (556, 684)), ((552, 704), (528, 718), (512, 718))))
    img.paste(rgb("2a1a30"), (0, 0), shape(nose))
    img.paste(rgb("ffffff"), (0, 0), fade(oval(500, 676, 13, 6), 0.55))
    return img

def icon():
    frame = tile()
    img = picture()
    # Un filet de lumiere sur le bord, comme sur les icones du systeme.
    rim = ImageChops.subtract(frame, ImageChops.offset(frame.filter(ImageFilter.GaussianBlur(2 * BIG)), 0, 5 * BIG))
    img.paste(rgb("ffffff"), (0, 0), fade(rim, 0.45))
    result = Image.new("RGBA", (FULL, FULL))
    under = ImageChops.offset(frame, 0, 10 * BIG).filter(ImageFilter.GaussianBlur(12 * BIG))
    result.paste((0, 0, 0, 255), (0, 0), fade(under, 0.32))
    result.putalpha(fade(under, 0.32))
    img.putalpha(frame)
    result.alpha_composite(img)
    return result.resize((SIZE, SIZE), Image.LANCZOS)

if __name__ == "__main__":
    os.makedirs("icon", exist_ok=True)
    image = icon()
    image.save("icon/icon.png", optimize=True)
    # Sous Windows, les icones n'ont pas de marge.
    tight = image.crop((90, 90, 934, 934))
    sizes = [(s, s) for s in (16, 24, 32, 48, 64, 128, 256)]
    tight.resize((256, 256), Image.LANCZOS).save("icon/kitsu.ico", sizes=sizes, bitmap_format="bmp")
    tight.resize((64, 64), Image.LANCZOS).save("icon/window.png", optimize=True)
    if shutil.which("iconutil"):
        with tempfile.TemporaryDirectory() as folder:
            folder = os.path.join(folder, "Kitsu.iconset")
            os.mkdir(folder)
            for size in (16, 32, 128, 256, 512):
                for scale, suffix in ((1, ""), (2, "@2x")):
                    small = image.resize((size * scale, size * scale), Image.LANCZOS)
                    small.save(f"{folder}/icon_{size}x{size}{suffix}.png")
            subprocess.run(["iconutil", "-c", "icns", folder, "-o", "icon/Kitsu.icns"], check=True)
    print("Icone dans icon/")
