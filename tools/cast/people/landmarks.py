"""landmarks.py out.json picture.png ...: 133 whole-body keypoints of the largest figure in each picture (pixels + score)."""
import json, sys, cv2, numpy as np
from rtmlib import Wholebody
find, out = Wholebody(to_openpose=False, mode="performance", backend="onnxruntime", device="cpu"), []
for path in sys.argv[2:]:
    k, s = find(cv2.imread(path)); i = int(np.argmax([np.ptp(p[:, 1]) for p in k])); out.append({"kp": k[i].tolist(), "score": s[i].tolist()})
json.dump(out, open(sys.argv[1], "w"))
