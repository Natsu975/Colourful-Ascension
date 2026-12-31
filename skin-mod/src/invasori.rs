//! Nella torre, sulle scale fra un piano e l'altro, ogni tanto si viene invasi: uno o due dei personaggi che il gioco usa per le sue
//! invasioni, coi loro premi. I posti e gli eventi sono in strumenti/crea_torre.py; qui si decide se ci sono, quanti e chi, con lo
//! stesso caso su tutti i PC del gruppo.
use crate::boss::{dado, metti, parte_di, u32_, u64_};

/// In ogni partita si viene invasi almeno una volta, a una salita a caso; alle altre due, tante volte su cento.
pub const SU_CENTO: usize = 25;
/// Le menti degli invasori. Nel gioco vedono a 20 metri, cominciano a 15 e tornano al loro posto: sulle scale giravano a vuoto o
/// rotolavano senza attaccare. `guinzaglio` le scioglie come quelle dei boss.
pub fn menti() -> impl Iterator<Item = i32> {
    PERSONAGGI.iter().map(|p| p.0 as i32)
}
/// Due posti per ognuna delle tre salite, e i segnaposto dei loro interruttori negli eventi.
const POSTI: [u32; 6] = [13200840, 13200841, 13200842, 13200843, 13200844, 13200845];
const SEGNI: [u32; 6] = [990000011, 990000012, 990000013, 990000014, 990000015, 990000016];
/// Nel gioco uno e' sempre spento e l'altro sempre acceso.
const SPENTO: u32 = 6000;
const ACCESO: u32 = 6001;
/// Come in SmallbaseInvationNpcParam: la mente, e per ognuno scheda (NpcParam) e vestito (CharaInitParam). Senza quelli dell'espansione.
const PERSONAGGI: [(u32, [(u32, u32); 6]); 8] = [
    (600030000, [(600030010, 30000), (600030030, 30001), (600030040, 30002), (600030050, 30003), (600030060, 30004), (600030070, 30005)]),
    (600030100, [(600030110, 30100), (600030130, 30101), (600030140, 30102), (600030150, 30103), (600030160, 30104), (600030170, 30105)]),
    (600030200, [(600030210, 30200), (600030230, 30202), (600030240, 30203), (600030250, 30204), (600030260, 30205), (600030270, 30206)]),
    (600030300, [(600030310, 30300), (600030330, 30301), (600030340, 30302), (600030350, 30303), (600030360, 30304), (600030370, 30305)]),
    (600030400, [(600030410, 30400), (600030430, 30402), (600030440, 30403), (600030450, 30404), (600030460, 30405), (600030470, 30406)]),
    (600030500, [(600030510, 30503), (600030530, 30505), (600030540, 30506), (600030550, 30504), (600030560, 30507), (600030570, 30508)]),
    (600030600, [(600030610, 30600), (600030630, 30601), (600030640, 30602), (600030650, 30603), (600030660, 30604), (600030670, 30605)]),
    (600030700, [(600030710, 30700), (600030730, 30702), (600030740, 30703), (600030750, 30704), (600030760, 30705), (600030770, 30706)]),
];
/// Chi invade a ogni salita: nessuno, uno o due. In una partita mai due volte lo stesso personaggio, e il vestito e' a caso.
pub type Invasioni = [Vec<(usize, usize)>; 3];
pub fn decidi(seme: u64) -> Invasioni {
    let mut d = dado(seme ^ 0x1a5e);
    let sicura = d(3);
    let mut restano: Vec<usize> = (0..PERSONAGGI.len()).collect();
    std::array::from_fn(|salita| {
        // si tira sempre tutto: cambiando quante volte succede non cambiano gli altri
        let (si, quanti) = (d(100) < SU_CENTO || salita == sicura, 1 + d(2));
        let chi = [(); 2].map(|_| (restano.swap_remove(d(restano.len())), d(6)));
        chi[..if si { quanti } else { 0 }].to_vec()
    })
}
/// Ognuno al suo posto sulla mappa. I posti che restano tengono chi c'era: gli eventi non li fanno mai comparire.
pub fn mappa(m: &mut [u8], v: &Invasioni) -> Option<()> {
    for (salita, chi) in v.iter().enumerate() {
        for (k, (p, quale)) in chi.iter().enumerate() {
            let parte = parte_di(m, POSTI[2 * salita + k])?;
            let dati = parte + u64_(m, parte + 0x68)?;
            // un posto che non e' quello di un invasore non si tocca
            u32_(m, dati + 8).filter(|x| *x / 1000 == 600030)?;
            let (mente, (scheda, vestito)) = (PERSONAGGI[*p].0, PERSONAGGI[*p].1[*quale]);
            metti(m, dati + 8, mente)?;
            metti(m, dati + 0xc, scheda)?;
            metti(m, dati + 0x18, vestito)?;
        }
    }
    Some(())
}
/// Cosa va negli eventi al posto dei segnaposto.
pub fn segni(v: &Invasioni) -> Vec<(u32, u32)> {
    SEGNI.iter().enumerate().map(|(k, s)| (*s, if v[k / 2].len() > k % 2 { ACCESO } else { SPENTO })).collect()
}

