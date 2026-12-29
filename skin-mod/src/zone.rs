//! Zone delle texture: quali punti usa ogni materiale, con nome e gruppo. Dati creati da strumenti/crea_zone.py.
use crate::colore::{da_hex, distanza, sfumatura, Rgb};
use std::{collections::HashMap, sync::OnceLock};

/// Lato della mappa delle zone, qualunque sia la misura della texture.
pub const LATO: usize = 512;
pub struct Zona {
    pub nome: &'static str,
    /// P pelle, H capelli, V vestiti, C cuoio, M armatura, A accessori, W armi, B abilita', Z bestia, R rune, S sangue
    pub gruppo: char,
    /// Di che e' fatta, per distinguere due zone con lo stesso nome.
    pub fatta: &'static str,
    /// Quante volte il materiale del gioco schiarisce la texture qui: il colore scelto si scurisce altrettanto.
    pub forza: f32,
    /// Colore che domina nella zona: diventa quello scelto, gli altri restano diversi come prima.
    pub medio: Option<Rgb>,
    /// Altri colori ben diversi nella stessa zona (ricami, borchie, bordi). Il posto e' il numero dopo ~ nei colori salvati.
    pub dettagli: [Option<Dettaglio>; PER_ZONA - 1],
}
/// Colori di una zona: il pezzo e quattro dettagli.
pub const PER_ZONA: usize = 5;
#[derive(Clone, Copy)]
pub struct Dettaglio {
    pub colore: Rgb,
    /// Finche' non si sceglie prende la tinta di un altro colore della zona (0 = il pezzo); None = resta com'era.
    pub segue: Option<usize>,
    /// Solo un'ombra del pezzo: lo segue sempre e non si elenca.
    pub ombra: bool,
    /// Il disegno di questa skin qui ha un altro colore rispetto a quella di base (fodera bianca invece che nera):
    /// prende la tinta che nella base avrebbe questo.
    pub come: Option<Rgb>,
}
pub struct Trama {
    pub zone: Vec<Zona>,
    dove: Option<usize>,
    /// Le zone non hanno un bordo netto: per ognuna c'e' un disegno di quanto conta in ogni punto (strumenti/crea_bestia.py).
    morbida: bool,
}
static TESTO: &str = include_str!("../dati/zone.txt");
static MAPPE: &[u8] = include_bytes!("../dati/zone.bin");

#[cfg(not(test))]
fn testo() -> &'static str {
    TESTO
}
#[cfg(not(test))]
fn mappe() -> &'static [u8] {
    MAPPE
}
/// Nelle prove ZONE = cartella con altri zone.txt e zone.bin.
#[cfg(test)]
fn testo() -> &'static str {
    std::env::var("ZONE").ok().map_or(TESTO, |d| Box::leak(std::fs::read_to_string(d + "/zone.txt").unwrap().into_boxed_str()))
}
#[cfg(test)]
fn mappe() -> &'static [u8] {
    static M: OnceLock<&'static [u8]> = OnceLock::new();
    M.get_or_init(|| std::env::var("ZONE").ok().map_or(MAPPE, |d| Box::leak(std::fs::read(d + "/zone.bin").unwrap().into_boxed_slice())))
}

