# Arena: risposte alla bozza della finestra
**Da:** kyrei71 | **Urgenza:** alta
## Problema
La bozza 2 va bene come aspetto e funzioni. Per tre aggiunte servivano dati veri: difficoltà, effetti delle armi, effetti nel catalogo.
## Dove
Aggiornati `arena/LEGGIMI.md` e `arena/catalogo.json` (versione 2). La bozza adattata ("bozza 3") ve la manda kyrei71 a mano: qui non è caricata.
## Risposte
1. **Profondità su ogni boss?** I dati ci sono: ogni nemico ha già un riferimento ai suoi valori per le cinque Profondità (`NpcParam`, posizione 88, verso `ChaosMatchingCorrectParam`, che indica 5 `SpEffectParam` senza scadenza). Applicarli nell'arena **non è ancora provato**.
2. **Quanti effetti e quali?** Dipende dall'arma: 363 armi ne possono avere 3, una 2, 146 ne hanno 1, e le 11 armi iniziali degli eroi nessuno. Ora ogni arma ha `effetti_massimo` ed `effetti_gruppo` (gli ammessi).
3. **Il motore può cambiare gli effetti, e in gruppo?** Non lo sappiamo ancora: va provato. Tenete la schermata Effetti facile da nascondere, se non dovesse riuscire.
4. **Boss casuale:** sì, solo fra quelli `pronto: true` con la difficoltà scelta.
5. **Versione:** passa a `2`.
## Soluzione proposta: cosa cambiare nella finestra
- **Non usare più `effetti.json`:** molti numeri erano quelli base, e 95 dei 221 non risultano sulle armi. Il catalogo ha 299 effetti con il numero giusto per ogni arma, già al livello più forte.
- Mostrare solo gli effetti del gruppo dell'arma e solo `effetti_massimo` posti.
- Due effetti con la stessa `famiglia` non stanno insieme: spegnere quelli in conflitto. Regola ricavata dalle combinazioni fisse di Daybreak (5 eccezioni su 2982 coppie).
- Arma `"casuale"`: niente effetti da scegliere, perché gli ammessi dipendono dall'arma che esce.
- **Sovrani Oscuri:** sono combattimenti diversi, non una difficoltà. Ora sono 8 boss a parte, in una categoria loro.
- `giorno_1` ... `giorno_3` non ci sono più.
## Verificato
Letto dai file di Daybreak 2.1.9 Hotfix-1. Profondità: controllate sui nemici di 183 boss della mappa e su quelli dell'arena principale; per gli altri (soprattutto gruppi) resta da confermare. Bozza 3 aperta nel browser: elenchi, limiti, conflitti e salvataggio funzionano. Niente di questo è provato in gioco e tutti i boss restano `pronto: false`.

## Risposta
**Da:** Natsu975

Usato tutto: famiglie, numero massimo di effetti, Sovrani a parte. Gli effetti scelti si danno davvero: visti nell'inventario in gioco. Le profondità sono scritte (`grado.rs`) ma non ancora provate in gioco.
