"""Rimette gli eventi che certi boss hanno solo nella loro mappa: evocazioni, seconde fasi, morti decise da un evento. L'elenco dei
boss e dei loro gregari e' in evocatori.txt. Lo usa crea_torre.py per la torre e per il Colosseo con un boss solo.

Mappa: POSTI personaggi invisibili e spenti e alcuni modelli liberi, che la mod (skin-mod/src/evocatori.rs) da' ai gregari dei boss
usciti. Eventi: ogni boss ha i suoi, da PRIMO_EVENTO + 20 * boss, con numeri segnaposto al posto del boss e dei gregari; quelli dei boss
che non ci sono la mod li fa puntare a NIENTE, un evento vuoto."""
import os, struct
from crea_salto_arena import Eventi, apri, flag, i
from crea_boss_rush import smonta, monta, cambia

QUI = os.path.dirname(os.path.abspath(__file__))
PRIMO_EVENTO, A_BOSS, NIENTE, SPEGNE, RISCUOTE = 13202700, 20, 13202699, 13202698, 13202680
SEGNAPOSTO, PRIMO_POSTO, POSTI = 990001000, 13200720, 24
MODELLI = ('c3000', 'c3020', 'c4100', 'c4101', 'c4110', 'c3660', 'c3661', 'c4080')
INIZIO = 7511
NON_RINASCE = i(1000, 4, (0, 0, 0, 0))
DA_CAPO = i(1000, 4, (1, 0, 0, 0))


def elenco():
    """[(boss, quanti gregari)], in ordine."""
    r = []
    for x in open(os.path.join(QUI, 'evocatori.txt'), encoding='utf-8'):
        x = x.split('#')[0].split()
        if x and x[0] == 'boss':
            r.append([int(x[1]), 0])
        elif x:
            assert x[0] in ('gregario', 'attorno') and len(x) == 7, x
            r[-1][1] += 1
    assert len({b for b, _ in r}) == len(r) and all(n < A_BOSS for _, n in r)
    return r


def risolvi(E, args=()):
    """Un evento del gioco coi suoi argomenti gia' dentro."""
    dati = b''.join(struct.pack('<f' if isinstance(a, float) else '<i', a) for a in args)
    fuori = []
    for n, (b, x, v, l) in enumerate(E[1]):
        v = bytearray(v)
        for k, a, da, quanti in E[2]:
            if k == n:
                quanti &= 0xffffffff  # il resto il gioco lo usa per altro
                assert da + quanti <= len(dati)
                v[a:a + quanti] = dati[da:da + quanti]
        fuori.append((b, x, bytes(v), l))
    return fuori


# ---- pezzi comuni ----
spento = lambda g: [i(2004, 5, g, 0), i(2004, 1, g, 0)]
acceso = lambda g: [i(2004, 5, g, 1), i(2004, 1, g, 1)]
anima = lambda g, a: i(2003, 18, g, a, 0, 1.0)
in_lotta = lambda b: i(4, 9, 0, b, 3, 1.0)
morto = lambda b: i(4, 0, 0, b, 1, 1.0)
muori = lambda g: i(2004, 4, g, 0)


def con_l_effetto(b, g, effetto, animazione, punto=None):
    """Il gregario compare quando il boss lo chiama, a un punto del suo corpo o dove l'ha messo la mappa."""
    vicino = [i(2004, 89, g, 2, b, punto, 0, -1.0, -1.0)] if punto else []
    return [*spento(g), i(4, 5, 1, b, effetto, 1, 1.0), i(4, 0, 1, b, 0, 1.0), i(0, 0, (0, 1, 1, 0)), *vicino, *acceso(g), anima(g, animazione)]


def con_lui(b, g, animazione=None):
    """Il gregario c'e' appena il boss comincia a combattere."""
    return [*spento(g), in_lotta(b), *acceso(g), *([anima(g, animazione)] if animazione is not None else [])]


def se_ne_vanno(b, G):
    """Caduto il boss cadono anche i suoi."""
    return [i(4, 2, 0, b, 5, 0.0, 0, 1.0), i(1001, 0, 1.0), *[muori(g) for g in G]]


