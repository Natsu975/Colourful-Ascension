//! Regole che valgono solo nelle spedizioni partite dall'arena: quante reliquie contano, e la chiusura che non vale come
//! una caccia (niente premi, niente vittoria registrata, niente schermata dei risultati).
use crate::{gioco::*, motore::dall_arena, scrivi};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};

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
/// Il gioco chiede che spedizione e' per decidere se valgono anche le ultime tre reliquie.
unsafe extern "system" fn spedizione() -> u8 {
    conta_come(dall_arena(), TUTTE.load(SeqCst), f::<unsafe extern "system" fn() -> u8>(0x1fe740)())
}
/// Fine della spedizione. Nell'arena passa sempre dalla strada della sconfitta: fa le stesse pulizie, ma non sblocca niente.
unsafe extern "system" fn chiusura(vinta: u8, persa: u8) {
    let arena = dall_arena();
    if arena {
        scrivi(&format!("[regole] arena finita, vinta {}: niente premi", vinta != 0));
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
/// Reliquie, oggetti e murk di fine spedizione.
unsafe extern "system" fn premi(vinta: u8, punti: u32) {
    if !dall_arena() {
        f::<unsafe extern "system" fn(u8, u32)>(0x1fd620)(vinta, punti)
    }
}
/// Di quale caccia mostrare i risultati: con 0 il gioco salta tutte le schermate e torna subito alla Tavola Rotonda.
unsafe extern "system" fn risultati() -> u32 {
    if dall_arena() {
        scrivi("[regole] arena: schermata dei risultati saltata");
        return 0;
    }
    f::<unsafe extern "system" fn() -> u32>(0x1fea00)()
}
pub fn installa() -> Result<(), String> {
    // prima i pezzi dentro la chiusura: a meta' si perde solo il premio dell'arena
    devia_chiamata(0xc32971, 0x1fd620, premi as *const () as usize)?;
    devia_chiamata(0xc3289f, 0xaff030, registra as *const () as usize)?;
    devia_chiamata(0xc381e4, 0xc322e0, chiusura as *const () as usize)?;
    devia_chiamata(0xc293f7, 0x1fea00, risultati as *const () as usize)?;
    devia_chiamata(0x4feaf4, 0x1fe740, spedizione as *const () as usize)
}

#[cfg(test)]
mod prove {
    #[test]
    fn tre_o_sei_reliquie() {
        let c = super::conta_come;
        assert_eq!((c(true, true, 0), c(true, false, 2)), (2, 0), "nell'arena decide il tasto");
        assert_eq!((c(false, true, 0), c(false, false, 2)), (0, 2), "fuori decide il gioco");
    }
}
