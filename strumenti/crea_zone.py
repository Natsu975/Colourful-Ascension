"""Divide le texture delle skin nelle zone usate da ogni materiale e da' loro un nome.
uso: crea_zone.py strumenti_modelli cartella_originali cartella_daybreak uscita k n   (fetta k di n)
     crea_zone.py strumenti_modelli - - uscita unisci n  -> zone.txt e zone.bin"""
# la bestia del Giustiziere si aggiunge dopo, con crea_bestia.py
import sys, glob, os, struct, re, collections, pickle
A, O, DB, OUT, K, N = sys.argv[1:7]; N = int(N); sys.path.insert(0, A)
import numpy as np
L = 512
GR = {'P': 'pelle', 'H': 'capelli', 'V': 'vestiti', 'C': 'cuoio', 'M': 'armatura', 'A': 'accessori', 'W': 'armi'}
# parola nel nome del materiale o della texture -> voce, gruppo
VOCI = [('quiver$', 'Faretra', 'W'), ('arrow', 'Frecce', 'W'), ('eyebrow|eyeblow', 'Sopracciglia', 'H'), ('eyelash', 'Ciglia', 'H'), ('b(ea|re)a?rd|bread', 'Barba', 'H'), ('braid', 'Trecce', 'H'),
    ('helmfeather|feather', 'Piume', 'A'), ('winginner|wing_inner', 'Ali interno', 'A'), ('wing', 'Ali', 'M'), ('hair|_color_a', 'Capelli', 'H'), ('tranceeye|eye', 'Occhi', 'P'), ('face|_head\\[?_?skin', 'Volto', 'P'),
    ('mask', 'Maschera', 'A'), ('hood', 'Cappuccio', 'V'), ('hat\\b|_hat|\\[hat', 'Cappello', 'V'), ('helm|circlet', 'Elmo', 'M'), ('necklace|neck', 'Collana', 'A'), ('brooch|clip', 'Spilla', 'A'), ('crystal', 'Cristallo', 'A'),
    ('chain|scale', 'Maglia', 'M'), ('belt', 'Cintura', 'C'), ('rope|ito', 'Corde', 'A'), ('leather|leater', 'Cuoio', 'C'), ('metal|acc\\b|ornm|ornam|pauldron', 'Metallo', 'M'), ('bone', 'Ossa', 'A'), ('flower', 'Fiori', 'A'),
    ('veil|lace', 'Velo', 'V'), ('scarf|muffler', 'Sciarpa', 'V'), ('shawl', 'Scialle', 'V'), ('cape|mant|cloak', 'Mantello', 'V'), ('apron', 'Grembiule', 'V'), ('surcoat', 'Sopravveste', 'V'), ('fure?_?inner|\\bfur|_fur|fur$', 'Pelliccia', 'V'),
    ('pattern|stencil', 'Decorazioni', 'V'), ('skirt|skert', 'Gonna', 'V'), ('sleeve', 'Maniche', 'V'), ('pants', 'Pantaloni', 'V'), ('dress|robe|rich', 'Veste', 'V'), ('fab|cloth|farbric|nuno', 'Stoffa', 'V'), ('shoes', 'Scarpe', 'C'), ('insect', 'Insetto', 'A'), ('egg', 'Uovo', 'A'), ('skin', 'Pelle', 'P')]
# queste parole dicono di che e' fatto, non cos'e': il nome lo da' il posto sul corpo
FATTO = {'Cuoio': ('C', 'c'), 'Metallo': ('M', 'm'), 'Maglia': ('M', 'g'), 'Stoffa': ('V', 's'), 'Pelliccia': ('V', 'p')}
NOMI = {'testa': dict(M='Elmo', V='Copricapo', C='Cappello'), 'collo': dict(M='Gorgiera', V='Colletto', C='Colletto'), 'busto': dict(M='Corazza', V='Busto', C='Busto'),
    'braccia': dict(M='Bracciali', V='Maniche', C='Maniche'), 'mani': dict(M='Guanti', V='Guanti', C='Guanti'), 'cintura': dict(M='Cintura', V='Cintura', C='Cintura'),
    'veste': dict(M='Corazza', V='Abito', C='Abito'), 'gonna': dict(M='Scarsella', V='Gonna', C='Gonna'), 'gambe': dict(M='Gambali', V='Pantaloni', C='Pantaloni'), 'piedi': dict(M='Stivali', V='Stivali', C='Stivali')}
