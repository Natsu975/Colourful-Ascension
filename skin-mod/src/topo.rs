//! Mouse nel pannello delle reliquie: le righe si leggono mentre il pannello le disegna, poi si cambia la riga scelta.
use crate::{gioco::*, scrivi};
use std::sync::{
    atomic::{AtomicI32, AtomicUsize, Ordering::SeqCst},
    Mutex,
};
use windows::Win32::{
    Foundation::POINT,
    Graphics::Gdi::ScreenToClient,
    System::SystemInformation::GetTickCount64,
    UI::{
        Input::KeyboardAndMouse::GetAsyncKeyState,
        WindowsAndMessaging::{GetCursorPos, GetForegroundWindow, GetSystemMetrics, SM_SWAPBUTTON},
    },
};

/// Rotella girata mentre il gioco e' fermo (120 per scatto).
pub static ROTELLA: AtomicI32 = AtomicI32::new(0);
static ASCOLTO: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// La finestra dei colori vuole la rotella: vale finche' lo si ripete a ogni fotogramma.
pub fn ascolta() {
    ASCOLTO.store(unsafe { GetTickCount64() } + 200, SeqCst);
}
/// Scatti interi girati finora; quelli a meta' delle rotelle fini restano da parte.
pub fn scatti() -> i32 {
    let n = ROTELLA.load(SeqCst) / 120;
    ROTELLA.fetch_sub(n * 120, SeqCst);
    n
}
/// Le prove che usano la rotella vanno una alla volta.
#[cfg(test)]
pub static PROVA: Mutex<()> = Mutex::new(());
pub fn in_ascolto() -> bool {
    unsafe { GetTickCount64() < ASCOLTO.load(SeqCst) }
}

const VISTA: usize = 0x15dcee4; // 1 = buff della reliquia, 2 e 3 = elenchi da cui scegliere
const RIGA: usize = 0x15dce9c; // riga scelta nella vista 1
const VOCE: usize = 0x15dce94; // voce scelta nelle viste 2 e 3
const ELENCO: usize = 0x15dce50; // inizio e fine, numeri da 4 byte
const A: u32 = 0x100;
const B: u32 = 0x200;

/// Un disegno completo: centro di ogni riga e riquadro di quella scelta.
#[derive(Clone, Default, Debug, PartialEq)]
struct Quadro {
    centri: Vec<f32>,
    scelta: i32,
    riquadro: [f32; 4],
}
#[derive(Default)]
struct Raccolta {
    ora: Quadro,
    pronto: Quadro,
    quando: u64,
}
impl Raccolta {
    /// Le righe arrivano dall'alto in basso: se si torna su, comincia un disegno nuovo.
    fn nuovo(&mut self, y: f32, tempo: u64) {
        if self.ora.centri.last().is_some_and(|u| y <= u + 1.0) {
            self.pronto = std::mem::take(&mut self.ora);
            self.quando = tempo;
        }
    }
    fn riquadro(&mut self, r: [f32; 4], scelta: i32, tempo: u64) {
        self.nuovo((r[1] + r[3]) / 2.0, tempo);
        self.ora.riquadro = r;
        self.ora.scelta = scelta;
    }
    fn riga(&mut self, centro: f32, tempo: u64) {
        self.nuovo(centro, tempo);
        self.ora.centri.push(centro);
    }
}
impl Quadro {
    /// Numero della riga sotto il puntatore.
    fn sotto(&self, x: f32, y: f32) -> Option<i32> {
        let [x1, y1, x2, y2] = self.riquadro;
        let mezza = (y2 - y1) / 2.0;
        let (primo, ultimo) = (*self.centri.first()?, *self.centri.last()?);
        if mezza <= 0.0 || x < x1 || x > x2 || y < primo - mezza || y > ultimo + mezza {
            return None;
        }
        let k = self.centri.iter().position(|c| *c >= y1 && *c <= y2)? as i32;
        let vicina = (0..self.centri.len()).min_by(|a, b| (self.centri[*a] - y).abs().total_cmp(&(self.centri[*b] - y).abs()))? as i32;
        Some(self.scelta + vicina - k)
    }
}
static RACCOLTA: Mutex<Option<Raccolta>> = Mutex::new(None);
static BASE: AtomicUsize = AtomicUsize::new(0);
fn con(f: impl FnOnce(&mut Raccolta, u64)) {
    if let Ok(mut r) = RACCOLTA.lock() {
        f(r.get_or_insert_with(Raccolta::default), unsafe { GetTickCount64() })
    }
}
fn numero(r: usize) -> i32 {
    leggi(BASE.load(SeqCst) + r) as i32
}
fn metti(r: usize, v: i32) {
    unsafe { (*((BASE.load(SeqCst) + r) as *const AtomicI32)).store(v, SeqCst) }
}

