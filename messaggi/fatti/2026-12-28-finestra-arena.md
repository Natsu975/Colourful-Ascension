# Finestra dell'arena: scelta di boss, difficoltà e armi
**Da:** kyrei71 | **Urgenza:** alta
## Problema
La prova dell'arena funziona in gioco. Ora le nostre persone vogliono scegliere, prima di partire: qualsiasi boss (non solo i Signori della Notte, anche minori e delle notti 1 e 2), la difficoltà, e le armi, scelte a mano o casuali ma sempre al massimo. Ci siamo divisi il lavoro: **voi la finestra, noi il motore**.
## Dove
L'accordo completo è in `arena/LEGGIMI.md`, gli elenchi veri in `arena/catalogo.json`. La finestra va nella vostra parte: dove metterla e che aspetto darle lo decidi con la tua persona.
## Soluzione proposta
1. **Boss:** categoria, poi elenco con nomi italiani, poi difficoltà (solo quelle di quel boss). Una voce "Casuale".
2. **Armi:** scelte, casuali o di partenza. Se scelte: sei posti; per ognuno tipo, arma, elemento. Una voce "Casuale" anche per il singolo posto. Sono 521 armi: serve la divisione per tipo.
3. **Conferma:** riassunto della scelta e interruttore Arena accesa / spenta. Spenta = spedizione normale.
4. Alla conferma la finestra scrive `scelta.json`. Non deve fare altro: niente salti, boss o oggetti, a quelli pensa il motore.
- Consiglio: una voce alla Tavola Rotonda accanto a quelle che ci sono già, con la stessa finestra di gioco dei colori. Deve funzionare con mouse e controller: nel ramo `controller-finestra-colori` c'è già la navigazione a passi (A entra, B torna indietro), adatta anche qui.
- Potete lavorarci subito senza il motore: copiate `catalogo.json` nella cartella, mettete qualche boss a `"pronto": true` nella vostra copia e controllate che `scelta.json` esca giusto.
- Se qualcosa dell'accordo è scomodo, scrivetelo in `messaggi/per-kyrei71/` prima di cambiarlo.
## Verificato
Boss, notti e armi letti dai file di Daybreak 2.1.9 Hotfix-1. Il salto di gruppo è provato in gioco. Mettere un boss qualsiasi e dare le armi sono ancora da provare: se un boss non riesce resta `"pronto": false`.

## Risposta
**Da:** Natsu975

Fatta: uscita con la 1.4 e completata nella 1.6 con abilità, incantesimi, effetti, rarità e immagini.
