//! Finestra dei colori col controller: B torna indietro di un passo. Il gioco con B chiuderebbe la finestra, quindi
//! mentre si e' in un passo interno non lo riceve. Va rinnovato a ogni fotogramma, cosi' non puo' restare nascosto.
use crate::{comando::Leve, fuoco, gioco::*, scrivi};
use std::{
    ffi::c_void,
    sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering::SeqCst},
    time::Duration,
};
use windows::{
    core::{s, w, PCSTR},
    Win32::System::{
        LibraryLoader::{GetModuleHandleW, GetProcAddress},
        SystemInformation::GetTickCount64,
    },
};

static FINO: AtomicU64 = AtomicU64::new(0);
/// Il gioco legge i tasti da qui dentro: B si puo' nascondere.
static PRONTO: AtomicBool = AtomicBool::new(false);
/// Steam consegna il rilascio un attimo dopo.
const ANCORA: u64 = 300;

pub fn pronto() -> bool {
    PRONTO.load(SeqCst)
}
fn nascosto(ora: u64) -> bool {
    ora < FINO.load(SeqCst)
}
/// `dentro`: si e' in un passo interno. Tornati al primo, B resta nascosto finche' non viene lasciato.
pub fn giro(dentro: bool, tasti: u32, ora: u64) {
    if dentro || (nascosto(ora) && tasti & fuoco::B != 0) {
        FINO.store(ora + ANCORA, SeqCst);
    }
}
fn adesso() -> bool {
    nascosto(unsafe { GetTickCount64() })
}

