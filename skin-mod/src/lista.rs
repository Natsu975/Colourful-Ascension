//! Sottosezione del tasto 2: una finestra del gioco (la sua lista di comandi) con la nostra schermata 01_071_SkinEditor.
//! A sinistra le parti della skin, accanto il selettore di colore.
use crate::{azione, colore::*, effetti, gioco::*, misure::*, mouse, parti, preset, scena::Pezzo, scrivi, tasti, topo, ui};
use std::{ffi::c_void, sync::Mutex};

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
}
/// Posizione del selettore quando la parte e' originale: luminosita' a meta'.
const SPENTO: (f32, f32, f32) = (0.0, 0.0, 0.5);
const PRONTI_N: i32 = parti::PRONTI.len() as i32;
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
});

fn zona(x: f32, y: f32) -> Zona {
    let dentro = |r: [i32; 4], m: f32| x >= r[0] as f32 - m && x < (r[0] + r[2]) as f32 + m && y >= r[1] as f32 - m && y < (r[1] + r[3]) as f32 + m;
    if dentro(QUAD, 6.0) {
        return Zona::Quadrato;
    }
    if dentro(BARRA, 5.0) {
        return Zona::Barra;
    }
    if dentro(ORIGINALE, 0.0) {
        return Zona::Originale;
    }
    if dentro(TUTTO, 0.0) {
        return Zona::Tutto;
    }
    let [px, py, dx, dy, w, h] = PRESET;
    if let Some(i) = (0..preset::QUANTI as i32).find(|i| dentro([px + dx * (i % 8), py + dy * (i / 8), w, h], 1.0)) {
        return Zona::Preset(i as usize);
    }
    let [vx, vy, dx, dy, w, h] = VARIANTI;
    if let Some(i) = (0..PRONTI_N).find(|i| dentro([vx + dx * (i % 8), vy + dy * (i / 8), w, h], 1.0)) {
        return Zona::Variante(i as usize);
    }
    if dentro(CODICE, 0.0) {
        return Zona::Codice;
    }
    let [cx, cy, passo, lato] = USATI;
    if let Some(i) = (0..16).find(|i| dentro([cx + passo * (i % 2), cy + passo * (i / 2), lato, lato], 2.0)) {
        return Zona::Usato(i as usize);
    }
    let [cx, cy, passo, lato] = CASELLE;
    (0..16).find(|i| dentro([cx + passo * (i % 8), cy + passo * (i / 8), lato, lato], 2.0)).map_or(Zona::Niente, |i| Zona::Casella(i as usize))
}
impl Stato {
    /// Tastini delle categorie, grandi quanto la scritta e messi in fila: (parte, posto fra i nomi, x, y, larghezza).
    fn tastini(&self) -> Vec<(usize, usize, i32, i32, i32)> {
        let [x0, y0, largo, passo, _] = TASTINI;
        let (mut x, mut y) = (x0, y0);
        let mut r = vec![];
        for (i, p) in self.parti.iter().enumerate().filter(|(i, p)| *i == 0 || p.apre.is_some()) {
            let Some(n) = NOMI.iter().position(|n| *n == p.etichetta) else { continue };
            if x + LARGHI[n] > x0 + largo {
                (x, y) = (x0, y + passo);
            }
            r.push((i, n, x, y, LARGHI[n]));
            x += LARGHI[n] + 6;
        }
        r
    }
    /// Sezioni della categoria aperta, ognuna seguita dai suoi dettagli.
    fn voci(&self) -> Vec<usize> {
        let gruppo = |p: &parti::Parte| p.padre.map_or(p.gruppo, |i| self.parti[i].gruppo);
        let solo = self.parti.len() > 1 && self.parti[0].gruppo == 'T';
        (solo as usize..self.parti.len()).filter(|i| self.parti[*i].apre.is_none() && (self.dentro == 'T' || gruppo(&self.parti[*i]) == self.dentro)).collect()
    }
    /// Altezza da cui parte la lista.
    fn cima(&self) -> i32 {
        self.tastini().last().map_or(TASTINI[1], |t| t.3 + TASTINI[3]) + RIGHE[1]
    }
    fn nome(&self, i: usize) -> String {
        let p = &self.parti[i];
        p.padre.map_or(p.etichetta.clone(), |q| format!("{}: {}", self.parti[q].etichetta, p.etichetta.to_lowercase()))
    }
    /// Sceglie la voce n contando prima i tastini e poi la lista.
    fn premi(&mut self, n: usize) {
        let (t, v) = (self.tastini(), self.voci());
        if let Some(x) = t.get(n) {
            (self.dentro, self.scorri) = (self.parti[x.0].gruppo, 0);
            self.apri_parte(x.0);
        } else if let Some(i) = v.get(n - t.len()) {
            // la riga scelta resta in vista
            let (k, posti) = (n - t.len(), RIGHE[4] as usize);
            self.scorri = self.scorri.clamp((k + 1).saturating_sub(posti), k);
            self.apri_parte(*i);
        } else {
            return;
        }
        scrivi(&format!("[menu] scelta {}", self.nome(self.attiva)));
    }
    /// Voce sotto un punto dello schermo.
    fn voce_a(&self, mx: f32, my: f32) -> Option<usize> {
        let (t, h) = (self.tastini(), TASTINI[4]);
        let in_r = |x: i32, y: i32, w: i32, h: i32| mx >= x as f32 && mx < (x + w) as f32 && my >= y as f32 && my < (y + h) as f32;
        if let Some(k) = t.iter().position(|t| in_r(t.2, t.3, t.4, h)) {
            return Some(k);
        }
        let quante = self.voci().len().saturating_sub(self.scorri).min(RIGHE[4] as usize);
        (0..quante).find(|k| in_r(RIGHE[0], self.cima() + RIGHE[3] * *k as i32, RIGHE[2], RIGHE[3])).map(|k| t.len() + self.scorri + k)
    }
    fn rotella(&mut self, scatti: i32) {
        let ultimo = self.voci().len().saturating_sub(RIGHE[4] as usize) as i32;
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
            self.avviso = format!("Preset {} vuoto: clic destro per salvare", i + 1);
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
            let (n, t) = (VOCI[0] as usize, self.tastini());
            let giu = (voce + n - prima) % n <= n / 2;
            let v = self.voci();
            let ora = v.iter().position(|i| *i == self.attiva).map(|k| k + t.len()).or(t.iter().position(|x| x.0 == self.attiva)).unwrap_or(0);
            let tutte = t.len() + v.len();
            self.premi(if giu { (ora + 1) % tutte } else { (ora + tutte - 1) % tutte });
        }
    }
    fn mouse(&mut self, m: mouse::Mouse) {
        let (premuto, destro) = (m.sinistro && !self.sinistro, m.destro && !self.destro);
        (self.sinistro, self.destro) = (m.sinistro, m.destro);
        let sotto = self.voce_a(m.x, m.y);
        self.ridisegna |= sotto != std::mem::replace(&mut self.sotto, sotto);
        if destro {
            // tasto destro su una casella: ci salva il colore attuale
            if let (Zona::Casella(i), Some(c)) = (zona(m.x, m.y), self.ora) {
                cambia(i, c);
                self.ridisegna = true;
            }
            if let Zona::Preset(i) = zona(m.x, m.y) {
                self.salva_preset(i);
            }
        }
        // il nome della variante sotto il puntatore
        if let (Zona::Variante(i), false) = (zona(m.x, m.y), m.sinistro) {
            let nome = format!("{}: {}", self.rapidi().map_or("Variante", |r| r.0), self.varianti()[i].0);
            if self.avviso != nome {
                self.avviso = nome;
                self.ridisegna = true;
            }
        }
        if premuto {
            self.presa = zona(m.x, m.y);
            if self.presa != Zona::Codice && self.codice.take().is_some() {
                self.ridisegna = true;
            }
            if let Some(n) = sotto {
                self.clic = Some(std::time::Instant::now());
                self.premi(n);
            }
            match self.presa {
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
                    self.avviso = format!("{}: {}", self.rapidi().map_or("Variante", |r| r.0), self.varianti()[i].0);
                    scrivi(&format!("[menu] {}", self.avviso));
                }
                Zona::Usato(i) => {
                    if let Some(c) = parti::usati(&self.skin).get(i).copied() {
                        self.hsv = in_hsv(c);
                        self.metti(Some(c));
                    }
                }
                Zona::Codice => {
                    let t = self.codice.take().unwrap_or_else(|| hex(self.ora.unwrap_or(da_hsv(self.hsv.0, self.hsv.1, self.hsv.2)))[1..].into());
                    // il cursore va davanti alla cifra cliccata
                    self.cursore = (((m.x - CODICE[0] as f32 - CODICE[2] as f32 / 2.0) / 11.0 + 2.5).max(0.0) as usize).min(t.len());
                    self.codice = Some(t);
                    self.avviso = "Cambia le cifre, o Ctrl+V. Invio: fatto".into();
                    self.ridisegna = true;
                }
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
        if !m.sinistro {
            self.presa = Zona::Niente;
            return;
        }
        let fra = |v: f32, da: i32, lungo: i32| ((v - da as f32) / lungo as f32).clamp(0.0, 1.0);
        let nuovo = match self.presa {
            Zona::Quadrato => (fra(m.x, QUAD[0], QUAD[2]).min(0.9999), 1.0 - fra(m.y, QUAD[1], QUAD[3]), self.hsv.2),
            Zona::Barra => (self.hsv.0, self.hsv.1, fra(m.x, BARRA[0], BARRA[2])),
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
    fn varianti(&self) -> [(&'static str, Rgb, Rgb); PRONTI_N as usize] {
match self.rapidi() {
            Some((_, v)) => v.map(|x| (x.0, x.1, x.1)),
            None if self.skin == ui::SKIN => ui::VARIANTI,
            None => parti::PRONTI.map(|p| (p.0, p.1, p.3)),
        }
    }
    unsafe fn disegna(&self, radice: usize) -> usize {
        let mut mancanti = 0;
        let mut con = |nome: &str, fai: &dyn Fn(&Pezzo)| match Pezzo::trova(radice, &if nome.starts_with("Voci/") { nome.to_string() } else { format!("Skin/{nome}") }) {
            Some(p) => fai(&p),
            None => mancanti += 1,
        };
        let (t, v, cima) = (self.tastini(), self.voci(), self.cima());
        let tinta = |c: Rgb| ui::principale().map_or(c, |t| dal_blu(c, t));
        let sfondo = |scelta: bool, n: usize| tinta(if scelta { [0x4a, 0x5a, 0x90] } else if self.sotto == Some(n) { [0x32, 0x3e, 0x66] } else { PULSANTI });
        for n in 0..NOMI.len() {
            let k = t.iter().position(|t| t.1 == n);
            let (x, y) = k.map_or((-3000.0, 0.0), |k| (t[k].2 as f32, t[k].3 as f32));
            con(&format!("Voci/O{n}"), &|p| (p.sposta(x, y), p.colora(tinta(LINEE))).1);
            con(&format!("Voci/G{n}"), &|p| (p.sposta(x, y), p.colora(sfondo(k.is_some_and(|k| self.parti[t[k].0].gruppo == self.dentro), k.unwrap_or(usize::MAX)))).1);
            con(&format!("Voci/W{n}"), &|p| p.sposta(x, y));
        }
        for k in 0..RIGHE[4] as usize {
            // le righe che non servono escono dallo schermo
            let i = v.get(self.scorri + k).copied();
            let (x, y) = (if i.is_some() { RIGHE[0] as f32 } else { -3000.0 }, (cima + RIGHE[3] * k as i32) as f32);
            con(&format!("Voci/R{k}/Text"), &|p| p.scrivi(&i.map_or(String::new(), |i| self.nome(i))));
            con(&format!("Voci/R{k}"), &|p| p.sposta(x, y + 4.0));
            con(&format!("Voci/B{k}"), &|p| (p.sposta(x, y), p.colora(sfondo(i == Some(self.attiva), t.len() + self.scorri + k))).1);
        }
        // fiamme e spiriti come si vedranno in partita, sotto le voci della Rediviva
        let evoca = self.dentro == 'B' && self.parti.iter().any(|p| p.membri.len() == 1 && p.membri[0] == effetti::FIAMME);
        let y = (cima + RIGHE[3] * effetti::CHIAVI.len() as i32 + 8) as f32;
        let suoi = if evoca { parti::di(&self.skin) } else { Default::default() };
        let centro = |i: usize| RIGHE[0] as f32 + if i < 3 { 85.0 } else { 205.0 };
        for (i, (chiave, c, forza)) in effetti::ANTEPRIMA.into_iter().enumerate() {
            let scelto = parti::colore_effetto(chiave, &suoi);
            con(&format!("Voci/E{i}"), &|p| {
                // gli strati interni della fiamma poggiano alla stessa base
                p.sposta(if evoca { centro(i) } else { -3000.0 }, y + [0.0, 24.0, 48.0, 0.0, 0.0][i]);
                p.colora(scelto.map_or(c, |t| effetti::tingi_byte(c, t, forza)));
            });
        }
        for (i, x) in [(5, 0), (6, 3)] {
            con(&format!("Voci/E{i}"), &|p| p.sposta(if evoca { centro(x) - 55.0 } else { -3000.0 }, y + 86.0));
        }
        let posti = RIGHE[4] as usize;
        con("Voci/Scorri", &|p| {
            let corsa = (RIGHE[3] * RIGHE[4] - 44) as f32;
            p.sposta(if v.len() > posti { 354.0 } else { -3000.0 }, cima as f32 + corsa * self.scorri as f32 / v.len().saturating_sub(posti).max(1) as f32);
            p.colora(tinta([0x8c, 0x9a, 0xc0]));
        });
        let (h, s, v) = self.hsv;
        let grigio = [90, 90, 96];
        // la finestra segue il colore scelto per l'interfaccia
        let interfaccia = ui::principale();
        let blu = |c: Rgb| interfaccia.map_or(c, |t| dal_blu(c, t));
        for (n, c) in [("L0", LINEE), ("F0", BUIO), ("L1", LINEE), ("L2", LINEE), ("L3", LINEE), ("L4", LINEE), ("L5", LINEE), ("L6", if self.codice.is_some() { [0xc8, 0xb4, 0x78] } else { LINEE }), ("F6", BUIO), ("Orig", PULSANTI), ("Tutto", PULSANTI)] {
            con(n, &|p| p.colora(blu(c)));
        }
        con("Cur", &|p| p.sposta(QUAD[0] as f32 + h * QUAD[2] as f32, QUAD[1] as f32 + (1.0 - s) * QUAD[3] as f32));
        con("CurV", &|p| p.sposta(BARRA[0] as f32 + v * BARRA[2] as f32, BARRA[1] as f32));
        con("Base", &|p| p.colora(da_hsv(h, s, 1.0)));
        con("Prima", &|p| p.colora(self.prima.unwrap_or(grigio)));
        con("Dopo", &|p| p.colora(self.ora.unwrap_or(grigio)));
        con("Rgb/Text", &|p| p.scrivi(&self.ora.map_or("Originale".into(), |c| format!("RGB {} {} {}", c[0], c[1], c[2]))));
        con("Hex/Text", &|p| p.scrivi(&match &self.codice {
            Some(t) => format!("#{}|{}", &t[..self.cursore], &t[self.cursore..]),
            None => self.ora.map_or("Scrivi codice".into(), hex),
        }));
        con("Titolo/Text", &|p| p.scrivi(&self.parti.get(self.attiva).map_or(String::new(), |p| match p.padre {
            Some(i) => format!("{}: {}", self.parti[i].etichetta, p.etichetta.to_lowercase()),
            None => p.etichetta.clone(),
        })));
        for (i, c) in palette().into_iter().enumerate() {
            con(&format!("C{i}"), &|p| p.colora(c));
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
            for j in 0..3 {
                con(&format!("P{i}_{j}"), &|p| p.colora(tre.get(j).or(tre.last()).copied().unwrap_or(blu([22, 27, 44]))));
            }
            con(&format!("N{i}/Text"), &|p| p.scrivi(&if tre.is_empty() { (i + 1).to_string() } else { String::new() }));
        }
        for (i, v) in self.varianti().iter().enumerate() {
            con(&format!("V{i}_0"), &|p| p.colora(v.1));
            con(&format!("V{i}_1"), &|p| p.colora(v.2));
        }
        con("TVar/Text", &|p| p.scrivi(match self.dentro {
            'P' => "Colori rapidi della pelle",
            'H' => "Colori rapidi dei capelli",
            _ => "Varianti pronte",
        }));
        let usati = parti::usati(&self.skin);
        for i in 0..16 {
            con(&format!("U{i}"), &|p| p.colora(usati.get(i).copied().unwrap_or(blu([22, 27, 44]))));
        }
        con("Info/Text", &|p| p.scrivi(if self.avviso.is_empty() { "Clic sinistro: usa   Clic destro: salva" } else { &self.avviso }));
        mancanti
    }
}

const LINEE: Rgb = [0x3a, 0x44, 0x60];
const BUIO: Rgb = [0x0a, 0x0d, 0x18];
const PULSANTI: Rgb = [0x18, 0x22, 0x40];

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
        s.avviso.clear();
        s.codice = None;
        (s.dentro, s.scorri, s.sotto, s.clic) = ('T', 0, None, None);
        s.apri_parte(0);
    }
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
    fot.write(Funzione::nuova(&FOTOGRAMMA));
    (*fot).pronta();
    let formato = largo("%s");
    // otto pulsanti fissi: il nome ce lo scriviamo sopra noi
    for i in 0..VOCI[0] as usize {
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
    s.segui(leggi(dialogo + 0xde8 + 0xd4) & 0xffff_ffff, m.map(|m| (m.x, m.y)));
    if let Some(m) = m {
        s.mouse(m);
    }
    // rotella sulla lista
    topo::ascolta();
    let scatti = topo::ROTELLA.swap(0, std::sync::atomic::Ordering::SeqCst) / 120;
    if scatti != 0 && m.is_some_and(|m| m.x < 370.0) {
        s.rotella(scatti);
    }
    if s.ridisegna {
        let mancanti = s.disegna(dialogo + 0x120);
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
    #[test]
    fn selettore() {
        let mut s = STATO.lock().unwrap();
        (s.sinistro, s.destro) = (true, true);
        // il clic che ha aperto la finestra non conta
        s.mouse(m(500.0, 400.0, true, false));
        assert_eq!(s.ora, None);
        s.mouse(m(500.0, 400.0, false, false));
        // angolo in alto a sinistra: rosso a meta' luminosita'; trascinando fuori resta nel bordo
        s.mouse(m(395.0, 330.0, true, false));
        assert_eq!(s.ora, Some([128, 0, 0]));
        s.mouse(m(0.0, 2000.0, true, false));
        assert_eq!(s.ora, Some([128, 128, 128]));
        s.mouse(m(0.0, 0.0, false, false));
        s.mouse(m(595.0, 660.0, true, false)); // barra a meta'
        assert_eq!(s.ora, Some([128, 128, 128]));
        s.mouse(m(0.0, 0.0, false, false));
        let prima = palette();
        s.mouse(m(400.0, 790.0, false, true)); // destro sulla casella 0: la modifica
        assert_eq!(palette()[0], [128, 128, 128]);
        assert_eq!(palette()[1..], prima[1..]);
        s.mouse(m(450.0, 840.0, true, false)); // casella 9: la usa
        assert_eq!(s.ora, Some(prima[9]));
        s.mouse(m(0.0, 0.0, false, false));
        s.mouse(m(600.0, 900.0, true, false));
        assert_eq!(s.ora, None);
        s.mouse(m(0.0, 0.0, false, false));
        assert_eq!(zona(700.0, 900.0), Zona::Tutto);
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
        let y = s.cima() as f32;
        s.mouse(m(200.0, y + 50.0, true, false)); // clic sulla seconda riga
        assert_eq!(s.attiva, 1);
        s.mouse(m(0.0, 0.0, false, false));
        // categorie: i tastini stanno nella colonna, ognuno mostra solo le sue sezioni
        let foglie = (0..12).map(|i| parti::Parte { gruppo: if i < 10 { 'V' } else { 'M' }, ..parte(&format!("p{i}")) }).chain([parti::Parte { gruppo: 'H', ..parte("capelli") }]).collect();
        let tre = std::mem::replace(&mut s.parti, parti::con_gruppi("Tutta la skin", &[('V', "Vestiti"), ('M', "Armatura"), ('H', "Capelli")], foglie));
        let t = s.tastini();
        assert_eq!(t.iter().map(|t| NOMI[t.1]).collect::<Vec<_>>(), ["Tutta la skin", "Vestiti", "Armatura", "Capelli"]);
        assert!(t.iter().all(|t| t.2 >= 74 && t.2 + t.4 <= 346) && t.windows(2).all(|w| w[1].3 > w[0].3 || w[1].2 > w[0].2 + w[0].4));
        let nomi = |s: &Stato| s.voci().into_iter().map(|i| s.nome(i)).collect::<Vec<_>>();
        assert_eq!(nomi(&s).len(), 13);
        s.mouse(m((t[2].2 + 5) as f32, (t[2].3 + 5) as f32, true, false));
        s.mouse(m(0.0, 0.0, false, false));
        assert_eq!((nomi(&s), s.nome(s.attiva)), (vec!["p10".into(), "p11".into()], "Armatura".into()));
        s.premi(1);
        s.rotella(-20); // in fondo, non oltre
        assert_eq!((nomi(&s).len(), s.scorri), (10, 4));
        let y = s.cima() as f32;
        s.mouse(m(200.0, y + 5.0, true, false));
        s.mouse(m(0.0, 0.0, false, false));
        assert_eq!(s.nome(s.attiva), "p4");
        // tutti i nomi delle categorie hanno il loro tastino
        for v in [ui::sezioni()] {
            assert!(v.iter().filter(|p| p.apre.is_some() || p.gruppo == 'T').all(|p| NOMI.contains(&p.etichetta.as_str())));
        }
        // capelli aperti: le varianti diventano colori rapidi e cambiano solo loro
        s.skin = "prova rapidi".into();
        s.premi(3);
        s.mouse(m((VARIANTI[0] + VARIANTI[2] * 7 + 5) as f32, (VARIANTI[1] + VARIANTI[3] * 3 + 5) as f32, true, false));
        s.mouse(m(0.0, 0.0, false, false));
        assert_eq!(parti::di("prova rapidi"), [("capelli".to_string(), parti::CHIOME[31].1)].into());
        (s.dentro, s.scorri) = ('T', 0);
        s.parti = tre;
        // preset: salva i colori di adesso, li ritrova dopo averli cambiati
        s.skin = "prova".into();
        s.apri_parte(1);
        s.metti(Some([10, 20, 30]));
        s.mouse(m(0.0, 0.0, false, false));
        s.mouse(m(80.0 + 34.0, 724.0, false, true)); // destro sulla casella 2
        assert_eq!(preset::prendi("prova", 1), Some([("b".to_string(), [10, 20, 30])].into()));
        s.mouse(m(0.0, 0.0, false, false));
        s.metti(Some([200, 0, 0]));
        s.apri_parte(0);
        s.metti(Some([0, 200, 0]));
        s.mouse(m(80.0 + 34.0 * 4.0, 724.0, true, false)); // casella 5, vuota: non cambia niente
        assert_eq!(scelta("b"), Some([200, 0, 0]));
        s.mouse(m(0.0, 0.0, false, false));
        s.mouse(m(80.0 + 34.0, 724.0, true, false));
        assert_eq!((scelta("a"), scelta("b"), s.ora), (None, Some([10, 20, 30]), None));
        s.mouse(m(0.0, 0.0, false, false));
        // colori usati: un clic li rimette su un'altra parte
        s.mouse(m(840.0, 340.0, true, false));
        assert_eq!(scelta("a"), Some([10, 20, 30]));
        s.mouse(m(0.0, 0.0, false, false));
        // codice: si modifica quello presente (0A141E), un tasto tenuto premuto conta una volta
        s.mouse(m(646.0 + 75.0 - 11.0 * 0.3, 738.0, true, false)); // sulla terza cifra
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
        s.mouse(m(700.0, 738.0, true, false));
        s.mouse(m(0.0, 0.0, false, false));
        s.digita(vec![0x11, 0x56], || Some([1, 2, 3]));
        assert_eq!(scelta("a"), Some([1, 2, 3]));
        // originale e tutto originale
        s.mouse(m(600.0, 900.0, true, false));
        assert_eq!((scelta("a"), scelta("b"), s.ora), (None, Some([10, 20, 30]), None));
        s.mouse(m(0.0, 0.0, false, false));
        s.mouse(m(700.0, 900.0, true, false));
        assert_eq!(scelta("b"), None);
        s.mouse(m(0.0, 0.0, false, false));
    }
}
