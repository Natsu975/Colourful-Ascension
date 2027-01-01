//! Quello che hanno in comune le finestre fatte coi pezzi del gruppo "Arena" di 01_071_SkinEditor: disegno, mouse,
//! tastiera, controller, ricerca ed elenchi. Ogni finestra (`arena`, `reliquia`) dice solo cosa mostra e cosa fa.
use crate::{comando, fuoco, gioco::*, icone, indietro, lista::{porta, Quadro, Riquadro, FUORI}, misure::*, mouse, scrivi, suoni::{self, Suono}, tasti, topo, ui};
use std::{fmt::Debug, sync::Mutex, time::Instant};

pub const RB: u32 = 0x20;
pub const LT: u32 = 0x40;
pub const RT: u32 = 0x80;
pub const X: u32 = 0x400;
/// Finestra intera.
pub const FINESTRA: Riquadro = [50.0, 112.0, 1820.0, 868.0];
pub const MENU_Y: [f32; 2] = [196.0, 872.0];
pub const SPAZIO: f32 = 14.0;
pub const APERTURA: f32 = 0.32;
pub const ALLARGA: f32 = 0.22;
pub const RIGA_ALTA: f32 = 40.0;

/// Chi comanda: col mouse il riquadro sta sotto il puntatore.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fonte {
    Mouse,
    Tastiera,
    Controller,
}
/// Tasti e cosa fanno.
pub type Guida = (Vec<&'static str>, &'static str);
/// Dove comincia la fila dei nostri comandi: dopo "OK" e "Indietro", alla stessa altezza.
const GUIDA: [f32; 2] = [630.0, 947.0];
pub struct Nomi {
    pub lb: &'static str,
    pub rb: &'static str,
    pub lt: &'static str,
    pub rt: &'static str,
    pub x: &'static str,
    pub y: &'static str,
}
/// Quali tasti mostra il gioco nella sua barra: 0 non si sa, 1 tastiera, 2 controller.
static MOSTRA: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
/// Nomi dei tasti, dello stesso tipo che mostra il gioco.
pub fn nomi_tasti(fonte: Fonte, ps: bool) -> Nomi {
    let pad = match MOSTRA.load(std::sync::atomic::Ordering::SeqCst) {
        0 => fonte == Fonte::Controller,
        m => m == 2,
    };
    nomi(pad, ps)
}
pub fn nomi(pad: bool, ps: bool) -> Nomi {
    let [lb, rb, lt, rt, x, y] = match (pad, ps) {
        (true, true) => ["L1", "R1", "L2", "R2", "Quadrato", "Triangolo"],
        (true, false) => ["LB", "RB", "LT", "RT", "X", "Y"],
        _ => ["F1", "F2", "1", "2", "4", "3"],
    };
    Nomi { lb, rb, lt, rt, x, y }
}
/// Elenco disegnato: riquadro, righe che ci stanno, cursore della barra.
pub type Elenco = (Riquadro, usize, Option<Riquadro>);
/// Riga di un elenco. `nota`: scritta piccola a destra, col suo colore; `icona`: nome dell'immagine, o vuoto.
pub struct Voce {
    pub icona: String,
    pub testo: String,
    pub nota: (&'static str, &'static str),
    /// Spazio lasciato libero a destra per altre caselle.
    pub destra: f32,
    pub scelta: bool,
    pub spenta: bool,
}
/// Quello che si vede: elementi da portare sullo schermo e zone da premere.
pub struct Vista<A> {
    pub quadro: Quadro,
    pub zone: Vec<(Riquadro, A)>,
    /// Elenco: riquadro, righe che ci stanno, cursore della barra.
    pub elenco: Option<Elenco>,
    /// Pezzi che non bastavano: deve restare 0.
    pub mancati: usize,
}

