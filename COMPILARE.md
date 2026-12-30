# Compilare la mod

Serve Rust per Windows (`x86_64-pc-windows-msvc`). Per gli strumenti servono Python 3 e numpy.

## Cosa c'è

- `skin-mod/`: la mod (DLL caricata da me3, funzione iniziale `skin_init`)
- `installatore/`: l'installatore da doppio clic
- `strumenti/`: gli script che generano la schermata dei colori e le zone delle texture

## La mod

```
cd skin-mod
cargo test
cargo build --release
```

Il risultato è `target/release/skin_personalizzate.dll`.

## L'installatore

Incorpora dei file che qui non ci sono, perché derivano dal gioco o sono di altri autori. Prima di compilarlo mettili in `installatore/dati/`:

- `skin_personalizzate.dll`: compilata qui sopra
- `01_071_SkinEditor.gfx`: generata con `strumenti/crea_gfx.py` dal file `01_070_CommandList.gfx` del gioco
- `item_dlc01.msgbnd.dcx` e `menu_dlc01.msgbnd.dcx`: testi in italiano, creati con `traduzione/crea.py` (vedi `traduzione/LEGGIMI.md`)
- `pannello_reliquie.dll`: pannello delle reliquie
- `salto/`: i quattro file dell'arena, creati con `strumenti/crea_salto_arena.py` (all'inizio dello script c'è come si usa)
- `colosseo/`: i modelli dell'arena (`solo/`) e del Boss Rush (`rush/`), e i dialoghi col mercante, creati con `strumenti/crea_boss_rush.py`; poi la torre (`torre/`, e quattro file in più in `solo/`), creata con `strumenti/crea_torre.py`

`strumenti/boss_rush.txt` è già nel progetto: si rifà con `strumenti/crea_gruppi_rush.py` solo se cambiano il catalogo o i boss di Daybreak.

I testi vanno sempre ricreati: in una copia già installata possono esserci quelli vecchi. Il pannello si trova nella cartella `Italiano e reliquie`. Poi:

```
cd installatore
cargo test
cargo build --release
```

Il risultato è `target/release/colourful-ascension.exe`. `build.rs` comprime da solo le due dll (LZMS di Windows, si riaprono durante l'installazione): così lo zip della release resta sotto i 10 MB.

## Pubblicare una release

- L'etichetta è la versione scritta in `installatore/Cargo.toml` (es. `v1.11.0`): la legge l'aggiornamento automatico.
- Rinomina il programma in `Colourful Ascension.exe` e mettilo, da solo, in `Colourful.Ascension.zip`: è l'unico file da allegare.
- Chi aggiorna da una versione vecchia tiene il nome del file che ha già.

## Prima di modificare

Scarica sempre l'ultima versione con `git pull`. Gli indirizzi di memoria nel codice valgono per la versione del gioco 1.03.3: dopo un aggiornamento vanno ricontrollati.
