//! Zone delle texture: quali punti usa ogni materiale, con nome e gruppo. Dati creati da strumenti/crea_zone.py.
use crate::colore::{da_hex, Rgb};
use std::{collections::HashMap, sync::OnceLock};

/// Lato della mappa delle zone, qualunque sia la misura della texture.
pub const LATO: usize = 512;
pub struct Zona {
    pub nome: &'static str,
    /// P pelle, H capelli, V vestiti, C cuoio, M armatura, A accessori, W armi, B abilita'
    pub gruppo: char,
    /// Di che e' fatta, per distinguere due zone con lo stesso nome.
    pub fatta: &'static str,
    /// Colore che domina nella zona: diventa quello scelto, gli altri restano diversi come prima.
    pub medio: Option<Rgb>,
    /// Altri colori ben diversi nella stessa zona (ricami, borchie, bordi): al massimo due.
    pub dettagli: Vec<Rgb>,
}
pub struct Trama {
    pub zone: Vec<Zona>,
    dove: Option<usize>,
}
static TESTO: &str = include_str!("../dati/zone.txt");
static MAPPE: &[u8] = include_bytes!("../dati/zone.bin");

fn tutte() -> &'static HashMap<&'static str, Trama> {
    static T: OnceLock<HashMap<&'static str, Trama>> = OnceLock::new();
    T.get_or_init(|| {
        TESTO
            .lines()
            .filter_map(|r| {
                let mut x = r.split('\t');
                let (nome, dove) = (x.next()?, x.next()?.parse().ok());
                let zone = x.filter_map(|z| {
                    let mut y = z.split('|');
                    let (nome, g) = (y.next()?, y.next()?);
                    let fatta = match g.chars().nth(1)? {
                        's' => "di stoffa",
                        'c' => "di cuoio",
                        'm' => "di metallo",
                        'g' => "di maglia",
                        'p' => "di pelliccia",
                        _ => "",
                    };
                    Some(Zona { nome, gruppo: g.chars().next()?, fatta, medio: da_hex(y.next()?), dettagli: y.filter_map(da_hex).take(2).collect() })
                });
                Some((nome, Trama { zone: zone.collect(), dove }))
            })
            .collect()
    })
}
/// Nome senza maiuscole, come BD_M_5000_a.
pub fn di(texture: &str) -> Option<&'static Trama> {
    tutte().get(texture.to_lowercase().as_str())
}
impl Trama {
    /// Numero della zona di ogni punto, riga per riga; None se la texture e' tutta una zona.
    pub fn mappa(&self) -> Option<Vec<u8>> {
        let mut d = MAPPE.get(self.dove?..)?.iter().copied();
        let mut v: Vec<u8> = Vec::with_capacity(LATO * LATO);
        while v.len() < LATO * LATO {
            let n = d.next()?;
            if n == 255 {
                // uguale alla riga sopra
                let da = v.len().checked_sub(LATO)?;
                v.extend_from_within(da..);
                continue;
            }
            let prima = v.len();
            for _ in 0..n {
                let (z, a, b) = (d.next()?, d.next()?, d.next()?);
                v.resize(v.len() + u16::from_le_bytes([a, b]) as usize, z);
            }
            if v.len() != prima + LATO {
                return None;
            }
        }
        Some(v)
    }
}
#[cfg(test)]
#[test]
fn zone_leggibili() {
    let mut divise = 0;
    for (n, t) in tutte() {
        assert!((1..=16).contains(&t.zone.len()), "{n}");
        assert!(t.zone.iter().all(|z| "PHVCMAWB".contains(z.gruppo) && !z.nome.is_empty()), "{n}");
        assert_eq!(t.zone.len() > 1, t.dove.is_some(), "{n}");
        if t.dove.is_some() {
            divise += 1;
            let m = t.mappa().unwrap_or_else(|| panic!("mappa rovinata: {n}"));
            for i in 0..t.zone.len() {
                assert!(m.iter().any(|x| *x as usize == i), "{n}: zona {i} assente");
            }
            assert!(m.iter().all(|x| (*x as usize) < t.zone.len()), "{n}");
        }
    }
    assert!(tutte().values().flat_map(|t| &t.zone).filter(|z| !z.dettagli.is_empty()).count() > 100);
    assert!(divise > 40, "{divise}");
    assert!(di("BD_M_5000_a").unwrap().zone.iter().any(|z| z.nome == "Elmo"));
}

/// Chiave di zona salvata con un elenco vecchio, che adesso non esiste piu'.
pub fn sparita(chiave: &str) -> bool {
    let Some((t, z)) = chiave.split_once('#') else { return false };
    let z = z.split('~').next().unwrap();
    di(t).is_some_and(|t| !t.zone.iter().any(|x| z.trim_end_matches(|c: char| c.is_ascii_digit()) == x.nome))
}
/// Come chiamare un dettaglio, dal suo colore.
pub fn nome_colore(c: Rgb) -> &'static str {
    let (h, s, v) = crate::colore::in_hsv(c);
    match (h * 360.0) as u32 {
        _ if v < 0.16 => "neri",
        _ if s < 0.18 => if v < 0.5 { "grigi" } else { "chiari" },
        0..=14 | 345..=360 => "rossi",
        15..=50 => if v < 0.42 { "marroni" } else { "dorati" },
        51..=69 => "gialli",
        70..=164 => "verdi",
        165..=199 => "azzurri",
        200..=259 => "blu",
        _ => "viola",
    }
}
