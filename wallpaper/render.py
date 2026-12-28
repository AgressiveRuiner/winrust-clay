"""Обои «Глина»: рельеф считается как карта высот и освещается одним боковым светом.
python render.py krug|plasty OUT.png [W H]     нужны numpy, scipy, numba, pillow"""
import sys, numpy as np
from numba import njit, prange
from scipy.ndimage import gaussian_filter as G, zoom
from PIL import Image
name, out = sys.argv[1:3]
W, H = (int(sys.argv[3]), int(sys.argv[4])) if len(sys.argv) > 4 else (3840, 2160)
lin = lambda h: (np.array([int(h[i:i+2], 16) for i in (0, 2, 4)]) / 255) ** 2.2
BG, PANEL, LINE, CLAY = map(lin, ("191919", "2a2a2a", "404040", "d97757"))
M = H // 16                                    # поля: тени от того, что за краем кадра
rng = np.random.default_rng(7)
U = H / 1000                                   # все размеры в тысячных высоты
AR = W / U
y, x = np.mgrid[-M:H + M, -M:W + M].astype(np.float32) / U
H, W = y.shape
step = lambda a, b, t: (lambda s: s * s * (3 - 2 * s))(np.clip((t - a) / (b - a), 0, 1))
mix = lambda a, b, t: a + (b - a) * t[..., None]

def noise(size, seed):                         # гладкий шум, размер пятна в тех же единицах
    r = np.random.default_rng(seed)
    n = r.normal(size=(int(1070 / size) + 9, int(4000 / size) + 9)).astype(np.float32)
    from scipy.ndimage import map_coordinates
    return map_coordinates(n, [y / size + 4, x / size + 4], order=3, mode="nearest").astype(np.float32)

@njit(parallel=True, fastmath=True)
def shadow(h, dx, dy, slope, soft, n):         # мягкая тень: идём к свету по карте высот
    H, W = h.shape; o = np.ones_like(h)
    for j in prange(H):
        for i in range(W):
            m = 1.0; t = 1.0
            for k in range(n):
                a = i + dx * t; b = j + dy * t
                if a < 0 or b < 0 or a >= W - 1 or b >= H - 1: break
                ia = int(a); ib = int(b); fa = a - ia; fb = b - ib
                hh = (h[ib, ia]*(1-fa)+h[ib, ia+1]*fa)*(1-fb)+(h[ib+1, ia]*(1-fa)+h[ib+1, ia+1]*fa)*fb
                m = min(m, 0.5 + (h[j, i] + slope * t - hh) / (soft * t + 1.0))
                if m <= 0: m = 0.0; break
                t *= 1.045; t += .5
            o[j, i] = m * m * (3 - 2 * m)
    return o

def light(h, alb, ang, elev, spec=.10, ao=(14, 60), soft=.22, amb=.30):
    h = (h * U).astype(np.float32)
    gy, gx = np.gradient(h)
    n = np.stack([-gx, -gy, np.ones_like(h)], -1); n /= np.linalg.norm(n, axis=-1, keepdims=True)
    a, e = np.radians(ang), np.radians(elev)
    L = np.array([np.cos(a) * np.cos(e), np.sin(a) * np.cos(e), np.sin(e)])
    d = np.clip(n @ L, 0, None) / L[2]
    s = shadow(h, np.float32(np.cos(a)), np.float32(np.sin(a)), np.float32(np.tan(e)), np.float32(soft), 110)
    o = np.ones_like(h)
    for r in ao: o *= np.clip(1 - np.clip(G(h, r * U) - h, 0, None) / (r * U) * 1.3, .25, 1)
    hv = L + [0, 0, 1]; hv /= np.linalg.norm(hv)
    sp = np.clip(n @ hv, 0, None) ** 38 * spec * s
    return alb * (d * s * (1 - amb) + amb * o)[..., None] + sp[..., None] * (alb * 1.5 + .02)

if name == "krug":                             # гончарный круг: след пальцев на мокрой глине
    cx, cy = AR * .70, 505
    dx, dy = x - cx, y - cy
    r = np.hypot(dx, dy) + 2.2 * noise(420, 1) + .5 * noise(120, 2)
    th = np.arctan2(dy, dx) / (2 * np.pi)
    q = r / 46 + th                            # спираль: один виток на 46 единиц
    f = q - np.floor(q); k = np.floor(q)
    turn = k - th                              # непрерывный номер витка вдоль спирали
    amp = (1 + .20 * np.sin(turn * 1.7) + .12 * np.sin(turn * .61 + 1)) * (.10 + .90 * step(1080, 420, r))
    prof = np.abs(np.sin(np.pi * f)) ** .72
    h = 17 * amp * prof * step(18, 90, r)
    fine = np.sin(2 * np.pi * (r / 5.3 + th)) * .28 + np.sin(2 * np.pi * (r / 2.9 - th)) * .13
    h += fine + .18 * noise(30, 4)
    h += 26 * np.exp(-(r / 70) ** 2) - 16 * np.exp(-(r / 30) ** 2)
    band = step(2.95, 4.5, turn) ** 1.5 * step(5.25, 4.75, turn)   # терракота проступает в борозде и гаснет
    alb = mix(np.broadcast_to(BG * 1.35, (H, W, 3)), CLAY * .95, band)
    alb = alb * (1 + .10 * noise(260, 5) + .05 * noise(14, 6))[..., None]
    alb = G(alb, (.9, .9, 0)); h = G(h, .8)     # сгладить край борозды
    img = light(h, alb, 222, 34)
    fall = .34 + .66 * np.exp(-(np.hypot(dx * .82, dy) / 620) ** 2)
    img = img * fall[..., None] + BG * .55 * (1 - fall)[..., None]
else:                                          # пласты: слои глины в срезе
    u = x / AR
    f = 1.55 - .00066 * y - .95 * u + .10 * noise(560, 21) + .030 * noise(300, 22)
    N = 9                                      # верхний слой слева сверху: там значки
    h = np.zeros_like(x); alb = np.broadcast_to(BG * .92, (H, W, 3)).copy()
    cols = [PANEL*.9, CLAY*.40, PANEL*1.1, LINE*.95, CLAY*.92, PANEL*1.25, PANEL*.95, BG*1.35, BG*1.1]
    gy, gx = np.gradient(f); g = np.hypot(gx, gy) * U + 2e-4
    for i in range(N):
        lev = .10 + i * .105
        d = (f - lev + .006 * noise(230, 60 + i)) / g        # расстояние до края в единицах
        h += 24 * np.sqrt(np.clip(1 - (1 - np.clip(d / 9, 0, 1)) ** 2, 0, 1))
        alb = mix(alb, cols[i], step(-.3, .3, d))
    h += .10 * noise(5, 50) + .35 * noise(38, 51)
    alb = alb * (1 + .05 * noise(210, 52) + .035 * noise(9, 53))[..., None]
    img = light(h, alb, 215, 36, spec=.05, ao=(10, 34), soft=.30, amb=.34)

img = img[M:H - M, M:W - M]; H, W = img.shape[:2]
img = np.clip(img, 0, None); img = img / (1 + .12 * img)
v = img ** (1 / 2.2) * 255
v += G(rng.normal(size=(H, W)), .6)[..., None] * 2.2 + rng.uniform(-.5, .5, (H, W, 3))   # зерно против полос
Image.fromarray(np.clip(v, 0, 255).round().astype(np.uint8)).save(out)
