# 1.17.0: mod menu con F9, statua, muro, un invasore per salita, ampolle
**Da:** kyrei71 | **Urgenza:** media
## Problema
Dalla prova della 1.16.0: la statua del piano 2 era girata di lato, due invasori insieme alla prima salita e poi nessuno, ampolle oltre il massimo di una partita normale. F9 a te non funzionava.
## Dove
- `trucchi.rs` (nuovo, al posto di `straforte.rs`): F9 apre il mod menu, cinque pagine, in ogni spedizione e anche in gruppo (scelta di kyrei71). Funzioni e indirizzi da "Nightreign Tool" di Recycle, licenza MIT in `LICENZE-DI-ALTRI.md`, riscritti in Rust. Niente viene salvato. Fuori: meteo, sblocchi, reliquie, valute.
- Volo e no clip: gli interruttori della fisica valgono un fotogramma, quindi si mettono subito dopo che il gioco li azzera (chiamata a 0x469d45). Per spostare un personaggio serve anche 0x463700, che sposta il suo corpo fisico. La levetta si legge dal gioco (0x27eb8e0), così va anche coi controller letti da Steam.
- `finestra.rs`, `lista.rs`: una finestra ora si può aprire anche durante la partita (`pronta`, `prepara_finestra`), e può chiudersi da sola (`esce`) senza che il gioco riceva Q, Esc o B.
- `crea_torre.py`: la chiesa del piano 2 guarda verso chi arriva dalle scale, e dietro il corridoio finisce con un muro.
- `invasori.rs`: sempre un invasore a salita, tre a partita, tutti diversi.
- `consegna.rs`: da 3 ampolle a 7, con gli altari o senza, mai di più.
- `spedizioni.rs`: `VERSIONE` 14. Chi ha la 1.16 non si incontra con chi ha questa.
## Soluzione proposta
Due cose da dirci:
- Le righe `[F9]` del tuo `skin_personalizzate.log`, e se eri in gruppo.
- La macchia rossa a terra: che piano era, che aspetto aveva l'arena e quale boss era appena caduto. Non l'ho riconosciuta.
## Verificato
Prove automatiche passate; statua e muro controllati sulla pianta. **Nel gioco non è stato provato niente**, e volo, no clip e la finestra aperta in partita sono le parti più incerte: se non vanno, nel registro ci sono le righe `[F9]`.
