"""Portraits of everyone, painted from their chosen model sheet.

faces.py paint <sheets dir> <faces dir> [name ...]    <faces dir>/<name>.png; FACES_GPU is the command that paints:
                                                      <model> <out.png> <WxH> <seed> <prompt> -r <reference.png>
faces.py make <faces dir> [name ...]                  assets/faces/<name>.webp, the ink wash carried on to all four edges"""
import json, os, subprocess, sys, zlib

HERE = os.path.dirname(os.path.abspath(__file__)); ASSETS = os.path.join(os.environ.get("ASSETS", os.path.join(HERE, "../../assets")), "faces")
cast = json.load(open(os.path.join(HERE, "cast.json")))["cast"]
LOOK = ("Painted game character portrait, head and shoulders close-up filling the frame, three-quarter view turned slightly to the {side}, {face}, "
        "exactly the same person, hair, headwear, clothes and colours as in the reference image. Ink outlines with rich painterly brushwork, soft warm lantern light from one side and cool moonlit edge light, "
        "the background is one plain very dark blue-green ink wash that covers the whole picture to all four edges, no white paper, no torn edges, no text, no border.")
BEAST = ("Painted game creature portrait, close-up of the head and neck filling the frame, exactly the same creature, colours and markings as in the reference image, menacing, "
         "ink outlines with rich painterly brushwork, dramatic side light and cool edge light, the background is one plain very dark blue-green ink wash that covers the whole picture to all four edges, no white paper, no torn edges, no text, no border.")
FACE = {"hero": "a confident roguish half-smile", "linger": "a gentle calm expression", "yueheng": "a proud lively look", "nanyao": "a cool curious look", "aunt": "a warm scolding smile", "lantern_girl": "a bright child's smile, big round eyes", "merchant": "a hearty trader's grin"}


def wash(img):
    """Bare paper around the picture becomes the same dark wash as the rest of the ground."""
    import cv2, numpy as np
    h, w = img.shape[:2]; f = img.astype(np.float32); pale = ((f.min(2) > 118) & (f.max(2) - f.min(2) < 62)).astype(np.uint8)
    pale = cv2.morphologyEx(pale, cv2.MORPH_OPEN, np.ones((3, 3), np.uint8)); n, label = cv2.connectedComponents(pale)
    edge = set(label[: h * 3 // 4, :6].ravel()) | set(label[: h * 3 // 4, -6:].ravel()) | set(label[:6].ravel()) | set(label[-30:, :6].ravel()) | set(label[-30:, -6:].ravel())
    small = np.bincount(label.ravel()) < h * w / 200; edge |= {i for i in np.r_[label[:, :6].ravel(), label[:, -6:].ravel()] if small[i]}  # lower down it may be a pale sleeve
    bare = np.isin(label, [i for i in edge if i]).astype(np.uint8)
    if bare.sum() < 200: return img
    bare = cv2.dilate(bare, cv2.getStructuringElement(cv2.MORPH_ELLIPSE, (17, 17)))
    # each bare point takes the nearest wash, looked up a little inside it, and all of it is softened
    dark = cv2.GaussianBlur(f, (0, 0), 9); dark[(bare > 0) | (f.max(2) > 120)] = 0; known = (dark.max(2) > 0).astype(np.uint8)
    _, near = cv2.distanceTransformWithLabels(1 - known, cv2.DIST_L2, 5, labelType=cv2.DIST_LABEL_PIXEL)
    ys, xs = np.nonzero(known); colour = np.zeros((near.max() + 1, 3), np.float32); colour[near[ys, xs]] = dark[ys, xs]
    fill = cv2.GaussianBlur(colour[near], (0, 0), 22); rng = np.random.default_rng(7)
    cloud = sum(cv2.resize(rng.random((k, k)).astype(np.float32), (w, h), interpolation=cv2.INTER_CUBIC) * a for k, a in ((5, .5), (11, .3), (40, .2)))
    soft = cv2.GaussianBlur(bare.astype(np.float32), (0, 0), 3.5)[..., None]
    return np.clip(f * (1 - soft) + fill * (0.78 + 0.44 * cloud[..., None]) * soft, 0, 255).astype(np.uint8)


if sys.argv[1] == "make":
    import cv2
    faces, only = sys.argv[2], sys.argv[3:]; os.makedirs(ASSETS, exist_ok=True)
    for name in sorted(f[:-4] for f in os.listdir(faces) if f.endswith(".png") and f[0] != "."):
        if only and name not in only: continue
        img = cv2.resize(wash(cv2.imread(f"{faces}/{name}.png")), (512, 512), interpolation=cv2.INTER_AREA)
        cv2.imwrite(f"{ASSETS}/{name}.webp", img, [cv2.IMWRITE_WEBP_QUALITY, 90]); print(name, os.path.getsize(f"{ASSETS}/{name}.webp") // 1024, "KB")
else:
    sheets, out, only = sys.argv[2], sys.argv[3], sys.argv[4:]; os.makedirs(out, exist_ok=True)
    for name, c in cast.items():
        path = f"{out}/{name}.png"
        if "pick" not in c or only and name not in only or os.path.exists(path): continue
        crop = f"{out}/.{name}.ref.png"; sheet = f"{sheets}/{name}.{c['pick']}.png"
        area = "1024x1024+128+0" if c["style"] == "beast" else "640x640+192+0"
        subprocess.run(["magick", sheet, "-crop", area, "+repage", crop], check=True, stderr=subprocess.DEVNULL)
        prompt = BEAST if c["style"] == "beast" else LOOK.format(side="left" if c["style"] == "demon" else "right", face=FACE.get(name, "a menacing look" if c["style"] == "demon" else "a natural expression in keeping with the person"))
        r = subprocess.run([*os.environ.get("FACES_GPU", "sd.sh").split(), "klein", path, "768x768", str(zlib.crc32(name.encode()) % 10000), prompt, "-r", crop], capture_output=True, text=True)
        print("ok  " if os.path.exists(path) else "FAIL", name, "" if r.returncode == 0 else r.stderr[-200:], flush=True)
