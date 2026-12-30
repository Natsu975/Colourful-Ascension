"""Crea la torre della Boss Rush: tre piani da tre boss, si sale a piedi, in cima il passaggio dal Signore della Notte.

uso: python crea_torre.py CARTELLA_GIOCO DAYBREAK ORIGINALI ARENA_PROVA USCITA
  gli stessi di crea_boss_rush.py, da lanciare prima; in ORIGINALI servono anche, coi nomi data2_*, i file del gioco:
  - di m13_20_00_00: .nva.dcx, .nvmhktbnd.dcx, e i due indici h13_20_00_00.hkxbhd e l13_20_00_00.hkxbhd
  - di m60_45_36_40: .msb.dcx (i pezzi della torre vera)
  - i .msb.dcx delle mappe in MODELLI_DA (solo per copiare le righe dei modelli)

Fa torre/ e, in solo/, la rete di camminata e gli indici del gioco com'erano: la mod li mette al loro posto prima della partita,
quindi quelli di solo/ vanno anche in skin/mod/map/m13/m13_20_00_00. Si usa solo da soli: in gruppo resta il Colosseo."""
import math, os, struct, sys
import crea_boss_rush as R
from crea_salto_arena import NERO, SOLO_QUI, Eventi, accendi, apri, chiudi, fine_se, flag, i, se_acceso_salta, se_spento_salta
from crea_boss_rush import smonta, monta, cambia, comune, passaggio, SEMPRE_SPENTO, BASTA
MAPPA, EVENTI, NVA, NVM = (('m13_20_00_00' + x) for x in ('.msb.dcx', '.emevd.dcx', '.nva.dcx', '.nvmhktbnd.dcx'))
MODELLI_DA = ('m50_10_00_00.msb.dcx', 'm34_00_00_00.msb.dcx', 'm50_06_00_00.msb.dcx', 'm51_00_00_00.msb.dcx', 'm32_20_00_00.msb.dcx', 'm40_00_00_00.msb.dcx', 'm50_11_00_00.msb.dcx', 'm20_00_00_00.msb.dcx', 'm38_10_00_00.msb.dcx', 'm41_00_00_00.msb.dcx')
COLLISIONI = ('h13_20_00_00.hkxbhd', 'l13_20_00_00.hkxbhd')
# centro dei pezzi del primo piano nella mappa vera; il loro pavimento sta 0.96 sotto (1.35 al centro), quello del Colosseo
# a -0.9: cosi' chi entra, i boss e l'area che fa cominciare il combattimento restano dove sono
CENTRO, ALTO = (-47.898, -590.021, 90.442), 0.06
SCARTO = (-CENTRO[0], ALTO - CENTRO[1], -CENTRO[2])
# quanto sta piu' su ogni piano, e il pavimento del primo: al bordo e nel mezzo
PIANI = (0.0, 31.09, 62.09)
TERRA, CONCA = -0.9, -1.19
ig, qg = (lambda x, o: struct.unpack_from('<i', x, o)[0]), (lambda x, o: struct.unpack_from('<q', x, o)[0])
nome = lambda x: x[qg(x, 0):].decode('utf-16le', 'ignore').split('\0')[0]
sezioni = lambda S: {n.decode('utf-16le')[:-1]: v for _, n, v in S}

# ---- chi c'e' e dove, piano per piano ----
BOSS = tuple(range(13200810, 13200819))
NOMI = tuple(range(990000001, 990000010))
SENZA_PREMI = R.SENZA_PREMI
SEGNAPOSTI = R.SEGNAPOSTI + ('c3100', 'c3150', 'c4720')
CADUTI = (*range(7587, 7593), 7594, 7595, 7597)
TREGUA = 7593
GRAZIE, OGG_GRAZIE = (13200950, 13200951, 13200952), (13201950, 13201951, 13201952)
MERCANTI, OGG_MERCANTI = (13200960, 13200961, 13200962), (13201960, 13201961, 13201962)
TAVOLI, OGG_TAVOLI = (13200980, 13200981, 13200982), (13201980, 13201981, 13201982)
# da che parte si esce da ogni piano (gradi), e da dove si arriva: la torre ha due porte per piano, una di fronte all'altra
ESCE, ENTRA = (120, -168, 120), (0, 12, -60)
# i boss compaiono di fronte a chi entra
DAVANTI = (180, -168, 120)
# secondi fra un boss e l'altro dello stesso piano, e appena arrivati a un piano nuovo
PAUSA, ARRIVO = 40.0, 12.0
giro = lambda a, r, y, piano: (r * math.sin(math.radians(a)), y + PIANI[piano], r * math.cos(math.radians(a)), float(a))


