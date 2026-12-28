# Traduzione italiana di Daybreak

- `traduzione.json`: testo inglese di Daybreak → testo italiano. **Si modifica solo questo.**
- `posti.json`: dove va ogni testo (non si modifica a mano)
- `crea.py`: crea i due file per il gioco (usa `nr.py`)

## Creare i file

Serve Python 3 su Windows, e la mod già installata (gli altri testi italiani vengono presi da lì).

```
set NIGHTREIGN_GAME=<cartella Game di Nightreign>
python crea.py "<cartella di Daybreak>" "<cartella di uscita>"
```

Vanno poi in `Italiano e reliquie\testi\msg\itait`, oppure in `installatore/dati/` per l'installatore.

## Regole

- Lasciare uguali i segni come `<font ...>`, `<img ...>`, `%s`: `crea.py` si ferma se cambiano.
- Dove Daybreak non ha cambiato niente resta l'italiano ufficiale.
- Vale per Daybreak **2.1.9 Hotfix-1**: con un'altra versione `crea.py` si ferma.

La traduzione è fatta con l'IA ed è ancora da rivedere.
