"""What feet meet in every place: writes src/game/sound/ground.txt. Run it again when a place has been rebuilt.

surfaces.py RAWDIR...   the raw Blender passes of tools/world, one directory per place

A line holds the place, its columns, the corner of its first cell in metres, and runs of half-metre cells row by
row: s stone, w wood, g grass or earth, p puddle. Cells nobody walks on repeat their neighbour.
"""
import json
import re
import sys
from itertools import groupby
from pathlib import Path

import numpy as np
from scipy import ndimage

OUT = Path(__file__).resolve().parents[2] / "src/game/sound/ground.txt"
CELL = 0.5
KINDS = "swgp"
# objects of tools/world by name; what is not listed is stone
WOOD = r"plank_bridge|deck|deck_planks|(plank_bridge|pier|elite|landing|road|walkway)_deck|walkway_floor|rest_stage"
SOFT = r"land|hill|mire|mound|.*lawn.*|.*garden.*|bed_.*|plum_bed|bog_ground|hillside|yard_ground|west_yard|isle\d*|mainland|islet|spit|bank|trail|dry_grass|turf\d*|drift|.*shoal|verge|shoulder|summit_ground"
PUDDLE = r"water_.*"
THIN = r"decal|seal|damp|moss.*|stele_moss|gap|stones"  # lies on something else, which decides
ALSO_SOFT = {"ferry": r"north|south|way", "reed_ferry": r"east|near", "plague_village": r"road_edge|ruts|ditch|char"}
ROCK = {"moon_cave", "moon_stair"}  # their natural floor is a cave's


def kind(place, name):
    if re.fullmatch(THIN, name):
        return -1
    if re.fullmatch(PUDDLE, name):
        return 3
    if re.fullmatch(WOOD, name):
        return 1
    soft = re.fullmatch(SOFT, name) and place not in ROCK
    return 2 if soft or re.fullmatch(ALSO_SOFT.get(place, "$"), name) else 0


def read(raw):
    meta, data, walk = json.loads((raw / "place.json").read_text()), np.load(raw / "data.npz"), np.load(raw / "walk.npz")
    kinds = np.full(max(map(int, meta["objects"])) + 2, -1)
    for number, (name, floor, *_) in meta["objects"].items():
        if floor:
            kinds[int(number)] = kind(raw.name, name.split(".")[0])
    ids, fine, origin = data["ids"], float(walk["cell"]), walk["origin"]
    rows, columns = np.nonzero(walk["walk"])
    # the pixel at which each cell of the walk grid was painted, as in tools/world/export.py
    dx, dy = origin[0] + (columns + 0.5) * fine - meta["centre"][0], origin[1] + (rows + 0.5) * fine - meta["centre"][1]
    dz, tilt = walk["height"][rows, columns] - meta["centre"][2], meta["elevation"]
    u = (dx + dy) * 0.7071 / meta["size"][0] + 0.5
    v = 0.5 - ((dy - dx) * 0.7071 * np.sin(tilt) + dz * np.cos(tilt)) / meta["size"][1]
    h, w = ids.shape
    x, y = (u * w).astype(int), (v * h).astype(int)
    seen = (x >= 0) & (x < w) & (y >= 0) & (y < h)
    step = round(CELL / fine)
    r, c = rows // step, columns // step
    top, left = r.min(), c.min()
    votes = np.zeros((r.max() - top + 1, c.max() - left + 1, len(KINDS)))
    k = np.full(len(rows), -1)
    k[seen] = kinds[ids[y[seen], x[seen]]]
    np.add.at(votes, (r[k >= 0] - top, c[k >= 0] - left, k[k >= 0]), 1)
    known = votes.sum(2) > 0
    nearest = ndimage.distance_transform_edt(~known, return_distances=False, return_indices=True)
    grid = votes.argmax(2)[tuple(nearest)]
    walked = np.zeros(known.shape, bool)
    walked[r - top, c - left] = True
    return grid, walked, origin[0] + left * CELL, origin[1] + top * CELL


def line(raw):
    grid, walked, x, y = read(raw)
    cells, last = [], int(np.bincount(grid[walked]).argmax())
    for value, on in zip(grid.ravel(), walked.ravel()):
        last = int(value) if on else last
        cells.append(last)
    runs = "".join(f"{KINDS[k]}{len(list(run))}" for k, run in groupby(cells))
    share = np.bincount(grid[walked], minlength=len(KINDS)) / walked.sum()
    print(f"{raw.name:16s} {walked.sum() / 4:5.0f} m2  " + "  ".join(f"{n} {100 * s:3.0f}%" for n, s in zip(("stone", "wood", "soft", "puddle"), share)) + f"  {len(runs)} bytes")
    return f"{raw.name} {grid.shape[1]} {x:g} {y:g} {runs}\n"


if __name__ == "__main__":
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("".join(line(Path(raw)) for raw in sorted(sys.argv[1:])))
