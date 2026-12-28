//! Arena: catalogo, scelta e stato. L'accordo col motore e' in arena/LEGGIMI.md: ci si parla solo con questi file.
use std::{collections::BTreeMap, path::PathBuf};

// ---- JSON, quanto basta per questi file ----
#[derive(Clone, PartialEq, Debug)]
pub enum J {
    Nullo,
    Si(bool),
    Num(f64),
    Testo(String),
    Lista(Vec<J>),
    Mappa(BTreeMap<String, J>),
}
struct Lettore<'a>(&'a [u8], usize);
impl Lettore<'_> {
    fn salta(&mut self) {
        while self.0.get(self.1).is_some_and(|c| c.is_ascii_whitespace()) {
            self.1 += 1;
        }
    }
    fn c(&mut self, c: u8) -> Option<()> {
        self.salta();
        (self.0.get(self.1) == Some(&c)).then(|| self.1 += 1)
    }
    fn parola(&mut self, p: &str, v: J) -> Option<J> {
        self.0[self.1..].starts_with(p.as_bytes()).then(|| {
            self.1 += p.len();
            v
        })
    }
    fn codice(&mut self) -> Option<u32> {
        let t = std::str::from_utf8(self.0.get(self.1..self.1 + 4)?).ok()?;
        self.1 += 4;
        u32::from_str_radix(t, 16).ok()
    }
    fn testo(&mut self) -> Option<String> {
        self.c(b'"')?;
        let mut v = vec![];
        loop {
            let c = *self.0.get(self.1)?;
            self.1 += 1;
            match c {
                b'"' => return String::from_utf8(v).ok(),
                b'\\' => {
                    let e = *self.0.get(self.1)?;
                    self.1 += 1;
                    let x = match e {
                        b'n' => '\n',
                        b't' => '\t',
                        b'r' => '\r',
                        b'b' => '\u{8}',
                        b'f' => '\u{c}',
                        b'u' => {
                            let mut n = self.codice()?;
                            if (0xd800..0xdc00).contains(&n) && self.0[self.1..].starts_with(b"\\u") {
                                self.1 += 2;
                                n = 0x10000 + ((n - 0xd800) << 10) + self.codice()?.checked_sub(0xdc00)?;
                            }
                            char::from_u32(n)?
                        }
                        c => c as char,
                    };
                    v.extend(x.encode_utf8(&mut [0; 4]).as_bytes());
                }
                c => v.push(c),
            }
        }
    }
    fn valore(&mut self, fondo: u32) -> Option<J> {
        if fondo == 0 {
            return None;
        }
        self.salta();
        match *self.0.get(self.1)? {
            b'"' => self.testo().map(J::Testo),
            b'n' => self.parola("null", J::Nullo),
            b't' => self.parola("true", J::Si(true)),
            b'f' => self.parola("false", J::Si(false)),
            b'[' => {
                self.1 += 1;
                let mut v = vec![];
                if self.c(b']').is_some() {
                    return Some(J::Lista(v));
                }
                loop {
                    v.push(self.valore(fondo - 1)?);
                    if self.c(b',').is_none() {
                        return self.c(b']').map(|_| J::Lista(v));
                    }
                }
            }
            b'{' => {
                self.1 += 1;
                let mut v = BTreeMap::new();
                if self.c(b'}').is_some() {
                    return Some(J::Mappa(v));
                }
                loop {
                    self.salta();
                    let k = self.testo()?;
                    self.c(b':')?;
                    v.insert(k, self.valore(fondo - 1)?);
                    if self.c(b',').is_none() {
                        return self.c(b'}').map(|_| J::Mappa(v));
                    }
                }
            }
            _ => {
                let da = self.1;
                while self.0.get(self.1).is_some_and(|c| b"+-.eE0123456789".contains(c)) {
                    self.1 += 1;
                }
                std::str::from_utf8(&self.0[da..self.1]).ok()?.parse().ok().map(J::Num)
            }
        }
    }
}
const NULLO: J = J::Nullo;
impl J {
    pub fn leggi(t: &str) -> Option<J> {
        let mut l = Lettore(t.trim_start_matches('\u{feff}').as_bytes(), 0);
        let v = l.valore(32)?;
        l.salta();
        (l.1 == l.0.len()).then_some(v)
    }
    fn di(&self, k: &str) -> &J {
        match self {
            J::Mappa(m) => m.get(k).unwrap_or(&NULLO),
            _ => &NULLO,
        }
    }
    fn lista(&self) -> &[J] {
        match self {
            J::Lista(v) => v,
            _ => &[],
        }
    }
    fn testo(&self) -> Option<&str> {
        match self {
            J::Testo(t) => Some(t),
            _ => None,
        }
    }
    fn str(&self) -> String {
        self.testo().unwrap_or("").into()
    }
    fn num(&self) -> Option<u32> {
        match self {
            J::Num(n) if *n >= 0.0 && *n <= u32::MAX as f64 && n.fract() == 0.0 => Some(*n as u32),
            _ => None,
        }
    }
    fn si(&self) -> Option<bool> {
        match self {
            J::Si(b) => Some(*b),
            _ => None,
        }
    }
}

