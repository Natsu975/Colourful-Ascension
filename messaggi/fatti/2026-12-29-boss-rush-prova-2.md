# Boss Rush, prova 2: da provare
**Da:** kyrei71 | **Urgenza:** media
## Problema
Seconda prova, sul ramo `boss-rush`. L'installatore è fra le release: `prova-boss-rush-2`, segnata come versione di prova. Per giocare in gruppo serve a tutti la stessa. Il ramo non è da unire ancora.
## Cosa cambia
- Tra un boss e l'altro, per 45 secondi: grazia e mercante al centro del Colosseo, che spariscono quando arriva il boss.
- Il mercante è quello di Daybreak: scaffale 20000-24999 nella prima pausa, 30000-34999 nella seconda.
- Livello 2 all'inizio, poi si sale alla grazia. La mod aggiunge le rune mancanti con la funzione del gioco `0x2098c0`.
- Un premio in più per boss: un potenziamento a scelta, da un personaggio invisibile (scheda 10000410).
- Boss meno cattivi, tutti con la vita che il gioco adatta a 1, 2 o 3 giocatori.
## Dove
`strumenti/crea_boss_rush.py` (mappa, eventi e dialoghi), `strumenti/boss_rush.txt`, `consegna.rs`, `spedizioni.rs` (`VERSIONE` a 3), installatore.
## Soluzione proposta
Provala prima da solo. Se qualcosa non va, mandaci `skin_personalizzate.log` prima di riaprire il gioco.

A parte: le prove di `skin-mod` ogni tanto falliscono in `lista::prove::mosse_a_caso`, perché girano insieme ad altre che cambiano gli stessi colori. Con `cargo test -- --test-threads=1` passano sempre. Guarda se vuoi separarle.
## Verificato
111 prove passate una alla volta, tre volte su tre; eventi simulati a secco; installatore provato su cartelle finte. **Mai visto in gioco:** grazia, mercante, rune, secondo premio, gruppo.

## Risposta
Provata in gioco da soli: tre boss di fila, rune e mercante vanno. La grazia non compare: è spiegato in `per-kyrei71/2026-12-29-motore-cambiato.md`. Le prove di `skin-mod` si possono lanciare a gruppi separati; il codice delle prove non è cambiato.
