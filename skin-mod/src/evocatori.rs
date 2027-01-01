//! I boss che nel gioco hanno eventi loro: chi evoca, chi si trasforma, chi muore solo se glielo dice un evento. Qui i loro gregari
//! prendono i posti liberi della mappa (strumenti/evocatori.py, che scrive anche gli eventi) e gli eventi sanno chi sono; quelli dei
//! boss che non ci sono restano spenti.
use crate::boss::{cambia_modello, metti, metti_mostro, parola, parte_di, sezione, u32_, u64_, Dove, Voce};
use std::sync::OnceLock;

/// Gli stessi numeri di strumenti/evocatori.py.
const PRIMO_EVENTO: u32 = 13202700;
const A_BOSS: u32 = 20;
const NIENTE: u32 = 13202699;
const SEGNAPOSTO: u32 = 990001000;
const PRIMO_POSTO: u32 = 13200720;
const POSTI: usize = 24;
const PRIMA_COPIA: u32 = 9100;
const MODELLI: [&str; 8] = ["c3000", "c3020", "c4100", "c4101", "c4110", "c3660", "c3661", "c4080"];

struct Gregario {
    chi: (&'static str, i32, i32),
    /// Di lato, avanti, in alto: da dove sta il boss, girato come lui, o dal centro dell'arena.
    dove: [f32; 3],
    dal_centro: bool,
}
struct Boss {
    id: u32,
    gregari: Vec<Gregario>,
}
fn elenco() -> &'static [Boss] {
    static T: OnceLock<Vec<Boss>> = OnceLock::new();
    T.get_or_init(|| {
        let mut r: Vec<Boss> = vec![];
        for x in include_str!("../../strumenti/evocatori.txt").lines() {
            let v: Vec<&'static str> = x.split('#').next().unwrap_or("").split_whitespace().collect();
            match v[..] {
                ["boss", id] => r.push(Boss { id: id.parse().unwrap_or(0), gregari: vec![] }),
                [come, modello, mente, scheda, x, z, y] => {
                    let (Ok(mente), Ok(scheda), Some(b)) = (mente.parse(), scheda.parse(), r.last_mut()) else { continue };
                    let dove = [x, z, y].map(|n| n.parse().unwrap_or(0.0));
                    b.gregari.push(Gregario { chi: (modello, mente, scheda), dove, dal_centro: come == "attorno" });
                }
                _ => {}
            }
        }
        r
    })
}
/// Chi di questa serie ha eventi suoi: numero nell'elenco, posto nella serie, primo posto dei suoi gregari. Chi non ci sta coi
/// suoi (capita solo scegliendo a mano) resta senza.
fn chi_c_e(serie: &[&Voce]) -> Vec<(usize, usize, usize)> {
    let suoi: Vec<&str> = serie.iter().filter_map(|v| if let Dove::Colosseo(m, ..) = v.dove { Some(m) } else { None }).collect();
    let (mut liberi, mut nuovi, mut r) = (MODELLI.iter().filter(|m| !suoi.contains(m)).count(), vec![], vec![]);
    let mut presi = 0;
    for (k, b) in elenco().iter().enumerate() {
        let Some(posto) = serie.iter().position(|v| v.id == b.id) else { continue };
        let mut altri: Vec<&str> = b.gregari.iter().map(|g| g.chi.0).filter(|m| !suoi.contains(m) && !nuovi.contains(m)).collect();
        altri.sort();
        altri.dedup();
        if presi + b.gregari.len() > POSTI || altri.len() > liberi {
            continue;
        }
        liberi -= altri.len();
        nuovi.extend(altri);
        r.push((k, posto, presi));
        presi += b.gregari.len();
    }
    r
}
/// Le menti dei gregari di questa serie: anche a loro si toglie il guinzaglio.
pub fn menti(serie: &[&Voce]) -> Vec<i32> {
    let mut r: Vec<i32> = chi_c_e(serie).iter().flat_map(|(k, ..)| elenco()[*k].gregari.iter().map(|g| g.chi.1)).filter(|m| *m > 1).collect();
    r.sort();
    r.dedup();
    r
}
fn decimale(m: &[u8], o: usize) -> Option<f32> {
    u32_(m, o).map(f32::from_bits)
}
/// I gregari al loro posto. `boss`: i numeri dei posti dei boss, nell'ordine della serie. Quanti sono; zero anche se la mappa e'
/// quella di prima, senza posti per loro.
pub fn mappa(m: &mut [u8], serie: &[&Voce], boss: &[u32]) -> Option<usize> {
    if parte_di(m, PRIMO_POSTO).is_none() {
        return Some(0);
    }
    let modelli = sezione(m, "MODEL_PARAM_ST")?;
    let nomi = |m: &[u8]| modelli.iter().map(|o| parola(m, o + u64_(m, *o)?)).collect::<Option<Vec<_>>>();
    let mut usati = boss.iter().map(|b| Some(u32_(m, parte_di(m, *b)? + 0x14)? as usize)).collect::<Option<Vec<_>>>()?;
    let segnaposti: Vec<usize> = nomi(m)?.iter().enumerate().filter(|(_, n)| MODELLI.contains(&n.as_str())).map(|(k, _)| k).collect();
    let mut quanti = 0;
    for (k, posto, primo) in chi_c_e(serie) {
        let b = parte_di(m, *boss.get(posto)?)?;
        let [x, y, z, giro] = [32, 36, 40, 48].map(|o| decimale(m, b + o));
        let (x, y, z, giro) = (x?, y?, z?, giro?.to_radians());
        for (j, g) in elenco()[k].gregari.iter().enumerate() {
            let quale = match nomi(m)?.iter().position(|n| n == g.chi.0) {
                Some(q) => q,
                None => {
                    // i segnaposto che servono a un altro gregario non sono liberi: hanno gia' il nome giusto
                    let servono = |n: &str| chi_c_e(serie).iter().any(|(k, ..)| elenco()[*k].gregari.iter().any(|g| g.chi.0 == n));
                    let ora = nomi(m)?;
                    let q = *segnaposti.iter().find(|q| !usati.contains(q) && !servono(&ora[**q]))?;
                    cambia_modello(m, modelli[q], g.chi.0)?;
                    q
                }
            };
            usati.push(quale);
            let n = primo + j;
            let parte = parte_di(m, PRIMO_POSTO + n as u32)?;
            metti_mostro(m, parte, PRIMA_COPIA + n as u32, quale, g.chi)?;
            let [lato, avanti, su] = g.dove;
            let (px, pz) = if g.dal_centro { (lato, avanti) } else { (x + lato * giro.cos() + avanti * giro.sin(), z - lato * giro.sin() + avanti * giro.cos()) };
            for (o, v) in [(32, px), (36, y + su), (40, pz), (48, giro.to_degrees())] {
                metti(m, parte + o, v.to_bits())?;
            }
            quanti += 1;
        }
    }
    Some(quanti)
}
/// Negli eventi, al posto dei segnaposto i boss e i gregari veri; quelli di chi non c'e' puntano a un evento vuoto.
pub fn eventi(d: &mut [u8], serie: &[&Voce], boss: &[u32]) -> Option<()> {
    let (l_arg, o_arg) = (u64_(d, 16 + 8 * 12)?, u64_(d, 16 + 8 * 13)?);
    let ci_sono = chi_c_e(serie);
    for o in (o_arg..o_arg + l_arg).step_by(4) {
        let Some(n) = u32_(d, o) else { continue };
        let di = |primo: u32| n.checked_sub(primo).map(|x| ((x / A_BOSS) as usize, x % A_BOSS)).filter(|x| x.0 < elenco().len());
        if let Some((k, _)) = di(PRIMO_EVENTO) {
            if !ci_sono.iter().any(|c| c.0 == k) {
                metti(d, o, NIENTE)?;
            }
        } else if let Some((k, chi)) = di(SEGNAPOSTO) {
            if let Some((_, posto, primo)) = ci_sono.iter().find(|c| c.0 == k) {
                metti(d, o, if chi == 0 { *boss.get(*posto)? } else { PRIMO_POSTO + *primo as u32 + chi - 1 })?;
            }
        }
    }
    Some(())
}

