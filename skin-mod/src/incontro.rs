//! Come si trovano due giocatori senza invito. Il gioco (CSQuickMatchingCtrl) cerca due volte una stanza e, se non c'e', ne
//! apre una sua; da li' in poi non cerca piu'. Chi preme insieme a un altro apre quindi una stanza anche lui, e i due si
//! aspettano per sempre. Per questo, nelle ricerche dell'arena, chi resta da solo ogni tanto ricomincia a cercare, come fa
//! gia' il gioco nella Profondita'.
//! Qui c'e' anche la prova senza server: due giocatori con le stesse regole, per il compagno di prova.
use crate::{gioco::*, scrivi};
use std::{
    sync::{atomic::{AtomicBool, Ordering::SeqCst}, Mutex},
    time::{Duration, Instant},
};

/// Quanti secondi si resta da soli nella propria stanza prima di cercare di nuovo: a caso, cosi' in due non lo si fa insieme.
const RIENTRO: [f32; 2] = [15.0, 45.0];
fn fra(v: [f32; 2], caso: f32) -> f32 {
    v[0] + (v[1] - v[0]) * caso
}
fn a_caso() -> f32 {
    crate::boss::a_caso(10_000) as f32 / 10_000.0
}

// ---- nel gioco ----
/// Tabella dei passi della ricerca, e il passo in cui la stanza e' aperta.
const PASSI: usize = 0x39ae9d0;
const STANZA_APERTA: usize = 9;
const CERCA: u32 = 1;
const VERO: usize = 0xb56a90;
/// La ricerca in corso e' dell'arena e senza squadra: le altre restano come le fa il gioco.
static NOSTRA: AtomicBool = AtomicBool::new(false);
pub fn ricerca_nostra(si: bool) {
    NOSTRA.store(si, SeqCst);
}
/// Da quando si aspetta da soli, l'ultimo giro e quanto si resta.
#[derive(Clone, Copy)]
struct Solo {
    da: Instant,
    visto: Instant,
    quanto: Duration,
}
static SOLO: Mutex<Option<Solo>> = Mutex::new(None);
/// Un giro nella stanza: vero se e' ora di tornare a cercare. Con qualcuno dentro, o dopo una pausa, si riparte da zero.
fn basta(solo: &mut Option<Solo>, da_soli: bool, ora: Instant, caso: f32) -> bool {
    if !da_soli {
        *solo = None;
        return false;
    }
    let s = match solo {
        Some(s) if ora.duration_since(s.visto) < Duration::from_secs(2) => s,
        _ => solo.insert(Solo { da: ora, visto: ora, quanto: Duration::from_secs_f32(fra(RIENTRO, caso)) }),
    };
    s.visto = ora;
    let si = ora.duration_since(s.da) >= s.quanto;
    if si {
        *solo = None;
    }
    si
}
/// Il passo "stanza aperta" del gioco. `c`: il controllo, con +0x44 il passo chiesto e +0xa8 la ricerca (+0x60 chi sta entrando).
unsafe extern "system" fn stanza_aperta(c: usize, tempo: usize) {
    f::<unsafe extern "system" fn(usize, usize)>(VERO)(c, tempo);
    if !NOSTRA.load(SeqCst) {
        return;
    }
    let resta = leggi(c + 0x44) & 0xffff_ffff == STANZA_APERTA;
    let ricerca = leggi(c + 0xa8);
    if basta(&mut SOLO.lock().unwrap(), resta && ricerca != 0 && leggi(ricerca + 0x60) == 0, Instant::now(), a_caso()) {
        scrivi("[online] ancora da soli: si cerca di nuovo, un altro potrebbe aver aperto la sua stanza insieme a questa");
        // come fa il passo stesso quando torna a cercare
        f::<unsafe extern "system" fn(usize, u32)>(leggi(leggi(c) + 0x20).wrapping_sub(rva(0)))(c, CERCA);
    }
}
pub fn installa() -> Result<(), String> {
    let dove = rva(PASSI + 16 * STANZA_APERTA);
    if leggi(dove) != rva(VERO) {
        return Err("passo della stanza aperta diverso dal previsto".into());
    }
    scrivi_memoria(dove, &(stanza_aperta as *const () as usize).to_le_bytes())
}