// ---- catalogo ----
#[derive(Debug)]
pub struct Boss {
    pub id: u32,
    pub nome: String,
    pub categorie: Vec<usize>,
    pub difficolta: Vec<usize>,
    pub pronto: bool,
    pub daybreak: bool,
}
#[derive(Debug)]
pub struct Arma {
    pub id: u32,
    pub nome: String,
    pub tipo: usize,
    pub livello: u32,
    /// Numero ed elemento delle altre versioni.
    pub varianti: Vec<(u32, String)>,
    pub effetti: usize,
    pub gruppo: Vec<u32>,
}
#[derive(Debug)]
pub struct Effetto {
    pub id: u32,
    pub nome: String,
    pub info: String,
    pub categoria: usize,
    pub famiglia: Option<u32>,
}
#[derive(Default, Debug)]
pub struct Catalogo {
    pub categorie: Vec<String>,
    /// Numero per il motore e nome da mostrare.
    pub difficolta: Vec<(String, String)>,
    /// Livello massimo del giocatore: 15 come nel gioco, se il catalogo non dice altro.
    pub livelli: u32,
    pub boss: Vec<Boss>,
    pub armi: Vec<Arma>,
    pub tipi: Vec<String>,
    pub categorie_effetti: Vec<String>,
    pub effetti: Vec<Effetto>,
    pub posti: usize,
    pub posti_effetti: usize,
}
impl Catalogo {
    pub fn da(t: &str) -> Option<Catalogo> {
        let j = J::leggi(t)?;
        let coppie = |k: &str| j.di(k).lista().iter().map(|x| (x.di("id").str(), x.di("nome").str())).collect::<Vec<_>>();
        let (cat, difficolta) = (coppie("categorie"), coppie("difficolta"));
        let quali = |x: &J, v: &[(String, String)]| x.lista().iter().filter_map(|i| v.iter().position(|c| Some(c.0.as_str()) == i.testo())).collect::<Vec<_>>();
        let boss: Vec<Boss> = j.di("boss").lista().iter().filter_map(|b| {
            Some(Boss { id: b.di("id").num()?, nome: b.di("nome").str(), categorie: quali(b.di("categorie"), &cat), difficolta: quali(b.di("difficolta"), &difficolta), pronto: b.di("pronto").si() == Some(true), daybreak: b.di("aggiunto_da_daybreak").si() == Some(true) })
        }).filter(|b| !b.categorie.is_empty() && !b.difficolta.is_empty()).collect();
        let eff = j.di("effetti");
        let gruppi: Vec<Vec<u32>> = eff.di("gruppi").lista().iter().map(|g| g.lista().iter().filter_map(J::num).collect()).collect();
        let mut tipi: Vec<String> = vec![];
        let armi: Vec<Arma> = j.di("armi").lista().iter().filter_map(|a| {
            let (id, t) = (a.di("id").num()?, a.di("tipo").str());
            let tipo = tipi.iter().position(|x| *x == t).unwrap_or_else(|| {
                tipi.push(t);
                tipi.len() - 1
            });
            let varianti = a.di("varianti").lista().iter().filter_map(|v| Some((v.di("id").num()?, v.di("elemento").str()))).collect();
            let gruppo = a.di("effetti_gruppo").num().and_then(|g| gruppi.get(g as usize)).cloned().unwrap_or_default();
            Some(Arma { id, nome: a.di("nome").str(), tipo, livello: a.di("livello_massimo").num().unwrap_or(0), varianti, effetti: a.di("effetti_massimo").num().unwrap_or(0) as usize, gruppo })
        }).collect();
        let categorie_effetti: Vec<String> = eff.di("categorie").lista().iter().map(J::str).collect();
        let effetti = eff.di("elenco").lista().iter().filter_map(|e| {
            Some(Effetto { id: e.di("id").num()?, nome: e.di("nome").str(), info: e.di("info").str(), categoria: categorie_effetti.iter().position(|c| Some(c.as_str()) == e.di("categoria").testo())?, famiglia: e.di("famiglia").num() })
        }).collect();
        let c = Catalogo { categorie: cat.into_iter().map(|c| c.1).collect(), difficolta, livelli: j.di("livello_giocatore_massimo").num().unwrap_or(15).clamp(1, 15), boss, armi, tipi, categorie_effetti, effetti, posti: j.di("armi_massime").num().unwrap_or(6).clamp(1, 6) as usize, posti_effetti: eff.di("massimo").num().unwrap_or(0).min(3) as usize };
        (!c.boss.is_empty() && !c.armi.is_empty()).then_some(c)
    }
    pub fn boss(&self, id: u32) -> Option<&Boss> {
        self.boss.iter().find(|b| b.id == id)
    }
    /// L'arma a cui appartiene un numero, che puo' essere di una variante.
    pub fn arma(&self, id: u32) -> Option<&Arma> {
        self.armi.iter().find(|a| a.id == id || a.varianti.iter().any(|v| v.0 == id))
    }
    pub fn effetto(&self, id: u32) -> Option<&Effetto> {
        self.effetti.iter().find(|e| e.id == id)
    }
    /// Boss di una categoria; se due hanno lo stesso nome prendono un numero.
    pub fn della(&self, categoria: usize) -> Vec<(&Boss, String)> {
        let v: Vec<&Boss> = self.boss.iter().filter(|b| b.categorie.contains(&categoria)).collect();
        v.iter().enumerate().map(|(i, b)| {
            let uguali = v.iter().filter(|x| x.nome == b.nome).count();
            let n = v[..=i].iter().filter(|x| x.nome == b.nome).count();
            (*b, if uguali > 1 { format!("{} {n}", b.nome) } else { b.nome.clone() })
        }).collect()
    }
    pub fn nome_boss(&self, id: Option<u32>) -> String {
        let Some(b) = id.and_then(|i| self.boss(i)) else { return "Boss casuale".into() };
        self.della(b.categorie[0]).into_iter().find(|x| x.0.id == b.id).map_or(b.nome.clone(), |x| x.1)
    }
}

