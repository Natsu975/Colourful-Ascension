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
/// Lo stesso, ma non si azzera mai: per la finestra dei colori.
pub static STRADA: AtomicU32 = AtomicU32::new(0);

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
/// Controller letto adesso: tasti coi numeri del pannello, levette e grilletti da -1 a 1.
#[derive(Default, Clone, Copy, PartialEq, Debug)]
pub struct Leve {
    pub tasti: u32,
    pub sinistra: [f32; 2],
    pub destra: [f32; 2],
    pub grilletti: [f32; 2],
}
/// Un tasto della tastiera o del mouse premuto adesso.
pub fn tasto_premuto() -> bool {
    // 0x07 e 0xc3-0xda sono i tasti finti con cui Windows racconta il controller
    (1..0xff).filter(|t| *t != 7 && !(0xc3..=0xda).contains(t)).any(|t| unsafe { GetAsyncKeyState(t) } < 0)
}
/// Un pulsante del mouse premuto adesso.
pub fn mouse_premuto() -> bool {
    [1, 2, 4].into_iter().any(|t| unsafe { GetAsyncKeyState(t) } < 0)
}
impl Leve {
    /// Qualcosa e' premuto o spostato davvero.
    pub fn usate(&self) -> bool {
        self.tasti != 0 || self.grilletti.iter().any(|g| *g > 0.25) || self.sinistra.iter().chain(&self.destra).any(|v| v.abs() > 0.43)
    }
    /// Aggiunge un altro controller: di ogni leva conta la piu' spinta.
    pub fn unisci(&mut self, a: &Leve) {
        self.tasti |= a.tasti;
        for (dove, v) in [(&mut self.sinistra, a.sinistra), (&mut self.destra, a.destra), (&mut self.grilletti, a.grilletti)] {
            for (d, v) in dove.iter_mut().zip(v) {
                if v.abs() > d.abs() {
                    *d = v;
                }
            }
        }
    }
    fn aggiungi(&mut self, p: &Pad) {
        // tasti di Windows -> numeri del pannello: su, giu', sinistra, destra, LB, RB, A, B, X, Y
        for (w, n) in [(1, 1), (2, 2), (4, 4), (8, 8), (0x100, 0x10), (0x200, 0x20), (0x1000, 0x100), (0x2000, 0x200), (0x4000, 0x400), (0x8000, 0x800)] {
            if p.tasti & w != 0 {
                self.tasti |= n;
            }
        }
        let l = p.leve.map(|v| (v as f32 / 32767.0).max(-1.0));
        let g = p.grilletti.map(|v| v as f32 / 255.0);
        self.unisci(&Leve { tasti: 0, sinistra: [l[0], l[1]], destra: [l[2], l[3]], grilletti: g });
    }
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
    /// Tutti i controller collegati insieme; niente se Windows non ne vede.
    pub fn leve(&mut self, ora: u64) -> Option<Leve> {
        // quelli che Windows non vede li legge Steam per il gioco
        let mut r = crate::indietro::da_steam(ora);
        let Some(leggi) = self.leggi else { return r };
        for i in 0..4 {
            if ora >= self.salta[i] {
                let mut p = Pad::default();
                if unsafe { leggi(i as u32, &mut p) } == 0 {
                    r.get_or_insert_with(Leve::default).aggiungi(&p);
                } else {
                    // uno per volta, o la finestra andrebbe a scatti
                    self.salta[i] = ora + 2000 + i as u64 * 300;
                }
            }
        }
        r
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
        MOUSE.swap(0, SeqCst) > 4 || tasto_premuto()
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
        let mut l = Leve::default();
        l.aggiungi(&Pad { tasti: 0x1201, leve: [i16::MIN, 0, 0, 100], grilletti: [255, 0], ..Default::default() });
        l.aggiungi(&Pad { leve: [200, 32767, 0, 0], ..Default::default() });
        assert_eq!((l.tasti, l.sinistra, l.grilletti), (0x121, [-1.0, 1.0], [1.0, 0.0]));
        let mut c = Comando::nuovo();
        assert!(c.leggi.is_some());
        c.leve(1);
        c.controller(1);
    }
}