def suoi(func):
    """Per ogni boss la lista dei suoi eventi, dati il suo segnaposto e quelli dei gregari."""
    vita = lambda g: risolvi(func.E[90015012], (g, INIZIO))

    def luminare(b, G):
        prima = [x for g in G for x in (*spento(g), i(2004, 39, g, 0), i(2004, 11, g, b), i(2004, 30, g, 0))]
        dopo = [x for g in G for x in (*acceso(g), i(2004, 39, g, 1), anima(g, 0), i(2004, 33, g, b))]
        return [[*prima, in_lotta(b), *dopo], se_ne_vanno(b, G)]

    def comandante(b, G, chiamate):
        return [con_l_effetto(b, g, eff, 20015, p) for g, (p, eff) in zip(G, chiamate, strict=True)] + [se_ne_vanno(b, G)]

    def forestiero(b, G):
        # caduti i suoi due cavalieri si arrabbia
        soli = [i(4, 0, 1, g, 1, 1.0) for g in G] + [i(0, 0, (0, 1, 1, 0)), i(2004, 8, b, 11135)]
        return comandante(b, G, [(53, 11130), (55, 11130)]) + [soli]

    def battaglia(b, G):
        return comandante(b, G, [(p, 11130) for p in (179, 52, 53, 54, 55)] + [(p, 11131) for p in (179, 52, 54)])

    def regina(b, G):
        # con lei c'e' Onze; quando cade, lei chiama i suoi
        onze, *altri = G
        sola = [morto(onze), *e_func(90065041, b, onze, INIZIO, INIZIO)[4:]]
        return [con_lui(b, onze, 20026), vita(onze), sola, *[con_l_effetto(b, g, 10583, 20026) for g in altri], se_ne_vanno(b, G)]

    def freja(b, G):
        return [con_lui(b, g) for g in G] + [se_ne_vanno(b, G)]

    def vermi(b, G):
        return [con_l_effetto(b, g, 5030, 20022) for g in G] + [se_ne_vanno(b, G)]

    e_func = lambda n, *a: risolvi(func.E[n], a)
    sangue = lambda b, G: [e_func(90065235, b, *a) for a in ((10641, 10650, 0, 0), (10642, 10651, 0, 0), (10643, 10652, 0, 0), (10645, 10660, 10665, 0),
                                                             (10646, 10661, 10666, 0), (10647, 10662, 10667, 0), (10648, 10653, 0, 1))]
    return {905312000: luminare, 903050500: forestiero, 903050600: battaglia, 904130700: regina, 907800000: freja, 904580600: vermi, 904800600: sangue}


def eventi(d, boss, comincia, originali, oodle):
    """Aggiunge a `d` gli eventi dei boss dell'elenco. `boss`: i posti dei boss, `comincia`: l'interruttore dopo cui ognuno e' in campo."""
    func = Eventi(apri(os.path.join(originali, 'mod/event/common_func.emevd.dcx'), oodle))
    di_chi, E = suoi(func), d.E
    assert [b for b, _ in elenco()] == list(di_chi)
    nuovi = {NIENTE: [NON_RINASCE]}
    # riposando i gregari dei boss caduti o che devono arrivare tornano spenti: con un boss in campo la grazia non c'e'
    spegne = [x for g in range(PRIMO_POSTO, PRIMO_POSTO + POSTI) for x in spento(g)]
    for k, (b, quanti) in enumerate(elenco()):
        s = SEGNAPOSTO + A_BOSS * k
        liste = di_chi[b](s, [s + 1 + j for j in range(quanti)])
        assert 0 < len(liste) <= A_BOSS, (b, len(liste))
        for j, L in enumerate(liste):
            nuovi[PRIMO_EVENTO + A_BOSS * k + j] = L
    # chi resta in piedi con la vita finita: dopo dieci secondi cade lo stesso
    for k, (b, f) in enumerate(zip(boss, comincia, strict=True)):
        quasi = lambda g: i(4, 2, g, b, 5, 0.002, 0, 1.0)
        nuovi[RISCUOTE + k] = [flag(f, 1), quasi(0), i(1001, 0, 10.0), quasi(1), i(1000, 1, (1, 1, 1, 0)), DA_CAPO, i(2004, 4, b, 1)]
    gia = {struct.unpack_from('<i', v, o)[0] for r, L, P in E.values() for _, _, v, _ in L for o in range(0, len(v) - 3, 4)}
    assert not (set(nuovi) | {SPEGNE}) & (set(E) | gia) and not {n for n in gia if n in range(PRIMO_POSTO, PRIMO_POSTO + POSTI)}
    vere = {(b, x, len(v)) for r, I, P in func.E.values() for b, x, v, _ in I}
    for n, L in nuovi.items():
        for b, x, v, _ in L:
            assert (b, x, len(v)) in vere, (n, b, x, len(v))
        E[n] = [0, L, []]
    E[SPEGNE] = [1, spegne, []]
    E[0][1] += [i(2000, 0, k, n, 0) for k, n in enumerate([SPEGNE, *[n for n in nuovi if n != NIENTE]])]
    return d


