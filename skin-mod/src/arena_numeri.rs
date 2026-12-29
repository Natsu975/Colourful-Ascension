//! Icona e statistiche delle armi dell'arena, lette dalle tabelle del gioco (cosi' valgono anche i ritocchi di Daybreak).
use crate::{arena_dati::*, poteri::Poteri, tabelle::{Gioco, Tavole}};
use std::collections::{HashMap, HashSet};

const ARMI: usize = 0x88; // EquipParamWeapon
const POTENZIAMENTI: usize = 0x1a8; // ReinforceParamWeapon
const EFFETTI: usize = 0x4c0; // SpEffectParam
const AGGIUNTE: usize = 0x3490; // AttachEffectParam
/// "Quando vale" di un effetto senza condizioni.
const SEMPRE: i32 = 0xfefe;

pub const TIPI: [&str; 5] = ["Fisico", "Magia", "Fuoco", "Fulmine", "Sacro"];
/// Nomi corti come nel gioco.
pub const SCALE: [&str; 5] = ["Forza", "Destrezza", "Intellig.", "Fede", "Arcano"];
pub const STATI: [&str; 6] = ["Veleno", "Marcescenza", "Sangue", "Gelo", "Sonno", "Follia"];
/// Da quanto parte ogni lettera della crescita: le stesse del gioco (MenuValueTableParam, righe 100-106).
const LETTERE: [(f32, &str); 6] = [(73.0, "S"), (60.0, "A"), (45.0, "B"), (30.0, "C"), (15.0, "D"), (1.0, "E")];
pub fn lettera(v: f32) -> &'static str {
    LETTERE.iter().find(|l| v >= l.0).map_or("-", |l| l.1)
}
const DOVE_STATI: [usize; 6] = [0xcc, 0xd0, 0xd4, 0x1a8, 0x338, 0x33c];

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Numeri {
    pub icona: u32,
    pub attacco: [f32; 5],
    pub scala: [f32; 5],
    pub stati: [f32; 6],
    /// Quanto para di ogni tipo, in percentuale, e quanto regge ai colpi.
    pub guardia: [f32; 5],
    pub stabilita: f32,
}
impl Numeri {
    pub fn totale(&self) -> f32 {
        self.attacco.iter().sum()
    }
    /// A meta' strada fra due statistiche; l'icona e' gia' quella nuova.
    pub fn verso(&self, a: &Numeri, k: f32) -> Numeri {
        fn m<const N: usize>(x: [f32; N], y: [f32; N], k: f32) -> [f32; N] {
            std::array::from_fn(|i| x[i] + (y[i] - x[i]) * k)
        }
        if k >= 1.0 {
            return *a;
        }
        Numeri { icona: a.icona, attacco: m(self.attacco, a.attacco, k), scala: m(self.scala, a.scala, k), stati: m(self.stati, a.stati, k), guardia: m(self.guardia, a.guardia, k), stabilita: m([self.stabilita], [a.stabilita], k)[0] }
    }
}
/// Cosa fa un effetto all'arma su cui sta.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Cambio {
    pub per: [f32; 5],
    pub piu: [f32; 5],
    pub stati: [f32; 6],
    /// Percentuale che vale solo in certi casi (colpi caricati, due mani...): non cambia i numeri dell'arma.
    pub a_volte: i32,
    pub icona: u32,
}
#[derive(Default)]
pub struct Schede {
    /// Numeri di ogni arma alla sua rarita'.
    pub armi: HashMap<u32, Numeri>,
    /// E con tanti gradini in piu'.
    pub piu: HashMap<(u32, u32), Numeri>,
    pub effetti: HashMap<u32, Cambio>,
    pub poteri: Poteri,
}
fn i(r: &[u8], o: usize) -> i32 {
    r.get(o..o + 4).map_or(0, |x| i32::from_le_bytes(x.try_into().unwrap()))
}
fn f(r: &[u8], o: usize) -> f32 {
    f32::from_bits(i(r, o) as u32)
}
fn corto(r: &[u8], o: usize) -> u32 {
    i(r, o) as u32 & 0xffff
}
fn stati(r: &[u8]) -> [f32; 6] {
    DOVE_STATI.map(|o| i(r, o).max(0) as f32)
}
/// `forza`: riga del potenziamento; `colpi`: gli effetti che l'arma da' colpendo.
fn arma_da(r: &[u8], forza: &[u8], colpi: &[&Vec<u8>]) -> Numeri {
    let base = [0xc8, 0xca, 0xcc, 0xce, 0x18c].map(|o| corto(r, o) as f32);
    let (per, quanto) = ([0, 1, 2, 3, 22].map(|k| f(forza, 4 * k)), [7, 8, 9, 10, 24].map(|k| f(forza, 4 * k)));
    let scala = [0x24, 0x28, 0x2c, 0x30, 0x19c].map(|o| f(r, o));
    let mut s = [0.0f32; 6];
    for c in colpi {
        let v = stati(c);
        (0..6).for_each(|k| s[k] = s[k].max(v[k]));
    }
    Numeri {
        icona: corto(r, 0xbe),
        attacco: std::array::from_fn(|k| (base[k] * per[k]).floor()),
        scala: std::array::from_fn(|k| (scala[k] * quanto[k]).floor()),
        stati: s,
        guardia: [0x34, 0x38, 0x3c, 0x40, 0x188].map(|o| f(r, o).floor()),
        stabilita: (corto(r, 0xd8) as f32 * f(forza, 0x4c) + 0.001).floor(),
    }
}
/// `r`: l'effetto sempre acceso; `colpo`: quello che accumula uno stato colpendo.
fn cambio_da(r: Option<&Vec<u8>>, colpo: Option<&Vec<u8>>) -> Cambio {
    let mut c = Cambio { per: [1.0; 5], piu: [0.0; 5], stati: colpo.map_or([0.0; 6], |r| stati(r)), a_volte: 0, icona: 0 };
    let Some(r) = r else { return c };
    let per = [0x38, 0x3c, 0x40, 0x44, 0x1dc].map(|o| f(r, o));
    c.piu = [0x58, 0x5c, 0x60, 0x64, 0x1e4].map(|o| i(r, o) as f32);
    // tutti e cinque insieme, o con un "quando": vale solo per certi colpi
    if per.iter().all(|x| (x - per[0]).abs() < 0.001) || i(r, 0x154) != SEMPRE {
        let x = per.into_iter().max_by(|a, b| (a - 1.0).abs().total_cmp(&(b - 1.0).abs())).unwrap();
        c.a_volte = if x > 0.0 { ((x - 1.0) * 100.0).round() as i32 } else { 0 };
    } else {
        c.per = per;
    }
    c
}
impl Schede {
    pub fn dal_gioco(c: &Catalogo) -> Schede {
        Self::da(&Gioco, c)
    }
    pub fn da(tavole: &dyn Tavole, c: &Catalogo) -> Schede {
        let numeri: Vec<(i32, u32)> = c.armi.iter().flat_map(|a| std::iter::once(a.id).chain(a.varianti.iter().map(|v| v.0)).map(|x| (x as i32, a.livello))).collect();
        let armi = tavole.righe(ARMI, &numeri.iter().map(|x| x.0).collect(), 0x244);
        let forze = tavole.righe(POTENZIAMENTI, &armi.values().flat_map(|r| (0..10).map(|l| corto(r, 0xda) as i32 + l)).collect(), 0x64);
        let aggiunte = tavole.righe(AGGIUNTE, &c.effetti.iter().map(|e| e.id as i32).collect(), 0x2c);
        let mut servono: HashSet<i32> = armi.values().flat_map(|r| [0x44, 0x48, 0x4c].map(|o| i(r, o))).collect();
        servono.extend(aggiunte.values().flat_map(|r| [i(r, 0), i(r, 0xc)]));
        servono.retain(|x| *x > 0);
        let sp = tavole.righe(EFFETTI, &servono, 0x340);
        let mut t = Schede::default();
        for (id, livello) in numeri {
            let Some(r) = armi.get(&id) else { continue };
            let tipo = corto(r, 0xda) as i32;
            let colpi: Vec<&Vec<u8>> = [0x44, 0x48, 0x4c].iter().filter_map(|o| sp.get(&i(r, *o))).collect();
            for l in 0..=livello {
                let Some(forza) = forze.get(&(tipo + l as i32)) else { continue };
                let n = arma_da(r, forza, &colpi);
                if l == 0 { t.armi.insert(id as u32, n) } else { t.piu.insert((id as u32, l), n) };
            }
        }
        for (id, r) in &aggiunte {
            t.effetti.insert(*id as u32, Cambio { icona: corto(r, 0x28), ..cambio_da(sp.get(&i(r, 0xc)), sp.get(&i(r, 0))) });
        }
        t.poteri = Poteri::da(tavole, c, &armi.iter().map(|(id, r)| (*id as u32, (i(r, 0x198) as u32, r[0x240] as usize))).collect());
        t
    }
    /// L'arma con gli effetti scelti sopra.
    pub fn con(&self, arma: u32, effetti: &[Option<u32>]) -> Option<Numeri> {
        self.con_gradini(arma, 0, effetti)
    }
    pub fn con_gradini(&self, arma: u32, gradini: u32, effetti: &[Option<u32>]) -> Option<Numeri> {
        let mut n = *self.piu.get(&(arma, gradini)).or(self.armi.get(&arma))?;
        let v: Vec<&Cambio> = effetti.iter().flatten().filter_map(|e| self.effetti.get(e)).collect();
        for k in 0..5 {
            // un'infusione toglie dal fisico quello che da': se il fisico non basta, da' di meno
            for c in v.iter().filter(|c| c.piu[k] > 0.0) {
                let x = if c.piu[0] < 0.0 { c.piu[k].min(n.attacco[0]) } else { c.piu[k] };
                n.attacco[k] += x;
                n.attacco[0] -= if c.piu[0] < 0.0 { x } else { 0.0 };
            }
        }
        for c in &v {
            (0..5).for_each(|k| n.attacco[k] *= c.per[k]);
            (0..6).for_each(|k| n.stati[k] += c.stati[k]);
        }
        n.attacco = n.attacco.map(|x| (x + 0.001).floor());
        Some(n)
    }
    pub fn icona(&self, arma: u32) -> String {
        self.armi.get(&arma).filter(|n| n.icona > 0).map_or(String::new(), |n| format!("MENU_ItemIcon_{:05}", n.icona))
    }
    pub fn icona_effetto(&self, e: u32) -> String {
        self.effetti.get(&e).filter(|c| c.icona > 0).map_or(String::new(), |c| format!("MENU_StatusIcon_{:05}", c.icona))
    }
}

