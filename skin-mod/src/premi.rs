//! Boss Rush: cosa lasciano i boss. Da soli non lasciano piu' niente: al loro posto escono due palle, una di soli
//! potenziamenti e una di sole armi, sempre migliori (strumenti/crea_boss_rush.py). Le tabelle si cambiano solo in memoria,
//! e finita la partita tornano com'erano.
use crate::{gioco::*, scrivi, tabelle};
use std::sync::Mutex;

const NEMICI: &str = "NPC_PARAM_ST";
/// Lo stesso tipo per due tabelle: le righe qui sotto stanno solo in quella dei nemici.
const LOTTI: &str = "ITEMLOT_PARAM_ST";
/// Nella scheda di un nemico, i due lotti che lascia quando cade.
const SUOI: [usize; 2] = [0x2d8, 0x338];
/// I lotti delle due palle, cioe' delle schede 10000400 e 10000410: tre righe ognuno, una per ogni cosa fra cui scegliere.
const ARMI: i32 = 6300000;
const POTENZIAMENTI: i32 = 6300100;
/// Gruppi di armi del gioco (ItemTableParam): rare, epiche, leggendarie.
const RARITA: [i32; 3] = [3000201, 2000003, 2000004];
/// Dopo ogni boss: quante su mille per rarita', e il gruppo dei potenziamenti.
const GIRI: [([u16; 3], i32); 6] = [([850, 150, 0], 4200100), ([600, 400, 0], 4200100), ([250, 750, 0], 4200200), ([0, 1000, 0], 4200200), ([0, 800, 200], 4200200), ([0, 500, 500], 4200300)];
/// Lo stesso nella torre, tre boss per piano: l'ultimo lascia armi da viola a oro.
const GIRI_TORRE: [([u16; 3], i32); 9] = [
    ([850, 150, 0], 4200100), ([700, 300, 0], 4200100), ([500, 500, 0], 4200100),
    ([300, 700, 0], 4200200), ([150, 850, 0], 4200200), ([0, 900, 100], 4200200),
    ([0, 800, 200], 4200200), ([0, 650, 350], 4200300), ([0, 500, 500], 4200300),
];
fn giri(quanti: usize) -> &'static [([u16; 3], i32)] {
    if quanti == crate::boss::NELLA_TORRE { &GIRI_TORRE } else { &GIRI }
}
/// Una riga di lotto fin dove ci serve: otto numeri, otto tipi, otto pesi, quante ne da' ognuno e la fortuna.
const LUNGA: usize = 148;
const PESI: usize = 64;
const QUANTE: usize = 138;
/// Tipo "gruppo di ItemTableParam".
const GRUPPO: i32 = 7;

