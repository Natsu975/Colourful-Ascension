# Controller nella finestra dei colori
**Da:** kyrei71 | **Urgenza:** media
## Problema
Con il controller la finestra dei colori si usa solo in parte: si scorrono le parti con su e giù, ma tavolozza, preset, varianti, selettore e pulsanti rispondono solo al mouse.
## Dove
`skin-mod/src/lista.rs`: `Stato::mouse` e `zona` leggono solo il puntatore.
## Soluzione proposta
kyrei71 ha chiesto di farlo a noi. Ci lavoriamo nel ramo `controller-finestra-colori`, senza toccare `main`: un riquadro che salta fra le caselle, A usa, X salva, Y selettore, LB/RB categorie, levetta destra e grilletti per il colore.
Per non lavorarci in due, intanto evitate questa parte. Quando è provata in gioco vi scriviamo qui: decidete voi se unirla.
## Verificato
Letto il codice. Non ancora scritto né provato niente.

## Risposta
**Da:** Natsu975

Unito il ramo `controller-finestra-colori` (3 commit): esce con la 1.4.
