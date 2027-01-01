//! Nella torre, a ogni salita si viene invasi da uno dei personaggi che il gioco usa per le sue invasioni, coi loro premi. I posti e gli
//! eventi sono in strumenti/crea_torre.py; qui si decide chi arriva, con lo stesso caso su tutti i PC del gruppo.
use crate::boss::{dado, metti, parte_di, u32_, u64_};

/// Le menti degli invasori. Nel gioco vedono a 20 metri, cominciano a 15 e tornano al loro posto: sulle scale giravano a vuoto o
/// rotolavano senza attaccare. `guinzaglio` le scioglie come quelle dei boss.
pub fn menti() -> impl Iterator<Item = i32> {
    (0..PERSONAGGI).map(|k| del_gioco(k).0 as i32)
}
/// Due posti per ognuna delle tre salite (il secondo per ora resta vuoto), e i segnaposto dei loro interruttori negli eventi.
const POSTI: [u32; 6] = [13200840, 13200841, 13200842, 13200843, 13200844, 13200845];
const SEGNI: [u32; 6] = [990000011, 990000012, 990000013, 990000014, 990000015, 990000016];
/// Nel gioco uno e' sempre spento e l'altro sempre acceso.
const SPENTO: u32 = 6000;
const ACCESO: u32 = 6001;
/// Quanti personaggi invadono nel gioco, senza quelli dell'espansione.
const PERSONAGGI: usize = 8;
/// Mente (NpcThinkParam), scheda (NpcParam) e vestito (CharaInitParam) di un invasore.
fn del_gioco(chi: usize) -> (u32, u32, u32) {
    let k = 100 * chi as u32;
    (600030000 + k, 600030010 + k, 30000 + k)
}
/// Chi invade a ogni salita: sempre uno. In una partita mai due volte lo stesso.
pub type Invasioni = [Vec<usize>; 3];
pub fn decidi(seme: u64) -> Invasioni {
    let mut d = dado(seme ^ 0x1a5e);
    let mut restano: Vec<usize> = (0..PERSONAGGI).collect();
    std::array::from_fn(|_| vec![restano.swap_remove(d(restano.len()))])
}
/// Ognuno al suo posto sulla mappa. I posti che restano tengono chi c'era: gli eventi non li fanno mai comparire.
pub fn mappa(m: &mut [u8], v: &Invasioni) -> Option<()> {
    for (salita, chi) in v.iter().enumerate() {
        for (k, p) in chi.iter().enumerate() {
            let parte = parte_di(m, POSTI[2 * salita + k])?;
            let dati = parte + u64_(m, parte + 0x68)?;
            // un posto che non e' quello di un invasore non si tocca
            u32_(m, dati + 8).filter(|x| *x / 1000 == 600030)?;
            let (mente, scheda, vestito) = del_gioco(*p);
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
        // uno a ogni salita, sempre, e in una partita tutti diversi
        for x in &v {
            assert!(x.iter().all(|s| s.len() == 1), "{x:?}");
            let mut chi: Vec<_> = x.iter().flatten().collect();
            chi.sort();
            chi.dedup();
            assert_eq!(chi.len(), 3, "{x:?}");
        }
        assert_eq!(segni(&v[0]).iter().map(|s| s.1).collect::<Vec<_>>(), [ACCESO, SPENTO].repeat(3));
        // prima o poi arrivano tutti
        let mut visti: Vec<_> = tutte.iter().flat_map(|x| x.iter()).collect();
        visti.sort();
        visti.dedup();
        assert_eq!(visti.len(), PERSONAGGI);
    }
    /// PARAM = cartella con le tabelle vere in `base`: ogni invasore ha scheda, mente e vestito del gioco.
    #[test]
    fn personaggi() {
        let Ok(dove) = std::env::var("PARAM") else { return };
        let ci_sono = |nome: &str| crate::boss::prove::numeri(&dove, "base", nome);
        let (menti, schede, vestiti) = (ci_sono("NpcThinkParam"), ci_sono("NpcParam"), ci_sono("CharaInitParam"));
        assert!((0..PERSONAGGI).map(del_gioco).all(|(m, s, v)| menti.contains(&(m as i32)) && schede.contains(&(s as i32)) && vestiti.contains(&(v as i32))));
    }
    /// Sulla mappa e negli eventi veri: ognuno coi suoi numeri, e nessun segnaposto rimasto.
    pub fn al_loro_posto(m: &[u8], e: &[u8], v: &Invasioni) {
        for (k, posto) in POSTI.iter().enumerate() {
            let p = parte_di(m, *posto).unwrap();
            assert_eq!(crate::boss::parola(m, p + u64_(m, p).unwrap()).unwrap(), format!("c0000_{}", 9100 + k));
            let d = p + u64_(m, p + 0x68).unwrap();
            let suoi = [8, 0xc, 0x18].map(|o| u32_(m, d + o).unwrap());
            if let Some(q) = v[k / 2].get(k % 2) {
                assert_eq!(suoi, <[u32; 3]>::from(del_gioco(*q)));
            }
        }
        assert!(!e.chunks_exact(4).any(|x| SEGNI.iter().any(|s| x == s.to_le_bytes())));
        assert!([ACCESO, SPENTO].iter().any(|n| e.chunks_exact(4).any(|x| x == n.to_le_bytes())));
    }
}
