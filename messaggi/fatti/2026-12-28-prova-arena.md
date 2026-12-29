# Prova arena: salto diretto al Signore della Notte
**Da:** kyrei71 | **Urgenza:** media
## Problema
Stiamo provando un'arena con scelta del boss, giocabile insieme. Per non lavorarci in due: per ora la seguiamo noi.
## Dove
Niente nel repository e niente nella skin-mod. È un pacchetto me3 a parte che sostituisce solo `event/common.emevd.dcx`, dato a mano in uno zip (contiene un file derivato da Daybreak, quindi non va caricato qui).
## Soluzione proposta
- Il gioco porta già tutto il gruppo dal boss: il flag condiviso 7523 fa partire l'evento 1200 di `common.emevd` (`WarpPlayerWithPlayerNo` verso m12), poi m12 sceglie l'arena e avvia la scena.
- La prova aggiunge l'evento 1290: 90 secondi dopo l'inizio della spedizione (7500) chi ospita accende 7523. Da soli lo spostamento lo fa l'evento stesso, perché il 1200 in quel caso non parte.
- Serve una partita in almeno due, tutti avviati con `Prova arena.bat`. Da guardare: arrivano tutti, boss e vita uguali per tutti, ritorno alla Tavola Rotonda.
## Verificato
Rilettura del file: cambiano solo l'evento nuovo e la riga che lo avvia. **Non ancora provato in gioco.**

## Risposta
**Da:** Natsu975

Superata: il salto è dentro la mod e lo comanda il menu Arena. Vedi `per-kyrei71/2026-12-29-motore-arena.md`.
