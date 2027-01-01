"""Crea gli eventi del salto al Colosseo comandato dal menu Arena.

uso: python crea_salto_arena.py CARTELLA_GIOCO FILE_DEL_GIOCO ORIGINALI ARENA_PROVA USCITA
  CARTELLA_GIOCO  quella con oo2core_9_win64.dll
  FILE_DEL_GIOCO  cartella coi file presi dagli archivi del gioco (si legge mod/event/common.emevd.dcx)
  ORIGINALI       m12_00_00_00.emevd.dcx preso dagli archivi del gioco
  ARENA_PROVA     cartella "arena" della prova di kyrei71 (Colosseo e boss)
  USCITA          cartella da caricare con me3
Interruttori (nessun evento del gioco li usa):
  7560-7567 e 7576-7583  li scrive la mod, solo sul PC di chi ha premuto Avvia nell'arena: 7560 si parte con l'arena,
                         7561 si va al Colosseo, 7562-7564 la difficolta', 7565 il boss lo sceglie un compagno,
                         7576-7583 il numero del boss.
  7525, 7526             arena e Colosseo per tutto il gruppo: li accende chi decide il boss, copiandoli dai suoi.
  7568-7575, 7584-7586   numero del boss e difficolta' per tutto il gruppo, copiati allo stesso modo.
  7376-7399, 7256-7279   Boss Rush fatta dal giocatore: i numeri dei suoi tre boss, i primi li scrive la mod e i secondi
                         sono la copia per tutto il gruppo. (7400-7467 no: ci sono nelle schede dei nemici, NpcParam 0x2dc.)
  7587-7592, 7593        Boss Rush: boss caduti e pausa, per tutto il gruppo (crea_boss_rush.py).
  7527, 7528             solo su questo PC: arrivati alla porta del giorno 3, e davanti al boss: li' la mod da' livello e armi.
Senza 7525 il giorno 3 resta quello normale; senza 7526 si combatte nell'arena del giorno 3.
"""
import ctypes as C, os, struct, sys, zlib

MENU, ARENA, SALTO, FINE, DENTRO = 7560, 7525, 7523, 7510, 9052
MENU_COLOSSEO, COLOSSEO, ARRIVATI, DAVANTI = 7561, 7526, 7527, 7528
SEGUE = 7565
# quello che ha scelto chi decide: bit sul suo PC e bit uguale per tutto il gruppo
COPIE = [(7576 + k, 7568 + k) for k in range(8)] + [(7562 + k, 7584 + k) for k in range(3)] + [(7376 + k, 7256 + k) for k in range(24)] + [(MENU_COLOSSEO, COLOSSEO)]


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
    """DCX Kraken, come gli eventi del gioco."""
    o = C.WinDLL(oodle)
    o.OodleLZ_Compress.restype = C.c_int64
    b = C.create_string_buffer(len(d) + 0x10000)
    # blocchi da 256 KB che ripartono da zero, come li apre il gioco
    o.OodleLZ_CompressOptions_GetDefault.restype = C.POINTER(C.c_int32 * 12)
    z = (C.c_int32 * 32)(*o.OodleLZ_CompressOptions_GetDefault(8, 6).contents)
    z[2], z[3] = 1, 0x40000
    n = o.OodleLZ_Compress(8, d, C.c_int64(len(d)), b, 6, z, None, None, None, C.c_int64(0))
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
# Uno solo decide il boss. Prima chi ospita (o chi e' da solo); gli altri solo se in 4 secondi non l'ha fatto nessuno.
# Chi lascia scegliere a un compagno aspetta 8 secondi, anche se ospita: poi vale il suo, che e' uno a caso.
DECIDE = [i(1003, 1, (1, 0, 0, 0), SEGUE), i(1001, 0, 8.0),
          i(3, 6, (255, 0, 0, 0)), i(3, 6, (255, 4, 0, 0)), i(1, 0, (255, 0, 0, 0), 4.0), i(0, 0, (0, 1, 255, 0))]
# schermo nero subito, coi comandi fermi, e ritorno alla vista: come nella stanza prima del boss
NERO, NERO_VIA = i(2004, 77, 1.0, 0.0, 1, -1.0), i(2004, 77, 0.0, 1.0, 0, -1.0)
BASTA = i(1000, 4, (0, 0, 0, 0))


def se_spento_salta(n, righe):
    return i(1003, 1, (righe, 0, 0, 0), n)


def se_acceso_salta(n, righe):
    return i(1003, 1, (righe, 1, 0, 0), n)


def qui(n, acceso):
    """Interruttore solo su questo PC, come fa 1111 (nell'evento serve anche SOLO_QUI)."""
    return i(2003, 66, 0, n, acceso)