#[cfg(test)]
pub mod prove {
    use super::*;
    #[test]
    fn a_caso_ma_uguali_per_tutti() {
        let v: Vec<Invasioni> = (0..4000).map(|k| decidi(k * 7919 + 3)).collect();
        assert_eq!(v, (0..4000).map(|k| decidi(k * 7919 + 3)).collect::<Vec<_>>());
        let tutte: Vec<_> = v.iter().flatten().collect();
        let quante = |n: usize| tutte.iter().filter(|x| x.len() == n).count() as f32 / tutte.len() as f32;
        let atteso = (1.0 + 2.0 * SU_CENTO as f32 / 100.0) / 3.0;
        for x in &v {
            let mut chi: Vec<_> = x.iter().flatten().map(|c| c.0).collect();
            let quanti = chi.len();
            chi.sort();
            chi.dedup();
            assert!(quanti > 0 && chi.len() == quanti, "{x:?}");
        }
        assert!((quante(0) - (1.0 - atteso)).abs() < 0.03 && (quante(1) - atteso / 2.0).abs() < 0.03 && (quante(2) - atteso / 2.0).abs() < 0.03, "{} {} {}", quante(0), quante(1), quante(2));
        assert!(tutte.iter().all(|x| x.len() < 2 || x[0].0 != x[1].0));
        // prima o poi arrivano tutti
        let mut visti: Vec<_> = tutte.iter().flat_map(|x| x.iter()).collect();
        visti.sort();
        visti.dedup();
        assert_eq!(visti.len(), 48);
    }
    #[test]
    fn personaggi() {
        for (k, (mente, chi)) in PERSONAGGI.iter().enumerate() {
            assert_eq!(*mente, 600030000 + 100 * k as u32);
            assert!(chi.iter().all(|(s, v)| s / 100 == mente / 100 && (30000 + 100 * k as u32..30100 + 100 * k as u32).contains(v)));
        }
    }
    /// Sulla mappa e negli eventi veri: ognuno coi suoi numeri, e nessun segnaposto rimasto.
    pub fn al_loro_posto(m: &[u8], e: &[u8], v: &Invasioni) {
        for (k, posto) in POSTI.iter().enumerate() {
            let p = parte_di(m, *posto).unwrap();
            assert_eq!(crate::boss::parola(m, p + u64_(m, p).unwrap()).unwrap(), format!("c0000_{}", 9100 + k));
            let d = p + u64_(m, p + 0x68).unwrap();
            let suoi = [8, 0xc, 0x18].map(|o| u32_(m, d + o).unwrap());
            if let Some((q, w)) = v[k / 2].get(k % 2) {
                assert_eq!(suoi, [PERSONAGGI[*q].0, PERSONAGGI[*q].1[*w].0, PERSONAGGI[*q].1[*w].1]);
            }
        }
        assert!(!e.chunks_exact(4).any(|x| SEGNI.iter().any(|s| x == s.to_le_bytes())));
        assert!([ACCESO, SPENTO].iter().any(|n| e.chunks_exact(4).any(|x| x == n.to_le_bytes())));
    }
}