const RIQUADRO: usize = 0xbe20;
const ICONA: usize = 0xdb10;
type Riquadro = unsafe extern "system" fn(usize, f32, f32, f32, f32) -> usize;
type Icona = unsafe extern "system" fn(usize, f32, f32, f32, u32, u32) -> usize;
unsafe fn vera<T: Copy>(r: usize) -> T {
    let p = BASE.load(SeqCst) + r;
    std::mem::transmute_copy(&p)
}
unsafe extern "system" fn riquadro_riga(c: usize, x1: f32, y1: f32, x2: f32, y2: f32) -> usize {
    con(|r, t| r.riquadro([x1, y1, x2, y2], numero(RIGA), t));
    vera::<Riquadro>(RIQUADRO)(c, x1, y1, x2, y2)
}
unsafe extern "system" fn riquadro_voce(c: usize, x1: f32, y1: f32, x2: f32, y2: f32) -> usize {
    con(|r, t| r.riquadro([x1, y1, x2, y2], numero(VOCE), t));
    vera::<Riquadro>(RIQUADRO)(c, x1, y1, x2, y2)
}
unsafe extern "system" fn icona_riga(c: usize, x: f32, y: f32, lato: f32, id: u32, m: u32) -> usize {
    if numero(VISTA) == 1 {
        con(|r, t| r.riga(y + lato / 2.0, t));
    }
    vera::<Icona>(ICONA)(c, x, y, lato, id, m)
}
unsafe extern "system" fn icona_voce(c: usize, x: f32, y: f32, lato: f32, id: u32, m: u32) -> usize {
    if numero(VISTA) != 1 {
        con(|r, t| r.riga(y + lato / 2.0, t));
    }
    vera::<Icona>(ICONA)(c, x, y, lato, id, m)
}

/// `p`: indirizzo del pannello, gia' riconosciuto. Prima si controllano tutti i punti, poi si cambiano.
pub fn installa(p: usize) -> Result<(), String> {
    BASE.store(p, SeqCst);
    let punti = [
        (0x13acf, RIQUADRO, riquadro_riga as *const () as usize),
        (0x16509, RIQUADRO, riquadro_voce as *const () as usize),
        (0x137ee, ICONA, icona_riga as *const () as usize),
        (0x15cb6, ICONA, icona_voce as *const () as usize),
    ];
    for (sito, prima, _) in punti {
        let b = leggi(p + sito).to_le_bytes();
        let salto = i32::from_le_bytes([b[1], b[2], b[3], b[4]]) as i64;
        if b[0] != 0xe8 || sito as i64 + 5 + salto != prima as i64 {
            return Err(format!("codice diverso dal previsto a {sito:#x}"));
        }
    }
    for (sito, prima, nuova) in punti {
        devia_chiamata_in(p, sito, prima, nuova)?;
    }
    scrivi("[reliquie] mouse pronto");
    Ok(())
}

