//! Finestra "Modifica reliquie" dentro al gioco, con lo stesso aspetto delle altre. Le regole stanno in `reliquie`,
//! la ricerca e la scrittura in `reliquia_memoria`. Chiudendo, le modifiche in regola si salvano da sole.
use crate::{azione, finestra::{self, *}, fuoco, gioco::*, lista::Riquadro, reliquia_memoria::{self as memoria, Trovata}, reliquie::{self, motivo, somma, vuoto, Buff, Dati, Eff, VUOTO}, scrivi};
use std::{
    ffi::c_void,
    sync::{mpsc, Mutex},
};

type Tela = finestra::Tela<Az>;
type Vista = finestra::Vista<Az>;
const NASCE: Riquadro = [560.0, 480.0, 800.0, 90.0];
const SINISTRA: Riquadro = [74.0, MENU_Y[0], 870.0, MENU_Y[1] - MENU_Y[0]];
const DESTRA: Riquadro = [958.0, MENU_Y[0], 888.0, MENU_Y[1] - MENU_Y[0]];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Az {
    /// Riga della reliquia: buff, malus o posto libero.
    Posto(usize),
    Categoria(usize),
    Cerca,
    Riga(usize),
    Annulla,
    Salva,
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum Sch {
    Reliquia,
    Buff,
    Malus,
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
/// Eroe a cui serve un buff: "[Nome] ...".
fn eroe(n: &str) -> Option<&str> {
    n.strip_prefix('[')?.split_once(']').map(|x| x.0)
}
impl Stato {
    fn nuovo(d: &'static Dati, fase: Fase) -> Self {
        let niente = Trovata::nessuna();
        Stato { fase, d, prima: (0, niente.b), id: 0, b: niente.b, tr: niente, sch: Sch::Reliquia, posto: 0, nuovo: 0, solo_malus: false, offerte: vec![], legali: true, categoria: 0, avviso: String::new(), avvisato: false, testo: String::new(), scrive: false, scorri: 0, fuoco: None, fonte: Fonte::Mouse, ps: false, nata: 0.0, presa: None }
    }
    fn arrivata(&mut self, r: Result<Trovata, String>) {
        match r {
            Ok(t) => {
                scrivi(&format!("[reliquie] trovata {:x} tipo {}", t.codice, t.id));
                (self.id, self.b, self.prima) = (t.id, t.b, (t.id, t.b));
                self.tr = t;
                self.fase = Fase::Pronta;
                self.vai(Az::Posto(0));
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
        self.d.modificabile(self.tr.id, &self.tr.b).err()
    }
    fn posti(&self) -> Vec<(usize, bool)> {
        righe(&self.b, self.blocco().is_none())
    }
    fn cambiata(&self) -> bool {
        (self.id, self.b) != (self.tr.id, self.tr.b)
    }
    /// Perche' non e' in regola; vuoto se lo e'.
    fn perche(&self) -> &'static str {
        match self.d.controlla(self.id, &self.b) {
            0 if self.d.sospetta(self.id, &self.b) => motivo(99),
            c => motivo(c),
        }
    }
    fn nome(&self, e: u32) -> &str {
        self.d.eff(e).map_or("(sconosciuto)", |e| &e.nome)
    }
    fn dice(&mut self, t: impl Into<String>) {
        self.avviso = t.into();
    }
    fn coi_tasti(&self) -> bool {
        self.fonte != Fonte::Mouse
    }
    /// Quello che si puo' scegliere, con categoria e ricerca. Cercando si guarda in tutte.
    fn scelte(&self) -> Vec<u32> {
        let cosa = semplice(&self.testo);
        self.offerte.iter().copied().filter(|e| {
            let Some(e) = self.d.eff(*e) else { return false };
            if !cosa.trim().is_empty() {
                let n = semplice(&e.nome);
                return cosa.split_whitespace().all(|p| n.contains(p));
            }
            self.categoria == 0 || e.categorie >> (self.categoria - 1) & 1 != 0
        }).collect()
    }
    /// Categorie che hanno almeno un buff da scegliere; 0 = tutti.
    fn categorie(&self) -> Vec<usize> {
        std::iter::once(0).chain((1..=self.d.categorie.len()).filter(|k| self.offerte.iter().any(|e| self.d.eff(*e).is_some_and(|e| e.categorie >> (k - 1) & 1 != 0)))).collect()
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
        let i = if s == Sch::Malus { self.offerte.iter().position(|e| *e == self.b[self.posto + 3]).unwrap_or(0) } else { 0 };
        self.scorri = i.saturating_sub(4);
        self.vai(Az::Riga(i));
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
            None => self.b = self.d.ordina(&y),
        }
        self.alla_reliquia(scelto);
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
            return self.dice(x);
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
            return self.dice("Nessun altro buff possibile in questo posto");
        }
        self.legali = legali;
        self.mostra(Sch::Buff, v);
    }
    fn salva(&mut self) {
        if !self.cambiata() {
            return self.dice("Non hai cambiato niente");
        }
        if !self.perche().is_empty() {
            return self.dice(format!("Non la salvo: {}", self.perche()));
        }
        let r = memoria::salva(&self.tr, self.id, &self.b);
        scrivi(&format!("[reliquie] {:x} tipo {} -> {}, {:?} -> {:?}: {r:?}", self.tr.codice, self.tr.id, self.id, self.tr.b, self.b));
        match r {
            Ok(()) => {
                self.tr = self.tr.cambiata(self.id, self.b);
                self.dice("Salvata! Chiudi e riapri il menu delle reliquie per vederla");
            }
            Err(x) => self.dice(format!("Non salvata: {x}")),
        }
    }
    /// Toglie le modifiche; se non ce ne sono, rimette la reliquia com'era all'apertura.
    fn annulla(&mut self) {
        if self.cambiata() {
            (self.id, self.b) = (self.tr.id, self.tr.b);
            self.dice("Tolte le modifiche");
        } else if (self.id, self.b) != self.prima {
            (self.id, self.b) = self.prima;
            self.dice("Rimessa com'era all'inizio");
        } else {
            return self.dice("Non hai cambiato niente");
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
                if matches!(self.fuoco, Some(Az::Riga(_))) {
                    self.vai(Az::Riga(0));
                }
            }
            Az::Cerca if self.fonte == Fonte::Controller => self.dice("La ricerca si scrive con la tastiera"),
            Az::Cerca => self.scrive = true,
            Az::Riga(i) => {
                let Some(e) = self.scelte().get(i).copied() else { return };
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
        let ultima = self.scelte().len() as i32 - 1;
        if let (Some(Az::Riga(i)), Some((_, posti, _))) = (self.fuoco, self.finale().elenco) {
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
        match self.sch {
            Sch::Reliquia if self.cambiata() => vec![(vec![t.y], "Annulla modifiche"), (vec![t.x], "Salva")],
            Sch::Reliquia if (self.id, self.b) != self.prima => vec![(vec![t.y], "Rimetti com'era")],
            Sch::Buff => vec![(vec![t.lt, t.rt], "Categoria"), (vec![t.lb, t.rb], "Salta 10")],
            Sch::Malus => vec![(vec![t.lb, t.rb], "Salta 10")],
            _ => vec![],
        }
    }
    /// Icona e nome di un effetto. Rosso se e' un malus, oro se non c'e' in `prima`.
    fn nome_e_icona(&self, z: &mut Tela, q: Riquadro, e: u32, malus: bool, prima: &Buff) {
        if let Some(e) = self.d.pieno(e) {
            z.icona(q[0] + 10.0, q[1] + 6.0, 38.0, &icona_di(e));
        }
        let t = if vuoto(e) { "+  Aggiungi un buff".into() } else if malus { format!("Malus: {}", self.nome(e)) } else { self.nome(e).to_string() };
        let c = if malus { Some(ROSSO) } else if vuoto(e) { Some(VERDE) } else if !prima[..3].contains(&e) { Some(ORO) } else { None };
        z.nome_lungo([q[0] + 60.0, q[1], q[2] - 76.0, q[3]], 20.0, c, &t);
    }
    fn a_sinistra(&self, z: &mut Tela) {
        let [px, py, pw, _] = SINISTRA;
        let (x, w) = (px + 20.0, pw - 40.0);
        let r = self.d.rel(self.id);
        z.scritta(x, py + 29.0, w - 130.0, 24.0, false, r.map_or("?", |r| &r.nome));
        if self.cambiata() {
            z.colorata(x + w - largo("modificata", 17.0) - 4.0, py + 29.0, 120.0, 17.0, ORO, "modificata");
        }
        z.linea(P::Linea, px + 14.0, py + 54.0, pw - 28.0);
        let mut y = py + 68.0;
        let perche = self.perche();
        if let Some(r) = r {
            z.icona(x, y, 96.0, &format!("MENU_ItemIcon_{:05}", r.icona));
        }
        // l'indicatore: rombo e scritta, verdi se va bene e rossi se no
        let dx = x + 116.0;
        let (c, t, sotto) = match self.blocco() {
            Some(x) => (ROSSO, "Non modificabile", x.to_string()),
            None if !perche.is_empty() => (ROSSO, "Non in regola", perche.to_string()),
            None if self.id == self.tr.id => (VERDE, "In regola", "buff, ordine e ID a posto".into()),
            None if self.d.posti(self.id) > self.d.posti(self.tr.id) => (VERDE, "In regola", "la reliquia diventa più grande".into()),
            None => (VERDE, "In regola", "ID cambiato da solo per i malus".into()),
        };
        z.cornice(P::Casella, [dx, y + 2.0, largo(t, 24.0) + 66.0, 46.0]);
        z.rombo(dx + 25.0, y + 25.0, 20.0, c);
        z.colorata(dx + 46.0, y + 25.0, 300.0, 24.0, c, t);
        z.scritta(dx, y + 64.0, w - 116.0, 17.0, false, &sotto);
        let id = if self.id == self.tr.id { format!("ID {}", self.id) } else { format!("ID {} > {}", self.tr.id, self.id) };
        z.scritta(dx, y + 86.0, w - 116.0, 16.0, true, &id);
        y += 108.0;
        for (n, (i, malus)) in self.posti().into_iter().enumerate() {
            let e = self.b[i + if malus { 3 } else { 0 }];
            let da = if malus { 36.0 } else { 0.0 };
            let q = [x + da, y, w - da, 50.0];
            z.linea(P::Tenue, q[0] + 8.0, y + 51.0, q[2] - 16.0);
            self.nome_e_icona(z, q, e, malus, &self.tr.b);
            if self.sch != Sch::Reliquia && (i, malus) == (self.posto, self.solo_malus) {
                z.cornice(P::Cursore, q);
            }
            z.zone.push((q, Az::Posto(n)));
            y += 54.0;
        }
        // in basso: cosa si somma
        let v: Vec<&Eff> = self.b[..3].iter().filter_map(|e| self.d.pieno(*e)).collect();
        let mut y = py + SINISTRA[3] - 30.0 - 26.0 * v.len() as f32;
        z.scritta(x, y - 14.0, w, 17.0, false, "Se metti lo stesso buff anche su altre reliquie");
        z.linea(P::Tenue, x, y + 2.0, w);
        for (i, e) in v.iter().enumerate() {
            let contro = v.iter().enumerate().any(|(k, a)| k != i && self.d.scontro(e, a));
            let c = if contro { ROSSO } else { colore_somma(e) };
            z.rombo(x + 6.0, y + 20.0, 11.0, c);
            z.colorata(x + 22.0, y + 20.0, 330.0, 16.0, c, if contro { "Non si somma con un buff di questa" } else { somma(e) });
            z.scritta(x + 340.0, y + 20.0, w - 340.0, 16.0, true, &e.nome);
            y += 26.0;
        }
    }
    fn a_destra(&self, z: &mut Tela) -> Option<Elenco> {
        let [px, py, pw, ph] = DESTRA;
        let (x, w, mut y) = (px + 20.0, pw - 40.0, py + 68.0);
        let testa = |z: &mut Tela, t: &str| {
            z.scritta(x, py + 29.0, w - 90.0, 24.0, false, t);
            z.linea(P::Linea, px + 14.0, py + 54.0, pw - 28.0);
        };
        if self.sch == Sch::Reliquia {
            let c = self.cambiata();
            testa(z, if c { "Com'è adesso nel gioco" } else { "Come funziona" });
            if !c {
                for t in ["Scegli una riga a sinistra per cambiarla.", "Vedrai solo buff e malus permessi con gli altri.", "Quando chiudi, le modifiche si salvano da sole."] {
                    z.scritta(x, y + 14.0, w, 18.0, true, t);
                    y += 32.0;
                }
                return None;
            }
            for (i, malus) in righe(&self.tr.b, false) {
                let da = if malus { 36.0 } else { 0.0 };
                self.nome_e_icona(z, [x + da, y, w - da, 50.0], self.tr.b[i + if malus { 3 } else { 0 }], malus, &self.tr.b);
                z.linea(P::Tenue, x + da, y + 51.0, w - da);
                y += 54.0;
            }
            return None;
        }
        let v = self.scelte();
        let malus = self.sch == Sch::Malus;
        testa(z, if malus { "Scegli il malus" } else { "Scegli il buff" });
        let quante = v.len().to_string();
        z.scritta(x + w - largo(&quante, 18.0) - 4.0, py + 29.0, 80.0, 18.0, true, &quante);
        if malus {
            z.scritta(x, y + 14.0, w, 17.0, true, &format!("{}{}", if self.solo_malus { "Malus per: " } else { "Questo buff vuole un malus: " }, self.nome(self.nuovo)));
            y += 34.0;
        } else {
            let c: Vec<_> = self.categorie().into_iter().map(|k| (if k == 0 { "Tutti".to_string() } else { self.d.categorie[k - 1].clone() }, k == self.categoria && self.testo.trim().is_empty(), Az::Categoria(k))).collect();
            y = z.fila(x, y, w, &c) + 4.0;
            if !self.legali {
                z.scritta(x, y + 12.0, w, 17.0, true, "La reliquia è già fuori regola: sistema un buff alla volta");
                y += 30.0;
            }
        }
        z.barra_cerca([x, y, w, 34.0], self.scrive, &self.testo, if malus { "un malus" } else { "un buff" }, Az::Cerca);
        y += 42.0;
        let voci: Vec<_> = v.iter().filter_map(|e| self.d.eff(*e)).map(|e| Voce {
            icona: icona_di(e),
            testo: e.nome.clone(),
            nota: match (malus, e.nuovo, e.malus) {
                (false, true, true) => ("Daybreak, vuole un malus", ROSSO),
                (false, true, false) => ("Daybreak", ORO),
                (false, false, true) => ("vuole un malus", ROSSO),
                _ => ("", ORO),
            },
            scelta: !malus && self.b[..3].contains(&e.id) || malus && self.b[self.posto + 3] == e.id,
            spenta: false,
        }).collect();
        let fondo = py + ph - if malus { 16.0 } else { 44.0 };
        let r = z.elenco([x, y, w, fondo - y], &voci, self.scorri, Az::Riga);
        if let (false, Some(Az::Riga(i))) = (malus, self.fuoco) {
            if let Some(e) = v.get(i).and_then(|e| self.d.eff(*e)) {
                z.rombo(x + 6.0, py + ph - 24.0, 11.0, colore_somma(e));
                z.colorata(x + 22.0, py + ph - 24.0, w, 17.0, colore_somma(e), &format!("Anche su altre reliquie: {}", somma(e)));
            }
        }
        Some(r)
    }
    /// In fondo: l'ultima cosa successa, o cosa succedera' chiudendo.
    fn in_fondo(&self) -> (String, bool) {
        if !self.avviso.is_empty() {
            return (self.avviso.clone(), false);
        }
        let mut eroi: Vec<&str> = self.b[..3].iter().filter_map(|e| eroe(self.nome(*e))).collect();
        eroi.dedup();
        if self.cambiata() {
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
                    z.cornice(P::Pannello, SINISTRA);
                    z.cornice(P::Pannello, DESTRA);
                    self.a_sinistra(&mut z);
                    elenco = self.a_destra(&mut z);
                    let (t, grigio) = self.in_fondo();
                    z.scritta(x + 24.0, 896.0, 1200.0, 20.0, grigio, &t);
                    if self.blocco().is_none() {
                        for (n, (t, a, acceso)) in [("Salva", Az::Salva, self.cambiata() && self.perche().is_empty()), ("Annulla", Az::Annulla, false)].into_iter().enumerate() {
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
            if let Some(i) = self.offerte.iter().position(|e| *e == self.nuovo) {
                self.scorri = i.saturating_sub(4);
                self.vai(Az::Riga(i));
            }
        } else if self.sch != Sch::Reliquia {
            self.alla_reliquia(self.b[self.posto + if self.solo_malus { 3 } else { 0 }]);
        } else if !self.fuori() {
            self.avvisato = true;
            self.dice(format!("Non si può salvare: {}. Ancora indietro per uscire senza salvare", self.perche()));
        }
    }
    fn fuori(&self) -> bool {
        !self.pronta() || !self.scrive && self.sch == Sch::Reliquia && (!self.cambiata() || self.avvisato || self.perche().is_empty())
    }
    fn chiude(&mut self) {
        if self.pronta() && self.cambiata() && self.perche().is_empty() {
            self.salva();
        }
    }
    fn quante_righe(&self) -> usize {
        if self.sch == Sch::Reliquia { 0 } else { self.scelte().len() }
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
        if self.quante_righe() > 0 { Az::Riga(0) } else { Az::Posto(0) }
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
    use crate::{misure::ARENA_PEZZI, reliquie::{prove::finte, quanti}};
    use std::collections::HashSet;
    fn dati_veri() -> &'static Dati {
        reliquie::dati().unwrap()
    }
    fn con(r: u32, b: Buff) -> Stato {
        let mut s = Stato::nuovo(reliquie::dati().unwrap(), Fase::Pronta);
        s.nata = 1.0;
        s.fonte = Fonte::Tastiera;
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
            assert!(r[0] >= 50.0 && r[1] >= 112.0 && r[0] + r[2] <= 1870.0 && r[1] + r[3] <= 980.0, "{a:?} fuori {r:?}");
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
                let k = s.scelte().iter().position(|e| !d.vuole_malus(*e)).unwrap_or(0);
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
        let i = s.scelte().iter().position(|e| s.d.vuole_malus(*e)).unwrap();
        s.usa(Az::Riga(i));
        foto(&s, "malus");
        s.usa(Az::Riga(1));
        foto(&s, "cambiata");
        s.b[1] = s.b[0];
        foto(&s, "rotta");
    }
}
