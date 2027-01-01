//! "Modifica" (tasto 2) nel menu "Cambia aspetto": parti della skin e colori, con le liste originali del gioco.
//! Indirizzi validi per Nightreign 1.03.3. Se i byte non corrispondono non si tocca niente.
mod amici;
mod arena;
mod arena_dati;
mod arena_numeri;
mod boss;
mod buio;
mod capelli;
mod colore;
mod comando;
mod compagno;
mod consegna;
mod dcx;
mod effetti;
mod evocatori;
mod filmati;
mod finestra;
mod fuoco;
mod gioco;
mod grado;
mod guinzaglio;
mod icone;
mod ignoto;
mod incontro;
mod indietro;
mod invasori;
mod lista;
mod mercante;
mod misure;
mod moto;
mod motore;
mod mouse;
mod nuove;
mod online;
mod parti;
mod passive;
mod penombra;
mod poteri;
mod premi;
mod preset;
mod regole;
mod reliquia;
mod reliquia_memoria;
mod reliquie;
mod rotella;
mod scena;
mod spedizioni;
mod suoni;
mod tabelle;
mod tasti;
mod topo;
mod tregua;
mod trovare;
mod trucchi;
mod tinta;
mod titolo;
mod ui;
mod vesti;
mod zone;

use gioco::*;
use std::{
    ffi::c_void,
    io::Write,
    path::PathBuf,
    ptr::null_mut,
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst},
        Mutex, Once,
    },
};
use windows::Win32::{
    Foundation::{HMODULE, MAX_PATH},
    System::LibraryLoader::GetModuleFileNameW,
};

static MODULO: AtomicUsize = AtomicUsize::new(0);
static AVVIO: Once = Once::new();
static REGISTRO: Mutex<Option<PathBuf>> = Mutex::new(None);

/// Finestra "Cambia aspetto" aperta adesso.
static SPECCHIO: AtomicUsize = AtomicUsize::new(0);
static VISTO: AtomicBool = AtomicBool::new(false);
static GIRO: AtomicUsize = AtomicUsize::new(0);

pub fn scrivi(s: &str) {
    #[cfg(test)]
    println!("{s}");
    if let Some(p) = REGISTRO.lock().unwrap().as_ref() {
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(p) {
            let _ = writeln!(f, "{s}");
        }
    }
}

azione!(VUOTA_SEMPRE, sempre, (_i: *mut c_void) -> bool, { true });
/// Una pressione vale una volta sola: tenendo premuto il gioco ripete il tasto.
fn ripetuto() -> bool {
    static PRIMA: Mutex<Option<std::time::Instant>> = Mutex::new(None);
    let mut t = PRIMA.lock().unwrap();
    let r = t.is_some_and(|x| x.elapsed().as_millis() < 350);
    *t = Some(std::time::Instant::now());
    r
}
azione!(NIENTE, niente, (_i: *mut c_void) -> (), {});
azione!(RELIQUIE_PREMUTO, reliquie_premuto, (_i: *mut c_void) -> (), {
    if !ripetuto() {
        ui::apri_reliquie();
    }
});
azione!(START_PREMUTO, start_premuto, (_i: *mut c_void) -> (), {
    if !ripetuto() {
        ui::premuto();
    }
});
azione!(PREMUTO, premuto, (_i: *mut c_void) -> (), {
    let d = SPECCHIO.load(SeqCst);
    if d == 0 {
        return;
    }
    if ripetuto() {
        return;
    }
    if !apri_se_pronta(d) {
        scrivi("[menu] la skin sta caricando: la finestra si apre appena e' pronta");
        IN_ATTESA.store(true, SeqCst);
    }
});
/// Tasto 2 premuto mentre la skin caricava. Aprendo subito, il cambio di modello resterebbe a meta' e le parti sarebbero di un'altra skin.
static IN_ATTESA: AtomicBool = AtomicBool::new(false);
unsafe fn apri_se_pronta(d: usize) -> bool {
    if leggi(d + 0x2bb8 + 0x84) & 0xffff_ffff != 2 {
        return false;
    }
    match anteprima(d) {
        Some(m) if !parti::elenca_modello(m).is_empty() => {
            IN_ATTESA.store(false, SeqCst);
            lista::apri(d, m);
            true
        }
        _ => false,
    }
}
/// Il gioco tiene pronte due anteprime e alterna: qui il modello di quella mostrata.
fn anteprima(d: usize) -> Option<usize> {
    let quale = leggi(d + 0x2bb8 + 0x80) & 1;
    Some(leggi(leggi(d + 0x2bb8 + 0x70 + quale * 8) + 0x858)).filter(|m| *m != 0)
}
/// Porta il modello mostrato nello specchio ai colori scelti.
fn applica_specchio(capelli: bool) {
    if let Some(m) = anteprima(SPECCHIO.load(SeqCst)) {
        parti::applica_modello(m, capelli);
    }
}

