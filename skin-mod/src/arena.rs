//! Finestra dell'arena: boss, difficolta' e armi prima di partire. Sta nella stessa schermata della finestra dei colori
//! (gruppo "Arena" di 01_071_SkinEditor) e usa gli stessi pezzi del gioco. Col motore parla solo coi file di `arena_dati`.
use crate::{arena_dati::*, azione, comando, fuoco, gioco::*, icone, indietro, lista::{porta, Quadro, Riquadro, FUORI}, misure::*, mouse, scrivi, tasti, topo, ui};
use std::{ffi::c_void, sync::Mutex, time::Instant};

const RB: u32 = 0x20;
const LT: u32 = 0x40;
const RT: u32 = 0x80;
/// Finestra intera e il punto da cui si allarga: il bottone "Arena" in fondo alla lista delle spedizioni.
const FINESTRA: Riquadro = [50.0, 112.0, 1820.0, 868.0];
const NASCE: Riquadro = [85.0, 842.0, 470.0, 68.0];
const MENU_Y: [f32; 2] = [196.0, 872.0];
const VUOTO: f32 = 14.0;
const APERTURA: f32 = 0.32;
const ALLARGA: f32 = 0.22;
const RIGA_ALTA: f32 = 40.0;
const NOMI_MENU: [&str; 3] = ["Boss", "Difficoltà", "Armi"];

/// Tutto quello che si puo' premere. E' anche il posto del riquadro di tastiera e controller.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Az {
    Attiva,
    Capo(usize),
    Categoria(usize),
    Cerca,
    Riga(usize),
    Diff(usize),
    Modo(usize),
    Posto(usize),
    TutteCasuali,
    Svuota,
    VistaArma,
    VistaEffetti,
    /// Tipo di arma o categoria di effetti: prima, elenco, dopo.
    Giro(i32),
    Elemento(usize),
    PostoEffetto(usize),
    Conferma,
}
/// Cosa succede scegliendo una riga dell'elenco aperto.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Cosa {
    Boss(Option<u32>),
    Arma(Posto),
    Tipo(usize),
    Effetto(Option<u32>),
}
struct Riga {
    testo: String,
    scelta: bool,
    spenta: bool,
    cosa: Cosa,
}
/// Chi comanda: col mouse il riquadro sta sotto il puntatore.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Fonte {
    Mouse,
    Tastiera,
    Controller,
}
pub struct Stato {
    c: Catalogo,
    s: Scelta,
    salvata: Scelta,
    motore: Option<Motore>,
    menu: Option<usize>,
    categoria: usize,
    tipo: usize,
    tipi: bool,
    posto: usize,
    effetti: bool,
    posto_effetto: usize,
    cat_effetti: usize,
    testo: String,
    scrive: bool,
    scorri: usize,
    fuoco: Option<Az>,
    fonte: Fonte,
    avviso: String,
    uscita: bool,
    ps: bool,
    /// Larghezze dei tre menu prima dell'ultimo cambio e a che punto e' il passaggio.
    da: [f32; 3],
    t: f32,
    nata: f32,
    /// Trascinando la barra: distanza fra il puntatore e la cima del cursore.
    presa: Option<f32>,
}
/// Quello che si vede: elementi da portare sullo schermo e zone da premere.
pub struct Vista {
    pub quadro: Quadro,
    pub zone: Vec<(Riquadro, Az)>,
    /// Elenco: riquadro, righe che ci stanno, cursore della barra.
    elenco: Option<(Riquadro, usize, Option<Riquadro>)>,
    /// Pezzi che non bastavano: deve restare 0.
    pub mancati: usize,
}