SOLO_QUI = i(2000, 2, (0, 0, 0, 0))
# il salto del gioco per il giorno 3, e l'attesa che nessuno sia piu' in volo com'e' scritta in 1111
VAI = [accendi(DENTRO), i(2003, 93, 12, 12002310)]
A_TERRA = [i(4, 5, (4, 0, 0, 0), 20000, e, 0, 1.0) for e in (99210, 102610)] + [i(0, 0, (0, 1, 4, 0))]
# nel gruppo 1: si e' nella mappa della porta del giorno 3
ALLA_PORTA = i(3, 8, (1, 1, 12, 0), 0)
COMUNI = {
    # chi ha premuto Avvia nell'arena lo dice a tutto il gruppo, col suo boss e la sua difficolta'. ARENA per ultimo
    1290: [fine_se(SALTO, 1), fine_se(FINE, 1), flag(7500, 1), flag(MENU, 1), *DECIDE, fine_se(ARENA, 1),
           *[x for da, a in COPIE for x in (se_spento_salta(da, 1), accendi(a))], accendi(ARENA)],
    # poi ognuno salta per conto suo, col passaggio del gioco per il giorno 3. SALTO resta su questo PC: chi non ha la
    # mod non deve finire al giorno 3. In gruppo il resto lo fa l'evento 1200; da soli non parte, quindi si fa qui.
    # L'arrivo in volo non si aspetta: per 1111 risulta gia' finito (9011 acceso, 9012 spento). Arrivati, gli eventi
    # ricominciano e questo finisce subito; se dopo 15 secondi si e' ancora qui il gioco non ha ascoltato: si riprova a terra.
    1291: [SOLO_QUI, fine_se(SALTO, 1), fine_se(FINE, 1), flag(ARENA, 1), flag(7500, 1), *SPEDIZIONE, i(1001, 0, 1.0),
           fine_se(SALTO, 1), qui(9011, 1), qui(9012, 0), qui(SALTO, 1), i(3, 6, (2, 4, 0, 0)), i(1000, 1, (2, 0, 2, 0)), *VAI,
           i(1001, 0, 15.0), fine_se(ARRIVATI, 1), fine_se(FINE, 1), *A_TERRA, i(1001, 0, 1.0), *VAI],
    # il volo d'aquila lo fa partire il gioco, non gli eventi: fino al salto lo copre lo schermo nero, e anche la porta del
    # giorno 3, che si passa da soli. Non resta mai per sempre: se si aspetta un compagno, dopo un po' si vede la stanza
    1293: [SOLO_QUI, se_spento_salta(SALTO, 8), fine_se(ARENA, 0),
           ALLA_PORTA, i(0, 0, (255, 0, 1, 0)), i(1, 0, (255, 0, 0, 0), 12.0), i(0, 0, (0, 1, 255, 0)),
           i(1001, 0, 1.0), NERO_VIA, BASTA,
           flag(7500, 1), flag(ARENA, 1), NERO, i(1001, 0, 30.0), NERO_VIA],
    # passata la porta tocca alla mod
    1294: [SOLO_QUI, flag(ARENA, 1), flag(ARRIVATI, 1), flag(FINE, 1), ALLA_PORTA, i(0, 0, (0, 0, 1, 0)), i(1001, 0, 1.0), qui(DAVANTI, 1)],
}


def senza_filmato(porta, rientro):
    """Nell'arena la porta del giorno 3 si passa a schermo nero, col passaggio che il gioco usa per chi rientra. Le partite
    normali non hanno ARENA acceso e restano col loro filmato. Guardare SALTO non basta: lo accende anche il gioco."""
    passaggi = [x for x in rientro if x[:2] == (2003, 93)]
    fuori = []
    for x in porta:
        fuori.append(x)
        if x[0] == 1014:  # un'etichetta per ogni arena, nello stesso ordine
            fuori += [se_spento_salta(ARENA, 5), NERO, i(1001, 0, 2.0), accendi(FINE), passaggi.pop(0), BASTA]
    assert not passaggi
    return fuori


def rimasto(rientro, colosseo):
    """Chi nell'arena e' ancora alla porta quando gli altri sono passati: lo si fa passare come chi rientra."""
    da = next(n for n, x in enumerate(rientro) if x[:2] == (3, 2))
    return [0, [fine_se(ARENA, 0), fine_se(COLOSSEO, 1 - colosseo), flag(FINE, 1), i(1001, 0, 6.0)] + rientro[da:], []]


