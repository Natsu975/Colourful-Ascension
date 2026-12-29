//! Partendo per l'arena non si guarda il volo sulle aquile. E' un passo della partenza (CSQuickMatchingCtrl, StartCutscene):
//! qui si fa tutto quello che fa lui tranne avviare il filmato, come il gioco quando i filmati non ci sono.
//! In gruppo, durante il filmato, si finisce di collegarsi: si aspetta lo stesso, se no il gioco annulla la partenza.
//! Il filmato della porta del giorno 3 lo tolgono gli eventi: strumenti/crea_salto_arena.py.
use crate::{gioco::*, motore, scrivi};
use std::{
    sync::Mutex,
    time::{Duration, Instant},
};

/// Tabella dei passi della partenza e il posto di quello che avvia il filmato.
const PASSO: usize = 0x39ae9d0 + 16 * 19;
const VERO: usize = 0xb5c740;
const RETE: usize = 0x3c21ec8;
const MENU: usize = 0x3c14a70;
/// Quando il collegamento non si puo' dire finito, si aspetta almeno e al massimo cosi': di piu' durava il filmato.
const ALMENO: f32 = 5.0;
const MASSIMO: f32 = 25.0;

/// Da quando si aspetta, e l'ultimo giro.
static ATTESA: Mutex<Option<(Instant, Instant)>> = Mutex::new(None);

/// Cosa si sa del collegamento: in quanti si cerca, in quanti si e', quanti ne vede la rete e a che punto e'
/// (CSInitSyncStep: 0 fermo, 1 chi ospita, 10 finito; in mezzo sta ancora lavorando).
#[derive(Clone, Copy)]
struct Rete {
    posti: usize,
    siamo: usize,
    visti: usize,
    passo: usize,
}
fn si_va(r: Rete, avviso: bool, secondi: f32) -> bool {
    if secondi >= MASSIMO {
        return true;
    }
    if avviso {
        return false;
    }
    r.posti <= 1 || r.visti == r.siamo && (r.passo == 10 || r.passo < 2 && secondi >= ALMENO)
}
/// `c`: il controllo della partenza, con +0xa8 la ricerca e +0x115 "filmato chiesto".
unsafe extern "system" fn aquile(c: usize, tempo: usize) {
    let ricerca = leggi(c + 0xa8);
    if !motore::verso_l_arena() || ricerca == 0 {
        return f::<unsafe extern "system" fn(usize, usize)>(VERO)(c, tempo);
    }
    let chiedi = |posto: usize| f::<unsafe extern "system" fn(usize) -> u32>(leggi(leggi(ricerca) + posto).wrapping_sub(rva(0)))(ricerca) as usize & 0xff;
    let rete = leggi(rva(RETE));
    let r = Rete {
        posti: chiedi(0x50),
        siamo: chiedi(0x30),
        visti: leggi(rete + 0x80).saturating_sub(leggi(rete + 0x78)) / 240,
        passo: leggi(leggi(rete + 0x1b8) + 0x40) & 0xffff_ffff,
    };
    let ora = Instant::now();
    let mut attesa = ATTESA.lock().unwrap();
    let da = match *attesa {
        Some((da, visto)) if ora.duration_since(visto) < Duration::from_secs(2) => da,
        _ => {
            // da soli il gioco chiude qui la finestra della partenza
            let menu = leggi(rva(MENU));
            if r.posti == 1 && menu != 0 {
                for quale in [0x2710, 0x2711] {
                    f::<unsafe extern "system" fn(usize, u32)>(0x8b4c00)(menu + 0xebd0, quale);
                }
            }
            ora
        }
    };
    *attesa = Some((da, ora));
    // il menu che si muove da solo: il gioco lo ferma mentre va il filmato
    let avviso = f::<unsafe extern "system" fn() -> u8>(0x776f80)() != 0;
    if avviso {
        f::<unsafe extern "system" fn()>(if r.posti == 1 { 0x777110 } else { 0x776f40 })();
    }
    let secondi = ora.duration_since(da).as_secs_f32();
    if si_va(r, avviso, secondi) {
        *attesa = None;
        scrivi(&format!("[filmati] niente aquile: si parte dopo {secondi:.1} s, {} su {} collegati, passo {}", r.visti, r.siamo, r.passo));
        *((c + 0x115) as *mut u8) = 1;
        f::<unsafe extern "system" fn(u8)>(0x6af640)(0);
        f::<unsafe extern "system" fn(usize)>(0xb5d780)(c);
    }
}
pub fn installa() -> Result<(), String> {
    let dove = rva(PASSO);
    if leggi(dove) != rva(VERO) {
        return Err("passo del filmato diverso dal previsto".into());
    }
    for (r, attesi) in [
        (0x8b4c00, [0x89, 0x54, 0x24, 0x10, 0x48, 0x83, 0xec, 0x38]),
        (0x776f80, [0x48, 0x8b, 0x0d, 0x51, 0xda, 0x49, 0x03, 0x48]),
        (0x776f40, [0x48, 0x8b, 0x0d, 0x91, 0xda, 0x49, 0x03, 0x48]),
        (0x777110, [0x48, 0x8b, 0x05, 0xc1, 0xd8, 0x49, 0x03, 0x48]),
        (0x6af640, [0x40, 0x53, 0x48, 0x83, 0xec, 0x60, 0x0f, 0xb6]),
        (0xb5d780, [0x40, 0x53, 0x48, 0x83, 0xec, 0x60, 0x48, 0x8b]),
    ] {
        controlla(r, &attesi)?;
    }
    scrivi_memoria(dove, &(aquile as *const () as usize).to_le_bytes())
}

#[cfg(test)]
mod prove {
    use super::*;
    /// Da soli subito; in gruppo quando sono tutti collegati, e comunque mai oltre la durata del filmato.
    #[test]
    fn si_aspettano_i_compagni() {
        let r = |posti, siamo, visti, passo| Rete { posti, siamo, visti, passo };
        assert!(si_va(r(1, 1, 0, 0), false, 0.0) && !si_va(r(1, 1, 0, 0), true, 0.5) && si_va(r(1, 1, 0, 0), true, MASSIMO));
        for posti in [2, 3] {
            // chi entra: finche' lavora si aspetta, finito si va
            assert!((2..10).all(|p| !si_va(r(posti, 2, 2, p), false, 20.0)) && si_va(r(posti, 2, 2, 10), false, 0.1));
            // chi ospita: subito pronto, ma si lascia un po' di tempo agli altri
            assert_eq!([0.0, 4.9, 5.0].map(|t| si_va(r(posti, 2, 2, 1), false, t)), [false, false, true]);
            // manca ancora qualcuno
            assert!(!si_va(r(posti, 2, 1, 10), false, 20.0) && si_va(r(posti, 2, 1, 3), false, MASSIMO));
        }
    }
}
