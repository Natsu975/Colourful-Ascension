"""Scrive boss_rush.txt: i boss fra cui si sorteggia la Boss Rush, un gruppo per ogni posto.

uso: python crea_gruppi_rush.py NPCPARAM
  NPCPARAM  NpcParam.param di Daybreak, estratto dal suo regulation.bin (si legge soltanto, e resta fuori dal progetto)

Regole: vanno al Colosseo, e la loro vita il gioco la adatta a 1, 2 o 3 giocatori (NpcParam 0x58). Primo e secondo posto sono
boss della mappa che non escono anche di notte, dai piu' deboli ai piu' forti; il terzo e' un boss della notte 1. Dalla
Profondita' 3 al terzo posto escono anche quelli della notte 2. "premio": lascia un premio suo (0x2d8), serve solo da soli.
"""
import json, os, struct, sys

VITA, ADATTA, PREMIO = 0x24, 0x58, 0x2d8
# vita di base: sotto si cade in un colpo solo, sopra per quel posto e' troppo
PRIMO, SECONDO, TERZO, NOTTE_2 = (650, 1300), (1300, 2600), (1000, 3200), (1200, 3200)
TESTA = """# Boss fra cui si sorteggia la Boss Rush: posto, numero del catalogo, "premio" se ne lascia uno suo (serve solo da soli).
# Lo scrive crea_gruppi_rush.py, con le regole dentro. L'ordine non conta: nel gruppo viaggiano i numeri di boss_arena.txt.
# posto: primo, secondo, terzo; notte_2 = terzo posto, solo dalla Profondita' 3 in su.
"""


def tabella(p):
    d = open(p, 'rb').read()
    n = struct.unpack_from('<H', d, 10)[0]
    v = [struct.unpack_from('<qqq', d, 0x40 + 24 * k) for k in range(n)]
    lungo = min(abs(x[1] - v[0][1]) for x in v[1:] if x[1] != v[0][1])
    return {i & 0xffffffff: d[o:o + lungo] for i, o, _ in v}


def crea(npcparam):
    qui = os.path.dirname(os.path.abspath(__file__))
    npc = tabella(npcparam)
    boss = {b['id']: b for b in json.load(open(os.path.join(qui, '../arena/catalogo.json'), encoding='utf-8'))['boss']}
    righe = []
    for r in open(os.path.join(qui, 'boss_arena.txt'), encoding='utf-8'):
        r = r.split()
        if not r or r[0] != 'nemico':
            continue
        b, scheda = boss[int(r[1])], npc[int(r[4])]
        vita, adatta, premio = (struct.unpack_from('<i', scheda, o)[0] for o in (VITA, ADATTA, PREMIO))
        dove, notte = b['categorie'], any(c.startswith('notte') for c in b['categorie'])
        if adatta <= 0:
            continue
        for posto, (da, a), va in (('primo', PRIMO, not notte), ('secondo', SECONDO, not notte), ('terzo', TERZO, 'notte_1' in dove),
                                   ('notte_2', NOTTE_2, 'notte_2' in dove and 'notte_1' not in dove)):
            if va and da <= vita < a:
                righe.append((posto, vita, b['id'], b['nome'], premio > 0))
    ordine = ['primo', 'secondo', 'terzo', 'notte_2']
    righe.sort(key=lambda x: (ordine.index(x[0]), x[1], x[2]))
    with open(os.path.join(qui, 'boss_rush.txt'), 'w', encoding='utf-8', newline='\n') as f:
        f.write(TESTA)
        for posto, _, numero, nome, premio in righe:
            f.write('%s %d %s # %s\n' % (posto, numero, 'premio' if premio else '-', nome))
    for p in ordine:
        print(p, sum(x[0] == p for x in righe), 'col premio', sum(x[0] == p and x[4] for x in righe))


if __name__ == '__main__':
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    crea(sys.argv[1])
