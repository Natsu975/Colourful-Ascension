//! Finestra dei colori col controller: legge i tasti e decide in quale casella si sposta il riquadro.
use crate::comando::Leve;

pub const SU: u32 = 1;
pub const GIU: u32 = 2;
pub const SINISTRA: u32 = 4;
pub const DESTRA: u32 = 8;
pub const LB: u32 = 0x10;
pub const A: u32 = 0x100;
pub const B: u32 = 0x200;
pub const X: u32 = 0x400;
pub const Y: u32 = 0x800;
const VERSI: u32 = 15;
/// Tenendo premuta una direzione: attesa prima di ripetere e poi fra un passo e l'altro, in secondi.
const ATTESA: f32 = 0.35;
const PASSO: f32 = 0.09;
/// Sotto questa spinta la levetta e' ferma (0-1).
const FERMA: f32 = 0.25;

/// Cosa chiede il controller in un fotogramma.
#[derive(Default, Clone, Copy, PartialEq, Debug)]
pub struct Mossa {
    /// Tasti appena premuti; le direzioni si ripetono tenendole premute.
    pub tasti: u32,
    /// Levetta destra (a destra e in alto positivi) e grilletti (destro meno sinistro), da -1 a 1.
    pub colore: [f32; 2],
    pub luce: f32,
    /// Levetta sinistra, o direzione tenuta premuta, da -1 a 1: serve solo dentro al quadrato dei colori.
    pub levetta: [f32; 2],
}
impl Mossa {
    pub fn niente(&self) -> bool {
        Mossa { levetta: [0.0; 2], ..*self } == Mossa::default()
    }
}
fn spinta(v: f32) -> f32 {
    // piano vicino al centro, per scegliere con precisione
    let k = ((v.abs() - FERMA) / (1.0 - FERMA)).clamp(0.0, 1.0);
    k * k * v.signum()
}
pub struct Tasti {
    prima: u32,
    tenuto: f32,
}
impl Tasti {
    /// Quello che e' gia' premuto quando si apre la finestra non conta finche' non si lascia.
    pub const fn nuovi() -> Self {
        Tasti { prima: u32::MAX, tenuto: 0.0 }
    }
    pub fn giro(&mut self, l: &Leve, dt: f32) -> Mossa {
        let mut ora = l.tasti;
        // la levetta sinistra vale come la croce: conta l'asse piu' spinto
        let [x, y] = l.sinistra;
        if ora & VERSI == 0 && x.abs().max(y.abs()) > 0.55 {
            ora |= if x.abs() > y.abs() { if x > 0.0 { DESTRA } else { SINISTRA } } else if y > 0.0 { SU } else { GIU };
        }
        let mut tasti = ora & !self.prima;
        let verso = ora & VERSI;
        if verso != 0 && verso == self.prima & VERSI && self.prima != u32::MAX {
            self.tenuto += dt;
            if self.tenuto >= ATTESA {
                self.tenuto -= PASSO;
                tasti |= verso;
            }
        } else {
            self.tenuto = 0.0;
        }
        self.prima = if self.prima == u32::MAX && ora != 0 { u32::MAX } else { ora };
        let croce = |piu: u32, meno: u32| ((l.tasti & piu != 0) as i8 - (l.tasti & meno != 0) as i8) as f32 * 0.5;
        let levetta = match () {
            _ if self.prima == u32::MAX => [0.0; 2],
            _ if l.tasti & VERSI != 0 => [croce(DESTRA, SINISTRA), croce(SU, GIU)],
            _ => l.sinistra.map(spinta),
        };
        Mossa { levetta, tasti, colore: l.destra.map(spinta), luce: spinta(l.grilletti[1]) - spinta(l.grilletti[0]) }
    }
}

