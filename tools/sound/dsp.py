"""Signal building blocks: noise, filters, envelopes, reverb, dynamics, loops, encoding."""
import functools
import os
import subprocess
from pathlib import Path

import numba
import numpy as np
import soundfile as sf
from scipy import fft, signal

SR = 44100
WORK = Path(os.environ.get("SOUND_WORK", Path.home() / ".cache/games-art/rpg/sound"))
SRC = WORK / "src"
rng = np.random.default_rng


def db(x):
    return 10 ** (x / 20)


def hz(midi):
    return 440.0 * 2 ** ((np.asarray(midi, float) - 69) / 12)


def secs(n):
    return np.arange(int(n * SR)) / SR


# --- sources -----------------------------------------------------------------


@functools.lru_cache(maxsize=512)
def load(path, mono=True, trim=True):
    """A recording at SR, starting just before its attack. `path` is below the source directory."""
    try:
        x, sr = sf.read(SRC / path, always_2d=True)
    except sf.LibsndfileError:  # Opus and other codecs that only ffmpeg knows
        cmd = ["ffmpeg", "-loglevel", "error", "-i", str(SRC / path), "-f", "f32le", "-ar", str(SR), "-ac", "2", "-"]
        x, sr = np.frombuffer(subprocess.run(cmd, capture_output=True, check=True).stdout, np.float32).reshape(-1, 2).astype(float), SR
    if sr != SR:
        g = np.gcd(sr, SR)
        x = signal.resample_poly(x, SR // g, sr // g, axis=0)
    if trim:
        m = np.abs(x).max(1)
        start = max(0, int(np.argmax(m > m.max() * 0.02)) - 60)
        x = x[start:]
        k = min(60, len(x))
        x[:k] *= np.linspace(0, 1, k)[:, None]
    return x.mean(1) if mono else (x if x.shape[1] == 2 else np.repeat(x, 2, 1))


def noise(n, seed, slope=0.0):
    """Gaussian noise whose spectrum falls by `slope` dB per octave."""
    n = int(n)
    m = fft.next_fast_len(max(n, 16))
    f = np.fft.rfft(rng(seed).standard_normal(m))
    k = np.maximum(np.fft.rfftfreq(m, 1 / SR), 20.0) / 1000.0
    f *= k ** (slope / 6.02)
    f[0] = 0
    x = np.fft.irfft(f, m)[:n]
    return x / (np.std(x) + 1e-12)


def wander(n, rate, seed, lo=0.0, hi=1.0):
    """Smooth random curve between lo and hi that changes about `rate` times a second."""
    n = int(n)
    k = max(4, int(n / SR * rate) + 4)
    pts = rng(seed).uniform(0, 1, k)
    from scipy.interpolate import PchipInterpolator

    return lo + (hi - lo) * PchipInterpolator(np.linspace(0, n, k), pts)(np.arange(n))


# --- filters -----------------------------------------------------------------


def lp(x, f, order=2):
    return signal.sosfilt(signal.butter(order, min(f, SR * 0.49), "low", fs=SR, output="sos"), x, axis=0)


def hp(x, f, order=2):
    return signal.sosfilt(signal.butter(order, f, "high", fs=SR, output="sos"), x, axis=0)


def bp(x, lo, hi, order=2):
    return hp(lp(x, hi, order), lo, order)


def peak(x, f, gain_db, q=1.0):
    """Bell equaliser."""
    a, w = db(gain_db / 2), 2 * np.pi * f / SR
    al = np.sin(w) / (2 * q)
    b = [1 + al * a, -2 * np.cos(w), 1 - al * a]
    d = [1 + al / a, -2 * np.cos(w), 1 - al / a]
    return signal.lfilter(np.array(b) / d[0], np.array(d) / d[0], x, axis=0)


def shelf(x, f, gain_db, high=True):
    a, w = db(gain_db / 2), 2 * np.pi * f / SR
    c, s = np.cos(w), np.sin(w) / np.sqrt(2) * 2 * np.sqrt(a)
    g = 1 if high else -1
    b = [a * ((a + 1) + g * (a - 1) * c + s), -g * 2 * a * ((a - 1) + g * (a + 1) * c), a * ((a + 1) + g * (a - 1) * c - s)]
    d = [(a + 1) - g * (a - 1) * c + s, g * 2 * ((a - 1) - g * (a + 1) * c), (a + 1) - g * (a - 1) * c - s]
    return signal.lfilter(np.array(b) / d[0], np.array(d) / d[0], x, axis=0)


@numba.njit(cache=True)
def _svf(x, f, q, mode):
    y = np.empty_like(x)
    a = b = 0.0
    for i in range(len(x)):
        g = np.tan(np.pi * min(f[i], 0.45))
        k = 1.0 / q[i]
        h = 1.0 / (1.0 + g * (g + k))
        v3 = x[i] - b
        v1 = h * a + g * h * v3
        v2 = b + g * h * a + g * g * h * v3
        a, b = 2 * v1 - a, 2 * v2 - b
        y[i] = v2 if mode == 0 else (v1 * k if mode == 1 else x[i] - k * v1 - v2)
    return y


def sweep(x, f, q=0.8, mode="band"):
    """State-variable filter whose frequency (Hz, scalar or curve) may move every sample."""
    f = np.broadcast_to(np.asarray(f, float) / SR, x.shape).copy()
    q = np.broadcast_to(np.asarray(q, float), x.shape).copy()
    return _svf(np.asarray(x, float), f, q, {"low": 0, "band": 1, "high": 2}[mode])


# --- envelopes and layout ------------------------------------------------------


def env(points, n=None, curve=1.0):
    """Envelope through (seconds, level) points; `curve` > 1 bends segments towards their start value's side."""
    t, v = np.array(points, float).T
    n = int(t[-1] * SR) if n is None else int(n)
    e = np.interp(np.arange(n) / SR, t, v)
    return e if curve == 1.0 else np.sign(e) * np.abs(e) ** curve


def decay(n, tau):
    return np.exp(-np.arange(int(n)) / (tau * SR))


def fade(x, a=0.003, b=0.01):
    x = np.array(x, float)
    i, j = min(int(a * SR), len(x)), min(int(b * SR), len(x))
    shape = (slice(None),) + (None,) * (x.ndim - 1)
    if i:
        x[:i] *= (0.5 - 0.5 * np.cos(np.linspace(0, np.pi, i)))[shape]
    if j:
        x[-j:] *= (0.5 + 0.5 * np.cos(np.linspace(0, np.pi, j)))[shape]
    return x


def add(dst, x, at, gain=1.0):
    """Mixes x into dst at a time in seconds; what does not fit is dropped."""
    i = int(round(at * SR))
    if i < 0:
        x, i = x[-i:], 0
    n = min(len(x), len(dst) - i)
    if n > 0:
        dst[i : i + n] += x[:n] * gain
    return dst


def pan(x, p):
    """Mono to stereo, p from -1 to 1, constant power, with the small delay a real head makes."""
    a = (p + 1) * np.pi / 4
    d = int(abs(p) * 0.00035 * SR)
    left, right = x * np.cos(a), x * np.sin(a)
    if d:
        far = np.concatenate([np.zeros(d), (left if p > 0 else right)[:-d]])
        left, right = (far, right) if p > 0 else (left, far)
    return np.stack([left, right], 1) * np.sqrt(2)


@numba.njit(cache=True)
def _read(x, pos):
    """Cubic interpolation of x at fractional positions."""
    y = np.zeros(len(pos))
    n = len(x)
    for i in range(len(pos)):
        p = pos[i]
        k = int(p)
        if k < 1 or k + 2 >= n:
            continue
        f = p - k
        a, b, c, d = x[k - 1], x[k], x[k + 1], x[k + 2]
        y[i] = b + 0.5 * f * (c - a + f * (2 * a - 5 * b + 4 * c - d + f * (3 * (b - c) + d - a)))
    return y


def warp(x, rate, n=None, start=0.0):
    """Plays x at a speed that may change every sample."""
    if np.isscalar(rate):
        rate = np.full(int(n if n is not None else (len(x) - start * SR) / rate), float(rate))
    if rate.max() > 1.3:  # keep high partials from folding back
        x = lp(x, SR * 0.46 / rate.max(), 6)
    return _read(x, start * SR + 1 + np.cumsum(rate) - rate[0])


# --- space -------------------------------------------------------------------


@functools.lru_cache(maxsize=16)
def room(kind):
    """Stereo impulse response: early reflections of a shoebox and a diffuse tail that darkens."""
    rt_low, rt_high, size, pre, dark = {
        "hall": (2.6, 1.1, 1.0, 0.018, 7000),
        "court": (1.0, 0.5, 0.6, 0.010, 9000),
        "cave": (4.6, 1.3, 1.6, 0.030, 5200),
        "temple": (3.6, 1.5, 1.3, 0.024, 6500),
        "room": (0.5, 0.25, 0.35, 0.004, 9000),
        "dream": (6.5, 2.4, 1.8, 0.045, 6000),
    }[kind]
    n = int((rt_low * 1.15 + pre) * SR)
    out = np.zeros((n, 2))
    edges = [60, 180, 400, 900, 2000, 4500, 9000, 16000]
    t = np.arange(n) / SR
    for ch in range(2):
        for b in range(len(edges) - 1):
            u = b / (len(edges) - 2)
            rt = rt_low * (rt_high / rt_low) ** (u**1.3)
            w = noise(n, 1000 * ch + 17 * b + 3, 0)
            out[:, ch] += bp(w, edges[b], edges[b + 1], 2) * 10 ** (-3 * t / rt)
    r = rng(5)
    build = np.clip((t - pre) / (0.035 * size), 0, 1)
    out *= build[:, None]
    out /= np.sqrt((out**2).sum(0).mean())
    for _ in range(26):
        d = pre * 0.4 + r.uniform(0.004, 0.075) * size
        k = r.uniform(0.25, 1.0) * np.exp(-d / (0.05 * size)) * 0.35 * r.choice([-1, 1])
        q = r.uniform(-0.9, 0.9)
        i = int(d * SR)
        out[i, 0] += k * np.cos((q + 1) * np.pi / 4)
        out[i + r.integers(0, 14), 1] += k * np.sin((q + 1) * np.pi / 4)
    out = lp(hp(out, 110, 1), dark, 1)
    return out / np.sqrt((out**2).sum(0).mean())


def reverb(x, kind, wet=0.25, dry=1.0):
    """x may be mono or stereo; the result is longer by the tail."""
    if x.ndim == 1:
        x = np.stack([x, x], 1)
    ir = room(kind)
    w = signal.fftconvolve(x, ir, axes=0)
    w *= 0.55
    w[: len(x)] *= wet
    w[len(x) :] *= wet
    w[: len(x)] += x * dry
    return w


# --- dynamics ----------------------------------------------------------------


@numba.njit(cache=True)
def _follow(x, up, down):
    y, v = np.empty_like(x), x[0]
    for i in range(len(x)):
        k = up if x[i] > v else down
        v = x[i] + (v - x[i]) * k
        y[i] = v
    return y


def compress(x, threshold=-18.0, ratio=2.0, attack=0.012, release=0.18):
    """Gentle bus compressor on the shared level of both channels."""
    m = np.sqrt((x**2).mean(1)) if x.ndim == 2 else np.abs(x)
    e = _follow(m, np.exp(-1 / (attack * SR)), np.exp(-1 / (release * SR)))
    over = np.maximum(20 * np.log10(e + 1e-9) - threshold, 0)
    g = db(-over * (1 - 1 / ratio))
    return x * (g[:, None] if x.ndim == 2 else g)


def limit(x, ceiling=-2.2):
    """Look-ahead limiter on 4x oversampled peaks."""
    c = db(ceiling)
    p = np.abs(signal.resample_poly(x, 4, 1, axis=0))
    p = p.max(1) if p.ndim == 2 else p
    p = p[: len(p) // 4 * 4].reshape(-1, 4).max(1)[: len(x)]
    from scipy.ndimage import maximum_filter1d, uniform_filter1d

    w = int(0.004 * SR)
    need = np.minimum(1, c / np.maximum(maximum_filter1d(p, 2 * w + 1, mode="nearest"), 1e-9))
    g = 1 / _follow(1 / need, 0.0, np.exp(-1 / (0.12 * SR)))
    g = np.minimum(uniform_filter1d(g, w, mode="nearest"), 1)
    return x * (g[:, None] if x.ndim == 2 else g)


def weigh(x):
    """A signal as the ear weighs it (K-weighting of ITU-R BS.1770)."""
    y = signal.lfilter([1.53090959, -2.65116903, 1.16916686], [1, -1.66363794, 0.71259543], x, axis=0)
    return signal.lfilter([1, -2, 1], [1, -1.98916967, 0.98919416], y, axis=0)


def loudness(x):
    """Integrated loudness in LUFS (ITU-R BS.1770) of a stereo or mono signal."""
    y = weigh(x if x.ndim == 2 else x[:, None])
    n, h = int(0.4 * SR), int(0.1 * SR)
    if len(y) < n:
        y = np.pad(y, ((0, n - len(y)), (0, 0)))
    c = np.cumsum(np.vstack([np.zeros(y.shape[1]), y**2]), 0)
    z = ((c[n::h] - c[:-n:h][: len(c[n::h])]) / n).sum(1)
    lv = lambda v: -0.691 + 10 * np.log10(v + 1e-12)
    k = z[lv(z) > -70]
    if not len(k):
        return -99.0
    k = k[lv(k) > lv(k.mean()) - 10]
    return float(lv(k.mean()))


def accent(x):
    """Seconds to the moment a sound is felt to happen: where its loudest 15 ms begin."""
    m = np.abs(x).max(1) if x.ndim == 2 else np.abs(x)
    c = np.cumsum(np.append(0, m**2))
    k = min(int(0.015 * SR), len(m))
    return round(float(np.argmax(c[k:] - c[:-k])) / SR, 3)


def punch(x):
    """Loudness in LUFS of the loudest tenth of a second: what an effect is mixed by."""
    m = x.mean(1) if x.ndim == 2 else x
    k = int(0.1 * SR)
    m = np.concatenate([m, np.zeros(k)])
    return max(loudness(np.tile(m[i : i + k], 5)) for i in range(0, max(1, len(m) - k - k // 2), k // 2))


def level(x, lufs, ceiling=-2.2):
    """Brings x to a loudness without passing the ceiling."""
    for _ in range(3):
        x = limit(x * db(lufs - loudness(x)), ceiling)
    return x


# --- loops and files ------------------------------------------------------------

LEAD = 0.2  # seconds of the loop's end written before it, and of its start after it


def wrap(x, length):
    """Folds everything after `length` seconds back onto the beginning, so the end runs into the start."""
    n = int(round(length * SR))
    out = np.zeros((n,) + x.shape[1:])
    for i in range(0, len(x), n):
        part = x[i : i + n]
        out[: len(part)] += part
    return out


def crossloop(x, length, over=2.0):
    """Turns a longer texture into a loop by an equal-power crossfade of its end into its start."""
    n, k = int(round(length * SR)), int(over * SR)
    assert len(x) >= n + k, "texture is too short for this loop"
    out = x[:n].copy()
    w = np.linspace(0, np.pi / 2, k)
    w = w if x.ndim == 1 else w[:, None]
    out[:k] = x[:k] * np.sin(w) + x[n : n + k] * np.cos(w)
    return out


def loop_file(x):
    """What is written to disk for a loop: any window of its length plays seamlessly."""
    k = int(LEAD * SR)
    return np.concatenate([x[-k:], x, x[:k]])


def encode(x, path, kbps=64, rate=SR):
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    x = np.asarray(x, np.float32)
    ch = 1 if x.ndim == 1 else x.shape[1]
    subprocess.run(
        ["ffmpeg", "-y", "-loglevel", "error", "-f", "f32le", "-ar", str(SR), "-ac", str(ch), "-i", "-",
         "-c:a", "libmp3lame", "-abr", "1", "-b:a", f"{kbps}k", "-cutoff", "15000", "-ar", str(rate), "-compression_level", "0", "-map_metadata", "-1", str(path)],
        input=x.tobytes(), check=True,
    )  # fmt: skip


def save(x, name):
    p = WORK / "render" / name
    p.parent.mkdir(parents=True, exist_ok=True)
    sf.write(p, x, SR, subtype="FLOAT")
    return p
