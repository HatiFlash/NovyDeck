"""Clips verticaux (800 x 1000) pour téléphone : un cadre qui glisse sur les clips larges de public/assets/app.
Usage : python3 scripts/mobile-clips.py [clip-langue ...]"""
import subprocess, sys
from pathlib import Path

APP = Path(__file__).resolve().parent.parent / "public/assets/app"
# (seconde, bord gauche du cadre en pixels) ; le cadre glisse en douceur d'un point au suivant.
PATHS = {
    "add-action": [(0, 340), (0.4, 340), (1.0, 800), (1.7, 800), (2.4, 150), (3.6, 150), (4.2, 800), (4.7, 800), (5.4, 150), (6.4, 150), (7.1, 360), (9.6, 340)],
    "on-off": [(0, 340), (1.0, 400), (1.6, 350), (2.6, 350), (3.4, 640), (5.0, 640), (5.6, 560), (7.3, 560), (7.9, 340)],
    "one-key": [(0, 350), (1.0, 440), (2.6, 420), (3.6, 140), (5.3, 140), (6.0, 400), (7.6, 400), (8.2, 350), (9.0, 800), (9.4, 800), (10.1, 300), (10.6, 150), (12.0, 170), (12.9, 440), (22.4, 440), (23.2, 400), (24.2, 350)],
    "workshop": [(0, 290), (0.5, 290), (1.5, 370), (3.4, 370), (4.0, 110), (4.3, 110), (5.0, 800), (5.5, 800), (6.3, 0), (7.4, 0)],
    "icon-style": [(0, 340), (0.4, 340), (1.2, 800), (2.3, 800), (3.0, 500), (4.0, 400), (5.8, 400), (6.7, 340), (7.6, 390), (9.6, 390), (10.4, 340)],
}

POSTER = {"one-key": 440}  # son image d’attente est prise pendant la démonstration, pas au début

def expr(points):
    out = str(points[-1][1])
    for (t0, a), (t1, b) in reversed(list(zip(points, points[1:]))):
        k = f"((t-{t0})/{t1 - t0:.3f})"
        out = f"if(lt(t,{t1}),{a}+({b - a})*{k}*{k}*(3-2*{k}),{out})"
    return out

for name in sys.argv[1:] or [f"{c}-{l}" for c in PATHS for l in ("fr", "en")]:
    points = PATHS[name.rsplit("-", 1)[0]]
    ff = ["ffmpeg", "-v", "error", "-y", "-i", APP / f"{name}.mp4"]
    crop = f"crop=800:1000:x='{expr(points)}':y=0"
    subprocess.run([*ff, "-an", "-vf", crop, "-c:v", "libx264", "-crf", "23", "-preset", "slow", "-pix_fmt", "yuv420p", "-movflags", "+faststart", APP / f"{name}-m.mp4"], check=True)
    subprocess.run([*ff[:4], "-i", APP / f"{name}.webp", "-vf", f"scale=1600:-1,crop=800:1000:{POSTER.get(name.rsplit("-", 1)[0], points[0][1])}:0", "-quality", "82", APP / f"{name}-m.webp"], check=True)
