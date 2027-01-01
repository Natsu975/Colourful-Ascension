//! Sottosezione del tasto 2: una finestra del gioco (la sua lista di comandi) con la nostra schermata 01_071_SkinEditor.
//! A sinistra le parti della skin, accanto il selettore di colore.
use crate::{azione, colore::*, comando, effetti, fuoco, gioco::*, icone, indietro, misure::*, moto::{Modo, Moto}, mouse, parti, preset, scena::Pezzo, scrivi, suoni::{self, Suono}, tasti, topo, ui, vesti};
use crate::finestra::RB;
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
    /// I tasti sopra la finestra che aprono e chiudono il selettore di colore e il muro delle palette.
    Selettore,
    Palette,
    /// Quanto e' lucido il pezzo.
    Lucida,
}
/// Le tre viste della finestra: quella di sempre, col selettore di colore aperto, con le palette aperte.
const BASE: usize = 0;
const SELETTORE: usize = 1;
const PALETTE: usize = 2;
/// Quanto conta ogni vista: mentre si passa dall'una all'altra le misure stanno a meta' strada.
type Posa = [f32; 3];
const FERMA: [Posa; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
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
    /// Vista di adesso e quella di prima, momento dell'ultimo passaggio e punto dell'animazione.
    vista: usize,
    da: usize,
    mosso: Option<Instant>,
    /// Le animazioni, e quando e' passato l'ultimo fotogramma.
    moto: Moto,
    passato: Option<Instant>,
    posa: Posa,
    /// Ultima palette usata, con la categoria a cui era destinata.
    usata: Option<(char, usize)>,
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
    /// Da che passo si sono aperte le palette col controller: chiudendole si torna li'.
    ritorno: Option<Passo>,
    /// Il riquadro e' dentro al quadrato dei colori: le direzioni muovono la tinta finche' non si preme A o B.
    nel_quadrato: bool,
}
/// Posizione del selettore quando la parte e' originale: luminosita' a meta'.
const SPENTO: (f32, f32, f32) = (0.0, 0.0, 0.5);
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
    vista: BASE,
    da: BASE,
    mosso: None,
    moto: Moto::nuovo(),
    passato: None,
    posa: FERMA[BASE],
    usata: None,
    zona: Zona::Niente,
    pad: false,
    tastiera: false,
    passo: Passo::Categorie,
    tasti: fuoco::Tasti::nuovi(),
    lettere: fuoco::Tasti::nuovi(),
    nascosta: false,
    ps: false,
    ritorno: None,
    nel_quadrato: false,
});