#[repr(C, align(16))]
struct Memoria16([u8; 0x100]);

type Costruttore = unsafe extern "system" fn(usize, usize, u8, usize, usize) -> usize;
unsafe extern "system" fn dopo_costruttore(d: usize, scena: usize, b: u8, a: usize, c: usize) -> usize {
    let r = f::<Costruttore>(0x9479d0)(d, scena, b, a, c);
    SPECCHIO.store(r, SeqCst);
    VISTO.store(false, SeqCst);
    IN_ATTESA.store(false, SeqCst);
    aggiungi_tasto(r, "Modifica", 0xd1, &PREMUTO);
    scrivi(&format!("[menu] specchio aperto {r:#x}, tasto aggiunto"));
    r
}
/// Voce nella barra in basso di una finestra del gioco, con il suo tasto.
unsafe fn aggiungi_tasto(d: usize, nome: &str, codice: u32, azione: &'static Tabella) {
    let nome: Vec<u16> = nome.encode_utf16().chain([0]).collect();
    let formato: Vec<u16> = "%s\0".encode_utf16().collect();
    let mut testo = Memoria16([0; 0x100]);
    let mut tasto = Memoria16([0; 0x100]);
    let (t, k) = (&mut testo as *mut _ as usize, &mut tasto as *mut _ as usize);
    let uno = 1u8;
    f::<unsafe extern "C" fn(usize, *const u16, *const u16) -> usize>(0x7ab6d0)(t, formato.as_ptr(), nome.as_ptr());
    f::<unsafe extern "system" fn(usize, u32, *const u8, usize, u8) -> usize>(0x7a9610)(k, codice, &uno, t, 1);
    let (mut az, mut cond) = (Funzione::nuova(azione), Funzione::nuova(&VUOTA_SEMPRE));
    f::<unsafe extern "system" fn(usize, usize, *mut Funzione, *mut Funzione) -> usize>(0x78cb90)(d, k, az.pronta(), cond.pronta());
}

type Aggiorna = unsafe extern "system" fn(usize, f32, usize) -> usize;
unsafe extern "system" fn aggiorna(d: usize, dt: f32, x: usize) -> usize {
    let r = f::<Aggiorna>(0x949670)(d, dt, x);
    if IN_ATTESA.load(SeqCst) {
        apri_se_pronta(d);
    }
    let giro = GIRO.fetch_add(1, SeqCst);
    if giro % 4 == 0 {
        SPECCHIO.store(d, SeqCst);
        if !VISTO.swap(true, SeqCst) {
            scrivi(&format!("[modello] {:#x}", anteprima(d).unwrap_or(0)));
        }
        applica_specchio(giro % 16 == 0);
    }
    r
}

