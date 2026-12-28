//! Finestra dell'arena: boss, difficolta' e armi prima di partire. Sta nella stessa schermata della finestra dei colori
//! (gruppo "Arena" di 01_071_SkinEditor) e usa gli stessi pezzi del gioco. Col motore parla solo coi file di `arena_dati`.
use crate::{arena_dati::*, arena_numeri::{Numeri, Schede, SCALE, STATI, TIPI}, azione, finestra::{self, *}, fuoco, gioco::*, lista::Riquadro, scrivi};
use std::{ffi::c_void, sync::Mutex};

type Tela = finestra::Tela<Az>;
type Vista = finestra::Vista<Az>;

/// Il punto da cui si allarga: il bottone "Arena" in fondo alla lista delle spedizioni.
const NASCE: Riquadro = [85.0, 842.0, 470.0, 68.0];
const NOMI_MENU: [&str; 3] = ["Boss", "Difficoltà", "Armi"];

/// Quanto ci mettono i numeri dell'arma a passare dai vecchi ai nuovi.
const CONTA: f32 = 0.45;
/// Altezza della scheda con icona e statistiche.
const SCHEDA: f32 = 140.0;

/// Tutto quello che si puo' premere. E' anche il posto del riquadro di tastiera e controller.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Az {
    Salva,
    Capo(usize),
    Categoria(usize),
    Cerca,
    Riga(usize),
    Diff(usize),
    Livello(u32),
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
    /// Premuto Avvia, e la scelta e' salvata: la finestra si chiude e si parte.
    avvia: bool,
    /// Gia' detto che con altri giocatori la mod serve a tutti.
    avvisato: bool,
    ps: bool,
    /// Larghezze dei tre menu prima dell'ultimo cambio e a che punto e' il passaggio.
    da: [f32; 3],
    t: f32,
    nata: f32,
    /// Trascinando la barra: distanza fra il puntatore e la cima del cursore.
    presa: Option<f32>,
    tabella: Schede,
    /// Statistiche mostrate: da dove, verso dove e a che punto.
    conta: (Numeri, Numeri, f32),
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
            avvia: false,
            avvisato: false,
            ps: false,
            da: [0.0; 3],
            t: 1.0,
            nata: 0.0,
            presa: None,
            tabella: Schede::default(),
            conta: (Numeri::default(), Numeri::default(), 1.0),
            c,
        };
        r.da = r.larghezze_finali();
        r
    }
    // ---- statistiche ----
    fn numeri(&self) -> Numeri {
        match self.s.armi[self.posto] {
            Posto::Arma(a) => self.tabella.con(a, &self.s.effetti[self.posto]).unwrap_or_default(),
            _ => Numeri::default(),
        }
    }
    fn numeri_ora(&self) -> Numeri {
        self.conta.0.verso(&self.conta.1, morbido(self.conta.2))
    }
    fn icona_di(&self, p: Posto) -> String {
        if let Posto::Arma(a) = p { self.tabella.icona(a) } else { String::new() }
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
        if self.solo_ospite() {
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
                self.vai(Az::Livello(self.s.livello));
            }
            Az::Livello(l) => {
                self.s.livello = l;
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
            Az::Conferma | Az::Salva => {
                let p = self.perche();
                if !p.is_empty() {
                    self.dice(p);
                } else if a == Az::Conferma && !crate::motore::pronto() {
                    self.dice("Il salto al Colosseo non è installato: riavvia l'installatore");
                } else if a == Az::Conferma && !crate::spedizioni::da_solo() && !std::mem::replace(&mut self.avvisato, true) {
                    self.dice("Con altri giocatori serve la stessa mod a tutti: usa una password. Avvia di nuovo per partire");
                } else {
                    self.avvia = a == Az::Conferma;
                    self.s.sistema(&self.c);
                    return Some(self.s.clone());
                }
            }
        }
        None
    }
    fn scrivi_scelta(&mut self, s: Option<Scelta>) {
        if let Some(s) = s {
            let r = salva(&s.testo(&self.c));
            self.salvato(r);
        }
    }
    /// Il file e' stato scritto davvero?
    fn salvato(&mut self, r: Result<(), String>) {
        match r {
            Ok(()) => {
                self.salvata = self.s.clone();
                self.allarga(None);
                self.vai(Az::Conferma);
                self.dice(if self.avvia { "Si parte" } else { "Scelta salvata" });
            }
            Err(e) => {
                scrivi(&format!("[arena] scelta non salvata: {e}"));
                self.avvia = false;
                self.dice("Non riesco a salvare la scelta");
            }
        }
    }
    /// Indietro chiude la finestra solo da fuori dai menu e senza modifiche appese.
    fn fuori_dai_menu(&self) -> bool {
        self.menu.is_none() && !self.scrive && (self.uscita || !self.cambiata())
    }
    fn torna(&mut self) {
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
            self.dice("Modifiche non salvate. Indietro di nuovo per uscire");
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
            return self.usa(Az::Salva);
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
    fn avanza(&mut self, dt: f32) -> bool {
        let prima = (self.nata, self.t);
        self.nata = (self.nata + dt / APERTURA).min(1.0);
        self.t = (self.t + dt / ALLARGA).min(1.0);
        let nuovi = self.numeri();
        if nuovi != self.conta.1 {
            self.conta = (self.numeri_ora(), nuovi, 0.0);
        }
        let conta = self.conta.2;
        self.conta.2 = (conta + dt / CONTA).min(1.0);
        prima != (self.nata, self.t) || conta != self.conta.2
    }
    // ---- come si vede ----
    fn larghezze_finali(&self) -> [f32; 3] {
        let peso = |m: usize| if self.menu == Some(m) { [3.4, 1.7, if self.s.modo == SCELTE { 4.6 } else { 2.2 }][m] } else { 1.0 };
        let tot: f32 = (0..3).map(peso).sum();
        std::array::from_fn(|m| (FINESTRA[2] - 48.0 - 2.0 * SPAZIO) * peso(m) / tot)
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
            1 => {
                grande(z, &mut y, if self.solo_ospite() { "Decide chi ospita" } else { &self.c.difficolta[self.s.difficolta].1 });
                z.scritta(x, y + 14.0, w, 17.0, true, &format!("Tu al livello {}", self.s.livello));
                y += 23.0;
            }
            0 if self.solo_ospite() => grande(z, &mut y, "Decide chi ospita"),
            0 => {
                grande(z, &mut y, &self.c.nome_boss(self.s.boss));
                let sotto = self.s.boss.and_then(|b| self.c.boss(b)).map_or("Diverso a ogni partenza".into(), |b| b.categorie.iter().map(|k| self.c.categorie[*k].as_str()).collect::<Vec<_>>().join(", "));
                for r in a_capo(&sotto, 17.0, w, 2) {
                    z.scritta(x, y + 14.0, w, 17.0, true, &r);
                    y += 23.0;
                }
            }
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
        z.barra_cerca(r, self.scrive, &self.testo, cosa, Az::Cerca);
    }
    fn elenco(&self, z: &mut Tela, x: f32, y: f32, w: f32, fondo: f32) -> Elenco {
        let righe: Vec<_> = self.righe().into_iter().map(|r| Voce { icona: if let Cosa::Arma(p) = r.cosa { self.icona_di(p) } else { String::new() }, testo: r.testo, nota: ("", ORO), destra: 0.0, scelta: r.scelta, spenta: r.spenta }).collect();
        z.elenco([x, y, w, fondo - y], &righe, self.scorri, Az::Riga)
    }
    fn largo_boss(&self, z: &mut Tela, [x, y, w, h]: Riquadro) -> Option<Elenco> {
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
    /// Icona, attacco diviso per tipo, attributi e stati dell'arma scelta. Verde o rosso: l'hanno cambiato gli effetti.
    fn scheda(&self, z: &mut Tela, [x, y, w]: [f32; 3]) {
        let posto = self.s.armi[self.posto];
        let quadro = [x, y, 124.0, 124.0];
        z.cornice(P::Casella, quadro);
        let icona = self.icona_di(posto);
        if !icona.is_empty() {
            // un'arma nuova si allarga come le finestre
            let nuova = self.conta.0.icona != self.conta.1.icona;
            let lato = if nuova { misto(84.0, 116.0, morbido(self.conta.2)) } else { 116.0 };
            z.icona(x + 62.0 - lato / 2.0, y + 62.0 - lato / 2.0, lato, &icona);
        }
        let (x, w) = (x + 140.0, w - 140.0);
        let Posto::Arma(id) = posto else {
            return z.scritta(x, y + 62.0, w, 17.0, true, if posto == Posto::Caso { "Le statistiche dipendono dall'arma che esce" } else { "Scegli un'arma per vedere le statistiche" });
        };
        let Some(base) = self.tabella.con(id, &[]) else { return };
        let (ora, fine) = (self.numeri_ora(), self.numeri());
        let l = w / 6.0;
        let voce = |z: &mut Tela, k: usize, l: f32, y: f32, nome: &str, [ora, fine, base]: [f32; 3]| {
            let vx = x + l * k as f32;
            z.scritta(vx, y, l - 4.0, 13.5, true, nome);
            let t = format!("{:.0}", ora);
            if (fine - base).abs() < 0.5 {
                z.scritta(vx, y + 20.0, l - 4.0, 19.0, fine < 0.5, &t);
            } else {
                z.colorata(vx, y + 20.0, l - 4.0, 19.0, if fine > base { VERDE } else { ROSSO }, &t);
            }
        };
        let barra = |z: &mut Tela, k: usize, v: f32| {
            let vx = x + l * k as f32;
            z.linea(P::Tenue, vx, y + 80.0, l - 12.0);
            if v >= 1.0 {
                z.linea(P::Linea, vx, y + 80.0, (l - 12.0) * (v / 250.0).clamp(0.08, 1.0));
            }
        };
        voce(z, 0, l, y + 46.0, "Attacco", [ora.totale(), fine.totale(), base.totale()]);
        barra(z, 0, ora.totale());
        for k in 0..5 {
            voce(z, k + 1, l, y + 46.0, TIPI[k], [ora.attacco[k], fine.attacco[k], base.attacco[k]]);
            barra(z, k + 1, ora.attacco[k]);
        }
        // sotto solo quello che c'e': attributi che contano e stati che accumula
        let righe = SCALE.iter().enumerate().map(|(k, n)| (*n, [ora.scala[k], fine.scala[k], base.scala[k]])).chain(STATI.iter().enumerate().map(|(k, n)| (*n, [ora.stati[k], fine.stati[k], base.stati[k]])));
        let sotto: Vec<_> = righe.filter(|r| r.1[1] >= 0.5).collect();
        let l = w / sotto.len().max(6) as f32;
        for (k, (nome, v)) in sotto.into_iter().enumerate() {
            voce(z, k, l, y + 98.0, nome, v);
        }
    }
    fn largo_armi(&self, z: &mut Tela, [x, y, w, h]: Riquadro) -> Option<Elenco> {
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
            let icona = self.icona_di(*p);
            let da = if icona.is_empty() { 14.0 } else { 66.0 };
            if !icona.is_empty() {
                z.icona(x + 10.0, r[1] + 7.0, 48.0, &icona);
            }
            let lw = sin - da - 12.0;
            z.scritta(x + da, r[1] + 21.0, lw, if largo(&nome, 20.0) > lw { 16.5 } else { 20.0 }, *p == Posto::Vuoto, &nome);
            let n = self.s.effetti[i].iter().flatten().count();
            let cambiati = match n {
                0 => String::new(),
                1 => ", 1 effetto cambiato".into(),
                n => format!(", {n} effetti cambiati"),
            };
            z.scritta(x + da, r[1] + 45.0, lw, 15.0, true, &format!("{sotto}{cambiati}"));
            z.zone.push((r, Az::Posto(i)));
        }
        z.fila(x, y + h - 30.0, sin, &[("Tutte casuali".into(), false, Az::TutteCasuali), ("Svuota".into(), false, Az::Svuota)]);
        z.filo(x + sin + 22.0, y, h);
        // parte destra: l'arma del posto scelto, oppure i suoi effetti
        let (dx, dw) = (x + sin + 44.0, w - sin - 44.0);
        let posto = self.s.armi[self.posto];
        let nome = format!("{}. {}", self.posto + 1, self.descrivi(posto).0);
        let (la, le) = (largo("Arma", 17.0) + 26.0, largo("Effetti", 17.0) + 26.0);
        let lt = dw - la - le - 160.0;
        self.scheda(z, [dx, y, dw]);
        z.scritta(dx + 140.0, y + 15.0, lt, if largo(&nome, 22.0) > lt { 16.5 } else { 22.0 }, false, &nome);
        z.tastino([dx + dw - la - le - 7.0, y, la, 30.0], "Arma", !self.effetti, Az::VistaArma);
        z.tastino([dx + dw - le, y, le, 30.0], "Effetti", self.effetti, Az::VistaEffetti);
        let mut y2 = y + SCHEDA;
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
                let a_volte = self.tabella.effetti.get(&e.id).map_or(0, |c| c.a_volte);
                let info = if a_volte != 0 { format!("{} ({a_volte:+}%)", e.info) } else { e.info.clone() };
                for (k, r) in a_capo(&info, 16.0, dw, 2).iter().enumerate() {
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
    fn guida(&self) -> Vec<Guida> {
        if self.scrive {
            return vec![(vec!["Invio"], "Vai all'elenco"), (vec!["Esc"], "Annulla")];
        }
        let t = nomi_tasti(self.fonte, self.ps);
        let mut v = vec![(vec![t.lb, t.rb], "Menu")];
        match self.menu {
            Some(0) => v.push((vec![t.lt, t.rt], "Categoria")),
            Some(2) if self.s.modo == SCELTE => v.push((vec![t.lt, t.rt], if self.effetti { "Categoria" } else { "Tipo" })),
            _ => {}
        }
        v.push((vec![t.y], "Salva"));
        v
    }
    fn vista_a(&self, t: f32) -> Vista {
        let mut z = Tela::nuova();
        let k = morbido(self.nata);
        let [x, y, w, h]: Riquadro = std::array::from_fn(|i| misto(NASCE[i], FINESTRA[i], k));
        z.q.scala("Velo", x + 3.0, y + 3.0, (w - 6.0) / 100.0, (h - 6.0) / 100.0);
        z.cornice(P::Pannello, [x, y, w, h]);
        let mut elenco = None;
        if self.nata >= 1.0 {
            z.scritta(x + 24.0, y + 40.0, 500.0, 30.0, false, "Arena");
            let r = [x + w - 24.0 - 210.0, y + 18.0, 210.0, 42.0];
            z.cornice(P::Bottone, r);
            z.centro(r, 19.0, "Salva");
            z.zone.push((r, Az::Salva));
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
                z.scritta(mx + 20.0, MENU_Y[0] + 29.0, l - 40.0, 24.0, false, NOMI_MENU[m]);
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
                            self.livelli(&mut z, interno);
                        }
                        _ => elenco = self.largo_armi(&mut z, interno),
                    }
                }
                mx += l + SPAZIO;
            }
            // in fondo: cosa succede adesso, il motore, i tasti e la conferma
            let perche = self.perche();
            let (t, grigio) = if !self.avviso.is_empty() { (self.avviso.as_str(), false) } else if !perche.is_empty() { (perche, false) } else if self.cambiata() { ("Hai modifiche da salvare", true) } else { ("Scelta salvata", true) };
            z.scritta(x + 24.0, 896.0, 1200.0, 20.0, grigio, t);
            z.scritta(x + 24.0, 921.0, 540.0, 16.0, true, &Motore::dice(&self.motore));
            z.guida(&self.guida());
            let r = [x + w - 24.0 - 210.0, 896.0, 210.0, 46.0];
            z.cornice(P::Bottone, r);
            if perche.is_empty() {
                z.cornice(P::Cursore, r);
            }
            z.centro(r, 20.0, "Avvia");
            z.zone.push((r, Az::Conferma));
        }
        let coi_tasti = self.coi_tasti();
        z.finita(self.fuoco, coi_tasti, elenco)
    }
    /// Sotto le difficolta', in fondo: sta sempre nello stesso punto, qualunque sia il boss.
    fn livelli(&self, z: &mut Tela, [x, y, w, h]: Riquadro) {
        let y = y + h - 132.0;
        z.titolo(x, y, w, "Il tuo livello");
        let n = self.c.livelli;
        let l = (w - 6.0 * (n - 1) as f32) / n as f32;
        for k in 1..=n {
            z.tastino([x + (l + 6.0) * (k - 1) as f32, y + 48.0, l, 40.0], &k.to_string(), k == self.s.livello, Az::Livello(k));
        }
        z.scritta(x, y + 112.0, w, 17.0, true, "Vale solo per te: in gruppo ognuno sceglie il suo");
    }
    fn difficolta(&self) -> Vec<usize> {
        self.s.boss.and_then(|b| self.c.boss(b)).map_or((0..self.c.difficolta.len()).collect(), |b| b.difficolta.clone())
    }
}
impl Schermo for Stato {
    type Az = Az;
    const NOME: &'static str = "arena";
    fn mani(&mut self) -> Mani<'_, Az> {
        Mani { fonte: &mut self.fonte, fuoco: &mut self.fuoco, ps: &mut self.ps, presa: &mut self.presa, scrive: &mut self.scrive, testo: &mut self.testo, scorri: &mut self.scorri }
    }
    fn vista(&self) -> Vista {
        self.vista_a(self.t)
    }
    fn finale(&self) -> Vista {
        self.vista_a(1.0)
    }
    fn passa(&mut self, dt: f32) -> bool {
        self.avanza(dt)
    }
    fn nata(&self) -> bool {
        self.nata >= 1.0
    }
    fn premi(&mut self, tasti: u32) {
        let s = self.tasti(tasti);
        self.scrivi_scelta(s);
    }
    fn clicca(&mut self, a: Az) {
        let s = self.usa(a);
        self.scrivi_scelta(s);
    }
    fn indietro(&mut self) {
        self.torna();
    }
    fn fuori(&self) -> bool {
        self.fuori_dai_menu()
    }
    fn parte(&mut self) -> bool {
        std::mem::take(&mut self.avvia)
    }
    fn ogni_secondo(&mut self) -> bool {
        let m = leggi_file("stato.json").and_then(|t| Motore::da(&t));
        let cambiato = m != self.motore;
        self.motore = m;
        cambiato
    }
    fn quante_righe(&self) -> usize {
        self.righe().len()
    }
    fn riga(i: usize) -> Az {
        Az::Riga(i)
    }
    fn numero_riga(a: Az) -> Option<usize> {
        if let Az::Riga(i) = a { Some(i) } else { None }
    }
    fn casella_cerca() -> Az {
        Az::Cerca
    }
    fn inizio(&self) -> Az {
        Az::Capo(self.menu.unwrap_or(0))
    }
}
static APERTA: Mutex<Option<Aperta<Stato>>> = Mutex::new(None);

