//! Tastiera per il pannello delle reliquie (`pannello_reliquie.dll`), che da solo legge soltanto il controller.
//! Il pannello raccoglie i tasti in 4 posti, uno per controller: qui si usa l'ultimo, se e' vuoto.
//! Mentre il pannello e' aperto il gioco non riceve la tastiera, altrimenti F e Invio agirebbero anche sul menu sotto.
use crate::{gioco::*, scrivi, topo, vesti};
use std::{
    ffi::c_void,
    sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicU8, AtomicUsize, Ordering::SeqCst},
    time::Duration,
};
use windows::{
    core::{s, w, GUID},
    Win32::{
        System::{
            LibraryLoader::{GetModuleHandleW, GetProcAddress, LoadLibraryW},
            SystemInformation::GetTickCount64,
            Threading::GetCurrentProcessId,
        },
        UI::{
            Input::KeyboardAndMouse::GetAsyncKeyState,
            WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId},
        },
    },
};

const R3: u32 = 0x1000;
const F6: i32 = 0x75;
/// Tasto della tastiera e tasto del controller nella maschera del pannello.
const TASTI: [(i32, u32); 19] = [
    (0x26, 1),     // su
    (0x28, 2),     // giu'
    (0x25, 4),     // sinistra
    (0x27, 8),     // destra
    (0x46, 0x100), // F = A
    (0x0d, 0x100), // Invio = A
    (0x51, 0x200), // Q = B
    (0x08, 0x200), // Backspace = B
    (0x76, 0x400), // F7 = X
    (0x77, 0x800), // F8 = Y
    (0x70, 0x10),  // F1 = LB, come per le schede del gioco
    (0x71, 0x20),  // F2 = RB
    (0x21, 0x40),  // PagSu = LT
    (0x22, 0x80),  // PagGiu' = RT
    // gli stessi delle altre finestre
    (0x1b, 0x200), // Esc = B
    (0x34, 0x400), // 4 = X
    (0x33, 0x800), // 3 = Y
    (0x31, 0x40),  // 1 = LT
    (0x32, 0x80),  // 2 = RT
];
/// Dove il pannello confronta da quanto si tiene R3 (`cmp rax, 399`): con il controller servono tre secondi.
const SOGLIA: usize = 0x10c04;
const TIENI_R3: u32 = 2999;
/// Con F6 il pannello si apre subito: si finge R3 per un attimo e intanto si accorcia l'attesa.
const SUBITO: u32 = 50;
/// Dal menu delle reliquie si aspetta che venga lasciato il tasto premuto: il pannello vuole R3 da solo.
const DURATA_MENU: u64 = 2500;

const POSTO: usize = 0x15dd840 + 3 * 0x18; // controller, +8 tasti, +0x10 ora dell'ultima lettura
const APERTO: [usize; 2] = [0x15dcee0, 0x15dcedf];
const FIRME: [(usize, u64); 3] = [(0x18908, 0x0f015c4fa11d8d48), (0x1895d, 0x48015c4eec058d48), (0x10a60, 0x15b60f00000001b8)];

pub fn f6() -> bool {
    unsafe { windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(F6) < 0 }
}
/// La voce nel menu delle reliquie chiede di aprire il pannello.
pub static CHIEDI: AtomicBool = AtomicBool::new(false);

#[derive(Default)]
struct Stato {
    f6: bool,
    fino: u64,
}
impl Stato {
    fn maschera(&mut self, aperto: bool, ora: u64, giu: impl Fn(i32) -> bool) -> u32 {
        let menu = CHIEDI.swap(false, SeqCst);
        let f6 = menu;
        if aperto {
            self.fino = 0;
        } else if f6 && !self.f6 {
            self.fino = ora + DURATA_MENU;
        }
        self.f6 = f6;
        if aperto {
            TASTI.iter().filter(|t| giu(t.0)).fold(0, |m, t| m | t.1)
        } else if ora < self.fino {
            R3
        } else {
            0
        }
    }
}

