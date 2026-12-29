"""Pictures of sound: view.py sheet|grid OUT.png FILE..."""
import sys

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt
import numpy as np
import soundfile as sf
from scipy import signal


def draw(ax, x, sr, title, top=12000, log=True):
    m = x.mean(1) if x.ndim == 2 else x
    f, t, s = signal.stft(m, sr, nperseg=4096, noverlap=4096 - max(256, len(m) // 1600))
    s = 20 * np.log10(np.abs(s) + 1e-7)
    ax.pcolormesh(t, f[1:], s[1:], vmin=s.max() - 80, vmax=s.max(), cmap="magma", shading="auto", rasterized=True)
    ax.set_yscale("log" if log else "linear")
    ax.set_ylim(60, top)
    ax.set_title(title, fontsize=8, loc="left", pad=2)
    ax.tick_params(labelsize=6)


def sheet(files, out, span=None):
    fig, axes = plt.subplots(len(files), 1, figsize=(16, 2.1 * len(files)), squeeze=False)
    for ax, f in zip(axes[:, 0], files):
        x, sr = sf.read(f)
        if span:
            x = x[int(span[0] * sr) : int(span[1] * sr)]
        draw(ax, x, sr, f"{f.rsplit('/', 1)[-1]}  {len(x) / sr:.1f}s")
    fig.tight_layout(pad=0.3)
    fig.savefig(out, dpi=80)
    plt.close(fig)


def grid(files, out, cols=6):
    """Many short sounds: waveform over spectrogram, all on one time scale."""
    rows = -(-len(files) // cols)
    fig, axes = plt.subplots(rows * 2, cols, figsize=(3.1 * cols, 2.5 * rows), squeeze=False, gridspec_kw={"height_ratios": [1, 2.2] * rows})
    for ax in axes.flat:
        ax.axis("off")
    for i, f in enumerate(files):
        x, sr = sf.read(f)
        m = x.mean(1) if x.ndim == 2 else x
        a, b = axes[i // cols * 2, i % cols], axes[i // cols * 2 + 1, i % cols]
        a.plot(np.arange(len(m)) / sr, m, lw=0.4)
        a.set_ylim(-1, 1)
        a.set_title(f"{f.rsplit('/', 1)[-1][:-4]} {len(m) / sr:.2f}s", fontsize=7, pad=1)
        fr, t, s = signal.stft(m, sr, nperseg=1024, noverlap=900)
        s = 20 * np.log10(np.abs(s) + 1e-7)
        b.pcolormesh(t, fr[1:], s[1:], vmin=s.max() - 70, vmax=s.max(), cmap="magma", shading="auto", rasterized=True)
        b.set_yscale("log")
        b.set_ylim(50, 16000)
        for z in (a, b):
            z.set_xlim(0, len(m) / sr)
    fig.tight_layout(pad=0.2, h_pad=0.1, w_pad=0.2)
    fig.savefig(out, dpi=75)
    plt.close(fig)


if __name__ == "__main__":
    (grid if sys.argv[1] == "grid" else sheet)(sys.argv[3:], sys.argv[2])