// ---- Steam Input: posto 17 della tabella, GetDigitalActionData ----
const POSTO: usize = 17;
static STEAM: AtomicUsize = AtomicUsize::new(0);
static NOME: AtomicUsize = AtomicUsize::new(0);
static NOME_LEVA: AtomicUsize = AtomicUsize::new(0);
/// Come il gioco chiama i tasti per Steam, e il loro numero da noi. Il primo e' B.
const TASTI: [(PCSTR, u32); 12] = [
    (s!("pad_r_right"), fuoco::B), (s!("pad_r_down"), fuoco::A), (s!("pad_r_left"), fuoco::X), (s!("pad_r_up"), fuoco::Y),
    (s!("pad_l_up"), fuoco::SU), (s!("pad_l_down"), fuoco::GIU), (s!("pad_l_left"), fuoco::SINISTRA), (s!("pad_l_right"), fuoco::DESTRA),
    (s!("pad_l_shoulder"), fuoco::LB), (s!("pad_r_shoulder"), 0x20), (s!("pad_l_trigger"), 0x40), (s!("pad_r_trigger"), 0x80),
];
const ASSI: [PCSTR; 4] = [s!("left_analog_controls"), s!("right_analog_controls"), s!("pad_l_trigger"), s!("pad_r_trigger")];
static NUMERI: [AtomicU64; 12] = [const { AtomicU64::new(0) }; 12];
static NUMERI_ASSI: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];
static SCRITTI: AtomicU32 = AtomicU32::new(0);
static RIPROVA: AtomicU64 = AtomicU64::new(0);
/// I numeri di Steam si chiedono solo dal thread del gioco; finche' Steam non e' pronto sono zero.
unsafe fn chiedi_numeri(o: usize) {
    let ora = GetTickCount64();
    if NUMERI[0].load(SeqCst) != 0 || ora < RIPROVA.load(SeqCst) || NOME.load(SeqCst) == 0 {
        return;
    }
    RIPROVA.store(ora + 500, SeqCst);
    for (i, (n, _)) in TASTI.iter().enumerate().rev() {
        NUMERI[i].store(std::mem::transmute::<usize, Nome>(NOME.load(SeqCst))(o, *n), SeqCst);
    }
    if NOME_LEVA.load(SeqCst) != 0 {
        for (q, n) in NUMERI_ASSI.iter().zip(ASSI) {
            q.store(std::mem::transmute::<usize, Nome>(NOME_LEVA.load(SeqCst))(o, n), SeqCst);
        }
    }
}
/// Un controller letto da Steam, com'era prima di nasconderlo al gioco: le nostre finestre lo leggono da qui.
struct Visto {
    pad: AtomicU64,
    ora: AtomicU64,
    tasti: AtomicU32,
    assi: [AtomicU32; 6],
}
static VISTI: [Visto; 4] = [const { Visto { pad: AtomicU64::new(0), ora: AtomicU64::new(0), tasti: AtomicU32::new(0), assi: [const { AtomicU32::new(0) }; 6] } }; 4];
fn posto(pad: u64) -> Option<&'static Visto> {
    let v = VISTI.iter().find(|v| {
        let p = v.pad.load(SeqCst);
        p == pad || (p == 0 && v.pad.compare_exchange(0, pad, SeqCst, SeqCst).is_ok())
    })?;
    v.ora.store(unsafe { GetTickCount64() }, SeqCst);
    Some(v)
}
fn nota(pad: u64, tasto: u64, giu: bool) {
    if pad == 0 || tasto == 0 {
        return;
    }
    let Some(i) = NUMERI.iter().position(|n| n.load(SeqCst) == tasto) else { return };
    let Some(v) = posto(pad) else { return };
    // nel registro una volta per tasto: se uno non risponde si vede subito se e' arrivato
    if giu && SCRITTI.fetch_or(TASTI[i].1, SeqCst) & TASTI[i].1 == 0 {
        scrivi(&format!("[menu] controller: arriva {}", unsafe { TASTI[i].0.to_string() }.unwrap_or_default()));
    }
    if giu {
        v.tasti.fetch_or(TASTI[i].1, SeqCst);
    } else {
        v.tasti.fetch_and(!TASTI[i].1, SeqCst);
    }
}
fn nota_asse(pad: u64, quale: u64, dove: [f32; 2]) {
    if pad == 0 || quale == 0 {
        return;
    }
    let Some(i) = NUMERI_ASSI.iter().position(|n| n.load(SeqCst) == quale) else { return };
    let Some(v) = posto(pad) else { return };
    if dove.iter().any(|x| x.abs() > 0.6) && SCRITTI.fetch_or(1 << (20 + i), SeqCst) & 1 << (20 + i) == 0 {
        scrivi(&format!("[menu] controller: arriva {}", unsafe { ASSI[i].to_string() }.unwrap_or_default()));
    }
    let d = dove.map(|x| if x.is_finite() { x.clamp(-1.0, 1.0) } else { 0.0 }.to_bits());
    if i < 2 {
        v.assi[i * 2].store(d[0], SeqCst);
        v.assi[i * 2 + 1].store(d[1], SeqCst);
    } else {
        v.assi[i + 2].store(d[0], SeqCst);
    }
}
/// I controller che Steam sta leggendo per il gioco, tutti insieme; niente se non ne legge.
pub fn da_steam(ora: u64) -> Option<Leve> {
    let mut r = None;
    for v in VISTI.iter().filter(|v| v.pad.load(SeqCst) != 0 && ora.saturating_sub(v.ora.load(SeqCst)) < 300) {
        let a = |i: usize| f32::from_bits(v.assi[i].load(SeqCst));
        let l = Leve { tasti: v.tasti.load(SeqCst), sinistra: [a(0), a(1)], destra: [a(2), a(3)], grilletti: [a(4), a(5)] };
        r.get_or_insert_with(Leve::default).unisci(&l);
    }
    r
}
type Dato = unsafe extern "system" fn(usize, *mut [u8; 2], u64, u64) -> *mut [u8; 2];
type Nome = unsafe extern "system" fn(usize, PCSTR) -> u64;
unsafe extern "system" fn dato(o: usize, fuori: *mut [u8; 2], pad: u64, tasto: u64) -> *mut [u8; 2] {
    let r = std::mem::transmute::<usize, Dato>(STEAM.load(SeqCst))(o, fuori, pad, tasto);
    if !r.is_null() {
        chiedi_numeri(o);
        nota(pad, tasto, (*r)[0] != 0);
        // B solo se va nascosto; con una nostra finestra aperta anche tutto il resto, o il personaggio si muoverebbe
        if tasto != 0 && if tasto == NUMERI[0].load(SeqCst) { adesso() } else { crate::finestra::comanda() } || tasto != 0 && crate::finestra::partita_ferma() {
            (*r)[0] = 0;
        }
    }
    r
}
/// Levette e grilletti: posto 21, GetAnalogActionData. Modo, x, y, attivo.
const POSTO_LEVE: usize = 21;
static LEVE: AtomicUsize = AtomicUsize::new(0);
#[repr(C, packed)]
struct Leva {
    modo: i32,
    dove: [f32; 2],
    attiva: u8,
}
type DatoLeva = unsafe extern "system" fn(usize, *mut Leva, u64, u64) -> *mut Leva;
unsafe extern "system" fn leva(o: usize, fuori: *mut Leva, pad: u64, quale: u64) -> *mut Leva {
    let r = std::mem::transmute::<usize, DatoLeva>(LEVE.load(SeqCst))(o, fuori, pad, quale);
    if !r.is_null() {
        chiedi_numeri(o);
        nota_asse(pad, quale, (*r).dove);
        let anteprima = quale != 0 && quale == NUMERI_ASSI[1].load(SeqCst) && crate::finestra::anteprima_libera();
        if crate::finestra::comanda() && !anteprima || crate::finestra::partita_ferma() {
            (*r).dove = [0.0; 2];
        }
    }
    r
}
unsafe fn steam(pannello: bool) -> Result<bool, String> {
    let Ok(m) = GetModuleHandleW(w!("steam_api64.dll")) else { return Ok(false) };
    let (Some(o), Some(n)) = (GetProcAddress(m, s!("SteamAPI_SteamInput_v006")), GetProcAddress(m, s!("SteamAPI_ISteamInput_GetDigitalActionHandle"))) else {
        return Err("Steam Input assente".into());
    };
    let o = std::mem::transmute::<_, unsafe extern "system" fn() -> usize>(o)();
    let t = leggi(o);
    let prima = leggi(t + POSTO * 8);
    // il pannello deve aver gia' messo la sua deviazione: leggendo la tabella dopo di noi devierebbe la nostra
    if prima == 0 || (pannello && leggi(prima) & 0xff != 0xe9) {
        return Ok(false);
    }
    let leve = leggi(t + POSTO_LEVE * 8);
    if leve != 0 {
        LEVE.store(leve, SeqCst);
        scrivi_memoria(t + POSTO_LEVE * 8, &(leva as *const () as usize).to_le_bytes())?;
    }
    STEAM.store(prima, SeqCst);
    NOME.store(n as usize, SeqCst);
    if let Some(n) = GetProcAddress(m, s!("SteamAPI_ISteamInput_GetAnalogActionHandle")) {
        NOME_LEVA.store(n as usize, SeqCst);
    }
    scrivi_memoria(t + POSTO * 8, &(dato as *const () as usize).to_le_bytes())?;
    Ok(true)
}

