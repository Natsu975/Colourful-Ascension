//! I nemici presi in prestito per l'arena e la Boss Rush hanno un guinzaglio: nella loro mappa, oltre qualche decina di metri
//! da dove nascono, lasciano perdere e tornano indietro. In un'arena si vedono fermi, che si spostano solo coi colpi. Qui la
//! loro mente diventa come quella dei boss veri. Le righe si cambiano solo in memoria, e finita la partita tornano com'erano.
use crate::{gioco::*, scrivi, tabelle};
use std::sync::Mutex;

const MENTI: &str = "NPC_THINK_PARAM_ST";
const LUNGA: usize = 0xa4;
const SEMPRE: f32 = 9999.0;
/// Quanto dura il ritorno, per quanto ricorda chi ha visto e sentito, e la distanza oltre cui si rinuncia.
const DECIMALI: [(usize, f32); 4] = [(0x1c, 0.0), (0x20, SEMPRE), (0x48, SEMPRE), (0xa0, SEMPRE)];
/// Quanto lontano vede e fiuta; quanto puo' stare lontano da casa: al massimo, da calmo e mentre combatte.
const INTERI: [(usize, u16); 5] = [(0x34, 100), (0x3a, 999), (0x3c, 9999), (0x3e, 9999), (0x40, 9999)];
/// Da che distanza comincia a combattere: quasi quanto e' largo il piano.
const COMINCIA: (usize, u16) = (0x4c, 60);
/// Se cammina dritto verso chi combatte, senza cercare la strada sulla rete: nel gioco lo fanno Radagon e i draghi. In un piano
/// tondo e vuoto non serve altro, e non si resta fermi se la strada non si trova.
const DRITTO: usize = 0x61;

/// Le menti di Helen, Frederick e Sebastian, gli spiriti della Rediviva. Vedono a 25 metri, cominciano a 15 e in 3 secondi si
/// scordano chi li ha colpiti: in un piano largo restavano fermi, e si muovevano solo un attimo dopo ogni colpo.
pub const SPIRITI: [i32; 9] = [137030000, 137030010, 137030020, 143400000, 143400010, 143400020, 149610000, 149610010, 149610020];

fn intero(r: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([r[o], r[o + 1]])
}
/// La mente senza guinzaglio. `None` se la riga non e' fatta come ci si aspetta. Non si accorcia mai niente.
fn sciolta(r: &[u8], dritto: bool) -> Option<Vec<u8>> {
    let mut n = r.get(..LUNGA)?.to_vec();
    for (o, v) in DECIMALI {
        let prima = f32::from_le_bytes(r[o..o + 4].try_into().ok()?);
        if !(-1.0..=100_000.0).contains(&prima) {
            return None;
        }
        n[o..o + 4].copy_from_slice(&if v == 0.0 { v } else { prima.max(v) }.to_le_bytes());
    }
    for (o, v) in INTERI.into_iter().chain([COMINCIA]) {
        n[o..o + 2].copy_from_slice(&intero(r, o).max(v).to_le_bytes());
    }
    if n[DRITTO] > 1 {
        return None;
    }
    n[DRITTO] |= dritto as u8;
    Some(n)
}
#[derive(Default)]
struct Sciolti {
    menti: Vec<i32>,
    dritti: bool,
    /// Indirizzo e com'era.
    prima: Vec<(usize, Vec<u8>)>,
}
static SCIOLTI: Mutex<Option<Sciolti>> = Mutex::new(None);
impl Sciolti {
    fn da(menti: &[i32], dritti: bool) -> Sciolti {
        let mut s = Sciolti { menti: menti.to_vec(), dritti, prima: vec![] };
        let mut fatte = vec![];
        for m in menti {
            let Some(a) = tabelle::riga_del_tipo(MENTI, *m).filter(|a| s.prima.iter().all(|p| p.0 != *a)) else { continue };
            let r: Vec<u8> = blocco(a, LUNGA.div_ceil(8)).iter().flat_map(|x| x.to_le_bytes()).take(LUNGA).collect();
            // gli invasori stanno sulle scale, dove c'e' da girare: la strada la cercano sulla rete, che li' c'e'
            let Some(n) = sciolta(&r, dritti && !crate::invasori::menti().any(|i| i == *m)) else { continue };
            fatte.push(format!("{m} ({} m)", intero(&r, 0x3c)));
            s.prima.push((a, r));
            if let Err(e) = scrivi_memoria(a, &n) {
                scrivi(&format!("[guinzaglio] {m}: {e}"));
            }
        }
        scrivi(&format!("[guinzaglio] sciolti {} su {}, spiriti della Rediviva compresi{}: {}", fatte.len(), menti.len(), if dritti { ", vanno dritti" } else { "" }, fatte.join(", ")));
        s
    }
    fn rimetti(&self) {
        self.prima.iter().for_each(|(a, v)| drop(scrivi_memoria(*a, v)));
        scrivi("[guinzaglio] di nuovo come vuole il gioco");
    }
}
/// Quattro volte al secondo: le menti dei boss di questa partita, o niente. `dritti`: nella torre.
pub fn metti(menti: Option<&[i32]>, dritti: bool) {
    let mut s = SCIOLTI.lock().unwrap();
    if s.as_ref().map(|s| (&s.menti[..], s.dritti)) == menti.map(|m| (m, dritti)) {
        return;
    }
    if let Some(s) = s.take() {
        s.rimetti();
    }
    *s = menti.map(|m| Sciolti::da(m, dritti));
}

#[cfg(test)]
mod prove {
    use super::*;
    /// Quella del Capitano vassallo (43510010) diventa come quella di un boss; una che lo e' gia' non peggiora.
    #[test]
    fn senza_guinzaglio() {
        let mut r = vec![7u8; LUNGA];
        for (o, v) in [(0x1c, 5.0f32), (0x20, 8.0), (0x48, 3.0), (0xa0, 2.0)] {
            r[o..o + 4].copy_from_slice(&v.to_le_bytes());
        }
        for (o, v) in [(0x34, 60u16), (0x3a, 0), (0x3c, 35), (0x3e, 30), (0x40, 20), (0x4c, 15)] {
            r[o..o + 2].copy_from_slice(&v.to_le_bytes());
        }
        r[DRITTO] = 0;
        let n = sciolta(&r, false).unwrap();
        // nella torre cambia solo che va dritto
        let d = sciolta(&r, true).unwrap();
        assert!((0..LUNGA).all(|k| if k == DRITTO { (n[k], d[k]) == (0, 1) } else { n[k] == d[k] }));
        assert_eq!([0x34, 0x3a, 0x3c, 0x3e, 0x40, 0x4c].map(|o| intero(&n, o)), [100, 999, 9999, 9999, 9999, 60]);
        assert_eq!([0x1c, 0x20, 0x48, 0xa0].map(|o| f32::from_le_bytes(n[o..o + 4].try_into().unwrap())), [0.0, 9999.0, 9999.0, 9999.0]);
        // il resto non si tocca
        let cambiati = (0..LUNGA).filter(|k| n[*k] != r[*k]).all(|k| [0x1c, 0x20, 0x48, 0xa0].iter().any(|o| (*o..o + 4).contains(&k)) || [0x34, 0x3a, 0x3c, 0x3e, 0x40, 0x4c].iter().any(|o| (*o..o + 2).contains(&k)));
        assert!(cambiati && sciolta(&n, false).unwrap() == n && sciolta(&d, false).unwrap() == d);
        r[0x20..0x24].copy_from_slice(&f32::NAN.to_le_bytes());
        assert!(sciolta(&r, false).is_none() && sciolta(&r[..50], false).is_none());
    }
}
