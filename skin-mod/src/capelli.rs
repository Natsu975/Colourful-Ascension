//! Capelli, barba, ciglia, sopracciglia e i pezzi che usano solo texture comuni a tutti (peli, lacci, cinghie, catene):
//! una texture di colore loro non c'e', la tinta e' un numero del materiale. Anche il riflesso delle stoffe ricche lo e'.
use crate::{colore::Rgb, gioco::*, parti::{self, testo}};

/// Chiave dei colori salvati, nome nella finestra e gruppo.
pub const CHIAVI: [(&str, &str, char); 10] = [
    ("@capelli", "Capelli (tinta)", 'H'),
    ("@barba", "Barba (tinta)", 'H'),
    ("@sopracciglia", "Sopracciglia", 'H'),
    ("@ciglia", "Ciglia", 'H'),
    ("@pelliccia", "Pelliccia (tinta)", 'V'),
    ("@frange", "Frange", 'V'),
    ("@cinghie", "Cinghie", 'C'),
    ("@lacci", "Lacci", 'C'),
    ("@maglia", "Cotta di maglia (tinta)", 'M'),
    ("@catena", "Catena", 'A'),
];
/// Materiali con solo texture comuni: come comincia il nome e di che si tratta.
const COMUNI: [(&str, &str); 22] = [
    ("p[bd_m_5020]_fur", "@pelliccia"),
    ("p[bd_m_5090]_fur", "@sopracciglia"),
    ("p[bd_m_5130]_rope", "@lacci"),
    ("p[bd_m_5140]_legendhair", "@pelliccia"),
    ("p[bd_m_5170]_fur", "@capelli"),
    ("p[bd_m_5190]_fur", "@ciglia"),
    ("p[bd_m_5230]_fur", "@frange"),
    ("p[bd_m_5230]_rope", "@lacci"),
    ("p[bd_m_5280]_eyebrow", "@sopracciglia"),
    ("p[bd_m_5290]_fur", "@sopracciglia"),
    ("p[bd_m_5390]_fur", "@sopracciglia"),
    ("p[bd_m_5510]_belt", "@cinghie"),
    ("p[bd_m_5530]_body_belt", "@cinghie"),
    ("p[bd_m_5540]_chain_armor", "@maglia"),
    ("p[bd_m_5550]_chainsingle", "@catena"),
    ("p[bd_m_5570]_body_belt", "@cinghie"),
    ("p[bd_m_5610]_belt", "@cinghie"),
    ("p[bd_m_5630]_hd_hair", "@capelli"),
    ("p[bd_m_5640]_belt", "@cinghie"),
    ("p[bd_m_5670]_hair", "@capelli"),
    ("p[bd_m_5680]_body_fabric_parts", "@frange"),
    ("p[bd_m_5690]_body_parts", "@frange"),
];
/// Stoffe ricche con un riflesso colorato (velluti, sete): su una veste diventata verde resterebbero macchie blu.
/// Come comincia il nome del materiale, la sua texture e la zona di cui il riflesso segue il colore.
const RIFLESSI: [(&str, &str, &str); 21] = [
    ("p[bd_m_5080]_fabric_rich", "BD_M_5080[_farbric]_a", "Veste"),
    ("p[bd_m_5080]_fabric_cloth", "BD_M_5080[_farbric]_a", "Gonna"),
    ("p[bd_m_5080]_fabric", "BD_M_5080[_farbric]_a", "Busto"),
    ("p[bd_m_5160]_outer", "BD_M_5160[Robe]_a", "Veste"),
    ("p[bd_m_5160]_richfabric", "BD_M_5160[Cape]_a", "Mantello"),
    ("p[bd_m_5180]_fabric_rich", "BD_M_5180[_farbric]_a", "Veste"),
    ("p[bd_m_5200]_mant", "BD_M_5200_darkness[_cloak]_a", "Mantello"),
    ("p[bd_m_5260]_robe", "BD_M_5260[Clothes]_a", "Veste"),
    ("p[bd_m_5360]_outer_cloth", "BD_M_5360_fabric[Others]_a", "Sopragonna"),
    ("p[bd_m_5360]_outer", "BD_M_5360_fabric[Others]_a", "Fascia"),
    ("p[bd_m_5360]_richcape", "BD_M_5360_fabric[Clothes]_a", "Maniche"),
    ("p[bd_m_5380]_fabric_rich", "BD_M_5380[_farbric]_a", "Veste"),
    ("p[bd_m_5380]_fabric_cloth", "BD_M_5380[_farbric]_a", "Gonna"),
    ("p[bd_m_5380]_fabric", "BD_M_5380[_farbric]_a", "Busto"),
    ("p[bd_m_5520]_cloak", "BD_M_5520[cloak]_a", "Mantello"),
    ("p[bd_m_5660]_mantle", "BD_M_5660_a", "Mantello"),
    ("p[bd_m_5680]_body", "BD_M_5680[Body]_a", "Busto"),
    ("p[bd_m_5680]_fabric_cloth", "BD_M_5680[Body]_a", "Mantello"),
    ("p[bd_m_5680]_head", "BD_M_5680[Head]_a", "Copricapo"),
    ("p[bd_m_5690]_body_fabric", "BD_M_5690[Body]_a", "Mantello"),
    ("p[bd_m_5690]_head_fabric", "BD_M_5690[Head]_a", "Elmo"),
];
fn riflesso(tipo: &str, materiale: &str) -> Option<(&'static str, &'static str)> {
    let n = materiale.to_lowercase();
    RIFLESSI.iter().find(|x| tipo.contains("[DetailBlend][Rich]") && n.starts_with(x.0)).map(|x| (x.1, x.2))
}
/// Il riflesso nella tinta della stoffa, forte quanto quello di prima.
fn tinto(originale: [f32; 3], c: Rgb) -> [f32; 3] {
    let c = lineare(c.map(|x| x as f32 / 255.0));
    let piu = c[0].max(c[1]).max(c[2]).max(1e-4);
    let c = c.map(|x| 0.2 + 0.8 * x / piu);
    let quanto = |c: [f32; 3]| 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2] + c[0].max(c[1]).max(c[2]);
    c.map(|x| x * quanto(originale) / quanto(c))
}
/// Di che pezzo e' un materiale; None = ha una texture sua, si colora quella.
fn chiave(tipo: &str, materiale: &str) -> Option<&'static str> {
    let n = materiale.to_lowercase();
    if let Some(x) = COMUNI.iter().find(|x| n.starts_with(x.0)) {
        return Some(x.1);
    }
    tipo.contains("Hair").then(|| {
        if n.contains("eyelash") {
            "@ciglia"
        } else if n.contains("eyebrow") {
            "@sopracciglia"
        } else if n.contains("beard") {
            "@barba"
        } else {
            "@capelli"
        }
    })
}
/// Il parametro che da' la tinta, secondo il tipo di materiale; nelle stoffe ricche quello del riflesso.
fn di_tinta(tipo: &str, parametro: &str) -> bool {
    parametro.ends_with(if tipo.contains("[ChrCustomize]") || tipo.contains("[DetailBlend][Rich]") { "snp_0_color_4" } else { "snp_0_color_0" })
}
/// Quanto moltiplicare un colore scelto perche' si veda proprio quello. Con [ChrCustomize] il numero e' gia' il colore finale;
/// gli altri materiali lo moltiplicano per una texture grigia, che da sola lo farebbe molto piu' scuro.
fn forza(tipo: &str, chiave: &str) -> f32 {
    match tipo {
        _ if tipo.contains("[ChrCustomize]") => 1.0,
        _ if tipo.contains("[c5130]") => 2.5,
        _ if chiave == "@cinghie" => 8.0,
        _ if tipo.contains("Glow") => 1.0,
        _ => 4.0,
    }
}
pub struct Tinta {
    /// Vuota per i riflessi, che non si scelgono: seguono la zona di `stoffa` (texture e nome).
    pub chiave: &'static str,
    stoffa: Option<(&'static str, &'static str)>,
    /// Dove la legge la scheda video, gia' lineare: il gioco la prepara una volta sola al caricamento.
    dove: usize,
    /// Quella che ci mette il gioco.
    originale: [f32; 3],
    forza: f32,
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
            let materiale = testo(leggi(m + 0x20));
            let stoffa = riflesso(&tipo, &materiale);
            let Some(quale) = stoffa.map(|_| "").or_else(|| chiave(&tipo, &materiale)) else { continue };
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
                let voce = leggi(p + 8);
                if leggi(p) == rva(0x3124b10) && di_tinta(&tipo, &testo(leggi(voce))) {
                    let posto = leggi(p + 0x10) & 0xffff_ffff;
                    let dove = leggi(costanti + 8) + posto * 16;
                    if posto < leggi(costanti + 0x18) & 0xffff_ffff && !v.iter().any(|x| x.dove == dove) {
                        let originale = preparata(tre(p + 0x40), leggi(voce + 0x24) & 0xff != 0, f32::from_bits(leggi(p + 0x50) as u32));
                        v.push(Tinta { chiave: quale, stoffa, dove, originale, forza: forza(&tipo, quale) });
                    }
                }
            }
        }
    }
    v
}
/// Il numero come lo calcola il gioco (0x1e812f0): colore del file, reso lineare se il parametro lo chiede, per la sua intensita'.
fn preparata(c: [f32; 3], srgb: bool, intensita: f32) -> [f32; 3] {
    (if srgb { lineare(c) } else { c }).map(|x| x * intensita)
}
fn tre(a: usize) -> [f32; 3] {
    let (x, y) = (leggi(a) as u64, leggi(a + 8) as u64);
    [f32::from_bits(x as u32), f32::from_bits((x >> 32) as u32), f32::from_bits(y as u32)]
}
fn lineare(c: [f32; 3]) -> [f32; 3] {
    c.map(|x| x.max(0.0).powf(2.2))
}
/// Porta i capelli e i riflessi del modello ai colori voluti; None = com'erano nel file. Dice quanti ne ha cambiati.
pub fn porta(modello: usize, colore: impl Fn(&str) -> Option<Rgb>, fatti: &mut std::collections::BTreeSet<usize>) -> usize {
    let mut n = 0;
    for Tinta { chiave, stoffa, dove, originale, forza } in trova(modello) {
        // due giocatori con la stessa skin condividono il materiale: vale il primo
        if !fatti.insert(dove) {
            continue;
        }
        let voluto = match stoffa {
            Some((texture, zona)) => parti::di_zona(texture, zona, &colore).map_or(originale, |c| tinto(originale, c)),
            None => colore(chiave).map_or(originale, |c| preparata(c.map(|x| x as f32 / 255.0), true, forza)),
        };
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
    let hair = "C[Hair][ChrCustomize]";
    for (t, m, k) in [
        (hair, "P[BD_M_5030]_hair_alph", Some("@capelli")), ("C[c5130]_Hair", "P[BD_M_5080]_PC_Beard", Some("@barba")), ("P[ChrCustomize][FaceHair]", "P[BD_M_5030]_Eyebrow_Base", Some("@sopracciglia")), (hair, "P[BD_M_5030]_Eyelash_Plane", Some("@ciglia")),
        // il Giustiziere: capelli e cinghia fatti con texture comuni
        ("C[Fur]", "P[BD_M_5170]_Fur", Some("@capelli")), ("C[Fur]_cloth", "P[BD_M_5670]_Hair_Cloth", Some("@capelli")), ("C[DetailBlend]", "P[BD_M_5570]_Body_Belt", Some("@cinghie")),
        // questi hanno una texture loro
        ("C[DetailBlend]_cloth", "P[BD_M_5670]_Fur_Cloth", None), ("C[Fur]", "P[BD_M_5140]_hair", None), ("C[DetailBlend]", "P[BD_M_5000]_Body", None),
    ] {
        assert_eq!(chiave(t, m), k, "{m}");
    }
    assert!(COMUNI.iter().all(|x| CHIAVI.iter().any(|y| y.0 == x.1) && x.0 == x.0.to_lowercase()));
    // i riflessi: la zona esiste davvero, i nomi piu' lunghi vengono prima e la seta non si confonde coi capelli
    for (i, (m, t, z)) in RIFLESSI.iter().enumerate() {
        assert!(crate::zone::di(t).unwrap_or_else(|| panic!("{t}")).zone.iter().any(|x| x.nome == *z), "{t} {z}");
        assert!(*m == m.to_lowercase() && RIFLESSI[..i].iter().all(|x| !m.starts_with(x.0)), "{m} non si raggiunge");
    }
    let veste = Some(("BD_M_5260[Clothes]_a", "Veste"));
    assert_eq!((riflesso("C[DetailBlend][Rich]_cloth", "P[BD_M_5260]_robe_Cloth"), riflesso("C[DetailBlend]", "P[BD_M_5260]_robe_metal")), (veste, None));
    assert!(di_tinta("C[DetailBlend][Rich]", "C_DetailBlend__Rich__snp_0_color_4"));
    let blu = preparata([0.618, 0.852, 1.0], true, 1.5);
    let verde = tinto(blu, [40, 140, 60]);
    assert!(verde[1] > 1.5 * verde[0] && verde[1] > 1.5 * verde[2] && verde[1] < 1.6 * blu[2], "{blu:?} {verde:?}");
    assert!(tinto(blu, [90; 3]).iter().all(|x| (0.6..1.6).contains(x)));
    // valori letti nel gioco: file e blocco delle costanti della stessa skin
    for (a, b) in preparata([0.742, 0.662, 0.585], true, 1.0).iter().zip([0.519, 0.403, 0.307]) {
        assert!((a - b).abs() < 2e-3);
    }
    // l'intensita' conta: senza, i capelli bianchi (4.0) diventavano scuri e le ciglia (0.25) chiare anche senza scegliere niente
    assert_eq!((preparata([1.0; 3], true, 4.0), preparata([0.5; 3], false, 0.5)), ([4.0; 3], [0.25; 3]));
    assert!(di_tinta(hair, "C_Hair__ChrCustomize__snp_0_color_4") && !di_tinta(hair, "x_snp_0_color_0"));
    assert!(di_tinta("C[c5130]_Hair", "C_c5130__Hair_snp_0_color_0") && !di_tinta("C[c5130]_Hair", "C_c5130__Hair_snp_0_color_2"));
    assert!(di_tinta("C[Fur]", "C_Fur__snp_0_color_0") && forza("C[Fur]", "@capelli") > forza(hair, "@capelli"));
}
