//! Sottosezione del tasto 2: una finestra del gioco (la sua lista di comandi) con la nostra schermata 01_071_SkinEditor.
//! A sinistra le parti della skin, accanto il selettore di colore.
use crate::{azione, colore::*, comando, effetti, fuoco, gioco::*, icone, indietro, misure::*, mouse, parti, preset, scena::Pezzo, scrivi, tasti, topo, ui, vesti};
use std::{collections::HashMap, ffi::c_void, sync::Mutex, time::Instant};

#[repr(C, align(16))]
struct Memoria<const N: usize>([u8; N]);
#[repr(C)]
struct Finestra {
    livello: u32,
    uno: u8,
    nome: *const u16,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Zona {
    Niente,
    Quadrato,
    Barra,
    Casella(usize),
    Originale,
    Tutto,
    Preset(usize),
    Variante(usize),
    Usato(usize),
    /// Il codice #RRGGBB: cliccandolo ci si scrive.
    Codice,
    /// Il tasto sopra la finestra che apre e chiude il selettore di colore.
    Selettore,
}
/// Col controller si va un passo alla volta: A entra, B torna indietro.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Passo {
    Categorie,
    Parti,
    Colori,
}
struct Stato {
    skin: String,
    parti: Vec<parti::Parte>,
    /// Categoria aperta (T = tutto) e prima riga mostrata.
    dentro: char,
    scorri: usize,
    /// Voce sotto il puntatore, contando i tastini e poi le righe.
    sotto: Option<usize>,
    /// Ultimo clic: il gioco puo' mandare anche la sua conferma, che non va contata due volte.
    clic: Option<std::time::Instant>,
    attiva: usize,
    /// Colore della parte quando e' stata aperta e adesso.
    prima: Option<Rgb>,
    ora: Option<Rgb>,
    hsv: (f32, f32, f32),
    /// Cosa si sta trascinando.
    presa: Zona,
    sinistro: bool,
    destro: bool,
    ridisegna: bool,
    primo: bool,
    /// Ultima voce evidenziata e posizione del mouse, per riconoscere chi scorre con la tastiera.
    voce: usize,
    punto: (f32, f32),
    /// Ultima cosa fatta con i preset, scritta sotto le caselle.
    avviso: String,
    /// Codice che si sta scrivendo, con i tasti premuti al giro prima.
    codice: Option<String>,
    cursore: usize,
    giu: Vec<i32>,
    giri: u32,
    /// Selettore di colore aperto, momento dell'ultimo clic sul suo tasto e punto dell'animazione (0 chiuso, 1 aperto).
    aperto: bool,
    mosso: Option<Instant>,
    t: f32,
    /// Cosa c'e' sotto il puntatore.
    zona: Zona,
    /// Si sta usando il controller: `sotto` e `zona` sono dove sta il riquadro, non il puntatore.
    pad: bool,
    /// Il riquadro lo muove la tastiera, coi tasti delle altre finestre.
    tastiera: bool,
    passo: Passo,
    tasti: fuoco::Tasti,
    lettere: fuoco::Tasti,
    /// La tastiera resta nascosta al gioco finche' il tasto indietro non viene lasciato.
    nascosta: bool,
    ps: bool,
}
/// Posizione del selettore quando la parte e' originale: luminosita' a meta'.
const SPENTO: (f32, f32, f32) = (0.0, 0.0, 0.5);
const PRONTI_N: usize = parti::PRONTI.len();
static STATO: Mutex<Stato> = Mutex::new(Stato {
    skin: String::new(),
    parti: Vec::new(),
    dentro: 'T',
    scorri: 0,
    sotto: None,
    clic: None,
    attiva: 0,
    prima: None,
    ora: None,
    hsv: SPENTO,
    presa: Zona::Niente,
    sinistro: true,
    destro: true,
    ridisegna: true,
    primo: true,
    voce: 0,
    punto: (0.0, 0.0),
    avviso: String::new(),
    codice: None,
    cursore: 0,
    giu: Vec::new(),
    giri: 0,
    aperto: false,
    mosso: None,
    t: 0.0,
    zona: Zona::Niente,
    pad: false,
    tastiera: false,
    passo: Passo::Categorie,
    tasti: fuoco::Tasti::nuovi(),
    lettere: fuoco::Tasti::nuovi(),
    nascosta: false,
    ps: false,
});

