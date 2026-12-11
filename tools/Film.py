"""Boards and GIFs from the pictures of `geno_view --film`, to judge plants side by side.

    python tools/Film.py gif out.gif LABEL=DIR [LABEL=DIR ...] [--fps 8] [--scale 1]
        one GIF: the films of DIR (numbered PNGs) side by side, each under its LABEL
    python tools/Film.py board out.png --cols A B C --row LABEL PNG PNG PNG [--row ...]
        one picture: rows of pictures, each row named, each column headed

Needs Pillow. Pictures of one call are expected to be the same size.
"""

import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

INK = (40, 40, 40)
PAPER = (250, 248, 242)
BAND = 34


def font(size):
    for name in ("segoeui.ttf", "arial.ttf", "DejaVuSans.ttf"):
        try:
            return ImageFont.truetype(name, size)
        except OSError:
            continue
    return ImageFont.load_default()


def labelled(images, labels):
    """The images side by side, each with its label above it."""
    w, h = images[0].size
    out = Image.new("RGB", (w * len(images), h + BAND), PAPER)
    draw = ImageDraw.Draw(out)
    f = font(20)
    for k, (im, label) in enumerate(zip(images, labels)):
        out.paste(im.convert("RGB"), (k * w, BAND))
        draw.text((k * w + 10, 6), label, fill=INK, font=f)
    return out


def gif(out, pairs, fps, scale):
    films = []
    for pair in pairs:
        label, _, folder = pair.partition("=")
        frames = sorted(Path(folder).glob("*.png"))
        if not frames:
            sys.exit(f"no picture in {folder}")
        films.append((label, frames))
    count = min(len(frames) for _, frames in films)
    pictures = [
        labelled([Image.open(frames[i]) for _, frames in films], [label for label, _ in films])
        for i in range(count)
    ]
    if scale != 1:
        pictures = [
            p.resize((round(p.width * scale), round(p.height * scale)), Image.LANCZOS)
            for p in pictures
        ]
    # Hold the last picture a while, so the end can be judged.
    durations = [1000 // fps] * (count - 1) + [2500]
    pictures[0].save(out, save_all=True, append_images=pictures[1:], duration=durations, loop=0)
    print(f"{out}: {count} pictures, {len(films)} films")


def board(out, cols, rows):
    first = Image.open(rows[0][1][0])
    w, h = first.size
    side = 190
    sheet = Image.new("RGB", (side + w * len(cols), BAND + h * len(rows)), PAPER)
    draw = ImageDraw.Draw(sheet)
    f = font(20)
    for c, name in enumerate(cols):
        draw.text((side + c * w + 10, 6), name, fill=INK, font=f)
    for r, (name, pictures) in enumerate(rows):
        y = BAND + r * h
        draw.multiline_text((10, y + h // 2 - 20), name.replace(", ", ",\n"), fill=INK, font=f)
        for c, picture in enumerate(pictures):
            sheet.paste(Image.open(picture).convert("RGB"), (side + c * w, y))
    sheet.save(out)
    print(f"{out}: {len(rows)} rows, {len(cols)} columns")


def main(args):
    if len(args) >= 3 and args[0] == "gif":
        fps, scale = 8, 1.0
        if "--fps" in args:
            k = args.index("--fps")
            fps = int(args[k + 1])
            args = args[:k] + args[k + 2 :]
        if "--scale" in args:
            k = args.index("--scale")
            scale = float(args[k + 1])
            args = args[:k] + args[k + 2 :]
        gif(args[1], args[2:], fps, scale)
    elif len(args) >= 3 and args[0] == "board":
        out, rest = args[1], args[2:]
        cols, rows = [], []
        k = 0
        while k < len(rest):
            if rest[k] == "--cols":
                k += 1
                while k < len(rest) and not rest[k].startswith("--"):
                    cols.append(rest[k])
                    k += 1
            elif rest[k] == "--row":
                name, pictures = rest[k + 1], []
                k += 2
                while k < len(rest) and not rest[k].startswith("--"):
                    pictures.append(rest[k])
                    k += 1
                rows.append((name, pictures))
            else:
                sys.exit(f"unknown argument {rest[k]}")
        board(out, cols, rows)
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main(sys.argv[1:])