// ---- XInput: si entra nella deviazione del pannello, un salto verso `jmp [indirizzo]` ----
static XINPUT: [AtomicUsize; 2] = [AtomicUsize::new(0), AtomicUsize::new(0)];
/// I tasti di ogni controller xinput com'erano prima di nasconderli al gioco.
static GREZZI: [AtomicU32; 4] = [const { AtomicU32::new(0) }; 4];
/// Un tasto qualunque di un controller e' premuto.
pub fn premuti(ora: u64) -> bool {
    GREZZI.iter().any(|g| g.load(SeqCst) != 0) || da_steam(ora).is_some_and(|l| l.tasti != 0)
}
type Stato = unsafe extern "system" fn(u32, *mut c_void) -> u32;
unsafe fn senza_b(i: usize, n: u32, p: *mut c_void) -> u32 {
    let r = std::mem::transmute::<usize, Stato>(XINPUT[i].load(SeqCst))(n, p);
    if let Some(g) = GREZZI.get(n as usize) {
        g.store(if r == 0 && !p.is_null() { (p as *const u8).add(4).cast::<u16>().read_unaligned() as u32 } else { 0 }, SeqCst);
    }
    if r == 0 && !p.is_null() && adesso() {
        // XINPUT_STATE: pacchetto, poi i tasti
        let t = (p as *mut u8).add(4) as *mut u16;
        t.write_unaligned(t.read_unaligned() & !0x2000);
    }
    if r == 0 && !p.is_null() && crate::finestra::comanda() {
        let t = (p as *mut u8).add(4) as *mut u16;
        t.write_unaligned(t.read_unaligned() & 0x2000);
        // grilletti e levette; la destra allo specchio gira l'anteprima
        let quanti = if crate::finestra::anteprima_libera() { 6 } else { 10 };
        std::ptr::write_bytes((p as *mut u8).add(6), 0, quanti);
    }
    if r == 0 && !p.is_null() && crate::finestra::partita_ferma() {
        std::ptr::write_bytes((p as *mut u8).add(4), 0, 12);
    }
    r
}
unsafe extern "system" fn stato(n: u32, p: *mut c_void) -> u32 {
    senza_b(0, n, p)
}
unsafe extern "system" fn stato_ex(n: u32, p: *mut c_void) -> u32 {
    senza_b(1, n, p)
}
/// Dove sta scritto l'indirizzo a cui porta la deviazione messa all'inizio di una funzione.
fn meta(funzione: usize) -> Option<usize> {
    let b = leggi(funzione).to_le_bytes();
    if b[0] != 0xe9 {
        return None;
    }
    let ponte = (funzione as i64 + 5 + i32::from_le_bytes(b[1..5].try_into().unwrap()) as i64) as usize;
    (leggi(ponte) & 0xffff_ffff_ffff == 0x25ff).then_some(ponte + 6)
}
unsafe fn xinput() -> bool {
    let Ok(m) = GetModuleHandleW(w!("xinput1_4.dll")) else { return false };
    let quali = [(GetProcAddress(m, s!("XInputGetState")), stato as *const () as usize), (GetProcAddress(m, PCSTR(100 as _)), stato_ex as *const () as usize)];
    let mut fatti = 0;
    for (i, (fun, nuova)) in quali.into_iter().enumerate() {
        let Some(q) = fun.and_then(|x| meta(x as usize)) else { continue };
        let prima = leggi(q);
        if prima != 0 {
            XINPUT[i].store(prima, SeqCst);
            fatti += scrivi_memoria(q, &nuova.to_le_bytes()).is_ok() as u32;
        }
    }
    fatti > 0
}
/// Senza il pannello: il gioco chiama xinput da un posto solo, `jmp [indirizzo]`, e l'indirizzo e' questo.
const SALTO: usize = 0x27a9f95;
const INDIRIZZO: usize = 0xd8fc9c;
unsafe fn xinput_del_gioco() -> Result<(), String> {
    let vera = GetModuleHandleW(w!("xinput1_4.dll")).ok().and_then(|m| GetProcAddress(m, s!("XInputGetState"))).ok_or("xinput non caricato")? as usize;
    let mut atteso = vec![0xff, 0x25];
    atteso.extend((INDIRIZZO as i32 - (SALTO as i32 + 6)).to_le_bytes());
    controlla(SALTO, &atteso)?;
    al_posto_di(rva(INDIRIZZO), vera)
}
unsafe fn al_posto_di(q: usize, vera: usize) -> Result<(), String> {
    if leggi(q) != vera {
        return Err("xinput gia' deviato da altri".into());
    }
    XINPUT[0].store(vera, SeqCst);
    scrivi_memoria(q, &(stato as *const () as usize).to_le_bytes())
}