def colosseo_di_prova(prova, oodle):
    """La mappa del Colosseo col posto del boss. La mente e la scheda provvisorie erano di Daybreak: qui sono quelle dello stesso
    cavaliere nel gioco. Chi combatte lo decide la mod, ma una partita normale non deve trovare una scheda che non c'e'."""
    m = apri(os.path.join(prova, 'map/mapstudio/m13_20_00_00.msb.dcx'), oodle)
    prima, dopo = struct.pack('<2i', 25000015, 25000050), struct.pack('<2i', 25000020, 25000020)
    assert m.count(prima) == 1
    return m.replace(prima, dopo)


def crea(gioco, file, originali, prova, uscita):
    oo = os.path.join(gioco, 'oo2core_9_win64.dll')
    leggi = lambda p: Eventi(apri(p, oo))
    com, base = leggi(os.path.join(file, 'mod/event/common.emevd.dcx')), leggi(os.path.join(prova, 'event/common.emevd.dcx'))
    m12, colosseo = leggi(os.path.join(originali, 'm12_00_00_00.emevd.dcx')), leggi(os.path.join(prova, 'event/m12_00_00_00.emevd.dcx'))
    # le istruzioni nuove devono essere scritte come quelle gia' viste funzionare
    usate = {(b, x, len(v)) for d in (base, m12) for r, L, P in d.E.values() for b, x, v, _ in L}
    assert all(any((b, x, v) == y[:3] for r, L, P in m12.E.values() for y in L) for b, x, v, _ in (NERO, NERO_VIA))
    # l'attesa e' la stessa di 1111; il gruppo di condizioni (il primo byte) puo' cambiare
    senza_gruppo = lambda y: (y[0], y[1], y[2][1:] if y[0] == 4 else y[2][:2] + y[2][3:])
    assert [senza_gruppo(y) for y in com.E[1111][1][-4:-1]] == [senza_gruppo(y) for y in A_TERRA]
    for k, L in COMUNI.items():
        assert k not in com.E
        for b, x, v, _ in L:
            assert (b, x, len(v)) in usate, (k, b, x, len(v))
        com.E[k] = [0, L, []]
        com.E[0][1].append(i(2000, 0, 0, k, 0))
    # "Giorno 1" il gioco lo scriverebbe a ogni mappa: nell'arena no, nella Boss Rush lo scrivono i suoi eventi
    r, L, P = com.E[1300]
    assert not P and L[3][:2] == (1001, 0) and any(x == i(2007, 19, 4099) for x in L)
    L.insert(4, fine_se(ARENA, 1))
    r, L, P = colosseo.E[12002001]
    assert not P and not m12.E[12002001][2] and not m12.E[12002099][2] and not set(range(12002005, 12002010)) & set(m12.E)
    m12.E[12002005] = [r, [fine_se(COLOSSEO, 0)] + L, []]
    m12.E[12002001][1].insert(0, fine_se(COLOSSEO, 1))
    # chi rientra a combattimento gia' iniziato
    r, L, _ = m12.E[12002099]
    porte = [n for n, x in enumerate(L) if x[:2] == (2003, 93)]
    assert len(porte) == 4
    m12.E[12002006] = [r, [fine_se(COLOSSEO, 0)] + [i(2003, 93, (13, 20, 0, 0), 13202200) if n in porte else x for n, x in enumerate(L)], []]
    L.insert(0, fine_se(COLOSSEO, 1))
    m12.E[12002007] = [0, [SOLO_QUI, fine_se(ARENA, 0), qui(ARRIVATI, 1)], []]
    for porta, rientro, chi in ((12002001, 12002099, 12002008), (12002005, 12002006, 12002009)):
        prima, L = m12.E[porta][1], m12.E[rientro][1]
        m12.E[porta][1] = senza_filmato(prima, L)
        m12.E[chi] = rimasto(L, porta == 12002005)
        # senza ARENA si leggono le stesse righe di prima
        assert [x for n, x in enumerate(m12.E[porta][1]) if not any(m12.E[porta][1][k] == se_spento_salta(ARENA, 5) for k in range(max(0, n - 5), n + 1))] == prima
    for k in range(12002005, 12002010):
        m12.E[0][1].append(i(2000, 0, 0, k, 0))
    fuori = {'event/common.emevd.dcx': chiudi(com.scrivi(), oo), 'event/m12_00_00_00.emevd.dcx': chiudi(m12.scrivi(), oo)}
    fuori['event/m13_20_00_00.emevd.dcx'] = open(os.path.join(prova, 'event/m13_20_00_00.emevd.dcx'), 'rb').read()
    fuori['map/mapstudio/m13_20_00_00.msb.dcx'] = chiudi(colosseo_di_prova(prova, oo), oo)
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
