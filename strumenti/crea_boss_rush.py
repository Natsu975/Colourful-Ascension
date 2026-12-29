"""Crea il Colosseo del Boss Rush: tre boss nella stessa mappa, accesi uno dopo l'altro.

uso: python crea_boss_rush.py CARTELLA_GIOCO DAYBREAK ARENA_PROVA USCITA
  CARTELLA_GIOCO  quella con oo2core_9_win64.dll
  DAYBREAK        cartella di Daybreak (si legge mod/event/common_func.emevd.dcx)
  ARENA_PROVA     cartella "arena" della prova di kyrei71 (Colosseo con un boss solo)
  USCITA          vi crea solo/ (Colosseo dell'arena, com'e') e rush/, da mettere in "Italiano e reliquie/arena/colosseo"

La mod parte sempre da questi due modelli e scrive in skin/mod/ quello che serve per la partita (skin-mod/src/boss.rs).
Nei modelli del Boss Rush i tre boss sono segnaposti: modelli SEGNAPOSTI e nomi NOMI, che la mod cambia prima di partire.
Interruttori: 7587 caduto il primo boss, 7588 il secondo (per tutto il gruppo). Il terzo chiude la partita come nell'arena.
"""
import os, struct, sys
from crea_salto_arena import Eventi, accendi, apri, chiudi, fine_se, flag, i, se_spento_salta

BOSS = (13200810, 13200811, 13200812)
SEGNAPOSTI = ('c2130', 'c2140', 'c2190')
NOMI = (990000001, 990000002, 990000003)
CADUTI = (7587, 7588)
INIZIO, FINE = 7511, 7512
MUSICA = 100500
PAUSA = 30.0
BASTA = i(1000, 4, (0, 0, 0, 0))
MAPPA, EVENTI = 'm13_20_00_00.msb.dcx', 'm13_20_00_00.emevd.dcx'


def smonta(b):
    """Sezioni della mappa: versione, nome, voci. Ogni voce ha dentro solo posizioni sue."""
    q, S = 16, []
    while q:
        v, c, no = struct.unpack_from('<iiq', b, q)
        of = struct.unpack_from('<%dq' % c, b, q + 16)
        e = no
        while b[e:e + 2] != b'\0\0':
            e += 2
        S.append((v, b[no:e + 2], of[:-1], q))
        q = of[-1]
    fuori = []
    for k, (v, n, of, _) in enumerate(S):
        li = list(of) + [S[k + 1][3] if k + 1 < len(S) else len(b)]
        assert li == sorted(li)
        fuori.append([v, n, [b[x:y] for x, y in zip(li, li[1:])]])
    return b[:16], fuori


def monta(testa, S):
    o, prec = bytearray(testa), None
    for v, n, voci in S:
        o += bytes(-len(o) % 8)
        q = len(o)
        if prec is not None:
            struct.pack_into('<q', o, prec, q)
        o += struct.pack('<iiq', v, len(voci) + 1, q + 16 + 8 * (len(voci) + 1))
        tab = len(o)
        o += bytes(8 * (len(voci) + 1)) + n
        o += bytes(-len(o) % 8)
        for k, x in enumerate(voci):
            struct.pack_into('<q', o, tab + 8 * k, len(o))
            o += x
        prec = tab + 8 * len(voci)
    return bytes(o)


def cambia(x, prima, dopo):
    a, b = prima.encode('utf-16le'), dopo.encode('utf-16le')
    assert len(a) == len(b) and a in x
    return x.replace(a, b)


