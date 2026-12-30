# Arena: formato dei file

L'arena fa scegliere boss, difficoltà, livello e armi **prima di partire**. "Avvia" fa partire la spedizione vera e porta dritti allo scontro.

Dalla 1.6 finestra e motore stanno **tutti e due nella dll** (`skin-mod/`, di Natsu975). In questa cartella restano il catalogo e la descrizione dei file.

| Pezzo | Dove |
|---|---|
| Finestra | `skin-mod/src/arena.rs`, `arena_dati.rs`, `arena_numeri.rs`, `poteri.rs` |
| Avvio dal menu e ricerca del gruppo | `skin-mod/src/spedizioni.rs` |
| Motore: boss, difficoltà, livello, armi | `skin-mod/src/motore.rs`, `boss.rs`, `grado.rs`, `consegna.rs` |
| Eventi del salto | `strumenti/crea_salto_arena.py` |
| Boss che il motore sa mettere | `strumenti/boss_arena.txt` |
| Boss Rush: eventi e mappa | `strumenti/crea_boss_rush.py` |
| Boss Rush, la torre: eventi e mappa | `strumenti/crea_torre.py` |
| Torre: tema di ogni boss | `strumenti/temi_boss.txt` |
| Torre: cosa vendono i mercanti | `skin-mod/src/mercante.rs` |
| Boss Rush: boss fra cui si sorteggia, un gruppo per posto | `strumenti/crea_gruppi_rush.py` scrive `strumenti/boss_rush.txt` |
| Boss Rush: cosa lasciano i boss | `skin-mod/src/premi.rs` |
| Boss Rush: grazia spenta con un boss in campo | `skin-mod/src/tregua.rs` |
| Niente Buio da arena e Boss Rush | `skin-mod/src/buio.rs` |

## Dove stanno

`Italiano e reliquie/arena/`, cioè `../../arena/` rispetto alla cartella della dll delle skin. Testo UTF-8 senza BOM.

## `catalogo.json` (lo mette l'installatore, la mod lo legge)

Quello vero è in questa cartella: 233 boss, 521 armi e 299 effetti con nomi italiani.

