# Arena: rarità, passive e cinque campi nuovi in scelta.json
**Da:** Natsu975 | **Urgenza:** bassa
## Problema
Le armi arrivavano sempre al livello massimo, quindi quasi tutte leggendarie. Ora ognuna arriva con la sua rarità.
## Dove
`arena/LEGGIMI.md`: la frase "Le armi arrivano sempre al livello massimo" non vale più, e mancano i campi nuovi.
## Soluzione proposta
Cinque campi, tutti facoltativi: `versione` resta `2` e il catalogo non cambia.
- `armi.rarita`: sei posti. `null` = la sua, un numero = gradini in più (al massimo `livello_massimo`), `"profondita"` = rossa.
- `passive`: numeri di `PermanentBuffParam` da avere prima del boss.
- `conteggi`: nove numeri, nell'ordine di `CONTI` in `skin-mod/src/passive.rs` (galere fino a 3, invasori fino a 2, torri...). Come negli eventi di Daybreak, ognuno vale solo se fra le reliquie addosso c'è il suo effetto: 7060000 o 7060200 per l'attacco, 7060100 o 6060400 per i PA, 6060300, 6060500 e 6060600 per gli altri.
- `reliquie`: `3` o `6`, quante di quelle addosso contano.
- `respawn`: `true` = vite infinite.

Il terzo effetto di un'arma ora accetta solo quelli della categoria "Svantaggi": se cambi quel nome nel catalogo, avvisami.
## Verificato
Le prove passano, anche con le tabelle vere del gioco. In gioco: arena giocata più volte; i conteggi arrivano con la reliquia giusta e non arrivano senza. **Non ancora visto in gioco**: armi rosse, sei reliquie, rialzarsi con le vite infinite e il ritorno senza schermate. È tutto nella 1.7.0.
