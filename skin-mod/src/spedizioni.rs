//! Bottone "Arena" nella lista delle spedizioni, sotto "Profondo della notte" e con lo stesso sfondo animato.
//! La lista del gioco (MatchingBossSelectDialog) e' fatta di voci da 0x28 byte: il numero della voce a +0x10 (100 e'
//! Profondo della notte, e solo lui da' lo sfondo animato), la sua riga di NightBossMenuParam a +0x18, poi otto
//! segni da un byte. La nostra e' una voce 100 con una copia privata della riga: da quella la si riconosce.
use crate::{gioco::*, scena::Pezzo, scrivi};
use std::{
    panic::{catch_unwind, AssertUnwindSafe},
    sync::{atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst}, Mutex, OnceLock},
    time::Instant,
};

const PROFONDO: u32 = 100;
const VOCE: usize = 0x28;
/// Voci della finestra: elenco, griglia col cursore.
const ELENCO: usize = 0x19a0;
const GRIGLIA: usize = 0xff0;
const NOME: &str = "Arena";
const TITOLO: &str = "Arena";
const RIGA: usize = 0x44;

/// Copia della riga di Profondo della notte: il suo indirizzo e' il segno della nostra voce.
static NOSTRA: OnceLock<Box<[u64; RIGA.div_ceil(8)]>> = OnceLock::new();
fn segno() -> usize {
    NOSTRA.get().map_or(0, |r| r.as_ptr() as usize)
}
fn e_nostra(voce: usize) -> bool {
    segno() != 0 && voce != 0 && leggi(voce + 0x18) == segno()
}
/// La voce nuova, partendo dall'ultima della lista (di solito Profondo della notte).
fn voce_da(ultima: [u8; VOCE], riga: usize) -> [u8; VOCE] {
    let mut v = ultima;
    v[0x10..0x14].copy_from_slice(&PROFONDO.to_le_bytes());
    v[0x18..0x20].copy_from_slice(&riga.to_le_bytes());
    v[0x20..].fill(0);
    v
}
/// Il gioco ha appena messo in ordine la sua lista: la nostra voce va in fondo.
unsafe extern "system" fn in_ordine(elenco: usize) -> usize {
    let r = f::<unsafe extern "system" fn(usize) -> usize>(0x8dd320)(elenco);
    let _ = catch_unwind(AssertUnwindSafe(|| aggiungi(elenco)));
    r
}
unsafe fn aggiungi(elenco: usize) {
    let (a, z) = (leggi(elenco + 0x10), leggi(elenco + 0x18));
    if !crate::arena::presente() || a == 0 || z <= a || (z - a) % VOCE != 0 {
        return;
    }
    if (a..z).step_by(VOCE).any(e_nostra) {
        return;
    }
    let ultima = *((z - VOCE) as *const [u8; VOCE]);
    let riga = leggi(z - VOCE + 0x18);
    let copia = blocco(riga, RIGA.div_ceil(8));
    if copia.is_empty() {
        return scrivi("[arena] riga della lista spedizioni non leggibile");
    }
    NOSTRA.get_or_init(|| Box::new(std::array::from_fn(|i| copia[i] as u64)));
    #[repr(align(16))]
    struct Voce(#[allow(dead_code)] [u8; VOCE]);
    let v = Voce(voce_da(ultima, segno()));
    f::<unsafe extern "system" fn(usize, *const Voce) -> usize>(0x9e77c0)(elenco, &v);
    static UNA: std::sync::Once = std::sync::Once::new();
    UNA.call_once(|| scrivi(&format!("[arena] bottone aggiunto alla lista delle spedizioni, voci {}", (z - a) / VOCE + 1)));
}
/// Il gioco disegna una riga della lista. `oggetto` viene consumato: il testo si cerca prima.
unsafe extern "system" fn disegna(voce: usize, oggetto: usize) -> usize {
    let nostra = e_nostra(voce);
    let testo = if nostra {
        // sempre accesa, mai segnata come bersaglio scelto; il riquadro sulla riga (+0x24, +0x25) resta al gioco
        for k in [0x21, 0x22, 0x23, 0x26, 0x27] {
            *((voce + k) as *mut u8) = 0;
        }
        Pezzo::trova(oggetto, "Name/Text_0")
    } else {
        None
    };
    let r = f::<unsafe extern "system" fn(usize, usize) -> usize>(0x8db570)(voce, oggetto);
    if let Some(t) = testo {
        t.scrivi(NOME);
    }
    r
}
/// Riquadro a destra coi dettagli della riga su cui si e'.
unsafe extern "system" fn dettagli(riquadro: usize, voce: usize) -> usize {
    let nostra = e_nostra(voce);
    let r = f::<unsafe extern "system" fn(usize, usize) -> usize>(0x9ff3c0)(riquadro, voce);
    if nostra {
        if let Some(t) = Pezzo::trova(riquadro + 0x78, "ItemList/BossName/Value_1") {
            t.scrivi(TITOLO);
        }
    }
    r
}
/// La schermata delle spedizioni nascosta mentre c'e' l'arena; 0 = nessuna. Resta aperta: il gioco non deve ricaricarla.
static NASCOSTA: AtomicUsize = AtomicUsize::new(0);
/// La lista e, se si riconosce, la schermata che la contiene, con titolo e schede.
unsafe fn si_vede(d: usize, si: bool) {
    let sopra = leggi(leggi(d + 0xfc0) + 8);
    for s in [d, sopra] {
        if [0x2c5e408, 0x2c60178, 0x2c4b078, 0x2c4a6e8].contains(&leggi(s).wrapping_sub(rva(0))) && leggi(s + 0x120) == rva(0x2be4990) {
            f::<unsafe extern "system" fn(usize, bool)>(0x777770)(s + 0x120, si);
        }
    }
}
/// L'ultima schermata da cui si e' aperta l'arena, che finche' l'arena c'e' non puo' essere stata chiusa.
static SOTTO: AtomicUsize = AtomicUsize::new(0);
pub unsafe fn nascondi() {
    let d = SOTTO.load(SeqCst);
    if d != 0 {
        NASCOSTA.store(d, SeqCst);
        si_vede(d, false);
    }
}
/// Nasconde la schermata `d` finche' c'e' una nostra finestra.
pub unsafe fn nascondi_questa(d: usize) {
    SOTTO.store(d, SeqCst);
    nascondi();
}
/// A ogni fotogramma di `d`: se la nostra finestra non c'e' piu', torna in vista.
pub unsafe fn rivela_se(d: usize) {
    if NASCOSTA.load(SeqCst) == d && !crate::finestra::viva() {
        rivela();
    }
}
/// Rimette in vista la schermata. Si chiama appena si preme indietro, quando c'e' ancora di sicuro.
pub unsafe fn rivela() {
    let d = NASCOSTA.swap(0, SeqCst);
    if d != 0 {
        si_vede(d, true);
    }
}
/// Dove sta la nostra riga quando e' scelta: e' l'ultima, quindi sempre in fondo alla lista.
const RIGA_IN_FONDO: [f32; 4] = [85.0, 842.0, 470.0, 70.0];
/// Pulsante premuto, e il clic sulla nostra riga a cui il gioco non ha ancora risposto.
static CLIC: Mutex<(bool, Option<Instant>)> = Mutex::new((true, None));
/// Se il gioco non raccoglie un clic sulla nostra riga, lo si fa valere qui.
unsafe fn clic(d: usize) {
    let mut c = CLIC.lock().unwrap();
    let m = crate::mouse::leggi();
    if crate::finestra::viva() || m.is_none() {
        *c = (true, None);
        return;
    }
    let m = m.unwrap();
    let [x, y, w, h] = RIGA_IN_FONDO;
    let sopra = m.x >= x && m.x < x + w && m.y >= y && m.y < y + h;
    if m.sinistro && !std::mem::replace(&mut c.0, m.sinistro) && sopra && scelta(d) {
        c.1 = Some(Instant::now());
    }
    c.0 = m.sinistro;
    // il gioco risponde premendo o lasciando: gli si da' il tempo di farlo
    if !m.sinistro && c.1.is_some_and(|t| t.elapsed().as_millis() > 180) {
        c.1 = None;
        drop(c);
        if sopra && scelta(d) {
            scrivi("[arena] clic sulla riga non raccolto dal gioco");
            ok(d);
        }
    }
}
/// La riga su cui si e' e' la nostra, e si e' sulla lista.
unsafe fn scelta(d: usize) -> bool {
    // 1: si e' sul bottone "Avvia spedizione"
    if *((d + 0xde8) as *const u8) == 1 {
        return false;
    }
    let i = f::<unsafe extern "system" fn(usize) -> i32>(0x781a50)(d + GRIGLIA);
    let (a, z) = (leggi(d + ELENCO + 0x10), leggi(d + ELENCO + 0x18));
    let voce = a + i.max(0) as usize * VOCE;
    i >= 0 && voce < z && e_nostra(voce)
}
/// La schermata da cui avviare la spedizione dell'arena appena la nostra finestra non c'e' piu'; 0 = nessuna.
static PARTE: AtomicUsize = AtomicUsize::new(0);
pub fn parti_dopo() {
    PARTE.store(SOTTO.load(SeqCst), SeqCst);
}
/// Il bottone "Avvia spedizione" del gioco (0x9eebe0), con un solo bersaglio, il primo della lista: poi al Colosseo ci porta il motore.
/// Le domande, l'attesa dei compagni e l'annullamento restano quelli del gioco.
unsafe fn parti(d: usize) {
    let (a, z) = (leggi(d + ELENCO + 0x10), leggi(d + ELENCO + 0x18));
    let numero = |v: usize| *((v + 0x10) as *const u32);
    let Some(primo) = (a..z).step_by(VOCE).find(|v| !e_nostra(*v) && numero(*v) != PROFONDO).map(numero) else {
        return scrivi("[arena] lista delle spedizioni vuota: non si parte");
    };
    // vettore dei bersagli: inizio, fine, fine dello spazio
    let v = leggi(d + 0xfc8) + 0x50;
    if v < 0x10000 {
        return scrivi("[arena] bersagli della spedizione non trovati");
    }
    *((v + 0x10) as *mut usize) = leggi(v + 8);
    if leggi(v + 0x18) > leggi(v + 8) {
        *(leggi(v + 8) as *mut u32) = primo;
        *((v + 0x10) as *mut usize) += 4;
    } else {
        f::<unsafe extern "system" fn(usize, usize, *const u32)>(0x1ddb90)(v, leggi(v + 0x10), &primo);
    }
    scrivi(&format!("[arena] avvio della spedizione, bersaglio {primo}, da soli {}", da_solo()));
    NOSTRO.store(true, SeqCst);
    f::<unsafe extern "system" fn(usize)>(0x9eebe0)(d);
    NOSTRO.store(false, SeqCst);
}
/// L'avvio in corso e' quello del bottone dell'arena.
static NOSTRO: AtomicBool = AtomicBool::new(false);
/// Dentro "Avvia spedizione", nostro o del gioco, appena prima della domanda di conferma.
unsafe extern "system" fn avvio(a: usize, b: usize) -> usize {
    crate::motore::parte(NOSTRO.load(SeqCst));
    f::<unsafe extern "system" fn(usize, usize) -> usize>(0x7e8da0)(a, b)
}
/// Impostazioni matchmaking su "un giocatore": il bottone del gioco dice "in solitaria".
pub fn da_solo() -> bool {
    let d = SOTTO.load(SeqCst);
    d != 0 && leggi(leggi(d + 0xfc8) + 0x48) >> 8 & 0xff == 2
}
/// Ogni fotogramma della schermata: se l'arena non c'e' piu', comunque sia stata chiusa, la lista torna.
unsafe extern "system" fn aggiorna(d: usize, dt: f32, x: usize) -> usize {
    if NASCOSTA.load(SeqCst) == d && !crate::finestra::viva() {
        rivela();
    }
    let _ = catch_unwind(AssertUnwindSafe(|| clic(d)));
    if PARTE.load(SeqCst) == d && !crate::finestra::viva() {
        PARTE.store(0, SeqCst);
        let _ = catch_unwind(AssertUnwindSafe(|| parti(d)));
    }
    f::<unsafe extern "system" fn(usize, f32, usize) -> usize>(0x9e81d0)(d, dt, x)
}
/// OK, o clic, sulla lista.
unsafe extern "system" fn ok(d: usize) {
    let aperta = catch_unwind(AssertUnwindSafe(|| {
        if !scelta(d) {
            return false;
        }
        if !crate::ripetuto() {
            crate::ui::prepara_fogli();
            if crate::arena::apri(d) {
                nascondi_questa(d);
            }
        }
        true
    }));
    if !aperta.unwrap_or(false) {
        f::<unsafe extern "system" fn(usize)>(0x9ec550)(d);
    }
}
pub fn installa() -> Result<(), String> {
    let posto = rva(0x2c48a70 + 8);
    if leggi(posto) != rva(0x8db570) {
        return Err("lista delle spedizioni diversa dal previsto".into());
    }
    let giro = rva(0x2c5e408 + 0x78);
    if leggi(giro) != rva(0x9e81d0) {
        return Err("schermata delle spedizioni diversa dal previsto".into());
    }
    controlla(0x9e77c0, &[0x4c, 0x8b, 0xc2, 0x48])?;
    controlla(0x9eebe0, &[0x48, 0x89, 0x5c, 0x24, 0x08, 0x55, 0x56, 0x57])?;
    controlla(0x78dea0, &[0x40, 0x53, 0x48, 0x83])?;
    // prima chi disegna e risponde, per ultima la voce: se manca un pezzo il bottone non compare
    scrivi_memoria(posto, &(disegna as *const () as usize).to_le_bytes())?;
    scrivi_memoria(giro, &(aggiorna as *const () as usize).to_le_bytes())?;
    for sito in [0x9ef319, 0x9ea3af, 0x9ea940, 0x9e892e] {
        devia_chiamata(sito, 0x9ff3c0, dettagli as *const () as usize)?;
    }
    devia_chiamata(0x9eecd8, 0x7e8da0, avvio as *const () as usize)?;
    devia_salto(0x9ead24, 0x9ec550, ok as *const () as usize)?;
    for sito in [0x9e9b01, 0x9e9d42] {
        devia_chiamata(sito, 0x8dd320, in_ordine as *const () as usize)?;
    }
    Ok(())
}

#[cfg(test)]
mod prove {
    use super::*;
    #[test]
    fn voce_nuova() {
        let mut u = [7u8; VOCE];
        u[0x10..0x14].copy_from_slice(&18u32.to_le_bytes());
        let v = voce_da(u, 0x1234_5678_9abc);
        assert_eq!(v[..0x10], u[..0x10]);
        assert_eq!(v[0x10..0x14], 100u32.to_le_bytes());
        assert_eq!(v[0x14..0x18], u[0x14..0x18]);
        assert_eq!(v[0x18..0x20], 0x1234_5678_9abcu64.to_le_bytes());
        assert_eq!(v[0x20..], [0; 8]);
    }
}
