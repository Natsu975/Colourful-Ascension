//! Arena: catalogo, scelta e stato. L'accordo col motore e' in arena/LEGGIMI.md: ci si parla solo con questi file.
use crate::passive::{ammessa, CONTI};
use std::{collections::{BTreeMap, BTreeSet, HashSet}, path::PathBuf};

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
    pub fn di(&self, k: &str) -> &J {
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
    pub fn num(&self) -> Option<u32> {
        match self {
            J::Num(n) if *n >= 0.0 && *n <= u32::MAX as f64 && n.fract() == 0.0 => Some(*n as u32),
            _ => None,
        }
    }
    pub fn si(&self) -> Option<bool> {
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
    /// Il motore lo sa mettere: lo dice la sua tabella, e gli altri del catalogo non si leggono nemmeno.
    pub pronto: bool,
}
#[derive(Debug)]
pub struct Arma {
    pub id: u32,
    pub nome: String,
    pub tipo: usize,
    pub livello: u32,
    /// Numero, elemento e nome delle altre versioni.
    pub varianti: Vec<(u32, String, String)>,
    pub effetti: usize,
    pub gruppo: Vec<u32>,
}
impl Arma {
    /// Il nome di una sua versione, per esempio "Pugnale incendiario".
    pub fn nome_di(&self, id: u32) -> &str {
        self.varianti.iter().find(|v| v.0 == id).map_or(&self.nome, |v| &v.2)
    }
}
#[derive(Debug)]
pub struct Effetto {
    pub id: u32,
    pub nome: String,
    /// Cosa fa, in una frase.
    pub info: String,
    pub categoria: usize,
    pub famiglia: Option<u32>,
}
/// Toglie i nomi che nessuno usa piu', e rimette a posto chi li indicava.
fn restano(nomi: &mut Vec<String>, chi: Vec<&mut usize>) {
    let usati: BTreeSet<usize> = chi.iter().map(|k| **k).collect();
    chi.into_iter().for_each(|k| *k = usati.range(..*k).count());
    let mut i = 0..;
    nomi.retain(|_| i.next().is_some_and(|i| usati.contains(&i)));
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
            let id = b.di("id").num()?;
            Some(Boss { id, nome: nome_aggiunto(crate::boss::aggiunti(), id).map_or_else(|| b.di("nome").str(), String::from), categorie: quali(b.di("categorie"), &cat), difficolta: quali(b.di("difficolta"), &difficolta), pronto: crate::boss::cerca(id).is_some() })
        }).filter(|b| b.pronto && !b.categorie.is_empty() && !b.difficolta.is_empty()).collect();
        let eff = j.di("effetti");
        let gruppi: Vec<Vec<u32>> = eff.di("gruppi").lista().iter().map(|g| g.lista().iter().filter_map(J::num).collect()).collect();
        let mut tipi: Vec<String> = vec![];
        let armi: Vec<Arma> = j.di("armi").lista().iter().filter_map(|a| {
            let (id, t) = (a.di("id").num()?, a.di("tipo").str());
            let tipo = tipi.iter().position(|x| *x == t).unwrap_or_else(|| {
                tipi.push(t);
                tipi.len() - 1
            });
            let nome = a.di("nome").str();
            let varianti = a.di("varianti").lista().iter().filter_map(|v| {
                let e = v.di("elemento").str();
                Some((v.di("id").num()?, e.clone(), v.di("nome").testo().map_or(format!("{nome}, {e}"), String::from)))
            }).collect();
            let gruppo = a.di("effetti_gruppo").num().and_then(|g| gruppi.get(g as usize)).cloned().unwrap_or_default();
            Some(Arma { id, nome, tipo, livello: a.di("livello_massimo").num().unwrap_or(0), varianti, effetti: a.di("effetti_massimo").num().unwrap_or(0) as usize, gruppo })
        }).collect();
        let categorie_effetti: Vec<String> = eff.di("categorie").lista().iter().map(J::str).collect();
        let effetti = eff.di("elenco").lista().iter().filter_map(|e| {
            Some(Effetto { id: e.di("id").num()?, nome: e.di("nome").str(), info: e.di("info").str(), categoria: categorie_effetti.iter().position(|c| Some(c.as_str()) == e.di("categoria").testo())?, famiglia: e.di("famiglia").num() })
        }).collect();
        let c = Catalogo { categorie: cat.into_iter().map(|c| c.1).collect(), difficolta, livelli: j.di("livello_giocatore_massimo").num().unwrap_or(15).clamp(1, 15), boss, armi, tipi, categorie_effetti, effetti, posti: j.di("armi_massime").num().unwrap_or(6).clamp(1, 6) as usize, posti_effetti: eff.di("massimo").num().unwrap_or(0).min(3) as usize };
        (!c.boss.is_empty() && !c.armi.is_empty()).then_some(c)
    }
    /// Il catalogo per il gioco che e' aperto: restano solo i boss, le armi e gli effetti che ha.
    pub fn del_gioco(t: &str) -> Option<Catalogo> {
        #[allow(unused_mut)]
        let mut c = Catalogo::da(t)?;
        #[cfg(not(test))]
        c.togli(&crate::tabelle::numeri("EQUIP_PARAM_WEAPON_ST"), &crate::tabelle::numeri("ATTACHEFFECT_PARAM_ST"), &crate::tabelle::numeri("NPC_PARAM_ST"));
        Some(c)
    }
    /// `armi`, `effetti`, `schede` (dei boss): i numeri che il gioco ha. Una tabella vuota non e' ancora caricata: di quella non si toglie niente.
    /// Spariscono anche le categorie e i tipi rimasti vuoti.
    fn togli(&mut self, armi: &HashSet<i32>, effetti: &HashSet<i32>, schede: &HashSet<i32>) {
        if !schede.is_empty() {
            self.boss.retain(|b| !matches!(crate::boss::cerca(b.id).map(|v| v.dove), Some(crate::boss::Dove::Colosseo(_, _, scheda)) if !schede.contains(&scheda)));
        }
        if !effetti.is_empty() {
            self.effetti.retain(|e| effetti.contains(&(e.id as i32)));
            self.armi.iter_mut().for_each(|a| a.gruppo.retain(|e| effetti.contains(&(*e as i32))));
        }
        if !armi.is_empty() {
            self.armi.retain(|a| armi.contains(&(a.id as i32)));
            self.armi.iter_mut().for_each(|a| a.varianti.retain(|v| armi.contains(&(v.0 as i32))));
        }
        restano(&mut self.tipi, self.armi.iter_mut().map(|a| &mut a.tipo).collect());
        restano(&mut self.categorie, self.boss.iter_mut().flat_map(|b| b.categorie.iter_mut()).collect());
        restano(&mut self.categorie_effetti, self.effetti.iter_mut().map(|e| &mut e.categoria).collect());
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
    pub fn malus(&self, e: &Effetto) -> bool {
        self.categorie_effetti.get(e.categoria).is_some_and(|c| c == "Svantaggi")
    }
    /// I primi due posti sono per i bonus, il terzo per il malus.
    pub fn va_nel_posto(&self, k: usize, e: &Effetto) -> bool {
        self.malus(e) == (k == POSTO_MALUS)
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
/// La rarita' con cui arriva un'arma.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Rarita {
    /// La sua, come in partita.
    #[default]
    Sua,
    /// Piu' alta di tanti gradini.
    Piu(u32),
    /// Rossa, come nella Profondita': con un malus e gli effetti di li'.
    Rossa,
}
impl Rarita {
    pub fn gradino(self) -> u32 {
        if let Rarita::Piu(n) = self { n } else { 0 }
    }
}
const ROSSA: &str = "profondita";
pub const MODI: [(&str, &str); 3] = [("nessuna", "Di partenza"), ("casuali", "Casuali"), ("scelte", "Scelte")];
pub const SCELTE: usize = 2;
const COMPAGNO: &str = "compagno";
#[derive(Clone, PartialEq, Debug)]
pub struct Scelta {
    pub attiva: bool,
    /// Senza numero e' casuale, o quello di un compagno.
    pub boss: Option<u32>,
    /// Boss e difficolta' li sceglie un compagno: qui si scelgono solo armi e livello.
    pub segue: bool,
    pub difficolta: usize,
    /// Livello del personaggio: ognuno il suo, come le armi.
    pub livello: u32,
    pub modo: usize,
    /// Le armi le ha scelte il giocatore, fosse anche "Di partenza": senza, non si parte.
    pub confermate: bool,
    pub armi: Vec<Posto>,
    /// Per ogni arma: niente = originale, 0 = nessun effetto, altrimenti il suo numero.
    pub effetti: Vec<[Option<u32>; 3]>,
    /// Per ogni arma: abilita' e due incantesimi. Niente = quelli che da' il gioco.
    pub poteri: Vec<[Option<u32>; 3]>,
    pub rarita: Vec<Rarita>,
    /// Bonus permanenti (PermanentBuffParam) da avere prima del boss.
    pub passive: Vec<u32>,
    /// Quante cose fatte, nell'ordine di `passive::CONTI`.
    pub conteggi: [u32; CONTI.len()],
    /// Valgono tutte e sei le reliquie, come nella Profondita', o solo le prime tre.
    pub sei_reliquie: bool,
    /// Ci si rialza ogni volta.
    pub respawn: bool,
    /// Boss Rush: una serie di tre boss al posto di uno solo.
    pub rush: bool,
    pub serie: Quale,
    /// I tre boss della propria serie; niente = uno a caso.
    pub tua: [Option<u32>; 3],
}
/// Quale serie della Boss Rush.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Quale {
    /// I tre boss del giorno 1 sorteggiati a ogni partenza.
    #[default]
    Caso,
    /// Quella fatta dal giocatore: i boss sono in `Scelta::tua`.
    Tua,
}
const TUA: &str = "tua";
impl Scelta {
    pub fn vuota(c: &Catalogo) -> Self {
        Scelta { attiva: true, boss: None, segue: false, difficolta: 0, livello: c.livelli, modo: 0, confermate: false, armi: vec![Posto::Vuoto; c.posti], effetti: vec![[None; 3]; c.posti], poteri: vec![[None; 3]; c.posti], rarita: vec![Rarita::Sua; c.posti], passive: vec![], conteggi: [0; CONTI.len()], sei_reliquie: false, respawn: false, rush: false, serie: Quale::Caso, tua: [None; 3] }
    }
    pub fn da(t: &str, c: &Catalogo) -> Option<Self> {
        let j = J::leggi(t)?;
        let a = j.di("armi");
        let mut s = Scelta::vuota(c);
        j.di("attiva").si()?;
        s.boss = j.di("boss").num().filter(|b| c.boss(*b).is_some());
        s.segue = j.di("boss").testo() == Some(COMPAGNO);
        let grado = |j: &J| c.difficolta.iter().position(|d| Some(d.0.as_str()) == j.testo()).unwrap_or(0);
        s.difficolta = grado(j.di("difficolta"));
        let r = j.di("boss_rush");
        s.rush = r.di("attivo").si() == Some(true);
        // fino alla 1.8 c'era anche il numero di una serie pronta: adesso e' una a caso
        s.serie = if r.di("ultimo").testo() == Some(TUA) { Quale::Tua } else { Quale::Caso };
        for (p, x) in s.tua.iter_mut().zip(r.di("tua").lista()) {
            *p = x.num().filter(|b| crate::boss::da_serie(*b).is_some());
        }
        s.livello = j.di("livello").num().unwrap_or(c.livelli).clamp(1, c.livelli);
        s.modo = MODI.iter().position(|m| Some(m.0) == a.di("modo").testo()).unwrap_or(0);
        // nei file di prima non c'e': "Di partenza" poteva essere solo perche' nessuno aveva scelto
        s.confermate = a.di("confermate").si().unwrap_or(s.modo != 0);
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
        for (p, x) in s.poteri.iter_mut().zip(a.di("abilita").lista()) {
            p[0] = x.num();
        }
        for (p, x) in s.poteri.iter_mut().zip(a.di("incantesimi").lista()) {
            p[1..].iter_mut().zip(x.lista()).for_each(|(e, y)| *e = y.num());
        }
        for (r, x) in s.rarita.iter_mut().zip(a.di("rarita").lista()) {
            *r = if x.testo() == Some(ROSSA) { Rarita::Rossa } else { x.num().map_or(Rarita::Sua, Rarita::Piu) };
        }
        s.passive = j.di("passive").lista().iter().filter_map(J::num).collect();
        s.conteggi.iter_mut().zip(j.di("conteggi").lista()).for_each(|(n, x)| *n = x.num().unwrap_or(0));
        s.sei_reliquie = j.di("reliquie").num() == Some(6);
        s.respawn = j.di("respawn").si() == Some(true);
        s.sistema(c);
        Some(s)
    }
    /// Toglie quello che il catalogo non permette: difficolta', effetti di troppo, non ammessi o in conflitto.
    /// Abilita' e incantesimi possibili li sanno solo le tabelle del gioco: li guarda `Poteri::sistema`.
    pub fn sistema(&mut self, c: &Catalogo) {
        if let Some(b) = self.boss.and_then(|b| c.boss(b)) {
            if !b.difficolta.contains(&self.difficolta) {
                self.difficolta = b.difficolta[0];
            }
        }
        for i in 0..self.armi.len() {
            let arma = if let Posto::Arma(a) = self.armi[i] { c.arma(a) } else { None };
            // nelle scelte di prima il malus poteva stare in qualunque posto
            let malus = |e: Option<u32>| e.and_then(|e| c.effetto(e)).is_some_and(|e| c.malus(e));
            if let Some(k) = (0..POSTO_MALUS).find(|k| malus(self.effetti[i][*k]) && !malus(self.effetti[i][POSTO_MALUS])) {
                self.effetti[i].swap(k, POSTO_MALUS);
            }
            for k in 0..3 {
                let Some(e) = self.effetti[i][k] else { continue };
                let buono = arma.is_some_and(|a| k < a.effetti.min(c.posti_effetti) && (e == 0 || a.gruppo.contains(&e) && c.effetto(e).is_some_and(|e| c.va_nel_posto(k, e))));
                if !buono || contrasta(c, &self.effetti[i][..k], usize::MAX, e) {
                    self.effetti[i][k] = None;
                }
            }
            if arma.is_none() {
                self.poteri[i] = [None; 3];
            }
            // il gradino va da 1 al livello massimo dell'arma; se puo' essere rossa lo sa `Poteri::rarita`
            let buona = arma.is_some_and(|a| if let Rarita::Piu(n) = self.rarita[i] { (1..=a.livello).contains(&n) } else { true });
            if !buona {
                self.rarita[i] = Rarita::Sua;
            }
        }
        let mut viste: Vec<u32> = vec![];
        self.passive.retain(|p| {
            let nuova = ammessa(*p) && !viste.contains(p);
            viste.extend(nuova.then_some(*p));
            nuova
        });
        self.conteggi.iter_mut().zip(&CONTI).for_each(|(n, c)| *n = (*n).min(c.massimo));
    }
    /// Cosa manca alle armi per poter partire: niente = si puo'.
    pub fn manca(&self) -> &'static str {
        if !self.confermate {
            "Prima di partire scegli le tue armi"
        } else if self.modo == SCELTE && self.armi.iter().all(|p| *p == Posto::Vuoto) {
            "Scegli almeno un'arma, o torna a \"Di partenza\""
        } else {
            ""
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
        let abilita: Vec<String> = self.poteri.iter().map(|p| numero(&p[0])).collect();
        let incantesimi: Vec<String> = self.poteri.iter().map(|p| format!("[{}, {}]", numero(&p[1]), numero(&p[2]))).collect();
        let rarita: Vec<String> = self.rarita.iter().map(|r| match r {
            Rarita::Sua => "null".into(),
            Rarita::Piu(n) => n.to_string(),
            Rarita::Rossa => format!("\"{ROSSA}\""),
        }).collect();
        let numeri = |v: &[u32]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(", ");
        format!(
            "{{\n  \"versione\": 2,\n  \"attiva\": {},\n  \"boss\": {},\n  \"difficolta\": \"{}\",\n  \"livello\": {},\n  \"passive\": [{}],\n  \"conteggi\": [{}],\n  \"reliquie\": {},\n  \"respawn\": {},\n  \"boss_rush\": {{ \"attivo\": {}, \"ultimo\": {}, \"tua\": [{}] }},\n  \"armi\": {{\n    \"modo\": \"{}\",\n    \"confermate\": {},\n    \"elenco\": [{}],\n    \"rarita\": [{}],\n    \"effetti\": [\n{}\n    ],\n    \"abilita\": [{}],\n    \"incantesimi\": [{}]\n  }}\n}}\n",
            self.attiva, self.boss.map_or(format!("\"{}\"", if self.segue { COMPAGNO } else { "casuale" }), |b| b.to_string()), c.difficolta[self.difficolta].0, self.livello, numeri(&self.passive), numeri(&self.conteggi), if self.sei_reliquie { 6 } else { 3 }, self.respawn, self.rush, match self.serie { Quale::Caso => "null".into(), Quale::Tua => format!("\"{TUA}\"") }, self.tua.map(|b| numero(&b)).join(", "), MODI[self.modo].0, self.confermate, armi.join(", "), rarita.join(", "), effetti.join(",\n"), abilita.join(", "), incantesimi.join(", "))
    }
}
/// Dove sta il malus fra i tre effetti di un'arma.
pub const POSTO_MALUS: usize = 2;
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
/// Il nome scritto dopo `#` nella riga di un boss aggiunto: nel catalogo certi hanno solo il titolo, senza il nome con cui li si cerca.
fn nome_aggiunto(aggiunti: &str, id: u32) -> Option<&str> {
    let riga = aggiunti.lines().find(|r| r.strip_prefix("nemico ").and_then(|r| r.split_whitespace().next()?.parse().ok()) == Some(id))?;
    Some(riga.split_once('#')?.1.trim()).filter(|n| !n.is_empty())
}
pub fn leggi_file(nome: &str) -> Option<String> {
    std::fs::read_to_string(cartella()?.join(nome)).ok()
}
/// Prima un file provvisorio e poi il nome vero: il motore non legge mai un file a meta'.
pub fn salva(testo: &str) -> Result<(), String> {
    salva_in("scelta.json", testo)
}
pub fn salva_in(nome: &str, testo: &str) -> Result<(), String> {
    let c = cartella().ok_or("cartella dell'arena sconosciuta")?;
    let tmp = c.join(format!("{nome}.tmp"));
    std::fs::write(&tmp, testo).and_then(|_| std::fs::rename(&tmp, c.join(nome))).map_err(|e| e.to_string())
}

