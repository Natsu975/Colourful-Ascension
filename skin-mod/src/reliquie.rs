//! Regole delle reliquie: quali effetti possono stare insieme e su quale reliquia. Sono quelle di
//! `reliquie/pannello/regole.cpp`, riportate una per una; i dati si leggono dallo stesso file, che cosi' resta uno solo.
use crate::tabelle::Tavole;
use std::{
    collections::{BTreeSet, HashMap, HashSet},
    sync::OnceLock,
};

const AGGIUNTE: usize = 0x3490; // AttachEffectParam
const GRUPPI_EFFETTI: usize = 0x34d8; // AttachEffectTableParam
const T_EFFETTI: u32 = 44;

pub const VUOTO: u32 = u32::MAX;
/// Tre buff e tre malus, ognuno legato al buff nello stesso posto.
pub type Buff = [u32; 6];
#[derive(Debug, Clone)]
pub struct Eff {
    pub id: u32,
    pub gruppo: i32,
    pub ordine: i64,
    pub malus: bool,
    pub categorie: u32,
    pub icona: u32,
    /// y si somma, n no, f conta il primo del gruppo, c regola sua, u non si sa.
    pub somma: char,
    pub chiave: i64,
    pub nome: String,
}
#[derive(Debug, Clone)]
pub struct Rel {
    pub id: u32,
    pub colore: i32,
    pub unica: bool,
    pub gruppi: [i32; 6],
    pub icona: i32,
    pub nome: String,
}
struct Gruppo {
    id: i32,
    da: usize,
    n: usize,
    profondo: bool,
}
pub struct Dati {
    eff: Vec<Eff>,
    rel: Vec<Rel>,
    gruppi: Vec<Gruppo>,
    valori: Vec<u32>,
    #[cfg_attr(not(test), allow(dead_code))]
    pub categorie: Vec<String>,
    /// Tipi creabili per colore, profondita' e numero di buff.
    tipi: Vec<Vec<u32>>,
}
static DATI: OnceLock<Option<Dati>> = OnceLock::new();
/// None se il file dei dati ha cambiato forma.
pub fn dati() -> Option<&'static Dati> {
    DATI.get_or_init(|| {
        #[allow(unused_mut)]
        let mut d = Dati::da(include_str!("../../reliquie/pannello/dati.inc"))?;
        #[cfg(not(test))]
        if d.adatta(&crate::tabelle::Gioco, &crate::tabelle::numeri("EQUIP_PARAM_ANTIQUE_ST")) {
            crate::scrivi(&format!("[reliquie] del gioco: {} effetti, {} reliquie", d.eff.len(), d.rel.len()));
        }
        Some(d)
    }).as_ref()
}
/// Testo del gioco senza i suoi segni `<...>` e con gli spazi in ordine.
fn pulito(t: &str) -> String {
    let (mut o, mut dentro) = (String::new(), false);
    for c in t.chars() {
        match c {
            '<' => dentro = true,
            '>' => dentro = false,
            c if !dentro => o.push(c),
            _ => {}
        }
    }
    o.split_whitespace().collect::<Vec<_>>().join(" ")
}
/// Campi di una riga `{1u,-1,'y',"testo, con virgole"}`: le graffe interne si ignorano.
fn campi(r: &str) -> Vec<String> {
    let (mut v, mut ora, mut dentro, mut salta) = (vec![], String::new(), false, false);
    for c in r.chars() {
        match c {
            _ if salta => {
                ora.push(c);
                salta = false;
            }
            '\\' if dentro => salta = true,
            '"' => dentro = !dentro,
            _ if dentro => ora.push(c),
            ',' => v.push(std::mem::take(&mut ora)),
            '{' | '}' | ';' | '\'' => {}
            c => ora.push(c),
        }
    }
    v.push(ora);
    v
}
fn numero(t: &str) -> Option<i64> {
    t.trim().trim_end_matches(['u', 'L']).parse().ok()
}
impl Dati {
    fn da(t: &str) -> Option<Dati> {
        let blocco = |nome: &str| {
            let a = t.find(nome)?;
            let a = a + t[a..].find('{')? + 1;
            Some(&t[a..a + t[a..].find("};")?])
        };
        // una voce per riga
        let righe = |b: &'static str| Some(blocco(b)?.lines().filter(|r| r.starts_with('{')).map(campi).collect::<Vec<_>>());
        let n = |v: &Vec<String>, i: usize| numero(v.get(i)?);
        let eff = righe("static const Eff EFF[]")?.iter().map(|v| Some(Eff {
            id: n(v, 0)? as u32,
            gruppo: n(v, 1)? as i32,
            ordine: n(v, 2)?,
            malus: n(v, 3)? != 0,
            categorie: n(v, 4)? as u32,
            icona: n(v, 5)? as u32,
            somma: v.get(7)?.chars().next()?,
            chiave: n(v, 8)?,
            nome: v.get(9)?.clone(),
        })).collect::<Option<Vec<_>>>()?;
        let rel = righe("static const Rel REL[]")?.iter().map(|v| Some(Rel {
            id: n(v, 0)? as u32,
            colore: n(v, 1)? as i32,
            unica: n(v, 2)? != 0,
            gruppi: [n(v, 3)? as i32, n(v, 4)? as i32, n(v, 5)? as i32, n(v, 6)? as i32, n(v, 7)? as i32, n(v, 8)? as i32],
            icona: n(v, 9)? as i32,
            nome: v.get(10)?.clone(),
        })).collect::<Option<Vec<_>>>()?;
        let gruppi = campi(blocco("static const Pool POOL[]")?).chunks(4).map(|v| {
            let n = |i: usize| numero(v.get(i)?);
            Some(Gruppo { id: n(0)? as i32, da: n(1)? as usize, n: n(2)? as usize, profondo: n(3)? != 0 })
        }).collect::<Option<Vec<_>>>()?;
        let valori = campi(blocco("static const unsigned PV[]")?).iter().map(|v| numero(v).map(|v| v as u32)).collect::<Option<Vec<_>>>()?;
        let categorie = campi(blocco("CAT_NOME[]")?);
        if gruppi.iter().any(|g| g.da + g.n > valori.len()) || !eff.is_sorted_by_key(|e| e.id) || !rel.is_sorted_by_key(|r| r.id) || !gruppi.is_sorted_by_key(|g| g.id as u32) {
            return None;
        }
        let mut d = Dati { eff, rel, gruppi, valori, categorie, tipi: vec![] };
        d.tipi = d.creabili();
        Some(d)
    }
    /// Il file dei dati ha anche cose che il gioco non ha: resta solo quello che c'e' davvero, coi gruppi, le probabilita' e i nomi
    /// del gioco. Con le tabelle non ancora caricate non cambia niente. `antiche`: i numeri delle reliquie del gioco.
    fn adatta(&mut self, t: &dyn Tavole, antiche: &HashSet<i32>) -> bool {
        let num = |r: &[u8], o: usize| i32::from_le_bytes(r[o..o + 4].try_into().unwrap());
        let veri: HashMap<u32, Vec<u8>> = t.tutte(AGGIUNTE, 0x38).into_iter().map(|(i, r)| (i as u32, r)).collect();
        if veri.len() < 500 || antiche.len() < 300 {
            return false;
        }
        // (gruppo, effetto): il gioco lo estrae davvero? Il secondo peso, se c'e', vale al posto del primo
        let mut pesi: HashMap<i32, HashMap<u32, bool>> = HashMap::new();
        for (g, r) in t.tutte(GRUPPI_EFFETTI, 12) {
            let (peso, poi) = (u16::from_le_bytes([r[8], r[9]]), i16::from_le_bytes([r[10], r[11]]));
            pesi.entry(g).or_default().insert(num(&r, 4) as u32, if poi == -1 { peso > 0 } else { poi > 0 });
        }
        if pesi.len() < 100 {
            return false;
        }
        self.eff.retain_mut(|e| {
            let Some(r) = veri.get(&e.id) else { return false };
            (e.gruppo, e.ordine) = (num(r, 0x18), num(r, 0x34) as i64);
            let nome = pulito(&t.testo(T_EFFETTI, num(r, 0x1c) as u32));
            if !nome.is_empty() {
                e.nome = nome;
            }
            true
        });
        let (mut gruppi, mut valori) = (vec![], vec![]);
        for g in &self.gruppi {
            let Some(p) = pesi.get(&g.id) else { continue };
            let da = valori.len();
            valori.extend(self.del_gruppo(g).iter().map(|v| v / 4).filter(|e| veri.contains_key(e)).filter_map(|e| Some(e * 4 + if *p.get(&e)? { 3 } else { 1 })));
            gruppi.push(Gruppo { id: g.id, da, n: valori.len() - da, profondo: g.profondo });
        }
        (self.gruppi, self.valori) = (gruppi, valori);
        self.rel.retain(|r| antiche.contains(&(r.id as i32)));
        self.tipi = self.creabili();
        true
    }
    pub fn eff(&self, id: u32) -> Option<&Eff> {
        self.eff.binary_search_by_key(&id, |e| e.id).ok().map(|i| &self.eff[i])
    }
    pub fn rel(&self, id: u32) -> Option<&Rel> {
        self.rel.binary_search_by_key(&id, |r| r.id).ok().map(|i| &self.rel[i])
    }
    fn gruppo(&self, p: i32) -> Option<&Gruppo> {
        if p < 0 {
            return None;
        }
        self.gruppi.binary_search_by_key(&(p as u32), |g| g.id as u32).ok().map(|i| &self.gruppi[i])
    }
    fn del_gruppo(&self, g: &Gruppo) -> &[u32] {
        &self.valori[g.da..g.da + g.n]
    }
    /// Bit 0: ammesso; bit 1: il gioco lo estrae davvero.
    fn segni(&self, p: i32, e: u32) -> u32 {
        let Some(g) = self.gruppo(p) else { return 0 };
        let v = self.del_gruppo(g);
        let i = v.partition_point(|x| *x < e.wrapping_mul(4));
        v.get(i).filter(|x| **x / 4 == e).map_or(0, |x| x & 3)
    }
    fn puo(&self, p: i32, e: u32) -> bool {
        self.segni(p, e) & 1 != 0
    }
    /// L'effetto, se il posto non e' vuoto.
    pub fn pieno(&self, e: u32) -> Option<&Eff> {
        if vuoto(e) { None } else { self.eff(e) }
    }
    pub fn vuole_malus(&self, e: u32) -> bool {
        self.pieno(e).is_some_and(|e| e.malus)
    }
    fn chiave_ordine(&self, e: u32) -> (i64, u32) {
        (self.pieno(e).map_or(i64::MAX, |e| e.ordine), e)
    }
    /// 0 = valida, altrimenti il codice del motivo.
    pub fn controlla(&self, id: u32, f: &Buff) -> i32 {
        if (20000..=30035).contains(&id) {
            return 1;
        }
        if !(100..=2013322).contains(&id) {
            return 2;
        }
        let Some(r) = self.rel(id) else { return -1 };
        let (mut primo, mut ok) = (0, false);
        for (s, seq) in SEQ.iter().enumerate() {
            let mut t = [0; 6];
            for i in 0..3 {
                let (e, c, p, q) = (f[seq[i]], f[seq[i] + 3], r.gruppi[i], r.gruppi[i + 3]);
                t[i] = match p {
                    -1 => if vuoto(e) { 0 } else { 3 },
                    _ if vuoto(e) => 4,
                    p => if self.puo(p, e) { 0 } else { 5 },
                };
                t[i + 3] = match q {
                    -1 => if vuoto(c) { 0 } else { 7 },
                    _ if vuoto(c) => if self.vuole_malus(e) { 8 } else { 12 },
                    q => if self.puo(q, c) { 0 } else { 9 },
                };
            }
            ok = t.iter().all(|x| *x == 0);
            if ok {
                break;
            }
            if s == 0 {
                primo = *t.iter().find(|x| **x != 0).unwrap();
            }
        }
        if !ok {
            return if primo != 0 { primo } else { -1 };
        }
        let malus = (0..3).filter(|i| self.vuole_malus(f[*i])).count();
        if malus > (3..6).filter(|i| !vuoto(f[*i])).count() && !r.unica {
            return 11;
        }
        let mut gia = vec![];
        for i in 0..6 {
            if vuoto(f[i]) {
                continue;
            }
            let g = self.eff(f[i]).map_or(-1, |e| e.gruppo);
            if g != -1 && gia.contains(&g) {
                return if i < 3 { 6 } else { 10 };
            }
            gia.push(g);
        }
        if (0..2).any(|i| self.chiave_ordine(f[i + 1]) < self.chiave_ordine(f[i])) {
            return 13;
        }
        0
    }
    /// Combinazione che il gioco non puo' estrarre.
    pub fn sospetta(&self, id: u32, f: &Buff) -> bool {
        let Some(r) = self.rel(id) else { return false };
        let g: [_; 3] = std::array::from_fn(|i| self.gruppo(r.gruppi[i]));
        if !g.iter().flatten().any(|g| g.profondo) {
            return false;
        }
        !SEQ.iter().any(|s| (0..3).all(|i| {
            let e = f[s[i]];
            match g[i] {
                Some(g) if g.profondo && !vuoto(e) => self.segni(g.id, e) & 2 != 0,
                _ => true,
            }
        }))
    }
    pub fn ordina(&self, b: &Buff) -> Buff {
        let mut k = [0, 1, 2];
        k.sort_by_key(|i| self.chiave_ordine(b[*i]));
        [b[k[0]], b[k[1]], b[k[2]], b[k[0] + 3], b[k[1] + 3], b[k[2] + 3]]
    }
    pub fn va_bene(&self, id: u32, b: &Buff) -> bool {
        let o = self.ordina(b);
        self.controlla(id, &o) == 0 && !self.sospetta(id, &o)
    }
    /// Come `va_bene`, ma l'ordine dei buff conta: e' cosi' com'e' nel gioco.
    pub fn va_bene_cosi(&self, id: u32, b: &Buff) -> bool {
        self.controlla(id, b) == 0 && !self.sospetta(id, b)
    }
    pub fn posti(&self, id: u32) -> usize {
        self.rel(id).map_or(0, |r| r.gruppi[..3].iter().filter(|p| **p != -1).count())
    }
    pub fn modificabile(&self, id: u32, b: &Buff) -> Result<(), &'static str> {
        match self.rel(id) {
            None => Err("Reliquia sconosciuta."),
            Some(r) if r.unica => Err("Le reliquie uniche non si possono modificare."),
            _ if quanti(b) == 0 => Err("Questa reliquia non ha buff."),
            _ if b.iter().any(|e| !vuoto(*e) && self.eff(*e).is_none()) => Err("Contiene un effetto che non conosco."),
            _ => Ok(()),
        }
    }
    /// Tipi con gli stessi gruppi di effetti sono equivalenti: si tiene solo il piu' basso.
    fn creabili(&self) -> Vec<Vec<u32>> {
        let (mut t, mut visti) = (vec![vec![]; 24], HashSet::new());
        for r in &self.rel {
            let crea = matches!(r.id, 100..=299 | 1000000..=1009999 | 2000000..=2019999);
            let q = self.posti(r.id);
            if !crea || r.unica || !(0..=3).contains(&r.colore) || q == 0 {
                continue;
            }
            let k = posto_tipo(r, q);
            if visti.insert((k, disegno(r), r.gruppi)) {
                t[k].push(r.id);
            }
        }
        t
    }
    fn tipi(&self, id: u32, n: usize) -> &[u32] {
        match self.rel(id) {
            Some(r) if !r.unica && (0..=3).contains(&r.colore) && (1..=3).contains(&n) => &self.tipi[posto_tipo(r, n)],
            _ => &[],
        }
    }
    /// Piu' severo di `controlla`: ogni buff deve avere il suo posto vero.
    fn davvero(&self, id: u32, b: &Buff) -> bool {
        let Some(r) = self.rel(id).filter(|_| self.va_bene(id, b)) else { return false };
        SEQ.iter().any(|s| (0..3).all(|i| {
            let (e, c, p, q) = (b[s[i]], b[s[i] + 3], r.gruppi[i], r.gruppi[i + 3]);
            if vuoto(e) != (p == -1) || vuoto(c) != (q == -1) {
                return false;
            }
            vuoto(e) || self.gruppo(p).is_some_and(|z| self.segni(p, e) & if z.profondo { 2 } else { 1 } != 0) && (vuoto(c) || self.puo(q, c))
        }))
    }
    fn tipo_per(&self, id: u32, b: &Buff) -> Option<u32> {
        if quanti(b) == 0 {
            return None;
        }
        if self.davvero(id, b) {
            return Some(id);
        }
        let mio = disegno(self.rel(id)?);
        let tipi = self.tipi(id, quanti(b));
        [true, false].into_iter().find_map(|stesso| tipi.iter().copied().find(|t| (disegno(self.rel(*t).unwrap()) == mio) == stesso && self.davvero(*t, b)))
    }
    /// La reliquia piu' simile di un altro colore o tipo che regge gli stessi effetti.
    pub fn trasforma(&self, id: u32, b: &Buff, colore: i32, profonda: bool) -> Option<u32> {
        let mio = disegno(self.rel(id)?);
        let n = quanti(b);
        if n == 0 || !(0..=3).contains(&colore) {
            return None;
        }
        let tipi = &self.tipi[colore as usize + if profonda { 4 } else { 0 } + 8 * (n - 1)];
        [true, false].into_iter().find_map(|stesso| tipi.iter().copied().find(|t| (disegno(self.rel(*t).unwrap()) == mio) == stesso && self.davvero(*t, b)))
    }
    /// Reliquia da cui partire per crearne una: un buff solo, del colore e tipo chiesti.
    pub fn di_partenza(&self, colore: i32, profonda: bool) -> Option<u32> {
        self.tipi[colore as usize + if profonda { 4 } else { 0 }].first().copied()
    }
    /// Reliquia giusta e buff in ordine. I malus inutili si tolgono solo se altrimenti non c'e' una reliquia adatta.
    pub fn sistema(&self, id: u32, dentro: &Buff) -> Option<(u32, Buff)> {
        let mut b = *dentro;
        for i in 0..3 {
            if vuoto(b[i]) {
                (b[i], b[i + 3]) = (VUOTO, VUOTO);
            }
            if vuoto(b[i + 3]) {
                b[i + 3] = VUOTO;
            }
        }
        if let Some(t) = self.tipo_per(id, &b) {
            return Some((t, self.ordina(&b)));
        }
        let mut c = b;
        for i in 0..3 {
            if !self.vuole_malus(c[i]) {
                c[i + 3] = VUOTO;
            }
        }
        if c == b {
            return None;
        }
        self.tipo_per(id, &c).map(|t| (t, self.ordina(&c)))
    }
    /// Tutto quello che si puo' estrarre nei posti `da`..`da + 3` delle reliquie grandi `n`.
    fn estraibili(&self, id: u32, n: usize, da: usize) -> BTreeSet<u32> {
        let tipi = self.tipi(id, n).iter().filter_map(|t| self.rel(*t));
        tipi.flat_map(|r| &r.gruppi[da..da + 3]).filter_map(|p| self.gruppo(*p)).flat_map(|g| self.del_gruppo(g).iter().filter(|v| **v & 3 == 3 || (!g.profondo && **v & 1 != 0))).map(|v| v / 4).collect()
    }
    /// I posti dei buff che oggi il gioco non estrae in nessuna reliquia di questo colore e tipo: finche' ce n'e' uno, cambiare gli
    /// altri non basta a renderla in regola.
    pub fn da_cambiare(&self, id: u32, b: &Buff) -> Vec<usize> {
        let si = self.estraibili(id, quanti(b), 0);
        (0..3).filter(|i| !vuoto(b[*i]) && !si.contains(&b[*i])).collect()
    }
    /// Reliquia che regge questi buff almeno come quelle che il gioco ammette anche se oggi non le estrae.
    fn ammessa(&self, id: u32, b: &Buff) -> Option<u32> {
        let o = self.ordina(b);
        std::iter::once(&id).chain(self.tipi(id, quanti(b))).copied().find(|t| self.controlla(*t, &o) == 0)
    }
    /// Come `sistema`, ma per una reliquia che ha ancora un buff da cambiare: non deve peggiorare.
    pub fn sistema_intanto(&self, id: u32, b: &Buff) -> Option<(u32, Buff)> {
        self.ammessa(id, b).map(|t| (t, self.ordina(b)))
    }
    /// Una reliquia di quel colore, grande uguale: serve solo per farla vedere.
    pub fn d_esempio(&self, colore: i32, profonda: bool, n: usize) -> Option<u32> {
        self.tipi.get(colore as usize + if profonda { 4 } else { 0 } + 8 * (n.clamp(1, 3) - 1))?.first().copied()
    }
    fn in_ordine(&self, mut v: Vec<u32>) -> Vec<u32> {
        v.sort_by_key(|e| self.chiave_ordine(*e));
        v
    }
    /// Vuoto = il malus non serve, o non ce n'e' nessuno.
    pub fn malus_possibili(&self, id: u32, b: &Buff, posto: usize, nuovo: u32) -> Vec<u32> {
        if !self.vuole_malus(nuovo) {
            return vec![];
        }
        let mut x = *b;
        (x[posto], x[posto + 3]) = (nuovo, VUOTO);
        let tutti = self.estraibili(id, quanti(&x), 3);
        let mut o: Vec<u32> = tutti.iter().copied().filter(|c| {
            x[posto + 3] = *c;
            self.sistema(id, &x).is_some()
        }).collect();
        if o.is_empty() {
            o = tutti.iter().copied().filter(|c| {
                x[posto + 3] = *c;
                self.ammessa(id, &x).is_some()
            }).collect();
        }
        if o.is_empty() {
            let scontro = |c: u32, i: usize| match (self.eff(c), self.pieno(b[i + 3])) {
                (Some(a), Some(z)) => a.gruppo != -1 && a.gruppo == z.gruppo,
                _ => false,
            };
            o = tutti.into_iter().filter(|c| !(0..3).any(|i| i != posto && scontro(*c, i))).collect();
        }
        self.in_ordine(o)
    }
    /// Buff da mettere in un posto, e se portano a una reliquia in regola.
    pub fn buff_possibili(&self, id: u32, b: &Buff, posto: usize) -> (Vec<u32>, bool) {
        let mut q = *b;
        q[posto] = 1;
        let n = quanti(&q);
        let malus = self.estraibili(id, n, 3);
        let (mut o, mut riserva, mut nomi) = (vec![], vec![], HashSet::new());
        // con un altro buff da cambiare nessuna scelta la mette in regola: inutile provarle tutte
        let bloccata = self.da_cambiare(id, b).iter().any(|i| *i != posto);
        for e in self.estraibili(id, n, 0) {
            let Some(x) = self.eff(e).filter(|_| e != b[posto]) else { continue };
            let mut y = *b;
            (y[posto], y[posto + 3]) = (e, VUOTO);
            let ok = if bloccata {
                false
            } else if !x.malus {
                self.sistema(id, &y).is_some()
            } else {
                malus.iter().any(|m| {
                    y[posto + 3] = *m;
                    self.sistema(id, &y).is_some()
                })
            };
            if ok {
                if nomi.insert(x.nome.as_str()) {
                    o.push(e);
                }
            } else if !(0..3).any(|i| i != posto && (e == b[i] || self.eff(b[i]).is_some_and(|z| x.gruppo != -1 && x.gruppo == z.gruppo))) {
                riserva.push(e);
            }
        }
        let legali = !o.is_empty();
        if !legali {
            // la reliquia di partenza e' gia' fuori regola: si sistema un buff alla volta, senza peggiorarla se si puo'
            let regge = |e: &u32| {
                let mut y = *b;
                (y[posto], y[posto + 3]) = (*e, VUOTO);
                if !self.vuole_malus(*e) {
                    return self.ammessa(id, &y).is_some();
                }
                malus.iter().any(|m| {
                    y[posto + 3] = *m;
                    self.ammessa(id, &y).is_some()
                })
            };
            let buone: Vec<u32> = riserva.iter().copied().filter(regge).collect();
            if !buone.is_empty() {
                riserva = buone;
            }
            o = riserva.into_iter().filter(|e| nomi.insert(self.eff(*e).unwrap().nome.as_str())).collect();
        }
        (self.in_ordine(o), legali)
    }
    /// Due buff della stessa reliquia che si annullano.
    pub fn scontro(&self, a: &Eff, b: &Eff) -> bool {
        a.somma != 'y' && a.chiave == b.chiave
    }
}
const SEQ: [[usize; 3]; 6] = [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]];
pub fn vuoto(e: u32) -> bool {
    e == 0 || e == VUOTO
}
pub fn quanti(b: &Buff) -> usize {
    b[..3].iter().filter(|e| !vuoto(**e)).count()
}
/// Stesso nome, tre disegni: ingrandendo la reliquia si tiene il suo.
fn disegno(r: &Rel) -> i32 {
    if r.icona >= 19100 { (r.icona - if r.icona >= 19300 { 19300 } else { 19100 }) / 12 } else { 0 }
}
fn posto_tipo(r: &Rel, n: usize) -> usize {
    r.colore as usize + if r.id >= 2000000 { 4 } else { 0 } + 8 * (n - 1)
}
pub fn motivo(c: i32) -> &'static str {
    match c {
        0 => "",
        1 | 2 | -1 => "reliquia non valida",
        3 | 4 => "numero di buff sbagliato",
        5 => "un buff non è ammesso su questa reliquia",
        6 => "due buff sono in conflitto",
        7 | 12 => "c'è un malus di troppo",
        8 | 11 => "manca un malus",
        9 => "un malus non è ammesso",
        10 => "due malus sono in conflitto",
        13 => "buff non in ordine",
        99 => "un effetto oggi non si può estrarre",
        _ => "combinazione impossibile nel gioco",
    }
}
pub fn somma(e: &Eff) -> &'static str {
    match e.somma {
        'y' => "Si somma",
        'n' => "Non si somma: ne conta uno solo",
        'f' => "Conta solo il primo di questo tipo",
        'c' => "Regola particolare se ripetuto",
        _ => "Non si sa se si somma",
    }
}

