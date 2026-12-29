"""Zone della bestia del Giustiziere (c0010), prese dalle forme del suo modello. Da eseguire dopo `crea_zone.py ... unisci`.
uso: crea_bestia.py strumenti_modelli c0010.chrbnd.dcx cartella_dds zone.txt zone.bin

Le zone non hanno un bordo netto: ogni punto dice quanto appartiene a ognuna, e dove la somma non arriva a 1 resta il disegno
originale. In zone.txt il posto dei dati finisce con s; in zone.bin c'e' un disegno 512x512
per zona, da 0 a 31, scritto come coppie valore e quante volte."""
import sys, struct, os
A, MODELLO, D, TXT, BIN = sys.argv[1:6]; sys.path[:0] = [A, os.path.dirname(os.path.abspath(sys.argv[0]))]
import numpy as np
from bnd import dcx, bnd
import uv as U
import mappe
from mappe import L
gr = lambda a, b, x: (lambda t: t * t * (3 - 2 * t))(np.clip((x - a) / (b - a), 0, 1))   # da 0 a 1 passando da a a b, anche al contrario
def leggi(n):
    d = open(f'{D}/{n}.dds', 'rb').read(); h, w = struct.unpack('<II', d[12:20]); b = np.frombuffer(d[148:148 + w * h // 2], '<u2').reshape(-1, 4)
    rgb = lambda c: np.stack([(c >> 11) / 31, ((c >> 5) & 63) / 63, (c & 31) / 31], -1)
    a, e = rgb(b[:, 0].astype(int)), rgb(b[:, 1].astype(int)); q = (b[:, 0] > b[:, 1])[:, None]
    p = np.stack([a, e, np.where(q, (2 * a + e) / 3, (a + e) / 2), np.where(q, (a + 2 * e) / 3, 0)], 1)
    i = b[:, 2].astype('u4') | b[:, 3].astype('u4') << 16; k = np.stack([(i >> (2 * j)) & 3 for j in range(16)], 1)
    x = np.take_along_axis(p, k[..., None], 1).reshape(h // 4, w // 4, 4, 4, 3).mean((2, 3))
    assert x.shape[:2] == (L, L); return x
def media(x, r):
    """sfoca con un quadrato di lato 2r+1"""
    for a in (0, 1):
        s = np.cumsum(np.pad(x, [(r + 1, r) if k == a else (0, 0) for k in (0, 1)], 'edge'), a)
        x = (np.take(s, np.arange(2 * r + 1, s.shape[a]), a) - np.take(s, np.arange(0, s.shape[a] - 2 * r - 1), a)) / (2 * r + 1)
    return x
def verso(pos, I, giri=30):
    """da che parte guarda la pelle in ogni vertice, senza seguire ogni piega: serve a sapere dov'e' il dorso e dove il ventre"""
    u, w = np.unique(np.round(pos * 2000).astype(int), axis=0, return_inverse=True); w = w.reshape(-1); T = w[I]; p = pos[I]; f = np.cross(p[:, 1] - p[:, 0], p[:, 2] - p[:, 0])
    n = np.zeros((len(u), 3)); [np.add.at(n, T[:, k], f) for k in range(3)]; q = np.zeros((len(u), 3)); q[w] = pos
    if (n * (q - q.mean(0))).sum() < 0: n = -n
    lati = np.concatenate([T[:, [0, 1]], T[:, [1, 2]], T[:, [2, 0]]]); lati = np.unique(np.sort(lati, 1), axis=0); lati = lati[lati[:, 0] != lati[:, 1]]; quanti = np.maximum(np.bincount(lati.reshape(-1), minlength=len(u)), 1)[:, None]
    uno = lambda x: x / np.maximum(np.linalg.norm(x, axis=1, keepdims=True), 1e-9)
    n = uno(n)
    for _ in range(giri):
        s = np.zeros_like(n); np.add.at(s, lati[:, 0], n[lati[:, 1]]); np.add.at(s, lati[:, 1], n[lati[:, 0]]); n = uno(.4 * n + .6 * s / quanti)
    return n[w]
def ritagli(quale):
    """numero del ritaglio della texture, posto sul corpo e verso di ogni punto; ritagli del modello, coi loro vertici"""
    for _, _, nm, of, cs, us in bnd(dcx(open(MODELLO, 'rb').read())[0]):
        if nm.lower().endswith('.flver'): x = B0[of:of + cs]; break
    _, pos, uv, I = [(m[0], *r) for m, *r in U.mesh(x) if m[0] == quale][0]; u = uv[:, :2]
    _, inv = np.unique(np.round(u * 4096).astype(int), axis=0, return_inverse=True); inv = inv.reshape(-1); T = inv[I]; l = np.arange(inv.max() + 1)
    while True:
        p = l.copy(); q = l[T].min(1)
        for k in range(3): np.minimum.at(l, T[:, k], q)
        l = l[l]
        if (l == p).all(): break
    nv = verso(pos, I); M = np.full((L, L), -1); P = np.zeros((L, L, 6)); pos6 = np.concatenate([pos, nv], 1); r = l[T[:, 0]]; r = np.unique(r, return_inverse=True)[1].reshape(-1)
    for n, tri, tu in zip(r, pos6[I], u[I]):
        g = tu * L - .5; a, b = np.floor(g.min(0)).astype(int), np.ceil(g.max(0)).astype(int); X, Y = np.meshgrid(np.arange(a[0], b[0] + 1), np.arange(a[1], b[1] + 1))
        d = np.array([g[1] - g[0], g[2] - g[0]]).T
        if abs(np.linalg.det(d)) < 1e-9: continue
        e = np.stack([X - g[0, 0], Y - g[0, 1]], -1) @ np.linalg.inv(d).T; ok = (e[..., 0] > -.02) & (e[..., 1] > -.02) & (e.sum(-1) < 1.02); xx, yy = X[ok] % L, Y[ok] % L
        M[yy, xx] = n; P[yy, xx] = tri[0] + e[ok][:, :1] * (tri[1] - tri[0]) + e[ok][:, 1:] * (tri[2] - tri[0])
    for _ in range(12):   # attorno ai ritagli: da lontano la texture si legge mischiata coi vicini
        for ax, s in ((0, 1), (0, -1), (1, 1), (1, -1)):
            m = np.roll(M, s, ax); ok = (M < 0) & (m >= 0); M[ok] = m[ok]; P[ok] = np.roll(P, s, ax)[ok]
    return M, P[..., :3], P[..., 3:], [(pos[k], u[k]) for k in (np.unique(I[r == n]) for n in range(r.max() + 1))]
B0 = dcx(open(MODELLO, 'rb').read())[0]
Y, X = np.mgrid[0:L, 0:L] * 2 + 1   # misure prese sulla texture vista a 1024
c = leggi('c0010_a'); lum = c @ [.299, .587, .114]; ciocche = media(lum, 1) - media(lum, 9)   # il confine segue le ciocche del pelo
M, P, G, V = ritagli('body')
presi = lambda *p: np.isin(M, [M[y // 2, x // 2] for x, y in p])
testa, davanti, dietro, coda = (presi(p) for p in ((541, 183), (900, 300), (150, 600), (770, 700)))
corna = [(70, 180), (155, 60), (55, 50), (260, 70), (190, 230), (280, 235), (910, 675), (970, 690), (910, 780), (975, 880), (1005, 767), (1007, 802), (1010, 830), (992, 785), (620, 575), (660, 615)]
dita = [(290, 340), (40, 300), (120, 310), (25, 355), (78, 353), (128, 366), (57, 388), (23, 410), (22, 453), (315, 440), (343, 503), (342, 980)]
bocca = [(642, 330), (640, 460), (676, 460), (698, 460), (615, 460), (25, 780), (40, 900)]
v = {k: np.zeros((L, L)) for k in ('Pelliccia della bestia', 'Zampe e coda', 'Maschera della bestia', 'Cresta', 'Bocca')}
v['Bocca'][presi(*bocca)] = 1
viola = media(((c[..., 0] > 1.35 * c[..., 1]) & (c[..., 2] > 1.02 * c[..., 1])).astype(float), 1); v['Bocca'][testa] = gr(.35, .8, viola)[testa] * (Y > 235)[testa]
# maschera: piena al centro, si perde nel pelo lungo i raggi chiari e scende sul muso
r = np.hypot((X - 541) / 112, (Y - 183) / np.where(Y < 183, 118, 100)) - 2.6 * ciocche
muso = gr(372, 262, Y) * gr(74, 26, abs(X - 541)) * (Y > 183)
v['Maschera della bestia'][testa] = np.maximum(gr(1.62, .88, r), muso)[testa]
# zampe: scuriscono scendendo verso i piedi, la coda verso la punta
v['Zampe e coda'][presi(*dita)] = 1
for s, a, b, q in ((davanti, 1.75, .85, P[..., 1]), (dietro, 1.25, .35, P[..., 1]), (coda, 3.4, 5.2, P[..., 2])): v['Zampe e coda'][s] = gr(a, b, q + 2.2 * ciocche * np.sign(b - a) * -1)[s]
# corna: alla base prendono il colore della pelle a cui sono attaccate, maschera o pelo
pelle, dove = (np.concatenate([V[M[y // 2, x // 2]][k] for x, y in ((541, 183), (900, 300), (150, 600), (770, 700), (480, 800))]) for k in (0, 1))
vicina = v['Maschera della bestia'][tuple((dove[:, ::-1] % 1 * L).astype(int).T)]
for x, y in corna:
    s = presi((x, y)); q = P[s]; d = np.array([((q - p) ** 2).sum(1) for p in pelle]); k = d.argmin(0); d = np.sqrt(d.min(0)); w = gr(0, .3 * max(d.max(), 1e-3), d + 1.2 * ciocche[s] * d.max())
    v['Cresta'][s] = w; v['Maschera della bestia'][s] = (1 - w) * vicina[k]
# dove due zone si sovrappongono (labbra e muso) si dividono il punto
troppo = np.maximum(sum(v[k] for k in list(v)[1:]), 1)
for k in list(v)[1:]: v[k] = v[k] / troppo
# il corpo sfuma: dorso scuro, petto e ventre chiari, con le ciocche che entrano l'una nell'altro; sulle zampe conta anche il lato esterno
su = .78 * G[..., 1] + .38 * G[..., 2] + .22 * G[..., 0] * np.sign(P[..., 0]) + 2.4 * ciocche
libero = np.clip(1 - sum(v[k] for k in list(v)[1:]), 0, 1)
v['Dorso'] = gr(.12, .92, su) * libero; v['Petto e ventre'] = gr(-.02, -.72, su) * libero
altri = sum(v[k] for k in list(v)[1:]); v['Pelliccia della bestia'] = np.clip(1 - altri, 0, 1)
# corno grande: i due lati sono strisce, scure alla radice e d'osso alla punta
s = leggi('c0010_shoulder_horn_a'); S, Q, _, _ = ritagli('arts'); radice = gr(-.15, .5, Q[..., 1])
sl = s @ [.299, .587, .114]; squame = (S < 0) & (Y > 440); g = np.where(squame, 1, np.where(S < 0, 0, np.clip(radice + 1.5 * (media(sl, 9) - media(sl, 1)), 0, 1)))
def riga(nome, col, voci):
    global B
    da = len(B); B += mappe.scrivi_sfumata(voci.values())
    # il colore di partenza e' quello dei punti chiari: il colore scelto si vede li', e solchi e ombre restano piu' scuri
    q = {}; l = col @ [.299, .587, .114]
    for k, p in voci.items():
        s = p > .5; m = s & (l >= np.quantile(l[s], .6)); q[k] = col[m].mean(0)
    return [nome, f'{da}s', [f'{k}|Z-|' + '%02x%02x%02x' % tuple(int(round(255 * x)) for x in q[k]) for k in voci]]
B = bytearray(open(BIN, 'rb').read()); righe = [x for x in mappe.righe(TXT) if not x[0].startswith('c0010')]
righe += [riga('c0010_a', c, {k: np.where(M >= 0, x, k == 'Pelliccia della bestia') for k, x in v.items()}), riga('c0010_shoulder_horn_a', s, {'Corna': 1 - g, 'Base delle corna': g}), ['c0010_fur_a', '-', ['Criniera|Z-|66533a']]]
print('byte di zone.bin:', mappe.salva(TXT, BIN, righe, B)); print(*righe[-3:], sep='\n')