/// Durata del passaggio da una vista all'altra, in secondi.
const DURATA: f32 = 0.18;
pub type Riquadro = [f32; 4];
/// Misura fra le tre viste.
fn fra<const N: usize>(v: [[i32; N]; 3], p: Posa) -> [f32; N] {
    std::array::from_fn(|i| (0..3).map(|k| v[k][i] as f32 * p[k]).sum())
}
/// Riquadro della casella `i` di una griglia: le colonne possono cambiare, quindi ognuna va dal suo posto al suo posto.
fn cella(g: [[i32; 7]; 3], i: usize, p: Posa) -> Riquadro {
    fra(g.map(|[x, y, dx, dy, colonne, w, h]| [x + dx * (i as i32 % colonne), y + dy * (i as i32 / colonne), w, h]), p)
}
fn in_riquadro(r: Riquadro, m: f32, x: f32, y: f32) -> bool {
    x >= r[0] - m && x < r[0] + r[2] + m && y >= r[1] - m && y < r[1] + r[3] + m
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
    /// Con le palette aperte restano solo quelli che cambiano cosa si puo' scegliere: tutta la skin, pelle e capelli.
    fn tastini(&self) -> Vec<(usize, usize, Riquadro)> {
        let resta = |i: usize| i == 0 || "PH".contains(self.parti[i].gruppo);
        let quali: Vec<_> = self.parti.iter().enumerate().filter(|(i, p)| *i == 0 || p.apre.is_some()).filter_map(|(i, p)| Some((i, NOMI.iter().position(|n| *n == p.etichetta)?))).collect();
        let fila = |vista: usize| {
            let [x0, y0, largo, passo, alto] = TASTINI[vista];
            let (mut x, mut y) = (x0, y0);
            quali.iter().map(|(i, n)| {
                if vista == PALETTE && !resta(*i) {
                    return [x, y, LARGHI[*n], alto];
                }
                if x + LARGHI[*n] > x0 + largo {
                    (x, y) = (x0, y + passo);
                }
                x += LARGHI[*n] + 6;
                [x - LARGHI[*n] - 6, y, LARGHI[*n], alto]
            }).collect::<Vec<_>>()
        };
        let [a, b, c] = [fila(BASE), fila(SELETTORE), fila(PALETTE)];
        (0..quali.len()).filter(|k| self.vista != PALETTE || resta(quali[*k].0)).map(|k| (quali[k].0, quali[k].1, fra([a[k], b[k], c[k]], self.posa))).collect()
    }
    /// Pulsanti, barre e caselle della vista di adesso: cosa sono, dove stanno e di quanto si puo' sbagliare la mira.
    fn zone(&self) -> Vec<(Zona, Riquadro, f32)> {
        let (p, palette) = (FERMA[self.vista], self.vista == PALETTE);
        let mut v = vec![(Zona::Selettore, fra(TASTO, p), 0.0), (Zona::Palette, fra(TASTOP, p), 0.0), (Zona::Tutto, fra(TUTTO, p), 0.0)];
        if self.vista == SELETTORE {
            v.push((Zona::Quadrato, fra(QUAD, p), 6.0));
        }
        if self.un_originale() {
            v.push((Zona::Originale, fra(ORIGINALE, p), 0.0));
        }
        if !palette {
            v.extend([(Zona::Barra, fra(BARRA, p), 5.0), (Zona::Codice, fra(CODICE, p), 0.0)]);
            if self.skin != ui::SKIN {
                v.push((Zona::Lucida, fra(LUCIDA, p), 5.0));
            }
            v.extend((0..16).map(|i| (Zona::Usato(i), cella(USATI, i, p), 1.0)));
            v.extend((0..16).map(|i| (Zona::Casella(i), cella(CASELLE, i, p), 1.0)));
        } else {
            v.extend((0..self.quante_varianti()).map(|i| (Zona::Variante(i), self.variante(i, p), 1.0)));
        }
        v.extend((0..preset::QUANTI).map(|i| (Zona::Preset(i), cella(PRESET, i, p), 1.0)));
        v
    }
    fn zona_a(&self, x: f32, y: f32) -> Zona {
        self.zone().into_iter().find(|(_, r, m)| in_riquadro(*r, *m, x, y)).map_or(Zona::Niente, |z| z.0)
    }
    /// Con le palette di tutta la skin c'e' solo «Tutto originale»: la voce scelta nella lista non si vede.
    fn un_originale(&self) -> bool {
        self.vista != PALETTE || self.rapidi().is_some()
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
        let [_, y, _, passo, _] = fra(TASTINI, self.posa);
        self.tastini().last().map_or(y, |t| t.2[1] + passo) + 8.0
    }
    /// Quante righe ci stanno.
    fn posti(&self) -> usize {
        let [_, _, passo, fondo] = fra(RIGHE, self.posa);
        (((fondo - self.cima()) / passo) as usize).clamp(1, QUANTE)
    }
    fn riga(&self, k: usize) -> Riquadro {
        let [x, w, passo, _] = fra(RIGHE, self.posa);
        [x, self.cima() + passo * k as f32, w, passo]
    }
    /// Apre il selettore o le palette, o li chiude se sono gia' aperti; le altre sezioni si spostano un po' per volta.
    fn apri(&mut self, vista: usize) {
        (self.da, self.vista) = (self.vista, if self.vista == vista { BASE } else { vista });
        self.mosso = Some(Instant::now());
        self.presa = Zona::Niente;
        self.codice = None;
        self.ridisegna = true;
        if self.pad {
            // col riquadro si arriva subito alle palette, e chiudendole si torna al loro tasto o al passo di prima
            let prima = std::mem::replace(&mut self.passo, Passo::Colori);
            let ritorno = std::mem::replace(&mut self.ritorno, Some(prima).filter(|p| self.vista == PALETTE && *p != Passo::Colori));
            self.sotto = None;
            if self.vista == PALETTE {
                self.zona = Zona::Variante(self.in_uso().unwrap_or(0));
            } else if self.vista == SELETTORE {
                self.zona = Zona::Quadrato; // si e' aperto per scegliere la tinta
            } else if self.da == SELETTORE && self.zona == Zona::Quadrato {
                self.zona = Zona::Selettore;
            } else if self.da == PALETTE {
                self.zona = if self.vista == BASE { Zona::Palette } else { Zona::Selettore };
                if let Some(p) = ritorno.filter(|_| self.vista == BASE) {
                    // nelle palette si puo' essere passati a una categoria con una sezione sola: li' la lista non serve
                    self.vai(if self.voci().len() > 1 { p } else { Passo::Categorie });
                }
            }
        } else {
            self.sotto = None;
        }
        scrivi(&format!("[menu] vista {}", ["di sempre", "selettore", "palette"][self.vista]));
    }
    /// Quello che serve alle animazioni: trascinando o cambiando vista tutto segue subito.
    fn modo(&self) -> Modo {
        Modo { subito: self.mosso.is_some() || self.nel_quadrato || matches!(self.presa, Zona::Quadrato | Zona::Barra | Zona::Lucida), pad: self.pad, scorri: self.scorri, gruppo: self.dentro }
    }
    fn anima(&mut self, passati: f32) {
        let k = (passati / DURATA).clamp(0.0, 1.0);
        let k = k * k * (3.0 - 2.0 * k);
        self.posa = std::array::from_fn(|i| FERMA[self.da][i] * (1.0 - k) + FERMA[self.vista][i] * k);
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
        let quante = if self.vista == PALETTE { 0 } else { self.voci().len().saturating_sub(self.scorri).min(self.posti()) };
        (0..quante).find(|k| in_riquadro(self.riga(*k), 0.0, mx, my)).map(|k| t.len() + self.scorri + k)
    }
    /// Scorre la lista. Se ci sta tutta non c'e' niente da scorrere: col puntatore sopra cambia la voce scelta.
    fn rotella(&mut self, scatti: i32, sulla_lista: bool) {
        if self.vista == PALETTE {
            return; // la lista non si vede
        }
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
        self.hsv = self.ora.or(self.suo()).map_or(SPENTO, in_hsv);
        self.presa = Zona::Niente;
        self.ridisegna = true;
    }
    /// Il colore che la parte ha nel gioco, se si conosce.
    fn suo(&self) -> Option<Rgb> {
        self.parti.get(self.attiva).filter(|_| self.skin != ui::SKIN).and_then(parti::originale)
    }
    /// Schiarisce o scurisce il colore di adesso; una parte originale parte dal colore che ha davvero.
    fn schiarisci(&mut self, v: f32) {
        self.ridisegna = true;
        if self.ora.is_none() && self.suo().is_none() {
            self.avviso = "Prima scegli un colore".into();
            suoni::nega();
            return;
        }
        self.hsv.2 = v.clamp(0.0, 1.0);
        self.metti(Some(da_hsv(self.hsv.0, self.hsv.1, self.hsv.2)));
    }
    /// Quanto e' piu' lucida o piu' opaca la parte, da -1 a 1, a passi del 5%.
    fn lucida(&mut self, quanto: f32) {
        let Some(p) = self.parti.get(self.attiva).filter(|_| self.skin != ui::SKIN) else { return };
        let v = if quanto.abs() < 0.06 { 0.0 } else { (quanto.clamp(-1.0, 1.0) * 20.0).round() / 20.0 };
        let (ora, si) = parti::lucidita(&self.skin, p);
        self.ridisegna = true;
        if !si {
            suoni::nega();
        }
        self.avviso = match (v * 100.0).round() as i32 {
            _ if !si => "Questo pezzo non ha riflessi da cambiare".into(),
            0 => "Riflessi originali".into(),
            n if n > 0 => format!("Più lucido: {n}%"),
            n => format!("Più opaco: {}%", -n),
        };
        if si && ora.is_none_or(|x| (x - v).abs() > 0.01) {
            parti::scegli_lucidita(&self.skin, p, v);
            self.applica();
        }
    }
    fn metti(&mut self, c: Option<Rgb>) {
        self.ridisegna = true;
        if self.ora != c {
            self.ora = c;
            self.colora_parte(c);
        }
    }
    fn colora_parte(&mut self, c: Option<Rgb>) {
        self.usata = None;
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
            suoni::nega();
            return;
        };
        parti::sostituisci(&self.skin, &c);
        self.usata = None;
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
        if voce != prima && fermo && self.vista != PALETTE {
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
            Zona::Selettore => self.apri(SELETTORE),
            Zona::Palette => self.apri(PALETTE),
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
                self.usata = Some((self.per_chi(), i));
                self.avviso = format!("{} in uso", self.nome_variante(i));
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
                if self.vista == PALETTE {
                    self.premi(self.categoria()); // tutta la pelle o tutti i capelli, non la voce rimasta scelta nella lista
                }
                if let Some(p) = self.parti.get(self.attiva).filter(|_| self.skin != ui::SKIN) {
                    parti::scegli_lucidita(&self.skin, p, 0.0);
                }
                self.colora_parte(None);
                self.ora = None;
                self.apri_parte(self.attiva);
                self.avviso = "Colore originale".into();
                scrivi("[menu] originale");
            }
            Zona::Tutto => {
                parti::sostituisci(&self.skin, &Default::default());
                self.usata = None;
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
    /// Con le palette aperte la lista non c'e' e ai tastini si arriva da qui. Dalle categorie si sale ai due tasti in alto.
    fn mete(&self) -> Vec<(Option<usize>, Zona, Riquadro)> {
        let mut v = vec![];
        if self.passo == Passo::Categorie || self.vista == PALETTE {
            v.extend(self.tastini().iter().enumerate().map(|(i, x)| (Some(i), Zona::Niente, x.2)));
        }
        if self.passo == Passo::Categorie {
            v.extend(self.zone().into_iter().filter(|x| matches!(x.0, Zona::Selettore | Zona::Palette)).map(|(z, r, _)| (None, z, r)));
            return v;
        }
        let usati = parti::usati(&self.skin).len();
        v.extend(self.zone().into_iter().filter(|(z, ..)| match z {
            Zona::Codice => self.tastiera,    // col controller non si scrive
            Zona::Usato(i) => *i < usati,
            _ => true,
        }).map(|(z, r, _)| (None, z, r)));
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
            Passo::Colori => (self.sotto, self.zona) = (None, if self.vista == PALETTE { Zona::Variante(self.in_uso().unwrap_or(0)) } else { Zona::Casella(0) }),
        }
    }
    /// A sulle categorie e sulla lista. Una categoria con una sezione sola non ha niente da scegliere.
    fn avanti(&mut self) {
        let parti = self.passo == Passo::Categorie && self.voci().len() > 1;
        self.vai(if parti { Passo::Parti } else { Passo::Colori });
    }
    fn indietro(&mut self) {
        if self.vista == PALETTE {
            return self.apri(PALETTE); // si chiudono le palette, poi si torna alle parti
        }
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
        // sulle barre destra e sinistra spostano il valore
        let passo = match verso {
            fuoco::DESTRA => 0.05,
            fuoco::SINISTRA => -0.05,
            _ => 0.0,
        };
        match self.zona {
            Zona::Barra if passo != 0.0 => return self.schiarisci(self.hsv.2 + passo),
            Zona::Lucida if passo != 0.0 => {
                // attorno allo zero c'e' lo scatto su "originale": un passo piu' lungo lo supera
                let ora = self.parti.get(self.attiva).map_or(0.0, |p| parti::lucidita(&self.skin, p).0.unwrap_or(0.0));
                return self.lucida(ora + passo * 2.0);
            }
            _ => {}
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
        self.vai(if self.vista == PALETTE { Passo::Colori } else if in_lista { Passo::Parti } else { Passo::Categorie });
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
    /// Un fotogramma di tastiera. Col mouse Q chiude la finestra, come prima; F2 apre le palette, F1 qui non fa niente.
    fn da_lettere(&mut self, mut m: fuoco::Mossa, dt: f32) -> fuoco::Mossa {
        const VALGONO: u32 = fuoco::SU | fuoco::GIU | fuoco::SINISTRA | fuoco::DESTRA | fuoco::A | fuoco::B | fuoco::X | fuoco::Y | RB;
        if !self.pad && m.tasti & fuoco::B != 0 {
            suoni::suona(Suono::Indietro); // la chiude il gioco
        }
        m.tasti &= if self.pad { VALGONO } else { VALGONO & !fuoco::B };
        if !m.niente() || (self.nel_quadrato && m.levetta != [0.0; 2]) {
            self.passa_a(true);
            self.controller(m, dt);
        }
        m
    }
    /// Dove si e' e com'e' la parte che si sta colorando: serve a sapere se un tasto ha fatto qualcosa.
    fn segno(&self) -> (Option<usize>, Zona, Passo, usize, usize, (f32, f32, f32)) {
        (self.sotto, self.zona, self.passo, self.vista, self.attiva, self.hsv)
    }
    /// Un fotogramma di controller, o di tastiera coi numeri del controller, col suono di quello che ha fatto.
    fn controller(&mut self, m: fuoco::Mossa, dt: f32) {
        let (prima, ferma) = (self.segno(), self.mosso.is_some());
        suoni::negato();
        self.comanda(m, dt);
        let (dopo, negato) = (self.segno(), suoni::negato());
        let ha = |t: u32| m.tasti & t != 0;
        let mosso = prima != dopo;
        let suono = match () {
            _ if ferma || m.tasti == 0 => None,
            _ if self.nel_quadrato && !ha(fuoco::A) => None, // la tinta scorre in silenzio, come con la levetta destra
            // dalle categorie B chiude la finestra, LB non fa niente
            _ if ha(fuoco::B) || ha(fuoco::LB) && mosso => Some(Suono::Indietro),
            _ if negato => Some(Suono::Errore),
            _ if ha(fuoco::A) => Some(Suono::Conferma),
            _ if ha(RB) && mosso => Some(Suono::Scheda),
            _ if ha(fuoco::Y) && mosso || ha(fuoco::X) && !self.avviso.is_empty() => Some(Suono::Conferma),
            _ if (prima.0, prima.1, prima.2) != (dopo.0, dopo.1, dopo.2) => Some(Suono::Sposta),
            // sulle barre si resta fermi e cambia il valore; quella dei riflessi lo scrive nell'avviso
            _ if mosso || !self.avviso.is_empty() => Some(Suono::Valore),
            _ => None,
        };
        if let Some(x) = suono {
            suoni::suona(x);
        }
    }
    fn comanda(&mut self, m: fuoco::Mossa, dt: f32) {
        if !m.niente() && !self.pad {
            // il primo tasto accende il riquadro; vale gia' come comando
            self.accendi_controller();
        }
        if !self.pad || self.mosso.is_some() {
            return;
        }
        self.nel_quadrato &= self.passo == Passo::Colori && self.vista == SELETTORE && self.zona == Zona::Quadrato;
        if self.nel_quadrato {
            self.ridisegna |= !m.niente();
            if m.tasti & (fuoco::A | fuoco::B | fuoco::LB) != 0 {
                self.nel_quadrato = false;
                return;
            }
            let somma = std::array::from_fn(|i| (m.levetta[i] + m.colore[i]).clamp(-1.0, 1.0));
            self.muovi_tinta(somma, m.luce, dt);
            if m.tasti & (RB | fuoco::Y) == 0 {
                return; // le direzioni non spostano il riquadro
            }
            self.nel_quadrato = false;
        }
        if m.niente() {
            return;
        }
        self.ridisegna = true;
        if m.tasti != 0 {
            self.avviso.clear();
        }
        for v in [fuoco::SU, fuoco::GIU, fuoco::SINISTRA, fuoco::DESTRA] {
            if m.tasti & v != 0 {
                self.muovi(v);
            }
        }
        // LB fa lo stesso: serve se al gioco non si puo' nascondere B
        if m.tasti & (fuoco::B | fuoco::LB) != 0 {
            return self.indietro();
        }
        if m.tasti & fuoco::A != 0 {
            if self.passo == Passo::Colori && self.zona == Zona::Quadrato {
                (self.nel_quadrato, self.ridisegna) = (true, true);
            } else if self.passo == Passo::Colori || self.zona != Zona::Niente {
                self.usa(self.zona);
            } else {
                self.avanti();
            }
            return;
        }
        // da ogni passo, come i menu dell'arena
        if m.tasti & RB != 0 {
            return self.apri(PALETTE);
        }
        if self.passo != Passo::Colori {
            return;
        }
        if m.tasti & fuoco::X != 0 {
            self.salva_qui(self.zona);
        }
        if m.tasti & fuoco::Y != 0 {
            return self.apri(SELETTORE);
        }
        if m.colore != [0.0; 2] || m.luce != 0.0 {
            if self.vista != SELETTORE {
                return self.apri(SELETTORE);
            }
            self.muovi_tinta(m.colore, m.luce, dt);
        }
    }
    /// Sposta il punto nel quadrato dei colori, e la luce.
    fn muovi_tinta(&mut self, verso: [f32; 2], luce: f32, dt: f32) {
        if verso == [0.0; 2] && luce == 0.0 {
            return;
        }
        // da un bordo all'altro in poco piu' di un secondo
        let k = dt.min(0.05) * 0.8;
        let (h, s, v) = self.hsv;
        let nuovo = ((h + verso[0] * k).clamp(0.0, 0.9999), (s + verso[1] * k).clamp(0.0, 1.0), (v + luce * k).clamp(0.0, 1.0));
        if nuovo != self.hsv || self.ora.is_none() {
            self.hsv = nuovo;
            self.ridisegna = true;
            self.metti(Some(da_hsv(nuovo.0, nuovo.1, nuovo.2)));
        }
    }
    /// Si e' mosso il mouse o premuto un tasto: comanda di nuovo il puntatore.
    fn lascia_controller(&mut self) {
        if std::mem::replace(&mut self.pad, false) {
            (self.sotto, self.zona, self.ridisegna, self.ritorno) = (None, Zona::Niente, true, None);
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
            (Passo::Categorie, Zona::Selettore | Zona::Palette) => format!("{a}: apri"),
            (Passo::Categorie, _) => format!("{a}: apri la categoria"),
            (Passo::Parti, _) => format!("{a}: scegli il colore   {b}: indietro"),
            (_, Zona::Casella(_) | Zona::Preset(_)) => format!("{a}: usa   {x}: salva qui   {b}: indietro"),
            (_, Zona::Quadrato) if self.nel_quadrato => format!("{}: tinta   {a}: fatto", if self.tastiera { "Frecce" } else { "Levetta" }),
            (_, Zona::Quadrato) => format!("{a}: muovi la tinta   {b}: indietro"),
            (_, Zona::Codice) => format!("{a}: scrivi   {b}: indietro"),
            (_, Zona::Variante(_)) => format!("{a}: usa   {b}: chiudi le palette"),
            (_, Zona::Barra | Zona::Lucida) => format!("Sinistra e destra: cambia   {b}: indietro"),
            (_, Zona::Selettore) if self.vista == SELETTORE => format!("{}: tinta   {} {}: luce", if self.tastiera { "W A S D" } else { "Levetta destra" }, n.lt, n.rt),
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
                suoni::nega();
                self.ridisegna = true;
            }
            (Zona::Preset(i), _) => self.salva_preset(i),
            _ => {}
        }
    }
    /// Le palette della skin sono un muro di sedici famiglie; pelle, capelli e interfaccia hanno trentadue colori con il nome sotto.
    fn muro(&self) -> bool {
        self.rapidi().is_none() && self.skin != ui::SKIN
    }
    fn quante_varianti(&self) -> usize {
        if self.muro() { parti::pronte().1.len() } else { 32 }
    }
    fn variante(&self, i: usize, p: Posa) -> Riquadro {
        cella(if self.muro() { MURO } else { VARIANTI }, i, p)
    }
    fn nome_variante(&self, i: usize) -> &'static str {
        match self.rapidi() {
            Some((_, v)) => v[i].0,
            None if self.skin == ui::SKIN => ui::VARIANTI[i].0,
            None => parti::pronte().1[i].nome,
        }
    }
    /// Vestiti, mantello, cuoio, metallo, accessori; dove i colori sono uno o due si ripetono.
    fn colori_variante(&self, i: usize) -> [Rgb; 5] {
        let (a, b) = match self.rapidi() {
            Some((_, v)) => (v[i].1, v[i].1),
            None if self.skin == ui::SKIN => (ui::VARIANTI[i].1, ui::VARIANTI[i].2),
            None => return parti::pronte().1[i].colori,
        };
        [a, a, a, b, b]
    }
    /// A cosa servono le palette mostrate: pelle, capelli o tutto il resto.
    fn per_chi(&self) -> char {
        if self.rapidi().is_some() { self.dentro } else { 'T' }
    }
    fn in_uso(&self) -> Option<usize> {
        self.usata.filter(|u| u.0 == self.per_chi()).map(|u| u.1)
    }
    fn mouse(&mut self, m: mouse::Mouse) {
        let (premuto, destro) = (m.sinistro && !self.sinistro, m.destro && !self.destro);
        (self.sinistro, self.destro) = (m.sinistro, m.destro);
        if self.mosso.is_some() {
            return; // le sezioni si stanno spostando
        }
        let qui = self.zona_a(m.x, m.y);
        let altra = qui != std::mem::replace(&mut self.zona, qui);
        let sotto = self.voce_a(m.x, m.y);
        let altra = sotto != std::mem::replace(&mut self.sotto, sotto) || altra;
        self.ridisegna |= altra;
        let qualcosa = qui != Zona::Niente || sotto.is_some();
        // tenendo premuto si trascina: il puntatore passa sulle altre caselle senza sceglierle
        if altra && qualcosa && !m.sinistro && !destro {
            suoni::suona(Suono::Sposta);
        }
        suoni::negato();
        if destro {
            // tasto destro su una casella: ci salva il colore attuale
            self.salva_qui(qui);
            if matches!(qui, Zona::Casella(_) | Zona::Preset(_)) {
                suoni::suona(if suoni::negato() { Suono::Errore } else { Suono::Conferma });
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
                let r = fra(CODICE, self.posa);
                // il cursore va davanti alla cifra cliccata
                self.scrivi_codice(((m.x - r[0] - r[2] / 2.0) / 11.0 + 2.5).max(0.0) as usize);
            } else {
                self.usa(qui);
            }
            if qualcosa {
                suoni::suona(if suoni::negato() { Suono::Errore } else { Suono::Conferma });
            }
        }
        if !m.sinistro {
            self.presa = Zona::Niente;
            return;
        }
        let ([qx, qy, qw, qh], [bx, _, bw, _], [lx, _, lw, _]) = (fra(QUAD, self.posa), fra(BARRA, self.posa), fra(LUCIDA, self.posa));
        let parte = |v: f32, da: f32, lungo: f32| ((v - da) / lungo).clamp(0.0, 1.0);
        let nuovo = match self.presa {
            // una parte ancora originale puo' essere quasi nera: il colore scelto deve vedersi
            Zona::Quadrato => (parte(m.x, qx, qw).min(0.9999), 1.0 - parte(m.y, qy, qh), if self.ora.is_none() { self.hsv.2.max(SPENTO.2) } else { self.hsv.2 }),
            Zona::Barra if parte(m.x, bx, bw) != self.hsv.2 || self.ora.is_none() => return self.schiarisci(parte(m.x, bx, bw)),
            Zona::Lucida => return self.lucida(parte(m.x, lx, lw) * 2.0 - 1.0),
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
    /// Tutta la schermata com'e' adesso.
    fn quadro(&self) -> Quadro {
        let (mut q, p) = (Quadro::default(), self.posa);
        let (sel, pal) = (p[SELETTORE], p[PALETTE]);
        let interfaccia = self.skin == ui::SKIN;
        let blu = |c: Rgb| ui::principale().map_or(c, |t| dal_blu(c, t));
        // aprendo le palette le altre sezioni si arrotolano dal basso, poi il muro si srotola dall'alto
        let resta = |y: f32| pal == 0.0 || y < 900.0 - 1120.0 * pal;
        let solo = |si: bool, x: f32| if si { x } else { FUORI };
        // nello specchio dietro c'e' lo sfondo del gioco, nel menu di pausa si vede la stanza
        q.metti("FondoO", solo(!interfaccia, 0.0), 0.0);
        q.metti("FondoV", solo(interfaccia, 0.0), 0.0);
        let [px, _, pw, _] = fra(PANNELLO, p);
        let tasto = fra(TASTO, p);
        // titolo su una fascia sfumata, doppia per coprire quello che c'e' dietro
        let fascia = [px - 10.0, tasto[1] - 6.0, pw + 20.0, tasto[3] + 12.0];
        q.cornice("Testata", FASCIA, Some(fascia));
        q.cornice("Testata2", FASCIA, Some(fascia));
        q.cornice("Pann", PANN, Some(fra(PANNELLO, p)));
        q.scritta("Testa", px + 24.0, tasto[1] + 4.0, if interfaccia { "Colori dell'interfaccia" } else { "Colori della skin" });
        // i due tasti che aprono selettore e palette, fuori dalla finestra
        for (cornice, icona, testo, r, scritta) in [
            ("BTasto", "Iride", "TTasto", tasto, if self.vista == SELETTORE { "Chiudi selettore" } else { "Selettore colore" }),
            ("BPal", "Quattro", "TPal", fra(TASTOP, p), if self.vista == PALETTE { "Chiudi palette" } else { "Palette" }),
        ] {
            q.cornice(cornice, BOTTONE, Some(r));
            q.metti(icona, r[0] + 28.0, r[1] + r[3] / 2.0);
            q.scritta(testo, r[0] + 48.0, r[1] + 8.0, scritta);
        }
        if self.pad {
            // il tasto che le apre da ogni passo
            let t = q.0.iter_mut().find(|e| e.nome == "TPal").and_then(|e| e.testo.as_mut());
            t.into_iter().for_each(|t| *t = format!("{t} ({})", self.nomi().rb));
        }
        let ([ax, ay, aw], [bx, by, bw]) = (fra(PARTI, p), fra(TITOLO, p));
        let [ux, uy] = fra(TUSATI, p);
        // la palette sotto il puntatore, o quella in uso
        let mostra = match self.zona {
            _ if self.vista != PALETTE => None,
            Zona::Variante(i) => Some(i),
            _ => self.in_uso(),
        };
        q.metti("TParti", solo(pal == 0.0, ax), ay);
        q.scritta("Titolo", bx, by, match (mostra, self.dentro) {
            _ if pal <= 0.5 => self.parti.get(self.attiva).map_or(String::new(), |_| self.nome(self.attiva)),
            (Some(i), _) => self.nome_variante(i).into(),
            _ if interfaccia => "Tinte dell'interfaccia".into(),
            (_, 'P') => "Colori della pelle".into(),
            (_, 'H') => "Colori dei capelli".into(),
            _ => "Palette della skin".into(),
        });
        for (n, x, y, w) in [("LParti", solo(pal == 0.0, ax), ay, aw), ("LTitolo", bx, by, bw), ("LUsati", solo(sel >= 1.0, ux), uy, 94.0)] {
            q.scala(n, x, y + 36.0, w / LINEA[0], 1.0);
        }
        let [dx, dy] = fra(DIVISORE, p);
        q.scala("Div", solo(pal < 1.0, dx), dy, 1.0, 612.0 / VERTICALE[1]);
        let k = 0.75 + 0.25 * sel;
        q.scala("TUsati", solo(resta(uy), ux), uy, k, k);
        let campione = fra(MOSTRA, p);
        let mostra = mostra.filter(|_| pal >= 1.0);
        q.cornice("FG", CASELLA, mostra.map(|_| campione));
        let (colori, tagli) = (mostra.map_or([[0; 3]; 5], |i| self.colori_variante(i)), [0.0, 0.38, 0.63, 0.73, 0.9, 1.0]);
        for k in 0..5 {
            let largo = campione[2] - 8.0;
            q.scala(&format!("G{k}"), solo(mostra.is_some(), campione[0] + 4.0 + largo * tagli[k]), campione[1] + 4.0, largo * (tagli[k + 1] - tagli[k]) / 100.0, (campione[3] - 8.0) / 22.0).colore = Some(colori[k]);
        }

        // categorie; col muro delle palette vale "tutta la skin"
        let (tasti, voci) = (self.tastini(), self.voci());
        for n in 0..NOMI.len() {
            let r = tasti.iter().find(|t| t.1 == n).map(|t| t.2);
            q.cornice(&format!("O{n}"), CASELLA, r);
            q.metti(&format!("W{n}"), r.map_or(FUORI, |r| r[0]), r.map_or(0.0, |r| r[1]));
        }
        q.cornice("ScT", CURSORE, tasti.iter().find(|t| self.parti[t.0].gruppo == self.dentro).or(tasti.first().filter(|_| self.vista == PALETTE)).map(|t| t.2));
        q.cornice("SoT", ANELLO, self.sotto.and_then(|n| tasti.get(n)).map(|t| t.2));
        // lista
        let posti = self.posti();
        for k in 0..QUANTE {
            let [x, y, w, h] = self.riga(k);
            let i = voci.get(self.scorri + k).copied().filter(|_| k < posti && resta(y));
            let x = solo(i.is_some(), x);
            q.scala(&format!("Q{k}"), x + 8.0, y + h - 3.0, (w - 16.0) / LINEA[0], 1.0);
            q.scritta(&format!("R{k}"), x + 18.0, y + (h - 32.0) / 2.0, i.map_or(String::new(), |i| self.nome_riga(i)));
        }
        let in_vista = |k: usize| k.checked_sub(self.scorri).filter(|k| *k < posti).map(|k| self.riga(k)).filter(|r| resta(r[1]));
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
        let sbarra = solo(voci.len() > posti && pal == 0.0, lx + lw + 4.0);
        q.scala("Corsa", sbarra, cima, 1.0, alta / VERTICALE[1]);
        q.metti("Scorri", sbarra, cima + (alta - 44.0) * self.scorri as f32 / voci.len().saturating_sub(posti).max(1) as f32).colore = Some(blu([0xb4, 0xc4, 0xf0]));
        // fiamme e spiriti come si vedranno in partita, sotto le voci della Rediviva
        let evoca = pal == 0.0 && self.dentro == 'B' && self.parti.iter().any(|p| p.membri.len() == 1 && p.membri[0] == effetti::FIAMME);
        let y = self.riga(effetti::CHIAVI.len() + voci.first().is_some_and(|i| self.parti[*i].apre.is_some()) as usize)[1] + 8.0;
        let suoi = if evoca { parti::di(&self.skin) } else { Default::default() };
        let centro = |i: usize| solo(evoca, lx + lw * if i < 3 { 0.3 } else { 0.7 });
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
        let suo = self.suo();
        let (giu, pieno) = ((sel * 2.0 - 1.0).max(0.0), sel >= 1.0);
        let [qx, qy, qw, qh] = fra(QUAD, p);
        q.cornice("FQuad", QUADRO, (giu > 0.0).then_some([qx - 8.0, qy - 8.0, qw + 16.0, (qh * giu).max(34.0) + 16.0]));
        q.scala("Tinte", solo(giu > 0.0, qx), qy, 1.0, giu.max(0.01));
        q.scala("Bianco", solo(giu > 0.0, qx), qy, 1.0, giu.max(0.01));
        q.metti("Cur", solo(pieno, qx + h * qw), qy + (1.0 - s) * qh);
        // luminosita' e lucidita' ci sono sempre: aprendo il selettore scendono sotto il quadrato
        let (lucida, si) = self.parti.get(self.attiva).filter(|_| !interfaccia).map_or((None, false), |x| parti::lucidita(&self.skin, x));
        let [tx, ty] = fra(TBARRE, p);
        for (cornice, scritta, fondo, sopra, cursore, r, valore, vede) in [
            ("FBarra", "TLuce", "Base", Some("Scuro"), "CurV", BARRA, self.ora.or(suo).map(|_| v), true),
            ("FLuc", "TLucida", "Lucente", None, "CurL", LUCIDA, lucida.filter(|_| si).map(|x| (x + 1.0) / 2.0), !interfaccia),
        ] {
            let [x, y, w, alto] = fra(r, p);
            let vede = vede && resta(y);
            q.cornice(cornice, CASELLA, vede.then_some([x - 4.0, y - 4.0, w + 8.0, alto + 8.0]));
            q.metti(scritta, solo(vede, tx), y - ty);
            // i disegni sono larghi come col selettore aperto
            let k = w / r[SELETTORE][2] as f32;
            for n in [Some(fondo), sopra].into_iter().flatten() {
                q.scala(n, solo(vede, x), y, k, 1.0).colore = (n == "Base").then(|| da_hsv(h, s, 1.0));
            }
            q.metti(cursore, solo(vede && valore.is_some(), x + valore.unwrap_or(0.0) * w), y);
        }
        for (n, r, c, si) in [("Prima", fra(PRIMA, p), self.prima, pieno), ("Dopo", fra(DOPO, p), self.ora, resta(fra(DOPO, p)[1]))] {
            q.cornice(&format!("F{n}"), CASELLA, si.then_some(r));
            q.scala(n, solo(si, r[0] + 4.0), r[1] + 4.0, (r[2] - 8.0) / 107.0, (r[3] - 8.0) / 26.0).colore = Some(c.or(suo).unwrap_or(grigio));
            q.metti(&format!("T{n}"), solo(pieno, r[0]), r[1] - 25.0);
        }
        let [x, y] = fra(RGB, p);
        q.scritta("Rgb", solo(resta(y + 6.0), x), y, self.ora.map_or("Originale".into(), |c| format!("RGB {} {} {}", c[0], c[1], c[2])));
        let codice = fra(CODICE, p);
        q.cornice("FCod", CASELLA, resta(codice[1]).then_some(codice));
        q.scritta("Hex", solo(resta(codice[1]), codice[0] + (codice[2] - 150.0) / 2.0), codice[1] + 4.0, match &self.codice {
            Some(t) => format!("#{}|{}", &t[..self.cursore], &t[self.cursore..]),
            None => self.ora.map_or("Scrivi codice".into(), hex),
        });

        // caselle dei colori
        let vuoto = blu([22, 27, 44]);
        let (tavolozza, usati) = (palette(), parti::usati(&self.skin));
        for i in 0..16 {
            for (n, g, c) in [('C', CASELLE, tavolozza[i]), ('U', USATI, usati.get(i).copied().unwrap_or(vuoto))] {
                let r = cella(g, i, p);
                q.cornice(&format!("F{n}{i}"), CASELLA, resta(r[1]).then_some(r));
                q.metti(&format!("{n}{i}"), solo(resta(r[1]), r[0]), r[1]).colore = Some(c);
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
            let r = cella(PRESET, i, p);
            q.cornice(&format!("FP{i}"), CASELLA, Some(r));
            for j in 0..3 {
                q.scala(&format!("P{i}_{j}"), solo(!tre.is_empty(), r[0]), r[1], r[2] / 30.0, r[3] / 28.0).colore = Some(tre.get(j).or(tre.last()).copied().unwrap_or(vuoto));
            }
            q.metti(&format!("N{i}"), solo(tre.is_empty(), r[0] + (r[2] - 42.0) / 2.0), r[1] + (r[3] - 26.0) / 2.0 + 1.0);
        }
        // palette: il muro delle famiglie, oppure trentadue caselle grandi col nome sotto
        let (muro, srotolato) = (self.muro(), (pal * 2.0 - 1.0).max(0.0));
        for k in 0..parti::pronte().0.len() {
            let [_, y, ..] = cella(MURO, k * 16, p);
            let vede = muro && (k as f32) < srotolato * 16.0;
            q.metti(&format!("PF{k}"), solo(vede, MURO[PALETTE][0] as f32), y);
            q.metti(&format!("PN{k}"), solo(vede, bx), y + 1.0);
        }
        for i in 0..32 {
            let r = cella(VARIANTI, i, p);
            let vede = !muro && ((i / 8) as f32) < srotolato * 4.0;
            q.cornice(&format!("FV{i}"), CASELLA, vede.then_some(r));
            let c = if muro { [vuoto; 5] } else { self.colori_variante(i) };
            for (j, c) in [c[0], c[4]].into_iter().enumerate() {
                q.scala(&format!("V{i}_{j}"), solo(vede, r[0]), r[1], r[2] / 30.0, r[3] / 26.0).colore = Some(c);
            }
            q.scritta(&format!("VN{i}"), solo(vede, r[0] + (r[2] - 105.0) / 2.0), r[1] + r[3] + 3.0, if muro { "" } else { self.nome_variante(i) });
        }
        let [x, y] = fra(TTAVOLOZZA, p);
        q.metti("TTav", solo(sel == 0.0 && resta(y), x), y);
        let [x, y] = fra(TPRESET, p);
        q.metti("TPreset", x, y);
        for (n, r, si) in [("Orig", ORIGINALE, self.un_originale()), ("Tutto", TUTTO, true)] {
            let r = fra(r, p);
            q.cornice(&format!("B{n}"), BOTTONE, si.then_some(r));
            q.metti(&format!("T{n}"), solo(si, r[0]), r[1] + 7.0);
        }
        q.scritta("Info", 76.0, 932.0, if self.avviso.is_empty() { self.guida() } else { self.avviso.clone() });
        // cosa c'e' sotto il puntatore e quale casella e' in uso
        let bottone = match self.zona {
            Zona::Selettore => Some(TASTO),
            Zona::Palette => Some(TASTOP),
            Zona::Originale if self.un_originale() => Some(ORIGINALE),
            Zona::Tutto => Some(TUTTO),
            _ => None,
        };
        q.cornice("SoB", CURSORE, bottone.map(|r| fra(r, p)));
        let largo = |[x, y, w, h]: Riquadro| [x - 3.0, y - 3.0, w + 6.0, h + 6.0];
        let sopra = match self.zona {
            _ if self.codice.is_some() => Some(codice),
            Zona::Codice => Some(codice),
            Zona::Casella(i) => Some(cella(CASELLE, i, p)),
            Zona::Usato(i) => Some(cella(USATI, i, p)),
            Zona::Preset(i) => Some(cella(PRESET, i, p)),
            Zona::Variante(i) => Some(self.variante(i, p)).filter(|_| pal >= 1.0),
            Zona::Quadrato if self.pad => Some(largo(fra(QUAD, p))).filter(|_| self.vista == SELETTORE && self.mosso.is_none()),
            Zona::Barra if self.pad => Some(largo(fra(BARRA, p))),
            Zona::Lucida if self.pad => Some(largo(fra(LUCIDA, p))),
            _ => None,
        };
        // col controller il riquadro e' piu' grande e il solo acceso: senza puntatore deve vedersi subito
        q.cornice("AnH", ANELLO, sopra.map(|r| if self.pad { largo(r) } else { r }));
        let in_uso = if pal > 0.0 { self.in_uso().filter(|_| pal >= 1.0).map(|i| self.variante(i, p)) } else { self.ora.and_then(|c| tavolozza.iter().position(|x| *x == c)).map(|i| cella(CASELLE, i, p)) };
        q.cornice("AnS", ANELLO, in_uso.filter(|_| !self.pad));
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
        // si riparte sempre dalla vista di sempre
        (s.vista, s.da, s.mosso, s.posa, s.zona, s.usata) = (BASE, BASE, None, FERMA[BASE], Zona::Niente, None);
        (s.moto, s.passato) = (Moto::nuovo(), None);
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
    let mut lavoro = prepara_finestra(d + 0x50, fotogramma);
    if lavoro != 0 {
        f::<unsafe extern "system" fn(usize, *mut usize) -> usize>(0x80d270)(d + 0x10, &mut lavoro);
    }
}
/// Il lavoro che crea la schermata e la fa vivere, da mettere in coda; `pila`: dove il gioco tiene le finestre aperte.
pub unsafe fn prepara_finestra(pila: usize, fotogramma: &'static Tabella) -> usize {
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
    *((s + 0x11a8) as *mut usize) = pila;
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
    lavoro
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
    if s.primo {
        suoni::zitta(dialogo);
    }
    // le levette muoverebbero il personaggio; allo specchio la destra gira l'anteprima, tranne dove sceglie la tinta
    crate::finestra::colori_aperti(s.skin != ui::SKIN && !(s.pad && s.passo == Passo::Colori));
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
        let scriveva = s.codice.is_some();
        s.digita(tastiera(), appunti);
        if scriveva && s.codice.is_none() {
            suoni::suona(Suono::Conferma);
        }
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
        let sulla_lista = m.x < fra(DIVISORE, s.posa)[0];
        let prima = s.attiva;
        s.rotella(scatti, sulla_lista);
        if s.attiva != prima {
            suoni::suona(Suono::Sposta);
        }
    }
    if let Some(q) = s.mosso {
        s.anima(q.elapsed().as_secs_f32());
    }
    let dt = s.passato.replace(Instant::now()).map_or(0.0, |q| q.elapsed().as_secs_f32());
    if s.ridisegna || s.moto.vivo() {
        let nuovo = s.ridisegna.then(|| (s.quadro(), s.modo()));
        let q = s.moto.passa(nuovo, dt);
        let mancanti = porta(dialogo + 0x120, "Skin", q);
        if std::mem::replace(&mut s.primo, false) {
            scrivi(&format!("[menu] finestra aperta, elementi non trovati {mancanti}, mouse {:?}", mouse::leggi()));
        }
        s.ridisegna = false;
    }
});

/// Le prove che cambiano i colori dell'interfaccia si aspettano a vicenda: sono gli stessi per tutte.
#[cfg(test)]
pub fn una_alla_volta() -> impl Sized {
    STATO.lock().unwrap()
}

#[cfg(test)]
mod prove {
    use super::*;
    fn m(x: f32, y: f32, sinistro: bool, destro: bool) -> mouse::Mouse {
        mouse::Mouse { x, y, sinistro, destro }
    }
    /// Punto dentro una casella di una griglia, col selettore aperto.
    fn su(g: [[i32; 7]; 3], i: usize) -> (f32, f32) {
        let r = cella(g, i, FERMA[SELETTORE]);
        (r[0] + 5.0, r[1] + 5.0)
    }
    fn mezzo(r: [[i32; 4]; 3], vista: usize) -> (f32, f32) {
        let r = fra(r, FERMA[vista]);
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
        assert_ne!(s.zona_a(500.0, 400.0), Zona::Quadrato);
        clic(&mut s, mezzo(TASTO, BASE));
        assert!(s.vista == SELETTORE && s.mosso.is_some() && s.ora.is_none());
        s.anima(DURATA / 2.0);
        assert_eq!(s.posa, [0.5, 0.5, 0.0]);
        clic(&mut s, mezzo(QUAD, SELETTORE));
        assert_eq!(s.ora, None);
        s.anima(DURATA);
        assert_eq!((s.posa, s.mosso), (FERMA[SELETTORE], None));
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
        let (x, y) = mezzo(BARRA, SELETTORE);
        s.mouse(m(x, y, true, false)); // barra a meta'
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
        clic(&mut s, mezzo(ORIGINALE, SELETTORE));
        assert_eq!(s.ora, None);
        s.mouse(m(0.0, 0.0, false, false));
        assert_eq!({ let (x, y) = mezzo(TUTTO, SELETTORE); s.zona_a(x, y) }, Zona::Tutto);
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
        s.apri(SELETTORE);
        s.anima(1.0);
        assert!(s.vista == BASE && s.posti() > 10 - fondo && s.scorri == 10usize.saturating_sub(s.posti()));
        s.apri(SELETTORE);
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
        clic(&mut s, mezzo(TASTOP, SELETTORE));
        s.anima(1.0);
        clic(&mut s, su(VARIANTI, 31));
        assert_eq!(parti::di("prova rapidi"), [("capelli".to_string(), parti::CHIOME[31].1)].into());
        assert_eq!(s.in_uso(), Some(31));
        clic(&mut s, mezzo(ORIGINALE, PALETTE));
        assert!(parti::di("prova rapidi").is_empty() && s.in_uso().is_none());
        s.apri(SELETTORE);
        s.anima(1.0);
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
        let (x, y) = mezzo(CODICE, SELETTORE);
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
        let (x, y) = mezzo(ORIGINALE, SELETTORE);
        s.mouse(m(x, y, true, false));
        assert_eq!((scelta("a"), scelta("b"), s.ora), (None, Some([10, 20, 30]), None));
        s.mouse(m(0.0, 0.0, false, false));
        let (x, y) = mezzo(TUTTO, SELETTORE);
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
        for vista in [BASE, SELETTORE] {
            (s.vista, s.mosso) = (vista, None);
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
                        // senza voce scelta il riquadro sta su un tasto: ai colori, o sui due in alto dalle categorie
                        assert_eq!(s.zona != Zona::Niente, s.sotto.is_none(), "{passo:?} {:?}", s.sotto);
                        assert!(passo != Passo::Colori || s.sotto.is_none());
                        coda.push(qui(&s));
                    }
                }
                let voce = |n: usize| viste.iter().any(|x| x.1 == Some(n));
                match passo {
                    Passo::Categorie => {
                        assert!((0..4).all(voce) && !voce(4));
                        assert!([Zona::Selettore, Zona::Palette].iter().all(|z| viste.iter().any(|x| x.2 == *z)));
                    }
                    Passo::Parti => assert!((4..25).all(voce) && !(0..4).any(voce) && !voce(25)),
                    Passo::Colori => {
                        for z in (0..preset::QUANTI).map(Zona::Preset).chain((0..16).map(Zona::Casella)).chain([Zona::Selettore, Zona::Palette, Zona::Originale, Zona::Tutto, Zona::Barra, Zona::Lucida]) {
                            assert!(viste.iter().any(|x| x.2 == z), "{vista} {z:?}");
                        }
                        assert_eq!(viste.iter().any(|x| x.2 == Zona::Quadrato), vista == SELETTORE);
                    }
                }
            }
        }
        // si parte dal mouse: il primo tasto accende il riquadro sulle categorie e lo sposta
        (s.vista, s.mosso, s.pad, s.dentro) = (BASE, None, false, 'T');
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
        assert!(s.vista == SELETTORE && s.mosso.is_some());
        let prima = s.hsv;
        s.controller(leva, 0.02);
        assert_eq!(s.hsv, prima);
        s.anima(1.0);
        s.controller(leva, 0.05);
        assert!(s.hsv.0 > prima.0 && s.hsv.2 >= prima.2 && s.ora == Some(da_hsv(s.hsv.0, s.hsv.1, s.hsv.2)));
        // il quadrato dei colori: A ci entra, levetta sinistra e croce muovono la tinta, B ne esce soltanto
        assert_eq!((s.zona, s.nel_quadrato), (Zona::Quadrato, false));
        assert!(s.guida().starts_with("A: muovi la tinta"));
        let muovi = |s: &mut Stato, levetta: [f32; 2], tasti: u32| s.controller(Mossa { levetta, tasti, ..Default::default() }, 0.05);
        let prima = s.hsv;
        muovi(&mut s, [1.0, 0.0], 0);
        assert_eq!(s.hsv, prima);
        premi(&mut s, A);
        assert!(s.nel_quadrato && s.guida().starts_with("Levetta"));
        s.hsv = (0.5, 0.5, 0.5);
        muovi(&mut s, [1.0, 0.0], DESTRA);
        muovi(&mut s, [0.0, -0.5], 0);
        assert!(s.hsv.0 > 0.5 && s.hsv.1 < 0.5 && s.zona == Zona::Quadrato && s.ora == Some(da_hsv(s.hsv.0, s.hsv.1, s.hsv.2)));
        s.da_lettere(Mossa { levetta: [-0.5, 0.0], ..Default::default() }, 0.05);
        assert!(s.hsv.0 < 0.54 && s.tastiera && s.guida().starts_with("Frecce"));
        s.passa_a(false);
        premi(&mut s, B);
        assert_eq!((s.nel_quadrato, s.zona, s.passo, s.vista), (false, Zona::Quadrato, Passo::Colori, SELETTORE));
        let prima = s.hsv;
        premi(&mut s, GIU);
        assert!(s.zona != Zona::Quadrato && s.zona != Zona::Niente && s.hsv == prima);
        premi(&mut s, SU);
        assert_eq!(s.zona, Zona::Quadrato);
        premi(&mut s, Y);
        assert!(s.vista == BASE && s.zona == Zona::Selettore);
        s.anima(1.0);
        assert!(s.guida().starts_with("A: usa"));
        // la guida sta nella sua riga (310 punti, carattere alto 14) anche coi nomi lunghi dei tasti
        let dove = s.zona;
        for (p, z) in [(Passo::Categorie, Zona::Niente), (Passo::Parti, Zona::Niente)].into_iter().chain([Zona::Quadrato, Zona::Selettore, Zona::Palette, Zona::Variante(0), Zona::Barra, Zona::Casella(0), Zona::Preset(0), Zona::Usato(0)].map(|z| (Passo::Colori, z))) {
            (s.ps, s.passo, s.zona) = (true, p, z);
            let largo: f32 = s.guida().chars().map(|c| if c.is_uppercase() { 0.62 } else if " il:".contains(c) { 0.26 } else { 0.49 }).sum();
            assert!(largo * 14.0 < 306.0, "{} {}", s.guida(), largo * 14.0);
        }
        (s.zona, s.nel_quadrato) = (Zona::Quadrato, true);
        assert_eq!(s.guida(), "Levetta: tinta   Croce: fatto");
        (s.ps, s.zona, s.nel_quadrato) = (false, dove, false);
        // il mouse riprende il comando
        s.lascia_controller();
        assert!(!s.pad && s.sotto.is_none() && s.zona == Zona::Niente && s.guida().starts_with("Clic"));
        parti::sostituisci("prova controller", &Default::default());
        (s.skin, s.parti, s.dentro) = salvo;
        (s.vista, s.mosso, s.posa, s.scorri, s.attiva, s.ora, s.hsv) = (BASE, None, FERMA[BASE], 0, 0, None, SPENTO);
        (s.sinistro, s.destro) = (true, true);
        s.avviso.clear();
    }
    fn di_prova(s: &mut Stato, skin: &str) {
        let parte = |n: &str| parti::Parte::nuova(n, n);
        s.skin = skin.into();
        let foglie = (0..20).map(|i| parti::Parte { gruppo: ['V', 'M', 'H'][i % 3], ..parte(&format!("k{i}")) }).collect();
        s.parti = parti::con_gruppi("Tutta la skin", &[('V', "Vestiti"), ('M', "Armatura"), ('H', "Capelli")], foglie);
        (s.dentro, s.scorri, s.sotto, s.zona, s.pad, s.tastiera, s.codice) = ('T', 0, None, Zona::Niente, false, false, None);
        (s.vista, s.da, s.mosso, s.posa, s.usata) = (BASE, BASE, None, FERMA[BASE], None);
        (s.sinistro, s.destro, s.presa) = (true, true, Zona::Niente);
        s.avviso.clear();
        s.giu.clear();
        s.apri_parte(0);
    }
    #[test]
    fn suoni_dei_colori() {
        use crate::suoni::{sentiti, Suono::*};
        let mut s = STATO.lock().unwrap();
        di_prova(&mut s, "prova_suoni");
        let fai = |s: &mut Stato, tasti: u32| {
            s.controller(fuoco::Mossa { tasti, ..Default::default() }, 0.02);
            while s.mosso.is_some() {
                s.anima(1.0);
            }
            sentiti()
        };
        fai(&mut s, fuoco::DESTRA);
        assert_eq!(fai(&mut s, fuoco::DESTRA), [Sposta]);
        assert_eq!((fai(&mut s, fuoco::A), s.passo), (vec![Conferma], Passo::Parti));
        assert_eq!(fai(&mut s, fuoco::SU), [], "gia' in cima");
        assert_eq!((fai(&mut s, fuoco::A), s.passo), (vec![Conferma], Passo::Colori));
        // un colore c'e' o non c'e': solo il primo si puo' salvare
        assert_eq!(fai(&mut s, fuoco::X), [Errore]);
        assert_eq!(fai(&mut s, fuoco::A), [Conferma]);
        s.zona = Zona::Barra;
        s.hsv.2 = 0.5;
        assert_eq!(fai(&mut s, fuoco::SINISTRA), [Valore]);
        assert_eq!((fai(&mut s, RB), s.vista), (vec![Scheda], PALETTE));
        assert_eq!((fai(&mut s, fuoco::B), s.vista), (vec![Indietro], BASE));
        assert_eq!(fai(&mut s, 0), []);
        s.lascia_controller();
        // mouse: sopra una categoria e poi il clic
        let r = s.tastini()[1].2;
        let (x, y) = (r[0] + r[2] / 2.0, r[1] + r[3] / 2.0);
        s.mouse(m(0.0, 0.0, false, false));
        sentiti();
        s.mouse(m(x, y, false, false));
        s.mouse(m(x, y, false, false));
        assert_eq!(sentiti(), [Sposta]);
        s.mouse(m(x, y, true, false));
        s.mouse(m(x, y, true, false));
        assert_eq!(sentiti(), [Conferma]);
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
        assert!(s.vista == SELETTORE);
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
        for t in [BASE, SELETTORE, PALETTE] {
            for (p, z) in [(Passo::Parti, Zona::Niente), (Passo::Categorie, Zona::Niente)].into_iter().chain([Zona::Selettore, Zona::Palette, Zona::Variante(0), Zona::Barra, Zona::Lucida, Zona::Casella(0), Zona::Usato(0), Zona::Codice].map(|z| (Passo::Colori, z))) {
                (s.vista, s.passo, s.zona) = (t, p, z);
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
                s.parti = parti::da_nomi(&["BD_M_5080[_body]_a", "BD_M_5080[_farbric]_a", "BD_M_5080[_leather]_a", "BD_M_5080[_metal]_a", "BD_M_5080[_pattern]_a"]);
                s.apri_parte(0);
            } else if giro % 4 == 2 {
                (s.skin, s.parti) = (ui::SKIN.into(), ui::sezioni());
                s.apri_parte(0);
            }
            for _ in 0..600 {
                match caso(10) {
                    0..=3 => {
                        let m = fuoco::Mossa { tasti: 1 << [0, 1, 2, 3, 4, 5, 8, 9, 10, 11][caso(10)], ..Default::default() };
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
                        Passo::Categorie => assert!(s.sotto.map_or(matches!(s.zona, Zona::Selettore | Zona::Palette), |n| n < s.tastini().len() && s.zona == Zona::Niente)),
                        Passo::Colori => assert!((s.sotto.is_none() || s.vista == PALETTE) && (matches!(s.zona, Zona::Usato(_)) || s.mete().iter().any(|m| (m.0, m.1) == (s.sotto, s.zona))), "{:?}", s.zona),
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
    /// Le sezioni non si coprono mai, in nessuna delle tre viste, e stanno dentro la finestra.
    #[test]
    fn sezioni_separate() {
        for (s, t) in FERMA.into_iter().enumerate() {
            let griglia = |g: [[i32; 7]; 3], n: usize| {
                let (a, b) = (cella(g, 0, t), cella(g, n - 1, t));
                [a[0], a[1], b[0] + b[2] - a[0], b[1] + b[3] - a[1]]
            };
            let [x, w, _, fondo] = fra(RIGHE, t);
            let y = fra(TASTINI, t)[1];
            let mut v = vec![griglia(PRESET, 8), fra(ORIGINALE, t), fra(TUTTO, t)];
            if s == PALETTE {
                v.extend([griglia(MURO, 256), fra(MOSTRA, t), [x, y, w, 28.0]]);
                let (muro, nomi) = (griglia(MURO, 256), griglia(VARIANTI, 32));
                assert!(nomi[1] >= muro[1] && nomi[1] + nomi[3] + 27.0 <= fra(TPRESET, t)[1] && nomi[0] + nomi[2] <= 926.0);
            } else {
                let etichette = |r: Riquadro| [fra(TBARRE, t)[0], r[1], r[0] + r[2] - fra(TBARRE, t)[0], r[3]];
                v.extend([[x, y, w + 9.0, fondo - y], griglia(CASELLE, 16), griglia(USATI, 16), fra(DOPO, t), fra(CODICE, t), etichette(fra(BARRA, t)), etichette(fra(LUCIDA, t))]);
            }
            if s == SELETTORE {
                v.extend([fra(QUAD, t), fra(PRIMA, t)]);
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
    /// Il muro delle palette si apre dal suo tasto, ogni casella e' quella che si vede, e con la croce si arriva a tutte.
    #[test]
    fn muro_palette() {
        use fuoco::*;
        let mut s = STATO.lock().unwrap();
        di_prova(&mut s, "prova muro");
        let nomi = |s: &Stato| s.quadro().0.into_iter().map(|e| e.nome).collect::<std::collections::BTreeSet<_>>();
        let titolo = |s: &Stato| s.quadro().0.into_iter().find(|e| e.nome == "Titolo").unwrap().testo.unwrap();
        let di_sempre = nomi(&s);
        s.mouse(m(0.0, 0.0, false, false));
        // dal selettore si passa dritti alle palette, e in mezzo i clic non contano
        clic(&mut s, mezzo(TASTO, BASE));
        s.anima(1.0);
        clic(&mut s, mezzo(TASTOP, SELETTORE));
        s.anima(DURATA / 2.0);
        assert_eq!((s.vista, s.posa), (PALETTE, [0.0, 0.5, 0.5]));
        clic(&mut s, su(MURO, 3));
        assert!(parti::di("prova muro").is_empty());
        s.anima(1.0);
        assert_eq!((nomi(&s), titolo(&s)), (di_sempre, "Palette della skin".into()));
        let pronte = &parti::pronte().1;
        assert_eq!(pronte.len(), 256);
        for (i, x) in pronte.iter().enumerate() {
            let (x0, y0) = su(MURO, i);
            assert_eq!(s.zona_a(x0, y0), Zona::Variante(i));
            assert_eq!(x.famiglia, i / 16);
        }
        // sotto il puntatore si legge il nome; un clic la mette addosso
        let (x, y) = su(MURO, 77);
        s.mouse(m(x, y, false, false));
        assert_eq!(titolo(&s), pronte[77].nome);
        clic(&mut s, (x, y));
        assert_eq!((s.in_uso(), parti::di("prova muro").get("k0")), (Some(77), Some(&pronte[77].colori[0])));
        // restano solo i tastini che cambiano cosa si sceglie
        assert_eq!(s.tastini().iter().map(|t| NOMI[t.1]).collect::<Vec<_>>(), ["Tutta la skin", "Capelli"]);
        let capelli = s.tastini()[1].2;
        clic(&mut s, (capelli[0] + 4.0, capelli[1] + 4.0));
        assert_eq!((titolo(&s).as_str(), s.quante_varianti(), s.in_uso()), ("Colori dei capelli", 32, None));
        clic(&mut s, mezzo(TASTOP, PALETTE));
        s.anima(1.0);
        assert!(s.vista == BASE && s.dentro == 'H');
        // controller: il riquadro arriva a tutte le palette, ai tastini, ai preset e ai pulsanti
        di_prova(&mut s, "prova muro");
        let premi = |s: &mut Stato, t: u32| s.controller(Mossa { tasti: t, ..Default::default() }, 0.02);
        premi(&mut s, A);
        premi(&mut s, GIU);
        premi(&mut s, A);
        s.zona = Zona::Palette;
        premi(&mut s, A);
        s.anima(1.0);
        assert_eq!((s.vista, s.passo, s.zona), (PALETTE, Passo::Colori, Zona::Variante(0)));
        let (mut viste, mut coda) = (std::collections::HashSet::new(), vec![(s.sotto, s.zona, s.dentro)]);
        while let Some(x) = coda.pop() {
            if viste.insert(format!("{x:?}")) {
                for v in [SU, GIU, SINISTRA, DESTRA] {
                    (s.sotto, s.zona, s.dentro) = x;
                    premi(&mut s, v);
                    assert!(s.vista == PALETTE && s.passo == Passo::Colori);
                    coda.push((s.sotto, s.zona, s.dentro));
                }
            }
        }
        for i in 0..256 {
            assert!(viste.iter().any(|x| x.starts_with(&format!("(None, Variante({i}), "))), "{i}");
        }
        assert!((0..2).all(|n| viste.iter().any(|x| x.starts_with(&format!("(Some({n}), Niente")))));
        assert!((0..32).all(|i| viste.contains(&format!("(None, Variante({i}), 'H')"))));
        assert!(["Preset(0)", "Preset(7)", "Tutto", "Originale", "Selettore", "Palette"].iter().all(|z| viste.iter().any(|x| x.contains(z))));
        // B chiude le palette e lascia il riquadro sul loro tasto, poi torna alla lista
        (s.sotto, s.zona, s.dentro) = (None, Zona::Variante(200), 'T');
        premi(&mut s, B);
        s.anima(1.0);
        assert_eq!((s.vista, s.passo, s.zona), (BASE, Passo::Colori, Zona::Palette));
        premi(&mut s, B);
        assert_eq!(s.passo, Passo::Parti);
        parti::sostituisci("prova muro", &Default::default());
        di_prova(&mut s, "");
        s.parti.clear();
    }
    /// Dalle categorie e dalla lista si arriva alle palette, col controller e con la tastiera, e chiudendole si torna li'.
    #[test]
    fn palette_da_ogni_passo() {
        use fuoco::*;
        let mut s = STATO.lock().unwrap();
        for tastiera in [false, true] {
            for skin in ["prova da ogni passo", ui::SKIN] {
                di_prova(&mut s, skin);
                if skin == ui::SKIN {
                    s.parti = ui::sezioni();
                    s.apri_parte(0);
                }
                let premi = |s: &mut Stato, t: u32| {
                    let m = Mossa { tasti: t, ..Default::default() };
                    if tastiera { s.da_lettere(m, 0.02); } else { s.controller(m, 0.02) }
                    s.anima(1.0);
                };
                // coi soli versi: dai tastini si sale ai due tasti in alto e si ridiscende
                premi(&mut s, DESTRA);
                premi(&mut s, SINISTRA);
                assert_eq!((s.passo, s.sotto), (Passo::Categorie, Some(0)));
                for _ in 0..4 {
                    premi(&mut s, SU);
                }
                assert_eq!((s.passo, s.sotto), (Passo::Categorie, None));
                assert_eq!(s.zona, Zona::Palette);
                premi(&mut s, DESTRA);
                assert_eq!(s.zona, Zona::Selettore);
                premi(&mut s, SINISTRA);
                assert_eq!(s.zona, Zona::Palette);
                premi(&mut s, GIU);
                assert!(s.sotto.is_some() && s.zona == Zona::Niente);
                premi(&mut s, SU);
                premi(&mut s, A);
                assert!(s.vista == PALETTE && matches!(s.zona, Zona::Variante(_)));
                premi(&mut s, B);
                assert_eq!((s.vista, s.passo), (BASE, Passo::Categorie));
                // col suo tasto, da ogni passo e ritorno
                for passo in [Passo::Categorie, Passo::Parti, Passo::Colori] {
                    for chiude in [B, RB] {
                        s.vai(passo);
                        premi(&mut s, RB);
                        assert!(s.vista == PALETTE && s.passo == Passo::Colori && matches!(s.zona, Zona::Variante(_)), "{passo:?}");
                        premi(&mut s, chiude);
                        assert_eq!((s.vista, s.passo), (BASE, passo));
                    }
                }
                // il tasto si legge sul pulsante, e col mouse no
                let scritta = |s: &Stato| s.quadro().0.into_iter().find(|e| e.nome == "TPal").unwrap().testo.unwrap();
                assert_eq!(scritta(&s), if tastiera { "Palette (F2)" } else { "Palette (RB)" });
                // la scritta piu' lunga sta nel suo spazio (180 punti, carattere alto 18)
                (s.vista, s.ps) = (PALETTE, true);
                assert!(scritta(&s).starts_with("Chiudi palette (") && crate::finestra::largo(&scritta(&s), 18.0) < 176.0);
                (s.vista, s.ps) = (BASE, false);
                s.lascia_controller();
                assert_eq!(scritta(&s), "Palette");
            }
        }
        di_prova(&mut s, "");
        s.parti.clear();
    }
    /// Le due barre: la luminosita' parte dal colore vero del pezzo, la lucidita' ha lo scatto su "come nel gioco".
    #[test]
    fn barre() {
        let mut s = STATO.lock().unwrap();
        di_prova(&mut s, "prova barre");
        s.parti = parti::da_nomi(&["BD_M_5080[_body]_a", "BD_M_5080[_farbric]_a", "BD_M_5080[_leather]_a", "BD_M_5080[_metal]_a", "BD_M_5080[_pattern]_a"]);
        let barra = |r: [[i32; 4]; 3], v: usize, k: f32| { let r = fra(r, FERMA[v]); (r[0] + r[2] * k, r[1] + 10.0) };
        // tutta la skin non ha un colore solo: prima se ne sceglie uno
        s.apri_parte(0);
        s.mouse(m(0.0, 0.0, false, false));
        clic(&mut s, barra(BARRA, BASE, 0.9));
        assert!(s.ora.is_none() && parti::di("prova barre").is_empty() && s.avviso.starts_with("Prima"));
        let k = (0..s.parti.len()).find(|i| parti::originale(&s.parti[*i]).is_some_and(|c| in_hsv(c).1 > 0.15) && parti::lucidita("prova barre", &s.parti[*i]).1).unwrap();
        s.apri_parte(k);
        let suo = in_hsv(s.suo().unwrap());
        assert_eq!(s.hsv, suo);
        clic(&mut s, barra(BARRA, BASE, 0.9));
        let nuovo = in_hsv(s.ora.unwrap());
        assert!((nuovo.0 - suo.0).abs() < 0.02 && (nuovo.1 - suo.1).abs() < 0.03 && (nuovo.2 - 0.9).abs() < 0.02, "{suo:?} {nuovo:?}");
        // lucidita', nelle due viste che ce l'hanno
        let quanta = |s: &Stato| parti::lucidita("prova barre", &s.parti[s.attiva]).0.unwrap();
        for v in [BASE, SELETTORE] {
            (s.vista, s.da, s.posa) = (v, v, FERMA[v]);
            clic(&mut s, barra(LUCIDA, v, 0.75));
            assert!((quanta(&s) - 0.5).abs() < 0.01 && s.avviso == "Più lucido: 50%");
            assert!(parti::di("prova barre").keys().any(|k| k.starts_with('=')));
            clic(&mut s, barra(LUCIDA, v, 0.1));
            assert!((quanta(&s) + 0.8).abs() < 0.01 && s.avviso == "Più opaco: 80%");
            clic(&mut s, barra(LUCIDA, v, 0.52));
            assert!(quanta(&s) == 0.0 && !parti::di("prova barre").keys().any(|k| k.starts_with('=')));
        }
        // «Originale» rimette anche i riflessi, e una palette non li tocca
        s.lucida(0.6);
        let prima: Vec<_> = parti::di("prova barre").into_iter().filter(|x| x.0.starts_with('=')).collect();
        s.usa(Zona::Variante(12));
        assert_eq!(parti::di("prova barre").into_iter().filter(|x| x.0.starts_with('=')).collect::<Vec<_>>(), prima);
        s.usa(Zona::Originale);
        assert!(quanta(&s) == 0.0 && s.ora.is_none());
        // tutta la skin insieme, poi col controller a passi
        s.apri_parte(0);
        s.lucida(-0.5);
        assert!((quanta(&s) + 0.5).abs() < 0.01);
        s.usa(Zona::Tutto);
        assert!(quanta(&s) == 0.0 && parti::di("prova barre").is_empty());
        (s.vista, s.da, s.posa, s.pad, s.passo, s.zona, s.sotto) = (BASE, BASE, FERMA[BASE], true, Passo::Colori, Zona::Lucida, None);
        for (verso, quanto) in [(fuoco::DESTRA, 0.1), (fuoco::DESTRA, 0.2), (fuoco::SINISTRA, 0.1), (fuoco::SINISTRA, 0.0), (fuoco::SINISTRA, -0.1)] {
            s.muovi(verso);
            assert!((quanta(&s) - quanto).abs() < 0.01 && s.zona == Zona::Lucida, "{} {quanto}", quanta(&s));
        }
        s.muovi(fuoco::GIU);
        assert_ne!(s.zona, Zona::Lucida);
        // l'interfaccia del gioco non ha riflessi: la barra non c'e'
        (s.skin, s.parti) = (ui::SKIN.into(), ui::sezioni());
        s.apri_parte(0);
        assert!(!s.zone().iter().any(|z| z.0 == Zona::Lucida) && s.quadro().0.iter().any(|e| e.nome == "FLuc" && e.x == FUORI));
        parti::sostituisci("prova barre", &Default::default());
        di_prova(&mut s, "");
        s.parti.clear();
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
        let mezza = |a: usize, b: usize, k: f32| std::array::from_fn(|i| FERMA[a][i] * (1.0 - k) + FERMA[b][i] * k);
        for (nome, skin, vista, posa) in [
            ("controller", "anteprima", BASE, FERMA[BASE]), ("chiuso", "anteprima", BASE, FERMA[BASE]), ("meta", "anteprima", SELETTORE, mezza(BASE, SELETTORE, 0.75)), ("aperto", "anteprima", SELETTORE, FERMA[SELETTORE]),
            ("verso", "anteprima", PALETTE, mezza(BASE, PALETTE, 0.75)), ("palette", "anteprima", PALETTE, FERMA[PALETTE]), ("pelle", "anteprima", PALETTE, FERMA[PALETTE]), ("interfaccia", ui::SKIN, BASE, FERMA[BASE]), ("tinte", ui::SKIN, PALETTE, FERMA[PALETTE]),
        ] {
            if skin == ui::SKIN {
                (s.skin, s.parti) = (skin.into(), ui::sezioni());
                s.apri_parte(0);
            }
            (s.posa, s.vista, s.scorri) = (posa, vista, 0);
            s.dentro = if nome == "pelle" { 'P' } else { 'T' };
            s.sotto = (vista != PALETTE).then(|| s.tastini().len() + 1);
            s.passo = Passo::Colori;
            s.zona = [Zona::Selettore, Zona::Usato(1), Zona::Variante(21)][vista];
            s.pad = nome == "controller";
            if s.pad {
                (s.sotto, s.zona) = (None, Zona::Casella(3));
            }
            let righe: Vec<String> = s.quadro().0.iter().map(|e| format!("{}\t{}\t{}\t{}\t{}\t{}\t{}", e.nome, e.x, e.y, e.sx, e.sy, e.colore.map_or(String::new(), hex), e.testo.clone().unwrap_or("\u{1}".into()))).collect();
            std::fs::write(format!("{dove}/quadro_{nome}.txt"), righe.join("\n")).unwrap();
        }
    }
    /// ANTEPRIMA = cartella: un fotogramma dopo l'altro, per guardare le animazioni fuori dal gioco.
    #[test]
    fn anteprima_moto() {
        let Ok(dove) = std::env::var("ANTEPRIMA") else { return };
        let mut s = STATO.lock().unwrap();
        let foglie = ["Cappuccio", "Gonna di stoffa", "Maniche di stoffa", "Mantello", "Busto", "Cintura", "Colletto", "Maniche di cuoio", "Guanti", "Stivali", "Volto", "Sopracciglia"];
        let foglie = foglie.iter().enumerate().map(|(i, n)| parti::Parte { gruppo: if i < 6 { 'V' } else { 'C' }, ..parti::Parte::nuova(n, n) }).collect();
        (s.skin, s.parti) = ("anteprima moto".into(), parti::con_gruppi("Tutta la skin", &[('V', "Vestiti"), ('C', "Cuoio")], foglie));
        (s.vista, s.posa, s.mosso, s.scorri, s.dentro, s.pad, s.sotto, s.zona, s.presa) = (BASE, FERMA[BASE], None, 0, 'T', false, None, Zona::Niente, Zona::Niente);
        s.avviso.clear();
        let voci = s.voci();
        s.apri_parte(voci[0]);
        s.metti(Some(palette()[0]));
        s.avviso.clear();
        let mut moto = Moto::nuovo();
        for n in 0..240 {
            match n {
                72 => {
                    s.apri_parte(voci[4]);
                    s.metti(Some(palette()[8]));
                }
                120 => s.metti(Some(palette()[3])),
                168 => {
                    s.dentro = 'V';
                    let v = s.voci();
                    s.apri_parte(v[1]);
                }
                _ => {}
            }
            s.avviso.clear();
            let nuovo = [0, 72, 120, 168].contains(&n).then(|| (s.quadro(), s.modo()));
            let q = moto.passa(nuovo, 1.0 / 60.0);
            let righe: Vec<String> = q.0.iter().map(|e| format!("{}\t{}\t{}\t{}\t{}\t{}\t{}", e.nome, e.x, e.y, e.sx, e.sy, e.colore.map_or(String::new(), hex), e.testo.clone().unwrap_or("\u{1}".into()))).collect();
            std::fs::write(format!("{dove}/moto_{n:03}.txt"), righe.join("\n")).unwrap();
        }
        parti::sostituisci("anteprima moto", &Default::default());
        s.parti.clear();
    }
}
