"""Zone della bestia del Giustiziere (c0010), disegnate sulla sua texture. Da eseguire dopo `crea_zone.py ... unisci`.
uso: crea_bestia.py cartella_dds zone.txt zone.bin [anteprima.png]"""
import sys, struct, zlib
import numpy as np
D, TXT, BIN = sys.argv[1:4]; L = 512
def leggi(n):
    d = open(f'{D}/{n}.dds', 'rb').read(); h, w = struct.unpack('<II', d[12:20]); b = np.frombuffer(d[148:148 + w * h // 2], '<u2').reshape(-1, 4)
    rgb = lambda c: np.stack([(c >> 11) / 31, ((c >> 5) & 63) / 63, (c & 31) / 31], -1)
    a, e = rgb(b[:, 0].astype(int)), rgb(b[:, 1].astype(int)); q = (b[:, 0] > b[:, 1])[:, None]
    p = np.stack([a, e, np.where(q, (2 * a + e) / 3, (a + e) / 2), np.where(q, (a + 2 * e) / 3, 0)], 1)
    i = b[:, 2].astype('u4') | b[:, 3].astype('u4') << 16; k = np.stack([(i >> (2 * j)) & 3 for j in range(16)], 1)
    x = np.take_along_axis(p, k[..., None], 1).reshape(h // 4, w // 4, 4, 4, 3).mean((2, 3))
    assert x.shape[:2] == (L, L); return x
# misure prese sulla texture vista a 1024
Y, X = np.mgrid[0:L, 0:L] * 2 + 1
r = np.random.RandomState(5); ciocche = np.convolve(r.rand(L + 8), np.ones(5) / 5, 'same')[:L]; ciocche = (ciocche - ciocche.min()) / np.ptp(ciocche)
frangia = (ciocche[None] - .5) * 90          # il confine segue le ciocche del pelo
box = lambda x0, y0, x1, y1: (X >= x0) & (X < x1) & (Y >= y0) & (Y < y1)
c = leggi('c0010_a')
PELO, ZAMPE, MASCHERA, CRESTA, BOCCA = range(5)
m = np.full((L, L), PELO, 'u1')
m[box(0, 0, 285, 380) | box(285, 0, 320, 110)] = CRESTA
m[box(0, 380, 315, 1024) & (Y > 720 + frangia)] = ZAMPE           # zampe dietro
m[box(780, 0, 1024, 620) & (Y > 400 + frangia)] = ZAMPE           # zampe davanti
m[box(850, 600, 1024, 1024)] = ZAMPE                              # piante
m[box(655, 385, 850, 1024) & (Y < 640 + frangia)] = ZAMPE         # punta della coda
m[((X - 541) / 112) ** 2 + ((Y - 183) / 100) ** 2 < 1] = MASCHERA
viola = (c[..., 0] > 1.35 * c[..., 1]) & (c[..., 2] > 1.02 * c[..., 1])
bocca = viola & (box(380, 235, 740, 560) | box(0, 680, 105, 1000))
for _ in range(3):
    b = bocca.copy()
    for ax, s in ((0, 1), (0, -1), (1, 1), (1, -1)): b |= np.roll(bocca, s, ax)
    bocca = b & ((X < 110) | box(370, 225, 750, 570))
m[bocca | box(604, 385, 716, 548)] = BOCCA
s = leggi('c0010_shoulder_horn_a')
g = np.zeros((L, L), 'u1')
g[(Y > np.where(X < 200, 440, 335)) & (X < np.where(Y < 600, 742, 742 - (Y - 600) * .42))] = 1                   # base squamata; il resto e' il corno
def riga(nome, mappa, col, voci):
    global B
    da = len(B); prima = None
    for y in range(L):
        z = mappa[y]
        if prima is not None and (z == prima).all(): B += b'\xff'; continue
        t = np.flatnonzero(np.diff(z)) + 1; t = [0, *t, L]; assert len(t) - 1 < 255
        B += bytes([len(t) - 1]) + b''.join(struct.pack('<BH', z[a], b_ - a) for a, b_ in zip(t, t[1:])); prima = z
    q = [col[(mappa == i) & (col.max(-1) > .06)].mean(0) for i in range(len(voci))]
    return f'{nome}\t{da}\t' + '\t'.join(f'{v}|B-|' + '%02x%02x%02x' % tuple(int(round(255 * x)) for x in k) for v, k in zip(voci, q))
righe = [x for x in open(TXT, encoding='utf8').read().splitlines() if not x.startswith('c0010')]
# i dati della bestia stanno in fondo: rifacendola si tagliano i vecchi
vecchia = [x.split('\t') for x in open(TXT, encoding='utf8').read().splitlines() if x.startswith('c0010_a\t')]
B = open(BIN, 'rb').read(); B = B[:int(vecchia[0][1])] if vecchia and vecchia[0][1] != '-' else B
righe += [riga('c0010_a', m, c, ['Pelliccia della bestia', 'Zampe e coda', 'Maschera della bestia', 'Cresta', 'Bocca']), riga('c0010_shoulder_horn_a', g, s, ['Corna', 'Base delle corna']), 'c0010_fur_a\t-\tCriniera|B-|66533a']
open(TXT, 'w', encoding='utf8', newline='\n').write('\n'.join(righe) + '\n'); open(BIN, 'wb').write(B); print(*righe[-3:], sep='\n')
if len(sys.argv) > 4:
    P = np.array([(90, 40, 60), (50, 30, 20), (230, 190, 90), (60, 150, 160), (200, 60, 90)]) / 255
    v = np.concatenate([c * .5 + P[m] * .6, s * .5 + P[2 - g * 1] * .6], 1); v = (np.clip(v, 0, 1) * 255).astype('u1'); h, w = v.shape[:2]
    ch = lambda t, d: struct.pack('>I', len(d)) + t + d + struct.pack('>I', zlib.crc32(t + d))
    open(sys.argv[4], 'wb').write(b'\x89PNG\r\n\x1a\n' + ch(b'IHDR', struct.pack('>IIBBBBB', w, h, 8, 2, 0, 0, 0)) + ch(b'IDAT', zlib.compress(b''.join(b'\0' + q.tobytes() for q in v))) + ch(b'IEND', b''))
