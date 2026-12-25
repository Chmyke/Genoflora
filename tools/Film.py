"""Films of several seeds, then boards and GIFs from them, to judge plants side by side.

    python tools/Film.py seeds DIR [--seeds 4] [--side 4] [views=side,top,tip,cut] [gene=value ...]
        films seeds 1 to 4 of the plant, `side` of them at a time, each into DIR/<seed>

    python tools/Film.py gif out.gif LABEL=FILM [LABEL=FILM ...] [--fps 12] [--scale 0.6] [--every 3]
                             [--from 0] [--count 0]
        one GIF: the films (a .mp4, or a folder of numbered PNGs) side by side, each under its LABEL,
        one picture out of `every`, starting at picture `from`, `count` of them at most
    python tools/Film.py strip out.png FILM [--from 0] [--every 1] [--count 12] [--scale 0.5]
        pictures of one film that follow each other, in rows of six: where a jump or a tremble shows
    python tools/Film.py board out.png --cols A B C --row LABEL PNG PNG PNG [--row ...]
        one picture: rows of pictures, each row named, each column headed

Needs Pillow and ffmpeg. Pictures of one call are expected to be the same size.
"""

import os
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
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


def frames(film, first=0, every=1, count=0):
    """The pictures of a film, one out of `every` from picture `first` on."""
    path = Path(film)
    if path.is_dir():
        files = sorted(path.glob("*.png"))[first::every]
        pictures = [Image.open(f).convert("RGB") for f in (files[:count] if count else files)]
    else:
        asked = ["ffprobe", "-v", "error", "-select_streams", "v", "-show_entries", "stream=width,height"]
        size = subprocess.run([*asked, "-of", "csv=p=0", path], capture_output=True, text=True, check=True)
        w, h = map(int, size.stdout.strip().split(","))
        pick = f"select=gte(n\\,{first})*not(mod(n-{first}\\,{every}))"
        limit = ["-frames:v", str(count)] if count else []
        command = ["ffmpeg", "-v", "error", "-i", path, "-vf", pick, "-vsync", "0", *limit]
        raw = subprocess.run([*command, "-f", "rawvideo", "-pix_fmt", "rgb24", "-"], capture_output=True, check=True)
        one = w * h * 3
        pictures = [
            Image.frombytes("RGB", (w, h), raw.stdout[k : k + one]) for k in range(0, len(raw.stdout), one)
        ]
    if not pictures:
        sys.exit(f"no picture in {film}")
    return pictures


def scaled(picture, scale):
    size = (round(picture.width * scale), round(picture.height * scale))
    return picture if scale == 1 else picture.resize(size, Image.LANCZOS)


def gif(out, pairs, fps, scale, every, first, count):
    labels, _, paths = zip(*(pair.partition("=") for pair in pairs))
    films = [[scaled(p, scale) for p in frames(path, first, every, count)] for path in paths]
    pictures = [labelled(list(row), labels) for row in zip(*films)]
    # Hold the last picture a while, so the end can be judged.
    durations = [1000 // fps] * (len(pictures) - 1) + [2500]
    pictures[0].save(out, save_all=True, append_images=pictures[1:], duration=durations, loop=0)
    print(f"{out}: {len(pictures)} pictures, {len(films)} films")


def strip(out, film, scale, every, first, count):
    pictures = [scaled(p, scale) for p in frames(film, first, every, count)]
    w, h = pictures[0].size
    across = min(6, len(pictures))
    sheet = Image.new("RGB", (w * across, h * ((len(pictures) + across - 1) // across)), PAPER)
    for k, picture in enumerate(pictures):
        sheet.paste(picture, (k % across * w, k // across * h))
    sheet.save(out)
    print(f"{out}: {len(pictures)} pictures")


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


def seeds(folder, count, side, words):
    program = Path(__file__).resolve().parent.parent / "target/release/geno_view.exe"
    env = {**os.environ, "RAYON_NUM_THREADS": str(max(4, 24 // side))}
    if not any(word.startswith("views=") for word in words):
        words = ["views=side,top,tip,cut", *words]

    def film(seed):
        command = [str(program), "--film", f"{folder}/{seed}", f"seed={seed}", *words]
        done = subprocess.run(command, capture_output=True, text=True, env=env)
        return done.stdout.strip() if done.returncode == 0 else f"seed {seed} failed: {done.stderr}"

    with ThreadPoolExecutor(side) as pool:
        for told in pool.map(film, range(1, count + 1)):
            print(told, flush=True)


def option(args, name, default):
    """Takes `--name value` out of the arguments."""
    if f"--{name}" not in args:
        return default
    k = args.index(f"--{name}")
    value = type(default)(args[k + 1])
    del args[k : k + 2]
    return value


def main(args):
    if len(args) >= 2 and args[0] == "seeds":
        count, side = option(args, "seeds", 4), option(args, "side", 4)
        seeds(args[1], count, side, args[2:])
    elif len(args) >= 3 and args[0] == "gif":
        fps, scale = option(args, "fps", 12), option(args, "scale", 0.6)
        every, first, count = option(args, "every", 3), option(args, "from", 0), option(args, "count", 0)
        gif(args[1], args[2:], fps, scale, every, first, count)
    elif len(args) >= 3 and args[0] == "strip":
        scale, every = option(args, "scale", 0.5), option(args, "every", 1)
        first, count = option(args, "from", 0), option(args, "count", 12)
        strip(args[1], args[2], scale, every, first, count)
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
