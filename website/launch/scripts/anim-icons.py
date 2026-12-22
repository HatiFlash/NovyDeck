"""Copie dans le site les icônes animées de l'application (mono et iOS).
Usage : python3 scripts/anim-icons.py <dossier res de NovyDeck>   (demande Pillow)"""
import shutil, sys
from pathlib import Path
from PIL import Image

RES, OUT = Path(sys.argv[1]), Path(__file__).resolve().parent.parent / "public/assets/v0235/anim"
# nom sur le site : dossier, état de départ, état d'arrivée, animation aller, animation retour
ICONS = {
    "audio-output": ("media/audio-output", "haut-parleur", "casque", "to-headphones", "to-speaker"),
    "mic": ("media/mic", "actif", "muet", "mute", "unmute"),
    "play-pause": ("media/play-pause", "lecture", "pause", "to-pause", "to-play"),
    "obs-rec": ("media/obs-rec", "arret", "enregistrement", "start", "stop"),
    "plug": ("home/plug", "off", "on", "allumer", "eteindre"),
    "lock": ("home/lock", "verrouille", "deverrouille", "deverrouiller", "verrouiller"),
    "brightness": ("system/brightness", "basse", "haute", "up", "down"),
    "theme": ("system/theme", "sombre", "clair", "to-light", "to-dark"),
}
for style, pack in (("mono", "animated-icons"), ("ios", "animated-icons-ios")):
    (OUT / style).mkdir(parents=True, exist_ok=True)
    for name, (folder, a, b, go, back) in ICONS.items():
        src = RES / pack / folder
        for x, rest in (("a", a), ("b", b)):
            Image.open(src / f"rest-{rest}.png").save(OUT / style / f"{name}-{x}.webp", lossless=True)
        for x, gif in (("ab", go), ("ba", back)):
            shutil.copyfile(src / f"{gif}.gif", OUT / style / f"{name}-{x}.gif")