/// Durata dell'apertura del selettore, in secondi.
const DURATA: f32 = 0.18;
pub type Riquadro = [f32; 4];
/// Misura fra selettore chiuso (0) e aperto (1).
fn fra<const N: usize>(v: [[i32; N]; 2], t: f32) -> [f32; N] {
    std::array::from_fn(|i| v[0][i] as f32 + (v[1][i] - v[0][i]) as f32 * t)
}
/// Riquadro della casella `i` di una griglia: le colonne possono cambiare, quindi ognuna va dal suo posto al suo posto.
fn cella(g: [[i32; 7]; 2], i: usize, t: f32) -> Riquadro {
    fra(g.map(|[x, y, dx, dy, colonne, w, h]| [x + dx * (i as i32 % colonne), y + dy * (i as i32 / colonne), w, h]), t)
}
fn in_riquadro(r: Riquadro, m: f32, x: f32, y: f32) -> bool {
    x >= r[0] - m && x < r[0] + r[2] + m && y >= r[1] - m && y < r[1] + r[3] + m
}
fn zona(aperto: bool, x: f32, y: f32) -> Zona {
    let t = aperto as u8 as f32;
    let dentro = |r: Riquadro, m: f32| in_riquadro(r, m, x, y);
    for (r, z, m, solo_aperto) in [(QUAD, Zona::Quadrato, 6.0, true), (BARRA, Zona::Barra, 5.0, true), (TASTO, Zona::Selettore, 0.0, false), (ORIGINALE, Zona::Originale, 0.0, false), (TUTTO, Zona::Tutto, 0.0, false), (CODICE, Zona::Codice, 0.0, false)] {
        if (aperto || !solo_aperto) && dentro(fra(r, t), m) {
            return z;
        }
    }
    let griglie: [([[i32; 7]; 2], usize, fn(usize) -> Zona); 4] = [(PRESET, preset::QUANTI, Zona::Preset), (VARIANTI, PRONTI_N, Zona::Variante), (USATI, 16, Zona::Usato), (CASELLE, 16, Zona::Casella)];
    griglie.into_iter().find_map(|(g, n, z)| (0..n).find(|i| dentro(cella(g, *i, t), 1.0)).map(z)).unwrap_or(Zona::Niente)
}
/// Un elemento della schermata: dove sta, quanto e' ingrandito, di che colore e cosa c'e' scritto.
#[derive(Clone, PartialEq, Debug)]
pub struct Elemento {
    pub nome: String,
    pub x: f32,
    pub y: f32,
    pub sx: f32,
    pub sy: f32,
    pub colore: Option<Rgb>,
    pub testo: Option<String>,
}
#[derive(Default)]
pub struct Quadro(pub Vec<Elemento>);
impl Quadro {
    pub fn scala(&mut self, nome: &str, x: f32, y: f32, sx: f32, sy: f32) -> &mut Elemento {
        self.0.push(Elemento { nome: nome.into(), x, y, sx, sy, colore: None, testo: None });
        self.0.last_mut().unwrap()
    }
    pub fn metti(&mut self, nome: &str, x: f32, y: f32) -> &mut Elemento {
        self.scala(nome, x, y, 1.0, 1.0)
    }
    /// Cornice del gioco allargata fino a riempire il riquadro; senza riquadro esce dallo schermo.
    pub fn cornice(&mut self, nome: &str, k: [f32; 3], r: Option<Riquadro>) {
        match r {
            Some([x, y, w, h]) => self.scala(nome, x - k[2], y - k[2], (w + 2.0 * k[2]) / k[0], (h + 2.0 * k[2]) / k[1]),
            None => self.metti(nome, FUORI, 0.0),
        };
    }
    fn scritta(&mut self, nome: &str, x: f32, y: f32, t: impl Into<String>) {
        self.metti(nome, x, y).testo = Some(t.into());
    }
}
pub const FUORI: f32 = -3000.0;
/// Come sono adesso gli elementi sullo schermo: si toccano solo quelli che cambiano.
static MESSI: Mutex<Option<HashMap<String, Elemento>>> = Mutex::new(None);
/// `gruppo`: la schermata a cui appartengono gli elementi, "Skin" o "Arena".
pub unsafe fn porta(radice: usize, gruppo: &str, q: Quadro) -> usize {
    let mut m = MESSI.lock().unwrap();
    let messi = m.get_or_insert_default();
    let mut mancanti = 0;
    for e in q.0 {
        let prima = messi.get(&e.nome);
        if prima == Some(&e) {
            continue;
        }
        let Some(p) = Pezzo::trova(radice, &format!("{gruppo}/{}", e.nome)) else {
            mancanti += 1;
            continue;
        };
        if prima.is_none_or(|v| (v.x, v.y) != (e.x, e.y)) {
            p.sposta(e.x, e.y);
        }
        if prima.is_none_or(|v| (v.sx, v.sy) != (e.sx, e.sy)) {
            p.scala(e.sx, e.sy);
        }
        if let Some(c) = e.colore.filter(|_| prima.is_none_or(|v| v.colore != e.colore)) {
            p.colora(c);
        }
        if let Some(t) = e.testo.as_ref().filter(|_| prima.is_none_or(|v| v.testo != e.testo)) {
            if let Some(x) = Pezzo::trova(radice, &format!("{gruppo}/{}/Text", e.nome)) {
                x.scrivi(t);
            }
        }
        messi.insert(e.nome.clone(), e);
    }
    mancanti
}
impl Stato {
    /// Tastini delle categorie, grandi quanto la scritta e messi in fila: (parte, posto fra i nomi, riquadro).
    fn tastini(&self) -> Vec<(usize, usize, Riquadro)> {
        let quali: Vec<_> = self.parti.iter().enumerate().filter(|(i, p)| *i == 0 || p.apre.is_some()).filter_map(|(i, p)| Some((i, NOMI.iter().position(|n| *n == p.etichetta)?))).collect();
        let [a, b] = TASTINI.map(|[x0, y0, largo, passo, alto]| {
            let (mut x, mut y) = (x0, y0);
            quali.iter().map(|(_, n)| {
                if x + LARGHI[*n] > x0 + largo {
                    (x, y) = (x0, y + passo);
                }
                x += LARGHI[*n] + 6;
                [x - LARGHI[*n] - 6, y, LARGHI[*n], alto]
            }).collect::<Vec<_>>()
        });
        quali.iter().zip(a.into_iter().zip(b)).map(|((i, n), (a, b))| (*i, *n, fra([a, b], self.t))).collect()
    }
    /// Tastino della categoria aperta, contando dal primo.
    fn categoria(&self) -> usize {
        self.tastini().iter().position(|x| self.parti[x.0].gruppo == self.dentro).unwrap_or(0)
    }
    /// Sezioni della categoria aperta, ognuna seguita dai suoi dettagli.
    /// Col controller la prima e' la categoria intera, se di sezioni ne ha piu' di una.
    fn voci(&self) -> Vec<usize> {
        let gruppo = |p: &parti::Parte| p.padre.map_or(p.gruppo, |i| self.parti[i].gruppo);
        let solo = self.parti.len() > 1 && self.parti[0].gruppo == 'T';
        let mut v: Vec<usize> = (solo as usize..self.parti.len()).filter(|i| self.parti[*i].apre.is_none() && (self.dentro == 'T' || gruppo(&self.parti[*i]) == self.dentro)).collect();
        if self.pad && v.len() > 1 {
            if let Some(x) = self.tastini().get(self.categoria()) {
                v.insert(0, x.0);
            }
        }
        v
    }
    /// Altezza da cui parte la lista.
    fn cima(&self) -> f32 {
        let [_, y, _, passo, _] = fra(TASTINI, self.t);
        self.tastini().last().map_or(y, |t| t.2[1] + passo) + 8.0
    }
    /// Quante righe ci stanno.
    fn posti(&self) -> usize {
        let [_, _, passo, fondo] = fra(RIGHE, self.t);
        (((fondo - self.cima()) / passo) as usize).clamp(1, QUANTE)
    }
    fn riga(&self, k: usize) -> Riquadro {
        let [x, w, passo, _] = fra(RIGHE, self.t);
        [x, self.cima() + passo * k as f32, w, passo]
    }
    /// Apre o chiude il selettore; le altre sezioni si spostano un po' per volta.
    fn apri_selettore(&mut self) {
        self.aperto = !self.aperto;
        self.mosso = Some(Instant::now());
        self.ridisegna = true;
        scrivi(&format!("[menu] selettore {}", if self.aperto { "aperto" } else { "chiuso" }));
    }
    fn anima(&mut self, passati: f32) {
        let k = (passati / DURATA).clamp(0.0, 1.0);
        let k = k * k * (3.0 - 2.0 * k);
        self.t = if self.aperto { k } else { 1.0 - k };
        if k >= 1.0 {
            self.mosso = None;
            // la lista cambia altezza: non resta vuota in fondo e la voce scelta si vede ancora
            let (posti, voci) = (self.posti(), self.voci());
            if let Some(k) = voci.iter().position(|i| *i == self.attiva) {
                self.scorri = self.scorri.clamp((k + 1).saturating_sub(posti), k);
            }
            self.scorri = self.scorri.min(voci.len().saturating_sub(posti));
        }
        self.ridisegna = true;
    }
    fn nome(&self, i: usize) -> String {
        let p = &self.parti[i];
        p.padre.map_or(p.etichetta.clone(), |q| format!("{}: {}", self.parti[q].etichetta, p.etichetta.to_lowercase()))
    }
    /// Nella lista la categoria intera si riconosce dalle sue sezioni.
    fn nome_riga(&self, i: usize) -> String {
        let n = self.nome(i);
        if self.parti[i].apre.is_some() { format!("Tutto: {}", n.to_lowercase()) } else { n }
    }
    /// Sceglie la voce n contando prima i tastini e poi la lista.
    fn premi(&mut self, n: usize) {
        let (t, v) = (self.tastini(), self.voci());
        if let Some(x) = t.get(n) {
            (self.dentro, self.scorri) = (self.parti[x.0].gruppo, 0);
            self.apri_parte(x.0);
        } else if let Some(i) = v.get(n - t.len()) {
            // la riga scelta resta in vista
            let (k, posti) = (n - t.len(), self.posti());
            self.scorri = self.scorri.clamp((k + 1).saturating_sub(posti), k);
            self.apri_parte(*i);
        } else {
            return;
        }
        scrivi(&format!("[menu] scelta {}", self.nome(self.attiva)));
    }
    /// Voce sotto un punto dello schermo.
    fn voce_a(&self, mx: f32, my: f32) -> Option<usize> {
        let t = self.tastini();
        if let Some(k) = t.iter().position(|t| in_riquadro(t.2, 0.0, mx, my)) {
            return Some(k);
        }
        let quante = self.voci().len().saturating_sub(self.scorri).min(self.posti());
        (0..quante).find(|k| in_riquadro(self.riga(*k), 0.0, mx, my)).map(|k| t.len() + self.scorri + k)
    }
    /// Scorre la lista. Se ci sta tutta non c'e' niente da scorrere: col puntatore sopra cambia la voce scelta.
    fn rotella(&mut self, scatti: i32, sulla_lista: bool) {
        let ultimo = self.voci().len().saturating_sub(self.posti()) as i32;
        if ultimo == 0 && sulla_lista {
            let (t, quante) = (self.tastini().len() as i32, self.voci().len() as i32);
            let ora = self.voce_attiva() as i32;
            // da una categoria si entra dalla prima voce
            let n = if ora < t { if scatti < 0 { t } else { ora } } else { (ora - scatti).clamp(t, t + quante - 1) };
            if quante > 0 && n != ora {
                self.premi(n as usize);
            }
            return;
        }
        let nuovo = (self.scorri as i32 - scatti).clamp(0, ultimo) as usize;
        self.ridisegna |= nuovo != std::mem::replace(&mut self.scorri, nuovo);
    }
    fn apri_parte(&mut self, n: usize) {
        let Some(p) = self.parti.get(n) else { return };
        self.prima = if self.skin == ui::SKIN { ui::effettivo(p) } else { parti::scelta(&self.skin, p) };
        self.codice = None;
        self.ora = self.prima;
        self.attiva = n;
        self.hsv = self.ora.map_or(SPENTO, in_hsv);
        self.presa = Zona::Niente;
        self.ridisegna = true;
    }
    fn metti(&mut self, c: Option<Rgb>) {
        self.ridisegna = true;
        if self.ora != c {
            self.ora = c;
            self.colora_parte(c);
        }
    }
    fn colora_parte(&self, c: Option<Rgb>) {
        if let Some(p) = self.parti.get(self.attiva) {
            if self.skin == ui::SKIN {
                p.membri.iter().for_each(|m| ui::metti(m, c));
            } else {
                parti::scegli_parte(&self.skin, p, c);
            }
            self.applica();
        }
    }
    /// La stessa finestra colora le skin e l'interfaccia del gioco.
    fn applica(&self) {
        if self.skin == ui::SKIN {
            ui::porta();
        } else {
            crate::applica_specchio(true);
        }
    }
    /// Tasti premuti adesso, mentre si modifica il codice: ogni cifra prende il posto di quella al cursore.
    /// Il colore si aggiorna appena le cifre sono sei.
    fn digita(&mut self, giu: Vec<i32>, incollato: impl Fn() -> Option<Rgb>) {
        let nuovi: Vec<i32> = giu.iter().copied().filter(|t| !self.giu.contains(t)).collect();
        let ctrl = giu.contains(&0x11);
        self.giu = giu;
        let Some(mut t) = self.codice.take() else { return };
        self.ridisegna |= !nuovi.is_empty();
        let prima = t.clone();
        for k in nuovi {
            let c = &mut self.cursore;
            match k {
                0x0d | 0x1b => return,
                0x25 => *c = c.saturating_sub(1),
                0x27 => *c = (*c + 1).min(t.len()),
                0x24 => *c = 0,
                0x23 => *c = t.len(),
                0x08 if *c > 0 => {
                    *c -= 1;
                    t.remove(*c);
                }
                0x2e if *c < t.len() => drop(t.remove(*c)),
                0x56 if ctrl => match incollato() {
                    Some(x) => (t, *c) = (hex(x)[1..].into(), 6),
                    None => self.avviso = "Negli appunti non c'e' un codice colore".into(),
                },
                0x30..=0x39 | 0x41..=0x46 | 0x60..=0x69 if !ctrl => {
                    let x = if k >= 0x60 { k - 0x30 } else { k } as u8 as char;
                    if t.len() == 6 && *c < 6 {
                        t.remove(*c);
                    }
                    if t.len() < 6 {
                        t.insert(*c, x);
                        *c += 1;
                    }
                }
                _ => {}
            }
        }
        if let Some(c) = da_hex(&t).filter(|_| t != prima) {
            self.hsv = in_hsv(c);
            self.metti(Some(c));
            self.avviso = format!("Colore {}", hex(c));
        }
        self.codice = Some(t);
    }
    fn salva_preset(&mut self, i: usize) {
        let c: preset::Colori = parti::di(&self.skin);
        self.avviso = format!("Preset {} {}", i + 1, if c.is_empty() { "svuotato" } else { "salvato" });
        scrivi(&format!("[preset] {} con {} colori", self.avviso, c.len()));
        preset::salva(&self.skin, i, c);
        self.ridisegna = true;
    }
    fn usa_preset(&mut self, i: usize) {
        self.ridisegna = true;
        let Some(c) = preset::prendi(&self.skin, i) else {
            let tasto = if self.pad { self.nomi().x } else { "clic destro" };
            self.avviso = format!("Preset {} vuoto: {tasto} per salvare", i + 1);
            return;
        };
        parti::sostituisci(&self.skin, &c);
        self.applica();
        self.apri_parte(self.attiva);
        self.avviso = format!("Preset {} in uso", i + 1);
        scrivi(&format!("[preset] {}", self.avviso));
    }
    /// Con i tasti la parte segue la voce evidenziata; col mouse conta il clic, o cambierebbe andando verso i colori.
    fn segui(&mut self, voce: usize, punto: Option<(f32, f32)>) {
        let fermo = punto.is_none_or(|p| (p.0 - self.punto.0).abs() + (p.1 - self.punto.1).abs() < 1.0);
        if let Some(p) = punto {
            self.punto = p;
        }
        let prima = std::mem::replace(&mut self.voce, voce);
        if voce != prima && fermo {
            // le voci del gioco sono otto e girano in tondo: conta solo se si sale o si scende
            let (n, t) = (VOCI, self.tastini());
            let giu = (voce + n - prima) % n <= n / 2;
            let v = self.voci();
            let ora = self.voce_attiva();
            let tutte = t.len() + v.len();
            self.premi(if giu { (ora + 1) % tutte } else { (ora + tutte - 1) % tutte });
        }
    }
    /// Clic, o A del controller, su una casella o un pulsante.
    fn usa(&mut self, z: Zona) {
        match z {
            Zona::Selettore => {
                self.apri_selettore();
                self.presa = Zona::Niente;
            }
            Zona::Casella(i) => {
                let c = palette()[i];
                self.hsv = in_hsv(c);
                self.metti(Some(c));
            }
            Zona::Preset(i) => {
                self.usa_preset(i);
                self.presa = Zona::Niente;
            }
            Zona::Variante(i) => {
                if let Some((_, v)) = self.rapidi() {
                    parti::usa_rapido(&self.skin, &self.parti, self.dentro, v[i].1);
                    self.applica();
                } else if self.skin == ui::SKIN {
                    ui::usa_variante(i);
                } else {
                    parti::usa_pronto(&self.skin, &self.parti, i);
                    self.applica();
                }
                self.apri_parte(self.attiva);
                self.avviso = self.nome_variante(i);
                scrivi(&format!("[menu] {}", self.avviso));
            }
            Zona::Usato(i) => {
                if let Some(c) = parti::usati(&self.skin).get(i).copied() {
                    self.hsv = in_hsv(c);
                    self.metti(Some(c));
                    // l'ordine dipende da quanto si usano: il riquadro segue il suo colore
                    if let Some(k) = parti::usati(&self.skin).iter().position(|x| *x == c).filter(|k| self.pad && *k < 16) {
                        self.zona = Zona::Usato(k);
                    }
                }
            }
            Zona::Codice if self.pad => self.scrivi_codice(6),
            Zona::Originale => {
                self.colora_parte(None);
                self.ora = None;
                self.apri_parte(self.attiva);
                self.avviso = "Colore originale".into();
                scrivi("[menu] originale");
            }
            Zona::Tutto => {
                parti::sostituisci(&self.skin, &Default::default());
                self.ora = None;
                self.applica();
                self.apri_parte(self.attiva);
                self.avviso = "Tutto originale".into();
                scrivi("[menu] tutto originale");
            }
            _ => {}
        }
    }
    /// Si comincia a scrivere il codice da quello di adesso, col cursore a quel punto.
    fn scrivi_codice(&mut self, cursore: usize) {
        let t = self.codice.take().unwrap_or_else(|| hex(self.ora.unwrap_or(da_hsv(self.hsv.0, self.hsv.1, self.hsv.2)))[1..].into());
        self.cursore = cursore.min(t.len());
        self.codice = Some(t);
        // il tasto che ha aperto la casella non e' una cifra da scrivere
        self.giu = tastiera();
        self.avviso = "Cambia le cifre, o Ctrl+V. Invio: fatto".into();
        self.ridisegna = true;
    }
    fn nomi(&self) -> crate::finestra::Nomi {
        crate::finestra::nomi(!self.tastiera, self.ps)
    }
    /// Voce della parte che si sta colorando: la sua riga oppure il tastino della categoria.
    fn voce_attiva(&self) -> usize {
        let t = self.tastini();
        self.voci().iter().position(|i| *i == self.attiva).map(|k| k + t.len()).or(t.iter().position(|x| x.0 == self.attiva)).unwrap_or(0)
    }
    /// Dove puo' andare il riquadro del controller nel passo in cui si e'; nella lista si scorre e basta.
    fn mete(&self) -> Vec<(Option<usize>, Zona, Riquadro)> {
        let t = self.t;
        if self.passo == Passo::Categorie {
            return self.tastini().iter().enumerate().map(|(i, x)| (Some(i), Zona::Niente, x.2)).collect();
        }
        let mut v: Vec<_> = [(Zona::Selettore, TASTO), (Zona::Originale, ORIGINALE), (Zona::Tutto, TUTTO)].map(|(z, r)| (None, z, fra(r, t))).into();
        if self.tastiera {
            v.push((None, Zona::Codice, fra(CODICE, t))); // col controller non si scrive
        }
        let usati = parti::usati(&self.skin).len().min(16);
        let griglie: [([[i32; 7]; 2], usize, fn(usize) -> Zona); 4] = [(PRESET, preset::QUANTI, Zona::Preset), (VARIANTI, PRONTI_N, Zona::Variante), (USATI, usati, Zona::Usato), (CASELLE, 16, Zona::Casella)];
        for (g, n, z) in griglie {
            v.extend((0..n).map(|i| (None, z(i), cella(g, i, t))));
        }
        v
    }
    /// Porta il riquadro all'inizio di un passo: la categoria aperta, la parte che si sta colorando o la prima casella.
    fn vai(&mut self, p: Passo) {
        self.passo = p;
        self.zona = Zona::Niente;
        match p {
            Passo::Categorie => {
                let n = self.categoria();
                self.premi(n);
                self.sotto = Some(n);
            }
            Passo::Parti => {
                let k = self.voci().iter().position(|i| *i == self.attiva).unwrap_or(0);
                let n = self.tastini().len() + k;
                self.premi(n);
                self.sotto = Some(n);
            }
            Passo::Colori => (self.sotto, self.zona) = (None, Zona::Casella(0)),
        }
    }
    /// A sulle categorie e sulla lista. Una categoria con una sezione sola non ha niente da scegliere.
    fn avanti(&mut self) {
        let parti = self.passo == Passo::Categorie && self.voci().len() > 1;
        self.vai(if parti { Passo::Parti } else { Passo::Colori });
    }
    fn indietro(&mut self) {
        match self.passo {
            Passo::Categorie => {} // il gioco chiude la finestra
            Passo::Colori if self.voci().len() > 1 => self.vai(Passo::Parti),
            _ => self.vai(Passo::Categorie),
        }
    }
    fn muovi(&mut self, verso: u32) {
        if self.passo == Passo::Parti {
            // la parte segue il riquadro, come con le frecce della tastiera
            let (t, quante) = (self.tastini().len(), self.voci().len());
            let k = self.sotto.map_or(0, |n| n.saturating_sub(t));
            let nuova = match verso {
                fuoco::GIU => Some(k + 1).filter(|k| *k < quante),
                fuoco::SU => k.checked_sub(1),
                _ => None,
            };
            if let Some(k) = nuova {
                self.premi(t + k);
                self.sotto = Some(t + k);
            }
            return;
        }
        let mete = self.mete();
        let Some(qui) = mete.iter().position(|m| m.0 == self.sotto && m.1 == self.zona) else { return self.vai(self.passo) };
        let quali: Vec<_> = (0..mete.len()).filter(|i| *i != qui).collect();
        let Some(j) = fuoco::vicino(mete[qui].2, verso, quali.iter().map(|i| mete[*i].2)) else { return };
        (self.sotto, self.zona) = (mete[quali[j]].0, mete[quali[j]].1);
        if let Some(n) = self.sotto {
            self.premi(n); // sotto si vede gia' cosa c'e' nella categoria
        }
    }
    fn accendi_controller(&mut self) {
        // se col mouse si era scelta una parte si continua da quella
        let in_lista = !self.tastini().iter().any(|t| t.0 == self.attiva) && !self.parti.is_empty();
        self.pad = true;
        self.ps = icone::playstation();
        self.codice = None;
        self.presa = Zona::Niente;
        self.vai(if in_lista { Passo::Parti } else { Passo::Categorie });
        self.avviso.clear();
        self.ridisegna = true;
        scrivi(if self.tastiera { "[menu] comandi: tastiera" } else { "[menu] comandi: controller" });
    }
    /// Il riquadro passa dal controller alla tastiera o al contrario, restando dov'e'.
    fn passa_a(&mut self, tastiera: bool) {
        if std::mem::replace(&mut self.tastiera, tastiera) != tastiera && self.pad {
            self.ps = icone::playstation();
            self.codice = None;
            if self.zona == Zona::Codice {
                self.zona = Zona::Casella(0);
            }
            self.avviso.clear();
            self.ridisegna = true;
        }
    }
    /// Un fotogramma di tastiera. Col mouse Q chiude la finestra, come prima; F1 e F2 qui non fanno niente.
    fn da_lettere(&mut self, mut m: fuoco::Mossa, dt: f32) -> fuoco::Mossa {
        const VALGONO: u32 = fuoco::SU | fuoco::GIU | fuoco::SINISTRA | fuoco::DESTRA | fuoco::A | fuoco::B | fuoco::X | fuoco::Y;
        m.tasti &= if self.pad { VALGONO } else { VALGONO & !fuoco::B };
        if !m.niente() {
            self.passa_a(true);
            self.controller(m, dt);
        }
        m
    }
    /// Un fotogramma di controller, o di tastiera coi numeri del controller.
    fn controller(&mut self, m: fuoco::Mossa, dt: f32) {
        if !m.niente() && !self.pad {
            // il primo tasto accende il riquadro; vale gia' come comando
            self.accendi_controller();
        }
        if !self.pad || m.niente() || self.mosso.is_some() {
            return;
        }
        self.ridisegna = true;
        if m.tasti != 0 {
            self.avviso.clear();
        }
        for v in [fuoco::SU, fuoco::GIU, fuoco::SINISTRA, fuoco::DESTRA] {
            if m.tasti & v != 0 {
                self.muovi(v);
                if let Zona::Variante(i) = self.zona {
                    self.avviso = self.nome_variante(i);
                }
            }
        }
        // LB fa lo stesso: serve se al gioco non si puo' nascondere B
        if m.tasti & (fuoco::B | fuoco::LB) != 0 {
            return self.indietro();
        }
        if m.tasti & fuoco::A != 0 {
            if self.passo == Passo::Colori {
                self.usa(self.zona);
            } else {
                self.avanti();
            }
            return;
        }
        if self.passo != Passo::Colori {
            return;
        }
        if m.tasti & fuoco::X != 0 {
            self.salva_qui(self.zona);
        }
        if m.tasti & fuoco::Y != 0 {
            return self.apri_selettore();
        }
        if m.colore != [0.0; 2] || m.luce != 0.0 {
            if !self.aperto {
                return self.apri_selettore();
            }
            // da un bordo all'altro in poco piu' di un secondo
            let k = dt.min(0.05) * 0.8;
            let (h, s, v) = self.hsv;
            let nuovo = ((h + m.colore[0] * k).clamp(0.0, 0.9999), (s + m.colore[1] * k).clamp(0.0, 1.0), (v + m.luce * k).clamp(0.0, 1.0));
            if nuovo != self.hsv || self.ora.is_none() {
                self.hsv = nuovo;
                self.metti(Some(da_hsv(nuovo.0, nuovo.1, nuovo.2)));
            }
        }
    }
    /// Si e' mosso il mouse o premuto un tasto: comanda di nuovo il puntatore.
    fn lascia_controller(&mut self) {
        if std::mem::replace(&mut self.pad, false) {
            (self.sotto, self.zona, self.ridisegna) = (None, Zona::Niente, true);
            self.scorri = self.scorri.min(self.voci().len().saturating_sub(self.posti()));
            self.avviso.clear();
            scrivi("[menu] comandi: mouse");
        }
    }
    /// Cosa fanno i tasti dove sta il riquadro, sulla riga in basso.
    fn guida(&self) -> String {
        if !self.pad {
            return "Clic sinistro: usa   Clic destro: salva".into();
        }
        let n = self.nomi();
        let (x, y) = (n.x, n.y);
        let (a, b) = match (self.tastiera, self.ps) {
            (true, _) => ("F", "Q"),
            (_, true) => ("Croce", if indietro::pronto() { "Cerchio" } else { n.lb }),
            _ => ("A", if indietro::pronto() { "B" } else { n.lb }),
        };
        match (self.passo, self.zona) {
            (Passo::Categorie, _) => format!("{a}: apri la categoria"),
            (Passo::Parti, _) => format!("{a}: scegli il colore   {b}: indietro"),
            (_, Zona::Casella(_) | Zona::Preset(_)) => format!("{a}: usa   {x}: salva qui   {b}: indietro"),
            (_, Zona::Codice) => format!("{a}: scrivi   {b}: indietro"),
            (_, Zona::Selettore) if self.aperto => format!("{}: tinta   {} {}: luce", if self.tastiera { "W A S D" } else { "Levetta destra" }, n.lt, n.rt),
            _ => format!("{a}: usa   {y}: selettore   {b}: indietro"),
        }
    }
    /// Clic destro, o X del controller: salva nella casella.
    fn salva_qui(&mut self, z: Zona) {
        match (z, self.ora) {
            (Zona::Casella(i), Some(c)) => {
                cambia(i, c);
                self.ridisegna = true;
                self.avviso = format!("Colore salvato nella casella {}", i + 1);
            }
            (Zona::Casella(_), None) => {
                self.avviso = "Prima scegli un colore".into();
                self.ridisegna = true;
            }
            (Zona::Preset(i), _) => self.salva_preset(i),
            _ => {}
        }
    }
    fn nome_variante(&self, i: usize) -> String {
        format!("{}: {}", self.rapidi().map_or("Variante", |r| r.0), self.varianti()[i].0)
    }
    fn mouse(&mut self, m: mouse::Mouse) {
        let (premuto, destro) = (m.sinistro && !self.sinistro, m.destro && !self.destro);
        (self.sinistro, self.destro) = (m.sinistro, m.destro);
        if self.mosso.is_some() {
            return; // le sezioni si stanno spostando
        }
        let qui = zona(self.aperto, m.x, m.y);
        self.ridisegna |= qui != std::mem::replace(&mut self.zona, qui);
        let sotto = self.voce_a(m.x, m.y);
        self.ridisegna |= sotto != std::mem::replace(&mut self.sotto, sotto);
        if destro {
            // tasto destro su una casella: ci salva il colore attuale
            self.salva_qui(qui);
        }
        // il nome della variante sotto il puntatore
        if let (Zona::Variante(i), false) = (qui, m.sinistro) {
            let nome = self.nome_variante(i);
            if self.avviso != nome {
                self.avviso = nome;
                self.ridisegna = true;
            }
        }
        if premuto {
            self.presa = qui;
            if self.presa != Zona::Codice && self.codice.take().is_some() {
                self.ridisegna = true;
            }
            if let Some(n) = sotto {
                self.clic = Some(std::time::Instant::now());
                self.premi(n);
            }
            if qui == Zona::Codice {
                let r = fra(CODICE, self.t);
                // il cursore va davanti alla cifra cliccata
                self.scrivi_codice(((m.x - r[0] - r[2] / 2.0) / 11.0 + 2.5).max(0.0) as usize);
            } else {
                self.usa(qui);
            }
        }
        if !m.sinistro {
            self.presa = Zona::Niente;
            return;
        }
        let ([qx, qy, qw, qh], [bx, _, bw, _]) = (fra(QUAD, 1.0), fra(BARRA, 1.0));
        let parte = |v: f32, da: f32, lungo: f32| ((v - da) / lungo).clamp(0.0, 1.0);
        let nuovo = match self.presa {
            Zona::Quadrato => (parte(m.x, qx, qw).min(0.9999), 1.0 - parte(m.y, qy, qh), self.hsv.2),
            Zona::Barra => (self.hsv.0, self.hsv.1, parte(m.x, bx, bw)),
            _ => return,
        };
        if nuovo != self.hsv || self.ora.is_none() {
            self.hsv = nuovo;
            self.metti(Some(da_hsv(nuovo.0, nuovo.1, nuovo.2)));
        }
    }
    /// Con la pelle o i capelli aperti le varianti diventano colori rapidi solo per loro.
    fn rapidi(&self) -> Option<(&'static str, [(&'static str, Rgb); 32])> {
        match self.dentro {
            'P' => Some(("Pelle", parti::PELLI)),
            'H' => Some(("Capelli", parti::CHIOME)),
            _ => None,
        }
    }
    /// Nome e due colori di ogni variante pronta.
    fn varianti(&self) -> [(&'static str, Rgb, Rgb); PRONTI_N] {
        match self.rapidi() {
            Some((_, v)) => v.map(|x| (x.0, x.1, x.1)),
            None if self.skin == ui::SKIN => ui::VARIANTI,
            None => parti::PRONTI.map(|p| (p.0, p.1, p.3)),
        }
    }
    /// Tutta la schermata com'e' adesso.
    fn quadro(&self) -> Quadro {
        let (mut q, t) = (Quadro::default(), self.t);
        let interfaccia = self.skin == ui::SKIN;
        let blu = |c: Rgb| ui::principale().map_or(c, |t| dal_blu(c, t));
        // nello specchio dietro c'e' lo sfondo del gioco, nel menu di pausa si vede la stanza
        q.metti("FondoO", if interfaccia { FUORI } else { 0.0 }, 0.0);
        q.metti("FondoV", if interfaccia { 0.0 } else { FUORI }, 0.0);
        let [px, _, pw, _] = fra(PANNELLO, t);
        let tasto = fra(TASTO, t);
        // titolo su una fascia sfumata, doppia per coprire quello che c'e' dietro
        let fascia = [px - 10.0, tasto[1] - 6.0, pw + 20.0, tasto[3] + 12.0];
        q.cornice("Testata", FASCIA, Some(fascia));
        q.cornice("Testata2", FASCIA, Some(fascia));
        q.cornice("Pann", PANN, Some(fra(PANNELLO, t)));
        q.scritta("Testa", px + 24.0, tasto[1] + 4.0, if interfaccia { "Colori dell'interfaccia" } else { "Colori della skin" });
        // tasto del selettore, fuori dalla finestra
        q.cornice("BTasto", BOTTONE, Some(tasto));
        q.metti("Iride", tasto[0] + 28.0, tasto[1] + tasto[3] / 2.0);
        q.scritta("TTasto", tasto[0] + 48.0, tasto[1] + 8.0, if self.aperto { "Chiudi selettore" } else { "Selettore colore" });
        let ([ax, ay, aw], [bx, by, bw]) = (fra(PARTI, t), fra(TITOLO, t));
        let ([ux, uy], usati_chiuso) = (fra(TUSATI, t), t < 1.0);
        q.metti("TParti", ax, ay);
        q.scritta("Titolo", bx, by, self.parti.get(self.attiva).map_or(String::new(), |_| self.nome(self.attiva)));
        for (n, x, y, w) in [("LParti", ax, ay, aw), ("LTitolo", bx, by, bw), ("LUsati", if usati_chiuso { FUORI } else { ux }, uy, 94.0)] {
            q.scala(n, x, y + 36.0, w / LINEA[0], 1.0);
        }
        let [dx, dy] = fra(DIVISORE, t);
        q.scala("Div", dx, dy, 1.0, 612.0 / VERTICALE[1]);
        let k = 1.0 - 0.25 * (1.0 - t);
        q.scala("TUsati", ux, uy, k, k);

        // categorie
        let (tasti, voci) = (self.tastini(), self.voci());
        for n in 0..NOMI.len() {
            let r = tasti.iter().find(|t| t.1 == n).map(|t| t.2);
            q.cornice(&format!("O{n}"), CASELLA, r);
            q.metti(&format!("W{n}"), r.map_or(FUORI, |r| r[0]), r.map_or(0.0, |r| r[1]));
        }
        q.cornice("ScT", CURSORE, tasti.iter().find(|t| self.parti[t.0].gruppo == self.dentro).map(|t| t.2));
        q.cornice("SoT", ANELLO, self.sotto.and_then(|n| tasti.get(n)).map(|t| t.2));
        // lista
        let posti = self.posti();
        for k in 0..QUANTE {
            let i = voci.get(self.scorri + k).copied().filter(|_| k < posti);
            let [x, y, w, h] = self.riga(k);
            let x = if i.is_some() { x } else { FUORI };
            q.scala(&format!("Q{k}"), x + 8.0, y + h - 3.0, (w - 16.0) / LINEA[0], 1.0);
            q.scritta(&format!("R{k}"), x + 18.0, y + (h - 32.0) / 2.0, i.map_or(String::new(), |i| self.nome_riga(i)));
        }
        let in_vista = |k: usize| k.checked_sub(self.scorri).filter(|k| *k < posti).map(|k| self.riga(k));
        let scelta = voci.iter().position(|i| *i == self.attiva);
        q.cornice("ScR", CURSORE, scelta.and_then(in_vista).map(|[x, y, w, h]| [x, y, w, h - 3.0]));
        match self.sotto.and_then(|n| n.checked_sub(tasti.len())).filter(|k| self.pad || Some(*k) != scelta).and_then(in_vista) {
            Some([x, y, w, h]) => {
                // la fascia luminosa occupa solo il centro dell'immagine
                let s = (h - 4.0) / 27.5;
                q.scala("SoR", x, y - 7.5 * s, w / RIGA[0], s)
            }
            None => q.metti("SoR", FUORI, 0.0),
        };
        let [lx, _, lw, _] = self.riga(0);
        let (cima, alta) = (self.cima(), self.riga(posti)[1] - self.cima() - 4.0);
        let sbarra = if voci.len() > posti { lx + lw + 4.0 } else { FUORI };
        q.scala("Corsa", sbarra, cima, 1.0, alta / VERTICALE[1]);
        q.metti("Scorri", sbarra, cima + (alta - 44.0) * self.scorri as f32 / voci.len().saturating_sub(posti).max(1) as f32).colore = Some(blu([0xb4, 0xc4, 0xf0]));
        // fiamme e spiriti come si vedranno in partita, sotto le voci della Rediviva
        let evoca = self.dentro == 'B' && self.parti.iter().any(|p| p.membri.len() == 1 && p.membri[0] == effetti::FIAMME);
        let y = self.riga(effetti::CHIAVI.len() + voci.first().is_some_and(|i| self.parti[*i].apre.is_some()) as usize)[1] + 8.0;
        let suoi = if evoca { parti::di(&self.skin) } else { Default::default() };
        let centro = |i: usize| if evoca { lx + lw * if i < 3 { 0.3 } else { 0.7 } } else { FUORI };
        for (i, (chiave, c, forza)) in effetti::ANTEPRIMA.into_iter().enumerate() {
            // gli strati interni della fiamma poggiano alla stessa base
            q.metti(&format!("E{i}"), centro(i), y + [0.0, 24.0, 48.0, 0.0, 0.0][i]).colore = Some(parti::colore_effetto(chiave, &suoi).map_or(c, |t| effetti::tingi_byte(c, t, forza)));
        }
        q.metti("E5", centro(0) - 55.0, y + 86.0);
        q.metti("E6", centro(3) - 55.0, y + 86.0);

        // selettore: si srotola nella seconda meta' dell'apertura
        let (h, s, v) = self.hsv;
        let grigio = [90, 90, 96];
        // una parte originale mostra il colore che ha davvero, se si conosce
        let suo = self.parti.get(self.attiva).filter(|_| !interfaccia).and_then(parti::originale);
        let giu = (t * 2.0 - 1.0).max(0.0);
        let ([qx, qy, qw, qh], barra) = (fra(QUAD, 1.0), fra(BARRA, 1.0));
        let (x, pieno) = (if giu > 0.0 { qx } else { FUORI }, t >= 1.0);
        q.cornice("FQuad", QUADRO, (giu > 0.0).then_some([qx - 8.0, qy - 8.0, qw + 16.0, (qh * giu).max(34.0) + 16.0]));
        q.scala("Tinte", x, qy, 1.0, giu.max(0.01));
        q.scala("Bianco", x, qy, 1.0, giu.max(0.01));
        let solo = |x: f32| if pieno { x } else { FUORI };
        q.metti("Cur", solo(qx + h * qw), qy + (1.0 - s) * qh);
        q.cornice("FBarra", CASELLA, pieno.then_some([barra[0] - 4.0, barra[1] - 4.0, barra[2] + 8.0, barra[3] + 8.0]));
        q.metti("Base", solo(barra[0]), barra[1]).colore = Some(da_hsv(h, s, 1.0));
        q.metti("Scuro", solo(barra[0]), barra[1]);
        q.metti("CurV", solo(barra[0] + v * barra[2]), barra[1]);
        for (n, r, c, si) in [("Prima", fra(PRIMA, t), self.prima, pieno), ("Dopo", fra(DOPO, t), self.ora, true)] {
            q.cornice(&format!("F{n}"), CASELLA, si.then_some(r));
            q.scala(n, if si { r[0] + 4.0 } else { FUORI }, r[1] + 4.0, (r[2] - 8.0) / 107.0, (r[3] - 8.0) / 26.0).colore = Some(c.or(suo).unwrap_or(grigio));
            q.metti(&format!("T{n}"), solo(r[0]), r[1] - 25.0);
        }
        let [x, y] = fra(RGB, t);
        q.scritta("Rgb", x, y, self.ora.map_or("Originale".into(), |c| format!("RGB {} {} {}", c[0], c[1], c[2])));
        let codice = fra(CODICE, t);
        q.cornice("FCod", CASELLA, Some(codice));
        q.scritta("Hex", codice[0] + (codice[2] - 150.0) / 2.0, codice[1] + 4.0, match &self.codice {
            Some(t) => format!("#{}|{}", &t[..self.cursore], &t[self.cursore..]),
            None => self.ora.map_or("Scrivi codice".into(), hex),
        });

        // caselle dei colori
        let vuoto = blu([22, 27, 44]);
        let (tavolozza, usati) = (palette(), parti::usati(&self.skin));
        for i in 0..16 {
            for (n, g, c) in [('C', CASELLE, tavolozza[i]), ('U', USATI, usati.get(i).copied().unwrap_or(vuoto))] {
                let r = cella(g, i, t);
                q.cornice(&format!("F{n}{i}"), CASELLA, Some(r));
                q.metti(&format!("{n}{i}"), r[0], r[1]).colore = Some(c);
            }
        }
        for i in 0..preset::QUANTI {
            let c = preset::prendi(&self.skin, i);
            // tre colori diversi, nell'ordine delle parti, per riconoscerlo a colpo d'occhio
            let mut tre: Vec<Rgb> = vec![];
            for x in c.iter().flatten().filter(|x| !x.0.starts_with('=')).map(|x| x.1) {
                if tre.len() < 3 && !tre.contains(x) {
                    tre.push(*x);
                }
            }
            let r = cella(PRESET, i, t);
            q.cornice(&format!("FP{i}"), CASELLA, Some(r));
            for j in 0..3 {
                q.scala(&format!("P{i}_{j}"), if tre.is_empty() { FUORI } else { r[0] }, r[1], r[2] / 30.0, r[3] / 28.0).colore = Some(tre.get(j).or(tre.last()).copied().unwrap_or(vuoto));
            }
            q.metti(&format!("N{i}"), if tre.is_empty() { r[0] + (r[2] - 42.0) / 2.0 } else { FUORI }, r[1] + (r[3] - 26.0) / 2.0 + 1.0);
        }
        for (i, v) in self.varianti().iter().enumerate() {
            let r = cella(VARIANTI, i, t);
            q.cornice(&format!("FV{i}"), CASELLA, Some(r));
            for (j, c) in [v.1, v.2].into_iter().enumerate() {
                q.scala(&format!("V{i}_{j}"), r[0], r[1], r[2] / 30.0, r[3] / 26.0).colore = Some(c);
            }
        }
        let [x, y] = fra(TTAVOLOZZA, t);
        q.metti("TTav", if t > 0.0 { FUORI } else { x }, y);
        let [x, y] = fra(TPRESET, t);
        q.metti("TPreset", x, y);
        let [x, y] = fra(TVARIANTI, t);
        q.scritta("TVar", x, y, match self.dentro {
            'P' => "Colori rapidi della pelle",
            'H' => "Colori rapidi dei capelli",
            _ => "Varianti pronte",
        });
        for (n, r) in [("Orig", ORIGINALE), ("Tutto", TUTTO)] {
            let r = fra(r, t);
            q.cornice(&format!("B{n}"), BOTTONE, Some(r));
            q.metti(&format!("T{n}"), r[0], r[1] + 7.0);
        }
        q.scritta("Info", ax + 2.0, 932.0, if self.avviso.is_empty() { self.guida() } else { self.avviso.clone() });
        // cosa c'e' sotto il puntatore e quale casella e' in uso
        let bottone = match self.zona {
            Zona::Selettore => Some(TASTO),
            Zona::Originale => Some(ORIGINALE),
            Zona::Tutto => Some(TUTTO),
            _ => None,
        };
        q.cornice("SoB", CURSORE, bottone.map(|r| fra(r, t)));
        let sopra = match self.zona {
            _ if self.codice.is_some() => Some(codice),
            Zona::Codice => Some(codice),
            Zona::Casella(i) => Some(cella(CASELLE, i, t)),
            Zona::Usato(i) => Some(cella(USATI, i, t)),
            Zona::Preset(i) => Some(cella(PRESET, i, t)),
            Zona::Variante(i) => Some(cella(VARIANTI, i, t)),
            _ => None,
        };
        // col controller il riquadro e' piu' grande e il solo acceso: senza puntatore deve vedersi subito
        q.cornice("AnH", ANELLO, sopra.map(|[x, y, w, h]| if self.pad { [x - 3.0, y - 3.0, w + 6.0, h + 6.0] } else { [x, y, w, h] }));
        q.cornice("AnS", ANELLO, self.ora.filter(|_| !self.pad).and_then(|c| tavolozza.iter().position(|x| *x == c)).map(|i| cella(CASELLE, i, t)));
        q
    }
}

