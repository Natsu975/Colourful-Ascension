//! Nella Boss Rush il Signore della Notte che la chiude e' una sorpresa: sulla mappa il gioco scriverebbe il suo nome fin
//! dall'inizio. Finche' non sono caduti tutti gli altri la sua riga dice "???", con la nebbia viola di Profondo della notte al
//! posto di simbolo, ritratto e disegno, e senza debolezza. Comincia gia' alla partenza, prima che il gioco dica contro chi si va:
//! in gruppo finche' non si sa chi ospita si nascondono i Signori di tutti. Si cambia solo in memoria, e poi torna com'era.
use crate::{gioco::*, scrivi, tabelle};
use std::sync::Mutex;

const TIPO: &str = "NIGHT_BOSS_MENU_PARAM_ST";
const LUNGA: usize = 0x44;
/// Testo "???" del gioco, e il simbolo di Profondo della notte (01_common).
const CHI_SARA: u32 = 131041;
const NEBBIA: u32 = 41812;
/// Il disegno largo di Profondo della notte.
const PROFONDO: u32 = 40427;
/// Titolo, nome e descrizione; simbolo, ritratto e simbolo grande; disegno; cosa gli fa piu' male.
const TESTI: [usize; 3] = [0x04, 0x18, 0x24];
const SIMBOLI: [usize; 3] = [0x08, 0x1c, 0x3c];
const DISEGNO: usize = 0x28;
const DEBOLEZZA: usize = 0x2c;

/// La riga senza nome e senza volto; `None` se non e' fatta come ci si aspetta.
fn nascosta(r: &[u8]) -> Option<Vec<u8>> {
    let v = |o: usize| u32::from_le_bytes(r[o..o + 4].try_into().unwrap());
    if r.len() != LUNGA || !TESTI.iter().all(|o| (131_000..132_000).contains(&v(*o))) || ![&SIMBOLI[..], &[DISEGNO]].concat().iter().all(|o| (40_400..42_000).contains(&v(*o))) || v(DEBOLEZZA) > 20 {
        return None;
    }
    let mut n = r.to_vec();
    TESTI.iter().for_each(|o| n[*o..*o + 4].copy_from_slice(&CHI_SARA.to_le_bytes()));
    SIMBOLI.iter().for_each(|o| n[*o..*o + 4].copy_from_slice(&NEBBIA.to_le_bytes()));
    n[DISEGNO..DISEGNO + 4].copy_from_slice(&PROFONDO.to_le_bytes());
    n[DEBOLEZZA..DEBOLEZZA + 4].fill(0);
    Some(n)
}
/// Le righe nascoste adesso: quale, dove sta e com'era.
static ORA: Mutex<Vec<(u32, usize, Vec<u8>)>> = Mutex::new(vec![]);
/// Quattro volte al secondo: le righe dei Signori da tenere nascoste. Le altre si vedono.
pub fn metti(righe: &[u32]) {
    let mut ora = ORA.lock().unwrap();
    ora.retain(|(r, a, prima)| {
        let resta = righe.contains(r);
        if !resta && *a != 0 {
            scrivi(&format!("[ignoto] il Signore {r} si vede di nuovo: {:?}", scrivi_memoria(*a, prima).err()));
        }
        resta
    });
    for r in righe {
        if ora.iter().any(|o| o.0 == *r) {
            continue;
        }
        let a = tabelle::riga_del_tipo(TIPO, *r as i32).unwrap_or(0);
        let prima: Vec<u8> = blocco(a, LUNGA.div_ceil(8)).iter().flat_map(|x| x.to_le_bytes()).take(LUNGA).collect();
        let fatto = match nascosta(&prima) {
            Some(n) => scrivi_memoria(a, &n).map_err(|e| e.to_string()),
            None => Err("riga diversa dal previsto".into()),
        };
        scrivi(&format!("[ignoto] Signore {r} nascosto: {:?}", fatto.as_ref().err()));
        // se non e' andata non si riprova a ogni giro
        ora.push((*r, if fatto.is_ok() { a } else { 0 }, prima));
    }
}

#[cfg(test)]
mod prove {
    use super::*;
    /// La riga di Caligo com'e' nel gioco: cambia tutto quello che lo fa riconoscere. Quella di Profondo della notte non va bene.
    #[test]
    fn senza_nome() {
        let riga = |v: [i32; 17]| v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>();
        let r = riga([0, 131056, 41806, 110, 156, 100700, 131066, 40477, 70, 131076, 40466, 2, 65536000, 42599200, 32768500, 41826, 0]);
        assert_eq!(nascosta(&r).unwrap(), riga([0, 131041, 41812, 110, 156, 100700, 131041, 41812, 70, 131041, 40427, 0, 65536000, 42599200, 32768500, 41812, 0]));
        assert!(nascosta(&r[..60]).is_none());
        assert!(nascosta(&riga([0, 131150, 41812, 130, 0, -1, -1, -1, 300, 131151, 40427, 0, 0, 0, 0, -1, 0])).is_none());
    }
}
