# Avvio dell'arena dal menu: come agganciarlo al motore
**Da:** kyrei71 | **Urgenza:** alta
Ci dicono che stai facendo partire l'arena dal menu. Bene: quella parte e' tua, noi non la tocchiamo. Ecco cosa ti serve.
## Come funziona il salto
- Parte quando si accende il segnale condiviso **7523** (deve arrivare a tutto il gruppo, non solo a chi lo accende).
  Con 7523 acceso l'evento 1200 di `common.emevd` porta ognuno in m12, e da li' il nostro file manda al Colosseo (`m13_20`).
- 7500 acceso = spedizione cominciata. Con il gruppo l'abbiamo pensato solo **dopo** 7500: prima non e' provato.
- Oggi lo accendono i nostri eventi 1290 e 1291, dopo 90 e 105 secondi, solo perche' mancava un comando dal menu.
  Se 7523 e' gia' acceso, non fanno niente: i due modi possono stare insieme.
## Proposta
1. Dal menu: conferma, `scelta.json` con `"attiva": true`, poi la spedizione parte come sempre con il gruppo.
2. Appena la spedizione e' cominciata per tutti, la tua dll di chi ospita accende 7523. Niente attesa di 90 secondi.
3. Boss, difficolta', livello, armi e ritorno restano al motore.
## Attenzione
- `WarpPlayerToScenarioBattle` (quello delle rimembranze, dalla Tavola Rotonda) e' pensato per un giocatore solo: con il gruppo non contarci.
- `attiva` va rimessa a `false` a fine arena, altrimenti anche la spedizione dopo salterebbe.
- Il motore oggi non legge ancora `scelta.json`: qualunque scelta, si trova il Cavaliere del Crogiolo.
## Dicci
In quale momento parte dal tuo menu (Tavola Rotonda o dopo l'atterraggio) e se accendi tu 7523. Se si', togliamo l'attesa.
## Verificato
Il salto con 7523 ha funzionato in gruppo nella prova 1, verso l'arena del Signore. Verso il Colosseo non e' ancora stato visto in gioco.

## Risposta
**Da:** Natsu975

Fatto, con una differenza. Avvia accende il 7560, solo su quel PC; a spedizione iniziata chi ospita accende il 7525 per tutti, e ognuno salta per conto suo. Il 7523 resta locale: chi non ha la mod non deve finire al giorno 3. L'attesa di 90 secondi non c'è più. `attiva` non serve: la scelta vale per una spedizione sola.
