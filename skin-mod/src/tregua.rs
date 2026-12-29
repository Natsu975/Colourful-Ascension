//! Boss Rush: la grazia al centro del Colosseo si spegne quando c'e' un boss in campo e torna a posto fra uno e l'altro. Il
//! gioco lo fa gia' per ogni grazia coi nemici vicini, ma guarda solo a cinque metri: qui la risposta la danno gli eventi.
use crate::{gioco::*, scrivi};
use std::sync::atomic::{AtomicU8, Ordering::SeqCst};

const DEL_GIOCO: u8 = 0;
const SPENTA: u8 = 1;
const ACCESA: u8 = 2;
static COME: AtomicU8 = AtomicU8::new(DEL_GIOCO);
/// `Some(true)`: si puo' usare. `None`: decide il gioco, come in ogni altra partita.
pub fn metti(tregua: Option<bool>) {
    let v = tregua.map_or(DEL_GIOCO, |si| if si { ACCESA } else { SPENTA });
    if COME.swap(v, SeqCst) != v {
        scrivi(&format!("[tregua] grazia {}", ["come vuole il gioco", "spenta: c'e' un boss", "accesa"][v as usize]));
    }
}
/// C'e' un nemico vicino a questa grazia?
unsafe extern "system" fn vicino(mondo: usize, dove: usize, raggio: f32) -> u8 {
    match COME.load(SeqCst) {
        SPENTA => 1,
        ACCESA => 0,
        _ => f::<unsafe extern "system" fn(usize, usize, f32) -> u8>(0x518730)(mondo, dove, raggio),
    }
}
pub fn installa() -> Result<(), String> {
    controlla(0x5c757a, &[0xf3, 0x0f, 0x10, 0x53, 0x40, 0x48, 0x8d, 0x54])?;
    devia_chiamata(0x5c7584, 0x518730, vicino as *const () as usize)
}

#[cfg(test)]
mod prove {
    use super::*;
    #[test]
    fn spenta_col_boss() {
        metti(Some(false));
        assert_eq!(unsafe { vicino(0, 0, 5.0) }, 1);
        metti(Some(true));
        assert_eq!(unsafe { vicino(0, 0, 5.0) }, 0);
        metti(None);
        assert_eq!(COME.load(SeqCst), DEL_GIOCO);
    }
}
