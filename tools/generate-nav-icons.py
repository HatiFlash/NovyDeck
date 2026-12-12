#!/usr/bin/env python3
"""Regenerate the built-in page/folder navigation faces (requires Pillow).

Run from anywhere: python3 tools/generate-nav-icons.py
85px opaque black faces, 17-frame/680ms one-shot GIFs, like the system catalog.
"""
from pathlib import Path
import math

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[1] / "res/animated-icons/system"
SIZE = 85
SCALE = 3
FRAMES = 17
DURATION = 40
BLACK = (0, 0, 0)
BLUE = (55, 128, 246)
CYAN = (119, 220, 247)
WHITE = (235, 246, 255)
DIM = (49, 88, 125)


def face(direction: int, folder: bool, phase: float) -> Image.Image:
    canvas = Image.new("RGB", (SIZE * SCALE, SIZE * SCALE), BLACK)
    draw = ImageDraw.Draw(canvas)

    def box(points, *, fill=None, outline=None, width=1, radius=0):
        rect = tuple(round(v * SCALE) for v in points)
        draw.rounded_rectangle(rect, radius=radius * SCALE, fill=fill,
                               outline=outline, width=width * SCALE)

    if folder:
        box((13, 30, 70, 63), fill=(15, 36, 57), outline=BLUE, width=2, radius=5)
        box((17, 25, 40, 35), fill=BLUE, radius=3)
        draw.line([(19 * SCALE, 54 * SCALE), (64 * SCALE, 54 * SCALE)],
                  fill=DIM, width=2 * SCALE)
    else:
        # Two page sheets: recognizable navigation rather than a circled arrow.
        box((21, 17, 61, 58), fill=(17, 36, 60), outline=DIM, width=2, radius=4)
        box((25, 21, 65, 62), fill=(20, 45, 70), outline=BLUE, width=2, radius=4)
        for y in (30, 35):
            draw.line([(35 * SCALE, y * SCALE), (55 * SCALE, y * SCALE)],
                      fill=DIM, width=2 * SCALE)

    # The chevron slides in its direction and settles exactly on its resting face.
    offset = direction * (8 * math.sin(math.pi * phase) ** 2)
    x, y = 42 + offset, 43
    tip = x + direction * 12
    base = x - direction * 5
    vertices = [(round(px * SCALE), round(py * SCALE)) for px, py in
                [(base, y - 10), (tip, y), (base, y + 10)]]
    draw.line(vertices, fill=WHITE, width=5 * SCALE, joint="curve")
    draw.ellipse(((tip - 2) * SCALE, (y - 2) * SCALE,
                  (tip + 2) * SCALE, (y + 2) * SCALE), fill=CYAN)
    return canvas.resize((SIZE, SIZE), Image.Resampling.LANCZOS)


def generate(name: str, direction: int, folder: bool = False) -> None:
    output = ROOT / name
    output.mkdir(parents=True, exist_ok=True)
    frames = [face(direction, folder, i / (FRAMES - 1)) for i in range(FRAMES)]
    # GIF is palette-based. Saving the decoded final GIF frame as the rest PNG
    # guarantees pixel-identical final/rest despite quantization.
    frames[0].save(output / "navigate.gif", save_all=True,
                   append_images=frames[1:], duration=DURATION,
                   disposal=1, optimize=False)
    with Image.open(output / "navigate.gif") as gif:
        count = getattr(gif, "n_frames", 1)
        assert count == FRAMES, (name, count)
        gif.seek(count - 1)
        gif.convert("RGB").save(output / "rest-repos.png")


def main() -> None:
    generate("page-previous", -1)
    generate("page-next", 1)
    generate("folder-back", -1, folder=True)


if __name__ == "__main__":
    main()
