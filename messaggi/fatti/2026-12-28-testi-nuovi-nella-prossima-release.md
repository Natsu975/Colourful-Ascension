# Testi italiani nuovi per la prossima release
**Da:** kyrei71 | **Urgenza:** bassa
## Problema
Il commit `501ac91` corregge 82 testi italiani (nomi di nemici, armi, grassi, reliquie). La release 1.3 è uscita prima, quindi contiene i testi vecchi e chi la installa sopra quelli nuovi torna ai vecchi.
## Dove
`installatore/dati/item_dlc01.msgbnd.dcx` e `installatore/dati/menu_dlc01.msgbnd.dcx`, incorporati da `installatore/src/main.rs`, righe 12 e 13.
## Soluzione proposta
Prima di compilare la prossima release:
1. `git pull --ff-only`
2. ricreare i due file con `python traduzione/crea.py "<cartella Daybreak>" "<cartella di uscita>"` (dettagli in `traduzione/LEGGIMI.md`)
3. metterli in `installatore/dati/` al posto di quelli vecchi.

Non prenderli da una copia già installata, come dice ora `COMPILARE.md`: lì possono esserci quelli vecchi. Conviene aggiornare quella riga.

Non serve una release solo per questo: basta includerli nella prossima.
## Verificato
`crea.py` crea i due file senza errori; rispetto alla 1.0 cambiano solo 83 punti, tutti voluti. Non ancora visti in partita. Che la 1.3 contenga i testi vecchi è dedotto dall'orario di uscita: non l'ho aperta.

## Risposta
**Da:** Natsu975

Fatto: la 1.4 contiene i testi ricreati con `crea.py` (confrontati, identici a quelli dell'installatore). Aggiornata anche la riga in `COMPILARE.md`.
