//! Profondita' da 1 a 5 per i nemici dell'arena. Nel Profondo della notte il gioco mette a ogni nemico, quando nasce, un
//! effetto preso da ChaosMatchingCorrectParam: qui lo mette anche nell'arena, senza toccare il grado del giocatore.
use crate::{gioco::*, scrivi, tabelle};
use std::sync::atomic::{AtomicU8, Ordering::SeqCst};

/// Colonna della tabella, da 1 a 5; 0 = normale, e allora decide il gioco.
static GRADO: AtomicU8 = AtomicU8::new(0);
pub fn metti(g: u8) {
    let g = g.min(5);
    if GRADO.swap(g, SeqCst) != g {
        scrivi(&format!("[grado] nemici: {}", if g == 0 { "come vuole il gioco".into() } else { format!("profondita' {g}") }));
    }
}
const PROFONDO: u8 = 2;
/// Il gioco chiede che spedizione e' per decidere se il nemico che nasce va rinforzato.
unsafe extern "system" fn spedizione() -> u8 {
    if GRADO.load(SeqCst) > 0 { PROFONDO } else { f::<unsafe extern "system" fn() -> u8>(0x1fe740)() }
}
/// Quale effetto: `nemico` porta alla sua riga di NpcParam, `quale` conta da 0 e ce n'e' uno solo.
unsafe extern "system" fn effetto(nemico: usize, quale: i32) -> i32 {
    let g = GRADO.load(SeqCst) as usize;
    if g == 0 {
        return f::<unsafe extern "system" fn(usize, i32) -> i32>(0xe94e80)(nemico, quale);
    }
    let scheda = leggi(nemico);
    if quale != 0 || scheda == 0 {
        return -1;
    }
    tabelle::posto_riga(tabelle::PROFONDITA, leggi(scheda + 0x330) as i32).map_or(-1, |r| leggi(r + 4 * (g - 1)) as i32)
}
pub fn installa() -> Result<(), String> {
    controlla(0xe94eb2, &[0x8b, 0x91, 0x30, 0x03, 0, 0])?;
    // prima chi risponde e poi chi chiede: a meta' non cambia niente
    devia_chiamata(0x50012c, 0xe94e80, effetto as *const () as usize)?;
    devia_chiamata(0x3d2b18, 0x1fe740, spedizione as *const () as usize)
}
