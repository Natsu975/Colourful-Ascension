//! Niente Buio dall'arena e dal Boss Rush: il premio in Buio di fine spedizione esce tutto da una riga di
//! SessionRewardCommonParam, che qui si azzera solo in memoria. Reliquie e resto non cambiano.
use crate::{gioco::*, scrivi, tabelle};
use std::sync::{atomic::{AtomicBool, Ordering::SeqCst}, Mutex};

const TIPO: &str = "SESSION_REWARD_COMMON_PARAM_ST";
/// Quanto per ogni notte raggiunta e per la vittoria, i tre moltiplicatori, i premi in piu'. Il resto della riga sono sigilli.
const CAMPI: [usize; 9] = [0x00, 0x04, 0x08, 0x0c, 0x10, 0x14, 0x18, 0x1c, 0x34];

/// Dove sta la riga e com'era; niente = premi normali.
static TOLTO: Mutex<Option<(usize, [u32; CAMPI.len()])>> = Mutex::new(None);
/// Non si e' riusciti a toglierlo: non si riprova quattro volte al secondo.
static RINUNCIATO: AtomicBool = AtomicBool::new(false);
fn numero(a: usize) -> u32 {
    leggi(a) as u32
}
/// Valori credibili: se la tabella fosse diversa non si tocca niente.
fn buona(v: &[u32; CAMPI.len()]) -> bool {
    v[..4].iter().all(|x| (1..100_000).contains(x)) && v[4..7].iter().all(|x| (0.0..1000.0).contains(&f32::from_bits(*x)))
}
fn togli(riga: usize) -> Result<[u32; CAMPI.len()], String> {
    let com_era = CAMPI.map(|c| numero(riga + c));
    if !buona(&com_era) {
        return Err(format!("riga diversa dal previsto: {com_era:?}"));
    }
    CAMPI.iter().try_for_each(|c| scrivi_memoria(riga + c, &[0; 4]))?;
    Ok(com_era)
}
/// `si`: la spedizione da' il suo Buio come sempre.
pub fn metti(si: bool) {
    if si {
        RINUNCIATO.store(false, SeqCst);
    } else if RINUNCIATO.load(SeqCst) {
        return;
    }
    let mut t = TOLTO.lock().unwrap();
    match (si, *t) {
        (false, None) => match tabelle::per_tipo(TIPO).ok_or("tabella non trovata".to_string()).and_then(|r| Ok((r, togli(r)?))) {
            Ok(x) => {
                *t = Some(x);
                scrivi("[buio] niente Buio da questa spedizione");
            }
            Err(e) => {
                RINUNCIATO.store(true, SeqCst);
                scrivi(&format!("[buio] non tolto: {e}"));
            }
        },
        (true, Some((riga, com_era))) => {
            for (c, v) in CAMPI.iter().zip(com_era) {
                let _ = scrivi_memoria(riga + c, &v.to_le_bytes());
            }
            *t = None;
            scrivi("[buio] premi in Buio di nuovo normali");
        }
        _ => {}
    }
}

#[cfg(test)]
mod prove {
    use super::*;
    #[test]
    fn toglie_solo_il_buio() {
        // la riga vera di Daybreak 2.1.9 Hotfix-1
        let vera: [u32; 16] = [500, 1200, 1700, 2000, 0.3f32.to_bits(), 14.8f32.to_bits(), 2.96f32.to_bits(), 1000, 20, 7f32.to_bits(), 3f32.to_bits(), 1, 2, 2000, 0, 0];
        let mut r = vera;
        let a = r.as_mut_ptr() as usize;
        let com_era = togli(a).unwrap();
        let ora: [u32; 16] = unsafe { std::ptr::read_volatile(a as *const _) };
        assert_eq!(ora, [0, 0, 0, 0, 0, 0, 0, 0, 20, vera[9], vera[10], 1, 2, 0, 0, 0]);
        assert_eq!(com_era[..4], vera[..4]);
        assert!(com_era[8] == 2000 && togli(a).is_err(), "gia' azzerata: non si ricorda uno zero");
    }
}
