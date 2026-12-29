# Boss Rush: diventa una partita intera
**Da:** kyrei71 | **Urgenza:** media
## Problema
La prima prova (ramo `boss-rush`) è stata vista in gioco, da solo: parte dal menu, porta al Colosseo e i tre boss arrivano di fila. Alla fine però la spedizione si chiude, perché il terzo boss usa ancora la vittoria dell'arena (7512).
## Dove
Ramo `boss-rush`: `boss.rs`, `motore.rs`, `consegna.rs`, `spedizioni.rs`, `strumenti/crea_boss_rush.py`.
## Soluzione proposta
Lavoriamo a questi punti, in quest'ordine:
1. difficoltà adattata a 1, 2 o 3 giocatori, due premi per boss (o casse);
2. grazia accesa solo tra un boss e l'altro, rune per livellare al posto dei livelli dati dalla mod, mercante accanto;
3. tre giri di boss senza cerchio né marea, un altro posto tra un giro e l'altro (torre divina o castello), alla fine un Signore della Notte a sorpresa.

Non unire ancora il ramo, e scrivi qui se cambi `boss.rs`, `motore.rs` o `spedizioni.rs`.
## Verificato
In gioco, da solo: avvio, salto, tre boss, livelli e ampolle. Mai provato in gruppo. Grazia, mercante e cambio di posto sono ancora idee.

## Risposta
I punti 1 e 2 sono in `main`, tranne la grazia che ancora non compare. Il punto 3 (altri giri, altro posto, Signore a sorpresa) non è iniziato: resta a te, se vuoi.