// ---- la prova ----
/// Cosa cerca un giocatore: quello che la mod passa al gioco.
#[derive(Clone, PartialEq, Debug)]
pub struct Cerca {
    pub parola: [u16; 9],
    pub quanti: u8,
    pub spedizioni: Vec<u32>,
}
impl Cerca {
    pub fn in_comune(&self, b: &Cerca) -> Vec<u32> {
        self.spedizioni.iter().copied().filter(|s| b.spedizioni.contains(s)).collect()
    }
    /// Perche' non ci si puo' trovare.
    fn diversa(&self, b: &Cerca) -> Option<&'static str> {
        if self.parola != b.parola {
            Some("la password è diversa")
        } else if self.quanti != b.quanti {
            Some("uno cerca in due e l'altro in tre")
        } else if self.in_comune(b).is_empty() {
            Some("non avete spedizioni in comune")
        } else {
            None
        }
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum Passo {
    Cerca(u8),
    Apre,
    Aspetta,
    Entra(usize),
}
#[derive(PartialEq, Debug)]
pub struct Esito {
    /// Cosa succede, in ordine; il giocatore 0 e' quello che legge.
    pub righe: Vec<String>,
    /// Chi ospita: 0 o 1.
    pub ospita: usize,
    pub secondi: f32,
}
/// Quanto ci mette il server a rispondere.
const RISPOSTA: [f32; 2] = [1.0, 3.0];
const PASSO: f32 = 0.25;
/// Oltre questo tempo ci si arrende.
const MASSIMO: f32 = 300.0;
/// Due giocatori che premono "Avvia" ai secondi `da`. `rientra`: chi resta da solo torna a cercare.
pub fn prova(cerca: [&Cerca; 2], da: [f32; 2], rientra: bool, caso: &mut dyn FnMut() -> f32) -> Result<Esito, String> {
    let mut passo = [Passo::Cerca(0); 2];
    let mut fino = da.map(|d| d + fra(RISPOSTA, caso()));
    // una stanza aperta resta sul server anche mentre chi l'ha aperta cerca
    let mut aperta = [false; 2];
    let mut righe = vec![];
    let mut t = 0.0;
    while t < MASSIMO {
        t += PASSO;
        for i in 0..2 {
            let j = 1 - i;
            let io = i == 0;
            if t < fino[i] {
                continue;
            }
            let mut dice = |a: &str, b: &str| righe.push(if io { a } else { b }.to_string());
            (passo[i], fino[i]) = match passo[i] {
                Passo::Cerca(_) if aperta[j] && cerca[i].diversa(cerca[j]).is_none() => {
                    dice("Trovi la sua stanza e chiedi di entrare", "Lui trova la tua stanza e chiede di entrare");
                    (Passo::Entra(j), t + fra(RISPOSTA, caso()))
                }
                Passo::Cerca(0) => (Passo::Cerca(1), t + fra(RISPOSTA, caso())),
                Passo::Cerca(_) => {
                    dice("Cerchi: nessuna stanza. Apri la tua", "Lui cerca: nessuna stanza. Apre la sua");
                    (Passo::Apre, t + fra(RISPOSTA, caso()))
                }
                Passo::Apre => {
                    aperta[i] = true;
                    dice("Stanza aperta: aspetti qualcuno", "La sua stanza è aperta: aspetta qualcuno");
                    (Passo::Aspetta, if rientra { t + fra(RIENTRO, caso()) } else { f32::MAX })
                }
                Passo::Aspetta if passo[j] == Passo::Entra(i) => continue,
                Passo::Aspetta => {
                    dice("Ancora da solo: ricominci a cercare", "Lui è ancora da solo: ricomincia a cercare");
                    (Passo::Cerca(0), t + fra(RISPOSTA, caso()))
                }
                // chi ospita risponde solo mentre aspetta
                Passo::Entra(h) if passo[h] == Passo::Aspetta => {
                    dice("Sei entrato nella sua stanza", "È entrato nella tua stanza");
                    return Ok(Esito { righe, ospita: h, secondi: t });
                }
                Passo::Entra(_) => {
                    // nessuna risposta: il gioco (0xb53e55) non cerca subito di nuovo, riapre la sua stanza
                    dice("Non risponde, cercava anche lui: riapri la tua", "Non gli rispondi, cercavi anche tu: riapre la sua");
                    (Passo::Apre, t + fra(RISPOSTA, caso()))
                }
            };
        }
    }
    Err(cerca[0].diversa(cerca[1]).unwrap_or("avete aperto una stanza a testa").into())
}
/// Come sopra, per il compagno di prova: chi preme per primo ha gia' la stanza aperta quando preme l'altro.
pub fn dal_vivo(cerca: [&Cerca; 2], da: [f32; 2]) -> Result<Esito, String> {
    prova(cerca, da, true, &mut a_caso)
}

#[cfg(test)]
mod prove {
    use super::*;
    fn cerca(parola: u16, quanti: u8, s: &[u32]) -> Cerca {
        Cerca { parola: [parola; 9], quanti, spedizioni: s.to_vec() }
    }
    /// Numeri a caso, ma sempre gli stessi.
    fn dado(seme: u32) -> impl FnMut() -> f32 {
        let mut x = seme.wrapping_mul(2_654_435_761) | 1;
        move || {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            x as f32 / u32::MAX as f32
        }
    }
    /// Chi preme dopo trova la stanza di chi ha premuto prima, che quindi ospita.
    #[test]
    fn uno_dopo_l_altro() {
        let (a, b) = (cerca(1, 2, &[0, 4, 9]), cerca(1, 2, &[9, 0]));
        assert_eq!(a.in_comune(&b), [0, 9]);
        for seme in 1..300 {
            for (da, ospita) in [([0.0, 10.0], 0), ([10.0, 0.0], 1)] {
                let e = prova([&a, &b], da, false, &mut dado(seme)).unwrap();
                assert!(e.ospita == ospita && e.secondi < 25.0, "{da:?} {e:?}");
                assert!(e.righe.last().unwrap().contains(["È entrato", "Sei entrato"][ospita]), "{e:?}");
            }
        }
    }
    /// Premendo insieme il gioco da solo non si trova mai; tornando a cercare si', e in poco tempo.
    #[test]
    fn insieme() {
        let a = cerca(1, 2, &[0, 4, 9]);
        let (mut fermi, mut tempi, mut ospiti) = (0, vec![], [0; 2]);
        for seme in 1..500 {
            fermi += prova([&a, &a], [0.0, 0.5], false, &mut dado(seme)).is_err() as u32;
            let e = prova([&a, &a], [0.0, 0.5], true, &mut dado(seme)).unwrap();
            tempi.push(e.secondi);
            ospiti[e.ospita] += 1;
        }
        tempi.sort_by(f32::total_cmp);
        println!("fermi per sempre senza rientro: {fermi} su 499; col rientro meta' entro {} s, tutti entro {} s, ospita {ospiti:?}", tempi[250], tempi[498]);
        assert!(fermi > 100 && tempi[250] < 45.0 && tempi[498] < MASSIMO && ospiti.iter().all(|n| *n > 50));
    }
    #[test]
    fn non_ci_si_trova() {
        let a = cerca(1, 2, &[0, 4]);
        for (b, perche) in [(cerca(2, 2, &[0, 4]), "password"), (cerca(1, 3, &[0, 4]), "in tre"), (cerca(1, 2, &[7]), "in comune")] {
            for da in [[0.0, 20.0], [0.0, 0.0]] {
                assert!(prova([&a, &b], da, true, &mut dado(5)).unwrap_err().contains(perche));
            }
        }
    }
    /// Nella stanza: si aspetta il tempo giusto, e chi entra ferma il conto.
    #[test]
    fn quando_si_ricomincia() {
        let zero = Instant::now();
        let a = |ms: u64| zero + Duration::from_millis(ms);
        let mut s = None;
        let primo = |s: &mut Option<Solo>, da: u64, a_: u64| (da..=a_).step_by(500).find(|ms| basta(s, true, a(*ms), 0.0));
        assert_eq!(primo(&mut s, 0, 60_000), Some(15_000));
        assert!(s.is_none());
        // qualcuno arriva dopo dieci secondi: si riparte da capo
        assert_eq!(primo(&mut s, 100_000, 110_000), None);
        assert!(!basta(&mut s, false, a(110_500), 0.0) && s.is_none());
        assert_eq!(primo(&mut s, 111_000, 140_000), Some(126_000));
        // una ricerca annullata e rifatta piu' tardi non eredita il tempo di prima
        assert_eq!(primo(&mut s, 200_000, 210_000), None);
        assert_eq!(primo(&mut s, 230_000, 260_000), Some(245_000));
        assert_eq!(fra(RIENTRO, 1.0), 45.0);
    }
}
