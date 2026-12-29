"""The silk and paper of the hanging scroll as a band that repeats without a seam, for handscrolls.
cloth.py <scroll.webp> <out.webp>"""
import sys
import numpy as np
from PIL import Image

LEFT, RIGHT, TOP, BOTTOM = 84, 408, 45, 981  # the cloth between the rollers, without its selvedges
JOIN = 26  # columns in which the end goes over into the beginning


def smooth(a, sigma, axis):
    reach = int(sigma * 3)
    k = np.exp(-0.5 * (np.arange(-reach, reach + 1) / sigma) ** 2)
    pad = [(0, 0), (0, 0)]
    pad[axis] = (reach, reach)
    a = np.pad(a, pad, mode='reflect', reflect_type='odd')
    return np.apply_along_axis(lambda line: np.convolve(line, k / k.sum(), 'valid'), axis, a)


def lowered(a, by):
    """Every column moved down by its own part of a pixel or more."""
    rows = np.arange(a.shape[0], dtype=np.float32)
    return np.stack([np.stack([np.interp(rows - by[x], rows, a[:, x, c]) for c in range(3)], 1) for x in range(a.shape[1])], 1)


cloth = np.asarray(Image.open(sys.argv[1]).convert('RGB')).astype(np.float32)[TOP:BOTTOM, LEFT:RIGHT]
light = smooth(smooth(cloth.mean(2), 40, 1), 5, 0)
cloth *= (light.mean(1, keepdims=True) / light)[..., None]

# where the pattern comes back to itself, and how much higher or lower
high, wide, _ = cloth.shape
rows = np.r_[8:125, high - 125:high - 20]
best = (np.inf,)
for width in range(230, wide - JOIN):
    for start in range(0, wide - JOIN - width):
        for down in range(-3, 4):
            begin = cloth[rows, start:start + JOIN]
            end = cloth[rows + down, start + width:start + width + JOIN]
            best = min(best, (float(np.abs(begin - end).mean()), width, start, down))
error, width, start, down = best
print(f'repeats after {width} columns from {start}, {down} rows lower, differs by {error:.1f}')
band = lowered(cloth[:, start:start + width + JOIN], -down * np.arange(width + JOIN) / width)

# cut from the end to the beginning along the way on which they differ least
cost = np.abs(band[:, :JOIN] - band[:, width:]).sum(2)
for y in range(1, high):
    before = np.pad(cost[y - 1], 1, constant_values=np.inf)
    cost[y] += np.minimum(np.minimum(before[:-2], before[1:-1]), before[2:])
way = [int(cost[-1].argmin())]
for y in range(high - 2, -1, -1):
    near = range(max(way[-1] - 1, 0), min(way[-1] + 2, JOIN))
    way.append(min(near, key=lambda x: cost[y, x]))
way = np.array(way[::-1])[:, None]
begins = np.clip((np.arange(JOIN)[None] - way) / 3 + 0.5, 0, 1)[..., None]
band[:, :JOIN] = band[:, :JOIN] * begins + band[:, width:] * (1 - begins)
Image.fromarray(band[:, :width].clip(0, 255).round().astype(np.uint8)).save(sys.argv[2], quality=88, method=6)
