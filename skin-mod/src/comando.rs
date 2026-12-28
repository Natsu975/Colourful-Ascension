//! Con che cosa si sta giocando: tastiera e mouse oppure controller. Vale l'ultimo usato, come nei menu del gioco.
use crate::vesti::TASTIERA;
use std::sync::atomic::{AtomicU32, Ordering::SeqCst};
use windows::{
    core::{s, w},
    Win32::{
        System::LibraryLoader::{GetProcAddress, LoadLibraryW},
        UI::Input::KeyboardAndMouse::GetAsyncKeyState,
    },
};

/// Quanto si e' mosso il mouse vero, letto dal gioco. Il puntatore non va bene: il gioco lo sposta da solo.
pub static MOUSE: AtomicU32 = AtomicU32::new(0);

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct Pad {
    pacchetto: u32,
    tasti: u16,
    grilletti: [u8; 2],
    leve: [i16; 4],
}
type LeggiPad = unsafe extern "system" fn(u32, *mut Pad) -> u32;
/// Un tasto, un grilletto o una leva mossi davvero: le leve ferme tremano sempre un po'.
fn usato(p: &Pad) -> bool {
    p.tasti != 0 || p.grilletti.iter().any(|g| *g > 60) || p.leve.iter().any(|l| l.unsigned_abs() > 14000)
}
pub struct Comando {
    leggi: Option<LeggiPad>,
    salta: [u64; 4],
    giro: u32,
}
impl Comando {
    pub fn nuovo() -> Self {
        // xinput1_4 e' deviata dal pannello, che a pannello aperto la azzera: questa e' una copia a parte
        let leggi = unsafe { LoadLibraryW(w!("xinput9_1_0.dll")).ok().and_then(|m| GetProcAddress(m, s!("XInputGetState"))).map(|f| std::mem::transmute(f)) };
        Comando { leggi, salta: [0; 4], giro: 0 }
    }
    fn controller(&mut self, ora: u64) -> bool {
        let Some(leggi) = self.leggi else { return false };
        let mut si = false;
        for i in 0..4 {
            // chiedere di un controller che non c'e' e' lento: solo ogni tanto
            if ora >= self.salta[i] {
                let mut p = Pad::default();
                if unsafe { leggi(i as u32, &mut p) } == 0 {
                    si |= usato(&p);
                } else {
                    self.salta[i] = ora + 2000;
                }
            }
        }
        si
    }
    fn tastiera_o_mouse(&self) -> bool {
        if MOUSE.swap(0, SeqCst) > 4 {
            return true;
        }
        // 0x07 e 0xc3-0xda sono i tasti finti con cui Windows racconta il controller
        (1..0xff).filter(|t| *t != 7 && !(0xc3..=0xda).contains(t)).any(|t| unsafe { GetAsyncKeyState(t) } < 0)
    }
    /// Da chiamare di continuo. `steam`: un controller letto da Steam ha dei tasti premuti.
    pub fn guarda(&mut self, davanti: bool, ora: u64, steam: bool) {
        self.giro = self.giro.wrapping_add(1);
        if !davanti || self.giro % 3 != 0 {
            return;
        }
        if steam || self.controller(ora) {
            TASTIERA.store(false, SeqCst);
        } else if self.tastiera_o_mouse() {
            TASTIERA.store(true, SeqCst);
        }
    }
}

#[cfg(test)]
mod prove {
    use super::*;
    #[test]
    fn leve_ferme_non_contano() {
        assert_eq!(std::mem::size_of::<Pad>(), 16);
        assert!(!usato(&Pad { leve: [3000, -4000, 0, i16::MIN / 4], grilletti: [10, 0], ..Default::default() }));
        assert!(usato(&Pad { leve: [0, i16::MIN, 0, 0], ..Default::default() }));
        assert!(usato(&Pad { tasti: 0x80, ..Default::default() }) && usato(&Pad { grilletti: [0, 255], ..Default::default() }));
        let mut c = Comando::nuovo();
        assert!(c.leggi.is_some());
        c.controller(1);
    }
}
