//! Passive da avere addosso gia' prima del boss: quelle che in partita si scelgono dopo un boss, e i bonus che crescono con le
//! cose fatte (galere, invasori, guglie...). Nomi, spiegazioni ed effetti sono quelli del gioco.
use crate::tabelle::{self, Tavole};

const BONUS: usize = 0x3ef8; // PermanentBuffParam
const AGGIUNTE: usize = 0x3490; // AttachEffectParam
const T_NOME: u32 = 51;
const T_INFO: u32 = 52;
pub const GRUPPI: [&str; 3] = ["Dopo i boss", "Speciali", "Conteggi"];
pub const CONTEGGI: usize = 2;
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
/// Le condizioni accese dalle reliquie addosso, un elenco per posto: tre normali e tre della Profondita'.
pub type Addosso = Vec<Vec<u32>>;
pub fn addosso() -> Addosso {
    crate::reliquia_memoria::nei_posti().iter().map(|b| {
        let effetti = b.iter().flatten().filter(|e| !crate::reliquie::vuoto(**e));
        effetti.filter_map(|e| tabelle::posto_riga(AGGIUNTE, *e as i32)).flat_map(|r| [0xc, 0x10, 0x14].map(|o| unsafe { *((r + o) as *const u32) })).collect()
    }).collect()
}
/// Quella condizione e' accesa, contando tre o sei reliquie?
pub fn accese(a: &Addosso, sei: bool) -> impl Fn(u32) -> bool + '_ {
    move |c| a.iter().take(if sei { 6 } else { 3 }).flatten().any(|x| *x == c)
}

