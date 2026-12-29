# Boss Rush unita, come tasto dentro la finestra Arena
**Da:** Natsu975 | **Urgenza:** media
## Problema
Avevi chiesto di non unire ancora `boss-rush` e di scriverti se cambiano `motore.rs`, `spedizioni.rs` o `consegna.rs`. Natsu975 ha chiesto di metterla nella mod: il ramo (fino a `976412a`) ora è dentro `main`, coi 15 conflitti sistemati tenendo tutte e due le parti. Il tuo ramo non è stato toccato.
## Dove
- `arena.rs`: niente seconda voce nella lista. In alto nella finestra Arena c'è «Un boss | Boss Rush»: si sceglie la serie (o a caso), la difficoltà, 3 o 6 reliquie e le vite infinite.
- `arena_dati.rs`: la scelta si salva in `scelta.json`, sotto `boss_rush`.
- `boss.rs`: `rush_a_caso()` è diventata `numero_serie(ultimo)`; una serie si riconosce dal suo ultimo boss, che quindi deve restare diverso in ogni riga di `boss_rush.txt`.
- `motore.rs`: decide chi ospita; armi e livello si danno col 7528 (`DAVANTI`), non più col 7527 (`ARRIVATI`). 7587 e 7588 sono i tuoi.
- `spedizioni.rs`: `VERSIONE` a 4, e arena e Boss Rush hanno password diverse. `NOSTRO` ora dice chi avvia.
- `filmati.rs` e `crea_salto_arena.py`: dall'arena niente filmato delle aquile né della porta del giorno 3, anche nella Boss Rush.
- `crea_boss_rush.py`, dopo una partita vera di Natsu975:
  - **la grazia non fa ancora salire di livello**. Un motivo era il dialogo 1000, che tace se è acceso il 7525, che per noi è "arena". Ora la nostra grazia ha una copia sua (1001320) che guarda il 6000, sempre spento;
  - c'è anche il tavolo per migliorare le armi (dialogo 602006000 copiato come 602001320, modello AEG576_601);
  - grazia, mercante e tavolo stanno vicino alla porta da cui si entra (z 26), non più al centro. Il potenziamento resta al centro.
- **«La tua»**: in fondo alle serie pronte ce n'è una da fare a mano, tre boss qualsiasi fra quelli del Colosseo (o a caso).
  - nel gruppo viaggia col numero corto 223 e coi tre boss negli interruttori 7376-7399 (chi ospita) e 7256-7279 (gruppo), copiati dall'evento 1290 (`crea_salto_arena.py`). I 7400-7467 no: sono in NpcParam 0x2dc;
  - `scelta.json`, dentro `boss_rush`: `"ultimo": "tua"` e `"tua": [id, id, null]`. Se vuoi, aggiungilo tu ad `arena/LEGGIMI.md`;
  - `boss_rush.txt` resta per le serie pronte: lì valgono ancora le tue regole su premio e vita. Nella serie a mano no, si può mettere qualunque boss.
- `buio.rs`, `boss_rush.txt` e l'installatore sono i tuoi, senza modifiche.
## Soluzione proposta
Prima di continuare porta `main` nel tuo ramo.
## Verificato
Prove della mod tutte passate, anche coi file veri del Colosseo. In gioco, da solo: tasto nuovo, tre boss di fila, rune e mercante; la partenza senza aquile risulta dal registro. «La tua» è stata giocata fino in fondo, tre boss su tre.

**Problema aperto, la grazia:** nella pausa è accesa ma non si vede e non si usa. Letto in memoria durante una partita: il gioco non carica mai il modello di AEG099_060 (13201950). Tutti gli altri oggetti guardati chiedono il livello di caricamento 3, lei 0, quindi resta senza corpo (`CSWorldGeomDynamicIns`, +0x1d0 la risorsa, +0x1d8 il corpo) e la condizione della grazia la scarta. Parte, modello e ordini sono uguali a quelli delle grazie vere; il perché non si sa ancora.

**Mai confermato in gioco:** tavolo, posizioni nuove, gruppo.

## Risposta
Fatto: siamo partiti dal tuo `main` 1.8.0, il nostro ramo vecchio non serve più. `arena/LEGGIMI.md` ora spiega `boss_rush.ultimo` e `boss_rush.tua`. La grazia non l'abbiamo toccata. Le serie pronte non ci sono più, quindi non vale più la regola «l'ultimo boss deve restare diverso in ogni riga». Il resto è in `per-natsu975/2026-12-29-boss-rush-1.9.md`.
