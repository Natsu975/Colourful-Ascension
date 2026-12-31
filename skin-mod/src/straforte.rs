//! Boss Rush da soli: F9 accende e spegne i danni per dieci. Si parte sempre da spento, e in gruppo non fa niente.
use crate::{gioco::*, scrivi, tabelle};
use std::{sync::{atomic::{AtomicBool, Ordering::SeqCst}, Mutex}, time::{Duration, Instant}};

const F9: i32 = 0x78;
/// Un effetto che nella Boss Rush non si usa ("+40%" delle passive): si cambia in memoria e alla fine si rimette.
const ATTACCO: i32 = 7069040;
const DURATA: usize = 8;
const COLPI_FATTI: [usize; 5] = [0x38, 0x3c, 0x40, 0x44, 0x1dc];

static DENTRO: AtomicBool = AtomicBool::new(false);
static FORTE: AtomicBool = AtomicBool::new(false);
#[derive(Default)]
struct Toccate {
    /// Indirizzo e com'era.
    prima: Vec<(usize, f32)>,
    finita: Option<Instant>,
}
static TOCCATE: Mutex<Option<Toccate>> = Mutex::new(None);

fn f32_a(a: usize) -> f32 {
    f32::from_bits(leggi(a) as u32)
}
impl Toccate {
    /// `riga`: dove sta in memoria l'effetto. Se non e' quello che conosciamo non si tocca niente.
    fn comincia(&mut self, riga: usize) -> Result<(), String> {
        if f32_a(riga + DURATA) != -1.0 || COLPI_FATTI.iter().any(|o| (f32_a(riga + o) - 1.4).abs() > 0.001) {
            return Err("effetto diverso dal previsto".into());
        }
        // dura un secondo e si rida' di continuo: spento, se ne va da solo
        for (o, v) in COLPI_FATTI.iter().map(|o| (*o, 10f32)).chain([(DURATA, 1.0)]) {
            self.prima.push((riga + o, f32_a(riga + o)));
            scrivi_memoria(riga + o, &v.to_le_bytes())?;
        }
        Ok(())
    }
    fn rimetti(&mut self) {
        self.prima.drain(..).for_each(|(a, v)| drop(scrivi_memoria(a, &v.to_le_bytes())));
    }
}
/// Quattro volte al secondo: le schede dei boss se si e' da soli in una Boss Rush.
pub fn metti(schede: Option<&[i32]>) {
    let mut t = TOCCATE.lock().unwrap();
    if schede.is_none() || t.as_ref().is_some_and(|t| t.finita.is_some()) {
        DENTRO.store(false, SeqCst);
        FORTE.store(false, SeqCst);
        // l'effetto si rimette quando quello addosso e' scaduto di sicuro, se no resterebbe per sempre
        if t.as_mut().is_some_and(|x| x.finita.get_or_insert_with(Instant::now).elapsed() > Duration::from_secs(4)) {
            t.take().unwrap().rimetti();
            scrivi("[F9] effetto di nuovo com'era");
        }
        return;
    }
    if t.is_none() {
        let mut n = Toccate::default();
        match tabelle::posto_riga(0x4c0, ATTACCO).ok_or(format!("effetto {ATTACCO} non trovato")).and_then(|r| n.comincia(r)) {
            Ok(()) => {
                scrivi("[F9] pronto: danni per dieci spenti");
                premuto();
                DENTRO.store(true, SeqCst);
            }
            Err(e) => {
                scrivi(&format!("[F9] non disponibile: {e}"));
                n.rimetti();
            }
        }
        *t = Some(n);
    }
    drop(t);
    // il tasto si legge sempre, cosi' premerlo in un'altra finestra non vale dopo
    let tasto = premuto();
    if DENTRO.load(SeqCst) && tasto && crate::tasti::in_primo_piano() {
        let si = !FORTE.fetch_xor(true, SeqCst);
        scrivi(&format!("[F9] danni per dieci {}", if si { "accesi" } else { "spenti" }));
    }
}
fn premuto() -> bool {
    static PRIMA: AtomicBool = AtomicBool::new(false);
    let ora = unsafe { windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(F9) } as u16 & 0x8001 != 0;
    ora && !PRIMA.swap(ora, SeqCst) || { PRIMA.store(ora, SeqCst); false }
}
/// Dal filo del gioco: rida' l'effetto se manca, solo da vivi.
pub unsafe fn giro(io: usize, corpo: usize) {
    if !DENTRO.load(SeqCst) || !FORTE.load(SeqCst) || io == 0 || corpo == 0 || leggi(corpo + 0x190) == 0 || leggi(io + 0x10) & 0xffff_ffff == 0 {
        return;
    }
    if f::<unsafe extern "system" fn(usize, i32) -> u8>(0x3d2100)(corpo, ATTACCO) == 0 {
        f::<unsafe extern "system" fn(usize, i32, u8)>(0x3c7fd0)(corpo, ATTACCO, 0);
    }
}
#[cfg(test)]
mod prove {
    use super::*;
    /// Cambia solo i cinque danni e la durata, e poi rimette tutto; una riga diversa non si tocca.
    #[test]
    fn effetto_e_ritorno() {
        let mut r = vec![1f32; 0x200 / 4];
        r[DURATA / 4] = -1.0;
        COLPI_FATTI.iter().for_each(|o| r[o / 4] = 1.4);
        let (vera, a) = (r.clone(), r.as_mut_ptr() as usize);
        let ora = || (0..vera.len()).map(|k| f32_a(a + 4 * k)).collect::<Vec<_>>();
        let mut t = Toccate::default();
        t.comincia(a).unwrap();
        for (k, v) in ora().into_iter().enumerate() {
            assert_eq!(v, if COLPI_FATTI.contains(&(4 * k)) { 10.0 } else { 1.0 }, "{k}");
        }
        // gia' cambiata: non e' piu' quella del gioco
        assert!(Toccate::default().comincia(a).is_err());
        t.rimetti();
        assert_eq!(ora(), vera);
    }
}
