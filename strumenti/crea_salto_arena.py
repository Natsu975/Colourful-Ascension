"""Crea gli eventi del salto al Colosseo comandato dal menu Arena.

uso: python crea_salto_arena.py CARTELLA_GIOCO DAYBREAK ORIGINALI ARENA_PROVA USCITA
  CARTELLA_GIOCO  quella con oo2core_9_win64.dll
  DAYBREAK        cartella di Daybreak (si legge mod/event/common.emevd.dcx)
  ORIGINALI       m12_00_00_00.emevd.dcx preso dagli archivi del gioco
  ARENA_PROVA     cartella "arena" della prova di kyrei71 (Colosseo e boss)
  USCITA          cartella da caricare con me3
Interruttori (nessun evento di Daybreak li usa): 7560 lo tiene la mod sul PC di chi ha premuto Avvia nell'arena;
7525 lo accende il suo gioco e vale per tutto il gruppo. Senza 7525 il giorno 3 resta quello normale.
"""
import ctypes as C, os, struct, sys, zlib

MENU, ARENA, SALTO, FINE, DENTRO = 7560, 7525, 7523, 7510, 9052


def apri(p, oodle):
    d = open(p, 'rb').read()
    assert d[:4] == b'DCX\0', p
    i = d.index(b'DCS\0')
    n, c = struct.unpack('>II', d[i + 4:i + 12])
    j = d.index(b'DCA\0')
    j += struct.unpack('>I', d[j + 4:j + 8])[0]
    s = d[j:j + c]
    if b'DFLT' in d[:j]:
        r = zlib.decompress(s)
    else:
        o = C.WinDLL(oodle)
        b = C.create_string_buffer(n)
        assert o.OodleLZ_Decompress(s, C.c_size_t(len(s)), b, C.c_size_t(n), 1, 0, 0, None, C.c_size_t(0), None, None, None, C.c_size_t(0), 3) == n
        r = b.raw
    assert len(r) == n
    return r


def chiudi(d, oodle):
    """DCX Kraken, come gli eventi di Daybreak e del gioco."""
    o = C.WinDLL(oodle)
    o.OodleLZ_Compress.restype = C.c_int64
    b = C.create_string_buffer(len(d) + 0x10000)
    n = o.OodleLZ_Compress(8, d, C.c_int64(len(d)), b, 6, None, None, None, None, C.c_int64(0))
    assert n > 0
    t = b'DCX\0' + struct.pack('>5I', 0x11000, 0x18, 0x24, 0x44, 0x4c) + b'DCS\0' + struct.pack('>II', len(d), n)
    t += b'DCP\0KRAK' + struct.pack('>I', 0x20) + bytes([6]) + bytes(15) + struct.pack('>I', 0x10100) + b'DCA\0' + struct.pack('>I', 8)
    return t + b.raw[:n]


