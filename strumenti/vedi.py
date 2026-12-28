"""Disegna la finestra dei colori fuori dal gioco, con le posizioni vere della mod.
uso: vedi.py pezzi.json quadro.txt cartella_immagini uscita.html [sfondo.png]
pezzi.json lo scrive crea_gfx.py, quadro_*.txt la prova "anteprima" della mod; le immagini MENU_*.png vengono dai fogli del gioco.
ICONE=cartella con le immagini del gioco, col nome intero (MENU_ItemIcon_19132.png) o corto: effetti s20206.png, reliquie r19132.png."""
import html, json, math, os, re, sys
pezzi = json.load(open(sys.argv[1], encoding='utf-8'))
quadro = dict((r.split('\t')[0], r.rstrip('\n').split('\t')[1:]) for r in open(sys.argv[2], encoding='utf-8'))
img = sys.argv[3]; O = []; n = 0
def icona(nome):
    d = os.environ.get('ICONE', 'icone'); f = f'{d}/{nome}.png'
    return f if os.path.exists(f) else f'{d}/{"r" if "Item" in nome else "s"}{int(nome[-5:]) if nome[-5:].isdigit() else 0}.png'
senza = {p['nome'] for p in pezzi} ^ set(quadro)
assert not senza, f'nomi diversi fra schermata e mod: {senza}'
for p in pezzi:
    x, y, sx, sy, col, testo = quadro[p['nome']]; x, y, sx, sy = map(float, (x, y, sx, sy))
    if x < -1000: continue
    t = p['tipo']; n += 1
    if t == 'fondo':
        a, b, w, h = p['r']; O.append(f'<div style="left:{a}px;top:{b}px;width:{w}px;height:{h}px;background:url({img}/MENU_Cmn_bg_01.png) -{a}px -{b}px/1920px #0c0b0e"></div>')
    elif t == 'img9':
        nome, w, h, m, my, _ = p['img']
        O.append(f'<div style="left:{x}px;top:{y}px;width:{w / 2 * sx}px;height:{h / 2 * sy}px;box-sizing:border-box;border-style:solid;border-width:{my / 2}px {m / 2}px;border-image:url({img}/{nome}.png) {my} {m} fill"></div>')
    elif t == 'img':
        nome, w, h = p['img']; O.append(f'<img src="{img}/{nome}.png" style="left:{x}px;top:{y}px;width:{w / 2 * sx}px;height:{h / 2 * sy}px;opacity:{.31 if p["nome"][0] == "Q" or p["nome"][0] == "L" and p["nome"][1:].isdigit() else .43 if p["nome"] in ("Div", "Corsa") or p["nome"][0] == "V" and p["nome"][1:].isdigit() and nome == "MENU_Cmn_scrollBar_00" else 1}">')
    elif t == 'testo':
        s = testo if testo != '\x01' else p['t']
        O.append(f'<div style="left:{x}px;top:{y}px;width:{p["w"] - 4}px;padding:0 2px;text-align:{p["al"]};font:{p["px"] * .92}px/1.3 Garamond,Georgia;color:#{bytes(p.get("colore", (196, 201, 206))).hex()};white-space:nowrap;transform:scale({sx},{sy});transform-origin:0 0">{re.sub(r"<img src='img://(.*?)' width='(.*?)' height='(.*?)' vspace='0'>", lambda m: f'<img src="{icona(m[1])}" style="width:{m[2]}px;height:{m[3]}px;left:2px;top:2px">', s) if '<' in s or '&' in s else html.escape(s)}</div>')
    else:
        k = [int(col[i:i + 2], 16) / 255 for i in (1, 3, 5)] if col else (1, 1, 1)
        c = lambda q: f'rgba({",".join(str(round(a * b)) for a, b in zip(q, k))},{q[3] / 255:.3f})'
        d = g = ''
        for j, (contorni, r) in enumerate(p['f']):
            f = c(r) if not isinstance(r[0], str) else f'url(#g{n}_{j})'
            if isinstance(r[0], str):
                v, da, lungo, passi = r; q = (da, 0, da + lungo, 0) if v == 'h' else (0, da, 0, da + lungo)
                g += f'<linearGradient id="g{n}_{j}" gradientUnits="userSpaceOnUse" x1="{q[0]}" y1="{q[1]}" x2="{q[2]}" y2="{q[3]}">' + ''.join(f'<stop offset="{a}" stop-color="{c(z)}"/>' for a, z in passi) + '</linearGradient>'
            d += f'<path fill-rule="evenodd" fill="{f}" d="' + ''.join('M' + 'L'.join(f'{a:.2f},{b:.2f}' for a, b in z) + 'Z' for z in contorni) + '"/>'
        O.append(f'<svg style="left:0;top:0;overflow:visible" width="1" height="1"><g transform="translate({x},{y}) scale({sx},{sy})">{g}{d}</g></svg>')
fondo = f'url({sys.argv[5]}) 0 0/1920px' if len(sys.argv) > 5 else '#141828'
open(sys.argv[4], 'w', encoding='utf-8').write(f'<meta charset="utf-8"><style>body{{margin:0;overflow:hidden;background:{fondo}}}div,img,svg{{position:absolute}}</style>' + ''.join(O)); print('ok', n)
