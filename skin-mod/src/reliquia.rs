//! Finestra "Modifica reliquie" dentro al gioco, con lo stesso aspetto delle altre. Le regole stanno in `reliquie`,
//! la ricerca e la scrittura in `reliquia_memoria`. Chiudendo, le modifiche in regola si salvano da sole.
use crate::{azione, finestra::{self, *}, fuoco, gioco::*, lista::Riquadro, reliquia_memoria::{self as memoria, Trovata}, reliquie::{self, motivo, quanti, somma, vuoto, Buff, Dati, Eff, VUOTO}, scrivi};
use std::{
    ffi::c_void,
    sync::{mpsc, Mutex},
};

type Tela = finestra::Tela<Az>;
type Vista = finestra::Vista<Az>;
const NASCE: Riquadro = [560.0, 480.0, 800.0, 90.0];
/// A sinistra i comandi, a destra la reliquia con tutti i suoi effetti, come personaggio e colori allo specchio.
const COMANDI: Riquadro = [74.0, MENU_Y[0], 800.0, MENU_Y[1] - MENU_Y[0]];
const RELIQUIA: Riquadro = [906.0, MENU_Y[0], 940.0, MENU_Y[1] - MENU_Y[0]];
/// I due pulsanti sopra la finestra, al centro.
const SOPRA: [Riquadro; 2] = [[736.0, 54.0, 218.0, 46.0], [966.0, 54.0, 218.0, 46.0]];
const COLORI: [&str; 4] = ["Rosso", "Blu", "Giallo", "Verde"];
/// Nome corto e icona di ogni categoria, nell'ordine dei dati; l'ultima raccoglie i buff legati a un eroe.
const TIPI: [(&str, u32); 14] = [("Attributi", 20293), ("Attacco", 20206), ("Arte", 20297), ("Abilità", 20296), ("Magie", 20207), ("Difesa", 20208), ("Status", 20980), ("Ripristino", 20291), ("Azioni", 20222), ("Armi", 20278), ("Oggetti", 20267), ("Ambiente", 20310), ("Squadra", 20295), ("Eroi", 20229)];
const LARGA: f32 = 44.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Az {
    /// Riga della reliquia: buff, malus o posto libero.
    Posto(usize),
    Categoria(usize),
    Cerca,
    Riga(usize),
    /// Riga e livello: +0, +1, +2...
    Livello(usize, usize),
    Colore(i32),
    Profonda(bool),
    Controlla,
    Crea,
    Annulla,
    Salva,
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum Sch {
    Reliquia,
    Buff,
    Malus,
    /// Esito del controllo su tutte le reliquie.
    Controllo,
}
enum Fase {
    Cerco(mpsc::Receiver<Result<Trovata, String>>),
    Errore(String),
    Pronta,
}
pub struct Stato {
    fase: Fase,
    d: &'static Dati,
    /// Com'e' adesso nel gioco, e com'era all'apertura.
    tr: Trovata,
    /// Se ne sta creando una da zero.
    nuova: bool,
    /// Quella che si stava guardando prima di crearne una.
    lasciata: Option<Trovata>,
    controllo: Option<mpsc::Receiver<Vec<Trovata>>>,
    /// Reliquie nei calici e nei preset: si cercano la prima volta che si cambia colore.
    calici: Option<memoria::Calici>,
    cerca_calici: Option<(mpsc::Receiver<memoria::Calici>, i32)>,
    quante: usize,
    storte: Vec<Trovata>,
    prima: (u32, Buff),
    /// Bozza: diventa vera salvando.
    id: u32,
    b: Buff,
    sch: Sch,
    posto: usize,
    /// Buff scelto che aspetta il suo malus.
    nuovo: u32,
    solo_malus: bool,
    offerte: Vec<u32>,
    legali: bool,
    /// 0 = tutte.
    categoria: usize,
    avviso: String,
    avvisato: bool,
    testo: String,
    scrive: bool,
    scorri: usize,
    fuoco: Option<Az>,
    fonte: Fonte,
    ps: bool,
    nata: f32,
    presa: Option<f32>,
}
/// Posto e se e' un malus; con `libero` anche il primo posto vuoto.
fn righe(b: &Buff, libero: bool) -> Vec<(usize, bool)> {
    let mut v = vec![];
    for i in (0..3).filter(|i| !vuoto(b[*i])) {
        v.push((i, false));
        if !vuoto(b[i + 3]) {
            v.push((i, true));
        }
    }
    v.extend((0..3).find(|i| vuoto(b[*i])).filter(|_| libero).map(|i| (i, false)));
    v
}
fn icona_di(e: &Eff) -> String {
    format!("MENU_StatusIcon_{:05}", e.icona)
}
fn colore_somma(e: &Eff) -> &'static str {
    match e.somma {
        'y' => VERDE,
        'n' => ROSSO,
        _ => ORO,
    }
}
/// Nome senza livello, e il livello: "Attacco fisico +2" -> ("Attacco fisico", 2).
fn livello(n: &str) -> (&str, u32) {
    match n.rsplit_once(" +") {
        Some((a, b)) if b.len() == 1 => b.parse().map_or((n, 0), |k| (a, k)),
        _ => (n, 0),
    }
}
/// Eroe a cui serve un buff: "[Nome] ...".
fn eroe(n: &str) -> Option<&str> {
    n.strip_prefix('[')?.split_once(']').map(|x| x.0)
}
impl Stato {
    fn nuovo(d: &'static Dati, fase: Fase) -> Self {
        let niente = Trovata::nessuna();
        Stato { fase, d, prima: (0, niente.b), id: 0, b: niente.b, tr: niente, nuova: false, lasciata: None, controllo: None, calici: None, cerca_calici: None, quante: 0, storte: vec![], sch: Sch::Reliquia, posto: 0, nuovo: 0, solo_malus: false, offerte: vec![], legali: true, categoria: 0, avviso: String::new(), avvisato: false, testo: String::new(), scrive: false, scorri: 0, fuoco: None, fonte: Fonte::Mouse, ps: false, nata: 0.0, presa: None }
    }
    /// Mostra una reliquia del gioco, buttando la bozza.
    fn guarda(&mut self, t: Trovata) {
        (self.id, self.b, self.prima) = (t.id, t.b, (t.id, t.b));
        self.tr = t;
        self.nuova = false;
        self.fase = Fase::Pronta;
        let i = self.colpevole().unwrap_or(0);
        self.alla_reliquia(self.b[i]);
    }
    fn arrivata(&mut self, r: Result<Trovata, String>) {
        match r {
            Ok(t) => {
                scrivi(&format!("[reliquie] trovata {:x} tipo {}", t.codice, t.id));
                self.guarda(t);
            }
            Err(x) => {
                scrivi(&format!("[reliquie] {x}"));
                self.fase = Fase::Errore(x);
            }
        }
    }
    fn pronta(&self) -> bool {
        matches!(self.fase, Fase::Pronta)
    }
    fn blocco(&self) -> Option<&'static str> {
        if self.nuova { None } else { self.d.modificabile(self.tr.id, &self.tr.b).err() }
    }
    fn posti(&self) -> Vec<(usize, bool)> {
        righe(&self.b, self.blocco().is_none())
    }
    fn cambiata(&self) -> bool {
        if self.nuova { quanti(&self.b) > 0 } else { (self.id, self.b) != (self.tr.id, self.tr.b) }
    }
    /// Perche' non e' in regola; vuoto se lo e'.
    fn perche(&self) -> &'static str {
        if quanti(&self.b) == 0 {
            return "scegli almeno un buff";
        }
        match self.d.controlla(self.id, &self.b) {
            0 if self.d.sospetta(self.id, &self.b) => motivo(99),
            c => motivo(c),
        }
    }
    /// Il posto del buff che la tiene fuori regola: da cambiare per primo.
    fn colpevole(&self) -> Option<usize> {
        if self.blocco().is_some() || self.perche() != motivo(99) { None } else { self.d.da_cambiare(self.id, &self.b).first().copied() }
    }
    /// Cosa fare per metterla in regola, quando si sa.
    fn rimedio(&self) -> Option<String> {
        self.colpevole().map(|i| format!("Cambia prima «{}»: oggi il gioco non lo estrae, e così non si può salvare", self.nome(self.b[i])))
    }
    fn nome(&self, e: u32) -> &str {
        self.d.eff(e).map_or("(sconosciuto)", |e| &e.nome)
    }
    /// Come `dice`, per quello che non si puo' fare: si sente anche.
    fn nega(&mut self, t: impl Into<String>) {
        crate::suoni::nega();
        self.dice(t);
    }
    fn dice(&mut self, t: impl Into<String>) {
        self.avviso = t.into();
    }
    fn coi_tasti(&self) -> bool {
        self.fonte != Fonte::Mouse
    }
    /// Quello che si puo' scegliere, con categoria e ricerca. Cercando si guarda in tutte.
    fn singole(&self) -> Vec<u32> {
        let cosa = semplice(&self.testo);
        self.offerte.iter().copied().filter(|e| {
            let Some(e) = self.d.eff(*e) else { return false };
            if !cosa.trim().is_empty() {
                let n = semplice(&e.nome);
                return cosa.split_whitespace().all(|p| n.contains(p));
            }
            self.del_tipo(e, self.categoria)
        }).collect()
    }
    fn del_tipo(&self, e: &Eff, k: usize) -> bool {
        k == 0 || if k == TIPI.len() { eroe(&e.nome).is_some() } else { e.categorie >> (k - 1) & 1 != 0 }
    }
    /// Le scelte, con i livelli dello stesso effetto insieme e in ordine.
    fn scelte(&self) -> Vec<Vec<u32>> {
        let mut v: Vec<(&str, Vec<u32>)> = vec![];
        for e in self.singole() {
            let n = livello(self.nome(e)).0;
            match v.iter_mut().find(|x| x.0 == n) {
                Some(x) => x.1.push(e),
                None => v.push((n, vec![e])),
            }
        }
        v.into_iter().map(|(_, mut x)| {
            x.sort_by_key(|e| livello(self.nome(*e)).1);
            x
        }).collect()
    }
    /// Categorie che hanno almeno un buff da scegliere; 0 = tutti.
    fn categorie(&self) -> Vec<usize> {
        std::iter::once(0).chain((1..=TIPI.len()).filter(|k| self.offerte.iter().any(|e| self.d.eff(*e).is_some_and(|e| self.del_tipo(e, *k))))).collect()
    }
    fn pulisci(&mut self) {
        self.testo.clear();
        self.scrive = false;
        self.scorri = 0;
    }
    fn mostra(&mut self, s: Sch, offerte: Vec<u32>) {
        self.sch = s;
        self.offerte = offerte;
        self.categoria = 0;
        self.pulisci();
        let i = if s == Sch::Malus { self.riga_di(self.b[self.posto + 3]) } else { 0 };
        self.scorri = i.saturating_sub(4);
        self.vai(Az::Riga(i));
    }
    fn riga_di(&self, e: u32) -> usize {
        self.scelte().iter().position(|r| r.contains(&e)).unwrap_or(0)
    }
    fn alla_reliquia(&mut self, scelto: u32) {
        self.sch = Sch::Reliquia;
        self.pulisci();
        let k = self.posti().iter().position(|(i, m)| self.b[i + if *m { 3 } else { 0 }] == scelto);
        self.vai(Az::Posto(k.unwrap_or(0)));
    }
    fn metti(&mut self, y: Buff, scelto: u32) {
        let quanti = self.d.posti(self.id);
        match self.d.sistema(self.id, &y) {
            Some((id, b)) => {
                (self.id, self.b) = (id, b);
                if self.d.posti(id) > quanti {
                    self.dice(format!("Reliquia ingrandita: ora è {}", self.d.rel(id).map_or("?", |r| &r.nome)));
                }
            }
            None => (self.id, self.b) = self.d.sistema_intanto(self.id, &y).unwrap_or((self.id, self.d.ordina(&y))),
        }
        scrivi(&format!("[reliquie] scelto {} ({scelto}): tipo {} {:?} {}", self.nome(scelto), self.id, self.b, self.perche()));
        // se ne resta uno da cambiare, il cursore va li'
        let poi = self.colpevole().map(|i| self.b[i]);
        self.alla_reliquia(poi.unwrap_or(scelto));
        if let Some(t) = self.rimedio() {
            self.dice(t);
        }
    }
    fn scegli_malus(&mut self, e: u32) {
        self.nuovo = e;
        let v = self.d.malus_possibili(self.id, &self.b, self.posto, e);
        if v.is_empty() {
            let mut y = self.b;
            (y[self.posto], y[self.posto + 3]) = (e, VUOTO);
            return self.metti(y, e);
        }
        self.mostra(Sch::Malus, v);
    }
    fn entra(&mut self, n: usize) {
        if let Some(x) = self.blocco() {
            return self.nega(x);
        }
        let Some(&(i, malus)) = self.posti().get(n) else { return };
        (self.posto, self.solo_malus) = (i, malus);
        if malus {
            if self.d.vuole_malus(self.b[i]) {
                return self.scegli_malus(self.b[i]);
            }
            let mut y = self.b;
            y[i + 3] = VUOTO;
            self.metti(y, self.b[i]);
            return self.dice("Questo buff non ha bisogno del malus: tolto");
        }
        let (v, legali) = self.d.buff_possibili(self.id, &self.b, i);
        if v.is_empty() {
            self.alla_reliquia(self.b[i]);
            return self.nega("Nessun altro buff possibile in questo posto");
        }
        self.legali = legali;
        self.mostra(Sch::Buff, v);
    }
    fn colora(&mut self, k: i32) {
        if let Some(x) = self.blocco() {
            return self.nega(x);
        }
        let profonda = self.id >= 2000000;
        if self.d.rel(self.id).is_some_and(|r| r.colore == k) {
            return;
        }
        // rimettere il colore che ha gia' va sempre bene
        if !self.nuova && self.d.rel(self.tr.id).is_none_or(|r| r.colore != k) {
            match &self.calici {
                None => return self.leggi_calici(k),
                Some(None) => return self.nega("Non riesco a leggere tutti i calici: per sicurezza il colore non si cambia"),
                Some(Some(c)) if memoria::nei_calici(c, self.tr.codice) || memoria::equipaggiate().contains(&self.tr.codice) => {
                    return self.nega("È in un calice o in un preset, anche di un altro eroe: toglila da lì, poi cambiale colore");
                }
                _ => {}
            }
        }
        let id = if quanti(&self.b) == 0 { self.d.di_partenza(k, profonda) } else { self.d.trasforma(self.id, &self.b, k, profonda) };
        match id {
            Some(id) => self.id = id,
            None if self.colpevole().is_some() => {
                let t = self.rimedio().unwrap_or_default();
                self.nega(t);
            }
            None => self.nega(format!("Con questi effetti non esiste una reliquia di colore {}", COLORI[k as usize].to_lowercase())),
        }
    }
    fn leggi_calici(&mut self, colore: i32) {
        self.dice("Guardo se è in qualche calice...");
        if let Some(c) = &mut self.cerca_calici {
            c.1 = colore;
            return;
        }
        let (di, da) = mpsc::channel();
        std::thread::spawn(move || di.send(memoria::calici()));
        self.cerca_calici = Some((da, colore));
    }
    fn crea(&mut self) {
        if self.nuova {
            return;
        }
        if self.cambiata() {
            return self.nega("Prima salva o annulla le modifiche a questa reliquia");
        }
        let profonda = self.id >= 2000000;
        let Some(id) = self.d.di_partenza(self.d.rel(self.id).map_or(0, |r| r.colore.clamp(0, 3)), profonda) else { return };
        self.lasciata = Some(std::mem::replace(&mut self.tr, Trovata::nessuna()));
        (self.id, self.b, self.nuova) = (id, [VUOTO; 6], true);
        self.alla_reliquia(VUOTO);
    }
    fn lascia(&mut self) {
        self.avvisato = false;
        if let Some(t) = self.lasciata.take() {
            self.guarda(t);
        }
    }
    fn avvia_controllo(&mut self) {
        if self.controllo.is_some() {
            return;
        }
        let (di, da) = mpsc::channel();
        std::thread::spawn(move || di.send(memoria::tutte()));
        self.controllo = Some(da);
        self.dice("Controllo tutte le reliquie...");
    }
    fn irregolari(&self) -> usize {
        self.storte.iter().filter(|t| self.d.controlla(t.id, &t.b) != 0).count()
    }
    fn controllate(&mut self, v: Vec<Trovata>) {
        self.quante = v.len();
        // le uniche e quelle senza buff non seguono queste regole
        self.storte = v.into_iter().filter(|t| self.d.modificabile(t.id, &t.b).is_ok() && !self.d.va_bene_cosi(t.id, &t.b)).collect();
        // prima quelle che rompono una regola, poi quelle solo da verificare
        let d = self.d;
        self.storte.sort_by_key(|t| (d.controlla(t.id, &t.b) == 0, t.codice));
        scrivi(&format!("[reliquie] controllate {}, non in regola {}, da verificare {}", self.quante, self.irregolari(), self.storte.len() - self.irregolari()));
        self.avviso.clear();
        self.sch = Sch::Controllo;
        self.pulisci();
        self.vai(self.inizio());
    }
    fn salva(&mut self) {
        if !self.cambiata() {
            return self.nega("Non hai cambiato niente");
        }
        if !self.perche().is_empty() {
            return self.nega(format!("Non la salvo: {}", self.perche()));
        }
        if self.nuova {
            let r = memoria::crea(self.id, &self.b);
            scrivi(&format!("[reliquie] creata tipo {} {:?}: {r:?}", self.id, self.b));
            match r {
                Ok(t) => {
                    self.lasciata = None;
                    self.guarda(t);
                    self.dice("Creata! Chiudi e riapri il menu delle reliquie per vederla");
                }
                // esiste gia': restare qui ne farebbe creare un'altra
                Err(x) if x.starts_with("creata") => {
                    self.lascia();
                    self.dice(format!("Reliquia {x}"));
                }
                Err(x) => self.nega(format!("Non creata: {x}")),
            }
            return;
        }
        let r = memoria::salva(&self.tr, self.id, &self.b, self.calici.as_ref().and_then(|c| c.as_ref()));
        scrivi(&format!("[reliquie] {:x} tipo {} -> {}, {:?} -> {:?}: {r:?}", self.tr.codice, self.tr.id, self.id, self.tr.b, self.b));
        match r {
            Ok(()) => {
                self.tr = self.tr.cambiata(self.id, self.b);
                self.dice("Salvata! Se nel menu ha ancora l'aspetto di prima, chiudilo e riaprilo");
            }
            Err(x) => self.nega(format!("Non salvata: {x}")),
        }
    }
    /// Toglie le modifiche; se non ce ne sono, rimette la reliquia com'era all'apertura.
    fn annulla(&mut self) {
        if self.nuova {
            return self.lascia();
        }
        if self.cambiata() {
            (self.id, self.b) = (self.tr.id, self.tr.b);
            self.dice("Tolte le modifiche");
        } else if (self.id, self.b) != self.prima {
            (self.id, self.b) = self.prima;
            self.dice("Rimessa com'era all'inizio");
        } else {
            return self.nega("Non hai cambiato niente");
        }
        self.alla_reliquia(VUOTO);
    }
    fn usa(&mut self, a: Az) {
        if !self.pronta() {
            return;
        }
        self.avviso.clear();
        self.avvisato = false;
        if a != Az::Cerca {
            self.scrive = false;
        }
        match a {
            Az::Posto(n) => self.entra(n),
            Az::Categoria(k) => {
                self.categoria = k;
                self.pulisci();
                if matches!(self.fuoco, Some(Az::Riga(_) | Az::Livello(..))) {
                    self.vai(Az::Riga(0));
                }
            }
            Az::Cerca if self.fonte == Fonte::Controller => self.nega("La ricerca si scrive con la tastiera"),
            Az::Cerca => self.scrive = true,
            Az::Riga(i) if self.sch == Sch::Controllo => {
                if self.cambiata() {
                    return self.nega("Prima salva o annulla le modifiche a questa reliquia");
                }
                let Some(t) = self.storte.get(i).cloned() else { return };
                self.guarda(t);
            }
            Az::Colore(k) => self.colora(k),
            Az::Profonda(si) => {
                let k = self.d.rel(self.id).map_or(0, |r| r.colore);
                let id = if quanti(&self.b) == 0 { self.d.di_partenza(k, si) } else { self.d.trasforma(self.id, &self.b, k, si) };
                match id {
                    Some(id) => self.id = id,
                    None => self.nega("Questi effetti non vanno bene per l'altro tipo di reliquia"),
                }
            }
            Az::Controlla => self.avvia_controllo(),
            Az::Crea => self.crea(),
            Az::Riga(_) | Az::Livello(..) => {
                // sulla riga si prende il livello piu' alto
                let (i, l) = if let Az::Livello(i, l) = a { (i, l) } else { (Self::numero_riga(a).unwrap(), usize::MAX) };
                let Some(e) = self.scelte().get(i).and_then(|r| r.get(l.min(r.len() - 1)).copied()) else { return };
                if self.sch == Sch::Buff {
                    self.scegli_malus(e);
                } else {
                    let mut y = self.b;
                    (y[self.posto], y[self.posto + 3]) = (self.nuovo, e);
                    self.metti(y, if self.solo_malus { e } else { self.nuovo });
                }
            }
            Az::Annulla => self.annulla(),
            Az::Salva => self.salva(),
        }
    }
    fn gira(&mut self, v: i32) {
        let c = self.categorie();
        let k = c.iter().position(|k| *k == self.categoria).unwrap_or(0) as i32;
        self.usa(Az::Categoria(c[(k + v).rem_euclid(c.len() as i32) as usize]));
    }
    fn salta(&mut self, v: i32) {
        let ultima = self.quante_righe() as i32 - 1;
        if let (Some(i), Some((_, posti, _))) = (self.fuoco.and_then(Self::numero_riga), self.finale().elenco) {
            let n = (i as i32 + v).clamp(0, ultima.max(0)) as usize;
            self.scorri = self.scorri.clamp((n + 1).saturating_sub(posti), n);
            self.vai(Az::Riga(n));
        }
    }
    // ---- disegno ----
    fn guida(&self) -> Vec<Guida> {
        let t = nomi_tasti(self.fonte, self.ps);
        if self.scrive {
            return vec![(vec!["Invio"], "Vai all'elenco"), (vec!["Esc"], "Annulla")];
        }
        let mut v = match self.sch {
            Sch::Reliquia if self.nuova => vec![(vec![t.y], "Annulla"), (vec![t.x], "Crea")],
            Sch::Reliquia if self.cambiata() => vec![(vec![t.y], "Annulla modifiche"), (vec![t.x], "Salva")],
            Sch::Reliquia if (self.id, self.b) != self.prima => vec![(vec![t.y], "Rimetti com'era")],
            Sch::Buff => vec![(vec![t.lt, t.rt], "Categoria"), (vec![t.lb, t.rb], "Salta 10")],
            Sch::Malus | Sch::Controllo => vec![(vec![t.lb, t.rb], "Salta 10")],
            _ => vec![],
        };
        if self.fonte == Fonte::Mouse {
            v.push((vec!["Tasto destro"], "Indietro"));
        }
        v
    }
    /// Testo su una o due righe della stessa misura, centrato in altezza su `y`.
    fn testo(z: &mut Tela, x: f32, y: f32, w: f32, px: f32, c: Option<&str>, t: &str) {
        let v = a_capo(t, px, w, 2);
        for (i, r) in v.iter().enumerate() {
            let y = y + (i as f32 - (v.len() - 1) as f32 / 2.0) * px * 1.2;
            match c {
                Some(c) => z.colorata(x, y, w, px, c, r),
                None => z.scritta(x, y, w, px, false, r),
            }
        }
    }
    /// La reliquia: immagine, stato e tutti gli effetti, da leggere senza aprire niente.
    fn la_reliquia(&self, z: &mut Tela) {
        let [px, py, pw, _] = RELIQUIA;
        let r = self.d.rel(self.id);
        if let Some(r) = r {
            z.icona(px + 6.0, py - 4.0, 118.0, &format!("MENU_ItemIcon_{:05}", r.icona));
        }
        let x = px + 146.0;
        z.scritta(x, py + 24.0, pw - 150.0, 29.0, false, r.map_or("?", |r| &r.nome));
        let perche = self.perche();
        let (c, t, sotto) = match self.blocco() {
            Some(x) => (ROSSO, "Non modificabile", x.to_string()),
            None if perche == motivo(99) => (ORO, "Da verificare", if self.colpevole().is_some() { "cambia l'effetto segnato qui sotto".into() } else { perche.to_string() }),
            None if !perche.is_empty() => (ROSSO, "Non in regola", perche.to_string()),
            None if self.nuova => (VERDE, "In regola", "pronta da creare".into()),
            None if !self.cambiata() => (VERDE, "In regola", "buff, malus e ordine a posto".into()),
            None if self.d.posti(self.id) > self.d.posti(self.tr.id) => (VERDE, "In regola", "diventa una reliquia più grande".into()),
            None => (VERDE, "In regola", "si salva da sola quando chiudi".into()),
        };
        let l = largo(t, 24.0) + 66.0;
        z.cornice(P::Casella, [x, py + 54.0, l, 46.0]);
        z.rombo(x + 25.0, py + 81.0, 20.0, c);
        z.colorata(x + 46.0, py + 77.0, 300.0, 24.0, c, t);
        z.scritta(x + l + 20.0, py + 77.0, pw - 170.0 - l, 19.0, false, &sotto);
        let (posti, colpevole) = (self.posti(), self.colpevole());
        for i in 0..3 {
            let q = [px, py + 124.0 + 184.0 * i as f32, pw, 174.0];
            z.cornice(P::Casella, q);
            let scelto = matches!(self.sch, Sch::Buff | Sch::Malus) && self.posto == i;
            if scelto {
                z.cornice(P::Cursore, q);
            }
            let sopra = [q[0], q[1], q[2], 112.0];
            let sotto = [q[0], q[1] + 113.0, q[2], 60.0];
            if let Some(n) = posti.iter().position(|p| *p == (i, false)) {
                z.zone.push((sopra, Az::Posto(n)));
            }
            let (e, m) = (self.b[i], self.b[i + 3]);
            let Some(x) = self.d.pieno(e) else {
                let libero = posti.contains(&(i, false));
                Self::testo(z, q[0] + 28.0, q[1] + 56.0, pw - 60.0, 23.0, if libero { Some(VERDE) } else { Some("#6f6a6e") }, if libero { "+  Aggiungi un buff" } else { "Posto libero" });
                continue;
            };
            z.icona(q[0] + 20.0, q[1] + 18.0, 74.0, &icona_di(x));
            let gia = self.nuova || self.tr.b[..3].contains(&e);
            Self::testo(z, q[0] + 114.0, q[1] + 38.0, pw - 140.0, 23.0, if gia { None } else { Some(ORO) }, &x.nome);
            let contro = (0..3).any(|k| k != i && self.d.pieno(self.b[k]).is_some_and(|a| self.d.scontro(x, a)));
            let segnato = colpevole == Some(i);
            let c = if contro || segnato { ROSSO } else { colore_somma(x) };
            z.rombo(q[0] + 121.0, q[1] + 91.5, 11.0, c);
            z.colorata(q[0] + 137.0, q[1] + 89.0, pw - 170.0, 17.0, c, &if segnato { "Da cambiare per primo: il gioco oggi non lo estrae".to_string() } else if contro { "Non si somma con un altro buff di questa reliquia".to_string() } else { format!("Con altre reliquie: {}", somma(x).to_lowercase().replace(':', ",")) });
            z.linea(P::Tenue, q[0] + 20.0, q[1] + 111.0, pw - 40.0);
            let y = sotto[1] + 29.0;
            if let Some(m) = self.d.pieno(m) {
                z.icona(q[0] + 38.0, sotto[1] + 9.0, 40.0, &icona_di(m));
                z.colorata(q[0] + 114.0, y, pw - 140.0, 20.0, ROSSO, &format!("Malus: {}", m.nome));
                if let Some(n) = posti.iter().position(|p| *p == (i, true)) {
                    z.zone.push((sotto, Az::Posto(n)));
                }
            } else if x.malus {
                z.colorata(q[0] + 114.0, y, pw - 140.0, 20.0, ROSSO, "Manca il malus: scegli di nuovo il buff");
            } else {
                z.scritta(q[0] + 114.0, y, pw - 140.0, 18.0, true, "Nessun malus");
            }
        }
    }
    fn testa(z: &mut Tela, t: &str, destra: &str) {
        let [px, py, pw, _] = COMANDI;
        z.scritta(px + 20.0, py + 29.0, pw - 150.0, 24.0, false, t);
        if !destra.is_empty() {
            z.scritta(px + pw - 24.0 - largo(destra, 18.0), py + 29.0, 120.0, 18.0, true, destra);
        }
        z.linea(P::Linea, px + 14.0, py + 54.0, pw - 28.0);
    }
    fn comandi(&self, z: &mut Tela) -> Option<Elenco> {
        match self.sch {
            Sch::Reliquia => {
                self.aspetto(z);
                None
            }
            Sch::Controllo => Some(self.esito(z)),
            _ => Some(self.effetti(z)),
        }
    }
    /// Colore, tipo e confronto con quella di adesso.
    fn aspetto(&self, z: &mut Tela) {
        let [px, py, pw, _] = COMANDI;
        let (x, w) = (px + 20.0, pw - 40.0);
        Self::testa(z, if self.nuova { "Nuova reliquia" } else { "Aspetto" }, &format!("ID {}", self.id));
        let Some(r) = self.d.rel(self.id) else { return };
        z.scritta(x, py + 82.0, w, 19.0, false, "Colore");
        let l = (w - 36.0) / 4.0;
        for k in 0..4 {
            let q = [x + (l + 12.0) * k as f32, py + 102.0, l, 128.0];
            z.cornice(P::Casella, q);
            if r.colore == k {
                z.cornice(P::Cursore, q);
            }
            let (id, n) = (self.d.di_partenza(k, self.id >= 2000000), quanti(&self.b));
            let id = if n == 0 { id } else { self.d.trasforma(self.id, &self.b, k, self.id >= 2000000) };
            let va = r.colore == k || id.is_some();
            // il disegno si vede sempre; se con questi effetti non si puo', lo dice la scritta e il clic spiega perche'
            let id = if r.colore == k { Some(self.id) } else { id.or_else(|| self.d.d_esempio(k, self.id >= 2000000, n)) };
            if let Some(i) = id.and_then(|i| self.d.rel(i)).map(|r| r.icona) {
                z.icona(q[0] + l / 2.0 - 41.0, q[1] + 8.0, 82.0, &format!("MENU_ItemIcon_{i:05}"));
            }
            z.centro([q[0], q[1] + 92.0, l, 32.0], 18.0, if va { COLORI[k as usize] } else { "Non ora" });
            z.zone.push((q, Az::Colore(k)));
        }
        let mut y = py + 256.0;
        if self.nuova {
            z.scritta(x, y, w, 19.0, false, "Tipo");
            for (i, (t, si)) in [("Normale", false), ("Profonda", true)].into_iter().enumerate() {
                z.tastino([x + 192.0 * i as f32, y + 20.0, 180.0, 40.0], t, si == (self.id >= 2000000), Az::Profonda(si));
            }
            y += 96.0;
            for t in ["Scegli colore e tipo, poi aggiungi fino a tre buff.", "La reliquia cresce da sola con i buff che metti.", "Quella che stavi guardando non viene toccata."] {
                z.scritta(x, y + 10.0, w, 18.0, true, t);
                y += 30.0;
            }
            return;
        }
        if !self.cambiata() {
            z.scritta(x, y, w, 19.0, false, "Effetti");
            z.linea(P::Tenue, x, y + 18.0, w);
            for t in ["Premi un effetto a destra per cambiarlo.", "Compaiono solo buff e malus permessi insieme agli altri.", "Le modifiche si salvano da sole quando chiudi."] {
                z.scritta(x, y + 42.0, w, 18.0, true, t);
                y += 30.0;
            }
            return;
        }
        z.scritta(x, y, w, 19.0, false, "Com'era prima");
        z.linea(P::Tenue, x, y + 18.0, w);
        y += 26.0;
        for (i, malus) in righe(&self.tr.b, false) {
            let da = if malus { 30.0 } else { 0.0 };
            if let Some(e) = self.d.pieno(self.tr.b[i + if malus { 3 } else { 0 }]) {
                z.icona(x + da, y + 6.0, 36.0, &icona_di(e));
                z.nome_lungo([x + da + 50.0, y, w - da - 54.0, 48.0], 18.0, malus.then_some(ROSSO), &e.nome);
            }
            y += 54.0;
        }
    }
    /// Risultato del controllo: quante sono a posto e quali no.
    fn esito(&self, z: &mut Tela) -> Elenco {
        let [px, py, pw, ph] = COMANDI;
        let (x, w) = (px + 20.0, pw - 40.0);
        Self::testa(z, "Controllo delle reliquie", &format!("{}", self.quante));
        let no = self.irregolari();
        let (c, t) = match (no, self.storte.len() - no) {
            _ if self.quante == 0 => (ROSSO, "Nessuna reliquia trovata".to_string()),
            (0, 0) => (VERDE, "Tutte in regola".to_string()),
            (0, n) => (ORO, format!("Nessuna irregolare, {n} da verificare")),
            (n, 0) => (ROSSO, format!("{n} non in regola")),
            (n, k) => (ROSSO, format!("{n} non in regola, {k} da verificare")),
        };
        z.rombo(x + 12.0, py + 90.5, 18.0, c);
        z.colorata(x + 32.0, py + 87.0, w - 40.0, 22.0, c, &t);
        let voci: Vec<_> = self.storte.iter().map(|t| Voce {
            icona: self.d.rel(t.id).map_or(String::new(), |r| format!("MENU_ItemIcon_{:05}", r.icona)),
            testo: self.d.rel(t.id).map_or("?".into(), |r| r.nome.clone()),
            nota: match self.d.controlla(t.id, &t.b) { 0 => (motivo(99), ORO), c => (motivo(c), ROSSO) },
            destra: 0.0,
            scelta: t.codice == self.tr.codice,
            spenta: false,
        }).collect();
        if voci.is_empty() {
            return ([x, py + 120.0, w, RIGA_ALTA], 1, None);
        }
        z.elenco([x, py + 120.0, w, ph - 136.0], &voci, self.scorri, Az::Riga)
    }
    /// Tipi a caselle ed elenco, coi livelli accanto al nome.
    fn effetti(&self, z: &mut Tela) -> Elenco {
        let [px, py, pw, ph] = COMANDI;
        let (x, w, mut y) = (px + 20.0, pw - 40.0, py + 66.0);
        let (v, malus) = (self.scelte(), self.sch == Sch::Malus);
        Self::testa(z, if malus { "Scegli il malus" } else { "Scegli il buff" }, &v.len().to_string());
        if malus {
            Self::testo(z, x, y + 22.0, w, 18.0, None, &format!("Per: {}", self.nome(self.nuovo)));
            y += 52.0;
        } else {
            let ci_sono = self.categorie();
            let l = (w - 7.0 * 6.0) / 8.0;
            // "Tutti" e i tipi che hanno qualcosa, su due file da otto
            for (n, k) in ci_sono.into_iter().enumerate() {
                let q = [x + (l + 6.0) * (n % 8) as f32, y + 74.0 * (n / 8) as f32, l, 68.0];
                z.cornice(P::Casella, q);
                if k == self.categoria && self.testo.trim().is_empty() {
                    z.cornice(P::Cursore, q);
                }
                if k == 0 {
                    z.centro(q, 18.0, "Tutti");
                } else {
                    z.icona(q[0] + l / 2.0 - 19.0, q[1] + 5.0, 38.0, &format!("MENU_StatusIcon_{:05}", TIPI[k - 1].1));
                    z.centro([q[0] - 4.0, q[1] + 45.0, l + 8.0, 20.0], 15.0, TIPI[k - 1].0);
                }
                z.zone.push((q, Az::Categoria(k)));
            }
            y += 154.0;
        }
        z.barra_cerca([x, y, w, 34.0], self.scrive, &self.testo, if malus { "un malus" } else { "un buff" }, Az::Cerca);
        y += 42.0;
        if !self.legali && !malus {
            let t = match self.colpevole() {
                Some(i) if i != self.posto => format!("Non basterà: cambia prima «{}»", livello(self.nome(self.b[i])).0),
                _ => "La reliquia è già fuori regola: sistema un buff alla volta".into(),
            };
            z.colorata(x, y + 10.0, w, 16.0, ORO, &t);
            y += 26.0;
        }
        let voci: Vec<_> = v.iter().map(|r| {
            let e = self.d.eff(*r.last().unwrap()).unwrap();
            let uno = r.len() == 1;
            Voce {
                icona: icona_di(e),
                testo: if uno { e.nome.clone() } else { livello(&e.nome).0.to_string() },
                nota: match (malus, e.malus, e.nuovo) {
                    (false, true, _) => ("con malus", ROSSO),
                    (false, _, true) => ("Daybreak", ORO),
                    _ => ("", ORO),
                },
                destra: if uno { 0.0 } else { r.len() as f32 * LARGA + 4.0 },
                scelta: r.iter().any(|e| if malus { self.b[self.posto + 3] == *e } else { self.b[..3].contains(e) }),
                spenta: false,
            }
        }).collect();
        let fondo = py + ph - if malus { 10.0 } else { 36.0 };
        let el = z.elenco([x, y, w, fondo - y], &voci, self.scorri, Az::Riga);
        let da = self.scorri.min(v.len().saturating_sub(el.1));
        let fine = x + w - if v.len() > el.1 { 16.0 } else { 0.0 };
        for (i, r) in v.iter().enumerate().skip(da).take(el.1).filter(|r| r.1.len() > 1) {
            for (k, e) in r.iter().enumerate() {
                let q = [fine - LARGA * (r.len() - k) as f32, y + RIGA_ALTA * (i - da) as f32 + 3.0, LARGA - 5.0, 31.0];
                z.tastino(q, &format!("+{}", livello(self.nome(*e)).1), self.b.contains(e), Az::Livello(i, k));
            }
        }
        if let (false, Some(Az::Riga(i) | Az::Livello(i, _))) = (malus, self.fuoco) {
            if let Some(e) = v.get(i).and_then(|r| self.d.eff(*r.last().unwrap())) {
                z.rombo(x + 6.0, py + ph - 16.5, 11.0, colore_somma(e));
                z.colorata(x + 22.0, py + ph - 19.0, w, 17.0, colore_somma(e), &format!("Con altre reliquie: {}", somma(e).to_lowercase().replace(':', ",")));
            }
        }
        el
    }
    /// In fondo: l'ultima cosa successa, o cosa succedera' chiudendo.
    fn in_fondo(&self) -> (String, bool) {
        if !self.avviso.is_empty() {
            return (self.avviso.clone(), false);
        }
        let mut eroi: Vec<&str> = self.b[..3].iter().filter_map(|e| eroe(self.nome(*e))).collect();
        eroi.dedup();
        if self.cambiata() {
            if self.nuova {
                return ("Premi Crea per aggiungerla alle tue reliquie".into(), false);
            }
            return if self.perche().is_empty() { ("Chiudendo si salva da sola".into(), false) } else { (format!("Così non si può salvare: {}", self.perche()), false) };
        }
        if eroi.len() > 1 {
            return (format!("Buff di eroi diversi ({}): ognuno serve solo al suo", eroi.join(", ")), true);
        }
        ("Nessuna modifica".into(), true)
    }
}
impl Schermo for Stato {
    type Az = Az;
    const NOME: &'static str = "reliquie";
    fn mani(&mut self) -> Mani<'_, Az> {
        Mani { fonte: &mut self.fonte, fuoco: &mut self.fuoco, ps: &mut self.ps, presa: &mut self.presa, scrive: &mut self.scrive, testo: &mut self.testo, scorri: &mut self.scorri }
    }
    fn vista(&self) -> Vista {
        let mut z = Tela::nuova();
        let k = morbido(self.nata);
        let [x, y, w, h]: Riquadro = std::array::from_fn(|i| misto(NASCE[i], FINESTRA[i], k));
        z.q.scala("Velo", x + 3.0, y + 3.0, (w - 6.0) / 100.0, (h - 6.0) / 100.0);
        z.cornice(P::Pannello, [x, y, w, h]);
        let mut elenco = None;
        if self.nata >= 1.0 {
            z.scritta(x + 24.0, y + 40.0, 700.0, 30.0, false, "Modifica reliquie");
            z.linea(P::Linea, x + 24.0, y + 70.0, w - 48.0);
            match &self.fase {
                Fase::Pronta => {
                    z.cornice(P::Pannello, COMANDI);
                    self.la_reliquia(&mut z);
                    elenco = self.comandi(&mut z);
                    for (r, (t, a)) in SOPRA.into_iter().zip([("Valid check", Az::Controlla), ("Crea da zero", Az::Crea)]) {
                        z.cornice(P::Bottone, r);
                        if self.sch == Sch::Controllo && a == Az::Controlla || self.nuova && a == Az::Crea {
                            z.cornice(P::Cursore, r);
                        }
                        z.centro(r, 20.0, t);
                        z.zone.push((r, a));
                    }
                    let (t, grigio) = self.in_fondo();
                    z.scritta(x + 24.0, 896.0, 1200.0, 20.0, grigio, &t);
                    if self.blocco().is_none() {
                        for (n, (t, a, acceso)) in [(if self.nuova { "Crea" } else { "Salva" }, Az::Salva, self.cambiata() && self.perche().is_empty()), ("Annulla", Az::Annulla, false)].into_iter().enumerate() {
                            let r = [x + w - 24.0 - 180.0 - 194.0 * n as f32, 896.0, 180.0, 46.0];
                            z.cornice(P::Bottone, r);
                            if acceso {
                                z.cornice(P::Cursore, r);
                            }
                            z.centro(r, 20.0, t);
                            z.zone.push((r, a));
                        }
                    }
                }
                Fase::Cerco(_) => z.centro([x, y + 380.0, w, 60.0], 22.0, "Cerco la reliquia..."),
                Fase::Errore(e) => {
                    z.centro([x, y + 360.0, w, 40.0], 22.0, &format!("Non posso modificarla: {e}"));
                    z.centro([x, y + 402.0, w, 40.0], 18.0, "Mettiti su una reliquia, poi riapri questa finestra. Se non basta, chiudi e riapri il menu");
                }
            }
            z.guida(&self.guida());
        }
        let coi_tasti = self.coi_tasti();
        z.finita(self.fuoco, coi_tasti, elenco)
    }
    fn finale(&self) -> Vista {
        self.vista()
    }
    fn passa(&mut self, dt: f32) -> bool {
        let prima = self.nata;
        self.nata = (self.nata + dt / APERTURA).min(1.0);
        prima != self.nata
    }
    fn nata(&self) -> bool {
        self.nata >= 1.0
    }
    fn sempre(&mut self) -> bool {
        if let Some((v, k)) = self.cerca_calici.as_ref().map(|c| (c.0.try_recv(), c.1)) {
            if !matches!(v, Err(mpsc::TryRecvError::Empty)) {
                self.cerca_calici = None;
                self.calici = Some(v.unwrap_or_default());
                self.avviso.clear();
                // se nel frattempo si e' passati ad altro, il colore si sceglie di nuovo
                if self.sch == Sch::Reliquia && !self.nuova {
                    self.colora(k);
                }
                return true;
            }
        }
        // il risultato aspetta che si finisca di scegliere: non deve portare via da un elenco
        let libero = !self.scrive && matches!(self.sch, Sch::Reliquia | Sch::Controllo);
        if let Some(v) = self.controllo.as_ref().filter(|_| libero).map(|c| c.try_recv()) {
            match v {
                Err(mpsc::TryRecvError::Empty) => {}
                v => {
                    self.controllo = None;
                    self.controllate(v.unwrap_or_default());
                    return true;
                }
            }
        }
        let r = match &self.fase {
            Fase::Cerco(c) => match c.try_recv() {
                Ok(r) => r,
                Err(mpsc::TryRecvError::Empty) => return false,
                Err(_) => Err("ricerca interrotta".into()),
            },
            _ => return false,
        };
        self.arrivata(r);
        true
    }
    fn premi(&mut self, t: u32) {
        if t & fuoco::B != 0 {
            return self.indietro();
        }
        if !self.pronta() {
            return;
        }
        for v in [fuoco::SU, fuoco::GIU, fuoco::SINISTRA, fuoco::DESTRA] {
            if t & v != 0 {
                return self.muovi(v);
            }
        }
        let elenco = self.sch != Sch::Reliquia;
        match t {
            t if t & fuoco::A != 0 => {
                let a = self.fuoco.unwrap_or(self.inizio());
                self.usa(a);
            }
            t if t & X != 0 && !elenco => self.usa(Az::Salva),
            t if t & fuoco::Y != 0 && !elenco => self.usa(Az::Annulla),
            t if t & (LT | RT) != 0 && self.sch == Sch::Buff => self.gira(if t & RT != 0 { 1 } else { -1 }),
            t if t & (fuoco::LB | RB) != 0 && elenco => self.salta(if t & RB != 0 { 10 } else { -10 }),
            _ => {}
        }
    }
    fn clicca(&mut self, a: Az) {
        self.usa(a);
    }
    fn indietro(&mut self) {
        if self.scrive {
            self.scrive = false;
            self.testo.clear();
            self.scorri = 0;
        } else if self.sch == Sch::Malus && !self.solo_malus {
            let (v, legali) = self.d.buff_possibili(self.id, &self.b, self.posto);
            self.legali = legali;
            self.mostra(Sch::Buff, v);
            let i = self.riga_di(self.nuovo);
            self.scorri = i.saturating_sub(4);
            self.vai(Az::Riga(i));
        } else if self.sch == Sch::Controllo {
            self.alla_reliquia(self.b[0]);
        } else if self.sch != Sch::Reliquia {
            self.alla_reliquia(self.b[self.posto + if self.solo_malus { 3 } else { 0 }]);
        } else if self.nuova && quanti(&self.b) > 0 && !self.avvisato {
            self.avvisato = true;
            self.dice("Non l'hai ancora creata: premi Crea, oppure ancora indietro per buttarla");
        } else if self.nuova {
            self.lascia();
        } else if !self.fuori() {
            self.avvisato = true;
            let t = self.colpevole().map_or(self.perche().into(), |i| format!("manca da cambiare «{}»", self.nome(self.b[i])));
            self.dice(format!("Non si può salvare: {t}. Ancora indietro per uscire senza salvare"));
        }
    }
    fn fuori(&self) -> bool {
        !self.pronta() || !self.nuova && !self.scrive && self.sch == Sch::Reliquia && (!self.cambiata() || self.avvisato || self.perche().is_empty())
    }
    fn chiude(&mut self) {
        if self.pronta() && !self.nuova && self.cambiata() && self.perche().is_empty() {
            self.salva();
        }
    }
    fn quante_righe(&self) -> usize {
        match self.sch {
            Sch::Reliquia => 0,
            Sch::Controllo => self.storte.len(),
            _ => self.scelte().len(),
        }
    }
    fn riga(i: usize) -> Az {
        Az::Riga(i)
    }
    fn numero_riga(a: Az) -> Option<usize> {
        if let Az::Riga(i) | Az::Livello(i, _) = a { Some(i) } else { None }
    }
    fn casella_cerca() -> Az {
        Az::Cerca
    }
    fn inizio(&self) -> Az {
        // la prima riga che si vede: col mouse l'elenco puo' essere stato fatto scorrere
        match self.quante_righe() {
            0 => Az::Posto(0),
            n => Az::Riga(self.scorri.min(n - 1)),
        }
    }
}
static APERTA: Mutex<Option<Aperta<Stato>>> = Mutex::new(None);

