//! Un'arma cosi' si puo' trovare in partita? Lo dicono le armi gia' pronte del gioco (EquipParamCustomWeapon): ogni riga ha
//! un gruppo di effetti per posto, e un secondo giro di gruppi per quando esce rossa nella Profondita'.
use crate::{arena_dati::Rarita, tabelle::{Tavole, ARMI_PRONTE}};
use std::collections::{HashMap, HashSet};

const GRUPPI_EFFETTI: usize = 0x34d8; // AttachEffectTableParam

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Uscita {
    /// Rarita' in piu' rispetto a quella dell'arma.
    pub gradino: u8,
    pub effetti: [i32; 3],
    pub rossi: [i32; 3],
}
impl Uscita {
    fn rossa(&self) -> bool {
        self.rossi.iter().any(|g| *g > 0)
    }
}
#[derive(Default)]
pub struct Uscite {
    armi: HashMap<u32, Vec<Uscita>>,
    /// Voci che possono uscire da ogni gruppo; 0 = niente.
    gruppi: HashMap<i32, HashSet<u32>>,
}
/// L'ordine dei tre posti non conta: gli stessi effetti in un altro ordine sono la stessa arma.
const ORDINI: [[usize; 3]; 6] = [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]];
fn i(r: &[u8], o: usize) -> i32 {
    i32::from_le_bytes(r[o..o + 4].try_into().unwrap())
}
impl Uscite {
    pub fn da(t: &dyn Tavole) -> Uscite {
        let mut gruppi: HashMap<i32, HashSet<u32>> = HashMap::new();
        for (n, r) in t.tutte(GRUPPI_EFFETTI, 10) {
            if u16::from_le_bytes([r[8], r[9]]) > 0 {
                gruppi.entry(n).or_default().insert(i(&r, 4).max(0) as u32);
            }
        }
        Self::con(gruppi, t.tutte(ARMI_PRONTE, 0x30).into_iter().filter(|x| x.1[0] == 1).map(|(_, r)| {
            (i(&r, 4) as u32, Uscita { gradino: r[0x18], effetti: [0xc, 0x10, 0x14].map(|o| i(&r, o)), rossi: [0x24, 0x28, 0x2c].map(|o| i(&r, o)) })
        }))
    }
    pub fn con(gruppi: HashMap<i32, HashSet<u32>>, v: impl IntoIterator<Item = (u32, Uscita)>) -> Uscite {
        let mut armi: HashMap<u32, Vec<Uscita>> = HashMap::new();
        for (a, u) in v {
            let r = armi.entry(a).or_default();
            if !r.contains(&u) {
                r.push(u);
            }
        }
        Uscite { armi, gruppi }
    }
    pub fn vuote(&self) -> bool {
        self.armi.is_empty()
    }
    /// L'arma, senza guardare gli effetti, si trova?
    pub fn c_e(&self, arma: u32) -> bool {
        self.armi.get(&arma).is_some_and(|v| v.iter().any(|u| u.gradino == 0))
    }
    pub fn puo_rossa(&self, arma: u32) -> bool {
        self.armi.get(&arma).is_some_and(|v| v.iter().any(|u| u.rossa()))
    }
    fn da_gruppo(&self, g: i32, e: Option<u32>) -> bool {
        match (e, self.gruppi.get(&g)) {
            (None, _) => true,
            (Some(0), None) => true,
            (Some(e), v) => v.is_some_and(|v| v.contains(&e)),
        }
    }
    /// `effetti`: niente = qualsiasi, 0 = nessuno.
    pub fn esce(&self, arma: u32, r: Rarita, effetti: &[Option<u32>; 3]) -> bool {
        let (gradino, rossa) = (r.gradino() as u8, r == Rarita::Rossa);
        self.armi.get(&arma).is_some_and(|v| v.iter().filter(|u| u.gradino == gradino && (!rossa || u.rossa())).any(|u| {
            let g = if rossa { u.rossi } else { u.effetti };
            ORDINI.iter().any(|o| (0..3).all(|k| self.da_gruppo(g[o[k]], effetti[k])))
        }))
    }
}

#[cfg(test)]
mod prove {
    use super::*;
    #[test]
    fn cosa_esce() {
        let g = |v: &[u32]| v.iter().copied().collect::<HashSet<u32>>();
        let gruppi = HashMap::from([(1, g(&[10, 11])), (2, g(&[20])), (3, g(&[0, 30])), (9, g(&[90]))]);
        let u = |effetti, rossi| Uscita { gradino: 0, effetti, rossi };
        let t = Uscite::con(gruppi, [(100, u([1, -1, -1], [9, 1, 2])), (100, u([2, 3, -1], [-1; 3])), (200, u([1, -1, -1], [-1; 3]))]);
        let n = |a, e| t.esce(a, Rarita::Sua, &e);
        assert!(n(100, [None; 3]) && n(100, [Some(10), None, None]) && n(100, [None, None, Some(11)]), "il posto non conta");
        assert!(n(100, [Some(30), Some(20), None]) && !n(100, [Some(10), Some(20), None]), "due di righe diverse no");
        assert!(!n(100, [Some(0); 3]) && n(100, [Some(20), Some(0), Some(0)]), "zero solo dove puo' non esserci niente");
        // rossa: vale l'altro giro di gruppi, col suo malus
        assert!(t.esce(100, Rarita::Rossa, &[Some(10), Some(20), None]) && !t.esce(100, Rarita::Rossa, &[Some(10), Some(20), Some(0)]));
        assert!(t.puo_rossa(100) && !t.puo_rossa(200) && !t.esce(200, Rarita::Rossa, &[None; 3]));
        assert!(!t.esce(100, Rarita::Piu(1), &[None; 3]) && !t.c_e(300));
    }
}