static BLOCCO: AtomicBool = AtomicBool::new(false);
pub fn pannello_aperto() -> bool {
    BLOCCO.load(SeqCst)
}
/// Fino a quest'ora si sta scrivendo un codice colore: la tastiera non deve arrivare al gioco. Va rinnovata a ogni
/// fotogramma, cosi' non puo' restare bloccata.
static SCRITTURA: AtomicU64 = AtomicU64::new(0);
pub fn sto_scrivendo() {
    SCRITTURA.store(unsafe { GetTickCount64() } + 300, SeqCst);
}
fn si_scrive() -> bool {
    unsafe { GetTickCount64() < SCRITTURA.load(SeqCst) }
}
static STATO_ORIG: AtomicUsize = AtomicUsize::new(0);
static EVENTI_ORIG: AtomicUsize = AtomicUsize::new(0);
type LeggiStato = unsafe extern "system" fn(usize, u32, *mut u8) -> i32;
type LeggiEventi = unsafe extern "system" fn(usize, u32, *mut c_void, *mut u32, u32) -> i32;
/// Con l'arena aperta il personaggio si muoverebbe: al gioco arriva solo il tasto che chiude, Q o Esc.
const CHIUDE: [usize; 2] = [0x10, 0x01];
/// W A S D: allo specchio girano l'anteprima.
const WASD: [usize; 4] = [0x11, 0x1e, 0x1f, 0x20];
fn passa(k: usize) -> bool {
    CHIUDE.contains(&k) || (WASD.contains(&k) && crate::finestra::anteprima_libera())
}
unsafe fn solo_indietro(p: *mut u8) {
    for k in (0..256).filter(|k| !passa(*k)) {
        *p.add(k) = 0;
    }
}
unsafe extern "system" fn stato(d: usize, n: u32, p: *mut u8) -> i32 {
    let r = std::mem::transmute::<usize, LeggiStato>(STATO_ORIG.load(SeqCst))(d, n, p);
    if n == 256 {
        if r >= 0 && !p.is_null() && (BLOCCO.load(SeqCst) || si_scrive() || crate::finestra::partita_ferma()) {
            std::ptr::write_bytes(p, 0, 256);
        } else if r >= 0 && !p.is_null() && crate::finestra::comanda() {
            solo_indietro(p);
        }
    }
    let conta = !crate::rotella::attivo();
    if conta && (n == 16 || n == 20) && r >= 0 && !p.is_null() {
        let [x, y] = (p as *const [i32; 2]).read_unaligned();
        crate::comando::MOUSE.fetch_add(x.unsigned_abs() + y.unsigned_abs(), SeqCst);
        crate::comando::STRADA.fetch_add(x.unsigned_abs() + y.unsigned_abs(), SeqCst);
    }
    // mouse (DIMOUSESTATE e DIMOUSESTATE2): x, y, rotella, pulsanti
    if (n == 16 || n == 20) && r >= 0 && !p.is_null() && BLOCCO.load(SeqCst) {
        if conta {
            topo::ROTELLA.fetch_add((p.add(8) as *const i32).read_unaligned(), SeqCst);
        }
        std::ptr::write_bytes(p, 0, n as usize);
    } else if (n == 16 || n == 20) && r >= 0 && !p.is_null() && topo::in_ascolto() {
        // finestra dei colori: la rotella scorre la lista
        let z = p.add(8) as *mut i32;
        if conta {
            topo::ROTELLA.fetch_add(z.read_unaligned(), SeqCst);
        }
        z.write_unaligned(0);
    }
    // arena: i clic li legge da sola, al gioco resta il movimento del puntatore
    if (n == 16 || n == 20) && r >= 0 && !p.is_null() && crate::finestra::viva() {
        std::ptr::write_bytes(p.add(12), 0, n as usize - 12);
    }
    // menu F9: nemmeno il movimento, o girerebbe la visuale
    if (n == 16 || n == 20) && r >= 0 && !p.is_null() && crate::finestra::partita_ferma() {
        std::ptr::write_bytes(p, 0, n as usize);
    }
    r
}
unsafe extern "system" fn eventi(d: usize, n: u32, p: *mut c_void, quanti: *mut u32, come: u32) -> i32 {
    let r = std::mem::transmute::<usize, LeggiEventi>(EVENTI_ORIG.load(SeqCst))(d, n, p, quanti, come);
    if r >= 0 && !quanti.is_null() && !p.is_null() && n == 24 && crate::finestra::partita_ferma() {
        // tutti lasciati e tutto fermo: gli eventi restano, o il gioco crederebbe ancora premuto un tasto lasciato intanto
        for i in 0..*quanti as usize {
            *(p as *mut u32).add(i * 6 + 1) = 0;
        }
    } else if r >= 0 && !quanti.is_null() && (BLOCCO.load(SeqCst) || si_scrive()) {
        *quanti = 0;
    } else if r >= 0 && !quanti.is_null() && !p.is_null() && n == 24 && crate::finestra::comanda() {
        // ogni evento: quale tasto, com'e', ora. 0, 4 e 8 sono i movimenti del mouse
        for i in 0..*quanti as usize {
            let e = (p as *mut u32).add(i * 6);
            if ![0, 4, 8].contains(&*e) && !passa(*e as usize) {
                *e.add(1) = 0;
            }
        }
    }
    r
}

