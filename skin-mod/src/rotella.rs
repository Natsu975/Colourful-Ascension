//! Rotellina e movimento del mouse, presi da Windows: il gioco non li legge dalla strada deviata in `tasti` (visto in
//! gioco: contatori sempre a zero). L'ascolto c'e' solo mentre una nostra finestra e' aperta.
use crate::{comando, mouse, scrivi, tasti, topo};
use std::{
    sync::atomic::{AtomicBool, Ordering::SeqCst},
    time::Duration,
};
use windows::Win32::{
    Foundation::{LPARAM, LRESULT, POINT, WPARAM},
    System::LibraryLoader::GetModuleHandleW,
    UI::WindowsAndMessaging::*,
};

static ATTIVO: AtomicBool = AtomicBool::new(false);
/// Vero mentre si ascolta: gli altri contatori non devono contare due volte.
pub fn attivo() -> bool {
    ATTIVO.load(SeqCst)
}
/// Rotellina o spostamento da contare; `prima` e' dove sta il puntatore adesso.
fn conta(messaggio: u32, e: &MSLLHOOKSTRUCT, prima: POINT) {
    match messaggio {
        WM_MOUSEWHEEL => {
            topo::ROTELLA.fetch_add((e.mouseData >> 16) as i16 as i32, SeqCst);
        }
        WM_MOUSEMOVE => {
            let n = e.pt.x.abs_diff(prima.x) + e.pt.y.abs_diff(prima.y);
            comando::MOUSE.fetch_add(n, SeqCst);
            comando::STRADA.fetch_add(n, SeqCst);
        }
        _ => {}
    }
}
unsafe extern "system" fn ascolto(codice: i32, messaggio: WPARAM, dati: LPARAM) -> LRESULT {
    if codice == HC_ACTION as i32 && mouse::leggi().is_some() {
        let mut p = POINT::default();
        if GetCursorPos(&mut p).is_ok() {
            conta(messaggio.0 as u32, &*(dati.0 as *const MSLLHOOKSTRUCT), p);
        }
    }
    CallNextHookEx(None, codice, messaggio, dati)
}
fn serve() -> bool {
    topo::in_ascolto() || tasti::pannello_aperto()
}
pub fn avvia() {
    std::thread::spawn(|| unsafe {
        let mut detto = false;
        loop {
            if !serve() {
                std::thread::sleep(Duration::from_millis(40));
                continue;
            }
            let io = GetModuleHandleW(None).ok().map(|m| m.into());
            let gancio = match SetWindowsHookExW(WH_MOUSE_LL, Some(ascolto), io, 0) {
                Ok(g) => g,
                Err(x) => {
                    scrivi(&format!("[mouse] rotellina non attiva: {x}"));
                    std::thread::sleep(Duration::from_secs(5));
                    continue;
                }
            };
            ATTIVO.store(true, SeqCst);
            if !std::mem::replace(&mut detto, true) {
                scrivi("[mouse] rotellina pronta");
            }
            // Windows chiama l'ascolto mentre si aspettano i messaggi; il timer serve a smettere
            let timer = SetTimer(None, 0, 100, None);
            let mut m = MSG::default();
            while serve() && GetMessageW(&mut m, None, 0, 0).0 > 0 {}
            let _ = KillTimer(None, timer);
            ATTIVO.store(false, SeqCst);
            let _ = UnhookWindowsHookEx(gancio);
        }
    });
}
#[cfg(test)]
#[test]
fn rotella_e_strada() {
    let _una = topo::PROVA.lock().unwrap();
    let e = |x, y, giri: i16| MSLLHOOKSTRUCT { pt: POINT { x, y }, mouseData: (giri as u16 as u32) << 16, ..Default::default() };
    topo::ROTELLA.store(0, SeqCst);
    conta(WM_MOUSEWHEEL, &e(0, 0, -240), POINT::default());
    assert_eq!(topo::scatti(), -2);
    let s = comando::STRADA.load(SeqCst);
    conta(WM_MOUSEMOVE, &e(97, 205, 0), POINT { x: 100, y: 200 });
    assert_eq!(comando::STRADA.load(SeqCst) - s, 8);
}
