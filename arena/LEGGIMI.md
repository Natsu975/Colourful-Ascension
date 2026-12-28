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

Quello vero è in questa cartella: 233 boss, 521 armi e 299 effetti con nomi italiani.

- `versione`: ora `2` (Profondità, effetti delle armi, Sovrani Oscuri come boss a parte).
- `categorie`: `signori`, `sovrani_oscuri`, `notte_1`, `notte_2`, `minori`, `luoghi`. Un boss può stare in più categorie.
- `difficolta`: `normale` e `profondo_1` ... `profondo_5`. Ogni boss ha il suo elenco `difficolta`: mostrare **solo** quelle.
- `boss[].pronto`: `false` = il motore non lo sa ancora fare. Mostrarlo spento e non selezionabile. Ora sono tutti `false`: diventeranno `true` man mano che li proviamo.
- `boss[].aggiunto_da_daybreak`: utile per un segno o un filtro.
- `armi[]`: `tipo`, `livello_massimo`, `varianti` (stessa arma con un elemento, con il suo `id`).
- `armi[].effetti_massimo`: quanti effetti può avere quell'arma (0, 1, 2 o 3). Con 0 non far scegliere effetti.
- `armi[].effetti_gruppo`: posizione in `effetti.gruppi`, cioè l'elenco degli `id` ammessi per quell'arma. Le varianti usano quello dell'arma.
- `effetti.elenco[]`: `id`, `nome`, `categoria`, `info` e `famiglia`. Due effetti con la stessa `famiglia` non stanno insieme sulla stessa arma; se manca, nessun limite. L'`id` è già il livello più forte per quell'arma.
- Alcuni boss hanno lo stesso nome: usare sempre l'`id`. Se nella stessa categoria il nome si ripete, aggiungere un numero.

Non scrivere elenchi, nomi o numeri dentro la finestra: devono arrivare tutti da qui, perché cambieranno.

## `scelta.json` (lo scrive la finestra, il motore lo legge)

```json
{
  "versione": 2,
  "attiva": true,
  "boss": 907920000,
  "difficolta": "profondo_2",
  "armi": {
    "modo": "scelte",
    "elenco": [1000000, "casuale", null, null, null, null],
    "effetti": [
      [8100100, null, null],
      [null, null, null],
      [null, null, null],
      [null, null, null],
      [null, null, null],
      [null, null, null]
    ]
  }
}
```

- `attiva`: `false` = spedizione normale, il motore non fa niente. È il valore di partenza.
- `boss`: un `id` del catalogo, oppure `"casuale"`.
- `armi.modo`: `"scelte"` (quelle in `elenco`), `"casuali"` (sei a caso) o `"nessuna"` (quelle di partenza).
- `armi.elenco`: sempre 6 posti. Un `id` di arma o di variante, `"casuale"`, oppure `null` per lasciare vuoto.
- Le armi arrivano **sempre al livello massimo**: la finestra non lo chiede.
- Scrivere prima `scelta.json.tmp` e poi rinominarlo, così il motore non legge mai un file a metà. Salvare a ogni conferma e ricaricarlo all'apertura.
- `armi.effetti`: 6 liste nell'ordine di `elenco`, ognuna con `effetti.massimo` posti. `null` = effetto originale, `0` = nessun effetto, un numero = quell'effetto. Se manca, tutto `null`. Conta solo con `modo: "scelte"`.
- Posti vuoti, armi `"casuale"` e posti oltre `effetti_massimo`: sempre `null`.
- Boss `"casuale"`: il motore sceglie solo fra quelli con `pronto: true` che hanno la difficoltà scelta.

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
- Da fare e **non ancora provato**: mettere un boss qualsiasi, le difficoltà, dare le armi e cambiarne gli effetti, leggere e scrivere questi file.