/// Apre una tastiera DirectInput solo per trovare la tabella delle funzioni, la stessa usata dal gioco.
unsafe fn tabella_tastiera() -> Option<usize> {
    let io = GetModuleHandleW(None).ok()?;
    let m = LoadLibraryW(w!("dinput8.dll")).ok()?;
    let crea = GetProcAddress(m, s!("DirectInput8Create"))?;
    let crea: unsafe extern "system" fn(*mut c_void, u32, *const GUID, *mut usize, usize) -> i32 = std::mem::transmute(crea);
    let di8w = GUID::from_u128(0xBF798031_483A_4DA2_AA99_5D64ED369700);
    let tastiera = GUID::from_u128(0x6F1D2B61_D5A0_11CF_BFC7_444553540000);
    let (mut di, mut d) = (0usize, 0usize);
    if crea(io.0, 0x800, &di8w, &mut di, 0) < 0 || di == 0 {
        return None;
    }
    let fun = |o: usize, n: usize| leggi(leggi(o) + n * 8);
    let r = std::mem::transmute::<usize, unsafe extern "system" fn(usize, *const GUID, *mut usize, usize) -> i32>(fun(di, 3))(di, &tastiera, &mut d, 0);
    let rilascia = |o: usize| std::mem::transmute::<usize, unsafe extern "system" fn(usize) -> u32>(fun(o, 2))(o);
    let t = (r >= 0 && d != 0).then(|| leggi(d));
    if d != 0 {
        rilascia(d);
    }
    rilascia(di);
    t.filter(|t| *t != 0)
}
unsafe fn devia_tastiera() -> Result<(), String> {
    let t = tabella_tastiera().ok_or("tastiera DirectInput non trovata")?;
    STATO_ORIG.store(leggi(t + 9 * 8), SeqCst);
    EVENTI_ORIG.store(leggi(t + 10 * 8), SeqCst);
    if STATO_ORIG.load(SeqCst) == 0 || EVENTI_ORIG.load(SeqCst) == 0 {
        return Err("funzioni della tastiera assenti".into());
    }
    scrivi_memoria(t + 9 * 8, &(stato as *const () as usize).to_le_bytes())?;
    scrivi_memoria(t + 10 * 8, &(eventi as *const () as usize).to_le_bytes())
}

