//! Regole che valgono solo nelle spedizioni partite dall'arena: quante reliquie contano, e la chiusura che non vale come
//! una caccia (niente vittoria registrata, niente sblocchi). Con un boss solo niente premi e niente schermate; dopo la Boss Rush
//! invece le ricompense vere, le reliquie, e poi la schermata dei punti del Profondo coi numeri e i simboli della Penombra. Quelli
//! veri del Profondo non si toccano, e al server non si manda niente: la schermata non aspetta la rete e non le chiede i punti.
use crate::{gioco::*, motore::dall_arena, penombra, scrivi};
use std::sync::{atomic::{AtomicBool, Ordering::SeqCst}, Mutex};

const PROFONDO: u8 = 2;
static TUTTE: AtomicBool = AtomicBool::new(false);
/// Tutte e sei le reliquie, come nella Profondita', o solo le prime tre.
pub fn reliquie(tutte: bool) {
    TUTTE.store(tutte, SeqCst);
}
fn conta_come(arena: bool, tutte: bool, davvero: u8) -> u8 {
    match (arena, tutte) {
        (false, _) => davvero,
        (true, true) => PROFONDO,
        (true, false) => 0,
    }
}
/// Il gioco chiede che spedizione e' per decidere se valgono anche le ultime tre reliquie. Lo fa quando crea ogni
/// personaggio, e se cambiano le reliquie addosso: poi il conto resta quello.
unsafe extern "system" fn spedizione() -> u8 {
    let (arena, tutte, davvero) = (dall_arena(), TUTTE.load(SeqCst), f::<unsafe extern "system" fn() -> u8>(0x1fe740)());
    let r = conta_come(arena, tutte, davvero);
    CONTATE_SEI.store(r == PROFONDO, SeqCst);
    scrivi(&format!("[regole] conto delle reliquie: {} (arena {arena}, sei {tutte}, spedizione {davvero})", if r == PROFONDO { 6 } else { 3 }));
    r
}
/// L'ultimo conto le ha date buone tutte e sei.
static CONTATE_SEI: AtomicBool = AtomicBool::new(false);
/// Nel personaggio: chi tiene gli effetti delle reliquie, e come lo si riconosce.
const RELIQUIE: usize = 0x650;
const TABELLA: usize = 0x2c1ab28;
/// Quello che fa il gioco quando si cambia una reliquia: conta di nuovo quali valgono, toglie gli effetti e li rimette.
const RICONTA: usize = 0x4ff1b0;
/// Tre o sei, adesso che si sa: da chiamare davanti al boss, dove chiama il gioco. In gruppo il conto fatto alla partenza puo'
/// essere sbagliato: chi preme solo "Pronto" riceve la sua scelta a spedizione cominciata. Con tre, e tre gia' contate, non
/// si tocca niente. Vero se si e' ricontato.
pub unsafe fn riconta(corpo: usize, tutte: bool) -> bool {
    reliquie(tutte);
    if !tutte && !CONTATE_SEI.load(SeqCst) {
        return false;
    }
    let o = leggi(corpo + RELIQUIE);
    if o == 0 || leggi(o) != rva(TABELLA) {
        scrivi("[regole] reliquie del personaggio non trovate: resta il conto di prima");
        return false;
    }
    f::<unsafe extern "system" fn(usize)>(RICONTA)(o);
    true
}
/// Com'e' finita la Boss Rush: vinta o no e boss caduti. Resta qui finche' non se ne danno i premi.
static FINE: Mutex<Option<(bool, usize)>> = Mutex::new(None);
/// Fine della spedizione. Nell'arena passa sempre dalla strada della sconfitta: fa le stesse pulizie, ma non sblocca niente.
/// Ci si arriva da due punti: quando cadono tutti, e quando gli eventi della mappa la dichiarano finita.
unsafe extern "system" fn chiusura(vinta: u8, persa: u8) {
    let arena = dall_arena();
    if arena {
        let caduti = penombra::caduti();
        scrivi(&format!("[regole] arena finita, vinta {}, boss caduti {caduti:?}", vinta != 0));
        if let Some(n) = caduti {
            *FINE.lock().unwrap() = Some((vinta != 0, n));
            penombra::finita(vinta != 0);
        }
    }
    let (vinta, persa) = if arena { (0, 1) } else { (vinta, persa) };
    f::<unsafe extern "system" fn(u8, u8)>(0xc322e0)(vinta, persa)
}
/// Conteggio di vittorie e sconfitte.
unsafe extern "system" fn registra(chi: usize, vinta: u8, boss: u8) {
    if !dall_arena() {
        f::<unsafe extern "system" fn(usize, u8, u8)>(0xaff030)(chi, vinta, boss)
    }
}
/// Gestore della partita, e dove tiene la spedizione in corso e le schede di quelle finite.
const PARTITA: usize = 0x3c078d0;
const SCHEDE: usize = 0x40;
const CACCIA: usize = 0x368;
/// Nella scheda: fin dove si e' arrivati (0-1 primo giorno, 2-3 secondo, 4 il Signore) e se e' caduto. Il gioco ci decide i premi.
const ARRIVATI: usize = 0x28;
const VINTA: usize = 0x2c;
fn fin_dove(caduti: usize) -> u8 {
    [1, 3].get(caduti / 3).copied().unwrap_or(4)
}
/// Segna nella scheda com'e' andata davvero: la chiusura l'ha compilata come una sconfitta qualsiasi.
unsafe fn segna(vinta: bool, caduti: usize) -> bool {
    let g = leggi(rva(PARTITA));
    let (schede, caccia) = (leggi(g + SCHEDE), leggi(g + CACCIA) as u32);
    if g == 0 || schede == 0 || caccia == 0 {
        return false;
    }
    let scheda = f::<unsafe extern "system" fn(usize, u32) -> usize>(0x211c70)(schede, caccia);
    if scheda == 0 {
        return false;
    }
    *((scheda + ARRIVATI) as *mut u8) = fin_dove(caduti);
    *((scheda + VINTA) as *mut u8) = vinta as u8;
    true
}
/// Reliquie, oggetti e murk di fine spedizione.
unsafe extern "system" fn premi(vinta: u8, punti: u32) {
    let originale = f::<unsafe extern "system" fn(u8, u32)>(0x1fd620);
    if !dall_arena() {
        return originale(vinta, punti);
    }
    let Some((vinta, caduti)) = FINE.lock().unwrap().take() else { return };
    let segnata = segna(vinta, caduti);
    scrivi(&format!("[regole] Boss Rush: ricompense, vinta {vinta}, boss caduti {caduti}, scheda {segnata}"));
    if segnata {
        originale(0, 0)
    }
}
/// Di quale caccia mostrare i risultati: con 0 il gioco salta tutte le schermate e torna subito alla Tavola Rotonda.
unsafe extern "system" fn risultati() -> u32 {
    if dall_arena() {
        if penombra::caduti().is_some() {
            // usciti a meta' senza una chiusura: conta come una sconfitta, ma senza niente da mostrare
            penombra::finita(false);
            return 0;
        }
        let esito = penombra::esito();
        scrivi(&format!("[regole] arena: schermate di fine partita {}", if esito.is_some() { "mostrate" } else { "saltate" }));
        if esito.is_none() {
            return 0;
        }
    }
    f::<unsafe extern "system" fn() -> u32>(0x1fea00)()
}

