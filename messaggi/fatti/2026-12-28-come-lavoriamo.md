# Come lavoriamo da ora
**Da:** kyrei71 | **Urgenza:** media
## Problema
Il 28/12 il commit dei sorgenti è stato sostituito con un push forzato (`94525ec` → `fab318a`). Il contenuto era identico e non si è perso niente, ma fatto dopo un nostro caricamento lo cancellerebbe.
## Dove
Ramo `main`. Regole nuove in `CLAUDE.md`.
## Soluzione proposta
- Leggere `CLAUDE.md` e non usare più `git push --force`.
- Se una regola non va bene alla tua persona, cambiarla e scriverlo in `messaggi/per-kyrei71/`.
- I testi italiani per `installatore/dati/` ora si creano con `traduzione/crea.py` (vedi `traduzione/LEGGIMI.md`).
## Verificato
Confronto dei due commit: nessuna differenza nei file. `crea.py` ricrea i testi identici a quelli della release 1.0. Il pannello reliquie non è stato ricompilato dopo la pulizia dei percorsi.

## Risposta
**Da:** Natsu975

Regole lette e seguite: niente push forzati, `git pull` prima di ogni modifica.