fn largo(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
unsafe fn libera(t: usize) {
    let (dove, heap) = (leggi(t + 0x10), leggi(t + 0x30));
    if dove != t + 0x28 && dove != 0 && heap != 0 {
        let g: unsafe extern "system" fn(usize, usize) = std::mem::transmute(leggi(leggi(heap) + 0x68));
        g(heap, dove);
    }
    f::<unsafe extern "system" fn(usize)>(0x2150b70)(t + 8);
}
/// Il nome deve restare in memoria: il gioco ne tiene il puntatore mentre carica il file.
static NOME: [u16; 19] = {
    let (b, mut v, mut i) = (b"01_071_SkinEditor", [0u16; 19], 0);
    while i < b.len() {
        v[i] = b[i] as u16;
        i += 1;
    }
    v
};

/// Il gioco carica all'avvio un elenco fisso di file grafici e apre solo quelli. 03_000_ShopTop c'e' due volte:
/// il nostro prende il posto del doppione. Va fatto prima che il gioco parta.
pub fn registra() -> Result<(), String> {
    const ELENCO: usize = 0x39b4e20;
    let (primo, doppio) = (rva(ELENCO + 34 * 16), rva(ELENCO + 39 * 16));
    if leggi(primo + 8) != rva(0x2c42868) || leggi(doppio + 8) != rva(0x2c42868) {
        return Err(format!("elenco dei file grafici diverso dal previsto: {:#x} {:#x}", leggi(primo + 8), leggi(doppio + 8)));
    }
    let mut b = 0x1_0000_0010u64.to_le_bytes().to_vec();
    b.extend((NOME.as_ptr() as usize).to_le_bytes());
    scrivi_memoria(doppio, &b)
}

/// Tasto 2 nello specchio.
pub unsafe fn apri(d: usize, modello: usize) {
    let v = parti::elenca_modello(modello);
    scrivi(&format!("[menu] parti: {}", v.iter().map(|p| format!("{} = {}", p.etichetta, p.membri.join("+"))).collect::<Vec<_>>().join(", ")));
    apri_con(d, parti::chiave(modello), v);
}
/// `d`: la finestra del gioco da cui si apre.
pub unsafe fn apri_con(d: usize, skin: String, v: Vec<parti::Parte>) {
    {
        let mut s = STATO.lock().unwrap();
        s.skin = skin;
        s.parti = v;
        (s.sinistro, s.destro, s.primo) = (true, true, true);
        s.voce = 0;
        (s.pad, s.tastiera, s.nascosta) = (false, false, false);
        (s.tasti, s.lettere) = (fuoco::Tasti::nuovi(), fuoco::Tasti::nuovi());
        // si riparte sempre col selettore chiuso
        (s.aperto, s.mosso, s.t, s.zona) = (false, None, 0.0, Zona::Niente);
        s.avviso.clear();
        s.codice = None;
        (s.dentro, s.scorri, s.sotto, s.clic) = ('T', 0, None, None);
        s.apri_parte(0);
        if !vesti::TASTIERA.load(std::sync::atomic::Ordering::SeqCst) {
            s.accendi_controller();
        }
    }
    apri_finestra(d, &FOTOGRAMMA);
}
/// Apre la nostra schermata sopra la finestra `d` del gioco; `fotogramma` la fa vivere.
pub unsafe fn apri_finestra(d: usize, fotogramma: &'static Tabella) {
    *MESSI.lock().unwrap() = None;
    let mut spec = Box::new(Memoria::<0x1400>([0; 0x1400]));
    let s = &mut *spec as *mut _ as usize;
    let zero = 0u16;
    f::<unsafe extern "system" fn(usize, *const u16) -> usize>(0x7ef520)(s, &zero);
    *((s + 8) as *mut Finestra) = Finestra { livello: 0x10, uno: 1, nome: NOME.as_ptr() };
    // attesa prima che il gioco accetti una conferma (0x7f0f30). La conferma chiude la lista: non deve arrivare mai,
    // la parte la scegliamo noi con clic, rotella e frecce
    *((s + 0x18) as *mut f32) = 1.0e9;
    *((s + 0x1c) as *mut u8) = 0;
    *((s + 0x11a8) as *mut usize) = d + 0x50;
    *((s + 0x11e8) as *mut usize) = 0;
    let fot = (s + 0xab0) as *mut Funzione;
    fot.write(Funzione::nuova(fotogramma));
    (*fot).pronta();
    let formato = largo("%s");
    // otto pulsanti fissi: il nome ce lo scriviamo sopra noi
    for i in 0..VOCI {
        let (mut testi, nome) = (Memoria::<0x80>([0; 0x80]), largo(" "));
        let t = &mut testi as *mut _ as usize;
        f::<unsafe extern "C" fn(usize, *const u16, *const u16) -> usize>(0x7ab6d0)(t, formato.as_ptr(), nome.as_ptr());
        f::<unsafe extern "system" fn(usize) -> usize>(0x600e30)(t + 0x40);
        let mut az = Funzione::con(&PARTE, i);
        // esito 0: nessuna chiusura (chiudono solo i valori sopra 1)
        f::<unsafe extern "system" fn(usize, usize, *mut Funzione, u64) -> usize>(0x812f70)(s, t, az.pronta(), 0);
        libera(t + 0x40);
        libera(t);
    }
    let mut lavoro = 0usize;
    f::<unsafe extern "system" fn(usize, *mut usize) -> usize>(0x7f0a30)(s, &mut lavoro);
    f::<unsafe extern "system" fn(usize)>(0x78c390)(s);
    scrivi(&format!("[menu] finestra Modifica, lavoro {lavoro:#x}"));
    if lavoro != 0 {
        f::<unsafe extern "system" fn(usize, *mut usize) -> usize>(0x80d270)(d + 0x10, &mut lavoro);
    }
}
azione!(PARTE, parte, (i: *mut c_void, esce: *mut usize, _d: usize) -> *mut usize, {
    // la voce e' gia' scelta appena ci si passa coi tasti: la conferma non deve fare altro
    let _ = i;
    f::<unsafe extern "system" fn(*mut usize) -> *mut usize>(0x80b130)(esce)
});
/// Tasti che servono per scrivere un codice.
fn tastiera() -> Vec<i32> {
    use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
    let quali = [0x08, 0x0d, 0x11, 0x1b, 0x23, 0x24, 0x25, 0x27, 0x2e, 0x56].into_iter().chain(0x30..=0x39).chain(0x41..=0x46).chain(0x60..=0x69);
    if mouse::leggi().is_none() {
        return vec![]; // il gioco non e' in primo piano
    }
    quali.filter(|t| unsafe { GetAsyncKeyState(*t) } < 0).collect()
}
/// Codice colore copiato altrove.
fn appunti() -> Option<Rgb> {
    use windows::Win32::{Foundation::HGLOBAL, System::{DataExchange::*, Memory::{GlobalLock, GlobalSize, GlobalUnlock}}};
    unsafe {
        OpenClipboard(None).ok()?;
        let t = GetClipboardData(13).ok().and_then(|h| {
            let h = HGLOBAL(h.0);
            let p = GlobalLock(h) as *const u16;
            if p.is_null() {
                return None;
            }
            let v = std::slice::from_raw_parts(p, (GlobalSize(h) / 2).min(32)).to_vec();
            let _ = GlobalUnlock(h);
            Some(String::from_utf16_lossy(&v[..v.iter().position(|x| *x == 0).unwrap_or(v.len())]))
        });
        let _ = CloseClipboard();
        da_hex(&t?)
    }
}
/// Legge il controller e capisce chi comanda: vale l'ultimo usato fra controller e mouse o tastiera.
fn controller(s: &mut Stato) {
    static C: Mutex<Option<(comando::Comando, Instant, u32)>> = Mutex::new(None);
    let mut c = C.lock().unwrap();
    let (c, prima, strada) = c.get_or_insert_with(|| (comando::Comando::nuovo(), Instant::now(), 0));
    let dt = std::mem::replace(prima, Instant::now()).elapsed().as_secs_f32().min(0.1);
    let fatta = comando::STRADA.load(std::sync::atomic::Ordering::SeqCst);
    let mosso = fatta.wrapping_sub(std::mem::replace(strada, fatta)) > 4;
    let ora = unsafe { windows::Win32::System::SystemInformation::GetTickCount64() };
    let l = c.leve(ora).unwrap_or_else(|| comando::Leve { tasti: tasti::da_steam(), ..Default::default() });
    let m = s.tasti.giro(&l, dt);
    if !m.niente() {
        s.passa_a(false);
    }
    s.controller(m, dt);
    let k = lettere(s, dt);
    indietro::giro(s.pad && s.passo != Passo::Categorie, l.tasti, ora);
    // nei passi interni il gioco non riceve la tastiera: Q chiuderebbe la finestra
    s.nascosta = s.pad && s.passo != Passo::Categorie || s.nascosta && crate::finestra::da_tastiera() & fuoco::B != 0;
    if s.nascosta {
        tasti::sto_scrivendo();
    }
    if s.pad && m.niente() && k.niente() && (mosso || comando::mouse_premuto()) {
        s.lascia_controller();
    }
}
/// Tastiera: gli stessi tasti delle altre finestre, e W A S D per la tinta.
fn lettere(s: &mut Stato, dt: f32) -> fuoco::Mossa {
    if s.codice.is_some() || !s.giu.is_empty() {
        s.lettere = fuoco::Tasti::nuovi(); // cio' che e' premuto adesso sono cifre
        return Default::default();
    }
    let mut l = comando::Leve { tasti: crate::finestra::da_tastiera(), ..Default::default() };
    if s.pad && s.passo == Passo::Colori {
        (l.destra, l.grilletti) = crate::finestra::levette_da_tastiera();
    }
    let k = s.lettere.giro(&l, dt);
    s.da_lettere(k, dt)
}
azione!(FOTOGRAMMA, fotogramma, (_i: *mut c_void, _dt: *const f32, dialogo: usize) -> (), {
    // con la finestra aperta lo specchio puo' fermarsi: non e' chiuso
    let mut s = STATO.lock().unwrap();
    if s.skin != ui::SKIN {
        crate::GIRO.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }
    s.giri = s.giri.wrapping_add(1);
    if s.skin != ui::SKIN && s.giri % 8 == 0 {
        // lo specchio e' fermo: cio' che finisce di caricare adesso lo colora la finestra
        crate::applica_specchio(s.giri % 32 == 0);
    }
    if s.codice.is_some() || !s.giu.is_empty() {
        tasti::sto_scrivendo(); // finche' i tasti non sono stati lasciati
        s.digita(tastiera(), appunti);
    }
    let m = mouse::leggi();
    let voce = leggi(dialogo + 0xde8 + 0xd4) & 0xffff_ffff;
    if m.is_some() {
        controller(&mut s);
    }
    if s.pad {
        s.voce = voce; // la croce muove anche le voci del gioco, che qui non contano
    } else {
        s.segui(voce, m.map(|m| (m.x, m.y)));
        if let Some(m) = m {
            s.mouse(m);
        }
    }
    // rotella sulla lista
    topo::ascolta();
    let scatti = topo::scatti();
    if let Some(m) = m.filter(|_| scatti != 0) {
        s.lascia_controller(); // anche la rotella e' mouse
        let sulla_lista = m.x < fra(DIVISORE, s.t)[0];
        s.rotella(scatti, sulla_lista);
    }
    if let Some(q) = s.mosso {
        s.anima(q.elapsed().as_secs_f32());
    }
    if s.ridisegna {
        let mancanti = porta(dialogo + 0x120, "Skin", s.quadro());
        if std::mem::replace(&mut s.primo, false) {
            scrivi(&format!("[menu] finestra aperta, elementi non trovati {mancanti}, mouse {:?}", mouse::leggi()));
        }
        s.ridisegna = false;
    }
});

#[cfg(test)]
mod prove {
    use super::*;
    fn m(x: f32, y: f32, sinistro: bool, destro: bool) -> mouse::Mouse {
        mouse::Mouse { x, y, sinistro, destro }
    }
    /// Punto dentro una casella di una griglia, col selettore aperto.
    fn su(g: [[i32; 7]; 2], i: usize) -> (f32, f32) {
        let r = cella(g, i, 1.0);
        (r[0] + 5.0, r[1] + 5.0)
    }
    fn mezzo(r: [[i32; 4]; 2], t: f32) -> (f32, f32) {
        let r = fra(r, t);
        (r[0] + r[2] / 2.0, r[1] + r[3] / 2.0)
    }
    fn clic(s: &mut Stato, p: (f32, f32)) {
        s.mouse(m(p.0, p.1, true, false));
        s.mouse(m(0.0, 0.0, false, false));
    }
    #[test]
    fn selettore() {
        let mut s = STATO.lock().unwrap();
        // chiuso: dove starebbe il quadrato dei colori non c'e'; il tasto lo apre, e mentre si muove i clic non contano
        s.mouse(m(0.0, 0.0, false, false));
        assert_ne!(zona(false, 500.0, 400.0), Zona::Quadrato);
        clic(&mut s, mezzo(TASTO, 0.0));
        assert!(s.aperto && s.mosso.is_some() && s.ora.is_none());
        s.anima(DURATA / 2.0);
        assert_eq!(s.t, 0.5);
        clic(&mut s, mezzo(QUAD, 1.0));
        assert_eq!(s.ora, None);
        s.anima(DURATA);
        assert_eq!((s.t, s.mosso), (1.0, None));
        (s.sinistro, s.destro) = (true, true);
        // il clic che ha aperto la finestra non conta
        s.mouse(m(500.0, 400.0, true, false));
        assert_eq!(s.ora, None);
        s.mouse(m(500.0, 400.0, false, false));
        // angolo in alto a sinistra: rosso a meta' luminosita'; trascinando fuori resta nel bordo
        s.mouse(m(388.0, 344.0, true, false));
        assert_eq!(s.ora, Some([128, 0, 0]));
        s.mouse(m(0.0, 2000.0, true, false));
        assert_eq!(s.ora, Some([128, 128, 128]));
        s.mouse(m(0.0, 0.0, false, false));
        s.mouse(m(588.0, 670.0, true, false)); // barra a meta'
        assert_eq!(s.ora, Some([128, 128, 128]));
        s.mouse(m(0.0, 0.0, false, false));
        let prima = palette();
        let (x, y) = su(CASELLE, 0);
        s.mouse(m(x, y, false, true)); // destro sulla casella 0: la modifica
        assert_eq!(palette()[0], [128, 128, 128]);
        assert_eq!(palette()[1..], prima[1..]);
        let (x, y) = su(CASELLE, 9);
        s.mouse(m(x, y, true, false)); // casella 9: la usa
        assert_eq!(s.ora, Some(prima[9]));
        s.mouse(m(0.0, 0.0, false, false));
        clic(&mut s, mezzo(ORIGINALE, 1.0));
        assert_eq!(s.ora, None);
        s.mouse(m(0.0, 0.0, false, false));
        assert_eq!({ let (x, y) = mezzo(TUTTO, 1.0); zona(true, x, y) }, Zona::Tutto);
        let parte = |n: &str| parti::Parte::nuova(n, n);
        s.parti = vec![parte("a"), parte("b"), parte("c")];
        let scelta = |n: &str| parti::scelta("prova", &parte(n));
        s.segui(1, Some((200.0, 400.0))); // il mouse si muove sopra una voce: non basta
        assert_eq!(s.attiva, 0);
        s.segui(2, Some((200.0, 400.0))); // mouse fermo: e' la tastiera, giu' di una
        assert_eq!(s.attiva, 1);
        s.segui(1, None);
        s.segui(0, None);
        assert_eq!(s.attiva, 2);
        s.mouse(m(0.0, 0.0, false, false));
        let y = s.cima();
        s.mouse(m(200.0, y + 50.0, true, false)); // clic sulla seconda riga
        assert_eq!(s.attiva, 1);
        s.mouse(m(0.0, 0.0, false, false));
        // categorie: i tastini stanno nella colonna, ognuno mostra solo le sue sezioni
        let foglie = (0..12).map(|i| parti::Parte { gruppo: if i < 10 { 'V' } else { 'M' }, ..parte(&format!("p{i}")) }).chain([parti::Parte { gruppo: 'H', ..parte("capelli") }]).collect();
        let tre = std::mem::replace(&mut s.parti, parti::con_gruppi("Tutta la skin", &[('V', "Vestiti"), ('M', "Armatura"), ('H', "Capelli")], foglie));
        let t = s.tastini();
        assert_eq!(t.iter().map(|t| NOMI[t.1]).collect::<Vec<_>>(), ["Tutta la skin", "Vestiti", "Armatura", "Capelli"]);
        assert!(t.iter().all(|t| t.2[0] >= 74.0 && t.2[0] + t.2[2] <= 346.0) && t.windows(2).all(|w| w[1].2[1] > w[0].2[1] || w[1].2[0] > w[0].2[0] + w[0].2[2]));
        let nomi = |s: &Stato| s.voci().into_iter().map(|i| s.nome(i)).collect::<Vec<_>>();
        assert_eq!(nomi(&s).len(), 13);
        s.mouse(m(t[2].2[0] + 5.0, t[2].2[1] + 5.0, true, false));
        s.mouse(m(0.0, 0.0, false, false));
        assert_eq!((nomi(&s), s.nome(s.attiva)), (vec!["p10".into(), "p11".into()], "Armatura".into()));
        s.premi(1);
        s.rotella(-20, true); // in fondo, non oltre
        let fondo = 10 - s.posti();
        assert_eq!((nomi(&s).len(), s.scorri), (10, fondo));
        // chiudendo il selettore ci sono piu' righe: la lista non resta vuota in fondo
        (s.aperto, s.mosso) = (false, None);
        s.anima(1.0);
        assert!(s.posti() > 10 - fondo && s.scorri == 10usize.saturating_sub(s.posti()));
        s.aperto = true;
        s.anima(1.0);
        s.rotella(-20, true);
        let y = s.cima();
        s.mouse(m(200.0, y + 5.0, true, false));
        s.mouse(m(0.0, 0.0, false, false));
        assert_eq!(s.nome(s.attiva), format!("p{fondo}"));
        // tutti i nomi delle categorie hanno il loro tastino
        for v in [ui::sezioni()] {
            assert!(v.iter().filter(|p| p.apre.is_some() || p.gruppo == 'T').all(|p| NOMI.contains(&p.etichetta.as_str())));
        }
        // capelli aperti: le varianti diventano colori rapidi e cambiano solo loro
        s.skin = "prova rapidi".into();
        s.premi(3);
        let (x, y) = su(VARIANTI, 31);
        s.mouse(m(x, y, true, false));
        s.mouse(m(0.0, 0.0, false, false));
        assert_eq!(parti::di("prova rapidi"), [("capelli".to_string(), parti::CHIOME[31].1)].into());
        (s.dentro, s.scorri) = ('T', 0);
        s.parti = tre;
        // preset: salva i colori di adesso, li ritrova dopo averli cambiati
        s.skin = "prova".into();
        s.apri_parte(1);
        s.metti(Some([10, 20, 30]));
        s.mouse(m(0.0, 0.0, false, false));
        let due = su(PRESET, 1);
        s.mouse(m(due.0, due.1, false, true)); // destro sulla casella 2
        assert_eq!(preset::prendi("prova", 1), Some([("b".to_string(), [10, 20, 30])].into()));
        s.mouse(m(0.0, 0.0, false, false));
        s.metti(Some([200, 0, 0]));
        s.apri_parte(0);
        s.metti(Some([0, 200, 0]));
        let (x, y) = su(PRESET, 4);
        s.mouse(m(x, y, true, false)); // casella 5, vuota: non cambia niente
        assert_eq!(scelta("b"), Some([200, 0, 0]));
        s.mouse(m(0.0, 0.0, false, false));
        s.mouse(m(due.0, due.1, true, false));
        assert_eq!((scelta("a"), scelta("b"), s.ora), (None, Some([10, 20, 30]), None));
        s.mouse(m(0.0, 0.0, false, false));
        // colori usati: un clic li rimette su un'altra parte
        let (x, y) = su(USATI, 0);
        s.mouse(m(x, y, true, false));
        assert_eq!(scelta("a"), Some([10, 20, 30]));
        s.mouse(m(0.0, 0.0, false, false));
        // codice: si modifica quello presente (0A141E), un tasto tenuto premuto conta una volta
        let (x, y) = mezzo(CODICE, 1.0);
        s.mouse(m(x - 11.0 * 0.3, y, true, false)); // sulla terza cifra
        s.mouse(m(0.0, 0.0, false, false));
        assert_eq!((s.codice.clone().unwrap().as_str(), s.cursore), ("0A141E", 2));
        for k in [0x46, 0x39, 0x08, 0x37, 0x24, 0x31] {
            s.digita(vec![k], || None);
            s.digita(vec![k], || None);
            s.digita(vec![], || None);
        }
        assert_eq!((scelta("a"), s.codice.clone().unwrap().as_str(), s.cursore), (Some([0x1a, 0xf7, 0x1e]), "1AF71E", 1));
        s.digita(vec![0x0d], || None);
        assert_eq!(s.codice, None);
        s.mouse(m(x, y, true, false));
        s.mouse(m(0.0, 0.0, false, false));
        s.digita(vec![0x11, 0x56], || Some([1, 2, 3]));
        assert_eq!(scelta("a"), Some([1, 2, 3]));
        // originale e tutto originale
        let (x, y) = mezzo(ORIGINALE, 1.0);
        s.mouse(m(x, y, true, false));
        assert_eq!((scelta("a"), scelta("b"), s.ora), (None, Some([10, 20, 30]), None));
        s.mouse(m(0.0, 0.0, false, false));
        let (x, y) = mezzo(TUTTO, 1.0);
        s.mouse(m(x, y, true, false));
        assert_eq!(scelta("b"), None);
        s.mouse(m(0.0, 0.0, false, false));
    }
    /// Col controller si arriva dappertutto, col selettore chiuso e aperto.
    #[test]
    fn controller_dappertutto() {
        use fuoco::*;
        let mut s = STATO.lock().unwrap();
        let salvo = (std::mem::take(&mut s.skin), std::mem::take(&mut s.parti), s.dentro);
        let parte = |n: &str| parti::Parte::nuova(n, n);
        s.skin = "prova controller".into();
        let foglie = (0..20).map(|i| parti::Parte { gruppo: ['V', 'M', 'H'][i % 3], ..parte(&format!("k{i}")) }).collect();
        s.parti = parti::con_gruppi("Tutta la skin", &[('V', "Vestiti"), ('M', "Armatura"), ('H', "Capelli")], foglie);
        (s.dentro, s.scorri, s.sotto, s.zona, s.pad) = ('T', 0, None, Zona::Niente, false);
        let palette_prima = palette();
        let premi = |s: &mut Stato, t: u32| s.controller(Mossa { tasti: t, ..Default::default() }, 0.02);
        let qui = |s: &Stato| (s.passo, s.sotto, s.zona, s.attiva, s.scorri);
        for aperto in [false, true] {
            (s.aperto, s.mosso) = (aperto, None);
            s.anima(1.0);
            s.pad = true;
            // in ogni passo la croce arriva dappertutto e non ne esce mai
            for passo in [Passo::Categorie, Passo::Parti, Passo::Colori] {
                s.dentro = 'T';
                s.apri_parte(0);
                s.vai(passo);
                let (mut viste, mut coda) = (vec![], vec![qui(&s)]);
                while let Some(x) = coda.pop() {
                    if viste.contains(&x) {
                        continue;
                    }
                    viste.push(x);
                    for v in [SU, GIU, SINISTRA, DESTRA] {
                        (s.passo, s.sotto, s.zona, s.attiva, s.scorri) = x;
                        s.dentro = if passo == Passo::Categorie { s.parti[x.3].gruppo } else { 'T' };
                        premi(&mut s, v);
                        assert_eq!(s.passo, passo);
                        assert_eq!(passo == Passo::Colori, s.sotto.is_none(), "{passo:?} {:?}", s.sotto);
                        coda.push(qui(&s));
                    }
                }
                let voce = |n: usize| viste.iter().any(|x| x.1 == Some(n));
                match passo {
                    Passo::Categorie => assert!((0..4).all(voce) && !voce(4)),
                    Passo::Parti => assert!((4..25).all(voce) && !(0..4).any(voce) && !voce(25)),
                    Passo::Colori => {
                        for z in (0..32).map(Zona::Variante).chain((0..preset::QUANTI).map(Zona::Preset)).chain((0..16).map(Zona::Casella)).chain([Zona::Selettore, Zona::Originale, Zona::Tutto]) {
                            assert!(viste.iter().any(|x| x.2 == z), "{aperto} {z:?}");
                        }
                    }
                }
            }
        }
        // si parte dal mouse: il primo tasto accende il riquadro sulle categorie e lo sposta
        (s.aperto, s.mosso, s.pad, s.dentro) = (false, None, false, 'T');
        s.anima(1.0);
        s.apri_parte(0);
        assert_eq!(s.voci().len(), 20);
        premi(&mut s, DESTRA);
        assert!(s.pad && s.passo == Passo::Categorie && s.dentro == 'V' && s.sotto == Some(1));
        // la prima categoria e' gia' "tutta la skin" e resta scritta cosi'
        assert_eq!(s.nome_riga(0), "Tutta la skin");
        // X, Y e levetta non fanno niente finche' non si e' ai colori
        premi(&mut s, X | Y);
        assert!(s.passo == Passo::Categorie && s.mosso.is_none());
        // A: la lista, con la categoria intera per prima
        premi(&mut s, A);
        assert_eq!((s.passo, s.sotto, s.nome(s.attiva)), (Passo::Parti, Some(4), "Vestiti".into()));
        assert!(s.quadro().0.iter().any(|e| e.nome == "R0" && e.testo.as_deref() == Some("Tutto: vestiti")));
        premi(&mut s, GIU);
        premi(&mut s, GIU);
        assert_eq!((s.sotto, s.nome(s.attiva)), (Some(6), "k3".into()));
        premi(&mut s, SINISTRA);
        assert_eq!(s.sotto, Some(6));
        // A: i colori; B torna alla stessa parte, poi alla categoria
        premi(&mut s, A);
        assert_eq!((s.passo, s.sotto, s.zona), (Passo::Colori, None, Zona::Casella(0)));
        premi(&mut s, DESTRA);
        premi(&mut s, A);
        assert_eq!((parti::scelta("prova controller", &parte("k3")), s.ora), (Some(palette()[1]), Some(palette()[1])));
        premi(&mut s, B);
        assert_eq!((s.passo, s.sotto, s.nome(s.attiva)), (Passo::Parti, Some(6), "k3".into()));
        premi(&mut s, LB);
        assert_eq!((s.passo, s.sotto, s.dentro, s.nome(s.attiva)), (Passo::Categorie, Some(1), 'V', "Vestiti".into()));
        premi(&mut s, B);
        assert_eq!(s.passo, Passo::Categorie);
        // categoria con una sezione sola: si va dritti ai colori e si torna alla categoria
        let intere = std::mem::replace(&mut s.parti, vec![]);
        s.parti = parti::con_gruppi("Tutta la skin", &[('V', "Vestiti"), ('H', "Capelli")], vec![parti::Parte { gruppo: 'V', ..parte("a") }, parti::Parte { gruppo: 'V', ..parte("b") }, parti::Parte { gruppo: 'H', ..parte("c") }]);
        if let Some(n) = s.tastini().iter().position(|x| s.parti[x.0].gruppo == 'H') {
            s.premi(n);
            s.vai(Passo::Categorie);
            premi(&mut s, A);
            assert_eq!(s.passo, Passo::Colori);
            premi(&mut s, B);
            assert_eq!((s.passo, s.sotto), (Passo::Categorie, Some(n)));
        }
        // la rotella: poche voci, cambia quella scelta e solo col puntatore sulla lista
        s.lascia_controller();
        s.premi(1);
        let nome = |s: &Stato| s.nome(s.attiva);
        s.rotella(1, true);
        assert_eq!(nome(&s), "Vestiti");
        s.rotella(-1, false);
        assert_eq!(nome(&s), "Vestiti");
        s.rotella(-1, true);
        assert_eq!(nome(&s), "a");
        s.rotella(-5, true);
        assert_eq!(nome(&s), "b");
        s.rotella(1, true);
        assert_eq!(nome(&s), "a");
        s.pad = true;
        s.parti = intere;
        s.dentro = 'V';
        s.vai(Passo::Categorie);
        premi(&mut s, A);
        premi(&mut s, GIU);
        premi(&mut s, GIU);
        // X salva il colore nella casella
        premi(&mut s, A);
        premi(&mut s, X);
        assert_eq!((s.nome(s.attiva), palette()[0]), ("k3".into(), palette_prima[1]));
        cambia(0, palette_prima[0]);
        // levetta destra: prima apre il selettore, poi muove la tinta; mentre si apre non conta niente
        let leva = Mossa { colore: [1.0, 0.0], luce: 1.0, ..Default::default() };
        s.controller(leva, 0.02);
        assert!(s.aperto && s.mosso.is_some());
        let prima = s.hsv;
        s.controller(leva, 0.02);
        assert_eq!(s.hsv, prima);
        s.anima(1.0);
        s.controller(leva, 0.05);
        assert!(s.hsv.0 > prima.0 && s.hsv.2 >= prima.2 && s.ora == Some(da_hsv(s.hsv.0, s.hsv.1, s.hsv.2)));
        premi(&mut s, Y);
        assert!(!s.aperto);
        s.anima(1.0);
        assert!(s.guida().starts_with("A: usa"));
        // la guida sta nella sua riga (310 punti, carattere alto 14) anche coi nomi lunghi dei tasti
        let dove = s.zona;
        for (p, z) in [(Passo::Categorie, Zona::Niente), (Passo::Parti, Zona::Niente)].into_iter().chain([Zona::Selettore, Zona::Casella(0), Zona::Preset(0), Zona::Usato(0)].map(|z| (Passo::Colori, z))) {
            (s.ps, s.passo, s.zona) = (true, p, z);
            let largo: f32 = s.guida().chars().map(|c| if c.is_uppercase() { 0.62 } else if " il:".contains(c) { 0.26 } else { 0.49 }).sum();
            assert!(largo * 14.0 < 306.0, "{} {}", s.guida(), largo * 14.0);
        }
        (s.ps, s.zona) = (false, dove);
        // il mouse riprende il comando
        s.lascia_controller();
        assert!(!s.pad && s.sotto.is_none() && s.zona == Zona::Niente && s.guida().starts_with("Clic"));
        parti::sostituisci("prova controller", &Default::default());
        (s.skin, s.parti, s.dentro) = salvo;
        (s.aperto, s.mosso, s.t, s.scorri, s.attiva, s.ora, s.hsv) = (false, None, 0.0, 0, 0, None, SPENTO);
        (s.sinistro, s.destro) = (true, true);
        s.avviso.clear();
    }
    fn di_prova(s: &mut Stato, skin: &str) {
        let parte = |n: &str| parti::Parte::nuova(n, n);
        s.skin = skin.into();
        let foglie = (0..20).map(|i| parti::Parte { gruppo: ['V', 'M', 'H'][i % 3], ..parte(&format!("k{i}")) }).collect();
        s.parti = parti::con_gruppi("Tutta la skin", &[('V', "Vestiti"), ('M', "Armatura"), ('H', "Capelli")], foglie);
        (s.dentro, s.scorri, s.sotto, s.zona, s.pad, s.tastiera, s.codice) = ('T', 0, None, Zona::Niente, false, false, None);
        (s.aperto, s.mosso, s.t, s.sinistro, s.destro, s.presa) = (false, None, 0.0, true, true, Zona::Niente);
        s.avviso.clear();
        s.giu.clear();
        s.apri_parte(0);
    }
    /// Tutto con la sola tastiera: parte, colore, codice, selettore, e indietro un passo alla volta.
    #[test]
    fn tastiera_sola() {
        use fuoco::*;
        let mut s = STATO.lock().unwrap();
        di_prova(&mut s, "prova tastiera");
        let premi = |s: &mut Stato, t: u32| s.da_lettere(Mossa { tasti: t, ..Default::default() }, 0.02);
        // col mouse Q resta del gioco, che chiude; i tasti senza uso non accendono niente
        premi(&mut s, B);
        premi(&mut s, LB);
        assert!(!s.pad);
        // si continua dalla parte scelta col mouse
        let n = s.tastini().len() + 2;
        s.premi(n);
        let k = s.nome(s.attiva);
        premi(&mut s, GIU);
        assert!(s.pad && s.tastiera && s.passo == Passo::Parti && s.nome(s.attiva) != k);
        premi(&mut s, A);
        assert_eq!((s.passo, s.zona), (Passo::Colori, Zona::Casella(0)));
        assert!(s.guida().starts_with("F: usa   4: salva qui   Q"), "{}", s.guida());
        premi(&mut s, A);
        assert_eq!(s.ora, Some(palette()[0]));
        assert!(s.mete().iter().any(|m| m.1 == Zona::Codice));
        s.zona = Zona::Codice;
        premi(&mut s, A);
        assert!(s.codice.is_some() && s.cursore == 6);
        s.digita(vec![0x24], || None);
        s.digita(vec![], || None);
        s.digita(vec![0x46], || None);
        s.digita(vec![], || None);
        assert_eq!(s.ora.unwrap()[0] >> 4, 15);
        s.digita(vec![0x0d], || None);
        assert!(s.codice.is_none() && s.pad && s.zona == Zona::Codice);
        // il controller prende il posto della tastiera senza perdere il punto, ma il codice non lo scrive
        s.passa_a(false);
        assert!(s.pad && s.zona == Zona::Casella(0) && !s.mete().iter().any(|m| m.1 == Zona::Codice));
        s.passa_a(true);
        // la tinta con W A S D: prima si apre il selettore
        s.da_lettere(Mossa { colore: [1.0, 0.0], ..Default::default() }, 0.02);
        assert!(s.aperto);
        s.anima(1.0);
        let prima = s.hsv;
        s.da_lettere(Mossa { colore: [1.0, 0.0], ..Default::default() }, 0.02);
        assert!(s.hsv != prima || prima.0 > 0.99);
        // colori usati: il riquadro resta sul colore scelto anche se la lista cambia ordine
        let v = s.voci();
        for (i, c) in [(1, [1, 1, 1]), (2, [2, 2, 2]), (3, [2, 2, 2]), (4, [1, 1, 1])] {
            s.apri_parte(v[i]);
            s.metti(Some(c));
        }
        for giro in 0..2 {
            s.apri_parte(v[6 + giro]);
            s.passo = Passo::Colori;
            s.sotto = None;
            let k = parti::usati(&s.skin).iter().position(|x| *x == [2, 2, 2]).unwrap();
            s.zona = Zona::Usato(k);
            premi(&mut s, A);
            let Zona::Usato(k) = s.zona else { panic!() };
            assert_eq!(parti::usati(&s.skin)[k], [2, 2, 2]);
        }
        premi(&mut s, B);
        assert_eq!(s.passo, Passo::Parti);
        premi(&mut s, B);
        assert_eq!(s.passo, Passo::Categorie);
        for t in [false, true] {
            for (p, z) in [(Passo::Parti, Zona::Niente), (Passo::Categorie, Zona::Niente)].into_iter().chain([Zona::Selettore, Zona::Casella(0), Zona::Usato(0), Zona::Codice].map(|z| (Passo::Colori, z))) {
                (s.aperto, s.passo, s.zona) = (t, p, z);
                let largo: f32 = s.guida().chars().map(|c| if c.is_uppercase() { 0.62 } else if " il:".contains(c) { 0.26 } else { 0.49 }).sum();
                assert!(largo * 14.0 < 306.0, "{}", s.guida());
            }
        }
        parti::sostituisci("prova tastiera", &Default::default());
        di_prova(&mut s, "");
        s.parti.clear();
    }
    /// Mosse a caso con mouse, tastiera e controller mescolati: niente si rompe e il riquadro sta sempre su qualcosa.
    #[test]
    fn mosse_a_caso() {
        let mut s = STATO.lock().unwrap();
        let prima = palette();
        let mut n = 0x1234_5678_9abc_def1u64;
        let mut caso = move |k: usize| {
            n ^= n << 13;
            n ^= n >> 7;
            n ^= n << 17;
            (n >> 20) as usize % k
        };
        for giro in 0..40 {
            di_prova(&mut s, "prova caso");
            if giro % 4 == 3 {
                s.parti = parti::da_nomi(&["BD_M_5270_a", "BD_M_5270_cloak_a", "WP_A_5270_a"]);
                s.apri_parte(0);
            } else if giro % 4 == 2 {
                (s.skin, s.parti) = (ui::SKIN.into(), ui::sezioni());
                s.apri_parte(0);
            }
            for _ in 0..600 {
                match caso(10) {
                    0..=3 => {
                        let m = fuoco::Mossa { tasti: 1 << [0, 1, 2, 3, 4, 8, 9, 10, 11][caso(9)], ..Default::default() };
                        if caso(2) == 0 {
                            s.da_lettere(m, 0.02);
                        } else {
                            s.passa_a(false);
                            s.controller(m, 0.02);
                        }
                    }
                    4 => {
                        let m = fuoco::Mossa { colore: [caso(3) as f32 - 1.0, caso(3) as f32 - 1.0], luce: caso(3) as f32 - 1.0, ..Default::default() };
                        s.da_lettere(m, 0.05);
                    }
                    5 | 6 => {
                        s.lascia_controller();
                        let (x, y) = (caso(1300) as f32, 180.0 + caso(780) as f32);
                        let destro = caso(6) == 0;
                        s.mouse(m(x, y, !destro, destro));
                        if caso(3) == 0 {
                            s.mouse(m(caso(1300) as f32, caso(1080) as f32, !destro, destro));
                        }
                        s.mouse(m(x, y, false, false));
                    }
                    7 => {
                        s.lascia_controller();
                        s.rotella(caso(7) as i32 - 3, caso(2) == 0);
                    }
                    8 if s.codice.is_some() => {
                        let k = [0x08, 0x0d, 0x1b, 0x23, 0x24, 0x25, 0x27, 0x2e, 0x30, 0x46, 0x61, 0x41][caso(12)];
                        s.digita(vec![k], || None);
                        s.digita(vec![], || None);
                    }
                    8 => {
                        let v = caso(8);
                        if !s.pad {
                            s.segui(v, None);
                        }
                    }
                    _ => {
                        if s.mosso.is_some() {
                            s.anima(if caso(2) == 0 { 0.05 } else { 1.0 });
                        }
                    }
                }
                let q = s.quadro();
                let nomi: std::collections::HashSet<&str> = q.0.iter().map(|e| e.nome.as_str()).collect();
                assert_eq!(nomi.len(), q.0.len());
                assert!(q.0.iter().all(|e| e.x.is_finite() && e.y.is_finite() && e.sx.is_finite() && e.sy.is_finite()));
                let voci = s.voci();
                assert!(s.attiva < s.parti.len() && s.scorri < voci.len().max(1));
                if let Some(t) = &s.codice {
                    assert!(s.cursore <= t.len() && t.len() <= 6);
                }
                if s.pad && s.mosso.is_none() {
                    match s.passo {
                        Passo::Parti => {
                            let k = s.sotto.unwrap() - s.tastini().len();
                            assert!(voci[k] == s.attiva && k >= s.scorri && k < s.scorri + s.posti(), "riga {k} {} {}", s.scorri, s.posti());
                        }
                        Passo::Categorie => assert!(s.sotto.unwrap() < s.tastini().len()),
                        Passo::Colori => assert!(s.sotto.is_none() && (matches!(s.zona, Zona::Usato(_)) || s.mete().iter().any(|m| m.1 == s.zona)), "{:?}", s.zona),
                    }
                }
                let p = &s.parti[s.attiva];
                let vera = if s.skin == ui::SKIN { ui::effettivo(p) } else { parti::scelta(&s.skin, p) };
                assert_eq!(s.ora, vera, "il riquadro del colore dice il falso su {}", s.nome(s.attiva));
            }
        }
        for (i, c) in prima.into_iter().enumerate() {
            cambia(i, c);
        }
        parti::sostituisci(ui::SKIN, &Default::default());
        parti::sostituisci("prova caso", &Default::default());
        di_prova(&mut s, "");
        s.parti.clear();
    }
    /// Le sezioni non si coprono mai, ne' col selettore chiuso ne' aperto, e stanno dentro la finestra.
    #[test]
    fn sezioni_separate() {
        for (s, t) in [(0, 0.0), (1, 1.0)] {
            let griglia = |g: [[i32; 7]; 2], n: usize| {
                let (a, b) = (cella(g, 0, t), cella(g, n - 1, t));
                [a[0], a[1], b[0] + b[2] - a[0], b[1] + b[3] - a[1]]
            };
            let [x, w, _, fondo] = fra(RIGHE, t);
            let y = fra(TASTINI, t)[1];
            let mut v = vec![[x, y, w + 9.0, fondo - y], griglia(CASELLE, 16), griglia(USATI, 16), griglia(PRESET, 8), griglia(VARIANTI, 32), fra(DOPO, t), fra(CODICE, t), fra(ORIGINALE, t), fra(TUTTO, t)];
            if s == 1 {
                v.extend([fra(QUAD, t), fra(BARRA, t), fra(PRIMA, t)]);
            }
            let p = fra(PANNELLO, t);
            for (i, a) in v.iter().enumerate() {
                assert!(a[0] >= p[0] + 12.0 && a[0] + a[2] <= p[0] + p[2] - 12.0 && a[1] >= p[1] && a[1] + a[3] <= 926.0, "{s} {i} {a:?}");
                for b in &v[i + 1..] {
                    assert!(a[0] + a[2] <= b[0] || b[0] + b[2] <= a[0] || a[1] + a[3] <= b[1] || b[1] + b[3] <= a[1], "{s} {a:?} {b:?}");
                }
            }
        }
    }
    /// ANTEPRIMA = cartella: scrive com'e' la schermata, per disegnarla fuori dal gioco con strumenti/vedi.py.
    #[test]
    fn anteprima() {
        let Ok(dove) = std::env::var("ANTEPRIMA") else { return };
        let mut s = STATO.lock().unwrap();
        let foglie = ["Cappuccio", "Gonna di stoffa", "Maniche di stoffa", "Mantello", "Busto", "Cintura", "Colletto", "Maniche di cuoio", "Guanti", "Stivali", "Volto", "Sopracciglia", "Ciglia", "Faretra", "Frecce", "Arma 1"];
        let foglie = foglie.iter().enumerate().map(|(i, n)| parti::Parte { gruppo: ['V', 'C', 'P', 'H', 'A'][(i / 4).min(4)], ..parti::Parte::nuova(n, n) }).collect();
        s.skin = "anteprima".into();
        s.parti = parti::con_gruppi("Tutta la skin", &[('V', "Vestiti"), ('C', "Cuoio"), ('P', "Pelle"), ('H', "Capelli"), ('A', "Armi")], foglie);
        s.dentro = 'T';
        for (i, c) in [[140, 30, 36], [226, 214, 190], [60, 58, 52], [217, 31, 26]].into_iter().enumerate() {
            s.apri_parte(8 + i);
            s.metti(Some(c));
        }
        s.salva_preset(0);
        s.avviso.clear();
        for (nome, skin, t) in [("controller", "anteprima", 0.0), ("chiuso", "anteprima", 0.0), ("meta", "anteprima", 0.75), ("aperto", "anteprima", 1.0), ("interfaccia", ui::SKIN, 0.0)] {
            if skin == ui::SKIN {
                (s.skin, s.parti) = (skin.into(), ui::sezioni());
                s.apri_parte(0);
            }
            (s.t, s.aperto, s.scorri) = (t, t > 0.0, 0);
            s.sotto = Some(s.tastini().len() + 1);
            s.passo = Passo::Colori;
            s.zona = if t < 0.5 { Zona::Selettore } else { Zona::Usato(1) };
            s.pad = nome == "controller";
            if s.pad {
                (s.sotto, s.zona) = (None, Zona::Casella(3));
            }
            let righe: Vec<String> = s.quadro().0.iter().map(|e| format!("{}\t{}\t{}\t{}\t{}\t{}\t{}", e.nome, e.x, e.y, e.sx, e.sy, e.colore.map_or(String::new(), hex), e.testo.clone().unwrap_or("\u{1}".into()))).collect();
            std::fs::write(format!("{dove}/quadro_{nome}.txt"), righe.join("\n")).unwrap();
        }
    }
}