- `versione`: ora `2` (Profondità, effetti delle armi, Sovrani Oscuri come boss a parte).
- `categorie`: `signori`, `sovrani_oscuri`, `notte_1`, `notte_2`, `minori`, `luoghi`, e in fondo i giochi da cui arrivano: `ds1`, `ds2`, `ds3`, `bloodborne`, `sekiro` (di Demon's Souls non ce ne sono). Un boss può stare in più categorie; il gioco non è mai la prima.
- `difficolta`: `normale` e `profondo_1` ... `profondo_5`. Ogni boss ha il suo elenco `difficolta`: mostrare **solo** quelle.
- `boss[].pronto`: **non si usa più**. Un boss è pronto se ha una riga in `strumenti/boss_arena.txt` (215 al Colosseo, 18 nella loro arena).
- Boss nuovo nel catalogo: avvisare Natsu975, perché serve anche una riga **in fondo** a `boss_arena.txt`. L'ordine conta: è il numero che viaggia nel gruppo.
- `boss[].aggiunto_da_daybreak`: utile per un segno o un filtro.
- `armi[]`: `tipo`, `livello_massimo`, `varianti` (stessa arma con un elemento, con il suo `id`).
- `armi[].effetti_massimo`: quanti effetti può avere quell'arma (0, 1, 2 o 3). Con 0 non far scegliere effetti.
- `armi[].effetti_gruppo`: posizione in `effetti.gruppi`, cioè l'elenco degli `id` ammessi per quell'arma. Le varianti usano quello dell'arma.
- `effetti.elenco[]`: `id`, `nome`, `categoria`, `info` e `famiglia`. Due effetti con la stessa `famiglia` non stanno insieme sulla stessa arma; se manca, nessun limite. L'`id` è già il livello più forte per quell'arma.
- Alcuni boss hanno lo stesso nome: usare sempre l'`id`. Se nella stessa categoria il nome si ripete, aggiungere un numero.

Non scrivere elenchi, nomi o numeri dentro la finestra: devono arrivare tutti da qui, perché cambieranno.

## `scelta.json` (scritto e letto dalla mod)

```json
{
  "versione": 2,
  "attiva": true,
  "boss": 907920000,
  "difficolta": "profondo_2",
  "livello": 15,
  "armi": {
    "modo": "scelte",
    "confermate": true,
    "elenco": [1000000, "casuale", null, null, null, null],
    "effetti": [
      [8100100, null, null],
      [null, null, null],
      [null, null, null],
      [null, null, null],
      [null, null, null],
      [null, null, null]
    ],
    "abilita": [null, null, null, null, null, null],
    "incantesimi": [
      [null, null], [null, null], [null, null],
      [null, null], [null, null], [null, null]
    ]
  }
}
```

- `boss_rush.ultimo`: il giorno 1. `null` = tre boss a sorte a ogni partenza, `"tua"` = quelli in `boss_rush.tua` (tre posti, `id` o `null` a caso). Un numero, scritto dalla 1.8.0 per una serie pronta, vale come `null`.
- `attiva`: `false` = spedizione normale, il motore non fa niente. È il valore di partenza.
- `boss`: un `id` del catalogo, `"casuale"` oppure `"compagno"` (lo sceglie un altro del gruppo).
- `livello`: livello del proprio personaggio, da 1 a 15. Se manca, 15.
- `armi.modo`: `"scelte"` (quelle in `elenco`), `"casuali"` (sei a caso) o `"nessuna"` (quelle di partenza).
- `armi.elenco`: sempre 6 posti. Un `id` di arma o di variante, `"casuale"`, oppure `null` per lasciare vuoto.
- `armi.confermate`: `true` se il giocatore ha scelto davvero le armi, anche quelle di partenza. Senza, "Avvia" non parte. Se manca, vale `true` tranne con `"nessuna"`.
- `armi.abilita`: sei posti, numero di `SwordArtsParam`. `null` = la dà il gioco.
- `armi.incantesimi`: sei coppie, numeri di `MagicParam`. `null` = li dà il gioco.
- `livello`, `confermate`, `abilita` e `incantesimi` sono facoltativi: `versione` resta `2`.
- Le armi arrivano **sempre al livello massimo**: la finestra non lo chiede.
- Scrivere prima `scelta.json.tmp` e poi rinominarlo, così il motore non legge mai un file a metà. Salvare a ogni conferma e ricaricarlo all'apertura.
- `armi.effetti`: 6 liste nell'ordine di `elenco`, ognuna con `effetti.massimo` posti. `null` = effetto originale, `0` = nessun effetto, un numero = quell'effetto. Se manca, tutto `null`. Conta solo con `modo: "scelte"`.
- Posti vuoti, armi `"casuale"` e posti oltre `effetti_massimo`: sempre `null`.
- Boss `"casuale"`: il motore sceglie solo fra quelli di `boss_arena.txt` che hanno la difficoltà scelta.

## `stato.json` (scritto e letto dalla mod)

```json
{ "versione": 1, "fase": "pronta", "messaggio": "", "ospite": null }
```

- `fase`: `spenta`, `pronta`, `in_viaggio`, `dal_boss`, `errore`.
- `messaggio`: testo italiano da mostrare così com'è, se non è vuoto.
- `ospite`: `false` = boss e difficoltà li decide chi ospita. `null` = non si sa. Per ora è sempre `null`.
- Se il file non c'è, il motore non è installato: la finestra si apre lo stesso e scrive "Motore dell'arena non installato".

## In gruppo

- **Boss e difficoltà:** vale la scelta di chi ospita. Chi mette "Lo sceglie un compagno" segue gli altri.
- **Armi e livello:** ognuno sceglie i suoi sul suo PC.
- Tutti partono dal menu Arena, con la stessa versione della mod e di Daybreak e la stessa password di gruppo.

## Stato

Secondo le prove di Natsu975 (29/12/2026):

- **Provato in gioco, da soli:** arrivo al Colosseo, boss scelto, livello, armi con effetti e incantesimi, sconfitta e ritorno; Gladius nella sua arena.
- **Non ancora provato in gioco:** il gruppo, la vittoria, le profondità, le abilità scelte a mano, gli altri 17 boss del giorno 3.
- **Limite:** al Colosseo compare un mostro solo, anche per i boss doppi o con una seconda fase fatta da un altro mostro.
