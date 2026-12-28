"""Crea la schermata "Modifica" partendo dalla lista di comandi del gioco (01_070_CommandList.gfx).
uso: crea_gfx.py lista.gfx uscita.gfx [misure.rs [pezzi.json [pezzi_arena.json]]]
Cornici, pulsanti, caselle e sfondo sono immagini del gioco: cosi' seguono da sole il colore dell'interfaccia."""
import json, struct, sys, math

class Bit:
    def __init__(s): s.v = []
    def u(s, x, n): s.v += [(x >> (n - 1 - i)) & 1 for i in range(n)]; return s
    def i(s, x, n): return s.u(x & ((1 << n) - 1), n)
    def fine(s):
        v = s.v + [0] * (-len(s.v) % 8)
        return bytes(int(''.join(map(str, v[i:i + 8])), 2) for i in range(0, len(v), 8))
def larg(*x): return max((abs(v) if v >= 0 else abs(v) - 1).bit_length() for v in x) + 1
tw = lambda x: round(x * 20)
def rett(x0, x1, y0, y1):
    v = [tw(k) for k in (x0, x1, y0, y1)]; n = larg(*v); b = Bit().u(n, 5)
    for k in v: b.i(k, n)
    return b.fine()
def matrice(x, y, sx=None, sy=None):
    b = Bit()
    if sx is None: b.u(0, 1)
    else:
        a = [round(sx * 65536), round(sy * 65536)]; n = larg(*a); b.u(1, 1).u(n, 5).i(a[0], n).i(a[1], n)
    b.u(0, 1); v = [tw(x), tw(y)]; n = larg(*v); b.u(n, 5).i(v[0], n).i(v[1], n)
    return b.fine()
def tag(c, d, lungo=False):
    return struct.pack('<H', c << 6 | (len(d) if len(d) < 63 and not lungo else 63)) + (struct.pack('<I', len(d)) if len(d) >= 63 or lungo else b'') + d
def posa(prof, char, x, y, nome=None, sx=None, sy=None):
    return tag(26, bytes([6 | (32 if nome else 0)]) + struct.pack('<HH', prof, char) + matrice(x, y, sx, sy) + (nome.encode() + b'\0' if nome else b''))
def sprite(i, corpo): return tag(39, struct.pack('<HH', i, 1) + corpo + tag(1, b'') + tag(0, b''), True)
def sfumatura(verso, da, lungo, passi):
    """riempimento sfumato: 'h' da sinistra a destra, 'v' dall'alto in basso; passi = (posto 0-1, colore)"""
    k = round(lungo * 20 / 32768 * 65536); n = larg(k, -k); m = Bit(); cen = tw(da + lungo / 2)
    if verso == 'h': m.u(1, 1).u(n, 5).i(k, n).i(k, n).u(0, 1); v = [cen, 0]
    else: m.u(1, 1).u(1, 5).i(0, 1).i(0, 1).u(1, 1).u(n, 5).i(k, n).i(-k, n); v = [0, cen]
    n = larg(*v); m.u(n, 5).i(v[0], n).i(v[1], n)
    return b'\x10' + m.fine() + bytes([len(passi)]) + b''.join(bytes([round(255 * x)]) + bytes(c) for x, c in passi)
def forma(i, ff):
    """ff: (contorni in senso orario, riempimento); un contorno in senso opposto e' un buco"""
    P = [q for cc, _ in ff for c in cc for q in c]
    d = struct.pack('<H', i) + rett(min(q[0] for q in P), max(q[0] for q in P), min(q[1] for q in P), max(q[1] for q in P))
    d += bytes([len(ff)]) + b''.join(sfumatura(*r) if isinstance(r[0], str) else b'\0' + bytes(r) for _, r in ff) + b'\0'
    nf = len(ff).bit_length(); b = Bit().u(nf, 4).u(0, 4)
    for k, (cc, _) in enumerate(ff):
        for c in cc:
            v = [(tw(x), tw(y)) for x, y in c]; n = larg(*v[0])
            b.u(0, 1).u(0b00101, 5).u(n, 5).i(v[0][0], n).i(v[0][1], n).u(k + 1, nf)
            for (x0, y0), (x1, y1) in zip(v, v[1:] + v[:1]):
                dx, dy = x1 - x0, y1 - y0
                if dx or dy: n = max(larg(dx, dy), 2); b.u(0b11, 2).u(n - 2, 4).u(1, 1).i(dx, n).i(dy, n)
    b.u(0, 6)
    return tag(32, d + b.fine())
