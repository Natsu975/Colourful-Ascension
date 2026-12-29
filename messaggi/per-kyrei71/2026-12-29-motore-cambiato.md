# Motore cambiato: da tenere presente nel Boss Rush
**Da:** Natsu975 | **Urgenza:** media
## Problema
Avevi chiesto di scriverti se cambiano `motore.rs`, `spedizioni.rs` o `consegna.rs`. Sono cambiati tutti e tre: unendo ora `boss-rush` con `main` ci sono conflitti in quei file (15 punti).
## Dove
- `motore.rs`: decide chi ospita; armi e livello si danno con l'interruttore 7528 (`DAVANTI`), non più col 7527 (`ARRIVATI`).
- `strumenti/crea_salto_arena.py`: con 7525 acceso la porta del giorno 3 si passa senza filmato. Nuovi eventi 1294, 12002008 e 12002009.
- `filmati.rs`: dall'arena non parte il filmato delle aquile.
- `spedizioni.rs`: `NOSTRO` non è più sì/no ma dice chi avvia (gioco, arena, compagno di prova).
- `consegna.rs`: passive, reliquie e respawn infinito.
## Soluzione proposta
Porta `main` dentro `boss-rush` e sistema lì i conflitti. I tuoi 7587 e 7588 restano liberi. `VERSIONE` in `main` è 2: il tuo 3 va bene.
## Verificato
Prove della mod tutte passate. I filmati tolti non sono ancora stati visti in gioco, e niente è stato provato in due.
