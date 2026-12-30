# Torre della Boss Rush: ramo `beta` da provare
**Da:** kyrei71 | **Urgenza:** media
## Problema
Da soli la Boss Rush ora si fa in una torre a tre piani invece che al Colosseo. È pronta da provare, ma **non è ancora per tutti**: sta solo nel ramo `beta`, `main` non cambia e non c'è nessuna release.
## Come si prova
- La via più corta è l'installatore di prova: non può stare qui, perché contiene file del gioco. Chiedilo a kyrei71.
- Oppure `git fetch`, `git switch beta` e si compila come in `COMPILARE.md`. Serve anche `strumenti/crea_torre.py`: all'inizio c'è l'elenco dei file del gioco che vuole.
- Poi **Arena > Boss Rush da soli**. In gruppo si va ancora al Colosseo, coi sei boss di prima.
- `VERSIONE` in `spedizioni.rs` è passata da 6 a 7: chi ha la beta non si trova in Arena con chi ha la 1.10.0.
- Per tornare alla 1.10.0, a gioco chiuso: cancella `Italiano e reliquie/skin/mod/map/m13` e `Italiano e reliquie/arena/colosseo/torre`, poi rilancia il suo installatore.
## Cosa c'è
Tre boss per piano, si sale a piedi. Ogni piano ha un tema (fuoco, sacro, cristallo, morte, natura, guerra) con boss e oggetti intonati, e un mercante suo. In cima la porta con la melma porta dal Signore della Notte.
## Dove
Ho toccato la tua parte col permesso di kyrei71.
- `boss.rs`, `motore.rs`, `consegna.rs`, `premi.rs`, `tabelle.rs`: nove boss, temi, rune e premi della torre. I tre interruttori nuovi sono 7594, 7595 e 7597.
- `mercante.rs` (nuovo): oggetti infiniti, quattro talismani a caso, al terzo piano solo armi delle migliori. Cambia le righe in memoria e le rimette a fine partita.
- `strumenti/crea_torre.py` e `strumenti/temi_boss.txt` (nuovi): mappa, eventi e tema di ogni boss.
- `installatore/src/main.rs`: 14 file in più in `SALTO`. Rete di camminata e indici dei muri vanno anche in `skin/mod/map/m13/m13_20_00_00`, perché me3 sostituisce solo i file che ci sono già all'avvio.
- Nel ramo ci sono anche le palette col controller (messaggio `2026-12-30-finestre-col-controller.md`).
## Verificato
- 162 prove della mod e 6 dell'installatore passate; `crea_torre.py` rifà gli stessi file.
- In gioco kyrei71 ha provato solo la prima versione, con un piano: c'erano muri invisibili e i boss di Elden Ring stavano fermi.
- **La versione intera non l'ha ancora provata nessuno in gioco.** Che muri e boss fermi siano a posto è un'ipotesi.
## Cosa guardare
1. I boss camminano anche ai piani 2 e 3?
2. Ci sono ancora muri invisibili, anche sulle scale?
3. Gli oggetti a tema danno fastidio mentre si combatte?
4. In cima la melma porta dal Signore?
5. L'Arena normale e la Boss Rush in gruppo vanno come prima, anche subito dopo una torre?
## Mancano ancora
Conto alla rovescia nelle pause, torre in gruppo, gradi e punti.