pub fn avvia() {
    std::thread::spawn(|| unsafe {
        // prima si preparano il gioco e il pannello
        std::thread::sleep(Duration::from_secs(25));
        let pannello = GetModuleHandleW(w!("pannello_reliquie.dll")).is_ok();
        let x = if pannello { xinput() } else { xinput_del_gioco().map_err(|e| scrivi(&format!("[menu] controller: {e}"))).is_ok() };
        let mut s = false;
        for _ in 0..60 {
            match steam(pannello) {
                Ok(true) => {
                    s = true;
                    break;
                }
                Ok(false) => std::thread::sleep(Duration::from_secs(2)),
                Err(e) => {
                    scrivi(&format!("[menu] {e}"));
                    break;
                }
            }
        }
        // senza Steam il gioco legge xinput; con Steam li legge tutti e due e servono entrambi
        PRONTO.store(s && x, SeqCst);
        scrivi(&format!("[menu] B torna indietro: Steam {s}, xinput {x}"));
    });
}

#[cfg(test)]
mod prove {
    use super::*;
    #[test]
    fn b_nascosto_solo_dentro_e_fino_al_rilascio() {
        giro(false, fuoco::B, 1000);
        assert!(!nascosto(1000)); // al primo passo B chiude la finestra
        giro(true, 0, 1000);
        assert!(nascosto(1299) && !nascosto(1300));
        giro(true, fuoco::B, 1100); // torna al primo passo tenendo premuto
        giro(false, fuoco::B, 1390);
        giro(false, fuoco::B, 1600);
        assert!(nascosto(1899));
        giro(false, 0, 1700); // lasciato
        assert!(!nascosto(1900));
        giro(false, fuoco::B, 1900);
        assert!(!nascosto(1900));
        FINO.store(0, SeqCst);
        unsafe extern "system" fn finto(_: usize, r: *mut [u8; 2], _: u64, _: u64) -> *mut [u8; 2] {
            *r = [1, 1];
            r
        }
        unsafe extern "system" fn pad(_: u32, p: *mut c_void) -> u32 {
            (p as *mut u8).add(4).cast::<u16>().write_unaligned(0x3000);
            0
        }
        STEAM.store(finto as *const () as usize, SeqCst);
        XINPUT[0].store(pad as *const () as usize, SeqCst);
        NUMERI[0].store(7, SeqCst);
        NUMERI[1].store(9, SeqCst);
        (0..4).for_each(|i| NUMERI_ASSI[i].store(21 + i as u64, SeqCst));
        unsafe {
            let prova = |t| {
                let mut r = [0u8; 2];
                dato(1, &mut r, 1, t);
                r
            };
            let tasti = || {
                let mut p = [0u8; 16];
                stato(0, p.as_mut_ptr() as _);
                u16::from_le_bytes([p[4], p[5]])
            };
            assert_eq!((prova(7), tasti()), ([1, 1], 0x3000));
            FINO.store(u64::MAX, SeqCst);
            assert_eq!((prova(7), prova(8), tasti()), ([0, 1], [1, 1], 0x1000));
            // senza il pannello si cambia l'indirizzo che il gioco usa, e solo se e' quello vero
            let vera = pad as *const () as usize;
            let posto = Box::leak(Box::new(vera)) as *mut usize;
            assert!(al_posto_di(posto as usize, vera + 1).is_err() && *posto == vera);
            al_posto_di(posto as usize, vera).unwrap();
            let mut p = [0u8; 16];
            std::mem::transmute::<usize, Stato>(posto.read_volatile())(0, p.as_mut_ptr() as _);
            assert_eq!(u16::from_le_bytes([p[4], p[5]]), 0x1000);
            FINO.store(0, SeqCst);
            // con l'arena aperta passa solo B
            crate::finestra::finta(true);
            assert_eq!((prova(7), prova(8), tasti()), ([1, 1], [0, 1], 0x2000));
            FINO.store(u64::MAX, SeqCst);
            assert_eq!((prova(7), tasti()), ([0, 1], 0));
            FINO.store(0, SeqCst);
            unsafe extern "system" fn piena(_: usize, r: *mut Leva, _: u64, _: u64) -> *mut Leva {
                *r = Leva { modo: 3, dove: [1.0, -1.0], attiva: 1 };
                r
            }
            LEVE.store(piena as *const () as usize, SeqCst);
            let muove = || {
                let mut l = Leva { modo: 0, dove: [0.0; 2], attiva: 0 };
                leva(1, &mut l, 1, 1);
                let d = l.dove;
                (d, l.attiva)
            };
            assert_eq!(muove(), ([0.0; 2], 1));
            crate::finestra::finta(false);
            assert_eq!(muove(), ([1.0, -1.0], 1));
            // le nostre finestre vedono quello che al gioco si nasconde: tasti, levette e grilletti
            let asse = |quale| {
                let mut l = Leva { modo: 0, dove: [0.0; 2], attiva: 0 };
                leva(1, &mut l, 1, quale);
                l.dove
            };
            crate::finestra::finti_colori(Some(false));
            assert_eq!((prova(9), prova(7)), ([0, 1], [1, 1]));
            assert!((21..25).all(|q| asse(q) == [0.0; 2]));
            let l = da_steam(GetTickCount64()).unwrap();
            assert_eq!((l.tasti, l.sinistra, l.destra, l.grilletti), (fuoco::A | fuoco::B, [1.0, -1.0], [1.0, -1.0], [1.0, 1.0]));
            assert!(l.usate() && da_steam(GetTickCount64() + 400).is_none());
            assert_eq!(crate::comando::Comando::nuovo().leve(GetTickCount64()).unwrap().tasti & l.tasti, l.tasti);
            // allo specchio resta al gioco solo la levetta destra, per girare l'anteprima
            crate::finestra::finti_colori(Some(true));
            assert_eq!((asse(21), asse(22), prova(9)), ([0.0; 2], [1.0, -1.0], [0, 1]));
            crate::finestra::finti_colori(None);
            assert_eq!((asse(21), prova(9)), ([1.0, -1.0], [1, 1]));
            // col menu F9 sulla partita niente, nemmeno B; noi sappiamo lo stesso che qualcosa e' premuto
            crate::finestra::finta_partita(true);
            assert_eq!((prova(7), prova(9), tasti()), ([0, 1], [0, 1], 0));
            assert!((21..25).all(|q| asse(q) == [0.0; 2]) && premuti(GetTickCount64()));
            crate::finestra::finta_partita(false);
            assert_eq!((prova(7), tasti()), ([1, 1], 0x3000));
        }
    }
    /// Con la dll vera del pannello, copiata altrove: PANNELLO_VERO = percorso, PANNELLO_PROVA = 1.
    #[test]
    fn deviazione_vera() {
        let Ok(p) = std::env::var("PANNELLO_VERO") else { return };
        unsafe {
            let p: Vec<u16> = p.encode_utf16().chain([0]).collect();
            windows::Win32::System::LibraryLoader::LoadLibraryW(windows::core::PCWSTR(p.as_ptr())).unwrap();
            assert!((0..100).any(|_| {
                std::thread::sleep(Duration::from_millis(100));
                xinput()
            }));
            let f = GetProcAddress(GetModuleHandleW(w!("xinput1_4.dll")).unwrap(), s!("XInputGetState")).unwrap();
            assert_eq!(leggi(meta(f as usize).unwrap()), stato as *const () as usize);
            let mut b = [0u8; 16];
            let r = std::mem::transmute::<_, Stato>(f)(0, b.as_mut_ptr() as _);
            println!("vero: esito {r}, prima {:#x} {:#x}", XINPUT[0].load(SeqCst), XINPUT[1].load(SeqCst));
            assert!(XINPUT[1].load(SeqCst) != 0);
        }
    }
    #[test]
    fn segue_la_deviazione() {
        // codice finto: jmp verso il ponte, poi jmp [indirizzo]
        let mut c = vec![0u8; 64];
        let a = c.as_ptr() as usize;
        assert_eq!(meta(a), None);
        c[0] = 0xe9;
        c[1..5].copy_from_slice(&27i32.to_le_bytes());
        c[32..34].copy_from_slice(&[0xff, 0x25]);
        assert_eq!(meta(a), Some(a + 38));
    }
}
