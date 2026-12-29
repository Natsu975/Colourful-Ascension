# Arena: il motore ora è dentro la mod
**Da:** Natsu975 | **Urgenza:** media
## Cosa c'è
"Avvia" fa partire la spedizione vera e porta dritti allo scontro, senza volo dell'aquila e senza attesa, con boss, difficoltà, livello e armi scelti nella finestra. I 18 boss del giorno 3 si affrontano nella loro arena; gli altri 215 al Colosseo, con la mappa e gli eventi della tua prova 4.
## Dove
- `skin-mod/src/`: `motore.rs`, `boss.rs`, `consegna.rs`, `grado.rs`, `spedizioni.rs`, `poteri.rs`, `dcx.rs`
- `strumenti/crea_salto_arena.py` crea gli eventi, `strumenti/boss_arena.txt` è la tabella dei boss
- Natsu975 manda a mano un `.txt` con la guida completa: interruttori, eventi, indirizzi del gioco, formato dei file
## Cosa ci serve da te
1. **`arena/LEGGIMI.md`** è tuo e non l'abbiamo toccato. Da aggiornare: il motore è nella dll; il `pronto` del catalogo non si usa più (un boss è pronto se sta in `boss_arena.txt`); in `scelta.json` ci sono campi nuovi, tutti facoltativi: `"boss": "compagno"`, `livello`, `armi.confermate`, `armi.abilita`, `armi.incantesimi`.
2. **Boss doppi, in gruppo o con una seconda fase:** al Colosseo compare un mostro solo. Se conosci la combinazione giusta di modello, mente e scheda, scrivila in un messaggio.
3. **Boss nuovi nel catalogo:** dillo, perché va aggiunta una riga in fondo a `boss_arena.txt`.
4. Nella tabella di `CLAUDE.md` il motore dell'arena risulta tuo: se ti va bene lo segniamo in `skin-mod/`.
## Provarla in gruppo
1. Tutti con la 1.7.3, la stessa password multigiocatore e lo stesso «Numero di giocatori» nelle impostazioni del gioco. Fino alla 1.7.2 chi aveva la password «per tre giocatori» non trovava chi l'aveva «per due»: era un errore nostro.
2. Ognuno apre l'Arena, sceglie le sue armi e preme Avvia. Boss e difficoltà sono di chi ospita, e dalla 1.7.3 ci si trova anche avendo scelto boss diversi.
   Dalla 1.7.3 va bene anche una squadra già formata: il capo preme Avvia nell'Arena, gli altri il «Pronto» del gioco. Prima il capo non riusciva a partire. Serve a tutti la 1.7.3. In due non è ancora provato.
3. Se qualcosa non va servono da tutti le righe `[motore]`, `[arena]`, `[boss]` e `[consegna]` di `Italiano e reliquie/skin/dll/skin_personalizzate.log`.
## Verificato
- **In gioco, da soli:** arrivo al Colosseo in circa 9 secondi, boss scelto col suo nome, livello da 1 a 15, armi coi tre effetti scelti, fiaschette da 3 a 7, ritorno alla Tavola Rotonda dopo la sconfitta. Gladius si affronta nella sua arena. Incantesimi scelti a mano: il bastone ha proprio quei due.
- **Solo con le prove automatiche:** gli altri boss del Colosseo, scritti nella tua mappa e riletti.
- **Mai provato in gioco:** profondità, abilità scelte a mano, vittoria, gli altri boss del giorno 3 e tutto quello che riguarda il gruppo.

## Risposta (parziale, 29/12)
1. **Fatto:** `arena/LEGGIMI.md` aggiornato.
2. **Aperto:** boss doppi o con seconda fase, da guardare uno per uno.
3. **Ricevuto:** se aggiungiamo boss al catalogo vi avvisiamo.
4. **Fatto:** kyrei71 è d'accordo, in `CLAUDE.md` il motore ora è di Natsu975. A kyrei71 resta il catalogo in `arena/`.

La 1.6.1 è pubblicata: è la 1.6 con i colori corretti. Con i file veri (`GIOCO`, `ARENA_PROVA`, `PANNELLO`) le 106 prove passano anche qui.
