//! Boss Rush nella torre: cosa vendono i tre mercanti, uno per piano. Gli oggetti da consumare non finiscono mai, ognuno ha
//! quattro talismani a caso, e il terzo ha solo armi delle migliori, una per tipo (negli scaffali del gioco e' uguale al
//! secondo). Cosa esce a caso lo decide il seme della partita, uguale per tutto il gruppo: ognuno cambia le sue righe, ma tutti
//! allo stesso modo. Le righe si cambiano solo in memoria, e finita la partita tornano com'erano.
use crate::{boss::dado, gioco::*, scrivi, tabelle};
use std::sync::Mutex;

/// Una riga di ShopLineupParam: 1 cosa, 2 prezzo, 4 interruttore di quante ne restano, 5 quando si vede (il gioco accende uno
/// solo dei ventuno da 90000, e con quello sceglie la merce), 6 quante e di che tipo, 14 ordine, 15 titolo.
type Riga = [i32; 16];
const LUNGA: usize = 64;
/// Dove cominciano gli scaffali dei tre piani (SCAFFALI in strumenti/crea_boss_rush.py), e quanto sono lunghi.
const SCAFFALI: [i32; 3] = [3000, 1000, 5000];
const LUNGO: i32 = 500;
const OGGETTO: i32 = 3;
const TALISMANO: i32 = 2;
const ARMA: i32 = 6;
const TITOLO_TALISMANI: i32 = 1030;
const PREZZI: [i32; 3] = [10_000, 15_000, 20_000];
/// Quanto costano negli scaffali del gioco le armi migliori, e quanto le facciamo pagare al terzo piano.
const LE_MIGLIORI: i32 = 42_000;
const PREZZO_ARMI: i32 = 30_000;
/// Interruttori liberi: al terzo piano quelli del gioco sono gli stessi del secondo, e una cosa comprata sotto mancherebbe sopra.
const LIBERI: i32 = 90810;
/// I talismani che il gioco puo' far trovare (gruppo 4000201 di ItemTableParam).
const TALISMANI: [i32; 60] = [
    1000, 1010, 1020, 1040, 1100, 1110, 1150, 1160, 1170, 1180, 1190, 1200, 1210, 1230, 1250, 2000, 2010, 2020, 2030, 2040, 2050, 2060, 2070, 2080, 2090,
    2100, 2120, 2130, 2150, 2160, 2170, 2180, 2190, 2200, 2210, 2220, 3000, 3040, 3060, 3070, 3080, 3090, 4000, 4010, 4020, 4030, 4040, 4050, 4070, 4080,
    4090, 4100, 5000, 5020, 5030, 5040, 5050, 5060, 6020, 6110,
];