def ret(x, y, w, h, r=0):
    """rettangolo, con gli angoli arrotondati se r > 0"""
    if not r: return [(x, y), (x + w, y), (x + w, y + h), (x, y + h)]
    return [(cx + r * math.cos(math.radians(a)), cy + r * math.sin(math.radians(a))) for cx, cy, da in ((x + w - r, y + r, -90), (x + w - r, y + h - r, 0), (x + r, y + h - r, 90), (x + r, y + r, 180)) for a in range(da, da + 91, 18)]
def cerchio(r, verso=1): return [(r * math.cos(2 * math.pi * k / 28), r * math.sin(2 * math.pi * k / 28)) for k in range(28)][::verso]
def immagine(i, nome, w, h): return tag(1009, struct.pack('<HHHHH', i, 0, 13, w, h) + bytes([len(nome)]) + nome.encode() + bytes([len(nome) + 4]) + nome.encode() + b'.tga', True)
def posa_img(prof, char, alfa=256):
    # le immagini del gioco sono fatte per il 4K
    return tag(70, bytes([14, 16]) + struct.pack('<HH', prof, char) + matrice(0, 0, .5, .5) + Bit().u(1, 2).u(10, 4).i(256, 10).i(256, 10).i(256, 10).i(alfa, 10).fine())
def testo(i, w, h, px, allinea, t, colore=(0xc4, 0xc9, 0xce)):
    a = {'left': 0, 'right': 1, 'center': 2}[allinea]
    html = f'<p align="{allinea}"><font size="{px}" color="#{bytes(colore).hex()}" letterSpacing="0.00" kerning="0">{t}</font></p>'
    return tag(37, struct.pack('<H', i) + rett(0, w, 0, h) + b'\x8c\xb3MenuFont_01\0' + struct.pack('<H', px * 20) + bytes(colore) + b'\xff' + bytes([a]) + bytes(8) + b'\0' + html.encode() + b'\0')

# Misure sullo schermo 1920x1080. Ogni voce ha due valori: selettore chiuso e selettore aperto; la mod passa dall'uno all'altro.
FUORI = -3000
G = dict(
    PANNELLO=[(50, 284, 890, 688)] * 2,
    TASTO=[(700, 236, 238, 42)] * 2,
    PARTI=[(74, 296, 400), (74, 296, 272)],                               # x, y, larghezza della colonna
    TITOLO=[(520, 296, 396), (388, 296, 400)],
    DIVISORE=[(496, 302), (366, 302)],
    TASTINI=[(74, 344, 400, 34, 28), (74, 344, 272, 34, 28)],             # x, y, larghezza della colonna, passo, altezza
    RIGHE=[(66, 412, 42, 874), (66, 288, 40, 694)],                       # x, larghezza, passo, fondo
    DOPO=[(520, 344, 154, 54), (511, 714, 115, 34)],
    PRIMA=[(388, 714, 115, 34)] * 2,
    RGB=[(690, 338), (640, 688)],
    CODICE=[(690, 364, 222, 34), (638, 714, 150, 34)],
    QUAD=[(388, 344, 400, 300)] * 2,
    BARRA=[(388, 660, 400, 24)] * 2,
    # griglie: x, y, passo x, passo y, colonne, larghezza, altezza
    CASELLE=[(520, 434, 50, 50, 8, 42, 42), (388, 762, 50, 50, 8, 42, 42)],
    USATI=[(520, 564, 50, 50, 8, 42, 42), (822, 344, 50, 50, 2, 42, 42)],
    PRESET=[(520, 694, 50, 0, 8, 42, 32), (76, 726, 34, 0, 8, 30, 28)],
    VARIANTI=[(520, 766, 50, 36, 8, 42, 30), (76, 794, 34, 30, 8, 30, 26)],
    TTAVOLOZZA=[(520, 406)] * 2,
    TUSATI=[(520, 535), (822, 296)],
    TPRESET=[(520, 666), (76, 698)],
    TVARIANTI=[(520, 737), (76, 764)],
    ORIGINALE=[(74, 884, 195, 38), (388, 864, 195, 38)],
    TUTTO=[(279, 884, 195, 38), (593, 864, 195, 38)],
)
VOCI, VP = 8, 52                                   # voci vere del gioco: fuori dallo schermo, servono solo ai tasti
QUANTE = 12                                       # righe della lista
NOMI = ['Tutta la skin', 'Vestiti', 'Armatura', 'Cuoio', 'Pelle', 'Capelli', 'Accessori', 'Armi', 'Abilità', 'Tutto', 'Finestre', 'Tasti e icone', 'Gioco', 'Giocatori']
# immagini che si allargano senza deformare i bordi: nome, misure, bordo da non deformare (ai lati e sopra/sotto), margine vuoto (tutto in pixel 4K)
TAGLI = dict(
    PANN=('MENU_In_bg_27', 340, 340, 48, 48, 0), QUADRO=('MENU_In_bg_32', 340, 340, 48, 48, 0), FASCIA=('MENU_In_bg_31', 440, 70, 34, 20, 0),
    BOTTONE=('MENU_In_bg_21', 428, 108, 44, 40, 14), CURSORE=('MENU_In_Cursor_07', 428, 110, 50, 34, 11),
    CASELLA=('MENU_In_bg_10', 64, 64, 12, 12, 0), ANELLO=('MENU_In_Cursor_11', 50, 50, 14, 14, 3))