def mappa(b):
    testa, S = smonta(b)
    assert monta(testa, S) == b, 'la mappa rimontata non e\' uguale'
    T = {n.decode('utf-16le')[:-1]: v for _, n, v in S}
    M, P = T['MODEL_PARAM_ST'], T['PARTS_PARAM_ST']
    ig, qg = (lambda x, o: struct.unpack_from('<i', x, o)[0]), (lambda x, o: struct.unpack_from('<q', x, o)[0])
    nome = lambda x: x[qg(x, 0):].decode('utf-16le', 'ignore').split('\0')[0]
    chi = lambda x: ig(x, qg(x, 96))
    n0 = next(k for k, x in enumerate(P) if ig(x, 12) == 2 and chi(x) == BOSS[0])
    di_prima, casa = nome(P[n0]).split('_')[0], ig(P[n0], 20)
    assert nome(M[casa]) == di_prima and sum(ig(x, 20) == casa for x in P) == 1
    # due modelli in piu' dopo gli altri mostri: quelli che seguono scalano
    nemici = sum(ig(x, 8) == 2 for x in M)
    assert all(ig(x, 8) == 2 for x in M[:nemici])
    nuovi = []
    for k in (1, 2):
        x = bytearray(cambia(M[casa], di_prima, SEGNAPOSTI[k]))
        struct.pack_into('<i', x, 12, nemici + k - 1)
        nuovi.append(bytes(x))
    M[casa] = cambia(M[casa], di_prima, SEGNAPOSTI[0])
    M[nemici:nemici] = nuovi
    # due mostri in piu', uguali al nostro; chi indica una parte per numero scala anche lui
    pos = sum(ig(x, 12) == 2 for x in P)
    assert all(ig(x, 12) == 2 for x in P[:pos]) and n0 == pos - 1
    for j, x in enumerate(P):
        x = bytearray(x)
        if ig(x, 20) >= nemici:
            struct.pack_into('<i', x, 20, ig(x, 20) + 2)
        t = qg(x, 104)
        for o in {2: (28,), 13: (68, 76)}.get(ig(x, 12), ()):
            if ig(x, t + o) >= pos:
                struct.pack_into('<i', x, t + o, ig(x, t + o) + 2)
        P[j] = bytes(x)
    tre = []
    for k in range(3):
        x = bytearray(P[n0])
        vecchio = nome(P[n0])
        x = bytearray(cambia(bytes(x), vecchio, '%s_%d' % (SEGNAPOSTI[k], 9050 + k)))
        struct.pack_into('<i', x, 8, 9050 + k)
        struct.pack_into('<2i', x, 16, pos - 1 + k, casa if k == 0 else nemici + k - 1)
        struct.pack_into('<i', x, qg(x, 96), BOSS[k])
        tre.append(bytes(x))
    P[n0:pos] = tre
    r = monta(testa, S)
    assert monta(*smonta(r)) == r
    return r


def comune(posto, evento, *v):
    return i(2000, 6, posto, evento, *v)