def accanto(a, r, di_lato, piano):
    """A `r` dal centro verso la porta `a`, spostato di lato, girato verso il centro."""
    x, y, z, _ = giro(a, r, TERRA, piano)
    x, z = x + di_lato * math.cos(math.radians(a)), z - di_lato * math.sin(math.radians(a))
    return x, y, z, math.degrees(math.atan2(x, z))


PREMI, LASCIA, DOVE = [], {}, {}
for f in range(3):
    DOVE[GRAZIE[f]] = (0.0, CONCA + PIANI[f], 0.0, 0.0)
    DOVE[MERCANTI[f]] = accanto(ESCE[f], 27.0, -6.0, f)
    DOVE[TAVOLI[f]] = accanto(ESCE[f], 27.0, 6.0, f)
for k in range(9):
    f = k // 3
    qui = [(R.POTENZIAMENTI, (-2.4, CONCA + 0.05 + PIANI[f], -2.4, 0.0)), (R.ARMI, (2.4, CONCA + 0.05 + PIANI[f], -2.4, 0.0))]
    if k == 8:
        qui.append((R.POTENZIAMENTI, (0.0, CONCA + 0.05 + PIANI[f], -3.6, 0.0)))
    PREMI.append([])
    for scheda, posto in qui:
        chi = 13200900 + len(LASCIA)
        PREMI[k].append(chi)
        LASCIA[chi], DOVE[chi] = scheda, posto
# porta: pezzo della torre vera, giro in piu', e l'interruttore che toglie la nebbia
PORTE = {13201990: ('AEG399_001', 120, 0, CADUTI[2]), 13201991: ('AEG399_001', -60, 0, SEMPRE_SPENTO),
         13201992: ('AEG399_001', 12, 1, TREGUA), 13201993: ('AEG399_001', -168, 1, CADUTI[5]),
         13201994: ('AEG399_001', -60, 2, TREGUA), 13201995: ('AEG399_001', 120, 2, CADUTI[8])}
# zone (scatole: centro in basso e misure) e punti dove si torna se si cade di sotto
ZONE = {13202120: ((0.0, 29.0, 0.0), (42.0, 8.0, 42.0)), 13202121: ((0.0, 60.0, 0.0), (42.0, 8.0, 42.0)),
        13202122: ((0.0, 98.0, 0.0), (16.0, 16.0, 16.0)), 13202123: ((0.0, -80.0, 0.0), (500.0, 60.0, 500.0))}
PIANO_2, PIANO_3, CIMA, SOTTO = ZONE
PUNTI = {13202130: giro(180, 14.0, TERRA, 0), 13202131: giro(12, 28.0, TERRA + 0.1, 1), 13202132: giro(-60, 28.0, TERRA + 0.1, 2)}


# ---- le cose a tema, contro il muro: la mod tiene quelle del tema del piano e manda le altre sotto terra ----
# pezzo, grandezza, quanto e' largo, quanto va alzato. Stesso ordine di temi di strumenti/temi_boss.txt
ARREDI = {
    'fuoco': (('AEG350_325', 1.6, 1.8, 0.0), ('AEG023_821', 1.0, 3.0, 0.0), ('AEG003_071', 1.3, 2.4, 0.2), ('AEG350_416', 0.7, 2.6, 0.0),
              ('AEG360_057', 0.8, 2.0, 0.0), ('AEG350_350', 1.0, 0.6, 1.0)),
    'sacro': (('AEG007_310', 0.55, 4.0, 0.0), ('AEG350_430', 1.3, 1.7, 0.0), ('AEG300_005', 1.0, 3.3, 0.0), ('AEG023_862', 1.5, 1.2, 0.0),
              ('AEG007_286', 1.4, 1.1, 0.0), ('AEG007_289', 1.0, 2.9, -0.05)),
    'cristallo': (('AEG355_061', 0.8, 3.4, 0.2), ('AEG355_063', 1.6, 2.9, 0.0), ('AEG355_068', 0.6, 1.5, 0.3), ('AEG004_387', 1.8, 3.2, -0.05),
                  ('AEG004_386', 0.6, 2.5, 0.2)),
    'morte': (('AEG350_360', 1.4, 1.5, 0.0), ('AEG350_433', 1.2, 1.6, 0.0), ('AEG001_421', 0.45, 3.5, 0.1), ('AEG350_434', 1.2, 2.3, 0.0),
              ('AEG023_862', 1.3, 1.1, 0.0), ('AEG350_362', 1.6, 1.3, 0.0), ('AEG023_821', 0.9, 2.7, 0.0)),
    'natura': (('AEG001_420', 0.6, 3.1, 0.1), ('AEG350_423', 1.0, 2.2, 0.0), ('AEG007_289', 1.1, 3.2, -0.05), ('AEG399_600', 0.8, 1.2, 0.3),
               ('AEG001_421', 0.45, 3.5, 0.1)),
    'guerra': (('AEG004_684', 1.2, 2.4, 0.0), ('AEG004_305', 1.2, 2.2, 0.1), ('AEG350_382', 0.9, 3.0, 0.0), ('AEG350_325', 1.3, 1.5, 0.0),
               ('AEG003_063', 0.8, 3.5, 0.0), ('AEG004_683', 1.2, 1.1, 0.0)),
}
TEMI = tuple(ARREDI)
PRIMO_ARREDO, A_TEMA, A_PIANO = 13204000, 100, 20
# due bracieri accesi per piano, accanto al mercante e al tavolo: quelli ci sono sempre
LUCI = [('AEG350_325', 1.5, accanto(ESCE[f], 28.0, lato * 10.0, f)) for f in range(3) for lato in (-1, 1)]
# in cima la porta del Signore della Notte, avvolta dalla sua melma: pezzi veri di quella del giorno 3
CIMA_Y, GIRO_CIMA = 104.4, -119.0
IN_CIMA = [(m, 0.6, (0.0, CIMA_Y + 0.4, 0.0, GIRO_CIMA)) for m in ('AEG576_400', 'AEG576_401')]