/// Riquadro piu' vicino a `da` nella direzione data. Conta di piu' stare sulla stessa riga o colonna che essere vicini.
pub fn vicino(da: [f32; 4], verso: u32, altri: impl Iterator<Item = [f32; 4]>) -> Option<usize> {
    // ogni direzione diventa "verso destra": [inizio, fine] lungo il movimento e di traverso
    let gira = |[x, y, w, h]: [f32; 4]| match verso {
        DESTRA => [x, x + w, y, y + h],
        SINISTRA => [-x - w, -x, y, y + h],
        GIU => [y, y + h, x, x + w],
        _ => [-y - h, -y, x, x + w],
    };
    let d = gira(da);
    altri.enumerate().filter_map(|(i, r)| {
        let r = gira(r);
        let avanti = r[0] - d[1];
        if avanti < -4.0 {
            return None;
        }
        let traverso = (r[2] - d[3]).max(d[2] - r[3]).max(0.0);
        let centri = ((r[2] + r[3]) - (d[2] + d[3])).abs() / 2.0;
        Some((i, avanti.max(0.0) + traverso * 4.0 + centri * 0.3))
    }).min_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0)
}

#[cfg(test)]
mod prove {
    use super::*;
    #[test]
    fn premuti_una_volta_e_direzioni_ripetute() {
        let mut t = Tasti::nuovi();
        let l = |tasti| Leve { tasti, ..Default::default() };
        // premuti da prima dell'apertura
        assert!(t.giro(&l(A), 0.02).niente() && t.giro(&l(A | GIU), 0.02).niente());
        assert!(t.giro(&l(0), 0.02).niente());
        assert_eq!(t.giro(&l(A), 0.02).tasti, A);
        assert_eq!(t.giro(&l(A), 5.0).tasti, 0);
        assert_eq!(t.giro(&l(GIU), 0.02).tasti, GIU);
        assert_eq!(t.giro(&l(GIU), 0.2).tasti, 0);
        assert_eq!(t.giro(&l(GIU), 0.2).tasti, GIU);
        assert_eq!(t.giro(&l(GIU), 0.03).tasti, 0);
        assert_eq!(t.giro(&l(GIU), 0.03).tasti, GIU);
        assert_eq!(t.giro(&l(GIU | A), 0.01).tasti, A);
    }
    #[test]
    fn levette() {
        let mut t = Tasti::nuovi();
        t.giro(&Leve::default(), 0.02);
        assert!(t.giro(&Leve { sinistra: [0.3, -0.4], destra: [0.2, -0.2], grilletti: [0.1, 0.2], ..Default::default() }, 0.02).niente());
        assert_eq!(t.giro(&Leve { sinistra: [0.6, -0.9], ..Default::default() }, 0.02).tasti, GIU);
        let m = t.giro(&Leve { destra: [1.0, -1.0], grilletti: [1.0, 0.0], ..Default::default() }, 0.02);
        assert_eq!((m.colore, m.luce, m.tasti), ([1.0, -1.0], -1.0, 0));
        assert_eq!(t.giro(&Leve { sinistra: [-1.0, 1.0], ..Default::default() }, 0.02).levetta, [-1.0, 1.0]);
        assert_eq!(t.giro(&Leve { tasti: DESTRA | GIU, ..Default::default() }, 0.02).levetta, [0.5, -0.5]);
        assert_eq!(Tasti::nuovi().giro(&Leve { tasti: SU, ..Default::default() }, 0.02).levetta, [0.0; 2]);
    }
    #[test]
    fn casella_vicina() {
        let g: Vec<[f32; 4]> = (0..16).map(|i| [(i % 8) as f32 * 50.0, (i / 8) as f32 * 50.0, 42.0, 42.0]).collect();
        let v = |da: usize, d| vicino(g[da], d, g.iter().copied());
        assert_eq!((v(0, DESTRA), v(3, GIU), v(11, SU), v(9, SINISTRA)), (Some(1), Some(11), Some(3), Some(8)));
        assert_eq!((v(0, SU), v(7, DESTRA), v(8, SINISTRA)), (None, None, None));
    }
}