#[cfg(test)]
pub mod prove {
    use super::*;
    use crate::boss::da_serie;
    fn serie(v: &[u32]) -> Vec<&'static Voce> {
        v.iter().map(|id| da_serie(*id).unwrap()).collect()
    }
    /// Mente e scheda dei gregari di quel boss.
    pub fn gregari(boss: u32) -> Vec<(i32, i32)> {
        elenco().iter().filter(|b| b.id == boss).flat_map(|b| b.gregari.iter().map(|g| (g.chi.1, g.chi.2))).collect()
    }
    pub fn tutti() -> Vec<&'static Voce> {
        elenco().iter().map(|b| da_serie(b.id).unwrap()).collect()
    }
    /// Tutti quelli dell'elenco, tre o quattro alla volta, in posti sempre diversi.
    pub fn serie_piene() -> Vec<Vec<&'static Voce>> {
        let senza_eventi = |v: &&'static Voce| matches!(v.dove, Dove::Colosseo(m, ..) if !MODELLI.contains(&m)) && !elenco().iter().any(|b| b.id == v.id);
        let (t, altri) = (tutti(), crate::boss::tabella().iter().filter(senza_eventi).step_by(7).take(6).collect::<Vec<_>>());
        (0..t.len()).map(|k| {
            let mut altri = altri.iter();
            (0..9).map(|j| if j % 3 == k % 3 { t[(k + j) % t.len()] } else { altri.next().unwrap() }).collect()
        }).collect()
    }
    /// Nei file scritti per questa serie: ogni gregario col suo modello, vicino al suo boss e su quel piano; ogni evento acceso ha dentro
    /// solo gente che c'e'.
    pub fn al_loro_posto(m: &[u8], e: &[u8], serie: &[&Voce], boss: &[u32]) {
        let modelli = sezione(m, "MODEL_PARAM_ST").unwrap();
        let nome = |o: usize| parola(m, o + u64_(m, o).unwrap()).unwrap();
        let dove = |p: usize| [32, 36, 40].map(|o| decimale(m, p + o).unwrap());
        let ci_sono = chi_c_e(serie);
        let attesi = serie.iter().enumerate().filter(|(k, v)| elenco().iter().any(|b| b.id == v.id) && serie.iter().position(|x| x.id == v.id) == Some(*k)).count();
        assert!(ci_sono.len() == attesi || serie.iter().filter(|v| elenco().iter().any(|b| b.id == v.id && b.gregari.len() > 5)).count() > 2, "{ci_sono:?}");
        let numeri: Vec<u32> = e.chunks_exact(4).map(|x| u32::from_le_bytes(x.try_into().unwrap())).collect();
        for (k, posto, primo) in &ci_sono {
            let del_boss = dove(parte_di(m, boss[*posto]).unwrap());
            for (j, g) in elenco()[*k].gregari.iter().enumerate() {
                let chi = PRIMO_POSTO + (primo + j) as u32;
                let p = parte_di(m, chi).unwrap();
                let (modello, dati) = (nome(modelli[u32_(m, p + 0x14).unwrap() as usize]), p + u64_(m, p + 0x68).unwrap());
                assert_eq!((nome(p), modello.as_str()), (format!("{}_{}", g.chi.0, PRIMA_COPIA as usize + primo + j), g.chi.0));
                assert_eq!((u32_(m, dati + 8), u32_(m, dati + 12)), (Some(g.chi.1 as u32), Some(g.chi.2 as u32)));
                let [x, y, z] = dove(p);
                assert!(x.hypot(z) < 29.0 && (0.0..13.0).contains(&(y - del_boss[1] + 0.01)), "{} {:?} {del_boss:?}", elenco()[*k].id, [x, y, z]);
                assert!(numeri.contains(&chi));
            }
            let suo = PRIMO_EVENTO + A_BOSS * *k as u32;
            assert!(numeri.iter().filter(|n| **n == suo).count() == 2 && !numeri.contains(&(SEGNAPOSTO + A_BOSS * *k as u32)));
        }
        // il numero dell'evento sta anche nel suo indice: chi non c'e' ha solo quello
        for k in (0..elenco().len()).filter(|k| !ci_sono.iter().any(|c| c.0 == *k)) {
            assert_eq!(numeri.iter().filter(|n| **n == PRIMO_EVENTO + A_BOSS * k as u32).count(), 1);
        }
    }
    /// L'elenco si legge tutto, i boss sono del catalogo, e i numeri sono gli stessi di chi scrive gli eventi.
    #[test]
    fn elenco_intero() {
        let righe = |c: &str| include_str!("../../strumenti/evocatori.txt").lines().filter(|r| r.starts_with(c)).count();
        assert_eq!(elenco().len(), righe("boss "));
        assert_eq!(elenco().iter().map(|b| b.gregari.len()).sum::<usize>(), righe("gregario ") + righe("attorno "));
        assert!(elenco().iter().all(|b| da_serie(b.id).is_some() && b.gregari.len() < A_BOSS as usize && b.gregari.iter().all(|g| g.chi.0.len() == 5)));
        let py = include_str!("../../strumenti/evocatori.py");
        assert!(py.contains("13202700, 20, 13202699,") && py.contains("990001000, 13200720, 24"));
        assert!(MODELLI.iter().all(|m| py.contains(&format!("'{m}'"))));
    }
    /// Un piano pieno di gente che evoca ci sta; chi non ci sta resta senza e gli altri no.
    #[test]
    fn posti() {
        let s = serie(&[904580600, 903471000, 904130700, 905860000, 903050500, 904680603]);
        let c = chi_c_e(&s);
        assert_eq!(c.iter().map(|x| (elenco()[x.0].id, x.1, x.2)).collect::<Vec<_>>(), [(903050500, 4, 0), (904130700, 2, 2), (904580600, 0, 11)]);
        let troppi = serie(&[905312000, 904130700, 903050600]);
        assert_eq!(chi_c_e(&troppi).len(), 2);
        assert!(menti(&s).contains(&41000020) && !menti(&s).contains(&1) && menti(&serie(&[903471000])).is_empty());
    }
}
