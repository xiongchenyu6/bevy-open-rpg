"""paint.py front.png sheet.png joints.json aligned.png colour.json
Bends the painted sheet onto the model's own front view (flat colours on magenta) and finds the colour change
that takes the model's texture to the sheet's palette. joints.json: the key points of both pictures (landmarks.py)."""
import json, sys
import cv2, numpy as np
front, sheet = cv2.imread(sys.argv[1]), cv2.imread(sys.argv[2]); H, W = front.shape[:2]
kf, ks = (np.array(p["kp"], np.float32) for p in json.load(open(sys.argv[3]))); sure = np.min([p["score"] for p in json.load(open(sys.argv[3]))], 0) > .5; body, face = np.nonzero(sure[:17])[0], 23 + np.nonzero(sure[23:91])[0]
fm = (np.abs(front.astype(int) - (255, 0, 255)).sum(2) > 60).astype(np.uint8); fm = cv2.morphologyEx(fm, cv2.MORPH_OPEN, np.ones((3, 3), np.uint8))
lab = cv2.cvtColor(sheet, cv2.COLOR_BGR2LAB).astype(np.float32); edge = np.concatenate([lab[:40].reshape(-1, 3), lab[:, :30].reshape(-1, 3), lab[:, -30:].reshape(-1, 3)]); bg = np.median(edge, 0)
d = lab - bg; far = np.sqrt((d[..., 0] * .45) ** 2 + (d[..., 1] * 1.6) ** 2 + (d[..., 2] * 1.6) ** 2); sm = (far > 11).astype(np.uint8)
n, l, st, _ = cv2.connectedComponentsWithStats(cv2.morphologyEx(sm, cv2.MORPH_CLOSE, np.ones((9, 9), np.uint8))); sm = (l == 1 + st[1:, 4].argmax()).astype(np.uint8)

# ---- where the sheet lies: from the outlines or from the joints, each also drawn closer by the pictures themselves; the best of the four
box = lambda m: (np.nonzero(m.any(0))[0][[0, -1]], np.nonzero(m.any(1))[0][[0, -1]])
(fx, fy), (sx, sy) = box(fm), box(sm); tall, k = fy[1] - fy[0], (sy[1] - sy[0]) / (fy[1] - fy[0])
starts = {"outline": np.array([[k, 0, sx.mean() - fx.mean() * k], [0, k, sy[0] - fy[0] * k]], np.float32)}  # front pixel -> sheet pixel
if len(body) > 7: starts["joints"] = cv2.estimateAffinePartial2D(kf[body], ks[body], method=cv2.LMEDS)[0].astype(np.float32)
prep = lambda im, m: cv2.GaussianBlur(cv2.cvtColor(np.where(m[..., None] > 0, im, 128).astype(np.uint8), cv2.COLOR_BGR2GRAY), (0, 0), 3).astype(np.float32)
for name, A in list(starts.items()):
    try: starts[name + ", closer"] = cv2.findTransformECC(prep(front, fm), prep(sheet, sm), A.copy(), cv2.MOTION_AFFINE, (cv2.TERM_CRITERIA_EPS | cv2.TERM_CRITERIA_COUNT, 200, 1e-5), cv2.dilate(sm, np.ones((25, 25), np.uint8)) * 255, 5)[1]
    except cv2.error: pass


def off(A):
    """how badly the sheet lies on the front: the part of the outlines that differs, and the joints' distance in tenths of the height"""
    o = cv2.warpAffine(sm, A, (W, H), flags=cv2.INTER_NEAREST | cv2.WARP_INVERSE_MAP); joints = np.linalg.norm(cv2.transform(kf[None, body], A)[0] - ks[body], axis=1) / k / tall if len(body) > 7 else np.zeros(1)
    return 1 - (o & fm).sum() / (o | fm).sum() + 10 * np.minimum(joints, .1).mean()


name = min(starts, key=lambda s: off(starts[s]) - .05 * s.endswith("closer")); A = starts[name]; print("PAINT by", name, {s: round(float(off(B)), 3) for s, B in starts.items()})
flat = cv2.warpAffine(sheet, A, (W, H), flags=cv2.INTER_CUBIC | cv2.WARP_INVERSE_MAP, borderMode=cv2.BORDER_REPLICATE)

