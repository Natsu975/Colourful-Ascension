# Pannello delle reliquie

Sorgenti di `pannello_reliquie.dll` (versione 7). Gli indirizzi valgono per il gioco 1.3.3.0.

- `pannello/pannello.cpp`: aggancio al gioco, controller, disegno
- `pannello/memoria.cpp`: trova la reliquia scelta e scrive i cambi
- `pannello/regole.cpp`: reliquie legali, ordine degli effetti e ID
- `pannello/ui.cpp`: aspetto del pannello
- `pannello/finestra.cpp`, `steam_finto.cpp`, `prova_*`: prove senza il gioco
- `pannello/dati.inc`: dati creati da `dati.js` con i file di Reliquiario Daybreak (`RELIQUIARIO=<cartella Sorgente>`)

## Compilare

`bash costruisci.sh`, con `STRUMENTI` che indica una cartella con `w64devkit`, `imgui-1.93.1` e `minhook-1.3.4`.

Mancano apposta le immagini (`pannello/img/`), perché vengono dal gioco: senza, il pannello non si compila. Le ha chi si occupa delle reliquie. Per l'installatore basta la dll già pronta.