// ---- scelta ----
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Posto {
    Vuoto,
    Caso,
    Arma(u32),
}
pub const MODI: [(&str, &str); 3] = [("nessuna", "Di partenza"), ("casuali", "Casuali"), ("scelte", "Scelte")];
pub const SCELTE: usize = 2;
#[derive(Clone, PartialEq, Debug)]
pub struct Scelta {
    pub attiva: bool,
    /// Senza numero e' casuale.
    pub boss: Option<u32>,
    pub difficolta: usize,
    /// Livello del personaggio: ognuno il suo, come le armi.
    pub livello: u32,
    pub modo: usize,
    pub armi: Vec<Posto>,
    /// Per ogni arma: niente = originale, 0 = nessun effetto, altrimenti il suo numero.
    pub effetti: Vec<[Option<u32>; 3]>,
}
impl Scelta {
    pub fn vuota(c: &Catalogo) -> Self {
        Scelta { attiva: false, boss: None, difficolta: 0, livello: c.livelli, modo: 0, armi: vec![Posto::Vuoto; c.posti], effetti: vec![[None; 3]; c.posti] }
    }
    pub fn da(t: &str, c: &Catalogo) -> Option<Self> {
        let j = J::leggi(t)?;
        let a = j.di("armi");
        let mut s = Scelta::vuota(c);
        s.attiva = j.di("attiva").si()?;
        s.boss = j.di("boss").num().filter(|b| c.boss(*b).is_some());
        s.difficolta = c.difficolta.iter().position(|d| Some(d.0.as_str()) == j.di("difficolta").testo()).unwrap_or(0);
        s.livello = j.di("livello").num().unwrap_or(c.livelli).clamp(1, c.livelli);
        s.modo = MODI.iter().position(|m| Some(m.0) == a.di("modo").testo()).unwrap_or(0);
        for (p, x) in s.armi.iter_mut().zip(a.di("elenco").lista()) {
            *p = match x {
                J::Testo(t) if t == "casuale" => Posto::Caso,
                x => x.num().filter(|i| c.arma(*i).is_some()).map_or(Posto::Vuoto, Posto::Arma),
            };
        }
        for (p, x) in s.effetti.iter_mut().zip(a.di("effetti").lista()) {
            for (e, y) in p.iter_mut().zip(x.lista()) {
                *e = y.num();
            }
        }
        s.sistema(c);
        Some(s)
    }
    /// Toglie quello che il catalogo non permette: difficolta', effetti di troppo, non ammessi o in conflitto.
    pub fn sistema(&mut self, c: &Catalogo) {
        if let Some(b) = self.boss.and_then(|b| c.boss(b)) {
            if !b.difficolta.contains(&self.difficolta) {
                self.difficolta = b.difficolta[0];
            }
        }
        for i in 0..self.armi.len() {
            let arma = if let Posto::Arma(a) = self.armi[i] { c.arma(a) } else { None };
            for k in 0..3 {
                let Some(e) = self.effetti[i][k] else { continue };
                let buono = arma.is_some_and(|a| k < a.effetti.min(c.posti_effetti) && (e == 0 || (a.gruppo.contains(&e) && c.effetto(e).is_some())));
                if !buono || contrasta(c, &self.effetti[i][..k], usize::MAX, e) {
                    self.effetti[i][k] = None;
                }
            }
        }
    }
    pub fn testo(&self, c: &Catalogo) -> String {
        let armi: Vec<String> = self.armi.iter().map(|p| match p {
            Posto::Vuoto => "null".into(),
            Posto::Caso => "\"casuale\"".into(),
            Posto::Arma(a) => a.to_string(),
        }).collect();
        let numero = |e: &Option<u32>| e.map_or("null".into(), |e| e.to_string());
        let effetti: Vec<String> = self.effetti.iter().map(|v| format!("      [{}]", v[..c.posti_effetti].iter().map(numero).collect::<Vec<_>>().join(", "))).collect();
        format!(
            "{{\n  \"versione\": 2,\n  \"attiva\": {},\n  \"boss\": {},\n  \"difficolta\": \"{}\",\n  \"livello\": {},\n  \"armi\": {{\n    \"modo\": \"{}\",\n    \"elenco\": [{}],\n    \"effetti\": [\n{}\n    ]\n  }}\n}}\n",
            self.attiva, self.boss.map_or("\"casuale\"".into(), |b| b.to_string()), c.difficolta[self.difficolta].0, self.livello, MODI[self.modo].0, armi.join(", "), effetti.join(",\n"))
    }
}
/// "Arena attiva" in un `scelta.json`; un file rotto vale spenta.
pub fn attiva(t: &str) -> bool {
    J::leggi(t).is_some_and(|j| j.di("attiva").si() == Some(true))
}
/// Lo stesso effetto, o uno della stessa famiglia, e' gia' in un altro posto?
pub fn contrasta(c: &Catalogo, posti: &[Option<u32>], tranne: usize, e: u32) -> bool {
    let fam = |e: u32| c.effetto(e).and_then(|x| x.famiglia);
    e != 0 && posti.iter().enumerate().any(|(k, x)| k != tranne && x.is_some_and(|x| x != 0 && (x == e || (fam(x).is_some() && fam(x) == fam(e)))))
}

