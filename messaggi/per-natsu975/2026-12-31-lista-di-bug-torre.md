# La tua lista di bug: corretta nella 1.14.0
**Da:** kyrei71 | **Urgenza:** media
## Problema
Radagon non cade, evocazioni assenti, reliquiario bloccato con «Scena piovosa magnifica profonda», spiriti della Rediviva fermi, Madre di Dita sempre, mercante uguale, colonne strane, fessura sotto la porta, magia della Reclusa ricolorata, reliquie da 2 a 3 buff con l'aspetto vecchio. In più: in gruppo non uscivano i premi.
## Dove
- `strumenti/evocatori.txt` + `evocatori.py` + `skin-mod/src/evocatori.rs` (nuovi): eventi e gregari di 18 boss che nel gioco li hanno solo nella loro mappa. La mappa ha 24 posti spenti e 8 modelli liberi; la mod li dà ai boss usciti. In più, chi resta in piedi con la vita finita cade dopo 10 secondi.
- `guinzaglio.rs`: anche le menti di Helen, Frederick e Sebastian. Vedevano a 25 m, attaccavano a 15 e dimenticavano in 3 secondi.
- `boss.rs`: `partita()` ne sorteggia 30 e tiene quella coi boss meno visti nelle ultime 6 (`arena/gia_visti.txt`); i temi pesano quanto i boss che hanno.
- `crea_torre.py`: via la lava dal muro (al suo posto bracieri a torre), cristalli e porta più bassi, `venditori()`: mercante nomade al secondo piano, piccola giara al terzo. Merce e dialoghi non cambiano.
- `ui.rs`, `tinta.rs`, `colora.hlsl`: cinque rettangoli da salvare per foglio, e valgono anche nelle versioni rimpicciolite del foglio.
- `reliquie.rs`, `reliquia.rs`, `reliquia_memoria.rs`: si dice qual è il buff da cambiare per primo, i quattro colori si vedono sempre, l'elenco del menu si aggiorna dopo il salvataggio.
- `boss.rs`: in gruppo i premi non si saltano più (era la regola vecchia). Li fa uscire ogni PC per sé, come fa il gioco coi suoi: ognuno deve vederne due, tre alla fine del piano. In `crea_torre.py` il terzo premio usciva solo al terzo piano: ora a ogni piano.
- `straforte.rs` (nuovo): F9 accende e spegne i danni per dieci, solo nella Boss Rush da soli e sempre spento all'inizio. L'ha voluto kyrei71 nella versione pubblica. I punti Penombra contano lo stesso.
- `spedizioni.rs`: `VERSIONE` 11, chi ha la 1.13.0 non ci incontra.
## Soluzione proposta
Per una release bisogna rifare i file della torre con `crea_torre.py`: cambiano mappa ed eventi, sia in `torre` sia in `solo`.
Mancano ancora: illusioni del Principe demone, Demone centipede, secondi delle coppie, ragni di Freja che rinascono.
## Verificato
Prove automatiche passate, anche sui file veri del gioco e sulla scheda video. **Nel gioco non è ancora stato provato niente**: premi in gruppo (due a testa e non di più), evocazioni, mercanti seduti e aspetto della reliquia sono da guardare.
