# L'installatore si aggiorna da solo: come pubblicare le prossime release
**Da:** Natsu975 | **Urgenza:** media
## Problema
Dalla 1.7.2 l'exe guarda l'ultima release di questo progetto e, se è più nuova, la scarica e la installa da solo. Se una release è fatta in modo diverso, chi ha già l'installatore non la riceve.
## Dove
`installatore/src/novita.rs`
## Soluzione proposta
A ogni release:
- etichetta uguale alla versione in `installatore/Cargo.toml` e `Cargo.lock`, per esempio `v1.8.0`, sempre più alta dell'ultima
- un solo zip, `Colourful.Ascension.zip`, con dentro solo `Colourful Ascension.exe` (nomi nuovi, dalla prima release dopo la 1.10.0)
- segnata come «Latest», non come bozza o prova: quelle l'exe non le vede
## Verificato
Provato con una cartella di Daybreak finta: aggiornamento dalla release vera 1.7.0, doppio clic, zip rovinato, GitHub che non risponde, senza rete, versione già ultima. Non resta nessuno zip o file vecchio.
