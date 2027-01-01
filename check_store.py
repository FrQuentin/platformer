"""Controle la taille et le format de chaque fichier de la page Steam, dans
target/steam/store (voir docs/steam.md)."""
import json
import subprocess
import sys
from pathlib import Path

from PIL import Image

import capture
from generate_screenshots import SHOTS

OUT = Path("target/steam/store")
# Largeur, hauteur (None : libre), format, transparence.
WANTED = {
    "header.png": (920, 430, "PNG", False),
    "small.png": (462, 174, "PNG", False),
    "main.png": (1232, 706, "PNG", False),
    "vertical.png": (748, 896, "PNG", False),
    "page_background.png": (1438, 810, "PNG", False),
    "library_capsule.png": (600, 900, "PNG", False),
    "library_header.png": (920, 430, "PNG", False),
    "library_hero.png": (3840, 1240, "PNG", False),
    "library_logo.png": (1280, None, "PNG", True),
    "app_icon.jpg": (184, 184, "JPEG", False),
    "shortcut_icon.png": (256, 256, "PNG", True),
    "trailer_thumbnail.png": (1920, 1080, "PNG", False),
    **{f"screenshots/{name}.png": (1920, 1080, "PNG", False) for name in SHOTS},
}
# Ce que Steam demande a la video, selon ffprobe.
VIDEO = {
    "codec_name": "h264",
    "width": 1920,
    "height": 1080,
    "r_frame_rate": "60/1",
    "pix_fmt": "yuv420p",
}
AUDIO = {"codec_name": "aac", "sample_rate": "48000", "channels": 2}

wrong = []
for name, (width, height, kind, clear) in WANTED.items():
    path = OUT / name
    if not path.exists():
        wrong.append(f"{name} : il manque")
        continue
    image = Image.open(path)
    image.load()
    if image.width != width or height not in (None, image.height):
        wrong.append(f"{name} : {image.width}x{image.height} au lieu de {width}x{height}")
    if image.format != kind:
        wrong.append(f"{name} : {image.format} au lieu de {kind}")
    holes = image.mode == "RGBA" and image.getchannel("A").getextrema()[0] < 255
    if holes != clear:
        wrong.append(f"{name} : transparence {holes} au lieu de {clear}")
    print(f"{name:30} {image.width}x{image.height} {image.format} {path.stat().st_size // 1024} Ko")
same = all((OUT / name).exists() for name in ("header.png", "library_header.png"))
if same and (OUT / "header.png").read_bytes() != (OUT / "library_header.png").read_bytes():
    wrong.append("library_header.png differe de header.png")

extra = {path.stem for path in (OUT / "screenshots").glob("*")} - set(SHOTS)
wrong += [f"screenshots : {name} est en trop" for name in sorted(extra)]

path = OUT / "trailer.mp4"
if path.exists():
    command = ["ffprobe", "-v", "error", "-of", "json", "-show_streams", "-show_format", path]
    done = subprocess.run(command, env=capture.tools(), capture_output=True, text=True, check=True)
    trailer = json.loads(done.stdout)
    streams = {stream["codec_type"]: stream for stream in trailer["streams"]}
    for kind, wanted in {"video": VIDEO, "audio": AUDIO}.items():
        for key, value in wanted.items():
            found = streams.get(kind, {}).get(key)
            if found != value:
                wrong.append(f"trailer.mp4 : {key} {found} au lieu de {value}")
    time = float(trailer["format"]["duration"])
    rate = int(streams["video"]["bit_rate"]) // 1000
    if not 45 <= time <= 60:
        wrong.append(f"trailer.mp4 : {time:.1f} s, hors de 45 a 60 s")
    if rate < 10_000:
        wrong.append(f"trailer.mp4 : {rate} kbit/s, moins de 10 000")
    print(f"{'trailer.mp4':30} {time:.1f} s, {rate} kbit/s, {path.stat().st_size >> 20} Mo")
else:
    wrong.append("trailer.mp4 : il manque")
if wrong:
    sys.exit("\n".join(wrong))
print("Tout est bon")
