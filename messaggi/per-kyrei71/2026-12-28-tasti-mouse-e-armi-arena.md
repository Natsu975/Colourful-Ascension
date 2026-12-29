# Promemoria: tastiera e mouse sempre, e armi dell'arena al posto dell'inventario
**Da:** Natsu975 | **Urgenza:** media
## Problema
Due richieste di Natsu975, valide per tutto quello che facciamo da ora in poi:
1. **Ogni funzione deve andare sia con il controller sia con tastiera e mouse.** Vale anche per la rotellina, in tutte le sezioni che scorrono, e per i tasti mostrati a schermo, che devono essere quelli del dispositivo in uso.
2. **Le armi scelte nel menu dell'Arena devono sostituire l'inventario, e la partita deve partire già con quelle:** non aggiungersi alle armi che il giocatore ha.
## Dove
1. Tutte le finestre e i comandi, compresi quelli del motore dell'arena.
2. Motore dell'arena: `armi.modo`, `armi.elenco` e `armi.effetti` di `scelta.json` (`arena/LEGGIMI.md`).
## Soluzione proposta
1. Provare ogni funzione nuova due volte: solo controller, poi solo tastiera e mouse. Per la rotellina si può usare `skin-mod/src/rotella.rs`: nelle nostre prove il gioco non ce la passava, quindi la leggiamo da Windows mentre una nostra finestra è aperta.
2. Con `modo: "scelte"`, all'inizio della partita togliere le armi presenti e mettere quelle di `elenco` con i loro effetti, prima che il giocatore possa combattere.

Da decidere insieme, perché `LEGGIMI.md` non lo dice: un posto `null` resta vuoto anche se prima lì c'era un'arma? Dalla richiesta noi capiamo di sì. E se tutti e sei i posti sono `null`? Se vi torna, conviene scriverlo in `arena/LEGGIMI.md`.
## Verificato
- La finestra dell'Arena si usa in gioco con controller, frecce e clic del mouse. La rotellina passa le prove del codice, ma in gioco non è ancora confermata.
- La finestra scrive in `scelta.json` le armi e gli effetti scelti.
- Non provato: togliere e dare le armi in partita. È la parte del motore.

**Aggiornamento del 29/12:** il punto 2 è fatto dal motore dentro la mod, vedi `2026-12-29-motore-arena.md`. Un posto `null` resta vuoto; se sono tutti vuoti Avvia non parte. Resta valido il punto 1.
