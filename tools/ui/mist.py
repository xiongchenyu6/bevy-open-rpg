"""Drifting mist for paintings that fill the screen, repeating in both directions.  mist.py <out.webp>"""
import sys
import cv2
import numpy as np

SIZE = 512
rng = np.random.default_rng(11)


def clouds(steep, flat):
    """Noise whose spectrum falls with the frequency; `flat` times as long as it is high."""
    f = np.fft.fftfreq(SIZE) * SIZE
    k = np.hypot(f[None, :] * flat, f[:, None]); k[0, 0] = 1
    field = np.fft.ifft2(np.fft.fft2(rng.normal(size=(SIZE, SIZE))) / k ** steep).real
    return ((field - field.mean()) / field.std()).astype(np.float32)


y, x = np.mgrid[0:SIZE, 0:SIZE].astype(np.float32)
bend = [clouds(2.2, 1.0) * reach for reach in (26, 14)]
wisps = cv2.remap(clouds(1.55, 2.6), (x + bend[0]) % SIZE, (y + bend[1]) % SIZE, cv2.INTER_LINEAR, borderMode=cv2.BORDER_WRAP)
mist = 0.75 * wisps + 0.45 * clouds(2.4, 1.6)
low, high = np.percentile(mist, (3, 99.6))
mist = np.clip((mist - low) / (high - low), 0, 1)
cv2.imwrite(sys.argv[1], (mist * 255).round().astype(np.uint8), [cv2.IMWRITE_WEBP_QUALITY, 82])