/// Larghezza di una scritta nel carattere del gioco, come in crea_gfx.py.
fn largo(t: &str, px: f32) -> f32 {
    px * t.chars().map(|c| match c {
        c if c.is_uppercase() => 0.62,
        'i' | 'l' => 0.26,
        ' ' => 0.25,
        't' => 0.33,
        'r' => 0.35,
        's' => 0.37,
        'e' | 'a' => 0.42,
        'm' => 0.78,
        _ => 0.49,
    }).sum::<f32>()
}
fn taglia(t: &str, px: f32, w: f32) -> String {
    if largo(t, px) <= w {
        return t.into();
    }
    let mut r = String::new();
    for c in t.chars() {
        r.push(c);
        if largo(&r, px) + largo("...", px) > w {
            r.pop();
            break;
        }
    }
    format!("{}...", r.trim_end())
}
/// A capo fra le parole, al massimo `n` righe.
fn a_capo(t: &str, px: f32, w: f32, n: usize) -> Vec<String> {
    let mut v: Vec<String> = vec![String::new()];
    for p in t.split_whitespace() {
        let u = v.last_mut().unwrap();
        let prova = if u.is_empty() { p.to_string() } else { format!("{u} {p}") };
        if largo(&prova, px) <= w || u.is_empty() || v.len() == n {
            *v.last_mut().unwrap() = prova;
        } else {
            v.push(p.into());
        }
    }
    v.into_iter().map(|r| taglia(&r, px, w)).collect()
}
/// Senza accenti e maiuscole, per cercare.
fn semplice(t: &str) -> String {
    t.to_lowercase().chars().map(|c| match c {
        'à' | 'á' => 'a',
        'è' | 'é' => 'e',
        'ì' | 'í' => 'i',
        'ò' | 'ó' => 'o',
        'ù' | 'ú' => 'u',
        c => c,
    }).collect()
}
fn dentro(r: Riquadro, x: f32, y: f32) -> bool {
    x >= r[0] && x < r[0] + r[2] && y >= r[1] && y < r[1] + r[3]
}
fn misto(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
/// Parte veloce e arriva piano, come nella bozza.
fn morbido(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

// ---- disegno: ogni pezzo si prende dal mucchio dei suoi, contati in crea_gfx.py ----
struct Tela {
    q: Quadro,
    usati: [usize; ARENA_PEZZI.len()],
    zone: Vec<(Riquadro, Az)>,
    mancati: usize,
}
#[derive(Clone, Copy, PartialEq)]
enum P {
    Pannello,
    Casella,
    Bottone,
    Cursore,
    Tenue,
    Linea,
    Filo,
    Testo,
    Grigio,
    Centro,
}
impl Tela {
    fn nome(&mut self, p: P) -> String {
        let (lettera, quanti) = ARENA_PEZZI[p as usize];
        let n = self.usati[p as usize];
        self.usati[p as usize] += 1;
        if n >= quanti {
            self.mancati += 1;
            return format!("{lettera}0");
        }
        format!("{lettera}{n}")
    }
    fn cornice(&mut self, p: P, r: Riquadro) {
        let k = match p {
            P::Pannello => PANN,
            P::Casella => CASELLA,
            P::Bottone => BOTTONE,
            _ => CURSORE,
        };
        let n = self.nome(p);
        self.q.cornice(&n, k, Some(r));
    }
    fn linea(&mut self, p: P, x: f32, y: f32, w: f32) {
        let n = self.nome(p);
        self.q.scala(&n, x, y, w / LINEA[0], 1.0);
    }
    fn filo(&mut self, x: f32, y: f32, h: f32) {
        let n = self.nome(P::Filo);
        self.q.scala(&n, x, y, 1.0, h / VERTICALE[1]);
    }
    /// Scritta a sinistra, centrata in altezza su `y`, tagliata a `w`.
    fn scritta(&mut self, x: f32, y: f32, w: f32, px: f32, grigio: bool, t: &str) {
        let n = self.nome(if grigio { P::Grigio } else { P::Testo });
        let k = px / 20.0;
        self.q.scala(&n, x, y - 13.0 * k, k, k).testo = Some(taglia(t, px, w));
    }
    fn centro(&mut self, r: Riquadro, px: f32, t: &str) {
        let n = self.nome(P::Centro);
        let k = px / 18.0;
        self.q.scala(&n, r[0] + r[2] / 2.0 - 200.0 * k, r[1] + r[3] / 2.0 - 12.0 * k, k, k).testo = Some(taglia(t, px, r[2] - 10.0));
    }
    fn titolo(&mut self, x: f32, y: f32, w: f32, t: &str) {
        self.scritta(x, y + 16.0, w, 24.0, false, t);
        self.linea(P::Linea, x, y + 34.0, w);
    }
    fn tastino(&mut self, r: Riquadro, t: &str, acceso: bool, a: Az) {
        self.cornice(P::Casella, r);
        if acceso {
            self.cornice(P::Cursore, r);
        }
        self.centro(r, 17.0, t);
        self.zone.push((r, a));
    }
    /// Tastini in fila, a capo quando finisce lo spazio; restituisce dove finiscono.
    fn fila(&mut self, x: f32, y: f32, w: f32, v: &[(String, bool, Az)]) -> f32 {
        let (mut cx, mut cy) = (x, y);
        for (t, acceso, a) in v {
            let l = (largo(t, 17.0) + 26.0).min(w);
            if cx + l > x + w + 0.5 && cx > x {
                (cx, cy) = (x, cy + 37.0);
            }
            self.tastino([cx, cy, l, 30.0], t, *acceso, *a);
            cx += l + 7.0;
        }
        cy + 37.0
    }
}
impl Stato {
    pub fn nuovo(c: Catalogo, scelta: Option<Scelta>, motore: Option<Motore>) -> Self {
        let s = scelta.unwrap_or_else(|| Scelta::vuota(&c));
        let mut r = Stato {
            salvata: s.clone(),
            s,
            motore,
            menu: None,
            categoria: 0,
            tipo: 0,
            tipi: false,
            posto: 0,
            effetti: false,
            posto_effetto: 0,
            cat_effetti: 0,
            testo: String::new(),
            scrive: false,
            scorri: 0,
            fuoco: None,
            fonte: Fonte::Mouse,
            avviso: String::new(),
            uscita: false,
            ps: false,
            da: [0.0; 3],
            t: 1.0,
            nata: 0.0,
            presa: None,
            c,
        };
        r.da = r.larghezze_finali();
        r
    }
    // ---- regole ----
    fn solo_ospite(&self) -> bool {
        self.motore.as_ref().is_some_and(|m| m.ospite == Some(false))
    }
    fn qualcuno(&self) -> bool {
        self.c.boss.iter().any(|b| b.pronto && b.difficolta.contains(&self.s.difficolta))
    }
    /// Perche' non si puo' confermare.
    fn perche(&self) -> &'static str {
        if !self.s.attiva || self.solo_ospite() {
            return "";
        }
        match self.s.boss.and_then(|b| self.c.boss(b)) {
            None if !self.qualcuno() => "Nessun boss è ancora pronto",
            Some(b) if !b.pronto => "Il boss scelto non è ancora pronto",
            _ => "",
        }
    }
    fn cambiata(&self) -> bool {
        self.s != self.salvata
    }
    fn arma(&self) -> Option<&Arma> {
        match self.s.armi[self.posto] {
            Posto::Arma(a) => self.c.arma(a),
            _ => None,
        }
    }
    /// Nome dell'arma e, sotto, tipo ed elemento.
    fn descrivi(&self, p: Posto) -> (String, String) {
        match p {
            Posto::Vuoto => ("Vuoto".into(), "Nessuna arma".into()),
            Posto::Caso => ("Casuale".into(), "Un'arma a caso".into()),
            Posto::Arma(i) => self.c.arma(i).map_or(("?".into(), String::new()), |a| {
                let e = a.varianti.iter().find(|v| v.0 == i).map_or(String::new(), |v| format!(", {}", v.1));
                (a.nome.clone(), format!("{}{e}", self.c.tipi[a.tipo]))
            }),
        }
    }
    fn nome_effetto(&self, e: Option<u32>) -> String {
        match e {
            None => "Originale dell'arma".into(),
            Some(0) => "Nessun effetto".into(),
            Some(e) => self.c.effetto(e).map_or("?".into(), |e| e.nome.clone()),
        }
    }
    fn cerca(&self) -> bool {
        !self.testo.trim().is_empty()
    }
    fn trovato(&self, t: &str) -> bool {
        let (t, cosa) = (semplice(t), semplice(&self.testo));
        cosa.split_whitespace().all(|p| t.contains(p))
    }
    /// Categorie che hanno almeno un effetto ammesso per l'arma.
    fn categorie_effetti(&self) -> Vec<usize> {
        let Some(a) = self.arma() else { return vec![] };
        (0..self.c.categorie_effetti.len()).filter(|k| self.c.effetti.iter().any(|e| e.categoria == *k && a.gruppo.contains(&e.id))).collect()
    }
    /// L'elenco aperto. Cercando si guarda in tutte le categorie.
    fn righe(&self) -> Vec<Riga> {
        let riga = |testo: String, scelta, spenta, cosa| Riga { testo, scelta, spenta, cosa };
        match self.menu {
            Some(0) => {
                let di = |b: &Boss, n: String| riga(n, self.s.boss == Some(b.id), !b.pronto || self.solo_ospite(), Cosa::Boss(Some(b.id)));
                if self.cerca() {
                    let mut visti = vec![];
                    return (0..self.c.categorie.len()).flat_map(|k| self.c.della(k)).filter(|(b, n)| self.trovato(n) && !visti.contains(&b.id) && {
                        visti.push(b.id);
                        true
                    }).map(|(b, n)| di(b, n)).collect();
                }
                let mut v = vec![riga("Casuale".into(), self.s.boss.is_none(), !self.qualcuno() || self.solo_ospite(), Cosa::Boss(None))];
                v.extend(self.c.della(self.categoria).into_iter().map(|(b, n)| di(b, n)));
                v
            }
            Some(2) if self.s.modo != SCELTE => vec![],
            Some(2) if self.tipi => self.c.tipi.iter().enumerate().map(|(i, t)| riga(format!("{t} ({})", self.c.armi.iter().filter(|a| a.tipo == i).count()), i == self.tipo, false, Cosa::Tipo(i))).collect(),
            Some(2) if self.effetti => {
                let Some(a) = self.arma().filter(|a| a.effetti > 0) else { return vec![] };
                let ora = &self.s.effetti[self.posto];
                let qui = ora[self.posto_effetto];
                let di = |e: &Effetto| riga(e.nome.clone(), qui == Some(e.id), contrasta(&self.c, ora, self.posto_effetto, e.id), Cosa::Effetto(Some(e.id)));
                let ammessi = self.c.effetti.iter().filter(|e| a.gruppo.contains(&e.id));
                if self.cerca() {
                    return ammessi.filter(|e| self.trovato(&format!("{} {}", e.nome, e.info))).map(di).collect();
                }
                let mut v = vec![riga("Originale dell'arma".into(), qui.is_none(), false, Cosa::Effetto(None)), riga("Nessun effetto".into(), qui == Some(0), false, Cosa::Effetto(Some(0)))];
                v.extend(ammessi.filter(|e| e.categoria == self.cat_effetti).map(di));
                v
            }
            Some(2) => {
                let (posto, qui) = (self.s.armi[self.posto], self.arma().map(|a| a.id));
                let di = |a: &Arma| riga(a.nome.clone(), qui == Some(a.id), false, Cosa::Arma(Posto::Arma(a.id)));
                if self.cerca() {
                    return self.c.armi.iter().filter(|a| self.trovato(&a.nome)).map(di).collect();
                }
                let mut v = vec![riga("Casuale".into(), posto == Posto::Caso, false, Cosa::Arma(Posto::Caso)), riga("Vuoto".into(), posto == Posto::Vuoto, false, Cosa::Arma(Posto::Vuoto))];
                v.extend(self.c.armi.iter().filter(|a| a.tipo == self.tipo).map(di));
                v
            }
            _ => vec![],
        }
    }
    // ---- azioni ----
    fn dice(&mut self, t: impl Into<String>) {
        self.avviso = t.into();
    }
    fn coi_tasti(&self) -> bool {
        self.fonte != Fonte::Mouse
    }
    fn vai(&mut self, a: Az) {
        if self.coi_tasti() {
            self.fuoco = Some(a);
        }
    }
    /// Mostra la riga scelta, circa a meta' dell'elenco.
    fn alla_scelta(&mut self) -> usize {
        let i = self.righe().iter().position(|r| r.scelta).unwrap_or(0);
        self.scorri = i.saturating_sub(3);
        i
    }
    fn pulisci(&mut self) {
        self.testo.clear();
        self.scrive = false;
        self.scorri = 0;
    }
    fn allarga(&mut self, m: Option<usize>) {
        if m != self.menu {
            self.da = self.larghezze();
            self.t = 0.0;
        }
        self.menu = m;
        self.tipi = false;
        self.pulisci();
        match m {
            Some(0) => {
                if let Some(b) = self.s.boss.and_then(|b| self.c.boss(b)).filter(|b| !b.categorie.contains(&self.categoria)) {
                    self.categoria = b.categorie[0];
                }
                let i = self.alla_scelta();
                self.vai(Az::Riga(i));
            }
            Some(1) => self.vai(Az::Diff(self.s.difficolta)),
            Some(_) => {
                self.al_posto();
                self.vai(Az::Modo(self.s.modo));
            }
            None => self.vai(Az::Capo(0)),
        }
    }
    /// Si e' cambiato posto o arma: l'elenco mostra quello che c'e' dentro.
    fn al_posto(&mut self) {
        self.tipi = false;
        self.pulisci();
        if let Some(t) = self.arma().map(|a| a.tipo) {
            self.tipo = t;
        }
        self.posto_effetto = self.posto_effetto.min(self.arma().map_or(1, |a| a.effetti.max(1)) - 1);
        if self.effetti {
            self.all_effetto();
        } else {
            self.alla_scelta();
        }
    }
    fn all_effetto(&mut self) {
        self.pulisci();
        let cat = self.s.effetti[self.posto][self.posto_effetto].and_then(|e| self.c.effetto(e)).map(|e| e.categoria);
        let ci_sono = self.categorie_effetti();
        self.cat_effetti = cat.or(ci_sono.contains(&self.cat_effetti).then_some(self.cat_effetti)).or(ci_sono.first().copied()).unwrap_or(0);
        self.alla_scelta();
    }
    fn prossimo(&mut self) {
        if self.posto + 1 < self.s.armi.len() {
            self.posto += 1;
            self.effetti = false;
            self.al_posto();
            self.vai(Az::Posto(self.posto));
        } else {
            self.vai(Az::Conferma);
        }
    }
    fn gira(&mut self, v: i32) {
        self.pulisci();
        if self.effetti {
            let ci_sono = self.categorie_effetti();
            if let Some(k) = ci_sono.iter().position(|k| *k == self.cat_effetti) {
                self.cat_effetti = ci_sono[(k as i32 + v).rem_euclid(ci_sono.len() as i32) as usize];
            }
        } else {
            self.tipi = false;
            self.tipo = (self.tipo as i32 + v).rem_euclid(self.c.tipi.len() as i32) as usize;
        }
        if matches!(self.fuoco, Some(Az::Riga(_))) {
            self.vai(Az::Riga(0));
        }
    }
    fn cambia_categoria(&mut self, k: usize) {
        self.categoria = k;
        self.pulisci();
        if matches!(self.fuoco, Some(Az::Riga(_))) {
            self.vai(Az::Riga(0));
        }
    }
    fn scegli(&mut self, cosa: Cosa) {
        match cosa {
            Cosa::Boss(id) => {
                if self.solo_ospite() {
                    return self.dice("Boss e difficoltà li decide chi ospita");
                }
                match id.and_then(|i| self.c.boss(i)) {
                    None if !self.qualcuno() => return self.dice("Nessun boss è ancora pronto"),
                    Some(b) if !b.pronto => return self.dice("Questo boss non è ancora pronto"),
                    _ => {}
                }
                let prima = self.s.difficolta;
                self.s.boss = id;
                self.s.sistema(&self.c);
                if self.s.difficolta != prima {
                    let nome = |k: usize| self.c.difficolta[k].1.clone();
                    self.dice(format!("Questo boss non ha \"{}\": messa \"{}\"", nome(prima), nome(self.s.difficolta)));
                }
                if !self.s.attiva {
                    self.s.attiva = true;
                    if self.avviso.is_empty() {
                        self.dice("Arena accesa");
                    }
                }
                if self.coi_tasti() {
                    self.allarga(Some(1));
                }
            }
            Cosa::Tipo(i) => {
                self.tipo = i;
                self.tipi = false;
                self.pulisci();
                self.vai(Az::Riga(0));
            }
            Cosa::Arma(p) => {
                let prima = self.arma().map(|a| a.id);
                if prima.is_none() || Posto::Arma(prima.unwrap()) != p {
                    self.s.armi[self.posto] = p;
                    if std::mem::replace(&mut self.s.effetti[self.posto], [None; 3]) != [None; 3] {
                        self.dice("Arma cambiata: effetti tornati originali");
                    }
                    if self.cerca() {
                        self.al_posto();
                    }
                }
                match self.arma().map(|a| a.varianti.is_empty()) {
                    Some(true) => self.vai(Az::VistaEffetti),
                    Some(false) => self.vai(Az::Elemento(0)),
                    None if self.coi_tasti() => self.prossimo(),
                    None => {}
                }
            }
            Cosa::Effetto(e) => {
                if e.is_some_and(|e| contrasta(&self.c, &self.s.effetti[self.posto], self.posto_effetto, e)) {
                    return self.dice("Non può stare insieme a un effetto già scelto");
                }
                self.s.effetti[self.posto][self.posto_effetto] = e;
                if self.cerca() {
                    self.all_effetto();
                }
                self.vai(Az::PostoEffetto(self.posto_effetto));
            }
        }
    }
    /// Un clic, o A sul riquadro. Restituisce la scelta da salvare.
    fn usa(&mut self, a: Az) -> Option<Scelta> {
        self.avviso.clear();
        self.uscita = false;
        if a != Az::Cerca {
            self.scrive = false;
        }
        match a {
            Az::Attiva => {
                self.s.attiva = !self.s.attiva;
                self.dice(if self.s.attiva { "Arena accesa" } else { "Arena spenta: spedizione normale" });
            }
            Az::Capo(m) => self.allarga(Some(m).filter(|_| self.menu != Some(m))),
            Az::Categoria(k) => self.cambia_categoria(k),
            Az::Cerca if self.fonte == Fonte::Controller => self.dice(format!("La ricerca si scrive con la tastiera: qui usa {}", if self.ps { "L2 e R2" } else { "LT e RT" })),
            Az::Cerca => self.scrive = true,
            Az::Riga(i) => {
                if let Some(cosa) = self.righe().get(i).map(|r| r.cosa) {
                    self.scegli(cosa);
                }
            }
            Az::Diff(_) if self.solo_ospite() => self.dice("Boss e difficoltà li decide chi ospita"),
            Az::Diff(k) => {
                self.s.difficolta = k;
                if self.coi_tasti() {
                    self.allarga(Some(2));
                }
            }
            Az::Modo(m) => {
                let larghe = self.larghezze();
                self.s.modo = m;
                if larghe != self.larghezze_finali() {
                    (self.da, self.t) = (larghe, 0.0);
                }
                self.al_posto();
                self.vai(if m == SCELTE { Az::Posto(self.posto) } else { Az::Conferma });
            }
            Az::Posto(i) => {
                self.posto = i;
                self.al_posto();
                if self.effetti && self.arma().is_some_and(|a| a.effetti > 0) {
                    self.vai(Az::PostoEffetto(self.posto_effetto));
                } else if self.coi_tasti() {
                    self.effetti = false;
                    self.al_posto();
                    let r = self.alla_scelta();
                    self.vai(Az::Riga(r));
                }
            }
            Az::TutteCasuali | Az::Svuota => {
                let p = if a == Az::Svuota { Posto::Vuoto } else { Posto::Caso };
                self.s.armi.fill(p);
                self.s.effetti.fill([None; 3]);
                self.al_posto();
            }
            Az::VistaArma => {
                self.effetti = false;
                self.al_posto();
            }
            Az::VistaEffetti => {
                self.effetti = true;
                self.al_posto();
                if self.arma().is_some_and(|a| a.effetti > 0) {
                    self.vai(Az::PostoEffetto(self.posto_effetto));
                }
            }
            Az::Giro(0) if !self.effetti => {
                self.tipi = !self.tipi;
                self.pulisci();
                if self.tipi {
                    let r = self.alla_scelta();
                    self.vai(Az::Riga(r));
                }
            }
            Az::Giro(v) => self.gira(if v < 0 { -1 } else { 1 }),
            Az::Elemento(k) => {
                if let Some(a) = self.arma() {
                    let id = if k == 0 { a.id } else { a.varianti[k - 1].0 };
                    self.s.armi[self.posto] = Posto::Arma(id);
                    self.vai(Az::VistaEffetti);
                }
            }
            Az::PostoEffetto(k) => {
                self.posto_effetto = k;
                self.all_effetto();
                let r = self.alla_scelta();
                self.vai(Az::Riga(r));
            }
            Az::Conferma => {
                let p = self.perche();
                if !p.is_empty() {
                    self.dice(p);
                } else {
                    self.s.sistema(&self.c);
                    return Some(self.s.clone());
                }
            }
        }
        None
    }
    /// Il file e' stato scritto davvero?
    fn salvato(&mut self, r: Result<(), String>) {
        match r {
            Ok(()) => {
                self.salvata = self.s.clone();
                self.allarga(None);
                self.vai(Az::Conferma);
                self.dice(if self.s.attiva { "Scelta salvata: puoi partire" } else { "Salvato: arena spenta, spedizione normale" });
            }
            Err(e) => {
                scrivi(&format!("[arena] scelta non salvata: {e}"));
                self.dice("Non riesco a salvare la scelta");
            }
        }
    }
    /// Indietro chiude la finestra solo da fuori dai menu e senza modifiche appese.
    fn fuori(&self) -> bool {
        self.menu.is_none() && !self.scrive && (self.uscita || !self.cambiata())
    }
    fn indietro(&mut self) {
        self.avviso.clear();
        let f = self.fuoco;
        if self.scrive || self.cerca() {
            self.pulisci();
            self.vai(Az::Cerca);
        } else if self.tipi {
            self.tipi = false;
            self.scorri = 0;
            self.vai(Az::Giro(0));
        } else if self.effetti && self.coi_tasti() && matches!(f, Some(Az::Riga(_) | Az::Giro(_) | Az::Cerca)) {
            self.vai(Az::PostoEffetto(self.posto_effetto));
        } else if self.coi_tasti() && self.menu == Some(2) && matches!(f, Some(Az::PostoEffetto(_) | Az::Riga(_) | Az::Giro(_) | Az::Cerca | Az::Elemento(_) | Az::VistaArma | Az::VistaEffetti)) {
            self.effetti = false;
            self.al_posto();
            self.vai(Az::Posto(self.posto));
        } else if let Some(m) = self.menu {
            self.allarga(None);
            self.vai(Az::Capo(m));
        } else if self.cambiata() && !self.uscita {
            self.uscita = true;
            self.dice("Modifiche non confermate. Indietro di nuovo per uscire");
        }
    }
    fn muovi(&mut self, verso: u32) {
        let v = self.vista_a(1.0);
        let Some(qui) = self.fuoco else { return self.vai(Az::Capo(self.menu.unwrap_or(0))) };
        if let Az::Riga(i) = qui {
            let nuova = match verso {
                fuoco::GIU => Some(i + 1).filter(|i| *i < self.righe().len()),
                fuoco::SU => i.checked_sub(1),
                _ => None,
            };
            if let (Some(n), Some((_, posti, _))) = (nuova, v.elenco) {
                self.scorri = self.scorri.clamp((n + 1).saturating_sub(posti), n);
                return self.vai(Az::Riga(n));
            }
        }
        let Some(k) = v.zone.iter().position(|z| z.1 == qui) else {
            return self.vai(Az::Capo(self.menu.unwrap_or(0)));
        };
        let altre: Vec<_> = v.zone.iter().filter(|z| z.1 != qui).collect();
        if let Some(j) = fuoco::vicino(v.zone[k].0, verso, altre.iter().map(|z| z.0)) {
            self.vai(altre[j].1);
        }
    }
    /// Tasti appena premuti, da tastiera o controller. Restituisce la scelta da salvare.
    pub fn tasti(&mut self, m: u32) -> Option<Scelta> {
        if m == 0 {
            return None;
        }
        self.avviso.clear();
        if self.fuoco.is_none() {
            // il primo tasto accende il riquadro e basta, ma indietro vale subito
            self.fuoco = Some(Az::Capo(self.menu.unwrap_or(0)));
            if m & fuoco::B == 0 {
                return None;
            }
        }
        for v in [fuoco::SU, fuoco::GIU, fuoco::SINISTRA, fuoco::DESTRA] {
            if m & v != 0 {
                self.uscita = false;
                self.muovi(v);
            }
        }
        if m & fuoco::B != 0 {
            self.indietro();
        } else if m & fuoco::A != 0 {
            return self.fuoco.and_then(|a| self.usa(a));
        } else if m & fuoco::Y != 0 {
            return self.usa(Az::Attiva);
        } else if m & (fuoco::LB | RB) != 0 {
            let avanti = m & RB != 0;
            self.allarga(Some(match self.menu {
                None => if avanti { 0 } else { 2 },
                Some(k) => (k + if avanti { 1 } else { 2 }) % 3,
            }));
        } else if m & (LT | RT) != 0 {
            let v = if m & RT != 0 { 1 } else { -1 };
            match self.menu {
                Some(0) => self.cambia_categoria((self.categoria as i32 + v).rem_euclid(self.c.categorie.len() as i32) as usize),
                Some(2) if self.s.modo == SCELTE => self.gira(v),
                _ => {}
            }
        }
        None
    }
    /// Un carattere nella ricerca; '\u{8}' cancella.
    pub fn digita(&mut self, c: char) {
        match c {
            '\u{8}' => {
                self.testo.pop();
            }
            c if self.testo.chars().count() < 28 => self.testo.push(c),
            _ => return,
        }
        self.scorri = 0;
    }
    /// Invio o freccia giu': dalla ricerca all'elenco.
    fn finito_di_scrivere(&mut self) {
        self.scrive = false;
        self.fonte = Fonte::Tastiera;
        self.fuoco = Some(if self.righe().is_empty() { Az::Cerca } else { Az::Riga(0) });
    }
    fn rotella(&mut self, scatti: i32) {
        if let Some((_, posti, _)) = self.vista_a(1.0).elenco {
            let ultima = self.righe().len().saturating_sub(posti) as i32;
            self.scorri = (self.scorri as i32 - scatti * 3).clamp(0, ultima) as usize;
        }
    }
    /// Barra dell'elenco: `y` e' dove deve stare la cima del cursore.
    fn trascina(&mut self, y: f32) {
        if let Some((r, posti, Some(b))) = self.vista_a(1.0).elenco {
            let ultima = self.righe().len().saturating_sub(posti) as f32;
            self.scorri = (((y - r[1]) / (r[3] - b[3])).clamp(0.0, 1.0) * ultima).round() as usize;
        }
    }
    fn passa(&mut self, dt: f32) -> bool {
        let prima = (self.nata, self.t);
        self.nata = (self.nata + dt / APERTURA).min(1.0);
        self.t = (self.t + dt / ALLARGA).min(1.0);
        prima != (self.nata, self.t)
    }
    // ---- come si vede ----
    fn larghezze_finali(&self) -> [f32; 3] {
        let peso = |m: usize| if self.menu == Some(m) { [3.4, 1.7, if self.s.modo == SCELTE { 4.6 } else { 2.2 }][m] } else { 1.0 };
        let tot: f32 = (0..3).map(peso).sum();
        std::array::from_fn(|m| (FINESTRA[2] - 48.0 - 2.0 * VUOTO) * peso(m) / tot)
    }
    fn larghezze(&self) -> [f32; 3] {
        let (a, k) = (self.larghezze_finali(), morbido(self.t));
        std::array::from_fn(|m| misto(self.da[m], a[m], k))
    }
    /// Il menu stretto mostra solo cosa si e' scelto.
    fn breve(&self, z: &mut Tela, m: usize, x: f32, mut y: f32, w: f32) -> f32 {
        let grande = |z: &mut Tela, y: &mut f32, t: &str| {
            for r in a_capo(t, 23.0, w, 3) {
                z.scritta(x, *y + 15.0, w, 23.0, false, &r);
                *y += 30.0;
            }
        };
        match m {
            0 | 1 if self.solo_ospite() => grande(z, &mut y, "Decide chi ospita"),
            0 => {
                grande(z, &mut y, &self.c.nome_boss(self.s.boss));
                let sotto = self.s.boss.and_then(|b| self.c.boss(b)).map_or("Diverso a ogni partenza".into(), |b| b.categorie.iter().map(|k| self.c.categorie[*k].as_str()).collect::<Vec<_>>().join(", "));
                for r in a_capo(&sotto, 17.0, w, 2) {
                    z.scritta(x, y + 14.0, w, 17.0, true, &r);
                    y += 23.0;
                }
            }
            1 => grande(z, &mut y, &self.c.difficolta[self.s.difficolta].1),
            _ if self.s.modo == SCELTE => {
                for (i, p) in self.s.armi.iter().enumerate() {
                    z.scritta(x, y + 15.0, w, 18.0, *p == Posto::Vuoto, &format!("{}. {}", i + 1, self.descrivi(*p).0));
                    y += 32.0;
                }
            }
            _ => {
                grande(z, &mut y, MODI[self.s.modo].1);
                let t = if self.s.modo == 1 { format!("{} armi, livello massimo", self.c.posti) } else { "Le armi del personaggio".into() };
                z.scritta(x, y + 14.0, w, 17.0, true, &t);
            }
        }
        y
    }
    fn barra_cerca(&self, z: &mut Tela, r: Riquadro, cosa: &str) {
        z.cornice(P::Casella, r);
        if self.scrive {
            z.cornice(P::Cursore, r);
        }
        let t = if self.scrive { format!("{}|", self.testo) } else if self.testo.is_empty() { format!("Cerca {cosa}") } else { self.testo.clone() };
        z.scritta(r[0] + 12.0, r[1] + r[3] / 2.0, r[2] - 20.0, 17.0, !self.scrive && self.testo.is_empty(), &t);
        z.zone.push((r, Az::Cerca));
    }
    fn elenco(&self, z: &mut Tela, x: f32, y: f32, w: f32, fondo: f32) -> (Riquadro, usize, Option<Riquadro>) {
        let righe = self.righe();
        let posti = (((fondo - y) / RIGA_ALTA) as usize).max(1);
        let alta = posti as f32 * RIGA_ALTA;
        let da = self.scorri.min(righe.len().saturating_sub(posti));
        let lunga = righe.len() > posti;
        let l = if lunga { w - 16.0 } else { w };
        for (k, r) in righe.iter().enumerate().skip(da).take(posti) {
            let q = [x, y + (k - da) as f32 * RIGA_ALTA, l, RIGA_ALTA];
            z.linea(P::Tenue, x + 8.0, q[1] + RIGA_ALTA - 3.0, l - 16.0);
            if r.scelta {
                z.cornice(P::Cursore, [q[0], q[1], q[2], q[3] - 3.0]);
            }
            // un nome lungo si scrive piu' piccolo prima di tagliarlo
            let px = if largo(&r.testo, 20.0) > l - 30.0 { 16.5 } else { 20.0 };
            z.scritta(x + 16.0, q[1] + RIGA_ALTA / 2.0 - 1.0, l - 30.0, px, r.spenta, &r.testo);
            z.zone.push((q, Az::Riga(k)));
        }
        if righe.is_empty() {
            z.scritta(x + 16.0, y + 20.0, w - 30.0, 18.0, true, "Nessun risultato");
        }
        let barra = lunga.then(|| {
            z.filo(x + w - 8.0, y, alta);
            let h = (alta * posti as f32 / righe.len() as f32).max(34.0);
            let b = [x + w - 8.0, y + (alta - h) * da as f32 / (righe.len() - posti) as f32, 5.0, h];
            z.q.scala("Z0", b[0], b[1], 1.0, h / 100.0).colore = Some(chiaro());
            b
        });
        ([x, y, w, alta], posti, barra)
    }
    fn largo_boss(&self, z: &mut Tela, [x, y, w, h]: Riquadro) -> Option<(Riquadro, usize, Option<Riquadro>)> {
        let sin = (w - 44.0) * 0.6;
        z.titolo(x, y, sin, "Categoria");
        let v: Vec<_> = self.c.categorie.iter().enumerate().map(|(i, n)| (n.clone(), i == self.categoria && !self.cerca(), Az::Categoria(i))).collect();
        let y1 = z.fila(x, y + 46.0, sin, &v) + 4.0;
        self.barra_cerca(z, [x, y1, sin, 34.0], "un boss");
        let e = self.elenco(z, x, y1 + 44.0, sin, y + h);
        z.filo(x + sin + 22.0, y, h);
        let (dx, dw) = (x + sin + 44.0, w - sin - 44.0);
        z.titolo(dx, y, dw, "Scelto");
        let mut y2 = self.breve(z, 0, dx, y + 48.0, dw) + 10.0;
        if let Some(b) = self.s.boss.and_then(|b| self.c.boss(b)) {
            for (si, t) in [(b.daybreak, "Aggiunto da Daybreak"), (!b.pronto, "Non ancora pronto")] {
                if si {
                    z.scritta(dx, y2 + 14.0, dw, 17.0, false, t);
                    y2 += 26.0;
                }
            }
        }
        if self.solo_ospite() {
            z.scritta(dx, y + h - 14.0, dw, 17.0, true, "Tu scegli le armi");
        }
        Some(e)
    }
    fn largo_armi(&self, z: &mut Tela, [x, y, w, h]: Riquadro) -> Option<(Riquadro, usize, Option<Riquadro>)> {
        let modi: Vec<_> = MODI.iter().enumerate().map(|(i, m)| (m.1.to_string(), i == self.s.modo, Az::Modo(i))).collect();
        let sin = if self.s.modo == SCELTE { (w - 44.0) * 0.46 } else { w };
        z.titolo(x, y, sin, "Le tue armi");
        let y1 = z.fila(x, y + 46.0, sin, &modi) + 2.0;
        if self.s.modo != SCELTE {
            let t = if self.s.modo == 1 { format!("{} armi a caso, al livello massimo", self.c.posti) } else { "Parti con le armi del personaggio".into() };
            z.scritta(x, y1 + 24.0, sin, 18.0, true, &t);
            return None;
        }
        for (i, p) in self.s.armi.iter().enumerate() {
            let r = [x, y1 + i as f32 * 66.0, sin, 62.0];
            if i == self.posto {
                z.cornice(P::Cursore, r);
            }
            z.linea(P::Tenue, x + 8.0, r[1] + 62.0, sin - 16.0);
            let (nome, sotto) = self.descrivi(*p);
            let nome = format!("{}. {nome}", i + 1);
            z.scritta(x + 14.0, r[1] + 21.0, sin - 26.0, if largo(&nome, 20.0) > sin - 26.0 { 17.0 } else { 20.0 }, *p == Posto::Vuoto, &nome);
            let n = self.s.effetti[i].iter().flatten().count();
            let cambiati = match n {
                0 => String::new(),
                1 => ", 1 effetto cambiato".into(),
                n => format!(", {n} effetti cambiati"),
            };
            z.scritta(x + 14.0, r[1] + 45.0, sin - 26.0, 15.0, true, &format!("{sotto}{cambiati}"));
            z.zone.push((r, Az::Posto(i)));
        }
        z.fila(x, y + h - 30.0, sin, &[("Tutte casuali".into(), false, Az::TutteCasuali), ("Svuota".into(), false, Az::Svuota)]);
        z.filo(x + sin + 22.0, y, h);
        // parte destra: l'arma del posto scelto, oppure i suoi effetti
        let (dx, dw) = (x + sin + 44.0, w - sin - 44.0);
        let posto = self.s.armi[self.posto];
        let nome = format!("{}. {}", self.posto + 1, self.descrivi(posto).0);
        let (la, le) = (largo("Arma", 17.0) + 26.0, largo("Effetti", 17.0) + 26.0);
        let lt = dw - la - le - 20.0;
        z.scritta(dx, y + 15.0, lt, if largo(&nome, 22.0) > lt { 16.5 } else { 22.0 }, false, &nome);
        z.tastino([dx + dw - la - le - 7.0, y, la, 30.0], "Arma", !self.effetti, Az::VistaArma);
        z.tastino([dx + dw - le, y, le, 30.0], "Effetti", self.effetti, Az::VistaEffetti);
        z.linea(P::Linea, dx, y + 36.0, dw);
        let mut y2 = y + 48.0;
        let giro = |z: &mut Tela, y: f32, w: f32, t: &str, acceso: bool| {
            z.tastino([dx, y, 30.0, 30.0], "<", false, Az::Giro(-1));
            z.tastino([dx + 37.0, y, w - 74.0, 30.0], t, acceso, Az::Giro(0));
            z.tastino([dx + w - 30.0, y, 30.0, 30.0], ">", false, Az::Giro(1));
        };
        if self.effetti {
            let quanti = self.arma().map_or(0, |a| a.effetti.min(self.c.posti_effetti));
            if quanti == 0 {
                let t = match posto {
                    Posto::Vuoto => "Prima scegli un'arma: gli effetti si mettono su quella.",
                    Posto::Caso => "Con un'arma casuale gli effetti non si possono scegliere.",
                    _ => "Quest'arma non può avere effetti.",
                };
                for r in a_capo(t, 18.0, dw, 3) {
                    z.scritta(dx, y2 + 16.0, dw, 18.0, true, &r);
                    y2 += 26.0;
                }
                return None;
            }
            for k in 0..quanti {
                let r = [dx, y2, dw, 34.0];
                let e = self.s.effetti[self.posto][k];
                z.cornice(P::Casella, r);
                if k == self.posto_effetto {
                    z.cornice(P::Cursore, r);
                }
                let t = format!("{}. {}", k + 1, self.nome_effetto(e));
                z.scritta(dx + 12.0, y2 + 17.0, dw - 22.0, if largo(&t, 18.0) > dw - 22.0 { 15.0 } else { 18.0 }, e.is_none(), &t);
                z.zone.push((r, Az::PostoEffetto(k)));
                y2 += 39.0;
            }
            let meta = (dw - 12.0) * 0.6;
            giro(z, y2 + 6.0, meta, self.c.categorie_effetti.get(self.cat_effetti).map_or("", |c| c), false);
            self.barra_cerca(z, [dx + meta + 12.0, y2 + 4.0, dw - meta - 12.0, 34.0], "un effetto");
            let e = self.elenco(z, dx, y2 + 48.0, dw, y + h - 54.0);
            // descrizione della riga evidenziata, altrimenti dell'effetto scelto
            let righe = self.righe();
            let sopra = if let Some(Az::Riga(i)) = self.fuoco { righe.get(i).map(|r| r.cosa) } else { None };
            let quale = if let Some(Cosa::Effetto(e)) = sopra { e } else { self.s.effetti[self.posto][self.posto_effetto] };
            if let Some(e) = quale.and_then(|e| self.c.effetto(e)) {
                for (k, r) in a_capo(&e.info, 16.0, dw, 2).iter().enumerate() {
                    z.scritta(dx, y + h - 34.0 + 22.0 * k as f32, dw, 16.0, true, r);
                }
            }
            return Some(e);
        }
        giro(z, y2, dw, &if self.tipi { "Scegli il tipo".into() } else { format!("{} ({})", self.c.tipi[self.tipo], self.c.armi.iter().filter(|a| a.tipo == self.tipo).count()) }, self.tipi);
        y2 += 40.0;
        if self.tipi {
            return Some(self.elenco(z, dx, y2, dw, y + h));
        }
        self.barra_cerca(z, [dx, y2, dw, 34.0], "un'arma");
        let e = self.elenco(z, dx, y2 + 44.0, dw, y + h - 108.0);
        z.scritta(dx, y + h - 90.0, dw, 18.0, false, "Elemento");
        match self.arma() {
            Some(a) if !a.varianti.is_empty() => {
                let mut v = vec![("Normale".to_string(), posto == Posto::Arma(a.id), Az::Elemento(0))];
                v.extend(a.varianti.iter().enumerate().map(|(k, x)| {
                    let mut t = x.1.clone();
                    t[..1].make_ascii_uppercase();
                    (t, posto == Posto::Arma(x.0), Az::Elemento(k + 1))
                }));
                z.fila(dx, y + h - 70.0, dw, &v);
            }
            a => z.scritta(dx, y + h - 56.0, dw, 17.0, true, if a.is_some() { "Quest'arma non ha altre versioni" } else { "Prima scegli un'arma" }),
        }
        Some(e)
    }
    /// I tasti in piu': OK e Indietro li scrive gia' il gioco, nella sua barra li' accanto.
    fn guida(&self) -> String {
        if self.scrive {
            return "Scrivi parte del nome   Invio: vai all'elenco   Esc: annulla".into();
        }
        let [lb, rb, lt, rt, y] = match (self.fonte, self.ps) {
            (Fonte::Controller, true) => ["L1", "R1", "L2", "R2", "Triangolo"],
            (Fonte::Controller, _) => ["LB", "RB", "LT", "RT", "Y"],
            _ => ["F1", "F2", "1", "2", "3"],
        };
        let gira = match self.menu {
            Some(0) => format!("   {lt} {rt}: categoria"),
            Some(2) if self.s.modo == SCELTE => format!("   {lt} {rt}: {}", if self.effetti { "categoria" } else { "tipo" }),
            _ => String::new(),
        };
        format!("{lb} {rb}: menu{gira}   {y}: accendi o spegni")
    }
    pub fn vista(&self) -> Vista {
        self.vista_a(self.t)
    }
    fn vista_a(&self, t: f32) -> Vista {
        let mut z = Tela { q: Quadro::default(), usati: [0; ARENA_PEZZI.len()], zone: vec![], mancati: 0 };
        let k = morbido(self.nata);
        let [x, y, w, h]: Riquadro = std::array::from_fn(|i| misto(NASCE[i], FINESTRA[i], k));
        z.q.scala("Velo", x + 3.0, y + 3.0, (w - 6.0) / 100.0, (h - 6.0) / 100.0);
        z.cornice(P::Pannello, [x, y, w, h]);
        let mut elenco = None;
        if self.nata >= 1.0 {
            z.scritta(x + 26.0, y + 40.0, 500.0, 30.0, false, "Arena");
            let r = [x + w - 24.0 - 210.0, y + 18.0, 210.0, 42.0];
            z.cornice(P::Bottone, r);
            if self.s.attiva {
                z.cornice(P::Cursore, r);
            }
            z.centro(r, 19.0, if self.s.attiva { "Arena accesa" } else { "Arena spenta" });
            z.zone.push((r, Az::Attiva));
            z.linea(P::Linea, x + 24.0, y + 70.0, w - 48.0);
            let (fine, k) = (self.larghezze_finali(), morbido(t));
            let mut mx = x + 24.0;
            for m in 0..3 {
                let l = misto(self.da[m], fine[m], k);
                let alto = MENU_Y[1] - MENU_Y[0];
                z.cornice(P::Pannello, [mx, MENU_Y[0], l, alto]);
                let capo = [mx + 6.0, MENU_Y[0] + 6.0, l - 12.0, 46.0];
                if self.menu == Some(m) {
                    z.cornice(P::Cursore, capo);
                }
                z.scritta(mx + 22.0, MENU_Y[0] + 29.0, l - 40.0, 24.0, false, NOMI_MENU[m]);
                z.linea(P::Linea, mx + 14.0, MENU_Y[0] + 54.0, l - 28.0);
                z.zone.push((capo, Az::Capo(m)));
                let interno = [mx + 20.0, MENU_Y[0] + 68.0, l - 40.0, alto - 86.0];
                if self.menu != Some(m) {
                    self.breve(&mut z, m, interno[0], interno[1], interno[2]);
                } else if t > 0.7 {
                    match m {
                        0 => elenco = self.largo_boss(&mut z, interno),
                        1 => {
                            z.titolo(interno[0], interno[1], interno[2], if self.solo_ospite() { "Decide chi ospita" } else { "Quanto è forte" });
                            for (n, d) in self.difficolta().into_iter().enumerate() {
                                let r = [interno[0], interno[1] + 48.0 + n as f32 * 54.0, interno[2], 48.0];
                                if d == self.s.difficolta {
                                    z.cornice(P::Cursore, r);
                                }
                                z.linea(P::Tenue, r[0] + 8.0, r[1] + 50.0, r[2] - 16.0);
                                z.scritta(r[0] + 16.0, r[1] + 24.0, r[2] - 30.0, 20.0, self.solo_ospite(), &self.c.difficolta[d].1);
                                z.zone.push((r, Az::Diff(d)));
                            }
                        }
                        _ => elenco = self.largo_armi(&mut z, interno),
                    }
                }
                mx += l + VUOTO;
            }
            // in fondo: cosa succede adesso, il motore, i tasti e la conferma
            let perche = self.perche();
            let (t, grigio) = if !self.avviso.is_empty() { (self.avviso.as_str(), false) } else if !perche.is_empty() { (perche, false) } else if self.cambiata() { ("Hai modifiche da confermare", true) } else if self.s.attiva { ("Scelta salvata", true) } else { ("Arena spenta: parte una spedizione normale", true) };
            z.scritta(x + 26.0, 896.0, 1200.0, 20.0, grigio, t);
            z.scritta(x + 26.0, 923.0, 1200.0, 16.0, true, &Motore::dice(&self.motore));
            z.scritta(x + 580.0, 947.0, 900.0, 17.0, true, &self.guida());
            let r = [x + w - 24.0 - 210.0, 896.0, 210.0, 46.0];
            z.cornice(P::Bottone, r);
            if self.cambiata() && perche.is_empty() {
                z.cornice(P::Cursore, r);
            }
            z.centro(r, 20.0, "Conferma");
            z.zone.push((r, Az::Conferma));
        }
        let anello = self.fuoco.and_then(|f| z.zone.iter().find(|x| x.1 == f)).map(|x| x.0);
        let anello = anello.map(|[x, y, w, h]| if self.coi_tasti() { [x - 2.0, y - 2.0, w + 4.0, h + 4.0] } else { [x, y, w, h] });
        z.q.cornice("F0", ANELLO, anello);
        if !matches!(elenco, Some((_, _, Some(_)))) {
            z.q.metti("Z0", FUORI, 0.0).colore = Some([255; 3]);
        }
        // quello che non serve resta fuori dallo schermo
        for (p, (lettera, quanti)) in ARENA_PEZZI.iter().enumerate() {
            for n in z.usati[p]..*quanti {
                z.q.metti(&format!("{lettera}{n}"), FUORI, 0.0);
            }
        }
        Vista { quadro: z.q, zone: z.zone, elenco, mancati: z.mancati }
    }
    fn difficolta(&self) -> Vec<usize> {
        self.s.boss.and_then(|b| self.c.boss(b)).map_or((0..self.c.difficolta.len()).collect(), |b| b.difficolta.clone())
    }
}
fn chiaro() -> crate::colore::Rgb {
    let c = [0xb4, 0xc4, 0xf0];
    ui::principale().map_or(c, |t| crate::colore::dal_blu(c, t))
}

// ---- nel gioco ----
struct Aperta {
    s: Stato,
    ultimo: Instant,
    motore: Instant,
    comandi: comando::Comando,
    pad: fuoco::Tasti,
    tastiera: fuoco::Tasti,
    /// Tasti di scrittura gia' premuti nel fotogramma prima, e da quanto si tiene la cancellazione.
    giu: Vec<i32>,
    cancella: f32,
    strada: u32,
    sinistro: bool,
    mouse: (f32, f32),
    /// La tastiera resta nascosta al gioco finche' il tasto indietro non viene lasciato.
    nascosta: bool,
    /// Fuori dai menu e col tasto indietro lasciato: la prossima volta che si preme si esce.
    libera: bool,
    uscita: Option<Instant>,
    ridisegna: bool,
    primo: bool,
}
static APERTA: Mutex<Option<Aperta>> = Mutex::new(None);

/// Il bottone si aggiunge solo se il motore ha messo il suo catalogo.
pub fn presente() -> bool {
    cartella().is_some_and(|c| c.join("catalogo.json").is_file())
}
/// Ora dell'ultimo fotogramma: la finestra la chiude il gioco, senza dirlo.
static ULTIMO: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
fn adesso() -> u64 {
    unsafe { windows::Win32::System::SystemInformation::GetTickCount64() }
}
pub fn viva() -> bool {
    #[cfg(test)]
    if FINTA.get() {
        return true;
    }
    adesso() < ULTIMO.load(std::sync::atomic::Ordering::SeqCst)
}
// Solo per le prove, una alla volta: ognuna vale per il thread che la fa.
#[cfg(test)]
thread_local!(static FINTA: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });
#[cfg(test)]
pub fn finta(si: bool) {
    FINTA.set(si);
}
/// `d`: la finestra del gioco da cui si apre. Vero se si apre.
pub unsafe fn apri(d: usize) -> bool {
    let Some(c) = leggi_file("catalogo.json").and_then(|t| Catalogo::da(&t)) else {
        scrivi("[arena] catalogo.json mancante o rotto");
        return false;
    };
    let scelta = leggi_file("scelta.json").and_then(|t| Scelta::da(&t, &c));
    let motore = leggi_file("stato.json").and_then(|t| Motore::da(&t));
    scrivi(&format!("[arena] {} boss ({} pronti), {} armi, {} effetti, scelta salvata {}, motore {motore:?}", c.boss.len(), c.boss.iter().filter(|b| b.pronto).count(), c.armi.len(), c.effetti.len(), scelta.is_some()));
    let mut s = Stato::nuovo(c, scelta, motore);
    if !crate::vesti::TASTIERA.load(std::sync::atomic::Ordering::SeqCst) {
        (s.fonte, s.fuoco, s.ps) = (Fonte::Controller, Some(Az::Capo(0)), icone::playstation());
    }
    let m = mouse::leggi().map_or((0.0, 0.0), |m| (m.x, m.y));
    *APERTA.lock().unwrap() = Some(Aperta::nuova(s, m));
    // un secondo e mezzo perche' il gioco la crei; poi vale l'ultimo fotogramma
    ULTIMO.store(adesso() + 1500, std::sync::atomic::Ordering::SeqCst);
    crate::lista::apri_finestra(d, &FOTOGRAMMA);
    true
}
fn premuto(t: i32) -> bool {
    unsafe { windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(t) < 0 }
}
/// Tastiera coi numeri del controller: frecce, F o Invio, Q o Esc, F1 F2, 1 2, 3.
fn da_tastiera() -> u32 {
    [(0x26, fuoco::SU), (0x28, fuoco::GIU), (0x25, fuoco::SINISTRA), (0x27, fuoco::DESTRA), (0x46, fuoco::A), (0x0d, fuoco::A), (0x51, fuoco::B), (0x1b, fuoco::B), (0x70, fuoco::LB), (0x71, RB), (0x31, LT), (0x32, RT), (0x33, fuoco::Y)]
        .into_iter().filter(|t| premuto(t.0)).fold(0, |m, t| m | t.1)
}
/// Tasti che servono a scrivere: cancella, Invio, Esc, spazio, freccia giu', numeri e lettere.
fn di_scrittura() -> Vec<i32> {
    [0x08, 0x0d, 0x1b, 0x20, 0x28].into_iter().chain(0x30..=0x39).chain(0x41..=0x5a).filter(|t| premuto(*t)).collect()
}
impl Aperta {
    fn nuova(s: Stato, mouse: (f32, f32)) -> Self {
        Aperta {
            s,
            ultimo: Instant::now(),
            motore: Instant::now(),
            comandi: comando::Comando::nuovo(),
            pad: fuoco::Tasti::nuovi(),
            tastiera: fuoco::Tasti::nuovi(),
            giu: vec![],
            cancella: 0.0,
            strada: comando::STRADA.load(std::sync::atomic::Ordering::SeqCst),
            sinistro: true,
            mouse,
            nascosta: false,
            libera: false,
            uscita: None,
            ridisegna: true,
            primo: true,
        }
    }
    fn scrittura(&mut self, dt: f32) {
        let giu = di_scrittura();
        for t in giu.iter().filter(|t| !self.giu.contains(t)) {
            match t {
                0x08 => self.s.digita('\u{8}'),
                0x0d | 0x28 => self.s.finito_di_scrivere(),
                0x1b => self.s.indietro(),
                t => self.s.digita((*t as u8 as char).to_ascii_lowercase()),
            }
            self.ridisegna = true;
        }
        // tenendo premuto si continua a cancellare
        self.cancella = if giu.contains(&0x08) { self.cancella + dt } else { 0.0 };
        if self.cancella > 0.45 {
            self.cancella -= 0.05;
            self.s.digita('\u{8}');
            self.ridisegna = true;
        }
        self.giu = giu;
        // quello che e' premuto adesso non vale come comando quando si smette di scrivere
        self.tastiera = fuoco::Tasti::nuovi();
    }
    fn fai(&mut self, fonte: Fonte, tasti: u32) {
        if tasti == 0 {
            return;
        }
        if self.s.fonte != fonte {
            scrivi(&format!("[arena] comandi: {fonte:?}"));
            if fonte == Fonte::Controller {
                self.s.ps = icone::playstation();
            }
            if self.s.fonte == Fonte::Mouse {
                self.s.fuoco = None;
            }
            self.s.fonte = fonte;
        }
        let da_salvare = self.s.tasti(tasti);
        self.salva(da_salvare);
        self.ridisegna = true;
    }
    fn salva(&mut self, s: Option<Scelta>) {
        if let Some(s) = s {
            let r = salva(&s.testo(&self.s.c));
            self.s.salvato(r);
        }
    }
    fn col_mouse(&mut self, m: mouse::Mouse, mosso: bool, scatti: i32) {
        // si segna sempre com'e' il pulsante, anche quando viene lasciato: all'apertura risulta ancora premuto
        let prima = std::mem::replace(&mut self.sinistro, m.sinistro);
        let clic = m.sinistro && !prima;
        if !m.sinistro {
            self.s.presa = None;
        }
        if !(mosso || clic || scatti != 0) {
            return;
        }
        self.s.fonte = Fonte::Mouse;
        if scatti != 0 {
            self.s.rotella(scatti);
            self.ridisegna = true;
        }
        if let Some(p) = self.s.presa {
            self.s.trascina(m.y - p);
            self.ridisegna = true;
            return;
        }
        let v = self.s.vista();
        if let Some((r, _, Some(b))) = v.elenco.filter(|_| clic) {
            if dentro([b[0] - 6.0, r[1], b[2] + 14.0, r[3]], m.x, m.y) {
                let p = if m.y >= b[1] && m.y < b[1] + b[3] { m.y - b[1] } else { b[3] / 2.0 };
                self.s.presa = Some(p);
                self.s.trascina(m.y - p);
                self.ridisegna = true;
                return;
            }
        }
        let sotto = v.zone.iter().find(|z| dentro(z.0, m.x, m.y)).map(|z| z.1);
        if sotto != self.s.fuoco {
            self.s.fuoco = sotto;
            self.ridisegna = true;
        }
        if clic {
            if self.s.scrive && sotto != Some(Az::Cerca) {
                self.s.scrive = false;
            }
            let da_salvare = sotto.and_then(|a| self.s.usa(a));
            self.salva(da_salvare);
            self.ridisegna = true;
        }
    }
    fn giro(&mut self) {
        let dt = std::mem::replace(&mut self.ultimo, Instant::now()).elapsed().as_secs_f32().min(0.1);
        self.ridisegna |= self.s.passa(dt);
        if self.motore.elapsed().as_secs() >= 1 {
            self.motore = Instant::now();
            let m = leggi_file("stato.json").and_then(|t| Motore::da(&t));
            self.ridisegna |= m != self.s.motore;
            self.s.motore = m;
        }
        topo::ascolta();
        let scatti = topo::scatti();
        // il gioco non e' in primo piano: niente comandi
        let Some(m) = mouse::leggi() else { return };
        if self.s.nata < 1.0 {
            return;
        }
        let ora = unsafe { windows::Win32::System::SystemInformation::GetTickCount64() };
        let mut leve = self.comandi.leve(ora).unwrap_or_else(|| comando::Leve { tasti: tasti::da_steam(), ..Default::default() });
        for (g, t) in leve.grilletti.into_iter().zip([LT, RT]) {
            if g > 0.4 {
                leve.tasti |= t;
            }
        }
        let pad = self.pad.giro(&leve, dt).tasti;
        if self.s.scrive {
            self.scrittura(dt);
        } else {
            let l = comando::Leve { tasti: da_tastiera(), ..Default::default() };
            let t = self.tastiera.giro(&l, dt).tasti;
            self.fai(Fonte::Tastiera, t);
            if self.s.scrive {
                // il tasto che ha aperto la ricerca non e' una lettera da scrivere
                self.giu = di_scrittura();
            }
        }
        self.fai(Fonte::Controller, pad);
        // il gioco col controller sposta da solo il puntatore: conta quanto si e' mosso il mouse vero
        let strada = comando::STRADA.load(std::sync::atomic::Ordering::SeqCst);
        let mosso = strada.wrapping_sub(self.strada) > 3 && (m.x, m.y) != self.mouse;
        if mosso {
            (self.strada, self.mouse) = (strada, (m.x, m.y));
        }
        self.col_mouse(m, mosso, scatti);
        // indietro chiude la finestra del gioco solo da fuori dai menu
        let fuori = self.s.fuori();
        let indietro_ora = leve.tasti & fuoco::B != 0 || premuto(0x51);
        let libera = std::mem::replace(&mut self.libera, fuori && !indietro_ora);
        if fuori && libera && indietro_ora {
            unsafe { crate::spedizioni::rivela() };
            self.uscita = Some(Instant::now());
        }
        // il gioco non ha chiuso: la schermata sotto si nasconde di nuovo
        if self.uscita.is_some_and(|t| t.elapsed().as_millis() > 700) {
            self.uscita = None;
            unsafe { crate::spedizioni::nascondi() };
        }
        indietro::giro(!fuori, leve.tasti, ora);
        self.nascosta = !fuori || (self.nascosta && [0x51, 0x1b, 0x0d].into_iter().any(premuto));
        if self.nascosta {
            tasti::sto_scrivendo();
        }
    }
}
azione!(FOTOGRAMMA, fotogramma, (_i: *mut c_void, _dt: *const f32, dialogo: usize) -> (), {
    let mut a = APERTA.lock().unwrap();
    let Some(a) = a.as_mut() else { return };
    ULTIMO.store(adesso() + 120, std::sync::atomic::Ordering::SeqCst);
    a.giro();
    if std::mem::replace(&mut a.ridisegna, false) {
        let v = a.s.vista();
        let mancanti = porta(dialogo + 0x120, "Arena", v.quadro);
        if std::mem::replace(&mut a.primo, false) {
            scrivi(&format!("[arena] finestra aperta, elementi non trovati {mancanti}, in piu' {}", v.mancati));
        }
    }
});