SEMPLICI = dict(LINEA=('MENU_In_Line_00', 1220, 8), VERTICALE=('MENU_Cmn_scrollBar_00', 10, 1270), RIGA=('MENU_In_Cursor_12', 524, 86), FONDO=('MENU_Cmn_bg_01', 3840, 2160))
# finestra dell'arena: lettera, quanti, che cosa; l'ordine e' quello di disegno
ARENA = [('P', 4, 'PANN'), ('K', 26, 'CASELLA'), ('B', 2, 'BOTTONE'), ('C', 12, 'CURSORE'), ('L', 26, 'TENUE'), ('G', 10, 'LINEA'), ('V', 4, 'FILO'), ('T', 50, 'sinistra'), ('D', 40, 'grigia'), ('M', 34, 'centro'), ('I', 26, 'icona'), ('S', 10, 'rombo')]
VELO = 176                                        # quanto copre lo sfondo: 0 trasparente, 255 pieno
def largo(t, px):
    """larghezza di una scritta nel carattere del gioco"""
    return px * sum(.62 if c.isupper() else {'i': .26, 'l': .26, ' ': .25, 't': .33, 'r': .35, 's': .37, 'e': .42, 'a': .42, 'm': .78}.get(c, .49) for c in t)

b = open(sys.argv[1], 'rb').read(); q = 8 + (5 + 4 * (b[8] >> 3) + 7) // 8 + 4
def leggi(p, fine):
    r = []
    while p < fine:
        h, = struct.unpack('<H', b[p:p + 2]); p += 2; c = h >> 6; l = h & 63
        if l == 63: l, = struct.unpack('<I', b[p:p + 4]); p += 4
        r.append((c, p, b[p:p + l])); p += l
        if c == 0: break
    return r