/// La riga che sorteggia fra questi gruppi, ognuno col suo peso.
fn lotto(vecchia: &[u8], voci: &[(i32, u16)]) -> Vec<u8> {
    let mut r = vecchia.to_vec();
    r[..PESI + 16].fill(0);
    r[QUANTE..LUNGA].fill(0);
    for (k, (gruppo, peso)) in voci.iter().filter(|v| v.1 > 0).enumerate() {
        r[4 * k..4 * k + 4].copy_from_slice(&gruppo.to_le_bytes());
        r[32 + 4 * k..36 + 4 * k].copy_from_slice(&GRUPPO.to_le_bytes());
        r[PESI + 2 * k..PESI + 2 * k + 2].copy_from_slice(&peso.to_le_bytes());
        r[QUANTE + k] = 1;
    }
    r
}
#[derive(Default)]
struct Toccate {
    /// I boss a cui si sono tolti i premi.
    schede: Vec<i32>,
    /// Indirizzo e com'era, per rimettere tutto a posto.
    prima: Vec<(usize, Vec<u8>)>,
    armi: Vec<usize>,
    potenziamenti: Vec<usize>,
    giro: Option<usize>,
    /// Non si e' riusciti: non si riprova quattro volte al secondo.
    rinunciato: bool,
}
static TOCCATE: Mutex<Option<Toccate>> = Mutex::new(None);
fn byte(a: usize, n: usize) -> Vec<u8> {
    let mut v: Vec<u8> = blocco(a, n.div_ceil(8)).iter().flat_map(|x| x.to_le_bytes()).collect();
    v.truncate(n);
    v
}
impl Toccate {
    /// Si ricorda com'era quel pezzo, una volta sola.
    fn ricorda(&mut self, a: usize, n: usize) -> Result<(), String> {
        if self.prima.iter().any(|p| p.0 == a) {
            return Ok(());
        }
        let v = byte(a, n);
        if v.len() != n {
            return Err("tabella non leggibile".into());
        }
        self.prima.push((a, v));
        Ok(())
    }
    /// Trova le righe e toglie ai boss i loro premi. `riga`: dove sta in memoria la riga di una tabella.
    fn comincia(&mut self, schede: &[i32], riga: impl Fn(&str, i32) -> Option<usize>) -> Result<(), String> {
        let cerca = |t: &str, n: i32| riga(t, n).ok_or(format!("riga {n} non trovata"));
        for (da, v) in [(ARMI, &mut self.armi), (POTENZIAMENTI, &mut self.potenziamenti)] {
            *v = (0..3).map(|k| cerca(LOTTI, da + k)).collect::<Result<_, _>>()?;
        }
        for a in self.armi.iter().chain(&self.potenziamenti).copied().collect::<Vec<_>>() {
            self.ricorda(a, LUNGA)?;
            // un lotto pieno, coi pesi che fanno mille: se la tabella fosse diversa non si tocca niente
            let r = &self.prima.last().unwrap().1;
            let pesi: u32 = r[PESI..PESI + 16].chunks_exact(2).map(|p| u16::from_le_bytes([p[0], p[1]]) as u32).sum();
            if pesi != 1000 || r[QUANTE] != 1 {
                return Err("lotto diverso dal previsto".into());
            }
        }
        for n in schede {
            let a = cerca(NEMICI, *n)?;
            SUOI.iter().try_for_each(|o| self.ricorda(a + o, 4))?;
        }
        for (a, _) in self.prima.iter().filter(|p| p.1.len() == 4) {
            scrivi_memoria(*a, &(-1i32).to_le_bytes())?;
        }
        Ok(())
    }
    /// Mette nelle due palle quello che esce dopo il boss numero `giro`, contando da zero.
    fn prepara(&mut self, giro: usize) -> Result<(), String> {
        let g = giri(self.schede.len());
        let (pesi, buoni) = g[giro.min(g.len() - 1)];
        let armi: Vec<_> = RARITA.into_iter().zip(pesi).collect();
        for (righe, voci) in [(&self.armi, &armi[..]), (&self.potenziamenti, &[(buoni, 1000)])] {
            for a in righe {
                let vecchia = &self.prima.iter().find(|p| p.0 == *a).ok_or("riga persa")?.1;
                scrivi_memoria(*a, &lotto(vecchia, voci))?;
            }
        }
        self.giro = Some(giro);
        Ok(())
    }
    fn rimetti(&self) {
        for (a, v) in &self.prima {
            let _ = scrivi_memoria(*a, v);
        }
    }
}
/// Quattro volte al secondo: le schede dei boss e quanti ne sono caduti durante una Boss Rush, `None` per tutto il resto.
pub fn metti(rush: Option<(&[i32], usize)>) {
    let mut t = TOCCATE.lock().unwrap();
    let Some((schede, caduti)) = rush else {
        if let Some(t) = t.take() {
            t.rimetti();
            scrivi("[premi] di nuovo quelli del gioco");
        }
        return;
    };
    let giro = caduti.saturating_sub(1);
    // la sfida del gruppo puo' arrivare un pezzo alla volta: se i boss cambiano si ricomincia da quelli giusti
    if let Some(vecchie) = t.take_if(|t| t.schede != schede) {
        vecchie.rimetti();
    }
    if t.is_none() {
        let mut nuove = Toccate { schede: schede.to_vec(), ..Default::default() };
        let riga = |tipo: &str, n: i32| tabelle::riga_del_tipo(tipo, n);
        if let Err(e) = nuove.comincia(schede, riga) {
            nuove.rimetti();
            nuove.rinunciato = true;
            scrivi(&format!("[premi] restano quelli del gioco: {e}"));
        }
        *t = Some(nuove);
    }
    if let Some(t) = t.as_mut().filter(|t| !t.rinunciato && t.giro != Some(giro)) {
        let r = t.prepara(giro);
        t.rinunciato = r.is_err();
        let g = giri(schede.len());
        let g = g[giro.min(g.len() - 1)];
        scrivi(&format!("[premi] dopo il boss {}: armi {:?} su mille fra rare, epiche e leggendarie, potenziamenti {}: {r:?}", giro + 1, g.0, g.1));
    }
}