#[derive(Default)]
pub struct Topo {
    giu: [bool; 2],
    pronto: bool,
    dove: (i32, i32),
    impulso: u32,
    fino: u64,
}
impl Topo {
    /// Da chiamare di continuo: sposta la scelta e restituisce i tasti da premere.
    pub fn giro(&mut self, _p: usize, aperto: bool, ora: u64, davanti: bool) -> u32 {
        let (mut sin, mut des) = unsafe { (GetAsyncKeyState(1) < 0, GetAsyncKeyState(2) < 0) };
        if unsafe { GetSystemMetrics(SM_SWAPBUTTON) } != 0 {
            std::mem::swap(&mut sin, &mut des);
        }
        if !aperto || !davanti {
            *self = Topo { giu: [sin, des], ..Default::default() };
            // la finestra dei colori la legge una volta per fotogramma, qui si passa molto piu' spesso: non va buttata
            if !in_ascolto() {
                ROTELLA.store(0, SeqCst);
            }
            return 0;
        }
        let premuto = [sin && !self.giu[0], des && !self.giu[1]];
        self.giu = [sin, des];
        if !self.pronto {
            // aspetta che i pulsanti premuti prima dell'apertura siano lasciati
            self.pronto = !sin && !des;
            return 0;
        }
        let vista = numero(VISTA);
        let quadro = RACCOLTA.lock().ok().and_then(|r| r.as_ref().filter(|r| ora.saturating_sub(r.quando) < 250).map(|r| r.pronto.clone())).unwrap_or_default();
        let (dove, quante) = if vista == 1 { (RIGA, quadro.centri.len() as i32) } else { (VOCE, voci()) };
        let scatti = scatti();
        if scatti != 0 && quante > 0 {
            metti(dove, (numero(dove) - scatti).clamp(0, quante - 1));
        }
        let mut c = POINT::default();
        let ok = unsafe { GetCursorPos(&mut c).is_ok() && ScreenToClient(GetForegroundWindow(), &mut c).as_bool() };
        let mosso = ok && (c.x, c.y) != self.dove;
        self.dove = (c.x, c.y);
        let sotto = quadro.sotto(c.x as f32, c.y as f32).filter(|n| ok && (0..quante).contains(n));
        // negli elenchi la riga scelta va al centro: seguire il puntatore li farebbe scorrere da soli, quindi vale solo il clic
        if let Some(n) = sotto {
            if premuto[0] || (mosso && vista == 1 && numero(RIGA) != n) {
                metti(dove, n);
            }
        }
        if premuto[1] {
            (self.impulso, self.fino) = (B, ora + 40);
        } else if premuto[0] && sotto.is_some() {
            (self.impulso, self.fino) = (A, ora + 40);
        }
        if ora < self.fino {
            self.impulso
        } else {
            0
        }
    }
}
fn voci() -> i32 {
    let b = BASE.load(SeqCst) + ELENCO;
    (leggi(b + 8).saturating_sub(leggi(b)) / 4) as i32
}

#[cfg(test)]
mod prove {
    use super::*;
    /// Misure prese dalla schermata vera: righe di altezza diversa.
    #[test]
    fn righe_principali() {
        let mut r = Raccolta::default();
        for t in 0..2 {
            r.riquadro([130.0, 430.0, 870.0, 500.0], 0, t);
            for c in [465.0, 537.0, 603.0] {
                r.riga(c, t);
            }
        }
        let q = r.pronto.clone();
        assert_eq!(q.centri.len(), 3);
        assert_eq!((q.sotto(400.0, 470.0), q.sotto(400.0, 540.0), q.sotto(400.0, 600.0)), (Some(0), Some(1), Some(2)));
        assert_eq!((q.sotto(400.0, 700.0), q.sotto(1200.0, 470.0), q.sotto(400.0, 300.0)), (None, None, None));
    }
    /// Il pannello chiuso si controlla molte volte fra un fotogramma e l'altro: lo scatto deve arrivare alla finestra dei colori.
    #[test]
    fn rotella_non_persa() {
        let _una = PROVA.lock().unwrap();
        let mut t = Topo::default();
        ascolta();
        ROTELLA.store(-120, SeqCst);
        for i in 0..5 {
            t.giro(0, false, i, true);
        }
        assert_eq!((scatti(), scatti()), (-1, 0));
        // mezzi scatti
        ROTELLA.fetch_add(60, SeqCst);
        assert_eq!(scatti(), 0);
        ROTELLA.fetch_add(60, SeqCst);
        assert_eq!(scatti(), 1);
        // senza la finestra non resta niente per dopo
        ASCOLTO.store(0, SeqCst);
        ROTELLA.store(120, SeqCst);
        t.giro(0, false, 9, true);
        assert_eq!(ROTELLA.load(SeqCst), 0);
    }
    #[test]
    fn elenco_scorso() {
        let mut r = Raccolta::default();
        for t in 0..2 {
            for i in 0..9 {
                let c = 300.0 + 40.0 * i as f32;
                if i == 4 {
                    r.riquadro([100.0, c - 19.0, 900.0, c + 19.0], 57, t);
                }
                r.riga(c, t);
            }
        }
        assert_eq!(r.pronto.centri.len(), 9);
        assert_eq!(r.pronto.sotto(200.0, 300.0), Some(53));
        assert_eq!(r.pronto.sotto(200.0, 465.0), Some(57));
        assert_eq!(r.pronto.sotto(200.0, 625.0), Some(61));
    }
    #[test]
    fn una_riga_sola() {
        let mut r = Raccolta::default();
        for t in 0..3 {
            r.riquadro([0.0, 10.0, 90.0, 50.0], 0, t);
            r.riga(30.0, t);
        }
        assert_eq!(r.pronto.centri, vec![30.0]);
        assert_eq!(r.pronto.sotto(5.0, 20.0), Some(0));
    }
}
