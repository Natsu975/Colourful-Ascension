"""Crea la torre della Boss Rush: tre piani da tre boss, si sale a piedi, in cima il passaggio dal Signore della Notte.

uso: python crea_torre.py CARTELLA_GIOCO DAYBREAK ORIGINALI ARENA_PROVA USCITA
  gli stessi di crea_boss_rush.py, da lanciare prima; in ORIGINALI servono anche, coi nomi data2_*, i file del gioco:
  - di m13_20_00_00: .nva.dcx, .nvmhktbnd.dcx, e i due indici h13_20_00_00.hkxbhd e l13_20_00_00.hkxbhd
  - di m60_45_36_40: .msb.dcx (i pezzi della torre vera), .nvmhktbnd.dcx (la sua rete di camminata) e _0000.btl.dcx (le sue luci)
  - i .msb.dcx delle mappe in MODELLI_DA (solo per copiare le righe dei modelli)
  - data0_m13_20_0000.gparam.dcx (param/drawparam): quanta luce vede chi gioca

Fa torre/ e, in solo/, la rete di camminata e gli indici del gioco com'erano: la mod li mette al loro posto prima della partita,
quindi quelli di solo/ vanno anche in skin/mod/map/m13/m13_20_00_00 (il gparam in skin/mod/param/drawparam). Vale da soli e in gruppo."""
import math, os, struct, sys
import crea_boss_rush as R
import evocatori
from crea_salto_arena import NERO, SOLO_QUI, Eventi, accendi, apri, chiudi, fine_se, flag, i, qui, se_acceso_salta, se_spento_salta
from crea_boss_rush import smonta, monta, cambia, comune, passaggio, SEMPRE_SPENTO, BASTA
MAPPA, EVENTI, NVA, NVM, LUCI = (('m13_20_00_00' + x) for x in ('.msb.dcx', '.emevd.dcx', '.nva.dcx', '.nvmhktbnd.dcx', '_0000.btl.dcx'))
OCCHI = 'm13_20_0000.gparam.dcx'
MODELLI_DA = ('m50_10_00_00.msb.dcx', 'm34_00_00_00.msb.dcx', 'm50_06_00_00.msb.dcx', 'm51_00_00_00.msb.dcx', 'm32_20_00_00.msb.dcx', 'm40_00_00_00.msb.dcx', 'm50_11_00_00.msb.dcx', 'm20_00_00_00.msb.dcx', 'm38_10_00_00.msb.dcx', 'm41_00_00_00.msb.dcx')
COLLISIONI = ('h13_20_00_00.hkxbhd', 'l13_20_00_00.hkxbhd')
# centro dei pezzi del primo piano nella mappa vera; il loro pavimento sta 0.96 sotto (1.35 al centro), quello del Colosseo
# a -0.9: cosi' chi entra, i boss e l'area che fa cominciare il combattimento restano dove sono
CENTRO, ALTO = (-47.898, -590.021, 90.442), 0.06
SCARTO = (-CENTRO[0], ALTO - CENTRO[1], -CENTRO[2])
# quanto sta piu' su ogni piano, e il pavimento del primo: al bordo e nel mezzo
PIANI = (0.0, 31.09, 62.09)
# a che distanza dal centro sta la nebbia delle porte d'uscita, e di quella d'ingresso
ALLA_PORTA = (37.0, 37.3, 37.5)
TERRA, CONCA = -0.9, -1.28
# il pavimento vero, misurato sulle forme dei pezzi: -0.94, -0.99 a dieci metri dal centro, e una riga rialzata a undici e mezzo. Le cose
# affondano di due centimetri, i premi stanno tre centimetri sopra: prima fluttuavano tutti
SUOLO, AI_PREMI, SULLA_RIGA = -0.94, -0.96, -0.83
AFFONDA = 0.02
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
# da che parte si esce da ogni piano (gradi), e da dove si arriva: la torre ha due porte per piano, una di fronte all'altra.
# I boss compaiono di fronte a chi entra
ESCE, ENTRA = (120, -168, 120), (-60, 12, -60)
# secondi fra un boss e l'altro dello stesso piano (con cadute e comparse in tutto sono circa 30: serve per raccogliere, scambiarsi
# le armi e salire di livello), e da quando il primo arriva a un piano nuovo
PAUSA, ARRIVO = 26.0, 8.0
# quando compare un boss: la luce a terra, poi lui che prende forma col suo suono, come i boss notturni del gioco. Il rintocco e'
# quello che il gioco usa quando, caduto un boss, ne arriva un altro
LUCE, FORMA, RINTOCCO = 690050, 690048, 999997310
giro = lambda a, r, y, piano: (r * math.sin(math.radians(a)), y + PIANI[piano], r * math.cos(math.radians(a)), float(a))


def guarda(x, z, y, piano, tx, tz):
    """In quel punto, girato verso (tx, tz)."""
    return x, y + PIANI[piano], z, math.degrees(math.atan2(x - tx, z - tz))


# il pavimento dei pianerottoli e del terrazzo d'ingresso
FUORI = 0.06
PREMI, LASCIA, DOVE = [], {}, {}
for f in range(3):
    DOVE[GRAZIE[f]] = (0.0, CONCA + PIANI[f], 0.0, 0.0)
    # mercante e tavolo stanno nella stanza dopo la porta d'uscita, ai piedi delle scale: ci si arriva solo a piano finito
    DOVE[MERCANTI[f]] = guarda(*((-7.7, -59.5) if f == 1 else (49.7, -34.3)), FUORI, f, *((-13.0, -56.0) if f == 1 else (52.0, -25.0)))
    DOVE[TAVOLI[f]] = guarda(*((-13.5, -62.3) if f == 1 else (55.0, -30.5)), FUORI, f, *((-13.5, -56.0) if f == 1 else (49.0, -27.0)))
for k in range(9):
    f = k // 3
    # fuori dall'acqua, dalla parte da cui si esce
    banchi = [(R.POTENZIAMENTI, giro(ESCE[f] - 14, 10.0, AI_PREMI, f)), (R.ARMI, giro(ESCE[f] + 14, 10.0, AI_PREMI, f))]
    if k % 3 == 2:
        banchi.append((R.POTENZIAMENTI, giro(ESCE[f], 11.5, SULLA_RIGA, f)))
    PREMI.append([])
    for scheda, posto in banchi:
        chi = 13200900 + len(LASCIA)
        PREMI[k].append(chi)
        LASCIA[chi], DOVE[chi] = scheda, posto
# porta: pezzo della torre vera, da che parte, piano, e l'interruttore che toglie la nebbia. Quelle d'ingresso (None) vanno a senso
# unico: ognuno sul suo PC se la vede chiudere alle spalle appena e' dentro, e da dentro non si apre piu'
PORTE = {13201990: ('AEG399_001', 120, 0, CADUTI[2]), 13201991: ('AEG399_001', -60, 0, None),
         13201992: ('AEG399_001', 12, 1, None), 13201993: ('AEG399_001', -168, 1, CADUTI[5]),
         13201994: ('AEG399_001', -60, 2, None), 13201995: ('AEG399_001', 120, 2, CADUTI[8])}
INGRESSI = tuple(p for p, v in PORTE.items() if v[3] is None)
# a che distanza dal centro sta la nebbia delle porte d'ingresso: di sopra il muro li' e' piu' in fuori
ALL_INGRESSO = (36.9, 40.3, 42.0)


def fra_le_porte(f, davanti):
    """Scatola del piano, dalla porta d'uscita fino a `davanti` metri dal centro verso quella d'ingresso."""
    dietro = ALLA_PORTA[f]
    x, _, z, a = giro(ENTRA[f], (davanti - dietro) / 2, 0.0, f)
    return (x, PIANI[f] - 3.0, z), (80.0, 26.0, davanti + dietro), a