fn attesa_giusta(v: usize) -> bool {
    v & 0xffff_ffff_ffff == 0x018f_3d48
}
fn metti_attesa(p: usize, ms: u32) {
    if let Err(x) = scrivi_memoria(p + SOGLIA + 2, &ms.to_le_bytes()) {
        scrivi(&format!("[reliquie] attesa di R3 non cambiata: {x}"));
    }
}
static PANNELLO: AtomicUsize = AtomicUsize::new(0);
/// Tasti premuti adesso su un controller letto da Steam, come li raccoglie il pannello (stessi numeri di `TASTI`).
pub fn da_steam() -> u32 {
    let p = PANNELLO.load(SeqCst);
    if p == 0 {
        return 0;
    }
    let ora = unsafe { GetTickCount64() };
    (0..4).map(|i| p + POSTO - i * 0x18).filter(|q| leggi(*q) != 0 && ora.saturating_sub(leggi(q + 0x10) as u64) < 300).fold(0, |m, q| m | leggi(q + 8) as u32)
}
pub fn in_primo_piano() -> bool {
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(GetForegroundWindow(), Some(&mut pid));
        pid == GetCurrentProcessId()
    }
}

/// Il pannello e' proprio quello conosciuto (versione 3)?
fn riconosciuto(p: usize) -> bool {
    FIRME.iter().all(|(r, v)| leggi(p + r) as u64 == *v)
}

/// Senza il pannello: resta da sapere se si gioca col controller o con la tastiera.
fn chi_comanda() {
    let mut c = crate::comando::Comando::nuovo();
    let mut era = None;
    loop {
        std::thread::sleep(Duration::from_millis(8));
        let ora = unsafe { GetTickCount64() };
        c.guarda(in_primo_piano(), ora, crate::indietro::da_steam(ora).is_some_and(|l| l.usate()));
        let t = vesti::TASTIERA.load(SeqCst);
        if era.replace(t) != Some(t) {
            scrivi(if t { "[menu] si gioca con tastiera e mouse" } else { "[menu] si gioca col controller" });
        }
    }
}
pub fn avvia() {
    std::thread::spawn(|| unsafe {
        let mut p = 0;
        // le dll si caricano insieme al gioco: se dopo un po' non c'e', non c'e' proprio
        for _ in 0..20 {
            if let Ok(m) = GetModuleHandleW(w!("pannello_reliquie.dll")) {
                p = m.0 as usize;
                break;
            }
            std::thread::sleep(Duration::from_secs(1));
        }
        // il gioco e il pannello devono aver finito di preparare i comandi. Serve anche senza pannello, per scrivere i codici colore
        std::thread::sleep(Duration::from_secs(12));
        if let Err(x) = devia_tastiera() {
            return scrivi(&format!("[reliquie] tastiera non attiva: {x}"));
        }
        if p == 0 {
            scrivi("[reliquie] pannello non presente");
            return chi_comanda();
        }
        if !riconosciuto(p) {
            return scrivi("[reliquie] pannello di un'altra versione: tastiera non attiva");
        }
        scrivi("[reliquie] tastiera pronta: F6 apre il pannello");
        let mut mouse = match topo::installa(p) {
            Ok(()) => Some(topo::Topo::default()),
            Err(x) => {
                scrivi(&format!("[reliquie] mouse non attivo: {x}"));
                None
            }
        };
        if let Err(x) = vesti::installa(p) {
            scrivi(&format!("[reliquie] tasti da PC non attivi: {x}"));
        }
        let attesa = attesa_giusta(leggi(p + SOGLIA));
        if attesa {
            metti_attesa(p, TIENI_R3);
            scrivi("[reliquie] con il controller il pannello si apre tenendo R3 per 3 secondi");
        } else {
            scrivi("[reliquie] attesa di R3 non trovata: resta quella del pannello");
        }
        let mut comando = crate::comando::Comando::nuovo();
        let mut era_tastiera = None;
        PANNELLO.store(p, SeqCst);
        let controller = || da_steam() != 0;
        let aperto = || APERTO.iter().any(|a| (*((p + a) as *const AtomicU8)).load(SeqCst) != 0);
        let tasti = &*((p + POSTO + 8) as *const AtomicU32);
        let quando = &*((p + POSTO + 0x10) as *const AtomicU64);
        let (mut s, mut prima, mut era) = (Stato::default(), 0, false);
        loop {
            std::thread::sleep(Duration::from_millis(8));
            let (a, davanti) = (aperto(), in_primo_piano());
            let giu = |t: i32| davanti && GetAsyncKeyState(t) < 0;
            // chiudendo, il gioco riceve di nuovo la tastiera solo quando i tasti sono stati lasciati
            let premuti = giu(1) || giu(2) || TASTI.iter().any(|t| giu(t.0));
            BLOCCO.store(a || (BLOCCO.load(SeqCst) && premuti), SeqCst);
            if a != era {
                scrivi(if a { "[reliquie] pannello aperto" } else { "[reliquie] pannello chiuso" });
                era = a;
            }
            let ora = GetTickCount64();
            let mut m = s.maschera(a, ora, giu);
            if let Some(t) = mouse.as_mut() {
                m |= t.giro(p, a, ora, davanti);
            }
            comando.guarda(davanti, ora, controller());
            let t = vesti::TASTIERA.load(SeqCst);
            if era_tastiera != Some(t) {
                era_tastiera = Some(t);
                scrivi(if t { "[reliquie] comandi: tastiera e mouse" } else { "[reliquie] comandi: controller" });
            }
            if leggi(p + POSTO) != 0 {
                continue; // posto occupato da un quarto controller
            }
            if attesa && (m == R3) != (prima == R3) {
                metti_attesa(p, if m == R3 { SUBITO } else { TIENI_R3 });
            }
            if m != 0 || prima != 0 {
                tasti.store(m, SeqCst);
                quando.store(GetTickCount64(), SeqCst);
            }
            if m == R3 && prima != R3 {
                scrivi("[reliquie] F6 premuto");
            }
            prima = m;
        }
    });
}

