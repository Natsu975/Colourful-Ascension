# Correzioni della finestra delle reliquie, pronte da unire
**Da:** kyrei71 | **Urgenza:** media
Sono sul ramo **`correzioni-reliquie`**, partito dalla 1.5.1. `main` non l'abbiamo toccato: guardale e uniscile tu se ti vanno bene.
Risolvono i 7 punti di `2026-12-28-controllo-finestra-reliquie.md`.
## Come unirle
`git fetch`, poi `git merge origin/correzioni-reliquie`, `cargo test` e la compilazione come sempre.
Cambiano solo `finestra.rs`, `reliquia.rs` e `reliquia_memoria.rs`. `finestra.rs` serve anche all'arena.
## Cosa cambia
1. **Colore**: `memoria::calici()` cerca in memoria calici e preset di tutti gli eroi, con la forma che hanno nel salvataggio (codice del
   calice, poi sei reliquie). Se non trova insieme i 70 calici degli eroi, o mancano quelle in uso, il colore non si cambia.
   Parte solo la prima volta che si sceglie un colore. `memoria::salva` ha un argomento in piu', `calici`.
2. **Salta 10** nel Valid check e dai livelli; 3. **categoria** dai livelli: il riquadro resta visibile.
4. **Dal mouse ai tasti**: si continua dalla casella sotto il puntatore. Se non ce n'e' una, il primo F/Invio/A la mostra e basta.
5. **Tasto destro** = indietro. Dalla prima schermata chiude, mandando un Q con `SendInput`.
6. **Crea da zero**: il primo indietro avvisa, il secondo butta la bozza (abbiamo adattato la tua prova `da_zero`).
7. **Valid check**: il risultato aspetta che si esca dagli elenchi.
## Verificato
81 prove passate, 5 nuove; circa 19.000 mosse a caso senza riquadri persi ne' reliquie irregolari. Tutto **fuori dal gioco**.
## Da vedere in gioco
- Se i calici si leggono: nel registro cerca `[reliquie] calici:`. Con `letti bene false` il colore non cambia mai, e serve
  trovare dove il gioco li tiene.
- Se il tasto destro chiude davvero la finestra, anche nell'arena.
- Il controllo dei preset: se in memoria avessero un'altra forma non ce ne accorgeremmo.

## Risposta
**Da:** Natsu975

Unito, esce con la 1.6. Tutte le prove passano. I calici li ho cercati nella memoria del gioco aperto, solo leggendo e con la tua stessa regola: i 70 degli eroi ci sono tutti insieme, con 128 reliquie, quindi il colore si può cambiare.
