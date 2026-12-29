//! Passive da avere addosso gia' prima del boss: quelle che in partita si scelgono dopo un boss, e i bonus che crescono con le
//! cose fatte (galere, invasori, torri...). Nomi e spiegazioni sono quelli del gioco, coi ritocchi di Daybreak.
use crate::tabelle::Tavole;

const BONUS: usize = 0x3ef8; // PermanentBuffParam
const T_NOME: u32 = 51;
const T_INFO: u32 = 52;
pub const GRUPPI: [&str; 4] = ["Dopo i boss", "Personaggio", "Speciali", "Conteggi"];
pub const CONTEGGI: usize = 3;
const EROI: [&str; 10] = ["Selvaggio", "Guardiano", "Occhio di ferro", "Duchessa", "Predone", "Rediviva", "Reclusa", "Giustiziere", "Studioso", "Becchina"];
/// Favori delle terre mutate: il loro nome sta sotto un altro numero.
const FAVORI: [(u32, u32); 5] = [(1, 9990000), (2, 9990010), (3, 9990020), (4, 9990030), (13, 9990050)];

#[derive(Clone, PartialEq, Debug)]
pub struct Passiva {
    pub id: u32,
    pub nome: String,
    pub info: String,
    pub icona: u32,
    pub gruppo: usize,
}
impl Passiva {
    pub fn immagine(&self) -> String {
        match self.icona {
            0 => String::new(),
            i if i < 21000 => format!("MENU_StatusIcon_{i:05}"),
            i => format!("MENU_ItemIcon_{i:05}"),
        }
    }
}
/// Una cosa che in partita si conta: quante al massimo e cosa da'.
pub struct Conto {
    pub nome: &'static str,
    pub massimo: u32,
    pub da: Da,
}
pub enum Da {
    /// Punti di attacco in piu', in percentuale, per ognuna: si sommano in un effetto solo.
    Attacco(u32),
    /// Primo gradino di ogni effetto che da', e come dirlo.
    Gradini(&'static [u32], fn(u32) -> String),
}
const ATTACCO: u32 = 7069000;
const ATTACCO_MASSIMO: u32 = 40;
/// I valori dell'attacco sono quelli che scrive Daybreak nelle sue note.
pub const CONTI: [Conto; 10] = [
    Conto { nome: "Galere eterne", massimo: 3, da: Da::Attacco(2) },
    Conto { nome: "Invasori sconfitti", massimo: 2, da: Da::Attacco(3) },
    Conto { nome: "Boss delle torri divine", massimo: 3, da: Da::Attacco(5) },
    Conto { nome: "Lacrime riflesse", massimo: 1, da: Da::Attacco(5) },
    Conto { nome: "Altri boss della mappa", massimo: 10, da: Da::Attacco(1) },
    Conto { nome: "Guglie e templi", massimo: 2, da: Da::Attacco(4) },
    Conto { nome: "Bonus PV e difesa", massimo: 10, da: Da::Gradini(&[7060301], |n| format!("PV +{:.0}%", (1.03f32.powi(n as i32) - 1.0) * 100.0)) },
    Conto { nome: "Bonus vigore e stabilità", massimo: 10, da: Da::Gradini(&[7060601], |n| format!("Vigore +{:.0}%", (1.075f32.powi(n as i32) - 1.0) * 100.0)) },
    Conto { nome: "Bonus arcano e resistenze", massimo: 10, da: Da::Gradini(&[7060501], |n| format!("Resistenze +{}", 30 * n)) },
    Conto { nome: "Bonus PA, rune e oggetti", massimo: 10, da: Da::Gradini(&[7069101, 7069301, 7069401], |n| format!("PA +{:.0}%", (1.18f32.powi(n as i32) - 1.0) * 100.0)) },
];
/// Attacco in piu' con questi conteggi, in percentuale.
pub fn attacco(c: &[u32]) -> u32 {
    CONTI.iter().zip(c).map(|(x, n)| if let Da::Attacco(p) = x.da { p * n } else { 0 }).sum::<u32>().min(ATTACCO_MASSIMO)
}
/// Effetti (SpEffectParam) da dare per questi conteggi.
pub fn effetti_dei_conti(c: &[u32]) -> Vec<u32> {
    let mut v = vec![];
    if attacco(c) > 0 {
        v.push(ATTACCO + attacco(c));
    }
    for (x, n) in CONTI.iter().zip(c).filter(|x| *x.1 > 0) {
        if let Da::Gradini(primi, _) = &x.da {
            v.extend(primi.iter().map(|p| p + n - 1));
        }
    }
    v
}
/// Di questo gruppo se ne puo' avere una sola: cambiano tutti gli attributi.
fn reincarnazione(id: u32) -> bool {
    (9000000..9000100).contains(&id)
}
pub fn insieme(a: u32, b: u32) -> bool {
    !(reincarnazione(a) && reincarnazione(b))
}
/// Quelle che si possono dare, in ordine di gruppo e di nome.
pub fn tutte(t: &dyn Tavole) -> Vec<Passiva> {
    let mut v: Vec<Passiva> = t.tutte(BONUS, 0x18).into_iter().filter_map(|(id, r)| {
        let id = id as u32;
        let favore = FAVORI.iter().find(|f| f.0 == id).map(|f| f.1);
        let gruppo = match id {
            8500100..=8500199 => return None, // rune: nell'arena non servono
            8000000..=8899999 => 0,
            9100000..=9100099 => 1,
            8970000..=8970099 | 9000000..=9000099 => 2,
            _ => favore.map(|_| 2)?,
        };
        let testo = |c| t.testo(c, favore.unwrap_or(id)).split_whitespace().collect::<Vec<_>>().join(" ");
        let mut nome = testo(T_NOME);
        if nome.is_empty() {
            return None;
        }
        if gruppo == 1 {
            nome = format!("{}: {nome}", EROI[(id - 9100000) as usize / 10]);
        }
        Some(Passiva { id, nome, info: testo(T_INFO), icona: u32::from_le_bytes(r[4..8].try_into().unwrap()), gruppo })
    }).collect();
    v.sort_by_key(|p| (p.gruppo, if p.gruppo == 1 { p.id } else { 0 }, crate::finestra::semplice(&p.nome)));
    v
}
/// L'effetto che da' un bonus: sta nella sua riga.
pub fn effetto_di(id: u32) -> Option<i32> {
    crate::tabelle::posto_riga(BONUS, id as i32).map(|r| unsafe { *(r as *const i32) })
}

#[cfg(test)]
pub mod prove {
    use super::*;
    pub fn finte() -> Vec<Passiva> {
        (0..90).map(|k| Passiva { id: 8000000 + k, nome: format!("Passiva di prova numero {k}"), info: "Cosa fa questa passiva, in una frase che va a capo almeno una volta".into(), icona: 21206, gruppo: k as usize / 30 }).collect()
    }
    #[test]
    fn conteggi() {
        let mut c = [0; CONTI.len()];
        assert!(effetti_dei_conti(&c).is_empty());
        (c[0], c[1], c[9]) = (3, 1, 2);
        assert_eq!((attacco(&c), effetti_dei_conti(&c)), (9, vec![7069009, 7069102, 7069302, 7069402]));
        let tutto = CONTI.map(|x| x.massimo);
        assert_eq!((attacco(&tutto), effetti_dei_conti(&tutto)[0]), (40, 7069040), "gli effetti arrivano a 40");
        assert!(insieme(9000001, 8000000) && !insieme(9000001, 9000002));
    }
    #[test]
    fn dalle_tabelle_vere() {
        let Some(t) = crate::poteri::prove::copia() else { return };
        let v = tutte(&t);
        let quante = |g| v.iter().filter(|p| p.gruppo == g).count();
        println!("passive: {:?}", [0, 1, 2].map(quante));
        assert!(quante(0) > 35 && quante(1) > 60 && quante(2) > 18);
        assert!(v.iter().all(|p| !p.info.is_empty() && p.icona > 0), "{:?}", v.iter().find(|p| p.info.is_empty()));
        // ogni gradino dei conteggi esiste
        let c = CONTI.map(|x| x.massimo);
        let servono = effetti_dei_conti(&c).into_iter().map(|x| x as i32).collect::<std::collections::HashSet<_>>();
        assert_eq!(t.righe(0x4c0, &servono, 4).len(), servono.len());
    }
}
