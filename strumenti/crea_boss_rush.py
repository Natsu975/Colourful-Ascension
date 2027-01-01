"""Crea il Colosseo del Boss Rush: due giorni da tre boss nella stessa mappa, accesi uno dopo l'altro, poi si passa dal
Signore della Notte.

uso: python crea_boss_rush.py CARTELLA_GIOCO FILE_DEL_GIOCO ORIGINALI ARENA_PROVA USCITA
  CARTELLA_GIOCO  quella con oo2core_9_win64.dll
  FILE_DEL_GIOCO  cartella coi file presi dagli archivi del gioco (mod/event/common_func.emevd.dcx e i dialoghi in mod/script/talk)
  ORIGINALI       cartella con data2_m12_00_00_00.msb.dcx del gioco (grazia e mercante si copiano da li') e
                  m12_00_00_00.emevd.dcx (il passaggio dal Signore della Notte)
  ARENA_PROVA     cartella "arena" della prova di kyrei71 (Colosseo con un boss solo)
  USCITA          vi crea solo/ (Colosseo dell'arena, com'e') e rush/, da mettere in "Italiano e reliquie/arena/colosseo",
                  e m00_00_00_00.talkesdbnd.dcx, da mettere in "Italiano e reliquie/skin/mod/script/talk"

La mod parte sempre da questi due modelli e scrive in skin/mod/ quello che serve per la partita (skin-mod/src/boss.rs).
Nei modelli del Boss Rush i sei boss sono segnaposti: modelli SEGNAPOSTI e nomi NOMI, che la mod cambia prima di partire.
La grazia sta al centro e non si toglie mai: la mod la spegne quando TREGUA e' spento, cioe' con un boss in campo.
Caduto un boss, per PAUSA secondi, le stanno accanto il mercante (uno scaffale migliore ogni due boss) e il tavolo per
migliorare le armi, ed escono i premi: uno di soli potenziamenti e uno di sole armi, due e uno dopo l'ultimo boss del
giorno. Li danno i personaggi invisibili che il gioco usa per i suoi; cosa c'e' dentro lo decide la mod (premi.rs).
Escono anche in gruppo, a ognuno i suoi: li farebbe saltare SENZA_PREMI, che la mod cambia come i nomi.
Interruttori, per tutto il gruppo: 7587-7592 caduto il primo ... il sesto boss, 7593 tregua.
Dopo il sesto si passa nell'arena del Signore della spedizione, con lo stesso passaggio del giorno 3: la partita la chiude lui.
"""
import os, re, struct, sys
from crea_salto_arena import NERO, SOLO_QUI, Eventi, accendi, apri, chiudi, colosseo_di_prova, fine_se, flag, i, se_acceso_salta, se_spento_salta