/// `d`: il menu delle reliquie. Falso se i dati non si leggono: allora si usa il pannello di prima.
pub unsafe fn apri(d: usize) -> bool {
    let Some(tutti) = reliquie::dati() else {
        scrivi("[reliquie] dati non leggibili: uso il pannello di prima");
        return false;
    };
    let (di, da) = mpsc::channel();
    // da che parte sta il cursore si legge subito, prima che cambi qualcosa
    let dove = memoria::dove(d);
    scrivi(&format!("[reliquie] cursore: {dove:x?}"));
    std::thread::spawn(move || {
        let _ = di.send(dove.and_then(|x| memoria::cerca(d, x)));
    });
    finestra::apri(&APERTA, d, Stato::nuovo(tutti, Fase::Cerco(da)), &FOTOGRAMMA);
    true
}
/// Da chiamare a ogni fotogramma del menu: se la finestra si e' chiusa in un altro modo, si salva adesso.
pub fn se_chiusa() {
    if !finestra::viva() {
        if let Some(mut a) = APERTA.lock().unwrap().take() {
            if !a.congedata {
                a.s.chiude();
            }
        }
    }
}
azione!(FOTOGRAMMA, fotogramma, (_i: *mut c_void, _dt: *const f32, dialogo: usize) -> (), {
    giro_di(&APERTA, dialogo);
});