fn tipo(r: &Riga) -> i32 {
    r[6] >> 24
}
/// Non finiscono: tutto quello che si consuma. Restano contate le pietre da forgiatura, la borsa, la chiave e la grazia.
fn si_consuma(r: &Riga) -> bool {
    tipo(r) == OGGETTO && r[5] != 203 && !(8000..11000).contains(&r[1])
}
/// In quale dei quattro posti dei talismani sta questa riga. Il primo scaffale non ne ha: si usano le righe del vaso incendiario, dei
/// pugnali da lancio e delle due lacrime di cristallo, che gli altri due hanno comunque. Al secondo ne manca uno: i pugnali.
fn posto_talismano(piano: usize, n: i32) -> Option<usize> {
    let p = match piano {
        0 if n == 4 || n == 5 => n - 4,
        // sette righe per lacrima, tre volte: a ogni giro se ne vede una per tipo
        0 if (22..92).contains(&n) && (n - 22) % 28 < 14 => 2 + (n - 22) % 28 / 7,
        1 if n == 5 => 3,
        1 if (95..98).contains(&n) => n - 95,
        2 if (95..99).contains(&n) => n - 95,
        _ => return None,
    };
    Some(p as usize)
}
fn mescola<T>(v: &mut [T], caso: &mut impl FnMut(usize) -> usize) {
    (1..v.len()).rev().for_each(|k| v.swap(k, caso(k + 1)));
}
/// Le righe da cambiare, gia' cambiate. `classe`: il tipo di un'arma pronta (spada, ascia...).
fn merce(righe: &[(i32, Riga)], classe: impl Fn(i32) -> Option<i32>, mut caso: impl FnMut(usize) -> usize) -> Vec<(i32, Riga)> {
    let mut talismani = TALISMANI;
    mescola(&mut talismani, &mut caso);
    // le armi del terzo piano, le stesse per tutti e ventuno i giri: se ne accende uno solo
    let mut buone: Vec<(i32, i32)> = righe.iter().filter(|(n, r)| (SCAFFALI[2]..SCAFFALI[2] + LUNGO).contains(n) && tipo(r) == ARMA && r[2] == LE_MIGLIORI).filter_map(|(_, r)| Some((r[1], classe(r[1])?))).collect();
    mescola(&mut buone, &mut caso);
    let mut viste = std::collections::HashSet::new();
    buone.retain(|a| viste.insert(a.1));
    let mut quante = std::collections::HashMap::new();
    righe.iter().filter_map(|(n, vecchia)| {
        let piano = SCAFFALI.iter().position(|s| (*s..s + LUNGO).contains(n))?;
        let mut r = *vecchia;
        if let Some(k) = posto_talismano(piano, n - SCAFFALI[piano]) {
            (r[0], r[1], r[2]) = (0, talismani[4 * piano + k], PREZZI[piano]);
            (r[6], r[14], r[15]) = (TALISMANO << 24 | 1, k as i32 + 1, TITOLO_TALISMANI);
            if piano == 2 {
                r[4] = LIBERI + 5 * k as i32;
            }
        } else if si_consuma(&r) {
            (r[4], r[6]) = (0, OGGETTO << 24 | 0xffff);
        } else if piano == 2 && tipo(&r) == ARMA {
            let k = quante.entry(r[5]).and_modify(|k| *k += 1).or_insert(0usize);
            let nuova = buone.get(*k)?;
            (r[1], r[2], r[4]) = (nuova.0, PREZZO_ARMI, LIBERI + 5 * (4 + *k as i32));
        }
        (r != *vecchia).then_some((*n, r))
    }).collect()
}
#[derive(Default)]
struct Cambiate {
    /// Indirizzo e com'era.
    prima: Vec<(usize, Vec<u8>)>,
}
static CAMBIATE: Mutex<Option<Cambiate>> = Mutex::new(None);
fn da_byte(b: &[u8]) -> Riga {
    std::array::from_fn(|k| i32::from_le_bytes(b[4 * k..4 * k + 4].try_into().unwrap()))
}
fn a_byte(r: &Riga) -> Vec<u8> {
    r.iter().flat_map(|x| x.to_le_bytes()).collect()
}
fn cambia(seme: u64) -> Result<Cambiate, String> {
    let posti = tabelle::posti(tabelle::NEGOZIO, |n| SCAFFALI.iter().any(|s| (*s..s + LUNGO).contains(&n)));
    let vere = tabelle::righe(tabelle::NEGOZIO, &posti.keys().copied().collect(), LUNGA);
    let mut righe: Vec<(i32, Riga)> = vere.iter().map(|(n, b)| (*n, da_byte(b))).collect();
    righe.sort_by_key(|r| r.0);
    // se gli scaffali non sono quelli che conosciamo non si tocca niente
    let quante = |t: i32| righe.iter().filter(|r| tipo(&r.1) == t).count();
    if righe.len() != posti.len() || (quante(ARMA), quante(TALISMANO)) != (735, 7) {
        return Err(format!("scaffali diversi dal previsto: {} righe, {} armi, {} talismani", righe.len(), quante(ARMA), quante(TALISMANO)));
    }
    let pronte = tabelle::righe(tabelle::ARMI_PRONTE, &righe.iter().filter(|r| tipo(&r.1) == ARMA).map(|r| r.1[1]).collect(), 8);
    let classe = |n: i32| pronte.get(&n).map(|b| i32::from_le_bytes(b[4..8].try_into().unwrap()) / 1_000_000);
    let nuove = merce(&righe, classe, dado(seme));
    let mut c = Cambiate::default();
    for (n, r) in &nuove {
        let a = posti[n];
        c.prima.push((a, vere[n].clone()));
        if let Err(e) = scrivi_memoria(a, &a_byte(r)) {
            c.rimetti();
            return Err(e);
        }
    }
    let di = |s: i32, t: i32| nuove.iter().filter(|(n, r)| (s..s + LUNGO).contains(n) && tipo(r) == t).map(|x| x.1[1]).collect::<std::collections::BTreeSet<_>>();
    scrivi(&format!("[mercante] {} righe cambiate, talismani per piano {:?}, armi del terzo {}", nuove.len(), SCAFFALI.map(|s| di(s, TALISMANO)), di(SCAFFALI[2], ARMA).len()));
    Ok(c)
}
impl Cambiate {
    fn rimetti(&self) {
        self.prima.iter().for_each(|(a, v)| drop(scrivi_memoria(*a, v)));
    }
}
/// Quattro volte al secondo: il seme della Boss Rush nella torre in cui si e', o niente.
pub fn metti(seme: Option<u64>) {
    let mut c = CAMBIATE.lock().unwrap();
    if seme.is_some() == c.is_some() {
        return;
    }
    if let Some(c) = c.take() {
        c.rimetti();
        scrivi("[mercante] di nuovo come vuole il gioco");
    }
    // se non riesce restano gli scaffali del gioco, e non si riprova
    *c = seme.map(|s| cambia(s).unwrap_or_else(|e| {
        scrivi(&format!("[mercante] {e}"));
        Cambiate::default()
    }));
}