# ---- bent to fit; the face keeps its shape and lies with eyes, nose and mouth on those of the model
flow = cv2.DISOpticalFlow_create(cv2.DISOPTICAL_FLOW_PRESET_MEDIUM); flow.setFinestScale(1); flow.setPatchSize(12)
g = lambda im: cv2.createCLAHE(3, (8, 8)).apply(cv2.cvtColor(np.where(fm[..., None] > 0, im, 128).astype(np.uint8), cv2.COLOR_BGR2GRAY))
f = flow.calc(g(front), g(flat), None); wgt = cv2.GaussianBlur(fm.astype(np.float32), (0, 0), 9) + 1e-3; f = cv2.GaussianBlur(f * fm[..., None], (0, 0), 9) / wgt[..., None]
m = np.linalg.norm(f, axis=2); f *= np.minimum(1, 26 / np.maximum(m, 1e-3))[..., None]; print("bend px median %.1f p95 %.1f" % (np.median(m[fm > 0]), np.percentile(m[fm > 0], 95)))
gx, gy = np.meshgrid(np.arange(W, dtype=np.float32), np.arange(H, dtype=np.float32))
if len(face) > 40:
    p, q = kf[face], cv2.transform(ks[None, face], cv2.invertAffineTransform(A))[0]; T = cv2.estimateAffinePartial2D(p, q, method=cv2.LMEDS)[0]; miss = lambda u: np.median(np.linalg.norm(u - q, axis=1)) / tall; was, left = miss(p), miss(cv2.transform(p[None], T)[0])
    human = was < .035 and left < .003; print("FACE off by %.4f of the height, %s %.4f" % (was, "held to" if human else "no human face:", left))
    if human:
        mid, r = (p.min(0) + p.max(0)) / 2, np.ptp(p, axis=0).max(); near = np.clip((1.05 - np.hypot(gx - mid[0], gy - mid[1]) / r) / .45, 0, 1)[..., None]; near = near * near * (3 - 2 * near)
        f = f * (1 - near) + (np.dstack([gx, gy, np.ones_like(gx)]) @ T.T.astype(np.float32) - np.dstack([gx, gy])) * near
out = cv2.remap(flat, gx + f[..., 0], gy + f[..., 1], cv2.INTER_CUBIC, borderMode=cv2.BORDER_REPLICATE)
smw = cv2.remap(cv2.warpAffine(sm, A, (W, H), flags=cv2.INTER_NEAREST | cv2.WARP_INVERSE_MAP), gx + f[..., 0], gy + f[..., 1], cv2.INTER_NEAREST)
inside = cv2.erode(fm & smw, np.ones((5, 5), np.uint8)); alpha = cv2.GaussianBlur(cv2.erode(inside, np.ones((7, 7), np.uint8)).astype(np.float32), (0, 0), 2.5)
cv2.imwrite(sys.argv[4], np.dstack([out, (alpha * 255).astype(np.uint8)]))

# ---- the colours of the model's texture in those of the sheet
a, b = (np.float32(cv2.GaussianBlur(x, (0, 0), 4)[inside > 0][:, ::-1] / 255.0) ** 2.2 for x in (front, out)); X = np.c_[a, np.ones(len(a))]; w = np.ones(len(a)); I = np.vstack([np.eye(3), np.zeros(3)])
for _ in range(6):  # robust fit, held near plain identity
    M = np.linalg.solve((X * w[:, None]).T @ X + len(a) * np.diag([.004, .004, .004, .02]), (X * w[:, None]).T @ b + len(a) * np.diag([.004, .004, .004, .02]) @ I); r = np.linalg.norm(X @ M - b, axis=1); w = 1 / (1 + (r / .05) ** 2)
json.dump(M.tolist(), open(sys.argv[5], "w")); print("colour matrix", np.round(M, 2).tolist(), "error %.3f -> %.3f" % (np.abs(a - b).mean(), np.abs(X @ M - b).mean()))