def mappa(b, m12, altri=()):
    """I posti dei gregari e i modelli liberi, subito dopo gli altri mostri: chi indica una parte o un modello per numero scala.
    `altri`: modelli da aggiungere per chi viene dopo."""
    testa, S = smonta(b)
    T = {n.decode('utf-16le')[:-1]: v for _, n, v in S}
    M, P = T['MODEL_PARAM_ST'], T['PARTS_PARAM_ST']
    ig, qg = (lambda x, o: struct.unpack_from('<i', x, o)[0]), (lambda x, o: struct.unpack_from('<q', x, o)[0])
    nome = lambda x: x[qg(x, 0):].decode('utf-16le', 'ignore').split('\0')[0]
    chi = lambda x: ig(x, qg(x, 96))
    boss = next(x for x in P if ig(x, 12) == 2 and chi(x) == 13200810)
    di_boss, nemici = nome(boss).split('_')[0], sum(ig(x, 8) == 2 for x in M)
    assert all(ig(x, 8) == 2 for x in M[:nemici]) and not any(chi(x) in range(PRIMO_POSTO, PRIMO_POSTO + POSTI) for x in P)
    nomi = [nome(x) for x in M]
    assert not {*MODELLI, *altri} & set(nomi)
    esempio, nuovi = M[nomi.index(di_boss)], []
    for m in (*MODELLI, *altri):
        x = bytearray(cambia(esempio, di_boss, m))
        struct.pack_into('<i', x, 24, 0)
        nuovi.append(x)
    if 'c1000' not in nomi:
        nuovi.append(bytearray(next(x for n, _, v in [(q[1], 0, q[2]) for q in smonta(m12)[1]] if n.decode('utf-16le')[:-1] == 'MODEL_PARAM_ST' for x in v if nome(x) == 'c1000')))
        struct.pack_into('<i', nuovi[-1], 24, 0)
    for k, x in enumerate(nuovi):
        struct.pack_into('<i', x, 12, nemici + k)
    M[nemici:nemici] = [bytes(x) for x in nuovi]
    invisibile = next(k for k, x in enumerate(M) if nome(x) == 'c1000')
    x = bytearray(M[invisibile])
    struct.pack_into('<i', x, 24, ig(x, 24) + POSTI)
    M[invisibile] = bytes(x)
    pos = sum(ig(x, 12) == 2 for x in P)
    # prima dei mostri possono esserci altre parti dello stesso conto: i mostri sono i primi, come li mette il gioco
    primo = next(k for k, x in enumerate(P) if ig(x, 12) == 2)
    ultimo = primo + pos
    assert all(ig(x, 12) == 2 for x in P[primo:ultimo])
    for j, x in enumerate(P):
        x = bytearray(x)
        if ig(x, 20) >= nemici:
            struct.pack_into('<i', x, 20, ig(x, 20) + len(nuovi))
        t = qg(x, 104)
        for o in {2: (28,), 13: (68, 76)}.get(ig(x, 12), ()):
            if ig(x, t + o) >= ultimo:
                struct.pack_into('<i', x, t + o, ig(x, t + o) + POSTI)
        P[j] = bytes(x)
    boss = next(x for x in P if ig(x, 12) == 2 and chi(x) == 13200810)
    fila = max(ig(x, 16) for x in P if ig(x, 12) == 2) + 1
    parti = []
    for k in range(POSTI):
        x = bytearray(cambia(boss, nome(boss), 'c1000_%d' % (9100 + k)))
        struct.pack_into('<i', x, 8, 9100 + k)
        struct.pack_into('<2i', x, 16, fila + k, invisibile)
        struct.pack_into('<i', x, qg(x, 96), PRIMO_POSTO + k)
        d = qg(x, 104)
        struct.pack_into('<2i', x, d + 8, 1, 10000000)
        # il Cavaliere del Crogiolo da cui viene il boss ha effetti suoi: ai gregari no
        struct.pack_into('<4i', x, d + 60, -65281, 0, 0, 0)
        parti.append(bytes(x))
    P[ultimo:ultimo] = parti
    for x in P:
        assert nome(x) == nome(M[ig(x, 20)]) or nome(x).rsplit('_', 1)[0] == nome(M[ig(x, 20)]), nome(x)
        if ig(x, 12) == 2:
            assert nome(P[ig(x, qg(x, 104) + 28)])[:1] == 'h', nome(x)
    assert len({nome(x) for x in P}) == len(P) and len({nome(x) for x in M}) == len(M)
    r = monta(testa, S)
    assert monta(*smonta(r)) == r
    return r