def arredi():
    """(pezzo, posto, grandezza, numero) di ogni cosa a tema: intorno al piano ogni 18 gradi, lontano dalle porte."""
    lontano = lambda a, b: abs((a - b + 180) % 360 - 180)
    for t, cose in enumerate(ARREDI.values()):
        for f in range(3):
            angoli = [a for a in range(-180, 180, 18) if lontano(a, ESCE[f]) > 24 and lontano(a, (-60, 12, -60)[f]) > 20]
            assert 13 <= len(angoli) <= A_PIANO, len(angoli)
            for k, a in enumerate(angoli):
                m, scala, largo, su = cose[k % len(cose)]
                x, y, z, g = giro(a, 32.8 - largo / 2, TERRA + su * scala, f)
                yield m, (x, y, z, g + 180), scala, PRIMO_ARREDO + A_TEMA * t + A_PIANO * f + k


def metti_la(x, dove):
    x = bytearray(x)
    struct.pack_into('<6f', x, 32, dove[0], dove[1], dove[2], 0.0, dove[3], 0.0)
    return x


def base(arena, m12):
    """La mappa della Boss Rush di sempre, ma con nove boss e le cose di tre piani."""
    prima = {k: getattr(R, k) for k in ('BOSS', 'SEGNAPOSTI', 'DOVE', 'LASCIA', 'MERCANTI', 'TAVOLO')}
    try:
        R.BOSS, R.SEGNAPOSTI, R.DOVE, R.LASCIA, R.MERCANTI, R.TAVOLO = BOSS, SEGNAPOSTI, DOVE, LASCIA, MERCANTI, TAVOLI[0]
        return R.mappa(arena, m12)
    finally:
        for k, v in prima.items():
            setattr(R, k, v)