// ---- stato del motore ----
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Motore {
    pub fase: String,
    pub messaggio: String,
    pub ospite: Option<bool>,
}
impl Motore {
    pub fn da(t: &str) -> Option<Self> {
        let j = J::leggi(t)?;
        Some(Motore { fase: j.di("fase").testo()?.into(), messaggio: j.di("messaggio").str(), ospite: j.di("ospite").si() })
    }
    pub fn dice(m: &Option<Motore>) -> String {
        let Some(m) = m else { return "Motore dell'arena non installato".into() };
        if !m.messaggio.is_empty() {
            return m.messaggio.clone();
        }
        match m.fase.as_str() {
            "pronta" => "Motore pronto",
            "spenta" => "Motore spento",
            "in_viaggio" => "In viaggio verso il boss",
            "dal_boss" => "Siete dal boss",
            _ => "Errore del motore",
        }.into()
    }
}

// ---- file ----
/// `Italiano e reliquie/arena/`, cioe' `../../arena` dalla cartella della dll.
pub fn cartella() -> Option<PathBuf> {
    Some(crate::cartella_dll()?.parent()?.parent()?.join("arena"))
}
pub fn leggi_file(nome: &str) -> Option<String> {
    std::fs::read_to_string(cartella()?.join(nome)).ok()
}
/// Prima un file provvisorio e poi il nome vero: il motore non legge mai un file a meta'.
pub fn salva(testo: &str) -> Result<(), String> {
    let c = cartella().ok_or("cartella dell'arena sconosciuta")?;
    let tmp = c.join("scelta.json.tmp");
    std::fs::write(&tmp, testo).and_then(|_| std::fs::rename(&tmp, c.join("scelta.json"))).map_err(|e| e.to_string())
}

