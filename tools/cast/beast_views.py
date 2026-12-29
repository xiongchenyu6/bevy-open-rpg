"""beast_views.py <work dir>: put a metre grid on the three views and join them into views.jpg"""
import json, sys, cv2, numpy as np
d = sys.argv[1]; v = json.load(open(d + "/views.json")); S, c = v["S"], v["c"]; out = []; step = .1 if S < 2.2 else .2
for n, (i, j) in v["axes"].items():
    im = cv2.imread(f"{d}/{n}.png"); N = im.shape[0]
    for k in range(int(-S / step), int(S * 2 / step)):
        g = k * step; x, y = int((g - c[i]) / S * N + N / 2), int(N / 2 - (g - c[j]) / S * N); bold = k % 5 == 0; col = (0, 255, 255) if k == 0 else (255, 255, 255)
        for a, b, t, on in (((x, 0), (x, N), (x + 2, N - 6), 0 <= x < N), ((0, y), (N, y), (2, y - 2), 0 <= y < N)):
            if on:
                o = im.copy(); cv2.line(o, a, b, col, 1); im = cv2.addWeighted(o, .55 if bold else .22, im, .45 if bold else .78, 0)
                if bold: cv2.putText(im, f"{g:.1f}", t, 0, .5, (0, 255, 255), 1, cv2.LINE_AA)
    cv2.putText(im, f"{n} ({'xyz'[i]} right, {'xyz'[j]} up)", (10, 24), 0, .7, (0, 0, 0), 2, cv2.LINE_AA); out.append(im)
cv2.imwrite(d + "/views.jpg", np.hstack(out), [cv2.IMWRITE_JPEG_QUALITY, 90])
