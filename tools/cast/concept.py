"""Paint the model sheets of the cast.  concept.py <outdir> [name ...] [--seeds 2]

Runs one worker per GPU command given in CAST_GPUS (default: the local one); each command takes
<model> <out.png> <WxH> <seed> <prompt> like tools/art/sd.sh."""
import argparse, json, os, queue, subprocess, threading, zlib

HERE = os.path.dirname(os.path.abspath(__file__))
ap = argparse.ArgumentParser(); ap.add_argument("out"); ap.add_argument("names", nargs="*"); ap.add_argument("--seeds", type=int, default=2); ap.add_argument("--first", type=int, default=0)
a = ap.parse_args(); data = json.load(open(os.path.join(HERE, "cast.json"))); os.makedirs(a.out, exist_ok=True); jobs = queue.Queue()
for k in range(a.first, a.first + a.seeds):
    for name, c in data["cast"].items():
        path = os.path.join(a.out, f"{name}.{k}.png")
        if (not a.names or name in a.names) and not os.path.exists(path):
            jobs.put((path, "1280x1024" if c["style"] == "beast" else "1024x1408", zlib.crc32(name.encode()) % 10000 + k, data["style_" + c["style"]] + " " + c["text"]))


def work(gpu):
    while True:
        try:
            path, size, seed, prompt = jobs.get_nowait()
        except queue.Empty:
            return
        r = subprocess.run([*gpu.split(), "klein", path, size, str(seed), prompt], capture_output=True, text=True)
        print(("ok  " if os.path.exists(path) else "FAIL ") + os.path.basename(path), jobs.qsize(), "left", "" if r.returncode == 0 else r.stderr[-200:], flush=True)


threads = [threading.Thread(target=work, args=(g,)) for g in os.environ.get("CAST_GPUS", "sd.sh").split(",")]
[t.start() for t in threads]; [t.join() for t in threads]