def soglia(f):
    """Subito fuori dalla nebbia d'ingresso."""
    x, y, z, a = giro(ENTRA[f], ALL_INGRESSO[f] + 1.4, TERRA - 1.0, f)
    return (x, y, z), (9.0, 8.0, 2.4), a


# ---- gli invasori sulle scale: due posti per salita. Se ci sono, quanti e chi lo decide la mod (skin-mod/src/invasori.rs), che al
# posto dei segnaposto mette un interruttore acceso o uno sempre spento ----
INVASORI, SEGNI = tuple(range(13200840, 13200846)), tuple(range(990000011, 990000017))
# invasione cominciata, per tutto il gruppo, una per salita
INVASIONI = (7542, 7543, 7546)
# dove si accorgono di chi sale (scatola), e dove compaiono: x, altezza del gradino, z, verso dove guardano
SALITE = ((((51.5, 4.0, -5.5), (9.0, 8.0, 6.0), 0.0), ((51.0, 11.95, 4.5), (50.6, 14.2, 9.0)), (51.5, -6.0)),
          (((-26.0, 33.0, -47.0), (9.0, 8.0, 6.0), -45.0), ((-34.0, 40.35, -39.0), (-37.0, 42.45, -36.0)), (-25.0, -48.0)),
          (((51.5, 66.2, -5.5), (9.0, 8.0, 6.0), 0.0), ((50.0, 74.05, 4.5), (50.0, 76.1, 8.5)), (51.5, -6.0)))
# ---- le due chiese: poco oltre la porta del piano 2, e a destra di quella del piano 3. Toccandole si ha un'ampolla in piu',
# ognuno la sua e una volta sola. ALTARI: interruttori, solo su questo PC, di chi l'ha gia' presa ----
ALTARI, TOCCA = (7537, 7538), 9232
PRIMO_ALTARE, PER_POSTO = 13203400, 100
# un punto del corridoio davanti alla porta del piano 2: quanto lungo il muro e quanto lontano dal centro
LATO_CHIESA = lambda lungo, r: (r * math.sin(math.radians(ENTRA[1])) + lungo * math.cos(math.radians(ENTRA[1])), r * math.cos(math.radians(ENTRA[1])) - lungo * math.sin(math.radians(ENTRA[1])))
# dov'e' la fine alle spalle, il piano, verso dove guarda la chiesa e quanto e' larga: tutte e due guardano lungo il corridoio, verso chi
# arriva dalle scale. Al piano 2 lo chiude poco oltre la porta (in fondo, dov'era prima, bisognava fare ottanta metri), fra i pilastri a
# -8.6 e a -16.7; il corridoio li' va da 48.9 a 55.4 metri dal centro, e la chiesa e' un po' piu' stretta per starci
IN_FONDO = ((LATO_CHIESA(-16.2, 52.1), 1, LATO_CHIESA(0.0, 52.1), 0.83), ((-27.8, 55.2), 2, (-36.8, 39.6), 1.0))
# dov'e' il muro che chiude il corridoio dietro quella del piano 2: in mezzo ai pilastri
DIETRO = -16.7
# pezzo, grandezza, quanto di lato, quanto staccato dal muro, quanto alzato; il primo e' quello che si tocca
CHIESA = (('AEG007_310', 0.6, 0.0, 2.3, 0.0), ('AEG360_057', 0.55, -3.0, 1.6, 0.1), ('AEG360_057', 0.55, 3.0, 1.6, 0.1), ('AEG350_325', 1.6, -1.5, 4.3, 0.0),
          ('AEG350_325', 1.5, 1.4, 4.4, 0.0), ('AEG350_350', 1.0, -2.5, 3.6, 1.0), ('AEG350_350', 1.0, 2.5, 3.6, 1.0), ('AEG350_430', 1.2, -3.1, 5.4, 0.0),
          ('AEG350_430', 1.2, 3.1, 5.4, 0.0))


def altari():
    for k, ((x, z), f, (tx, tz), largo) in enumerate(IN_FONDO):
        d = math.hypot(tx - x, tz - z)
        ax, az = (tx - x) / d, (tz - z) / d
        for n, (m, g, lato, avanti, su) in enumerate(CHIESA):
            lato *= largo
            qx, qz = x + ax * avanti - az * lato, z + az * avanti + ax * lato
            yield m, guarda(qx, qz, FUORI - AFFONDA + su, f, qx + ax, qz + az), g, PRIMO_ALTARE + PER_POSTO * k + n


# zone (scatole: centro in basso, misure e giro) e punti dove si torna se si cade di sotto o si resta fuori
ZONE = {13202120: ((0.0, 29.0, 0.0), (42.0, 8.0, 42.0), 0.0), 13202121: ((0.0, 60.0, 0.0), (42.0, 8.0, 42.0), 0.0),
        13202122: ((-12.0, 99.0, -56.4), (9.0, 8.0, 7.0), 12.0), 13202123: ((0.0, -80.0, 0.0), (500.0, 70.0, 500.0), 0.0),
        # dentro ogni piano, da una porta all'altra; tre metri piu' in qua dell'ingresso, da dove la porta si chiude alle spalle; appena
        # fuori dalla nebbia; e le scale
        **{13202124 + f: fra_le_porte(f, ALL_INGRESSO[f]) for f in range(3)}, **{13202127 + f: fra_le_porte(f, ALL_INGRESSO[f] - 3.0) for f in range(3)},
        **{13202133 + f: soglia(f) for f in range(3)}, **{13202136 + f: SALITE[f][0] for f in range(3)}}
PIANO_2, PIANO_3, CIMA, SOTTO, *_ = ZONE
DENTRO, OLTRE, SOGLIE, SCALE = (tuple(da + f for f in range(3)) for da in (13202124, 13202127, 13202133, 13202136))
PUNTI = {13202130 + f: giro(ENTRA[f], 28.0, TERRA + 0.1, f) for f in range(3)}
# l'area che fa cominciare il primo combattimento, e i punti del Colosseo da cui si arriva: ora sul terrazzo davanti alla torre
INIZIA, ARRIVI = 13202110, (13202100, 13202200, 13202201, 13202202, 13202300, 13202301, 13202302)
TERRAZZO = (-48.776, 28.168)


