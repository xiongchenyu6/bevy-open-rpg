"""Paint a portrait of everyone from their chosen model sheet.  faces.py <sheets dir> <outdir> [name ...]

FACES_GPU is the command that paints: <model> <out.png> <WxH> <seed> <prompt> -r <reference.png>."""
import json, os, subprocess, sys, zlib

HERE = os.path.dirname(os.path.abspath(__file__)); sheets, out, only = sys.argv[1], sys.argv[2], sys.argv[3:]; os.makedirs(out, exist_ok=True)
cast = json.load(open(os.path.join(HERE, "cast.json")))["cast"]
LOOK = ("Painted game character portrait, head and shoulders close-up filling the frame, three-quarter view turned slightly to the {side}, {face}, "
        "exactly the same person, hair, headwear, clothes and colours as in the reference image. Ink outlines with rich painterly brushwork, soft warm lantern light from one side and cool moonlit edge light, "
        "the background is one plain very dark blue-green ink wash that covers the whole picture to all four edges, no white paper, no torn edges, no text, no border.")
BEAST = ("Painted game creature portrait, close-up of the head and neck filling the frame, exactly the same creature, colours and markings as in the reference image, menacing, "
         "ink outlines with rich painterly brushwork, dramatic side light and cool edge light, the background is one plain very dark blue-green ink wash that covers the whole picture to all four edges, no white paper, no torn edges, no text, no border.")
FACE = {"hero": "a confident roguish half-smile", "linger": "a gentle calm expression", "yueheng": "a proud lively look", "nanyao": "a cool curious look", "aunt": "a warm scolding smile", "lantern_girl": "a bright child's smile, big round eyes", "merchant": "a hearty trader's grin"}
for name, c in cast.items():
    path = f"{out}/{name}.png"
    if "pick" not in c or only and name not in only or os.path.exists(path): continue
    crop = f"{out}/.{name}.ref.png"; sheet = f"{sheets}/{name}.{c['pick']}.png"
    area = "1024x1024+128+0" if c["style"] == "beast" else "640x640+192+0"
    subprocess.run(["magick", sheet, "-crop", area, "+repage", crop], check=True, stderr=subprocess.DEVNULL)
    prompt = BEAST if c["style"] == "beast" else LOOK.format(side="left" if c["style"] == "demon" else "right", face=FACE.get(name, "a menacing look" if c["style"] == "demon" else "a natural expression in keeping with the person"))
    r = subprocess.run([*os.environ.get("FACES_GPU", "sd.sh").split(), "klein", path, "768x768", str(zlib.crc32(name.encode()) % 10000), prompt, "-r", crop], capture_output=True, text=True)
    print("ok  " if os.path.exists(path) else "FAIL", name, "" if r.returncode == 0 else r.stderr[-200:], flush=True)
