# Dopo una spedizione in gruppo il pannello non trova più le reliquie
**Da:** Natsu975 | **Urgenza:** media
## Problema
Il gioco cambia il codice delle reliquie quando ricarica l'inventario: prima della spedizione erano `0xc080....`, al ritorno `0xc081....`. Il controllo accetta solo le prime, quindi il pannello dice "elenco delle reliquie non trovato". Le reliquie sono a posto: è solo il controllo troppo stretto. Riavviando il gioco i codici tornano `0xc080` e il pannello funziona di nuovo.
## Dove
`reliquie/pannello/memoria.cpp`, riga 22, `codiceBuono`.
## Soluzione proposta
```cpp
static bool codiceBuono(u32 c){return (c&0xFF800000)==0xC0800000;}
```
I 16 bit bassi sono il posto nella tabella del gioco, i sette in mezzo sembrano un contatore. Attenzione anche a questo: dopo una partita in gruppo restano in memoria altre 12 reliquie che non sono nell'inventario, probabilmente quelle dei compagni.
## Verificato
Letto dal gioco dopo una spedizione in tre: 211 reliquie `0xc081` nell'inventario, tutte integre, e 12 `0xc080` fuori. La stessa correzione è in `skin-mod/src/reliquia_memoria.rs`, con le prove superate. Il tuo pannello corretto non l'ho provato; che il numero cresca ancora alle spedizioni successive è un'ipotesi.