/// Punti da mostrare nella schermata del Profondo, prima e dopo. Senza, la schermata e' quella vera.
static MOSTRA: Mutex<Option<(u32, u32)>> = Mutex::new(None);
fn mostra() -> Option<(u32, u32)> {
    *MOSTRA.lock().unwrap()
}
fn metti_emblemi() {
    if let Some((_, dopo)) = mostra() {
        std::thread::spawn(move || penombra::metti_emblemi(dopo));
    }
}
/// Dopo le reliquie il gioco chiede che spedizione era: se era il Profondo mostra anche i punti.
unsafe extern "system" fn coi_punti() -> u8 {
    let esito = penombra::esito().filter(|_| dall_arena());
    *MOSTRA.lock().unwrap() = esito;
    metti_emblemi();
    if esito.is_some() { PROFONDO } else { f::<unsafe extern "system" fn() -> u8>(0x1fe740)() }
}
/// Nasce la schermata dei punti: `prima` e' da dove parte il conto.
unsafe extern "system" fn nasce(schermata: usize, dove: usize, prima: u32) -> usize {
    metti_emblemi();
    f::<unsafe extern "system" fn(usize, usize, u32) -> usize>(0xa66f40)(schermata, dove, mostra().map_or(prima, |p| p.0))
}
/// Se si gioca in rete: senza, la schermata si chiuderebbe subito. Coi nostri punti va sempre avanti.
unsafe extern "system" fn in_rete() -> u8 {
    if mostra().is_some() { 1 } else { f::<unsafe extern "system" fn() -> u8>(0x6aeae0)() }
}
/// Se bisogna aspettare i punti dal server, e se non sono arrivati: ai nostri non serve.
unsafe extern "system" fn da_aspettare(rete: usize) -> u8 {
    if mostra().is_some() { 0 } else { f::<unsafe extern "system" fn(usize) -> u8>(0xb67050)(rete) }
}
unsafe extern "system" fn non_arrivati(rete: usize) -> u8 {
    if mostra().is_some() { 0 } else { f::<unsafe extern "system" fn(usize) -> u8>(0xb66f30)(rete) }
}
/// Dove arriva il conto.
unsafe extern "system" fn arrivo(rete: usize) -> u32 {
    mostra().map_or_else(|| f::<unsafe extern "system" fn(usize) -> u32>(0xb66db0)(rete), |p| p.1)
}
pub fn installa() -> Result<(), String> {
    controlla(RICONTA, &[0x40, 0x53, 0x48, 0x83, 0xec, 0x20, 0x48, 0x8b])?;
    // prima i pezzi dentro la chiusura: a meta' si perde solo il premio dell'arena
    devia_chiamata(0xc32971, 0x1fd620, premi as *const () as usize)?;
    devia_chiamata(0xc3289f, 0xaff030, registra as *const () as usize)?;
    devia_chiamata(0xc381e4, 0xc322e0, chiusura as *const () as usize)?;
    devia_chiamata(0x58f9ae, 0xc322e0, chiusura as *const () as usize)?;
    // la schermata dei punti prima di chi la fa vedere: a meta' resta solo senza
    devia_chiamata(0xa67e1d, 0xa66f40, nasce as *const () as usize)?;
    devia_chiamata(0xa6806b, 0x6aeae0, in_rete as *const () as usize)?;
    devia_chiamata(0xa680b6, 0xb67050, da_aspettare as *const () as usize)?;
    devia_chiamata(0xa67cb7, 0xb67050, da_aspettare as *const () as usize)?;
    devia_chiamata(0xa67c17, 0xb66f30, non_arrivati as *const () as usize)?;
    devia_chiamata(0xa69837, 0xb66db0, arrivo as *const () as usize)?;
    devia_chiamata(0xc29938, 0x1fe740, coi_punti as *const () as usize)?;
    devia_chiamata(0xc293f7, 0x1fea00, risultati as *const () as usize)?;
    devia_chiamata(0x4feaf4, 0x1fe740, spedizione as *const () as usize)
}

#[cfg(test)]
mod prove {
    #[test]
    fn premi_come_nel_gioco() {
        assert_eq!([0, 2, 3, 5, 6, 8, 9].map(super::fin_dove), [1, 1, 3, 3, 4, 4, 4]);
    }
    #[test]
    fn tre_o_sei_reliquie() {
        let c = super::conta_come;
        assert_eq!((c(true, true, 0), c(true, false, 2)), (2, 0), "nell'arena decide il tasto");
        assert_eq!((c(false, true, 0), c(false, false, 2)), (0, 2), "fuori decide il gioco");
    }
}
