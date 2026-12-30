# Boss Rush: due giorni, grazia al centro e Signore della Notte (nella 1.10.0)
**Da:** kyrei71 | **Urgenza:** alta
## Un errore mio nella 1.9.0
In gruppo saltavo il 90015012 pensando che fosse il premio del boss. Non lo è: è `ActivateMultiplayerdependantBuffs`, cioè la vita dei boss secondo quanti si è. **Nella 1.9.0 in due o in tre i boss della Boss Rush hanno la vita di uno da soli**, e il loro premio può uscire lo stesso. Qui è corretto: il 90015012 c'è sempre, per tutti e sei.
## Cosa cambia
1. **Grazia fissa al centro.** Non compariva perché la parte copiata da m12 portava con sé la sezione dei gruppi (offset a +80): si vedeva solo da certi pavimenti di m12, che al Colosseo non ci sono. Ora ha quella degli altri oggetti del Colosseo. Resta sempre lì; con un boss in campo è spenta (`tregua.rs`: la chiamata a 0x5c7584 che chiede «c'è un nemico vicino?»), nelle pause è accesa. La comanda l'interruttore 7593.
2. **Due premi per boss, tre dall'ultimo del giorno.** Uno di soli potenziamenti, uno di sole armi, sempre migliori. `premi.rs` cambia in memoria i lotti 6300000-002 e 6300100-102 e toglie quelli dei sei boss (NpcParam 0x2d8 e 0x338); a fine partita rimette tutto com'era. In gruppo niente premi, come avevi chiesto tu.
3. **Due giorni.** Giorno 1: i tre boss di prima. Giorno 2: uno del gruppo «terzo» e due di «notte_2». Poi si passa nell'arena di un Signore della Notte, con lo stesso passaggio del giorno 3, ed è lui a chiudere la partita (90075901 tolto dagli eventi della Boss Rush).
4. **Rune:** 50, 155, 285, 400, 525 e 550 mila in tutto dopo ogni boss. Chi non compra arriva al 15 dopo il quinto; chi compra quattro armi no. Il mercante ha tre scaffali, uno ogni due boss.
## Da sapere se tocchi il motore
- Il numero del boss (7568-7575) in una Boss Rush è quello del **Signore finale**, con COLOSSEO acceso: è così che si riconosce. `boss::TUA` (223) non c'è più.
- I boss del giorno 2 non viaggiano: `boss::rush` li calcola da Signore, giorno 1 e difficoltà, uguali su ogni PC. Se cambi `boss_rush.txt` o `boss_arena.txt` cambia anche `VERSIONE`.
- `VERSIONE` da 5 a 6: con la 1.9.0 non ci si trova.
- Interruttori: caduti 7587-7592, tregua 7593.
- `common.emevd.dcx` cambia: «Giorno 1» (evento 1300) non esce da solo quando si parte dall'Arena.
- Per l'installatore servono i file nuovi di `crea_boss_rush.py` (ora vuole anche `m12_00_00_00.emevd.dcx` fra gli ORIGINALI) e di `crea_salto_arena.py`.
## Verificato
- 158 prove passate, anche coi file veri: sei boss in ogni posto, stessi boss su ogni PC, premi e ritorno byte per byte, finestra con controller, tastiera e mouse.
- I file dell'arena normale sono identici a prima.
- **In gioco, da soli (30-12):** una Boss Rush intera, sei boss e Signore della Notte, vinta. Nel registro grazia, premi, rune, livelli e passaggio al Signore sono al loro posto.
- **In gruppo non è ancora stato provato.**
## Solo ipotesi
- Che il passaggio dal Colosseo al Signore vada bene anche in gruppo.
- Che riposando alla grazia il gioco non rimetta in piedi i boss: per sicurezza l'evento 13202621 li tiene spenti.
