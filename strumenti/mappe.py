"""Lettura e scrittura di zone.txt e zone.bin, usate dagli altri strumenti delle zone.

zone.txt: una riga per texture, con tabulazioni: nome, dove comincia la mappa in zone.bin (- = tutta una zona), poi le zone.
zone.bin: mappe 512x512. Normale: per ogni riga quanti tratti (255 = uguale alla riga sopra), poi zona e lunghezza (u8, u16).
Sfumata (il posto finisce con s): un disegno per zona, da 0 a 31, scritto come coppie valore e quante volte."""
import struct
import numpy as np
L = 512
def righe(f):
    """[nome, posto, zone] di ogni texture, nell'ordine del file"""
    return [(lambda x: [x[0], x[1], x[2:]])(r.split('\t')) for r in open(f, encoding='utf8').read().splitlines()]
def leggi(B, o):
    """la mappa che comincia in o e dove finisce"""
    M = np.empty((L, L), 'u1')
    for y in range(L):
        n = B[o]; o += 1
        if n == 255: M[y] = M[y - 1]; continue
        x = 0
        for _ in range(n): z, k = struct.unpack('<BH', B[o:o + 3]); o += 3; M[y, x:x + k] = z; x += k
        assert x == L, 'mappa rovinata'
    return M, o
def scrivi(m):
    s, p = b'', None
    for r in m:
        t = np.flatnonzero(np.diff(r)) + 1; a, b = [0, *t], [*t, L]; assert len(a) < 255
        q = bytes([len(a)]) + b''.join(struct.pack('<BH', int(r[i]), int(j - i)) for i, j in zip(a, b)); s += b'\xff' if q == p else q; p = q
    return s
def scrivi_sfumata(strati):
    s = bytearray()
    for p in strati:
        z = np.round(np.clip(p, 0, 1) * 31).astype('u1').reshape(-1); t = np.flatnonzero(np.diff(z)) + 1
        for a, b in zip([0, *t], [*t, z.size]):
            while a < b: n = min(255, b - a); s += bytes([z[a], n]); a += n
    return bytes(s)
def fine_sfumata(B, o, zone):
    punti = zone * L * L
    while punti > 0: punti -= B[o + 1]; o += 2
    assert punti == 0, 'mappa sfumata rovinata'; return o
def senza_vuote(R, B):
    """toglie le zone rimaste senza neanche un punto (il sangue non ne ha mai: copre le altre)"""
    B = bytearray(B)
    for r in R:
        if r[1] == '-' or r[1].endswith('s'): continue
        M = leggi(B, int(r[1]))[0]; ci = [i for i, z in enumerate(r[2]) if (M == i).any() or z.split('|')[1][0] == 'S']
        if len(ci) == len(r[2]): continue
        nuovo = np.zeros(256, 'u1'); nuovo[ci] = range(len(ci)); r[2] = [r[2][i] for i in ci]; r[1] = str(len(B)) if len(ci) > 1 else '-'; B += scrivi(nuovo[M])
    return R, B
def salva(txt, bin_, R, B):
    """scrive i due file tenendo in zone.bin solo le mappe usate, una volta sola se sono uguali"""
    C, viste = bytearray(), {}
    for r in R:
        if r[1] == '-': continue
        s = r[1].endswith('s'); o = int(r[1].rstrip('s')); d = bytes(B[o:fine_sfumata(B, o, len(r[2])) if s else leggi(B, o)[1]])
        if d not in viste: viste[d] = len(C); C += d
        r[1] = f"{viste[d]}{'s' if s else ''}"
    open(txt, 'w', encoding='utf8', newline='\n').write('\n'.join('\t'.join([r[0], r[1], *r[2]]) for r in R) + '\n'); open(bin_, 'wb').write(C)
    return len(C)