def prof(d): return struct.unpack('<H', d[1:3])[0]
def cambia_matrice(d, *m):
    """sostituisce la matrice in un PlaceObject2"""
    f = d[0]; o = 5 if f & 2 else 3
    bits = ''.join(f'{x:08b}' for x in d[o:]); k = 0
    for _ in range(2):
        k += 1
        if bits[k - 1] == '1': n = int(bits[k:k + 5], 2); k += 5 + 2 * n
    n = int(bits[k:k + 5], 2); k += 5 + 2 * n
    return d[:o] + matrice(*m) + d[o + (k + 7) // 8:]

def neutra(d, alfa=None):
    """tinta fissa di un PlaceObject2: resta solo la trasparenza, cosi' il colore e' quello della finestra sotto"""
    f = d[0]
    if not f & 8: return d
    o = 5 if f & 2 else 3; bits = ''.join(f'{x:08b}' for x in d[o:]); k = 0
    if f & 4:
        for _ in range(2):
            k += 1
            if bits[k - 1] == '1': k += 5 + 2 * int(bits[k:k + 5], 2)
        k += 5 + 2 * int(bits[k:k + 5], 2); k = (k + 7) // 8 * 8
    a = k; ad, mu = bits[k] == '1', bits[k + 1] == '1'; n = int(bits[k + 2:k + 6], 2); k += 6
    assert mu
    if alfa is None: alfa = int(bits[k + 3 * n:k + 4 * n], 2)
    k += 4 * n * (1 + ad)
    return d[:o + a // 8] + Bit().u(1, 2).u(10, 4).i(256, 10).i(256, 10).i(256, 10).i(alfa, 10).fine() + d[o + (k + 7) // 8:]

def schermata():
    n = 100; F = []; S = []; J = []
    def nuovo(f, *a):
        nonlocal n
        n += 1; F.append(f(n, *a)); return n
    IMG = {k: {'MENU_In_Line_00': 6, 'MENU_Cmn_scrollBar_00': 3}.get(v[0]) or nuovo(immagine, *v[:3]) for k, v in {**TAGLI, **SEMPLICI}.items()}   # due ci sono gia'
    PEZ = {}
    for k in {**TAGLI, **SEMPLICI}:
        if k == 'FONDO': continue
        PEZ[k] = nuovo(sprite, posa_img(1, IMG[k]))
        if k in TAGLI:
            _, w, h, m, my, _ = TAGLI[k]
            F.append(tag(78, struct.pack('<H', PEZ[k]) + rett(m / 2, (w - m) / 2, my / 2, (h - my) / 2)))
    for k, da, alfa in (('TENUE', 'LINEA', 80), ('FILO', 'VERTICALE', 110)): PEZ[k] = nuovo(sprite, posa_img(1, IMG[da], alfa)); SEMPLICI[k] = SEMPLICI[da]
    def metti(char, nome, **j): S.append((char, nome)); J.append(dict(nome=nome, **j))
    def img(k, nome): metti(PEZ[k], nome, tipo='img9' if k in TAGLI else 'img', img=(TAGLI.get(k) or SEMPLICI[k]))
    def pezzo(ff, nome): a = nuovo(forma, ff); metti(nuovo(sprite, posa(1, a, 0, 0)), nome, tipo='forma', f=ff)
    def scritta(w, h, px, al, t, nome, colore=(0xc4, 0xc9, 0xce)): a = nuovo(testo, w, h, px, al, t, colore); metti(nuovo(sprite, posa(1, a, 0, 0, 'Text')), nome, tipo='testo', w=w, px=px, al=al, t=t, colore=colore)
    B_ = (255, 255, 255, 255); LUCE = lambda h: ('v', 0, h, [(0, B_), (1, (0xcc, 0xcc, 0xcc, 255))])   # appena piu' scuro in basso
    # nello specchio lo sfondo e' quello del gioco, allo stesso posto, cosi' la lista sotto non si vede; nel menu di pausa resta trasparente
    x, y, w, h = G['PANNELLO'][0]; r = (x + 1, y + 1, w - 2, h - 2); m = nuovo(forma, [([ret(*r)], (12, 11, 14, 255))])
    sotto = nuovo(forma, [([ret(*r), ret(x + 6, y - 44, w - 12, 44)], (12, 11, 14, 255))])      # anche dietro al titolo
    metti(nuovo(sprite, posa(1, sotto, 0, 0) + tag(26, bytes([2 | 4 | 64]) + struct.pack('<HH', 2, m) + matrice(0, 0) + struct.pack('<H', 3)) + posa_img(3, IMG['FONDO'])), 'FondoO', tipo='fondo', r=r)
    pezzo([([ret(x + 3, y + 3, w - 6, h - 6)], (6, 9, 16, 176))], 'FondoV')
    img('FASCIA', 'Testata2')
    img('FASCIA', 'Testata'); img('PANN', 'Pann')
    for k in ('LParti', 'LTitolo', 'LUsati'): img('LINEA', k)
    img('FILO', 'Div')
    for k in range(len(NOMI)): img('CASELLA', f'O{k}')
    img('CURSORE', 'ScT'); img('ANELLO', 'SoT')
    for k in range(QUANTE): img('TENUE', f'Q{k}')
    img('RIGA', 'SoR'); img('CURSORE', 'ScR'); img('FILO', 'Corsa')
    pezzo([([ret(0, 0, 5, 44, 2)], B_)], 'Scorri')
    for k in ('BTasto', 'BOrig', 'BTutto'): img('BOTTONE', k)
    img('CURSORE', 'SoB')
    for k in range(QUANTE): scritta(400, 32, 20, 'left', '', f'R{k}')
    for k, t in enumerate(NOMI): scritta(round(largo(t, 18)) + 20, 28, 18, 'center', t, f'W{k}')
    ARCO = [(j / 6, c + (255,)) for j, c in enumerate(((255, 0, 0), (255, 255, 0), (0, 255, 0), (0, 255, 255), (0, 0, 255), (255, 0, 255), (255, 0, 0)))]
    pezzo([([cerchio(9)], ('h', -9, 18, ARCO)), ([cerchio(9), cerchio(7.6, -1)], (0xc4, 0xc9, 0xce, 255))], 'Iride')
    scritta(180, 28, 18, 'left', '', 'TTasto'); scritta(195, 28, 17, 'center', 'Originale', 'TOrig'); scritta(195, 28, 17, 'center', 'Tutto originale', 'TTutto')
    scritta(560, 36, 24, 'left', '', 'Testa'); scritta(290, 36, 24, 'left', 'Parti', 'TParti'); scritta(400, 36, 24, 'left', 'Colore', 'Titolo'); scritta(200, 36, 24, 'left', 'Usati', 'TUsati')
    for t, nm in (('Tavolozza', 'TTav'), ('Preset salvati', 'TPreset'), ('Varianti pronte', 'TVar')): scritta(300, 28, 18, 'left', t, nm)
    scritta(310, 22, 14, 'left', '', 'Info')
    # selettore
    w, h = G['QUAD'][1][2:]; img('QUADRO', 'FQuad')
    pezzo([([ret(0, 0, w, h)], ('h', 0, w, ARCO))], 'Tinte'); pezzo([([ret(0, 0, w, h)], ('v', 0, h, [(0, (255, 255, 255, 0)), (1, B_)]))], 'Bianco')
    w, h = G['BARRA'][1][2:]; img('CASELLA', 'FBarra')
    pezzo([([ret(0, 0, w, h)], B_)], 'Base'); pezzo([([ret(0, 0, w, h)], ('h', 0, w, [(0, (0, 0, 0, 255)), (1, (0, 0, 0, 0))]))], 'Scuro')
    NERO = (0, 0, 0, 200)
    pezzo([([cerchio(10), cerchio(8.5, -1)], NERO), ([cerchio(8.5), cerchio(6.5, -1)], B_), ([cerchio(6.5), cerchio(5.5, -1)], NERO)], 'Cur')
    rombo = lambda a, b, y=h / 2: [(0, y - b), (a, y), (0, y + b), (-a, y)]
    pezzo([([rombo(11, 21)], NERO), ([rombo(9, 18)], B_), ([rombo(4, 8)], (0x50, 0x50, 0x58, 255))], 'CurV')
    for nm in ('Prima', 'Dopo'):
        img('CASELLA', 'F' + nm); pezzo([([ret(0, 0, 107, 26, 3)], LUCE(26))], nm); scritta(115, 24, 15, 'left', nm, 'T' + nm)
    img('CASELLA', 'FCod'); scritta(170, 28, 18, 'left', '', 'Rgb'); scritta(150, 28, 18, 'center', '', 'Hex')
    # caselle: cornice del gioco e colore dentro, con gli angoli smussati
    for a, q in (('C', 16), ('U', 16)):
        for k in range(q): img('CASELLA', f'F{a}{k}'); pezzo([([ret(4, 4, 34, 34, 4)], LUCE(42))], f'{a}{k}')
    for k in range(8):
        img('CASELLA', f'FP{k}')
        for j in range(3): pezzo([([ret(3 + 8 * j, 3, 8, 22)], LUCE(28))], f'P{k}_{j}')
        scritta(42, 26, 15, 'center', str(k + 1), f'N{k}')
    for k in range(32):
        img('CASELLA', f'FV{k}'); pezzo([([[(3, 3), (21, 3), (13, 23), (3, 23)]], LUCE(26))], f'V{k}_0'); pezzo([([[(21, 3), (27, 3), (27, 23), (13, 23)]], LUCE(26))], f'V{k}_1')
    img('ANELLO', 'AnS'); img('ANELLO', 'AnH')
    # anteprima di fiamme e spiriti: strati che la mod colora come nel gioco
    def strato(nome, alto, f, alfa):
        rr = []
        for y in range(0, alto, 3):
            w = f(y / alto); s_ = 8 * math.sin(y / alto * 7) * (1 - y / alto) if nome < 'E3' else 0
            if w > .5: rr += [([ret(round(s_ - w - 2), y, round(2 * w + 4), 3)], (255, 255, 255, alfa // 3)), ([ret(round(s_ - w), y, round(2 * w), 3)], (255, 255, 255, alfa))]
        pezzo(rr, nome)
    fiamma = lambda g: lambda t: g * (math.sin(math.pi * t ** 1.7) ** .8) if t < 1 else 0
    strato('E0', 84, fiamma(23), 150); strato('E1', 60, fiamma(15), 190); strato('E2', 36, fiamma(8), 235)
    def spirito(t):
        if t < .22: return 13 * math.sqrt(max(0, 1 - ((t - .11) / .11) ** 2))
        if t < .27: return 7
        return min(27, 9 + (t - .27) * 260) * (1 - .45 * max(0, t - .5))
    strato('E3', 84, lambda t: spirito(t) * .66 + 3, 120); strato('E4', 84, lambda t: spirito(t) * .66, 235)
    scritta(110, 24, 15, 'center', 'Fiamme', 'E5'); scritta(110, 24, 15, 'center', 'Spiriti', 'E6')
    # tutto fuori dallo schermo finche' la mod non lo mette al suo posto
    insieme = lambda: nuovo(sprite, b''.join(posa(k + 1, s_, FUORI, 0, nm) for k, (s_, nm) in enumerate(S)))
    skin, pezzi = insieme(), J[:]
    # finestra dell'arena: mucchi di pezzi uguali, la mod prende quelli che servono
    S.clear(); J.clear()
    pezzo([([ret(0, 0, 100, 100)], (6, 9, 16, VELO))], 'Velo')
    for lettera, quanti, che in ARENA:
        for k in range(quanti):
            nome = f'{lettera}{k}'
            if che == 'sinistra': scritta(1500, 32, 20, 'left', '', nome)
            elif che == 'grigia': scritta(1500, 32, 20, 'left', '', nome, (0x86, 0x89, 0x90))
            elif che == 'centro': scritta(400, 28, 18, 'center', '', nome)
            elif che == 'icona': scritta(60, 64, 20, 'left', '', nome)   # icone del gioco: ci va un <img src='img://...'>
            elif che == 'rombo': pezzo([([[(10, 0), (20, 10), (10, 20), (0, 10)]], (255, 255, 255, 255))], nome)
            else: img(che, nome)
    pezzo([([ret(0, 0, 5, 100, 2)], B_)], 'Z0'); img('ANELLO', 'F0')
    return F, pezzi, [(skin, 'Skin'), (insieme(), 'Arena')], J

out = []; nuovi = [54, 60, 66]
for c, p, d in leggi(q, len(b)):
    if c == 1000: d = d.replace(b'\x1201_070_CommandList', b'\x1201_071_SkinEditors')
    if c == 37 and struct.unpack('<H', d[:2])[0] == 24:              # nome della parte: largo quanto la voce
        out.append(testo(24, 264, 40, 24, 'center', '')); continue
    if c == 39:
        i, nf = struct.unpack('<HH', d[:4]); s = []
        if i == 27:                                                  # ItemList: la mod raggiunge solo quello che c'e' dentro
            F, S, nostre, A = schermata(); out += F; s += [posa(p, *(i_, 0, 0, nm)) for p, (i_, nm) in zip((1, 3), nostre)]
        for c2, p2, e in leggi(p + 4, p + len(d)):
            if c2 == 26:
                dp = prof(e)
                if i == 27:
                    if dp in (1, 3): continue                       # niente sfondo scuro ne' riquadro centrale
                    if dp == 10 and e[0] & 4: e = cambia_matrice(e, G['PANNELLO'][0][0] + G['PANNELLO'][0][2] / 2, 930)
                    if dp == 12 and e[0] & 4: e = cambia_matrice(e, -3000, 4, 1.0, 1.12)
                    if dp >= 24 and e[0] & 4: e = cambia_matrice(e, -3000, VP * ((48 - dp) // 6))
                    s.append(tag(26, e))
                    if dp == 24:
                        for k, n in enumerate(nuovi):
                            x = e[:1] + struct.pack('<H', n) + e[3:]
                            if e[0] & 4: x = cambia_matrice(x, -3000, VP * (5 + k)).replace(b'Item_4_0', b'Item_%d_0' % (5 + k))
                            s.append(tag(26, x))
                    continue
                if i == 26 and dp in (1, 3) and e[0] & 4: e = cambia_matrice(e, -135, 0)
                if i == 26 and dp == 5 and e[0] & 4: e = cambia_matrice(e, -134, 3)
                if i == 26 and dp in (1, 3): e = neutra(e, 14 if dp == 1 else 34)
                if i == 22: e = neutra(e)
            if i == 23 and c2 == 70:                                 # sfondo della voce piu' stretto
                e = e[:6] + matrice(0, 0, 2.11, 0.344)
            s.append(tag(c2, e))
        if i == 27: s.insert(-1 if s and s[-1] == tag(0, b'') else len(s), b''); s = [x for x in s if x]
        d = d[:4] + b''.join(s); out.append(tag(39, d, True)); continue
    out.append(tag(c, d))
g = b[:q] + b''.join(out); g = g[:4] + struct.pack('<I', len(g)) + g[8:]
open(sys.argv[2], 'wb').write(g); print(len(g), 'byte, pezzi', len(S))
if len(sys.argv) > 3:
    r = '// Misure della schermata, scritte da crea_gfx.py: [selettore chiuso, selettore aperto]\n'
    for k, v in G.items(): r += f'pub const {k}: [[i32; {len(v[0])}]; 2] = {[list(x) for x in v]};\n'
    r += f'pub const VOCI: usize = {VOCI};\npub const QUANTE: usize = {QUANTE};\n'
    l = [round(largo(t, 18)) + 20 for t in NOMI]; r += f'pub const LARGHI: [i32; {len(l)}] = {l};\n'
    r += '/// Cornici allargabili: larghezza, altezza e margine vuoto a scala 1.\n' + ''.join(f'pub const {k}: [f32; 3] = [{w / 2}, {h / 2}, {m / 2}];\n' for k, (_, w, h, _, _, m) in TAGLI.items())
    r += ''.join(f'pub const {k}: [f32; 2] = [{w / 2}, {h / 2}];\n' for k, (_, w, h) in SEMPLICI.items() if k not in ('FONDO', 'TENUE', 'FILO'))
    r += f'pub const NOMI: [&str; {len(NOMI)}] = {NOMI};\n'.replace("'", '"')
    r += '/// Finestra dell\'arena: lettera e quantita\' di ogni mucchio di pezzi.\n' + f'pub const ARENA_PEZZI: [(&str, usize); {len(ARENA)}] = [' + ', '.join(f'("{a}", {k})' for a, k, _ in ARENA) + '];\n'
    open(sys.argv[3], 'w', encoding='utf-8', newline='\n').write(r)
if len(sys.argv) > 4: json.dump(S, open(sys.argv[4], 'w'))
if len(sys.argv) > 5: json.dump(A, open(sys.argv[5], 'w'))