PELLE = {'testa': 'Volto', 'collo': 'Volto', 'braccia': 'Braccia nude', 'mani': 'Mani', 'gambe': 'Gambe nude', 'piedi': 'Piedi'}
def gruppi(chiavi, I):
    """numero del pezzo di ogni triangolo: i punti con la stessa chiave sono lo stesso punto"""
    _, u = np.unique(chiavi, axis=0, return_inverse=True); u = u.reshape(-1); T = u[I]; l = np.arange(u.max() + 1)
    while True:
        p = l.copy(); q = l[T].min(1)
        for k in range(3): np.minimum.at(l, T[:, k], q)
        l = l[l]
        if (l == p).all(): return l[T[:, 0]]
def posto(P):
    y, x = P[:, 1], abs(P[:, 0]); a, z = np.percentile(y, (5, 95)); my, mx = np.median(y), np.median(x)
    if my > 1.6 and a > 1.3: return 'testa'
    if a > 1.42 and mx < .2: return 'testa' if my > 1.53 or z > 1.6 else 'collo'
    if mx > .52 and my > .7: return 'mani'
    if mx > .21 and my > 1.02: return 'braccia'
    if z < .8 and a < .12: return 'piedi'
    if z > 1.2 and a < .75: return 'veste'
    if .88 < my < 1.12 and z - a < .16 and np.ptp(P[:, 0]) > .2: return 'cintura'
    if my < .95: return 'gonna' if ((x < .035) & (y > .42) & (y < .62)).sum() > 3 and P[:, 0].min() < -.06 and P[:, 0].max() > .06 else 'gambe'
    return 'busto'
def pezzi(pos, uv, I):
    """posto sul corpo di ogni triangolo, deciso per ogni pezzo staccato del modello; quelli cuciti insieme
    (elmo e corazza, busto e maniche) si dividono seguendo i ritagli della texture"""
    r = np.empty(len(I), object); p = np.round(pos * 1e4).astype(int); G = gruppi(p, I); R_ = gruppi(np.concatenate([p, np.round(uv[:, :2] * 4096).astype(int)], 1), I)
    o = np.argsort(G, kind='stable'); t = np.flatnonzero(np.diff(G[o])) + 1
    for g in np.split(o, t):
        P = pos[np.unique(I[g])]; d = posto(P); y, x = np.percentile(P[:, 1], (3, 97)), np.percentile(abs(P[:, 0]), (3, 97)); r[g] = d
        if not (y[1] > 1.56 and y[0] < 1.4 or x[1] > .3 and x[0] < .12 or y[1] - y[0] > .45): continue
        q = g[np.argsort(R_[g], kind='stable')]
        for k in np.split(q, np.flatnonzero(np.diff(R_[q])) + 1):
            e = posto(pos[np.unique(I[k])])
            if d == 'veste' and e in ('busto', 'gonna', 'gambe', 'cintura') or d == 'gonna' and e in ('gambe', 'cintura') or d == 'piedi' and e == 'gambe': e = d
            r[k] = e
    return r
def rle(m):
    r = bytearray()
    prima = None
    for riga in m:
        if prima is not None and (riga == prima).all(): r += b'\xff'; continue
        t = np.flatnonzero(np.diff(riga)) + 1; c = np.concatenate([[0], t, [L]])
        r.append(len(c) - 1)
        for a, z in zip(c[:-1], c[1:]): r += struct.pack('<BH', riga[a], z - a)
        prima = riga
    return bytes(r)
if K == 'unisci':
    T = {}
    for k in range(N):
        for t, v in pickle.load(open(f'{OUT}/zone{k}.pkl', 'rb')).items(): T.setdefault(t, v) if not v['daybreak'] else T.__setitem__(t, v)
    testo, dati = [], b''
    for t in sorted(T):
        v = T[t]; m = b''
        if len(v['zone']) > 1: m = rle(v['mappa'])
        testo.append('\t'.join([t, str(len(dati)) if m else '-'] + ['%s|%s|%s' % z for z in v['zone']])); dati += m
    open(f'{OUT}/zone.txt', 'w', encoding='utf8', newline='\n').write('\n'.join(testo) + '\n'); open(f'{OUT}/zone.bin', 'wb').write(dati)
    print(len(T), 'texture,', sum(len(v['zone']) > 1 for v in T.values()), 'divise,', len(dati), 'byte'); raise SystemExit
K = int(K)
from bnd import dcx, bnd
import uv as U
def ws(x, o):
    e = x.find(b'\0\0', o)
    while (e - o) & 1: e = x.find(b'\0\0', e + 1)
    return x[o:e].decode('utf-16le', 'ignore')
