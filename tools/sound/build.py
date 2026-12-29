"""Renders and ships the game's sound.

build.py render [name...]   every piece, bed and effect, or only the named ones, as masters in $SOUND_WORK/render
build.py ship               encodes the masters into assets/sound, with the catalogue web/sound.js reads
"""
import os

os.environ["OMP_NUM_THREADS"] = "1"  # one process per sound instead

import json
import shutil
import sys
import time
from concurrent.futures import ProcessPoolExecutor, as_completed
from pathlib import Path

import numpy as np
import soundfile as sf

import ambience
import effects
import pieces
from dsp import LEAD, SR, WORK, accent, db, encode, limit, loop_file, loudness, punch, save

OUT = Path(__file__).resolve().parents[2] / "assets/sound"
RENDER = WORK / "render"
KINDS = {
    "piece": {f.__name__: f for f in pieces.LOOPS},
    "sting": {f.__name__: f for f in pieces.STINGS},
    "bed": {f.__name__: f for f in ambience.BEDS},
    **{group: {f.__name__: f for f in makers} for group, makers in effects.SPRITES.items()},
}


LAYERS = (-21.0, -23.5)  # LUFS of a fight's two layers: they add up, and blows have to be heard over them


def write_notes(p, layer, track):
    score = [(part, n.beat, n.beats, n.midi, n.vel) for (part, on), notes in p.notes.items() if on == layer for n in notes]
    np.save(RENDER / "music" / f"{track}.notes.npy", np.array(score, dtype=object), allow_pickle=True)


def piece(name):
    p = KINDS["piece"][name]()
    layers = sorted({layer for _, layer in p.buses})
    for layer in layers:
        track = name + ("_more" if layer else "")
        lufs = LAYERS[layer] if len(layers) > 1 else -20.0
        save(p.loop(layer, lufs), f"music/{track}.wav")
        write_notes(p, layer, track)
    # an exploration piece goes on at the phrase where it was left, fights take turns with their entrances
    starts = [round(p.sec(b) - p.sec(0), 2) for b in p.entrances or range(0, p.beats, p.bar * 4)]
    play = {"starts": starts} | ({"fight": True} if p.entrances else {})
    info = {"key": p.key, "bar": p.bar, "beats": p.beats, "bpm": p.bpm, "play": play}
    (RENDER / "music" / f"{name}.json").write_text(json.dumps(info))


def shift(name):
    """Semitones by which the tuned effects move to sit among the notes of a piece."""
    time = np.zeros(12)
    for file in (RENDER / "music").glob(f"{name}*.notes.npy"):
        for _, _, beats, midi, _ in np.load(file, allow_pickle=True):
            time[round(midi) % 12] += beats
    fits = lambda s: sum(time[(p + s) % 12] - 0.5 * (time[(p + s + 1) % 12] + time[(p + s - 1) % 12]) for p in effects.TUNED_NOTES)
    return max(range(-5, 6), key=lambda s: fits(s) - 0.05 * abs(s) * time.sum())


def sting(name):
    p, lufs, tail = KINDS["sting"][name]()
    save(p.once(lufs, tail), f"music/{name}.wav")
    write_notes(p, 0, name)


def bed(name):
    x, lufs = KINDS["bed"][name]()
    save(limit(x * db(lufs - loudness(x)), -3), f"ambience/{name}.wav")


def effect(group, name):
    for old in (RENDER / "effects" / group).glob(f"{name}.*.wav"):
        old.unlink()
    for i, take in enumerate(KINDS[group][name]()):
        save(take, f"effects/{group}/{name}.{i}.wav")


def one(kind, name):
    start = time.time()
    if kind in ("piece", "sting", "bed"):
        globals()[kind](name)
    else:
        effect(kind, name)
    return f"{kind:6s} {name:14s} {time.time() - start:5.1f} s"


