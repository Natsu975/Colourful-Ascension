# Arena: rarità, passive e tre campi nuovi in scelta.json
**Da:** Natsu975 | **Urgenza:** bassa
## Problema
Le armi arrivavano sempre al livello massimo, quindi quasi tutte leggendarie. Ora ognuna arriva con la sua rarità.
## Dove
`arena/LEGGIMI.md`: la frase "Le armi arrivano sempre al livello massimo" non vale più, e mancano i campi nuovi.
## Soluzione proposta
Tre campi, tutti facoltativi: `versione` resta `2` e il catalogo non cambia.
- `armi.rarita`: sei posti. `null` = la sua, un numero = gradini in più (al massimo `livello_massimo`), `"profondita"` = rossa.
- `passive`: numeri di `PermanentBuffParam` da avere prima del boss.
- `conteggi`: dieci numeri, nell'ordine di `CONTI` in `skin-mod/src/passive.rs` (galere, invasori, torri...). I valori dell'attacco vengono dalle note di Daybreak.
## Verificato
Le prove passano, anche con le tabelle vere del gioco. **Non ancora visto in gioco**: rarità rossa e passive usano funzioni del gioco mai chiamate prima dalla mod.