#[cfg(test)]
mod prove {
    use super::*;
    #[test]
    fn si_apre_su_richiesta_e_i_tasti_passano_solo_a_pannello_aperto() {
        let mut s = Stato::default();
        let (f6, f) = (|t| t == F6, |t| t == 0x46);
        // F6 apre la finestra nel gioco: il pannello di prima si apre solo se lo si chiede
        assert_eq!((s.maschera(false, 1000, f), s.maschera(false, 1000, f6)), (0, 0));
        assert_eq!((s.maschera(true, 1700, f), s.maschera(true, 1700, f6)), (0x100, 0));
        assert_eq!(s.maschera(true, 1900, |t| t == 0x26 || t == 0x51), 0x201);
        // gli stessi tasti delle altre finestre
        assert_eq!([0x1b, 0x34, 0x33, 0x31, 0x32].map(|k| s.maschera(true, 1950, |t| t == k)), [0x200, 0x400, 0x800, 0x40, 0x80]);
        CHIEDI.store(true, SeqCst);
        assert_eq!(s.maschera(false, 3000, |_| false), R3);
        assert_eq!(s.maschera(false, 5400, |_| false), R3);
        assert_eq!((s.maschera(true, 5410, |_| false), s.maschera(false, 5420, |_| false)), (0, 0));
    }
    #[test]
    fn blocca_la_tastiera_vera() {
        let _una = topo::PROVA.lock().unwrap();
        unsafe {
            devia_tastiera().unwrap();
            let t = tabella_tastiera().unwrap();
            assert_eq!(leggi(t + 72), stato as *const () as usize);
            assert_ne!(STATO_ORIG.load(SeqCst), stato as *const () as usize);
            unsafe extern "system" fn finto(_: usize, n: u32, p: *mut u8) -> i32 {
                std::ptr::write_bytes(p, 0x80, n as usize);
                0
            }
            STATO_ORIG.store(finto as *const () as usize, SeqCst);
            let mut b = [0u8; 256];
            stato(1, 256, b.as_mut_ptr());
            assert_eq!(b[33], 0x80);
            BLOCCO.store(true, SeqCst);
            stato(1, 256, b.as_mut_ptr());
            assert!(b.iter().all(|x| *x == 0));
            stato(2, 0x50, b.as_mut_ptr()); // controller: passa
            assert_eq!(b[19], 0x80);
            stato(2, 20, b.as_mut_ptr()); // mouse: fermo, resta la rotella
            assert!(b[..20].iter().all(|x| *x == 0));
            assert_ne!(topo::ROTELLA.swap(0, SeqCst), 0);
            BLOCCO.store(false, SeqCst);
            // menu F9 sulla partita: niente, nemmeno Q, Esc e il movimento del mouse; gli eventi diventano tutti "lasciato"
            crate::finestra::finta_partita(true);
            for n in [256usize, 20, 16] {
                stato(1, n as u32, b.as_mut_ptr());
                assert!(b[..n].iter().all(|x| *x == 0), "{n}");
            }
            topo::ROTELLA.store(0, SeqCst);
            unsafe extern "system" fn due(_: usize, _: u32, p: *mut c_void, quanti: *mut u32, _: u32) -> i32 {
                let e = p as *mut u32;
                (*e, *e.add(1), *e.add(6), *e.add(7), *quanti) = (0x11, 0x80, 0, 25, 2);
                0
            }
            let vera = EVENTI_ORIG.swap(due as *const () as usize, SeqCst);
            let (mut e, mut quanti) = ([9u32; 12], 2);
            eventi(1, 24, e.as_mut_ptr() as _, &mut quanti, 0);
            assert_eq!((quanti, e[0], e[1], e[6], e[7]), (2, 0x11, 0, 0, 0));
            EVENTI_ORIG.store(vera, SeqCst);
            crate::finestra::finta_partita(false);
            // arena aperta: passano solo Q ed Esc, e il movimento del puntatore senza i clic
            crate::finestra::finta(true);
            stato(1, 256, b.as_mut_ptr());
            assert!((0..256).all(|k| (b[k] != 0) == [0x10, 0x01].contains(&k)));
            stato(2, 20, b.as_mut_ptr());
            assert!(b[..8].iter().all(|x| *x != 0) && b[12..20].iter().all(|x| *x == 0));
            crate::finestra::finta(false);
            stato(2, 20, b.as_mut_ptr());
            assert_eq!(b[19], 0x80);
            // finestre dei colori: lo stesso, ma allo specchio W A S D girano l'anteprima
            for (gira, passano) in [(false, vec![0x10, 0x01]), (true, vec![0x10, 0x01, 0x11, 0x1e, 0x1f, 0x20])] {
                crate::finestra::finti_colori(Some(gira));
                stato(1, 256, b.as_mut_ptr());
                assert!((0..256).all(|k| (b[k] != 0) == passano.contains(&k)));
            }
            crate::finestra::finti_colori(None);
            // scrivendo un codice si ferma solo la tastiera, e torna da sola
            sto_scrivendo();
            stato(1, 256, b.as_mut_ptr());
            assert!(b.iter().all(|x| *x == 0));
            stato(2, 20, b.as_mut_ptr());
            assert_eq!(b[19], 0x80);
            std::thread::sleep(Duration::from_millis(350));
            stato(1, 256, b.as_mut_ptr());
            assert_eq!(b[33], 0x80);
        }
    }
    /// Serve il percorso della dll dell'amico in PANNELLO.
    #[test]
    fn firme_del_pannello() {
        let Ok(p) = std::env::var("PANNELLO") else { return };
        let b = std::fs::read(p).unwrap();
        let a = |r: usize| u64::from_le_bytes(b[r - 4096 + 1024..][..8].try_into().unwrap());
        for (r, v) in FIRME {
            assert_eq!(a(r), v, "{r:#x}");
        }
        assert!(attesa_giusta(a(SOGLIA) as usize), "{:#x}", a(SOGLIA));
    }
}