#[cfg(test)]
mod prove {
    use super::*;
    #[test]
    fn premi_e_ritorno() {
        // una riga di lotto come quella vera, e due schede di boss
        let mut vera = vec![0u8; 224];
        vera[..4].copy_from_slice(&7020053i32.to_le_bytes());
        vera[32] = 7;
        vera[PESI..PESI + 2].copy_from_slice(&1000u16.to_le_bytes());
        vera[137] = 0xff;
        (vera[QUANTE], vera[150], vera[220]) = (1, 0xff, 0xff);
        let lotti: Vec<u8> = (0..6).flat_map(|_| vera.clone()).collect();
        let nemici: Vec<u8> = (0..2 * 848).map(|k| k as u8).collect();
        let (mut l, mut n) = (lotti.clone(), nemici.clone());
        let (la, na) = (l.as_mut_ptr() as usize, n.as_mut_ptr() as usize);
        let riga = |t: &str, i: i32| match (t, i) {
            (LOTTI, ARMI..=6300002) => Some(la + 224 * (i - ARMI) as usize),
            (LOTTI, POTENZIAMENTI..=6300102) => Some(la + 224 * (3 + i - POTENZIAMENTI) as usize),
            (NEMICI, 70..=71) => Some(na + 848 * (i - 70) as usize),
            _ => None,
        };
        let ora = |a: usize, quanti: usize| byte(a, quanti);
        let mut t = Toccate::default();
        // lo stesso boss due volte: si ricorda com'era davvero
        t.comincia(&[70, 71, 70], riga).unwrap();
        for (k, b) in ora(na, nemici.len()).iter().enumerate() {
            let suo = SUOI.iter().any(|o| (*o..o + 4).contains(&(k % 848)));
            assert_eq!(*b, if suo { 0xff } else { nemici[k] });
        }
        for giro in 0..8 {
            t.prepara(giro).unwrap();
            for k in 0..6 {
                let r = ora(la + 224 * k, 224);
                let i32_ = |o: usize| i32::from_le_bytes(r[o..o + 4].try_into().unwrap());
                let pesi: Vec<u16> = r[PESI..PESI + 16].chunks_exact(2).map(|p| u16::from_le_bytes([p[0], p[1]])).collect();
                assert_eq!(pesi.iter().map(|p| *p as u32).sum::<u32>(), 1000);
                for j in 0..8 {
                    // ogni voce o c'e' tutta o non c'e'
                    let piena = pesi[j] > 0;
                    assert!((i32_(4 * j) != 0) == piena && (i32_(32 + 4 * j) == GRUPPO) == piena && (r[QUANTE + j] == 1) == piena);
                    assert!(!piena || RARITA.contains(&i32_(4 * j)) == (k < 3));
                }
                assert_eq!((r[137], r[150], r[220]), (0xff, 0xff, 0xff));
            }
        }
        t.rimetti();
        assert!(ora(la, lotti.len()) == lotti && ora(na, nemici.len()) == nemici);
        // una tabella diversa o una scheda che non c'e': niente resta cambiato
        let mut t = Toccate::default();
        assert!(t.comincia(&[70, 99], riga).is_err());
        t.rimetti();
        assert_eq!(ora(na, nemici.len()), nemici);
        scrivi_memoria(la + PESI, &[1]).unwrap();
        assert!(Toccate::default().comincia(&[70], riga).is_err() && ora(na, nemici.len()) == nemici);
    }
    /// Piu' si va avanti e meglio e'.
    #[test]
    fn sempre_meglio() {
        let vale = |g: &([u16; 3], i32)| g.0[1] as u32 + 3 * g.0[2] as u32;
        for g in [giri(6), giri(9)] {
            assert!(g.windows(2).all(|x| vale(&x[0]) <= vale(&x[1]) && x[0].1 <= x[1].1));
            assert!(g.iter().all(|g| g.0.iter().sum::<u16>() == 1000));
        }
        assert!(giri(6).len() == 6 && giri(9).len() == 9 && giri(9)[8].0 == [0, 500, 500]);
        let py = include_str!("../../strumenti/crea_boss_rush.py");
        assert!(py.contains("ARMI, POTENZIAMENTI = 10000400, 10000410"));
    }
}
