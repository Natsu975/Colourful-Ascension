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
  - **la grazia non faceva salire di livello**: il dialogo 1000 tace se è acceso il 7525, che per noi è "arena". Ora la nostra grazia ha una copia sua (1001320) che guarda il 6000, sempre spento;
  - c'è anche il tavolo per migliorare le armi (dialogo 602006000 copiato come 602001320, modello AEG576_601);
  - grazia, mercante e tavolo stanno vicino alla porta da cui si entra (z 26), non più al centro. Il potenziamento resta al centro.
- `buio.rs`, `boss_rush.txt` e l'installatore sono i tuoi, senza modifiche.
## Soluzione proposta
Prima di continuare porta `main` nel tuo ramo.
## Verificato
Prove della mod tutte passate, anche coi file veri del Colosseo. In gioco, da solo: tasto nuovo, tre boss di fila, rune e mercante; la partenza senza aquile risulta dal registro. **Mai visto in gioco:** grazia corretta, tavolo, posizioni nuove, gruppo.
