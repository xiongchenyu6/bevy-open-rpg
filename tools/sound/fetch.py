"""Fetches the recordings the sound is made from into $SOUND_WORK/src: about 1 GB, listed in sources.txt.

Every one of them is in the public domain or CC0; ASSETS.md says what they are used for.
"""
import subprocess
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from urllib.parse import quote

from dsp import SRC

GITHUB = "https://raw.githubusercontent.com/sgossner/"
PARKS = "https://www.nps.gov/nps-audiovideo/legacy/mp3/"
PLACES = {
    "VCSL/": GITHUB + "VCSL/7f9e4b50cf48d03092cbcb8091c77bc67cd81409/",
    "VSCO-2-CE/": GITHUB + "VSCO-2-CE/52ceb8232052f43e60090dbdccc6eff7d0252ac2/",
    "commons/": "https://upload.wikimedia.org/wikipedia/commons/5/54/",
    "nps/nri-": PARKS + "nri/avElement/nri-",
    "nps/yell-": PARKS + "imr/avElement/yell-",
}


def fetch(path):
    start = next(start for start in PLACES if path.startswith(start))
    url = PLACES[start] + quote(path[len(start) :])
    subprocess.run(["curl", "-fsSL", "--retry", "3", "--create-dirs", "-A", "Mozilla/5.0", "-o", SRC / path, url], check=True)


if __name__ == "__main__":
    paths = [p for p in Path(__file__).with_name("sources.txt").read_text().splitlines() if not (SRC / p).exists()]
    print(len(paths), "to fetch into", SRC)
    with ThreadPoolExecutor(6) as pool:
        list(pool.map(fetch, [p for p in paths if p.startswith("V")]))
    for path in [p for p in paths if not p.startswith("V")]:
        fetch(path)
        time.sleep(5)  # as the park service asks of programs