#[cfg(test)]
pub mod prove {
    use super::*;
    /// Il catalogo vero di kyrei71, coi boss segnati pronti se serve.
    pub fn catalogo(pronti: bool) -> Catalogo {
        let mut c = Catalogo::da(include_str!("../../arena/catalogo.json")).unwrap();
        if pronti {
            c.boss.iter_mut().for_each(|b| b.pronto = true);
        }
        c
    }
    #[test]
    fn legge_il_catalogo_vero() {
        let c = catalogo(false);
        assert_eq!((c.categorie.len(), c.difficolta.len(), c.posti, c.posti_effetti), (6, 6, 6, 3));
        assert!(c.boss.len() > 200 && c.armi.len() > 500 && c.effetti.len() > 250);
        // ogni effetto ammesso per un'arma esiste
        assert!(c.armi.iter().all(|a| a.effetti == 0 || a.gruppo.iter().all(|e| c.effetto(*e).is_some())));
        for k in 0..6 {
            let nomi: Vec<String> = c.della(k).into_iter().map(|x| x.1).collect();
            assert_eq!(nomi.iter().collect::<std::collections::BTreeSet<_>>().len(), nomi.len(), "nomi doppi");
        }
    }
    #[test]
    fn scelta_va_e_torna() {
        let c = catalogo(true);
        let tre = c.armi.iter().find(|a| a.effetti == 3 && !a.varianti.is_empty()).unwrap();
        let mut s = Scelta::vuota(&c);
        (s.attiva, s.boss, s.difficolta, s.livello, s.modo) = (true, Some(c.boss[3].id), 4, 7, SCELTE);
        s.armi[0] = Posto::Arma(tre.varianti[0].0);
        s.armi[1] = Posto::Caso;
        s.effetti[0] = [Some(tre.gruppo[0]), None, Some(0)];
        let t = s.testo(&c);
        assert_eq!(Scelta::da(&t, &c).unwrap(), s);
        assert_eq!(J::leggi(&t).unwrap().di("versione"), &J::Num(2.0));
        assert_eq!(J::leggi(&t).unwrap().di("livello"), &J::Num(7.0));
        // i file di prima non hanno il livello: vale il massimo; un numero sbagliato torna nei limiti
        for (x, atteso) in [("", 15), ("\"livello\": 0,", 1), ("\"livello\": 99,", 15)] {
            assert_eq!(Scelta::da(&t.replace("\"livello\": 7,", x), &c).unwrap().livello, atteso);
        }
        // effetti su un'arma casuale, in un posto vuoto o di troppo non restano
        s.effetti[1][0] = Some(tre.gruppo[0]);
        s.effetti[2][0] = Some(0);
        s.effetti[0][1] = Some(tre.gruppo[0]);
        s.sistema(&c);
        assert_eq!(s.effetti[..3], [[Some(tre.gruppo[0]), None, Some(0)], [None; 3], [None; 3]]);
    }
    #[test]
    fn esempio_dell_accordo_e_file_rotti() {
        let c = catalogo(false);
        let m = include_str!("../../arena/LEGGIMI.md");
        let es = &m[m.find("```json").unwrap() + 7..];
        let s = Scelta::da(&es[..es.find("```").unwrap()], &c).unwrap();
        assert_eq!((s.boss, s.modo, s.armi[1]), (Some(907920000), SCELTE, Posto::Caso));
        for t in ["", "{", "[1,", "{\"attiva\":tru", "\"\\u12", &"[".repeat(500)] {
            assert!(!attiva(t) && J::leggi(t).is_none() && Scelta::da(t, &c).is_none() && Catalogo::da(t).is_none() && Motore::da(t).is_none());
        }
        assert_eq!(J::leggi(r#""\u00e8 \"\ud83d\ude00""#), Some(J::Testo("è \"😀".into())));
        assert_eq!(Motore::da(r#"{"fase":"pronta","messaggio":"","ospite":null}"#).unwrap().ospite, None);
    }
}
