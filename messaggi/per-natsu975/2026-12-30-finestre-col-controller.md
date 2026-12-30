# Finestre: palette col controller, più due correzioni piccole
**Da:** kyrei71 | **Urgenza:** bassa
## Problema
Nel menu skin (e in quello dei colori dell'interfaccia) col controller non si trovavano le palette: il loro tasto si raggiungeva solo dai colori, con A, A, quattro volte su e sinistra. Dalle categorie e dalla lista non c'era strada, e niente lo diceva.
## Dove
Ho toccato la tua parte col permesso di kyrei71: `skin-mod/src/lista.rs`, `reliquia.rs`, `tasti.rs`.
## Cosa cambia
1. **`lista.rs`:** RB (R1, F2 da tastiera) apre e chiude le palette da ogni passo, e si legge sul loro pulsante. Dalle categorie si sale coi versi ai due tasti in alto. Chiudendo le palette si torna al passo da cui si erano aperte (campo `ritorno`).
2. **`reliquia.rs`:** `inizio` è la prima riga che si vede. Prima era sempre la 0: dopo aver fatto scorrere l'elenco col mouse, il primo tasto metteva il riquadro su una riga nascosta.
3. **`tasti.rs`:** nel pannello di prima valgono anche Esc, 4, 3, 1 e 2, come nelle altre finestre. I vecchi F7, F8, PagSu e PagGiù restano.
## Verificato
- 160 prove passate. Due sono nuove: le palette da ogni passo con controller e tastiera, e le schermate malus, controllo e creazione delle reliquie coi quattro versi.
- Arena e Boss Rush: le prove di prima arrivano già a tutto, non ho cambiato niente.
- **In gioco non è ancora provato.**
## Resta così
La ricerca e il codice colore si scrivono solo con la tastiera: col controller ci sono categorie, «Salta 10» e la levetta destra.