/// Una cosa che in partita si conta: quante ne valgono e cosa da'. Conta solo con la sua reliquia addosso.
pub struct Conto {
    pub nome: &'static str,
    pub massimo: u32,
    /// L'effetto di reliquia che lo accende, e la condizione che quell'effetto mette addosso.
    pub reliquia: u32,
    condizione: u32,
    /// L'effetto per averne fatta una sola: quelli per due, tre... sono i numeri dopo.
    primo: u32,
    bonus: Bonus,
}
enum Bonus {
    /// Cosa cresce, e per quanto si moltiplica ogni volta.
    Volte(&'static str, f32),
    Punti(&'static str, u32),
}
impl Conto {
    /// C'e' la reliquia che lo fa valere?
    pub fn vale(&self, ha: &dyn Fn(u32) -> bool) -> bool {
        ha(self.condizione)
    }
    /// Quello che da', in poche parole; vuoto se non da' niente.
    pub fn dice(&self, n: u32, ha: &dyn Fn(u32) -> bool) -> String {
        match self.bonus {
            _ if n == 0 || !self.vale(ha) => String::new(),
            Bonus::Volte(cosa, x) => format!("{cosa} +{:.0}%", (x.powi(n as i32) - 1.0) * 100.0),
            Bonus::Punti(cosa, x) => format!("{cosa} +{}", x * n),
        }
    }
}
/// Quelli del gioco, coi suoi valori. Manca il conteggio dei forti: da' rune e oggetti, che nell'arena non servono.
pub const CONTI: [Conto; 6] = [
    Conto { nome: "Galere eterne", massimo: 7, reliquia: 7060000, condizione: 7060001, primo: 7069001, bonus: Bonus::Volte("Attacco", 1.05) },
    Conto { nome: "Invasori sconfitti", massimo: 4, reliquia: 7060200, condizione: 7060201, primo: 7069201, bonus: Bonus::Volte("Attacco", 1.07) },
    Conto { nome: "Guglie dello stregone", massimo: 7, reliquia: 7060100, condizione: 7060101, primo: 7069101, bonus: Bonus::Volte("PA", 1.18) },
    Conto { nome: "Grandi chiese", massimo: 5, reliquia: 6060300, condizione: 7060300, primo: 7060301, bonus: Bonus::Volte("PV", 1.05) },
    Conto { nome: "Accampamenti principali", massimo: 5, reliquia: 6060600, condizione: 7060600, primo: 7060601, bonus: Bonus::Volte("Vigore", 1.075) },
    Conto { nome: "Rovine", massimo: 5, reliquia: 6060500, condizione: 7060500, primo: 7060501, bonus: Bonus::Punti("Arcano", 4) },
];
/// Effetti (SpEffectParam) da dare per questi conteggi; `ha`: la condizione e' accesa da una reliquia?
pub fn effetti_dei_conti(c: &[u32], ha: &dyn Fn(u32) -> bool) -> Vec<u32> {
    CONTI.iter().zip(c).filter(|(x, n)| **n > 0 && x.vale(ha)).map(|(x, n)| x.primo + n - 1).collect()
}
/// Quelle dei personaggi le danno gia' le reliquie che si hanno addosso: qui non si scelgono.
pub fn ammessa(id: u32) -> bool {
    !(9100000..9100100).contains(&id)
}
/// Quelle che si possono dare, in ordine di gruppo e di nome.
pub fn tutte(t: &dyn Tavole) -> Vec<Passiva> {
    let mut v: Vec<Passiva> = t.tutte(BONUS, 0x18).into_iter().filter_map(|(id, r)| {
        let id = id as u32;
        let favore = FAVORI.iter().find(|f| f.0 == id).map(|f| f.1);
        let gruppo = match id {
            8500100..=8500199 => return None, // rune: nell'arena non servono
            8000000..=8899999 => 0,
            8970000..=8970099 => 1,
            _ => favore.map(|_| 1)?,
        };
        let testo = |c| t.testo(c, favore.unwrap_or(id)).split_whitespace().collect::<Vec<_>>().join(" ");
        let nome = testo(T_NOME);
        if nome.is_empty() {
            return None;
        }
        Some(Passiva { id, nome, info: testo(T_INFO), icona: u32::from_le_bytes(r[4..8].try_into().unwrap()), gruppo })
    }).collect();
    v.sort_by_key(|p| (p.gruppo, crate::finestra::semplice(&p.nome)));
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
        (0..90).map(|k| Passiva { id: 8000000 + k, nome: format!("Passiva di prova numero {k}"), info: "Cosa fa questa passiva, in una frase che va a capo almeno una volta".into(), icona: 21206, gruppo: k as usize / 45 }).collect()
    }
    const SI: &dyn Fn(u32) -> bool = &|_| true;
    #[test]
    fn conteggi() {
        let mut c = [0; CONTI.len()];
        assert!(effetti_dei_conti(&c, SI).is_empty());
        (c[0], c[1], c[5]) = (3, 1, 2);
        assert_eq!(effetti_dei_conti(&c, SI), vec![7069003, 7069201, 7060502]);
        assert_eq!((CONTI[0].dice(2, SI), CONTI[1].dice(1, SI), CONTI[5].dice(3, SI), CONTI[3].dice(0, SI)), ("Attacco +10%".into(), "Attacco +7%".into(), "Arcano +12".into(), String::new()));
    }
    /// Senza la reliquia giusta un conteggio non da' niente, come in partita.
    #[test]
    fn conta_solo_con_la_reliquia() {
        let c = CONTI.map(|x| x.massimo);
        let dalle = |a: &Addosso, sei| effetti_dei_conti(&c, &accese(a, sei));
        assert!(dalle(&vec![], true).is_empty());
        let a: Addosso = vec![vec![0, 7040400], vec![7060001], vec![], vec![], vec![7060300], vec![]];
        assert_eq!(dalle(&a, false), [7069007], "la quinta reliquia conta solo se sono sei");
        assert_eq!(dalle(&a, true), [7069007, 7060305]);
        let ha = accese(&a, false);
        assert_eq!((CONTI[0].vale(&ha), CONTI[3].vale(&ha), CONTI[3].dice(1, &ha)), (true, false, String::new()));
        // di ogni reliquia si sa il nome
        let d = crate::reliquie::dati().unwrap();
        assert!(CONTI.iter().all(|c| d.eff(c.reliquia).is_some_and(|e| !e.malus)));
    }
    /// PARAM: nelle tabelle del gioco ogni gradino esiste e vale quello che diciamo, e ogni reliquia accende la sua condizione.
    #[test]
    fn conteggi_del_gioco() {
        let Ok(dove) = std::env::var("PARAM") else { return };
        let (effetti, reliquie) = (crate::boss::prove::righe(&dove, "base", "SpEffectParam"), crate::boss::prove::righe(&dove, "base", "AttachEffectParam"));
        for c in &CONTI {
            assert_eq!(reliquie[&(c.reliquia as i32)][0xc..0x10], c.condizione.to_le_bytes(), "{}", c.nome);
            for n in 1..=c.massimo {
                let r = &effetti[&((c.primo + n - 1) as i32)];
                let f = |o: usize| f32::from_le_bytes(r[o..o + 4].try_into().unwrap());
                match c.bonus {
                    Bonus::Volte(cosa, x) => {
                        let o = match cosa { "Attacco" => 0x38, "PV" => 0x10, "PA" => 0x14, _ => 0x18 };
                        assert!((f(o) - x.powi(n as i32)).abs() < 0.002, "{} {n}: {}", c.nome, f(o));
                    }
                    Bonus::Punti(_, x) => assert_eq!(r[0x326] as u32, x * n),
                }
            }
        }
    }
    #[test]
    fn dalle_tabelle_vere() {
        let Some(t) = crate::poteri::prove::copia() else { return };
        let v = tutte(&t);
        let quante = |g| v.iter().filter(|p| p.gruppo == g).count();
        println!("passive: {:?}", [0, 1].map(quante));
        assert!(quante(0) > 20 && quante(1) > 5 && v.iter().all(|p| ammessa(p.id)));
        assert!(v.iter().all(|p| !p.info.is_empty() && p.icona > 0), "{:?}", v.iter().find(|p| p.info.is_empty()));
    }
}
