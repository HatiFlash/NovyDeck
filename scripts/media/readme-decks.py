"""Assemble les maquettes du README à partir des captures du test `readme_decks`.
Usage : python scripts/media/readme-decks.py <dossier des captures> docs/images/readme-decks.webp   (demande Pillow)"""
import json
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter, ImageFont

DECKS = [
    [("fifine_d6", "FIFINE D6"), ("akp153e", "AJAZZ AKP153E"), ("akp03", "AJAZZ AKP03"), ("n4", "Mirabox N4")],
    [("mirabox_xl", "Mirabox XL"), ("elgato_plus", "Elgato Stream Deck +"), ("corsair_galleon", "Corsair Galleon 100 SD"), ("n1en", "Mirabox N1")],
    [("elgato_neo", "Elgato Neo"), ("elgato_pedal", "Elgato Pedal"), ("loupedeck_ct", "Loupedeck CT"), ("loupedeck_live", "Loupedeck Live")],
]
SCALE, SIDE, TOP, BOTTOM = 1.6, 50, 42, 36  # points d'écran autour des commandes : le cadre du deck et son ombre
CELL, IMAGE, LABEL, BACK = (620, 470), (572, 372), 28, (13, 19, 32)
folder, out = Path(sys.argv[1]), sys.argv[2]
font = ImageFont.truetype("seguisb.ttf", LABEL)
sheet = Image.new("RGB", (CELL[0] * 4, CELL[1] * 3), BACK)
draw = ImageDraw.Draw(sheet)
for y, row in enumerate(DECKS):
    for x, (name, label) in enumerate(row):
        left, top, right, bottom = json.loads((folder / f"deck-{name}.json").read_text())
        box = [round(v * SCALE) for v in (left - SIDE, top - TOP, right + SIDE, bottom + BOTTOM)]
        shot = Image.open(folder / f"deck-{name}.png").convert("RGB").crop(box)
        shot.thumbnail(IMAGE, Image.Resampling.LANCZOS)
        # Bords fondus : le fond de la fenêtre se perd dans celui de la planche.
        mask = Image.new("L", shot.size, 0)
        ImageDraw.Draw(mask).rounded_rectangle((8, 8, shot.width - 9, shot.height - 9), 30, fill=255)
        middle = CELL[0] * x + CELL[0] // 2
        at = (middle - shot.width // 2, CELL[1] * y + 22 + (IMAGE[1] - shot.height) // 2)
        sheet.paste(shot, at, mask.filter(ImageFilter.GaussianBlur(5)))
        draw.text((middle, CELL[1] * y + 22 + IMAGE[1] + 14), label, font=font, fill=(226, 232, 242), anchor="ma")
sheet.save(out, quality=88, method=6)