# ---- le cose a tema. La mod tiene quelle dei tre temi della partita, le porta al piano giusto e manda le altre sotto terra: qui
# stanno tutte al primo piano. Niente ingombra dove si combatte: le cose alte stanno nelle nicchie del muro (in fondo a 35.9 metri dal
# centro, larghe sette) e contro i pilastri (33.1); in mezzo alla sala solo cose basse, di quelle che nel gioco non hanno muro ----
# ogni scena riempie una nicchia: pezzo, grandezza, quanto a destra, quanto lontano dal centro, quanto alzato, quanto girato. Chi ha un
# davanti guarda il centro. Stesso ordine di temi di strumenti/temi_boss.txt
COLONNA, BRACIERE, CANDELE, DOPPIERE, TORCIA = 'AEG360_057', 'AEG350_325', 'AEG023_862', 'AEG350_430', 'AEG350_350'
MACERIE, OSSA, SASSI, STENDARDO = 'AEG350_388', 'AEG350_400', 'AEG350_310', 'AEG350_440'
SCENE = {
    # la fornace: colonne accese, giare enormi, alberi bruciati
    'fuoco': (((COLONNA, 1.3, 0.0, 33.8, 0.1, 0), (BRACIERE, 1.8, -2.9, 32.4, 0.0, 0), (BRACIERE, 1.5, 2.8, 32.3, 0.0, 40), (MACERIE, 0.8, 1.2, 31.4, 0.0, 70)),
              (('AEG350_416', 1.25, -1.2, 33.4, 0.0, 0), ('AEG350_419', 0.75, 2.4, 32.6, 0.0, 200), ('AEG003_071', 1.3, 0.9, 31.4, 0.2, 0)),
              (('AEG001_420', 0.95, 0.4, 33.8, 0.1, 30), (BRACIERE, 1.8, -2.2, 32.2, 0.0, 0), ('AEG350_416', 0.7, 2.6, 32.6, 0.0, 90)),
              ((COLONNA, 1.0, -2.0, 33.8, 0.1, 0), (COLONNA, 1.0, 2.0, 33.8, 0.1, 0), ('AEG003_071', 1.6, 0.0, 32.0, 0.2, 0))),
    # la cappella: alberi d'oro, altari, stendardi, candele
    'sacro': ((('AEG007_310', 0.95, 0.0, 32.9, 0.0, 0), (DOPPIERE, 1.4, -3.6, 31.8, 0.0, 0), (DOPPIERE, 1.4, 3.6, 31.8, 0.0, 0)),
              (('AEG300_005', 1.2, 0.0, 33.0, 0.0, 0), (STENDARDO, 1.5, 0.0, 35.4, 10.4, 0), (CANDELE, 1.7, -2.8, 32.4, 0.0, 0), (CANDELE, 1.7, 2.8, 32.4, 0.0, 0)),
              ((COLONNA, 1.15, 0.0, 33.8, 0.1, 0), ('AEG007_286', 1.7, -2.4, 32.6, 0.0, 0), ('AEG007_286', 1.7, 2.4, 32.6, 0.0, 0), ('AEG007_289', 1.0, 0.0, 31.6, -0.05, 0)),
              (('AEG007_310', 0.6, 0.0, 34.0, 0.0, 0), ('AEG007_289', 1.2, -2.9, 32.6, -0.05, 0), ('AEG007_289', 1.2, 2.9, 32.6, -0.05, 180), (CANDELE, 1.5, 0.0, 31.6, 0.0, 0))),
    # la miniera: cristalli alti fino all'arco, che crescono anche dal pavimento
    'cristallo': ((('AEG004_386', 1.3, 0.0, 33.9, 0.0, 0), ('AEG355_063', 1.6, -2.8, 32.5, 0.0, 0), ('AEG350_321', 1.6, 2.0, 31.4, 0.0, 0)),
                  (('AEG355_061', 1.1, -1.4, 33.9, 0.2, 0), ('AEG355_068', 0.95, 1.8, 34.2, 0.2, 50), ('AEG350_321', 1.8, 0.2, 31.4, 0.0, 120)),
                  (('AEG355_068', 1.25, 0.6, 34.0, 0.2, 0), ('AEG004_387', 1.9, -2.2, 32.6, -0.05, 0), ('AEG355_063', 1.3, 2.8, 32.4, 0.0, 200)),
                  (('AEG004_386', 0.9, -1.9, 33.8, 0.0, 60), ('AEG004_386', 0.75, 1.9, 33.8, 0.0, 200), ('AEG004_387', 1.6, 0.1, 32.0, -0.05, 90))),
    # il cimitero: lapidi in fila, steli scritte, alberi morti, giare d'ossa
    'morte': ((('AEG352_072', 1.0, 0.0, 32.9, 0.0, 0), ('AEG350_436', 1.4, 0.0, 35.2, 0.0, 0), (CANDELE, 1.4, -3.3, 31.6, 0.0, 0)),
              (('AEG350_436', 1.5, 0.0, 34.9, 0.0, 0), ('AEG350_435', 1.4, -2.7, 34.2, 0.0, 0), ('AEG350_437', 1.4, 2.6, 34.2, 0.0, 0), ('AEG350_371', 1.0, 1.4, 32.6, 0.0, 0), (OSSA, 1.6, -0.7, 31.6, 0.0, 0)),
              (('AEG001_421', 0.62, 1.0, 33.9, 0.1, 40), ('AEG350_360', 1.5, -2.8, 33.2, -0.04, 8), ('AEG350_434', 1.2, -0.7, 32.6, 0.0, -5), ('AEG350_362', 1.6, 2.6, 32.2, 0.0, -12)),
              (('AEG350_438', 1.2, 0.0, 34.2, 0.0, 0), ('AEG350_433', 1.3, -3.2, 32.6, 0.0, 6), ('AEG350_433', 1.3, 3.2, 32.6, 0.0, -6), (OSSA, 1.6, 0.6, 31.8, 0.0, 80), (CANDELE, 1.4, -1.5, 32.2, 0.0, 0))),
    # il bosco che si riprende la sala: alberi, radici fino in alto, funghi
    'natura': ((('AEG001_421', 0.8, 0.0, 33.1, 0.1, 0), ('AEG350_306', 2.2, -2.2, 32.4, 0.0, 0), ('AEG350_308', 2.0, 2.2, 32.0, 0.0, 0)),
               (('AEG350_424', 0.62, 0.3, 34.0, 0.0, 0), ('AEG007_289', 1.2, -2.9, 32.6, -0.05, 0), ('AEG350_330', 1.5, 2.2, 32.0, 0.0, 0)),
               (('AEG001_420', 1.15, -1.0, 33.8, 0.1, 80), ('AEG399_600', 1.3, 2.4, 34.4, 0.3, 0), ('AEG350_306', 2.0, 1.2, 32.0, 0.0, 90)),
               (('AEG001_421', 0.6, -1.8, 33.8, 0.1, 150), ('AEG001_420', 0.85, 2.0, 33.8, 0.1, 230), ('AEG350_330', 1.6, 0.0, 32.2, 0.0, 60))),
    # l'accampamento: stendardi, rastrelliere, palizzate, tende
    'guerra': ((('AEG350_340', 1.05, -1.9, 34.0, 0.0, 0), ('AEG350_343', 0.85, 1.3, 34.6, 0.0, 0), ('AEG004_684', 1.3, 1.2, 32.4, 0.0, 0), ('AEG004_683', 1.3, -3.0, 32.2, 0.0, 0)),
               (('AEG350_347', 1.05, 0.0, 33.8, 0.0, 0), ('AEG350_382', 0.9, -2.4, 31.9, 0.0, 15), ('AEG004_305', 1.4, 2.4, 32.3, 0.1, 0)),
               (('AEG352_033', 0.75, 0.0, 33.4, 0.0, 0), ('AEG004_683', 1.3, -1.0, 33.2, 0.0, 0), (BRACIERE, 1.5, 2.2, 31.5, 0.0, 0)),
               (('AEG350_340', 1.05, 1.9, 34.0, 0.0, 0), ('AEG003_063', 1.0, -1.6, 33.0, 0.0, 20), ('AEG004_684', 1.2, 2.2, 32.2, 0.0, -10), ('AEG004_305', 1.3, -3.2, 32.0, 0.1, 0))),
    # dopo la tempesta: guglie di pietra e aghi alti, bandiere strappate
    'fulmine': ((('AEG350_424', 0.65, 0.0, 34.0, 0.0, 90), ('AEG350_423', 1.0, 2.7, 32.7, -0.25, 0), ('AEG350_427', 1.5, -2.6, 32.4, 0.0, 0)),
                (('AEG350_441', 0.68, -1.4, 33.8, 0.2, 0), ('AEG350_382', 0.9, 1.6, 32.8, 0.0, -10), (MACERIE, 0.8, -1.0, 31.8, 0.0, 0)),
                (('AEG355_068', 1.15, -1.3, 34.0, 0.2, 0), ('AEG350_425', 1.6, 1.3, 34.2, 0.3, 0), ('AEG350_423', 1.0, 2.9, 32.7, -0.25, 140), ('AEG350_427', 1.3, 0.2, 32.0, 0.0, 60)),
                (('AEG350_423', 1.6, 0.0, 33.8, -0.4, 60), ('AEG350_425', 1.3, -2.6, 34.0, 0.3, 0), ('AEG355_063', 1.6, 2.6, 32.4, 0.0, 0))),
}
# contro i pilastri fra una nicchia e l'altra, due diversi che si alternano (pezzo, grandezza, distanza dal centro, quanto alzato);
# lo stendardo e' appeso in alto
PILASTRI = {
    'fuoco': ((TORCIA, 1.2, 32.4, 1.2), (BRACIERE, 1.6, 32.2, 0.0)),
    'sacro': ((STENDARDO, 1.2, 32.9, 10.0), (DOPPIERE, 1.5, 32.0, 0.0)),
    'cristallo': (('AEG355_063', 1.5, 32.4, 0.0), ('AEG355_061', 0.55, 32.6, 0.1)),
    'morte': ((CANDELE, 1.6, 32.4, 0.0), ('AEG350_360', 1.4, 32.6, -0.04)),
    'natura': (('AEG399_600', 1.35, 32.7, 0.3), ('AEG350_308', 1.8, 32.0, 0.0)),
    'guerra': ((STENDARDO, 1.3, 32.9, 10.4), (TORCIA, 1.2, 32.4, 1.2)),
    'fulmine': (('AEG350_425', 1.4, 32.5, 0.4), (TORCIA, 1.2, 32.4, 1.2)),
}
# sparse per la sala: basse e senza muro, ci si passa attraverso (pezzo, grandezza)
SPARSE = {
    'fuoco': ((SASSI, 1.4), ('AEG023_821', 0.8)), 'sacro': ((SASSI, 1.1),), 'cristallo': (('AEG350_319', 2.2), ('AEG350_321', 0.7)),
    'morte': ((OSSA, 1.5), ('AEG350_402', 1.7)), 'natura': (('AEG350_304', 2.0), ('AEG350_308', 0.9), (SASSI, 1.2)), 'guerra': ((OSSA, 1.3), (SASSI, 1.2)),
    'fulmine': ((SASSI, 1.6), ('AEG350_319', 1.6)),
}
# dove: angolo dalla porta d'ingresso e distanza dal centro, lontano dai premi (che stanno verso l'uscita, a undici metri)
SPARSI = ((25, 24.0), (62, 17.5), (75, 27.0), (112, 21.5), (140, 28.0), (-20, 16.5), (-48, 26.0), (-80, 19.5), (-104, 27.5), (-133, 21.0))
# il laghetto nella conca in mezzo: solo da vedere, ai piedi. Dove c'e' il fuoco ci sono solo pietre e cenere; dove si e' combattuto o
# sepolto e' torbida. L'orlo della conca e' a nove metri dal centro e il fondo sale sopra il pelo: lo specchio deve arrivarci da ogni
# parte, se no se ne vede il taglio. Quello torbido e' un quadrilatero storto: il cerchio piu' grande che ci sta ha raggio 24.9 e centro
# in (-2.7, 1.8)
PELO = -1.06
ACQUA, TORBIDA = ('AEG097_017', (0.5, 1.0, 0.5), (0.0, 0.0)), ('AEG097_019', (0.4, 1.0, 0.4), (1.08, -0.72))
LAGO = {t: TORBIDA if t in ('morte', 'guerra') else ACQUA for t in SCENE if t != 'fuoco'}
CENERE = (('AEG023_821', 1.1, 20, 4.6), (SASSI, 1.5, 80, 6.4), ('AEG023_821', 1.0, 140, 5.2), (SASSI, 1.3, 200, 4.4), ('AEG023_821', 1.1, 260, 6.0), (SASSI, 1.5, 320, 5.4))
TEMI = tuple(SCENE)
assert TEMI == tuple(PILASTRI) == tuple(SPARSE)
PRIMO_ARREDO, A_TEMA = 13204000, 100
# le nicchie del muro, in gradi dalla porta, e i pilastri in mezzo
ARCHI, FRA_GLI_ARCHI = (34, 50, 66, 82, 98, 114, 130, 146), (42, 58, 74, 90, 106, 122, 138, 154)
# chi ha una fiamma sua: si accende da sola col numero 0 al posto di -1 (a 0x1c dei dati dell'oggetto). Le fiamme colorate della
# torre vera (807650-807659) stanno in SfxBnd_CommonEffects_dlc01, e nel Colosseo non si vedevano
ACCESI = ('AEG361_532', 'AEG360_057', 'AEG003_071', 'AEG350_325', 'AEG350_350', 'AEG023_862')
# in cima la porta del Signore della Notte, avvolta dalla sua melma: pezzi veri di quella del giorno 3. Davanti a un portale. Un po' sotto
# il pavimento: i battenti sono staccati da terra e si vedeva la fessura
IN_CIMA = [(m, 0.8, (-12.68, 101.4, -59.67, -168.0)) for m in ('AEG576_400', 'AEG576_401')]
# la rampa che ci porta e' della torre vera e non si puo' togliere: e' l'unica che regge i piedi. Perche' non stoni ha colonne accese ai
# lati e macerie attorno alla porta: pezzo, grandezza, quanto a destra, quanto oltre la porta (meno: verso chi arriva), quota
IN_CIMA += [(m, g, (-12.68 + x * math.cos(math.radians(-168)) + z * math.sin(math.radians(-168)), y,
                    -59.67 - x * math.sin(math.radians(-168)) + z * math.cos(math.radians(-168)), -168.0 + gira))
            for m, g, x, z, y, gira in [*[(COLONNA, 0.8, x, z, y, 0) for x in (-8.2, 8.2) for z, y in ((-26.0, 100.2), (-8.0, 101.88), (0.5, 101.88))],
                                        (MACERIE, 0.9, -6.4, -2.4, 101.8, 0), (MACERIE, 0.8, 6.2, -2.8, 101.8, 140), (SASSI, 1.6, -5.0, -5.6, 101.8, 60),
                                        (SASSI, 1.5, 5.2, -6.2, 101.8, 200)]]