def mappa(b, vera, altre):
    testa, S = smonta(b)
    T, G = sezioni(S), sezioni(smonta(vera)[1])
    M, P, Z = T['MODEL_PARAM_ST'], T['PARTS_PARAM_ST'], T['POINT_PARAM_ST']
    gm = {nome(x): x for q in (*altre, vera) for x in sezioni(smonta(q)[1])['MODEL_PARAM_ST']}
    chi = lambda x: ig(x, qg(x, 96))
    esempio = next(x for x in P if nome(x) == 'AEG579_061_1000')
    n = next(k for k, x in enumerate(P) if ig(x, 12) == 13)
    per_chi = {chi(x): k for k, x in enumerate(P) if chi(x)}
    # boss: ognuno al suo piano, di fronte a chi entra
    for k, c in enumerate(BOSS):
        P[per_chi[c]] = bytes(metti_la(P[per_chi[c]], giro(DAVANTI[k // 3], 15.8, TERRA, k // 3)))
    # i tavoli degli altri piani sono come quello del primo
    for c in TAVOLI[1:]:
        x, da = bytearray(P[per_chi[c]]), P[per_chi[TAVOLI[0]]]
        a, z = qg(x, 104), qg(da, 104)
        x[a + 8:a + 20] = da[z + 8:z + 20]
        P[per_chi[c]] = bytes(x)
    # via il Colosseo: restano grazia, mercante e tavolo, uno per piano
    mobili = [x for x in P[n:] if not nome(x).startswith('AEG579')]
    assert [nome(x)[:10] for x in mobili] == ['AEG099_060', 'AEG576_600', 'AEG576_601']
    resto = []
    for x, oggetti, gente in zip(mobili, (OGG_GRAZIE, OGG_MERCANTI, OGG_TAVOLI), (GRAZIE, MERCANTI, TAVOLI)):
        for f in range(3):
            m = nome(x)
            y = metti_la(cambia(x, m, m[:-1] + str(f)), DOVE[gente[f]])
            struct.pack_into('<i', y, 8, int(m[-4:-1] + str(f)))
            struct.pack_into('<i', y, qg(y, 96), oggetti[f])
            resto.append(bytes(y))
    pezzi = []
    for x in G['PARTS_PARAM_ST']:
        p, m = struct.unpack_from('<9f', x, 32), nome(x)
        q = [p[k] + SCARTO[k] for k in range(3)]
        if ig(x, 12) == 13 and m[:6] in ('AEG361', 'AEG360') and -20 < q[1] < 135 and math.hypot(q[0], q[2]) < 75:
            pezzi.append((m, q, p[3:6], p[6:9], 0))
    vere = [struct.unpack_from('<6f', x, 32) for x in G['PARTS_PARAM_ST'] if nome(x).startswith('AEG399_001')]
    vere = [([p[k] + SCARTO[k] for k in range(3)], p[3:6]) for p in vere]
    vere = [(q, r) for q, r in vere if math.hypot(q[0], q[2]) < 66 and -5 < q[1] < 70]
    for k, (c, (m, gradi, f, _)) in enumerate(PORTE.items()):
        quella = lambda v: (v[0][1] - PIANI[f]) ** 2 + (math.degrees(math.atan2(v[0][0], v[0][2])) - gradi) ** 2
        q, r = min(vere, key=quella)
        if quella((q, r)) > 4:
            # la porta del primo piano che nella torre vera e' l'ingresso: come l'uscita, girata di mezzo giro
            q, r = min(vere, key=lambda v: abs(v[0][1]))
            q, r = [-q[0], q[1], -q[2]], (r[0], r[1] + 180, r[2])
        pezzi.append((f'{m}_{9000 + k}', q, r, (1.0,) * 3, c))
    conto = {}
    for m, (x, y, z, g), scala, c in [(m, p, g, 0) for m, g, p in LUCI + IN_CIMA] + list(arredi()):
        conto[m] = conto.get(m, -1) + 1
        pezzi.append((f'{m}_{8000 + conto[m]}', (x, y, z), (0.0, g, 0.0), (scala,) * 3, c))
    pezzi.sort(key=lambda z: z[0])
    # modelli: prima quelli che c'erano (senza Colosseo), poi quelli della torre
    prima = [nome(x) for x in M]
    M[:] = [x for x in M if not nome(x).startswith('AEG579')] + [gm[k] for k in sorted({z[0][:10] for z in pezzi})]
    dove = {nome(x): k for k, x in enumerate(M)}
    fissi = sum(not m.startswith('AEG') for m in prima)
    assert len(dove) == len(M) and [nome(x) for x in M[:fissi]] == prima[:fissi]
    nuove = []
    for m, pos, rot, scala, c in pezzi:
        x = bytearray(cambia(esempio, 'AEG579_061_1000', m))
        struct.pack_into('<i', x, 8, int(m[-4:]))
        struct.pack_into('<9f', x, 32, *pos, *rot, *scala)
        struct.pack_into('<i', x, qg(x, 96), c)
        nuove.append(bytes(x))
    P[n:] = resto + nuove
    for k, x in enumerate(P[n:]):
        x = bytearray(x)
        struct.pack_into('<2i', x, 16, k, dove[nome(x)[:10]])
        P[n + k] = bytes(x)
    k = 0
    for j, x in enumerate(M):
        if ig(x, 8) == 10:
            x = bytearray(x)
            struct.pack_into('<i', x, 12, k)
            struct.pack_into('<i', x, 24, sum(ig(p, 20) == j for p in P))
            M[j], k = bytes(x), k + 1
    zone(Z)
    for x in P:
        assert nome(x) == nome(M[ig(x, 20)]) or nome(x).rsplit('_', 1)[0] == nome(M[ig(x, 20)]), nome(x)
        for o in {2: (28,), 13: (68, 76)}.get(ig(x, 12), ()):
            t = ig(x, qg(x, 104) + o)
            assert t < n, (nome(x), t)
    assert len({nome(x) for x in P}) == len(P)
    tutti = [chi(x) for x in P if chi(x)]
    assert len(set(tutti)) == len(tutti) and {*BOSS, *DOVE, *PORTE, *OGG_GRAZIE, *OGG_MERCANTI, *OGG_TAVOLI} <= set(tutti)
    r = monta(testa, S)
    assert monta(*smonta(r)) == r
    print('pezzi', len(pezzi), 'modelli', len(M), 'parti', len(P))
    return r


CHI_ZONA = lambda x: qg(x, 0x60) or qg(x, 0x58)


def zone(Z):
    """Zone e punti in piu', copiati dall'area che fa cominciare il combattimento e dal punto d'arrivo."""
    def numero(x, v):
        """Dove sta il numero di una zona: l'unico posto dove c'e' quello che gli eventi usano gia'."""
        q = [o for o in range(0x20, len(x) - 3, 4) if ig(x, o) == v]
        assert len(q) == 1, (nome(x), q)
        return q[0]
    area = next(x for x in Z if struct.pack('<i', 13202110) in x)
    punto = next(x for x in Z if struct.pack('<i', 13202100) in x)
    ultimo, conto = max(ig(x, 0x2c) for x in Z), sum(ig(x, 8) == ig(area, 8) for x in Z)
    assert len({ig(x, 0x2c) for x in Z}) == len(Z) and Z[-1] in (area, punto)
    for (c, dati), da in [(z, area) for z in ZONE.items()] + [(z, punto) for z in PUNTI.items()]:
        n, m = numero(da, 13202110 if da is area else 13202100), nome(da)
        x = bytearray(cambia(da, m, m[:-2] + '%02d' % (c % 100)))
        ultimo, conto = ultimo + 1, conto + 1
        struct.pack_into('<i', x, 0x2c, ultimo)
        struct.pack_into('<i', x, 12, conto - 1)
        struct.pack_into('<i', x, n, c)
        if da is area:
            misure = struct.unpack_from('<3f', x, 0x80)
            assert misure == (87.0, 10.0, 20.0), misure
            struct.pack_into('<3f', x, 20, *dati[0])
            struct.pack_into('<3f', x, 0x80, dati[1][0], dati[1][2], dati[1][1])
        else:
            struct.pack_into('<6f', x, 20, *dati[:3], 0.0, dati[3], 0.0)
        Z.append(bytes(x))
    assert len({nome(x) for x in Z}) == len(Z)
    # la scatola delle luci arriva fino in cima
    k = next(k for k, x in enumerate(Z) if nome(x) == 'Env_Box010')
    x = bytearray(Z[k])
    assert struct.unpack_from('<3f', x, 0x88) == (220.0, 220.0, 125.0)
    struct.pack_into('<f', x, 0x90, 175.0)
    Z[k] = bytes(x)


def eventi(d, func, m12):
    """Dagli eventi del Colosseo con un boss solo ai tre piani, e in cima il passaggio dal Signore."""
    E = d.E
    zero, comparsa, spenti, buio = 0, 13202595, 13202596, 13202599
    nostri = {*DOVE, *BOSS[1:], *CADUTI, TREGUA, *OGG_GRAZIE, *OGG_MERCANTI, *OGG_TAVOLI, *PORTE, *ZONE, *PUNTI}
    gia = {ig(v, o) for r, L, P in E.values() for _, _, v, _ in L for o in range(0, len(v) - 3, 4)}
    assert not gia & nostri, gia & nostri
    vecchio = struct.unpack('<5i', next(v for b, x, v, _ in E[zero][1] if (b, x) == (2000, 6) and ig(v, 4) == 90075901))[4]
    E[comparsa][1] = [(b, x, v.replace(struct.pack('<i', vecchio), struct.pack('<i', NOMI[0])), l) for b, x, v, l in E[comparsa][1]]
    b, x, v, l = E[comparsa][1][0]
    assert (b, x, ig(v, 4)) == (1003, 1, R.FINE)
    E[comparsa][1][0] = se_spento_salta(CADUTI[0], 2)
    for k in (comparsa, spenti, buio):
        E[k][0] = 0
    mostra = lambda c, si: [i(2004, 5, c, si)]
    oggetto = lambda a, si: [i(2005, 10, a, si, float(si))]
    spegni = lambda n: i(2003, 69, 0, n, 0)
    dentro = lambda z: i(3, 2, (0, 1, 0, 0), 10000, z, 1)
    bottega = lambda f, si: [*mostra(MERCANTI[f], si), *oggetto(OGG_MERCANTI[f], si), *mostra(TAVOLI[f], si), *oggetto(OGG_TAVOLI[f], si)]
    L = [q for f in range(3) for q in bottega(f, 0)]
    for f in range(3):
        L += [i(2009, 12, OGG_GRAZIE[f], 0, 5.0), comune(f, 90015004, OGG_GRAZIE[f], GRAZIE[f])]
    L += [comune(k, 9005811, via, p, 4, 0) for k, (p, (_, _, _, via)) in enumerate(PORTE.items())]
    for q in E[zero][1]:
        if q[:2] == (2000, 6):
            a = struct.unpack('<%di' % (len(q[2]) // 4), q[2])
            if a[1] == 90075901:
                continue
            if a[1] == 90015012:
                L += [comune(k, 90015012, BOSS[k], (R.INIZIO, *CADUTI)[k]) for k in range(9)]
                continue
        L.append(q)
    for c in BOSS[1:]:
        E[buio][1] += [i(2004, 5, c, 0), i(2004, 1, c, 0)]
        E[spenti][1] += [(2004, x, struct.pack('<2i', c, v), -1) for x, v in ((35, 1), (34, 1), (30, 0))]
    nuovi = [13202620, 13202621, 13202622]
    assert not set(nuovi) & set(E)
    E[13202620] = [0, [SOLO_QUI, fine_se(R.INIZIO, 1), i(1001, 0, 2.0), i(2007, 19, R.GIORNI[0])], []]
    resta = []
    for k, c in enumerate(BOSS[1:], 1):
        resta += [se_spento_salta(CADUTI[k - 1], 2), se_acceso_salta(TREGUA, 1), se_spento_salta(CADUTI[k], 2), i(2004, 5, c, 0), i(2004, 1, c, 0)]
    E[13202621] = [1, resta, []]
    # chi cade dalle scale torna al piano dove si trovava, e l'evento ricomincia
    riporta = lambda p: i(2004, 41, 10000, 1, p, -1)
    E[13202622] = [1, [SOLO_QUI, dentro(SOTTO),
                       se_spento_salta(CADUTI[5], 2), riporta(13202132), i(1000, 4, (1, 0, 0, 0)),
                       se_spento_salta(CADUTI[2], 2), riporta(13202131), i(1000, 4, (1, 0, 0, 0)),
                       riporta(13202130), i(1000, 4, (1, 0, 0, 0))], []]
    for k in range(9):
        caduto, arriva, f = 13202600 + k, 13202610 + k, k // 3
        assert not {caduto, arriva} & set(E)
        nuovi += [caduto, arriva]
        prima = [flag(CADUTI[k - 1], 1)] if k else []
        E[caduto] = [0, [fine_se(CADUTI[k], 1), *prima, i(4, 2, 0, BOSS[k], 0, 0.0, 0, 1.0), i(1001, 0, 4.0),
                         i(2010, 2, 0, 5, 888880000), i(2007, 19, 1020), i(2010, 10, R.MUSICA, -1),
                         i(2003, 11, 0, BOSS[k], 0, NOMI[k]), i(2003, 102, 0, -1, 0), accendi(CADUTI[k])], []]
        # vita e ampolle come dopo un boss notturno, poi la pausa. I premi escono dopo che la mod ha deciso cosa c'e' dentro
        pausa = [flag(CADUTI[k], 1), i(2004, 8, 20000, 102121), i(1001, 0, 0.1), i(2004, 47),
                 accendi(TREGUA), i(2006, 3, 0, OGG_GRAZIE[f], 200, 1060), i(1001, 0, 1.5), *bottega(f, 1),
                 se_acceso_salta(SENZA_PREMI, len(PREMI[k])), *[i(2004, 37, c) for c in PREMI[k]]]
        if k == 8:
            # la porta del terzo piano si apre; in cima, schermo nero e via dal Signore
            E[arriva] = [0, [*pausa, dentro(CIMA), i(2007, 19, R.GIORNI[2]), i(1001, 0, 2.0), spegni(TREGUA), NERO, i(1001, 0, 2.0),
                             spegni(R.INIZIO), *passaggio(m12)], []]
            continue
        if k % 3 == 2:
            # si sale quando si vuole: il piano dopo comincia quando ci si arriva
            pausa += [dentro((PIANO_2, PIANO_3)[f]), *bottega(f, 0), i(1001, 0, ARRIVO), spegni(TREGUA)]
        else:
            pausa += [i(1001, 0, PAUSA), spegni(TREGUA), *bottega(f, 0)]
        c, n = BOSS[k + 1], NOMI[k + 1]
        vivo = [i(2004, 5, c, 1), i(2004, 1, c, 1), i(2010, 10, R.MUSICA, 0), i(2003, 102, 0, n, 0), i(2003, 102, 1, n, c)]
        barra = i(2003, 11, 1, c, 0, n)
        subito = [*vivo, barra, BASTA]
        E[arriva] = [0, [se_spento_salta(CADUTI[k + 1], 2), i(2004, 4, c, 0), BASTA,
                         se_spento_salta(CADUTI[k], len(subito)), *subito,
                         i(2004, 5, c, 0), i(2004, 1, c, 0), *pausa,
                         i(2006, 3, 2, c, 900, 690050), i(1001, 0, 2.5), *vivo, i(1001, 0, 2.0), barra], []]
    E[zero][1] = L + [i(2000, 0, 0, k, 0) for k in nuovi]
    # istruzioni solo di forme gia' usate dal gioco o da Daybreak
    vere = {(b, x, len(v)) for e in (func, m12, d) for r, I, P in ((r, I, P) for k, (r, I, P) in e.E.items() if e is not d or k not in nuovi) for b, x, v, _ in I}
    for k in nuovi:
        for b, x, v, _ in E[k][1]:
            assert (b, x, len(v)) in vere, (k, b, x, len(v))
    return d


# ---- la rete di camminata ----
def pezzi_hkx(h):
    r, pila = {}, [(0, len(h))]
    while pila:
        o, fine = pila.pop()
        while o + 8 <= fine:
            n = struct.unpack_from('>I', h, o)[0]
            foglia, n = n >> 30, n & 0x3fffffff
            if n < 8:
                break
            r[bytes(h[o + 4:o + 8])] = (o + 8, n - 8)
            if not foglia:
                pila.append((o + 8, o + n))
            o += n
    d, (q, n) = r[b'DATA'][0], r[b'ITEM']
    return d, [(a & 0xffffff, d + o, c) for a, o, c in (struct.unpack_from('<III', h, q + 12 * k) for k in range(n // 12))]


def alza(h, su):
    """Una rete di camminata piu' in alto: vertici, riquadro e riquadro dell'albero (i cui nodi sono relativi)."""
    h = bytearray(h)
    _, V = pezzi_hkx(h)
    rete, (vert, nv), albero = V[3][1], V[9][1:], V[17][1]
    assert [V[k][0] for k in (3, 7, 8, 9, 17)] == [45, 55, 57, 59, 116]
    lati = [vert + 16 * k for k in range(nv)]
    lim = [f(struct.unpack_from('<f', h, o + 4 * a)[0] for o in lati) for f in (min, max) for a in range(3)]
    assert [struct.unpack_from('<f', h, albero + 48 + 16 * (k // 3) + 4 * (k % 3))[0] for k in range(6)] == lim
    box = [struct.unpack_from('<4f', h, rete + 0x90 + 16 * k) for k in range(2)]
    assert box[0][3] == -box[1][3] and all(box[0][a] < lim[a] and box[1][a] > lim[3 + a] for a in range(3)), box
    for o in lati + [albero + 48, albero + 64, rete + 0x90, rete + 0xa0]:
        struct.pack_into('<f', h, o + 4, struct.unpack_from('<f', h, o + 4)[0] + su)
    return bytes(h), V[7][2]


def voci(b):
    n, h = struct.unpack_from('<i', b, 12)[0], struct.unpack_from('<q', b, 32)[0]
    assert b[:4] == b'BND4' and h == 0x24
    r = []
    for k in range(n):
        c, u, da, num, no = struct.unpack_from('<qqIiI', b, 0x48 + k * h)
        assert c == u
        e = no
        while b[e:e + 2] != b'\0\0':
            e += 2
        r.append((num, b[no:e].decode('utf-16le').split('\\')[-1], da, c))
    return r


# il gioco ha tre reti per il Colosseo: una vera e due vuote, quelle dei muri invisibili. La prima resta com'e' (e' il primo
# piano), le due vuote diventano il secondo e il terzo: la stessa, piu' in alto
RETI = {1000: 0, 900020: 1, 900200: 2}


def reti(nva, nvm):
    V, nuovi, facce = voci(nvm), {}, {}
    pezzo = {m: nvm[da:da + c] for _, m, da, c in V}
    for l in 'no':
        for modello, f in RETI.items():
            m = f'{l}13_20_00_00_{modello:06d}.hkx'
            nuovi[m], facce[l, modello] = alza(pezzo[f'{l}13_20_00_00_001000.hkx'], PIANI[f]) if f else (pezzo[m], alza(pezzo[m], 0.0)[1])
    assert set(nuovi) == set(pezzo)
    o = bytearray(nvm[:min(da for _, _, da, _ in V)])
    for k, (_, m, da, c) in enumerate(V):
        d = nuovi[m]
        o += bytes(-len(o) % 16)
        struct.pack_into('<qqI', o, 0x48 + 0x24 * k, len(d), len(d), len(o))
        o += d
    assert [m for _, m, _, _ in voci(bytes(o))] == [m for _, m, _, _ in V]
    a, conto = bytearray(nva), 0
    assert ig(a, 0x3c) == 6
    for k in range(6):
        e = 0x40 + 0x90 * k
        modello = ig(a, e + 0x34)
        quante = facce['no'[k // 3], modello]
        struct.pack_into('<i', a, e + 0x38, conto)
        dove = [o for o in (0x3c, 0x40) if ig(nva, 0x40 + 0x90 * (3 * (k // 3)) + o)]
        assert len(dove) == 1 and (modello != 1000 or ig(nva, e + dove[0]) == quante)
        struct.pack_into('<i', a, e + dove[0], quante)
        conto += quante
    print('facce delle reti', facce)
    return bytes(a), bytes(o)


def collisioni(b):
    """I due muri invisibili del Colosseo diventano il triangolino che sta sotto il pavimento: nell'indice, i loro dati sono i suoi."""
    b = bytearray(b)
    n, h = struct.unpack_from('<i', b, 12)[0], struct.unpack_from('<q', b, 32)[0]
    assert b[:4] == b'BHF4' and h == 0x24
    dove = {}
    for k in range(n):
        o = 0x40 + k * h
        no = struct.unpack_from('<I', b, o + 32)[0]
        e = no
        while b[e:e + 2] != b'\0\0':
            e += 2
        dove[b[no:e].decode('utf-16le').split('.')[0][-6:]] = o
    for muro in ('900020', '900200'):
        a, z = dove['001000'], dove[muro]
        assert b[a:a + 8] == b[z:z + 8]
        b[z + 8:z + 28] = b[a + 8:a + 28]
    return bytes(b)


def crea(gioco, daybreak, orig, prova, uscita):
    OO = os.path.join(gioco, 'oo2core_9_win64.dll')
    van = lambda p: apri(os.path.join(orig, 'data2_' + p), OO)
    m12e = Eventi(apri(os.path.join(orig, 'm12_00_00_00.emevd.dcx'), OO))
    func = Eventi(apri(os.path.join(daybreak, 'mod/event/common_func.emevd.dcx'), OO))
    m = base(apri(os.path.join(prova, 'map/mapstudio', MAPPA), OO), apri(os.path.join(orig, 'data2_m12_00_00_00.msb.dcx'), OO))
    # solo per copiare le righe dei modelli degli arredi e della porta in cima
    altre = [van(f) for f in MODELLI_DA] + [apri(os.path.join(orig, 'data2_m12_00_00_00.msb.dcx'), OO)]
    fatti = {MAPPA: mappa(m, van('m60_45_36_40.msb.dcx'), altre), EVENTI: eventi(Eventi(apri(os.path.join(prova, 'event', EVENTI), OO)), func, m12e).scrivi()}
    fatti[NVA], fatti[NVM] = reti(van(NVA), van(NVM))
    for c in ('torre', 'solo'):
        os.makedirs(os.path.join(uscita, c), exist_ok=True)
    for f, d in fatti.items():
        p = os.path.join(uscita, 'torre', f)
        open(p, 'wb').write(chiudi(d, OO))
        assert apri(p, OO) == d
        print(f, os.path.getsize(p))
    for f in COLLISIONI:
        b = open(os.path.join(orig, 'data2_' + f), 'rb').read()
        open(os.path.join(uscita, 'torre', f), 'wb').write(collisioni(b))
    # per l'Arena rete e collisioni sono quelle del gioco, com'e'
    for f in (NVA, NVM, *COLLISIONI):
        open(os.path.join(uscita, 'solo', f), 'wb').write(open(os.path.join(orig, 'data2_' + f), 'rb').read())


if __name__ == '__main__':
    if len(sys.argv) != 6:
        sys.exit(__doc__)
    crea(*sys.argv[1:6])
