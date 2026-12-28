# Arena: accordo tra finestra e motore

L'arena fa scegliere boss, difficoltà e armi **prima di partire**. Si parte in spedizione tutti insieme e il gruppo viene portato dritto dal boss.

| Pezzo | Chi | Cosa fa |
|---|---|---|
| Finestra | Natsu975 (`skin-mod/`) | mostra gli elenchi, fa scegliere, scrive `scelta.json`, mostra `stato.json` |
| Motore | kyrei71 (`arena/`) | legge `scelta.json`, porta il gruppo, mette il boss, dà le armi, scrive `stato.json` |

I due pezzi si parlano **solo con i file qui sotto**: nessuno dei due chiama il codice dell'altro, così si possono provare separatamente.

## Dove stanno

`Italiano e reliquie/arena/`, cioè `../../arena/` rispetto alla cartella della dll delle skin. Testo UTF-8 senza BOM.

## `catalogo.json` (lo scrive il motore, la finestra lo legge)

Quello vero è in questa cartella: 225 boss e 521 armi con nomi italiani.

- `categorie`: `signori`, `notte_1`, `notte_2`, `minori`, `luoghi`. Un boss può stare in più categorie.
- `difficolta`: tutti i nomi da mostrare. Ogni boss ha il suo elenco `difficolta`: mostrare **solo** quelle.
- `boss[].pronto`: `false` = il motore non lo sa ancora fare. Mostrarlo spento e non selezionabile. Ora sono tutti `false`: diventeranno `true` man mano che li proviamo.
- `boss[].aggiunto_da_daybreak`: utile per un segno o un filtro.
- `armi[]`: `tipo`, `livello_massimo`, `varianti` (stessa arma con un elemento, con il suo `id`).
- Alcuni boss hanno lo stesso nome: usare sempre l'`id`. Se nella stessa categoria il nome si ripete, aggiungere un numero.

Non scrivere elenchi, nomi o numeri dentro la finestra: devono arrivare tutti da qui, perché cambieranno.

## `scelta.json` (lo scrive la finestra, il motore lo legge)

```json
{
  "versione": 1,
  "attiva": true,
  "boss": 907920000,
  "difficolta": "giorno_2",
  "armi": {
    "modo": "scelte",
    "elenco": [1000000, 1000500, null, null, null, null]
  }
}
```

- `attiva`: `false` = spedizione normale, il motore non fa niente. È il valore di partenza.
- `boss`: un `id` del catalogo, oppure `"casuale"`.
- `armi.modo`: `"scelte"` (quelle in `elenco`), `"casuali"` (sei a caso) o `"nessuna"` (quelle di partenza).
- `armi.elenco`: sempre 6 posti. Un `id` di arma o di variante, `"casuale"`, oppure `null` per lasciare vuoto.
- Le armi arrivano **sempre al livello massimo**: la finestra non lo chiede.
- Scrivere prima `scelta.json.tmp` e poi rinominarlo, così il motore non legge mai un file a metà. Salvare a ogni conferma e ricaricarlo all'apertura.

## `stato.json` (lo scrive il motore, la finestra lo legge)

```json
{ "versione": 1, "fase": "pronta", "messaggio": "", "ospite": true }
```

- `fase`: `spenta`, `pronta`, `in_viaggio`, `dal_boss`, `errore`.
- `messaggio`: testo italiano da mostrare così com'è, se non è vuoto.
- `ospite`: `false` = boss e difficoltà li decide chi ospita. `null` = non si sa ancora.
- Se il file non c'è, il motore non è installato: la finestra si apre lo stesso e scrive "Motore dell'arena non installato".

## In gruppo

- **Boss e difficoltà:** vale la scelta di chi ospita.
- **Armi:** ognuno sceglie le sue sul suo PC.
- Tutti devono avere la stessa versione di finestra, motore e Daybreak.

## Stato

- Fatto e provato in gioco: il salto di tutto il gruppo dal Signore della Notte scelto per la spedizione.
- Da fare e **non ancora provato**: mettere un boss qualsiasi, le difficoltà, dare le armi, leggere e scrivere questi file.
