"""Cut only authentic v0195 screenshot pixels into individually positioned motion layers."""
from pathlib import Path
from PIL import Image

ROOT = Path(__file__).resolve().parents[2] / 'docs' / 'images'
OUT = Path(__file__).resolve().parent / 'public' / 'crops'
OUT.mkdir(parents=True, exist_ok=True)
# Coordinates are actual source pixels, not scaled Remotion coordinates.
REGIONS = {
    'sidebar': ('main', (0, 78, 318, 1536)),
    'deck': ('main', (318, 78, 2086, 1056)),
    'inspector': ('main', (2086, 78, 2560, 1536)),
    'library': ('main', (318, 1056, 2086, 1536)),
    'workshop-card': ('workshop', (325, 135, 1670, 1000)),
    'store-cards': ('store', (325, 128, 1700, 995)),
    'assistant-panel': ('assistant', (750, 90, 1910, 1050)),
}
for locale in ('fr', 'en'):
    for name, (capture, rect) in REGIONS.items():
        source = ROOT / f'v0195-{capture}-{locale}.png'
        if not source.exists():
            continue
        im = Image.open(source)
        assert rect[2] <= im.width and rect[3] <= im.height, (name, im.size)
        im.crop(rect).save(OUT / f'{name}-{locale}.png', optimize=True)
        print(locale, name, rect)
    source = ROOT / f'v0195-main-{locale}.png'
    if not source.exists():
        continue
    im = Image.open(source)
    # Original 5 by 3 physical key faces measured in the 2560px capture.
    for row in range(3):
        for col in range(5):
            x, y = round((392 + col * 150) * 1.6), round((185 + row * 140) * 1.6)
            rect = (x, y, x + 198, y + 189)
            im.crop(rect).save(OUT / f'key-{row}-{col}-{locale}.png', optimize=True)
            print(locale, f'key-{row}-{col}', rect)
