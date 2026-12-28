//! Capelli, barba, ciglia e sopracciglia: quasi mai hanno una texture di colore, la tinta e' un numero del materiale.
use crate::{colore::Rgb, gioco::*, parti::testo};

pub const CHIAVI: [(&str, &str); 4] = [("@capelli", "Capelli (tinta)"), ("@barba", "Barba (tinta)"), ("@sopracciglia", "Sopracciglia"), ("@ciglia", "Ciglia")];

fn chiave(materiale: &str) -> &'static str {
    let n = materiale.to_lowercase();
    if n.contains("eyelash") {
        "@ciglia"
    } else if n.contains("eyebrow") {
        "@sopracciglia"
    } else if n.contains("beard") {
        "@barba"
    } else {
        "@capelli"
    }
}
/// Il parametro che da' la tinta, secondo il tipo di materiale.
fn di_tinta(tipo: &str, parametro: &str) -> bool {
    parametro.ends_with(if tipo.contains("[ChrCustomize]") { "snp_0_color_4" } else { "snp_0_color_0" })
}
pub struct Tinta {
    pub chiave: &'static str,
    /// Dove la legge la scheda video, gia' lineare: il gioco la prepara una volta sola al caricamento.
    dove: usize,
    /// Quella del file, come la scrive chi ha fatto il modello.
    originale: [f32; 3],
}
pub fn trova(modello: usize) -> Vec<Tinta> {
    let mut v: Vec<Tinta> = vec![];
    for dati in crate::parti::dati_dei_pezzi(modello) {
        let (da, a) = (leggi(dati + 0x348), leggi(dati + 0x350));
        if da == 0 || a <= da || a - da > 0x800 {
            continue;
        }
        for e in blocco(da, (a - da) / 8) {
            let m = leggi(e + 8);
            if leggi(m) != rva(0x2ffb340) {
                continue;
            }
            let tipo = testo(leggi(m + 0x50));
            if !tipo.contains("Hair") {
                continue;
            }
            let quale = chiave(&testo(leggi(m + 0x20)));
            let (pa, pz) = (leggi(m + 0x108), leggi(m + 0x110));
            if pa == 0 || pz <= pa || pz - pa > 0x400 {
                continue;
            }
            // blocco delle costanti: +8 i valori, +0x18 quanti gruppi di quattro
            let costanti = leggi(m + 0x1a0);
            if leggi(costanti) != rva(0x3121210) || leggi(costanti + 8) == 0 {
                continue;
            }
            for p in blocco(pa, (pz - pa) / 8) {
                if leggi(p) == rva(0x3124b10) && di_tinta(&tipo, &testo(leggi(leggi(p + 8)))) {
                    let posto = leggi(p + 0x10) & 0xffff_ffff;
                    let dove = leggi(costanti + 8) + posto * 16;
                    if posto < leggi(costanti + 0x18) & 0xffff_ffff && !v.iter().any(|x| x.dove == dove) {
                        v.push(Tinta { chiave: quale, dove, originale: tre(p + 0x40) });
                    }
                }
            }
        }
    }
    v
}
fn tre(a: usize) -> [f32; 3] {
    let (x, y) = (leggi(a) as u64, leggi(a + 8) as u64);
    [f32::from_bits(x as u32), f32::from_bits((x >> 32) as u32), f32::from_bits(y as u32)]
}
fn lineare(c: [f32; 3]) -> [f32; 3] {
    c.map(|x| x.max(0.0).powf(2.2))
}
/// Porta i capelli del modello ai colori voluti; None = com'erano nel file. Dice quanti ne ha cambiati.
pub fn porta(modello: usize, colore: impl Fn(&str) -> Option<Rgb>, fatti: &mut std::collections::BTreeSet<usize>) -> usize {
    let mut n = 0;
    for Tinta { chiave, dove, originale } in trova(modello) {
        // due giocatori con la stessa skin condividono il materiale: vale il primo
        if !fatti.insert(dove) {
            continue;
        }
        let voluto = lineare(colore(chiave).map_or(originale, |c| c.map(|x| x as f32 / 255.0)));
        if voluto.iter().all(|x| x.is_finite()) && tre(dove).iter().zip(voluto).any(|(a, b)| (a - b).abs() > 1e-3) {
            unsafe { (dove as *mut [f32; 3]).write_unaligned(voluto) };
            n += 1;
        }
    }
    n
}
#[cfg(test)]
#[test]
fn quale_parte() {
    for (m, k) in [("P[BD_M_5030]_hair_alph", "@capelli"), ("P[BD_M_5080]_PC_Beard", "@barba"), ("P[BD_M_5030]_Eyebrow_Base", "@sopracciglia"), ("P[BD_M_5030]_Eyelash_Plane", "@ciglia")] {
        assert_eq!(chiave(m), k);
    }
    // valori letti nel gioco: file e blocco delle costanti della stessa skin
    for (a, b) in lineare([0.742, 0.662, 0.585]).iter().zip([0.519, 0.403, 0.307]) {
        assert!((a - b).abs() < 2e-3);
    }
    assert!(di_tinta("C[Hair][ChrCustomize]", "C_Hair__ChrCustomize__snp_0_color_4") && !di_tinta("C[Hair][ChrCustomize]", "x_snp_0_color_0"));
    assert!(di_tinta("C[c5130]_Hair", "C_c5130__Hair_snp_0_color_0") && !di_tinta("C[c5130]_Hair", "C_c5130__Hair_snp_0_color_2"));
}
