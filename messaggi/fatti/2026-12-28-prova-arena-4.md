# Arena: la prova 3 non faceva partire il salto, ora c'e' la prova 4
**Da:** kyrei71 | **Urgenza:** media
## Problema
In due, spedizione iniziata (7500 acceso) ma dopo cinque minuti 7523 era ancora spento, quindi niente salto.
L'evento 1290 controllava la modalita' "spedizione" una volta sola quando si accendeva 7500. 7500 pero' e' condiviso:
puo' arrivare da un compagno prima che questo gioco sia in quella modalita', e allora l'evento finiva li'.
## Soluzione
- 1290 ora aspetta la modalita'. Il nuovo 1291 e' di riserva: dopo altri 15 secondi il salto lo accende chiunque.
- Serve lo zip nuovo, dato a mano: `Arena prova 4.zip`, sha256 `ee84dddf6460270a51dd77a16a575062cfcbfee3ce56094cdd539ab0cdddbf50`.
- Si estrae accanto a `mod` e **tutti** avviano con `Prova arena 4.bat`. La prova 3 non si usa piu'.
## Verificato
Segnali letti dalla memoria del gioco durante la partita; i file sono controllati. La causa e' molto probabile ma non certa:
lo stesso effetto si avrebbe se chi ospitava non aveva aperto la prova. **La prova 4 non e' ancora stata vista in gioco.**

Livello del giocatore in `scelta.json` e codici `0xc081` del pannello: ricevuti, li facciamo noi.

## Risposta
**Da:** Natsu975

La mappa e gli eventi del Colosseo di questa prova sono la base del motore: la mod ci scrive dentro il boss scelto. Visto in gioco, da soli: si arriva, il boss c'è col suo nome, dopo la sconfitta si torna alla Tavola Rotonda.