/// Il bottone si aggiunge solo se il motore ha messo il suo catalogo.
pub fn presente() -> bool {
    cartella().is_some_and(|c| c.join("catalogo.json").is_file())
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
    let tabella = Schede::dal_gioco(&c);
    scrivi(&format!("[arena] statistiche di {} armi e {} effetti", tabella.armi.len(), tabella.effetti.len()));
    let mut s = Stato::nuovo(c, scelta, motore);
    s.tabella = tabella;
    finestra::apri(&APERTA, d, s, &FOTOGRAMMA);
    true
}
azione!(FOTOGRAMMA, fotogramma, (_i: *mut c_void, _dt: *const f32, dialogo: usize) -> (), {
    giro_di(&APERTA, dialogo);
});

#[cfg(test)]
mod prove {
    use super::*;
    use crate::{arena_dati::prove::catalogo, misure::ARENA_PEZZI};
    use std::collections::{BTreeSet, HashSet};

    fn pronto(motore: Option<Motore>) -> Stato {
        let mut s = Stato::nuovo(catalogo(true), None, motore);
        (s.nata, s.t) = (1.0, 1.0);
        s.tabella = crate::arena_numeri::prove::tabella(&s.c);
        s
    }
    fn fermo(s: &mut Stato) {
        s.t = 1.0;
        s.da = s.larghezze_finali();
        s.conta = (s.numeri(), s.numeri(), 1.0);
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
        let m = |sinistro| crate::mouse::Mouse { x: r[0] + r[2] / 2.0, y: r[1] + r[3] / 2.0, sinistro, destro: false };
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
            assert!(s.s.boss == Some(s.c.della(0)[0].0.id) && s.menu == Some(1));
            s.tasti(fuoco::GIU);
            s.tasti(fuoco::A);
            assert_eq!((s.s.difficolta, s.menu, s.fuoco), (1, Some(1), Some(Az::Livello(15))));
            s.tasti(fuoco::SINISTRA);
            s.tasti(fuoco::A);
            assert_eq!((s.s.livello, s.menu), (14, Some(2)));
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
            assert!(s.uscita && s.fuori() && s.avviso.contains("non salvate"));
            s.fuoco = Some(Az::Conferma);
            assert!(s.tasti(fuoco::A).is_none() && s.avviso.contains("password"), "in gruppo prima avvisa");
            let x = s.tasti(fuoco::A).expect("si salva");
            s.salvato(Ok(()));
            assert!(!s.cambiata() && s.fuori() && s.parte() && !s.parte(), "si parte una volta sola");
            s.tasti(fuoco::Y);
            s.salvato(Ok(()));
            assert!(!s.parte(), "Salva non fa partire");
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
    /// I numeri partono dai vecchi, si fermano sui nuovi e poi non si ridisegna piu'.
    #[test]
    fn numeri_che_scorrono() {
        let mut s = pronto(None);
        let a = con_effetti(&mut s);
        fermo(&mut s);
        let e = s.arma().unwrap().gruppo[0];
        s.tabella.effetti.insert(e, crate::arena_numeri::Cambio { per: [1.5, 1.0, 1.0, 1.0, 1.0], piu: [0.0; 5], stati: [0.0; 6], a_volte: 0 });
        s.s.effetti[0][0] = Some(e);
        let (prima, dopo) = (s.tabella.armi[&a].attacco[0], s.numeri().attacco[0]);
        assert!(dopo > prima && s.avanza(0.05));
        let meta = s.numeri_ora().attacco[0];
        assert!(prima < meta && meta < dopo, "{prima} {meta} {dopo}");
        while s.avanza(0.05) {}
        assert_eq!(s.numeri_ora(), s.numeri());
        controlla(&s, "numeri cambiati");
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
        assert!(s.s.boss.is_none() && s.avviso.contains("non è ancora pronto"));
        assert!(s.usa(Az::Salva).is_none() && s.avviso.contains("Nessun boss"));
        let mut s = pronto(Some(Motore { fase: "pronta".into(), messaggio: String::new(), ospite: Some(false) }));
        s.allarga(Some(1));
        s.usa(Az::Diff(3));
        assert_eq!(s.s.difficolta, 0);
        s.usa(Az::Livello(9)); // il livello e' di ognuno, anche di chi non ospita
        assert_eq!(s.s.livello, 9);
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
        s.scegli(Cosa::Effetto(Some(8110702))); // fuoco nell'arma
        s.usa(Az::PostoEffetto(1));
        s.fuoco = Some(Az::Riga(3));
        s.avanza(CONTA * 0.2);
        foto(&s, "effetti_meta");
        fermo(&mut s);
        foto(&s, "effetti");
        s.allarga(Some(1));
        fermo(&mut s);
        foto(&s, "difficolta");
        s.nata = 0.35;
        foto(&s, "nasce");
    }
}