#[cfg(test)]
pub mod prove {
    use super::*;
    /// Schede di prova per tutte le armi: quelle vere se c'e' la copia delle tabelle, altrimenti inventate.
    pub fn tabella(c: &Catalogo) -> Schede {
        if let Some(t) = crate::poteri::prove::copia() {
            return Schede::da(&t, c);
        }
        let mut t = Schede { poteri: crate::poteri::prove::finti(c), ..Default::default() };
        for id in c.armi.iter().flat_map(|a| std::iter::once(a.id).chain(a.varianti.iter().map(|v| v.0))) {
            t.armi.insert(id, Numeri { icona: 1000 + id % 97, attacco: [120.0, 0.0, 118.0, 0.0, 0.0], scala: [55.0, 105.0, 0.0, 0.0, 33.0], stati: [0.0, 0.0, 45.0, 0.0, 0.0, 0.0], guardia: [100.0, 41.0, 41.0, 21.0, 41.0], stabilita: 80.0 });
        }
        for e in &c.effetti {
            t.effetti.insert(e.id, Cambio { per: [1.0; 5], piu: [0.0; 5], stati: [0.0; 6], a_volte: 12, icona: 20006 });
        }
        t
    }
    fn metti<const N: usize>(r: &mut [u8], o: usize, v: [u8; N]) {
        r[o..o + N].copy_from_slice(&v);
    }
    #[test]
    fn righe_lette_giuste() {
        let (mut a, mut p, mut s) = (vec![0u8; 0x1a0], vec![0u8; 0x64], vec![0u8; 0x340]);
        metti(&mut a, 0xbe, 1030u16.to_le_bytes());
        metti(&mut a, 0xc8, 58u16.to_le_bytes());
        metti(&mut a, 0x18c, 10u16.to_le_bytes());
        metti(&mut a, 0x28, 73f32.to_le_bytes());
        metti(&mut a, 0x188, 41.5f32.to_le_bytes());
        metti(&mut a, 0xd8, 42u16.to_le_bytes());
        (0..25).for_each(|k| metti(&mut p, 4 * k, 1f32.to_le_bytes()));
        metti(&mut p, 0, 1.7f32.to_le_bytes());
        metti(&mut p, 0x4c, 1.904f32.to_le_bytes());
        metti(&mut s, 0xd4, 45i32.to_le_bytes());
        let n = arma_da(&a, &p, &[&s]);
        assert_eq!((n.icona, n.attacco, n.scala[1], n.stati[2]), (1030, [98.0, 0.0, 0.0, 0.0, 10.0], 73.0, 45.0));
        assert_eq!((n.guardia, n.stabilita), ([0.0, 0.0, 0.0, 0.0, 41.0], 79.0));
        // solo il magico: cambia l'arma. Tutti insieme o con una condizione: no
        let mut e = vec![0u8; 0x340];
        [0x38, 0x3c, 0x40, 0x44, 0x1dc].iter().for_each(|o| metti(&mut e, *o, 1f32.to_le_bytes()));
        metti(&mut e, 0x154, SEMPRE.to_le_bytes());
        assert_eq!(cambio_da(Some(&e), None), Cambio { per: [1.0; 5], piu: [0.0; 5], stati: [0.0; 6], a_volte: 0, icona: 0 });
        metti(&mut e, 0x3c, 1.12f32.to_le_bytes());
        assert_eq!((cambio_da(Some(&e), None).per[1], cambio_da(Some(&e), None).a_volte), (1.12, 0));
        metti(&mut e, 0x154, 7i32.to_le_bytes());
        assert_eq!((cambio_da(Some(&e), None).per[1], cambio_da(Some(&e), None).a_volte), (1.0, 12));
        assert_eq!(cambio_da(None, Some(&s)).stati[2], 45.0);
    }
    #[test]
    fn effetti_sommati() {
        let mut t = Schede::default();
        t.armi.insert(1, Numeri { attacco: [98.0, 0.0, 0.0, 0.0, 0.0], ..Default::default() });
        t.armi.insert(2, Numeri { attacco: [20.0, 0.0, 0.0, 0.0, 0.0], ..Default::default() });
        let c = |per, piu, sangue| Cambio { per, piu, stati: [0.0, 0.0, sangue, 0.0, 0.0, 0.0], a_volte: 0, icona: 0 };
        t.effetti.insert(10, c([1.0; 5], [-35.0, 0.0, 35.0, 0.0, 0.0], 0.0));
        t.effetti.insert(11, c([1.0, 1.0, 1.12, 1.0, 1.0], [0.0; 5], 30.0));
        let n = t.con(1, &[Some(11), Some(10), None]).unwrap(); // l'ordine non conta
        assert_eq!((n.attacco, n.stati[2]), ([63.0, 0.0, 39.0, 0.0, 0.0], 30.0));
        assert_eq!(t.con(2, &[Some(10)]).unwrap().attacco, [0.0, 0.0, 20.0, 0.0, 0.0]);
        assert_eq!(t.con(1, &[None, Some(0)]).unwrap(), t.armi[&1]);
        assert!(t.con(9, &[]).is_none() && t.icona(9).is_empty());
    }
}
