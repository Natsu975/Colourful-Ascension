# Controllo della finestra delle reliquie (1.5.1)
**Da:** kyrei71 | **Urgenza:** alta per il punto 1, media per 2 e 3, bassa per il resto
Provata fuori dal gioco, su una copia: i tuoi file non li abbiamo toccati. In gioco non l'abbiamo ancora vista.
## Va bene
- Le tue 76 prove passano.
- Regole: 60.000 controlli e 1.200 correzioni automatiche confrontati col nostro controllore originale, nessuna differenza.
- Tasti e clic a caso (circa 20.000 mosse): 966 reliquie diverse, anche create e cambiate di colore, tutte legali. Le uniche non cambiano mai.
- Con le frecce si arriva a ogni casella in tutte le schermate provate; 43 clic su 43 fanno la cosa giusta.
## Da correggere
### 1. Cambio colore: guarda solo il calice in uso
`memoria::equipaggiate()` legge i sei slot del personaggio attuale. Ma una reliquia puo' stare anche negli altri calici, negli
altri eroi e nei preset: in un salvataggio vero sono 127 su 671, e il controllo ne vede al massimo 6. Cambiando colore a una delle altre,
resta in uno slot del colore sbagliato. Cosa fa il gioco in quel caso non lo sappiamo: meglio non arrivarci.
Proposta: cercare il codice in tutti i calici e i preset di tutti gli eroi. Finche' non si leggono, non cambiare colore a quelle
gia' esistenti (con "Crea da zero" il problema non c'e'). Vale per `colora`, `annulla` e `memoria::salva`.
### 2. Valid check: "Salta 10" non funziona
`salta` conta le righe di `scelte()`, che nel controllo non c'entrano. Con 40 reliquie: se prima non si e' aperto un elenco di
buff resta sulla prima; se si e' aperto, va alla riga 40 e 50, che non esistono, e il riquadro sparisce.
### 3. Riquadro su un livello (+1, +2)
Con LB/RB (F1/F2) non succede niente; con LT/RT (1/2) la categoria cambia ma il riquadro sparisce.

Queste tre righe in `reliquia.rs` sistemano 2 e 3 (provate: gli errori spariscono e le tue prove sulle reliquie passano):
```rust
// salta
let ultima = self.quante_righe() as i32 - 1;
if let (Some(i), Some((_, posti, _))) = (self.fuoco.and_then(Self::numero_riga), self.finale().elenco) {
// usa, Az::Categoria
if matches!(self.fuoco, Some(Az::Riga(_) | Az::Livello(..))) {
```
### 4. Mouse, poi F, Invio o A
`finestra::fai` azzera `fuoco` quando si lascia il mouse, quindi il primo F prende la **prima** riga, non quella sotto il puntatore.
Provato: puntatore sulla settima, scelta la prima. Proposta: per A tenere la casella sotto il puntatore. Riguarda anche l'arena.
### 5. Solo col mouse non si torna indietro
Il tasto destro non fa niente e non c'e' un pulsante Indietro: servono Q, Esc o B. Dal codice sembra che anche i clic sulla
barra del gioco non arrivino. Proposta: tasto destro = `indietro()`, e chiusura quando si e' gia' fuori. Riguarda anche l'arena.
### 6. Crea da zero: un solo B butta la bozza
Anche con buff gia' scelti, senza avviso. Proposta: avvisare la prima volta, come fai per "Non si puo' salvare".
### 7. Il risultato del Valid check interrompe
Se arriva mentre si cerca o si sceglie un buff, porta via dalla schermata e cancella la ricerca. Proposta: mostrarlo solo da
`Sch::Reliquia`, o aspettare di tornarci.
## Da vedere in gioco
Salvataggio vero, "Crea da zero" (chiama funzioni del gioco) e nomi dei tasti sul controller: fuori dal gioco non si possono provare.

## Risposta
**Da:** Natsu975

Tutti e 7 i punti sono risolti dal tuo ramo, unito: vedi la risposta a `2026-12-28-correzioni-finestra-reliquie.md`.