BOSS = tuple(range(13200810, 13200816))
AL_GIORNO = 3
SEGNAPOSTI = ('c2130', 'c2140', 'c3250', 'c3470', 'c3010', 'c3050')
NOMI = tuple(range(990000001, 990000007))
CADUTI = tuple(range(7587, 7593))
TREGUA = 7593
# segnaposto dell'interruttore che fa saltare i premi: la mod ci mette 6000, sempre spento
SENZA_PREMI = 990000010
INIZIO, FINE = 7511, 7512
MUSICA = 100500
# secondi di pausa dopo ogni boss: di piu' a fine giorno
PAUSA = (60.0, 60.0, 90.0, 60.0, 60.0, 90.0)
# scritte del gioco: giorno 1, giorno 2, giorno finale
GIORNI = (4099, 4100, 4101)
GRAZIA, OGG_GRAZIA = 13200950, 13201950  # l'oggetto e' il personaggio + 1000, come ovunque nel gioco
MERCANTI, OGG_MERCANTE = (13200960, 13200961, 13200962), 13201960
# schede dei personaggi invisibili che lasciano un premio
ARMI, POTENZIAMENTI = 10000400, 10000410
TAVOLO, OGG_TAVOLO = 13200980, 13201980
# dialogo del mercante, copiato col nostro numero; gli scaffali sono intervalli di ShopLineupParam
DIALOGO, DIALOGHI = 800006000, (800001320, 800011320, 800021320)
# del gioco: poca roba, tutto, tutto con un talismano in piu'
SCAFFALI = ((3000, 3499), (1000, 1499), (5000, 5499))
# i due intervalli scritti nel dialogo del mercante
NEL_DIALOGO = (3000, 3499, 3500, 3999)
# il tavolo e' quello del gioco, col nostro numero
DIALOGO_TAVOLO, DIALOGHI_TAVOLO = 602006000, 602001320
# La grazia del gioco tace quando e' acceso 7525, che per noi vuol dire "arena": la nostra e' la stessa, ma guarda 6000, che
# nei dialoghi del gioco e' sempre spento.
DIALOGO_GRAZIA, DIALOGHI_GRAZIA, ARENA, SEMPRE_SPENTO = 1000, 1001320, 7525, 6000
# Si entra in (0, 19) guardando il centro, dove il pavimento e' piano; i boss arrivano da (0, -16). La grazia sta in mezzo,
# mercante e tavolo dalla parte da cui si entra, girati verso di lei, i premi dall'altra.
DOVE = {GRAZIA: (0.0, -1.83, 0.0, 0.0), **{m: (3.0, -1.83, 2.8, 47.0) for m in MERCANTI}, TAVOLO: (-3.0, -1.83, 2.8, -47.0)}
# un personaggio per premio, cosi' nessuno deve lasciarne due: dopo ogni boss quali, e cosa lasciano
PREMI, LASCIA = [], {}
for _k in range(len(BOSS)):
    _qui = [(POTENZIAMENTI, (-2.4, -1.7, -2.4, 0.0)), (ARMI, (2.4, -1.7, -2.4, 0.0))]
    if (_k + 1) % AL_GIORNO == 0:
        _qui.append((POTENZIAMENTI, (0.0, -1.7, -3.6, 0.0)))
    PREMI.append([])
    for _scheda, _posto in _qui:
        _chi = 13200900 + len(LASCIA)
        PREMI[_k].append(_chi)
        LASCIA[_chi], DOVE[_chi] = _scheda, _posto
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


