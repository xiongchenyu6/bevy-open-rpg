"""Measures what was rendered: check.py rolls OUT.png NAME... | balance [NAME...] | seams | ranges | clashes | effects | beds | shipped."""
import json
import re
import subprocess
import sys
from pathlib import Path

import numpy as np
import soundfile as sf
from scipy import signal

from dsp import SR, WORK, accent, loudness, punch, weigh

ROOT = WORK / "render/music"
BLEND = 0.03  # as in web/sound.js
# what the real instruments reach (MIDI)
RANGE = {
    "guqin": (36, 98), "zheng": (38, 86), "pipa": (45, 88), "xiao": (60, 91), "dizi": (66, 98), "erhu": (62, 93), "xun": (55, 76),
    "tribal": (60, 88), "cellos": (36, 76), "violas": (48, 88), "violins": (55, 100), "basses": (28, 60), "horns": (34, 77), "trombones": (34, 70),
    "harp": (24, 103), "bass_pluck": (28, 62), "glass": (64, 100), "vibes": (53, 90), "cello_short": (36, 72), "cellos_trem": (36, 76),
}  # fmt: skip
MELODY = ("xiao", "dizi", "erhu", "tribal", "xun", "violins")


def notes(name):
    return [(p, float(b), float(d), float(m), float(v)) for p, b, d, m, v in np.load(ROOT / f"{name}.notes.npy", allow_pickle=True)]


def names():
    return sorted(p.stem for p in ROOT.glob("*.json"))


def rolls(out, *which):
    import matplotlib

    matplotlib.use("Agg")
    import matplotlib.pyplot as plt

    which = which or names()
    fig, axes = plt.subplots(len(which), 1, figsize=(20, 3.6 * len(which)), squeeze=False)
    for ax, n in zip(axes[:, 0], which):
        info = json.loads((ROOT / f"{n.split('+')[0]}.json").read_text())
        rows = [r for r in notes(n)]
        parts = list(dict.fromkeys(r[0] for r in rows if r[3] != 36 or r[0] in RANGE))
        for i, part in enumerate(parts):
            for _, b, d, m, v in [r for r in rows if r[0] == part]:
                ax.barh(m, d * 0.95, left=b, height=0.8, color=plt.cm.tab20(i % 20), alpha=min(1, 0.3 + v * 0.7))
            ax.plot([], [], color=plt.cm.tab20(i % 20), lw=5, label=part)
        ax.set_xticks(np.arange(0, info["beats"] + 1, info["bar"]))
        ax.tick_params(labelsize=6)
        ax.grid(axis="x", alpha=0.3)
        ax.set_xlim(0, info["beats"])
        ax.set_title(n, fontsize=9, loc="left", pad=2)
        ax.legend(fontsize=6, ncol=10, loc="lower right")
    fig.tight_layout(pad=0.4)
    fig.savefig(out, dpi=70)


def ranges():
    for n in names():
        for part in {r[0] for r in notes(n)} & set(RANGE):
            ms = [r[3] for r in notes(n) if r[0] == part]
            lo, hi = RANGE[part]
            flag = "" if lo <= min(ms) and max(ms) <= hi else "   <-- outside"
            if flag:
                print(f"{n:10s} {part:12s} {min(ms):.0f}-{max(ms):.0f} of {lo}-{hi}{flag}")


def clashes():
    """Long semitones between sustained parts, and melody notes that rub against the bass."""
    for n in names():
        rows = [r for r in notes(n) if r[0] in RANGE and r[2] >= 1]
        hits = []
        for i, a in enumerate(rows):
            for b in rows[i + 1 :]:
                over = min(a[1] + a[2], b[1] + b[2]) - max(a[1], b[1])
                gap = abs(a[3] - b[3])
                if over >= 1 and gap % 12 in (1, 11) and gap < 26 and a[0] != b[0]:
                    hits.append(f"beat {max(a[1], b[1]):.0f} {a[0]}/{b[0]} {a[3]:.0f}-{b[3]:.0f} for {over:.1f}")
        print(n, len(hits), "; ".join(hits[:12]))


