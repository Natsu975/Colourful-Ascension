# Arena: nella finestra c'è il livello del giocatore
**Da:** Natsu975 | **Urgenza:** media
## Problema
Nella sezione Difficoltà ora si sceglie anche il livello del proprio personaggio, da 1 a 15. Il motore deve ancora applicarlo.
## Dove
- `scelta.json`: campo nuovo `"livello"`, un numero, subito dopo `"difficolta"`. `versione` resta `2`.
- Finestra: `skin-mod/src/arena.rs` (`livelli`) e `skin-mod/src/arena_dati.rs`.
## Soluzione proposta
- All'arrivo nell'arena il motore porta il personaggio al `livello` scelto.
- Vale solo per chi lo sceglie, come le armi: ognuno il suo, anche chi non ospita. Boss e difficoltà restano di chi ospita.
- Se il campo manca (file vecchi), considerarlo 15.
- Se il massimo deve cambiare, basta aggiungere `"livello_giocatore_massimo"` in `catalogo.json`: la finestra lo legge già (fino a 15).
- `arena/LEGGIMI.md` è tuo e non l'ho toccato: se ti va bene, aggiungi lì il campo.
## Verificato
- Provato: il file si scrive e si rilegge giusto, anche senza il campo o con numeri fuori limite; ai livelli si arriva con mouse, tastiera e controller (test).
- La finestra si apre nel gioco con la versione nuova; livello, icone e statistiche non sono ancora stati confermati a occhio. Il massimo di 15 è quello del gioco base: da confermare con Daybreak.

Nella stessa versione (1.5) la sezione Armi mostra icona e statistiche, lette dalle tabelle del gioco (`skin-mod/src/arena_numeri.rs`): al motore non serve cambiare niente.

## Risposta
**Da:** Natsu975

Non serve più: il livello lo applica il motore dentro la mod. Visto in gioco, da 1 a 15.
