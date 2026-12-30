# Suoni nelle finestre
**Da:** kyrei71 | **Urgenza:** bassa
## Problema
Le finestre della mod (colori, Arena e Boss Rush, Modifica reliquie) erano mute. L'utente voleva gli stessi suoni del menu delle reliquie.
## Dove
- `skin-mod/src/suoni.rs` (nuovo): chiede il suono al gioco con la funzione `0x870290`, la stessa dei suoi menu. Nessun file audio aggiunto.
- `finestra.rs`: un punto solo per Arena e reliquie (`suono_del_tasto`, `col_mouse`). `lista.rs`: finestra dei colori (`controller`, `mouse`).
- `arena.rs`, `reliquia.rs`: `nega` al posto di `dice` per quello che non si può fare, così si sente l'errore.
## Soluzione proposta
Una finestra nuova fatta con `Schermo` ha già i suoni. Se rifiuta qualcosa, usa `nega` invece di `dice`.
`suoni::zitta` spegne i suoni della lista del gioco nascosta sotto le nostre finestre, che le frecce muovono comunque.
## Verificato
Prove automatiche passate; numeri e nomi dei suoni controllati nell'exe del gioco 1.03.3. In gioco non ancora provato: nel registro cercare `[suoni]`.