class Eventi:
    """Un file EMEVD: si leggono e riscrivono eventi, istruzioni e parametri; il resto passa com'e'."""

    def __init__(s, d):
        assert d[:4] == b'EVD\0'
        s.testa = d[:16]
        nE, oE, nI, oI, nX, oX, nL, oL, nP, oP, nK, oK, lA, oA, lS, oS = struct.unpack('<16Q', d[16:144])
        assert nX == 0
        s.livelli, s.nL = d[oL:oL + 32 * nL], nL
        s.legati, s.nK = d[oK:oK + 8 * nK], nK
        s.testi = d[oS:oS + lS]
        s.E = {}
        for i in range(nE):
            a, n, io, pn, po, r = struct.unpack('<QQQQqI', d[oE + 48 * i:oE + 48 * i + 44])
            L = []
            for k in range(n):
                b, x, al, ao, liv = struct.unpack('<IIQqq', d[oI + io + 32 * k:oI + io + 32 * k + 32])
                L.append((b, x, d[oA + ao:oA + ao + al] if al else b'', liv))
            P = [struct.unpack('<4Q', d[oP + po + 32 * k:oP + po + 32 * k + 32]) for k in range(pn)]
            assert a not in s.E
            s.E[a] = [r, L, P]

    def scrivi(s):
        ev, ist, par, arg = b'', bytearray(), bytearray(), bytearray()
        for a, (r, L, P) in s.E.items():
            ev += struct.pack('<QQQQqII', a, len(L), len(ist), len(P), len(par) if P else -1, r, 0)
            for b, x, v, liv in L:
                ist += struct.pack('<IIQqq', b, x, len(v), len(arg) if v else -1, liv)
                arg += v
                arg += bytes(-len(arg) % 4)
            for p in P:
                par += struct.pack('<4Q', *p)
        arg += bytes(-len(arg) % 16)
        o = 144
        pezzi, dove = [ev, bytes(ist), s.livelli, bytes(arg), bytes(par), s.legati, s.testi], []
        for p in pezzi:
            o += -o % 16
            dove.append(o)
            o += len(p)
        e, i, l, a, p, k, t = dove
        nI = len(ist) // 32
        d = bytearray(s.testa + struct.pack('<16Q', len(s.E), e, nI, i, 0, l, s.nL, l, len(par) // 32, p, s.nK, k, len(arg), a, len(s.testi), t))
        for q, x in zip(dove, pezzi):
            d += bytes(q - len(d)) + x
        d += bytes(-len(d) % 16)
        struct.pack_into('<I', d, 12, len(d))
        return bytes(d)


def i(b, x, *v):
    return (b, x, b''.join(struct.pack('<f', w) if isinstance(w, float) else bytes(w) if isinstance(w, tuple) else struct.pack('<i', w) for w in v), -1)


def flag(n, acceso):
    return i(3, 0, (0, acceso, 0, 0), n)


def fine_se(n, acceso):
    return i(1003, 2, (0, acceso, 0, 0), n)


def accendi(n):
    return i(2003, 69, 0, n, 1)


SPEDIZIONE = [i(3, 41, (1, 2, 0, 0)), i(0, 0, (0, 1, 1, 0))]
A_TERRA = [flag(9011, 1), flag(9012, 0)]  # 1111 di common: 9012 si spegne quando finisce l'arrivo in volo


def qui(n, acceso):
    """Interruttore solo su questo PC, come fa 1111 (nell'evento serve anche SOLO_QUI)."""
    return i(2003, 66, 0, n, acceso)


SOLO_QUI = i(2000, 2, (0, 0, 0, 0))
COMUNI = {
    # chi ha premuto Avvia nell'arena lo dice a tutto il gruppo
    1290: [fine_se(SALTO, 1), fine_se(FINE, 1), flag(7500, 1), flag(MENU, 1), accendi(ARENA)],
    # poi ognuno salta per conto suo, col passaggio del gioco per il giorno 3. SALTO resta su questo PC: chi non ha la
    # mod non deve finire al giorno 3. In gruppo il resto lo fa l'evento 1200; da soli non parte, quindi si fa qui.
    1291: [SOLO_QUI, fine_se(SALTO, 1), fine_se(FINE, 1), flag(ARENA, 1), flag(7500, 1), *SPEDIZIONE, *A_TERRA, i(1001, 0, 1.0),
           fine_se(SALTO, 1), qui(SALTO, 1), i(3, 6, (2, 4, 0, 0)), i(1000, 1, (2, 0, 2, 0)), accendi(DENTRO), i(2003, 93, 12, 12002310)],
}
# in 1111, appena parte la spedizione: con l'arena il volo d'aquila si salta e risulta gia' finito
SENZA_VOLO = [i(1003, 1, (1, 1, 0, 0), MENU), i(1003, 1, (3, 0, 0, 0), ARENA), qui(9011, 1), qui(9012, 0), i(1000, 4, (0, 0, 0, 0))]


def crea(gioco, daybreak, originali, prova, uscita):
    oo = os.path.join(gioco, 'oo2core_9_win64.dll')
    leggi = lambda p: Eventi(apri(p, oo))
    com, base = leggi(os.path.join(daybreak, 'mod/event/common.emevd.dcx')), leggi(os.path.join(prova, 'event/common.emevd.dcx'))
    # le istruzioni nuove devono essere scritte come quelle gia' viste funzionare
    usate = {(b, x, len(v)) for r, L, P in base.E.values() for b, x, v, _ in L}
    for k, L in COMUNI.items():
        assert k not in com.E
        for b, x, v, _ in L:
            assert (b, x, len(v)) in usate, (k, b, x, len(v))
        com.E[k] = [0, L, []]
        com.E[0][1].append(i(2000, 0, 0, k, 0))
    r, L, P = com.E[1111]
    k = [n for n, x in enumerate(L) if x == flag(7500, 1)]
    volo = [n for n, x in enumerate(L) if x[:2] == (2003, 100)]
    assert len(k) == 1 and volo and k[0] < min(volo) and not P and L[0] == SOLO_QUI
    assert all((b, x, len(v)) in usate for b, x, v, _ in SENZA_VOLO)
    L[k[0] + 1:k[0] + 1] = SENZA_VOLO
    m12, colosseo = leggi(os.path.join(originali, 'm12_00_00_00.emevd.dcx')), leggi(os.path.join(prova, 'event/m12_00_00_00.emevd.dcx'))
    r, L, P = colosseo.E[12002001]
    assert not P and not m12.E[12002001][2] and not m12.E[12002099][2]
    m12.E[12002005] = [r, [fine_se(ARENA, 0)] + L, []]
    m12.E[12002001][1].insert(0, fine_se(ARENA, 1))
    # chi rientra a combattimento gia' iniziato
    r, L, _ = m12.E[12002099]
    porte = [n for n, x in enumerate(L) if x[:2] == (2003, 93)]
    assert len(porte) == 4
    m12.E[12002006] = [r, [fine_se(ARENA, 0)] + [i(2003, 93, (13, 20, 0, 0), 13202200) if n in porte else x for n, x in enumerate(L)], []]
    L.insert(0, fine_se(ARENA, 1))
    for k in (12002005, 12002006):
        m12.E[0][1].append(i(2000, 0, 0, k, 0))
    fuori = {'event/common.emevd.dcx': chiudi(com.scrivi(), oo), 'event/m12_00_00_00.emevd.dcx': chiudi(m12.scrivi(), oo)}
    for f in ('event/m13_20_00_00.emevd.dcx', 'map/mapstudio/m13_20_00_00.msb.dcx'):
        fuori[f] = open(os.path.join(prova, f), 'rb').read()
    for f, d in fuori.items():
        p = os.path.join(uscita, f)
        os.makedirs(os.path.dirname(p), exist_ok=True)
        open(p, 'wb').write(d)
        # riletto deve essere quello voluto
        if f.startswith('event/') and 'm13' not in f:
            t = leggi(p)
            v = com if 'common' in f else m12
            assert t.E == v.E and list(t.E) == list(v.E) and (t.livelli, t.legati, t.testi) == (v.livelli, v.legati, v.testi)
        print(f, len(d))


if __name__ == '__main__':
    crea(*sys.argv[1:6])