base = lambda p: re.split(r'[\\/]', p)[-1].rsplit('.', 1)[0]
MB = {}
for f in glob.glob(O + '/*matbinbnd.dcx') + glob.glob(DB + '/material/*matbinbnd.dcx'):
    b, _ = dcx(open(f, 'rb').read())
    for id_, fl, nm, of, cs, us in bnd(b):
        x = b[of:of + cs]
        if x[:4] != b'MAB\0': continue
        sh, so, k, np_, ns = struct.unpack('<qqIii', x[8:36]); s = []
        for i in range(ns):
            o = 0x38 + np_ * 0x28 + i * 0x30; s.append(base(ws(x, struct.unpack('<q', x[o + 8:o + 16])[0])))
        MB[base(nm).lower()] = (base(ws(x, sh)), s)
def metallo(d):
    """dove la texture e' metallo, su una mappa LxL (BC4, un canale)"""
    if not d or d[:4] != b'DDS ' or d[84:88] != b'ATI1': return None
    h, w = struct.unpack('<II', d[12:20]); mip, = struct.unpack('<I', d[28:32]); o = 128
    while max(w, h) > 2 * L and mip > 1: o += max(1, w // 4) * max(1, h // 4) * 8; w //= 2; h //= 2; mip -= 1
    v = np.frombuffer(d, 'u1', w // 4 * (h // 4) * 8, o).reshape(h // 4, w // 4, 8).astype(int); a, z = v[..., 0], v[..., 1]
    bit = sum(v[..., 2 + i] << 8 * i for i in range(6)); ix = np.stack([bit >> 3 * i & 7 for i in range(16)], -1); sei = a > z
    P = np.stack([a, z] + [np.where(sei, ((7 - i) * a + i * z) / 7, ((5 - i) * a + i * z) / 5 if i < 5 else (0 if i == 5 else 255)) for i in range(1, 7)], -1)
    c = np.take_along_axis(P, ix, 2).mean(2) / 255; c = c[(np.arange(L) * c.shape[0] // L)[:, None], np.arange(L) * c.shape[1] // L]
    for ax in (0, 1): c = sum(np.roll(c, k, ax) for k in (-2, -1, 0, 1, 2)) / 5
    return c
def disegna(im, t):
    t = t * L; t = t - np.floor(t.mean(1, keepdims=True) / L) * L; lato = np.maximum(np.ptp(t[:, :, 0], 1), np.ptp(t[:, :, 1], 1)); t = t[lato < L * .8]; lato = lato[lato < L * .8]
    k = np.ceil(lato * 1.5).astype(int) + 1; g = [0, 2, 4, 8, 16, 32, 64, 128, 256, 620]
    for a, c in zip(g[:-1], g[1:]):
        q = t[(k <= c) & (k > a)]
        if not len(q): continue
        i, j = np.meshgrid(np.arange(c + 1), np.arange(c + 1)); w = np.stack([i, j, c - i - j], -1).reshape(-1, 3); w = w[w[:, 2] >= 0] / c
        for h in range(0, len(q), 3000):
            p = np.floor(np.einsum('kv,tvd->tkd', w, q[h:h + 3000])).astype(int).reshape(-1, 2) % L; np.add.at(im, (p[:, 1], p[:, 0]), 1) if False else im.__setitem__((p[:, 1], p[:, 0]), True)
def bc1(d, w, h):
    v = np.frombuffer(d, '<u2', w // 4 * (h // 4) * 4).reshape(h // 4, w // 4, 4)
    def c(x): return np.stack([(x >> 11) / 31, (x >> 5 & 63) / 63, (x & 31) / 31], -1)
    a, z = c(v[..., 0]), c(v[..., 1]); bits = v[..., 2].astype('u4') | v[..., 3].astype('u4') << 16; quattro = (v[..., 0] > v[..., 1])[..., None]
    P = np.stack([a, z, np.where(quattro, (2 * a + z) / 3, (a + z) / 2), np.where(quattro, (a + 2 * z) / 3, 0)], -2)
    ix = np.stack([bits >> 2 * i & 3 for i in range(16)], -1); return np.take_along_axis(P, ix[..., None].astype(int), 2).mean(2)
BC7 = os.path.join(os.path.dirname(OUT.rstrip('/')), '..', 'bc7')
def caratteri(c):
    l = (c @ [.299, .587, .114] + c.max(-1)) / 2; v = np.clip((l - .03) / .11, 0, 1); v = v * v * (3 - 2 * v)
    return np.concatenate([c / np.maximum(l, .04)[..., None] * v[..., None], np.log2(l + .05)[..., None] * .12], -1)
def tinte(c):
    """colore che domina e, se ci sono, fino a due colori di dettaglio ben diversi (ricami, borchie, bordi)"""
    f = caratteri(c); cen = [np.median(c, 0)]
    for _ in range(2):
        d = np.min([np.linalg.norm(f - caratteri(k), axis=-1) for k in cen], 0); lon = d > .5
        if lon.mean() < .02: break
        # il gruppo piu' fitto fra i punti lontani
        q = f[lon]; pr = q[:: max(1, len(q) // 200)]; vic = [(np.linalg.norm(q - x, axis=-1) < .3).sum() for x in pr]; k = pr[int(np.argmax(vic))]
        if max(vic) < .015 * len(f): break
        cen.append(np.median(c[lon][np.linalg.norm(q - k, axis=-1) < .3], 0))
        for _ in range(4):
            a = np.argmin([np.linalg.norm(f - caratteri(k), axis=-1) for k in cen], 0); cen = [np.median(c[a == i], 0) if (a == i).sum() > 5 else k for i, k in enumerate(cen)]
    a = np.argmin([np.linalg.norm(f - caratteri(k), axis=-1) for k in cen], 0); q = [(a == i).mean() for i in range(len(cen))]; o = np.argsort(q)[::-1]; r = [cen[o[0]]]
    for i in o[1:]:
        if q[i] > .015 and min(np.linalg.norm(caratteri(cen[i]) - caratteri(x)) for x in r) > .45: r.append(cen[i])
    return r
def decodificata(nome):
    p = f'{BC7}/{nome}_vera.rgba'
    if not os.path.exists(p): return None
    b = open(p, 'rb').read(); w, h = struct.unpack('<II', b[:8]); c = np.frombuffer(b[8:], 'u1').reshape(h, w, 4) / 255
    c = np.where(c[..., 3:] > .1, np.maximum(c[..., :3], .061), 0)  # dove e' trasparente non conta
    while max(c.shape) > L: c = (c[::2, ::2] + c[1::2, ::2] + c[::2, 1::2] + c[1::2, 1::2]) / 4
    return c
def luce(d):
    """colore medio di ogni blocco 4x4, dal livello largo circa quanto la mappa"""
    if d[:4] != b'DDS ': return None
    h, w = struct.unpack('<II', d[12:20]); mip, = struct.unpack('<I', d[28:32]); dx = d[84:88] == b'DX10'
    f = struct.unpack('<I', d[128:132])[0] if dx else 0
    if not (dx and f in (70, 71, 72) or d[84:88] == b'DXT1'): return None
    o = 148 if dx else 128
    while max(w, h) > 4 * L and mip > 1: o += max(1, w // 4) * max(1, h // 4) * 8; w //= 2; h //= 2; mip -= 1
    c = bc1(d[o:o + w // 4 * (h // 4) * 8], w, h); return c
F = sorted(glob.glob(O + '/[bh]d_*partsbnd.dcx')) + [f for f in glob.glob(DB + '/parts/[bh]d_*partsbnd.dcx') if not re.search(r'_[lc]\.', f)]
R = {}
for f in F[K::N]:
    b, _ = dcx(open(f, 'rb').read()); Z = {}; T = {}; DOVE = {}; CON = {}
    for id_, fl, nm, of, cs, us in bnd(b):
        x = b[of:of + cs]
        if nm.lower().endswith('.tpf'):
            if x[:4] != b'TPF\0': x, _ = dcx(x)
            for i in range(struct.unpack('<I', x[8:12])[0]):
                o, z = struct.unpack('<II', x[16 + 20 * i:24 + 20 * i]); T[ws(x, struct.unpack('<I', x[28 + 20 * i:32 + 20 * i])[0]).lower()] = x[o:o + z]
        if not nm.lower().endswith('.flver'): continue
        for (m, p), pos, uv, I in U.mesh(x):
            q = MB.get(base(p).lower())
            if not q: continue
            t = next((s for s in q[1] if re.match(r'(?i)(bd|hd|wp|fc)_.*_a$', s)), None)
            if not t: continue
            mt = metallo(T.get(next((s for s in q[1] if re.search(r'(?i)^(bd|hd|wp|fc)_.*_1?m$', s)), '').lower()))
            aat = collections.Counter()
            for s in q[1]:
                for c, g in (('Metal', 'M'), ('Chain', 'M'), ('Leather', 'C'), ('Fabric', 'V')):
                    if s.startswith('AAT100') and c in s and s.endswith('_a'): aat[g] += 1
            voce = None; pelle = 'SSS' in q[0] or 'Skin' in q[0]
            if re.search('(?i)_color_a$|hair', t): voce = ('Capelli', 'H')
            if re.search('(?i)shoes', t): voce = ('Stivali', 'C')
            for prova in () if voce else (re.sub('(?i)_cl[ot]+h$|_alph?a?$', '', m), re.sub(r'(?i)_a$', '', t).split('_', 3)[-1] if t.count('_') > 2 or '[' in t else ''):
                for r, v, c in VOCI:
                    if re.search('(?i)' + r, prova): voce = (v, c); break
                if voce: break
            posti = pezzi(pos, uv, I)
            tt = uv[:, :2][I]; ce = np.floor((tt.mean(1) % 1) * L).astype(int) % L; ab = pos[I]; ar = np.linalg.norm(np.cross(ab[:, 1] - ab[:, 0], ab[:, 2] - ab[:, 0]), axis=1)
            DOVE.setdefault(t, []).append((ce, posti, ar))
            for d in set(posti):
                K_ = posti == d; P = pos[np.unique(I[K_])]
                if 'fur' in m.lower() and d == 'testa' and np.ptp(np.percentile(P[:, 1], (5, 95))) < .08: chi = ('Sopracciglia e ciglia', 'H', '-')
                elif pelle and (not voce or voce[1] in 'PMC' or voce[0] in FATTO): chi = (PELLE.get(d, 'Pelle'), 'P', '-')
                elif voce and voce[0] not in FATTO and voce[1] != 'P': chi = (*voce, '-')
                elif voce and voce[1] == 'P': chi = (*voce, '-')
                else:
                    # senza parola: il cuoio predefinito del gioco copre anche le stoffe, conta solo su mani e piedi
                    g, f_ = FATTO[voce[0]] if voce else (aat.most_common(1)[0][0] if aat else 'M', '-')
                    if not voce and g == 'C' and d not in ('mani', 'piedi', 'cintura'): g = 'V'
                    chi = (NOMI[d][g], g, f_)
                    if voce and voce[0] == 'Pelliccia' and d == 'testa' and np.ptp(np.percentile(P[:, 1], (5, 95))) < .06: chi = ('Sopracciglia e ciglia', 'H', '-')
                if chi[0] == 'Ossa' and d == 'testa' and np.median(abs(P[:, 0])) < .05: chi = ('Dettagli del volto', 'P', '-')
                cn = np.zeros((L, L)); np.add.at(cn, (ce[K_][:, 1], ce[K_][:, 0]), ar[K_])
                if voce is None and not pelle and mt is not None:
                    # materiale misto: decide la mappa del metallo, punto per punto se ci sono tutti e due
                    im = np.zeros((L, L), bool); disegna(im, uv[:, :2][I[K_]]); f_m = (mt[im] > .5).mean() if im.any() else 0
                    altro = g if g != 'M' else ('C' if d in ('mani', 'piedi', 'cintura') else 'V')
                    for g_, w in (('M', im & (mt > .5)), (altro, im & (mt <= .5))) if .12 < f_m < .88 else ((('M', im),) if f_m >= .5 else ((altro, im),)):
                        Z.setdefault(t, {}).setdefault((NOMI[d][g_], g_, '-'), np.zeros((L, L), bool))[w] = True; CON.setdefault(t, {}).setdefault((NOMI[d][g_], g_, '-'), np.zeros((L, L)))[w] += cn[w]
                    continue
                z = Z.setdefault(t, {}).setdefault(chi, np.zeros((L, L), bool)); disegna(z, uv[:, :2][I[K_]]); CON.setdefault(t, {}).setdefault(chi, np.zeros((L, L)))[:] += cn
    for t, g in Z.items():
        V = [[(c[0], c[1]), c[2], im, ''] for c, im in g.items() if im.any()]
        tot = sum(v[2].astype(int) for v in V); nome = t.lower()
        # zone quasi tutte in comune con un'altra: la grafica e' la stessa, non si possono dividere
        V.sort(key=lambda v: -v[2].sum()); T2 = []
        for v in V:
            n_ = max(1, v[2].sum()); lib = v[2] & ~np.logical_or.reduce([w[2] for w in T2] or [np.zeros((L, L), bool)])
            if T2 and (lib.sum() / n_ < .5 or lib.mean() < .003): continue
            u = next((w for w in T2 if w[0] == v[0] and w[1] == v[1]), None)
            if u: u[2] |= v[2]
            else: T2.append([v[0], v[1], v[2].copy(), v[3]])
        # stesso nome: la parte piccola va con la grande, a meno che siano davvero due cose
        T2.sort(key=lambda v: -v[2].sum())
        for v in T2[::-1]:
            u = next((w for w in T2 if w is not v and w[0][0] == v[0][0] and w[2].sum() >= v[2].sum() * (2 if len(T2) <= 16 else 1)), None)
            if u: u[2] |= v[2]; T2 = [w for w in T2 if w is not v]
        while len(T2) > 16:
            v = T2.pop(); next((w for w in T2 if w[0][1] == v[0][1]), T2[0])[2][v[2]] = True
        M = np.full((L, L), 255, 'u1')
        for i, v in reversed(list(enumerate(T2))): M[v[2]] = i
        # punti usati da piu' zone: vanno a quella che ci appoggia piu' superficie
        molte = sum(v[2].astype(int) for v in T2) > 1
        if molte.any():
            W_ = []
            for v in T2:
                c = CON[t].get((v[0][0], v[0][1], v[1])); c = np.zeros((L, L)) if c is None else c.copy()
                for ax in (0, 1): c = sum(np.roll(c, k, ax) for k in range(-6, 7))
                W_.append(np.where(v[2], c + 1e-9, 0))
            M[molte] = np.argmax(W_, 0)[molte]
        # nome definitivo: il posto del corpo dove cadono davvero i suoi triangoli
        conta = [collections.Counter() for _ in T2]
        for ce, po, ar in DOVE[t]:
            z_ = M[ce[:, 1], ce[:, 0]]
            for i in range(len(T2)):
                for d in set(po[z_ == i]): conta[i][d] += ar[(z_ == i) & (po == d)].sum()
        generici = {n for q in NOMI.values() for n in q.values()}
        for i, v in enumerate(T2):
            if not conta[i]: continue
            tot_ = sum(conta[i].values()); d, a_ = conta[i].most_common(1)[0]; no, g_ = v[0]
            famiglia = {q for q in NOMI if NOMI[q][g_] == no} if g_ in 'MVC' and no in generici else {q for q in PELLE if PELLE[q] == no} if g_ == 'P' and no in PELLE.values() else None
            if famiglia is None or sum(conta[i][q] for q in famiglia) >= .9 * a_ and a_ > .38 * tot_: continue
            if a_ < .38 * tot_ and g_ != 'P': v[0] = (dict(M='Maglia di ferro' if v[1] == 'g' else 'Parti in metallo', V='Rifiniture di stoffa', C='Rifiniture di cuoio')[g_], g_); continue  # la stessa grafica e' sparsa ovunque
            v[0] = (NOMI[d][g_] if g_ != 'P' else PELLE.get(d, 'Pelle'), g_)
        lum = luce(T.get(nome, b'')); lum = decodificata(nome) if lum is None else lum; med = []
        for i in range(len(T2)):
            if lum is None: med.append(None); continue
            a, c = lum.shape[:2]; w = M[(np.arange(a) * L // a)[:, None], np.arange(c) * L // c] == i; w &= lum.max(-1) > .06; med.append(tinte(lum[w]) if w.sum() > 20 else None)  # senza i vuoti neri
        if len(T2) > 1:
            for _ in range(L):
                vuoti = M == 255
                if not vuoti.any(): break
                N_ = M.copy()
                for ax, s in ((0, 1), (0, -1), (1, 1), (1, -1)):
                    q = np.roll(M, s, ax); w = (N_ == 255) & (q != 255); N_[w] = q[w]
                M = N_
        voci = [v[0][0] for v in T2]
        R[nome] = dict(daybreak=DB in f and DB != '-', mappa=M, zone=[(v[0][0], v[0][1] + v[1], '' if med[i] is None else '|'.join('%02x%02x%02x' % tuple(int(round(255 * q)) for q in k) for k in med[i])) for i, v in enumerate(T2)])
        print(os.path.basename(f)[:9], t, [(v[0][0], v[0][1], v[1], v[3], R[nome]['zone'][i][2]) for i, v in enumerate(T2)])
pickle.dump(R, open(f'{OUT}/zone{K}.pkl', 'wb'))