#[cfg(test)]
mod prove {
    use super::*;
    use crate::arena_dati::prove::catalogo;
    use std::collections::{BTreeSet, HashSet};

    fn pronto(motore: Option<Motore>) -> Stato {
        let mut s = Stato::nuovo(catalogo(true), None, motore);
        (s.nata, s.t) = (1.0, 1.0);
        s
    }
    fn fermo(s: &mut Stato) {
        s.t = 1.0;
        s.da = s.larghezze_finali();
    }
    /// Arma con tre effetti e altre versioni, messa nel primo posto.
    fn con_effetti(s: &mut Stato) -> u32 {
        let a = s.c.armi.iter().find(|a| a.effetti == 3 && a.varianti.len() > 6).unwrap().id;
        s.s.modo = SCELTE;
        s.s.armi[0] = Posto::Arma(a);
        s.allarga(Some(2));
        a
    }
    fn controlla(s: &Stato, dove: &str) {
        let v = s.vista();
        assert_eq!(v.mancati, 0, "{dove}: mancano pezzi");
        let nomi: HashSet<&str> = v.quadro.0.iter().map(|e| e.nome.as_str()).collect();
        assert_eq!(nomi.len(), v.quadro.0.len(), "{dove}: pezzi usati due volte");
        assert_eq!(nomi.len(), ARENA_PEZZI.iter().map(|p| p.1).sum::<usize>() + 3);
        for (i, (r, a)) in v.zone.iter().enumerate() {
            assert!(r[0] >= 50.0 && r[1] >= 112.0 && r[0] + r[2] <= 1870.0 && r[1] + r[3] <= 980.0, "{dove}: {a:?} fuori {r:?}");
            for (q, b) in &v.zone[i + 1..] {
                let sopra = r[0] + 0.5 < q[0] + q[2] && q[0] + 0.5 < r[0] + r[2] && r[1] + 0.5 < q[1] + q[3] && q[1] + 0.5 < r[1] + r[3];
                assert!(!sopra, "{dove}: {a:?} {r:?} sopra {b:?} {q:?}");
            }
        }
    }
    /// Con le quattro direzioni si arriva a tutto quello che si vede.
    fn raggiunge(s: &mut Stato, dove: &str) {
        fermo(s);
        controlla(s, dove);
        s.fonte = Fonte::Tastiera;
        let tutte: Vec<Az> = s.vista().zone.iter().map(|z| z.1).collect();
        let (mut viste, mut coda, scorri): (Vec<Az>, _, _) = (vec![], vec![Az::Capo(s.menu.unwrap_or(0))], s.scorri);
        while let Some(a) = coda.pop() {
            if viste.contains(&a) || !tutte.contains(&a) {
                continue;
            }
            viste.push(a);
            for v in [fuoco::SU, fuoco::GIU, fuoco::SINISTRA, fuoco::DESTRA] {
                (s.fuoco, s.scorri) = (Some(a), scorri);
                s.muovi(v);
                coda.push(s.fuoco.unwrap());
            }
        }
        s.scorri = scorri;
        let mancano: Vec<_> = tutte.iter().filter(|a| !viste.contains(a)).collect();
        assert!(mancano.is_empty(), "{dove}: non si arriva a {mancano:?}");
    }
    /// Il clic che ha aperto la finestra non conta; dopo averlo lasciato, ogni clic vale una volta.
    #[test]
    fn clic_del_mouse() {
        let mut a = Aperta::nuova(pronto(None), (0.0, 0.0));
        let r = a.s.vista().zone.iter().find(|z| z.1 == Az::Capo(0)).unwrap().0;
        let m = |sinistro| mouse::Mouse { x: r[0] + r[2] / 2.0, y: r[1] + r[3] / 2.0, sinistro, destro: false };
        a.col_mouse(m(true), true, 0);
        assert_eq!(a.s.menu, None);
        a.col_mouse(m(false), false, 0);
        a.col_mouse(m(true), false, 0);
        assert_eq!(a.s.menu, Some(0));
        a.s.allarga(None);
        a.col_mouse(m(true), false, 0);
        assert_eq!(a.s.menu, None, "tenuto premuto non riclicca");
    }
    #[test]
    fn si_arriva_dappertutto() {
        let mut s = pronto(None);
        raggiunge(&mut s, "chiusa");
        s.allarga(Some(0));
        for k in 0..s.c.categorie.len() {
            s.cambia_categoria(k);
            raggiunge(&mut s, "boss");
        }
        s.allarga(Some(1));
        raggiunge(&mut s, "difficolta");
        s.s.modo = 1;
        s.allarga(Some(2));
        raggiunge(&mut s, "armi casuali");
        con_effetti(&mut s);
        raggiunge(&mut s, "armi");
        s.tipi = true;
        s.scorri = 0;
        raggiunge(&mut s, "tipi");
        s.tipi = false;
        s.effetti = true;
        s.al_posto();
        raggiunge(&mut s, "effetti");
    }
    #[test]
    fn ogni_voce_ci_sta() {
        let mut s = pronto(None);
        s.allarga(Some(0));
        for id in s.c.boss.iter().map(|b| b.id).collect::<Vec<_>>() {
            s.s.boss = Some(id);
            s.allarga(Some(0));
            fermo(&mut s);
            controlla(&s, "boss");
            assert!(s.vista().zone.iter().any(|z| matches!(z.1, Az::Riga(i) if s.righe()[i].scelta)), "la riga scelta si vede");
        }
        s.s.modo = SCELTE;
        for id in s.c.armi.iter().map(|a| a.id).collect::<Vec<_>>() {
            s.s.armi = vec![Posto::Arma(id); 6];
            for e in [false, true] {
                s.effetti = e;
                s.allarga(Some(2));
                fermo(&mut s);
                controlla(&s, "arma");
            }
        }
    }
    /// Tutto coi soli tasti: boss, difficolta', arma, elemento, effetto e conferma.
    #[test]
    fn giro_completo_coi_tasti() {
        for fonte in [Fonte::Tastiera, Fonte::Controller] {
            let mut s = pronto(None);
            s.fonte = fonte;
            assert!(s.fuori());
            s.tasti(fuoco::GIU);
            assert_eq!(s.fuoco, Some(Az::Capo(0)));
            s.tasti(fuoco::A);
            assert!(!s.fuori() && s.menu == Some(0) && s.fuoco == Some(Az::Riga(0)));
            s.tasti(fuoco::GIU);
            s.tasti(fuoco::A);
            assert!(s.s.attiva && s.s.boss == Some(s.c.della(0)[0].0.id) && s.menu == Some(1));
            s.tasti(fuoco::GIU);
            s.tasti(fuoco::A);
            assert_eq!((s.s.difficolta, s.menu), (1, Some(2)));
            s.usa(Az::Modo(SCELTE));
            assert_eq!(s.fuoco, Some(Az::Posto(0)));
            s.tasti(fuoco::A);
            assert!(matches!(s.fuoco, Some(Az::Riga(_))));
            let k = s.righe().iter().position(|r| matches!(r.cosa, Cosa::Arma(Posto::Arma(a)) if s.c.arma(a).unwrap().effetti > 0 && !s.c.arma(a).unwrap().varianti.is_empty())).unwrap();
            s.fuoco = Some(Az::Riga(k));
            s.tasti(fuoco::A);
            assert_eq!(s.fuoco, Some(Az::Elemento(0)));
            s.tasti(fuoco::DESTRA);
            s.tasti(fuoco::A);
            assert_eq!(s.fuoco, Some(Az::VistaEffetti));
            s.tasti(fuoco::A);
            assert_eq!(s.fuoco, Some(Az::PostoEffetto(0)));
            s.tasti(fuoco::A);
            s.fuoco = Some(Az::Riga(2));
            s.tasti(fuoco::A);
            assert!(s.s.effetti[0][0].is_some_and(|e| s.arma().unwrap().gruppo.contains(&e)), "{:?}", s.avviso);
            // indietro, un passo alla volta fino a fuori
            for atteso in [Az::Posto(0), Az::Capo(2)] {
                s.tasti(fuoco::B);
                assert_eq!(s.fuoco, Some(atteso));
            }
            s.tasti(fuoco::B);
            assert!(s.uscita && s.fuori() && s.avviso.contains("non confermate"));
            s.fuoco = Some(Az::Conferma);
            let x = s.tasti(fuoco::A).expect("si salva");
            s.salvato(Ok(()));
            assert!(!s.cambiata() && s.fuori());
            assert_eq!(Scelta::da(&x.testo(&s.c), &s.c).unwrap(), x);
        }
    }
    #[test]
    fn effetti_giusti_per_l_arma() {
        let mut s = pronto(None);
        con_effetti(&mut s);
        s.usa(Az::VistaEffetti);
        // due della stessa famiglia non stanno insieme
        let a = s.arma().unwrap();
        let (x, y) = a.gruppo.iter().flat_map(|x| a.gruppo.iter().map(move |y| (*x, *y))).find(|(x, y)| x != y && contrasta(&s.c, &[Some(*x)], 9, *y)).unwrap();
        s.scegli(Cosa::Effetto(Some(x)));
        s.usa(Az::PostoEffetto(1));
        s.scegli(Cosa::Effetto(Some(y)));
        assert!(s.s.effetti[0][1].is_none() && s.avviso.contains("insieme"));
        s.scegli(Cosa::Effetto(Some(0)));
        assert_eq!(s.s.effetti[0], [Some(x), Some(0), None]);
        // cambiando elemento restano, cambiando arma no
        s.usa(Az::Elemento(2));
        assert_eq!(s.s.effetti[0][0], Some(x));
        s.scegli(Cosa::Arma(Posto::Caso));
        assert_eq!(s.s.effetti[0], [None; 3]);
        assert!(s.righe().is_empty());
    }
    #[test]
    fn ricerca() {
        let mut s = pronto(None);
        s.allarga(Some(0));
        s.usa(Az::Cerca);
        "fulgh".chars().for_each(|c| s.digita(c));
        let v = s.righe();
        assert!(!v.is_empty() && v.iter().all(|r| r.testo.starts_with("Fulghor")));
        s.finito_di_scrivere();
        assert_eq!(s.fuoco, Some(Az::Riga(0)));
        s.tasti(fuoco::B);
        assert!(!s.cerca() && s.menu == Some(0));
        "qqq".chars().for_each(|c| s.digita(c));
        assert!(s.righe().is_empty());
        controlla(&s, "nessun risultato");
        s.finito_di_scrivere();
        assert_eq!(s.fuoco, Some(Az::Cerca));
    }
    #[test]
    fn non_pronti_e_ospite() {
        let mut s = Stato::nuovo(catalogo(false), None, None);
        (s.nata, s.t) = (1.0, 1.0);
        s.allarga(Some(0));
        s.usa(Az::Riga(1));
        assert!(s.s.boss.is_none() && !s.s.attiva && s.avviso.contains("non è ancora pronto"));
        s.usa(Az::Attiva);
        assert!(s.usa(Az::Conferma).is_none() && s.avviso.contains("Nessun boss"));
        s.usa(Az::Attiva);
        assert!(s.usa(Az::Conferma).is_some(), "spenta si puo' sempre salvare");
        let mut s = pronto(Some(Motore { fase: "pronta".into(), messaggio: String::new(), ospite: Some(false) }));
        s.allarga(Some(1));
        s.usa(Az::Diff(3));
        assert_eq!(s.s.difficolta, 0);
        for m in 0..3 {
            s.allarga(Some(m));
            raggiunge(&mut s, "ospite");
        }
    }
    /// ANTEPRIMA = cartella: scrive com'e' la schermata, per strumenti/vedi.py.
    #[test]
    fn anteprima_arena() {
        let Ok(dove) = std::env::var("ANTEPRIMA") else { return };
        let mut nomi = BTreeSet::new();
        let mut foto = |s: &Stato, nome: &str| {
            assert!(nomi.insert(nome.to_string()));
            let righe: Vec<String> = s.vista().quadro.0.iter().map(|e| format!("{}\t{}\t{}\t{}\t{}\t{}\t{}", e.nome, e.x, e.y, e.sx, e.sy, e.colore.map_or(String::new(), crate::colore::hex), e.testo.clone().unwrap_or("\u{1}".into()))).collect();
            std::fs::write(format!("{dove}/quadro_arena_{nome}.txt"), righe.join("\n")).unwrap();
        };
        let mut s = pronto(Some(Motore { fase: "pronta".into(), messaggio: String::new(), ospite: Some(true) }));
        s.fonte = Fonte::Controller;
        s.allarga(Some(0));
        fermo(&mut s);
        foto(&s, "boss");
        s.usa(Az::Riga(6));
        s.usa(Az::Diff(4));
        con_effetti(&mut s);
        s.s.armi[1] = Posto::Caso;
        let v: Vec<u32> = [90, 200, 333].map(|i| s.c.armi[i].id).into();
        for (p, a) in s.s.armi[2..5].iter_mut().zip(v) {
            *p = Posto::Arma(a);
        }
        s.al_posto();
        s.fuoco = Some(Az::Posto(0));
        fermo(&mut s);
        foto(&s, "armi");
        s.usa(Az::VistaEffetti);
        let r = s.righe()[4].cosa;
        s.scegli(r);
        s.usa(Az::PostoEffetto(1));
        s.fuoco = Some(Az::Riga(3));
        foto(&s, "effetti");
        s.allarga(Some(1));
        fermo(&mut s);
        foto(&s, "difficolta");
        s.nata = 0.35;
        foto(&s, "nasce");
    }
}
