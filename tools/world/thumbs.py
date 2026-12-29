"""Small pictures of the painted locations: what the atlas shows of a place.

thumbs.py <assets/places> [place ...]   <place>/<mood>.webp -> <place>/<mood>.small.webp, for every painting or those of the places named

Run it again whenever a painting has changed.
"""
import glob
import os
import sys

import cv2

SIZE = (320, 200)
QUALITY = 90


def paintings(places, names):
    """A location's directory also holds its height, its surface and the light of every picture."""
    for path in sorted(glob.glob(f"{places}/*/*.webp")):
        mood = os.path.basename(path)[:-len(".webp")]
        if "." not in mood and mood not in ("height", "aux") and (not names or path.split("/")[-2] in names):
            yield path


def shrink(path):
    small = cv2.resize(cv2.imread(path), SIZE, interpolation=cv2.INTER_AREA)
    # what survives of the ink lines at this size is brought back
    small = cv2.addWeighted(small, 1.45, cv2.GaussianBlur(small, (0, 0), 1.1), -0.45, 0)
    out = f"{path[:-len('.webp')]}.small.webp"
    assert cv2.imwrite(out, small, [cv2.IMWRITE_WEBP_QUALITY, QUALITY]), out
    return out


if __name__ == "__main__":
    for path in paintings(sys.argv[1].rstrip("/"), sys.argv[2:]):
        print(shrink(path), os.path.getsize(path[:-len(".webp")] + ".small.webp"))
