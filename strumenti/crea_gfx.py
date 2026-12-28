"""Crea la schermata "Modifica" partendo dalla lista di comandi del gioco (01_070_CommandList.gfx).
uso: crea_gfx.py lista.gfx uscita.gfx [misure.rs]"""
import colorsys, struct, sys, math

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
def forma(i, rr):
    """rr: rettangoli (x, y, w, h, (r,g,b,a)), al massimo 254"""
    assert len(rr) < 255
    d = struct.pack('<H', i) + rett(min(r[0] for r in rr), max(r[0] + r[2] for r in rr), min(r[1] for r in rr), max(r[1] + r[3] for r in rr))
    d += bytes([len(rr)]) + b''.join(b'\0' + bytes(r[4]) for r in rr) + b'\0'
    nf = len(rr).bit_length(); b = Bit().u(nf, 4).u(0, 4)
    for k, (x, y, w, h, _) in enumerate(rr):
        x, y, w, h = map(tw, (x, y, w, h)); n = larg(x, y)
        b.u(0, 1).u(0b00101, 5)          # nuovo riempimento1 e spostamento
        b.u(n, 5).i(x, n).i(y, n).u(k + 1, nf)
        for vert, v in ((0, w), (1, h), (0, -w), (1, -h)):
            n = max(larg(v), 2); b.u(0b11, 2).u(n - 2, 4).u(0, 1).u(vert, 1).i(v, n)
    b.u(0, 6)
    return tag(32, d + b.fine())
def testo(i, w, h, px, allinea, t, colore=(0xc4, 0xc9, 0xce)):
    a = {'left': 0, 'right': 1, 'center': 2}[allinea]
    html = f'<p align="{allinea}"><font size="{px}" color="#{bytes(colore).hex()}" letterSpacing="0.00" kerning="0">{t}</font></p>'
    return tag(37, struct.pack('<H', i) + rett(0, w, 0, h) + b'\x8c\xb3MenuFont_01\0' + struct.pack('<H', px * 20) + bytes(colore) + b'\xff' + bytes([a]) + bytes(8) + b'\0' + html.encode() + b'\0')

