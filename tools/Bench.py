"""What a rule brings, measured by taking it away: the same seeds grown with and without it.

    python tools/Bench.py "all rules" "no fibres" fibres=0 "no gravity" pin_gravity_leaf=0
    python tools/Bench.py --seeds 4 --steps 1000 --whole "all rules" "no fibres" fibres=0

A word without `=` names a set of genes; the `gene=value` that follow it are its changes. Every set
grows the same seeds: a lone tip already in the light, or a whole plant with `--whole`. One line per
seed, then the middle value of each column. Never judge on one seed: two plants differ as much by
their seed as by most rules.

Needs `cargo build --release -p geno_plant --example grow`.
"""

import argparse
import os
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from statistics import mean, median

LEAF = 300  # cells: below, a leaf is still a bump (`measure::LEAF`)
SIDE_BY_SIDE = 6
THREADS = "4"
HEAD = r"cells +(\d+) .* in (\d+)\+(\d+) .* bare ([\d.]+) waist ([\d.]+) .* sugar (\d+)"
ORGAN = r" \d+:(\d+)\((\d+)x(\d+)x([\d.]+) on (\d+)x\d+\)"
COLUMNS = ["cells", "sugar", "tips", "bare", "waist", "leaves", "largest", "share", "thickest", "slender", "foot"]


def binary():
    folder = Path(__file__).resolve().parent.parent / "target/release/examples"
    for name in ("grow.exe", "grow"):
        if (folder / name).exists():
            return str(folder / name)
    sys.exit("first: cargo build --release -p geno_plant --example grow")


def grown(command):
    """The columns of one plant, read from the last line that `grow` writes."""
    env = {**os.environ, "RAYON_NUM_THREADS": THREADS}
    done = subprocess.run(command, capture_output=True, text=True, env=env)
    if done.returncode:
        sys.exit(done.stderr or f"stopped: {' '.join(command)}")
    line = [text for text in done.stdout.splitlines() if " cells " in text][-1]
    cells, tips, _, bare, waist, sugar = map(float, re.search(HEAD, line).groups())
    organs = [tuple(map(float, found)) for found in re.findall(ORGAN, line)]
    # A seed is born with its two cotyledons, a lone tip with none.
    leaves = [o for o in organs[0 if "tip" in command else 2 :] if o[0] > LEAF]
    count = len(leaves)
    leaves = leaves or [(0, 0, 1, 0, 0)]
    largest = max(o[0] for o in leaves)
    return [
        cells,
        sugar,
        tips,
        bare,
        waist,
        count,
        largest,
        largest / cells,
        max(o[3] for o in leaves),
        mean(o[1] / o[2] for o in leaves),
        max(o[4] for o in leaves),
    ]


def row(name, values):
    shown = (f"{v:.0f}" if v == int(v) or v >= 100 else f"{v:.2f}" for v in values)
    return name + "".join(f"{text:>10}" for text in shown)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    parser.add_argument("--seeds", type=int, default=8)
    parser.add_argument("--steps", type=int, default=600)
    parser.add_argument("--whole", action="store_true")
    parser.add_argument("words", nargs="+", metavar="LABEL [gene=value ...]")
    args = parser.parse_args()
    sets = []
    for word in args.words:
        if "=" not in word:
            sets.append((word, []))
        elif sets:
            sets[-1][1].append(word)
        else:
            sys.exit(f"{word} comes before any name")
    base = [binary(), *([] if args.whole else ["tip"]), f"steps={args.steps}", f"every={args.steps}"]
    seeds = range(1, args.seeds + 1)
    commands = [[*base, f"seed={seed}", *genes] for _, genes in sets for seed in seeds]
    with ThreadPoolExecutor(SIDE_BY_SIDE) as pool:
        plants = list(pool.map(grown, commands))
    wide = max(len(label) for label, _ in sets) + len(", MIDDLE")
    print(" " * wide + "".join(f"{name:>10}" for name in COLUMNS))
    for k, (label, _) in enumerate(sets):
        own = plants[k * len(seeds) : (k + 1) * len(seeds)]
        for seed, values in zip(seeds, own):
            print(row(f"{label}, seed {seed}".ljust(wide), values))
        print(row(f"{label}, MIDDLE".ljust(wide), [median(column) for column in zip(*own)]))


if __name__ == "__main__":
    main()
