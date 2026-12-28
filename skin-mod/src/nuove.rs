//! Skin in piu' nello specchio: riga dell'elenco -> oggetto -> aspetto -> pezzi -> file parts/bd_m_NNNN.
use crate::{scrivi, tabelle::*};

pub struct Skin {
    /// 0..9, nell'ordine del gioco.
    pub eroe: i32,
    /// Posto libero dopo le skin originali: 0..2.
    pub posto: i32,
    pub modello: u16,
}
fn scrivi_i32(d: &mut [u8], o: usize, v: i32) {
    d[o..o + 4].copy_from_slice(&v.to_le_bytes());
}
type Righe = Vec<(i32, Vec<u8>)>;
/// Le righe nuove si ricavano da quelle della prima skin dello stesso personaggio.
fn righe(s: &Skin, t: &[Vec<u8>; 4]) -> Option<[Righe; 4]> {
    let e = s.eroe;
    let elenco = if e < 8 { 11100 + 100 * e } else { 11900 + 50 * (e - 8) };
    let (sk, pezzo) = (7 + s.posto, 5_000_000 + 1000 * e);
    let nuovo = 5_070_000 + 1000 * (e + 10 * s.posto);
    let nuovo = if nuovo >= 5_078_000 { nuovo + 100_000 } else { nuovo };
    let (oggetto, aspetto) = (40000 + 100 * e + 10 * sk, 50091 + 100 * e + s.posto); // 50570 e' gia' del gioco
    let mut n = riga(&t[0], elenco)?;
    scrivi_i32(&mut n, 4, oggetto);
    scrivi_i32(&mut n, 8, 0);
    // senza questi due, vale come la skin copiata: se la si possiede gia', lo specchio nasconde anche la nuova
    scrivi_i32(&mut n, 0x10, 0);
    scrivi_i32(&mut n, 0x14, 0);
    let mut o = riga(&t[1], 40000 + 100 * e + 50)?;
    scrivi_i32(&mut o, 0x20, oggetto);
    scrivi_i32(&mut o, 0xa8, aspetto);
    let mut a = riga(&t[2], 50000 + 100 * e)?;
    let mut p = vec![];
    for i in 0..4 {
        let mut x = riga(&t[3], pezzo + 100 * i)?;
        if x[0xa4] != 0 || x[0xa5] != 0 {
            x[0xa4..0xa6].copy_from_slice(&s.modello.to_le_bytes());
        }
        p.push((nuovo + 100 * i, x));
        scrivi_i32(&mut a, 0x1c + 4 * i as usize, nuovo + 100 * i);
    }
    Some([vec![(elenco + 40 + 10 * s.posto, n)], vec![(oggetto, o)], vec![(aspetto, a)], p])
}
/// Aspetta che il gioco carichi le tabelle, poi aggiunge tutte le skin in una volta: prima i pezzi, per ultimo l'elenco.
pub fn avvia(skin: Vec<Skin>) {
    if skin.is_empty() {
        return;
    }
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_millis(300));
        let q = [NEGOZIO, OGGETTI, ASPETTI, PEZZI];
        let Some(t) = q.iter().map(|x| copia_di(*x)).collect::<Option<Vec<_>>>() else { continue };
        let t: [Vec<u8>; 4] = t.try_into().unwrap();
        let mut tutte: [Righe; 4] = Default::default();
        for s in &skin {
            match righe(s, &t) {
                Some(r) => tutte.iter_mut().zip(r).for_each(|(a, b)| a.extend(b)),
                None => scrivi(&format!("[nuove] righe mancanti per personaggio {}", s.eroe)),
            }
        }
        // prima si controllano tutte: mai un elenco che porta a righe mancanti
        let ok = (0..4).all(|i| unisci(&t[i], &tutte[i]).is_some()) && (0..4).rev().all(|i| installa(q[i], &tutte[i]));
        scrivi(&format!("[nuove] {} skin in piu': {}", skin.len(), if ok { "aggiunte" } else { "tabelle rifiutate" }));
        return;
    });
}
/// `skin_nuove.txt`: una skin per riga, `personaggio posto modello`.
pub fn da_testo(t: &str) -> Vec<Skin> {
    let mut v: Vec<Skin> = vec![];
    for l in t.lines() {
        let n: Vec<i32> = l.split_whitespace().map_while(|x| x.parse().ok()).collect();
        if let [eroe @ 0..=9, posto @ 0..=2, m @ 1..=65535] = n[..] {
            if !v.iter().any(|s| s.eroe == eroe && s.posto == posto) {
                v.push(Skin { eroe, posto, modello: m as u16 });
            }
        }
    }
    v
}

#[cfg(test)]
mod prove {
    #[test]
    fn legge_elenco() {
        let v = super::da_testo("2 0 7190\n# nota\n2 0 7191\n12 0 5\n5 1 7190 nome\n");
        assert_eq!(v.iter().map(|s| (s.eroe, s.posto, s.modello)).collect::<Vec<_>>(), [(2, 0, 7190), (5, 1, 7190)]);
    }
}
