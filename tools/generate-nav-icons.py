#!/usr/bin/env python3
"""Regenerate the built-in page/folder navigation faces (requires Pillow).

Run from anywhere: python3 tools/generate-nav-icons.py
85px transparent faces, 17-frame/680ms one-shot GIFs.
"""
from pathlib import Path
import math

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[1] / "res/animated-icons/system"
SIZE = 85
SCALE = 3
FRAMES = 17
DURATION = 40
CLEAR = (0, 0, 0, 0)
BLUE = (46, 120, 248, 255)
WHITE = (252, 252, 252, 255)


def line(draw: ImageDraw.ImageDraw, points, color=WHITE, width: float = 5):
    vertices = [(round(x * SCALE), round(y * SCALE)) for x, y in points]
    draw.line(vertices, fill=color, width=round(width * SCALE), joint="curve")
    radius = width * SCALE / 2
    for x, y in vertices:
        draw.ellipse((round(x - radius), round(y - radius),
                      round(x + radius), round(y + radius)), fill=color)


def face(direction: int, folder: bool, phase: float) -> Image.Image:
    canvas = Image.new("RGBA", (SIZE * SCALE, SIZE * SCALE), CLEAR)
    draw = ImageDraw.Draw(canvas)
    offset = direction * (6 * math.sin(math.pi * phase) ** 2)
    if folder:
        # Tabbed folder outline; no solid body or enclosing card.
        line(draw, [(18, 59), (18, 29), (21, 26), (35, 26),
                    (40, 32), (65, 32), (68, 35), (68, 59),
                    (65, 62), (21, 62), (18, 59)], width=5)
        if abs(offset) > 1:
            line(draw, [(49, 48), (55, 48)], color=BLUE, width=3)
        line(draw, [(44 + offset, 40), (36 + offset, 47),
                    (44 + offset, 54)], width=4.5)
        line(draw, [(36 + offset, 47), (52 + offset, 47)], width=4.5)
    else:
        draw.ellipse((17 * SCALE, 17 * SCALE, 68 * SCALE, 68 * SCALE),
                     outline=WHITE, width=4 * SCALE)
        if abs(offset) > 1:
            line(draw, [(42 - direction * 10, 42),
                        (42 - direction * 5, 42)], color=BLUE, width=3)
        line(draw, [(42 - direction * 8 + offset, 31),
                    (42 + direction * 7 + offset, 42),
                    (42 - direction * 8 + offset, 53)], width=5.5)
    return canvas.resize((SIZE, SIZE), Image.Resampling.LANCZOS)


def generate(name: str, direction: int, folder: bool = False) -> None:
    output = ROOT / name
    output.mkdir(parents=True, exist_ok=True)
    frames = [face(direction, folder, i / (FRAMES - 1)) for i in range(FRAMES)]
    # Keep one shared palette across every frame and reserve index zero for alpha.
    colors = [(0, 0, 0)]
    colors += [(round(252 * i / 32),) * 3 for i in range(1, 33)]
    colors += [tuple(round(channel * i / 32) for channel in BLUE[:3])
               for i in range(1, 33)]
    palette = Image.new("P", (1, 1))
    palette.putpalette([channel for color in colors for channel in color]
                       + [0] * (768 - 3 * len(colors)))
    indexed = []
    for frame in frames:
        alpha = frame.getchannel("A")
        rgb = Image.new("RGB", frame.size)
        rgb.paste(frame, mask=alpha)
        quantized = rgb.quantize(palette=palette, dither=Image.Dither.NONE)
        quantized.paste(0, mask=alpha.point([255] * 128 + [0] * 128))
        indexed.append(quantized)
    indexed[0].save(output / "navigate.gif", save_all=True,
                    append_images=indexed[1:], duration=DURATION,
                    disposal=2, transparency=0, optimize=False)
    with Image.open(output / "navigate.gif") as gif:
        count = getattr(gif, "n_frames", 1)
        assert count == FRAMES, (name, count)
        gif.seek(count - 1)
        gif.convert("RGBA").save(output / "rest-repos.png")


def main() -> None:
    generate("page-previous", -1)
    generate("page-next", 1)
    generate("folder-back", -1, folder=True)


if __name__ == "__main__":
    main()