def render(*names):
    jobs = [(kind, name) for kind, makers in KINDS.items() for name in makers if not names or name in names]
    unknown = set(names) - {name for _, name in jobs}
    assert not unknown, f"nothing is called {unknown}"
    with ProcessPoolExecutor(int(os.environ.get("JOBS", 4))) as pool:
        for done in as_completed([pool.submit(one, *job) for job in jobs]):
            print(done.result(), flush=True)


MUSIC = {"rate": 32000, "kbps": 64}  # everything these pieces have to say lies below 15 kHz
BED = {"rate": 32000, "kbps": 48}
NOISY = {"rate": 32000, "kbps": 64}  # for what hisses all the time: at the others' rate nothing is left of it above 7 kHz
SPRITE = {"rate": 32000, "kbps": 56}  # in mono
MARK = 0.1  # seconds into a sprite where a single click tells the player how far the decoder has shifted it
STORED = -24  # LUFS of a bed's file: loud enough for the codec to spend its bits well


def ship():
    read = lambda name: sf.read(RENDER / f"{name}.wav")[0]
    seconds = lambda x: round(len(x) / SR, 4)
    names = lambda makers: [f.__name__ for f in makers]
    book = {"lead": LEAD, "mark": MARK, "music": {}, "stings": {}, "beds": {}, "sprites": {}, "tuned": names(effects.TUNED), "heavy": names(effects.HEAVY)}
    shutil.rmtree(OUT, ignore_errors=True)
    for name in KINDS["piece"]:
        for track in (name, name + "_more"):
            if (RENDER / f"music/{track}.wav").exists():
                x = read(f"music/{track}")
                encode(loop_file(x), OUT / f"music/{track}.mp3", **MUSIC)
                book["music"][track] = {"length": seconds(x)}
        book["music"][name] |= json.loads((RENDER / f"music/{name}.json").read_text())["play"] | {"shift": shift(name)}
    up = float(db(LAYERS[0] - LAYERS[1]))
    for name, of in pieces.TURNED.items():
        book["music"][name] = book["music"][of] | {"layers": [of + "_more", of], "gains": [round(up, 3), round(1 / up, 3)]}
    for name in KINDS["sting"]:
        x = read(f"music/{name}")
        encode(x, OUT / f"music/{name}.mp3", **MUSIC)
        book["stings"][name] = {"length": seconds(x), "shift": shift(name)}
    for name in KINDS["bed"]:
        x = read(f"ambience/{name}")
        up = STORED - loudness(x)
        encode(loop_file(limit(x * db(up), -2)), OUT / f"ambience/{name}.mp3", **(NOISY if name in ("rain", "storm", "wind") else BED))
        book["beds"][name] = {"length": seconds(x), "gain": round(float(db(-up)), 4)}
    gap = np.zeros(int(0.06 * SR))
    for group, makers in effects.SPRITES.items():
        click = np.zeros(int(0.3 * SR))
        click[int(MARK * SR)] = 0.9
        tape, at, takes = [click], len(click), {}
        for make, loud in makers.items():
            for file in sorted((RENDER / "effects" / group).glob(f"{make.__name__}.*.wav")):
                x = sf.read(file)[0]
                x = x.mean(1) if x.ndim == 2 else x
                takes.setdefault(make.__name__, []).append([round(at / SR, 4), seconds(x), accent(x), round(float(db(loud - punch(x))), 3)])
                tape += [x, gap]
                at += len(x) + len(gap)
        encode(np.concatenate(tape), OUT / f"effects/{group}.mp3", **SPRITE)
        book["sprites"][group] = takes
    (OUT / "sound.json").write_text(json.dumps(book, separators=(",", ":")) + "\n")
    sizes = {d: sum(p.stat().st_size for p in (OUT / d).glob("*.mp3")) / 1e6 for d in ("music", "ambience", "effects")}
    print("  ".join(f"{d} {mb:.2f} MB" for d, mb in sizes.items()), f" total {sum(sizes.values()):.2f} MB")


if __name__ == "__main__":
    globals()[sys.argv[1]](*sys.argv[2:])