#[cfg(test)]
mod prove {
    use super::*;
    use std::collections::HashSet;
    /// Scaffali fatti come quelli del gioco, con due giri.
    fn scaffali() -> Vec<(i32, Riga)> {
        let riga = |cosa, prezzo, resta, vede, quante: i32, t: i32| [1, cosa, prezzo, -1, resta, vede, t << 24 | quante, 65536, 0, 0, -1, -1, -1, -1, 1, 1010];
        let mut v = vec![];
        for (p, s) in SCAFFALI.into_iter().enumerate() {
            v.push((s, riga(1100, 1000, 0, 0, 0xffff, OGGETTO)));
            v.push((s + 3, riga(700, 10000, 90100, 203, 1, OGGETTO)));
            v.push((s + 7, riga(10100, 6500, 90110, 0, 2, OGGETTO)));
            (0..2).for_each(|k| v.push((s + 4 + k, riga(340, 600, 90670 + 10 * k, 0, 50, OGGETTO))));
            (0..[0, 3, 4][p]).for_each(|k| v.push((s + 95 + k, riga(1040, 20000, 90190 + 10 * k, 0, 1, TALISMANO))));
            for g in 0..2 {
                v.push((s + [8, 11, 11][p] + g, riga(3510, 2500, 90150, 90000 + g, 2, OGGETTO)));
                // le lacrime: nel primo scaffale sono due posti dei talismani
                (0..2).for_each(|k| v.push((s + [22, 25, 25][p] + 7 * k + g, riga(11000 + k, 5000, 90500 + 10 * k, 90000 + g, 1, OGGETTO))));
                (0..16).for_each(|k| v.push((s + 100 + 16 * g + k, riga(1000 * g + k, if k < 9 { 10000 } else { LE_MIGLIORI }, 90220 + k, 90000 + g, 1, ARMA))));
            }
        }
        v.sort_by_key(|r| r.0);
        v
    }
    #[test]
    fn tre_mercanti() {
        let v = scaffali();
        for prova in 0..50 {
            // tredici armi buone su quattordici sono di tipo diverso
            let classe = |a| Some(a % 1000 + if a >= 1000 && a != 1009 { 50 } else { 0 });
            let n = merce(&v, classe, dado(prova));
            // su ogni PC del gruppo la stessa merce; in un'altra partita un'altra
            assert!(merce(&v, classe, dado(prova)) == n && merce(&v, classe, dado(prova + 50)) != n);
            let tutte: std::collections::BTreeMap<i32, Riga> = v.iter().copied().chain(n.iter().copied()).collect();
            assert_eq!(tutte.len(), v.len());
            let mut dati = HashSet::new();
            for (p, s) in SCAFFALI.into_iter().enumerate() {
                for g in 0..2 {
                    // quello che si vede in quel giro
                    let si_vede: Vec<&Riga> = tutte.range(s..s + LUNGO).map(|x| x.1).filter(|r| r[5] < 90000 || r[5] == 90000 + g).collect();
                    let t: Vec<_> = si_vede.iter().filter(|r| tipo(r) == TALISMANO).collect();
                    assert_eq!((t.len(), t.iter().map(|r| r[4]).collect::<HashSet<_>>().len()), (4, 4), "prova {prova} piano {p}");
                    assert!(t.iter().all(|r| TALISMANI.contains(&r[1]) && r[2] == PREZZI[p] && r[6] & 0xffff == 1));
                    dati.extend(t.iter().map(|r| r[1]));
                    for r in si_vede.iter().filter(|r| tipo(r) == OGGETTO) {
                        let finisce = r[1] == 700 || r[1] == 10100;
                        assert_eq!((r[6] & 0xffff != 0xffff, r[4] != 0), (finisce, finisce));
                    }
                    let armi: Vec<_> = si_vede.iter().filter(|r| tipo(r) == ARMA).collect();
                    assert_eq!(armi.len(), 16);
                    if p == 2 {
                        let nuove: Vec<_> = armi.iter().filter(|r| r[2] == PREZZO_ARMI).collect();
                        assert_eq!(nuove.len(), 13);
                        assert_eq!(nuove.iter().map(|r| r[1]).collect::<HashSet<_>>().len(), 13);
                        assert!(nuove.iter().all(|r| r[1] % 1000 >= 9 && r[4] >= LIBERI + 20));
                    }
                }
            }
            // in tutta la torre dodici talismani diversi
            assert_eq!(dati.len(), 12);
        }
        assert_eq!(TALISMANI.iter().collect::<HashSet<_>>().len(), 60);
        assert_eq!(da_byte(&a_byte(&v[0].1)), v[0].1);
        let py = include_str!("../../strumenti/crea_boss_rush.py");
        assert!(py.contains("SCAFFALI = ((3000, 3499), (1000, 1499), (5000, 5499))"));
    }
    /// PARAM: gli scaffali veri del gioco. A ogni giro ogni mercante ha quattro talismani e le sue armi, il terzo solo armi buone.
    #[test]
    fn scaffali_del_gioco() {
        let Ok(dove) = std::env::var("PARAM") else { return };
        let (negozio, pronte) = (crate::boss::prove::righe(&dove, "base", "ShopLineupParam"), crate::boss::prove::righe(&dove, "base", "EquipParamCustomWeapon"));
        let mut v: Vec<(i32, Riga)> = negozio.iter().filter(|(n, _)| SCAFFALI.iter().any(|s| (*s..s + LUNGO).contains(n))).map(|(n, b)| (*n, da_byte(b))).collect();
        v.sort_by_key(|r| r.0);
        let quante = |t| v.iter().filter(|r| tipo(&r.1) == t).count();
        assert_eq!((quante(ARMA), quante(TALISMANO)), (735, 7));
        // gli interruttori che usiamo in piu' non li usa nessuno
        assert!(negozio.values().map(|b| da_byte(b)).all(|r| ![r[4], r[5]].iter().any(|f| (LIBERI..LIBERI + 100).contains(f))));
        let classe = |n: i32| pronte.get(&n).map(|b| i32::from_le_bytes(b[4..8].try_into().unwrap()) / 1_000_000);
        for prova in 0..200 {
            let tutte: std::collections::BTreeMap<i32, Riga> = v.iter().copied().chain(merce(&v, classe, dado(prova))).collect();
            for (p, s) in SCAFFALI.into_iter().enumerate() {
                for g in 0..21 {
                    let si_vede: Vec<&Riga> = tutte.range(s..s + LUNGO).map(|x| x.1).filter(|r| r[5] < 90000 || r[5] == 90000 + g).collect();
                    let t: Vec<i32> = si_vede.iter().filter(|r| tipo(r) == TALISMANO).map(|r| r[14]).collect();
                    assert_eq!((t.len(), t.iter().collect::<HashSet<_>>().len()), (4, 4), "piano {p} giro {g}");
                    let armi: Vec<_> = si_vede.iter().filter(|r| tipo(r) == ARMA).collect();
                    assert_eq!(armi.len(), [7, 14, 14][p]);
                    if p == 2 {
                        assert!(armi.iter().all(|r| r[2] == PREZZO_ARMI));
                        assert_eq!(armi.iter().map(|r| classe(r[1])).collect::<HashSet<_>>().len(), 14, "una per tipo");
                    }
                    // ogni cosa che finisce ha il suo interruttore
                    let finiscono: Vec<i32> = si_vede.iter().map(|r| r[4]).filter(|f| *f > 0).collect();
                    assert_eq!(finiscono.iter().collect::<HashSet<_>>().len(), finiscono.len(), "piano {p} giro {g}");
                }
            }
        }
    }
}