def mappa(b, m12):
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
    G = {n.decode('utf-16le')[:-1]: v for _, n, v in smonta(m12)[1]}
    gm, gp = {nome(x): x for x in G['MODEL_PARAM_ST']}, {nome(x): x for x in G['PARTS_PARAM_ST']}
    # modelli in piu' dopo gli altri mostri (cinque boss e il personaggio invisibile): quelli che seguono scalano
    altri = len(BOSS) - 1
    nemici = sum(ig(x, 8) == 2 for x in M)
    assert all(ig(x, 8) == 2 for x in M[:nemici])
    nuovi = []
    for k in range(1, len(BOSS)):
        x = bytearray(cambia(M[casa], di_prima, SEGNAPOSTI[k]))
        struct.pack_into('<i', x, 12, nemici + k - 1)
        nuovi.append(bytes(x))
    M[casa] = cambia(M[casa], di_prima, SEGNAPOSTI[0])
    x = bytearray(gm['c1000'])
    struct.pack_into('<i', x, 12, nemici + altri)
    struct.pack_into('<i', x, 24, len(DOVE))
    invisibile = nemici + altri
    M[nemici:nemici] = nuovi + [bytes(x)]
    # mostri in piu'; chi indica una parte per numero scala anche lui
    assert not {OGG_TAVOLO, OGG_MERCANTE, OGG_GRAZIA, *DOVE} & {chi(x) for x in P}
    piu_m, piu_p = altri + 1, altri + len(DOVE)
    pos = sum(ig(x, 12) == 2 for x in P)
    assert all(ig(x, 12) == 2 for x in P[:pos]) and n0 == pos - 1
    for j, x in enumerate(P):
        x = bytearray(x)
        if ig(x, 20) >= nemici:
            struct.pack_into('<i', x, 20, ig(x, 20) + piu_m)
        t = qg(x, 104)
        for o in {2: (28,), 13: (68, 76)}.get(ig(x, 12), ()):
            if ig(x, t + o) >= pos:
                struct.pack_into('<i', x, t + o, ig(x, t + o) + piu_p)
        P[j] = bytes(x)
    tutti = []
    for k in range(len(BOSS)):
        x = bytearray(P[n0])
        vecchio = nome(P[n0])
        x = bytearray(cambia(bytes(x), vecchio, '%s_%d' % (SEGNAPOSTI[k], 9050 + k)))
        struct.pack_into('<i', x, 8, 9050 + k)
        struct.pack_into('<2i', x, 16, pos - 1 + k, casa if k == 0 else nemici + k - 1)
        struct.pack_into('<i', x, qg(x, 96), BOSS[k])
        tutti.append(bytes(x))
    terra = ig(P[n0], qg(P[n0], 104) + 28)
    # grazia, mercanti e premi: il personaggio invisibile della zona prima del Signore, spostato qui
    for k, (chi_e, (px, py, pz, giro)) in enumerate(DOVE.items()):
        x = bytearray(cambia(gp['c1000_9000'], 'c1000_9000', 'c1000_%d' % (9000 + k)))
        struct.pack_into('<i', x, 8, 9000 + k)
        struct.pack_into('<2i', x, 16, pos + altri + k, invisibile)
        struct.pack_into('<6f', x, 32, px, py, pz, 0.0, giro, 0.0)
        struct.pack_into('<i', x, qg(x, 96), chi_e)
        d = qg(x, 104)
        mente, scheda, parla = (1, 10000000, DIALOGHI_GRAZIA)
        if chi_e in MERCANTI:
            parla = DIALOGHI[MERCANTI.index(chi_e)]
        elif chi_e == TAVOLO:
            scheda, parla = 10000010, DIALOGHI_TAVOLO
        elif chi_e in LASCIA:
            mente, scheda, parla = 1000000, LASCIA[chi_e], 0
        struct.pack_into('<3i', x, d + 8, mente, scheda, parla)
        struct.pack_into('<i', x, d + 28, terra)
        tutti.append(bytes(x))
    P[n0:pos] = tutti
    # gli oggetti che si vedono, in fondo: l'ultimo tipo di parti e di modelli
    assert ig(P[-1], 12) == 13 and ig(M[-1], 8) == 10
    modello_esempio = next(x for x in P if ig(x, 12) == 13 and ig(x, qg(x, 104) + 68) > 0)
    for chi_e, da, posto in ((OGG_GRAZIA, 'AEG099_060_9000', GRAZIA), (OGG_MERCANTE, 'AEG576_600_1000', MERCANTI[0]),
                              (OGG_TAVOLO, 'AEG576_601_1000', TAVOLO)):
        m = bytearray(gm[da[:10]])
        struct.pack_into('<i', m, 12, ig(M[-1], 12) + 1)
        struct.pack_into('<i', m, 24, 1)
        x = bytearray(gp[da])
        px, py, pz, giro = DOVE[posto]
        struct.pack_into('<2i', x, 16, ig(P[-1], 16) + 1, len(M))
        struct.pack_into('<6f', x, 32, px, py, pz, 0.0, giro, 0.0)
        struct.pack_into('<i', x, qg(x, 96), chi_e)
        for o in (68, 76):
            if ig(x, qg(x, 104) + o) >= 0:
                struct.pack_into('<i', x, qg(x, 104) + o, ig(modello_esempio, qg(modello_esempio, 104) + o))
        if chi_e == OGG_GRAZIA:
            # quella della zona prima del Signore si vede solo da certi pavimenti, che qui non ci sono: il gioco non la
            # caricava mai, e una grazia che non c'e' non si puo' usare. Si vede come tutti gli altri oggetti del Colosseo
            a, b = qg(x, 80), qg(modello_esempio, 80)
            fine = lambda y: min(v for v in struct.unpack_from('<15q', y, 56) if v > qg(y, 80))
            assert fine(x) - a == fine(modello_esempio) - b == 392 and ig(x, a + 0xc0) == 256 and not any(modello_esempio[b:b + 0xc4])
            x[a:a + 392] = modello_esempio[b:b + 392]
        M.append(bytes(m))
        P.append(bytes(x))
    # ogni parte ha il modello del suo nome, e i numeri di fila nel suo tipo
    for x in P:
        n = nome(x)
        assert n == nome(M[ig(x, 20)]) or n.rsplit('_', 1)[0] == nome(M[ig(x, 20)]), n
    assert len({nome(x) for x in P}) == len(P) and len({nome(x) for x in M}) == len(M)
    r = monta(testa, S)
    assert monta(*smonta(r)) == r
    return r