def arredi():
    """(pezzo, posto, grandezza, numero) di ogni cosa a tema, tutte al primo piano."""
    for t, (tema, scene) in enumerate(SCENE.items()):
        k = PRIMO_ARREDO + A_TEMA * t

        def cosa(m, scala, gradi, lontano, su, di_lato=0.0, gira=0.0):
            nonlocal k
            a = math.radians(ENTRA[0] + gradi)
            q = lontano * math.sin(a) + di_lato * math.cos(a), SUOLO - AFFONDA + su, lontano * math.cos(a) - di_lato * math.sin(a), ENTRA[0] + gradi + gira
            k += 1
            return m, q, (scala,) * 3, k - 1
        for j, g in enumerate(v * g for v in (1, -1) for g in ARCHI):
            # di fronte non c'e' mai la stessa scena
            for m, scala, lato, lontano, su, gira in scene[(j + j // 8) % len(scene)]:
                yield cosa(m, scala, g, lontano, su, lato, gira)
        for j, g in enumerate(v * g for v in (1, -1) for g in FRA_GLI_ARCHI):
            m, scala, lontano, su = PILASTRI[tema][j % 2]
            yield cosa(m, scala, g, lontano, su)
        for j, (g, lontano) in enumerate(SPARSI):
            m, scala = SPARSE[tema][j % len(SPARSE[tema])]
            yield cosa(m, scala, g, lontano, 0.0, gira=97 * j)
        if tema in LAGO:
            m, scala, (x, z) = LAGO[tema]
            yield m, (x, PELO, z, 0.0), scala, k
            k += 1
        else:
            for m, scala, g, lontano in CENERE:
                yield cosa(m, scala, g, lontano, CONCA - SUOLO, gira=g)
        assert k <= PRIMO_ARREDO + A_TEMA * (t + 1), (tema, k)


def in_giro(q, gradi, centro=(0.0, 0.0)):
    """Un punto girato attorno a un asse verticale."""
    a, x, z = math.radians(gradi), q[0] - centro[0], q[2] - centro[1]
    return [centro[0] + x * math.cos(a) + z * math.sin(a), q[1], centro[1] - x * math.sin(a) + z * math.cos(a)]


def fuori(pezzi):
    """Cosa cambia attorno alla torre: il terrazzo d'ingresso si chiude al posto della scalinata, torre e terrazzo vanno avanti
    di sotto, dove non si vede la fine."""
    uno = lambda n: next(p for p in pezzi if p[0] == n)
    copia = lambda p, gradi, su, centro=(0.0, 0.0): (p[0][:10], [a + b for a, b in zip(in_giro(p[1], gradi, centro), (0, su, 0))], (p[2][0], p[2][1] + gradi, p[2][2]), p[3], 0)
    bordo, lato = uno('AEG361_522_2000'), uno('AEG361_503_2003')
    anello = [bordo, copia(bordo, -45, -0.05, TERRAZZO), copia(bordo, 45, -0.1, TERRAZZO)]
    nuovi = anello[1:] + [copia(p, 0, -24.8 * l) for p in anello for l in (1, 2, 3)]
    nuovi += [copia(lato, -72 * k, -33.8 * l) for k in range(5) for l in (1, 2, 3)]
    nuovi += [(m, (-62.979, y, 36.368), (0.0, 30.0, 0.0), (1.0,) * 3, 0) for m, y in (('AEG360_041', FUORI), ('AEG360_042', -2.44))]
    angoli = [uno(f'AEG361_520_200{k}') for k in range(5)]
    nuovi += [copia(p, 0, -119.0) for p in angoli]
    # muri invisibili dove si potrebbe cadere: lungo i lati del pentagono, sulle scale e in cima. Dal
    # terrazzo invece ci si puo' buttare: si torna al piano (evento 13202622)
    for k in range(5):
        a = 30 - 72 * k
        for dist, y in ((58.42, 20.0), (59.4, 96.0)):
            for c in (-29.94, 0.0, 29.94):
                nuovi.append((MURO, in_giro((-dist, y, c), a), (0.0, a + 90.0, 0.0), (3.0,) * 3, 0))
    # le scale hanno finestre: quelle dal secondo piano al terzo nella torre vera sono buchi, e ci si cadeva dentro, fra la
    # parete e il muro di fuori. Prendono le grate delle altre scale, a specchio, e un muro invisibile chiude tutto il lato
    grate = [uno(f'AEG361_534_30{k:02d}') for k in range(7, 11)]
    nuovi += [(p[0][:10], specchio(p[1], PIANI[1]), (0.0, BUCHI, 0.0), p[3], 0) for p in grate]
    for lato, da, a in ((GRATE, -1.0, 95.0), (BUCHI, 28.0, 95.0)):
        for c in (-25.0, 0.0, 25.0):
            nuovi.append((MURO, in_giro((c, da, FINESTRE), lato), (0.0, lato, 0.0), (3.0, (a - da) / 26, 3.0), 0))
    # dietro la chiesa del piano 2 il corridoio finisce con un muro: le stesse lastre delle finestre, dentro l'arco dei pilastri (largo
    # 4.9 metri e alto 8.9), e una parete invisibile appena dietro
    x, y, z, a = guarda(*LATO_CHIESA(DIETRO, 51.85), 1.0, 1, *LATO_CHIESA(0.0, 51.85))
    nuovi.append(('AEG361_534', (x, y, z), (0.0, a, 0.0), (1.0,) * 3, 0))
    x, z = LATO_CHIESA(DIETRO - 0.2, 51.85)
    nuovi.append((MURO, (x, y - 2.0, z), (0.0, a + 180.0, 0.0), (0.78, 0.45, 1.0), 0))
    return nuovi


# i due lati con le scale (gradi): quello con le finestre chiuse e quello coi buchi, e quanto sono lontane dal centro
GRATE, BUCHI, FINESTRE = 84.0, -132.0, 55.3


def specchio(q, su):
    """Una finestra del lato chiuso, portata a specchio su quello coi buchi."""
    x, y, z = in_giro(q, -GRATE)
    return in_giro((-x, y + su, z), BUCHI)


# un muro invisibile del gioco: solo la parete, larga 10 e alta 26, col centro in basso
MURO = 'AEG099_242'
SCALINATA = ('AEG361_550', 'AEG361_523')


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
        P[per_chi[c]] = bytes(metti_la(P[per_chi[c]], giro(ESCE[k // 3], 15.8, TERRA, k // 3)))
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
    altri = fuori(pezzi)
    pezzi = [p for p in pezzi if p[0][:10] not in SCALINATA]
    conto = {}
    for m, pos, rot, scala, c in altri + [(m, p[:3], (0.0, p[3], 0.0), g if isinstance(g, tuple) else (g,) * 3, c)
                                          for m, p, g, c in [(m, p, g, 0) for m, g, p in IN_CIMA] + list(arredi()) + list(altari())]:
        conto[m] = conto.get(m, -1) + 1
        pezzi.append((f'{m}_{8000 + conto[m]}', pos, rot, scala, c))
    assert max(conto.values()) < 1000
    pezzi.sort(key=lambda z: z[0])
    # chi non sta nelle mappe che si leggono ha la riga di un pezzo della torre, che cambia solo nel nome
    modello = lambda k: gm.get(k) or cambia(cambia(gm['AEG361_520'], 'AEG361_520', k), 'AEG361', k[:6])
    # modelli: prima quelli che c'erano (senza Colosseo), poi quelli della torre
    prima = [nome(x) for x in M]
    # qualcuno il Colosseo ce l'ha gia'
    M[:] = [x for x in M if not nome(x).startswith('AEG579')] + [modello(k) for k in sorted({z[0][:10] for z in pezzi} - set(prima))]
    dove = {nome(x): k for k, x in enumerate(M)}
    fissi = sum(not m.startswith('AEG') for m in prima)
    assert len(dove) == len(M) and [nome(x) for x in M[:fissi]] == prima[:fissi]
    nuove = []
    for m, pos, rot, scala, c in pezzi:
        x = bytearray(cambia(esempio, 'AEG579_061_1000', m))
        struct.pack_into('<i', x, 8, int(m[-4:]))
        struct.pack_into('<9f', x, 32, *pos, *rot, *scala)
        struct.pack_into('<i', x, qg(x, 96), c)
        assert struct.unpack_from('<h', x, qg(x, 104) + 0x1c)[0] == -1
        if m[:10] in ACCESI:
            struct.pack_into('<h', x, qg(x, 104) + 0x1c, 0)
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
            struct.pack_into('<6f', x, 20, *dati[0], 0.0, dati[2], 0.0)
            struct.pack_into('<3f', x, 0x80, dati[1][0], dati[1][2], dati[1][1])
        else:
            struct.pack_into('<6f', x, 20, *dati[:3], 0.0, dati[3], 0.0)
        Z.append(bytes(x))
    assert len({nome(x) for x in Z}) == len(Z)
    # si arriva sul terrazzo, girati verso la porta: ognuno nel suo posto, e si comincia quando si entra
    for k, x in enumerate(Z):
        c = [q for q in (INIZIA, *ARRIVI) if struct.pack('<i', q) in x]
        if not c or ig(x, 0x2c) > ultimo - len(ZONE) - len(PUNTI):
            continue
        x = bytearray(x)
        if c == [INIZIA]:
            struct.pack_into('<3f', x, 20, 0.0, -3.6, 0.0)
            struct.pack_into('<3f', x, 0x80, 44.0, 44.0, 20.0)
        else:
            di_lato = {1: 2.0, 2: -2.0}.get(c[0] % 100, 0.0)
            x0, y0, z0 = in_giro((di_lato, FUORI + 0.05, 62.0), ENTRA[0])
            struct.pack_into('<6f', x, 20, x0, y0, z0, 0.0, ENTRA[0], 0.0)
        Z[k] = bytes(x)
    # la scatola delle luci arriva fino in cima
    k = next(k for k, x in enumerate(Z) if nome(x) == 'Env_Box010')
    x = bytearray(Z[k])
    assert struct.unpack_from('<3f', x, 0x88) == (220.0, 220.0, 125.0)
    struct.pack_into('<f', x, 0x90, 175.0)
    Z[k] = bytes(x)


# a ogni piano un mercante diverso. Al primo quello di sempre (un oggetto, col personaggio invisibile che parla), al secondo il
# mercante nomade, al terzo la piccola giara della Rotonda: modello, mente, scheda, animazione da seduti ed effetto, come nelle
# mappe del gioco (m32_00 e m10_00). Merce e dialoghi restano quelli del piano
CHI_VENDE = {MERCANTI[1]: ('c3200', 32000000, 32000000, 702, 99000), MERCANTI[2]: ('c4491', 1, 44910000, 30016, 0)}


def invasori(b):
    """I posti degli invasori, subito dopo gli altri mostri: chi indica una parte per numero scala. Copiati dal duellante del Colosseo, che e'
    fatto come loro (un personaggio da vestire); chi sono davvero lo scrive la mod."""
    testa, S = smonta(b)
    T = sezioni(S)
    M, P = T['MODEL_PARAM_ST'], T['PARTS_PARAM_ST']
    chi = lambda x: ig(x, qg(x, 96))
    primo = next(k for k, x in enumerate(P) if ig(x, 12) == 2)
    ultimo = primo + sum(ig(x, 12) == 2 for x in P)
    assert all(ig(x, 12) == 2 for x in P[primo:ultimo])
    for j, x in enumerate(P):
        x = bytearray(x)
        t = qg(x, 104)
        for o in {2: (28,), 13: (68, 76)}.get(ig(x, 12), ()):
            if ig(x, t + o) >= ultimo:
                struct.pack_into('<i', x, t + o, ig(x, t + o) + len(INVASORI))
        P[j] = bytes(x)
    da = next(x for x in P if chi(x) == 13200802)
    assert nome(da) == 'c0000_9000' and nome(M[ig(da, 20)]) == 'c0000'
    fila = max(ig(x, 16) for x in P if ig(x, 12) == 2) + 1
    nuovi = []
    for k, c in enumerate(INVASORI):
        (_, posti, (tx, tz)), y0 = SALITE[k // 2], 0.05
        x0, y, z0 = posti[k % 2]
        x = metti_la(cambia(da, nome(da), 'c0000_%d' % (9100 + k)), (x0, y + y0, z0, math.degrees(math.atan2(x0 - tx, z0 - tz))))
        struct.pack_into('<i', x, 8, 9100 + k)
        struct.pack_into('<i', x, 16, fila + k)
        e, d = qg(x, 96), qg(x, 104)
        struct.pack_into('<i', x, e, c)
        assert ig(x, e + 28) == 13205800 and struct.unpack_from('<5i', x, d + 8) == (25000, 521050700, 0, 0, 30401)
        struct.pack_into('<i', x, e + 28, 0)
        struct.pack_into('<2i', x, d + 8, 600030000, 600030010)
        struct.pack_into('<i', x, d + 24, 30000)
        nuovi.append(bytes(x))
    P[ultimo:ultimo] = nuovi
    q = ig(da, 20)
    m = bytearray(M[q])
    struct.pack_into('<i', m, 24, ig(m, 24) + len(INVASORI))
    M[q] = bytes(m)
    for x in P:
        if ig(x, 12) == 2:
            assert nome(P[ig(x, qg(x, 104) + 28)])[:1] == 'h', nome(x)
    assert len({nome(x) for x in P}) == len(P) and sum(chi(x) in INVASORI for x in P) == len(INVASORI)
    r = monta(testa, S)
    assert monta(*smonta(r)) == r
    return r


def venditori(b):
    testa, S = smonta(b)
    T = sezioni(S)
    M, P = T['MODEL_PARAM_ST'], T['PARTS_PARAM_ST']
    nomi, spostati = [nome(x) for x in M], 0
    for k, x in enumerate(P):
        x = bytearray(x)
        c = ig(x, qg(x, 96))
        if c in CHI_VENDE:
            modello, mente, scheda, posa, effetto = CHI_VENDE[c]
            d, q, vecchio = qg(x, 104), nomi.index(modello), ig(x, 20)
            assert nome(x)[:5] == 'c1000' and struct.unpack_from('<2i', x, d + 8) == (1, 10000000) and struct.unpack_from('<3i', x, d + 56) == (-1, -65281, 0)
            struct.pack_into('<2i', x, d + 8, mente, scheda)
            struct.pack_into('<i', x, d + 56, posa)
            struct.pack_into('<i', x, d + 64, effetto)
            struct.pack_into('<i', x, 20, q)
            for j, piu in ((q, 1), (vecchio, -1)):
                m = bytearray(M[j])
                struct.pack_into('<i', m, 24, ig(m, 24) + piu)
                M[j] = bytes(m)
            x = cambia(x, nome(x), modello + nome(x)[5:])
        elif c in OGG_MERCANTI[1:]:
            # l'oggetto resta, per gli eventi che lo accendono, ma sotto terra
            struct.pack_into('<f', x, 36, -250.0)
            spostati += 1
        P[k] = bytes(x)
    assert spostati == 2 and {nome(x)[:5] for x in P if ig(x, qg(x, 96)) in CHI_VENDE} == {v[0] for v in CHI_VENDE.values()}
    assert len({nome(x) for x in P}) == len(P)
    r = monta(testa, S)
    assert monta(*smonta(r)) == r
    return r


def eventi(d, func, m12):
    """Dagli eventi del Colosseo con un boss solo ai tre piani, e in cima il passaggio dal Signore."""
    E = d.E
    zero, comparsa, spenti, buio = 0, 13202595, 13202596, 13202599
    nostri = {*DOVE, *BOSS[1:], *CADUTI, TREGUA, *OGG_GRAZIE, *OGG_MERCANTI, *OGG_TAVOLI, *PORTE, *ZONE, *PUNTI, *INVASORI, *SEGNI, *INVASIONI, *ALTARI,
              *(a[3] for a in altari())}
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
    # nella zona (1) o fuori (0), in un gruppo di condizioni: 0 aspetta, 1 vuole tutto, 255 basta una
    sta = lambda g, si, z, chi=10000: i(3, 2, (g & 255, si, 0, 0), chi, z, 1)
    se = lambda g, si, n: i(3, 0, (g & 255, si, 0, 0), n)
    # il primo che arriva fa partire tutto il gruppo: gli altri vedono spegnersi la tregua
    arrivati = lambda z: [sta(255, 1, z), se(255, 0, TREGUA), i(0, 0, (0, 1, 255, 0))]
    # chi e' in carne e ossa non si puo' ferire, come alla Rotonda
    bottega = lambda f, si: [*mostra(MERCANTI[f], si), *[i(2004, 15, c, 1) for c in (MERCANTI[f],) if si and c in CHI_VENDE], *oggetto(OGG_MERCANTI[f], si), *mostra(TAVOLI[f], si), *oggetto(OGG_TAVOLI[f], si)]
    L = [q for f in range(3) for q in bottega(f, 0)]
    for f in range(3):
        L += [i(2009, 12, OGG_GRAZIE[f], 0, 5.0), comune(f, 90015004, OGG_GRAZIE[f], GRAZIE[f])]
    L += [comune(k, 9005811, via, p, 4, 0) for k, (p, (_, _, _, via)) in enumerate(PORTE.items()) if via]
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
    nuovi = [13202620, 13202621, 13202622, *range(13202625, 13202628), *range(13202630, 13202650)]
    assert not set(nuovi) & set(E)
    E[13202620] = [0, [SOLO_QUI, fine_se(R.INIZIO, 1), i(1001, 0, 2.0), i(2007, 19, R.GIORNI[0])], []]
    resta = []
    for k, c in enumerate(BOSS[1:], 1):
        resta += [se_spento_salta(CADUTI[k - 1], 2), se_acceso_salta(TREGUA, 1), se_spento_salta(CADUTI[k], 2), i(2004, 5, c, 0), i(2004, 1, c, 0)]
    sparisce = lambda c: [i(2004, 5, c, 0), i(2004, 1, c, 0)]
    compare = lambda c: [i(2004, 5, c, 1), i(2004, 1, c, 1), i(2003, 18, c, 63020, 0, 1.0)]
    for f, n in enumerate(INVASIONI):
        resta += [se_acceso_salta(n, 4), *sparisce(INVASORI[2 * f]), *sparisce(INVASORI[2 * f + 1])]
    E[13202621] = [1, resta, []]
    # chi cade dalle scale torna al piano dove si trovava, e l'evento ricomincia
    PUNTI_QUI = tuple(PUNTI)
    riporta = lambda p: i(2004, 41, 10000, 1, p, -1)
    E[13202622] = [1, [SOLO_QUI, sta(0, 1, SOTTO),
                       se_spento_salta(CADUTI[5], 2), riporta(PUNTI_QUI[2]), i(1000, 4, (1, 0, 0, 0)),
                       se_spento_salta(CADUTI[2], 2), riporta(PUNTI_QUI[1]), i(1000, 4, (1, 0, 0, 0)),
                       riporta(PUNTI_QUI[0]), i(1000, 4, (1, 0, 0, 0))], []]
    # un combattimento in corso in questo piano: cominciato, non finito, e niente tregua. In un gruppo di condizioni
    si_combatte = lambda g, f: [se(g, 1, CADUTI[3 * f - 1] if f else R.INIZIO), se(g, 0, CADUTI[3 * f + 2]), se(g, 0, TREGUA)]
    da_capo = i(1000, 4, (1, 0, 0, 0))
    for f, porta in enumerate(INGRESSI):
        # le porte d'ingresso, ognuno la sua: aperta finche' si e' fuori; dentro da tre metri si chiude alle spalle, e resta chiusa. Con un
        # boss in campo e' chiusa anche per chi e' fuori, se no il boss gli andrebbe incontro: ma chi e' fuori ci passa lo stesso
        si_vede, spento = lambda si: i(2005, 3, porta, (si, 0, 0, 0)), i(2006, 5, porta, (1, 0, 0, 0))
        basta = [se(254, 0, CADUTI[3 * f - 1] if f else R.INIZIO), se(254, 1, CADUTI[3 * f + 2]), se(254, 1, TREGUA)]
        E[13202630 + f] = [1, [SOLO_QUI, si_vede(0), spento, *si_combatte(1, f), i(0, 0, (255, 1, 1, 0)), sta(255, 1, OLTRE[f]), i(0, 0, (0, 1, 255, 0)),
                               si_vede(1), spento, i(2006, 4, porta, 101, 4), *basta, i(0, 0, (2, 1, 254, 0)), sta(2, 0, DENTRO[f]), i(0, 0, (0, 1, 2, 0)), da_capo], []]
        E[13202633 + f] = [1, [SOLO_QUI, *si_combatte(1, f), sta(1, 1, SOGLIE[f]), i(0, 0, (0, 1, 1, 0)), riporta(PUNTI_QUI[f]), i(1001, 0, 2.0), da_capo], []]
        # chi resta fuori un minuto intero mentre c'e' un boss in campo ci viene portato
        fuori_piano = lambda g: [*si_combatte(g, f), sta(g, 0, DENTRO[f])]
        E[13202625 + f] = [1, [SOLO_QUI, *fuori_piano(1), i(0, 0, (0, 1, 1, 0)), i(1001, 0, 60.0), *fuori_piano(2), i(1000, 1, (1, 1, 2, 0)), da_capo,
                               riporta(PUNTI_QUI[f]), i(1001, 0, 2.0), da_capo], []]
        # gli invasori: spenti finche' non si sale, e solo se la mod ha deciso che ci sono
        uno, due = INVASORI[2 * f:2 * f + 2]
        E[13202636 + f] = [0, [*sparisce(uno), *sparisce(due), flag(SEGNI[2 * f], 1), sta(255, 1, SCALE[f], 20000), se(255, 1, INVASIONI[f]), i(0, 0, (0, 1, 255, 0)),
                               accendi(INVASIONI[f]), *compare(uno), se_spento_salta(SEGNI[2 * f + 1], 4), i(1001, 0, 1.5), *compare(due)], []]
        # caduti: contano per le reliquie di chi batte gli invasori, come nel gioco, e alla fine la sua scritta
        for j, x in enumerate((uno, due)):
            E[13202639 + 2 * f + j] = [0, [flag(INVASIONI[f], 1), i(4, 0, 0, x, 1, 1.0), i(2003, 31, 8155, 3, 4)], []]
        E[13202645 + f] = [0, [SOLO_QUI, flag(INVASIONI[f], 1), i(4, 0, 0, uno, 1, 1.0), se_spento_salta(SEGNI[2 * f + 1], 1), i(4, 0, 0, due, 1, 1.0),
                               i(1001, 0, 1.0), i(2007, 19, 1100)], []]
    # gli altari: come le chiese del gioco (90005919), un'ampolla in piu' e le altre di nuovo piene. Solo a chi lo tocca
    for k, n in enumerate(ALTARI):
        E[13202648 + k] = [0, [SOLO_QUI, i(3, 24, 0, TOCCA, PRIMO_ALTARE + PER_POSTO * k),
                               i(2006, 3, 2, 10000, 905, 305033), i(2004, 86), i(2004, 87), qui(n, 1)], []]
    for k in range(9):
        caduto, arriva, f = 13202600 + k, 13202610 + k, k // 3
        assert not {caduto, arriva} & set(E)
        nuovi += [caduto, arriva]
        prima = [flag(CADUTI[k - 1], 1)] if k else []
        E[caduto] = [0, [fine_se(CADUTI[k], 1), *prima, i(4, 2, 0, BOSS[k], 0, 0.0, 0, 1.0), i(1001, 0, 3.0),
                         i(2010, 2, 0, 5, 888880000), i(2007, 19, 1020), i(2010, 10, R.MUSICA, -1),
                         i(2003, 11, 0, BOSS[k], 0, NOMI[k]), i(2003, 102, 0, -1, 0), accendi(CADUTI[k])], []]
        # vita e ampolle come dopo un boss notturno, poi la pausa. I premi escono dopo che la mod ha deciso cosa c'e' dentro
        pausa = [flag(CADUTI[k], 1), i(2004, 8, 20000, 102121), i(1001, 0, 0.1), i(2004, 47),
                 accendi(TREGUA), i(2006, 3, 0, OGG_GRAZIE[f], 200, 1060), i(1001, 0, 1.5), *(bottega(f, 1) if k % 3 == 2 else []),
                 se_acceso_salta(SENZA_PREMI, len(PREMI[k])), *[i(2004, 37, c) for c in PREMI[k]]]
        if k == 8:
            # la porta del terzo piano si apre; in cima, schermo nero e via dal Signore
            E[arriva] = [0, [*pausa, *arrivati(CIMA), i(2007, 19, R.GIORNI[2]), i(1001, 0, 2.0), spegni(TREGUA), NERO, i(1001, 0, 2.0),
                             spegni(R.INIZIO), *passaggio(m12)], []]
            continue
        if k % 3 == 2:
            # si sale quando si vuole: il piano dopo comincia quando ci si arriva
            pausa += [*arrivati((PIANO_2, PIANO_3)[f]), se_spento_salta(TREGUA, 1), i(1001, 0, ARRIVO), spegni(TREGUA)]
        else:
            pausa += [i(1001, 0, PAUSA), spegni(TREGUA)]
        c, n = BOSS[k + 1], NOMI[k + 1]
        vivo = [i(2004, 5, c, 1), i(2004, 1, c, 1), i(2010, 10, R.MUSICA, 0), i(2003, 102, 0, n, 0), i(2003, 102, 1, n, c)]
        barra = i(2003, 11, 1, c, 0, n)
        subito = [*vivo, barra, BASTA]
        E[arriva] = [0, [se_spento_salta(CADUTI[k + 1], 2), i(2004, 4, c, 0), BASTA,
                         se_spento_salta(CADUTI[k], len(subito)), *subito,
                         i(2004, 5, c, 0), i(2004, 1, c, 0), *pausa,
                         i(2010, 2, 10000, 1, RINTOCCO), i(2006, 3, 2, c, 900, LUCE), i(1001, 0, 2.5),
                         i(2006, 3, 2, c, 900, FORMA), i(1001, 0, 4.0), *vivo, i(1001, 0, 2.0), barra], []]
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


def sposta(h, di):
    """Una rete di camminata in un altro posto: vertici, riquadro e riquadro dell'albero (i cui nodi sono relativi, quindi
    restano giusti). Con quante facce ha."""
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
        struct.pack_into('<3f', h, o, *(v + di[a] for a, v in enumerate(struct.unpack_from('<3f', h, o))))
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


# il gioco ha tre reti per il Colosseo: una vera e due vuote, quelle dei muri invisibili. La prima diventa quella della torre
# vera, che ha tutti e tre i piani, le scale e la cima; le vuote restano vuote
VERA = 1000


def reti(nva, nvm, torre):
    V, facce = voci(nvm), {}
    nuovi = {m: nvm[da:da + c] for _, m, da, c in V}
    della_torre = {m: torre[da:da + c] for _, m, da, c in voci(torre)}
    for l in 'no':
        m = f'{l}13_20_00_00_{VERA:06d}.hkx'
        assert m in nuovi
        nuovi[m], facce[l] = sposta(della_torre[f'{l}60_45_36_40_453600.hkx'], SCARTO)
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
        quante = facce['no'[k // 3]] if modello == VERA else 0
        struct.pack_into('<i', a, e + 0x38, conto)
        assert (ig(nva, e + 0x40) > 0) == (modello == VERA) and (k % 3 == 0) == (modello == VERA)
        struct.pack_into('<i', a, e + 0x40, quante)
        conto += quante
    print('facce delle reti', facce)
    return bytes(a), bytes(o)


def luci(b, dentro):
    """Le luci della torre vera, portate qui. Senza `dentro` ne resta una sola, sotto terra: per l'Arena, dove non ce ne sono."""
    b, lunga = bytearray(b), 232
    n, nomi = ig(b, 8), ig(b, 12)
    da = len(b) - n * lunga
    assert ig(b, 4) == 19 and ig(b, 20) == lunga and da == 0x3c + nomi
    v = []
    for k in range(n):
        x = b[da + lunga * k:da + lunga * (k + 1)]
        p = [a + s for a, s in zip(struct.unpack_from('<3f', x, 0x38), SCARTO)]
        if math.hypot(p[0], p[2]) < 75 and -5 < p[1] < 125:
            struct.pack_into('<3f', x, 0x38, *p)
            v.append(x)
    assert len(v) > 20, len(v)
    if not dentro:
        v = v[:1]
        struct.pack_into('<3f', v[0], 0x38, 0.0, -3000.0, 0.0)
    struct.pack_into('<i', b, 8, len(v))
    print('luci', len(v))
    return bytes(b[:da]) + b''.join(v)


# L'occhio di chi gioca, come nella torre vera (m60_00_0040): al Colosseo e' fermo e tarato sul sole a picco, e qui dentro il
# sole non arriva. Le misure sono in stop: con +1 di adattamento si vede da due a quattro volte di piu'. Fuori il sole cala
OCCHIO = {'ToneMap-Exposure': 4.5, 'ToneMap-Enable AutoExposure': 1, 'ToneMap-AutoExposure LightAdapt Speed': 0.25,
          'ToneMap-AutoExposure DarkAdapt Speed': 0.25, 'ToneMap-AutoExposure Middle Gray': -7.0, 'ToneMap-AutoExposure Center Weight': 3.0,
          'ToneMap-AutoExposure Adaption Max': 1.0, 'ToneMap-AutoExposure Adaption Min': -0.5}
SOLE = ('Directional Light DiffColor0', 0.6)


def valori(b):
    """Nome di ogni valore di un gparam: tipo, quanti, dove stanno."""
    h, v = struct.unpack_from('<13i', b, 0), {}
    assert b[:8] == 'filt'.encode('utf-16le') and h[2] == 6
    for g in range(h[4]):
        o = h[7] + ig(b, h[6] + 4 * g)
        for k in range(ig(b, o)):
            p = h[9] + ig(b, h[8] + ig(b, o + 4) + 4 * k)
            e = p + 12
            while b[e:e + 2] != b'\0\0':
                e += 2
            v[b[p + 12:e].decode('utf-16le').replace('GS Presents - ', '')] = b[p + 10], struct.unpack_from('<H', b, p + 8)[0], h[10] + ig(b, p)
    return v


def occhio(b):
    """La luce del Colosseo (m13_20_0000.gparam) con l'occhio della torre vera."""
    v, b = valori(b), bytearray(b)
    for n, x in OCCHIO.items():
        tipo, quanti, o = v[n]
        assert (tipo, quanti) == (7 if isinstance(x, int) else 9, 1), n
        struct.pack_into('<i' if tipo == 7 else '<f', b, o, x)
    tipo, quanti, o = v[SOLE[0]]
    assert tipo == 14
    for k in range(quanti):
        struct.pack_into('<f', b, o + 16 * k + 12, SOLE[1])
    return bytes(b)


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
    m12m, del_colosseo = altre[-1], lambda: Eventi(apri(os.path.join(prova, 'event', EVENTI), OO))
    coi_suoi = lambda d, boss, comincia: evocatori.eventi(d, boss, comincia, daybreak, OO).scrivi()
    fatti = {MAPPA: invasori(venditori(evocatori.mappa(mappa(m, van('m60_45_36_40.msb.dcx'), altre), m12m, [v[0] for v in CHI_VENDE.values()]))),
             EVENTI: coi_suoi(eventi(del_colosseo(), func, m12e), BOSS, (R.INIZIO, *CADUTI[:-1]))}
    # anche al Colosseo con un boss solo
    solo = {MAPPA: evocatori.mappa(apri(os.path.join(prova, 'map/mapstudio', MAPPA), OO), m12m), EVENTI: coi_suoi(del_colosseo(), BOSS[:1], (R.INIZIO,))}
    fatti[NVA], fatti[NVM] = reti(van(NVA), van(NVM), van('m60_45_36_40.nvmhktbnd.dcx'))
    della_torre = van('m60_45_36_40_0000.btl.dcx')
    fatti[LUCI] = luci(della_torre, True)
    colosseo = open(os.path.join(orig, 'data0_' + OCCHI), 'rb').read()
    fatti[OCCHI] = occhio(apri(os.path.join(orig, 'data0_' + OCCHI), OO))
    for c in ('torre', 'solo'):
        os.makedirs(os.path.join(uscita, c), exist_ok=True)
    for f, d in fatti.items():
        p = os.path.join(uscita, 'torre', f)
        open(p, 'wb').write(chiudi(d, OO))
        assert apri(p, OO) == d
        print(f, os.path.getsize(p))
    for f, d in solo.items():
        open(os.path.join(uscita, 'solo', f), 'wb').write(chiudi(d, OO))
    for f in COLLISIONI:
        b = open(os.path.join(orig, 'data2_' + f), 'rb').read()
        open(os.path.join(uscita, 'torre', f), 'wb').write(collisioni(b))
    open(os.path.join(uscita, 'solo', LUCI), 'wb').write(chiudi(luci(della_torre, False), OO))
    # per l'Arena occhio, rete e collisioni sono quelli del gioco, com'e'
    open(os.path.join(uscita, 'solo', OCCHI), 'wb').write(colosseo)
    for f in (NVA, NVM, *COLLISIONI):
        open(os.path.join(uscita, 'solo', f), 'wb').write(open(os.path.join(orig, 'data2_' + f), 'rb').read())


if __name__ == '__main__':
    if len(sys.argv) != 6:
        sys.exit(__doc__)
    crea(*sys.argv[1:6])