/// Larghezza di una scritta nel carattere del gioco, come in crea_gfx.py.
pub fn largo(t: &str, px: f32) -> f32 {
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
pub const VERDE: &str = "#7ce38b";
pub const ROSSO: &str = "#ff7466";
pub const ORO: &str = "#ecca72";
/// Lo stesso dei pezzi grigi, per le righe di piu' colori.
pub const GRIGIO: &str = "#868990";
/// I testi del gioco sono html: questi segni vanno scritti cosi', altrimenti spariscono.
fn pulito(t: &str) -> String {
    t.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}
fn rgb(c: &str) -> crate::colore::Rgb {
    std::array::from_fn(|i| u8::from_str_radix(&c[1 + 2 * i..3 + 2 * i], 16).unwrap_or(255))
}
pub fn taglia(t: &str, px: f32, w: f32) -> String {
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
/// La prima grandezza con cui `t` sta in `w`, o l'ultima.
pub fn misura(t: &str, w: f32, grandezze: &[f32]) -> f32 {
    grandezze.iter().copied().find(|px| largo(t, *px) <= w).unwrap_or(grandezze[grandezze.len() - 1])
}
/// A capo fra le parole, al massimo `n` righe.
pub fn a_capo(t: &str, px: f32, w: f32, n: usize) -> Vec<String> {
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
pub fn semplice(t: &str) -> String {
    t.to_lowercase().chars().map(|c| match c {
        'à' | 'á' => 'a',
        'è' | 'é' => 'e',
        'ì' | 'í' => 'i',
        'ò' | 'ó' => 'o',
        'ù' | 'ú' => 'u',
        c => c,
    }).collect()
}
pub fn dentro(r: Riquadro, x: f32, y: f32) -> bool {
    x >= r[0] && x < r[0] + r[2] && y >= r[1] && y < r[1] + r[3]
}
pub fn misto(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
/// Parte veloce e arriva piano, come nella bozza.
pub fn morbido(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

// ---- disegno: ogni pezzo si prende dal mucchio dei suoi, contati in crea_gfx.py ----
pub struct Tela<A> {
    pub q: Quadro,
    pub usati: [usize; ARENA_PEZZI.len()],
    pub zone: Vec<(Riquadro, A)>,
    pub mancati: usize,
}
#[derive(Clone, Copy, PartialEq)]
pub enum P {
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
    Icona,
    Rombo,
}
impl<A: Copy + PartialEq> Tela<A> {
    pub fn nuova() -> Self {
        Tela { q: Quadro::default(), usati: [0; ARENA_PEZZI.len()], zone: vec![], mancati: 0 }
    }
    pub fn nome(&mut self, p: P) -> String {
        let (lettera, quanti) = ARENA_PEZZI[p as usize];
        let n = self.usati[p as usize];
        self.usati[p as usize] += 1;
        if n >= quanti {
            self.mancati += 1;
            return format!("{lettera}0");
        }
        format!("{lettera}{n}")
    }
    pub fn cornice(&mut self, p: P, r: Riquadro) {
        let k = match p {
            P::Pannello => PANN,
            P::Casella => CASELLA,
            P::Bottone => BOTTONE,
            _ => CURSORE,
        };
        let n = self.nome(p);
        self.q.cornice(&n, k, Some(r));
    }
    pub fn linea(&mut self, p: P, x: f32, y: f32, w: f32) {
        let n = self.nome(p);
        self.q.scala(&n, x, y, w / LINEA[0], 1.0);
    }
    pub fn filo(&mut self, x: f32, y: f32, h: f32) {
        let n = self.nome(P::Filo);
        self.q.scala(&n, x, y, 1.0, h / VERTICALE[1]);
    }
    /// Scritta a sinistra, centrata in altezza su `y`, tagliata a `w`.
    pub fn scritta(&mut self, x: f32, y: f32, w: f32, px: f32, grigio: bool, t: &str) {
        let n = self.nome(if grigio { P::Grigio } else { P::Testo });
        let k = px / 20.0;
        // la casella di testo ha un margine di 2: senza toglierlo le scritte di misure diverse non sono allineate
        self.q.scala(&n, x - 2.0 * k, y - 13.0 * k, k, k).testo = Some(pulito(&taglia(t, px, w)));
    }
    pub fn colorata(&mut self, x: f32, y: f32, w: f32, px: f32, colore: &str, t: &str) {
        let n = self.nome(P::Testo);
        let k = px / 20.0;
        self.q.scala(&n, x - 2.0 * k, y - 13.0 * k, k, k).testo = Some(format!("<font color='{colore}'>{}</font>", pulito(&taglia(t, px, w))));
    }
    /// Una riga di parole coi loro colori; un colore vuoto e' quello normale. Non viene tagliata.
    pub fn mista(&mut self, x: f32, y: f32, px: f32, v: &[(&str, String)]) {
        let n = self.nome(P::Testo);
        let k = px / 20.0;
        let t = v.iter().map(|(c, t)| if c.is_empty() { pulito(t) } else { format!("<font color='{c}'>{}</font>", pulito(t)) }).collect();
        self.q.scala(&n, x - 2.0 * k, y - 13.0 * k, k, k).testo = Some(t);
    }
    /// Icona del gioco, larga e alta `lato`; `nome` come MENU_ItemIcon_19132.
    pub fn icona(&mut self, x: f32, y: f32, lato: f32, nome: &str) {
        self.immagine([x, y, lato, lato], nome);
    }
    /// Immagine del gioco, anche non quadrata.
    pub fn immagine(&mut self, [x, y, w, h]: Riquadro, nome: &str) {
        let n = self.nome(P::Icona);
        let (kx, ky) = (w / 40.0, h / 40.0);
        self.q.scala(&n, x - 2.0 * kx, y - 2.0 * ky, kx, ky).testo = Some(format!("<img src='img://{nome}' width='40' height='40' vspace='0'>"));
    }
    /// Rombo colorato col centro in (x, y).
    pub fn rombo(&mut self, x: f32, y: f32, lato: f32, colore: &str) {
        let n = self.nome(P::Rombo);
        self.q.scala(&n, x - lato / 2.0, y - lato / 2.0, lato / 20.0, lato / 20.0).colore = Some(rgb(colore));
    }
    pub fn centro(&mut self, r: Riquadro, px: f32, t: &str) {
        let n = self.nome(P::Centro);
        let k = px / 18.0;
        self.q.scala(&n, r[0] + r[2] / 2.0 - 200.0 * k, r[1] + r[3] / 2.0 - 12.0 * k, k, k).testo = Some(pulito(&taglia(t, px, r[2] - 10.0)));
    }
    /// Nome che puo' andare su due righe, centrato in altezza.
    pub fn nome_lungo(&mut self, r: Riquadro, px: f32, colore: Option<&str>, t: &str) {
        let y = r[1] + r[3] / 2.0;
        if largo(t, px) <= r[2] {
            return self.scritta_di(r[0], y, r[2], px, colore, t);
        }
        let righe = a_capo(t, 16.0, r[2], 2);
        let su = (righe.len() - 1) as f32 * 10.0;
        for (i, t) in righe.iter().enumerate() {
            self.scritta_di(r[0], y - su + 20.0 * i as f32, r[2], 16.0, colore, t);
        }
    }
    fn scritta_di(&mut self, x: f32, y: f32, w: f32, px: f32, colore: Option<&str>, t: &str) {
        match colore {
            Some(c) => self.colorata(x, y, w, px, c, t),
            None => self.scritta(x, y, w, px, false, t),
        }
    }
    /// I nostri comandi in fila accanto a quelli del gioco, con i tasti disegnati allo stesso modo.
    pub fn guida(&mut self, v: &[Guida]) {
        let mut x = GUIDA[0];
        for (tasti, cosa) in v {
            for t in tasti {
                let w = (largo(t, 17.0) + 14.0).max(30.0);
                self.cornice(P::Casella, [x, GUIDA[1] - 15.0, w, 30.0]);
                self.centro([x, GUIDA[1] - 15.0, w, 30.0], 17.0, t);
                x += w + 5.0;
            }
            let cosa = format!(":{cosa}");
            let w = largo(&cosa, 22.0);
            self.scritta(x - 1.0, GUIDA[1], w + 24.0, 22.0, false, &cosa);
            x += w + 26.0;
        }
    }
    pub fn titolo(&mut self, x: f32, y: f32, w: f32, t: &str) {
        self.scritta(x, y + 16.0, w, 24.0, false, t);
        self.linea(P::Linea, x, y + 34.0, w);
    }
    pub fn tastino(&mut self, r: Riquadro, t: &str, acceso: bool, a: A) {
        self.cornice(P::Casella, r);
        if acceso {
            self.cornice(P::Cursore, r);
        }
        self.centro(r, 17.0, t);
        self.zone.push((r, a));
    }
    /// Tastini in fila, a capo quando finisce lo spazio; restituisce dove finiscono.
    pub fn fila(&mut self, x: f32, y: f32, w: f32, v: &[(String, bool, A)]) -> f32 {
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
impl<A: Copy + PartialEq> Tela<A> {
    pub fn barra_cerca(&mut self, r: Riquadro, scrive: bool, testo: &str, cosa: &str, a: A) {
        self.cornice(P::Casella, r);
        if scrive {
            self.cornice(P::Cursore, r);
        }
        let t = if scrive { format!("{testo}|") } else if testo.is_empty() { format!("Cerca {cosa}") } else { testo.into() };
        self.scritta(r[0] + 12.0, r[1] + r[3] / 2.0, r[2] - 20.0, 17.0, !scrive && testo.is_empty(), &t);
        self.zone.push((r, a));
    }
    pub fn elenco(&mut self, [x, y, w, h]: Riquadro, righe: &[Voce], scorri: usize, a: impl Fn(usize) -> A) -> Elenco {
        let posti = ((h / RIGA_ALTA) as usize).max(1);
        let alta = posti as f32 * RIGA_ALTA;
        let da = scorri.min(righe.len().saturating_sub(posti));
        let lunga = righe.len() > posti;
        let l = if lunga { w - 16.0 } else { w };
        for (k, r) in righe.iter().enumerate().skip(da).take(posti) {
            let q = [x, y + (k - da) as f32 * RIGA_ALTA, l - r.destra, RIGA_ALTA];
            self.linea(P::Tenue, x + 8.0, q[1] + RIGA_ALTA - 3.0, l - 16.0);
            if r.scelta {
                self.cornice(P::Cursore, [q[0], q[1], q[2], q[3] - 3.0]);
            }
            let da = if r.icona.is_empty() { 16.0 } else { 52.0 };
            if da > 16.0 {
                self.icona(x + 12.0, q[1] + 3.0, 32.0, &r.icona);
            }
            let l = l - r.destra;
            let mut spazio = l - 14.0 - da;
            if !r.nota.0.is_empty() {
                let n = largo(r.nota.0, 15.0) + 8.0;
                self.colorata(x + l - 12.0 - n, q[1] + RIGA_ALTA / 2.0 - 1.0, n + 8.0, 15.0, r.nota.1, r.nota.0);
                spazio -= n + 10.0;
            }
            // un nome lungo si scrive piu' piccolo prima di tagliarlo
            let px = if largo(&r.testo, 20.0) > spazio { 16.5 } else { 20.0 };
            self.scritta(x + da, q[1] + RIGA_ALTA / 2.0 - 1.0, spazio, px, r.spenta, &r.testo);
            self.zone.push((q, a(k)));
        }
        if righe.is_empty() {
            self.scritta(x + 16.0, y + 20.0, w - 30.0, 18.0, true, "Nessun risultato");
        }
        let barra = lunga.then(|| {
            self.filo(x + w - 8.0, y, alta);
            let h = (alta * posti as f32 / righe.len() as f32).max(34.0);
            let b = [x + w - 8.0, y + (alta - h) * da as f32 / (righe.len() - posti) as f32, 5.0, h];
            self.q.scala("Z0", b[0], b[1], 1.0, h / 100.0).colore = Some(chiaro());
            b
        });
        ([x, y, w, alta], posti, barra)
    }
    /// Riquadro su `fuoco`, e fuori dallo schermo tutto quello che non serve.
    pub fn finita(mut self, fuoco: Option<A>, coi_tasti: bool, elenco: Option<Elenco>) -> Vista<A> {
        let anello = fuoco.and_then(|f| self.zone.iter().find(|x| x.1 == f)).map(|x| x.0);
        let anello = anello.map(|[x, y, w, h]| if coi_tasti { [x - 2.0, y - 2.0, w + 4.0, h + 4.0] } else { [x, y, w, h] });
        self.q.cornice("F0", ANELLO, anello);
        if !matches!(elenco, Some((_, _, Some(_)))) {
            self.q.metti("Z0", FUORI, 0.0).colore = Some([255; 3]);
        }
        for (p, (lettera, quanti)) in ARENA_PEZZI.iter().enumerate() {
            for n in self.usati[p]..*quanti {
                self.q.metti(&format!("{lettera}{n}"), FUORI, 0.0);
            }
        }
        Vista { quadro: self.q, zone: self.zone, elenco, mancati: self.mancati }
    }
}
pub fn chiaro() -> crate::colore::Rgb {
    let c = [0xb4, 0xc4, 0xf0];
    ui::principale().map_or(c, |t| crate::colore::dal_blu(c, t))
}

// ---- nel gioco ----
/// Quello che la parte comune tocca di ogni finestra.
pub struct Mani<'a, A> {
    pub fonte: &'a mut Fonte,
    pub fuoco: &'a mut Option<A>,
    pub ps: &'a mut bool,
    pub presa: &'a mut Option<f32>,
    pub scrive: &'a mut bool,
    pub testo: &'a mut String,
    pub scorri: &'a mut usize,
}
pub trait Schermo {
    type Az: Copy + PartialEq + Debug;
    /// Nome nel registro.
    const NOME: &'static str;
    fn mani(&mut self) -> Mani<'_, Self::Az>;
    /// Come si vede adesso e come si vedra' ad animazione finita.
    fn vista(&self) -> Vista<Self::Az>;
    fn finale(&self) -> Vista<Self::Az>;
    /// Avanza le animazioni; vero se qualcosa e' cambiato.
    fn passa(&mut self, dt: f32) -> bool;
    fn nata(&self) -> bool;
    fn premi(&mut self, tasti: u32);
    fn clicca(&mut self, a: Self::Az);
    fn indietro(&mut self);
    /// Indietro chiude la finestra del gioco solo se non c'e' altro da chiudere prima.
    fn fuori(&self) -> bool;
    /// La finestra si sta chiudendo.
    fn chiude(&mut self) {}
    /// Vero una volta sola: la finestra va chiusa e la spedizione avviata.
    fn parte(&mut self) -> bool {
        false
    }
    /// Vero una volta sola: la finestra va chiusa e basta. Serve a chi non e' mai `fuori`, perche' il gioco non deve ricevere
    /// nemmeno il tasto indietro.
    fn esce(&mut self) -> bool {
        false
    }
    fn ogni_secondo(&mut self) -> bool {
        false
    }
    /// Ogni fotogramma; vero se c'e' da ridisegnare.
    fn sempre(&mut self) -> bool {
        false
    }
    // ---- elenco e ricerca ----
    fn quante_righe(&self) -> usize;
    fn riga(i: usize) -> Self::Az;
    fn numero_riga(a: Self::Az) -> Option<usize>;
    fn casella_cerca() -> Self::Az;
    /// Dove va il riquadro quando non si sa piu' dove metterlo.
    fn inizio(&self) -> Self::Az;

    fn vai(&mut self, a: Self::Az) {
        let m = self.mani();
        if *m.fonte != Fonte::Mouse {
            *m.fuoco = Some(a);
        }
    }
    fn muovi(&mut self, verso: u32) {
        let v = self.finale();
        let Some(qui) = *self.mani().fuoco else { return self.vai(self.inizio()) };
        if let Some(i) = Self::numero_riga(qui) {
            let nuova = match verso {
                fuoco::GIU => Some(i + 1).filter(|i| *i < self.quante_righe()),
                fuoco::SU => i.checked_sub(1),
                _ => None,
            };
            if let (Some(n), Some((_, posti, _))) = (nuova, v.elenco) {
                let s = self.mani().scorri;
                *s = (*s).clamp((n + 1).saturating_sub(posti), n);
                return self.vai(Self::riga(n));
            }
        }
        let Some(k) = v.zone.iter().position(|z| z.1 == qui) else {
            return self.vai(self.inizio());
        };
        let altre: Vec<_> = v.zone.iter().filter(|z| z.1 != qui).collect();
        if let Some(j) = fuoco::vicino(v.zone[k].0, verso, altre.iter().map(|z| z.0)) {
            self.vai(altre[j].1);
        }
    }
    /// Un carattere nella ricerca; '\u{8}' cancella.
    fn digita(&mut self, c: char) {
        let m = self.mani();
        match c {
            '\u{8}' => {
                m.testo.pop();
            }
            c if m.testo.chars().count() < 28 => m.testo.push(c),
            _ => return,
        }
        *m.scorri = 0;
    }
    /// Invio o freccia giu': dalla ricerca all'elenco.
    fn finito_di_scrivere(&mut self) {
        let dove = if self.quante_righe() == 0 { Self::casella_cerca() } else { Self::riga(0) };
        let m = self.mani();
        *m.scrive = false;
        *m.fonte = Fonte::Tastiera;
        *m.fuoco = Some(dove);
        // senza aver scritto niente l'elenco poteva essere piu' in basso
        *m.scorri = 0;
    }
    fn rotella(&mut self, scatti: i32) {
        if let Some((_, posti, _)) = self.finale().elenco {
            let ultima = self.quante_righe().saturating_sub(posti) as i32;
            let s = self.mani().scorri;
            *s = (*s as i32 - scatti * 3).clamp(0, ultima) as usize;
        }
    }
    /// Barra dell'elenco: `y` e' dove deve stare la cima del cursore.
    fn trascina(&mut self, y: f32) {
        if let Some((r, posti, Some(b))) = self.finale().elenco {
            let ultima = self.quante_righe().saturating_sub(posti) as f32;
            *self.mani().scorri = (((y - r[1]) / (r[3] - b[3])).clamp(0.0, 1.0) * ultima).round() as usize;
        }
    }
}
/// Che suono fa un tasto. `era`: prima di premerlo si era fuori dai menu, e indietro chiude tutto (suona chi chiude).
fn suono_del_tasto(tasti: u32, era: bool, negato: bool, spostato: bool, cambiato: bool) -> Option<Suono> {
    let ha = |t: u32| tasti & t != 0;
    match () {
        _ if ha(fuoco::B) => Some(Suono::Indietro).filter(|_| !era),
        _ if negato => Some(Suono::Errore),
        _ if ha(fuoco::A) => Some(Suono::Conferma),
        _ if !(spostato || cambiato) => None,
        _ if ha(fuoco::LB | RB | LT | RT) => Some(Suono::Scheda),
        _ if ha(X | fuoco::Y) => Some(Suono::Conferma),
        _ => Some(if spostato { Suono::Sposta } else { Suono::Valore }),
    }
}
pub struct Aperta<S: Schermo> {
    pub s: S,
    ultimo: Instant,
    secondo: Instant,
    comandi: comando::Comando,
    pad: fuoco::Tasti,
    tastiera: fuoco::Tasti,
    /// Tasti di scrittura gia' premuti nel fotogramma prima, e da quanto si tiene la cancellazione.
    giu: Vec<i32>,
    cancella: f32,
    strada: u32,
    sinistro: bool,
    destro: bool,
    /// Il tasto destro, da fuori dai menu, chiede di chiudere.
    pub chiudi: bool,
    mouse: (f32, f32),
    /// La tastiera resta nascosta al gioco finche' il tasto indietro non viene lasciato.
    nascosta: bool,
    /// Fuori dai menu e col tasto indietro lasciato: la prossima volta che si preme si esce.
    libera: bool,
    uscita: Option<Instant>,
    /// `chiude` e' gia' stato chiamato.
    pub congedata: bool,
    ridisegna: bool,
    primo: bool,
}
/// Ora dell'ultimo fotogramma di una nostra finestra: la chiude il gioco, senza dirlo.
static ULTIMO: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
fn adesso() -> u64 {
    unsafe { windows::Win32::System::SystemInformation::GetTickCount64() }
}
/// Il gioco chiede se c'e' un suo menu aperto: se no nasconde la freccia del mouse e la tiene al centro dello schermo.
/// In partita le nostre finestre non hanno un menu sotto (F9), ma la freccia serve lo stesso.
unsafe extern "system" fn menu_aperto(gestore: usize) -> bool {
    f::<unsafe extern "system" fn(usize) -> bool>(MENU_APERTO)(gestore) || viva()
}
const MENU_APERTO: usize = 0x7b4810;
/// Solo le due domande che riguardano la freccia: mostrarla, e non riportarla al centro.
const FRECCIA: [usize; 2] = [0xf670ed, 0xf67410];
pub fn installa() -> Result<(), String> {
    FRECCIA.into_iter().try_for_each(|sito| devia_chiamata(sito, MENU_APERTO, menu_aperto as *const () as usize))
}
/// Il menu F9 sta sopra la partita, non sopra un menu: finche' c'e' al gioco non arriva niente, ne' tasti ne' mouse ne'
/// controller. Dopo la chiusura si aspetta che si lasci quello che l'ha chiuso, o diventerebbe un attacco o una schivata.
static PARTITA: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(LIBERA);
const LIBERA: u8 = 0;
const FERMA: u8 = 1;
const SI_LASCIA: u8 = 2;
/// A ogni fotogramma del menu, e una volta quando si e' chiuso.
pub fn sulla_partita(aperto: bool) {
    PARTITA.store(if aperto { FERMA } else { SI_LASCIA }, std::sync::atomic::Ordering::SeqCst);
}
fn resta_ferma(com_e: u8, premuti: impl FnOnce() -> bool) -> bool {
    com_e == FERMA || (com_e == SI_LASCIA && premuti())
}
pub fn partita_ferma() -> bool {
    #[cfg(test)]
    if FINTA_PARTITA.get() {
        return true;
    }
    let com_e = PARTITA.load(std::sync::atomic::Ordering::SeqCst);
    if com_e == LIBERA {
        return false;
    }
    // clic, F, Invio, Q, Esc, F9, e i tasti del controller
    let premuti = || tasti::in_primo_piano() && ([1, 2, 0x46, 0x0d, 0x51, 0x1b, 0x78].into_iter().any(premuto) || indietro::premuti(adesso()));
    let ferma = resta_ferma(com_e, premuti);
    if !ferma {
        // solo se nel frattempo non si e' riaperto
        let _ = PARTITA.compare_exchange(SI_LASCIA, LIBERA, std::sync::atomic::Ordering::SeqCst, std::sync::atomic::Ordering::SeqCst);
    }
    ferma
}
#[cfg(test)]
thread_local!(static FINTA_PARTITA: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });
#[cfg(test)]
pub fn finta_partita(si: bool) {
    FINTA_PARTITA.set(si);
}
pub fn viva() -> bool {
    #[cfg(test)]
    if FINTA.get() {
        return true;
    }
    adesso() < ULTIMO.load(std::sync::atomic::Ordering::SeqCst)
}
// Solo per le prove: ognuna vale per il thread che la fa.
#[cfg(test)]
thread_local!(static FINTA: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });
#[cfg(test)]
pub fn finta(si: bool) {
    FINTA.set(si);
}
/// Fino a quest'ora e' aperta una finestra dei colori, e se intanto si puo' girare l'anteprima.
static COLORI: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static GIRA: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
#[cfg(test)]
thread_local!(static FINTI_COLORI: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) });
#[cfg(test)]
pub fn finti_colori(gira: Option<bool>) {
    FINTI_COLORI.set(gira);
}
/// Da chiamare a ogni fotogramma della finestra dei colori. `gira`: la levetta destra li' non serve, muove l'anteprima.
pub fn colori_aperti(gira: bool) {
    GIRA.store(gira, std::sync::atomic::Ordering::SeqCst);
    COLORI.store(adesso() + 200, std::sync::atomic::Ordering::SeqCst);
}
fn colori() -> Option<bool> {
    #[cfg(test)]
    if let Some(g) = FINTI_COLORI.get() {
        return Some(g);
    }
    (adesso() < COLORI.load(std::sync::atomic::Ordering::SeqCst)).then(|| GIRA.load(std::sync::atomic::Ordering::SeqCst))
}
/// C'e' una nostra finestra: i comandi sono suoi, al gioco resta solo il tasto indietro.
pub fn comanda() -> bool {
    viva() || colori().is_some()
}
/// Il gioco puo' ancora girare l'anteprima allo specchio: levetta destra, o W A S D.
pub fn anteprima_libera() -> bool {
    !viva() && colori() == Some(true)
}
fn premuto(t: i32) -> bool {
    unsafe { windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(t) < 0 }
}
/// Chiude come farebbe Q: il gioco e la finestra lo ricevono dalla tastiera. Il rilascio parte da un altro thread, cosi'
/// arriva anche se intanto la finestra non c'e' piu'.
fn premi_indietro() {
    use windows::Win32::UI::Input::KeyboardAndMouse::*;
    let q = |su: bool| {
        let modo = if su { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) };
        let t = INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VK_Q, wScan: 0x10, dwFlags: modo, ..Default::default() } } };
        unsafe { SendInput(&[t], size_of::<INPUT>() as i32) };
    };
    if cfg!(test) {
        return;
    }
    q(false);
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(90));
        q(true);
    });
}
/// Tastiera coi numeri del controller: frecce, F o Invio, Q o Esc, F1 F2, 1 2, 3, 4.
pub fn da_tastiera() -> u32 {
    [(0x26, fuoco::SU), (0x28, fuoco::GIU), (0x25, fuoco::SINISTRA), (0x27, fuoco::DESTRA), (0x46, fuoco::A), (0x0d, fuoco::A), (0x51, fuoco::B), (0x1b, fuoco::B), (0x70, fuoco::LB), (0x71, RB), (0x31, LT), (0x32, RT), (0x33, fuoco::Y), (0x34, X)]
        .into_iter().filter(|t| premuto(t.0)).fold(0, |m, t| m | t.1)
}
/// W A S D come la levetta destra, 1 e 2 come i grilletti.
pub fn levette_da_tastiera() -> ([f32; 2], [f32; 2]) {
    let v = |t: i32| premuto(t) as u8 as f32;
    ([v(0x44) - v(0x41), v(0x57) - v(0x53)], [v(0x31), v(0x32)])
}
/// Tasti che servono a scrivere: cancella, Invio, Esc, spazio, freccia giu', numeri e lettere.
fn di_scrittura() -> Vec<i32> {
    [0x08, 0x0d, 0x1b, 0x20, 0x28].into_iter().chain(0x30..=0x39).chain(0x41..=0x5a).filter(|t| premuto(*t)).collect()
}
impl<S: Schermo> Aperta<S> {
    pub fn nuova(s: S, mouse: (f32, f32)) -> Self {
        Aperta {
            s,
            ultimo: Instant::now(),
            secondo: Instant::now(),
            comandi: comando::Comando::nuovo(),
            pad: fuoco::Tasti::nuovi(),
            tastiera: fuoco::Tasti::nuovi(),
            giu: vec![],
            cancella: 0.0,
            strada: comando::STRADA.load(std::sync::atomic::Ordering::SeqCst),
            sinistro: true,
            destro: true,
            chiudi: false,
            mouse,
            nascosta: false,
            libera: false,
            uscita: None,
            congedata: false,
            ridisegna: true,
            primo: true,
        }
    }
    fn scrittura(&mut self, dt: f32) {
        let giu = di_scrittura();
        for t in giu.iter().filter(|t| !self.giu.contains(t)) {
            match t {
                0x08 => self.s.digita('\u{8}'),
                0x0d | 0x28 => {
                    self.s.finito_di_scrivere();
                    suoni::suona(Suono::Conferma);
                }
                0x1b => {
                    self.s.indietro();
                    suoni::suona(Suono::Indietro);
                }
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
    pub fn fai(&mut self, fonte: Fonte, tasti: u32) {
        if tasti == 0 {
            return;
        }
        let m = self.s.mani();
        if *m.fonte != fonte {
            scrivi(&format!("[{}] comandi: {fonte:?}", S::NOME));
            if fonte == Fonte::Controller {
                *m.ps = icone::playstation();
            }
            let dal_mouse = std::mem::replace(m.fonte, fonte) == Fonte::Mouse;
            if dal_mouse {
                // si continua dalla casella sotto il puntatore, se c'e' ancora
                let qui = *m.fuoco;
                if !self.s.finale().zone.iter().any(|z| Some(z.1) == qui) {
                    *self.s.mani().fuoco = None;
                    // non si sa cosa si voleva premere: prima si fa vedere dove si e'
                    if tasti & fuoco::A != 0 {
                        let inizio = self.s.inizio();
                        *self.s.mani().fuoco = Some(inizio);
                        self.ridisegna = true;
                        suoni::suona(Suono::Sposta);
                        return;
                    }
                }
            }
        }
        let (era, qui, prima) = (self.s.fuori(), *self.s.mani().fuoco, self.s.finale());
        suoni::negato();
        self.s.premi(tasti);
        let (ora, dopo) = (*self.s.mani().fuoco, self.s.finale());
        let cambiato = prima.quadro.0 != dopo.quadro.0 || prima.zone != dopo.zone;
        // il primo tasto, senza ancora un riquadro, lo accende e basta
        let tasti = if qui.is_none() && ora.is_some() && tasti & fuoco::B == 0 { fuoco::GIU } else { tasti };
        if let Some(x) = suono_del_tasto(tasti, era, suoni::negato(), qui != ora, cambiato) {
            suoni::suona(x);
        }
        self.ridisegna = true;
    }
    pub fn col_mouse(&mut self, m: mouse::Mouse, mosso: bool, scatti: i32) {
        // si segna sempre com'e' il pulsante, anche quando viene lasciato: all'apertura risulta ancora premuto
        let prima = std::mem::replace(&mut self.sinistro, m.sinistro);
        let clic = m.sinistro && !prima;
        if !m.sinistro {
            *self.s.mani().presa = None;
        }
        let prima = std::mem::replace(&mut self.destro, m.destro);
        let destro = m.destro && !prima;
        if destro {
            *self.s.mani().fonte = Fonte::Mouse;
            if self.s.fuori() {
                self.chiudi = true;
            } else {
                self.s.indietro();
                suoni::suona(Suono::Indietro);
                let sotto = self.s.vista().zone.iter().find(|z| dentro(z.0, m.x, m.y)).map(|z| z.1);
                *self.s.mani().fuoco = sotto;
            }
            self.ridisegna = true;
            return;
        }
        if !(mosso || clic || scatti != 0) {
            return;
        }
        *self.s.mani().fonte = Fonte::Mouse;
        if scatti != 0 {
            self.s.rotella(scatti);
            self.ridisegna = true;
        }
        let presa = *self.s.mani().presa;
        if let Some(p) = presa {
            self.s.trascina(m.y - p);
            self.ridisegna = true;
            return;
        }
        let v = self.s.vista();
        if let Some((r, _, Some(b))) = v.elenco.filter(|_| clic) {
            if dentro([b[0] - 6.0, r[1], b[2] + 14.0, r[3]], m.x, m.y) {
                let p = if m.y >= b[1] && m.y < b[1] + b[3] { m.y - b[1] } else { b[3] / 2.0 };
                *self.s.mani().presa = Some(p);
                self.s.trascina(m.y - p);
                self.ridisegna = true;
                return;
            }
        }
        let sotto = v.zone.iter().find(|z| dentro(z.0, m.x, m.y)).map(|z| z.1);
        if sotto != *self.s.mani().fuoco {
            *self.s.mani().fuoco = sotto;
            self.ridisegna = true;
            if sotto.is_some() && !clic {
                suoni::suona(Suono::Sposta);
            }
        }
        if clic {
            if sotto != Some(S::casella_cerca()) {
                *self.s.mani().scrive = false;
            }
            if let Some(a) = sotto {
                suoni::negato();
                self.s.clicca(a);
                suoni::suona(if suoni::negato() { Suono::Errore } else { Suono::Conferma });
            }
            self.ridisegna = true;
        }
    }
    fn giro(&mut self) {
        let dt = std::mem::replace(&mut self.ultimo, Instant::now()).elapsed().as_secs_f32().min(0.1);
        self.ridisegna |= self.s.passa(dt);
        self.ridisegna |= self.s.sempre();
        if self.secondo.elapsed().as_secs() >= 1 {
            self.secondo = Instant::now();
            self.ridisegna |= self.s.ogni_secondo();
        }
        if !cfg!(test) {
            let m = if icone::gioco_con_tastiera() { 1 } else { 2 };
            if MOSTRA.swap(m, std::sync::atomic::Ordering::SeqCst) != m || self.primo {
                if m == 2 {
                    *self.s.mani().ps = icone::playstation();
                }
                self.ridisegna = true;
            }
        }
        topo::ascolta();
        let scatti = topo::scatti();
        // il gioco non e' in primo piano: niente comandi
        let Some(m) = mouse::leggi() else { return };
        if !self.s.nata() {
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
        if *self.s.mani().scrive {
            self.scrittura(dt);
        } else {
            let l = comando::Leve { tasti: da_tastiera(), ..Default::default() };
            let t = self.tastiera.giro(&l, dt).tasti;
            self.fai(Fonte::Tastiera, t);
            if *self.s.mani().scrive {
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
        if std::mem::replace(&mut self.chiudi, false) {
            premi_indietro();
        }
        // indietro chiude la finestra del gioco solo da fuori dai menu
        let fuori = self.s.fuori();
        let indietro_ora = leve.tasti & fuoco::B != 0 || premuto(0x51) || premuto(0x1b);
        let libera = std::mem::replace(&mut self.libera, fuori && !indietro_ora);
        if fuori && libera && indietro_ora {
            self.s.chiude();
            self.congedata = true;
            suoni::suona(Suono::Indietro);
            unsafe { crate::spedizioni::rivela() };
            self.uscita = Some(Instant::now());
        }
        // il gioco non ha chiuso: la schermata sotto si nasconde di nuovo
        if self.uscita.is_some_and(|t| t.elapsed().as_millis() > 700) {
            self.uscita = None;
            self.congedata = false;
            self.ridisegna = true;
            unsafe { crate::spedizioni::nascondi() };
        }
        indietro::giro(!fuori, leve.tasti, ora);
        self.nascosta = !fuori || (self.nascosta && [0x51, 0x1b, 0x0d].into_iter().any(premuto));
        if self.nascosta {
            tasti::sto_scrivendo();
        }
    }
}
/// Fa nascere la finestra sopra a `d`. `fotogramma` deve chiamare `giro_di`.
pub unsafe fn apri<S: Schermo>(dove: &'static Mutex<Option<Aperta<S>>>, d: usize, s: S, fotogramma: &'static Tabella) {
    pronta(dove, s);
    crate::lista::apri_finestra(d, fotogramma);
}
/// Da chiamare subito prima di far nascere la finestra: chi comanda, e da adesso il gioco non riceve i tasti.
pub fn pronta<S: Schermo>(dove: &Mutex<Option<Aperta<S>>>, mut s: S) {
    if !crate::vesti::TASTIERA.load(std::sync::atomic::Ordering::SeqCst) {
        let inizio = s.inizio();
        let m = s.mani();
        (*m.fonte, *m.fuoco, *m.ps) = (Fonte::Controller, Some(inizio), icone::playstation());
    }
    let m = mouse::leggi().map_or((0.0, 0.0), |m| (m.x, m.y));
    *dove.lock().unwrap() = Some(Aperta::nuova(s, m));
    // un secondo e mezzo perche' il gioco la crei; poi vale l'ultimo fotogramma
    ULTIMO.store(adesso() + 1500, std::sync::atomic::Ordering::SeqCst);
}
/// Come il tasto indietro (0x78dea0): esito 3, annulla.
unsafe fn annulla(dialogo: usize) {
    f::<unsafe extern "system" fn(usize)>(leggi(leggi(dialogo) + 0x80).wrapping_sub(rva(0)))(dialogo);
}
pub unsafe fn giro_di<S: Schermo>(dove: &Mutex<Option<Aperta<S>>>, dialogo: usize) {
    let mut chiave = dove.lock().unwrap();
    let Some(a) = chiave.as_mut() else { return };
    ULTIMO.store(adesso() + 120, std::sync::atomic::Ordering::SeqCst);
    if a.primo {
        suoni::zitta(dialogo);
    }
    a.giro();
    if std::mem::replace(&mut a.ridisegna, false) {
        let v = a.s.vista();
        let mancanti = porta(dialogo + 0x120, "Arena", v.quadro);
        if std::mem::replace(&mut a.primo, false) {
            scrivi(&format!("[{}] finestra aperta, elementi non trovati {mancanti}, in piu' {}", S::NOME, v.mancati));
        }
    }
    if !a.congedata && a.s.parte() {
        a.s.chiude();
        a.congedata = true;
        drop(chiave);
        crate::spedizioni::parti_dopo();
        crate::spedizioni::rivela();
        annulla(dialogo);
    } else if !a.congedata && a.s.esce() {
        a.s.chiude();
        a.congedata = true;
        drop(chiave);
        annulla(dialogo);
    }
}

#[cfg(test)]
mod prove {
    use super::*;
    /// Chiuso il menu F9, la partita riprende quando si lascia il tasto che l'ha chiuso.
    #[test]
    fn partita_ferma_fino_al_rilascio() {
        assert!(resta_ferma(FERMA, || false) && resta_ferma(SI_LASCIA, || true));
        assert!(!resta_ferma(SI_LASCIA, || false) && !resta_ferma(LIBERA, || true));
    }
}
