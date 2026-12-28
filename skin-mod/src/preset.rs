//! Preset salvati: per ogni skin otto caselle, ognuna con i colori di tutte le sue parti.
//! Stanno in skin_preset.txt accanto alla mod: skin, casella, texture e colore separati da tabulazioni.
use crate::{colore::{da_hex, hex, Rgb}, scrivi};
use std::{collections::BTreeMap, path::PathBuf, sync::Mutex};

pub const QUANTI: usize = 8;
pub type Colori = BTreeMap<String, Rgb>;
type Tutti = BTreeMap<(String, usize), Colori>;
static PRESET: Mutex<Tutti> = Mutex::new(BTreeMap::new());
static DOVE: Mutex<Option<PathBuf>> = Mutex::new(None);

fn in_testo(t: &Tutti) -> String {
    t.iter().flat_map(|((s, n), c)| c.iter().map(move |(x, c)| format!("{s}\t{}\t{x}\t{}\n", n + 1, hex(*c)))).collect()
}
fn da_testo(t: &str) -> Tutti {
    let mut v = Tutti::new();
    for r in t.lines() {
        let x: Vec<&str> = r.split('\t').collect();
        if let [s, n, nome, c] = x[..] {
            if let (Some(n), Some(c)) = (n.parse().ok().filter(|n| (1..=QUANTI).contains(n)), da_hex(c).filter(|_| !crate::parti::comune(nome))) {
                v.entry((s.into(), n - 1)).or_default().insert(nome.into(), c);
            }
        }
    }
    v
}
pub fn carica(p: PathBuf) {
    if let Ok(t) = std::fs::read_to_string(&p) {
        *PRESET.lock().unwrap() = da_testo(&t);
    }
    *DOVE.lock().unwrap() = Some(p);
}
pub fn prendi(skin: &str, n: usize) -> Option<Colori> {
    PRESET.lock().unwrap().get(&(skin.into(), n)).cloned()
}
pub fn skin() -> Vec<String> {
    PRESET.lock().unwrap().keys().map(|k| k.0.clone()).collect()
}
/// La stessa skin sotto un altro nome.
pub fn copia(da: &str, a: &str) {
    for i in 0..QUANTI {
        if let (Some(c), None) = (prendi(da, i), prendi(a, i)) {
            salva(a, i, c);
        }
    }
}
/// Senza colori la casella torna vuota.
pub fn salva(skin: &str, n: usize, c: Colori) {
    let mut v = PRESET.lock().unwrap();
    if c.is_empty() {
        v.remove(&(skin.into(), n));
    } else {
        v.insert((skin.into(), n), c);
    }
    if let Some(p) = DOVE.lock().unwrap().as_ref() {
        // prima un file a parte: se il gioco si chiude a meta' i preset non si perdono
        let nuovo = p.with_extension("nuovo");
        if let Err(x) = std::fs::write(&nuovo, in_testo(&v)).and_then(|_| std::fs::rename(&nuovo, p)) {
            scrivi(&format!("[preset] non salvati: {x}"));
        }
    }
}
#[cfg(test)]
#[test]
fn preset_salvati() {
    let p = std::env::temp_dir().join(format!("skin_preset_prova_{}.txt", std::process::id()));
    carica(p.clone());
    let c: Colori = [("BD_M_1[Arm]_a".to_string(), [1, 171, 255]), ("WP_A_1_a".to_string(), [0, 0, 0])].into();
    salva("X|Y", 7, c.clone());
    salva("X|Y", 0, [("a".to_string(), [9; 3])].into());
    salva("X|Y", 0, Colori::new());
    let t = std::fs::read_to_string(&p).unwrap();
    std::fs::remove_file(&p).unwrap();
    // l'altra prova puo' salvare nello stesso momento: qui contano solo le proprie
    let letti: Tutti = da_testo(&t).into_iter().filter(|x| x.0 .0 == "X|Y").collect();
    assert_eq!(letti, [(("X|Y".to_string(), 7), c.clone())].into());
    assert_eq!((prendi("X|Y", 7), prendi("X|Y", 0), prendi("altra", 7)), (Some(c), None, None));
    assert!(da_testo("a\t9\tb\t#112233\na\t0\tb\t#112233\nrovinata\na\t1\tb\tnero\n").is_empty());
}