#[cfg(test)]
mod prove {
    use super::*;
    use crate::{misure::ARENA_PEZZI, reliquie::prove::finte};
    use std::collections::HashSet;
    fn dati_veri() -> &'static Dati {
        reliquie::dati().unwrap()
    }
    fn con(r: u32, b: Buff) -> Stato {
        let mut s = Stato::nuovo(reliquie::dati().unwrap(), Fase::Pronta);
        s.nata = 1.0;
        s.fonte = Fonte::Tastiera;
        s.calici = Some(Some(HashSet::new()));
        s.arrivata(Ok(Trovata::finta(r, b)));
        s
    }
    fn buone() -> Vec<(u32, Buff)> {
        let d = reliquie::dati().unwrap();
        finte().into_iter().filter(|(r, b)| d.modificabile(*r, b).is_ok()).collect()
    }
    fn controlla(s: &Stato) {
        let v = s.vista();
        assert_eq!(v.mancati, 0, "{:?}", s.sch);
        let nomi: HashSet<&str> = v.quadro.0.iter().map(|e| e.nome.as_str()).collect();
        assert_eq!((nomi.len(), nomi.len()), (v.quadro.0.len(), ARENA_PEZZI.iter().map(|p| p.1).sum::<usize>() + 3));
        for (i, (r, a)) in v.zone.iter().enumerate() {
            assert!(r[0] >= 50.0 && r[1] >= 50.0 && r[0] + r[2] <= 1870.0 && r[1] + r[3] <= 980.0, "{a:?} fuori {r:?}");
            for (q, b) in &v.zone[i + 1..] {
                assert!(!(r[0] + 0.5 < q[0] + q[2] && q[0] + 0.5 < r[0] + r[2] && r[1] + 0.5 < q[1] + q[3] && q[1] + 0.5 < r[1] + r[3]), "{a:?} sopra {b:?}");
            }
        }
    }
    /// Tutte le reliquie finte: ogni riga si apre, si sceglie, si torna indietro, e ci sta sempre tutto.
    #[test]
    fn giro_su_tutte() {
        let (mut malus, mut fatte) = (0, 0);
        for (n, (r, b)) in buone().into_iter().enumerate().step_by(3) {
            let mut s = con(r, b);
            controlla(&s);
            let quante = s.posti().len();
            s.usa(Az::Posto(n % quante));
            controlla(&s);
            if s.sch == Sch::Buff {
                let i = n * 7 % s.scelte().len();
                s.usa(Az::Riga(i));
                controlla(&s);
            }
            if s.sch == Sch::Malus {
                malus += 1;
                s.usa(Az::Riga(0));
            }
            controlla(&s);
            assert_eq!(s.sch, Sch::Reliquia);
            if s.cambiata() && s.perche().is_empty() {
                fatte += 1;
                assert!(s.fuori());
            }
            s.usa(Az::Annulla);
            assert!(!s.cambiata() && s.fuori());
        }
        assert!(malus > 5 && fatte > 50, "{malus} {fatte}");
    }
    /// Da una reliquia piccola, aggiungendo buff, si arriva da soli a quella grande: stesso colore, tipo e disegno.
    #[test]
    fn da_piccola_a_grande() {
        let d = dati_veri();
        let mut colori = HashSet::new();
        // le piccole del campione, e quelle che si ottengono lasciando solo uno o due buff alle grandi
        let mut piccole: Vec<(u32, Buff)> = buone().into_iter().filter(|(r, b)| quanti(b) < 3 && d.va_bene(*r, b)).collect();
        for (r, b) in buone().into_iter().filter(|(_, b)| quanti(b) == 3) {
            for resta in [1, 2] {
                let mut y = b;
                for i in resta..3 {
                    (y[i], y[i + 3]) = (VUOTO, VUOTO);
                }
                piccole.extend(d.sistema(r, &y).filter(|x| d.posti(x.0) == resta));
            }
        }
        for (r, b) in piccole.into_iter().step_by(3) {
            let mut s = con(r, b);
            while quanti(&s.b) < 3 {
                let (n, id) = (quanti(&s.b), s.id);
                let ultima = s.posti().len() - 1;
                assert_eq!(s.posti()[ultima].0, n, "manca la riga per aggiungere");
                s.usa(Az::Posto(ultima));
                assert!(s.legali && s.sch == Sch::Buff, "{r}: nessun buff da aggiungere");
                let k = s.scelte().iter().position(|e| !d.vuole_malus(*e.last().unwrap())).unwrap_or(0);
                s.usa(Az::Riga(k));
                if s.sch == Sch::Malus {
                    s.usa(Az::Riga(0));
                }
                assert_eq!((quanti(&s.b), s.perche()), (n + 1, ""), "{r}");
                assert!(d.posti(s.id) == n + 1 && (d.posti(id) == n + 1 || s.id != id), "{r}: non e' cresciuta");
                let (a, z) = (d.rel(r).unwrap(), d.rel(s.id).unwrap());
                assert_eq!((a.colore, r >= 2000000), (z.colore, s.id >= 2000000));
            }
            colori.insert((d.rel(r).unwrap().colore, r >= 2000000));
            assert!(s.fuori());
        }
        println!("ingrandite: {colori:?}");
        assert_eq!(colori.len(), 8, "{colori:?}");
    }
    #[test]
    fn indietro_e_uscita() {
        let (r, b) = buone()[0];
        let mut s = con(r, b);
        s.premi(fuoco::A);
        assert_eq!(s.sch, Sch::Buff);
        assert!(!s.fuori());
        s.usa(Az::Cerca);
        s.digita('a');
        s.indietro();
        assert!(!s.scrive && s.testo.is_empty() && s.sch == Sch::Buff);
        s.indietro();
        assert!(s.sch == Sch::Reliquia && s.fuori());
        // fuori regola: il primo indietro avvisa, il secondo esce, e non si salva
        s.b[1] = s.b[0];
        assert!(!s.fuori());
        s.indietro();
        assert!(s.fuori() && s.avviso.contains("senza salvare"));
        s.chiude();
        assert!(s.cambiata());
    }
    #[test]
    fn si_arriva_dappertutto() {
        let (r, b) = buone()[0];
        for apri in [false, true] {
            let mut s = con(r, b);
            if apri {
                s.usa(Az::Posto(0));
            }
            let tutte: Vec<Az> = s.vista().zone.iter().map(|z| z.1).collect();
            let (mut viste, mut coda) = (vec![], vec![s.inizio()]);
            while let Some(a) = coda.pop() {
                if viste.contains(&a) || !tutte.contains(&a) {
                    continue;
                }
                viste.push(a);
                for v in [fuoco::SU, fuoco::GIU, fuoco::SINISTRA, fuoco::DESTRA] {
                    (s.fuoco, s.scorri) = (Some(a), 0);
                    s.muovi(v);
                    coda.push(s.fuoco.unwrap());
                }
            }
            assert!(tutte.iter().all(|a| viste.contains(a)), "mancano {:?}", tutte.iter().filter(|a| !viste.contains(a)).collect::<Vec<_>>());
        }
    }
    /// Lo stesso nelle altre schermate: malus, controllo di tutte e creazione da zero.
    #[test]
    fn si_arriva_dappertutto_altrove() {
        let raggiunge = |s: &mut Stato, dove: &str| {
            let tutte: Vec<Az> = s.vista().zone.iter().map(|z| z.1).collect();
            assert!(!tutte.is_empty(), "{dove}");
            let (mut viste, mut coda, scorri) = (vec![], vec![s.inizio()], s.scorri);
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
        };
        let mut malus = 0;
        for fonte in [Fonte::Tastiera, Fonte::Controller] {
            for (r, b) in buone().into_iter().step_by(40) {
                let mut s = con(r, b);
                s.fonte = fonte;
                raggiunge(&mut s, "reliquia");
                for p in 0..s.posti().len() {
                    let mut s = con(r, b);
                    s.fonte = fonte;
                    s.usa(Az::Posto(p));
                    raggiunge(&mut s, "buff");
                    if let Some(k) = s.scelte().iter().position(|e| s.d.vuole_malus(*e.last().unwrap())) {
                        s.usa(Az::Riga(k));
                    }
                    if s.sch == Sch::Malus {
                        malus += 1;
                        raggiunge(&mut s, "malus");
                    }
                }
            }
            let (r, b) = buone()[0];
            let mut s = con(r, b);
            s.fonte = fonte;
            s.usa(Az::Crea);
            raggiunge(&mut s, "creazione");
            let mut s = con(r, b);
            s.fonte = fonte;
            s.controllate((0..30).map(|_| Trovata::finta(r, [b[0], b[0], b[0], VUOTO, VUOTO, VUOTO])).collect());
            raggiunge(&mut s, "controllo");
        }
        assert!(malus > 0);
    }
    /// Cambiare colore: stessi effetti, stesso tipo, sempre in regola; e si torna indietro.
    #[test]
    fn cambia_colore() {
        let d = dati_veri();
        let (mut fatte, mut negate) = (0, 0);
        for (r, b) in buone().into_iter().filter(|(r, b)| d.va_bene_cosi(*r, b)).step_by(2) {
            let mio = d.rel(r).unwrap().colore;
            for k in 0..4 {
                let mut s = con(r, b);
                s.usa(Az::Colore(k));
                controlla(&s);
                let ora = d.rel(s.id).unwrap().colore;
                assert_eq!((s.b, s.perche(), s.id >= 2000000), (b, "", r >= 2000000));
                if ora == k { fatte += 1 } else {
                    negate += 1;
                    assert!(ora == mio && !s.avviso.is_empty());
                }
            }
        }
        println!("colori: {fatte} cambiati, {negate} impossibili");
        assert!(fatte > 200);
    }
    /// Da zero, per ogni colore e tipo: si aggiungono tre buff e resta sempre una reliquia vera.
    #[test]
    fn da_zero() {
        let d = dati_veri();
        let (r, b) = buone()[0];
        for profonda in [false, true] {
            for k in 0..4 {
                let mut s = con(r, b);
                s.usa(Az::Crea);
                s.usa(Az::Profonda(profonda));
                s.usa(Az::Colore(k));
                controlla(&s);
                assert!(!s.fuori() && !s.cambiata() && s.perche() == "scegli almeno un buff");
                for n in 0..3 {
                    s.usa(Az::Posto(s.posti().iter().position(|p| *p == (n, false)).unwrap()));
                    controlla(&s);
                    s.usa(Az::Riga(n * 11 % s.scelte().len()));
                    if s.sch == Sch::Malus {
                        s.usa(Az::Riga(0));
                    }
                    controlla(&s);
                    let x = d.rel(s.id).unwrap();
                    assert_eq!((quanti(&s.b), s.perche(), x.colore, s.id >= 2000000), (n + 1, "", k, profonda));
                }
                // premendo Crea diventa una reliquia come le altre, e non se ne crea un'altra
                let mut c = con(r, b);
                c.usa(Az::Crea);
                (c.id, c.b) = (s.id, s.b);
                c.usa(Az::Salva);
                controlla(&c);
                assert!(!c.nuova && !c.cambiata() && c.lasciata.is_none() && (c.tr.id, c.tr.b) == (s.id, s.b) && c.avviso.starts_with("Creata"));
                c.usa(Az::Salva);
                assert!(c.avviso.starts_with("Non hai"));
                // uscendo si torna a quella di prima, senza toccarla
                s.chiude();
                s.indietro();
                assert!(s.nuova && s.avviso.contains("ancora indietro"), "la bozza non si butta senza avviso");
                s.indietro();
                assert!(!s.nuova && (s.id, s.b) == (r, b) && s.fuori());
            }
        }
    }
    #[test]
    fn controllo_e_livelli() {
        assert_eq!((livello("Aumento attacco fisico +2"), livello("PV +10%"), livello("Vigore")), (("Aumento attacco fisico", 2), ("PV +10%", 0), ("Vigore", 0)));
        let (r, b) = buone().into_iter().find(|(r, b)| dati_veri().va_bene_cosi(*r, b) && quanti(b) == 3).unwrap();
        let mut s = con(r, b);
        let mut brutta = b;
        brutta.swap(0, 2);
        s.controllate(vec![Trovata::finta(r, b), Trovata::finta(r, brutta)]);
        controlla(&s);
        assert_eq!((s.quante, s.storte.len(), s.irregolari()), (2, 1, 1));
        // vere: rispettano le regole, ma un effetto oggi non si estrae. Vanno dopo, in giallo
        let v = u32::MAX;
        let vecchia = Trovata::finta(2003122, [7044500, 7260000, 7001602, v, v, v]);
        let mut o = con(r, b);
        o.controllate(vec![vecchia.clone(), Trovata::finta(r, brutta)]);
        assert_eq!((o.storte.len(), o.irregolari(), o.storte[1].id), (2, 1, 2003122));
        o.usa(Az::Riga(1));
        controlla(&o);
        assert_eq!((o.b, o.perche()), (vecchia.b, motivo(99)));
        s.usa(Az::Riga(0));
        assert!(s.sch == Sch::Reliquia && s.b == brutta && !s.perche().is_empty());
        // ogni livello mette proprio il suo buff
        let (r, b) = buone().into_iter().find(|(r, b)| *r >= 2000000 && quanti(b) == 3 && dati_veri().va_bene_cosi(*r, b)).unwrap();
        let mut s = con(r, b);
        s.usa(Az::Posto(0));
        let i = s.scelte().iter().position(|r| r.len() > 1 && !s.d.vuole_malus(r[0])).unwrap();
        let e = s.scelte()[i][0];
        s.scorri = i;
        controlla(&s);
        s.usa(Az::Livello(i, 0));
        assert!(s.b.contains(&e));
    }
    /// Il colore cambia solo se la reliquia non e' in nessun calice, e solo se i calici si leggono.
    #[test]
    fn colore_e_calici() {
        let d = dati_veri();
        let (r, b) = buone().into_iter().find(|(r, b)| d.va_bene_cosi(*r, b) && d.rel(*r).unwrap().colore == 0 && (1..4).all(|k| d.trasforma(*r, b, k, *r >= 2000000).is_some())).unwrap();
        let codice = Trovata::finta(r, b).codice;
        for (calici, cambia) in [(None, false), (Some(HashSet::from([codice])), false), (Some(HashSet::from([codice + 1])), true)] {
            let mut s = con(r, b);
            s.calici = Some(calici.clone());
            s.usa(Az::Colore(1));
            assert_eq!((s.cambiata(), s.avviso.is_empty()), (cambia, cambia), "{}", s.avviso);
            // la prima volta si cercano, poi il colore si applica da solo
            let mut s = con(r, b);
            s.calici = None;
            let (di, da) = mpsc::channel();
            s.cerca_calici = Some((da, 3));
            s.usa(Az::Colore(1));
            assert!(!s.cambiata() && !s.sempre() && s.fuori());
            di.send(calici).unwrap();
            assert!(s.sempre() && s.cambiata() == cambia);
            controlla(&s);
        }
        // tolta in un altro momento, si puo' sempre rimettere il suo colore
        let mut s = con(r, b);
        s.usa(Az::Colore(1));
        s.calici = Some(None);
        s.usa(Az::Colore(0));
        assert!(!s.cambiata());
    }
    /// "Salta 10" e il cambio di categoria tengono il riquadro su qualcosa che si vede.
    #[test]
    fn salti() {
        let (r, b) = buone().into_iter().find(|(_, b)| quanti(b) == 3).unwrap();
        let si_vede = |s: &Stato| s.vista().zone.iter().any(|z| Some(z.1) == s.fuoco);
        for prima in [false, true] {
            let mut s = con(r, b);
            if prima {
                s.usa(Az::Posto(0));
                s.indietro();
            }
            let mut x = b;
            x.swap(0, 2);
            s.controllate((0..25).map(|_| Trovata::finta(r, x)).collect());
            for (t, n) in [(RB, 10), (RB, 20), (RB, 24), (RB, 24), (fuoco::LB, 14)] {
                s.premi(t);
                assert!(s.fuoco == Some(Az::Riga(n)) && si_vede(&s), "{:?}", s.fuoco);
            }
        }
        for (t, n) in [(RB, 10), (RT, 0)] {
            let mut s = con(r, b);
            s.usa(Az::Posto(0));
            let i = s.scelte().iter().position(|x| x.len() > 1).unwrap();
            (s.scorri, s.fuoco) = (i, Some(Az::Livello(i, 0)));
            s.premi(t);
            assert!(s.fuoco == Some(Az::Riga(if t == RT { n } else { i + n })) && si_vede(&s), "{:?}", s.fuoco);
        }
    }
    /// Una reliquia col terzo buff che oggi non si estrae: si apre su quello, lo segna, i colori si vedono tutti, e cambiandolo torna in
    /// regola. Cambiare prima gli altri non la peggiora e non e' un vicolo cieco.
    #[test]
    fn un_buff_che_non_si_estrae() {
        let (id, b, d) = (2000102, [6611202, 6621000, 7044500, 6850800, VUOTO, VUOTO], dati_veri());
        let icone = |s: &Stato| s.vista().quadro.0.iter().filter(|e| format!("{e:?}").contains("MENU_ItemIcon_")).count();
        let mut s = con(id, b);
        assert!(s.perche() == motivo(99) && s.colpevole() == Some(2) && s.fuoco == Some(Az::Posto(3)), "{:?}", s.fuoco);
        controlla(&s);
        assert_eq!(icone(&s), 5, "la reliquia e i quattro colori");
        s.usa(Az::Colore(0));
        assert!(s.id == id && s.avviso.contains(&d.eff(7044500).unwrap().nome));
        // il colpevole: basta una scelta
        for i in [0, 40, 100] {
            let mut s = con(id, b);
            s.usa(Az::Posto(3));
            assert!(s.sch == Sch::Buff && s.legali);
            controlla(&s);
            s.usa(Az::Riga(i));
            if s.sch == Sch::Malus {
                controlla(&s);
                s.usa(Az::Riga(0));
            }
            assert!(s.sch == Sch::Reliquia && s.perche().is_empty() && s.cambiata() && s.fuori(), "{i}: {}", s.perche());
            controlla(&s);
        }
        // gli altri: tutte le scelte la lasciano com'era messa, e dicono cosa manca
        for n in [0, 2] {
            let mut s = con(id, b);
            s.usa(Az::Posto(n));
            assert!(s.sch == Sch::Buff && !s.legali);
            controlla(&s);
            for i in (0..s.scelte().len()).step_by(9) {
                let mut s = con(id, b);
                s.usa(Az::Posto(n));
                s.usa(Az::Riga(i));
                if s.sch == Sch::Malus {
                    s.usa(Az::Riga(0));
                }
                assert!(s.perche() == motivo(99) && s.b[s.colpevole().unwrap()] == 7044500 && s.avviso.contains("Cambia prima"), "{n} {i} {}", s.perche());
                controlla(&s);
                let k = s.fuoco.unwrap();
                s.usa(k);
                assert!(s.sch == Sch::Buff && s.legali, "{n} {i}: il cursore e' gia' su quello da cambiare");
            }
        }
    }
    /// Il risultato del controllo aspetta che si sia finito di scegliere.
    #[test]
    fn controllo_senza_interrompere() {
        let (r, b) = buone()[0];
        let mut s = con(r, b);
        let (di, da) = mpsc::channel();
        s.controllo = Some(da);
        di.send(vec![Trovata::finta(r, b)]).unwrap();
        s.usa(Az::Posto(0));
        s.usa(Az::Cerca);
        s.digita('a');
        assert!(!s.sempre() && s.sch == Sch::Buff && s.testo == "a");
        s.indietro();
        s.indietro();
        assert!(s.sempre() && s.sch == Sch::Controllo && s.quante == 1);
    }
    #[test]
    fn mouse_e_tasti_insieme() {
        let (r, b) = buone().into_iter().find(|(_, b)| quanti(b) == 3).unwrap();
        let m = |r: Riquadro, sinistro, destro| crate::mouse::Mouse { x: r[0] + 20.0, y: r[1] + 10.0, sinistro, destro };
        let mut s = con(r, b);
        s.fonte = Fonte::Mouse;
        s.usa(Az::Posto(0));
        controlla(&s);
        let mut a = Aperta::nuova(s, (0.0, 0.0));
        let q = a.s.vista().zone.iter().find(|z| z.1 == Az::Riga(6)).unwrap().0;
        a.col_mouse(m(q, false, false), true, 0);
        // F prende la riga sotto il puntatore, non la prima
        let voluto = *a.s.scelte()[6].last().unwrap();
        a.fai(Fonte::Tastiera, fuoco::A);
        assert!(a.s.b.contains(&voluto) || a.s.nuovo == voluto);
        // il puntatore fuori da tutto: il primo F fa solo vedere dove si e'
        let mut s = con(r, b);
        (s.fonte, s.fuoco) = (Fonte::Mouse, None);
        let mut a = Aperta::nuova(s, (0.0, 0.0));
        a.fai(Fonte::Controller, fuoco::A);
        assert!(a.s.sch == Sch::Reliquia && a.s.fuoco == Some(Az::Posto(0)));
        a.fai(Fonte::Controller, fuoco::A);
        assert_eq!(a.s.sch, Sch::Buff);
        // tasto destro: un passo indietro per ogni clic, e da fuori chiede di chiudere
        let nulla = [0.0; 4];
        a.col_mouse(m(nulla, false, false), false, 0);
        a.col_mouse(m(nulla, false, true), false, 0);
        assert!(a.s.sch == Sch::Reliquia && !a.chiudi);
        a.col_mouse(m(nulla, false, true), false, 0);
        assert!(!a.chiudi, "tenuto premuto non conta due volte");
        a.col_mouse(m(nulla, false, false), false, 0);
        a.col_mouse(m(nulla, false, true), false, 0);
        assert!(a.chiudi);
    }
    #[test]
    fn anteprima_reliquie() {
        let Ok(dove) = std::env::var("ANTEPRIMA") else { return };
        let foto = |s: &Stato, nome: &str| {
            let righe: Vec<String> = s.vista().quadro.0.iter().map(|e| format!("{}\t{}\t{}\t{}\t{}\t{}\t{}", e.nome, e.x, e.y, e.sx, e.sy, e.colore.map_or(String::new(), crate::colore::hex), e.testo.clone().unwrap_or("\u{1}".into()))).collect();
            std::fs::write(format!("{dove}/quadro_rel_{nome}.txt"), righe.join("\n")).unwrap();
        };
        let (r, b) = buone().into_iter().find(|(r, b)| *r >= 2000000 && quanti(b) == 3 && !vuoto(b[3])).unwrap();
        let mut s = con(r, b);
        foto(&s, "aperta");
        s.usa(Az::Posto(0));
        s.fuoco = Some(Az::Riga(3));
        foto(&s, "buff");
        let i = s.scelte().iter().position(|e| s.d.vuole_malus(*e.last().unwrap())).unwrap();
        s.usa(Az::Riga(i));
        foto(&s, "malus");
        s.usa(Az::Riga(1));
        foto(&s, "cambiata");
        s.b[1] = s.b[0];
        foto(&s, "rotta");
        let v = |n: usize| (0..n).map(|_| Trovata::finta(r, b)).collect::<Vec<_>>();
        let mut s = con(r, b);
        let mut t = v(312);
        t[5].b.swap(0, 2);
        t[9].b[3] = VUOTO;
        t.extend((0..9).map(|_| Trovata::finta(2003122, [7044500, 7260000, 7001602, VUOTO, VUOTO, VUOTO])));
        s.controllate(t);
        foto(&s, "controllo");
        let mut s = con(r, b);
        s.usa(Az::Crea);
        s.usa(Az::Colore(2));
        s.usa(Az::Posto(0));
        s.categoria = 2;
        s.usa(Az::Riga(1));
        if s.sch == Sch::Malus {
            s.usa(Az::Riga(0));
        }
        foto(&s, "crea");
    }
}
