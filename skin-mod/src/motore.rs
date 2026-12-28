//! Motore dell'arena: il menu accende un interruttore del gioco e gli eventi (strumenti/crea_salto_arena.py) portano
//! il gruppo nel Colosseo col salto del giorno 3. Qui si tiene acceso l'interruttore e si scrive `stato.json`.
use crate::{arena_dati, cartella_dll, gioco::*, scrivi};
use std::{sync::atomic::{AtomicBool, Ordering::SeqCst}, time::Duration};

const GESTORE: usize = 0x3c115a8;
/// Acceso su questo PC quando la spedizione e' partita dal bottone dell'arena. Sta da solo nel suo byte: cosi' non si tocca mai un interruttore scritto dal gioco.
const MENU: u32 = 7560;
/// Lo accende chi ospita, per tutto il gruppo.
const ARENA: u32 = 7525;
const SPEDIZIONE: u32 = 7500;
const SALTO: u32 = 7523;
const DAL_BOSS: u32 = 7510;

/// Byte e bit di un interruttore, come in 0x60d330: blocchi da mille in un albero ordinato. `None` se non si legge.
fn posto(gestore: usize, n: u32) -> Option<(usize, u8)> {
    let v = blocco(gestore + 0x18, 5);
    if v.len() != 5 {
        return None;
    }
    let (quanti, passo, zona, testa) = (v[0] >> 32, v[1] & 0xffff_ffff, v[2], v[4]);
    if quanti != 1000 || passo != 125 {
        return None;
    }
    let (g, r) = (n as usize / quanti, n as usize % quanti);
    let fine = |x: usize| leggi(x + 0x18) >> 8 & 0xff != 0;
    let chiave = |x: usize| leggi(x + 0x20) & 0xffff_ffff;
    let (mut nodo, mut buono) = (leggi(testa + 8), testa);
    for _ in 0..64 {
        if nodo == 0 || fine(nodo) {
            break;
        }
        nodo = if chiave(nodo) >= g {
            buono = nodo;
            leggi(nodo)
        } else {
            leggi(nodo + 0x10)
        };
    }
    if testa == 0 || buono == testa || fine(buono) || chiave(buono) != g {
        return None;
    }
    let inizio = match leggi(buono + 0x28) & 0xffff_ffff {
        1 => zona + (leggi(buono + 0x30) & 0xffff_ffff) * passo,
        2 => leggi(buono + 0x30),
        _ => 0,
    };
    (inizio > 0x10000).then_some((inizio + r / 8, 7 - (r % 8) as u8))
}
fn acceso(gestore: usize, n: u32) -> Option<bool> {
    let (a, b) = posto(gestore, n)?;
    Some(blocco(a & !7, 1).first()?.to_le_bytes()[a & 7] >> b & 1 == 1)
}
fn metti(gestore: usize, n: u32, si: bool) -> bool {
    use windows::Win32::System::{Diagnostics::Debug::WriteProcessMemory, Threading::GetCurrentProcess};
    let Some((a, b)) = posto(gestore, n) else { return false };
    let Some(v) = blocco(a & !7, 1).first().map(|v| v.to_le_bytes()[a & 7]) else { return false };
    let v = if si { v | 1 << b } else { v & !(1 << b) };
    unsafe { WriteProcessMemory(GetCurrentProcess(), a as _, &v as *const u8 as _, 1, None) }.is_ok()
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Visto {
    /// Premuto Avvia nell'arena.
    partita: bool,
    arena: bool,
    spedizione: bool,
    salto: bool,
    boss: bool,
}
/// Fase e messaggio per la finestra.
fn racconta(v: Visto) -> (&'static str, &'static str) {
    match v {
        Visto { spedizione: true, arena: true, boss: true, .. } => ("dal_boss", ""),
        Visto { spedizione: true, arena: true, .. } => ("in_viaggio", ""),
        _ => ("pronta", "Colosseo, boss: Cavaliere del Crogiolo"),
    }
}
fn testo(v: Visto) -> String {
    let (fase, m) = racconta(v);
    format!("{{ \"versione\": 1, \"fase\": \"{fase}\", \"messaggio\": \"{m}\", \"ospite\": null }}\n")
}
fn scrivi_stato(t: &str) -> std::io::Result<()> {
    let c = arena_dati::cartella().ok_or(std::io::ErrorKind::NotFound)?;
    let tmp = c.join("stato.json.tmp");
    std::fs::write(&tmp, t)?;
    std::fs::rename(tmp, c.join("stato.json"))
}
static PARTITA: AtomicBool = AtomicBool::new(false);
static PRONTO: AtomicBool = AtomicBool::new(false);
/// Il salto c'e': senza, dal bottone dell'arena partirebbe una spedizione normale.
pub fn pronto() -> bool {
    cfg!(test) || PRONTO.load(SeqCst)
}
/// La spedizione che sta per partire e' quella dell'arena, o una normale.
pub fn parte(arena: bool) {
    if PARTITA.swap(arena, SeqCst) != arena {
        scrivi(&format!("[motore] prossima spedizione: {}", if arena { "arena" } else { "normale" }));
    }
}
fn passo(prima: &mut Option<Visto>) {
    let g = leggi(rva(GESTORE));
    let c = |n| g != 0 && acceso(g, n) == Some(true);
    // vale per una spedizione sola: tornati indietro si riparte da una normale
    if prima.is_some_and(|p| p.spedizione) && !c(SPEDIZIONE) {
        PARTITA.store(false, SeqCst);
    }
    let voluta = PARTITA.load(SeqCst);
    // l'interruttore si ricontrolla sempre: il gioco li azzera fra una spedizione e l'altra
    if g != 0 && acceso(g, MENU).is_some_and(|x| x != voluta) {
        metti(g, MENU, voluta);
    }
    let v = Visto { partita: voluta, arena: c(ARENA), spedizione: c(SPEDIZIONE), salto: c(SALTO), boss: c(DAL_BOSS) };
    if *prima != Some(v) {
        scrivi(&format!("[motore] {v:?}, interruttore del menu {:?}", acceso(g, MENU)));
        if prima.is_none_or(|p| racconta(p) != racconta(v)) {
            if let Err(e) = scrivi_stato(&testo(v)) {
                scrivi(&format!("[motore] stato non scritto: {e}"));
            }
        }
        *prima = Some(v);
    }
}
/// Parte solo se ci sono gli eventi del salto e il codice del gioco e' quello previsto.
pub fn avvia() -> Result<(), String> {
    let eventi = cartella_dll().and_then(|c| Some(c.parent()?.join("mod/event/m12_00_00_00.emevd.dcx")));
    if !eventi.is_some_and(|p| p.is_file()) {
        return Err("eventi del salto non installati".into());
    }
    controlla(0x60d335, &[0x44, 0x8b, 0x49, 0x1c, 0x44, 0x8b, 0xd2, 0x33])?;
    std::thread::spawn(|| {
        let mut prima = None;
        loop {
            passo(&mut prima);
            std::thread::sleep(Duration::from_millis(250));
        }
    });
    PRONTO.store(true, SeqCst);
    scrivi("[motore] pronto: il salto al Colosseo lo comanda il menu Arena");
    Ok(())
}

#[cfg(test)]
mod prove {
    use super::*;
    /// Gestore finto: testa e due blocchi, uno nella zona comune e uno per conto suo.
    #[test]
    fn interruttori() {
        let mut m = vec![0usize; 0x400];
        let b = m.as_mut_ptr() as usize;
        let (testa, sette, nove, zona, suo) = (b + 0x100, b + 0x200, b + 0x300, b + 0x800, b + 0x1000);
        let w = |a: usize, v: usize| unsafe { (a as *mut usize).write(v) };
        w(b + 0x18, 1000 << 32);
        w(b + 0x20, 125);
        w(b + 0x28, zona);
        w(b + 0x38, testa);
        w(testa + 8, sette);
        w(testa + 0x18, 1 << 8);
        for (n, k, t, d, s) in [(sette, 7, 1, 1, testa), (nove, 9, 2, suo, testa)] {
            w(n, s);
            w(n + 0x10, testa);
            w(n + 0x20, k);
            w(n + 0x28, t);
            w(n + 0x30, d);
        }
        w(sette + 0x10, nove);
        assert_eq!(posto(b, 7500), Some((zona + 125 + 62, 3)));
        assert_eq!(posto(b, 9052), Some((suo + 6, 3)));
        assert_eq!((posto(b, 8000), posto(b, 10_000), posto(b, 0)), (None, None, None));
        assert!(metti(b, 7561, true) && metti(b, MENU, true));
        assert_eq!((acceso(b, MENU), acceso(b, 7559), acceso(b, 7561), acceso(b, 8000)), (Some(true), Some(false), Some(true), None));
        assert!(metti(b, MENU, false) && acceso(b, 7561) == Some(true) && acceso(b, MENU) == Some(false));
        // gli interruttori del gioco stanno in altri byte
        assert!([ARENA, SPEDIZIONE, SALTO, DAL_BOSS].iter().all(|n| n / 8 != MENU / 8));
        assert_eq!(posto(0, 7500), None);
    }
    #[test]
    fn fasi() {
        let v = |partita, arena, spedizione, salto, boss| Visto { partita, arena, spedizione, salto, boss };
        let f = |x| arena_dati::Motore::da(&testo(x)).unwrap().fase;
        assert_eq!(f(v(false, false, false, false, false)), "pronta");
        assert_eq!(f(v(true, false, false, false, false)), "pronta");
        assert_eq!(f(v(false, true, true, false, false)), "in_viaggio", "anche per chi segue chi ospita");
        assert_eq!(f(v(true, true, true, true, true)), "dal_boss");
        // giorno 3 normale: niente arena
        assert_eq!(f(v(false, false, true, true, true)), "pronta");
    }
}
