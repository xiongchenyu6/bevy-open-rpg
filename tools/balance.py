#!/usr/bin/env python3
"""balance.py <folder>   print the tables of scripts/balance.sh: how often each way to play wins, how long it takes, what HP is left"""
import csv, sys
from collections import defaultdict
from pathlib import Path

folder = Path(sys.argv[1])


def read(name): return list(csv.DictReader((folder / name).open()))


def table(title, rows, line, column):
    cells, lines, columns = defaultdict(list), {}, {}
    for row in rows: cells[line(row), row[column]].append(row); lines[line(row)] = columns[row[column]] = None
    print(f"\n{title}\n{'':<12}" + "".join(f"{c:>26}" for c in columns))
    for l in lines:
        text = ""
        for c in columns:
            v = cells[l, c]; mean = lambda key: sum(float(r[key]) for r in v) / len(v)
            text += f"{100 * sum(r['won'] == 'true' for r in v) / len(v):>13.0f}% {mean('rounds'):4.1f}r {mean('hp'):4.0f}hp" if v else " " * 26
        print(f"{l}\t{text}")


name = lambda key: lambda r: f"{r['chapter']} {r[key]}"
table("Every enemy by way of fighting", read("foes.csv"), name("enemy"), "policy")
table("Bosses by the vows taken on the way", read("vows.csv"), name("boss"), "build")
table("Bosses after a side story", read("gifts.csv"), name("boss"), "route")
for file, title in ("journeys.csv", "Whole journeys without story rewards"), ("story-journeys.csv", "Whole journeys with story rewards"):
    rows = read(file); seeds = len({r["seed"] for r in rows}); bosses = [r for r in rows if r["encounter"] == "4" and r["won"] == "true"]
    print(f"\n{title}: how many of {seeds} get past each boss")
    for player in dict.fromkeys(r["player"] for r in rows):
        print(f"{player:<22}" + "".join(f"{sum(r['player'] == player and r['chapter'] == str(c) for r in bosses):>5}" for c in range(1, 8)))