fn tutte() -> &'static HashMap<&'static str, Trama> {
    static T: OnceLock<HashMap<&'static str, Trama>> = OnceLock::new();
    T.get_or_init(|| {
        testo()
            .lines()
            .filter_map(|r| {
                let mut x = r.split('\t');
                let (nome, d) = (x.next()?, x.next()?);
                let (dove, morbida) = (d.trim_end_matches('s').parse().ok(), d.ends_with('s'));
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
                    let forza = g.get(2..).and_then(|x| x.parse().ok()).unwrap_or(1.0);
                    let (gruppo, medio) = (g.chars().next()?, da_hex(y.next()?));
                    // sulla pelle il dettaglio scuro sono occhi e sopracciglia: non si schiariscono col viso
                    let ombra = |c: Rgb| gruppo != 'P' && medio.is_some_and(|m| sfumatura(m, c));
                    let mut dettagli: [Option<Dettaglio>; PER_ZONA - 1] = [None; PER_ZONA - 1];
                    // i primi due posti sono di chi ha solo il colore, gli ultimi due di chi ha davanti un + o un =
                    let (mut suoi, mut segue) = (0..2, 2..PER_ZONA - 1);
                    for d in y {
                        let piu = d.strip_prefix('+');
                        if let Some((bianco, nero)) = d.strip_prefix('=').and_then(|d| d.split_once(':')) {
                            if let (Some(colore), Some(i)) = (da_hex(bianco), segue.next()) {
                                dettagli[i] = Some(Dettaglio { colore, segue: Some(0), ombra: true, come: da_hex(nero) });
                            }
                        } else if let (Some(colore), Some(i)) = (da_hex(piu.unwrap_or(d)), if piu.is_some() { segue.next() } else { suoi.next() }) {
                            let ombra = piu.is_none() && ombra(colore);
                            // aggiunti dopo: chi non li ha scelti deve vedere quello che vedeva quando non c'erano
                            let vicino = || (0..3).filter_map(|j| Some((j, if j == 0 { medio? } else { dettagli[j - 1]?.colore }))).min_by(|a, b| distanza(a.1, colore).total_cmp(&distanza(b.1, colore))).map_or(0, |x| x.0);
                            let segue = if ombra { Some(0) } else { piu.map(|_| vicino()) };
                            dettagli[i] = Some(Dettaglio { colore, segue, ombra, come: None });
                        }
                    }
                    Some(Zona { nome, gruppo, fatta, forza, medio, dettagli })
                });
                Some((nome, Trama { zone: zone.collect(), dove, morbida }))
            })
            .collect()
    })
}
/// Nome senza maiuscole, come BD_M_5000_a.
pub fn di(texture: &str) -> Option<&'static Trama> {
    tutte().get(texture.to_lowercase().as_str())
}
impl Trama {
    /// La zona delle macchie di sangue: non e' un posto della texture, copre un po' di tutte le altre.
    pub fn sangue(&self) -> Option<usize> {
        self.zone.iter().position(|z| z.gruppo == 'S')
    }
    /// Quanto conta ogni zona in ogni punto, da 0 a 255, una zona dopo l'altra; dove la somma non arriva a 255 resta l'originale.
    pub fn pesi(&self) -> Option<Vec<u8>> {
        let mut d = mappe().get(self.dove.filter(|_| self.morbida)?..)?.iter().copied();
        let quanti = self.zone.len() * LATO * LATO;
        let mut v: Vec<u8> = Vec::with_capacity(quanti);
        while v.len() < quanti {
            let (p, n) = (d.next()?, d.next()?);
            v.resize(v.len() + n as usize, (p as u32 * 255 / 31) as u8);
        }
        (v.len() == quanti).then_some(v)
    }
    /// Numero della zona di ogni punto, riga per riga; None se la texture e' tutta una zona.
    pub fn mappa(&self) -> Option<Vec<u8>> {
        if let Some(p) = self.pesi() {
            // la zona che conta di piu'
            let quanto = |z: usize, i: usize| p[z * LATO * LATO + i];
            return Some((0..LATO * LATO).map(|i| (0..self.zone.len()).rev().max_by_key(|z| quanto(*z, i)).unwrap() as u8).collect());
        }
        let mut d = mappe().get(self.dove?..)?.iter().copied();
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
        assert!(t.zone.iter().all(|z| "PHVCMAWBZRS".contains(z.gruppo) && !z.nome.is_empty()), "{n}");
        assert_eq!(t.zone.len() > 1, t.dove.is_some(), "{n}");
        if t.dove.is_some() {
            divise += 1;
            let m = t.mappa().unwrap_or_else(|| panic!("mappa rovinata: {n}"));
            if t.morbida {
                let p = t.pesi().unwrap();
                assert!((0..LATO * LATO).all(|i| (0..t.zone.len()).map(|z| p[z * LATO * LATO + i] as u32).sum::<u32>() <= 255 + 9 * t.zone.len() as u32), "{n}: pesi oltre il pieno");
            }
            for i in 0..t.zone.len() {
                assert_eq!(m.iter().any(|x| *x as usize == i), t.sangue() != Some(i), "{n}: zona {i} assente");
            }
            assert!(m.iter().all(|x| (*x as usize) < t.zone.len()), "{n}");
        }
    }
    assert!(tutte().values().flat_map(|t| &t.zone).filter(|z| z.dettagli.iter().flatten().any(|d| !d.ombra)).count() > 50);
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
