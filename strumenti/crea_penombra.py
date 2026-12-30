"""Fa i simboli della Penombra pronti per la scheda video, dalle immagini in skin-mod/dati/penombra.

uso: python crea_penombra.py CARTELLA_IMMAGINI PENOMBRA_BIN EMBLEMI_BIN
  1.png ... 5.png i gradi, 6.png quello dei 9999 punti: 256x248, per la finestra dell'arena, uno dopo l'altro in BC3.
  grande_1.png ... grande_6.png: 332x332, al posto degli emblemi della Profondita' a fine partita, in BC7.
Sono PNG a 8 bit, colori e trasparenza."""
import multiprocessing, struct, sys, zlib
QUANTI, LARGA, ALTA, GRANDE = 6, 256, 248, 332


def leggi(p, LARGA, ALTA):
    b = open(p, 'rb').read(); assert b[:8] == b'\x89PNG\r\n\x1a\n', p
    o, dati = 8, b''
    while o < len(b):
        n, che = struct.unpack_from('>I4s', b, o); c = b[o + 8:o + 8 + n]; o += 12 + n
        if che == b'IHDR': assert struct.unpack('>IIBBBBB', c) == (LARGA, ALTA, 8, 6, 0, 0, 0), (p, c)
        elif che == b'IDAT': dati += c
    d, passo, righe, su = zlib.decompress(dati), LARGA * 4, [], bytes(LARGA * 4)
    for y in range(ALTA):
        f, r = d[y * (passo + 1)], bytearray(d[y * (passo + 1) + 1:(y + 1) * (passo + 1)])
        for i in range(passo):
            a, c = (r[i - 4], su[i - 4]) if i > 3 else (0, 0); q = su[i]
            if f == 1: r[i] = r[i] + a & 255
            elif f == 2: r[i] = r[i] + q & 255
            elif f == 3: r[i] = r[i] + (a + q) // 2 & 255
            elif f == 4:
                t = a + q - c; s = (abs(t - a), abs(t - q), abs(t - c))
                r[i] = r[i] + (a if s[0] <= s[1] and s[0] <= s[2] else q if s[1] <= s[2] else c) & 255
        righe.append(r); su = r
    return righe


def corto(c): return round(c[0] * 31 / 255) << 11 | round(c[1] * 63 / 255) << 5 | round(c[2] * 31 / 255)
def lungo(v): return (v >> 11) * 255 / 31, (v >> 5 & 63) * 255 / 63, (v & 31) * 255 / 31


def blocco(px):
    """Sedici punti (r, g, b, trasparenza) in sedici byte."""
    A = [p[3] for p in px]; a, z = max(A), min(A)
    scala = [a, z] + [((7 - i) * a + i * z) / 7 for i in range(1, 7)] if a > z else [a]
    ia = sum(min(range(len(scala)), key=lambda k: abs(scala[k] - v)) << 3 * i for i, v in enumerate(A))
    # i colori lungo la direzione in cui cambiano di piu'; quelli invisibili non contano
    V = [p[:3] for p in px if p[3]] or [(0, 0, 0)]; m = [sum(v[c] for v in V) / len(V) for c in range(3)]
    C = [[sum((v[i] - m[i]) * (v[j] - m[j]) for v in V) for j in range(3)] for i in range(3)]; d = [1.0, 1.0, 1.0]
    for _ in range(8):
        d = [sum(C[i][j] * d[j] for j in range(3)) for i in range(3)]; n = max(map(abs, d)) or 1.0; d = [x / n for x in d]
    q = sum(x * x for x in d) or 1.0; t = [sum((v[c] - m[c]) * d[c] for c in range(3)) / q for v in V]
    stretto = (max(t) - min(t)) / 16
    capi = [corto([min(255, max(0, m[c] + k * d[c])) for c in range(3)]) for k in (max(t) - stretto, min(t) + stretto)]
    capi.sort(reverse=True); x, y = map(lungo, capi)
    tav = [x, y, *(tuple((x[c] * (2 - k) + y[c] * (1 + k)) / 3 for c in range(3)) for k in (0, 1))]
    ic = 0 if capi[0] == capi[1] else sum(min(range(4), key=lambda k: sum((tav[k][c] - p[c]) ** 2 for c in range(3))) << 2 * i for i, p in enumerate(px))
    return bytes((a, z)) + ia.to_bytes(6, 'little') + struct.pack('<HHI', *capi, ic)


PESI = 0, 4, 9, 13, 17, 21, 26, 30, 34, 38, 43, 47, 51, 55, 60, 64


def blocco7(px):
    """Lo stesso in BC7, modo 6: due colori con trasparenza e sedici gradini in mezzo."""
    if not any(p[3] for p in px): px = [(0, 0, 0, 0)] * 16
    # il colore dei punti invisibili non conta: prende quello degli altri
    V = [p for p in px if p[3]] or px; m = [sum(v[c] for v in V) / len(V) for c in range(4)]
    P = [p if p[3] else (*m[:3], 0) for p in px]; m = [sum(p[c] for p in P) / 16 for c in range(4)]
    C = [[sum((p[i] - m[i]) * (p[j] - m[j]) for p in P) for j in range(4)] for i in range(4)]; d = [1.0, 1.01, 1.02, 1.03]
    for _ in range(8):
        d = [sum(C[i][j] * d[j] for j in range(4)) for i in range(4)]; n = max(map(abs, d)) or 1.0; d = [x / n for x in d]
    q = sum(x * x for x in d) or 1.0; t = [sum((p[c] - m[c]) * d[c] for c in range(4)) / q for p in P]
    capi = []
    for k in (min(t), max(t)):
        v = [min(255, max(0, m[c] + k * d[c])) for c in range(4)]
        # sette bit per colore, e l'ultimo in comune: quello che sbaglia meno
        capi.append(min(((b, [min(127, max(0, round((x - b) / 2))) for x in v]) for b in (0, 1)), key=lambda e: sum((2 * a + e[0] - x) ** 2 for a, x in zip(e[1], v))))
    a, z = ([2 * x + b for x in v] for b, v in capi)
    tav = [[(a[c] * (64 - w) + z[c] * w + 32) >> 6 for c in range(4)] for w in PESI]
    I = [min(range(16), key=lambda k: sum((tav[k][c] - p[c]) ** 2 for c in range(4))) for p in P]
    if I[0] > 7: capi.reverse(); I = [15 - i for i in I]
    n, su = 1 << 6, 7
    for c in range(4):
        for _, v in capi: n |= v[c] << su; su += 7
    for b, _ in capi: n |= b << su; su += 1
    for k, i in enumerate(I): n |= i << su; su += 4 if k else 3
    return n.to_bytes(16, 'little')


def immagine(cosa):
    p, l, a, fai = cosa; R = leggi(p, l, a)
    return b''.join(fai([tuple(R[y + j][(x + i) * 4:(x + i) * 4 + 4]) for j in range(4) for i in range(4)]) for y in range(0, a, 4) for x in range(0, l, 4))


if __name__ == '__main__':
    da, piccoli, grandi = sys.argv[1:]
    with multiprocessing.Pool(6) as m:
        for uscita, nome, l, a, fai in (piccoli, '{}', LARGA, ALTA, blocco), (grandi, 'grande_{}', GRANDE, GRANDE, blocco7):
            fuori = b''.join(m.map(immagine, [(f'{da}/{nome.format(g + 1)}.png', l, a, fai) for g in range(QUANTI)]))
            assert len(fuori) == l * a * QUANTI
            open(uscita, 'wb').write(fuori); print(uscita, len(fuori), 'byte')