fn installa() -> Result<(), String> {
    prepara()?;
    controlla(0x949267, &[0xe8])?;
    controlla(0x7a9610, &[])?;
    if leggi(rva(0x2c4fdc0 + 0x78)) != rva(0x949670) {
        return Err("menu Cambia aspetto diverso dal previsto".into());
    }
    devia_chiamata(0x949267, 0x9479d0, dopo_costruttore as *const () as usize)?;
    for r in [0x7ef520, 0x7f0a30, 0x812f70, 0x78c390, 0x600e30, 0x80b130] {
        if leggi(rva(r)) == 0 {
            return Err(format!("funzione assente a {r:#x}"));
        }
    }
    lista::registra()?;
    parti::avvia();
    scrivi_memoria(rva(0x2c4fdc0 + 0x78), &(aggiorna as *const () as usize).to_le_bytes())
}

/// Cartella in cui sta questa dll.
pub fn cartella_dll() -> Option<PathBuf> {
    percorso(Some(HMODULE(MODULO.load(SeqCst) as *mut _))).parent().map(|p| p.to_path_buf())
}
fn percorso(m: Option<HMODULE>) -> PathBuf {
    let mut b = [0u16; MAX_PATH as usize * 4];
    let n = unsafe { GetModuleFileNameW(m, &mut b) } as usize;
    PathBuf::from(String::from_utf16_lossy(&b[..n]))
}

/// Chiamata da avvio.dll (installatore/avvio) prima che il gioco parta.
#[no_mangle]
pub extern "C" fn skin_init() -> bool {
    std::panic::catch_unwind(|| {
        AVVIO.call_once(|| {
            let io = percorso(Some(HMODULE(MODULO.load(SeqCst) as *mut _)));
            *REGISTRO.lock().unwrap() = Some(io.with_file_name("skin_personalizzate.log"));
            let _ = std::fs::remove_file(io.with_file_name("skin_personalizzate.log"));
            colore::carica(io.with_file_name("skin_palette.txt"));
            preset::carica(io.with_file_name("skin_preset.txt"));
            parti::ricorda(io.with_file_name("skin_colori.txt"));
            scrivi(&match installa() {
                Ok(()) => {
                    tasti::avvia();
                    indietro::avvia();
                    rotella::avvia();
                    if let Err(x) = icone::installa() {
                        scrivi(&format!("[reliquie] tasti del gioco nel menu non attivi: {x}"));
                    }
                    if let Err(x) = finestra::installa() {
                        scrivi(&format!("[finestre] freccia del mouse in partita non disponibile: {x}"));
                    }
                    if let Err(x) = ui::installa() {
                        scrivi(&format!("[interfaccia] voce non aggiunta: {x}"));
                    }
                    if let Err(x) = titolo::installa() {
                        scrivi(&format!("[titolo] resta quello del gioco: {x}"));
                    }
                    if let Err(x) = spedizioni::installa() {
                        scrivi(&format!("[arena] bottone non aggiunto: {x}"));
                    }
                    if let Err(x) = motore::avvia() {
                        scrivi(&format!("[motore] non attivo: {x}"));
                    }
                    if let Err(x) = online::installa() {
                        scrivi(&format!("[online] risposte del server non leggibili: {x}"));
                    }
                    if let Err(x) = incontro::installa() {
                        scrivi(&format!("[online] chi resta da solo non ricomincia a cercare: {x}"));
                    }
                    if let Err(x) = filmati::installa() {
                        scrivi(&format!("[filmati] le aquile restano: {x}"));
                    }
                    nuove::avvia(nuove::da_testo(&std::fs::read_to_string(io.with_file_name("skin_nuove.txt")).unwrap_or_default()));
                    "pronta".into()
                }
                Err(x) => format!("non attiva: {x}"),
            });
        });
    })
    .is_ok()
}

#[no_mangle]
extern "system" fn DllMain(h: *mut c_void, motivo: u32, _: *mut c_void) -> i32 {
    if motivo == 1 {
        MODULO.store(h as usize, SeqCst);
    }
    let _ = null_mut::<u8>();
    1
}