def balance(*which):
    """How loud each part is while it plays, against all that plays with it. A second layer is held against both."""
    import pieces

    k = SR // 10
    power = lambda x: (weigh(x) ** 2).sum(1)[: len(x) // k * k].reshape(-1, k).mean(1)
    for make in pieces.LOOPS + pieces.STINGS:
        if which and make.__name__ not in which:
            continue
        p, *_ = made if isinstance(made := make(), tuple) else (made,)
        parts = {}
        for (name, layer), bus in p.buses.items():
            part = (layer, name.split("|")[0])
            parts[part] = parts.get(part, 0) + bus
        for (layer, part), bus in sorted(parts.items(), key=lambda x: x[0]):
            own, rest = power(bus), power(sum(b for (on, name), b in parts.items() if on <= layer and (on, name) != (layer, part)))
            on = own > 0.1 * np.percentile(own, 98)
            print(f"{make.__name__:8s} {'more ' if layer else '     '}{part:12s} {10 * np.log10(own[on].mean() / rest[on].mean()):+6.1f} dB   {on.mean() * 100:3.0f} % of the time")


def seams():
    for f in sorted(ROOT.glob("*.wav")):
        x, _ = sf.read(f)
        y = np.concatenate([x[-SR:], x[:SR]])
        rms = lambda z: 20 * np.log10(np.sqrt((z**2).mean()) + 1e-9)
        k = SR // 5
        step = np.abs(np.diff(y, axis=0)).max(1)
        print(f"{f.stem:14s} {len(x) / SR:7.2f}s {loudness(x):6.1f} LUFS  peak {20 * np.log10(np.abs(x).max()):5.1f}  join: level {rms(y[SR - k : SR]):.1f} -> {rms(y[SR : SR + k]):.1f} dB, step {step[SR - 1]:.4f} (usual max {np.percentile(step, 99.5):.4f})")


BANDS = ((0, 150), (150, 600), (600, 2500), (2500, 23000))
SHARES = "share of energy below 150 / 150-600 / 600-2.5k / above 2.5 kHz"


def shares(m):
    f, p = signal.welch(m, SR, nperseg=min(4096, len(m)))
    return " ".join(f"{p[(f >= a) & (f < b)].sum() / p.sum() * 100:3.0f}" for a, b in BANDS)


def effects():
    """How loud each effect is at its loudest 100 ms, where its accent falls, and where its energy lies."""
    print(f"{'':28s} {'sec':>5s} {'accent':>6s} {'LUFS':>6s} {'peak':>5s}   {SHARES}")
    for f in sorted((WORK / "render/effects").glob("*/*.wav")):
        x, _ = sf.read(f)
        m = x.mean(1) if x.ndim == 2 else x
        print(f"{f.parent.name + '/' + f.stem:28s} {len(m) / SR:5.2f} {accent(m):6.3f} {punch(m):6.1f} {20 * np.log10(np.abs(m).max()):5.1f}   {shares(m)}")


def beds():
    """Balance of each bed, and how much it moves: the spread of its loudness over half seconds."""
    print(f"{'':10s} {'LUFS':>6s} {'peak':>5s} {'moves':>6s}   {SHARES}")
    for f in sorted((WORK / "render/ambience").glob("*.wav")):
        x, _ = sf.read(f)
        k = SR // 2
        parts = [loudness(x[i : i + k]) for i in range(0, len(x) - k + 1, k)]
        print(f"{f.stem:10s} {loudness(x):6.1f} {20 * np.log10(np.abs(x).max()):5.1f} {np.percentile(parts, 95) - np.percentile(parts, 5):5.1f}dB   {shares(x.mean(1))}")


def shipped():
    """The encoded files as a browser plays them: ffmpeg's loudness and true peak, and how well a loop's two ends meet."""
    root = Path(__file__).resolve().parents[2] / "assets/sound"
    book = json.loads((root / "sound.json").read_text())
    loops = {**{f"music/{k}": v for k, v in book["music"].items()}, **{f"ambience/{k}": v for k, v in book["beds"].items()}}
    for f in sorted(root.glob("*/*.mp3")):
        log = subprocess.run(["ffmpeg", "-hide_banner", "-nostats", "-i", str(f), "-af", "ebur128=peak=true", "-f", "null", "-"], capture_output=True, text=True).stderr
        loud, top = re.findall(r"I:\s+(-?[\d.]+|-inf) LUFS", log)[-1], re.findall(r"Peak:\s+(-?[\d.]+|-inf) dBFS", log)[-1]
        name, line = f"{f.parent.name}/{f.stem}", ""
        if name in loops:
            raw = subprocess.run(["ffmpeg", "-loglevel", "error", "-i", str(f), "-f", "f32le", "-ac", "2", "-ar", str(SR), "-"], capture_output=True, check=True).stdout
            x = np.frombuffer(raw, np.float32).reshape(-1, 2).astype(float)
            a, n, k = int(book["lead"] / 2 * SR), round(loops[name]["length"] * SR), int(0.05 * SR)
            before, after = x[a + n - k : a + n + k], x[a - k : a + k]  # the same moment, read at the end and at the start
            error = 10 * np.log10(((before - after) ** 2).mean() / ((after**2).mean() + 1e-12) + 1e-9)
            b = int(BLEND * SR)
            before[k - b : k] += (after[k - b : k] - before[k - b : k]) * (np.arange(b) / b)[:, None]
            step = np.abs(np.diff(np.concatenate([before[:k], after[k:]]), axis=0)).max(1)
            line = f"   ends differ by {error:5.1f} dB, step at the join {step[k - 1]:.4f} (largest nearby {np.delete(step, k - 1).max():.4f})"
        print(f"{name:20s} {f.stat().st_size / 1000:6.0f} kB {float(loud):6.1f} LUFS  true peak {float(top):5.1f}{line}")


if __name__ == "__main__":
    globals()[sys.argv[1]](*sys.argv[2:])
