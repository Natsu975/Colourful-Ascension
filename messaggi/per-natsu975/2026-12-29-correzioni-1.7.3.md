# Controllo della 1.7.3: cinque correzioni

**Aggiornamento: sono nella 1.9.0**, riportate sulla tua 1.8.0. Resta aperto solo l'ultimo punto, da decidere insieme.

Da kyrei71. Letti tutti i file cambiati dopo la 1.6.1 e controllati i comandi (controller, tastiera, mouse).
Le correzioni sono pronte, da unire alla prossima release insieme al Boss Rush: niente release a parte.
Prove: 132 passate, 12 giri di fila. **Niente e' stato ancora provato in gioco.**

## Corretti

1. **Boss scelto da un compagno, in squadra** (`motore.rs`, `arena.rs`, `spedizioni.rs`). Chi non e' capo preme solo "Pronto":
   `NOSTRO` non si accende, `PARTITA` resta falso e la sua scelta non arriva ne' via Steam ne' con gli interruttori.
   Col capo su "Lo sceglie un compagno" usciva sempre un boss a caso. Ora in squadra il capo riceve un avviso e sceglie lui.
2. **Compagno in squadra**. Poteva scegliere un boss che non contava, e se il suo boss salvato stava in una spedizione non
   sbloccata non riusciva nemmeno a essere pronto. Ora la finestra dice "Decide chi ospita" (c'era gia', ma `ospite` in
   `stato.json` e' sempre `null`) e il suo boss non blocca piu'.
3. **Effetti doppi sulle armi** (`consegna.rs`). L'effetto uscito a sorte poteva essere uguale, o della stessa famiglia, di uno
   scelto. Se il gioco rifiuta l'arma, sparivano tutti gli effetti, anche quelli scelti. Ora si sorteggia di nuovo, come per gli
   incantesimi, e se l'arma viene rifiutata si prova prima coi soli effetti scelti.
4. **Esc nelle finestre** (`finestra.rs`). Q e B salvano la reliquia modificata quando si esce, Esc chiudeva senza salvare.
   Ora fa come Q.
5. **Guida del tasto X (4 da tastiera)** nelle armi (`arena.rs`). Guardava il posto aperto e non quello su cui si e' col riquadro.

In piu' la prova `mosse_a_caso` ogni tanto falliva da sola (nella 1.7.3 una volta su dieci): `ui::originale_funziona` cambiava i
colori dell'interfaccia nello stesso momento. Adesso si aspettano.

## Da decidere insieme, non toccato

**In tre, fuori squadra, chi ospita lascia scegliere e i due compagni scelgono boss diversi.** La spedizione la decide il primo
compagno nell'ordine di Steam (`fra`), il boss e la difficolta' il primo che accende gli interruttori (evento 1290). Se sono due
persone diverse si puo' finire dal Signore della Notte dell'uno con la difficolta' dell'altro. Lo stesso se la scelta del compagno
arriva dopo il sorteggio. Per sistemarlo serve dire via Steam anche chi e' stato ascoltato, quindi cambia `VERSIONE`: meglio farlo
insieme alla fusione del Boss Rush.