def eventi(d, func):
    """Dagli eventi del Colosseo con un boss solo a tre boss, uno dopo l'altro."""
    E = d.E
    zero, comparsa, spenti, buio = 0, 13202595, 13202596, 13202599
    vecchio = struct.unpack('<5i', next(v for b, x, v, _ in E[zero][1] if (b, x) == (2000, 6) and struct.unpack_from('<i', v, 4)[0] == 90075901))[4]
    nome = lambda L, a, b: [(x[0], x[1], x[2].replace(struct.pack('<i', a), struct.pack('<i', b)), x[3]) for x in L]
    # il primo boss resta quello dell'arena, ma e' caduto quando si accende 7587
    E[comparsa][1] = nome(E[comparsa][1], vecchio, NOMI[0])
    b, x, v, l = E[comparsa][1][0]
    assert (b, x, struct.unpack_from('<i', v, 4)[0]) == (1003, 1, FINE)
    E[comparsa][1][0] = se_spento_salta(CADUTI[0], 2)
    # chi chiude la partita e' il terzo
    L = []
    for q in E[zero][1]:
        if q[:2] == (2000, 6):
            a = struct.unpack('<%di' % (len(q[2]) // 4), q[2])
            if a[1] == 90075901:
                q = comune(0, 90075901, BOSS[2], MUSICA, NOMI[2])
            elif a[1] == 90015012:
                L += [comune(k, 90015012, BOSS[k], (INIZIO, *CADUTI)[k]) for k in range(3)]
                continue
        L.append(q)
    per_ognuno = lambda c: [(2004, x, struct.pack('<2i', c, v), -1) for x, v in ((35, 1), (34, 1), (30, 0))]
    for c in BOSS[1:]:
        E[buio][1] += [i(2004, 5, c, 0), i(2004, 1, c, 0)]
        E[spenti][1] += per_ognuno(c)
    for k in (0, 1):
        caduto, arriva = 13202600 + k, 13202610 + k
        assert not {caduto, arriva} & set(E)
        prima = [flag(CADUTI[k - 1], 1)] if k else []
        # cade il boss: scritta, fine della musica e della barra, e lo si dice a tutti
        E[caduto] = [1, [fine_se(CADUTI[k], 1), *prima, i(4, 2, 0, BOSS[k], 0, 0.0, 0, 1.0), i(1001, 0, 5.0),
                         i(2010, 2, 0, 5, 888880000), i(2007, 19, 1020), i(2010, 10, MUSICA, -1),
                         i(2003, 11, 0, BOSS[k], 0, NOMI[k]), i(2003, 102, 0, -1, 0), accendi(CADUTI[k])], []]
        c, n = BOSS[k + 1], NOMI[k + 1]
        vivo = [i(2004, 5, c, 1), i(2004, 1, c, 1), i(2010, 10, MUSICA, 0), i(2003, 102, 0, n, 0), i(2003, 102, 1, n, c)]
        barra = i(2003, 11, 1, c, 0, n)
        gia_caduto = CADUTI[k + 1] if k == 0 else FINE
        subito = [*vivo, barra, BASTA]
        # vita e ampolle come dopo un boss notturno, il tempo di raccogliere, poi il prossimo
        E[arriva] = [1, [se_spento_salta(gia_caduto, 2), i(2004, 4, c, 0), BASTA,
                         se_spento_salta(CADUTI[k], len(subito)), *subito,
                         i(2004, 5, c, 0), i(2004, 1, c, 0),
                         flag(CADUTI[k], 1), i(2004, 8, 20000, 102121), i(1001, 0, 0.1), i(2004, 47),
                         i(1001, 0, PAUSA), i(2006, 3, 2, c, 900, 690050), i(1001, 0, 2.5),
                         *vivo, i(1001, 0, 2.0), barra], []]
        L += [i(2000, 0, 0, caduto, 0), i(2000, 0, 0, arriva, 0)]
    E[zero][1] = L
    # istruzioni solo di forme gia' usate dal gioco o da Daybreak
    vere = {(b, x, len(v)) for r, I, P in func.E.values() for b, x, v, _ in I}
    for k in (13202600, 13202601, 13202610, 13202611):
        for b, x, v, _ in E[k][1]:
            assert (b, x, len(v)) in vere, (k, b, x, len(v))
    return d


def crea(gioco, daybreak, prova, uscita):
    oo = os.path.join(gioco, 'oo2core_9_win64.dll')
    da = {MAPPA: os.path.join(prova, 'map/mapstudio', MAPPA), EVENTI: os.path.join(prova, 'event', EVENTI)}
    func = Eventi(apri(os.path.join(daybreak, 'mod/event/common_func.emevd.dcx'), oo))
    d = eventi(Eventi(apri(da[EVENTI], oo)), func)
    fatti = {'solo/' + k: open(p, 'rb').read() for k, p in da.items()}
    fatti['rush/' + MAPPA] = chiudi(mappa(apri(da[MAPPA], oo)), oo)
    fatti['rush/' + EVENTI] = chiudi(d.scrivi(), oo)
    for f, x in fatti.items():
        p = os.path.join(uscita, f)
        os.makedirs(os.path.dirname(p), exist_ok=True)
        open(p, 'wb').write(x)
        print(f, len(x))
    t = Eventi(apri(os.path.join(uscita, 'rush', EVENTI), oo))
    assert t.E == d.E and list(t.E) == list(d.E)


if __name__ == '__main__':
    if len(sys.argv) != 5:
        sys.exit(__doc__)
    crea(*sys.argv[1:5])