# misure sullo schermo 1920x1080
PAN = (50, 235, 890, 735)
QUAD = (395, 330, 400, 300)
BARRA = (395, 652, 400, 26)
CAS = (395, 778, 50, 42)      # x, y, passo, lato
ORIG = (555, 884, 105, 34)
TUTTO = (668, 884, 127, 34)
PRES = (76, 716, 34, 0, 30, 24)    # x, y, passo x, passo y, larghezza, altezza; otto per riga
VAR = (76, 778, 34, 30, 30, 24)    # varianti pronte dell'interfaccia: quattro righe da otto
USATI = (828, 330, 50, 42)    # colori gia' usati: due colonne da otto
CODICE = (646, 722, 150, 32)
VOCI, VX, VY, VP = 8, 205, 330, 52                 # voci vere del gioco: fuori dallo schermo, servono solo ai tasti
RIGHE = (60, 14, 290, 40, 6)                      # x, distanza dai tastini, larghezza, passo, quante
TASTI = (74, 326, 272, 32, 28)                    # tastini delle categorie: x, y, larghezza della colonna, passo, altezza
NOMI = ['Tutta la skin', 'Vestiti', 'Armatura', 'Cuoio', 'Pelle', 'Capelli', 'Accessori', 'Armi', 'Abilità', 'Tutto', 'Finestre', 'Tasti e icone', 'Gioco', 'Giocatori']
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
    n = 100; F = []; S = []
    def nuovo(f, *a):
        nonlocal n
        n += 1; F.append(f(n, *a)); return n
    def pezzo(rr, nome, x, y):
        a = nuovo(forma, rr); s_ = nuovo(sprite, posa(1, a, 0, 0)); S.append((s_, x, y, nome))
    def scritta(w, h, px, al, t, nome, x, y):
        a = nuovo(testo, w, h, px, al, t); s_ = nuovo(sprite, posa(1, a, 0, 0, 'Text')); S.append((s_, x, y, nome))
    ORO, BUIO, B_ = (0x8c, 0x80, 0x60, 255), (0x0a, 0x0d, 0x18, 255), (255, 255, 255, 255)
    x, y, w, h = PAN
    # bianchi: il colore lo mette la mod, uguale a quello scelto per l'interfaccia
    pezzo([(0, 0, w, h, B_)], 'L0', x, y); pezzo([(2, 2, w - 4, h - 4, B_)], 'F0', x, y); pezzo([(320, 30, 1, 655, B_)], 'L1', x, y)
    pezzo([(24, 80, 270, 1, ORO), (345, 80, 400, 1, ORO), (778, 80, 92, 1, ORO)], None, x, y)
    pezzo([(CAS[2] * (k % 8) - 2, CAS[2] * (k // 8) - 2, CAS[3] + 4, CAS[3] + 4, B_) for k in range(16)], 'L2', *CAS[:2])
    pezzo([(PRES[2] * k - 2, -2, PRES[4] + 4, PRES[5] + 4, B_) for k in range(8)], 'L3', *PRES[:2])
    pezzo([(VAR[2] * (k % 8) - 2, VAR[3] * (k // 8) - 2, VAR[4] + 4, VAR[5] + 4, B_) for k in range(32)], 'L4', *VAR[:2])
    pezzo([(USATI[2] * (k % 2) - 2, USATI[2] * (k // 2) - 2, USATI[3] + 4, USATI[3] + 4, B_) for k in range(16)], 'L5', *USATI[:2])
    for k in range(16): pezzo([(0, 0, USATI[3], USATI[3], B_)], f'U{k}', USATI[0] + USATI[2] * (k % 2), USATI[1] + USATI[2] * (k // 2))
    scritta(100, 36, 24, 'left', 'Usati', 'TUsati', 828, 276)
    pezzo([(0, 0, CODICE[2], CODICE[3], B_)], 'L6', *CODICE[:2]); pezzo([(1, 1, CODICE[2] - 2, CODICE[3] - 2, B_)], 'F6', *CODICE[:2])
    def cornice(q): pezzo([(-2, -2, q[2] + 4, q[3] + 4, ORO), (0, 0, q[2], q[3], (0, 0, 0, 255))], None, q[0], q[1])
    cornice(QUAD); cornice(BARRA)
    w, h = QUAD[2:]
    pezzo([(4 * k, 0, 4 + (k < 99), h, tuple(round(255 * v) for v in colorsys.hsv_to_rgb((k + .5) / 100, 1, 1)) + (255,)) for k in range(100)], 'Tinte', *QUAD[:2])
    pezzo([(0, 6 * k, w, 6, (255, 255, 255, round(255 * k / 49))) for k in range(1, 50)], 'Bianco', *QUAD[:2])
    pezzo([(0, 0, BARRA[2], BARRA[3], B_)], 'Base', *BARRA[:2])
    pezzo([(4 * k, 0, 4, BARRA[3], (0, 0, 0, round(255 * (99 - k) / 99))) for k in range(99)], 'Scuro', *BARRA[:2])
    for t, x in (('Prima', 395), ('Dopo', 520)):
        pezzo([(-2, 22, 119, 44, ORO)], None, x, 684); pezzo([(0, 24, 115, 40, B_)], t, x, 684); scritta(115, 24, 16, 'left', t, 'T' + t, x, 683)
    scritta(150, 28, 18, 'left', 'RGB', 'Rgb', 650, 694); scritta(CODICE[2], 28, 18, 'center', '#FFFFFF', 'Hex', CODICE[0], 723)
    for k in range(16):
        x, y = CAS[0] + CAS[2] * (k % 8), CAS[1] + CAS[2] * (k // 8)
        pezzo([(0, 0, CAS[3], CAS[3], B_)], f'C{k}', x, y)
    for (x, y, w, h), scr, nm in ((ORIG, 'Originale', 'Orig'), (TUTTO, 'Tutto originale', 'Tutto')):
        pezzo([(-1, -1, w + 2, h + 2, ORO)], None, x, y); pezzo([(0, 0, w, h, B_)], nm, x, y); scritta(w, h, 16, 'center', scr, 'T' + nm, x, y + 3)
    scritta(200, 22, 14, 'left', 'Clic sinistro: usa', 'Aiuto', 395, 880); scritta(200, 22, 14, 'left', 'Clic destro: salva qui', 'Aiuto2', 395, 900)
    scritta(290, 36, 24, 'left', 'Parti', 'TParti', 76, 276); scritta(400, 36, 24, 'left', 'Colore', 'Titolo', 395, 276)
    scritta(270, 28, 18, 'left', 'Preset salvati', 'TPreset', 76, 686)
    for k in range(8):
        x, y, w, h = PRES[0] + PRES[2] * k, PRES[1], *PRES[4:]
        for j in range(3): pezzo([(0, 0, w // 3, h, B_)], f'P{k}_{j}', x + j * (w // 3), y)
        scritta(w, h, 15, 'center', str(k + 1), f'N{k}', x, y - 1)
    scritta(270, 28, 18, 'left', 'Varianti pronte', 'TVar', 76, 748)
    for k in range(32):
        x, y, w, h = VAR[0] + VAR[2] * (k % 8), VAR[1] + VAR[3] * (k // 8), *VAR[4:]
        pezzo([(0, 0, 20, h, B_)], f'V{k}_0', x, y); pezzo([(0, 0, w - 20, h, B_)], f'V{k}_1', x + 20, y)
    scritta(300, 22, 14, 'left', 'Clic sinistro: usa   Clic destro: salva', 'Info', 76, 903)
    pezzo([(-9, -9, 18, 18, (0, 0, 0, 255)), (-7, -7, 14, 14, B_)], 'Cur', *QUAD[:2])
    pezzo([(-4, -4, 8, BARRA[3] + 8, (0, 0, 0, 255)), (-2, -2, 4, BARRA[3] + 4, B_)], 'CurV', *BARRA[:2])
    i = nuovo(sprite, b''.join(posa(k + 1, s_, x, y, nm) for k, (s_, x, y, nm) in enumerate(S)))
    # nomi delle voci: li scrive la mod, cosi' un pulsante puo' aprire il suo sottomenu nella stessa finestra
    prima = len(S)
    for k in range(RIGHE[4]):
        # sfumato ai lati come i pulsanti del gioco
        a = nuovo(forma, [(5 * j, 0, 5, RIGHE[3] - 4, (255, 255, 255, round(235 * min(1, (j + 1) / 14, (58 - j) / 14)))) for j in range(58)]); s_ = nuovo(sprite, posa(1, a, 0, 0)); S.append((s_, RIGHE[0], 440 + RIGHE[3] * k, f'B{k}'))
    for k in range(RIGHE[4]): scritta(RIGHE[2], 32, 20, 'center', '', f'R{k}', RIGHE[0], 440 + RIGHE[3] * k)
    for k, t in enumerate(NOMI):
        w = round(largo(t, 18)) + 20; h = TASTI[4]
        pezzo([(0, 0, w, 1, B_), (0, h - 1, w, 1, B_), (0, 1, 1, h - 2, B_), (w - 1, 1, 1, h - 2, B_)], f'O{k}', -3000, 0)
        pezzo([(1, 1, w - 2, h - 2, B_)], f'G{k}', -3000, 0); scritta(w, 28, 18, 'center', t, f'W{k}', -3000, 0)
    pezzo([(0, 0, 3, 40, B_)], 'Scorri', -3000, 0)
    # anteprima di fiamme e spiriti: strati che la mod colora come nel gioco
    def strato(nome, alto, f, alfa):
        rr = []
        for y in range(0, alto, 3):
            w = f(y / alto); s_ = 8 * math.sin(y / alto * 7) * (1 - y / alto) if nome < 'E3' else 0
            if w > .5: rr += [(round(s_ - w - 2), y, round(2 * w + 4), 3, (255, 255, 255, alfa // 3)), (round(s_ - w), y, round(2 * w), 3, (255, 255, 255, alfa))]
        pezzo(rr, nome, -3000, 0)
    fiamma = lambda g: lambda t: g * (math.sin(math.pi * t ** 1.7) ** .8) if t < 1 else 0
    strato('E0', 84, fiamma(23), 150); strato('E1', 60, fiamma(15), 190); strato('E2', 36, fiamma(8), 235)
    def spirito(t):
        if t < .22: return 13 * math.sqrt(max(0, 1 - ((t - .11) / .11) ** 2))
        if t < .27: return 7
        return min(27, 9 + (t - .27) * 260) * (1 - .45 * max(0, t - .5))
    strato('E3', 84, lambda t: spirito(t) * .66 + 3, 120); strato('E4', 84, lambda t: spirito(t) * .66, 235)
    scritta(110, 24, 15, 'center', 'Fiamme', 'E5', -3000, 0); scritta(110, 24, 15, 'center', 'Spiriti', 'E6', -3000, 0)
    v = nuovo(sprite, b''.join(posa(k + 1, s_, x, y, nm) for k, (s_, x, y, nm) in enumerate(S[prima:])))
    return F, S, i, v

out = []; nuovi = [54, 60, 66]
for c, p, d in leggi(q, len(b)):
    if c == 1000: d = d.replace(b'\x1201_070_CommandList', b'\x1201_071_SkinEditors')
    if c == 37 and struct.unpack('<H', d[:2])[0] == 24:              # nome della parte: largo quanto la voce
        out.append(testo(24, 264, 40, 24, 'center', '')); continue
    if c == 39:
        i, nf = struct.unpack('<HH', d[:4]); s = []
        if i == 27:                                                  # ItemList: la mod raggiunge solo quello che c'e' dentro
            F, S, nostro, sopra = schermata(); out += F; s.append(posa(1, nostro, 0, 0, 'Skin'))
        for c2, p2, e in leggi(p + 4, p + len(d)):
            if c2 == 26:
                dp = prof(e)
                if i == 27:
                    if dp in (1, 3): continue                       # niente sfondo scuro ne' riquadro centrale
                    if dp == 10 and e[0] & 4: e = cambia_matrice(e, PAN[0] + PAN[2] / 2, 926)
                    if dp == 12 and e[0] & 4: e = cambia_matrice(e, -3000, VY + 4, 1.0, 1.12)
                    if dp >= 24 and e[0] & 4: e = cambia_matrice(e, -3000, VY + VP * ((48 - dp) // 6))
                    s.append(tag(26, e))
                    if dp == 24:
                        for k, n in enumerate(nuovi):
                            x = e[:1] + struct.pack('<H', n) + e[3:]
                            if e[0] & 4: x = cambia_matrice(x, -3000, VY + VP * (5 + k)).replace(b'Item_4_0', b'Item_%d_0' % (5 + k))
                            s.append(tag(26, x))
                    continue
                if i == 26 and dp in (1, 3) and e[0] & 4: e = cambia_matrice(e, -135, 0)
                if i == 26 and dp == 5 and e[0] & 4: e = cambia_matrice(e, -134, 3)
                if i == 26 and dp in (1, 3): e = neutra(e, 14 if dp == 1 else 34)
                if i == 22: e = neutra(e)
            if i == 23 and c2 == 70:                                 # sfondo della voce piu' stretto
                e = e[:6] + matrice(0, 0, 2.11, 0.344)
            s.append(tag(c2, e))
        if i == 27: s.insert(-1 if s and s[-1] == tag(0, b'') else len(s), b''); s = [x for x in s if x]; pos = next(k for k, x in enumerate(s) if x == tag(1, b'')); s.insert(pos, posa(900, sopra, 0, 0, 'Voci'))
        d = d[:4] + b''.join(s); out.append(tag(39, d, True)); continue
    out.append(tag(c, d))
g = b[:q] + b''.join(out); g = g[:4] + struct.pack('<I', len(g)) + g[8:]
open(sys.argv[2], 'wb').write(g); print(len(g), 'byte, pezzi', len(S))
if len(sys.argv) > 3:
    r = '// Misure della schermata, scritte da crea_gfx.py\n' + ''.join(f'pub const {k}: [i32; {len(v)}] = {list(v)};\n' for k, v in (('QUAD', QUAD), ('BARRA', BARRA), ('CASELLE', CAS), ('ORIGINALE', ORIG), ('TUTTO', TUTTO), ('PRESET', PRES), ('VARIANTI', VAR), ('USATI', USATI), ('CODICE', CODICE), ('RIGHE', RIGHE), ('TASTINI', TASTI), ('LARGHI', [round(largo(t, 18)) + 20 for t in NOMI]), ('VOCI', (VOCI,))))
    r += f'pub const NOMI: [&str; {len(NOMI)}] = {NOMI};\n'.replace("'", '"')
    open(sys.argv[3], 'w', newline='\n').write(r)