def comune(posto, evento, *v):
    return i(2000, 6, posto, evento, *v)


def passaggio(m12):
    """Dagli eventi della porta del giorno 3: ognuno va nell'arena del Signore di questa spedizione, che il gioco sa qual e'."""
    L = m12.E[12002099][1]
    da = next(n for n, x in enumerate(L) if x[:2] == (1003, 252))
    porte = [x for x in L[da:] if x[:2] in ((1003, 252), (1000, 103), (1014, x[1]), (2003, 93), (1000, 4)) and x != i(1000, 4, 1)]
    forma = [x[:2] for x in porte]
    assert forma[:4] == [(1003, 252)] * 3 + [(1000, 103)]
    assert forma[4:] == [y for k in range(4) for y in ((1014, k), (2003, 93), (1000, 4))], forma
    return porte


def eventi(d, func, m12):
    """Dagli eventi del Colosseo con un boss solo a due giorni da tre, uno dopo l'altro, e poi il Signore della Notte."""
    E = d.E
    zero, comparsa, spenti, buio = 0, 13202595, 13202596, 13202599
    gia = {struct.unpack_from('<i', v, o)[0] for r, L, P in E.values() for _, _, v, _ in L for o in range(0, len(v) - 3, 4)}
    assert not gia & {*DOVE, *BOSS[1:], *CADUTI, TREGUA, OGG_GRAZIA, OGG_MERCANTE, OGG_TAVOLO}
    vecchio = struct.unpack('<5i', next(v for b, x, v, _ in E[zero][1] if (b, x) == (2000, 6) and struct.unpack_from('<i', v, 4)[0] == 90075901))[4]
    nome = lambda L, a, b: [(x[0], x[1], x[2].replace(struct.pack('<i', a), struct.pack('<i', b)), x[3]) for x in L]
    # il primo boss resta quello dell'arena, ma e' caduto quando si accende 7587
    E[comparsa][1] = nome(E[comparsa][1], vecchio, NOMI[0])
    b, x, v, l = E[comparsa][1][0]
    assert (b, x, struct.unpack_from('<i', v, 4)[0]) == (1003, 1, FINE)
    E[comparsa][1][0] = se_spento_salta(CADUTI[0], 2)
    # riposando alla grazia questi non devono ricominciare: arriverebbe subito il boss dopo
    for k in (comparsa, spenti, buio):
        E[k][0] = 0
    mostra = lambda c, si: [i(2004, 5, c, si)]
    oggetto = lambda a, si: [i(2005, 10, a, si, float(si))]
    spegni = lambda n: i(2003, 69, 0, n, 0)
    # la grazia c'e' da subito, come quelle del gioco
    L = [q for c in (TAVOLO, *MERCANTI) for q in mostra(c, 0)] + oggetto(OGG_MERCANTE, 0) + oggetto(OGG_TAVOLO, 0)
    L += [i(2009, 12, OGG_GRAZIA, 0, 5.0), comune(0, 90015004, OGG_GRAZIA, GRAZIA)]
    for q in E[zero][1]:
        if q[:2] == (2000, 6):
            a = struct.unpack('<%di' % (len(q[2]) // 4), q[2])
            if a[1] == 90075901:
                # chi chiude la partita e' il Signore della Notte, nella sua arena
                continue
            elif a[1] == 90015012:
                # la vita dei boss secondo quanti si e': serve sempre, coi premi non c'entra
                L += [comune(k, 90015012, BOSS[k], (INIZIO, *CADUTI)[k]) for k in range(len(BOSS))]
                continue
        L.append(q)
    per_ognuno = lambda c: [(2004, x, struct.pack('<2i', c, v), -1) for x, v in ((35, 1), (34, 1), (30, 0))]
    for c in BOSS[1:]:
        E[buio][1] += [i(2004, 5, c, 0), i(2004, 1, c, 0)]
        E[spenti][1] += per_ognuno(c)
    nuovi = [13202620, 13202621]
    assert not set(nuovi) & set(E)
    E[13202620] = [0, [SOLO_QUI, fine_se(INIZIO, 1), i(1001, 0, 2.0), i(2007, 19, GIORNI[0])], []]
    # se riposando il gioco rimettesse in piedi i mostri, qui restano spenti tutti tranne il boss in campo
    resta = []
    for k, c in enumerate(BOSS[1:], 1):
        resta += [se_spento_salta(CADUTI[k - 1], 2), se_acceso_salta(TREGUA, 1), se_spento_salta(CADUTI[k], 2), i(2004, 5, c, 0), i(2004, 1, c, 0)]
    E[13202621] = [1, resta, []]
    for k in range(len(BOSS)):
        caduto, arriva = 13202600 + k, 13202610 + k
        assert not {caduto, arriva} & set(E)
        nuovi += [caduto, arriva]
        prima = [flag(CADUTI[k - 1], 1)] if k else []
        # cade il boss: scritta, fine della musica e della barra, e lo si dice a tutti
        E[caduto] = [0, [fine_se(CADUTI[k], 1), *prima, i(4, 2, 0, BOSS[k], 0, 0.0, 0, 1.0), i(1001, 0, 5.0),
                         i(2010, 2, 0, 5, 888880000), i(2007, 19, 1020), i(2010, 10, MUSICA, -1),
                         i(2003, 11, 0, BOSS[k], 0, NOMI[k]), i(2003, 102, 0, -1, 0), accendi(CADUTI[k])], []]
        mercante = MERCANTI[k // 2]
        # vita e ampolle come dopo un boss notturno, poi la pausa. I premi escono dopo che la mod ha deciso cosa c'e' dentro
        pausa = [flag(CADUTI[k], 1), i(2004, 8, 20000, 102121), i(1001, 0, 0.1), i(2004, 47),
                 accendi(TREGUA), i(2006, 3, 0, OGG_GRAZIA, 200, 1060), i(1001, 0, 1.5),
                 *mostra(mercante, 1), *oggetto(OGG_MERCANTE, 1), *mostra(TAVOLO, 1), *oggetto(OGG_TAVOLO, 1),
                 se_acceso_salta(SENZA_PREMI, len(PREMI[k])), *[i(2004, 37, c) for c in PREMI[k]],
                 i(1001, 0, PAUSA[k]), spegni(TREGUA),
                 *mostra(mercante, 0), *oggetto(OGG_MERCANTE, 0), *mostra(TAVOLO, 0), *oggetto(OGG_TAVOLO, 0)]
        giorno, primo = divmod(k + 1, AL_GIORNO)
        if primo == 0:
            pausa += [i(2007, 19, GIORNI[giorno]), i(1001, 0, 4.0)]
        if k + 1 == len(BOSS):
            # schermo nero, il combattimento risulta non ancora cominciato, e via dal Signore
            E[arriva] = [0, [*pausa, NERO, i(1001, 0, 2.0), spegni(INIZIO), *passaggio(m12)], []]
            continue
        c, n = BOSS[k + 1], NOMI[k + 1]
        vivo = [i(2004, 5, c, 1), i(2004, 1, c, 1), i(2010, 10, MUSICA, 0), i(2003, 102, 0, n, 0), i(2003, 102, 1, n, c)]
        barra = i(2003, 11, 1, c, 0, n)
        subito = [*vivo, barra, BASTA]
        E[arriva] = [0, [se_spento_salta(CADUTI[k + 1], 2), i(2004, 4, c, 0), BASTA,
                         se_spento_salta(CADUTI[k], len(subito)), *subito,
                         i(2004, 5, c, 0), i(2004, 1, c, 0), *pausa,
                         i(2006, 3, 2, c, 900, 690050), i(1001, 0, 2.5), *vivo, i(1001, 0, 2.0), barra], []]
    E[zero][1] = L + [i(2000, 0, 0, k, 0) for k in nuovi]
    # istruzioni solo di forme gia' usate dal gioco
    vere = {(b, x, len(v)) for e in (func, m12) for r, I, P in e.E.values() for b, x, v, _ in I}
    for k in nuovi:
        for b, x, v, _ in E[k][1]:
            assert (b, x, len(v)) in vere, (k, b, x, len(v))
    return d


def impronta(nome):
    h = 0
    for c in '/' + nome.replace('\\', '/').lstrip('/').lower():
        h = (h * 37 + ord(c)) & 0xffffffff
    return h


def leggi_bnd(b):
    """Archivio BND4 com'e' nei dialoghi: numero, nome e contenuto."""
    n, h = struct.unpack_from('<i', b, 12)[0], struct.unpack_from('<q', b, 32)[0]
    assert b[:4] == b'BND4' and h == 0x24
    r = []
    for k in range(n):
        lungo, _, da, num, no = struct.unpack_from('<qqIiI', b, 0x48 + k * h)
        e = no
        while b[e:e + 2] != b'\0\0':
            e += 2
        r.append((num, b[no:e].decode('utf-16le'), b[da:da + lungo]))
    return r


def scrivi_bnd(b, voci):
    """Stessa testa di `b`, con queste voci: nomi, indice per impronta e dati si rifanno."""
    pezzo, n = b[0x40:0x48], len(voci)
    o = bytearray(b[:0x40]) + bytes(0x24 * n)
    struct.pack_into('<i', o, 12, n)
    nomi = []
    for _, nome, _ in voci:
        nomi.append(len(o))
        o += nome.encode('utf-16le') + b'\0\0'
    o += bytes(-len(o) % 8)
    gruppi = next(p for p in range(max(2, n // 7), 10 ** 6) if all(p % q for q in range(2, int(p ** .5) + 1)))
    secchi = [sorted((impronta(v[1]), k) for k, v in enumerate(voci) if impronta(v[1]) % gruppi == g) for g in range(gruppi)]
    struct.pack_into('<q', o, 0x38, len(o))
    o += struct.pack('<qi4B', len(o) + 16 + 8 * gruppi, gruppi, 0x10, 8, 8, 0)
    quanti = 0
    for x in secchi:
        o += struct.pack('<ii', len(x), quanti)
        quanti += len(x)
    for x in secchi:
        for h, k in x:
            o += struct.pack('<Ii', h, k)
    struct.pack_into('<q', o, 0x28, len(o))
    for k, (num, _, d) in enumerate(voci):
        o += bytes(-len(o) % 16)
        o[0x40 + 0x24 * k:0x64 + 0x24 * k] = pezzo + struct.pack('<qqIiI', len(d), len(d), len(o), num, nomi[k])
        o += d
    return bytes(o)


def dialoghi(m00, m60):
    """I dialoghi sempre caricati, piu' i nostri: i mercanti (sempre lo stesso, ognuno col suo scaffale), il tavolo e la grazia."""
    voci = leggi_bnd(m00)
    prova = scrivi_bnd(m00, voci)
    assert leggi_bnd(prova) == voci and prova == m00, 'archivio rimontato diverso'
    quello = lambda dove, numero: next(d for _, n, d in dove if n.endswith('t%09d.esd' % numero))
    m60 = leggi_bnd(m60)
    base = quello(m60, DIALOGO)
    cartella = voci[0][1].rsplit('\\', 1)[0]
    numero = lambda v: b'\x82' + struct.pack('<i', v) + b'\xa1'
    assert all(base.count(numero(n)) == 1 for n in NEL_DIALOGO)
    da1, a1, da2, a2 = NEL_DIALOGO
    for parla, (da, a) in zip(DIALOGHI, SCAFFALI, strict=True):
        d = re.sub(b'\x82(....)\xa1', lambda m: numero({da1: da, da2: da, a1: a, a2: a}.get(*struct.unpack('<i', m[1]) * 2)), base, flags=re.S)
        assert len(d) == len(base)
        voci.append((voci[-1][0] + 1, cartella + '\\t%09d.esd' % parla, d))
    grazia, guarda = quello(voci, DIALOGO_GRAZIA), lambda n: b'\x82' + struct.pack('<i', n)
    assert grazia.count(guarda(ARENA)) == 2 and guarda(SEMPRE_SPENTO) in grazia
    for parla, d in ((DIALOGHI_TAVOLO, quello(m60, DIALOGO_TAVOLO)), (DIALOGHI_GRAZIA, grazia.replace(guarda(ARENA), guarda(SEMPRE_SPENTO)))):
        voci.append((voci[-1][0] + 1, cartella + '\\t%09d.esd' % parla, d))
    assert len({n for _, n, _ in voci}) == len(voci) == len({k for k, _, _ in voci})
    r = scrivi_bnd(m00, voci)
    assert leggi_bnd(r) == voci
    return r


def crea(gioco, file, originali, prova, uscita):
    oo = os.path.join(gioco, 'oo2core_9_win64.dll')
    colosseo, da = colosseo_di_prova(prova, oo), os.path.join(prova, 'event', EVENTI)
    func = Eventi(apri(os.path.join(file, 'mod/event/common_func.emevd.dcx'), oo))
    d = eventi(Eventi(apri(da, oo)), func, Eventi(apri(os.path.join(originali, 'm12_00_00_00.emevd.dcx'), oo)))
    fatti = {'solo/' + MAPPA: chiudi(colosseo, oo), 'solo/' + EVENTI: open(da, 'rb').read()}
    fatti['rush/' + MAPPA] = chiudi(mappa(colosseo, apri(os.path.join(originali, 'data2_m12_00_00_00.msb.dcx'), oo)), oo)
    fatti['rush/' + EVENTI] = chiudi(d.scrivi(), oo)
    parla = lambda n: apri(os.path.join(file, 'mod/script/talk', n), oo)
    fatti['m00_00_00_00.talkesdbnd.dcx'] = chiudi(dialoghi(parla('m00_00_00_00.talkesdbnd.dcx'), parla('m60_00_00_00.talkesdbnd.dcx')), oo)
    for f, x in fatti.items():
        p = os.path.join(uscita, f)
        os.makedirs(os.path.dirname(p), exist_ok=True)
        open(p, 'wb').write(x)
        print(f, len(x))
    t = Eventi(apri(os.path.join(uscita, 'rush', EVENTI), oo))
    assert t.E == d.E and list(t.E) == list(d.E)


if __name__ == '__main__':
    if len(sys.argv) != 6:
        sys.exit(__doc__)
    crea(*sys.argv[1:6])