#[cfg(test)]
pub mod prove {
    use super::*;
    use std::fmt::Write;
    /// Reliquie inventate da kyrei71 per le sue prove: codice, tipo e sei effetti.
    pub fn finte() -> Vec<(u32, Buff)> {
        include_str!("../../reliquie/pannello/finte.txt").lines().filter_map(|r| {
            let v: Vec<u32> = r.split_whitespace().filter_map(|x| x.parse().ok()).collect();
            (v.len() == 8).then(|| (v[1], v[2..8].try_into().unwrap()))
        }).collect()
    }
    #[test]
    fn dati_letti() {
        let d = dati().unwrap();
        assert_eq!((d.eff.len(), d.categorie.len()), (2270, 13));
        assert_eq!((d.eff(10000).unwrap().nome.as_str(), d.rel(2013322).unwrap().gruppi), ("Ripristino PA con attacchi consecutivi", [2200000, 2200000, 2200000, -1, -1, -1]));
        assert!(finte().len() > 300);
    }
    /// Tabelle vere lette da una cartella, un file .param ciascuna: nel progetto non ci possono stare.
    struct Cartella(std::path::PathBuf);
    impl Cartella {
        fn leggi(&self, nome: &str, lunga: usize) -> Vec<(i32, Vec<u8>)> {
            let d = std::fs::read(self.0.join(nome).with_extension("param")).unwrap();
            let n = |o: usize| i32::from_le_bytes(d[o..o + 4].try_into().unwrap());
            (0..u16::from_le_bytes([d[10], d[11]]) as usize).map(|i| (n(0x40 + 24 * i), d[n(0x48 + 24 * i) as usize..][..lunga].to_vec())).collect()
        }
    }
    impl Tavole for Cartella {
        fn righe(&self, _: usize, _: &HashSet<i32>, _: usize) -> HashMap<i32, Vec<u8>> {
            unreachable!()
        }
        fn tutte(&self, quale: usize, lunga: usize) -> Vec<(i32, Vec<u8>)> {
            self.leggi(if quale == AGGIUNTE { "AttachEffectParam" } else { "AttachEffectTableParam" }, lunga)
        }
        fn testo(&self, _: u32, n: u32) -> String {
            if n == 7000000 { "<b>Nome</b>  del\ngioco".into() } else { String::new() }
        }
    }
    /// PARAM = cartella con dentro `base`.
    #[test]
    fn solo_cose_del_gioco() {
        let Ok(dove) = std::env::var("PARAM") else { return };
        let nuovi = || Dati::da(include_str!("../../reliquie/pannello/dati.inc")).unwrap();
        let leggi = |v: &str| {
            let c = Cartella(std::path::Path::new(&dove).join(v));
            let a: HashSet<i32> = c.leggi("EquipParamAntique", 4).into_iter().map(|r| r.0).collect();
            (c, a)
        };
        let ((base, ba), tutti) = (leggi("base"), nuovi());
        let mut d = nuovi();
        assert!(!d.adatta(&base, &HashSet::new()) && d.valori == tutti.valori && d.eff.len() == tutti.eff.len(), "tabelle non ancora pronte");
        assert!(d.adatta(&base, &ba));
        println!("effetti {} reliquie {} gruppi {} voci {}", d.eff.len(), d.rel.len(), d.gruppi.len(), d.valori.len());
        let veri: HashSet<u32> = base.tutte(AGGIUNTE, 4).into_iter().map(|r| r.0 as u32).collect();
        assert_eq!((d.eff.len(), d.rel.len()), (2270 - 191, 1119 - 270));
        assert!(d.eff.iter().all(|e| veri.contains(&e.id)) && d.valori.iter().all(|v| d.eff(v / 4).is_some() || tutti.eff(v / 4).is_none()));
        assert_eq!(pulito("<b>Nome</b>  del\ngioco"), "Nome del gioco");
        // di ogni colore, piccola o grande, normale o profonda, se ne puo' creare ancora una
        assert!((0..24).all(|k| tutti.tipi[k].is_empty() || !d.tipi[k].is_empty()), "{:?}", d.tipi.iter().map(Vec::len).collect::<Vec<_>>());
        // la finestra, sulle reliquie di prova: propone solo effetti del gioco e quello che chiama in regola lo e'
        let (mut buone, mut scelte) = (0, 0);
        for (r, b) in finte().into_iter().filter(|(r, b)| d.modificabile(*r, b).is_ok()) {
            buone += d.va_bene(r, &b) as usize;
            for p in 0..quanti(&b) {
                let (v, legali) = d.buff_possibili(r, &b, p);
                scelte += v.len();
                assert!(v.iter().all(|e| veri.contains(e)));
                for e in v.iter().take(3).filter(|_| legali) {
                    let m = d.malus_possibili(r, &b, p, *e);
                    let mut y = b;
                    (y[p], y[p + 3]) = (*e, m.first().copied().unwrap_or(VUOTO));
                    let (i, z) = d.sistema(r, &y).unwrap();
                    assert!(ba.contains(&(i as i32)) && d.va_bene(i, &z));
                }
            }
        }
        println!("reliquie di prova in regola {buone}, scelte proposte {scelte}");
        // i drop sono quelli del gioco: questi nel file dei dati escono solo da tre gruppi, nel gioco da tutti, e la finestra li mette su una reliquia normale
        // e su una profonda
        let spenti: Vec<u32> = (7043200..=7044600).step_by(100).filter(|e| *e != 7043900).collect();
        assert_eq!(spenti.len(), 14);
        let escono = |d: &Dati, e: u32, profondo: bool| d.gruppi.iter().filter(|g| g.id < 3000000 && g.profondo == profondo && d.segni(g.id, e) & 2 != 0).count();
        for e in spenti {
            assert!(d.eff(e).is_some());
            let quanti = [(&d, false), (&d, true), (&tutti, false), (&tutti, true)].map(|(d, profondo)| escono(d, e, profondo));
            assert_eq!(quanti, [36, 2, 3, 0], "{e}");
            let va = |(r, b): &(u32, Buff)| {
                let m = d.malus_possibili(*r, b, 0, e);
                let mut y = *b;
                (y[0], y[3]) = (e, m.first().copied().unwrap_or(VUOTO));
                d.sistema(*r, &y).is_some_and(|(i, z)| z.contains(&e) && ba.contains(&(i as i32)) && d.va_bene(i, &z))
            };
            assert!(finte().iter().filter(|(r, b)| d.modificabile(*r, b).is_ok()).any(va), "{e}");
        }
        assert!(buone > 50 && scelte > 1000);
    }
    /// Scrive i casi e le nostre risposte, da confrontare col programma di kyrei71 (`REGOLE` = cartella).
    #[test]
    fn casi_da_confrontare() {
        let Ok(dove) = std::env::var("REGOLE") else { return };
        let d = dati().unwrap();
        let mut seme = 12345u64;
        let mut caso = |n: usize| {
            seme = seme.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (seme >> 33) as usize % n
        };
        let (mut casi, mut nostre) = (String::new(), String::new());
        let base: Vec<_> = finte().into_iter().filter(|(r, b)| d.modificabile(*r, b).is_ok()).collect();
        // controlli: reliquie buone con pezzi cambiati a caso
        for _ in 0..60000 {
            let (mut r, mut b) = base[caso(base.len())];
            for _ in 0..caso(4) {
                b[caso(6)] = match caso(5) { 0 => VUOTO, 1 => 0, 2 => d.eff[caso(d.eff.len())].id, _ => d.valori[caso(d.valori.len())] / 4 };
            }
            if caso(3) == 0 {
                r = d.rel[caso(d.rel.len())].id;
            }
            let o = d.ordina(&b);
            writeln!(casi, "C {r} {}", b.map(|x| x.to_string()).join(" ")).unwrap();
            writeln!(nostre, "{} {} {} {}", d.controlla(r, &b), d.controlla(r, &o), d.sospetta(r, &o) as u8, o.map(|x| x.to_string()).join(" ")).unwrap();
        }
        // scelte: come farebbe la finestra
        for _ in 0..400 {
            let (mut r, mut b) = base[caso(base.len())];
            for _ in 0..3 {
                let q = quanti(&b);
                let p = caso(if q < 3 { q + 1 } else { 3 });
                let (v, legali) = d.buff_possibili(r, &b, p);
                writeln!(casi, "B {r} {} {p}", b.map(|x| x.to_string()).join(" ")).unwrap();
                writeln!(nostre, "{} {}", legali as u8, v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" ")).unwrap();
                if v.is_empty() {
                    break;
                }
                let e = v[caso(v.len())];
                let m = d.malus_possibili(r, &b, p, e);
                writeln!(casi, "M {r} {} {p} {e}", b.map(|x| x.to_string()).join(" ")).unwrap();
                writeln!(nostre, "m {}", m.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" ")).unwrap();
                let mut y = b;
                (y[p], y[p + 3]) = (e, if m.is_empty() { VUOTO } else { m[caso(m.len())] });
                let s = d.sistema(r, &y);
                writeln!(casi, "S {r} {}", y.map(|x| x.to_string()).join(" ")).unwrap();
                let (i, z) = s.unwrap_or((0, [0; 6]));
                writeln!(nostre, "{i} {}", z.map(|x| x.to_string()).join(" ")).unwrap();
                (r, b) = s.unwrap_or((r, y));
            }
        }
        std::fs::write(format!("{dove}/casi.txt"), casi).unwrap();
        std::fs::write(format!("{dove}/nostre.txt"), nostre).unwrap();
    }
}