#[cfg(test)]
pub mod prove {
    use super::*;
    /// Il catalogo vero di kyrei71; con `false` si prova cosa succede se il motore non sa mettere nessun boss.
    pub fn catalogo(pronti: bool) -> Catalogo {
        let mut c = Catalogo::da(include_str!("../../arena/catalogo.json")).unwrap();
        assert!(c.boss.iter().all(|b| b.pronto));
        c.boss.iter_mut().for_each(|b| b.pronto = pronti);
        c
    }
    #[test]
    fn nome_dei_boss_aggiunti() {
        let f = "# elenco\nnemico 904957000 c5300 53000050 53001000 # Rellana, cavaliera della Luna gemella\r\nnemico 904967000 c5130 51300050 51300200\n";
        assert_eq!(nome_aggiunto(f, 904957000), Some("Rellana, cavaliera della Luna gemella"));
        assert_eq!((nome_aggiunto(f, 904967000), nome_aggiunto(f, 9), nome_aggiunto("", 904957000)), (None, None, None));
    }
    #[test]
    fn legge_il_catalogo_vero() {
        let c = catalogo(false);
        assert_eq!((c.categorie.len(), c.difficolta.len(), c.posti, c.posti_effetti), (11, 6, 6, 3));
        let in_piu: Vec<&str> = crate::boss::aggiunti().lines().filter(|r| r.starts_with("nemico ")).collect();
        assert!(c.boss.len() == 151 + in_piu.len() && c.armi.len() > 500 && c.effetti.len() > 250);
        assert!(in_piu.iter().all(|r| c.boss.iter().any(|b| r.ends_with(&format!("# {}", b.nome)))));
        // ogni effetto ammesso per un'arma esiste
        assert!(c.armi.iter().all(|a| a.effetti == 0 || a.gruppo.iter().all(|e| c.effetto(*e).is_some())));
        for k in 0..6 {
            let nomi: Vec<String> = c.della(k).into_iter().map(|x| x.1).collect();
            assert_eq!(nomi.iter().collect::<std::collections::BTreeSet<_>>().len(), nomi.len(), "nomi doppi");
        }
    }
    /// Le tabelle vere (PARAM = cartella con `base`): restano solo le cose del gioco.
    #[test]
    fn solo_cose_del_gioco() {
        let Ok(dove) = std::env::var("PARAM") else { return };
        let [armi, effetti, schede] = ["EquipParamWeapon", "AttachEffectParam", "NpcParam"].map(|nome| crate::boss::prove::numeri(&dove, "base", nome));
        let conta = |c: &Catalogo| (c.boss.len(), c.armi.len(), c.effetti.len(), c.tipi.len(), c.categorie.len(), c.categorie_effetti.len());
        let tutto = catalogo(true);
        let mut c = Catalogo::da(include_str!("../../arena/catalogo.json")).unwrap();
        c.togli(&HashSet::new(), &HashSet::new(), &HashSet::new());
        assert_eq!((c.armi.len(), c.effetti.len()), (tutto.armi.len(), tutto.effetti.len()), "tabelle non ancora caricate");
        c.togli(&armi, &effetti, &schede);
        println!("{:?} {:?} {:?}", conta(&c), c.categorie, c.tipi);
        assert_eq!((c.boss.len(), c.armi.len(), c.effetti.len()), (133 + 18, 521 - 133, 299 - 10));
        assert!(c.boss.iter().all(|b| b.pronto));
        // categorie e tipi sono quelli di prima, senza i vuoti
        for b in &c.boss {
            let di = |c: &Catalogo, b: &Boss| b.categorie.iter().map(|k| c.categorie[*k].clone()).collect::<Vec<_>>();
            assert_eq!(di(&c, b), di(&tutto, tutto.boss(b.id).unwrap()));
        }
        for a in &c.armi {
            assert!(armi.contains(&(a.id as i32)) && a.varianti.iter().all(|v| armi.contains(&(v.0 as i32))));
            let prima = tutto.arma(a.id).unwrap();
            assert!(c.tipi[a.tipo] == tutto.tipi[prima.tipo] && a.varianti.len() == prima.varianti.len());
            // ogni posto per gli effetti ha ancora qualcosa da scegliere
            assert!((0..a.effetti).all(|k| a.gruppo.iter().any(|e| c.va_nel_posto(k, c.effetto(*e).unwrap()))), "{}", a.nome);
        }
        assert!(c.effetti.iter().all(|e| effetti.contains(&(e.id as i32)) && c.categorie_effetti[e.categoria] == tutto.categorie_effetti[tutto.effetto(e.id).unwrap().categoria]));
        assert!((0..c.categorie.len()).all(|k| !c.della(k).is_empty()) && (0..c.tipi.len()).all(|k| c.armi.iter().any(|a| a.tipo == k)));
        // una scelta con cose che non ci sono piu' si apre lo stesso, e perde solo quelle
        let (boss, arma) = (902190000, tutto.armi.iter().find(|a| c.arma(a.id).is_none()).unwrap().id);
        let mut s = Scelta::vuota(&tutto);
        s.boss = Some(boss);
        s.armi[0] = Posto::Arma(arma);
        s.armi[1] = Posto::Arma(c.armi[0].id);
        let s = Scelta::da(&s.testo(&tutto), &c).unwrap();
        assert!(s.boss.is_none() && s.armi[0] != Posto::Arma(arma) && s.armi[1] == Posto::Arma(c.armi[0].id));
    }
    #[test]
    fn scelta_va_e_torna() {
        let c = catalogo(true);
        let tre = c.armi.iter().find(|a| a.effetti == 3 && !a.varianti.is_empty()).unwrap();
        let mut s = Scelta::vuota(&c);
        assert!(!s.manca().is_empty(), "appena aperta non si parte");
        (s.attiva, s.boss, s.difficolta, s.livello, s.modo, s.confermate) = (true, Some(c.boss[3].id), 4, 7, SCELTE, true);
        assert!(s.manca().contains("almeno un'arma"));
        s.armi[0] = Posto::Arma(tre.varianti[0].0);
        s.armi[1] = Posto::Caso;
        s.effetti[0] = [Some(tre.gruppo[0]), None, Some(0)];
        s.poteri[0] = [Some(4170), None, Some(6420)];
        s.rarita[0] = Rarita::Piu(1);
        (s.passive, s.conteggi[0], s.sei_reliquie, s.respawn) = (vec![8000000, 8970000], 3, true, true);
        let t = s.testo(&c);
        assert_eq!(Scelta::da(&t, &c).unwrap(), s);
        assert_eq!(J::leggi(&t).unwrap().di("versione"), &J::Num(2.0));
        assert_eq!(J::leggi(&t).unwrap().di("livello"), &J::Num(7.0));
        assert_eq!(s.manca(), "");
        // un file di prima: vale solo se le armi non erano quelle di partenza
        let vecchio = t.replace("    \"confermate\": true,\n", "");
        assert!(vecchio != t && Scelta::da(&vecchio, &c).unwrap().confermate && !Scelta::da(&vecchio.replace("scelte", "nessuna"), &c).unwrap().confermate);
        // abilita' e incantesimi nei file di prima non ci sono: valgono quelli del gioco
        let senza: Vec<&str> = t.lines().filter(|r| !r.contains("\"abilita\"") && !r.contains("\"incantesimi\"")).collect();
        let senza = senza.join("\n").replace("    ],\n  }", "    ]\n  }");
        assert_eq!(Scelta::da(&senza, &c).unwrap().poteri, [[None; 3]; 6]);
        // i file di prima non hanno il livello: vale il massimo; un numero sbagliato torna nei limiti
        for (x, atteso) in [("", 15), ("\"livello\": 0,", 1), ("\"livello\": 99,", 15)] {
            assert_eq!(Scelta::da(&t.replace("\"livello\": 7,", x), &c).unwrap().livello, atteso);
        }
        (s.boss, s.segue) = (None, true);
        assert_eq!(Scelta::da(&s.testo(&c), &c).unwrap(), s);
        // effetti su un'arma casuale, in un posto vuoto o di troppo non restano
        s.effetti[1][0] = Some(tre.gruppo[0]);
        s.effetti[2][0] = Some(0);
        s.effetti[0][1] = Some(tre.gruppo[0]);
        s.poteri[1] = [Some(4170), None, None];
        // rarita' di un'arma che non c'e' o troppo alta, passive doppie o che non stanno insieme, conteggi di troppo
        s.rarita[..3].copy_from_slice(&[Rarita::Piu(9), Rarita::Rossa, Rarita::Piu(1)]);
        (s.passive, s.conteggi[0]) = (vec![8000000, 8970000, 8000000, 9100010], 99);
        s.sistema(&c);
        assert_eq!((&s.rarita[..], &s.passive[..], s.conteggi[0]), (&[Rarita::Sua; 6][..], &[8000000, 8970000][..], 7));
        assert_eq!(s.poteri[..2], [[Some(4170), None, Some(6420)], [None; 3]]);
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
            assert!(J::leggi(t).is_none() && Scelta::da(t, &c).is_none() && Catalogo::da(t).is_none() && Motore::da(t).is_none());
        }
        assert_eq!(J::leggi(r#""\u00e8 \"\ud83d\ude00""#), Some(J::Testo("è \"😀".into())));
        assert_eq!(Motore::da(r#"{"fase":"pronta","messaggio":"","ospite":null}"#).unwrap().ospite, None);
    }
}
