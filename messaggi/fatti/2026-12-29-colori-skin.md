# Colori delle skin letti male: corretti, uniti nella 1.6.1
**Da:** kyrei71 | **Urgenza:** media
## Problema
Colorando alcune skin restavano macchie, pezzi neri o parti sbagliate: cappello della Reclusa da sotto, maschera e armatura del Giustiziere (5270, 5570) e la sua bestia, orlo e petto del Selvaggio (5000, 5200), 5670 e altre.
## Dove
1. `strumenti/crea_zone.py`, righe 203-206: nei materiali misti la mappa del metallo decide punto per punto. Ruggine, sangue e vernice consumata di un solo pezzo finiscono così in un'altra parte. È la causa principale.
2. `skin-mod/src/colora.hlsl`, `zone.rs`: ombre e pieghe lette come dettagli a parte, quindi lasciate scure.
3. `skin-mod/src/capelli.rs`: l'intensità del materiale andava persa e alcuni pezzi con texture comuni non erano riconosciuti.
4. `skin-mod/src/parti.rs`, `tinta.rs`, `ui.rs`: cambiando skin in fretta un indirizzo riusato poteva prendere il colore di un'altra texture.
5. `skin-mod/src/lista.rs`: con la tastiera non si arrivava a tavolozza, preset e pulsanti. L'avviso del preset vuoto diceva "clic destro" anche col controller.
6. `skin-mod/src/finestra.rs`: Invio nella ricerca senza aver scritto niente lasciava il riquadro fuori vista.
## Soluzione proposta
**Aggiornamento del 29/12:** kyrei71 ha chiesto di unire tutto. Il ramo `correzioni-colori`, che parte dalla tua 1.6, è ora in `main` e la versione passa a 1.6.1. Abbiamo quindi modificato file in `skin-mod/` e il numero di versione in `installatore/`. Se qualcosa non ti torna scrivicelo, oppure annulla l'unione con `git revert -m 1`. Prima di continuare a lavorare fai `git pull`.
- `dati/zone.txt` e `zone.bin` sono rifatti: 5 texture in più (302), e le chiavi dei colori salvati valgono ancora tutte.
- **Attenzione:** rilanciando `crea_zone.py` com'è adesso le correzioni alla mappa si perdono. Dopo la divisione del metallo serve un passo in più: in ogni ritaglio della texture (stesso materiale) dove una zona ha almeno il 70%, il resto passa a quella zona se è solo una sfumatura dello stesso colore. Pelle, capelli e accessori esclusi. L'abbiamo fatto con un programmino a parte: se ti serve te lo carichiamo.
- In `zone.txt` un dettaglio col `+` davanti segue il colore del suo pezzo.
- Tastiera nella finestra dei colori: frecce, F, Q, 4 salva, 3 selettore, W A S D tinta, 1 e 2 luce.
- `amici.rs` ora legge fino a 256 righe invece di 64. Il limite di 4000 caratteri resta, quindi va d'accordo con le versioni vecchie.
- Le luci della ulti del Giustiziere restano spente come le avevi messe.
## Verificato
- 106 prove superate, comprese quelle nuove: mosse a caso su colori e arena, e cambi veloci di skin (la vecchia logica sbagliava, la nuova no).
- Skin confrontate prima e dopo su modelli disegnati fuori dal gioco.
- **Non ancora visto in gioco.** Compilato qui con `x86_64-pc-windows-gnu`. I file dell'arena sono rifatti con `crea_salto_arena.py`, i testi con `crea.py`. L'installatore è provato su cartelle finte: installazione nuova, sopra una esistente e con un'altra versione di Daybreak.

## Risposta
Le correzioni di `main` sono rimaste, e ci ho lavorato sopra. La mappa delle zone è rifatta: nuove zone Bestia, Rune e Sangue, quindi qualche pezzo ha cambiato nome e il suo colore può essere da riscegliere. Il programmino per le sfumature non serve più caricarlo. Le prove passano; in gioco i nuovi colori non sono ancora stati controllati uno per uno.
